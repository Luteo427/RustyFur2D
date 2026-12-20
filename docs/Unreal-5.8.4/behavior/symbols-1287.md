# Записи 1286001–1287000

[По модулям](README.md) · [Предыдущий том](symbols-1286.md) · [Следующий том](symbols-1288.md)

<a id="sym-1286001"></a>

## TComponentInterfaceIterator::TComponentInterfaceIterator

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 18 · function

```
TComponentInterfaceIterator::TComponentInterfaceIterator(EObjectFlags AdditionalExclusionFlags=RF_ClassDefaultObject,bool bIncludeDerivedClasses=true,EInternalObjectFlags InInternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 18–60

```
19 Инициализирует — : Index(-1)
21 Объявляет — TArray<UObject*> ObjectArray;
23 Перебор — for (TComponentInterfaceImplementation<T>& Implementation : T::GetImplementers())
25   Если (Implementation.Class)
27     Если (Implementation.Resolver)
29       Вызывает ObjectArray.Reset()
30       Вызывает GetObjectsOfClass(Implementation.Class, ObjectArray, bIncludeDerivedClasses, AdditionalExclusionFlags, GetObjectIteratorDefaultInternalExclusionFlags(InInternalExclusionFlags))
31       Вызывает Interfaces.Reserve(ObjectArray.Num() + Interfaces.Num())
32       Перебор — for (UObject* Object : ObjectArray)
34         Объявляет — T* Interface = Implementation.Resolver(Object);
35         Вызывает check(Interface)
36         Вызывает Interfaces.Add(Interface)
40     Если (Implementation.CollectionResolver)
42       Вызывает ObjectArray.Reset()
43       Вызывает GetObjectsOfClass(Implementation.Class, ObjectArray, bIncludeDerivedClasses, AdditionalExclusionFlags, GetObjectIteratorDefaultInternalExclusionFlags(InInternalExclusionFlags))
44       Перебор — for (UObject* Object : ObjectArray)
46         Объявляет — TArray<T*> ContainerInterfaces = Implementation.CollectionResolver(Object);
47         Вызывает Interfaces.Reserve(ContainerInterfaces.Num() + Interfaces.Num())
48         Перебор — for (T* ContainerInterface : ContainerInterfaces)
50           Объявляет — T* Interface = ContainerInterface;
51           Вызывает check(Interface)
52           Вызывает Interfaces.Add(Interface)
59 Записывает в Index значение 0
```

<a id="sym-1286002"></a>

## TComponentInterfaceIterator::TComponentInterfaceIterator

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 62 · function

```
TComponentInterfaceIterator::TComponentInterfaceIterator(EEndTagType,const TComponentInterfaceIterator<T> & InIter)
```

AST · строки 62–65

```
63 Инициализирует — : Index(InIter.Interfaces.Num())
64 Пустое тело функции.
```

<a id="sym-1286003"></a>

## TComponentInterfaceIterator::operator ++

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 67 · function

```
void TComponentInterfaceIterator::operator ++(int)
```

AST · строки 67–70

```
69 Операция — Index++
```

<a id="sym-1286004"></a>

## TComponentInterfaceIterator::operator ++

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 72 · function

```
void TComponentInterfaceIterator::operator ++()
```

AST · строки 72–75

```
74 Операция — Index++
```

<a id="sym-1286005"></a>

## TComponentInterfaceIterator::operator bool

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 78 · function

```
TComponentInterfaceIterator::operator bool() const
```

Возвращает результат Interfaces.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает Interfaces.IsValidIndex(Index)
```

<a id="sym-1286006"></a>

## TComponentInterfaceIterator::operator !

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 84 · function

```
bool TComponentInterfaceIterator::operator !() const
```

AST · строки 84–87

```
86 Возвращает !(bool)*this
```

<a id="sym-1286007"></a>

## TComponentInterfaceIterator::operator *

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 89 · function

```
T * TComponentInterfaceIterator::operator *() const
```

AST · строки 89–99

```
91 Если (Interfaces.IsValidIndex(Index))
93   Возвращает Interfaces[Index]
95 Иначе
97   Возвращает nullptr
```

<a id="sym-1286008"></a>

## TComponentInterfaceIterator::operator ->

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 101 · function

```
T * TComponentInterfaceIterator::operator ->() const
```

AST · строки 101–111

```
103 Если (Interfaces.IsValidIndex(Index))
105   Возвращает Interfaces[Index]
107 Иначе
109   Возвращает nullptr
```

<a id="sym-1286009"></a>

## TComponentInterfaceIterator::operator ==

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 113 · function

```
bool TComponentInterfaceIterator::operator ==(const TComponentInterfaceIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 113–113

```
113 Возвращает Index == Rhs.Index
```

<a id="sym-1286010"></a>

## TComponentInterfaceIterator::operator !=

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 114 · function

```
bool TComponentInterfaceIterator::operator !=(const TComponentInterfaceIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 114–114

```
114 Возвращает Index != Rhs.Index
```

<a id="sym-1286011"></a>

## TComponentInterfaceRange::TComponentInterfaceRange

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 127 · function

```
TComponentInterfaceRange::TComponentInterfaceRange()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-1286012"></a>

## begin

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 131 · function

```
TComponentInterfaceIterator<T> begin(const TComponentInterfaceRange & Range)
```

AST · строки 131–131

```
131 Возвращает Range.Begin
```

<a id="sym-1286013"></a>

## end

Source/Runtime/Engine/Classes/Components/ComponentInterfaceIterator.h, строка 132 · function

```
TComponentInterfaceIterator<T> end(const TComponentInterfaceRange & Range)
```

Границы Ctags · строки 132–132

```
132 Возвращает TComponentInterfaceIterator<T>(TComponentInterfaceIterator<T>::EndTag, Range.Begin)
```

<a id="sym-1286014"></a>

## FPrimitiveLODStats::FPrimitiveLODStats

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 35 · function

```
FPrimitiveLODStats::FPrimitiveLODStats(int32 InLOD)
```

AST · строки 35–38

```
35 Инициализирует — : LODIndex(InLOD)
37 Пустое тело функции.
```

<a id="sym-1286015"></a>

## FPrimitiveLODStats::FPrimitiveLODStats

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 40 · prototype

```
FPrimitiveLODStats::FPrimitiveLODStats(const FPrimitiveLODStats & Other)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286016"></a>

## FPrimitiveLODStats::FPrimitiveLODStats

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 41 · prototype

```
FPrimitiveLODStats::FPrimitiveLODStats(FPrimitiveLODStats && Other)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286017"></a>

## FPrimitiveLODStats::operator =

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 43 · prototype

```
FPrimitiveLODStats & FPrimitiveLODStats::operator =(const FPrimitiveLODStats & RHS)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1286018"></a>

## FPrimitiveLODStats::operator =

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 44 · prototype

```
FPrimitiveLODStats & FPrimitiveLODStats::operator =(FPrimitiveLODStats && RHS)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1286019"></a>

## FPrimitiveLODStats::GetDrawCount

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 46 · function

```
int32 FPrimitiveLODStats::GetDrawCount() const
```

AST · строки 46–49

```
48 Возвращает Sections * MaterialIndices.Num()
```

<a id="sym-1286020"></a>

## TComponentInterfaceProvider::TComponentInterfaceProvider

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 64 · function

```
TComponentInterfaceProvider::TComponentInterfaceProvider(UClass * InClass,TFunction<T * (UObject *)> InProvider)
```

AST · строки 64–67

```
65 Инициализирует — : Class(InClass) , Provider(InProvider)
67 Пустое тело функции.
```

<a id="sym-1286021"></a>

## TComponentInterfaceProvider::TComponentInterfaceProvider

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 69 · function

```
TComponentInterfaceProvider::TComponentInterfaceProvider(UClass * InClass,TFunction<TArray<T * > (UObject *)> InCollectionProvider)
```

AST · строки 69–72

```
70 Инициализирует — : Class(InClass) , CollectionProvider(InCollectionProvider)
72 Пустое тело функции.
```

<a id="sym-1286022"></a>

## TComponentInterfaceProvider::Provides

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 79 · prototype

```
T * TComponentInterfaceProvider::Provides(UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320679)

<a id="sym-1286023"></a>

## TComponentInterfaceProvider::Provides

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 80 · prototype

```
void TComponentInterfaceProvider::Provides(UObject * SourceObject,TArray<T * > & OutResults)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320681)

<a id="sym-1286024"></a>

## TComponentInterfaceProvider::Provides

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 81 · prototype

```
void TComponentInterfaceProvider::Provides(UObject * SourceObject,TFunctionRef<EIteration (T *)>)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320683)

<a id="sym-1286025"></a>

## TComponentInterfaceImplementation::TComponentInterfaceImplementation

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 88 · function

```
TComponentInterfaceImplementation::TComponentInterfaceImplementation(UClass * InClass,TFunction<T * (UObject *)> InResolver)
```

AST · строки 88–91

```
89 Инициализирует — : Class(InClass) , Resolver(InResolver)
91 Пустое тело функции.
```

<a id="sym-1286026"></a>

## TComponentInterfaceImplementation::TComponentInterfaceImplementation

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 93 · function

```
TComponentInterfaceImplementation::TComponentInterfaceImplementation(UClass * InClass,TFunction<TArray<T * > (UObject *)> InCollectionResolver)
```

AST · строки 93–96

```
94 Инициализирует — : Class(InClass) , CollectionResolver(InCollectionResolver)
96 Пустое тело функции.
```

<a id="sym-1286027"></a>

## TComponentInterfaceBase::AddImplementer

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 112 · prototype

```
void TComponentInterfaceBase::AddImplementer(const TComponentInterfaceImplementation<T> & Implementer)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320674)

<a id="sym-1286028"></a>

## TComponentInterfaceBase::RemoveImplementer

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 113 · prototype

```
void TComponentInterfaceBase::RemoveImplementer(const UClass * ImplementerClass)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320675)

<a id="sym-1286029"></a>

## TComponentInterfaceBase::AddProvider

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 114 · prototype

```
void TComponentInterfaceBase::AddProvider(const TComponentInterfaceProvider<T> & Provider)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320677)

<a id="sym-1286030"></a>

## TComponentInterfaceBase::RemoveProvider

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 115 · prototype

```
void TComponentInterfaceBase::RemoveProvider(const UClass * ProviderClass)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320678)

<a id="sym-1286031"></a>

## TComponentInterfaceBase::GetImplementers

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 119 · prototype

```
TArray<TComponentInterfaceImplementation<T>> & TComponentInterfaceBase::GetImplementers()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320676)

<a id="sym-1286032"></a>

## IPrimitiveComponent::IsRenderStateCreated

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 128 · prototype

```
bool IPrimitiveComponent::IsRenderStateCreated() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286033"></a>

## IPrimitiveComponent::IsRenderStateDirty

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 129 · prototype

```
bool IPrimitiveComponent::IsRenderStateDirty() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286034"></a>

## IPrimitiveComponent::ShouldCreateRenderState

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 130 · prototype

```
bool IPrimitiveComponent::ShouldCreateRenderState() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286035"></a>

## IPrimitiveComponent::IsRegistered

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 131 · prototype

```
bool IPrimitiveComponent::IsRegistered() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286036"></a>

## IPrimitiveComponent::IsUnreachable

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 132 · prototype

```
bool IPrimitiveComponent::IsUnreachable() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286037"></a>

## IPrimitiveComponent::IsStaticMobility

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 133 · prototype

```
bool IPrimitiveComponent::IsStaticMobility() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286038"></a>

## IPrimitiveComponent::IsMipStreamingForced

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 134 · prototype

```
bool IPrimitiveComponent::IsMipStreamingForced() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286039"></a>

## IPrimitiveComponent::GetWorld

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 136 · prototype

```
UWorld * IPrimitiveComponent::GetWorld() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286040"></a>

## IPrimitiveComponent::GetScene

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 137 · prototype

```
FSceneInterface * IPrimitiveComponent::GetScene() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286041"></a>

## IPrimitiveComponent::GetSceneProxy

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 138 · prototype

```
FPrimitiveSceneProxy * IPrimitiveComponent::GetSceneProxy() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286042"></a>

## IPrimitiveComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 139 · prototype

```
void IPrimitiveComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286043"></a>

## IPrimitiveComponent::MarkRenderStateDirty

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 140 · prototype

```
void IPrimitiveComponent::MarkRenderStateDirty()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286044"></a>

## IPrimitiveComponent::DestroyRenderState

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 141 · prototype

```
void IPrimitiveComponent::DestroyRenderState()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286045"></a>

## IPrimitiveComponent::CreateRenderState

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 142 · prototype

```
void IPrimitiveComponent::CreateRenderState(FRegisterComponentContext * Context)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286046"></a>

## IPrimitiveComponent::GetName

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 143 · prototype

```
FString IPrimitiveComponent::GetName() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286047"></a>

## IPrimitiveComponent::GetFullName

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 144 · prototype

```
FString IPrimitiveComponent::GetFullName() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286048"></a>

## IPrimitiveComponent::GetTransform

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 145 · prototype

```
FTransform IPrimitiveComponent::GetTransform() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286049"></a>

## IPrimitiveComponent::GetBounds

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 146 · prototype

```
const FBoxSphereBounds & IPrimitiveComponent::GetBounds() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286050"></a>

## IPrimitiveComponent::GetLastRenderTimeOnScreen

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 147 · prototype

```
float IPrimitiveComponent::GetLastRenderTimeOnScreen() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286051"></a>

## IPrimitiveComponent::GetPrimitiveStats

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 148 · prototype

```
void IPrimitiveComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286052"></a>

## IPrimitiveComponent::GetUObject

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 149 · prototype

```
UObject * IPrimitiveComponent::GetUObject()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286053"></a>

## IPrimitiveComponent::GetUObject

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 150 · prototype

```
const UObject * IPrimitiveComponent::GetUObject() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286054"></a>

## IPrimitiveComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 151 · prototype

```
void IPrimitiveComponent::PrecachePSOs()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286055"></a>

## IPrimitiveComponent::GetUObject

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 155 · function

```
const T * IPrimitiveComponent::GetUObject() const
```

AST · строки 155–155

```
155 Возвращает Cast<T>(GetUObject())
```

<a id="sym-1286056"></a>

## IPrimitiveComponent::GetUObject

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 158 · function

```
T * IPrimitiveComponent::GetUObject()
```

AST · строки 158–158

```
158 Возвращает Cast<T>(GetUObject())
```

<a id="sym-1286057"></a>

## IPrimitiveComponent::GetOwner

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 160 · prototype

```
UObject * IPrimitiveComponent::GetOwner() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286058"></a>

## IPrimitiveComponent::GetOwner

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 164 · function

```
T * IPrimitiveComponent::GetOwner()
```

AST · строки 164–164

```
164 Возвращает Cast<T>(GetOwner())
```

<a id="sym-1286059"></a>

## IPrimitiveComponent::GetOwnerName

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 166 · prototype

```
FString IPrimitiveComponent::GetOwnerName() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286060"></a>

## IPrimitiveComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 167 · prototype

```
FPrimitiveSceneProxy * IPrimitiveComponent::CreateSceneProxy()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286061"></a>

## IPrimitiveComponent::GetStreamingState

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 170 · prototype

```
FRenderAssetOwnerStreamingState & IPrimitiveComponent::GetStreamingState() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286062"></a>

## IPrimitiveComponent::GetComponentLevel

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 171 · prototype

```
ULevel * IPrimitiveComponent::GetComponentLevel() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286063"></a>

## IPrimitiveComponent::GetLODParentPrimitive

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 172 · prototype

```
IPrimitiveComponent * IPrimitiveComponent::GetLODParentPrimitive() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286064"></a>

## IPrimitiveComponent::GetMinDrawDistance

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 173 · prototype

```
float IPrimitiveComponent::GetMinDrawDistance() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286065"></a>

## IPrimitiveComponent::GetStreamingScale

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 174 · prototype

```
float IPrimitiveComponent::GetStreamingScale() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286066"></a>

## IPrimitiveComponent::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 176 · prototype

```
void IPrimitiveComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286067"></a>

## IPrimitiveComponent::GetStreamableNaniteAsset

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 180 · prototype

```
UStreamableRenderAsset * IPrimitiveComponent::GetStreamableNaniteAsset() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286068"></a>

## IPrimitiveComponent::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 183 · function

```
void IPrimitiveComponent::GetStreamableRenderAssetInfo(TArray<FStreamingRenderAssetPrimitiveInfo> & StreamableRenderAssets) const
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1286069"></a>

## IPrimitiveComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 186 · prototype

```
void IPrimitiveComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286070"></a>

## IPrimitiveComponent::CreateMeshHitProxy

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 189 · prototype

```
HHitProxy * IPrimitiveComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286071"></a>

## IPrimitiveComponent::CreatePrimitiveHitProxies

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 191 · prototype

```
HHitProxy * IPrimitiveComponent::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286072"></a>

## IStaticMeshComponent::OnMeshRebuild

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 198 · prototype

```
void IStaticMeshComponent::OnMeshRebuild(bool bRenderDataChanged)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286073"></a>

## IStaticMeshComponent::PreStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 199 · prototype

```
void IStaticMeshComponent::PreStaticMeshCompilation()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286074"></a>

## IStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 200 · prototype

```
void IStaticMeshComponent::PostStaticMeshCompilation()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286075"></a>

## IStaticMeshComponent::GetStaticMesh

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 202 · prototype

```
UStaticMesh * IStaticMeshComponent::GetStaticMesh() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286076"></a>

## IStaticMeshComponent::GetPrimitiveComponentInterface

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 204 · prototype

```
IPrimitiveComponent * IStaticMeshComponent::GetPrimitiveComponentInterface()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286077"></a>

## IStaticMeshComponent::GetPrimitiveComponentInterface

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 205 · function

```
const IPrimitiveComponent * IStaticMeshComponent::GetPrimitiveComponentInterface() const
```

AST · строки 205–209

```
208 Возвращает (const_cast<IStaticMeshComponent*>(this))->GetPrimitiveComponentInterface()
```

<a id="sym-1286078"></a>

## ISkinnedMeshComponent::PostAssetCompilation

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 216 · prototype

```
void ISkinnedMeshComponent::PostAssetCompilation()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286079"></a>

## ISkinnedMeshComponent::PostSkeletalHierarchyChange

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 217 · prototype

```
void ISkinnedMeshComponent::PostSkeletalHierarchyChange()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286080"></a>

## ISkinnedMeshComponent::GetSkinnedAsset

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 219 · prototype

```
USkinnedAsset * ISkinnedMeshComponent::GetSkinnedAsset() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286081"></a>

## ISkinnedMeshComponent::GetPrimitiveComponentInterface

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 221 · prototype

```
IPrimitiveComponent * ISkinnedMeshComponent::GetPrimitiveComponentInterface()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1286082"></a>

## ISkinnedMeshComponent::GetPrimitiveComponentInterface

Source/Runtime/Engine/Classes/Components/ComponentInterfaces.h, строка 222 · function

```
const IPrimitiveComponent * ISkinnedMeshComponent::GetPrimitiveComponentInterface() const
```

AST · строки 222–226

```
225 Возвращает (const_cast<ISkinnedMeshComponent*>(this))->GetPrimitiveComponentInterface()
```

<a id="sym-1286083"></a>

## UDecalComponent::GetFadeStartDelay

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 69 · prototype

```
float UDecalComponent::GetFadeStartDelay() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320698)

<a id="sym-1286084"></a>

## UDecalComponent::GetFadeDuration

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 72 · prototype

```
float UDecalComponent::GetFadeDuration() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320699)

<a id="sym-1286085"></a>

## UDecalComponent::GetFadeInStartDelay

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 75 · prototype

```
float UDecalComponent::GetFadeInStartDelay() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320701)

<a id="sym-1286086"></a>

## UDecalComponent::GetFadeInDuration

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 78 · prototype

```
float UDecalComponent::GetFadeInDuration() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320700)

<a id="sym-1286087"></a>

## UDecalComponent::SetFadeOut

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 98 · prototype

```
void UDecalComponent::SetFadeOut(float StartDelay,float Duration,bool DestroyOwnerAfterFade=true)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320702)

Комментарий исходника

```
Sets the decal's fade start time, duration and if the owning actor should be destroyed after the decal is fully faded out.
The default value of 0 for FadeStartDelay and FadeDuration makes the decal persistent. See DecalLifetimeOpacity material 
node to control the look of "fading out."

@param StartDelay - Time in seconds to wait before beginning to fade out the decal.
@param Duration - Time in second for the decal to fade out.
@param DestroyOwnerAfterFade - Should the owning actor automatically be destroyed after it is completely faded out.
```

<a id="sym-1286088"></a>

## UDecalComponent::SetFadeIn

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 101 · prototype

```
void UDecalComponent::SetFadeIn(float StartDelay,float Duration)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320703)

<a id="sym-1286089"></a>

## UDecalComponent::SetFadeScreenSize

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 105 · prototype

```
void UDecalComponent::SetFadeScreenSize(float NewFadeScreenSize)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320704)

Комментарий исходника

```
Set the FadeScreenSize for this decal component
```

<a id="sym-1286090"></a>

## UDecalComponent::SetSortOrder

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 109 · prototype

```
void UDecalComponent::SetSortOrder(int32 Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320705)

Комментарий исходника

```
Sets the sort order for the decal component. Higher values draw later (on top). This will force the decal to reattach
```

<a id="sym-1286091"></a>

## UDecalComponent::SetDecalColor

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 113 · prototype

```
void UDecalComponent::SetDecalColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320706)

Комментарий исходника

```
Sets the decal color.
```

<a id="sym-1286092"></a>

## UDecalComponent::SetDecalMaterial

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 117 · prototype

```
void UDecalComponent::SetDecalMaterial(class UMaterialInterface * NewDecalMaterial)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320707)

Комментарий исходника

```
setting decal material on decal component. This will force the decal to reattach
```

<a id="sym-1286093"></a>

## UDecalComponent::GetDecalMaterial

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 121 · prototype

```
class:UMaterialInterface * UDecalComponent::GetDecalMaterial() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320712)

Комментарий исходника

```
Accessor for decal material
```

<a id="sym-1286094"></a>

## UDecalComponent::CreateDynamicMaterialInstance

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 125 · prototype

```
class:UMaterialInstanceDynamic * UDecalComponent::CreateDynamicMaterialInstance()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320713)

Комментарий исходника

```
Utility to allocate a new Dynamic Material Instance, set its parent to the currently applied material, and assign it
```

<a id="sym-1286095"></a>

## UDecalComponent::PushSelectionToProxy

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 136 · prototype

```
void UDecalComponent::PushSelectionToProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320711)

Комментарий исходника

```
Pushes new selection state to the render thread primitive proxy
```

<a id="sym-1286096"></a>

## UDecalComponent::LifeSpanCallback

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 143 · prototype

```
void UDecalComponent::LifeSpanCallback()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320697)

Комментарий исходника

```
Called when the life span of the decal has been exceeded
```

<a id="sym-1286097"></a>

## UDecalComponent::GetPSOPrecacheComponentData

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 151 · function

```
FPSOPrecacheComponentData & UDecalComponent::GetPSOPrecacheComponentData()
```

Границы Ctags · строки 151–151

```
151 Возвращает PSOPrecacheComponentData
```

<a id="sym-1286098"></a>

## UDecalComponent::SetLifeSpan

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 153 · prototype

```
void UDecalComponent::SetLifeSpan(const float LifeSpan)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320696)

<a id="sym-1286099"></a>

## UDecalComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 160 · prototype

```
void UDecalComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320714)

Комментарий исходника

```
Retrieves the materials used in this component

@param OutMaterials	The list of used materials.
```

<a id="sym-1286100"></a>

## UDecalComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 162 · prototype

```
FDeferredDecalProxy * UDecalComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320715)

<a id="sym-1286101"></a>

## UDecalComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 163 · function

```
int32 UDecalComponent::GetNumMaterials() const
```

AST · строки 163–166

```
165 Возвращает 1
```

<a id="sym-1286102"></a>

## UDecalComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 168 · function

```
UMaterialInterface * UDecalComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 168–171

```
170 Возвращает (ElementIndex == 0) ? DecalMaterial : NULL
```

<a id="sym-1286103"></a>

## UDecalComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 172 · function

```
void UDecalComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

AST · строки 172–178

```
174 Если (ElementIndex == 0)
176   Вызывает SetDecalMaterial(InMaterial)
```

<a id="sym-1286104"></a>

## UDecalComponent::OnRegister

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 182 · prototype

```
void UDecalComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320717)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1286105"></a>

## UDecalComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 183 · prototype

```
void UDecalComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320719)

<a id="sym-1286106"></a>

## UDecalComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 184 · prototype

```
void UDecalComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320720)

<a id="sym-1286107"></a>

## UDecalComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 185 · prototype

```
void UDecalComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320723)

<a id="sym-1286108"></a>

## UDecalComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 186 · prototype

```
void UDecalComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320721)

<a id="sym-1286109"></a>

## UDecalComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 187 · prototype

```
const UObject * UDecalComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320722)

<a id="sym-1286110"></a>

## UDecalComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 188 · prototype

```
void UDecalComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320709)

<a id="sym-1286111"></a>

## UDecalComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 190 · prototype

```
void UDecalComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320724)

<a id="sym-1286112"></a>

## UDecalComponent::Serialize

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 195 · prototype

```
void UDecalComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320693)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1286113"></a>

## UDecalComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 196 · prototype

```
bool UDecalComponent::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320694)

<a id="sym-1286114"></a>

## UDecalComponent::PostLoad

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 197 · prototype

```
void UDecalComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320708)

<a id="sym-1286115"></a>

## UDecalComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 202 · prototype

```
bool UDecalComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320695)

<a id="sym-1286116"></a>

## UDecalComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 204 · prototype

```
FBoxSphereBounds UDecalComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320716)

<a id="sym-1286117"></a>

## UDecalComponent::GetTransformIncludingDecalSize

Source/Runtime/Engine/Classes/Components/DecalComponent.h, строка 207 · function

```
FTransform UDecalComponent::GetTransformIncludingDecalSize() const
```

AST · строки 207–213

```
209 Объявляет — FTransform Ret = GetComponentToWorld();
210 Вызывает Ret.SetScale3D(Ret.GetScale3D() * DecalSize)
212 Возвращает Ret
```

<a id="sym-1286118"></a>

## UDirectionalLightComponent::SetDynamicShadowDistanceMovableLight

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 266 · prototype

```
void UDirectionalLightComponent::SetDynamicShadowDistanceMovableLight(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320783)

<a id="sym-1286119"></a>

## UDirectionalLightComponent::SetDynamicShadowDistanceStationaryLight

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 269 · prototype

```
void UDirectionalLightComponent::SetDynamicShadowDistanceStationaryLight(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320784)

<a id="sym-1286120"></a>

## UDirectionalLightComponent::SetDynamicShadowCascades

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 272 · prototype

```
void UDirectionalLightComponent::SetDynamicShadowCascades(int32 NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320785)

<a id="sym-1286121"></a>

## UDirectionalLightComponent::SetCascadeDistributionExponent

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 275 · prototype

```
void UDirectionalLightComponent::SetCascadeDistributionExponent(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320786)

<a id="sym-1286122"></a>

## UDirectionalLightComponent::SetCascadeTransitionFraction

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 278 · prototype

```
void UDirectionalLightComponent::SetCascadeTransitionFraction(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320787)

<a id="sym-1286123"></a>

## UDirectionalLightComponent::SetShadowDistanceFadeoutFraction

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 281 · prototype

```
void UDirectionalLightComponent::SetShadowDistanceFadeoutFraction(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320788)

<a id="sym-1286124"></a>

## UDirectionalLightComponent::SetShadowCascadeBiasDistribution

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 284 · prototype

```
void UDirectionalLightComponent::SetShadowCascadeBiasDistribution(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320789)

<a id="sym-1286125"></a>

## UDirectionalLightComponent::SetEnableLightShaftOcclusion

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 287 · prototype

```
void UDirectionalLightComponent::SetEnableLightShaftOcclusion(bool bNewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320790)

<a id="sym-1286126"></a>

## UDirectionalLightComponent::SetOcclusionMaskDarkness

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 290 · prototype

```
void UDirectionalLightComponent::SetOcclusionMaskDarkness(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320792)

<a id="sym-1286127"></a>

## UDirectionalLightComponent::SetOcclusionDepthRange

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 293 · prototype

```
void UDirectionalLightComponent::SetOcclusionDepthRange(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320793)

<a id="sym-1286128"></a>

## UDirectionalLightComponent::SetLightShaftOverrideDirection

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 296 · prototype

```
void UDirectionalLightComponent::SetLightShaftOverrideDirection(FVector NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320794)

<a id="sym-1286129"></a>

## UDirectionalLightComponent::SetLightSourceAngle

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 299 · prototype

```
void UDirectionalLightComponent::SetLightSourceAngle(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320796)

<a id="sym-1286130"></a>

## UDirectionalLightComponent::SetLightSourceSoftAngle

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 302 · prototype

```
void UDirectionalLightComponent::SetLightSourceSoftAngle(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320798)

<a id="sym-1286131"></a>

## UDirectionalLightComponent::SetShadowSourceAngleFactor

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 305 · prototype

```
void UDirectionalLightComponent::SetShadowSourceAngleFactor(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320800)

<a id="sym-1286132"></a>

## UDirectionalLightComponent::SetShadowAmount

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 308 · prototype

```
void UDirectionalLightComponent::SetShadowAmount(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320802)

<a id="sym-1286133"></a>

## UDirectionalLightComponent::SetAtmosphereSunLight

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 311 · prototype

```
void UDirectionalLightComponent::SetAtmosphereSunLight(bool bNewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320803)

<a id="sym-1286134"></a>

## UDirectionalLightComponent::SetAtmosphereSunLightIndex

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 314 · prototype

```
void UDirectionalLightComponent::SetAtmosphereSunLightIndex(int32 NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320804)

<a id="sym-1286135"></a>

## UDirectionalLightComponent::SetAtmosphereSunDiskColorScale

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 317 · prototype

```
void UDirectionalLightComponent::SetAtmosphereSunDiskColorScale(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320805)

<a id="sym-1286136"></a>

## UDirectionalLightComponent::SetForwardShadingPriority

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 320 · prototype

```
void UDirectionalLightComponent::SetForwardShadingPriority(int32 NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320807)

<a id="sym-1286137"></a>

## UDirectionalLightComponent::GetLightPosition

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 323 · prototype

```
FVector4 UDirectionalLightComponent::GetLightPosition() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320780)

Комментарий исходника

```
~ Begin ULightComponent Interface
```

<a id="sym-1286138"></a>

## UDirectionalLightComponent::GetLightType

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 324 · prototype

```
ELightComponentType UDirectionalLightComponent::GetLightType() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320781)

<a id="sym-1286139"></a>

## UDirectionalLightComponent::GetLightmassSettings

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 325 · function

```
FLightmassLightSettings UDirectionalLightComponent::GetLightmassSettings() const
```

AST · строки 325–328

```
327 Возвращает LightmassSettings
```

<a id="sym-1286140"></a>

## UDirectionalLightComponent::GetUniformPenumbraSize

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 330 · prototype

```
float UDirectionalLightComponent::GetUniformPenumbraSize() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320782)

<a id="sym-1286141"></a>

## UDirectionalLightComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 332 · prototype

```
FLightSceneProxy * UDirectionalLightComponent::CreateSceneProxy() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320779)

<a id="sym-1286142"></a>

## UDirectionalLightComponent::IsUsedAsAtmosphereSunLight

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 333 · function

```
bool UDirectionalLightComponent::IsUsedAsAtmosphereSunLight() const
```

AST · строки 333–336

```
335 Возвращает bAtmosphereSunLight
```

<a id="sym-1286143"></a>

## UDirectionalLightComponent::GetAtmosphereSunLightIndex

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 337 · function

```
uint8 UDirectionalLightComponent::GetAtmosphereSunLightIndex() const
```

AST · строки 337–340

```
339 Возвращает static_cast<uint8>(AtmosphereSunLightIndex)
```

