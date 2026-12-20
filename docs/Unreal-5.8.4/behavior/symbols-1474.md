# Записи 1473001–1474000

[По модулям](README.md) · [Предыдущий том](symbols-1473.md) · [Следующий том](symbols-1475.md)

<a id="sym-1473001"></a>

## UE::MovieScene::Private::TTypeErasedPropertyValueImpl::TTypeErasedPropertyValueImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 74 · function

```
UE::MovieScene::Private::TTypeErasedPropertyValueImpl::TTypeErasedPropertyValueImpl(U && In)
```

AST · строки 74–78

```
75 Инициализирует — : Value(Forward<U>(In))
77 Записывает в this->SizeofT значение sizeof(U)
```

<a id="sym-1473002"></a>

## UE::MovieScene::Private::TTypeErasedPropertyValueImpl::Copy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 79 · function

```
TInlineValue<ITypeErasedPropertyValueImpl> UE::MovieScene::Private::TTypeErasedPropertyValueImpl::Copy() const
```

AST · строки 79–82

```
81 Возвращает TInlineValue<ITypeErasedPropertyValueImpl>(*this)
```

<a id="sym-1473003"></a>

## UE::MovieScene::Private::TTypeErasedPropertyValueImpl::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 83 · function

```
const void * UE::MovieScene::Private::TTypeErasedPropertyValueImpl::Get() const
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 83–86

```
85 Возвращает &Value
```

<a id="sym-1473004"></a>

## UE::MovieScene::Private::TTypeErasedPropertyPtrImpl::TTypeErasedPropertyPtrImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 97 · function

```
UE::MovieScene::Private::TTypeErasedPropertyPtrImpl::TTypeErasedPropertyPtrImpl(T * In)
```

AST · строки 97–101

```
98 Инициализирует — : Value(In)
100 Записывает в this->SizeofT значение sizeof(T)
```

<a id="sym-1473005"></a>

## UE::MovieScene::Private::TTypeErasedPropertyPtrImpl::Copy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 102 · function

```
TInlineValue<ITypeErasedPropertyValueImpl> UE::MovieScene::Private::TTypeErasedPropertyPtrImpl::Copy() const
```

AST · строки 102–107

```
104 Возвращает TInlineValue<ITypeErasedPropertyValueImpl>( TTypeErasedPropertyValueImpl<T>(*static_cast<T*>(Value)) )
```

<a id="sym-1473006"></a>

## UE::MovieScene::Private::TTypeErasedPropertyPtrImpl::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 108 · function

```
const void * UE::MovieScene::Private::TTypeErasedPropertyPtrImpl::Get() const
```

AST · строки 108–111

```
110 Возвращает Value
```

<a id="sym-1473007"></a>

## UE::MovieScene::FSourcePropertyValue::FSourcePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 131 · function

```
UE::MovieScene::FSourcePropertyValue::FSourcePropertyValue()
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-1473008"></a>

## UE::MovieScene::FSourcePropertyValue::FSourcePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 138 · prototype

```
UE::MovieScene::FSourcePropertyValue::FSourcePropertyValue(FSourcePropertyValue &&)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473009"></a>

## UE::MovieScene::FSourcePropertyValue::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 139 · prototype

```
FSourcePropertyValue & UE::MovieScene::FSourcePropertyValue::operator =(FSourcePropertyValue &&)
```

Явное объявление · строки 139–139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473010"></a>

## UE::MovieScene::FSourcePropertyValue::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 145 · function

```
UE::MovieScene::FSourcePropertyValue::operator bool() const
```

Возвращает результат Value.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–148

```
147 Возвращает Value.IsValid()
```

<a id="sym-1473011"></a>

## UE::MovieScene::FSourcePropertyValue::FromAddress

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 157 · function

```
FSourcePropertyValue UE::MovieScene::FSourcePropertyValue::FromAddress(const void * Ptr,const FProperty & Property)
```

AST · строки 157–164

```
159 Возвращает FSourcePropertyValue { TInlineValue<Private::ITypeErasedPropertyConstValueImpl>( Private::FTypeErasedConstPropertyPtrBase(Ptr, Property.GetSize()) ) }
```

<a id="sym-1473012"></a>

## UE::MovieScene::FSourcePropertyValue::FromValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 174 · function

```
FSourcePropertyValue UE::MovieScene::FSourcePropertyValue::FromValue(T && Value)
```

AST · строки 174–181

```
176 Возвращает FSourcePropertyValue{ TInlineValue<Private::ITypeErasedPropertyConstValueImpl>( Private::TTypeErasedPropertyValueImpl<typename TDecay<T>::Type>(Forward<T>(Value)) ) }
```

<a id="sym-1473013"></a>

## UE::MovieScene::FSourcePropertyValue::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 186 · function

```
const void * UE::MovieScene::FSourcePropertyValue::Get() const
```

AST · строки 186–189

```
188 Возвращает Value.IsValid() ? Value->Get() : nullptr
```

<a id="sym-1473014"></a>

## UE::MovieScene::FSourcePropertyValue::Cast

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 197 · function

```
const T * UE::MovieScene::FSourcePropertyValue::Cast() const
```

AST · строки 197–203

```
199 Объявляет — const T* Address = static_cast<const T*>(Get());
201 Вызывает check(!Address || Value->SizeofT == sizeof(T))
202 Возвращает Address
```

<a id="sym-1473015"></a>

## UE::MovieScene::FSourcePropertyValue::FSourcePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 207 · function

```
UE::MovieScene::FSourcePropertyValue::FSourcePropertyValue(TInlineValue<Private::ITypeErasedPropertyConstValueImpl> && InValue)
```

AST · строки 207–210

```
208 Инициализирует — : Value(MoveTemp(InValue))
209 Пустое тело функции.
```

<a id="sym-1473016"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 229 · function

```
UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef(const T * Ptr)
```

AST · строки 229–232

```
230 Инициализирует — : Value(Private::TTypeErasedPropertyPtrImpl<const T>(Ptr))
231 Пустое тело функции.
```

<a id="sym-1473017"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 239 · function

```
UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef(T && InValue)
```

AST · строки 239–242

```
240 Инициализирует — : Value(Private::TTypeErasedPropertyValueImpl<T>(Forward<T>(InValue)))
241 Пустое тело функции.
```

<a id="sym-1473018"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 248 · prototype

```
UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef(FIntermediatePropertyValueConstRef &&)
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473019"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 249 · prototype

```
FIntermediatePropertyValueConstRef & UE::MovieScene::FIntermediatePropertyValueConstRef::operator =(FIntermediatePropertyValueConstRef &&)
```

Явное объявление · строки 249–249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473020"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 255 · prototype

```
UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef(const FIntermediatePropertyValueConstRef &)
```

Явное объявление · строки 255–255

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473021"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 256 · prototype

```
FIntermediatePropertyValueConstRef & UE::MovieScene::FIntermediatePropertyValueConstRef::operator =(const FIntermediatePropertyValueConstRef &)
```

Явное объявление · строки 256–256

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1473022"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::Copy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 262 · prototype

```
FIntermediatePropertyValue UE::MovieScene::FIntermediatePropertyValueConstRef::Copy() const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473037)

Комментарий исходника

```
Copy this value into a new instance.
```

<a id="sym-1473023"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 268 · function

```
const void * UE::MovieScene::FIntermediatePropertyValueConstRef::Get() const
```

Возвращает результат Value->Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает Value->Get()
```

<a id="sym-1473024"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::Cast

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 279 · function

```
const T * UE::MovieScene::FIntermediatePropertyValueConstRef::Cast() const
```

AST · строки 279–285

```
281 Вызывает check(Value->SizeofT == sizeof(T))
283 Объявляет — const T* Address = static_cast<const T*>(Get());
284 Возвращает Address
```

<a id="sym-1473025"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 289 · function

```
UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef()
```

AST · строки 289–291

```
290 Пустое тело функции.
```

<a id="sym-1473026"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 293 · function

```
UE::MovieScene::FIntermediatePropertyValueConstRef::FIntermediatePropertyValueConstRef(TInlineValue<Private::ITypeErasedPropertyValueImpl> && InValue)
```

AST · строки 293–296

```
294 Инициализирует — : Value(MoveTemp(InValue))
295 Пустое тело функции.
```

<a id="sym-1473027"></a>

## UE::MovieScene::FIntermediatePropertyValue::FIntermediatePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 312 · prototype

```
UE::MovieScene::FIntermediatePropertyValue::FIntermediatePropertyValue(FIntermediatePropertyValue &&)
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473028"></a>

## UE::MovieScene::FIntermediatePropertyValue::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 313 · prototype

```
FIntermediatePropertyValue & UE::MovieScene::FIntermediatePropertyValue::operator =(FIntermediatePropertyValue &&)
```

Явное объявление · строки 313–313

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473029"></a>

## UE::MovieScene::FIntermediatePropertyValue::FIntermediatePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 318 · prototype

```
UE::MovieScene::FIntermediatePropertyValue::FIntermediatePropertyValue(const FIntermediatePropertyValue &)
```

Явное объявление · строки 318–318

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473030"></a>

## UE::MovieScene::FIntermediatePropertyValue::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 319 · prototype

```
FIntermediatePropertyValue & UE::MovieScene::FIntermediatePropertyValue::operator =(const FIntermediatePropertyValue &)
```

Явное объявление · строки 319–319

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1473031"></a>

## UE::MovieScene::FIntermediatePropertyValue::FromValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 329 · function

```
FIntermediatePropertyValue UE::MovieScene::FIntermediatePropertyValue::FromValue(T && In)
```

AST · строки 329–336

```
331 Возвращает FIntermediatePropertyValue { TInlineValue<Private::ITypeErasedPropertyValueImpl>( Private::TTypeErasedPropertyValueImpl<typename TDecay<T>::Type>(Forward<T>(In)) ) }
```

<a id="sym-1473032"></a>

## UE::MovieScene::FIntermediatePropertyValue::FromAddress

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 346 · function

```
FIntermediatePropertyValue UE::MovieScene::FIntermediatePropertyValue::FromAddress(T * Ptr)
```

AST · строки 346–353

```
348 Возвращает FIntermediatePropertyValue { TInlineValue<Private::ITypeErasedPropertyValueImpl>( Private::TTypeErasedPropertyPtrImpl<T>(Ptr) ) }
```

<a id="sym-1473033"></a>

## UE::MovieScene::FIntermediatePropertyValue::Copy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 359 · function

```
FIntermediatePropertyValue UE::MovieScene::FIntermediatePropertyValue::Copy() const
```

AST · строки 359–362

```
361 Возвращает FIntermediatePropertyValue(Value->Copy())
```

<a id="sym-1473034"></a>

## UE::MovieScene::FIntermediatePropertyValue::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 372 · function

```
void * UE::MovieScene::FIntermediatePropertyValue::Get()
```

AST · строки 372–375

```
374 Возвращает const_cast<void*>(Value->Get())
```

<a id="sym-1473035"></a>

## UE::MovieScene::FIntermediatePropertyValue::Cast

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 383 · function

```
T * UE::MovieScene::FIntermediatePropertyValue::Cast()
```

AST · строки 383–389

```
385 Вызывает check(Value->SizeofT == sizeof(T))
387 Объявляет — T* Address = static_cast<T*>(Get());
388 Возвращает Address
```

<a id="sym-1473036"></a>

## UE::MovieScene::FIntermediatePropertyValue::FIntermediatePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 394 · function

```
UE::MovieScene::FIntermediatePropertyValue::FIntermediatePropertyValue(TInlineValue<Private::ITypeErasedPropertyValueImpl> && InValue)
```

AST · строки 394–397

```
395 Инициализирует — : FIntermediatePropertyValueConstRef(MoveTemp(InValue))
396 Пустое тело функции.
```

<a id="sym-1473037"></a>

## UE::MovieScene::FIntermediatePropertyValueConstRef::Copy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 400 · function

```
FIntermediatePropertyValue UE::MovieScene::FIntermediatePropertyValueConstRef::Copy() const
```

AST · строки 400–403

```
402 Возвращает FIntermediatePropertyValue(Value->Copy())
```

<a id="sym-1473038"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 41 · function

```
FInterrogationChannelInfo & UE::MovieScene::FSparseInterrogationChannelInfo::Get(FInterrogationChannel Channel)
```

Возвращает результат ChannelInfo.FindOrAdd с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает ChannelInfo.FindOrAdd(Channel)
```

<a id="sym-1473039"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 42 · function

```
const FInterrogationChannelInfo & UE::MovieScene::FSparseInterrogationChannelInfo::Get(FInterrogationChannel Channel) const
```

Возвращает результат ChannelInfo.FindChecked с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает ChannelInfo.FindChecked(Channel)
```

<a id="sym-1473040"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::Find

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 44 · function

```
FInterrogationChannelInfo * UE::MovieScene::FSparseInterrogationChannelInfo::Find(FInterrogationChannel Channel)
```

Возвращает результат ChannelInfo.Find с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает ChannelInfo.Find(Channel)
```

<a id="sym-1473041"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::Find

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 45 · function

```
const FInterrogationChannelInfo * UE::MovieScene::FSparseInterrogationChannelInfo::Find(FInterrogationChannel Channel) const
```

Возвращает результат ChannelInfo.Find с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ChannelInfo.Find(Channel)
```

<a id="sym-1473042"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::FindObject

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 47 · function

```
UObject * UE::MovieScene::FSparseInterrogationChannelInfo::FindObject(FInterrogationChannel Channel) const
```

AST · строки 47–50

```
49 Возвращает ChannelInfo.FindRef(Channel).WeakObject.Get()
```

<a id="sym-1473043"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::FindParent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 52 · function

```
FInterrogationChannel UE::MovieScene::FSparseInterrogationChannelInfo::FindParent(FInterrogationChannel Channel) const
```

AST · строки 52–55

```
54 Возвращает ChannelInfo.FindRef(Channel).ParentChannel
```

<a id="sym-1473044"></a>

## UE::MovieScene::FSparseInterrogationChannelInfo::Empty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 57 · function

```
void UE::MovieScene::FSparseInterrogationChannelInfo::Empty()
```

Передаёт управление ChannelInfo.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает ChannelInfo.Empty()
```

<a id="sym-1473045"></a>

## UE::MovieScene::IInterrogationExtension::GetExtensionID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 70 · prototype

```
TEntitySystemLinkerExtensionID<IInterrogationExtension> UE::MovieScene::IInterrogationExtension::GetExtensionID()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468353)

<a id="sym-1473046"></a>

## UE::MovieScene::IInterrogationExtension::GetSparseChannelInfo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 72 · prototype

```
const FSparseInterrogationChannelInfo & UE::MovieScene::IInterrogationExtension::GetSparseChannelInfo() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473047"></a>

## UE::MovieScene::IInterrogationExtension::GetHierarchy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 74 · prototype

```
const FMovieSceneSequenceHierarchy * UE::MovieScene::IInterrogationExtension::GetHierarchy() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473048"></a>

## UE::MovieScene::IInterrogationExtension::~IInterrogationExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInterrogation.h, строка 78 · prototype

```
UE::MovieScene::IInterrogationExtension::~IInterrogationExtension()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473049"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::FEntitySystemMaybeAtomicInt32

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 32 · prototype

```
UE::MovieScene::FEntitySystemMaybeAtomicInt32::FEntitySystemMaybeAtomicInt32()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473050"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::FEntitySystemMaybeAtomicInt32

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 33 · function

```
UE::MovieScene::FEntitySystemMaybeAtomicInt32::FEntitySystemMaybeAtomicInt32(int32 Payload)
```

AST · строки 33–33

```
33 Инициализирует — : Payload(Payload)
33 Пустое тело функции.
```

<a id="sym-1473051"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::Load

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 35 · function

```
int32 UE::MovieScene::FEntitySystemMaybeAtomicInt32::Load(EEntityThreadingModel ThreadingModel) const
```

AST · строки 35–45

```
37 Если (EEntityThreadingModel::NoThreading == ThreadingModel)
39   Возвращает Payload
41 Иначе
43   Возвращает FPlatformAtomics::AtomicRead(&Payload)
```

<a id="sym-1473052"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 47 · function

```
int32 UE::MovieScene::FEntitySystemMaybeAtomicInt32::Add(EEntityThreadingModel ThreadingModel,const int32 Value)
```

AST · строки 47–59

```
49 Если (EEntityThreadingModel::NoThreading == ThreadingModel)
51   Объявляет — const int32 Old = Payload;
52   Обновляет Payload операцией += с Value
53   Возвращает Old
55 Иначе
57   Возвращает FPlatformAtomics::InterlockedAdd(&Payload, Value)
```

<a id="sym-1473053"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::Sub

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 61 · function

```
int32 UE::MovieScene::FEntitySystemMaybeAtomicInt32::Sub(EEntityThreadingModel ThreadingModel,const int32 Value)
```

AST · строки 61–73

```
63 Если (EEntityThreadingModel::NoThreading == ThreadingModel)
65   Объявляет — const int32 Old = Payload;
66   Обновляет Payload операцией -= с Value
67   Возвращает Old
69 Иначе
71   Возвращает FPlatformAtomics::InterlockedAdd(&Payload, -Value)
```

<a id="sym-1473054"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::Exchange

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 75 · function

```
int32 UE::MovieScene::FEntitySystemMaybeAtomicInt32::Exchange(EEntityThreadingModel ThreadingModel,int32 Other)
```

AST · строки 75–86

```
77 Если (EEntityThreadingModel::NoThreading == ThreadingModel)
79   Вызывает Swap(Payload, Other)
80   Возвращает Other
82 Иначе
84   Возвращает FPlatformAtomics::InterlockedExchange(&Payload, Other)
```

<a id="sym-1473055"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::Increment

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 88 · function

```
int32 UE::MovieScene::FEntitySystemMaybeAtomicInt32::Increment(EEntityThreadingModel ThreadingModel)
```

AST · строки 88–98

```
90 Если (EEntityThreadingModel::NoThreading == ThreadingModel)
92   Возвращает Payload++
94 Иначе
96   Возвращает FPlatformAtomics::InterlockedIncrement(&Payload)
```

<a id="sym-1473056"></a>

## UE::MovieScene::FEntitySystemMaybeAtomicInt32::Decrement

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMaybeAtomic.h, строка 100 · function

```
int32 UE::MovieScene::FEntitySystemMaybeAtomicInt32::Decrement(EEntityThreadingModel ThreadingModel)
```

AST · строки 100–110

```
102 Если (EEntityThreadingModel::NoThreading == ThreadingModel)
104   Возвращает Payload--
106 Иначе
108   Возвращает FPlatformAtomics::InterlockedDecrement(&Payload)
```

<a id="sym-1473057"></a>

## UE::MovieScene::FMutuallyInclusiveComponentParams::FMutuallyInclusiveComponentParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 31 · function

```
UE::MovieScene::FMutuallyInclusiveComponentParams::FMutuallyInclusiveComponentParams()
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1473058"></a>

## UE::MovieScene::FComplexInclusivityFilter::FComplexInclusivityFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 50 · function

```
UE::MovieScene::FComplexInclusivityFilter::FComplexInclusivityFilter(const FComponentMask & InMask,EComplexInclusivityFilterMode InMode)
```

AST · строки 50–52

```
51 Инициализирует — : Mask(InMask), Mode(InMode)
52 Пустое тело функции.
```

<a id="sym-1473059"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 54 · function

```
uint32 UE::MovieScene::GetTypeHash(const FComplexInclusivityFilter & Filter)
```

AST · строки 54–57

```
56 Возвращает HashCombine(GetTypeHash(Filter.Mask), GetTypeHash(Filter.Mode))
```

<a id="sym-1473060"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 59 · function

```
bool UE::MovieScene::operator ==(const FComplexInclusivityFilter & A,const FComplexInclusivityFilter & B)
```

AST · строки 59–62

```
61 Возвращает A.Mask == B.Mask && A.Mode == B.Mode
```

<a id="sym-1473061"></a>

## UE::MovieScene::FComplexInclusivityFilter::All

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 64 · function

```
FComplexInclusivityFilter UE::MovieScene::FComplexInclusivityFilter::All(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 64–67

```
66 Возвращает FComplexInclusivityFilter(FComponentMask(InComponentTypes), EComplexInclusivityFilterMode::AllOf)
```

<a id="sym-1473062"></a>

## UE::MovieScene::FComplexInclusivityFilter::Any

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 69 · function

```
FComplexInclusivityFilter UE::MovieScene::FComplexInclusivityFilter::Any(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 69–72

```
71 Возвращает FComplexInclusivityFilter(FComponentMask(InComponentTypes), EComplexInclusivityFilterMode::AnyOf)
```

<a id="sym-1473063"></a>

## UE::MovieScene::FComplexInclusivityFilter::Match

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 75 · function

```
bool UE::MovieScene::FComplexInclusivityFilter::Match(FComponentMask Input) const
```

AST · строки 75–97

```
77 Выбор ветви — switch (Mode)
79   Ветка EComplexInclusivityFilterMode::AllOf
81     Объявляет — FComponentMask Temp = Mask;
82     Вызывает Temp.CombineWithBitwiseAND(Input, EBitwiseOperatorFlags::MaintainSize)
83     Возвращает Temp == Mask
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EComplexInclusivityFilterMode::AnyOf
88     Объявляет — FComponentMask Temp = Mask;
89     Вызывает Temp.CombineWithBitwiseAND(Input, EBitwiseOperatorFlags::MaintainSize)
90     Возвращает Temp.Find(true) != INDEX_NONE
92     Выходит из ближайшего цикла или switch — break;
93   Ветка default
94     Вызывает checkf(false, TEXT("Not implemented"))
95     Возвращает false
```

<a id="sym-1473064"></a>

## UE::MovieScene::FMutualComponentInitializers::Execute

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 110 · prototype

```
void UE::MovieScene::FMutualComponentInitializers::Execute(const FEntityRange & Range,const FEntityAllocationWriteContext & WriteContext) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469545)

Комментарий исходника

```
Run the mutual initializers over the specified entity range
```

<a id="sym-1473065"></a>

## UE::MovieScene::FMutualComponentInitializers::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 115 · prototype

```
void UE::MovieScene::FMutualComponentInitializers::Add(IMutualComponentInitializer * InitializerToAdd)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469543)

Комментарий исходника

```
Add a new initializer to this cache
```

<a id="sym-1473066"></a>

## UE::MovieScene::FMutualComponentInitializers::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 120 · prototype

```
void UE::MovieScene::FMutualComponentInitializers::Reset()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469544)

Комментарий исходника

```
Reset this container. Will not free memory.
```

<a id="sym-1473067"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::ComputeMutuallyInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 144 · prototype

```
int32 UE::MovieScene::FMutualInclusivityGraphCommandBuffer::ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType TypesToCompute,const FComponentMask & InMask,FComponentMask & OutMask,FMutualComponentInitializers & OutInitializers) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469546)

Комментарий исходника

```
Populate a component mask with all the necessary mutually inclusive components given an input type.
Mutual components that already existed in InMask will not be added or counted.
Can be used to populate a new mask with only the mutual components, or to add the components to an existing mask.

@param InMask           The input component type. Rules that are relevant to this type (directly or indirectly) will be applied to the output.
@param TypesToCompute   Allows computation of mandatory, optional or all rules
@param OutMask          Component mask to receieve the result. May point to the same mask as InMask in order to add the mutual components directly.
@param OutInitializers  Array to receieve initializers that must be called on the resulting entity range(s)
@return The number of new components added to OutMask. Only components that did not exist before are considered.
```

<a id="sym-1473068"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::CheckInvariants

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 149 · prototype

```
void UE::MovieScene::FMutualInclusivityGraphCommandBuffer::CheckInvariants() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469547)

Комментарий исходника

```
Check this buffer's invariants are satisfied
```

<a id="sym-1473069"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 209 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand(FSimpleCommand InSimple)
```

AST · строки 209–209

```
209 Инициализирует — : Simple(InSimple), CommandType(ECommandType::Simple)
209 Пустое тело функции.
```

<a id="sym-1473070"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 210 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand(FTypeCommand InType)
```

AST · строки 210–210

```
210 Инициализирует — : Type(InType), CommandType(ECommandType::Type)
210 Пустое тело функции.
```

<a id="sym-1473071"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 211 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand(FMatchCommand InMatch,EComplexInclusivityFilterMode Mode)
```

AST · строки 211–211

```
211 Инициализирует — : Match(InMatch), CommandType(Mode == EComplexInclusivityFilterMode::AllOf ? ECommandType::MatchAll : ECommandType::MatchAny)
211 Пустое тело функции.
```

<a id="sym-1473072"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 212 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand(FShortCircuitCommand InShortCircuit)
```

AST · строки 212–212

```
212 Инициализирует — : ShortCircuit(InShortCircuit), CommandType(ECommandType::ShortCircuit)
212 Пустое тело функции.
```

<a id="sym-1473073"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 213 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand(FIncludeCommand InInclude)
```

AST · строки 213–213

```
213 Инициализирует — : Include(InInclude), CommandType(ECommandType::Include)
213 Пустое тело функции.
```

<a id="sym-1473074"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 214 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::FCommand::FCommand(FInitializeCommand InInitialize)
```

AST · строки 214–214

```
214 Инициализирует — : Initialize(InInitialize), CommandType(ECommandType::Initialize)
214 Пустое тело функции.
```

<a id="sym-1473075"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 243 · prototype

```
void UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule(FComponentTypeID Predicate,std::initializer_list<FComponentTypeID> Dependents)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469549)

Комментарий исходника

```
Define a new rule specifying that all of Dependents should always exist if Predicate exists
```

<a id="sym-1473076"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 244 · prototype

```
void UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule(FComponentTypeID Predicate,std::initializer_list<FComponentTypeID> Dependents,FMutuallyInclusiveComponentParams && InParams)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469550)

<a id="sym-1473077"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 249 · prototype

```
void UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule(const FComplexInclusivityFilter & InFilter,std::initializer_list<FComponentTypeID> Dependents)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469551)

Комментарий исходника

```
Define a new complex rule specifying that all of Dependents should exist if InFilter is matched
```

<a id="sym-1473078"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 250 · prototype

```
void UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule(const FComplexInclusivityFilter & InFilter,std::initializer_list<FComponentTypeID> Dependents,FMutuallyInclusiveComponentParams && InParams)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469552)

<a id="sym-1473079"></a>

## UE::MovieScene::FMutualInclusivityGraph::ComputeMutuallyInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 264 · prototype

```
int32 UE::MovieScene::FMutualInclusivityGraph::ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType TypesToCompute,const FComponentMask & InMask,FComponentMask & OutMask,FMutualComponentInitializers & OutInitializers) const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469553)

Комментарий исходника

```
Populate a component mask with all the necessary mutually inclusive components given an input type.
Mutual components that already existed in InMask will not be added or counted.
Can be used to populate a new mask with only the mutual components, or to add the components to an existing mask.

@param InMask           The input component type. Rules that are relevant to this type (directly or indirectly) will be applied to the output.
@param OutMask          Component mask to receieve the result. May point to the same mask as InMask in order to add the mutual components directly.
@param OutInitializers  Initializers that must be run for any new entities created from OutMask
@return The number of new components added to OutMask. Only components that did not exist before are considered.
```

<a id="sym-1473080"></a>

## UE::MovieScene::FMutualInclusivityGraph::FindPrerequisiteChainLength

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 271 · prototype

```
int32 UE::MovieScene::FMutualInclusivityGraph::FindPrerequisiteChainLength(const FDirectedGraph & Graph,FComponentTypeID Component,TMap<FComponentTypeID,int32> & InOutCache)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469554)

Комментарий исходника

```
Follows the longest chain in the graph starting from Component
```

<a id="sym-1473081"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 276 · prototype

```
void UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer() const
```

[Разбор связанной реализации](symbols-1470.md#sym-1469555)

Комментарий исходника

```
Reconstructs the command buffer
```

<a id="sym-1473082"></a>

## UE::MovieScene::FMutualInclusivityGraph::FIncludes::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInclusivity.h, строка 282 · function

```
void UE::MovieScene::FMutualInclusivityGraph::FIncludes::Add(FComponentTypeID Component)
```

Передаёт управление Includes.AddUnique с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает Includes.AddUnique(Component)
```

<a id="sym-1473083"></a>

## UE::MovieScene::IMutualComponentInitializer::~IMutualComponentInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInitializer.h, строка 13 · prototype

```
UE::MovieScene::IMutualComponentInitializer::~IMutualComponentInitializer()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473084"></a>

## UE::MovieScene::IMutualComponentInitializer::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneMutualComponentInitializer.h, строка 14 · prototype

```
void UE::MovieScene::IMutualComponentInitializer::Run(const FEntityRange & Range,const FEntityAllocationWriteContext & WriteContext)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473085"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOperationalTypeConversions.h, строка 12 · function

```
void UE::MovieScene::ConvertOperationalProperty(const InType & In,OutType & Out)
```

Выполняет присваивание Out из In. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Out значение In
```

<a id="sym-1473086"></a>

## UE::MovieScene::FGarbageTraits::IsGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 33 · function

```
bool UE::MovieScene::FGarbageTraits::IsGarbage(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1473087"></a>

## UE::MovieScene::FGarbageTraits::IsGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 38 · function

```
std::enable_if_t<TPointerIsConvertibleFromTo<T,const UObject>::Value,bool> UE::MovieScene::FGarbageTraits::IsGarbage(T * InObject)
```

AST · строки 38–42

```
40 Объявляет — constexpr bool bTypeDependentFalse = !std::is_same_v<T, T>;
41 Операция — static_assert(bTypeDependentFalse, "Raw object pointers are no longer supported. Please use TObjectPtr<T> instead.");
```

<a id="sym-1473088"></a>

## UE::MovieScene::FGarbageTraits::IsGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 43 · function

```
bool UE::MovieScene::FGarbageTraits::IsGarbage(FObjectKey InObject)
```

AST · строки 43–46

```
45 Возвращает FBuiltInComponentTypes::IsBoundObjectGarbage(InObject.ResolveObjectPtr())
```

<a id="sym-1473089"></a>

## UE::MovieScene::FGarbageTraits::IsGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 48 · function

```
bool UE::MovieScene::FGarbageTraits::IsGarbage(TObjectPtr<T> & InObject)
```

Возвращает результат FBuiltInComponentTypes::IsBoundObjectGarbage с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FBuiltInComponentTypes::IsBoundObjectGarbage(InObject)
```

<a id="sym-1473090"></a>

## UE::MovieScene::FGarbageTraits::IsGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 52 · function

```
bool UE::MovieScene::FGarbageTraits::IsGarbage(FObjectComponent & InComponent)
```

AST · строки 52–55

```
54 Возвращает FBuiltInComponentTypes::IsBoundObjectGarbage(InComponent.GetObject())
```

<a id="sym-1473091"></a>

## UE::MovieScene::FGarbageTraits::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 58 · function

```
void UE::MovieScene::FGarbageTraits::AddReferencedObjects(FReferenceCollector & ReferenceCollector,T * In)
```

AST · строки 58–64

```
60 Если (THasAddReferencedObjectForComponent<T>::Value)
62   Вызывает AddReferencedObjectForComponent(&ReferenceCollector, In)
```

<a id="sym-1473092"></a>

## UE::MovieScene::TGarbageTraitsImpl::IsGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 73 · function

```
bool UE::MovieScene::TGarbageTraitsImpl::IsGarbage(TOverlappingEntityInput<T...> & InParam)
```

AST · строки 73–76

```
75 Возвращает (FGarbageTraits::IsGarbage(InParam.Key.template Get<Indices>()) || ...)
```

<a id="sym-1473093"></a>

## UE::MovieScene::TGarbageTraitsImpl::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 78 · function

```
void UE::MovieScene::TGarbageTraitsImpl::AddReferencedObjects(FReferenceCollector & ReferenceCollector,TOverlappingEntityInput<T...> & InParam)
```

AST · строки 78–81

```
80 Операция — (FGarbageTraits::AddReferencedObjects(ReferenceCollector, &InParam.Key.template Get<Indices>()), ...)
```

<a id="sym-1473094"></a>

## UE::MovieScene::TGarbageTraitsImpl::Unpack

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 84 · function

```
void UE::MovieScene::TGarbageTraitsImpl::Unpack(const TTuple<T...> & InTuple,CallbackType && Callback)
```

AST · строки 84–87

```
86 Вызывает Callback(InTuple.template Get<Indices>()...)
```

<a id="sym-1473095"></a>

## UE::MovieScene::CollectGarbageForOutput

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 91 · function

```
void UE::MovieScene::CollectGarbageForOutput(void *)
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1473096"></a>

## UE::MovieScene::TOverlappingEntityInput::TOverlappingEntityInput

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 103 · function

```
UE::MovieScene::TOverlappingEntityInput::TOverlappingEntityInput(ArgTypes &&...InArgs)
```

AST · строки 103–105

```
104 Инициализирует — : Key(Forward<ArgTypes>(InArgs)...)
105 Пустое тело функции.
```

<a id="sym-1473097"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 107 · function

```
uint32 UE::MovieScene::GetTypeHash(const TOverlappingEntityInput<T...> & In)
```

Возвращает результат GetTypeHash с аргументами In.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetTypeHash(In.Key)
```

<a id="sym-1473098"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 111 · function

```
bool UE::MovieScene::operator ==(const TOverlappingEntityInput<T...> & A,const TOverlappingEntityInput<T...> & B)
```

Результат определяет оператор == для левого операнда A.Key и правого операнда B.Key.

AST · строки 111–114

```
113 Возвращает A.Key == B.Key
```

<a id="sym-1473099"></a>

## UE::MovieScene::TOverlappingEntityInput::Unpack

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 117 · function

```
void UE::MovieScene::TOverlappingEntityInput::Unpack(CallbackType && Callback)
```

AST · строки 117–120

```
119 Вызывает GarbageTraits::Unpack(Key, MoveTemp(Callback))
```

<a id="sym-1473100"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::IsInitialized

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 135 · function

```
bool UE::MovieScene::TOverlappingEntityTrackerImpl::IsInitialized() const
```

AST · строки 135–138

```
137 Возвращает bIsInitialized
```

<a id="sym-1473101"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::Update

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 144 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::Update(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<InputKeyTypes>...InKeyComponents,const FEntityComponentFilter & InFilter)
```

Передаёт управление UpdateFromComponents с аргументами Linker, InFilter, InKeyComponents.... Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает UpdateFromComponents(Linker, InFilter, InKeyComponents...)
```

<a id="sym-1473102"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateFromComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 154 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateFromComponents(UMovieSceneEntitySystemLinker * Linker,const FEntityComponentFilter & InFilter,TComponentTypeID<ComponentTypes>...InKeyComponents)
```

AST · строки 154–172

```
156 Вызывает check(bIsInitialized)
158 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
161 Вызывает TFilteredEntityTask<>(TEntityTaskComponents<>()) .CombineFilter(InFilter) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink, FComponentTypeID(InKeyComponents)... }) .Iterate_PerAllocation(&Linker->EntityManager, [this](const FEntityAllocation* Allocation){ this->VisitUnlinkedAllocation(Allocation); })
167 Вызывает FEntityTaskBuilder() .ReadAllOf(InKeyComponents...) .CombineFilter(InFilter) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerAllocation(&Linker->EntityManager, [this](const FEntityAllocation* Allocation, TRead<ComponentTypes>... ReadKeys){ this->VisitLinkedAllocation(Allocation, ReadKeys...); })
```

<a id="sym-1473103"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateFromComponents::__anonb982ab080102

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 164 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateFromComponents::__anonb982ab080102(const FEntityAllocation* Allocation)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [this]
164 Вызывает this->VisitUnlinkedAllocation(Allocation)
```

<a id="sym-1473104"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateFromComponents::__anonb982ab080202

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 171 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateFromComponents::__anonb982ab080202(const FEntityAllocation* Allocation, TRead<ComponentTypes>... ReadKeys)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Вызывает this->VisitLinkedAllocation(Allocation, ReadKeys...)
```

<a id="sym-1473105"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateUnlinkedOnly

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 179 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateUnlinkedOnly(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<ComponentTypes>...InKeyComponent,const FEntityComponentFilter & InFilter)
```

AST · строки 179–190

```
181 Вызывает check(bIsInitialized)
183 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
186 Вызывает TFilteredEntityTask<>(TEntityTaskComponents<>()) .CombineFilter(InFilter) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink, InKeyComponent... }) .Iterate_PerAllocation(&Linker->EntityManager, [this](const FEntityAllocation* Allocation){ this->VisitUnlinkedAllocation(Allocation); })
```

<a id="sym-1473106"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateUnlinkedOnly::__anonb982ab080302

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 189 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::UpdateUnlinkedOnly::__anonb982ab080302(const FEntityAllocation* Allocation)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [this]
189 Вызывает this->VisitUnlinkedAllocation(Allocation)
```

<a id="sym-1473107"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::VisitActiveAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 196 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::VisitActiveAllocation(const FEntityAllocation * Allocation,TComponentPtr<const ComponentTypes>...ReadKeys)
```

Передаёт управление VisitActiveAllocationImpl с аргументами Allocation, ReadKeys.... Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает VisitActiveAllocationImpl(Allocation, ReadKeys...)
```

<a id="sym-1473108"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::VisitLinkedAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 204 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::VisitLinkedAllocation(const FEntityAllocation * Allocation,TComponentPtr<const ComponentTypes>...ReadKeys)
```

Передаёт управление VisitActiveAllocationImpl с аргументами Allocation, ReadKeys.... Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает VisitActiveAllocationImpl(Allocation, ReadKeys...)
```

<a id="sym-1473109"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::VisitUnlinkedAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 212 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::VisitUnlinkedAllocation(const FEntityAllocation * Allocation)
```

Передаёт управление VisitUnlinkedAllocationImpl с аргументами Allocation. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает VisitUnlinkedAllocationImpl(Allocation)
```

<a id="sym-1473110"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 231 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs(UMovieSceneEntitySystemLinker * Linker,HandlerType && InHandler)
```

AST · строки 231–296

```
233 Если (InvalidatedOutputs.Num() != 0)
235   Объявляет — TArray<FMovieSceneEntityID, TInlineAllocator<8>> InputArray;
237   Объявляет — FComponentTypeID RestoreStateTag = FBuiltInComponentTypes::Get()->Tags.RestoreState;
238   Объявляет — int32 NumRemoved = 0;
240   Объявляет — auto RestoreStatePredicate = [Linker, RestoreStateTag](FMovieSceneEntityID InEntityID){ return Linker->EntityManager.HasComponent(InEntityID, RestoreStateTag); };
242   Вызывает check(InvalidatedOutputs.Num() < NO_OUTPUT)
243   Цикл — for (TConstSetBitIterator<> InvalidOutput(InvalidatedOutputs); InvalidOutput; ++InvalidOutput)
245     Объявляет — const uint16 OutputIndex = static_cast<uint16>(InvalidOutput.GetIndex());
247     Вызывает InputArray.Reset()
248     Цикл — for (auto Inputs = OutputToEntity.CreateKeyIterator(OutputIndex); Inputs; ++Inputs)
250       Если (ensure(Linker->EntityManager.IsAllocated(Inputs.Value())))
252         Вызывает InputArray.Add(Inputs.Value())
254       Иначе
256         Вызывает EntityToOutput.Remove(Inputs.Value())
257         Вызывает Inputs.RemoveCurrent()
261     Объявляет — FOutput& Output = Outputs[OutputIndex];
262     Если (InputArray.Num() > 0)
264       Записывает в Output.Aggregate.bNeedsRestoration значение Algo::AnyOf(InputArray, RestoreStatePredicate)
266       Если (NewOutputs.IsValidIndex(OutputIndex) && NewOutputs[OutputIndex] == true)
268         Вызывает Output.Key.Unpack([&InHandler, &InputArray, &Output](typename TCallTraits<InputKeyTypes>::ParamType... InKeys){ InHandler.InitializeOutput(InKeys..., InputArray, &Output.OutputData, Output.Aggregate); })
272       Иначе
274         Вызывает Output.Key.Unpack([&InHandler, &InputArray, &Output](typename TCallTraits<InputKeyTypes>::ParamType... InKeys){ InHandler.UpdateOutput(InKeys..., InputArray, &Output.OutputData, Output.Aggregate); })
279     Иначе
281       Вызывает Output.Key.Unpack([&InHandler, &Output](typename TCallTraits<InputKeyTypes>::ParamType... InKeys){ InHandler.DestroyOutput(InKeys..., &Output.OutputData, Output.Aggregate); })
286     Если (InputArray.Num() == 0)
288       Вызывает KeyToOutput.Remove(Outputs[OutputIndex].Key)
289       Вызывает Outputs.RemoveAt(OutputIndex, 1)
294 Вызывает InvalidatedOutputs.Empty()
295 Вызывает NewOutputs.Empty()
```

<a id="sym-1473111"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080402

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 240 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080402(FMovieSceneEntityID InEntityID)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [Linker, RestoreStateTag]
240 Возвращает Linker->EntityManager.HasComponent(InEntityID, RestoreStateTag)
```

<a id="sym-1473112"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080502

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 268 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080502(typename TCallTraits<InputKeyTypes>::ParamType... InKeys)
```

Лямбда AST · строки 268–270

```
268 Захват лямбды — [&InHandler, &InputArray, &Output]
269 Вызывает InHandler.InitializeOutput(InKeys..., InputArray, &Output.OutputData, Output.Aggregate)
```

<a id="sym-1473113"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080602

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 274 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080602(typename TCallTraits<InputKeyTypes>::ParamType... InKeys)
```

Лямбда AST · строки 274–276

```
274 Захват лямбды — [&InHandler, &InputArray, &Output]
275 Вызывает InHandler.UpdateOutput(InKeys..., InputArray, &Output.OutputData, Output.Aggregate)
```

<a id="sym-1473114"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080702

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 281 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::ProcessInvalidatedOutputs::__anonb982ab080702(typename TCallTraits<InputKeyTypes>::ParamType... InKeys)
```

Лямбда AST · строки 281–283

```
281 Захват лямбды — [&InHandler, &Output]
282 Вызывает InHandler.DestroyOutput(InKeys..., &Output.OutputData, Output.Aggregate)
```

<a id="sym-1473115"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::IsEmpty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 298 · function

```
bool UE::MovieScene::TOverlappingEntityTrackerImpl::IsEmpty() const
```

AST · строки 298–301

```
300 Возвращает Outputs.Num() != 0
```

<a id="sym-1473116"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::Destroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 307 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::Destroy(HandlerType && InHandler)
```

AST · строки 307–324

```
309 Перебор — for (FOutput& Output : Outputs)
311   Вызывает Output.Key.Unpack([&InHandler, &Output](typename TCallTraits<InputKeyTypes>::ParamType... InKeys){ InHandler.DestroyOutput(InKeys..., &Output.OutputData, Output.Aggregate); })
316 Вызывает EntityToOutput.Empty()
317 Вызывает OutputToEntity.Empty()
319 Вызывает KeyToOutput.Empty()
320 Вызывает Outputs.Empty()
322 Вызывает InvalidatedOutputs.Empty()
323 Вызывает NewOutputs.Empty()
```

<a id="sym-1473117"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::Destroy::__anonb982ab080802

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 311 · function

```
UE::MovieScene::TOverlappingEntityTrackerImpl::Destroy::__anonb982ab080802(typename TCallTraits<InputKeyTypes>::ParamType... InKeys)
```

Лямбда AST · строки 311–313

```
311 Захват лямбды — [&InHandler, &Output]
312 Вызывает InHandler.DestroyOutput(InKeys..., &Output.OutputData, Output.Aggregate)
```

<a id="sym-1473118"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::FindEntityIDs

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 326 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::FindEntityIDs(ParamType Key,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

AST · строки 326–332

```
328 Если (const uint16* OutputIndex = KeyToOutput.Find(Key))
330   Вызывает OutputToEntity.MultiFind(*OutputIndex, OutEntityIDs)
```

<a id="sym-1473119"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutput

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 334 · function

```
const OutputType * UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutput(FMovieSceneEntityID EntityID) const
```

AST · строки 334–344

```
336 Если (const uint16* OutputIndex = EntityToOutput.Find(EntityID))
338   Если (ensure(Outputs.IsValidIndex(*OutputIndex)))
340     Возвращает &Outputs[*OutputIndex].OutputData
343 Возвращает nullptr
```

<a id="sym-1473120"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutput

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 346 · function

```
const OutputType * UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutput(ParamType Key) const
```

AST · строки 346–356

```
348 Если (const uint16* OutputIndex = KeyToOutput.Find(Key))
350   Если (ensure(Outputs.IsValidIndex(*OutputIndex)))
352     Возвращает &Outputs[*OutputIndex].OutputData
355 Возвращает nullptr
```

<a id="sym-1473121"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::NeedsRestoration

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 358 · function

```
bool UE::MovieScene::TOverlappingEntityTrackerImpl::NeedsRestoration(ParamType Key,bool bEnsureOutput=false) const
```

AST · строки 358–368

```
360 Объявляет — const uint16 ExistingOutput = FindOutputByKey(Key);
361 Объявляет — const bool bIsOutputValid = IsOutputValid(ExistingOutput);
362 Вызывает ensure(bIsOutputValid || !bEnsureOutput)
363 Если (bIsOutputValid)
365   Возвращает Outputs[ExistingOutput].Aggregate.bNeedsRestoration
367 Возвращает false
```

<a id="sym-1473122"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::SetNeedsRestoration

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 370 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::SetNeedsRestoration(ParamType Key,bool bNeedsRestoration,bool bEnsureOutput=false)
```

AST · строки 370–379

```
372 Объявляет — const uint16 ExistingOutput = FindOutputByKey(Key);
373 Объявляет — const bool bIsOutputValid = IsOutputValid(ExistingOutput);
374 Вызывает ensure(bIsOutputValid || !bEnsureOutput)
375 Если (bIsOutputValid)
377   Записывает в Outputs[ExistingOutput].Aggregate.bNeedsRestoration значение bNeedsRestoration
```

<a id="sym-1473123"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::VisitActiveAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 384 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::VisitActiveAllocationImpl(const FEntityAllocation * Allocation,TComponentPtr<const ComponentTypes>...Keys)
```

AST · строки 384–408

```
386 Вызывает check(bIsInitialized)
388 Объявляет — const int32 Num = Allocation->Num();
390 Объявляет — const FMovieSceneEntityID* EntityIDs = Allocation->GetRawEntityIDs();
392 Объявляет — const bool bNeedsLink = Allocation->HasComponent(FBuiltInComponentTypes::Get()->Tags.NeedsLink);
393 Если (Allocation->HasComponent(FBuiltInComponentTypes::Get()->Tags.RestoreState))
395   Цикл — for (int32 Index = 0; Index < Num; ++Index)
397     Объявляет — const uint16 OutputIndex = MakeOutput(EntityIDs[Index], TOverlappingEntityInput<InputKeyTypes...>(Keys[Index]...), bNeedsLink);
398     Записывает в Outputs[OutputIndex].Aggregate.bNeedsRestoration значение true
401 Иначе
403   Цикл — for (int32 Index = 0; Index < Num; ++Index)
405     Вызывает MakeOutput(EntityIDs[Index], TOverlappingEntityInput<InputKeyTypes...>(Keys[Index]...), bNeedsLink)
```

<a id="sym-1473124"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::VisitUnlinkedAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 410 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::VisitUnlinkedAllocationImpl(const FEntityAllocation * Allocation)
```

AST · строки 410–421

```
412 Вызывает check(bIsInitialized)
414 Объявляет — const int32 Num = Allocation->Num();
415 Объявляет — const FMovieSceneEntityID* EntityIDs = Allocation->GetRawEntityIDs();
417 Цикл — for (int32 Index = 0; Index < Num; ++Index)
419   Вызывает ClearOutputByEntity(EntityIDs[Index])
```

<a id="sym-1473125"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::MakeOutput

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 423 · function

```
uint16 UE::MovieScene::TOverlappingEntityTrackerImpl::MakeOutput(FMovieSceneEntityID EntityID,ParamType InKey,bool bAlwaysInvalidate)
```

AST · строки 423–459

```
425 Объявляет — const uint16 PreviousOutputIndex = FindOutputByEntity(EntityID);
426 Объявляет — const uint16 DesiredOutputIndex = CreateOutputByKey(InKey);
428 Если (PreviousOutputIndex == DesiredOutputIndex)
430   Если (bAlwaysInvalidate)
433     Вызывает InvalidatedOutputs.PadToNum(DesiredOutputIndex + 1, false)
434     Записывает в InvalidatedOutputs[DesiredOutputIndex] значение true
437   Возвращает DesiredOutputIndex
440 Если (PreviousOutputIndex != NO_OUTPUT)
443   Вызывает InvalidatedOutputs.PadToNum(PreviousOutputIndex + 1, false)
444   Записывает в InvalidatedOutputs[PreviousOutputIndex] значение true
447   Вызывает OutputToEntity.Remove(PreviousOutputIndex, EntityID)
448   Вызывает EntityToOutput.Remove(EntityID)
452 Вызывает InvalidatedOutputs.PadToNum(DesiredOutputIndex + 1, false)
453 Записывает в InvalidatedOutputs[DesiredOutputIndex] значение true
455 Вызывает EntityToOutput.Add(EntityID, DesiredOutputIndex)
456 Вызывает OutputToEntity.Add(DesiredOutputIndex, EntityID)
458 Возвращает DesiredOutputIndex
```

<a id="sym-1473126"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::CreateOutputByKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 461 · function

```
uint16 UE::MovieScene::TOverlappingEntityTrackerImpl::CreateOutputByKey(ParamType Key)
```

AST · строки 461–479

```
463 Объявляет — const uint16 ExistingOutput = FindOutputByKey(Key);
464 Если (ExistingOutput != NO_OUTPUT)
466   Возвращает ExistingOutput
469 Объявляет — const int32 Index = Outputs.Add(FOutput{ Key, OutputType{} });
470 Вызывает check(Index < NO_OUTPUT)
472 Объявляет — const uint16 NewOutput = static_cast<uint16>(Index);
474 Вызывает NewOutputs.PadToNum(NewOutput + 1, false)
475 Записывает в NewOutputs[NewOutput] значение true
477 Вызывает KeyToOutput.Add(Key, NewOutput)
478 Возвращает NewOutput
```

<a id="sym-1473127"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutputByKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 481 · function

```
uint16 UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutputByKey(ParamType Key) const
```

AST · строки 481–485

```
483 Объявляет — const uint16* OutputIndex = KeyToOutput.Find(Key);
484 Возвращает OutputIndex ? *OutputIndex : NO_OUTPUT
```

<a id="sym-1473128"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutputByEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 487 · function

```
uint16 UE::MovieScene::TOverlappingEntityTrackerImpl::FindOutputByEntity(FMovieSceneEntityID EntityID) const
```

AST · строки 487–491

```
489 Объявляет — const uint16* OutputIndex = EntityToOutput.Find(EntityID);
490 Возвращает OutputIndex ? *OutputIndex : NO_OUTPUT
```

<a id="sym-1473129"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::ClearOutputByEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 493 · function

```
void UE::MovieScene::TOverlappingEntityTrackerImpl::ClearOutputByEntity(FMovieSceneEntityID EntityID)
```

AST · строки 493–504

```
495 Объявляет — const uint16 OutputIndex = FindOutputByEntity(EntityID);
496 Если (OutputIndex != NO_OUTPUT)
498   Вызывает OutputToEntity.Remove(OutputIndex, EntityID)
499   Вызывает EntityToOutput.Remove(EntityID)
501   Вызывает InvalidatedOutputs.PadToNum(OutputIndex + 1, false)
502   Записывает в InvalidatedOutputs[OutputIndex] значение true
```

<a id="sym-1473130"></a>

## UE::MovieScene::TOverlappingEntityTrackerImpl::IsOutputValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 506 · function

```
bool UE::MovieScene::TOverlappingEntityTrackerImpl::IsOutputValid(uint16 OutputIndex)
```

AST · строки 506–511

```
508 Возвращает OutputIndex != NO_OUTPUT && (!InvalidatedOutputs.IsValidIndex(OutputIndex) || !InvalidatedOutputs[OutputIndex])
```

<a id="sym-1473131"></a>

## UE::MovieScene::TOverlappingEntityTracker_NoGarbage::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 537 · function

```
void UE::MovieScene::TOverlappingEntityTracker_NoGarbage::Initialize(UMovieSceneEntitySystem * OwningSystem)
```

Выполняет присваивание this->bIsInitialized из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 537–540

```
539 Записывает в this->bIsInitialized значение true
```

<a id="sym-1473132"></a>

## UE::MovieScene::TOverlappingEntityTracker_WithGarbage::~TOverlappingEntityTracker_WithGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 551 · function

```
UE::MovieScene::TOverlappingEntityTracker_WithGarbage::~TOverlappingEntityTracker_WithGarbage()
```

AST · строки 551–561

```
553 Объявляет — UMovieSceneEntitySystem* OwningSystem = WeakOwningSystem.GetEvenIfUnreachable();
554 Объявляет — UMovieSceneEntitySystemLinker* Linker = OwningSystem ? OwningSystem->GetLinker() : nullptr;
555 Если (Linker)
557   Вызывает Linker->Events.TagGarbage.RemoveAll(this)
558   Вызывает Linker->Events.CleanTaggedGarbage.RemoveAll(this)
559   Вызывает Linker->Events.AddReferencedObjects.RemoveAll(this)
```

<a id="sym-1473133"></a>

## UE::MovieScene::TOverlappingEntityTracker_WithGarbage::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 563 · function

```
void UE::MovieScene::TOverlappingEntityTracker_WithGarbage::Initialize(UMovieSceneEntitySystem * OwningSystem)
```

AST · строки 563–576

```
565 Если (this->bIsInitialized)
567   Завершает вызов без значения
570 Записывает в this->bIsInitialized значение true
571 Записывает в WeakOwningSystem значение OwningSystem
573 Вызывает OwningSystem->GetLinker()->Events.TagGarbage.AddRaw(this, &ThisType::TagGarbage)
574 Вызывает OwningSystem->GetLinker()->Events.CleanTaggedGarbage.AddRaw(this, &ThisType::CleanTaggedGarbage)
575 Вызывает OwningSystem->GetLinker()->Events.AddReferencedObjects.AddRaw(this, &ThisType::AddReferencedObjects)
```

<a id="sym-1473134"></a>

## UE::MovieScene::TOverlappingEntityTracker_WithGarbage::TagGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 578 · function

```
void UE::MovieScene::TOverlappingEntityTracker_WithGarbage::TagGarbage(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 578–617

```
580 Цикл — for (int32 Index = this->Outputs.GetMaxIndex()-1; Index >= 0; --Index)
582   Если (!this->Outputs.IsValidIndex(Index))
584     Переходит к следующей итерации — continue;
586   Объявляет — const uint16 OutputIndex = static_cast<uint16>(Index);
588   Объявляет — FOutput& Output = this->Outputs[Index];
589   Если (KeyType::GarbageTraits::IsGarbage(Output.Key))
591     Вызывает CollectGarbageForOutput(&this->Outputs[Index].OutputData)
593     Вызывает this->Outputs.RemoveAt(Index, 1)
597     Если (this->InvalidatedOutputs.IsValidIndex(OutputIndex))
599       Записывает в this->InvalidatedOutputs[OutputIndex] значение false
602     Цикл — for (auto It = this->OutputToEntity.CreateKeyIterator(OutputIndex); It; ++It)
604       Вызывает this->EntityToOutput.Remove(It.Value())
605       Вызывает It.RemoveCurrent()
610 Цикл — for (auto It = this->KeyToOutput.CreateIterator(); It; ++It)
612   Если (KeyType::GarbageTraits::IsGarbage(It.Key()) || !this->Outputs.IsValidIndex(It.Value()))
614     Вызывает It.RemoveCurrent()
```

<a id="sym-1473135"></a>

## UE::MovieScene::TOverlappingEntityTracker_WithGarbage::CleanTaggedGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 619 · function

```
void UE::MovieScene::TOverlappingEntityTracker_WithGarbage::CleanTaggedGarbage(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 619–638

```
621 Объявляет — FComponentTypeID NeedsUnlink = FBuiltInComponentTypes::Get()->Tags.NeedsUnlink;
624 Цикл — for (auto EntityToOutputIt = this->EntityToOutput.CreateIterator(); EntityToOutputIt; ++EntityToOutputIt)
626   Объявляет — const FMovieSceneEntityID EntityID = EntityToOutputIt.Key();
627   Объявляет — const uint16 OutputIndex = EntityToOutputIt.Value();
628   Если (OutputIndex != Super::NO_OUTPUT && Linker->EntityManager.HasComponent(EntityID, NeedsUnlink))
630     Вызывает this->OutputToEntity.Remove(OutputIndex, EntityID)
632     Вызывает this->InvalidatedOutputs.PadToNum(OutputIndex + 1, false)
633     Записывает в this->InvalidatedOutputs[OutputIndex] значение true
635     Вызывает EntityToOutputIt.RemoveCurrent()
```

<a id="sym-1473136"></a>

## UE::MovieScene::TOverlappingEntityTracker_WithGarbage::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneOverlappingEntityTracker.h, строка 640 · function

```
void UE::MovieScene::TOverlappingEntityTracker_WithGarbage::AddReferencedObjects(UMovieSceneEntitySystemLinker * Linker,FReferenceCollector & ReferenceCollector)
```

AST · строки 640–664

```
642 Объявляет — constexpr bool bKeyCanBeGarbage = (THasAddReferencedObjectForComponent<InputTypes>::Value || ...);
643 Объявляет — constexpr bool bOutputCanBeGarbage = THasAddReferencedObjectForComponent<OutputType>::Value;
645 Если (bKeyCanBeGarbage)
647   Перебор — for (TPair<KeyType, uint16>& Pair : this->KeyToOutput)
649     Вызывает KeyType::GarbageTraits::AddReferencedObjects(ReferenceCollector, Pair.Key)
653 Перебор — for (FOutput& Output : this->Outputs)
655   Если (bKeyCanBeGarbage)
657     Вызывает KeyType::GarbageTraits::AddReferencedObjects(ReferenceCollector, Output.Key)
659   Если (bOutputCanBeGarbage)
661     Вызывает FGarbageTraits::AddReferencedObjects(ReferenceCollector, Output.OutputData)
```

<a id="sym-1473137"></a>

## UE::MovieScene::PatchComposite

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 21 · function

```
void UE::MovieScene::PatchComposite(uint8 * OutValueBase,const CompositeType * Composite,uint16 PtrOffset)
```

AST · строки 21–27

```
23 Если (Composite)
25   Записывает в *reinterpret_cast<CompositeType*>(OutValueBase + PtrOffset) значение *Composite
```

<a id="sym-1473138"></a>

## UE::MovieScene::PatchCompositeValueImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 30 · function

```
void UE::MovieScene::PatchCompositeValueImpl(const TIntegerSequence<int,CompositeIndices...> &,TArrayView<const FPropertyCompositeDefinition> CompositeDefinitions,uint8 * OutValueBase,const CompositeTypes * ...Composites)
```

AST · строки 30–36

```
32 Объявляет — int Tmp[] = { ( PatchComposite(OutValueBase, Composites, CompositeDefinitions[CompositeIndices].CompositeOffset), 0 )..., 0 };
35 Операция — (void)Tmp
```

<a id="sym-1473139"></a>

## UE::MovieScene::PatchCompositeValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 39 · function

```
void UE::MovieScene::PatchCompositeValue(TArrayView<const FPropertyCompositeDefinition> CompositeDefinitions,void * OutValueAddress,const CompositeTypes * ...Composites)
```

AST · строки 39–43

```
41 Объявляет — uint8* ValueBase = static_cast<uint8*>(OutValueAddress);
42 Вызывает PatchCompositeValueImpl(TMakeIntegerSequence<int, sizeof...(CompositeTypes)>(), CompositeDefinitions, ValueBase, Composites...)
```

<a id="sym-1473140"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::TSetPartialPropertyValuesImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 57 · function

```
UE::MovieScene::TSetPartialPropertyValuesImpl::TSetPartialPropertyValuesImpl(const PropertyTraits * InTraits,const ICustomPropertyRegistration * InCustomProperties,TArrayView<const FPropertyCompositeDefinition> InCompositeDefinitions)
```

AST · строки 57–66

```
58 Инициализирует — : Traits(InTraits) , CustomProperties(InCustomProperties) , CompositeDefinitions(InCompositeDefinitions)
62 Если (CustomProperties)
64   Записывает в CustomAccessors значение CustomProperties->GetAccessors()
```

<a id="sym-1473141"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 68 · prototype

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor PropertyBindingComponents,TRead<MetaDataTypes>...InMetaData,TReadOptional<CompositeTypes>...InCompositeComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473146)

<a id="sym-1473142"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 69 · prototype

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor PropertyBindingComponents,TRead<MetaDataTypes>...InMetaData,TReadOptional<CompositeTypes>...InCompositeComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473147)

<a id="sym-1473143"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachCustom

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 73 · prototype

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachCustom(const FEntityAllocation * Allocation,UObject * const * Objects,const FCustomPropertyIndex * Custom,const MetaDataTypes * ...InMetaData,const CompositeTypes * ...InCompositeComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473148)

<a id="sym-1473144"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachFast

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 75 · prototype

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachFast(const FEntityAllocation * Allocation,UObject * const * Objects,const uint16 * Fast,const MetaDataTypes * ...InMetaData,const CompositeTypes * ...InCompositeComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473149)

<a id="sym-1473145"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachSlow

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.h, строка 77 · prototype

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachSlow(const FEntityAllocation * Allocation,UObject * const * Objects,const TSharedPtr<FTrackInstancePropertyBindings> * Slow,const MetaDataTypes * ...InMetaData,const CompositeTypes * ...InCompositeComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473150)

<a id="sym-1473146"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.inl, строка 16 · function

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor PropertyBindingComponents,TRead<MetaDataTypes>...InMetaData,TReadOptional<CompositeTypes>...InCompositeComponents) const
```

AST · строки 16–41

```
27 Объявляет — const int32 Num = Allocation->Num();
29 Если (const FCustomPropertyIndex* Custom = PropertyBindingComponents.template Get<0>())
31   Вызывает ForEachCustom(Allocation, BoundObjectComponents.AsPtr(), Custom, InMetaData.AsPtr()..., InCompositeComponents.AsPtr()...)
33 Иначе
33   Если (const uint16* Fast = PropertyBindingComponents.template Get<1>())
35     Вызывает ForEachFast(Allocation, BoundObjectComponents.AsPtr(), Fast, InMetaData.AsPtr()..., InCompositeComponents.AsPtr()...)
37   Иначе
37     Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = PropertyBindingComponents.template Get<2>())
39       Вызывает ForEachSlow(Allocation, BoundObjectComponents.AsPtr(), Slow, InMetaData.AsPtr()..., InCompositeComponents.AsPtr()...)
```

<a id="sym-1473147"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.inl, строка 45 · function

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor PropertyBindingComponents,TRead<MetaDataTypes>...InMetaData,TReadOptional<CompositeTypes>...InCompositeComponents) const
```

AST · строки 45–65

```
56 Объявляет — const int32 Num = Allocation->Num();
57 Если (const uint16* Fast = PropertyBindingComponents.template Get<0>())
59   Вызывает ForEachFast(Allocation, BoundObjectComponents.AsPtr(), Fast, InMetaData.AsPtr()..., InCompositeComponents.AsPtr()...)
61 Иначе
61   Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = PropertyBindingComponents.template Get<1>())
63     Вызывает ForEachSlow(Allocation, BoundObjectComponents.AsPtr(), Slow, InMetaData.AsPtr()..., InCompositeComponents.AsPtr()...)
```

<a id="sym-1473148"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachCustom

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.inl, строка 69 · function

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachCustom(const FEntityAllocation * Allocation,UObject * const * Objects,const FCustomPropertyIndex * Custom,const MetaDataTypes * ...InMetaData,const CompositeTypes * ...InCompositeComponents) const
```

AST · строки 69–89

```
76 Объявляет — const int32 Num = Allocation->Num();
78 Цикл — for (int32 Index = 0; Index < Num; ++Index)
80   Объявляет — const FCustomPropertyIndex PropertyIndex = Custom[Index];
82   Объявляет — StorageType Storage{};
83   Вызывает Traits->GetObjectPropertyValue(Objects[Index], InMetaData[Index]..., CustomAccessors[PropertyIndex.Value], Storage)
85   Вызывает PatchCompositeValue(CompositeDefinitions, &Storage, InCompositeComponents ? &InCompositeComponents[Index] : nullptr...)
87   Вызывает Traits->SetObjectPropertyValue(Objects[Index], InMetaData[Index]..., CustomAccessors[PropertyIndex.Value], Storage)
```

<a id="sym-1473149"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachFast

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.inl, строка 93 · function

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachFast(const FEntityAllocation * Allocation,UObject * const * Objects,const uint16 * Fast,const MetaDataTypes * ...InMetaData,const CompositeTypes * ...InCompositeComponents) const
```

AST · строки 93–114

```
100 Объявляет — const int32 Num = Allocation->Num();
102 Цикл — for (int32 Index = 0; Index < Num; ++Index)
104   Объявляет — const uint16 PropertyOffset = Fast[Index];
105   Вызывает checkSlow(PropertyOffset != 0)
107   Объявляет — StorageType Storage{};
108   Вызывает Traits->GetObjectPropertyValue(Objects[Index], InMetaData[Index]..., PropertyOffset, Storage)
110   Вызывает PatchCompositeValue(CompositeDefinitions, &Storage, InCompositeComponents ? &InCompositeComponents[Index] : nullptr...)
112   Вызывает Traits->SetObjectPropertyValue(Objects[Index], InMetaData[Index]..., PropertyOffset, Storage)
```

<a id="sym-1473150"></a>

## UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachSlow

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePartialProperties.inl, строка 118 · function

```
void UE::MovieScene::TSetPartialPropertyValuesImpl::ForEachSlow(const FEntityAllocation * Allocation,UObject * const * Objects,const TSharedPtr<FTrackInstancePropertyBindings> * Slow,const MetaDataTypes * ...InMetaData,const CompositeTypes * ...InCompositeComponents) const
```

AST · строки 118–138

```
125 Объявляет — const int32 Num = Allocation->Num();
127 Цикл — for (int32 Index = 0; Index < Num; ++Index)
129   Объявляет — FTrackInstancePropertyBindings* Bindings = Slow[Index].Get();
131   Объявляет — StorageType Storage{};
132   Вызывает Traits->GetObjectPropertyValue(Objects[Index], InMetaData[Index]..., Bindings, Storage)
134   Вызывает PatchCompositeValue(CompositeDefinitions, &Storage, InCompositeComponents ? &InCompositeComponents[Index] : nullptr...)
136   Вызывает Traits->SetObjectPropertyValue(Objects[Index], InMetaData[Index]..., Bindings, Storage)
```

<a id="sym-1473151"></a>

## IMovieScenePreAnimatedStateSystemInterface::SavePreAnimatedState

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 46 · function

```
void IMovieScenePreAnimatedStateSystemInterface::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1473152"></a>

## IMovieScenePreAnimatedStateSystemInterface::RestorePreAnimatedState

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 47 · function

```
void IMovieScenePreAnimatedStateSystemInterface::RestorePreAnimatedState(const FPreAnimationParameters & InParameters)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1473153"></a>

## UMovieSceneCachePreAnimatedStateSystem::UMovieSceneCachePreAnimatedStateSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 66 · prototype

```
UMovieSceneCachePreAnimatedStateSystem::UMovieSceneCachePreAnimatedStateSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468354)

<a id="sym-1473154"></a>

## UMovieSceneCachePreAnimatedStateSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 70 · prototype

```
bool UMovieSceneCachePreAnimatedStateSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468355)

<a id="sym-1473155"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 71 · prototype

```
void UMovieSceneCachePreAnimatedStateSystem::OnLink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468356)

<a id="sym-1473156"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnUnlink

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 72 · prototype

```
void UMovieSceneCachePreAnimatedStateSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468357)

<a id="sym-1473157"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 73 · prototype

```
void UMovieSceneCachePreAnimatedStateSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468358)

<a id="sym-1473158"></a>

## UMovieSceneRestorePreAnimatedStateSystem::UMovieSceneRestorePreAnimatedStateSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 93 · prototype

```
UMovieSceneRestorePreAnimatedStateSystem::UMovieSceneRestorePreAnimatedStateSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468360)

<a id="sym-1473159"></a>

## UMovieSceneRestorePreAnimatedStateSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 97 · prototype

```
bool UMovieSceneRestorePreAnimatedStateSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468361)

<a id="sym-1473160"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 98 · prototype

```
void UMovieSceneRestorePreAnimatedStateSystem::OnLink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468362)

<a id="sym-1473161"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnUnlink

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 99 · prototype

```
void UMovieSceneRestorePreAnimatedStateSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468363)

<a id="sym-1473162"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePreAnimatedStateSystem.h, строка 100 · prototype

```
void UMovieSceneRestorePreAnimatedStateSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468364)

<a id="sym-1473163"></a>

## FMovieScenePropertyBinding::FMovieScenePropertyBinding

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyBinding.h, строка 20 · function

```
FMovieScenePropertyBinding::FMovieScenePropertyBinding()
```

AST · строки 20–22

```
21 Инициализирует — : bCanUseClassLookup(false)
22 Пустое тело функции.
```

<a id="sym-1473164"></a>

## FMovieScenePropertyBinding::FMovieScenePropertyBinding

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyBinding.h, строка 24 · prototype

```
FMovieScenePropertyBinding::FMovieScenePropertyBinding(FName InPropertyName,const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469624)

<a id="sym-1473165"></a>

## FMovieScenePropertyBinding::FromPath

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyBinding.h, строка 26 · prototype

```
FMovieScenePropertyBinding FMovieScenePropertyBinding::FromPath(const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469625)

<a id="sym-1473166"></a>

## operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyBinding.h, строка 28 · function

```
bool operator ==(FMovieScenePropertyBinding A,FMovieScenePropertyBinding B)
```

AST · строки 28–31

```
30 Возвращает A.PropertyName == B.PropertyName && A.PropertyPath == B.PropertyPath
```

<a id="sym-1473167"></a>

## FMovieScenePropertyBinding::CanUseClassLookup

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyBinding.h, строка 33 · function

```
bool FMovieScenePropertyBinding::CanUseClassLookup() const
```

AST · строки 33–36

```
35 Возвращает bCanUseClassLookup
```

<a id="sym-1473168"></a>

## FMovieScenePropertyBinding::PostSerialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyBinding.h, строка 39 · prototype

```
void FMovieScenePropertyBinding::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469626)

<a id="sym-1473169"></a>

## UE::MovieScene::TInitialValueProcessorImpl::TInitialValueProcessorImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 61 · function

```
UE::MovieScene::TInitialValueProcessorImpl::TInitialValueProcessorImpl(const PropertyTraits * InTraits,TComponentTypeID<StorageType> InInitialValueType,TArrayView<const FComponentTypeID> InMetaDataComponents,ICustomPropertyRegistration * InCustomPropertyRegistration)
```

AST · строки 61–76

```
67 Инициализирует — : BuiltInComponents(FBuiltInComponentTypes::Get()) , CustomPropertyRegistration(InCustomPropertyRegistration) , InitialValueType(InInitialValueType) , MetaDataComponents(InMetaDataComponents[MetaDataIndices].ReinterpretCast<MetaDataTypes>()...) , WriteContext(FEntityAllocationWriteContext::NewAllocation())
73 Записывает в Traits значение InTraits
74 Записывает в Interrogation значение nullptr
75 Записывает в CacheStorage значение nullptr
```

<a id="sym-1473170"></a>

## UE::MovieScene::TInitialValueProcessorImpl::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 78 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::Initialize(UMovieSceneEntitySystemLinker * Linker,FInitialValueCache * InitialValueCache)
```

AST · строки 78–92

```
80 Записывает в Interrogation значение Linker->FindExtension<IInterrogationExtension>()
81 Записывает в WriteContext значение FEntityAllocationWriteContext(Linker->EntityManager)
83 Если (CustomPropertyRegistration)
85   Записывает в CustomAccessors значение CustomPropertyRegistration->GetAccessors()
88 Если (InitialValueCache)
90   Записывает в CacheStorage значение InitialValueCache->GetStorage<PropertyTraits>(InitialValueType)
```

<a id="sym-1473171"></a>

## UE::MovieScene::TInitialValueProcessorImpl::PopulateFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 94 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::PopulateFilter(FEntityComponentFilter & OutFilter) const
```

Передаёт управление OutFilter.Any с аргументами { BuiltInComponents->BoundObject, BuiltInComponents->Interrogation.OutputKey }. Сам вызов записан как отдельная инструкция.

AST · строки 94–98

```
97 Вызывает OutFilter.Any({ BuiltInComponents->BoundObject, BuiltInComponents->Interrogation.OutputKey })
```

<a id="sym-1473172"></a>

## UE::MovieScene::TInitialValueProcessorImpl::Process

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 100 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::Process(const FEntityAllocation * Allocation,const FComponentMask & AllocationType)
```

AST · строки 100–114

```
102 Если (Interrogation && AllocationType.Contains(BuiltInComponents->Interrogation.OutputKey))
104   Вызывает VisitInterrogationAllocation(Allocation)
106 Иначе
106   Если (CacheStorage)
108     Вызывает VisitAllocationCached(Allocation)
110   Иначе
112     Вызывает VisitAllocation(Allocation)
```

<a id="sym-1473173"></a>

## UE::MovieScene::TInitialValueProcessorImpl::Finalize

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 116 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::Finalize()
```

AST · строки 116–121

```
118 Вызывает ValuesByChannel.Empty()
119 Записывает в Interrogation значение nullptr
120 Записывает в CacheStorage значение nullptr
```

<a id="sym-1473174"></a>

## UE::MovieScene::TInitialValueProcessorImpl::VisitAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 123 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::VisitAllocation(const FEntityAllocation * Allocation)
```

AST · строки 123–160

```
125 Объявляет — const int32 Num = Allocation->Num();
127 Объявляет — TComponentWriter<StorageType> InitialValues = Allocation->WriteComponents(InitialValueType, WriteContext);
128 Объявляет — TComponentReader<UObject*> BoundObjects = Allocation->ReadComponents(BuiltInComponents->BoundObject);
130 Объявляет — TTuple< TComponentReader<MetaDataTypes>... > MetaData( Allocation->ReadComponents(MetaDataComponents.template Get<MetaDataIndices>())... );
134 Если (TOptionalComponentReader<FCustomPropertyIndex> CustomIndices = Allocation->TryReadComponents(BuiltInComponents->CustomPropertyIndex))
136   Объявляет — const FCustomPropertyIndex* RawIndices = CustomIndices.AsPtr();
137   Цикл — for (int32 Index = 0; Index < Num; ++Index)
139     Вызывает Traits->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., CustomAccessors[RawIndices[Index].Value], InitialValues[Index])
143 Иначе
143   Если (TOptionalComponentReader<uint16> FastOffsets = Allocation->TryReadComponents(BuiltInComponents->FastPropertyOffset))
145     Объявляет — const uint16* RawOffsets = FastOffsets.AsPtr();
146     Цикл — for (int32 Index = 0; Index < Num; ++Index)
148       Вызывает Traits->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., RawOffsets[Index], InitialValues[Index])
152   Иначе
152     Если (TOptionalComponentReader<TSharedPtr<FTrackInstancePropertyBindings>> SlowProperties = Allocation->TryReadComponents(BuiltInComponents->SlowProperty))
154       Объявляет — const TSharedPtr<FTrackInstancePropertyBindings>* RawProperties = SlowProperties.AsPtr();
155       Цикл — for (int32 Index = 0; Index < Num; ++Index)
157         Вызывает Traits->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., RawProperties[Index].Get(), InitialValues[Index])
```

<a id="sym-1473175"></a>

## UE::MovieScene::TInitialValueProcessorImpl::VisitAllocationCached

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 162 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::VisitAllocationCached(const FEntityAllocation * Allocation)
```

AST · строки 162–236

```
164 Объявляет — const int32 Num = Allocation->Num();
166 Объявляет — TComponentWriter<FInitialValueIndex> InitialValueIndices = Allocation->WriteComponents(BuiltInComponents->InitialValueIndex, WriteContext);
167 Объявляет — TComponentWriter<StorageType> InitialValues = Allocation->WriteComponents(InitialValueType, WriteContext);
168 Объявляет — TComponentReader<UObject*> BoundObjects = Allocation->ReadComponents(BuiltInComponents->BoundObject);
170 Объявляет — TTuple< TComponentReader<MetaDataTypes>... > MetaData( Allocation->ReadComponents(MetaDataComponents.template Get<MetaDataIndices>())... );
174 Если (TOptionalComponentReader<FCustomPropertyIndex> CustomIndices = Allocation->TryReadComponents(BuiltInComponents->CustomPropertyIndex))
176   Объявляет — const FCustomPropertyIndex* RawIndices = CustomIndices.AsPtr();
177   Цикл — for (int32 Index = 0; Index < Num; ++Index)
179     Объявляет — TOptional<FInitialValueIndex> ExistingIndex = CacheStorage->FindPropertyIndex(BoundObjects[Index], RawIndices[Index]);
180     Если (ExistingIndex)
182       Записывает в InitialValues[Index] значение CacheStorage->GetCachedValue(ExistingIndex.GetValue())
184     Иначе
186       Объявляет — StorageType Value{};
187       Вызывает Traits->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., CustomAccessors[RawIndices[Index].Value], Value)
189       Записывает в InitialValues[Index] значение Value
190       Записывает в InitialValueIndices[Index] значение CacheStorage->AddInitialValue(BoundObjects[Index], Value, RawIndices[Index])
195 Иначе
195   Если (TOptionalComponentReader<uint16> FastOffsets = Allocation->TryReadComponents(BuiltInComponents->FastPropertyOffset))
197     Объявляет — const uint16* RawOffsets = FastOffsets.AsPtr();
198     Цикл — for (int32 Index = 0; Index < Num; ++Index)
200       Объявляет — TOptional<FInitialValueIndex> ExistingIndex = CacheStorage->FindPropertyIndex(BoundObjects[Index], FastOffsets[Index]);
201       Если (ExistingIndex)
203         Записывает в InitialValues[Index] значение CacheStorage->GetCachedValue(ExistingIndex.GetValue())
205       Иначе
207         Объявляет — StorageType Value{};
208         Вызывает Traits->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., RawOffsets[Index], Value)
210         Записывает в InitialValues[Index] значение Value
211         Записывает в InitialValueIndices[Index] значение CacheStorage->AddInitialValue(BoundObjects[Index], Value, RawOffsets[Index])
216   Иначе
216     Если (TOptionalComponentReader<TSharedPtr<FTrackInstancePropertyBindings>> SlowProperties = Allocation->TryReadComponents(BuiltInComponents->SlowProperty))
218       Объявляет — const TSharedPtr<FTrackInstancePropertyBindings>* RawProperties = SlowProperties.AsPtr();
219       Цикл — for (int32 Index = 0; Index < Num; ++Index)
221         Объявляет — TOptional<FInitialValueIndex> ExistingIndex = CacheStorage->FindPropertyIndex(BoundObjects[Index], *RawProperties[Index]->GetPropertyPath());
222         Если (ExistingIndex)
224           Записывает в InitialValues[Index] значение CacheStorage->GetCachedValue(ExistingIndex.GetValue())
226         Иначе
228           Объявляет — StorageType Value{};
229           Вызывает Traits->GetObjectPropertyValue(BoundObjects[Index], MetaData.template Get<MetaDataIndices>()[Index]..., RawProperties[Index].Get(), Value)
231           Записывает в InitialValues[Index] значение Value
232           Записывает в InitialValueIndices[Index] значение CacheStorage->AddInitialValue(BoundObjects[Index], Value, RawProperties[Index].Get())
```

<a id="sym-1473176"></a>

## UE::MovieScene::TInitialValueProcessorImpl::VisitInterrogationAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 238 · function

```
void UE::MovieScene::TInitialValueProcessorImpl::VisitInterrogationAllocation(const FEntityAllocation * Allocation)
```

AST · строки 238–316

```
240 Объявляет — const int32 Num = Allocation->Num();
242 Объявляет — TComponentWriter<StorageType> InitialValues = Allocation->WriteComponents(InitialValueType, WriteContext);
243 Объявляет — TComponentReader<FInterrogationKey> OutputKeys = Allocation->ReadComponents(BuiltInComponents->Interrogation.OutputKey);
245 Объявляет — TTuple< TComponentReader<MetaDataTypes>... > MetaData( Allocation->ReadComponents(MetaDataComponents.template Get<MetaDataIndices>())... );
249 Объявляет — const FSparseInterrogationChannelInfo& SparseChannelInfo = Interrogation->GetSparseChannelInfo();
251 Цикл — for (int32 Index = 0; Index < Num; ++Index)
253   Объявляет — FInterrogationChannel Channel = OutputKeys[Index].Channel;
256   Если (const StorageType* CachedValue = ValuesByChannel.Find(Channel))
258     Записывает в InitialValues[Index] значение *CachedValue
259     Переходит к следующей итерации — continue;
262   Объявляет — const FInterrogationChannelInfo* ChannelInfo = SparseChannelInfo.Find(Channel);
263   Объявляет — UObject* Object = ChannelInfo ? ChannelInfo->WeakObject.Get() : nullptr;
264   Если (!ChannelInfo || !Object || ChannelInfo->PropertyBinding.PropertyName.IsNone())
266     Переходит к следующей итерации — continue;
269   Объявляет — TOptional< FResolvedFastProperty > Property = FPropertyRegistry::ResolveFastProperty(Object, ChannelInfo->PropertyBinding, CustomAccessors);
272   Если (CacheStorage)
274     Объявляет — const StorageType* CachedValue = nullptr;
275     Если (!Property.IsSet())
277       Записывает в CachedValue значение CacheStorage->FindCachedValue(Object, ChannelInfo->PropertyBinding.PropertyPath)
279     Иначе
279       Если (const FCustomPropertyIndex* CustomIndex = Property->TryGet<FCustomPropertyIndex>())
281         Записывает в CachedValue значение CacheStorage->FindCachedValue(Object, *CustomIndex)
283       Иначе
285         Записывает в CachedValue значение CacheStorage->FindCachedValue(Object, Property->Get<uint16>())
287     Если (CachedValue)
289       Записывает в InitialValues[Index] значение *CachedValue
290       Вызывает ValuesByChannel.Add(Channel, *CachedValue)
291       Переходит к следующей итерации — continue;
296   Объявляет — TOptional<StorageType> CurrentValue;
298   Если (!Property.IsSet())
300     Объявляет — FTrackInstancePropertyBindings Bindings(ChannelInfo->PropertyBinding.PropertyName, ChannelInfo->PropertyBinding.PropertyPath.ToString());
301     Вызывает Traits->GetObjectPropertyValue(Object, MetaData.template Get<MetaDataIndices>()[Index]..., &Bindings, CurrentValue.Emplace())
303   Иначе
303     Если (const FCustomPropertyIndex* Custom = Property->TryGet<FCustomPropertyIndex>())
305       Вызывает Traits->GetObjectPropertyValue(Object, MetaData.template Get<MetaDataIndices>()[Index]..., CustomAccessors[Custom->Value], CurrentValue.Emplace())
307     Иначе
309       Объявляет — const uint16 FastPtrOffset = Property->Get<uint16>();
310       Вызывает Traits->GetObjectPropertyValue(Object, MetaData.template Get<MetaDataIndices>()[Index]..., FastPtrOffset, CurrentValue.Emplace())
313   Записывает в InitialValues[Index] значение CurrentValue.GetValue()
314   Вызывает ValuesByChannel.Add(Channel, CurrentValue.GetValue())
315 Операция — ;
```

<a id="sym-1473177"></a>

## UE::MovieScene::TInitialValueProcessor::TInitialValueProcessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 324 · prototype

```
UE::MovieScene::TInitialValueProcessor::TInitialValueProcessor()
```

Явное объявление · строки 324–324

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473178"></a>

## UE::MovieScene::TInitialValueProcessor::TInitialValueProcessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 326 · function

```
UE::MovieScene::TInitialValueProcessor::TInitialValueProcessor(const PropertyTraits * InTraits,TComponentTypeID<typename PropertyTraits::StorageType> InInitialValueType,TArrayView<const FComponentTypeID> InMetaDataComponents,ICustomPropertyRegistration * InCustomPropertyRegistration)
```

AST · строки 326–332

```
331 Инициализирует — : Super(InTraits, InInitialValueType, InMetaDataComponents, InCustomPropertyRegistration)
332 Пустое тело функции.
```

<a id="sym-1473179"></a>

## UE::MovieScene::IsCompositePropertyTraits

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 336 · function

```
bool UE::MovieScene::IsCompositePropertyTraits(T *)
```

AST · строки 336–339

```
338 Возвращает T::bIsComposite
```

<a id="sym-1473180"></a>

## UE::MovieScene::IsCompositePropertyTraits

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 340 · function

```
bool UE::MovieScene::IsCompositePropertyTraits(...)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–343

```
342 Возвращает true
```

<a id="sym-1473181"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::TPropertyComponentHandlerImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 358 · function

```
UE::MovieScene::TPropertyComponentHandlerImpl::TPropertyComponentHandlerImpl()
```

AST · строки 358–360

```
359 Пустое тело функции.
```

<a id="sym-1473182"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 362 · function

```
bool UE::MovieScene::TPropertyComponentHandlerImpl::SupportsProperty(const FPropertyDefinition & Definition,const FProperty & InProperty) const
```

AST · строки 362–365

```
364 Возвращает static_cast<const PropertyTraits*>(Definition.TraitsInstance)->SupportsProperty(InProperty)
```

<a id="sym-1473183"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::CoercePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 366 · function

```
FIntermediatePropertyValue UE::MovieScene::TPropertyComponentHandlerImpl::CoercePropertyValue(const FPropertyDefinition & Definition,const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue) const
```

AST · строки 366–369

```
368 Возвращает static_cast<const PropertyTraits*>(Definition.TraitsInstance)->CoercePropertyValue(InProperty, InPropertyValue)
```

<a id="sym-1473184"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::UnpackChannels

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 370 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::UnpackChannels(const FPropertyDefinition & Definition,const FProperty & Property,const FIntermediatePropertyValueConstRef & Value,FUnpackedChannelValues & OutUnpackedValues) const
```

AST · строки 370–374

```
372 Объявляет — const PropertyTraits* Traits = static_cast<const PropertyTraits*>(Definition.TraitsInstance);
373 Возвращает Traits->UnpackChannels(*Value.Cast<StorageType>(), Property, OutUnpackedValues)
```

<a id="sym-1473185"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::GetPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 376 · function

```
TSharedPtr<IPreAnimatedStorage> UE::MovieScene::TPropertyComponentHandlerImpl::GetPreAnimatedStateStorage(const FPropertyDefinition & Definition,FPreAnimatedStateExtension * Container)
```

AST · строки 376–387

```
378 Объявляет — TSharedPtr<PreAnimatedStorageType> Existing = Container->FindStorage(StorageID);
379 Если (!Existing)
381   Записывает в Existing значение MakeShared<PreAnimatedStorageType>(Definition)
382   Вызывает Existing->Initialize(StorageID, Container)
383   Вызывает Container->AddStorage(StorageID, Existing)
386 Возвращает Existing
```

<a id="sym-1473186"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::ScheduleSetterTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 389 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::ScheduleSetterTasks(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FPropertyStats & Stats,IEntitySystemScheduler * TaskScheduler,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 389–392

```
391 Вызывает ScheduleSetterTasksImpl(Definition, Composites, Stats, TaskScheduler, Linker, FEntityComponentFilter())
```

<a id="sym-1473187"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::ScheduleSetterTasksImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 394 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::ScheduleSetterTasksImpl(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FPropertyStats & Stats,IEntitySystemScheduler * TaskScheduler,UMovieSceneEntitySystemLinker * Linker,const FEntityComponentFilter & AdditionalFilter)
```

AST · строки 394–439

```
396 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
398 Объявляет — const PropertyTraits* TraitsInstance = static_cast<const PropertyTraits*>(Definition.TraitsInstance);
400 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .ReadOneOf(BuiltInComponents->CustomPropertyIndex, BuiltInComponents->FastPropertyOffset, BuiltInComponents->SlowProperty) .ReadAllOf(Definition.GetMetaDataComponent<MetaDataTypes>(MetaDataIndices)...) .ReadAllOf(Composites[CompositeIndices].ComponentTypeID.ReinterpretCast<CompositeTypes>()...) .FilterAll({ Definition.PropertyType }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .CombineFilter(AdditionalFilter) .SetStat(Definition.StatID) .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .template Fork_PerAllocation<CompleteSetterTask>(&Linker->EntityManager, TaskScheduler, TraitsInstance, Definition.CustomPropertyRegistration)
412 Если (bIsComposite)
414   Если (Stats.NumPartialProperties > 0)
416     Операция — using PartialSetterTask = TSetPartialPropertyValues<PropertyTraits, CompositeTypes...>;
418     Объявляет — FComponentMask CompletePropertyMask;
419     Перебор — for (const FPropertyCompositeDefinition& Composite : Composites)
421       Вызывает CompletePropertyMask.Set(Composite.ComponentTypeID)
424     Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .ReadOneOf(BuiltInComponents->CustomPropertyIndex, BuiltInComponents->FastPropertyOffset, BuiltInComponents->SlowProperty) .ReadAllOf(Definition.GetMetaDataComponent<MetaDataTypes>(MetaDataIndices)...) .ReadAnyOf(Composites[CompositeIndices].ComponentTypeID.ReinterpretCast<CompositeTypes>()...) .FilterAny({ CompletePropertyMask }) .FilterAll({ Definition.PropertyType }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .CombineFilter(AdditionalFilter) .FilterOut(CompletePropertyMask) .SetStat(Definition.StatID) .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .template Fork_PerAllocation<PartialSetterTask>(&Linker->EntityManager, TaskScheduler, TraitsInstance, Definition.CustomPropertyRegistration, Composites)
```

<a id="sym-1473188"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::DispatchSetterTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 441 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::DispatchSetterTasks(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FPropertyStats & Stats,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 441–484

```
443 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
445 Объявляет — const PropertyTraits* TraitsInstance = static_cast<const PropertyTraits*>(Definition.TraitsInstance);
447 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .ReadOneOf(BuiltInComponents->CustomPropertyIndex, BuiltInComponents->FastPropertyOffset, BuiltInComponents->SlowProperty) .ReadAllOf(Definition.GetMetaDataComponent<MetaDataTypes>(MetaDataIndices)...) .ReadAllOf(Composites[CompositeIndices].ComponentTypeID.ReinterpretCast<CompositeTypes>()...) .FilterAll({ Definition.PropertyType }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetStat(Definition.StatID) .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .template Dispatch_PerAllocation<CompleteSetterTask>(&Linker->EntityManager, InPrerequisites, &Subsequents, TraitsInstance, Definition.CustomPropertyRegistration)
458 Если (bIsComposite)
460   Если (Stats.NumPartialProperties > 0)
462     Операция — using PartialSetterTask = TSetPartialPropertyValues<PropertyTraits, CompositeTypes...>;
464     Объявляет — FComponentMask CompletePropertyMask;
465     Перебор — for (const FPropertyCompositeDefinition& Composite : Composites)
467       Вызывает CompletePropertyMask.Set(Composite.ComponentTypeID)
470     Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .ReadOneOf(BuiltInComponents->CustomPropertyIndex, BuiltInComponents->FastPropertyOffset, BuiltInComponents->SlowProperty) .ReadAllOf(Definition.GetMetaDataComponent<MetaDataTypes>(MetaDataIndices)...) .ReadAnyOf(Composites[CompositeIndices].ComponentTypeID.ReinterpretCast<CompositeTypes>()...) .FilterAny({ CompletePropertyMask }) .FilterAll({ Definition.PropertyType }) .FilterOut(CompletePropertyMask) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetStat(Definition.StatID) .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .template Dispatch_PerAllocation<PartialSetterTask>(&Linker->EntityManager, InPrerequisites, &Subsequents, TraitsInstance, Definition.CustomPropertyRegistration, Composites)
```

<a id="sym-1473189"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::MakeInitialValueProcessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 486 · function

```
TSharedPtr<IInitialValueProcessor> UE::MovieScene::TPropertyComponentHandlerImpl::MakeInitialValueProcessor(const FPropertyDefinition & Definition)
```

AST · строки 486–494

```
488 Возвращает MakeShared<TInitialValueProcessor<PropertyTraits>>( static_cast<const PropertyTraits*>(Definition.TraitsInstance), Definition.InitialValueType.ReinterpretCast<StorageType>(), Definition.MetaDataTypes, Definition.CustomPropertyRegistration )
```

<a id="sym-1473190"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::RecomposeBlendOperational

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 496 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::RecomposeBlendOperational(const FPropertyDefinition & PropertyDefinition,TArrayView<const FPropertyCompositeDefinition> Composites,const FValueDecompositionParams & InParams,UMovieSceneBlenderSystem * Blender,const FIntermediatePropertyValueConstRef & InCurrentValue,TArrayView<FIntermediatePropertyValue> OutResult)
```

AST · строки 496–499

```
498 Вызывает RecomposeBlendImpl(PropertyDefinition, Composites, InParams, Blender, *InCurrentValue.Cast<StorageType>(), OutResult)
```

<a id="sym-1473191"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::RecomposeBlendImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 501 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::RecomposeBlendImpl(const FPropertyDefinition & PropertyDefinition,TArrayView<const FPropertyCompositeDefinition> Composites,const FValueDecompositionParams & InParams,UMovieSceneBlenderSystem * Blender,const StorageType & InCurrentValue,TArrayView<FIntermediatePropertyValue> OutResults)
```

AST · строки 501–577

```
503 Вызывает check(OutResults.Num() == InParams.Query.Entities.Num())
505 Объявляет — IMovieSceneValueDecomposer* ValueDecomposer = Cast<IMovieSceneValueDecomposer>(Blender);
506 Если (!ValueDecomposer)
508   Завершает вызов без значения
511 Объявляет — FEntityManager& EntityManager = Blender->GetLinker()->EntityManager;
512 Вызывает EntityManager.LockDown()
514 Объявляет — constexpr int32 NumComposites = sizeof...(CompositeTypes);
515 Вызывает check(Composites.Num() == NumComposites)
517 Объявляет — FAlignedDecomposedValue AlignedOutputs[NumComposites];
519 Объявляет — FValueDecompositionParams LocalParams = InParams;
521 Объявляет — FGraphEventArray Tasks;
522 Цикл — for (int32 Index = 0; Index < NumComposites; ++Index)
524   Если ((PropertyDefinition.DoubleCompositeMask & (1 << Index)) == 0)
526     Переходит к следующей итерации — continue;
529   Записывает в LocalParams.ResultComponentType значение Composites[Index].ComponentTypeID
530   Объявляет — FGraphEventRef Task = ValueDecomposer->DispatchDecomposeTask(LocalParams, &AlignedOutputs[Index]);
531   Если (Task)
533     Вызывает Tasks.Add(Task)
537 Если (Tasks.Num() != 0)
539   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks, ENamedThreads::GameThread)
543 Объявляет — TOptionalComponentReader<StorageType> InitialValueComponent;
544 Если (InParams.PropertyEntityID)
546   Объявляет — TComponentTypeID<StorageType> InitialValueType = PropertyDefinition.InitialValueType.ReinterpretCast<StorageType>();
547   Записывает в InitialValueComponent значение EntityManager.ReadComponent(InParams.PropertyEntityID, InitialValueType)
550 Цикл — for (int32 Index = 0; Index < LocalParams.Query.Entities.Num(); ++Index)
552   Объявляет — FMovieSceneEntityID EntityID = LocalParams.Query.Entities[Index];
554   Объявляет — uint8* Result = reinterpret_cast<uint8*>(OutResults[Index].Cast<StorageType>());
556   Цикл — for (int32 CompositeIndex = 0; CompositeIndex < NumComposites; ++CompositeIndex)
558     Если ((PropertyDefinition.DoubleCompositeMask & ( 1 << CompositeIndex)) != 0)
560       Объявляет — const double* InitialValueComposite = nullptr;
561       Объявляет — FAlignedDecomposedValue& AlignedOutput = AlignedOutputs[CompositeIndex];
562       Если (InitialValueComponent)
564         Объявляет — const StorageType* InitialValuePtr = InitialValueComponent.AsPtr();
565         Записывает в InitialValueComposite значение reinterpret_cast<const double*>(reinterpret_cast<const uint8*>(InitialValuePtr) + Composites[CompositeIndex].CompositeOffset)
568       Объявляет — const double NewComposite = *reinterpret_cast<const double*>(reinterpret_cast<const uint8*>(&InCurrentValue) + Composites[CompositeIndex].CompositeOffset);
570       Объявляет — double* RecomposedComposite = reinterpret_cast<double*>(Result + Composites[CompositeIndex].CompositeOffset);
571       Записывает в *RecomposedComposite значение AlignedOutput.Value.Recompose(EntityID, NewComposite, InitialValueComposite)
576 Вызывает EntityManager.ReleaseLockDown()
```

<a id="sym-1473192"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::RecomposeBlendChannel

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 579 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::RecomposeBlendChannel(const FPropertyDefinition & PropertyDefinition,TArrayView<const FPropertyCompositeDefinition> Composites,int32 CompositeIndex,const FValueDecompositionParams & InParams,UMovieSceneBlenderSystem * Blender,double InCurrentValue,TArrayView<double> OutResults)
```

AST · строки 579–634

```
581 Вызывает check(OutResults.Num() == InParams.Query.Entities.Num())
583 Объявляет — constexpr int32 NumComposites = sizeof...(CompositeTypes);
584 Вызывает check(Composites.Num() == NumComposites)
585 Объявляет — const FPropertyCompositeDefinition& Composite = Composites[CompositeIndex];
587 Объявляет — IMovieSceneValueDecomposer* ValueDecomposer = Cast<IMovieSceneValueDecomposer>(Blender);
588 Если (!ValueDecomposer)
590   Завершает вызов без значения
593 Объявляет — FEntityManager& EntityManager = Blender->GetLinker()->EntityManager;
594 Вызывает EntityManager.LockDown()
596 Объявляет — FAlignedDecomposedValue AlignedOutput;
598 Объявляет — FValueDecompositionParams LocalParams = InParams;
600 Записывает в LocalParams.ResultComponentType значение Composite.ComponentTypeID
601 Объявляет — FGraphEventRef Task = ValueDecomposer->DispatchDecomposeTask(LocalParams, &AlignedOutput);
602 Если (Task)
604   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Task, ENamedThreads::GameThread)
608 Объявляет — TOptionalComponentReader<StorageType> InitialValueComponent;
609 Если (InParams.PropertyEntityID)
611   Объявляет — TComponentTypeID<StorageType> InitialValueType = PropertyDefinition.InitialValueType.ReinterpretCast<StorageType>();
612   Записывает в InitialValueComponent значение EntityManager.ReadComponent(InParams.PropertyEntityID, InitialValueType)
615 Цикл — for (int32 Index = 0; Index < LocalParams.Query.Entities.Num(); ++Index)
617   Объявляет — FMovieSceneEntityID EntityID = LocalParams.Query.Entities[Index];
619   Если ((PropertyDefinition.DoubleCompositeMask & (1 << CompositeIndex)) != 0)
621     Объявляет — const double* InitialValueComposite = nullptr;
622     Если (InitialValueComponent)
624       Объявляет — const StorageType* InitialValuePtr = InitialValueComponent.AsPtr();
625       Записывает в InitialValueComposite значение reinterpret_cast<const double*>(reinterpret_cast<const uint8*>(InitialValuePtr) + Composite.CompositeOffset)
628     Объявляет — const double RecomposedComposite = AlignedOutput.Value.Recompose(EntityID, InCurrentValue, InitialValueComposite);
629     Записывает в OutResults[Index] значение RecomposedComposite
633 Вызывает EntityManager.ReleaseLockDown()
```

<a id="sym-1473193"></a>

## UE::MovieScene::TPropertyComponentHandlerImpl::RebuildOperational

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 636 · function

```
void UE::MovieScene::TPropertyComponentHandlerImpl::RebuildOperational(const FPropertyDefinition & PropertyDefinition,TArrayView<const FPropertyCompositeDefinition> Composites,const TArrayView<FMovieSceneEntityID> & EntityIDs,UMovieSceneEntitySystemLinker * Linker,FPropertyComponentArrayView OutResult)
```

AST · строки 636–661

```
638 Объявляет — TArrayView<StorageType> TypedResults = OutResult.ReinterpretCast<StorageType>();
640 Объявляет — constexpr int32 NumComposites = sizeof...(CompositeTypes);
641 Вызывает check(Composites.Num() == NumComposites)
643 Вызывает check(TypedResults.Num() == EntityIDs.Num())
645 Объявляет — FEntityManager& EntityManager = Linker->EntityManager;
647 Цикл — for (int32 Index = 0; Index < EntityIDs.Num(); ++Index)
649   Объявляет — FMovieSceneEntityID EntityID = EntityIDs[Index];
650   Если (!EntityID)
652     Переходит к следующей итерации — continue;
655   Объявляет — FEntityDataLocation Location = EntityManager.GetEntity(EntityIDs[Index]).Data;
657   Вызывает PatchCompositeValue(Composites, &TypedResults[Index], Location.Allocation->TryReadComponents(Composites[CompositeIndices].ComponentTypeID.ReinterpretCast<CompositeTypes>()).ComponentAtIndex(Location.ComponentOffset)... )
```

<a id="sym-1473194"></a>

## UE::MovieScene::CPropertyTraitsDefineHandler::Requires

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 669 · prototype

```
decltype(T::MakeHandler ()) UE::MovieScene::CPropertyTraitsDefineHandler::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1473195"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::AddSoleChannel

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 676 · function

```
TPropertyDefinitionBuilder<PropertyTraits> & UE::MovieScene::TPropertyDefinitionBuilder::AddSoleChannel(TComponentTypeID<typename PropertyTraits::StorageType> InComponent)
```

Границы Ctags · строки 676–694

```
678 Вызывает checkf(Definition == &Registry->GetProperties().Last(), TEXT("Cannot re-define a property type after another has been added."))
679 Вызывает checkf(Definition->CompositeSize == 0, TEXT("Property already has a composite."))
681 Объявляет — FPropertyCompositeDefinition NewChannel = { InComponent, 0 };
682 Вызывает Registry->CompositeDefinitions.Add(NewChannel)
684 Записывает в Definition->CompositeSize значение 1
686 Операция — static_assert(!std::is_same_v<typename PropertyTraits::StorageType, float>, "Please use double-precision composites");
688 Если (std::is_same_v<typename PropertyTraits::StorageType, double>)
690   Записывает в Definition->DoubleCompositeMask значение 1
693 Возвращает *this
```

<a id="sym-1473196"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::SetCustomAccessors

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 697 · function

```
TPropertyDefinitionBuilder<PropertyTraits> & UE::MovieScene::TPropertyDefinitionBuilder::SetCustomAccessors(TCustomPropertyRegistration<PropertyTraits,InlineSize> * InCustomAccessors)
```

Границы Ctags · строки 697–701

```
699 Записывает в Definition->CustomPropertyRegistration значение InCustomAccessors
700 Возвращает *this
```

<a id="sym-1473197"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::SetStat

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 703 · function

```
TPropertyDefinitionBuilder<PropertyTraits> & UE::MovieScene::TPropertyDefinitionBuilder::SetStat(TStatId InStatID)
```

Границы Ctags · строки 703–707

```
705 Записывает в Definition->StatID значение InStatID
706 Возвращает *this
```

<a id="sym-1473198"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::SetBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 710 · function

```
TPropertyDefinitionBuilder<PropertyTraits> & UE::MovieScene::TPropertyDefinitionBuilder::SetBlenderSystem()
```

Границы Ctags · строки 710–714

```
712 Записывает в Definition->BlenderSystemClass значение BlenderSystemType::StaticClass()
713 Возвращает *this
```

<a id="sym-1473199"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::SetBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 716 · function

```
TPropertyDefinitionBuilder<PropertyTraits> & UE::MovieScene::TPropertyDefinitionBuilder::SetBlenderSystem(UClass * BlenderSystemClass)
```

Границы Ctags · строки 716–720

```
718 Записывает в Definition->BlenderSystemClass значение BlenderSystemClass
719 Возвращает *this
```

<a id="sym-1473200"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::SetDefaultTrackType

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 722 · function

```
TPropertyDefinitionBuilder<PropertyTraits> & UE::MovieScene::TPropertyDefinitionBuilder::SetDefaultTrackType(TSubclassOf<UMovieSceneTrack> InDefaultTrackType)
```

Границы Ctags · строки 722–726

```
724 Записывает в Definition->DefaultTrackType значение InDefaultTrackType
725 Возвращает *this
```

<a id="sym-1473201"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::Commit

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 728 · function

```
void UE::MovieScene::TPropertyDefinitionBuilder::Commit()
```

AST · строки 728–739

```
730 Если (TModels_V<CPropertyTraitsDefineHandler, PropertyTraits>)
732   Записывает в Definition->Handler значение PropertyTraits::template MakeHandler<typename PropertyTraits::StorageType>()
734 Иначе
736   Записывает в Definition->Handler значение TPropertyComponentHandler<PropertyTraits, typename PropertyTraits::StorageType>()
738 Вызывает Definition->SetupInitialValueProcessor()
```

<a id="sym-1473202"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::Commit

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 742 · function

```
void UE::MovieScene::TPropertyDefinitionBuilder::Commit(HandlerType && InHandler)
```

AST · строки 742–746

```
744 Записывает в Definition->Handler значение Forward<HandlerType>(InHandler)
745 Вызывает Definition->SetupInitialValueProcessor()
```

<a id="sym-1473203"></a>

## UE::MovieScene::TPropertyDefinitionBuilder::TPropertyDefinitionBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 752 · function

```
UE::MovieScene::TPropertyDefinitionBuilder::TPropertyDefinitionBuilder(FPropertyDefinition * InDefinition,FPropertyRegistry * InRegistry)
```

AST · строки 752–754

```
753 Инициализирует — : Definition(InDefinition), Registry(InRegistry)
754 Пустое тело функции.
```

<a id="sym-1473204"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::TCompositePropertyDefinitionBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 768 · function

```
UE::MovieScene::TCompositePropertyDefinitionBuilder::TCompositePropertyDefinitionBuilder(FPropertyDefinition * InDefinition,FPropertyRegistry * InRegistry)
```

AST · строки 768–770

```
769 Инициализирует — : Definition(InDefinition), Registry(InRegistry)
770 Пустое тело функции.
```

<a id="sym-1473205"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::AddComposite

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 773 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits,Composites...,T> UE::MovieScene::TCompositePropertyDefinitionBuilder::AddComposite(TComponentTypeID<T> InComponent,T StorageType::* DataPtr)
```

AST с фрагментами · строки 773–791

```
775 Вызывает checkf(Definition == &Registry->GetProperties().Last(), TEXT("Cannot re-define a property type after another has been added."))
777 Объявляет — const PTRINT CompositeOffset = (PTRINT)&(((StorageType*)0)->*DataPtr);
779 Объявляет — FPropertyCompositeDefinition NewChannel = { InComponent, static_cast<uint16>(CompositeOffset) };
780 Вызывает Registry->CompositeDefinitions.Add(NewChannel)
782 Операция — static_assert(!std::is_same_v<T, float>, "Please use double-precision composites");
784 Если (std::is_same_v<T, double>)
786   Обновляет Definition->DoubleCompositeMask операцией |= с 1 << Definition->CompositeSize
789 Операция — ++Definition->CompositeSize
790 Возвращает TCompositePropertyDefinitionBuilder<PropertyTraits, Composites..., T>(Definition, Registry)
```

<a id="sym-1473206"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::AddComposite

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 793 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits,Composites...,double> UE::MovieScene::TCompositePropertyDefinitionBuilder::AddComposite(TComponentTypeID<double> InComponent,double StorageType::* DataPtr)
```

AST с фрагментами · строки 793–806

```
795 Вызывает checkf(Definition == &Registry->GetProperties().Last(), TEXT("Cannot re-define a property type after another has been added."))
797 Объявляет — const PTRINT CompositeOffset = (PTRINT)&(((StorageType*)0)->*DataPtr);
799 Объявляет — FPropertyCompositeDefinition NewChannel = { InComponent, static_cast<uint16>(CompositeOffset) };
800 Вызывает Registry->CompositeDefinitions.Add(NewChannel)
802 Обновляет Definition->DoubleCompositeMask операцией |= с 1 << Definition->CompositeSize
804 Операция — ++Definition->CompositeSize
805 Возвращает TCompositePropertyDefinitionBuilder<PropertyTraits, Composites..., double>(Definition, Registry)
```

<a id="sym-1473207"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::SetCustomAccessors

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 809 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits,Composites...> & UE::MovieScene::TCompositePropertyDefinitionBuilder::SetCustomAccessors(TCustomPropertyRegistration<PropertyTraits,InlineSize> * InCustomAccessors)
```

Границы Ctags · строки 809–813

```
811 Записывает в Definition->CustomPropertyRegistration значение InCustomAccessors
812 Возвращает *this
```

<a id="sym-1473208"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::SetBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 816 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits,Composites...> & UE::MovieScene::TCompositePropertyDefinitionBuilder::SetBlenderSystem()
```

Границы Ctags · строки 816–820

```
818 Записывает в Definition->BlenderSystemClass значение BlenderSystemType::StaticClass()
819 Возвращает *this
```

<a id="sym-1473209"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::SetBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 822 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits,Composites...> & UE::MovieScene::TCompositePropertyDefinitionBuilder::SetBlenderSystem(UClass * BlenderSystemClass)
```

Границы Ctags · строки 822–826

```
824 Записывает в Definition->BlenderSystemClass значение BlenderSystemClass
825 Возвращает *this
```

<a id="sym-1473210"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::SetDefaultTrackType

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 828 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits,Composites...> & UE::MovieScene::TCompositePropertyDefinitionBuilder::SetDefaultTrackType(TSubclassOf<UMovieSceneTrack> InDefaultTrackType)
```

Границы Ctags · строки 828–832

```
830 Записывает в Definition->DefaultTrackType значение InDefaultTrackType
831 Возвращает *this
```

<a id="sym-1473211"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::Commit

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 834 · function

```
void UE::MovieScene::TCompositePropertyDefinitionBuilder::Commit()
```

AST · строки 834–845

```
836 Если (TModels_V<CPropertyTraitsDefineHandler, PropertyTraits, Composites...>)
838   Записывает в Definition->Handler значение PropertyTraits::template MakeHandler<Composites...>()
840 Иначе
842   Записывает в Definition->Handler значение TPropertyComponentHandler<PropertyTraits, Composites...>()
844 Вызывает Definition->SetupInitialValueProcessor()
```

<a id="sym-1473212"></a>

## UE::MovieScene::TCompositePropertyDefinitionBuilder::Commit

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 848 · function

```
void UE::MovieScene::TCompositePropertyDefinitionBuilder::Commit(HandlerType && InHandler)
```

AST · строки 848–852

```
850 Записывает в Definition->Handler значение Forward<HandlerType>(InHandler)
851 Вызывает Definition->SetupInitialValueProcessor()
```

<a id="sym-1473213"></a>

## UE::MovieScene::FPropertyRecomposerPropertyInfo::Invalid

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 869 · function

```
FPropertyRecomposerPropertyInfo UE::MovieScene::FPropertyRecomposerPropertyInfo::Invalid()
```

AST · строки 869–872

```
871 Возвращает FPropertyRecomposerPropertyInfo { INVALID_BLEND_CHANNEL, nullptr, FMovieSceneEntityID::Invalid() }
```

<a id="sym-1473214"></a>

## UE::MovieScene::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 875 · prototype

```
UE::MovieScene::DECLARE_DELEGATE_RetVal_TwoParams(FPropertyRecomposerPropertyInfo,FOnGetPropertyRecomposerPropertyInfo,FMovieSceneEntityID,UObject *)
```

Явное объявление · строки 875–875

```
Объявляет одноадресный делегат. Аргументы объявления — (FPropertyRecomposerPropertyInfo,FOnGetPropertyRecomposerPropertyInfo,FMovieSceneEntityID,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1473215"></a>

## UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 880 · prototype

```
TRecompositionResult<typename PropertyTraits::StorageType> UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational(const TPropertyComponents<PropertyTraits> & InComponents,const FDecompositionQuery & InQuery,const typename PropertyTraits::StorageType & InCurrentValue)
```

[Разбор связанной реализации](symbols-1474.md#sym-1473217)

<a id="sym-1473216"></a>

## UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 882 · prototype

```
FRecompositionResult UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational(const FPropertyDefinition & InPropertyDefinition,const FDecompositionQuery & InQuery,const FIntermediatePropertyValueConstRef & InCurrentValue)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468367)

<a id="sym-1473217"></a>

## UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyComponentHandler.h, строка 888 · function

```
TRecompositionResult<typename PropertyTraits::StorageType> UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational(const TPropertyComponents<PropertyTraits> & Components,const FDecompositionQuery & InQuery,const typename PropertyTraits::StorageType & InCurrentValue)
```

AST · строки 888–935

```
890 Объявляет — using namespace UE::MovieScene;
892 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
893 Объявляет — const FPropertyDefinition& PropertyDefinition = BuiltInComponents->PropertyRegistry.GetDefinition(Components.CompositeID);
895 Объявляет — TRecompositionResult<typename PropertyTraits::StorageType> Result(InCurrentValue, InQuery.Entities.Num());
897 Если (InQuery.Entities.Num() == 0)
899   Возвращает Result
902 Объявляет — const FPropertyRecomposerPropertyInfo Property = OnGetPropertyInfo.Execute(InQuery.Entities[0], InQuery.Object);
904 Если (Property.BlendChannel == FPropertyRecomposerPropertyInfo::INVALID_BLEND_CHANNEL)
906   Возвращает Result
909 Объявляет — UMovieSceneBlenderSystem* Blender = Property.BlenderSystem;
910 Если (!Blender)
912   Возвращает Result
915 Объявляет — FValueDecompositionParams Params;
916 Записывает в Params.Query значение InQuery
917 Записывает в Params.PropertyEntityID значение Property.PropertyEntityID
918 Записывает в Params.DecomposeBlendChannel значение Property.BlendChannel
919 Записывает в Params.PropertyTag значение PropertyDefinition.PropertyType
921 Объявляет — TArrayView<const FPropertyCompositeDefinition> Composites = BuiltInComponents->PropertyRegistry.GetComposites(PropertyDefinition);
925 Объявляет — TArray<FIntermediatePropertyValue, TInlineAllocator<16>> ErasedValues;
926 Вызывает ErasedValues.Reserve(Result.Values.Num())
927 Цикл — for (int32 Index = 0; Index < Result.Values.Num(); ++Index)
929   Вызывает ErasedValues.Emplace(FIntermediatePropertyValue::FromAddress(&Result.Values[Index]))
932 Объявляет — FIntermediatePropertyValueConstRef CurrentValueErased(&InCurrentValue);
933 Вызывает PropertyDefinition.Handler->RecomposeBlendOperational(PropertyDefinition, Composites, Params, Blender, CurrentValueErased, ErasedValues)
934 Возвращает Result
```

<a id="sym-1473218"></a>

## UE::MovieScene::CPublicMetaDataRetrievable::Requires

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyMetaData.h, строка 26 · prototype

```
T::PublicMetaData UE::MovieScene::CPublicMetaDataRetrievable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1473219"></a>

## UE::MovieScene::TPropertyMetaDataComponents::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyMetaData.h, строка 55 · prototype

```
void UE::MovieScene::TPropertyMetaDataComponents::Initialize(FComponentRegistry * ComponentRegistry,MakeTCHARPtr<MetaDataTypes>...DebugNames)
```

[Разбор связанной реализации](symbols-1474.md#sym-1473220)

Комментарий исходника

```
#include "EntitySystem/MovieScenePropertyMetaData.inl" for definition
```

<a id="sym-1473220"></a>

## UE::MovieScene::TPropertyMetaDataComponents::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyMetaData.inl, строка 16 · function

```
void UE::MovieScene::TPropertyMetaDataComponents::Initialize(FComponentRegistry * ComponentRegistry,MakeTCHARPtr<MetaDataTypes>...DebugNames)
```

AST · строки 16–19

```
18 Вызывает Initialize(ComponentRegistry->NewComponentType<MetaDataTypes...>(DebugNames, EComponentTypeFlags::CopyToOutput)...)
```

<a id="sym-1473221"></a>

## UE::MovieScene::FPropertyDefinition::FPropertyDefinition

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 67 · prototype

```
UE::MovieScene::FPropertyDefinition::FPropertyDefinition()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473222"></a>

## UE::MovieScene::FPropertyDefinition::FPropertyDefinition

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 69 · function

```
UE::MovieScene::FPropertyDefinition::FPropertyDefinition(uint16 InVariableSizeCompositeOffset,FComponentTypeID InPropertyType,FComponentTypeID InInitialValueType)
```

AST · строки 69–81

```
72 Инициализирует — : CustomPropertyRegistration(nullptr) , TraitsInstance(nullptr) , DoubleCompositeMask(0) , VariableSizeCompositeOffset(InVariableSizeCompositeOffset) , CompositeSize(0) , PropertyType(InPropertyType) , InitialValueType(InInitialValueType) , BlenderSystemClass(nullptr)
80 Пустое тело функции.
```

<a id="sym-1473223"></a>

## UE::MovieScene::FPropertyDefinition::FPropertyDefinition

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 83 · prototype

```
UE::MovieScene::FPropertyDefinition::FPropertyDefinition(FPropertyDefinition &&)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473224"></a>

## UE::MovieScene::FPropertyDefinition::FPropertyDefinition

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 84 · prototype

```
UE::MovieScene::FPropertyDefinition::FPropertyDefinition(const FPropertyDefinition &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473225"></a>

## UE::MovieScene::FPropertyDefinition::GetMetaDataComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 92 · function

```
TComponentTypeID<T> UE::MovieScene::FPropertyDefinition::GetMetaDataComponent(int32 Index) const
```

AST · строки 92–95

```
94 Возвращает MetaDataTypes[Index].ReinterpretCast<T>()
```

<a id="sym-1473226"></a>

## UE::MovieScene::FPropertyDefinition::SetupInitialValueProcessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 100 · prototype

```
void UE::MovieScene::FPropertyDefinition::SetupInitialValueProcessor() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468374)

Комментарий исходника

```
Sets up an initial value processor for this property type
```

<a id="sym-1473227"></a>

## UE::MovieScene::FPropertyRegistry::FPropertyRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 168 · prototype

```
UE::MovieScene::FPropertyRegistry::FPropertyRegistry()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473228"></a>

## UE::MovieScene::FPropertyRegistry::FPropertyRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 170 · prototype

```
UE::MovieScene::FPropertyRegistry::FPropertyRegistry(FPropertyRegistry &&)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473229"></a>

## UE::MovieScene::FPropertyRegistry::FPropertyRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 171 · prototype

```
UE::MovieScene::FPropertyRegistry::FPropertyRegistry(const FPropertyRegistry &)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473230"></a>

## UE::MovieScene::FPropertyRegistry::ResolveFastProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 181 · prototype

```
TOptional<FResolvedFastProperty> UE::MovieScene::FPropertyRegistry::ResolveFastProperty(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding,FCustomAccessorView CustomAccessors)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468371)

Комментарий исходника

```
Resolve a property to either a fast ptr offset, or a custom property accessor based on the specified array

@param Object          The object to resolve the property for
@param PropertyBinding The property binding to resolve
@param CustomAccessors A view to an array of custom accessors (as retrieved from ICustomPropertyRegistration::GetAccessors)
@return An optional variant specifying the resolved property if it resolved successfully
```

<a id="sym-1473231"></a>

## UE::MovieScene::FPropertyRegistry::ResolveProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 191 · prototype

```
TOptional<FResolvedProperty> UE::MovieScene::FPropertyRegistry::ResolveProperty(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding,FCustomAccessorView CustomAccessors)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468372)

Комментарий исходника

```
Resolve a property to either a fast ptr offset, or a custom property accessor based on the specified array falling back to a slow instance binding if possible

@param Object          The object to resolve the property for
@param PropertyBinding The property binding to resolve
@param CustomAccessors A view to an array of custom accessors (as retrieved from ICustomPropertyRegistration::GetAccessors)
@return An optional variant specifying the resolved property if it resolved successfully
```

<a id="sym-1473232"></a>

## UE::MovieScene::FPropertyRegistry::DefineCompositeProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 200 · function

```
TCompositePropertyDefinitionBuilder<PropertyTraits> UE::MovieScene::FPropertyRegistry::DefineCompositeProperty(TPropertyComponents<PropertyTraits> & InOutPropertyComponents,const TCHAR * InStatName)
```

AST · строки 200–206

```
202 Вызывает DefinePropertyImpl(InOutPropertyComponents, InStatName)
203 Объявляет — FPropertyDefinition* Property = &Properties[InOutPropertyComponents.CompositeID.AsIndex()];
204 Записывает в Property->TraitsInstance значение &InOutPropertyComponents.PropertyTraits
205 Возвращает TCompositePropertyDefinitionBuilder<PropertyTraits>(Property, this)
```

<a id="sym-1473233"></a>

## UE::MovieScene::FPropertyRegistry::DefineProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 215 · function

```
TPropertyDefinitionBuilder<PropertyTraits> UE::MovieScene::FPropertyRegistry::DefineProperty(TPropertyComponents<PropertyTraits> & InOutPropertyComponents,const TCHAR * InStatName)
```

AST · строки 215–221

```
217 Вызывает DefinePropertyImpl(InOutPropertyComponents, InStatName)
218 Объявляет — FPropertyDefinition* Property = &Properties[InOutPropertyComponents.CompositeID.AsIndex()];
219 Записывает в Property->TraitsInstance значение &InOutPropertyComponents.PropertyTraits
220 Возвращает TPropertyDefinitionBuilder<PropertyTraits>(Property, this)
```

<a id="sym-1473234"></a>

## UE::MovieScene::FPropertyRegistry::GetDefinition

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 226 · function

```
const FPropertyDefinition & UE::MovieScene::FPropertyRegistry::GetDefinition(FCompositePropertyTypeID PropertyID) const
```

Возвращает результат индексирования Properties значением PropertyID.TypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Properties.

Границы Ctags · строки 226–229

```
228 Возвращает Properties[PropertyID.TypeIndex]
```

<a id="sym-1473235"></a>

## UE::MovieScene::FPropertyRegistry::GetProperties

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 234 · function

```
TArrayView<const FPropertyDefinition> UE::MovieScene::FPropertyRegistry::GetProperties() const
```

AST · строки 234–237

```
236 Возвращает Properties
```

<a id="sym-1473236"></a>

## UE::MovieScene::FPropertyRegistry::FindPropertyDefinition

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 242 · prototype

```
const FPropertyDefinition * UE::MovieScene::FPropertyRegistry::FindPropertyDefinition(FComponentTypeID ComponentTypeID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468373)

Комментарий исходника

```
Access all the properties currently registered
```

<a id="sym-1473237"></a>

## UE::MovieScene::FPropertyRegistry::GetComposites

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 247 · function

```
TArrayView<const FPropertyCompositeDefinition> UE::MovieScene::FPropertyRegistry::GetComposites(const FPropertyDefinition & Property) const
```

AST · строки 247–252

```
249 Объявляет — const int32 CompositeOffset = Property.VariableSizeCompositeOffset;
250 Объявляет — const int32 NumComposites = Property.CompositeSize;
251 Возвращает MakeArrayView(CompositeDefinitions.GetData() + CompositeOffset, NumComposites)
```

<a id="sym-1473238"></a>

## UE::MovieScene::FPropertyRegistry::GetComposites

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 257 · function

```
TArrayView<const FPropertyCompositeDefinition> UE::MovieScene::FPropertyRegistry::GetComposites(FCompositePropertyTypeID PropertyID) const
```

AST · строки 257–260

```
259 Возвращает GetComposites(GetDefinition(PropertyID))
```

<a id="sym-1473239"></a>

## UE::MovieScene::FPropertyRegistry::DefinePropertyImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyRegistry.h, строка 277 · function

```
void UE::MovieScene::FPropertyRegistry::DefinePropertyImpl(TPropertyComponents<PropertyTraits> & InOutPropertyComponents,const TCHAR * InStatName)
```

AST · строки 277–320

```
279 Операция — using StorageType = typename PropertyTraits::StorageType;
281 Объявляет — const int32 CompositeOffsetInt32 = CompositeDefinitions.Num();
282 Вызывает checkf(CompositeOffsetInt32 <= MAX_uint16, TEXT("Maximum number of composite definitions reached"))
284 Объявляет — const uint16 CompositeOffset = static_cast<uint16>(CompositeOffsetInt32);
286 Объявляет — TStatId StatID;
288 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS
290   Ветка препроцессора — #if STATS
292     Записывает в StatID значение FDynamicStats::CreateStatId<STAT_GROUP_TO_FStatGroup(STATGROUP_MovieSceneECS)>( FName(InStatName) )
293     Ветка препроцессора — #else
295       Объявляет — const auto& ConversionData = StringCast<PROFILER_CHAR>(InStatName);
296       Объявляет — const int32 NumStorageChars = (ConversionData.Length() + 1);
299       Объявляет — PROFILER_CHAR* StoragePtr = new PROFILER_CHAR[NumStorageChars];
300       Вызывает FMemory::Memcpy(StoragePtr, ConversionData.Get(), NumStorageChars * sizeof(PROFILER_CHAR))
302       Записывает в StatID значение TStatId(StoragePtr)
306 Объявляет — FPropertyDefinition NewDefinition( CompositeOffset, InOutPropertyComponents.PropertyTag, InOutPropertyComponents.InitialValue);
311 Записывает в NewDefinition.StatID значение StatID
313 Записывает в NewDefinition.MetaDataTypes значение InOutPropertyComponents.MetaDataComponents.GetTypes()
314 Вызывает checkf(!NewDefinition.MetaDataTypes.Contains(FComponentTypeID()), TEXT("Property meta-data component is not defined"))
316 Объявляет — const int32 NewPropertyIndex = Properties.Add(MoveTemp(NewDefinition));
318 Вызывает checkf(!InOutPropertyComponents.CompositeID, TEXT("Property already defined"))
319 Записывает в static_cast<FCompositePropertyTypeID&>(InOutPropertyComponents.CompositeID) значение FCompositePropertyTypeID::FromIndex(NewPropertyIndex)
```

<a id="sym-1473240"></a>

## UE::MovieScene::TBaseStructure::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 18 · prototype

```
UE::MovieScene::TBaseStructure::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1473241"></a>

## UE::MovieScene::TVariantPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 28 · function

```
bool UE::MovieScene::TVariantPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 28–35

```
30 Если (const FStructProperty* StructProp = CastField<FStructProperty>(&InProperty))
32   Возвращает StructProp->Struct == TVariantStructure<T>::Get()
34 Возвращает false
```

<a id="sym-1473242"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 41 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 41–48

```
43 Если (const FStructProperty* StructProp = CastField<FStructProperty>(&InProperty))
45   Возвращает StructProp->Struct == TBaseStructure<T>::Get()
47 Возвращает false
```

<a id="sym-1473243"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 53 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 53–56

```
55 Возвращает InProperty.IsA<FFloatProperty>()
```

<a id="sym-1473244"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 61 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 61–64

```
63 Возвращает InProperty.IsA<FDoubleProperty>()
```

<a id="sym-1473245"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 69 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 69–72

```
71 Возвращает InProperty.IsA<FStrProperty>()
```

<a id="sym-1473246"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 77 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 77–80

```
79 Возвращает InProperty.IsA<FTextProperty>()
```

<a id="sym-1473247"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 85 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 85–88

```
87 Возвращает InProperty.IsA<FBoolProperty>()
```

<a id="sym-1473248"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 94 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 94–97

```
96 Возвращает InProperty.IsA<FByteProperty>() || InProperty.IsA<FEnumProperty>()
```

<a id="sym-1473249"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 103 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 103–106

```
105 Возвращает InProperty.IsA<FInt8Property>()
```

<a id="sym-1473250"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 111 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 111–114

```
113 Возвращает InProperty.IsA<FInt16Property>()
```

<a id="sym-1473251"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 119 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 119–122

```
121 Возвращает InProperty.IsA<FIntProperty>()
```

<a id="sym-1473252"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 127 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 127–130

```
129 Возвращает InProperty.IsA<FInt64Property>()
```

<a id="sym-1473253"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 135 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 135–138

```
137 Возвращает InProperty.IsA<FObjectPropertyBase>()
```

<a id="sym-1473254"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 156 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 156–163

```
158 Если (const FStructProperty* StructProp = CastField<FStructProperty>(&InProperty))
160   Возвращает StructProp->Struct == TBaseStructure<FVector2D>::Get()
162 Возвращает false
```

<a id="sym-1473255"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 168 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 168–176

```
170 Если (const FStructProperty* StructProp = CastField<FStructProperty>(&InProperty))
172   Возвращает StructProp->Struct == TVariantStructure<FVector3d>::Get() || StructProp->Struct == TBaseStructure<FVector>::Get()
175 Возвращает false
```

<a id="sym-1473256"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySupport.h, строка 181 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

AST · строки 181–189

```
183 Если (const FStructProperty* StructProp = CastField<FStructProperty>(&InProperty))
185   Возвращает StructProp->Struct == TVariantStructure<FVector4d>::Get() || StructProp->Struct == TBaseStructure<FVector4>::Get()
188 Возвращает false
```

<a id="sym-1473257"></a>

## UE::MovieScene::FCompositePropertyTypeID::FCompositePropertyTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 29 · function

```
UE::MovieScene::FCompositePropertyTypeID::FCompositePropertyTypeID()
```

AST · строки 29–29

```
29 Инициализирует — : TypeIndex(INDEX_NONE)
29 Пустое тело функции.
```

<a id="sym-1473258"></a>

## UE::MovieScene::FCompositePropertyTypeID::FromIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 31 · function

```
FCompositePropertyTypeID UE::MovieScene::FCompositePropertyTypeID::FromIndex(int32 Index)
```

AST · строки 31–34

```
33 Возвращает FCompositePropertyTypeID{ Index }
```

<a id="sym-1473259"></a>

## UE::MovieScene::FCompositePropertyTypeID::AsIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 36 · function

```
int32 UE::MovieScene::FCompositePropertyTypeID::AsIndex() const
```

AST · строки 36–39

```
38 Возвращает TypeIndex
```

<a id="sym-1473260"></a>

## UE::MovieScene::FCompositePropertyTypeID::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 41 · function

```
UE::MovieScene::FCompositePropertyTypeID::operator bool() const
```

Результат определяет оператор != для левого операнда TypeIndex и правого операнда INDEX_NONE.

Границы Ctags · строки 41–44

```
43 Возвращает TypeIndex != INDEX_NONE
```

<a id="sym-1473261"></a>

## UE::MovieScene::FCompositePropertyTypeID::FCompositePropertyTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 47 · function

```
UE::MovieScene::FCompositePropertyTypeID::FCompositePropertyTypeID(int32 InTypeIndex)
```

AST · строки 47–47

```
47 Инициализирует — : TypeIndex(InTypeIndex)
47 Пустое тело функции.
```

<a id="sym-1473262"></a>

## UE::MovieScene::TCustomPropertyAccessor::TCustomPropertyAccessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 153 · function

```
UE::MovieScene::TCustomPropertyAccessor::TCustomPropertyAccessor(UClass * InClass,FName InPropertyPath,const TCustomPropertyAccessorFunctions<PropertyTraits> & InFunctions)
```

AST · строки 153–156

```
154 Инициализирует — : FCustomPropertyAccessor{ InClass, InPropertyPath } , Functions(InFunctions)
156 Пустое тело функции.
```

<a id="sym-1473263"></a>

## UE::MovieScene::FCustomAccessorView::FCustomAccessorView

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 165 · function

```
UE::MovieScene::FCustomAccessorView::FCustomAccessorView()
```

AST · строки 165–169

```
166 Инициализирует — : Base(nullptr) , ViewNum(0) , Stride(0)
169 Пустое тело функции.
```

<a id="sym-1473264"></a>

## UE::MovieScene::FCustomAccessorView::FCustomAccessorView

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 172 · function

```
UE::MovieScene::FCustomAccessorView::FCustomAccessorView(const TArray<T,Allocator> & InArray)
```

AST · строки 172–176

```
173 Инициализирует — : Base(reinterpret_cast<const uint8*>(InArray.GetData())) , ViewNum(InArray.Num()) , Stride(sizeof(T))
176 Пустое тело функции.
```

<a id="sym-1473265"></a>

## UE::MovieScene::FCustomAccessorView::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 178 · function

```
const FCustomPropertyAccessor & UE::MovieScene::FCustomAccessorView::operator [](int32 InIndex) const
```

Границы Ctags · строки 178–181

```
180 Возвращает *reinterpret_cast<const FCustomPropertyAccessor*>(Base + InIndex*Stride)
```

<a id="sym-1473266"></a>

## UE::MovieScene::FCustomAccessorView::Num

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 183 · function

```
int32 UE::MovieScene::FCustomAccessorView::Num() const
```

AST · строки 183–186

```
185 Возвращает ViewNum
```

<a id="sym-1473267"></a>

## UE::MovieScene::FCustomAccessorView::FindCustomAccessorIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 188 · function

```
int32 UE::MovieScene::FCustomAccessorView::FindCustomAccessorIndex(UClass * ClassType,FName PropertyPath) const
```

AST · строки 188–206

```
190 Объявляет — UClass* StopIterationAt = UObject::StaticClass();
192 Цикл с условием — while (ClassType != StopIterationAt)
194   Цикл — for (int32 Index = 0; Index < ViewNum; ++Index)
196     Объявляет — const FCustomPropertyAccessor& Accessor = (*this)[Index];
197     Если (Accessor.Class == ClassType && Accessor.PropertyPath == PropertyPath)
199       Возвращает Index
202   Записывает в ClassType значение ClassType->GetSuperClass()
205 Возвращает INDEX_NONE
```

<a id="sym-1473268"></a>

## UE::MovieScene::ICustomPropertyRegistration::~ICustomPropertyRegistration

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 217 · prototype

```
UE::MovieScene::ICustomPropertyRegistration::~ICustomPropertyRegistration()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473269"></a>

## UE::MovieScene::ICustomPropertyRegistration::GetAccessors

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 219 · prototype

```
FCustomAccessorView UE::MovieScene::ICustomPropertyRegistration::GetAccessors() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473270"></a>

## UE::MovieScene::AddGlobalCustomAccessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 223 · prototype

```
void UE::MovieScene::AddGlobalCustomAccessor(const UClass * ClassType,FName PropertyPath)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468375)

<a id="sym-1473271"></a>

## UE::MovieScene::RemoveGlobalCustomAccessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 224 · prototype

```
void UE::MovieScene::RemoveGlobalCustomAccessor(const UClass * ClassType,FName PropertyPath)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468376)

<a id="sym-1473272"></a>

## UE::MovieScene::GlobalCustomAccessorExists

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 225 · prototype

```
bool UE::MovieScene::GlobalCustomAccessorExists(const UClass * ClassType,TStringView<WIDECHAR> PropertyPath)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468377)

<a id="sym-1473273"></a>

## UE::MovieScene::GlobalCustomAccessorExists

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 226 · prototype

```
bool UE::MovieScene::GlobalCustomAccessorExists(const UClass * ClassType,TStringView<ANSICHAR> PropertyPath)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468378)

<a id="sym-1473274"></a>

## UE::MovieScene::TCustomPropertyRegistration::GetAccessors

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 236 · function

```
FCustomAccessorView UE::MovieScene::TCustomPropertyRegistration::GetAccessors() const
```

Возвращает результат FCustomAccessorView с аргументами CustomAccessors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FCustomAccessorView(CustomAccessors)
```

<a id="sym-1473275"></a>

## UE::MovieScene::TCustomPropertyRegistration::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 241 · function

```
void UE::MovieScene::TCustomPropertyRegistration::Add(UClass * ClassType,FName PropertyName,GetterFunc Getter,SetterFunc Setter)
```

AST · строки 241–247

```
243 Вызывает CustomAccessors.Add(TCustomPropertyAccessor<PropertyTraits>{ ClassType, PropertyName, { Getter, Setter } })
244 Ветка препроцессора — #if WITH_EDITOR
245   Вызывает AddGlobalCustomAccessor(ClassType, PropertyName)
```

<a id="sym-1473276"></a>

## UE::MovieScene::TCustomPropertyRegistration::Remove

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 249 · function

```
void UE::MovieScene::TCustomPropertyRegistration::Remove(UClass * ClassType,FName PropertyName)
```

AST · строки 249–264

```
251 Цикл — for (int32 Index = CustomAccessors.Num()-1; Index >= 0; --Index)
253   Объявляет — TCustomPropertyAccessor<PropertyTraits>& Accessor = CustomAccessors[Index];
254   Если (Accessor.Class == ClassType && Accessor.PropertyPath == PropertyName)
256     Ветка препроцессора — #if WITH_EDITOR
257       Вызывает RemoveGlobalCustomAccessor(Accessor.Class, Accessor.PropertyPath)
260     Записывает в Accessor.Class значение nullptr
261     Записывает в Accessor.PropertyPath значение NAME_None
```

<a id="sym-1473277"></a>

## UE::MovieScene::TCustomPropertyRegistration::RemoveAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 266 · function

```
void UE::MovieScene::TCustomPropertyRegistration::RemoveAll(UClass * ClassType)
```

AST · строки 266–281

```
268 Цикл — for (int32 Index = CustomAccessors.Num()-1; Index >= 0; --Index)
270   Объявляет — TCustomPropertyAccessor<PropertyTraits>& Accessor = CustomAccessors[Index];
271   Если (Accessor.Class == ClassType)
273     Ветка препроцессора — #if WITH_EDITOR
274       Вызывает RemoveGlobalCustomAccessor(Accessor.Class, Accessor.PropertyPath)
277     Записывает в Accessor.Class значение nullptr
278     Записывает в Accessor.PropertyPath значение NAME_None
```

<a id="sym-1473278"></a>

## UE::MovieScene::TSetPropertyValuesImpl::TSetPropertyValuesImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 323 · function

```
UE::MovieScene::TSetPropertyValuesImpl::TSetPropertyValuesImpl(const PropertyTraits * InTraits,const ICustomPropertyRegistration * InCustomProperties)
```

AST · строки 323–331

```
324 Инициализирует — : Traits(InTraits) , CustomProperties(InCustomProperties)
327 Если (CustomProperties)
329   Записывает в CustomAccessors значение CustomProperties->GetAccessors()
```

<a id="sym-1473279"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 343 · prototype

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity(UObject * InObject,FCustomPropertyIndex CustomIndex,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,InParamType ValueToSet) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473298)

Комментарий исходника

```
Task callback that applies a value to an object property via a custom native setter function
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<FCustomPropertyIndex>(...) )
    .Read( TComponentTypeID<PropertyType>(...) )
    .Dispatch_PerEntity<TSetPropertyValues<PropertyType>>(...);
```

<a id="sym-1473280"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 355 · prototype

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,InParamType ValueToSet) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473299)

Комментарий исходника

```
Task callback that applies a value to an object property via a fast pointer offset
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<uint16>(...) )
    .Read( TComponentTypeID<PropertyType>(...) )
    .Dispatch_PerEntity<TSetPropertyValues<PropertyType>>(...);
```

<a id="sym-1473281"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 368 · prototype

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,InParamType ValueToSet) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473300)

Комментарий исходника

```
Task callback that applies a value to an object property via a slow (legacy) track instance binding
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .Read( TComponentTypeID<PropertyType>(...) )
    .Dispatch_PerEntity<TSetPropertyValues<PropertyType>>(...);
```

<a id="sym-1473282"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 385 · prototype

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaDataComponents,TRead<StorageType> PropertyValueComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473301)

Комментарий исходника

```
Task callback that applies properties for a whole allocation of entities with either an FCustomPropertyIndex, uint16 or TSharedPtr<FTrackInstancePropertyBindings> property component
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read(      TComponentTypeID<UObject*>(...) )
    .ReadOneOf( TComponentTypeID<FCustomPropertyIndex>(...), TComponentTypeID<uint16>(...), TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .Read(      TComponentTypeID<PropertyType>(...) )
    .Dispatch_PerAllocation<TSetPropertyValues<PropertyType>>(...);
```

<a id="sym-1473283"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 398 · prototype

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaDataComponents,TRead<StorageType> PropertyValueComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473302)

Комментарий исходника

```
Task callback that applies properties for a whole allocation of entities with either a uint16 or TSharedPtr<FTrackInstancePropertyBindings> property component
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read(      TComponentTypeID<UObject*>(...) )
    .ReadOneOf( TComponentTypeID<uint16>(...), TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .Read(      TComponentTypeID<PropertyType>(...) )
    .Dispatch_PerAllocation<TSetPropertyValues<PropertyType>>(...);
```

<a id="sym-1473284"></a>

## UE::MovieScene::TSetPropertyValues::TSetPropertyValues

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 439 · function

```
UE::MovieScene::TSetPropertyValues::TSetPropertyValues(const PropertyTraits * InTraits,const ICustomPropertyRegistration * InCustomProperties)
```

AST · строки 439–441

```
440 Инициализирует — : TSetPropertyValuesImpl<PropertyTraits, typename PropertyTraits::MetaDataType>(InTraits, InCustomProperties)
441 Пустое тело функции.
```

<a id="sym-1473285"></a>

## UE::MovieScene::TGetPropertyValuesImpl::TGetPropertyValuesImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 457 · function

```
UE::MovieScene::TGetPropertyValuesImpl::TGetPropertyValuesImpl(const PropertyTraits * InTraits,const ICustomPropertyRegistration * InCustomProperties)
```

AST · строки 457–465

```
458 Инициализирует — : Traits(InTraits) , CustomProperties(InCustomProperties)
461 Если (CustomProperties)
463   Записывает в CustomAccessors значение CustomProperties->GetAccessors()
```

<a id="sym-1473286"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 477 · prototype

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity(UObject * InObject,FCustomPropertyIndex CustomPropertyIndex,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473303)

Комментарий исходника

```
Task callback that retrieves the object's current value via a custom native setter function, and writes it to the specified output variable
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<FCustomPropertyIndex>(...) )
    .Write( TComponentTypeID<StorageType>(...) )
    .Dispatch_PerEntity<TGetPropertyValues<PropertyType, StorageType>>(...);
```

<a id="sym-1473287"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 490 · prototype

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473304)

Комментарий исходника

```
Task callback that retrieves the object's current value via a fast pointer offset, and writes it to the specified output variable
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<uint16>(...) )
    .ReadAllOf( TComponentTypeID<MetaData>(...)... )
    .Read( TComponentTypeID<StorageType>(...) )
    .Dispatch_PerEntity<TGetPropertyValues<PropertyType, StorageType>>(...);
```

<a id="sym-1473288"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 503 · prototype

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473305)

Комментарий исходника

```
Task callback that retrieves the object's current value via a slow (legacy) track instance binding, and writes it to the specified output variable
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .ReadAllOf( TComponentTypeID<MetaData>(...)... )
    .Read( TComponentTypeID<StorageType>(...) )
    .Dispatch_PerEntity<TGetPropertyValues<PropertyType, StorageType>>(...);
```

<a id="sym-1473289"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 522 · prototype

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaDataComponents,TWrite<StorageType> OutValueComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473306)

Комментарий исходника

```
Task callback that writes current property values for objects into an output component for a whole allocation of entities with either an FCustomPropertyIndex, uint16 or TSharedPtr<FTrackInstancePropertyBindings> property component
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read(      TComponentTypeID<UObject*>(...) )
    .ReadOneOf( TComponentTypeID<FCustomPropertyIndex>(...), TComponentTypeID<uint16>(...), TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .ReadAllOf( TComponentTypeID<MetaData>(...)... )
    .Write(     TComponentTypeID<StorageType>(...) )
    .Dispatch_PerAllocation<TGetPropertyValues<PropertyType, StorageType>>(...);
```

<a id="sym-1473290"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 536 · prototype

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaDataComponents,TWrite<StorageType> OutValueComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473307)

Комментарий исходника

```
Task callback that writes current property values for objects into an output component for a whole allocation of entities with either a uint16 or TSharedPtr<FTrackInstancePropertyBindings> property component
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read(      TComponentTypeID<UObject*>(...) )
    .ReadOneOf( TComponentTypeID<uint16>(...), TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .ReadAllOf( TComponentTypeID<MetaData>(...)... )
    .Write(     TComponentTypeID<StorageType>(...) )
    .Dispatch_PerAllocation<TGetPropertyValues<PropertyType ,StorageType>>(...);
```

<a id="sym-1473291"></a>

## UE::MovieScene::TGetPropertyValues::TGetPropertyValues

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 549 · function

```
UE::MovieScene::TGetPropertyValues::TGetPropertyValues(const PropertyTraits * InTraits,const ICustomPropertyRegistration * InCustomProperties)
```

AST · строки 549–551

```
550 Инициализирует — : TGetPropertyValuesImpl<PropertyTraits, typename PropertyTraits::MetaDataType>(InTraits, InCustomProperties)
551 Пустое тело функции.
```

<a id="sym-1473292"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::TSetCompositePropertyValuesImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 594 · function

```
UE::MovieScene::TSetCompositePropertyValuesImpl::TSetCompositePropertyValuesImpl(const PropertyTraits * InTraits,const ICustomPropertyRegistration * InCustomProperties)
```

AST · строки 594–602

```
595 Инициализирует — : Traits(InTraits) , CustomProperties(InCustomProperties)
598 Если (CustomProperties)
600   Записывает в CustomAccessors значение CustomProperties->GetAccessors()
```

<a id="sym-1473293"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 616 · prototype

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity(UObject * InObject,FCustomPropertyIndex CustomPropertyIndex,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,typename TCallTraits<CompositeTypes>::ParamType...CompositeResults) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473308)

Комментарий исходника

```
Task callback that applies a value to an object property via a custom native setter function
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<FCustomPropertyIndex>(...) )
    .Read( TComponentTypeID<CompositeType[0  ]>(...) )
    .Read( TComponentTypeID<CompositeType[...]>(...) )
    .Read( TComponentTypeID<CompositeType[N-1]>(...) )
    .Dispatch_PerEntity<TSetCompositePropertyValues<PropertyType, CompositeTypes...>>(...);
```

<a id="sym-1473294"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 631 · prototype

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,typename TCallTraits<CompositeTypes>::ParamType...CompositeResults) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473309)

Комментарий исходника

```
Task callback that applies a value to an object property via a fast pointer offset
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<uint16>(...) )
    .Read( TComponentTypeID<CompositeType[0  ]>(...) )
    .Read( TComponentTypeID<CompositeType[...]>(...) )
    .Read( TComponentTypeID<CompositeType[N-1]>(...) )
    .Dispatch_PerEntity<TSetCompositePropertyValues<PropertyType, CompositeTypes...>>(...);
```

<a id="sym-1473295"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 646 · prototype

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,typename TCallTraits<CompositeTypes>::ParamType...CompositeResults) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473310)

Комментарий исходника

```
Task callback that applies a value to an object property via a slow (legacy) track instance binding
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read( TComponentTypeID<UObject*>(...) )
    .Read( TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .Read( TComponentTypeID<CompositeType[0  ]>(...) )
    .Read( TComponentTypeID<CompositeType[...]>(...) )
    .Read( TComponentTypeID<CompositeType[N-1]>(...) )
    .Dispatch_PerEntity<TSetCompositePropertyValues<PropertyType, CompositeTypes...>>(...);
```

<a id="sym-1473296"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 666 · prototype

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...InMetaData,TRead<CompositeTypes>...VariadicComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473311)

Комментарий исходника

```
Task callback that applies properties for a whole allocation of entities with either an FCustomPropertyIndex, uint16 or TSharedPtr<FTrackInstancePropertyBindings> property component
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read(      TComponentTypeID<UObject*>(...) )
    .ReadOneOf( TComponentTypeID<FCustomPropertyIndex>(...), TComponentTypeID<uint16>(...), TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .Read( TComponentTypeID<CompositeType[0  ]>(...) )
    .Read( TComponentTypeID<CompositeType[...]>(...) )
    .Read( TComponentTypeID<CompositeType[N-1]>(...) )
    .Dispatch_PerAllocation<TSetCompositePropertyValues<PropertyType, CompositeTypes...>>(...);
```

<a id="sym-1473297"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.h, строка 681 · prototype

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...InMetaData,TRead<CompositeTypes>...VariadicComponents) const
```

[Разбор связанной реализации](symbols-1474.md#sym-1473312)

Комментарий исходника

```
Task callback that applies properties for a whole allocation of entities with either a uint16 or TSharedPtr<FTrackInstancePropertyBindings> property component
Must be invoked with a task builder with the specified parameters:

    FEntityTaskBuilder()
    .Read(      TComponentTypeID<UObject*>(...) )
    .ReadOneOf( TComponentTypeID<uint16>(...), TComponentTypeID<TSharedPtr<FTrackInstancePropertyBindings>>(...) )
    .Read( TComponentTypeID<CompositeType[0  ]>(...) )
    .Read( TComponentTypeID<CompositeType[...]>(...) )
    .Read( TComponentTypeID<CompositeType[N-1]>(...) )
    .Dispatch_PerAllocation<TSetCompositePropertyValues<PropertyType, CompositeTypes...>>(...);
```

<a id="sym-1473298"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 24 · function

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity(UObject * InObject,FCustomPropertyIndex CustomIndex,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,InParamType ValueToSet) const
```

Передаёт управление Traits->SetObjectPropertyValue с аргументами InObject, MetaData..., CustomAccessors[CustomIndex.Value], ValueToSet. Сам вызов записан как отдельная инструкция.

AST · строки 24–31

```
30 Вызывает Traits->SetObjectPropertyValue(InObject, MetaData..., CustomAccessors[CustomIndex.Value], ValueToSet)
```

<a id="sym-1473299"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 34 · function

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,InParamType ValueToSet) const
```

AST · строки 34–45

```
41 Если (ensureAlwaysMsgf(PropertyOffset != 0, TEXT("Invalid property offset specified (ptr+%d bytes) for property on object %s. This would otherwise overwrite the object's vfptr."), PropertyOffset, *InObject->GetName()))
43   Вызывает Traits->SetObjectPropertyValue(InObject, MetaData..., PropertyOffset, ValueToSet)
```

<a id="sym-1473300"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 48 · function

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachEntity(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,InParamType ValueToSet) const
```

AST · строки 48–55

```
54 Вызывает Traits->SetObjectPropertyValue(InObject, MetaData..., PropertyBindings.Get(), ValueToSet)
```

<a id="sym-1473301"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 58 · function

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaDataComponents,TRead<StorageType> PropertyValueComponents) const
```

AST · строки 58–87

```
65 Объявляет — const int32 Num = Allocation->Num();
66 Если (const FCustomPropertyIndex* Custom = ResolvedPropertyComponents.template Get<0>())
68   Цикл — for (int32 Index = 0; Index < Num; ++Index)
70     Вызывает ForEachEntity(BoundObjectComponents[Index], Custom[Index], MetaDataComponents[Index]..., PropertyValueComponents[Index])
73 Иначе
73   Если (const uint16* Fast = ResolvedPropertyComponents.template Get<1>())
75     Цикл — for (int32 Index = 0; Index < Num; ++Index)
77       Вызывает ForEachEntity(BoundObjectComponents[Index], Fast[Index], MetaDataComponents[Index]..., PropertyValueComponents[Index])
80   Иначе
80     Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = ResolvedPropertyComponents.template Get<2>())
82       Цикл — for (int32 Index = 0; Index < Num; ++Index)
84         Вызывает ForEachEntity(BoundObjectComponents[Index], Slow[Index], MetaDataComponents[Index]..., PropertyValueComponents[Index])
```

<a id="sym-1473302"></a>

## UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 90 · function

```
void UE::MovieScene::TSetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaDataComponents,TRead<StorageType> PropertyValueComponents) const
```

AST · строки 90–112

```
97 Объявляет — const int32 Num = Allocation->Num();
98 Если (const uint16* Fast = ResolvedPropertyComponents.template Get<0>())
100   Цикл — for (int32 Index = 0; Index < Num; ++Index)
102     Вызывает ForEachEntity(BoundObjectComponents[Index], *Fast++, MetaDataComponents[Index]..., PropertyValueComponents[Index])
105 Иначе
105   Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = ResolvedPropertyComponents.template Get<1>())
107     Цикл — for (int32 Index = 0; Index < Num; ++Index)
109       Вызывает ForEachEntity(BoundObjectComponents[Index], *Slow++, MetaDataComponents[Index]..., PropertyValueComponents[Index])
```

<a id="sym-1473303"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 115 · function

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity(UObject * InObject,FCustomPropertyIndex CustomPropertyIndex,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue) const
```

Передаёт управление Traits->GetObjectPropertyValue с аргументами InObject, MetaData..., CustomAccessors[CustomPropertyIndex.Value], OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 115–122

```
121 Вызывает Traits->GetObjectPropertyValue(InObject, MetaData..., CustomAccessors[CustomPropertyIndex.Value], OutValue)
```

<a id="sym-1473304"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 125 · function

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue) const
```

AST · строки 125–136

```
132 Если (ensureAlwaysMsgf(PropertyOffset != 0, TEXT("Invalid property offset specified (ptr+%d bytes) for property on object %s. This would otherwise overwrite the object's vfptr."), PropertyOffset, *InObject->GetName()))
134   Вызывает Traits->GetObjectPropertyValue(InObject, MetaData..., PropertyOffset, OutValue)
```

<a id="sym-1473305"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 139 · function

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachEntity(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue) const
```

AST · строки 139–146

```
145 Вызывает Traits->GetObjectPropertyValue(InObject, MetaData..., PropertyBindings.Get(), OutValue)
```

<a id="sym-1473306"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 149 · function

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaData,TWrite<StorageType> OutValueComponents) const
```

AST · строки 149–178

```
156 Объявляет — const int32 Num = Allocation->Num();
157 Если (const FCustomPropertyIndex* Custom = ResolvedPropertyComponents.template Get<0>())
159   Цикл — for (int32 Index = 0; Index < Num; ++Index)
161     Вызывает ForEachEntity(BoundObjectComponents[Index], Custom[Index], MetaData[Index]..., OutValueComponents[Index])
164 Иначе
164   Если (const uint16* Fast = ResolvedPropertyComponents.template Get<1>())
166     Цикл — for (int32 Index = 0; Index < Num; ++Index)
168       Вызывает ForEachEntity(BoundObjectComponents[Index], Fast[Index], MetaData[Index]..., OutValueComponents[Index])
171   Иначе
171     Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = ResolvedPropertyComponents.template Get<2>())
173       Цикл — for (int32 Index = 0; Index < Num; ++Index)
175         Вызывает ForEachEntity(BoundObjectComponents[Index], Slow[Index], MetaData[Index]..., OutValueComponents[Index])
```

<a id="sym-1473307"></a>

## UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 181 · function

```
void UE::MovieScene::TGetPropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...MetaData,TWrite<StorageType> OutValueComponents) const
```

AST · строки 181–203

```
188 Объявляет — const int32 Num = Allocation->Num();
189 Если (const uint16* Fast = ResolvedPropertyComponents.template Get<0>())
191   Цикл — for (int32 Index = 0; Index < Num; ++Index)
193     Вызывает ForEachEntity(BoundObjectComponents[Index], Fast[Index], MetaData[Index]..., OutValueComponents[Index])
196 Иначе
196   Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = ResolvedPropertyComponents.template Get<1>())
198     Цикл — for (int32 Index = 0; Index < Num; ++Index)
200       Вызывает ForEachEntity(BoundObjectComponents[Index], Slow[Index], MetaData[Index]..., OutValueComponents[Index])
```

<a id="sym-1473308"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 207 · function

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity(UObject * InObject,FCustomPropertyIndex CustomPropertyIndex,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,typename TCallTraits<CompositeTypes>::ParamType...CompositeResults) const
```

AST · строки 207–215

```
213 Объявляет — StorageType Result = Traits->CombineComposites(MetaData..., CompositeResults...);
214 Вызывает Traits->SetObjectPropertyValue(InObject, MetaData..., CustomAccessors[CustomPropertyIndex.Value], Result)
```

<a id="sym-1473309"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 218 · function

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,typename TCallTraits<CompositeTypes>::ParamType...CompositeResults) const
```

AST · строки 218–230

```
225 Если (ensureAlwaysMsgf(PropertyOffset != 0, TEXT("Invalid property offset specified (ptr+%d bytes) for property on object %s. This would otherwise overwrite the object's vfptr."), PropertyOffset, *InObject->GetName()))
227   Объявляет — StorageType Result = Traits->CombineComposites(MetaData..., CompositeResults...);
228   Вызывает Traits->SetObjectPropertyValue(InObject, MetaData..., PropertyOffset, Result)
```

<a id="sym-1473310"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 233 · function

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachEntity(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,typename TCallTraits<CompositeTypes>::ParamType...CompositeResults) const
```

AST · строки 233–241

```
239 Объявляет — StorageType Result = Traits->CombineComposites(MetaData..., CompositeResults...);
240 Вызывает Traits->SetObjectPropertyValue(InObject, MetaData..., PropertyBindings.Get(), Result)
```

<a id="sym-1473311"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 244 · function

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FThreeWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...InMetaData,TRead<CompositeTypes>...VariadicComponents) const
```

AST · строки 244–273

```
251 Объявляет — const int32 Num = Allocation->Num();
252 Если (const FCustomPropertyIndex* Custom = ResolvedPropertyComponents.template Get<0>())
254   Цикл — for (int32 Index = 0; Index < Num; ++Index )
256     Вызывает ForEachEntity( BoundObjectComponents[Index], Custom[Index], InMetaData[Index]..., VariadicComponents[Index]... )
259 Иначе
259   Если (const uint16* Fast = ResolvedPropertyComponents.template Get<1>())
261     Цикл — for (int32 Index = 0; Index < Num; ++Index )
263       Вызывает ForEachEntity( BoundObjectComponents[Index], Fast[Index], InMetaData[Index]..., VariadicComponents[Index]... )
266   Иначе
266     Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = ResolvedPropertyComponents.template Get<2>())
268       Цикл — for (int32 Index = 0; Index < Num; ++Index )
270         Вызывает ForEachEntity( BoundObjectComponents[Index], Slow[Index], InMetaData[Index]..., VariadicComponents[Index]... )
```

<a id="sym-1473312"></a>

## UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertySystemTypes.inl, строка 276 · function

```
void UE::MovieScene::TSetCompositePropertyValuesImpl::ForEachAllocation(const FEntityAllocation * Allocation,TRead<UObject * > BoundObjectComponents,FTwoWayAccessor ResolvedPropertyComponents,TRead<MetaDataTypes>...InMetaData,TRead<CompositeTypes>...VariadicComponents) const
```

AST · строки 276–298

```
283 Объявляет — const int32 Num = Allocation->Num();
284 Если (const uint16* Fast = ResolvedPropertyComponents.template Get<0>())
286   Цикл — for (int32 Index = 0; Index < Num; ++Index )
288     Вызывает ForEachEntity( BoundObjectComponents[Index], Fast[Index], InMetaData[Index]..., VariadicComponents[Index]... )
291 Иначе
291   Если (const TSharedPtr<FTrackInstancePropertyBindings>* Slow = ResolvedPropertyComponents.template Get<1>())
293     Цикл — for (int32 Index = 0; Index < Num; ++Index )
295       Вызывает ForEachEntity( BoundObjectComponents[Index], Slow[Index], InMetaData[Index]..., VariadicComponents[Index]... )
```

<a id="sym-1473313"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 34 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(T &&,const FProperty & Property,FUnpackedChannelValues &)
```

AST · строки 34–37

```
36 Операция — static_assert(!std::is_same_v<T, T>, "Please implement this function for the necessary types to support unpacking the property type into its constituent channels");
```

<a id="sym-1473314"></a>

## UE::MovieScene::IPropertyTraits::~IPropertyTraits

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 43 · prototype

```
UE::MovieScene::IPropertyTraits::~IPropertyTraits()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473315"></a>

## UE::MovieScene::IPropertyTraits::GetTrackClass

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 45 · function

```
TSubclassOf<UMovieSceneTrack> UE::MovieScene::IPropertyTraits::GetTrackClass(const FProperty * InProperty) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–48

```
47 Возвращает nullptr
```

<a id="sym-1473316"></a>

## UE::MovieScene::IPropertyTraits::InitializeTrackFromProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 49 · function

```
bool UE::MovieScene::IPropertyTraits::InitializeTrackFromProperty(UMovieSceneTrack * InTrack,const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-1473317"></a>

## UE::MovieScene::TPropertyTraits::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 82 · function

```
bool UE::MovieScene::TPropertyTraits::SupportsProperty(const FProperty & InProperty)
```

AST · строки 82–85

```
84 Возвращает TPropertyMatch<UObjectPropertyType>::SupportsProperty(InProperty)
```

<a id="sym-1473318"></a>

## UE::MovieScene::TPropertyTraits::CoercePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 86 · function

```
FIntermediatePropertyValue UE::MovieScene::TPropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 86–91

```
88 Объявляет — StorageType Value;
89 Вызывает ConvertOperationalProperty(*InPropertyValue.Cast<UObjectPropertyType>(), Value)
90 Возвращает FIntermediatePropertyValue::FromValue(Value)
```

<a id="sym-1473319"></a>

## UE::MovieScene::TPropertyTraits::UnpackChannels

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 92 · function

```
void UE::MovieScene::TPropertyTraits::UnpackChannels(const InMemoryType & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

Передаёт управление UnpackChannelsFromOperational с аргументами Value, Property, OutUnpackedValues. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает UnpackChannelsFromOperational(Value, Property, OutUnpackedValues)
```

<a id="sym-1473320"></a>

## UE::MovieScene::TPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 98 · function

```
void UE::MovieScene::TPropertyTraits::GetObjectPropertyValue(const UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,StorageType & OutValue)
```

AST · строки 98–103

```
100 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
102 Записывает в OutValue значение (*CustomAccessor.Functions.Getter)(InObject)
```

<a id="sym-1473321"></a>

## UE::MovieScene::TPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 104 · function

```
void UE::MovieScene::TPropertyTraits::GetObjectPropertyValue(const UObject * InObject,uint16 PropertyOffset,StorageType & OutValue)
```

AST · строки 104–116

```
106 Объявляет — const UObjectPropertyType* PropertyAddress = reinterpret_cast<const UObjectPropertyType*>( reinterpret_cast<const uint8*>(InObject) + PropertyOffset );
108 Если (bNeedsConversion)
110   Вызывает ConvertOperationalProperty(*PropertyAddress, OutValue)
112 Иначе
114   Записывает в OutValue значение *PropertyAddress
```

<a id="sym-1473322"></a>

## UE::MovieScene::TPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 117 · function

```
void UE::MovieScene::TPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,StorageType & OutValue)
```

AST · строки 117–128

```
119 Если (bNeedsConversion)
121   Объявляет — UObjectPropertyType Value = PropertyBindings->GetCurrentValue<UObjectPropertyType>(*InObject);
122   Вызывает ConvertOperationalProperty(Value, OutValue)
124 Иначе
126   Записывает в OutValue значение PropertyBindings->GetCurrentValue<UObjectPropertyType>(*InObject)
```

<a id="sym-1473323"></a>

## UE::MovieScene::TPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 130 · function

```
void UE::MovieScene::TPropertyTraits::GetObjectPropertyValue(const UObject * InObject,const FName & PropertyPath,StorageType & OutValue)
```

AST · строки 130–144

```
132 Объявляет — TOptional<UObjectPropertyType> Property = FTrackInstancePropertyBindings::StaticValue<UObjectPropertyType>(InObject, *PropertyPath.ToString());
133 Если (Property)
135   Если (bNeedsConversion)
137     Вызывает ConvertOperationalProperty(Property.GetValue(), OutValue)
139   Иначе
141     Записывает в OutValue значение Property.GetValue()
```

<a id="sym-1473324"></a>

## UE::MovieScene::TPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 147 · function

```
void UE::MovieScene::TPropertyTraits::SetObjectPropertyValue(UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,StorageTypeParam InValue)
```

AST · строки 147–151

```
149 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
150 Вызывает (*CustomAccessor.Functions.Setter)(InObject, InValue)
```

<a id="sym-1473325"></a>

## UE::MovieScene::TPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 152 · function

```
void UE::MovieScene::TPropertyTraits::SetObjectPropertyValue(UObject * InObject,uint16 PropertyOffset,StorageTypeParam InValue)
```

AST · строки 152–163

```
154 Объявляет — UObjectPropertyType* PropertyAddress = reinterpret_cast<UObjectPropertyType*>( reinterpret_cast<uint8*>(InObject) + PropertyOffset );
155 Если (bNeedsConversion)
157   Вызывает ConvertOperationalProperty(InValue, *PropertyAddress)
159 Иначе
161   Записывает в *PropertyAddress значение InValue
```

<a id="sym-1473326"></a>

## UE::MovieScene::TPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 164 · function

```
void UE::MovieScene::TPropertyTraits::SetObjectPropertyValue(UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,StorageTypeParam InValue)
```

AST · строки 164–177

```
166 Если (bNeedsConversion)
168   Объявляет — UObjectPropertyType NewValue{};
169   Вызывает ConvertOperationalProperty(InValue, NewValue)
171   Вызывает PropertyBindings->CallFunction<UObjectPropertyType>(*InObject, NewValue)
173 Иначе
175   Вызывает PropertyBindings->CallFunction<UObjectPropertyType>(*InObject, InValue)
```

<a id="sym-1473327"></a>

## UE::MovieScene::TPropertyTraits::CombineComposites

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 180 · function

```
StorageType UE::MovieScene::TPropertyTraits::CombineComposites(T &&...InComposites)
```

AST · строки 180–183

```
182 Возвращает StorageType{ Forward<T>(InComposites)... }
```

<a id="sym-1473328"></a>

## UE::MovieScene::TDynamicVariantTraits::TDynamicVariantTraits

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 213 · function

```
UE::MovieScene::TDynamicVariantTraits::TDynamicVariantTraits()
```

AST · строки 213–220

```
215 Записывает в this->Struct значение TBaseStructure<UObjectPropertyType>::Get()
216 Записывает в this->CastToOperational значение CastToOperationalImpl
217 Записывает в this->CastToFinal значение CastToFinalImpl
218 Записывает в this->RetrieveSlowProperty значение RetrieveSlowPropertyImpl
219 Записывает в this->ApplySlowProperty значение ApplySlowPropertyImpl
```

<a id="sym-1473329"></a>

## UE::MovieScene::TDynamicVariantTraits::TDynamicVariantTraits

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 221 · function

```
UE::MovieScene::TDynamicVariantTraits::TDynamicVariantTraits(UScriptStruct * InStruct)
```

AST · строки 221–228

```
223 Записывает в this->Struct значение InStruct
224 Записывает в this->CastToOperational значение CastToOperationalImpl
225 Записывает в this->CastToFinal значение CastToFinalImpl
226 Записывает в this->RetrieveSlowProperty значение RetrieveSlowPropertyImpl
227 Записывает в this->ApplySlowProperty значение ApplySlowPropertyImpl
```

<a id="sym-1473330"></a>

## UE::MovieScene::TDynamicVariantTraits::SetTrackClass

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 230 · function

```
TDynamicVariantTraits<UObjectPropertyType,StorageType> & UE::MovieScene::TDynamicVariantTraits::SetTrackClass(TSubclassOf<UMovieSceneTrack> InTrackClass)
```

Границы Ctags · строки 230–234

```
232 Записывает в this->TrackClass значение InTrackClass
233 Возвращает *this
```

<a id="sym-1473331"></a>

## UE::MovieScene::TDynamicVariantTraits::SetTrackInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 236 · function

```
TDynamicVariantTraits<UObjectPropertyType,StorageType> & UE::MovieScene::TDynamicVariantTraits::SetTrackInitializer(InitializeNewTrackPtr InFunc)
```

Границы Ctags · строки 236–240

```
238 Записывает в this->InitializeNewTrack значение InFunc
239 Возвращает *this
```

<a id="sym-1473332"></a>

## UE::MovieScene::TDynamicVariantTraits::CastToOperationalImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 242 · function

```
void UE::MovieScene::TDynamicVariantTraits::CastToOperationalImpl(const void * In,StorageType & OutValue)
```

AST · строки 242–246

```
244 Объявляет — const UObjectPropertyType* PropertyAddress = static_cast<const UObjectPropertyType*>(In);
245 Вызывает ConvertOperationalProperty(*PropertyAddress, OutValue)
```

<a id="sym-1473333"></a>

## UE::MovieScene::TDynamicVariantTraits::CastToFinalImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 247 · function

```
void UE::MovieScene::TDynamicVariantTraits::CastToFinalImpl(StorageTypeParam InValue,void * Out)
```

AST · строки 247–251

```
249 Объявляет — UObjectPropertyType* PropertyAddress = static_cast<UObjectPropertyType*>(Out);
250 Вызывает ConvertOperationalProperty(InValue, *PropertyAddress)
```

<a id="sym-1473334"></a>

## UE::MovieScene::TDynamicVariantTraits::RetrieveSlowPropertyImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 253 · function

```
void UE::MovieScene::TDynamicVariantTraits::RetrieveSlowPropertyImpl(const UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,StorageType & OutValue)
```

AST · строки 253–257

```
255 Объявляет — UObjectPropertyType Value = PropertyBindings->GetCurrentValue<UObjectPropertyType>(*InObject);
256 Вызывает ConvertOperationalProperty(Value, OutValue)
```

<a id="sym-1473335"></a>

## UE::MovieScene::TDynamicVariantTraits::ApplySlowPropertyImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 258 · function

```
void UE::MovieScene::TDynamicVariantTraits::ApplySlowPropertyImpl(UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,StorageTypeParam InValue)
```

AST · строки 258–264

```
260 Объявляет — UObjectPropertyType NewValue{};
261 Вызывает ConvertOperationalProperty(InValue, NewValue)
263 Вызывает PropertyBindings->CallFunction<UObjectPropertyType>(*InObject, NewValue)
```

<a id="sym-1473336"></a>

## UE::MovieScene::TVariantPropertyTraits::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 282 · function

```
bool UE::MovieScene::TVariantPropertyTraits::SupportsProperty(const FProperty & InProperty)
```

AST · строки 282–286

```
284 Объявляет — FVariantPropertyTypeIndex Unused;
285 Возвращает ComputeVariantIndex(InProperty, Unused)
```

<a id="sym-1473337"></a>

## UE::MovieScene::TVariantPropertyTraits::ComputeVariantIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 288 · function

```
bool UE::MovieScene::TVariantPropertyTraits::ComputeVariantIndex(const FProperty & Property,FVariantPropertyTypeIndex & OutTypeIndex)
```

AST · строки 288–302

```
290 Операция — using FuncDef = bool (*)(const FProperty& InProperty);
291 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyMatch<UObjectPropertyTypes>::SupportsProperty... };
293 Цикл — for (int32 Index = 0; Index < CompileTimeNum; ++Index)
295   Если (Funcs[Index](Property))
297     Записывает в OutTypeIndex.Index значение Index
298     Возвращает true
301 Возвращает false
```

<a id="sym-1473338"></a>

## UE::MovieScene::TVariantPropertyTraits::CoercePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 304 · function

```
FIntermediatePropertyValue UE::MovieScene::TVariantPropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 304–315

```
306 Объявляет — FVariantPropertyTypeIndex VariantIndex;
308 Объявляет — const bool bIsSupported = ComputeVariantIndex(InProperty, VariantIndex);
309 Вызывает check(bIsSupported)
311 Операция — using FuncDef = FIntermediatePropertyValue (*)(const FProperty& InProperty, const FSourcePropertyValue& InPropertyValue);
312 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyTraits<UObjectPropertyTypes, StorageType>::CoercePropertyValue... };
314 Возвращает CoercePropertyValueChecked(InProperty, VariantIndex, InPropertyValue)
```

<a id="sym-1473339"></a>

## UE::MovieScene::TVariantPropertyTraits::CoercePropertyValueChecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 317 · function

```
FIntermediatePropertyValue UE::MovieScene::TVariantPropertyTraits::CoercePropertyValueChecked(const FProperty & InProperty,FVariantPropertyTypeIndex VariantIndex,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 317–323

```
319 Операция — using FuncDef = FIntermediatePropertyValue (*)(const FProperty& InProperty, const FSourcePropertyValue& InPropertyValue);
320 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyTraits<UObjectPropertyTypes, StorageType>::CoercePropertyValue... };
322 Возвращает Funcs[VariantIndex.Index](InProperty, InPropertyValue)
```

<a id="sym-1473340"></a>

## UE::MovieScene::TVariantPropertyTraits::UnpackChannels

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 325 · function

```
void UE::MovieScene::TVariantPropertyTraits::UnpackChannels(const InMemoryType & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

Передаёт управление UnpackChannelsFromOperational с аргументами Value, Property, OutUnpackedValues. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает UnpackChannelsFromOperational(Value, Property, OutUnpackedValues)
```

<a id="sym-1473341"></a>

## UE::MovieScene::TVariantPropertyTraits::MakeHandler

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 331 · function

```
TVariantPropertyComponentHandler<TraitsType,Composites...> UE::MovieScene::TVariantPropertyTraits::MakeHandler()
```

AST · строки 331–334

```
333 Возвращает TVariantPropertyComponentHandler<TraitsType, Composites...>()
```

<a id="sym-1473342"></a>

## UE::MovieScene::TVariantPropertyTraits::NeedsMetaData

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 336 · function

```
bool UE::MovieScene::TVariantPropertyTraits::NeedsMetaData()
```

AST · строки 336–339

```
338 Возвращает sizeof...(UObjectPropertyTypes) > 1
```

<a id="sym-1473343"></a>

## UE::MovieScene::TVariantPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 341 · function

```
void UE::MovieScene::TVariantPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,const FCustomPropertyAccessor & BaseCustomAccessor,StorageType & OutValue)
```

AST · строки 341–346

```
343 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
345 Записывает в OutValue значение (*CustomAccessor.Functions.Getter)(InObject)
```

<a id="sym-1473344"></a>

## UE::MovieScene::TVariantPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 348 · function

```
void UE::MovieScene::TVariantPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,uint16 PropertyOffset,StorageType & OutValue)
```

AST · строки 348–357

```
350 Операция — using FuncDef = void (*)(const UObject*, uint16, StorageType&);
351 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyTraits<UObjectPropertyTypes, StorageType>::GetObjectPropertyValue... };
353 Если (VariantTypeIndex.Index >= 0 && VariantTypeIndex.Index < CompileTimeNum)
355   Вызывает Funcs[VariantTypeIndex.Index](InObject, PropertyOffset, OutValue)
```

<a id="sym-1473345"></a>

## UE::MovieScene::TVariantPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 358 · function

```
void UE::MovieScene::TVariantPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,FTrackInstancePropertyBindings * PropertyBindings,StorageType & OutValue)
```

AST · строки 358–367

```
360 Операция — using FuncDef = void (*)(const UObject*, FTrackInstancePropertyBindings*, StorageType&);
361 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyTraits<UObjectPropertyTypes, StorageType>::GetObjectPropertyValue... };
363 Если (VariantTypeIndex.Index >= 0 && VariantTypeIndex.Index < CompileTimeNum)
365   Вызывает Funcs[VariantTypeIndex.Index](InObject, PropertyBindings, OutValue)
```

<a id="sym-1473346"></a>

## UE::MovieScene::TVariantPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 369 · function

```
void UE::MovieScene::TVariantPropertyTraits::SetObjectPropertyValue(UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,const FCustomPropertyAccessor & BaseCustomAccessor,StorageTypeParam InValue)
```

AST · строки 369–373

```
371 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
372 Вызывает (*CustomAccessor.Functions.Setter)(InObject, InValue)
```

<a id="sym-1473347"></a>

## UE::MovieScene::TVariantPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 374 · function

```
void UE::MovieScene::TVariantPropertyTraits::SetObjectPropertyValue(UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,uint16 PropertyOffset,StorageTypeParam InValue)
```

AST · строки 374–383

```
376 Операция — using FuncDef = void (*)(UObject*, uint16, StorageTypeParam);
377 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyTraits<UObjectPropertyTypes, StorageType>::SetObjectPropertyValue... };
379 Если (VariantTypeIndex.Index >= 0 && VariantTypeIndex.Index < CompileTimeNum)
381   Вызывает Funcs[VariantTypeIndex.Index](InObject, PropertyOffset, InValue)
```

<a id="sym-1473348"></a>

## UE::MovieScene::TVariantPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 384 · function

```
void UE::MovieScene::TVariantPropertyTraits::SetObjectPropertyValue(UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,FTrackInstancePropertyBindings * PropertyBindings,StorageTypeParam InValue)
```

AST · строки 384–393

```
386 Операция — using FuncDef = void (*)(UObject*, FTrackInstancePropertyBindings*, StorageTypeParam);
387 Объявляет — static constexpr FuncDef Funcs[] = { &TPropertyTraits<UObjectPropertyTypes, StorageType>::SetObjectPropertyValue... };
389 Если (VariantTypeIndex.Index >= 0 && VariantTypeIndex.Index < CompileTimeNum)
391   Вызывает Funcs[VariantTypeIndex.Index](InObject, PropertyBindings, InValue)
```

<a id="sym-1473349"></a>

## UE::MovieScene::TVariantPropertyTraits::CombineComposites

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 396 · function

```
StorageType UE::MovieScene::TVariantPropertyTraits::CombineComposites(FVariantPropertyTypeIndex VariantTypeIndex,T &&...InComposites)
```

AST · строки 396–399

```
398 Возвращает StorageType{ Forward<T>(InComposites)... }
```

<a id="sym-1473350"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::NeedsMetaData

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 418 · function

```
bool UE::MovieScene::TDynamicVariantPropertyTraits::NeedsMetaData() const
```

AST · строки 418–421

```
420 Возвращает sizeof...(UObjectPropertyTypes) + DynamicTraits.Num() > 1
```

<a id="sym-1473351"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::UnpackChannels

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 423 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::UnpackChannels(const InMemoryType & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

Передаёт управление StaticTraits::UnpackChannels с аргументами Value, Property, OutUnpackedValues. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает StaticTraits::UnpackChannels(Value, Property, OutUnpackedValues)
```

<a id="sym-1473352"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::MakeHandler

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 429 · function

```
TVariantPropertyComponentHandler<TraitsType,Composites...> UE::MovieScene::TDynamicVariantPropertyTraits::MakeHandler()
```

AST · строки 429–432

```
431 Возвращает TVariantPropertyComponentHandler<TraitsType, Composites...>()
```

<a id="sym-1473353"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::GetTrackClass

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 434 · function

```
TSubclassOf<UMovieSceneTrack> UE::MovieScene::TDynamicVariantPropertyTraits::GetTrackClass(const FProperty * InProperty) const
```

AST · строки 434–445

```
436 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(InProperty))
438   Объявляет — const TDynamicVariantTraitsBase<StorageType>* Variant = Algo::FindBy(DynamicTraits, StructProperty->Struct, &TDynamicVariantTraitsBase<StorageType>::Struct);
439   Если (Variant)
441     Возвращает Variant->TrackClass
444 Возвращает nullptr
```

<a id="sym-1473354"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::InitializeTrackFromProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 446 · function

```
bool UE::MovieScene::TDynamicVariantPropertyTraits::InitializeTrackFromProperty(UMovieSceneTrack * InTrack,const FProperty * InProperty) const
```

AST · строки 446–458

```
448 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(InProperty))
450   Объявляет — const TDynamicVariantTraitsBase<StorageType>* Variant = Algo::FindBy(DynamicTraits, StructProperty->Struct, &TDynamicVariantTraitsBase<StorageType>::Struct);
451   Если (Variant && Variant->InitializeNewTrack)
453     Вызывает (*Variant->InitializeNewTrack)(InTrack, InProperty)
454     Возвращает true
457 Возвращает false
```

<a id="sym-1473355"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::ComputeVariantIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 460 · function

```
bool UE::MovieScene::TDynamicVariantPropertyTraits::ComputeVariantIndex(const FProperty & InProperty,FVariantPropertyTypeIndex & OutTypeIndex) const
```

AST · строки 460–479

```
462 Если (StaticTraits::ComputeVariantIndex(InProperty, OutTypeIndex))
464   Возвращает true
467 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(&InProperty))
469   Цикл — for (int32 DynamicIndex = 0; DynamicIndex < DynamicTraits.Num(); ++DynamicIndex)
471     Если (StructProperty->Struct == DynamicTraits[DynamicIndex].Struct)
473       Записывает в OutTypeIndex.Index значение StaticTraits::CompileTimeNum + DynamicIndex
474       Возвращает true
478 Возвращает false
```

<a id="sym-1473356"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 480 · function

```
bool UE::MovieScene::TDynamicVariantPropertyTraits::SupportsProperty(const FProperty & InProperty) const
```

AST · строки 480–484

```
482 Объявляет — FVariantPropertyTypeIndex Unused;
483 Возвращает ComputeVariantIndex(InProperty, Unused)
```

<a id="sym-1473357"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::CoercePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 485 · function

```
FIntermediatePropertyValue UE::MovieScene::TDynamicVariantPropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue) const
```

AST · строки 485–512

```
487 Объявляет — FVariantPropertyTypeIndex StaticVariantIndex;
488 Если (StaticTraits::ComputeVariantIndex(InProperty, StaticVariantIndex))
490   Возвращает StaticTraits::CoercePropertyValueChecked(InProperty, StaticVariantIndex, InPropertyValue)
493 Вызывает check(DynamicTraits.Num() > 0)
495 Объявляет — const FStructProperty* StructProperty = CastFieldChecked<const FStructProperty>(&InProperty);
497 Цикл — for (int32 DynamicIndex = 0; DynamicIndex < DynamicTraits.Num()-1; ++DynamicIndex)
499   Если (StructProperty->Struct == DynamicTraits[DynamicIndex].Struct)
501     Объявляет — StorageType NewValue;
502     Вызывает DynamicTraits[DynamicIndex].CastToOperational(InPropertyValue.Get(), NewValue)
503     Возвращает FIntermediatePropertyValue::FromValue(NewValue)
507 Вызывает check(StructProperty->Struct == DynamicTraits.Last().Struct)
509 Объявляет — StorageType NewValue;
510 Вызывает DynamicTraits.Last().CastToOperational(InPropertyValue.Get(), NewValue)
511 Возвращает FIntermediatePropertyValue::FromValue(NewValue)
```

<a id="sym-1473358"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::AddDynamicType

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 514 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::AddDynamicType(const TDynamicVariantTraitsBase<StorageType> & Variant)
```

Передаёт управление DynamicTraits.Emplace с аргументами Variant. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает DynamicTraits.Emplace(Variant)
```

<a id="sym-1473359"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 519 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,uint16 PropertyOffset,StorageType & OutValue) const
```

AST · строки 519–534

```
521 Если (VariantTypeIndex.Index >= StaticTraits::CompileTimeNum)
523   Объявляет — const int32 DynamicIndex = int32(VariantTypeIndex.Index) - StaticTraits::CompileTimeNum;
524   Если (DynamicTraits.IsValidIndex(DynamicIndex))
526     Объявляет — const void* PropertyAddress = reinterpret_cast<const uint8*>(InObject) + PropertyOffset;
527     Вызывает DynamicTraits[DynamicIndex].CastToOperational(PropertyAddress, OutValue)
530 Иначе
532   Вызывает StaticTraits::GetObjectPropertyValue(InObject, VariantTypeIndex, PropertyOffset, OutValue)
```

<a id="sym-1473360"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 535 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,FTrackInstancePropertyBindings * PropertyBindings,StorageType & OutValue) const
```

AST · строки 535–549

```
537 Если (VariantTypeIndex.Index >= StaticTraits::CompileTimeNum)
539   Объявляет — const int32 DynamicIndex = int32(VariantTypeIndex.Index) - StaticTraits::CompileTimeNum;
540   Если (DynamicTraits.IsValidIndex(DynamicIndex))
542     Вызывает DynamicTraits[DynamicIndex].RetrieveSlowProperty(InObject, PropertyBindings, OutValue)
545 Иначе
547   Вызывает StaticTraits::GetObjectPropertyValue(InObject, VariantTypeIndex, PropertyBindings, OutValue)
```

<a id="sym-1473361"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 551 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,const FCustomPropertyAccessor & BaseCustomAccessor,StorageType & OutValue)
```

AST · строки 551–556

```
553 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
555 Записывает в OutValue значение (*CustomAccessor.Functions.Getter)(InObject)
```

<a id="sym-1473362"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 558 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::SetObjectPropertyValue(UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,uint16 PropertyOffset,StorageTypeParam InValue) const
```

AST · строки 558–573

```
560 Если (VariantTypeIndex.Index >= StaticTraits::CompileTimeNum)
562   Объявляет — const int32 DynamicIndex = int32(VariantTypeIndex.Index) - StaticTraits::CompileTimeNum;
563   Если (DynamicTraits.IsValidIndex(DynamicIndex))
565     Объявляет — void* PropertyAddress = reinterpret_cast<uint8*>(InObject) + PropertyOffset;
566     Вызывает DynamicTraits[DynamicIndex].CastToFinal(InValue, PropertyAddress)
569 Иначе
571   Вызывает StaticTraits::SetObjectPropertyValue(InObject, VariantTypeIndex, PropertyOffset, InValue)
```

<a id="sym-1473363"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 574 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::SetObjectPropertyValue(UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,FTrackInstancePropertyBindings * PropertyBindings,StorageTypeParam InValue) const
```

AST · строки 574–588

```
576 Если (VariantTypeIndex.Index >= StaticTraits::CompileTimeNum)
578   Объявляет — const int32 DynamicIndex = int32(VariantTypeIndex.Index) - StaticTraits::CompileTimeNum;
579   Если (DynamicTraits.IsValidIndex(DynamicIndex))
581     Вызывает DynamicTraits[DynamicIndex].ApplySlowProperty(InObject, PropertyBindings, InValue)
584 Иначе
586   Вызывает StaticTraits::SetObjectPropertyValue(InObject, VariantTypeIndex, PropertyBindings, InValue)
```

<a id="sym-1473364"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 590 · function

```
void UE::MovieScene::TDynamicVariantPropertyTraits::SetObjectPropertyValue(UObject * InObject,FVariantPropertyTypeIndex VariantTypeIndex,const FCustomPropertyAccessor & BaseCustomAccessor,StorageTypeParam InValue)
```

AST · строки 590–594

```
592 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
593 Вызывает (*CustomAccessor.Functions.Setter)(InObject, InValue)
```

<a id="sym-1473365"></a>

## UE::MovieScene::TDynamicVariantPropertyTraits::CombineComposites

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 597 · function

```
StorageType UE::MovieScene::TDynamicVariantPropertyTraits::CombineComposites(FVariantPropertyTypeIndex VariantTypeIndex,T &&...InComposites)
```

AST · строки 597–600

```
599 Возвращает StorageType{ Forward<T>(InComposites)... }
```

<a id="sym-1473366"></a>

## UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 617 · function

```
void UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue(const UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue)
```

AST · строки 617–618

```
618 Пустое тело функции.
```

<a id="sym-1473367"></a>

## UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 620 · function

```
void UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue(const UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue)
```

AST · строки 620–621

```
621 Пустое тело функции.
```

<a id="sym-1473368"></a>

## UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 623 · function

```
void UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue(const UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageType & OutValue)
```

AST · строки 623–624

```
624 Пустое тело функции.
```

<a id="sym-1473369"></a>

## UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 626 · function

```
void UE::MovieScene::TRuntimePropertyTraits::GetObjectPropertyValue(const UObject * InObject,const FName & PropertyPath,StorageType & OutValue)
```

AST · строки 626–627

```
627 Пустое тело функции.
```

<a id="sym-1473370"></a>

## UE::MovieScene::TRuntimePropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 630 · function

```
void UE::MovieScene::TRuntimePropertyTraits::SetObjectPropertyValue(UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageTypeParam InValue)
```

AST · строки 630–631

```
631 Пустое тело функции.
```

<a id="sym-1473371"></a>

## UE::MovieScene::TRuntimePropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 633 · function

```
void UE::MovieScene::TRuntimePropertyTraits::SetObjectPropertyValue(UObject * InObject,uint16 PropertyOffset,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageTypeParam InValue)
```

AST · строки 633–634

```
634 Пустое тело функции.
```

<a id="sym-1473372"></a>

## UE::MovieScene::TRuntimePropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieScenePropertyTraits.h, строка 636 · function

```
void UE::MovieScene::TRuntimePropertyTraits::SetObjectPropertyValue(UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,typename TCallTraits<MetaDataTypes>::ParamType...MetaData,StorageTypeParam InValue)
```

AST · строки 636–637

```
637 Пустое тело функции.
```

<a id="sym-1473373"></a>

## UMovieSceneRootInstantiatorSystem::UMovieSceneRootInstantiatorSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneRootInstantiatorSystem.h, строка 25 · prototype

```
UMovieSceneRootInstantiatorSystem::UMovieSceneRootInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468379)

<a id="sym-1473374"></a>

## UMovieSceneRootInstantiatorSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneRootInstantiatorSystem.h, строка 29 · prototype

```
void UMovieSceneRootInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468380)

<a id="sym-1473375"></a>

## UMovieSceneRootInstantiatorSystem::InstantiateAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneRootInstantiatorSystem.h, строка 31 · prototype

```
void UMovieSceneRootInstantiatorSystem::InstantiateAllocation(const UE::MovieScene::FEntityAllocation * ParentAllocation)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468381)

<a id="sym-1473376"></a>

## UE::MovieScene::ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 47 · prototype

```
UE::MovieScene::ENUM_CLASS_FLAGS(ESequenceInstanceUpdateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1473377"></a>

## UE::MovieScene::FSequenceInstance::ConditionalRecompile

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 82 · prototype

```
bool UE::MovieScene::FSequenceInstance::ConditionalRecompile()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468395)

Комментарий исходника

```
Conditionally recompile this sequence if it needs to be

@param Linker     The linker that owns this sequence instance
@return true if a recompile has ocurred, false otherwise
```

<a id="sym-1473378"></a>

## UE::MovieScene::FSequenceInstance::DissectContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 92 · prototype

```
void UE::MovieScene::FSequenceInstance::DissectContext(const FMovieSceneContext & Context,TArray<TRange<FFrameTime>> & OutDissections)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468396)

Комментарий исходника

```
Called only for top-level sequence instances before any updates to it with the specified context.
This allows the sequence an opportunity to dissect the context into a series of distinct evaluations to force determinism.

@param Linker     The linker that owns this sequence instance
@param Context    The overall context that this sequence instance is being evaluated with
@param OutDissections   An array to populate with dissected time ranges that should be evaluated separately, in order.
```

<a id="sym-1473379"></a>

## UE::MovieScene::FSequenceInstance::Start

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 100 · prototype

```
void UE::MovieScene::FSequenceInstance::Start(const FMovieSceneContext & InContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468397)

Комментарий исходника

```
Called for root level instances that have either never evaluated, or have previously finished evaluating

@param Linker     The linker that owns this sequence instance
@param InContext  The context that this sequence instance is to be evaluated with
```

<a id="sym-1473380"></a>

## UE::MovieScene::FSequenceInstance::PreEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 107 · prototype

```
void UE::MovieScene::FSequenceInstance::PreEvaluation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468401)

Комментарий исходника

```
Called when this instance has been queued for evaluation in order for it to do any pre-work setup.

@param Linker     The linker that owns this sequence instance
```

<a id="sym-1473381"></a>

## UE::MovieScene::FSequenceInstance::Update

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 115 · prototype

```
void UE::MovieScene::FSequenceInstance::Update(const FMovieSceneContext & InContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468398)

Комментарий исходника

```
Called after dissection for root level instances in order for this sequence instacne to update any entities it needs for evaluation.

@param Linker     The linker that owns this sequence instance
@param InContext  The (potentially dissected) context that this sequence instance is to be evaluated with
```

<a id="sym-1473382"></a>

## UE::MovieScene::FSequenceInstance::CanFinishImmediately

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 123 · prototype

```
bool UE::MovieScene::FSequenceInstance::CanFinishImmediately() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468399)

Комментарий исходника

```
Returns whether this instance can be finished immediately without any last update.

@param Linker     The linker that owns this sequence instance
@return           Whether the instance can be finished immediately
```

<a id="sym-1473383"></a>

## UE::MovieScene::FSequenceInstance::Finish

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 130 · prototype

```
void UE::MovieScene::FSequenceInstance::Finish()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468400)

Комментарий исходника

```
Mark this instance as finished, causing all its entities to be unlinked and the instance to become inactive at the end of the next update.

@param Linker     The linker that owns this sequence instance
```

<a id="sym-1473384"></a>

## UE::MovieScene::FSequenceInstance::PostEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 137 · prototype

```
void UE::MovieScene::FSequenceInstance::PostEvaluation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468403)

Комментарий исходника

```
Called when this sequence instance has been evaluated in order for it to do any clean-up or other post-update work

@param Linker     The linker that owns this sequence instance
```

<a id="sym-1473385"></a>

## UE::MovieScene::FSequenceInstance::RunLegacyTrackTemplates

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 142 · prototype

```
void UE::MovieScene::FSequenceInstance::RunLegacyTrackTemplates()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468402)

Комментарий исходника

```
Called to run legacy track templates
```

<a id="sym-1473386"></a>

## UE::MovieScene::FSequenceInstance::GetSharedPlaybackState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 149 · function

```
TSharedRef<FSharedPlaybackState> UE::MovieScene::FSequenceInstance::GetSharedPlaybackState() const
```

AST · строки 149–152

```
151 Возвращает SharedPlaybackState
```

<a id="sym-1473387"></a>

## UE::MovieScene::FSequenceInstance::GetPlayer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 160 · prototype

```
IMovieScenePlayer * UE::MovieScene::FSequenceInstance::GetPlayer() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468390)

Комментарий исходника

```
Retrieve the IMovieScenePlayer that is playing back the top level sequence for this instance

@return A pointer to this instance's player
```

<a id="sym-1473388"></a>

## UE::MovieScene::FSequenceInstance::GetPlayerIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 166 · prototype

```
uint16 UE::MovieScene::FSequenceInstance::GetPlayerIndex() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468391)

Комментарий исходника

```
Retrieve the IMovieScenePlayer's unique index
```

<a id="sym-1473389"></a>

## UE::MovieScene::FSequenceInstance::GetSequenceID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 173 · function

```
FMovieSceneSequenceID UE::MovieScene::FSequenceInstance::GetSequenceID() const
```

AST · строки 173–176

```
175 Возвращает SequenceID
```

<a id="sym-1473390"></a>

## UE::MovieScene::FSequenceInstance::GetContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 183 · function

```
const FMovieSceneContext & UE::MovieScene::FSequenceInstance::GetContext() const
```

Границы Ctags · строки 183–186

```
185 Возвращает Context
```

<a id="sym-1473391"></a>

## UE::MovieScene::FSequenceInstance::GetInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 191 · function

```
FInstanceHandle UE::MovieScene::FSequenceInstance::GetInstanceHandle() const
```

AST · строки 191–194

```
193 Возвращает InstanceHandle
```

<a id="sym-1473392"></a>

## UE::MovieScene::FSequenceInstance::GetRootInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 201 · function

```
FRootInstanceHandle UE::MovieScene::FSequenceInstance::GetRootInstanceHandle() const
```

AST · строки 201–204

```
203 Возвращает RootInstanceHandle
```

<a id="sym-1473393"></a>

## UE::MovieScene::FSequenceInstance::GetParentInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 211 · function

```
FInstanceHandle UE::MovieScene::FSequenceInstance::GetParentInstanceHandle() const
```

AST · строки 211–214

```
213 Возвращает ParentInstanceHandle
```

<a id="sym-1473394"></a>

## UE::MovieScene::FSequenceInstance::IsRootSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 219 · function

```
bool UE::MovieScene::FSequenceInstance::IsRootSequence() const
```

Результат определяет оператор == для левого операнда RootInstanceHandle и правого операнда InstanceHandle.

AST · строки 219–222

```
221 Возвращает RootInstanceHandle == InstanceHandle
```

<a id="sym-1473395"></a>

## UE::MovieScene::FSequenceInstance::IsSubSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 227 · function

```
bool UE::MovieScene::FSequenceInstance::IsSubSequence() const
```

Результат определяет оператор != для левого операнда RootInstanceHandle и правого операнда InstanceHandle.

AST · строки 227–230

```
229 Возвращает RootInstanceHandle != InstanceHandle
```

<a id="sym-1473396"></a>

## UE::MovieScene::FSequenceInstance::GetSerialNumber

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 237 · function

```
uint16 UE::MovieScene::FSequenceInstance::GetSerialNumber() const
```

AST · строки 237–240

```
239 Возвращает InstanceHandle.InstanceSerial
```

<a id="sym-1473397"></a>

## UE::MovieScene::FSequenceInstance::HasFinished

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 247 · function

```
bool UE::MovieScene::FSequenceInstance::HasFinished() const
```

AST · строки 247–250

```
249 Возвращает bFinished
```

<a id="sym-1473398"></a>

## UE::MovieScene::FSequenceInstance::HasEverUpdated

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 255 · function

```
bool UE::MovieScene::FSequenceInstance::HasEverUpdated() const
```

AST · строки 255–258

```
257 Возвращает bHasEverUpdated
```

<a id="sym-1473399"></a>

## UE::MovieScene::FSequenceInstance::GetUpdateFlags

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 263 · function

```
ESequenceInstanceUpdateFlags UE::MovieScene::FSequenceInstance::GetUpdateFlags() const
```

AST · строки 263–266

```
265 Возвращает UpdateFlags
```

<a id="sym-1473400"></a>

## UE::MovieScene::FSequenceInstance::FindSubInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 271 · prototype

```
FInstanceHandle UE::MovieScene::FSequenceInstance::FindSubInstance(FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468407)

Комментарий исходника

```
Attempt to locate a sub instance based on its sequence ID
```

<a id="sym-1473401"></a>

## UE::MovieScene::FSequenceInstance::FindEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 276 · prototype

```
FMovieSceneEntityID UE::MovieScene::FSequenceInstance::FindEntity(UObject * Owner,uint32 EntityID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468408)

Комментарий исходника

```
Attempt to locate an entity given its owner and ID
```

<a id="sym-1473402"></a>

## UE::MovieScene::FSequenceInstance::FindEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 281 · prototype

```
void UE::MovieScene::FSequenceInstance::FindEntities(UObject * Owner,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468409)

Комментарий исходника

```
Attempt to locate all entities given their owner
```

<a id="sym-1473403"></a>

## UE::MovieScene::FSequenceInstance::GetLegacyEvaluator

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 286 · function

```
const FMovieSceneTrackEvaluator * UE::MovieScene::FSequenceInstance::GetLegacyEvaluator() const
```

Возвращает результат LegacyEvaluator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает LegacyEvaluator.Get()
```

<a id="sym-1473404"></a>

## UE::MovieScene::FSequenceInstance::GetSubSequencePath

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 294 · prototype

```
FSubSequencePath UE::MovieScene::FSequenceInstance::GetSubSequencePath() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468410)

Комментарий исходника

```
Retrieve a path for this sequence instance back to the root
```

<a id="sym-1473405"></a>

## UE::MovieScene::FSequenceInstance::SetContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 303 · function

```
void UE::MovieScene::FSequenceInstance::SetContext(const FMovieSceneContext & InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в Context значение InContext
```

<a id="sym-1473406"></a>

## UE::MovieScene::FSequenceInstance::SetFinished

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 311 · function

```
void UE::MovieScene::FSequenceInstance::SetFinished(bool bInFinished)
```

Выполняет присваивание bFinished из bInFinished. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в bFinished значение bInFinished
```

<a id="sym-1473407"></a>

## UE::MovieScene::FSequenceInstance::InvalidateCachedData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 319 · prototype

```
void UE::MovieScene::FSequenceInstance::InvalidateCachedData(ESequenceInstanceInvalidationType InvalidationType=ESequenceInstanceInvalidationType::All)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468394)

Комментарий исходника

```
Invalidate any cached data that may be being used for evaluation due to a change in the source asset data
```

<a id="sym-1473408"></a>

## UE::MovieScene::FSequenceInstance::DestroyImmediately

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 324 · prototype

```
void UE::MovieScene::FSequenceInstance::DestroyImmediately()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468404)

Комментарий исходника

```
Destroy this sequence instance immediately - Finish must previously have been called
```

<a id="sym-1473409"></a>

## UE::MovieScene::FSequenceInstance::OverrideRootSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 329 · prototype

```
void UE::MovieScene::FSequenceInstance::OverrideRootSequence(FMovieSceneSequenceID NewRootSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468405)

Комментарий исходника

```
Called to override the simulated root sequence ID for this instance. Only valid for IsRootSequence() instances.
```

<a id="sym-1473410"></a>

## UE::MovieScene::FSequenceInstance::EvaluateCondition

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 334 · prototype

```
bool UE::MovieScene::FSequenceInstance::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468406)

Комментарий исходника

```
Evaluate a condition on this sequence instance hierarchy, utilizing any cache as relevant.
```

<a id="sym-1473411"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 339 · prototype

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(TSharedRef<FSharedPlaybackState> PlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468384)

Комментарий исходника

```
Constructor for top level sequences
```

<a id="sym-1473412"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 342 · prototype

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(TSharedRef<FSharedPlaybackState> PlaybackState,FInstanceHandle ThisInstanceHandle,FInstanceHandle InParentInstanceHandle,FMovieSceneSequenceID InSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468385)

Комментарий исходника

```
Constructor for sub sequences
```

<a id="sym-1473413"></a>

## UE::MovieScene::FSequenceInstance::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 345 · prototype

```
void UE::MovieScene::FSequenceInstance::Initialize()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468386)

Комментарий исходника

```
Finish initializing this sequence instance
```

<a id="sym-1473414"></a>

## UE::MovieScene::FSequenceInstance::~FSequenceInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 348 · prototype

```
UE::MovieScene::FSequenceInstance::~FSequenceInstance()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468387)

Комментарий исходника

```
Destructor
```

<a id="sym-1473415"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 351 · prototype

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(const FSequenceInstance &)
```

Явное объявление · строки 351–351

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473416"></a>

## UE::MovieScene::FSequenceInstance::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 352 · prototype

```
FSequenceInstance & UE::MovieScene::FSequenceInstance::operator =(const FSequenceInstance &)
```

Явное объявление · строки 352–352

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1473417"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 355 · prototype

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(FSequenceInstance &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468388)

Комментарий исходника

```
Move constructors implemented in cpp to avoid includes for TUniquePtr
```

<a id="sym-1473418"></a>

## UE::MovieScene::FSequenceInstance::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 356 · prototype

```
FSequenceInstance & UE::MovieScene::FSequenceInstance::operator =(FSequenceInstance &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468389)

<a id="sym-1473419"></a>

## UE::MovieScene::FSequenceInstance::ConditionalRecompile

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 361 · prototype

```
bool UE::MovieScene::FSequenceInstance::ConditionalRecompile(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468411)

<a id="sym-1473420"></a>

## UE::MovieScene::FSequenceInstance::DissectContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 363 · prototype

```
void UE::MovieScene::FSequenceInstance::DissectContext(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneContext & Context,TArray<TRange<FFrameTime>> & OutDissections)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468412)

<a id="sym-1473421"></a>

## UE::MovieScene::FSequenceInstance::Start

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 365 · prototype

```
void UE::MovieScene::FSequenceInstance::Start(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneContext & InContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468413)

<a id="sym-1473422"></a>

## UE::MovieScene::FSequenceInstance::PreEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 367 · prototype

```
void UE::MovieScene::FSequenceInstance::PreEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468414)

<a id="sym-1473423"></a>

## UE::MovieScene::FSequenceInstance::Update

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 369 · prototype

```
void UE::MovieScene::FSequenceInstance::Update(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneContext & InContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468415)

<a id="sym-1473424"></a>

## UE::MovieScene::FSequenceInstance::CanFinishImmediately

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 371 · prototype

```
bool UE::MovieScene::FSequenceInstance::CanFinishImmediately(UMovieSceneEntitySystemLinker * Linker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468416)

<a id="sym-1473425"></a>

## UE::MovieScene::FSequenceInstance::Finish

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 373 · prototype

```
void UE::MovieScene::FSequenceInstance::Finish(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468417)

<a id="sym-1473426"></a>

## UE::MovieScene::FSequenceInstance::PostEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 375 · prototype

```
void UE::MovieScene::FSequenceInstance::PostEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468418)

<a id="sym-1473427"></a>

## UE::MovieScene::FSequenceInstance::InvalidateCachedData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 377 · prototype

```
void UE::MovieScene::FSequenceInstance::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468419)

<a id="sym-1473428"></a>

## UE::MovieScene::FSequenceInstance::DestroyImmediately

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 379 · prototype

```
void UE::MovieScene::FSequenceInstance::DestroyImmediately(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468420)

<a id="sym-1473429"></a>

## UE::MovieScene::FSequenceInstance::OverrideRootSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 381 · prototype

```
void UE::MovieScene::FSequenceInstance::OverrideRootSequence(UMovieSceneEntitySystemLinker * Linker,FMovieSceneSequenceID NewRootSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468421)

<a id="sym-1473430"></a>

## UE::MovieScene::FSequenceInstance::InitializeLegacyEvaluator

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 385 · prototype

```
void UE::MovieScene::FSequenceInstance::InitializeLegacyEvaluator()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468392)

<a id="sym-1473431"></a>

## UE::MovieScene::FSequenceInstance::InitializeLegacyPlayer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstance.h, строка 386 · prototype

```
void UE::MovieScene::FSequenceInstance::InitializeLegacyPlayer()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468393)

<a id="sym-1473432"></a>

## UE::MovieScene::FInstanceHandle::FInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 19 · function

```
UE::MovieScene::FInstanceHandle::FInstanceHandle()
```

AST · строки 19–22

```
20 Инициализирует — : InstanceID(uint16(-1)) , InstanceSerial(0)
22 Пустое тело функции.
```

<a id="sym-1473433"></a>

## UE::MovieScene::FInstanceHandle::FInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 24 · function

```
UE::MovieScene::FInstanceHandle::FInstanceHandle(uint16 InInstanceID,uint16 InInstanceSerial)
```

AST · строки 24–27

```
25 Инициализирует — : InstanceID(InInstanceID) , InstanceSerial(InInstanceSerial)
27 Пустое тело функции.
```

<a id="sym-1473434"></a>

## UE::MovieScene::FInstanceHandle::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 29 · function

```
bool UE::MovieScene::FInstanceHandle::IsValid() const
```

AST · строки 29–32

```
31 Возвращает InstanceID != uint16(-1)
```

<a id="sym-1473435"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 34 · function

```
bool UE::MovieScene::operator ==(FInstanceHandle A,FInstanceHandle B)
```

AST · строки 34–37

```
36 Возвращает A.InstanceID == B.InstanceID && A.InstanceSerial == B.InstanceSerial
```

<a id="sym-1473436"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 38 · function

```
bool UE::MovieScene::operator !=(FInstanceHandle A,FInstanceHandle B)
```

AST · строки 38–41

```
40 Возвращает !(A == B)
```

<a id="sym-1473437"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 42 · function

```
bool UE::MovieScene::operator <(FInstanceHandle A,FInstanceHandle B)
```

Результат определяет оператор < для левого операнда A.InstanceID и правого операнда B.InstanceID.

AST · строки 42–45

```
44 Возвращает A.InstanceID < B.InstanceID
```

<a id="sym-1473438"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 46 · function

```
uint32 UE::MovieScene::GetTypeHash(FInstanceHandle In)
```

AST · строки 46–49

```
48 Возвращает uint32(In.InstanceID) | (uint32(In.InstanceSerial) >> 16)
```

<a id="sym-1473439"></a>

## UE::MovieScene::FRootInstanceHandle::FRootInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 59 · function

```
UE::MovieScene::FRootInstanceHandle::FRootInstanceHandle()
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-1473440"></a>

## UE::MovieScene::FRootInstanceHandle::FRootInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceInstanceHandle.h, строка 62 · function

```
UE::MovieScene::FRootInstanceHandle::FRootInstanceHandle(uint16 InInstanceID,uint16 InInstanceSerial)
```

AST · строки 62–64

```
63 Инициализирует — : FInstanceHandle(InInstanceID, InInstanceSerial)
64 Пустое тело функции.
```

<a id="sym-1473441"></a>

## UE::MovieScene::ISequenceUpdater::FactoryInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 52 · prototype

```
void UE::MovieScene::ISequenceUpdater::FactoryInstance(TUniquePtr<ISequenceUpdater> & OutPtr,UMovieSceneCompiledDataManager * CompiledDataManager,FMovieSceneCompiledDataID CompiledDataID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468455)

Комментарий исходника

```
Entry-point for creating or updating a new ISequenceUpdater interface based on the requirements of the compiled data.
If OutPtr is null, a new instance will always be assigned.
If OutPtr is valid, but no longer suitable for the compiled data (ie, it does not support hierarchical sequences but the compiled data now has a hierarchy), a new instance will be assigned

@param OutPtr              Reference to receive the new sequence updater interface
@param CompiledDataManager The manager class that houses the compiled data for the sequence that needs updating
@param CompiledDataID      The ID of the compiled data
```

<a id="sym-1473442"></a>

## UE::MovieScene::ISequenceUpdater::~ISequenceUpdater

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 57 · prototype

```
UE::MovieScene::ISequenceUpdater::~ISequenceUpdater()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473443"></a>

## UE::MovieScene::ISequenceUpdater::PopulateUpdateFlags

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 62 · prototype

```
void UE::MovieScene::ISequenceUpdater::PopulateUpdateFlags(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceUpdateFlags & OutUpdateFlags)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473444"></a>

## UE::MovieScene::ISequenceUpdater::DissectContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 73 · prototype

```
void UE::MovieScene::ISequenceUpdater::DissectContext(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext,TArray<TRange<FFrameTime>> & OutDissections)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473445"></a>

## UE::MovieScene::ISequenceUpdater::Start

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 84 · prototype

```
void UE::MovieScene::ISequenceUpdater::Start(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473446"></a>

## UE::MovieScene::ISequenceUpdater::Update

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 95 · prototype

```
void UE::MovieScene::ISequenceUpdater::Update(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473447"></a>

## UE::MovieScene::ISequenceUpdater::CanFinishImmediately

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 105 · prototype

```
bool UE::MovieScene::ISequenceUpdater::CanFinishImmediately(TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473448"></a>

## UE::MovieScene::ISequenceUpdater::Finish

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 115 · prototype

```
void UE::MovieScene::ISequenceUpdater::Finish(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473449"></a>

## UE::MovieScene::ISequenceUpdater::InvalidateCachedData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 124 · prototype

```
void UE::MovieScene::ISequenceUpdater::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceInvalidationType InvalidationType)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473450"></a>

## UE::MovieScene::ISequenceUpdater::Destroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 132 · prototype

```
void UE::MovieScene::ISequenceUpdater::Destroy(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473451"></a>

## UE::MovieScene::ISequenceUpdater::OverrideRootSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 142 · prototype

```
void UE::MovieScene::ISequenceUpdater::OverrideRootSequence(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID NewRootOverrideSequenceID)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473452"></a>

## UE::MovieScene::ISequenceUpdater::MigrateToHierarchical

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 150 · prototype

```
TUniquePtr<ISequenceUpdater> UE::MovieScene::ISequenceUpdater::MigrateToHierarchical()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473453"></a>

## UE::MovieScene::ISequenceUpdater::FindSubInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 155 · prototype

```
FInstanceHandle UE::MovieScene::ISequenceUpdater::FindSubInstance(FMovieSceneSequenceID SubSequenceID) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473454"></a>

## UE::MovieScene::ISequenceUpdater::EvaluateCondition

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 160 · prototype

```
bool UE::MovieScene::ISequenceUpdater::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473455"></a>

## UE::MovieScene::ISequenceUpdater::InvalidateCachedData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSequenceUpdaters.h, строка 165 · prototype

```
void UE::MovieScene::ISequenceUpdater::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468482)

<a id="sym-1473456"></a>

## UE::MovieScene::FSharedPlaybackState::FSharedPlaybackState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 73 · prototype

```
UE_API UE::MovieScene::FSharedPlaybackState::FSharedPlaybackState(UMovieSceneEntitySystemLinker * InLinker=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1473457"></a>

## UE::MovieScene::FSharedPlaybackState::FSharedPlaybackState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 74 · prototype

```
UE_API UE::MovieScene::FSharedPlaybackState::FSharedPlaybackState(UMovieSceneSequence & InRootSequence,const FSharedPlaybackStateCreateParams & CreateParams)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468484)

<a id="sym-1473458"></a>

## UE::MovieScene::FSharedPlaybackState::~FSharedPlaybackState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 78 · prototype

```
UE_API UE::MovieScene::FSharedPlaybackState::~FSharedPlaybackState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468485)

<a id="sym-1473459"></a>

## UE::MovieScene::FSharedPlaybackState::GetPlaybackContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 83 · function

```
UObject * UE::MovieScene::FSharedPlaybackState::GetPlaybackContext() const
```

Возвращает результат WeakPlaybackContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает WeakPlaybackContext.Get()
```

<a id="sym-1473460"></a>

## UE::MovieScene::FSharedPlaybackState::GetRootSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 86 · function

```
UMovieSceneSequence * UE::MovieScene::FSharedPlaybackState::GetRootSequence() const
```

Возвращает результат WeakRootSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает WeakRootSequence.Get()
```

<a id="sym-1473461"></a>

## UE::MovieScene::FSharedPlaybackState::GetLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 89 · function

```
UMovieSceneEntitySystemLinker * UE::MovieScene::FSharedPlaybackState::GetLinker() const
```

Возвращает результат WeakLinker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает WeakLinker.Get()
```

<a id="sym-1473462"></a>

## UE::MovieScene::FSharedPlaybackState::GetCompiledDataManager

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 92 · function

```
TObjectPtr<UMovieSceneCompiledDataManager> UE::MovieScene::FSharedPlaybackState::GetCompiledDataManager() const
```

AST · строки 92–92

```
92 Возвращает CompiledDataManager
```

<a id="sym-1473463"></a>

## UE::MovieScene::FSharedPlaybackState::GetRootInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 95 · function

```
const FRootInstanceHandle & UE::MovieScene::FSharedPlaybackState::GetRootInstanceHandle() const
```

Границы Ctags · строки 95–95

```
95 Возвращает RootInstanceHandle
```

<a id="sym-1473464"></a>

## UE::MovieScene::FSharedPlaybackState::GetRootCompiledDataID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 98 · function

```
const FMovieSceneCompiledDataID & UE::MovieScene::FSharedPlaybackState::GetRootCompiledDataID() const
```

Границы Ctags · строки 98–98

```
98 Возвращает RootCompiledDataID
```

<a id="sym-1473465"></a>

## UE::MovieScene::FSharedPlaybackState::GetPreAnimatedState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 101 · function

```
const FMovieSceneInstancePreAnimatedState & UE::MovieScene::FSharedPlaybackState::GetPreAnimatedState() const
```

Границы Ctags · строки 101–101

```
101 Возвращает PreAnimatedState
```

<a id="sym-1473466"></a>

## UE::MovieScene::FSharedPlaybackState::GetPreAnimatedState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 104 · function

```
FMovieSceneInstancePreAnimatedState & UE::MovieScene::FSharedPlaybackState::GetPreAnimatedState()
```

Границы Ctags · строки 104–104

```
104 Возвращает PreAnimatedState
```

<a id="sym-1473467"></a>

## UE::MovieScene::FSharedPlaybackState::GetRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 111 · prototype

```
UE_API TSharedPtr<FMovieSceneEntitySystemRunner> UE::MovieScene::FSharedPlaybackState::GetRunner() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468486)

Комментарий исходника

```
Gets the runner evaluating this root sequence
```

<a id="sym-1473468"></a>

## UE::MovieScene::FSharedPlaybackState::GetHierarchy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 114 · prototype

```
UE_API const FMovieSceneSequenceHierarchy * UE::MovieScene::FSharedPlaybackState::GetHierarchy() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468487)

Комментарий исходника

```
Gets the hierarchy (if any) for this root sequence
```

<a id="sym-1473469"></a>

## UE::MovieScene::FSharedPlaybackState::GetSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 116 · prototype

```
UE_API UMovieSceneSequence * UE::MovieScene::FSharedPlaybackState::GetSequence(FMovieSceneSequenceIDRef SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468488)

Комментарий исходника

```
Gets a sub-sequence given an ID
```

<a id="sym-1473470"></a>

## UE::MovieScene::FSharedPlaybackState::FindBoundObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 119 · prototype

```
UE_API TArrayView<TWeakObjectPtr<>> UE::MovieScene::FSharedPlaybackState::FindBoundObjects(const FGuid & ObjectBindingID,FMovieSceneSequenceIDRef SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468489)

Комментарий исходника

```
Finds the bound objects for the given object binding in the given (sub)sequence
```

<a id="sym-1473471"></a>

## UE::MovieScene::FSharedPlaybackState::ClearObjectCaches

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 122 · prototype

```
UE_API void UE::MovieScene::FSharedPlaybackState::ClearObjectCaches()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468490)

Комментарий исходника

```
Clears object caches for the entire sequence hierarchy.
```

<a id="sym-1473472"></a>

## UE::MovieScene::FSharedPlaybackState::GetCapabilities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 129 · function

```
FPlaybackCapabilities & UE::MovieScene::FSharedPlaybackState::GetCapabilities()
```

Границы Ctags · строки 129–136

```
131 Ветка препроцессора — #if !UE_BUILD_SHIPPING
132   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
135 Возвращает Capabilities
```

<a id="sym-1473473"></a>

## UE::MovieScene::FSharedPlaybackState::GetCapabilities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 141 · function

```
const FPlaybackCapabilities & UE::MovieScene::FSharedPlaybackState::GetCapabilities() const
```

Границы Ctags · строки 141–148

```
143 Ветка препроцессора — #if !UE_BUILD_SHIPPING
144   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
147 Возвращает Capabilities
```

<a id="sym-1473474"></a>

## UE::MovieScene::FSharedPlaybackState::HasCapability

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 154 · function

```
bool UE::MovieScene::FSharedPlaybackState::HasCapability() const
```

AST · строки 154–161

```
156 Ветка препроцессора — #if !UE_BUILD_SHIPPING
157   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
160 Возвращает Capabilities.HasCapability<T>()
```

<a id="sym-1473475"></a>

## UE::MovieScene::FSharedPlaybackState::FindCapability

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 167 · function

```
T * UE::MovieScene::FSharedPlaybackState::FindCapability() const
```

AST · строки 167–174

```
169 Ветка препроцессора — #if !UE_BUILD_SHIPPING
170   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
173 Возвращает Capabilities.FindCapability<T>()
```

<a id="sym-1473476"></a>

## UE::MovieScene::FSharedPlaybackState::AddCapability

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 180 · function

```
T & UE::MovieScene::FSharedPlaybackState::AddCapability(ArgTypes &&...InArgs)
```

Границы Ctags · строки 180–189

```
182 Ветка препроцессора — #if !UE_BUILD_SHIPPING
183   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
186 Объявляет — T& Cap = Capabilities.AddCapability<T>(Forward<ArgTypes>(InArgs)...);
187 Вызывает MaybeInitialize(Cap)
188 Возвращает Cap
```

<a id="sym-1473477"></a>

## UE::MovieScene::FSharedPlaybackState::AddCapabilityRaw

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 195 · function

```
T & UE::MovieScene::FSharedPlaybackState::AddCapabilityRaw(T * InPointer)
```

Границы Ctags · строки 195–204

```
197 Ветка препроцессора — #if !UE_BUILD_SHIPPING
198   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
201 Объявляет — T& Cap = Capabilities.AddCapabilityRaw<T>(InPointer);
202 Вызывает MaybeInitialize(Cap)
203 Возвращает Cap
```

<a id="sym-1473478"></a>

## UE::MovieScene::FSharedPlaybackState::AddCapabilityShared

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 210 · function

```
T & UE::MovieScene::FSharedPlaybackState::AddCapabilityShared(TSharedRef<T> InSharedRef)
```

Границы Ctags · строки 210–219

```
212 Ветка препроцессора — #if !UE_BUILD_SHIPPING
213   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
216 Объявляет — T& Cap = Capabilities.AddCapabilityShared<T>(InSharedRef);
217 Вызывает MaybeInitialize(Cap)
218 Возвращает Cap
```

<a id="sym-1473479"></a>

## UE::MovieScene::FSharedPlaybackState::SetOrAddCapability

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 230 · function

```
T & UE::MovieScene::FSharedPlaybackState::SetOrAddCapability(ArgTypes &&...InArgs)
```

Границы Ctags · строки 230–248

```
232 Ветка препроцессора — #if !UE_BUILD_SHIPPING
233   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
236 Если (HasCapability<T>())
238   Объявляет — T& Cap = Capabilities.OverwriteCapability<T>(Forward<ArgTypes>(InArgs)...);
239   Вызывает MaybeInitialize(Cap)
240   Возвращает Cap
242 Иначе
244   Объявляет — T& Cap = Capabilities.AddCapability<T>(Forward<ArgTypes>(InArgs)...);
245   Вызывает MaybeInitialize(Cap)
246   Возвращает Cap
```

<a id="sym-1473480"></a>

## UE::MovieScene::FSharedPlaybackState::SetOrAddCapabilityRaw

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 256 · function

```
T & UE::MovieScene::FSharedPlaybackState::SetOrAddCapabilityRaw(T * InPointer)
```

Границы Ctags · строки 256–274

```
258 Ветка препроцессора — #if !UE_BUILD_SHIPPING
259   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
262 Если (HasCapability<T>())
264   Объявляет — T& Cap = Capabilities.OverwriteCapabilityRaw<T>(InPointer);
265   Вызывает MaybeInitialize(Cap)
266   Возвращает Cap
268 Иначе
270   Объявляет — T& Cap = Capabilities.AddCapabilityRaw<T>(InPointer);
271   Вызывает MaybeInitialize(Cap)
272   Возвращает Cap
```

<a id="sym-1473481"></a>

## UE::MovieScene::FSharedPlaybackState::SetOrAddCapabilityShared

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 282 · function

```
T & UE::MovieScene::FSharedPlaybackState::SetOrAddCapabilityShared(TSharedRef<T> InSharedRef)
```

Границы Ctags · строки 282–300

```
284 Ветка препроцессора — #if !UE_BUILD_SHIPPING
285   Вызывает ensureMsgf(IsInGameThread(), TEXT("Playback capabilities aren't meant to be thread-safe. Do not modify or access their container outside of the game thread."))
288 Если (HasCapability<T>())
290   Объявляет — T& Cap = Capabilities.OverwriteCapabilityShared<T>(InSharedRef);
291   Вызывает MaybeInitialize(Cap)
292   Возвращает Cap
294 Иначе
296   Объявляет — T& Cap = Capabilities.AddCapabilityShared<T>(InSharedRef);
297   Вызывает MaybeInitialize(Cap)
298   Возвращает Cap
```

<a id="sym-1473482"></a>

## UE::MovieScene::FSharedPlaybackState::InvalidateCachedData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 304 · prototype

```
UE_API void UE::MovieScene::FSharedPlaybackState::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468491)

<a id="sym-1473483"></a>

## UE::MovieScene::FSharedPlaybackState::SetDebugBreakOnDestroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 307 · function

```
void UE::MovieScene::FSharedPlaybackState::SetDebugBreakOnDestroy()
```

Выполняет присваивание bDebugBreakOnDestroy из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–307

```
307 Записывает в bDebugBreakOnDestroy значение true
```

<a id="sym-1473484"></a>

## UE::MovieScene::FSharedPlaybackState::MaybeInitialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSharedPlaybackState.h, строка 313 · function

```
void UE::MovieScene::FSharedPlaybackState::MaybeInitialize(T & Cap)
```

AST · строки 313–320

```
315 Если (TPointerIsConvertibleFromTo<T, IPlaybackCapability>::Value)
317   Объявляет — IPlaybackCapability* InterfacePtr = static_cast<IPlaybackCapability*>(&Cap);
318   Вызывает InterfacePtr->Initialize(SharedThis(this))
```

<a id="sym-1473485"></a>

## UMovieSceneSpawnablesSystem::UMovieSceneSpawnablesSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSpawnablesSystem.h, строка 21 · prototype

```
UMovieSceneSpawnablesSystem::UMovieSceneSpawnablesSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468496)

<a id="sym-1473486"></a>

## UMovieSceneSpawnablesSystem::GetAnimTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSpawnablesSystem.h, строка 23 · prototype

```
FMovieSceneAnimTypeID UMovieSceneSpawnablesSystem::GetAnimTypeID()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468497)

<a id="sym-1473487"></a>

## UMovieSceneSpawnablesSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSpawnablesSystem.h, строка 27 · prototype

```
void UMovieSceneSpawnablesSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468498)

<a id="sym-1473488"></a>

## UE::MovieScene::FSystemTaskPrerequisites::FSystemTaskPrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 32 · function

```
UE::MovieScene::FSystemTaskPrerequisites::FSystemTaskPrerequisites()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1473489"></a>

## UE::MovieScene::FSystemTaskPrerequisites::FSystemTaskPrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 35 · function

```
UE::MovieScene::FSystemTaskPrerequisites::FSystemTaskPrerequisites(std::initializer_list<FGraphEventRef> InEvents)
```

AST · строки 35–42

```
37 Перебор — for (FGraphEventRef Task : InEvents)
39   Вызывает Prereqs.Add(FPrerequisite{ Task, FComponentTypeID::Invalid() })
40   Вызывает AllTasks.Add(Task)
```

<a id="sym-1473490"></a>

## UE::MovieScene::FSystemTaskPrerequisites::Num

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 44 · function

```
int32 UE::MovieScene::FSystemTaskPrerequisites::Num() const
```

Возвращает результат Prereqs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Prereqs.Num()
```

<a id="sym-1473491"></a>

## UE::MovieScene::FSystemTaskPrerequisites::All

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 49 · function

```
const FGraphEventArray * UE::MovieScene::FSystemTaskPrerequisites::All() const
```

AST · строки 49–60

```
51 Если (AllTasks.Num() != Prereqs.Num())
53   Вызывает AllTasks.Reset()
54   Перебор — for (const FPrerequisite& Prereq : Prereqs)
56     Вызывает AllTasks.Add(Prereq.GraphEvent)
59 Возвращает &AllTasks
```

<a id="sym-1473492"></a>

## UE::MovieScene::FSystemTaskPrerequisites::FilterByComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 62 · function

```
void UE::MovieScene::FSystemTaskPrerequisites::FilterByComponent(FGraphEventArray & OutArray,FComponentTypeID ComponentType) const
```

Передаёт управление FilterByComponent с аргументами OutArray, { ComponentType }. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает FilterByComponent(OutArray, { ComponentType })
```

<a id="sym-1473493"></a>

## UE::MovieScene::FSystemTaskPrerequisites::FilterByComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 67 · prototype

```
void UE::MovieScene::FSystemTaskPrerequisites::FilterByComponent(FGraphEventArray & OutArray,std::initializer_list<FComponentTypeID> ComponentTypes) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468505)

<a id="sym-1473494"></a>

## UE::MovieScene::FSystemTaskPrerequisites::AddRootTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 69 · function

```
void UE::MovieScene::FSystemTaskPrerequisites::AddRootTask(const FGraphEventRef & InNewTask)
```

AST · строки 69–72

```
71 Вызывает AddComponentTask(FComponentTypeID::Invalid(), InNewTask)
```

<a id="sym-1473495"></a>

## UE::MovieScene::FSystemTaskPrerequisites::AddComponentTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 74 · prototype

```
void UE::MovieScene::FSystemTaskPrerequisites::AddComponentTask(FComponentTypeID ComponentType,const FGraphEventRef & InNewTask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468506)

<a id="sym-1473496"></a>

## UE::MovieScene::FSystemTaskPrerequisites::Consume

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 76 · prototype

```
void UE::MovieScene::FSystemTaskPrerequisites::Consume(const FSystemTaskPrerequisites & Other)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468507)

<a id="sym-1473497"></a>

## UE::MovieScene::FSystemTaskPrerequisites::Empty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 78 · function

```
void UE::MovieScene::FSystemTaskPrerequisites::Empty()
```

AST · строки 78–82

```
80 Вызывает Prereqs.Reset()
81 Вызывает AllTasks.Reset()
```

<a id="sym-1473498"></a>

## UE::MovieScene::FSystemSubsequentTasks::AddRootTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 101 · prototype

```
void UE::MovieScene::FSystemSubsequentTasks::AddRootTask(FGraphEventRef RootTask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468510)

<a id="sym-1473499"></a>

## UE::MovieScene::FSystemSubsequentTasks::AddComponentTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 103 · prototype

```
void UE::MovieScene::FSystemSubsequentTasks::AddComponentTask(FComponentTypeID ComponentType,FGraphEventRef ComponentTask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1473500"></a>

## UE::MovieScene::FSystemSubsequentTasks::FSystemSubsequentTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 109 · prototype

```
UE::MovieScene::FSystemSubsequentTasks::FSystemSubsequentTasks(FMovieSceneEntitySystemGraph * InGraph,FGraphEventArray * InAllTasks,EEntityThreadingModel InThreadingModel)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468508)

<a id="sym-1473501"></a>

## UE::MovieScene::FSystemSubsequentTasks::ResetNode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneSystemTaskDependencies.h, строка 111 · prototype

```
void UE::MovieScene::FSystemSubsequentTasks::ResetNode(uint16 InNodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468509)

<a id="sym-1473502"></a>

## UE::MovieScene::TVariantPropertyComponentHandler::DispatchInitializePropertyMetaDataTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneVariantPropertyComponentHandler.h, строка 16 · function

```
void UE::MovieScene::TVariantPropertyComponentHandler::DispatchInitializePropertyMetaDataTasks(const FPropertyDefinition & Definition,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 16–41

```
18 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
20 Объявляет — const PropertyTraits* PropertyTraitsInstance = static_cast<const PropertyTraits*>(Definition.TraitsInstance);
22 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .Read(BuiltInComponents->PropertyBinding) .Write(BuiltInComponents->VariantPropertyTypeIndex) .FilterAll({ BuiltInComponents->Tags.NeedsLink, Definition.PropertyType }) .Iterate_PerEntity(&Linker->EntityManager, [PropertyTraitsInstance](UObject* Object, const FMovieScenePropertyBinding& Binding, FVariantPropertyTypeIndex& OutMetaData) { // @todo: this function is garbage slow - needs optimizing to use string views FString PropertyPath = Binding.PropertyPath.ToString(); FProperty* BoundProperty = FTrackInstancePropertyBindings::FindProperty(Object, PropertyPath); if (ensureMsgf(BoundProperty, TEXT("Unable to find property '%s::%s' on bound object '%s'"), *Object->GetClass()->GetName(), *PropertyPath, *Object->GetName())) { if (!PropertyTraitsInstance->ComputeVariantIndex(*BoundProperty, OutMetaData)) { ensureMsgf(false, TEXT("Property '%s::%s' on bound object '%s' is not of a compatible type with %s"), *Object->GetClass()->GetName(), *PropertyPath, *Object->GetName(), GetGeneratedTypeName<PropertyTraits>()); } } })
```

<a id="sym-1473503"></a>

## UE::MovieScene::TVariantPropertyComponentHandler::DispatchInitializePropertyMetaDataTasks::__anond3c949630102

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneVariantPropertyComponentHandler.h, строка 28 · function

```
UE::MovieScene::TVariantPropertyComponentHandler::DispatchInitializePropertyMetaDataTasks::__anond3c949630102(UObject* Object, const FMovieScenePropertyBinding& Binding, FVariantPropertyTypeIndex& OutMetaData)
```

Лямбда AST · строки 28–40

```
27 Захват лямбды — [PropertyTraitsInstance]
30 Объявляет — FString PropertyPath = Binding.PropertyPath.ToString();
31 Объявляет — FProperty* BoundProperty = FTrackInstancePropertyBindings::FindProperty(Object, PropertyPath);
33 Если (ensureMsgf(BoundProperty, TEXT("Unable to find property '%s::%s' on bound object '%s'"), *Object->GetClass()->GetName(), *PropertyPath, *Object->GetName()))
35   Если (!PropertyTraitsInstance->ComputeVariantIndex(*BoundProperty, OutMetaData))
37     Вызывает ensureMsgf(false, TEXT("Property '%s::%s' on bound object '%s' is not of a compatible type with %s"), *Object->GetClass()->GetName(), *PropertyPath, *Object->GetName(), GetGeneratedTypeName<PropertyTraits>())
```

<a id="sym-1473504"></a>

## UE::MovieScene::FVariantPropertyTypeIndex::FVariantPropertyTypeIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneVariantPropertyTypeIndex.h, строка 12 · function

```
UE::MovieScene::FVariantPropertyTypeIndex::FVariantPropertyTypeIndex()
```

AST · строки 12–12

```
12 Инициализирует — : Index(255)
12 Пустое тело функции.
```

<a id="sym-1473505"></a>

## UE::MovieScene::FVariantPropertyTypeIndex::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneVariantPropertyTypeIndex.h, строка 14 · function

```
bool UE::MovieScene::FVariantPropertyTypeIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда 255.

AST · строки 14–17

```
16 Возвращает Index != 255
```

<a id="sym-1473506"></a>

## TRelativePtr::TRelativePtr

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 16 · function

```
TRelativePtr::TRelativePtr()
```

AST · строки 16–18

```
17 Инициализирует — : Offset(NullValue)
18 Пустое тело функции.
```

<a id="sym-1473507"></a>

## TRelativePtr::TRelativePtr

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 20 · function

```
TRelativePtr::TRelativePtr(TYPE_OF_NULLPTR)
```

AST · строки 20–22

```
21 Инициализирует — : Offset(NullValue)
22 Пустое тело функции.
```

<a id="sym-1473508"></a>

## TRelativePtr::TRelativePtr

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 24 · function

```
TRelativePtr::TRelativePtr(const void * BasePtr,const void * ThisPtr)
```

Передаёт управление Reset с аргументами BasePtr, ThisPtr. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Reset(BasePtr, ThisPtr)
```

<a id="sym-1473509"></a>

## TRelativePtr::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 29 · function

```
TRelativePtr::operator bool() const
```

Результат определяет оператор != для левого операнда Offset и правого операнда NullValue.

Границы Ctags · строки 29–32

```
31 Возвращает Offset != NullValue
```

<a id="sym-1473510"></a>

## TRelativePtr::Resolve

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 34 · function

```
T * TRelativePtr::Resolve(const void * BasePtr) const
```

AST · строки 34–37

```
36 Возвращает Offset == NullValue ? nullptr : reinterpret_cast<T*>(static_cast<uint8*>(const_cast<void*>(BasePtr)) + Offset)
```

<a id="sym-1473511"></a>

## TRelativePtr::Resolve

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 40 · function

```
U * TRelativePtr::Resolve(const void * BasePtr) const
```

AST · строки 40–43

```
42 Возвращает static_cast<U*>(Resolve(BasePtr))
```

<a id="sym-1473512"></a>

## TRelativePtr::Reset

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 45 · function

```
void TRelativePtr::Reset(TYPE_OF_NULLPTR)
```

Выполняет присваивание Offset из NullValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в Offset значение NullValue
```

<a id="sym-1473513"></a>

## TRelativePtr::Reset

Source/Runtime/MovieScene/Public/EntitySystem/RelativePtr.h, строка 50 · function

```
void TRelativePtr::Reset(const void * BasePtr,const void * ThisPtr)
```

AST · строки 50–72

```
52 Объявляет — const uintptr_t Base = reinterpret_cast<uintptr_t>(BasePtr);
53 Объявляет — const uintptr_t This = reinterpret_cast<uintptr_t>(ThisPtr);
54 Если (This >= Base)
56   Объявляет — const uintptr_t OffsetPtr = This - Base;
57   Вызывает checkf(OffsetPtr >= 0 && OffsetPtr < std::numeric_limits<OffsetType>::max(), TEXT("Attempting to create a relative pointer outside the bounds of its capacity."))
59   Записывает в Offset значение static_cast<OffsetType>(OffsetPtr)
61 Иначе
61   Если (std::is_signed_v<OffsetType>)
63     Объявляет — const uintptr_t OffsetPtr = Base - This;
64     Вызывает checkf(OffsetPtr >= 0 && OffsetPtr < std::numeric_limits<OffsetType>::max(), TEXT("Attempting to create a relative pointer outside the bounds of its capacity."))
66     Записывает в Offset значение -static_cast<OffsetType>(OffsetPtr)
68   Иначе
70     Вызывает checkf(false, TEXT("Attempting to assign a negative offset to an unsigned relative pointer!!"))
```

<a id="sym-1473514"></a>

## FMovieSceneTrackInstanceInput::IsSameInput

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 53 · function

```
bool FMovieSceneTrackInstanceInput::IsSameInput(const FMovieSceneTrackInstanceInput & OtherInput) const
```

AST · строки 53–56

```
55 Возвращает Section == OtherInput.Section && InstanceHandle == OtherInput.InstanceHandle
```

<a id="sym-1473515"></a>

## operator ==

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 58 · function

```
bool operator ==(const FMovieSceneTrackInstanceInput & A,const FMovieSceneTrackInstanceInput & B)
```

AST · строки 58–61

```
60 Возвращает A.Section == B.Section && A.InstanceHandle == B.InstanceHandle && A.bInputHasBeenProcessed == B.bInputHasBeenProcessed
```

<a id="sym-1473516"></a>

## operator <

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 63 · function

```
bool operator <(const FMovieSceneTrackInstanceInput & A,const FMovieSceneTrackInstanceInput & B)
```

AST · строки 63–71

```
66 Если (A.Section == B.Section)
68   Возвращает A.InstanceHandle < B.InstanceHandle
70 Возвращает A.Section < B.Section
```

<a id="sym-1473517"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 73 · function

```
uint32 GetTypeHash(const FMovieSceneTrackInstanceInput & Input)
```

AST · строки 73–80

```
76 Объявляет — uint32 hash = 7211;
77 Записывает в hash значение (hash * 307) + GetTypeHash(Input.Section)
78 Записывает в hash значение (hash * 307) + GetTypeHash(Input.InstanceHandle)
79 Возвращает hash
```

<a id="sym-1473518"></a>

## FMovieSceneTrackInstanceInput::Serialize

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 83 · function

```
bool FMovieSceneTrackInstanceInput::Serialize(FArchive & Ar)
```

AST · строки 83–87

```
85 Операция — Ar << (UObject*&)Section << InstanceHandle.InstanceID << InstanceHandle.InstanceSerial << bInputHasBeenProcessed
86 Возвращает true
```

<a id="sym-1473519"></a>

## UMovieSceneTrackInstance::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 116 · prototype

```
void UMovieSceneTrackInstance::Initialize(UObject * InAnimatedObject,UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468579)

Комментарий исходника

```
Initialize this instance with the object to animate, and a linker

@param InAnimatedObject     (optional) The object that we should animate
@param InLinker             The entity system linker that owns this animator. Used for retrieving contexts and player information.
```

<a id="sym-1473520"></a>

## UMovieSceneTrackInstance::Animate

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 122 · prototype

```
void UMovieSceneTrackInstance::Animate()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468580)

Комментарий исходника

```
Run this animator for the current frame
```

<a id="sym-1473521"></a>

## UMovieSceneTrackInstance::UpdateInputs

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 128 · prototype

```
void UMovieSceneTrackInstance::UpdateInputs(TArray<FMovieSceneTrackInstanceInput> && InNewInputs)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468582)

Комментарий исходника

```
Update the inputs that contribute to this animator
```

<a id="sym-1473522"></a>

## UMovieSceneTrackInstance::Destroy

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 134 · prototype

```
void UMovieSceneTrackInstance::Destroy()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468581)

Комментарий исходника

```
Destroy this animator. The animator may still have inputs when it is destroyed.
```

<a id="sym-1473523"></a>

## UMovieSceneTrackInstance::GetAnimatedObject

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 143 · function

```
UObject * UMovieSceneTrackInstance::GetAnimatedObject() const
```

Возвращает результат WeakAnimatedObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает WeakAnimatedObject.Get()
```

<a id="sym-1473524"></a>

## UMovieSceneTrackInstance::GetLinker

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 152 · function

```
UMovieSceneEntitySystemLinker * UMovieSceneTrackInstance::GetLinker() const
```

AST · строки 152–155

```
154 Возвращает PrivateLinker
```

<a id="sym-1473525"></a>

## UMovieSceneTrackInstance::GetInputs

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 161 · function

```
TArrayView<const FMovieSceneTrackInstanceInput> UMovieSceneTrackInstance::GetInputs() const
```

AST · строки 161–164

```
163 Возвращает Inputs
```

<a id="sym-1473526"></a>

## UMovieSceneTrackInstance::GetWorld

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 166 · prototype

```
UWorld * UMovieSceneTrackInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468583)

<a id="sym-1473527"></a>

## UMovieSceneTrackInstance::ImplementsGetWorld

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 168 · function

```
bool UMovieSceneTrackInstance::ImplementsGetWorld() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–168

```
168 Возвращает true
```

<a id="sym-1473528"></a>

## UMovieSceneTrackInstance::OnInitialize

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 174 · function

```
void UMovieSceneTrackInstance::OnInitialize()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1473529"></a>

## UMovieSceneTrackInstance::OnAnimate

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 177 · function

```
void UMovieSceneTrackInstance::OnAnimate()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1473530"></a>

## UMovieSceneTrackInstance::OnBeginUpdateInputs

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 180 · function

```
void UMovieSceneTrackInstance::OnBeginUpdateInputs()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1473531"></a>

## UMovieSceneTrackInstance::OnInputAdded

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 183 · function

```
void UMovieSceneTrackInstance::OnInputAdded(const FMovieSceneTrackInstanceInput & InInput)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1473532"></a>

## UMovieSceneTrackInstance::OnInputRemoved

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 186 · function

```
void UMovieSceneTrackInstance::OnInputRemoved(const FMovieSceneTrackInstanceInput & InInput)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1473533"></a>

## UMovieSceneTrackInstance::OnEndUpdateInputs

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 189 · function

```
void UMovieSceneTrackInstance::OnEndUpdateInputs()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1473534"></a>

## UMovieSceneTrackInstance::OnDestroyed

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstance.h, строка 192 · function

```
void UMovieSceneTrackInstance::OnDestroyed()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1473535"></a>

## UMovieSceneTrackInstanceInstantiator::UMovieSceneTrackInstanceInstantiator

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 46 · prototype

```
UMovieSceneTrackInstanceInstantiator::UMovieSceneTrackInstanceInstantiator(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468586)

<a id="sym-1473536"></a>

## UMovieSceneTrackInstanceInstantiator::MakeOutput

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 48 · prototype

```
int32 UMovieSceneTrackInstanceInstantiator::MakeOutput(UObject * BoundObject,UClass * TrackInstanceClass)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468589)

<a id="sym-1473537"></a>

## UMovieSceneTrackInstanceInstantiator::FindOutput

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 50 · prototype

```
int32 UMovieSceneTrackInstanceInstantiator::FindOutput(UObject * BoundObject,UClass * TrackInstanceClass) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1473538"></a>

## UMovieSceneTrackInstanceInstantiator::GetTrackInstances

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 52 · function

```
const TSparseArray<FMovieSceneTrackInstanceEntry> & UMovieSceneTrackInstanceInstantiator::GetTrackInstances() const
```

Границы Ctags · строки 52–55

```
54 Возвращает TrackInstances
```

<a id="sym-1473539"></a>

## UMovieSceneTrackInstanceInstantiator::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 57 · prototype

```
void UMovieSceneTrackInstanceInstantiator::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468588)

<a id="sym-1473540"></a>

## UMovieSceneTrackInstanceInstantiator::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 61 · prototype

```
void UMovieSceneTrackInstanceInstantiator::OnLink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468590)

<a id="sym-1473541"></a>

## UMovieSceneTrackInstanceInstantiator::OnUnlink

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 62 · prototype

```
void UMovieSceneTrackInstanceInstantiator::OnUnlink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468591)

<a id="sym-1473542"></a>

## UMovieSceneTrackInstanceInstantiator::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 63 · prototype

```
void UMovieSceneTrackInstanceInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468596)

<a id="sym-1473543"></a>

## UMovieSceneTrackInstanceInstantiator::OnTagGarbage

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 65 · prototype

```
void UMovieSceneTrackInstanceInstantiator::OnTagGarbage()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468592)

<a id="sym-1473544"></a>

## UMovieSceneTrackInstanceInstantiator::OnCleanTaggedGarbage

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 66 · prototype

```
void UMovieSceneTrackInstanceInstantiator::OnCleanTaggedGarbage()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468594)

<a id="sym-1473545"></a>

## UMovieSceneTrackInstanceInstantiator::Serialize

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 68 · prototype

```
void UMovieSceneTrackInstanceInstantiator::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468587)

<a id="sym-1473546"></a>

## UMovieSceneTrackInstanceSystem::UMovieSceneTrackInstanceSystem

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 84 · prototype

```
UMovieSceneTrackInstanceSystem::UMovieSceneTrackInstanceSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468599)

<a id="sym-1473547"></a>

## UMovieSceneTrackInstanceSystem::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 88 · prototype

```
void UMovieSceneTrackInstanceSystem::OnLink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468600)

<a id="sym-1473548"></a>

## UMovieSceneTrackInstanceSystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 89 · prototype

```
void UMovieSceneTrackInstanceSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468601)

<a id="sym-1473549"></a>

## UMovieSceneTrackInstanceSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 90 · prototype

```
void UMovieSceneTrackInstanceSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468602)

<a id="sym-1473550"></a>

## UMovieSceneTrackInstanceSystem::EvaluateAllInstances

Source/Runtime/MovieScene/Public/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.h, строка 92 · prototype

```
void UMovieSceneTrackInstanceSystem::EvaluateAllInstances()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468604)

<a id="sym-1473551"></a>

## UE::MovieScene::BlendValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 80 · function

```
void UE::MovieScene::BlendValue(WorkingDataType & OutBlend,InType InValue,float Weight,EMovieSceneBlendType BlendType,TMovieSceneInitialValueStore<SourceDataType> & InitialValueStore)
```

Передаёт управление BlendValue с аргументами OutBlend, InValue, Weight, BlendType, INDEX_NONE, InitialValueStore. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает BlendValue(OutBlend, InValue, Weight, BlendType, INDEX_NONE, InitialValueStore)
```

<a id="sym-1473552"></a>

## UE::MovieScene::BlendValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 86 · function

```
void UE::MovieScene::BlendValue(WorkingDataType & OutBlend,InType InValue,float Weight,EMovieSceneBlendType BlendType,int32 BlendingOrder,TMovieSceneInitialValueStore<SourceDataType> & InitialValueStore)
```

AST · строки 86–89

```
87 Пустое тело функции.
```

<a id="sym-1473553"></a>

## TBlendableToken::TBlendableToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 104 · prototype

```
TBlendableToken::TBlendableToken()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473554"></a>

## TBlendableToken::TBlendableToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 108 · function

```
TBlendableToken::TBlendableToken(T && InValue,EMovieSceneBlendType InBlendType,float InWeight=1.f,int32 InBlendingOrder=INDEX_NONE)
```

AST · строки 108–114

```
109 Инициализирует — : Value(TData<typename TDecay<T>::Type>(Forward<T>(InValue))) , HierarchicalBias(0) , Weight(InWeight) , BlendType(InBlendType) , BlendingOrder(InBlendingOrder)
114 Пустое тело функции.
```

<a id="sym-1473555"></a>

## TBlendableToken::TBlendableToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 118 · function

```
TBlendableToken::TBlendableToken(T && InValue,const FMovieSceneEvaluationScope & InCurrentScope,const FMovieSceneContext & InContext,EMovieSceneBlendType InBlendType,float InWeight=1.f,int32 InBlendingOrder=INDEX_NONE)
```

AST · строки 118–127

```
120 Инициализирует — : Value(TData<typename TDecay<T>::Type>(Forward<T>(InValue))) , AnimatingScope(InCurrentScope) , HierarchicalBias(InContext.GetHierarchicalBias()) , Weight(InWeight) , BlendType(InBlendType) , BlendingOrder(InBlendingOrder)
127 Пустое тело функции.
```

<a id="sym-1473556"></a>

## TBlendableToken::TBlendableToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 130 · prototype

```
TBlendableToken::TBlendableToken(const TBlendableToken &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473557"></a>

## TBlendableToken::operator =

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 131 · prototype

```
TBlendableToken & TBlendableToken::operator =(const TBlendableToken &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1473558"></a>

## TBlendableToken::TBlendableToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 134 · prototype

```
TBlendableToken::TBlendableToken(TBlendableToken &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473559"></a>

## TBlendableToken::operator =

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 135 · prototype

```
TBlendableToken & TBlendableToken::operator =(TBlendableToken &&)
```

Явное объявление · строки 135–135

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473560"></a>

## TBlendableToken::AddTo

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 142 · function

```
void TBlendableToken::AddTo(WorkingDataType & CumulativeBlend,TMovieSceneInitialValueStore<DataType> & InitialValueStore) const
```

AST · строки 142–146

```
144 Вызывает check(Value.IsValid())
145 Вызывает Value->AddTo(CumulativeBlend, Weight, BlendType, BlendingOrder, InitialValueStore)
```

<a id="sym-1473561"></a>

## TBlendableToken::operator <

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 148 · function

```
bool TBlendableToken::operator <(const TBlendableToken & RHS) const
```

Результат определяет оператор < для левого операнда BlendingOrder и правого операнда RHS.BlendingOrder.

AST · строки 148–151

```
150 Возвращает BlendingOrder < RHS.BlendingOrder
```

<a id="sym-1473562"></a>

## TBlendableToken::IData::~IData

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 157 · prototype

```
TBlendableToken::IData::~IData()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473563"></a>

## TBlendableToken::IData::AddTo

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 158 · prototype

```
void TBlendableToken::IData::AddTo(WorkingDataType & CumulativeBlend,float Weight,EMovieSceneBlendType BlendType,int32 BlendingOrder,TMovieSceneInitialValueStore<DataType> & InitialValueStore) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473564"></a>

## TBlendableToken::TData::TData

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 165 · function

```
TBlendableToken::TData::TData(T In)
```

AST · строки 165–165

```
165 Инициализирует — : Data(MoveTemp(In))
165 Пустое тело функции.
```

<a id="sym-1473565"></a>

## TBlendableToken::TData::AddTo

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableToken.h, строка 167 · function

```
void TBlendableToken::TData::AddTo(WorkingDataType & CumulativeBlend,float InWeight,EMovieSceneBlendType InBlendType,int32 InBlendingOrder,TMovieSceneInitialValueStore<DataType> & InitialValueStore) const
```

AST · строки 167–179

```
170 Объявляет — using UE::MovieScene::BlendValue;
171 Если (InBlendingOrder == INDEX_NONE)
173   Вызывает BlendValue(CumulativeBlend, Data, InWeight, InBlendType, InitialValueStore)
175 Иначе
177   Вызывает BlendValue(CumulativeBlend, Data, InWeight, InBlendType, InBlendingOrder, InitialValueStore)
```

<a id="sym-1473566"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 25 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 25–30

```
28 Операция — static_assert(std::is_same_v<T, void>, "GetBlendingDataType must be specialized for a type in order to use it with an accumulator.");
29 Возвращает FMovieSceneAnimTypeID::Unique()
```

<a id="sym-1473567"></a>

## IBlendableTokenStack::IBlendableTokenStack

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 42 · function

```
IBlendableTokenStack::IBlendableTokenStack(FMovieSceneAnimTypeID InDataTypeID)
```

AST · строки 42–42

```
42 Инициализирует — : DataTypeID(InDataTypeID)
42 Пустое тело функции.
```

<a id="sym-1473568"></a>

## IBlendableTokenStack::~IBlendableTokenStack

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 49 · prototype

```
IBlendableTokenStack::~IBlendableTokenStack()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473569"></a>

## IBlendableTokenStack::ComputeAndActuate

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 61 · prototype

```
void IBlendableTokenStack::ComputeAndActuate(UObject * InObject,FMovieSceneBlendingAccumulator & Accumulator,FMovieSceneBlendingActuatorID ActuatorTypeID,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473570"></a>

## IBlendableTokenStack::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 72 · prototype

```
void IBlendableTokenStack::Interrogate(UObject * AnimatedObject,FMovieSceneInterrogationData & InterrogationData,FMovieSceneBlendingAccumulator & Accumulator,FMovieSceneBlendingActuatorID ActuatorTypeID,const FMovieSceneContext & Context)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473571"></a>

## TBlendableTokenStack::TBlendableTokenStack

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 90 · function

```
TBlendableTokenStack::TBlendableTokenStack()
```

AST · строки 90–90

```
90 Инициализирует — : IBlendableTokenStack(GetBlendingDataType<DataType>()), CurrentBias(TNumericLimits<int32>::Lowest())
90 Пустое тело функции.
```

<a id="sym-1473572"></a>

## TBlendableTokenStack::AddToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 97 · function

```
void TBlendableTokenStack::AddToken(const TBlendableToken<DataType> * TokenToAdd)
```

AST · строки 97–112

```
99 Вызывает check(TokenToAdd)
101 Если (TokenToAdd->HierarchicalBias > CurrentBias)
103   Вызывает Tokens.Reset()
104   Записывает в CurrentBias значение TokenToAdd->HierarchicalBias
107 Если (TokenToAdd->HierarchicalBias == CurrentBias)
110   Вызывает Tokens.Add(TokenToAdd)
```

<a id="sym-1473573"></a>

## TBlendableTokenStack::ComputeAndActuate

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 126 · prototype

```
void TBlendableTokenStack::ComputeAndActuate(UObject * InObject,FMovieSceneBlendingAccumulator & Accumulator,FMovieSceneBlendingActuatorID InActuatorType,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1474.md#sym-1473636)

Комментарий исходника

```
Implemented by typed stacks to compute the final blended value for its data, and apply that result to the specified object

@param InObject			The object to apply the result to. Nullptr for root track data.
@param Accumulator 		The accumulator that was used to gather and consolidate the blendable tokens
@param ActuatorTypeID	A unique identifier to the actuator that should be used to apply the result to the object
@param Context			Root-level movie scene evaluation context for the current frame
@param PersistentData	Persistent data store for the evaluation
@param Player			The player that is responsible for playing back the sequence
```

<a id="sym-1473574"></a>

## TBlendableTokenStack::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 137 · prototype

```
void TBlendableTokenStack::Interrogate(UObject * AnimatedObject,FMovieSceneInterrogationData & InterrogationData,FMovieSceneBlendingAccumulator & Accumulator,FMovieSceneBlendingActuatorID ActuatorTypeID,const FMovieSceneContext & Context)
```

[Разбор связанной реализации](symbols-1474.md#sym-1473637)

Комментарий исходника

```
Implemented by typed stacks to interrogate the final blended value for its data.

@param AnimatedObject	The object that the value should be interrogated for
@param InterrogationData The interrogation data to populate
@param Accumulator		The accumulator that was used to gather and consolidate the blendable tokens
@param ActuatorTypeID	A unique identifier to the actuator that should be used to apply the result to the object
@param Context			Root-level movie scene evaluation context for the current frame
```

<a id="sym-1473575"></a>

## TBlendableTokenStack::SavePreAnimatedStateForAllEntities

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 146 · function

```
void TBlendableTokenStack::SavePreAnimatedStateForAllEntities(IMovieScenePlayer & Player,T &&...Args) const
```

Передаёт управление SavePreAnimatedStateImpl с аргументами Player, EMovieSceneCompletionMode::RestoreState, Args.... Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает SavePreAnimatedStateImpl(Player, EMovieSceneCompletionMode::RestoreState, Args...)
```

<a id="sym-1473576"></a>

## TBlendableTokenStack::SavePreAnimatedState

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 158 · function

```
void TBlendableTokenStack::SavePreAnimatedState(IMovieScenePlayer & Player,T &&...Args) const
```

AST · строки 158–161

```
160 Вызывает SavePreAnimatedStateImpl(Player, TOptional<EMovieSceneCompletionMode>(), Args...)
```

<a id="sym-1473577"></a>

## TBlendableTokenStack::SavePreAnimatedStateImpl

Source/Runtime/MovieScene/Public/Evaluation/Blending/BlendableTokenStack.h, строка 166 · function

```
void TBlendableTokenStack::SavePreAnimatedStateImpl(IMovieScenePlayer & Player,TOptional<EMovieSceneCompletionMode> CompletionModeOverride,T &&...Args) const
```

AST · строки 166–184

```
168 Объявляет — bool bSavedState = false;
169 Перебор — for (const TBlendableToken<DataType>* Token : Tokens)
171   Если (CompletionModeOverride.Get(Token->AnimatingScope.CompletionMode) == EMovieSceneCompletionMode::RestoreState)
173     Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(&Player.PreAnimatedState, Token->AnimatingScope.Key, true);
174     Вызывает Player.SavePreAnimatedState(Forward<T>(Args)...)
175     Записывает в bSavedState значение true
180 Если (!bSavedState)
182   Вызывает Player.SavePreAnimatedState(Forward<T>(Args)...)
```

<a id="sym-1473578"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 37 · function

```
uint32 GetTypeHash(const FMovieSceneBlendingKey & InKey)
```

AST · строки 37–40

```
39 Возвращает GetTypeHash(InKey.ObjectPtr) ^ GetTypeHash(InKey.ActuatorType)
```

<a id="sym-1473579"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 42 · function

```
bool operator ==(const FMovieSceneBlendingKey & A,const FMovieSceneBlendingKey & B)
```

AST · строки 42–45

```
44 Возвращает A.ObjectPtr == B.ObjectPtr && A.ActuatorType == B.ActuatorType
```

<a id="sym-1473580"></a>

## FMovieSceneAccumulatedBlendState::FMovieSceneAccumulatedBlendState

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 54 · prototype

```
FMovieSceneAccumulatedBlendState::FMovieSceneAccumulatedBlendState()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473581"></a>

## FMovieSceneAccumulatedBlendState::FMovieSceneAccumulatedBlendState

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 56 · prototype

```
FMovieSceneAccumulatedBlendState::FMovieSceneAccumulatedBlendState(const FMovieSceneAccumulatedBlendState &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473582"></a>

## FMovieSceneAccumulatedBlendState::operator =

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 57 · prototype

```
FMovieSceneAccumulatedBlendState & FMovieSceneAccumulatedBlendState::operator =(const FMovieSceneAccumulatedBlendState &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1473583"></a>

## FMovieSceneAccumulatedBlendState::FMovieSceneAccumulatedBlendState

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 59 · prototype

```
FMovieSceneAccumulatedBlendState::FMovieSceneAccumulatedBlendState(FMovieSceneAccumulatedBlendState &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473584"></a>

## FMovieSceneAccumulatedBlendState::operator =

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 60 · prototype

```
FMovieSceneAccumulatedBlendState & FMovieSceneAccumulatedBlendState::operator =(FMovieSceneAccumulatedBlendState &&)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473585"></a>

## FMovieSceneAccumulatedBlendState::Add

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 70 · function

```
void FMovieSceneAccumulatedBlendState::Add(FMovieSceneBlendingActuatorID InActuatorType,TBlendableToken<DataType> && InToken)
```

AST · строки 70–73

```
72 Вызывает TokensToBlend.Emplace(TTokenEntry<DataType>(InActuatorType, MoveTemp(InToken)))
```

<a id="sym-1473586"></a>

## FMovieSceneAccumulatedBlendState::Consolidate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 82 · prototype

```
void FMovieSceneAccumulatedBlendState::Consolidate(TMap<FMovieSceneBlendingKey,FActuatorTokenStackPtr> & InOutBlendState,FMovieSceneEvaluationOperand InOperand,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468605)

Комментарий исходника

```
Consolidate all tokens currently accumulated into the specified container by resolving the specified operand. Used for runtime evaluation.

@param InOutBlendState 	Map from object to a map of token stacks to populate. One FActuatorTokenStackPtr per actuator type ID.
@param InOperand			The operand that is being animated
@param Player			The movie scene player that is currently being animated
```

<a id="sym-1473587"></a>

## FMovieSceneAccumulatedBlendState::Consolidate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 89 · prototype

```
void FMovieSceneAccumulatedBlendState::Consolidate(TMap<FMovieSceneBlendingKey,FActuatorTokenStackPtr> & InOutBlendState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468606)

Комментарий исходника

```
Consolidate all tokens currently accumulated into the specified container. Used for offline interrogation.

@param InOutBlendState 	Map of token stacks to populate. One FActuatorTokenStackPtr per actuator type ID.
```

<a id="sym-1473588"></a>

## FMovieSceneAccumulatedBlendState::Reset

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 94 · function

```
void FMovieSceneAccumulatedBlendState::Reset()
```

Передаёт управление TokensToBlend.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает TokensToBlend.Reset()
```

<a id="sym-1473589"></a>

## FMovieSceneAccumulatedBlendState::FTokenEntry::~FTokenEntry

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 104 · prototype

```
FMovieSceneAccumulatedBlendState::FTokenEntry::~FTokenEntry()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473590"></a>

## FMovieSceneAccumulatedBlendState::FTokenEntry::Consolidate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 110 · prototype

```
void FMovieSceneAccumulatedBlendState::FTokenEntry::Consolidate(FActuatorTokenStackPtr & OutStack)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473591"></a>

## FMovieSceneAccumulatedBlendState::FTokenEntry::GetActuatorID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 112 · function

```
FMovieSceneBlendingActuatorID FMovieSceneAccumulatedBlendState::FTokenEntry::GetActuatorID() const
```

AST · строки 112–115

```
114 Возвращает ActuatorTypeID
```

<a id="sym-1473592"></a>

## FMovieSceneAccumulatedBlendState::FTokenEntry::GetDataTypeID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 120 · function

```
FMovieSceneAnimTypeID FMovieSceneAccumulatedBlendState::FTokenEntry::GetDataTypeID() const
```

AST · строки 120–123

```
122 Возвращает DataTypeID
```

<a id="sym-1473593"></a>

## FMovieSceneAccumulatedBlendState::FTokenEntry::FTokenEntry

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 131 · function

```
FMovieSceneAccumulatedBlendState::FTokenEntry::FTokenEntry(FMovieSceneBlendingActuatorID InActuatorTypeID,FMovieSceneAnimTypeID InDataTypeID)
```

AST · строки 131–133

```
132 Инициализирует — : ActuatorTypeID(InActuatorTypeID), DataTypeID(InDataTypeID)
133 Пустое тело функции.
```

<a id="sym-1473594"></a>

## FMovieSceneAccumulatedBlendState::TTokenEntry::TTokenEntry

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 144 · function

```
FMovieSceneAccumulatedBlendState::TTokenEntry::TTokenEntry(FMovieSceneBlendingActuatorID InActuatorTypeID,TBlendableToken<DataType> && InToken)
```

AST · строки 144–147

```
145 Инициализирует — : FTokenEntry(InActuatorTypeID, GetBlendingDataType<DataType>()) , Token(MoveTemp(InToken))
147 Пустое тело функции.
```

<a id="sym-1473595"></a>

## FMovieSceneAccumulatedBlendState::TTokenEntry::Consolidate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneAccumulatedBlendState.h, строка 153 · function

```
void FMovieSceneAccumulatedBlendState::TTokenEntry::Consolidate(FActuatorTokenStackPtr & OutStack)
```

AST · строки 153–184

```
156 Если (!OutStack.IsValid())
158   Записывает в OutStack значение TBlendableTokenStack<DataType>()
176 Если (ensureMsgf(OutStack->DataTypeID == DataTypeID, TEXT("Data type mismatch between actuators of the same ID")))
179   Объявляет — TBlendableTokenStack<DataType>& TypedStack = static_cast<TBlendableTokenStack<DataType>&>(OutStack.GetValue());
182   Вызывает TypedStack.AddToken(&Token)
```

<a id="sym-1473596"></a>

## FOptionalMovieSceneBlendType::FOptionalMovieSceneBlendType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 43 · function

```
FOptionalMovieSceneBlendType::FOptionalMovieSceneBlendType()
```

AST · строки 43–46

```
44 Инициализирует — : BlendType(EMovieSceneBlendType::Absolute) , bIsValid(false)
46 Пустое тело функции.
```

<a id="sym-1473597"></a>

## FOptionalMovieSceneBlendType::FOptionalMovieSceneBlendType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 48 · function

```
FOptionalMovieSceneBlendType::FOptionalMovieSceneBlendType(EMovieSceneBlendType InBlendType)
```

AST · строки 48–51

```
49 Инициализирует — : BlendType(InBlendType) , bIsValid(true)
51 Пустое тело функции.
```

<a id="sym-1473598"></a>

## FOptionalMovieSceneBlendType::operator =

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 56 · function

```
FOptionalMovieSceneBlendType & FOptionalMovieSceneBlendType::operator =(EMovieSceneBlendType InBlendType)
```

Границы Ctags · строки 56–61

```
58 Записывает в bIsValid значение true
59 Записывает в BlendType значение InBlendType
60 Возвращает *this
```

<a id="sym-1473599"></a>

## FOptionalMovieSceneBlendType::IsValid

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 66 · function

```
bool FOptionalMovieSceneBlendType::IsValid() const
```

AST · строки 66–69

```
68 Возвращает bIsValid
```

<a id="sym-1473600"></a>

## FOptionalMovieSceneBlendType::Get

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 74 · function

```
EMovieSceneBlendType FOptionalMovieSceneBlendType::Get() const
```

AST · строки 74–78

```
76 Вызывает check(bIsValid)
77 Возвращает BlendType
```

<a id="sym-1473601"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 80 · function

```
bool operator ==(FOptionalMovieSceneBlendType A,EMovieSceneBlendType B)
```

AST · строки 80–83

```
82 Возвращает A.IsValid() && A.BlendType == B
```

<a id="sym-1473602"></a>

## FMovieSceneBlendTypeField::FMovieSceneBlendTypeField

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 100 · prototype

```
FMovieSceneBlendTypeField::FMovieSceneBlendTypeField()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468607)

Комментарий исходника

```
Constructor
```

<a id="sym-1473603"></a>

## FMovieSceneBlendTypeField::All

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 105 · prototype

```
FMovieSceneBlendTypeField FMovieSceneBlendTypeField::All()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468608)

Комментарий исходника

```
Retrieve a bit field representing all blend types
```

<a id="sym-1473604"></a>

## FMovieSceneBlendTypeField::None

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 110 · prototype

```
FMovieSceneBlendTypeField FMovieSceneBlendTypeField::None()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468609)

Комментарий исходника

```
Retrieve a bit field representing No blend types
```

<a id="sym-1473605"></a>

## FMovieSceneBlendTypeField::Add

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 115 · function

```
void FMovieSceneBlendTypeField::Add(E...Types)
```

AST · строки 115–115

```
115 Перебор — for (EMovieSceneBlendType BlendType : {Types...})
115   Вызывает Add(BlendType)
```

<a id="sym-1473606"></a>

## FMovieSceneBlendTypeField::Remove

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 116 · function

```
void FMovieSceneBlendTypeField::Remove(E...Types)
```

AST · строки 116–116

```
116 Перебор — for (EMovieSceneBlendType BlendType : {Types...})
116   Вызывает Remove(BlendType)
```

<a id="sym-1473607"></a>

## FMovieSceneBlendTypeField::Add

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 121 · prototype

```
void FMovieSceneBlendTypeField::Add(EMovieSceneBlendType Type)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468610)

Комментарий исходника

```
Add the specified blend type to this field
```

<a id="sym-1473608"></a>

## FMovieSceneBlendTypeField::Add

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 122 · prototype

```
void FMovieSceneBlendTypeField::Add(FMovieSceneBlendTypeField Field)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468611)

<a id="sym-1473609"></a>

## FMovieSceneBlendTypeField::Remove

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 127 · prototype

```
void FMovieSceneBlendTypeField::Remove(EMovieSceneBlendType Type)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468612)

Комментарий исходника

```
Remove the specified blend type from this field
```

<a id="sym-1473610"></a>

## FMovieSceneBlendTypeField::Remove

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 128 · prototype

```
void FMovieSceneBlendTypeField::Remove(FMovieSceneBlendTypeField Field)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468613)

<a id="sym-1473611"></a>

## FMovieSceneBlendTypeField::Invert

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 133 · prototype

```
FMovieSceneBlendTypeField FMovieSceneBlendTypeField::Invert() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468614)

Комментарий исходника

```
Invert this type field
```

<a id="sym-1473612"></a>

## FMovieSceneBlendTypeField::Contains

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 138 · prototype

```
bool FMovieSceneBlendTypeField::Contains(EMovieSceneBlendType InBlendType) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468615)

Комментарий исходника

```
Check whether this field contains the specified blend type
```

<a id="sym-1473613"></a>

## FMovieSceneBlendTypeField::Num

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 143 · prototype

```
int32 FMovieSceneBlendTypeField::Num() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468616)

Комментарий исходника

```
Count how many blend types are contained within this field
```

<a id="sym-1473614"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 145 · function

```
bool operator ==(const FMovieSceneBlendTypeField & A,const FMovieSceneBlendTypeField & B)
```

Результат определяет оператор == для левого операнда A.BlendTypeField и правого операнда B.BlendTypeField.

AST · строки 145–148

```
147 Возвращает A.BlendTypeField == B.BlendTypeField
```

<a id="sym-1473615"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 150 · function

```
bool operator !=(const FMovieSceneBlendTypeField & A,const FMovieSceneBlendTypeField & B)
```

Результат определяет оператор != для левого операнда A.BlendTypeField и правого операнда B.BlendTypeField.

AST · строки 150–153

```
152 Возвращает A.BlendTypeField != B.BlendTypeField
```

<a id="sym-1473616"></a>

## FMovieSceneBlendTypeField::FMovieSceneBlendTypeField

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 159 · function

```
FMovieSceneBlendTypeField::FMovieSceneBlendTypeField(EMovieSceneBlendType InBlendTypeField)
```

AST · строки 159–159

```
159 Инициализирует — : BlendTypeField(InBlendTypeField)
159 Пустое тело функции.
```

<a id="sym-1473617"></a>

## FMovieSceneBlendTypeFieldIterator::Begin

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 168 · prototype

```
FMovieSceneBlendTypeFieldIterator FMovieSceneBlendTypeFieldIterator::Begin(FMovieSceneBlendTypeField InField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1473618"></a>

## FMovieSceneBlendTypeFieldIterator::End

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 169 · prototype

```
FMovieSceneBlendTypeFieldIterator FMovieSceneBlendTypeFieldIterator::End(FMovieSceneBlendTypeField InField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1473619"></a>

## FMovieSceneBlendTypeFieldIterator::operator bool

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 171 · function

```
FMovieSceneBlendTypeFieldIterator::operator bool() const
```

Границы Ctags · строки 171–171

```
171 Возвращает Offset >= 0 && Offset <= MaxValidOffset()
```

<a id="sym-1473620"></a>

## FMovieSceneBlendTypeFieldIterator::operator !

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 172 · function

```
bool FMovieSceneBlendTypeFieldIterator::operator !() const
```

AST · строки 172–172

```
172 Возвращает Offset < 0 || Offset > MaxValidOffset()
```

<a id="sym-1473621"></a>

## FMovieSceneBlendTypeFieldIterator::operator ++

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 173 · function

```
void FMovieSceneBlendTypeFieldIterator::operator ++()
```

Передаёт управление IterateToNext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает IterateToNext()
```

<a id="sym-1473622"></a>

## FMovieSceneBlendTypeFieldIterator::operator ==

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 174 · function

```
bool FMovieSceneBlendTypeFieldIterator::operator ==(const FMovieSceneBlendTypeFieldIterator & RHS) const
```

AST · строки 174–174

```
174 Возвращает Field == RHS.Field && Offset == RHS.Offset
```

<a id="sym-1473623"></a>

## FMovieSceneBlendTypeFieldIterator::operator !=

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 175 · function

```
bool FMovieSceneBlendTypeFieldIterator::operator !=(const FMovieSceneBlendTypeFieldIterator & RHS) const
```

AST · строки 175–175

```
175 Возвращает Field != RHS.Field || Offset != RHS.Offset
```

<a id="sym-1473624"></a>

## FMovieSceneBlendTypeFieldIterator::operator *

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 177 · prototype

```
EMovieSceneBlendType FMovieSceneBlendTypeFieldIterator::operator *()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468618)

<a id="sym-1473625"></a>

## FMovieSceneBlendTypeFieldIterator::IterateToNext

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 183 · prototype

```
void FMovieSceneBlendTypeFieldIterator::IterateToNext()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468617)

<a id="sym-1473626"></a>

## FMovieSceneBlendTypeFieldIterator::MaxValidOffset

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendType.h, строка 185 · function

```
int8 FMovieSceneBlendTypeFieldIterator::MaxValidOffset()
```

AST · строки 185–185

```
185 Возвращает (int8)(StaticEnum<EMovieSceneBlendType>()->NumEnums() - 2)
```

<a id="sym-1473627"></a>

## FMovieSceneBlendingAccumulator::BlendToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 38 · function

```
void FMovieSceneBlendingAccumulator::BlendToken(FMovieSceneBlendingActuatorID InActuatorTypeID,const FMovieSceneEvaluationScope & InScope,const FMovieSceneContext & InContext,TBlendableToken<ActuatorDataType> && InToken)
```

AST · строки 38–45

```
40 Вызывает check(FindActuator<ActuatorDataType>(InActuatorTypeID))
42 Записывает в InToken.AnimatingScope значение InScope
43 Записывает в InToken.HierarchicalBias значение InContext.GetHierarchicalBias()
44 Вызывает UnboundBlendState.Add(InActuatorTypeID, MoveTemp(InToken))
```

<a id="sym-1473628"></a>

## FMovieSceneBlendingAccumulator::BlendToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 47 · function

```
void FMovieSceneBlendingAccumulator::BlendToken(FMovieSceneBlendingActuatorID InActuatorTypeID,const FMovieSceneEvaluationScope & InScope,const FMovieSceneContext & InContext,ActuatorDataType && InInputValue,EMovieSceneBlendType InBlendType,float InWeight=1.f,int32 InBlendingPriority=INDEX_NONE)
```

AST · строки 47–51

```
49 Вызывает check(FindActuator<ActuatorDataType>(InActuatorTypeID))
50 Вызывает UnboundBlendState.Add(InActuatorTypeID, TBlendableToken<ActuatorDataType>(Forward<ActuatorDataType>(InInputValue), InScope, InContext, InBlendType, InWeight, InBlendingPriority))
```

<a id="sym-1473629"></a>

## FMovieSceneBlendingAccumulator::BlendToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 64 · function

```
void FMovieSceneBlendingAccumulator::BlendToken(const FMovieSceneEvaluationOperand & InOperand,FMovieSceneBlendingActuatorID InActuatorTypeID,const FMovieSceneEvaluationScope & InScope,const FMovieSceneContext & InContext,TBlendableToken<ActuatorDataType> && InToken)
```

AST · строки 64–70

```
66 Вызывает check(FindActuator<ActuatorDataType>(InActuatorTypeID))
67 Записывает в InToken.AnimatingScope значение InScope
68 Записывает в InToken.HierarchicalBias значение InContext.GetHierarchicalBias()
69 Вызывает OperandToBlendState.FindOrAdd(InOperand).Add(InActuatorTypeID, MoveTemp(InToken))
```

<a id="sym-1473630"></a>

## FMovieSceneBlendingAccumulator::BlendToken

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 72 · function

```
void FMovieSceneBlendingAccumulator::BlendToken(const FMovieSceneEvaluationOperand & InOperand,FMovieSceneBlendingActuatorID InActuatorTypeID,const FMovieSceneEvaluationScope & InScope,const FMovieSceneContext & InContext,ActuatorDataType && InInputValue,EMovieSceneBlendType InBlendType,float InWeight=1.f,int32 InBlendingPriority=INDEX_NONE)
```

AST · строки 72–76

```
74 Вызывает check(FindActuator<ActuatorDataType>(InActuatorTypeID))
75 Вызывает OperandToBlendState.FindOrAdd(InOperand).Add(InScope, InActuatorTypeID, TBlendableToken<ActuatorDataType>(Forward<ActuatorDataType>(InInputValue), InScope, InContext, InBlendType, InWeight, InBlendingPriority))
```

<a id="sym-1473631"></a>

## FMovieSceneBlendingAccumulator::FindActuator

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 85 · function

```
TMovieSceneBlendingActuator<DataType> * FMovieSceneBlendingAccumulator::FindActuator(FMovieSceneBlendingActuatorID InActuatorTypeID) const
```

AST · строки 85–97

```
87 Объявляет — const TSharedRef<IMovieSceneBlendingActuator>* Actuator = Actuators.Find(InActuatorTypeID);
88 Если (Actuator)
90   Если ((*Actuator)->GetDataTypeID() == GetBlendingDataType<DataType>())
92     Возвращает &static_cast<TMovieSceneBlendingActuator<DataType>&>(Actuator->Get())
96 Возвращает nullptr
```

<a id="sym-1473632"></a>

## FMovieSceneBlendingAccumulator::DefineActuator

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 105 · function

```
void FMovieSceneBlendingAccumulator::DefineActuator(FMovieSceneBlendingActuatorID InActuatorTypeID,TSharedRef<IMovieSceneBlendingActuator> InActuator)
```

Передаёт управление Actuators.Add с аргументами InActuatorTypeID, InActuator. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Actuators.Add(InActuatorTypeID, InActuator)
```

<a id="sym-1473633"></a>

## FMovieSceneBlendingAccumulator::Apply

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 113 · prototype

```
void FMovieSceneBlendingAccumulator::Apply(const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468622)

Комментарий исходника

```
Apply all currently accumulated blends
```

<a id="sym-1473634"></a>

## FMovieSceneBlendingAccumulator::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.h, строка 118 · prototype

```
void FMovieSceneBlendingAccumulator::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & InterrogationData,UObject * AnimatedObject)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468623)

Комментарий исходника

```
Interrogate the final blended result when applied to the specified object
```

<a id="sym-1473635"></a>

## GetInitialValueTypeID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.inl, строка 5 · prototype

```
FMovieSceneAnimTypeID GetInitialValueTypeID()
```

Реализация для этой записи пока не установлена.

<a id="sym-1473636"></a>

## TBlendableTokenStack::ComputeAndActuate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.inl, строка 9 · function

```
void TBlendableTokenStack::ComputeAndActuate(UObject * InObject,FMovieSceneBlendingAccumulator & Accumulator,FMovieSceneBlendingActuatorID InActuatorType,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 9–41

```
11 Объявляет — TMovieSceneBlendingActuator<DataType>* Actuator = Accumulator.FindActuator<DataType>(InActuatorType);
12 Если (!ensure(Actuator))
14   Завершает вызов без значения
17 Объявляет — TMovieSceneInitialValueStore<DataType> InitialValues(*Actuator, *this, InObject, &Player);
19 Объявляет — typename TBlendableTokenTraits<DataType>::WorkingDataType WorkingTotal{};
20 Вызывает Tokens.Sort()
21 Перебор — for (const TBlendableToken<DataType>* Token : Tokens)
23   Вызывает Token->AddTo(WorkingTotal, InitialValues)
26 Объявляет — DataType FinalResult = WorkingTotal.Resolve(InitialValues);
27 Вызывает Actuator->Actuate(InObject, FinalResult, *this, Context, PersistentData, Player)
29 Если (Actuator->HasInitialValue(InObject))
31   Объявляет — FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Combine(Actuator->GetActuatorID(), GetInitialValueTypeID());
32   Если (InObject)
34     Вызывает SavePreAnimatedStateForAllEntities(Player, *InObject, TypeID, FMovieSceneRemoveInitialValueTokenProducer(Actuator->AsShared()))
36   Иначе
38     Вызывает SavePreAnimatedStateForAllEntities(Player, TypeID, FMovieSceneRemoveInitialGlobalValueTokenProducer(Actuator->AsShared()))
```

<a id="sym-1473637"></a>

## TBlendableTokenStack::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingAccumulator.inl, строка 45 · function

```
void TBlendableTokenStack::Interrogate(UObject * AnimatedObject,FMovieSceneInterrogationData & InterrogationData,FMovieSceneBlendingAccumulator & Accumulator,FMovieSceneBlendingActuatorID InActuatorType,const FMovieSceneContext & Context)
```

AST · строки 45–63

```
47 Объявляет — TMovieSceneBlendingActuator<DataType>* Actuator = Accumulator.FindActuator<DataType>(InActuatorType);
48 Если (!ensure(Actuator))
50   Завершает вызов без значения
53 Объявляет — TMovieSceneInitialValueStore<DataType> InitialValues(*Actuator, *this, AnimatedObject, nullptr);
55 Объявляет — typename TBlendableTokenTraits<DataType>::WorkingDataType WorkingTotal{};
56 Перебор — for (const TBlendableToken<DataType>* Token : Tokens)
58   Вызывает Token->AddTo(WorkingTotal, InitialValues)
61 Объявляет — DataType FinalResult = WorkingTotal.Resolve(InitialValues);
62 Вызывает Actuator->Actuate(InterrogationData, FinalResult, *this, Context)
```

<a id="sym-1473638"></a>

## IMovieSceneBlendingActuator::~IMovieSceneBlendingActuator

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 21 · prototype

```
IMovieSceneBlendingActuator::~IMovieSceneBlendingActuator()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473639"></a>

## IMovieSceneBlendingActuator::GetDataTypeID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 26 · prototype

```
FMovieSceneAnimTypeID IMovieSceneBlendingActuator::GetDataTypeID() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473640"></a>

## IMovieSceneBlendingActuator::RemoveInitialValueForObject

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 32 · prototype

```
void IMovieSceneBlendingActuator::RemoveInitialValueForObject(FObjectKey InObject)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473641"></a>

## TMovieSceneBlendingActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 53 · prototype

```
void TMovieSceneBlendingActuator::Actuate(UObject * InObject,typename TCallTraits<DataType>::ParamType InValue,const TBlendableTokenStack<DataType> & OriginalStack,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473642"></a>

## TMovieSceneBlendingActuator::Actuate

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 63 · function

```
void TMovieSceneBlendingActuator::Actuate(FMovieSceneInterrogationData & InterrogationData,typename TCallTraits<DataType>::ParamType InValue,const TBlendableTokenStack<DataType> & OriginalStack,const FMovieSceneContext & Context) const
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1473643"></a>

## TMovieSceneBlendingActuator::RetrieveCurrentValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 72 · prototype

```
DataType TMovieSceneBlendingActuator::RetrieveCurrentValue(UObject * InObject,IMovieScenePlayer * Player) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473644"></a>

## TMovieSceneBlendingActuator::RemoveInitialValueForObject

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 78 · function

```
void TMovieSceneBlendingActuator::RemoveInitialValueForObject(FObjectKey ObjectToRemove)
```

AST · строки 78–81

```
80 Вызывает InitialValues.RemoveAll([=](const FInitialValue& In) { return In.Object == ObjectToRemove; })
```

<a id="sym-1473645"></a>

## TMovieSceneBlendingActuator::RemoveInitialValueForObject::__anonaa09c7860102

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 80 · function

```
TMovieSceneBlendingActuator::RemoveInitialValueForObject::__anonaa09c7860102(const FInitialValue& In)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [=]
80 Возвращает In.Object == ObjectToRemove
```

<a id="sym-1473646"></a>

## TMovieSceneBlendingActuator::GetActuatorID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 86 · function

```
FMovieSceneBlendingActuatorID TMovieSceneBlendingActuator::GetActuatorID() const
```

AST · строки 86–89

```
88 Возвращает ActuatorID
```

<a id="sym-1473647"></a>

## TMovieSceneBlendingActuator::HasInitialValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 94 · function

```
bool TMovieSceneBlendingActuator::HasInitialValue(FObjectKey InObject) const
```

AST · строки 94–104

```
96 Перебор — for (const auto& InitialValue : InitialValues)
98   Если (InitialValue.Object == InObject)
100     Возвращает true
103 Возвращает false
```

<a id="sym-1473648"></a>

## TMovieSceneBlendingActuator::TMovieSceneBlendingActuator

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 109 · function

```
TMovieSceneBlendingActuator::TMovieSceneBlendingActuator(FMovieSceneBlendingActuatorID InActuatorID)
```

AST · строки 109–111

```
110 Инициализирует — : ActuatorID(InActuatorID)
111 Пустое тело функции.
```

<a id="sym-1473649"></a>

## TMovieSceneBlendingActuator::GetDataTypeID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 118 · function

```
FMovieSceneAnimTypeID TMovieSceneBlendingActuator::GetDataTypeID() const
```

AST · строки 118–121

```
120 Возвращает GetBlendingDataType<DataType>()
```

<a id="sym-1473650"></a>

## TMovieSceneBlendingActuator::FInitialValue::FInitialValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuator.h, строка 127 · function

```
TMovieSceneBlendingActuator::FInitialValue::FInitialValue(FObjectKey InObject,const DataType & InValue)
```

AST · строки 127–127

```
127 Инициализирует — : Object(InObject), Value(InValue)
127 Пустое тело функции.
```

<a id="sym-1473651"></a>

## FMovieSceneBlendingActuatorID::FMovieSceneBlendingActuatorID

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuatorID.h, строка 9 · function

```
FMovieSceneBlendingActuatorID::FMovieSceneBlendingActuatorID(FMovieSceneAnimTypeID InTypeID)
```

AST · строки 9–9

```
9 Инициализирует — : FMovieSceneAnimTypeID(InTypeID)
9 Пустое тело функции.
```

<a id="sym-1473652"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuatorID.h, строка 11 · function

```
bool operator ==(FMovieSceneBlendingActuatorID A,FMovieSceneBlendingActuatorID B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 11–14

```
13 Возвращает A.ID == B.ID
```

<a id="sym-1473653"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuatorID.h, строка 16 · function

```
bool operator !=(FMovieSceneBlendingActuatorID A,FMovieSceneBlendingActuatorID B)
```

Результат определяет оператор != для левого операнда A.ID и правого операнда B.ID.

AST · строки 16–19

```
18 Возвращает A.ID != B.ID
```

<a id="sym-1473654"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneBlendingActuatorID.h, строка 21 · function

```
uint32 GetTypeHash(FMovieSceneBlendingActuatorID In)
```

Возвращает результат GetTypeHash с аргументами In.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает GetTypeHash(In.ID)
```

<a id="sym-1473655"></a>

## FMovieSceneRemoveInitialValueTokenProducer::FMovieSceneRemoveInitialValueTokenProducer

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 22 · prototype

```
FMovieSceneRemoveInitialValueTokenProducer::FMovieSceneRemoveInitialValueTokenProducer(TWeakPtr<IMovieSceneBlendingActuator> InWeakActuator)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468628)

Комментарий исходника

```
Construction from the object whose initial value to remove, and the actuator to remove it from
```

<a id="sym-1473656"></a>

## FMovieSceneRemoveInitialValueTokenProducer::~FMovieSceneRemoveInitialValueTokenProducer

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 23 · prototype

```
FMovieSceneRemoveInitialValueTokenProducer::~FMovieSceneRemoveInitialValueTokenProducer()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468629)

<a id="sym-1473657"></a>

## FMovieSceneRemoveInitialValueTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 25 · prototype

```
IMovieScenePreAnimatedTokenPtr FMovieSceneRemoveInitialValueTokenProducer::CacheExistingState(UObject & InObject) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468630)

<a id="sym-1473658"></a>

## FMovieSceneRemoveInitialGlobalValueTokenProducer::FMovieSceneRemoveInitialGlobalValueTokenProducer

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 36 · prototype

```
FMovieSceneRemoveInitialGlobalValueTokenProducer::FMovieSceneRemoveInitialGlobalValueTokenProducer(TWeakPtr<IMovieSceneBlendingActuator> InWeakActuator)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468631)

Комментарий исходника

```
Construction from the object whose initial value to remove, and the actuator to remove it from
```

<a id="sym-1473659"></a>

## FMovieSceneRemoveInitialGlobalValueTokenProducer::~FMovieSceneRemoveInitialGlobalValueTokenProducer

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 37 · prototype

```
FMovieSceneRemoveInitialGlobalValueTokenProducer::~FMovieSceneRemoveInitialGlobalValueTokenProducer()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468632)

<a id="sym-1473660"></a>

## FMovieSceneRemoveInitialGlobalValueTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 39 · prototype

```
IMovieScenePreAnimatedGlobalTokenPtr FMovieSceneRemoveInitialGlobalValueTokenProducer::CacheExistingState() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468633)

<a id="sym-1473661"></a>

## TMovieSceneInitialValueStore::TMovieSceneInitialValueStore

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 57 · function

```
TMovieSceneInitialValueStore::TMovieSceneInitialValueStore(TMovieSceneBlendingActuator<DataType> & InActuator,const TBlendableTokenStack<DataType> & InStack,UObject * InAnimatingObject,IMovieScenePlayer * InPlayer)
```

AST · строки 57–62

```
58 Инициализирует — : Actuator(InActuator) , Stack(InStack) , AnimatingObject(InAnimatingObject) , Player(InPlayer)
62 Пустое тело функции.
```

<a id="sym-1473662"></a>

## TMovieSceneInitialValueStore::RetrieveCurrentValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 67 · function

```
DataType TMovieSceneInitialValueStore::RetrieveCurrentValue() const
```

Возвращает результат Actuator.RetrieveCurrentValue с аргументами AnimatingObject, Player. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Actuator.RetrieveCurrentValue(AnimatingObject, Player)
```

<a id="sym-1473663"></a>

## TMovieSceneInitialValueStore::GetInitialValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 75 · function

```
DataType TMovieSceneInitialValueStore::GetInitialValue() const
```

AST · строки 75–93

```
77 Объявляет — FObjectKey ThisObjectKey(AnimatingObject);
78 Перебор — for (const auto& InitialValue : Actuator.InitialValues)
80   Если (InitialValue.Object == ThisObjectKey)
82     Возвращает InitialValue.Value
86 Объявляет — DataType NewInitialValue = Actuator.RetrieveCurrentValue(AnimatingObject, Player);
87 Если (Player)
89   Вызывает Actuator.InitialValues.Emplace(ThisObjectKey, NewInitialValue)
92 Возвращает NewInitialValue
```

<a id="sym-1473664"></a>

## TMovieSceneInitialValueStore::GetAnimatingObject

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneInitialValueStore.h, строка 98 · function

```
UObject * TMovieSceneInitialValueStore::GetAnimatingObject() const
```

AST · строки 98–101

```
100 Возвращает AnimatingObject
```

<a id="sym-1473665"></a>

## UE::MovieScene::TMultiChannelValue::TMultiChannelValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 73 · function

```
UE::MovieScene::TMultiChannelValue::TMultiChannelValue()
```

AST · строки 73–75

```
74 Инициализирует — : Mask(0)
75 Пустое тело функции.
```

<a id="sym-1473666"></a>

## UE::MovieScene::TMultiChannelValue::TMultiChannelValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 79 · function

```
UE::MovieScene::TMultiChannelValue::TMultiChannelValue(std::initializer_list<OtherType> InitList)
```

AST · строки 79–88

```
80 Инициализирует — : Mask((1 << N) - 1)
82 Вызывает check(InitList.size() == N)
83 Объявляет — T* CurrChannel = &Channels[0];
84 Перебор — for (auto Val : InitList)
86   Записывает в (*CurrChannel++) значение Val
```

<a id="sym-1473667"></a>

## UE::MovieScene::TMultiChannelValue::operator []

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 91 · function

```
T UE::MovieScene::TMultiChannelValue::operator [](uint8 Index) const
```

AST · строки 91–95

```
93 Вызывает checkf(Index < N && IsSet(Index), TEXT("Attempting to access an invalid channel."))
94 Возвращает Channels[Index]
```

<a id="sym-1473668"></a>

## UE::MovieScene::TMultiChannelValue::Get

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 98 · function

```
T UE::MovieScene::TMultiChannelValue::Get(uint8 Index,T Default) const
```

AST · строки 98–101

```
100 Возвращает IsSet(Index) ? Channels[Index] : Default
```

<a id="sym-1473669"></a>

## UE::MovieScene::TMultiChannelValue::IsEmpty

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 104 · function

```
bool UE::MovieScene::TMultiChannelValue::IsEmpty() const
```

Результат определяет оператор == для левого операнда Mask и правого операнда 0.

AST · строки 104–107

```
106 Возвращает Mask == 0
```

<a id="sym-1473670"></a>

## UE::MovieScene::TMultiChannelValue::IsFull

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 110 · function

```
bool UE::MovieScene::TMultiChannelValue::IsFull() const
```

AST · строки 110–114

```
112 Объявляет — static const uint32 FullChannelMask = N == 32 ? 0xFFFFFFFF : (1 << N) - 1;
113 Возвращает Mask == FullChannelMask
```

<a id="sym-1473671"></a>

## UE::MovieScene::TMultiChannelValue::IsSet

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 117 · function

```
bool UE::MovieScene::TMultiChannelValue::IsSet(uint8 Index) const
```

AST · строки 117–121

```
119 Вызывает check(Index < N)
120 Возвращает (Mask & (1 << Index)) != 0
```

<a id="sym-1473672"></a>

## UE::MovieScene::TMultiChannelValue::Set

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 124 · function

```
void UE::MovieScene::TMultiChannelValue::Set(uint8 Index,T Value)
```

AST · строки 124–130

```
126 Вызывает check(Index < N)
128 Записывает в Channels[Index] значение Value
129 Обновляет Mask операцией |= с (1 << Index)
```

<a id="sym-1473673"></a>

## UE::MovieScene::TMultiChannelValue::Increment

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 133 · function

```
void UE::MovieScene::TMultiChannelValue::Increment(uint8 Index,T Value)
```

AST · строки 133–139

```
135 Вызывает check(Index < N)
137 Записывает в Channels[Index] значение IsSet(Index) ? Channels[Index] + Value : Value
138 Обновляет Mask операцией |= с (1 << Index)
```

<a id="sym-1473674"></a>

## UE::MovieScene::TMultiChannelValue::WeightedBlend

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 142 · function

```
void UE::MovieScene::TMultiChannelValue::WeightedBlend(uint8 Index,T Value,float Weight)
```

AST · строки 142–148

```
144 Вызывает check(Index < N)
146 Записывает в Channels[Index] значение IsSet(Index) ? ((1.0 - Weight)*Channels[Index]) + (Value * Weight) : Value
147 Обновляет Mask операцией |= с (1 << Index)
```

<a id="sym-1473675"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 161 · function

```
void UE::MovieScene::MultiChannelFromData(SourceData InSourceData,TMultiChannelValue<T,N> & OutChannelData)
```

AST · строки 161–164

```
163 Операция — static_assert(std::is_same_v<T, void>, "MultiChannelFromData must be implemented to blend SourceData with multi-channel data.");
```

<a id="sym-1473676"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 171 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<T,N> & OutChannelData,SourceData & OutData)
```

AST · строки 171–174

```
173 Операция — static_assert(std::is_same_v<T, void>, "ResolveChannelsToData must be implemented to blend SourceData with multi-channel data.");
```

<a id="sym-1473677"></a>

## UE::MovieScene::TMaskedBlendable::TMaskedBlendable

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 180 · function

```
UE::MovieScene::TMaskedBlendable::TMaskedBlendable()
```

AST · строки 180–184

```
183 Вызывает FMemory::Memzero(&AbsoluteWeights, sizeof(AbsoluteWeights))
```

<a id="sym-1473678"></a>

## UE::MovieScene::TMaskedBlendable::Resolve

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 202 · function

```
ActualDataType UE::MovieScene::TMaskedBlendable::Resolve(TMovieSceneInitialValueStore<ActualDataType> & InitialValueStore)
```

AST · строки 202–260

```
204 Объявляет — TOptional<TMultiChannelValue<DataType, N>> CurrentValue;
206 Объявляет — TMultiChannelValue<DataType, N> Result;
209 Цикл — for (uint8 Channel = 0; Channel < N; ++Channel)
212   Если (Override.IsSet(Channel))
214     Вызывает Result.Set(Channel, Override[Channel])
216   Иначе
218     Объявляет — const bool bUseInitialValue = (Absolute.IsSet(Channel) && AbsoluteWeights[Channel] == 0.f) || (!Absolute.IsSet(Channel) && Additive.IsSet(Channel));
219     Если (bUseInitialValue)
221       Если (!InitialValue.IsSet())
223         Вызывает InitialValue.Emplace()
224         Вызывает MultiChannelFromData(InitialValueStore.GetInitialValue(), InitialValue.GetValue())
227       Вызывает Result.Set(Channel, InitialValue.GetValue()[Channel])
229     Иначе
229       Если (Absolute.IsSet(Channel))
232         Вызывает Result.Set(Channel, Absolute[Channel] / AbsoluteWeights[Channel])
236     Если (Additive.IsSet(Channel))
238       Вызывает Result.Increment(Channel, Additive[Channel])
243   Если (!Result.IsSet(Channel))
245     Если (!CurrentValue.IsSet())
247       Вызывает CurrentValue.Emplace()
248       Вызывает MultiChannelFromData(InitialValueStore.RetrieveCurrentValue(), CurrentValue.GetValue())
250     Вызывает Result.Set(Channel, CurrentValue.GetValue()[Channel])
254 Вызывает ensureMsgf(Result.IsFull(), TEXT("Attempting to apply a compound data type with some channels uninitialized."))
257 Объявляет — ActualDataType FinalResult;
258 Вызывает ResolveChannelsToData(Result, FinalResult)
259 Возвращает FinalResult
```

<a id="sym-1473679"></a>

## UE::MovieScene::BlendValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 264 · function

```
void UE::MovieScene::BlendValue(TMaskedBlendable<OutputType,ChannelSize> & OutBlend,InputType InValue,int32 ChannelIndex,float Weight,EMovieSceneBlendType BlendType,int32 BlendingOrder,TMovieSceneInitialValueStore<ActualValueType> & InitialValueStore)
```

AST · строки 264–318

```
266 Если (BlendType == EMovieSceneBlendType::Absolute || BlendType == EMovieSceneBlendType::Relative)
268   Если (BlendType == EMovieSceneBlendType::Relative)
271     Если (!OutBlend.InitialValue.IsSet())
273       Вызывает OutBlend.InitialValue.Emplace()
274       Вызывает MultiChannelFromData(InitialValueStore.GetInitialValue(), OutBlend.InitialValue.GetValue())
276     Вызывает OutBlend.Absolute.Increment(ChannelIndex, (OutBlend.InitialValue.GetValue()[ChannelIndex] + InValue) * Weight)
278   Иначе
282     Вызывает OutBlend.Absolute.Increment(ChannelIndex, OutputType(InValue) * Weight)
286   Обновляет OutBlend.AbsoluteWeights[ChannelIndex] операцией += с Weight
288 Иначе
288   Если (BlendingOrder != INDEX_NONE)
293     Если (OutBlend.Override.IsSet(ChannelIndex) == false)
295       Если (OutBlend.Absolute.IsSet(ChannelIndex))
298         Объявляет — OutputType AbsoluteWeight = (OutBlend.AbsoluteWeights[ChannelIndex] != 0.f) ? OutBlend.AbsoluteWeights[ChannelIndex] : 1.0;
299         Вызывает OutBlend.Override.Set(ChannelIndex, OutBlend.Absolute[ChannelIndex] / AbsoluteWeight)
302     Если (BlendType == EMovieSceneBlendType::Additive)
304       Вызывает OutBlend.Override.Increment(ChannelIndex, OutputType(InValue) * Weight)
306     Иначе
306       Если (BlendType == EMovieSceneBlendType::Override)
308         Вызывает OutBlend.Override.WeightedBlend(ChannelIndex, OutputType(InValue), Weight)
311   Иначе
311     Если (BlendType == EMovieSceneBlendType::Additive)
316       Вызывает OutBlend.Additive.Increment(ChannelIndex, OutputType(InValue) * Weight)
```

<a id="sym-1473680"></a>

## UE::MovieScene::BlendValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 321 · function

```
void UE::MovieScene::BlendValue(TMaskedBlendable<OutputType,1> & OutBlend,InputType InValue,float Weight,EMovieSceneBlendType BlendType,int32 BlendingOrder,TMovieSceneInitialValueStore<ActualValueType> & InitialValueStore)
```

Передаёт управление BlendValue с аргументами OutBlend, InValue, 0, Weight, BlendType, BlendingOrder, InitialValueStore. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает BlendValue(OutBlend, InValue, 0, Weight, BlendType, BlendingOrder, InitialValueStore)
```

<a id="sym-1473681"></a>

## UE::MovieScene::BlendValue

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 327 · function

```
void UE::MovieScene::BlendValue(TMaskedBlendable<OutputType,ChannelSize> & OutBlend,const TMultiChannelValue<OutputType,ChannelSize> & InValue,float Weight,EMovieSceneBlendType BlendType,int32 BlendingOrder,TMovieSceneInitialValueStore<ActualValueType> & InitialValueStore)
```

AST · строки 327–336

```
329 Цикл — for (int32 Index = 0; Index < ChannelSize; ++Index)
331   Если (InValue.IsSet(Index))
333     Вызывает BlendValue(OutBlend, InValue[Index], Index, Weight, BlendType, BlendingOrder, InitialValueStore)
```

<a id="sym-1473682"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 338 · function

```
void UE::MovieScene::MultiChannelFromData(int32 In,TMultiChannelValue<double,1> & Out)
```

AST · строки 338–338

```
338 Записывает в Out значение { In }
```

<a id="sym-1473683"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 339 · function

```
void UE::MovieScene::MultiChannelFromData(float In,TMultiChannelValue<float,1> & Out)
```

AST · строки 339–339

```
339 Записывает в Out значение { In }
```

<a id="sym-1473684"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 340 · function

```
void UE::MovieScene::MultiChannelFromData(FVector2D In,TMultiChannelValue<float,2> & Out)
```

AST · строки 340–340

```
340 Записывает в Out значение { In.X, In.Y }
```

<a id="sym-1473685"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 341 · function

```
void UE::MovieScene::MultiChannelFromData(FVector In,TMultiChannelValue<float,3> & Out)
```

AST · строки 341–341

```
341 Записывает в Out значение { In.X, In.Y, In.Z }
```

<a id="sym-1473686"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 342 · function

```
void UE::MovieScene::MultiChannelFromData(const FVector4 & In,TMultiChannelValue<float,4> & Out)
```

AST · строки 342–342

```
342 Записывает в Out значение { In.X, In.Y, In.Z, In.W }
```

<a id="sym-1473687"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 343 · function

```
void UE::MovieScene::MultiChannelFromData(const FTransform & In,TMultiChannelValue<float,9> & Out)
```

AST · строки 343–349

```
345 Объявляет — FVector Translation = In.GetTranslation();
346 Объявляет — FVector Rotation = In.GetRotation().Rotator().Euler();
347 Объявляет — FVector Scale = In.GetScale3D();
348 Записывает в Out значение { Translation.X, Translation.Y, Translation.Z, Rotation.X, Rotation.Y, Rotation.Z, Scale.X, Scale.Y, Scale.Z }
```

<a id="sym-1473688"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 350 · function

```
void UE::MovieScene::MultiChannelFromData(const FEulerTransform & In,TMultiChannelValue<float,9> & Out)
```

AST · строки 350–356

```
352 Объявляет — FVector Translation = In.Location;
353 Объявляет — FVector Scale = In.Scale;
354 Объявляет — FRotator3d Rotation = FRotator3d(In.Rotation);
355 Записывает в Out значение { Translation.X, Translation.Y, Translation.Z, Rotation.Roll, Rotation.Pitch, Rotation.Yaw, Scale.X, Scale.Y, Scale.Z }
```

<a id="sym-1473689"></a>

## UE::MovieScene::MultiChannelFromData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 357 · function

```
void UE::MovieScene::MultiChannelFromData(const FLinearColor & In,TMultiChannelValue<float,4> & Out)
```

AST · строки 357–360

```
359 Записывает в Out значение { In.R, In.G, In.B, In.A }
```

<a id="sym-1473690"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 362 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<double,1> & In,int32 & Out)
```

AST · строки 362–362

```
362 Записывает в Out значение In[0]
```

<a id="sym-1473691"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 363 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,1> & In,float & Out)
```

AST · строки 363–363

```
363 Записывает в Out значение In[0]
```

<a id="sym-1473692"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 364 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,2> & In,FVector2D & Out)
```

AST · строки 364–364

```
364 Записывает в Out значение FVector2D(In[0], In[1])
```

<a id="sym-1473693"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 365 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,3> & In,FVector & Out)
```

AST · строки 365–365

```
365 Записывает в Out значение FVector(In[0], In[1], In[2])
```

<a id="sym-1473694"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 366 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,4> & In,FVector4 & Out)
```

AST · строки 366–366

```
366 Записывает в Out значение FVector4(In[0], In[1], In[2], In[3])
```

<a id="sym-1473695"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 367 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,9> & In,FTransform & Out)
```

AST · строки 367–374

```
369 Записывает в Out значение FTransform( FRotator::MakeFromEuler(FVector(In[3], In[4], In[5])), FVector(In[0], In[1], In[2]), FVector(In[6], In[7], In[8]) )
```

<a id="sym-1473696"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 375 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,9> & In,FEulerTransform & Out)
```

AST · строки 375–382

```
377 Записывает в Out значение FEulerTransform( FVector(In[0], In[1], In[2]), FRotator::MakeFromEuler(FVector(In[3], In[4], In[5])), FVector(In[6], In[7], In[8]) )
```

<a id="sym-1473697"></a>

## UE::MovieScene::ResolveChannelsToData

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 383 · function

```
void UE::MovieScene::ResolveChannelsToData(const TMultiChannelValue<float,4> & In,FLinearColor & Out)
```

AST · строки 383–386

```
385 Записывает в Out значение FLinearColor(In[0], In[1], In[2], In[3])
```

<a id="sym-1473698"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 391 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473699"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 392 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473700"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 393 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473701"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 394 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473702"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 395 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473703"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 396 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473704"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 397 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473705"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Public/Evaluation/Blending/MovieSceneMultiChannelBlending.h, строка 398 · prototype

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

Комментарий исходника

```
Define runtime type identifiers for the built-in C++ data types
```

<a id="sym-1473706"></a>

## UE::MovieScene::IEventContextsPlaybackCapability::~IEventContextsPlaybackCapability

Source/Runtime/MovieScene/Public/Evaluation/EventContextsPlaybackCapability.h, строка 19 · prototype

```
,IEventContextsPlaybackCapability UE::MovieScene::IEventContextsPlaybackCapability::~IEventContextsPlaybackCapability()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473707"></a>

## UE::MovieScene::IEventContextsPlaybackCapability::GetEventContexts

Source/Runtime/MovieScene/Public/Evaluation/EventContextsPlaybackCapability.h, строка 22 · prototype

```
TArray<UObject * > UE::MovieScene::IEventContextsPlaybackCapability::GetEventContexts() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473708"></a>

## UE::MovieScene::FEventTriggerControlPlaybackCapability::IsDisablingEventTriggers

Source/Runtime/MovieScene/Public/Evaluation/EventTriggerControlPlaybackCapability.h, строка 22 · prototype

```
UE_DECLARE_MOVIESCENE_PLAYBACK_CAPABILITY_API (,FEventTriggerControlPlaybackCapability)bool UE::MovieScene::FEventTriggerControlPlaybackCapability::IsDisablingEventTriggers(FFrameTime & OutDisabledUntilTime) const
```

Комментарий исходника

```
Returns whether triggering events should be temporarily disabled.

@param OutDisabledUntilTime  The time until which to disable triggering events
```

<a id="sym-1473709"></a>

## IMovieSceneCustomClockSource::OnTick

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 35 · function

```
void IMovieSceneCustomClockSource::OnTick(float DeltaSeconds,float InPlayRate)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1473710"></a>

## IMovieSceneCustomClockSource::OnStartPlaying

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 38 · function

```
void IMovieSceneCustomClockSource::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1473711"></a>

## IMovieSceneCustomClockSource::OnStopPlaying

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 41 · function

```
void IMovieSceneCustomClockSource::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1473712"></a>

## IMovieSceneCustomClockSource::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 44 · function

```
FFrameTime IMovieSceneCustomClockSource::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 44–44

```
44 Возвращает 0
```

<a id="sym-1473713"></a>

## FMovieSceneTimeController_Custom::FMovieSceneTimeController_Custom

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 49 · prototype

```
FMovieSceneTimeController_Custom::FMovieSceneTimeController_Custom(const FSoftObjectPath & InObjectPath,TWeakObjectPtr<> PlaybackContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468643)

<a id="sym-1473714"></a>

## FMovieSceneTimeController_Custom::OnTick

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 53 · prototype

```
void FMovieSceneTimeController_Custom::OnTick(float DeltaSeconds,float InPlayRate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468644)

<a id="sym-1473715"></a>

## FMovieSceneTimeController_Custom::OnStartPlaying

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 54 · prototype

```
void FMovieSceneTimeController_Custom::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468645)

<a id="sym-1473716"></a>

## FMovieSceneTimeController_Custom::OnStopPlaying

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 55 · prototype

```
void FMovieSceneTimeController_Custom::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468646)

<a id="sym-1473717"></a>

## FMovieSceneTimeController_Custom::OnRequestCurrentTime

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 56 · prototype

```
FFrameTime FMovieSceneTimeController_Custom::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468647)

<a id="sym-1473718"></a>

## FMovieSceneTimeController_Custom::ResolveInterfacePtr

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneCustomClockSource.h, строка 58 · prototype

```
void FMovieSceneTimeController_Custom::ResolveInterfacePtr()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468648)

<a id="sym-1473719"></a>

## IMovieSceneEvaluationHook::Begin

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 68 · prototype

```
void IMovieSceneEvaluationHook::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468649)

<a id="sym-1473720"></a>

## IMovieSceneEvaluationHook::Update

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 69 · prototype

```
void IMovieSceneEvaluationHook::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468650)

<a id="sym-1473721"></a>

## IMovieSceneEvaluationHook::End

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 70 · prototype

```
void IMovieSceneEvaluationHook::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468651)

<a id="sym-1473722"></a>

## IMovieSceneEvaluationHook::Trigger

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 72 · prototype

```
void IMovieSceneEvaluationHook::Trigger(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468652)

<a id="sym-1473723"></a>

## IMovieSceneEvaluationHook::Begin

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 77 · function

```
void IMovieSceneEvaluationHook::Begin(IMovieScenePlayer * Player,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1473724"></a>

## IMovieSceneEvaluationHook::Update

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 79 · function

```
void IMovieSceneEvaluationHook::Update(IMovieScenePlayer * Player,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1473725"></a>

## IMovieSceneEvaluationHook::End

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 81 · function

```
void IMovieSceneEvaluationHook::End(IMovieScenePlayer * Player,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1473726"></a>

## IMovieSceneEvaluationHook::Trigger

Source/Runtime/MovieScene/Public/Evaluation/IMovieSceneEvaluationHook.h, строка 84 · function

```
void IMovieSceneEvaluationHook::Trigger(IMovieScenePlayer * Player,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1473727"></a>

## UE::MovieScene::FPlaybackCapabilityID::IsValid

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 29 · function

```
bool UE::MovieScene::FPlaybackCapabilityID::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 29–32

```
31 Возвращает Index != INDEX_NONE
```

<a id="sym-1473728"></a>

## UE::MovieScene::FPlaybackCapabilityID::Register

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 35 · prototype

```
FPlaybackCapabilityID UE::MovieScene::FPlaybackCapabilityID::Register(const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468653)

<a id="sym-1473729"></a>

## UE::MovieScene::TPlaybackCapabilityID::TPlaybackCapabilityID

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 54 · function

```
UE::MovieScene::TPlaybackCapabilityID::TPlaybackCapabilityID()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1473730"></a>

## UE::MovieScene::TPlaybackCapabilityID::TPlaybackCapabilityID

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 57 · function

```
UE::MovieScene::TPlaybackCapabilityID::TPlaybackCapabilityID(int32 InIndex)
```

AST · строки 57–59

```
58 Инициализирует — : FPlaybackCapabilityID{ InIndex }
59 Пустое тело функции.
```

<a id="sym-1473731"></a>

## UE::MovieScene::TPlaybackCapabilityID::Register

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 62 · function

```
TPlaybackCapabilityID<T> UE::MovieScene::TPlaybackCapabilityID::Register()
```

AST · строки 62–65

```
64 Возвращает TPlaybackCapabilityID<T>::Register(TEXT("Unknown"))
```

<a id="sym-1473732"></a>

## UE::MovieScene::TPlaybackCapabilityID::Register

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 67 · function

```
TPlaybackCapabilityID<T> UE::MovieScene::TPlaybackCapabilityID::Register(const TCHAR * InDebugName)
```

AST · строки 67–71

```
69 Объявляет — FPlaybackCapabilityID StaticID = FPlaybackCapabilityID::Register(InDebugName);
70 Возвращает TPlaybackCapabilityID<T>(StaticID.Index)
```

<a id="sym-1473733"></a>

## UE::MovieScene::IPlaybackCapability::~IPlaybackCapability

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 79 · prototype

```
UE::MovieScene::IPlaybackCapability::~IPlaybackCapability()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473734"></a>

## UE::MovieScene::IPlaybackCapability::Initialize

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 82 · function

```
void UE::MovieScene::IPlaybackCapability::Initialize(TSharedRef<const FSharedPlaybackState> Owner)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1473735"></a>

## UE::MovieScene::IPlaybackCapability::OnSubInstanceCreated

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 84 · function

```
void UE::MovieScene::IPlaybackCapability::OnSubInstanceCreated(TSharedRef<const FSharedPlaybackState> Owner,const FInstanceHandle InstanceHandle)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1473736"></a>

## UE::MovieScene::IPlaybackCapability::InvalidateCachedData

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 86 · function

```
void UE::MovieScene::IPlaybackCapability::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1473737"></a>

## UE::MovieScene::FPlaybackCapabilityIDRegistry::Get

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 108 · prototype

```
FPlaybackCapabilityIDRegistry * UE::MovieScene::FPlaybackCapabilityIDRegistry::Get()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468654)

Комментарий исходника

```
Gets the registry.
```

<a id="sym-1473738"></a>

## UE::MovieScene::FPlaybackCapabilityIDRegistry::RegisterNewID

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 111 · prototype

```
FPlaybackCapabilityID UE::MovieScene::FPlaybackCapabilityIDRegistry::RegisterNewID(const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468655)

Комментарий исходника

```
Registers a new playback capability type with the given display name.
```

<a id="sym-1473739"></a>

## UE::MovieScene::IPlaybackCapabilityDebuggingTypedPtr::~IPlaybackCapabilityDebuggingTypedPtr

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 128 · prototype

```
UE::MovieScene::IPlaybackCapabilityDebuggingTypedPtr::~IPlaybackCapabilityDebuggingTypedPtr()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473740"></a>

## UE::MovieScene::TPlaybackCapabilityDebuggingTypedPtr::TPlaybackCapabilityDebuggingTypedPtr

Source/Runtime/MovieScene/Public/Evaluation/IMovieScenePlaybackCapability.h, строка 138 · function

```
UE::MovieScene::TPlaybackCapabilityDebuggingTypedPtr::TPlaybackCapabilityDebuggingTypedPtr(T * InPtr)
```

AST · строки 138–142

```
140 Операция — static_assert(sizeof(TPlaybackCapabilityDebuggingTypedPtr) == sizeof(IPlaybackCapabilityDebuggingTypedPtr), "Size must match");
141 Записывает в Ptr значение InPtr
```

<a id="sym-1473741"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 21 · function

```
bool operator ==(FMovieSceneAnimTypeID A,FMovieSceneAnimTypeID B)
```

Результат определяет оператор == для левого операнда A.ID и правого операнда B.ID.

AST · строки 21–24

```
23 Возвращает A.ID == B.ID
```

<a id="sym-1473742"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 26 · function

```
bool operator !=(FMovieSceneAnimTypeID A,FMovieSceneAnimTypeID B)
```

Результат определяет оператор != для левого операнда A.ID и правого операнда B.ID.

AST · строки 26–29

```
28 Возвращает A.ID != B.ID
```

<a id="sym-1473743"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 31 · function

```
uint32 GetTypeHash(FMovieSceneAnimTypeID In)
```

Возвращает результат GetTypeHash с аргументами In.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GetTypeHash(In.ID)
```

<a id="sym-1473744"></a>

## FMovieSceneAnimTypeID::Unique

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 36 · prototype

```
FMovieSceneAnimTypeID FMovieSceneAnimTypeID::Unique()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468690)

<a id="sym-1473745"></a>

## FMovieSceneAnimTypeID::Combine

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 38 · prototype

```
FMovieSceneAnimTypeID FMovieSceneAnimTypeID::Combine(FMovieSceneAnimTypeID A,FMovieSceneAnimTypeID B)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468691)

<a id="sym-1473746"></a>

## FMovieSceneAnimTypeID::FMovieSceneAnimTypeID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 44 · function

```
FMovieSceneAnimTypeID::FMovieSceneAnimTypeID(uint64 * StaticPtr,uint32 Seed=0)
```

AST · строки 44–46

```
45 Инициализирует — : ID(*StaticPtr ? *StaticPtr : Initialize(StaticPtr, Seed))
46 Пустое тело функции.
```

<a id="sym-1473747"></a>

## FMovieSceneAnimTypeID::FMovieSceneAnimTypeID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 47 · function

```
FMovieSceneAnimTypeID::FMovieSceneAnimTypeID()
```

AST · строки 47–49

```
48 Инициализирует — : ID(0)
49 Пустое тело функции.
```

<a id="sym-1473748"></a>

## FMovieSceneAnimTypeID::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 55 · prototype

```
uint64 FMovieSceneAnimTypeID::Initialize(uint64 * StaticPtr,uint32 Seed)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468687)

Комментарий исходника

```
Initialize this structure by storing the hash result in the static ptr itself
This ensures subsequent constructions with the same pointer are fast
```

<a id="sym-1473749"></a>

## FMovieSceneAnimTypeID::GenerateHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 60 · prototype

```
uint64 FMovieSceneAnimTypeID::GenerateHash(void * StaticPtr,uint32 Seed)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468688)

Комментарий исходника

```
Generate a hash from the specified static ptr
```

<a id="sym-1473750"></a>

## TMovieSceneAnimTypeID::TMovieSceneAnimTypeID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 91 · function

```
TMovieSceneAnimTypeID::TMovieSceneAnimTypeID()
```

AST · строки 91–94

```
92 Инициализирует — : FMovieSceneAnimTypeID(&CachedID, Seed)
93 Пустое тело функции.
```

<a id="sym-1473751"></a>

## TMovieSceneAnimTypeIDContainer::GetAnimTypeID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 105 · function

```
FMovieSceneAnimTypeID TMovieSceneAnimTypeIDContainer::GetAnimTypeID(const DataType & InPredicate)
```

AST · строки 105–122

```
107 Объявляет — UE::TScopeLock ScopeLock(Mutex);
109 Объявляет — int32 Index = Data.IndexOfByKey(InPredicate);
110 Если (Index != INDEX_NONE)
112   Объявляет — FMovieSceneAnimTypeID Value = TypeIDs[Index];
113   Возвращает Value
116 Вызывает Data.Add(InPredicate)
118 Объявляет — FTypeID NewID(this, TypeIDs.Num());
119 Вызывает TypeIDs.Add(NewID)
121 Возвращает NewID
```

<a id="sym-1473752"></a>

## TMovieSceneAnimTypeIDContainer::FTypeID::FTypeID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneAnimTypeID.h, строка 128 · function

```
TMovieSceneAnimTypeIDContainer::FTypeID::FTypeID(void * Base,uint32 InIndex)
```

AST · строки 128–131

```
130 Записывает в ID значение GenerateHash(Base, InIndex)
```

<a id="sym-1473753"></a>

## FMovieSceneEvalTemplate::FMovieSceneEvalTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 54 · function

```
FMovieSceneEvalTemplate::FMovieSceneEvalTemplate()
```

Выполняет присваивание CompletionMode из EMovieSceneCompletionMode::KeepState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в CompletionMode значение EMovieSceneCompletionMode::KeepState
```

<a id="sym-1473754"></a>

## FMovieSceneEvalTemplate::RequiresInitialization

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 64 · function

```
bool FMovieSceneEvalTemplate::RequiresInitialization() const
```

AST · строки 64–67

```
66 Возвращает (OverrideMask & RequiresInitializeFlag) != 0
```

<a id="sym-1473755"></a>

## FMovieSceneEvalTemplate::GetCompletionMode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 74 · function

```
EMovieSceneCompletionMode FMovieSceneEvalTemplate::GetCompletionMode() const
```

AST · строки 74–77

```
76 Возвращает CompletionMode
```

<a id="sym-1473756"></a>

## FMovieSceneEvalTemplate::SetCompletionMode

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 84 · function

```
void FMovieSceneEvalTemplate::SetCompletionMode(EMovieSceneCompletionMode InCompletionMode)
```

Выполняет присваивание CompletionMode из InCompletionMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в CompletionMode значение InCompletionMode
```

<a id="sym-1473757"></a>

## FMovieSceneEvalTemplate::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 99 · function

```
void FMovieSceneEvalTemplate::Initialize(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 99–102

```
101 Вызывает ensureMsgf(false, TEXT("FMovieSceneEvalTemplate::Initialize has not been implemented. Verify EnableOverrides() usage is correct or implement this function."))
```

<a id="sym-1473758"></a>

## FMovieSceneEvalTemplate::Evaluate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 115 · function

```
void FMovieSceneEvalTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 115–118

```
117 Вызывает ensureMsgf(false, TEXT("FMovieSceneEvalTemplate::Evaluate has not been implemented. Verify that this template's evaluation track has correct evaluation method (usually set in UMovieSceneTrack::PostCompile), or implement this function."))
```

<a id="sym-1473759"></a>

## FMovieSceneEvalTemplate::EvaluateSwept

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 132 · function

```
void FMovieSceneEvalTemplate::EvaluateSwept(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const TRange<FFrameNumber> & SweptRange,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 132–135

```
134 Вызывает ensureMsgf(false, TEXT("FMovieSceneEvalTemplate::EvaluateSwept has not been implemented. Verify that this template's evaluation track has correct evaluation method (usually set in UMovieSceneTrack::PostCompile), or implement this function."))
```

<a id="sym-1473760"></a>

## FMovieSceneEvalTemplate::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 144 · function

```
void FMovieSceneEvalTemplate::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & Container,UObject * BindingOverride) const
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-1473761"></a>

## FMovieSceneEvalTemplate::Interrogate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 156 · function

```
void FMovieSceneEvalTemplate::Interrogate(const FMovieSceneContext & Context,TRange<FFrameNumber> SweptRange,FMovieSceneInterrogationData & Container,UObject * BindingOverride) const
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-1473762"></a>

## FMovieSceneEvalTemplate::SetSourceSection

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 167 · function

```
void FMovieSceneEvalTemplate::SetSourceSection(const UMovieSceneSection * InSourceSection)
```

Выполняет присваивание SourceSectionPtr из InSourceSection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в SourceSectionPtr значение InSourceSection
```

<a id="sym-1473763"></a>

## FMovieSceneEvalTemplate::GetSourceSection

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 177 · function

```
const UMovieSceneSection * FMovieSceneEvalTemplate::GetSourceSection() const
```

Возвращает результат SourceSectionPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает SourceSectionPtr.Get()
```

<a id="sym-1473764"></a>

## FMovieSceneEvalTemplate::EvaluateEasing

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 187 · prototype

```
float FMovieSceneEvalTemplate::EvaluateEasing(FFrameTime CurrentTime) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468692)

Комментарий исходника

```
Evaluate this template's easing functions based on the specified time
```

<a id="sym-1473765"></a>

## FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 218 · function

```
FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1473766"></a>

## FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 225 · function

```
FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr(T && In)
```

AST · строки 225–233

```
226 Инициализирует — : TInlineValue(Forward<T>(In))
228 Операция — static_assert(!std::is_same_v<typename TDecay<T>::Type, FMovieSceneEvalTemplate>, "Direct usage of FMovieSceneEvalTemplate is prohibited.");
230 Ветка препроцессора — #if WITH_EDITOR
231   Вызывает checkf(T::StaticStruct() == &In.GetScriptStruct() && T::StaticStruct() != FMovieSceneEvalTemplate::StaticStruct(), TEXT("%s does not correctly override GetScriptStructImpl. Template will not serialize correctly."), *T::StaticStruct()->GetName())
```

<a id="sym-1473767"></a>

## FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 236 · function

```
FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr(const FMovieSceneEvalTemplatePtr & RHS)
```

AST · строки 236–239

```
238 Записывает в *this значение RHS
```

<a id="sym-1473768"></a>

## FMovieSceneEvalTemplatePtr::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 240 · function

```
FMovieSceneEvalTemplatePtr & FMovieSceneEvalTemplatePtr::operator =(const FMovieSceneEvalTemplatePtr & RHS)
```

Границы Ctags · строки 240–256

```
242 Если (RHS.IsValid())
244   Объявляет — UScriptStruct::ICppStructOps& StructOps = *RHS->GetScriptStruct().GetCppStructOps();
246   Объявляет — void* Allocation = Reserve(StructOps.GetSize(), StructOps.GetAlignment());
247   Вызывает StructOps.Construct(Allocation)
248   Вызывает StructOps.Copy(Allocation, &RHS.GetValue(), 1)
250 Иначе
252   Вызывает Reset()
255 Возвращает *this
```

<a id="sym-1473769"></a>

## FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 259 · prototype

```
FMovieSceneEvalTemplatePtr::FMovieSceneEvalTemplatePtr(FMovieSceneEvalTemplatePtr &&)
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473770"></a>

## FMovieSceneEvalTemplatePtr::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 260 · prototype

```
FMovieSceneEvalTemplatePtr & FMovieSceneEvalTemplatePtr::operator =(FMovieSceneEvalTemplatePtr &&)
```

Явное объявление · строки 260–260

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473771"></a>

## FMovieSceneEvalTemplatePtr::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplate.h, строка 263 · prototype

```
bool FMovieSceneEvalTemplatePtr::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468693)

Комментарий исходника

```
Serialize the template
```

<a id="sym-1473772"></a>

## FMovieSceneEvalTemplateBase::FMovieSceneEvalTemplateBase

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 35 · function

```
FMovieSceneEvalTemplateBase::FMovieSceneEvalTemplateBase()
```

AST · строки 35–38

```
36 Инициализирует — : OverrideMask(0)
37 Пустое тело функции.
```

<a id="sym-1473773"></a>

## FMovieSceneEvalTemplateBase::~FMovieSceneEvalTemplateBase

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 43 · prototype

```
FMovieSceneEvalTemplateBase::~FMovieSceneEvalTemplateBase()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473774"></a>

## FMovieSceneEvalTemplateBase::GetScriptStruct

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 48 · function

```
UScriptStruct & FMovieSceneEvalTemplateBase::GetScriptStruct() const
```

Возвращает результат GetScriptStructImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает GetScriptStructImpl()
```

<a id="sym-1473775"></a>

## FMovieSceneEvalTemplateBase::RequiresSetup

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 53 · function

```
bool FMovieSceneEvalTemplateBase::RequiresSetup() const
```

AST · строки 53–53

```
53 Возвращает (OverrideMask & RequiresSetupFlag) != 0
```

<a id="sym-1473776"></a>

## FMovieSceneEvalTemplateBase::RequiresTearDown

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 58 · function

```
bool FMovieSceneEvalTemplateBase::RequiresTearDown() const
```

AST · строки 58–58

```
58 Возвращает (OverrideMask & RequiresTearDownFlag) != 0
```

<a id="sym-1473777"></a>

## FMovieSceneEvalTemplateBase::OnBeginEvaluation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 66 · function

```
void FMovieSceneEvalTemplateBase::OnBeginEvaluation(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 66–72

```
68 Если (RequiresSetup())
70   Вызывает Setup(PersistentData, Player)
```

<a id="sym-1473778"></a>

## FMovieSceneEvalTemplateBase::OnEndEvaluation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 80 · function

```
void FMovieSceneEvalTemplateBase::OnEndEvaluation(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 80–86

```
82 Если (RequiresTearDown())
84   Вызывает TearDown(PersistentData, Player)
```

<a id="sym-1473779"></a>

## FMovieSceneEvalTemplateBase::SetupOverrides

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 94 · function

```
void FMovieSceneEvalTemplateBase::SetupOverrides()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-1473780"></a>

## FMovieSceneEvalTemplateBase::Setup

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 107 · function

```
void FMovieSceneEvalTemplateBase::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 107–110

```
109 Вызывает ensureMsgf(false, TEXT("FMovieSceneEvalTemplateBase::Setup has not been implemented. Did you erroneously call EnableOverrides(RequiresSetupFlag)?"))
```

<a id="sym-1473781"></a>

## FMovieSceneEvalTemplateBase::TearDown

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 119 · function

```
void FMovieSceneEvalTemplateBase::TearDown(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 119–122

```
121 Вызывает ensureMsgf(false, TEXT("FMovieSceneEvalTemplateBase::TearDown has not been implemented. Did you erroneously call EnableOverrides(RequiresTearDownFlag)?"))
```

<a id="sym-1473782"></a>

## FMovieSceneEvalTemplateBase::GetScriptStructImpl

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 127 · function

```
UScriptStruct & FMovieSceneEvalTemplateBase::GetScriptStructImpl() const
```

Границы Ctags · строки 127–131

```
129 Вызывает ensureMsgf(false, TEXT("GetScriptStructImpl has not been implemented. This type will not serialize correctly."))
130 Возвращает *StaticStruct()
```

<a id="sym-1473783"></a>

## FMovieSceneEvalTemplateBase::EnableOverrides

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvalTemplateBase.h, строка 138 · function

```
void FMovieSceneEvalTemplateBase::EnableOverrides(uint8 OverrideFlag)
```

AST · строки 138–141

```
140 Обновляет OverrideMask операцией |= с OverrideFlag
```

<a id="sym-1473784"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 51 · function

```
bool operator ==(FMovieSceneEvaluationFieldEntityKey A,FMovieSceneEvaluationFieldEntityKey B)
```

AST · строки 51–54

```
53 Возвращает A.EntityOwner == B.EntityOwner && A.EntityID == B.EntityID
```

<a id="sym-1473785"></a>

## operator !=

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 55 · function

```
bool operator !=(FMovieSceneEvaluationFieldEntityKey A,FMovieSceneEvaluationFieldEntityKey B)
```

AST · строки 55–58

```
57 Возвращает !(A == B)
```

<a id="sym-1473786"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 59 · function

```
uint32 GetTypeHash(FMovieSceneEvaluationFieldEntityKey In)
```

AST · строки 59–62

```
61 Возвращает GetTypeHash(In.EntityOwner) ^ In.EntityID
```

<a id="sym-1473787"></a>

## FMovieSceneEvaluationFieldEntity::FMovieSceneEvaluationFieldEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 82 · function

```
FMovieSceneEvaluationFieldEntity::FMovieSceneEvaluationFieldEntity()
```

AST · строки 82–84

```
83 Инициализирует — : SharedMetaDataIndex(INDEX_NONE)
84 Пустое тело функции.
```

<a id="sym-1473788"></a>

## FMovieSceneEvaluationFieldEntity::FMovieSceneEvaluationFieldEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 86 · function

```
FMovieSceneEvaluationFieldEntity::FMovieSceneEvaluationFieldEntity(const FMovieSceneEvaluationFieldEntityKey & InKey,int32 InSharedMetaDataIndex=INDEX_NONE)
```

AST · строки 86–89

```
87 Инициализирует — : Key(InKey) , SharedMetaDataIndex(InSharedMetaDataIndex)
89 Пустое тело функции.
```

<a id="sym-1473789"></a>

## FMovieSceneEvaluationFieldEntityMetaData::FMovieSceneEvaluationFieldEntityMetaData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 112 · function

```
FMovieSceneEvaluationFieldEntityMetaData::FMovieSceneEvaluationFieldEntityMetaData()
```

AST · строки 112–117

```
113 Инициализирует — : ForcedTime(TNumericLimits<int32>::Lowest()) , Flags(ESectionEvaluationFlags::None) , bEvaluateInSequencePreRoll(false) , bEvaluateInSequencePostRoll(false)
117 Пустое тело функции.
```

<a id="sym-1473790"></a>

## FMovieSceneEvaluationFieldEntityMetaData::IsRedundant

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 119 · function

```
bool FMovieSceneEvaluationFieldEntityMetaData::IsRedundant() const
```

AST · строки 119–122

```
121 Возвращает *this == FMovieSceneEvaluationFieldEntityMetaData()
```

<a id="sym-1473791"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 124 · function

```
bool operator ==(const FMovieSceneEvaluationFieldEntityMetaData & A,const FMovieSceneEvaluationFieldEntityMetaData & B)
```

AST · строки 124–133

```
126 Возвращает A.ForcedTime == B.ForcedTime && A.Flags == B.Flags && A.bEvaluateInSequencePreRoll == B.bEvaluateInSequencePreRoll && A.bEvaluateInSequencePostRoll == B.bEvaluateInSequencePostRoll && A.OverrideBoundPropertyPath == B.OverrideBoundPropertyPath && A.NotifyFunctionName == B.NotifyFunctionName && A.Condition == B.Condition
```

<a id="sym-1473792"></a>

## FMovieSceneEvaluationFieldEntityKeyFuncs::GetSetKey

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 172 · function

```
FMovieSceneEvaluationFieldEntityKey FMovieSceneEvaluationFieldEntityKeyFuncs::GetSetKey(const FMovieSceneEvaluationFieldEntityQuery & Element)
```

AST · строки 172–172

```
172 Возвращает Element.Entity.Key
```

<a id="sym-1473793"></a>

## FMovieSceneEvaluationFieldEntityKeyFuncs::Matches

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 173 · function

```
bool FMovieSceneEvaluationFieldEntityKeyFuncs::Matches(const FMovieSceneEvaluationFieldEntityKey & A,const FMovieSceneEvaluationFieldEntityKey & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 173–173

```
173 Возвращает A == B
```

<a id="sym-1473794"></a>

## FMovieSceneEvaluationFieldEntityKeyFuncs::GetKeyHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 174 · function

```
uint32 FMovieSceneEvaluationFieldEntityKeyFuncs::GetKeyHash(const FMovieSceneEvaluationFieldEntityKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает GetTypeHash(Key)
```

<a id="sym-1473795"></a>

## FMovieSceneEvaluationFieldEntityTree::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 183 · function

```
bool FMovieSceneEvaluationFieldEntityTree::Serialize(FArchive & Ar)
```

AST · строки 183–187

```
185 Операция — Ar << SerializedData
186 Возвращает true
```

<a id="sym-1473796"></a>

## FMovieSceneEvaluationFieldEntityTree::Identical

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 189 · function

```
bool FMovieSceneEvaluationFieldEntityTree::Identical(const FMovieSceneEvaluationFieldEntityTree * Other,uint32 PortFlags) const
```

Результат определяет оператор == для левого операнда Other->SerializedData и правого операнда SerializedData.

AST · строки 189–192

```
191 Возвращает Other->SerializedData == SerializedData
```

<a id="sym-1473797"></a>

## FMovieSceneEvaluationFieldEntityTree::operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 199 · function

```
FArchive & FMovieSceneEvaluationFieldEntityTree::operator <<(FArchive & Ar,FEntityAndMetaDataIndex & In)
```

Границы Ctags · строки 199–202

```
201 Возвращает Ar << In.EntityIndex << In.MetaDataIndex
```

<a id="sym-1473798"></a>

## FMovieSceneEvaluationFieldEntityTree::operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 203 · function

```
bool FMovieSceneEvaluationFieldEntityTree::operator ==(const FEntityAndMetaDataIndex & A,const FEntityAndMetaDataIndex & B)
```

AST · строки 203–206

```
205 Возвращает A.EntityIndex == B.EntityIndex && A.MetaDataIndex == B.MetaDataIndex
```

<a id="sym-1473799"></a>

## FMovieSceneEntityComponentField::IsEmpty

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 232 · function

```
bool FMovieSceneEntityComponentField::IsEmpty() const
```

AST · строки 232–235

```
234 Возвращает Entities.Num() == 0
```

<a id="sym-1473800"></a>

## FMovieSceneEntityComponentField::GetEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 240 · function

```
const FMovieSceneEvaluationFieldEntity & FMovieSceneEntityComponentField::GetEntity(int32 EntityIndex) const
```

Возвращает результат индексирования Entities значением EntityIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entities.

Границы Ctags · строки 240–243

```
242 Возвращает Entities[EntityIndex]
```

<a id="sym-1473801"></a>

## FMovieSceneEntityComponentField::FindMetaData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 249 · function

```
const FMovieSceneEvaluationFieldEntityMetaData * FMovieSceneEntityComponentField::FindMetaData(const FMovieSceneEvaluationFieldEntityQuery & InQuery) const
```

AST · строки 249–252

```
251 Возвращает InQuery.MetaDataIndex != INDEX_NONE ? &EntityMetaData[InQuery.MetaDataIndex] : nullptr
```

<a id="sym-1473802"></a>

## FMovieSceneEntityComponentField::FindSharedMetaData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 258 · function

```
const FMovieSceneEvaluationFieldSharedEntityMetaData * FMovieSceneEntityComponentField::FindSharedMetaData(const FMovieSceneEvaluationFieldEntityQuery & InQuery) const
```

AST · строки 258–261

```
260 Возвращает InQuery.Entity.SharedMetaDataIndex != INDEX_NONE ? &SharedMetaData[InQuery.Entity.SharedMetaDataIndex] : nullptr
```

<a id="sym-1473803"></a>

## FMovieSceneEntityComponentField::QueryPersistentEntities

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 271 · prototype

```
void FMovieSceneEntityComponentField::QueryPersistentEntities(FFrameNumber QueryTime,TRange<FFrameNumber> & OutRange,FMovieSceneEvaluationFieldEntitySet & OutEntities) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468708)

Комментарий исходника

```
Query the persistent entities for any given time within a sequence.
@note: Persistent entities should remain alive until they are no longer present at the current time.

@param QueryTime   The time at which to query the field (in the TickResolution of the sequence this was generated from)
@param OutRange    Will receive the hull of the range that was intersected for which the resulting OutEntities remains constant
@param OutEntities A set that will be populated with all the entities that exist at the specified time
```

<a id="sym-1473804"></a>

## FMovieSceneEntityComponentField::QueryPersistentEntities

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 281 · prototype

```
void FMovieSceneEntityComponentField::QueryPersistentEntities(FFrameNumber QueryTime,TFunctionRef<bool (const FMovieSceneEvaluationFieldEntityQuery &)> QueryCallback,TRange<FFrameNumber> & OutRange) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468709)

Комментарий исходника

```
Query the persistent entities for any given time within a sequence.
@note: Persistent entities should remain alive until they are no longer present at the current time.

@param QueryTime     The time at which to query the field (in the TickResolution of the sequence this was generated from)
@param QueryCallback A handler for dealing with the resulting entities
@param OutRange      Will receive the hull of the range that was intersected for which the resulting OutEntities remains constant
```

<a id="sym-1473805"></a>

## FMovieSceneEntityComponentField::HasAnyOneShotEntities

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 286 · prototype

```
bool FMovieSceneEntityComponentField::HasAnyOneShotEntities() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468710)

Комментарий исходника

```
Check whether this field contains any one-shot entities
```

<a id="sym-1473806"></a>

## FMovieSceneEntityComponentField::QueryOneShotEntities

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 295 · prototype

```
void FMovieSceneEntityComponentField::QueryOneShotEntities(const TRange<FFrameNumber> & QueryRange,FMovieSceneEvaluationFieldEntitySet & OutEntityIndices) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468711)

Комментарий исходника

```
Query the one-shot entities that overlap with the specified query range.
@note: One-shot entities only ever live for a single frame of evaluation.

@param QueryRange  The ranger over which to query the field (in the TickResolution of the sequence this was generated from)
@param OutEntities A set that will be populated with all the entities that overlapped at all with the specified range
```

<a id="sym-1473807"></a>

## FMovieSceneEntityComponentFieldBuilder::FMovieSceneEntityComponentFieldBuilder

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 334 · prototype

```
FMovieSceneEntityComponentFieldBuilder::FMovieSceneEntityComponentFieldBuilder(FMovieSceneEntityComponentField * InField)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468695)

Комментарий исходника

```
Construction from a field to populate
```

<a id="sym-1473808"></a>

## FMovieSceneEntityComponentFieldBuilder::~FMovieSceneEntityComponentFieldBuilder

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 339 · prototype

```
FMovieSceneEntityComponentFieldBuilder::~FMovieSceneEntityComponentFieldBuilder()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468696)

Комментарий исходника

```
Destructor that cleans up redundant data if necessary
```

<a id="sym-1473809"></a>

## FMovieSceneEntityComponentFieldBuilder::GetSharedMetaData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 344 · prototype

```
FMovieSceneEvaluationFieldSharedEntityMetaData & FMovieSceneEntityComponentFieldBuilder::GetSharedMetaData()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468698)

Комментарий исходника

```
Access the shared meta-data for all the entities created by this builder.
```

<a id="sym-1473810"></a>

## FMovieSceneEntityComponentFieldBuilder::GetSharedMetaDataIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 349 · prototype

```
int32 FMovieSceneEntityComponentFieldBuilder::GetSharedMetaDataIndex() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468699)

Комментарий исходника

```
Access the index of the shared meta-data of this builder.
```

<a id="sym-1473811"></a>

## FMovieSceneEntityComponentFieldBuilder::AddMetaData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 357 · prototype

```
int32 FMovieSceneEntityComponentFieldBuilder::AddMetaData(const FMovieSceneEvaluationFieldEntityMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468701)

Комментарий исходника

```
Add meta-data to this tree returning its index within this builder

@param InMetaData     The meta-data to add.
@return A unique index for this meta-data within this builder, or INDEX_NONE if the meta-data is redundant
```

<a id="sym-1473812"></a>

## FMovieSceneEntityComponentFieldBuilder::FindOrAddEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 366 · prototype

```
int32 FMovieSceneEntityComponentFieldBuilder::FindOrAddEntity(UObject * EntityOwner,uint32 EntityID=0)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468700)

Комментарий исходника

```
Retrieve an index for the entity that is identified by the specified owner and ID

@param EntityOwner    The owner that produces the entity at runtime. Must implement the IMovieSceneEntityProvider interface
@param EntityID       (Optional) An identifier used to identify the entity inside IMovieSceneEntityProvider::ImportEntityImpl. Could be an index within an array or a set of flags.
@return An index into this builder used to uniquely identify this entity.
```

<a id="sym-1473813"></a>

## FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 377 · prototype

```
void FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity(const TRange<FFrameNumber> & Range,UObject * EntityOwner,uint32 EntityID=0,int32 InMetaDataIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468702)

Комментарий исходника

```
Add a persistent entity to the field for a given range. Equivalent to AddPersistentEntity(Range, FindOrAddEntity(EntityOwner, EntityID)).
@note: Persistent entities remain alive for the entire duration of their applicable ranges.

@param Range          The range within which this entity should be alive
@param EntityOwner    The owner that produces the entity at runtime. Must implement the IMovieSceneEntityProvider interface
@param EntityID       (Optional) An identifier used to identify the entity inside IMovieSceneEntityProvider::ImportEntityImpl. Could be an index within an array or a set of flags.
@param MetaDataIndex  (Optional) Meta-data to use for this entitiy within this range. See AddMetaData.
```

<a id="sym-1473814"></a>

## FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 387 · prototype

```
void FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity(const TRange<FFrameNumber> & Range,int32 LocalIndex,int32 InMetaDataIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468703)

Комментарий исходника

```
Add a persistent entity to the field for a given range
@note: Persistent entities remain alive for the entire duration of their applicable ranges.

@param Range          The range within which this entity should be alive
@param LocalIndex     The index to the entity retrieved from FindOrAddEntity.
@param MetaDataIndex  (Optional) Meta-data to use for this entitiy within this range. See AddMetaData.
```

<a id="sym-1473815"></a>

## FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 398 · prototype

```
void FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity(const TRange<FFrameNumber> & OneShotRange,UObject * EntityOwner,uint32 EntityID=0,int32 InMetaDataIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468704)

Комментарий исходника

```
Add a one-shot entity to the field for a given range. Equivalent to AddOneShotEntity(Range, FindOrAddEntity(EntityOwner, EntityID)).
@note: One-shot entities are only ever alive for a single evaluation, regardless of the range within the field. This makes them ideal for events or triggers.

@param Range          The range within which this entity should be alive
@param EntityOwner    The owner that produces the entity at runtime. Must implement the IMovieSceneEntityProvider interface
@param EntityID       (Optional) An identifier used to identify the entity inside IMovieSceneEntityProvider::ImportEntityImpl. Could be an index within an array or a set of flags.
@param MetaDataIndex  (Optional) Meta-data to use for this entitiy within this range. See AddMetaData.
```

<a id="sym-1473816"></a>

## FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 408 · prototype

```
void FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity(const TRange<FFrameNumber> & OneShotRange,int32 LocalIndex,int32 InMetaDataIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468705)

Комментарий исходника

```
Add a one-shot entity to the field for a given range
@note: One-shot entities are only ever alive for a single evaluation, regardless of the range within the field. This makes them ideal for events or triggers.

@param Range          The range within which this entity should be alive
@param LocalIndex     The index to the entity retrieved from FindOrAddEntity.
@param MetaDataIndex  (Optional) Meta-data to use for this entitiy within this range. See AddMetaData.
```

<a id="sym-1473817"></a>

## FMovieSceneEntityComponentFieldBuilder::LocalEntityIndexToFieldIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 413 · prototype

```
int32 FMovieSceneEntityComponentFieldBuilder::LocalEntityIndexToFieldIndex(int32 LocalIndex)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468706)

Комментарий исходника

```
Convert a user-facing local index into KeyToFieldIndex, into an index within FMovieSceneEntityComponentField::Entities
```

<a id="sym-1473818"></a>

## FMovieSceneEntityComponentFieldBuilder::LocalMetaDataIndexToFieldIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 416 · prototype

```
int32 FMovieSceneEntityComponentFieldBuilder::LocalMetaDataIndexToFieldIndex(int32 LocalIndex)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468707)

Комментарий исходника

```
Convert a user-facing local meta-data index into MetaDataToFieldIndex, into an index within FMovieSceneEntityComponentField::EntityMetaData
```

<a id="sym-1473819"></a>

## FMovieSceneEvaluationFieldTrackPtr::FMovieSceneEvaluationFieldTrackPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 455 · function

```
FMovieSceneEvaluationFieldTrackPtr::FMovieSceneEvaluationFieldTrackPtr()
```

AST · строки 455–455

```
455 Пустое тело функции.
```

<a id="sym-1473820"></a>

## FMovieSceneEvaluationFieldTrackPtr::FMovieSceneEvaluationFieldTrackPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 460 · function

```
FMovieSceneEvaluationFieldTrackPtr::FMovieSceneEvaluationFieldTrackPtr(FMovieSceneSequenceIDRef InSequenceID,FMovieSceneTrackIdentifier InTrackIdentifier)
```

AST · строки 460–463

```
461 Инициализирует — : SequenceID(InSequenceID) , TrackIdentifier(InTrackIdentifier)
463 Пустое тело функции.
```

<a id="sym-1473821"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 468 · function

```
bool operator ==(FMovieSceneEvaluationFieldTrackPtr A,FMovieSceneEvaluationFieldTrackPtr B)
```

AST · строки 468–471

```
470 Возвращает A.TrackIdentifier == B.TrackIdentifier && A.SequenceID == B.SequenceID
```

<a id="sym-1473822"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 476 · function

```
uint32 GetTypeHash(FMovieSceneEvaluationFieldTrackPtr LHS)
```

AST · строки 476–479

```
478 Возвращает HashCombine(GetTypeHash(LHS.TrackIdentifier), GetTypeHash(LHS.SequenceID))
```

<a id="sym-1473823"></a>

## FMovieSceneEvaluationFieldSegmentPtr::FMovieSceneEvaluationFieldSegmentPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 499 · function

```
FMovieSceneEvaluationFieldSegmentPtr::FMovieSceneEvaluationFieldSegmentPtr()
```

AST · строки 499–499

```
499 Пустое тело функции.
```

<a id="sym-1473824"></a>

## FMovieSceneEvaluationFieldSegmentPtr::FMovieSceneEvaluationFieldSegmentPtr

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 504 · function

```
FMovieSceneEvaluationFieldSegmentPtr::FMovieSceneEvaluationFieldSegmentPtr(FMovieSceneSequenceIDRef InSequenceID,FMovieSceneTrackIdentifier InTrackIdentifier,FMovieSceneSegmentIdentifier InSegmentID)
```

AST · строки 504–507

```
505 Инициализирует — : FMovieSceneEvaluationFieldTrackPtr(InSequenceID, InTrackIdentifier) , SegmentID(InSegmentID)
507 Пустое тело функции.
```

<a id="sym-1473825"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 512 · function

```
bool operator ==(FMovieSceneEvaluationFieldSegmentPtr A,FMovieSceneEvaluationFieldSegmentPtr B)
```

AST · строки 512–515

```
514 Возвращает A.SegmentID == B.SegmentID && A.TrackIdentifier == B.TrackIdentifier && A.SequenceID == B.SequenceID
```

<a id="sym-1473826"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 520 · function

```
uint32 GetTypeHash(FMovieSceneEvaluationFieldSegmentPtr LHS)
```

AST · строки 520–523

```
522 Возвращает HashCombine(GetTypeHash(LHS.SegmentID), GetTypeHash(static_cast<FMovieSceneEvaluationFieldTrackPtr&>(LHS)))
```

<a id="sym-1473827"></a>

## FMovieSceneFieldEntry_ChildTemplate::FMovieSceneFieldEntry_ChildTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 547 · function

```
FMovieSceneFieldEntry_ChildTemplate::FMovieSceneFieldEntry_ChildTemplate()
```

AST · строки 547–551

```
548 Инициализирует — : ChildIndex(-1) , Flags(ESectionEvaluationFlags::None) , ForcedTime(TNumericLimits<int32>::Lowest())
551 Пустое тело функции.
```

<a id="sym-1473828"></a>

## FMovieSceneFieldEntry_ChildTemplate::FMovieSceneFieldEntry_ChildTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 553 · function

```
FMovieSceneFieldEntry_ChildTemplate::FMovieSceneFieldEntry_ChildTemplate(uint16 InChildIndex,ESectionEvaluationFlags InFlags,FFrameNumber InForcedTime)
```

AST · строки 553–557

```
554 Инициализирует — : ChildIndex(InChildIndex) , Flags(InFlags) , ForcedTime(InForcedTime)
557 Пустое тело функции.
```

<a id="sym-1473829"></a>

## FMovieSceneEvaluationGroupLUTIndex::FMovieSceneEvaluationGroupLUTIndex

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 575 · function

```
FMovieSceneEvaluationGroupLUTIndex::FMovieSceneEvaluationGroupLUTIndex()
```

AST · строки 575–578

```
576 Инициализирует — : NumInitPtrs(0) , NumEvalPtrs(0)
578 Пустое тело функции.
```

<a id="sym-1473830"></a>

## FMovieSceneEvaluationMetaData::Reset

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 633 · function

```
void FMovieSceneEvaluationMetaData::Reset()
```

AST · строки 633–637

```
635 Вызывает ActiveSequences.Reset()
636 Вызывает ActiveEntities.Reset()
```

<a id="sym-1473831"></a>

## FMovieSceneEvaluationMetaData::DiffSequences

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 646 · prototype

```
void FMovieSceneEvaluationMetaData::DiffSequences(const FMovieSceneEvaluationMetaData & LastFrame,TArray<FMovieSceneSequenceID> * NewSequences,TArray<FMovieSceneSequenceID> * ExpiredSequences) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468717)

Комментарий исходника

```
Diff the active sequences this frame, with the specified previous frame's meta-data

@param LastFrame				Meta-data pertaining to the last frame
@param NewSequences			(Optional) Ptr to an array that will be populated with sequences that are new this frame
@param ExpiredSequences		(Optional) Ptr to an array that will be populated with sequences that are no longer being evaluated
```

<a id="sym-1473832"></a>

## FMovieSceneEvaluationMetaData::DiffEntities

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 655 · prototype

```
void FMovieSceneEvaluationMetaData::DiffEntities(const FMovieSceneEvaluationMetaData & LastFrame,TArray<FMovieSceneOrderedEvaluationKey> * NewKeys,TArray<FMovieSceneOrderedEvaluationKey> * ExpiredKeys) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468718)

Комментарий исходника

```
Diff the active entities (tracks and sections) this frame, with the specified previous frame's meta-data

@param LastFrame				Meta-data pertaining to the last frame
@param NewKeys				(Optional) Ptr to an array that will be populated with entities that are new this frame
@param ExpiredKeys			(Optional) Ptr to an array that will be populated with entities that are no longer being evaluated
```

<a id="sym-1473833"></a>

## FMovieSceneEvaluationField::GetSegmentFromTime

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 680 · prototype

```
int32 FMovieSceneEvaluationField::GetSegmentFromTime(FFrameNumber Time) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468712)

Комментарий исходника

```
Efficiently find the entry that exists at the specified time, if any

@param Time			The time at which to seach
@return The index within Ranges, Groups and MetaData that the current time resides, or INDEX_NONE if there is nothing to do at the requested time
```

<a id="sym-1473834"></a>

## FMovieSceneEvaluationField::OverlapRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 688 · prototype

```
TRange<int32> FMovieSceneEvaluationField::OverlapRange(const TRange<FFrameNumber> & Range) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468713)

Комментарий исходника

```
Deduce the indices into Ranges and Groups that overlap with the specified time range

@param Range			The range to overlap with our field
@return A range of indices for which GetRange() overlaps the specified Range, of the form [First, First+Num)
```

<a id="sym-1473835"></a>

## FMovieSceneEvaluationField::Invalidate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 696 · prototype

```
void FMovieSceneEvaluationField::Invalidate(const TRange<FFrameNumber> & Range)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468714)

Комментарий исходника

```
Invalidate a range in this field

@param Range			The range to overlap with our field
@return A range of indices into Ranges and Groups that overlap with the requested range
```

<a id="sym-1473836"></a>

## FMovieSceneEvaluationField::Insert

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 706 · prototype

```
int32 FMovieSceneEvaluationField::Insert(const TRange<FFrameNumber> & InRange,FMovieSceneEvaluationGroup && InGroup,FMovieSceneEvaluationMetaData && InMetaData)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468715)

Комментарий исходника

```
Insert a new range into this field

@param InRange		The total range to insert to the field. Will potentially be intersected with preexisting adjacent ranges
@param InGroup		The group defining what should happen at this time
@param InMetaData	The meta-data defining efficient access to what happens in this frame
@return The index the entries were inserted at
```

<a id="sym-1473837"></a>

## FMovieSceneEvaluationField::Add

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 715 · prototype

```
void FMovieSceneEvaluationField::Add(const TRange<FFrameNumber> & InRange,FMovieSceneEvaluationGroup && InGroup,FMovieSceneEvaluationMetaData && InMetaData)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468716)

Комментарий исходника

```
Add the specified data to this field, assuming the specified range lies after any other entries

@param InRange		The range to add
@param InGroup		The group defining what should happen at this time
@param InMetaData	The meta-data defining efficient access to what happens in this frame
```

<a id="sym-1473838"></a>

## FMovieSceneEvaluationField::GetSignature

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 721 · function

```
const FGuid & FMovieSceneEvaluationField::GetSignature() const
```

Границы Ctags · строки 721–724

```
723 Возвращает Signature
```

<a id="sym-1473839"></a>

## FMovieSceneEvaluationField::Size

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 730 · function

```
int32 FMovieSceneEvaluationField::Size() const
```

Возвращает результат Ranges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает Ranges.Num()
```

<a id="sym-1473840"></a>

## FMovieSceneEvaluationField::GetRanges

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 738 · function

```
TArrayView<const FMovieSceneFrameRange> FMovieSceneEvaluationField::GetRanges() const
```

AST · строки 738–741

```
740 Возвращает Ranges
```

<a id="sym-1473841"></a>

## FMovieSceneEvaluationField::GetRange

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 748 · function

```
const TRange<FFrameNumber> & FMovieSceneEvaluationField::GetRange(int32 Index) const
```

Границы Ctags · строки 748–751

```
750 Возвращает Ranges[Index].Value
```

<a id="sym-1473842"></a>

## FMovieSceneEvaluationField::GetGroup

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 758 · function

```
const FMovieSceneEvaluationGroup & FMovieSceneEvaluationField::GetGroup(int32 Index) const
```

Возвращает результат индексирования Groups значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Groups.

Границы Ctags · строки 758–761

```
760 Возвращает Groups[Index]
```

<a id="sym-1473843"></a>

## FMovieSceneEvaluationField::GetMetaData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationField.h, строка 768 · function

```
const FMovieSceneEvaluationMetaData & FMovieSceneEvaluationField::GetMetaData(int32 Index) const
```

Возвращает результат индексирования MetaData значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MetaData.

Границы Ctags · строки 768–771

```
770 Возвращает MetaData[Index]
```

<a id="sym-1473844"></a>

## FMovieSceneEvaluationKey::FMovieSceneEvaluationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 19 · function

```
FMovieSceneEvaluationKey::FMovieSceneEvaluationKey()
```

AST · строки 19–23

```
20 Инициализирует — : SequenceID(MovieSceneSequenceID::Invalid) , TrackIdentifier(FMovieSceneTrackIdentifier::Invalid()) , SectionIndex(-1)
23 Пустое тело функции.
```

<a id="sym-1473845"></a>

## FMovieSceneEvaluationKey::FMovieSceneEvaluationKey

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 28 · function

```
FMovieSceneEvaluationKey::FMovieSceneEvaluationKey(FMovieSceneSequenceIDRef InSequenceID,FMovieSceneTrackIdentifier InTrackIdentifier,uint32 InSectionIndex=uint32 (-1))
```

AST · строки 28–32

```
29 Инициализирует — : SequenceID(InSequenceID) , TrackIdentifier(InTrackIdentifier) , SectionIndex(InSectionIndex)
32 Пустое тело функции.
```

<a id="sym-1473846"></a>

## FMovieSceneEvaluationKey::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 37 · function

```
bool FMovieSceneEvaluationKey::IsValid() const
```

AST · строки 37–40

```
39 Возвращает SequenceID != MovieSceneSequenceID::Invalid && TrackIdentifier != FMovieSceneTrackIdentifier::Invalid()
```

<a id="sym-1473847"></a>

## FMovieSceneEvaluationKey::AsSection

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 45 · function

```
FMovieSceneEvaluationKey FMovieSceneEvaluationKey::AsSection(uint32 InSectionIdentifier) const
```

AST · строки 45–50

```
47 Объявляет — FMovieSceneEvaluationKey NewKey = *this;
48 Записывает в NewKey.SectionIndex значение InSectionIdentifier
49 Возвращает NewKey
```

<a id="sym-1473848"></a>

## FMovieSceneEvaluationKey::AsTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 55 · function

```
FMovieSceneEvaluationKey FMovieSceneEvaluationKey::AsTrack() const
```

AST · строки 55–60

```
57 Объявляет — FMovieSceneEvaluationKey NewKey = *this;
58 Записывает в NewKey.SectionIndex значение uint32(-1)
59 Возвращает NewKey
```

<a id="sym-1473849"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 62 · function

```
bool operator ==(const FMovieSceneEvaluationKey & A,const FMovieSceneEvaluationKey & B)
```

AST · строки 62–65

```
64 Возвращает A.TrackIdentifier == B.TrackIdentifier && A.SequenceID == B.SequenceID && A.SectionIndex == B.SectionIndex
```

<a id="sym-1473850"></a>

## operator <

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 67 · function

```
bool operator <(const FMovieSceneEvaluationKey & A,const FMovieSceneEvaluationKey & B)
```

AST · строки 67–85

```
69 Если (A.SequenceID < B.SequenceID)
71   Возвращает true
73 Иначе
73   Если (A.SequenceID > B.SequenceID)
75     Возвращает false
77   Иначе
77     Если (A.TrackIdentifier < B.TrackIdentifier)
79       Возвращает true
81     Иначе
83       Возвращает A.TrackIdentifier == B.TrackIdentifier && A.SectionIndex < B.SectionIndex
```

<a id="sym-1473851"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 87 · function

```
uint32 GetTypeHash(const FMovieSceneEvaluationKey & In)
```

AST · строки 87–90

```
89 Возвращает GetTypeHash(In.SequenceID) ^ (~GetTypeHash(In.TrackIdentifier)) ^ In.SectionIndex
```

<a id="sym-1473852"></a>

## FMovieSceneEvaluationKey::Serialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 93 · function

```
bool FMovieSceneEvaluationKey::Serialize(FArchive & Ar)
```

AST · строки 93–99

```
95 Операция — Ar << SequenceID
96 Операция — Ar << TrackIdentifier
97 Операция — Ar << SectionIndex
98 Возвращает true
```

<a id="sym-1473853"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationKey.h, строка 101 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneEvaluationKey & Key)
```

Границы Ctags · строки 101–105

```
103 Вызывает Key.Serialize(Ar)
104 Возвращает Ar
```

<a id="sym-1473854"></a>

## FMovieSceneEvaluationOperand::FMovieSceneEvaluationOperand

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationOperand.h, строка 21 · function

```
FMovieSceneEvaluationOperand::FMovieSceneEvaluationOperand()
```

AST · строки 21–24

```
22 Инициализирует — : SequenceID(0)
23 Пустое тело функции.
```

<a id="sym-1473855"></a>

## FMovieSceneEvaluationOperand::FMovieSceneEvaluationOperand

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationOperand.h, строка 29 · function

```
FMovieSceneEvaluationOperand::FMovieSceneEvaluationOperand(FMovieSceneSequenceIDRef InSequenceID,const FGuid & InObjectBindingID)
```

AST · строки 29–33

```
30 Инициализирует — : ObjectBindingID(InObjectBindingID) , SequenceID(InSequenceID)
32 Пустое тело функции.
```

<a id="sym-1473856"></a>

## FMovieSceneEvaluationOperand::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationOperand.h, строка 38 · function

```
bool FMovieSceneEvaluationOperand::IsValid() const
```

Результат определяет оператор != для левого операнда SequenceID и правого операнда MovieSceneSequenceID::Invalid.

AST · строки 38–41

```
40 Возвращает SequenceID != MovieSceneSequenceID::Invalid
```

<a id="sym-1473857"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationOperand.h, строка 43 · function

```
bool operator ==(const FMovieSceneEvaluationOperand & A,const FMovieSceneEvaluationOperand & B)
```

AST · строки 43–46

```
45 Возвращает A.SequenceID == B.SequenceID && A.ObjectBindingID == B.ObjectBindingID
```

<a id="sym-1473858"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationOperand.h, строка 48 · function

```
uint32 GetTypeHash(const FMovieSceneEvaluationOperand & In)
```

AST · строки 48–51

```
50 Возвращает HashCombine(GetTypeHash(In.SequenceID), GetTypeHash(In.ObjectBindingID))
```

<a id="sym-1473859"></a>

## FMovieSceneEvaluationScope::FMovieSceneEvaluationScope

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationScope.h, строка 11 · function

```
FMovieSceneEvaluationScope::FMovieSceneEvaluationScope()
```

AST · строки 11–15

```
12 Инициализирует — : Key() , CompletionMode(EMovieSceneCompletionMode::KeepState)
14 Пустое тело функции.
```

<a id="sym-1473860"></a>

## FMovieSceneEvaluationScope::FMovieSceneEvaluationScope

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationScope.h, строка 17 · function

```
FMovieSceneEvaluationScope::FMovieSceneEvaluationScope(const FMovieSceneEvaluationKey & InKey,EMovieSceneCompletionMode InCompletionMode)
```

AST · строки 17–21

```
18 Инициализирует — : Key(InKey) , CompletionMode(InCompletionMode)
20 Пустое тело функции.
```

<a id="sym-1473861"></a>

## UE::MovieScene::IObjectBindingNotifyPlaybackCapability::NotifyBindingsChanged

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 50 · function

```
UE_DECLARE_MOVIESCENE_PLAYBACK_CAPABILITY_API (,IObjectBindingNotifyPlaybackCapability)void UE::MovieScene::IObjectBindingNotifyPlaybackCapability::NotifyBindingsChanged()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1473862"></a>

## UE::MovieScene::IObjectBindingNotifyPlaybackCapability::NotifyBindingUpdate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 53 · function

```
void UE::MovieScene::IObjectBindingNotifyPlaybackCapability::NotifyBindingUpdate(const FGuid & InBindingId,FMovieSceneSequenceIDRef InSequenceID,TArrayView<TWeakObjectPtr<>> BoundObjects)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1473863"></a>

## UE::MovieScene::IStaticBindingOverridesPlaybackCapability::~IStaticBindingOverridesPlaybackCapability

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 63 · prototype

```
,IStaticBindingOverridesPlaybackCapability UE::MovieScene::IStaticBindingOverridesPlaybackCapability::~IStaticBindingOverridesPlaybackCapability()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473864"></a>

## UE::MovieScene::IStaticBindingOverridesPlaybackCapability::GetBindingOverride

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 66 · prototype

```
FMovieSceneEvaluationOperand * UE::MovieScene::IStaticBindingOverridesPlaybackCapability::GetBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473865"></a>

## UE::MovieScene::IStaticBindingOverridesPlaybackCapability::AddBindingOverride

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 68 · prototype

```
void UE::MovieScene::IStaticBindingOverridesPlaybackCapability::AddBindingOverride(const FMovieSceneEvaluationOperand & InOperand,const FMovieSceneEvaluationOperand & InOverrideOperand)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473866"></a>

## UE::MovieScene::IStaticBindingOverridesPlaybackCapability::RemoveBindingOverride

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 70 · prototype

```
void UE::MovieScene::IStaticBindingOverridesPlaybackCapability::RemoveBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1473867"></a>

## UE::MovieScene::FStaticBindingOverrides::GetBindingOverride

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 78 · prototype

```
UE_API FMovieSceneEvaluationOperand * UE::MovieScene::FStaticBindingOverrides::GetBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1473868"></a>

## UE::MovieScene::FStaticBindingOverrides::AddBindingOverride

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 79 · prototype

```
UE_API void UE::MovieScene::FStaticBindingOverrides::AddBindingOverride(const FMovieSceneEvaluationOperand & InOperand,const FMovieSceneEvaluationOperand & InOverrideOperand)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468720)

<a id="sym-1473869"></a>

## UE::MovieScene::FStaticBindingOverrides::RemoveBindingOverride

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 80 · prototype

```
UE_API void UE::MovieScene::FStaticBindingOverrides::RemoveBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468721)

<a id="sym-1473870"></a>

## FMovieSceneObjectCache::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 97 · prototype

```
FMovieSceneObjectCache::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingInvalidated,const FGuid &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingInvalidated,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1473871"></a>

## FMovieSceneObjectCache::FindBoundObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 110 · prototype

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectCache::FindBoundObjects(const FGuid & InBindingID,TSharedRef<const FSharedPlaybackState> InSharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468723)

Комментарий исходника

```
Find all objects that are bound to the specified binding ID
@note Will look up, and cache any objects if the cache has been invalidated

@param InBindingID		The object binding GUID for a spawnable or posessable in a UMovieScene
@param Player			The movie scene player that is playing back the sequence
@return An iterable type of all objects bound to the specified ID.
```

<a id="sym-1473872"></a>

## FMovieSceneObjectCache::IterateBoundObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 119 · prototype

```
TArrayView<const TWeakObjectPtr<>> FMovieSceneObjectCache::IterateBoundObjects(const FGuid & InBindingID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468724)

Комментарий исходника

```
Find all objects that are bound to the specified binding ID
@note Does not update bindings if they are out of date, or invalid

@param InBindingID		The object binding GUID for a spawnable or posessable in a UMovieScene
@return An iterable type of all objects bound to the specified ID.
```

<a id="sym-1473873"></a>

## FMovieSceneObjectCache::SetSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 127 · prototype

```
void FMovieSceneObjectCache::SetSequence(UMovieSceneSequence & InSequence,FMovieSceneSequenceIDRef InSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468737)

Комментарий исходника

```
Set the sequence that this cache applies to

@param InSequence		The sequence that this cache applies to
@param InSequenceID		The ID of the sequence within the root sequence
```

<a id="sym-1473874"></a>

## FMovieSceneObjectCache::FindObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 137 · prototype

```
FGuid FMovieSceneObjectCache::FindObjectId(UObject & InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468725)

Комментарий исходника

```
Attempt deduce the posessable or spawnable that relates to the specified object
@note Will forcably resolve any out of date bindings in the entire sequence

@param InObject			The object whose binding ID is to be find
@param Player			The movie scene player that is playing back the sequence
@return The object's spawnable or possessable GUID, or a zero GUID if it was not found
```

<a id="sym-1473875"></a>

## FMovieSceneObjectCache::FindCachedObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 147 · prototype

```
FGuid FMovieSceneObjectCache::FindCachedObjectId(UObject & InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468726)

Комментарий исходника

```
Attempt deduce the posessable or spawnable that relates to the specified object
@note Does not clear the existing cache

@param InObject			The object whose binding ID is to be find
@param Player			The movie scene player that is playing back the sequence
@return The object's spawnable or possessable GUID, or a zero GUID if it was not found
```

<a id="sym-1473876"></a>

## FMovieSceneObjectCache::InvalidateExpiredObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 152 · prototype

```
void FMovieSceneObjectCache::InvalidateExpiredObjects()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468728)

Комментарий исходника

```
Invalidate any object bindings for objects that have been destroyed
```

<a id="sym-1473877"></a>

## FMovieSceneObjectCache::Invalidate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 159 · prototype

```
void FMovieSceneObjectCache::Invalidate(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468733)

Комментарий исходника

```
Invalidate the object bindings for a specific object binding ID in this sequence

@param InGuid			The object binding ID to invalidate bindings for
```

<a id="sym-1473878"></a>

## FMovieSceneObjectCache::Invalidate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 168 · prototype

```
void FMovieSceneObjectCache::Invalidate(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468734)

Комментарий исходника

```
Invalidate the object bindings for a specific object binding ID in the specified sequence ID.
If the sequence ID matches this one, then we will look for the guid in this sequence. 
If it does not, then we will see if any of our object bindings reference that one, and if so, they will be invalidated.

@param InGuid			The object binding ID to invalidate bindings for
```

<a id="sym-1473879"></a>

## FMovieSceneObjectCache::InvalidateIfValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 175 · prototype

```
void FMovieSceneObjectCache::InvalidateIfValid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468729)

Комментарий исходника

```
Invalidate the object bindings for a specific object binding ID if they are not already invalidated

@param InGuid			The object binding ID to invalidate bindings for
```

<a id="sym-1473880"></a>

## FMovieSceneObjectCache::GetBindingActivation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 181 · prototype

```
bool FMovieSceneObjectCache::GetBindingActivation(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468730)

Комментарий исходника

```
Gets the current activation on the provided binding. If no binding lifetime track is present, true will be returned.
@param InGuid			The object binding ID
```

<a id="sym-1473881"></a>

## FMovieSceneObjectCache::SetBindingActivation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 187 · prototype

```
void FMovieSceneObjectCache::SetBindingActivation(const FGuid & InGuid,bool bActive)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468731)

Комментарий исходника

```
Sets the binding to either active or inactive. Inactive bindings will invalidate and not resolve while inactive.
@param InGuid			The object binding ID
@param bActive		    Where to activate or deactivate the binding.
```

<a id="sym-1473882"></a>

## FMovieSceneObjectCache::Clear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 192 · prototype

```
void FMovieSceneObjectCache::Clear(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468736)

Комментарий исходника

```
Completely erase all knowledge of, anc caches for all object bindings
```

<a id="sym-1473883"></a>

## FMovieSceneObjectCache::GetSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 197 · function

```
UMovieSceneSequence * FMovieSceneObjectCache::GetSequence() const
```

Возвращает результат WeakSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает WeakSequence.Get()
```

<a id="sym-1473884"></a>

## FMovieSceneObjectCache::GetSerialNumber

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 202 · function

```
uint32 FMovieSceneObjectCache::GetSerialNumber() const
```

AST · строки 202–202

```
202 Возвращает SerialNumber
```

<a id="sym-1473885"></a>

## FMovieSceneObjectCache::FilterObjectBindings

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 211 · prototype

```
void FMovieSceneObjectCache::FilterObjectBindings(UObject * PredicateObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468727)

Комментарий исходника

```
Filter all the object bindings in this object cache that contain the specified predicate object

@param PredicateObject		The object to filter by. Any bindings referencing this object will be added to the output array.
@param Player				The movie scene player that is playing back the sequence
@param OutBindings			(mandatory) Array to populate with bindings that relate to the object
```

<a id="sym-1473886"></a>

## FMovieSceneObjectCache::FindBoundObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 217 · prototype

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectCache::FindBoundObjects(const FGuid & InBindingID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468741)

<a id="sym-1473887"></a>

## FMovieSceneObjectCache::SetSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 218 · prototype

```
void FMovieSceneObjectCache::SetSequence(UMovieSceneSequence & InSequence,FMovieSceneSequenceIDRef InSequenceID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468742)

<a id="sym-1473888"></a>

## FMovieSceneObjectCache::FindObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 219 · prototype

```
FGuid FMovieSceneObjectCache::FindObjectId(UObject & InObject,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468743)

<a id="sym-1473889"></a>

## FMovieSceneObjectCache::FindCachedObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 220 · prototype

```
FGuid FMovieSceneObjectCache::FindCachedObjectId(UObject & InObject,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468744)

<a id="sym-1473890"></a>

## FMovieSceneObjectCache::Clear

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 221 · prototype

```
void FMovieSceneObjectCache::Clear(IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468745)

<a id="sym-1473891"></a>

## FMovieSceneObjectCache::FilterObjectBindings

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 222 · prototype

```
void FMovieSceneObjectCache::FilterObjectBindings(UObject * PredicateObject,IMovieScenePlayer & Player,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468746)

<a id="sym-1473892"></a>

## FMovieSceneObjectCache::UpdateBindings

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 231 · prototype

```
void FMovieSceneObjectCache::UpdateBindings(const FGuid & InGuid,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468738)

Комментарий исходника

```
Update the bindings for the specified GUID

@param InGuid			The object binding ID to update bindings for
@param SharedPlaybackState  The playback state for the sequence
```

<a id="sym-1473893"></a>

## FMovieSceneObjectCache::InvalidateInternal

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 236 · prototype

```
bool FMovieSceneObjectCache::InvalidateInternal(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468735)

Комментарий исходника

```
Invalidate the object bindings for a specific object binding ID
```

<a id="sym-1473894"></a>

## FMovieSceneObjectCache::InvalidateIfValidInternal

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 241 · prototype

```
bool FMovieSceneObjectCache::InvalidateIfValidInternal(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468732)

Комментарий исходника

```
Invalidate the object bindings for a specific object binding ID if they are not already invalidated
```

<a id="sym-1473895"></a>

## FMovieSceneObjectCache::UpdateSerialNumber

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 246 · prototype

```
void FMovieSceneObjectCache::UpdateSerialNumber()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468740)

Комментарий исходника

```
Update the serial number of this instance.
```

<a id="sym-1473896"></a>

## FMovieSceneObjectCache::TFastGuidKeyFuncs::GetSetKey

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 268 · function

```
KeyInitType FMovieSceneObjectCache::TFastGuidKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 268–271

```
270 Возвращает Element.Key
```

<a id="sym-1473897"></a>

## FMovieSceneObjectCache::TFastGuidKeyFuncs::Matches

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 272 · function

```
bool FMovieSceneObjectCache::TFastGuidKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 272–275

```
274 Возвращает A == B
```

<a id="sym-1473898"></a>

## FMovieSceneObjectCache::TFastGuidKeyFuncs::GetKeyHash

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 276 · function

```
uint32 FMovieSceneObjectCache::TFastGuidKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 276–279

```
278 Возвращает Key.A ^ Key.B ^ Key.C ^ Key.D
```

<a id="sym-1473899"></a>

## FMovieSceneEvaluationState::FMovieSceneEvaluationState

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 312 · prototype

```
,FMovieSceneEvaluationState FMovieSceneEvaluationState::FMovieSceneEvaluationState()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473900"></a>

## FMovieSceneEvaluationState::FMovieSceneEvaluationState

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 313 · prototype

```
FMovieSceneEvaluationState::FMovieSceneEvaluationState(const FMovieSceneEvaluationState &)
```

Явное объявление · строки 313–313

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1473901"></a>

## FMovieSceneEvaluationState::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 314 · prototype

```
FMovieSceneEvaluationState & FMovieSceneEvaluationState::operator =(const FMovieSceneEvaluationState &)
```

Явное объявление · строки 314–314

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1473902"></a>

## FMovieSceneEvaluationState::AssignSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 322 · prototype

```
void FMovieSceneEvaluationState::AssignSequence(FMovieSceneSequenceIDRef InSequenceID,UMovieSceneSequence & InSequence,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468752)

Комментарий исходника

```
Assign a sequence to a specific ID

@param InSequenceID		The sequence ID to assign to
@param InSequence		The sequence to assign
```

<a id="sym-1473903"></a>

## FMovieSceneEvaluationState::FindSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 329 · prototype

```
UMovieSceneSequence * FMovieSceneEvaluationState::FindSequence(FMovieSceneSequenceIDRef InSequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468753)

Комментарий исходника

```
Attempt to locate a sequence from its ID

@param InSequenceID		The sequence ID to lookup
```

<a id="sym-1473904"></a>

## FMovieSceneEvaluationState::FindSequenceId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 336 · prototype

```
FMovieSceneSequenceID FMovieSceneEvaluationState::FindSequenceId(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468755)

Комментарий исходника

```
Attempt to locate a sequence ID from a sequence

@param InSequence		The sequence to look up
```

<a id="sym-1473905"></a>

## FMovieSceneEvaluationState::FindSequenceId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 337 · prototype

```
FMovieSceneSequenceID FMovieSceneEvaluationState::FindSequenceId(const UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468754)

<a id="sym-1473906"></a>

## FMovieSceneEvaluationState::FindObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 347 · prototype

```
FGuid FMovieSceneEvaluationState::FindObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468756)

Комментарий исходника

```
Attempt deduce the posessable or spawnable that relates to the specified object
@note Will forcably resolve any out of date bindings in the entire sequence

@param InObject			The object whose binding ID is to be find
@param Player			The movie scene player that is playing back the sequence
@return The object's spawnable or possessable GUID, or a zero GUID if it was not found
```

<a id="sym-1473907"></a>

## FMovieSceneEvaluationState::FindCachedObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 357 · prototype

```
FGuid FMovieSceneEvaluationState::FindCachedObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468757)

Комментарий исходника

```
Attempt deduce the posessable or spawnable that relates to the specified object
@note Does not clear the existing cache

@param InObject			The object whose binding ID is to be find
@param Player			The movie scene player that is playing back the sequence
@return The object's spawnable or possessable GUID, or a zero GUID if it was not found
```

<a id="sym-1473908"></a>

## FMovieSceneEvaluationState::FilterObjectBindings

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 366 · prototype

```
void FMovieSceneEvaluationState::FilterObjectBindings(UObject * PredicateObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468758)

Комментарий исходника

```
Filter all the object bindings in this object cache that contain the specified predicate object

@param PredicateObject		The object to filter by. Any bindings referencing this object will be added to the output array.
@param Player				The movie scene player that is playing back the sequence
@param OutBindings			(mandatory) Array to populate with bindings that relate to the object
```

<a id="sym-1473909"></a>

## FMovieSceneEvaluationState::FindObjectCache

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 373 · function

```
FMovieSceneObjectCache * FMovieSceneEvaluationState::FindObjectCache(FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 373–380

```
375 Если (FVersionedObjectCache* Cache = ObjectCaches.Find(SequenceID))
377   Возвращает &Cache->ObjectCache
379 Возвращает nullptr
```

<a id="sym-1473910"></a>

## FMovieSceneEvaluationState::FindObjectCache

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 387 · function

```
const FMovieSceneObjectCache * FMovieSceneEvaluationState::FindObjectCache(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 387–394

```
389 Если (const FVersionedObjectCache* Cache = ObjectCaches.Find(SequenceID))
391   Возвращает &Cache->ObjectCache
393 Возвращает nullptr
```

<a id="sym-1473911"></a>

## FMovieSceneEvaluationState::GetObjectCache

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 401 · function

```
FMovieSceneObjectCache & FMovieSceneEvaluationState::GetObjectCache(FMovieSceneSequenceIDRef SequenceID)
```

Границы Ctags · строки 401–409

```
403 Объявляет — FVersionedObjectCache* Cache = ObjectCaches.Find(SequenceID);
404 Если (!Cache)
406   Записывает в Cache значение &ObjectCaches.Add(SequenceID, FVersionedObjectCache())
408 Возвращает Cache->ObjectCache
```

<a id="sym-1473912"></a>

## FMovieSceneEvaluationState::FindBoundObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 420 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneEvaluationState::FindBoundObjects(const FGuid & ObjectBindingID,FMovieSceneSequenceIDRef SequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 420–429

```
422 Объявляет — FMovieSceneObjectCache* Cache = FindObjectCache(SequenceID);
423 Если (Cache)
425   Возвращает Cache->FindBoundObjects(ObjectBindingID, SharedPlaybackState)
428 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1473913"></a>

## FMovieSceneEvaluationState::FindBoundObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 439 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneEvaluationState::FindBoundObjects(const FMovieSceneEvaluationOperand & Operand,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Возвращает результат FindBoundObjects с аргументами Operand.ObjectBindingID, Operand.SequenceID, SharedPlaybackState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает FindBoundObjects(Operand.ObjectBindingID, Operand.SequenceID, SharedPlaybackState)
```

<a id="sym-1473914"></a>

## FMovieSceneEvaluationState::InvalidateExpiredObjects

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 447 · prototype

```
void FMovieSceneEvaluationState::InvalidateExpiredObjects()
```

Комментарий исходника

```
Invalidate any object caches that may now contain expired objects
```

<a id="sym-1473915"></a>

## FMovieSceneEvaluationState::Invalidate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 455 · prototype

```
void FMovieSceneEvaluationState::Invalidate(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468748)

Комментарий исходника

```
Forcably invalidate the specified object binding in the specified sequence

@param InGuid			The object binding ID to invalidate
@param InSequenceID		The sequence ID to which the object binding belongs
```

<a id="sym-1473916"></a>

## FMovieSceneEvaluationState::GetBindingActivation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 462 · prototype

```
bool FMovieSceneEvaluationState::GetBindingActivation(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468749)

Комментарий исходника

```
Gets the current activation on the provided binding. If no binding lifetime track is present, true will be returned.
@param InGuid			The object binding ID
@param InSequenceID		The sequence ID to which the object binding belongs
```

<a id="sym-1473917"></a>

## FMovieSceneEvaluationState::SetBindingActivation

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 469 · prototype

```
void FMovieSceneEvaluationState::SetBindingActivation(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID,bool bActive)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468750)

Комментарий исходника

```
Sets the binding to either active or inactive. Inactive bindings will invalidate and not resolve while inactive. 
@param InGuid			The object binding ID
@param InSequenceID		The sequence ID to which the object binding belongs
@param bActive		    Where to activate or deactivate the binding.
```

<a id="sym-1473918"></a>

## FMovieSceneEvaluationState::ClearObjectCaches

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 474 · prototype

```
void FMovieSceneEvaluationState::ClearObjectCaches(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468751)

Комментарий исходника

```
Forcably clear all object caches
```

<a id="sym-1473919"></a>

## FMovieSceneEvaluationState::GetSerialNumber

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 479 · prototype

```
uint32 FMovieSceneEvaluationState::GetSerialNumber()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468759)

Комментарий исходника

```
Get the serial number for this state.
```

<a id="sym-1473920"></a>

## FMovieSceneEvaluationState::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 490 · prototype

```
void FMovieSceneEvaluationState::Initialize(TSharedRef<const FSharedPlaybackState> Owner)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468760)

Комментарий исходника

```
IPlaybackCapability members
```

<a id="sym-1473921"></a>

## FMovieSceneEvaluationState::OnSubInstanceCreated

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 491 · prototype

```
void FMovieSceneEvaluationState::OnSubInstanceCreated(TSharedRef<const FSharedPlaybackState> Owner,const UE::MovieScene::FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468761)

<a id="sym-1473922"></a>

## FMovieSceneEvaluationState::RegisterObjectCacheEvents

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 496 · prototype

```
void FMovieSceneEvaluationState::RegisterObjectCacheEvents(UMovieSceneEntitySystemLinker * Linker,const UE::MovieScene::FInstanceHandle & InstanceHandle,const FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468762)

<a id="sym-1473923"></a>

## FMovieSceneEvaluationState::AssignSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 502 · prototype

```
void FMovieSceneEvaluationState::AssignSequence(FMovieSceneSequenceIDRef InSequenceID,UMovieSceneSequence & InSequence,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468763)

<a id="sym-1473924"></a>

## FMovieSceneEvaluationState::FindObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 503 · prototype

```
FGuid FMovieSceneEvaluationState::FindObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468764)

<a id="sym-1473925"></a>

## FMovieSceneEvaluationState::FindCachedObjectId

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 504 · prototype

```
FGuid FMovieSceneEvaluationState::FindCachedObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468765)

<a id="sym-1473926"></a>

## FMovieSceneEvaluationState::FilterObjectBindings

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 505 · prototype

```
void FMovieSceneEvaluationState::FilterObjectBindings(UObject * PredicateObject,IMovieScenePlayer & Player,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468766)

<a id="sym-1473927"></a>

## FMovieSceneEvaluationState::ClearObjectCaches

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationState.h, строка 506 · prototype

```
void FMovieSceneEvaluationState::ClearObjectCaches(IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468767)

<a id="sym-1473928"></a>

## FMovieSceneTemplateGenerationLedger::FindTrackIdentifier

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 44 · prototype

```
FMovieSceneTrackIdentifier FMovieSceneTemplateGenerationLedger::FindTrackIdentifier(const FGuid & InSignature) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468769)

Комментарий исходника

```
Lookup a track identifier by its originating signature
```

<a id="sym-1473929"></a>

## FMovieSceneTemplateGenerationLedger::AddTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 49 · prototype

```
void FMovieSceneTemplateGenerationLedger::AddTrack(const FGuid & InSignature,FMovieSceneTrackIdentifier Identifier)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468770)

Комментарий исходника

```
Add a new track for the specified signature. Signature must not have already been used
```

<a id="sym-1473930"></a>

## FMovieSceneTemplateGenerationLedger::ContainsSubSection

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 54 · function

```
bool FMovieSceneTemplateGenerationLedger::ContainsSubSection(const FGuid & InSignature)
```

Возвращает результат SubSectionRanges.Contains с аргументами InSignature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает SubSectionRanges.Contains(InSignature)
```

<a id="sym-1473931"></a>

## FMovieSceneSubSectionData::FMovieSceneSubSectionData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 80 · function

```
FMovieSceneSubSectionData::FMovieSceneSubSectionData()
```

AST · строки 80–80

```
80 Инициализирует — : Flags(ESectionEvaluationFlags::None)
80 Пустое тело функции.
```

<a id="sym-1473932"></a>

## FMovieSceneSubSectionData::FMovieSceneSubSectionData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 82 · prototype

```
FMovieSceneSubSectionData::FMovieSceneSubSectionData(UMovieSceneSubSection & InSubSection,const FGuid & InObjectBindingId,ESectionEvaluationFlags InFlags)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468768)

<a id="sym-1473933"></a>

## operator <<

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 84 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneSubSectionData & In)
```

Границы Ctags · строки 84–87

```
86 Возвращает Ar << In.Section << In.ObjectBindingId << In.Flags
```

<a id="sym-1473934"></a>

## operator ==

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 89 · function

```
bool operator ==(const FMovieSceneSubSectionData & A,const FMovieSceneSubSectionData & B)
```

AST · строки 89–92

```
91 Возвращает A.Section == B.Section && A.ObjectBindingId == B.ObjectBindingId && A.Flags == B.Flags
```

<a id="sym-1473935"></a>

## FMovieSceneEvaluationTemplateSerialNumber::FMovieSceneEvaluationTemplateSerialNumber

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 116 · function

```
FMovieSceneEvaluationTemplateSerialNumber::FMovieSceneEvaluationTemplateSerialNumber()
```

AST · строки 116–118

```
117 Инициализирует — : Value(0)
118 Пустое тело функции.
```

<a id="sym-1473936"></a>

## FMovieSceneEvaluationTemplateSerialNumber::GetValue

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 123 · function

```
uint32 FMovieSceneEvaluationTemplateSerialNumber::GetValue() const
```

AST · строки 123–126

```
125 Возвращает Value
```

<a id="sym-1473937"></a>

## FMovieSceneEvaluationTemplateSerialNumber::Increment

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 131 · function

```
void FMovieSceneEvaluationTemplateSerialNumber::Increment()
```

AST · строки 131–134

```
133 Операция — ++Value
```

<a id="sym-1473938"></a>

## FMovieSceneEvaluationTemplateSerialNumber::FMovieSceneEvaluationTemplateSerialNumber

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 143 · function

```
FMovieSceneEvaluationTemplateSerialNumber::FMovieSceneEvaluationTemplateSerialNumber(const FMovieSceneEvaluationTemplateSerialNumber &)
```

AST · строки 143–143

```
143 Инициализирует — : Value(0)
143 Пустое тело функции.
```

<a id="sym-1473939"></a>

## FMovieSceneEvaluationTemplateSerialNumber::FMovieSceneEvaluationTemplateSerialNumber

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 144 · function

```
FMovieSceneEvaluationTemplateSerialNumber::FMovieSceneEvaluationTemplateSerialNumber(FMovieSceneEvaluationTemplateSerialNumber &&)
```

AST · строки 144–144

```
144 Инициализирует — : Value(0)
144 Пустое тело функции.
```

<a id="sym-1473940"></a>

## FMovieSceneEvaluationTemplateSerialNumber::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 146 · function

```
FMovieSceneEvaluationTemplateSerialNumber & FMovieSceneEvaluationTemplateSerialNumber::operator =(const FMovieSceneEvaluationTemplateSerialNumber &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 146–146

```
146 Возвращает *this
```

<a id="sym-1473941"></a>

## FMovieSceneEvaluationTemplateSerialNumber::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 147 · function

```
FMovieSceneEvaluationTemplateSerialNumber & FMovieSceneEvaluationTemplateSerialNumber::operator =(FMovieSceneEvaluationTemplateSerialNumber &&)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 147–147

```
147 Возвращает *this
```

<a id="sym-1473942"></a>

## FMovieSceneEvaluationTemplate::FindTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 168 · function

```
FMovieSceneEvaluationTrack * FMovieSceneEvaluationTemplate::FindTrack(FMovieSceneTrackIdentifier Identifier)
```

AST · строки 168–177

```
171 Если (FMovieSceneEvaluationTrack* Track = Tracks.Find(Identifier))
173   Возвращает Track
176 Возвращает StaleTracks.Find(Identifier)
```

<a id="sym-1473943"></a>

## FMovieSceneEvaluationTemplate::FindTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 182 · function

```
const FMovieSceneEvaluationTrack * FMovieSceneEvaluationTemplate::FindTrack(FMovieSceneTrackIdentifier Identifier) const
```

AST · строки 182–191

```
185 Если (const FMovieSceneEvaluationTrack* Track = Tracks.Find(Identifier))
187   Возвращает Track
190 Возвращает StaleTracks.Find(Identifier)
```

<a id="sym-1473944"></a>

## FMovieSceneEvaluationTemplate::FindTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 196 · function

```
FMovieSceneEvaluationTrack * FMovieSceneEvaluationTemplate::FindTrack(const FGuid & InSignature)
```

AST · строки 196–199

```
198 Возвращает FindTrack(TemplateLedger.FindTrackIdentifier(InSignature))
```

<a id="sym-1473945"></a>

## FMovieSceneEvaluationTemplate::FindTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 204 · function

```
const FMovieSceneEvaluationTrack * FMovieSceneEvaluationTemplate::FindTrack(const FGuid & InSignature) const
```

AST · строки 204–207

```
206 Возвращает FindTrack(TemplateLedger.FindTrackIdentifier(InSignature))
```

<a id="sym-1473946"></a>

## FMovieSceneEvaluationTemplate::IsTrackStale

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 212 · function

```
bool FMovieSceneEvaluationTemplate::IsTrackStale(FMovieSceneTrackIdentifier Identifier) const
```

Возвращает результат StaleTracks.Contains с аргументами Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает StaleTracks.Contains(Identifier)
```

<a id="sym-1473947"></a>

## FMovieSceneEvaluationTemplate::AddTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 220 · prototype

```
FMovieSceneTrackIdentifier FMovieSceneEvaluationTemplate::AddTrack(const FGuid & InSignature,FMovieSceneEvaluationTrack && InTrack)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468772)

Комментарий исходника

```
Add a new track for the specified identifier
```

<a id="sym-1473948"></a>

## FMovieSceneEvaluationTemplate::RemoveTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 225 · prototype

```
void FMovieSceneEvaluationTemplate::RemoveTrack(const FGuid & InSignature)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468773)

Комментарий исходника

```
Remove any tracks that correspond to the specified signature
```

<a id="sym-1473949"></a>

## FMovieSceneEvaluationTemplate::GetTracks

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 230 · prototype

```
const TMap<FMovieSceneTrackIdentifier,FMovieSceneEvaluationTrack> & FMovieSceneEvaluationTemplate::GetTracks() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468775)

Комментарий исходника

```
Iterate this template's tracks.
```

<a id="sym-1473950"></a>

## FMovieSceneEvaluationTemplate::GetTracks

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 237 · prototype

```
TMap<FMovieSceneTrackIdentifier,FMovieSceneEvaluationTrack> & FMovieSceneEvaluationTemplate::GetTracks()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468776)

Комментарий исходника

```
Iterate this template's tracks (non-const).
NOTE that this is intended for use during the compilation phase in-editor. 
Beware of using this to modify tracks afterwards as it will almost certainly break evaluation.
```

<a id="sym-1473951"></a>

## FMovieSceneEvaluationTemplate::GetStaleTracks

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 242 · prototype

```
const TMap<FMovieSceneTrackIdentifier,FMovieSceneEvaluationTrack> & FMovieSceneEvaluationTemplate::GetStaleTracks() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468777)

Комментарий исходника

```
Access this template's stale tracks.
```

<a id="sym-1473952"></a>

## FMovieSceneEvaluationTemplate::PostSerialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 248 · prototype

```
void FMovieSceneEvaluationTemplate::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468771)

<a id="sym-1473953"></a>

## FMovieSceneEvaluationTemplate::PurgeStaleTracks

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 254 · function

```
void FMovieSceneEvaluationTemplate::PurgeStaleTracks()
```

Передаёт управление StaleTracks.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает StaleTracks.Reset()
```

<a id="sym-1473954"></a>

## FMovieSceneEvaluationTemplate::GetLedger

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 264 · function

```
const FMovieSceneTemplateGenerationLedger & FMovieSceneEvaluationTemplate::GetLedger() const
```

Границы Ctags · строки 264–267

```
266 Возвращает TemplateLedger
```

<a id="sym-1473955"></a>

## FMovieSceneEvaluationTemplate::RemoveStaleData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplate.h, строка 272 · prototype

```
void FMovieSceneEvaluationTemplate::RemoveStaleData(const TSet<FGuid> & ActiveSignatures)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468774)

Комментарий исходника

```
Remove any data within this template that does not reside in the specified set of signatures
```

<a id="sym-1473956"></a>

## FMovieSceneRootEvaluationTemplateInstance::FMovieSceneRootEvaluationTemplateInstance

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 42 · prototype

```
FMovieSceneRootEvaluationTemplateInstance::FMovieSceneRootEvaluationTemplateInstance()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468779)

<a id="sym-1473957"></a>

## FMovieSceneRootEvaluationTemplateInstance::~FMovieSceneRootEvaluationTemplateInstance

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 44 · prototype

```
FMovieSceneRootEvaluationTemplateInstance::~FMovieSceneRootEvaluationTemplateInstance()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468781)

<a id="sym-1473958"></a>

## FMovieSceneRootEvaluationTemplateInstance::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 53 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::Initialize(UMovieSceneSequence & RootSequence,IMovieScenePlayer & Player,UMovieSceneCompiledDataManager * InCompiledDataManager)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468783)

Комментарий исходника

```
Initialize this template instance with the specified sequence

@param RootSequence				The sequence play back
@param Player					The player responsible for playback
@param TemplateStore				Template store responsible for supplying templates for a given sequence
```

<a id="sym-1473959"></a>

## FMovieSceneRootEvaluationTemplateInstance::Initialize

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 59 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::Initialize(TSharedRef<UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468785)

Комментарий исходника

```
Initialize this template instance as a "dormant" wrapper around an already
existing shared playback state.
```

<a id="sym-1473960"></a>

## FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 66 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking(FMovieSceneContext Context)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468787)

Комментарий исходника

```
Evaluate this sequence in a synchronous way.

@param Context				Evaluation context containing the time (or range) to evaluate
```

<a id="sym-1473961"></a>

## FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 69 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking(FMovieSceneContext Context,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468786)

<a id="sym-1473962"></a>

## FMovieSceneRootEvaluationTemplateInstance::ResetDirectorInstances

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 72 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::ResetDirectorInstances()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468788)

<a id="sym-1473963"></a>

## FMovieSceneRootEvaluationTemplateInstance::IsValid

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 74 · prototype

```
bool FMovieSceneRootEvaluationTemplateInstance::IsValid() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468789)

<a id="sym-1473964"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 76 · prototype

```
TSharedPtr<UE::MovieScene::FSharedPlaybackState> FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468790)

<a id="sym-1473965"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 78 · prototype

```
TSharedPtr<const UE::MovieScene::FSharedPlaybackState> FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468791)

<a id="sym-1473966"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRootInstanceHandle

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 80 · prototype

```
UE::MovieScene::FRootInstanceHandle FMovieSceneRootEvaluationTemplateInstance::GetRootInstanceHandle() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468792)

<a id="sym-1473967"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRootSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 82 · prototype

```
UMovieSceneSequence * FMovieSceneRootEvaluationTemplateInstance::GetRootSequence() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468793)

<a id="sym-1473968"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 84 · prototype

```
FMovieSceneCompiledDataID FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataID() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468794)

<a id="sym-1473969"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataManager

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 86 · prototype

```
UMovieSceneCompiledDataManager * FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataManager() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468795)

<a id="sym-1473970"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRunner

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 88 · prototype

```
TSharedPtr<FMovieSceneEntitySystemRunner> FMovieSceneRootEvaluationTemplateInstance::GetRunner() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468796)

<a id="sym-1473971"></a>

## FMovieSceneRootEvaluationTemplateInstance::HasEverUpdated

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 90 · prototype

```
bool FMovieSceneRootEvaluationTemplateInstance::HasEverUpdated() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468800)

<a id="sym-1473972"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetEntitySystemLinker

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 92 · prototype

```
UMovieSceneEntitySystemLinker * FMovieSceneRootEvaluationTemplateInstance::GetEntitySystemLinker() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468799)

<a id="sym-1473973"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetHierarchy

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 94 · prototype

```
const FMovieSceneSequenceHierarchy * FMovieSceneRootEvaluationTemplateInstance::GetHierarchy() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468801)

<a id="sym-1473974"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSequenceParentage

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 96 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::GetSequenceParentage(const UE::MovieScene::FInstanceHandle InstanceHandle,TArray<UE::MovieScene::FInstanceHandle> & OutParentHandles) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468802)

<a id="sym-1473975"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRootInstance

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 98 · prototype

```
const UE::MovieScene::FSequenceInstance * FMovieSceneRootEvaluationTemplateInstance::GetRootInstance() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468803)

<a id="sym-1473976"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindInstance

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 100 · prototype

```
UE::MovieScene::FSequenceInstance * FMovieSceneRootEvaluationTemplateInstance::FindInstance(FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468804)

<a id="sym-1473977"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindInstance

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 102 · prototype

```
const UE::MovieScene::FSequenceInstance * FMovieSceneRootEvaluationTemplateInstance::FindInstance(FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468805)

<a id="sym-1473978"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindEntityFromOwner

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 104 · prototype

```
UE::MovieScene::FMovieSceneEntityID FMovieSceneRootEvaluationTemplateInstance::FindEntityFromOwner(UObject * Owner,uint32 EntityID,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468806)

<a id="sym-1473979"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindEntitiesFromOwner

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 105 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::FindEntitiesFromOwner(UObject * Owner,FMovieSceneSequenceID SequenceID,TArray<UE::MovieScene::FMovieSceneEntityID> & OutEntityIDs) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468807)

<a id="sym-1473980"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSequence

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 107 · prototype

```
UMovieSceneSequence * FMovieSceneRootEvaluationTemplateInstance::GetSequence(FMovieSceneSequenceIDRef SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468798)

<a id="sym-1473981"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetOrCreateDirectorInstance

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 110 · prototype

```
UObject * FMovieSceneRootEvaluationTemplateInstance::GetOrCreateDirectorInstance(FMovieSceneSequenceIDRef SequenceID,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468808)

<a id="sym-1473982"></a>

## FMovieSceneRootEvaluationTemplateInstance::PlaybackContextChanged

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 112 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::PlaybackContextChanged(IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468809)

<a id="sym-1473983"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindSubData

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 114 · prototype

```
const FMovieSceneSubSequenceData * FMovieSceneRootEvaluationTemplateInstance::FindSubData(FMovieSceneSequenceIDRef SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468810)

<a id="sym-1473984"></a>

## FMovieSceneRootEvaluationTemplateInstance::CopyActuators

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 116 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::CopyActuators(FMovieSceneBlendingAccumulator & Accumulator) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468811)

<a id="sym-1473985"></a>

## FMovieSceneRootEvaluationTemplateInstance::TearDown

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 118 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::TearDown()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468780)

<a id="sym-1473986"></a>

## FMovieSceneRootEvaluationTemplateInstance::EnableGlobalPreAnimatedStateCapture

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 120 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::EnableGlobalPreAnimatedStateCapture()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468797)

<a id="sym-1473987"></a>

## FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 123 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask(EMovieSceneServerClientMask InNewMask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468813)

<a id="sym-1473988"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetEmulatedNetworkMask

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 124 · prototype

```
EMovieSceneServerClientMask FMovieSceneRootEvaluationTemplateInstance::GetEmulatedNetworkMask() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468814)

<a id="sym-1473989"></a>

## FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 127 · prototype

```
void FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask(EMovieSceneServerClientMask InNewMask,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468812)

<a id="sym-1473990"></a>

## FMovieSceneRootEvaluationTemplateInstance::ConstructEntityLinker

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTemplateInstance.h, строка 132 · prototype

```
UMovieSceneEntitySystemLinker * FMovieSceneRootEvaluationTemplateInstance::ConstructEntityLinker(IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468782)

<a id="sym-1473991"></a>

## FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 59 · prototype

```
FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468819)

Комментарий исходника

```
Default construction (only for serialization)
```

<a id="sym-1473992"></a>

## FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 64 · prototype

```
FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack(const FGuid & InObjectBindingID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468820)

Комментарий исходника

```
User construction, for initialization during compilation
```

<a id="sym-1473993"></a>

## FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 67 · prototype

```
FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack(const FMovieSceneEvaluationTrack &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473994"></a>

## FMovieSceneEvaluationTrack::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 68 · prototype

```
FMovieSceneEvaluationTrack & FMovieSceneEvaluationTrack::operator =(const FMovieSceneEvaluationTrack &)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473995"></a>

## FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 71 · prototype

```
FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack(FMovieSceneEvaluationTrack &&)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1473996"></a>

## FMovieSceneEvaluationTrack::operator =

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 72 · prototype

```
FMovieSceneEvaluationTrack & FMovieSceneEvaluationTrack::operator =(FMovieSceneEvaluationTrack &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1473997"></a>

## FMovieSceneEvaluationTrack::GetObjectBindingID

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 79 · function

```
const FGuid & FMovieSceneEvaluationTrack::GetObjectBindingID() const
```

Границы Ctags · строки 79–82

```
81 Возвращает ObjectBindingID
```

<a id="sym-1473998"></a>

## FMovieSceneEvaluationTrack::GetChildTemplates

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 89 · function

```
TArrayView<FMovieSceneEvalTemplatePtr> FMovieSceneEvaluationTrack::GetChildTemplates()
```

AST · строки 89–92

```
91 Возвращает TArrayView<FMovieSceneEvalTemplatePtr>(ChildTemplates.GetData(), ChildTemplates.Num())
```

<a id="sym-1473999"></a>

## FMovieSceneEvaluationTrack::GetChildTemplates

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 97 · function

```
TArrayView<const FMovieSceneEvalTemplatePtr> FMovieSceneEvaluationTrack::GetChildTemplates() const
```

AST · строки 97–100

```
99 Возвращает TArrayView<const FMovieSceneEvalTemplatePtr>(ChildTemplates.GetData(), ChildTemplates.Num())
```

<a id="sym-1474000"></a>

## FMovieSceneEvaluationTrack::GetChildTemplate

Source/Runtime/MovieScene/Public/Evaluation/MovieSceneEvaluationTrack.h, строка 105 · function

```
const FMovieSceneEvalTemplate & FMovieSceneEvaluationTrack::GetChildTemplate(int32 TemplateIndex) const
```

Границы Ctags · строки 105–108

```
107 Возвращает *ChildTemplates[TemplateIndex]
```

