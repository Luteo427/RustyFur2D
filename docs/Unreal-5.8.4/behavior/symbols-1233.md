# Записи 1232001–1233000

[По модулям](README.md) · [Предыдущий том](symbols-1232.md) · [Следующий том](symbols-1234.md)

<a id="sym-1232001"></a>

## TSharedFromThis::AsSharedSubobject

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1775 · function

```
UE_REWRITE TSharedRef<SubobjectType,Mode> TSharedFromThis::AsSharedSubobject(SubobjectType * SubobjectPtr) const
```

AST · строки 1775–1778

```
1777 Возвращает TSharedRef< SubobjectType, Mode >( AsShared(), SubobjectPtr )
```

<a id="sym-1232002"></a>

## TSharedFromThis::AsWeak

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1787 · function

```
UE_NODEBUG TWeakPtr<ObjectType,Mode> TSharedFromThis::AsWeak()
```

AST · строки 1787–1805

```
1798 Вызывает check(DoesSharedInstanceExist())
1800 Вызывает ReferenceController->AddWeakReference()
1801 Объявляет — TWeakPtr<ObjectType, Mode> Result{SharedPointerInternals::FWeakReferencer<Mode>{ReferenceController}, static_cast<ObjectType*>(this)};
1804 Возвращает Result
```

<a id="sym-1232003"></a>

## TSharedFromThis::AsWeak

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1806 · function

```
UE_NODEBUG TWeakPtr<ObjectType const,Mode> TSharedFromThis::AsWeak() const
```

AST · строки 1806–1824

```
1817 Вызывает check(DoesSharedInstanceExist())
1819 Вызывает ReferenceController->AddWeakReference()
1820 Объявляет — TWeakPtr<ObjectType const, Mode> Result{SharedPointerInternals::FWeakReferencer<Mode>{ReferenceController}, static_cast<ObjectType const*>(this)};
1823 Возвращает Result
```

<a id="sym-1232004"></a>

## TSharedFromThis::AsWeakSubobject

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1835 · function

```
UE_REWRITE TWeakPtr<SubobjectType,Mode> TSharedFromThis::AsWeakSubobject(SubobjectType * SubobjectPtr) const
```

AST · строки 1835–1838

```
1837 Возвращает AsSharedSubobject( SubobjectPtr ).ToWeakPtr()
```

<a id="sym-1232005"></a>

## TSharedFromThis::SharedThis

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1851 · function

```
UE_REWRITE TSharedRef<OtherType,Mode> TSharedFromThis::SharedThis(OtherType * ThisPtr)
```

AST · строки 1851–1854

```
1853 Возвращает StaticCastSharedRef< OtherType >( ThisPtr->AsShared() )
```

<a id="sym-1232006"></a>

## TSharedFromThis::SharedThis

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1865 · function

```
UE_REWRITE TSharedRef<OtherType const,Mode> TSharedFromThis::SharedThis(const OtherType * ThisPtr)
```

AST · строки 1865–1868

```
1867 Возвращает StaticCastSharedRef< OtherType const >( ThisPtr->AsShared() )
```

<a id="sym-1232007"></a>

## TSharedFromThis::UpdateWeakReferenceInternal

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1877 · function

```
UE_NODEBUG void TSharedFromThis::UpdateWeakReferenceInternal(SharedPointerInternals::TReferenceControllerBase<OtherMode> * InReferenceController) const
```

AST · строки 1877–1895

```
1879 Операция — static_assert(OtherMode == Mode, "You cannot create a shared reference or pointer of one mode with a type which inherits TSharedFromThis of another mode.");
1881 Если (!DoesSharedInstanceExist() && ReferenceController != InReferenceController)
1883   Если (InReferenceController)
1885     Вызывает InReferenceController->AddWeakReference()
1888   Если (ReferenceController)
1890     Вызывает ReferenceController->ReleaseWeakReference()
1893   Записывает в ReferenceController значение InReferenceController
```

<a id="sym-1232008"></a>

## TSharedFromThis::DoesSharedInstanceExist

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1906 · function

```
UE_REWRITE bool TSharedFromThis::DoesSharedInstanceExist() const
```

AST · строки 1906–1909

```
1908 Возвращает ReferenceController && ReferenceController->GetSharedReferenceCount() > 0
```

<a id="sym-1232009"></a>

## TSharedFromThis::TSharedFromThis

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1914 · function

```
TSharedFromThis::TSharedFromThis()
```

AST · строки 1914–1922

```
1916 Ветка препроцессора — #ifndef UE_HEADER_UNITS
1918   Объявляет — int32 UObjectTestOverload(const volatile UObject*);
1919   Объявляет — int16 UObjectTestOverload(...);
1920   Операция — static_assert(sizeof(UObjectTestOverload((ObjectType*)nullptr)) == sizeof(int16), "TSharedFromThis is not supported on UObjects");
```

<a id="sym-1232010"></a>

## TSharedFromThis::TSharedFromThis

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1925 · function

```
TSharedFromThis::TSharedFromThis(TSharedFromThis const &)
```

AST · строки 1925–1925

```
1925 Пустое тело функции.
```

<a id="sym-1232011"></a>

## TSharedFromThis::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1928 · function

```
UE_REWRITE TSharedFromThis & TSharedFromThis::operator =(TSharedFromThis const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1928–1931

```
1930 Возвращает *this
```

<a id="sym-1232012"></a>

## TSharedFromThis::~TSharedFromThis

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1934 · function

```
TSharedFromThis::~TSharedFromThis()
```

AST · строки 1934–1940

```
1936 Если (ReferenceController)
1938   Вызывает ReferenceController->ReleaseWeakReference()
```

<a id="sym-1232013"></a>

## StaticCastSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1958 · function

```
UE_REWRITE TSharedPtr<CastToType,Mode> StaticCastSharedPtr(TSharedPtr<CastFromType,Mode> const & InSharedPtr)
```

AST · строки 1958–1961

```
1960 Возвращает TSharedPtr< CastToType, Mode >(InSharedPtr, SharedPointerInternals::FStaticCastTag())
```

<a id="sym-1232014"></a>

## StaticCastSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1964 · function

```
UE_REWRITE TSharedPtr<CastToType,Mode> StaticCastSharedPtr(TSharedPtr<CastFromType,Mode> && InSharedPtr)
```

AST · строки 1964–1967

```
1966 Возвращает TSharedPtr<CastToType, Mode>{MoveTemp(InSharedPtr), SharedPointerInternals::FStaticCastTag{}}
```

<a id="sym-1232015"></a>

## StaticCastWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1976 · function

```
UE_REWRITE TWeakPtr<CastToType,Mode> StaticCastWeakPtr(TWeakPtr<CastFromType,Mode> const & InWeakPtr)
```

AST · строки 1976–1979

```
1978 Возвращает TWeakPtr< CastToType, Mode >(InWeakPtr, SharedPointerInternals::FStaticCastTag())
```

<a id="sym-1232016"></a>

## StaticCastWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1982 · function

```
UE_REWRITE TWeakPtr<CastToType,Mode> StaticCastWeakPtr(TWeakPtr<CastFromType,Mode> && InWeakPtr)
```

AST · строки 1982–1985

```
1984 Возвращает TWeakPtr<CastToType, Mode>{MoveTemp(InWeakPtr), SharedPointerInternals::FStaticCastTag{}}
```

<a id="sym-1232017"></a>

## ConstCastSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1994 · function

```
UE_REWRITE TSharedRef<CastToType,Mode> ConstCastSharedRef(TSharedRef<CastFromType,Mode> const & InSharedRef)
```

AST · строки 1994–1997

```
1996 Возвращает TSharedRef< CastToType, Mode >( InSharedRef, SharedPointerInternals::FConstCastTag() )
```

<a id="sym-1232018"></a>

## ConstCastSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2000 · function

```
UE_REWRITE TSharedRef<CastToType,Mode> ConstCastSharedRef(TSharedRef<CastFromType,Mode> && InSharedRef)
```

AST · строки 2000–2003

```
2002 Возвращает TSharedRef<CastToType, Mode>{MoveTemp(InSharedRef), SharedPointerInternals::FConstCastTag{}}
```

<a id="sym-1232019"></a>

## ConstCastSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2012 · function

```
UE_REWRITE TSharedPtr<CastToType,Mode> ConstCastSharedPtr(TSharedPtr<CastFromType,Mode> const & InSharedPtr)
```

AST · строки 2012–2015

```
2014 Возвращает TSharedPtr< CastToType, Mode >( InSharedPtr, SharedPointerInternals::FConstCastTag() )
```

<a id="sym-1232020"></a>

## ConstCastSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2018 · function

```
UE_REWRITE TSharedPtr<CastToType,Mode> ConstCastSharedPtr(TSharedPtr<CastFromType,Mode> && InSharedPtr)
```

AST · строки 2018–2021

```
2020 Возвращает TSharedPtr<CastToType, Mode>{MoveTemp(InSharedPtr), SharedPointerInternals::FConstCastTag{}}
```

<a id="sym-1232021"></a>

## ConstCastWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2030 · function

```
UE_REWRITE TWeakPtr<CastToType,Mode> ConstCastWeakPtr(TWeakPtr<CastFromType,Mode> const & InWeakPtr)
```

AST · строки 2030–2033

```
2032 Возвращает TWeakPtr< CastToType, Mode >(InWeakPtr, SharedPointerInternals::FConstCastTag())
```

<a id="sym-1232022"></a>

## ConstCastWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2036 · function

```
UE_REWRITE TWeakPtr<CastToType,Mode> ConstCastWeakPtr(TWeakPtr<CastFromType,Mode> && InWeakPtr)
```

AST · строки 2036–2039

```
2038 Возвращает TWeakPtr<CastToType, Mode>{MoveTemp(InWeakPtr), SharedPointerInternals::FConstCastTag{}}
```

<a id="sym-1232023"></a>

## MakeShareable

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2049 · function

```
SharedPointerInternals::TRawPtrProxy<ObjectType> MakeShareable(ObjectType * InObject)
```

AST · строки 2049–2063

```
2056 Если (IsDerivedFromSharedFromThis<ObjectType>())
2059   Вызывает checkf(!InObject || !InObject->DoesSharedInstanceExist(), TEXT("Trying to share an already-shared object"))
2062 Возвращает SharedPointerInternals::TRawPtrProxy< ObjectType >( InObject )
```

<a id="sym-1232024"></a>

## MakeShareable

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2073 · function

```
SharedPointerInternals::TRawPtrProxyWithDeleter<ObjectType,DeleterType> MakeShareable(ObjectType * InObject,DeleterType && InDeleter)
```

AST · строки 2073–2087

```
2080 Если (IsDerivedFromSharedFromThis<ObjectType>())
2083   Вызывает checkf(!InObject || !InObject->DoesSharedInstanceExist(), TEXT("Trying to share an already-shared object"))
2086 Возвращает SharedPointerInternals::TRawPtrProxyWithDeleter< ObjectType, DeleterType >( InObject, Forward< DeleterType >( InDeleter ) )
```

<a id="sym-1232025"></a>

## MakeShared

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2111 · function

```
TSharedRef<InObjectType,InMode> MakeShared(InArgTypes &&...Args)
```

AST · строки 2111–2115

```
2113 Объявляет — SharedPointerInternals::TIntrusiveReferenceController<InObjectType, InMode>* Controller = SharedPointerInternals::NewIntrusiveReferenceController<InMode, InObjectType>(Forward<InArgTypes>(Args)...);
2114 Возвращает UE::Core::Private::MakeSharedRef<InObjectType, InMode>(Controller->GetObjectPtr(), (SharedPointerInternals::TReferenceControllerBase<InMode>*)Controller)
```

<a id="sym-1232026"></a>

## CleanupPointerArray

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2123 · function

```
void CleanupPointerArray(TArray<TWeakPtr<Type>> & PointerArray)
```

AST · строки 2123–2134

```
2125 Объявляет — TArray< TWeakPtr<Type> > NewArray;
2126 Цикл — for (int32 i = 0; i < PointerArray.Num(); ++i)
2128   Если (PointerArray[i].IsValid())
2130     Вызывает NewArray.Add(PointerArray[i])
2133 Записывает в PointerArray значение NewArray
```

<a id="sym-1232027"></a>

## CleanupPointerMap

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2142 · function

```
void CleanupPointerMap(TMap<TWeakPtr<KeyType>,ValueType> & PointerMap)
```

AST · строки 2142–2154

```
2144 Объявляет — TMap< TWeakPtr<KeyType>, ValueType > NewMap;
2145 Цикл — for (typename TMap< TWeakPtr<KeyType>, ValueType >::TConstIterator Op(PointerMap); Op; ++Op)
2147   Объявляет — const TWeakPtr<KeyType> WeakPointer = Op.Key();
2148   Если (WeakPointer.IsValid())
2150     Вызывает NewMap.Add(WeakPointer, Op.Value())
2153 Записывает в PointerMap значение NewMap
```

<a id="sym-1232028"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2164 · function

```
UE_REWRITE uint32 GetTypeHash(const TSharedRef<ObjectType,Mode> & InSharedRef)
```

AST · строки 2164–2167

```
2166 Возвращает ::PointerHash( &InSharedRef.Get() )
```

<a id="sym-1232029"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2177 · function

```
UE_REWRITE uint32 GetTypeHash(const TSharedPtr<ObjectType,Mode> & InSharedPtr)
```

AST · строки 2177–2180

```
2179 Возвращает ::PointerHash( InSharedPtr.Get() )
```

<a id="sym-1232030"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 2190 · function

```
UE_REWRITE uint32 GetTypeHash(const TWeakPtr<ObjectType,Mode> & InWeakPtr)
```

Возвращает результат InWeakPtr.GetWeakPtrTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2190–2193

```
2192 Возвращает InWeakPtr.GetWeakPtrTypeHash()
```

<a id="sym-1232031"></a>

## SharedPointerInternals::EnableSharedFromThis

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 37 · prototype

```
void SharedPointerInternals::EnableSharedFromThis(SharedReferencerType & InSharedReferencer,ObjectType const * InObject)
```

[Разбор связанной реализации](symbols-1233.md#sym-1232090)

<a id="sym-1232032"></a>

## SharedPointerInternals::TReferenceControllerBase::TReferenceControllerBase

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 52 · prototype

```
UE_FORCEINLINE_HINT SharedPointerInternals::TReferenceControllerBase::TReferenceControllerBase()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232033"></a>

## SharedPointerInternals::TReferenceControllerBase::DestroyObject

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 69 · prototype

```
void SharedPointerInternals::TReferenceControllerBase::DestroyObject()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1232034"></a>

## SharedPointerInternals::TReferenceControllerBase::~TReferenceControllerBase

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 71 · prototype

```
SharedPointerInternals::TReferenceControllerBase::~TReferenceControllerBase()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232035"></a>

## SharedPointerInternals::TReferenceControllerBase::GetSharedReferenceCount

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 74 · function

```
int32 SharedPointerInternals::TReferenceControllerBase::GetSharedReferenceCount() const
```

AST с фрагментами · строки 74–98

```
76 Если (Mode == ESPMode::ThreadSafe)
83   Объявляет — int32 Count = 0;
85   Операция — UE_AUTORTFM_OPEN { // This reference count may be accessed by multiple threads Count = SharedReferenceCount.load(std::memory_order_relaxed); }
92   Возвращает Count
94 Иначе
96   Возвращает SharedReferenceCount
```

<a id="sym-1232036"></a>

## SharedPointerInternals::TReferenceControllerBase::IsUnique

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 101 · function

```
UE_FORCEINLINE_HINT bool SharedPointerInternals::TReferenceControllerBase::IsUnique() const
```

AST · строки 101–104

```
103 Возвращает 1 == GetSharedReferenceCount()
```

<a id="sym-1232037"></a>

## SharedPointerInternals::TReferenceControllerBase::AddSharedReference

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 107 · function

```
void SharedPointerInternals::TReferenceControllerBase::AddSharedReference()
```

AST с фрагментами · строки 107–138

```
109 Если (Mode == ESPMode::ThreadSafe)
114   Ветка препроцессора — #if defined(_MSC_VER) && (defined(_M_X64) || defined(_M_IX86))
115     Операция — UE_AUTORTFM_OPEN { // We do a regular SC increment here because it maps to an _InterlockedIncrement (lock inc). // The codegen for a relaxed fetch_add is actually much worse under MSVC (lock xadd). ++SharedReferenceCount; }
121     Ветка препроцессора — #else
122       Операция — UE_AUTORTFM_OPEN { SharedReferenceCount.fetch_add(1, std::memory_order_relaxed); }
129   Вложенное определение — UE_AUTORTFM_ONABORT(this)
132   Операция — ;
134 Иначе
136   Операция — ++SharedReferenceCount
```

<a id="sym-1232038"></a>

## SharedPointerInternals::TReferenceControllerBase::ConditionallyAddSharedReference

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 145 · function

```
bool SharedPointerInternals::TReferenceControllerBase::ConditionallyAddSharedReference()
```

AST с фрагментами · строки 145–210

```
147 Если (Mode == ESPMode::ThreadSafe)
149   Объявляет — bool bSucceeded = false;
151   Операция — UE_AUTORTFM_OPEN { // See AddSharedReference for the same reasons that std::memory_order_relaxed is used in this function. // Peek at the current shared reference count. Remember, this value may be updated by // multiple threads. int32 OriginalCount = SharedReferenceCount.load(std::memory_order_relaxed)
159   Цикл — for (; ; )
161     Если (OriginalCount == 0)
164       Записывает в bSucceeded значение false
165       Выходит из ближайшего цикла или switch — break;
180     Если (SharedReferenceCount.compare_exchange_weak(OriginalCount, OriginalCount + 1, std::memory_order_relaxed))
182       Записывает в bSucceeded значение true
183       Выходит из ближайшего цикла или switch — break;
186 Операция — ;
189 Если (bSucceeded)
191   Вложенное определение — UE_AUTORTFM_ONABORT(this)
194   Операция — ;
197 Возвращает bSucceeded
```

<a id="sym-1232039"></a>

## SharedPointerInternals::TReferenceControllerBase::ReleaseSharedReference

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 213 · function

```
void SharedPointerInternals::TReferenceControllerBase::ReleaseSharedReference()
```

AST · строки 213–250

```
215 Если (Mode == ESPMode::ThreadSafe)
217   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
234   Операция — ;
236 Иначе
238   Вызывает checkSlow( SharedReferenceCount > 0 )
240   Если ( --SharedReferenceCount == 0 )
243     Вызывает DestroyObject()
247     Вызывает ReleaseWeakReference()
```

<a id="sym-1232040"></a>

## SharedPointerInternals::TReferenceControllerBase::ReleaseSharedReferenceNoInline

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 253 · function

```
FORCENOINLINE void SharedPointerInternals::TReferenceControllerBase::ReleaseSharedReferenceNoInline(TReferenceControllerBase<Mode> * ReferenceController)
```

AST · строки 253–261

```
255 Если (ReferenceController != nullptr)
259   Вызывает ReferenceController->ReleaseSharedReference()
```

<a id="sym-1232041"></a>

## SharedPointerInternals::TReferenceControllerBase::AddWeakReference

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 264 · function

```
void SharedPointerInternals::TReferenceControllerBase::AddWeakReference()
```

AST с фрагментами · строки 264–294

```
266 Если (Mode == ESPMode::ThreadSafe)
270   Ветка препроцессора — #if defined(_MSC_VER) && (defined(_M_X64) || defined(_M_IX86))
271     Операция — UE_AUTORTFM_OPEN { // We do a regular SC increment here because it maps to an _InterlockedIncrement (lock inc). // The codegen for a relaxed fetch_add is actually much worse under MSVC (lock xadd). ++WeakReferenceCount; }
277     Ветка препроцессора — #else
278       Операция — UE_AUTORTFM_OPEN { WeakReferenceCount.fetch_add(1, std::memory_order_relaxed); }
285   Вложенное определение — UE_AUTORTFM_ONABORT(this)
288   Операция — ;
290 Иначе
292   Операция — ++WeakReferenceCount
```

<a id="sym-1232042"></a>

## SharedPointerInternals::TReferenceControllerBase::ReleaseWeakReference

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 297 · function

```
void SharedPointerInternals::TReferenceControllerBase::ReleaseWeakReference()
```

AST · строки 297–331

```
299 Если (Mode == ESPMode::ThreadSafe)
301   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
317   Операция — ;
319 Иначе
321   Вызывает checkSlow( WeakReferenceCount > 0 )
323   Если ( --WeakReferenceCount == 0 )
326     Ветка препроцессора — #if !defined(__clang_analyzer__)
327       Операция — delete this
```

<a id="sym-1232043"></a>

## SharedPointerInternals::TReferenceControllerBase::TReferenceControllerBase

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 334 · prototype

```
SharedPointerInternals::TReferenceControllerBase::TReferenceControllerBase(const TReferenceControllerBase &)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232044"></a>

## SharedPointerInternals::TReferenceControllerBase::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 335 · prototype

```
TReferenceControllerBase & SharedPointerInternals::TReferenceControllerBase::operator =(const TReferenceControllerBase &)
```

Явное объявление · строки 335–335

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232045"></a>

## SharedPointerInternals::TDeleterHolder::TDeleterHolder

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 345 · function

```
SharedPointerInternals::TDeleterHolder::TDeleterHolder(DeleterType && Arg)
```

AST · строки 345–348

```
346 Инициализирует — : DeleterType(MoveTemp(Arg))
347 Пустое тело функции.
```

<a id="sym-1232046"></a>

## SharedPointerInternals::TDeleterHolder::InvokeDeleter

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 351 · function

```
void SharedPointerInternals::TDeleterHolder::InvokeDeleter(ObjectType * Object)
```

AST · строки 351–354

```
353 Вызывает Invoke(*static_cast<DeleterType*>(this), Object)
```

<a id="sym-1232047"></a>

## SharedPointerInternals::TDeleterHolder::TDeleterHolder

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 360 · function

```
SharedPointerInternals::TDeleterHolder::TDeleterHolder(DeleterType && Arg)
```

AST · строки 360–363

```
361 Инициализирует — : Deleter(MoveTemp(Arg))
362 Пустое тело функции.
```

<a id="sym-1232048"></a>

## SharedPointerInternals::TDeleterHolder::InvokeDeleter

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 366 · function

```
void SharedPointerInternals::TDeleterHolder::InvokeDeleter(ObjectType * Object)
```

Передаёт управление Invoke с аргументами Deleter, Object. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает Invoke(Deleter, Object)
```

<a id="sym-1232049"></a>

## SharedPointerInternals::TReferenceControllerWithDeleter::TReferenceControllerWithDeleter

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 379 · function

```
SharedPointerInternals::TReferenceControllerWithDeleter::TReferenceControllerWithDeleter(ObjectType * InObject,DeleterType && Deleter)
```

AST · строки 379–383

```
380 Инициализирует — : TDeleterHolder<DeleterType>(MoveTemp(Deleter)) , Object(InObject)
382 Пустое тело функции.
```

<a id="sym-1232050"></a>

## SharedPointerInternals::TReferenceControllerWithDeleter::DestroyObject

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 385 · function

```
void SharedPointerInternals::TReferenceControllerWithDeleter::DestroyObject()
```

Передаёт управление this->InvokeDeleter с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает this->InvokeDeleter(Object)
```

<a id="sym-1232051"></a>

## SharedPointerInternals::TReferenceControllerWithDeleter::TReferenceControllerWithDeleter

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 391 · prototype

```
SharedPointerInternals::TReferenceControllerWithDeleter::TReferenceControllerWithDeleter(const TReferenceControllerWithDeleter &)
```

Явное объявление · строки 391–391

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232052"></a>

## SharedPointerInternals::TReferenceControllerWithDeleter::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 392 · prototype

```
TReferenceControllerWithDeleter & SharedPointerInternals::TReferenceControllerWithDeleter::operator =(const TReferenceControllerWithDeleter &)
```

Явное объявление · строки 392–392

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232053"></a>

## SharedPointerInternals::TIntrusiveReferenceController::TIntrusiveReferenceController

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 404 · function

```
SharedPointerInternals::TIntrusiveReferenceController::TIntrusiveReferenceController(ArgTypes &&...Args)
```

AST · строки 404–427

```
426 Операция — ::new ((void*)&ObjectStorage) ObjectType(Forward<ArgTypes>(Args)...)
```

<a id="sym-1232054"></a>

## SharedPointerInternals::TIntrusiveReferenceController::GetObjectPtr

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 429 · function

```
ObjectType * SharedPointerInternals::TIntrusiveReferenceController::GetObjectPtr() const
```

AST · строки 429–432

```
431 Возвращает (ObjectType*)&ObjectStorage
```

<a id="sym-1232055"></a>

## SharedPointerInternals::TIntrusiveReferenceController::DestroyObject

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 434 · function

```
void SharedPointerInternals::TIntrusiveReferenceController::DestroyObject()
```

AST · строки 434–437

```
436 Вызывает DestructItem((ObjectType*)&ObjectStorage)
```

<a id="sym-1232056"></a>

## SharedPointerInternals::TIntrusiveReferenceController::TIntrusiveReferenceController

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 440 · prototype

```
SharedPointerInternals::TIntrusiveReferenceController::TIntrusiveReferenceController(const TIntrusiveReferenceController &)
```

Явное объявление · строки 440–440

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232057"></a>

## SharedPointerInternals::TIntrusiveReferenceController::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 441 · prototype

```
TIntrusiveReferenceController & SharedPointerInternals::TIntrusiveReferenceController::operator =(const TIntrusiveReferenceController &)
```

Явное объявление · строки 441–441

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232058"></a>

## SharedPointerInternals::DefaultDeleter::operator ()

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 453 · function

```
UE_FORCEINLINE_HINT void SharedPointerInternals::DefaultDeleter::operator ()(Type * Object) const
```

AST · строки 453–456

```
455 Операция — delete Object
```

<a id="sym-1232059"></a>

## SharedPointerInternals::NewDefaultReferenceController

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 461 · function

```
TReferenceControllerBase<Mode> * SharedPointerInternals::NewDefaultReferenceController(ObjectType * Object)
```

AST · строки 461–464

```
463 Возвращает new TReferenceControllerWithDeleter<ObjectType, DefaultDeleter<ObjectType>, Mode>(Object, DefaultDeleter<ObjectType>())
```

<a id="sym-1232060"></a>

## SharedPointerInternals::NewCustomReferenceController

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 468 · function

```
TReferenceControllerBase<Mode> * SharedPointerInternals::NewCustomReferenceController(ObjectType * Object,DeleterType && Deleter)
```

AST · строки 468–471

```
470 Возвращает new TReferenceControllerWithDeleter<ObjectType, typename TRemoveReference<DeleterType>::Type, Mode>(Object, Forward<DeleterType>(Deleter))
```

<a id="sym-1232061"></a>

## SharedPointerInternals::NewIntrusiveReferenceController

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 475 · function

```
TIntrusiveReferenceController<ObjectType,Mode> * SharedPointerInternals::NewIntrusiveReferenceController(ArgTypes &&...Args)
```

AST · строки 475–478

```
477 Возвращает new TIntrusiveReferenceController<ObjectType, Mode>(Forward<ArgTypes>(Args)...)
```

<a id="sym-1232062"></a>

## SharedPointerInternals::TRawPtrProxy::TRawPtrProxy

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 490 · function

```
UE_FORCEINLINE_HINT SharedPointerInternals::TRawPtrProxy::TRawPtrProxy(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 490–493

```
492 Пустое тело функции.
```

<a id="sym-1232063"></a>

## SharedPointerInternals::TRawPtrProxy::TRawPtrProxy

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 496 · function

```
UE_FORCEINLINE_HINT SharedPointerInternals::TRawPtrProxy::TRawPtrProxy(ObjectType * InObject)
```

AST · строки 496–499

```
497 Инициализирует — : Object( InObject )
498 Пустое тело функции.
```

<a id="sym-1232064"></a>

## SharedPointerInternals::TRawPtrProxyWithDeleter::TRawPtrProxyWithDeleter

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 515 · function

```
SharedPointerInternals::TRawPtrProxyWithDeleter::TRawPtrProxyWithDeleter(ObjectType * InObject,const DeleterType & InDeleter)
```

AST · строки 515–519

```
516 Инициализирует — : Object ( InObject ) , Deleter( InObject, InDeleter )
518 Пустое тело функции.
```

<a id="sym-1232065"></a>

## SharedPointerInternals::TRawPtrProxyWithDeleter::TRawPtrProxyWithDeleter

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 522 · function

```
SharedPointerInternals::TRawPtrProxyWithDeleter::TRawPtrProxyWithDeleter(ObjectType * InObject,DeleterType && InDeleter)
```

AST · строки 522–526

```
523 Инициализирует — : Object ( InObject ) , Deleter( MoveTemp( InDeleter ) )
525 Пустое тело функции.
```

<a id="sym-1232066"></a>

## SharedPointerInternals::FSharedReferencer::FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 540 · function

```
UE_FORCEINLINE_HINT SharedPointerInternals::FSharedReferencer::FSharedReferencer()
```

Границы Ctags · строки 540–542

```
542 Пустое тело функции.
```

<a id="sym-1232067"></a>

## SharedPointerInternals::FSharedReferencer::FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 545 · function

```
SharedPointerInternals::FSharedReferencer::FSharedReferencer(TReferenceControllerBase<Mode> * InReferenceController)
```

AST · строки 545–547

```
546 Инициализирует — : ReferenceController( InReferenceController )
547 Пустое тело функции.
```

<a id="sym-1232068"></a>

## SharedPointerInternals::FSharedReferencer::FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 550 · function

```
SharedPointerInternals::FSharedReferencer::FSharedReferencer(FSharedReferencer const & InSharedReference)
```

AST · строки 550–559

```
551 Инициализирует — : ReferenceController( InSharedReference.ReferenceController )
555 Если ( ReferenceController != nullptr )
557   Вызывает ReferenceController->AddSharedReference()
```

<a id="sym-1232069"></a>

## SharedPointerInternals::FSharedReferencer::FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 562 · function

```
SharedPointerInternals::FSharedReferencer::FSharedReferencer(FSharedReferencer && InSharedReference)
```

AST · строки 562–566

```
563 Инициализирует — : ReferenceController( InSharedReference.ReferenceController )
565 Записывает в InSharedReference.ReferenceController значение nullptr
```

<a id="sym-1232070"></a>

## SharedPointerInternals::FSharedReferencer::FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 570 · function

```
SharedPointerInternals::FSharedReferencer::FSharedReferencer(FWeakReferencer<Mode> const & InWeakReference)
```

AST · строки 570–585

```
571 Инициализирует — : ReferenceController(InWeakReference.ReferenceController)
575 Если (ReferenceController != nullptr)
580   Если (!ReferenceController->ConditionallyAddSharedReference())
582     Записывает в ReferenceController значение nullptr
```

<a id="sym-1232071"></a>

## SharedPointerInternals::FSharedReferencer::FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 589 · function

```
SharedPointerInternals::FSharedReferencer::FSharedReferencer(FWeakReferencer<Mode> && InWeakReference)
```

AST · строки 589–609

```
590 Инициализирует — : ReferenceController( InWeakReference.ReferenceController )
594 Если ( ReferenceController != nullptr )
599   Если ( !ReferenceController->ConditionallyAddSharedReference() )
601     Записывает в ReferenceController значение nullptr
606   Вызывает InWeakReference.ReferenceController->ReleaseWeakReference()
607   Записывает в InWeakReference.ReferenceController значение nullptr
```

<a id="sym-1232072"></a>

## SharedPointerInternals::FSharedReferencer::~FSharedReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 612 · function

```
SharedPointerInternals::FSharedReferencer::~FSharedReferencer()
```

AST · строки 612–615

```
614 Вызывает TReferenceControllerBase<Mode>::ReleaseSharedReferenceNoInline(ReferenceController)
```

<a id="sym-1232073"></a>

## SharedPointerInternals::FSharedReferencer::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 619 · function

```
FSharedReferencer & SharedPointerInternals::FSharedReferencer::operator =(FSharedReferencer const & InSharedReference)
```

Границы Ctags · строки 619–642

```
622 Объявляет — auto NewReferenceController = InSharedReference.ReferenceController;
623 Если ( NewReferenceController != ReferenceController )
626   Если ( NewReferenceController != nullptr )
628     Вызывает NewReferenceController->AddSharedReference()
632   Если ( ReferenceController != nullptr )
634     Вызывает ReferenceController->ReleaseSharedReference()
638   Записывает в ReferenceController значение NewReferenceController
641 Возвращает *this
```

<a id="sym-1232074"></a>

## SharedPointerInternals::FSharedReferencer::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 646 · function

```
FSharedReferencer & SharedPointerInternals::FSharedReferencer::operator =(FSharedReferencer && InSharedReference)
```

Границы Ctags · строки 646–665

```
649 Объявляет — auto NewReferenceController = InSharedReference.ReferenceController;
650 Объявляет — auto OldReferenceController = ReferenceController;
651 Если ( NewReferenceController != OldReferenceController )
654   Записывает в InSharedReference.ReferenceController значение nullptr
655   Записывает в ReferenceController значение NewReferenceController
658   Если ( OldReferenceController != nullptr )
660     Вызывает OldReferenceController->ReleaseSharedReference()
664 Возвращает *this
```

<a id="sym-1232075"></a>

## SharedPointerInternals::FSharedReferencer::IsValid

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 672 · function

```
UE_FORCEINLINE_HINT const bool SharedPointerInternals::FSharedReferencer::IsValid() const
```

Результат определяет оператор != для левого операнда ReferenceController и правого операнда nullptr.

AST · строки 672–675

```
674 Возвращает ReferenceController != nullptr
```

<a id="sym-1232076"></a>

## SharedPointerInternals::FSharedReferencer::GetSharedReferenceCount

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 682 · function

```
UE_FORCEINLINE_HINT const int32 SharedPointerInternals::FSharedReferencer::GetSharedReferenceCount() const
```

AST · строки 682–685

```
684 Возвращает ReferenceController != nullptr ? ReferenceController->GetSharedReferenceCount() : 0
```

<a id="sym-1232077"></a>

## SharedPointerInternals::FSharedReferencer::IsUnique

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 693 · function

```
UE_FORCEINLINE_HINT const bool SharedPointerInternals::FSharedReferencer::IsUnique() const
```

AST · строки 693–696

```
695 Возвращает ReferenceController != nullptr && ReferenceController->IsUnique()
```

<a id="sym-1232078"></a>

## SharedPointerInternals::FWeakReferencer::FWeakReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 723 · function

```
UE_FORCEINLINE_HINT SharedPointerInternals::FWeakReferencer::FWeakReferencer()
```

Границы Ctags · строки 723–725

```
725 Пустое тело функции.
```

<a id="sym-1232079"></a>

## SharedPointerInternals::FWeakReferencer::FWeakReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 728 · function

```
SharedPointerInternals::FWeakReferencer::FWeakReferencer(TReferenceControllerBase<Mode> * InReferenceController)
```

AST · строки 728–731

```
729 Инициализирует — : ReferenceController{InReferenceController}
730 Пустое тело функции.
```

<a id="sym-1232080"></a>

## SharedPointerInternals::FWeakReferencer::FWeakReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 734 · function

```
SharedPointerInternals::FWeakReferencer::FWeakReferencer(FWeakReferencer const & InWeakRefCountPointer)
```

AST · строки 734–742

```
735 Инициализирует — : ReferenceController( InWeakRefCountPointer.ReferenceController )
738 Если ( ReferenceController != nullptr )
740   Вызывает ReferenceController->AddWeakReference()
```

<a id="sym-1232081"></a>

## SharedPointerInternals::FWeakReferencer::FWeakReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 745 · function

```
SharedPointerInternals::FWeakReferencer::FWeakReferencer(FWeakReferencer && InWeakRefCountPointer)
```

AST · строки 745–749

```
746 Инициализирует — : ReferenceController( InWeakRefCountPointer.ReferenceController )
748 Записывает в InWeakRefCountPointer.ReferenceController значение nullptr
```

<a id="sym-1232082"></a>

## SharedPointerInternals::FWeakReferencer::FWeakReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 752 · function

```
SharedPointerInternals::FWeakReferencer::FWeakReferencer(FSharedReferencer<Mode> const & InSharedRefCountPointer)
```

AST · строки 752–760

```
753 Инициализирует — : ReferenceController( InSharedRefCountPointer.ReferenceController )
756 Если ( ReferenceController != nullptr )
758   Вызывает ReferenceController->AddWeakReference()
```

<a id="sym-1232083"></a>

## SharedPointerInternals::FWeakReferencer::~FWeakReferencer

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 763 · function

```
SharedPointerInternals::FWeakReferencer::~FWeakReferencer()
```

AST · строки 763–771

```
765 Если ( ReferenceController != nullptr )
769   Вызывает ReferenceController->ReleaseWeakReference()
```

<a id="sym-1232084"></a>

## SharedPointerInternals::FWeakReferencer::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 775 · function

```
FWeakReferencer & SharedPointerInternals::FWeakReferencer::operator =(FWeakReferencer const & InWeakReference)
```

Границы Ctags · строки 775–780

```
777 Вызывает AssignReferenceController( InWeakReference.ReferenceController )
779 Возвращает *this
```

<a id="sym-1232085"></a>

## SharedPointerInternals::FWeakReferencer::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 784 · function

```
FWeakReferencer & SharedPointerInternals::FWeakReferencer::operator =(FWeakReferencer && InWeakReference)
```

Границы Ctags · строки 784–795

```
786 Объявляет — auto OldReferenceController = ReferenceController;
787 Записывает в ReferenceController значение InWeakReference.ReferenceController
788 Записывает в InWeakReference.ReferenceController значение nullptr
789 Если ( OldReferenceController != nullptr )
791   Вызывает OldReferenceController->ReleaseWeakReference()
794 Возвращает *this
```

<a id="sym-1232086"></a>

## SharedPointerInternals::FWeakReferencer::operator =

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 799 · function

```
FWeakReferencer & SharedPointerInternals::FWeakReferencer::operator =(FSharedReferencer<Mode> const & InSharedReference)
```

Границы Ctags · строки 799–804

```
801 Вызывает AssignReferenceController( InSharedReference.ReferenceController )
803 Возвращает *this
```

<a id="sym-1232087"></a>

## SharedPointerInternals::FWeakReferencer::IsValid

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 811 · function

```
UE_FORCEINLINE_HINT const bool SharedPointerInternals::FWeakReferencer::IsValid() const
```

AST · строки 811–814

```
813 Возвращает ReferenceController != nullptr && ReferenceController->GetSharedReferenceCount() > 0
```

<a id="sym-1232088"></a>

## SharedPointerInternals::FWeakReferencer::AssignReferenceController

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 820 · function

```
void SharedPointerInternals::FWeakReferencer::AssignReferenceController(TReferenceControllerBase<Mode> * NewReferenceController)
```

AST · строки 820–840

```
823 Если ( NewReferenceController != ReferenceController )
826   Если ( NewReferenceController != nullptr )
828     Вызывает NewReferenceController->AddWeakReference()
832   Если ( ReferenceController != nullptr )
834     Вызывает ReferenceController->ReleaseWeakReference()
838   Записывает в ReferenceController значение NewReferenceController
```

<a id="sym-1232089"></a>

## IsDerivedFromSharedFromThis

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 864 · function

```
bool IsDerivedFromSharedFromThis()
```

AST · строки 864–867

```
866 Возвращает std::is_base_of_v<UE::Core::Private::FSharedFromThisBase, T>
```

<a id="sym-1232090"></a>

## SharedPointerInternals::EnableSharedFromThis

Source/Runtime/Core/Public/Templates/SharedPointerInternals.h, строка 874 · function

```
void SharedPointerInternals::EnableSharedFromThis(SharedReferencerType & InSharedReferencer,ObjectType const * InObject)
```

AST · строки 874–888

```
881 Если (IsDerivedFromSharedFromThis<ObjectType>())
883   Если (InObject)
885     Вызывает InObject->UpdateWeakReferenceInternal(InSharedReferencer.ReferenceController)
```

<a id="sym-1232091"></a>

## SharedPointerTesting::TestSharedPointer

Source/Runtime/Core/Public/Templates/SharedPointerTesting.inl, строка 24 · function

```
void SharedPointerTesting::TestSharedPointer()
```

AST · строки 24–529

```
28 Объявляет — TSharedPtr< bool, Mode > MyEmptyBoolPtr;
31 Вызывает check( !MyEmptyBoolPtr.IsValid() )
34 Если ( MyEmptyBoolPtr.Get() == nullptr )
42 Объявляет — TSharedPtr< int32, Mode > MyIntSharedPtr( new int32( 123 ) );
45 Вызывает check( MyIntSharedPtr.IsValid() )
48 Вызывает check( MyIntSharedPtr.IsUnique() )
51 Объявляет — const int32 DeferenceTest = *MyIntSharedPtr;
54 Вызывает MyIntSharedPtr.Reset()
58 Вызывает check( MyIntSharedPtr.GetSharedReferenceCount() == 0 )
65 Ветка препроцессора — #if 0
66   Объявляет — TSharedPtr< double, Mode > MyBool = 45.0;
72 Объявляет — TSharedPtr< bool, Mode > FirstBoolRef( new bool( false ) );
73 Объявляет — TSharedPtr< bool, Mode > SecondBoolRef( FirstBoolRef );
78 Объявляет — TSharedPtr< bool, Mode > FirstBoolRef( new bool( false ) );
79 Объявляет — TSharedPtr< bool, Mode > SecondBoolRef = FirstBoolRef;
84 Операция — struct FSharedTest { bool bFoo; }
88 Объявляет — TSharedPtr< FSharedTest, Mode > SharedArray( new FSharedTest() );
89 Записывает в SharedArray->bFoo значение true
92 Записывает в ( *SharedArray ).bFoo значение false
95 Объявляет — TSharedPtr< FSharedTest, Mode > OtherSharedArrayReference( SharedArray );
98 Вызывает SharedArray.Reset()
105 Операция — class FBase { bool bFoo; }
109 Операция — class FDerived : public FBase { }
115 Объявляет — TSharedPtr< FBase, Mode > DerivedAsBasePtr( new FDerived() );
116 Объявляет — TSharedPtr< FDerived, Mode > DerivedPtr( StaticCastSharedPtr< FDerived >( DerivedAsBasePtr ) );
121 Объявляет — TSharedPtr< FDerived, Mode > DerivedPtr( new FDerived() );
122 Объявляет — TSharedPtr< FBase, Mode > BasePtr( DerivedPtr );
127 Объявляет — TSharedPtr< FDerived, Mode > DerivedPtr( new FDerived() );
128 Объявляет — TSharedPtr< FBase, Mode > BasePtr = DerivedPtr;
135 Объявляет — bool* Foo = nullptr;
136 Объявляет — TSharedPtr< bool, Mode > NullPtr( Foo );
137 Вызывает check( !NullPtr.IsValid() )
142 Объявляет — TSharedPtr< bool, Mode > BoolPtr( new bool( true ) );
143 Вызывает check( BoolPtr.IsValid() )
148 Объявляет — TWeakPtr< bool, Mode > EmptyBoolWeakPtr;
151 Вызывает check( !EmptyBoolWeakPtr.Pin().IsValid() )
156 Объявляет — TSharedPtr< int32, Mode > SharedInt( new int32( 64 ) );
157 Объявляет — TWeakPtr< int32, Mode > WeakInt( SharedInt );
160 Вызывает check( WeakInt.Pin().IsValid() )
165 Объявляет — TSharedPtr< int32, Mode > SharedInt( new int32( 64 ) );
166 Объявляет — TWeakPtr< int32, Mode > WeakInt = SharedInt;
169 Вызывает check( WeakInt.Pin().IsValid() )
172 Вызывает WeakInt.Reset()
173 Вызывает check( !WeakInt.Pin().IsValid() )
178 Объявляет — TSharedPtr< int32, Mode > SharedInt( new int32( 64 ) );
179 Объявляет — TWeakPtr< int32, Mode > WeakInt = SharedInt;
180 Вызывает SharedInt.Reset()
181 Вызывает check( !WeakInt.Pin().IsValid() )
186 Объявляет — TSharedPtr< int32, Mode > SharedA( new int32( 64 ) );
187 Объявляет — TSharedPtr< int32, Mode > SharedB( new int32( 21 ) );
188 Объявляет — TSharedPtr< int32, Mode > SharedC( SharedB );
190 Вызывает check( !( SharedA == SharedB ) )
191 Вызывает check( SharedA != SharedB )
192 Вызывает check( SharedB == SharedC )
197 Объявляет — TSharedPtr< int32, Mode > SharedA( new int32( 64 ) );
198 Объявляет — TSharedPtr< int32, Mode > SharedB( new int32( 21 ) );
200 Объявляет — TWeakPtr< int32, Mode > WeakA( SharedA );
201 Объявляет — TWeakPtr< int32, Mode > WeakB( SharedB );
202 Объявляет — TWeakPtr< int32, Mode > WeakC( SharedB );
205 Вызывает check( !( WeakA.Pin() == WeakB.Pin() ) )
206 Вызывает check( WeakA.Pin() != WeakB.Pin() )
207 Вызывает check( WeakB.Pin() == WeakC.Pin() )
211 Ветка препроцессора — #if 0 // Should not compile
213   Вызывает check( !( WeakA == WeakB ) )
214   Вызывает check( WeakA != WeakB )
215   Вызывает check( WeakB == WeakC )
222 Объявляет — TSharedPtr< const int32, Mode > IntPtr( new int32( 10 ) );
223 Объявляет — TSharedPtr< const float, Mode > FloatPtrA( new float( 1.0f ) );
224 Объявляет — TSharedPtr< const float, Mode > FloatPtrB( new float( 2.0f ) );
226 Если ( FloatPtrA == FloatPtrB )
230 Ветка препроцессора — #if 0 // Won't compile as int32 is not compatible with float
231   Если ( FloatPtrB == IntPtr )
237 Записывает в FloatPtrA значение FloatPtrB
240 Объявляет — TSharedPtr< float, Mode > MutableFloat( new float( 123.0f ) );
241 Ветка препроцессора — #if 0 // Won't compile as implicit const_cast is not allowed
242   Записывает в MutableFloat значение FloatPtrA
246 Записывает в FloatPtrA значение MutableFloat
248 Если ( FloatPtrB.IsValid() )
250   Ветка препроцессора — #if 0 // Won't compile as value is const
251     Записывает в *FloatPtrB значение 10.0f
255 Объявляет — TWeakPtr< const float, Mode > ConstWeakFloat = FloatPtrA;
256 Ветка препроцессора — #if 0 // Won't compile as value is const
257   Записывает в *ConstWeakFloat.Pin() значение 20.0f
261 Объявляет — TWeakPtr< float, Mode > WeakFloat;
262 Ветка препроцессора — #if 0 // Won't compile as const cannot convert to mutable implicitly
263   Записывает в WeakFloat значение FloatPtrB
267 Записывает в WeakFloat значение ConstCastSharedPtr< float >( FloatPtrB )
269 Записывает в *WeakFloat.Pin() значение 20.0f
274 Объявляет — TSharedPtr< struct FBarFoo, Mode > VecPtr;
275 Операция — struct FBarFoo { int32 Val; }
279 Записывает в VecPtr значение TSharedPtr< FBarFoo, Mode >( new FBarFoo() )
280 Записывает в VecPtr->Val значение 20
286 Объявляет — TSharedPtr< bool, Mode > EmptyPtr( nullptr );
287 Объявляет — TSharedPtr< float, Mode > FloatPtr = nullptr;
290 Объявляет — TWeakPtr< bool, Mode > EmptyWeakPtr( nullptr );
291 Объявляет — TWeakPtr< float, Mode > FloatWeakPtr = nullptr;
294 Записывает в FloatPtr значение TSharedPtr< float, Mode >( new float( 0.1f ) )
295 Записывает в FloatPtr значение nullptr
298 Записывает в FloatPtr значение MakeShareable( new float( 30.0f ) )
299 Вызывает TSharedPtr< double, Mode >( MakeShareable( new double( 2.0 ) ) )
301 Операция — struct FFooBar { // Test function return value TSharedPtr< float, Mode > GetFloatMember() { return FloatVal; } TSharedPtr< float, Mode > FloatVal; // Test implicit construction on return TSharedPtr< float, Mode > GetFloatValue() { return MakeShareable( new float( 123.0f ) ); } }
324 Ветка препроцессора — #if 0 // Won't compile as TSharedRef has no default constructor
325   Объявляет — TSharedRef< bool, Mode > EmptyRef;
328 Ветка препроцессора — #if 0 // Won't compile as TSharedRef has no implicit constructor that a pointer (including nullptr)
329   Объявляет — TSharedRef< bool, Mode > NullRef = nullptr;
334 Объявляет — TSharedRef< float, Mode > FloatRef( new float( 123.0f ) );
339 Объявляет — TSharedRef< float, Mode > FloatRef( new float( 123.0f ) );
342 Объявляет — const float& MyFloat = *FloatRef;
345 Объявляет — const float& MyFloat2 = FloatRef.Get();
350 Ветка препроцессора — #if 0 // Won't compile as constructor is explicit
351   Объявляет — TSharedRef< float, Mode > FloatRef = new float( 123.0f );
357 Объявляет — TSharedRef< float, Mode > FloatRef = MakeShareable( new float( 123.0f ) );
362 Если ( 0 )
365   Объявляет — int32* NullInt = nullptr;
366   Объявляет — TSharedRef< int32, Mode > RefWithNullObject( NullInt );
371 Объявляет — TSharedRef< int32, Mode > MySharedRef( new int32( 1 ) );
372 Объявляет — TSharedPtr< int32, Mode > MySharedPtr( MySharedRef );
377 Объявляет — TSharedPtr< int32, Mode > MySharedPtr( new int32( 1 ) );
378 Ветка препроцессора — #if 0 // Won't compile as this constructor is intentionally private. Use ToSharedRef() instead!
379   Объявляет — TSharedRef< int32, Mode > MySharedRef( MySharedPtr );
385 Объявляет — TSharedPtr< int32, Mode > MySharedPtr( new int32( 1 ) );
386 Ветка препроцессора — #if 0 // Won't compile as this constructor is intentionally private. Use ToSharedRef() instead!
387   Объявляет — TSharedRef< int32, Mode > MySharedRef = MySharedPtr;
393 Объявляет — TSharedPtr< int32, Mode > MySharedPtr( new int32( 1 ) );
394 Объявляет — TSharedRef< int32, Mode > MySharedRef( MySharedPtr.ToSharedRef() );
398 Если ( 0 )
400   Объявляет — int32* NullInt = nullptr;
401   Объявляет — TSharedPtr< int32, Mode > MySharedPtr( NullInt );
402   Объявляет — TSharedRef< int32, Mode > MySharedRef( MySharedPtr.ToSharedRef() );
407 Объявляет — TSharedRef< int32, Mode > IntRef( new int32( 10 ) );
408 Записывает в IntRef значение TSharedRef< int32, Mode >( new int32( 20 ) )
412 Если ( 0 )
414   Объявляет — TSharedRef< int32, Mode > IntRef( new int32( 10 ) );
415   Объявляет — int32* NullInt = nullptr;
416   Записывает в IntRef значение TSharedRef< int32, Mode >( NullInt )
421 Объявляет — TSharedRef< int32, Mode > IntRef( new int32( 99 ) );
422 Объявляет — TWeakPtr< int32, Mode > WeakInt = IntRef;
423 Если ( WeakInt.IsValid() )
431 Объявляет — TSharedRef< int32, Mode > IntRef1( new int32( 99 ) );
432 Объявляет — TSharedRef< int32, Mode > IntRef2( new int32( 21 ) );
433 Если ( IntRef1 == IntRef2 )
437 Если ( IntRef1 != IntRef2 )
446 Объявляет — TSharedRef< int32, Mode > IntRef( new int32( 21 ) );
447 Объявляет — TSharedPtr< int32, Mode > IntPtr( IntRef );
450 Вызывает check( IntRef == IntPtr && IntPtr == IntRef )
456 Вызывает check( !( IntRef != IntPtr || IntPtr != IntRef ) )
462 Объявляет — TSharedPtr< int32, Mode > NullPtr;
463 Вызывает check( !( IntRef == NullPtr ) && ( IntRef != NullPtr ) )
473 Операция — class FMyClass : public TSharedFromThis< FMyClass, Mode > { public: TSharedRef< FMyClass, Mode > GetSelfAsShared() { return AsShared(); } }
485 Если ( 0 )
487   Объявляет — FMyClass MyClass;
488   Объявляет — TSharedRef< FMyClass, Mode > TheClassPtr( MyClass.GetSelfAsShared() );
491 Объявляет — TSharedPtr< FMyClass, Mode > TheClassPtr1( new FMyClass() );
493 Объявляет — FMyClass* MyClass = TheClassPtr1.Get();
494 Объявляет — TSharedRef< FMyClass, Mode > TheClassPtr2( MyClass->GetSelfAsShared() );
500 Объявляет — TSharedRef< int32, Mode > FooRef( new int32( 1 ) );
501 Объявляет — TSharedPtr< int32, Mode > FooPtr( FooRef );
504 Объявляет — TMap< TSharedPtr< int32, Mode >, bool > SharedPointerHash;
505 Вызывает SharedPointerHash.Add( FooPtr, true )
508 Объявляет — TMap< TSharedRef< int32, Mode >, bool > SharedRefHash;
509 Вызывает SharedRefHash.Add( FooRef, true )
510 Объявляет — const bool Value = SharedRefHash.FindRef( FooRef );
514 Объявляет — TMap< int32, TSharedRef< int32, Mode > > SharedRefValueHash;
515 Вызывает SharedRefValueHash.Add(10, FooRef)
516 Объявляет — const int32* FoundKey = SharedRefValueHash.FindKey(FooRef);
517 Вызывает check(FoundKey != nullptr && *FoundKey == 10)
522 Объявляет — TSharedRef< const int32, Mode > ConstFooRef( new int32( 1 ) );
523 Объявляет — TMap< int32, TSharedRef< const int32, Mode > > ConstSharedRefValueHash;
524 Вызывает ConstSharedRefValueHash.Add( 10, ConstFooRef )
525 Объявляет — const int32* FoundKey = ConstSharedRefValueHash.FindKey( ConstFooRef );
526 Вызывает check( FoundKey != nullptr && *FoundKey == 10 )
```

<a id="sym-1232092"></a>

## SharedPointerTesting::TestSharedPointer::FFooBar::GetFloatMember

Source/Runtime/Core/Public/Templates/SharedPointerTesting.inl, строка 304 · function

```
TSharedPtr<float,Mode> SharedPointerTesting::TestSharedPointer::FFooBar::GetFloatMember()
```

AST · строки 304–307

```
306 Возвращает FloatVal
```

<a id="sym-1232093"></a>

## SharedPointerTesting::TestSharedPointer::FFooBar::GetFloatValue

Source/Runtime/Core/Public/Templates/SharedPointerTesting.inl, строка 313 · function

```
TSharedPtr<float,Mode> SharedPointerTesting::TestSharedPointer::FFooBar::GetFloatValue()
```

AST · строки 313–316

```
315 Возвращает MakeShareable( new float( 123.0f ) )
```

<a id="sym-1232094"></a>

## SharedPointerTesting::TestSharedPointer::FMyClass::GetSelfAsShared

Source/Runtime/Core/Public/Templates/SharedPointerTesting.inl, строка 477 · function

```
TSharedRef<FMyClass,Mode> SharedPointerTesting::TestSharedPointer::FMyClass::GetSelfAsShared()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает AsShared()
```

<a id="sym-1232095"></a>

## TDereferenceWrapper::TDereferenceWrapper

Source/Runtime/Core/Public/Templates/Sorting.h, строка 19 · function

```
TDereferenceWrapper::TDereferenceWrapper(const PREDICATE_CLASS & InPredicate)
```

AST · строки 19–20

```
20 Инициализирует — : Predicate( InPredicate )
20 Пустое тело функции.
```

<a id="sym-1232096"></a>

## TDereferenceWrapper::operator ()

Source/Runtime/Core/Public/Templates/Sorting.h, строка 23 · function

```
UE_FORCEINLINE_HINT bool TDereferenceWrapper::operator ()(T & A,T & B)
```

Возвращает результат Predicate с аргументами  A, B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Predicate( A, B )
```

<a id="sym-1232097"></a>

## TDereferenceWrapper::operator ()

Source/Runtime/Core/Public/Templates/Sorting.h, строка 24 · function

```
UE_FORCEINLINE_HINT bool TDereferenceWrapper::operator ()(const T & A,const T & B) const
```

Возвращает результат Predicate с аргументами  A, B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Predicate( A, B )
```

<a id="sym-1232098"></a>

## TDereferenceWrapper::TDereferenceWrapper

Source/Runtime/Core/Public/Templates/Sorting.h, строка 32 · function

```
TDereferenceWrapper::TDereferenceWrapper(const PREDICATE_CLASS & InPredicate)
```

AST · строки 32–33

```
33 Инициализирует — : Predicate( InPredicate )
33 Пустое тело функции.
```

<a id="sym-1232099"></a>

## TDereferenceWrapper::operator ()

Source/Runtime/Core/Public/Templates/Sorting.h, строка 36 · function

```
UE_FORCEINLINE_HINT bool TDereferenceWrapper::operator ()(T * A,T * B) const
```

Возвращает результат Predicate с аргументами  *A, *B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Predicate( *A, *B )
```

<a id="sym-1232100"></a>

## TArrayRange::TArrayRange

Source/Runtime/Core/Public/Templates/Sorting.h, строка 49 · function

```
TArrayRange::TArrayRange(T * InPtr,int32 InSize)
```

AST · строки 49–53

```
50 Инициализирует — : Begin(InPtr) , Size(InSize)
52 Пустое тело функции.
```

<a id="sym-1232101"></a>

## TArrayRange::GetData

Source/Runtime/Core/Public/Templates/Sorting.h, строка 55 · function

```
T * TArrayRange::GetData() const
```

AST · строки 55–58

```
57 Возвращает Begin
```

<a id="sym-1232102"></a>

## TArrayRange::Num

Source/Runtime/Core/Public/Templates/Sorting.h, строка 60 · function

```
int32 TArrayRange::Num() const
```

AST · строки 60–63

```
62 Возвращает Size
```

<a id="sym-1232103"></a>

## TArrayRange::begin

Source/Runtime/Core/Public/Templates/Sorting.h, строка 65 · function

```
T * TArrayRange::begin() const
```

AST · строки 65–68

```
67 Возвращает this->Begin
```

<a id="sym-1232104"></a>

## TArrayRange::end

Source/Runtime/Core/Public/Templates/Sorting.h, строка 70 · function

```
T * TArrayRange::end() const
```

AST · строки 70–73

```
72 Возвращает this->Begin + this->Size
```

<a id="sym-1232105"></a>

## Merge

Source/Runtime/Core/Public/Templates/Sorting.h, строка 97 · function

```
void Merge(T * Out,T * In,const int32 Mid,const int32 Num,const PREDICATE_CLASS & Predicate)
```

AST · строки 97–118

```
99 Объявляет — int32 Merged = 0;
100 Объявляет — int32 Picked;
101 Объявляет — int32 A = 0, B = Mid;
103 Цикл с условием — while (Merged < Num)
105   Если (Merged != B && (B >= Num || !Predicate(In[B], In[A])))
107     Записывает в Picked значение A++
109   Иначе
111     Записывает в Picked значение B++
114   Записывает в Out[Merged] значение In[Picked]
116   Операция — ++Merged
```

<a id="sym-1232106"></a>

## FEuclidDivisionGCD::GCD

Source/Runtime/Core/Public/Templates/Sorting.h, строка 134 · function

```
int32 FEuclidDivisionGCD::GCD(int32 A,int32 B)
```

AST · строки 134–144

```
136 Цикл с условием — while (B != 0)
138   Объявляет — int32 Temp = B;
139   Записывает в B значение A % B
140   Записывает в A значение Temp
143 Возвращает A
```

<a id="sym-1232107"></a>

## TJugglingRotation::Rotate

Source/Runtime/Core/Public/Templates/Sorting.h, строка 165 · function

```
void TJugglingRotation::Rotate(T * First,const int32 From,const int32 To,const int32 Amount)
```

AST · строки 165–187

```
167 Если (Amount == 0)
169   Завершает вызов без значения
172 Объявляет — auto Num = To - From;
173 Объявляет — auto GCD = TGCDPolicy::GCD(Num, Amount);
174 Объявляет — auto CycleSize = Num / GCD;
176 Цикл — for (int32 Index = 0; Index < GCD; ++Index)
178   Объявляет — T BufferObject = MoveTemp(First[From + Index]);
179   Объявляет — int32 IndexToFill = Index;
181   Цикл — for (int32 InCycleIndex = 0; InCycleIndex < CycleSize; ++InCycleIndex)
183     Записывает в IndexToFill значение (IndexToFill + Amount) % Num
184     Вызывает Exchange(First[From + IndexToFill], BufferObject)
```

<a id="sym-1232108"></a>

## TRotationInPlaceMerge::Merge

Source/Runtime/Core/Public/Templates/Sorting.h, строка 208 · function

```
void TRotationInPlaceMerge::Merge(T * First,const int32 Mid,const int32 Num,const PREDICATE_CLASS & Predicate)
```

AST · строки 208–228

```
210 Объявляет — int32 AStart = 0;
211 Объявляет — int32 BStart = Mid;
213 Цикл с условием — while (AStart < BStart && BStart < Num)
216   Объявляет — int32 NewAOffset = (int32)AlgoImpl::UpperBoundInternal(First + AStart, BStart - AStart, First[BStart], FIdentityFunctor(), Predicate);
217   Обновляет AStart операцией += с NewAOffset
219   Если (AStart >= BStart)
220     Выходит из ближайшего цикла или switch — break;
223   Объявляет — int32 NewBOffset = (int32)AlgoImpl::LowerBoundInternal(First + BStart, Num - BStart, First[AStart], FIdentityFunctor(), Predicate);
224   Вызывает TRotationPolicy::Rotate(First, AStart, BStart + NewBOffset, NewBOffset)
225   Обновляет BStart операцией += с NewBOffset
226   Обновляет AStart операцией += с NewBOffset + 1
```

<a id="sym-1232109"></a>

## TMergeSort::Sort

Source/Runtime/Core/Public/Templates/Sorting.h, строка 249 · function

```
void TMergeSort::Sort(T * First,const int32 Num,const PREDICATE_CLASS & Predicate)
```

AST · строки 249–304

```
251 Объявляет — int32 SubgroupStart = 0;
253 Если (MinMergeSubgroupSize > 1)
255   Если (MinMergeSubgroupSize > 2)
258     Тело цикла — do
260       Объявляет — int32 GroupEnd = FPlatformMath::Min(SubgroupStart + MinMergeSubgroupSize, Num);
261       Тело цикла — do
263         Цикл — for (int32 It = SubgroupStart; It < GroupEnd - 1; ++It)
265           Если (Predicate(First[It + 1], First[It]))
267             Вызывает Exchange(First[It], First[It + 1])
270         Операция — GroupEnd--
261       Условие продолжения — (GroupEnd - SubgroupStart > 1)
273       Обновляет SubgroupStart операцией += с MinMergeSubgroupSize
258     Условие продолжения — (SubgroupStart < Num)
276   Иначе
278     Цикл — for (int32 Subgroup = 0; Subgroup < Num; Subgroup += 2)
280       Если (Subgroup + 1 < Num && Predicate(First[Subgroup + 1], First[Subgroup]))
282         Вызывает Exchange(First[Subgroup], First[Subgroup + 1])
288 Объявляет — int32 SubgroupSize = MinMergeSubgroupSize;
289 Цикл с условием — while (SubgroupSize < Num)
291   Записывает в SubgroupStart значение 0
292   Тело цикла — do
294     Вызывает TMergePolicy::Merge( First + SubgroupStart, SubgroupSize, FPlatformMath::Min(SubgroupSize << 1, Num - SubgroupStart), Predicate)
299     Обновляет SubgroupStart операцией += с SubgroupSize << 1
292   Условие продолжения — (SubgroupStart < Num)
302   Обновляет SubgroupSize операцией <<= с 1
```

<a id="sym-1232110"></a>

## StableSortInternal

Source/Runtime/Core/Public/Templates/Sorting.h, строка 319 · function

```
void StableSortInternal(T * First,const int32 Num,const PREDICATE_CLASS & Predicate)
```

AST · строки 319–322

```
321 Вызывает TMergeSort<TRotationInPlaceMerge<TJugglingRotation<FEuclidDivisionGCD> > >::Sort(First, Num, Predicate)
```

<a id="sym-1232111"></a>

## RadixSort32

Source/Runtime/Core/Public/Templates/Sorting.h, строка 331 · function

```
void RadixSort32(ValueType * RESTRICT Dst,ValueType * RESTRICT Src,CountType Num,const SortKeyClass & SortKey)
```

Границы Ctags с фрагментами · строки 331–404

```
333 Объявляет — CountType Histograms[ 1024 + 2048 + 2048 ];
334 Операция — CountType* RESTRICT Histogram0 = Histograms + 0
335 Операция — CountType* RESTRICT Histogram1 = Histogram0 + 1024
336 Операция — CountType* RESTRICT Histogram2 = Histogram1 + 2048
338 Вызывает FMemory::Memzero( Histograms, sizeof( Histograms ) )
342 Объявляет — const ValueType* RESTRICT s = (const ValueType* RESTRICT)Src;
343 Цикл — for( CountType i = 0; i < Num; i++ )
345   Объявляет — uint32 Key = SortKey( s[i] );
346   Операция — Histogram0[ ( Key >> 0 ) & 1023 ]++
347   Операция — Histogram1[ ( Key >> 10 ) & 2047 ]++
348   Операция — Histogram2[ ( Key >> 21 ) & 2047 ]++
354 Объявляет — CountType Sum0 = 0;
355 Объявляет — CountType Sum1 = 0;
356 Объявляет — CountType Sum2 = 0;
357 Цикл — for( CountType i = 0; i < 1024; i++ )
359   Объявляет — CountType t;
360   Записывает в t значение Histogram0[i] + Sum0
360   Записывает в Histogram0[i] значение Sum0 - 1
360   Записывает в Sum0 значение t
361   Записывает в t значение Histogram1[i] + Sum1
361   Записывает в Histogram1[i] значение Sum1 - 1
361   Записывает в Sum1 значение t
362   Записывает в t значение Histogram2[i] + Sum2
362   Записывает в Histogram2[i] значение Sum2 - 1
362   Записывает в Sum2 значение t
364 Цикл — for( CountType i = 1024; i < 2048; i++ )
366   Объявляет — CountType t;
367   Записывает в t значение Histogram1[i] + Sum1
367   Записывает в Histogram1[i] значение Sum1 - 1
367   Записывает в Sum1 значение t
368   Записывает в t значение Histogram2[i] + Sum2
368   Записывает в Histogram2[i] значение Sum2 - 1
368   Записывает в Sum2 значение t
373 Объявляет — const ValueType* RESTRICT s = (const ValueType* RESTRICT)Src;
374 Операция — ValueType* RESTRICT d = Dst
375 Цикл — for( CountType i = 0; i < Num; i++ )
377   Объявляет — ValueType Value = s[i];
378   Объявляет — uint32 Key = SortKey( Value );
379   Записывает в d[ ++Histogram0[ ( (Key >> 0) & 1023 ) ] ] значение Value
384 Объявляет — const ValueType* RESTRICT s = (const ValueType* RESTRICT)Dst;
385 Операция — ValueType* RESTRICT d = Src
386 Цикл — for( CountType i = 0; i < Num; i++ )
388   Объявляет — ValueType Value = s[i];
389   Объявляет — uint32 Key = SortKey( Value );
390   Записывает в d[ ++Histogram1[ ( (Key >> 10) & 2047 ) ] ] значение Value
395 Объявляет — const ValueType* RESTRICT s = (const ValueType* RESTRICT)Src;
396 Операция — ValueType* RESTRICT d = Dst
397 Цикл — for( CountType i = 0; i < Num; i++ )
399   Объявляет — ValueType Value = s[i];
400   Объявляет — uint32 Key = SortKey( Value );
401   Записывает в d[ ++Histogram2[ ( (Key >> 21) & 2047 ) ] ] значение Value
```

<a id="sym-1232112"></a>

## TRadixSortKeyCastUint32::operator ()

Source/Runtime/Core/Public/Templates/Sorting.h, строка 410 · function

```
UE_FORCEINLINE_HINT uint32 TRadixSortKeyCastUint32::operator ()(const T & Value) const
```

AST · строки 410–413

```
412 Возвращает (uint32)Value
```

<a id="sym-1232113"></a>

## RadixSort32

Source/Runtime/Core/Public/Templates/Sorting.h, строка 417 · function

```
void RadixSort32(ValueType * RESTRICT Dst,ValueType * RESTRICT Src,CountType Num)
```

Границы Ctags · строки 417–420

```
419 Вызывает RadixSort32( Dst, Src, Num, TRadixSortKeyCastUint32< ValueType >() )
```

<a id="sym-1232114"></a>

## FRadixSortKeyFloat::operator ()

Source/Runtime/Core/Public/Templates/Sorting.h, строка 426 · function

```
uint32 FRadixSortKeyFloat::operator ()(float Value) const
```

AST · строки 426–433

```
428 Объявляет — union { float f; uint32 i; } v;
429 Записывает в v.f значение Value
431 Объявляет — uint32 mask = -int32( v.i >> 31 ) | 0x80000000;
432 Возвращает v.i ^ mask
```

<a id="sym-1232115"></a>

## RadixSort32

Source/Runtime/Core/Public/Templates/Sorting.h, строка 437 · function

```
void RadixSort32(float * RESTRICT Dst,float * RESTRICT Src,CountType Num)
```

AST · строки 437–440

```
439 Вызывает RadixSort32( Dst, Src, Num, FRadixSortKeyFloat() )
```

<a id="sym-1232116"></a>

## RadixSort64

Source/Runtime/Core/Public/Templates/Sorting.h, строка 456 · function

```
void RadixSort64(ValueType * RESTRICT Array,ValueType * RESTRICT Buffer,CountType Num,const SortKeyClass & SortKey)
```

Границы Ctags с фрагментами · строки 456–576

```
458 Объявляет — CountType Histograms[(1024 * 2) + (2048 * 4)];
459 Операция — CountType* RESTRICT Histogram0 = Histograms + 0
460 Операция — CountType* RESTRICT Histogram1 = Histogram0 + 1024
461 Операция — CountType* RESTRICT Histogram2 = Histogram1 + 1024
462 Операция — CountType* RESTRICT Histogram3 = Histogram2 + 2048
463 Операция — CountType* RESTRICT Histogram4 = Histogram3 + 2048
464 Операция — CountType* RESTRICT Histogram5 = Histogram4 + 2048
465 Вызывает FMemory::Memzero(Histograms, sizeof(Histograms))
469 Операция — ValueType* RESTRICT s = Array
470 Цикл — for (CountType i = 0; i < Num; i++)
472   Объявляет — uint64 Key = SortKey( *s++ );
473   Операция — Histogram0[(Key >> 0) & 1023]++
474   Операция — Histogram1[(Key >> 10) & 1023]++
475   Операция — Histogram2[(Key >> 20) & 2047]++
476   Операция — Histogram3[(Key >> 31) & 2047]++
477   Операция — Histogram4[(Key >> 42) & 2047]++
478   Операция — Histogram5[(Key >> 53) & 2047]++
484 Объявляет — CountType Sum0 = 0;
485 Объявляет — CountType Sum1 = 0;
486 Объявляет — CountType Sum2 = 0;
487 Объявляет — CountType Sum3 = 0;
488 Объявляет — CountType Sum4 = 0;
489 Объявляет — CountType Sum5 = 0;
490 Объявляет — CountType i = 0;
491 Цикл — for (; i < 1024; i++)
493   Объявляет — CountType t0 = Histogram0[i] + Sum0;
493   Записывает в Histogram0[i] значение Sum0
493   Записывает в Sum0 значение t0
494   Объявляет — CountType t1 = Histogram1[i] + Sum1;
494   Записывает в Histogram1[i] значение Sum1
494   Записывает в Sum1 значение t1
495   Объявляет — CountType t2 = Histogram2[i] + Sum2;
495   Записывает в Histogram2[i] значение Sum2
495   Записывает в Sum2 значение t2
496   Объявляет — CountType t3 = Histogram3[i] + Sum3;
496   Записывает в Histogram3[i] значение Sum3
496   Записывает в Sum3 значение t3
497   Объявляет — CountType t4 = Histogram4[i] + Sum4;
497   Записывает в Histogram4[i] значение Sum4
497   Записывает в Sum4 значение t4
498   Объявляет — CountType t5 = Histogram5[i] + Sum5;
498   Записывает в Histogram5[i] значение Sum5
498   Записывает в Sum5 значение t5
500 Цикл — for (; i < 2048; i++)
502   Объявляет — CountType t2 = Histogram2[i] + Sum2;
502   Записывает в Histogram2[i] значение Sum2
502   Записывает в Sum2 значение t2
503   Объявляет — CountType t3 = Histogram3[i] + Sum3;
503   Записывает в Histogram3[i] значение Sum3
503   Записывает в Sum3 значение t3
504   Объявляет — CountType t4 = Histogram4[i] + Sum4;
504   Записывает в Histogram4[i] значение Sum4
504   Записывает в Sum4 значение t4
505   Объявляет — CountType t5 = Histogram5[i] + Sum5;
505   Записывает в Histogram5[i] значение Sum5
505   Записывает в Sum5 значение t5
510 Операция — ValueType* RESTRICT Source = Array
511 Операция — ValueType* RESTRICT Destination = Buffer
512 Цикл — for (CountType i = 0; i < Num; i++)
514   Объявляет — uint64 Value = SortKey(*Source);
515   Объявляет — SIZE_T Index = Histogram0[((Value >> 0) & 1023)]++;
516   Если (BufferState == ERadixSortBufferState::IsInitialized)
518     Записывает в Destination[Index] значение MoveTemp(*Source++)
520   Иначе
522     Операция — new(Destination + Index) ValueType(MoveTemp(*Source++))
528 Операция — ValueType* RESTRICT Source = Buffer
529 Операция — ValueType* RESTRICT Destination = Array
530 Цикл — for (CountType i = 0; i < Num; i++)
532   Объявляет — uint64 Value = SortKey(*Source);
533   Записывает в Destination[Histogram1[((Value >> 10) & 1023)]++] значение MoveTemp(*Source++)
538 Операция — ValueType* RESTRICT Source = Array
539 Операция — ValueType* RESTRICT Destination = Buffer
540 Цикл — for (CountType i = 0; i < Num; i++)
542   Объявляет — uint64 Value = SortKey(*Source);
543   Записывает в Destination[Histogram2[((Value >> 20) & 2047)]++] значение MoveTemp(*Source++)
548 Операция — ValueType* RESTRICT Source = Buffer
549 Операция — ValueType* RESTRICT Destination = Array
550 Цикл — for (CountType i = 0; i < Num; i++)
552   Объявляет — uint64 Value = SortKey(*Source);
553   Записывает в Destination[Histogram3[((Value >> 31) & 2047)]++] значение MoveTemp(*Source++)
558 Операция — ValueType* RESTRICT Source = Array
559 Операция — ValueType* RESTRICT Destination = Buffer
560 Цикл — for (CountType i = 0; i < Num; i++)
562   Объявляет — uint64 Value = SortKey(*Source);
563   Записывает в Destination[Histogram4[((Value >> 42) & 2047)]++] значение MoveTemp(*Source++)
568 Операция — ValueType* RESTRICT Source = Buffer
569 Операция — ValueType* RESTRICT Destination = Array
570 Цикл — for (CountType i = 0; i < Num; i++)
572   Объявляет — uint64 Value = SortKey(*Source);
573   Записывает в Destination[Histogram5[((Value >> 53) & 2047)]++] значение MoveTemp(*Source++)
```

<a id="sym-1232117"></a>

## TRadixSortKeyCastUint64::operator ()

Source/Runtime/Core/Public/Templates/Sorting.h, строка 581 · function

```
UE_FORCEINLINE_HINT uint64 TRadixSortKeyCastUint64::operator ()(const T & Value) const
```

AST · строки 581–584

```
583 Возвращает (uint64)Value
```

<a id="sym-1232118"></a>

## RadixSort64

Source/Runtime/Core/Public/Templates/Sorting.h, строка 588 · function

```
void RadixSort64(ValueType * RESTRICT Array,ValueType * RESTRICT Buffer,CountType Num)
```

Границы Ctags · строки 588–591

```
590 Вызывает RadixSort64<BufferState>(Array, Buffer, Num, TRadixSortKeyCastUint64< ValueType >())
```

<a id="sym-1232119"></a>

## RadixSort64

Source/Runtime/Core/Public/Templates/Sorting.h, строка 594 · function

```
void RadixSort64(ValueType * RESTRICT Array,CountType Num,const SortKeyClass & SortKey)
```

Границы Ctags · строки 594–599

```
596 Объявляет — TArray<ValueType> Buffer;
597 Вызывает Buffer.AddUninitialized(Num)
598 Вызывает RadixSort64<ERadixSortBufferState::IsUninitialized>(Array, Buffer.GetData(), Num, SortKey)
```

<a id="sym-1232120"></a>

## RadixSort64

Source/Runtime/Core/Public/Templates/Sorting.h, строка 602 · function

```
void RadixSort64(ValueType * RESTRICT Array,CountType Num)
```

Границы Ctags · строки 602–605

```
604 Вызывает RadixSort64(Array, Num, TRadixSortKeyCastUint64< ValueType >())
```

<a id="sym-1232121"></a>

## MakeTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 45 · prototype

```
TTuple<std::decay_t<Types>...> MakeTuple(Types &&...Args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 64](symbols-1237.md#sym-1236366)

<a id="sym-1232122"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 62 · function

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement(EForwardingConstructor,ArgType && Arg)
```

AST · строки 62–65

```
63 Инициализирует — : Value(Forward<ArgType>(Arg))
64 Пустое тело функции.
```

<a id="sym-1232123"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 67 · function

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement()
```

AST · строки 67–70

```
68 Инициализирует — : Value()
69 Пустое тело функции.
```

<a id="sym-1232124"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 72 · prototype

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement(TTupleBaseElement &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232125"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 73 · prototype

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement(const TTupleBaseElement &)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232126"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 74 · prototype

```
TTupleBaseElement & UE::Core::Private::Tuple::TTupleBaseElement::operator =(TTupleBaseElement &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232127"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 75 · prototype

```
TTupleBaseElement & UE::Core::Private::Tuple::TTupleBaseElement::operator =(const TTupleBaseElement &)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232128"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 84 · function

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement(EForwardingConstructor,ArgType && Arg)
```

AST · строки 84–87

```
85 Инициализирует — : Key(Forward<ArgType>(Arg))
86 Пустое тело функции.
```

<a id="sym-1232129"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 89 · function

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement()
```

AST · строки 89–92

```
90 Инициализирует — : Key()
91 Пустое тело функции.
```

<a id="sym-1232130"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 94 · prototype

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement(TTupleBaseElement &&)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232131"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement

Source/Runtime/Core/Public/Templates/Tuple.h, строка 95 · prototype

```
UE::Core::Private::Tuple::TTupleBaseElement::TTupleBaseElement(const TTupleBaseElement &)
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232132"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 96 · prototype

```
TTupleBaseElement & UE::Core::Private::Tuple::TTupleBaseElement::operator =(TTupleBaseElement &&)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232133"></a>

## UE::Core::Private::Tuple::TTupleBaseElement::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 97 · prototype

```
TTupleBaseElement & UE::Core::Private::Tuple::TTupleBaseElement::operator =(const TTupleBaseElement &)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232134"></a>

## UE::Core::Private::Tuple::TTupleElementGetterByIndex::GetImpl

Source/Runtime/Core/Public/Templates/Tuple.h, строка 106 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleElementGetterByIndex::GetImpl(const volatile TTupleBaseElement<DeducedType,Index,TupleSize> & Element,TupleType && Tuple)
```

AST с фрагментами · строки 106–122

```
108 Ветка препроцессора — #if UE_TUPLE_REFERENCE_WORKAROUND
109   Если (!std::is_reference_v<TupleType> && std::is_reference_v<DeducedType>)
111     Возвращает (DeducedType)GetImpl(Element, Tuple)
113   Фрагмент с неоднозначным синтаксисом — else
117 Объявляет — decltype(auto) Result = (ForwardAsBase<TupleType, TTupleBaseElement<DeducedType, Index, TupleSize>>(Tuple).Value);
120 Возвращает static_cast<std::conditional_t<!std::is_reference_v<TupleType> && std::is_rvalue_reference_v<DeducedType>, DeducedType, decltype(Result)>>(Result)
```

<a id="sym-1232135"></a>

## UE::Core::Private::Tuple::TTupleElementGetterByIndex::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 125 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleElementGetterByIndex::Get(TupleType && Tuple)
```

AST · строки 125–128

```
127 Возвращает GetImpl(Tuple, Forward<TupleType>(Tuple))
```

<a id="sym-1232136"></a>

## UE::Core::Private::Tuple::TTupleElementGetterByIndex::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 135 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleElementGetterByIndex::Get(TupleType && Tuple)
```

AST с фрагментами · строки 135–152

```
137 Ветка препроцессора — #if UE_TUPLE_REFERENCE_WORKAROUND
138   Операция — using KeyType = decltype(std::decay_t<TupleType>::Key);
139   Если (!std::is_reference_v<TupleType> && std::is_reference_v<KeyType>)
141     Возвращает (KeyType)Get(Tuple)
143   Фрагмент с неоднозначным синтаксисом — else
147 Объявляет — decltype(auto) Result = (ForwardAsBase<TupleType, TTupleBaseElement<decltype(Tuple.Key), 0, 2>>(Tuple).Key);
150 Возвращает static_cast<std::conditional_t<!std::is_reference_v<TupleType> && std::is_rvalue_reference_v<decltype(Tuple.Key)>, decltype(Tuple.Key), decltype(Result)>>(Result)
```

<a id="sym-1232137"></a>

## UE::Core::Private::Tuple::TTupleElementGetterByType::GetImpl

Source/Runtime/Core/Public/Templates/Tuple.h, строка 159 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleElementGetterByType::GetImpl(const volatile TTupleBaseElement<Type,DeducedIndex,TupleSize> &,TupleType && Tuple)
```

AST · строки 159–162

```
161 Возвращает TTupleElementGetterByIndex<DeducedIndex, TupleSize>::Get(Forward<TupleType>(Tuple))
```

<a id="sym-1232138"></a>

## UE::Core::Private::Tuple::TTupleElementGetterByType::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 165 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleElementGetterByType::Get(TupleType && Tuple)
```

AST · строки 165–168

```
167 Возвращает GetImpl(Tuple, Forward<TupleType>(Tuple))
```

<a id="sym-1232139"></a>

## UE::Core::Private::Tuple::FEqualityHelper::Compare

Source/Runtime/Core/Public/Templates/Tuple.h, строка 175 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::FEqualityHelper::Compare(const TupleType & Lhs,const TupleType & Rhs)
```

AST · строки 175–178

```
177 Возвращает Lhs.template Get<ArgToCompare>() == Rhs.template Get<ArgToCompare>() && FEqualityHelper<ArgCount, ArgToCompare + 1>::Compare(Lhs, Rhs)
```

<a id="sym-1232140"></a>

## UE::Core::Private::Tuple::FEqualityHelper::Compare

Source/Runtime/Core/Public/Templates/Tuple.h, строка 185 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::FEqualityHelper::Compare(const TupleType & Lhs,const TupleType & Rhs)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–188

```
187 Возвращает true
```

<a id="sym-1232141"></a>

## UE::Core::Private::Tuple::TLessThanHelper::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 195 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TLessThanHelper::Do(const TupleType & Lhs,const TupleType & Rhs)
```

AST · строки 195–198

```
197 Возвращает Lhs.template Get<ArgToCompare>() < Rhs.template Get<ArgToCompare>() || (!(Rhs.template Get<ArgToCompare>() < Lhs.template Get<ArgToCompare>()) && TLessThanHelper<NumArgs, ArgToCompare + 1>::Do(Lhs, Rhs))
```

<a id="sym-1232142"></a>

## UE::Core::Private::Tuple::TLessThanHelper::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 205 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TLessThanHelper::Do(const TupleType & Lhs,const TupleType & Rhs)
```

AST · строки 205–208

```
207 Возвращает Lhs.template Get<ArgToCompare>() < Rhs.template Get<ArgToCompare>()
```

<a id="sym-1232143"></a>

## UE::Core::Private::Tuple::TLessThanHelper::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 215 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TLessThanHelper::Do(const TupleType & Lhs,const TupleType & Rhs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-1232144"></a>

## UE::Core::Private::Tuple::TTupleBase::TTupleBase

Source/Runtime/Core/Public/Templates/Tuple.h, строка 228 · function

```
UE::Core::Private::Tuple::TTupleBase::TTupleBase(EForwardingConstructor,ArgTypes &&...Args)
```

AST · строки 228–231

```
229 Инициализирует — : TTupleBaseElement<Types, Indices, sizeof...(Types)>(ForwardingConstructor, Forward<ArgTypes>(Args))...
230 Пустое тело функции.
```

<a id="sym-1232145"></a>

## UE::Core::Private::Tuple::TTupleBase::TTupleBase

Source/Runtime/Core/Public/Templates/Tuple.h, строка 234 · function

```
UE::Core::Private::Tuple::TTupleBase::TTupleBase(EOtherTupleConstructor,TupleType && Other)
```

AST · строки 234–237

```
235 Инициализирует — : TTupleBaseElement<Types, Indices, sizeof...(Types)>(ForwardingConstructor, Forward<TupleType>(Other).template Get<Indices>())...
236 Пустое тело функции.
```

<a id="sym-1232146"></a>

## UE::Core::Private::Tuple::TTupleBase::TTupleBase

Source/Runtime/Core/Public/Templates/Tuple.h, строка 239 · prototype

```
UE::Core::Private::Tuple::TTupleBase::TTupleBase()
```

Явное объявление · строки 239–239

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232147"></a>

## UE::Core::Private::Tuple::TTupleBase::TTupleBase

Source/Runtime/Core/Public/Templates/Tuple.h, строка 240 · prototype

```
UE::Core::Private::Tuple::TTupleBase::TTupleBase(TTupleBase && Other)
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232148"></a>

## UE::Core::Private::Tuple::TTupleBase::TTupleBase

Source/Runtime/Core/Public/Templates/Tuple.h, строка 241 · prototype

```
UE::Core::Private::Tuple::TTupleBase::TTupleBase(const TTupleBase & Other)
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232149"></a>

## UE::Core::Private::Tuple::TTupleBase::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 242 · prototype

```
TTupleBase & UE::Core::Private::Tuple::TTupleBase::operator =(TTupleBase && Other)
```

Явное объявление · строки 242–242

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232150"></a>

## UE::Core::Private::Tuple::TTupleBase::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 243 · prototype

```
TTupleBase & UE::Core::Private::Tuple::TTupleBase::operator =(const TTupleBase & Other)
```

Явное объявление · строки 243–243

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232151"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 245 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 245–245

```
245 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
245 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast< TTupleBase& >(*this))
```

<a id="sym-1232152"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 246 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 246–246

```
246 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
246 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast<const TTupleBase& >(*this))
```

<a id="sym-1232153"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 247 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 247–247

```
247 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
247 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast< volatile TTupleBase& >(*this))
```

<a id="sym-1232154"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 248 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 248–248

```
248 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
248 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast<const volatile TTupleBase& >(*this))
```

<a id="sym-1232155"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 249 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 249–249

```
249 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
249 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast< TTupleBase&&>(*this))
```

<a id="sym-1232156"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 250 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 250–250

```
250 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
250 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast<const TTupleBase&&>(*this))
```

<a id="sym-1232157"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 251 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 251–251

```
251 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
251 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast< volatile TTupleBase&&>(*this))
```

<a id="sym-1232158"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 252 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 252–252

```
252 Операция — static_assert(Index < sizeof...(Types), "Invalid index passed to TTuple::Get");
252 Возвращает TTupleElementGetterByIndex<Index, sizeof...(Types)>::Get(static_cast<const volatile TTupleBase&&>(*this))
```

<a id="sym-1232159"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 254 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 254–254

```
254 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
254 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast< TTupleBase& >(*this))
```

<a id="sym-1232160"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 255 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 255–255

```
255 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
255 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast<const TTupleBase& >(*this))
```

<a id="sym-1232161"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 256 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 256–256

```
256 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
256 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast< volatile TTupleBase& >(*this))
```

<a id="sym-1232162"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 257 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 257–257

```
257 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
257 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast<const volatile TTupleBase& >(*this))
```

<a id="sym-1232163"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 258 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 258–258

```
258 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
258 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast< TTupleBase&&>(*this))
```

<a id="sym-1232164"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 259 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 259–259

```
259 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
259 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast<const TTupleBase&&>(*this))
```

<a id="sym-1232165"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 260 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get()
```

AST · строки 260–260

```
260 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
260 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast< volatile TTupleBase&&>(*this))
```

<a id="sym-1232166"></a>

## UE::Core::Private::Tuple::TTupleBase::Get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 261 · function

```
UE_FORCEINLINE_HINT decltype(auto) UE::Core::Private::Tuple::TTupleBase::Get() const
```

AST · строки 261–261

```
261 Операция — static_assert(TTypeCountInParameterPack_V<T, Types...> == 1, "Invalid type passed to TTuple::Get");
261 Возвращает TTupleElementGetterByType<T, sizeof...(Types)>::Get(static_cast<const volatile TTupleBase&&>(*this))
```

<a id="sym-1232167"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 263 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 263–263

```
263 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast< TTupleBase& >(*this).template Get<Indices>()...)
```

<a id="sym-1232168"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 264 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 264–264

```
264 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast<const TTupleBase& >(*this).template Get<Indices>()...)
```

<a id="sym-1232169"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 265 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 265–265

```
265 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast< volatile TTupleBase& >(*this).template Get<Indices>()...)
```

<a id="sym-1232170"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 266 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 266–266

```
266 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast<const volatile TTupleBase& >(*this).template Get<Indices>()...)
```

<a id="sym-1232171"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 267 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 267–267

```
267 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast< TTupleBase&&>(*this).template Get<Indices>()...)
```

<a id="sym-1232172"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 268 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 268–268

```
268 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast<const TTupleBase&&>(*this).template Get<Indices>()...)
```

<a id="sym-1232173"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 269 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 269–269

```
269 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast< volatile TTupleBase&&>(*this).template Get<Indices>()...)
```

<a id="sym-1232174"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyAfter

Source/Runtime/Core/Public/Templates/Tuple.h, строка 270 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyAfter(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 270–270

```
270 Возвращает ::Invoke(Func, Forward<ArgTypes>(Args)..., static_cast<const volatile TTupleBase&&>(*this).template Get<Indices>()...)
```

<a id="sym-1232175"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 272 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 272–272

```
272 Возвращает ::Invoke(Func, static_cast< TTupleBase& >(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232176"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 273 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 273–273

```
273 Возвращает ::Invoke(Func, static_cast<const TTupleBase& >(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232177"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 274 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 274–274

```
274 Возвращает ::Invoke(Func, static_cast< volatile TTupleBase& >(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232178"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 275 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 275–275

```
275 Возвращает ::Invoke(Func, static_cast<const volatile TTupleBase& >(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232179"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 276 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 276–276

```
276 Возвращает ::Invoke(Func, static_cast< TTupleBase&&>(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232180"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 277 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 277–277

```
277 Возвращает ::Invoke(Func, static_cast<const TTupleBase&&>(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232181"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 278 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 278–278

```
278 Возвращает ::Invoke(Func, static_cast< volatile TTupleBase&&>(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232182"></a>

## UE::Core::Private::Tuple::TTupleBase::ApplyBefore

Source/Runtime/Core/Public/Templates/Tuple.h, строка 279 · function

```
decltype(auto) UE::Core::Private::Tuple::TTupleBase::ApplyBefore(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 279–279

```
279 Возвращает ::Invoke(Func, static_cast<const volatile TTupleBase&&>(*this).template Get<Indices>()..., Forward<ArgTypes>(Args)...)
```

<a id="sym-1232183"></a>

## UE::Core::Private::Tuple::TTupleBase::Serialize

Source/Runtime/Core/Public/Templates/Tuple.h, строка 281 · function

```
void UE::Core::Private::Tuple::TTupleBase::Serialize(FArchive & Ar,TTupleBase & Tuple)
```

AST · строки 281–286

```
284 Объявляет — int Temp[] = { 0, (Ar << Tuple.template Get<Indices>(), 0)... };
285 Операция — (void)Temp
```

<a id="sym-1232184"></a>

## UE::Core::Private::Tuple::TTupleBase::SerializeStructured

Source/Runtime/Core/Public/Templates/Tuple.h, строка 288 · function

```
void UE::Core::Private::Tuple::TTupleBase::SerializeStructured(FStructuredArchive::FSlot Slot,TTupleBase & Tuple)
```

AST · строки 288–294

```
291 Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
292 Объявляет — int Temp[] = { 0, (Stream.EnterElement() << Tuple.template Get<Indices>(), 0)... };
293 Операция — (void)Temp
```

<a id="sym-1232185"></a>

## UE::Core::Private::Tuple::TTupleBase::operator ==

Source/Runtime/Core/Public/Templates/Tuple.h, строка 296 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TTupleBase::operator ==(const TTupleBase & Rhs) const
```

AST · строки 296–300

```
299 Возвращает FEqualityHelper<sizeof...(Types), 0>::Compare(*this, Rhs)
```

<a id="sym-1232186"></a>

## UE::Core::Private::Tuple::TTupleBase::operator !=

Source/Runtime/Core/Public/Templates/Tuple.h, строка 302 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TTupleBase::operator !=(const TTupleBase & Rhs) const
```

AST · строки 302–305

```
304 Возвращает !(*this == Rhs)
```

<a id="sym-1232187"></a>

## UE::Core::Private::Tuple::TTupleBase::operator <

Source/Runtime/Core/Public/Templates/Tuple.h, строка 307 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TTupleBase::operator <(const TTupleBase & Rhs) const
```

AST · строки 307–310

```
309 Возвращает TLessThanHelper<sizeof...(Types)>::Do(*this, Rhs)
```

<a id="sym-1232188"></a>

## UE::Core::Private::Tuple::TTupleBase::operator <=

Source/Runtime/Core/Public/Templates/Tuple.h, строка 312 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TTupleBase::operator <=(const TTupleBase & Rhs) const
```

AST · строки 312–315

```
314 Возвращает !(Rhs < *this)
```

<a id="sym-1232189"></a>

## UE::Core::Private::Tuple::TTupleBase::operator >

Source/Runtime/Core/Public/Templates/Tuple.h, строка 317 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TTupleBase::operator >(const TTupleBase & Rhs) const
```

AST · строки 317–320

```
319 Возвращает Rhs < *this
```

<a id="sym-1232190"></a>

## UE::Core::Private::Tuple::TTupleBase::operator >=

Source/Runtime/Core/Public/Templates/Tuple.h, строка 322 · function

```
UE_FORCEINLINE_HINT bool UE::Core::Private::Tuple::TTupleBase::operator >=(const TTupleBase & Rhs) const
```

AST · строки 322–325

```
324 Возвращает !(*this < Rhs)
```

<a id="sym-1232191"></a>

## UE::Core::Private::Tuple::Assign

Source/Runtime/Core/Public/Templates/Tuple.h, строка 329 · function

```
void UE::Core::Private::Tuple::Assign(LhsType & Lhs,RhsType && Rhs,TIntegerSequence<uint32,Indices...>)
```

AST с фрагментами · строки 329–334

```
332 Объявляет — int Temp[] = { 0, (Lhs.template Get<Indices>() = Forward<RhsType>(Rhs).template Get<Indices>(), 0)... };
333 Операция — (void)Temp
```

<a id="sym-1232192"></a>

## UE::Core::Private::Tuple::MakeTupleImpl

Source/Runtime/Core/Public/Templates/Tuple.h, строка 337 · function

```
UE_FORCEINLINE_HINT TTuple<ElementTypes...> UE::Core::Private::Tuple::MakeTupleImpl(Types &&...Args)
```

AST · строки 337–340

```
339 Возвращает TTuple<ElementTypes...>(Forward<Types>(Args)...)
```

<a id="sym-1232193"></a>

## UE::Core::Private::Tuple::TTransformTuple_Impl::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 349 · function

```
decltype(auto) UE::Core::Private::Tuple::TTransformTuple_Impl::Do(TupleType && Tuple,FuncType Func)
```

AST · строки 349–352

```
351 Возвращает MakeTuple(Func(Forward<TupleType>(Tuple).template Get<Indices>())...)
```

<a id="sym-1232194"></a>

## UE::Core::Private::Tuple::TVisitTupleElements_Impl::InvokeFunc

Source/Runtime/Core/Public/Templates/Tuple.h, строка 364 · function

```
UE_FORCEINLINE_HINT void UE::Core::Private::Tuple::TVisitTupleElements_Impl::InvokeFunc(FuncType && Func,TupleTypes &&...Tuples)
```

AST · строки 364–367

```
366 Вызывает ::Invoke(Forward<FuncType>(Func), Forward<TupleTypes>(Tuples).template Get<Index>()...)
```

<a id="sym-1232195"></a>

## UE::Core::Private::Tuple::TVisitTupleElements_Impl::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 370 · function

```
void UE::Core::Private::Tuple::TVisitTupleElements_Impl::Do(FuncType && Func,TupleTypes &&...Tuples)
```

AST · строки 370–375

```
373 Объявляет — int Temp[] = { 0, (InvokeFunc<Indices>(Forward<FuncType>(Func), Forward<TupleTypes>(Tuples)...), 0)... };
374 Операция — (void)Temp
```

<a id="sym-1232196"></a>

## UE::Core::Private::Tuple::TCVTupleIndex::Resolve

Source/Runtime/Core/Public/Templates/Tuple.h, строка 455 · prototype

```
char (&)[DeducedIndex+1] UE::Core::Private::Tuple::TCVTupleIndex::Resolve(TTupleBaseElement<Type,DeducedIndex,sizeof...(TupleTypes)> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232197"></a>

## UE::Core::Private::Tuple::TCVTupleIndex::Resolve

Source/Runtime/Core/Public/Templates/Tuple.h, строка 456 · prototype

```
char UE::Core::Private::Tuple::TCVTupleIndex::Resolve(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232198"></a>

## UE::Core::Private::Tuple::TCVTupleElement::Resolve

Source/Runtime/Core/Public/Templates/Tuple.h, строка 479 · prototype

```
DeducedType UE::Core::Private::Tuple::TCVTupleElement::Resolve(TTupleBaseElement<DeducedType,Index,sizeof...(TupleTypes)> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232199"></a>

## UE::Core::Private::Tuple::TCVTupleElement::Resolve

Source/Runtime/Core/Public/Templates/Tuple.h, строка 480 · prototype

```
void UE::Core::Private::Tuple::TCVTupleElement::Resolve(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232200"></a>

## UE::Core::Private::Tuple::TGetTupleHashHelper::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 491 · function

```
UE_FORCEINLINE_HINT uint32 UE::Core::Private::Tuple::TGetTupleHashHelper::Do(uint32 Hash,const TupleType & Tuple)
```

AST · строки 491–494

```
493 Возвращает TGetTupleHashHelper<ArgToCombine + 1, ArgCount>::Do(HashCombineFast(Hash, GetTypeHashHelper(Tuple.template Get<ArgToCombine>())), Tuple)
```

<a id="sym-1232201"></a>

## UE::Core::Private::Tuple::TGetTupleHashHelper::Do

Source/Runtime/Core/Public/Templates/Tuple.h, строка 501 · function

```
UE_FORCEINLINE_HINT uint32 UE::Core::Private::Tuple::TGetTupleHashHelper::Do(uint32 Hash,const TupleType & Tuple)
```

AST · строки 501–504

```
503 Возвращает Hash
```

<a id="sym-1232202"></a>

## UE::Core::Private::Tuple::TGetElementByIndex::operator ()

Source/Runtime/Core/Public/Templates/Tuple.h, строка 512 · function

```
decltype(((TupleType &&)Tuple).template Get<Index> ()) UE::Core::Private::Tuple::TGetElementByIndex::operator ()(TupleType && Tuple) const
```

AST · строки 512–515

```
514 Возвращает ((TupleType&&)Tuple).template Get<Index>()
```

<a id="sym-1232203"></a>

## UE::Core::Private::Tuple::TGetElementByType::operator ()

Source/Runtime/Core/Public/Templates/Tuple.h, строка 523 · function

```
decltype(((TupleType &&)Tuple).template Get<Type> ()) UE::Core::Private::Tuple::TGetElementByType::operator ()(TupleType && Tuple) const
```

AST · строки 523–526

```
525 Возвращает ((TupleType&&)Tuple).template Get<Type>()
```

<a id="sym-1232204"></a>

## TTuple::TTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 539 · function

```
requires (std::is_constructible_v<Types,ArgTypes &&> &&...)(!std::conjunction_v<std::is_convertible<ArgTypes &&,Types>...>) TTuple::TTuple(ArgTypes &&...Args)
```

AST · строки 539–542

```
540 Инициализирует — : Super(UE::Core::Private::Tuple::ForwardingConstructor, Forward<ArgTypes>(Args)...)
541 Пустое тело функции.
```

<a id="sym-1232205"></a>

## TTuple::TTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 546 · function

```
requires (std::is_constructible_v<Types,OtherTypes &&> &&...) TTuple::TTuple(TTuple<OtherTypes...> && Other)
```

AST · строки 546–549

```
547 Инициализирует — : Super(UE::Core::Private::Tuple::OtherTupleConstructor, MoveTemp(Other))
548 Пустое тело функции.
```

<a id="sym-1232206"></a>

## TTuple::TTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 553 · function

```
requires (std::is_constructible_v<Types,const OtherTypes &> &&...) TTuple::TTuple(const TTuple<OtherTypes...> & Other)
```

AST · строки 553–556

```
554 Инициализирует — : Super(UE::Core::Private::Tuple::OtherTupleConstructor, Other)
555 Пустое тело функции.
```

<a id="sym-1232207"></a>

## TTuple::TTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 558 · prototype

```
TTuple::TTuple()
```

Реализация для этой записи пока не установлена.

<a id="sym-1232208"></a>

## TTuple::TTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 559 · prototype

```
TTuple::TTuple(TTuple &&)
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232209"></a>

## TTuple::TTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 560 · prototype

```
TTuple::TTuple(const TTuple &)
```

Явное объявление · строки 560–560

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232210"></a>

## TTuple::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 561 · prototype

```
TTuple & TTuple::operator =(TTuple &&)
```

Явное объявление · строки 561–561

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232211"></a>

## TTuple::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 562 · prototype

```
TTuple & TTuple::operator =(const TTuple &)
```

Явное объявление · строки 562–562

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232212"></a>

## TTuple::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 566 · function

```
requires (std::is_assignable_v<Types,const OtherTypes &> &&...)TTuple & TTuple::operator =(const TTuple<OtherTypes...> & Other)
```

Границы Ctags · строки 566–570

```
568 Вызывает UE::Core::Private::Tuple::Assign(*this, Other, TMakeIntegerSequence<uint32, sizeof...(Types)>{})
569 Возвращает *this
```

<a id="sym-1232213"></a>

## TTuple::operator =

Source/Runtime/Core/Public/Templates/Tuple.h, строка 574 · function

```
requires (std::is_assignable_v<Types,OtherTypes &&> &&...)TTuple & TTuple::operator =(TTuple<OtherTypes...> && Other)
```

Границы Ctags · строки 574–578

```
576 Вызывает UE::Core::Private::Tuple::Assign(*this, MoveTemp(Other), TMakeIntegerSequence<uint32, sizeof...(OtherTypes)>{})
577 Возвращает *this
```

<a id="sym-1232214"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/Tuple.h, строка 582 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TTuple<Types...> & Tuple)
```

AST · строки 582–585

```
584 Возвращает UE::Core::Private::Tuple::TGetTupleHashHelper<1u, sizeof...(Types)>::Do(GetTypeHash(Tuple.template Get<0>()), Tuple)
```

<a id="sym-1232215"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/Tuple.h, строка 587 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TTuple<> & Tuple)
```

AST · строки 587–590

```
589 Возвращает 0
```

<a id="sym-1232216"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Templates/Tuple.h, строка 595 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TTuple<KeyType,ValueType> & Object,const FTypeLayoutDesc &)
```

AST · строки 595–599

```
597 Вызывает Writer.WriteObject(Object.Key)
598 Вызывает Writer.WriteObject(Object.Value)
```

<a id="sym-1232217"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Templates/Tuple.h, строка 602 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TTuple<KeyType,ValueType> & Object,void * OutDst)
```

AST · строки 602–608

```
604 Объявляет — TTuple<KeyType, ValueType>* DstObject = (TTuple<KeyType, ValueType>*)OutDst;
605 Вызывает Context.UnfreezeObject(Object.Key, &DstObject->Key)
606 Вызывает Context.UnfreezeObject(Object.Value, &DstObject->Value)
607 Возвращает sizeof(Object)
```

<a id="sym-1232218"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Templates/Tuple.h, строка 611 · function

```
uint32 Freeze::IntrinsicAppendHash(const TTuple<KeyType,ValueType> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 611–614

```
613 Возвращает Freeze::AppendHashPair(StaticGetTypeLayoutDesc<KeyType>(), StaticGetTypeLayoutDesc<ValueType>(), LayoutParams, Hasher)
```

<a id="sym-1232219"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Templates/Tuple.h, строка 617 · function

```
uint32 Freeze::IntrinsicGetTargetAlignment(const TTuple<KeyType,ValueType> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 617–622

```
619 Объявляет — const uint32 KeyAlignment = GetTargetAlignment(StaticGetTypeLayoutDesc<KeyType>(), LayoutParams);
620 Объявляет — const uint32 ValueAlignment = GetTargetAlignment(StaticGetTypeLayoutDesc<ValueType>(), LayoutParams);
621 Возвращает FMath::Min(FMath::Max(KeyAlignment, ValueAlignment), LayoutParams.MaxFieldAlignment)
```

<a id="sym-1232220"></a>

## MakeTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 702 · function

```
UE_FORCEINLINE_HINT TTuple<std::decay_t<Types>...> MakeTuple(Types &&...Args)
```

AST · строки 702–705

```
704 Возвращает UE::Core::Private::Tuple::MakeTupleImpl<std::decay_t<Types>...>(Forward<Types>(Args)...)
```

<a id="sym-1232221"></a>

## ForwardAsTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 727 · function

```
UE_FORCEINLINE_HINT TTuple<Types &&...> ForwardAsTuple(Types &&...Args)
```

AST · строки 727–730

```
729 Возвращает UE::Core::Private::Tuple::MakeTupleImpl<Types&&...>(Forward<Types>(Args)...)
```

<a id="sym-1232222"></a>

## TransformTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 755 · function

```
UE_FORCEINLINE_HINT decltype(auto) TransformTuple(TTuple<Types...> && Tuple,FuncType Func)
```

AST · строки 755–758

```
757 Возвращает UE::Core::Private::Tuple::TTransformTuple_Impl<TMakeIntegerSequence<uint32, sizeof...(Types)>>::Do(MoveTemp(Tuple), MoveTemp(Func))
```

<a id="sym-1232223"></a>

## TransformTuple

Source/Runtime/Core/Public/Templates/Tuple.h, строка 761 · function

```
UE_FORCEINLINE_HINT decltype(auto) TransformTuple(const TTuple<Types...> & Tuple,FuncType Func)
```

AST · строки 761–764

```
763 Возвращает UE::Core::Private::Tuple::TTransformTuple_Impl<TMakeIntegerSequence<uint32, sizeof...(Types)>>::Do(Tuple, MoveTemp(Func))
```

<a id="sym-1232224"></a>

## VisitTupleElements

Source/Runtime/Core/Public/Templates/Tuple.h, строка 786 · function

```
UE_FORCEINLINE_HINT void VisitTupleElements(FuncType && Func,FirstTupleType && FirstTuple,TupleTypes &&...Tuples)
```

AST · строки 786–789

```
788 Вызывает UE::Core::Private::Tuple::TVisitTupleElements_Impl<TMakeIntegerSequence<uint32, TTupleArity<std::decay_t<FirstTupleType>>::Value>>::Do(Forward<FuncType>(Func), Forward<FirstTupleType>(FirstTuple), Forward<TupleTypes>(Tuples)...)
```

<a id="sym-1232225"></a>

## Tie

Source/Runtime/Core/Public/Templates/Tuple.h, строка 807 · function

```
UE_FORCEINLINE_HINT TTuple<Types &...> Tie(Types &...Args)
```

AST · строки 807–810

```
809 Возвращает TTuple<Types&...>(Args...)
```

<a id="sym-1232226"></a>

## get

Source/Runtime/Core/Public/Templates/Tuple.h, строка 835 · function

```
requires (TIsTuple_V<std::decay_t<TupleType>>)decltype(auto) get(TupleType && val)
```

AST · строки 835–838

```
837 Возвращает ((TupleType&&)val).template Get<N>()
```

<a id="sym-1232227"></a>

## swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 845 · function

```
void swap(const TTuple<Types &...> & Lhs,const TTuple<Types &...> & Rhs)
```

AST · строки 845–856

```
847 Вызывает VisitTupleElements( [](auto& LhsElement, auto& RhsElement) { using std::swap; swap(LhsElement, RhsElement); }, Lhs, Rhs )
```

<a id="sym-1232228"></a>

## swap::__anone253acbc0302

Source/Runtime/Core/Public/Templates/Tuple.h, строка 849 · function

```
swap::__anone253acbc0302(auto& LhsElement, auto& RhsElement)
```

Лямбда AST · строки 849–852

```
848 Захват лямбды — []
850 Объявляет — using std::swap;
851 Вызывает swap(LhsElement, RhsElement)
```

<a id="sym-1232229"></a>

## swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 858 · function

```
UE_REWRITE void swap(const TTuple<Types &...> & Lhs,TTuple<Types &...> & Rhs)
```

AST · строки 858–861

```
860 Вызывает std::swap(Lhs, AsConst(Rhs))
```

<a id="sym-1232230"></a>

## swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 863 · function

```
UE_REWRITE void swap(TTuple<Types &...> & Lhs,const TTuple<Types &...> & Rhs)
```

AST · строки 863–866

```
865 Вызывает std::swap(AsConst(Lhs), Rhs)
```

<a id="sym-1232231"></a>

## swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 868 · function

```
UE_REWRITE void swap(TTuple<Types &...> & Lhs,TTuple<Types &...> & Rhs)
```

AST · строки 868–871

```
870 Вызывает std::swap(AsConst(Lhs), AsConst(Rhs))
```

<a id="sym-1232232"></a>

## Swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 875 · function

```
void Swap(const TTuple<Types &...> & Lhs,const TTuple<Types &...> & Rhs)
```

AST · строки 875–885

```
877 Вызывает VisitTupleElements( [](auto& LhsElement, auto& RhsElement) { Swap(LhsElement, RhsElement); }, Lhs, Rhs )
```

<a id="sym-1232233"></a>

## Swap::__anone253acbc0402

Source/Runtime/Core/Public/Templates/Tuple.h, строка 879 · function

```
Swap::__anone253acbc0402(auto& LhsElement, auto& RhsElement)
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — []
880 Вызывает Swap(LhsElement, RhsElement)
```

<a id="sym-1232234"></a>

## Swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 887 · function

```
UE_REWRITE void Swap(const TTuple<Types &...> & Lhs,TTuple<Types &...> & Rhs)
```

AST · строки 887–890

```
889 Вызывает Swap(Lhs, AsConst(Rhs))
```

<a id="sym-1232235"></a>

## Swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 892 · function

```
UE_REWRITE void Swap(TTuple<Types &...> & Lhs,const TTuple<Types &...> & Rhs)
```

AST · строки 892–895

```
894 Вызывает Swap(AsConst(Lhs), Rhs)
```

<a id="sym-1232236"></a>

## Swap

Source/Runtime/Core/Public/Templates/Tuple.h, строка 897 · function

```
UE_REWRITE void Swap(TTuple<Types &...> & Lhs,TTuple<Types &...> & Rhs)
```

AST · строки 897–900

```
899 Вызывает Swap(AsConst(Lhs), AsConst(Rhs))
```

<a id="sym-1232237"></a>

## operator <<

Source/Runtime/Core/Public/Templates/Tuple.h, строка 909 · function

```
FArchive & operator <<(FArchive & Ar,TTuple<Types...> & Tuple)
```

Границы Ctags · строки 909–913

```
911 Вызывает TTuple<Types...>::Serialize(Ar, Tuple)
912 Возвращает Ar
```

<a id="sym-1232238"></a>

## operator <<

Source/Runtime/Core/Public/Templates/Tuple.h, строка 916 · function

```
UE_FORCEINLINE_HINT void operator <<(FStructuredArchive::FSlot Slot,TTuple<Types...> & Tuple)
```

AST · строки 916–919

```
918 Вызывает TTuple<Types...>::SerializeStructured(Slot, Tuple)
```

<a id="sym-1232239"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 28 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232240"></a>

## TTypeCompatibleBytes::~TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 29 · prototype

```
TTypeCompatibleBytes::~TTypeCompatibleBytes()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232241"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 32 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes(TTypeCompatibleBytes &&)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232242"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 33 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes(const TTypeCompatibleBytes &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232243"></a>

## TTypeCompatibleBytes::operator =

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 34 · prototype

```
TTypeCompatibleBytes & TTypeCompatibleBytes::operator =(TTypeCompatibleBytes &&)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232244"></a>

## TTypeCompatibleBytes::operator =

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 35 · prototype

```
TTypeCompatibleBytes & TTypeCompatibleBytes::operator =(const TTypeCompatibleBytes &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232245"></a>

## TTypeCompatibleBytes::GetTypedPtr

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 38 · function

```
ElementType * TTypeCompatibleBytes::GetTypedPtr()
```

AST · строки 38–41

```
40 Возвращает (ElementType*)this
```

<a id="sym-1232246"></a>

## TTypeCompatibleBytes::GetTypedPtr

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 42 · function

```
const ElementType * TTypeCompatibleBytes::GetTypedPtr() const
```

AST · строки 42–45

```
44 Возвращает (const ElementType*)this
```

<a id="sym-1232247"></a>

## TTypeCompatibleBytes::GetUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 52 · function

```
ElementType & TTypeCompatibleBytes::GetUnchecked()
```

Границы Ctags · строки 52–55

```
54 Возвращает *(ElementType*)this
```

<a id="sym-1232248"></a>

## TTypeCompatibleBytes::GetUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 56 · function

```
const ElementType & TTypeCompatibleBytes::GetUnchecked() const
```

Границы Ctags · строки 56–59

```
58 Возвращает *(const ElementType*)this
```

<a id="sym-1232249"></a>

## TTypeCompatibleBytes::GetUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 60 · function

```
ElementType && TTypeCompatibleBytes::GetUnchecked()
```

Границы Ctags · строки 60–63

```
62 Возвращает (ElementType&&)*(ElementType*)this
```

<a id="sym-1232250"></a>

## TTypeCompatibleBytes::EmplaceUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 68 · function

```
void TTypeCompatibleBytes::EmplaceUnchecked(ArgTypes &&...Args)
```

AST · строки 68–71

```
70 Операция — new ((void*)GetTypedPtr()) ElementType((ArgTypes&&)Args...)
```

<a id="sym-1232251"></a>

## TTypeCompatibleBytes::DestroyUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 75 · function

```
void TTypeCompatibleBytes::DestroyUnchecked()
```

AST с фрагментами · строки 75–79

```
77 Объявляет — ElementTypeAlias_NatVisHelper* Ptr = (ElementTypeAlias_NatVisHelper*)this;
78 Вызывает Ptr->ElementTypeAlias_NatVisHelper::~ElementTypeAlias_NatVisHelper()
```

<a id="sym-1232252"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 90 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232253"></a>

## TTypeCompatibleBytes::~TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 91 · prototype

```
TTypeCompatibleBytes::~TTypeCompatibleBytes()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232254"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 94 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes(TTypeCompatibleBytes &&)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232255"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 95 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes(const TTypeCompatibleBytes &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232256"></a>

## TTypeCompatibleBytes::operator =

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 96 · prototype

```
TTypeCompatibleBytes & TTypeCompatibleBytes::operator =(TTypeCompatibleBytes &&)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232257"></a>

## TTypeCompatibleBytes::operator =

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 97 · prototype

```
TTypeCompatibleBytes & TTypeCompatibleBytes::operator =(const TTypeCompatibleBytes &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232258"></a>

## TTypeCompatibleBytes::GetUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 104 · function

```
T & TTypeCompatibleBytes::GetUnchecked() const
```

Границы Ctags · строки 104–107

```
106 Возвращает *Ptr
```

<a id="sym-1232259"></a>

## TTypeCompatibleBytes::EmplaceUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 111 · function

```
void TTypeCompatibleBytes::EmplaceUnchecked(T & Ref)
```

AST · строки 111–114

```
113 Записывает в Ptr значение &Ref
```

<a id="sym-1232260"></a>

## TTypeCompatibleBytes::DestroyUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 118 · function

```
void TTypeCompatibleBytes::DestroyUnchecked()
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-1232261"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 131 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232262"></a>

## TTypeCompatibleBytes::~TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 132 · prototype

```
TTypeCompatibleBytes::~TTypeCompatibleBytes()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232263"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 135 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes(TTypeCompatibleBytes &&)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232264"></a>

## TTypeCompatibleBytes::TTypeCompatibleBytes

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 136 · prototype

```
TTypeCompatibleBytes::TTypeCompatibleBytes(const TTypeCompatibleBytes &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232265"></a>

## TTypeCompatibleBytes::operator =

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 137 · prototype

```
TTypeCompatibleBytes & TTypeCompatibleBytes::operator =(TTypeCompatibleBytes &&)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232266"></a>

## TTypeCompatibleBytes::operator =

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 138 · prototype

```
TTypeCompatibleBytes & TTypeCompatibleBytes::operator =(const TTypeCompatibleBytes &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232267"></a>

## TTypeCompatibleBytes::GetUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 145 · function

```
void TTypeCompatibleBytes::GetUnchecked() const
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-1232268"></a>

## TTypeCompatibleBytes::EmplaceUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 151 · function

```
void TTypeCompatibleBytes::EmplaceUnchecked()
```

AST · строки 151–153

```
152 Пустое тело функции.
```

<a id="sym-1232269"></a>

## TTypeCompatibleBytes::DestroyUnchecked

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 157 · function

```
void TTypeCompatibleBytes::DestroyUnchecked()
```

AST · строки 157–159

```
158 Пустое тело функции.
```

<a id="sym-1232270"></a>

## BitCast

Source/Runtime/Core/Public/Templates/TypeCompatibleBytes.h, строка 167 · function

```
ToType BitCast(const FromType & From)
```

AST · строки 167–181

```
174 Ветка препроцессора — #if !defined(__clang_analyzer__) && PLATFORM_COMPILER_SUPPORTS_BUILTIN_BITCAST // can consider replacing with __has_builtin(__builtin_bit_cast) once there's no special cases
175   Возвращает __builtin_bit_cast(ToType, From)
176   Ветка препроцессора — #else
177     Объявляет — TTypeCompatibleBytes<ToType> Result;
178     Вызывает memcpy(&Result, &From, sizeof(ToType))
179     Возвращает *Result.GetTypedPtr()
```

<a id="sym-1232271"></a>

## UE::Private::MurmurFinalize32

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 17 · function

```
uint32 UE::Private::MurmurFinalize32(uint32 Hash)
```

AST · строки 17–25

```
19 Обновляет Hash операцией ^= с Hash >> 16
20 Обновляет Hash операцией *= с 0x85ebca6b
21 Обновляет Hash операцией ^= с Hash >> 13
22 Обновляет Hash операцией *= с 0xc2b2ae35
23 Обновляет Hash операцией ^= с Hash >> 16
24 Возвращает Hash
```

<a id="sym-1232272"></a>

## UE::Private::MurmurFinalize64

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 27 · function

```
uint64 UE::Private::MurmurFinalize64(uint64 Hash)
```

AST · строки 27–35

```
29 Обновляет Hash операцией ^= с Hash >> 33
30 Обновляет Hash операцией *= с 0xff51afd7ed558ccdull
31 Обновляет Hash операцией ^= с Hash >> 33
32 Обновляет Hash операцией *= с 0xc4ceb9fe1a85ec53ull
33 Обновляет Hash операцией ^= с Hash >> 33
34 Возвращает Hash
```

<a id="sym-1232273"></a>

## UE::Private::GetTypeHash64

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 37 · function

```
uint32 UE::Private::GetTypeHash64(uint64 Value)
```

AST · строки 37–40

```
39 Возвращает (uint32)Value + ((uint32)(Value >> 32) * 23)
```

<a id="sym-1232274"></a>

## HashCombine

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 51 · function

```
uint32 HashCombine(uint32 A,uint32 C)
```

AST · строки 51–67

```
53 Объявляет — uint32 B = 0x9e3779b9;
54 Обновляет A операцией += с B
56 Обновляет A операцией -= с B
56 Обновляет A операцией -= с C
56 Обновляет A операцией ^= с (C>>13)
57 Обновляет B операцией -= с C
57 Обновляет B операцией -= с A
57 Обновляет B операцией ^= с (A<<8)
58 Обновляет C операцией -= с A
58 Обновляет C операцией -= с B
58 Обновляет C операцией ^= с (B>>13)
59 Обновляет A операцией -= с B
59 Обновляет A операцией -= с C
59 Обновляет A операцией ^= с (C>>12)
60 Обновляет B операцией -= с C
60 Обновляет B операцией -= с A
60 Обновляет B операцией ^= с (A<<16)
61 Обновляет C операцией -= с A
61 Обновляет C операцией -= с B
61 Обновляет C операцией ^= с (B>>5)
62 Обновляет A операцией -= с B
62 Обновляет A операцией -= с C
62 Обновляет A операцией ^= с (C>>3)
63 Обновляет B операцией -= с C
63 Обновляет B операцией -= с A
63 Обновляет B операцией ^= с (A<<10)
64 Обновляет C операцией -= с A
64 Обновляет C операцией -= с B
64 Обновляет C операцией ^= с (B>>15)
66 Возвращает C
```

<a id="sym-1232275"></a>

## HashCombine

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 72 · function

```
uint32 HashCombine(uint32 A,Types...Vals)
```

AST · строки 72–79

```
74 Если (sizeof...(Types) > 0)
76   Записывает в A значение HashCombine(A, HashCombine((uint32)Vals...))
78 Возвращает A
```

<a id="sym-1232276"></a>

## HashCombineFast

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 89 · function

```
uint32 HashCombineFast(uint32 A,uint32 B)
```

AST · строки 89–92

```
91 Возвращает A ^ (B + 0x9e3779b9 + (A << 6) + (A >> 2))
```

<a id="sym-1232277"></a>

## HashCombineFast

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 97 · function

```
uint32 HashCombineFast(uint32 A,Types...Vals)
```

AST · строки 97–104

```
99 Если (sizeof...(Types) > 0)
101   Записывает в A значение HashCombineFast(A, HashCombineFast((uint32)Vals...))
103 Возвращает A
```

<a id="sym-1232278"></a>

## PointerHash

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 106 · function

```
uint32 PointerHash(const void * Key)
```

AST · строки 106–110

```
108 Объявляет — const UPTRINT PtrInt = reinterpret_cast<UPTRINT>(Key);
109 Возвращает UE::Private::GetTypeHash64(UE::Private::MurmurFinalize64(PtrInt))
```

<a id="sym-1232279"></a>

## PointerHash

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 112 · function

```
uint32 PointerHash(const void * Key,uint32 C)
```

AST · строки 112–116

```
115 Возвращает HashCombineFast(PointerHash(Key), C)
```

<a id="sym-1232280"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 131 · function

```
uint32 GetTypeHash(ScalarType Value)
```

AST · строки 131–187

```
133 Если (std::is_integral_v<ScalarType>)
135   Если (sizeof(ScalarType) <= 4)
137     Возвращает Value
139   Иначе
139     Если (sizeof(ScalarType) == 8)
141       Возвращает UE::Private::GetTypeHash64(Value)
143     Иначе
143       Если (sizeof(ScalarType) == 16)
145         Объявляет — const uint64 Low = (uint64)Value;
146         Объявляет — const uint64 High = (uint64)(Value >> 64);
147         Возвращает GetTypeHash(Low) ^ GetTypeHash(High)
149       Иначе
151         Операция — static_assert(sizeof(ScalarType) == 0, "Unsupported integral type");
152         Возвращает 0
155 Иначе
155   Если (std::is_floating_point_v<ScalarType>)
157     Если (std::is_same_v<ScalarType, float>)
159       Возвращает *(uint32*)&Value
161     Иначе
161       Если (std::is_same_v<ScalarType, double>)
163         Возвращает GetTypeHash(*(uint64*)&Value)
165       Иначе
167         Операция — static_assert(sizeof(ScalarType) == 0, "Unsupported floating point type");
168         Возвращает 0
171   Иначе
171     Если (std::is_enum_v<ScalarType>)
173       Возвращает GetTypeHash((__underlying_type(ScalarType))Value)
175     Иначе
175       Если (std::is_pointer_v<ScalarType>)
180         Возвращает PointerHash(Value)
182       Иначе
184         Операция — static_assert(sizeof(ScalarType) == 0, "Unsupported scalar type");
185         Возвращает 0
```

<a id="sym-1232281"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 195 · function

```
uint32 GetTypeHash(T (& Array)[N])
```

Возвращает результат PointerHash с аргументами Array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает PointerHash(Array)
```

<a id="sym-1232282"></a>

## GetArrayHash

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 201 · function

```
uint32 GetArrayHash(const T * Ptr,uint64 Size,uint32 PreviousHash=0)
```

AST · строки 201–212

```
203 Объявляет — uint32 Result = PreviousHash;
204 Цикл с условием — while (Size)
206   Записывает в Result значение HashCombineFast(Result, GetTypeHash(*Ptr))
207   Операция — ++Ptr
208   Операция — --Size
211 Возвращает Result
```

<a id="sym-1232283"></a>

## GetTypeHashHelper

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 216 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHashHelper(const T & V)
```

AST · строки 216–216

```
216 Возвращает static_cast<uint32>(GetTypeHash(V))
```

<a id="sym-1232284"></a>

## DispatchAppendHash

Source/Runtime/Core/Public/Templates/TypeHash.h, строка 220 · function

```
void DispatchAppendHash(BuilderType & Builder,const ArgType & Arg)
```

Передаёт управление AppendHash с аргументами Builder, Arg. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает AppendHash(Builder, Arg)
```

<a id="sym-1232285"></a>

## TUniqueObj::TUniqueObj

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 17 · function

```
TUniqueObj::TUniqueObj(const TUniqueObj & other)
```

AST · строки 17–20

```
18 Инициализирует — : Obj(MakeUnique<T>(*other))
19 Пустое тело функции.
```

<a id="sym-1232286"></a>

## TUniqueObj::TUniqueObj

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 24 · function

```
TUniqueObj::TUniqueObj(TUniqueObj && other)
```

AST · строки 24–27

```
25 Инициализирует — : Obj(MakeUnique<T>(MoveTemp(*other)))
26 Пустое тело функции.
```

<a id="sym-1232287"></a>

## TUniqueObj::TUniqueObj

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 30 · function

```
TUniqueObj::TUniqueObj(Args &&...args)
```

AST · строки 30–33

```
31 Инициализирует — : Obj(MakeUnique<T>(Forward<Args>(args)...))
32 Пустое тело функции.
```

<a id="sym-1232288"></a>

## TUniqueObj::operator =

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 36 · prototype

```
TUniqueObj & TUniqueObj::operator =(const TUniqueObj &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232289"></a>

## TUniqueObj::operator =

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 39 · function

```
TUniqueObj & TUniqueObj::operator =(TUniqueObj && other)
```

Границы Ctags · строки 39–43

```
41 Вызывает Swap(Obj, other.Obj)
42 Возвращает *this
```

<a id="sym-1232290"></a>

## TUniqueObj::operator =

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 46 · function

```
TUniqueObj & TUniqueObj::operator =(Arg && other)
```

Границы Ctags · строки 46–50

```
48 Записывает в *Obj значение Forward<Arg>(other)
49 Возвращает *this
```

<a id="sym-1232291"></a>

## TUniqueObj::Get

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 52 · function

```
T & TUniqueObj::Get()
```

Границы Ctags · строки 52–52

```
52 Возвращает *Obj
```

<a id="sym-1232292"></a>

## TUniqueObj::Get

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 53 · function

```
const T & TUniqueObj::Get() const
```

Границы Ctags · строки 53–53

```
53 Возвращает *Obj
```

<a id="sym-1232293"></a>

## TUniqueObj::operator ->

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 55 · function

```
T * TUniqueObj::operator ->()
```

Возвращает результат Obj.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает Obj.Get()
```

<a id="sym-1232294"></a>

## TUniqueObj::operator ->

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 56 · function

```
const T * TUniqueObj::operator ->() const
```

Возвращает результат Obj.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает Obj.Get()
```

<a id="sym-1232295"></a>

## TUniqueObj::operator *

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 58 · function

```
T & TUniqueObj::operator *()
```

Границы Ctags · строки 58–58

```
58 Возвращает *Obj
```

<a id="sym-1232296"></a>

## TUniqueObj::operator *

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 59 · function

```
const T & TUniqueObj::operator *() const
```

Границы Ctags · строки 59–59

```
59 Возвращает *Obj
```

<a id="sym-1232297"></a>

## TUniqueObj::Serialize

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 61 · function

```
void TUniqueObj::Serialize(FArchive & Ar)
```

AST · строки 61–64

```
63 Операция — Ar << *Obj
```

<a id="sym-1232298"></a>

## operator <<

Source/Runtime/Core/Public/Templates/UniqueObj.h, строка 71 · function

```
FArchive & operator <<(FArchive & Ar,TUniqueObj<T> & P)
```

Границы Ctags · строки 71–75

```
73 Вызывает P.Serialize(Ar)
74 Возвращает Ar
```

<a id="sym-1232299"></a>

## TDefaultDelete::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 32 · prototype

```
TDefaultDelete::DECLARE_INLINE_TYPE_LAYOUT(TDefaultDelete,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1232300"></a>

## TDefaultDelete::TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 34 · prototype

```
TDefaultDelete::TDefaultDelete()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232301"></a>

## TDefaultDelete::TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 35 · prototype

```
TDefaultDelete::TDefaultDelete(const TDefaultDelete &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232302"></a>

## TDefaultDelete::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 36 · prototype

```
TDefaultDelete & TDefaultDelete::operator =(const TDefaultDelete &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232303"></a>

## TDefaultDelete::~TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 37 · prototype

```
TDefaultDelete::~TDefaultDelete()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232304"></a>

## TDefaultDelete::TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 40 · function

```
TDefaultDelete::TDefaultDelete(const TDefaultDelete<U> &)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1232305"></a>

## TDefaultDelete::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 45 · function

```
TDefaultDelete & TDefaultDelete::operator =(const TDefaultDelete<U> &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–48

```
47 Возвращает *this
```

<a id="sym-1232306"></a>

## TDefaultDelete::operator ()

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 50 · function

```
void TDefaultDelete::operator ()(T * Ptr) const
```

AST · строки 50–64

```
63 Операция — delete Ptr
```

<a id="sym-1232307"></a>

## TDefaultDelete::TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 70 · prototype

```
TDefaultDelete::TDefaultDelete()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232308"></a>

## TDefaultDelete::TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 71 · prototype

```
TDefaultDelete::TDefaultDelete(const TDefaultDelete &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232309"></a>

## TDefaultDelete::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 72 · prototype

```
TDefaultDelete & TDefaultDelete::operator =(const TDefaultDelete &)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1232310"></a>

## TDefaultDelete::~TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 73 · prototype

```
TDefaultDelete::~TDefaultDelete()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232311"></a>

## TDefaultDelete::TDefaultDelete

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 77 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> TDefaultDelete::TDefaultDelete(const TDefaultDelete<U[]> &)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1232312"></a>

## TDefaultDelete::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 83 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> TDefaultDelete & TDefaultDelete::operator =(const TDefaultDelete<U[]> &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 83–86

```
85 Возвращает *this
```

<a id="sym-1232313"></a>

## TDefaultDelete::operator ()

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 90 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> void TDefaultDelete::operator ()(U * Ptr) const
```

AST · строки 90–93

```
92 Операция — delete [] Ptr
```

<a id="sym-1232314"></a>

## TUniquePtr::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 99 · prototype

```
TUniquePtr::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(TUniquePtr,NonVirtual,Deleter)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1232315"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 108 · prototype

```
TUniquePtr::TUniquePtr(const TUniquePtr &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232316"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 109 · prototype

```
TUniquePtr & TUniquePtr::operator =(const TUniquePtr &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232317"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 114 · function

```
TUniquePtr::TUniquePtr()
```

AST · строки 114–118

```
115 Инициализирует — : Deleter() , Ptr (nullptr)
117 Пустое тело функции.
```

<a id="sym-1232318"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 126 · function

```
TUniquePtr::TUniquePtr(U * InPtr)
```

AST · строки 126–130

```
127 Инициализирует — : Deleter() , Ptr (InPtr)
129 Пустое тело функции.
```

<a id="sym-1232319"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 138 · function

```
TUniquePtr::TUniquePtr(U * InPtr,Deleter && InDeleter)
```

AST · строки 138–142

```
139 Инициализирует — : Deleter(MoveTemp(InDeleter)) , Ptr (InPtr)
141 Пустое тело функции.
```

<a id="sym-1232320"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 150 · function

```
TUniquePtr::TUniquePtr(U * InPtr,const Deleter & InDeleter)
```

AST · строки 150–154

```
151 Инициализирует — : Deleter(InDeleter) , Ptr (InPtr)
153 Пустое тело функции.
```

<a id="sym-1232321"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 159 · function

```
TUniquePtr::TUniquePtr(TYPE_OF_NULLPTR)
```

AST · строки 159–163

```
160 Инициализирует — : Deleter() , Ptr (nullptr)
162 Пустое тело функции.
```

<a id="sym-1232322"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 168 · function

```
TUniquePtr::TUniquePtr(TUniquePtr && Other)
```

AST · строки 168–173

```
169 Инициализирует — : Deleter(MoveTemp(Other.GetDeleter())) , Ptr (Other.Ptr)
172 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1232323"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 180 · function

```
requires (!UE::CArray<OtherT>) TUniquePtr::TUniquePtr(TUniquePtr<OtherT,OtherDeleter> && Other)
```

AST · строки 180–185

```
181 Инициализирует — : Deleter(MoveTemp(Other.GetDeleter())) , Ptr (Other.Ptr)
184 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1232324"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 190 · function

```
TUniquePtr & TUniquePtr::operator =(TUniquePtr && Other)
```

Границы Ctags · строки 190–204

```
192 Если (this != &Other)
195   Объявляет — T* OldPtr = Ptr;
196   Записывает в Ptr значение Other.Ptr
197   Записывает в Other.Ptr значение nullptr
198   Вызывает GetDeleter()(OldPtr)
201 Записывает в GetDeleter() значение MoveTemp(Other.GetDeleter())
203 Возвращает *this
```

<a id="sym-1232325"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 211 · function

```
requires (!UE::CArray<OtherT>)TUniquePtr & TUniquePtr::operator =(TUniquePtr<OtherT,OtherDeleter> && Other)
```

Границы Ctags · строки 211–222

```
214 Объявляет — T* OldPtr = Ptr;
215 Записывает в Ptr значение Other.Ptr
216 Записывает в Other.Ptr значение nullptr
217 Вызывает GetDeleter()(OldPtr)
219 Записывает в GetDeleter() значение MoveTemp(Other.GetDeleter())
221 Возвращает *this
```

<a id="sym-1232326"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 227 · function

```
TUniquePtr & TUniquePtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 227–235

```
230 Объявляет — T* OldPtr = Ptr;
231 Записывает в Ptr значение nullptr
232 Вызывает GetDeleter()(OldPtr)
234 Возвращает *this
```

<a id="sym-1232327"></a>

## TUniquePtr::~TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 240 · function

```
UE_FORCEINLINE_HINT TUniquePtr::~TUniquePtr()
```

AST · строки 240–243

```
242 Вызывает GetDeleter()(Ptr)
```

<a id="sym-1232328"></a>

## TUniquePtr::IsValid

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 250 · function

```
bool TUniquePtr::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 250–253

```
252 Возвращает Ptr != nullptr
```

<a id="sym-1232329"></a>

## TUniquePtr::operator bool

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 260 · function

```
UE_FORCEINLINE_HINT TUniquePtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–263

```
262 Возвращает IsValid()
```

<a id="sym-1232330"></a>

## TUniquePtr::operator ->

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 270 · function

```
UE_FORCEINLINE_HINT T * TUniquePtr::operator ->() const
```

AST · строки 270–273

```
272 Возвращает Ptr
```

<a id="sym-1232331"></a>

## TUniquePtr::operator *

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 280 · function

```
UE_FORCEINLINE_HINT std::add_lvalue_reference_t<T> TUniquePtr::operator *() const
```

Границы Ctags · строки 280–281

```
281 Операция — *(T*)nullptr
```

<a id="sym-1232332"></a>

## TUniquePtr::Get

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 291 · function

```
UE_FORCEINLINE_HINT T * TUniquePtr::Get() const
```

AST · строки 291–294

```
293 Возвращает Ptr
```

<a id="sym-1232333"></a>

## TUniquePtr::Release

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 301 · function

```
T * TUniquePtr::Release()
```

AST · строки 301–306

```
303 Объявляет — T* Result = Ptr;
304 Записывает в Ptr значение nullptr
305 Возвращает Result
```

<a id="sym-1232334"></a>

## TUniquePtr::Reset

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 313 · function

```
void TUniquePtr::Reset(T * InPtr=nullptr)
```

AST · строки 313–322

```
315 Если (Ptr != InPtr)
318   Объявляет — T* OldPtr = Ptr;
319   Записывает в Ptr значение InPtr
320   Вызывает GetDeleter()(OldPtr)
```

<a id="sym-1232335"></a>

## TUniquePtr::GetDeleter

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 329 · function

```
UE_FORCEINLINE_HINT Deleter & TUniquePtr::GetDeleter()
```

Границы Ctags · строки 329–332

```
331 Возвращает static_cast<Deleter&>(*this)
```

<a id="sym-1232336"></a>

## TUniquePtr::GetDeleter

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 339 · function

```
UE_FORCEINLINE_HINT const Deleter & TUniquePtr::GetDeleter() const
```

Границы Ctags · строки 339–342

```
341 Возвращает static_cast<const Deleter&>(*this)
```

<a id="sym-1232337"></a>

## TUniquePtr::LAYOUT_FIELD

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 346 · prototype

```
TUniquePtr::LAYOUT_FIELD(PtrType,Ptr)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1232338"></a>

## TUniquePtr::operator ==

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 358 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator ==(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 358–361

```
360 Возвращает Get() == Rhs.Get()
```

<a id="sym-1232339"></a>

## TUniquePtr::operator <

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 372 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator <(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 372–375

```
374 Возвращает Get() < Rhs.Get()
```

<a id="sym-1232340"></a>

## TUniquePtr::operator >

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 386 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator >(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 386–389

```
388 Возвращает Get() > Rhs.Get()
```

<a id="sym-1232341"></a>

## TUniquePtr::operator <=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 400 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator <=(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 400–403

```
402 Возвращает Get() <= Rhs.Get()
```

<a id="sym-1232342"></a>

## TUniquePtr::operator >=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 414 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator >=(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 414–417

```
416 Возвращает Get() >= Rhs.Get()
```

<a id="sym-1232343"></a>

## TUniquePtr::operator ==

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 426 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator ==(TYPE_OF_NULLPTR) const
```

AST · строки 426–429

```
428 Возвращает !IsValid()
```

<a id="sym-1232344"></a>

## TUniquePtr::operator !=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 441 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator !=(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 441–444

```
443 Возвращает Get() != Rhs.Get()
```

<a id="sym-1232345"></a>

## TUniquePtr::operator !=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 453 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator !=(TYPE_OF_NULLPTR) const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает IsValid()
```

<a id="sym-1232346"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 459 · function

```
uint32 GetTypeHash(const TUniquePtr & UniquePtr)
```

AST · строки 459–462

```
461 Возвращает GetTypeHash(UniquePtr.Get())
```

<a id="sym-1232347"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 475 · prototype

```
TUniquePtr::TUniquePtr(const TUniquePtr &)
```

Явное объявление · строки 475–475

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232348"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 476 · prototype

```
TUniquePtr & TUniquePtr::operator =(const TUniquePtr &)
```

Явное объявление · строки 476–476

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232349"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 481 · function

```
TUniquePtr::TUniquePtr()
```

AST · строки 481–485

```
482 Инициализирует — : Deleter() , Ptr (nullptr)
484 Пустое тело функции.
```

<a id="sym-1232350"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 494 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> TUniquePtr::TUniquePtr(U * InPtr)
```

AST · строки 494–498

```
495 Инициализирует — : Deleter() , Ptr (InPtr)
497 Пустое тело функции.
```

<a id="sym-1232351"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 507 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> TUniquePtr::TUniquePtr(U * InPtr,Deleter && InDeleter)
```

AST · строки 507–511

```
508 Инициализирует — : Deleter(MoveTemp(InDeleter)) , Ptr (InPtr)
510 Пустое тело функции.
```

<a id="sym-1232352"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 520 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> TUniquePtr::TUniquePtr(U * InPtr,const Deleter & InDeleter)
```

AST · строки 520–524

```
521 Инициализирует — : Deleter(InDeleter) , Ptr (InPtr)
523 Пустое тело функции.
```

<a id="sym-1232353"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 529 · function

```
TUniquePtr::TUniquePtr(TYPE_OF_NULLPTR)
```

AST · строки 529–533

```
530 Инициализирует — : Deleter() , Ptr (nullptr)
532 Пустое тело функции.
```

<a id="sym-1232354"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 538 · function

```
TUniquePtr::TUniquePtr(TUniquePtr && Other)
```

AST · строки 538–543

```
539 Инициализирует — : Deleter(MoveTemp(Other.GetDeleter())) , Ptr (Other.Ptr)
542 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1232355"></a>

## TUniquePtr::TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 550 · function

```
requires UE::CConvertibleTo<OtherT (*)[],T (*)[]> TUniquePtr::TUniquePtr(TUniquePtr<OtherT[],OtherDeleter> && Other)
```

AST · строки 550–555

```
551 Инициализирует — : Deleter(MoveTemp(Other.GetDeleter())) , Ptr (Other.Ptr)
554 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1232356"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 560 · function

```
TUniquePtr & TUniquePtr::operator =(TUniquePtr && Other)
```

Границы Ctags · строки 560–574

```
562 Если (this != &Other)
565   Объявляет — T* OldPtr = Ptr;
566   Записывает в Ptr значение Other.Ptr
567   Записывает в Other.Ptr значение nullptr
568   Вызывает GetDeleter()(OldPtr)
571 Записывает в GetDeleter() значение MoveTemp(Other.GetDeleter())
573 Возвращает *this
```

<a id="sym-1232357"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 581 · function

```
requires UE::CConvertibleTo<OtherT (*)[],T (*)[]> TUniquePtr & TUniquePtr::operator =(TUniquePtr<OtherT[],OtherDeleter> && Other)
```

Границы Ctags · строки 581–592

```
584 Объявляет — T* OldPtr = Ptr;
585 Записывает в Ptr значение Other.Ptr
586 Записывает в Other.Ptr значение nullptr
587 Вызывает GetDeleter()(OldPtr)
589 Записывает в GetDeleter() значение MoveTemp(Other.GetDeleter())
591 Возвращает *this
```

<a id="sym-1232358"></a>

## TUniquePtr::operator =

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 597 · function

```
TUniquePtr & TUniquePtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 597–605

```
600 Объявляет — T* OldPtr = Ptr;
601 Записывает в Ptr значение nullptr
602 Вызывает GetDeleter()(OldPtr)
604 Возвращает *this
```

<a id="sym-1232359"></a>

## TUniquePtr::~TUniquePtr

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 610 · function

```
UE_FORCEINLINE_HINT TUniquePtr::~TUniquePtr()
```

AST · строки 610–613

```
612 Вызывает GetDeleter()(Ptr)
```

<a id="sym-1232360"></a>

## TUniquePtr::IsValid

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 620 · function

```
bool TUniquePtr::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 620–623

```
622 Возвращает Ptr != nullptr
```

<a id="sym-1232361"></a>

## TUniquePtr::operator bool

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 630 · function

```
UE_FORCEINLINE_HINT TUniquePtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 630–633

```
632 Возвращает IsValid()
```

<a id="sym-1232362"></a>

## TUniquePtr::operator []

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 640 · function

```
UE_FORCEINLINE_HINT T & TUniquePtr::operator [](SIZE_T Index) const
```

Возвращает результат индексирования Ptr значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptr.

Границы Ctags · строки 640–643

```
642 Возвращает Ptr[Index]
```

<a id="sym-1232363"></a>

## TUniquePtr::Get

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 650 · function

```
UE_FORCEINLINE_HINT T * TUniquePtr::Get() const
```

AST · строки 650–653

```
652 Возвращает Ptr
```

<a id="sym-1232364"></a>

## TUniquePtr::Release

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 660 · function

```
T * TUniquePtr::Release()
```

AST · строки 660–665

```
662 Объявляет — T* Result = Ptr;
663 Записывает в Ptr значение nullptr
664 Возвращает Result
```

<a id="sym-1232365"></a>

## TUniquePtr::Reset

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 674 · function

```
requires UE::CConvertibleTo<U (*)[],T (*)[]> void TUniquePtr::Reset(U * InPtr)
```

AST · строки 674–680

```
677 Объявляет — T* OldPtr = Ptr;
678 Записывает в Ptr значение InPtr
679 Вызывает GetDeleter()(OldPtr)
```

<a id="sym-1232366"></a>

## TUniquePtr::Reset

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 682 · function

```
void TUniquePtr::Reset(TYPE_OF_NULLPTR InPtr=nullptr)
```

AST · строки 682–688

```
685 Объявляет — T* OldPtr = Ptr;
686 Записывает в Ptr значение InPtr
687 Вызывает GetDeleter()(OldPtr)
```

<a id="sym-1232367"></a>

## TUniquePtr::GetDeleter

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 695 · function

```
UE_FORCEINLINE_HINT Deleter & TUniquePtr::GetDeleter()
```

Границы Ctags · строки 695–698

```
697 Возвращает static_cast<Deleter&>(*this)
```

<a id="sym-1232368"></a>

## TUniquePtr::GetDeleter

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 705 · function

```
UE_FORCEINLINE_HINT const Deleter & TUniquePtr::GetDeleter() const
```

Границы Ctags · строки 705–708

```
707 Возвращает static_cast<const Deleter&>(*this)
```

<a id="sym-1232369"></a>

## TUniquePtr::operator ==

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 723 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator ==(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 723–726

```
725 Возвращает Get() == Rhs.Get()
```

<a id="sym-1232370"></a>

## TUniquePtr::operator <

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 737 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator <(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 737–740

```
739 Возвращает Get() < Rhs.Get()
```

<a id="sym-1232371"></a>

## TUniquePtr::operator >

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 751 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator >(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 751–754

```
753 Возвращает Get() > Rhs.Get()
```

<a id="sym-1232372"></a>

## TUniquePtr::operator <=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 765 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator <=(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 765–768

```
767 Возвращает Get() <= Rhs.Get()
```

<a id="sym-1232373"></a>

## TUniquePtr::operator >=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 779 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator >=(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 779–782

```
781 Возвращает Get() >= Rhs.Get()
```

<a id="sym-1232374"></a>

## TUniquePtr::operator ==

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 791 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator ==(TYPE_OF_NULLPTR) const
```

AST · строки 791–794

```
793 Возвращает !IsValid()
```

<a id="sym-1232375"></a>

## TUniquePtr::operator !=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 806 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator !=(const TUniquePtr<RhsT> & Rhs) const
```

AST · строки 806–809

```
808 Возвращает Get() != Rhs.Get()
```

<a id="sym-1232376"></a>

## TUniquePtr::operator !=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 818 · function

```
UE_FORCEINLINE_HINT bool TUniquePtr::operator !=(TYPE_OF_NULLPTR) const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает IsValid()
```

<a id="sym-1232377"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 824 · function

```
uint32 GetTypeHash(const TUniquePtr & UniquePtr)
```

AST · строки 824–827

```
826 Возвращает GetTypeHash(UniquePtr.Get())
```

<a id="sym-1232378"></a>

## operator ==

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 832 · function

```
UE_FORCEINLINE_HINT bool operator ==(TYPE_OF_NULLPTR,const TUniquePtr<T> & Rhs)
```

AST · строки 832–835

```
834 Возвращает !Rhs.IsValid()
```

<a id="sym-1232379"></a>

## operator !=

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 838 · function

```
UE_FORCEINLINE_HINT bool operator !=(TYPE_OF_NULLPTR,const TUniquePtr<T> & Rhs)
```

Возвращает результат Rhs.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–841

```
840 Возвращает Rhs.IsValid()
```

<a id="sym-1232380"></a>

## MakeUnique

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 868 · function

```
requires (!UE::CArray<T>)UE_FORCEINLINE_HINT TUniquePtr<T> MakeUnique(ArgTypes &&...Args)
```

AST · строки 868–871

```
870 Возвращает TUniquePtr<T>(new T(Forward<ArgTypes>(Args)...))
```

<a id="sym-1232381"></a>

## MakeUniqueForOverwrite

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 883 · function

```
requires (!UE::CArray<T>)UE_FORCEINLINE_HINT TUniquePtr<T> MakeUniqueForOverwrite()
```

AST · строки 883–886

```
885 Возвращает TUniquePtr<T>(new T)
```

<a id="sym-1232382"></a>

## MakeUnique

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 897 · function

```
TUniquePtr<T> MakeUnique(SIZE_T Size)
```

AST · строки 897–901

```
899 Операция — using ElementType = std::remove_extent_t<T>;
900 Возвращает TUniquePtr<T>(new ElementType[Size]())
```

<a id="sym-1232383"></a>

## MakeUniqueForOverwrite

Source/Runtime/Core/Public/Templates/UniquePtr.h, строка 912 · function

```
TUniquePtr<T> MakeUniqueForOverwrite(SIZE_T Size)
```

AST · строки 912–916

```
914 Операция — using ElementType = std::remove_extent_t<T>;
915 Возвращает TUniquePtr<T>(new ElementType[Size])
```

<a id="sym-1232384"></a>

## Move

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 24 · function

```
void Move(T & A,typename TMoveSupportTraits<T>::Copy B)
```

AST · строки 24–31

```
27 Вызывает A.~T()
30 Операция — ::new((void*)&A) T(B)
```

<a id="sym-1232385"></a>

## Move

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 35 · function

```
void Move(T & A,typename TMoveSupportTraits<T>::Move B)
```

AST · строки 35–42

```
38 Вызывает A.~T()
41 Операция — ::new((void*)&A) T(MoveTemp(B))
```

<a id="sym-1232386"></a>

## UE::Core::Private::GetDataImpl

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 47 · function

```
decltype(Container.GetData ()) UE::Core::Private::GetDataImpl(T && Container)
```

Возвращает результат Container.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Container.GetData()
```

<a id="sym-1232387"></a>

## UE::Core::Private::GetDataImpl

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 56 · function

```
auto UE::Core::Private::GetDataImpl(T && Container)
```

AST · строки 56–59

```
58 Возвращает +Container
```

<a id="sym-1232388"></a>

## UE::Core::Private::GetNumImpl

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 62 · function

```
decltype(Container.Num ()) UE::Core::Private::GetNumImpl(const T & Container)
```

Возвращает результат Container.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Container.Num()
```

<a id="sym-1232389"></a>

## UE::Core::Private::GetNumImpl

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 71 · function

```
SIZE_T UE::Core::Private::GetNumImpl(const T & Container)
```

AST · строки 71–74

```
73 Возвращает sizeof(Container) / sizeof(*Container)
```

<a id="sym-1232390"></a>

## GetData

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 84 · function

```
decltype(UE::Core::Private::GetDataImpl ((T &&)Container)) GetData(T && Container)
```

AST · строки 84–87

```
86 Возвращает UE::Core::Private::GetDataImpl((T&&)Container)
```

<a id="sym-1232391"></a>

## GetData

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 90 · function

```
const T * GetData(std::initializer_list<T> List)
```

Возвращает результат List.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает List.begin()
```

<a id="sym-1232392"></a>

## GetDataHelper

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 100 · function

```
decltype(GetData ((T &&)Arg)) GetDataHelper(T && Arg)
```

AST · строки 100–103

```
102 Возвращает GetData((T&&)Arg)
```

<a id="sym-1232393"></a>

## GetNum

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 112 · function

```
decltype(UE::Core::Private::GetNumImpl (Container)) GetNum(const T & Container)
```

Возвращает результат UE::Core::Private::GetNumImpl с аргументами Container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает UE::Core::Private::GetNumImpl(Container)
```

<a id="sym-1232394"></a>

## GetNum

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 124 · function

```
int32 GetNum(std::initializer_list<T> List)
```

AST · строки 124–127

```
126 Возвращает static_cast<int32>(List.size())
```

<a id="sym-1232395"></a>

## AsConst

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 133 · function

```
UE_FORCEINLINE_HINT const T & AsConst(T & Ref)
```

Границы Ctags · строки 133–136

```
135 Возвращает Ref
```

<a id="sym-1232396"></a>

## AsConst

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 142 · prototype

```
void AsConst(const T && Ref)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232397"></a>

## __anon9697ba950102

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 150 · function

```
__anon9697ba950102
```

Тело лямбды · строки 150–152

```
151 Возвращает Array
```

<a id="sym-1232398"></a>

## AsConst

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 149 · function

```
UE_FORCEINLINE_HINT const T (&)[N]{}bool IntFitsIn (InType In) AsConst(T (& Array)[N])
```

Границы Ctags · строки 149–172

```
158 Операция — static_assert(std::is_integral_v<InType> && std::is_integral_v<OutType>, "Only integers supported");
160 Объявляет — OutType Out = static_cast<OutType>(In);
161 Объявляет — bool bRoundtrips = In == static_cast<InType>(Out);
164 Если ((static_cast<InType>(-1) < InType{}) != (static_cast<OutType>(-1) < OutType{}))
166   Возвращает bRoundtrips && (In < InType{} == Out < OutType{})
168 Иначе
170   Возвращает bRoundtrips
```

<a id="sym-1232399"></a>

## IntCastChecked

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 176 · function

```
OutType IntCastChecked(InType In)
```

AST с фрагментами · строки 176–187

```
178 Если (std::is_signed_v<InType>)
180   Вызывает checkf(IntFitsIn<OutType>(In), TEXT("Loss of data caused by narrowing conversion, In = %" INT64_FMT), (int64)In)
182 Иначе
184   Вызывает checkf(IntFitsIn<OutType>(In), TEXT("Loss of data caused by narrowing conversion, In = %" UINT64_FMT), (uint64)In)
186 Возвращает static_cast<OutType>(In)
```

<a id="sym-1232400"></a>

## FloatFitsIn

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 191 · function

```
bool FloatFitsIn(InType In,InType Precision)
```

AST · строки 191–197

```
193 Операция — static_assert(std::is_floating_point_v<InType> && std::is_floating_point_v<OutType>, "Only floating point supported");
195 Объявляет — OutType Out = static_cast<OutType>(In);
196 Возвращает fabs(static_cast<InType>(Out) - In) <= Precision
```

<a id="sym-1232401"></a>

## FloatCastChecked

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 200 · function

```
OutType FloatCastChecked(InType In,InType Precision)
```

AST · строки 200–204

```
202 Вызывает checkf(FloatFitsIn<OutType>(In, Precision), TEXT("Loss of data caused by narrowing conversion"))
203 Возвращает static_cast<OutType>(In)
```

<a id="sym-1232402"></a>

## UEArrayCountHelper

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 215 · prototype

```
char (&)[sizeof (t)/sizeof (t[0])+1] UEArrayCountHelper(T & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232403"></a>

## UEArrayCountHelper

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 218 · prototype

```
char (&)[N+1] UEArrayCountHelper(const T (&)[N])
```

Реализация для этой записи пока не установлена.

<a id="sym-1232404"></a>

## MinElement

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 262 · function

```
ForwardIt MinElement(ForwardIt First,ForwardIt Last)
```

AST · строки 262–273

```
264 Объявляет — ForwardIt Result = First;
265 Цикл — for (; ++First != Last; )
267   Если (*First < *Result)
269     Записывает в Result значение First
272 Возвращает Result
```

<a id="sym-1232405"></a>

## MinElement

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 279 · function

```
ForwardIt MinElement(ForwardIt First,ForwardIt Last,PredicateType Predicate)
```

AST · строки 279–290

```
281 Объявляет — ForwardIt Result = First;
282 Цикл — for (; ++First != Last; )
284   Если (Predicate(*First,*Result))
286     Записывает в Result значение First
289 Возвращает Result
```

<a id="sym-1232406"></a>

## MaxElement

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 296 · function

```
ForwardIt MaxElement(ForwardIt First,ForwardIt Last)
```

AST · строки 296–307

```
298 Объявляет — ForwardIt Result = First;
299 Цикл — for (; ++First != Last; )
301   Если (*Result < *First)
303     Записывает в Result значение First
306 Возвращает Result
```

<a id="sym-1232407"></a>

## MaxElement

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 313 · function

```
ForwardIt MaxElement(ForwardIt First,ForwardIt Last,PredicateType Predicate)
```

AST · строки 313–324

```
315 Объявляет — ForwardIt Result = First;
316 Цикл — for (; ++First != Last; )
318   Если (Predicate(*Result,*First))
320     Записывает в Result значение First
323 Возвращает Result
```

<a id="sym-1232408"></a>

## FNoncopyable::FNoncopyable

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 334 · function

```
FNoncopyable::FNoncopyable()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-1232409"></a>

## FNoncopyable::~FNoncopyable

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 336 · prototype

```
FNoncopyable::~FNoncopyable()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232410"></a>

## FNoncopyable::FNoncopyable

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 338 · prototype

```
FNoncopyable::FNoncopyable(const FNoncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232411"></a>

## FNoncopyable::operator =

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 339 · prototype

```
FNoncopyable & FNoncopyable::operator =(const FNoncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232412"></a>

## TGuardValue::TGuardValue

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 352 · function

```
TGuardValue::TGuardValue(RefType & ReferenceValue,const AssignedType & NewValue)
```

AST · строки 352–356

```
353 Инициализирует — : RefValue(ReferenceValue), OriginalValue(ReferenceValue)
355 Записывает в RefValue значение NewValue
```

<a id="sym-1232413"></a>

## TGuardValue::~TGuardValue

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 357 · function

```
TGuardValue::~TGuardValue()
```

Выполняет присваивание RefValue из OriginalValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в RefValue значение OriginalValue
```

<a id="sym-1232414"></a>

## TGuardValue::GetOriginalValue

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 367 · function

```
UE_FORCEINLINE_HINT const AssignedType & TGuardValue::GetOriginalValue() const
```

Границы Ctags · строки 367–370

```
369 Возвращает OriginalValue
```

<a id="sym-1232415"></a>

## TOptionalGuardValue::TOptionalGuardValue

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 388 · function

```
TOptionalGuardValue::TOptionalGuardValue(RefType & ReferenceValue,const AssignedType & NewValue)
```

AST · строки 388–395

```
389 Инициализирует — : RefValue(ReferenceValue), OriginalValue(ReferenceValue)
391 Если (RefValue != NewValue)
393   Записывает в RefValue значение NewValue
```

<a id="sym-1232416"></a>

## TOptionalGuardValue::~TOptionalGuardValue

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 396 · function

```
TOptionalGuardValue::~TOptionalGuardValue()
```

AST · строки 396–402

```
398 Если (RefValue != OriginalValue)
400   Записывает в RefValue значение OriginalValue
```

<a id="sym-1232417"></a>

## TOptionalGuardValue::GetOriginalValue

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 409 · function

```
UE_FORCEINLINE_HINT const AssignedType & TOptionalGuardValue::GetOriginalValue() const
```

Границы Ctags · строки 409–412

```
411 Возвращает OriginalValue
```

<a id="sym-1232418"></a>

## TGuardValue_Bitfield_Cleanup::TGuardValue_Bitfield_Cleanup

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 422 · function

```
TGuardValue_Bitfield_Cleanup::TGuardValue_Bitfield_Cleanup(FuncType && InFunc)
```

AST · строки 422–425

```
423 Инициализирует — : Func(MoveTemp(InFunc))
424 Пустое тело функции.
```

<a id="sym-1232419"></a>

## TGuardValue_Bitfield_Cleanup::~TGuardValue_Bitfield_Cleanup

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 427 · function

```
TGuardValue_Bitfield_Cleanup::~TGuardValue_Bitfield_Cleanup()
```

Передаёт управление Func без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает Func()
```

<a id="sym-1232420"></a>

## TScopeCounter::TScopeCounter

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 452 · function

```
TScopeCounter::TScopeCounter(Type & ReferenceValue)
```

AST · строки 452–456

```
453 Инициализирует — : RefValue(ReferenceValue)
455 Операция — ++RefValue
```

<a id="sym-1232421"></a>

## TScopeCounter::~TScopeCounter

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 457 · function

```
TScopeCounter::~TScopeCounter()
```

AST · строки 457–460

```
459 Операция — --RefValue
```

<a id="sym-1232422"></a>

## TKeyValuePair::TKeyValuePair

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 473 · function

```
TKeyValuePair::TKeyValuePair(const KeyType & InKey,const ValueType & InValue)
```

AST · строки 473–476

```
474 Инициализирует — : Key(InKey), Value(InValue)
475 Пустое тело функции.
```

<a id="sym-1232423"></a>

## TKeyValuePair::TKeyValuePair

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 477 · function

```
TKeyValuePair::TKeyValuePair(const KeyType & InKey)
```

AST · строки 477–480

```
478 Инициализирует — : Key(InKey)
479 Пустое тело функции.
```

<a id="sym-1232424"></a>

## TKeyValuePair::TKeyValuePair

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 481 · function

```
TKeyValuePair::TKeyValuePair()
```

AST · строки 481–483

```
482 Пустое тело функции.
```

<a id="sym-1232425"></a>

## TKeyValuePair::operator ==

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 484 · function

```
bool TKeyValuePair::operator ==(const TKeyValuePair & Other) const
```

Результат определяет оператор == для левого операнда Key и правого операнда Other.Key.

AST · строки 484–487

```
486 Возвращает Key == Other.Key
```

<a id="sym-1232426"></a>

## TKeyValuePair::operator !=

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 488 · function

```
bool TKeyValuePair::operator !=(const TKeyValuePair & Other) const
```

Результат определяет оператор != для левого операнда Key и правого операнда Other.Key.

AST · строки 488–491

```
490 Возвращает Key != Other.Key
```

<a id="sym-1232427"></a>

## TKeyValuePair::operator <

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 492 · function

```
bool TKeyValuePair::operator <(const TKeyValuePair & Other) const
```

Результат определяет оператор < для левого операнда Key и правого операнда Other.Key.

AST · строки 492–495

```
494 Возвращает Key < Other.Key
```

<a id="sym-1232428"></a>

## TKeyValuePair::operator ()

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 496 · function

```
UE_FORCEINLINE_HINT bool TKeyValuePair::operator ()(const TKeyValuePair & A,const TKeyValuePair & B) const
```

Результат определяет оператор < для левого операнда A.Key и правого операнда B.Key.

AST · строки 496–499

```
498 Возвращает A.Key < B.Key
```

<a id="sym-1232429"></a>

## MoveTemp

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 530 · function

```
UE_INTRINSIC_CAST UE_REWRITE std::remove_reference_t<T> && MoveTemp(T && Obj)
```

AST · строки 530–539

```
532 Операция — using CastType = std::remove_reference_t<T>;
535 Операция — static_assert(std::is_lvalue_reference_v<T>, "MoveTemp called on an rvalue");
536 Операция — static_assert(!std::is_same_v<CastType&, const CastType&>, "MoveTemp called on a const object");
538 Возвращает (CastType&&)Obj
```

<a id="sym-1232430"></a>

## MoveTempIfPossible

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 548 · function

```
UE_INTRINSIC_CAST UE_REWRITE std::remove_reference_t<T> && MoveTempIfPossible(T && Obj)
```

AST · строки 548–552

```
550 Операция — using CastType = std::remove_reference_t<T>;
551 Возвращает (CastType&&)Obj
```

<a id="sym-1232431"></a>

## CopyTemp

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 564 · function

```
UE_REWRITE T CopyTemp(T & Val)
```

AST · строки 564–567

```
566 Возвращает const_cast<const T&>(Val)
```

<a id="sym-1232432"></a>

## CopyTemp

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 570 · function

```
UE_REWRITE T CopyTemp(const T & Val)
```

AST · строки 570–573

```
572 Возвращает Val
```

<a id="sym-1232433"></a>

## CopyTempIfNecessary

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 584 · function

```
UE_REWRITE std::decay_t<T> CopyTempIfNecessary(T && Val)
```

Границы Ctags · строки 584–587

```
586 Возвращает (T&&)Val
```

<a id="sym-1232434"></a>

## Forward

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 594 · function

```
UE_INTRINSIC_CAST UE_REWRITE T && Forward(std::remove_reference_t<T> & Obj)
```

Границы Ctags · строки 594–597

```
596 Возвращает (T&&)Obj
```

<a id="sym-1232435"></a>

## Forward

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 600 · function

```
UE_INTRINSIC_CAST UE_REWRITE T && Forward(std::remove_reference_t<T> && Obj)
```

Границы Ctags · строки 600–603

```
602 Возвращает (T&&)Obj
```

<a id="sym-1232436"></a>

## Swap

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 609 · function

```
void Swap(T & A,T & B)
```

AST · строки 609–634

```
614 Операция — static_assert(std::is_move_constructible_v<std::remove_all_extents_t<T>>, "Cannot swap non-movable types");
616 Если (TUseBitwiseSwap<T>::Value)
618   Операция — struct FAlignedBytes { alignas(T) char Bytes[sizeof(T)]; }
623   Объявляет — FAlignedBytes Temp;
624   Записывает в *(FAlignedBytes*)&Temp значение *(FAlignedBytes*)&A
625   Записывает в *(FAlignedBytes*)&A значение *(FAlignedBytes*)&B
626   Записывает в *(FAlignedBytes*)&B значение *(FAlignedBytes*)&Temp
628 Иначе
630   Объявляет — T Temp = MoveTemp(A);
631   Записывает в A значение MoveTemp(B)
632   Записывает в B значение MoveTemp(Temp)
```

<a id="sym-1232437"></a>

## Exchange

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 637 · function

```
UE_REWRITE void Exchange(T & A,T & B)
```

Передаёт управление Swap с аргументами A, B. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает Swap(A, B)
```

<a id="sym-1232438"></a>

## StaticCast

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 648 · function

```
UE_REWRITE T StaticCast(ArgType && Arg)
```

AST · строки 648–651

```
650 Возвращает static_cast<T>(Arg)
```

<a id="sym-1232439"></a>

## ReverseBits

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 670 · function

```
T ReverseBits(T Bits)
```

AST · строки 670–678

```
672 Записывает в Bits значение ( Bits << 16) | ( Bits >> 16)
673 Записывает в Bits значение ( (Bits & 0x00ff00ff) << 8 ) | ( (Bits & 0xff00ff00) >> 8 )
674 Записывает в Bits значение ( (Bits & 0x0f0f0f0f) << 4 ) | ( (Bits & 0xf0f0f0f0) >> 4 )
675 Записывает в Bits значение ( (Bits & 0x33333333) << 2 ) | ( (Bits & 0xcccccccc) >> 2 )
676 Записывает в Bits значение ( (Bits & 0x55555555) << 1 ) | ( (Bits & 0xaaaaaaaa) >> 1 )
677 Возвращает Bits
```

<a id="sym-1232440"></a>

## BitMask

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 684 · prototype

```
UE_FORCEINLINE_HINT T BitMask(uint32 Count)
```

Комментарий исходника

```
Generates a bitmask with a given number of bits set.
```

<a id="sym-1232441"></a>

## BitMask

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 687 · function

```
uint64 BitMask(uint32 Count)
```

AST · строки 687–691

```
689 Вызывает checkSlow(Count <= 64)
690 Возвращает (uint64(Count < 64) << Count) - 1
```

<a id="sym-1232442"></a>

## BitMask

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 694 · function

```
uint32 BitMask(uint32 Count)
```

AST · строки 694–698

```
696 Вызывает checkSlow(Count <= 32)
697 Возвращает uint32(uint64(1) << Count) - 1
```

<a id="sym-1232443"></a>

## BitMask

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 701 · function

```
uint16 BitMask(uint32 Count)
```

AST · строки 701–705

```
703 Вызывает checkSlow(Count <= 16)
704 Возвращает uint16((uint32(1) << Count) - 1)
```

<a id="sym-1232444"></a>

## BitMask

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 708 · function

```
uint8 BitMask(uint32 Count)
```

AST · строки 708–712

```
710 Вызывает checkSlow(Count <= 8)
711 Возвращает uint8((uint32(1) << Count) - 1)
```

<a id="sym-1232445"></a>

## TForceInitAtBoot::TForceInitAtBoot

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 719 · function

```
TForceInitAtBoot::TForceInitAtBoot()
```

Передаёт управление T::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает T::Get()
```

<a id="sym-1232446"></a>

## FNoopStruct::FNoopStruct

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 728 · function

```
FNoopStruct::FNoopStruct()
```

AST · строки 728–729

```
729 Пустое тело функции.
```

<a id="sym-1232447"></a>

## FNoopStruct::~FNoopStruct

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 731 · prototype

```
FNoopStruct::~FNoopStruct()
```

Явное объявление · строки 731–731

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232448"></a>

## DeclVal

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 740 · prototype

```
T && DeclVal()
```

Комментарий исходника

```
Equivalent to std::declval.

Note that this function is unimplemented, and is only intended to be used in unevaluated contexts, like sizeof and trait expressions.
```

<a id="sym-1232449"></a>

## ImplicitConv

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 752 · function

```
UE_REWRITE T ImplicitConv(typename TIdentity<T>::Type Obj)
```

AST · строки 752–755

```
754 Возвращает Obj
```

<a id="sym-1232450"></a>

## ForwardAsBase

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 766 · function

```
UE_INTRINSIC_CAST UE_REWRITE decltype(auto) ForwardAsBase(std::remove_reference_t<T> & Obj)
```

AST · строки 766–769

```
768 Возвращает (TCopyQualifiersAndRefsFromTo_T<T&&, Base>)Obj
```

<a id="sym-1232451"></a>

## ForwardAsBase

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 776 · function

```
UE_INTRINSIC_CAST UE_REWRITE decltype(auto) ForwardAsBase(std::remove_reference_t<T> && Obj)
```

AST · строки 776–779

```
778 Возвращает (TCopyQualifiersAndRefsFromTo_T<T&&, Base>)Obj
```

<a id="sym-1232452"></a>

## ForwardLike

Source/Runtime/Core/Public/Templates/UnrealTemplate.h, строка 799 · function

```
UE_INTRINSIC_CAST UE_REWRITE decltype(auto) ForwardLike(U && Obj)
```

AST · строки 799–802

```
801 Возвращает (TCopyQualifiersAndRefsFromTo_T<T&&, std::remove_reference_t<U>>)Obj
```

<a id="sym-1232453"></a>

## TIsDerivedFrom::Test

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 47 · prototype

```
Yes & TIsDerivedFrom::Test(BaseType *)
```

Комментарий исходника

```
Overloading Test() s.t. only calling it with something that is
a BaseType (or inherited from the BaseType) will return a Yes.
```

<a id="sym-1232454"></a>

## TIsDerivedFrom::Test

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 48 · prototype

```
Yes & TIsDerivedFrom::Test(const BaseType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232455"></a>

## TIsDerivedFrom::Test

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 49 · prototype

```
No & TIsDerivedFrom::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232456"></a>

## TIsDerivedFrom::DerivedTypePtr

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 52 · function

```
DerivedType * TIsDerivedFrom::DerivedTypePtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-1232457"></a>

## TFormatSpecifier::GetFormatSpecifier

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 85 · function

```
decltype(auto) TFormatSpecifier::GetFormatSpecifier()
```

AST · строки 85–93

```
91 Операция — static_assert(sizeof(T) < 0, "Format specifier not supported for this type.");
92 Возвращает CHARTEXT(CharType, "Unknown")
```

<a id="sym-1232458"></a>

## TNameOf::GetName

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 192 · function

```
TCHAR const * TNameOf::GetName()
```

AST · строки 192–196

```
194 Вызывает check(0)
195 Возвращает TEXT("Unknown")
```

<a id="sym-1232459"></a>

## FVirtualDestructor::~FVirtualDestructor

Source/Runtime/Core/Public/Templates/UnrealTypeTraits.h, строка 352 · prototype

```
FVirtualDestructor::~FVirtualDestructor()
```

Явное объявление · строки 352–352

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232460"></a>

## TValueOrError_ValueProxy::TValueOrError_ValueProxy

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 15 · function

```
TValueOrError_ValueProxy::TValueOrError_ValueProxy(ArgTypes &&...InArgs UE_LIFETIMEBOUND)
```

AST · строки 15–18

```
16 Инициализирует — : Args(Forward<ArgTypes>(InArgs)...)
17 Пустое тело функции.
```

<a id="sym-1232461"></a>

## TValueOrError_ErrorProxy::TValueOrError_ErrorProxy

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 26 · function

```
TValueOrError_ErrorProxy::TValueOrError_ErrorProxy(ArgTypes &&...InArgs UE_LIFETIMEBOUND)
```

AST · строки 26–29

```
27 Инициализирует — : Args(Forward<ArgTypes>(InArgs)...)
28 Пустое тело функции.
```

<a id="sym-1232462"></a>

## MakeValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 35 · function

```
UE_REWRITE TValueOrError_ValueProxy<ArgTypes...> MakeValue(ArgTypes &&...Args UE_LIFETIMEBOUND)
```

AST · строки 35–38

```
37 Возвращает TValueOrError_ValueProxy<ArgTypes...>(Forward<ArgTypes>(Args)...)
```

<a id="sym-1232463"></a>

## MakeError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 41 · function

```
UE_REWRITE TValueOrError_ErrorProxy<ArgTypes...> MakeError(ArgTypes &&...Args UE_LIFETIMEBOUND)
```

AST · строки 41–44

```
43 Возвращает TValueOrError_ErrorProxy<ArgTypes...>(Forward<ArgTypes>(Args)...)
```

<a id="sym-1232464"></a>

## TValueOrError::FWrapErrorType::FWrapErrorType

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 65 · function

```
TValueOrError::FWrapErrorType::FWrapErrorType(ArgTypes &&...Args)
```

AST · строки 65–65

```
65 Инициализирует — : Error(Forward<ArgTypes>(Args)...)
65 Пустое тело функции.
```

<a id="sym-1232465"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 75 · function

```
TValueOrError::TValueOrError(TValueOrError_ValueProxy<ArgTypes...> && Proxy,TIntegerSequence<uint32,ArgIndices...>)
```

AST · строки 75–78

```
76 Инициализирует — : Variant(TInPlaceType<ValueType>(), MoveTemp(Proxy.Args).template Get<ArgIndices>()...)
77 Пустое тело функции.
```

<a id="sym-1232466"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 81 · function

```
TValueOrError::TValueOrError(TValueOrError_ErrorProxy<ArgTypes...> && Proxy,TIntegerSequence<uint32,ArgIndices...>)
```

AST · строки 81–84

```
82 Инициализирует — : Variant(TInPlaceType<FWrapErrorType>(), MoveTemp(Proxy.Args).template Get<ArgIndices>()...)
83 Пустое тело функции.
```

<a id="sym-1232467"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 89 · function

```
TValueOrError::TValueOrError(TValueOrError_ValueProxy<ArgTypes...> && Proxy)
```

AST · строки 89–92

```
90 Инициализирует — : TValueOrError(MoveTemp(Proxy), TMakeIntegerSequence<uint32, sizeof...(ArgTypes)>())
91 Пустое тело функции.
```

<a id="sym-1232468"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 96 · function

```
TValueOrError::TValueOrError(TValueOrError_ErrorProxy<ArgTypes...> && Proxy)
```

AST · строки 96–99

```
97 Инициализирует — : TValueOrError(MoveTemp(Proxy), TMakeIntegerSequence<uint32, sizeof...(ArgTypes)>())
98 Пустое тело функции.
```

<a id="sym-1232469"></a>

## TValueOrError::IsValid

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 102 · function

```
UE_REWRITE bool TValueOrError::IsValid() const
```

AST · строки 102–105

```
104 Возвращает Variant.template IsType<ValueType>()
```

<a id="sym-1232470"></a>

## TValueOrError::HasError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 108 · function

```
UE_REWRITE bool TValueOrError::HasError() const
```

AST · строки 108–111

```
110 Возвращает Variant.template IsType<FWrapErrorType>()
```

<a id="sym-1232471"></a>

## TValueOrError::GetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 114 · function

```
ErrorType & TValueOrError::GetError()
```

Границы Ctags · строки 114–117

```
116 Возвращает Variant.template Get<FWrapErrorType>().Error
```

<a id="sym-1232472"></a>

## TValueOrError::GetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 118 · function

```
UE_REWRITE const ErrorType & TValueOrError::GetError() const
```

Границы Ctags · строки 118–121

```
120 Возвращает const_cast<TValueOrError*>(this)->GetError()
```

<a id="sym-1232473"></a>

## TValueOrError::GetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 122 · function

```
UE_REWRITE ErrorType && TValueOrError::GetError()
```

Границы Ctags · строки 122–125

```
124 Возвращает MoveTempIfPossible(this->GetError())
```

<a id="sym-1232474"></a>

## TValueOrError::TryGetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 128 · function

```
ErrorType * TValueOrError::TryGetError()
```

Границы Ctags · строки 128–135

```
130 Если (FWrapErrorType* Wrap = Variant.template TryGet<FWrapErrorType>())
132   Возвращает &Wrap->Error
134 Возвращает nullptr
```

<a id="sym-1232475"></a>

## TValueOrError::TryGetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 136 · function

```
UE_REWRITE const ErrorType * TValueOrError::TryGetError() const
```

AST · строки 136–139

```
138 Возвращает const_cast<TValueOrError*>(this)->TryGetError()
```

<a id="sym-1232476"></a>

## TValueOrError::StealError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 142 · function

```
ErrorType TValueOrError::StealError()
```

AST · строки 142–147

```
144 Объявляет — ErrorType Temp = MoveTempIfPossible(GetError());
145 Вызывает Variant.template Emplace<FEmptyType>()
146 Возвращает Temp
```

<a id="sym-1232477"></a>

## TValueOrError::HasValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 150 · function

```
UE_REWRITE bool TValueOrError::HasValue() const
```

AST · строки 150–153

```
152 Возвращает Variant.template IsType<ValueType>()
```

<a id="sym-1232478"></a>

## TValueOrError::GetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 156 · function

```
ValueType & TValueOrError::GetValue()
```

Границы Ctags · строки 156–159

```
158 Возвращает Variant.template Get<ValueType>()
```

<a id="sym-1232479"></a>

## TValueOrError::GetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 160 · function

```
UE_REWRITE const ValueType & TValueOrError::GetValue() const
```

Границы Ctags · строки 160–163

```
162 Возвращает const_cast<TValueOrError*>(this)->GetValue()
```

<a id="sym-1232480"></a>

## TValueOrError::GetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 164 · function

```
UE_REWRITE ValueType && TValueOrError::GetValue()
```

Границы Ctags · строки 164–167

```
166 Возвращает MoveTempIfPossible(this->GetValue())
```

<a id="sym-1232481"></a>

## TValueOrError::TryGetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 170 · function

```
UE_REWRITE ValueType * TValueOrError::TryGetValue()
```

Границы Ctags · строки 170–173

```
172 Возвращает Variant.template TryGet<ValueType>()
```

<a id="sym-1232482"></a>

## TValueOrError::TryGetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 174 · function

```
UE_REWRITE const ValueType * TValueOrError::TryGetValue() const
```

AST · строки 174–177

```
176 Возвращает const_cast<TValueOrError*>(this)->TryGetValue()
```

<a id="sym-1232483"></a>

## TValueOrError::StealValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 180 · function

```
ValueType TValueOrError::StealValue()
```

AST · строки 180–185

```
182 Объявляет — ValueType Temp = MoveTempIfPossible(GetValue());
183 Вызывает Variant.template Emplace<FEmptyType>()
184 Возвращает Temp
```

<a id="sym-1232484"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 197 · function

```
TValueOrError::TValueOrError(TValueOrError_ValueProxy<ArgTypes...> && Proxy,TIntegerSequence<uint32,ArgIndices...>)
```

AST · строки 197–200

```
198 Инициализирует — : Value(InPlace, MoveTemp(Proxy.Args).template Get<ArgIndices>()...)
199 Пустое тело функции.
```

<a id="sym-1232485"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 205 · function

```
TValueOrError::TValueOrError(TValueOrError_ValueProxy<ArgTypes...> && Proxy)
```

AST · строки 205–208

```
206 Инициализирует — : TValueOrError(MoveTemp(Proxy), TMakeIntegerSequence<uint32, sizeof...(ArgTypes)>())
207 Пустое тело функции.
```

<a id="sym-1232486"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 211 · function

```
TValueOrError::TValueOrError(TValueOrError_ErrorProxy<> && Proxy)
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-1232487"></a>

## TValueOrError::HasError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 216 · function

```
UE_REWRITE bool TValueOrError::HasError() const
```

AST · строки 216–219

```
218 Возвращает !Value.IsSet()
```

<a id="sym-1232488"></a>

## TValueOrError::HasValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 222 · function

```
UE_REWRITE bool TValueOrError::HasValue() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает Value.IsSet()
```

<a id="sym-1232489"></a>

## TValueOrError::GetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 228 · function

```
ValueType & TValueOrError::GetValue()
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–231

```
230 Возвращает Value.GetValue()
```

<a id="sym-1232490"></a>

## TValueOrError::GetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 232 · function

```
UE_REWRITE const ValueType & TValueOrError::GetValue() const
```

Границы Ctags · строки 232–235

```
234 Возвращает const_cast<TValueOrError*>(this)->GetValue()
```

<a id="sym-1232491"></a>

## TValueOrError::GetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 236 · function

```
UE_REWRITE ValueType && TValueOrError::GetValue()
```

Границы Ctags · строки 236–239

```
238 Возвращает MoveTempIfPossible(this->GetValue())
```

<a id="sym-1232492"></a>

## TValueOrError::TryGetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 242 · function

```
ValueType * TValueOrError::TryGetValue()
```

Возвращает результат Value.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–245

```
244 Возвращает Value.GetPtrOrNull()
```

<a id="sym-1232493"></a>

## TValueOrError::TryGetValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 246 · function

```
UE_REWRITE const ValueType * TValueOrError::TryGetValue() const
```

AST · строки 246–249

```
248 Возвращает const_cast<TValueOrError*>(this)->TryGetValue()
```

<a id="sym-1232494"></a>

## TValueOrError::StealValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 252 · function

```
ValueType TValueOrError::StealValue()
```

AST · строки 252–257

```
254 Объявляет — ValueType Temp = MoveTempIfPossible(GetValue());
255 Вызывает Value.Reset()
256 Возвращает Temp
```

<a id="sym-1232495"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 269 · function

```
TValueOrError::TValueOrError(TValueOrError_ErrorProxy<ArgTypes...> && Proxy,TIntegerSequence<uint32,ArgIndices...>)
```

AST · строки 269–272

```
270 Инициализирует — : Error(InPlace, MoveTemp(Proxy.Args).template Get<ArgIndices>()...)
271 Пустое тело функции.
```

<a id="sym-1232496"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 276 · function

```
TValueOrError::TValueOrError(TValueOrError_ValueProxy<> && Proxy)
```

AST · строки 276–278

```
277 Пустое тело функции.
```

<a id="sym-1232497"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 282 · function

```
TValueOrError::TValueOrError(TValueOrError_ErrorProxy<ArgTypes...> && Proxy)
```

AST · строки 282–285

```
283 Инициализирует — : TValueOrError(MoveTemp(Proxy), TMakeIntegerSequence<uint32, sizeof...(ArgTypes)>())
284 Пустое тело функции.
```

<a id="sym-1232498"></a>

## TValueOrError::HasValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 288 · function

```
UE_REWRITE bool TValueOrError::HasValue() const
```

AST · строки 288–291

```
290 Возвращает !Error.IsSet()
```

<a id="sym-1232499"></a>

## TValueOrError::HasError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 294 · function

```
UE_REWRITE bool TValueOrError::HasError() const
```

Возвращает результат Error.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает Error.IsSet()
```

<a id="sym-1232500"></a>

## TValueOrError::GetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 300 · function

```
ErrorType & TValueOrError::GetError()
```

Возвращает результат Error.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 300–303

```
302 Возвращает Error.GetValue()
```

<a id="sym-1232501"></a>

## TValueOrError::GetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 304 · function

```
UE_REWRITE const ErrorType & TValueOrError::GetError() const
```

Границы Ctags · строки 304–307

```
306 Возвращает const_cast<TValueOrError*>(this)->GetError()
```

<a id="sym-1232502"></a>

## TValueOrError::GetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 308 · function

```
UE_REWRITE ErrorType && TValueOrError::GetError()
```

Границы Ctags · строки 308–311

```
310 Возвращает MoveTempIfPossible(this->GetError())
```

<a id="sym-1232503"></a>

## TValueOrError::TryGetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 314 · function

```
ErrorType * TValueOrError::TryGetError()
```

Возвращает результат Error.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–317

```
316 Возвращает Error.GetPtrOrNull()
```

<a id="sym-1232504"></a>

## TValueOrError::TryGetError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 318 · function

```
UE_REWRITE const ErrorType * TValueOrError::TryGetError() const
```

AST · строки 318–321

```
320 Возвращает const_cast<TValueOrError*>(this)->TryGetError()
```

<a id="sym-1232505"></a>

## TValueOrError::StealError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 324 · function

```
ErrorType TValueOrError::StealError()
```

AST · строки 324–329

```
326 Объявляет — ErrorType Temp = MoveTempIfPossible(GetError());
327 Вызывает Error.Reset()
328 Возвращает Temp
```

<a id="sym-1232506"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 340 · function

```
TValueOrError::TValueOrError(TValueOrError_ValueProxy<> && Proxy)
```

AST · строки 340–343

```
341 Инициализирует — : bValue(true)
342 Пустое тело функции.
```

<a id="sym-1232507"></a>

## TValueOrError::TValueOrError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 346 · function

```
TValueOrError::TValueOrError(TValueOrError_ErrorProxy<> && Proxy)
```

AST · строки 346–349

```
347 Инициализирует — : bValue(false)
348 Пустое тело функции.
```

<a id="sym-1232508"></a>

## TValueOrError::HasError

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 352 · function

```
UE_REWRITE bool TValueOrError::HasError() const
```

Возвращает результат применения оператора ! к bValue.

AST · строки 352–355

```
354 Возвращает !bValue
```

<a id="sym-1232509"></a>

## TValueOrError::HasValue

Source/Runtime/Core/Public/Templates/ValueOrError.h, строка 358 · function

```
UE_REWRITE bool TValueOrError::HasValue() const
```

AST · строки 358–361

```
360 Возвращает bValue
```

<a id="sym-1232510"></a>

## Benchmark

Source/Runtime/Core/Public/Tests/Benchmark.h, строка 11 · function

```
void Benchmark(const TCHAR * TestName,TestT && TestBody)
```

AST · строки 11–35

```
13 Вызывает UE_LOGF(LogTemp, Log, "\n-------------------------------\n%ls", TestName)
14 Объявляет — double MinTime = TNumericLimits<double>::Max();
15 Объявляет — double TotalTime = 0;
16 Цикл — for (uint32 RunNo = 0; RunNo != NumRuns; ++RunNo)
18   Объявляет — double Time = FPlatformTime::Seconds();
19   Вызывает TestBody()
20   Записывает в Time значение FPlatformTime::Seconds() - Time
22   Вызывает UE_LOGF(LogTemp, Log, "#%d: %f secs", RunNo, Time)
24   Обновляет TotalTime операцией += с Time
25   Если (MinTime > Time)
27     Записывает в MinTime значение Time
30 Вызывает UE_LOGF(LogTemp, Log, "min: %f secs, avg: %f secs\n-------------------------------\n", MinTime, TotalTime / NumRuns)
32 Ветка препроцессора — #if NO_LOGGING
33   Вызывает printf("%s\nmin: %f secs, avg: %f secs\n-------------------------------\n\n", TCHAR_TO_ANSI(TestName), MinTime, TotalTime / NumRuns)
```

<a id="sym-1232511"></a>

## FCheckScope::FCheckScope

Source/Runtime/Core/Public/Tests/CheckScope.h, строка 11 · prototype

```
FCheckScope::FCheckScope()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203543)

<a id="sym-1232512"></a>

## FCheckScope::FCheckScope

Source/Runtime/Core/Public/Tests/CheckScope.h, строка 15 · prototype

```
FCheckScope::FCheckScope(const ANSICHAR * Msg)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203542)

Комментарий исходника

```
@brief Only catches failed `check` calls that contain Msg
@param Msg string to look for in the `check` message
```

<a id="sym-1232513"></a>

## FCheckScope::~FCheckScope

Source/Runtime/Core/Public/Tests/CheckScope.h, строка 16 · prototype

```
FCheckScope::~FCheckScope()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203544)

<a id="sym-1232514"></a>

## FCheckScope::GetCount

Source/Runtime/Core/Public/Tests/CheckScope.h, строка 18 · prototype

```
int FCheckScope::GetCount()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203545)

<a id="sym-1232515"></a>

## FEnsureScope::FEnsureScope

Source/Runtime/Core/Public/Tests/EnsureScope.h, строка 11 · prototype

```
FEnsureScope::FEnsureScope()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203547)

<a id="sym-1232516"></a>

## FEnsureScope::FEnsureScope

Source/Runtime/Core/Public/Tests/EnsureScope.h, строка 15 · prototype

```
FEnsureScope::FEnsureScope(const ANSICHAR * Msg)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203549)

Комментарий исходника

```
@brief Only captures failed `ensure` calls with the exact message
@param Msg string to compare against failed `ensure` message
```

<a id="sym-1232517"></a>

## FEnsureScope::FEnsureScope

Source/Runtime/Core/Public/Tests/EnsureScope.h, строка 19 · prototype

```
FEnsureScope::FEnsureScope(TFunction<bool (const FEnsureHandlerArgs &)> EnsureFunc)
```

Комментарий исходника

```
@brief Captures failed `ensure` calls that return true from callback
@param EnsureFunc lambda called for each failed `ensure` return true to handle the error
```

<a id="sym-1232518"></a>

## FEnsureScope::~FEnsureScope

Source/Runtime/Core/Public/Tests/EnsureScope.h, строка 20 · prototype

```
FEnsureScope::~FEnsureScope()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203552)

<a id="sym-1232519"></a>

## FEnsureScope::GetCount

Source/Runtime/Core/Public/Tests/EnsureScope.h, строка 22 · function

```
int FEnsureScope::GetCount()
```

AST · строки 22–25

```
24 Возвращает Count
```

<a id="sym-1232520"></a>

## FWarnFilterScope::FWarnFilterScope

Source/Runtime/Core/Public/Tests/WarnFilterScope.h, строка 24 · prototype

```
FWarnFilterScope::FWarnFilterScope(TUniqueFunction<bool (const TCHAR * Message,ELogVerbosity::Type Verbosity,const FName & Category)> LogHandler)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203639)

Комментарий исходника

```
@param LogHandler Function to handle log messages. Returning true filters the message from the log output.
```

<a id="sym-1232521"></a>

## FWarnFilterScope::FWarnFilterScope

Source/Runtime/Core/Public/Tests/WarnFilterScope.h, строка 26 · prototype

```
FWarnFilterScope::FWarnFilterScope(const FWarnFilterScope &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232522"></a>

## FWarnFilterScope::operator =

Source/Runtime/Core/Public/Tests/WarnFilterScope.h, строка 27 · prototype

```
FWarnFilterScope & FWarnFilterScope::operator =(const FWarnFilterScope &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232523"></a>

## FWarnFilterScope::~FWarnFilterScope

Source/Runtime/Core/Public/Tests/WarnFilterScope.h, строка 29 · prototype

```
FWarnFilterScope::~FWarnFilterScope()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203640)

<a id="sym-1232524"></a>

## UE::Core::Private::IsCharEncodingCompatibleWithImpl

Source/Runtime/Core/Public/Traits/IsCharEncodingCompatibleWith.h, строка 15 · function

```
bool UE::Core::Private::IsCharEncodingCompatibleWithImpl()
```

AST с фрагментами · строки 15–55

```
17 Если (!TIsCharType_V<SrcEncoding> || !TIsCharType_V<DestEncoding>)
19   Возвращает false
21 Иначе
21   Если (std::is_same_v<SrcEncoding, DestEncoding>)
23     Возвращает true
25   Иначе
25     Если (std::is_same_v<SrcEncoding, ANSICHAR> && std::is_same_v<DestEncoding, UTF8CHAR>)
27       Возвращает true
29     Иначе
29       Если (std::is_same_v<SrcEncoding, UCS2CHAR> && std::is_same_v<DestEncoding, UTF16CHAR>)
31         Возвращает true
33       Иначе
33         Если (std::is_same_v<SrcEncoding, WIDECHAR> && std::is_same_v<DestEncoding, UCS2CHAR>)
35           Возвращает true
37         Иначе
37           Если (std::is_same_v<SrcEncoding, UCS2CHAR> && std::is_same_v<DestEncoding, WIDECHAR>)
39             Возвращает true
41 Ветка препроцессора — #if PLATFORM_TCHAR_IS_CHAR16
42   Вложенное определение — else if constexpr (std::is_same_v<SrcEncoding, WIDECHAR> && std::is_same_v<DestEncoding, wchar_t>)
46   Вложенное определение — else if constexpr (std::is_same_v<SrcEncoding, wchar_t> && std::is_same_v<DestEncoding, WIDECHAR>)
51 Операция — else { return false; }
```

<a id="sym-1232525"></a>

## UE::Core::Private::IsCharEncodingSimplyConvertibleToImpl

Source/Runtime/Core/Public/Traits/IsCharEncodingSimplyConvertibleTo.h, строка 13 · function

```
bool UE::Core::Private::IsCharEncodingSimplyConvertibleToImpl()
```

AST · строки 13–30

```
15 Если (TIsCharEncodingCompatibleWith_V<SrcEncoding, DestEncoding>)
18   Возвращает true
20 Иначе
20   Если (TIsFixedWidthCharEncoding_V<SrcEncoding> && sizeof(DestEncoding) >= sizeof(SrcEncoding))
24     Возвращает true
26   Иначе
28     Возвращает false
```

<a id="sym-1232526"></a>

## UE::Core::Private::IsFixedWidthEncodingImpl

Source/Runtime/Core/Public/Traits/IsFixedWidthCharEncoding.h, строка 18 · function

```
bool UE::Core::Private::IsFixedWidthEncodingImpl()
```

AST с фрагментами · строки 18–28

```
20 Возвращает std::is_same_v<Encoding, ANSICHAR> || std::is_same_v<Encoding, UCS2CHAR> || // this may not be true when PLATFORM_UCS2CHAR_IS_UTF16CHAR == 1, but this is the legacy behavior std::is_same_v<Encoding, WIDECHAR> || // the UCS2CHAR comment also applies to WIDECHAR #if PLATFORM_TCHAR_IS_CHAR16 std::is_same_v<Encoding, wchar_t> || // the UCS2CHAR comment also applies to wchar_t #endif std::is_same_v<Encoding, UTF32CHAR>
```

<a id="sym-1232527"></a>

## UE::Core::Private::TIsImplicitlyConstructibleImpl::TakesU

Source/Runtime/Core/Public/Traits/IsImplicitlyConstructible.h, строка 13 · prototype

```
void UE::Core::Private::TIsImplicitlyConstructibleImpl::TakesU(U &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232528"></a>

## FAnimObjectVersion::FAnimObjectVersion

Source/Runtime/Core/Public/UObject/AnimObjectVersion.h, строка 68 · function

```
FAnimObjectVersion::FAnimObjectVersion()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1232529"></a>

## FAnimPhysObjectVersion::FAnimPhysObjectVersion

Source/Runtime/Core/Public/UObject/AnimPhysObjectVersion.h, строка 57 · function

```
FAnimPhysObjectVersion::FAnimPhysObjectVersion()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1232530"></a>

## FAutomationObjectVersion::FAutomationObjectVersion

Source/Runtime/Core/Public/UObject/AutomationObjectVersion.h, строка 27 · function

```
FAutomationObjectVersion::FAutomationObjectVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1232531"></a>

## FBlueprintsObjectVersion::FBlueprintsObjectVersion

Source/Runtime/Core/Public/UObject/BlueprintsObjectVersion.h, строка 34 · function

```
FBlueprintsObjectVersion::FBlueprintsObjectVersion()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1232532"></a>

## FBuildObjectVersion::FBuildObjectVersion

Source/Runtime/Core/Public/UObject/BuildObjectVersion.h, строка 25 · function

```
FBuildObjectVersion::FBuildObjectVersion()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1232533"></a>

## FCineCameraObjectVersion::FCineCameraObjectVersion

Source/Runtime/Core/Public/UObject/CineCameraObjectVersion.h, строка 27 · function

```
FCineCameraObjectVersion::FCineCameraObjectVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1232534"></a>

## FCoreObjectVersion::FCoreObjectVersion

Source/Runtime/Core/Public/UObject/CoreObjectVersion.h, строка 28 · function

```
FCoreObjectVersion::FCoreObjectVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1232535"></a>

## StaticEnum

Source/Runtime/Core/Public/UObject/CoreReflectedTypeAccessors.h, строка 11 · prototype

```
UEnum * StaticEnum()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232536"></a>

## MakePayloadFieldDesc

Source/Runtime/Core/Public/UObject/DelegatePayloadSchema.h, строка 56 · function

```
FDelegatePayloadFieldDesc MakePayloadFieldDesc(FName FieldName)
```

AST · строки 56–98

```
58 Операция — using UnqualifiedT = std::remove_cv_t<T>;
59 Операция — using PropType = TNativeTypeToPropertyType_T<UnqualifiedT>;
61 Объявляет — FDelegatePayloadFieldDesc Desc;
62 Записывает в Desc.FieldName значение FieldName
63 Записывает в Desc.PropertyTypeName значение TPropertyTypeToFName<PropType>::Get()
66 Если (UE::CUScriptStruct<UnqualifiedT>)
68   Записывает в Desc.ExtendedTypeName значение TBaseStructure<UnqualifiedT>::Get()->GetFName()
70 Иначе
70   Если (TIsTEnumAsByte_V<UnqualifiedT>)
72     Записывает в Desc.ExtendedTypeName значение StaticEnum<typename UnqualifiedT::EnumType>()->GetFName()
74   Иначе
74     Если (UE::CUEnum<UnqualifiedT>)
76       Записывает в Desc.ExtendedTypeName значение StaticEnum<UnqualifiedT>()->GetFName()
80 Если (std::is_same_v<PropType, FArrayProperty>)
82   Записывает в Desc.InnerFields значение { MakePayloadFieldDesc<typename T::ElementType>(NAME_None) }
84 Иначе
84   Если (std::is_same_v<PropType, FSetProperty>)
86     Записывает в Desc.InnerFields значение { MakePayloadFieldDesc<typename T::ElementType>(NAME_None) }
88   Иначе
88     Если (std::is_same_v<PropType, FOptionalProperty>)
90       Записывает в Desc.InnerFields значение { MakePayloadFieldDesc<typename T::ElementType>(NAME_None) }
92     Иначе
92       Если (std::is_same_v<PropType, FMapProperty>)
94         Записывает в Desc.InnerFields значение { MakePayloadFieldDesc<typename T::KeyType>(NAME_None), MakePayloadFieldDesc<typename T::ValueType>(NAME_None) }
97 Возвращает Desc
```

<a id="sym-1232537"></a>

## FDestructionObjectVersion::FDestructionObjectVersion

Source/Runtime/Core/Public/UObject/DestructionObjectVersion.h, строка 55 · function

```
FDestructionObjectVersion::FDestructionObjectVersion()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1232538"></a>

## FDevSystemGuidRegistration::FDevSystemGuidRegistration

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 12 · prototype

```
FDevSystemGuidRegistration::FDevSystemGuidRegistration(const TMap<FGuid,FGuid> & SystemGuids)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203673)

<a id="sym-1232539"></a>

## FDevSystemGuids::Get

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 17 · prototype

```
const FDevSystemGuids & FDevSystemGuids::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203678)

<a id="sym-1232540"></a>

## FDevSystemGuids::GetSystemGuid

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 18 · prototype

```
FGuid FDevSystemGuids::GetSystemGuid(FGuid System)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203679)

<a id="sym-1232541"></a>

## FDevSystemGuids::FDevSystemGuids

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 20 · prototype

```
FDevSystemGuids::FDevSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203677)

<a id="sym-1232542"></a>

## FDevVersionRegistration::FDevVersionRegistration

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 40 · function

```
FDevVersionRegistration::FDevVersionRegistration(FGuid InKey,int32 Version,const TCHAR (& InFriendlyName)[N],CustomVersionValidatorFunc InValidatorFunc=nullptr)
```

AST · строки 40–44

```
41 Инициализирует — : FCustomVersionRegistration(InKey, Version, InFriendlyName, InValidatorFunc)
43 Вызывает RecordDevVersion(InKey)
```

<a id="sym-1232543"></a>

## FDevVersionRegistration::DumpVersionsToLog

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 47 · prototype

```
void FDevVersionRegistration::DumpVersionsToLog()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203681)

Комментарий исходника

```
Dumps all registered versions to log
```

<a id="sym-1232544"></a>

## FDevVersionRegistration::RecordDevVersion

Source/Runtime/Core/Public/UObject/DevObjectVersion.h, строка 49 · prototype

```
void FDevVersionRegistration::RecordDevVersion(FGuid Key)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203680)

<a id="sym-1232545"></a>

## FEditorObjectVersion::FEditorObjectVersion

Source/Runtime/Core/Public/UObject/EditorObjectVersion.h, строка 103 · function

```
FEditorObjectVersion::FEditorObjectVersion()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1232546"></a>

## FEnterpriseObjectVersion::FEnterpriseObjectVersion

Source/Runtime/Core/Public/UObject/EnterpriseObjectVersion.h, строка 56 · prototype

```
FEnterpriseObjectVersion::FEnterpriseObjectVersion()
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232547"></a>

## FExternalPhysicsCustomObjectVersion::FExternalPhysicsCustomObjectVersion

Source/Runtime/Core/Public/UObject/ExternalPhysicsCustomObjectVersion.h, строка 147 · function

```
FExternalPhysicsCustomObjectVersion::FExternalPhysicsCustomObjectVersion()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1232548"></a>

## FExternalPhysicsMaterialCustomObjectVersion::FExternalPhysicsMaterialCustomObjectVersion

Source/Runtime/Core/Public/UObject/ExternalPhysicsMaterialCustomObjectVersion.h, строка 27 · function

```
FExternalPhysicsMaterialCustomObjectVersion::FExternalPhysicsMaterialCustomObjectVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1232549"></a>

## FFortniteMainBranchObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/FortniteMainBranchObjectVersion.h, строка 23 · prototype

```
TMap<FGuid,FGuid> FFortniteMainBranchObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203690)

<a id="sym-1232550"></a>

## FFortniteMainBranchObjectVersion::FFortniteMainBranchObjectVersion

Source/Runtime/Core/Public/UObject/FortniteMainBranchObjectVersion.h, строка 26 · function

```
FFortniteMainBranchObjectVersion::FFortniteMainBranchObjectVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1232551"></a>

## FFortniteReleaseBranchCustomObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/FortniteReleaseBranchCustomObjectVersion.h, строка 24 · prototype

```
TMap<FGuid,FGuid> FFortniteReleaseBranchCustomObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203692)

<a id="sym-1232552"></a>

## FFortniteReleaseBranchCustomObjectVersion::FFortniteReleaseBranchCustomObjectVersion

Source/Runtime/Core/Public/UObject/FortniteReleaseBranchCustomObjectVersion.h, строка 27 · function

```
FFortniteReleaseBranchCustomObjectVersion::FFortniteReleaseBranchCustomObjectVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1232553"></a>

## FFortniteSeasonBranchObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/FortniteSeasonBranchObjectVersion.h, строка 23 · prototype

```
TMap<FGuid,FGuid> FFortniteSeasonBranchObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203693)

<a id="sym-1232554"></a>

## FFortniteSeasonBranchObjectVersion::FFortniteSeasonBranchObjectVersion

Source/Runtime/Core/Public/UObject/FortniteSeasonBranchObjectVersion.h, строка 26 · function

```
FFortniteSeasonBranchObjectVersion::FFortniteSeasonBranchObjectVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1232555"></a>

## FFortniteValkyrieBranchObjectVersion::FFortniteValkyrieBranchObjectVersion

Source/Runtime/Core/Public/UObject/FortniteValkyrieBranchObjectVersion.h, строка 48 · function

```
FFortniteValkyrieBranchObjectVersion::FFortniteValkyrieBranchObjectVersion()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1232556"></a>

## FFrameworkObjectVersion::FFrameworkObjectVersion

Source/Runtime/Core/Public/UObject/FrameworkObjectVersion.h, строка 140 · function

```
FFrameworkObjectVersion::FFrameworkObjectVersion()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1232557"></a>

## FGeometryObjectVersion::FGeometryObjectVersion

Source/Runtime/Core/Public/UObject/GeometryObjectVersion.h, строка 29 · function

```
FGeometryObjectVersion::FGeometryObjectVersion()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1232558"></a>

## FLoadTimesObjectVersion::FLoadTimesObjectVersion

Source/Runtime/Core/Public/UObject/LoadTimesObjectVersion.h, строка 28 · function

```
FLoadTimesObjectVersion::FLoadTimesObjectVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1232559"></a>

## FMediaFrameworkObjectVersion::FMediaFrameworkObjectVersion

Source/Runtime/Core/Public/UObject/MediaFrameWorkObjectVersion.h, строка 27 · function

```
FMediaFrameworkObjectVersion::FMediaFrameworkObjectVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1232560"></a>

## FMobileObjectVersion::FMobileObjectVersion

Source/Runtime/Core/Public/UObject/MobileObjectVersion.h, строка 33 · function

```
FMobileObjectVersion::FMobileObjectVersion()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1232561"></a>

## SaveNameBatch

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 15 · prototype

```
void SaveNameBatch(TArrayView<const FDisplayNameEntryId> Names,TArray<uint8> & OutNameData,TArray<uint8> & OutHashData)
```

Комментарий исходника

```
Save display entries in given order to a name blob and a versioned hash blob.
```

<a id="sym-1232562"></a>

## SaveNameBatch

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 18 · prototype

```
void SaveNameBatch(TArrayView<const FDisplayNameEntryId> Names,FArchive & Out)
```

Комментарий исходника

```
Save display entries in given order to an archive
```

<a id="sym-1232563"></a>

## ReserveNameBatch

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 26 · prototype

```
void ReserveNameBatch(uint32 NameDataBytes,uint32 HashDataBytes)
```

Комментарий исходника

```
Reserve memory in preparation for batch loading

@param Bytes for existing and new names.
```

<a id="sym-1232564"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 32 · prototype

```
ENUM_CLASS_FLAGS(ENameBatchLoadingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1232565"></a>

## LoadNameBatch

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 39 · prototype

```
void LoadNameBatch(TArray<FDisplayNameEntryId> & OutNames,TArrayView<const uint8> NameData,TArrayView<const uint8> HashData,ENameBatchLoadingFlags Flags=ENameBatchLoadingFlags::None)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204134)

Комментарий исходника

```
Load a name blob with precalculated hashes.

Names are rehashed if hash algorithm version doesn't match.

@param NameData, HashData must be 8-byte aligned.
```

<a id="sym-1232566"></a>

## LoadNameBatch

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 44 · prototype

```
TArray<FDisplayNameEntryId> LoadNameBatch(FArchive & Ar,ENameBatchLoadingFlags Flags=ENameBatchLoadingFlags::None)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204138)

Комментарий исходника

```
Load names and precalculated hashes from an archive

Names are rehashed if hash algorithm version doesn't match.
```

<a id="sym-1232567"></a>

## LoadNameBatchAsync

Source/Runtime/Core/Public/UObject/NameBatchSerialization.h, строка 55 · prototype

```
TFunction<TArray<FDisplayNameEntryId> ()> LoadNameBatchAsync(FArchive & Ar,uint32 MaxWorkers,ENameBatchLoadingFlags Flags=ENameBatchLoadingFlags::None)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204145)

Комментарий исходника

```
Load names and precalculated hashes from an archive using multiple workers

May load synchronously in some cases, like small batches.

Names are rehashed if hash algorithm version doesn't match.

@param Ar is drained synchronously
@param MaxWorkers > 0
@return function that waits before returning result, like a simple future.
```

<a id="sym-1232568"></a>

## FNameEntryId::FNameEntryId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 74 · function

```
FNameEntryId::FNameEntryId()
```

AST · строки 74–74

```
74 Инициализирует — : Value(0)
74 Пустое тело функции.
```

<a id="sym-1232569"></a>

## FNameEntryId::FNameEntryId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 75 · function

```
FNameEntryId::FNameEntryId(ENoInit)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1232570"></a>

## FNameEntryId::FNameEntryId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 76 · function

```
FNameEntryId::FNameEntryId(FIntrusiveUnsetOptionalState)
```

AST · строки 76–76

```
76 Инициализирует — : Value(~0u)
76 Пустое тело функции.
```

<a id="sym-1232571"></a>

## FNameEntryId::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 78 · function

```
bool FNameEntryId::IsNone() const
```

Результат определяет оператор == для левого операнда Value и правого операнда 0.

AST · строки 78–81

```
80 Возвращает Value == 0
```

<a id="sym-1232572"></a>

## FNameEntryId::CompareLexical

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 84 · prototype

```
int32 FNameEntryId::CompareLexical(FNameEntryId Rhs) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203915)

Комментарий исходника

```
Slow alphabetical order that is stable / deterministic over process runs, ignores case
```

<a id="sym-1232573"></a>

## FNameEntryId::LexicalLess

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 85 · function

```
bool FNameEntryId::LexicalLess(FNameEntryId Rhs) const
```

AST · строки 85–85

```
85 Возвращает CompareLexical(Rhs) < 0
```

<a id="sym-1232574"></a>

## FNameEntryId::CompareLexicalSensitive

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 88 · prototype

```
int32 FNameEntryId::CompareLexicalSensitive(FNameEntryId Rhs) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203916)

Комментарий исходника

```
Slow alphabetical order that is stable / deterministic over process runs, case-sensitive
```

<a id="sym-1232575"></a>

## FNameEntryId::LexicalSensitiveLess

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 89 · function

```
bool FNameEntryId::LexicalSensitiveLess(FNameEntryId Rhs) const
```

AST · строки 89–89

```
89 Возвращает CompareLexicalSensitive(Rhs) < 0
```

<a id="sym-1232576"></a>

## FNameEntryId::CompareFast

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 92 · function

```
int32 FNameEntryId::CompareFast(FNameEntryId Rhs) const
```

AST · строки 92–92

```
92 Возвращает Value - Rhs.Value
```

<a id="sym-1232577"></a>

## FNameEntryId::FastLess

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 93 · function

```
bool FNameEntryId::FastLess(FNameEntryId Rhs) const
```

AST · строки 93–93

```
93 Возвращает CompareFast(Rhs) < 0
```

<a id="sym-1232578"></a>

## FNameEntryId::UEOpLessThan

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 96 · function

```
bool FNameEntryId::UEOpLessThan(FNameEntryId Rhs) const
```

Результат определяет оператор < для левого операнда Value и правого операнда Rhs.Value.

AST · строки 96–96

```
96 Возвращает Value < Rhs.Value
```

<a id="sym-1232579"></a>

## FNameEntryId::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 99 · function

```
bool FNameEntryId::UEOpEquals(FNameEntryId Rhs) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Rhs.Value.

AST · строки 99–99

```
99 Возвращает Value == Rhs.Value
```

<a id="sym-1232580"></a>

## FNameEntryId::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 102 · function

```
bool FNameEntryId::UEOpEquals(FIntrusiveUnsetOptionalState) const
```

AST · строки 102–105

```
104 Возвращает Value == ~0u
```

<a id="sym-1232581"></a>

## FNameEntryId::operator bool

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 108 · function

```
FNameEntryId::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

Границы Ctags · строки 108–108

```
108 Возвращает Value != 0
```

<a id="sym-1232582"></a>

## FNameEntryId::ToUnstableInt

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 111 · function

```
uint32 FNameEntryId::ToUnstableInt() const
```

AST · строки 111–111

```
111 Возвращает Value
```

<a id="sym-1232583"></a>

## FNameEntryId::FromUnstableInt

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 114 · function

```
FNameEntryId FNameEntryId::FromUnstableInt(uint32 UnstableInt)
```

AST · строки 114–119

```
116 Объявляет — FNameEntryId Id;
117 Записывает в Id.Value значение UnstableInt
118 Возвращает Id
```

<a id="sym-1232584"></a>

## FNameEntryId::FromEName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 121 · function

```
FNameEntryId FNameEntryId::FromEName(EName Ename)
```

AST · строки 121–124

```
123 Возвращает Ename == NAME_None ? FNameEntryId() : FromValidEName(Ename)
```

<a id="sym-1232585"></a>

## FNameEntryId::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 126 · function

```
bool FNameEntryId::UEOpEquals(EName Ename) const
```

AST · строки 126–129

```
128 Возвращает Ename == NAME_None ? Value == 0 : Value == FromValidENamePostInit(Ename).Value
```

<a id="sym-1232586"></a>

## FNameEntryId::FromValidEName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 134 · prototype

```
FNameEntryId FNameEntryId::FromValidEName(EName Ename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204082)

<a id="sym-1232587"></a>

## FNameEntryId::FromValidENamePostInit

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 135 · prototype

```
FNameEntryId FNameEntryId::FromValidENamePostInit(EName Ename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204084)

<a id="sym-1232588"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 138 · function

```
uint32 GetTypeHash(FNameEntryId Id)
```

AST · строки 138–142

```
140 Объявляет — const uint32 UnstableInt = Id.ToUnstableInt();
141 Возвращает HashCombineFast(UnstableInt, UnstableInt)
```

<a id="sym-1232589"></a>

## GetTypeHashWithNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 145 · function

```
uint32 GetTypeHashWithNumber(FNameEntryId Id,uint32 Number)
```

AST · строки 145–149

```
147 Объявляет — const uint32 UnstableInt = Id.ToUnstableInt();
148 Возвращает HashCombineFast(UnstableInt + Number, UnstableInt)
```

<a id="sym-1232590"></a>

## UE::Core::Private::ParseNumberFromName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 241 · function

```
uint32 UE::Core::Private::ParseNumberFromName(const CharType * Name,int32 & InOutLen)
```

AST · строки 241–266

```
243 Объявляет — int32 Digits = 0;
244 Цикл — for (const CharType* It = Name + InOutLen - 1; It >= Name && *It >= '0' && *It <= '9'; --It)
246   Операция — ++Digits
249 Объявляет — const CharType* FirstDigit = Name + InOutLen - Digits;
250 Объявляет — constexpr int32 MaxDigitsInt32 = 10;
251 Если (Digits && Digits < InOutLen && FirstDigit[-1] == '_' && Digits <= MaxDigitsInt32 && (Digits == 1 || *FirstDigit != '0'))
253   Объявляет — int64 Number = 0;
254   Цикл — for (int32 Index = 0; Index < Digits; ++Index)
256     Записывает в Number значение 10 * Number + (FirstDigit[Index] - '0')
258   Если (Number < MAX_int32)
260     Обновляет InOutLen операцией -= с 1 + Digits
261     Возвращает static_cast<uint32>(NAME_EXTERNAL_TO_INTERNAL(Number))
265 Возвращает NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1232591"></a>

## FNameEntry::FNameEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 319 · prototype

```
FNameEntry::FNameEntry(FClangKeepDebugInfo)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203925)

<a id="sym-1232592"></a>

## FNameEntry::FNameEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 320 · prototype

```
FNameEntry::FNameEntry(const FNameEntry &)
```

Явное объявление · строки 320–320

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232593"></a>

## FNameEntry::FNameEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 321 · prototype

```
FNameEntry::FNameEntry(FNameEntry &&)
```

Явное объявление · строки 321–321

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232594"></a>

## FNameEntry::operator =

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 322 · prototype

```
FNameEntry & FNameEntry::operator =(const FNameEntry &)
```

Явное объявление · строки 322–322

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232595"></a>

## FNameEntry::operator =

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 323 · prototype

```
FNameEntry & FNameEntry::operator =(FNameEntry &&)
```

Явное объявление · строки 323–323

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232596"></a>

## FNameEntry::IsWide

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 327 · function

```
bool FNameEntry::IsWide() const
```

AST · строки 327–327

```
327 Возвращает Header.bIsWide
```

<a id="sym-1232597"></a>

## FNameEntry::GetNameLength

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 328 · function

```
int32 FNameEntry::GetNameLength() const
```

AST · строки 328–328

```
328 Возвращает Header.Len
```

<a id="sym-1232598"></a>

## FNameEntry::GetNameLengthUtf8

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 329 · prototype

```
int32 FNameEntry::GetNameLengthUtf8() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203930)

<a id="sym-1232599"></a>

## FNameEntry::IsNumbered

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 331 · function

```
bool FNameEntry::IsNumbered() const
```

Результат определяет оператор == для левого операнда Header.Len и правого операнда 0.

AST · строки 331–331

```
331 Возвращает Header.Len == 0
```

<a id="sym-1232600"></a>

## FNameEntry::IsNumbered

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 333 · function

```
bool FNameEntry::IsNumbered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 333–333

```
333 Возвращает false
```

<a id="sym-1232601"></a>

## FNameEntry::GetUnterminatedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 337 · prototype

```
void FNameEntry::GetUnterminatedName(TCHAR * OutName,uint32 OutSize) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203932)

Комментарий исходника

```
Copy unterminated name to TCHAR buffer without allocating.
```

<a id="sym-1232602"></a>

## FNameEntry::GetName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 340 · prototype

```
void FNameEntry::GetName(TCHAR (& OutName)[NAME_SIZE]) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203933)

Комментарий исходника

```
Copy null-terminated name to TCHAR buffer without allocating.
```

<a id="sym-1232603"></a>

## FNameEntry::GetAnsiName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 343 · prototype

```
void FNameEntry::GetAnsiName(ANSICHAR (& OutName)[NAME_SIZE]) const
```

Комментарий исходника

```
Copy null-terminated name to ANSICHAR buffer without allocating. Entry must not be wide.
```

<a id="sym-1232604"></a>

## FNameEntry::GetWideName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 346 · prototype

```
void FNameEntry::GetWideName(WIDECHAR (& OutName)[NAME_SIZE]) const
```

Комментарий исходника

```
Copy null-terminated name to WIDECHAR buffer without allocating. Entry must be wide.
```

<a id="sym-1232605"></a>

## FNameEntry::GetPlainNameString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 349 · prototype

```
FString FNameEntry::GetPlainNameString() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203939)

Комментарий исходника

```
Copy name to a dynamically allocated FString.
```

<a id="sym-1232606"></a>

## FNameEntry::GetPlainNameSharedString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 352 · prototype

```
UE::FSharedString FNameEntry::GetPlainNameSharedString() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203938)

Комментарий исходника

```
Get name without number part as a dynamically allocated shared string
```

<a id="sym-1232607"></a>

## FNameEntry::GetPlainNameUtf8String

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 355 · prototype

```
FUtf8String FNameEntry::GetPlainNameUtf8String() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203940)

Комментарий исходника

```
Copy name to a dynamically allocated FString.
```

<a id="sym-1232608"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 358 · prototype

```
void FNameEntry::AppendNameToString(FWideString & OutString) const
```

Комментарий исходника

```
Appends name to string. May allocate.
```

<a id="sym-1232609"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 359 · prototype

```
void FNameEntry::AppendNameToString(FUtf8String & OutString) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203942)

<a id="sym-1232610"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 362 · prototype

```
void FNameEntry::AppendNameToString(FWideStringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203943)

Комментарий исходника

```
Appends name to string builder.
```

<a id="sym-1232611"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 363 · prototype

```
void FNameEntry::AppendNameToString(FUtf8StringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203944)

<a id="sym-1232612"></a>

## FNameEntry::AppendAnsiNameToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 366 · prototype

```
void FNameEntry::AppendAnsiNameToString(FAnsiStringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203945)

Комментарий исходника

```
Appends name to string builder. Entry must not be wide.
```

<a id="sym-1232613"></a>

## FNameEntry::AppendNameToPathString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 369 · prototype

```
void FNameEntry::AppendNameToPathString(FString & OutString) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203946)

Комментарий исходника

```
Appends name to string with path separator using FString::PathAppend().
```

<a id="sym-1232614"></a>

## FNameEntry::DebugDump

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 371 · prototype

```
void FNameEntry::DebugDump(FOutputDevice & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204081)

<a id="sym-1232615"></a>

## FNameEntry::GetSizeInBytes

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 373 · prototype

```
int32 FNameEntry::GetSizeInBytes() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203948)

<a id="sym-1232616"></a>

## FNameEntry::Write

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 375 · prototype

```
void FNameEntry::Write(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204079)

<a id="sym-1232617"></a>

## FNameEntry::GetDataOffset

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 377 · function

```
int32 FNameEntry::GetDataOffset()
```

Возвращает результат offsetof с аргументами FNameEntry, NameData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает offsetof(FNameEntry, NameData)
```

<a id="sym-1232618"></a>

## FNameEntry::MakeView

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 378 · prototype

```
struct:FNameStringView FNameEntry::MakeView(union FNameBuffer & OptionalDecodeBuffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1232619"></a>

## FNameEntry::CopyUnterminatedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 385 · prototype

```
void FNameEntry::CopyUnterminatedName(ANSICHAR * OutName,uint32 Len) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203926)

<a id="sym-1232620"></a>

## FNameEntry::CopyUnterminatedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 386 · prototype

```
void FNameEntry::CopyUnterminatedName(WIDECHAR * OutName,uint32 Len) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203927)

<a id="sym-1232621"></a>

## FNameEntry::CopyAndConvertUnterminatedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 387 · prototype

```
void FNameEntry::CopyAndConvertUnterminatedName(TCHAR * OutName,uint32 Len) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203934)

<a id="sym-1232622"></a>

## FNameEntry::GetUnterminatedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 388 · prototype

```
const ANSICHAR * FNameEntry::GetUnterminatedName(ANSICHAR (& OptionalDecodeBuffer)[NAME_SIZE]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1232623"></a>

## FNameEntry::GetUnterminatedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 389 · prototype

```
const WIDECHAR * FNameEntry::GetUnterminatedName(WIDECHAR (& OptionalDecodeBuffer)[NAME_SIZE]) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203928)

<a id="sym-1232624"></a>

## FNameEntry::GetNumberedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 393 · function

```
const FNumberedEntry & FNameEntry::GetNumberedName() const
```

Границы Ctags · строки 393–393

```
393 Возвращает reinterpret_cast<const FNumberedEntry&>(NumberedName.Id[0])
```

<a id="sym-1232625"></a>

## FNameEntry::GetNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 394 · prototype

```
uint32 FNameEntry::GetNumber() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203947)

<a id="sym-1232626"></a>

## FNameEntrySerialized::FNameEntrySerialized

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 415 · prototype

```
FNameEntrySerialized::FNameEntrySerialized(const FNameEntry & NameEntry)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203949)

<a id="sym-1232627"></a>

## FNameEntrySerialized::FNameEntrySerialized

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 416 · function

```
FNameEntrySerialized::FNameEntrySerialized(enum ELinkerNameTableConstructor)
```

AST · строки 416–416

```
416 Пустое тело функции.
```

<a id="sym-1232628"></a>

## FNameEntrySerialized::GetAnsiName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 421 · function

```
ANSICHAR const * FNameEntrySerialized::GetAnsiName() const
```

AST · строки 421–425

```
423 Вызывает check(!bIsWide)
424 Возвращает AnsiName
```

<a id="sym-1232629"></a>

## FNameEntrySerialized::GetWideName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 430 · function

```
WIDECHAR const * FNameEntrySerialized::GetWideName() const
```

AST · строки 430–434

```
432 Вызывает check(bIsWide)
433 Возвращает WideName
```

<a id="sym-1232630"></a>

## FNameEntrySerialized::GetPlainNameString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 439 · prototype

```
FString FNameEntrySerialized::GetPlainNameString() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203950)

Комментарий исходника

```
Returns FString of name portion minus number.
```

<a id="sym-1232631"></a>

## operator <<

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 442 · function

```
FArchive & operator <<(FArchive & Ar,FNameEntrySerialized * E)
```

Границы Ctags · строки 442–445

```
444 Возвращает Ar << *E
```

<a id="sym-1232632"></a>

## FMinimalName::FMinimalName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 457 · function

```
FMinimalName::FMinimalName()
```

AST · строки 457–457

```
457 Пустое тело функции.
```

<a id="sym-1232633"></a>

## FMinimalName::FMinimalName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 459 · function

```
FMinimalName::FMinimalName(EName N)
```

AST · строки 459–462

```
460 Инициализирует — : Index(FNameEntryId::FromEName(N))
461 Пустое тело функции.
```

<a id="sym-1232634"></a>

## FMinimalName::FMinimalName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 464 · prototype

```
FMinimalName::FMinimalName(const FName & Name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232811) · [вариант 2](symbols-1233.md#sym-1232822)

<a id="sym-1232635"></a>

## FMinimalName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 465 · prototype

```
bool FMinimalName::IsNone() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232814) · [вариант 2](symbols-1233.md#sym-1232825)

<a id="sym-1232636"></a>

## FMinimalName::UEOpLessThan

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 466 · prototype

```
bool FMinimalName::UEOpLessThan(FMinimalName Rhs) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232815) · [вариант 2](symbols-1233.md#sym-1232826)

<a id="sym-1232637"></a>

## FMinimalName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 478 · function

```
bool FMinimalName::UEOpEquals(FMinimalName Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 478–481

```
480 Возвращает Index == Rhs.Index
```

<a id="sym-1232638"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 482 · function

```
uint32 GetTypeHash(FMinimalName Name)
```

Возвращает результат GetTypeHash с аргументами Name.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает GetTypeHash(Name.Index)
```

<a id="sym-1232639"></a>

## FScriptName::FScriptName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 509 · function

```
FScriptName::FScriptName()
```

AST · строки 509–509

```
509 Пустое тело функции.
```

<a id="sym-1232640"></a>

## FScriptName::FScriptName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 511 · function

```
FScriptName::FScriptName(EName Ename)
```

AST · строки 511–515

```
512 Инициализирует — : ComparisonIndex(FNameEntryId::FromEName(Ename)) , DisplayIndex(ComparisonIndex)
514 Пустое тело функции.
```

<a id="sym-1232641"></a>

## FScriptName::FScriptName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 517 · prototype

```
FScriptName::FScriptName(const FName & Name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232812) · [вариант 2](symbols-1233.md#sym-1232823)

<a id="sym-1232642"></a>

## FScriptName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 518 · prototype

```
bool FScriptName::IsNone() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232816) · [вариант 2](symbols-1233.md#sym-1232827)

<a id="sym-1232643"></a>

## FScriptName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 519 · function

```
bool FScriptName::UEOpEquals(EName Name) const
```

AST · строки 519–519

```
519 Возвращает UEOpEquals(FScriptName(Name))
```

<a id="sym-1232644"></a>

## FScriptName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 521 · prototype

```
FString FScriptName::ToString() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204160)

<a id="sym-1232645"></a>

## FScriptName::ToUtf8String

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 522 · prototype

```
FUtf8String FScriptName::ToUtf8String() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1232646"></a>

## FScriptName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 539 · function

```
bool FScriptName::UEOpEquals(FScriptName Rhs) const
```

Результат определяет оператор == для левого операнда ComparisonIndex и правого операнда Rhs.ComparisonIndex.

AST · строки 539–542

```
541 Возвращает ComparisonIndex == Rhs.ComparisonIndex
```

<a id="sym-1232647"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 543 · function

```
uint32 GetTypeHash(FScriptName Name)
```

Возвращает результат GetTypeHash с аргументами Name.ComparisonIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает GetTypeHash(Name.ComparisonIndex)
```

<a id="sym-1232648"></a>

## Freeze::ApplyMemoryImageNamePatch

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 563 · prototype

```
void Freeze::ApplyMemoryImageNamePatch(void * NameDst,const FMemoryImageName & Name,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204163)

<a id="sym-1232649"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 564 · prototype

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FMemoryImageName & Object,const FTypeLayoutDesc &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204164)

<a id="sym-1232650"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 565 · prototype

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const FMemoryImageName & Object,void * OutDst)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204165)

<a id="sym-1232651"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 580 · prototype

```
FMemoryImageName::FMemoryImageName()
```

[Разбор связанной реализации](symbols-1233.md#sym-1232804)

<a id="sym-1232652"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 581 · prototype

```
FMemoryImageName::FMemoryImageName(EName Name)
```

[Разбор связанной реализации](symbols-1233.md#sym-1232805)

<a id="sym-1232653"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 582 · prototype

```
FMemoryImageName::FMemoryImageName(const FName & Name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232813) · [вариант 2](symbols-1233.md#sym-1232824)

<a id="sym-1232654"></a>

## FMemoryImageName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 584 · function

```
bool FMemoryImageName::UEOpEquals(EName Name) const
```

AST · строки 584–584

```
584 Возвращает UEOpEquals(FMemoryImageName(Name))
```

<a id="sym-1232655"></a>

## FMemoryImageName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 586 · prototype

```
bool FMemoryImageName::IsNone() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232817) · [вариант 2](symbols-1233.md#sym-1232828)

<a id="sym-1232656"></a>

## FMemoryImageName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 587 · prototype

```
FString FMemoryImageName::ToString() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204161)

<a id="sym-1232657"></a>

## FMemoryImageName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 606 · function

```
bool FMemoryImageName::UEOpEquals(FMemoryImageName Rhs) const
```

Результат определяет оператор == для левого операнда ComparisonIndex и правого операнда Rhs.ComparisonIndex.

AST · строки 606–609

```
608 Возвращает ComparisonIndex == Rhs.ComparisonIndex
```

<a id="sym-1232658"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 610 · function

```
uint32 GetTypeHash(FMemoryImageName Name)
```

Возвращает результат GetTypeHash с аргументами Name.ComparisonIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает GetTypeHash(Name.ComparisonIndex)
```

<a id="sym-1232659"></a>

## FName::GetComparisonIndex

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 638 · prototype

```
FNameEntryId FName::GetComparisonIndex() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203991)

<a id="sym-1232660"></a>

## FName::GetDisplayIndex

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 639 · prototype

```
FNameEntryId FName::GetDisplayIndex() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203992)

<a id="sym-1232661"></a>

## FName::GetComparisonIndex

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 641 · function

```
FNameEntryId FName::GetComparisonIndex() const
```

AST · строки 641–645

```
643 Вызывает checkName(IsWithinBounds(ComparisonIndex))
644 Возвращает ComparisonIndex
```

<a id="sym-1232662"></a>

## FName::GetDisplayIndex

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 647 · function

```
FNameEntryId FName::GetDisplayIndex() const
```

AST · строки 647–652

```
649 Объявляет — const FNameEntryId Index = GetDisplayIndexFast();
650 Вызывает checkName(IsWithinBounds(Index))
651 Возвращает Index
```

<a id="sym-1232663"></a>

## FName::GetNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 657 · prototype

```
int32 FName::GetNumber() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203994)

Комментарий исходника

```
This should really be named GetInternalNumber().
```

<a id="sym-1232664"></a>

## FName::SetNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 659 · prototype

```
void FName::SetNumber(const int32 NewNumber)
```

[Разбор связанной реализации](symbols-1233.md#sym-1232666)

Комментарий исходника

```
This should really be named SetInternalNumber().
```

<a id="sym-1232665"></a>

## FName::GetNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 662 · function

```
int32 FName::GetNumber() const
```

AST · строки 662–665

```
664 Возвращает Number
```

<a id="sym-1232666"></a>

## FName::SetNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 668 · function

```
void FName::SetNumber(const int32 NewInternalNumber)
```

Выполняет присваивание Number из NewInternalNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 668–671

```
670 Записывает в Number значение NewInternalNumber
```

<a id="sym-1232667"></a>

## FName::GetPlainNameString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 675 · prototype

```
FString FName::GetPlainNameString() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204023)

Комментарий исходника

```
Get name without number part as a dynamically allocated string
```

<a id="sym-1232668"></a>

## FName::GetPlainNameString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 678 · prototype

```
uint32 FName::GetPlainNameString(TCHAR (& OutName)[NAME_SIZE]) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204022)

Комментарий исходника

```
Convert name without number part into TCHAR buffer and returns string length. Doesn't allocate.
```

<a id="sym-1232669"></a>

## FName::GetPlainNameSharedString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 681 · prototype

```
UE::FSharedString FName::GetPlainNameSharedString() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204024)

Комментарий исходника

```
Get name without number part as a dynamically allocated shared string
```

<a id="sym-1232670"></a>

## FName::GetPlainANSIString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 684 · prototype

```
void FName::GetPlainANSIString(ANSICHAR (& AnsiName)[NAME_SIZE]) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204025)

Комментарий исходника

```
Copy ANSI name without number part. Must *only* be used for ANSI FNames. Doesn't allocate.
```

<a id="sym-1232671"></a>

## FName::GetPlainWIDEString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 687 · prototype

```
void FName::GetPlainWIDEString(WIDECHAR (& WideName)[NAME_SIZE]) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204026)

Комментарий исходника

```
Copy wide name without number part. Must *only* be used for wide FNames. Doesn't allocate.
```

<a id="sym-1232672"></a>

## FName::GetComparisonNameEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 689 · prototype

```
const FNameEntry * FName::GetComparisonNameEntry() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204027)

<a id="sym-1232673"></a>

## FName::GetDisplayNameEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 690 · prototype

```
const FNameEntry * FName::GetDisplayNameEntry() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204028)

<a id="sym-1232674"></a>

## FName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 697 · prototype

```
FString FName::ToString() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204029)

Комментарий исходника

```
Converts an FName to a readable format

@return String representation of the name
```

<a id="sym-1232675"></a>

## FName::ToUtf8String

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 704 · prototype

```
FUtf8String FName::ToUtf8String() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204030)

Комментарий исходника

```
Converts an FName to a readable format

@return String representation of the name
```

<a id="sym-1232676"></a>

## FName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 711 · prototype

```
void FName::ToString(FWideString & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204032)

Комментарий исходника

```
Converts an FName to a readable format, in place

@param Out String to fill with the string representation of the name
```

<a id="sym-1232677"></a>

## FName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 712 · prototype

```
void FName::ToString(FUtf8String & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204033)

<a id="sym-1232678"></a>

## FName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 719 · prototype

```
void FName::ToString(FWideStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204034)

Комментарий исходника

```
Converts an FName to a readable format, in place

@param Out StringBuilder to fill with the string representation of the name
```

<a id="sym-1232679"></a>

## FName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 720 · prototype

```
void FName::ToString(FUtf8StringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204035)

<a id="sym-1232680"></a>

## FName::GetStringLength

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 725 · prototype

```
uint32 FName::GetStringLength() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204036)

Комментарий исходника

```
Get the number of characters, excluding null-terminator, that ToString() would yield
```

<a id="sym-1232681"></a>

## FName::ToStringInternal

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 738 · prototype

```
uint32 FName::ToStringInternal(TCHAR * Out,uint32 OutSize) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204037)

Комментарий исходника

```
Internal implementation of non-allocating ToString().
OutSize is the number of valid elements in the buffer, including the null terminator. Must be > 0.
Returns the length of the string, excluding the null terminator.
```

<a id="sym-1232682"></a>

## FName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 749 · function

```
uint32 FName::ToString(TCHAR (& Out)[N]) const
```

AST · строки 749–756

```
751 Вызывает UE_STATIC_DEPRECATE(5.6, N < StringBufferSize, "FName::ToString(TCHAR (&Out)[N]) requires a buffer of size of at least FName::StringBufferSize. " "Use ToStringTruncate() if a smaller buffer is required and it is safe for the returned string to be truncated.")
755 Возвращает ToStringInternal(Out, N)
```

<a id="sym-1232683"></a>

## FName::ToStringTruncate

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 766 · function

```
uint32 FName::ToStringTruncate(TCHAR * Out,uint32 OutSize) const
```

Возвращает результат ToStringInternal с аргументами Out, OutSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает ToStringInternal(Out, OutSize)
```

<a id="sym-1232684"></a>

## FName::ToStringTruncate

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 772 · function

```
uint32 FName::ToStringTruncate(TCHAR (& Out)[N]) const
```

AST · строки 772–776

```
774 Операция — static_assert(N > 0, "Out buffer must have at least one element.");
775 Возвращает ToStringTruncate(Out, N)
```

<a id="sym-1232685"></a>

## FName::AppendString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 783 · prototype

```
void FName::AppendString(FWideString & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204038)

Комментарий исходника

```
Converts an FName to a readable format, in place, appending to an existing string (ala GetFullName)

@param Out String to append with the string representation of the name
```

<a id="sym-1232686"></a>

## FName::AppendString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 784 · prototype

```
void FName::AppendString(FUtf8String & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204039)

<a id="sym-1232687"></a>

## FName::AppendString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 791 · prototype

```
void FName::AppendString(FWideStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204041)

Комментарий исходника

```
Converts an FName to a readable format, in place, appending to an existing string (ala GetFullName)

@param Out StringBuilder to append with the string representation of the name
```

<a id="sym-1232688"></a>

## FName::AppendString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 792 · prototype

```
void FName::AppendString(FUtf8StringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204042)

<a id="sym-1232689"></a>

## FName::TryAppendAnsiString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 801 · prototype

```
bool FName::TryAppendAnsiString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204043)

Комментарий исходника

```
Converts an ANSI FName to a readable format appended to the string builder.

@param Out A string builder to write the readable representation of the name into.

@return Whether the string is ANSI. A return of false indicates that the string was wide and was not written.
```

<a id="sym-1232690"></a>

## FName::IsEqual

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 806 · prototype

```
bool FName::IsEqual(const FName & Other,const ENameCase CompareMethod=ENameCase::IgnoreCase,const bool bCompareNumber=true) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232818) · [вариант 2](symbols-1233.md#sym-1232829)

Комментарий исходника

```
Check to see if this FName matches the other FName, potentially also checking for any case variations
```

<a id="sym-1232691"></a>

## FName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 808 · function

```
bool FName::UEOpEquals(FName Other) const
```

AST · строки 808–811

```
810 Возвращает ToUnstableInt() == Other.ToUnstableInt()
```

<a id="sym-1232692"></a>

## FName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 814 · function

```
bool FName::UEOpEquals(FIntrusiveUnsetOptionalState I) const
```

Результат определяет оператор == для левого операнда ComparisonIndex и правого операнда I.

AST · строки 814–817

```
816 Возвращает ComparisonIndex == I
```

<a id="sym-1232693"></a>

## FName::FastLess

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 820 · function

```
bool FName::FastLess(const FName & Other) const
```

AST · строки 820–823

```
822 Возвращает CompareIndexes(Other) < 0
```

<a id="sym-1232694"></a>

## FName::LexicalLess

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 826 · function

```
bool FName::LexicalLess(const FName & Other) const
```

AST · строки 826–829

```
828 Возвращает Compare(Other) < 0
```

<a id="sym-1232695"></a>

## FName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 832 · function

```
bool FName::IsNone() const
```

AST · строки 832–839

```
834 Ветка препроцессора — #if !WITH_CASE_PRESERVING_NAME
835   Возвращает ToUnstableInt() == 0
836   Ветка препроцессора — #else
837     Возвращает ComparisonIndex.IsNone() && GetNumber() == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1232696"></a>

## FName::IsValid

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 847 · function

```
bool FName::IsValid() const
```

Возвращает результат IsWithinBounds с аргументами ComparisonIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–847

```
847 Возвращает IsWithinBounds(ComparisonIndex)
```

<a id="sym-1232697"></a>

## FName::IsValidIndexFast

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 850 · function

```
bool FName::IsValidIndexFast() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–850

```
850 Возвращает IsValid()
```

<a id="sym-1232698"></a>

## FName::IsValidInternalNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 859 · function

```
bool FName::IsValidInternalNumber(int32 InInternalNumber)
```

Результат определяет оператор >= для левого операнда InInternalNumber и правого операнда NAME_NO_NUMBER_INTERNAL.

AST · строки 859–862

```
861 Возвращает InInternalNumber >= NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1232699"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 874 · prototype

```
bool FName::IsValidXName(const FName InName,const FString & InInvalidChars,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204049)

Комментарий исходника

```
Checks to see that a given name-like string follows the rules that Unreal requires.

@param	InName			String containing the name to test.
@param	InInvalidChars	The set of invalid characters that the name cannot contain.
@param	OutReason		If the check fails, this string is filled in with the reason why.
@param	InErrorCtx		Error context information to show in the error message (default is "Name").

@return	true if the name is valid
```

<a id="sym-1232700"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 875 · prototype

```
bool FName::IsValidXName(const TCHAR * InName,const FString & InInvalidChars,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204050)

<a id="sym-1232701"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 876 · prototype

```
bool FName::IsValidXName(const FString & InName,const FString & InInvalidChars,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204051)

<a id="sym-1232702"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 877 · prototype

```
bool FName::IsValidXName(const FStringView & InName,const FString & InInvalidChars,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204052)

<a id="sym-1232703"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 888 · function

```
bool FName::IsValidXName(const FString & InInvalidChars,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr) const
```

Возвращает результат IsValidXName с аргументами *this, InInvalidChars, OutReason, InErrorCtx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–891

```
890 Возвращает IsValidXName(*this, InInvalidChars, OutReason, InErrorCtx)
```

<a id="sym-1232704"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 892 · prototype

```
bool FName::IsValidXName() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204047)

<a id="sym-1232705"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 902 · function

```
bool FName::IsValidXName(FText & OutReason,const FString & InInvalidChars) const
```

Возвращает результат IsValidXName с аргументами *this, InInvalidChars, &OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает IsValidXName(*this, InInvalidChars, &OutReason)
```

<a id="sym-1232706"></a>

## FName::IsValidXName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 906 · prototype

```
bool FName::IsValidXName(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204048)

<a id="sym-1232707"></a>

## FName::IsValidObjectName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 915 · prototype

```
bool FName::IsValidObjectName(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204053)

Комментарий исходника

```
Takes an FName and checks to see that it follows the rules that Unreal requires for object names.

@param	OutReason		If the check fails, this string is filled in with the reason why.

@return	true if the name is valid
```

<a id="sym-1232708"></a>

## FName::IsValidGroupName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 925 · prototype

```
bool FName::IsValidGroupName(FText & OutReason,bool bIsGroupName=false) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204054)

Комментарий исходника

```
Takes an FName and checks to see that it follows the rules that Unreal requires for package or group names.

@param	OutReason		If the check fails, this string is filled in with the reason why.
@param	bIsGroupName	if true, check legality for a group name, else check legality for a package name

@return	true if the name is valid
```

<a id="sym-1232709"></a>

## FName::SanitizeWhitespace

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 935 · prototype

```
FString FName::SanitizeWhitespace(const FString & FNameString)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204055)

Комментарий исходника

```
Printing FNames in logging or on screen can be problematic when they contain Whitespace characters such as \n and \r,
so this will return an FName based upon the calling FName, but with any Whitespace characters potentially problematic for
showing in a log or on screen omitted.

@return the new FName based upon the calling FName, but with any Whitespace characters potentially problematic for
showing in a log or on screen omitted.
```

<a id="sym-1232710"></a>

## FName::Compare

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 943 · prototype

```
int32 FName::Compare(const FName & Other) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204020)

Комментарий исходника

```
Compares name to passed in one. Sort is alphabetical ascending.

@param	Other	Name to compare this against
@return	< 0 is this < Other, 0 if this == Other, > 0 if this > Other
```

<a id="sym-1232711"></a>

## FName::CompareSensitive

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 951 · prototype

```
int32 FName::CompareSensitive(const FName & Other) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204021)

Комментарий исходника

```
Compares name to passed in one. Sort is case-sensitive and alphabetical ascending.

@param	Other	Name to compare this against
@return	< 0 is this < Other, 0 if this == Other, > 0 if this > Other
```

<a id="sym-1232712"></a>

## FName::CompareIndexes

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 959 · function

```
int32 FName::CompareIndexes(const FName & Other) const
```

AST · строки 959–971

```
961 Если (int32 ComparisonDiff = ComparisonIndex.CompareFast(Other.ComparisonIndex))
963   Возвращает ComparisonDiff
966 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
967   Возвращает 0
968   Ветка препроцессора — #else //UE_FNAME_OUTLINE_NUMBER
969     Возвращает GetNumber() - Other.GetNumber()
```

<a id="sym-1232713"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 978 · function

```
FName::FName(EName Ename)
```

AST · строки 978–978

```
978 Пустое тело функции.
```

<a id="sym-1232714"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 986 · function

```
FName::FName(EName Ename,int32 InInternalNumber)
```

AST · строки 986–989

```
988 Пустое тело функции.
```

<a id="sym-1232715"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 998 · function

```
FName::FName(FName Other,int32 InInternalNumber)
```

Границы Ctags · строки 998–1001

```
1000 Пустое тело функции.
```

<a id="sym-1232716"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1007 · function

```
FName::FName(FNameEntryId InComparisonIndex,FNameEntryId InDisplayIndex,int32 InInternalNumber)
```

AST · строки 1007–1010

```
1009 Пустое тело функции.
```

<a id="sym-1232717"></a>

## FName::GetComparisonIdFromDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1013 · prototype

```
FNameEntryId FName::GetComparisonIdFromDisplayId(FNameEntryId DisplayId)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203990)

<a id="sym-1232718"></a>

## FName::GetComparisonIdFromDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1015 · function

```
FNameEntryId FName::GetComparisonIdFromDisplayId(FNameEntryId DisplayId)
```

AST · строки 1015–1015

```
1015 Возвращает DisplayId
```

<a id="sym-1232719"></a>

## FName::CreateFromDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1021 · function

```
FName FName::CreateFromDisplayId(FNameEntryId DisplayId,int32 InInternalNumber)
```

AST · строки 1021–1027

```
1023 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
1024   Вызывает checkSlow(ResolveEntry(DisplayId)->IsNumbered() == false)
1026 Возвращает FName(GetComparisonIdFromDisplayId(DisplayId), DisplayId, InInternalNumber)
```

<a id="sym-1232720"></a>

## FName::FindNumberedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1030 · prototype

```
FName FName::FindNumberedName(FNameEntryId DisplayId,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203993)

<a id="sym-1232721"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1036 · function

```
FName::FName()
```

Границы Ctags · строки 1036–1041

```
1040 Пустое тело функции.
```

<a id="sym-1232722"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1046 · function

```
FName::FName(ENoInit)
```

AST · строки 1046–1051

```
1047 Инициализирует — : ComparisonIndex(NoInit) #if WITH_CASE_PRESERVING_NAME , DisplayIndex(NoInit)
1051 Пустое тело функции.
```

<a id="sym-1232723"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1054 · function

```
FName::FName(FIntrusiveUnsetOptionalState I)
```

AST · строки 1054–1063

```
1055 Инициализирует — : ComparisonIndex(I) #if !UE_FNAME_OUTLINE_NUMBER , Number(NAME_NO_NUMBER_INTERNAL) #endif #if WITH_CASE_PRESERVING_NAME , DisplayIndex(I)
1062 Пустое тело функции.
```

<a id="sym-1232724"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1065 · prototype

```
FName::FName(FMinimalName InName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232808) · [вариант 2](symbols-1233.md#sym-1232819)

Употребления имени в той же области · [строка 3901](symbols-1205.md#sym-1204046) · [строка 1026](symbols-1233.md#sym-1232719)

<a id="sym-1232725"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1066 · prototype

```
FName::FName(FScriptName InName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232809) · [вариант 2](symbols-1233.md#sym-1232820)

Употребления имени в той же области · [строка 3901](symbols-1205.md#sym-1204046) · [строка 1026](symbols-1233.md#sym-1232719)

<a id="sym-1232726"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1067 · prototype

```
FName::FName(FMemoryImageName InName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1233.md#sym-1232810) · [вариант 2](symbols-1233.md#sym-1232821)

Употребления имени в той же области · [строка 3901](symbols-1205.md#sym-1204046) · [строка 1026](symbols-1233.md#sym-1232719)

<a id="sym-1232727"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1079 · prototype

```
FName::FName(const WIDECHAR * Name)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203998)

Комментарий исходника

```
Create an FName. If FindType is FNAME_Find, and the name 
doesn't already exist, then the name will be NAME_None.
The check for existance or not depends on UE_FNAME_OUTLINE_NUMBER.
When UE_FNAME_OUTLINE_NUMBER is 0, we only check for the string part.
When UE_FNAME_OUTLINE_NUMBER is 1, we check for whole name including the number.

@param Name			Value for the string portion of the name
@param FindType		Action to take (see EFindName, default is FNAME_Add)
```

<a id="sym-1232728"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1080 · prototype

```
FName::FName(const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203999)

<a id="sym-1232729"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1081 · prototype

```
FName::FName(const UTF8CHAR * Name)
```

[Разбор связанной реализации](symbols-1204.md#sym-1204000)

<a id="sym-1232730"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1083 · prototype

```
FName::FName(const WIDECHAR * Name,EFindName FindType)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204001)

<a id="sym-1232731"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1084 · prototype

```
FName::FName(const ANSICHAR * Name,EFindName FindType)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204002)

<a id="sym-1232732"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1085 · prototype

```
FName::FName(const UTF8CHAR * Name,EFindName FindType)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204003)

<a id="sym-1232733"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1088 · prototype

```
FName::FName(int32 Len,const WIDECHAR * Name,EFindName FindType=FNAME_Add)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204004)

Комментарий исходника

```
Create FName from non-null string with known length
```

<a id="sym-1232734"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1089 · prototype

```
FName::FName(int32 Len,const ANSICHAR * Name,EFindName FindType=FNAME_Add)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204005)

<a id="sym-1232735"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1090 · prototype

```
FName::FName(int32 Len,const UTF8CHAR * Name,EFindName FindType=FNAME_Add)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204006)

<a id="sym-1232736"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1092 · function

```
FName::FName(TStringView<ANSICHAR> View,EFindName FindType=FNAME_Add)
```

AST · строки 1092–1096

```
1093 Инициализирует — : FName(NoInit)
1095 Записывает в *this значение FName(View.Len(), View.GetData(), FindType)
```

<a id="sym-1232737"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1097 · function

```
FName::FName(TStringView<WIDECHAR> View,EFindName FindType=FNAME_Add)
```

AST · строки 1097–1101

```
1098 Инициализирует — : FName(NoInit)
1100 Записывает в *this значение FName(View.Len(), View.GetData(), FindType)
```

<a id="sym-1232738"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1102 · function

```
FName::FName(TStringView<UTF8CHAR> View,EFindName FindType=FNAME_Add)
```

AST · строки 1102–1106

```
1103 Инициализирует — : FName(NoInit)
1105 Записывает в *this значение FName(View.Len(), View.GetData(), FindType)
```

<a id="sym-1232739"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1116 · prototype

```
FName::FName(const WIDECHAR * Name,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204007)

Комментарий исходника

```
Create an FName. Will add the string to the name table if it does not exist.
When UE_FNAME_OUTLINE_NUMBER is set, will also add the combination of base string and number to the name table if it doesn't exist.

@param Name Value for the string portion of the name
@param InInternalNumber Value for the number portion of the name, in internal format
```

<a id="sym-1232740"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1117 · prototype

```
FName::FName(const ANSICHAR * Name,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204008)

<a id="sym-1232741"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1118 · prototype

```
FName::FName(const UTF8CHAR * Name,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204009)

<a id="sym-1232742"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1119 · prototype

```
FName::FName(int32 Len,const WIDECHAR * Name,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204010)

<a id="sym-1232743"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1120 · prototype

```
FName::FName(int32 Len,const ANSICHAR * Name,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204011)

<a id="sym-1232744"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1121 · prototype

```
FName::FName(int32 Len,const UTF8CHAR * Name,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204012)

<a id="sym-1232745"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1123 · function

```
FName::FName(TStringView<ANSICHAR> View,int32 InInternalNumber)
```

AST · строки 1123–1127

```
1124 Инициализирует — : FName(NoInit)
1126 Записывает в *this значение FName(View.Len(), View.GetData(), InInternalNumber)
```

<a id="sym-1232746"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1128 · function

```
FName::FName(TStringView<WIDECHAR> View,int32 InInternalNumber)
```

AST · строки 1128–1132

```
1129 Инициализирует — : FName(NoInit)
1131 Записывает в *this значение FName(View.Len(), View.GetData(), InInternalNumber)
```

<a id="sym-1232747"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1133 · function

```
FName::FName(TStringView<UTF8CHAR> View,int32 InInternalNumber)
```

AST · строки 1133–1137

```
1134 Инициализирует — : FName(NoInit)
1136 Записывает в *this значение FName(View.Len(), View.GetData(), InInternalNumber)
```

<a id="sym-1232748"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1146 · prototype

```
FName::FName(const TCHAR * Name,int32 InInternalNumber,bool bSplitName)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204013)

Комментарий исходника

```
Create an FName.

@param Name Value for the string portion of the name
@param InInternalNumber Value for the number portion of the name, in internal format
@param bSplitName true if the trailing number should be split from the name when Number == NAME_NO_NUMBER_INTERNAL, or false to always use the name as-is
```

<a id="sym-1232749"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1153 · prototype

```
FName::FName(const FNameEntrySerialized & LoadedEntry)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204014)

Комментарий исходника

```
Constructor used by FLinkerLoad when loading its name table; Creates an FName with an instance
number of 0 that does not attempt to split the FName into string and number portions. Also,
this version skips calculating the hashes of the names if possible
```

<a id="sym-1232750"></a>

## FName::DisplayHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1155 · prototype

```
void FName::DisplayHash(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204045)

<a id="sym-1232751"></a>

## FName::SafeString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1156 · prototype

```
FString FName::SafeString(FNameEntryId InDisplayIndex,int32 InstanceNumber=NAME_NO_NUMBER_INTERNAL)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204046)

<a id="sym-1232752"></a>

## FName::Reserve

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1158 · prototype

```
void FName::Reserve(uint32 NumBytes,uint32 NumNames)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203951)

<a id="sym-1232753"></a>

## FName::GetNameEntryMemorySize

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1163 · prototype

```
int64 FName::GetNameEntryMemorySize()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203952)

Комментарий исходника

```
@return Size of all name entries.
```

<a id="sym-1232754"></a>

## FName::GetNameEntryMemoryEstimatedAvailable

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1168 · prototype

```
int64 FName::GetNameEntryMemoryEstimatedAvailable()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203953)

Комментарий исходника

```
@return Estimated remaining size the name entry table is willing to allocate.
```

<a id="sym-1232755"></a>

## FName::GetNameTableMemorySize

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1173 · prototype

```
int64 FName::GetNameTableMemorySize()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203954)

Комментарий исходника

```
@return Size of Name Table object as a whole
```

<a id="sym-1232756"></a>

## FName::GetNumAnsiNames

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1178 · prototype

```
int32 FName::GetNumAnsiNames()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203955)

Комментарий исходника

```
@return number of ansi names in name table
```

<a id="sym-1232757"></a>

## FName::GetNumWideNames

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1183 · prototype

```
int32 FName::GetNumWideNames()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203956)

Комментарий исходника

```
@return number of wide names in name table
```

<a id="sym-1232758"></a>

## FName::GetNumNumberedNames

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1189 · prototype

```
int32 FName::GetNumNumberedNames()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203957)

Комментарий исходника

```
@return number of numbered names in name table
```

<a id="sym-1232759"></a>

## FName::DebugDump

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1192 · prototype

```
TArray<const FNameEntry * > FName::DebugDump()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203958)

<a id="sym-1232760"></a>

## FName::GetEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1194 · prototype

```
FNameEntry const * FName::GetEntry(EName Ename)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203959)

<a id="sym-1232761"></a>

## FName::GetEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1195 · prototype

```
FNameEntry const * FName::GetEntry(FNameEntryId Id)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203960)

<a id="sym-1232762"></a>

## FName::TraceName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1198 · prototype

```
UE::Trace::FEventRef32 FName::TraceName(const FName & Name)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203961)

<a id="sym-1232763"></a>

## FName::TraceNamesOnConnection

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1199 · prototype

```
void FName::TraceNamesOnConnection()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203962)

<a id="sym-1232764"></a>

## FName::AutoTest

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1205 · function

```
void FName::AutoTest()
```

AST · строки 1205–1207

```
1206 Пустое тело функции.
```

<a id="sym-1232765"></a>

## FName::NameToDisplayString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1218 · prototype

```
FString FName::NameToDisplayString(const FString & InDisplayName,const bool bIsBool)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203963)

Комментарий исходника

```
Takes a string and breaks it down into a human readable string.
For example - "bCreateSomeStuff" becomes "Create Some Stuff?" and "DrawScale3D" becomes "Draw Scale 3D".

@param	InDisplayName	[In, Out] The name to sanitize
@param	bIsBool				True if the name is a bool

@return	the sanitized version of the display name
```

<a id="sym-1232766"></a>

## FName::AddNameToDisplayStringExemption

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1225 · prototype

```
void FName::AddNameToDisplayStringExemption(const FString & InExemption)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203964)

Комментарий исходника

```
Add/remove an exemption to the formatting applied by NameToDisplayString.
Example: exempt the compound word "MetaHuman" to ensure its not reformatted
as "Meta Human".
```

<a id="sym-1232767"></a>

## FName::RemoveNameToDisplayStringExemption

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1226 · prototype

```
void FName::RemoveNameToDisplayStringExemption(const FString & InExemption)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203965)

<a id="sym-1232768"></a>

## FName::ToEName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1229 · prototype

```
const EName * FName::ToEName() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203966)

Комментарий исходника

```
Get the EName that this FName represents or nullptr
```

<a id="sym-1232769"></a>

## FName::TearDown

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1236 · prototype

```
void FName::TearDown()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204085)

Комментарий исходника

```
Tear down system and free all allocated memory 

FName must not be used after teardown
```

<a id="sym-1232770"></a>

## FName::ToUnstableInt

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1240 · function

```
uint64 FName::ToUnstableInt() const
```

Возвращает результат ComparisonIndex.ToUnstableInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1243

```
1242 Возвращает ComparisonIndex.ToUnstableInt()
```

<a id="sym-1232771"></a>

## FName::ToUnstableInt

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1245 · function

```
uint64 FName::ToUnstableInt() const
```

AST · строки 1245–1254

```
1247 Операция — static_assert(STRUCT_OFFSET(FName, ComparisonIndex) == 0);
1248 Операция — static_assert(STRUCT_OFFSET(FName, Number) == 4);
1249 Операция — static_assert((STRUCT_OFFSET(FName, Number) + sizeof(Number)) == sizeof(uint64));
1251 Объявляет — uint64 Out = 0;
1252 Вызывает FMemory::Memcpy(&Out, this, sizeof(uint64))
1253 Возвращает Out
```

<a id="sym-1232772"></a>

## FName::AppendStringInternal

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1281 · prototype

```
void FName::AppendStringInternal(StringBufferType & Out) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3832](symbols-1205.md#sym-1204041) · [строка 3837](symbols-1205.md#sym-1204042)

<a id="sym-1232773"></a>

## FName::CompareInternal

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1284 · prototype

```
int32 FName::CompareInternal(const FName & Other) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204019)

<a id="sym-1232774"></a>

## FName::GetDisplayIndexFast

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1286 · function

```
FNameEntryId FName::GetDisplayIndexFast() const
```

AST · строки 1286–1293

```
1288 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1289   Возвращает DisplayIndex
1290   Ветка препроцессора — #else
1291     Возвращает ComparisonIndex
```

<a id="sym-1232775"></a>

## FName::GetComparisonIndexInternal

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1296 · function

```
FNameEntryId FName::GetComparisonIndexInternal() const
```

AST · строки 1296–1299

```
1298 Возвращает ComparisonIndex
```

<a id="sym-1232776"></a>

## FName::GetDisplayIndexInternal

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1302 · function

```
FNameEntryId FName::GetDisplayIndexInternal() const
```

AST · строки 1302–1309

```
1304 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1305   Возвращает DisplayIndex
1306   Ветка препроцессора — #else // WITH_CASE_PRESERVING_NAME
1307     Возвращает ComparisonIndex
```

<a id="sym-1232777"></a>

## FName::ResolveEntry

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1312 · prototype

```
const FNameEntry * FName::ResolveEntry(FNameEntryId LookupId)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203996)

Комментарий исходника

```
Resolve the entry directly referred to by LookupId
```

<a id="sym-1232778"></a>

## FName::ResolveEntryRecursive

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1314 · prototype

```
const FNameEntry * FName::ResolveEntryRecursive(FNameEntryId LookupId)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203997)

Комментарий исходника

```
Recursively resolve through the entry referred to by LookupId to reach the allocated string entry, in the case of UE_FNAME_OUTLINE_NUMBER=1
```

<a id="sym-1232779"></a>

## FName::IsWithinBounds

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1316 · prototype

```
bool FName::IsWithinBounds(FNameEntryId Id)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203967)

<a id="sym-1232780"></a>

## FName::CreateNumberedName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1320 · prototype

```
FName FName::CreateNumberedName(FNameEntryId ComparisonId,FNameEntryId DisplayId,int32 InInternalNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204083)

<a id="sym-1232781"></a>

## FName::CreateNumberedNameIfNecessary

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1323 · function

```
FName FName::CreateNumberedNameIfNecessary(FNameEntryId ComparisonId,FNameEntryId DisplayId,int32 InInternalNumber)
```

AST · строки 1323–1350

```
1325 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
1326   Если (InInternalNumber != NAME_NO_NUMBER_INTERNAL)
1329     Возвращает CreateNumberedName(ComparisonId, DisplayId, InInternalNumber)
1332   Ветка препроцессора — #if DO_CHECK
1333     Если (!IsValidInternalNumber(InInternalNumber))
1335       Вызывает ReportInvalidInternalNumber(ComparisonId, InInternalNumber)
1341 Объявляет — FName Out;
1342 Записывает в Out.ComparisonIndex значение ComparisonId
1343 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1344   Записывает в Out.DisplayIndex значение DisplayId
1346 Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
1347   Записывает в Out.Number значение InInternalNumber
1349 Возвращает Out
```

<a id="sym-1232782"></a>

## FName::CreateNumberedNameIfNecessary

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1352 · function

```
UE_REWRITE FName FName::CreateNumberedNameIfNecessary(FNameEntryId ComparisonId,int32 InInternalNumber)
```

Возвращает результат CreateNumberedNameIfNecessary с аргументами ComparisonId, ComparisonId, InInternalNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает CreateNumberedNameIfNecessary(ComparisonId, ComparisonId, InInternalNumber)
```

<a id="sym-1232783"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1358 · prototype

```
bool FName::Equals(FName A,FName B)
```

Явное объявление · строки 1358–1358

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232784"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1359 · prototype

```
bool FName::Equals(FName A,FAnsiStringView B)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204015)

<a id="sym-1232785"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1360 · prototype

```
bool FName::Equals(FName A,FWideStringView B)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204016)

<a id="sym-1232786"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1361 · prototype

```
bool FName::Equals(FName A,const ANSICHAR * B)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204017)

<a id="sym-1232787"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1362 · prototype

```
bool FName::Equals(FName A,const WIDECHAR * B)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204018)

<a id="sym-1232788"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1364 · function

```
bool FName::Equals(FName A,EName B)
```

AST · строки 1364–1370

```
1369 Возвращает A == FName(B)
```

<a id="sym-1232789"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1373 · function

```
bool FName::Equals(FName A,FMinimalName B)
```

AST · строки 1373–1376

```
1375 Возвращает A.GetComparisonIndexInternal() == B.Index
```

<a id="sym-1232790"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1377 · function

```
bool FName::Equals(FName A,FScriptName B)
```

AST · строки 1377–1380

```
1379 Возвращает A.GetComparisonIndexInternal() == B.ComparisonIndex
```

<a id="sym-1232791"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1381 · function

```
bool FName::Equals(FName A,FMemoryImageName B)
```

AST · строки 1381–1384

```
1383 Возвращает A.GetComparisonIndexInternal() == B.ComparisonIndex
```

<a id="sym-1232792"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1385 · function

```
uint32 GetTypeHash(FName Name)
```

AST · строки 1385–1388

```
1387 Возвращает GetTypeHash(Name.GetComparisonIndexInternal())
```

<a id="sym-1232793"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1390 · function

```
bool FName::Equals(FName A,FMinimalName B)
```

AST · строки 1390–1393

```
1392 Возвращает A.GetComparisonIndex() == B.Index && A.GetNumber() == B.Number
```

<a id="sym-1232794"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1394 · function

```
bool FName::Equals(FName A,FScriptName B)
```

AST · строки 1394–1397

```
1396 Возвращает A.GetComparisonIndex() == B.ComparisonIndex && A.GetNumber() == B.Number
```

<a id="sym-1232795"></a>

## FName::Equals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1398 · function

```
bool FName::Equals(FName A,FMemoryImageName B)
```

AST · строки 1398–1401

```
1400 Возвращает A.GetComparisonIndex() == B.ComparisonIndex && A.GetNumber() == B.Number
```

<a id="sym-1232796"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1402 · function

```
uint32 GetTypeHash(FName Name)
```

AST · строки 1402–1405

```
1404 Возвращает GetTypeHashWithNumber(Name.GetComparisonIndex(), Name.GetNumber())
```

<a id="sym-1232797"></a>

## FName::ReportInvalidInternalNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1409 · prototype

```
void FName::ReportInvalidInternalNumber(FNameEntryId ComparisonId,int32 InternalNumber)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203968)

<a id="sym-1232798"></a>

## FName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1414 · function

```
decltype(FName::Equals (* this,Rhs)) FName::UEOpEquals(T Rhs) const
```

Возвращает результат FName::Equals с аргументами *this, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1414–1417

```
1416 Возвращает FName::Equals(*this, Rhs)
```

<a id="sym-1232799"></a>

## Freeze::ApplyMemoryImageNamePatch

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1443 · prototype

```
void Freeze::ApplyMemoryImageNamePatch(void * NameDst,const FMemoryImageName & Name,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204163)

<a id="sym-1232800"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1445 · prototype

```
uint32 Freeze::IntrinsicAppendHash(const FMemoryImageName * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204162)

<a id="sym-1232801"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1446 · prototype

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FMemoryImageName & Object,const FTypeLayoutDesc &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204164)

<a id="sym-1232802"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1447 · prototype

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const FMemoryImageName & Object,void * OutDst)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204165)

<a id="sym-1232803"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1448 · prototype

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FScriptName & Object,const FTypeLayoutDesc &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204166)

<a id="sym-1232804"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1451 · function

```
FMemoryImageName::FMemoryImageName()
```

AST · строки 1451–1465

```
1454 Операция — static_assert(sizeof(FMemoryImageName) == sizeof(Freeze::TMemoryImageNameLayout<WITH_CASE_PRESERVING_NAME>));
1455 Операция — static_assert(STRUCT_OFFSET(FMemoryImageName, ComparisonIndex) == STRUCT_OFFSET(Freeze::TMemoryImageNameLayout<WITH_CASE_PRESERVING_NAME>, ComparisonIndex));
1456 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
1457   Операция — static_assert(STRUCT_OFFSET(FMemoryImageName, Dummy) == STRUCT_OFFSET(Freeze::TMemoryImageNameLayout<WITH_CASE_PRESERVING_NAME>, NumberOrDummy));
1458   Ветка препроцессора — #else
1459     Операция — static_assert(STRUCT_OFFSET(FMemoryImageName, Number) == STRUCT_OFFSET(Freeze::TMemoryImageNameLayout<WITH_CASE_PRESERVING_NAME>, NumberOrDummy));
1461 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1462   Операция — static_assert(STRUCT_OFFSET(FMemoryImageName, DisplayIndex) == STRUCT_OFFSET(Freeze::TMemoryImageNameLayout<WITH_CASE_PRESERVING_NAME>, DisplayIndex));
```

<a id="sym-1232805"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1467 · function

```
FMemoryImageName::FMemoryImageName(EName Name)
```

AST · строки 1467–1470

```
1469 Пустое тело функции.
```

<a id="sym-1232806"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1472 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FMemoryImageName)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1232807"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1473 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FScriptName)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1232808"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1477 · function

```
FName::FName(FMinimalName InName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1477–1483

```
1482 Пустое тело функции.
```

<a id="sym-1232809"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1485 · function

```
FName::FName(FScriptName InName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1485–1492

```
1490 Пустое тело функции.
```

<a id="sym-1232810"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1494 · function

```
FName::FName(FMemoryImageName InName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1494–1500

```
1499 Пустое тело функции.
```

<a id="sym-1232811"></a>

## FMinimalName::FMinimalName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1502 · function

```
FMinimalName::FMinimalName(const FName & Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1502–1505

```
1504 Пустое тело функции.
```

<a id="sym-1232812"></a>

## FScriptName::FScriptName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1507 · function

```
FScriptName::FScriptName(const FName & Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1507–1513

```
1512 Пустое тело функции.
```

<a id="sym-1232813"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1515 · function

```
FMemoryImageName::FMemoryImageName(const FName & Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1515–1521

```
1520 Пустое тело функции.
```

<a id="sym-1232814"></a>

## FMinimalName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1523 · function

```
bool FMinimalName::IsNone() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Возвращает результат Index.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1526

```
1525 Возвращает Index.IsNone()
```

<a id="sym-1232815"></a>

## FMinimalName::UEOpLessThan

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1528 · function

```
bool FMinimalName::UEOpLessThan(FMinimalName Rhs) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Результат определяет оператор < для левого операнда Index и правого операнда Rhs.Index.

AST · строки 1528–1531

```
1530 Возвращает Index < Rhs.Index
```

<a id="sym-1232816"></a>

## FScriptName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1533 · function

```
bool FScriptName::IsNone() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Возвращает результат ComparisonIndex.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1533–1536

```
1535 Возвращает ComparisonIndex.IsNone()
```

<a id="sym-1232817"></a>

## FMemoryImageName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1538 · function

```
bool FMemoryImageName::IsNone() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

Возвращает результат ComparisonIndex.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1538–1541

```
1540 Возвращает ComparisonIndex.IsNone()
```

<a id="sym-1232818"></a>

## FName::IsEqual

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1543 · function

```
bool FName::IsEqual(const FName & Rhs,const ENameCase CompareMethod,const bool bCompareNumber) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER
```

AST · строки 1543–1548

```
1545 Возвращает bCompareNumber ? (CompareMethod == ENameCase::IgnoreCase ? GetComparisonIndexInternal() == Rhs.GetComparisonIndexInternal() : GetDisplayIndexInternal() == Rhs.GetDisplayIndexInternal()) : // Unresolved indices include the number, are stored in instances (CompareMethod == ENameCase::IgnoreCase ? GetComparisonIndex() == Rhs.GetComparisonIndex() : GetDisplayIndex() == Rhs.GetDisplayIndex())
```

<a id="sym-1232819"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1552 · function

```
FName::FName(FMinimalName InName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1552–1559

```
1558 Пустое тело функции.
```

<a id="sym-1232820"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1561 · function

```
FName::FName(FScriptName InName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1561–1568

```
1567 Пустое тело функции.
```

<a id="sym-1232821"></a>

## FName::FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1570 · function

```
FName::FName(FMemoryImageName InName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1570–1577

```
1576 Пустое тело функции.
```

<a id="sym-1232822"></a>

## FMinimalName::FMinimalName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1579 · function

```
FMinimalName::FMinimalName(const FName & Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1579–1583

```
1582 Пустое тело функции.
```

<a id="sym-1232823"></a>

## FScriptName::FScriptName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1585 · function

```
FScriptName::FScriptName(const FName & Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1585–1592

```
1591 Пустое тело функции.
```

<a id="sym-1232824"></a>

## FMemoryImageName::FMemoryImageName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1594 · function

```
FMemoryImageName::FMemoryImageName(const FName & Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

Границы Ctags · строки 1594–1601

```
1600 Пустое тело функции.
```

<a id="sym-1232825"></a>

## FMinimalName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1603 · function

```
bool FMinimalName::IsNone() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

AST · строки 1603–1606

```
1605 Возвращает Index.IsNone() && Number == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1232826"></a>

## FMinimalName::UEOpLessThan

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1608 · function

```
bool FMinimalName::UEOpLessThan(FMinimalName Rhs) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

AST · строки 1608–1611

```
1610 Возвращает Index == Rhs.Index ? Number < Rhs.Number : Index < Rhs.Index
```

<a id="sym-1232827"></a>

## FScriptName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1613 · function

```
bool FScriptName::IsNone() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

AST · строки 1613–1616

```
1615 Возвращает ComparisonIndex.IsNone() && Number == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1232828"></a>

## FMemoryImageName::IsNone

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1618 · function

```
bool FMemoryImageName::IsNone() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

AST · строки 1618–1621

```
1620 Возвращает ComparisonIndex.IsNone() && Number == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1232829"></a>

## FName::IsEqual

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1624 · function

```
bool FName::IsEqual(const FName & Rhs,const ENameCase CompareMethod,const bool bCompareNumber) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FNAME_OUTLINE_NUMBER → #else // UE_FNAME_OUTLINE_NUMBER
```

AST · строки 1624–1628

```
1626 Возвращает ((CompareMethod == ENameCase::IgnoreCase) ? GetComparisonIndex() == Rhs.GetComparisonIndex() : GetDisplayIndexFast() == Rhs.GetDisplayIndexFast()) && (!bCompareNumber || GetNumber() == Rhs.GetNumber())
```

<a id="sym-1232830"></a>

## MinimalNameToName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1631 · function

```
FName MinimalNameToName(FMinimalName InName)
```

Возвращает результат FName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1631–1634

```
1633 Возвращает FName(InName)
```

<a id="sym-1232831"></a>

## ScriptNameToName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1636 · function

```
FName ScriptNameToName(FScriptName InName)
```

Возвращает результат FName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1636–1639

```
1638 Возвращает FName(InName)
```

<a id="sym-1232832"></a>

## NameToMinimalName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1641 · function

```
FMinimalName NameToMinimalName(FName InName)
```

Возвращает результат FMinimalName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1641–1644

```
1643 Возвращает FMinimalName(InName)
```

<a id="sym-1232833"></a>

## NameToScriptName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1646 · function

```
FScriptName NameToScriptName(FName InName)
```

Возвращает результат FScriptName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1646–1649

```
1648 Возвращает FScriptName(InName)
```

<a id="sym-1232834"></a>

## LexToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1651 · prototype

```
FString LexToString(const FName & Name)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204031)

<a id="sym-1232835"></a>

## LexFromString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1653 · function

```
void LexFromString(FName & Name,const TCHAR * Str)
```

AST · строки 1653–1656

```
1655 Записывает в Name значение FName(Str)
```

<a id="sym-1232836"></a>

## operator <<

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1658 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,const FName & Name)
```

Границы Ctags · строки 1658–1662

```
1660 Вызывает Name.AppendString(Builder)
1661 Возвращает Builder
```

<a id="sym-1232837"></a>

## operator <<

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1664 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,const FName & Name)
```

Границы Ctags · строки 1664–1668

```
1666 Вызывает Name.AppendString(Builder)
1667 Возвращает Builder
```

<a id="sym-1232838"></a>

## operator <<

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1670 · prototype

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,FNameEntryId Id)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204056)

<a id="sym-1232839"></a>

## operator <<

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1671 · prototype

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,FNameEntryId Id)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204057)

<a id="sym-1232840"></a>

## FNameFastLess::operator ()

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1679 · function

```
bool FNameFastLess::operator ()(const FName & A,const FName & B) const
```

AST · строки 1679–1682

```
1681 Возвращает A.CompareIndexes(B) < 0
```

<a id="sym-1232841"></a>

## FNameFastLess::operator ()

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1684 · function

```
bool FNameFastLess::operator ()(FNameEntryId A,FNameEntryId B) const
```

Возвращает результат A.FastLess с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1687

```
1686 Возвращает A.FastLess(B)
```

<a id="sym-1232842"></a>

## FNameLexicalLess::operator ()

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1693 · function

```
bool FNameLexicalLess::operator ()(const FName & A,const FName & B) const
```

AST · строки 1693–1696

```
1695 Возвращает A.Compare(B) < 0
```

<a id="sym-1232843"></a>

## FNameLexicalLess::operator ()

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1698 · function

```
bool FNameLexicalLess::operator ()(FNameEntryId A,FNameEntryId B) const
```

Возвращает результат A.LexicalLess с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1698–1701

```
1700 Возвращает A.LexicalLess(B)
```

<a id="sym-1232844"></a>

## FNameDebugVisualizer::FNameDebugVisualizer

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1706 · prototype

```
FNameDebugVisualizer::FNameDebugVisualizer(FClangKeepDebugInfo)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204158)

<a id="sym-1232845"></a>

## FNameDebugVisualizer::GetBlocks

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1707 · prototype

```
uint8 ** FNameDebugVisualizer::GetBlocks()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204159)

<a id="sym-1232846"></a>

## FLazyName::FLazyName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1730 · prototype

```
FLazyName::FLazyName()
```

Явное объявление · строки 1730–1730

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232847"></a>

## FLazyName::FLazyName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1734 · function

```
FLazyName::FLazyName(const ANSICHAR (& Literal)[N])
```

AST · строки 1734–1739

```
1735 Инициализирует — : Either{.AnsiLiteral = Literal} , Number(ParseNumber(Literal, N - 1)) , LiteralType(ELiteralType::AnsiLiteral)
1738 Пустое тело функции.
```

<a id="sym-1232848"></a>

## FLazyName::FLazyName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1743 · function

```
FLazyName::FLazyName(const UTF8CHAR (& Literal)[N])
```

AST · строки 1743–1748

```
1744 Инициализирует — : Either{.Utf8Literal = Literal} , Number(ParseNumber(Literal, N - 1)) , LiteralType(ELiteralType::Utf8Literal)
1747 Пустое тело функции.
```

<a id="sym-1232849"></a>

## FLazyName::FLazyName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1752 · function

```
FLazyName::FLazyName(const WIDECHAR (& Literal)[N])
```

AST · строки 1752–1757

```
1753 Инициализирует — : Either{.WideLiteral = Literal} , Number(ParseNumber(Literal, N - 1)) , LiteralType(ELiteralType::WideLiteral)
1756 Пустое тело функции.
```

<a id="sym-1232850"></a>

## FLazyName::FLazyName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1759 · function

```
FLazyName::FLazyName(FName Name)
```

AST · строки 1759–1764

```
1760 Инициализирует — : Either{.PackedName = FLiteralOrName::PackName(Name.GetComparisonIndex(), Name.GetDisplayIndex())} , Number(Name.GetNumber()) , LiteralType(ELiteralType::None)
1763 Пустое тело функции.
```

<a id="sym-1232851"></a>

## FLazyName::operator FName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1766 · function

```
UE_REWRITE FLazyName::operator FName() const
```

Возвращает результат Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1766–1769

```
1768 Возвращает Resolve()
```

<a id="sym-1232852"></a>

## FLazyName::Resolve

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1771 · prototype

```
FName FLazyName::Resolve() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204086)

<a id="sym-1232853"></a>

## FLazyName::ToString

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1773 · prototype

```
FString FLazyName::ToString() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204087)

<a id="sym-1232854"></a>

## FLazyName::ToUtf8String

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1774 · prototype

```
FUtf8String FLazyName::ToUtf8String() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204088)

<a id="sym-1232855"></a>

## FLazyName::FLiteralOrName::PackName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1789 · function

```
uint64 FLazyName::FLiteralOrName::PackName(FNameEntryId ComparisonId,FNameEntryId DisplayId)
```

AST · строки 1789–1794

```
1792 Возвращает IsNameFlag | ComparisonId.ToUnstableInt() | (WITH_CASE_PRESERVING_NAME ? (uint64(DisplayId.ToUnstableInt()) << DisplayIdShift) : 0)
```

<a id="sym-1232856"></a>

## FLazyName::FLiteralOrName::IsName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1796 · function

```
bool FLazyName::FLiteralOrName::IsName() const
```

AST · строки 1796–1799

```
1798 Возвращает !!(PackedName & IsNameFlag)
```

<a id="sym-1232857"></a>

## FLazyName::FLiteralOrName::GetComparisonId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1801 · function

```
FNameEntryId FLazyName::FLiteralOrName::GetComparisonId() const
```

AST · строки 1801–1804

```
1803 Возвращает FNameEntryId::FromUnstableInt(static_cast<uint32>(PackedName))
```

<a id="sym-1232858"></a>

## FLazyName::FLiteralOrName::GetDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1806 · function

```
FNameEntryId FLazyName::FLiteralOrName::GetDisplayId() const
```

AST · строки 1806–1813

```
1808 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1809   Возвращает FNameEntryId::FromUnstableInt(static_cast<uint32>((PackedName & ~IsNameFlag) >> DisplayIdShift))
1810   Ветка препроцессора — #else
1811     Возвращает GetComparisonId()
```

<a id="sym-1232859"></a>

## FLazyName::ParseNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1825 · function

```
UE_REWRITE uint32 FLazyName::ParseNumber(const CharType * Literal,int32 Len)
```

AST с фрагментами · строки 1825–1835

```
1827 Операция — UE_IF_CONSTEVAL { return UE::Core::Private::ParseNumberFromName(Literal, Len)
```

<a id="sym-1232860"></a>

## FLazyName::CallParseNumber

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1838 · prototype

```
uint32 FLazyName::CallParseNumber(const CharType * Literal,int32 Len)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204089)

<a id="sym-1232861"></a>

## FLazyName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1841 · function

```
bool FLazyName::UEOpEquals(FName Rhs) const
```

AST · строки 1841–1861

```
1845 Если (Either.IsName() || !Rhs.IsNone())
1847   Возвращает Rhs == Resolve()
1849 Иначе
1849   Если (LiteralType == ELiteralType::AnsiLiteral)
1851     Возвращает Rhs == Either.AnsiLiteral
1853   Иначе
1853     Если (LiteralType == ELiteralType::Utf8Literal)
1855       Возвращает Rhs == Either.Utf8Literal
1857     Иначе
1859       Возвращает Rhs == Either.WideLiteral
```

<a id="sym-1232862"></a>

## FLazyName::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1863 · prototype

```
bool FLazyName::UEOpEquals(const FLazyName & Rhs) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204090)

<a id="sym-1232863"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1865 · function

```
uint32 GetTypeHash(FLazyName Name)
```

AST · строки 1865–1868

```
1867 Возвращает GetTypeHash(Name.Resolve())
```

<a id="sym-1232864"></a>

## operator <

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1881 · prototype

```
bool operator <(FName,FName)
```

Явное объявление · строки 1881–1881

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232865"></a>

## operator >

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1882 · prototype

```
bool operator >(FName,FName)
```

Явное объявление · строки 1882–1882

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232866"></a>

## operator <=

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1883 · prototype

```
bool operator <=(FName,FName)
```

Явное объявление · строки 1883–1883

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232867"></a>

## operator >=

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1884 · prototype

```
bool operator >=(FName,FName)
```

Явное объявление · строки 1884–1884

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1232868"></a>

## FDisplayNameEntryId::FDisplayNameEntryId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1896 · function

```
FDisplayNameEntryId::FDisplayNameEntryId()
```

AST · строки 1896–1896

```
1896 Инициализирует — : FDisplayNameEntryId(FName())
1896 Пустое тело функции.
```

<a id="sym-1232869"></a>

## FDisplayNameEntryId::FDisplayNameEntryId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1897 · function

```
FDisplayNameEntryId::FDisplayNameEntryId(FName Name)
```

AST · строки 1897–1897

```
1897 Инициализирует — : FDisplayNameEntryId(Name.GetDisplayIndex(), Name.GetComparisonIndex())
1897 Пустое тело функции.
```

<a id="sym-1232870"></a>

## FDisplayNameEntryId::ToName

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1898 · function

```
FName FDisplayNameEntryId::ToName(uint32 Number) const
```

AST · строки 1898–1898

```
1898 Возвращает FName(GetComparisonId(), GetDisplayId(), Number)
```

<a id="sym-1232871"></a>

## FDisplayNameEntryId::FDisplayNameEntryId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1907 · function

```
FDisplayNameEntryId::FDisplayNameEntryId(FNameEntryId Id,FNameEntryId CmpId)
```

AST · строки 1907–1907

```
1907 Инициализирует — : Value(Id.ToUnstableInt() | (Id != CmpId) * DifferentIdsFlag)
1907 Пустое тело функции.
```

<a id="sym-1232872"></a>

## FDisplayNameEntryId::SameIds

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1908 · function

```
bool FDisplayNameEntryId::SameIds() const
```

AST · строки 1908–1908

```
1908 Возвращает (Value & DifferentIdsFlag) == 0
```

<a id="sym-1232873"></a>

## FDisplayNameEntryId::GetDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1909 · function

```
FNameEntryId FDisplayNameEntryId::GetDisplayId() const
```

Возвращает результат FNameEntryId::FromUnstableInt с аргументами Value & DisplayIdMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1909–1909

```
1909 Возвращает FNameEntryId::FromUnstableInt(Value & DisplayIdMask)
```

<a id="sym-1232874"></a>

## FDisplayNameEntryId::GetComparisonId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1910 · function

```
FNameEntryId FDisplayNameEntryId::GetComparisonId() const
```

AST · строки 1910–1910

```
1910 Возвращает SameIds() ? GetDisplayId() : FName::GetComparisonIdFromDisplayId(GetDisplayId())
```

<a id="sym-1232875"></a>

## FDisplayNameEntryId::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1912 · function

```
bool FDisplayNameEntryId::UEOpEquals(FDisplayNameEntryId Rhs) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Rhs.Value.

AST · строки 1912–1912

```
1912 Возвращает Value == Rhs.Value
```

<a id="sym-1232876"></a>

## FDisplayNameEntryId::UEOpEquals

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1922 · function

```
bool FDisplayNameEntryId::UEOpEquals(FNameEntryId Rhs) const
```

AST · строки 1922–1922

```
1922 Возвращает GetDisplayId() == Rhs
```

<a id="sym-1232877"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1923 · function

```
uint32 GetTypeHash(FDisplayNameEntryId InId)
```

AST · строки 1923–1923

```
1923 Возвращает GetTypeHash(InId.GetDisplayId())
```

<a id="sym-1232878"></a>

## FDisplayNameEntryId::FromComparisonId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1926 · prototype

```
FDisplayNameEntryId FDisplayNameEntryId::FromComparisonId(FNameEntryId ComparisonId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204092)

<a id="sym-1232879"></a>

## FDisplayNameEntryId::ToDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1927 · prototype

```
FNameEntryId FDisplayNameEntryId::ToDisplayId() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204091)

<a id="sym-1232880"></a>

## FDisplayNameEntryId::SetLoadedComparisonId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1928 · prototype

```
void FDisplayNameEntryId::SetLoadedComparisonId(FNameEntryId ComparisonId)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204095) · [вариант 2](symbols-1205.md#sym-1204096)

<a id="sym-1232881"></a>

## FDisplayNameEntryId::SetLoadedDifferentDisplayId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1930 · prototype

```
void FDisplayNameEntryId::SetLoadedDifferentDisplayId(FNameEntryId DisplayId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204094)

<a id="sym-1232882"></a>

## FDisplayNameEntryId::GetLoadedComparisonId

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1931 · prototype

```
FNameEntryId FDisplayNameEntryId::GetLoadedComparisonId() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204093)

<a id="sym-1232883"></a>

## FNameBuilder::FNameBuilder

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1941 · prototype

```
FNameBuilder::FNameBuilder()
```

Явное объявление · строки 1941–1941

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232884"></a>

## FNameBuilder::FNameBuilder

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1943 · function

```
FNameBuilder::FNameBuilder(const FName InName)
```

Передаёт управление InName.AppendString с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1943–1946

```
1945 Вызывает InName.AppendString(*this)
```

<a id="sym-1232885"></a>

## AppendHash

Source/Runtime/Core/Public/UObject/NameTypes.h, строка 1953 · prototype

```
void AppendHash(FBlake3 & Builder,FName In)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204044)

<a id="sym-1232886"></a>

## FNaniteResearchStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/NaniteResearchStreamObjectVersion.h, строка 25 · prototype

```
TMap<FGuid,FGuid> FNaniteResearchStreamObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203700)

<a id="sym-1232887"></a>

## FNaniteResearchStreamObjectVersion::FNaniteResearchStreamObjectVersion

Source/Runtime/Core/Public/UObject/NaniteResearchStreamObjectVersion.h, строка 27 · prototype

```
FNaniteResearchStreamObjectVersion::FNaniteResearchStreamObjectVersion()
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1232888"></a>

## FNetworkingObjectVersion::FNetworkingObjectVersion

Source/Runtime/Core/Public/UObject/NetworkingObjectVersion.h, строка 25 · function

```
FNetworkingObjectVersion::FNetworkingObjectVersion()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1232889"></a>

## FNiagaraObjectVersion::FNiagaraObjectVersion

Source/Runtime/Core/Public/UObject/NiagaraObjectVersion.h, строка 26 · function

```
FNiagaraObjectVersion::FNiagaraObjectVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1232890"></a>

## FPackageFileVersion::FPackageFileVersion

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 763 · prototype

```
FPackageFileVersion::FPackageFileVersion()
```

Явное объявление · строки 763–763

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232891"></a>

## FPackageFileVersion::FPackageFileVersion

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 764 · function

```
FPackageFileVersion::FPackageFileVersion(int32 UE4Version,EUnrealEngineObjectUE5Version UE5Version)
```

AST · строки 764–769

```
765 Инициализирует — : FileVersionUE4(UE4Version) , FileVersionUE5((int32)UE5Version)
767 Пустое тело функции.
```

<a id="sym-1232892"></a>

## FPackageFileVersion::Reset

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 772 · function

```
void FPackageFileVersion::Reset()
```

AST · строки 772–776

```
774 Записывает в FileVersionUE4 значение 0
775 Записывает в FileVersionUE5 значение 0
```

<a id="sym-1232893"></a>

## FPackageFileVersion::CreateUE4Version

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 779 · prototype

```
FPackageFileVersion FPackageFileVersion::CreateUE4Version(int32 Version)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203702)

Комментарий исходника

```
Creates and returns a FPackageFileVersion based on a single EUnrealEngineObjectUEVersion and no other versions.
```

<a id="sym-1232894"></a>

## FPackageFileVersion::CreateUE4Version

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 780 · prototype

```
FPackageFileVersion FPackageFileVersion::CreateUE4Version(EUnrealEngineObjectUE4Version Version)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203703)

<a id="sym-1232895"></a>

## FPackageFileVersion::ToValue

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 783 · function

```
int32 FPackageFileVersion::ToValue() const
```

AST · строки 783–793

```
785 Если (FileVersionUE5 >= (int32)EUnrealEngineObjectUE5Version::INITIAL_VERSION)
787   Возвращает FileVersionUE5
789 Иначе
791   Возвращает FileVersionUE4
```

<a id="sym-1232896"></a>

## FPackageFileVersion::operator !=

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 796 · function

```
bool FPackageFileVersion::operator !=(EUnrealEngineObjectUE4Version Version) const
```

Результат определяет оператор != для левого операнда FileVersionUE4 и правого операнда Version.

AST · строки 796–799

```
798 Возвращает FileVersionUE4 != Version
```

<a id="sym-1232897"></a>

## FPackageFileVersion::operator <

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 802 · function

```
bool FPackageFileVersion::operator <(EUnrealEngineObjectUE4Version Version) const
```

Результат определяет оператор < для левого операнда FileVersionUE4 и правого операнда Version.

AST · строки 802–805

```
804 Возвращает FileVersionUE4 < Version
```

<a id="sym-1232898"></a>

## FPackageFileVersion::operator >=

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 808 · function

```
bool FPackageFileVersion::operator >=(EUnrealEngineObjectUE4Version Version) const
```

Результат определяет оператор >= для левого операнда FileVersionUE4 и правого операнда Version.

AST · строки 808–811

```
810 Возвращает FileVersionUE4 >= Version
```

<a id="sym-1232899"></a>

## FPackageFileVersion::operator !=

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 814 · function

```
bool FPackageFileVersion::operator !=(EUnrealEngineObjectUE5Version Version) const
```

AST · строки 814–817

```
816 Возвращает FileVersionUE5 != (int32)Version
```

<a id="sym-1232900"></a>

## FPackageFileVersion::operator <

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 820 · function

```
bool FPackageFileVersion::operator <(EUnrealEngineObjectUE5Version Version) const
```

AST · строки 820–823

```
822 Возвращает FileVersionUE5 < (int32)Version
```

<a id="sym-1232901"></a>

## FPackageFileVersion::operator >=

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 826 · function

```
bool FPackageFileVersion::operator >=(EUnrealEngineObjectUE5Version Version) const
```

AST · строки 826–829

```
828 Возвращает FileVersionUE5 >= (int32)Version
```

<a id="sym-1232902"></a>

## FPackageFileVersion::IsCompatible

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 836 · function

```
bool FPackageFileVersion::IsCompatible(const FPackageFileVersion & Other) const
```

AST · строки 836–839

```
838 Возвращает FileVersionUE4 >= Other.FileVersionUE4 && FileVersionUE5 >= Other.FileVersionUE5
```

<a id="sym-1232903"></a>

## FPackageFileVersion::operator ==

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 842 · function

```
bool FPackageFileVersion::operator ==(const FPackageFileVersion & Other) const
```

AST · строки 842–845

```
844 Возвращает FileVersionUE4 == Other.FileVersionUE4 && FileVersionUE5 == Other.FileVersionUE5
```

<a id="sym-1232904"></a>

## FPackageFileVersion::operator !=

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 848 · function

```
bool FPackageFileVersion::operator !=(const FPackageFileVersion & Other) const
```

AST · строки 848–851

```
850 Возвращает !(*this == Other)
```

<a id="sym-1232905"></a>

## operator <<

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 857 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FPackageFileVersion & Version)
```

Возвращает результат Version.Write с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 857–860

```
859 Возвращает Version.Write(Writer)
```

<a id="sym-1232906"></a>

## FPackageFileVersion::Write

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 861 · prototype

```
FCbWriter & FPackageFileVersion::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203705)

<a id="sym-1232907"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 862 · function

```
bool LoadFromCompactBinary(const FCbFieldView & FieldView,FPackageFileVersion & Version)
```

Возвращает результат Version.TryRead с аргументами FieldView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает Version.TryRead(FieldView)
```

<a id="sym-1232908"></a>

## FPackageFileVersion::TryRead

Source/Runtime/Core/Public/UObject/ObjectVersion.h, строка 866 · prototype

```
bool FPackageFileVersion::TryRead(const FCbFieldView & FieldView)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203706)

<a id="sym-1232909"></a>

## FOnlineObjectVersion::FOnlineObjectVersion

Source/Runtime/Core/Public/UObject/OnlineObjectVersion.h, строка 25 · function

```
FOnlineObjectVersion::FOnlineObjectVersion()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1232910"></a>

## FParallelRenderingObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/ParallelRenderingObjectVersion.h, строка 10 · prototype

```
TMap<FGuid,FGuid> FParallelRenderingObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203707)

<a id="sym-1232911"></a>

## FParallelRenderingObjectVersion::FParallelRenderingObjectVersion

Source/Runtime/Core/Public/UObject/ParallelRenderingObjectVersion.h, строка 13 · function

```
FParallelRenderingObjectVersion::FParallelRenderingObjectVersion()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1232912"></a>

## FPhysicsObjectVersion::FPhysicsObjectVersion

Source/Runtime/Core/Public/UObject/PhysicsObjectVersion.h, строка 81 · function

```
FPhysicsObjectVersion::FPhysicsObjectVersion()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1232913"></a>

## FPlatformObjectVersion::FPlatformObjectVersion

Source/Runtime/Core/Public/UObject/PlatformObjectVersion.h, строка 25 · function

```
FPlatformObjectVersion::FPlatformObjectVersion()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1232914"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 13 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 13–13

```
13 Возвращает NAME_ByteProperty
```

<a id="sym-1232915"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 14 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 14–14

```
14 Возвращает NAME_Int8Property
```

<a id="sym-1232916"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 15 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 15–15

```
15 Возвращает NAME_Int16Property
```

<a id="sym-1232917"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 16 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 16–16

```
16 Возвращает NAME_IntProperty
```

<a id="sym-1232918"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 17 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 17–17

```
17 Возвращает NAME_Int64Property
```

<a id="sym-1232919"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 18 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 18–18

```
18 Возвращает NAME_UInt16Property
```

<a id="sym-1232920"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 19 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 19–19

```
19 Возвращает NAME_UInt32Property
```

<a id="sym-1232921"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 20 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 20–20

```
20 Возвращает NAME_UInt64Property
```

<a id="sym-1232922"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 21 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 21–21

```
21 Возвращает NAME_BoolProperty
```

<a id="sym-1232923"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 22 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 22–22

```
22 Возвращает NAME_FloatProperty
```

<a id="sym-1232924"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 23 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 23–23

```
23 Возвращает NAME_DoubleProperty
```

<a id="sym-1232925"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 24 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 24–24

```
24 Возвращает NAME_ObjectProperty
```

<a id="sym-1232926"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 25 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 25–25

```
25 Возвращает NAME_ObjectProperty
```

<a id="sym-1232927"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 26 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 26–26

```
26 Возвращает NAME_InterfaceProperty
```

<a id="sym-1232928"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 27 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 27–27

```
27 Возвращает NAME_WeakObjectProperty
```

<a id="sym-1232929"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 28 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 28–28

```
28 Возвращает NAME_LazyObjectProperty
```

<a id="sym-1232930"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 29 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 29–29

```
29 Возвращает NAME_SoftObjectProperty
```

<a id="sym-1232931"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 30 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 30–30

```
30 Возвращает NAME_SoftObjectProperty
```

<a id="sym-1232932"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 31 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 31–31

```
31 Возвращает NAME_NameProperty
```

<a id="sym-1232933"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 32 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 32–32

```
32 Возвращает NAME_StructProperty
```

<a id="sym-1232934"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 33 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 33–33

```
33 Возвращает NAME_StrProperty
```

<a id="sym-1232935"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 34 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 34–34

```
34 Возвращает NAME_TextProperty
```

<a id="sym-1232936"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 35 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 35–35

```
35 Возвращает NAME_ArrayProperty
```

<a id="sym-1232937"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 36 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 36–36

```
36 Возвращает NAME_DelegateProperty
```

<a id="sym-1232938"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 37 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 37–37

```
37 Возвращает NAME_MulticastInlineDelegateProperty
```

<a id="sym-1232939"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 38 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 38–38

```
38 Возвращает NAME_MulticastSparseDelegateProperty
```

<a id="sym-1232940"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 39 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 39–39

```
39 Возвращает NAME_MapProperty
```

<a id="sym-1232941"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 40 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 40–40

```
40 Возвращает NAME_SetProperty
```

<a id="sym-1232942"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 41 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 41–41

```
41 Возвращает NAME_EnumProperty
```

<a id="sym-1232943"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 42 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 42–42

```
42 Возвращает NAME_Utf8StrProperty
```

<a id="sym-1232944"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 43 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 43–43

```
43 Возвращает NAME_AnsiStrProperty
```

<a id="sym-1232945"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 44 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 44–44

```
44 Возвращает NAME_OptionalProperty
```

<a id="sym-1232946"></a>

## TPropertyTypeToFName::Get

Source/Runtime/Core/Public/UObject/PropertyTypeToFName.h, строка 45 · function

```
FName TPropertyTypeToFName::Get()
```

AST · строки 45–45

```
45 Возвращает NAME_FieldPathProperty
```

<a id="sym-1232947"></a>

## FReflectionCaptureObjectVersion::FReflectionCaptureObjectVersion

Source/Runtime/Core/Public/UObject/ReflectionCaptureObjectVersion.h, строка 28 · function

```
FReflectionCaptureObjectVersion::FReflectionCaptureObjectVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1232948"></a>

## FReleaseObjectVersion::FReleaseObjectVersion

Source/Runtime/Core/Public/UObject/ReleaseObjectVersion.h, строка 157 · function

```
FReleaseObjectVersion::FReleaseObjectVersion()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1232949"></a>

## EnumToString

Source/Runtime/Core/Public/UObject/RemoteObjectCore.h, строка 14 · prototype

```
const TCHAR * EnumToString(EResidence InResidence)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203708)

<a id="sym-1232950"></a>

## FRenderingObjectVersion::FRenderingObjectVersion

Source/Runtime/Core/Public/UObject/RenderingObjectVersion.h, строка 151 · function

```
FRenderingObjectVersion::FRenderingObjectVersion()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1232951"></a>

## UE::Core::Private::HasSameIndexAndSerialNumber

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 81 · prototype

```
Ptr. UE::Core::Private::HasSameIndexAndSerialNumber(Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1232952"></a>

## UE::Core::Private::TImplicitWeakObjectPtr::TImplicitWeakObjectPtr

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 88 · function

```
UE::Core::Private::TImplicitWeakObjectPtr::TImplicitWeakObjectPtr(T * Ptr)
```

AST · строки 88–91

```
89 Инициализирует — : WeakObjPtr(Ptr)
90 Пустое тело функции.
```

<a id="sym-1232953"></a>

## UE::Core::Private::TImplicitWeakObjectPtr::operator T*

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 93 · function

```
UE_REWRITE UE::Core::Private::TImplicitWeakObjectPtr::operator T*() const
```

Возвращает результат this->WeakObjPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает this->WeakObjPtr.Get()
```

<a id="sym-1232954"></a>

## UE::Core::Private::DynamicDelegatePayloadIsLayoutCompatible

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 197 · function

```
bool UE::Core::Private::DynamicDelegatePayloadIsLayoutCompatible()
```

AST · строки 197–207

```
199 Если (TFunctionArity_V<FunctionType> != TTupleArity<TupleType>::Value)
201   Возвращает false
203 Иначе
205   Возвращает TDynamicDelegateHasExactPayloadType<FunctionType, TupleType>::Value
```

<a id="sym-1232955"></a>

## UE::Core::Private::IDynamicDelegatePayload::ProcessEvent

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 214 · prototype

```
void UE::Core::Private::IDynamicDelegatePayload::ProcessEvent(WeakPtrType ObjectPtr,UFunction * Function,void * Parameters) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1232956"></a>

## UE::Core::Private::IDynamicDelegatePayload::Serialize

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 218 · prototype

```
void UE::Core::Private::IDynamicDelegatePayload::Serialize(FArchive & Ar) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1232957"></a>

## UE::Core::Private::IDynamicDelegatePayload::GetSchema

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 221 · prototype

```
const FDelegatePayloadSchema & UE::Core::Private::IDynamicDelegatePayload::GetSchema() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1232958"></a>

## UE::Core::Private::IDynamicDelegatePayload::~IDynamicDelegatePayload

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 223 · prototype

```
UE::Core::Private::IDynamicDelegatePayload::~IDynamicDelegatePayload()
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1232959"></a>

## UE::Core::Private::IDynamicDelegatePayload::~IDynamicDelegatePayload

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 227 · prototype

```
UE_REWRITE UE::Core::Private::IDynamicDelegatePayload::~IDynamicDelegatePayload()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1232960"></a>

## UE::Core::Private::TDynamicDelegatePayload::TDynamicDelegatePayload

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 240 · function

```
UE_REWRITE UE::Core::Private::TDynamicDelegatePayload::TDynamicDelegatePayload(ArgTypes &&...Args)
```

Границы Ctags · строки 240–243

```
242 Пустое тело функции.
```

<a id="sym-1232961"></a>

## UE::Core::Private::TDynamicDelegatePayload::ProcessEvent

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 245 · function

```
void UE::Core::Private::TDynamicDelegatePayload::ProcessEvent(WeakPtrType ObjectPtr,UFunction * Function,void * Parameters) const
```

AST · строки 245–280

```
252 Если (DynamicDelegatePayloadIsLayoutCompatible<void(ParamTypes...), VarsTupleType>())
254   Вызывает ObjectPtr.Get()->ProcessEvent(Function, (void*)&Payload)
257 Иначе
259   Ветка препроцессора — #if UE_DYNAMIC_DELEGATE_UNSCOPED_ENUM_HACK
260     Операция — using FullTupleType = TTuple<std::conditional_t<UE::CUnscopedEnum<std::decay_t<ParamTypes>>, TEnumAsByte<std::decay_t<ParamTypes>>, std::decay_t<ParamTypes>>...>;
261     Ветка препроцессора — #else
262       Операция — using FullTupleType = TTuple<std::decay_t<ParamTypes>...>;
264   Операция — using ParamsTupleType = TTuplePopBack_T<FullTupleType, sizeof...(VarTypes)>;
266   Вызывает ((ParamsTupleType*)Parameters)->ApplyBefore( [&Payload = Payload, ObjectPtr, Function](auto&&... Params) { Payload.ApplyAfter( [&Payload = Payload, ObjectPtr, Function](auto&&... ParamsAndVars) { FullTupleType NewParameters(Forward<decltype(ParamsAndVars)>(ParamsAndVars)...); ObjectPtr.Get()->ProcessEvent(Function, &NewParameters); }, Forward<decltype(Params)>(Params)... ); } )
```

<a id="sym-1232962"></a>

## UE::Core::Private::TDynamicDelegatePayload::ProcessEvent::__anon09bddcb20102

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 268 · function

```
UE::Core::Private::TDynamicDelegatePayload::ProcessEvent::__anon09bddcb20102(auto&&... Params)
```

Лямбда AST · строки 268–277

```
267 Захват лямбды — [&Payload = Payload, ObjectPtr, Function]
269 Вызывает Payload.ApplyAfter( [&Payload = Payload, ObjectPtr, Function](auto&&... ParamsAndVars) { FullTupleType NewParameters(Forward<decltype(ParamsAndVars)>(ParamsAndVars)...); ObjectPtr.Get()->ProcessEvent(Function, &NewParameters); }, Forward<decltype(Params)>(Params)... )
```

<a id="sym-1232963"></a>

## UE::Core::Private::TDynamicDelegatePayload::ProcessEvent::__anon09bddcb20102::__anon09bddcb20202

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 271 · function

```
UE::Core::Private::TDynamicDelegatePayload::ProcessEvent::__anon09bddcb20102::__anon09bddcb20202(auto&&... ParamsAndVars)
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — [&Payload = Payload, ObjectPtr, Function]
272 Объявляет — FullTupleType NewParameters(Forward<decltype(ParamsAndVars)>(ParamsAndVars)...);
273 Вызывает ObjectPtr.Get()->ProcessEvent(Function, &NewParameters)
```

<a id="sym-1232964"></a>

## UE::Core::Private::TDynamicDelegatePayload::Serialize

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 282 · function

```
void UE::Core::Private::TDynamicDelegatePayload::Serialize(FArchive & Ar) const
```

AST · строки 282–288

```
285 Вызывает checkSlow(!Ar.IsLoading())
```

<a id="sym-1232965"></a>

## UE::Core::Private::TDynamicDelegatePayload::GetSchema

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 290 · function

```
const FDelegatePayloadSchema & UE::Core::Private::TDynamicDelegatePayload::GetSchema() const
```

Границы Ctags · строки 290–296

```
294 Объявляет — static const FDelegatePayloadSchema Schema;
295 Возвращает Schema
```

<a id="sym-1232966"></a>

## UE::Core::Private::MakeDynamicDelegatePayload

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 304 · function

```
UE_REWRITE TSharedPtr<const IDynamicDelegatePayload<WeakPtrType>> UE::Core::Private::MakeDynamicDelegatePayload(VarTypes &&...Vars)
```

AST · строки 304–307

```
306 Возвращает MakeShared<TDynamicDelegatePayload<WeakPtrType, BoundFuncType, TDynamicDelegateParamPayloadCaptureType_T<WeakPtrType, VarTypes>...>>(Forward<VarTypes>(Vars)...)
```

<a id="sym-1232967"></a>

## UE::Core::Private::TDelegateWrapperParmBase::MoveOut

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 384 · function

```
requires (Index==CallIndex)UE_REWRITE void UE::Core::Private::TDelegateWrapperParmBase::MoveOut(const MemberType & Out)
```

AST · строки 384–390

```
386 Если (std::is_reference_v<T> && !std::is_const_v<std::remove_reference_t<T>>)
388   Записывает в const_cast<MemberType&>(Out) значение MoveTemp(this->Member)
```

<a id="sym-1232968"></a>

## UE::Core::Private::TDelegateWrapperParms::TDelegateWrapperParms

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 406 · function

```
UE_REWRITE UE::Core::Private::TDelegateWrapperParms::TDelegateWrapperParms(ConstructorArgTypes &&...Args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1232968)

<a id="sym-1232969"></a>

## UE::Core::Private::TDelegateWrapperParms::TDelegateWrapperParms

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 419 · function

```
UE_REWRITE UE::Core::Private::TDelegateWrapperParms::TDelegateWrapperParms(ConstructorArgTypes &&...Args)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1232969)

<a id="sym-1232970"></a>

## UE::Core::Private::TDelegateFunctionWrapper::CallWrapperImpl

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 446 · function

```
RetType UE::Core::Private::TDelegateFunctionWrapper::CallWrapperImpl(const DelegateType & Delegate,TIntegerSequence<uint32,Indices...>,ParamTypes...Args)
```

AST · строки 446–472

```
448 Операция — using TupleType = TDelegateWrapperParms<RetType(ParamTypes...), TIntegerSequence<uint32, Indices...>>;
450 Объявляет — TupleType Parms((ParamTypes&&)Args...);
454 Вызывает Delegate.template ProcessDelegate<UObject>(&Parms)
457 Операция — (Parms.template MoveOut<Indices>(Args), ...)
460 Если (!std::is_void_v<RetType>)
463   Если (std::is_same_v<const RetType, const bool>)
465     Возвращает !!Parms.ReturnValue
467   Иначе
469     Возвращает MoveTemp(Parms.ReturnValue)
```

<a id="sym-1232971"></a>

## UE::Core::Private::TDelegateFunctionWrapper::CallWrapper

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 476 · function

```
UE_REWRITE RetType UE::Core::Private::TDelegateFunctionWrapper::CallWrapper(const ScriptDelegateType & Delegate,ParamTypes...Args)
```

AST · строки 476–479

```
478 Возвращает CallWrapperImpl(Delegate, TMakeIntegerSequence<uint32, sizeof...(ParamTypes)>{}, Args...)
```

<a id="sym-1232972"></a>

## TScriptDelegate::TScriptDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 508 · function

```
TScriptDelegate::TScriptDelegate()
```

AST · строки 508–512

```
509 Инициализирует — : Object( nullptr ) , FunctionName( NAME_None )
511 Пустое тело функции.
```

<a id="sym-1232973"></a>

## TScriptDelegate::TScriptDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 514 · function

```
TScriptDelegate::TScriptDelegate(const TScriptDelegate & Other)
```

AST · строки 514–523

```
516 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
518 Записывает в Object значение Other.Object
519 Записывает в FunctionName значение Other.FunctionName
520 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
521   Записывает в Payload значение Other.Payload
```

<a id="sym-1232974"></a>

## TScriptDelegate::operator =

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 530 · function

```
TScriptDelegate & TScriptDelegate::operator =(const TScriptDelegate & Other)
```

Границы Ctags · строки 530–557

```
532 Объявляет — WeakPtrType OtherObject;
533 Объявляет — FName OtherFunctionName;
534 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
535   Объявляет — TSharedPtr<const UE::Core::Private::IDynamicDelegatePayload<WeakPtrType>> OtherPayload;
539 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
540 Записывает в OtherObject значение Other.Object
541 Записывает в OtherFunctionName значение Other.FunctionName
542 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
543   Записывает в OtherPayload значение Other.Payload
548 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
549 Записывает в Object значение OtherObject
550 Записывает в FunctionName значение OtherFunctionName
551 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
552   Записывает в Payload значение MoveTemp(OtherPayload)
556 Возвращает *this
```

<a id="sym-1232975"></a>

## TScriptDelegate::IsBound_Internal

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 562 · function

```
bool TScriptDelegate::IsBound_Internal() const
```

AST · строки 562–573

```
564 Если (FunctionName != NAME_None)
566   Если (UObject* ObjectPtr = Object.Get())
568     Возвращает ((UObjectTemplate*)ObjectPtr)->FindFunction(FunctionName) != nullptr
572 Возвращает false
```

<a id="sym-1232976"></a>

## TScriptDelegate::BindUFunction

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 583 · function

```
void TScriptDelegate::BindUFunction(UObject * InObject,const FName & InFunctionName)
```

AST · строки 583–590

```
585 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
587 Записывает в Object значение InObject
588 Записывает в FunctionName значение InFunctionName
```

<a id="sym-1232977"></a>

## TScriptDelegate::IsBound

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 597 · function

```
bool TScriptDelegate::IsBound() const
```

AST · строки 597–601

```
599 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
600 Возвращает IsBound_Internal<UObject>()
```

<a id="sym-1232978"></a>

## TScriptDelegate::IsBoundToObject

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 608 · function

```
bool TScriptDelegate::IsBoundToObject(void const * InUserObject) const
```

AST · строки 608–612

```
610 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
611 Возвращает InUserObject && (InUserObject == GetUObject())
```

<a id="sym-1232979"></a>

## TScriptDelegate::IsBoundToObjectEvenIfUnreachable

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 619 · function

```
bool TScriptDelegate::IsBoundToObjectEvenIfUnreachable(void const * InUserObject) const
```

AST · строки 619–623

```
621 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
622 Возвращает InUserObject && InUserObject == GetUObjectEvenIfUnreachable()
```

<a id="sym-1232980"></a>

## TScriptDelegate::IsCompactable

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 630 · function

```
bool TScriptDelegate::IsCompactable() const
```

AST с фрагментами · строки 630–639

```
632 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
633 Фрагмент с неоднозначным синтаксисом — return FunctionName == NAME_None ||
634 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
635   Операция — !Object.IsValid(true)
636   Ветка препроцессора — #else
637     Операция — !Object.Get(true)
```

<a id="sym-1232981"></a>

## TScriptDelegate::Unbind

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 644 · function

```
void TScriptDelegate::Unbind()
```

AST · строки 644–653

```
646 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
648 Записывает в Object значение nullptr
649 Записывает в FunctionName значение NAME_None
650 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
651   Записывает в Payload значение nullptr
```

<a id="sym-1232982"></a>

## TScriptDelegate::Clear

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 658 · function

```
void TScriptDelegate::Clear()
```

Передаёт управление Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 658–661

```
660 Вызывает Unbind()
```

<a id="sym-1232983"></a>

## TScriptDelegate::ToString

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 669 · function

```
FString TScriptDelegate::ToString() const
```

AST · строки 669–678

```
671 Если ( IsBound() )
673   Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
675   Возвращает ((UObjectTemplate*)GetUObject())->GetPathName() + TEXT(".") + GetFunctionName().ToString()
677 Возвращает TEXT( "<Unbound>" )
```

<a id="sym-1232984"></a>

## operator <<

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 681 · function

```
FArchive & operator <<(FArchive & Ar,TScriptDelegate & D)
```

Границы Ctags с фрагментами · строки 681–758

```
683 Объявляет — FReadAccessScope ReadScope = D.GetReadAccessScope();
685 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
689 Объявляет — bool bSerializePayloadData = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::DynamicDelegatePayloads;
690 Объявляет — bool bPayloadDataUsesCompactFormat = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::CompactDynamicDelegatePayloads;
691 Если (!bPayloadDataUsesCompactFormat)
693   Операция — Ar << D.Object << D.FunctionName
696 Объявляет — bool bHasPayload = false;
697 Если (bSerializePayloadData)
699   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
700     Записывает в bHasPayload значение !!D.Payload
702   Если (!bPayloadDataUsesCompactFormat)
704     Операция — Ar << bHasPayload
708 Если (bPayloadDataUsesCompactFormat)
710   Объявляет — FName FunctionNameWithOptionalPayloadFlag = D.FunctionName;
711   Если (Ar.IsSaving())
713     Если (bHasPayload)
715       Записывает в FunctionNameWithOptionalPayloadFlag значение *(FunctionNameWithOptionalPayloadFlag.ToString() + UE_DYNAMIC_DELEGATE_PAYLOAD_FUNCTION_NAME_SUFFIX)
719   Операция — Ar << D.Object << FunctionNameWithOptionalPayloadFlag
721   Если (Ar.IsLoading())
723     Объявляет — FString FunctionNameWithOptionalPayloadFlagStr = FunctionNameWithOptionalPayloadFlag.ToString();
724     Записывает в bHasPayload значение FunctionNameWithOptionalPayloadFlagStr.RemoveFromEnd(UE_DYNAMIC_DELEGATE_PAYLOAD_FUNCTION_NAME_SUFFIX)
725     Записывает в D.FunctionName значение *FunctionNameWithOptionalPayloadFlagStr
729 Если (bHasPayload)
731   Если (Ar.IsLoading())
733     Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
734       Если (ensureMsgf(UE::Core::Private::GDelegatePayloadDeserializeFunc, TEXT("Trying to deserialize a dynamic delegate payload without CoreUObject's deserialize factory being registered")))
736         Записывает в D.Payload значение UE::Core::Private::GDelegatePayloadDeserializeFunc(Ar)
738       Иначе
740         Вызывает D.Unbind()
743       Ветка препроцессора — #else
744         Вызывает ensureMsgf(false, TEXT("Trying to deserialize a dynamic delegate payload when payloads are disabled"))
745         Вызывает D.Unbind()
749   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
750     Операция — else { UE::Core::Private::GDelegatePayloadSerializeFunc(Ar, *D.Payload); }
757 Возвращает Ar
```

<a id="sym-1232985"></a>

## operator <<

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 761 · function

```
void operator <<(FStructuredArchive::FSlot Slot,TScriptDelegate & D)
```

AST с фрагментами · строки 761–860

```
763 Объявляет — FReadAccessScope ReadScope = D.GetReadAccessScope();
765 Объявляет — FArchive& UnderlyingAr = Slot.GetUnderlyingArchive();
767 Вызывает UnderlyingAr.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
769 Объявляет — bool bSerializePayloadData = UnderlyingAr.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::DynamicDelegatePayloads;
770 Объявляет — bool bPayloadDataUsesCompactFormat = UnderlyingAr.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::CompactDynamicDelegatePayloads;
772 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
774 Объявляет — bool bHasPayload = false;
775 Если (bSerializePayloadData)
777   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
778     Записывает в bHasPayload значение !!D.Payload
785 Если (bPayloadDataUsesCompactFormat && !UnderlyingAr.IsTextFormat())
788   Объявляет — FName FunctionNameWithOptionalPayloadFlag = D.FunctionName;
789   Если (UnderlyingAr.IsSaving())
791     Если (bHasPayload)
793       Записывает в FunctionNameWithOptionalPayloadFlag значение *(FunctionNameWithOptionalPayloadFlag.ToString() + UE_DYNAMIC_DELEGATE_PAYLOAD_FUNCTION_NAME_SUFFIX)
797   Операция — Record << SA_VALUE(TEXT("Object"), D.Object) << SA_VALUE(TEXT("FunctionName"), FunctionNameWithOptionalPayloadFlag)
799   Если (UnderlyingAr.IsLoading())
801     Объявляет — FString FunctionNameWithOptionalPayloadFlagStr = FunctionNameWithOptionalPayloadFlag.ToString();
802     Записывает в bHasPayload значение FunctionNameWithOptionalPayloadFlagStr.RemoveFromEnd(UE_DYNAMIC_DELEGATE_PAYLOAD_FUNCTION_NAME_SUFFIX)
803     Записывает в D.FunctionName значение *FunctionNameWithOptionalPayloadFlagStr
806 Иначе
809   Операция — Record << SA_VALUE(TEXT("Object"), D.Object) << SA_VALUE(TEXT("FunctionName"), D.FunctionName)
813 Объявляет — auto SerializePayload = [&UnderlyingAr, &D](FStructuredArchiveSlot PayloadSlot) { if (UnderlyingAr.IsLoading()) { #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS if (ensureMsgf(UE::Core::Private::GDelegatePayloadDeserializeSlotFunc, TEXT("Trying to deserialize a dynamic delegate payload without CoreUObject's deserialize factory being registered"))) { D.Payload = UE::Core::Private::GDelegatePayloadDeserializeSlotFunc(PayloadSlot); } else { D.Unbind(); // TODO: drain payload bytes once FDynamicDelegatePropertyPayload exists (Step 3) } #else ensureMsgf(false, TEXT("Trying to deserialize a dynamic delegate payload when payloads are disabled")); D.Unbind(); // TODO: drain bytes (Step 3) #endif } #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS else { UE::Core::Private::GDelegatePayloadSerializeSlotFunc(PayloadSlot, *D.Payload); } #endif };
841 Если (bSerializePayloadData)
843   Если (bPayloadDataUsesCompactFormat && !UnderlyingAr.IsTextFormat())
846     Если (bHasPayload)
848       Вызывает SerializePayload(Record.EnterField(TEXT("Payload")))
851   Иначе
854     Если (TOptional<FStructuredArchiveSlot> PayloadSlot = Record.TryEnterField(TEXT("Payload"), bHasPayload))
856       Вызывает SerializePayload(*PayloadSlot)
```

<a id="sym-1232986"></a>

## TScriptDelegate::operator <<::__anon09bddcb20302

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 814 · function

```
TScriptDelegate::operator <<::__anon09bddcb20302(FStructuredArchiveSlot PayloadSlot)
```

Лямбда AST с фрагментами · строки 814–839

```
813 Захват лямбды — [&UnderlyingAr, &D]
815 Если (UnderlyingAr.IsLoading())
817   Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
818     Если (ensureMsgf(UE::Core::Private::GDelegatePayloadDeserializeSlotFunc, TEXT("Trying to deserialize a dynamic delegate payload without CoreUObject's deserialize factory being registered")))
820       Записывает в D.Payload значение UE::Core::Private::GDelegatePayloadDeserializeSlotFunc(PayloadSlot)
822     Иначе
824       Вызывает D.Unbind()
827     Ветка препроцессора — #else
828       Вызывает ensureMsgf(false, TEXT("Trying to deserialize a dynamic delegate payload when payloads are disabled"))
829       Вызывает D.Unbind()
833 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
834   Операция — else { UE::Core::Private::GDelegatePayloadSerializeSlotFunc(PayloadSlot, *D.Payload); }
```

<a id="sym-1232987"></a>

## TScriptDelegate::operator ==

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 863 · function

```
bool TScriptDelegate::operator ==(const TScriptDelegate & Other) const
```

AST · строки 863–883

```
865 Объявляет — WeakPtrType OtherObject;
866 Объявляет — FName OtherFunctionName;
869 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
870 Записывает в OtherObject значение Other.Object
871 Записывает в OtherFunctionName значение Other.FunctionName
874 Объявляет — bool bResult;
877 Объявляет — FReadAccessScope ThisReadScope = GetReadAccessScope();
878 Записывает в bResult значение Object == OtherObject && FunctionName == OtherFunctionName
882 Возвращает bResult
```

<a id="sym-1232988"></a>

## TScriptDelegate::operator !=

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 885 · function

```
UE_FORCEINLINE_HINT bool TScriptDelegate::operator !=(const TScriptDelegate & Other) const
```

AST · строки 885–888

```
887 Возвращает !operator==(Other)
```

<a id="sym-1232989"></a>

## TScriptDelegate::GetUObject

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 895 · function

```
UObject * TScriptDelegate::GetUObject()
```

AST · строки 895–901

```
897 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
900 Возвращает static_cast< UObject* >( Object.Get() )
```

<a id="sym-1232990"></a>

## TScriptDelegate::GetUObject

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 908 · function

```
const UObject * TScriptDelegate::GetUObject() const
```

AST · строки 908–914

```
910 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
913 Возвращает static_cast< const UObject* >( Object.Get() )
```

<a id="sym-1232991"></a>

## TScriptDelegate::GetUObjectEvenIfUnreachable

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 921 · function

```
UObject * TScriptDelegate::GetUObjectEvenIfUnreachable()
```

AST · строки 921–927

```
923 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
926 Возвращает static_cast< UObject* >( Object.GetEvenIfUnreachable() )
```

<a id="sym-1232992"></a>

## TScriptDelegate::GetUObjectEvenIfUnreachable

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 934 · function

```
const UObject * TScriptDelegate::GetUObjectEvenIfUnreachable() const
```

AST · строки 934–940

```
936 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
939 Возвращает static_cast< const UObject* >( Object.GetEvenIfUnreachable() )
```

<a id="sym-1232993"></a>

## TScriptDelegate::GetUObjectRef

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 943 · function

```
WeakPtrType & TScriptDelegate::GetUObjectRef()
```

Границы Ctags · строки 943–946

```
945 Возвращает Object
```

<a id="sym-1232994"></a>

## TScriptDelegate::GetUObjectRef

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 949 · function

```
const WeakPtrType & TScriptDelegate::GetUObjectRef() const
```

Границы Ctags · строки 949–952

```
951 Возвращает Object
```

<a id="sym-1232995"></a>

## TScriptDelegate::GetRemoteId

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 955 · function

```
auto TScriptDelegate::GetRemoteId() const
```

AST · строки 955–960

```
957 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
959 Возвращает Object.GetRemoteId()
```

<a id="sym-1232996"></a>

## TScriptDelegate::GetFunctionName

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 968 · function

```
FName TScriptDelegate::GetFunctionName() const
```

AST · строки 968–972

```
970 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
971 Возвращает FunctionName
```

<a id="sym-1232997"></a>

## TScriptDelegate::ProcessDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 983 · function

```
void TScriptDelegate::ProcessDelegate(void * Parameters) const
```

AST с фрагментами · строки 983–1018

```
985 Объявляет — UObjectTemplate* ObjectPtr;
986 Объявляет — UFunction* Function;
991 Объявляет — FWriteAccessScope WriteScope = const_cast<TScriptDelegate*>(this)->GetWriteAccessScope();
993 Вызывает checkf( Object.IsValid() != false, TEXT( "ProcessDelegate() called with no object bound to delegate!" ) )
994 Вызывает checkf( FunctionName != NAME_None, TEXT( "ProcessDelegate() called with no function name set!" ) )
1000 Записывает в ObjectPtr значение static_cast<UObjectTemplate*>(Object.Get())
1001 Вызывает checkSlow( IsValid(ObjectPtr) )
1004 Записывает в Function значение ObjectPtr->FindFunctionChecked(FunctionName)
1008 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1009   Если (this->Payload)
1011     Вызывает Payload->ProcessEvent(ObjectPtr, Function, Parameters)
1013   Фрагмент с неоднозначным синтаксисом — else
1016 Вызывает ObjectPtr->ProcessEvent(Function, Parameters)
```

<a id="sym-1232998"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1020 · function

```
uint32 GetTypeHash(const TScriptDelegate & Delegate)
```

AST · строки 1020–1026

```
1022 Объявляет — FReadAccessScope ReadScope = Delegate.GetReadAccessScope();
1025 Возвращает HashCombine(GetTypeHash(Delegate.Object), GetTypeHash(Delegate.GetFunctionName()))
```

<a id="sym-1232999"></a>

## TScriptDelegate::CopyFrom

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1029 · function

```
TScriptDelegate TScriptDelegate::CopyFrom(const TScriptDelegate<OtherThreadSafetyMode> & Other)
```

AST · строки 1029–1043

```
1031 Операция — static_assert(std::is_same_v<ThreadSafetyMode, typename UE::Core::Private::TScriptDelegateTraits<ThreadSafetyMode>::UnicastThreadSafetyModeForMulticasts>);
1033 Объявляет — typename TScriptDelegate<OtherThreadSafetyMode>::FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
1035 Объявляет — TScriptDelegate Copy;
1036 Записывает в Copy.Object значение Other.Object
1037 Записывает в Copy.FunctionName значение Other.FunctionName
1038 Ветка препроцессора — #if UE_USE_DYNAMIC_DELEGATE_PAYLOADS
1039   Записывает в Copy.Payload значение Other.Payload
1042 Возвращает Copy
```

<a id="sym-1233000"></a>

## TScriptDelegate::BindProtected

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1048 · function

```
UE_REWRITE void TScriptDelegate::BindProtected(WeakPtrType InObject,FName InFunctionName,VarTypes &&...Vars)
```

AST · строки 1048–1056

```
1050 Записывает в this->Object значение InObject
1051 Записывает в this->FunctionName значение InFunctionName
1052 Если (sizeof...(VarTypes) != 0)
1054   Записывает в this->Payload значение UE::Core::Private::MakeDynamicDelegatePayload<WeakPtrType, BoundFuncType>(Forward<VarTypes>(Vars)...)
```