<a id="sym-1286144"></a>

## UDirectionalLightComponent::GetAtmosphereSunDiskColorScale

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 341 · function

```
FLinearColor UDirectionalLightComponent::GetAtmosphereSunDiskColorScale() const
```

AST · строки 341–344

```
343 Возвращает AtmosphereSunDiskColorScale
```

<a id="sym-1286145"></a>

## UDirectionalLightComponent::GetLightUnits

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 345 · prototype

```
ELightUnits UDirectionalLightComponent::GetLightUnits() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320810)

<a id="sym-1286146"></a>

## UDirectionalLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 350 · prototype

```
void UDirectionalLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320777)

<a id="sym-1286147"></a>

## UDirectionalLightComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 351 · prototype

```
bool UDirectionalLightComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320778)

<a id="sym-1286148"></a>

## UDirectionalLightComponent::ForceActorNonSpatiallyLoaded

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 352 · function

```
bool UDirectionalLightComponent::ForceActorNonSpatiallyLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 352–352

```
352 Возвращает true
```

<a id="sym-1286149"></a>

## UDirectionalLightComponent::Serialize

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 354 · prototype

```
void UDirectionalLightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320808)

<a id="sym-1286150"></a>

## UDirectionalLightComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/DirectionalLightComponent.h, строка 357 · prototype

```
void UDirectionalLightComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320809)

<a id="sym-1286151"></a>

## UDrawFrustumComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/DrawFrustumComponent.h, строка 53 · prototype

```
FPrimitiveSceneProxy * UDrawFrustumComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320818)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1286152"></a>

## UDrawFrustumComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/DrawFrustumComponent.h, строка 54 · prototype

```
FBoxSphereBounds UDrawFrustumComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320819)

<a id="sym-1286153"></a>

## UDrawFrustumComponent::GetIgnoreBoundsForEditorFocus

Source/Runtime/Engine/Classes/Components/DrawFrustumComponent.h, строка 57 · function

```
bool UDrawFrustumComponent::GetIgnoreBoundsForEditorFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1286154"></a>

## UDrawSphereComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/DrawSphereComponent.h, строка 24 · prototype

```
bool UDrawSphereComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320821)

<a id="sym-1286155"></a>

## UDrawSphereComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/DrawSphereComponent.h, строка 25 · prototype

```
bool UDrawSphereComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320822)

<a id="sym-1286156"></a>

## UExponentialHeightFogComponent::SetFogDensity

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 251 · prototype

```
void UExponentialHeightFogComponent::SetFogDensity(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:51 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , FogDensity)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от FogDensity. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286157"></a>

## UExponentialHeightFogComponent::SetSecondFogDensity

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 254 · prototype

```
void UExponentialHeightFogComponent::SetSecondFogDensity(float Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286158"></a>

## UExponentialHeightFogComponent::SetFogInscatteringColor

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 257 · prototype

```
void UExponentialHeightFogComponent::SetFogInscatteringColor(FLinearColor Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320832)

<a id="sym-1286159"></a>

## UExponentialHeightFogComponent::SetInscatteringColorCubemap

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 260 · prototype

```
void UExponentialHeightFogComponent::SetInscatteringColorCubemap(UTextureCube * Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320833)

<a id="sym-1286160"></a>

## UExponentialHeightFogComponent::SetInscatteringColorCubemapAngle

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 263 · prototype

```
void UExponentialHeightFogComponent::SetInscatteringColorCubemapAngle(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:54 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , InscatteringColorCubemapAngle)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от InscatteringColorCubemapAngle. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286161"></a>

## UExponentialHeightFogComponent::SetFullyDirectionalInscatteringColorDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 266 · prototype

```
void UExponentialHeightFogComponent::SetFullyDirectionalInscatteringColorDistance(float Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320834)

<a id="sym-1286162"></a>

## UExponentialHeightFogComponent::SetNonDirectionalInscatteringColorDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 269 · prototype

```
void UExponentialHeightFogComponent::SetNonDirectionalInscatteringColorDistance(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:56 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , NonDirectionalInscatteringColorDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от NonDirectionalInscatteringColorDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286163"></a>

## UExponentialHeightFogComponent::SetInscatteringTextureTint

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 272 · prototype

```
void UExponentialHeightFogComponent::SetInscatteringTextureTint(FLinearColor Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:55 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(FLinearColor, , InscatteringTextureTint)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от InscatteringTextureTint. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286164"></a>

## UExponentialHeightFogComponent::SetDirectionalInscatteringExponent

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 275 · prototype

```
void UExponentialHeightFogComponent::SetDirectionalInscatteringExponent(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:57 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , DirectionalInscatteringExponent)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от DirectionalInscatteringExponent. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286165"></a>

## UExponentialHeightFogComponent::SetDirectionalInscatteringStartDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 278 · prototype

```
void UExponentialHeightFogComponent::SetDirectionalInscatteringStartDistance(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:58 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , DirectionalInscatteringStartDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от DirectionalInscatteringStartDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286166"></a>

## UExponentialHeightFogComponent::SetDirectionalInscatteringColor

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 281 · prototype

```
void UExponentialHeightFogComponent::SetDirectionalInscatteringColor(FLinearColor Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320835)

<a id="sym-1286167"></a>

## UExponentialHeightFogComponent::SetSecondFogHeightOffset

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 284 · prototype

```
void UExponentialHeightFogComponent::SetSecondFogHeightOffset(float Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320836)

<a id="sym-1286168"></a>

## UExponentialHeightFogComponent::SetFogHeightFalloff

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 287 · prototype

```
void UExponentialHeightFogComponent::SetFogHeightFalloff(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:52 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , FogHeightFalloff)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от FogHeightFalloff. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286169"></a>

## UExponentialHeightFogComponent::SetSecondFogHeightFalloff

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 290 · prototype

```
void UExponentialHeightFogComponent::SetSecondFogHeightFalloff(float Value)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320837)

<a id="sym-1286170"></a>

## UExponentialHeightFogComponent::SetFogMaxOpacity

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 293 · prototype

```
void UExponentialHeightFogComponent::SetFogMaxOpacity(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:59 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , FogMaxOpacity)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от FogMaxOpacity. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286171"></a>

## UExponentialHeightFogComponent::SetStartDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 296 · prototype

```
void UExponentialHeightFogComponent::SetStartDistance(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:60 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , StartDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от StartDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286172"></a>

## UExponentialHeightFogComponent::SetEndDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 299 · prototype

```
void UExponentialHeightFogComponent::SetEndDistance(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:61 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , EndDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от EndDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286173"></a>

## UExponentialHeightFogComponent::SetFogCutoffDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 302 · prototype

```
void UExponentialHeightFogComponent::SetFogCutoffDistance(float Value)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:62 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , FogCutoffDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от FogCutoffDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286174"></a>

## UExponentialHeightFogComponent::SetVolumetricFog

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 305 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFog(bool bNewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320838)

<a id="sym-1286175"></a>

## UExponentialHeightFogComponent::SetVolumetricFogScatteringDistribution

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 308 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogScatteringDistribution(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:63 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , VolumetricFogScatteringDistribution)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogScatteringDistribution. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286176"></a>

## UExponentialHeightFogComponent::SetVolumetricFogExtinctionScale

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 311 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogExtinctionScale(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:66 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , VolumetricFogExtinctionScale)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogExtinctionScale. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286177"></a>

## UExponentialHeightFogComponent::SetVolumetricFogAlbedo

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 314 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogAlbedo(FColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:64 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(FColor, , VolumetricFogAlbedo)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogAlbedo. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286178"></a>

## UExponentialHeightFogComponent::SetVolumetricFogEmissive

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 317 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogEmissive(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:65 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(FLinearColor, , VolumetricFogEmissive)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogEmissive. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286179"></a>

## UExponentialHeightFogComponent::SetVolumetricFogDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 320 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogDistance(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:67 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , VolumetricFogDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286180"></a>

## UExponentialHeightFogComponent::SetVolumetricFogStartDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 323 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogStartDistance(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:68 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , VolumetricFogStartDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogStartDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286181"></a>

## UExponentialHeightFogComponent::SetVolumetricFogNearFadeInDistance

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 326 · prototype

```
void UExponentialHeightFogComponent::SetVolumetricFogNearFadeInDistance(float NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:69 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(float, , VolumetricFogNearFadeInDistance)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от VolumetricFogNearFadeInDistance. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286182"></a>

## UExponentialHeightFogComponent::SetSecondFogData

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 329 · prototype

```
void UExponentialHeightFogComponent::SetSecondFogData(FExponentialHeightFogData NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320839)

<a id="sym-1286183"></a>

## UExponentialHeightFogComponent::SetHoldout

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 332 · prototype

```
void UExponentialHeightFogComponent::SetHoldout(bool bNewHoldout)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320840)

<a id="sym-1286184"></a>

## UExponentialHeightFogComponent::SetRenderInMainPass

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 335 · prototype

```
void UExponentialHeightFogComponent::SetRenderInMainPass(bool bValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320841)

<a id="sym-1286185"></a>

## UExponentialHeightFogComponent::SetSkyAtmosphereAmbientContributionColorScale

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 338 · prototype

```
void UExponentialHeightFogComponent::SetSkyAtmosphereAmbientContributionColorScale(FLinearColor NewValue)
```

Реализация в макросе · Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp, строки 272–281

```
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:53 Элемент списка — UEXPONENTIALHEIGHTFOG_VARIABLE(FLinearColor, , SkyAtmosphereAmbientContributionColorScale)
Source/Runtime/Engine/Private/Components/ExponentialHeightFogComponent.cpp:272–281 Проверяет, отличается ли новое значение от SkyAtmosphereAmbientContributionColorScale. При выполнении проверки обновляет поле. Записывает переданное значение напрямую. В сборке WITH_STATE_STREAM_ACTOR при включённом UseExponentialHeightFogStateStream передаёт поле в динамическое состояние, вызывает Handle.Update(Ds) и выходит. На оставшемся пути вызывает MarkRenderStateDirty().
```

<a id="sym-1286186"></a>

## UExponentialHeightFogComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 342 · prototype

```
void UExponentialHeightFogComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320825)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1286187"></a>

## UExponentialHeightFogComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 343 · prototype

```
void UExponentialHeightFogComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320826)

<a id="sym-1286188"></a>

## UExponentialHeightFogComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 344 · prototype

```
void UExponentialHeightFogComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320827)

<a id="sym-1286189"></a>

## UExponentialHeightFogComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 345 · prototype

```
void UExponentialHeightFogComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320828)

<a id="sym-1286190"></a>

## UExponentialHeightFogComponent::AddFogIfNeeded

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 348 · prototype

```
void UExponentialHeightFogComponent::AddFogIfNeeded()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320824)

<a id="sym-1286191"></a>

## UExponentialHeightFogComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 357 · prototype

```
bool UExponentialHeightFogComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320829)

<a id="sym-1286192"></a>

## UExponentialHeightFogComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 358 · prototype

```
void UExponentialHeightFogComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320830)

<a id="sym-1286193"></a>

## UExponentialHeightFogComponent::Serialize

Source/Runtime/Engine/Classes/Components/ExponentialHeightFogComponent.h, строка 360 · prototype

```
void UExponentialHeightFogComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320842)

<a id="sym-1286194"></a>

## FExternalMorphSetWeights::UpdateNumActiveMorphTargets

Source/Runtime/Engine/Classes/Components/ExternalMorphSet.h, строка 22 · prototype

```
void FExternalMorphSetWeights::UpdateNumActiveMorphTargets()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322635)

Комментарий исходника

```
Update the number of active morph targets.
```

<a id="sym-1286195"></a>

## FExternalMorphSetWeights::ZeroWeights

Source/Runtime/Engine/Classes/Components/ExternalMorphSet.h, строка 25 · prototype

```
void FExternalMorphSetWeights::ZeroWeights(bool bZeroNumActiveMorphTargets=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322636)

Комментарий исходника

```
Set all weights to 0. Optionally set the NumActiveMorphTargets to zero as well.
```

<a id="sym-1286196"></a>

## FExternalMorphWeightData::UpdateNumActiveMorphTargets

Source/Runtime/Engine/Classes/Components/ExternalMorphSet.h, строка 44 · prototype

```
void FExternalMorphWeightData::UpdateNumActiveMorphTargets()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322637)

Комментарий исходника

```
Update the number of active morph targets for all sets.
```

<a id="sym-1286197"></a>

## FExternalMorphWeightData::Reset

Source/Runtime/Engine/Classes/Components/ExternalMorphSet.h, строка 47 · function

```
void FExternalMorphWeightData::Reset()
```

AST · строки 47–47

```
47 Вызывает MorphSets.Reset()
47 Записывает в NumActiveMorphTargets значение 0
```

<a id="sym-1286198"></a>

## FExternalMorphWeightData::HasActiveMorphs

Source/Runtime/Engine/Classes/Components/ExternalMorphSet.h, строка 50 · function

```
bool FExternalMorphWeightData::HasActiveMorphs() const
```

AST · строки 50–50

```
50 Возвращает (NumActiveMorphTargets > 0)
```

<a id="sym-1286199"></a>

## FForceFeedbackManager::FForceFeedbackManager

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 19 · function

```
FForceFeedbackManager::FForceFeedbackManager(UWorld * InWorld)
```

AST · строки 19–22

```
20 Инициализирует — : World(InWorld)
21 Пустое тело функции.
```

<a id="sym-1286200"></a>

## FForceFeedbackManager::Get

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 26 · prototype

```
FForceFeedbackManager * FForceFeedbackManager::Get(UWorld * World,bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320848)

<a id="sym-1286201"></a>

## FForceFeedbackManager::AddActiveComponent

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 28 · prototype

```
void FForceFeedbackManager::AddActiveComponent(UForceFeedbackComponent * ForceFeedbackComponent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320850)

<a id="sym-1286202"></a>

## FForceFeedbackManager::RemoveActiveComponent

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 29 · prototype

```
void FForceFeedbackManager::RemoveActiveComponent(UForceFeedbackComponent * ForceFeedbackComponent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320851)

<a id="sym-1286203"></a>

## FForceFeedbackManager::Update

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 31 · prototype

```
void FForceFeedbackManager::Update(FVector Location,FForceFeedbackValues & Values,const FPlatformUserId UserId) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320856)

<a id="sym-1286204"></a>

## FForceFeedbackManager::DrawDebug

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 33 · prototype

```
void FForceFeedbackManager::DrawDebug(const FVector Location,FDisplayDebugManager & DisplayDebugManager,const FPlatformUserId UserId) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320857)

<a id="sym-1286205"></a>

## FForceFeedbackManager::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 36 · prototype

```
void FForceFeedbackManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320852)

<a id="sym-1286206"></a>

## FForceFeedbackManager::GetReferencerName

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 37 · prototype

```
FString FForceFeedbackManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320853)

<a id="sym-1286207"></a>

## FForceFeedbackManager::GetTickableGameObjectWorld

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 38 · prototype

```
UWorld * FForceFeedbackManager::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320854)

<a id="sym-1286208"></a>

## FForceFeedbackManager::Tick

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 39 · prototype

```
void FForceFeedbackManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320855)

<a id="sym-1286209"></a>

## FForceFeedbackManager::IsTickable

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 40 · prototype

```
bool FForceFeedbackManager::IsTickable() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320858)

<a id="sym-1286210"></a>

## FForceFeedbackManager::GetStatId

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 41 · prototype

```
TStatId FForceFeedbackManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320859)

<a id="sym-1286211"></a>

## FForceFeedbackManager::OnWorldCleanup

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 46 · prototype

```
void FForceFeedbackManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320849)

<a id="sym-1286212"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 53 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnForceFeedbackFinished,UForceFeedbackComponent *,ForceFeedbackComponent)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnForceFeedbackFinished,UForceFeedbackComponent *,ForceFeedbackComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1286213"></a>

## UForceFeedbackComponent::UForceFeedbackComponent

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 65 · prototype

```
UForceFeedbackComponent::UForceFeedbackComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320860)

<a id="sym-1286214"></a>

## UForceFeedbackComponent::SetForceFeedbackEffect

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 108 · prototype

```
void UForceFeedbackComponent::SetForceFeedbackEffect(UForceFeedbackEffect * NewForceFeedbackEffect)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320870)

Комментарий исходника

```
Set what force feedback effect is played by this component
```

<a id="sym-1286215"></a>

## UForceFeedbackComponent::Play

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 112 · prototype

```
void UForceFeedbackComponent::Play(float StartTime=0.f)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320871)

Комментарий исходника

```
Start a feedback effect playing
```

<a id="sym-1286216"></a>

## UForceFeedbackComponent::Stop

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 116 · prototype

```
void UForceFeedbackComponent::Stop()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320872)

Комментарий исходника

```
Stop playing the feedback effect
```

<a id="sym-1286217"></a>

## UForceFeedbackComponent::SetIntensityMultiplier

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 120 · prototype

```
void UForceFeedbackComponent::SetIntensityMultiplier(float NewIntensityMultiplier)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320874)

Комментарий исходника

```
Set a new intensity multiplier
```

<a id="sym-1286218"></a>

## UForceFeedbackComponent::AdjustAttenuation

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 124 · prototype

```
void UForceFeedbackComponent::AdjustAttenuation(const FForceFeedbackAttenuationSettings & InAttenuationSettings)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320876)

Комментарий исходника

```
Modify the attenuation settings of the component
```

<a id="sym-1286219"></a>

## UForceFeedbackComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 128 · prototype

```
void UForceFeedbackComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320861)

<a id="sym-1286220"></a>

## UForceFeedbackComponent::Serialize

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 129 · prototype

```
void UForceFeedbackComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320862)

<a id="sym-1286221"></a>

## UForceFeedbackComponent::Activate

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 134 · prototype

```
void UForceFeedbackComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320868)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1286222"></a>

## UForceFeedbackComponent::Deactivate

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 135 · prototype

```
void UForceFeedbackComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320869)

<a id="sym-1286223"></a>

## UForceFeedbackComponent::OnRegister

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 140 · prototype

```
void UForceFeedbackComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320864)

<a id="sym-1286224"></a>

## UForceFeedbackComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 142 · prototype

```
void UForceFeedbackComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320867)

<a id="sym-1286225"></a>

## UForceFeedbackComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 143 · prototype

```
const UObject * UForceFeedbackComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320866)

<a id="sym-1286226"></a>

## UForceFeedbackComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 144 · prototype

```
bool UForceFeedbackComponent::IsReadyForOwnerToAutoDestroy() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320865)

<a id="sym-1286227"></a>

## UForceFeedbackComponent::GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 148 · prototype

```
const FForceFeedbackAttenuationSettings * UForceFeedbackComponent::GetAttenuationSettingsToApply() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320875)

Комментарий исходника

```
Returns a pointer to the attenuation settings to be used (if any) for this audio component dependent on the ForceFeedbackEffectAttenuation asset or overrides set.
```

<a id="sym-1286228"></a>

## UForceFeedbackComponent::BP_GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 151 · prototype

```
bool UForceFeedbackComponent::BP_GetAttenuationSettingsToApply(FForceFeedbackAttenuationSettings & OutAttenuationSettings) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320877)

<a id="sym-1286229"></a>

## UForceFeedbackComponent::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 154 · prototype

```
void UForceFeedbackComponent::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,FBaseAttenuationSettings::AttenuationShapeDetails> & ShapeDetailsMap) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320878)

Комментарий исходника

```
Collects the various attenuation shapes that may be applied to the effect played by the component for visualization in the editor.
```

<a id="sym-1286230"></a>

## UForceFeedbackComponent::UpdateSpriteTexture

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 162 · prototype

```
void UForceFeedbackComponent::UpdateSpriteTexture()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320863)

Комментарий исходника

```
Utility function that updates which texture is displayed on the sprite dependent on the properties of the Audio Component.
```

<a id="sym-1286231"></a>

## UForceFeedbackComponent::Advance

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 165 · prototype

```
bool UForceFeedbackComponent::Advance(float DeltaTime)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320879)

<a id="sym-1286232"></a>

## UForceFeedbackComponent::Update

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 166 · prototype

```
void UForceFeedbackComponent::Update(FVector Location,FForceFeedbackValues & Values,const FPlatformUserId UserId) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320880)

<a id="sym-1286233"></a>

## UForceFeedbackComponent::StopInternal

Source/Runtime/Engine/Classes/Components/ForceFeedbackComponent.h, строка 167 · prototype

```
void UForceFeedbackComponent::StopInternal(bool bRemoveFromManager=true)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320873)

<a id="sym-1286234"></a>

## UHeterogeneousVolumeComponent::SetVolumeResolution

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 75 · prototype

```
void UHeterogeneousVolumeComponent::SetVolumeResolution(FIntVector NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320897)

<a id="sym-1286235"></a>

## UHeterogeneousVolumeComponent::SetFrame

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 78 · prototype

```
void UHeterogeneousVolumeComponent::SetFrame(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320898)

<a id="sym-1286236"></a>

## UHeterogeneousVolumeComponent::SetFrameRate

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 81 · prototype

```
void UHeterogeneousVolumeComponent::SetFrameRate(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320899)

<a id="sym-1286237"></a>

## UHeterogeneousVolumeComponent::SetStartFrame

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 84 · prototype

```
void UHeterogeneousVolumeComponent::SetStartFrame(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320900)

<a id="sym-1286238"></a>

## UHeterogeneousVolumeComponent::SetEndFrame

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 87 · prototype

```
void UHeterogeneousVolumeComponent::SetEndFrame(float NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320901)

<a id="sym-1286239"></a>

## UHeterogeneousVolumeComponent::SetPlaying

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 90 · prototype

```
void UHeterogeneousVolumeComponent::SetPlaying(bool NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320902)

<a id="sym-1286240"></a>

## UHeterogeneousVolumeComponent::SetLooping

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 93 · prototype

```
void UHeterogeneousVolumeComponent::SetLooping(bool NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320903)

<a id="sym-1286241"></a>

## UHeterogeneousVolumeComponent::Play

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 96 · prototype

```
void UHeterogeneousVolumeComponent::Play()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320904)

<a id="sym-1286242"></a>

## UHeterogeneousVolumeComponent::SetStreamingMipBias

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 99 · prototype

```
void UHeterogeneousVolumeComponent::SetStreamingMipBias(int32 NewValue)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320896)

<a id="sym-1286243"></a>

## UHeterogeneousVolumeComponent::~UHeterogeneousVolumeComponent

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 101 · prototype

```
UHeterogeneousVolumeComponent::~UHeterogeneousVolumeComponent()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286244"></a>

## UHeterogeneousVolumeComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 105 · prototype

```
FBoxSphereBounds UHeterogeneousVolumeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320906)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1286245"></a>

## UHeterogeneousVolumeComponent::TickComponent

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 106 · prototype

```
void UHeterogeneousVolumeComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320919)

<a id="sym-1286246"></a>

## UHeterogeneousVolumeComponent::PostLoad

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 108 · prototype

```
void UHeterogeneousVolumeComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320907)

<a id="sym-1286247"></a>

## UHeterogeneousVolumeComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 109 · prototype

```
void UHeterogeneousVolumeComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320908)

<a id="sym-1286248"></a>

## UHeterogeneousVolumeComponent::PostReinitProperties

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 110 · prototype

```
void UHeterogeneousVolumeComponent::PostReinitProperties()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320909)

<a id="sym-1286249"></a>

## UHeterogeneousVolumeComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 112 · prototype

```
void UHeterogeneousVolumeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320914)

<a id="sym-1286250"></a>

## UHeterogeneousVolumeComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 117 · prototype

```
FPrimitiveSceneProxy * UHeterogeneousVolumeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320905)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1286251"></a>

## UHeterogeneousVolumeComponent::ShouldRenderSelected

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 118 · function

```
bool UHeterogeneousVolumeComponent::ShouldRenderSelected() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-1286252"></a>

## UHeterogeneousVolumeComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 119 · prototype

```
bool UHeterogeneousVolumeComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320916)

<a id="sym-1286253"></a>

## UHeterogeneousVolumeComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 123 · function

```
int32 UHeterogeneousVolumeComponent::GetNumMaterials() const
```

AST · строки 123–123

```
123 Возвращает 1
```

<a id="sym-1286254"></a>

## UHeterogeneousVolumeComponent::GetMaterialIndex

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 124 · prototype

```
int32 UHeterogeneousVolumeComponent::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320917)

<a id="sym-1286255"></a>

## UHeterogeneousVolumeComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 125 · prototype

```
void UHeterogeneousVolumeComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320918)

<a id="sym-1286256"></a>

## UHeterogeneousVolumeComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 126 · prototype

```
void UHeterogeneousVolumeComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320915)

<a id="sym-1286257"></a>

## UHeterogeneousVolumeComponent::GetSparseVolumeTexture

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 132 · prototype

```
USparseVolumeTexture * UHeterogeneousVolumeComponent::GetSparseVolumeTexture(UMaterialInterface * MaterialInterface,int32 ParameterIndex,FName * OutParamName=nullptr)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320910)

<a id="sym-1286258"></a>

## UHeterogeneousVolumeComponent::CreateOrCastToMID

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 133 · prototype

```
UMaterialInstanceDynamic * UHeterogeneousVolumeComponent::CreateOrCastToMID(UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320911)

<a id="sym-1286259"></a>

## UHeterogeneousVolumeComponent::OnSparseVolumeTextureChanged

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 134 · prototype

```
void UHeterogeneousVolumeComponent::OnSparseVolumeTextureChanged(const USparseVolumeTexture * SparseVolumeTexture)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320912)

<a id="sym-1286260"></a>

## UHeterogeneousVolumeComponent::GetHeterogeneousVolumeMaterial

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 135 · prototype

```
UMaterialInterface * UHeterogeneousVolumeComponent::GetHeterogeneousVolumeMaterial() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320913)

<a id="sym-1286261"></a>

## AHeterogeneousVolume::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Components/HeterogeneousVolumeComponent.h, строка 152 · function

```
bool AHeterogeneousVolume::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–152

```
152 Возвращает true
```

<a id="sym-1286262"></a>

## FClusterNode_DEPRECATED::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 29 · prototype

```
FClusterNode_DEPRECATED::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286263"></a>

## FClusterNode_DEPRECATED::FClusterNode_DEPRECATED

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 44 · function

```
FClusterNode_DEPRECATED::FClusterNode_DEPRECATED()
```

AST · строки 44–52

```
45 Инициализирует — : BoundMin(MAX_flt, MAX_flt, MAX_flt) , FirstChild(-1) , BoundMax(-MAX_flt, -MAX_flt, -MAX_flt) , LastChild(-1) , FirstInstance(-1) , LastInstance(-1)
51 Пустое тело функции.
```

<a id="sym-1286264"></a>

## operator <<

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 54 · function

```
FArchive & operator <<(FArchive & Ar,FClusterNode_DEPRECATED & NodeData)
```

Границы Ctags · строки 54–66

```
58 Операция — Ar << NodeData.BoundMin
59 Операция — Ar << NodeData.FirstChild
60 Операция — Ar << NodeData.BoundMax
61 Операция — Ar << NodeData.LastChild
62 Операция — Ar << NodeData.FirstInstance
63 Операция — Ar << NodeData.LastInstance
65 Возвращает Ar
```

<a id="sym-1286265"></a>

## FClusterNode::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 73 · prototype

```
FClusterNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286266"></a>

## FClusterNode::FClusterNode

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 93 · function

```
FClusterNode::FClusterNode()
```

AST · строки 93–103

```
94 Инициализирует — : BoundMin(MAX_flt, MAX_flt, MAX_flt) , FirstChild(-1) , BoundMax(-MAX_flt, -MAX_flt, -MAX_flt) , LastChild(-1) , FirstInstance(-1) , LastInstance(-1) , MinInstanceScale(MAX_flt) , MaxInstanceScale(-MAX_flt)
102 Пустое тело функции.
```

<a id="sym-1286267"></a>

## FClusterNode::FClusterNode

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 105 · function

```
FClusterNode::FClusterNode(const FClusterNode_DEPRECATED & OldNode)
```

AST · строки 105–115

```
106 Инициализирует — : BoundMin(OldNode.BoundMin) , FirstChild(OldNode.FirstChild) , BoundMax(OldNode.BoundMax) , LastChild(OldNode.LastChild) , FirstInstance(OldNode.FirstChild) , LastInstance(OldNode.LastInstance) , MinInstanceScale(MAX_flt) , MaxInstanceScale(-MAX_flt)
114 Пустое тело функции.
```

<a id="sym-1286268"></a>

## operator <<

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 117 · function

```
FArchive & operator <<(FArchive & Ar,FClusterNode & NodeData)
```

Границы Ctags · строки 117–131

```
121 Операция — Ar << NodeData.BoundMin
122 Операция — Ar << NodeData.FirstChild
123 Операция — Ar << NodeData.BoundMax
124 Операция — Ar << NodeData.LastChild
125 Операция — Ar << NodeData.FirstInstance
126 Операция — Ar << NodeData.LastInstance
127 Операция — Ar << NodeData.MinInstanceScale
128 Операция — Ar << NodeData.MaxInstanceScale
130 Возвращает Ar
```

<a id="sym-1286269"></a>

## UHierarchicalInstancedStaticMeshComponent::~UHierarchicalInstancedStaticMeshComponent

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 139 · prototype

```
UHierarchicalInstancedStaticMeshComponent::~UHierarchicalInstancedStaticMeshComponent()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328928)

<a id="sym-1286270"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterTree::PrintLevel

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 213 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::FClusterTree::PrintLevel(int32 NodeIndex,int32 Level,int32 CurrentLevel,int32 Parent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328897)

<a id="sym-1286271"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FClusterBuilder

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 219 · prototype

```
UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FClusterBuilder(TArray<FMatrix> InTransforms,TArray<float> InCustomDataFloats,int32 InNumCustomDataFloats,const FBox & InInstBox,int32 InMaxInstancesPerLeaf,float InDensityScaling,int32 InInstancingRandomSeed,bool InGenerateInstanceScalingRange)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328889)

<a id="sym-1286272"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBufferAsync

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 220 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBufferAsync(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328894)

<a id="sym-1286273"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBuffer

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 221 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTreeAndBuffer()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328895)

<a id="sym-1286274"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTree

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 222 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildTree()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328896)

<a id="sym-1286275"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 225 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split(int32 InNum)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328890)

<a id="sym-1286276"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 226 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Split(int32 Start,int32 End)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328891)

<a id="sym-1286277"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildInstanceBuffer

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 227 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::BuildInstanceBuffer()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328892)

<a id="sym-1286278"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Init

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 228 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::Init()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328893)

<a id="sym-1286279"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FRunPair::FRunPair

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 259 · function

```
UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FRunPair::FRunPair(int32 InStart,int32 InNum)
```

AST · строки 259–263

```
260 Инициализирует — : Start(InStart) , Num(InNum)
262 Пустое тело функции.
```

<a id="sym-1286280"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FRunPair::operator <

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 265 · function

```
bool UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FRunPair::operator <(const FRunPair & Other) const
```

Результат определяет оператор < для левого операнда Start и правого операнда Other.Start.

AST · строки 265–268

```
267 Возвращает Start < Other.Start
```

<a id="sym-1286281"></a>

## UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FSortPair::operator <

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 277 · function

```
bool UHierarchicalInstancedStaticMeshComponent::FClusterBuilder::FSortPair::operator <(const FSortPair & Other) const
```

Результат определяет оператор < для левого операнда d и правого операнда Other.d.

AST · строки 277–280

```
279 Возвращает d < Other.d
```

<a id="sym-1286282"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyBuildTreeAsync

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 286 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::ApplyBuildTreeAsync(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent,TSharedRef<FClusterBuilder,ESPMode::ThreadSafe> Builder,double StartTime)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328962)

Комментарий исходника

```
Apply the results of the async build
```

<a id="sym-1286283"></a>

## UHierarchicalInstancedStaticMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 289 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328932)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1286284"></a>

## UHierarchicalInstancedStaticMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 290 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328933)

<a id="sym-1286285"></a>

