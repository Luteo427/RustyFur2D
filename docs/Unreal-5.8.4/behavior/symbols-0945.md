# Записи 944001–945000

[По модулям](README.md) · [Предыдущий том](symbols-0944.md) · [Следующий том](symbols-0946.md)

<a id="sym-944001"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::FCacheRecordPolicyBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 224 · function

```
UE::DerivedData::FCacheRecordPolicyBuilder::FCacheRecordPolicyBuilder(ECachePolicy Policy)
```

AST · строки 224–227

```
225 Инициализирует — : BasePolicy(Policy)
226 Пустое тело функции.
```

<a id="sym-944002"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::AddValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 230 · prototype

```
UE_API void UE::DerivedData::FCacheRecordPolicyBuilder::AddValuePolicy(const FCacheValuePolicy & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941908)

Комментарий исходника

```
Adds a cache policy override for a value. Must contain only flags in FCacheRecordValue::PolicyMask.
```

<a id="sym-944003"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::AddValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 231 · function

```
void UE::DerivedData::FCacheRecordPolicyBuilder::AddValuePolicy(const FValueId & Id,ECachePolicy Policy)
```

Передаёт управление AddValuePolicy с аргументами {Id, Policy}. Сам вызов записан как отдельная инструкция.

AST · строки 231–231

```
231 Вызывает AddValuePolicy({Id, Policy})
```

<a id="sym-944004"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 234 · prototype

```
UE_API FCacheRecordPolicy UE::DerivedData::FCacheRecordPolicyBuilder::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941909)

Комментарий исходника

```
Build a cache record policy, which makes this builder subsequently unusable.
```

<a id="sym-944005"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::FOptionalCacheRecordPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 249 · function

```
UE::DerivedData::FOptionalCacheRecordPolicy::FOptionalCacheRecordPolicy()
```

AST · строки 249–249

```
249 Инициализирует — : FCacheRecordPolicy(~ECachePolicy::None)
249 Пустое тело функции.
```

<a id="sym-944006"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::FOptionalCacheRecordPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 251 · function

```
UE::DerivedData::FOptionalCacheRecordPolicy::FOptionalCacheRecordPolicy(FCacheRecordPolicy && InOutput)
```

AST · строки 251–251

```
251 Инициализирует — : FCacheRecordPolicy(MoveTemp(InOutput))
251 Пустое тело функции.
```

<a id="sym-944007"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::FOptionalCacheRecordPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 252 · function

```
UE::DerivedData::FOptionalCacheRecordPolicy::FOptionalCacheRecordPolicy(const FCacheRecordPolicy & InOutput)
```

AST · строки 252–252

```
252 Инициализирует — : FCacheRecordPolicy(InOutput)
252 Пустое тело функции.
```

<a id="sym-944008"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 253 · function

```
FOptionalCacheRecordPolicy & UE::DerivedData::FOptionalCacheRecordPolicy::operator =(FCacheRecordPolicy && InOutput)
```

Границы Ctags · строки 253–253

```
253 Вызывает FCacheRecordPolicy::operator=(MoveTemp(InOutput))
253 Возвращает *this
```

<a id="sym-944009"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 254 · function

```
FOptionalCacheRecordPolicy & UE::DerivedData::FOptionalCacheRecordPolicy::operator =(const FCacheRecordPolicy & InOutput)
```

Границы Ctags · строки 254–254

```
254 Вызывает FCacheRecordPolicy::operator=(InOutput)
254 Возвращает *this
```

<a id="sym-944010"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::Get

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 257 · function

```
const FCacheRecordPolicy & UE::DerivedData::FOptionalCacheRecordPolicy::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 257–257

```
257 Возвращает *this
```

<a id="sym-944011"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::Get

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 258 · function

```
FCacheRecordPolicy UE::DerivedData::FOptionalCacheRecordPolicy::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает MoveTemp(*this)
```

<a id="sym-944012"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 260 · function

```
bool UE::DerivedData::FOptionalCacheRecordPolicy::IsNull() const
```

AST · строки 260–260

```
260 Возвращает RecordPolicy == ~ECachePolicy::None
```

<a id="sym-944013"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 261 · function

```
bool UE::DerivedData::FOptionalCacheRecordPolicy::IsValid() const
```

AST · строки 261–261

```
261 Возвращает !IsNull()
```

<a id="sym-944014"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 262 · function

```
UE::DerivedData::FOptionalCacheRecordPolicy::operator bool() const
```

Границы Ctags · строки 262–262

```
262 Возвращает !IsNull()
```

<a id="sym-944015"></a>

## UE::DerivedData::FOptionalCacheRecordPolicy::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 264 · function

```
void UE::DerivedData::FOptionalCacheRecordPolicy::Reset()
```

AST · строки 264–264

```
264 Записывает в *this значение FOptionalCacheRecordPolicy()
```

<a id="sym-944016"></a>

## UE::DerivedData::ApplySkipPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 268 · prototype

```
UE_API FValue UE::DerivedData::ApplySkipPolicy(const FValue & Value,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941910)

Комментарий исходника

```
Apply the policy to the value by removing data if SkipData is present.
```

<a id="sym-944017"></a>

## UE::DerivedData::ApplySkipPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 270 · prototype

```
UE_API FValueWithId UE::DerivedData::ApplySkipPolicy(const FValueWithId & Value,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941911)

Комментарий исходника

```
Apply the policy to the value by removing data if SkipData is present.
```

<a id="sym-944018"></a>

## UE::DerivedData::ApplySkipPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 272 · prototype

```
UE_API FCacheRecord UE::DerivedData::ApplySkipPolicy(const FCacheRecord & Record,const FCacheRecordPolicy & Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941912)

Комментарий исходника

```
Apply the policy to the record by removing data if SkipData is present and metadata if SkipMeta is present.
```

<a id="sym-944019"></a>

## UE::DerivedData::Private::ICacheRecordInternal::~ICacheRecordInternal

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 37 · prototype

```
UE::DerivedData::Private::ICacheRecordInternal::~ICacheRecordInternal()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944020"></a>

## UE::DerivedData::Private::ICacheRecordInternal::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 38 · prototype

```
const FCacheKey & UE::DerivedData::Private::ICacheRecordInternal::GetKey() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944021"></a>

## UE::DerivedData::Private::ICacheRecordInternal::GetMeta

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 39 · prototype

```
const FCbObject & UE::DerivedData::Private::ICacheRecordInternal::GetMeta() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944022"></a>

## UE::DerivedData::Private::ICacheRecordInternal::GetValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 40 · prototype

```
const FValueWithId & UE::DerivedData::Private::ICacheRecordInternal::GetValue(const FValueId & Id) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944023"></a>

## UE::DerivedData::Private::ICacheRecordInternal::GetValues

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 41 · prototype

```
TConstArrayView<FValueWithId> UE::DerivedData::Private::ICacheRecordInternal::GetValues() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944024"></a>

## UE::DerivedData::Private::ICacheRecordInternal::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 42 · prototype

```
void UE::DerivedData::Private::ICacheRecordInternal::AddRef() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944025"></a>

## UE::DerivedData::Private::ICacheRecordInternal::Release

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 43 · prototype

```
void UE::DerivedData::Private::ICacheRecordInternal::Release() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944026"></a>

## UE::DerivedData::Private::CreateCacheRecord

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 46 · prototype

```
FCacheRecord UE::DerivedData::Private::CreateCacheRecord(ICacheRecordInternal * Record)
```

[Разбор связанной реализации](symbols-0942.md#sym-941944)

<a id="sym-944027"></a>

## UE::DerivedData::Private::ICacheRecordBuilderInternal::~ICacheRecordBuilderInternal

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 51 · prototype

```
UE::DerivedData::Private::ICacheRecordBuilderInternal::~ICacheRecordBuilderInternal()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944028"></a>

## UE::DerivedData::Private::ICacheRecordBuilderInternal::SetMeta

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 52 · prototype

```
void UE::DerivedData::Private::ICacheRecordBuilderInternal::SetMeta(FCbObject && Meta)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944029"></a>

## UE::DerivedData::Private::ICacheRecordBuilderInternal::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 53 · prototype

```
void UE::DerivedData::Private::ICacheRecordBuilderInternal::AddValue(const FValueId & Id,const FValue & Value)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944030"></a>

## UE::DerivedData::Private::ICacheRecordBuilderInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 54 · prototype

```
FCacheRecord UE::DerivedData::Private::ICacheRecordBuilderInternal::Build()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944031"></a>

## UE::DerivedData::Private::ICacheRecordBuilderInternal::BuildAsync

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 55 · prototype

```
void UE::DerivedData::Private::ICacheRecordBuilderInternal::BuildAsync(IRequestOwner & Owner,FOnCacheRecordComplete && OnComplete)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944032"></a>

## UE::DerivedData::FCacheRecord::FCacheRecord

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 76 · prototype

```
UE_API UE::DerivedData::FCacheRecord::FCacheRecord(const FCacheKey & Key)
```

[Разбор связанной реализации](symbols-0942.md#sym-941945)

Комментарий исходника

```
Construct a cache record for the key with no metadata or values.
```

<a id="sym-944033"></a>

## UE::DerivedData::FCacheRecord::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 79 · function

```
const FCacheKey & UE::DerivedData::FCacheRecord::GetKey() const
```

Возвращает результат Record->GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–79

```
79 Возвращает Record->GetKey()
```

<a id="sym-944034"></a>

## UE::DerivedData::FCacheRecord::GetMeta

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 82 · function

```
const FCbObject & UE::DerivedData::FCacheRecord::GetMeta() const
```

Возвращает результат Record->GetMeta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает Record->GetMeta()
```

<a id="sym-944035"></a>

## UE::DerivedData::FCacheRecord::GetValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 85 · function

```
const FValueWithId & UE::DerivedData::FCacheRecord::GetValue(const FValueId & Id) const
```

Возвращает результат Record->GetValue с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает Record->GetValue(Id)
```

<a id="sym-944036"></a>

## UE::DerivedData::FCacheRecord::GetValues

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 88 · function

```
TConstArrayView<FValueWithId> UE::DerivedData::FCacheRecord::GetValues() const
```

Возвращает результат Record->GetValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает Record->GetValues()
```

<a id="sym-944037"></a>

## UE::DerivedData::FCacheRecord::Save

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 91 · prototype

```
UE_API FCbPackage UE::DerivedData::FCacheRecord::Save() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941946)

Комментарий исходника

```
Save the cache record to a compact binary package.
```

<a id="sym-944038"></a>

## UE::DerivedData::FCacheRecord::Save

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 93 · prototype

```
UE_API void UE::DerivedData::FCacheRecord::Save(FCbPackage & Attachments,FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941947)

Комментарий исходника

```
Append the cache record to an existing package and writer, as an object, for e.g. a batch of records.
```

<a id="sym-944039"></a>

## UE::DerivedData::FCacheRecord::Load

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 96 · prototype

```
UE_API FOptionalCacheRecord UE::DerivedData::FCacheRecord::Load(const FCbPackage & Package)
```

[Разбор связанной реализации](symbols-0942.md#sym-941951)

Комментарий исходника

```
Load a cache record from a compact binary package. Null on error.
```

<a id="sym-944040"></a>

## UE::DerivedData::FCacheRecord::Load

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 97 · prototype

```
UE_API FOptionalCacheRecord UE::DerivedData::FCacheRecord::Load(const FCbPackage & Attachments,const FCbObject & Object)
```

[Разбор связанной реализации](symbols-0942.md#sym-941949)

<a id="sym-944041"></a>

## UE::DerivedData::FCacheRecord::CreateByMove

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 100 · prototype

```
UE_INTERNAL FCacheRecord UE::DerivedData::FCacheRecord::CreateByMove(const FCacheKey & Key,FCbObject && Meta,TArray<FValueWithId> && Values)
```

Комментарий исходника

```
Internal. Create a record from a key, optional metadata, and sorted values. Moves metadata and values.
```

<a id="sym-944042"></a>

## UE::DerivedData::FCacheRecord::FCacheRecord

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 107 · function

```
UE::DerivedData::FCacheRecord::FCacheRecord(Private::ICacheRecordInternal * InRecord)
```

AST · строки 107–110

```
108 Инициализирует — : Record(InRecord)
109 Пустое тело функции.
```

<a id="sym-944043"></a>

## UE::DerivedData::FCacheRecordBuilder::FCacheRecordBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 129 · prototype

```
UE_API UE::DerivedData::FCacheRecordBuilder::FCacheRecordBuilder(const FCacheKey & Key)
```

[Разбор связанной реализации](symbols-0942.md#sym-941953)

Комментарий исходника

```
Create a cache record builder from a cache key.
```

<a id="sym-944044"></a>

## UE::DerivedData::FCacheRecordBuilder::SetMeta

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 136 · function

```
void UE::DerivedData::FCacheRecordBuilder::SetMeta(FCbObject && Meta)
```

AST · строки 136–139

```
138 Возвращает RecordBuilder->SetMeta(MoveTemp(Meta))
```

<a id="sym-944045"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 148 · prototype

```
UE_API void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueId & Id,const FCompositeBuffer & Buffer,uint64 BlockSize=0)
```

[Разбор связанной реализации](symbols-0942.md#sym-941954)

Комментарий исходника

```
Add a value to the cache record.

@param Id          An ID for the value that is unique within this cache record.
@param Buffer      The value, which is compressed by the builder, and cloned if not owned.
@param BlockSize   The power-of-two block size to encode raw data in. 0 is default.
```

<a id="sym-944046"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 149 · prototype

```
UE_API void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueId & Id,const FSharedBuffer & Buffer,uint64 BlockSize=0)
```

[Разбор связанной реализации](symbols-0942.md#sym-941955)

<a id="sym-944047"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 156 · prototype

```
UE_API void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueWithId & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941956)

Комментарий исходника

```
Add a value to the cache record.

@note The ID for the value must be unique within this cache record.
```

<a id="sym-944048"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 163 · function

```
void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueId & Id,const FValue & Value)
```

Возвращает результат RecordBuilder->AddValue с аргументами Id, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает RecordBuilder->AddValue(Id, Value)
```

<a id="sym-944049"></a>

## UE::DerivedData::FCacheRecordBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 174 · function

```
FCacheRecord UE::DerivedData::FCacheRecordBuilder::Build()
```

AST с фрагментами · строки 174–178

```
176 Операция — ON_SCOPE_EXIT { RecordBuilder = nullptr; }
177 Возвращает RecordBuilder->Build()
```

<a id="sym-944050"></a>

## UE::DerivedData::FCacheRecordBuilder::BuildAsync

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 186 · function

```
void UE::DerivedData::FCacheRecordBuilder::BuildAsync(IRequestOwner & Owner,FOnCacheRecordComplete && OnComplete)
```

AST · строки 186–189

```
188 Возвращает RecordBuilder.Release()->BuildAsync(Owner, MoveTemp(OnComplete))
```

<a id="sym-944051"></a>

## UE::DerivedData::FOptionalCacheRecord::FOptionalCacheRecord

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 203 · function

```
UE::DerivedData::FOptionalCacheRecord::FOptionalCacheRecord()
```

AST · строки 203–203

```
203 Инициализирует — : FCacheRecord(nullptr)
203 Пустое тело функции.
```

<a id="sym-944052"></a>

## UE::DerivedData::FOptionalCacheRecord::FOptionalCacheRecord

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 205 · function

```
UE::DerivedData::FOptionalCacheRecord::FOptionalCacheRecord(FCacheRecord && InRecord)
```

AST · строки 205–205

```
205 Инициализирует — : FCacheRecord(MoveTemp(InRecord))
205 Пустое тело функции.
```

<a id="sym-944053"></a>

## UE::DerivedData::FOptionalCacheRecord::FOptionalCacheRecord

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 206 · function

```
UE::DerivedData::FOptionalCacheRecord::FOptionalCacheRecord(const FCacheRecord & InRecord)
```

AST · строки 206–206

```
206 Инициализирует — : FCacheRecord(InRecord)
206 Пустое тело функции.
```

<a id="sym-944054"></a>

## UE::DerivedData::FOptionalCacheRecord::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 207 · function

```
FOptionalCacheRecord & UE::DerivedData::FOptionalCacheRecord::operator =(FCacheRecord && InRecord)
```

Границы Ctags · строки 207–207

```
207 Вызывает FCacheRecord::operator=(MoveTemp(InRecord))
207 Возвращает *this
```

<a id="sym-944055"></a>

## UE::DerivedData::FOptionalCacheRecord::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 208 · function

```
FOptionalCacheRecord & UE::DerivedData::FOptionalCacheRecord::operator =(const FCacheRecord & InRecord)
```

Границы Ctags · строки 208–208

```
208 Вызывает FCacheRecord::operator=(InRecord)
208 Возвращает *this
```

<a id="sym-944056"></a>

## UE::DerivedData::FOptionalCacheRecord::Get

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 211 · function

```
const FCacheRecord & UE::DerivedData::FOptionalCacheRecord::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 211–211

```
211 Возвращает *this
```

<a id="sym-944057"></a>

## UE::DerivedData::FOptionalCacheRecord::Get

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 212 · function

```
FCacheRecord UE::DerivedData::FOptionalCacheRecord::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает MoveTemp(*this)
```

<a id="sym-944058"></a>

## UE::DerivedData::FOptionalCacheRecord::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 214 · function

```
bool UE::DerivedData::FOptionalCacheRecord::IsNull() const
```

AST · строки 214–214

```
214 Возвращает !IsValid()
```

<a id="sym-944059"></a>

## UE::DerivedData::FOptionalCacheRecord::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 215 · function

```
bool UE::DerivedData::FOptionalCacheRecord::IsValid() const
```

Возвращает результат Record.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает Record.IsValid()
```

<a id="sym-944060"></a>

## UE::DerivedData::FOptionalCacheRecord::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 216 · function

```
UE::DerivedData::FOptionalCacheRecord::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–216

```
216 Возвращает IsValid()
```

<a id="sym-944061"></a>

## UE::DerivedData::FOptionalCacheRecord::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 218 · function

```
void UE::DerivedData::FOptionalCacheRecord::Reset()
```

AST · строки 218–218

```
218 Записывает в *this значение FOptionalCacheRecord()
```

<a id="sym-944062"></a>

## UE::DerivedData::FCacheRecordKeyFuncs::GetSetKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 237 · function

```
KeyInitType UE::DerivedData::FCacheRecordKeyFuncs::GetSetKey(ElementInitType Record)
```

Возвращает результат Record.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает Record.GetKey()
```

<a id="sym-944063"></a>

## UE::DerivedData::FCacheRecordKeyFuncs::GetKeyHash

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 238 · function

```
uint32 UE::DerivedData::FCacheRecordKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает GetTypeHash(Key)
```

<a id="sym-944064"></a>

## UE::DerivedData::FCacheRecordKeyFuncs::Matches

Source/Developer/DerivedDataCache/Public/DerivedDataCacheRecord.h, строка 239 · function

```
bool UE::DerivedData::FCacheRecordKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 239–239

```
239 Возвращает A == B
```

<a id="sym-944065"></a>

## FDerivedDataCacheUsageStats::TimeProbablyExists

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 66 · function

```
FCookStats::FScopedStatsCounter FDerivedDataCacheUsageStats::TimeProbablyExists()
```

Возвращает результат FCookStats::FScopedStatsCounter с аргументами ExistsStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FCookStats::FScopedStatsCounter(ExistsStats)
```

<a id="sym-944066"></a>

## FDerivedDataCacheUsageStats::TimeGet

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 72 · function

```
FCookStats::FScopedStatsCounter FDerivedDataCacheUsageStats::TimeGet()
```

Возвращает результат FCookStats::FScopedStatsCounter с аргументами GetStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FCookStats::FScopedStatsCounter(GetStats)
```

<a id="sym-944067"></a>

## FDerivedDataCacheUsageStats::TimePut

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 78 · function

```
FCookStats::FScopedStatsCounter FDerivedDataCacheUsageStats::TimePut()
```

Возвращает результат FCookStats::FScopedStatsCounter с аргументами PutStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FCookStats::FScopedStatsCounter(PutStats)
```

<a id="sym-944068"></a>

## FDerivedDataCacheUsageStats::TimePrefetch

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 84 · function

```
FCookStats::FScopedStatsCounter FDerivedDataCacheUsageStats::TimePrefetch()
```

Возвращает результат FCookStats::FScopedStatsCounter с аргументами PrefetchStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FCookStats::FScopedStatsCounter(PrefetchStats)
```

<a id="sym-944069"></a>

## FDerivedDataCacheUsageStats::LogStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 89 · function

```
void FDerivedDataCacheUsageStats::LogStats(FCookStatsManager::AddStatFuncRef AddStat,const FString & StatName,const FString & NodeName) const
```

AST · строки 89–95

```
91 Вызывает GetStats.LogStats(AddStat, StatName, NodeName, TEXT("Get"))
92 Вызывает PutStats.LogStats(AddStat, StatName, NodeName, TEXT("Put"))
93 Вызывает ExistsStats.LogStats(AddStat, StatName, NodeName, TEXT("Exists"))
94 Вызывает PrefetchStats.LogStats(AddStat, StatName, NodeName, TEXT("Prefetch"))
```

<a id="sym-944070"></a>

## FDerivedDataCacheUsageStats::Combine

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 97 · function

```
void FDerivedDataCacheUsageStats::Combine(const FDerivedDataCacheUsageStats & Other)
```

AST · строки 97–103

```
99 Вызывает GetStats.Combine(Other.GetStats)
100 Вызывает PutStats.Combine(Other.PutStats)
101 Вызывает ExistsStats.Combine(Other.ExistsStats)
102 Вызывает PrefetchStats.Combine(Other.PrefetchStats)
```

<a id="sym-944071"></a>

## COOK_STAT

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 130 · prototype

```
COOK_STAT(using FDerivedDataCacheSummaryStat=FCookStatsManager::StringKeyValue)
```

[Одноимённые определения макроса](macros.md#macro-190)

<a id="sym-944072"></a>

## FDerivedDataCacheSummaryStats::COOK_STAT

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 134 · prototype

```
FDerivedDataCacheSummaryStats::COOK_STAT(TArray<FDerivedDataCacheSummaryStat> Stats)
```

[Одноимённые определения макроса](macros.md#macro-190)

<a id="sym-944073"></a>

## FDerivedDataCacheStatsNode::FDerivedDataCacheStatsNode

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 143 · prototype

```
FDerivedDataCacheStatsNode::FDerivedDataCacheStatsNode()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944074"></a>

## FDerivedDataCacheStatsNode::FDerivedDataCacheStatsNode

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 145 · function

```
FDerivedDataCacheStatsNode::FDerivedDataCacheStatsNode(const FString & InCacheType,const FString & InCacheName,bool bInIsLocal,EDerivedDataCacheStatus InCacheStatus=EDerivedDataCacheStatus::None,const TCHAR * InCacheStatusText=nullptr)
```

AST · строки 145–152

```
146 Инициализирует — : CacheType(InCacheType) , CacheName(InCacheName) , CacheStatusText(InCacheStatusText) , CacheStatus(InCacheStatus) , bIsLocal(bInIsLocal)
151 Пустое тело функции.
```

<a id="sym-944075"></a>

## FDerivedDataCacheStatsNode::GetCacheType

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 154 · function

```
const FString & FDerivedDataCacheStatsNode::GetCacheType() const
```

Границы Ctags · строки 154–154

```
154 Возвращает CacheType
```

<a id="sym-944076"></a>

## FDerivedDataCacheStatsNode::GetCacheName

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 156 · function

```
const FString & FDerivedDataCacheStatsNode::GetCacheName() const
```

Границы Ctags · строки 156–156

```
156 Возвращает CacheName
```

<a id="sym-944077"></a>

## FDerivedDataCacheStatsNode::GetCacheStatus

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 158 · function

```
const EDerivedDataCacheStatus FDerivedDataCacheStatsNode::GetCacheStatus() const
```

AST · строки 158–158

```
158 Возвращает CacheStatus
```

<a id="sym-944078"></a>

## FDerivedDataCacheStatsNode::GetCacheStatusText

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 160 · function

```
const FString & FDerivedDataCacheStatsNode::GetCacheStatusText() const
```

Границы Ctags · строки 160–160

```
160 Возвращает CacheStatusText
```

<a id="sym-944079"></a>

## FDerivedDataCacheStatsNode::IsLocal

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 162 · function

```
bool FDerivedDataCacheStatsNode::IsLocal() const
```

AST · строки 162–162

```
162 Возвращает bIsLocal
```

<a id="sym-944080"></a>

## FDerivedDataCacheStatsNode::ToLegacyUsageMap

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 164 · function

```
TMap<FString,FDerivedDataCacheUsageStats> FDerivedDataCacheStatsNode::ToLegacyUsageMap() const
```

AST · строки 164–169

```
166 Объявляет — TMap<FString, FDerivedDataCacheUsageStats> Stats;
167 Вызывает GatherLegacyUsageStats(Stats, TEXT(" 0"))
168 Возвращает Stats
```

<a id="sym-944081"></a>

## FDerivedDataCacheStatsNode::ForEachDescendant

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 171 · function

```
void FDerivedDataCacheStatsNode::ForEachDescendant(TFunctionRef<void (TSharedRef<const FDerivedDataCacheStatsNode>)> Predicate) const
```

AST · строки 171–179

```
173 Вызывает Predicate(SharedThis(this))
175 Перебор — for (const TSharedRef<FDerivedDataCacheStatsNode>& Child : Children)
177   Вызывает Child->ForEachDescendant(Predicate)
```

<a id="sym-944082"></a>

## FDerivedDataCacheStatsNode::GetTotalPhysicalSize

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 181 · function

```
uint64 FDerivedDataCacheStatsNode::GetTotalPhysicalSize() const
```

AST · строки 181–181

```
181 Возвращает TotalPhysicalSize
```

<a id="sym-944083"></a>

## FDerivedDataCacheStatsNode::SetTotalPhysicalSize

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 182 · function

```
void FDerivedDataCacheStatsNode::SetTotalPhysicalSize(uint64 InTotalPhysicalSize)
```

Выполняет присваивание TotalPhysicalSize из InTotalPhysicalSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в TotalPhysicalSize значение InTotalPhysicalSize
```

<a id="sym-944084"></a>

## FDerivedDataCacheStatsNode::GatherLegacyUsageStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 185 · function

```
void FDerivedDataCacheStatsNode::GatherLegacyUsageStats(TMap<FString,FDerivedDataCacheUsageStats> & UsageStatsMap,FString && GraphPath) const
```

AST · строки 185–207

```
187 Если (UsageStats.Num() == 1)
189   Перебор — for (const auto& KVP : UsageStats)
191     Вызывает COOK_STAT(UsageStatsMap.Add(FString::Printf(TEXT("%s: %s"), *GraphPath, *GetCacheName()), KVP.Value))
194 Иначе
196   Перебор — for (const auto& KVP : UsageStats)
198     Вызывает COOK_STAT(UsageStatsMap.Add(FString::Printf(TEXT("%s: %s.%s"), *GraphPath, *GetCacheName(), *KVP.Key), KVP.Value))
202 Объявляет — int Ndx = 0;
203 Перебор — for (const TSharedRef<FDerivedDataCacheStatsNode>& Child : Children)
205   Вызывает Child->GatherLegacyUsageStats(UsageStatsMap, GraphPath + FString::Printf(TEXT(".%2d"), Ndx++))
```

<a id="sym-944085"></a>

## FDerivedDataCacheStatsNode::COOK_STAT

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 211 · prototype

```
FDerivedDataCacheStatsNode::COOK_STAT(TArray<FCookStatsManager::StringKeyValue> CustomStats)
```

[Одноимённые определения макроса](macros.md#macro-190)

Употребления имени в той же области · [строка 191](symbols-0945.md#sym-944084)

<a id="sym-944086"></a>

## FDerivedDataCacheResourceStat::FDerivedDataCacheResourceStat

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 227 · function

```
FDerivedDataCacheResourceStat::FDerivedDataCacheResourceStat(FString InAssetType=TEXT ("None"),bool bIsGameThreadTime=false,double InLoadTimeSec=0.0,double InLoadSizeMB=0.0,int64 InAssetsLoaded=0,double InBuildTimeSec=0.0,double InBuildSizeMB=0.0,int64 InAssetsBuilt=0)
```

AST · строки 227–239

```
227 Инициализирует — : AssetType(MoveTemp(InAssetType)), LoadTimeSec(InLoadTimeSec), LoadSizeMB(InLoadSizeMB), LoadCount(InAssetsLoaded), BuildTimeSec(InBuildTimeSec), BuildSizeMB(InBuildSizeMB), BuildCount(InAssetsBuilt), GameThreadTimeSec(bIsGameThreadTime ? InLoadTimeSec + InBuildTimeSec : 0.0)
237 Записывает в TotalCount значение LoadCount + BuildCount
238 Записывает в Efficiency значение TotalCount>0? (double)LoadCount / (double)TotalCount : 1.0
```

<a id="sym-944087"></a>

## FDerivedDataCacheResourceStat::operator +

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 241 · function

```
const FDerivedDataCacheResourceStat & FDerivedDataCacheResourceStat::operator +(const FDerivedDataCacheResourceStat & OtherStat)
```

Границы Ctags · строки 241–257

```
243 Обновляет GameThreadTimeSec операцией += с OtherStat.GameThreadTimeSec
245 Обновляет LoadCount операцией += с OtherStat.LoadCount
246 Обновляет LoadTimeSec операцией += с OtherStat.LoadTimeSec
247 Обновляет LoadSizeMB операцией += с OtherStat.LoadSizeMB
249 Обновляет BuildCount операцией += с OtherStat.BuildCount
250 Обновляет BuildTimeSec операцией += с OtherStat.BuildTimeSec
251 Обновляет BuildSizeMB операцией += с OtherStat.BuildSizeMB
253 Записывает в TotalCount значение LoadCount + BuildCount
254 Записывает в Efficiency значение TotalCount > 0 ? (double)LoadCount / (double)TotalCount : 1.0
256 Возвращает *this
```

<a id="sym-944088"></a>

## FDerivedDataCacheResourceStat::operator -

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 259 · function

```
const FDerivedDataCacheResourceStat & FDerivedDataCacheResourceStat::operator -(const FDerivedDataCacheResourceStat & OtherStat)
```

Границы Ctags · строки 259–275

```
261 Обновляет GameThreadTimeSec операцией -= с OtherStat.GameThreadTimeSec
263 Обновляет LoadCount операцией -= с OtherStat.LoadCount
264 Обновляет LoadTimeSec операцией -= с OtherStat.LoadTimeSec
265 Обновляет LoadSizeMB операцией -= с OtherStat.LoadSizeMB
267 Обновляет BuildCount операцией -= с OtherStat.BuildCount
268 Обновляет BuildTimeSec операцией -= с OtherStat.BuildTimeSec
269 Обновляет BuildSizeMB операцией -= с OtherStat.BuildSizeMB
271 Записывает в TotalCount значение LoadCount + BuildCount
272 Записывает в Efficiency значение TotalCount > 0 ? (double)LoadCount / (double)TotalCount : 1.0
274 Возвращает *this
```

<a id="sym-944089"></a>

## FDerivedDataCacheResourceStat::operator +=

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 277 · function

```
const FDerivedDataCacheResourceStat & FDerivedDataCacheResourceStat::operator +=(const FDerivedDataCacheResourceStat & OtherStat)
```

Границы Ctags · строки 277–281

```
279 Записывает в *this значение *this + OtherStat
280 Возвращает *this
```

<a id="sym-944090"></a>

## FDerivedDataCacheResourceStat::operator -=

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 283 · function

```
const FDerivedDataCacheResourceStat & FDerivedDataCacheResourceStat::operator -=(const FDerivedDataCacheResourceStat & OtherStat)
```

Границы Ctags · строки 283–287

```
285 Записывает в *this значение *this - OtherStat
286 Возвращает *this
```

<a id="sym-944091"></a>

## FDerivedDataCacheResourceStatKeyFuncs::GetSetKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 307 · function

```
const FString & FDerivedDataCacheResourceStatKeyFuncs::GetSetKey(const FDerivedDataCacheResourceStat & Element)
```

Границы Ctags · строки 307–307

```
307 Возвращает Element.AssetType
```

<a id="sym-944092"></a>

## FDerivedDataCacheResourceStatKeyFuncs::Matches

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 308 · function

```
bool FDerivedDataCacheResourceStatKeyFuncs::Matches(const FString & A,const FString & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 308–308

```
308 Возвращает A == B
```

<a id="sym-944093"></a>

## FDerivedDataCacheResourceStatKeyFuncs::GetKeyHash

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 309 · function

```
uint32 FDerivedDataCacheResourceStatKeyFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает GetTypeHash(Key)
```

<a id="sym-944094"></a>

## FDerivedDataCacheVerificationStat::operator +=

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 331 · function

```
const FDerivedDataCacheVerificationStat & FDerivedDataCacheVerificationStat::operator +=(const FDerivedDataCacheVerificationStat & OtherStat)
```

Границы Ctags · строки 331–347

```
333 Обновляет RecordsTested операцией += с OtherStat.RecordsTested
334 Обновляет RecordsMatchedCache операцией += с OtherStat.RecordsMatchedCache
335 Обновляет RecordsNotInCache операцией += с OtherStat.RecordsNotInCache
336 Обновляет ValuesTested операцией += с OtherStat.ValuesTested
337 Обновляет ValuesTestedBytes операцией += с OtherStat.ValuesTestedBytes
338 Обновляет ValuesMatchedCache операцией += с OtherStat.ValuesMatchedCache
339 Обновляет ValuesMatchedCacheBytes операцией += с OtherStat.ValuesMatchedCacheBytes
340 Обновляет ValuesNotInCache операцией += с OtherStat.ValuesNotInCache
341 Обновляет ValuesNotInCacheBytes операцией += с OtherStat.ValuesNotInCacheBytes
342 Обновляет ValuesChanged операцией += с OtherStat.ValuesChanged
343 Обновляет ValuesChangedBytes операцией += с OtherStat.ValuesChangedBytes
344 Обновляет ValuesNotInRequest операцией += с OtherStat.ValuesNotInRequest
345 Обновляет ValuesNotInRequestBytes операцией += с OtherStat.ValuesNotInRequestBytes
346 Возвращает *this
```

<a id="sym-944095"></a>

## GatherDerivedDataCacheResourceStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 355 · prototype

```
void GatherDerivedDataCacheResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942455)

<a id="sym-944096"></a>

## GatherDerivedDataCacheSummaryStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheUsageStats.h, строка 356 · prototype

```
void GatherDerivedDataCacheSummaryStats(FDerivedDataCacheSummaryStats & DDCSummaryStats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942464)

<a id="sym-944097"></a>

## UE::DerivedData::TChunkEqual::operator ()

Source/Developer/DerivedDataCache/Public/DerivedDataChunk.h, строка 14 · function

```
bool UE::DerivedData::TChunkEqual::operator ()(ChunkTypeA && A,ChunkTypeB && B) const
```

AST · строки 14–17

```
16 Возвращает A.Key == B.Key && A.Id == B.Id && A.RawOffset == B.RawOffset
```

<a id="sym-944098"></a>

## UE::DerivedData::TChunkLess::operator ()

Source/Developer/DerivedDataCache/Public/DerivedDataChunk.h, строка 23 · function

```
bool UE::DerivedData::TChunkLess::operator ()(ChunkTypeA && A,ChunkTypeB && B) const
```

AST · строки 23–42

```
25 Если (A.Key < B.Key)
27   Возвращает true
29 Если (B.Key < A.Key)
31   Возвращает false
33 Если (A.Id < B.Id)
35   Возвращает true
37 Если (B.Id < A.Id)
39   Возвращает false
41 Возвращает A.RawOffset < B.RawOffset
```

<a id="sym-944099"></a>

## FDerivedDataPluginInterface::~FDerivedDataPluginInterface

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 15 · prototype

```
FDerivedDataPluginInterface::~FDerivedDataPluginInterface()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944100"></a>

## FDerivedDataPluginInterface::GetPluginName

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 20 · prototype

```
const TCHAR * FDerivedDataPluginInterface::GetPluginName() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944101"></a>

## FDerivedDataPluginInterface::GetVersionString

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 26 · prototype

```
const TCHAR * FDerivedDataPluginInterface::GetVersionString() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944102"></a>

## FDerivedDataPluginInterface::GetPluginSpecificCacheKeySuffix

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 32 · prototype

```
FString FDerivedDataPluginInterface::GetPluginSpecificCacheKeySuffix() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944103"></a>

## FDerivedDataPluginInterface::IsBuildThreadsafe

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 37 · prototype

```
bool FDerivedDataPluginInterface::IsBuildThreadsafe() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944104"></a>

## FDerivedDataPluginInterface::GetCustomThreadPool

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 43 · function

```
FQueuedThreadPool * FDerivedDataPluginInterface::GetCustomThreadPool() const
```

AST · строки 43–43

```
43 Возвращает GThreadPool
```

<a id="sym-944105"></a>

## FDerivedDataPluginInterface::IsDeterministic

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 46 · function

```
bool FDerivedDataPluginInterface::IsDeterministic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-944106"></a>

## FDerivedDataPluginInterface::GetDebugContextString

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 49 · function

```
FString FDerivedDataPluginInterface::GetDebugContextString() const
```

Возвращает результат TEXT с аргументами "Unknown Context". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("Unknown Context")
```

<a id="sym-944107"></a>

## FDerivedDataPluginInterface::Build

Source/Developer/DerivedDataCache/Public/DerivedDataPluginInterface.h, строка 56 · prototype

```
bool FDerivedDataPluginInterface::Build(TArray<uint8> & OutData)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944108"></a>

## UE::DerivedData::IRequest::~IRequest

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 29 · prototype

```
UE::DerivedData::IRequest::~IRequest()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944109"></a>

## UE::DerivedData::IRequest::SetPriority

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 36 · prototype

```
void UE::DerivedData::IRequest::SetPriority(EPriority Priority)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944110"></a>

## UE::DerivedData::IRequest::Cancel

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 44 · prototype

```
void UE::DerivedData::IRequest::Cancel()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944111"></a>

## UE::DerivedData::IRequest::Wait

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 52 · prototype

```
void UE::DerivedData::IRequest::Wait()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944112"></a>

## UE::DerivedData::IRequest::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 55 · prototype

```
void UE::DerivedData::IRequest::AddRef() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944113"></a>

## UE::DerivedData::IRequest::Release

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 58 · prototype

```
void UE::DerivedData::IRequest::Release() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944114"></a>

## UE::DerivedData::FRequestBase::FRequestBase

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 65 · prototype

```
UE::DerivedData::FRequestBase::FRequestBase()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944115"></a>

## UE::DerivedData::FRequestBase::~FRequestBase

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 66 · prototype

```
UE::DerivedData::FRequestBase::~FRequestBase()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944116"></a>

## UE::DerivedData::FRequestBase::FRequestBase

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 67 · prototype

```
UE::DerivedData::FRequestBase::FRequestBase(const FRequestBase &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-944117"></a>

## UE::DerivedData::FRequestBase::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 68 · prototype

```
FRequestBase & UE::DerivedData::FRequestBase::operator =(const FRequestBase &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-944118"></a>

## UE::DerivedData::FRequestBase::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 70 · function

```
void UE::DerivedData::FRequestBase::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-944119"></a>

## UE::DerivedData::FRequestBase::Release

Source/Developer/DerivedDataCache/Public/DerivedDataRequest.h, строка 75 · function

```
void UE::DerivedData::FRequestBase::Release() const
```

AST · строки 75–81

```
77 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
79   Операция — delete this
```

<a id="sym-944120"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 32 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(ERequestBarrierFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-944121"></a>

## UE::DerivedData::IRequestOwner::Begin

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 56 · prototype

```
void UE::DerivedData::IRequestOwner::Begin(IRequest * Request)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944122"></a>

## UE::DerivedData::IRequestOwner::End

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 65 · prototype

```
TRefCountPtr<IRequest> UE::DerivedData::IRequestOwner::End(IRequest * Request)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944123"></a>

## UE::DerivedData::IRequestOwner::End

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 76 · prototype

```
TRefCountPtr<IRequest> UE::DerivedData::IRequestOwner::End(IRequest * Request,CallbackType && Callback,CallbackArgTypes &&...CallbackArgs)
```

[Разбор связанной реализации](symbols-0945.md#sym-944152)

Комментарий исходника

```
End tracking of the request.

Begins a barrier, ends the request, invokes the callback, then ends the barrier. Keeps its
reference to the request until the callback has returned.

@return The reference to the request that was held by the owner.
```

<a id="sym-944124"></a>

## UE::DerivedData::IRequestOwner::BeginBarrier

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 79 · prototype

```
UE_INTERNAL void UE::DerivedData::IRequestOwner::BeginBarrier(const FRequestBarrier & Barrier)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944125"></a>

## UE::DerivedData::IRequestOwner::EndBarrier

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 80 · prototype

```
UE_INTERNAL void UE::DerivedData::IRequestOwner::EndBarrier(const FRequestBarrier & Barrier)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944126"></a>

## UE::DerivedData::IRequestOwner::GetPriority

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 83 · prototype

```
EPriority UE::DerivedData::IRequestOwner::GetPriority() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944127"></a>

## UE::DerivedData::IRequestOwner::IsCanceled

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 85 · prototype

```
bool UE::DerivedData::IRequestOwner::IsCanceled() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944128"></a>

## UE::DerivedData::IRequestOwner::LaunchTask

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 95 · prototype

```
UE_API void UE::DerivedData::IRequestOwner::LaunchTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody)
```

[Разбор связанной реализации](symbols-0943.md#sym-942595)

Комментарий исходника

```
Launches a task that executes the task body when scheduled.

The task inherits the current priority of this request owner.
The task is launched as a new request within this request owner.

@note The debug name is not copied and must remain valid for the duration of the task.
```

<a id="sym-944129"></a>

## UE::DerivedData::FRequestOwner::FRequestOwner

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 110 · prototype

```
UE_API UE::DerivedData::FRequestOwner::FRequestOwner(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942585)

Комментарий исходника

```
Construct a request owner with the given priority.
```

<a id="sym-944130"></a>

## UE::DerivedData::FRequestOwner::FRequestOwner

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 112 · prototype

```
UE::DerivedData::FRequestOwner::FRequestOwner(FRequestOwner &&)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944131"></a>

## UE::DerivedData::FRequestOwner::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 113 · prototype

```
FRequestOwner & UE::DerivedData::FRequestOwner::operator =(FRequestOwner &&)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-944132"></a>

## UE::DerivedData::FRequestOwner::FRequestOwner

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 115 · prototype

```
UE::DerivedData::FRequestOwner::FRequestOwner(const FRequestOwner &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-944133"></a>

## UE::DerivedData::FRequestOwner::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 116 · prototype

```
FRequestOwner & UE::DerivedData::FRequestOwner::operator =(const FRequestOwner &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-944134"></a>

## UE::DerivedData::FRequestOwner::KeepAlive

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 119 · prototype

```
UE_API void UE::DerivedData::FRequestOwner::KeepAlive()
```

[Разбор связанной реализации](symbols-0943.md#sym-942587)

Комментарий исходника

```
Keep requests in the owner alive until complete, even after destruction of the owner.
```

<a id="sym-944135"></a>

## UE::DerivedData::FRequestOwner::GetPriority

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 122 · prototype

```
UE_API EPriority UE::DerivedData::FRequestOwner::GetPriority() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942588)

Комментарий исходника

```
Returns the priority that new requests are expected to inherit.
```

<a id="sym-944136"></a>

## UE::DerivedData::FRequestOwner::SetPriority

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 124 · prototype

```
UE_API void UE::DerivedData::FRequestOwner::SetPriority(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942589)

Комментарий исходника

```
Set the priority of active and future requests in the owner.
```

<a id="sym-944137"></a>

## UE::DerivedData::FRequestOwner::Cancel

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 126 · prototype

```
UE_API void UE::DerivedData::FRequestOwner::Cancel()
```

[Разбор связанной реализации](symbols-0943.md#sym-942590)

Комментарий исходника

```
Cancel any active and future requests in the owner.
```

<a id="sym-944138"></a>

## UE::DerivedData::FRequestOwner::Wait

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 128 · prototype

```
UE_API void UE::DerivedData::FRequestOwner::Wait()
```

[Разбор связанной реализации](symbols-0943.md#sym-942591)

Комментарий исходника

```
Wait for any active and future requests or barriers in the owner.
```

<a id="sym-944139"></a>

## UE::DerivedData::FRequestOwner::Poll

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 130 · prototype

```
UE_API bool UE::DerivedData::FRequestOwner::Poll() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942592)

Комментарий исходника

```
Poll the owner for active requests or barriers, returning false if it has either and true otherwise.
```

<a id="sym-944140"></a>

## UE::DerivedData::FRequestOwner::IsCanceled

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 133 · function

```
bool UE::DerivedData::FRequestOwner::IsCanceled() const
```

Возвращает результат Owner->IsCanceled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает Owner->IsCanceled()
```

<a id="sym-944141"></a>

## UE::DerivedData::FRequestOwner::LaunchTask

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 136 · function

```
void UE::DerivedData::FRequestOwner::LaunchTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody)
```

AST · строки 136–139

```
138 Вызывает Owner->LaunchTask(DebugName, MoveTemp(TaskBody))
```

<a id="sym-944142"></a>

## UE::DerivedData::FRequestOwner::operator IRequestOwner&

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 142 · function

```
UE::DerivedData::FRequestOwner::operator IRequestOwner&()
```

Границы Ctags · строки 142–142

```
142 Возвращает *Owner
```

<a id="sym-944143"></a>

## UE::DerivedData::FRequestOwner::operator IRequest*

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 144 · prototype

```
UE_API UE::DerivedData::FRequestOwner::operator IRequest*()
```

[Разбор связанной реализации](symbols-0943.md#sym-942593)

Комментарий исходника

```
Access as a request.
```

<a id="sym-944144"></a>

## UE::DerivedData::FRequestOwner::Destroy

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 147 · prototype

```
UE_API void UE::DerivedData::FRequestOwner::Destroy(IRequestOwner & SharedOwner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942594)

<a id="sym-944145"></a>

## UE::DerivedData::FRequestOwner::FDeleteOwner::operator ()

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 149 · function

```
void UE::DerivedData::FRequestOwner::FDeleteOwner::operator ()(IRequestOwner * O) const
```

AST · строки 149–149

```
149 Если (O)
149   Вызывает Destroy(*O)
```

<a id="sym-944146"></a>

## UE::DerivedData::FRequestBarrier::FRequestBarrier

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 163 · prototype

```
UE_API UE::DerivedData::FRequestBarrier::FRequestBarrier(IRequestOwner & Owner,ERequestBarrierFlags Flags=ERequestBarrierFlags::None)
```

[Разбор связанной реализации](symbols-0943.md#sym-942600)

<a id="sym-944147"></a>

## UE::DerivedData::FRequestBarrier::~FRequestBarrier

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 164 · prototype

```
UE_API UE::DerivedData::FRequestBarrier::~FRequestBarrier()
```

[Разбор связанной реализации](symbols-0943.md#sym-942601)

<a id="sym-944148"></a>

## UE::DerivedData::FRequestBarrier::FRequestBarrier

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 166 · prototype

```
UE::DerivedData::FRequestBarrier::FRequestBarrier(const FRequestBarrier &)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-944149"></a>

## UE::DerivedData::FRequestBarrier::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 167 · prototype

```
FRequestBarrier & UE::DerivedData::FRequestBarrier::operator =(const FRequestBarrier &)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-944150"></a>

## UE::DerivedData::FRequestBarrier::GetFlags

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 169 · function

```
UE_INTERNAL ERequestBarrierFlags UE::DerivedData::FRequestBarrier::GetFlags() const
```

AST · строки 169–169

```
169 Возвращает Flags
```

<a id="sym-944151"></a>

## UE::DerivedData::FRequestBarrier::HasBarrierForOwnerOnCallingThread

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 172 · prototype

```
UE_INTERNAL bool UE::DerivedData::FRequestBarrier::HasBarrierForOwnerOnCallingThread(IRequestOwner & QueryOwner)
```

Комментарий исходника

```
Returns true if the calling thread has an active barrier for the owner.
```

<a id="sym-944152"></a>

## UE::DerivedData::IRequestOwner::End

Source/Developer/DerivedDataCache/Public/DerivedDataRequestOwner.h, строка 182 · function

```
TRefCountPtr<IRequest> UE::DerivedData::IRequestOwner::End(IRequest * Request,CallbackType && Callback,CallbackArgTypes &&...CallbackArgs)
```

AST · строки 182–188

```
184 Объявляет — FRequestBarrier Barrier(*this, ERequestBarrierFlags::Priority);
185 Объявляет — TRefCountPtr<IRequest> RequestRef = End(Request);
186 Вызывает Invoke(Forward<CallbackType>(Callback), Forward<CallbackArgTypes>(CallbackArgs)...)
187 Возвращает RequestRef
```

<a id="sym-944153"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 52 · prototype

```
UE_API FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942607)

Комментарий исходника

```
Append a non-empty text version of the priority to the builder.
```

<a id="sym-944154"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 53 · prototype

```
UE_API FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942608)

<a id="sym-944155"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 54 · prototype

```
UE_API FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942609)

<a id="sym-944156"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 57 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(EPriority & OutPriority,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0943.md#sym-942610)

Комментарий исходника

```
Try to parse a priority from text written by operator<<.
```

<a id="sym-944157"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 58 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(EPriority & OutPriority,FWideStringView String)
```

[Разбор связанной реализации](symbols-0943.md#sym-942611)

<a id="sym-944158"></a>

## UE::DerivedData::ConvertToQueuedWorkPriority

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 61 · prototype

```
UE_API EQueuedWorkPriority UE::DerivedData::ConvertToQueuedWorkPriority(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942612)

Комментарий исходника

```
Converts to a queued work priority. Asserts on invalid priority values.
```

<a id="sym-944159"></a>

## UE::DerivedData::ConvertFromQueuedWorkPriority

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 63 · prototype

```
UE_API EPriority UE::DerivedData::ConvertFromQueuedWorkPriority(EQueuedWorkPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942613)

Комментарий исходника

```
Converts from a queued work priority. Asserts on invalid priority values.
```

<a id="sym-944160"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 77 · prototype

```
UE_API FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942614)

Комментарий исходника

```
Append a non-empty text version of the status to the builder.
```

<a id="sym-944161"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 78 · prototype

```
UE_API FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942615)

<a id="sym-944162"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 79 · prototype

```
UE_API FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942616)

<a id="sym-944163"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 82 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(EStatus & OutStatus,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0943.md#sym-942617)

Комментарий исходника

```
Try to parse a status from text written by operator<<.
```

<a id="sym-944164"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataRequestTypes.h, строка 83 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(EStatus & OutStatus,FWideStringView String)
```

[Разбор связанной реализации](symbols-0943.md#sym-942618)

<a id="sym-944165"></a>

## UE::DerivedData::SaveMetaToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 57 · prototype

```
UE_API void UE::DerivedData::SaveMetaToCompactBinary(FCbWriter & Writer,const FCbObject & Meta,EMetaSaveFormat MetaFormat,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942622)

Комментарий исходника

```
Save metadata to a stream of named fields. Caller must call BeginObject/EndObject to save this into an object.
```

<a id="sym-944166"></a>

## UE::DerivedData::LoadMetaFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 58 · prototype

```
UE_API bool UE::DerivedData::LoadMetaFromCompactBinary(FCbFieldView Field,FCbObject & OutMeta,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942625)

<a id="sym-944167"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 63 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheGetRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942619)

<a id="sym-944168"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 65 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheGetValueRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942620)

<a id="sym-944169"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 67 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheGetChunkRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942621)

<a id="sym-944170"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 69 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCachePutRequest & Request,const FCachePutResponse * Response=nullptr,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942629)

<a id="sym-944171"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 70 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,TOptional<FCachePutRequest> & OutRequest,TOptional<FCachePutResponse> * OutResponse=nullptr,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942630)

<a id="sym-944172"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 72 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheGetRequest & Request,const FCacheGetResponse * Response=nullptr,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942631)

<a id="sym-944173"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 73 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheGetRequest & OutRequest,TOptional<FCacheGetResponse> * OutResponse=nullptr,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942632)

<a id="sym-944174"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 75 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCachePutValueRequest & Request,const FCachePutValueResponse * Response=nullptr,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942633)

<a id="sym-944175"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 76 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCachePutValueRequest & OutRequest,FCachePutValueResponse * OutResponse=nullptr,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942634)

<a id="sym-944176"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 78 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheGetValueRequest & Request,const FCacheGetValueResponse * Response=nullptr,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942635)

<a id="sym-944177"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 79 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheGetValueRequest & OutRequest,FCacheGetValueResponse * OutResponse=nullptr,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942636)

<a id="sym-944178"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 81 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheGetChunkRequest & Request,const FCacheGetChunkResponse * Response=nullptr,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942637)

<a id="sym-944179"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 82 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheGetChunkRequest & OutRequest,FCacheGetChunkResponse * OutResponse=nullptr,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942638)

<a id="sym-944180"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 86 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942645)

<a id="sym-944181"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 87 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,ECachePolicy & OutPolicy,ECachePolicy Default)
```

[Разбор связанной реализации](symbols-0943.md#sym-942646)

<a id="sym-944182"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 89 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,ECachePolicy & OutPolicy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 496](symbols-0943.md#sym-942004) · [строка 504](symbols-0943.md#sym-942005)

<a id="sym-944183"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 91 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,FCacheBucket Bucket)
```

[Разбор связанной реализации](symbols-0943.md#sym-942639)

<a id="sym-944184"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 92 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheBucket & OutBucket)
```

[Разбор связанной реализации](symbols-0943.md#sym-942640)

<a id="sym-944185"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 94 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheKey & Key)
```

[Разбор связанной реализации](symbols-0943.md#sym-942641)

<a id="sym-944186"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 95 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheKey & OutKey)
```

[Разбор связанной реализации](symbols-0943.md#sym-942642)

<a id="sym-944187"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 99 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,ECacheMethod Method)
```

[Разбор связанной реализации](symbols-0943.md#sym-942643)

<a id="sym-944188"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 100 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,ECacheMethod & OutMethod)
```

[Разбор связанной реализации](symbols-0943.md#sym-942644)

<a id="sym-944189"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 104 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheValuePolicy & Policy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942647)

<a id="sym-944190"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 105 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheValuePolicy & OutPolicy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942648)

<a id="sym-944191"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 107 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheRecordPolicy & Policy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942649)

<a id="sym-944192"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 108 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheRecordPolicy & OutPolicy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942650)

<a id="sym-944193"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 118 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheRecord & Record,EMetaSaveFormat MetaFormat,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942651)

Комментарий исходника

```
Save a cache record as a stream of named fields. Attachments optionally saved to a callback.

It is the responsibility of the caller to call BeginObject/EndObject to save this into an object.
When SaveAttachment is provided, it is called for each attachment referenced by the saved record.
```

<a id="sym-944194"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 126 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FOptionalCacheRecord & OutRecord,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942652)

Комментарий исходника

```
Load a cache record from an object. Attachments optionally loaded from a callback.

When LoadAttachment is provided, it is called for each attachment referenced by the loaded object.
An attachment that cannot be loaded will be omitted from the returned record without failing the load.
```

<a id="sym-944195"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 130 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942653)

<a id="sym-944196"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 131 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,EPriority & OutPriority,EPriority Default)
```

[Разбор связанной реализации](symbols-0943.md#sym-942654)

<a id="sym-944197"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 133 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,EPriority & OutPriority)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 496](symbols-0943.md#sym-942004) · [строка 504](symbols-0943.md#sym-942005)

<a id="sym-944198"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 135 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942655)

<a id="sym-944199"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 136 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,EStatus & OutStatus,EStatus Default)
```

[Разбор связанной реализации](symbols-0943.md#sym-942656)

<a id="sym-944200"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 138 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,EStatus & OutStatus)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 496](symbols-0943.md#sym-942004) · [строка 504](symbols-0943.md#sym-942005)

<a id="sym-944201"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 142 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FValue & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942657)

<a id="sym-944202"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 143 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FValueWithId & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942660)

<a id="sym-944203"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 145 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FValue & Value,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942658)

<a id="sym-944204"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 146 · prototype

```
UE_API void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FValueWithId & Value,FSaveAttachmentFn SaveAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942661)

<a id="sym-944205"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 148 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FValue & OutValue,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942659)

<a id="sym-944206"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 149 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FValueWithId & OutValue,FLoadAttachmentFn LoadAttachment=nullptr)
```

[Разбор связанной реализации](symbols-0943.md#sym-942662)

<a id="sym-944207"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 153 · prototype

```
UE_API FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FValueId & Id)
```

[Разбор связанной реализации](symbols-0943.md#sym-942663)

<a id="sym-944208"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Public/DerivedDataSerialization.h, строка 154 · prototype

```
UE_API bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FValueId & OutId)
```

[Разбор связанной реализации](symbols-0943.md#sym-942664)

<a id="sym-944209"></a>

## UE::DerivedData::LaunchTaskInThreadPool

Source/Developer/DerivedDataCache/Public/DerivedDataThreadPoolTask.h, строка 35 · prototype

```
UE_API void UE::DerivedData::LaunchTaskInThreadPool(uint64 MemoryEstimate,const TCHAR * DebugName,IRequestOwner & Owner,FQueuedThreadPool * ThreadPool,TUniqueFunction<void ()> && TaskBody)
```

[Разбор связанной реализации](symbols-0943.md#sym-942685)

Комментарий исходника

```
Launches a task in the thread pool that tracks the priority of the request owner.

Waiting on or canceling the task before it has started executing in the thread pool will cause
it to be retracted and executed on the thread that asked to wait or cancel.

Passing a null thread pool will execute the task immediately on the calling thread.

TaskBody is guaranteed to return before the request is considered complete.
TaskBody is responsible for checking for cancellation by checking Owner.IsCanceled().

@param MemoryEstimate   The estimated peak memory required to execute TaskBody.
@param DebugName        The name of the job, for debugging/logging purposes only.
@param Owner            The owner of the request that will execute TaskBody.
@param ThreadPool       The thread pool within which to execute the task, if not retracted.
@param TaskBody         The task body that will be unconditionally executed exactly once.
```

<a id="sym-944210"></a>

## UE::DerivedData::LaunchTaskInThreadPool

Source/Developer/DerivedDataCache/Public/DerivedDataThreadPoolTask.h, строка 44 · prototype

```
UE_API void UE::DerivedData::LaunchTaskInThreadPool(IRequestOwner & Owner,FQueuedThreadPool * ThreadPool,TUniqueFunction<void ()> && TaskBody)
```

[Разбор связанной реализации](symbols-0943.md#sym-942686)

Комментарий исходника

```
with no MemoryEstimate arg, assumes 0 (none) not -1 (unknown/max)
```

<a id="sym-944211"></a>

## UE::DerivedData::FValue::Compress

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 32 · prototype

```
UE_API FValue UE::DerivedData::FValue::Compress(const FCompositeBuffer & RawData,uint64 BlockSize=0)
```

[Разбор связанной реализации](symbols-0943.md#sym-942687)

Комментарий исходника

```
Compress the buffer to a value using default derived data compression parameters.

@param RawData     The raw data to be compressed.
@param BlockSize   The power-of-two block size to encode raw data in. 0 is default.
```

<a id="sym-944212"></a>

## UE::DerivedData::FValue::Compress

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 33 · prototype

```
UE_API FValue UE::DerivedData::FValue::Compress(const FSharedBuffer & RawData,uint64 BlockSize=0)
```

[Разбор связанной реализации](symbols-0943.md#sym-942688)

<a id="sym-944213"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 36 · prototype

```
UE::DerivedData::FValue::FValue()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944214"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 39 · prototype

```
UE::DerivedData::FValue::FValue(const FIoHash & RawHash,uint64 RawSize)
```

[Разбор связанной реализации](symbols-0945.md#sym-944231)

Комментарий исходника

```
Construct a value reference from the hash and size of its data.
```

<a id="sym-944215"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 42 · prototype

```
UE::DerivedData::FValue::FValue(const FCompressedBuffer & Data)
```

[Разбор связанной реализации](symbols-0945.md#sym-944232)

Комментарий исходника

```
Construct a value from a compressed buffer, which is cloned if not owned.
```

<a id="sym-944216"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 43 · prototype

```
UE::DerivedData::FValue::FValue(FCompressedBuffer && Data)
```

[Разбор связанной реализации](symbols-0945.md#sym-944233)

<a id="sym-944217"></a>

## UE::DerivedData::FValue::GetRawHash

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 46 · function

```
const FIoHash & UE::DerivedData::FValue::GetRawHash() const
```

Границы Ctags · строки 46–46

```
46 Возвращает RawHash
```

<a id="sym-944218"></a>

## UE::DerivedData::FValue::GetRawSize

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 49 · function

```
uint64 UE::DerivedData::FValue::GetRawSize() const
```

AST · строки 49–49

```
49 Возвращает RawSize
```

<a id="sym-944219"></a>

## UE::DerivedData::FValue::GetData

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 52 · function

```
const FCompressedBuffer & UE::DerivedData::FValue::GetData() const
```

Границы Ctags · строки 52–52

```
52 Возвращает Data
```

<a id="sym-944220"></a>

## UE::DerivedData::FValue::HasData

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 55 · function

```
bool UE::DerivedData::FValue::HasData() const
```

AST · строки 55–55

```
55 Возвращает !!Data
```

<a id="sym-944221"></a>

## UE::DerivedData::FValue::RemoveData

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 58 · function

```
FValue UE::DerivedData::FValue::RemoveData() const
```

Возвращает результат FValue с аргументами RawHash, RawSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FValue(RawHash, RawSize)
```

<a id="sym-944222"></a>

## UE::DerivedData::FValue::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 61 · function

```
void UE::DerivedData::FValue::Reset()
```

AST · строки 61–61

```
61 Записывает в *this значение FValue()
```

<a id="sym-944223"></a>

## UE::DerivedData::FValueWithId::FValueWithId

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 81 · prototype

```
UE::DerivedData::FValueWithId::FValueWithId()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944224"></a>

## UE::DerivedData::FValueWithId::FValueWithId

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 85 · prototype

```
UE::DerivedData::FValueWithId::FValueWithId(const FValueId & Id,ArgTypes &&...Args)
```

[Разбор связанной реализации](symbols-0945.md#sym-944234)

Комментарий исходника

```
Construct a value with a non-null ID and forward the other args to FValue().
```

<a id="sym-944225"></a>

## UE::DerivedData::FValueWithId::GetId

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 88 · function

```
const FValueId & UE::DerivedData::FValueWithId::GetId() const
```

Границы Ctags · строки 88–88

```
88 Возвращает Id
```

<a id="sym-944226"></a>

## UE::DerivedData::FValueWithId::RemoveData

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 91 · function

```
FValueWithId UE::DerivedData::FValueWithId::RemoveData() const
```

AST · строки 91–91

```
91 Возвращает FValueWithId(Id, FValue::RemoveData())
```

<a id="sym-944227"></a>

## UE::DerivedData::FValueWithId::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 94 · function

```
bool UE::DerivedData::FValueWithId::IsNull() const
```

Возвращает результат Id.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Id.IsNull()
```

<a id="sym-944228"></a>

## UE::DerivedData::FValueWithId::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 96 · function

```
bool UE::DerivedData::FValueWithId::IsValid() const
```

AST · строки 96–96

```
96 Возвращает !IsNull()
```

<a id="sym-944229"></a>

## UE::DerivedData::FValueWithId::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 98 · function

```
UE::DerivedData::FValueWithId::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает IsValid()
```

<a id="sym-944230"></a>

## UE::DerivedData::FValueWithId::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 101 · function

```
void UE::DerivedData::FValueWithId::Reset()
```

AST · строки 101–101

```
101 Вызывает FValue::Reset()
101 Вызывает Id.Reset()
```

<a id="sym-944231"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 113 · function

```
UE::DerivedData::FValue::FValue(const FIoHash & InRawHash,const uint64 InRawSize)
```

AST · строки 113–117

```
114 Инициализирует — : RawHash(InRawHash) , RawSize(InRawSize)
116 Пустое тело функции.
```

<a id="sym-944232"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 119 · function

```
UE::DerivedData::FValue::FValue(const FCompressedBuffer & InData)
```

AST · строки 119–124

```
120 Инициализирует — : RawHash(InData.GetRawHash()) , RawSize(InData.GetRawSize()) , Data(InData.MakeOwned())
123 Пустое тело функции.
```

<a id="sym-944233"></a>

## UE::DerivedData::FValue::FValue

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 126 · function

```
UE::DerivedData::FValue::FValue(FCompressedBuffer && InData)
```

AST · строки 126–131

```
127 Инициализирует — : RawHash(InData.GetRawHash()) , RawSize(InData.GetRawSize()) , Data(MoveTemp(InData).MakeOwned())
130 Пустое тело функции.
```

<a id="sym-944234"></a>

## UE::DerivedData::FValueWithId::FValueWithId

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 134 · function

```
UE::DerivedData::FValueWithId::FValueWithId(const FValueId & InId,ArgTypes &&...InArgs)
```

AST · строки 134–139

```
135 Инициализирует — : FValue(Forward<ArgTypes>(InArgs)...) , Id(InId)
138 Вызывает checkf(Id.IsValid(), TEXT("A valid ID is required to construct a value."))
```

<a id="sym-944235"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 142 · function

```
bool UE::DerivedData::operator ==(const FValue & A,const FValue & B)
```

AST · строки 142–145

```
144 Возвращает A.GetRawHash() == B.GetRawHash() && A.GetRawSize() == B.GetRawSize()
```

<a id="sym-944236"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 148 · function

```
bool UE::DerivedData::operator ==(const FValueWithId & A,const FValueWithId & B)
```

AST · строки 148–153

```
150 Объявляет — const FValue& ValueA = A;
151 Объявляет — const FValue& ValueB = B;
152 Возвращает A.GetId() == B.GetId() && ValueA == ValueB
```

<a id="sym-944237"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 156 · function

```
bool UE::DerivedData::operator <(const FValue & A,const FValue & B)
```

AST · строки 156–161

```
158 Объявляет — const FIoHash& HashA = A.GetRawHash();
159 Объявляет — const FIoHash& HashB = B.GetRawHash();
160 Возвращает !(HashA == HashB) ? HashA < HashB : A.GetRawSize() < B.GetRawSize()
```

<a id="sym-944238"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataValue.h, строка 164 · function

```
bool UE::DerivedData::operator <(const FValueWithId & A,const FValueWithId & B)
```

AST · строки 164–171

```
166 Объявляет — const FValue& ValueA = A;
167 Объявляет — const FValue& ValueB = B;
168 Объявляет — const FValueId& IdA = A.GetId();
169 Объявляет — const FValueId& IdB = B.GetId();
170 Возвращает !(IdA == IdB) ? IdA < IdB : ValueA < ValueB
```

<a id="sym-944239"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 25 · prototype

```
UE::DerivedData::FValueId::FValueId()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944240"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 28 · prototype

```
UE::DerivedData::FValueId::FValueId(const ByteArray & Id)
```

[Разбор связанной реализации](symbols-0945.md#sym-944253)

Комментарий исходника

```
Construct an ID from an array of 12 bytes.
```

<a id="sym-944241"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 31 · prototype

```
UE_API UE::DerivedData::FValueId::FValueId(FMemoryView Id)
```

[Разбор связанной реализации](symbols-0943.md#sym-942689)

Комментарий исходника

```
Construct an ID from a view of 12 bytes.
```

<a id="sym-944242"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 34 · prototype

```
UE_API UE::DerivedData::FValueId::FValueId(const FCbObjectId & Id)
```

[Разбор связанной реализации](symbols-0943.md#sym-942690)

Комментарий исходника

```
Construct an ID from a Compact Binary Object ID.
```

<a id="sym-944243"></a>

## UE::DerivedData::FValueId::operator FCbObjectId

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 37 · prototype

```
UE_API UE::DerivedData::FValueId::operator FCbObjectId() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942691)

Комментарий исходника

```
Returns the ID as a Compact Binary Object ID.
```

<a id="sym-944244"></a>

## UE::DerivedData::FValueId::FromHash

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 40 · prototype

```
UE_API FValueId UE::DerivedData::FValueId::FromHash(const FIoHash & Hash)
```

[Разбор связанной реализации](symbols-0943.md#sym-942692)

Комментарий исходника

```
Construct an ID from a non-zero hash.
```

<a id="sym-944245"></a>

## UE::DerivedData::FValueId::FromName

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 43 · prototype

```
UE_API FValueId UE::DerivedData::FValueId::FromName(FUtf8StringView Name)
```

[Разбор связанной реализации](symbols-0943.md#sym-942693)

Комментарий исходника

```
Construct an ID from a non-empty name.
```

<a id="sym-944246"></a>

## UE::DerivedData::FValueId::FromName

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 44 · prototype

```
UE_API FValueId UE::DerivedData::FValueId::FromName(FWideStringView Name)
```

[Разбор связанной реализации](symbols-0943.md#sym-942694)

Комментарий исходника

```
Construct an ID from a non-empty name.
```

<a id="sym-944247"></a>

## UE::DerivedData::FValueId::MakeIndexed

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 47 · prototype

```
UE_API FValueId UE::DerivedData::FValueId::MakeIndexed(int32 Index) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942695)

Комментарий исходника

```
Returns a copy of this ID with the last 4 bytes replaced by the index. Use for arrays of values.
```

<a id="sym-944248"></a>

## UE::DerivedData::FValueId::GetBytes

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 50 · function

```
const ByteArray & UE::DerivedData::FValueId::GetBytes() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Bytes
```

<a id="sym-944249"></a>

## UE::DerivedData::FValueId::GetView

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 53 · function

```
FMemoryView UE::DerivedData::FValueId::GetView() const
```

Возвращает результат MakeMemoryView с аргументами Bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает MakeMemoryView(Bytes)
```

<a id="sym-944250"></a>

## UE::DerivedData::FValueId::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 56 · prototype

```
bool UE::DerivedData::FValueId::IsNull() const
```

[Разбор связанной реализации](symbols-0945.md#sym-944259)

Комментарий исходника

```
Whether this is null.
```

<a id="sym-944251"></a>

## UE::DerivedData::FValueId::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 58 · function

```
bool UE::DerivedData::FValueId::IsValid() const
```

AST · строки 58–58

```
58 Возвращает !IsNull()
```

<a id="sym-944252"></a>

## UE::DerivedData::FValueId::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 61 · function

```
void UE::DerivedData::FValueId::Reset()
```

AST · строки 61–61

```
61 Записывает в *this значение FValueId()
```

<a id="sym-944253"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 72 · function

```
UE::DerivedData::FValueId::FValueId(const ByteArray & Id)
```

AST · строки 72–75

```
74 Вызывает FMemory::Memcpy(Bytes, Id, sizeof(ByteArray))
```

<a id="sym-944254"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 77 · function

```
bool UE::DerivedData::operator ==(const FValueId & A,const FValueId & B)
```

AST · строки 77–80

```
79 Возвращает A.GetView().EqualBytes(B.GetView())
```

<a id="sym-944255"></a>

## UE::DerivedData::operator !=

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 82 · function

```
bool UE::DerivedData::operator !=(const FValueId & A,const FValueId & B)
```

AST · строки 82–85

```
84 Возвращает !A.GetView().EqualBytes(B.GetView())
```

<a id="sym-944256"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 87 · function

```
bool UE::DerivedData::operator <(const FValueId & A,const FValueId & B)
```

AST · строки 87–90

```
89 Возвращает A.GetView().CompareBytes(B.GetView()) < 0
```

<a id="sym-944257"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 92 · function

```
uint32 UE::DerivedData::GetTypeHash(const FValueId & Id)
```

AST · строки 92–95

```
94 Возвращает *reinterpret_cast<const uint32*>(Id.GetView().GetData())
```

<a id="sym-944258"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 99 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FValueId & Id)
```

Границы Ctags · строки 99–103

```
101 Вызывает UE::String::BytesToHexLower(Id.GetBytes(), Builder)
102 Возвращает Builder
```

<a id="sym-944259"></a>

## UE::DerivedData::FValueId::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataValueId.h, строка 105 · function

```
bool UE::DerivedData::FValueId::IsNull() const
```

AST · строки 105–108

```
107 Возвращает *this == FValueId()
```

<a id="sym-944260"></a>

## UE::DerivedData::__anon12273ead0102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStatsTest.cpp, строка 14 · function

```
UE::DerivedData::__anon12273ead0102(double Seconds)
```

Лямбда AST · строки 14–14

```
14 Захват лямбды — []
14 Возвращает FMonotonicTimePoint::FromSeconds(Seconds)
```

<a id="sym-944261"></a>

## UE::DerivedData::CreateCacheStoreHierarchy

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 16 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreHierarchy(ICacheStoreOwner * & OutOwner,ICacheStoreMaintainer * & OutMaintainer,TFunctionRef<void (IMemoryCacheStore * &)> MemoryCacheCreator)
```

[Разбор связанной реализации](symbols-0943.md#sym-942363)

<a id="sym-944262"></a>

## UE::DerivedData::CreateHierarchyTestValue

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 18 · function

```
FValue UE::DerivedData::CreateHierarchyTestValue(uint32 Value)
```

AST · строки 18–21

```
20 Возвращает FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint32>({Value})))
```

<a id="sym-944263"></a>

## UE::DerivedData::__anon359c9faa0102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 27 · function

```
UE::DerivedData::__anon359c9faa0102(IMemoryCacheStore*& OutCache)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Записывает в OutCache значение nullptr
```

<a id="sym-944264"></a>

## UE::DerivedData::PolicyBuilder

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 45 · prototype

```
FCacheRecordPolicyBuilder UE::DerivedData::PolicyBuilder(ECachePolicy::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-944265"></a>

## UE::DerivedData::AddValuePolicy

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 46 · prototype

```
PolicyBuilder. UE::DerivedData::AddValuePolicy(Id0,ECachePolicy::Local)
```

Реализация для этой записи пока не установлена.

<a id="sym-944266"></a>

## UE::DerivedData::Owner

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 48 · prototype

```
FRequestOwner UE::DerivedData::Owner(EPriority::Normal)
```

Реализация для этой записи пока не установлена.

<a id="sym-944267"></a>

## UE::DerivedData::__anon359c9faa0202

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 50 · function

```
UE::DerivedData::__anon359c9faa0202(FCacheGetResponse&& Response)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
51 Вызывает CHECK(Response.UserData == 12345)
52 Вызывает CHECK(Response.Status == EStatus::Ok)
53 Вызывает CHECK(Response.Record.GetValues().Num() == 3)
54 Вызывает CHECK(Algo::AllOf(Response.Record.GetValues(), &FValue::HasData))
```

<a id="sym-944268"></a>

## UE::DerivedData::Wait

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 125 · prototype

```
Owner. UE::DerivedData::Wait()
```

Комментарий исходника

```
Wait to ensure that the counts checked below are final.
```

<a id="sym-944269"></a>

## UE::DerivedData::__anon359c9faa0302

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 137 · function

```
UE::DerivedData::__anon359c9faa0302(IMemoryCacheStore*& OutCache)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Записывает в OutCache значение nullptr
```

<a id="sym-944270"></a>

## UE::DerivedData::PolicyBuilder

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 158 · prototype

```
FCacheRecordPolicyBuilder UE::DerivedData::PolicyBuilder(ECachePolicy::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-944271"></a>

## UE::DerivedData::AddValuePolicy

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 159 · prototype

```
PolicyBuilder. UE::DerivedData::AddValuePolicy(Id0,ECachePolicy::Local)
```

Реализация для этой записи пока не установлена.

<a id="sym-944272"></a>

## UE::DerivedData::Owner

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 161 · prototype

```
FRequestOwner UE::DerivedData::Owner(EPriority::Normal)
```

Реализация для этой записи пока не установлена.

<a id="sym-944273"></a>

## UE::DerivedData::__anon359c9faa0402

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 163 · function

```
UE::DerivedData::__anon359c9faa0402(FCacheGetResponse&& Response)
```

Лямбда AST · строки 163–169

```
162 Захват лямбды — [&Id0, &Value0Diff]
164 Вызывает CHECK(Response.UserData == 12345)
165 Вызывает CHECK(Response.Status == EStatus::Ok)
166 Вызывает CHECK(Response.Record.GetValues().Num() == 3)
167 Вызывает CHECK(Algo::AllOf(Response.Record.GetValues(), &FValue::HasData))
168 Вызывает CHECK(Response.Record.GetValue(Id0) == Value0Diff)
```

<a id="sym-944274"></a>

## UE::DerivedData::Wait

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 206 · prototype

```
Owner. UE::DerivedData::Wait()
```

Комментарий исходника

```
Wait to ensure that the counts checked below are final.
```

<a id="sym-944275"></a>

## UE::DerivedData::PolicyBuilder

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 226 · prototype

```
FCacheRecordPolicyBuilder UE::DerivedData::PolicyBuilder(ECachePolicy::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-944276"></a>

## UE::DerivedData::AddValuePolicy

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 227 · prototype

```
PolicyBuilder. UE::DerivedData::AddValuePolicy(Id0,ECachePolicy::Local)
```

Реализация для этой записи пока не установлена.

<a id="sym-944277"></a>

## UE::DerivedData::Owner

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 229 · prototype

```
FRequestOwner UE::DerivedData::Owner(EPriority::Normal)
```

Реализация для этой записи пока не установлена.

<a id="sym-944278"></a>

## UE::DerivedData::__anon359c9faa0502

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 231 · function

```
UE::DerivedData::__anon359c9faa0502(FCacheGetResponse&& Response)
```

Лямбда AST · строки 231–237

```
230 Захват лямбды — [&Id0, &Value0Diff]
232 Вызывает CHECK(Response.UserData == 12345)
233 Вызывает CHECK(Response.Status == EStatus::Ok)
234 Вызывает CHECK(Response.Record.GetValues().Num() == 3)
235 Вызывает CHECK(Algo::AllOf(Response.Record.GetValues(), &FValue::HasData))
236 Вызывает CHECK(Response.Record.GetValue(Id0) == Value0Diff)
```

<a id="sym-944279"></a>

## UE::DerivedData::Wait

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 261 · prototype

```
Owner. UE::DerivedData::Wait()
```

Комментарий исходника

```
Wait to ensure that the counts checked below are final.
```

<a id="sym-944280"></a>

## UE::DerivedData::__anon359c9faa0602

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 280 · function

```
UE::DerivedData::__anon359c9faa0602(IMemoryCacheStore*& OutCache)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Записывает в OutCache значение nullptr
```

<a id="sym-944281"></a>

## UE::DerivedData::Owner

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 289 · prototype

```
FRequestOwner UE::DerivedData::Owner(EPriority::Blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-944282"></a>

## UE::DerivedData::__anon359c9faa0702

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 291 · function

```
UE::DerivedData::__anon359c9faa0702(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 291–294

```
290 Захват лямбды — []
292 Вызывает CHECK(Response.UserData == 12345)
293 Вызывает CHECK(Response.Status == EStatus::Error)
```

<a id="sym-944283"></a>

## UE::DerivedData::Wait

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreHierarchyTest.cpp, строка 300 · prototype

```
Owner. UE::DerivedData::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-944284"></a>

## UE::DerivedData::CacheStoreTest::MakeSequentialIntegerBuffer

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 22 · function

```
FCompressedBuffer UE::DerivedData::CacheStoreTest::MakeSequentialIntegerBuffer(const uint32 ValueCount)
```

AST · строки 22–31

```
24 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(ValueCount * sizeof(uint32));
25 Объявляет — uint32* Values = static_cast<uint32*>(Buffer.GetData());
26 Цикл — for (uint32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
28   Записывает в Values[ValueIndex] значение ValueIndex
30 Возвращает FCompressedBuffer::Compress(Buffer.MoveToShared())
```

<a id="sym-944285"></a>

## UE::DerivedData::CacheStoreTest::CheckSequentialIntegerBufferRange

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 33 · function

```
bool UE::DerivedData::CacheStoreTest::CheckSequentialIntegerBufferRange(FMemoryView Data,const uint64 Offset)
```

AST · строки 33–44

```
35 Объявляет — bool bOk = true;
36 Объявляет — const uint32* Values = static_cast<const uint32*>(Data.GetData());
37 Объявляет — const uint32 ValueBase = uint32(Offset / sizeof(uint32));
38 Объявляет — const uint32 ValueCount = uint32(Data.GetSize() / sizeof(uint32));
39 Цикл — for (uint32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex)
41   Обновляет bOk операцией &= с Values[ValueIndex] == ValueIndex + ValueBase
43 Возвращает bOk
```

<a id="sym-944286"></a>

## UE::DerivedData::CacheStoreTest::HasValueWithData

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 46 · function

```
bool UE::DerivedData::CacheStoreTest::HasValueWithData(const FCacheRecord & Record,const FValueWithId & Value)
```

AST · строки 46–52

```
48 Объявляет — const FValueWithId& ValueInRecord = Record.GetValue(Value.GetId());
49 Возвращает ValueInRecord == Value && ValueInRecord.GetData().GetRawHash() == Value.GetRawHash() && ValueInRecord.GetData().GetRawSize() == Value.GetRawSize()
```

<a id="sym-944287"></a>

## UE::DerivedData::CacheStoreTest::HasValueWithNoData

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 54 · function

```
bool UE::DerivedData::CacheStoreTest::HasValueWithNoData(const FCacheRecord & Record,const FValueWithId & Value)
```

AST · строки 54–58

```
56 Объявляет — const FValueWithId& ValueInRecord = Record.GetValue(Value.GetId());
57 Возвращает ValueInRecord == Value && !ValueInRecord.HasData()
```

<a id="sym-944288"></a>

## UE::DerivedData::CacheStoreTest::GetBucket

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 60 · function

```
FCacheBucket UE::DerivedData::CacheStoreTest::GetBucket()
```

AST · строки 60–64

```
62 Объявляет — static const FCacheBucket Bucket(ANSITEXTVIEW("Test"));
63 Возвращает Bucket
```

<a id="sym-944289"></a>

## UE::DerivedData::CacheStoreTest::CreateKeyFromGuid

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 66 · function

```
FCacheKey UE::DerivedData::CacheStoreTest::CreateKeyFromGuid(const ANSICHAR * GuidStr,int32 Index=0,FAnsiStringView Extra={})
```

AST · строки 66–77

```
68 Объявляет — const FGuid Guid(GuidStr);
69 Объявляет — FIoHashBuilder HashBuilder;
70 Вызывает HashBuilder.Update(&Guid, sizeof(FGuid))
71 Вызывает HashBuilder.Update(&Index, sizeof(int32))
72 Если (!Extra.IsEmpty())
74   Вызывает HashBuilder.Update(Extra.GetData(), Extra.Len() * sizeof(ANSICHAR))
76 Возвращает {GetBucket(), HashBuilder.Finalize()}
```

<a id="sym-944290"></a>

## UE::DerivedData::CacheStoreTest::GetMissingKey

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 79 · function

```
FCacheKey UE::DerivedData::CacheStoreTest::GetMissingKey()
```

AST · строки 79–83

```
81 Объявляет — static const FCacheKey Key = CreateKeyFromGuid("c618cf5a-ac13-42d5-8c1f-6fefbc485b65");
82 Возвращает Key
```

<a id="sym-944291"></a>

## UE::DerivedData::CacheStoreTest::GetMissingId

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 85 · function

```
FValueId UE::DerivedData::CacheStoreTest::GetMissingId()
```

AST · строки 85–89

```
87 Объявляет — static const FValueId Id = FValueId::FromName(ANSITEXTVIEW("MissingId"));
88 Возвращает Id
```

<a id="sym-944292"></a>

## UE::DerivedData::CacheStoreTest::CreateMeta

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 91 · function

```
FCbObject UE::DerivedData::CacheStoreTest::CreateMeta(const ANSICHAR * Value)
```

AST · строки 91–98

```
93 Объявляет — TCbWriter<64> Writer;
94 Вызывает Writer.BeginObject()
95 Вызывает Writer.AddString(ANSITEXTVIEW("Key"), Value)
96 Вызывает Writer.EndObject()
97 Возвращает Writer.Save().AsObject()
```

<a id="sym-944293"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 100 · function

```
void UE::DerivedData::CacheStoreTest::TestCacheChunks(ICache & Cache,const FCacheKey & Key,const FValueId ValueId,const FValue & Value)
```

AST · строки 100–448

```
102 Объявляет — const uint64 UserData = 0xfedcba9876543210;
103 Объявляет — const FSharedString Name(TEXTVIEW("Chunks"));
105 Объявляет — const FIoHash ValueHash = Value.GetRawHash();
106 Объявляет — const FIoHash DifferentHash = FIoHash::HashBuffer(&ValueHash, sizeof(ValueHash));
109 Вызывает INFO("Get Value Hash + Size")
110 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
111 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == Value.GetRawSize()); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.IsNull()); })
123 Вызывает BlockingOwner.Wait()
127 Вызывает INFO("Get Value Hash + Size Redundant Batch")
128 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
129 Объявляет — std::atomic<uint64> UserDataAccumulator = 0;
130 Вызывает Cache.GetChunks( { {.Name = Name, .Key = Key, .Id = ValueId, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}, {.Name = Name, .Key = Key, .Id = ValueId, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData + 1} }, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { UserDataAccumulator.fetch_xor(Response.UserData, std::memory_order_relaxed); CHECK(Response.Status == EStatus::Ok); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == Value.GetRawSize()); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.IsNull()); })
146 Вызывает BlockingOwner.Wait()
147 Вызывает CHECK(UserDataAccumulator == 1)
151 Вызывает INFO("Get Value")
152 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
153 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == Value.GetRawSize()); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash); })
166 Вызывает BlockingOwner.Wait()
170 Вызывает INFO("Get Value w/ RawHash")
171 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
172 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawHash = ValueHash, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == Value.GetRawSize()); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash); })
185 Вызывает BlockingOwner.Wait()
189 Вызывает INFO("Get Value w/ Wrong RawHash")
190 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
191 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawHash = DifferentHash, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == 0); CHECK(Response.RawHash.IsZero()); CHECK(Response.RawData.IsNull()); })
203 Вызывает BlockingOwner.Wait()
207 Вызывает INFO("Get Missing Key")
208 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
209 Вызывает Cache.GetChunks({{.Name = Name, .Key = GetMissingKey(), .Id = ValueId, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == GetMissingKey()); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == 0); CHECK(Response.RawHash.IsZero()); CHECK(Response.RawData.IsNull()); })
221 Вызывает BlockingOwner.Wait()
224 Если (ValueId.IsValid())
226   Вызывает INFO("Get Missing Value")
227   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
228   Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = GetMissingId(), .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == GetMissingId()); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == 0); CHECK(Response.RawHash.IsZero()); CHECK(Response.RawData.IsNull()); })
240   Вызывает BlockingOwner.Wait()
243 Если (Value.GetRawSize() < 2 * 1024 * 1024)
245   Завершает вызов без значения
249 Вызывает INFO("Get Partial Value Hash + Size")
250 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
251 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 256 * 1024, .RawSize = 512 * 1024, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 256 * 1024); CHECK(Response.RawSize == 512 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.IsNull()); })
264 Вызывает BlockingOwner.Wait()
268 Вызывает INFO("Get Partial Value Hash + Size w/ RawHash")
269 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
270 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 256 * 1024, .RawSize = 512 * 1024, .RawHash = ValueHash, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 256 * 1024); CHECK(Response.RawSize == 512 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.IsNull()); })
284 Вызывает BlockingOwner.Wait()
288 Вызывает INFO("Get Partial Value Hash + Size w/ Wrong RawHash")
289 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
290 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 256 * 1024, .RawSize = 512 * 1024, .RawHash = DifferentHash, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 256 * 1024); CHECK(Response.RawSize == 0); CHECK(Response.RawHash.IsZero()); CHECK(Response.RawData.IsNull()); })
304 Вызывает BlockingOwner.Wait()
308 Вызывает INFO("Get Partial Value")
309 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
310 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 256 * 1024, .RawSize = 512 * 1024, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 256 * 1024); CHECK(Response.RawSize == 512 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset)); })
324 Вызывает BlockingOwner.Wait()
328 Вызывает INFO("Get Partial Value w/ RawHash")
329 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
330 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 256 * 1024, .RawSize = 512 * 1024, .RawHash = ValueHash, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 256 * 1024); CHECK(Response.RawSize == 512 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset)); })
344 Вызывает BlockingOwner.Wait()
348 Вызывает INFO("Get Partial Value Partially Out of Bounds")
349 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
350 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = Value.GetRawSize() - 16 * 1024, .RawSize = 32 * 1024, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == Value.GetRawSize() - 16 * 1024); CHECK(Response.RawSize == 16 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset)); })
364 Вызывает BlockingOwner.Wait()
368 Вызывает INFO("Get Partial Value Hash + Size Partially Out of Bounds")
369 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
370 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = Value.GetRawSize() - 16 * 1024, .RawSize = 32 * 1024, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == Value.GetRawSize() - 16 * 1024); CHECK(Response.RawSize == 16 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.IsNull()); })
384 Вызывает BlockingOwner.Wait()
388 Вызывает INFO("Get Partial Value Out of Bounds")
389 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
390 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 1024 * 1024 * 1024, .RawSize = 512 * 1024, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 1024 * 1024 * 1024); CHECK(Response.RawSize == 0); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData); CHECK(Response.RawData.GetSize() == 0); })
403 Вызывает BlockingOwner.Wait()
407 Вызывает INFO("Get Partial Value Hash + Size Out of Bounds")
408 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
409 Вызывает Cache.GetChunks({{.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = 1024 * 1024 * 1024, .RawSize = 512 * 1024, .Policy = ECachePolicy::Default | ECachePolicy::SkipData, .UserData = UserData}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 1024 * 1024 * 1024); CHECK(Response.RawSize == 0); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.IsNull()); })
423 Вызывает BlockingOwner.Wait()
427 Вызывает INFO("Get Multiple Partial Values")
428 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
429 Вызывает Cache.GetChunks( { {.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = (1 * 256 + 128) * 1024, .RawSize = 512 * 1024, .UserData = UserData}, {.Name = Name, .Key = Key, .Id = ValueId, .RawOffset = (3 * 256 + 128) * 1024, .RawSize = 512 * 1024, .UserData = UserData + 1}, }, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK((Response.UserData & ~uint64(1)) == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == ((1 + 2 * (Response.UserData & 1)) * 256 + 128) * 1024); CHECK(Response.RawSize == 512 * 1024); CHECK(Response.RawHash == Value.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset)); })
446 Вызывает BlockingOwner.Wait()
```

<a id="sym-944294"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 112 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0102(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 112–122

```
111 Захват лямбды — [&]
113 Вызывает CHECK(Response.Status == EStatus::Ok)
114 Вызывает CHECK(Response.UserData == UserData)
115 Вызывает CHECK(Response.Name == Name)
116 Вызывает CHECK(Response.Key == Key)
117 Вызывает CHECK(Response.Id == ValueId)
118 Вызывает CHECK(Response.RawOffset == 0)
119 Вызывает CHECK(Response.RawSize == Value.GetRawSize())
120 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
121 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944295"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0202

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 135 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0202(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 135–145

```
134 Захват лямбды — [&]
136 Вызывает UserDataAccumulator.fetch_xor(Response.UserData, std::memory_order_relaxed)
137 Вызывает CHECK(Response.Status == EStatus::Ok)
138 Вызывает CHECK(Response.Name == Name)
139 Вызывает CHECK(Response.Key == Key)
140 Вызывает CHECK(Response.Id == ValueId)
141 Вызывает CHECK(Response.RawOffset == 0)
142 Вызывает CHECK(Response.RawSize == Value.GetRawSize())
143 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
144 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944296"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0302

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 154 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0302(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 154–165

```
153 Захват лямбды — [&]
155 Вызывает CHECK(Response.Status == EStatus::Ok)
156 Вызывает CHECK(Response.UserData == UserData)
157 Вызывает CHECK(Response.Name == Name)
158 Вызывает CHECK(Response.Key == Key)
159 Вызывает CHECK(Response.Id == ValueId)
160 Вызывает CHECK(Response.RawOffset == 0)
161 Вызывает CHECK(Response.RawSize == Value.GetRawSize())
162 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
163 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
164 Вызывает CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash)
```

<a id="sym-944297"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0402

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 173 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0402(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 173–184

```
172 Захват лямбды — [&]
174 Вызывает CHECK(Response.Status == EStatus::Ok)
175 Вызывает CHECK(Response.UserData == UserData)
176 Вызывает CHECK(Response.Name == Name)
177 Вызывает CHECK(Response.Key == Key)
178 Вызывает CHECK(Response.Id == ValueId)
179 Вызывает CHECK(Response.RawOffset == 0)
180 Вызывает CHECK(Response.RawSize == Value.GetRawSize())
181 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
182 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
183 Вызывает CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash)
```

<a id="sym-944298"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0502

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 192 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0502(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 192–202

```
191 Захват лямбды — [&]
193 Вызывает CHECK(Response.Status == EStatus::Error)
194 Вызывает CHECK(Response.UserData == UserData)
195 Вызывает CHECK(Response.Name == Name)
196 Вызывает CHECK(Response.Key == Key)
197 Вызывает CHECK(Response.Id == ValueId)
198 Вызывает CHECK(Response.RawOffset == 0)
199 Вызывает CHECK(Response.RawSize == 0)
200 Вызывает CHECK(Response.RawHash.IsZero())
201 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944299"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0602

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 210 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0602(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 210–220

```
209 Захват лямбды — [&]
211 Вызывает CHECK(Response.Status == EStatus::Error)
212 Вызывает CHECK(Response.UserData == UserData)
213 Вызывает CHECK(Response.Name == Name)
214 Вызывает CHECK(Response.Key == GetMissingKey())
215 Вызывает CHECK(Response.Id == ValueId)
216 Вызывает CHECK(Response.RawOffset == 0)
217 Вызывает CHECK(Response.RawSize == 0)
218 Вызывает CHECK(Response.RawHash.IsZero())
219 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944300"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0702

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 229 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0702(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 229–239

```
228 Захват лямбды — [&]
230 Вызывает CHECK(Response.Status == EStatus::Error)
231 Вызывает CHECK(Response.UserData == UserData)
232 Вызывает CHECK(Response.Name == Name)
233 Вызывает CHECK(Response.Key == Key)
234 Вызывает CHECK(Response.Id == GetMissingId())
235 Вызывает CHECK(Response.RawOffset == 0)
236 Вызывает CHECK(Response.RawSize == 0)
237 Вызывает CHECK(Response.RawHash.IsZero())
238 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944301"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0802

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 253 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0802(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [&]
254 Вызывает CHECK(Response.Status == EStatus::Ok)
255 Вызывает CHECK(Response.UserData == UserData)
256 Вызывает CHECK(Response.Name == Name)
257 Вызывает CHECK(Response.Key == Key)
258 Вызывает CHECK(Response.Id == ValueId)
259 Вызывает CHECK(Response.RawOffset == 256 * 1024)
260 Вызывает CHECK(Response.RawSize == 512 * 1024)
261 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
262 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944302"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0902

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 273 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0902(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 273–283

```
272 Захват лямбды — [&]
274 Вызывает CHECK(Response.Status == EStatus::Ok)
275 Вызывает CHECK(Response.UserData == UserData)
276 Вызывает CHECK(Response.Name == Name)
277 Вызывает CHECK(Response.Key == Key)
278 Вызывает CHECK(Response.Id == ValueId)
279 Вызывает CHECK(Response.RawOffset == 256 * 1024)
280 Вызывает CHECK(Response.RawSize == 512 * 1024)
281 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
282 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944303"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0a02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 293 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0a02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 293–303

```
292 Захват лямбды — [&]
294 Вызывает CHECK(Response.Status == EStatus::Error)
295 Вызывает CHECK(Response.UserData == UserData)
296 Вызывает CHECK(Response.Name == Name)
297 Вызывает CHECK(Response.Key == Key)
298 Вызывает CHECK(Response.Id == ValueId)
299 Вызывает CHECK(Response.RawOffset == 256 * 1024)
300 Вызывает CHECK(Response.RawSize == 0)
301 Вызывает CHECK(Response.RawHash.IsZero())
302 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944304"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0b02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 312 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0b02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 312–323

```
311 Захват лямбды — [&]
313 Вызывает CHECK(Response.Status == EStatus::Ok)
314 Вызывает CHECK(Response.UserData == UserData)
315 Вызывает CHECK(Response.Name == Name)
316 Вызывает CHECK(Response.Key == Key)
317 Вызывает CHECK(Response.Id == ValueId)
318 Вызывает CHECK(Response.RawOffset == 256 * 1024)
319 Вызывает CHECK(Response.RawSize == 512 * 1024)
320 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
321 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
322 Вызывает CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset))
```

<a id="sym-944305"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0c02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 332 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0c02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 332–343

```
331 Захват лямбды — [&]
333 Вызывает CHECK(Response.Status == EStatus::Ok)
334 Вызывает CHECK(Response.UserData == UserData)
335 Вызывает CHECK(Response.Name == Name)
336 Вызывает CHECK(Response.Key == Key)
337 Вызывает CHECK(Response.Id == ValueId)
338 Вызывает CHECK(Response.RawOffset == 256 * 1024)
339 Вызывает CHECK(Response.RawSize == 512 * 1024)
340 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
341 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
342 Вызывает CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset))
```

<a id="sym-944306"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0d02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 352 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0d02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 352–363

```
351 Захват лямбды — [&]
353 Вызывает CHECK(Response.Status == EStatus::Ok)
354 Вызывает CHECK(Response.UserData == UserData)
355 Вызывает CHECK(Response.Name == Name)
356 Вызывает CHECK(Response.Key == Key)
357 Вызывает CHECK(Response.Id == ValueId)
358 Вызывает CHECK(Response.RawOffset == Value.GetRawSize() - 16 * 1024)
359 Вызывает CHECK(Response.RawSize == 16 * 1024)
360 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
361 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
362 Вызывает CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset))
```

<a id="sym-944307"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0e02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 373 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0e02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 373–383

```
372 Захват лямбды — [&]
374 Вызывает CHECK(Response.Status == EStatus::Ok)
375 Вызывает CHECK(Response.UserData == UserData)
376 Вызывает CHECK(Response.Name == Name)
377 Вызывает CHECK(Response.Key == Key)
378 Вызывает CHECK(Response.Id == ValueId)
379 Вызывает CHECK(Response.RawOffset == Value.GetRawSize() - 16 * 1024)
380 Вызывает CHECK(Response.RawSize == 16 * 1024)
381 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
382 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944308"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0f02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 391 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb0f02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 391–402

```
390 Захват лямбды — [&]
392 Вызывает CHECK(Response.Status == EStatus::Ok)
393 Вызывает CHECK(Response.UserData == UserData)
394 Вызывает CHECK(Response.Name == Name)
395 Вызывает CHECK(Response.Key == Key)
396 Вызывает CHECK(Response.Id == ValueId)
397 Вызывает CHECK(Response.RawOffset == 1024 * 1024 * 1024)
398 Вызывает CHECK(Response.RawSize == 0)
399 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
400 Вызывает CHECK(Response.RawData)
401 Вызывает CHECK(Response.RawData.GetSize() == 0)
```

<a id="sym-944309"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb1002

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 412 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb1002(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 412–422

```
411 Захват лямбды — [&]
413 Вызывает CHECK(Response.Status == EStatus::Ok)
414 Вызывает CHECK(Response.UserData == UserData)
415 Вызывает CHECK(Response.Name == Name)
416 Вызывает CHECK(Response.Key == Key)
417 Вызывает CHECK(Response.Id == ValueId)
418 Вызывает CHECK(Response.RawOffset == 1024 * 1024 * 1024)
419 Вызывает CHECK(Response.RawSize == 0)
420 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
421 Вызывает CHECK(Response.RawData.IsNull())
```

<a id="sym-944310"></a>

## UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb1102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 434 · function

```
UE::DerivedData::CacheStoreTest::TestCacheChunks::__anonf655d7eb1102(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 434–445

```
433 Захват лямбды — [&]
435 Вызывает CHECK(Response.Status == EStatus::Ok)
436 Вызывает CHECK((Response.UserData & ~uint64(1)) == UserData)
437 Вызывает CHECK(Response.Name == Name)
438 Вызывает CHECK(Response.Key == Key)
439 Вызывает CHECK(Response.Id == ValueId)
440 Вызывает CHECK(Response.RawOffset == ((1 + 2 * (Response.UserData & 1)) * 256 + 128) * 1024)
441 Вызывает CHECK(Response.RawSize == 512 * 1024)
442 Вызывает CHECK(Response.RawHash == Value.GetRawHash())
443 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
444 Вызывает CHECK(CheckSequentialIntegerBufferRange(Response.RawData, Response.RawOffset))
```

<a id="sym-944311"></a>

## UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 456 · prototype

```
UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS(ETestCacheValuesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-944312"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 458 · function

```
void UE::DerivedData::CacheStoreTest::TestCacheValues(ICache & Cache,ETestCacheValuesFlags Flags=ETestCacheValuesFlags::None,const uint32 ValueCount=4* 1024* 1024)
```

AST · строки 458–597

```
460 Объявляет — const FValue Value(MakeSequentialIntegerBuffer(ValueCount));
462 Объявляет — const uint64 UserData = 0xfedcba9876543210;
463 Объявляет — const FSharedString Name(TEXTVIEW("Values"));
464 Объявляет — const FCacheKey Key = CreateKeyFromGuid("091714ca-5136-438d-a2c8-0304cc6c54e6", ValueCount);
466 Если (!EnumHasAnyFlags(Flags, ETestCacheValuesFlags::SkipPutMissingData))
468   Вызывает INFO("Put Value w/o Data")
469   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
470   Вызывает Cache.PutValue({{Name, Key, Value.RemoveData(), ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value == Value); CHECK_FALSE(Response.Value.HasData()); })
479   Вызывает BlockingOwner.Wait()
483 Вызывает INFO("Put Value")
484 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
485 Вызывает Cache.PutValue({{Name, Key, Value, ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value == Value); CHECK(Response.Value.HasData()); })
494 Вызывает BlockingOwner.Wait()
498 Вызывает INFO("Put Value SkipData")
499 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
500 Вызывает Cache.PutValue({{Name, Key, Value, ECachePolicy::Default | ECachePolicy::SkipData, UserData}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value == Value); CHECK_FALSE(Response.Value.HasData()); })
509 Вызывает BlockingOwner.Wait()
513 Вызывает INFO("Put Existing Value w/o Data")
514 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
515 Вызывает Cache.PutValue({{Name, Key, Value.RemoveData(), ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value == Value); CHECK(Response.Value.HasData()); })
524 Вызывает BlockingOwner.Wait()
528 Вызывает INFO("Get Value Hash + Size")
529 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
530 Вызывает Cache.GetValue({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData}}, BlockingOwner, [&](FCacheGetValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value.GetRawHash() == Value.GetRawHash()); CHECK(Response.Value.GetRawSize() == Value.GetRawSize()); CHECK_FALSE(Response.Value.HasData()); })
540 Вызывает BlockingOwner.Wait()
544 Вызывает INFO("Get Value Hash + Size Redundant Batch")
545 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
546 Объявляет — std::atomic<uint64> UserDataAccumulator = 0;
547 Вызывает Cache.GetValue( { {Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData}, {Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData + 1} }, BlockingOwner, [&](FCacheGetValueResponse&& Response) { UserDataAccumulator.fetch_xor(Response.UserData, std::memory_order_relaxed); CHECK(Response.Status == EStatus::Ok); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value.GetRawHash() == Value.GetRawHash()); CHECK(Response.Value.GetRawSize() == Value.GetRawSize()); CHECK_FALSE(Response.Value.HasData()); })
561 Вызывает BlockingOwner.Wait()
562 Вызывает CHECK(UserDataAccumulator == 1)
566 Вызывает INFO("Get Value")
567 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
568 Вызывает Cache.GetValue({{Name, Key, ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCacheGetValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == Key); CHECK(Response.Value.GetRawHash() == Value.GetRawHash()); CHECK(Response.Value.GetRawSize() == Value.GetRawSize()); CHECK(Response.Value.HasData()); })
578 Вызывает BlockingOwner.Wait()
582 Вызывает INFO("Get Missing Value")
583 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
584 Вызывает Cache.GetValue({{Name, GetMissingKey(), ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCacheGetValueResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Key == GetMissingKey()); CHECK(Response.Value == FValue::Null); })
592 Вызывает BlockingOwner.Wait()
595 Вызывает INFO("TestCacheValues()")
596 Вызывает TestCacheChunks(Cache, Key, {}, Value)
```

<a id="sym-944313"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1202

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 471 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1202(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 471–478

```
470 Захват лямбды — [&]
472 Вызывает CHECK(Response.Status == EStatus::Error)
473 Вызывает CHECK(Response.UserData == UserData)
474 Вызывает CHECK(Response.Name == Name)
475 Вызывает CHECK(Response.Key == Key)
476 Вызывает CHECK(Response.Value == Value)
477 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944314"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1302

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 486 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1302(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 486–493

```
485 Захват лямбды — [&]
487 Вызывает CHECK(Response.Status == EStatus::Ok)
488 Вызывает CHECK(Response.UserData == UserData)
489 Вызывает CHECK(Response.Name == Name)
490 Вызывает CHECK(Response.Key == Key)
491 Вызывает CHECK(Response.Value == Value)
492 Вызывает CHECK(Response.Value.HasData())
```

<a id="sym-944315"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1402

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 501 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1402(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 501–508

```
500 Захват лямбды — [&]
502 Вызывает CHECK(Response.Status == EStatus::Ok)
503 Вызывает CHECK(Response.UserData == UserData)
504 Вызывает CHECK(Response.Name == Name)
505 Вызывает CHECK(Response.Key == Key)
506 Вызывает CHECK(Response.Value == Value)
507 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944316"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1502

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 516 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1502(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 516–523

```
515 Захват лямбды — [&]
517 Вызывает CHECK(Response.Status == EStatus::Ok)
518 Вызывает CHECK(Response.UserData == UserData)
519 Вызывает CHECK(Response.Name == Name)
520 Вызывает CHECK(Response.Key == Key)
521 Вызывает CHECK(Response.Value == Value)
522 Вызывает CHECK(Response.Value.HasData())
```

<a id="sym-944317"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1602

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 531 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1602(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 531–539

```
530 Захват лямбды — [&]
532 Вызывает CHECK(Response.Status == EStatus::Ok)
533 Вызывает CHECK(Response.UserData == UserData)
534 Вызывает CHECK(Response.Name == Name)
535 Вызывает CHECK(Response.Key == Key)
536 Вызывает CHECK(Response.Value.GetRawHash() == Value.GetRawHash())
537 Вызывает CHECK(Response.Value.GetRawSize() == Value.GetRawSize())
538 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944318"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1702

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 552 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1702(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 552–560

```
551 Захват лямбды — [&]
553 Вызывает UserDataAccumulator.fetch_xor(Response.UserData, std::memory_order_relaxed)
554 Вызывает CHECK(Response.Status == EStatus::Ok)
555 Вызывает CHECK(Response.Name == Name)
556 Вызывает CHECK(Response.Key == Key)
557 Вызывает CHECK(Response.Value.GetRawHash() == Value.GetRawHash())
558 Вызывает CHECK(Response.Value.GetRawSize() == Value.GetRawSize())
559 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944319"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1802

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 569 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1802(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 569–577

```
568 Захват лямбды — [&]
570 Вызывает CHECK(Response.Status == EStatus::Ok)
571 Вызывает CHECK(Response.UserData == UserData)
572 Вызывает CHECK(Response.Name == Name)
573 Вызывает CHECK(Response.Key == Key)
574 Вызывает CHECK(Response.Value.GetRawHash() == Value.GetRawHash())
575 Вызывает CHECK(Response.Value.GetRawSize() == Value.GetRawSize())
576 Вызывает CHECK(Response.Value.HasData())
```

<a id="sym-944320"></a>

## UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1902

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 585 · function

```
UE::DerivedData::CacheStoreTest::TestCacheValues::__anonf655d7eb1902(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 585–591

```
584 Захват лямбды — [&]
586 Вызывает CHECK(Response.Status == EStatus::Error)
587 Вызывает CHECK(Response.UserData == UserData)
588 Вызывает CHECK(Response.Name == Name)
589 Вызывает CHECK(Response.Key == GetMissingKey())
590 Вызывает CHECK(Response.Value == FValue::Null)
```

<a id="sym-944321"></a>

## UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 605 · prototype

```
UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS(ETestCacheRecordsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-944322"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 607 · function

```
void UE::DerivedData::CacheStoreTest::TestCacheRecords(ICache & Cache,ETestCacheRecordsFlags Flags=ETestCacheRecordsFlags::None)
```

AST · строки 607–863

```
609 Объявляет — const FValueId ValueId = FValueId::FromName(ANSITEXTVIEW("Value"));
610 Объявляет — const FValueId Attachment1Id = FValueId::FromName(ANSITEXTVIEW("Attachment1"));
611 Объявляет — const FValueId Attachment2Id = FValueId::FromName(ANSITEXTVIEW("Attachment2"));
612 Объявляет — const FValueId Attachment3Id = FValueId::FromName(ANSITEXTVIEW("Attachment3"));
613 Объявляет — const FValueId Attachment4Id = FValueId::FromName(ANSITEXTVIEW("Attachment4"));
615 Объявляет — const FValueWithId Value(ValueId, MakeSequentialIntegerBuffer(12 * 1024 * 1024));
616 Объявляет — const FValueWithId Attachment1(Attachment1Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({1}))));
617 Объявляет — const FValueWithId Attachment2(Attachment2Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({2, 3}))));
618 Объявляет — const FValueWithId Attachment3(Attachment3Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({3, 4, 5}))));
619 Объявляет — const FValueWithId Attachment4(Attachment4Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({4, 5, 6, 7}))));
621 Объявляет — const FCbObject Meta = CreateMeta("Value");
623 Объявляет — const uint64 UserData = 0xfedcba9876543210;
624 Объявляет — const FSharedString Name(TEXTVIEW("Records"));
625 Объявляет — const FCacheKey Key = CreateKeyFromGuid("ff173633-71e9-4960-a683-470c77abaa6a");
627 Объявляет — const FCacheRecord Record = [&] { FCacheRecordBuilder RecordBuilder(Key); RecordBuilder.AddValue(Value); RecordBuilder.AddValue(Attachment1); RecordBuilder.AddValue(Attachment2); RecordBuilder.AddValue(Attachment3); RecordBuilder.AddValue(Attachment4); RecordBuilder.SetMeta(CopyTemp(Meta)); return RecordBuilder.Build(); }();
639 Если (!EnumHasAnyFlags(Flags, ETestCacheRecordsFlags::SkipPutMissingData))
641   Вызывает INFO("Put Record w/o Meta+Data")
642   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
643   Вызывает Cache.Put({{Name, ApplySkipPolicy(Record, ECachePolicy::SkipMeta | ECachePolicy::SkipData), ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK_FALSE(Response.Record.GetMeta()); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); })
660   Вызывает BlockingOwner.Wait()
664 Вызывает INFO("Put Record")
665 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
666 Вызывает Cache.Put({{Name, Record, ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithData(Response.Record, Attachment3)); CHECK(HasValueWithData(Response.Record, Attachment4)); })
683 Вызывает BlockingOwner.Wait()
687 Вызывает INFO("Put Record SkipMeta")
688 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
689 Вызывает Cache.Put({{Name, Record, ECachePolicy::Default | ECachePolicy::SkipMeta, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK_FALSE(Response.Record.GetMeta()); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithData(Response.Record, Attachment3)); CHECK(HasValueWithData(Response.Record, Attachment4)); })
706 Вызывает BlockingOwner.Wait()
710 Вызывает INFO("Put Record SkipData")
711 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
712 Вызывает Cache.Put({{Name, Record, ECachePolicy::Default | ECachePolicy::SkipData, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); })
729 Вызывает BlockingOwner.Wait()
733 Вызывает INFO("Put Existing Record w/o Meta+Data")
734 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
735 Вызывает Cache.Put({{Name, ApplySkipPolicy(Record, ECachePolicy::SkipMeta | ECachePolicy::SkipData), ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithData(Response.Record, Attachment3)); CHECK(HasValueWithData(Response.Record, Attachment4)); })
752 Вызывает BlockingOwner.Wait()
756 Вызывает INFO("Get Record Hash + Size")
757 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
758 Вызывает Cache.Get({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); CHECK(Response.Record.GetMeta().Equals(Meta)); })
772 Вызывает BlockingOwner.Wait()
776 Вызывает INFO("Get Record Hash + Size Redundant Batch")
777 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
778 Объявляет — std::atomic<uint64> UserDataAccumulator = 0;
779 Вызывает Cache.Get( { {Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData}, {Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData + 1} }, BlockingOwner, [&](FCacheGetResponse&& Response) { UserDataAccumulator.fetch_xor(Response.UserData, std::memory_order_relaxed); CHECK(Response.Status == EStatus::Ok); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); CHECK(Response.Record.GetMeta().Equals(Meta)); })
797 Вызывает BlockingOwner.Wait()
798 Вызывает CHECK(UserDataAccumulator == 1)
802 Вызывает INFO("Get Record")
803 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
804 Вызывает Cache.Get({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipMeta, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithData(Response.Record, Attachment3)); CHECK(HasValueWithData(Response.Record, Attachment4)); CHECK_FALSE(Response.Record.GetMeta()); })
818 Вызывает BlockingOwner.Wait()
822 Вызывает INFO("Get Record w/ Skipped/Ignored Values")
823 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::Default);
824 Вызывает PolicyBuilder.AddValuePolicy(ValueId, ECachePolicy::Default | ECachePolicy::SkipData)
825 Вызывает PolicyBuilder.AddValuePolicy(Attachment1Id, ECachePolicy::None)
826 Вызывает PolicyBuilder.AddValuePolicy(Attachment2Id, ECachePolicy::None)
827 Вызывает PolicyBuilder.AddValuePolicy(Attachment3Id, ECachePolicy::None)
828 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
829 Вызывает Cache.Get({{Name, Key, PolicyBuilder.Build(), UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithData(Response.Record, Attachment4)); CHECK(Response.Record.GetMeta().Equals(Meta)); })
843 Вызывает BlockingOwner.Wait()
847 Вызывает INFO("Get Missing Record")
848 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
849 Вызывает Cache.Get({{Name, GetMissingKey(), ECachePolicy::Default, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == GetMissingKey()); CHECK(Response.Record.GetValues().IsEmpty()); CHECK_FALSE(Response.Record.GetMeta()); })
858 Вызывает BlockingOwner.Wait()
861 Вызывает INFO("TestCacheRecords()")
862 Вызывает TestCacheChunks(Cache, Key, ValueId, Value)
```

<a id="sym-944323"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1a02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 628 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1a02
```

Лямбда AST · строки 628–637

```
627 Захват лямбды — [&]
629 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
630 Вызывает RecordBuilder.AddValue(Value)
631 Вызывает RecordBuilder.AddValue(Attachment1)
632 Вызывает RecordBuilder.AddValue(Attachment2)
633 Вызывает RecordBuilder.AddValue(Attachment3)
634 Вызывает RecordBuilder.AddValue(Attachment4)
635 Вызывает RecordBuilder.SetMeta(CopyTemp(Meta))
636 Возвращает RecordBuilder.Build()
```

<a id="sym-944324"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1b02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 644 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1b02(FCachePutResponse&& Response)
```

Лямбда AST · строки 644–659

```
643 Захват лямбды — [&]
645 Вызывает CHECK(Response.Status == EStatus::Error)
646 Вызывает CHECK(Response.UserData == UserData)
647 Вызывает CHECK(Response.Name == Name)
648 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
649 Вызывает CHECK(Response.Key == Key)
650 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
651 Вызывает CHECK(Response.Record.GetKey() == Key)
652 Вызывает CHECK_FALSE(Response.Record.GetMeta())
653 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
654 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
655 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
656 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
657 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
658 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
```

<a id="sym-944325"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1c02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 667 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1c02(FCachePutResponse&& Response)
```

Лямбда AST · строки 667–682

```
666 Захват лямбды — [&]
668 Вызывает CHECK(Response.Status == EStatus::Ok)
669 Вызывает CHECK(Response.UserData == UserData)
670 Вызывает CHECK(Response.Name == Name)
671 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
672 Вызывает CHECK(Response.Key == Key)
673 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
674 Вызывает CHECK(Response.Record.GetKey() == Key)
675 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
676 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
677 Вызывает CHECK(HasValueWithData(Response.Record, Value))
678 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
679 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
680 Вызывает CHECK(HasValueWithData(Response.Record, Attachment3))
681 Вызывает CHECK(HasValueWithData(Response.Record, Attachment4))
```

<a id="sym-944326"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1d02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 690 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1d02(FCachePutResponse&& Response)
```

Лямбда AST · строки 690–705

```
689 Захват лямбды — [&]
691 Вызывает CHECK(Response.Status == EStatus::Ok)
692 Вызывает CHECK(Response.UserData == UserData)
693 Вызывает CHECK(Response.Name == Name)
694 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
695 Вызывает CHECK(Response.Key == Key)
696 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
697 Вызывает CHECK(Response.Record.GetKey() == Key)
698 Вызывает CHECK_FALSE(Response.Record.GetMeta())
699 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
700 Вызывает CHECK(HasValueWithData(Response.Record, Value))
701 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
702 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
703 Вызывает CHECK(HasValueWithData(Response.Record, Attachment3))
704 Вызывает CHECK(HasValueWithData(Response.Record, Attachment4))
```

<a id="sym-944327"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1e02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 713 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1e02(FCachePutResponse&& Response)
```

Лямбда AST · строки 713–728

```
712 Захват лямбды — [&]
714 Вызывает CHECK(Response.Status == EStatus::Ok)
715 Вызывает CHECK(Response.UserData == UserData)
716 Вызывает CHECK(Response.Name == Name)
717 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
718 Вызывает CHECK(Response.Key == Key)
719 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
720 Вызывает CHECK(Response.Record.GetKey() == Key)
721 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
722 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
723 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
724 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
725 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
726 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
727 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
```

<a id="sym-944328"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1f02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 736 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb1f02(FCachePutResponse&& Response)
```

Лямбда AST · строки 736–751

```
735 Захват лямбды — [&]
737 Вызывает CHECK(Response.Status == EStatus::Ok)
738 Вызывает CHECK(Response.UserData == UserData)
739 Вызывает CHECK(Response.Name == Name)
740 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
741 Вызывает CHECK(Response.Key == Key)
742 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
743 Вызывает CHECK(Response.Record.GetKey() == Key)
744 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
745 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
746 Вызывает CHECK(HasValueWithData(Response.Record, Value))
747 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
748 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
749 Вызывает CHECK(HasValueWithData(Response.Record, Attachment3))
750 Вызывает CHECK(HasValueWithData(Response.Record, Attachment4))
```

<a id="sym-944329"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2002

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 759 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2002(FCacheGetResponse&& Response)
```

Лямбда AST · строки 759–771

```
758 Захват лямбды — [&]
760 Вызывает CHECK(Response.Status == EStatus::Ok)
761 Вызывает CHECK(Response.UserData == UserData)
762 Вызывает CHECK(Response.Name == Name)
763 Вызывает CHECK(Response.Record.GetKey() == Key)
764 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
765 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
766 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
767 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
768 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
769 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
770 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944330"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 784 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2102(FCacheGetResponse&& Response)
```

Лямбда AST · строки 784–796

```
783 Захват лямбды — [&]
785 Вызывает UserDataAccumulator.fetch_xor(Response.UserData, std::memory_order_relaxed)
786 Вызывает CHECK(Response.Status == EStatus::Ok)
787 Вызывает CHECK(Response.Name == Name)
788 Вызывает CHECK(Response.Record.GetKey() == Key)
789 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
790 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
791 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
792 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
793 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
794 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
795 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944331"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2202

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 805 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2202(FCacheGetResponse&& Response)
```

Лямбда AST · строки 805–817

```
804 Захват лямбды — [&]
806 Вызывает CHECK(Response.Status == EStatus::Ok)
807 Вызывает CHECK(Response.UserData == UserData)
808 Вызывает CHECK(Response.Name == Name)
809 Вызывает CHECK(Response.Record.GetKey() == Key)
810 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
811 Вызывает CHECK(HasValueWithData(Response.Record, Value))
812 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
813 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
814 Вызывает CHECK(HasValueWithData(Response.Record, Attachment3))
815 Вызывает CHECK(HasValueWithData(Response.Record, Attachment4))
816 Вызывает CHECK_FALSE(Response.Record.GetMeta())
```

<a id="sym-944332"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2302

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 830 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2302(FCacheGetResponse&& Response)
```

Лямбда AST · строки 830–842

```
829 Захват лямбды — [&]
831 Вызывает CHECK(Response.Status == EStatus::Ok)
832 Вызывает CHECK(Response.UserData == UserData)
833 Вызывает CHECK(Response.Name == Name)
834 Вызывает CHECK(Response.Record.GetKey() == Key)
835 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
836 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
837 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
838 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
839 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
840 Вызывает CHECK(HasValueWithData(Response.Record, Attachment4))
841 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944333"></a>

## UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2402

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 850 · function

```
UE::DerivedData::CacheStoreTest::TestCacheRecords::__anonf655d7eb2402(FCacheGetResponse&& Response)
```

Лямбда AST · строки 850–857

```
849 Захват лямбды — [&]
851 Вызывает CHECK(Response.Status == EStatus::Error)
852 Вызывает CHECK(Response.UserData == UserData)
853 Вызывает CHECK(Response.Name == Name)
854 Вызывает CHECK(Response.Record.GetKey() == GetMissingKey())
855 Вызывает CHECK(Response.Record.GetValues().IsEmpty())
856 Вызывает CHECK_FALSE(Response.Record.GetMeta())
```

<a id="sym-944334"></a>

## UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 871 · prototype

```
UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS(ETestPartialCacheRecordsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-944335"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 873 · function

```
void UE::DerivedData::CacheStoreTest::TestPartialCacheRecords(ICache & Cache,ETestPartialCacheRecordsFlags Flags=ETestPartialCacheRecordsFlags::None)
```

AST · строки 873–1116

```
875 Объявляет — const FValueId ValueId = FValueId::FromName(ANSITEXTVIEW("Value"));
876 Объявляет — const FValueId Attachment1Id = FValueId::FromName(ANSITEXTVIEW("Attachment1"));
877 Объявляет — const FValueId Attachment2Id = FValueId::FromName(ANSITEXTVIEW("Attachment2"));
878 Объявляет — const FValueId Attachment3Id = FValueId::FromName(ANSITEXTVIEW("Attachment3"));
879 Объявляет — const FValueId Attachment4Id = FValueId::FromName(ANSITEXTVIEW("Attachment4"));
881 Объявляет — const FValueWithId Value(ValueId, MakeSequentialIntegerBuffer(16 * 1024 * 1024));
882 Объявляет — const FValueWithId Attachment1(Attachment1Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({5}))));
883 Объявляет — const FValueWithId Attachment2(Attachment2Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({6, 5}))));
884 Объявляет — const FValueWithId Attachment3(Attachment3Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({7, 6, 5}))));
885 Объявляет — const FValueWithId Attachment4(Attachment4Id, FValue::Compress(FSharedBuffer::MakeView(MakeMemoryView<uint8>({8, 7, 6, 5}))));
887 Объявляет — const FCbObject Meta = CreateMeta("Value");
889 Объявляет — const uint64 UserData = 0xfedcba9876543210;
890 Объявляет — const FSharedString Name(TEXTVIEW("PartialRecords"));
891 Объявляет — const FCacheKey Key = CreateKeyFromGuid("5d077783-8ecc-400a-bb65-168345d4f7a7");
894 Вызывает INFO("Put Record w/ No Values")
895 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
896 Вызывает RecordBuilder.AddValue(Value.RemoveData())
897 Вызывает RecordBuilder.AddValue(Attachment1.RemoveData())
898 Вызывает RecordBuilder.AddValue(Attachment2.RemoveData())
899 Вызывает RecordBuilder.AddValue(Attachment3.RemoveData())
900 Вызывает RecordBuilder.AddValue(Attachment4.RemoveData())
901 Вызывает RecordBuilder.SetMeta(CopyTemp(Meta))
902 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
903 Вызывает Cache.Put({{Name, RecordBuilder.Build(), ECachePolicy::Default | ECachePolicy::PartialRecord, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); })
920 Вызывает BlockingOwner.Wait()
924 Вызывает INFO("Put Record w/ Value+Attachment1+Attachment2")
925 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
926 Вызывает RecordBuilder.AddValue(Value)
927 Вызывает RecordBuilder.AddValue(Attachment1)
928 Вызывает RecordBuilder.AddValue(Attachment2)
929 Вызывает RecordBuilder.AddValue(Attachment3.RemoveData())
930 Вызывает RecordBuilder.AddValue(Attachment4.RemoveData())
931 Вызывает RecordBuilder.SetMeta(CopyTemp(Meta))
932 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
933 Вызывает Cache.Put({{Name, RecordBuilder.Build(), ECachePolicy::Default | ECachePolicy::PartialRecord, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); })
950 Вызывает BlockingOwner.Wait()
954 Вызывает INFO("Put Record w/ Attachment2+Attachment3")
955 Объявляет — const FCbObject NewMeta = EnumHasAnyFlags(Flags, ETestPartialCacheRecordsFlags::SkipMetaDiff) ? Meta : CreateMeta("NewValue");
956 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
957 Вызывает RecordBuilder.AddValue(Value.RemoveData())
958 Вызывает RecordBuilder.AddValue(Attachment1.RemoveData())
959 Вызывает RecordBuilder.AddValue(Attachment2)
960 Вызывает RecordBuilder.AddValue(Attachment3)
961 Вызывает RecordBuilder.AddValue(Attachment4.RemoveData())
962 Вызывает RecordBuilder.SetMeta(CopyTemp(NewMeta))
963 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
964 Вызывает Cache.Put({{Name, RecordBuilder.Build(), ECachePolicy::Default | ECachePolicy::PartialRecord, UserData}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); PRAGMA_DISABLE_DEPRECATION_WARNINGS; CHECK(Response.Key == Key); PRAGMA_ENABLE_DEPRECATION_WARNINGS; CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); })
980 Вызывает BlockingOwner.Wait()
984 Вызывает INFO("Get Record Hash + Size w/o PartialRecord")
985 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
986 Вызывает Cache.Get({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipData, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().IsEmpty()); CHECK_FALSE(Response.Record.GetMeta()); })
995 Вызывает BlockingOwner.Wait()
999 Вызывает INFO("Get Record w/o PartialRecord")
1000 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1001 Вызывает Cache.Get({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipMeta, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().IsEmpty()); CHECK_FALSE(Response.Record.GetMeta()); })
1010 Вызывает BlockingOwner.Wait()
1014 Вызывает INFO("Get Record Hash + Size")
1015 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1016 Вызывает Cache.Get({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipData | ECachePolicy::PartialRecord, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithNoData(Response.Record, Attachment1)); CHECK(HasValueWithNoData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); CHECK(Response.Record.GetMeta().Equals(Meta)); })
1030 Вызывает BlockingOwner.Wait()
1034 Вызывает INFO("Get Record")
1035 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1036 Вызывает Cache.Get({{Name, Key, ECachePolicy::Default | ECachePolicy::SkipMeta | ECachePolicy::PartialRecord, UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().Num() == 5); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); CHECK_FALSE(Response.Record.GetMeta()); })
1050 Вызывает BlockingOwner.Wait()
1054 Вызывает INFO("Get Record w/ Skipped Value + Ignored Missing Value")
1055 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::Default);
1056 Вызывает PolicyBuilder.AddValuePolicy(Attachment3Id, ECachePolicy::Default | ECachePolicy::SkipData)
1057 Вызывает PolicyBuilder.AddValuePolicy(Attachment4Id, ECachePolicy::None)
1058 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1059 Вызывает Cache.Get({{Name, Key, PolicyBuilder.Build(), UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(HasValueWithData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); CHECK(Response.Record.GetMeta().Equals(Meta)); })
1072 Вызывает BlockingOwner.Wait()
1076 Вызывает INFO("Get Record w/ Default-Ignored Values + Required Values")
1077 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::None);
1078 Вызывает PolicyBuilder.AddValuePolicy(Attachment1Id, ECachePolicy::Default)
1079 Вызывает PolicyBuilder.AddValuePolicy(Attachment2Id, ECachePolicy::Default)
1080 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1081 Вызывает Cache.Get({{Name, Key, PolicyBuilder.Build(), UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(HasValueWithNoData(Response.Record, Value)); CHECK(HasValueWithData(Response.Record, Attachment1)); CHECK(HasValueWithData(Response.Record, Attachment2)); CHECK(HasValueWithNoData(Response.Record, Attachment3)); CHECK(HasValueWithNoData(Response.Record, Attachment4)); CHECK(Response.Record.GetMeta().Equals(Meta)); })
1094 Вызывает BlockingOwner.Wait()
1098 Вызывает INFO("Get Record w/ Default-Ignored Values + Required Missing Value")
1099 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::None);
1100 Вызывает PolicyBuilder.AddValuePolicy(Attachment4Id, ECachePolicy::Default)
1101 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1102 Вызывает Cache.Get({{Name, Key, PolicyBuilder.Build(), UserData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Error); CHECK(Response.UserData == UserData); CHECK(Response.Name == Name); CHECK(Response.Record.GetKey() == Key); CHECK(Response.Record.GetValues().IsEmpty()); CHECK_FALSE(Response.Record.GetMeta()); })
1111 Вызывает BlockingOwner.Wait()
1114 Вызывает INFO("TestPartialCacheRecords()")
1115 Вызывает TestCacheChunks(Cache, Key, ValueId, Value)
```

<a id="sym-944336"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2502

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 904 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2502(FCachePutResponse&& Response)
```

Лямбда AST · строки 904–919

```
903 Захват лямбды — [&]
905 Вызывает CHECK(Response.Status == EStatus::Ok)
906 Вызывает CHECK(Response.UserData == UserData)
907 Вызывает CHECK(Response.Name == Name)
908 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
909 Вызывает CHECK(Response.Key == Key)
910 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
911 Вызывает CHECK(Response.Record.GetKey() == Key)
912 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
913 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
914 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
915 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
916 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
917 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
918 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
```

<a id="sym-944337"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2602

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 934 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2602(FCachePutResponse&& Response)
```

Лямбда AST · строки 934–949

```
933 Захват лямбды — [&]
935 Вызывает CHECK(Response.Status == EStatus::Ok)
936 Вызывает CHECK(Response.UserData == UserData)
937 Вызывает CHECK(Response.Name == Name)
938 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
939 Вызывает CHECK(Response.Key == Key)
940 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
941 Вызывает CHECK(Response.Record.GetKey() == Key)
942 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
943 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
944 Вызывает CHECK(HasValueWithData(Response.Record, Value))
945 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
946 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
947 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
948 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
```

<a id="sym-944338"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2702

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 965 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2702(FCachePutResponse&& Response)
```

Лямбда AST · строки 965–979

```
964 Захват лямбды — [&]
966 Вызывает CHECK(Response.Status == EStatus::Ok)
967 Вызывает CHECK(Response.UserData == UserData)
968 Вызывает CHECK(Response.Name == Name)
969 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
970 Вызывает CHECK(Response.Key == Key)
971 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
972 Вызывает CHECK(Response.Record.GetKey() == Key)
973 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
974 Вызывает CHECK(HasValueWithData(Response.Record, Value))
975 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
976 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
977 Вызывает CHECK(HasValueWithData(Response.Record, Attachment3))
978 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
```

<a id="sym-944339"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2802

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 987 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2802(FCacheGetResponse&& Response)
```

Лямбда AST · строки 987–994

```
986 Захват лямбды — [&]
988 Вызывает CHECK(Response.Status == EStatus::Error)
989 Вызывает CHECK(Response.UserData == UserData)
990 Вызывает CHECK(Response.Name == Name)
991 Вызывает CHECK(Response.Record.GetKey() == Key)
992 Вызывает CHECK(Response.Record.GetValues().IsEmpty())
993 Вызывает CHECK_FALSE(Response.Record.GetMeta())
```

<a id="sym-944340"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2902

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1002 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2902(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1002–1009

```
1001 Захват лямбды — [&]
1003 Вызывает CHECK(Response.Status == EStatus::Error)
1004 Вызывает CHECK(Response.UserData == UserData)
1005 Вызывает CHECK(Response.Name == Name)
1006 Вызывает CHECK(Response.Record.GetKey() == Key)
1007 Вызывает CHECK(Response.Record.GetValues().IsEmpty())
1008 Вызывает CHECK_FALSE(Response.Record.GetMeta())
```

<a id="sym-944341"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2a02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1017 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2a02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1017–1029

```
1016 Захват лямбды — [&]
1018 Вызывает CHECK(Response.Status == EStatus::Error)
1019 Вызывает CHECK(Response.UserData == UserData)
1020 Вызывает CHECK(Response.Name == Name)
1021 Вызывает CHECK(Response.Record.GetKey() == Key)
1022 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
1023 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
1024 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment1))
1025 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment2))
1026 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
1027 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
1028 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944342"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2b02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1037 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2b02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1037–1049

```
1036 Захват лямбды — [&]
1038 Вызывает CHECK(Response.Status == EStatus::Error)
1039 Вызывает CHECK(Response.UserData == UserData)
1040 Вызывает CHECK(Response.Name == Name)
1041 Вызывает CHECK(Response.Record.GetKey() == Key)
1042 Вызывает CHECK(Response.Record.GetValues().Num() == 5)
1043 Вызывает CHECK(HasValueWithData(Response.Record, Value))
1044 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
1045 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
1046 Вызывает CHECK(HasValueWithData(Response.Record, Attachment3))
1047 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
1048 Вызывает CHECK_FALSE(Response.Record.GetMeta())
```

<a id="sym-944343"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2c02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1060 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2c02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1060–1071

```
1059 Захват лямбды — [&]
1061 Вызывает CHECK(Response.Status == EStatus::Ok)
1062 Вызывает CHECK(Response.UserData == UserData)
1063 Вызывает CHECK(Response.Name == Name)
1064 Вызывает CHECK(Response.Record.GetKey() == Key)
1065 Вызывает CHECK(HasValueWithData(Response.Record, Value))
1066 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
1067 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
1068 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
1069 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
1070 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944344"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2d02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1082 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2d02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1082–1093

```
1081 Захват лямбды — [&]
1083 Вызывает CHECK(Response.Status == EStatus::Ok)
1084 Вызывает CHECK(Response.UserData == UserData)
1085 Вызывает CHECK(Response.Name == Name)
1086 Вызывает CHECK(Response.Record.GetKey() == Key)
1087 Вызывает CHECK(HasValueWithNoData(Response.Record, Value))
1088 Вызывает CHECK(HasValueWithData(Response.Record, Attachment1))
1089 Вызывает CHECK(HasValueWithData(Response.Record, Attachment2))
1090 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment3))
1091 Вызывает CHECK(HasValueWithNoData(Response.Record, Attachment4))
1092 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944345"></a>

## UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2e02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1103 · function

```
UE::DerivedData::CacheStoreTest::TestPartialCacheRecords::__anonf655d7eb2e02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1103–1110

```
1102 Захват лямбды — [&]
1104 Вызывает CHECK(Response.Status == EStatus::Error)
1105 Вызывает CHECK(Response.UserData == UserData)
1106 Вызывает CHECK(Response.Name == Name)
1107 Вызывает CHECK(Response.Record.GetKey() == Key)
1108 Вызывает CHECK(Response.Record.GetValues().IsEmpty())
1109 Вызывает CHECK_FALSE(Response.Record.GetMeta())
```

<a id="sym-944346"></a>

## UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1125 · prototype

```
UE::DerivedData::CacheStoreTest::ENUM_CLASS_FLAGS(ETestCacheDeterminismFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-944347"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1127 · function

```
void UE::DerivedData::CacheStoreTest::TestCacheDeterminism(ICache & Cache,ETestCacheDeterminismFlags Flags=ETestCacheDeterminismFlags::None)
```

AST · строки 1127–1444

```
1129 Объявляет — const FValue Value(MakeSequentialIntegerBuffer(8 * 1024 * 1024));
1132 Объявляет — const int32 OtherValueExtraSize = 1 + (FGuid::NewGuid().D & 1023);
1133 Объявляет — const FValue OtherValue(MakeSequentialIntegerBuffer(8 * 1024 * 1024 + 1024));
1135 Объявляет — const FValueId ValueId = FValueId::FromName(ANSITEXTVIEW("Value"));
1136 Объявляет — const FValueId AttachmentId = FValueId::FromName(ANSITEXTVIEW("Attachment"));
1138 Объявляет — const FCbObject Meta = CreateMeta("Value");
1139 Объявляет — const FCbObject OtherMeta = CreateMeta("OtherValue");
1141 Объявляет — const FCacheKey RecordKey = CreateKeyFromGuid("8660fd50-a31c-4ea1-ace8-eb25b21b6db6", 0, EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::UniqueByComputerName) ? WriteToAnsiString<64>(FPlatformProcess::ComputerName()) : FAnsiStringView{});
1144 Объявляет — const auto PutOriginalRecordWithOverwrite = [&] { INFO("Put Original Record w/ Overwrite"); FCacheRecordBuilder RecordBuilder(RecordKey); RecordBuilder.AddValue(ValueId, Value); RecordBuilder.AddValue(AttachmentId, Value); FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::Store | ECachePolicy::SkipData); PolicyBuilder.AddValuePolicy(ValueId, ECachePolicy::Store | ECachePolicy::SkipData | ECachePolicy::NonDeterministic); RecordBuilder.SetMeta(CopyTemp(Meta)); FRequestOwner BlockingOwner(EPriority::Blocking); Cache.Put({{{TEXTVIEW("OriginalRecord")}, RecordBuilder.Build(), PolicyBuilder.Build()}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value))); CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value))); }); BlockingOwner.Wait(); };
1163 Вызывает PutOriginalRecordWithOverwrite()
1166 Вызывает INFO("Put Original Record w/ New Meta")
1167 Объявляет — FCacheRecordBuilder RecordBuilder(RecordKey);
1168 Вызывает RecordBuilder.AddValue(ValueId, Value)
1169 Вызывает RecordBuilder.AddValue(AttachmentId, Value)
1170 Вызывает RecordBuilder.SetMeta(CopyTemp(OtherMeta))
1171 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1172 Вызывает Cache.Put({{{TEXTVIEW("OriginalRecordCopy")}, RecordBuilder.Build()}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value))); CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value))); })
1179 Вызывает BlockingOwner.Wait()
1183 Вызывает INFO("Put Different Record")
1184 Объявляет — FCacheRecordBuilder RecordBuilder(RecordKey);
1185 Вызывает RecordBuilder.AddValue(ValueId, OtherValue)
1186 Вызывает RecordBuilder.AddValue(AttachmentId, Value)
1187 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1188 Вызывает Cache.Put({{{TEXTVIEW("DifferentRecord")}, RecordBuilder.Build()}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value))); CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value))); })
1195 Вызывает BlockingOwner.Wait()
1199 Вызывает INFO("Put Different Record w/ NonDeterministic Flag")
1200 Объявляет — FCacheRecordBuilder RecordBuilder(RecordKey);
1201 Вызывает RecordBuilder.AddValue(ValueId, OtherValue)
1202 Вызывает RecordBuilder.AddValue(AttachmentId, Value)
1203 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder;
1204 Вызывает PolicyBuilder.AddValuePolicy(ValueId, ECachePolicy::Default | ECachePolicy::NonDeterministic)
1205 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1206 Вызывает Cache.Put({{{TEXTVIEW("DifferentRecordIgnore")}, RecordBuilder.Build(), PolicyBuilder.Build()}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, Value))); CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value))); })
1213 Вызывает BlockingOwner.Wait()
1217 Вызывает INFO("Get Original Record")
1218 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1219 Вызывает Cache.Get({{{TEXTVIEW("OriginalRecord")}, RecordKey}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, Value))); CHECK(Response.Record.GetMeta().Equals(Meta)); })
1225 Вызывает BlockingOwner.Wait()
1228 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1230   Вызывает INFO("Put Different Record w/ Overwrite")
1231   Объявляет — FCacheRecordBuilder RecordBuilder(RecordKey);
1232   Вызывает RecordBuilder.AddValue(ValueId, OtherValue)
1233   Вызывает RecordBuilder.AddValue(AttachmentId, Value)
1234   Вызывает RecordBuilder.SetMeta(CopyTemp(OtherMeta))
1235   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1236   Вызывает Cache.Put({{{TEXTVIEW("DifferentRecordOverwrite")}, RecordBuilder.Build(), ECachePolicy::Store}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(OtherMeta)); CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, OtherValue))); CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value))); })
1243   Вызывает BlockingOwner.Wait()
1246 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1248   Вызывает INFO("Get Different Record")
1249   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1250   Вызывает Cache.Get({{{TEXTVIEW("DifferentRecord")}, RecordKey}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(OtherMeta)); CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, OtherValue))); CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value))); })
1257   Вызывает BlockingOwner.Wait()
1260 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1262   Вызывает INFO("Get Different Record Hash + Size")
1263   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1264   Вызывает Cache.Get({{{TEXTVIEW("DifferentRecord")}, RecordKey, ECachePolicy::Default | ECachePolicy::SkipData}}, BlockingOwner, [&](FCacheGetResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(OtherMeta)); CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, OtherValue))); CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value))); })
1271   Вызывает BlockingOwner.Wait()
1274 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1276   Вызывает INFO("Get Different Record Chunk")
1277   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1278   Вызывает Cache.GetChunks({{{TEXTVIEW("DifferentRecordChunk")}, RecordKey, ValueId}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Key == RecordKey); CHECK(Response.Id == ValueId); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == OtherValue.GetRawSize()); CHECK(Response.RawHash == OtherValue.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash); })
1289   Вызывает BlockingOwner.Wait()
1292 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1294   Вызывает INFO("Put Different Record w/o Overwrite")
1295   Объявляет — FCacheRecordBuilder RecordBuilder(RecordKey);
1296   Вызывает RecordBuilder.AddValue(ValueId, OtherValue)
1297   Вызывает RecordBuilder.AddValue(AttachmentId, Value)
1298   Вызывает RecordBuilder.SetMeta(CopyTemp(OtherMeta))
1299   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1300   Вызывает Cache.Put({{{TEXTVIEW("DifferentRecord")}, RecordBuilder.Build(), ECachePolicy::Default}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(OtherMeta)); CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, OtherValue))); CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value))); })
1307   Вызывает BlockingOwner.Wait()
1310 Вызывает PutOriginalRecordWithOverwrite()
1312 Объявляет — const FCacheKey ValueKey = CreateKeyFromGuid("926ae1e6-8ef8-4efa-8f15-83d6c0468909");
1314 Объявляет — const auto PutOriginalValueWithOverwrite = [&] { INFO("Put Original Value w/ Overwrite"); FRequestOwner BlockingOwner(EPriority::Blocking); Cache.PutValue({{{TEXTVIEW("OriginalValue")}, ValueKey, Value, ECachePolicy::Store | ECachePolicy::SkipData | ECachePolicy::NonDeterministic}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == Value); CHECK_FALSE(Response.Value.HasData()); }); BlockingOwner.Wait(); };
1326 Вызывает PutOriginalValueWithOverwrite()
1329 Вызывает INFO("Put Original Value")
1330 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1331 Вызывает Cache.PutValue({{{TEXTVIEW("OriginalValueCopy")}, ValueKey, Value}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == Value); CHECK_FALSE(Response.Value.HasData()); })
1337 Вызывает BlockingOwner.Wait()
1341 Вызывает INFO("Put Different Value")
1342 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1343 Вызывает Cache.PutValue({{{TEXTVIEW("DifferentValue")}, ValueKey, OtherValue}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == Value); CHECK_FALSE(Response.Value.HasData()); })
1349 Вызывает BlockingOwner.Wait()
1353 Вызывает INFO("Put Different Value w/ NonDeterministic Flag")
1354 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1355 Вызывает Cache.PutValue({{{TEXTVIEW("DifferentValueIgnore")}, ValueKey, OtherValue, ECachePolicy::Default | ECachePolicy::NonDeterministic}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == Value); CHECK(Response.Value.HasData()); })
1361 Вызывает BlockingOwner.Wait()
1365 Вызывает INFO("Get Original Value")
1366 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1367 Вызывает Cache.GetValue({{{TEXTVIEW("OriginalValue")}, ValueKey}}, BlockingOwner, [&](FCacheGetValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value.GetRawHash() == Value.GetRawHash()); })
1372 Вызывает BlockingOwner.Wait()
1375 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1377   Вызывает INFO("Put Different Value w/ Overwrite")
1378   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1379   Вызывает Cache.PutValue({{{TEXTVIEW("DifferentValueOverwrite")}, ValueKey, OtherValue, ECachePolicy::Store}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == OtherValue); CHECK(Response.Value.HasData()); })
1385   Вызывает BlockingOwner.Wait()
1388 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1390   Вызывает INFO("Get Different Value")
1391   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1392   Вызывает Cache.GetValue({{{TEXTVIEW("DifferentValue")}, ValueKey}}, BlockingOwner, [&OtherValue](FCacheGetValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value.GetRawHash() == OtherValue.GetRawHash()); })
1397   Вызывает BlockingOwner.Wait()
1400 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1402   Вызывает INFO("Get Different Value Hash + Size")
1403   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1404   Вызывает Cache.GetValue({{{TEXTVIEW("DifferentValue")}, ValueKey, ECachePolicy::Default | ECachePolicy::SkipData}}, BlockingOwner, [&OtherValue](FCacheGetValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value.GetRawHash() == OtherValue.GetRawHash()); })
1409   Вызывает BlockingOwner.Wait()
1412 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1414   Вызывает INFO("Get Different Value Chunk")
1415   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1416   Вызывает Cache.GetChunks({{{TEXTVIEW("DifferentValueChunk")}, ValueKey}}, BlockingOwner, [&](FCacheGetChunkResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Key == ValueKey); CHECK(Response.Id.IsNull()); CHECK(Response.RawOffset == 0); CHECK(Response.RawSize == OtherValue.GetRawSize()); CHECK(Response.RawHash == OtherValue.GetRawHash()); CHECK(Response.RawData.GetSize() == Response.RawSize); CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash); })
1427   Вызывает BlockingOwner.Wait()
1430 Если (!EnumHasAnyFlags(Flags, ETestCacheDeterminismFlags::SkipOverwrite))
1432   Вызывает INFO("Put Different Value w/o Overwrite")
1433   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1434   Вызывает Cache.PutValue({{{TEXTVIEW("DifferentValue")}, ValueKey, OtherValue, ECachePolicy::Default}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == OtherValue); CHECK(Response.Value.HasData()); })
1440   Вызывает BlockingOwner.Wait()
1443 Вызывает PutOriginalValueWithOverwrite()
```

<a id="sym-944348"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb2f02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1145 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb2f02
```

Лямбда AST · строки 1145–1162

```
1144 Захват лямбды — [&]
1146 Вызывает INFO("Put Original Record w/ Overwrite")
1147 Объявляет — FCacheRecordBuilder RecordBuilder(RecordKey);
1148 Вызывает RecordBuilder.AddValue(ValueId, Value)
1149 Вызывает RecordBuilder.AddValue(AttachmentId, Value)
1150 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::Store | ECachePolicy::SkipData);
1151 Вызывает PolicyBuilder.AddValuePolicy(ValueId, ECachePolicy::Store | ECachePolicy::SkipData | ECachePolicy::NonDeterministic)
1152 Вызывает RecordBuilder.SetMeta(CopyTemp(Meta))
1153 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1154 Вызывает Cache.Put({{{TEXTVIEW("OriginalRecord")}, RecordBuilder.Build(), PolicyBuilder.Build()}}, BlockingOwner, [&](FCachePutResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Record.GetMeta().Equals(Meta)); CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value))); CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value))); })
1161 Вызывает BlockingOwner.Wait()
```

<a id="sym-944349"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb2f02::__anonf655d7eb3002

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1155 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb2f02::__anonf655d7eb3002(FCachePutResponse&& Response)
```

Лямбда AST · строки 1155–1160

```
1154 Захват лямбды — [&]
1156 Вызывает CHECK(Response.Status == EStatus::Ok)
1157 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
1158 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value)))
1159 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944350"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1173 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3102(FCachePutResponse&& Response)
```

Лямбда AST · строки 1173–1178

```
1172 Захват лямбды — [&]
1174 Вызывает CHECK(Response.Status == EStatus::Ok)
1175 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
1176 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value)))
1177 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944351"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3202

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1189 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3202(FCachePutResponse&& Response)
```

Лямбда AST · строки 1189–1194

```
1188 Захват лямбды — [&]
1190 Вызывает CHECK(Response.Status == EStatus::Ok)
1191 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
1192 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, Value)))
1193 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944352"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3302

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1207 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3302(FCachePutResponse&& Response)
```

Лямбда AST · строки 1207–1212

```
1206 Захват лямбды — [&]
1208 Вызывает CHECK(Response.Status == EStatus::Ok)
1209 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
1210 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, Value)))
1211 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944353"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3402

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1220 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3402(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1220–1224

```
1219 Захват лямбды — [&]
1221 Вызывает CHECK(Response.Status == EStatus::Ok)
1222 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, Value)))
1223 Вызывает CHECK(Response.Record.GetMeta().Equals(Meta))
```

<a id="sym-944354"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3502

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1237 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3502(FCachePutResponse&& Response)
```

Лямбда AST · строки 1237–1242

```
1236 Захват лямбды — [&]
1238 Вызывает CHECK(Response.Status == EStatus::Ok)
1239 Вызывает CHECK(Response.Record.GetMeta().Equals(OtherMeta))
1240 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, OtherValue)))
1241 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944355"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3602

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1251 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3602(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1251–1256

```
1250 Захват лямбды — [&]
1252 Вызывает CHECK(Response.Status == EStatus::Ok)
1253 Вызывает CHECK(Response.Record.GetMeta().Equals(OtherMeta))
1254 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, OtherValue)))
1255 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944356"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3702

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1265 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3702(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1265–1270

```
1264 Захват лямбды — [&]
1266 Вызывает CHECK(Response.Status == EStatus::Ok)
1267 Вызывает CHECK(Response.Record.GetMeta().Equals(OtherMeta))
1268 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(ValueId, OtherValue)))
1269 Вызывает CHECK(HasValueWithNoData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944357"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3802

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1279 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3802(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 1279–1288

```
1278 Захват лямбды — [&]
1280 Вызывает CHECK(Response.Status == EStatus::Ok)
1281 Вызывает CHECK(Response.Key == RecordKey)
1282 Вызывает CHECK(Response.Id == ValueId)
1283 Вызывает CHECK(Response.RawOffset == 0)
1284 Вызывает CHECK(Response.RawSize == OtherValue.GetRawSize())
1285 Вызывает CHECK(Response.RawHash == OtherValue.GetRawHash())
1286 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
1287 Вызывает CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash)
```

<a id="sym-944358"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3902

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1301 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3902(FCachePutResponse&& Response)
```

Лямбда AST · строки 1301–1306

```
1300 Захват лямбды — [&]
1302 Вызывает CHECK(Response.Status == EStatus::Ok)
1303 Вызывает CHECK(Response.Record.GetMeta().Equals(OtherMeta))
1304 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(ValueId, OtherValue)))
1305 Вызывает CHECK(HasValueWithData(Response.Record, FValueWithId(AttachmentId, Value)))
```

<a id="sym-944359"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3a02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1315 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3a02
```

Лямбда AST · строки 1315–1325

```
1314 Захват лямбды — [&]
1316 Вызывает INFO("Put Original Value w/ Overwrite")
1317 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
1318 Вызывает Cache.PutValue({{{TEXTVIEW("OriginalValue")}, ValueKey, Value, ECachePolicy::Store | ECachePolicy::SkipData | ECachePolicy::NonDeterministic}}, BlockingOwner, [&](FCachePutValueResponse&& Response) { CHECK(Response.Status == EStatus::Ok); CHECK(Response.Value == Value); CHECK_FALSE(Response.Value.HasData()); })
1324 Вызывает BlockingOwner.Wait()
```

<a id="sym-944360"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3a02::__anonf655d7eb3b02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1319 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3a02::__anonf655d7eb3b02(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 1319–1323

```
1318 Захват лямбды — [&]
1320 Вызывает CHECK(Response.Status == EStatus::Ok)
1321 Вызывает CHECK(Response.Value == Value)
1322 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944361"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3c02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1332 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3c02(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 1332–1336

```
1331 Захват лямбды — [&]
1333 Вызывает CHECK(Response.Status == EStatus::Ok)
1334 Вызывает CHECK(Response.Value == Value)
1335 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944362"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3d02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1344 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3d02(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 1344–1348

```
1343 Захват лямбды — [&]
1345 Вызывает CHECK(Response.Status == EStatus::Ok)
1346 Вызывает CHECK(Response.Value == Value)
1347 Вызывает CHECK_FALSE(Response.Value.HasData())
```

<a id="sym-944363"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3e02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1356 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3e02(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 1356–1360

```
1355 Захват лямбды — [&]
1357 Вызывает CHECK(Response.Status == EStatus::Ok)
1358 Вызывает CHECK(Response.Value == Value)
1359 Вызывает CHECK(Response.Value.HasData())
```

<a id="sym-944364"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3f02

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1368 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb3f02(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 1368–1371

```
1367 Захват лямбды — [&]
1369 Вызывает CHECK(Response.Status == EStatus::Ok)
1370 Вызывает CHECK(Response.Value.GetRawHash() == Value.GetRawHash())
```

<a id="sym-944365"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4002

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1380 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4002(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 1380–1384

```
1379 Захват лямбды — [&]
1381 Вызывает CHECK(Response.Status == EStatus::Ok)
1382 Вызывает CHECK(Response.Value == OtherValue)
1383 Вызывает CHECK(Response.Value.HasData())
```

<a id="sym-944366"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4102

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1393 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 1393–1396

```
1392 Захват лямбды — [&OtherValue]
1394 Вызывает CHECK(Response.Status == EStatus::Ok)
1395 Вызывает CHECK(Response.Value.GetRawHash() == OtherValue.GetRawHash())
```

<a id="sym-944367"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4202

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1405 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4202(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 1405–1408

```
1404 Захват лямбды — [&OtherValue]
1406 Вызывает CHECK(Response.Status == EStatus::Ok)
1407 Вызывает CHECK(Response.Value.GetRawHash() == OtherValue.GetRawHash())
```

<a id="sym-944368"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4302

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1417 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4302(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 1417–1426

```
1416 Захват лямбды — [&]
1418 Вызывает CHECK(Response.Status == EStatus::Ok)
1419 Вызывает CHECK(Response.Key == ValueKey)
1420 Вызывает CHECK(Response.Id.IsNull())
1421 Вызывает CHECK(Response.RawOffset == 0)
1422 Вызывает CHECK(Response.RawSize == OtherValue.GetRawSize())
1423 Вызывает CHECK(Response.RawHash == OtherValue.GetRawHash())
1424 Вызывает CHECK(Response.RawData.GetSize() == Response.RawSize)
1425 Вызывает CHECK(FIoHash::HashBuffer(Response.RawData) == Response.RawHash)
```

<a id="sym-944369"></a>

## UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4402

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1435 · function

```
UE::DerivedData::CacheStoreTest::TestCacheDeterminism::__anonf655d7eb4402(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 1435–1439

```
1434 Захват лямбды — [&]
1436 Вызывает CHECK(Response.Status == EStatus::Ok)
1437 Вызывает CHECK(Response.Value == OtherValue)
1438 Вызывает CHECK(Response.Value.HasData())
```

<a id="sym-944370"></a>

## UE::DerivedData::Cache

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1458 · prototype

```
TUniquePtr<ICache> UE::DerivedData::Cache(CreateCache (Config))
```

Реализация для этой записи пока не установлена.

<a id="sym-944371"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1459 · function

```
UE::DerivedData::CHECKED_IF(Cache)
```

AST · строки 1459–1465

```
1461 Вызывает TestCacheValues(*Cache)
1462 Вызывает TestCacheRecords(*Cache)
1463 Вызывает TestPartialCacheRecords(*Cache)
1464 Вызывает TestCacheDeterminism(*Cache)
```

<a id="sym-944372"></a>

## UE::DerivedData::Append

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1474 · prototype

```
Config. UE::DerivedData::Append(CachePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-944373"></a>

## UE::DerivedData::Cache

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1477 · prototype

```
TUniquePtr<ICache> UE::DerivedData::Cache(CreateCache (Config))
```

Реализация для этой записи пока не установлена.

<a id="sym-944374"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1478 · function

```
UE::DerivedData::CHECKED_IF(Cache)
```

AST · строки 1478–1488

```
1481 Вызывает TestCacheValues(*Cache, ETestCacheValuesFlags::None, 8)
1482 Вызывает TestCacheValues(*Cache, ETestCacheValuesFlags::None, 8 * 1024)
1483 Вызывает TestCacheValues(*Cache, ETestCacheValuesFlags::None, 8 * 1024 * 1024)
1485 Вызывает TestCacheRecords(*Cache)
1486 Вызывает TestPartialCacheRecords(*Cache)
1487 Вызывает TestCacheDeterminism(*Cache)
```

<a id="sym-944375"></a>

## UE::DerivedData::IFileManager::Get

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1490 · prototype

```
UE::DerivedData::IFileManager::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-944376"></a>

## UE::DerivedData::Cache

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1496 · prototype

```
TUniquePtr<ICache> UE::DerivedData::Cache(CreateCache (Config))
```

Реализация для этой записи пока не установлена.

<a id="sym-944377"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1497 · function

```
UE::DerivedData::CHECKED_IF(Cache)
```

AST · строки 1497–1504

```
1499 Вызывает TestCacheValues(*Cache)
1501 Вызывает TestCacheRecords(*Cache, ETestCacheRecordsFlags::SkipPutMissingData)
1502 Вызывает TestPartialCacheRecords(*Cache, ETestPartialCacheRecordsFlags::SkipMetaDiff)
1503 Вызывает TestCacheDeterminism(*Cache)
```

<a id="sym-944378"></a>

## UE::DerivedData::Cache

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1526 · prototype

```
TUniquePtr<ICache> UE::DerivedData::Cache(CreateCache (Config))
```

Реализация для этой записи пока не установлена.

<a id="sym-944379"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1527 · function

```
UE::DerivedData::CHECKED_IF(Cache)
```

AST · строки 1527–1533

```
1529 Вызывает TestCacheValues(*Cache)
1530 Вызывает TestCacheRecords(*Cache)
1531 Вызывает TestPartialCacheRecords(*Cache)
1532 Вызывает TestCacheDeterminism(*Cache)
```

<a id="sym-944380"></a>

## UE::DerivedData::Cache

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1544 · prototype

```
TUniquePtr<ICache> UE::DerivedData::Cache(CreateCache (Config))
```

Реализация для этой записи пока не установлена.

<a id="sym-944381"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataCacheStoreTest.cpp, строка 1545 · function

```
UE::DerivedData::CHECKED_IF(Cache)
```

AST · строки 1545–1550

```
1547 Вызывает TestCacheValues(*Cache, ETestCacheValuesFlags::SkipPutMissingData)
1548 Вызывает TestCacheRecords(*Cache, ETestCacheRecordsFlags::SkipPutMissingData)
1549 Вызывает TestCacheDeterminism(*Cache, ETestCacheDeterminismFlags::UniqueByComputerName)
```

<a id="sym-944382"></a>

## UE::DerivedData::__anon79a4b1000102

Source/Developer/DerivedDataCache/Tests/DerivedDataConfigTest.cpp, строка 39 · function

```
UE::DerivedData::__anon79a4b1000102(const TCHAR* Input, const TCHAR* ExpectedName, const TCHAR* ExpectedConfig)
```

Лямбда AST · строки 39–49

```
38 Захват лямбды — []
40 Вызывает CAPTURE(Input)
41 Объявляет — FStringView Name, Config;
42 Объявляет — bool bOk = Config::TrySplitNameAndConfig(Input, Name, Config);
43 Вызывает CHECK(bOk == (ExpectedName && ExpectedConfig))
44 Если (bOk)
46   Вызывает CHECK(Name == ExpectedName)
47   Вызывает CHECK(Config == ExpectedConfig)
```

<a id="sym-944383"></a>

## UE::DerivedData::__anon79a4b1000202

Source/Developer/DerivedDataCache/Tests/DerivedDataConfigTest.cpp, строка 71 · function

```
bool UE::DerivedData::__anon79a4b1000202(const TCHAR* GraphNameOrConfig, const TCHAR* ExpectedConfig)
```

Лямбда AST · строки 71–77

```
70 Захват лямбды — []
72 Вызывает CAPTURE(GraphNameOrConfig)
73 Объявляет — TStringBuilder<1024> Config;
74 Объявляет — bool bFound = TryFindCacheGraphConfig(GraphNameOrConfig, Config);
75 Вызывает CHECK(Config.ToView() == MakeStringView(ExpectedConfig))
76 Возвращает bFound
```

<a id="sym-944384"></a>

## UE::DerivedData::__anon79a4b1000302

Source/Developer/DerivedDataCache/Tests/DerivedDataConfigTest.cpp, строка 118 · function

```
bool UE::DerivedData::__anon79a4b1000302(const TCHAR* StoreName, const TCHAR* GraphNameOrConfig, const TCHAR* ExpectedConfig)
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — []
119 Вызывает CAPTURE(StoreName, GraphNameOrConfig)
120 Объявляет — TStringBuilder<1024> Config;
121 Объявляет — bool bFound = TryFindCacheStoreConfig(StoreName, GraphNameOrConfig, Config);
122 Вызывает CHECK(Config.ToView() == MakeStringView(ExpectedConfig))
123 Возвращает bFound
```

<a id="sym-944385"></a>

## UE::DerivedData::ReverseObjectFields

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 19 · function

```
FCbField UE::DerivedData::ReverseObjectFields(const FCbField & MaybeObject)
```

AST · строки 19–39

```
21 Если (!MaybeObject.IsObject())
23   Возвращает MaybeObject
26 Объявляет — TArray<FCbField> Fields;
27 Перебор — for (const FCbField& Field : MaybeObject)
29   Вызывает Fields.Add(Field)
31 Объявляет — FCbWriter Writer;
32 Вызывает Writer.BeginObject()
33 Перебор — for (const FCbField& Field : ReverseIterate(Fields))
35   Вызывает Writer.AddField(Field.GetName(), ReverseObjectFields(Field))
37 Вызывает Writer.EndObject()
38 Возвращает Writer.Save()
```

<a id="sym-944386"></a>

## UE::DerivedData::__anond4edcf480102

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 46 · function

```
UE::DerivedData::__anond4edcf480102
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — []
47 Объявляет — TCbWriter<64> Writer;
48 Вызывает Writer.BeginObject()
49 Вызывает Writer.AddString(ANSITEXTVIEW("Key"), ANSITEXTVIEW("Value"))
50 Вызывает Writer.AddString(ANSITEXTVIEW("Name"), ANSITEXTVIEW("Test"))
51 Вызывает Writer.EndObject()
52 Возвращает Writer.Save().AsObject()
```

<a id="sym-944387"></a>

## UE::DerivedData::__anond4edcf480202

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 58 · function

```
UE::DerivedData::__anond4edcf480202
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — [&]
59 Объявляет — FCacheRecordBuilder Builder(Key);
60 Вызывает Builder.SetMeta(CopyTemp(Meta))
61 Вызывает Builder.AddValue(ValueId, Value)
62 Возвращает Builder.Build()
```

<a id="sym-944388"></a>

## UE::DerivedData::__anond4edcf480302

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 66 · function

```
UE::DerivedData::__anond4edcf480302
```

Лямбда AST · строки 66–70

```
65 Захват лямбды — [&]
67 Объявляет — FCacheRecordPolicyBuilder Builder(ECachePolicy::Local | ECachePolicy::SkipMeta | ECachePolicy::KeepAlive);
68 Вызывает Builder.AddValuePolicy(ValueId, ValuePolicy)
69 Возвращает Builder.Build()
```

<a id="sym-944389"></a>

## UE::DerivedData::__anond4edcf480402

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 79 · function

```
UE::DerivedData::__anond4edcf480402
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [&]
80 Объявляет — FCacheRecordBuilder Builder(Key);
81 Вызывает Builder.SetMeta(CopyTemp(DiffMeta))
82 Вызывает Builder.AddValue(ValueId, DiffValue)
83 Возвращает Builder.Build()
```

<a id="sym-944390"></a>

## UE::DerivedData::__anond4edcf480502

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 87 · function

```
FCbAttachment UE::DerivedData::__anond4edcf480502(const FIoHash& Hash)
```

Лямбда AST · строки 87–109

```
86 Захват лямбды — [&]
88 Если (Hash == Value.GetRawHash())
90   Возвращает FCbAttachment(Value.GetData())
92 Если (Hash == MetaHash)
94   Возвращает FCbAttachment(Meta)
96 Если (Hash == EmptyBufferHash)
98   Возвращает FCbAttachment(EmptyBuffer)
100 Если (Hash == DiffValue.GetRawHash())
102   Возвращает FCbAttachment(DiffValue.GetData())
104 Если (Hash == DiffMetaHash)
106   Возвращает FCbAttachment(DiffMeta)
108 Возвращает FCbAttachment()
```

<a id="sym-944391"></a>

## UE::DerivedData::__anond4edcf480602

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 112 · function

```
UE::DerivedData::__anond4edcf480602(FCbAttachment&& Attachment)
```

Лямбда AST · строки 112–115

```
111 Захват лямбды — [&]
113 Объявляет — const FIoHash Hash = Attachment.GetHash();
114 Вызывает CHECK((Hash == Value.GetRawHash() || Hash == MetaHash || Hash == EmptyBufferHash))
```

<a id="sym-944392"></a>

## UE::DerivedData::__anond4edcf480702

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 122 · function

```
UE::DerivedData::__anond4edcf480702
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [&]
123 Объявляет — TCbWriter<512> Writer;
124 Вызывает SaveToCompactBinary(Writer, Request, nullptr, SaveAttachment)
125 Возвращает Writer.Save()
```

<a id="sym-944393"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 132 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944394"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 133 · function

```
UE::DerivedData::CHECKED_IF(LoadedRequest)
```

AST · строки 133–141

```
135 Вызывает CHECK(LoadedRequest->Name == Request.Name)
136 Вызывает CHECK(LoadedRequest->Record.GetKey() == Request.Record.GetKey())
137 Вызывает CHECK_FALSE(LoadedRequest->Record.GetMeta())
138 Вызывает CHECK(LoadedRequest->Record.GetValue(ValueId) == Value)
139 Вызывает CHECK_FALSE(LoadedRequest->Record.GetValue(ValueId).HasData())
140 Вызывает CHECK(LoadedRequest->UserData == Request.UserData)
```

<a id="sym-944395"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 146 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,nullptr,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944396"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 147 · function

```
UE::DerivedData::CHECKED_IF(LoadedRequest)
```

AST · строки 147–155

```
149 Вызывает CHECK(LoadedRequest->Name == Request.Name)
150 Вызывает CHECK(LoadedRequest->Record.GetKey() == Request.Record.GetKey())
151 Вызывает CHECK(LoadedRequest->Record.GetMeta().Equals(Meta))
152 Вызывает CHECK(LoadedRequest->Record.GetValue(ValueId) == Value)
153 Вызывает CHECK(LoadedRequest->Record.GetValue(ValueId).HasData())
154 Вызывает CHECK(LoadedRequest->UserData == Request.UserData)
```

<a id="sym-944397"></a>

## UE::DerivedData::__anond4edcf480802

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 167 · function

```
UE::DerivedData::__anond4edcf480802
```

Лямбда AST · строки 167–171

```
166 Захват лямбды — [&]
168 Объявляет — TCbWriter<512> Writer;
169 Вызывает SaveToCompactBinary(Writer, Request, &Response)
170 Возвращает Writer.Save()
```

<a id="sym-944398"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 178 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944399"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 179 · function

```
UE::DerivedData::CHECKED_IF(LoadedResponse)
```

AST · строки 179–188

```
181 Вызывает CHECK(LoadedResponse->Name == Response.Name)
182 Вызывает CHECK(LoadedResponse->Record.GetKey() == Response.Record.GetKey())
183 Вызывает CHECK_FALSE(LoadedResponse->Record.GetMeta())
184 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId) == Value)
185 Вызывает CHECK_FALSE(LoadedResponse->Record.GetValue(ValueId).HasData())
186 Вызывает CHECK(LoadedResponse->UserData == Response.UserData)
187 Вызывает CHECK(LoadedResponse->Status == Response.Status)
```

<a id="sym-944400"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 194 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944401"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 195 · function

```
UE::DerivedData::CHECKED_IF(LoadedResponse)
```

AST · строки 195–204

```
197 Вызывает CHECK(LoadedResponse->Name == Response.Name)
198 Вызывает CHECK(LoadedResponse->Record.GetKey() == Response.Record.GetKey())
199 Вызывает CHECK(LoadedResponse->Record.GetMeta().Equals(Response.Record.GetMeta()))
200 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId) == Value)
201 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId).HasData())
202 Вызывает CHECK(LoadedResponse->UserData == Response.UserData)
203 Вызывает CHECK(LoadedResponse->Status == Response.Status)
```

<a id="sym-944402"></a>

## UE::DerivedData::__anond4edcf480902

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 216 · function

```
UE::DerivedData::__anond4edcf480902
```

Лямбда AST · строки 216–220

```
215 Захват лямбды — [&]
217 Объявляет — TCbWriter<512> Writer;
218 Вызывает SaveToCompactBinary(Writer, Request, &Response)
219 Возвращает Writer.Save()
```

<a id="sym-944403"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 226 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944404"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 227 · function

```
UE::DerivedData::CHECKED_IF(LoadedRequest)
```

AST · строки 227–235

```
229 Вызывает CHECK(LoadedRequest->Name == Request.Name)
230 Вызывает CHECK(LoadedRequest->Record.GetKey() == Request.Record.GetKey())
231 Вызывает CHECK(LoadedRequest->Record.GetMeta().Equals(Meta))
232 Вызывает CHECK(LoadedRequest->Record.GetValue(ValueId) == Value)
233 Вызывает CHECK(LoadedRequest->Record.GetValue(ValueId).HasData())
234 Вызывает CHECK(LoadedRequest->UserData == Request.UserData)
```

<a id="sym-944405"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 236 · function

```
UE::DerivedData::CHECKED_IF(LoadedResponse)
```

AST · строки 236–245

```
238 Вызывает CHECK(LoadedResponse->Name == Response.Name)
239 Вызывает CHECK(LoadedResponse->Record.GetKey() == Response.Record.GetKey())
240 Вызывает CHECK(LoadedResponse->Record.GetMeta().Equals(Response.Record.GetMeta()))
241 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId) == DiffValue)
242 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId).HasData())
243 Вызывает CHECK(LoadedResponse->UserData == Response.UserData)
244 Вызывает CHECK(LoadedResponse->Status == Response.Status)
```

<a id="sym-944406"></a>

## UE::DerivedData::__anond4edcf480a02

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 253 · function

```
UE::DerivedData::__anond4edcf480a02
```

Лямбда AST · строки 253–257

```
252 Захват лямбды — [&]
254 Объявляет — TCbWriter<512> Writer;
255 Вызывает SaveToCompactBinary(Writer, Request)
256 Возвращает Writer.Save()
```

<a id="sym-944407"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 262 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944408"></a>

## UE::DerivedData::__anond4edcf480b02

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 277 · function

```
UE::DerivedData::__anond4edcf480b02
```

Лямбда AST · строки 277–281

```
276 Захват лямбды — [&]
278 Объявляет — TCbWriter<512> Writer;
279 Вызывает SaveToCompactBinary(Writer, Request, &Response, SaveAttachment)
280 Возвращает Writer.Save()
```

<a id="sym-944409"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 288 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944410"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 289 · function

```
UE::DerivedData::CHECKED_IF(LoadedResponse)
```

AST · строки 289–298

```
291 Вызывает CHECK(LoadedResponse->Name == Response.Name)
292 Вызывает CHECK(LoadedResponse->Record.GetKey() == Response.Record.GetKey())
293 Вызывает CHECK_FALSE(LoadedResponse->Record.GetMeta())
294 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId) == Value)
295 Вызывает CHECK_FALSE(LoadedResponse->Record.GetValue(ValueId).HasData())
296 Вызывает CHECK(LoadedResponse->UserData == Response.UserData)
297 Вызывает CHECK(LoadedResponse->Status == Response.Status)
```

<a id="sym-944411"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 304 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944412"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 305 · function

```
UE::DerivedData::CHECKED_IF(LoadedResponse)
```

AST · строки 305–314

```
307 Вызывает CHECK(LoadedResponse->Name == Response.Name)
308 Вызывает CHECK(LoadedResponse->Record.GetKey() == Response.Record.GetKey())
309 Вызывает CHECK(LoadedResponse->Record.GetMeta().Equals(Meta))
310 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId) == Value)
311 Вызывает CHECK(LoadedResponse->Record.GetValue(ValueId).HasData())
312 Вызывает CHECK(LoadedResponse->UserData == Response.UserData)
313 Вызывает CHECK(LoadedResponse->Status == Response.Status)
```

<a id="sym-944413"></a>

## UE::DerivedData::__anond4edcf480c02

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 323 · function

```
UE::DerivedData::__anond4edcf480c02
```

Лямбда AST · строки 323–327

```
322 Захват лямбды — [&]
324 Объявляет — TCbWriter<512> Writer;
325 Вызывает SaveToCompactBinary(Writer, Request, nullptr, SaveAttachment)
326 Возвращает Writer.Save()
```

<a id="sym-944414"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 332 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944415"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 342 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,nullptr,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944416"></a>

## UE::DerivedData::__anond4edcf480d02

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 357 · function

```
UE::DerivedData::__anond4edcf480d02
```

Лямбда AST · строки 357–361

```
356 Захват лямбды — [&]
358 Объявляет — TCbWriter<512> Writer;
359 Вызывает SaveToCompactBinary(Writer, Request, &Response)
360 Возвращает Writer.Save()
```

<a id="sym-944417"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 368 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944418"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 380 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944419"></a>

## UE::DerivedData::__anond4edcf480e02

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 396 · function

```
UE::DerivedData::__anond4edcf480e02
```

Лямбда AST · строки 396–400

```
395 Захват лямбды — [&]
397 Объявляет — TCbWriter<512> Writer;
398 Вызывает SaveToCompactBinary(Writer, Request, &Response)
399 Возвращает Writer.Save()
```

<a id="sym-944420"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 406 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944421"></a>

## UE::DerivedData::__anond4edcf480f02

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 425 · function

```
UE::DerivedData::__anond4edcf480f02
```

Лямбда AST · строки 425–429

```
424 Захват лямбды — [&]
426 Объявляет — TCbWriter<512> Writer;
427 Вызывает SaveToCompactBinary(Writer, Request)
428 Возвращает Writer.Save()
```

<a id="sym-944422"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 434 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944423"></a>

## UE::DerivedData::__anond4edcf481002

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 447 · function

```
UE::DerivedData::__anond4edcf481002
```

Лямбда AST · строки 447–451

```
446 Захват лямбды — [&]
448 Объявляет — TCbWriter<512> Writer;
449 Вызывает SaveToCompactBinary(Writer, Request, &Response, SaveAttachment)
450 Возвращает Writer.Save()
```

<a id="sym-944424"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 458 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944425"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 470 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944426"></a>

## UE::DerivedData::__anond4edcf481102

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 485 · function

```
UE::DerivedData::__anond4edcf481102
```

Лямбда AST · строки 485–489

```
484 Захват лямбды — [&]
486 Объявляет — TCbWriter<512> Writer;
487 Вызывает SaveToCompactBinary(Writer, Request)
488 Возвращает Writer.Save()
```

<a id="sym-944427"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 494 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944428"></a>

## UE::DerivedData::__anond4edcf481202

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 511 · function

```
UE::DerivedData::__anond4edcf481202
```

Лямбда AST · строки 511–515

```
510 Захват лямбды — [&]
512 Объявляет — TCbWriter<512> Writer;
513 Вызывает SaveToCompactBinary(Writer, Request, &Response, SaveAttachment)
514 Возвращает Writer.Save()
```

<a id="sym-944429"></a>

## UE::DerivedData::CHECK

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 521 · prototype

```
UE::DerivedData::CHECK(LoadFromCompactBinary (Field,LoadedRequest,& LoadedResponse,LoadAttachment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 51](symbols-0945.md#sym-944267) · [строка 164](symbols-0945.md#sym-944273) · [строка 232](symbols-0945.md#sym-944278) · [строка 292](symbols-0945.md#sym-944282)

<a id="sym-944430"></a>

## UE::DerivedData::CHECKED_IF

Source/Developer/DerivedDataCache/Tests/DerivedDataSerializationTest.cpp, строка 538 · function

```
UE::DerivedData::CHECKED_IF(LoadedRecord)
```

AST · строки 538–544

```
540 Вызывает CHECK(LoadedRecord.Get().GetKey() == Key)
541 Вызывает CHECK(LoadedRecord.Get().GetMeta().Equals(Meta))
542 Вызывает CHECK(LoadedRecord.Get().GetValue(ValueId) == Value)
543 Вызывает CHECK(LoadedRecord.Get().GetValue(ValueId).HasData())
```

<a id="sym-944431"></a>

## UE::DerivedData::GetAnyHttpCacheStore

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 29 · prototype

```
ILegacyCacheStore * UE::DerivedData::GetAnyHttpCacheStore(FString & OutDomain,FString & OutAccessToken,FString & OutNamespace)
```

[Разбор связанной реализации](symbols-0944.md#sym-943090)

<a id="sym-944432"></a>

## UE::DerivedData::FHttpCacheStoreFixture::FHttpCacheStoreFixture

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 37 · function

```
UE::DerivedData::FHttpCacheStoreFixture::FHttpCacheStoreFixture()
```

AST с фрагментами · строки 37–108

```
38 Инициализирует — : CloudCache(CreateCache(TEXTVIEW("(Cloud)")))
40 Если (!CloudCache)
42   Завершает вызов без значения
47 Вызывает GetAnyHttpCacheStore(TestDomain, TestAccessToken, TestNamespace)
49 Ветка препроцессора — #if UE_HTTPCACHESTORETEST_USE_ZEN
50   Вызывает Zen::Private::SetLocalInstallPathOverride(*FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), "ZenUnitTestInstall")))
51   Операция — ON_SCOPE_EXIT { Zen::Private::SetLocalInstallPathOverride(TEXT("")); }
56   Объявляет — using namespace UE::Zen;
57   Объявляет — FServiceSettings ZenUpstreamTestServiceSettings;
58   Объявляет — FServiceAutoLaunchSettings& ZenUpstreamTestAutoLaunchSettings = ZenUpstreamTestServiceSettings.SettingsVariant.Get<FServiceAutoLaunchSettings>();
59   Записывает в ZenUpstreamTestAutoLaunchSettings.DataPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), "ZenUpstreamUnitTest"))
60   Записывает в ZenUpstreamTestAutoLaunchSettings.ExtraArgs значение FString::Printf(TEXT("--http asio --upstream-jupiter-url \"%s\" --upstream-jupiter-token \"%s\" --upstream-jupiter-namespace \"%s\""), *TestDomain, *TestAccessToken, *TestNamespace)
63   Записывает в ZenUpstreamTestAutoLaunchSettings.DesiredPort значение 23337
64   Записывает в ZenUpstreamTestAutoLaunchSettings.bShowConsole значение true
65   Записывает в ZenUpstreamTestAutoLaunchSettings.bLimitProcessLifetime значение true
66   Объявляет — FScopeZenService ScopeZenUpstreamService(MoveTemp(ZenUpstreamTestServiceSettings));
68   Вызывает IFileManager::Get().DeleteDirectory(*FPaths::Combine(FPaths::EngineSavedDir(), "ZenUpstreamSiblingUnitTest"), false, true)
69   Объявляет — FServiceSettings ZenUpstreamSiblingTestServiceSettings;
70   Объявляет — FServiceAutoLaunchSettings& ZenUpstreamSiblingTestAutoLaunchSettings = ZenUpstreamSiblingTestServiceSettings.SettingsVariant.Get<FServiceAutoLaunchSettings>();
71   Записывает в ZenUpstreamSiblingTestAutoLaunchSettings.DataPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), "ZenUpstreamSiblingUnitTest"))
72   Записывает в ZenUpstreamSiblingTestAutoLaunchSettings.ExtraArgs значение FString::Printf(TEXT("--http asio --upstream-jupiter-url \"%s\" --upstream-jupiter-token \"%s\" --upstream-jupiter-namespace \"%s\""), *TestDomain, *TestAccessToken, *TestNamespace)
75   Записывает в ZenUpstreamSiblingTestAutoLaunchSettings.DesiredPort значение 23338
76   Записывает в ZenUpstreamSiblingTestAutoLaunchSettings.bShowConsole значение true
77   Записывает в ZenUpstreamSiblingTestAutoLaunchSettings.bLimitProcessLifetime значение true
78   Объявляет — FScopeZenService ScopeZenUpstreamSiblingService(MoveTemp(ZenUpstreamSiblingTestServiceSettings));
80   Объявляет — FServiceSettings ZenTestServiceSettings;
81   Объявляет — FServiceAutoLaunchSettings& ZenTestAutoLaunchSettings = ZenTestServiceSettings.SettingsVariant.Get<FServiceAutoLaunchSettings>();
82   Записывает в ZenTestAutoLaunchSettings.DataPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), "ZenUnitTest"))
83   Записывает в ZenTestAutoLaunchSettings.ExtraArgs значение FString::Printf(TEXT("--http asio --upstream-zen-url \"http://localhost:%d\""), ScopeZenUpstreamService.GetInstance().GetEndpoint().GetPort())
85   Записывает в ZenTestAutoLaunchSettings.DesiredPort значение 13337
86   Записывает в ZenTestAutoLaunchSettings.bShowConsole значение true
87   Записывает в ZenTestAutoLaunchSettings.bLimitProcessLifetime значение true
89   Вызывает IFileManager::Get().DeleteDirectory(*FPaths::Combine(FPaths::EngineSavedDir(), "ZenUnitTestSibling"), false, true)
90   Объявляет — FServiceSettings ZenTestServiceSiblingSettings;
91   Объявляет — FServiceAutoLaunchSettings& ZenTestSiblingAutoLaunchSettings = ZenTestServiceSiblingSettings.SettingsVariant.Get<FServiceAutoLaunchSettings>();
92   Записывает в ZenTestSiblingAutoLaunchSettings.DataPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), "ZenUnitTestSibling"))
93   Записывает в ZenTestSiblingAutoLaunchSettings.ExtraArgs значение FString::Printf(TEXT("--http asio --upstream-zen-url \"http://localhost:%d\""), ScopeZenUpstreamSiblingService.GetInstance().GetEndpoint().GetPort())
95   Записывает в ZenTestSiblingAutoLaunchSettings.DesiredPort значение 13338
96   Записывает в ZenTestSiblingAutoLaunchSettings.bShowConsole значение true
97   Записывает в ZenTestSiblingAutoLaunchSettings.bLimitProcessLifetime значение true
99   Вызывает ScopeZenSiblingService.Emplace(MoveTemp(ZenTestServiceSiblingSettings))
100   Вызывает ZenIntermediarySiblingCache.Reset(CreateCache(FString::Printf(TEXT("(TestSibling=(Type=Zen, Host=%s, StructuredNamespace=%s))"), *ScopeZenSiblingService->GetInstance().GetEndpoint().GetURL(), *TestNamespace)))
103   Вызывает ScopeZenService.Emplace(MoveTemp(ZenTestServiceSettings))
104   Вызывает ZenIntermediaryCache.Reset(CreateCache(FString::Printf(TEXT("(Test=(Type=Zen, Host=%s, StructuredNamespace=%s))"), *ScopeZenService->GetInstance().GetEndpoint().GetURL(), *TestNamespace)))
106   Вызывает CHECK(ZenIntermediaryCache)
```

<a id="sym-944433"></a>

## UE::DerivedData::FHttpCacheStoreFixture::ConcurrentTestWithStats

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 111 · function

```
void UE::DerivedData::FHttpCacheStoreFixture::ConcurrentTestWithStats(TFunctionRef<void ()> TestFunction,int32 ThreadCount,double Duration)
```

AST с фрагментами · строки 111–198

```
113 Объявляет — std::atomic<uint64> Requests{ 0 };
114 Объявляет — std::atomic<uint64> MaxLatency{ 0 };
115 Объявляет — std::atomic<uint64> TotalCycles{ 0 };
116 Объявляет — std::atomic<uint64> TotalRequests{ 0 };
118 Объявляет — FEvent* StartEvent = FPlatformProcess::GetSynchEventFromPool(true);
119 Объявляет — FEvent* LastEvent = FPlatformProcess::GetSynchEventFromPool(true);
120 Объявляет — std::atomic<double> StopTime{ 0.0 };
121 Объявляет — std::atomic<uint64> ActiveCount{ 0 };
123 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < ThreadCount; ++ThreadIndex)
125   Операция — ActiveCount++
126   Вызывает Async( ThreadIndex < FTaskGraphInterface::Get().GetNumWorkerThreads() ? EAsyncExecution::TaskGraph : EAsyncExecution::Thread, [&]() { // No false start, wait until everyone is ready before starting the test StartEvent->Wait(); while (FPlatformTime::Seconds() < StopTime.load(std::memory_order_relaxed)) { const uint64 Before = FPlatformTime::Cycles64(); TestFunction(); const uint64 Delta = FPlatformTime::Cycles64() - Before; Requests++; TotalCycles += Delta; TotalRequests++; // Compare exchange loop until we either succeed to set the maximum value // or we bail out because we don't have the maximum value anymore.
						while (true)
						{
							uint64 Snapshot = MaxLatency.load();
							if (Delta > Snapshot)
							{
								// Only do the exchange if the value has not changed since we confirmed
								// we had a bigger one.
								if (MaxLatency.compare_exchange_strong(Snapshot, Delta))
								{
									// Exchange succeeded
									break;
								}
							}
							else
							{
								// We don't have the maximum break; } } } if (--ActiveCount == 0) { LastEvent->Trigger(); } } )
173 Записывает в StopTime значение FPlatformTime::Seconds() + Duration
176 Вызывает StartEvent->Trigger()
178 Цикл с условием — while (FPlatformTime::Seconds() < StopTime)
180   Вызывает FPlatformProcess::Sleep(1.0f)
182   Если (TotalRequests)
184     Вызывает UE_LOG(LogDerivedDataCache, Display, TEXT("RPS: %" UINT64_FMT ", AvgLatency: %.02f ms, MaxLatency: %.02f s"), Requests.exchange(0), FPlatformTime::ToMilliseconds64(TotalCycles) / double(TotalRequests), FPlatformTime::ToSeconds64(MaxLatency))
187   Иначе
189     Вызывает UE_LOG(LogDerivedDataCache, Display, TEXT("RPS: %" UINT64_FMT ", AvgLatency: N/A, MaxLatency: %.02f s"), Requests.exchange(0), FPlatformTime::ToSeconds64(MaxLatency))
194 Вызывает LastEvent->Wait()
196 Вызывает FPlatformProcess::ReturnSynchEventToPool(StartEvent)
197 Вызывает FPlatformProcess::ReturnSynchEventToPool(LastEvent)
```

<a id="sym-944434"></a>

## UE::DerivedData::FHttpCacheStoreFixture::ConcurrentTestWithStats::__anon8853e7ae0102

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 129 · function

```
UE::DerivedData::FHttpCacheStoreFixture::ConcurrentTestWithStats::__anon8853e7ae0102()
```

Лямбда AST · строки 129–169

```
128 Захват лямбды — [&]
131 Вызывает StartEvent->Wait()
133 Цикл с условием — while (FPlatformTime::Seconds() < StopTime.load(std::memory_order_relaxed))
135   Объявляет — const uint64 Before = FPlatformTime::Cycles64();
136   Вызывает TestFunction()
137   Объявляет — const uint64 Delta = FPlatformTime::Cycles64() - Before;
138   Операция — Requests++
139   Обновляет TotalCycles операцией += с Delta
140   Операция — TotalRequests++
144   Цикл с условием — while (true)
146     Объявляет — uint64 Snapshot = MaxLatency.load();
147     Если (Delta > Snapshot)
151       Если (MaxLatency.compare_exchange_strong(Snapshot, Delta))
154         Выходит из ближайшего цикла или switch — break;
157     Иначе
160       Выходит из ближайшего цикла или switch — break;
165 Если (--ActiveCount == 0)
167   Вызывает LastEvent->Trigger()
```

<a id="sym-944435"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetRecords

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 200 · function

```
bool UE::DerivedData::FHttpCacheStoreFixture::GetRecords(ICache & Cache,TConstArrayView<FCacheRecord> Records,FCacheRecordPolicy Policy,TArray<FCacheRecord> & OutRecords)
```

AST · строки 200–251

```
202 Объявляет — TArray<FCacheGetRequest> Requests;
203 Вызывает Requests.Reserve(Records.Num())
205 Цикл — for (int32 RecordIndex = 0; RecordIndex < Records.Num(); ++RecordIndex)
207   Объявляет — const FCacheRecord& Record = Records[RecordIndex];
208   Вызывает Requests.Add({ {TEXT("HttpCacheStoreTest")}, Record.GetKey(), Policy, static_cast<uint64>(RecordIndex) })
211 Операция — struct FGetOutput { FCacheRecord Record; EStatus Status = EStatus::Error; }
217 Объявляет — TArray<TOptional<FGetOutput>> GetOutputs;
218 Вызывает GetOutputs.SetNum(Records.Num())
219 Объявляет — FRequestOwner RequestOwner(EPriority::Blocking);
220 Вызывает Cache.Get(Requests, RequestOwner, [&GetOutputs](FCacheGetResponse&& Response) { FCacheRecordBuilder RecordBuilder(Response.Record.GetKey()); if (Response.Record.GetMeta()) { RecordBuilder.SetMeta(FCbObject::Clone(Response.Record.GetMeta())); } for (const FValueWithId& Value : Response.Record.GetValues()) { if (Value) { RecordBuilder.AddValue(Value); } } GetOutputs[int32(Response.UserData)].Emplace(FGetOutput{ RecordBuilder.Build(), Response.Status }); })
238 Вызывает RequestOwner.Wait()
240 Цикл — for (int32 RecordIndex = 0; RecordIndex < Records.Num(); ++RecordIndex)
242   Объявляет — FGetOutput& ReceivedOutput = GetOutputs[RecordIndex].GetValue();
243   Если (ReceivedOutput.Status != EStatus::Ok)
245     Возвращает false
247   Вызывает OutRecords.Add(MoveTemp(ReceivedOutput.Record))
250 Возвращает true
```

<a id="sym-944436"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetRecords::__anon8853e7ae0202

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 221 · function

```
UE::DerivedData::FHttpCacheStoreFixture::GetRecords::__anon8853e7ae0202(FCacheGetResponse&& Response)
```

Лямбда AST · строки 221–237

```
220 Захват лямбды — [&GetOutputs]
222 Объявляет — FCacheRecordBuilder RecordBuilder(Response.Record.GetKey());
224 Если (Response.Record.GetMeta())
226   Вызывает RecordBuilder.SetMeta(FCbObject::Clone(Response.Record.GetMeta()))
229 Перебор — for (const FValueWithId& Value : Response.Record.GetValues())
231   Если (Value)
233     Вызывает RecordBuilder.AddValue(Value)
236 Вызывает GetOutputs[int32(Response.UserData)].Emplace(FGetOutput{ RecordBuilder.Build(), Response.Status })
```

<a id="sym-944437"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetValues

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 253 · function

```
bool UE::DerivedData::FHttpCacheStoreFixture::GetValues(ICache & Cache,TConstArrayView<FValue> Values,ECachePolicy Policy,TArray<FValue> & OutValues,const char * BucketName=nullptr)
```

AST · строки 253–295

```
255 Объявляет — FCacheBucket TestCacheBucket(BucketName ? BucketName : "AutoTestDummy");
257 Объявляет — TArray<FCacheGetValueRequest> Requests;
258 Вызывает Requests.Reserve(Values.Num())
260 Цикл — for (int32 ValueIndex = 0; ValueIndex < Values.Num(); ++ValueIndex)
262   Объявляет — const FValue& Value = Values[ValueIndex];
263   Объявляет — FCacheKey Key;
264   Записывает в Key.Bucket значение TestCacheBucket
265   Записывает в Key.Hash значение Value.GetRawHash()
266   Вызывает Requests.Add({ {TEXT("HttpCacheStoreTest")}, Key, Policy, static_cast<uint64>(ValueIndex) })
269 Операция — struct FGetValueOutput { FValue Value; EStatus Status = EStatus::Error; }
275 Объявляет — TArray<TOptional<FGetValueOutput>> GetValueOutputs;
276 Вызывает GetValueOutputs.SetNum(Values.Num())
277 Объявляет — FRequestOwner RequestOwner(EPriority::Blocking);
278 Вызывает Cache.GetValue(Requests, RequestOwner, [&GetValueOutputs](FCacheGetValueResponse&& Response) { GetValueOutputs[int32(Response.UserData)].Emplace(FGetValueOutput{ Response.Value, Response.Status }); })
282 Вызывает RequestOwner.Wait()
284 Цикл — for (int32 ValueIndex = 0; ValueIndex < Values.Num(); ++ValueIndex)
286   Объявляет — FGetValueOutput& ReceivedOutput = GetValueOutputs[ValueIndex].GetValue();
287   Если (ReceivedOutput.Status != EStatus::Ok)
289     Возвращает false
291   Вызывает OutValues.Add(MoveTemp(ReceivedOutput.Value))
294 Возвращает true
```

<a id="sym-944438"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetValues::__anon8853e7ae0302

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 279 · function

```
UE::DerivedData::FHttpCacheStoreFixture::GetValues::__anon8853e7ae0302(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [&GetValueOutputs]
280 Вызывает GetValueOutputs[int32(Response.UserData)].Emplace(FGetValueOutput{ Response.Value, Response.Status })
```

<a id="sym-944439"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetRecordChunks

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 297 · function

```
bool UE::DerivedData::FHttpCacheStoreFixture::GetRecordChunks(ICache & Cache,TConstArrayView<FCacheRecord> Records,FCacheRecordPolicy Policy,uint64 Offset,uint64 Size,TArray<FSharedBuffer> & OutChunks)
```

AST · строки 297–340

```
299 Объявляет — TArray<FCacheGetChunkRequest> Requests;
301 Объявляет — int32 OverallIndex = 0;
302 Цикл — for (int32 RecordIndex = 0; RecordIndex < Records.Num(); ++RecordIndex)
304   Объявляет — const FCacheRecord& Record = Records[RecordIndex];
305   Объявляет — TConstArrayView<FValueWithId> Values = Record.GetValues();
306   Цикл — for (int32 ValueIndex = 0; ValueIndex < Values.Num(); ++ValueIndex)
308     Объявляет — const FValueWithId& Value = Values[ValueIndex];
309     Вызывает Requests.Add({ {TEXT("HttpCacheStoreTest")}, Record.GetKey(), Value.GetId(), Offset, Size, Value.GetRawHash(), Policy.GetValuePolicy(Value.GetId()), static_cast<uint64>(OverallIndex) })
310     Операция — ++OverallIndex
314 Операция — struct FGetChunksOutput { FSharedBuffer Chunk; EStatus Status = EStatus::Error; }
320 Объявляет — TArray<TOptional<FGetChunksOutput>> GetOutputs;
321 Вызывает GetOutputs.SetNum(Requests.Num())
322 Объявляет — FRequestOwner RequestOwner(EPriority::Blocking);
323 Вызывает Cache.GetChunks(Requests, RequestOwner, [&GetOutputs](FCacheGetChunkResponse&& Response) { GetOutputs[int32(Response.UserData)].Emplace(FGetChunksOutput { Response.RawData, Response.Status }); })
327 Вызывает RequestOwner.Wait()
329 Цикл — for (int32 RequestIndex = 0; RequestIndex < Requests.Num(); ++RequestIndex)
331   Объявляет — FGetChunksOutput& ReceivedOutput = GetOutputs[RequestIndex].GetValue();
332   Если (ReceivedOutput.Status != EStatus::Ok)
334     Возвращает false
336   Вызывает OutChunks.Add(MoveTemp(ReceivedOutput.Chunk))
339 Возвращает true
```

<a id="sym-944440"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetRecordChunks::__anon8853e7ae0402

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 324 · function

```
UE::DerivedData::FHttpCacheStoreFixture::GetRecordChunks::__anon8853e7ae0402(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [&GetOutputs]
325 Вызывает GetOutputs[int32(Response.UserData)].Emplace(FGetChunksOutput { Response.RawData, Response.Status })
```

<a id="sym-944441"></a>

## UE::DerivedData::FHttpCacheStoreFixture::ValidateRecords

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 342 · function

```
void UE::DerivedData::FHttpCacheStoreFixture::ValidateRecords(const TCHAR * Name,TConstArrayView<FCacheRecord> RecordsToTest,TConstArrayView<FCacheRecord> ReferenceRecords,FCacheRecordPolicy Policy)
```

AST · строки 342–380

```
344 Вызывает INFO(Name)
345 Вызывает REQUIRE(RecordsToTest.Num() == ReferenceRecords.Num())
347 Цикл — for (int32 RecordIndex = 0; RecordIndex < RecordsToTest.Num(); ++RecordIndex)
349   Объявляет — const FCacheRecord& ExpectedRecord = ReferenceRecords[RecordIndex];
350   Объявляет — const FCacheRecord& RecordToTest = RecordsToTest[RecordIndex];
352   Если (EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::SkipMeta))
354     Вызывает CHECK_FALSE(RecordToTest.GetMeta())
356   Иначе
358     Вызывает CHECK(ExpectedRecord.GetMeta().Equals(RecordToTest.GetMeta()))
361   Вызывает CHECK(ExpectedRecord.GetValues().Num() == RecordToTest.GetValues().Num())
363   Объявляет — const TConstArrayView<FValueWithId> ExpectedValues = ExpectedRecord.GetValues();
364   Объявляет — const TConstArrayView<FValueWithId> ReceivedValues = RecordToTest.GetValues();
365   Цикл — for (int32 ValueIndex = 0; ValueIndex < ExpectedValues.Num(); ++ValueIndex)
367     Вызывает INFO(*WriteToAnsiString<64>("Value[", ValueIndex, "]"))
368     Если (EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::SkipData))
370       Вызывает CHECK_FALSE(ReceivedValues[ValueIndex].HasData())
372     Иначе
374       Вызывает CHECK(ReceivedValues[ValueIndex].HasData())
375       Вызывает CHECK(ExpectedValues[ValueIndex] == ReceivedValues[ValueIndex])
376       Вызывает CHECK(FIoHash::HashBuffer(ReceivedValues[ValueIndex].GetData().GetCompressed()) == FIoHash::HashBuffer(ExpectedValues[ValueIndex].GetData().GetCompressed()))
```

<a id="sym-944442"></a>

## UE::DerivedData::FHttpCacheStoreFixture::ValidateValues

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 382 · function

```
void UE::DerivedData::FHttpCacheStoreFixture::ValidateValues(const TCHAR * Name,TConstArrayView<FValue> ValuesToTest,TConstArrayView<FValue> ReferenceValues,ECachePolicy Policy)
```

AST · строки 382–405

```
384 Вызывает INFO(Name)
385 Вызывает REQUIRE(ValuesToTest.Num() == ReferenceValues.Num())
387 Цикл — for (int32 ValueIndex = 0; ValueIndex < ValuesToTest.Num(); ++ValueIndex)
389   Вызывает INFO(*WriteToAnsiString<64>("Value[", ValueIndex, "]"))
391   Объявляет — const FValue& ExpectedValue = ReferenceValues[ValueIndex];
392   Объявляет — const FValue& ValueToTest = ValuesToTest[ValueIndex];
394   Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
396     Вызывает CHECK_FALSE(ValueToTest.HasData())
398   Иначе
400     Вызывает CHECK(ValueToTest.HasData())
401     Вызывает CHECK(ExpectedValue == ValueToTest)
402     Вызывает CHECK(FIoHash::HashBuffer(ValueToTest.GetData().GetCompressed()) == FIoHash::HashBuffer(ExpectedValue.GetData().GetCompressed()))
```

<a id="sym-944443"></a>

## UE::DerivedData::FHttpCacheStoreFixture::ValidateRecordChunks

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 407 · function

```
void UE::DerivedData::FHttpCacheStoreFixture::ValidateRecordChunks(const TCHAR * Name,TConstArrayView<FSharedBuffer> RecordChunksToTest,TConstArrayView<FCacheRecord> ReferenceRecords,FCacheRecordPolicy Policy,uint64 Offset,uint64 Size)
```

AST · строки 407–449

```
409 Вызывает INFO(Name)
411 Объявляет — int32 TotalChunks = 0;
412 Цикл — for (int32 RecordIndex = 0; RecordIndex < ReferenceRecords.Num(); ++RecordIndex)
414   Объявляет — const FCacheRecord& Record = ReferenceRecords[RecordIndex];
415   Объявляет — TConstArrayView<FValueWithId> Values = Record.GetValues();
416   Цикл — for (int32 ValueIndex = 0; ValueIndex < Values.Num(); ++ValueIndex)
418     Операция — ++TotalChunks
422 Вызывает REQUIRE(RecordChunksToTest.Num() == TotalChunks)
424 Объявляет — int32 ChunkIndex = 0;
425 Цикл — for (int32 RecordIndex = 0; RecordIndex < ReferenceRecords.Num(); ++RecordIndex)
427   Объявляет — const FCacheRecord& ExpectedRecord = ReferenceRecords[RecordIndex];
429   Объявляет — const TConstArrayView<FValueWithId> ExpectedValues = ExpectedRecord.GetValues();
430   Цикл — for (int32 ValueIndex = 0; ValueIndex < ExpectedValues.Num(); ++ValueIndex)
432     Вызывает INFO(*WriteToAnsiString<64>("Chunk[", ChunkIndex, "]"))
434     Объявляет — const FSharedBuffer& ChunkToTest = RecordChunksToTest[ChunkIndex];
436     Если (EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::SkipData))
438       Вызывает CHECK(ChunkToTest.IsNull())
440     Иначе
442       Объявляет — FSharedBuffer ReferenceBuffer = ExpectedValues[ValueIndex].GetData().Decompress();
443       Объявляет — FMemoryView ReferenceView = ReferenceBuffer.GetView().Mid(Offset, Size);
444       Вызывает CHECK(ReferenceView.EqualBytes(ChunkToTest.GetView()))
446     Операция — ++ChunkIndex
```

<a id="sym-944444"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateRecords

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 451 · function

```
TArray<FCacheRecord> UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateRecords(ICache & Cache,const TCHAR * Name,TConstArrayView<FCacheRecord> Records,FCacheRecordPolicy Policy)
```

AST · строки 451–464

```
453 Объявляет — TArray<FCacheRecord> ReceivedRecords;
454 Объявляет — bool bGetSuccessful = GetRecords(Cache, Records, Policy, ReceivedRecords);
455 Вызывает CHECK(bGetSuccessful)
457 Если (!bGetSuccessful)
459   Возвращает TArray<FCacheRecord>()
462 Вызывает ValidateRecords(Name, ReceivedRecords, Records, Policy)
463 Возвращает ReceivedRecords
```

<a id="sym-944445"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateValues

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 466 · function

```
TArray<FValue> UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateValues(ICache & Cache,const TCHAR * Name,TConstArrayView<FValue> Values,ECachePolicy Policy)
```

AST · строки 466–479

```
468 Объявляет — TArray<FValue> ReceivedValues;
469 Объявляет — bool bGetSuccessful = GetValues(Cache, Values, Policy, ReceivedValues);
470 Вызывает CHECK(bGetSuccessful)
472 Если (!bGetSuccessful)
474   Возвращает TArray<FValue>()
477 Вызывает ValidateValues(Name, ReceivedValues, Values, Policy)
478 Возвращает ReceivedValues
```

<a id="sym-944446"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateRecordChunks

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 481 · function

```
TArray<FSharedBuffer> UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateRecordChunks(ICache & Cache,const TCHAR * Name,TConstArrayView<FCacheRecord> Records,FCacheRecordPolicy Policy,uint64 Offset,uint64 Size)
```

AST · строки 481–494

```
483 Объявляет — TArray<FSharedBuffer> ReceivedChunks;
484 Объявляет — bool bGetSuccessful = GetRecordChunks(Cache, Records, Policy, Offset, Size, ReceivedChunks);
485 Вызывает CHECK(bGetSuccessful)
487 Если (!bGetSuccessful)
489   Возвращает TArray<FSharedBuffer>()
492 Вызывает ValidateRecordChunks(Name, ReceivedChunks, Records, Policy, Offset, Size)
493 Возвращает ReceivedChunks
```

<a id="sym-944447"></a>

## UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateRecordsAndChunks

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 496 · function

```
TArray<FCacheRecord> UE::DerivedData::FHttpCacheStoreFixture::GetAndValidateRecordsAndChunks(ICache & Cache,const TCHAR * Name,TConstArrayView<FCacheRecord> Records,FCacheRecordPolicy Policy)
```

AST · строки 496–500

```
498 Вызывает GetAndValidateRecordChunks(Cache, Name, Records, Policy, 5, 5)
499 Возвращает GetAndValidateRecords(Cache, Name, Records, Policy)
```

<a id="sym-944448"></a>

## UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheRecords

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 502 · function

```
TArray<FCacheRecord> UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheRecords(ICache & Cache,uint32 InNumKeys,uint32 InNumValues,FCbObject MetaContents=FCbObject (),const char * BucketName=nullptr,uint8 Salt=0)
```

AST · строки 502–571

```
504 Объявляет — FCacheBucket TestCacheBucket(BucketName ? BucketName : "AutoTestDummy");
506 Объявляет — TArray<FCacheRecord> CacheRecords;
507 Объявляет — TArray<FCachePutRequest> PutRequests;
508 Вызывает PutRequests.Reserve(InNumKeys)
509 Объявляет — const uint32 KeySalt = 1;
511 Цикл — for (uint32 KeyIndex = 0; KeyIndex < InNumKeys; ++KeyIndex)
513   Объявляет — FIoHashBuilder HashBuilder;
514   Вызывает HashBuilder.Update(&KeySalt,sizeof(KeySalt))
516   Объявляет — TArray<FSharedBuffer> Values;
517   Цикл — for (uint32 ValueIndex = 0; ValueIndex < InNumValues; ++ValueIndex)
519     Объявляет — TArray<uint8> ValueContents;
521     Объявляет — const int32 NumBytes = (ValueIndex+1)*10;
522     Вызывает ValueContents.AddUninitialized(NumBytes)
523     Цикл — for (int32 ContentIndex = 0; ContentIndex < NumBytes; ++ContentIndex)
525       Записывает в ValueContents[ContentIndex] значение (uint8)(KeyIndex + ContentIndex + Salt)
527     Вызывает Values.Emplace(MakeSharedBufferFromArray(MoveTemp(ValueContents)))
528     Вызывает HashBuilder.Update(Values.Last().GetView())
531   Если (MetaContents)
533     Вызывает MetaContents.AppendHash(HashBuilder)
536   Объявляет — FCacheKey Key;
537   Записывает в Key.Bucket значение TestCacheBucket
538   Записывает в Key.Hash значение HashBuilder.Finalize()
540   Объявляет — FCacheRecordBuilder RecordBuilder(Key);
542   Перебор — for (const FSharedBuffer& ValueBuffer : Values)
544     Объявляет — FIoHash ValueHash(FIoHash::HashBuffer(ValueBuffer));
545     Вызывает RecordBuilder.AddValue(FValueId::FromHash(ValueHash), ValueBuffer)
548   Если (MetaContents)
550     Вызывает RecordBuilder.SetMeta(MoveTemp(MetaContents))
553   Вызывает PutRequests.Add({ {TEXT("AutoTest")}, RecordBuilder.Build(), ECachePolicy::Default, KeyIndex })
556 Объявляет — FRequestOwner Owner(EPriority::Blocking);
557 Вызывает Cache.Put(PutRequests, Owner, [&CacheRecords, &PutRequests] (FCachePutResponse&& Response) { check(Response.Status == EStatus::Ok); })
561 Вызывает Owner.Wait()
563 Вызывает CacheRecords.Reserve(PutRequests.Num())
564 Перебор — for (const FCachePutRequest& PutRequest : PutRequests)
566   Вызывает CacheRecords.Add(PutRequest.Record)
569 Вызывает CHECK(CacheRecords.Num() == InNumKeys)
570 Возвращает CacheRecords
```

<a id="sym-944449"></a>

## UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheRecords::__anon8853e7ae0502

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 558 · function

```
UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheRecords::__anon8853e7ae0502(FCachePutResponse&& Response)
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [&CacheRecords, &PutRequests]
559 Вызывает check(Response.Status == EStatus::Ok)
```

<a id="sym-944450"></a>

## UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheValues

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 573 · function

```
TArray<FValue> UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheValues(ICache & Cache,uint32 InNumValues,const char * BucketName=nullptr,uint8 Salt=1)
```

AST · строки 573–622

```
575 Объявляет — FCacheBucket TestCacheBucket(BucketName ? BucketName : "AutoTestDummy");
577 Объявляет — TArray<FCachePutValueRequest> PutValueRequests;
578 Вызывает PutValueRequests.Reserve(InNumValues)
580 Объявляет — TArray<FSharedBuffer> ValueBuffers;
581 Цикл — for (uint32 ValueIndex = 0; ValueIndex < InNumValues; ++ValueIndex)
583   Объявляет — TArray<uint8> ValueContents;
585   Объявляет — const int32 NumBytes = (ValueIndex+1)*10;
586   Вызывает ValueContents.AddUninitialized(NumBytes)
587   Цикл — for (int32 ContentIndex = 0; ContentIndex < NumBytes; ++ContentIndex)
589     Записывает в ValueContents[ContentIndex] значение (uint8)(ValueIndex + ContentIndex + Salt)
591   Вызывает ValueBuffers.Emplace(MakeSharedBufferFromArray(MoveTemp(ValueContents)))
594 Объявляет — uint64 KeyIndex = 0;
595 Перебор — for (const FSharedBuffer& ValueBuffer : ValueBuffers)
597   Объявляет — FIoHash ValueHash(FIoHash::HashBuffer(ValueBuffer));
599   Объявляет — FCacheKey Key;
600   Записывает в Key.Bucket значение TestCacheBucket
601   Записывает в Key.Hash значение ValueHash
603   Вызывает PutValueRequests.Add({ {TEXT("AutoTest")}, Key, FValue::Compress(ValueBuffer), ECachePolicy::Default, KeyIndex++ })
606 Объявляет — TArray<FValue> Values;
607 Объявляет — FRequestOwner Owner(EPriority::Blocking);
608 Вызывает Cache.PutValue(PutValueRequests, Owner, [&Values, &PutValueRequests](FCachePutValueResponse&& Response) { check(Response.Status == EStatus::Ok); })
612 Вызывает Owner.Wait()
614 Вызывает Values.Reserve(PutValueRequests.Num())
615 Перебор — for (const FCachePutValueRequest& PutValueRequest : PutValueRequests)
617   Вызывает Values.Add(PutValueRequest.Value)
620 Вызывает CHECK(Values.Num() == InNumValues)
621 Возвращает Values
```

<a id="sym-944451"></a>

## UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheValues::__anon8853e7ae0602

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 609 · function

```
UE::DerivedData::FHttpCacheStoreFixture::CreateTestCacheValues::__anon8853e7ae0602(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 609–611

```
608 Захват лямбды — [&Values, &PutValueRequests]
610 Вызывает check(Response.Status == EStatus::Ok)
```

<a id="sym-944452"></a>

## UE::DerivedData::FHttpCacheStoreFixture::WaitForZenPushToUpstream

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 625 · function

```
void UE::DerivedData::FHttpCacheStoreFixture::WaitForZenPushToUpstream(ICache * ZenBackend,TConstArrayView<FCacheRecord> Records) const
```

Передаёт управление FPlatformProcess::Sleep с аргументами 1.0f. Сам вызов записан как отдельная инструкция.

AST · строки 625–629

```
628 Вызывает FPlatformProcess::Sleep(1.0f)
```

<a id="sym-944453"></a>

## UE::DerivedData::FHttpCacheStoreFixture::WaitForZenPushValuesToUpstream

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 631 · function

```
void UE::DerivedData::FHttpCacheStoreFixture::WaitForZenPushValuesToUpstream(ICache * ZenBackend,TConstArrayView<FValue> Values) const
```

Передаёт управление FPlatformProcess::Sleep с аргументами 1.0f. Сам вызов записан как отдельная инструкция.

AST · строки 631–635

```
634 Вызывает FPlatformProcess::Sleep(1.0f)
```

<a id="sym-944454"></a>

## UE::DerivedData::BeginObject

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 683 · prototype

```
MetaWriter. UE::DerivedData::BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-944455"></a>

## UE::DerivedData::EndObject

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 685 · prototype

```
MetaWriter. UE::DerivedData::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-944456"></a>

## UE::DerivedData::PutTestRecords

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 748 · function

```
void UE::DerivedData::PutTestRecords(ICache & Cache,uint32 NumRecords,bool bSynchronous=false,TArray<FCacheKey> * OutKeys=nullptr)
```

AST · строки 748–809

```
750 Объявляет — FCacheBucket TestCacheBucket("AutoTestDummy");
752 Объявляет — const int64 RunUniqueId = FDateTime::Now().GetTicks();
754 Объявляет — TArray<FCachePutRequest> PutRequests;
755 Вызывает PutRequests.Reserve(NumRecords)
757 Объявляет — TArray<FSharedBuffer> ValueBuffers;
758 Цикл — for (uint32 ValueIndex = 0; ValueIndex < NumRecords; ++ValueIndex)
760   Объявляет — TArray<uint8> ValueContents;
761   Объявляет — const int32 NumBytes = 12;
762   Вызывает ValueContents.AddUninitialized(NumBytes)
763   Записывает в *reinterpret_cast<int64*>(ValueContents.GetData()) значение RunUniqueId
764   Записывает в *(reinterpret_cast<uint32*>(ValueContents.GetData()) + 2) значение ValueIndex
765   Вызывает ValueBuffers.Emplace(MakeSharedBufferFromArray(MoveTemp(ValueContents)))
768 Если (OutKeys)
770   Вызывает OutKeys->Reserve(OutKeys->Num() + NumRecords)
772 Объявляет — uint64 KeyIndex = 0;
773 Перебор — for (const FSharedBuffer& ValueBuffer : ValueBuffers)
775   Объявляет — FIoHash ValueHash(FIoHash::HashBuffer(ValueBuffer));
777   Объявляет — FCacheKey Key;
778   Записывает в Key.Bucket значение TestCacheBucket
779   Записывает в Key.Hash значение ValueHash
781   Если (OutKeys)
783     Вызывает OutKeys->Add(Key)
786   Объявляет — FCacheRecordBuilder RecordBuilder(Key);
787   Вызывает RecordBuilder.AddValue(FValueId::FromHash(ValueHash), ValueBuffer)
789   Вызывает PutRequests.Add({ {TEXT("AutoTestStressPutRecord")}, RecordBuilder.Build(), ECachePolicy::Default, KeyIndex })
792 Объявляет — FRequestOwner RequestOwner(bSynchronous ? EPriority::Blocking : EPriority::Normal);
794 Объявляет — FRequestBarrier RequestBarrier(RequestOwner);
795 Если (!bSynchronous)
797   Вызывает RequestOwner.KeepAlive()
799 Вызывает Cache.Put(PutRequests, RequestOwner, [](FCachePutResponse&& Response) { check(Response.Status == EStatus::Ok); })
805 Если (bSynchronous)
807   Вызывает RequestOwner.Wait()
```

<a id="sym-944457"></a>

## UE::DerivedData::PutTestRecords::__anon8853e7ae0702

Source/Developer/DerivedDataCache/Tests/HttpCacheStoreTest.cpp, строка 800 · function

```
UE::DerivedData::PutTestRecords::__anon8853e7ae0702(FCachePutResponse&& Response)
```

Лямбда AST · строки 800–802

```
799 Захват лямбды — []
801 Вызывает check(Response.Status == EStatus::Ok)
```

<a id="sym-944458"></a>

## UE::DerivedData::FTestCacheStore::FTestCacheStore

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 21 · prototype

```
UE::DerivedData::FTestCacheStore::FTestCacheStore(const TCHAR * Name,ICacheStoreOwner & Owner,ECacheStoreFlags Flags,ETestCacheStoreFlags TestFlags)
```

[Разбор связанной реализации](symbols-0945.md#sym-944487)

<a id="sym-944459"></a>

## UE::DerivedData::FTestCacheStore::FTestCacheStore

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 24 · prototype

```
UE::DerivedData::FTestCacheStore::FTestCacheStore(const FTestCacheStore &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-944460"></a>

## UE::DerivedData::FTestCacheStore::operator =

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 25 · prototype

```
FTestCacheStore & UE::DerivedData::FTestCacheStore::operator =(const FTestCacheStore &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-944461"></a>

## UE::DerivedData::FTestCacheStore::GetFlags

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 27 · function

```
ECacheStoreFlags UE::DerivedData::FTestCacheStore::GetFlags() const
```

AST · строки 27–27

```
27 Возвращает CacheStoreFlags
```

<a id="sym-944462"></a>

## UE::DerivedData::FTestCacheStore::GetTotalRequestCount

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 28 · function

```
uint32 UE::DerivedData::FTestCacheStore::GetTotalRequestCount() const
```

AST · строки 28–28

```
28 Возвращает TotalRequestCount
```

<a id="sym-944463"></a>

## UE::DerivedData::FTestCacheStore::GetCanceledRequestCount

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 29 · function

```
uint32 UE::DerivedData::FTestCacheStore::GetCanceledRequestCount() const
```

AST · строки 29–29

```
29 Возвращает CanceledRequestCount
```

<a id="sym-944464"></a>

## UE::DerivedData::FTestCacheStore::AddRecord

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 31 · prototype

```
void UE::DerivedData::FTestCacheStore::AddRecord(const FCacheKey & Key,TConstArrayView<FValueWithId> Values,const FCbObject * Meta=nullptr)
```

[Разбор связанной реализации](symbols-0945.md#sym-944489)

<a id="sym-944465"></a>

## UE::DerivedData::FTestCacheStore::FindRecord

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 32 · prototype

```
TConstArrayView<FValueWithId> UE::DerivedData::FTestCacheStore::FindRecord(const FCacheKey & Key,FCbObject * OutMeta=nullptr) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944490)

<a id="sym-944466"></a>

## UE::DerivedData::FTestCacheStore::AddValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 34 · prototype

```
void UE::DerivedData::FTestCacheStore::AddValue(const FCacheKey & Key,const FValue & Value)
```

[Разбор связанной реализации](symbols-0945.md#sym-944491)

<a id="sym-944467"></a>

## UE::DerivedData::FTestCacheStore::FindValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 35 · prototype

```
FValue UE::DerivedData::FTestCacheStore::FindValue(const FCacheKey & Key) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944492)

<a id="sym-944468"></a>

## UE::DerivedData::FTestCacheStore::AddContent

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 37 · prototype

```
void UE::DerivedData::FTestCacheStore::AddContent(const FCompressedBuffer & Content)
```

[Разбор связанной реализации](symbols-0945.md#sym-944493)

<a id="sym-944469"></a>

## UE::DerivedData::FTestCacheStore::FindContent

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 38 · prototype

```
FCompressedBuffer UE::DerivedData::FTestCacheStore::FindContent(const FIoHash & RawHash,uint64 RawSize) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944494)

<a id="sym-944470"></a>

## UE::DerivedData::FTestCacheStore::GetPutRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 40 · function

```
TConstArrayView<FCachePutRequest> UE::DerivedData::FTestCacheStore::GetPutRequests() const
```

AST · строки 40–40

```
40 Возвращает PutRequests
```

<a id="sym-944471"></a>

## UE::DerivedData::FTestCacheStore::GetGetRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 41 · function

```
TConstArrayView<FCacheGetRequest> UE::DerivedData::FTestCacheStore::GetGetRequests() const
```

AST · строки 41–41

```
41 Возвращает GetRequests
```

<a id="sym-944472"></a>

## UE::DerivedData::FTestCacheStore::GetPutValueRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 42 · function

```
TConstArrayView<FCachePutValueRequest> UE::DerivedData::FTestCacheStore::GetPutValueRequests() const
```

AST · строки 42–42

```
42 Возвращает PutValueRequests
```

<a id="sym-944473"></a>

## UE::DerivedData::FTestCacheStore::GetGetValueRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 43 · function

```
TConstArrayView<FCacheGetValueRequest> UE::DerivedData::FTestCacheStore::GetGetValueRequests() const
```

AST · строки 43–43

```
43 Возвращает GetValueRequests
```

<a id="sym-944474"></a>

## UE::DerivedData::FTestCacheStore::GetGetChunkRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 44 · function

```
TConstArrayView<FCacheGetChunkRequest> UE::DerivedData::FTestCacheStore::GetGetChunkRequests() const
```

AST · строки 44–44

```
44 Возвращает GetChunkRequests
```

<a id="sym-944475"></a>

## UE::DerivedData::FTestCacheStore::ExecuteAsync

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 46 · prototype

```
void UE::DerivedData::FTestCacheStore::ExecuteAsync()
```

[Разбор связанной реализации](symbols-0945.md#sym-944506)

<a id="sym-944476"></a>

## UE::DerivedData::FTestCacheStore::Put

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 49 · prototype

```
void UE::DerivedData::FTestCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0945.md#sym-944495)

<a id="sym-944477"></a>

## UE::DerivedData::FTestCacheStore::Get

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 53 · prototype

```
void UE::DerivedData::FTestCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0945.md#sym-944497)

<a id="sym-944478"></a>

## UE::DerivedData::FTestCacheStore::PutValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 57 · prototype

```
void UE::DerivedData::FTestCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0945.md#sym-944499)

<a id="sym-944479"></a>

## UE::DerivedData::FTestCacheStore::GetValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 61 · prototype

```
void UE::DerivedData::FTestCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0945.md#sym-944501)

<a id="sym-944480"></a>

## UE::DerivedData::FTestCacheStore::GetChunks

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 65 · prototype

```
void UE::DerivedData::FTestCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0945.md#sym-944503)

<a id="sym-944481"></a>

## UE::DerivedData::FTestCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 70 · function

```
void UE::DerivedData::FTestCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-944482"></a>

## UE::DerivedData::FTestCacheStore::ExecuteOrQueue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 72 · prototype

```
void UE::DerivedData::FTestCacheStore::ExecuteOrQueue(IRequestOwner & Owner,TUniqueFunction<void (bool bCancel)> && Function)
```

[Разбор связанной реализации](symbols-0945.md#sym-944505)

<a id="sym-944483"></a>

## UE::DerivedData::FTestCacheStore::FAsyncRequest::FAsyncRequest

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 103 · function

```
UE::DerivedData::FTestCacheStore::FAsyncRequest::FAsyncRequest(IRequestOwner & InOwner,TUniqueFunction<void (bool bCancel)> && InBody)
```

AST · строки 103–108

```
104 Инициализирует — : Owner(InOwner) , Body(MoveTemp(InBody))
107 Вызывает Owner.Begin(this)
```

<a id="sym-944484"></a>

## UE::DerivedData::FTestCacheStore::FAsyncRequest::SetPriority

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 110 · function

```
void UE::DerivedData::FTestCacheStore::FAsyncRequest::SetPriority(EPriority Priority)
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-944485"></a>

## UE::DerivedData::FTestCacheStore::FAsyncRequest::Cancel

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 114 · function

```
void UE::DerivedData::FTestCacheStore::FAsyncRequest::Cancel()
```

AST · строки 114–122

```
116 Если (Body)
118   Объявляет — auto MovedBody = MoveTemp(Body);
119   Вызывает Body.Reset()
120   Вызывает Owner.End(this, MovedBody, true)
```

<a id="sym-944486"></a>

## UE::DerivedData::FTestCacheStore::FAsyncRequest::Wait

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 124 · function

```
void UE::DerivedData::FTestCacheStore::FAsyncRequest::Wait()
```

AST · строки 124–132

```
126 Если (Body)
128   Объявляет — auto MovedBody = MoveTemp(Body);
129   Вызывает Body.Reset()
130   Вызывает Owner.End(this, MovedBody, false)
```

<a id="sym-944487"></a>

## UE::DerivedData::FTestCacheStore::FTestCacheStore

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 139 · function

```
UE::DerivedData::FTestCacheStore::FTestCacheStore(const TCHAR * Name,ICacheStoreOwner & Owner,const ECacheStoreFlags Flags,const ETestCacheStoreFlags InTestFlags)
```

AST · строки 139–150

```
140 Инициализирует — : CacheStorePolicy(ECachePolicy::None) , CacheStoreFlags(Flags | ECacheStoreFlags::NativeAsync) , TestFlags(InTestFlags)
144 Обновляет CacheStorePolicy операцией |= с EnumHasAllFlags(Flags, ECacheStoreFlags::Query | ECacheStoreFlags::Local) ? ECachePolicy::QueryLocal : ECachePolicy::None
145 Обновляет CacheStorePolicy операцией |= с EnumHasAllFlags(Flags, ECacheStoreFlags::Store | ECacheStoreFlags::Local) ? ECachePolicy::StoreLocal : ECachePolicy::None
146 Обновляет CacheStorePolicy операцией |= с EnumHasAllFlags(Flags, ECacheStoreFlags::Query | ECacheStoreFlags::Remote) ? ECachePolicy::QueryRemote : ECachePolicy::None
147 Обновляет CacheStorePolicy операцией |= с EnumHasAllFlags(Flags, ECacheStoreFlags::Store | ECacheStoreFlags::Remote) ? ECachePolicy::StoreRemote : ECachePolicy::None
149 Вызывает Owner.Add({Name}, this, CacheStoreFlags)
```

<a id="sym-944488"></a>

## UE::DerivedData::FTestCacheStore::~FTestCacheStore

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 152 · function

```
UE::DerivedData::FTestCacheStore::~FTestCacheStore()
```

AST · строки 152–158

```
154 Цикл с условием — while (!Queue.IsEmpty())
156   Вызывает ExecuteAsync()
```

<a id="sym-944489"></a>

## UE::DerivedData::FTestCacheStore::AddRecord

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 160 · function

```
void UE::DerivedData::FTestCacheStore::AddRecord(const FCacheKey & Key,TConstArrayView<FValueWithId> Values,const FCbObject * Meta)
```

AST · строки 160–176

```
162 Объявляет — FRecord& Record = RecordMap.FindOrAdd(Key);
164 Если (Meta && *Meta)
166   Записывает в Record.Meta значение *Meta
169 Записывает в Record.Values значение Values
170 Вызывает Record.Values.Sort()
172 Перебор — for (FValueWithId& Value : Record.Values)
174   Вызывает AddContent(Value.GetData())
```

<a id="sym-944490"></a>

## UE::DerivedData::FTestCacheStore::FindRecord

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 178 · function

```
TConstArrayView<FValueWithId> UE::DerivedData::FTestCacheStore::FindRecord(const FCacheKey & Key,FCbObject * OutMeta) const
```

AST · строки 178–199

```
180 Если (const FRecord* Record = RecordMap.Find(Key))
182   Если (OutMeta)
184     Записывает в *OutMeta значение Record->Meta
186   Перебор — for (FValueWithId& Value : Record->Values)
188     Если (!Value.HasData())
190       Если (FCompressedBuffer Content = FindContent(Value.GetRawHash(), Value.GetRawSize()))
192         Записывает в Value значение FValueWithId(Value.GetId(), MoveTemp(Content))
196   Возвращает Record->Values
198 Возвращает {}
```

<a id="sym-944491"></a>

## UE::DerivedData::FTestCacheStore::AddValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 201 · function

```
void UE::DerivedData::FTestCacheStore::AddValue(const FCacheKey & Key,const FValue & Value)
```

AST · строки 201–205

```
203 Вызывает AddContent(Value.GetData())
204 Вызывает ValueMap.Emplace(Key, Value)
```

<a id="sym-944492"></a>

## UE::DerivedData::FTestCacheStore::FindValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 207 · function

```
FValue UE::DerivedData::FTestCacheStore::FindValue(const FCacheKey & Key) const
```

AST · строки 207–214

```
209 Если (const FValue* Value = ValueMap.Find(Key))
211   Возвращает *Value
213 Возвращает {}
```

<a id="sym-944493"></a>

## UE::DerivedData::FTestCacheStore::AddContent

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 216 · function

```
void UE::DerivedData::FTestCacheStore::AddContent(const FCompressedBuffer & Content)
```

AST · строки 216–222

```
218 Если (Content)
220   Вызывает ContentMap.Emplace(Content.GetRawHash(), Content)
```

<a id="sym-944494"></a>

## UE::DerivedData::FTestCacheStore::FindContent

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 224 · function

```
FCompressedBuffer UE::DerivedData::FTestCacheStore::FindContent(const FIoHash & RawHash,uint64 RawSize) const
```

AST · строки 224–231

```
226 Если (const FCompressedBuffer* Content = ContentMap.Find(RawHash); Content && Content->GetRawSize() == RawSize)
228   Возвращает *Content
230 Возвращает {}
```

<a id="sym-944495"></a>

## UE::DerivedData::FTestCacheStore::Put

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 233 · function

```
void UE::DerivedData::FTestCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 233–306

```
238 Объявляет — const int32 Index = PutRequests.Num();
239 Объявляет — const int32 Count = Requests.Num();
240 Вызывает PutRequests.Append(Requests.GetData(), Requests.Num())
241 Обновляет TotalRequestCount операцией += с Count
243 Вызывает ExecuteOrQueue(Owner, [this, Index, Count, OnComplete = MoveTemp(OnComplete)](bool bCancel) { TConstArrayView<FCachePutRequest> Requests = MakeArrayView(PutRequests).Mid(Index, Count); if (bCancel) { CanceledRequestCount += Count; return CompleteWithStatus(Requests, OnComplete, EStatus::Canceled); } for (const FCachePutRequest& Request : Requests) { bool bOk = false; const ECachePolicy RecordPolicy = Request.Policy.GetRecordPolicy(); if (EnumHasAnyFlags(CacheStorePolicy, RecordPolicy & ECachePolicy::Store)) { bOk = true; const FCacheKey& Key = Request.Record.GetKey(); const bool bPartial = EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord); TArray<FValueWithId> Values(Request.Record.GetValues()); for (FValueWithId& Value : Values) { const ECachePolicy ValuePolicy = Request.Policy.GetValuePolicy(Value.GetId()); if (EnumHasAnyFlags(CacheStorePolicy, ValuePolicy & ECachePolicy::Store)) { if (Value.HasData()) { AddContent(Value.GetData()); } else if (FCompressedBuffer Content = FindContent(Value.GetRawHash(), Value.GetRawSize())) { Value = FValueWithId(Value.GetId(), MoveTemp(Content)); } else { bOk &= bPartial; } } } bool bExistingOk = false; if (EnumHasAnyFlags(CacheStorePolicy, RecordPolicy & ECachePolicy::Query)) { bExistingOk = RecordMap.Contains(Key); for (const FValueWithId& Value : FindRecord(Key)) { const ECachePolicy ValuePolicy = Request.Policy.GetValuePolicy(Value.GetId()); bExistingOk &= !EnumHasAnyFlags(CacheStorePolicy, ValuePolicy & ECachePolicy::Query) || Value.HasData(); } } if (bOk && !bExistingOk) { AddRecord(Key, Values, &Request.Record.GetMeta()); } } OnComplete(Request.MakeResponse(bOk ? EStatus::Ok : EStatus::Error)); } })
```

<a id="sym-944496"></a>

## UE::DerivedData::FTestCacheStore::Put::__anon50fc710e0102

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 244 · function

```
UE::DerivedData::FTestCacheStore::Put::__anon50fc710e0102(bool bCancel)
```

Лямбда AST · строки 244–305

```
243 Захват лямбды — [this, Index, Count, OnComplete = MoveTemp(OnComplete)]
245 Объявляет — TConstArrayView<FCachePutRequest> Requests = MakeArrayView(PutRequests).Mid(Index, Count);
247 Если (bCancel)
249   Обновляет CanceledRequestCount операцией += с Count
250   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Canceled)
253 Перебор — for (const FCachePutRequest& Request : Requests)
255   Объявляет — bool bOk = false;
257   Объявляет — const ECachePolicy RecordPolicy = Request.Policy.GetRecordPolicy();
258   Если (EnumHasAnyFlags(CacheStorePolicy, RecordPolicy & ECachePolicy::Store))
260     Записывает в bOk значение true
262     Объявляет — const FCacheKey& Key = Request.Record.GetKey();
264     Объявляет — const bool bPartial = EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord);
265     Объявляет — TArray<FValueWithId> Values(Request.Record.GetValues());
266     Перебор — for (FValueWithId& Value : Values)
268       Объявляет — const ECachePolicy ValuePolicy = Request.Policy.GetValuePolicy(Value.GetId());
269       Если (EnumHasAnyFlags(CacheStorePolicy, ValuePolicy & ECachePolicy::Store))
271         Если (Value.HasData())
273           Вызывает AddContent(Value.GetData())
275         Иначе
275           Если (FCompressedBuffer Content = FindContent(Value.GetRawHash(), Value.GetRawSize()))
277             Записывает в Value значение FValueWithId(Value.GetId(), MoveTemp(Content))
279           Иначе
281             Обновляет bOk операцией &= с bPartial
286     Объявляет — bool bExistingOk = false;
287     Если (EnumHasAnyFlags(CacheStorePolicy, RecordPolicy & ECachePolicy::Query))
289       Записывает в bExistingOk значение RecordMap.Contains(Key)
290       Перебор — for (const FValueWithId& Value : FindRecord(Key))
292         Объявляет — const ECachePolicy ValuePolicy = Request.Policy.GetValuePolicy(Value.GetId());
293         Обновляет bExistingOk операцией &= с !EnumHasAnyFlags(CacheStorePolicy, ValuePolicy & ECachePolicy::Query) || Value.HasData()
297     Если (bOk && !bExistingOk)
299       Вызывает AddRecord(Key, Values, &Request.Record.GetMeta())
303   Вызывает OnComplete(Request.MakeResponse(bOk ? EStatus::Ok : EStatus::Error))
```

<a id="sym-944497"></a>

## UE::DerivedData::FTestCacheStore::Get

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 308 · function

```
void UE::DerivedData::FTestCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 308–357

```
313 Объявляет — const int32 Index = GetRequests.Num();
314 Объявляет — const int32 Count = Requests.Num();
315 Вызывает GetRequests.Append(Requests.GetData(), Requests.Num())
316 Обновляет TotalRequestCount операцией += с Count
318 Вызывает ExecuteOrQueue(Owner, [this, Index, Count, OnComplete = MoveTemp(OnComplete)](bool bCancel) { TConstArrayView<FCacheGetRequest> Requests = MakeArrayView(GetRequests).Mid(Index, Count); if (bCancel) { CanceledRequestCount += Count; return CompleteWithStatus(Requests, OnComplete, EStatus::Canceled); } for (const FCacheGetRequest& Request : Requests) { bool bOk = false; FCacheRecordBuilder RecordBuilder(Request.Key); const ECachePolicy RecordPolicy = Request.Policy.GetRecordPolicy(); if (EnumHasAnyFlags(CacheStorePolicy, RecordPolicy & ECachePolicy::Query)) { bOk = true; FCbObject Meta; for (const FValueWithId& Value : FindRecord(Request.Key, &Meta)) { const ECachePolicy ValuePolicy = Request.Policy.GetValuePolicy(Value.GetId()); const bool bSkipData = EnumHasAnyFlags(ValuePolicy, ECachePolicy::SkipData); const bool bQuery = EnumHasAnyFlags(ValuePolicy, ECachePolicy::Query); bOk &= !bQuery || Value.HasData(); RecordBuilder.AddValue(bQuery && !bSkipData ? Value : Value.RemoveData()); } if (!bOk && !EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord)) { RecordBuilder = FCacheRecordBuilder(Request.Key); } } OnComplete({Request.Name, RecordBuilder.Build(), Request.UserData, bOk ? EStatus::Ok : EStatus::Error}); } })
```

<a id="sym-944498"></a>

## UE::DerivedData::FTestCacheStore::Get::__anon50fc710e0202

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 319 · function

```
UE::DerivedData::FTestCacheStore::Get::__anon50fc710e0202(bool bCancel)
```

Лямбда AST · строки 319–356

```
318 Захват лямбды — [this, Index, Count, OnComplete = MoveTemp(OnComplete)]
320 Объявляет — TConstArrayView<FCacheGetRequest> Requests = MakeArrayView(GetRequests).Mid(Index, Count);
322 Если (bCancel)
324   Обновляет CanceledRequestCount операцией += с Count
325   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Canceled)
328 Перебор — for (const FCacheGetRequest& Request : Requests)
330   Объявляет — bool bOk = false;
331   Объявляет — FCacheRecordBuilder RecordBuilder(Request.Key);
333   Объявляет — const ECachePolicy RecordPolicy = Request.Policy.GetRecordPolicy();
334   Если (EnumHasAnyFlags(CacheStorePolicy, RecordPolicy & ECachePolicy::Query))
336     Записывает в bOk значение true
338     Объявляет — FCbObject Meta;
339     Перебор — for (const FValueWithId& Value : FindRecord(Request.Key, &Meta))
341       Объявляет — const ECachePolicy ValuePolicy = Request.Policy.GetValuePolicy(Value.GetId());
342       Объявляет — const bool bSkipData = EnumHasAnyFlags(ValuePolicy, ECachePolicy::SkipData);
343       Объявляет — const bool bQuery = EnumHasAnyFlags(ValuePolicy, ECachePolicy::Query);
344       Обновляет bOk операцией &= с !bQuery || Value.HasData()
345       Вызывает RecordBuilder.AddValue(bQuery && !bSkipData ? Value : Value.RemoveData())
348     Если (!bOk && !EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord))
350       Записывает в RecordBuilder значение FCacheRecordBuilder(Request.Key)
354   Вызывает OnComplete({Request.Name, RecordBuilder.Build(), Request.UserData, bOk ? EStatus::Ok : EStatus::Error})
```

<a id="sym-944499"></a>

## UE::DerivedData::FTestCacheStore::PutValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 359 · function

```
void UE::DerivedData::FTestCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 359–389

```
364 Объявляет — const int32 Index = PutValueRequests.Num();
365 Объявляет — const int32 Count = Requests.Num();
366 Вызывает PutValueRequests.Append(Requests.GetData(), Requests.Num())
367 Обновляет TotalRequestCount операцией += с Count
369 Вызывает ExecuteOrQueue(Owner, [this, Index, Count, OnComplete = MoveTemp(OnComplete)](bool bCancel) { TConstArrayView<FCachePutValueRequest> Requests = MakeArrayView(PutValueRequests).Mid(Index, Count); if (bCancel) { CanceledRequestCount += Count; return CompleteWithStatus(Requests, OnComplete, EStatus::Canceled); } for (const FCachePutValueRequest& Request : Requests) { const bool bOk = EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Store); if (bOk && (!EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Query) || !FindValue(Request.Key).HasData())) { AddValue(Request.Key, Request.Value); } OnComplete(Request.MakeResponse(bOk ? EStatus::Ok : EStatus::Error)); } })
```

<a id="sym-944500"></a>

## UE::DerivedData::FTestCacheStore::PutValue::__anon50fc710e0302

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 370 · function

```
UE::DerivedData::FTestCacheStore::PutValue::__anon50fc710e0302(bool bCancel)
```

Лямбда AST · строки 370–388

```
369 Захват лямбды — [this, Index, Count, OnComplete = MoveTemp(OnComplete)]
371 Объявляет — TConstArrayView<FCachePutValueRequest> Requests = MakeArrayView(PutValueRequests).Mid(Index, Count);
373 Если (bCancel)
375   Обновляет CanceledRequestCount операцией += с Count
376   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Canceled)
379 Перебор — for (const FCachePutValueRequest& Request : Requests)
381   Объявляет — const bool bOk = EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Store);
382   Если (bOk && (!EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Query) || !FindValue(Request.Key).HasData()))
384     Вызывает AddValue(Request.Key, Request.Value)
386   Вызывает OnComplete(Request.MakeResponse(bOk ? EStatus::Ok : EStatus::Error))
```

<a id="sym-944501"></a>

## UE::DerivedData::FTestCacheStore::GetValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 391 · function

```
void UE::DerivedData::FTestCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 391–430

```
396 Объявляет — const int32 Index = GetValueRequests.Num();
397 Объявляет — const int32 Count = Requests.Num();
398 Вызывает GetValueRequests.Append(Requests.GetData(), Requests.Num())
399 Обновляет TotalRequestCount операцией += с Count
401 Вызывает ExecuteOrQueue(Owner, [this, Index, Count, OnComplete = MoveTemp(OnComplete)](bool bCancel) { TConstArrayView<FCacheGetValueRequest> Requests = MakeArrayView(GetValueRequests).Mid(Index, Count); if (bCancel) { CanceledRequestCount += Count; return CompleteWithStatus(Requests, OnComplete, EStatus::Canceled); } for (const FCacheGetValueRequest& Request : Requests) { bool bOk = false; FValue Value; if (EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Query)) { Value = FindValue(Request.Key); if (Value.HasData()) { bOk = true; if (EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData)) { Value = Value.RemoveData(); } } } OnComplete({Request.Name, Request.Key, MoveTemp(Value), Request.UserData, bOk ? EStatus::Ok : EStatus::Error}); } })
```

<a id="sym-944502"></a>

## UE::DerivedData::FTestCacheStore::GetValue::__anon50fc710e0402

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 402 · function

```
UE::DerivedData::FTestCacheStore::GetValue::__anon50fc710e0402(bool bCancel)
```

Лямбда AST · строки 402–429

```
401 Захват лямбды — [this, Index, Count, OnComplete = MoveTemp(OnComplete)]
403 Объявляет — TConstArrayView<FCacheGetValueRequest> Requests = MakeArrayView(GetValueRequests).Mid(Index, Count);
405 Если (bCancel)
407   Обновляет CanceledRequestCount операцией += с Count
408   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Canceled)
411 Перебор — for (const FCacheGetValueRequest& Request : Requests)
413   Объявляет — bool bOk = false;
414   Объявляет — FValue Value;
415   Если (EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Query))
417     Записывает в Value значение FindValue(Request.Key)
418     Если (Value.HasData())
420       Записывает в bOk значение true
421       Если (EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData))
423         Записывает в Value значение Value.RemoveData()
427   Вызывает OnComplete({Request.Name, Request.Key, MoveTemp(Value), Request.UserData, bOk ? EStatus::Ok : EStatus::Error})
```

<a id="sym-944503"></a>

## UE::DerivedData::FTestCacheStore::GetChunks

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 432 · function

```
void UE::DerivedData::FTestCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 432–489

```
437 Объявляет — const int32 Index = GetChunkRequests.Num();
438 Объявляет — const int32 Count = Requests.Num();
439 Вызывает GetChunkRequests.Append(Requests.GetData(), Requests.Num())
440 Обновляет TotalRequestCount операцией += с Count
442 Вызывает ExecuteOrQueue(Owner, [this, Index, Count, OnComplete = MoveTemp(OnComplete)](bool bCancel) { TConstArrayView<FCacheGetChunkRequest> Requests = MakeArrayView(GetChunkRequests).Mid(Index, Count); if (bCancel) { CanceledRequestCount += Count; return CompleteWithStatus(Requests, OnComplete, EStatus::Canceled); } for (const FCacheGetChunkRequest& Request : Requests) { FIoHash RawHash; uint64 RawSize = 0; FSharedBuffer RawData; EStatus Status = EStatus::Error; if (EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Query)) { FValue Value; if (Request.Id.IsNull()) { Value = FindValue(Request.Key); } else { TConstArrayView<FValueWithId> Values = FindRecord(Request.Key); const int32 ValueIndex = Algo::BinarySearchBy(Values, Request.Id, &FValueWithId::GetId); Value = Values.IsValidIndex(ValueIndex) ? Values[ValueIndex] : FValue::Null; } if (!(Value == FValue::Null)) { const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset); RawSize = FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize); RawHash = Value.GetRawHash(); const bool bExistsOnly = !EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData); if (!bExistsOnly) { FCompressedBufferReader ValueReader(Value.GetData()); RawData = ValueReader.Decompress(RawOffset, RawSize); } Status = bExistsOnly || RawData.GetSize() == RawSize ? EStatus::Ok : EStatus::Error; } } OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, RawHash, MoveTemp(RawData), Request.UserData, Status}); } })
```

<a id="sym-944504"></a>

## UE::DerivedData::FTestCacheStore::GetChunks::__anon50fc710e0502

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 443 · function

```
UE::DerivedData::FTestCacheStore::GetChunks::__anon50fc710e0502(bool bCancel)
```

Лямбда AST · строки 443–488

```
442 Захват лямбды — [this, Index, Count, OnComplete = MoveTemp(OnComplete)]
444 Объявляет — TConstArrayView<FCacheGetChunkRequest> Requests = MakeArrayView(GetChunkRequests).Mid(Index, Count);
446 Если (bCancel)
448   Обновляет CanceledRequestCount операцией += с Count
449   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Canceled)
452 Перебор — for (const FCacheGetChunkRequest& Request : Requests)
454   Объявляет — FIoHash RawHash;
455   Объявляет — uint64 RawSize = 0;
456   Объявляет — FSharedBuffer RawData;
457   Объявляет — EStatus Status = EStatus::Error;
458   Если (EnumHasAnyFlags(CacheStorePolicy, Request.Policy & ECachePolicy::Query))
460     Объявляет — FValue Value;
461     Если (Request.Id.IsNull())
463       Записывает в Value значение FindValue(Request.Key)
465     Иначе
467       Объявляет — TConstArrayView<FValueWithId> Values = FindRecord(Request.Key);
468       Объявляет — const int32 ValueIndex = Algo::BinarySearchBy(Values, Request.Id, &FValueWithId::GetId);
469       Записывает в Value значение Values.IsValidIndex(ValueIndex) ? Values[ValueIndex] : FValue::Null
471     Если (!(Value == FValue::Null))
473       Объявляет — const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
474       Записывает в RawSize значение FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize)
475       Записывает в RawHash значение Value.GetRawHash()
476       Объявляет — const bool bExistsOnly = !EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData);
477       Если (!bExistsOnly)
479         Объявляет — FCompressedBufferReader ValueReader(Value.GetData());
480         Записывает в RawData значение ValueReader.Decompress(RawOffset, RawSize)
482       Записывает в Status значение bExistsOnly || RawData.GetSize() == RawSize ? EStatus::Ok : EStatus::Error
485   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, RawHash, MoveTemp(RawData), Request.UserData, Status})
```

<a id="sym-944505"></a>

## UE::DerivedData::FTestCacheStore::ExecuteOrQueue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 491 · function

```
void UE::DerivedData::FTestCacheStore::ExecuteOrQueue(IRequestOwner & Owner,TUniqueFunction<void (bool bCancel)> && Function)
```

AST · строки 491–509

```
493 Если (EnumHasAnyFlags(TestFlags, ETestCacheStoreFlags::Async))
495   Объявляет — TRefCountPtr<FAsyncRequest> Request = new FAsyncRequest(Owner, MoveTemp(Function));
496   Если (EnumHasAnyFlags(TestFlags, ETestCacheStoreFlags::Wait))
498     Вызывает Request->Wait()
500   Иначе
502     Вызывает Queue.Emplace(MoveTemp(Request))
505 Иначе
507   Вызывает Function(false)
```

<a id="sym-944506"></a>

## UE::DerivedData::FTestCacheStore::ExecuteAsync

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 511 · function

```
void UE::DerivedData::FTestCacheStore::ExecuteAsync()
```

AST · строки 511–519

```
513 Объявляет — TArray<TRefCountPtr<FAsyncRequest>> Requests;
514 Вызывает Swap(Requests, Queue)
515 Перебор — for (const TRefCountPtr<FAsyncRequest>& Request : Requests)
517   Вызывает Request->Wait()
```

<a id="sym-944507"></a>

## UE::DerivedData::CreateTestCacheStore

Source/Developer/DerivedDataCache/Tests/TestCacheStore.cpp, строка 521 · function

```
ITestCacheStore * UE::DerivedData::CreateTestCacheStore(const TCHAR * Name,ICacheStoreOwner & Owner,const ECacheStoreFlags Flags,const ETestCacheStoreFlags TestFlags)
```

AST · строки 521–524

```
523 Возвращает new FTestCacheStore(Name, Owner, Flags, TestFlags)
```

<a id="sym-944508"></a>

## UE::DerivedData::ITestCacheStore::GetFlags

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 16 · prototype

```
ECacheStoreFlags UE::DerivedData::ITestCacheStore::GetFlags() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944509"></a>

## UE::DerivedData::ITestCacheStore::GetTotalRequestCount

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 17 · prototype

```
uint32 UE::DerivedData::ITestCacheStore::GetTotalRequestCount() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944510"></a>

## UE::DerivedData::ITestCacheStore::GetCanceledRequestCount

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 18 · prototype

```
uint32 UE::DerivedData::ITestCacheStore::GetCanceledRequestCount() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944511"></a>

## UE::DerivedData::ITestCacheStore::AddRecord

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 20 · prototype

```
void UE::DerivedData::ITestCacheStore::AddRecord(const FCacheKey & Key,TConstArrayView<FValueWithId> Values,const FCbObject * Meta=nullptr)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944512"></a>

## UE::DerivedData::ITestCacheStore::FindRecord

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 21 · prototype

```
TConstArrayView<FValueWithId> UE::DerivedData::ITestCacheStore::FindRecord(const FCacheKey & Key,FCbObject * OutMeta=nullptr) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944513"></a>

## UE::DerivedData::ITestCacheStore::AddValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 23 · prototype

```
void UE::DerivedData::ITestCacheStore::AddValue(const FCacheKey & Key,const FValue & Value)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944514"></a>

## UE::DerivedData::ITestCacheStore::FindValue

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 24 · prototype

```
FValue UE::DerivedData::ITestCacheStore::FindValue(const FCacheKey & Key) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944515"></a>

## UE::DerivedData::ITestCacheStore::AddContent

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 26 · prototype

```
void UE::DerivedData::ITestCacheStore::AddContent(const FCompressedBuffer & Content)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944516"></a>

## UE::DerivedData::ITestCacheStore::FindContent

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 27 · prototype

```
FCompressedBuffer UE::DerivedData::ITestCacheStore::FindContent(const FIoHash & RawHash,uint64 RawSize) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944517"></a>

## UE::DerivedData::ITestCacheStore::GetPutRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 29 · prototype

```
TConstArrayView<FCachePutRequest> UE::DerivedData::ITestCacheStore::GetPutRequests() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944518"></a>

## UE::DerivedData::ITestCacheStore::GetGetRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 30 · prototype

```
TConstArrayView<FCacheGetRequest> UE::DerivedData::ITestCacheStore::GetGetRequests() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944519"></a>

## UE::DerivedData::ITestCacheStore::GetPutValueRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 31 · prototype

```
TConstArrayView<FCachePutValueRequest> UE::DerivedData::ITestCacheStore::GetPutValueRequests() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944520"></a>

## UE::DerivedData::ITestCacheStore::GetGetValueRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 32 · prototype

```
TConstArrayView<FCacheGetValueRequest> UE::DerivedData::ITestCacheStore::GetGetValueRequests() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944521"></a>

## UE::DerivedData::ITestCacheStore::GetGetChunkRequests

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 33 · prototype

```
TConstArrayView<FCacheGetChunkRequest> UE::DerivedData::ITestCacheStore::GetGetChunkRequests() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944522"></a>

## UE::DerivedData::ITestCacheStore::ExecuteAsync

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 35 · prototype

```
void UE::DerivedData::ITestCacheStore::ExecuteAsync()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944523"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 47 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(ETestCacheStoreFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-944524"></a>

## UE::DerivedData::CreateTestCacheStore

Source/Developer/DerivedDataCache/Tests/TestCacheStore.h, строка 49 · prototype

```
ITestCacheStore * UE::DerivedData::CreateTestCacheStore(const TCHAR * Name,ICacheStoreOwner & Owner,ECacheStoreFlags Flags,ETestCacheStoreFlags TestFlags)
```

[Разбор связанной реализации](symbols-0945.md#sym-944507)

<a id="sym-944525"></a>

## FLockFile::TryReadAndClear

Source/Developer/DesktopPlatform/Internal/LockFile.h, строка 12 · prototype

```
UE_API bool FLockFile::TryReadAndClear(const TCHAR * FileName,FString & OutContents)
```

[Разбор связанной реализации](symbols-0945.md#sym-944732)

<a id="sym-944526"></a>

## FDesktopPlatformBase::FDesktopPlatformBase

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 28 · function

```
FDesktopPlatformBase::FDesktopPlatformBase()
```

AST · строки 28–31

```
30 Записывает в LauncherInstallationTimestamp значение FDateTime::MinValue()
```

<a id="sym-944527"></a>

## FDesktopPlatformBase::GetEngineDescription

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 33 · function

```
FString FDesktopPlatformBase::GetEngineDescription(const FString & Identifier)
```

AST · строки 33–61

```
36 Если (IsStockEngineRelease(Identifier))
38   Возвращает Identifier
42 Объявляет — FString RootDir;
43 Если (!GetEngineRootDirFromIdentifier(Identifier, RootDir))
45   Возвращает FString()
49 Объявляет — FString PlatformRootDir = RootDir;
50 Вызывает FPaths::MakePlatformFilename(PlatformRootDir)
53 Если (IsSourceDistribution(RootDir))
55   Возвращает FString::Printf(TEXT("Source build at %s"), *PlatformRootDir)
57 Иначе
59   Возвращает FString::Printf(TEXT("Binary build at %s"), *PlatformRootDir)
```

<a id="sym-944528"></a>

## FDesktopPlatformBase::GetCurrentEngineIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 63 · function

```
FString FDesktopPlatformBase::GetCurrentEngineIdentifier()
```

AST · строки 63–70

```
65 Если (CurrentEngineIdentifier.Len() == 0 && !GetEngineIdentifierFromRootDir(FPlatformMisc::RootDir(), CurrentEngineIdentifier))
67   Вызывает CurrentEngineIdentifier.Empty()
69 Возвращает CurrentEngineIdentifier
```

<a id="sym-944529"></a>

## FDesktopPlatformBase::EnumerateLauncherEngineInstallations

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 72 · function

```
void FDesktopPlatformBase::EnumerateLauncherEngineInstallations(TMap<FString,FString> & OutInstallations)
```

AST · строки 72–86

```
75 Вызывает ReadLauncherInstallationList()
78 Цикл — for(TMap<FString, FString>::TConstIterator Iter(LauncherInstallationList); Iter; ++Iter)
80   Объявляет — FString AppName = Iter.Key();
81   Если (AppName.RemoveFromStart(TEXT("UE_"), ESearchCase::CaseSensitive))
83     Вызывает OutInstallations.Add(AppName, Iter.Value())
```

<a id="sym-944530"></a>

## FDesktopPlatformBase::EnumerateLauncherSampleInstallations

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 88 · function

```
void FDesktopPlatformBase::EnumerateLauncherSampleInstallations(TArray<FString> & OutInstallations)
```

AST · строки 88–102

```
91 Вызывает ReadLauncherInstallationList()
94 Цикл — for(TMap<FString, FString>::TConstIterator Iter(LauncherInstallationList); Iter; ++Iter)
96   Объявляет — FString AppName = Iter.Key();
97   Если (!AppName.StartsWith(TEXT("UE_"), ESearchCase::CaseSensitive))
99     Вызывает OutInstallations.Add(Iter.Value())
```

<a id="sym-944531"></a>

## FDesktopPlatformBase::EnumerateLauncherSampleProjects

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 104 · function

```
void FDesktopPlatformBase::EnumerateLauncherSampleProjects(TArray<FString> & OutFileNames)
```

AST · строки 104–117

```
107 Объявляет — TArray<FString> LauncherSampleDirectories;
108 Вызывает EnumerateLauncherSampleInstallations(LauncherSampleDirectories)
111 Цикл — for(int32 Idx = 0; Idx < LauncherSampleDirectories.Num(); Idx++)
113   Объявляет — TArray<FString> FileNames;
114   Вызывает IFileManager::Get().FindFiles(FileNames, *(LauncherSampleDirectories[Idx] / TEXT("*.uproject")), true, false)
115   Вызывает OutFileNames.Append(FileNames)
```

<a id="sym-944532"></a>

## FDesktopPlatformBase::GetEngineRootDirFromIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 119 · function

```
bool FDesktopPlatformBase::GetEngineRootDirFromIdentifier(const FString & Identifier,FString & OutRootDir)
```

AST · строки 119–135

```
122 Объявляет — TMap<FString, FString> Installations;
123 Вызывает EnumerateEngineInstallations(Installations)
126 Цикл — for (TMap<FString, FString>::TConstIterator Iter(Installations); Iter; ++Iter)
128   Если (Iter->Key == Identifier)
130     Записывает в OutRootDir значение Iter->Value
131     Возвращает true
134 Возвращает false
```

<a id="sym-944533"></a>

## FDesktopPlatformBase::GetEngineIdentifierFromRootDir

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 137 · function

```
bool FDesktopPlatformBase::GetEngineIdentifierFromRootDir(const FString & RootDir,FString & OutIdentifier)
```

AST · строки 137–160

```
140 Объявляет — TMap<FString, FString> Installations;
141 Вызывает EnumerateEngineInstallations(Installations)
144 Объявляет — FString NormalizedRootDir = RootDir;
145 Вызывает FPaths::CollapseRelativeDirectories(NormalizedRootDir)
146 Вызывает FPaths::NormalizeDirectoryName(NormalizedRootDir)
149 Цикл — for (TMap<FString, FString>::TConstIterator Iter(Installations); Iter; ++Iter)
151   Если (Iter->Value == NormalizedRootDir)
153     Записывает в OutIdentifier значение Iter->Key
154     Возвращает true
159 Возвращает RegisterEngineInstallation(NormalizedRootDir, OutIdentifier)
```

<a id="sym-944534"></a>

## FDesktopPlatformBase::GetDefaultEngineIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 162 · function

```
bool FDesktopPlatformBase::GetDefaultEngineIdentifier(FString & OutId)
```

AST · строки 162–185

```
164 Объявляет — TMap<FString, FString> Installations;
165 Вызывает EnumerateEngineInstallations(Installations)
167 Объявляет — bool bRes = false;
168 Если (Installations.Num() > 0)
171   Объявляет — TMap<FString, FString>::TConstIterator Iter(Installations);
172   Записывает в OutId значение Iter.Key()
173   Операция — ++Iter
176   Цикл — for(; Iter; ++Iter)
178     Если (IsPreferredEngineIdentifier(Iter.Key(), OutId))
180       Записывает в OutId значение Iter.Key()
184 Возвращает bRes
```

<a id="sym-944535"></a>

## FDesktopPlatformBase::GetDefaultEngineRootDir

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 187 · function

```
bool FDesktopPlatformBase::GetDefaultEngineRootDir(FString & OutDirName)
```

AST · строки 187–191

```
189 Объявляет — FString Identifier;
190 Возвращает GetDefaultEngineIdentifier(Identifier) && GetEngineRootDirFromIdentifier(Identifier, OutDirName)
```

<a id="sym-944536"></a>

## FDesktopPlatformBase::IsPreferredEngineIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 193 · function

```
bool FDesktopPlatformBase::IsPreferredEngineIdentifier(const FString & Identifier,const FString & OtherIdentifier)
```

AST · строки 193–206

```
195 Объявляет — int32 Version = ParseReleaseVersion(Identifier);
196 Объявляет — int32 OtherVersion = ParseReleaseVersion(OtherIdentifier);
198 Если (Version != OtherVersion)
200   Возвращает Version > OtherVersion
202 Иначе
204   Возвращает Identifier > OtherIdentifier
```

<a id="sym-944537"></a>

## FDesktopPlatformBase::TryGetEngineVersion

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 208 · function

```
bool FDesktopPlatformBase::TryGetEngineVersion(const FString & RootDir,FEngineVersion & OutVersion)
```

AST · строки 208–359

```
211 Объявляет — FString VersionText;
212 Если (FFileHelper::LoadFileToString(VersionText, *(RootDir / TEXT("Engine/Build/Build.version"))))
215   Объявляет — TSharedPtr< FJsonObject > Object;
216   Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(VersionText);
217   Если (FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())
219     Объявляет — int32 MajorVersion = 0;
220     Объявляет — int32 MinorVersion = 0;
221     Объявляет — int32 PatchVersion = 0;
222     Если (Object->TryGetNumberField(TEXT("MajorVersion"), MajorVersion) && Object->TryGetNumberField(TEXT("MinorVersion"), MinorVersion) && Object->TryGetNumberField(TEXT("PatchVersion"), PatchVersion))
224       Объявляет — int32 Changelist = 0;
225       Если (!Object->TryGetNumberField(TEXT("Changelist"), Changelist))
227         Записывает в Changelist значение 0
230       Объявляет — int32 IsLicenseeVersion = 0;
231       Если (!Object->TryGetNumberField(TEXT("IsLicenseeVersion"), IsLicenseeVersion))
233         Записывает в IsLicenseeVersion значение 0
236       Объявляет — FString BranchName;
237       Если (!Object->TryGetStringField(TEXT("BranchName"), BranchName))
239         Записывает в BranchName значение FString()
242       Объявляет — int EncodedChangelist = (IsLicenseeVersion == 0)? Changelist : FEngineVersionBase::EncodeLicenseeChangelist(Changelist);
243       Записывает в OutVersion значение FEngineVersion(IntCastChecked<uint16>(MajorVersion), IntCastChecked<uint16>(MinorVersion), IntCastChecked<uint16>(PatchVersion), EncodedChangelist, BranchName)
244       Возвращает true
250 Объявляет — FString VersionHeader;
251 Если (FFileHelper::LoadFileToString(VersionHeader, *(RootDir / TEXT("Engine/Source/Runtime/Launch/Resources/Version.h"))))
253   Объявляет — int32 MajorVersion = -1;
254   Объявляет — int32 MinorVersion = -1;
255   Объявляет — int32 PatchVersion = -1;
256   Объявляет — int32 Changelist = 0;
257   Объявляет — int32 IsLicenseeVersion = 0;
258   Объявляет — FString BranchName;
261   Объявляет — const TCHAR* TextPos = *VersionHeader;
262   Цикл с условием — while(*TextPos)
265     Цикл с условием — while(FChar::IsWhitespace(*TextPos))
267       Операция — TextPos++
271     Объявляет — TArray<FString> Tokens;
272     Цикл с условием — while(*TextPos != '\n' && *TextPos != 0)
274       Если (*TextPos == ' ' || *TextPos == '\t' || *TextPos == '\r')
277         Операция — TextPos++
279       Иначе
279         Если (FChar::IsIdentifier(*TextPos))
282           Объявляет — const TCHAR* TokenStart = TextPos++;
283           Цикл с условием — while(FChar::IsIdentifier(*TextPos))
283             Операция — TextPos++
284           Вызывает Tokens.Add(FString::ConstructFromPtrSize(TokenStart, UE_PTRDIFF_TO_INT32(TextPos - TokenStart)))
286         Иначе
286           Если (*TextPos == '\"')
289             Объявляет — const TCHAR* TokenStart = TextPos++;
290             Цикл с условием — while(*TextPos != 0 && (TextPos == TokenStart + 1 || *(TextPos - 1) != '\"'))
290               Операция — TextPos++
291             Вызывает Tokens.Add(FString::ConstructFromPtrSize(TokenStart, UE_PTRDIFF_TO_INT32(TextPos - TokenStart)))
293           Иначе
293             Если (*TextPos == '/' && *(TextPos + 1) == '/')
296               Обновляет TextPos операцией += с 2
297               Цикл с условием — while(*TextPos != '\n' && *TextPos != 0)
297                 Операция — TextPos++
299             Иначе
299               Если (*TextPos == '/' && *(TextPos + 1) == '*' && *(TextPos + 2) != 0 && *(TextPos + 3) != 0)
302                 Обновляет TextPos операцией += с 4
303                 Цикл с условием — while(*TextPos != 0 && (*(TextPos - 2) != '*' || *(TextPos - 1) != '/'))
303                   Операция — TextPos++
305               Иначе
308                 Вызывает Tokens.Add(FString::ConstructFromPtrSize(TextPos, 1))
309                 Операция — TextPos++
314     Если (Tokens.Num() >= 4 && Tokens[0] == "#" && Tokens[1] == "define")
316       Если (FChar::IsDigit(Tokens[3][0]))
318         Если (Tokens[2] == "ENGINE_MAJOR_VERSION")
320           Записывает в MajorVersion значение FCString::Atoi(*Tokens[3])
322         Иначе
322           Если (Tokens[2] == "ENGINE_MINOR_VERSION")
324             Записывает в MinorVersion значение FCString::Atoi(*Tokens[3])
326           Иначе
326             Если (Tokens[2] == "ENGINE_PATCH_VERSION")
328               Записывает в PatchVersion значение FCString::Atoi(*Tokens[3])
330             Иначе
330               Если (Tokens[2] == "BUILT_FROM_CHANGELIST")
332                 Записывает в Changelist значение FCString::Atoi(*Tokens[3])
334               Иначе
334                 Если (Tokens[2] == "ENGINE_IS_LICENSEE_VERSION")
336                   Записывает в IsLicenseeVersion значение FCString::Atoi(*Tokens[3])
339       Иначе
339         Если (Tokens[3].StartsWith("\"") && Tokens[3].EndsWith("\""))
341           Если (Tokens[2] == "BRANCH_NAME")
343             Записывает в BranchName значение Tokens[3].TrimQuotes()
350   Если (MajorVersion != -1 && MinorVersion != -1 && PatchVersion != -1)
352     Объявляет — int EncodedChangelist = (IsLicenseeVersion == 0)? Changelist : FEngineVersionBase::EncodeLicenseeChangelist(Changelist);
353     Записывает в OutVersion значение FEngineVersion(IntCastChecked<uint16>(MajorVersion), IntCastChecked<uint16>(MinorVersion), IntCastChecked<uint16>(PatchVersion), EncodedChangelist, BranchName)
354     Возвращает true
358 Возвращает false
```

<a id="sym-944538"></a>

## FDesktopPlatformBase::IsStockEngineRelease

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 361 · function

```
bool FDesktopPlatformBase::IsStockEngineRelease(const FString & Identifier)
```

AST · строки 361–365

```
363 Объявляет — FGuid Guid;
364 Возвращает !FGuid::Parse(Identifier, Guid)
```

<a id="sym-944539"></a>

## FDesktopPlatformBase::TryParseStockEngineVersion

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 367 · function

```
bool FDesktopPlatformBase::TryParseStockEngineVersion(const FString & Identifier,FEngineVersion & OutVersion)
```

AST · строки 367–385

```
369 Объявляет — TCHAR* End;
371 Объявляет — uint64 Major = FCString::Strtoui64(*Identifier, &End, 10);
372 Если (Major > MAX_uint16 || *(End++) != '.')
374   Возвращает false
377 Объявляет — uint64 Minor = FCString::Strtoui64(End, &End, 10);
378 Если (Minor > MAX_uint16 || *End != 0)
380   Возвращает false
383 Записывает в OutVersion значение FEngineVersion(IntCastChecked<uint16>(Major), IntCastChecked<uint16>(Minor), 0, 0, TEXT(""))
384 Возвращает true
```

<a id="sym-944540"></a>

## FDesktopPlatformBase::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 387 · function

```
bool FDesktopPlatformBase::IsSourceDistribution(const FString & EngineRootDir)
```

AST · строки 387–392

```
390 Объявляет — FString SourceBuildPath = EngineRootDir / TEXT("Engine/Build/SourceDistribution.txt");
391 Возвращает (IFileManager::Get().FileSize(*SourceBuildPath) >= 0)
```

<a id="sym-944541"></a>

## FDesktopPlatformBase::IsPerforceBuild

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 394 · function

```
bool FDesktopPlatformBase::IsPerforceBuild(const FString & EngineRootDir)
```

AST · строки 394–399

```
397 Объявляет — FString PerforceBuildPath = EngineRootDir / TEXT("Engine/Build/PerforceBuild.txt");
398 Возвращает (IFileManager::Get().FileSize(*PerforceBuildPath) >= 0)
```

<a id="sym-944542"></a>

## FDesktopPlatformBase::IsValidRootDirectory

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 401 · function

```
bool FDesktopPlatformBase::IsValidRootDirectory(const FString & RootDir)
```

AST · строки 401–421

```
404 Объявляет — FString EngineBinariesDirName = RootDir / TEXT("Engine/Binaries");
405 Вызывает FPaths::NormalizeDirectoryName(EngineBinariesDirName)
406 Если (!IFileManager::Get().DirectoryExists(*EngineBinariesDirName))
408   Возвращает false
412 Объявляет — FString EngineBuildDirName = RootDir / TEXT("Engine/Build");
413 Вызывает FPaths::NormalizeDirectoryName(EngineBuildDirName)
414 Если (!IFileManager::Get().DirectoryExists(*EngineBuildDirName))
416   Возвращает false
420 Возвращает true
```

<a id="sym-944543"></a>

## FDesktopPlatformBase::SetEngineIdentifierForProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 423 · function

```
bool FDesktopPlatformBase::SetEngineIdentifierForProject(const FString & ProjectFileName,const FString & InIdentifier)
```

AST · строки 423–452

```
426 Объявляет — TSharedPtr<FJsonObject> ProjectFile = LoadProjectFile(ProjectFileName);
427 Если (!ProjectFile.IsValid())
429   Возвращает false
435 Объявляет — FString Identifier = InIdentifier;
436 Если (Identifier.Len() > 0)
438   Объявляет — FString RootDir;
439   Если (GetEngineRootDirFromIdentifier(Identifier, RootDir))
441     Объявляет — const FUProjectDictionary &Dictionary = GetCachedProjectDictionary(RootDir);
442     Если (!Dictionary.IsForeignProject(ProjectFileName))
444       Вызывает Identifier.Empty()
450 Вызывает ProjectFile->SetStringField(TEXT("EngineAssociation"), Identifier)
451 Возвращает SaveProjectFile(ProjectFileName, ProjectFile)
```

<a id="sym-944544"></a>

## FDesktopPlatformBase::GetEngineIdentifierForProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 454 · function

```
bool FDesktopPlatformBase::GetEngineIdentifierForProject(const FString & ProjectFileName,FString & OutIdentifier)
```

AST · строки 454–513

```
456 Вызывает OutIdentifier.Empty()
459 Объявляет — TSharedPtr<FJsonObject> ProjectFile = LoadProjectFile(ProjectFileName);
460 Если (!ProjectFile.IsValid())
462   Возвращает false
466 Объявляет — TSharedPtr<FJsonValue> Value = ProjectFile->TryGetField(TEXT("EngineAssociation"));
467 Если (Value.IsValid() && Value->Type == EJson::String)
469   Записывает в OutIdentifier значение Value->AsString()
470   Если (OutIdentifier.Len() > 0)
473     Если (OutIdentifier.Contains(TEXT("/")) || OutIdentifier.Contains("\\"))
475       Объявляет — FString EngineRootDir = FPaths::ConvertRelativePathToFull(FPaths::GetPath(ProjectFileName), OutIdentifier);
476       Если (!GetEngineIdentifierFromRootDir(EngineRootDir, OutIdentifier))
478         Возвращает false
481     Возвращает true
486 Объявляет — FString ParentDir = FPaths::GetPath(ProjectFileName);
487 Вызывает FPaths::NormalizeDirectoryName(ParentDir)
490 Объявляет — int32 SeparatorIdx;
491 Цикл с условием — while(ParentDir.FindLastChar(TEXT('/'), SeparatorIdx))
493   Вызывает ParentDir.RemoveAt(SeparatorIdx, ParentDir.Len() - SeparatorIdx)
494   Если (IsValidRootDirectory(ParentDir) && GetEngineIdentifierFromRootDir(ParentDir, OutIdentifier))
496     Возвращает true
501 Объявляет — FString EngineVersionString;
502 Если (ProjectFile->TryGetStringField(TEXT("EngineVersion"), EngineVersionString) && EngineVersionString.Len() > 0)
504   Объявляет — FEngineVersion EngineVersion;
505   Если (FEngineVersion::Parse(EngineVersionString, EngineVersion) && EngineVersion.HasChangelist() && EngineVersion.ToString(EVersionComponent::Minor) == TEXT("4.0"))
507     Записывает в OutIdentifier значение TEXT("4.0")
508     Возвращает true
512 Возвращает false
```

<a id="sym-944545"></a>

## FDesktopPlatformBase::OpenProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 515 · function

```
bool FDesktopPlatformBase::OpenProject(const FString & ProjectFileName)
```

AST · строки 515–519

```
517 Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*ProjectFileName)
518 Возвращает true
```

<a id="sym-944546"></a>

## FDesktopPlatformBase::CleanGameProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 521 · function

```
bool FDesktopPlatformBase::CleanGameProject(const FString & ProjectDir,FString & OutFailPath,FFeedbackContext * Warn)
```

AST · строки 521–564

```
524 Вызывает Warn->BeginSlowTask(LOCTEXT("CleaningProject", "Removing stale build products..."), true)
527 Объявляет — TArray<FString> FileNames;
528 Объявляет — TArray<FString> DirectoryNames;
529 Вызывает GetProjectBuildProducts(ProjectDir, FileNames, DirectoryNames)
532 Цикл — for(int32 Idx = 0; Idx < FileNames.Num(); Idx++)
535   Если (!IFileManager::Get().Delete(*FileNames[Idx]))
537     Записывает в OutFailPath значение FileNames[Idx]
538     Вызывает Warn->EndSlowTask()
539     Возвращает false
543   Вызывает Warn->UpdateProgress(Idx, FileNames.Num() + DirectoryNames.Num())
547 Цикл — for(int32 Idx = 0; Idx < DirectoryNames.Num(); Idx++)
550   Если (!IFileManager::Get().DeleteDirectory(*DirectoryNames[Idx], false, true))
552     Записывает в OutFailPath значение DirectoryNames[Idx]
553     Вызывает Warn->EndSlowTask()
554     Возвращает false
558   Вызывает Warn->UpdateProgress(Idx + FileNames.Num(), FileNames.Num() + DirectoryNames.Num())
562 Вызывает Warn->EndSlowTask()
563 Возвращает true
```

<a id="sym-944547"></a>

## FDesktopPlatformBase::CompileGameProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 566 · function

```
bool FDesktopPlatformBase::CompileGameProject(const FString & RootDir,const FString & ProjectFileName,FFeedbackContext * Warn,ECompilationResult::Type * OutResult)
```

AST · строки 566–598

```
568 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
571 Объявляет — FString Arguments = FString::Printf(TEXT("%s %s"), ModuleManager.GetUBTConfiguration(), FPlatformMisc::GetUBTPlatform());
574 Если ( ProjectFileName.IsEmpty() )
576   Записывает в Arguments значение TEXT("UnrealEditor ") + Arguments
578 Иначе
580   Обновляет Arguments операцией += с FString::Printf(TEXT(" -Project=\"%s\" -TargetType=Editor"), *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ProjectFileName))
584 Обновляет Arguments операцией += с " -Progress -NoEngineChanges -NoHotReloadFromIDE"
587 Объявляет — int32 ExitCode;
588 Объявляет — bool bResult = static_cast<IDesktopPlatform*>(this)->RunUnrealBuildTool(LOCTEXT("CompilingProject", "Compiling project..."), RootDir, Arguments, Warn, ExitCode);
589 Если (OutResult != nullptr)
591   Записывает в *OutResult значение (ECompilationResult::Type)ExitCode
595 Вызывает ModuleManager.ResetModulePathsCache()
597 Возвращает bResult
```

<a id="sym-944548"></a>

## FDesktopPlatformBase::GenerateProjectFiles

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 600 · function

```
bool FDesktopPlatformBase::GenerateProjectFiles(const FString & RootDir,const FString & ProjectFileName,FFeedbackContext * Warn,FString LogFilePath)
```

AST · строки 600–651

```
602 Объявляет — FString Arguments = TEXT(" -projectfiles");
605 Если ( !ProjectFileName.IsEmpty() && GetCachedProjectDictionary(RootDir).IsForeignProject(ProjectFileName) )
608   Объявляет — const FUProjectDictionary &ProjectDictionary = GetCachedProjectDictionary(RootDir);
609   Если (ProjectDictionary.IsForeignProject(ProjectFileName))
611     Обновляет Arguments операцией += с FString::Printf(TEXT(" -project=\"%s\""), *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ProjectFileName))
614     Обновляет Arguments операцией += с TEXT(" -game")
617     Если (IsSourceDistribution(RootDir))
619       Обновляет Arguments операцией += с TEXT(" -engine")
621     Иначе
625       Обновляет Arguments операцией += с TEXT(" -rocket")
629 Обновляет Arguments операцией += с TEXT(" -progress")
631 Если (!LogFilePath.IsEmpty())
633   Обновляет Arguments операцией += с FString::Printf(TEXT(" -log=\"%s\""), *LogFilePath)
637 Объявляет — bool bRes = true;
638 Вызывает Warn->BeginSlowTask(LOCTEXT("GeneratingProjectFiles", "Generating project files..."), true, true)
639 Если (!FPaths::FileExists(GetUnrealBuildToolExecutableFilename(RootDir)))
641   Вызывает Warn->StatusUpdate(0, 1, LOCTEXT("BuildingUBT", "Building UnrealBuildTool..."))
642   Записывает в bRes значение BuildUnrealBuildTool(RootDir, *Warn)
644 Если (bRes)
646   Вызывает Warn->StatusUpdate(0, 1, LOCTEXT("GeneratingProjectFiles", "Generating project files..."))
647   Записывает в bRes значение RunUnrealBuildTool(LOCTEXT("GeneratingProjectFiles", "Generating project files..."), RootDir, Arguments, Warn)
649 Вызывает Warn->EndSlowTask()
650 Возвращает bRes
```

<a id="sym-944549"></a>

## FDesktopPlatformBase::IsUnrealBuildToolAvailable

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 653 · function

```
bool FDesktopPlatformBase::IsUnrealBuildToolAvailable()
```

AST · строки 653–664

```
656 Если (FApp::IsEngineInstalled())
658   Возвращает FPaths::FileExists(GetUnrealBuildToolExecutableFilename(FPaths::RootDir()))
660 Иначе
662   Возвращает FPaths::FileExists(GetUnrealBuildToolProjectFileName(FPaths::RootDir()))
```

<a id="sym-944550"></a>

## FDesktopPlatformBase::InvokeUnrealBuildToolSync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 666 · function

```
bool FDesktopPlatformBase::InvokeUnrealBuildToolSync(const FString & InCmdLineParams,FOutputDevice & Ar,bool bSkipBuildUBT,int32 & OutReturnCode,FString & OutProcOutput)
```

AST · строки 666–703

```
668 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDesktopPlatformBase::InvokeUnrealBuildToolSync)
669 Объявляет — void* PipeRead = nullptr;
670 Объявляет — void* PipeWrite = nullptr;
672 Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
674 Объявляет — bool bInvoked = false;
675 Объявляет — FProcHandle ProcHandle = InvokeUnrealBuildToolAsync(InCmdLineParams, Ar, PipeRead, PipeWrite, bSkipBuildUBT);
676 Если (ProcHandle.IsValid())
679   Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcHandle))
681     Обновляет OutProcOutput операцией += с FPlatformProcess::ReadPipe(PipeRead)
682     Вызывает FPlatformProcess::Sleep(0.1f)
684   Записывает в bInvoked значение true
685   Объявляет — bool bGotReturnCode = FPlatformProcess::GetProcReturnCode(ProcHandle, &OutReturnCode);
686   Вызывает check(bGotReturnCode)
688 Иначе
690   Записывает в bInvoked значение false
691   Записывает в OutReturnCode значение -1
692   Записывает в OutProcOutput значение TEXT("")
696 Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
697 Если (ProcHandle.IsValid())
699   Вызывает FPlatformProcess::CloseProc(ProcHandle)
702 Возвращает bInvoked
```

<a id="sym-944551"></a>

## FDesktopPlatformBase::InvokeUnrealBuildToolAsync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 705 · function

```
FProcHandle FDesktopPlatformBase::InvokeUnrealBuildToolAsync(const FString & InCmdLineParams,FOutputDevice & Ar,void * & OutReadPipe,void * & OutWritePipe,bool bSkipBuildUBT)
```

AST · строки 705–755

```
707 Объявляет — FString CmdLineParams = InCmdLineParams;
710 Объявляет — FString ExecutableFileName = GetUnrealBuildToolExecutableFilename(FPaths::RootDir());
713 Объявляет — bool bSkipBuild = FApp::IsEngineInstalled() || bSkipBuildUBT;
714 Если (!bSkipBuild)
718   Объявляет — static bool bSuccessfullyBuiltUBTOnce = false;
719   Если (!bSuccessfullyBuiltUBTOnce)
721     Вызывает Ar.Log(TEXT("Building UnrealBuildTool..."))
722     Если (BuildUnrealBuildTool(FPaths::RootDir(), Ar))
724       Записывает в bSuccessfullyBuiltUBTOnce значение true
726     Иначе
729       Вызывает Ar.Log(TEXT("Failed to build UnrealBuildTool."))
730       Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Failed to compile UnrealBuildTool (project file is '%ls', exe path is '%ls')", *GetUnrealBuildToolProjectFileName(FPaths::RootDir()), *ExecutableFileName)
731       Возвращает FProcHandle()
736 Ветка препроцессора — #if PLATFORM_LINUX
737   Обновляет CmdLineParams операцией += с (" -progress")
740 Вызывает Ar.Logf(TEXT("Launching UnrealBuildTool... [%s %s]"), *ExecutableFileName, *CmdLineParams)
743 Объявляет — const bool bLaunchDetached = false;
744 Объявляет — const bool bLaunchHidden = true;
745 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
747 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*ExecutableFileName, *CmdLineParams, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, NULL, 0, NULL, OutWritePipe);
748 Если (!ProcHandle.IsValid())
750   Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Failed to launch UnrealBuildTool (exe path is '%ls')", *ExecutableFileName)
751   Вызывает Ar.Logf(TEXT("Failed to launch Unreal Build Tool. (%s)"), *ExecutableFileName)
754 Возвращает ProcHandle
```

<a id="sym-944552"></a>

## FDesktopPlatformBase::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 757 · function

```
bool FDesktopPlatformBase::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn)
```

AST · строки 757–761

```
759 Объявляет — int32 ExitCode;
760 Возвращает static_cast<IDesktopPlatform*>(this)->RunUnrealBuildTool(Description, RootDir, Arguments, Warn, ExitCode)
```

<a id="sym-944553"></a>

## FDesktopPlatformBase::IsUnrealBuildToolRunning

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 763 · function

```
bool FDesktopPlatformBase::IsUnrealBuildToolRunning()
```

AST · строки 763–813

```
765 Объявляет — FString RunsDir = FPaths::Combine(FPaths::EngineIntermediateDir(), TEXT("UbtRuns"));
766 Если (!FPaths::DirectoryExists(RunsDir))
768   Возвращает false
771 Объявляет — bool bIsRunning = false;
772 Вызывает IFileManager::Get().IterateDirectory(*RunsDir, [&bIsRunning](const TCHAR* Pathname, bool bIsDirectory) { if (!bIsDirectory) { bool bDeleteFile = true; FString Filename = FPaths::GetBaseFilename(FString(Pathname)); const TCHAR* Delim = FCString::Strchr(*Filename, '_'); if (Delim != nullptr) { FStringView Pid(*Filename, UE_PTRDIFF_TO_INT32(Delim - *Filename)); int ProcessId = 0; LexFromString(ProcessId, Pid); FString EntryFullPath = FPlatformProcess::GetApplicationName(ProcessId); if (!EntryFullPath.IsEmpty()) { EntryFullPath.ToUpperInline(); const auto Utf8String = StringCast<UTF8CHAR>(*EntryFullPath); FMD5Hash Hash; LexFromString(Hash, Delim + 1); FMD5 Md5Gen; Md5Gen.Update(reinterpret_cast<const uint8*>(Utf8String.Get()), Utf8String.Length()); FMD5Hash TestHash; TestHash.Set(Md5Gen); if (Hash == TestHash) { bDeleteFile = false; bIsRunning = true; } } if (bDeleteFile) { IFileManager::Get().Delete(Pathname); } } } return true; })
812 Возвращает bIsRunning
```

<a id="sym-944554"></a>

## FDesktopPlatformBase::IsUnrealBuildToolRunning::__anon0365ba5d0102

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 773 · function

```
FDesktopPlatformBase::IsUnrealBuildToolRunning::__anon0365ba5d0102(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 773–810

```
772 Захват лямбды — [&bIsRunning]
774 Если (!bIsDirectory)
776   Объявляет — bool bDeleteFile = true;
778   Объявляет — FString Filename = FPaths::GetBaseFilename(FString(Pathname));
779   Объявляет — const TCHAR* Delim = FCString::Strchr(*Filename, '_');
780   Если (Delim != nullptr)
782     Объявляет — FStringView Pid(*Filename, UE_PTRDIFF_TO_INT32(Delim - *Filename));
783     Объявляет — int ProcessId = 0;
784     Вызывает LexFromString(ProcessId, Pid)
785     Объявляет — FString EntryFullPath = FPlatformProcess::GetApplicationName(ProcessId);
786     Если (!EntryFullPath.IsEmpty())
788       Вызывает EntryFullPath.ToUpperInline()
789       Объявляет — const auto Utf8String = StringCast<UTF8CHAR>(*EntryFullPath);
790       Объявляет — FMD5Hash Hash;
791       Вызывает LexFromString(Hash, Delim + 1)
793       Объявляет — FMD5 Md5Gen;
794       Вызывает Md5Gen.Update(reinterpret_cast<const uint8*>(Utf8String.Get()), Utf8String.Length())
795       Объявляет — FMD5Hash TestHash;
796       Вызывает TestHash.Set(Md5Gen)
797       Если (Hash == TestHash)
799         Записывает в bDeleteFile значение false
800         Записывает в bIsRunning значение true
803     Если (bDeleteFile)
805       Вызывает IFileManager::Get().Delete(Pathname)
809 Возвращает true
```

<a id="sym-944555"></a>

## FDesktopPlatformBase::GetOidcAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 815 · function

```
bool FDesktopPlatformBase::GetOidcAccessToken(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST · строки 815–825

```
817 Объявляет — FString BaseArguments;
818 Обновляет BaseArguments операцией += с FString::Printf(TEXT(" --Service=\"%s\""), *ProviderIdentifier)
819 Если (ProjectFileName.Len() > 0)
821   Обновляет BaseArguments операцией += с FString::Printf(TEXT(" --project=\"%s\""), *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::GetPath(*ProjectFileName)))
824 Возвращает GetOidcAccessTokenInternal(RootDir, BaseArguments, InteractionLevel, Warn, OutToken, OutTokenExpiresAt, bOutWasInteractiveLogin)
```

<a id="sym-944556"></a>

## FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 827 · function

```
bool FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig(const FString & RootDir,const FString & RemoteHost,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST · строки 827–833

```
829 Объявляет — FString BaseArguments;
830 Обновляет BaseArguments операцией += с FString::Printf(TEXT(" --AuthConfigUrl=\"%s\""), *RemoteHost)
832 Возвращает GetOidcAccessTokenInternal(RootDir, BaseArguments, InteractionLevel, Warn, OutToken, OutTokenExpiresAt, bOutWasInteractiveLogin)
```

<a id="sym-944557"></a>

## FDesktopPlatformBase::GetOidcAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 835 · function

```
bool FDesktopPlatformBase::GetOidcAccessToken(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST · строки 835–839

```
837 Объявляет — const EDesktopLoginInteractionLevel InteractionLevel = bUnattended ? EDesktopLoginInteractionLevel::None : EDesktopLoginInteractionLevel::Interactive;
838 Возвращает GetOidcAccessToken(RootDir, ProjectFileName, ProviderIdentifier, InteractionLevel, Warn, OutToken, OutTokenExpiresAt, bOutWasInteractiveLogin)
```

<a id="sym-944558"></a>

## FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 841 · function

```
bool FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig(const FString & RootDir,const FString & RemoteHost,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST · строки 841–845

```
843 Объявляет — const EDesktopLoginInteractionLevel InteractionLevel = bUnattended ? EDesktopLoginInteractionLevel::None : EDesktopLoginInteractionLevel::Interactive;
844 Возвращает GetOidcAccessTokenWithRemoteConfig(RootDir, RemoteHost, InteractionLevel, Warn, OutToken, OutTokenExpiresAt, bOutWasInteractiveLogin)
```

<a id="sym-944559"></a>

## FDesktopPlatformBase::GetOidcTokenStatus

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 847 · function

```
bool FDesktopPlatformBase::GetOidcTokenStatus(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,FFeedbackContext * Warn,int & OutStatus)
```

AST · строки 847–893

```
849 Вызывает IFileManager::Get().MakeDirectory(*FPaths::ProjectIntermediateDir(), /*bTree*/ true)
850 Объявляет — FString ResultFilePath = FPaths::CreateTempFilename(*FPaths::ProjectIntermediateDir(), TEXT("oidcToken-status.json"));
852 Объявляет — FString Arguments = TEXT(" ");
853 Обновляет Arguments операцией += с FString::Printf(TEXT(" --Service=\"%s\""), *ProviderIdentifier)
854 Обновляет Arguments операцией += с FString::Printf(TEXT(" --OutFile=\"%s\""), *ResultFilePath)
855 Обновляет Arguments операцией += с FString::Printf(TEXT(" --project=\"%s\""), *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::ProjectDir()))
857 Объявляет — bool bRes = true;
858 Объявляет — int32 ExitCode;
859 Объявляет — FString ProcessStdout;
860 Записывает в bRes значение InvokeOidcTokenToolSync(LOCTEXT("GetOidcAccessTokenStatus", "Fetching OIDC Access Token Status..."), RootDir, Arguments, Warn, ExitCode, ProcessStdout)
862 Если (!bRes)
864   Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Failed to run OidcToken to determine token status (project file is '%ls', exe path is '%ls')", *ProjectFileName, *GetOidcTokenExecutableFilename(RootDir))
865   Возвращает false
869 Объявляет — FString TokenText;
870 Если (FFileHelper::LoadFileToString(TokenText, *ResultFilePath))
873   Объявляет — TSharedPtr< FJsonObject > Object;
874   Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(TokenText);
875   Если (FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())
877     Объявляет — int Status;
878     Если (Object->TryGetNumberField(TEXT("Status"), Status))
880       Записывает в OutStatus значение Status
883       Вызывает IFileManager::Get().Delete(*ResultFilePath, true, false, true)
885       Возвращает true
891 Вызывает IFileManager::Get().Delete(*ResultFilePath, true, false, true)
892 Возвращает false
```

<a id="sym-944560"></a>

## FDesktopPlatformBase::ReadHordeUrlWithoutCache

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 895 · function

```
FString FDesktopPlatformBase::ReadHordeUrlWithoutCache(FString & OutHordeUrlConfigSource)
```

AST · строки 895–945

```
898 Объявляет — FString Url = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL"));
899 Если (!Url.IsEmpty())
901   Записывает в OutHordeUrlConfigSource значение TEXT("Environment variable \"UE_HORDE_URL\"")
902   Возвращает Url
905 Ветка препроцессора — #if PLATFORM_WINDOWS
907   Если (FWindowsPlatformMisc::QueryRegKey(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Epic Games\\Horde"), TEXT("Url"), Url) && !Url.IsEmpty())
909     Записывает в OutHordeUrlConfigSource значение TEXT("Windows registry \"HKEY_CURRENT_USER\\SOFTWARE\\Epic Games\\Horde\"")
910     Возвращает Url
913   Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Epic Games\\Horde"), TEXT("Url"), Url) && !Url.IsEmpty())
915     Записывает в OutHordeUrlConfigSource значение TEXT("Windows registry \"HKEY_LOCAL_MACHINE\\SOFTWARE\\Epic Games\\Horde\"")
916     Возвращает Url
918   Ветка препроцессора — #else
920     Объявляет — FString FileName = FPaths::Combine(FPlatformProcess::UserHomeDir(), TEXT(".horde.json"));
922     Объявляет — FString FileContents;
923     Если (FFileHelper::LoadFileToString(FileContents, *FileName))
925       Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
927       Объявляет — TSharedPtr<FJsonObject> Object;
928       Если (FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid() && Object->TryGetStringField(TEXT("Url"), Url))
930         Записывает в OutHordeUrlConfigSource значение FileName
931         Возвращает Url
937 Если (GConfig->GetString(TEXT("Horde"), TEXT("ServerUrl"), Url, GEngineIni))
939   Записывает в OutHordeUrlConfigSource значение FString::Printf(TEXT("%s INI configuration"), *GEngineIni)
940   Возвращает Url
943 Записывает в OutHordeUrlConfigSource значение TEXT("Not found")
944 Возвращает FString()
```

<a id="sym-944561"></a>

## FDesktopPlatformBase::GetHordeUrl

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 947 · function

```
bool FDesktopPlatformBase::GetHordeUrl(FString & OutHordeUrl,FString * OutHordeUrlConfigSource)
```

AST · строки 947–961

```
949 Если (!bInitializedHordeServerUrl)
951   Записывает в HordeServerUrl значение ReadHordeUrlWithoutCache(HordeServerUrlConfigSource)
952   Записывает в bInitializedHordeServerUrl значение true
955 Записывает в OutHordeUrl значение HordeServerUrl
956 Если (OutHordeUrlConfigSource)
958   Записывает в *OutHordeUrlConfigSource значение HordeServerUrlConfigSource
960 Возвращает !OutHordeUrl.IsEmpty()
```

<a id="sym-944562"></a>

## FDesktopPlatformBase::SetHordeUrl

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 963 · function

```
void FDesktopPlatformBase::SetHordeUrl(const FString & HordeUrl)
```

AST · строки 963–1006

```
965 Записывает в HordeServerUrl значение HordeUrl
966 Записывает в bInitializedHordeServerUrl значение true
967 Записывает в HordeServerUrlConfigSource значение TEXT("Unspecified")
969 Ветка препроцессора — #if PLATFORM_WINDOWS
970   Если (HordeUrl.IsEmpty())
972     Вызывает FPlatformMisc::DeleteStoredValue(TEXT("Epic Games"), TEXT("Horde"), TEXT("Url"))
974   Иначе
976     Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("Horde"), TEXT("Url"), HordeUrl)
978   Ветка препроцессора — #else
979     Объявляет — FString FileName = FPaths::Combine(FPlatformProcess::UserHomeDir(), TEXT(".horde.json"));
982     Объявляет — TSharedPtr<FJsonObject> Object;
984     Объявляет — FString FileContents;
985     Если (FFileHelper::LoadFileToString(FileContents, *FileName))
987       Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
988       Вызывает FJsonSerializer::Deserialize(Reader, Object)
992     Если (!Object.IsValid())
994       Записывает в Object значение MakeShared<FJsonObject>()
996     Вызывает Object->SetStringField(TEXT("Url"), HordeUrl)
999     Объявляет — FString OutputFileContents;
1000     Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputFileContents);
1001     Если (FJsonSerializer::Serialize(Object.ToSharedRef(), *Writer))
1003       Вызывает FFileHelper::SaveStringToFile(OutputFileContents, *FileName)
```

<a id="sym-944563"></a>

## FDesktopPlatformBase::GetHordeAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1008 · function

```
bool FDesktopPlatformBase::GetHordeAccessToken(const FString & HordeUrl,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST · строки 1008–1024

```
1010 Объявляет — FString Token = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_TOKEN"));
1011 Если (!Token.IsEmpty())
1013   Объявляет — FString Url = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL"));
1014   Если (Url / TEXT("") == HordeUrl / TEXT(""))
1016     Записывает в OutToken значение Token
1017     Записывает в OutTokenExpiresAt значение FDateTime()
1018     Возвращает true
1022 Объявляет — FString BaseArguments = FString::Printf(TEXT(" --HordeUrl=\"%s\""), *HordeUrl);
1023 Возвращает GetOidcAccessTokenInternal(FPaths::RootDir(), BaseArguments, InteractionLevel, Warn, OutToken, OutTokenExpiresAt, bOutWasInteractiveLogin)
```

<a id="sym-944564"></a>

## FDesktopPlatformBase::GetHordeAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1026 · function

```
bool FDesktopPlatformBase::GetHordeAccessToken(const FString & HordeUrl,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST · строки 1026–1030

```
1028 Объявляет — const EDesktopLoginInteractionLevel InteractionLevel = bUnattended ? EDesktopLoginInteractionLevel::None : EDesktopLoginInteractionLevel::Interactive;
1029 Возвращает GetHordeAccessToken(HordeUrl, InteractionLevel, Warn, OutToken, OutTokenExpiresAt, bOutWasInteractiveLogin)
```

<a id="sym-944565"></a>

## FDesktopPlatformBase::GetOidcAccessTokenInternal

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1032 · function

```
bool FDesktopPlatformBase::GetOidcAccessTokenInternal(const FString & RootDir,const FString & BaseArguments,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

AST с фрагментами · строки 1032–1125

```
1034 Ветка препроцессора — #if !defined(UE_NO_ENGINE_OIDC) || UE_NO_ENGINE_OIDC == 0
1035   Объявляет — FString ResultFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("oidcToken.json"));
1036   Ветка препроцессора — #else
1037     Объявляет — FString ResultFilePath = TEXT("oidcToken.json");
1040 Операция — ON_SCOPE_EXIT { IFileManager::Get().Delete(*ResultFilePath, false /* RequireExists */, true /* EvenIfReadOnly */, true /* Quiet */); }
1045 Объявляет — FString Arguments = TEXT(" ") + BaseArguments;
1046 Обновляет Arguments операцией += с FString::Printf(TEXT(" --OutFile=\"%s\""), *ResultFilePath)
1048 Объявляет — FString UnattendedArguments = Arguments;
1049 Обновляет UnattendedArguments операцией += с TEXT(" --Unattended=true")
1052 Объявляет — bool bRes = true;
1053 Объявляет — int32 ExitCode;
1054 Объявляет — FString ProcessStdout;
1055 Записывает в bRes значение InvokeOidcTokenToolSync(LOCTEXT("GetOidcAccessToken", "Fetching OIDC Access Token..."), RootDir, UnattendedArguments, Warn, ExitCode, ProcessStdout)
1057 Записывает в bOutWasInteractiveLogin значение false
1059 Если (ExitCode == 10)
1061   Записывает в bRes значение GetOidcAccessTokenInteractive(RootDir, Arguments, InteractionLevel, Warn, ExitCode)
1063   Записывает в bOutWasInteractiveLogin значение true
1065   Если (!bRes)
1067     Если (InteractionLevel != EDesktopLoginInteractionLevel::Interactive)
1069       Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Unable to allocate an access token. Unable to complete interactive login. Make sure you start the editor and login once or log in using UGS or using the UGS cli command 'login'. (Ran '%ls%ls')", *GetOidcTokenExecutableFilename(RootDir), *Arguments)
1071     Иначе
1073       Вызывает UE_LOGF(LogDesktopPlatform, Error, "Unable to allocate an access token. Interactive login failed, make sure you are assigned access and are able to login in the created browser window. (Ran '%ls%ls')", *GetOidcTokenExecutableFilename(RootDir), *Arguments)
1075     Возвращает false
1079 Если (!bRes)
1081   Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Failed to run OidcToken ('%ls%ls'). ExitCode: %i", *GetOidcTokenExecutableFilename(RootDir), *Arguments, ExitCode)
1082   Возвращает false
1085 Если (ExitCode == 11)
1087   Вызывает UE_LOGF(LogDesktopPlatform, Display, "Auth is disabled for connection")
1089   Записывает в OutToken значение FString()
1090   Записывает в OutTokenExpiresAt значение FDateTime::MaxValue()
1092   Возвращает true
1096 Объявляет — FString TokenText;
1097 Если (FFileHelper::LoadFileToString(TokenText, *ResultFilePath))
1100   Объявляет — TSharedPtr< FJsonObject > Object;
1101   Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(TokenText);
1102   Если (FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())
1104     Объявляет — FString Token;
1105     Объявляет — FString ExpiresAt;
1106     Если (Object->TryGetStringField(TEXT("Token"), Token) && Object->TryGetStringField(TEXT("ExpiresAt"), ExpiresAt))
1108       Записывает в OutToken значение Token
1110       Вызывает FDateTime::ParseIso8601(*ExpiresAt, OutTokenExpiresAt)
1113       Вызывает IFileManager::Get().Delete(*ResultFilePath, true, false, true)
1115       Возвращает true
1120 Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Failed to run OidcToken ('%ls%ls'). No result file found at '%ls', closed with exit code: %d", *GetOidcTokenExecutableFilename(RootDir), *Arguments, *ResultFilePath, ExitCode)
1123 Вызывает IFileManager::Get().Delete(*ResultFilePath, true, false, true)
1124 Возвращает false
```

<a id="sym-944566"></a>

## FDesktopPlatformBase::GetOidcAccessTokenInteractive

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1127 · function

```
bool FDesktopPlatformBase::GetOidcAccessTokenInteractive(const FString & RootDir,const FString & Arguments,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,int32 & OutReturnCode)
```

AST · строки 1127–1264

```
1129 Если (InteractionLevel == EDesktopLoginInteractionLevel::None)
1131   Записывает в OutReturnCode значение -1
1132   Возвращает false
1135 Ветка препроцессора — #if WITH_EDITOR
1136   Вызывает check(GConfig && GConfig->IsReadyForUse())
1138   Объявляет — EAppReturnType::Type userAcknowledgedResult = EAppReturnType::Yes;
1139   Объявляет — bool bSkipInitialAcknowledgement = false;
1140   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.EditorSettings"), TEXT("InteractiveOidcWithoutAcknowledgement"), bSkipInitialAcknowledgement, GEditorSettingsIni)
1142   Если (!bSkipInitialAcknowledgement)
1144     Если (InteractionLevel != EDesktopLoginInteractionLevel::Interactive)
1146       Записывает в OutReturnCode значение -1
1147       Возвращает false
1150     Объявляет — FText OidcInteractivePromptTitle = NSLOCTEXT("OidcToken", "OidcToken_InteractiveLaunchPromptTitle", "Unreal Engine - Authentication Required");
1151     Объявляет — FText OidcInteractiveLaunchPromptText = NSLOCTEXT("OidcToken", "OidcToken_InteractiveLaunch", "Your team's preferred DDC (Derived Data Cache) requires you to log in.\n\nClick Yes to open the authentication page in your web browser, or Yes To All to always proceed to browser authentication without a prompt.\n\nClick No to decline authentication and work with a different shared or local DDC instead. However, this may cause delays while the editor prepares the assets you need.");
1152     Записывает в userAcknowledgedResult значение FPlatformMisc::MessageBoxExt(EAppMsgType::YesNoYesAll, *OidcInteractiveLaunchPromptText.ToString(), *OidcInteractivePromptTitle.ToString())
1154     Если (userAcknowledgedResult == EAppReturnType::YesAll)
1156       Вызывает GConfig->SetBool(TEXT("/Script/UnrealEd.EditorSettings"), TEXT("InteractiveOidcWithoutAcknowledgement"), true, GEditorSettingsIni)
1157       Записывает в userAcknowledgedResult значение EAppReturnType::Yes
1161   Если (userAcknowledgedResult != EAppReturnType::Yes)
1163     Записывает в OutReturnCode значение -1
1164     Возвращает false
1170 Объявляет — FScopedSlowTask WaitForOidcTokenSlowTask(0, NSLOCTEXT("OidcToken", "OidcToken_WaitingForToken", "Waiting for OidcToken to finish login"));
1173 Записывает в OutReturnCode значение 1
1174 Объявляет — void* PipeRead = nullptr;
1175 Объявляет — void* PipeWrite = nullptr;
1177 Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
1179 Объявляет — bool bInvoked = false;
1180 Объявляет — FProcHandle ProcHandle = InvokeOidcTokenToolAsync(Arguments, PipeRead, PipeWrite);
1182 Если (ProcHandle.IsValid())
1184   Записывает в bInvoked значение true
1187 Объявляет — uint64 WaitStartTime = FPlatformTime::Cycles64();
1188 Объявляет — enum class EWaitDurationPhase { Initial, Prompt, Waiting } DurationPhase = EWaitDurationPhase::Initial;
1194 Объявляет — bool bIsFinished = false;
1195 Цикл с условием — while (!bIsFinished)
1198   Записывает в bIsFinished значение !FPlatformProcess::IsProcRunning(ProcHandle)
1200   Объявляет — double WaitDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - WaitStartTime);
1201   Если (DurationPhase == EWaitDurationPhase::Initial)
1205     Вызывает WaitForOidcTokenSlowTask.MakeDialog(true, false)
1206     Вызывает UE_LOGF(LogDesktopPlatform, Display, "Waiting for OidcToken to finish login...")
1207     Записывает в DurationPhase значение EWaitDurationPhase::Prompt
1210   Иначе
1210     Если (WaitDuration > 30.0 && DurationPhase == EWaitDurationPhase::Prompt)
1212       Если (InteractionLevel == EDesktopLoginInteractionLevel::TimeLimited)
1214         Записывает в bIsFinished значение !FPlatformProcess::IsProcRunning(ProcHandle)
1215         Выходит из ближайшего цикла или switch — break;
1218       Объявляет — FText OidcLongWaitPromptTitle = NSLOCTEXT("OidcToken", "OidcToken_LongWaitPromptTitle", "Wait for user login?");
1219       Объявляет — FText OidcLongWaitPromptText = NSLOCTEXT("OidcToken", "OidcToken_LongWaitPromptText", "Login is taking a long time, make sure you have entered your credentials in your browser window. It can be in a tab in an already existing window. Keep waiting?");
1220       Если (FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *OidcLongWaitPromptText.ToString(), *OidcLongWaitPromptTitle.ToString()) == EAppReturnType::No)
1222         Записывает в bIsFinished значение !FPlatformProcess::IsProcRunning(ProcHandle)
1223         Выходит из ближайшего цикла или switch — break;
1226       Записывает в DurationPhase значение EWaitDurationPhase::Waiting
1229   Если (WaitForOidcTokenSlowTask.ShouldCancel())
1231     Записывает в bIsFinished значение !FPlatformProcess::IsProcRunning(ProcHandle)
1232     Выходит из ближайшего цикла или switch — break;
1234   Вызывает FPlatformProcess::Sleep(0.1f)
1237 Если (!bIsFinished)
1239   Записывает в OutReturnCode значение -1
1240   Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
1241   Вызывает FPlatformProcess::TerminateProc(ProcHandle)
1242   Если (ProcHandle.IsValid())
1244     Вызывает FPlatformProcess::CloseProc(ProcHandle)
1247   Возвращает false
1250 Если (!FPlatformProcess::GetProcReturnCode(ProcHandle, &OutReturnCode))
1255   Записывает в OutReturnCode значение -1
1257 Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
1258 Если (ProcHandle.IsValid())
1260   Вызывает FPlatformProcess::CloseProc(ProcHandle)
1263 Возвращает bInvoked
```

<a id="sym-944567"></a>

## FDesktopPlatformBase::InvokeOidcTokenToolSync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1266 · function

```
bool FDesktopPlatformBase::InvokeOidcTokenToolSync(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutReturnCode,FString & OutProcOutput)
```

AST · строки 1266–1310

```
1268 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDesktopPlatformBase::InvokeOidcTokenToolSync)
1269 Записывает в OutReturnCode значение 1
1271 Объявляет — void* PipeRead = nullptr;
1272 Объявляет — void* PipeWrite = nullptr;
1274 Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
1276 Объявляет — bool bInvoked = false;
1277 Объявляет — FProcHandle ProcHandle = InvokeOidcTokenToolAsync(Arguments, PipeRead, PipeWrite);
1278 Если (ProcHandle.IsValid())
1281   Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcHandle))
1283     Обновляет OutProcOutput операцией += с FPlatformProcess::ReadPipe(PipeRead)
1284     Вызывает FPlatformProcess::Sleep(0.1f)
1286   Записывает в bInvoked значение true
1287   Если (!FPlatformProcess::GetProcReturnCode(ProcHandle, &OutReturnCode))
1292     Записывает в OutReturnCode значение -1
1295 Иначе
1297   Записывает в bInvoked значение false
1298   Записывает в OutReturnCode значение -1
1299   Записывает в OutProcOutput значение TEXT("")
1303 Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
1304 Если (ProcHandle.IsValid())
1306   Вызывает FPlatformProcess::CloseProc(ProcHandle)
1309 Возвращает bInvoked
```

<a id="sym-944568"></a>

## FDesktopPlatformBase::InvokeOidcTokenToolAsync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1312 · function

```
FProcHandle FDesktopPlatformBase::InvokeOidcTokenToolAsync(const FString & InArguments,void * & OutReadPipe,void * & OutWritePipe)
```

AST · строки 1312–1329

```
1314 Объявляет — FString CmdLineParams = InArguments;
1315 Объявляет — FString ExecutableFileName = GetOidcTokenExecutableFilename(FPaths::RootDir());
1316 Вызывает UE_LOGF(LogDesktopPlatform, Display, "Launching OidcToken... [%ls %ls]", *ExecutableFileName, *CmdLineParams)
1318 Объявляет — const bool bLaunchDetached = false;
1319 Объявляет — const bool bLaunchHidden = true;
1320 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
1322 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*ExecutableFileName, *CmdLineParams, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, NULL, 0, FPlatformProcess::BaseDir(), OutWritePipe);
1323 Если (!ProcHandle.IsValid())
1325   Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Failed to launch OidcToken (exe path is '%ls')", *ExecutableFileName)
1328 Возвращает ProcHandle
```

<a id="sym-944569"></a>

## FTargetFileVisitor::FTargetFileVisitor

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1341 · function

```
FTargetFileVisitor::FTargetFileVisitor(const TSet<FString> & InOriginalTargetNames,TSet<FString> & InRemainingTargetNames,FDateTime InMaxDateTime)
```

AST · строки 1341–1346

```
1342 Инициализирует — : OriginalTargetNames(InOriginalTargetNames) , RemainingTargetNames(InRemainingTargetNames) , MaxDateTime(InMaxDateTime)
1345 Пустое тело функции.
```

<a id="sym-944570"></a>

## FTargetFileVisitor::Visit

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1348 · function

```
bool FTargetFileVisitor::Visit(const TCHAR * InFileNameOrDirectory,const FFileStatData & StatData)
```

AST · строки 1348–1404

```
1350 Если (StatData.bIsDirectory)
1352   Вызывает SubDirectories.Add(InFileNameOrDirectory)
1353   Возвращает true
1356 Объявляет — FStringView FileNameOrDirectory(InFileNameOrDirectory);
1359 Если (FStringView WithoutExtension = UE::String::RemoveFromEnd(FileNameOrDirectory, TEXTVIEW(".Target.cs"), ESearchCase::IgnoreCase); WithoutExtension.Len() != FileNameOrDirectory.Len())
1362   Объявляет — FString TargetName = FPaths::GetCleanFilename(FString(WithoutExtension));
1366   Объявляет — FString Start, End;
1367   Если (TargetName.Split(TEXT("_"), &Start, &End) && OriginalTargetNames.Contains(Start))
1369     Возвращает true
1372   Если (StatData.ModificationTime >= MaxDateTime)
1374     Вызывает UE_LOGF(LogDesktopPlatform, Log, "Found target file %ls newer than cache", InFileNameOrDirectory)
1375     Записывает в bCacheInvalid значение true
1379   Если (RemainingTargetNames.Remove(TargetName) != 1)
1381     Вызывает UE_LOGF(LogDesktopPlatform, Log, "Found target file %ls not present in cache. Ignoring.", InFileNameOrDirectory)
1382     Возвращает true
1385   Возвращает !bCacheInvalid
1387 Иначе
1387   Если (FileNameOrDirectory.EndsWith(TEXTVIEW(".uplugin")))
1389     Записывает в bSearchSubDirectories значение false
1390     Записывает в bSearchPluginForTargets значение true
1391     Возвращает true
1393   Иначе
1393     Если (FileNameOrDirectory.EndsWith(TEXTVIEW(".Build.cs")) || FileNameOrDirectory.EndsWith(TEXTVIEW(".automation.csproj")) || FileNameOrDirectory.EndsWith(TEXTVIEW(".ubtplugin.csproj")) || FileNameOrDirectory.EndsWith(TEXTVIEW(".ubtignore")) )
1399       Записывает в bSearchSubDirectories значение false
1400       Возвращает true
1403 Возвращает true
```

<a id="sym-944571"></a>

## IsTargetInfoValid

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1408 · function

```
bool IsTargetInfoValid(const TArray<FTargetInfo> & Targets,TArray<FString> & DirectoryNames,const FDateTime & LastModifiedTime)
```

AST · строки 1408–1466

```
1410 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("IsTargetInfoValid")
1411 Если (FApp::GetEngineIsPromotedBuild())
1414   Возвращает true
1418 Объявляет — TSet<FString> RemainingTargetNames;
1419 Перебор — for (const FTargetInfo& Target : Targets)
1421   Вызывает RemainingTargetNames.Add(Target.Name)
1424 Объявляет — TSet<FString> OriginalTargetNames = RemainingTargetNames;
1426 Объявляет — IFileManager& FM = IFileManager::Get();
1428 Цикл — for(int Idx = 0; Idx < DirectoryNames.Num(); Idx++)
1431   Объявляет — FTargetFileVisitor Visitor(OriginalTargetNames, RemainingTargetNames, LastModifiedTime);
1432   Вызывает FM.IterateDirectoryStat(*DirectoryNames[Idx], Visitor)
1433   Если (Visitor.bCacheInvalid)
1435     Возвращает false
1437   Если (RemainingTargetNames.Num() == 0)
1439     Выходит из ближайшего цикла или switch — break;
1441   Если (Visitor.bSearchPluginForTargets)
1443     Объявляет — FString SourceDir = DirectoryNames[Idx] / TEXT("Source");
1444     Если (FM.DirectoryExists(*SourceDir))
1446       Вызывает DirectoryNames.Emplace(MoveTemp(SourceDir))
1448     Объявляет — FString TestsDir = DirectoryNames[Idx] / TEXT("Tests");
1449     Если (FM.DirectoryExists(*TestsDir))
1451       Вызывает DirectoryNames.Emplace(MoveTemp(TestsDir))
1454   Если (Visitor.bSearchSubDirectories)
1456     Вызывает DirectoryNames.Append(MoveTemp(Visitor.SubDirectories))
1460 Перебор — for (const FString& Target : RemainingTargetNames)
1462   Вызывает UE_LOGF(LogDesktopPlatform, Log, "Failed to find target file for %ls, cache out of date.", *Target)
1465 Возвращает RemainingTargetNames.Num() == 0
```

<a id="sym-944572"></a>

## FDesktopPlatformBase::GetTargetsForProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1468 · function

```
const TArray<FTargetInfo> & FDesktopPlatformBase::GetTargetsForProject(const FString & ProjectFile) const
```

Границы Ctags · строки 1468–1559

```
1470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FDesktopPlatformBase::GetTargetsForProject")
1472 Объявляет — FString NormalizedProjectFile = ProjectFile;
1473 Вызывает FPaths::NormalizeFilename(NormalizedProjectFile)
1476 Объявляет — const TArray<FTargetInfo>* Targets = ProjectFileToTargets.Find(NormalizedProjectFile);
1477 Если (Targets != nullptr)
1479   Возвращает *Targets
1483 Объявляет — FString ProjectDir;
1484 Если (ProjectFile.Len() == 0)
1486   Записывает в ProjectDir значение FPaths::EngineDir()
1488 Иначе
1490   Записывает в ProjectDir значение FPaths::GetPath(ProjectFile)
1493 Объявляет — FString ProjectSourceDir = ProjectDir / TEXT("Source");
1496 Объявляет — FString InfoFileName = ProjectDir / TEXT("Intermediate/TargetInfo.json");
1499 Объявляет — FFileStatData StatData = IFileManager::Get().GetStatData(*InfoFileName);
1500 Если (StatData.bIsValid)
1503   Объявляет — TArray<FTargetInfo> NewTargets;
1504   Если (ReadTargetInfo(InfoFileName, NewTargets))
1506     Объявляет — TArray<FString> DirectoryNames = { ProjectSourceDir, ProjectDir / TEXT("Plugins"), ProjectDir / TEXT("Platforms"), ProjectDir / TEXT("Restricted"), };
1512     Если (IsTargetInfoValid(NewTargets, DirectoryNames, StatData.ModificationTime))
1514       Возвращает ProjectFileToTargets.Emplace(MoveTemp(NormalizedProjectFile), MoveTemp(NewTargets))
1520 Если (!IFileManager::Get().DirectoryExists(*ProjectSourceDir))
1522   Возвращает ProjectFileToTargets.Add(NormalizedProjectFile, TArray<FTargetInfo>())
1526 Объявляет — FString Arguments = TEXT("-Mode=QueryTargets");
1527 Если (ProjectFile.Len() > 0)
1529   Обновляет Arguments операцией += с FString::Printf(TEXT(" -Project=\"%s\""), *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ProjectFile))
1531 Обновляет Arguments операцией += с FString::Printf(TEXT(" -Output=\"%s\""), *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*InfoFileName))
1532 Обновляет Arguments операцией += с TEXT(" -IncludeAllTargets")
1535 Обновляет Arguments операцией += с TEXT(" -DontIncludeParentAssembly")
1536 Обновляет Arguments операцией += с TEXT(" -DontIncludeProgramTargets")
1539 Объявляет — FString Output;
1540 Объявляет — int32 ReturnCode = 0;
1541 Если (!FPaths::FileExists(GetUnrealBuildToolExecutableFilename(FPaths::RootDir())) || !const_cast<FDesktopPlatformBase*>(this)->InvokeUnrealBuildToolSync(Arguments, *GLog, true, ReturnCode, Output) || ReturnCode != 0)
1544   Если (!GIsBuildMachine)
1546     Вызывает const_cast<FDesktopPlatformBase*>(this)->InvokeUnrealBuildToolSync(Arguments, *GLog, false, ReturnCode, Output)
1551 Объявляет — TArray<FTargetInfo> NewTargets;
1552 Если (!ReadTargetInfo(InfoFileName, NewTargets))
1554   Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Unable to read target info for %ls", (ProjectFile.Len() == 0)? TEXT("engine") : *ProjectFile)
1558 Возвращает ProjectFileToTargets.Emplace(MoveTemp(NormalizedProjectFile), MoveTemp(NewTargets))
```

<a id="sym-944573"></a>

## FDesktopPlatformBase::GetTargetsForCurrentProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1561 · function

```
const TArray<FTargetInfo> & FDesktopPlatformBase::GetTargetsForCurrentProject() const
```

Границы Ctags · строки 1561–1564

```
1563 Возвращает GetTargetsForProject(FPaths::GetProjectFilePath())
```

<a id="sym-944574"></a>

## FDesktopPlatformBase::GetDefaultProjectCreationPath

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1566 · function

```
FString FDesktopPlatformBase::GetDefaultProjectCreationPath()
```

AST · строки 1566–1571

```
1569 Объявляет — const FString DefaultProjectSubFolder = TEXT("Unreal Projects");
1570 Возвращает FString(FPlatformProcess::UserDir()) + DefaultProjectSubFolder
```

<a id="sym-944575"></a>

## FDesktopPlatformBase::ReadLauncherInstallationList

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1573 · function

```
void FDesktopPlatformBase::ReadLauncherInstallationList()
```

AST · строки 1573–1616

```
1575 Объявляет — FString InstalledListFile = FString(FPlatformProcess::ApplicationSettingsDir()) / TEXT("UnrealEngineLauncher/LauncherInstalled.dat");
1578 Объявляет — FDateTime NewListTimestamp = IFileManager::Get().GetTimeStamp(*InstalledListFile);
1579 Если (NewListTimestamp == FDateTime::MinValue())
1581   Если (LauncherInstallationList.Num() == 0)
1583     Вызывает CheckForLauncherEngineInstallation(TEXT("40003"), TEXT("UE_4.0"), LauncherInstallationList)
1584     Вызывает CheckForLauncherEngineInstallation(TEXT("1040003"), TEXT("UE_4.1"), LauncherInstallationList)
1587 Иначе
1587   Если (NewListTimestamp != LauncherInstallationTimestamp)
1590     Объявляет — FString InstalledText;
1591     Если (FFileHelper::LoadFileToString(InstalledText, *InstalledListFile))
1594       Объявляет — TSharedPtr< FJsonObject > RootObject;
1595       Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(InstalledText);
1596       Если (FJsonSerializer::Deserialize(Reader, RootObject) && RootObject.IsValid())
1599         Объявляет — TArray< TSharedPtr<FJsonValue> > InstallationList = RootObject->GetArrayField(TEXT("InstallationList"));
1600         Цикл — for(int32 Idx = 0; Idx < InstallationList.Num(); Idx++)
1602           Объявляет — TSharedPtr<FJsonObject> InstallationItem = InstallationList[Idx]->AsObject();
1604           Объявляет — FString AppName = InstallationItem->GetStringField(TEXT("AppName"));
1605           Объявляет — FString InstallLocation = InstallationItem->GetStringField(TEXT("InstallLocation"));
1606           Если (AppName.Len() > 0 && InstallLocation.Len() > 0)
1608             Вызывает FPaths::NormalizeDirectoryName(InstallLocation)
1609             Вызывает LauncherInstallationList.Add(AppName, InstallLocation)
1613       Записывает в LauncherInstallationTimestamp значение NewListTimestamp
```

<a id="sym-944576"></a>

## FDesktopPlatformBase::CheckForLauncherEngineInstallation

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1618 · function

```
void FDesktopPlatformBase::CheckForLauncherEngineInstallation(const FString & AppId,const FString & Identifier,TMap<FString,FString> & OutInstallations)
```

AST · строки 1618–1640

```
1620 Объявляет — FString ManifestText;
1621 Объявляет — FString ManifestFileName = FString(FPlatformProcess::ApplicationSettingsDir()) / FString::Printf(TEXT("UnrealEngineLauncher/Data/Manifests/%s.manifest"), *AppId);
1623 Если (FFileHelper::LoadFileToString(ManifestText, *ManifestFileName))
1625   Объявляет — TSharedPtr< FJsonObject > RootObject;
1626   Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(ManifestText);
1627   Если (FJsonSerializer::Deserialize(Reader, RootObject) && RootObject.IsValid())
1629     Объявляет — TSharedPtr<FJsonObject> CustomFieldsObject = RootObject->GetObjectField(TEXT("CustomFields"));
1630     Если (CustomFieldsObject.IsValid())
1632       Объявляет — FString InstallLocation = CustomFieldsObject->GetStringField(TEXT("InstallLocation"));
1633       Если (InstallLocation.Len() > 0)
1635         Вызывает OutInstallations.Add(Identifier, InstallLocation)
```

<a id="sym-944577"></a>

## FDesktopPlatformBase::ParseReleaseVersion

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1642 · function

```
int32 FDesktopPlatformBase::ParseReleaseVersion(const FString & Version)
```

AST · строки 1642–1659

```
1644 Объявляет — TCHAR *End;
1646 Объявляет — uint64 Major = FCString::Strtoui64(*Version, &End, 10);
1647 Если (Major >= MAX_int16 || *(End++) != '.')
1649   Возвращает INDEX_NONE
1652 Объявляет — uint64 Minor = FCString::Strtoui64(End, &End, 10);
1653 Если (Minor >= MAX_int16 || *End != 0)
1655   Возвращает INDEX_NONE
1658 Возвращает IntCastChecked<int32>((Major << 16) + Minor)
```

<a id="sym-944578"></a>

## FDesktopPlatformBase::LoadProjectFile

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1661 · function

```
TSharedPtr<FJsonObject> FDesktopPlatformBase::LoadProjectFile(const FString & FileName)
```

AST · строки 1661–1678

```
1663 Объявляет — FString FileContents;
1665 Если (!FFileHelper::LoadFileToString(FileContents, *FileName))
1667   Возвращает TSharedPtr<FJsonObject>(NULL)
1670 Объявляет — TSharedPtr< FJsonObject > JsonObject;
1671 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(FileContents);
1672 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
1674   Возвращает TSharedPtr<FJsonObject>(NULL)
1677 Возвращает JsonObject
```

<a id="sym-944579"></a>

## FDesktopPlatformBase::SaveProjectFile

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1680 · function

```
bool FDesktopPlatformBase::SaveProjectFile(const FString & FileName,TSharedPtr<FJsonObject> Object)
```

AST · строки 1680–1696

```
1682 Объявляет — FString FileContents;
1684 Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&FileContents);
1685 Если (!FJsonSerializer::Serialize(Object.ToSharedRef(), Writer))
1687   Возвращает false
1690 Если (!FFileHelper::SaveStringToFile(FileContents, *FileName))
1692   Возвращает false
1695 Возвращает true
```

<a id="sym-944580"></a>

## FDesktopPlatformBase::GetCachedProjectDictionary

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1698 · function

```
const FUProjectDictionary & FDesktopPlatformBase::GetCachedProjectDictionary(const FString & RootDir)
```

Границы Ctags · строки 1698–1709

```
1700 Объявляет — FString NormalizedRootDir = RootDir;
1701 Вызывает FPaths::NormalizeDirectoryName(NormalizedRootDir)
1703 Объявляет — FUProjectDictionary *Dictionary = CachedProjectDictionaries.Find(NormalizedRootDir);
1704 Если (Dictionary == NULL)
1706   Записывает в Dictionary значение &CachedProjectDictionaries.Add(RootDir, FUProjectDictionary(RootDir))
1708 Возвращает *Dictionary
```

<a id="sym-944581"></a>

## FDesktopPlatformBase::GetProjectBuildProducts

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1711 · function

```
void FDesktopPlatformBase::GetProjectBuildProducts(const FString & ProjectDir,TArray<FString> & OutFileNames,TArray<FString> & OutDirectoryNames)
```

AST · строки 1711–1739

```
1713 Объявляет — FString NormalizedProjectDir = ProjectDir;
1714 Вызывает FPaths::NormalizeDirectoryName(NormalizedProjectDir)
1717 Объявляет — TArray<FString> BuildRootDirectories;
1718 Вызывает BuildRootDirectories.Add(NormalizedProjectDir)
1721 Объявляет — TArray<FString> PluginFileNames;
1722 Вызывает IFileManager::Get().FindFilesRecursive(PluginFileNames, *(NormalizedProjectDir / TEXT("Plugins")), TEXT("*.uplugin"), true, false)
1723 Цикл — for(int32 Idx = 0; Idx < PluginFileNames.Num(); Idx++)
1725   Вызывает BuildRootDirectories.Add(FPaths::GetPath(PluginFileNames[Idx]))
1729 Цикл — for(int32 Idx = 0; Idx < BuildRootDirectories.Num(); Idx++)
1731   Вызывает OutDirectoryNames.Add(BuildRootDirectories[Idx] / TEXT("Intermediate"))
1735 Цикл — for(int32 Idx = 0; Idx < OutDirectoryNames.Num(); Idx++)
1737   Вызывает IFileManager::Get().FindFilesRecursive(OutFileNames, *OutDirectoryNames[Idx], TEXT("*"), true, false, false)
```

<a id="sym-944582"></a>

## FDesktopPlatformBase::GetEngineSavedConfigDirectory

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1741 · function

```
FString FDesktopPlatformBase::GetEngineSavedConfigDirectory(const FString & Identifier)
```

AST · строки 1741–1751

```
1744 Объявляет — const FString UserDir = GetUserDir(Identifier);
1745 Если (!UserDir.IsEmpty())
1747   Возвращает UserDir / TEXT("Saved/Config") / ANSI_TO_TCHAR(FPlatformProperties::PlatformName())
1750 Возвращает FString()
```

<a id="sym-944583"></a>

## FDesktopPlatformBase::EnumerateProjectsKnownByEngine

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1753 · function

```
bool FDesktopPlatformBase::EnumerateProjectsKnownByEngine(const FString & Identifier,bool bIncludeNativeProjects,TArray<FString> & OutProjectFileNames)
```

AST · строки 1753–1880

```
1756 Объявляет — FString RootDir;
1757 Если (!GetEngineRootDirFromIdentifier(Identifier, RootDir))
1759   Возвращает false
1762 Объявляет — FString GameAgnosticConfigDir = GetEngineSavedConfigDirectory(Identifier);
1763 Если (GameAgnosticConfigDir.Len() == 0)
1765   Возвращает false
1769 Объявляет — TArray<FString> SearchDirectories;
1770 Вызывает SearchDirectories.AddUnique(GetDefaultProjectCreationPath())
1772 Вызывает UE_LOGF(LogDesktopPlatform, Log, "Enumerating Projects From Engine Ver: %ls", *Identifier)
1774 Вызывает UE_LOGF(LogDesktopPlatform, Log, "Looking for directories to scan from : %ls", *GameAgnosticConfigDir)
1776 Объявляет — FConfigFile GameAgnosticConfig;
1777 Если (!FConfigCacheIni::LoadExternalIniFile(GameAgnosticConfig, TEXT("EditorSettings"), NULL, *GameAgnosticConfigDir, false))
1779   Объявляет — FString PreviousConfigDir = MoveTemp(GameAgnosticConfigDir);
1782   Записывает в GameAgnosticConfigDir значение GetLegacyEngineSavedConfigDirectory(Identifier)
1784   Вызывает UE_LOGF(LogDesktopPlatform, Log, "%ls not found, looking for directories in %ls", *PreviousConfigDir , *GameAgnosticConfigDir)
1786   Вызывает FConfigCacheIni::LoadExternalIniFile(GameAgnosticConfig, TEXT("EditorSettings"), NULL, *GameAgnosticConfigDir, false)
1790 Объявляет — const FConfigSection* Section = GameAgnosticConfig.FindSection(TEXT("/Script/UnrealEd.EditorSettings"));
1792 Если (Section == NULL)
1794   Вызывает FConfigCacheIni::LoadExternalIniFile(GameAgnosticConfig, TEXT("EditorGameAgnostic"), NULL, *GameAgnosticConfigDir, false)
1795   Записывает в Section значение GameAgnosticConfig.FindSection(TEXT("/Script/UnrealEd.EditorGameAgnosticSettings"))
1798 Если (GameAgnosticConfig.IsEmpty())
1800   Вызывает UE_LOGF(LogDesktopPlatform, Log, "Config not found")
1803 Если (Section != NULL)
1805   Вызывает UE_LOGF(LogDesktopPlatform, Log, "Searching for previously created project directories...")
1808   Объявляет — TArray<FString> AdditionalDirectories;
1809   Вызывает Section->MultiFind(TEXT("CreatedProjectPaths"), AdditionalDirectories)
1810   Цикл — for(int Idx = 0; Idx < AdditionalDirectories.Num(); Idx++)
1812     Вызывает FPaths::NormalizeDirectoryName(AdditionalDirectories[Idx])
1814     Вызывает UE_LOGF(LogDesktopPlatform, Log, "Found directory: \"%ls\"", *AdditionalDirectories[Idx])
1815     Вызывает SearchDirectories.AddUnique(AdditionalDirectories[Idx])
1819   Объявляет — TArray<FString> RecentlyOpenedFiles;
1820   Вызывает Section->MultiFind(TEXT("RecentlyOpenedProjectFiles"), RecentlyOpenedFiles)
1821   Цикл — for(int Idx = 0; Idx < RecentlyOpenedFiles.Num(); Idx++)
1823     Вызывает FPaths::NormalizeFilename(RecentlyOpenedFiles[Idx])
1825     Вызывает UE_LOGF(LogDesktopPlatform, Log, "Found project \"%ls\" in recently opened files", *RecentlyOpenedFiles[Idx])
1827     Вызывает OutProjectFileNames.AddUnique(RecentlyOpenedFiles[Idx])
1832 Цикл — for(int Idx = 0; Idx < SearchDirectories.Num(); Idx++)
1834   Объявляет — TArray<FString> ProjectFolders;
1835   Вызывает IFileManager::Get().FindFiles(ProjectFolders, *(SearchDirectories[Idx] / TEXT("*")), false, true)
1837   Цикл — for(int32 FolderIdx = 0; FolderIdx < ProjectFolders.Num(); FolderIdx++)
1839     Объявляет — TArray<FString> ProjectFiles;
1840     Вызывает IFileManager::Get().FindFiles(ProjectFiles, *(SearchDirectories[Idx] / ProjectFolders[FolderIdx] / TEXT("*.uproject")), true, false)
1842     Цикл — for(int32 FileIdx = 0; FileIdx < ProjectFiles.Num(); FileIdx++)
1844       Объявляет — FString ProjName = SearchDirectories[Idx] / ProjectFolders[FolderIdx] / ProjectFiles[FileIdx];
1846       Вызывает UE_LOGF(LogDesktopPlatform, Log, "Found project \"%ls\" in previously created project directory", *ProjName)
1848       Вызывает OutProjectFileNames.AddUnique(MoveTemp(ProjName))
1853 Вызывает UE_LOGF(LogDesktopPlatform, Log, "Searching for projects in .uprojectdirs")
1856 Объявляет — const FUProjectDictionary &Dictionary = GetCachedProjectDictionary(RootDir);
1857 Если (bIncludeNativeProjects)
1859   Объявляет — TArray<FString> NativeProjectPaths = Dictionary.GetProjectPaths();
1860   Цикл — for(int Idx = 0; Idx < NativeProjectPaths.Num(); Idx++)
1862     Если (!NativeProjectPaths[Idx].Contains(TEXT("/Templates/")))
1864       Вызывает UE_LOGF(LogDesktopPlatform, Log, "Found project \"%ls\" in .uprojectdirs", *NativeProjectPaths[Idx])
1866       Вызывает OutProjectFileNames.AddUnique(NativeProjectPaths[Idx])
1870 Иначе
1872   Объявляет — TArray<FString> NativeProjectPaths = Dictionary.GetProjectPaths();
1873   Цикл — for(int Idx = 0; Idx < NativeProjectPaths.Num(); Idx++)
1875     Вызывает OutProjectFileNames.Remove(NativeProjectPaths[Idx])
1879 Возвращает true
```

<a id="sym-944584"></a>

## FDesktopPlatformBase::BuildUnrealBuildTool

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1882 · function

```
bool FDesktopPlatformBase::BuildUnrealBuildTool(const FString & RootDir,FOutputDevice & Ar)
```

AST · строки 1882–1952

```
1884 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_LINUX
1885   Вызывает Ar.Logf(TEXT("Building UnrealBuildTool in %s..."), *RootDir)
1888   Объявляет — FString CsProjLocation = GetUnrealBuildToolProjectFileName(RootDir);
1889   Если (!FPaths::FileExists(CsProjLocation))
1891     Вызывает Ar.Logf(TEXT("Project file not found at %s"), *CsProjLocation)
1892     Возвращает false
1895   Объявляет — FString CompilerExecutableFilename;
1896   Объявляет — FString CmdLineParams;
1898   Если (PLATFORM_WINDOWS)
1900     Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Build/BatchFiles/BuildUBT.bat"));
1901     Записывает в CompilerExecutableFilename значение TEXT("cmd.exe")
1902     Записывает в CmdLineParams значение FString::Printf(TEXT("/c \"%s\""), *ScriptPath)
1904   Иначе
1904     Если (PLATFORM_MAC)
1906       Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Build/BatchFiles/BuildUBT.sh"));
1907       Записывает в CompilerExecutableFilename значение TEXT("/bin/sh")
1908       Записывает в CmdLineParams значение FString::Printf(TEXT("\"%s\""), *ScriptPath)
1910     Иначе
1910       Если (PLATFORM_LINUX)
1912         Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Build/BatchFiles/BuildUBT.sh"));
1913         Записывает в CompilerExecutableFilename значение TEXT("/bin/bash")
1914         Записывает в CmdLineParams значение FString::Printf(TEXT("\"%s\""), *ScriptPath)
1918   Вызывает Ar.Logf(TEXT("Running: %s %s"), *CompilerExecutableFilename, *CmdLineParams)
1919   Объявляет — const bool bLaunchDetached = false;
1920   Объявляет — const bool bLaunchHidden = true;
1921   Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
1923   Объявляет — void* PipeRead = nullptr;
1924   Объявляет — void* PipeWrite = nullptr;
1926   Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
1928   Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*CompilerExecutableFilename, *CmdLineParams, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, NULL, 0, NULL, PipeWrite);
1929   Если (!ProcHandle.IsValid())
1931     Вызывает Ar.Log(TEXT("Failed to start process."))
1932     Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
1933     Возвращает false
1935   Вызывает FPlatformProcess::WaitForProc(ProcHandle)
1936   Вызывает FPlatformProcess::CloseProc(ProcHandle)
1937   Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
1940   Объявляет — FString UnrealBuildToolExePath = GetUnrealBuildToolExecutableFilename(RootDir);
1941   Если (!FPaths::FileExists(UnrealBuildToolExePath))
1943     Вызывает Ar.Logf(TEXT("Missing %s after build"), *UnrealBuildToolExePath)
1944     Возвращает false
1947   Возвращает true
1948   Ветка препроцессора — #else // #if PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_LINUX
1949     Вызывает Ar.Log(TEXT("Unsupported platform, unable to build UnrealBuildTool."))
1950     Возвращает false
```

<a id="sym-944585"></a>

## FDesktopPlatformBase::ReadTargetInfo

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 1954 · function

```
bool FDesktopPlatformBase::ReadTargetInfo(const FString & FileName,TArray<FTargetInfo> & Targets)
```

AST · строки 1954–2019

```
1957 Объявляет — FString Contents;
1958 Если (!FFileHelper::LoadFileToString(Contents, *FileName))
1960   Возвращает false
1964 Объявляет — TSharedPtr<FJsonObject> ObjectPtr;
1965 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Contents);
1966 Если (!FJsonSerializer::Deserialize(Reader, ObjectPtr) || !ObjectPtr.IsValid())
1968   Возвращает false
1972 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TargetArray;
1973 Если (!ObjectPtr->TryGetArrayField(TEXT("Targets"), TargetArray))
1975   Возвращает false
1979 Вызывает Targets.SetNum(TargetArray->Num())
1982 Объявляет — FString BaseDir = FPaths::GetPath(FileName);
1983 Цикл — for (int Idx = 0; Idx < TargetArray->Num(); Idx++)
1985   Объявляет — const FJsonValue& TargetValue = *(*TargetArray)[Idx].Get();
1986   Если (TargetValue.Type != EJson::Object)
1988     Возвращает false
1991   Объявляет — const FJsonObject& TargetObject = *TargetValue.AsObject();
1992   Если (!TargetObject.TryGetStringField(TEXT("Name"), Targets[Idx].Name) || !TargetObject.TryGetStringField(TEXT("Path"), Targets[Idx].Path))
1994     Возвращает false
1997   Объявляет — FString Type;
1998   Если (!TargetObject.TryGetStringField(TEXT("Type"), Type))
2000     Возвращает false
2002   Если (!LexTryParseString(Targets[Idx].Type, *Type) || Targets[Idx].Type == EBuildTargetType::Unknown)
2004     Возвращает false
2007   Если (bool bDefaultTarget; TargetObject.TryGetBoolField(TEXT("DefaultTarget"), bDefaultTarget))
2009     Записывает в Targets[Idx].DefaultTarget значение bDefaultTarget
2012   Объявляет — FString Path = FPaths::ConvertRelativePathToFull(FPaths::Combine(BaseDir, Targets[Idx].Path));
2013   Вызывает FPaths::MakePlatformFilename(Path)
2015   Записывает в Targets[Idx].Path значение Path
2018 Возвращает true
```

<a id="sym-944586"></a>

## FDesktopPlatformBase::GetUserDir

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 2021 · function

```
FString FDesktopPlatformBase::GetUserDir(const FString & Identifier)
```

AST · строки 2021–2042

```
2024 Объявляет — FString RootDir;
2025 Если (!GetEngineRootDirFromIdentifier(Identifier, RootDir))
2027   Возвращает FString()
2031 Объявляет — FString UserDir;
2032 Если (IsStockEngineRelease(Identifier))
2034   Записывает в UserDir значение FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), *Identifier)
2036 Иначе
2038   Записывает в UserDir значение FPaths::Combine(*RootDir, TEXT("Engine"))
2041 Возвращает UserDir
```

<a id="sym-944587"></a>

## FDesktopPlatformBase::GetLegacyEngineSavedConfigDirectory

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 2044 · function

```
FString FDesktopPlatformBase::GetLegacyEngineSavedConfigDirectory(const FString & Identifier)
```

AST · строки 2044–2053

```
2046 Объявляет — const FString UserDir = GetUserDir(Identifier);
2047 Если (!UserDir.IsEmpty())
2049   Возвращает UserDir / TEXT("Saved/Config") / ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName())
2052 Возвращает FString()
```

<a id="sym-944588"></a>

## FDesktopPlatformBase::GetUnrealBuildToolProjectFileName

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 2055 · function

```
FString FDesktopPlatformBase::GetUnrealBuildToolProjectFileName(const FString & RootDir) const
```

AST · строки 2055–2058

```
2057 Возвращает FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Source/Programs/UnrealBuildTool/UnrealBuildTool.csproj"))
```

<a id="sym-944589"></a>

## FDesktopPlatformBase::GetUnrealBuildToolExecutableFilename

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.cpp, строка 2060 · function

```
FString FDesktopPlatformBase::GetUnrealBuildToolExecutableFilename(const FString & RootDir) const
```

AST · строки 2060–2075

```
2062 Объявляет — FConfigFile Config;
2063 Если (FConfigCacheIni::LoadExternalIniFile(Config, TEXT("Engine"), *FPaths::Combine(RootDir, TEXT("Engine/Config/")), *FPaths::Combine(RootDir, TEXT("Engine/Config/")), true, NULL, false, /*bWriteDestIni*/ false))
2065   Объявляет — FString Entry;
2066   Если ( Config.GetString( TEXT("PlatformPaths"), TEXT("UnrealBuildTool"), Entry ))
2068     Объявляет — FString NewPath = FPaths::ConvertRelativePathToFull(RootDir / Entry);
2069     Возвращает NewPath
2074 Возвращает FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Binaries/DotNET/UnrealBuildTool/UnrealBuildTool.exe"))
```

<a id="sym-944590"></a>

## FDesktopPlatformBase::FDesktopPlatformBase

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 19 · prototype

```
FDesktopPlatformBase::FDesktopPlatformBase()
```

[Разбор связанной реализации](symbols-0945.md#sym-944526)

<a id="sym-944591"></a>

## FDesktopPlatformBase::GetEngineDescription

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 22 · prototype

```
FString FDesktopPlatformBase::GetEngineDescription(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944527)

Комментарий исходника

```
IDesktopPlatform Implementation
```

<a id="sym-944592"></a>

## FDesktopPlatformBase::GetCurrentEngineIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 23 · prototype

```
FString FDesktopPlatformBase::GetCurrentEngineIdentifier()
```

[Разбор связанной реализации](symbols-0945.md#sym-944528)

<a id="sym-944593"></a>

## FDesktopPlatformBase::EnumerateLauncherEngineInstallations

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 25 · prototype

```
void FDesktopPlatformBase::EnumerateLauncherEngineInstallations(TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944529)

<a id="sym-944594"></a>

## FDesktopPlatformBase::EnumerateLauncherSampleInstallations

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 26 · prototype

```
void FDesktopPlatformBase::EnumerateLauncherSampleInstallations(TArray<FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944530)

<a id="sym-944595"></a>

## FDesktopPlatformBase::EnumerateLauncherSampleProjects

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 27 · prototype

```
void FDesktopPlatformBase::EnumerateLauncherSampleProjects(TArray<FString> & OutFileNames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944531)

<a id="sym-944596"></a>

## FDesktopPlatformBase::GetEngineRootDirFromIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 28 · prototype

```
bool FDesktopPlatformBase::GetEngineRootDirFromIdentifier(const FString & Identifier,FString & OutRootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944532)

<a id="sym-944597"></a>

## FDesktopPlatformBase::GetEngineIdentifierFromRootDir

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 29 · prototype

```
bool FDesktopPlatformBase::GetEngineIdentifierFromRootDir(const FString & RootDir,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944533)

<a id="sym-944598"></a>

## FDesktopPlatformBase::GetDefaultEngineIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 31 · prototype

```
bool FDesktopPlatformBase::GetDefaultEngineIdentifier(FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944534)

<a id="sym-944599"></a>

## FDesktopPlatformBase::GetDefaultEngineRootDir

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 32 · prototype

```
bool FDesktopPlatformBase::GetDefaultEngineRootDir(FString & OutRootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944535)

<a id="sym-944600"></a>

## FDesktopPlatformBase::GetEngineSavedConfigDirectory

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 33 · prototype

```
FString FDesktopPlatformBase::GetEngineSavedConfigDirectory(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944582)

<a id="sym-944601"></a>

## FDesktopPlatformBase::IsPreferredEngineIdentifier

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 35 · prototype

```
bool FDesktopPlatformBase::IsPreferredEngineIdentifier(const FString & Identifier,const FString & OtherIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944536)

<a id="sym-944602"></a>

## FDesktopPlatformBase::TryGetEngineVersion

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 37 · prototype

```
bool FDesktopPlatformBase::TryGetEngineVersion(const FString & RootDir,FEngineVersion & OutVersion)
```

[Разбор связанной реализации](symbols-0945.md#sym-944537)

<a id="sym-944603"></a>

## FDesktopPlatformBase::IsStockEngineRelease

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 38 · prototype

```
bool FDesktopPlatformBase::IsStockEngineRelease(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944538)

<a id="sym-944604"></a>

## FDesktopPlatformBase::TryParseStockEngineVersion

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 39 · prototype

```
bool FDesktopPlatformBase::TryParseStockEngineVersion(const FString & Identifier,FEngineVersion & OutVersion)
```

[Разбор связанной реализации](symbols-0945.md#sym-944539)

<a id="sym-944605"></a>

## FDesktopPlatformBase::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 40 · prototype

```
bool FDesktopPlatformBase::IsSourceDistribution(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944540)

<a id="sym-944606"></a>

## FDesktopPlatformBase::IsPerforceBuild

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 41 · prototype

```
bool FDesktopPlatformBase::IsPerforceBuild(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944541)

<a id="sym-944607"></a>

## FDesktopPlatformBase::IsValidRootDirectory

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 42 · prototype

```
bool FDesktopPlatformBase::IsValidRootDirectory(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944542)

<a id="sym-944608"></a>

## FDesktopPlatformBase::SetEngineIdentifierForProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 44 · prototype

```
bool FDesktopPlatformBase::SetEngineIdentifierForProject(const FString & ProjectFileName,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944543)

<a id="sym-944609"></a>

## FDesktopPlatformBase::GetEngineIdentifierForProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 45 · prototype

```
bool FDesktopPlatformBase::GetEngineIdentifierForProject(const FString & ProjectFileName,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944544)

<a id="sym-944610"></a>

## FDesktopPlatformBase::OpenProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 47 · prototype

```
bool FDesktopPlatformBase::OpenProject(const FString & ProjectFileName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944545)

<a id="sym-944611"></a>

## FDesktopPlatformBase::CleanGameProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 49 · prototype

```
bool FDesktopPlatformBase::CleanGameProject(const FString & ProjectDir,FString & OutFailPath,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0945.md#sym-944546)

<a id="sym-944612"></a>

## FDesktopPlatformBase::CompileGameProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 50 · prototype

```
bool FDesktopPlatformBase::CompileGameProject(const FString & RootDir,const FString & ProjectFileName,FFeedbackContext * Warn,ECompilationResult::Type * OutResult)
```

[Разбор связанной реализации](symbols-0945.md#sym-944547)

<a id="sym-944613"></a>

## FDesktopPlatformBase::GenerateProjectFiles

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 51 · prototype

```
bool FDesktopPlatformBase::GenerateProjectFiles(const FString & RootDir,const FString & ProjectFileName,FFeedbackContext * Warn,FString LogFilePath=FString ())
```

[Разбор связанной реализации](symbols-0945.md#sym-944548)

<a id="sym-944614"></a>

## FDesktopPlatformBase::IsUnrealBuildToolAvailable

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 52 · prototype

```
bool FDesktopPlatformBase::IsUnrealBuildToolAvailable()
```

[Разбор связанной реализации](symbols-0945.md#sym-944549)

<a id="sym-944615"></a>

## FDesktopPlatformBase::InvokeUnrealBuildToolSync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 53 · prototype

```
bool FDesktopPlatformBase::InvokeUnrealBuildToolSync(const FString & InCmdLineParams,FOutputDevice & Ar,bool bSkipBuildUBT,int32 & OutReturnCode,FString & OutProcOutput)
```

[Разбор связанной реализации](symbols-0945.md#sym-944550)

<a id="sym-944616"></a>

## FDesktopPlatformBase::InvokeUnrealBuildToolAsync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 54 · prototype

```
FProcHandle FDesktopPlatformBase::InvokeUnrealBuildToolAsync(const FString & InCmdLineParams,FOutputDevice & Ar,void * & OutReadPipe,void * & OutWritePipe,bool bSkipBuildUBT=false)
```

[Разбор связанной реализации](symbols-0945.md#sym-944551)

<a id="sym-944617"></a>

## FDesktopPlatformBase::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 55 · prototype

```
bool FDesktopPlatformBase::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0945.md#sym-944552)

<a id="sym-944618"></a>

## FDesktopPlatformBase::IsUnrealBuildToolRunning

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 56 · prototype

```
bool FDesktopPlatformBase::IsUnrealBuildToolRunning()
```

[Разбор связанной реализации](symbols-0945.md#sym-944553)

<a id="sym-944619"></a>

## FDesktopPlatformBase::GetOidcAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 58 · prototype

```
bool FDesktopPlatformBase::GetOidcAccessToken(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944555)

<a id="sym-944620"></a>

## FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 59 · prototype

```
bool FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig(const FString & RootDir,const FString & RemoteHost,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944556)

<a id="sym-944621"></a>

## FDesktopPlatformBase::GetOidcAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 60 · prototype

```
bool FDesktopPlatformBase::GetOidcAccessToken(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944557)

<a id="sym-944622"></a>

## FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 61 · prototype

```
bool FDesktopPlatformBase::GetOidcAccessTokenWithRemoteConfig(const FString & RootDir,const FString & RemoteHost,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944558)

<a id="sym-944623"></a>

## FDesktopPlatformBase::GetOidcTokenStatus

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 62 · prototype

```
bool FDesktopPlatformBase::GetOidcTokenStatus(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,FFeedbackContext * Warn,int & OutStatus)
```

[Разбор связанной реализации](symbols-0945.md#sym-944559)

<a id="sym-944624"></a>

## FDesktopPlatformBase::GetHordeUrl

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 64 · prototype

```
bool FDesktopPlatformBase::GetHordeUrl(FString & OutHordeUrl,FString * OutHordeUrlConfigSource=nullptr)
```

[Разбор связанной реализации](symbols-0945.md#sym-944561)

<a id="sym-944625"></a>

## FDesktopPlatformBase::SetHordeUrl

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 65 · prototype

```
void FDesktopPlatformBase::SetHordeUrl(const FString & HordeUrl)
```

[Разбор связанной реализации](symbols-0945.md#sym-944562)

<a id="sym-944626"></a>

## FDesktopPlatformBase::GetHordeAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 66 · prototype

```
bool FDesktopPlatformBase::GetHordeAccessToken(const FString & HordeUrl,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944563)

<a id="sym-944627"></a>

## FDesktopPlatformBase::GetHordeAccessToken

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 67 · prototype

```
bool FDesktopPlatformBase::GetHordeAccessToken(const FString & HordeUrl,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944564)

<a id="sym-944628"></a>

## FDesktopPlatformBase::GetTargetsForProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 69 · prototype

```
const TArray<FTargetInfo> & FDesktopPlatformBase::GetTargetsForProject(const FString & ProjectFile) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944572)

<a id="sym-944629"></a>

## FDesktopPlatformBase::GetTargetsForCurrentProject

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 70 · prototype

```
const TArray<FTargetInfo> & FDesktopPlatformBase::GetTargetsForCurrentProject() const
```

[Разбор связанной реализации](symbols-0945.md#sym-944573)

<a id="sym-944630"></a>

## FDesktopPlatformBase::EnumerateProjectsKnownByEngine

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 72 · prototype

```
bool FDesktopPlatformBase::EnumerateProjectsKnownByEngine(const FString & Identifier,bool bIncludeNativeProjects,TArray<FString> & OutProjectFileNames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944583)

<a id="sym-944631"></a>

## FDesktopPlatformBase::GetDefaultProjectCreationPath

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 73 · prototype

```
FString FDesktopPlatformBase::GetDefaultProjectCreationPath()
```

[Разбор связанной реализации](symbols-0945.md#sym-944574)

<a id="sym-944632"></a>

## FDesktopPlatformBase::ReadHordeUrlWithoutCache

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 85 · prototype

```
FString FDesktopPlatformBase::ReadHordeUrlWithoutCache(FString & OutHordeUrlConfigSource)
```

[Разбор связанной реализации](symbols-0945.md#sym-944560)

<a id="sym-944633"></a>

## FDesktopPlatformBase::ReadLauncherInstallationList

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 87 · prototype

```
void FDesktopPlatformBase::ReadLauncherInstallationList()
```

[Разбор связанной реализации](symbols-0945.md#sym-944575)

<a id="sym-944634"></a>

## FDesktopPlatformBase::CheckForLauncherEngineInstallation

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 88 · prototype

```
void FDesktopPlatformBase::CheckForLauncherEngineInstallation(const FString & AppId,const FString & Identifier,TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944576)

<a id="sym-944635"></a>

## FDesktopPlatformBase::ParseReleaseVersion

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 89 · prototype

```
int32 FDesktopPlatformBase::ParseReleaseVersion(const FString & Version)
```

[Разбор связанной реализации](symbols-0945.md#sym-944577)

<a id="sym-944636"></a>

## FDesktopPlatformBase::LoadProjectFile

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 91 · prototype

```
TSharedPtr<FJsonObject> FDesktopPlatformBase::LoadProjectFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944578)

<a id="sym-944637"></a>

## FDesktopPlatformBase::SaveProjectFile

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 92 · prototype

```
bool FDesktopPlatformBase::SaveProjectFile(const FString & FileName,TSharedPtr<FJsonObject> Object)
```

[Разбор связанной реализации](symbols-0945.md#sym-944579)

<a id="sym-944638"></a>

## FDesktopPlatformBase::GetCachedProjectDictionary

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 94 · prototype

```
const FUProjectDictionary & FDesktopPlatformBase::GetCachedProjectDictionary(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944580)

<a id="sym-944639"></a>

## FDesktopPlatformBase::GetProjectBuildProducts

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 96 · prototype

```
void FDesktopPlatformBase::GetProjectBuildProducts(const FString & ProjectFileName,TArray<FString> & OutFileNames,TArray<FString> & OutDirectoryNames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944581)

<a id="sym-944640"></a>

## FDesktopPlatformBase::BuildUnrealBuildTool

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 97 · prototype

```
bool FDesktopPlatformBase::BuildUnrealBuildTool(const FString & RootDir,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0945.md#sym-944584)

<a id="sym-944641"></a>

## FDesktopPlatformBase::InvokeOidcTokenToolSync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 99 · prototype

```
bool FDesktopPlatformBase::InvokeOidcTokenToolSync(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutReturnCode,FString & OutProcOutput)
```

[Разбор связанной реализации](symbols-0945.md#sym-944567)

<a id="sym-944642"></a>

## FDesktopPlatformBase::InvokeOidcTokenToolAsync

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 100 · prototype

```
FProcHandle FDesktopPlatformBase::InvokeOidcTokenToolAsync(const FString & InArguments,void * & OutReadPipe,void * & OutWritePipe)
```

[Разбор связанной реализации](symbols-0945.md#sym-944568)

<a id="sym-944643"></a>

## FDesktopPlatformBase::GetOidcAccessTokenInternal

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 101 · prototype

```
bool FDesktopPlatformBase::GetOidcAccessTokenInternal(const FString & RootDir,const FString & Arguments,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

[Разбор связанной реализации](symbols-0945.md#sym-944565)

<a id="sym-944644"></a>

## FDesktopPlatformBase::GetOidcAccessTokenInteractive

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 102 · prototype

```
bool FDesktopPlatformBase::GetOidcAccessTokenInteractive(const FString & RootDir,const FString & Arguments,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,int32 & OutReturnCode)
```

[Разбор связанной реализации](symbols-0945.md#sym-944566)

<a id="sym-944645"></a>

## FDesktopPlatformBase::ReadTargetInfo

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 104 · prototype

```
bool FDesktopPlatformBase::ReadTargetInfo(const FString & FileName,TArray<FTargetInfo> & Targets)
```

[Разбор связанной реализации](symbols-0945.md#sym-944585)

<a id="sym-944646"></a>

## FDesktopPlatformBase::GetUserDir

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 106 · prototype

```
FString FDesktopPlatformBase::GetUserDir(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944586)

<a id="sym-944647"></a>

## FDesktopPlatformBase::GetLegacyEngineSavedConfigDirectory

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 109 · prototype

```
FString FDesktopPlatformBase::GetLegacyEngineSavedConfigDirectory(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944587)

Комментарий исходника

```
Pre-UE5 location of saved configs
```

<a id="sym-944648"></a>

## FDesktopPlatformBase::GetUnrealBuildToolProjectFileName

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 112 · prototype

```
FString FDesktopPlatformBase::GetUnrealBuildToolProjectFileName(const FString & RootDir) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944588)

<a id="sym-944649"></a>

## FDesktopPlatformBase::GetUnrealBuildToolExecutableFilename

Source/Developer/DesktopPlatform/Private/DesktopPlatformBase.h, строка 113 · prototype

```
FString FDesktopPlatformBase::GetUnrealBuildToolExecutableFilename(const FString & RootDir) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944589)

<a id="sym-944650"></a>

## IMPLEMENT_MODULE

Source/Developer/DesktopPlatform/Private/DesktopPlatformModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDesktopPlatformModule,DesktopPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-944651"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/DesktopPlatform/Private/DesktopPlatformModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDesktopPlatform)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-944652"></a>

## FDesktopPlatformModule::StartupModule

Source/Developer/DesktopPlatform/Private/DesktopPlatformModule.cpp, строка 10 · function

```
void FDesktopPlatformModule::StartupModule()
```

AST · строки 10–22

```
12 Если (FNullPlatformApplicationMisc::IsUsingNullApplication())
14   Записывает в DesktopPlatform значение new FDesktopPlatformNull()
16 Иначе
18   Записывает в DesktopPlatform значение new FDesktopPlatform()
21 Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("UE_DesktopUnrealProcess"), TEXT("1"))
```

<a id="sym-944653"></a>

## FDesktopPlatformModule::ShutdownModule

Source/Developer/DesktopPlatform/Private/DesktopPlatformModule.cpp, строка 24 · function

```
void FDesktopPlatformModule::ShutdownModule()
```

AST · строки 24–33

```
26 Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("UE_DesktopUnrealProcess"), TEXT("0"))
28 Если (DesktopPlatform != NULL)
30   Операция — delete DesktopPlatform
31   Записывает в DesktopPlatform значение NULL
```

<a id="sym-944654"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/DesktopPlatform/Private/DesktopPlatformPrivate.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDesktopPlatform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-944655"></a>

## FDesktopPlatformStub::OpenFileDialog

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 13 · function

```
bool FDesktopPlatformStub::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–13

```
13 Возвращает false
```

<a id="sym-944656"></a>

## FDesktopPlatformStub::OpenFileDialog

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 14 · function

```
bool FDesktopPlatformStub::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–14

```
14 Возвращает false
```

<a id="sym-944657"></a>

## FDesktopPlatformStub::SaveFileDialog

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 15 · function

```
bool FDesktopPlatformStub::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–15

```
15 Возвращает false
```

<a id="sym-944658"></a>

## FDesktopPlatformStub::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 16 · function

```
bool FDesktopPlatformStub::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-944659"></a>

## FDesktopPlatformStub::OpenFontDialog

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 17 · function

```
bool FDesktopPlatformStub::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-944660"></a>

## FDesktopPlatformStub::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 19 · function

```
bool FDesktopPlatformStub::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-944661"></a>

## FDesktopPlatformStub::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 20 · function

```
void FDesktopPlatformStub::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-944662"></a>

## FDesktopPlatformStub::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 22 · function

```
bool FDesktopPlatformStub::VerifyFileAssociations()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-944663"></a>

## FDesktopPlatformStub::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 23 · function

```
bool FDesktopPlatformStub::UpdateFileAssociations()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-944664"></a>

## FDesktopPlatformStub::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 26 · function

```
bool FDesktopPlatformStub::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

AST · строки 26–26

```
26 Записывает в OutExitCode значение 1
26 Возвращает false
```

<a id="sym-944665"></a>

## FDesktopPlatformStub::IsUnrealBuildToolRunning

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 27 · function

```
bool FDesktopPlatformStub::IsUnrealBuildToolRunning()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-944666"></a>

## FDesktopPlatformStub::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 29 · function

```
FString FDesktopPlatformStub::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

AST · строки 29–29

```
29 Возвращает ""
```

<a id="sym-944667"></a>

## FDesktopPlatformStub::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 31 · function

```
FFeedbackContext * FDesktopPlatformStub::GetNativeFeedbackContext()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-944668"></a>

## FDesktopPlatformStub::GetUserTempPath

Source/Developer/DesktopPlatform/Private/DesktopPlatformStub.h, строка 33 · function

```
FString FDesktopPlatformStub::GetUserTempPath()
```

AST · строки 33–33

```
33 Возвращает FPaths::ProjectIntermediateDir() + TEXT("UserTemp/")
```

<a id="sym-944669"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInstalledPlatforms,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-944670"></a>

## EProjectTypeFromString

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 18 · function

```
EProjectType EProjectTypeFromString(const FString & ProjectTypeName)
```

AST · строки 18–36

```
20 Если (FCString::Strcmp(*ProjectTypeName, TEXT("Any")) == 0)
22   Возвращает EProjectType::Any
24 Иначе
24   Если (FCString::Strcmp(*ProjectTypeName, TEXT("Code")) == 0)
26     Возвращает EProjectType::Code
28   Иначе
28     Если (FCString::Strcmp(*ProjectTypeName, TEXT("Content")) == 0)
30       Возвращает EProjectType::Content
32     Иначе
34       Возвращает EProjectType::Unknown
```

<a id="sym-944671"></a>

## FInstalledPlatformInfo::FInstalledPlatformInfo

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 38 · function

```
FInstalledPlatformInfo::FInstalledPlatformInfo()
```

AST · строки 38–47

```
40 Объявляет — TArray<FString> InstalledPlatforms;
41 Вызывает GConfig->GetArray(TEXT("InstalledPlatforms"), TEXT("InstalledPlatformConfigurations"), InstalledPlatforms, GEngineIni)
43 Перебор — for (FString& InstalledPlatform : InstalledPlatforms)
45   Вызывает ParsePlatformConfiguration(InstalledPlatform)
```

<a id="sym-944672"></a>

## FInstalledPlatformInfo::ParsePlatformConfiguration

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 49 · function

```
void FInstalledPlatformInfo::ParsePlatformConfiguration(FString PlatformConfiguration)
```

AST · строки 49–110

```
52 Вызывает PlatformConfiguration.TrimStartInline()
54 Вызывает PlatformConfiguration.RemoveFromStart(TEXT("("))
55 Вызывает PlatformConfiguration.RemoveFromEnd(TEXT(")"))
57 Объявляет — bool bCanCreateEntry = true;
59 Объявляет — FString ConfigurationName;
60 Объявляет — EBuildConfiguration Configuration = EBuildConfiguration::Unknown;
61 Если (!FParse::Value(*PlatformConfiguration, TEXT("Configuration="), ConfigurationName) || !LexTryParseString(Configuration, *ConfigurationName) || Configuration == EBuildConfiguration::Unknown)
63   Вызывает UE_LOGF(LogInstalledPlatforms, Warning, "Unable to read configuration from %ls", *PlatformConfiguration)
64   Записывает в bCanCreateEntry значение false
67 Объявляет — FString PlatformName;
68 Если (!FParse::Value(*PlatformConfiguration, TEXT("PlatformName="), PlatformName))
70   Вызывает UE_LOGF(LogInstalledPlatforms, Warning, "Unable to read platform from %ls", *PlatformConfiguration)
71   Записывает в bCanCreateEntry значение false
74 Объявляет — FString PlatformTypeName;
75 Объявляет — EBuildTargetType PlatformType;
76 Если (!FParse::Value(*PlatformConfiguration, TEXT("PlatformType="), PlatformTypeName) || !LexTryParseString(PlatformType, *PlatformTypeName))
78   Записывает в PlatformType значение EBuildTargetType::Game
81 Объявляет — FString Architecture;
82 Вызывает FParse::Value(*PlatformConfiguration, TEXT("Architecture="), Architecture)
84 Объявляет — FString RequiredFile;
85 Если (FParse::Value(*PlatformConfiguration, TEXT("RequiredFile="), RequiredFile))
87   Записывает в RequiredFile значение FPaths::Combine(*FPaths::RootDir(), *RequiredFile)
90 Объявляет — FString ProjectTypeName;
91 Объявляет — EProjectType ProjectType = EProjectType::Any;
92 Если (FParse::Value(*PlatformConfiguration, TEXT("ProjectType="), ProjectTypeName))
94   Записывает в ProjectType значение EProjectTypeFromString(ProjectTypeName)
96 Если (ProjectType == EProjectType::Unknown)
98   Вызывает UE_LOGF(LogInstalledPlatforms, Warning, "Unable to read project type from %ls", *PlatformConfiguration)
99   Записывает в bCanCreateEntry значение false
102 Объявляет — bool bCanBeDisplayed = false;
103 Вызывает FParse::Bool(*PlatformConfiguration, TEXT("bCanBeDisplayed="), bCanBeDisplayed)
105 Если (bCanCreateEntry)
107   Объявляет — FInstalledPlatformConfiguration NewConfig = {Configuration, PlatformName, PlatformType, Architecture, RequiredFile, ProjectType, bCanBeDisplayed};
108   Вызывает InstalledPlatformConfigurations.Add(NewConfig)
```

<a id="sym-944673"></a>

## FInstalledPlatformInfo::Get

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 112 · function

```
FInstalledPlatformInfo & FInstalledPlatformInfo::Get()
```

Границы Ctags · строки 112–116

```
114 Объявляет — static FInstalledPlatformInfo InfoSingleton;
115 Возвращает InfoSingleton
```

<a id="sym-944674"></a>

## FInstalledPlatformInfo::IsValidConfiguration

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 118 · function

```
bool FInstalledPlatformInfo::IsValidConfiguration(const EBuildConfiguration Configuration,EProjectType ProjectType) const
```

AST · строки 118–128

```
120 Возвращает ContainsValidConfiguration( [Configuration, ProjectType](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.Configuration == Configuration && (ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType); } )
```

<a id="sym-944675"></a>

## FInstalledPlatformInfo::IsValidConfiguration::__anoncaf4c2740102

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 122 · function

```
FInstalledPlatformInfo::IsValidConfiguration::__anoncaf4c2740102(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [Configuration, ProjectType]
123 Возвращает CurConfig.Configuration == Configuration && (ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType)
```

<a id="sym-944676"></a>

## FInstalledPlatformInfo::IsValidPlatform

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 130 · function

```
bool FInstalledPlatformInfo::IsValidPlatform(const FString & PlatformName,EProjectType ProjectType) const
```

AST · строки 130–140

```
132 Возвращает ContainsValidConfiguration( [PlatformName, ProjectType](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.PlatformName == PlatformName && (ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType); } )
```

<a id="sym-944677"></a>

## FInstalledPlatformInfo::IsValidPlatform::__anoncaf4c2740202

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 134 · function

```
FInstalledPlatformInfo::IsValidPlatform::__anoncaf4c2740202(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 134–138

```
133 Захват лямбды — [PlatformName, ProjectType]
135 Возвращает CurConfig.PlatformName == PlatformName && (ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType)
```

<a id="sym-944678"></a>

## FInstalledPlatformInfo::IsValidPlatformAndConfiguration

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 142 · function

```
bool FInstalledPlatformInfo::IsValidPlatformAndConfiguration(const EBuildConfiguration Configuration,const FString & PlatformName,EProjectType ProjectType) const
```

AST · строки 142–153

```
144 Возвращает ContainsValidConfiguration( [Configuration, PlatformName, ProjectType](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.Configuration == Configuration && CurConfig.PlatformName == PlatformName && (ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType); } )
```

<a id="sym-944679"></a>

## FInstalledPlatformInfo::IsValidPlatformAndConfiguration::__anoncaf4c2740302

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 146 · function

```
FInstalledPlatformInfo::IsValidPlatformAndConfiguration::__anoncaf4c2740302(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 146–151

```
145 Захват лямбды — [Configuration, PlatformName, ProjectType]
147 Возвращает CurConfig.Configuration == Configuration && CurConfig.PlatformName == PlatformName && (ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType)
```

<a id="sym-944680"></a>

## FInstalledPlatformInfo::CanDisplayPlatform

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 155 · function

```
bool FInstalledPlatformInfo::CanDisplayPlatform(const FString & PlatformName,EProjectType ProjectType) const
```

AST · строки 155–165

```
157 Возвращает ContainsMatchingConfiguration( [PlatformName, ProjectType](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.PlatformName == PlatformName && (CurConfig.bCanBeDisplayed || ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType); } )
```

<a id="sym-944681"></a>

## FInstalledPlatformInfo::CanDisplayPlatform::__anoncaf4c2740402

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 159 · function

```
FInstalledPlatformInfo::CanDisplayPlatform::__anoncaf4c2740402(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 159–163

```
158 Захват лямбды — [PlatformName, ProjectType]
160 Возвращает CurConfig.PlatformName == PlatformName && (CurConfig.bCanBeDisplayed || ProjectType == EProjectType::Any || CurConfig.ProjectType == EProjectType::Any || CurConfig.ProjectType == ProjectType)
```

<a id="sym-944682"></a>

## FInstalledPlatformInfo::IsValidTargetType

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 167 · function

```
bool FInstalledPlatformInfo::IsValidTargetType(EBuildTargetType TargetType) const
```

AST · строки 167–175

```
169 Возвращает ContainsValidConfiguration( [TargetType](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.PlatformType == TargetType; } )
```

<a id="sym-944683"></a>

## FInstalledPlatformInfo::IsValidTargetType::__anoncaf4c2740502

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 171 · function

```
FInstalledPlatformInfo::IsValidTargetType::__anoncaf4c2740502(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [TargetType]
172 Возвращает CurConfig.PlatformType == TargetType
```

<a id="sym-944684"></a>

## FInstalledPlatformInfo::IsValid

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 177 · function

```
bool FInstalledPlatformInfo::IsValid(TOptional<EBuildTargetType> TargetType,TOptional<FString> Platform,TOptional<EBuildConfiguration> Configuration,EProjectType ProjectType,EInstalledPlatformState State) const
```

AST · строки 177–213

```
179 Если (!FApp::IsEngineInstalled())
181   Возвращает true
184 Перебор — for (const FInstalledPlatformConfiguration& Config : InstalledPlatformConfigurations)
187   Если (TargetType.IsSet() && Config.PlatformType != TargetType.GetValue())
189     Переходит к следующей итерации — continue;
191   Если (Platform.IsSet() && Config.PlatformName != Platform.GetValue())
193     Переходит к следующей итерации — continue;
195   Если (Configuration.IsSet() && Config.Configuration != Configuration.GetValue())
197     Переходит к следующей итерации — continue;
199   Если (ProjectType != EProjectType::Any && Config.ProjectType != EProjectType::Any && Config.ProjectType != ProjectType)
201     Переходит к следующей итерации — continue;
203   Если (State == EInstalledPlatformState::Downloaded && !Config.RequiredFile.IsEmpty() && !FPaths::FileExists(Config.RequiredFile))
205     Переходит к следующей итерации — continue;
209   Возвращает true
212 Возвращает false
```

<a id="sym-944685"></a>

## FInstalledPlatformInfo::IsValidPlatformArchitecture

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 215 · function

```
bool FInstalledPlatformInfo::IsValidPlatformArchitecture(const FString & PlatformName,const FString & Architecture) const
```

AST · строки 215–223

```
217 Возвращает ContainsValidConfiguration( [PlatformName, Architecture](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.PlatformName == PlatformName && CurConfig.Architecture.Contains(Architecture); } )
```

<a id="sym-944686"></a>

## FInstalledPlatformInfo::IsValidPlatformArchitecture::__anoncaf4c2740602

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 219 · function

```
FInstalledPlatformInfo::IsValidPlatformArchitecture::__anoncaf4c2740602(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [PlatformName, Architecture]
220 Возвращает CurConfig.PlatformName == PlatformName && CurConfig.Architecture.Contains(Architecture)
```

<a id="sym-944687"></a>

## FInstalledPlatformInfo::IsPlatformMissingRequiredFile

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 225 · function

```
bool FInstalledPlatformInfo::IsPlatformMissingRequiredFile(const FString & PlatformName) const
```

AST · строки 225–239

```
227 Если (FApp::IsEngineInstalled())
229   Возвращает ContainsMatchingConfiguration( [PlatformName](const FInstalledPlatformConfiguration& CurConfig) { return CurConfig.PlatformName == PlatformName && !CurConfig.RequiredFile.IsEmpty() && !FPaths::FileExists(CurConfig.RequiredFile); } )
238 Возвращает false
```

<a id="sym-944688"></a>

## FInstalledPlatformInfo::IsPlatformMissingRequiredFile::__anoncaf4c2740702

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 231 · function

```
FInstalledPlatformInfo::IsPlatformMissingRequiredFile::__anoncaf4c2740702(const FInstalledPlatformConfiguration& CurConfig)
```

Лямбда AST · строки 231–235

```
230 Захват лямбды — [PlatformName]
232 Возвращает CurConfig.PlatformName == PlatformName && !CurConfig.RequiredFile.IsEmpty() && !FPaths::FileExists(CurConfig.RequiredFile)
```

<a id="sym-944689"></a>

## FInstalledPlatformInfo::OpenInstallerOptions

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 241 · function

```
bool FInstalledPlatformInfo::OpenInstallerOptions()
```

AST · строки 241–264

```
243 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
244 Объявляет — ILauncherPlatform* LauncherPlatform = FLauncherPlatformModule::Get();
246 Если (DesktopPlatform != nullptr && LauncherPlatform != nullptr)
248   Объявляет — FString CurrentIdentifier = DesktopPlatform->GetCurrentEngineIdentifier();
249   Если (DesktopPlatform->IsStockEngineRelease(CurrentIdentifier))
251     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("NotInstalled_SelectedPlatform", "The Binaries for this Target Platform are not currently installed, would you like to use the Launcher to download them?")) == EAppReturnType::Yes)
254       Объявляет — FString InstallerURL = FString::Printf(TEXT("ue/library/engines/UE_%s/installer"), *DesktopPlatform->GetEngineDescription(CurrentIdentifier));
255       Объявляет — FOpenLauncherOptions OpenOptions(InstallerURL);
256       Если (LauncherPlatform->OpenLauncher(OpenOptions))
258         Возвращает true
263 Возвращает false
```

<a id="sym-944690"></a>

## FInstalledPlatformInfo::ContainsValidConfiguration

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 266 · function

```
bool FInstalledPlatformInfo::ContainsValidConfiguration(TFunctionRef<bool (const FInstalledPlatformConfiguration)> ConfigFilter) const
```

AST · строки 266–283

```
268 Если (FApp::IsEngineInstalled())
270   Перебор — for (const FInstalledPlatformConfiguration& PlatformConfiguration : InstalledPlatformConfigurations)
273     Если (ConfigFilter(PlatformConfiguration) && (PlatformConfiguration.RequiredFile.IsEmpty() || FPaths::FileExists(PlatformConfiguration.RequiredFile)))
277       Возвращает true
280   Возвращает false
282 Возвращает true
```

<a id="sym-944691"></a>

## FInstalledPlatformInfo::ContainsMatchingConfiguration

Source/Developer/DesktopPlatform/Private/InstalledPlatformInfo.cpp, строка 285 · function

```
bool FInstalledPlatformInfo::ContainsMatchingConfiguration(TFunctionRef<bool (const FInstalledPlatformConfiguration)> ConfigFilter) const
```

AST · строки 285–300

```
287 Если (FApp::IsEngineInstalled())
289   Перебор — for (const FInstalledPlatformConfiguration& PlatformConfiguration : InstalledPlatformConfigurations)
292     Если (ConfigFilter(PlatformConfiguration))
294       Возвращает true
297   Возвращает false
299 Возвращает true
```

<a id="sym-944692"></a>

## FDesktopPlatformLinux::FDesktopPlatformLinux

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 25 · function

```
FDesktopPlatformLinux::FDesktopPlatformLinux()
```

AST · строки 25–28

```
26 Инициализирует — : FDesktopPlatformBase()
27 Пустое тело функции.
```

<a id="sym-944693"></a>

## FDesktopPlatformLinux::~FDesktopPlatformLinux

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 30 · function

```
FDesktopPlatformLinux::~FDesktopPlatformLinux()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-944694"></a>

## FDesktopPlatformLinux::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 34 · function

```
bool FDesktopPlatformLinux::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

AST · строки 34–49

```
36 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
38   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
41 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
43 Если (FileDialog)
45   Возвращает FileDialog->OpenFileDialog(ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, OutFilterIndex)
48 Возвращает false
```

<a id="sym-944695"></a>

## FDesktopPlatformLinux::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 51 · function

```
bool FDesktopPlatformLinux::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 51–66

```
53 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
55   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
58 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
60 Если (FileDialog)
62   Возвращает FileDialog->OpenFileDialog(ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames)
65 Возвращает false
```

<a id="sym-944696"></a>

## FDesktopPlatformLinux::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 68 · function

```
bool FDesktopPlatformLinux::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 68–83

```
70 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
72   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
75 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
77 Если (FileDialog)
79   Возвращает FileDialog->SaveFileDialog(ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames)
82 Возвращает false
```

<a id="sym-944697"></a>

## FDesktopPlatformLinux::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 85 · function

```
bool FDesktopPlatformLinux::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

AST · строки 85–100

```
87 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
89   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
92 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
94 Если (FileDialog)
96   Возвращает FileDialog->OpenDirectoryDialog(ParentWindowHandle, DialogTitle, DefaultPath, OutFolderName)
99 Возвращает false
```

<a id="sym-944698"></a>

## FDesktopPlatformLinux::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 102 · function

```
bool FDesktopPlatformLinux::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

AST · строки 102–121

```
104 Если (!FModuleManager::Get().IsModuleLoaded("SlateFontDialog"))
106   Вызывает FModuleManager::Get().LoadModule("SlateFontDialog")
109 Объявляет — ISlateFontDialogModule* FontDialog = FModuleManager::GetModulePtr<ISlateFontDialogModule>("SlateFontDialog");
111 Если (FontDialog)
113   Возвращает FontDialog->OpenFontDialog(OutFontName, OutHeight, OutFlags)
115 Иначе
117   Вызывает UE_LOGF(LogLinux, Warning, "Error reading results of font dialog")
120 Возвращает false
```

<a id="sym-944699"></a>

## FDesktopPlatformLinux::FileDialogShared

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 123 · function

```
bool FDesktopPlatformLinux::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–126

```
125 Возвращает false
```

<a id="sym-944700"></a>

## FDesktopPlatformLinux::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 128 · function

```
bool FDesktopPlatformLinux::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

AST · строки 128–166

```
130 Объявляет — bool bRes = false;
131 Если (IsValidRootDirectory(RootDir))
133   Объявляет — FConfigFile ConfigFile;
134   Объявляет — FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / FString(TEXT("UnrealEngine")) / FString(TEXT("Install.ini"));
135   Вызывает ConfigFile.Read(ConfigPath)
138   Объявляет — FString InstallationIdPath = FString(RootDir / "Engine" / "Build" / "InstalledBuild.txt");
139   Объявляет — FArchive* File = IFileManager::Get().CreateFileReader(*InstallationIdPath, FILEREAD_Silent);
140   Если (File)
142     Вызывает FFileHelper::LoadFileToString(OutIdentifier, *File)
143     Вызывает OutIdentifier.TrimEndInline()
144     Объявляет — FGuid GuidCheck(OutIdentifier);
145     Если (!GuidCheck.IsValid() && !OutIdentifier.StartsWith(TEXT("UE_")))
147       Записывает в OutIdentifier значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphens)
150     Вызывает File->Close()
151     Операция — delete File
153   Иначе
155     Записывает в OutIdentifier значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphens)
158   Вызывает ConfigFile.AddToSection(TEXT("Installations"), *OutIdentifier, RootDir)
159   Вызывает OutIdentifier.RemoveFromStart(TEXT("UE_"))
161   Записывает в ConfigFile.Dirty значение true
162   Вызывает ConfigFile.Write(ConfigPath)
163   Записывает в bRes значение true
165 Возвращает bRes
```

<a id="sym-944701"></a>

## FDesktopPlatformLinux::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 168 · function

```
void FDesktopPlatformLinux::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

AST · строки 168–256

```
170 Вызывает EnumerateLauncherEngineInstallations(OutInstallations)
172 Объявляет — FString UProjectPath = FString(FPlatformProcess::ApplicationSettingsDir()) / "Unreal.uproject";
173 Объявляет — FArchive* File = IFileManager::Get().CreateFileWriter(*UProjectPath, FILEWRITE_EvenIfReadOnly);
174 Если (File)
176   Вызывает File->Close()
177   Операция — delete File
179 Иначе
181   Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
182   Вызывает SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, "Unable to write to Settings Directory", TCHAR_TO_UTF8(*UProjectPath), NULL)
185 Объявляет — FConfigFile ConfigFile;
186 Объявляет — FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / FString(TEXT("UnrealEngine")) / FString(TEXT("Install.ini"));
187 Вызывает ConfigFile.Read(ConfigPath)
189 Объявляет — const FConfigSection* Section = ConfigFile.FindOrAddConfigSection(TEXT("Installations"));
192 Объявляет — TArray<FName> KeysToRemove;
193 Перебор — for (auto It : *Section)
195   Объявляет — const FString& RootDir = It.Value.GetValue();
197   Если (RootDir.Contains(FPaths::EngineDir()) || !IFileManager::Get().DirectoryExists(*RootDir))
199     Вызывает KeysToRemove.Add(It.Key)
200     Записывает в ConfigFile.Dirty значение true
203 Перебор — for (auto Key : KeysToRemove)
205   Вызывает ConfigFile.RemoveKeyFromSection(TEXT("Installations"), Key)
208 Объявляет — FConfigSection SectionsToAdd;
211 Перебор — for (auto It : *Section)
213   Объявляет — FString NormalizedRootDir = It.Value.GetValue();
214   Вызывает FPaths::NormalizeDirectoryName(NormalizedRootDir)
215   Вызывает FPaths::CollapseRelativeDirectories(NormalizedRootDir)
217   Объявляет — FString EngineId;
218   Объявляет — const FName* Key = Section->FindKey(NormalizedRootDir);
219   Если (Key == nullptr)
221     Записывает в Key значение SectionsToAdd.FindKey(NormalizedRootDir)
224   Если (Key)
226     Объявляет — FGuid IdGuid;
227     Вызывает FGuid::Parse(Key->ToString(), IdGuid)
228     Записывает в EngineId значение IdGuid.ToString(EGuidFormats::DigitsWithHyphens)
230   Иначе
232     Если (!OutInstallations.FindKey(NormalizedRootDir))
234       Записывает в EngineId значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphens)
235       Вызывает SectionsToAdd.AddUnique(*EngineId, NormalizedRootDir)
237       Записывает в ConfigFile.Dirty значение true
242   Если (!EngineId.IsEmpty() && !OutInstallations.Find(EngineId) && !EngineId.StartsWith(TEXT("UE_")))
244     Вызывает OutInstallations.Add(EngineId, NormalizedRootDir)
248 Перебор — for (auto It : SectionsToAdd)
250   Вызывает ConfigFile.AddUniqueToSection(TEXT("Installations"), It.Key, It.Value.GetValue())
253 Вызывает ConfigFile.Write(ConfigPath)
255 Вызывает IFileManager::Get().Delete(*UProjectPath)
```

<a id="sym-944702"></a>

## FDesktopPlatformLinux::EnumerateLauncherEngineInstallations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 258 · function

```
void FDesktopPlatformLinux::EnumerateLauncherEngineInstallations(TMap<FString,FString> & OutInstallations)
```

AST · строки 258–312

```
260 Объявляет — FConfigFile ConfigFile;
261 Объявляет — FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / FString(TEXT("UnrealEngine")) / FString(TEXT("Install.ini"));
262 Вызывает ConfigFile.Read(ConfigPath)
264 Объявляет — const FConfigSection* Section = ConfigFile.FindOrAddConfigSection(TEXT("Installations"));
266 Объявляет — FString InstallationIdPath = FString(FPaths::EngineDir() / "Build" / "InstalledBuild.txt");
267 Объявляет — FArchive* File = IFileManager::Get().CreateFileReader(*InstallationIdPath, FILEREAD_Silent);
268 Если (File)
270   Объявляет — FString NormalizedRootDir = FPaths::RootDir();
271   Вызывает FPaths::NormalizeDirectoryName(NormalizedRootDir)
272   Вызывает FPaths::CollapseRelativeDirectories(NormalizedRootDir)
274   Объявляет — FString Id;
275   Вызывает FFileHelper::LoadFileToString(Id, *File)
276   Вызывает Id.TrimEndInline()
279   Объявляет — const FName* OldKey = Section->FindKey(NormalizedRootDir);
280   Если (OldKey && Id != OldKey->ToString())
282     Вызывает ConfigFile.RemoveKeyFromSection(TEXT("Installations"), *OldKey)
283     Вызывает ConfigFile.AddToSection(TEXT("Installations"), *Id, NormalizedRootDir)
284     Вызывает ConfigFile.Write(ConfigPath)
286   Вызывает File->Close()
287   Операция — delete File
291 Перебор — for (auto It : *Section)
293   Объявляет — const FString RootDir = It.Value.GetValue();
294   Объявляет — FString GuidOrId = It.Key.ToString();
297   Если (RootDir.Contains(FPaths::EngineDir()) || !IFileManager::Get().DirectoryExists(*RootDir))
299     Переходит к следующей итерации — continue;
303   Если (GuidOrId.RemoveFromStart(TEXT("UE_"), ESearchCase::CaseSensitive))
305     Если (!OutInstallations.Contains(GuidOrId))
307       Вызывает OutInstallations.Add(*GuidOrId, *RootDir)
```

<a id="sym-944703"></a>

## FDesktopPlatformLinux::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 314 · function

```
bool FDesktopPlatformLinux::IsSourceDistribution(const FString & RootDir)
```

AST · строки 314–325

```
317 Объявляет — FString GenerateProjectFilesPath = RootDir / TEXT("GenerateProjectFiles.sh");
318 Если (IFileManager::Get().FileSize(*GenerateProjectFilesPath) >= 0)
320   Возвращает true
324 Возвращает FDesktopPlatformBase::IsSourceDistribution(RootDir)
```

<a id="sym-944704"></a>

## RunXDGUtil

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 327 · function

```
bool RunXDGUtil(FString XDGUtilCommand,FString * StdOut=nullptr)
```

AST · строки 327–339

```
330 Объявляет — FString CommandLine = TEXT("/bin/bash");
332 Объявляет — int32 ReturnCode;
333 Если (FPlatformProcess::ExecProcess(*CommandLine, *XDGUtilCommand, &ReturnCode, StdOut, nullptr) && ReturnCode == 0)
335   Возвращает true
338 Возвращает false
```

<a id="sym-944705"></a>

## CompareAndCheckDesktopFile

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 341 · function

```
bool CompareAndCheckDesktopFile(const TCHAR * DesktopFileName,const TCHAR * MimeType)
```

AST · строки 341–418

```
343 Объявляет — FString Association(DesktopFileName);
344 Если (MimeType != nullptr)
346   Записывает в Association значение FString()
347   Вызывает RunXDGUtil(*FString::Printf(TEXT("xdg-mime query default %s"), MimeType), &Association)
348   Если (!Association.Contains(TEXT(".desktop")))
350     Возвращает false
352   Записывает в Association значение Association.Replace(TEXT(".desktop"), TEXT(""))
353   Записывает в Association значение Association.Replace(TEXT("\n"), TEXT(""))
357 Объявляет — FString DataDir = FPlatformMisc::GetEnvironmentVariable(TEXT("XDG_DATA_HOME"));
358 Если (DataDir.Len() == 0)
360   Записывает в DataDir значение FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")) + TEXT("/.local/share")
364 Объявляет — FString InstalledDesktopFileContents;
365 Вызывает FFileHelper::LoadFileToString(InstalledDesktopFileContents, *FString::Printf(TEXT("%s/applications/%s.desktop"), *DataDir, *Association))
368 Если (!InstalledDesktopFileContents.Contains(TEXT("Comment=Created by Unreal Engine")))
370   Возвращает false
374 Объявляет — float InstalledVersion = 0.0;
375 Объявляет — FRegexPattern Pattern(TEXT("Version=(.*)\\n"));
376 Объявляет — FRegexMatcher Matcher(Pattern, InstalledDesktopFileContents);
377 Объявляет — const TCHAR* Contents = *InstalledDesktopFileContents;
378 Если (Matcher.FindNext())
380   Записывает в InstalledVersion значение FCString::Atof(*Matcher.GetCaptureGroup(1))
382 Иначе
384   Возвращает false
388 Объявляет — FString TemplateDesktopFileContents;
389 Объявляет — float TemplateVersion = 0.0;
390 Вызывает FFileHelper::LoadFileToString(TemplateDesktopFileContents, *FString::Printf(TEXT("%sPrograms/UnrealVersionSelector/Private/Linux/Resources/%s.desktop"), *FPaths::EngineSourceDir(), DesktopFileName))
391 Записывает в Matcher значение FRegexMatcher(Pattern, TemplateDesktopFileContents)
392 Если (Matcher.FindNext())
394   Записывает в TemplateVersion значение FCString::Atof(*Matcher.GetCaptureGroup(1))
398 Если (TemplateVersion > InstalledVersion)
400   Возвращает false
404 Объявляет — FString DesktopFileExecPath;
405 Записывает в Pattern значение FRegexPattern(TEXT("Exec=(.*) %f\\n"))
406 Записывает в Matcher значение FRegexMatcher(Pattern, TemplateDesktopFileContents)
407 Если (Matcher.FindNext())
409   Записывает в DesktopFileExecPath значение Matcher.GetCaptureGroup(1)
412 Если (DesktopFileExecPath.Compare("bash") != 0 && !FPaths::FileExists(DesktopFileExecPath))
414   Возвращает false
417 Возвращает true
```

<a id="sym-944706"></a>

## FDesktopPlatformLinux::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 420 · function

```
bool FDesktopPlatformLinux::VerifyFileAssociations()
```

AST · строки 420–433

```
422 Если (!CompareAndCheckDesktopFile(TEXT("com.epicgames.UnrealVersionSelector"), TEXT("application/uproject")))
424   Возвращает false
427 Если (!CompareAndCheckDesktopFile(TEXT("com.epicgames.UnrealEngine"), nullptr))
429   Возвращает false
432 Возвращает true
```

<a id="sym-944707"></a>

## FDesktopPlatformLinux::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 435 · function

```
bool FDesktopPlatformLinux::UpdateFileAssociations()
```

AST · строки 435–531

```
439 Если (VerifyFileAssociations())
442   Возвращает true
446 Если (!RunXDGUtil(FString::Printf(TEXT("xdg-icon-resource install --novendor --mode user --context mimetypes --size 256 %sPrograms/UnrealVersionSelector/Private/Linux/Resources/Icon.png uproject"), *FPaths::EngineSourceDir())))
448   Возвращает false
451 Если (!RunXDGUtil(FString::Printf(TEXT("xdg-icon-resource install --novendor --mode user --context apps --size 256 %sRuntime/Launch/Resources/Linux/UnrealEngine.png ubinary"), *FPaths::EngineSourceDir())))
453   Возвращает false
456 Объявляет — FString IconSource = FPaths::Combine(FPaths::EngineSourceDir(), TEXT("Programs/UnrealVersionSelector/Private/Linux/Resources/Icon.svg"));
457 Объявляет — FString ProjectIconDestination = FPaths::Combine(FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), TEXT(".local/share/icons/hicolor/scalable/mimetypes"));
458 Объявляет — FString BinaryIconDestination = FPaths::Combine(FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), TEXT(".local/share/icons/hicolor/scalable/apps"));
460 Объявляет — IFileManager& FileManager = IFileManager::Get();
463 Если (!FileManager.DirectoryExists(*ProjectIconDestination))
465   Если (!FileManager.MakeDirectory(*ProjectIconDestination))
467     Возвращает false
470 Если (!FileManager.DirectoryExists(*BinaryIconDestination))
472   Если (!FileManager.MakeDirectory(*BinaryIconDestination))
474     Возвращает false
479 Если (FileManager.Copy(*FPaths::Combine(ProjectIconDestination, TEXT("uproject.svg")), *IconSource) != COPY_OK)
481   Возвращает false
483 Если (FileManager.Copy(*FPaths::Combine(BinaryIconDestination, TEXT("ubinary.svg")), *IconSource) != COPY_OK)
485   Возвращает false
488 Объявляет — FString AbsoluteEngineDir = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::EngineDir());
491 Объявляет — FString DesktopTemplate;
492 Вызывает FFileHelper::LoadFileToString(DesktopTemplate, *FString::Printf(TEXT("%sPrograms/UnrealVersionSelector/Private/Linux/Resources/com.epicgames.UnrealVersionSelector.desktop"), *FPaths::EngineSourceDir()))
493 Записывает в DesktopTemplate значение DesktopTemplate.Replace(TEXT("*ENGINEDIR*"), *AbsoluteEngineDir)
494 Вызывает FFileHelper::SaveStringToFile(DesktopTemplate, TEXT("/tmp/com.epicgames.UnrealVersionSelector.desktop"))
495 Если (!RunXDGUtil(TEXT("xdg-desktop-menu install --novendor --mode user /tmp/com.epicgames.UnrealVersionSelector.desktop")))
497   Возвращает false
501 Записывает в DesktopTemplate значение FString()
502 Вызывает FFileHelper::LoadFileToString(DesktopTemplate, *FString::Printf(TEXT("%sPrograms/UnrealVersionSelector/Private/Linux/Resources/com.epicgames.UnrealEngine.desktop"), *FPaths::EngineSourceDir()))
503 Записывает в DesktopTemplate значение DesktopTemplate.Replace(TEXT("*ENGINEDIR*"), *AbsoluteEngineDir)
504 Вызывает FFileHelper::SaveStringToFile(DesktopTemplate, TEXT("/tmp/com.epicgames.UnrealEngine.desktop"))
505 Если (!RunXDGUtil(TEXT("xdg-desktop-menu install --novendor --mode user /tmp/com.epicgames.UnrealEngine.desktop")))
507   Возвращает false
511 Записывает в DesktopTemplate значение FString()
512 Вызывает FFileHelper::LoadFileToString(DesktopTemplate, *FString::Printf(TEXT("%sPrograms/UnrealVersionSelector/Private/Linux/Resources/com.epicgames.UnrealEngineEditor.desktop"), *FPaths::EngineSourceDir()))
513 Записывает в DesktopTemplate значение DesktopTemplate.Replace(TEXT("*ENGINEDIR*"), *AbsoluteEngineDir)
514 Вызывает FFileHelper::SaveStringToFile(DesktopTemplate, TEXT("/tmp/com.epicgames.UnrealEngineEditor.desktop"))
515 Если (!RunXDGUtil(TEXT("xdg-desktop-menu install --novendor --mode user /tmp/com.epicgames.UnrealEngineEditor.desktop")))
517   Возвращает false
521 Если (!RunXDGUtil(FString::Printf(TEXT("xdg-mime install --novendor --mode user %sPrograms/UnrealVersionSelector/Private/Linux/Resources/uproject.xml"), *FPaths::EngineSourceDir())))
523   Возвращает false
525 Если (!RunXDGUtil(TEXT("xdg-mime default com.epicgames.UnrealEngineEditor.desktop application/uproject")))
527   Возвращает false
530 Возвращает true
```

<a id="sym-944708"></a>

## FDesktopPlatformLinux::OpenProject

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 533 · function

```
bool FDesktopPlatformLinux::OpenProject(const FString & ProjectFileName)
```

AST · строки 533–541

```
536 Объявляет — FString PlatformProjectFileName = ProjectFileName;
537 Вызывает FPaths::MakePlatformFilename(PlatformProjectFileName)
539 Вызывает STUBBED("FDesktopPlatformLinux::OpenProject")
540 Возвращает false
```

<a id="sym-944709"></a>

## FDesktopPlatformLinux::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 543 · function

```
bool FDesktopPlatformLinux::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

AST · строки 543–559

```
545 Записывает в OutExitCode значение 1
548 Объявляет — FString UnrealBuildToolPath = GetUnrealBuildToolExecutableFilename(RootDir);
549 Если (IFileManager::Get().FileSize(*UnrealBuildToolPath) < 0)
551   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Couldn't find UnrealBuildTool at '%s'"), *UnrealBuildToolPath)
552   Возвращает false
556 Вызывает Warn->Logf(TEXT("Running %s %s"), *UnrealBuildToolPath, *Arguments)
558 Возвращает FFeedbackContextMarkup::PipeProcessOutput(Description, UnrealBuildToolPath, Arguments, Warn, &OutExitCode) && OutExitCode == 0
```

<a id="sym-944710"></a>

## FDesktopPlatformLinux::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 561 · function

```
FFeedbackContext * FDesktopPlatformLinux::GetNativeFeedbackContext()
```

AST · строки 561–566

```
564 Вызывает STUBBED("FDesktopPlatformLinux::GetNativeFeedbackContext")
565 Возвращает GWarn
```

<a id="sym-944711"></a>

## FDesktopPlatformLinux::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 568 · function

```
FString FDesktopPlatformLinux::GetUserTempPath()
```

AST · строки 568–571

```
570 Возвращает FString(FPlatformProcess::UserTempDir())
```

<a id="sym-944712"></a>

## FDesktopPlatformLinux::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.cpp, строка 573 · function

```
FString FDesktopPlatformLinux::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

AST · строки 573–576

```
575 Возвращает FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Binaries/DotNET/OidcToken/linux-x64/OidcToken"))
```

<a id="sym-944713"></a>

## FDesktopPlatformLinux::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 12 · prototype

```
bool FDesktopPlatformLinux::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944695)

Комментарий исходника

```
IDesktopPlatform Implementation
```

<a id="sym-944714"></a>

## FDesktopPlatformLinux::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 13 · prototype

```
bool FDesktopPlatformLinux::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944694)

<a id="sym-944715"></a>

## FDesktopPlatformLinux::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 14 · prototype

```
bool FDesktopPlatformLinux::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944696)

<a id="sym-944716"></a>

## FDesktopPlatformLinux::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 15 · prototype

```
bool FDesktopPlatformLinux::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944697)

<a id="sym-944717"></a>

## FDesktopPlatformLinux::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 16 · prototype

```
bool FDesktopPlatformLinux::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

[Разбор связанной реализации](symbols-0945.md#sym-944698)

<a id="sym-944718"></a>

## FDesktopPlatformLinux::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 18 · prototype

```
bool FDesktopPlatformLinux::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944700)

<a id="sym-944719"></a>

## FDesktopPlatformLinux::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 19 · prototype

```
void FDesktopPlatformLinux::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944701)

<a id="sym-944720"></a>

## FDesktopPlatformLinux::EnumerateLauncherEngineInstallations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 20 · prototype

```
void FDesktopPlatformLinux::EnumerateLauncherEngineInstallations(TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944702)

<a id="sym-944721"></a>

## FDesktopPlatformLinux::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 22 · prototype

```
bool FDesktopPlatformLinux::IsSourceDistribution(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944703)

<a id="sym-944722"></a>

## FDesktopPlatformLinux::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 24 · prototype

```
bool FDesktopPlatformLinux::VerifyFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944706)

<a id="sym-944723"></a>

## FDesktopPlatformLinux::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 25 · prototype

```
bool FDesktopPlatformLinux::UpdateFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944707)

<a id="sym-944724"></a>

## FDesktopPlatformLinux::OpenProject

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 27 · prototype

```
bool FDesktopPlatformLinux::OpenProject(const FString & ProjectFileName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944708)

<a id="sym-944725"></a>

## FDesktopPlatformLinux::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 30 · prototype

```
bool FDesktopPlatformLinux::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

[Разбор связанной реализации](symbols-0945.md#sym-944709)

<a id="sym-944726"></a>

## FDesktopPlatformLinux::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 32 · prototype

```
FFeedbackContext * FDesktopPlatformLinux::GetNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944710)

<a id="sym-944727"></a>

## FDesktopPlatformLinux::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 34 · prototype

```
FString FDesktopPlatformLinux::GetUserTempPath()
```

[Разбор связанной реализации](symbols-0945.md#sym-944711)

<a id="sym-944728"></a>

## FDesktopPlatformLinux::FDesktopPlatformLinux

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 36 · prototype

```
FDesktopPlatformLinux::FDesktopPlatformLinux()
```

[Разбор связанной реализации](symbols-0945.md#sym-944692)

<a id="sym-944729"></a>

## FDesktopPlatformLinux::~FDesktopPlatformLinux

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 37 · prototype

```
FDesktopPlatformLinux::~FDesktopPlatformLinux()
```

[Разбор связанной реализации](symbols-0945.md#sym-944693)

<a id="sym-944730"></a>

## FDesktopPlatformLinux::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 40 · prototype

```
FString FDesktopPlatformLinux::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944712)

<a id="sym-944731"></a>

## FDesktopPlatformLinux::FileDialogShared

Source/Developer/DesktopPlatform/Private/Linux/DesktopPlatformLinux.h, строка 43 · prototype

```
bool FDesktopPlatformLinux::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944699)

<a id="sym-944732"></a>

## FLockFile::TryReadAndClear

Source/Developer/DesktopPlatform/Private/LockFile.cpp, строка 29 · function

```
bool FLockFile::TryReadAndClear(const TCHAR * FileName,FString & OutContents)
```

AST с фрагментами · строки 29–112

```
31 Вызывает OutContents.Reset()
32 Ветка препроцессора — #if PLATFORM_WINDOWS
33   Объявляет — uint32 Access = GENERIC_READ | DELETE;
34   Объявляет — uint32 WinFlags = 0;
35   Объявляет — uint32 Disposition = OPEN_EXISTING;
37   Объявляет — TStringBuilder<MAX_PATH> FullFileNameBuilder;
38   Вызывает FPathViews::ToAbsolutePath(FStringView(FileName), FullFileNameBuilder)
39   Перебор — for (TCHAR& Char : MakeArrayView(FullFileNameBuilder))
41     Если (Char == TEXT('/'))
43       Записывает в Char значение TEXT('\\')
46   Если (FullFileNameBuilder.Len() >= MAX_PATH)
48     Вызывает FullFileNameBuilder.Prepend(TEXTVIEW("\\\\?\\"))
50   Объявляет — HANDLE Handle = CreateFileW(*FullFileNameBuilder, Access, WinFlags, NULL, Disposition, FILE_ATTRIBUTE_NORMAL, NULL);
51   Если (Handle != INVALID_HANDLE_VALUE)
53     Операция — ON_SCOPE_EXIT { CloseHandle(Handle); }
54     Объявляет — LARGE_INTEGER LI;
55     Если (GetFileSizeEx(Handle, &LI))
57       Вызывает checkf(LI.QuadPart == LI.u.LowPart, TEXT("File exceeds supported 2GB limit."))
58       Объявляет — int32 FileSize32 = LI.u.LowPart;
59       Объявляет — FUniqueBuffer FileBytes = FUniqueBuffer::Alloc(FileSize32);
60       Объявляет — DWORD ReadBytes = 0;
61       Если (ReadFile(Handle, FileBytes.GetData(), FileSize32, &ReadBytes, NULL) && (ReadBytes == FileSize32))
63         Вызывает FFileHelper::BufferToString(OutContents, reinterpret_cast<const uint8*>(FileBytes.GetData()), FileSize32)
65         Объявляет — FILE_DISPOSITION_INFO DispositionInfo { 1 };
66         Вызывает SetFileInformationByHandle(Handle, FileDispositionInfo, &DispositionInfo, sizeof(DispositionInfo))
67         Возвращает true
71   Возвращает false
72   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
73     Объявляет — TAnsiStringBuilder<256> FilePath;
74     Операция — FilePath << FileName
75     Объявляет — int32 Fd = open(FilePath.ToString(), O_RDONLY);
76     Если (Fd < 0)
78       Возвращает false
81     Объявляет — int32 LockRet = flock(Fd, LOCK_EX | LOCK_NB);
82     Если (LockRet < 0)
84       Вызывает close(Fd)
85       Возвращает false
88     Операция — ON_SCOPE_EXIT { flock(Fd, LOCK_UN)
91     Вызывает close(Fd)
92     Фрагмент с неоднозначным синтаксисом — }
92     Операция — ;
94     Объявляет — struct stat Stat;
95     Вызывает fstat(Fd, &Stat)
96     Объявляет — uint64 FileSize = uint64(Stat.st_size);
98     Объявляет — bool bSuccess = false;
99     Объявляет — FUniqueBuffer FileBytes = FUniqueBuffer::Alloc(FileSize);
100     Если (read(Fd, FileBytes.GetData(), FileSize) == FileSize)
102       Вызывает FFileHelper::BufferToString(OutContents, reinterpret_cast<const uint8*>(FileBytes.GetData()), FileSize)
105     Вызывает unlink(FilePath.ToString())
107     Возвращает true
108     Ветка препроцессора — #else
109       Вызывает unimplemented()
110       Возвращает false
```

<a id="sym-944733"></a>

## FMacScopedSystemModalMode::FMacScopedSystemModalMode

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 21 · function

```
FMacScopedSystemModalMode::FMacScopedSystemModalMode()
```

Передаёт управление MacApplication->SystemModalMode с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает MacApplication->SystemModalMode(true)
```

<a id="sym-944734"></a>

## FMacScopedSystemModalMode::~FMacScopedSystemModalMode

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 26 · function

```
FMacScopedSystemModalMode::~FMacScopedSystemModalMode()
```

Передаёт управление MacApplication->SystemModalMode с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает MacApplication->SystemModalMode(false)
```

<a id="sym-944735"></a>

## FCocoaScopeContext::FCocoaScopeContext

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 37 · function

```
FCocoaScopeContext::FCocoaScopeContext(void)
```

AST с фрагментами · строки 37–41

```
39 Операция — SCOPED_AUTORELEASE_POOL
40 Операция — PreviousContext
```

<a id="sym-944736"></a>

## FCocoaScopeContext::~FCocoaScopeContext

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 43 · function

```
FCocoaScopeContext::~FCocoaScopeContext(void)
```

AST с фрагментами · строки 43–58

```
45 Операция — SCOPED_AUTORELEASE_POOL
46 Объявляет — NSOpenGLContext* NewContext = [NSOpenGLContext currentContext];
47 Если (PreviousContext != NewContext)
49   Если (PreviousContext)
51     Фрагмент с неоднозначным синтаксисом — [PreviousContext makeCurrentContext]
51     Операция — ;
53   Иначе
55     Фрагмент с неоднозначным синтаксисом — [NSOpenGLContext clearCurrentContext]
55     Операция — ;
```

<a id="sym-944737"></a>

## check

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 113 · prototype

```
check(array)
```

Реализация для этой записи пока не установлена.

<a id="sym-944738"></a>

## FDesktopPlatformMac::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 254 · function

```
@end bool FDesktopPlatformMac::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 254–258

```
256 Объявляет — int32 DummyIdx = 0;
257 Возвращает FileDialogShared(false, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, DummyIdx)
```

<a id="sym-944739"></a>

## FDesktopPlatformMac::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 260 · function

```
bool FDesktopPlatformMac::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Возвращает результат FileDialogShared с аргументами false, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, OutFilterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FileDialogShared(false, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, OutFilterIndex)
```

<a id="sym-944740"></a>

## FDesktopPlatformMac::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 265 · function

```
bool FDesktopPlatformMac::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 265–269

```
267 Объявляет — int32 DummyIdx = 0;
268 Возвращает FileDialogShared(true, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, DummyIdx)
```

<a id="sym-944741"></a>

## FDesktopPlatformMac::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 271 · function

```
bool FDesktopPlatformMac::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

AST с фрагментами · строки 271–320

```
273 Вызывает MacApplication->SetCapture( NULL )
275 Объявляет — bool bSuccess = false;
277 Объявляет — FMacScopedSystemModalMode SystemModalScope;
278 Записывает в bSuccess значение MainThreadReturn(^{ SCOPED_AUTORELEASE_POOL; FCocoaScopeContext ContextGuard; NSOpenPanel* Panel = [NSOpenPanel openPanel]; [Panel setCanChooseFiles: false]; [Panel setCanChooseDirectories: true]; [Panel setAllowsMultipleSelection: false]; [Panel setCanCreateDirectories: true]; CFStringRef Title = FPlatformString::TCHARToCFString(*DialogTitle); [Panel setTitle: (NSString*)Title]; CFRelease(Title); CFStringRef DefaultPathCFString = FPlatformString::TCHARToCFString(*DefaultPath); NSURL* DefaultPathURL = [NSURL fileURLWithPath: (NSString*)DefaultPathCFString]; [Panel setDirectoryURL: DefaultPathURL]; CFRelease(DefaultPathCFString); bool bResult = false; NSInteger Result = [Panel runModal]; if (Result == NSModalResponseOK) { NSURL *FolderURL = [[Panel URLs] objectAtIndex: 0]; TCHAR FolderPath[MAC_MAX_PATH]; FPlatformString::CFStringToTCHAR((CFStringRef)[FolderURL path], FolderPath); OutFolderName = FolderPath; FPaths::NormalizeFilename(OutFolderName); bResult = true; } [Panel close]; return bResult; })
317 Вызывает MacApplication->ResetModifierKeys()
319 Возвращает bSuccess
```

<a id="sym-944742"></a>

## FDesktopPlatformMac::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 322 · function

```
bool FDesktopPlatformMac::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

AST с фрагментами · строки 322–376

```
324 Вызывает MacApplication->SetCapture( NULL )
326 Объявляет — bool bSuccess = false;
328 Объявляет — FMacScopedSystemModalMode SystemModalScope;
329 Записывает в bSuccess значение MainThreadReturn(^{ SCOPED_AUTORELEASE_POOL; FCocoaScopeContext ContextGuard; NSFontPanel* Panel = [NSFontPanel sharedFontPanel]; [Panel setFloatingPanel: false]; [[Panel standardWindowButton: NSWindowCloseButton] setEnabled: false]; FFontDialogAccessoryView* AccessoryView = [[FFontDialogAccessoryView alloc] initWithFrame: NSMakeRect(0.0, 0.0, 190.0, 80.0)]; [Panel setAccessoryView: AccessoryView]; [NSApp runModalForWindow: Panel]; [Panel close]; bool bResult = [AccessoryView result]; [Panel setAccessoryView: NULL]; [AccessoryView release]; [[Panel standardWindowButton: NSWindowCloseButton] setEnabled: true]; if( bResult ) { NSFont* Font = [Panel panelConvertFont: [NSFont userFontOfSize: 0]]; TCHAR FontName[MAC_MAX_PATH]; FPlatformString::CFStringToTCHAR((CFStringRef)[Font fontName], FontName); OutFontName = FontName; OutHeight = (float)[Font pointSize]; auto FontFlags = EFontImportFlags::None; if( [Font underlineThickness] >= 1.0 ) { FontFlags |= EFontImportFlags::EnableUnderline; } OutFlags = FontFlags; } return bResult; })
373 Вызывает MacApplication->ResetModifierKeys()
375 Возвращает bSuccess
```

<a id="sym-944743"></a>

## FDesktopPlatformMac::FileDialogShared

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 378 · function

```
bool FDesktopPlatformMac::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Текст тела в диапазоне Ctags · строки 378–506

```
380 Строка реализации — MacApplication->SetCapture( NULL );
382 Строка реализации — bool bSuccess = false;
384 Строка реализации — FMacScopedSystemModalMode SystemModalScope;
385 Строка реализации — bSuccess = MainThreadReturn(^{
386 Строка реализации — SCOPED_AUTORELEASE_POOL;
387 Строка реализации — FCocoaScopeContext ContextGuard;
389 Строка реализации — NSSavePanel* Panel = bSave ? [NSSavePanel savePanel] : [NSOpenPanel openPanel];
391 Условие в исходнике — if (!bSave)
393 Строка реализации — NSOpenPanel* OpenPanel = (NSOpenPanel*)Panel;
394 Строка реализации — [OpenPanel setCanChooseFiles: true];
395 Строка реализации — [OpenPanel setCanChooseDirectories: false];
396 Строка реализации — [OpenPanel setAllowsMultipleSelection: (Flags & EFileDialogFlags::Multiple) != 0];
399 Строка реализации — [Panel setCanCreateDirectories: bSave];
401 Строка реализации — CFStringRef Title = FPlatformString::TCHARToCFString(*DialogTitle);
402 Строка реализации — [Panel setTitle: (NSString*)Title];
403 Строка реализации — CFRelease(Title);
405 Строка реализации — CFStringRef DefaultPathCFString = FPlatformString::TCHARToCFString(*DefaultPath);
406 Строка реализации — NSURL* DefaultPathURL = [NSURL fileURLWithPath: (NSString*)DefaultPathCFString];
408 Условие в исходнике — if(bSave)
412 Строка реализации — NSNumber* isDirectoryKey;
413 Условие в исходнике — if([DefaultPathURL getResourceValue:&isDirectoryKey forKey:NSURLIsDirectoryKey error:nil] == NO || [isDirectoryKey boolValue] == NO)
415 Строка реализации — DefaultPathURL = [DefaultPathURL URLByDeletingLastPathComponent];
419 Строка реализации — [Panel setDirectoryURL: DefaultPathURL];
420 Строка реализации — CFRelease(DefaultPathCFString);
422 Строка реализации — CFStringRef FileNameCFString = FPlatformString::TCHARToCFString(*DefaultFile);
423 Строка реализации — [Panel setNameFieldStringValue: (NSString*)FileNameCFString];
424 Строка реализации — CFRelease(FileNameCFString);
426 Строка реализации — FFileDialogAccessoryView* AccessoryView = [[FFileDialogAccessoryView alloc] initWithFrame: NSMakeRect( 0.0, 0.0, 250.0, 85.0 ) dialogPanel: Panel];
427 Строка реализации — [Panel setAccessoryView: AccessoryView];
429 Строка реализации — TArray<FString> FileTypesArray;
430 Строка реализации — int32 NumFileTypes = FileTypes.ParseIntoArray(FileTypesArray, TEXT("|"), true);
432 Строка реализации — NSMutableArray* AllowedFileTypes = [NSMutableArray arrayWithCapacity: NumFileTypes];
434 Условие в исходнике — if( NumFileTypes > 0 )
436 Цикл — for( int32 Index = 0; Index < NumFileTypes; ++Index )
438 Строка реализации — CFStringRef Type = FPlatformString::TCHARToCFString(*FileTypesArray[Index]);
439 Строка реализации — [AllowedFileTypes addObject: (NSString*)Type];
440 Строка реализации — CFRelease(Type);
444 Условие в исходнике — if(AllowedFileTypes != nil)
446 Условие в исходнике — if ([AllowedFileTypes count] == 1)
449 Строка реализации — [AllowedFileTypes addObject:AllowedFileTypes[0]];
452 Строка реализации — [AccessoryView AddAllowedFileTypes:AllowedFileTypes];
455 Строка реализации — bool bOkPressed = false;
456 Строка реализации — NSWindow* FocusWindow = [[NSApplication sharedApplication] keyWindow];
458 Строка реализации — NSInteger Result = [Panel runModal];
459 Строка реализации — [AccessoryView release];
461 Условие в исходнике — if (Result == NSModalResponseOK)
463 Условие в исходнике — if (bSave)
465 Строка реализации — TCHAR FilePath[MAC_MAX_PATH];
466 Строка реализации — FPlatformString::CFStringToTCHAR((CFStringRef)[[Panel URL] path], FilePath);
467 Строка реализации — new(OutFilenames) FString(FilePath);
469 Альтернативная ветвь — else
471 Строка реализации — NSOpenPanel* OpenPanel = (NSOpenPanel*)Panel;
472 Цикл — for (NSURL *FileURL in [OpenPanel URLs])
474 Строка реализации — TCHAR FilePath[MAC_MAX_PATH];
475 Строка реализации — FPlatformString::CFStringToTCHAR((CFStringRef)[FileURL path], FilePath);
476 Строка реализации — new(OutFilenames) FString(FilePath);
478 Строка реализации — OutFilterIndex = [AccessoryView SelectedExtension];
482 Цикл — for (auto OutFilenameIt = OutFilenames.CreateIterator(); OutFilenameIt; ++OutFilenameIt)
484 Строка реализации — FString& OutFilename = *OutFilenameIt;
485 Строка реализации — OutFilename = IFileManager::Get().ConvertToRelativePath(*OutFilename);
486 Строка реализации — FPaths::NormalizeFilename(OutFilename);
489 Строка реализации — bOkPressed = true;
492 Строка реализации — [Panel close];
494 Условие в исходнике — if(FocusWindow)
496 Строка реализации — [FocusWindow makeKeyWindow];
499 Возвращает — return bOkPressed;
500 Строка реализации — });
503 Строка реализации — MacApplication->ResetModifierKeys();
505 Возвращает — return bSuccess;
```

<a id="sym-944744"></a>

## FDesktopPlatformMac::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 508 · function

```
bool FDesktopPlatformMac::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

AST · строки 508–523

```
510 Объявляет — bool bRes = false;
511 Если (IsValidRootDirectory(RootDir))
513   Объявляет — FConfigFile ConfigFile;
514   Объявляет — FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / FString(TEXT("UnrealEngine")) / FString(TEXT("Install.ini"));
515   Вызывает ConfigFile.Read(ConfigPath)
517   Записывает в OutIdentifier значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensInBraces)
518   Вызывает ConfigFile.AddToSection(TEXT("Installations"), *OutIdentifier, RootDir)
520   Вызывает ConfigFile.Write(ConfigPath)
522 Возвращает bRes
```

<a id="sym-944745"></a>

## FDesktopPlatformMac::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 525 · function

```
void FDesktopPlatformMac::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

AST с фрагментами · строки 525–603

```
527 Операция — SCOPED_AUTORELEASE_POOL
528 Вызывает EnumerateLauncherEngineInstallations(OutInstallations)
531 Объявляет — FString UProjectPath = FString(FPlatformProcess::ApplicationSettingsDir()) / "Unreal.uproject";
532 Объявляет — FArchive* File = IFileManager::Get().CreateFileWriter(*UProjectPath, FILEWRITE_EvenIfReadOnly);
533 Если (File)
535   Вызывает File->Close()
536   Операция — delete File
538 Иначе
540   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *UProjectPath, TEXT("Error"))
543 Объявляет — FConfigFile ConfigFile;
544 Объявляет — FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / FString(TEXT("UnrealEngine")) / FString(TEXT("Install.ini"));
545 Вызывает ConfigFile.Read(ConfigPath)
547 Объявляет — const FConfigSection *Section = ConfigFile.FindOrAddConfigSection(TEXT("Installations"));
549 Объявляет — TArray<FName> KeysToRemove;
550 Перебор — for (const TPair<FName, FConfigValue>& It : *Section)
552   Объявляет — const FString& EngineDir = It.Value.GetValue();
553   Если (EngineDir.Contains("Unreal Engine.app/Contents/") || EngineDir.Contains("Epic Games Launcher.app/Contents/") || EngineDir.Contains("/Users/Shared/UnrealEngine/Launcher") || !IFileManager::Get().DirectoryExists(*EngineDir))
555     Вызывает KeysToRemove.Add(It.Key)
558 Перебор — for (FName Key : KeysToRemove)
560   Вызывает ConfigFile.RemoveKeyFromSection(TEXT("Installations"), Key)
563 Объявляет — CFArrayRef AllApps = LSCopyApplicationURLsForURL((__bridge CFURLRef)[NSURL fileURLWithPath:UProjectPath.GetNSString()], kLSRolesAll);
564 Если (AllApps)
566   Объявляет — const CFIndex AppsCount = CFArrayGetCount(AllApps);
567   Цикл — for (CFIndex Index = 0; Index < AppsCount; ++Index)
569     Объявляет — NSURL* AppURL = (NSURL*)CFArrayGetValueAtIndex(AllApps, Index);
570     Объявляет — NSBundle* AppBundle = [NSBundle bundleWithURL:AppURL];
571     Объявляет — FString EngineDir = FString([[AppBundle bundlePath] stringByDeletingLastPathComponent]);
572     Если (([[AppBundle bundleIdentifier] isEqualToString:@"com.epicgames.UnrealEditor"] || [[AppBundle bundleIdentifier] isEqualToString:@"com.epicgames.UnrealEditorServices"]) && EngineDir.RemoveFromEnd(TEXT("/Engine/Binaries/Mac")) && !EngineDir.Contains("Unreal Engine.app/Contents/") && !EngineDir.Contains("Epic Games Launcher.app/Contents/") && !EngineDir.Contains("/Users/Shared/UnrealEngine/Launcher"))
575       Объявляет — FString EngineId;
576       Объявляет — const FName* Key = Section->FindKey(EngineDir);
577       Если (Key)
579         Объявляет — FGuid IdGuid;
580         Вызывает FGuid::Parse(Key->ToString(), IdGuid)
581         Записывает в EngineId значение IdGuid.ToString(EGuidFormats::DigitsWithHyphensInBraces)
581         Операция — ;
583       Иначе
585         Если (!OutInstallations.FindKey(EngineDir))
587           Записывает в EngineId значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensInBraces)
588           Вызывает ConfigFile.AddToSection(TEXT("Installations"), *EngineId, EngineDir)
591       Если (!EngineId.IsEmpty() && !OutInstallations.Find(EngineId))
593         Вызывает OutInstallations.Add(EngineId, EngineDir)
598   Вызывает ConfigFile.Write(ConfigPath)
599   Вызывает CFRelease(AllApps)
602 Вызывает IFileManager::Get().Delete(*UProjectPath)
```

<a id="sym-944746"></a>

## FDesktopPlatformMac::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 605 · function

```
bool FDesktopPlatformMac::VerifyFileAssociations()
```

AST с фрагментами · строки 605–622

```
607 Объявляет — CFURLRef GlobalDefaultAppURL = NULL;
608 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OSStatus Status = LSGetApplicationForInfo(kLSUnknownType, kLSUnknownCreator, CFSTR("uproject"), kLSRolesAll, NULL, &GlobalDefaultAppURL);
610 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Status == noErr)
613 Объявляет — NSBundle* GlobalDefaultAppBundle = [NSBundle bundleWithURL:(__bridge NSURL*)GlobalDefaultAppURL]; CFRelease(GlobalDefaultAppURL);
616 Если ([[GlobalDefaultAppBundle bundleIdentifier] isEqualToString:@"com.epicgames.UnrealEditorServices"])
618   Возвращает true
621 Возвращает false
```

<a id="sym-944747"></a>

## FDesktopPlatformMac::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 624 · function

```
bool FDesktopPlatformMac::UpdateFileAssociations()
```

AST · строки 624–628

```
626 Объявляет — OSStatus Status = LSSetDefaultRoleHandlerForContentType(CFSTR("com.epicgames.uproject"), kLSRolesAll, CFSTR("com.epicgames.UnrealEditorServices"));
627 Возвращает Status == noErr
```

<a id="sym-944748"></a>

## FDesktopPlatformMac::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 630 · function

```
bool FDesktopPlatformMac::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

AST · строки 630–644

```
632 Записывает в OutExitCode значение 1
635 Объявляет — FString UnrealBuildToolPath = GetUnrealBuildToolExecutableFilename(RootDir);
636 Если (IFileManager::Get().FileSize(*UnrealBuildToolPath) < 0)
638   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Couldn't find UnrealBuildTool at '%s'"), *UnrealBuildToolPath)
639   Возвращает false
643 Возвращает FFeedbackContextMarkup::PipeProcessOutput(Description, UnrealBuildToolPath, Arguments, Warn, &OutExitCode) && OutExitCode == 0
```

<a id="sym-944749"></a>

## FDesktopPlatformMac::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 646 · function

```
FFeedbackContext * FDesktopPlatformMac::GetNativeFeedbackContext()
```

AST · строки 646–650

```
648 Объявляет — static FMacNativeFeedbackContext Warn;
649 Возвращает &Warn
```

<a id="sym-944750"></a>

## FDesktopPlatformMac::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 652 · function

```
FString FDesktopPlatformMac::GetUserTempPath()
```

AST · строки 652–655

```
654 Возвращает FString(FPlatformProcess::UserTempDir())
```

<a id="sym-944751"></a>

## FDesktopPlatformMac::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.cpp, строка 657 · function

```
FString FDesktopPlatformMac::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

AST · строки 657–660

```
659 Возвращает FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Binaries/DotNET/OidcToken/osx-x64/OidcToken"))
```

<a id="sym-944752"></a>

## FDesktopPlatformMac::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 11 · prototype

```
bool FDesktopPlatformMac::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

Комментарий исходника

```
IDesktopPlatform Implementation
```

<a id="sym-944753"></a>

## FDesktopPlatformMac::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 12 · prototype

```
bool FDesktopPlatformMac::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944739)

<a id="sym-944754"></a>

## FDesktopPlatformMac::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 13 · prototype

```
bool FDesktopPlatformMac::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944740)

<a id="sym-944755"></a>

## FDesktopPlatformMac::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 14 · prototype

```
bool FDesktopPlatformMac::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944741)

<a id="sym-944756"></a>

## FDesktopPlatformMac::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 15 · prototype

```
bool FDesktopPlatformMac::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

[Разбор связанной реализации](symbols-0945.md#sym-944742)

<a id="sym-944757"></a>

## FDesktopPlatformMac::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 17 · prototype

```
bool FDesktopPlatformMac::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944744)

<a id="sym-944758"></a>

## FDesktopPlatformMac::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 18 · prototype

```
void FDesktopPlatformMac::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944745)

<a id="sym-944759"></a>

## FDesktopPlatformMac::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 20 · prototype

```
bool FDesktopPlatformMac::VerifyFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944746)

<a id="sym-944760"></a>

## FDesktopPlatformMac::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 21 · prototype

```
bool FDesktopPlatformMac::UpdateFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944747)

<a id="sym-944761"></a>

## FDesktopPlatformMac::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 24 · prototype

```
bool FDesktopPlatformMac::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

[Разбор связанной реализации](symbols-0945.md#sym-944748)

<a id="sym-944762"></a>

## FDesktopPlatformMac::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 26 · prototype

```
FFeedbackContext * FDesktopPlatformMac::GetNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944749)

<a id="sym-944763"></a>

## FDesktopPlatformMac::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 28 · prototype

```
FString FDesktopPlatformMac::GetUserTempPath()
```

[Разбор связанной реализации](symbols-0945.md#sym-944750)

<a id="sym-944764"></a>

## FDesktopPlatformMac::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 31 · prototype

```
FString FDesktopPlatformMac::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944751)

<a id="sym-944765"></a>

## FDesktopPlatformMac::FileDialogShared

Source/Developer/DesktopPlatform/Private/Mac/DesktopPlatformMac.h, строка 34 · prototype

```
bool FDesktopPlatformMac::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944743)

<a id="sym-944766"></a>

## FMacNativeFeedbackContext::FMacNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 264 · function

```
@end FMacNativeFeedbackContext::FMacNativeFeedbackContext()
```

AST с фрагментами · строки 264–276

```
265 Инициализирует — : FFeedbackContext() , WindowController(nil) , Context( NULL ) , OutstandingTasks(0) , SlowTaskCount( 0 ) , bShowingConsoleForSlowTask( false )
272 Вызывает MainThreadCall(^{ WindowController = [[FMacNativeFeedbackContextWindowController alloc] init]; }, true, UnrealNilEventMode)
275 Вызывает SetDefaultTextColor()
```

<a id="sym-944767"></a>

## FMacNativeFeedbackContext::~FMacNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 278 · function

```
FMacNativeFeedbackContext::~FMacNativeFeedbackContext()
```

AST с фрагментами · строки 278–288

```
280 Тело цикла — do
282   Вызывает FPlatformApplicationMisc::PumpMessages( true )
280 Условие продолжения — (OutstandingTasks)
285 Вызывает MainThreadCall(^{ [WindowController release]; }, true, UnrealNilEventMode)
```

<a id="sym-944768"></a>

## FMacNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 290 · function

```
void FMacNativeFeedbackContext::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-944769"></a>

## FMacNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 295 · function

```
void FMacNativeFeedbackContext::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 295–299

```
297 Вызывает FFeedbackContext::Serialize(Data, Verbosity, Category, Time)
298 Вызывает SerializeToWindow(Data, Verbosity, Category, Time)
```

<a id="sym-944770"></a>

## FMacNativeFeedbackContext::SerializeRecord

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 301 · function

```
void FMacNativeFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 301–308

```
303 Вызывает FFeedbackContext::SerializeRecord(Record)
305 Объявляет — TStringBuilder<512> Text;
306 Вызывает Record.FormatMessageTo(Text)
307 Вызывает SerializeToWindow(*Text, Record.GetVerbosity(), Record.GetCategory(), -1.0)
```

<a id="sym-944771"></a>

## FMacNativeFeedbackContext::SerializeToWindow

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 310 · function

```
void FMacNativeFeedbackContext::SerializeToWindow(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST с фрагментами · строки 310–409

```
312 Если (WindowController && bShowingConsoleForSlowTask)
314   Объявляет — FScopeLock ScopeLock(&CriticalSection);
316   Объявляет — static bool Entry=0;
317   Если ( !GIsCriticalError || Entry )
325     Если (Verbosity == ELogVerbosity::SetColor)
327       Если (FCString::Stricmp(Data, TEXT("")) == 0)
329         Вызывает SetDefaultTextColor()
331       Иначе
333         Операция — SCOPED_AUTORELEASE_POOL
336         Объявляет — TCHAR String[9];
337         Вызывает FMemory::Memset(String, 0, sizeof(TCHAR) * UE_ARRAY_COUNT(String))
338         Вызывает FCString::Strncpy(String, Data, UE_ARRAY_COUNT(String))
339         Цикл — for (TCHAR* S = String; *S; S++)
341           Обновляет *S операцией -= с '0'
344         Объявляет — NSMutableArray* Colors = [[NSMutableArray alloc] init]; NSMutableArray* AttributeKeys = [[NSMutableArray alloc] init];
348         Объявляет — CGFloat Intensity = String[3] ? 1.0 : 0.5;
349         Фрагмент с неоднозначным синтаксисом — [Colors addObject:[NSColor colorWithSRGBRed:(String[0] ? 1.0 * Intensity : 0.0) green:(String[1] ? 1.0 * Intensity : 0.0)
349         Операция — blue:(String[2] ? 1.0 * Intensity : 0.0)
349         Операция — alpha:1.0]];
352         Записывает в Intensity значение String[7] ? 1.0 : 0.5
353         Фрагмент с неоднозначным синтаксисом — [Colors addObject:[NSColor colorWithSRGBRed:(String[4] ? 1.0 * Intensity : 0.0) green:(String[5] ? 1.0 * Intensity : 0.0)
353         Операция — blue:(String[6] ? 1.0 * Intensity : 0.0)
353         Операция — alpha:1.0]];
355         Фрагмент с неоднозначным синтаксисом — [AttributeKeys addObject:NSForegroundColorAttributeName]; [AttributeKeys addObject:NSBackgroundColorAttributeName]
356         Операция — ;
358         Операция — OutstandingTasks++
359         Операция — MainThreadCall(^{ if( TextViewTextColor ) [TextViewTextColor release]
363         Операция — TextViewTextColor = [[NSDictionary alloc] initWithObjects:Colors forKeys:AttributeKeys];
365         Фрагмент с неоднозначным синтаксисом — [Colors release]; [AttributeKeys release]
366         Операция — ;
367         Операция — OutstandingTasks--
368       Фрагмент с неоднозначным синтаксисом — ,
368       Операция — false
371   Иначе
373     Операция — SCOPED_AUTORELEASE_POOL
375     Объявляет — TCHAR OutputString[MAX_SPRINTF]=TEXT("");
376     Вызывает FCString::Sprintf(OutputString,TEXT("%s%s"), *FOutputDeviceHelper::FormatLogLine(Verbosity, Category, Data, GPrintLogTimes, Time), LINE_TERMINATOR)
378     Объявляет — CFStringRef CocoaText = FPlatformString::TCHARToCFString(OutputString);
380     Операция — OutstandingTasks++
381     Вызывает MainThreadCall(^{ NSAttributedString *AttributedString = [[NSAttributedString alloc] initWithString:(NSString*)CocoaText attributes:TextViewTextColor]; [[WindowController->TextView textStorage] appendAttributedString:AttributedString]; [WindowController->TextView scrollRangeToVisible:NSMakeRange([[WindowController->TextView string] length], 0)]; [AttributedString release]; CFRelease(CocoaText); OutstandingTasks--; }, false)
390     Если (!MacApplication)
392       Вызывает FPlatformApplicationMisc::PumpMessages( true )
396 Иначе
398   Записывает в Entry значение 1
399   Защищённый блок — try
402     Вызывает SerializeToWindow(Data, Verbosity, Category, Time)
404     Обработчик исключения — catch( ... )
406   Записывает в Entry значение 0
```

<a id="sym-944772"></a>

## FMacNativeFeedbackContext::YesNof

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 411 · function

```
bool FMacNativeFeedbackContext::YesNof(const FText & Text)
```

Возвращает результат GWarn->YesNof с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает GWarn->YesNof(Text)
```

<a id="sym-944773"></a>

## FMacNativeFeedbackContext::ReceivedUserCancel

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 416 · function

```
bool FMacNativeFeedbackContext::ReceivedUserCancel()
```

AST с фрагментами · строки 416–424

```
418 Объявляет — bool bReceivedUserCancel = false;
419 Если (WindowController != NULL && bShowingConsoleForSlowTask && ![WindowController windowOpen]) { bReceivedUserCancel = true; }
423   Возвращает bReceivedUserCancel
```

<a id="sym-944774"></a>

## FMacNativeFeedbackContext::StartSlowTask

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 426 · function

```
void FMacNativeFeedbackContext::StartSlowTask(const FText & Task,bool bInShowCancelButton)
```

AST с фрагментами · строки 426–447

```
428 Вызывает FFeedbackContext::StartSlowTask(Task, bInShowCancelButton)
430 Если (WindowController != NULL && !bShowingConsoleForSlowTask)
432   Вызывает MainThreadCall(^{ [WindowController setTitleText:Task.ToString().GetNSString()]; [WindowController setStatusText:@"Progress:"]; [WindowController setShowCancelButton:bInShowCancelButton]; [WindowController setShowProgress:true]; [WindowController setProgress:0 total:1]; [WindowController setShowProgress:false]; SetDefaultTextColor(); [WindowController showWindow]; bShowingConsoleForSlowTask = true; })
```

<a id="sym-944775"></a>

## FMacNativeFeedbackContext::FinalizeSlowTask

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 449 · function

```
void FMacNativeFeedbackContext::FinalizeSlowTask()
```

AST с фрагментами · строки 449–463

```
451 Вызывает FFeedbackContext::FinalizeSlowTask()
453 Если (bShowingConsoleForSlowTask)
455   Вызывает MainThreadCall(^{ if(WindowController != NULL) { [WindowController hideWindow]; } bShowingConsoleForSlowTask = false; })
```

<a id="sym-944776"></a>

## FMacNativeFeedbackContext::ProgressReported

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 465 · function

```
void FMacNativeFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

AST с фрагментами · строки 465–475

```
467 Если (WindowController != NULL && bShowingConsoleForSlowTask)
469   Вызывает MainThreadCall(^{ [WindowController setStatusText:DisplayMessage.ToString().GetNSString()]; [WindowController setShowProgress:true]; [WindowController setProgress:TotalProgressInterp total:1]; })
```

<a id="sym-944777"></a>

## FMacNativeFeedbackContext::GetContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 477 · function

```
FContextSupplier * FMacNativeFeedbackContext::GetContext() const
```

AST · строки 477–480

```
479 Возвращает Context
```

<a id="sym-944778"></a>

## FMacNativeFeedbackContext::SetContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 482 · function

```
void FMacNativeFeedbackContext::SetContext(FContextSupplier * InSupplier)
```

Выполняет присваивание Context из InSupplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 482–485

```
484 Записывает в Context значение InSupplier
```

<a id="sym-944779"></a>

## FMacNativeFeedbackContext::SetDefaultTextColor

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.cpp, строка 487 · function

```
void FMacNativeFeedbackContext::SetDefaultTextColor()
```

AST с фрагментами · строки 487–512

```
489 Операция — SCOPED_AUTORELEASE_POOL
490 Объявляет — FScopeLock ScopeLock( &CriticalSection );
492 Объявляет — NSMutableArray* Colors = [[NSMutableArray alloc] init]; NSMutableArray* AttributeKeys = [[NSMutableArray alloc] init]; [Colors addObject:[NSColor grayColor]]; [Colors addObject:[NSColor blackColor]]; [AttributeKeys addObject:NSForegroundColorAttributeName]; [AttributeKeys addObject:NSBackgroundColorAttributeName]; OutstandingTasks++;
502 Операция — MainThreadCall(^{ if( TextViewTextColor ) [TextViewTextColor release]
506 Операция — TextViewTextColor = [[NSDictionary alloc] initWithObjects:Colors forKeys:AttributeKeys];
508 Фрагмент с неоднозначным синтаксисом — [Colors release]; [AttributeKeys release]
509 Операция — ;
510 Операция — OutstandingTasks--
```

<a id="sym-944780"></a>

## FMacNativeFeedbackContext::FMacNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 40 · prototype

```
FMacNativeFeedbackContext::FMacNativeFeedbackContext()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-944781"></a>

## FMacNativeFeedbackContext::~FMacNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 41 · prototype

```
FMacNativeFeedbackContext::~FMacNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944767)

<a id="sym-944782"></a>

## FMacNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 43 · prototype

```
void FMacNativeFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-0945.md#sym-944768)

<a id="sym-944783"></a>

## FMacNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 44 · prototype

```
void FMacNativeFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-0945.md#sym-944769)

<a id="sym-944784"></a>

## FMacNativeFeedbackContext::SerializeRecord

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 45 · prototype

```
void FMacNativeFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-0945.md#sym-944770)

<a id="sym-944785"></a>

## FMacNativeFeedbackContext::YesNof

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 47 · prototype

```
bool FMacNativeFeedbackContext::YesNof(const FText & Text)
```

[Разбор связанной реализации](symbols-0945.md#sym-944772)

<a id="sym-944786"></a>

## FMacNativeFeedbackContext::ReceivedUserCancel

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 49 · prototype

```
bool FMacNativeFeedbackContext::ReceivedUserCancel()
```

[Разбор связанной реализации](symbols-0945.md#sym-944773)

<a id="sym-944787"></a>

## FMacNativeFeedbackContext::StartSlowTask

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 51 · prototype

```
void FMacNativeFeedbackContext::StartSlowTask(const FText & Task,bool bShowCancelButton=false)
```

[Разбор связанной реализации](symbols-0945.md#sym-944774)

<a id="sym-944788"></a>

## FMacNativeFeedbackContext::FinalizeSlowTask

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 52 · prototype

```
void FMacNativeFeedbackContext::FinalizeSlowTask()
```

[Разбор связанной реализации](symbols-0945.md#sym-944775)

<a id="sym-944789"></a>

## FMacNativeFeedbackContext::ProgressReported

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 53 · prototype

```
void FMacNativeFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

[Разбор связанной реализации](symbols-0945.md#sym-944776)

<a id="sym-944790"></a>

## FMacNativeFeedbackContext::GetContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 55 · prototype

```
FContextSupplier * FMacNativeFeedbackContext::GetContext() const
```

[Разбор связанной реализации](symbols-0945.md#sym-944777)

<a id="sym-944791"></a>

## FMacNativeFeedbackContext::SetContext

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 56 · prototype

```
void FMacNativeFeedbackContext::SetContext(FContextSupplier * InContext)
```

[Разбор связанной реализации](symbols-0945.md#sym-944778)

<a id="sym-944792"></a>

## FMacNativeFeedbackContext::SerializeToWindow

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 59 · prototype

```
void FMacNativeFeedbackContext::SerializeToWindow(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-0945.md#sym-944771)

<a id="sym-944793"></a>

## FMacNativeFeedbackContext::SetDefaultTextColor

Source/Developer/DesktopPlatform/Private/Mac/MacNativeFeedbackContext.h, строка 61 · prototype

```
void FMacNativeFeedbackContext::SetDefaultTextColor()
```

[Разбор связанной реализации](symbols-0945.md#sym-944779)

<a id="sym-944794"></a>

## FMultiPlatformTargetReceiptBuildWorkers::FMultiPlatformTargetReceiptBuildWorkers

Source/Developer/DesktopPlatform/Private/MultiPlatformTargetReceiptBuildWorkers.cpp, строка 8 · function

```
FMultiPlatformTargetReceiptBuildWorkers::FMultiPlatformTargetReceiptBuildWorkers(FStringView TargetReceiptFilePath)
```

AST · строки 8–22

```
10 Объявляет — FString PathString(TargetReceiptFilePath);
11 Если (PathString.Contains(TEXT("$(Platform)")))
13   Записывает в bAllPlatformsInitialized значение true
14   Вызывает PlatformSpecificWorkerFactories[SupportedPlatform_Win64].EmplaceUnchecked(PathString.Replace(TEXT("$(Platform)"), TEXT("Win64")))
15   Вызывает PlatformSpecificWorkerFactories[SupportedPlatform_Mac].EmplaceUnchecked(PathString.Replace(TEXT("$(Platform)"), TEXT("Mac")))
16   Вызывает PlatformSpecificWorkerFactories[SupportedPlatform_Linux].EmplaceUnchecked(PathString.Replace(TEXT("$(Platform)"), TEXT("Linux")))
18 Иначе
20   Вызывает PlatformSpecificWorkerFactories[0].EmplaceUnchecked(PathString)
```

<a id="sym-944795"></a>

## FMultiPlatformTargetReceiptBuildWorkers::~FMultiPlatformTargetReceiptBuildWorkers

Source/Developer/DesktopPlatform/Private/MultiPlatformTargetReceiptBuildWorkers.cpp, строка 24 · function

```
FMultiPlatformTargetReceiptBuildWorkers::~FMultiPlatformTargetReceiptBuildWorkers()
```

AST · строки 24–36

```
26 Если (bAllPlatformsInitialized)
28   Вызывает PlatformSpecificWorkerFactories[SupportedPlatform_Win64].DestroyUnchecked()
29   Вызывает PlatformSpecificWorkerFactories[SupportedPlatform_Mac].DestroyUnchecked()
30   Вызывает PlatformSpecificWorkerFactories[SupportedPlatform_Linux].DestroyUnchecked()
32 Иначе
34   Вызывает PlatformSpecificWorkerFactories[0].DestroyUnchecked()
```

<a id="sym-944796"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDesktopPlatformNull,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-944797"></a>

## FDesktopPlatformNull::FDesktopPlatformNull

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 28 · function

```
FDesktopPlatformNull::FDesktopPlatformNull()
```

AST · строки 28–31

```
29 Инициализирует — : FDesktopPlatformBase()
30 Пустое тело функции.
```

<a id="sym-944798"></a>

## FDesktopPlatformNull::~FDesktopPlatformNull

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 33 · function

```
FDesktopPlatformNull::~FDesktopPlatformNull()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-944799"></a>

## FDesktopPlatformNull::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 37 · function

```
bool FDesktopPlatformNull::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

AST · строки 37–52

```
39 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
41   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
44 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
46 Если (FileDialog)
48   Возвращает FileDialog->OpenFileDialog(ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, OutFilterIndex)
51 Возвращает false
```

<a id="sym-944800"></a>

## FDesktopPlatformNull::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 54 · function

```
bool FDesktopPlatformNull::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 54–69

```
56 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
58   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
61 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
63 Если (FileDialog)
65   Возвращает FileDialog->OpenFileDialog(ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames)
68 Возвращает false
```

<a id="sym-944801"></a>

## FDesktopPlatformNull::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 71 · function

```
bool FDesktopPlatformNull::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 71–86

```
73 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
75   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
78 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
80 Если (FileDialog)
82   Возвращает FileDialog->SaveFileDialog(ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames)
85 Возвращает false
```

<a id="sym-944802"></a>

## FDesktopPlatformNull::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 88 · function

```
bool FDesktopPlatformNull::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

AST · строки 88–103

```
90 Если (!FModuleManager::Get().IsModuleLoaded("SlateFileDialogs"))
92   Вызывает FModuleManager::Get().LoadModule("SlateFileDialogs")
95 Объявляет — ISlateFileDialogsModule *FileDialog = FModuleManager::GetModulePtr<ISlateFileDialogsModule>("SlateFileDialogs");
97 Если (FileDialog)
99   Возвращает FileDialog->OpenDirectoryDialog(ParentWindowHandle, DialogTitle, DefaultPath, OutFolderName)
102 Возвращает false
```

<a id="sym-944803"></a>

## FDesktopPlatformNull::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 105 · function

```
bool FDesktopPlatformNull::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

AST · строки 105–125

```
107 Ветка препроцессора — #if PLATFORM_LINUX
108   Если (!FModuleManager::Get().IsModuleLoaded("SlateFontDialog"))
110     Вызывает FModuleManager::Get().LoadModule("SlateFontDialog")
113   Объявляет — ISlateFontDialogModule* FontDialog = FModuleManager::GetModulePtr<ISlateFontDialogModule>("SlateFontDialog");
115   Если (FontDialog)
117     Возвращает FontDialog->OpenFontDialog(OutFontName, OutHeight, OutFlags)
119   Иначе
121     Вызывает UE_LOGF(LogDesktopPlatformNull, Warning, "Error reading results of font dialog")
124 Возвращает false
```

<a id="sym-944804"></a>

## FDesktopPlatformNull::FileDialogShared

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 127 · function

```
bool FDesktopPlatformNull::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-944805"></a>

## FDesktopPlatformNull::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 132 · function

```
bool FDesktopPlatformNull::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

AST · строки 132–166

```
134 Объявляет — bool bRes = false;
135 Если (IsValidRootDirectory(RootDir))
137   Объявляет — FConfigFile ConfigFile;
138   Объявляет — FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / FString(TEXT("UnrealEngine")) / FString(TEXT("Install.ini"));
139   Вызывает ConfigFile.Read(ConfigPath)
142   Объявляет — FString InstallationIdPath = FString(RootDir / "Engine" / "Build" / "InstalledBuild.txt");
143   Объявляет — FArchive* File = IFileManager::Get().CreateFileReader(*InstallationIdPath, FILEREAD_Silent);
144   Если (File)
146     Вызывает FFileHelper::LoadFileToString(OutIdentifier, *File)
147     Объявляет — FGuid GuidCheck(OutIdentifier);
148     Если (!GuidCheck.IsValid())
150       Записывает в OutIdentifier значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphens)
153     Вызывает File->Close()
154     Операция — delete File
156   Иначе
158     Записывает в OutIdentifier значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphens)
161   Вызывает ConfigFile.AddUniqueToSection(TEXT("Installations"), *OutIdentifier, RootDir)
162   Вызывает ConfigFile.Write(ConfigPath)
163   Записывает в bRes значение true
165 Возвращает bRes
```

<a id="sym-944806"></a>

## FDesktopPlatformNull::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 168 · function

```
void FDesktopPlatformNull::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

Передаёт управление EnumerateLauncherEngineInstallations с аргументами OutInstallations. Сам вызов записан как отдельная инструкция.

AST · строки 168–172

```
170 Вызывает EnumerateLauncherEngineInstallations(OutInstallations)
```

<a id="sym-944807"></a>

## FDesktopPlatformNull::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 174 · function

```
bool FDesktopPlatformNull::IsSourceDistribution(const FString & RootDir)
```

Возвращает результат FDesktopPlatformBase::IsSourceDistribution с аргументами RootDir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–178

```
177 Возвращает FDesktopPlatformBase::IsSourceDistribution(RootDir)
```

<a id="sym-944808"></a>

## FDesktopPlatformNull::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 180 · function

```
bool FDesktopPlatformNull::VerifyFileAssociations()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–183

```
182 Возвращает true
```

<a id="sym-944809"></a>

## FDesktopPlatformNull::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 185 · function

```
bool FDesktopPlatformNull::UpdateFileAssociations()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–188

```
187 Возвращает true
```

<a id="sym-944810"></a>

## FDesktopPlatformNull::OpenProject

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 190 · function

```
bool FDesktopPlatformNull::OpenProject(const FString & ProjectFileName)
```

AST · строки 190–198

```
193 Объявляет — FString PlatformProjectFileName = ProjectFileName;
194 Вызывает FPaths::MakePlatformFilename(PlatformProjectFileName)
196 Вызывает STUBBED("FDesktopPlatformNull::OpenProject")
197 Возвращает false
```

<a id="sym-944811"></a>

## FDesktopPlatformNull::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 200 · function

```
bool FDesktopPlatformNull::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

AST · строки 200–216

```
202 Записывает в OutExitCode значение 1
205 Объявляет — FString UnrealBuildToolPath = GetUnrealBuildToolExecutableFilename(RootDir);
206 Если (IFileManager::Get().FileSize(*UnrealBuildToolPath) < 0)
208   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Couldn't find UnrealBuildTool at '%s'"), *UnrealBuildToolPath)
209   Возвращает false
213 Вызывает Warn->Logf(TEXT("Running %s %s"), *UnrealBuildToolPath, *Arguments)
215 Возвращает FFeedbackContextMarkup::PipeProcessOutput(Description, UnrealBuildToolPath, Arguments, Warn, &OutExitCode) && OutExitCode == 0
```

<a id="sym-944812"></a>

## FDesktopPlatformNull::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 218 · function

```
FFeedbackContext * FDesktopPlatformNull::GetNativeFeedbackContext()
```

AST · строки 218–223

```
221 Вызывает STUBBED("FDesktopPlatformNull::GetNativeFeedbackContext")
222 Возвращает GWarn
```

<a id="sym-944813"></a>

## FDesktopPlatformNull::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 225 · function

```
FString FDesktopPlatformNull::GetUserTempPath()
```

AST · строки 225–228

```
227 Возвращает FString(FPlatformProcess::UserTempDir())
```

<a id="sym-944814"></a>

## FDesktopPlatformNull::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.cpp, строка 230 · function

```
FString FDesktopPlatformNull::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

AST · строки 230–233

```
232 Возвращает ""
```

<a id="sym-944815"></a>

## FDesktopPlatformNull::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 12 · prototype

```
bool FDesktopPlatformNull::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944800)

Комментарий исходника

```
IDesktopPlatform Implementation
```

<a id="sym-944816"></a>

## FDesktopPlatformNull::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 13 · prototype

```
bool FDesktopPlatformNull::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944799)

<a id="sym-944817"></a>

## FDesktopPlatformNull::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 14 · prototype

```
bool FDesktopPlatformNull::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944801)

<a id="sym-944818"></a>

## FDesktopPlatformNull::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 15 · prototype

```
bool FDesktopPlatformNull::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944802)

<a id="sym-944819"></a>

## FDesktopPlatformNull::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 16 · prototype

```
bool FDesktopPlatformNull::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

[Разбор связанной реализации](symbols-0945.md#sym-944803)

<a id="sym-944820"></a>

## FDesktopPlatformNull::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 18 · prototype

```
bool FDesktopPlatformNull::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944805)

<a id="sym-944821"></a>

## FDesktopPlatformNull::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 19 · prototype

```
void FDesktopPlatformNull::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944806)

<a id="sym-944822"></a>

## FDesktopPlatformNull::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 21 · prototype

```
bool FDesktopPlatformNull::IsSourceDistribution(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944807)

<a id="sym-944823"></a>

## FDesktopPlatformNull::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 23 · prototype

```
bool FDesktopPlatformNull::VerifyFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944808)

<a id="sym-944824"></a>

## FDesktopPlatformNull::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 24 · prototype

```
bool FDesktopPlatformNull::UpdateFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944809)

<a id="sym-944825"></a>

## FDesktopPlatformNull::OpenProject

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 26 · prototype

```
bool FDesktopPlatformNull::OpenProject(const FString & ProjectFileName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944810)

<a id="sym-944826"></a>

## FDesktopPlatformNull::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 29 · prototype

```
bool FDesktopPlatformNull::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

[Разбор связанной реализации](symbols-0945.md#sym-944811)

<a id="sym-944827"></a>

## FDesktopPlatformNull::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 31 · prototype

```
FFeedbackContext * FDesktopPlatformNull::GetNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944812)

<a id="sym-944828"></a>

## FDesktopPlatformNull::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 33 · prototype

```
FString FDesktopPlatformNull::GetUserTempPath()
```

[Разбор связанной реализации](symbols-0945.md#sym-944813)

<a id="sym-944829"></a>

## FDesktopPlatformNull::FDesktopPlatformNull

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 35 · prototype

```
FDesktopPlatformNull::FDesktopPlatformNull()
```

[Разбор связанной реализации](symbols-0945.md#sym-944797)

<a id="sym-944830"></a>

## FDesktopPlatformNull::~FDesktopPlatformNull

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 36 · prototype

```
FDesktopPlatformNull::~FDesktopPlatformNull()
```

[Разбор связанной реализации](symbols-0945.md#sym-944798)

<a id="sym-944831"></a>

## FDesktopPlatformNull::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 39 · prototype

```
FString FDesktopPlatformNull::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944814)

<a id="sym-944832"></a>

## FDesktopPlatformNull::FileDialogShared

Source/Developer/DesktopPlatform/Private/Null/DesktopPlatformNull.h, строка 42 · prototype

```
bool FDesktopPlatformNull::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944804)

<a id="sym-944833"></a>

## PlatformInfo::FTargetPlatformInfo::FTargetPlatformInfo

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 30 · function

```
PlatformInfo::FTargetPlatformInfo::FTargetPlatformInfo(const FString & InIniPlatformName,EBuildTargetType InType,const FString & InCookFlavor)
```

AST · строки 30–113

```
32 Записывает в IniPlatformName значение *InIniPlatformName
33 Записывает в PlatformType значение InType
36 Объявляет — FString TPName = InIniPlatformName;
39 Записывает в VanillaInfo значение this
40 Если (InCookFlavor != TEXT("") || PlatformType != EBuildTargetType::Game)
43   Объявляет — FTargetPlatformInfo** FoundInfo = AllPlatformInfoArray.FindByPredicate([this](const FTargetPlatformInfo* Item) -> bool { return Item->Name == IniPlatformName; });
48   Вызывает checkf(FoundInfo != nullptr, TEXT("Creating a TargetPlatform (%s, %s, %s) that needed a 'vanilla' TP already created, but it wasn't found. Create Game TPs first, and all cook flavors last"), *InIniPlatformName, LexToString(InType), *InCookFlavor)
50   Записывает в VanillaInfo значение *FoundInfo
53 Объявляет — FString DisplayString = InIniPlatformName;
56 Записывает в PlatformFlags значение EPlatformFlags::None
57 Если (InCookFlavor != TEXT(""))
60   Записывает в PlatformFlags значение EPlatformFlags::CookFlavor
61   Записывает в PlatformFlavor значение *InCookFlavor
64   Обновляет TPName операцией += с FString::Printf(TEXT("_%s"), *InCookFlavor)
67   Обновляет DisplayString операцией += с FString::Printf(TEXT(" (%s)"), *InCookFlavor)
70   Обновляет UATCommandLine операцией += с FString::Printf(TEXT(" -cookflavor=%s"), *InCookFlavor)
72   Вызывает VanillaInfo->Flavors.AddUnique(this)
76 Если (PlatformType != EBuildTargetType::Game)
78   Обновляет TPName операцией += с LexToString(PlatformType)
81   Обновляет DisplayString операцией += с FString::Printf(TEXT(" (%s)"), LexToString(PlatformType))
84   Если (PlatformType == EBuildTargetType::Client)
86     Обновляет UATCommandLine операцией += с TEXT(" -client")
88   Иначе
88     Если (PlatformType == EBuildTargetType::Server)
90       Обновляет UATCommandLine операцией += с TEXT(" -server -noclient")
93   Вызывает VanillaInfo->Flavors.AddUnique(this)
97 Записывает в Name значение *TPName
98 Записывает в DisplayName значение FText::FromString(DisplayString)
99 Записывает в DataDrivenPlatformInfo значение &FDataDrivenPlatformInfoRegistry::GetPlatformInfo(InIniPlatformName)
102 Если (DataDrivenPlatformInfo->PlatformGroupName != NAME_None)
104   Вызывает AllPlatformGroupNames.AddUnique(DataDrivenPlatformInfo->PlatformGroupName)
107 Вызывает AllPlatformInfoArray.Add(this)
108 Если (VanillaInfo == this)
110   Вызывает VanillaPlatformInfoArray.Add(this)
111   Вызывает AllVanillaPlatformNames.AddUnique(Name)
```

<a id="sym-944834"></a>

## PlatformInfo::FTargetPlatformInfo::FTargetPlatformInfo::__anon6a45c9f40202

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 44 · function

```
bool PlatformInfo::FTargetPlatformInfo::FTargetPlatformInfo::__anon6a45c9f40202(const FTargetPlatformInfo* Item)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this]
45 Возвращает Item->Name == IniPlatformName
```

<a id="sym-944835"></a>

## PlatformInfo::FindPlatformInfo

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 116 · function

```
const FTargetPlatformInfo * PlatformInfo::FindPlatformInfo(const FName & InPlatformName)
```

AST · строки 116–129

```
118 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
120 Перебор — for(const FTargetPlatformInfo* PlatformInfo : AllPlatformInfoArray)
122   Если (PlatformInfo->Name == InPlatformName)
124     Возвращает PlatformInfo
128 Возвращает nullptr
```

<a id="sym-944836"></a>

## PlatformInfo::FindVanillaPlatformInfo

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 131 · function

```
const FTargetPlatformInfo * PlatformInfo::FindVanillaPlatformInfo(const FName & InPlatformName)
```

AST · строки 131–137

```
133 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
135 Объявляет — const FTargetPlatformInfo* const FoundInfo = FindPlatformInfo(InPlatformName);
136 Возвращает FoundInfo ? FoundInfo->VanillaInfo : nullptr
```

<a id="sym-944837"></a>

## PlatformInfo::UpdatePlatformDisplayName

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 139 · function

```
void PlatformInfo::UpdatePlatformDisplayName(FString InPlatformName,FText InDisplayName)
```

AST · строки 139–150

```
141 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
143 Перебор — for (FTargetPlatformInfo* PlatformInfo : AllPlatformInfoArray)
145   Если (PlatformInfo->Name == FName(*InPlatformName))
147     Записывает в PlatformInfo->DisplayName значение InDisplayName
```

<a id="sym-944838"></a>

## PlatformInfo::GetPlatformInfoArray

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 152 · function

```
const TArray<FTargetPlatformInfo * > & PlatformInfo::GetPlatformInfoArray()
```

Границы Ctags · строки 152–157

```
154 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
156 Возвращает AllPlatformInfoArray
```

<a id="sym-944839"></a>

## PlatformInfo::GetVanillaPlatformInfoArray

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 159 · function

```
const TArray<FTargetPlatformInfo * > & PlatformInfo::GetVanillaPlatformInfoArray()
```

Границы Ctags · строки 159–164

```
161 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
163 Возвращает VanillaPlatformInfoArray
```

<a id="sym-944840"></a>

## PlatformInfo::GetAllPlatformGroupNames

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 166 · function

```
const TArray<FName> & PlatformInfo::GetAllPlatformGroupNames()
```

Границы Ctags · строки 166–171

```
168 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
170 Возвращает PlatformInfo::AllPlatformGroupNames
```

<a id="sym-944841"></a>

## PlatformInfo::GetAllVanillaPlatformNames

Source/Developer/DesktopPlatform/Private/PlatformInfo.cpp, строка 173 · function

```
const TArray<FName> & PlatformInfo::GetAllVanillaPlatformNames()
```

Границы Ctags · строки 173–178

```
175 Вызывает checkf(AllPlatformInfoArray.Num() > 0, TEXT("Querying for TargetPlatformInfo objects before they are ready!"))
177 Возвращает PlatformInfo::AllVanillaPlatformNames
```

<a id="sym-944842"></a>

## TryParseBuildVersion

Source/Developer/DesktopPlatform/Private/TargetReceipt.cpp, строка 10 · function

```
bool TryParseBuildVersion(const FJsonObject & Object,FBuildVersion & OutVersion)
```

AST · строки 10–24

```
12 Если (Object.TryGetNumberField(TEXT("MajorVersion"), OutVersion.MajorVersion) && Object.TryGetNumberField(TEXT("MinorVersion"), OutVersion.MinorVersion) && Object.TryGetNumberField(TEXT("PatchVersion"), OutVersion.PatchVersion))
14   Вызывает Object.TryGetNumberField(TEXT("Changelist"), OutVersion.Changelist)
15   Вызывает Object.TryGetNumberField(TEXT("CompatibleChangelist"), OutVersion.CompatibleChangelist)
16   Вызывает Object.TryGetNumberField(TEXT("IsLicenseeVersion"), OutVersion.IsLicenseeVersion)
17   Вызывает Object.TryGetNumberField(TEXT("IsPromotedBuild"), OutVersion.IsPromotedBuild)
18   Вызывает Object.TryGetStringField(TEXT("BranchName"), OutVersion.BranchName)
19   Вызывает Object.TryGetStringField(TEXT("BuildId"), OutVersion.BuildId)
20   Вызывает Object.TryGetStringField(TEXT("BuildVersion"), OutVersion.BuildVersion)
21   Возвращает true
23 Возвращает false
```

<a id="sym-944843"></a>

## FTargetReceipt::Read

Source/Developer/DesktopPlatform/Private/TargetReceipt.cpp, строка 26 · function

```
bool FTargetReceipt::Read(const FString & FileName,bool bExpandVariables)
```

AST · строки 26–237

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTargetReceipt::Read)
31 Объявляет — FString FileContents;
32 Если (!FFileHelper::LoadFileToString(FileContents, *FileName))
34   Возвращает false
37 Объявляет — TSharedPtr<FJsonObject> Object;
38 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
39 Если (!FJsonSerializer::Deserialize(Reader, Object) || !Object.IsValid())
41   Возвращает false
45 Объявляет — FString RelativeProjectFile;
46 Если (Object->TryGetStringField(TEXT("Project"), RelativeProjectFile))
48   Записывает в ProjectFile значение FPaths::Combine(FPaths::GetPath(FileName), RelativeProjectFile)
49   Вызывает FPaths::MakeStandardFilename(ProjectFile)
50   Записывает в ProjectDir значение FPaths::GetPath(ProjectFile)
54 Если (!Object->TryGetStringField(TEXT("TargetName"), TargetName))
56   Возвращает false
58 Если (!Object->TryGetStringField(TEXT("Platform"), Platform))
60   Возвращает false
62 Если (!Object->TryGetStringField(TEXT("Architecture"), Architecture))
64   Возвращает false
66 Если (!Object->TryGetStringField(TEXT("BuildSettingsVersion"), BuildSettingsVersion))
70 Если (!Object->TryGetStringField(TEXT("TargetBuildEnvironment"), TargetBuildEnvironment))
76 Объявляет — FString ConfigurationString;
77 Если (!Object->TryGetStringField(TEXT("Configuration"), ConfigurationString) || !LexTryParseString(Configuration, *ConfigurationString))
79   Возвращает false
83 Объявляет — FString TargetTypeString;
84 Если (!Object->TryGetStringField(TEXT("TargetType"), TargetTypeString) || !LexTryParseString(TargetType, *TargetTypeString))
86   Возвращает false
90 Объявляет — const TSharedPtr<FJsonObject>* VersionObject;
91 Если (!Object->TryGetObjectField(TEXT("Version"), VersionObject) || !VersionObject->IsValid() || !TryParseBuildVersion(*VersionObject->Get(), Version))
93   Возвращает false
97 Если (FString MaybeLaunchCmd; Object->TryGetStringField(TEXT("LaunchCmd"), MaybeLaunchCmd))
99   Записывает в LaunchCmd значение MoveTemp(MaybeLaunchCmd)
102 Если (!Object->TryGetStringField(TEXT("Launch"), Launch))
105   Если (!LaunchCmd.IsSet())
107     Возвращает false
109   Иначе
111     Записывает в Launch значение LaunchCmd.GetValue()
115 Если (bExpandVariables)
117   Вызывает ExpandVariables(Launch)
119   Если (LaunchCmd.IsSet())
121     Вызывает ExpandVariables(LaunchCmd.GetValue())
126 Объявляет — const TArray<TSharedPtr<FJsonValue>>* BuildProductsArray;
127 Если (Object->TryGetArrayField(TEXT("BuildProducts"), BuildProductsArray))
129   Перебор — for(const TSharedPtr<FJsonValue>& BuildProductValue : *BuildProductsArray)
131     Объявляет — const TSharedPtr<FJsonObject>* BuildProductObject;
132     Если (!BuildProductValue->TryGetObject(BuildProductObject))
134       Возвращает false
137     Объявляет — FBuildProduct BuildProduct;
138     Если (!(*BuildProductObject)->TryGetStringField(TEXT("Type"), BuildProduct.Type) || !(*BuildProductObject)->TryGetStringField(TEXT("Path"), BuildProduct.Path))
140       Возвращает false
143     Если (bExpandVariables)
145       Вызывает ExpandVariables(BuildProduct.Path)
148     Вызывает BuildProducts.Add(MoveTemp(BuildProduct))
153 Объявляет — const TArray<TSharedPtr<FJsonValue>>* RuntimeDependenciesArray;
154 Если (Object->TryGetArrayField(TEXT("RuntimeDependencies"), RuntimeDependenciesArray))
156   Перебор — for(const TSharedPtr<FJsonValue>& RuntimeDependencyValue : *RuntimeDependenciesArray)
158     Объявляет — const TSharedPtr<FJsonObject>* RuntimeDependencyObject;
159     Если (!RuntimeDependencyValue->TryGetObject(RuntimeDependencyObject))
161       Возвращает false
164     Объявляет — FRuntimeDependency RuntimeDependency;
165     Если (!(*RuntimeDependencyObject)->TryGetStringField(TEXT("Path"), RuntimeDependency.Path) || !(*RuntimeDependencyObject)->TryGetStringField(TEXT("Type"), RuntimeDependency.Type))
167       Возвращает false
170     Если (bExpandVariables)
172       Вызывает ExpandVariables(RuntimeDependency.Path)
175     Вызывает RuntimeDependencies.Add(MoveTemp(RuntimeDependency))
180 Объявляет — const TArray<TSharedPtr<FJsonValue>>* PluginsArray;
181 Если (Object->TryGetArrayField(TEXT("Plugins"), PluginsArray))
183   Перебор — for (const TSharedPtr<FJsonValue>& PluginValue : *PluginsArray)
185     Объявляет — const TSharedPtr<FJsonObject>* PluginObject;
186     Если (!PluginValue->TryGetObject(PluginObject))
188       Возвращает false
191     Объявляет — FString PluginName;
192     Объявляет — bool bPluginEnabled;
193     Если (!(*PluginObject)->TryGetStringField(TEXT("Name"), PluginName) || !(*PluginObject)->TryGetBoolField(TEXT("Enabled"), bPluginEnabled))
195       Возвращает false
198     Вызывает PluginNameToEnabledState.Add(PluginName, bPluginEnabled)
203 Объявляет — FJsonSerializableArray BuildPluginsArray;
204 Если (Object->TryGetStringArrayField(TEXT("BuildPlugins"), BuildPluginsArray))
206   Вызывает BuildPlugins.Append(BuildPluginsArray.GetData(), BuildPluginsArray.Num())
210 Объявляет — const TArray<TSharedPtr<FJsonValue>>* AdditionalPropertiesArray;
211 Если (Object->TryGetArrayField(TEXT("AdditionalProperties"), AdditionalPropertiesArray))
213   Перебор — for(const TSharedPtr<FJsonValue>& AdditionalPropertyValue : *AdditionalPropertiesArray)
215     Объявляет — const TSharedPtr<FJsonObject>* AdditionalPropertyObject;
216     Если (!AdditionalPropertyValue->TryGetObject(AdditionalPropertyObject))
218       Возвращает false
221     Объявляет — FReceiptProperty Property;
222     Если (!(*AdditionalPropertyObject)->TryGetStringField(TEXT("Name"), Property.Name) || !(*AdditionalPropertyObject)->TryGetStringField(TEXT("Value"), Property.Value))
224       Возвращает false
227     Если (bExpandVariables)
229       Вызывает ExpandVariables(Property.Value)
232     Вызывает AdditionalProperties.Add(MoveTemp(Property))
236 Возвращает true
```

<a id="sym-944844"></a>

## FTargetReceipt::LaunchesCurrentExecutable

Source/Developer/DesktopPlatform/Private/TargetReceipt.cpp, строка 239 · function

```
bool FTargetReceipt::LaunchesCurrentExecutable(bool bCheckLaunchField,bool bCheckLaunchCmdField) const
```

AST · строки 239–254

```
241 Объявляет — const FString CurrentExecutable = FPlatformProcess::ExecutablePath();
243 Если (bCheckLaunchField && FPaths::IsSamePath(Launch, CurrentExecutable))
245   Возвращает true
248 Если (bCheckLaunchCmdField && LaunchCmd.IsSet() && FPaths::IsSamePath(LaunchCmd.GetValue(), CurrentExecutable))
250   Возвращает true
253 Возвращает false
```

<a id="sym-944845"></a>

## FTargetReceipt::GetDefaultPath

Source/Developer/DesktopPlatform/Private/TargetReceipt.cpp, строка 256 · function

```
FString FTargetReceipt::GetDefaultPath(const TCHAR * BaseDir,const TCHAR * TargetName,const TCHAR * Platform,EBuildConfiguration Configuration,const TCHAR * BuildArchitecture)
```

AST · строки 256–272

```
258 Объявляет — const TCHAR* ArchitectureSuffix = TEXT("");
259 Если (BuildArchitecture != nullptr)
261   Записывает в ArchitectureSuffix значение BuildArchitecture
264 Если ((BuildArchitecture == nullptr || BuildArchitecture[0] == 0) && Configuration == EBuildConfiguration::Development)
266   Возвращает FPaths::Combine(BaseDir, FString::Printf(TEXT("Binaries/%s/%s.target"), Platform, TargetName))
268 Иначе
270   Возвращает FPaths::Combine(BaseDir, FString::Printf(TEXT("Binaries/%s/%s-%s-%s%s.target"), Platform, TargetName, Platform, LexToString(Configuration), ArchitectureSuffix))
```

<a id="sym-944846"></a>

## FTargetReceipt::ExpandVariables

Source/Developer/DesktopPlatform/Private/TargetReceipt.cpp, строка 274 · function

```
void FTargetReceipt::ExpandVariables(FString & Path)
```

AST · строки 274–291

```
276 Объявляет — static FString EngineDirPrefix = TEXT("$(EngineDir)");
277 Объявляет — static FString ProjectDirPrefix = TEXT("$(ProjectDir)");
278 Если (Path.StartsWith(EngineDirPrefix))
280   Объявляет — FString EngineDir = FPaths::EngineDir();
281   Если (EngineDir.Len() > 0 && EngineDir[EngineDir.Len() - 1] == '/')
283     Записывает в EngineDir значение EngineDir.Left(EngineDir.Len() - 1)
285   Записывает в Path значение EngineDir + Path.Mid(EngineDirPrefix.Len())
287 Иначе
287   Если (Path.StartsWith(ProjectDirPrefix) && ProjectDir.Len() > 0)
289     Записывает в Path значение ProjectDir + Path.Mid(ProjectDirPrefix.Len())
```

<a id="sym-944847"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTargetReceiptBuildWorker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-944848"></a>

## FTargetReceiptBuildWorkerBuilder::__anon31cd8b000102

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 54 · function

```
FTargetReceiptBuildWorkerBuilder::__anon31cd8b000102
```

Лямбда AST · строки 54–62

```
53 Захват лямбды — [this]
55 Объявляет — FString Path = FPaths::ConvertRelativePathToFull(ProjectDir);
56 Объявляет — FString RootDir = FPaths::ConvertRelativePathToFull(FPaths::RootDir());
57 Если (!FPaths::MakePathRelativeTo(Path, *RootDir))
59   Записывает в Path значение TEXTVIEW("Project")
61 Возвращает Path
```

<a id="sym-944849"></a>

## FTargetReceiptBuildWorkerBuilder::FTargetReceiptBuildWorkerBuilder

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 50 · function

```
FTargetReceiptBuildWorkerBuilder::FTargetReceiptBuildWorkerBuilder(FStringView InTargetReceiptPath,const FTargetReceiptBuildWorkerParams & InParams)
```

AST · строки 50–64

```
51 Инициализирует — : TargetReceiptPath(InTargetReceiptPath) , Params(InParams) , RelativeProjectDir([this] { FString Path = FPaths::ConvertRelativePathToFull(ProjectDir); FString RootDir = FPaths::ConvertRelativePathToFull(FPaths::RootDir()); if (!FPaths::MakePathRelativeTo(Path, *RootDir)) { Path = TEXTVIEW("Project"); } return Path; }())
63 Пустое тело функции.
```

<a id="sym-944850"></a>

## FTargetReceiptBuildWorkerBuilder::Build

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 66 · prototype

```
TOptional<UE::DerivedData::FBuildWorker> FTargetReceiptBuildWorkerBuilder::Build(UE::DerivedData::IBuildWorkerRegistry & Registry)
```

[Разбор связанной реализации](symbols-0945.md#sym-944854)

<a id="sym-944851"></a>

## FTargetReceiptBuildWorkerBuilder::TryFindTargetReceipt

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 79 · prototype

```
bool FTargetReceiptBuildWorkerBuilder::TryFindTargetReceipt(FStringBuilderBase & OutActiveTargetReceiptPath,FStringBuilderBase & OutActiveWorkerPackagePath)
```

[Разбор связанной реализации](symbols-0945.md#sym-944856)

<a id="sym-944852"></a>

## FTargetReceiptBuildWorkerBuilder::TryAddFile

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 81 · prototype

```
FFileMetaData * FTargetReceiptBuildWorkerBuilder::TryAddFile(FStringView Path)
```

[Разбор связанной реализации](symbols-0945.md#sym-944857)

<a id="sym-944853"></a>

## FTargetReceiptBuildWorkerBuilder::TryLoadWorkerVersions

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 83 · prototype

```
bool FTargetReceiptBuildWorkerBuilder::TryLoadWorkerVersions(FStringView ActiveTargetReceiptPath,FStringView ActiveWorkerPackagePath)
```

[Разбор связанной реализации](symbols-0945.md#sym-944858)

<a id="sym-944854"></a>

## FTargetReceiptBuildWorkerBuilder::Build

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 107 · function

```
TOptional<UE::DerivedData::FBuildWorker> FTargetReceiptBuildWorkerBuilder::Build(UE::DerivedData::IBuildWorkerRegistry & Registry)
```

AST · строки 107–390

```
109 Объявляет — const double StartTime = FPlatformTime::Seconds();
111 Объявляет — TStringBuilder<256> ActiveTargetReceiptPath;
112 Объявляет — TStringBuilder<256> ActiveWorkerPackagePath(InPlace, Params.WorkerPackagePath);
113 Если (!TryFindTargetReceipt(ActiveTargetReceiptPath, ActiveWorkerPackagePath))
115   Возвращает {}
118 Объявляет — const FDateTime TargetReceiptModTime = FileManager.GetTimeStamp(*WriteToString<256>(ActiveTargetReceiptPath));
119 Объявляет — const FDateTime WorkerPackageModTime = FileManager.GetTimeStamp(*WriteToString<256>(ActiveWorkerPackagePath));
121 Если (TargetReceiptModTime == FDateTime::MinValue())
123   Если (TOptional<UE::DerivedData::FBuildWorker> Worker = Registry.LoadWorker(ActiveWorkerPackagePath))
125     Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Target receipt does not exist at '{ActiveTargetReceipt}'. " "Using existing build worker package at '{Path}' for '{TargetReceipt}'.", ActiveTargetReceiptPath, ActiveWorkerPackagePath, TargetReceiptPath)
129     Возвращает Worker
131   Возвращает {}
134 Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Using target receipt '{TargetReceipt}'", ActiveTargetReceiptPath)
136 Если (WorkerPackageModTime > TargetReceiptModTime && !Params.bAlwaysBuild)
138   Если (TOptional<UE::DerivedData::FBuildWorker> Worker = Registry.LoadWorker(ActiveWorkerPackagePath))
140     Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Target receipt has not been modified since the build worker package was created. " "Using existing build worker package at '{Path}' for '{TargetReceipt}'.", ActiveWorkerPackagePath, TargetReceiptPath)
144     Возвращает Worker
148 Объявляет — FTargetReceipt TargetReceipt;
149 Если (!TargetReceipt.Read(FString(ActiveTargetReceiptPath), /*bExpandVariables*/ false))
151   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Failed to parse target receipt '{TargetReceipt}'", TargetReceiptPath)
152   Возвращает {}
155 Если (Params.ShouldAbort && Params.ShouldAbort())
157   Возвращает {}
161 Записывает в Name значение TargetReceipt.TargetName
162 Записывает в HostPlatform значение TargetReceipt.Platform
164 Если (FFileMetaData* File = TryAddFile(TargetReceipt.Launch))
166   Записывает в File->bExecutable значение true
167   Записывает в LocalLaunchPath значение File->LocalPath
169 Иначе
171   Возвращает {}
174 Перебор — for (const FBuildProduct& BuildProduct : TargetReceipt.BuildProducts)
176   Если (!Params.bIncludeSymbols && BuildProduct.Type == TEXTVIEW("SymbolFile"))
178     Переходит к следующей итерации — continue;
180   Если (FFileMetaData* File = TryAddFile(BuildProduct.Path))
182     Записывает в File->bExecutable значение BuildProduct.Type == TEXTVIEW("Executable")
184   Иначе
186     Возвращает {}
190 Перебор — for (const FRuntimeDependency& RuntimeDependency : TargetReceipt.RuntimeDependencies)
192   Если (RuntimeDependency.Path.EndsWith(TEXT(".uproject")))
195     Переходит к следующей итерации — continue;
197   Если (!TryAddFile(RuntimeDependency.Path))
199     Возвращает {}
204 Объявляет — FGuid BuildWorkerReceiptVersion;
206 Перебор — for (const FReceiptProperty& Property : TargetReceipt.AdditionalProperties)
208   Если (Property.Name == TEXTVIEW("DerivedDataBuildWorkerReceiptVersion"))
210     Если (!FGuid::Parse(Property.Value, BuildWorkerReceiptVersion))
212       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Invalid build worker receipt version '{Version}' in target receipt for '{Name}' at path '{TargetReceipt}'.", Property.Value, Name, TargetReceiptPath)
215       Возвращает {}
218   Иначе
218     Если (Property.Name == TEXTVIEW("DerivedDataBuildWorkerBuildSystemVersion"))
220       Если (!FGuid::Parse(Property.Value, BuildSystemVersion))
222         Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Invalid build worker build system version '{Version}' in target receipt for '{Name}' at path '{TargetReceipt}'.", Property.Value, Name, TargetReceiptPath)
225         Возвращает {}
228     Иначе
228       Если (Property.Name == TEXTVIEW("DerivedDataBuildWorkerFunctionVersion"))
230         Объявляет — TArray<FStringView, TInlineAllocator<2>> FunctionComponents;
231         Вызывает UE::String::ParseTokens(Property.Value, TEXT(':'), FunctionComponents)
232         Если (FunctionComponents.Num() != 2)
234           Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Invalid build worker function name and version '{Version}' in target receipt for '{Name}' at path '{TargetReceipt}'.", Property.Value, Name, TargetReceiptPath)
237           Возвращает {}
240         Объявляет — FGuid FunctionVersion;
241         Если (!FGuid::Parse(FunctionComponents[1], FunctionVersion))
243           Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Invalid build worker function version '{Version}' in target receipt for '{Name}' at path '{TargetReceipt}'.", FunctionComponents[1], Name, TargetReceiptPath)
246           Возвращает {}
249         Вызывает Functions.Emplace(FunctionComponents[0], MoveTemp(FunctionVersion))
251       Иначе
251         Если (Property.Name == TEXTVIEW("UnstagedRuntimeDependency"))
253           Если (!TryAddFile(Property.Value))
255             Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Unusable unstaged dependency '{Path}' referenced by '{Name}' at '{TargetReceipt}'.", Property.Value, Name, TargetReceiptPath)
257             Возвращает {}
262 Если (BuildWorkerReceiptVersion != CurrentWorkerReceiptVersion)
264   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Ignoring target with no build worker receipt version for '{Name}' at path '{TargetReceipt}'...", Name, TargetReceiptPath)
266   Возвращает {}
269 Если (Params.ShouldAbort && Params.ShouldAbort())
271   Возвращает {}
275 Записывает в MostRecentFileModTime значение Algo::MaxElementBy(LocalPathToMetaData, Projection(&TPair<UE::FSharedString, FFileMetaData>::Value, &FFileMetaData::ModTime))->Value.ModTime
278 Если (WorkerPackageModTime > MostRecentFileModTime && !Params.bAlwaysBuild)
280   Если (TOptional<UE::DerivedData::FBuildWorker> Worker = Registry.LoadWorker(ActiveWorkerPackagePath))
282     Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Files referenced by the target receipt have not been modified since the build worker package was created. " "Using existing build worker package at '{Path}' for '{Name}' at path '{TargetReceipt}'.", ActiveWorkerPackagePath, Name, TargetReceiptPath)
286     Возвращает Worker
290 Если (!BuildSystemVersion.IsValid() && !TryLoadWorkerVersions(ActiveTargetReceiptPath, ActiveWorkerPackagePath))
292   Возвращает {}
295 Если (Params.ShouldAbort && Params.ShouldAbort())
297   Возвращает {}
300 Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Log, "Building a build worker package from {FileCount} files referenced by '{TargetReceipt}'...", LocalPathToMetaData.Num(), TargetReceiptPath)
304 Перебор — for (TPair<UE::FSharedString, FFileMetaData>& It : LocalPathToMetaData)
306   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Loading file '{Path}' for '{Name}' at path '{TargetReceipt}'...", It.Value.LocalPath, Name, TargetReceiptPath)
308   Если (TUniquePtr<FArchive> Ar{FileManager.CreateFileReader(*It.Value.LocalPath, FILEREAD_Silent)})
310     Объявляет — const int64 TotalSize = FPlatformMath::Max(0, Ar->TotalSize());
311     Объявляет — FUniqueBuffer Data = FUniqueBuffer::Alloc(uint64(TotalSize));
312     Вызывает Ar->Serialize(Data.GetData(), TotalSize)
313     Если (!Ar->Close())
315       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Failed to read file '{Path}' for '{Name}' at path '{TargetReceipt}'.", It.Value.LocalPath, Name, TargetReceiptPath)
317       Возвращает {}
319     Записывает в It.Value.RawData значение Data.MoveToShared()
321   Иначе
323     Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Failed to open file '{Path}' for '{Name}' at path '{TargetReceipt}'.", It.Value.LocalPath, Name, TargetReceiptPath)
325     Возвращает {}
328   Если (Params.ShouldAbort && Params.ShouldAbort())
330     Возвращает {}
333 Объявляет — const uint64 TotalFileSize = Algo::TransformAccumulate(LocalPathToMetaData, Projection(&TPair<UE::FSharedString, FFileMetaData>::Value, &FFileMetaData::RawData, &FSharedBuffer::GetSize), uint64(0));
337 Вызывает ParallelFor(TEXT("CompressBuildWorker"), LocalPathToMetaData.Num(), /*MinBatchSize*/ 1, [this](int32 Index) { FFileMetaData& MetaData = LocalPathToMetaData.Get(FSetElementId::FromInteger(Index)).Value; if (Params.bSkipCompression) { MetaData.Data = FCompressedBuffer::Compress(MetaData.RawData, ECompressedBufferCompressor::NotSet, ECompressedBufferCompressionLevel::None); } else { MetaData.Data = FCompressedBuffer::Compress(MetaData.RawData, ECompressedBufferCompressor::Kraken, ECompressedBufferCompressionLevel::Normal); } MetaData.RawData.Reset(); })
352 Объявляет — UE::DerivedData::FBuildWorkerBuilder Builder = Registry.CreateWorker();
353 Вызывает Builder.SetName(WriteToUtf8String<64>(Name))
354 Вызывает Builder.SetPath(WriteToUtf8String<256>(LocalPathToMetaData[LocalLaunchPath].RemotePath))
355 Вызывает Builder.SetHostPlatform(WriteToUtf8String<64>(HostPlatform))
356 Вызывает Builder.SetBuildSystemVersion(BuildSystemVersion)
357 Перебор — for (const TTuple<FString, FGuid>& Function : Functions)
359   Вызывает Builder.AddFunction(WriteToUtf8String<64>(Function.Key), Function.Value)
361 Перебор — for (const TPair<UE::FSharedString, FFileMetaData>& It : LocalPathToMetaData)
363   Если (It.Value.bExecutable)
365     Вызывает Builder.AddExecutable(WriteToUtf8String<256>(It.Value.RemotePath), It.Value.Data)
367   Иначе
369     Вызывает Builder.AddFile(WriteToUtf8String<256>(It.Value.RemotePath), It.Value.Data)
372 Перебор — for (const TPair<FString, FString>& Env : Environment)
374   Вызывает Builder.SetEnvironment(WriteToUtf8String<64>(Env.Key), WriteToUtf8String<192>(Env.Value))
378 Вызывает Builder.AddDirectory(WriteToUtf8String<64>("Engine/Binaries/", HostPlatform))
380 Объявляет — UE::DerivedData::FBuildWorker Worker = Builder.Build(ActiveWorkerPackagePath);
382 Объявляет — const double EndTime = FPlatformTime::Seconds();
384 Объявляет — const int64 PackageSize = FileManager.FileSize(*ActiveWorkerPackagePath);
385 Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Log, "Created build worker package from '{TargetReceipt}' in {Time} seconds. " "Package is {PackageSizeMB} MiB. Input is {FileSizeMB} MiB in {FileCount} files.", TargetReceiptPath, EndTime - StartTime, PackageSize / 1024 / 1024, TotalFileSize / 1024 / 1024, LocalPathToMetaData.Num())
389 Возвращает Worker
```

<a id="sym-944855"></a>

## FTargetReceiptBuildWorkerBuilder::Build::__anon31cd8b000202

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 338 · function

```
FTargetReceiptBuildWorkerBuilder::Build::__anon31cd8b000202(int32 Index)
```

Лямбда AST · строки 338–349

```
337 Захват лямбды — [this]
339 Объявляет — FFileMetaData& MetaData = LocalPathToMetaData.Get(FSetElementId::FromInteger(Index)).Value;
340 Если (Params.bSkipCompression)
342   Записывает в MetaData.Data значение FCompressedBuffer::Compress(MetaData.RawData, ECompressedBufferCompressor::NotSet, ECompressedBufferCompressionLevel::None)
344 Иначе
346   Записывает в MetaData.Data значение FCompressedBuffer::Compress(MetaData.RawData, ECompressedBufferCompressor::Kraken, ECompressedBufferCompressionLevel::Normal)
348 Вызывает MetaData.RawData.Reset()
```

<a id="sym-944856"></a>

## FTargetReceiptBuildWorkerBuilder::TryFindTargetReceipt

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 392 · function

```
bool FTargetReceiptBuildWorkerBuilder::TryFindTargetReceipt(FStringBuilderBase & OutActiveTargetReceiptPath,FStringBuilderBase & OutActiveWorkerPackagePath)
```

AST · строки 392–479

```
396 Если (TargetReceiptPath.StartsWith(EngineDirPrefix))
401   Объявляет — const FStringView TargetReceiptRelativePath = TargetReceiptPath.RightChop(EngineDirPrefix.Len() + 1);
402   Объявляет — const FString EngineReceiptPath = FPaths::ConvertRelativePathToFull(EngineDir + TargetReceiptRelativePath);
403   Объявляет — const FString ProjectReceiptPath = FPaths::ConvertRelativePathToFull(ProjectDir + TargetReceiptRelativePath);
404   Объявляет — FDateTime EngineReceiptModTime;
405   Объявляет — FDateTime ProjectReceiptModTime;
406   Вызывает FileManager.GetTimeStampPair(*EngineReceiptPath, *ProjectReceiptPath, EngineReceiptModTime, ProjectReceiptModTime)
408   Объявляет — FString ActiveSavedDir;
409   Если (ProjectReceiptModTime > EngineReceiptModTime)
411     Записывает в OutActiveTargetReceiptPath значение ProjectReceiptPath
412     Записывает в ActiveSavedDir значение FPaths::ProjectSavedDir()
414   Иначе
416     Записывает в OutActiveTargetReceiptPath значение EngineReceiptPath
417     Записывает в ActiveSavedDir значение FPaths::EngineSavedDir()
420   Если (OutActiveWorkerPackagePath.Len() == 0)
422     Объявляет — const FString WorkerPackageRelativePath = FPaths::Combine(TEXTVIEW("BuildWorkers"), FPathViews::GetBaseFilenameWithPath(TargetReceiptRelativePath)) + TEXTVIEW(".worker");
424     Если (EngineReceiptModTime == FDateTime::MinValue() && ProjectReceiptModTime == FDateTime::MinValue())
427       Объявляет — const FString EngineWorkerPackagePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineSavedDir(), WorkerPackageRelativePath));
428       Объявляет — const FString ProjectWorkerPackagePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectSavedDir(), WorkerPackageRelativePath));
429       Объявляет — FDateTime EngineWorkerPackageModTime;
430       Объявляет — FDateTime ProjectWorkerPackageModTime;
431       Вызывает FileManager.GetTimeStampPair(*EngineWorkerPackagePath, *ProjectWorkerPackagePath, EngineWorkerPackageModTime, ProjectWorkerPackageModTime)
432       Если (ProjectWorkerPackageModTime > EngineWorkerPackageModTime)
434         Записывает в OutActiveTargetReceiptPath значение ProjectReceiptPath
435         Записывает в OutActiveWorkerPackagePath значение ProjectWorkerPackagePath
437       Иначе
439         Записывает в OutActiveTargetReceiptPath значение EngineReceiptPath
440         Записывает в OutActiveWorkerPackagePath значение EngineWorkerPackagePath
443     Иначе
445       Записывает в OutActiveWorkerPackagePath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(ActiveSavedDir, WorkerPackageRelativePath))
448   Возвращает true
451 Если (TargetReceiptPath.StartsWith(ProjectDirPrefix))
453   Объявляет — const FStringView TargetReceiptRelativePath = TargetReceiptPath.RightChop(ProjectDirPrefix.Len() + 1);
454   Записывает в OutActiveTargetReceiptPath значение FPaths::ConvertRelativePathToFull(ProjectDir + TargetReceiptRelativePath)
455   Если (OutActiveWorkerPackagePath.Len() == 0)
457     Записывает в OutActiveWorkerPackagePath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectSavedDir(), TEXTVIEW("BuildWorkers"), FPathViews::GetBaseFilenameWithPath(TargetReceiptRelativePath)) + TEXTVIEW(".worker"))
460   Возвращает true
463 Если (TargetReceiptPath.StartsWith(TEXTVIEW("$(")))
465   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Unknown prefix for target receipt path '{TargetReceipt}'.", TargetReceiptPath)
466   Возвращает false
469 Если (OutActiveWorkerPackagePath.Len() == 0)
471   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Error, "The build worker package path must be provided because the " "target receipt path '{TargetReceipt}' is not prefixed with '{EngineDirPrefix}' or '{ProjectDirPrefix}'.", TargetReceiptPath, EngineDirPrefix, ProjectDirPrefix)
474   Возвращает false
477 Записывает в OutActiveTargetReceiptPath значение TargetReceiptPath
478 Возвращает true
```

<a id="sym-944857"></a>

## FTargetReceiptBuildWorkerBuilder::TryAddFile

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 481 · function

```
FTargetReceiptBuildWorkerBuilder::FFileMetaData * FTargetReceiptBuildWorkerBuilder::TryAddFile(FStringView Path)
```

AST · строки 481–557

```
483 Если (Path.IsEmpty())
485   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Empty path found in target receipt for '{Name}' at path '{TargetReceipt}'.", Name, TargetReceiptPath)
487   Возвращает {}
490 Объявляет — TStringBuilder<256> LocalPath;
491 Объявляет — TStringBuilder<256> RemotePath;
493 Если (Path.StartsWith(EngineDirPrefix))
495   Вызывает FPathViews::Append(LocalPath, EngineDir, Path.RightChop(EngineDirPrefix.Len() + 1))
496   Вызывает FPathViews::Append(RemotePath, ANSITEXTVIEW("Engine"), Path.RightChop(EngineDirPrefix.Len() + 1))
498 Иначе
498   Если (Path.StartsWith(ProjectDirPrefix))
500     Вызывает FPathViews::Append(LocalPath, ProjectDir, Path.RightChop(ProjectDirPrefix.Len() + 1))
501     Вызывает FPathViews::Append(RemotePath, RelativeProjectDir, Path.RightChop(ProjectDirPrefix.Len() + 1))
503   Иначе
505     Если (!Path.StartsWith(TEXTVIEW("$(")))
507       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Absolute or unprefixed path '{Path}' found in target receipt for '{Name}' at path '{TargetReceipt}'.", Path, Name, TargetReceiptPath)
510       Возвращает {}
513     Объявляет — const int32 EndVariableIndex = Path.Find(TEXTVIEW(")"));
514     Если (EndVariableIndex == INDEX_NONE)
516       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Expected ')' following '$(' in path '{Path}' in target receipt for '{Name}' at path '{TargetReceipt}'.", Path, Name, TargetReceiptPath)
519       Возвращает {}
522     Объявляет — const FStringView RelativePath = Path.RightChop(EndVariableIndex + 2);
523     Объявляет — const FStringView EnvVarName = Path.Mid(2, EndVariableIndex - 2);
524     Объявляет — const FString EnvVarValue = FPlatformMisc::GetEnvironmentVariable(*WriteToString<64>(EnvVarName));
525     Если (EnvVarValue.IsEmpty())
527       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Unknown environment variable '{EnvVar}' in path '{Path}' in target receipt for '{Name}' at path '{TargetReceipt}'.", EnvVarName, Path, Name, TargetReceiptPath)
530       Возвращает {}
538     Вызывает FPathViews::Append(RemotePath, "..", "..", "..", EnvVarName)
539     Вызывает Environment.Emplace(EnvVarName, RemotePath)
540     Вызывает FPathViews::Append(RemotePath, RelativePath)
541     Вызывает FPathViews::Append(LocalPath, EnvVarValue, RelativePath)
544 Объявляет — FDateTime ModTime = FileManager.GetTimeStamp(*LocalPath);
545 Если (ModTime == FDateTime::MinValue())
547   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Missing file '{LocalPath}' referenced by target receipt for '{Name}' at path '{TargetReceipt}'.", LocalPath, Name, TargetReceiptPath)
549   Возвращает {}
552 Объявляет — FFileMetaData MetaData;
553 Записывает в MetaData.LocalPath значение LocalPath
554 Записывает в MetaData.RemotePath значение RemotePath
555 Записывает в MetaData.ModTime значение ModTime
556 Возвращает &LocalPathToMetaData.FindOrAdd(MetaData.LocalPath, MetaData)
```

<a id="sym-944858"></a>

## FTargetReceiptBuildWorkerBuilder::TryLoadWorkerVersions

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 559 · function

```
bool FTargetReceiptBuildWorkerBuilder::TryLoadWorkerVersions(FStringView ActiveTargetReceiptPath,FStringView ActiveWorkerPackagePath)
```

AST · строки 559–651

```
561 Объявляет — FCbObject VersionObject;
563 Объявляет — TStringBuilder<256> VersionPath(InPlace, ActiveTargetReceiptPath, TEXTVIEW(".BuildVersion"));
564 Если (!FileManager.FileExists(*VersionPath))
566   Если (FPlatformProcess::GetBinariesSubdirectory() != HostPlatform)
568     Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Log, "The build worker is for platform '{HostPlatform}' and does not have published versions for '{Name}' at path '{TargetReceipt}'.", HostPlatform, Name, TargetReceiptPath)
571     Возвращает false
574   Записывает в VersionPath значение ActiveWorkerPackagePath
575   Вызывает VersionPath.Append(TEXTVIEW(".BuildVersion"))
577   Объявляет — FDateTime VersionFileModificationTime = FileManager.GetTimeStamp(*VersionPath);
578   Если (VersionFileModificationTime < MostRecentFileModTime)
580     Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Verbose, "Launching '{LaunchPath}' to report versions for '{Name}'...", LocalLaunchPath, Name)
583     Объявляет — TStringBuilder<256> CommandLineParams(InPlace, TEXTVIEW("-Version=\""), VersionPath, TEXTVIEW("\""));
584     Объявляет — FProcHandle WorkerProcHandle = FPlatformProcess::CreateProc( *FPaths::ConvertRelativePathToFull(FString(LocalLaunchPath)), *CommandLineParams, /*bLaunchDetached*/ true, /*bLaunchHidden*/ true, /*bLaunchReallyHidden*/ true, /*OutProcessID*/ nullptr, /*PriorityModifier*/ 0, /*OptionalWorkingDirectory*/ nullptr, /*PipeWriteChild*/ nullptr);
594     Если (!WorkerProcHandle.IsValid())
596       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Failed to launch build worker '{LaunchPath}' to report versions for '{Name}'.", LocalLaunchPath, Name)
598       Возвращает false
601     Объявляет — uint64 WorkerStartTime = FPlatformTime::Cycles64();
602     Цикл с условием — while (FPlatformProcess::IsProcRunning(WorkerProcHandle))
604       Вызывает FPlatformProcess::Sleep(0.1f)
605       Если ((Params.ShouldAbort && Params.ShouldAbort()) || (FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - WorkerStartTime) > 10))
607         Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Aborted build worker '{LaunchPath}' version reporting for '{Name}'.", LocalLaunchPath, Name)
609         Вызывает FPlatformProcess::TerminateProc(WorkerProcHandle, /*bKillTree*/ true)
610         Вызывает FPlatformProcess::CloseProc(WorkerProcHandle)
611         Возвращает false
615     Вызывает FPlatformProcess::CloseProc(WorkerProcHandle)
617     Если (FileManager.GetTimeStamp(*VersionPath) < MostRecentFileModTime)
619       Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "The build worker '{LaunchPath}' did not produce a version file for '{Name}'.", LocalLaunchPath, Name)
621       Возвращает false
626 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileReader(*VersionPath, FILEREAD_Silent)})
628   Операция — *Ar << VersionObject
630 Иначе
632   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Failed to load build worker version file '{VersionPath}' for '{Name}'.", VersionPath, Name)
634   Возвращает false
637 Записывает в BuildSystemVersion значение VersionObject["BuildSystemVersion"].AsUuid()
638 Если (!BuildSystemVersion.IsValid())
640   Вызывает UE_LOGFMT(LogTargetReceiptBuildWorker, Warning, "Invalid build worker build system version in published version file '{VersionPath}' for '{Name}'.", VersionPath, Name)
642   Возвращает false
645 Перебор — for (FCbFieldView FunctionField : VersionObject["Functions"])
647   Вызывает Functions.Emplace(FunctionField["Name"].AsString(), FunctionField["Version"].AsUuid())
650 Возвращает true
```

<a id="sym-944859"></a>

## CreateBuildWorkerFromTargetReceipt

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 653 · function

```
TOptional<UE::DerivedData::FBuildWorker> CreateBuildWorkerFromTargetReceipt(FStringView TargetReceiptPath,UE::DerivedData::IBuildWorkerRegistry & Registry,const FTargetReceiptBuildWorkerParams & Params)
```

AST · строки 653–660

```
658 Объявляет — FTargetReceiptBuildWorkerBuilder Builder(TargetReceiptPath, Params);
659 Возвращает Builder.Build(Registry)
```

<a id="sym-944860"></a>

## FTargetReceiptBuildWorkerFactory::FTargetReceiptBuildWorkerFactory

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 666 · function

```
FTargetReceiptBuildWorkerFactory::FTargetReceiptBuildWorkerFactory(FStringView TargetReceiptFilePath)
```

AST · строки 666–670

```
667 Инициализирует — : TargetReceiptPath(TargetReceiptFilePath)
669 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::DerivedData::IBuildWorkerFactory::FeatureName, this)
```

<a id="sym-944861"></a>

## FTargetReceiptBuildWorkerFactory::~FTargetReceiptBuildWorkerFactory

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 672 · function

```
FTargetReceiptBuildWorkerFactory::~FTargetReceiptBuildWorkerFactory()
```

AST · строки 672–675

```
674 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::DerivedData::IBuildWorkerFactory::FeatureName, this)
```

<a id="sym-944862"></a>

## FTargetReceiptBuildWorkerFactory::CreateWorkers

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 677 · function

```
void FTargetReceiptBuildWorkerFactory::CreateWorkers(UE::DerivedData::IBuildWorkerRegistry & Registry)
```

AST · строки 677–687

```
679 Записывает в CreateWorkerTask значение UE::Tasks::Launch(TEXT("TargetReceiptBuildWorkerFactory"), [this, &Registry] { const auto ShouldAbort = [this] { return bAborted.load(std::memory_order_relaxed); }; if (TOptional<UE::DerivedData::FBuildWorker> Worker = CreateBuildWorkerFromTargetReceipt(TargetReceiptPath, Registry, {.ShouldAbort = ShouldAbort})) { Registry.RegisterWorker(MoveTemp(*Worker), this); } })
```

<a id="sym-944863"></a>

## FTargetReceiptBuildWorkerFactory::CreateWorkers::__anon31cd8b000302

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 680 · function

```
FTargetReceiptBuildWorkerFactory::CreateWorkers::__anon31cd8b000302
```

Лямбда AST · строки 680–686

```
679 Захват лямбды — [this, &Registry]
681 Объявляет — const auto ShouldAbort = [this] { return bAborted.load(std::memory_order_relaxed); };
682 Если (TOptional<UE::DerivedData::FBuildWorker> Worker = CreateBuildWorkerFromTargetReceipt(TargetReceiptPath, Registry, {.ShouldAbort = ShouldAbort}))
684   Вызывает Registry.RegisterWorker(MoveTemp(*Worker), this)
```

<a id="sym-944864"></a>

## FTargetReceiptBuildWorkerFactory::CreateWorkers::__anon31cd8b000302::__anon31cd8b000402

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 681 · function

```
FTargetReceiptBuildWorkerFactory::CreateWorkers::__anon31cd8b000302::__anon31cd8b000402
```

Лямбда AST · строки 681–681

```
681 Захват лямбды — [this]
681 Возвращает bAborted.load(std::memory_order_relaxed)
```

<a id="sym-944865"></a>

## FTargetReceiptBuildWorkerFactory::AbortCreateWorkers

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 689 · function

```
void FTargetReceiptBuildWorkerFactory::AbortCreateWorkers()
```

AST · строки 689–693

```
691 Вызывает bAborted.store(true, std::memory_order_relaxed)
692 Вызывает CreateWorkerTask.Wait()
```

<a id="sym-944866"></a>

## FTargetReceiptBuildWorker::FTargetReceiptBuildWorker

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 702 · function

```
FTargetReceiptBuildWorker::FTargetReceiptBuildWorker(FStringView TargetReceiptFilePath)
```

AST · строки 702–707

```
704 Ветка препроцессора — #if WITH_EDITOR
705   Записывает в Factory значение MakePimpl<FTargetReceiptBuildWorkerFactory>(TargetReceiptFilePath)
```

<a id="sym-944867"></a>

## FTargetReceiptBuildWorker::~FTargetReceiptBuildWorker

Source/Developer/DesktopPlatform/Private/TargetReceiptBuildWorker.cpp, строка 709 · prototype

```
FTargetReceiptBuildWorker::~FTargetReceiptBuildWorker()
```

Явное объявление · строки 709–709

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944868"></a>

## FDesktopPlatformWindows::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 30 · function

```
bool FDesktopPlatformWindows::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Возвращает результат FileDialogShared с аргументами false, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, OutFilterIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FileDialogShared(false, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, OutFilterIndex )
```

<a id="sym-944869"></a>

## FDesktopPlatformWindows::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 35 · function

```
bool FDesktopPlatformWindows::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 35–39

```
37 Объявляет — int32 DummyFilterIndex;
38 Возвращает FileDialogShared(false, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, DummyFilterIndex )
```

<a id="sym-944870"></a>

## FDesktopPlatformWindows::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 41 · function

```
bool FDesktopPlatformWindows::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

AST · строки 41–45

```
43 Объявляет — int32 DummyFilterIndex = 0;
44 Возвращает FileDialogShared(true, ParentWindowHandle, DialogTitle, DefaultPath, DefaultFile, FileTypes, Flags, OutFilenames, DummyFilterIndex )
```

<a id="sym-944871"></a>

## FDesktopPlatformWindows::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 47 · function

```
bool FDesktopPlatformWindows::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

AST · строки 47–99

```
49 Объявляет — FScopedSystemModalMode SystemModalScope;
51 Объявляет — bool bSuccess = false;
53 Объявляет — TComPtr<IFileOpenDialog> FileDialog;
54 Если (SUCCEEDED(::CoCreateInstance(CLSID_FileOpenDialog, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&FileDialog))))
58   Объявляет — DWORD dwFlags = 0;
59   Вызывает FileDialog->GetOptions(&dwFlags)
60   Вызывает FileDialog->SetOptions(dwFlags | FOS_PICKFOLDERS)
64   Вызывает FileDialog->SetTitle(*DialogTitle)
65   Если (!DefaultPath.IsEmpty())
68     Объявляет — FString DefaultWindowsPath = FPaths::ConvertRelativePathToFull(DefaultPath);
69     Вызывает DefaultWindowsPath.ReplaceInline(TEXT("/"), TEXT("\\"), ESearchCase::CaseSensitive)
71     Объявляет — TComPtr<IShellItem> DefaultPathItem;
72     Если (SUCCEEDED(::SHCreateItemFromParsingName(*DefaultWindowsPath, nullptr, IID_PPV_ARGS(&DefaultPathItem))))
74       Вызывает FileDialog->SetFolder(DefaultPathItem)
79   Если (SUCCEEDED(FileDialog->Show((HWND)ParentWindowHandle)))
81     Объявляет — TComPtr<IShellItem> Result;
82     Если (SUCCEEDED(FileDialog->GetResult(&Result)))
84       Объявляет — PWSTR pFilePath = nullptr;
85       Если (SUCCEEDED(Result->GetDisplayName(SIGDN_FILESYSPATH, &pFilePath)))
87         Записывает в bSuccess значение true
89         Записывает в OutFolderName значение pFilePath
90         Вызывает FPaths::NormalizeDirectoryName(OutFolderName)
92         Вызывает ::CoTaskMemFree(pFilePath)
98 Возвращает bSuccess
```

<a id="sym-944872"></a>

## FDesktopPlatformWindows::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 101 · function

```
bool FDesktopPlatformWindows::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

AST · строки 101–147

```
103 Объявляет — FScopedSystemModalMode SystemModalScope;
105 Объявляет — CHOOSEFONT cf;
106 Вызывает ZeroMemory(&cf, sizeof(CHOOSEFONT))
108 Объявляет — LOGFONT lf;
109 Вызывает ZeroMemory(&lf, sizeof(LOGFONT))
111 Записывает в cf.lStructSize значение sizeof(CHOOSEFONT)
112 Записывает в cf.hwndOwner значение (HWND)ParentWindowHandle
113 Записывает в cf.lpLogFont значение &lf
114 Записывает в cf.Flags значение CF_EFFECTS | CF_SCREENFONTS
115 Объявляет — bool bSuccess = !!::ChooseFont(&cf);
116 Если ( bSuccess )
118   Объявляет — HDC DC = ::GetDC( cf.hwndOwner );
119   Объявляет — const float LogicalPixelsY = static_cast<float>(GetDeviceCaps(DC, LOGPIXELSY));
120   Объявляет — const int32 PixelHeight = static_cast<int32>((float) - lf.lfHeight * (72.0f / LogicalPixelsY));
121   Объявляет — auto FontFlags = EFontImportFlags::None;
122   Если ( lf.lfUnderline )
124     Обновляет FontFlags операцией |= с EFontImportFlags::EnableUnderline
126   Если ( lf.lfItalic )
128     Обновляет FontFlags операцией |= с EFontImportFlags::EnableItalic
130   Если ( lf.lfWeight == FW_BOLD )
132     Обновляет FontFlags операцией |= с EFontImportFlags::EnableBold
135   Записывает в OutFontName значение (const TCHAR*)lf.lfFaceName
136   Записывает в OutHeight значение (float)PixelHeight
137   Записывает в OutFlags значение FontFlags
139   Вызывает ::ReleaseDC( cf.hwndOwner, DC )
141 Иначе
143   Вызывает UE_LOGF(LogDesktopPlatform, Warning, "Error reading results of font dialog.")
146 Возвращает bSuccess
```

<a id="sym-944873"></a>

## FDesktopPlatformWindows::FileDialogShared

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 151 · function

```
CA_SUPPRESS (6262)bool FDesktopPlatformWindows::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

AST · строки 151–311

```
153 Объявляет — FScopedSystemModalMode SystemModalScope;
155 Объявляет — bool bSuccess = false;
157 Объявляет — TComPtr<IFileDialog> FileDialog;
158 Если (SUCCEEDED(::CoCreateInstance(bSave ? CLSID_FileSaveDialog : CLSID_FileOpenDialog, nullptr, CLSCTX_INPROC_SERVER, bSave ? IID_IFileSaveDialog : IID_IFileOpenDialog, IID_PPV_ARGS_Helper(&FileDialog))))
160   Если (bSave)
163     Если (!DefaultFile.IsEmpty())
165       Вызывает FileDialog->SetFileName(*FPaths::GetCleanFilename(DefaultFile))
168   Иначе
171     Если (Flags & EFileDialogFlags::Multiple)
173       Объявляет — DWORD dwFlags = 0;
174       Вызывает FileDialog->GetOptions(&dwFlags)
175       Вызывает FileDialog->SetOptions(dwFlags | FOS_ALLOWMULTISELECT)
180   Вызывает FileDialog->SetTitle(*DialogTitle)
181   Если (!DefaultPath.IsEmpty())
184     Объявляет — FString DefaultWindowsPath = FPaths::ConvertRelativePathToFull(DefaultPath);
185     Вызывает DefaultWindowsPath.ReplaceInline(TEXT("/"), TEXT("\\"), ESearchCase::CaseSensitive)
187     Объявляет — TComPtr<IShellItem> DefaultPathItem;
188     Если (SUCCEEDED(::SHCreateItemFromParsingName(*DefaultWindowsPath, nullptr, IID_PPV_ARGS(&DefaultPathItem))))
190       Вызывает FileDialog->SetFolder(DefaultPathItem)
195   Объявляет — TArray<FString> UnformattedExtensions;
196   Объявляет — TArray<COMDLG_FILTERSPEC> FileDialogFilters;
199   Вызывает FileTypes.ParseIntoArray(UnformattedExtensions, TEXT("|"), true)
201   Если (UnformattedExtensions.Num() % 2 == 0)
203     Вызывает FileDialogFilters.Reserve(UnformattedExtensions.Num() / 2)
204     Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < UnformattedExtensions.Num();)
206       Объявляет — COMDLG_FILTERSPEC& NewFilterSpec = FileDialogFilters[FileDialogFilters.AddDefaulted()];
207       Записывает в NewFilterSpec.pszName значение *UnformattedExtensions[ExtensionIndex++]
208       Записывает в NewFilterSpec.pszSpec значение *UnformattedExtensions[ExtensionIndex++]
212   Вызывает FileDialog->SetFileTypes(FileDialogFilters.Num(), FileDialogFilters.GetData())
215   Если (SUCCEEDED(FileDialog->Show((HWND)ParentWindowHandle)))
217     Записывает в OutFilterIndex значение 0
218     Если (SUCCEEDED(FileDialog->GetFileTypeIndex((UINT*)&OutFilterIndex)))
220       Обновляет OutFilterIndex операцией -= с 1
223     Объявляет — auto AddOutFilename = [&OutFilenames](const FString& InFilename) { FString& OutFilename = OutFilenames[OutFilenames.Add(InFilename)]; OutFilename = IFileManager::Get().ConvertToRelativePath(*OutFilename); FPaths::NormalizeFilename(OutFilename); };
230     Если (bSave)
232       Объявляет — TComPtr<IShellItem> Result;
233       Если (SUCCEEDED(FileDialog->GetResult(&Result)))
235         Объявляет — PWSTR pFilePath = nullptr;
236         Если (SUCCEEDED(Result->GetDisplayName(SIGDN_FILESYSPATH, &pFilePath)))
238           Записывает в bSuccess значение true
241           Объявляет — FString SaveFilePath = pFilePath;
242           Если (FileDialogFilters.IsValidIndex(OutFilterIndex))
245             Объявляет — const FString ExtensionPattern = FileDialogFilters[OutFilterIndex].pszSpec;
246             Объявляет — TArray<FString> SaveExtensions;
247             Вызывает ExtensionPattern.ParseIntoArray(SaveExtensions, TEXT(";"))
250             Объявляет — FString CleanExtension = SaveExtensions[0];
251             Если (CleanExtension == TEXT("*.*"))
253               Вызывает CleanExtension.Reset()
255             Иначе
257               Объявляет — int32 WildCardIndex = INDEX_NONE;
258               Если (CleanExtension.FindChar(TEXT('*'), WildCardIndex))
260                 Вызывает CleanExtension.RightChopInline(WildCardIndex + 1, EAllowShrinking::No)
265             Объявляет — FString SaveFileName = FPaths::GetCleanFilename(SaveFilePath);
266             Записывает в SaveFilePath значение FPaths::GetPath(SaveFilePath)
269             Если (FPaths::GetExtension(SaveFileName).IsEmpty() && !CleanExtension.IsEmpty())
271               Записывает в SaveFileName значение FPaths::SetExtension(SaveFileName, CleanExtension)
274             Обновляет SaveFilePath операцией /= с SaveFileName
276           Вызывает AddOutFilename(SaveFilePath)
278           Вызывает ::CoTaskMemFree(pFilePath)
282     Иначе
284       Объявляет — IFileOpenDialog* FileOpenDialog = static_cast<IFileOpenDialog*>(FileDialog.Get());
286       Объявляет — TComPtr<IShellItemArray> Results;
287       Если (SUCCEEDED(FileOpenDialog->GetResults(&Results)))
289         Объявляет — DWORD NumResults = 0;
290         Вызывает Results->GetCount(&NumResults)
291         Цикл — for (DWORD ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
293           Объявляет — TComPtr<IShellItem> Result;
294           Если (SUCCEEDED(Results->GetItemAt(ResultIndex, &Result)))
296             Объявляет — PWSTR pFilePath = nullptr;
297             Если (SUCCEEDED(Result->GetDisplayName(SIGDN_FILESYSPATH, &pFilePath)))
299               Записывает в bSuccess значение true
300               Вызывает AddOutFilename(pFilePath)
301               Вызывает ::CoTaskMemFree(pFilePath)
310 Возвращает bSuccess
```

<a id="sym-944874"></a>

## FDesktopPlatformWindows::FileDialogShared::__anone82b95c70102

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 224 · function

```
FDesktopPlatformWindows::FileDialogShared::__anone82b95c70102(const FString& InFilename)
```

Лямбда AST · строки 224–228

```
223 Захват лямбды — [&OutFilenames]
225 Объявляет — FString& OutFilename = OutFilenames[OutFilenames.Add(InFilename)];
226 Записывает в OutFilename значение IFileManager::Get().ConvertToRelativePath(*OutFilename)
227 Вызывает FPaths::NormalizeFilename(OutFilename)
```

<a id="sym-944875"></a>

## FDesktopPlatformWindows::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 313 · function

```
bool FDesktopPlatformWindows::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

AST · строки 313–333

```
315 Объявляет — bool bRes = false;
316 Если (IsValidRootDirectory(RootDir))
318   Объявляет — HKEY hRootKey;
319   Если (RegCreateKeyEx(HKEY_CURRENT_USER, InstallationsSubKey, 0, NULL, REG_OPTION_NON_VOLATILE, KEY_ALL_ACCESS, NULL, &hRootKey, NULL) == ERROR_SUCCESS)
321     Объявляет — FString NewIdentifier = FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensInBraces);
322     Объявляет — LRESULT SetResult = RegSetValueEx(hRootKey, *NewIdentifier, 0, REG_SZ, (const BYTE*)*RootDir, (RootDir.Len() + 1) * sizeof(TCHAR));
323     Вызывает RegCloseKey(hRootKey)
325     Если (SetResult == ERROR_SUCCESS)
327       Записывает в OutIdentifier значение NewIdentifier
328       Записывает в bRes значение true
332 Возвращает bRes
```

<a id="sym-944876"></a>

## FDesktopPlatformWindows::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 335 · function

```
void FDesktopPlatformWindows::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

AST · строки 335–392

```
338 Вызывает EnumerateLauncherEngineInstallations(OutInstallations)
341 Объявляет — HKEY hKey;
342 Если (RegOpenKeyEx(HKEY_CURRENT_USER, InstallationsSubKey, 0, KEY_ALL_ACCESS, &hKey) == ERROR_SUCCESS)
345   Объявляет — TArray<FString> UniqueDirectories;
346   Вызывает OutInstallations.GenerateValueArray(UniqueDirectories)
349   Объявляет — TArray<FString> InvalidKeys;
350   Цикл — for (::DWORD Index = 0;; Index++)
352     Объявляет — TCHAR ValueName[256];
353     Объявляет — TCHAR ValueData[MAX_PATH];
354     Объявляет — ::DWORD ValueType = 0;
355     Объявляет — ::DWORD ValueNameLength = sizeof(ValueName) / sizeof(ValueName[0]);
356     Объявляет — ::DWORD ValueDataSize = sizeof(ValueData);
358     Объявляет — LRESULT Result = RegEnumValue(hKey, Index, ValueName, &ValueNameLength, NULL, &ValueType, (BYTE*)&ValueData[0], &ValueDataSize);
359     Если (Result == ERROR_SUCCESS)
361       Объявляет — int32 ValueDataLength = ValueDataSize / sizeof(TCHAR);
362       Если (ValueDataLength > 0 && ValueData[ValueDataLength - 1] == 0)
362         Операция — ValueDataLength--
364       Объявляет — FString NormalizedInstalledDirectory = FString::ConstructFromPtrSize(ValueData, ValueDataLength);
365       Вызывает FPaths::NormalizeDirectoryName(NormalizedInstalledDirectory)
366       Вызывает FPaths::CollapseRelativeDirectories(NormalizedInstalledDirectory)
368       Если (IsValidRootDirectory(NormalizedInstalledDirectory) && !UniqueDirectories.Contains(NormalizedInstalledDirectory))
370         Вызывает OutInstallations.Add(ValueName, NormalizedInstalledDirectory)
371         Вызывает UniqueDirectories.Add(NormalizedInstalledDirectory)
373       Иначе
375         Вызывает InvalidKeys.Add(ValueName)
378     Иначе
378       Если (Result == ERROR_NO_MORE_ITEMS)
380         Выходит из ближайшего цикла или switch — break;
385   Перебор — for(const FString &InvalidKey: InvalidKeys)
387     Вызывает RegDeleteValue(hKey, *InvalidKey)
390   Вызывает RegCloseKey(hKey)
```

<a id="sym-944877"></a>

## FDesktopPlatformWindows::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 394 · function

```
bool FDesktopPlatformWindows::IsSourceDistribution(const FString & RootDir)
```

AST · строки 394–409

```
397 Объявляет — FString BuildVersionPath = RootDir / TEXT("Engine/Build/Build.version");
398 Если (!IFileManager::Get().FileExists(*BuildVersionPath))
400   Объявляет — FString GenerateProjectFilesPath = RootDir / TEXT("GenerateProjectFiles.bat");
401   Если (IFileManager::Get().FileSize(*GenerateProjectFilesPath) >= 0)
403     Возвращает true
408 Возвращает FDesktopPlatformBase::IsSourceDistribution(RootDir)
```

<a id="sym-944878"></a>

## FDesktopPlatformWindows::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 411 · function

```
bool FDesktopPlatformWindows::VerifyFileAssociations()
```

AST · строки 411–425

```
413 Объявляет — TIndirectArray<FRegistryRootedKey> Keys;
414 Вызывает GetRequiredRegistrySettings(Keys)
416 Цикл — for (int32 Idx = 0; Idx < Keys.Num(); Idx++)
418   Если (!Keys[Idx].IsUpToDate(true))
420     Возвращает false
424 Возвращает true
```

<a id="sym-944879"></a>

## FDesktopPlatformWindows::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 427 · function

```
bool FDesktopPlatformWindows::UpdateFileAssociations()
```

AST · строки 427–441

```
429 Объявляет — TIndirectArray<FRegistryRootedKey> Keys;
430 Вызывает GetRequiredRegistrySettings(Keys)
432 Цикл — for (int32 Idx = 0; Idx < Keys.Num(); Idx++)
434   Если (!Keys[Idx].Write(true))
436     Возвращает false
440 Возвращает true
```

<a id="sym-944880"></a>

## FDesktopPlatformWindows::OpenProject

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 443 · function

```
bool FDesktopPlatformWindows::OpenProject(const FString & ProjectFileName)
```

AST · строки 443–459

```
446 Объявляет — FString PlatformProjectFileName = ProjectFileName;
447 Вызывает FPaths::MakePlatformFilename(PlatformProjectFileName)
450 Объявляет — SHELLEXECUTEINFO Info;
451 Вызывает ZeroMemory(&Info, sizeof(Info))
452 Записывает в Info.cbSize значение sizeof(Info)
453 Записывает в Info.fMask значение SEE_MASK_CLASSNAME
454 Записывает в Info.lpVerb значение TEXT("open")
455 Записывает в Info.nShow значение SW_SHOWNORMAL
456 Записывает в Info.lpFile значение *PlatformProjectFileName
457 Записывает в Info.lpClass значение TEXT("Unreal.ProjectFile")
458 Возвращает ::ShellExecuteExW(&Info) != 0
```

<a id="sym-944881"></a>

## FDesktopPlatformWindows::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 461 · function

```
bool FDesktopPlatformWindows::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

AST · строки 461–478

```
463 Записывает в OutExitCode значение 1
466 Объявляет — FString UnrealBuildToolPath = GetUnrealBuildToolExecutableFilename(RootDir);
467 Если (IFileManager::Get().FileSize(*UnrealBuildToolPath) < 0)
469   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Couldn't find UnrealBuildTool at '%s'"), *UnrealBuildToolPath)
470   Возвращает false
474 Вызывает Warn->Logf(TEXT("Running %s %s"), *UnrealBuildToolPath, *Arguments)
477 Возвращает FFeedbackContextMarkup::PipeProcessOutput(Description, UnrealBuildToolPath, Arguments, Warn, &OutExitCode) && OutExitCode == 0
```

<a id="sym-944882"></a>

## FDesktopPlatformWindows::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 480 · function

```
FFeedbackContext * FDesktopPlatformWindows::GetNativeFeedbackContext()
```

AST · строки 480–484

```
482 Объявляет — static FWindowsNativeFeedbackContext FeedbackContext;
483 Возвращает &FeedbackContext
```

<a id="sym-944883"></a>

## FDesktopPlatformWindows::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 486 · function

```
FString FDesktopPlatformWindows::GetUserTempPath()
```

AST · строки 486–489

```
488 Возвращает FString(FPlatformProcess::UserTempDir())
```

<a id="sym-944884"></a>

## FDesktopPlatformWindows::GetRequiredRegistrySettings

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 491 · function

```
void FDesktopPlatformWindows::GetRequiredRegistrySettings(TIndirectArray<FRegistryRootedKey> & RootedKeys)
```

AST · строки 491–583

```
494 Объявляет — FString DefaultVersionSelectorName = FPlatformProcess::ExecutableName(false);
495 Если (!DefaultVersionSelectorName.StartsWith(TEXT("UnrealVersionSelector")))
497   Записывает в DefaultVersionSelectorName значение TEXT("UnrealVersionSelector.exe")
499 Объявляет — FString ExecutableFileName = FPaths::ConvertRelativePathToFull(FPaths::EngineDir()) / TEXT("Binaries/Win64") / DefaultVersionSelectorName;
502 Объявляет — FString InstallDir;
503 Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\EpicGames\\Unreal Engine"), TEXT("INSTALLDIR"), InstallDir) && (InstallDir.Len() > 0))
505   Объявляет — FString NormalizedInstallDir = InstallDir;
506   Вызывает FPaths::NormalizeDirectoryName(NormalizedInstallDir)
508   Объявляет — FString InstalledExecutableFileName = NormalizedInstallDir / FString("Launcher/Engine/Binaries/Win64/UnrealVersionSelector.exe");
509   Если (GetShellIntegrationVersion(InstalledExecutableFileName) == GetShellIntegrationVersion(ExecutableFileName))
511     Записывает в ExecutableFileName значение InstalledExecutableFileName
516 Вызывает FPaths::MakePlatformFilename(ExecutableFileName)
517 Объявляет — FString QuotedExecutableFileName = FString(TEXT("\"")) + ExecutableFileName + FString(TEXT("\""));
520 Объявляет — FRegistryRootedKey *UserRootExtensionKey = new FRegistryRootedKey(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Classes\\.uproject"));
521 Вызывает RootedKeys.Add(UserRootExtensionKey)
524 Объявляет — FRegistryRootedKey *RootExtensionKey = new FRegistryRootedKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Classes\\.uproject"));
525 Записывает в RootExtensionKey->Key значение MakeUnique<FRegistryKey>()
526 Вызывает RootExtensionKey->Key->SetValue(TEXT(""), TEXT("Unreal.ProjectFile"))
527 Вызывает RootedKeys.Add(RootExtensionKey)
530 Объявляет — FRegistryRootedKey *RootFileTypeKey = new FRegistryRootedKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Classes\\Unreal.ProjectFile"));
531 Записывает в RootFileTypeKey->Key значение MakeUnique<FRegistryKey>()
532 Вызывает RootFileTypeKey->Key->SetValue(TEXT(""), TEXT("Unreal Engine Project File"))
533 Вызывает RootFileTypeKey->Key->FindOrAddKey(L"DefaultIcon")->SetValue(TEXT(""), QuotedExecutableFileName)
534 Вызывает RootedKeys.Add(RootFileTypeKey)
537 Объявляет — FRegistryKey *ShellKey = RootFileTypeKey->Key->FindOrAddKey(TEXT("shell"));
540 Объявляет — FRegistryKey *ShellOpenKey = ShellKey->FindOrAddKey(TEXT("open"));
541 Вызывает ShellOpenKey->SetValue(L"", L"Open")
542 Вызывает ShellOpenKey->FindOrAddKey(L"command")->SetValue(L"", QuotedExecutableFileName + FString(TEXT(" /editor \"%1\"")))
545 Объявляет — FRegistryKey *ShellRunKey = ShellKey->FindOrAddKey(TEXT("run"));
546 Вызывает ShellRunKey->SetValue(TEXT(""), TEXT("Launch game"))
547 Вызывает ShellRunKey->SetValue(TEXT("Icon"), QuotedExecutableFileName)
548 Вызывает ShellRunKey->FindOrAddKey(L"command")->SetValue(TEXT(""), QuotedExecutableFileName + FString(TEXT(" /game \"%1\"")))
551 Объявляет — FRegistryKey *ShellProjectKey = ShellKey->FindOrAddKey(TEXT("rungenproj"));
552 Вызывает ShellProjectKey->SetValue(L"", L"Generate Visual Studio project files")
553 Вызывает ShellProjectKey->SetValue(L"Icon", QuotedExecutableFileName)
554 Вызывает ShellProjectKey->FindOrAddKey(L"command")->SetValue(TEXT(""), QuotedExecutableFileName + FString(TEXT(" /projectfiles \"%1\"")))
557 Объявляет — FRegistryKey *ShellVersionKey = ShellKey->FindOrAddKey(TEXT("switchversion"));
558 Вызывает ShellVersionKey->SetValue(TEXT(""), TEXT("Switch Unreal Engine version..."))
559 Вызывает ShellVersionKey->SetValue(TEXT("Icon"), QuotedExecutableFileName)
560 Вызывает ShellVersionKey->FindOrAddKey(L"command")->SetValue(TEXT(""), QuotedExecutableFileName + FString(TEXT(" /switchversion \"%1\"")))
563 Объявляет — const TCHAR* UserChoicePath = TEXT("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\.uproject\\UserChoice");
566 Объявляет — bool bDeleteUserChoiceKey = true;
567 Объявляет — HKEY hUserChoiceKey;
568 Если (RegOpenKeyEx(HKEY_CURRENT_USER, UserChoicePath, 0, KEY_READ, &hUserChoiceKey) == S_OK)
570   Объявляет — TCHAR ProgId[128];
571   Объявляет — ::DWORD ProgIdSize = sizeof(ProgId);
572   Объявляет — ::DWORD ProgIdType = 0;
573   Если (RegQueryValueEx(hUserChoiceKey, TEXT("Progid"), NULL, &ProgIdType, (BYTE*)ProgId, &ProgIdSize) == ERROR_SUCCESS && ProgIdType == REG_SZ)
575     Записывает в bDeleteUserChoiceKey значение (FCString::Strcmp(ProgId, TEXT("Unreal.ProjectFile")) != 0)
577   Вызывает RegCloseKey(hUserChoiceKey)
579 Если (bDeleteUserChoiceKey)
581   Вызывает RootedKeys.Add(new FRegistryRootedKey(HKEY_CURRENT_USER, UserChoicePath))
```

<a id="sym-944885"></a>

## FDesktopPlatformWindows::GetShellIntegrationVersion

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 585 · function

```
int32 FDesktopPlatformWindows::GetShellIntegrationVersion(const FString & FileName)
```

AST · строки 585–608

```
587 Объявляет — ::DWORD VersionInfoSize = GetFileVersionInfoSize(*FileName, NULL);
588 Если (VersionInfoSize != 0)
590   Объявляет — TArray<uint8> VersionInfo;
591   Вызывает VersionInfo.AddUninitialized(VersionInfoSize)
592   Если (GetFileVersionInfo(*FileName, NULL, VersionInfoSize, VersionInfo.GetData()))
594     Объявляет — TCHAR *ShellVersion;
595     Объявляет — ::UINT ShellVersionLen;
596     Если (VerQueryValue(VersionInfo.GetData(), TEXT("\\StringFileInfo\\040904b0\\ShellIntegrationVersion"), (LPVOID*)&ShellVersion, &ShellVersionLen))
598       Объявляет — TCHAR *ShellVersionEnd;
599       Объявляет — int32 Version = FCString::Strtoi(ShellVersion, &ShellVersionEnd, 10);
600       Если (*ShellVersionEnd == 0)
602         Возвращает Version
607 Возвращает 0
```

<a id="sym-944886"></a>

## FDesktopPlatformWindows::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.cpp, строка 610 · function

```
FString FDesktopPlatformWindows::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

AST · строки 610–617

```
612 Ветка препроцессора — #if !defined(UE_NO_ENGINE_OIDC) || UE_NO_ENGINE_OIDC == 0
613   Возвращает FPaths::ConvertRelativePathToFull(RootDir / TEXT("Engine/Binaries/DotNET/OidcToken/win-x64/OidcToken.exe"))
614   Ветка препроцессора — #else
615     Возвращает TEXT("OidcToken.exe")
```

<a id="sym-944887"></a>

## FDesktopPlatformWindows::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 15 · prototype

```
bool FDesktopPlatformWindows::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944869)

Комментарий исходника

```
IDesktopPlatform Implementation
```

<a id="sym-944888"></a>

## FDesktopPlatformWindows::OpenFileDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 16 · prototype

```
bool FDesktopPlatformWindows::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

[Разбор связанной реализации](symbols-0945.md#sym-944868)

<a id="sym-944889"></a>

## FDesktopPlatformWindows::SaveFileDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 17 · prototype

```
bool FDesktopPlatformWindows::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944870)

<a id="sym-944890"></a>

## FDesktopPlatformWindows::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 18 · prototype

```
bool FDesktopPlatformWindows::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944871)

<a id="sym-944891"></a>

## FDesktopPlatformWindows::OpenFontDialog

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 19 · prototype

```
bool FDesktopPlatformWindows::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

[Разбор связанной реализации](symbols-0945.md#sym-944872)

<a id="sym-944892"></a>

## FDesktopPlatformWindows::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 21 · prototype

```
bool FDesktopPlatformWindows::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944875)

<a id="sym-944893"></a>

## FDesktopPlatformWindows::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 22 · prototype

```
void FDesktopPlatformWindows::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

[Разбор связанной реализации](symbols-0945.md#sym-944876)

<a id="sym-944894"></a>

## FDesktopPlatformWindows::IsSourceDistribution

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 24 · prototype

```
bool FDesktopPlatformWindows::IsSourceDistribution(const FString & RootDir)
```

[Разбор связанной реализации](symbols-0945.md#sym-944877)

<a id="sym-944895"></a>

## FDesktopPlatformWindows::VerifyFileAssociations

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 26 · prototype

```
bool FDesktopPlatformWindows::VerifyFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944878)

<a id="sym-944896"></a>

## FDesktopPlatformWindows::UpdateFileAssociations

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 27 · prototype

```
bool FDesktopPlatformWindows::UpdateFileAssociations()
```

[Разбор связанной реализации](symbols-0945.md#sym-944879)

<a id="sym-944897"></a>

## FDesktopPlatformWindows::OpenProject

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 29 · prototype

```
bool FDesktopPlatformWindows::OpenProject(const FString & ProjectFileName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944880)

<a id="sym-944898"></a>

## FDesktopPlatformWindows::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 32 · prototype

```
bool FDesktopPlatformWindows::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

[Разбор связанной реализации](symbols-0945.md#sym-944881)

<a id="sym-944899"></a>

## FDesktopPlatformWindows::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 34 · prototype

```
FFeedbackContext * FDesktopPlatformWindows::GetNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944882)

<a id="sym-944900"></a>

## FDesktopPlatformWindows::GetUserTempPath

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 36 · prototype

```
FString FDesktopPlatformWindows::GetUserTempPath()
```

[Разбор связанной реализации](symbols-0945.md#sym-944883)

<a id="sym-944901"></a>

## FDesktopPlatformWindows::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 39 · prototype

```
FString FDesktopPlatformWindows::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944886)

<a id="sym-944902"></a>

## FDesktopPlatformWindows::FileDialogShared

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 42 · prototype

```
bool FDesktopPlatformWindows::FileDialogShared(bool bSave,const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 32](symbols-0945.md#sym-944868) · [строка 38](symbols-0945.md#sym-944869) · [строка 44](symbols-0945.md#sym-944870)

<a id="sym-944903"></a>

## FDesktopPlatformWindows::GetRequiredRegistrySettings

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 43 · prototype

```
void FDesktopPlatformWindows::GetRequiredRegistrySettings(TIndirectArray<FRegistryRootedKey> & RootedKeys)
```

[Разбор связанной реализации](symbols-0945.md#sym-944884)

<a id="sym-944904"></a>

## FDesktopPlatformWindows::GetShellIntegrationVersion

Source/Developer/DesktopPlatform/Private/Windows/DesktopPlatformWindows.h, строка 44 · prototype

```
int32 FDesktopPlatformWindows::GetShellIntegrationVersion(const FString & FileName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944885)

<a id="sym-944905"></a>

## FWindowsNativeFeedbackContext::FWindowsNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 16 · function

```
FWindowsNativeFeedbackContext::FWindowsNativeFeedbackContext()
```

AST · строки 16–26

```
17 Инициализирует — : FFeedbackContext() , Context( NULL ) , hThread( NULL ) , hCloseEvent( NULL ) , hUpdateEvent( NULL ) , Progress( 0.0f ) , bReceivedUserCancel( false ) , bShowCancelButton( false )
25 Пустое тело функции.
```

<a id="sym-944906"></a>

## FWindowsNativeFeedbackContext::~FWindowsNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 28 · function

```
FWindowsNativeFeedbackContext::~FWindowsNativeFeedbackContext()
```

Передаёт управление DestroySlowTaskWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает DestroySlowTaskWindow()
```

<a id="sym-944907"></a>

## FWindowsNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 33 · function

```
void FWindowsNativeFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами V, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Serialize(V, Verbosity, Category, -1.0)
```

<a id="sym-944908"></a>

## FWindowsNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 38 · function

```
void FWindowsNativeFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 38–53

```
40 Вызывает FFeedbackContext::Serialize(V, Verbosity, Category, Time)
43 Если (GIsSlowTask)
45   Объявляет — FScopeLock Lock(&CriticalSection);
46   Если (hThread)
48     Обновляет LogOutput операцией += с V
49     Обновляет LogOutput операцией += с TEXT("\r\n")
50     Вызывает SetEvent(hUpdateEvent)
```

<a id="sym-944909"></a>

## FWindowsNativeFeedbackContext::SerializeRecord

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 55 · function

```
void FWindowsNativeFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 55–72

```
57 Вызывает FFeedbackContext::SerializeRecord(Record)
60 Если (GIsSlowTask)
62   Объявляет — TStringBuilder<512> Message;
63   Вызывает Record.FormatMessageTo(Message)
64   Вызывает Message.Append(TEXTVIEW("\r\n"))
65   Объявляет — FScopeLock Lock(&CriticalSection);
66   Если (hThread)
68     Обновляет LogOutput операцией += с Message.ToView()
69     Вызывает SetEvent(hUpdateEvent)
```

<a id="sym-944910"></a>

## FWindowsNativeFeedbackContext::ReceivedUserCancel

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 74 · function

```
bool FWindowsNativeFeedbackContext::ReceivedUserCancel()
```

AST · строки 74–78

```
76 Объявляет — FScopeLock Lock(&CriticalSection);
77 Возвращает bReceivedUserCancel
```

<a id="sym-944911"></a>

## FWindowsNativeFeedbackContext::StartSlowTask

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 80 · function

```
void FWindowsNativeFeedbackContext::StartSlowTask(const FText & Task,bool bShouldShowCancelButton)
```

AST · строки 80–84

```
82 Вызывает FFeedbackContext::StartSlowTask( Task, bShouldShowCancelButton )
83 Вызывает CreateSlowTaskWindow(Task, bShouldShowCancelButton)
```

<a id="sym-944912"></a>

## FWindowsNativeFeedbackContext::FinalizeSlowTask

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 85 · function

```
void FWindowsNativeFeedbackContext::FinalizeSlowTask()
```

AST · строки 85–89

```
87 Вызывает FFeedbackContext::FinalizeSlowTask( )
88 Вызывает DestroySlowTaskWindow()
```

<a id="sym-944913"></a>

## FWindowsNativeFeedbackContext::ProgressReported

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 91 · function

```
void FWindowsNativeFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

AST · строки 91–101

```
93 Объявляет — FScopeLock Lock(&CriticalSection);
94 Если (hThread != NULL)
96   Записывает в Progress значение TotalProgressInterp
97   Записывает в Status значение DisplayMessage.ToString()
99   Вызывает SetEvent(hUpdateEvent)
```

<a id="sym-944914"></a>

## FWindowsNativeFeedbackContext::GetContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 103 · function

```
FContextSupplier * FWindowsNativeFeedbackContext::GetContext() const
```

AST · строки 103–106

```
105 Возвращает Context
```

<a id="sym-944915"></a>

## FWindowsNativeFeedbackContext::SetContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 108 · function

```
void FWindowsNativeFeedbackContext::SetContext(FContextSupplier * InSupplier)
```

Выполняет присваивание Context из InSupplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в Context значение InSupplier
```

<a id="sym-944916"></a>

## FWindowsNativeFeedbackContext::CreateSlowTaskWindow

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 113 · function

```
void FWindowsNativeFeedbackContext::CreateSlowTaskWindow(const FText & InStatus,bool bInShowCancelButton)
```

AST · строки 113–129

```
115 Объявляет — FScopeLock Lock(&CriticalSection);
116 Если (hThread == NULL && !GIsSilent && !FApp::IsUnattended() && !IsRunningCommandlet())
118   Записывает в Status значение InStatus.ToString()
119   Записывает в Progress значение 0.0f
120   Вызывает LogOutput.Empty()
122   Записывает в bReceivedUserCancel значение false
123   Записывает в bShowCancelButton значение bInShowCancelButton
125   Записывает в hCloseEvent значение CreateEvent(NULL, TRUE, FALSE, NULL)
126   Записывает в hUpdateEvent значение CreateEvent(NULL, FALSE, FALSE, NULL)
127   Записывает в hThread значение CreateThread(NULL, 0, &SlowTaskThreadProc, this, 0, NULL)
```

<a id="sym-944917"></a>

## FWindowsNativeFeedbackContext::DestroySlowTaskWindow

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 131 · function

```
void FWindowsNativeFeedbackContext::DestroySlowTaskWindow()
```

AST · строки 131–153

```
133 Объявляет — FScopeLock Lock(&CriticalSection);
134 Если (hThread != NULL)
136   Вызывает SetEvent(hCloseEvent)
138   Вызывает CriticalSection.Unlock()
139   Вызывает WaitForSingleObject(hThread, INFINITE)
140   Вызывает CriticalSection.Lock()
142   Вызывает CloseHandle(hThread)
143   Записывает в hThread значение NULL
145   Вызывает CloseHandle(hCloseEvent)
146   Записывает в hCloseEvent значение NULL
148   Вызывает CloseHandle(hUpdateEvent)
149   Записывает в hUpdateEvent значение NULL
151   Вызывает LogOutput.Empty()
```

<a id="sym-944918"></a>

## FWindowsNativeFeedbackContext::SlowTaskThreadProc

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 155 · function

```
DWORD FWindowsNativeFeedbackContext::SlowTaskThreadProc(void * ThreadParam)
```

AST с фрагментами · строки 155–281

```
157 Объявляет — FWindowsNativeFeedbackContext* Context = (FWindowsNativeFeedbackContext*)ThreadParam;
159 Объявляет — HINSTANCE HInstance = (HINSTANCE)GetModuleHandle(NULL);
161 Объявляет — extern APPLICATIONCORE_API HWND GetSplashScreenWindowHandle();
162 Объявляет — HWND ParentWindowHandle = GetSplashScreenWindowHandle();
164 Объявляет — WNDCLASSEX WndClassEx;
165 Вызывает ZeroMemory(&WndClassEx, sizeof(WndClassEx))
166 Записывает в WndClassEx.cbSize значение sizeof(WndClassEx)
167 Записывает в WndClassEx.style значение CS_HREDRAW | CS_VREDRAW | (Context->bShowCancelButton? 0 : CS_NOCLOSE)
168 Записывает в WndClassEx.lpfnWndProc значение &SlowTaskWindowProc
169 Записывает в WndClassEx.hIcon значение LoadIcon(HInstance, MAKEINTRESOURCE(FWindowsPlatformApplicationMisc::GetAppIcon()))
170 Записывает в WndClassEx.hCursor значение LoadCursor(NULL, IDC_ARROW)
171 Записывает в WndClassEx.hInstance значение HInstance
172 Записывает в WndClassEx.hbrBackground значение (HBRUSH)(COLOR_BTNFACE + 1)
173 Записывает в WndClassEx.lpszClassName значение TEXT("FFeedbackContextWindows")
174 Объявляет — ATOM WndClassAtom = RegisterClassEx(&WndClassEx);
176 Объявляет — NONCLIENTMETRICS NonClientMetrics;
177 Записывает в NonClientMetrics.cbSize значение sizeof(NonClientMetrics)
178 Вызывает SystemParametersInfo(SPI_GETNONCLIENTMETRICS, sizeof(NonClientMetrics), &NonClientMetrics, 0)
179 Объявляет — HANDLE hFont = CreateFontIndirect(&NonClientMetrics.lfMessageFont);
181 Объявляет — int FontHeight = -MulDiv(8, GetDeviceCaps(GetDC(NULL), LOGPIXELSY), 72);
182 Объявляет — HANDLE hLogFont = CreateFontW(FontHeight, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, ANSI_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, FIXED_PITCH | FF_MODERN, TEXT("Courier New"));
184 Объявляет — TEXTMETRIC TextMetric;
185 Объявляет — HDC hDC = CreateCompatibleDC(NULL);
186 Объявляет — HGDIOBJ hPrevObj = SelectObject(hDC, hFont);
187 Вызывает GetTextMetrics(hDC, &TextMetric)
188 Вызывает SelectObject(hDC, hPrevObj)
189 Вызывает DeleteDC(hDC)
191 Объявляет — FWindowParams Params;
192 Записывает в Params.Context значение Context
193 Записывает в Params.ScaleX значение TextMetric.tmAveCharWidth
194 Записывает в Params.ScaleY значение TextMetric.tmHeight
195 Записывает в Params.StandardW значение Params.ScaleX * 80
196 Записывает в Params.StandardH значение Params.ScaleY * 4
197 Записывает в Params.bLogVisible значение false
199 Объявляет — DWORD WindowStyle = WS_VISIBLE | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME;
201 Объявляет — RECT WindowRect;
202 Вызывает ZeroMemory(&WindowRect, sizeof(WindowRect))
203 Записывает в WindowRect.left значение (GetSystemMetrics(SM_CXSCREEN) - Params.StandardW) / 2
204 Записывает в WindowRect.top значение (GetSystemMetrics(SM_CYSCREEN) - Params.StandardH) / 2
205 Записывает в WindowRect.right значение WindowRect.left + Params.StandardW
206 Записывает в WindowRect.bottom значение WindowRect.top + Params.StandardH
207 Вызывает AdjustWindowRectEx(&WindowRect, WindowStyle, 0, 0)
209 Объявляет — const TCHAR* WindowClassName = MAKEINTATOM( WndClassAtom );
210 Объявляет — HWND hWnd = CreateWindow(WindowClassName, TEXT("Unreal Engine"), WindowStyle, WindowRect.left, WindowRect.top, WindowRect.right - WindowRect.left, WindowRect.bottom - WindowRect.top, ParentWindowHandle, NULL, HInstance, NULL);
211 Вызывает SetWindowLongPtr(hWnd, GWLP_USERDATA, (LONG_PTR)&Params)
212 Вызывает SendMessageW(hWnd, WM_SETFONT, (WPARAM)hFont, 0)
214 Объявляет — HWND hWndOpenLog = CreateWindow(WC_BUTTON, TEXT("Show log"), BS_CENTER | BS_VCENTER | BS_PUSHBUTTON | BS_TEXT | WS_CHILD | WS_VISIBLE, 10, 10, 10, 10, hWnd, (HMENU)ShowLogCtlId, HInstance, NULL);
215 Вызывает SendMessageW(hWndOpenLog, WM_SETFONT, (WPARAM)hFont, 0)
217 Объявляет — HWND hWndStatus = CreateWindow(WC_STATIC, TEXT(""), SS_CENTER | WS_CHILD | WS_VISIBLE, 10, 10, 10, 10, hWnd, (HMENU)StatusCtlId, HInstance, NULL);
218 Вызывает SendMessageW(hWndStatus, WM_SETFONT, (WPARAM)hFont, 0)
220 Объявляет — HWND hWndProgress = CreateWindowEx(0, PROGRESS_CLASS, TEXT(""), WS_CHILD | WS_VISIBLE, 10, 10, 10, 10, hWnd, (HMENU)ProgressCtlId, HInstance, NULL);
221 Вызывает SendMessageW(hWndProgress, PBM_SETRANGE32, 0, 1000)
223 Объявляет — HWND hWndLogOutput = CreateWindowEx(WS_EX_STATICEDGE, WC_EDIT, TEXT(""), ES_MULTILINE | ES_READONLY | WS_HSCROLL | WS_VSCROLL | WS_CHILD | WS_VISIBLE, 10, 10, 10, 10, hWnd, (HMENU)LogOutputCtlId, HInstance, NULL);
224 Вызывает SendMessageW(hWndLogOutput, WM_SETFONT, (WPARAM)hLogFont, 0)
226 Вызывает LayoutControls(hWnd, &Params)
227 Вызывает SetEvent(Context->hUpdateEvent)
229 Вызывает ShowWindow(hWnd, SW_SHOW)
230 Вызывает UpdateWindow(hWnd)
232 Вызывает SetForegroundWindow(hWnd)
234 Объявляет — FString PrevStatus;
235 Объявляет — float PrevProgress = 0.0f;
236 Объявляет — int32 PrevLogOutputLength = 0;
237 Цикл — for(;;)
239   Объявляет — HANDLE Handles[] = { Context->hCloseEvent, Context->hUpdateEvent };
240   Объявляет — DWORD Result = MsgWaitForMultipleObjects(2, Handles, 0, INFINITE, QS_ALLEVENTS);
241   Если (Result == WAIT_OBJECT_0)
243     Выходит из ближайшего цикла или switch — break;
245   Иначе
245     Если (Result == WAIT_OBJECT_0 + 1)
247       Объявляет — FScopeLock Lock(&Context->CriticalSection);
248       Если (Context->Status != PrevStatus)
250         Вызывает SetWindowText(hWndStatus, *Context->Status)
251         Записывает в PrevStatus значение Context->Status
253       Если (Context->Progress != PrevProgress)
255         Вызывает SendMessageW(hWndProgress, PBM_SETPOS, (int32)(Context->Progress * 1000.0f), 0)
256         Записывает в PrevProgress значение Context->Progress
258       Если (Context->LogOutput.Len() > PrevLogOutputLength)
260         Вызывает SendMessageW(hWndLogOutput, EM_SETSEL, PrevLogOutputLength, PrevLogOutputLength)
261         Вызывает SendMessageW(hWndLogOutput, EM_REPLACESEL, FALSE, (LPARAM)(*Context->LogOutput + PrevLogOutputLength))
262         Вызывает SendMessageW(hWndLogOutput, EM_SCROLLCARET, 0, 0)
263         Записывает в PrevLogOutputLength значение Context->LogOutput.Len()
267   Объявляет — MSG Msg;
268   Цикл с условием — while(PeekMessage(&Msg, NULL, 0, 0, PM_REMOVE))
270     Вызывает TranslateMessage(&Msg)
271     Вызывает DispatchMessage(&Msg)
275 Вызывает DestroyWindow(hWnd)
276 Вызывает DeleteObject(hLogFont)
277 Вызывает DeleteObject(hFont)
278 Вызывает UnregisterClass(WindowClassName, HInstance)
280 Возвращает 0
```

<a id="sym-944919"></a>

## FWindowsNativeFeedbackContext::SlowTaskWindowProc

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 283 · function

```
LRESULT CALLBACK FWindowsNativeFeedbackContext::SlowTaskWindowProc(HWND hWnd,UINT Msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 283–343

```
285 Выбор ветви — switch (Msg)
287   Ветка WM_COMMAND
288     Если (wParam == ShowLogCtlId)
290       Объявляет — FWindowParams *Params = (FWindowParams*)GetWindowLongPtr(hWnd, GWLP_USERDATA);
291       Обновляет Params->bLogVisible операцией ^= с true
293       Объявляет — RECT WindowRect;
294       Вызывает GetClientRect(hWnd, &WindowRect)
295       Записывает в WindowRect.bottom значение Params->StandardH + (Params->bLogVisible? Params->ScaleY * 10 : 0)
296       Вызывает AdjustWindowRectEx(&WindowRect, GetWindowLong(hWnd, GWL_STYLE), 0, 0)
297       Вызывает SetWindowPos(hWnd, NULL, 0, 0, WindowRect.right - WindowRect.left, WindowRect.bottom - WindowRect.top, SWP_NOZORDER | SWP_NOMOVE)
299       Вызывает SetDlgItemText(hWnd, ShowLogCtlId, Params->bLogVisible? TEXT("Hide log") : TEXT("Show log"))
301       Вызывает ShowWindow(GetDlgItem(hWnd, LogOutputCtlId), Params->bLogVisible? SW_SHOW : SW_HIDE)
302       Вызывает LayoutControls(hWnd, Params)
304     Возвращает 0
305   Ветка WM_SIZE
307     Объявляет — FWindowParams *Params = (FWindowParams*)GetWindowLongPtr(hWnd, GWLP_USERDATA);
308     Если (Params != NULL)
310       Вызывает LayoutControls(hWnd, Params)
313     Возвращает 0
314   Ветка WM_GETMINMAXINFO
316     Объявляет — FWindowParams *Params = (FWindowParams*)GetWindowLongPtr(hWnd, GWLP_USERDATA);
317     Если (Params != NULL)
319       Объявляет — RECT WindowRect;
320       Вызывает SetRect(&WindowRect, 0, 0, Params->StandardW, Params->StandardH + (Params->bLogVisible? (Params->ScaleY * 5) : 0))
321       Вызывает AdjustWindowRectEx(&WindowRect, WS_CAPTION, 0, 0)
323       Объявляет — MINMAXINFO *MinMaxInfo = (MINMAXINFO*)lParam;
324       Записывает в MinMaxInfo->ptMinTrackSize.x значение WindowRect.right - WindowRect.left
325       Записывает в MinMaxInfo->ptMinTrackSize.y значение WindowRect.bottom - WindowRect.top
327       Если (!Params->bLogVisible)
329         Записывает в MinMaxInfo->ptMaxTrackSize.y значение MinMaxInfo->ptMinTrackSize.y
333     Возвращает 0
334   Ветка WM_CLOSE
336     Объявляет — FWindowParams *Params = (FWindowParams*)GetWindowLongPtr(hWnd, GWLP_USERDATA);
337     Объявляет — FScopeLock Lock(&Params->Context->CriticalSection);
338     Записывает в Params->Context->bReceivedUserCancel значение true
340     Возвращает 0
342 Возвращает DefWindowProc(hWnd, Msg, wParam, lParam)
```

<a id="sym-944920"></a>

## FWindowsNativeFeedbackContext::LayoutControls

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.cpp, строка 345 · function

```
void FWindowsNativeFeedbackContext::LayoutControls(HWND hWnd,const FWindowParams * Params)
```

AST · строки 345–369

```
347 Объявляет — RECT ClientRect;
348 Вызывает GetClientRect(hWnd, &ClientRect)
350 Объявляет — int32 MarginW = Params->ScaleX * 2;
351 Объявляет — int32 MarginH = Params->ScaleY;
353 Объявляет — int32 SplitX = ClientRect.right - (Params->ScaleX * 15);
354 Объявляет — int32 SplitY = Params->ScaleY * 4;
356 Объявляет — int32 ButtonH = (Params->ScaleY * 7) / 4;
358 Объявляет — HWND hWndOpenLog = GetDlgItem(hWnd, ShowLogCtlId);
359 Вызывает MoveWindow(hWndOpenLog, SplitX, (SplitY - ButtonH) / 2, ClientRect.right - SplitX - MarginW, ButtonH, TRUE)
361 Объявляет — HWND hWndStatus = GetDlgItem(hWnd, StatusCtlId);
362 Вызывает MoveWindow(hWndStatus, MarginW, MarginH, SplitX - (MarginW * 2), Params->ScaleY, TRUE)
364 Объявляет — HWND hWndProgress = GetDlgItem(hWnd, ProgressCtlId);
365 Вызывает MoveWindow(hWndProgress, MarginW, MarginH + (Params->ScaleY * 3) / 2, SplitX - (MarginW * 2), (Params->ScaleY + 1) / 2, TRUE)
367 Объявляет — HWND hWndLogOutput = GetDlgItem(hWnd, LogOutputCtlId);
368 Вызывает MoveWindow(hWndLogOutput, MarginW, SplitY, ClientRect.right - MarginW * 2, ClientRect.bottom - SplitY - MarginH, TRUE)
```

<a id="sym-944921"></a>

## FWindowsNativeFeedbackContext::FWindowsNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 18 · prototype

```
FWindowsNativeFeedbackContext::FWindowsNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944905)

Комментарий исходника

```
Constructor.
```

<a id="sym-944922"></a>

## FWindowsNativeFeedbackContext::~FWindowsNativeFeedbackContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 19 · prototype

```
FWindowsNativeFeedbackContext::~FWindowsNativeFeedbackContext()
```

[Разбор связанной реализации](symbols-0945.md#sym-944906)

<a id="sym-944923"></a>

## FWindowsNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 21 · prototype

```
void FWindowsNativeFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-0945.md#sym-944907)

<a id="sym-944924"></a>

## FWindowsNativeFeedbackContext::Serialize

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 22 · prototype

```
void FWindowsNativeFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-0945.md#sym-944908)

<a id="sym-944925"></a>

## FWindowsNativeFeedbackContext::SerializeRecord

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 23 · prototype

```
void FWindowsNativeFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-0945.md#sym-944909)

<a id="sym-944926"></a>

## FWindowsNativeFeedbackContext::ReceivedUserCancel

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 25 · prototype

```
bool FWindowsNativeFeedbackContext::ReceivedUserCancel()
```

[Разбор связанной реализации](symbols-0945.md#sym-944910)

<a id="sym-944927"></a>

## FWindowsNativeFeedbackContext::StartSlowTask

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 26 · prototype

```
void FWindowsNativeFeedbackContext::StartSlowTask(const FText & Task,bool bShouldShowCancelButton=false)
```

[Разбор связанной реализации](symbols-0945.md#sym-944911)

<a id="sym-944928"></a>

## FWindowsNativeFeedbackContext::FinalizeSlowTask

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 27 · prototype

```
void FWindowsNativeFeedbackContext::FinalizeSlowTask()
```

[Разбор связанной реализации](symbols-0945.md#sym-944912)

<a id="sym-944929"></a>

## FWindowsNativeFeedbackContext::ProgressReported

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 28 · prototype

```
void FWindowsNativeFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

[Разбор связанной реализации](symbols-0945.md#sym-944913)

<a id="sym-944930"></a>

## FWindowsNativeFeedbackContext::GetContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 30 · prototype

```
FContextSupplier * FWindowsNativeFeedbackContext::GetContext() const
```

[Разбор связанной реализации](symbols-0945.md#sym-944914)

<a id="sym-944931"></a>

## FWindowsNativeFeedbackContext::SetContext

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 31 · prototype

```
void FWindowsNativeFeedbackContext::SetContext(FContextSupplier * InSupplier)
```

[Разбор связанной реализации](symbols-0945.md#sym-944915)

<a id="sym-944932"></a>

## FWindowsNativeFeedbackContext::CreateSlowTaskWindow

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 60 · prototype

```
void FWindowsNativeFeedbackContext::CreateSlowTaskWindow(const FText & InStatus,bool bInShowCancelButton)
```

[Разбор связанной реализации](symbols-0945.md#sym-944916)

<a id="sym-944933"></a>

## FWindowsNativeFeedbackContext::DestroySlowTaskWindow

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 61 · prototype

```
void FWindowsNativeFeedbackContext::DestroySlowTaskWindow()
```

[Разбор связанной реализации](symbols-0945.md#sym-944917)

<a id="sym-944934"></a>

## FWindowsNativeFeedbackContext::SlowTaskThreadProc

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 63 · prototype

```
DWORD WINAPI FWindowsNativeFeedbackContext::SlowTaskThreadProc(void * Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-944935"></a>

## FWindowsNativeFeedbackContext::SlowTaskWindowProc

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 64 · prototype

```
LRESULT CALLBACK FWindowsNativeFeedbackContext::SlowTaskWindowProc(HWND hWnd,UINT Msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0945.md#sym-944919)

<a id="sym-944936"></a>

## FWindowsNativeFeedbackContext::LayoutControls

Source/Developer/DesktopPlatform/Private/Windows/WindowsNativeFeedbackContext.h, строка 65 · prototype

```
void FWindowsNativeFeedbackContext::LayoutControls(HWND hWnd,const FWindowParams * Params)
```

[Разбор связанной реализации](symbols-0945.md#sym-944920)

<a id="sym-944937"></a>

## FRegistryValue::FRegistryValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 8 · function

```
FRegistryValue::FRegistryValue()
```

Выполняет присваивание Type из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в Type значение 0
```

<a id="sym-944938"></a>

## FRegistryValue::Set

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 13 · function

```
void FRegistryValue::Set(const FString & NewValue)
```

AST · строки 13–18

```
15 Записывает в Type значение REG_SZ
16 Вызывает Data.Reset()
17 Вызывает Data.Append((const uint8*)*NewValue, (NewValue.Len() + 1) * sizeof(TCHAR))
```

<a id="sym-944939"></a>

## FRegistryValue::Set

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 20 · function

```
void FRegistryValue::Set(uint32 NewValue)
```

AST · строки 20–25

```
22 Записывает в Type значение REG_DWORD
23 Вызывает Data.Reset()
24 Вызывает Data.Append((const uint8*)&NewValue, sizeof(uint32))
```

<a id="sym-944940"></a>

## FRegistryValue::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 27 · function

```
bool FRegistryValue::Read(HKEY hKey,const FString & Name)
```

AST · строки 27–47

```
30 Объявляет — DWORD ValueType;
31 Объявляет — DWORD ValueDataLength = 0;
32 Если (RegQueryValueEx(hKey, *Name, NULL, &ValueType, NULL, &ValueDataLength) != ERROR_SUCCESS)
34   Возвращает false
36 Записывает в Type значение (uint32)ValueType
39 Вызывает Data.SetNum(ValueDataLength)
40 Если (RegQueryValueEx(hKey, *Name, NULL, NULL, Data.GetData(), &ValueDataLength) != ERROR_SUCCESS || ValueDataLength != Data.Num())
42   Возвращает false
46 Возвращает true
```

<a id="sym-944941"></a>

## FRegistryValue::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 49 · function

```
bool FRegistryValue::Write(HKEY hKey,const FString & Name) const
```

AST · строки 49–52

```
51 Возвращает (RegSetValueEx(hKey, *Name, 0, Type, Data.GetData(), (DWORD)Data.Num()) == ERROR_SUCCESS)
```

<a id="sym-944942"></a>

## FRegistryValue::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 54 · function

```
bool FRegistryValue::IsUpToDate(HKEY hKey,const FString & Name) const
```

AST · строки 54–58

```
56 Объявляет — FRegistryValue Other;
57 Возвращает Other.Read(hKey, Name) && Other.Type == Type && Other.Data == Data
```

<a id="sym-944943"></a>

## FRegistryKey::FRegistryKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 62 · function

```
FRegistryKey::FRegistryKey()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-944944"></a>

## FRegistryKey::~FRegistryKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 66 · function

```
FRegistryKey::~FRegistryKey()
```

AST · строки 66–76

```
68 Цикл — for (TMap<FString, FRegistryKey*>::TIterator Iter(Keys); Iter; ++Iter)
70   Операция — delete Iter.Value()
72 Цикл — for (TMap<FString, FRegistryValue*>::TIterator Iter(Values); Iter; ++Iter)
74   Операция — delete Iter.Value()
```

<a id="sym-944945"></a>

## FRegistryKey::FindOrAddKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 78 · function

```
FRegistryKey * FRegistryKey::FindOrAddKey(const FString & Name)
```

AST · строки 78–86

```
80 Объявляет — FRegistryKey *&Key = Keys.FindOrAdd(Name);
81 Если (Key == NULL)
83   Записывает в Key значение new FRegistryKey()
85 Возвращает Key
```

<a id="sym-944946"></a>

## FRegistryKey::FindOrAddValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 88 · function

```
FRegistryValue * FRegistryKey::FindOrAddValue(const FString & Name)
```

AST · строки 88–96

```
90 Объявляет — FRegistryValue *&Value = Values.FindOrAdd(Name);
91 Если (Value == NULL)
93   Записывает в Value значение new FRegistryValue()
95 Возвращает Value
```

<a id="sym-944947"></a>

## FRegistryKey::SetValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 98 · function

```
void FRegistryKey::SetValue(const FString & Name,const FString & NewValue)
```

AST · строки 98–101

```
100 Вызывает FindOrAddValue(Name)->Set(NewValue)
```

<a id="sym-944948"></a>

## FRegistryKey::SetValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 103 · function

```
void FRegistryKey::SetValue(const FString & Name,uint32 NewValue)
```

AST · строки 103–106

```
105 Вызывает FindOrAddValue(Name)->Set(NewValue)
```

<a id="sym-944949"></a>

## FRegistryKey::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 108 · function

```
bool FRegistryKey::Read(HKEY hKey)
```

AST · строки 108–139

```
111 Объявляет — TArray<FString> KeyNames;
112 Вызывает EnumerateRegistryKeys(hKey, KeyNames)
115 Цикл — for (int32 Idx = 0; Idx < KeyNames.Num(); Idx++)
117   Объявляет — FRegistryKey *Key = FindOrAddKey(KeyNames[Idx]);
118   Если (!Key->Read(hKey, KeyNames[Idx]))
120     Возвращает false
125 Объявляет — TArray<FString> ValueNames;
126 Вызывает EnumerateRegistryValues(hKey, ValueNames)
129 Цикл — for (int32 Idx = 0; Idx < ValueNames.Num(); Idx++)
131   Объявляет — FRegistryValue *Value = FindOrAddValue(ValueNames[Idx]);
132   Если (!Value->Read(hKey, ValueNames[Idx]))
134     Возвращает false
138 Возвращает true
```

<a id="sym-944950"></a>

## FRegistryKey::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 141 · function

```
bool FRegistryKey::Read(HKEY hRootKey,const FString & Path)
```

AST · строки 141–153

```
143 Объявляет — bool bRes = false;
145 Объявляет — HKEY hKey;
146 Если (RegOpenKeyEx(hRootKey, *Path, 0, KEY_READ, &hKey) == ERROR_SUCCESS)
148   Записывает в bRes значение Read(hKey)
149   Вызывает RegCloseKey(hKey)
152 Возвращает bRes
```

<a id="sym-944951"></a>

## FRegistryKey::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 155 · function

```
bool FRegistryKey::Write(HKEY hKey,bool bRemoveDifferences) const
```

AST · строки 155–205

```
158 Если (bRemoveDifferences)
161   Объявляет — TArray<FString> ValueNames;
162   Вызывает EnumerateRegistryValues(hKey, ValueNames)
165   Цикл — for (int32 Idx = 0; Idx < ValueNames.Num(); Idx++)
167     Если (!Values.Contains(ValueNames[Idx]) && RegDeleteValue(hKey, *ValueNames[Idx]) != ERROR_SUCCESS)
169       Возвращает false
174   Объявляет — TArray<FString> KeyNames;
175   Вызывает EnumerateRegistryKeys(hKey, KeyNames)
178   Цикл — for (int32 Idx = 0; Idx < KeyNames.Num(); Idx++)
180     Если (!Keys.Contains(KeyNames[Idx]) && RegDeleteTree(hKey, *KeyNames[Idx]) != ERROR_SUCCESS)
182       Возвращает false
188 Цикл — for (TMap<FString, FRegistryKey*>::TConstIterator ChildKeyIter(Keys); ChildKeyIter; ++ChildKeyIter)
190   Если (!ChildKeyIter.Value()->Write(hKey, ChildKeyIter.Key(), bRemoveDifferences))
192     Возвращает false
197 Цикл — for (TMap<FString, FRegistryValue*>::TConstIterator ChildValueIter(Values); ChildValueIter; ++ChildValueIter)
199   Если (RegSetValueEx(hKey, *ChildValueIter.Key(), 0, ChildValueIter.Value()->Type, ChildValueIter.Value()->Data.GetData(), (DWORD)ChildValueIter.Value()->Data.Num()) != ERROR_SUCCESS)
201     Возвращает false
204 Возвращает true
```

<a id="sym-944952"></a>

## FRegistryKey::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 207 · function

```
bool FRegistryKey::Write(HKEY hRootKey,const FString & Path,bool bRemoveDifferences) const
```

AST · строки 207–219

```
209 Объявляет — bool bRes = false;
211 Объявляет — HKEY hKey;
212 Если (RegCreateKeyEx(hRootKey, *Path, 0, NULL, 0, KEY_READ | KEY_WRITE, NULL, &hKey, NULL) == ERROR_SUCCESS)
214   Записывает в bRes значение Write(hKey, bRemoveDifferences)
215   Вызывает RegCloseKey(hKey)
218 Возвращает bRes
```

<a id="sym-944953"></a>

## FRegistryKey::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 221 · function

```
bool FRegistryKey::IsUpToDate(HKEY hKey,bool bRemoveDifferences) const
```

AST · строки 221–271

```
224 Если (bRemoveDifferences)
227   Объявляет — TArray<FString> ValueNames;
228   Вызывает EnumerateRegistryValues(hKey, ValueNames)
231   Цикл — for (int32 Idx = 0; Idx < ValueNames.Num(); Idx++)
233     Если (!Values.Contains(ValueNames[Idx]))
235       Возвращает false
240   Объявляет — TArray<FString> KeyNames;
241   Вызывает EnumerateRegistryKeys(hKey, KeyNames)
244   Цикл — for (int32 Idx = 0; Idx < KeyNames.Num(); Idx++)
246     Если (!Keys.Contains(KeyNames[Idx]))
248       Возвращает false
254 Цикл — for (TMap<FString, FRegistryKey*>::TConstIterator Iter(Keys); Iter; ++Iter)
256   Если (!Iter.Value()->IsUpToDate(hKey, Iter.Key(), bRemoveDifferences))
258     Возвращает false
263 Цикл — for (TMap<FString, FRegistryValue*>::TConstIterator Iter(Values); Iter; ++Iter)
265   Если (!Iter.Value()->IsUpToDate(hKey, Iter.Key()))
267     Возвращает false
270 Возвращает true
```

<a id="sym-944954"></a>

## FRegistryKey::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 273 · function

```
bool FRegistryKey::IsUpToDate(HKEY hRootKey,const FString & Path,bool bRemoveDifferences) const
```

AST · строки 273–285

```
275 Объявляет — bool bRes = false;
277 Объявляет — HKEY hKey;
278 Если (RegOpenKeyEx(hRootKey, *Path, 0, KEY_READ, &hKey) == ERROR_SUCCESS)
280   Записывает в bRes значение IsUpToDate(hKey, bRemoveDifferences)
281   Вызывает RegCloseKey(hKey)
284 Возвращает bRes
```

<a id="sym-944955"></a>

## FRegistryRootedKey::FRegistryRootedKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 289 · function

```
FRegistryRootedKey::FRegistryRootedKey(HKEY hInRootKey,const FString & InPath)
```

AST · строки 289–293

```
291 Записывает в hRootKey значение hInRootKey
292 Записывает в Path значение InPath
```

<a id="sym-944956"></a>

## FRegistryRootedKey::Exists

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 295 · function

```
bool FRegistryRootedKey::Exists() const
```

AST · строки 295–307

```
297 Объявляет — bool bRes = false;
299 Объявляет — HKEY hKey;
300 Если (RegOpenKeyEx(hRootKey, *Path, 0, KEY_READ, &hKey) == ERROR_SUCCESS)
302   Вызывает RegCloseKey(hKey)
303   Записывает в bRes значение true
306 Возвращает bRes
```

<a id="sym-944957"></a>

## FRegistryRootedKey::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 309 · function

```
bool FRegistryRootedKey::Write(bool bRemoveDifferences) const
```

AST · строки 309–321

```
311 Объявляет — bool bRes = false;
312 Если (Key)
314   Записывает в bRes значение Key->Write(hRootKey, Path, bRemoveDifferences)
316 Иначе
318   Записывает в bRes значение (!Exists() || RegDeleteKeyEx(hRootKey, *Path, 0, 0) == ERROR_SUCCESS)
320 Возвращает bRes
```

<a id="sym-944958"></a>

## FRegistryRootedKey::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 323 · function

```
bool FRegistryRootedKey::IsUpToDate(bool bRemoveDifferences) const
```

AST · строки 323–335

```
325 Объявляет — bool bRes = false;
326 Если (Key)
328   Записывает в bRes значение Key->IsUpToDate(hRootKey, Path, bRemoveDifferences)
330 Иначе
332   Записывает в bRes значение !Exists()
334 Возвращает bRes
```

<a id="sym-944959"></a>

## EnumerateRegistryKeys

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 339 · function

```
bool EnumerateRegistryKeys(HKEY hKey,TArray<FString> & OutNames)
```

AST · строки 339–361

```
341 Цикл — for (DWORD Index = 0;; Index++)
344   Объявляет — TCHAR KeyName[256];
345   Объявляет — DWORD KeyNameLength = sizeof(KeyName) / sizeof(KeyName[0]);
347   Объявляет — LONG Result = RegEnumKeyEx(hKey, Index, KeyName, &KeyNameLength, NULL, NULL, NULL, NULL);
348   Если (Result == ERROR_NO_MORE_ITEMS)
350     Выходит из ближайшего цикла или switch — break;
352   Иначе
352     Если (Result != ERROR_SUCCESS)
354       Возвращает false
358   Вызывает OutNames.Add(KeyName)
360 Возвращает true
```

<a id="sym-944960"></a>

## EnumerateRegistryValues

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.cpp, строка 363 · function

```
bool EnumerateRegistryValues(HKEY hKey,TArray<FString> & OutNames)
```

AST · строки 363–385

```
365 Цикл — for (DWORD Index = 0;; Index++)
368   Объявляет — wchar_t ValueName[256];
369   Объявляет — DWORD ValueNameLength = sizeof(ValueName) / sizeof(ValueName[0]);
371   Объявляет — LONG Result = RegEnumValue(hKey, Index, ValueName, &ValueNameLength, NULL, NULL, NULL, NULL);
372   Если (Result == ERROR_NO_MORE_ITEMS)
374     Выходит из ближайшего цикла или switch — break;
376   Иначе
376     Если (Result != ERROR_SUCCESS)
378       Возвращает false
382   Вызывает OutNames.Add(ValueName)
384 Возвращает true
```

<a id="sym-944961"></a>

## FRegistryValue::FRegistryValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 17 · prototype

```
FRegistryValue::FRegistryValue()
```

[Разбор связанной реализации](symbols-0945.md#sym-944937)

<a id="sym-944962"></a>

## FRegistryValue::Set

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 19 · prototype

```
void FRegistryValue::Set(const FString & NewValue)
```

[Разбор связанной реализации](symbols-0945.md#sym-944938)

<a id="sym-944963"></a>

## FRegistryValue::Set

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 20 · prototype

```
void FRegistryValue::Set(uint32 NewValue)
```

[Разбор связанной реализации](symbols-0945.md#sym-944939)

<a id="sym-944964"></a>

## FRegistryValue::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 22 · prototype

```
bool FRegistryValue::Read(HKEY hKey,const FString & Name)
```

[Разбор связанной реализации](symbols-0945.md#sym-944940)

<a id="sym-944965"></a>

## FRegistryValue::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 23 · prototype

```
bool FRegistryValue::Write(HKEY hKey,const FString & Name) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944941)

<a id="sym-944966"></a>

## FRegistryValue::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 24 · prototype

```
bool FRegistryValue::IsUpToDate(HKEY hKey,const FString & Name) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944942)

<a id="sym-944967"></a>

## FRegistryKey::FRegistryKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 32 · prototype

```
FRegistryKey::FRegistryKey()
```

[Разбор связанной реализации](symbols-0945.md#sym-944943)

<a id="sym-944968"></a>

## FRegistryKey::~FRegistryKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 33 · prototype

```
FRegistryKey::~FRegistryKey()
```

[Разбор связанной реализации](symbols-0945.md#sym-944944)

<a id="sym-944969"></a>

## FRegistryKey::FindOrAddKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 35 · prototype

```
FRegistryKey * FRegistryKey::FindOrAddKey(const FString & Name)
```

[Разбор связанной реализации](symbols-0945.md#sym-944945)

<a id="sym-944970"></a>

## FRegistryKey::FindOrAddValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 36 · prototype

```
FRegistryValue * FRegistryKey::FindOrAddValue(const FString & Name)
```

[Разбор связанной реализации](symbols-0945.md#sym-944946)

<a id="sym-944971"></a>

## FRegistryKey::SetValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 38 · prototype

```
void FRegistryKey::SetValue(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-0945.md#sym-944947)

<a id="sym-944972"></a>

## FRegistryKey::SetValue

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 39 · prototype

```
void FRegistryKey::SetValue(const FString & Name,uint32 Value)
```

[Разбор связанной реализации](symbols-0945.md#sym-944948)

<a id="sym-944973"></a>

## FRegistryKey::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 41 · prototype

```
bool FRegistryKey::Read(HKEY hKey)
```

[Разбор связанной реализации](symbols-0945.md#sym-944949)

<a id="sym-944974"></a>

## FRegistryKey::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 42 · prototype

```
bool FRegistryKey::Read(HKEY hKey,const FString & Path)
```

[Разбор связанной реализации](symbols-0945.md#sym-944950)

<a id="sym-944975"></a>

## FRegistryKey::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 44 · prototype

```
bool FRegistryKey::Write(HKEY hKey,bool bRemoveDifferences) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944951)

<a id="sym-944976"></a>

## FRegistryKey::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 45 · prototype

```
bool FRegistryKey::Write(HKEY hKey,const FString & Path,bool bRemoveDifferences) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944952)

<a id="sym-944977"></a>

## FRegistryKey::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 47 · prototype

```
bool FRegistryKey::IsUpToDate(HKEY hKey,bool bRemoveDifferences) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944953)

<a id="sym-944978"></a>

## FRegistryKey::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 48 · prototype

```
bool FRegistryKey::IsUpToDate(HKEY hKey,const FString & Path,bool bRemoveDifferences) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944954)

<a id="sym-944979"></a>

## FRegistryRootedKey::FRegistryRootedKey

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 57 · prototype

```
FRegistryRootedKey::FRegistryRootedKey(HKEY hInKeyRoot,const FString & InPath)
```

[Разбор связанной реализации](symbols-0945.md#sym-944955)

<a id="sym-944980"></a>

## FRegistryRootedKey::Exists

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 59 · prototype

```
bool FRegistryRootedKey::Exists() const
```

[Разбор связанной реализации](symbols-0945.md#sym-944956)

<a id="sym-944981"></a>

## FRegistryRootedKey::Read

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 61 · prototype

```
bool FRegistryRootedKey::Read()
```

Реализация для этой записи пока не установлена.

<a id="sym-944982"></a>

## FRegistryRootedKey::Write

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 62 · prototype

```
bool FRegistryRootedKey::Write(bool bRemoveDifferences) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944957)

<a id="sym-944983"></a>

## FRegistryRootedKey::IsUpToDate

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 63 · prototype

```
bool FRegistryRootedKey::IsUpToDate(bool bRemoveDifferences) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944958)

<a id="sym-944984"></a>

## EnumerateRegistryKeys

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 66 · prototype

```
bool EnumerateRegistryKeys(HKEY hKey,TArray<FString> & OutNames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944959)

<a id="sym-944985"></a>

## EnumerateRegistryValues

Source/Developer/DesktopPlatform/Private/Windows/WindowsRegistry.h, строка 67 · prototype

```
bool EnumerateRegistryValues(HKEY hKey,TArray<FString> & OutNames)
```

[Разбор связанной реализации](symbols-0945.md#sym-944960)

<a id="sym-944986"></a>

## FDesktopPlatformModule::StartupModule

Source/Developer/DesktopPlatform/Public/DesktopPlatformModule.h, строка 15 · prototype

```
void FDesktopPlatformModule::StartupModule()
```

[Разбор связанной реализации](symbols-0945.md#sym-944652)

<a id="sym-944987"></a>

## FDesktopPlatformModule::ShutdownModule

Source/Developer/DesktopPlatform/Public/DesktopPlatformModule.h, строка 16 · prototype

```
void FDesktopPlatformModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0945.md#sym-944653)

<a id="sym-944988"></a>

## FDesktopPlatformModule::Get

Source/Developer/DesktopPlatform/Public/DesktopPlatformModule.h, строка 18 · function

```
IDesktopPlatform * FDesktopPlatformModule::Get()
```

AST · строки 18–22

```
20 Объявляет — FDesktopPlatformModule& DesktopPlatformModule = FModuleManager::Get().LoadModuleChecked<FDesktopPlatformModule>("DesktopPlatform");
21 Возвращает DesktopPlatformModule.GetSingleton()
```

<a id="sym-944989"></a>

## FDesktopPlatformModule::TryGet

Source/Developer/DesktopPlatform/Public/DesktopPlatformModule.h, строка 24 · function

```
IDesktopPlatform * FDesktopPlatformModule::TryGet()
```

AST · строки 24–31

```
26 Если (FDesktopPlatformModule* DesktopPlatformModule = FModuleManager::Get().LoadModulePtr<FDesktopPlatformModule>("DesktopPlatform"))
28   Возвращает DesktopPlatformModule->GetSingleton()
30 Возвращает nullptr
```

<a id="sym-944990"></a>

## FDesktopPlatformModule::GetSingleton

Source/Developer/DesktopPlatform/Public/DesktopPlatformModule.h, строка 34 · function

```
IDesktopPlatform * FDesktopPlatformModule::GetSingleton() const
```

AST · строки 34–34

```
34 Возвращает DesktopPlatform
```

<a id="sym-944991"></a>

## FScopedSystemModalMode::FScopedSystemModalMode

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 53 · function

```
FScopedSystemModalMode::FScopedSystemModalMode()
```

AST · строки 53–58

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает FCoreDelegates::PreModal.Broadcast()
```

<a id="sym-944992"></a>

## FScopedSystemModalMode::~FScopedSystemModalMode

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 60 · function

```
FScopedSystemModalMode::~FScopedSystemModalMode()
```

AST · строки 60–65

```
62 Ветка препроцессора — #if WITH_EDITOR
63   Вызывает FCoreDelegates::PostModal.Broadcast()
```

<a id="sym-944993"></a>

## IDesktopPlatform::~IDesktopPlatform

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 86 · prototype

```
IDesktopPlatform::~IDesktopPlatform()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-944994"></a>

## IDesktopPlatform::OpenFileDialog

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 100 · prototype

```
bool IDesktopPlatform::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944995"></a>

## IDesktopPlatform::OpenFileDialog

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 115 · prototype

```
bool IDesktopPlatform::OpenFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames,int32 & OutFilterIndex)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944996"></a>

## IDesktopPlatform::SaveFileDialog

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 129 · prototype

```
bool IDesktopPlatform::SaveFileDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,const FString & DefaultFile,const FString & FileTypes,uint32 Flags,TArray<FString> & OutFilenames)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944997"></a>

## IDesktopPlatform::OpenDirectoryDialog

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 140 · prototype

```
bool IDesktopPlatform::OpenDirectoryDialog(const void * ParentWindowHandle,const FString & DialogTitle,const FString & DefaultPath,FString & OutFolderName)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944998"></a>

## IDesktopPlatform::OpenFontDialog

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 151 · prototype

```
bool IDesktopPlatform::OpenFontDialog(const void * ParentWindowHandle,FString & OutFontName,float & OutHeight,EFontImportFlags & OutFlags)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-944999"></a>

## IDesktopPlatform::GetEngineDescription

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 158 · prototype

```
FString IDesktopPlatform::GetEngineDescription(const FString & Identifier)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945000"></a>

## IDesktopPlatform::GetCurrentEngineIdentifier

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 165 · prototype

```
FString IDesktopPlatform::GetCurrentEngineIdentifier()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