## UHierarchicalInstancedStaticMeshComponent::PostLoad

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 291 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328935)

<a id="sym-1286286"></a>

## UHierarchicalInstancedStaticMeshComponent::PostEditImport

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 292 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328934)

<a id="sym-1286287"></a>

## UHierarchicalInstancedStaticMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 293 · prototype

```
FPrimitiveSceneProxy * UHierarchicalInstancedStaticMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328974)

<a id="sym-1286288"></a>

## UHierarchicalInstancedStaticMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 294 · prototype

```
FBoxSphereBounds UHierarchicalInstancedStaticMeshComponent::CalcBounds(const FTransform & BoundTransform) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328925)

<a id="sym-1286289"></a>

## UHierarchicalInstancedStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 297 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PostStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328929)

<a id="sym-1286290"></a>

## UHierarchicalInstancedStaticMeshComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 298 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328930)

<a id="sym-1286291"></a>

## UHierarchicalInstancedStaticMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 299 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328931)

<a id="sym-1286292"></a>

## UHierarchicalInstancedStaticMeshComponent::AddInstance

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 303 · prototype

```
int32 UHierarchicalInstancedStaticMeshComponent::AddInstance(const FTransform & InstanceTransform,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328951)

Комментарий исходника

```
UInstancedStaticMesh interface
```

<a id="sym-1286293"></a>

## UHierarchicalInstancedStaticMeshComponent::AddInstances

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 304 · prototype

```
TArray<int32> UHierarchicalInstancedStaticMeshComponent::AddInstances(const TArray<FTransform> & InstanceTransforms,bool bShouldReturnIndices,bool bWorldSpace=false,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328952)

<a id="sym-1286294"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstance

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 305 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328940)

<a id="sym-1286295"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 306 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328937)

<a id="sym-1286296"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 307 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove,bool bInstanceArrayAlreadySortedInReverseOrder)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328938)

<a id="sym-1286297"></a>

## UHierarchicalInstancedStaticMeshComponent::UpdateInstanceTransform

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 308 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::UpdateInstanceTransform(int32 InstanceIndex,const FTransform & NewInstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328941)

<a id="sym-1286298"></a>

## UHierarchicalInstancedStaticMeshComponent::SetCustomDataValue

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 309 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::SetCustomDataValue(int32 InstanceIndex,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328942)

<a id="sym-1286299"></a>

## UHierarchicalInstancedStaticMeshComponent::SetCustomData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 310 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::SetCustomData(int32 InstanceIndex,TArrayView<const float> InCustomData,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328943)

<a id="sym-1286300"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 311 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328944)

<a id="sym-1286301"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 312 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328945)

<a id="sym-1286302"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransform

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 314 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransform(int32 StartInstanceIndex,int32 NumInstances,const FTransform & NewInstancesTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328947)

<a id="sym-1286303"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 315 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesData(int32 StartInstanceIndex,int32 NumInstances,FInstancedStaticMeshInstanceData * StartInstanceData,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328948)

<a id="sym-1286304"></a>

## UHierarchicalInstancedStaticMeshComponent::ClearInstances

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 317 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::ClearInstances()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328953)

<a id="sym-1286305"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingSphere

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 318 · prototype

```
TArray<int32> UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingSphere(const FVector & Center,float Radius,bool bSphereInWorldSpace=true) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328986)

<a id="sym-1286306"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingBox

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 319 · prototype

```
TArray<int32> UHierarchicalInstancedStaticMeshComponent::GetInstancesOverlappingBox(const FBox & Box,bool bBoxInWorldSpace=true) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328988)

<a id="sym-1286307"></a>

## UHierarchicalInstancedStaticMeshComponent::PreAllocateInstancesMemory

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 320 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PreAllocateInstancesMemory(int32 AddedInstanceCount)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328950)

<a id="sym-1286308"></a>

## UHierarchicalInstancedStaticMeshComponent::SupportsRemoveSwap

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 321 · function

```
bool UHierarchicalInstancedStaticMeshComponent::SupportsRemoveSwap() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 321–321

```
321 Возвращает true
```

<a id="sym-1286309"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingSphereCount

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 324 · prototype

```
int32 UHierarchicalInstancedStaticMeshComponent::GetOverlappingSphereCount(const FSphere & Sphere) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328979)

Комментарий исходника

```
Get the number of instances that overlap a given sphere
```

<a id="sym-1286310"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxCount

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 326 · prototype

```
int32 UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxCount(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328980)

Комментарий исходника

```
Get the number of instances that overlap a given box
```

<a id="sym-1286311"></a>

## UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxTransforms

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 328 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328981)

Комментарий исходника

```
Get the transforms of instances inside the provided box
```

<a id="sym-1286312"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTreeIfOutdated

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 330 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::BuildTreeIfOutdated(bool Async,bool ForceUpdate)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328965)

<a id="sym-1286313"></a>

## UHierarchicalInstancedStaticMeshComponent::IsAsyncBuilding

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 331 · function

```
bool UHierarchicalInstancedStaticMeshComponent::IsAsyncBuilding() const
```

AST · строки 331–331

```
331 Возвращает bIsAsyncBuilding
```

<a id="sym-1286314"></a>

## UHierarchicalInstancedStaticMeshComponent::IsTreeFullyBuilt

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 332 · function

```
bool UHierarchicalInstancedStaticMeshComponent::IsTreeFullyBuilt() const
```

Возвращает результат применения оператора ! к bIsOutOfDate.

AST · строки 332–332

```
332 Возвращает !bIsOutOfDate
```

<a id="sym-1286315"></a>

## UHierarchicalInstancedStaticMeshComponent::GetTree

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 333 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::GetTree(TArray<FClusterNode> & OutClusterTree) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328983)

<a id="sym-1286316"></a>

## UHierarchicalInstancedStaticMeshComponent::GetAverageScale

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 334 · prototype

```
FVector UHierarchicalInstancedStaticMeshComponent::GetAverageScale() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328984)

<a id="sym-1286317"></a>

## UHierarchicalInstancedStaticMeshComponent::DesiredInstancesPerLeaf

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 337 · prototype

```
int32 UHierarchicalInstancedStaticMeshComponent::DesiredInstancesPerLeaf()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328955)

Комментарий исходника

```
Heuristic for the number of leaves in the tree *
```

<a id="sym-1286318"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 339 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::ApplyComponentInstanceData(struct FInstancedStaticMeshComponentInstanceData * InstancedMeshData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328949)

<a id="sym-1286319"></a>

## UHierarchicalInstancedStaticMeshComponent::GetNumRenderInstances

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 342 · function

```
int32 UHierarchicalInstancedStaticMeshComponent::GetNumRenderInstances() const
```

Возвращает результат SortedInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает SortedInstances.Num()
```

<a id="sym-1286320"></a>

## UHierarchicalInstancedStaticMeshComponent::UpdateDensityScaling

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 345 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::UpdateDensityScaling()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328975)

Комментарий исходника

```
Will apply current density scaling, if enabled *
```

<a id="sym-1286321"></a>

## UHierarchicalInstancedStaticMeshComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 347 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328971)

<a id="sym-1286322"></a>

## UHierarchicalInstancedStaticMeshComponent::GetViewRelevanceType

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 349 · function

```
EHISMViewRelevanceType UHierarchicalInstancedStaticMeshComponent::GetViewRelevanceType() const
```

AST · строки 349–349

```
349 Возвращает ViewRelevanceType
```

<a id="sym-1286323"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 353 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData(ERHIFeatureLevel::Type FeatureLevel,FInstanceUpdateComponentDesc & OutData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328958)

<a id="sym-1286324"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 354 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::BuildComponentInstanceData(EShaderPlatform InShaderPlatform,FInstanceUpdateComponentDesc & OutData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328959)

<a id="sym-1286325"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTree

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 357 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::BuildTree()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328961)

<a id="sym-1286326"></a>

## UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 358 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::BuildTreeAsync()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328968)

<a id="sym-1286327"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyBuildTree

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 359 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::ApplyBuildTree(FClusterBuilder & Builder,const bool bWasAsyncBuild)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328964)

<a id="sym-1286328"></a>

## UHierarchicalInstancedStaticMeshComponent::ApplyEmpty

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 360 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::ApplyEmpty()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328963)

<a id="sym-1286329"></a>

## UHierarchicalInstancedStaticMeshComponent::SetPerInstanceLightMapAndEditorData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 361 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::SetPerInstanceLightMapAndEditorData(FStaticMeshInstanceData & PerInstanceData,const TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328972)

<a id="sym-1286330"></a>

## UHierarchicalInstancedStaticMeshComponent::CalcTranslatedInstanceSpaceOrigin

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 363 · prototype

```
FVector UHierarchicalInstancedStaticMeshComponent::CalcTranslatedInstanceSpaceOrigin() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328966)

<a id="sym-1286331"></a>

## UHierarchicalInstancedStaticMeshComponent::GetInstanceTransforms

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 364 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::GetInstanceTransforms(TArray<FMatrix> & InstanceTransforms,FVector const & Offset) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328967)

<a id="sym-1286332"></a>

## UHierarchicalInstancedStaticMeshComponent::RemoveInstancesInternal

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 367 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::RemoveInstancesInternal(TConstArrayView<int32> InstanceIndices)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328936)

Комментарий исходника

```
Removes specified instances
```

<a id="sym-1286333"></a>

## UHierarchicalInstancedStaticMeshComponent::GetVertsForLOD

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 370 · prototype

```
int32 UHierarchicalInstancedStaticMeshComponent::GetVertsForLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328954)

Комментарий исходника

```
Gets and approximate number of verts for each LOD to generate heuristics *
```

<a id="sym-1286334"></a>

## UHierarchicalInstancedStaticMeshComponent::ActualInstancesPerLeaf

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 372 · prototype

```
float UHierarchicalInstancedStaticMeshComponent::ActualInstancesPerLeaf()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328956)

Комментарий исходника

```
Average number of instances per leaf *
```

<a id="sym-1286335"></a>

## UHierarchicalInstancedStaticMeshComponent::PostBuildStats

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 374 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::PostBuildStats()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328957)

Комментарий исходника

```
For testing, prints some stats after any kind of build *
```

<a id="sym-1286336"></a>

## UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 376 · prototype

```
void UHierarchicalInstancedStaticMeshComponent::OnPostLoadPerInstanceData()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328976)

<a id="sym-1286337"></a>

## UHierarchicalInstancedStaticMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 378 · prototype

```
FPrimitiveSceneProxy * UHierarchicalInstancedStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328973)

<a id="sym-1286338"></a>

## UHierarchicalInstancedStaticMeshComponent::GetTranslatedInstanceSpaceOrigin

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 380 · function

```
FVector UHierarchicalInstancedStaticMeshComponent::GetTranslatedInstanceSpaceOrigin() const
```

AST · строки 380–380

```
380 Возвращает TranslatedInstanceSpaceOrigin
```

<a id="sym-1286339"></a>

## UHierarchicalInstancedStaticMeshComponent::GetClusterTreeBounds

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 382 · prototype

```
FBox UHierarchicalInstancedStaticMeshComponent::GetClusterTreeBounds(TArray<FClusterNode> const & InClusterTree,const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328926)

<a id="sym-1286340"></a>

## UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal

Source/Runtime/Engine/Classes/Components/HierarchicalInstancedStaticMeshComponent.h, строка 389 · prototype

```
bool UHierarchicalInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328946)

Комментарий исходника

```
hidden Implementation of BatchUpdateInstancesTransforms - it is shared by the TArray and TArrayView version of public API
```

<a id="sym-1286341"></a>

## TInputUnifiedDelegate::TInputUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 18 · function

```
TInputUnifiedDelegate::TInputUnifiedDelegate()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1286342"></a>

## TInputUnifiedDelegate::TInputUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 19 · function

```
TInputUnifiedDelegate::TInputUnifiedDelegate(DelegateType D)
```

AST · строки 19–19

```
19 Инициализирует — : FuncDelegate(MakeShared<DelegateType>(MoveTemp(D)))
19 Пустое тело функции.
```

<a id="sym-1286343"></a>

## TInputUnifiedDelegate::TInputUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 20 · function

```
TInputUnifiedDelegate::TInputUnifiedDelegate(DynamicDelegateType D)
```

AST · строки 20–20

```
20 Инициализирует — : FuncDynDelegate(MakeShared<DynamicDelegateType>(MoveTemp(D)))
20 Пустое тело функции.
```

<a id="sym-1286344"></a>

## TInputUnifiedDelegate::IsBound

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 23 · function

```
bool TInputUnifiedDelegate::IsBound() const
```

AST · строки 23–26

```
25 Возвращает ((FuncDelegate.IsValid() && FuncDelegate->IsBound()) || (FuncDynDelegate.IsValid() && FuncDynDelegate->IsBound()))
```

<a id="sym-1286345"></a>

## TInputUnifiedDelegate::GetUObject

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 29 · function

```
UObject * TInputUnifiedDelegate::GetUObject() const
```

AST · строки 29–47

```
31 Если (FuncDelegate.IsValid())
33   Если (FuncDelegate->IsBound())
35     Возвращает FuncDelegate->GetUObject()
38 Иначе
38   Если (FuncDynDelegate.IsValid())
40     Если (FuncDynDelegate->IsBound())
42       Возвращает FuncDynDelegate->GetUObject()
46 Возвращает nullptr
```

<a id="sym-1286346"></a>

## TInputUnifiedDelegate::IsBoundToObject

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 50 · function

```
bool TInputUnifiedDelegate::IsBoundToObject(void const * Object) const
```

AST · строки 50–68

```
52 Если (FuncDelegate.IsValid())
54   Если (FuncDelegate->IsBound())
56     Возвращает FuncDelegate->IsBoundToObject(Object)
59 Иначе
59   Если (FuncDynDelegate.IsValid())
61     Если (FuncDynDelegate->IsBound())
63       Возвращает FuncDynDelegate->IsBoundToObject(Object)
67 Возвращает false
```

<a id="sym-1286347"></a>

## TInputUnifiedDelegate::BindDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 72 · function

```
void TInputUnifiedDelegate::BindDelegate(UserClass * Object,typename DelegateType::template TMethodPtr<UserClass> Func)
```

AST · строки 72–76

```
74 Вызывает FuncDynDelegate.Reset()
74 Операция — ;
75 Записывает в FuncDelegate значение MakeShared<DelegateType>(DelegateType::CreateUObject(Object, Func))
```

<a id="sym-1286348"></a>

## TInputUnifiedDelegate::BindDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 79 · function

```
void TInputUnifiedDelegate::BindDelegate(UObject * Object,const FName FuncName)
```

AST · строки 79–84

```
81 Вызывает FuncDelegate.Reset()
82 Записывает в FuncDynDelegate значение MakeShared<DynamicDelegateType>()
83 Вызывает FuncDynDelegate->BindUFunction(Object, FuncName)
```

<a id="sym-1286349"></a>

## TInputUnifiedDelegate::GetDelegateForManualSet

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 87 · function

```
DelegateType & TInputUnifiedDelegate::GetDelegateForManualSet()
```

Границы Ctags · строки 87–92

```
89 Вызывает FuncDynDelegate.Reset()
90 Записывает в FuncDelegate значение MakeShared<DelegateType>()
91 Возвращает *FuncDelegate
```

<a id="sym-1286350"></a>

## TInputUnifiedDelegate::Unbind

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 95 · function

```
void TInputUnifiedDelegate::Unbind()
```

AST · строки 95–99

```
97 Вызывает FuncDelegate.Reset()
98 Вызывает FuncDynDelegate.Reset()
```

<a id="sym-1286351"></a>

## TInputUnifiedDelegate::GetDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 102 · function

```
const DelegateType & TInputUnifiedDelegate::GetDelegate() const
```

Границы Ctags · строки 102–105

```
104 Возвращает (FuncDelegate.IsValid() ? *FuncDelegate : UnboundDelegate)
```

<a id="sym-1286352"></a>

## TInputUnifiedDelegate::GetDynamicDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 108 · function

```
const DynamicDelegateType & TInputUnifiedDelegate::GetDynamicDelegate() const
```

Границы Ctags · строки 108–111

```
110 Возвращает (FuncDynDelegate.IsValid() ? *FuncDynDelegate : UnboundDynamicDelegate)
```

<a id="sym-1286353"></a>

## FInputBinding::FInputBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 139 · function

```
FInputBinding::FInputBinding()
```

AST · строки 139–142

```
140 Инициализирует — : bConsumeInput(true) , bExecuteWhenPaused(false)
142 Пустое тело функции.
```

<a id="sym-1286354"></a>

## DECLARE_DELEGATE

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 146 · prototype

```
DECLARE_DELEGATE(FInputActionHandlerSignature)
```

Явное объявление · строки 146–146

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputActionHandlerSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1286355"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 147 · prototype

```
DECLARE_DELEGATE_OneParam(FInputActionHandlerWithKeySignature,FKey)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputActionHandlerWithKeySignature,FKey). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1286356"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 148 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInputActionHandlerDynamicSignature,FKey,Key)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputActionHandlerDynamicSignature,FKey,Key). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1286357"></a>

## FInputActionUnifiedDelegate::FInputActionUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 152 · function

```
FInputActionUnifiedDelegate::FInputActionUnifiedDelegate()
```

AST · строки 152–152

```
152 Инициализирует — : BoundDelegateType(EBoundDelegate::Unbound)
152 Пустое тело функции.
```

<a id="sym-1286358"></a>

## FInputActionUnifiedDelegate::FInputActionUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 153 · function

```
FInputActionUnifiedDelegate::FInputActionUnifiedDelegate(FInputActionHandlerSignature D)
```

AST · строки 153–153

```
153 Инициализирует — : FuncDelegate(MakeShared<FInputActionHandlerSignature>(MoveTemp(D))), BoundDelegateType(EBoundDelegate::Delegate)
153 Пустое тело функции.
```

<a id="sym-1286359"></a>

## FInputActionUnifiedDelegate::FInputActionUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 154 · function

```
FInputActionUnifiedDelegate::FInputActionUnifiedDelegate(FInputActionHandlerWithKeySignature D)
```

AST · строки 154–154

```
154 Инициализирует — : FuncDelegateWithKey(MakeShared<FInputActionHandlerWithKeySignature>(MoveTemp(D))), BoundDelegateType(EBoundDelegate::DelegateWithKey)
154 Пустое тело функции.
```

<a id="sym-1286360"></a>

## FInputActionUnifiedDelegate::FInputActionUnifiedDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 155 · function

```
FInputActionUnifiedDelegate::FInputActionUnifiedDelegate(FInputActionHandlerDynamicSignature D)
```

AST · строки 155–155

```
155 Инициализирует — : FuncDynDelegate(MakeShared<FInputActionHandlerDynamicSignature>(MoveTemp(D))), BoundDelegateType(EBoundDelegate::DynamicDelegate)
155 Пустое тело функции.
```

<a id="sym-1286361"></a>

## FInputActionUnifiedDelegate::IsBound

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 158 · function

```
bool FInputActionUnifiedDelegate::IsBound() const
```

AST · строки 158–173

```
160 Выбор ветви — switch (BoundDelegateType)
162   Ветка EBoundDelegate::Delegate
163     Возвращает FuncDelegate->IsBound()
165   Ветка EBoundDelegate::DelegateWithKey
166     Возвращает FuncDelegateWithKey->IsBound()
168   Ветка EBoundDelegate::DynamicDelegate
169     Возвращает FuncDynDelegate->IsBound()
172 Возвращает false
```

<a id="sym-1286362"></a>

## FInputActionUnifiedDelegate::IsBoundToObject

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 176 · function

```
bool FInputActionUnifiedDelegate::IsBoundToObject(FDelegateUserObjectConst Object) const
```

AST · строки 176–191

```
178 Выбор ветви — switch (BoundDelegateType)
180   Ветка EBoundDelegate::Delegate
181     Возвращает (FuncDelegate->IsBound() && FuncDelegate->IsBoundToObject(Object))
183   Ветка EBoundDelegate::DelegateWithKey
184     Возвращает (FuncDelegateWithKey->IsBound() && FuncDelegateWithKey->IsBoundToObject(Object))
186   Ветка EBoundDelegate::DynamicDelegate
187     Возвращает (FuncDynDelegate->IsBound() && FuncDynDelegate->IsBoundToObject(Object))
190 Возвращает false
```

<a id="sym-1286363"></a>

## FInputActionUnifiedDelegate::GetUObject

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 194 · function

```
const UObject * FInputActionUnifiedDelegate::GetUObject() const
```

AST · строки 194–209

```
196 Выбор ветви — switch (BoundDelegateType)
198   Ветка EBoundDelegate::Delegate
199     Возвращает FuncDelegate->GetUObject()
201   Ветка EBoundDelegate::DelegateWithKey
202     Возвращает FuncDelegateWithKey->GetUObject()
204   Ветка EBoundDelegate::DynamicDelegate
205     Возвращает FuncDynDelegate->GetUObject()
208 Возвращает nullptr
```

<a id="sym-1286364"></a>

## FInputActionUnifiedDelegate::GetObject

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 212 · function

```
const void * FInputActionUnifiedDelegate::GetObject() const
```

AST · строки 212–227

```
214 Выбор ветви — switch (BoundDelegateType)
216   Ветка EBoundDelegate::Delegate
217     Возвращает FuncDelegate->GetObjectForTimerManager()
219   Ветка EBoundDelegate::DelegateWithKey
220     Возвращает FuncDelegateWithKey->GetObjectForTimerManager()
222   Ветка EBoundDelegate::DynamicDelegate
223     Возвращает FuncDynDelegate->GetUObject()
226 Возвращает nullptr
```

<a id="sym-1286365"></a>

## FInputActionUnifiedDelegate::BindDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 231 · function

```
void FInputActionUnifiedDelegate::BindDelegate(UserClass * Object,typename FInputActionHandlerSignature::template TMethodPtr<UserClass> Func)
```

AST · строки 231–236

```
233 Вызывает Unbind()
234 Записывает в BoundDelegateType значение EBoundDelegate::Delegate
235 Записывает в FuncDelegate значение MakeShared<FInputActionHandlerSignature>(FInputActionHandlerSignature::CreateUObject(Object, Func))
```

<a id="sym-1286366"></a>

## FInputActionUnifiedDelegate::BindDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 239 · function

```
void FInputActionUnifiedDelegate::BindDelegate(UserClass * Object,typename FInputActionHandlerWithKeySignature::template TMethodPtr<UserClass> Func)
```

AST · строки 239–244

```
241 Вызывает Unbind()
242 Записывает в BoundDelegateType значение EBoundDelegate::DelegateWithKey
243 Записывает в FuncDelegateWithKey значение MakeShared<FInputActionHandlerWithKeySignature>(FInputActionHandlerWithKeySignature::CreateUObject(Object, Func))
```

<a id="sym-1286367"></a>

## FInputActionUnifiedDelegate::BindDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 247 · function

```
void FInputActionUnifiedDelegate::BindDelegate(UserClass * Object,typename DelegateType::template TMethodPtr<UserClass> Func,VarTypes...Vars)
```

AST · строки 247–252

```
249 Вызывает Unbind()
250 Записывает в BoundDelegateType значение EBoundDelegate::Delegate
251 Записывает в FuncDelegate значение MakeShared<FInputActionHandlerSignature>(FInputActionHandlerSignature::CreateUObject(Object, Func, Vars...))
```

<a id="sym-1286368"></a>

## FInputActionUnifiedDelegate::BindDelegate

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 255 · function

```
void FInputActionUnifiedDelegate::BindDelegate(UObject * Object,const FName FuncName)
```

AST · строки 255–261

```
257 Вызывает Unbind()
258 Записывает в BoundDelegateType значение EBoundDelegate::DynamicDelegate
259 Записывает в FuncDynDelegate значение MakeShared<FInputActionHandlerDynamicSignature>()
260 Вызывает FuncDynDelegate->BindUFunction(Object, FuncName)
```

<a id="sym-1286369"></a>

## FInputActionUnifiedDelegate::GetDelegateForManualSet

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 264 · function

```
FInputActionHandlerSignature & FInputActionUnifiedDelegate::GetDelegateForManualSet()
```

Границы Ctags · строки 264–270

```
266 Вызывает Unbind()
267 Записывает в BoundDelegateType значение EBoundDelegate::Delegate
268 Записывает в FuncDelegate значение MakeShared<FInputActionHandlerSignature>()
269 Возвращает *FuncDelegate
```

<a id="sym-1286370"></a>

## FInputActionUnifiedDelegate::GetDelegateWithKeyForManualSet

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 273 · function

```
FInputActionHandlerWithKeySignature & FInputActionUnifiedDelegate::GetDelegateWithKeyForManualSet()
```

Границы Ctags · строки 273–279

```
275 Вызывает Unbind()
276 Записывает в BoundDelegateType значение EBoundDelegate::DelegateWithKey
277 Записывает в FuncDelegateWithKey значение MakeShared<FInputActionHandlerWithKeySignature>()
278 Возвращает *FuncDelegateWithKey
```

<a id="sym-1286371"></a>

## FInputActionUnifiedDelegate::Unbind

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 282 · function

```
void FInputActionUnifiedDelegate::Unbind()
```

AST · строки 282–299

```
284 Выбор ветви — switch(BoundDelegateType)
286   Ветка EBoundDelegate::Delegate
287     Вызывает FuncDelegate->Unbind()
288     Выходит из ближайшего цикла или switch — break;
290   Ветка EBoundDelegate::DelegateWithKey
291     Вызывает FuncDelegateWithKey->Unbind()
292     Выходит из ближайшего цикла или switch — break;
294   Ветка EBoundDelegate::DynamicDelegate
295     Вызывает FuncDynDelegate->Unbind()
296     Выходит из ближайшего цикла или switch — break;
298 Записывает в BoundDelegateType значение EBoundDelegate::Unbound
```

<a id="sym-1286372"></a>

## FInputActionUnifiedDelegate::Execute

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 302 · function

```
void FInputActionUnifiedDelegate::Execute(const FKey Key) const
```

AST · строки 302–327

```
304 Выбор ветви — switch(BoundDelegateType)
306   Ветка EBoundDelegate::Delegate
307     Если (FuncDelegate->IsBound())
309       Вызывает FuncDelegate->Execute()
311     Выходит из ближайшего цикла или switch — break;
313   Ветка EBoundDelegate::DelegateWithKey
314     Если (FuncDelegateWithKey->IsBound())
316       Вызывает FuncDelegateWithKey->Execute(Key)
318     Выходит из ближайшего цикла или switch — break;
320   Ветка EBoundDelegate::DynamicDelegate
321     Если (FuncDynDelegate->IsBound())
323       Вызывает FuncDynDelegate->Execute(Key)
325     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1286373"></a>

## FInputActionBinding::FInputActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 369 · function

```
FInputActionBinding::FInputActionBinding()
```

AST · строки 369–375

```
370 Инициализирует — : FInputBinding() , bPaired(false) , KeyEvent(EInputEvent::IE_Pressed) , ActionName(NAME_None) , Handle(INDEX_NONE)
375 Пустое тело функции.
```

<a id="sym-1286374"></a>

## FInputActionBinding::FInputActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 377 · function

```
FInputActionBinding::FInputActionBinding(const FName InActionName,const EInputEvent InKeyEvent)
```

AST · строки 377–383

```
378 Инициализирует — : FInputBinding() , bPaired(false) , KeyEvent(InKeyEvent) , ActionName(InActionName) , Handle(INDEX_NONE)
383 Пустое тело функции.
```

<a id="sym-1286375"></a>

## FInputActionBinding::GetActionName

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 385 · function

```
FName FInputActionBinding::GetActionName() const
```

AST · строки 385–385

```
385 Возвращает ActionName
```

<a id="sym-1286376"></a>

## FInputActionBinding::IsPaired

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 386 · function

```
bool FInputActionBinding::IsPaired() const
```

AST · строки 386–386

```
386 Возвращает bPaired
```

<a id="sym-1286377"></a>

## FInputActionBinding::GetHandle

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 387 · function

```
int32 FInputActionBinding::GetHandle() const
```

AST · строки 387–387

```
387 Возвращает Handle
```

<a id="sym-1286378"></a>

## FInputActionBinding::operator ==

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 389 · function

```
bool FInputActionBinding::operator ==(const FInputActionBinding & Rhs)
```

AST · строки 389–392

```
391 Возвращает (IsValid() && GetHandle() == Rhs.GetHandle())
```

<a id="sym-1286379"></a>

## FInputActionBinding::IsValid

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 395 · function

```
bool FInputActionBinding::IsValid()
```

AST · строки 395–395

```
395 Возвращает (Handle != INDEX_NONE)
```

<a id="sym-1286380"></a>

## FInputActionBinding::GenerateNewHandle

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 397 · prototype

```
void FInputActionBinding::GenerateNewHandle()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320922)

<a id="sym-1286381"></a>

## FInputKeyBinding::FInputKeyBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 414 · function

```
FInputKeyBinding::FInputKeyBinding()
```

AST · строки 414–417

```
415 Инициализирует — : FInputBinding() , KeyEvent(EInputEvent::IE_Pressed)
417 Пустое тело функции.
```

<a id="sym-1286382"></a>

## FInputKeyBinding::FInputKeyBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 419 · function

```
FInputKeyBinding::FInputKeyBinding(const FInputChord InChord,const EInputEvent InKeyEvent)
```

AST · строки 419–423

```
420 Инициализирует — : FInputBinding() , KeyEvent(InKeyEvent) , Chord(InChord)
423 Пустое тело функции.
```

<a id="sym-1286383"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 432 · prototype

```
DECLARE_DELEGATE_TwoParams(FInputTouchHandlerSignature,ETouchIndex::Type,FVector)
```

Явное объявление · строки 432–432

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputTouchHandlerSignature,ETouchIndex::Type,FVector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1286384"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 433 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FInputTouchHandlerDynamicSignature,ETouchIndex::Type,FingerIndex,FVector,Location)
```

Явное объявление · строки 433–433

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputTouchHandlerDynamicSignature,ETouchIndex::Type,FingerIndex,FVector,Location). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1286385"></a>

## FInputTouchUnifiedDelegate::Execute

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 439 · function

```
void FInputTouchUnifiedDelegate::Execute(const ETouchIndex::Type FingerIndex,const FVector Location) const
```

AST · строки 439–455

```
441 Если (FuncDelegate.IsValid())
443   Если (FuncDelegate->IsBound())
445     Вызывает FuncDelegate->Execute(FingerIndex, Location)
448 Иначе
448   Если (FuncDynDelegate.IsValid())
450     Если (FuncDynDelegate->IsBound())
452       Вызывает FuncDynDelegate->Execute(FingerIndex, Location)
```

<a id="sym-1286386"></a>

## FInputTouchBinding::FInputTouchBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 467 · function

```
FInputTouchBinding::FInputTouchBinding()
```

AST · строки 467–470

```
468 Инициализирует — : FInputBinding() , KeyEvent(EInputEvent::IE_Pressed)
470 Пустое тело функции.
```

<a id="sym-1286387"></a>

## FInputTouchBinding::FInputTouchBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 472 · function

```
FInputTouchBinding::FInputTouchBinding(const enum EInputEvent InKeyEvent)
```

AST · строки 472–475

```
473 Инициализирует — : FInputBinding() , KeyEvent(InKeyEvent)
475 Пустое тело функции.
```

<a id="sym-1286388"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 485 · prototype

```
DECLARE_DELEGATE_OneParam(FInputAxisHandlerSignature,float)
```

Явное объявление · строки 485–485

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputAxisHandlerSignature,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1286389"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 486 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInputAxisHandlerDynamicSignature,float,AxisValue)
```

Явное объявление · строки 486–486

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputAxisHandlerDynamicSignature,float,AxisValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1286390"></a>

## FInputAxisUnifiedDelegate::Execute

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 492 · function

```
void FInputAxisUnifiedDelegate::Execute(const float AxisValue) const
```

AST · строки 492–508

```
494 Если (FuncDelegate.IsValid())
496   Если (FuncDelegate->IsBound())
498     Вызывает FuncDelegate->Execute(AxisValue)
501 Иначе
501   Если (FuncDynDelegate.IsValid())
503     Если (FuncDynDelegate->IsBound())
505       Вызывает FuncDynDelegate->Execute(AxisValue)
```

<a id="sym-1286391"></a>

## FInputAxisBinding::FInputAxisBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 531 · function

```
FInputAxisBinding::FInputAxisBinding()
```

AST · строки 531–535

```
532 Инициализирует — : FInputBinding() , AxisName(NAME_None) , AxisValue(0.f)
535 Пустое тело функции.
```

<a id="sym-1286392"></a>

## FInputAxisBinding::FInputAxisBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 537 · function

```
FInputAxisBinding::FInputAxisBinding(const FName InAxisName)
```

AST · строки 537–541

```
538 Инициализирует — : FInputBinding() , AxisName(InAxisName) , AxisValue(0.f)
541 Пустое тело функции.
```

<a id="sym-1286393"></a>

## FInputAxisKeyBinding::FInputAxisKeyBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 564 · function

```
FInputAxisKeyBinding::FInputAxisKeyBinding()
```

AST · строки 564–567

```
565 Инициализирует — : FInputBinding() , AxisValue(0.f)
567 Пустое тело функции.
```

<a id="sym-1286394"></a>

## FInputAxisKeyBinding::FInputAxisKeyBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 569 · function

```
FInputAxisKeyBinding::FInputAxisKeyBinding(const FKey InAxisKey)
```

AST · строки 569–575

```
570 Инициализирует — : FInputBinding() , AxisValue(0.f) , AxisKey(InAxisKey)
574 Вызывает ensure(AxisKey.IsAxis1D())
```

<a id="sym-1286395"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 583 · prototype

```
DECLARE_DELEGATE_OneParam(FInputVectorAxisHandlerSignature,FVector)
```

Явное объявление · строки 583–583

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputVectorAxisHandlerSignature,FVector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1286396"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 584 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInputVectorAxisHandlerDynamicSignature,FVector,AxisValue)
```

Явное объявление · строки 584–584

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputVectorAxisHandlerDynamicSignature,FVector,AxisValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1286397"></a>

## FInputVectorAxisUnifiedDelegate::Execute

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 590 · function

```
void FInputVectorAxisUnifiedDelegate::Execute(const FVector AxisValue) const
```

AST · строки 590–606

```
592 Если (FuncDelegate.IsValid())
594   Если (FuncDelegate->IsBound())
596     Вызывает FuncDelegate->Execute(AxisValue)
599 Иначе
599   Если (FuncDynDelegate.IsValid())
601     Если (FuncDynDelegate->IsBound())
603       Вызывает FuncDynDelegate->Execute(AxisValue)
```

<a id="sym-1286398"></a>

## FInputVectorAxisBinding::FInputVectorAxisBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 628 · function

```
FInputVectorAxisBinding::FInputVectorAxisBinding()
```

AST · строки 628–630

```
629 Инициализирует — : FInputBinding()
630 Пустое тело функции.
```

<a id="sym-1286399"></a>

## FInputVectorAxisBinding::FInputVectorAxisBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 632 · function

```
FInputVectorAxisBinding::FInputVectorAxisBinding(const FKey InAxisKey)
```

AST · строки 632–637

```
633 Инициализирует — : FInputBinding() , AxisKey(InAxisKey)
636 Вызывает ensure(AxisKey.IsAxis2D() || AxisKey.IsAxis3D())
```

<a id="sym-1286400"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 646 · prototype

```
DECLARE_DELEGATE_OneParam(FInputGestureHandlerSignature,float)
```

Явное объявление · строки 646–646

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputGestureHandlerSignature,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1286401"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 647 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInputGestureHandlerDynamicSignature,float,Value)
```

Явное объявление · строки 647–647

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputGestureHandlerDynamicSignature,float,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1286402"></a>

## FInputGestureUnifiedDelegate::Execute

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 653 · function

```
void FInputGestureUnifiedDelegate::Execute(const float Value) const
```

AST · строки 653–669

```
655 Если (FuncDelegate.IsValid())
657   Если (FuncDelegate->IsBound())
659     Вызывает FuncDelegate->Execute(Value)
662 Иначе
662   Если (FuncDynDelegate.IsValid())
664     Если (FuncDynDelegate->IsBound())
666       Вызывает FuncDynDelegate->Execute(Value)
```

<a id="sym-1286403"></a>

## FInputGestureBinding::FInputGestureBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 685 · function

```
FInputGestureBinding::FInputGestureBinding()
```

AST · строки 685–688

```
686 Инициализирует — : FInputBinding() , GestureValue(0.f)
688 Пустое тело функции.
```

<a id="sym-1286404"></a>

## FInputGestureBinding::FInputGestureBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 690 · function

```
FInputGestureBinding::FInputGestureBinding(const FKey InGestureKey)
```

AST · строки 690–694

```
691 Инициализирует — : FInputBinding() , GestureValue(0.f) , GestureKey(InGestureKey)
694 Пустое тело функции.
```

<a id="sym-1286405"></a>

## FCachedKeyToActionInfo::FCachedKeyToActionInfo

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 731 · function

```
FCachedKeyToActionInfo::FCachedKeyToActionInfo()
```

AST · строки 731–735

```
732 Инициализирует — : PlayerInput(nullptr) , KeyMapBuiltForIndex(0)
734 Пустое тело функции.
```

<a id="sym-1286406"></a>

## UInputComponent::OnInputOwnerEndPlayed

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 779 · prototype

```
void UInputComponent::OnInputOwnerEndPlayed(AActor * InOwner,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320925)

<a id="sym-1286407"></a>

## UInputComponent::ClearBindingsForObject

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 789 · prototype

```
void UInputComponent::ClearBindingsForObject(UObject * InOwner)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320926)

Комментарий исходника

```
Clears any input callback delegates from the given UObject
```

<a id="sym-1286408"></a>

## UInputComponent::ConditionalBuildKeyMap

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 791 · prototype

```
void UInputComponent::ConditionalBuildKeyMap(UPlayerInput * PlayerInput)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320924)

<a id="sym-1286409"></a>

## UInputComponent::GetAxisValue

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 800 · prototype

```
float UInputComponent::GetAxisValue(const FName AxisName) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320929)

Комментарий исходника

```
Gets the current value of the axis with the specified name.

@param AxisName The name of the axis.
@return Axis value.
@see GetAxisKeyValue, GetVectorAxisValue
```

<a id="sym-1286410"></a>

## UInputComponent::GetAxisKeyValue

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 809 · prototype

```
float UInputComponent::GetAxisKeyValue(const FKey AxisKey) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320930)

Комментарий исходника

```
Gets the current value of the axis with the specified key.

@param AxisKey The key of the axis.
@return Axis value.
@see GetAxisKeyValue, GetVectorAxisValue
```

<a id="sym-1286411"></a>

## UInputComponent::GetVectorAxisValue

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 818 · prototype

```
FVector UInputComponent::GetVectorAxisValue(const FKey AxisKey) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320931)

Комментарий исходника

```
Gets the current vector value of the axis with the specified key.

@param AxisKey The key of the axis.
@return Axis value.
@see GetAxisValue, GetAxisKeyValue
```

<a id="sym-1286412"></a>

## UInputComponent::HasBindings

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 825 · prototype

```
bool UInputComponent::HasBindings() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320932)

Комментарий исходника

```
Checks whether this component has any input bindings.

@return true if any bindings are set, false otherwise.
```

<a id="sym-1286413"></a>

## UInputComponent::AddActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 835 · prototype

```
FInputActionBinding & UInputComponent::AddActionBinding(FInputActionBinding Binding)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320933)

Комментарий исходника

```
Adds the specified action binding.

@param Binding The binding to add.
@return The last binding in the list.
@see ClearActionBindings, GetActionBinding, GetNumActionBindings, RemoveActionBinding
```

<a id="sym-1286414"></a>

## UInputComponent::ClearActionBindings

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 842 · prototype

```
void UInputComponent::ClearActionBindings()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320934)

Комментарий исходника

```
Removes all action bindings.

@see AddActionBinding, GetActionBinding, GetNumActionBindings, RemoveActionBinding
```

<a id="sym-1286415"></a>

## UInputComponent::GetActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 850 · function

```
FInputActionBinding & UInputComponent::GetActionBinding(const int32 BindingIndex) const
```

Границы Ctags · строки 850–850

```
850 Возвращает *ActionBindings[BindingIndex].Get()
```

<a id="sym-1286416"></a>

## UInputComponent::GetNumActionBindings

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 858 · function

```
int32 UInputComponent::GetNumActionBindings() const
```

Возвращает результат ActionBindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–858

```
858 Возвращает ActionBindings.Num()
```

<a id="sym-1286417"></a>

## UInputComponent::RemoveActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 866 · prototype

```
void UInputComponent::RemoveActionBinding(const int32 BindingIndex)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320935)

Комментарий исходника

```
Removes the action binding at the specified index.

@param BindingIndex The index of the binding to remove.
@see AddActionBinding, ClearActionBindings, GetActionBinding, GetNumActionBindings
```

<a id="sym-1286418"></a>

## UInputComponent::RemoveActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 867 · prototype

```
void UInputComponent::RemoveActionBinding(FName ActionName,EInputEvent KeyEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320938)

<a id="sym-1286419"></a>

## UInputComponent::RemoveActionBindingForHandle

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 875 · prototype

```
void UInputComponent::RemoveActionBindingForHandle(const int32 Handle)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320936)

Комментарий исходника

```
Removes the action binding at the specified handle.

@param Handle The handle of the binding to remove.
@see AddActionBinding, ClearActionBindings, GetActionBinding, GetNumActionBindings
```

<a id="sym-1286420"></a>

## UInputComponent::RemoveActionBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 884 · prototype

```
void UInputComponent::RemoveActionBinding(const FInputActionBinding & BindingToRemove,const int32 BindingIndex)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320937)

Комментарий исходника

```
Removes the action binding (index need for multi-name fixups).

@param BindingToRemove The binding to remove.
@param BindingIndex The binding's index for actions with the same name to fixup their data.
@see AddActionBinding, ClearActionBindings, GetActionBinding, GetNumActionBindings
```

<a id="sym-1286421"></a>

## UInputComponent::ClearBindingValues

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 887 · prototype

```
void UInputComponent::ClearBindingValues()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320939)

Комментарий исходника

```
Clears all cached binding values.
```

<a id="sym-1286422"></a>

## UInputComponent::BindAction

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 894 · function

```
FInputActionBinding & UInputComponent::BindAction(const FName ActionName,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 894–899

```
896 Объявляет — FInputActionBinding AB( ActionName, KeyEvent );
897 Вызывает AB.ActionDelegate.BindDelegate(Object, Func)
898 Возвращает AddActionBinding(MoveTemp(AB))
```

<a id="sym-1286423"></a>

## UInputComponent::BindAction

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 906 · function

```
FInputActionBinding & UInputComponent::BindAction(const FName ActionName,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerWithKeySignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 906–911

```
908 Объявляет — FInputActionBinding AB( ActionName, KeyEvent );
909 Вызывает AB.ActionDelegate.BindDelegate(Object, Func)
910 Возвращает AddActionBinding(MoveTemp(AB))
```

<a id="sym-1286424"></a>

## UInputComponent::BindAction

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 918 · function

```
FInputActionBinding & UInputComponent::BindAction(const FName ActionName,const EInputEvent KeyEvent,UserClass * Object,typename DelegateType::template TMethodPtr<UserClass> Func,VarTypes...Vars)
```

Границы Ctags · строки 918–923

```
920 Объявляет — FInputActionBinding AB( ActionName, KeyEvent );
921 Вызывает AB.ActionDelegate.BindDelegate<DelegateType>(Object, Func, Vars...)
922 Возвращает AddActionBinding(MoveTemp(AB))
```

<a id="sym-1286425"></a>

## UInputComponent::BindAxis

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 930 · function

```
FInputAxisBinding & UInputComponent::BindAxis(const FName AxisName,UserClass * Object,typename FInputAxisHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 930–938

```
932 Вызывает LogDeprecatedBindingWarning(AxisName)
934 Объявляет — FInputAxisBinding AB( AxisName );
935 Вызывает AB.AxisDelegate.BindDelegate(Object, Func)
936 Вызывает AxisBindings.Emplace(MoveTemp(AB))
937 Возвращает AxisBindings.Last()
```

<a id="sym-1286426"></a>

## UInputComponent::RemoveAxisBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 945 · prototype

```
void UInputComponent::RemoveAxisBinding(const FName AxisName)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320940)

Комментарий исходника

```
Removes the axis binding with the specified name.

@param AxisName the name of the axis to remove.
```

<a id="sym-1286427"></a>

## UInputComponent::ClearAxisBindings

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 950 · prototype

```
void UInputComponent::ClearAxisBindings()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320941)

Комментарий исходника

```
Removes all axis bindings.
```

<a id="sym-1286428"></a>

## UInputComponent::BindAxis

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 957 · function

```
FInputAxisBinding & UInputComponent::BindAxis(const FName AxisName)
```

Границы Ctags · строки 957–964

```
959 Вызывает LogDeprecatedBindingWarning(AxisName)
961 Объявляет — FInputAxisBinding AB( AxisName );
962 Вызывает AxisBindings.Emplace(MoveTemp(AB))
963 Возвращает AxisBindings.Last()
```

<a id="sym-1286429"></a>

## UInputComponent::BindAxisKey

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 971 · function

```
FInputAxisKeyBinding & UInputComponent::BindAxisKey(const FKey AxisKey,UserClass * Object,typename FInputAxisHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 971–977

```
973 Объявляет — FInputAxisKeyBinding AB(AxisKey);
974 Вызывает AB.AxisDelegate.BindDelegate(Object, Func)
975 Вызывает AxisKeyBindings.Emplace(MoveTemp(AB))
976 Возвращает AxisKeyBindings.Last()
```

<a id="sym-1286430"></a>

## UInputComponent::BindAxisKey

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 984 · function

```
FInputAxisKeyBinding & UInputComponent::BindAxisKey(const FKey AxisKey)
```

Границы Ctags · строки 984–989

```
986 Объявляет — FInputAxisKeyBinding AB(AxisKey);
987 Вызывает AxisKeyBindings.Emplace(MoveTemp(AB))
988 Возвращает AxisKeyBindings.Last()
```

<a id="sym-1286431"></a>

## UInputComponent::RemoveAxisKeyBinding

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 996 · prototype

```
void UInputComponent::RemoveAxisKeyBinding(const FKey AxisKey)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320942)

Комментарий исходника

```
Removes the axis key binding with the specified key.

@param AxisKey the key of the axis to remove.
```

<a id="sym-1286432"></a>

## UInputComponent::BindVectorAxis

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1003 · function

```
FInputVectorAxisBinding & UInputComponent::BindVectorAxis(const FKey AxisKey,UserClass * Object,typename FInputVectorAxisHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 1003–1009

```
1005 Объявляет — FInputVectorAxisBinding AB(AxisKey);
1006 Вызывает AB.AxisDelegate.BindDelegate(Object, Func)
1007 Вызывает VectorAxisBindings.Emplace(MoveTemp(AB))
1008 Возвращает VectorAxisBindings.Last()
```

<a id="sym-1286433"></a>

## UInputComponent::BindVectorAxis

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1016 · function

```
FInputVectorAxisBinding & UInputComponent::BindVectorAxis(const FKey AxisKey)
```

Границы Ctags · строки 1016–1021

```
1018 Объявляет — FInputVectorAxisBinding AB(AxisKey);
1019 Вызывает VectorAxisBindings.Emplace(MoveTemp(AB))
1020 Возвращает VectorAxisBindings.Last()
```

<a id="sym-1286434"></a>

## UInputComponent::BindKey

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1028 · function

```
FInputKeyBinding & UInputComponent::BindKey(const FInputChord Chord,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 1028–1034

```
1030 Объявляет — FInputKeyBinding KB(Chord, KeyEvent);
1031 Вызывает KB.KeyDelegate.BindDelegate(Object, Func)
1032 Вызывает KeyBindings.Emplace(MoveTemp(KB))
1033 Возвращает KeyBindings.Last()
```

<a id="sym-1286435"></a>

## UInputComponent::BindKey

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1041 · function

```
FInputKeyBinding & UInputComponent::BindKey(const FKey Key,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 1041–1044

```
1043 Возвращает BindKey(FInputChord(Key, false, false, false, false), KeyEvent, Object, Func)
```

<a id="sym-1286436"></a>

## UInputComponent::BindKey

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1051 · function

```
FInputKeyBinding & UInputComponent::BindKey(const FKey Key,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerWithKeySignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 1051–1057

```
1053 Объявляет — FInputKeyBinding KB(FInputChord(Key, false, false, false, false), KeyEvent);
1054 Вызывает KB.KeyDelegate.BindDelegate(Object, Func)
1055 Вызывает KeyBindings.Emplace(MoveTemp(KB))
1056 Возвращает KeyBindings.Last()
```

<a id="sym-1286437"></a>

## UInputComponent::BindTouch

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1064 · function

```
FInputTouchBinding & UInputComponent::BindTouch(const EInputEvent KeyEvent,UserClass * Object,typename FInputTouchHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 1064–1070

```
1066 Объявляет — FInputTouchBinding TB(KeyEvent);
1067 Вызывает TB.TouchDelegate.BindDelegate(Object, Func)
1068 Вызывает TouchBindings.Emplace(MoveTemp(TB))
1069 Возвращает TouchBindings.Last()
```

<a id="sym-1286438"></a>

## UInputComponent::BindGesture

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1077 · function

```
FInputGestureBinding & UInputComponent::BindGesture(const FKey GestureKey,UserClass * Object,typename FInputGestureHandlerSignature::TMethodPtr<UserClass> Func)
```

Границы Ctags · строки 1077–1083

```
1079 Объявляет — FInputGestureBinding GB(GestureKey);
1080 Вызывает GB.GestureDelegate.BindDelegate(Object, Func)
1081 Вызывает GestureBindings.Emplace(MoveTemp(GB))
1082 Возвращает GestureBindings.Last()
```

<a id="sym-1286439"></a>

## UInputComponent::LogDeprecatedBindingWarning

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1092 · prototype

```
void UInputComponent::LogDeprecatedBindingWarning(const FName BindingName)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320927)

Комментарий исходника

```
Checks if the given action/axis binding name is deprecated. If it is, then log a warning.

@param BindingName The name of the
```

<a id="sym-1286440"></a>

## UInputComponent::GetActionsBoundToKey

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1095 · prototype

```
void UInputComponent::GetActionsBoundToKey(UPlayerInput * PlayerInput,FKey Key,TArray<TSharedPtr<FInputActionBinding>> & Actions) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320928)

Комментарий исходника

```
Retrieves the actions bound to the input component which are triggered by a given key. Requires that the internal key map has already been built.
```

<a id="sym-1286441"></a>

## UInputComponent::IsControllerKeyDown

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1101 · prototype

```
bool UInputComponent::IsControllerKeyDown(FKey Key) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320943)

Комментарий исходника

```
Returns true if the given key/button is pressed on the input of the controller (if present)
```

<a id="sym-1286442"></a>

## UInputComponent::WasControllerKeyJustPressed

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1105 · prototype

```
bool UInputComponent::WasControllerKeyJustPressed(FKey Key) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320944)

Комментарий исходника

```
Returns true if the given key/button was up last frame and down this frame.
```

<a id="sym-1286443"></a>

## UInputComponent::WasControllerKeyJustReleased

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1109 · prototype

```
bool UInputComponent::WasControllerKeyJustReleased(FKey Key) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320945)

Комментарий исходника

```
Returns true if the given key/button was down last frame and up this frame.
```

<a id="sym-1286444"></a>

## UInputComponent::GetControllerAnalogKeyState

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1113 · prototype

```
float UInputComponent::GetControllerAnalogKeyState(FKey Key) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320946)

Комментарий исходника

```
Returns the analog value for the given key/button.  If analog isn't supported, returns 1 for down and 0 for up.
```

<a id="sym-1286445"></a>

## UInputComponent::GetControllerVectorKeyState

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1117 · prototype

```
FVector UInputComponent::GetControllerVectorKeyState(FKey Key) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320947)

Комментарий исходника

```
Returns the vector value for the given key/button.
```

<a id="sym-1286446"></a>

## UInputComponent::GetTouchState

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1121 · prototype

```
void UInputComponent::GetTouchState(int32 FingerIndex,float & LocationX,float & LocationY,bool & bIsCurrentlyPressed) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320948)

Комментарий исходника

```
Returns the location of a touch, and if it's held down
```

<a id="sym-1286447"></a>

## UInputComponent::GetControllerKeyTimeDown

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1125 · prototype

```
float UInputComponent::GetControllerKeyTimeDown(FKey Key) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320949)

Комментарий исходника

```
Returns how long the given key/button has been down.  Returns 0 if it's up or it just went down this frame.
```

<a id="sym-1286448"></a>

## UInputComponent::GetControllerMouseDelta

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1129 · prototype

```
void UInputComponent::GetControllerMouseDelta(float & DeltaX,float & DeltaY) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320950)

Комментарий исходника

```
Retrieves how far the mouse moved this frame.
```

<a id="sym-1286449"></a>

## UInputComponent::GetControllerAnalogStickState

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1133 · prototype

```
void UInputComponent::GetControllerAnalogStickState(EControllerAnalogStick::Type WhichStick,float & StickX,float & StickY) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320951)

Комментарий исходника

```
Retrieves the X and Y displacement of the given analog stick.  For WhickStick, 0 = left, 1 = right.
```

<a id="sym-1286450"></a>

## FGetActionsBoundToKey::Get

Source/Runtime/Engine/Classes/Components/InputComponent.h, строка 1141 · function

```
void FGetActionsBoundToKey::Get(UInputComponent * InputComponent,UPlayerInput * PlayerInput,FKey Key,TArray<TSharedPtr<FInputActionBinding>> & Actions)
```

Передаёт управление InputComponent->GetActionsBoundToKey с аргументами PlayerInput, Key, Actions. Сам вызов записан как отдельная инструкция.

AST · строки 1141–1144

```
1143 Вызывает InputComponent->GetActionsBoundToKey(PlayerInput, Key, Actions)
```

<a id="sym-1286451"></a>

## FSkinnedMeshInstanceData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 29 · prototype

```
FSkinnedMeshInstanceData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286452"></a>

## FSkinnedMeshInstanceData::FSkinnedMeshInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 37 · function

```
FSkinnedMeshInstanceData::FSkinnedMeshInstanceData()
```

AST · строки 37–41

```
38 Инициализирует — : Transform(FTransform3f::Identity) , AnimationIndex(0)
40 Пустое тело функции.
```

<a id="sym-1286453"></a>

## FSkinnedMeshInstanceData::FSkinnedMeshInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 43 · function

```
FSkinnedMeshInstanceData::FSkinnedMeshInstanceData(const FTransform3f & InTransform,uint32 InAnimationIndex)
```

AST · строки 43–47

```
44 Инициализирует — : Transform(InTransform) , AnimationIndex(InAnimationIndex)
46 Пустое тело функции.
```

<a id="sym-1286454"></a>

## operator <<

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FSkinnedMeshInstanceData & InstanceData)
```

Границы Ctags · строки 49–54

```
51 Операция — Ar << InstanceData.Transform
52 Операция — Ar << InstanceData.AnimationIndex
53 Возвращает Ar
```

<a id="sym-1286455"></a>

## UInstancedSkinnedMeshComponent::UInstancedSkinnedMeshComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 133 · prototype

```
UInstancedSkinnedMeshComponent::UInstancedSkinnedMeshComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320956)

<a id="sym-1286456"></a>

## UInstancedSkinnedMeshComponent::~UInstancedSkinnedMeshComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 134 · prototype

```
UInstancedSkinnedMeshComponent::~UInstancedSkinnedMeshComponent()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320958)

<a id="sym-1286457"></a>

## UInstancedSkinnedMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 137 · prototype

```
void UInstancedSkinnedMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320964)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1286458"></a>

## UInstancedSkinnedMeshComponent::PostLoad

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 138 · prototype

```
void UInstancedSkinnedMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320965)

<a id="sym-1286459"></a>

## UInstancedSkinnedMeshComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 139 · prototype

```
void UInstancedSkinnedMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320966)

<a id="sym-1286460"></a>

## UInstancedSkinnedMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 141 · prototype

```
void UInstancedSkinnedMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321004)

<a id="sym-1286461"></a>

## UInstancedSkinnedMeshComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 142 · prototype

```
void UInstancedSkinnedMeshComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321005)

<a id="sym-1286462"></a>

## UInstancedSkinnedMeshComponent::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 143 · prototype

```
void UInstancedSkinnedMeshComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321006)

<a id="sym-1286463"></a>

## UInstancedSkinnedMeshComponent::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 144 · prototype

```
bool UInstancedSkinnedMeshComponent::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321007)

<a id="sym-1286464"></a>

## UInstancedSkinnedMeshComponent::OnRegister

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 149 · prototype

```
void UInstancedSkinnedMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320967)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1286465"></a>

## UInstancedSkinnedMeshComponent::SendRenderInstanceData_Concurrent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 150 · prototype

```
void UInstancedSkinnedMeshComponent::SendRenderInstanceData_Concurrent()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320985)

<a id="sym-1286466"></a>

## UInstancedSkinnedMeshComponent::TickComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 151 · prototype

```
void UInstancedSkinnedMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320968)

<a id="sym-1286467"></a>

## UInstancedSkinnedMeshComponent::IsHLODRelevant

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 152 · prototype

```
bool UInstancedSkinnedMeshComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320998)

<a id="sym-1286468"></a>

## UInstancedSkinnedMeshComponent::ComputeHLODHash

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 154 · prototype

```
void UInstancedSkinnedMeshComponent::ComputeHLODHash(class FHLODHashBuilder & HashBuilder) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320999)

<a id="sym-1286469"></a>

## UInstancedSkinnedMeshComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 156 · prototype

```
void UInstancedSkinnedMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1321.md#sym-1321000)

<a id="sym-1286470"></a>

## UInstancedSkinnedMeshComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 157 · prototype

```
void UInstancedSkinnedMeshComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321001)

<a id="sym-1286471"></a>

## UInstancedSkinnedMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 159 · prototype

```
TStructOnScope<FActorComponentInstanceData> UInstancedSkinnedMeshComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321008)

<a id="sym-1286472"></a>

## UInstancedSkinnedMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 163 · prototype

```
FBoxSphereBounds UInstancedSkinnedMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321013)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1286473"></a>

## UInstancedSkinnedMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 164 · prototype

```
FPrimitiveSceneProxy * UInstancedSkinnedMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321002)

<a id="sym-1286474"></a>

## UInstancedSkinnedMeshComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 165 · prototype

```
void UInstancedSkinnedMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321003)

<a id="sym-1286475"></a>

## UInstancedSkinnedMeshComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 169 · prototype

```
UBodySetup * UInstancedSkinnedMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321047)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1286476"></a>

## UInstancedSkinnedMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 170 · prototype

```
bool UInstancedSkinnedMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321050)

<a id="sym-1286477"></a>

## UInstancedSkinnedMeshComponent::GetBodyInstance

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 171 · prototype

```
FBodyInstance * UInstancedSkinnedMeshComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321058)

<a id="sym-1286478"></a>

## UInstancedSkinnedMeshComponent::RecreateInstanceBody

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 172 · prototype

```
void UInstancedSkinnedMeshComponent::RecreateInstanceBody(int32 InstanceBodyIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321059)

<a id="sym-1286479"></a>

## UInstancedSkinnedMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 173 · prototype

```
bool UInstancedSkinnedMeshComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321062)

<a id="sym-1286480"></a>

## UInstancedSkinnedMeshComponent::LineTraceComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 174 · prototype

```
bool UInstancedSkinnedMeshComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321063)

<a id="sym-1286481"></a>

## UInstancedSkinnedMeshComponent::SweepComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 175 · prototype

```
bool UInstancedSkinnedMeshComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321064)

<a id="sym-1286482"></a>

## UInstancedSkinnedMeshComponent::OverlapComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 176 · prototype

```
bool UInstancedSkinnedMeshComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321065)

<a id="sym-1286483"></a>

## UInstancedSkinnedMeshComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 177 · prototype

```
bool UInstancedSkinnedMeshComponent::ComponentOverlapComponentImpl(UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321066)

<a id="sym-1286484"></a>

## UInstancedSkinnedMeshComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 178 · prototype

```
bool UInstancedSkinnedMeshComponent::ComponentOverlapMultiImpl(TArray<FOverlapResult> & OutOverlaps,const UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321067)

<a id="sym-1286485"></a>

## UInstancedSkinnedMeshComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 179 · prototype

```
void UInstancedSkinnedMeshComponent::OnActorEnableCollisionChanged()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321068)

<a id="sym-1286486"></a>

## UInstancedSkinnedMeshComponent::GetPhysicsObjectById

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 180 · prototype

```
Chaos::FPhysicsObject * UInstancedSkinnedMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321060)

<a id="sym-1286487"></a>

## UInstancedSkinnedMeshComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 181 · prototype

```
TArray<Chaos::FPhysicsObject * > UInstancedSkinnedMeshComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321061)

<a id="sym-1286488"></a>

## UInstancedSkinnedMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 183 · prototype

```
void UInstancedSkinnedMeshComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321054)

<a id="sym-1286489"></a>

## UInstancedSkinnedMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 184 · prototype

```
void UInstancedSkinnedMeshComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321055)

<a id="sym-1286490"></a>

## UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 185 · prototype

```
void UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321056)

<a id="sym-1286491"></a>

## UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 186 · prototype

```
bool UInstancedSkinnedMeshComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321057)

<a id="sym-1286492"></a>

## UInstancedSkinnedMeshComponent::GetNaniteResources

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 191 · prototype

```
const Nanite::FResources * UInstancedSkinnedMeshComponent::GetNaniteResources() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320981)

Комментарий исходника

```
~ Begin USkinnedMeshComponent Interface
```

<a id="sym-1286493"></a>

## UInstancedSkinnedMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 192 · prototype

```
void UInstancedSkinnedMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=nullptr)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321015)

<a id="sym-1286494"></a>

## UInstancedSkinnedMeshComponent::PreAssetCompilation

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 197 · prototype

```
void UInstancedSkinnedMeshComponent::PreAssetCompilation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320982)

Комментарий исходника

```
Called by the asset compilers (FAnimBankCompilingManager / FSkinnedAssetCompilingManager) when done to allow render state to be created.
```

<a id="sym-1286495"></a>

## UInstancedSkinnedMeshComponent::PostAssetCompilation

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 198 · prototype

```
void UInstancedSkinnedMeshComponent::PostAssetCompilation()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320983)

<a id="sym-1286496"></a>

## UInstancedSkinnedMeshComponent::SetNumGPUInstances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 204 · prototype

```
void UInstancedSkinnedMeshComponent::SetNumGPUInstances(int32 InCount)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321016)

<a id="sym-1286497"></a>

## UInstancedSkinnedMeshComponent::UsesGPUOnlyInstances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 206 · function

```
bool UInstancedSkinnedMeshComponent::UsesGPUOnlyInstances() const
```

AST · строки 206–206

```
206 Возвращает bIsInstanceDataGPUOnly
```

<a id="sym-1286498"></a>

## UInstancedSkinnedMeshComponent::GetPrimitiveBoundsOverride

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 208 · function

```
FBox UInstancedSkinnedMeshComponent::GetPrimitiveBoundsOverride() const
```

AST · строки 208–208

```
208 Возвращает PrimitiveBoundsOverride
```

<a id="sym-1286499"></a>

## UInstancedSkinnedMeshComponent::SetPrimitiveBoundsOverride

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 209 · function

```
void UInstancedSkinnedMeshComponent::SetPrimitiveBoundsOverride(const FBox & InBounds)
```

Выполняет присваивание PrimitiveBoundsOverride из InBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в PrimitiveBoundsOverride значение InBounds
```

<a id="sym-1286500"></a>

## UInstancedSkinnedMeshComponent::AddInstance

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 213 · prototype

```
FPrimitiveInstanceId UInstancedSkinnedMeshComponent::AddInstance(const FTransform & InstanceTransform,int32 AnimationIndex,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321017)

Комментарий исходника

```
Add an instance to this component. Transform is given in local space of this component unless bWorldSpace is set.
```

<a id="sym-1286501"></a>

## UInstancedSkinnedMeshComponent::AddInstances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 217 · prototype

```
TArray<FPrimitiveInstanceId> UInstancedSkinnedMeshComponent::AddInstances(const TArray<FTransform> & Transforms,const TArray<int32> & AnimationIndices,bool bShouldReturnIds,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321018)

Комментарий исходника

```
Add multiple instances to this component. Transform is given in local space of this component unless bWorldSpace is set.
```

<a id="sym-1286502"></a>

## UInstancedSkinnedMeshComponent::SetCustomDataValue

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 221 · prototype

```
bool UInstancedSkinnedMeshComponent::SetCustomDataValue(FPrimitiveInstanceId InstanceId,int32 CustomDataIndex,float CustomDataValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321019)

Комментарий исходника

```
Update custom data for specific instance
```

<a id="sym-1286503"></a>

## UInstancedSkinnedMeshComponent::SetCustomData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 224 · function

```
bool UInstancedSkinnedMeshComponent::SetCustomData(FPrimitiveInstanceId InstanceId,const TArray<float> & CustomDataFloats)
```

AST · строки 224–227

```
226 Возвращает SetCustomData(InstanceId, TConstArrayView<float>(CustomDataFloats))
```

<a id="sym-1286504"></a>

## UInstancedSkinnedMeshComponent::SetCustomData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 230 · prototype

```
bool UInstancedSkinnedMeshComponent::SetCustomData(FPrimitiveInstanceId InstanceId,TConstArrayView<float> CustomDataFloats)
```

Комментарий исходника

```
Update all custom data values for specific instance, the size of the array view must match the NumCustomDataFloats. Returns True on success.
```

<a id="sym-1286505"></a>

## UInstancedSkinnedMeshComponent::GetCustomData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 233 · function

```
bool UInstancedSkinnedMeshComponent::GetCustomData(FPrimitiveInstanceId InstanceId,TArray<float> & CustomDataFloats) const
```

AST · строки 233–236

```
235 Возвращает GetCustomData(InstanceId, TArrayView<float>(CustomDataFloats))
```

<a id="sym-1286506"></a>

## UInstancedSkinnedMeshComponent::GetCustomData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 239 · prototype

```
bool UInstancedSkinnedMeshComponent::GetCustomData(FPrimitiveInstanceId InstanceId,TArrayView<float> CustomDataFloats) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321022)

Комментарий исходника

```
Get all custom data values for specific instance, the size of the array view must match the NumCustomDataFloats. Returns True on success.
```

<a id="sym-1286507"></a>

## UInstancedSkinnedMeshComponent::SetNumCustomDataFloats

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 243 · prototype

```
void UInstancedSkinnedMeshComponent::SetNumCustomDataFloats(int32 InNumCustomDataFloats)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321021)

Комментарий исходника

```
Update number of custom data entries per instance. This applies to all instances and will reallocate the full custom data buffer and reset all values to 0
```

<a id="sym-1286508"></a>

## UInstancedSkinnedMeshComponent::GetInstanceTransform

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 247 · prototype

```
bool UInstancedSkinnedMeshComponent::GetInstanceTransform(FPrimitiveInstanceId InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321023)

Комментарий исходника

```
Get the transform for the instance specified. Instance is returned in local space of this component unless bWorldSpace is set. Returns True on success.
```

<a id="sym-1286509"></a>

## UInstancedSkinnedMeshComponent::GetInstancePrevTransform

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 251 · prototype

```
bool UInstancedSkinnedMeshComponent::GetInstancePrevTransform(FPrimitiveInstanceId InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321024)

Комментарий исходника

```
Get the previous transform for the instance specified. Instance is returned in local space of this component unless bWorldSpace is set. Returns True on success.
```

<a id="sym-1286510"></a>

## UInstancedSkinnedMeshComponent::SetInstanceTransform

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 255 · prototype

```
bool UInstancedSkinnedMeshComponent::SetInstanceTransform(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321025)

Комментарий исходника

```
Update the transform for the instance specified.
```

<a id="sym-1286511"></a>

## UInstancedSkinnedMeshComponent::SetInstancePrevTransform

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 259 · prototype

```
bool UInstancedSkinnedMeshComponent::SetInstancePrevTransform(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321027)

Комментарий исходника

```
Update the previous transform for the instance specified.
```

<a id="sym-1286512"></a>

## UInstancedSkinnedMeshComponent::SetInstanceTransforms

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 263 · prototype

```
bool UInstancedSkinnedMeshComponent::SetInstanceTransforms(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,const FTransform & InstancePrevTransform,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321028)

Комментарий исходника

```
Update both the current and previous transforms for the instance specified.
```

<a id="sym-1286513"></a>

## UInstancedSkinnedMeshComponent::SetHasPerInstancePrevTransforms

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 267 · prototype

```
void UInstancedSkinnedMeshComponent::SetHasPerInstancePrevTransforms(bool bInHasPreviousTransforms)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321026)

Комментарий исходника

```
Enables or disables per-instance previous transforms for motion blur. Use SetInstancePrevTransform or SetInstanceTransforms to provide previous transforms.
```

<a id="sym-1286514"></a>

## UInstancedSkinnedMeshComponent::GetInstanceAnimationIndex

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 271 · prototype

```
bool UInstancedSkinnedMeshComponent::GetInstanceAnimationIndex(FPrimitiveInstanceId InstanceId,int32 & OutAnimationIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321029)

Комментарий исходника

```
Get the animation index for the instance specified. Returns True on success.
```

<a id="sym-1286515"></a>

## UInstancedSkinnedMeshComponent::SetInstanceAnimationIndex

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 275 · prototype

```
bool UInstancedSkinnedMeshComponent::SetInstanceAnimationIndex(FPrimitiveInstanceId InstanceId,int32 OutAnimationIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321030)

Комментарий исходника

```
Set the animation index for the instance specified. Returns True on success.
```

<a id="sym-1286516"></a>

## UInstancedSkinnedMeshComponent::UpdateInstance

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 279 · prototype

```
bool UInstancedSkinnedMeshComponent::UpdateInstance(FPrimitiveInstanceId InstanceId,const FTransform & InstanceTransform,int32 AnimationIndex,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321031)

Комментарий исходника

```
Updates an instance on this component. Transform is given in local space of this component unless bWorldSpace is set.
```

<a id="sym-1286517"></a>

## UInstancedSkinnedMeshComponent::RemoveInstance

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 283 · prototype

```
bool UInstancedSkinnedMeshComponent::RemoveInstance(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321032)

Комментарий исходника

```
Remove the instance specified. Returns True on success.
```

<a id="sym-1286518"></a>

## UInstancedSkinnedMeshComponent::RemoveInstances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 287 · prototype

```
void UInstancedSkinnedMeshComponent::RemoveInstances(const TArray<FPrimitiveInstanceId> & InstancesToRemove)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321033)

Комментарий исходника

```
Remove the instances specified. Returns True on success.
```

<a id="sym-1286519"></a>

## UInstancedSkinnedMeshComponent::ClearInstances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 291 · prototype

```
void UInstancedSkinnedMeshComponent::ClearInstances()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321034)

Комментарий исходника

```
Clear all instances being rendered by this component.
```

<a id="sym-1286520"></a>

## UInstancedSkinnedMeshComponent::GetTransformProvider

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 294 · prototype

```
class:UTransformProviderData * UInstancedSkinnedMeshComponent::GetTransformProvider() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320972)

<a id="sym-1286521"></a>

## UInstancedSkinnedMeshComponent::SetTransformProvider

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 297 · prototype

```
void UInstancedSkinnedMeshComponent::SetTransformProvider(class UTransformProviderData * InTransformProvider)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320973)

<a id="sym-1286522"></a>

## UInstancedSkinnedMeshComponent::OptimizeInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 305 · prototype

```
void UInstancedSkinnedMeshComponent::OptimizeInstanceData(bool bShouldRetainIdMap=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320975)

Комментарий исходника

```
Optimize the instance data by performing sorting according to spatial hash on the _source_ data.
Note that this reorders the instances and thus any indexing will change. By default resets the ID mapping to identity.
 @param bShouldRetainIdMap	If true, the id mapping is updated instead of reset to identity, this retains the validity of the IDs but adds some memory and storage cost (for the ID mapping).
```

<a id="sym-1286523"></a>

## UInstancedSkinnedMeshComponent::IsEnabled

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 307 · prototype

```
bool UInstancedSkinnedMeshComponent::IsEnabled() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320969)

<a id="sym-1286524"></a>

## UInstancedSkinnedMeshComponent::SetInstanceBoneAttachment

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 311 · prototype

```
void UInstancedSkinnedMeshComponent::SetInstanceBoneAttachment(FPrimitiveInstanceId InstanceId,FPrimitiveInstanceId ParentInstanceId,UInstancedSkinnedMeshComponent * Parent,FName SocketName)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320991)

Комментарий исходника

```
Attach an instance to a parent instance's bone at a socket or bone.
```

<a id="sym-1286525"></a>

## UInstancedSkinnedMeshComponent::ClearInstanceBoneAttachment

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 319 · prototype

```
void UInstancedSkinnedMeshComponent::ClearInstanceBoneAttachment(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320992)

Комментарий исходника

```
Detach an instance from bone attachment.
```

<a id="sym-1286526"></a>

## UInstancedSkinnedMeshComponent::HasBoneAttachmentParents

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 323 · function

```
bool UInstancedSkinnedMeshComponent::HasBoneAttachmentParents() const
```

AST · строки 323–323

```
323 Возвращает BoneAttachmentSockets.Num() > 0
```

<a id="sym-1286527"></a>

## UInstancedSkinnedMeshComponent::GetInstanceCount

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 326 · prototype

```
int32 UInstancedSkinnedMeshComponent::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320970)

<a id="sym-1286528"></a>

## UInstancedSkinnedMeshComponent::GetInstanceId

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 329 · prototype

```
FPrimitiveInstanceId UInstancedSkinnedMeshComponent::GetInstanceId(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320971)

<a id="sym-1286529"></a>

## UInstancedSkinnedMeshComponent::SetAnimationMinScreenSize

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 332 · prototype

```
void UInstancedSkinnedMeshComponent::SetAnimationMinScreenSize(float InAnimationMinScreenSize)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321010)

<a id="sym-1286530"></a>

## UInstancedSkinnedMeshComponent::GetNumCustomDataFloats

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 334 · function

```
int32 UInstancedSkinnedMeshComponent::GetNumCustomDataFloats() const
```

AST · строки 334–334

```
334 Возвращает NumCustomDataFloats
```

<a id="sym-1286531"></a>

## UInstancedSkinnedMeshComponent::GetInstanceCustomData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 335 · function

```
const TArray<float> & UInstancedSkinnedMeshComponent::GetInstanceCustomData() const
```

Границы Ctags · строки 335–335

```
335 Возвращает InstanceCustomData
```

<a id="sym-1286532"></a>

## UInstancedSkinnedMeshComponent::GetInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 336 · function

```
const TArray<FSkinnedMeshInstanceData> & UInstancedSkinnedMeshComponent::GetInstanceData() const
```

Границы Ctags · строки 336–336

```
336 Возвращает InstanceData
```

<a id="sym-1286533"></a>

## UInstancedSkinnedMeshComponent::GetInstancePrevTransforms

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 338 · function

```
TConstArrayView<FTransform3f> UInstancedSkinnedMeshComponent::GetInstancePrevTransforms() const
```

AST · строки 338–341

```
340 Возвращает PerInstancePrevTransform
```

<a id="sym-1286534"></a>

## UInstancedSkinnedMeshComponent::GetInstanceCountGPUOnly

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 343 · function

```
int32 UInstancedSkinnedMeshComponent::GetInstanceCountGPUOnly() const
```

AST · строки 343–343

```
343 Возвращает NumInstancesGPUOnly
```

<a id="sym-1286535"></a>

## UInstancedSkinnedMeshComponent::GetMinDrawDistance

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 345 · function

```
int32 UInstancedSkinnedMeshComponent::GetMinDrawDistance() const
```

AST · строки 345–345

```
345 Возвращает InstanceMinDrawDistance
```

<a id="sym-1286536"></a>

## UInstancedSkinnedMeshComponent::GetCullDistances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 346 · function

```
void UInstancedSkinnedMeshComponent::GetCullDistances(int32 & OutStartCullDistance,int32 & OutEndCullDistance) const
```

AST · строки 346–346

```
346 Записывает в OutStartCullDistance значение InstanceStartCullDistance
346 Записывает в OutEndCullDistance значение InstanceEndCullDistance
```

<a id="sym-1286537"></a>

## UInstancedSkinnedMeshComponent::SetCullDistances

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 347 · prototype

```
void UInstancedSkinnedMeshComponent::SetCullDistances(int32 StartCullDistance,int32 EndCullDistance)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321009)

<a id="sym-1286538"></a>

## UInstancedSkinnedMeshComponent::PreApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 351 · prototype

```
void UInstancedSkinnedMeshComponent::PreApplyComponentInstanceData(struct FInstancedSkinnedMeshComponentInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321011)

Комментарий исходника

```
Handle changes that must happen before the proxy is recreated.
```

<a id="sym-1286539"></a>

## UInstancedSkinnedMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 354 · prototype

```
void UInstancedSkinnedMeshComponent::ApplyComponentInstanceData(struct FInstancedSkinnedMeshComponentInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321012)

Комментарий исходника

```
Applies the cached component instance data to a newly blueprint constructed component.
```

<a id="sym-1286540"></a>

## UInstancedSkinnedMeshComponent::GetComponentDesc

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 356 · prototype

```
FInstanceDataManagerSourceDataDesc UInstancedSkinnedMeshComponent::GetComponentDesc(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320984)

<a id="sym-1286541"></a>

## UInstancedSkinnedMeshComponent::CreateHitProxyData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 372 · prototype

```
void UInstancedSkinnedMeshComponent::CreateHitProxyData(TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321041)

<a id="sym-1286542"></a>

## UInstancedSkinnedMeshComponent::AddInstanceInternal

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 376 · prototype

```
FPrimitiveInstanceId UInstancedSkinnedMeshComponent::AddInstanceInternal(int32 InstanceIndex,const FTransform & InstanceTransform,int32 AnimationIndex,bool bWorldSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321042)

<a id="sym-1286543"></a>

## UInstancedSkinnedMeshComponent::RemoveInstanceInternal

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 380 · prototype

```
bool UInstancedSkinnedMeshComponent::RemoveInstanceInternal(int32 InstanceIndex,bool InstanceAlreadyRemoved)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321043)

<a id="sym-1286544"></a>

## UInstancedSkinnedMeshComponent::ApplyInheritedPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 383 · prototype

```
void UInstancedSkinnedMeshComponent::ApplyInheritedPerInstanceData(const UInstancedSkinnedMeshComponent * InArchetype)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320976)

<a id="sym-1286545"></a>

## UInstancedSkinnedMeshComponent::ShouldInheritPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 384 · prototype

```
bool UInstancedSkinnedMeshComponent::ShouldInheritPerInstanceData(const UInstancedSkinnedMeshComponent * InArchetype) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320978)

<a id="sym-1286546"></a>

## UInstancedSkinnedMeshComponent::ShouldInheritPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 385 · prototype

```
bool UInstancedSkinnedMeshComponent::ShouldInheritPerInstanceData() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320977)

<a id="sym-1286547"></a>

## UInstancedSkinnedMeshComponent::SetInstanceDataGPUOnly

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 387 · prototype

```
void UInstancedSkinnedMeshComponent::SetInstanceDataGPUOnly(bool bInInstancesGPUOnly)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320979)

<a id="sym-1286548"></a>

## UInstancedSkinnedMeshComponent::SetupNewInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 390 · prototype

```
void UInstancedSkinnedMeshComponent::SetupNewInstanceData(FSkinnedMeshInstanceData & InOutNewInstanceData,int32 InInstanceIndex,const FTransform3f & InInstanceTransform,int32 AnimationIndex)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320980)

Комментарий исходника

```
Sets up new instance data to sensible defaults, creates physics counterparts if possible.
```

<a id="sym-1286549"></a>

## UInstancedSkinnedMeshComponent::CreateAllInstanceBodies

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 393 · prototype

```
void UInstancedSkinnedMeshComponent::CreateAllInstanceBodies()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321051)

Комментарий исходника

```
Create all physics body instances for all instances.
```

<a id="sym-1286550"></a>

## UInstancedSkinnedMeshComponent::ClearAllInstanceBodies

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 395 · prototype

```
void UInstancedSkinnedMeshComponent::ClearAllInstanceBodies()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321052)

Комментарий исходника

```
Destroy all physics body instances.
```

<a id="sym-1286551"></a>

## UInstancedSkinnedMeshComponent::UpdateInstanceBodyTransform

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 397 · prototype

```
void UInstancedSkinnedMeshComponent::UpdateInstanceBodyTransform(int32 InstanceIndex,const FTransform & WorldSpaceInstanceTransform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321053)

Комментарий исходника

```
Update a single instance's physics body transform.
```

<a id="sym-1286552"></a>

## UInstancedSkinnedMeshComponent::BuildMergedBodySetup

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 400 · prototype

```
void UInstancedSkinnedMeshComponent::BuildMergedBodySetup()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321048)

Комментарий исходника

```
Build a merged UBodySetup that aggregates collision from all bones in the physics asset.
```

<a id="sym-1286553"></a>

## UInstancedSkinnedMeshComponent::ShouldForceRefPose

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 406 · prototype

```
bool UInstancedSkinnedMeshComponent::ShouldForceRefPose()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320959)

<a id="sym-1286554"></a>

## UInstancedSkinnedMeshComponent::ShouldUseAnimationBounds

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 407 · prototype

```
bool UInstancedSkinnedMeshComponent::ShouldUseAnimationBounds()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320960)

<a id="sym-1286555"></a>

## UInstancedSkinnedMeshComponent::CreateMeshObject

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 409 · prototype

```
FSkeletalMeshObject * UInstancedSkinnedMeshComponent::CreateMeshObject(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,TObjectPtr<UTransformProviderData> InTransformProvider,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286556"></a>

## UInstancedSkinnedMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 410 · prototype

```
FPrimitiveSceneProxy * UInstancedSkinnedMeshComponent::CreateSceneProxy(const FInstancedSkinnedMeshSceneProxyDesc & Desc,bool bHideSkin,bool bShouldNaniteSkin,bool bIsEnabled,int32 MinLODIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286557"></a>

## UInstancedSkinnedMeshComponent::GetOrCreateInstanceDataSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 412 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedSkinnedMeshComponent::GetOrCreateInstanceDataSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321044)

<a id="sym-1286558"></a>

## UInstancedSkinnedMeshComponent::GetInstanceDataSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 414 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedSkinnedMeshComponent::GetInstanceDataSceneProxy() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321045)

<a id="sym-1286559"></a>

## UInstancedSkinnedMeshComponent::CreateInstanceDataProxyGPUOnly

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 416 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedSkinnedMeshComponent::CreateInstanceDataProxyGPUOnly() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321046)

<a id="sym-1286560"></a>

## UInstancedSkinnedMeshComponent::FlushBoneAttachmentSockets

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 436 · prototype

```
void UInstancedSkinnedMeshComponent::FlushBoneAttachmentSockets()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320993)

<a id="sym-1286561"></a>

## UInstancedSkinnedMeshComponent::AcquireBoneAttachmentSocket

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 438 · prototype

```
int32 UInstancedSkinnedMeshComponent::AcquireBoneAttachmentSocket(UInstancedSkinnedMeshComponent * Parent,FName SocketName,bool bDeferResolve=false)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320986)

<a id="sym-1286562"></a>

## UInstancedSkinnedMeshComponent::ResolveBoneAttachmentSocket

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 439 · prototype

```
bool UInstancedSkinnedMeshComponent::ResolveBoneAttachmentSocket(FBoneAttachmentSocketRef & Socket)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320987)

<a id="sym-1286563"></a>

## UInstancedSkinnedMeshComponent::ReleaseBoneAttachmentSocket

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 440 · prototype

```
void UInstancedSkinnedMeshComponent::ReleaseBoneAttachmentSocket(int32 SocketIndex)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320988)

<a id="sym-1286564"></a>

## UInstancedSkinnedMeshComponent::MarkBoneAttachmentBindingDirty

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 442 · prototype

```
void UInstancedSkinnedMeshComponent::MarkBoneAttachmentBindingDirty(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320989)

<a id="sym-1286565"></a>

## UInstancedSkinnedMeshComponent::ResetBoneAttachmentDirtyState

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 443 · prototype

```
void UInstancedSkinnedMeshComponent::ResetBoneAttachmentDirtyState()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320990)

<a id="sym-1286566"></a>

## UInstancedSkinnedMeshComponent::SaveBoneAttachments

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 445 · prototype

```
void UInstancedSkinnedMeshComponent::SaveBoneAttachments(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320996)

<a id="sym-1286567"></a>

## UInstancedSkinnedMeshComponent::LoadBoneAttachments

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 446 · prototype

```
void UInstancedSkinnedMeshComponent::LoadBoneAttachments(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320997)

<a id="sym-1286568"></a>

## UInstancedSkinnedMeshComponent::GetBoneAttachmentSockets

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 448 · prototype

```
TArray<FBoneAttachmentSocket> UInstancedSkinnedMeshComponent::GetBoneAttachmentSockets()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320995)

<a id="sym-1286569"></a>

## UInstancedSkinnedMeshComponent::SetSkinnedAssetCallback

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 457 · prototype

```
void UInstancedSkinnedMeshComponent::SetSkinnedAssetCallback()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321014)

<a id="sym-1286570"></a>

## UInstancedSkinnedMeshComponent::BuildSceneDesc

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 461 · function

```
void UInstancedSkinnedMeshComponent::BuildSceneDesc(FPrimitiveSceneProxyDesc * InSceneProxyDesc,FPrimitiveSceneDesc & OutPrimitiveSceneDesc)
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-1286571"></a>

## FInstancedSkinnedMeshComponentInstanceData::FInstancedSkinnedMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 471 · prototype

```
FInstancedSkinnedMeshComponentInstanceData::FInstancedSkinnedMeshComponentInstanceData()
```

Явное объявление · строки 471–471

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286572"></a>

## FInstancedSkinnedMeshComponentInstanceData::FInstancedSkinnedMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 473 · function

```
FInstancedSkinnedMeshComponentInstanceData::FInstancedSkinnedMeshComponentInstanceData(const UInstancedSkinnedMeshComponent * InComponent)
```

AST · строки 473–480

```
474 Инициализирует — : FSceneComponentInstanceData(InComponent) , SkinnedAsset(InComponent->GetSkinnedAsset()) , PrimitiveBoundsOverride(InComponent->GetPrimitiveBoundsOverride()) , bIsInstanceDataGPUOnly(InComponent->UsesGPUOnlyInstances()) , NumInstancesGPUOnly(InComponent->GetInstanceCountGPUOnly())
479 Пустое тело функции.
```

<a id="sym-1286573"></a>

## FInstancedSkinnedMeshComponentInstanceData::~FInstancedSkinnedMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 482 · prototype

```
FInstancedSkinnedMeshComponentInstanceData::~FInstancedSkinnedMeshComponentInstanceData()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286574"></a>

## FInstancedSkinnedMeshComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 484 · function

```
bool FInstancedSkinnedMeshComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 484–487

```
486 Возвращает true
```

<a id="sym-1286575"></a>

## FInstancedSkinnedMeshComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 489 · function

```
void FInstancedSkinnedMeshComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 489–495

```
492 Вызывает CastChecked<UInstancedSkinnedMeshComponent>(Component)->PreApplyComponentInstanceData(this)
493 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
494 Вызывает CastChecked<UInstancedSkinnedMeshComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1286576"></a>

## FInstancedSkinnedMeshComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/InstancedSkinnedMeshComponent.h, строка 497 · function

```
void FInstancedSkinnedMeshComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 497–501

```
499 Вызывает Super::AddReferencedObjects(Collector)
500 Вызывает Collector.AddReferencedObject(SkinnedAsset)
```

<a id="sym-1286577"></a>

## FInstancedStaticMeshInstanceData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 42 · prototype

```
FInstancedStaticMeshInstanceData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286578"></a>

## FInstancedStaticMeshInstanceData::FInstancedStaticMeshInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 47 · function

```
FInstancedStaticMeshInstanceData::FInstancedStaticMeshInstanceData()
```

AST · строки 47–50

```
48 Инициализирует — : Transform(FMatrix::Identity)
49 Пустое тело функции.
```

<a id="sym-1286579"></a>

## FInstancedStaticMeshInstanceData::FInstancedStaticMeshInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 52 · function

```
FInstancedStaticMeshInstanceData::FInstancedStaticMeshInstanceData(const FMatrix & InTransform)
```

AST · строки 52–55

```
53 Инициализирует — : Transform(InTransform)
54 Пустое тело функции.
```

<a id="sym-1286580"></a>

## operator <<

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 57 · function

```
FArchive & operator <<(FArchive & Ar,FInstancedStaticMeshInstanceData & InstanceData)
```

Границы Ctags · строки 57–63

```
61 Операция — Ar << InstanceData.Transform
62 Возвращает Ar
```

<a id="sym-1286581"></a>

## FInstancedStaticMeshMappingInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 69 · prototype

```
FInstancedStaticMeshMappingInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286582"></a>

## FInstancedStaticMeshMappingInfo::FInstancedStaticMeshMappingInfo

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 73 · function

```
FInstancedStaticMeshMappingInfo::FInstancedStaticMeshMappingInfo()
```

AST · строки 73–76

```
74 Инициализирует — : Mapping(nullptr)
75 Пустое тело функции.
```

<a id="sym-1286583"></a>

## FInstancedStaticMeshRandomSeed::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 82 · prototype

```
FInstancedStaticMeshRandomSeed::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286584"></a>

## operator <<

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 90 · function

```
FArchive & operator <<(FArchive & Ar,FInstancedStaticMeshRandomSeed & InstanceData)
```

Границы Ctags · строки 90–95

```
92 Операция — Ar << InstanceData.StartInstanceIndex
93 Операция — Ar << InstanceData.RandomSeed
94 Возвращает Ar
```

<a id="sym-1286585"></a>

## FBoundsCacheElement::FBoundsCacheElement

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 103 · function

```
GENERATED_USTRUCT_BODY () FBoundsCacheElement::FBoundsCacheElement()
```

AST · строки 103–108

```
104 Инициализирует — : bIsValid(false) , Hash(0) , Value(ForceInit)
107 Пустое тело функции.
```

<a id="sym-1286586"></a>

## FBoundsCacheElement::Invalidate

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 110 · function

```
void FBoundsCacheElement::Invalidate()
```

Выполняет присваивание bIsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в bIsValid значение false
```

<a id="sym-1286587"></a>

## FBoundsCacheElement::IsValid

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 115 · function

```
bool FBoundsCacheElement::IsValid() const
```

AST · строки 115–118

```
117 Возвращает bIsValid
```

<a id="sym-1286588"></a>

## FBoundsCacheElement::CacheValue

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 120 · function

```
void FBoundsCacheElement::CacheValue(const FBoxSphereBounds & InValue,uint32 InHash=0)
```

AST · строки 120–125

```
122 Записывает в bIsValid значение true
123 Записывает в Value значение InValue
124 Записывает в Hash значение InHash
```

<a id="sym-1286589"></a>

## FBoundsCacheElement::GetValue

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 127 · function

```
const FBoxSphereBounds & FBoundsCacheElement::GetValue(bool bCheckValid=true) const
```

Границы Ctags · строки 127–131

```
129 Вызывает ensure(!bCheckValid || bIsValid)
130 Возвращает Value
```

<a id="sym-1286590"></a>

## FBoundsCacheElement::operator ==

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 133 · function

```
bool FBoundsCacheElement::operator ==(uint32 InHash) const
```

AST · строки 133–136

```
135 Возвращает bIsValid && (Hash == InHash)
```

<a id="sym-1286591"></a>

## FBoundsCacheElement::operator !=

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 138 · function

```
bool FBoundsCacheElement::operator !=(uint32 InHash) const
```

AST · строки 138–141

```
140 Возвращает !(*this == InHash)
```

<a id="sym-1286592"></a>

## FBoundsCacheElement::GetHash

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 143 · prototype

```
uint32 FBoundsCacheElement::GetHash(const FTransform & InBoundTransform,const FBox & InInstanceBounds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329661)

<a id="sym-1286593"></a>

## UInstancedStaticMeshComponent::UInstancedStaticMeshComponent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 163 · prototype

```
UInstancedStaticMeshComponent::UInstancedStaticMeshComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329627)

Комментарий исходника

```
Needs implementation in InstancedStaticMesh.cpp to compile UniquePtr for forward declared class
```

<a id="sym-1286594"></a>

## UInstancedStaticMeshComponent::~UInstancedStaticMeshComponent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 164 · prototype

```
UInstancedStaticMeshComponent::~UInstancedStaticMeshComponent()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329628)

<a id="sym-1286595"></a>

## UInstancedStaticMeshComponent::GetRenderIndex

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 267 · function

```
int32 UInstancedStaticMeshComponent::GetRenderIndex(int32 InInstanceIndex) const
```

AST · строки 267–267

```
267 Возвращает InstanceReorderTable.IsValidIndex(InInstanceIndex) ? InstanceReorderTable[InInstanceIndex] : InInstanceIndex
```

<a id="sym-1286596"></a>

## UInstancedStaticMeshComponent::AddInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 271 · prototype

```
int32 UInstancedStaticMeshComponent::AddInstance(const FTransform & InstanceTransform,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329686)

Комментарий исходника

```
Add an instance to this component. Transform is given in local space of this component unless bWorldSpace is set.
```

<a id="sym-1286597"></a>

## UInstancedStaticMeshComponent::AddInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 275 · prototype

```
TArray<int32> UInstancedStaticMeshComponent::AddInstances(const TArray<FTransform> & InstanceTransforms,bool bShouldReturnIndices,bool bWorldSpace=false,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329688)

Комментарий исходника

```
Add multiple instances to this component. Transform is given in local space of this component unless bWorldSpace is set.
```

<a id="sym-1286598"></a>

## UInstancedStaticMeshComponent::AddInstanceWorldSpace

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 280 · function

```
int32 UInstancedStaticMeshComponent::AddInstanceWorldSpace(const FTransform & WorldTransform)
```

Возвращает результат AddInstance с аргументами WorldTransform, /*bWorldSpace*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает AddInstance(WorldTransform, /*bWorldSpace*/true)
```

<a id="sym-1286599"></a>

## UInstancedStaticMeshComponent::GetNumInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 285 · function

```
int32 UInstancedStaticMeshComponent::GetNumInstances() const
```

Возвращает результат PerInstanceSMData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает PerInstanceSMData.Num()
```

<a id="sym-1286600"></a>

## UInstancedStaticMeshComponent::AddInstancesById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 294 · prototype

```
TArray<FPrimitiveInstanceId> UInstancedStaticMeshComponent::AddInstancesById(const TArrayView<const FTransform> & InstanceTransforms,bool bWorldSpace=false,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329689)

<a id="sym-1286601"></a>

## UInstancedStaticMeshComponent::AddInstanceById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 295 · prototype

```
FPrimitiveInstanceId UInstancedStaticMeshComponent::AddInstanceById(const FTransform & InstanceTransforms,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329691)

<a id="sym-1286602"></a>

## UInstancedStaticMeshComponent::SetCustomDataById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 298 · prototype

```
void UInstancedStaticMeshComponent::SetCustomDataById(const TArrayView<const FPrimitiveInstanceId> & InstanceIds,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329692)

<a id="sym-1286603"></a>

## UInstancedStaticMeshComponent::SetCustomDataById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 299 · function

```
void UInstancedStaticMeshComponent::SetCustomDataById(FPrimitiveInstanceId InstanceId,TArrayView<const float> CustomDataFloats)
```

AST · строки 299–299

```
299 Вызывает SetCustomDataById(MakeArrayView(&InstanceId, 1), CustomDataFloats)
```

<a id="sym-1286604"></a>

## UInstancedStaticMeshComponent::SetCustomDataValueById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 300 · prototype

```
void UInstancedStaticMeshComponent::SetCustomDataValueById(FPrimitiveInstanceId InstanceId,int32 CustomDataIndex,float CustomDataValue)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329693)

<a id="sym-1286605"></a>

## UInstancedStaticMeshComponent::RemoveInstancesById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 304 · prototype

```
void UInstancedStaticMeshComponent::RemoveInstancesById(const TArrayView<const FPrimitiveInstanceId> & InstanceIds,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329694)

<a id="sym-1286606"></a>

## UInstancedStaticMeshComponent::RemoveInstanceById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 305 · function

```
void UInstancedStaticMeshComponent::RemoveInstanceById(FPrimitiveInstanceId InstanceId)
```

AST · строки 305–305

```
305 Вызывает RemoveInstancesById(MakeArrayView(&InstanceId, 1))
```

<a id="sym-1286607"></a>

## UInstancedStaticMeshComponent::UpdateInstanceTransformById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 308 · prototype

```
void UInstancedStaticMeshComponent::UpdateInstanceTransformById(FPrimitiveInstanceId InstanceId,const FTransform & NewInstanceTransform,bool bWorldSpace=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329695)

<a id="sym-1286608"></a>

## UInstancedStaticMeshComponent::SetPreviousTransformById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 311 · prototype

```
void UInstancedStaticMeshComponent::SetPreviousTransformById(FPrimitiveInstanceId InstanceId,const FTransform & NewPrevInstanceTransform,bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329696)

<a id="sym-1286609"></a>

## UInstancedStaticMeshComponent::IsValidId

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 314 · prototype

```
bool UInstancedStaticMeshComponent::IsValidId(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329697)

<a id="sym-1286610"></a>

## UInstancedStaticMeshComponent::GetInstanceIndexForId

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 317 · function

```
int32 UInstancedStaticMeshComponent::GetInstanceIndexForId(FPrimitiveInstanceId InstanceId) const
```

Возвращает результат PrimitiveInstanceDataManager.IdToIndex с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает PrimitiveInstanceDataManager.IdToIndex(InstanceId)
```

<a id="sym-1286611"></a>

## UInstancedStaticMeshComponent::SetHasPerInstancePrevTransforms

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 319 · prototype

```
void UInstancedStaticMeshComponent::SetHasPerInstancePrevTransforms(bool bInHasPreviousTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329698)

<a id="sym-1286612"></a>

## UInstancedStaticMeshComponent::SetCustomDataValue

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 323 · prototype

```
bool UInstancedStaticMeshComponent::SetCustomDataValue(int32 InstanceIndex,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329700)

Комментарий исходника

```
Update custom data for specific instance
```

<a id="sym-1286613"></a>

## UInstancedStaticMeshComponent::SetNumCustomDataFloats

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 327 · prototype

```
void UInstancedStaticMeshComponent::SetNumCustomDataFloats(int32 InNumCustomDataFloats)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329703)

Комментарий исходника

```
Update number of custom data entries per instance. This applies to all instances and will reallocate the full custom data buffer and reset all values to 0
```

<a id="sym-1286614"></a>

## UInstancedStaticMeshComponent::SetCustomData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 330 · prototype

```
bool UInstancedStaticMeshComponent::SetCustomData(int32 InstanceIndex,TArrayView<const float> CustomDataFloats,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329701)

Комментарий исходника

```
Per Instance Custom Data
```

<a id="sym-1286615"></a>

## UInstancedStaticMeshComponent::SetCustomData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 331 · prototype

```
bool UInstancedStaticMeshComponent::SetCustomData(int32 InstanceIndexStart,int32 InstanceIndexEnd,TConstArrayView<float> CustomDataFloats,bool bMarkRenderStateDirty=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329702)

<a id="sym-1286616"></a>

## UInstancedStaticMeshComponent::PreAllocateInstancesMemory

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 334 · prototype

```
void UInstancedStaticMeshComponent::PreAllocateInstancesMemory(int32 AddedInstanceCount)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329684)

Комментарий исходника

```
Preallocated memory to include the new added instances count, to prevent reallloc during the add operation.
```

<a id="sym-1286617"></a>

## UInstancedStaticMeshComponent::GetInstanceTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 338 · prototype

```
bool UInstancedStaticMeshComponent::GetInstanceTransform(int32 InstanceIndex,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329710)

Комментарий исходника

```
Get the transform for the instance specified. Instance is returned in local space of this component unless bWorldSpace is set.  Returns True on success.
```

<a id="sym-1286618"></a>

## UInstancedStaticMeshComponent::GetLODDistanceScale

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 342 · function

```
float UInstancedStaticMeshComponent::GetLODDistanceScale() const
```

AST · строки 342–342

```
342 Возвращает InstanceLODDistanceScale
```

<a id="sym-1286619"></a>

## UInstancedStaticMeshComponent::SetLODDistanceScale

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 346 · prototype

```
void UInstancedStaticMeshComponent::SetLODDistanceScale(float InLODDistanceScale)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329773)

Комментарий исходника

```
Sets the LOD scale.
```

<a id="sym-1286620"></a>

## UInstancedStaticMeshComponent::GetInstancePrevTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 350 · prototype

```
bool UInstancedStaticMeshComponent::GetInstancePrevTransform(int32 InstanceIndex,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329711)

Комментарий исходника

```
Get the prev transform for the instance specified. Only works if PerInstancePrevTransform has been setup and updated through BatchUpdateInstancesTransforms
```

<a id="sym-1286621"></a>

## UInstancedStaticMeshComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 352 · prototype

```
void UInstancedStaticMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329712)

<a id="sym-1286622"></a>

## UInstancedStaticMeshComponent::UpdateComponentTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 353 · prototype

```
void UInstancedStaticMeshComponent::UpdateComponentTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329713)

<a id="sym-1286623"></a>

## UInstancedStaticMeshComponent::GetTextureStreamingTransformScale

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 356 · prototype

```
float UInstancedStaticMeshComponent::GetTextureStreamingTransformScale() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329726)

Комментарий исходника

```
Get the scale comming form the component, when computing StreamingTexture data. Used to support instanced meshes.
```

<a id="sym-1286624"></a>

## UInstancedStaticMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 358 · prototype

```
bool UInstancedStaticMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329727)

Комментарий исходника

```
Get material, UV density and bounds for a given material index.
```

<a id="sym-1286625"></a>

## UInstancedStaticMeshComponent::BuildTextureStreamingDataImpl

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 360 · prototype

```
bool UInstancedStaticMeshComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329728)

Комментарий исходника

```
Build the data to compute accuracte StreaminTexture data.
```

<a id="sym-1286626"></a>

## UInstancedStaticMeshComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 362 · prototype

```
void UInstancedStaticMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329729)

Комментарий исходника

```
Get the StreaminTexture data.
```

<a id="sym-1286627"></a>

## UInstancedStaticMeshComponent::UpdateInstanceTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 375 · prototype

```
bool UInstancedStaticMeshComponent::UpdateInstanceTransform(int32 InstanceIndex,const FTransform & NewInstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329716)

Комментарий исходника

```
Update the transform for the instance specified.

@param InstanceIndex			The index of the instance to update
@param NewInstanceTransform	The new transform
@param bWorldSpace			If true, the new transform is interpreted as a World Space transform, otherwise it is interpreted as Local Space
@param bMarkRenderStateDirty	If true, the change should be visible immediately. If you are updating many instances you should only set this to true for the last instance.
@param bTeleport				Whether or not the instance's physics should be moved normally, or teleported (moved instantly, ignoring velocity).
@return						True on success.
```

<a id="sym-1286628"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 388 · prototype

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329718)

Комментарий исходника

```
Update the transform for an array of instances.

@param StartInstanceIndex		The starting index of the instances to update
@param NewInstancesTransforms	The new transforms
@param bWorldSpace			If true, the new transforms are interpreted as a World Space transform, otherwise it is interpreted as Local Space
@param bMarkRenderStateDirty	If true, the change should be visible immediately. If you are updating many instances you should only set this to true for the last instance.
@param bTeleport				Whether or not the instances physics should be moved normally, or teleported (moved instantly, ignoring velocity).
@return						True on success.
```

<a id="sym-1286629"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 391 · prototype

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329719)

Комментарий исходника

```
this is array view version of the UFUNCTION, blueprints do not support ArrayViews at the time of adding this one
```

<a id="sym-1286630"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 397 · prototype

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,const TArray<FTransform> & NewInstancesPrevTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329717)

Комментарий исходника

```
Update the transform for an array of instances. Overloaded version which takes an array of NewPreviousFrameTransforms.
```

<a id="sym-1286631"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 411 · prototype

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransform(int32 StartInstanceIndex,int32 NumInstances,const FTransform & NewInstancesTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329721)

Комментарий исходника

```
Update the transform for a number of instances.

@param StartInstanceIndex		The starting index of the instances to update
@param NumInstances			The number of instances to update
@param NewInstancesTransform	The new transform
@param bWorldSpace			If true, the new transform is interpreted as a World Space transform, otherwise it is interpreted as Local Space
@param bMarkRenderStateDirty	If true, the change should be visible immediately. If you are updating many instances you should only set this to true for the last instance.
@param bTeleport				Whether or not the instances physics should be moved normally, or teleported (moved instantly, ignoring velocity).
@return						True on success.
```

<a id="sym-1286632"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 413 · prototype

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesData(int32 StartInstanceIndex,int32 NumInstances,FInstancedStaticMeshInstanceData * StartInstanceData,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329722)

<a id="sym-1286633"></a>

## UInstancedStaticMeshComponent::RemoveInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 417 · prototype

```
bool UInstancedStaticMeshComponent::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329706)

Комментарий исходника

```
Remove the instance specified. Returns True on success.
```

<a id="sym-1286634"></a>

## UInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 421 · prototype

```
bool UInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329707)

Комментарий исходника

```
Remove the instances specified. Returns True on success.
```

<a id="sym-1286635"></a>

## UInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 427 · prototype

```
bool UInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove,bool bInstanceArrayAlreadySortedInReverseOrder)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329708)

Комментарий исходника

```
Remove the instances specified. Returns True on success.
@param InstancesToRemove array of the instance indices to remove ( can be sorted @see bInstanceArrayAlreadySortedInReverseOrder )
@param bInstanceArrayAlreadySortedInReverseOrder true is the array is already sorted in reverse order
```

<a id="sym-1286636"></a>

## UInstancedStaticMeshComponent::ClearInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 431 · prototype

```
void UInstancedStaticMeshComponent::ClearInstances()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329730)

Комментарий исходника

```
Clear all instances being rendered by this component.
```

<a id="sym-1286637"></a>

## UInstancedStaticMeshComponent::GetInstanceCount

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 435 · prototype

```
int32 UInstancedStaticMeshComponent::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329731)

Комментарий исходника

```
Get the number of instances in this component.
```

<a id="sym-1286638"></a>

## UInstancedStaticMeshComponent::IsValidInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 439 · prototype

```
bool UInstancedStaticMeshComponent::IsValidInstance(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329732)

Комментарий исходника

```
Does the given index map to a valid instance in this component?
```

<a id="sym-1286639"></a>

## UInstancedStaticMeshComponent::SetCullDistances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 443 · prototype

```
void UInstancedStaticMeshComponent::SetCullDistances(int32 StartCullDistance,int32 EndCullDistance)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329734)

Комментарий исходника

```
Sets the fading start and culling end distances for this component.
```

<a id="sym-1286640"></a>

## UInstancedStaticMeshComponent::GetCullDistances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 447 · function

```
void UInstancedStaticMeshComponent::GetCullDistances(int32 & OutStartCullDistance,int32 & OutEndCullDistance) const
```

AST · строки 447–447

```
447 Записывает в OutStartCullDistance значение InstanceStartCullDistance
447 Записывает в OutEndCullDistance значение InstanceEndCullDistance
```

<a id="sym-1286641"></a>

## UInstancedStaticMeshComponent::GetInstancesOverlappingSphere

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 451 · prototype

```
TArray<int32> UInstancedStaticMeshComponent::GetInstancesOverlappingSphere(const FVector & Center,float Radius,bool bSphereInWorldSpace=true) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329723)

Комментарий исходника

```
Returns the instances with instance bounds overlapping the specified sphere. The return value is an array of instance indices.
```

<a id="sym-1286642"></a>

## UInstancedStaticMeshComponent::GetInstancesOverlappingBox

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 455 · prototype

```
TArray<int32> UInstancedStaticMeshComponent::GetInstancesOverlappingBox(const FBox & Box,bool bBoxInWorldSpace=true) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329724)

Комментарий исходника

```
Returns the instances with instance bounds overlapping the specified box. The return value is an array of instance indices.
```

<a id="sym-1286643"></a>

## UInstancedStaticMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 457 · prototype

```
bool UInstancedStaticMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329725)

<a id="sym-1286644"></a>

## UInstancedStaticMeshComponent::PostLoad

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 459 · prototype

```
void UInstancedStaticMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329752)

<a id="sym-1286645"></a>

## UInstancedStaticMeshComponent::OnRegister

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 460 · prototype

```
void UInstancedStaticMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329743)

<a id="sym-1286646"></a>

## UInstancedStaticMeshComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 461 · prototype

```
void UInstancedStaticMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329744)

<a id="sym-1286647"></a>

## UInstancedStaticMeshComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 462 · prototype

```
void UInstancedStaticMeshComponent::OnActorEnableCollisionChanged()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329745)

<a id="sym-1286648"></a>

## UInstancedStaticMeshComponent::SetRemoveSwap

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 465 · function

```
void UInstancedStaticMeshComponent::SetRemoveSwap()
```

Выполняет присваивание bSupportRemoveAtSwap из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в bSupportRemoveAtSwap значение true
```

<a id="sym-1286649"></a>

## UInstancedStaticMeshComponent::SupportsRemoveSwap

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 467 · prototype

```
bool UInstancedStaticMeshComponent::SupportsRemoveSwap() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329704)

Комментарий исходника

```
Returns true if RemoveAtSwap is enabled. Derived classes may always return true regardless of whether SetRemoveSwapEnabled() was called.
```

<a id="sym-1286650"></a>

## UInstancedStaticMeshComponent::ForEachInstanceMatrix

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 470 · prototype

```
void UInstancedStaticMeshComponent::ForEachInstanceMatrix(TFunctionRef<void (const FMatrix &)> Func) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329733)

Комментарий исходника

```
Iterates on instance transform (FMatrix)
```

<a id="sym-1286651"></a>

## UInstancedStaticMeshComponent::SetUseConservativeBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 477 · function

```
void UInstancedStaticMeshComponent::SetUseConservativeBounds(bool bValue)
```

AST · строки 477–477

```
477 Записывает в bUseConservativeBounds значение bValue
477 Вызывает CachedConservativeInstanceBounds.Init()
```

<a id="sym-1286652"></a>

## UInstancedStaticMeshComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 480 · prototype

```
bool UInstancedStaticMeshComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329747)

<a id="sym-1286653"></a>

## UInstancedStaticMeshComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 481 · prototype

```
bool UInstancedStaticMeshComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329748)

<a id="sym-1286654"></a>

## UInstancedStaticMeshComponent::IsInstanceTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 483 · prototype

```
bool UInstancedStaticMeshComponent::IsInstanceTouchingSelectionBox(int32 InstanceIndex,const FBox & InBox,const bool bMustEncompassEntireInstance) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329749)

<a id="sym-1286655"></a>

## UInstancedStaticMeshComponent::IsInstanceTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 484 · prototype

```
bool UInstancedStaticMeshComponent::IsInstanceTouchingSelectionFrustum(int32 InstanceIndex,const FConvexVolume & InFrustum,const bool bMustEncompassEntireInstance) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329750)

<a id="sym-1286656"></a>

## UInstancedStaticMeshComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 486 · prototype

```
bool UInstancedStaticMeshComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329746)

<a id="sym-1286657"></a>

## UInstancedStaticMeshComponent::ComputeHLODHash

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 488 · prototype

```
void UInstancedStaticMeshComponent::ComputeHLODHash(class FHLODHashBuilder & HashBuilder) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329634)

<a id="sym-1286658"></a>

## UInstancedStaticMeshComponent::MakeInstanceDataFlags

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 492 · prototype

```
FInstanceDataFlags UInstancedStaticMeshComponent::MakeInstanceDataFlags(bool bAnyMaterialHasPerInstanceRandom,bool bAnyMaterialHasPerInstanceCustomData) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329751)

Комментарий исходника

```
Helper function to construct a base-set of instance data flags that in
```

<a id="sym-1286659"></a>

## UInstancedStaticMeshComponent::GetInstanceBodies

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 522 · prototype

```
const TArray<FBodyInstance * > & UInstancedStaticMeshComponent::GetInstanceBodies() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329636)

Комментарий исходника

```
Returns the per-instance physics bodies array.
```

<a id="sym-1286660"></a>

## UInstancedStaticMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 528 · prototype

```
TStructOnScope<FActorComponentInstanceData> UInstancedStaticMeshComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329629)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1286661"></a>

## UInstancedStaticMeshComponent::GetComponentChildElements

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 529 · prototype

```
void UInstancedStaticMeshComponent::GetComponentChildElements(TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329630)

<a id="sym-1286662"></a>

## UInstancedStaticMeshComponent::IsHLODRelevant

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 530 · prototype

```
bool UInstancedStaticMeshComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329633)

<a id="sym-1286663"></a>

## UInstancedStaticMeshComponent::SendRenderInstanceData_Concurrent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 531 · prototype

```
void UInstancedStaticMeshComponent::SendRenderInstanceData_Concurrent()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329635)

<a id="sym-1286664"></a>

## UInstancedStaticMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 535 · prototype

```
FPrimitiveSceneProxy * UInstancedStaticMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329639)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1286665"></a>

## UInstancedStaticMeshComponent::GetRenderMatrix

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 536 · prototype

```
FMatrix UInstancedStaticMeshComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329640)

<a id="sym-1286666"></a>

## UInstancedStaticMeshComponent::GetBodyInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 537 · prototype

```
FBodyInstance * UInstancedStaticMeshComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329637)

<a id="sym-1286667"></a>

## UInstancedStaticMeshComponent::RecreateInstanceBody

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 538 · prototype

```
void UInstancedStaticMeshComponent::RecreateInstanceBody(int32 InstanceBodyIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329714)

<a id="sym-1286668"></a>

## UInstancedStaticMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 540 · prototype

```
void UInstancedStaticMeshComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329652)

<a id="sym-1286669"></a>

## UInstancedStaticMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 541 · prototype

```
void UInstancedStaticMeshComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329653)

<a id="sym-1286670"></a>

## UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 543 · prototype

```
void UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329655)

<a id="sym-1286671"></a>

## UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 545 · prototype

```
void UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329656)

<a id="sym-1286672"></a>

## UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 546 · prototype

```
bool UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329657)

<a id="sym-1286673"></a>

## UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 547 · prototype

```
void UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329654)

<a id="sym-1286674"></a>

## UInstancedStaticMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 550 · prototype

```
bool UInstancedStaticMeshComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329660)

<a id="sym-1286675"></a>

## UInstancedStaticMeshComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 552 · prototype

```
FBoxSphereBounds UInstancedStaticMeshComponent::CalcBounds(const FTransform & BoundTransform) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329663)

<a id="sym-1286676"></a>

## UInstancedStaticMeshComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 553 · prototype

```
void UInstancedStaticMeshComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329668)

<a id="sym-1286677"></a>

## UInstancedStaticMeshComponent::SupportsStaticLighting

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 555 · function

```
bool UInstancedStaticMeshComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–555

```
555 Возвращает true
```

<a id="sym-1286678"></a>

## UInstancedStaticMeshComponent::GetStaticLightingInfo

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 557 · prototype

```
void UInstancedStaticMeshComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329669)

<a id="sym-1286679"></a>

## UInstancedStaticMeshComponent::GetStreamingBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 558 · prototype

```
FBox UInstancedStaticMeshComponent::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329672)

<a id="sym-1286680"></a>

## UInstancedStaticMeshComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 560 · prototype

```
void UInstancedStaticMeshComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329674)

<a id="sym-1286681"></a>

## UInstancedStaticMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 562 · prototype

```
bool UInstancedStaticMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329759)

<a id="sym-1286682"></a>

## UInstancedStaticMeshComponent::LineTraceComponent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 564 · prototype

```
bool UInstancedStaticMeshComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329760)

<a id="sym-1286683"></a>

## UInstancedStaticMeshComponent::SweepComponent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 565 · prototype

```
bool UInstancedStaticMeshComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapRotation,const FCollisionShape & CollisionShape,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329761)

<a id="sym-1286684"></a>

## UInstancedStaticMeshComponent::OverlapComponent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 566 · prototype

```
bool UInstancedStaticMeshComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329762)

<a id="sym-1286685"></a>

## UInstancedStaticMeshComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 568 · prototype

```
bool UInstancedStaticMeshComponent::ComponentOverlapComponentImpl(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329763)

<a id="sym-1286686"></a>

## UInstancedStaticMeshComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 569 · prototype

```
bool UInstancedStaticMeshComponent::ComponentOverlapMultiImpl(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329764)

<a id="sym-1286687"></a>

## UInstancedStaticMeshComponent::GetPhysicsObjectById

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 574 · prototype

```
Chaos::FPhysicsObject * UInstancedStaticMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329658)

<a id="sym-1286688"></a>

## UInstancedStaticMeshComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 575 · prototype

```
TArray<Chaos::FPhysicsObject * > UInstancedStaticMeshComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329659)

<a id="sym-1286689"></a>

## UInstancedStaticMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 580 · prototype

```
FPrimitiveSceneProxy * UInstancedStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329638)

<a id="sym-1286690"></a>

## UInstancedStaticMeshComponent::GetNavigationData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 585 · prototype

```
void UInstancedStaticMeshComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329765)

<a id="sym-1286691"></a>

## UInstancedStaticMeshComponent::GetNavigationBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 586 · prototype

```
FBox UInstancedStaticMeshComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329766)

<a id="sym-1286692"></a>

## UInstancedStaticMeshComponent::IsNavigationRelevant

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 587 · prototype

```
bool UInstancedStaticMeshComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329767)

<a id="sym-1286693"></a>

## UInstancedStaticMeshComponent::ShouldSkipDirtyAreaOnAddOrRemove

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 588 · prototype

```
bool UInstancedStaticMeshComponent::ShouldSkipDirtyAreaOnAddOrRemove() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329768)

<a id="sym-1286694"></a>

## UInstancedStaticMeshComponent::Serialize

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 592 · prototype

```
void UInstancedStaticMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329682)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1286695"></a>

## UInstancedStaticMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 593 · prototype

```
void UInstancedStaticMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329771)

<a id="sym-1286696"></a>

## UInstancedStaticMeshComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 594 · prototype

```
void UInstancedStaticMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329772)

<a id="sym-1286697"></a>

## UInstancedStaticMeshComponent::PreSave

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 595 · prototype

```
void UInstancedStaticMeshComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329681)

<a id="sym-1286698"></a>

## UInstancedStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 597 · prototype

```
void UInstancedStaticMeshComponent::PostStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329774)

<a id="sym-1286699"></a>

## UInstancedStaticMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 598 · prototype

```
void UInstancedStaticMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329775)

<a id="sym-1286700"></a>

## UInstancedStaticMeshComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 599 · prototype

```
void UInstancedStaticMeshComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329776)

<a id="sym-1286701"></a>

## UInstancedStaticMeshComponent::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 603 · prototype

```
void UInstancedStaticMeshComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329777)

Комментарий исходника

```
See: UObject::BeginCacheForCookedPlatformData
```

<a id="sym-1286702"></a>

## UInstancedStaticMeshComponent::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 608 · prototype

```
bool UInstancedStaticMeshComponent::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329778)

Комментарий исходника

```
See: UObject::IsCachedCookedPlatformDataLoaded
```

<a id="sym-1286703"></a>

## UInstancedStaticMeshComponent::GetTranslatedInstanceSpaceOrigin

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 618 · function

```
FVector UInstancedStaticMeshComponent::GetTranslatedInstanceSpaceOrigin() const
```

Возвращает результат FVector::Zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–618

```
618 Возвращает FVector::Zero()
```

<a id="sym-1286704"></a>

## UInstancedStaticMeshComponent::PreApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 621 · prototype

```
void UInstancedStaticMeshComponent::PreApplyComponentInstanceData(struct FInstancedStaticMeshComponentInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329631)

Комментарий исходника

```
Handle changes that must happen before the proxy is recreated.
```

<a id="sym-1286705"></a>

## UInstancedStaticMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 624 · prototype

```
void UInstancedStaticMeshComponent::ApplyComponentInstanceData(struct FInstancedStaticMeshComponentInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329632)

Комментарий исходника

```
Applies the cached component instance data to a newly blueprint constructed component.
```

<a id="sym-1286706"></a>

## UInstancedStaticMeshComponent::IsInstanceSelected

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 627 · prototype

```
bool UInstancedStaticMeshComponent::IsInstanceSelected(int32 InInstanceIndex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329779)

Комментарий исходника

```
Check to see if an instance is selected.
```

<a id="sym-1286707"></a>

## UInstancedStaticMeshComponent::SelectInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 630 · prototype

```
void UInstancedStaticMeshComponent::SelectInstance(bool bInSelected,int32 InInstanceIndex,int32 InInstanceCount=1)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329780)

Комментарий исходника

```
Select/deselect an instance or group of instances.
```

<a id="sym-1286708"></a>

## UInstancedStaticMeshComponent::ClearInstanceSelection

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 633 · prototype

```
void UInstancedStaticMeshComponent::ClearInstanceSelection()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329781)

Комментарий исходника

```
Deselect all instances.
```

<a id="sym-1286709"></a>

## UInstancedStaticMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 636 · prototype

```
void UInstancedStaticMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329753)

Комментарий исходника

```
Precache all PSOs which can be used by the component
```

<a id="sym-1286710"></a>

## UInstancedStaticMeshComponent::GetNumRenderInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 639 · function

```
int32 UInstancedStaticMeshComponent::GetNumRenderInstances() const
```

Возвращает результат PerInstanceSMData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–639

```
639 Возвращает PerInstanceSMData.Num()
```

<a id="sym-1286711"></a>

## UInstancedStaticMeshComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 641 · prototype

```
void UInstancedStaticMeshComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329673)

<a id="sym-1286712"></a>

## UInstancedStaticMeshComponent::GetInstancesMinMaxScale

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 643 · prototype

```
void UInstancedStaticMeshComponent::GetInstancesMinMaxScale(FVector & MinScale,FVector & MaxScale) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329742)

<a id="sym-1286713"></a>

## UInstancedStaticMeshComponent::OnPostPopulatePerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 647 · function

```
void UInstancedStaticMeshComponent::OnPostPopulatePerInstanceData()
```

Передаёт управление OnPostLoadPerInstanceData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 647–647

```
647 Вызывает OnPostLoadPerInstanceData()
```

<a id="sym-1286714"></a>

## UInstancedStaticMeshComponent::PartialNavigationUpdate

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 650 · prototype

```
void UInstancedStaticMeshComponent::PartialNavigationUpdate(int32 InstanceIdx)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329757)

Комментарий исходника

```
Request to navigation system to update only part of navmesh occupied by specified instance.
```

<a id="sym-1286715"></a>

## UInstancedStaticMeshComponent::PartialNavigationUpdates

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 653 · prototype

```
void UInstancedStaticMeshComponent::PartialNavigationUpdates(TConstArrayView<FTransform> InstanceTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329758)

Комментарий исходника

```
Request to navigation system to update only part of navmesh occupied specified instances transforms.
```

<a id="sym-1286716"></a>

## UInstancedStaticMeshComponent::GetOrCreateInstanceDataSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 655 · prototype

```
TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedStaticMeshComponent::GetOrCreateInstanceDataSceneProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329735)

<a id="sym-1286717"></a>

## UInstancedStaticMeshComponent::GetInstanceDataSceneProxy

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 656 · prototype

```
const TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> & UInstancedStaticMeshComponent::GetInstanceDataSceneProxy() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329736)

<a id="sym-1286718"></a>

## UInstancedStaticMeshComponent::SetBakedLightingDataChanged

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 661 · prototype

```
void UInstancedStaticMeshComponent::SetBakedLightingDataChanged(int32 InInstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329737)

Комментарий исходника

```
Mark the "shadowmap" or lightmap uv as modified for the instance since this is stored in external data.
```

<a id="sym-1286719"></a>

## UInstancedStaticMeshComponent::SetBakedLightingDataChangedAll

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 666 · prototype

```
void UInstancedStaticMeshComponent::SetBakedLightingDataChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329738)

Комментарий исходника

```
Mark the "shadowmap" or lightmap uv as modified for all the instances since this is stored in external data.
```

<a id="sym-1286720"></a>

## UInstancedStaticMeshComponent::InvalidateInstanceDataTracking

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 673 · prototype

```
void UInstancedStaticMeshComponent::InvalidateInstanceDataTracking()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329739)

Комментарий исходника

```
Clears all the updated instance tracking data AND instance ID association, also forcing a full update of the instance data the next time it is flushed.	 
NOTE: Destroying the instance updated tracking means the renderer has to treat the instances as completely new, preventing e.g., velocity tracking and caching from working reliably.
This function is only intended to be used when some outside entity has modified the instance data, this is not recommended and access to the public data will be removed in a future release.
```

<a id="sym-1286721"></a>

## UInstancedStaticMeshComponent::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 676 · function

```
FPrimitiveMaterialPropertyDescriptor UInstancedStaticMeshComponent::GetUsedMaterialPropertyDesc(EShaderPlatform ShaderPlatform) const
```

Возвращает результат UPrimitiveComponent::GetUsedMaterialPropertyDesc с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает UPrimitiveComponent::GetUsedMaterialPropertyDesc(ShaderPlatform)
```

<a id="sym-1286722"></a>

## UInstancedStaticMeshComponent::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 683 · function

```
FPrimitiveMaterialPropertyDescriptor UInstancedStaticMeshComponent::GetUsedMaterialPropertyDesc(ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 683–686

```
685 Возвращает GetUsedMaterialPropertyDesc(GetFeatureLevelShaderPlatform(FeatureLevel))
```

<a id="sym-1286723"></a>

## UInstancedStaticMeshComponent::ApplyInheritedPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 689 · prototype

```
void UInstancedStaticMeshComponent::ApplyInheritedPerInstanceData(const UInstancedStaticMeshComponent * InArchetype)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329678)

<a id="sym-1286724"></a>

## UInstancedStaticMeshComponent::ShouldInheritPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 690 · prototype

```
bool UInstancedStaticMeshComponent::ShouldInheritPerInstanceData(const UInstancedStaticMeshComponent * InArchetype) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329680)

<a id="sym-1286725"></a>

## UInstancedStaticMeshComponent::ShouldInheritPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 691 · prototype

```
bool UInstancedStaticMeshComponent::ShouldInheritPerInstanceData() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329679)

<a id="sym-1286726"></a>

## UInstancedStaticMeshComponent::PartialNavigateUpdateForCurrentInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 693 · prototype

```
void UInstancedStaticMeshComponent::PartialNavigateUpdateForCurrentInstances()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329756)

<a id="sym-1286727"></a>

## UInstancedStaticMeshComponent::SetupNewInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 696 · prototype

```
void UInstancedStaticMeshComponent::SetupNewInstanceData(FInstancedStaticMeshInstanceData & InOutNewInstanceData,int32 InInstanceIndex,const FTransform & InInstanceTransform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329740)

Комментарий исходника

```
Sets up new instance data to sensible defaults, creates physics counterparts if possible.
```

<a id="sym-1286728"></a>

## UInstancedStaticMeshComponent::UpdateInstanceBodyTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 699 · prototype

```
void UInstancedStaticMeshComponent::UpdateInstanceBodyTransform(int32 InstanceIndex,const FTransform & WorldSpaceInstanceTransform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329715)

Комментарий исходника

```
Update instance body with a new transform
```

<a id="sym-1286729"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 702 · prototype

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329720)

Комментарий исходника

```
hidden Implementation of BatchUpdateInstancesTransforms - it is shared by the TArray and TArrayView version of public API
```

<a id="sym-1286730"></a>

## UInstancedStaticMeshComponent::InvalidateCachedBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 715 · prototype

```
void UInstancedStaticMeshComponent::InvalidateCachedBounds()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329662)

<a id="sym-1286731"></a>

## UInstancedStaticMeshComponent::CalcAndCacheNavigationBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 718 · prototype

```
void UInstancedStaticMeshComponent::CalcAndCacheNavigationBounds()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329664)

<a id="sym-1286732"></a>

## UInstancedStaticMeshComponent::CreateAllInstanceBodies

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 721 · prototype

```
void UInstancedStaticMeshComponent::CreateAllInstanceBodies()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329650)

Комментарий исходника

```
Creates body instances for all instances owned by this component.
```

<a id="sym-1286733"></a>

## UInstancedStaticMeshComponent::ClearAllInstanceBodies

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 724 · prototype

```
void UInstancedStaticMeshComponent::ClearAllInstanceBodies()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329651)

Комментарий исходника

```
Terminate all body instances owned by this component.
```

<a id="sym-1286734"></a>

## UInstancedStaticMeshComponent::FullNavigationUpdate

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 727 · prototype

```
void UInstancedStaticMeshComponent::FullNavigationUpdate()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329755)

Комментарий исходника

```
Request to navigation system to update for the bounds of the ISM.
```

<a id="sym-1286735"></a>

## UInstancedStaticMeshComponent::CalcBoundsImpl

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 739 · prototype

```
FBoxSphereBounds UInstancedStaticMeshComponent::CalcBoundsImpl(const FTransform & BoundTransform,bool bForNavigation) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329666)

<a id="sym-1286736"></a>

## UInstancedStaticMeshComponent::CalcBoundsImpl

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 746 · prototype

```
FBoxSphereBounds UInstancedStaticMeshComponent::CalcBoundsImpl(const FTransform & BoundTransform,const FBox & InstanceBounds) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329667)

Комментарий исходника

```
Calculates bounds from all instances.
@param BoundTransform The bounds transform
@param InstanceBounds The instance bounds
```

<a id="sym-1286737"></a>

## UInstancedStaticMeshComponent::SupportsPartialNavigationUpdate

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 749 · function

```
bool UInstancedStaticMeshComponent::SupportsPartialNavigationUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 749–749

```
749 Возвращает true
```

<a id="sym-1286738"></a>

## UInstancedStaticMeshComponent::AddInstanceInternal

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 752 · prototype

```
int32 UInstancedStaticMeshComponent::AddInstanceInternal(int32 InstanceIndex,FInstancedStaticMeshInstanceData * InNewInstanceData,const FTransform & InstanceTransform,bool bWorldSpace)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329685)

Комментарий исходника

```
Internal version of AddInstance
```

<a id="sym-1286739"></a>

## UInstancedStaticMeshComponent::AddInstancesInternal

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 755 · prototype

```
TArray<int32> UInstancedStaticMeshComponent::AddInstancesInternal(TConstArrayView<FTransform> InstanceTransforms,bool bShouldReturnIndices,bool bWorldSpace,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329687)

Комментарий исходника

```
Internal implementation of AddInstances
```

<a id="sym-1286740"></a>

## UInstancedStaticMeshComponent::RemoveInstanceInternal

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 758 · prototype

```
bool UInstancedStaticMeshComponent::RemoveInstanceInternal(int32 InstanceIndex,bool InstanceAlreadyRemoved,bool bForceRemoveAtSwap=false,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329705)

Комментарий исходника

```
Internal version of RemoveInstance
```

<a id="sym-1286741"></a>

## UInstancedStaticMeshComponent::GetInstanceNavigationBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 765 · prototype

```
FBox UInstancedStaticMeshComponent::GetInstanceNavigationBounds() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329769)

Комментарий исходника

```
Returns the bounds of a single instance in local space. It uses the NavCollision if available,
then the StaticMesh bounds if available or an invalid box otherwise.
@return The bounds of a single instance in local space
```

<a id="sym-1286742"></a>

## UInstancedStaticMeshComponent::GetNavigationPerInstanceTransforms

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 768 · prototype

```
void UInstancedStaticMeshComponent::GetNavigationPerInstanceTransforms(const FBox & AreaBox,TArray<FTransform> & InstanceData) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329770)

Комментарий исходника

```
Handles request from navigation system to gather instance transforms in a specific area box.
```

<a id="sym-1286743"></a>

## UInstancedStaticMeshComponent::InitInstanceBody

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 772 · prototype

```
void UInstancedStaticMeshComponent::InitInstanceBody(int32 InstanceIdx,FBodyInstance * InBodyInstance)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329649)

Комментарий исходника

```
Initializes the body instance for the specified instance of the static mesh.
```

<a id="sym-1286744"></a>

## UInstancedStaticMeshComponent::InitInstanceBody

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 774 · prototype

```
void UInstancedStaticMeshComponent::InitInstanceBody(int32 InstanceIdx,FBodyInstance * InstanceBodyInstance,FBodyInstance * ReferenceBodyInstance,bool bRuntimeBodyInstance,UBodySetup * BodySetup)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329648)

<a id="sym-1286745"></a>

## UInstancedStaticMeshComponent::ApplyLightMapping

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 780 · prototype

```
void UInstancedStaticMeshComponent::ApplyLightMapping(FStaticLightingTextureMapping_InstancedStaticMesh * InMapping,const FStaticLightingBuildContext * LightingContext)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329671)

<a id="sym-1286746"></a>

## UInstancedStaticMeshComponent::CreateHitProxyData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 782 · prototype

```
void UInstancedStaticMeshComponent::CreateHitProxyData(TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329641)

<a id="sym-1286747"></a>

## UInstancedStaticMeshComponent::BuildLegacyRenderData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 785 · prototype

```
void UInstancedStaticMeshComponent::BuildLegacyRenderData(FStaticMeshInstanceData & OutData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329642)

Комментарий исходника

```
Build instance buffer for rendering from current component data. Only used for cook
```

<a id="sym-1286748"></a>

## UInstancedStaticMeshComponent::SerializeRenderData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 787 · prototype

```
void UInstancedStaticMeshComponent::SerializeRenderData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329677)

Комментарий исходника

```
Serialize instance buffer that is used for rendering. Only for cooked content
```

<a id="sym-1286749"></a>

## UInstancedStaticMeshComponent::OnPostLoadPerInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 790 · prototype

```
void UInstancedStaticMeshComponent::OnPostLoadPerInstanceData()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329754)

Комментарий исходника

```
Creates rendering buffer from serialized data, if any
```

<a id="sym-1286750"></a>

## UInstancedStaticMeshComponent::BuildInstanceDataDeltaChangeSetCommon

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 793 · prototype

```
void UInstancedStaticMeshComponent::BuildInstanceDataDeltaChangeSetCommon(FISMInstanceUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329643)

Комментарий исходника

```
Helper to collect the base delta data from the ISM *notably not transforms*
```

<a id="sym-1286751"></a>

## UInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 796 · prototype

```
void UInstancedStaticMeshComponent::BuildComponentInstanceData(ERHIFeatureLevel::Type FeatureLevel,FInstanceUpdateComponentDesc & OutData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329645)

<a id="sym-1286752"></a>

## UInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 797 · prototype

```
void UInstancedStaticMeshComponent::BuildComponentInstanceData(EShaderPlatform InShaderPlatform,FInstanceUpdateComponentDesc & OutData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329646)

<a id="sym-1286753"></a>

## UInstancedStaticMeshComponent::CanEditSMInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 800 · prototype

```
bool UInstancedStaticMeshComponent::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329782)

Комментарий исходника

```
~ ISMInstanceManager interface
```

<a id="sym-1286754"></a>

## UInstancedStaticMeshComponent::CanMoveSMInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 801 · prototype

```
bool UInstancedStaticMeshComponent::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329783)

<a id="sym-1286755"></a>

## UInstancedStaticMeshComponent::GetSMInstanceTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 802 · prototype

```
bool UInstancedStaticMeshComponent::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329784)

<a id="sym-1286756"></a>

## UInstancedStaticMeshComponent::SetSMInstanceTransform

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 803 · prototype

```
bool UInstancedStaticMeshComponent::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329785)

<a id="sym-1286757"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 804 · prototype

```
void UInstancedStaticMeshComponent::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329786)

<a id="sym-1286758"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 805 · prototype

```
void UInstancedStaticMeshComponent::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329787)

<a id="sym-1286759"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 806 · prototype

```
void UInstancedStaticMeshComponent::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329788)

<a id="sym-1286760"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 807 · prototype

```
void UInstancedStaticMeshComponent::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329789)

<a id="sym-1286761"></a>

## UInstancedStaticMeshComponent::DeleteSMInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 808 · prototype

```
bool UInstancedStaticMeshComponent::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329790)

<a id="sym-1286762"></a>

## UInstancedStaticMeshComponent::DuplicateSMInstances

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 809 · prototype

```
bool UInstancedStaticMeshComponent::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329791)

<a id="sym-1286763"></a>

## UInstancedStaticMeshComponent::InitializeInstancingRandomSeed

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 811 · prototype

```
void UInstancedStaticMeshComponent::InitializeInstancingRandomSeed(const bool bAllowRandomSeedValue=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329792)

<a id="sym-1286764"></a>

## UInstancedStaticMeshComponent::GetOrCalcBounds

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 824 · prototype

```
FBoxSphereBounds UInstancedStaticMeshComponent::GetOrCalcBounds(const FTransform & InBoundTransform,EBoundsCacheType InType) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329665)

<a id="sym-1286765"></a>

## HInstancedStaticMeshInstance::DECLARE_HIT_PROXY

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 836 · prototype

```
HInstancedStaticMeshInstance::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1286766"></a>

## HInstancedStaticMeshInstance::HInstancedStaticMeshInstance

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 837 · function

```
HInstancedStaticMeshInstance::HInstancedStaticMeshInstance(UInstancedStaticMeshComponent * InComponent,int32 InInstanceIndex)
```

AST · строки 837–837

```
837 Инициализирует — : HHitProxy(HPP_World), Component(InComponent), InstanceIndex(InInstanceIndex)
837 Пустое тело функции.
```

<a id="sym-1286767"></a>

## HInstancedStaticMeshInstance::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 839 · prototype

```
void HInstancedStaticMeshInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329547)

<a id="sym-1286768"></a>

## HInstancedStaticMeshInstance::GetElementHandle

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 840 · prototype

```
FTypedElementHandle HInstancedStaticMeshInstance::GetElementHandle() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329548)

<a id="sym-1286769"></a>

## HInstancedStaticMeshInstance::GetMouseCursor

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 841 · prototype

```
EMouseCursor::Type HInstancedStaticMeshInstance::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329549)

<a id="sym-1286770"></a>

## FInstancedStaticMeshComponentInstanceData::FInstancedStaticMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 865 · prototype

```
FInstancedStaticMeshComponentInstanceData::FInstancedStaticMeshComponentInstanceData()
```

Явное объявление · строки 865–865

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286771"></a>

## FInstancedStaticMeshComponentInstanceData::FInstancedStaticMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 866 · function

```
FInstancedStaticMeshComponentInstanceData::FInstancedStaticMeshComponentInstanceData(const UInstancedStaticMeshComponent * InComponent)
```

AST · строки 866–869

```
867 Инициализирует — : FSceneComponentInstanceData(InComponent) , StaticMesh(InComponent->GetStaticMesh())
869 Пустое тело функции.
```

<a id="sym-1286772"></a>

## FInstancedStaticMeshComponentInstanceData::~FInstancedStaticMeshComponentInstanceData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 870 · prototype

```
FInstancedStaticMeshComponentInstanceData::~FInstancedStaticMeshComponentInstanceData()
```

Явное объявление · строки 870–870

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286773"></a>

## FInstancedStaticMeshComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 872 · function

```
bool FInstancedStaticMeshComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 872–875

```
874 Возвращает true
```

<a id="sym-1286774"></a>

## FInstancedStaticMeshComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 877 · function

```
void FInstancedStaticMeshComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 877–883

```
880 Вызывает CastChecked<UInstancedStaticMeshComponent>(Component)->PreApplyComponentInstanceData(this)
881 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
882 Вызывает CastChecked<UInstancedStaticMeshComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1286775"></a>

## FInstancedStaticMeshComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/InstancedStaticMeshComponent.h, строка 885 · function

```
void FInstancedStaticMeshComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 885–889

```
887 Вызывает Super::AddReferencedObjects(Collector)
888 Вызывает Collector.AddReferencedObject(StaticMesh)
```

<a id="sym-1286776"></a>

## FInterpControlPoint::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 30 · prototype

```
FInterpControlPoint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286777"></a>

## FInterpControlPoint::FInterpControlPoint

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 40 · function

```
FInterpControlPoint::FInterpControlPoint()
```

AST · строки 40–44

```
42 Записывает в PositionControlPoint значение FVector::ZeroVector
43 Записывает в bPositionIsRelative значение true
```

<a id="sym-1286778"></a>

## FInterpControlPoint::FInterpControlPoint

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 45 · function

```
FInterpControlPoint::FInterpControlPoint(FVector InPosition,bool bIsRelative)
```

AST · строки 45–49

```
47 Записывает в PositionControlPoint значение InPosition
48 Записывает в bPositionIsRelative значение bIsRelative
```

<a id="sym-1286779"></a>

## UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 66 · prototype

```
UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnInterpToReverseDelegate,const FHitResult &,ImpactResult,float,Time)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInterpToReverseDelegate,const FHitResult &,ImpactResult,float,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1286780"></a>

## UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 67 · prototype

```
UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnInterpToStopDelegate,const FHitResult &,ImpactResult,float,Time)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInterpToStopDelegate,const FHitResult &,ImpactResult,float,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1286781"></a>

## UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 68 · prototype

```
UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnInterpToWaitBeginDelegate,const FHitResult &,ImpactResult,float,Time)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInterpToWaitBeginDelegate,const FHitResult &,ImpactResult,float,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1286782"></a>

## UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 69 · prototype

```
UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnInterpToWaitEndDelegate,const FHitResult &,ImpactResult,float,Time)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInterpToWaitEndDelegate,const FHitResult &,ImpactResult,float,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1286783"></a>

## UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 70 · prototype

```
UInterpToMovementComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnInterpToResetDelegate,const FHitResult &,ImpactResult,float,Time)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInterpToResetDelegate,const FHitResult &,ImpactResult,float,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1286784"></a>

## UInterpToMovementComponent::TickComponent

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 126 · prototype

```
void UInterpToMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321072)

Комментарий исходника

```
Begin UActorComponent Interface
```

<a id="sym-1286785"></a>

## UInterpToMovementComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 127 · prototype

```
void UInterpToMovementComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321081)

<a id="sym-1286786"></a>

## UInterpToMovementComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 128 · prototype

```
void UInterpToMovementComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321082)

<a id="sym-1286787"></a>

## UInterpToMovementComponent::StopMovementImmediately

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 132 · prototype

```
void UInterpToMovementComponent::StopMovementImmediately()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321071)

Комментарий исходника

```
Begin UMovementComponent Interface
```

<a id="sym-1286788"></a>

## UInterpToMovementComponent::CheckStillInWorld

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 139 · prototype

```
bool UInterpToMovementComponent::CheckStillInWorld()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321078)

Комментарий исходника

```
This will check to see if the InterpTo is still in the world.  It will check things like
the KillZ, outside world bounds, etc. and handle the situation.
```

<a id="sym-1286789"></a>

## UInterpToMovementComponent::StopSimulating

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 143 · prototype

```
void UInterpToMovementComponent::StopSimulating(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321075)

Комментарий исходника

```
Clears the reference to UpdatedComponent, fires stop event, and stops ticking.
```

<a id="sym-1286790"></a>

## UInterpToMovementComponent::HasStoppedSimulation

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 145 · function

```
bool UInterpToMovementComponent::HasStoppedSimulation()
```

Результат определяет оператор == для левого операнда UpdatedComponent и правого операнда NULL.

AST · строки 145–145

```
145 Возвращает UpdatedComponent == NULL
```

<a id="sym-1286791"></a>

## UInterpToMovementComponent::GetSimulationTimeStep

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 157 · prototype

```
float UInterpToMovementComponent::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321080)

Комментарий исходника

```
Compute remaining time step given remaining time and current iterations.
The last iteration (limited by MaxSimulationIterations) always returns the remaining time, which may violate MaxSimulationTimeStep.

@param RemainingTime		Remaining time in the tick.
@param Iterations		Current iteration of the tick (starting at 1).
@return The remaining time step to use for the next sub-step of iteration.
@see MaxSimulationTimeStep, MaxSimulationIterations
@see ShouldUseSubStepping()
```

<a id="sym-1286792"></a>

## UInterpToMovementComponent::ShouldUseSubStepping

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 165 · prototype

```
bool UInterpToMovementComponent::ShouldUseSubStepping() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321079)

Комментарий исходника

```
Determine whether or not to use substepping in the InterpTo motion update.
If true, GetSimulationTimeStep() will be used to time-slice the update. If false, all remaining time will be used during the tick.
@return Whether or not to use substepping in the InterpTo motion update.
@see GetSimulationTimeStep()
```

<a id="sym-1286793"></a>

## UInterpToMovementComponent::AddControlPointPosition

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 199 · prototype

```
void UInterpToMovementComponent::AddControlPointPosition(FVector Pos,bool bPositionIsRelative=true)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321085)

Комментарий исходника

```
Add a control point that represents a position.
```

<a id="sym-1286794"></a>

## UInterpToMovementComponent::RestartMovement

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 203 · prototype

```
void UInterpToMovementComponent::RestartMovement(float InitialDirection=1.0f)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321088)

Комментарий исходника

```
Reset to start. Sets time to zero and direction to 1.
```

<a id="sym-1286795"></a>

## UInterpToMovementComponent::FinaliseControlPoints

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 207 · prototype

```
void UInterpToMovementComponent::FinaliseControlPoints()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321087)

Комментарий исходника

```
Initialise the control points array. Call after adding control points if they are add after begin play .
```

<a id="sym-1286796"></a>

## UInterpToMovementComponent::ResetControlPoints

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 211 · prototype

```
void UInterpToMovementComponent::ResetControlPoints()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321086)

Комментарий исходника

```
Clear the control points array and set to stopped.
```

<a id="sym-1286797"></a>

## UInterpToMovementComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 215 · prototype

```
void UInterpToMovementComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321089)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1286798"></a>

## UInterpToMovementComponent::HandleHitWall

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 222 · prototype

```
bool UInterpToMovementComponent::HandleHitWall(const FHitResult & Hit,float TimeTick,const FVector & MoveDelta)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321076)

Комментарий исходника

```
@return true if the simulation should stop.
```

<a id="sym-1286799"></a>

## UInterpToMovementComponent::HandleImpact

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 225 · prototype

```
void UInterpToMovementComponent::HandleImpact(const FHitResult & Hit,float TimeSlice=0.f,const FVector & MoveDelta=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321077)

Комментарий исходника

```
Deal with an impact. Change direction, stop etc depending on the current behaviour setting.
```

<a id="sym-1286800"></a>

## UInterpToMovementComponent::ReverseDirection

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 228 · prototype

```
void UInterpToMovementComponent::ReverseDirection(const FHitResult & Hit,float Time,bool InBroadcastEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321084)

Комментарий исходника

```
Reverse direction we are moving
```

<a id="sym-1286801"></a>

## UInterpToMovementComponent::ComputeMoveDelta

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 231 · prototype

```
FVector UInterpToMovementComponent::ComputeMoveDelta(float Time) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321074)

Комментарий исходника

```
Compute the distance for the given time.
```

<a id="sym-1286802"></a>

## UInterpToMovementComponent::UpdateControlPoints

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 255 · prototype

```
void UInterpToMovementComponent::UpdateControlPoints(bool InForceUpdate)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321083)

Комментарий исходника

```
Update the control points. Adjusts the positions of there are any actor control points as well as updating the spline type
```

<a id="sym-1286803"></a>

## UInterpToMovementComponent::CalculateNewTime

Source/Runtime/Engine/Classes/Components/InterpToMovementComponent.h, строка 258 · prototype

```
float UInterpToMovementComponent::CalculateNewTime(float TimeNow,float Delta,FHitResult & HitResult,bool InBroadcastEvent,bool & OutStopped,float & OutTimeRemainder)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321073)

Комментарий исходника

```
Calculate the new current time
```

<a id="sym-1286804"></a>

## FLODMappingData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 15 · prototype

```
FLODMappingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286805"></a>

## FComponentSync::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 38 · prototype

```
FComponentSync::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286806"></a>

## FComponentSync::FComponentSync

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 46 · function

```
FComponentSync::FComponentSync()
```

AST · строки 46–48

```
47 Инициализирует — : SyncOption(ESyncOption::Drive)
48 Пустое тело функции.
```

<a id="sym-1286807"></a>

## FComponentSync::FComponentSync

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 50 · function

```
FComponentSync::FComponentSync(const FName & InName,ESyncOption InSyncOption)
```

AST · строки 50–53

```
51 Инициализирует — : Name (InName) , SyncOption(InSyncOption)
53 Пустое тело функции.
```

<a id="sym-1286808"></a>

## ULODSyncComponent::GetLODSyncDebugText

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 95 · prototype

```
FString ULODSyncComponent::GetLODSyncDebugText() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321102)

Комментарий исходника

```
Returns a string detailing
```

<a id="sym-1286809"></a>

## ULODSyncComponent::OnRegister

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 114 · prototype

```
void ULODSyncComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321092)

Комментарий исходника

```
BEGIN AActorComponent interface
```

<a id="sym-1286810"></a>

## ULODSyncComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 115 · prototype

```
void ULODSyncComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321093)

<a id="sym-1286811"></a>

## ULODSyncComponent::TickComponent

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 116 · prototype

```
void ULODSyncComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321099)

<a id="sym-1286812"></a>

## ULODSyncComponent::RefreshSyncComponents

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 120 · prototype

```
void ULODSyncComponent::RefreshSyncComponents()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321096)

<a id="sym-1286813"></a>

## ULODSyncComponent::UpdateLOD

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 128 · prototype

```
void ULODSyncComponent::UpdateLOD()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321098)

Комментарий исходника

```
Set the LOD of each synced component.

This is called from TickComponent, so there's no need to call it manually. It's exposed here
for testing purposes.
```

<a id="sym-1286814"></a>

## ULODSyncComponent::GetCustomMappingLOD

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 131 · prototype

```
int32 ULODSyncComponent::GetCustomMappingLOD(const FName & ComponentName,int32 CurrentWorkingLOD) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321100)

<a id="sym-1286815"></a>

## ULODSyncComponent::GetSyncMappingLOD

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 132 · prototype

```
int32 ULODSyncComponent::GetSyncMappingLOD(const FName & ComponentName,int32 CurrentSourceLOD) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321101)

<a id="sym-1286816"></a>

## ULODSyncComponent::InitializeSyncComponents

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 133 · prototype

```
void ULODSyncComponent::InitializeSyncComponents()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321095)

<a id="sym-1286817"></a>

## ULODSyncComponent::UninitializeSyncComponents

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 134 · prototype

```
void ULODSyncComponent::UninitializeSyncComponents()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321097)

<a id="sym-1286818"></a>

## ULODSyncComponent::GetComponentSync

Source/Runtime/Engine/Classes/Components/LODSyncComponent.h, строка 135 · prototype

```
const FComponentSync * ULODSyncComponent::GetComponentSync(const FName & InName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321094)

<a id="sym-1286819"></a>

## FStaticShadowDepthMap::FStaticShadowDepthMap

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 38 · function

```
FStaticShadowDepthMap::FStaticShadowDepthMap()
```

AST · строки 38–40

```
38 Инициализирует — : Data(NULL)
40 Пустое тело функции.
```

<a id="sym-1286820"></a>

## FStaticShadowDepthMap::InitRHI

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 44 · prototype

```
void FStaticShadowDepthMap::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321103)

<a id="sym-1286821"></a>

## ULightComponent::SetIntensity

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 286 · prototype

```
void ULightComponent::SetIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321163)

Комментарий исходника

```
Set intensity of the light
```

<a id="sym-1286822"></a>

## ULightComponent::SetIndirectLightingIntensity

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 289 · prototype

```
void ULightComponent::SetIndirectLightingIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321164)

<a id="sym-1286823"></a>

## ULightComponent::SetVolumetricScatteringIntensity

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 292 · prototype

```
void ULightComponent::SetVolumetricScatteringIntensity(float NewIntensity)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321165)

<a id="sym-1286824"></a>

## ULightComponent::SetLightColor

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 296 · prototype

```
void ULightComponent::SetLightColor(FLinearColor NewLightColor,bool bSRGB=true)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321166)

Комментарий исходника

```
Set color of the light
```

<a id="sym-1286825"></a>

## ULightComponent::SetLightFColor

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 300 · prototype

```
void ULightComponent::SetLightFColor(FColor NewLightColor)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321167)

Комментарий исходника

```
Set color of the light
```

<a id="sym-1286826"></a>

## ULightComponent::SetTemperature

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 303 · prototype

```
void ULightComponent::SetTemperature(float NewTemperature)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321168)

<a id="sym-1286827"></a>

## ULightComponent::SetUseTemperature

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 306 · prototype

```
void ULightComponent::SetUseTemperature(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321169)

<a id="sym-1286828"></a>

## ULightComponent::SetLightFunctionMaterial

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 309 · prototype

```
void ULightComponent::SetLightFunctionMaterial(UMaterialInterface * NewLightFunctionMaterial)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321170)

<a id="sym-1286829"></a>

## ULightComponent::SetLightFunctionScale

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 312 · prototype

```
void ULightComponent::SetLightFunctionScale(FVector NewLightFunctionScale)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321172)

<a id="sym-1286830"></a>

## ULightComponent::SetLightFunctionFadeDistance

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 315 · prototype

```
void ULightComponent::SetLightFunctionFadeDistance(float NewLightFunctionFadeDistance)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321173)

<a id="sym-1286831"></a>

## ULightComponent::SetLightFunctionDisabledBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 318 · prototype

```
void ULightComponent::SetLightFunctionDisabledBrightness(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321174)

<a id="sym-1286832"></a>

## ULightComponent::SetAffectTranslucentLighting

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 321 · prototype

```
void ULightComponent::SetAffectTranslucentLighting(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321175)

<a id="sym-1286833"></a>

## ULightComponent::SetTransmission

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 324 · prototype

```
void ULightComponent::SetTransmission(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321176)

<a id="sym-1286834"></a>

## ULightComponent::SetEnableLightShaftBloom

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 327 · prototype

```
void ULightComponent::SetEnableLightShaftBloom(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321177)

<a id="sym-1286835"></a>

## ULightComponent::SetBloomScale

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 330 · prototype

```
void ULightComponent::SetBloomScale(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321178)

<a id="sym-1286836"></a>

## ULightComponent::SetBloomThreshold

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 333 · prototype

```
void ULightComponent::SetBloomThreshold(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321179)

<a id="sym-1286837"></a>

## ULightComponent::SetBloomMaxBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 336 · prototype

```
void ULightComponent::SetBloomMaxBrightness(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321180)

<a id="sym-1286838"></a>

## ULightComponent::SetBloomTint

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 339 · prototype

```
void ULightComponent::SetBloomTint(FColor NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321181)

<a id="sym-1286839"></a>

## ULightComponent::SetIESTexture

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 342 · prototype

```
void ULightComponent::SetIESTexture(UTextureLightProfile * NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321182)

<a id="sym-1286840"></a>

## ULightComponent::SetUseIESBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 345 · prototype

```
void ULightComponent::SetUseIESBrightness(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321183)

<a id="sym-1286841"></a>

## ULightComponent::SetIESBrightnessScale

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 348 · prototype

```
void ULightComponent::SetIESBrightnessScale(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321184)

<a id="sym-1286842"></a>

## ULightComponent::SetShadowBias

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 351 · prototype

```
void ULightComponent::SetShadowBias(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321185)

<a id="sym-1286843"></a>

## ULightComponent::SetShadowSlopeBias

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 354 · prototype

```
void ULightComponent::SetShadowSlopeBias(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321186)

<a id="sym-1286844"></a>

## ULightComponent::SetSpecularScale

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 357 · prototype

```
void ULightComponent::SetSpecularScale(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321187)

<a id="sym-1286845"></a>

## ULightComponent::SetDiffuseScale

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 360 · prototype

```
void ULightComponent::SetDiffuseScale(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321188)

<a id="sym-1286846"></a>

## ULightComponent::SetForceCachedShadowsForMovablePrimitives

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 363 · prototype

```
void ULightComponent::SetForceCachedShadowsForMovablePrimitives(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321189)

<a id="sym-1286847"></a>

## ULightComponent::SetLightingChannels

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 366 · prototype

```
void ULightComponent::SetLightingChannels(bool bChannel0,bool bChannel1,bool bChannel2)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321190)

<a id="sym-1286848"></a>

## ULightComponent::SetUseRayTracedDistanceFieldShadows

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 369 · prototype

```
void ULightComponent::SetUseRayTracedDistanceFieldShadows(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321191)

<a id="sym-1286849"></a>

## ULightComponent::SetMaxDrawDistance

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 372 · prototype

```
void ULightComponent::SetMaxDrawDistance(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321192)

<a id="sym-1286850"></a>

## ULightComponent::SetMaxDistanceFadeRange

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 375 · prototype

```
void ULightComponent::SetMaxDistanceFadeRange(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321193)

<a id="sym-1286851"></a>

## ULightComponent::PushSelectionToProxy

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 384 · prototype

```
void ULightComponent::PushSelectionToProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321209)

Комментарий исходника

```
Pushes new selection state to the render thread light proxy
```

<a id="sym-1286852"></a>

## ULightComponent::AffectsPrimitive

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 400 · prototype

```
bool ULightComponent::AffectsPrimitive(const UPrimitiveComponent * Primitive) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321133)

Комментарий исходника

```
Test whether this light affects the given primitive.  This checks both the primitive and light settings for light relevance
and also calls AffectsBounds.
@param PrimitiveSceneInfo - The primitive to test.
@return True if the light affects the primitive.
```

<a id="sym-1286853"></a>

## ULightComponent::AffectsBounds

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 407 · prototype

```
bool ULightComponent::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321134)

Комментарий исходника

```
Test whether the light affects the given bounding volume.
@param Bounds - The bounding volume to test.
@return True if the light affects the bounding volume
```

<a id="sym-1286854"></a>

## ULightComponent::GetBoundingBox

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 412 · function

```
FBox ULightComponent::GetBoundingBox() const
```

AST · строки 412–412

```
412 Возвращает FBox(FVector(-HALF_WORLD_MAX,-HALF_WORLD_MAX,-HALF_WORLD_MAX),FVector(HALF_WORLD_MAX,HALF_WORLD_MAX,HALF_WORLD_MAX))
```

<a id="sym-1286855"></a>

## ULightComponent::GetBoundingSphere

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 414 · function

```
FSphere ULightComponent::GetBoundingSphere() const
```

Возвращает результат FSphere с аргументами FVector::ZeroVector, WORLD_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–418

```
417 Возвращает FSphere(FVector::ZeroVector, WORLD_MAX)
```

<a id="sym-1286856"></a>

## ULightComponent::GetStreamingBounds

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 421 · function

```
FBox ULightComponent::GetStreamingBounds() const
```

Возвращает результат GetBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает GetBoundingBox()
```

<a id="sym-1286857"></a>

## ULightComponent::GetLightPosition

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 430 · prototype

```
FVector4 ULightComponent::GetLightPosition() const
```

Явное объявление · строки 430–430

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1286858"></a>

## ULightComponent::GetLightType

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 435 · prototype

```
ELightComponentType ULightComponent::GetLightType() const
```

Явное объявление · строки 435–435

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1286859"></a>

## ULightComponent::GetLightmassSettings

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 437 · prototype

```
FLightmassLightSettings ULightComponent::GetLightmassSettings() const
```

Явное объявление · строки 437–437

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1286860"></a>

## ULightComponent::GetUniformPenumbraSize

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 439 · prototype

```
float ULightComponent::GetUniformPenumbraSize() const
```

Явное объявление · строки 439–439

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1286861"></a>

## ULightComponent::GetLightUnits

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 441 · prototype

```
ELightUnits ULightComponent::GetLightUnits() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321162)

<a id="sym-1286862"></a>

## ULightComponent::IsShadowCast

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 448 · prototype

```
bool ULightComponent::IsShadowCast(UPrimitiveComponent * Primitive) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321135)

Комментарий исходника

```
Check whether a given primitive will cast shadows from this light.
@param Primitive - The potential shadow caster.
@return Returns True if a primitive blocks this light.
```

<a id="sym-1286863"></a>

## ULightComponent::IsUsedAsAtmosphereSunLight

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 451 · function

```
bool ULightComponent::IsUsedAsAtmosphereSunLight() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 451–454

```
453 Возвращает false
```

<a id="sym-1286864"></a>

## ULightComponent::GetAtmosphereSunLightIndex

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 455 · function

```
uint8 ULightComponent::GetAtmosphereSunLightIndex() const
```

AST · строки 455–458

```
457 Возвращает 0
```

<a id="sym-1286865"></a>

## ULightComponent::GetAtmosphereSunDiskColorScale

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 459 · function

```
FLinearColor ULightComponent::GetAtmosphereSunDiskColorScale() const
```

AST · строки 459–462

```
461 Возвращает FLinearColor::White
```

<a id="sym-1286866"></a>

## ULightComponent::ComputeLightBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 465 · prototype

```
float ULightComponent::ComputeLightBrightness() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321142)

Комментарий исходника

```
Compute current light brightness based on whether there is a valid IES profile texture attached, and whether IES brightness is enabled
```

<a id="sym-1286867"></a>

## ULightComponent::SetLightBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 468 · prototype

```
void ULightComponent::SetLightBrightness(float InBrightness)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321143)

Комментарий исходника

```
Set the Intensity using the brightness. The unit of brightness depends on the light type.
```

<a id="sym-1286868"></a>

## ULightComponent::Serialize

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 472 · prototype

```
void ULightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321144)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1286869"></a>

## ULightComponent::PostLoad

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 473 · prototype

```
void ULightComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321145)

<a id="sym-1286870"></a>

## ULightComponent::PreSave

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 475 · prototype

```
void ULightComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321147)

<a id="sym-1286871"></a>

## ULightComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 476 · prototype

```
bool ULightComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321148)

<a id="sym-1286872"></a>

## ULightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 477 · prototype

```
void ULightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321149)

<a id="sym-1286873"></a>

## ULightComponent::UpdateLightSpriteTexture

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 478 · prototype

```
void ULightComponent::UpdateLightSpriteTexture()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321150)

<a id="sym-1286874"></a>

## ULightComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 479 · prototype

```
void ULightComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321151)

<a id="sym-1286875"></a>

## ULightComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 481 · prototype

```
void ULightComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321152)

<a id="sym-1286876"></a>

## ULightComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 482 · prototype

```
bool ULightComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321153)

<a id="sym-1286877"></a>

## ULightComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 485 · prototype

```
TStructOnScope<FActorComponentInstanceData> ULightComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321197)

<a id="sym-1286878"></a>

## ULightComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 486 · prototype

```
void ULightComponent::ApplyComponentInstanceData(struct FPrecomputedLightInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321198)

<a id="sym-1286879"></a>

## ULightComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 487 · prototype

```
void ULightComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321199)

<a id="sym-1286880"></a>

## ULightComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 488 · prototype

```
bool ULightComponent::IsPrecomputedLightingValid() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321200)

<a id="sym-1286881"></a>

## ULightComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 491 · prototype

```
int32 ULightComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321201)

Комментарий исходника

```
@return number of material elements in this primitive
```

<a id="sym-1286882"></a>

## ULightComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 494 · prototype

```
UMaterialInterface * ULightComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321207)

Комментарий исходника

```
@return MaterialInterface assigned to the given material index (if any)
```

<a id="sym-1286883"></a>

## ULightComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 497 · prototype

```
void ULightComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321208)

Комментарий исходника

```
Set the MaterialInterface to use for the given element index (if valid)
```

<a id="sym-1286884"></a>

## ULightComponent::ClearLightFunctionMaterial

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 500 · prototype

```
void ULightComponent::ClearLightFunctionMaterial()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321171)

Комментарий исходника

```
Set the light func to null, but remember the current value so it can be restored later
```

<a id="sym-1286885"></a>

## ULightComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 502 · function

```
class:FLightSceneProxy * ULightComponent::CreateSceneProxy() const
```

AST · строки 502–505

```
504 Возвращает NULL
```

<a id="sym-1286886"></a>

## ULightComponent::GetPSOPrecacheComponentData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 508 · function

```
FPSOPrecacheComponentData & ULightComponent::GetPSOPrecacheComponentData()
```

Границы Ctags · строки 508–508

```
508 Возвращает PSOPrecacheComponentData
```

<a id="sym-1286887"></a>

## ULightComponent::CastsStaticShadow

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 510 · prototype

```
bool ULightComponent::CastsStaticShadow() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321136)

<a id="sym-1286888"></a>

## ULightComponent::CastsDynamicShadow

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 511 · prototype

```
bool ULightComponent::CastsDynamicShadow() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321137)

<a id="sym-1286889"></a>

## ULightComponent::TransmitsThroughSurfaces

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 512 · prototype

```
bool ULightComponent::TransmitsThroughSurfaces() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321138)

<a id="sym-1286890"></a>

## ULightComponent::GetContactShadowLengthInWS

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 513 · prototype

```
bool ULightComponent::GetContactShadowLengthInWS() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321139)

<a id="sym-1286891"></a>

## ULightComponent::GetRayEndBias

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 514 · prototype

```
float ULightComponent::GetRayEndBias() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321140)

<a id="sym-1286892"></a>

## ULightComponent::GetStaticShadowDepthMap

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 515 · prototype

```
const FStaticShadowDepthMap * ULightComponent::GetStaticShadowDepthMap() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321141)

<a id="sym-1286893"></a>

## ULightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 517 · function

```
FLightSceneProxyDesc ULightComponent::BuildSceneProxyDesc(const ULightComponent & InLightComponent)
```

AST · строки 517–522

```
519 Объявляет — FLightSceneProxyDesc ProxyDesc;
520 Вызывает BuildSceneProxyDesc(InLightComponent, ProxyDesc)
521 Возвращает ProxyDesc
```

<a id="sym-1286894"></a>

## ULightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 526 · prototype

```
void ULightComponent::BuildSceneProxyDesc(const ULightComponent & InLightComponent,FLightSceneProxyDesc & OutProxyDesc)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321211)

<a id="sym-1286895"></a>

## ULightComponent::OnRegister

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 529 · prototype

```
void ULightComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321154)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1286896"></a>

## ULightComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 530 · prototype

```
void ULightComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321155)

<a id="sym-1286897"></a>

## ULightComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 531 · prototype

```
void ULightComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321156)

<a id="sym-1286898"></a>

## ULightComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 532 · prototype

```
void ULightComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321157)

<a id="sym-1286899"></a>

## ULightComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 533 · prototype

```
void ULightComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321158)

<a id="sym-1286900"></a>

## ULightComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 538 · prototype

```
bool ULightComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321161)

<a id="sym-1286901"></a>

## ULightComponent::UpdateProxy

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 542 · prototype

```
void ULightComponent::UpdateProxy(FUpdateLightProxyCallback && Func)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321160)

<a id="sym-1286902"></a>

## ULightComponent::IsPSOPrecaching

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 547 · function

```
bool ULightComponent::IsPSOPrecaching() const
```

Возвращает результат PSOPrecacheComponentData.IsPSOPrecaching без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает PSOPrecacheComponentData.IsPSOPrecaching()
```

<a id="sym-1286903"></a>

## ULightComponent::CanTraceDistanceFieldShadows

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 554 · prototype

```
bool ULightComponent::CanTraceDistanceFieldShadows() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321146)

<a id="sym-1286904"></a>

## ULightComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 557 · prototype

```
void ULightComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321196)

<a id="sym-1286905"></a>

## ULightComponent::GetDirection

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 560 · prototype

```
FVector ULightComponent::GetDirection() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321194)

Комментарий исходника

```
Script interface to retrieve light direction.
```

<a id="sym-1286906"></a>

## ULightComponent::UpdateColorAndBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 563 · prototype

```
void ULightComponent::UpdateColorAndBrightness()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321195)

Комментарий исходника

```
Script interface to update the color and brightness on the render thread.
```

<a id="sym-1286907"></a>

## ULightComponent::GetLightComponentMapBuildData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 565 · prototype

```
const FLightComponentMapBuildData * ULightComponent::GetLightComponentMapBuildData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321202)

<a id="sym-1286908"></a>

## ULightComponent::InitializeStaticShadowDepthMap

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 567 · prototype

```
void ULightComponent::InitializeStaticShadowDepthMap()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321203)

<a id="sym-1286909"></a>

## ULightComponent::GetColoredLightBrightness

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 569 · prototype

```
FLinearColor ULightComponent::GetColoredLightBrightness() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321205)

<a id="sym-1286910"></a>

## ULightComponent::GetColorTemperature

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 572 · prototype

```
FLinearColor ULightComponent::GetColorTemperature() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321206)

Комментарий исходника

```
Get the color temperature in the working color space.
```

<a id="sym-1286911"></a>

## ULightComponent::ReassignStationaryLightChannels

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 579 · prototype

```
void ULightComponent::ReassignStationaryLightChannels(UWorld * TargetWorld,bool bAssignForLightingBuild,FStaticLightingBuildContext * LightingContext)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321214)

Комментарий исходника

```
Iterates over ALL stationary light components in the target world and assigns their preview shadowmap channel, and updates light icons accordingly.
Also handles assignment after a lighting build, so that the same algorithm is used for previewing and static lighting.
```

<a id="sym-1286912"></a>

## ULightComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 582 · prototype

```
ULightComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateColorAndBrightness,ULightComponent &)
```

Явное объявление · строки 582–582

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateColorAndBrightness,ULightComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1286913"></a>

## FPrecomputedLightInstanceData::FPrecomputedLightInstanceData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 595 · prototype

```
FPrecomputedLightInstanceData::FPrecomputedLightInstanceData()
```

Явное объявление · строки 595–595

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286914"></a>

## FPrecomputedLightInstanceData::FPrecomputedLightInstanceData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 596 · function

```
FPrecomputedLightInstanceData::FPrecomputedLightInstanceData(const ULightComponent * SourceComponent)
```

AST · строки 596–602

```
597 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , Transform(SourceComponent->GetComponentTransform()) , OriginalLightGuid(SourceComponent->OriginalLightGuid) , LightGuid(SourceComponent->LightGuid) , PreviewShadowMapChannel(SourceComponent->PreviewShadowMapChannel)
602 Пустое тело функции.
```

<a id="sym-1286915"></a>

## FPrecomputedLightInstanceData::~FPrecomputedLightInstanceData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 603 · prototype

```
FPrecomputedLightInstanceData::~FPrecomputedLightInstanceData()
```

Явное объявление · строки 603–603

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286916"></a>

## FPrecomputedLightInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 605 · function

```
bool FPrecomputedLightInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 605–608

```
607 Возвращает true
```

<a id="sym-1286917"></a>

## FPrecomputedLightInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/LightComponent.h, строка 610 · function

```
void FPrecomputedLightInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 610–614

```
612 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
613 Вызывает CastChecked<ULightComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1286918"></a>

## ULightComponentBase::SetCastShadows

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 146 · prototype

```
void ULightComponentBase::SetCastShadows(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321104)

Комментарий исходника

```
Sets whether this light casts shadows
```

<a id="sym-1286919"></a>

## ULightComponentBase::GetLightColor

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 150 · prototype

```
FLinearColor ULightComponentBase::GetLightColor() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321105)

Комментарий исходника

```
Gets the light color as a linear color
```

<a id="sym-1286920"></a>

## ULightComponentBase::SetCastVolumetricShadow

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 153 · prototype

```
void ULightComponentBase::SetCastVolumetricShadow(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321106)

<a id="sym-1286921"></a>

## ULightComponentBase::SetCastDeepShadow

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 156 · prototype

```
void ULightComponentBase::SetCastDeepShadow(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321107)

<a id="sym-1286922"></a>

## ULightComponentBase::SetAffectReflection

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 159 · prototype

```
void ULightComponentBase::SetAffectReflection(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321108)

<a id="sym-1286923"></a>

## ULightComponentBase::SetAffectGlobalIllumination

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 162 · prototype

```
void ULightComponentBase::SetAffectGlobalIllumination(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321109)

<a id="sym-1286924"></a>

## ULightComponentBase::SetCastRaytracedShadow

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 165 · prototype

```
void ULightComponentBase::SetCastRaytracedShadow(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321110)

<a id="sym-1286925"></a>

## ULightComponentBase::SetCastRaytracedShadows

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 168 · prototype

```
void ULightComponentBase::SetCastRaytracedShadows(ECastRayTracedShadow::Type bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321111)

<a id="sym-1286926"></a>

## ULightComponentBase::SetSamplesPerPixel

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 171 · prototype

```
void ULightComponentBase::SetSamplesPerPixel(int NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321112)

<a id="sym-1286927"></a>

## ULightComponentBase::Serialize

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 173 · prototype

```
void ULightComponentBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321113)

<a id="sym-1286928"></a>

## ULightComponentBase::PostDuplicate

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 178 · prototype

```
void ULightComponentBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321114)

Комментарий исходника

```
Called after duplication & serialization and before PostLoad. Used to e.g. make sure GUIDs remains globally unique.
```

<a id="sym-1286929"></a>

## ULightComponentBase::PostEditImport

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 182 · prototype

```
void ULightComponentBase::PostEditImport()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321115)

Комментарий исходника

```
UObject interface
```

<a id="sym-1286930"></a>

## ULightComponentBase::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 183 · prototype

```
void ULightComponentBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321117)

<a id="sym-1286931"></a>

## ULightComponentBase::GetEditorSprite

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 188 · function

```
UTexture2D * ULightComponentBase::GetEditorSprite() const
```

AST · строки 188–191

```
190 Возвращает (Mobility == EComponentMobility::Movable) ? DynamicEditorTexture : StaticEditorTexture
```

<a id="sym-1286932"></a>

## ULightComponentBase::GetEditorSpriteScale

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 196 · function

```
float ULightComponentBase::GetEditorSpriteScale() const
```

AST · строки 196–199

```
198 Возвращает (Mobility == EComponentMobility::Movable) ? DynamicEditorTextureScale : StaticEditorTextureScale
```

<a id="sym-1286933"></a>

## ULightComponentBase::UpdateLightSpriteTexture

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 202 · prototype

```
void ULightComponentBase::UpdateLightSpriteTexture()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321116)

Комментарий исходника

```
Update the texture used on the editor sprite
```

<a id="sym-1286934"></a>

## ULightComponentBase::ValidateLightGUIDs

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 208 · prototype

```
void ULightComponentBase::ValidateLightGUIDs()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321118)

Комментарий исходника

```
Validate light GUIDs and resets as appropriate.
```

<a id="sym-1286935"></a>

## ULightComponentBase::UpdateLightGUIDs

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 213 · prototype

```
void ULightComponentBase::UpdateLightGUIDs()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321119)

Комментарий исходника

```
Update/reset light GUIDs.
```

<a id="sym-1286936"></a>

## ULightComponentBase::IsMovable

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 216 · function

```
bool ULightComponentBase::IsMovable() const
```

AST · строки 216–219

```
218 Возвращает (Mobility == EComponentMobility::Movable)
```

<a id="sym-1286937"></a>

## ULightComponentBase::HasStaticLighting

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 225 · prototype

```
bool ULightComponentBase::HasStaticLighting() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321120)

Комментарий исходника

```
Return True if a light's parameters as well as its position is static during gameplay, and can thus use static lighting.
A light with HasStaticLighting() == true will always have HasStaticShadowing() == true as well.
```

<a id="sym-1286938"></a>

## ULightComponentBase::HasStaticShadowing

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 232 · prototype

```
bool ULightComponentBase::HasStaticShadowing() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321121)

Комментарий исходника

```
Whether the light has static direct shadowing.  
The light may still have dynamic brightness and color. 
The light may or may not also have static lighting.
```

<a id="sym-1286939"></a>

## ULightComponentBase::PostLoad

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 236 · prototype

```
void ULightComponentBase::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321122)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1286940"></a>

## ULightComponentBase::OnRegister

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 239 · prototype

```
void ULightComponentBase::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321123)

Комментарий исходника

```
UActorComponent Interface
```

<a id="sym-1286941"></a>

## ULightComponentBase::OnUnregister

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 240 · prototype

```
void ULightComponentBase::OnUnregister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321124)

<a id="sym-1286942"></a>

## ULightComponentBase::CanEditChange

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 241 · prototype

```
bool ULightComponentBase::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321125)

<a id="sym-1286943"></a>

## ULightComponentBase::ShouldCollideWhenPlacing

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 245 · prototype

```
bool ULightComponentBase::ShouldCollideWhenPlacing() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321126)

Комментарий исходника

```
We return a small bounds to allow us to non-interpenetrates when placing lights in the level.
```

<a id="sym-1286944"></a>

## ULightComponentBase::GetPlacementExtent

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 248 · prototype

```
FBoxSphereBounds ULightComponentBase::GetPlacementExtent() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321127)

Комментарий исходника

```
Get the extent used when placing this component in the editor, used for 'pulling back' hit.
```

<a id="sym-1286945"></a>

## ULightComponentBase::GetLightComponentId

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 250 · function

```
const FLightComponentId & ULightComponentBase::GetLightComponentId() const
```

Границы Ctags · строки 250–250

```
250 Возвращает LightComponentId
```

<a id="sym-1286946"></a>

## ULightComponentBase::GetCastRaytracedShadow

Source/Runtime/Engine/Classes/Components/LightComponentBase.h, строка 251 · function

```
TEnumAsByte<ECastRayTracedShadow::Type> ULightComponentBase::GetCastRaytracedShadow() const
```

AST · строки 251–251

```
251 Возвращает CastShadows == 0 ? (TEnumAsByte<ECastRayTracedShadow::Type>) ECastRayTracedShadow::Disabled : CastRaytracedShadow
```

<a id="sym-1286947"></a>

## ULightmassPortalComponent::UpdatePreviewShape

Source/Runtime/Engine/Classes/Components/LightmassPortalComponent.h, строка 20 · prototype

```
void ULightmassPortalComponent::UpdatePreviewShape()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321501)

<a id="sym-1286948"></a>

## ULightmassPortalComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/LightmassPortalComponent.h, строка 23 · prototype

```
void ULightmassPortalComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321502)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1286949"></a>

## ULightmassPortalComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/LightmassPortalComponent.h, строка 24 · prototype

```
void ULightmassPortalComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321503)

<a id="sym-1286950"></a>

## FBatchedLine::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 17 · prototype

```
FBatchedLine::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286951"></a>

## FBatchedLine::FBatchedLine

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 40 · function

```
FBatchedLine::FBatchedLine()
```

AST · строки 40–48

```
41 Инициализирует — : Start(ForceInit) , End(ForceInit) , Color(ForceInit) , Thickness(0) , RemainingLifeTime(0) , DepthPriority(0) , BatchID(0)
48 Пустое тело функции.
```

<a id="sym-1286952"></a>

## FBatchedLine::FBatchedLine

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 49 · function

```
FBatchedLine::FBatchedLine(const FVector & InStart,const FVector & InEnd,const FLinearColor & InColor,float InLifeTime,float InThickness,uint8 InDepthPriority,uint32 InBatchID=0)
```

AST · строки 49–57

```
50 Инициализирует — : Start(InStart) , End(InEnd) , Color(InColor) , Thickness(InThickness) , RemainingLifeTime(InLifeTime) , DepthPriority(InDepthPriority) , BatchID(InBatchID)
57 Пустое тело функции.
```

<a id="sym-1286953"></a>

## FBatchedPoint::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 63 · prototype

```
FBatchedPoint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1286954"></a>

## FBatchedPoint::FBatchedPoint

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 83 · function

```
FBatchedPoint::FBatchedPoint()
```

AST · строки 83–90

```
84 Инициализирует — : Position(ForceInit) , Color(ForceInit) , PointSize(0) , RemainingLifeTime(0) , DepthPriority(0) , BatchID(0)
90 Пустое тело функции.
```

<a id="sym-1286955"></a>

## FBatchedPoint::FBatchedPoint

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 91 · function

```
FBatchedPoint::FBatchedPoint(const FVector & InPosition,const FLinearColor & InColor,float InPointSize,float InLifeTime,uint8 InDepthPriority,uint32 InBatchID=0)
```

AST · строки 91–98

```
92 Инициализирует — : Position(InPosition) , Color(InColor) , PointSize(InPointSize) , RemainingLifeTime(InLifeTime) , DepthPriority(InDepthPriority) , BatchID(InBatchID)
98 Пустое тело функции.
```

<a id="sym-1286956"></a>

## FBatchedMesh::FBatchedMesh

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 103 · prototype

```
FBatchedMesh::FBatchedMesh()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1286957"></a>

## FBatchedMesh::FBatchedMesh

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 109 · function

```
FBatchedMesh::FBatchedMesh(TArray<FVector> const & InMeshVerts,TArray<int32> const & InMeshIndices,FColor const & InColor,uint8 InDepthPriority,float LifeTime,uint32 InBatchID=0)
```

AST · строки 109–112

```
110 Инициализирует — : MeshVerts(InMeshVerts), MeshIndices(InMeshIndices), Color(InColor), RemainingLifeTime(LifeTime), DepthPriority(InDepthPriority), BatchID(InBatchID)
112 Пустое тело функции.
```

<a id="sym-1286958"></a>

## ULineBatchComponent::DrawLines

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 146 · prototype

```
void ULineBatchComponent::DrawLines(TArrayView<FBatchedLine> InLines)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321230)

Комментарий исходника

```
Provide many lines to draw - faster than calling DrawLine many times.
```

<a id="sym-1286959"></a>

## ULineBatchComponent::DrawBox

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 149 · prototype

```
void ULineBatchComponent::DrawBox(const FBox & Box,const FMatrix & TM,FLinearColor Color,uint8 InDepthPriorityGroup,uint32 BatchID=INVALID_ID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321232)

Комментарий исходника

```
Draw a box
```

<a id="sym-1286960"></a>

## ULineBatchComponent::DrawBox

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 152 · prototype

```
void ULineBatchComponent::DrawBox(const FVector & Center,const FVector & Box,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a box
```

<a id="sym-1286961"></a>

## ULineBatchComponent::DrawBox

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 155 · prototype

```
void ULineBatchComponent::DrawBox(const FVector & Center,const FVector & Box,const FQuat & Rotation,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a box
```

<a id="sym-1286962"></a>

## ULineBatchComponent::DrawDirectionalArrow

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 158 · prototype

```
void ULineBatchComponent::DrawDirectionalArrow(const FMatrix & ArrowToWorld,FLinearColor InColor,float Length,float ArrowSize,uint8 DepthPriority,uint32 BatchID=INVALID_ID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321237)

Комментарий исходника

```
Draw an arrow
```

<a id="sym-1286963"></a>

## ULineBatchComponent::DrawDirectionalArrow

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 161 · prototype

```
void ULineBatchComponent::DrawDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw an arrow
```

<a id="sym-1286964"></a>

## ULineBatchComponent::DrawCircle

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 164 · prototype

```
void ULineBatchComponent::DrawCircle(const FVector & Base,const FVector & X,const FVector & Y,FLinearColor Color,float Radius,int32 NumSides,uint8 DepthPriority,uint32 BatchID=INVALID_ID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321241)

Комментарий исходника

```
Draw a circle
```

<a id="sym-1286965"></a>

## ULineBatchComponent::DrawSphere

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 167 · prototype

```
void ULineBatchComponent::DrawSphere(const FVector & Center,float Radius,int32 Segments,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a sphere
```

<a id="sym-1286966"></a>

## ULineBatchComponent::DrawCylinder

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 170 · prototype

```
void ULineBatchComponent::DrawCylinder(const FVector & Start,const FVector & End,float Radius,int32 Segments,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a cylinder
```

<a id="sym-1286967"></a>

## ULineBatchComponent::DrawCone

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 173 · prototype

```
void ULineBatchComponent::DrawCone(const FVector & Origin,const FVector & Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FLinearColor DrawColor,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a cone
```

<a id="sym-1286968"></a>

## ULineBatchComponent::DrawCapsule

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 176 · prototype

```
void ULineBatchComponent::DrawCapsule(const FVector & Center,float HalfHeight,float Radius,const FQuat & Rotation,FLinearColor Color,float LifeTime,uint8 DepthPriority,float Thickness,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a cone
```

<a id="sym-1286969"></a>

## ULineBatchComponent::DrawLine

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 178 · prototype

```
void ULineBatchComponent::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriority,float Thickness=0.0f,float LifeTime=0.0f,uint32 BatchID=INVALID_ID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321229)

<a id="sym-1286970"></a>

## ULineBatchComponent::DrawPoint

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 187 · prototype

```
void ULineBatchComponent::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriority,float LifeTime=0.0f,uint32 BatchID=INVALID_ID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321231)

<a id="sym-1286971"></a>

## ULineBatchComponent::DrawSolidBox

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 197 · prototype

```
void ULineBatchComponent::DrawSolidBox(FBox const & Box,FTransform const & Xform,const FColor & Color,uint8 DepthPriority,float LifeTime,uint32 BatchID=INVALID_ID)
```

Комментарий исходника

```
Draw a box
```

<a id="sym-1286972"></a>

## ULineBatchComponent::DrawMesh

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 199 · prototype

```
void ULineBatchComponent::DrawMesh(TArray<FVector> const & Verts,TArray<int32> const & Indices,FColor const & Color,uint8 DepthPriority,float LifeTime,uint32 BatchID=INVALID_ID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321236)

Комментарий исходника

```
Draw a mesh
```

<a id="sym-1286973"></a>

## ULineBatchComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 202 · prototype

```
FPrimitiveSceneProxy * ULineBatchComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321248)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1286974"></a>

## ULineBatchComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 203 · prototype

```
FBoxSphereBounds ULineBatchComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321249)

<a id="sym-1286975"></a>

## ULineBatchComponent::TickComponent

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 208 · prototype

```
void ULineBatchComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321246)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1286976"></a>

## ULineBatchComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 209 · prototype

```
void ULineBatchComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321247)

<a id="sym-1286977"></a>

## ULineBatchComponent::Flush

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 213 · prototype

```
void ULineBatchComponent::Flush()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321250)

Комментарий исходника

```
Clear all batched lines, points and meshes
```

<a id="sym-1286978"></a>

## ULineBatchComponent::ClearBatch

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 216 · prototype

```
void ULineBatchComponent::ClearBatch(uint32 InBatchID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321251)

Комментарий исходника

```
Remove batched lines, points and meshes with given ID
```

<a id="sym-1286979"></a>

## ULineBatchComponent::AddHalfCircle

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 219 · prototype

```
void ULineBatchComponent::AddHalfCircle(const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,const float Radius,int32 NumSides,const float LifeTime,uint8 DepthPriority,const float Thickness,const uint32 BatchID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321239)

<a id="sym-1286980"></a>

## ULineBatchComponent::AddCircle

Source/Runtime/Engine/Classes/Components/LineBatchComponent.h, строка 220 · prototype

```
void ULineBatchComponent::AddCircle(const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,const float Radius,int32 NumSides,const float LifeTime,uint8 DepthPriority,const float Thickness,const uint32 BatchID)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321240)

<a id="sym-1286981"></a>

## ULocalFogVolumeComponent::~ULocalFogVolumeComponent

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 17 · prototype

```
ULocalFogVolumeComponent::~ULocalFogVolumeComponent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321256)

<a id="sym-1286982"></a>

## ULocalFogVolumeComponent::SetRadialFogExtinction

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 56 · prototype

```
void ULocalFogVolumeComponent::SetRadialFogExtinction(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286983"></a>

## ULocalFogVolumeComponent::SetHeightFogExtinction

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 58 · prototype

```
void ULocalFogVolumeComponent::SetHeightFogExtinction(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286984"></a>

## ULocalFogVolumeComponent::SetHeightFogFalloff

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 60 · prototype

```
void ULocalFogVolumeComponent::SetHeightFogFalloff(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286985"></a>

## ULocalFogVolumeComponent::SetHeightFogOffset

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 62 · prototype

```
void ULocalFogVolumeComponent::SetHeightFogOffset(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286986"></a>

## ULocalFogVolumeComponent::SetFogPhaseG

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 64 · prototype

```
void ULocalFogVolumeComponent::SetFogPhaseG(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286987"></a>

## ULocalFogVolumeComponent::SetFogStartDistance

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 66 · prototype

```
void ULocalFogVolumeComponent::SetFogStartDistance(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286988"></a>

## ULocalFogVolumeComponent::SetFogAlbedo

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 68 · prototype

```
void ULocalFogVolumeComponent::SetFogAlbedo(FLinearColor NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286989"></a>

## ULocalFogVolumeComponent::SetFogEmissive

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 70 · prototype

```
void ULocalFogVolumeComponent::SetFogEmissive(FLinearColor NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1286990"></a>

## ULocalFogVolumeComponent::GetBaseVolumeSize

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 74 · function

```
float ULocalFogVolumeComponent::GetBaseVolumeSize()
```

AST · строки 74–77

```
76 Возвращает 500.0f
```

<a id="sym-1286991"></a>

## ULocalFogVolumeComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 81 · prototype

```
bool ULocalFogVolumeComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321271)

<a id="sym-1286992"></a>

## ULocalFogVolumeComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 82 · prototype

```
void ULocalFogVolumeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321272)

<a id="sym-1286993"></a>

## ULocalFogVolumeComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 87 · prototype

```
FLocalFogVolumeSceneProxy * ULocalFogVolumeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321273)

Комментарий исходника

```
Callback to create the rendering thread mirror.
```

<a id="sym-1286994"></a>

## ULocalFogVolumeComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 91 · prototype

```
void ULocalFogVolumeComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321259)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1286995"></a>

## ULocalFogVolumeComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 92 · prototype

```
void ULocalFogVolumeComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321260)

<a id="sym-1286996"></a>

## ULocalFogVolumeComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 93 · prototype

```
void ULocalFogVolumeComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321261)

<a id="sym-1286997"></a>

## ULocalFogVolumeComponent::SendRenderTransformCommand

Source/Runtime/Engine/Classes/Components/LocalFogVolumeComponent.h, строка 96 · prototype

```
void ULocalFogVolumeComponent::SendRenderTransformCommand()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321257)

<a id="sym-1286998"></a>

## ULocalLightComponent::SetAttenuationRadius

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 53 · prototype

```
void ULocalLightComponent::SetAttenuationRadius(float NewRadius)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321277)

<a id="sym-1286999"></a>

## ULocalLightComponent::SetIntensityUnits

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 57 · prototype

```
void ULocalLightComponent::SetIntensityUnits(ELightUnits NewIntensityUnits)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321278)

Комментарий исходника

```
Set the units used for the intensity of the light
```

<a id="sym-1287000"></a>

## ULocalLightComponent::GetUnitsConversionFactor

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 60 · prototype

```
float ULocalLightComponent::GetUnitsConversionFactor(ELightUnits SrcUnits,ELightUnits TargetUnits,float CosHalfConeAngle=-1)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321288)

