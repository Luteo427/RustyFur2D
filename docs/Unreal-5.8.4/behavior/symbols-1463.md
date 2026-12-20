# Записи 1462001–1463000

[По модулям](README.md) · [Предыдущий том](symbols-1462.md) · [Следующий том](symbols-1464.md)

<a id="sym-1462001"></a>

## UMassSubsystemBase::OverrideSubsystemTraits

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 67 · function

```
void UMassSubsystemBase::OverrideSubsystemTraits(FSubsystemCollectionBase & Collection)
```

AST · строки 67–70

```
69 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, T::StaticClass(), UE::Mass::FSubsystemTypeTraits::Make<T>())
```

<a id="sym-1462002"></a>

## UMassTickableSubsystemBase::GetInitializationState

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 89 · function

```
UE::Mass::Subsystems::FInitializationState UMassTickableSubsystemBase::GetInitializationState() const
```

AST · строки 89–92

```
91 Возвращает InitializationState
```

<a id="sym-1462003"></a>

## UMassTickableSubsystemBase::ShouldCreateSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 96 · prototype

```
UE_API bool UMassTickableSubsystemBase::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459601)

Комментарий исходника

```
~USubsystem interface
```

<a id="sym-1462004"></a>

## UMassTickableSubsystemBase::Initialize

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 97 · prototype

```
UE_API void UMassTickableSubsystemBase::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459602)

<a id="sym-1462005"></a>

## UMassTickableSubsystemBase::PostInitialize

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 98 · prototype

```
UE_API void UMassTickableSubsystemBase::PostInitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459603)

<a id="sym-1462006"></a>

## UMassTickableSubsystemBase::Deinitialize

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 99 · prototype

```
UE_API void UMassTickableSubsystemBase::Deinitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459604)

<a id="sym-1462007"></a>

## UMassTickableSubsystemBase::OnWorldBeginPlay

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 100 · prototype

```
UE_API void UMassTickableSubsystemBase::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459605)

<a id="sym-1462008"></a>

## UMassTickableSubsystemBase::OverrideSubsystemTraits

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 108 · function

```
void UMassTickableSubsystemBase::OverrideSubsystemTraits(FSubsystemCollectionBase & Collection)
```

AST · строки 108–111

```
110 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, T::StaticClass(), UE::Mass::FSubsystemTypeTraits::Make<T>())
```

<a id="sym-1462009"></a>

## UMassTickableSubsystemBase::HandleLateCreation

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 117 · prototype

```
UE_API void UMassTickableSubsystemBase::HandleLateCreation()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459606)

Комментарий исходника

```
Needs to be called in Initialize for subsystems we want to behave properly when dynamically added after UWorld::BeginPlay
(for example via GameplayFeatureActions). This is required for subsystems relying on their PostInitialize and/or OnWorldBeginPlay called.
```

<a id="sym-1462010"></a>

## UE::Mass::FTypeHandle::FTypeHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 28 · prototype

```
UE::Mass::FTypeHandle::FTypeHandle()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462011"></a>

## UE::Mass::FTypeHandle::FTypeHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 29 · prototype

```
UE::Mass::FTypeHandle::FTypeHandle(const FTypeHandle &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462012"></a>

## UE::Mass::FTypeHandle::operator ==

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 31 · prototype

```
bool UE::Mass::FTypeHandle::operator ==(const FTypeHandle &) const
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1462013"></a>

## UE::Mass::FTypeHandle::IsValid

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 33 · prototype

```
bool UE::Mass::FTypeHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462059)

<a id="sym-1462014"></a>

## UE::Mass::FTypeHandle::GetClass

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 35 · function

```
const UClass * UE::Mass::FTypeHandle::GetClass() const
```

AST · строки 35–38

```
37 Возвращает Cast<const UClass>(TypeKey.ResolveObjectPtr())
```

<a id="sym-1462015"></a>

## UE::Mass::FTypeHandle::GetScriptStruct

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 40 · function

```
const UScriptStruct * UE::Mass::FTypeHandle::GetScriptStruct() const
```

AST · строки 40–43

```
42 Возвращает Cast<UScriptStruct>(TypeKey.ResolveObjectPtr())
```

<a id="sym-1462016"></a>

## UE::Mass::GetTypeHash

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 45 · function

```
uint32 UE::Mass::GetTypeHash(const FTypeHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.TypeKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetTypeHash(InHandle.TypeKey)
```

<a id="sym-1462017"></a>

## UE::Mass::FTypeHandle::GetFName

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 50 · function

```
FName UE::Mass::FTypeHandle::GetFName() const
```

AST · строки 50–54

```
52 Объявляет — const UStruct* RepresentedType = TypeKey.ResolveObjectPtr();
53 Возвращает GetFNameSafe(RepresentedType)
```

<a id="sym-1462018"></a>

## UE::Mass::FTypeHandle::ToString

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 56 · function

```
FString UE::Mass::FTypeHandle::ToString() const
```

AST · строки 56–60

```
58 Объявляет — const UStruct* RepresentedType = TypeKey.ResolveObjectPtr();
59 Возвращает GetNameSafe(RepresentedType)
```

<a id="sym-1462019"></a>

## UE::Mass::FTypeHandle::FTypeHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 64 · prototype

```
UE_API UE::Mass::FTypeHandle::FTypeHandle(TObjectKey<const UStruct> InTypeKey)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459611)

<a id="sym-1462020"></a>

## UE::Mass::FSubsystemTypeTraits::FSubsystemTypeTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 77 · prototype

```
UE::Mass::FSubsystemTypeTraits::FSubsystemTypeTraits()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462021"></a>

## UE::Mass::FSubsystemTypeTraits::Make

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 81 · function

```
FSubsystemTypeTraits UE::Mass::FSubsystemTypeTraits::Make()
```

AST · строки 81–87

```
83 Объявляет — FSubsystemTypeTraits Traits;
84 Записывает в Traits.bGameThreadOnly значение TMassExternalSubsystemTraits<T>::GameThreadOnly
85 Записывает в Traits.bThreadSafeWrite значение TMassExternalSubsystemTraits<T>::ThreadSafeWrite
86 Возвращает MoveTemp(Traits)
```

<a id="sym-1462022"></a>

## UE::Mass::FSharedFragmentTypeTraits::FSharedFragmentTypeTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 98 · prototype

```
UE::Mass::FSharedFragmentTypeTraits::FSharedFragmentTypeTraits()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462023"></a>

## UE::Mass::FSharedFragmentTypeTraits::Make

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 102 · function

```
FSharedFragmentTypeTraits UE::Mass::FSharedFragmentTypeTraits::Make()
```

AST · строки 102–107

```
104 Объявляет — FSharedFragmentTypeTraits Traits;
105 Записывает в Traits.bGameThreadOnly значение TMassSharedFragmentTraits<T>::GameThreadOnly
106 Возвращает MoveTemp(Traits)
```

<a id="sym-1462024"></a>

## UE::Mass::FTypeInfo::GetAsSystemTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 128 · prototype

```
const FSubsystemTypeTraits * UE::Mass::FTypeInfo::GetAsSystemTraits() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462060)

Комментарий исходника

```
Fetches stored data as FSubsystemTypeTraits, if applicable, or null otherwise
```

<a id="sym-1462025"></a>

## UE::Mass::FTypeInfo::GetAsSharedFragmentTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 131 · prototype

```
const FSharedFragmentTypeTraits * UE::Mass::FTypeInfo::GetAsSharedFragmentTraits() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462061)

Комментарий исходника

```
Fetches stored data as FSharedFragmentTypeTraits, if applicable, or null otherwise
```

<a id="sym-1462026"></a>

## UE::Mass::FTypeInfo::GetAsRelationTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 134 · prototype

```
const FRelationTypeTraits * UE::Mass::FTypeInfo::GetAsRelationTraits() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462062)

Комментарий исходника

```
Fetches stored data as FRelationTypeTraits, if applicable, or null otherwise
```

<a id="sym-1462027"></a>

## UE::Mass::FTypeInfo::GetAsRelationTraitsChecked

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 137 · prototype

```
const FRelationTypeTraits & UE::Mass::FTypeInfo::GetAsRelationTraitsChecked() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462063)

Комментарий исходника

```
Fetches stored data as FRelationTypeTraits. Will complain if stored data is not of FRelationTypeTraits type
```

<a id="sym-1462028"></a>

## UE::Mass::FTypeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 142 · prototype

```
UE::Mass::FTypeManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRegisterBuiltInTypes,FTypeManager &)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterBuiltInTypes,FTypeManager &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1462029"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 151 · prototype

```
UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462030"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::~FStaticTypeRegistrationHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 152 · prototype

```
UE_API UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::~FStaticTypeRegistrationHandle()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459620)

<a id="sym-1462031"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 154 · prototype

```
UE_API UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle(FStaticTypeRegistrationHandle && InOther)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459621)

<a id="sym-1462032"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::operator =

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 155 · prototype

```
UE_API FStaticTypeRegistrationHandle & UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::operator =(FStaticTypeRegistrationHandle && InOther)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459622)

<a id="sym-1462033"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 157 · prototype

```
UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle(const FStaticTypeRegistrationHandle &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1462034"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::operator =

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 158 · prototype

```
FStaticTypeRegistrationHandle & UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::operator =(const FStaticTypeRegistrationHandle &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1462035"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::IsValid

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 160 · prototype

```
bool UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462074)

<a id="sym-1462036"></a>

## UE::Mass::FTypeManager::FTypeManager

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 167 · prototype

```
UE_API UE::Mass::FTypeManager::FTypeManager(FMassEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459612)

<a id="sym-1462037"></a>

## UE::Mass::FTypeManager::RegisterBuiltInTypes

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 169 · prototype

```
void UE::Mass::FTypeManager::RegisterBuiltInTypes()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459613)

<a id="sym-1462038"></a>

## UE::Mass::FTypeManager::IsEmpty

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 174 · prototype

```
bool UE::Mass::FTypeManager::IsEmpty() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462064)

Комментарий исходника

```
@return whether the type manager instance has any types registered at all.
```

<a id="sym-1462039"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 177 · prototype

```
UE_API FTypeHandle UE::Mass::FTypeManager::RegisterType(TNotNull<const UStruct * > InType,FSubsystemTypeTraits &&)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459615)

Комментарий исходника

```
Register traits for given subsystem type
```

<a id="sym-1462040"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 179 · prototype

```
UE_API FTypeHandle UE::Mass::FTypeManager::RegisterType(TNotNull<const UStruct * > InType,FSharedFragmentTypeTraits &&)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459616)

Комментарий исходника

```
Register traits for given shared fragments type
```

<a id="sym-1462041"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 181 · prototype

```
UE_API FTypeHandle UE::Mass::FTypeManager::RegisterType(FRelationTypeTraits &&)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459617)

Комментарий исходника

```
Register traits for given relation type
```

<a id="sym-1462042"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 185 · prototype

```
FTypeHandle UE::Mass::FTypeManager::RegisterType()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462067)

Комментарий исходника

```
Registration helper for shared fragments
```

<a id="sym-1462043"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 189 · prototype

```
requires TIsDerivedFrom<typename TRemoveReference<T>::Type,USubsystem>::Value FTypeHandle UE::Mass::FTypeManager::RegisterType()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462068)

Комментарий исходника

```
Registration helper for subsystems
```

<a id="sym-1462044"></a>

## UE::Mass::FTypeManager::GetTypeInfo

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 194 · prototype

```
const FTypeInfo * UE::Mass::FTypeManager::GetTypeInfo(FTypeHandle TypeHandle) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462069)

Комментарий исходника

```
@return stored traits for the type represented by TypeHandle, or null if the type is unknown
```

<a id="sym-1462045"></a>

## UE::Mass::FTypeManager::GetTypeInfo

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 199 · prototype

```
const FTypeInfo * UE::Mass::FTypeManager::GetTypeInfo(TObjectKey<const UStruct> TypeKey) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462070)

Комментарий исходника

```
@return stored traits for the type represented by TypeKey, or null if the type is unknown
```

<a id="sym-1462046"></a>

## UE::Mass::FTypeManager::GetRelationTypeChecked

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 201 · prototype

```
const FRelationTypeTraits & UE::Mass::FTypeManager::GetRelationTypeChecked(const FTypeHandle TypeHandle) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462071)

<a id="sym-1462047"></a>

## UE::Mass::FTypeManager::GetRelationTypeChecked

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 202 · prototype

```
const FRelationTypeTraits & UE::Mass::FTypeManager::GetRelationTypeChecked(const TNotNull<const UScriptStruct * > RelationOrElementType) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462072)

<a id="sym-1462048"></a>

## UE::Mass::FTypeManager::GetRelationTypeHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 203 · prototype

```
UE_API FTypeHandle UE::Mass::FTypeManager::GetRelationTypeHandle(const TNotNull<const UScriptStruct * > RelationOrElementType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459618)

<a id="sym-1462049"></a>

## UE::Mass::FTypeManager::IsValidRelationType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 204 · prototype

```
UE_API bool UE::Mass::FTypeManager::IsValidRelationType(const TNotNull<const UScriptStruct * > RelationOrElementType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459619)

<a id="sym-1462050"></a>

## UE::Mass::FTypeManager::MakeIterator

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 216 · prototype

```
FTypeInfoConstIterator UE::Mass::FTypeManager::MakeIterator() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462065)

<a id="sym-1462051"></a>

## UE::Mass::FTypeManager::MakeSubsystemIterator

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 217 · prototype

```
FSubsystemTypeConstIterator UE::Mass::FTypeManager::MakeSubsystemIterator() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462066)

<a id="sym-1462052"></a>

## UE::Mass::FTypeManager::GetEntityManager

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 219 · prototype

```
FMassEntityManager & UE::Mass::FTypeManager::GetEntityManager()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462073)

<a id="sym-1462053"></a>

## UE::Mass::FTypeManager::MakeTypeHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 221 · prototype

```
FTypeHandle UE::Mass::FTypeManager::MakeTypeHandle(TNotNull<const UStruct * > InTypeKey)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462075)

<a id="sym-1462054"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 240 · prototype

```
UE_API FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType(TNotNull<const UStruct * > InType,FSubsystemTypeTraits && TypeTraits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459623)

Комментарий исходника

```
Register a type statically with an RAII handle. Destroying the returned handle removes
the type from the static registry (future TypeManager instances won't see it).
```

<a id="sym-1462055"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 241 · prototype

```
UE_API FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType(TNotNull<const UStruct * > InType,FSharedFragmentTypeTraits && TypeTraits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459624)

<a id="sym-1462056"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 245 · prototype

```
FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1463.md#sym-1462076) · [вариант 2](symbols-1463.md#sym-1462077)

Комментарий исходника

```
RAII static registration for subsystem types. T must derive from USubsystem.
```

<a id="sym-1462057"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 249 · prototype

```
FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1463.md#sym-1462076) · [вариант 2](symbols-1463.md#sym-1462077)

Комментарий исходника

```
RAII static registration for shared fragment types. T must satisfy CSharedFragment.
```

<a id="sym-1462058"></a>

## UE::Mass::FTypeManager::RegisterTypeInternal

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 253 · prototype

```
UE_API FTypeHandle UE::Mass::FTypeManager::RegisterTypeInternal(TNotNull<const UStruct * > InType,FTypeInfo &&)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459614)

Комментарий исходника

```
Register traits for given type
```

<a id="sym-1462059"></a>

## UE::Mass::FTypeHandle::IsValid

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 269 · function

```
bool UE::Mass::FTypeHandle::IsValid() const
```

AST · строки 269–275

```
274 Возвращает TypeKey != TObjectKey<const UStruct>()
```

<a id="sym-1462060"></a>

## UE::Mass::FTypeInfo::GetAsSystemTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 277 · function

```
const FSubsystemTypeTraits * UE::Mass::FTypeInfo::GetAsSystemTraits() const
```

AST · строки 277–280

```
279 Возвращает Traits.TryGet<FSubsystemTypeTraits>()
```

<a id="sym-1462061"></a>

## UE::Mass::FTypeInfo::GetAsSharedFragmentTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 282 · function

```
const FSharedFragmentTypeTraits * UE::Mass::FTypeInfo::GetAsSharedFragmentTraits() const
```

AST · строки 282–285

```
284 Возвращает Traits.TryGet<FSharedFragmentTypeTraits>()
```

<a id="sym-1462062"></a>

## UE::Mass::FTypeInfo::GetAsRelationTraits

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 287 · function

```
const FRelationTypeTraits * UE::Mass::FTypeInfo::GetAsRelationTraits() const
```

AST · строки 287–290

```
289 Возвращает Traits.TryGet<FRelationTypeTraits>()
```

<a id="sym-1462063"></a>

## UE::Mass::FTypeInfo::GetAsRelationTraitsChecked

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 292 · function

```
const FRelationTypeTraits & UE::Mass::FTypeInfo::GetAsRelationTraitsChecked() const
```

Границы Ctags · строки 292–295

```
294 Возвращает Traits.Get<FRelationTypeTraits>()
```

<a id="sym-1462064"></a>

## UE::Mass::FTypeManager::IsEmpty

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 297 · function

```
bool UE::Mass::FTypeManager::IsEmpty() const
```

Возвращает результат TypeDataMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает TypeDataMap.IsEmpty()
```

<a id="sym-1462065"></a>

## UE::Mass::FTypeManager::MakeIterator

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 302 · function

```
FTypeManager::FTypeInfoConstIterator UE::Mass::FTypeManager::MakeIterator() const
```

Возвращает результат FTypeManager::FTypeInfoConstIterator с аргументами TypeDataMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает FTypeManager::FTypeInfoConstIterator(TypeDataMap)
```

<a id="sym-1462066"></a>

## UE::Mass::FTypeManager::MakeSubsystemIterator

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 307 · function

```
FTypeManager::FSubsystemTypeConstIterator UE::Mass::FTypeManager::MakeSubsystemIterator() const
```

Возвращает результат FTypeManager::FSubsystemTypeConstIterator с аргументами SubsystemTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает FTypeManager::FSubsystemTypeConstIterator(SubsystemTypes)
```

<a id="sym-1462067"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 313 · function

```
FTypeHandle UE::Mass::FTypeManager::RegisterType()
```

AST · строки 313–316

```
315 Возвращает RegisterType(T::StaticStruct(), FSharedFragmentTypeTraits::Make<T>())
```

<a id="sym-1462068"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 320 · function

```
requires TIsDerivedFrom<typename TRemoveReference<T>::Type,USubsystem>::Value FTypeHandle UE::Mass::FTypeManager::RegisterType()
```

AST · строки 320–323

```
322 Возвращает RegisterType(T::StaticClass(), FSubsystemTypeTraits::Make<T>())
```

<a id="sym-1462069"></a>

## UE::Mass::FTypeManager::GetTypeInfo

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 325 · function

```
const FTypeInfo * UE::Mass::FTypeManager::GetTypeInfo(FTypeHandle TypeHandle) const
```

Возвращает результат TypeDataMap.Find с аргументами TypeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает TypeDataMap.Find(TypeHandle)
```

<a id="sym-1462070"></a>

## UE::Mass::FTypeManager::GetTypeInfo

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 330 · function

```
const FTypeInfo * UE::Mass::FTypeManager::GetTypeInfo(TObjectKey<const UStruct> TypeKey) const
```

AST · строки 330–333

```
332 Возвращает TypeDataMap.Find(FTypeHandle(TypeKey))
```

<a id="sym-1462071"></a>

## UE::Mass::FTypeManager::GetRelationTypeChecked

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 335 · function

```
const FRelationTypeTraits & UE::Mass::FTypeManager::GetRelationTypeChecked(const FTypeHandle RelationHandle) const
```

Границы Ctags · строки 335–340

```
337 Объявляет — const FTypeInfo* RelationInfo = GetTypeInfo(RelationHandle);
338 Вызывает check(RelationInfo)
339 Возвращает RelationInfo->GetAsRelationTraitsChecked()
```

<a id="sym-1462072"></a>

## UE::Mass::FTypeManager::GetRelationTypeChecked

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 342 · function

```
const FRelationTypeTraits & UE::Mass::FTypeManager::GetRelationTypeChecked(const TNotNull<const UScriptStruct * > RelationOrElementType) const
```

Границы Ctags · строки 342–345

```
344 Возвращает GetRelationTypeChecked(GetRelationTypeHandle(RelationOrElementType))
```

<a id="sym-1462073"></a>

## UE::Mass::FTypeManager::GetEntityManager

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 347 · function

```
FMassEntityManager & UE::Mass::FTypeManager::GetEntityManager()
```

Границы Ctags · строки 347–350

```
349 Возвращает OuterEntityManager
```

<a id="sym-1462074"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::IsValid

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 352 · function

```
bool UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::IsValid() const
```

Границы Ctags · строки 352–355

```
354 Возвращает RegisteredType != TObjectKey<const UStruct>()
```

<a id="sym-1462075"></a>

## UE::Mass::FTypeManager::MakeTypeHandle

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 357 · function

```
FTypeHandle UE::Mass::FTypeManager::MakeTypeHandle(TNotNull<const UStruct * > InTypeKey)
```

Возвращает результат FTypeHandle с аргументами InTypeKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает FTypeHandle(InTypeKey)
```

<a id="sym-1462076"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 366 · function

```
FTypeManager::FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType()
```

AST · строки 366–369

```
368 Возвращает RegisterStaticType(T::StaticClass(), FSubsystemTypeTraits::Make<T>())
```

<a id="sym-1462077"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Public/MassTypeManager.h, строка 372 · function

```
FTypeManager::FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType()
```

AST · строки 372–375

```
374 Возвращает RegisterStaticType(T::StaticStruct(), FSharedFragmentTypeTraits::Make<T>())
```

<a id="sym-1462078"></a>

## UE::Mass::Relations::RegisterChildOfRelation

Source/Runtime/MassEntity/Public/Relations/MassChildOf.h, строка 15 · prototype

```
UE_API void UE::Mass::Relations::RegisterChildOfRelation()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459628)

<a id="sym-1462079"></a>

## UMassChildOfRelationEntityCreation::Execute

Source/Runtime/MassEntity/Public/Relations/MassChildOf.h, строка 39 · prototype

```
UE_API void UMassChildOfRelationEntityCreation::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459629)

<a id="sym-1462080"></a>

## TTypeBitSetBuilder::FBitSet::operator ==

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 53 · function

```
bool TTypeBitSetBuilder::FBitSet::operator ==(const FBitSet & Other) const
```

Возвращает результат TContainer::CompareSetBits с аргументами Other, /*bMissingBitValue=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает TContainer::CompareSetBits(Other, /*bMissingBitValue=*/false)
```

<a id="sym-1462081"></a>

## TTypeBitSetBuilder::TTypeBitSetBuilder

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 83 · function

```
TTypeBitSetBuilder::TTypeBitSetBuilder(FStructTracker & InStructTracker,FConstBitSet & Source)
```

AST · строки 83–87

```
84 Инициализирует — : Super(const_cast<FBitSet&>(Source)) , StructTracker(InStructTracker)
86 Пустое тело функции.
```

<a id="sym-1462082"></a>

## TTypeBitSetBuilder::TTypeBitSetBuilder

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 96 · function

```
TTypeBitSetBuilder::TTypeBitSetBuilder(FStructTracker & InStructTracker,FConstBitSet & Source,const int32 BitToSet)
```

AST · строки 96–101

```
97 Инициализирует — : Super(const_cast<FBitSet&>(Source)) , StructTracker(InStructTracker)
100 Вызывает StructTypesBitArray.AddAtIndex(BitToSet)
```

<a id="sym-1462083"></a>

## TTypeBitSetBuilder::operator =

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 110 · function

```
TTypeBitSetBuilder & TTypeBitSetBuilder::operator =(const TTypeBitSetBuilder & Source)
```

Границы Ctags · строки 110–115

```
112 Вызывает ensureMsgf(&Source.StructTracker == &StructTracker, TEXT("Assignment is only allowed between two instances created with the same StructTracker."))
113 Записывает в StructTypesBitArray значение Source.StructTypesBitArray
114 Возвращает *this
```

<a id="sym-1462084"></a>

## TTypeBitSetBuilder::GetTypeIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 123 · function

```
int32 TTypeBitSetBuilder::GetTypeIndex(TNotNull<const TUStructType * > InStructType) const
```

AST · строки 123–138

```
125 Если (bTestInheritanceAtRuntime)
128   Если (UNLIKELY(!ensureMsgf(InStructType->IsChildOf(GetBaseUStruct()) , TEXT("Creating index for '%s' while it doesn't derive from the expected struct type %s") , *InStructType->GetPathName(), *GetBaseUStruct()->GetName())))
132     Возвращает INDEX_NONE
137 Возвращает GetStructTracker().FindOrAddStructTypeIndex(InStructType)
```

<a id="sym-1462085"></a>

## TTypeBitSetBuilder::GetTypeIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 141 · function

```
int32 TTypeBitSetBuilder::GetTypeIndex(const TUStructType & InStructType) const
```

Возвращает результат GetTypeIndex с аргументами &InStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает GetTypeIndex(&InStructType)
```

<a id="sym-1462086"></a>

## TTypeBitSetBuilder::GetTypeIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 152 · function

```
int32 TTypeBitSetBuilder::GetTypeIndex(const FStructTracker & InStructTracker,TNotNull<const TUStructType * > InStructType)
```

AST · строки 152–167

```
154 Если (bTestInheritanceAtRuntime)
157   Если (UNLIKELY(!ensureMsgf(InStructType->IsChildOf(GetBaseUStruct()) , TEXT("Creating index for '%s' while it doesn't derive from the expected struct type %s") , *InStructType->GetPathName(), *GetBaseUStruct()->GetName())))
161     Возвращает INDEX_NONE
166 Возвращает InStructTracker.FindOrAddStructTypeIndex(InStructType)
```

<a id="sym-1462087"></a>

## TTypeBitSetBuilder::GetTypeIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 170 · function

```
int32 TTypeBitSetBuilder::GetTypeIndex(const FStructTracker & InStructTracker,const TUStructType & InStructType) const
```

Возвращает результат GetTypeIndex с аргументами InStructTracker, &InStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает GetTypeIndex(InStructTracker, &InStructType)
```

<a id="sym-1462088"></a>

## TTypeBitSetBuilder::GetTypeIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 182 · function

```
int32 TTypeBitSetBuilder::GetTypeIndex(FStructTracker & InStructTracker)
```

AST · строки 182–187

```
184 Операция — static_assert(FTraits::template IsValidType<T>, "Given struct is not a valid type for this TypeBitSetBuilder.");
185 Объявляет — static const int32 TypeIndex = GetTypeIndex(InStructTracker, UE::StructUtils::GetAsUStruct<T>());
186 Возвращает TypeIndex
```

<a id="sym-1462089"></a>

## TTypeBitSetBuilder::GetTypeIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 196 · function

```
int32 TTypeBitSetBuilder::GetTypeIndex() const
```

AST · строки 196–201

```
198 Операция — static_assert(FTraits::template IsValidType<T>, "Given struct is not a valid type for this TypeBitSetBuilder.");
199 Объявляет — static const int32 TypeIndex = GetTypeIndex(UE::StructUtils::GetAsUStruct<T>());
200 Возвращает TypeIndex
```

<a id="sym-1462090"></a>

## TTypeBitSetBuilder::GetTypeBitSet

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 210 · function

```
TTypeBitSetBuilder TTypeBitSetBuilder::GetTypeBitSet(const TUStructType & InStructType)
```

AST · строки 210–214

```
212 Операция — static_assert(FTraits::template IsValidType<T>, "Given struct is not a valid type for this TypeBitSetBuilder.");
213 Возвращает TTypeBitSetBuilder(GetTypeIndex<T>(InStructType))
```

<a id="sym-1462091"></a>

## TTypeBitSetBuilder::GetTypeAtIndex

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 221 · function

```
const TUStructType * TTypeBitSetBuilder::GetTypeAtIndex(const int32 Index)
```

AST · строки 221–224

```
223 Возвращает Cast<const TUStructType>(StructTracker.GetStructType(Index))
```

<a id="sym-1462092"></a>

## TTypeBitSetBuilder::Add

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 232 · function

```
int32 TTypeBitSetBuilder::Add()
```

AST · строки 232–238

```
234 Операция — static_assert(FTraits::template IsValidType<T>, "Given struct is not a valid type for this TypeBitSetBuilder.");
235 Объявляет — const int32 StructTypeIndex = GetTypeIndex<T>();
236 Вызывает StructTypesBitArray.AddAtIndex(StructTypeIndex)
237 Возвращает StructTypeIndex
```

<a id="sym-1462093"></a>

## TTypeBitSetBuilder::Remove

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 246 · function

```
int32 TTypeBitSetBuilder::Remove()
```

AST · строки 246–252

```
248 Операция — static_assert(FTraits::template IsValidType<T>, "Given struct is not a valid type for this TypeBitSetBuilder.");
249 Объявляет — const int32 StructTypeIndex = GetTypeIndex<T>();
250 Вызывает StructTypesBitArray.RemoveAtIndex(StructTypeIndex)
251 Возвращает StructTypeIndex
```

<a id="sym-1462094"></a>

## TTypeBitSetBuilder::Remove

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 258 · function

```
void TTypeBitSetBuilder::Remove(const TTypeBitSetBuilder & Other)
```

AST · строки 258–261

```
260 Обновляет StructTypesBitArray операцией -= с Other.StructTypesBitArray
```

<a id="sym-1462095"></a>

## TTypeBitSetBuilder::Contains

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 269 · function

```
bool TTypeBitSetBuilder::Contains() const
```

AST · строки 269–274

```
271 Операция — static_assert(FTraits::template IsValidType<T>, "Given struct is not a valid type for this TypeBitSetBuilder.");
272 Объявляет — const int32 StructTypeIndex = GetTypeIndex<T>();
273 Возвращает StructTypesBitArray.Contains(StructTypeIndex)
```

<a id="sym-1462096"></a>

## TTypeBitSetBuilder::operator -

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 281 · function

```
TTypeBitSetBuilder TTypeBitSetBuilder::operator -(const TTypeBitSetBuilder & Other) const
```

AST · строки 281–286

```
283 Объявляет — TTypeBitSetBuilder Result = *this;
284 Обновляет Result операцией -= с Other
285 Возвращает MoveTemp(Result)
```

<a id="sym-1462097"></a>

## TTypeBitSetBuilder::operator +

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 293 · function

```
TTypeBitSetBuilder TTypeBitSetBuilder::operator +(const TTypeBitSetBuilder & Other) const
```

AST · строки 293–298

```
295 Объявляет — TTypeBitSetBuilder Result(StructTracker);
296 Записывает в Result.StructTypesBitArray значение TBitArray<>::BitwiseOR(StructTypesBitArray, Other.StructTypesBitArray, EBitwiseOperatorFlags::MaxSize)
297 Возвращает MoveTemp(Result)
```

<a id="sym-1462098"></a>

## TTypeBitSetBuilder::operator &

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 305 · function

```
TTypeBitSetBuilder TTypeBitSetBuilder::operator &(const TTypeBitSetBuilder & Other) const
```

AST · строки 305–308

```
307 Возвращает TTypeBitSetBuilder(StructTracker, TBitArray<>::BitwiseAND(StructTypesBitArray, Other.StructTypesBitArray, EBitwiseOperatorFlags::MinSize))
```

<a id="sym-1462099"></a>

## TTypeBitSetBuilder::operator |

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 315 · function

```
TTypeBitSetBuilder TTypeBitSetBuilder::operator |(const TTypeBitSetBuilder & Other) const
```

AST · строки 315–318

```
317 Возвращает TTypeBitSetBuilder(StructTracker, TBitArray<>::BitwiseOR(StructTypesBitArray, Other.StructTypesBitArray, EBitwiseOperatorFlags::MaxSize))
```

<a id="sym-1462100"></a>

## TTypeBitSetBuilder::GetOverlap

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 325 · function

```
TTypeBitSetBuilder TTypeBitSetBuilder::GetOverlap(const TTypeBitSetBuilder & Other) const
```

AST · строки 325–328

```
327 Возвращает *this & Other
```

<a id="sym-1462101"></a>

## TTypeBitSetBuilder::IsEquivalent

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 335 · function

```
bool TTypeBitSetBuilder::IsEquivalent(const TTypeBitSetBuilder & Other) const
```

Возвращает результат StructTypesBitArray.CompareSetBits с аргументами Other.StructTypesBitArray, /*bMissingBitValue=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает StructTypesBitArray.CompareSetBits(Other.StructTypesBitArray, /*bMissingBitValue=*/false)
```

<a id="sym-1462102"></a>

## TTypeBitSetBuilder::HasAll

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 345 · function

```
bool TTypeBitSetBuilder::HasAll(const TTypeBitSetBuilder & Other) const
```

Возвращает результат StructTypesBitArray.HasAll с аргументами Other.StructTypesBitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает StructTypesBitArray.HasAll(Other.StructTypesBitArray)
```

<a id="sym-1462103"></a>

## TTypeBitSetBuilder::HasAny

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 355 · function

```
bool TTypeBitSetBuilder::HasAny(const TTypeBitSetBuilder & Other) const
```

Возвращает результат StructTypesBitArray.HasAny с аргументами Other.StructTypesBitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает StructTypesBitArray.HasAny(Other.StructTypesBitArray)
```

<a id="sym-1462104"></a>

## TTypeBitSetBuilder::HasNone

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 365 · function

```
bool TTypeBitSetBuilder::HasNone(const TTypeBitSetBuilder & Other) const
```

AST · строки 365–368

```
367 Возвращает !StructTypesBitArray.HasAny(Other.StructTypesBitArray)
```

<a id="sym-1462105"></a>

## TTypeBitSetBuilder::IsEmpty

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 374 · function

```
bool TTypeBitSetBuilder::IsEmpty() const
```

Возвращает результат StructTypesBitArray.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает StructTypesBitArray.IsEmpty()
```

<a id="sym-1462106"></a>

## TTypeBitSetBuilder::IsBitSet

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 384 · function

```
bool TTypeBitSetBuilder::IsBitSet(const int32 BitIndex) const
```

Возвращает результат StructTypesBitArray.Contains с аргументами BitIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает StructTypesBitArray.Contains(BitIndex)
```

<a id="sym-1462107"></a>

## TTypeBitSetBuilder::CountStoredTypes

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 393 · function

```
int32 TTypeBitSetBuilder::CountStoredTypes() const
```

Возвращает результат StructTypesBitArray.CountSetBits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает StructTypesBitArray.CountSetBits()
```

<a id="sym-1462108"></a>

## TTypeBitSetBuilder::GetMaxNum

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 402 · function

```
int32 TTypeBitSetBuilder::GetMaxNum() const
```

Возвращает результат StructTracker.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает StructTracker.Num()
```

<a id="sym-1462109"></a>

## TTypeBitSetBuilder::GetMaxNum

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 412 · function

```
int32 TTypeBitSetBuilder::GetMaxNum(const FStructTracker & StructTracker)
```

Возвращает результат StructTracker.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает StructTracker.Num()
```

<a id="sym-1462110"></a>

## TTypeBitSetBuilder::operator ==

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 422 · function

```
bool TTypeBitSetBuilder::operator ==(const TTypeBitSetBuilder & Other) const
```

Возвращает результат StructTypesBitArray.CompareSetBits с аргументами Other.StructTypesBitArray, /*bMissingBitValue=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает StructTypesBitArray.CompareSetBits(Other.StructTypesBitArray, /*bMissingBitValue=*/false)
```

<a id="sym-1462111"></a>

## TTypeBitSetBuilder::operator !=

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 432 · function

```
bool TTypeBitSetBuilder::operator !=(const TTypeBitSetBuilder & Other) const
```

AST · строки 432–435

```
434 Возвращает !(*this == Other)
```

<a id="sym-1462112"></a>

## TTypeBitSetBuilder::operator FConstBitSet

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 441 · function

```
TTypeBitSetBuilder::operator FConstBitSet() const
```

Границы Ctags · строки 441–444

```
443 Возвращает static_cast<FConstBitSet&>(StructTypesBitArray)
```

<a id="sym-1462113"></a>

## TTypeBitSetBuilder::ExportTypes

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 454 · function

```
void TTypeBitSetBuilder::ExportTypes(TArray<const TOutStructType *,Allocator> & OutTypes) const
```

AST · строки 454–466

```
456 Объявляет — TBitArray<>::FConstIterator It(StructTypesBitArray);
457 Цикл с условием — while (It)
459   Если (It.GetValue())
462     Вызывает OutTypes.Add(Cast<TOutStructType>(StructTracker.GetStructType(It.GetIndex())))
464   Операция — ++It
```

<a id="sym-1462114"></a>

## TTypeBitSetBuilder::ExportTypes

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 474 · function

```
void TTypeBitSetBuilder::ExportTypes(TFunctionRef<bool (const TUStructType *)> Callback) const
```

AST · строки 474–486

```
476 Объявляет — TBitArray<>::FConstIterator It(StructTypesBitArray);
477 Объявляет — bool bKeepGoing = true;
478 Цикл с условием — while (bKeepGoing && It)
480   Если (It.GetValue())
482     Записывает в bKeepGoing значение Callback(GetTypeAtIndex(It.GetIndex()))
484   Операция — ++It
```

<a id="sym-1462115"></a>

## TTypeBitSetBuilder::GetAllocatedSize

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 492 · function

```
SIZE_T TTypeBitSetBuilder::GetAllocatedSize() const
```

Возвращает результат StructTypesBitArray.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает StructTypesBitArray.GetAllocatedSize()
```

<a id="sym-1462116"></a>

## TTypeBitSetBuilder::DebugGetStringDesc

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 501 · function

```
FString TTypeBitSetBuilder::DebugGetStringDesc() const
```

AST · строки 501–510

```
503 Ветка препроцессора — #if WITH_STRUCTUTILS_DEBUG
504   Объявляет — FStringOutputDevice Ar;
505   Вызывает DebugGetStringDesc(Ar)
506   Возвращает static_cast<FString>(Ar)
507   Ветка препроцессора — #else
508     Возвращает TEXT("DEBUG INFO COMPILED OUT")
```

<a id="sym-1462117"></a>

## TTypeBitSetBuilder::DebugGetStringDesc

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 517 · function

```
void TTypeBitSetBuilder::DebugGetStringDesc(FOutputDevice & Ar) const
```

AST · строки 517–527

```
519 Цикл — for (int32 Index = 0; Index < StructTypesBitArray.Num(); ++Index)
521   Если (StructTypesBitArray[Index])
524     Вызывает Ar.Logf(TEXT("%s, "), *StructTracker.DebugGetStructTypeName(Index).ToString())
```

<a id="sym-1462118"></a>

## TTypeBitSetBuilder::DebugGetIndividualNames

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 533 · function

```
void TTypeBitSetBuilder::DebugGetIndividualNames(TArray<FName> & OutFNames) const
```

AST · строки 533–542

```
535 Цикл — for (int32 Index = 0; Index < StructTypesBitArray.Num(); ++Index)
537   Если (StructTypesBitArray[Index])
539     Вызывает OutFNames.Add(StructTracker.DebugGetStructTypeName(Index))
```

<a id="sym-1462119"></a>

## TTypeBitSetBuilder::DebugGetStructTypeName

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 549 · function

```
FName TTypeBitSetBuilder::DebugGetStructTypeName(const int32 StructTypeIndex) const
```

Возвращает результат StructTracker.DebugGetStructTypeName с аргументами StructTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает StructTracker.DebugGetStructTypeName(StructTypeIndex)
```

<a id="sym-1462120"></a>

## TTypeBitSetBuilder::DebugGetAllStructTypes

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 558 · function

```
TConstArrayView<TWeakObjectPtr<const TUStructType>> TTypeBitSetBuilder::DebugGetAllStructTypes() const
```

AST · строки 558–561

```
560 Возвращает StructTracker.DebugGetAllStructTypes<TUStructType>()
```

<a id="sym-1462121"></a>

## TTypeBitSetBuilder::DebugGetStructTypeName

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 569 · function

```
FName TTypeBitSetBuilder::DebugGetStructTypeName(const FStructTracker & StructTracker,const int32 StructTypeIndex)
```

Возвращает результат StructTracker.DebugGetStructTypeName с аргументами StructTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает StructTracker.DebugGetStructTypeName(StructTypeIndex)
```

<a id="sym-1462122"></a>

## TTypeBitSetBuilder::DebugGetAllStructTypes

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 579 · function

```
TConstArrayView<TWeakObjectPtr<const TUStructType>> TTypeBitSetBuilder::DebugGetAllStructTypes(const FStructTracker & StructTracker)
```

AST · строки 579–582

```
581 Возвращает StructTracker.DebugGetAllStructTypes<TUStructType>()
```

<a id="sym-1462123"></a>

## TTypeBitSetBuilder::DebugGetStructTypesBitArray

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 586 · function

```
const TBitArray<> & TTypeBitSetBuilder::DebugGetStructTypesBitArray() const
```

Границы Ctags · строки 586–589

```
588 Возвращает StructTypesBitArray
```

<a id="sym-1462124"></a>

## TTypeBitSetBuilder::DebugGetMutableStructTypesBitArray

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 591 · function

```
TBitArray<> & TTypeBitSetBuilder::DebugGetMutableStructTypesBitArray()
```

Границы Ctags · строки 591–594

```
593 Возвращает StructTypesBitArray
```

<a id="sym-1462125"></a>

## TTypeBitSetBuilder::GetStructTracker

Source/Runtime/MassEntity/Public/TypeBitSetBuilder.h, строка 602 · function

```
FStructTracker & TTypeBitSetBuilder::GetStructTracker() const
```

Границы Ctags · строки 602–605

```
604 Возвращает StructTracker
```

<a id="sym-1462126"></a>

## UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 21 · prototype

```
UShaderPlatformQualitySettings * UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings(FName PlatformName)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462156)

<a id="sym-1462127"></a>

## UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 23 · prototype

```
const UShaderPlatformQualitySettings * UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462155)

<a id="sym-1462128"></a>

## UMaterialShaderQualitySettings::HasPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 25 · prototype

```
bool UMaterialShaderQualitySettings::HasPlatformQualitySettings(EShaderPlatform ShaderPlatform,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462154)

<a id="sym-1462129"></a>

## UMaterialShaderQualitySettings::SetPreviewPlatform

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 31 · prototype

```
void UMaterialShaderQualitySettings::SetPreviewPlatform(FName PlatformName)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462151)

Комментарий исходника

```
Override GetShaderPlatformQualitySettings() return value with the specified platform's settings.
An empty PlatformName or otherwise non existent platform will cause GetShaderPlatformQualitySettings()
to revert to its default behaviour.
```

<a id="sym-1462130"></a>

## UMaterialShaderQualitySettings::GetPreviewPlatform

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 32 · prototype

```
const FName & UMaterialShaderQualitySettings::GetPreviewPlatform()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462150)

<a id="sym-1462131"></a>

## UMaterialShaderQualitySettings::Get

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 35 · prototype

```
UMaterialShaderQualitySettings * UMaterialShaderQualitySettings::Get()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462149)

<a id="sym-1462132"></a>

## UMaterialShaderQualitySettings::GetOrCreatePlatformSettings

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettings.h, строка 38 · prototype

```
UShaderPlatformQualitySettings * UMaterialShaderQualitySettings::GetOrCreatePlatformSettings(FName ShaderPlatformName)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462152)

<a id="sym-1462133"></a>

## DECLARE_DELEGATE

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 24 · prototype

```
DECLARE_DELEGATE(FOnUpdateMaterialShaderQuality)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateMaterialShaderQuality). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1462134"></a>

## FMaterialShaderQualitySettingsCustomization::MakeInstance

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 30 · prototype

```
TSharedRef<IDetailCustomization> FMaterialShaderQualitySettingsCustomization::MakeInstance(const FOnUpdateMaterialShaderQuality InUpdateMaterials)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462161)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1462135"></a>

## FMaterialShaderQualitySettingsCustomization::FMaterialShaderQualitySettingsCustomization

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 32 · prototype

```
FMaterialShaderQualitySettingsCustomization::FMaterialShaderQualitySettingsCustomization(const FOnUpdateMaterialShaderQuality InUpdateMaterials)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462162)

<a id="sym-1462136"></a>

## FMaterialShaderQualitySettingsCustomization::CustomizeDetails

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 35 · prototype

```
void FMaterialShaderQualitySettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462169)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1462137"></a>

## FMaterialShaderQualitySettingsCustomization::HandleGenerateQualityWidget

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 40 · prototype

```
TSharedRef<ITableRow> FMaterialShaderQualitySettingsCustomization::HandleGenerateQualityWidget(TSharedPtr<struct FShaderQualityOverridesListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462167)

<a id="sym-1462138"></a>

## FMaterialShaderQualitySettingsCustomization::UpdatePreviewShaders

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 41 · prototype

```
FReply FMaterialShaderQualitySettingsCustomization::UpdatePreviewShaders()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462168)

<a id="sym-1462139"></a>

## FMaterialShaderQualitySettingsCustomization::FMaterialShaderQualitySettingsCustomization

Source/Runtime/MaterialShaderQualitySettings/Classes/MaterialShaderQualitySettingsCustomization.h, строка 43 · prototype

```
FMaterialShaderQualitySettingsCustomization::FMaterialShaderQualitySettingsCustomization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1462140"></a>

## FMaterialQualityOverrides::FMaterialQualityOverrides

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 36 · function

```
GENERATED_USTRUCT_BODY () FMaterialQualityOverrides::FMaterialQualityOverrides()
```

AST · строки 36–46

```
37 Инициализирует — : bDiscardQualityDuringCook(false) , bEnableOverride(false) , bForceFullyRough(false) , bForceNonMetal(false) , bForceDisableLMDirectionality(false) , bForceDisablePreintegratedGF(false) , bDisableMaterialNormalCalculation(false) , MobileShadowQuality(EMobileShadowQuality::PCF_3x3)
45 Пустое тело функции.
```

<a id="sym-1462141"></a>

## FMaterialQualityOverrides::CanOverride

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 72 · prototype

```
bool FMaterialQualityOverrides::CanOverride(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462159)

<a id="sym-1462142"></a>

## FMaterialQualityOverrides::HasAnyOverridesSet

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 73 · prototype

```
bool FMaterialQualityOverrides::HasAnyOverridesSet() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462160)

<a id="sym-1462143"></a>

## UShaderPlatformQualitySettings::GetQualityOverrides

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 86 · function

```
FMaterialQualityOverrides & UShaderPlatformQualitySettings::GetQualityOverrides(EMaterialQualityLevel::Type QualityLevel)
```

Границы Ctags · строки 86–90

```
88 Вызывает check(QualityLevel<EMaterialQualityLevel::Num)
89 Возвращает QualityOverrides[(int32)QualityLevel]
```

<a id="sym-1462144"></a>

## UShaderPlatformQualitySettings::GetQualityOverrides

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 92 · prototype

```
const FMaterialQualityOverrides & UShaderPlatformQualitySettings::GetQualityOverrides(EMaterialQualityLevel::Type QualityLevel) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462158)

<a id="sym-1462145"></a>

## UShaderPlatformQualitySettings::BuildHash

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 94 · function

```
void UShaderPlatformQualitySettings::BuildHash(EMaterialQualityLevel::Type QualityLevel,class FSHAHash & OutHash) const
```

AST · строки 94–99

```
96 Объявляет — FSHA1 Builder;
97 Вызывает AppendToHashState(QualityLevel, Builder)
98 Записывает в OutHash значение Builder.Finalize()
```

<a id="sym-1462146"></a>

## UShaderPlatformQualitySettings::AppendToHashState

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 102 · function

```
void UShaderPlatformQualitySettings::AppendToHashState(EMaterialQualityLevel::Type QualityLevel,THasher & HashState) const
```

AST · строки 102–109

```
105 Операция — static_assert(std::has_unique_object_representations_v<FMaterialQualityOverrides>);
107 Объявляет — const FMaterialQualityOverrides& QualityLevelOverrides = GetQualityOverrides(QualityLevel);
108 Вызывает HashState.Update((const uint8*)&QualityLevelOverrides, sizeof(QualityLevelOverrides))
```

<a id="sym-1462147"></a>

## UShaderPlatformQualitySettings::GetConfigOverridePlatform

Source/Runtime/MaterialShaderQualitySettings/Classes/ShaderPlatformQualitySettings.h, строка 111 · function

```
const TCHAR * UShaderPlatformQualitySettings::GetConfigOverridePlatform() const
```

AST · строки 111–114

```
113 Возвращает ConfigPlatformName.IsEmpty() ? nullptr : *ConfigPlatformName
```

<a id="sym-1462148"></a>

## UMaterialShaderQualitySettings::UMaterialShaderQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 17 · function

```
UMaterialShaderQualitySettings::UMaterialShaderQualitySettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1462149"></a>

## UMaterialShaderQualitySettings::Get

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 22 · function

```
UMaterialShaderQualitySettings * UMaterialShaderQualitySettings::Get()
```

AST · строки 22–37

```
24 Если ( RenderQualitySingleton == nullptr )
26   Объявляет — static const TCHAR* SettingsContainerName = TEXT("MaterialShaderQualitySettingsContainer");
28   Записывает в RenderQualitySingleton значение FindObject<UMaterialShaderQualitySettings>(GetTransientPackage(), SettingsContainerName)
30   Если (RenderQualitySingleton == nullptr)
32     Записывает в RenderQualitySingleton значение NewObject<UMaterialShaderQualitySettings>(GetTransientPackage(), UMaterialShaderQualitySettings::StaticClass(), SettingsContainerName)
33     Вызывает RenderQualitySingleton->AddToRoot()
36 Возвращает RenderQualitySingleton
```

<a id="sym-1462150"></a>

## UMaterialShaderQualitySettings::GetPreviewPlatform

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 40 · function

```
const FName & UMaterialShaderQualitySettings::GetPreviewPlatform()
```

Границы Ctags · строки 40–43

```
42 Возвращает PreviewPlatformName
```

<a id="sym-1462151"></a>

## UMaterialShaderQualitySettings::SetPreviewPlatform

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 45 · function

```
void UMaterialShaderQualitySettings::SetPreviewPlatform(FName PlatformName)
```

AST · строки 45–50

```
47 Объявляет — TObjectPtr<UShaderPlatformQualitySettings>* FoundPlatform = ForwardSettingMap.Find(PlatformName);
48 Записывает в PreviewPlatformSettings значение FoundPlatform == nullptr ? nullptr : FoundPlatform->Get()
49 Записывает в PreviewPlatformName значение PlatformName
```

<a id="sym-1462152"></a>

## UMaterialShaderQualitySettings::GetOrCreatePlatformSettings

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 53 · function

```
UShaderPlatformQualitySettings * UMaterialShaderQualitySettings::GetOrCreatePlatformSettings(FName ShaderPlatformName)
```

AST · строки 53–78

```
55 Объявляет — auto* PlatformSettings = ForwardSettingMap.Find(ShaderPlatformName);
56 Если (PlatformSettings == nullptr)
58   Объявляет — FString ObjectName("ForwardShadingQuality_");
59   Вызывает ShaderPlatformName.AppendString(ObjectName)
61   Объявляет — auto* ForwardQualitySettings = FindObject<UShaderPlatformQualitySettings>(this, *ObjectName);
62   Если (ForwardQualitySettings == nullptr)
65     Объявляет — FName ForwardSettingsName(*ObjectName);
66     Записывает в ForwardQualitySettings значение NewObject<UShaderPlatformQualitySettings>(this, UShaderPlatformQualitySettings::StaticClass(), FName(*ObjectName))
68     Ветка препроцессора — #if WITH_EDITOR
69       Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatformWithSupport(TEXT("ShaderFormat"), ShaderPlatformName);
70       Записывает в ForwardQualitySettings->ConfigPlatformName значение TargetPlatform ? TargetPlatform->IniPlatformName() : FString()
72     Вызывает ForwardQualitySettings->LoadConfig()
75   Возвращает ForwardSettingMap.Add(ShaderPlatformName, ForwardQualitySettings)
77 Возвращает *PlatformSettings
```

<a id="sym-1462153"></a>

## GetPlatformNameFromShaderPlatform

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 80 · function

```
const FName GetPlatformNameFromShaderPlatform(EShaderPlatform Platform)
```

Возвращает результат LegacyShaderPlatformToShaderFormat с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LegacyShaderPlatformToShaderFormat(Platform)
```

<a id="sym-1462154"></a>

## UMaterialShaderQualitySettings::HasPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 85 · function

```
bool UMaterialShaderQualitySettings::HasPlatformQualitySettings(EShaderPlatform ShaderPlatform,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 85–90

```
87 Объявляет — const UShaderPlatformQualitySettings* PlatformShaderPlatformQualitySettings = GetShaderPlatformQualitySettings(ShaderPlatform);
88 Объявляет — const FMaterialQualityOverrides& PlatFormQualityOverrides = PlatformShaderPlatformQualitySettings->GetQualityOverrides(QualityLevel);
89 Возвращает PlatFormQualityOverrides.bEnableOverride && PlatFormQualityOverrides.HasAnyOverridesSet()
```

<a id="sym-1462155"></a>

## UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 92 · function

```
const UShaderPlatformQualitySettings * UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings(EShaderPlatform ShaderPlatform)
```

AST · строки 92–109

```
94 Ветка препроцессора — #if WITH_EDITORONLY_DATA
99   Если (IsPCPlatform(ShaderPlatform) && GetMaxSupportedFeatureLevel(ShaderPlatform) <= ERHIFeatureLevel::ES3_1)
102     Если (PreviewPlatformSettings != nullptr)
104       Возвращает PreviewPlatformSettings
108 Возвращает GetShaderPlatformQualitySettings(GetPlatformNameFromShaderPlatform(ShaderPlatform))
```

<a id="sym-1462156"></a>

## UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 111 · function

```
UShaderPlatformQualitySettings * UMaterialShaderQualitySettings::GetShaderPlatformQualitySettings(FName PlatformName)
```

Возвращает результат GetOrCreatePlatformSettings с аргументами PlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает GetOrCreatePlatformSettings(PlatformName)
```

<a id="sym-1462157"></a>

## UShaderPlatformQualitySettings::UShaderPlatformQualitySettings

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 118 · function

```
UShaderPlatformQualitySettings::UShaderPlatformQualitySettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 118–124

```
119 Инициализирует — : Super(ObjectInitializer)
122 Вызывает check(IsInGameThread())
123 Записывает в GetQualityOverrides(EMaterialQualityLevel::High).bEnableOverride значение true
```

<a id="sym-1462158"></a>

## UShaderPlatformQualitySettings::GetQualityOverrides

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 126 · function

```
const FMaterialQualityOverrides & UShaderPlatformQualitySettings::GetQualityOverrides(EMaterialQualityLevel::Type QualityLevel) const
```

Границы Ctags · строки 126–131

```
128 Вызывает check(QualityLevel <= EMaterialQualityLevel::Num)
129 Объявляет — static const FMaterialQualityOverrides DefaultQualityOverrides;
130 Возвращает (QualityLevel < EMaterialQualityLevel::Num) ? QualityOverrides[(int32)QualityLevel] : DefaultQualityOverrides
```

<a id="sym-1462159"></a>

## FMaterialQualityOverrides::CanOverride

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 135 · function

```
bool FMaterialQualityOverrides::CanOverride(EShaderPlatform ShaderPlatform) const
```

Возвращает результат IsMobilePlatform с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–140

```
139 Возвращает IsMobilePlatform(ShaderPlatform)
```

<a id="sym-1462160"></a>

## FMaterialQualityOverrides::HasAnyOverridesSet

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettings.cpp, строка 142 · function

```
bool FMaterialQualityOverrides::HasAnyOverridesSet() const
```

AST · строки 142–154

```
144 Объявляет — static const FMaterialQualityOverrides DefaultOverrides;
146 Возвращает MobileShadowQuality != DefaultOverrides.MobileShadowQuality || bForceDisableLMDirectionality != DefaultOverrides.bForceDisableLMDirectionality || bForceFullyRough != DefaultOverrides.bForceFullyRough || bForceNonMetal != DefaultOverrides.bForceNonMetal || bForceDisablePreintegratedGF != DefaultOverrides.bForceDisablePreintegratedGF || bDisableMaterialNormalCalculation != DefaultOverrides.bDisableMaterialNormalCalculation || bDiscardQualityDuringCook != DefaultOverrides.bDiscardQualityDuringCook
```

<a id="sym-1462161"></a>

## FMaterialShaderQualitySettingsCustomization::MakeInstance

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 26 · function

```
TSharedRef<IDetailCustomization> FMaterialShaderQualitySettingsCustomization::MakeInstance(const FOnUpdateMaterialShaderQuality InUpdateMaterials)
```

AST · строки 26–29

```
28 Возвращает MakeShareable(new FMaterialShaderQualitySettingsCustomization(InUpdateMaterials))
```

<a id="sym-1462162"></a>

## FMaterialShaderQualitySettingsCustomization::FMaterialShaderQualitySettingsCustomization

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 31 · function

```
FMaterialShaderQualitySettingsCustomization::FMaterialShaderQualitySettingsCustomization(const FOnUpdateMaterialShaderQuality InUpdateMaterials)
```

Выполняет присваивание UpdateMaterials из InUpdateMaterials. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в UpdateMaterials значение InUpdateMaterials
```

<a id="sym-1462163"></a>

## SQualityListItem::SLATE_BEGIN_ARGS

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 41 · function

```
SQualityListItem::SLATE_BEGIN_ARGS(SQualityListItem)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1462164"></a>

## SQualityListItem::Construct

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 47 · function

```
void SQualityListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 47–53

```
49 Записывает в Item значение InArgs._Item
50 Вызывает check(Item.IsValid())
51 Объявляет — const auto args = FSuperRowType::FArguments();
52 Вызывает SMultiColumnTableRow< TSharedPtr<FShaderQualityOverridesListItem> >::Construct(args, InOwnerTableView)
```

<a id="sym-1462165"></a>

## SQualityListItem::GenerateWidgetForColumn

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 55 · function

```
TSharedRef<SWidget> SQualityListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 55–99

```
57 Если (ColumnName == TEXT("Quality Option"))
59   Возвращает SNew(SBox) .HeightOverride(20) .Padding(FMargin(3, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Item->RangeName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
69 Иначе
71   Объявляет — EMaterialQualityLevel::Type MaterialQualityLevel = EMaterialQualityLevel::Num;
73   Если (ColumnName == TEXT("Low"))
75     Записывает в MaterialQualityLevel значение EMaterialQualityLevel::Low
77   Иначе
77     Если (ColumnName == TEXT("Medium"))
79       Записывает в MaterialQualityLevel значение EMaterialQualityLevel::Medium
81     Иначе
81       Если (ColumnName == TEXT("High"))
83         Записывает в MaterialQualityLevel значение EMaterialQualityLevel::High
85       Иначе
85         Если (ColumnName == TEXT("Epic"))
87           Записывает в MaterialQualityLevel значение EMaterialQualityLevel::Epic
90   Если (MaterialQualityLevel < EMaterialQualityLevel::Num)
92     Объявляет — TSharedRef<SWidget> Widget = Item->OverrideHandles.FindChecked(MaterialQualityLevel)->CreatePropertyValueWidget();
93     Вызывает Widget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SQualityListItem::IsEnabled, MaterialQualityLevel)))
94     Возвращает Widget
98 Возвращает SNullWidget::NullWidget
```

<a id="sym-1462166"></a>

## SQualityListItem::IsEnabled

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 103 · function

```
bool SQualityListItem::IsEnabled(EMaterialQualityLevel::Type QualityLevel) const
```

AST · строки 103–126

```
105 Объявляет — const TSharedRef<IPropertyHandle> ItemHandle = Item->OverrideHandles.FindChecked(QualityLevel);
108 Объявляет — static FName FNAME_DiscardQualityDuringCook = GET_MEMBER_NAME_CHECKED(FMaterialQualityOverrides,bDiscardQualityDuringCook);
109 Если (ItemHandle->GetProperty()->GetFName() == FNAME_DiscardQualityDuringCook)
111   Возвращает true
115 Объявляет — static FName FNAME_EnableOverride = GET_MEMBER_NAME_CHECKED(FMaterialQualityOverrides,bEnableOverride);
116 Если (ItemHandle->GetProperty()->GetFName() == FNAME_EnableOverride)
118   Возвращает QualityLevel != EMaterialQualityLevel::High
122 Объявляет — const TSharedRef<IPropertyHandle> EnabledHandle = Item->EnabledHandles.FindChecked(QualityLevel);
123 Объявляет — bool bEnabled = false;
124 Вызывает EnabledHandle->GetValue(bEnabled)
125 Возвращает bEnabled
```

<a id="sym-1462167"></a>

## FMaterialShaderQualitySettingsCustomization::HandleGenerateQualityWidget

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 131 · function

```
TSharedRef<ITableRow> FMaterialShaderQualitySettingsCustomization::HandleGenerateQualityWidget(TSharedPtr<FShaderQualityOverridesListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 131–135

```
133 Возвращает SNew(SQualityListItem, OwnerTable) .Item(InItem)
```

<a id="sym-1462168"></a>

## FMaterialShaderQualitySettingsCustomization::UpdatePreviewShaders

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 137 · function

```
FReply FMaterialShaderQualitySettingsCustomization::UpdatePreviewShaders()
```

AST · строки 137–141

```
139 Вызывает UpdateMaterials.ExecuteIfBound()
140 Возвращает FReply::Handled()
```

<a id="sym-1462169"></a>

## FMaterialShaderQualitySettingsCustomization::CustomizeDetails

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsCustomization.cpp, строка 143 · function

```
void FMaterialShaderQualitySettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 143–264

```
145 Объявляет — IDetailCategoryBuilder& ForwardRenderingCategory = DetailLayout.EditCategory(TEXT("Forward Rendering Overrides"));
148 Вызывает QualityOverrideListSource.Empty()
149 Объявляет — const TSharedRef<IPropertyHandle> QualityOverridesArray = DetailLayout.GetProperty(FName("QualityOverrides"));
150 Вызывает DetailLayout.HideProperty(QualityOverridesArray)
151 Объявляет — uint32 NumChildren;
152 Вызывает QualityOverridesArray->GetNumChildren(NumChildren)
153 Вызывает check(NumChildren == (uint32)EMaterialQualityLevel::Num)
156 Объявляет — const TSharedRef< IPropertyHandle > QualityOverrides0 = QualityOverridesArray->GetChildHandle(0).ToSharedRef();
157 Вызывает QualityOverrides0->GetNumChildren(NumChildren)
160 Объявляет — TMap<EMaterialQualityLevel::Type, TSharedRef<IPropertyHandle>> EnabledHandles;
162 Цикл — for (uint32 OverrideIndex = 0; OverrideIndex < NumChildren; OverrideIndex++)
164   Объявляет — FString DisplayName;
165   Объявляет — TMap<EMaterialQualityLevel::Type, TSharedRef<IPropertyHandle>> OverrideHandles;
166   Цикл — for (uint32 QualityIndex = 0; QualityIndex < EMaterialQualityLevel::Num; QualityIndex++)
168     Объявляет — TSharedRef< IPropertyHandle > OverrideHandle = QualityOverridesArray->GetChildHandle(QualityIndex)->GetChildHandle(OverrideIndex).ToSharedRef();
169     Вызывает OverrideHandles.Add((EMaterialQualityLevel::Type)QualityIndex, OverrideHandle)
170     Если (QualityIndex == 0)
172       Записывает в DisplayName значение OverrideHandle->GetProperty()->GetMetaData("DisplayName")
177   Если (OverrideIndex == 1)
179     Записывает в EnabledHandles значение OverrideHandles
182   Вызывает QualityOverrideListSource.Add(MakeShareable(new FShaderQualityOverridesListItem(DisplayName, OverrideHandles, EnabledHandles)))
185 Операция — ForwardRenderingCategory.AddCustomRow(LOCTEXT("ForwardRenderingMaterialOverrides", "Forward Rendering Material Overrides")) [ SAssignNew(MaterialQualityOverridesListView, SMaterialQualityOverridesListView) .ListItemsSource(&QualityOverrideListSource) .OnGenerateRow(this, &FMaterialShaderQualitySettingsCustomization::HandleGenerateQualityWidget) .SelectionMode(ESelectionMode::None) .HeaderRow( SNew(SHeaderRow) // + SHeaderRow::Column("Quality Option") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0, 3)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("MaterialQualityList_Category", "Quality Option")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] // + SHeaderRow::Column("Low") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0, 3)) [ SNew(STextBlock) .Text(LOCTEXT("MaterialQualityList_Low", "Low")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // + SHeaderRow::Column("Medium") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0, 3)) [ SNew(STextBlock) .Text(LOCTEXT("MaterialQualityList_Medium", "Medium")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // + SHeaderRow::Column("High") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0, 3)) [ SNew(STextBlock) .Text(LOCTEXT("MaterialQualityList_High", "High")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // + SHeaderRow::Column("Epic") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0, 3)) [ SNew(STextBlock) .Text(LOCTEXT("MaterialQualityList_Epic", "Epic")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ) ]
251 Операция — ForwardRenderingCategory.AddCustomRow(LOCTEXT("ForwardRenderingMaterialOverrides", "Forward Rendering Material Overrides")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("UpdatePreviewShaders", "Update preview shaders")) .ToolTipText(LOCTEXT("UpdatePreviewShadersButton_Tooltip", "Updates the editor to reflect changes to quality settings.")) .OnClicked(this, &FMaterialShaderQualitySettingsCustomization::UpdatePreviewShaders) ] ]
```

<a id="sym-1462170"></a>

## IMPLEMENT_MODULE

Source/Runtime/MaterialShaderQualitySettings/Private/MaterialShaderQualitySettingsModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MaterialShaderQualitySettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1462171"></a>

## FShaderQualityOverridesListItem::FShaderQualityOverridesListItem

Source/Runtime/MaterialShaderQualitySettings/Private/ShaderQualityOverridesListItem.h, строка 23 · function

```
FShaderQualityOverridesListItem::FShaderQualityOverridesListItem()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1462172"></a>

## FShaderQualityOverridesListItem::FShaderQualityOverridesListItem

Source/Runtime/MaterialShaderQualitySettings/Private/ShaderQualityOverridesListItem.h, строка 25 · function

```
FShaderQualityOverridesListItem::FShaderQualityOverridesListItem(FString InRangeName,const TMap<EMaterialQualityLevel::Type,TSharedRef<IPropertyHandle>> & InOverrideHandles,const TMap<EMaterialQualityLevel::Type,TSharedRef<IPropertyHandle>> & InEnabledHandles)
```

AST · строки 25–30

```
26 Инициализирует — : RangeName(InRangeName) , OverrideHandles(InOverrideHandles) , EnabledHandles(InEnabledHandles)
29 Пустое тело функции.
```

<a id="sym-1462173"></a>

## UE::MathCore::Graph::Private::DepthFirstTopologicalSortVisit

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 16 · function

```
bool UE::MathCore::Graph::Private::DepthFirstTopologicalSortVisit(int32 InVertex,TMap<int32,FDepthFirstSortInfo> & InSortInfos,TArray<int32> & OutReverseOrder)
```

AST · строки 16–49

```
18 Объявляет — FDepthFirstSortInfo& Info = InSortInfos[InVertex];
20 Если (Info.PermanentMark)
23   Возвращает true
25 Иначе
25   Если (Info.TemporaryMark)
28     Возвращает false
31 Записывает в Info.TemporaryMark значение true
33 Перебор — for (int32 Child : Info.Children)
35   Если (!DepthFirstTopologicalSortVisit(Child, InSortInfos, OutReverseOrder))
38     Возвращает false
42 Записывает в Info.TemporaryMark значение false
43 Записывает в Info.PermanentMark значение true
45 Вызывает OutReverseOrder.Add(InVertex)
48 Возвращает true
```

<a id="sym-1462174"></a>

## UE::MathCore::Graph::Private::FTarjanAlgoImpl::FTarjanAlgoImpl

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 80 · function

```
UE::MathCore::Graph::Private::FTarjanAlgoImpl::FTarjanAlgoImpl(const FTarjanAlgoImplSettings & InSettings)
```

AST · строки 80–83

```
81 Инициализирует — : Settings(InSettings)
82 Пустое тело функции.
```

<a id="sym-1462175"></a>

## UE::MathCore::Graph::Private::FTarjanAlgoImpl::FindStronglyConnectedComponents

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 85 · function

```
bool UE::MathCore::Graph::Private::FTarjanAlgoImpl::FindStronglyConnectedComponents(const TSet<FDirectedEdge> & InEdges,TArray<FStronglyConnectedComponent> & OutComponents)
```

AST · строки 85–108

```
87 Операция — using FElement = TMap<int32, FTarjanVertexInfo>::ElementType;
90 Вызывает Init(InEdges)
92 Объявляет — int32 OriginalNumOutComponents = OutComponents.Num();
97 Перебор — for (FElement& Element : VertexInfos)
100   Если (Element.Value.Tag == INDEX_NONE)
102     Вызывает Update(Element.Key, Element.Value, OutComponents)
107 Возвращает OutComponents.Num() > OriginalNumOutComponents
```

<a id="sym-1462176"></a>

## UE::MathCore::Graph::Private::FTarjanAlgoImpl::Init

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 112 · function

```
void UE::MathCore::Graph::Private::FTarjanAlgoImpl::Init(const TSet<FDirectedEdge> & InEdges)
```

AST · строки 112–126

```
114 Записывает в CurrentTag значение 0
116 Вызывает VertexInfos.Reset()
117 Вызывает VertexStack.Reset()
119 Перебор — for (const FDirectedEdge& Edge : InEdges)
121   Объявляет — FTarjanVertexInfo& Info = VertexInfos.FindOrAdd(Edge.Get<0>());
122   Вызывает Info.Children.AddUnique(Edge.Get<1>())
124   Вызывает VertexInfos.FindOrAdd(Edge.Get<1>())
```

<a id="sym-1462177"></a>

## UE::MathCore::Graph::Private::FTarjanAlgoImpl::Update

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 128 · function

```
void UE::MathCore::Graph::Private::FTarjanAlgoImpl::Update(int32 InVertex,FTarjanVertexInfo & InVertexInfo,TArray<FStronglyConnectedComponent> & OutComponents)
```

AST · строки 128–171

```
130 Записывает в InVertexInfo.Tag значение CurrentTag
131 Записывает в InVertexInfo.LowLinkTag значение CurrentTag
132 Записывает в InVertexInfo.bIsOnStack значение true
133 Вызывает VertexStack.Add(InVertex)
137 Операция — CurrentTag++
142 Перебор — for (int32 ChildVertex : InVertexInfo.Children)
144   Объявляет — FTarjanVertexInfo& ChildInfo = VertexInfos[ChildVertex];
146   Если (ChildInfo.Tag == INDEX_NONE)
152     Вызывает Update(ChildVertex, ChildInfo, OutComponents)
155     Записывает в InVertexInfo.LowLinkTag значение FMath::Min(InVertexInfo.LowLinkTag, ChildInfo.LowLinkTag)
157   Иначе
157     Если (ChildInfo.bIsOnStack)
161       Записывает в InVertexInfo.LowLinkTag значение FMath::Min(InVertexInfo.LowLinkTag, ChildInfo.Tag)
165 Если (InVertexInfo.LowLinkTag == InVertexInfo.Tag)
169   Вызывает AddStronglyConnectedComponent(InVertex, OutComponents)
```

<a id="sym-1462178"></a>

## UE::MathCore::Graph::Private::FTarjanAlgoImpl::AddStronglyConnectedComponent

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 175 · function

```
void UE::MathCore::Graph::Private::FTarjanAlgoImpl::AddStronglyConnectedComponent(int32 InRootVertex,TArray<FStronglyConnectedComponent> & OutComponents)
```

AST · строки 175–231

```
180 Объявляет — bool bIsSingleVertex = (VertexStack.Top() == InRootVertex);
182 Если (bIsSingleVertex && Settings.bExcludeSingleVertex)
189   Объявляет — int32 TopVertex = VertexStack.Pop();
190   Объявляет — FTarjanVertexInfo& TopInfo = VertexInfos[TopVertex];
191   Записывает в TopInfo.bIsOnStack значение false
193 Иначе
195   Объявляет — bool bDidCompleteLoop = false;
198   Объявляет — FStronglyConnectedComponent& StronglyConnectedComponent = OutComponents.AddDefaulted_GetRef();
202   Цикл с условием — while (!bDidCompleteLoop)
204     Объявляет — int32 TopVertex = VertexStack.Pop();
206     Объявляет — FTarjanVertexInfo& TopInfo = VertexInfos[TopVertex];
207     Записывает в TopInfo.bIsOnStack значение false
209     Вызывает StronglyConnectedComponent.Vertices.Add(TopVertex)
213     Записывает в bDidCompleteLoop значение (TopVertex == InRootVertex)
218   Перебор — for (int32 ComponentVertex : StronglyConnectedComponent.Vertices)
220     Объявляет — FTarjanVertexInfo& ComponentInfo = VertexInfos[ComponentVertex];
222     Перебор — for (int32 ChildVertex : ComponentInfo.Children)
224       Если (StronglyConnectedComponent.Vertices.Contains(ChildVertex))
226         Вызывает StronglyConnectedComponent.Edges.Emplace(ComponentVertex, ChildVertex)
```

<a id="sym-1462179"></a>

## UE::MathCore::Graph::BuildDirectedTree

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 245 · function

```
void UE::MathCore::Graph::BuildDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

AST · строки 245–253

```
247 Перебор — for (const FDirectedEdge& Edge : InEdges)
249   Объявляет — FDirectedTreeElement& Element = OutTree.FindOrAdd(Edge.Get<0>());
251   Вызывает Element.Children.AddUnique(Edge.Get<1>())
```

<a id="sym-1462180"></a>

## UE::MathCore::Graph::BuildTransposeDirectedTree

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 255 · function

```
void UE::MathCore::Graph::BuildTransposeDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

AST · строки 255–263

```
257 Перебор — for (const FDirectedEdge& Edge : InEdges)
259   Объявляет — FDirectedTreeElement& Element = OutTree.FindOrAdd(Edge.Get<1>());
261   Вызывает Element.Children.AddUnique(Edge.Get<0>())
```

<a id="sym-1462181"></a>

## UE::MathCore::Graph::DepthFirstNodeTraversal

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 265 · function

```
void UE::MathCore::Graph::DepthFirstNodeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

AST · строки 265–295

```
269 Объявляет — TArray<int32> Stack({InInitialVertex});
270 Объявляет — TSet<int32> Visited;
272 Объявляет — bool bVisitChildren = true;
274 Цикл с условием — while (Stack.Num() > 0)
276   Объявляет — int32 CurrentVertex = Stack.Pop();
278   Если (Visited.Contains(CurrentVertex))
280     Переходит к следующей итерации — continue;
283   Записывает в bVisitChildren значение InVisitFunc(CurrentVertex)
285   Вызывает Visited.Add(CurrentVertex)
287   Если (bVisitChildren)
289     Если (const FDirectedTreeElement* Element = InTree.Find(CurrentVertex))
291       Вызывает Stack.Append(Element->Children)
```

<a id="sym-1462182"></a>

## UE::MathCore::Graph::DepthFirstEdgeTraversal

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 297 · function

```
void UE::MathCore::Graph::DepthFirstEdgeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32,int32)> InVisitFunc)
```

AST · строки 297–337

```
301 Объявляет — TArray<TTuple<int32, int32>> Stack({ MakeTuple(INDEX_NONE, InInitialVertex) });
302 Объявляет — TSet<TTuple<int32, int32>> Visited;
304 Объявляет — bool bVisitChildren = true;
306 Цикл с условием — while (Stack.Num() > 0)
308   Объявляет — TTuple<int32, int32> CurrentEdge = Stack.Pop();
310   Если (Visited.Contains(CurrentEdge))
312     Переходит к следующей итерации — continue;
316   Если (CurrentEdge.Get<0>() != INDEX_NONE)
318     Записывает в bVisitChildren значение InVisitFunc(CurrentEdge.Get<0>(), CurrentEdge.Get<1>())
321   Вызывает Visited.Add(CurrentEdge)
323   Если (bVisitChildren)
325     Если (const FDirectedTreeElement* Element = InTree.Find(CurrentEdge.Get<1>()))
327       Объявляет — TArray<TTuple<int32, int32>> ChildEdges;
328       Вызывает ChildEdges.Reserve(Element->Children.Num())
329       Перебор — for (int32 Child : Element->Children)
331         Вызывает ChildEdges.Add(MakeTuple(CurrentEdge.Get<1>(), Child))
333       Вызывает Stack.Append(MoveTemp(ChildEdges))
```

<a id="sym-1462183"></a>

## UE::MathCore::Graph::BreadthFirstNodeTraversal

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 339 · function

```
void UE::MathCore::Graph::BreadthFirstNodeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

AST · строки 339–370

```
343 Объявляет — TArray<int32> Queue({InInitialVertex});
344 Объявляет — TSet<int32> Visited;
346 Объявляет — bool bVisitChildren = true;
348 Цикл с условием — while (Queue.Num() > 0)
350   Объявляет — int32 CurrentVertex = Queue[0];
351   Вызывает Queue.RemoveAt(0)
353   Если (Visited.Contains(CurrentVertex))
355     Переходит к следующей итерации — continue;
358   Записывает в bVisitChildren значение InVisitFunc(CurrentVertex)
360   Вызывает Visited.Add(CurrentVertex)
362   Если (bVisitChildren)
364     Если (const FDirectedTreeElement* Element = InTree.Find(CurrentVertex))
366       Вызывает Queue.Append(Element->Children)
```

<a id="sym-1462184"></a>

## UE::MathCore::Graph::BreadthFirstEdgeTraversal

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 372 · function

```
void UE::MathCore::Graph::BreadthFirstEdgeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32,int32)> InVisitFunc)
```

AST · строки 372–413

```
376 Объявляет — TArray<TTuple<int32, int32>> Queue({ MakeTuple(INDEX_NONE, InInitialVertex) });
377 Объявляет — TSet<TTuple<int32, int32>> Visited;
379 Объявляет — bool bVisitChildren = true;
381 Цикл с условием — while (Queue.Num() > 0)
383   Объявляет — TTuple<int32, int32> CurrentEdge = Queue[0];
384   Вызывает Queue.RemoveAt(0)
386   Если (Visited.Contains(CurrentEdge))
388     Переходит к следующей итерации — continue;
392   Если (CurrentEdge.Get<0>() != INDEX_NONE)
394     Записывает в bVisitChildren значение InVisitFunc(CurrentEdge.Get<0>(), CurrentEdge.Get<1>())
397   Вызывает Visited.Add(CurrentEdge)
399   Если (bVisitChildren)
401     Если (const FDirectedTreeElement* Element = InTree.Find(CurrentEdge.Get<1>()))
403       Объявляет — TArray<TTuple<int32, int32>> ChildEdges;
404       Вызывает ChildEdges.Reserve(Element->Children.Num())
405       Перебор — for (int32 Child : Element->Children)
407         Вызывает ChildEdges.Add(MakeTuple(CurrentEdge.Get<1>(), Child))
409       Вызывает Queue.Append(MoveTemp(ChildEdges))
```

<a id="sym-1462185"></a>

## UE::MathCore::Graph::FindLeaves

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 415 · function

```
void UE::MathCore::Graph::FindLeaves(int32 InInitialVertex,const FDirectedTree & InTree,TArray<int32> & OutLeafVertices)
```

AST · строки 415–442

```
419 Объявляет — TArray<int32> Stack({ InInitialVertex });
420 Объявляет — TSet<int32> Visited;
422 Цикл с условием — while (Stack.Num() > 0)
424   Объявляет — int32 CurrentVertex = Stack.Pop();
425   Если (Visited.Contains(CurrentVertex))
427     Переходит к следующей итерации — continue;
430   Вызывает Visited.Add(CurrentVertex)
431   Объявляет — const FDirectedTreeElement* Element = InTree.Find(CurrentVertex);
433   Если ((nullptr != Element) && !Element->Children.IsEmpty())
435     Вызывает Stack.Append(Element->Children)
437   Иначе
439     Вызывает OutLeafVertices.Add(CurrentVertex)
```

<a id="sym-1462186"></a>

## UE::MathCore::Graph::DepthFirstTopologicalSort

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 444 · function

```
bool UE::MathCore::Graph::DepthFirstTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

AST · строки 444–490

```
446 Объявляет — using namespace Private;
450 Объявляет — TMap<int32, FDepthFirstSortInfo> SortInfos;
452 Объявляет — const int32 MaxVertexNum = InUniqueVertices.Num();
453 Вызывает SortInfos.Reserve(SortInfos.Num() + MaxVertexNum)
454 Вызывает OutVertexOrder.Reserve(OutVertexOrder.Num() + MaxVertexNum)
456 Перебор — for (int32 Vertex : InUniqueVertices)
458   Вызывает SortInfos.Add(Vertex)
461 Перебор — for (const FDirectedEdge& Edge : InUniqueEdges)
463   Объявляет — FDepthFirstSortInfo& Info = SortInfos[Edge.Get<0>()];
464   Вызывает Info.Children.Add(Edge.Get<1>())
467 Объявляет — bool bSuccess = true;
470 Перебор — for (int32 Vertex : InUniqueVertices)
472   Объявляет — FDepthFirstSortInfo& OuterInfo = SortInfos[Vertex];
474   Если (!(OuterInfo.TemporaryMark || OuterInfo.PermanentMark))
476     Записывает в bSuccess значение DepthFirstTopologicalSortVisit(Vertex, SortInfos, OutVertexOrder)
478     Если (!bSuccess)
480       Выходит из ближайшего цикла или switch — break;
487 Вызывает Algo::Reverse(OutVertexOrder)
489 Возвращает bSuccess
```

<a id="sym-1462187"></a>

## UE::MathCore::Graph::KahnTopologicalSort

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 492 · function

```
bool UE::MathCore::Graph::KahnTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

AST · строки 492–548

```
494 Операция — using FVertexMultiMap = TMultiMap<int32, int32>;
495 Операция — using FVertexPair = TMultiMap<int32, int32>::ElementType;
497 Объявляет — FVertexMultiMap Dependencies;
499 Перебор — for (const FDirectedEdge& Edge : InUniqueEdges)
505   Вызывает Dependencies.Add(Edge.Get<1>(), Edge.Get<0>())
508 Объявляет — TArray<int32> UniqueVertices(InUniqueVertices.GetData(), InUniqueVertices.Num());
509 Объявляет — TArray<int32> IndependentVertices;
512 Цикл с условием — while (UniqueVertices.Num() > 0)
514   Записывает в IndependentVertices значение UniqueVertices.FilterByPredicate([&](int32 InVertex) { return (Dependencies.Num(InVertex) == 0); })
518   Если (0 == IndependentVertices.Num())
522     Возвращает false
525   Объявляет — FVertexMultiMap UpdatedDependencies;
528   Перебор — for (FVertexPair& Element : Dependencies)
530     Если (!IndependentVertices.Contains(Element.Value))
532       Вызывает UpdatedDependencies.AddUnique(Element.Key, Element.Value)
535   Записывает в Dependencies значение UpdatedDependencies
538   Перебор — for (int32 Vertex : IndependentVertices)
540     Вызывает UniqueVertices.RemoveSwap(Vertex)
544   Вызывает OutVertexOrder.Append(IndependentVertices)
547 Возвращает true
```

<a id="sym-1462188"></a>

## UE::MathCore::Graph::KahnTopologicalSort::__anonbf736a5d0102

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 514 · function

```
UE::MathCore::Graph::KahnTopologicalSort::__anonbf736a5d0102(int32 InVertex)
```

Лямбда AST · строки 514–516

```
514 Захват лямбды — [&]
515 Возвращает (Dependencies.Num(InVertex) == 0)
```

<a id="sym-1462189"></a>

## UE::MathCore::Graph::TarjanStronglyConnectedComponents

Source/Runtime/MathCore/Private/Graph/DirectedGraphUtils.cpp, строка 550 · function

```
bool UE::MathCore::Graph::TarjanStronglyConnectedComponents(const TSet<FDirectedEdge> & InEdges,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex)
```

AST · строки 550–561

```
552 Объявляет — using namespace Private;
555 Объявляет — FTarjanAlgoImplSettings Settings;
556 Записывает в Settings.bExcludeSingleVertex значение bExcludeSingleVertex
558 Объявляет — FTarjanAlgoImpl TarjanAlgo(Settings);
560 Возвращает TarjanAlgo.FindStronglyConnectedComponents(InEdges, OutComponents)
```

<a id="sym-1462190"></a>

## UE::MathCore::Graph::BuildDirectedTree

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 42 · prototype

```
void UE::MathCore::Graph::BuildDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462179)

Комментарий исходника

```
Build a directed tree from an array of edges.

@parma InEdges - An array of directed edges.
@param OutTree - A tree structure built from the edges.
```

<a id="sym-1462191"></a>

## UE::MathCore::Graph::BuildTransposeDirectedTree

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 51 · prototype

```
void UE::MathCore::Graph::BuildTransposeDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462180)

Комментарий исходника

```
Build a transpose directed tree from an array of edges. 

The transpose of a directed graph is created by reversing each edge.

@parma InEdges - An array of directed edges.
@param OutTree - A tree structure built from the reversed edges.
```

<a id="sym-1462192"></a>

## UE::MathCore::Graph::DepthFirstNodeTraversal

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 63 · prototype

```
void UE::MathCore::Graph::DepthFirstNodeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462181)

Комментарий исходника

```
Traverse a tree in a depth first ordering. Does not traverse the same node twice

@param InInitialVertex - The starting vertex for traversal.
@param InTree          - The tree structure to traverse. 
@param InVisitFunc     - A function that is called for each vertex that 
                         is visited. If this function returns true, 
                         traversal is continued in a depth first 
                         manner. If this function returns false, the 
                         children of the current vertex are not visited.
```

<a id="sym-1462193"></a>

## UE::MathCore::Graph::DepthFirstEdgeTraversal

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 75 · prototype

```
void UE::MathCore::Graph::DepthFirstEdgeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32,int32)> InVisitFunc)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462182)

Комментарий исходника

```
Traverse a tree in a depth first ordering. Does not traverse the same edge twice

@param InInitialVertex - The starting vertex for traversal.
@param InTree          - The tree structure to traverse.
@param InVisitFunc     - A function that is called for each edge that
                         is visited. If this function returns true,
                         the children of this edge's destination vertex will be visited
                         in the future. If this function returns false,
                         then the children will not be visited (unless reaching the node via another route).
```

<a id="sym-1462194"></a>

## UE::MathCore::Graph::BreadthFirstNodeTraversal

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 88 · prototype

```
void UE::MathCore::Graph::BreadthFirstNodeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462183)

Комментарий исходника

```
Traverse a tree in a breadth first ordering. Does not traverse the same node twice

@param InInitialVertex - The starting vertex for traversal.
@param InTree          - The tree structure to traverse. 
@param InVisitFunc     - A function that is called for each vertex that 
                         is visited. If this function returns true, 
                         the children of this vertex will be visited 
                         in the future. If this function returns false, 
                         then the children of the current vertex will 
                         not be visited.
```

<a id="sym-1462195"></a>

## UE::MathCore::Graph::BreadthFirstEdgeTraversal

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 100 · prototype

```
void UE::MathCore::Graph::BreadthFirstEdgeTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32,int32)> InVisitFunc)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462184)

Комментарий исходника

```
Traverse a tree in a breadth first ordering. Does not traverse the same edge twice

@param InInitialVertex - The starting vertex for traversal.
@param InTree          - The tree structure to traverse.
@param InVisitFunc     - A function that is called for each edge that
                         is visited. If this function returns true,
                         the children of this edge's destination vertex will be visited
                         in the future. If this function returns false,
                         then the children will not be visited (unless reaching the node via another route).
```

<a id="sym-1462196"></a>

## UE::MathCore::Graph::FindLeaves

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 108 · prototype

```
void UE::MathCore::Graph::FindLeaves(int32 InInitialVertex,const FDirectedTree & InTree,TArray<int32> & OutLeafVertices)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462185)

Комментарий исходника

```
Returns all leaves (vertex with no children) connected with the starting vertex

@param InInitialVertex - The starting vertex for traversal.
@param InTree          - The tree structure to traverse.
@param OutLeafVertices - List of all leaf vertices connected to the starting vertex
```

<a id="sym-1462197"></a>

## UE::MathCore::Graph::DepthFirstTopologicalSort

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 118 · prototype

```
bool UE::MathCore::Graph::DepthFirstTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462186)

Комментарий исходника

```
Sort vertices topologically using a depth first sorting algorithm.

@param InUniqueVertices - An array of vertices to sort.
@param InUniqueEdges - An array of edges describing dependencies.
@param OutVertexOrder - An array where ordered vertices are placed.

@return True if sorting was successful. False otherwise.
```

<a id="sym-1462198"></a>

## UE::MathCore::Graph::KahnTopologicalSort

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 128 · prototype

```
bool UE::MathCore::Graph::KahnTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462187)

Комментарий исходника

```
Sort vertices topologically using a Kahn's sorting algorithm.

@param InUniqueVertices - An array of vertices to sort.
@param InUniqueEdges - An array of edges describing dependencies.
@param OutVertexOrder - An array where ordered vertices are placed.

@return True if sorting was successful. False otherwise.
```

<a id="sym-1462199"></a>

## UE::MathCore::Graph::TarjanStronglyConnectedComponents

Source/Runtime/MathCore/Public/Graph/DirectedGraphUtils.h, строка 140 · prototype

```
bool UE::MathCore::Graph::TarjanStronglyConnectedComponents(const TSet<FDirectedEdge> & InEdges,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex=true)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462189)

Комментарий исходника

```
Find strongly connected components given a set of edges using Tarjan
algorithm.

@param InEdges - Edges in the directed graph.
@param OutComponents - Strongly connected components found in the graph are be added to this array.
@param bExcludeSingleVertex - If true, single vertices are not be returned as strongly connected components. If false, single vertices may be returned as strongly connected components. 

@return True if one or more strongly connected components are added to OutComponents. False otherwise.
```

<a id="sym-1462200"></a>

## MediaTextureSampleFormat::EnumToString

Source/Runtime/Media/Private/IMediaTextureSample.cpp, строка 7 · function

```
const TCHAR * MediaTextureSampleFormat::EnumToString(const EMediaTextureSampleFormat InSampleFormat)
```

AST · строки 7–31

```
9 Выбор ветви — switch(InSampleFormat)
11   Ветка EMediaTextureSampleFormat::CharAYUV
11     Возвращает TEXT("CharAYUV")
12   Ветка EMediaTextureSampleFormat::CharBGRA
12     Возвращает TEXT("CharBGRA")
13   Ветка EMediaTextureSampleFormat::CharBGR10A2
13     Возвращает TEXT("CharBGR10A2")
14   Ветка EMediaTextureSampleFormat::CharBMP
14     Возвращает TEXT("CharBMP")
15   Ветка EMediaTextureSampleFormat::CharNV12
15     Возвращает TEXT("CharNV12")
16   Ветка EMediaTextureSampleFormat::CharNV21
16     Возвращает TEXT("CharNV21")
17   Ветка EMediaTextureSampleFormat::CharUYVY
17     Возвращает TEXT("CharUYVY")
18   Ветка EMediaTextureSampleFormat::CharYUY2
18     Возвращает TEXT("CharYUY2")
19   Ветка EMediaTextureSampleFormat::CharYVYU
19     Возвращает TEXT("CharYVYU")
20   Ветка EMediaTextureSampleFormat::FloatRGB
20     Возвращает TEXT("FloatRGB")
21   Ветка EMediaTextureSampleFormat::FloatRGBA
21     Возвращает TEXT("FloatRGBA")
22   Ветка EMediaTextureSampleFormat::Y416
22     Возвращает TEXT("Y416")
23   Ветка EMediaTextureSampleFormat::P010
23     Возвращает TEXT("P010")
24   Ветка EMediaTextureSampleFormat::DXT1
24     Возвращает TEXT("DXT1")
25   Ветка EMediaTextureSampleFormat::DXT5
25     Возвращает TEXT("DXT5")
26   Ветка EMediaTextureSampleFormat::YCoCg_DXT5
26     Возвращает TEXT("YCoCg_DXT5")
27   Ветка EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4
27     Возвращает TEXT("YCoCg_DXT5_Alpha_BC4")
28   Ветка EMediaTextureSampleFormat::Undefined
29   Ветка default
29     Возвращает TEXT("Undefined")
```

<a id="sym-1462201"></a>

## FMediaClock::FMediaClock

Source/Runtime/Media/Private/MediaClock.cpp, строка 13 · function

```
FMediaClock::FMediaClock()
```

AST · строки 13–16

```
14 Инициализирует — : DeltaTime(FTimespan::Zero()) , Timecode(FTimespan::MinValue())
16 Пустое тело функции.
```

<a id="sym-1462202"></a>

## FMediaClock::TickFetch

Source/Runtime/Media/Private/MediaClock.cpp, строка 22 · function

```
void FMediaClock::TickFetch()
```

AST · строки 22–39

```
24 Вызывает UpdateSinkArray()
26 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
28   Объявляет — auto Sink = Sinks[SinkIndex].Pin();
30   Если (Sink.IsValid())
32     Вызывает Sink->TickFetch(DeltaTime, Timecode)
34   Иначе
36     Вызывает Sinks.RemoveAtSwap(SinkIndex)
```

<a id="sym-1462203"></a>

## FMediaClock::TickInput

Source/Runtime/Media/Private/MediaClock.cpp, строка 42 · function

```
void FMediaClock::TickInput()
```

AST · строки 42–59

```
44 Вызывает UpdateSinkArray()
46 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
48   Объявляет — auto Sink = Sinks[SinkIndex].Pin();
50   Если (Sink.IsValid())
52     Вызывает Sink->TickInput(DeltaTime, Timecode)
54   Иначе
56     Вызывает Sinks.RemoveAtSwap(SinkIndex)
```

<a id="sym-1462204"></a>

## FMediaClock::TickOutput

Source/Runtime/Media/Private/MediaClock.cpp, строка 62 · function

```
void FMediaClock::TickOutput()
```

AST · строки 62–79

```
64 Вызывает UpdateSinkArray()
66 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
68   Объявляет — auto Sink = Sinks[SinkIndex].Pin();
70   Если (Sink.IsValid())
72     Вызывает Sink->TickOutput(DeltaTime, Timecode)
74   Иначе
76     Вызывает Sinks.RemoveAtSwap(SinkIndex)
```

<a id="sym-1462205"></a>

## FMediaClock::TickRender

Source/Runtime/Media/Private/MediaClock.cpp, строка 82 · function

```
void FMediaClock::TickRender()
```

AST · строки 82–99

```
84 Вызывает UpdateSinkArray()
86 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
88   Объявляет — auto Sink = Sinks[SinkIndex].Pin();
90   Если (Sink.IsValid())
92     Вызывает Sink->TickRender(DeltaTime, Timecode)
94   Иначе
96     Вызывает Sinks.RemoveAtSwap(SinkIndex)
```

<a id="sym-1462206"></a>

## FMediaClock::UpdateTimecode

Source/Runtime/Media/Private/MediaClock.cpp, строка 102 · function

```
void FMediaClock::UpdateTimecode(const FTimespan NewTimecode,bool NewTimecodeLocked)
```

AST · строки 102–115

```
104 Если (Timecode == FTimespan::MinValue())
106   Записывает в DeltaTime значение FTimespan::Zero()
108 Иначе
110   Записывает в DeltaTime значение NewTimecode - Timecode
113 Записывает в Timecode значение NewTimecode
114 Записывает в TimecodeLocked значение NewTimecodeLocked
```

<a id="sym-1462207"></a>

## FMediaClock::AddSink

Source/Runtime/Media/Private/MediaClock.cpp, строка 121 · function

```
void FMediaClock::AddSink(const TSharedRef<IMediaClockSink,ESPMode::ThreadSafe> & Sink)
```

AST · строки 121–132

```
123 Объявляет — FScopeLock Lock(&SinkCriticalSection);
125 Вызывает SinksToAdd.AddUnique(Sink)
128 Если (SinksToRemove.Contains(Sink))
130   Вызывает SinksToRemove.RemoveSwap(Sink)
```

<a id="sym-1462208"></a>

## FMediaClock::GetTimecode

Source/Runtime/Media/Private/MediaClock.cpp, строка 135 · function

```
FTimespan FMediaClock::GetTimecode() const
```

AST · строки 135–138

```
137 Возвращает Timecode
```

<a id="sym-1462209"></a>

## FMediaClock::IsTimecodeLocked

Source/Runtime/Media/Private/MediaClock.cpp, строка 141 · function

```
bool FMediaClock::IsTimecodeLocked() const
```

AST · строки 141–144

```
143 Возвращает TimecodeLocked
```

<a id="sym-1462210"></a>

## FMediaClock::RemoveSink

Source/Runtime/Media/Private/MediaClock.cpp, строка 147 · function

```
void FMediaClock::RemoveSink(const TSharedRef<IMediaClockSink,ESPMode::ThreadSafe> & Sink)
```

AST · строки 147–158

```
149 Объявляет — FScopeLock Lock(&SinkCriticalSection);
151 Вызывает SinksToRemove.AddUnique(Sink)
154 Если (SinksToAdd.Contains(Sink))
156   Вызывает SinksToAdd.RemoveSwap(Sink)
```

<a id="sym-1462211"></a>

## FMediaClock::UpdateSinkArray

Source/Runtime/Media/Private/MediaClock.cpp, строка 160 · function

```
void FMediaClock::UpdateSinkArray()
```

AST · строки 160–177

```
162 Объявляет — FScopeLock Lock(&SinkCriticalSection);
165 Перебор — for (auto Sink : SinksToAdd)
167   Вызывает Sinks.AddUnique(Sink)
169 Вызывает SinksToAdd.Empty()
172 Перебор — for (auto Sink : SinksToRemove)
174   Вызывает Sinks.RemoveSwap(Sink)
176 Вызывает SinksToRemove.Empty()
```

<a id="sym-1462212"></a>

## FMediaClock::FMediaClock

Source/Runtime/Media/Private/MediaClock.h, строка 23 · prototype

```
FMediaClock::FMediaClock()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462201)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1462213"></a>

## FMediaClock::TickInput

Source/Runtime/Media/Private/MediaClock.h, строка 32 · prototype

```
void FMediaClock::TickInput()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462203)

Комментарий исходника

```
Tick all clock sinks in the Input stage.

@see TickOutput, TickRender, TickUpdate
```

<a id="sym-1462214"></a>

## FMediaClock::TickOutput

Source/Runtime/Media/Private/MediaClock.h, строка 39 · prototype

```
void FMediaClock::TickOutput()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462204)

Комментарий исходника

```
Tick all clock sinks in the Output stage.

@see TickInput, TickRender, TickUpdate
```

<a id="sym-1462215"></a>

## FMediaClock::TickRender

Source/Runtime/Media/Private/MediaClock.h, строка 46 · prototype

```
void FMediaClock::TickRender()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462205)

Комментарий исходника

```
Tick all clock sinks in the Render stage.

@see TickInput, TickOutput, TickUpdate
```

<a id="sym-1462216"></a>

## FMediaClock::TickFetch

Source/Runtime/Media/Private/MediaClock.h, строка 53 · prototype

```
void FMediaClock::TickFetch()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462202)

Комментарий исходника

```
Tick all clock sinks in the Update stage.

@see TickInput, TickOutput, TickRender
```

<a id="sym-1462217"></a>

## FMediaClock::UpdateTimecode

Source/Runtime/Media/Private/MediaClock.h, строка 61 · prototype

```
void FMediaClock::UpdateTimecode(const FTimespan NewTimecode,bool NewTimecodeLocked)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462206)

Комментарий исходника

```
Update the current time code.

@param NewTimecode The new time code.
@param NewTimecodeLocked Whether media objects should lock to the time code.
```

<a id="sym-1462218"></a>

## FMediaClock::AddSink

Source/Runtime/Media/Private/MediaClock.h, строка 67 · prototype

```
void FMediaClock::AddSink(const TSharedRef<IMediaClockSink,ESPMode::ThreadSafe> & Sink)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462207)

<a id="sym-1462219"></a>

## FMediaClock::GetTimecode

Source/Runtime/Media/Private/MediaClock.h, строка 68 · prototype

```
FTimespan FMediaClock::GetTimecode() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462208)

<a id="sym-1462220"></a>

## FMediaClock::IsTimecodeLocked

Source/Runtime/Media/Private/MediaClock.h, строка 69 · prototype

```
bool FMediaClock::IsTimecodeLocked() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462209)

<a id="sym-1462221"></a>

## FMediaClock::RemoveSink

Source/Runtime/Media/Private/MediaClock.h, строка 70 · prototype

```
void FMediaClock::RemoveSink(const TSharedRef<IMediaClockSink,ESPMode::ThreadSafe> & Sink)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462210)

<a id="sym-1462222"></a>

## FMediaClock::UpdateSinkArray

Source/Runtime/Media/Private/MediaClock.h, строка 101 · prototype

```
void FMediaClock::UpdateSinkArray()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462211)

Комментарий исходника

```
Updates the Sink array to reflect what has been added and removed since the last call to UpdateSinkArray.
```

<a id="sym-1462223"></a>

## FMediaModule::GetPlatformName

Source/Runtime/Media/Private/MediaModule.cpp, строка 34 · function

```
FName FMediaModule::GetPlatformName(const FGuid & PlatformGuid) const
```

AST · строки 34–44

```
36 Перебор — for (auto& Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
38   Если (Pair.Value.GlobalIdentifier == PlatformGuid)
40     Возвращает Pair.Key
43 Возвращает FName()
```

<a id="sym-1462224"></a>

## FMediaModule::GetPlatformGuid

Source/Runtime/Media/Private/MediaModule.cpp, строка 46 · function

```
FGuid FMediaModule::GetPlatformGuid(const FName & PlatformName) const
```

AST · строки 46–49

```
48 Возвращает FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName).GlobalIdentifier
```

<a id="sym-1462225"></a>

## FMediaModule::GetCaptureSupports

Source/Runtime/Media/Private/MediaModule.cpp, строка 51 · function

```
const TArray<IMediaCaptureSupport * > & FMediaModule::GetCaptureSupports() const
```

Границы Ctags · строки 51–54

```
53 Возвращает CaptureSupports
```

<a id="sym-1462226"></a>

## FMediaModule::GetClock

Source/Runtime/Media/Private/MediaModule.cpp, строка 56 · function

```
IMediaClock & FMediaModule::GetClock()
```

Границы Ctags · строки 56–59

```
58 Возвращает Clock
```

<a id="sym-1462227"></a>

## FMediaModule::GetPlayerFactories

Source/Runtime/Media/Private/MediaModule.cpp, строка 61 · function

```
const TArray<IMediaPlayerFactory * > & FMediaModule::GetPlayerFactories() const
```

Границы Ctags · строки 61–64

```
63 Возвращает PlayerFactories
```

<a id="sym-1462228"></a>

## FMediaModule::GetPlayerFactory

Source/Runtime/Media/Private/MediaModule.cpp, строка 66 · function

```
IMediaPlayerFactory * FMediaModule::GetPlayerFactory(const FName & FactoryName) const
```

AST · строки 66–77

```
68 Перебор — for (IMediaPlayerFactory* Factory : PlayerFactories)
70   Если (Factory->GetPlayerName() == FactoryName)
72     Возвращает Factory
76 Возвращает nullptr
```

<a id="sym-1462229"></a>

## FMediaModule::GetPlayerFactory

Source/Runtime/Media/Private/MediaModule.cpp, строка 79 · function

```
IMediaPlayerFactory * FMediaModule::GetPlayerFactory(const FGuid & PlayerpPluginGUID) const
```

AST · строки 79–90

```
81 Перебор — for (IMediaPlayerFactory* Factory : PlayerFactories)
83   Если (Factory->GetPlayerPluginGUID() == PlayerpPluginGUID)
85     Возвращает Factory
89 Возвращает nullptr
```

<a id="sym-1462230"></a>

## FMediaModule::GetTicker

Source/Runtime/Media/Private/MediaModule.cpp, строка 92 · function

```
IMediaTicker & FMediaModule::GetTicker()
```

Границы Ctags · строки 92–95

```
94 Возвращает Ticker
```

<a id="sym-1462231"></a>

## FMediaModule::GetOnTickPreEngineCompleted

Source/Runtime/Media/Private/MediaModule.cpp, строка 97 · function

```
FSimpleMulticastDelegate & FMediaModule::GetOnTickPreEngineCompleted()
```

Границы Ctags · строки 97–100

```
99 Возвращает OnTickPreEngineCompleted
```

<a id="sym-1462232"></a>

## FMediaModule::LockToTimecode

Source/Runtime/Media/Private/MediaModule.cpp, строка 102 · function

```
void FMediaModule::LockToTimecode(bool Locked)
```

Выполняет присваивание TimecodeLocked из Locked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в TimecodeLocked значение Locked
```

<a id="sym-1462233"></a>

## FMediaModule::RegisterCaptureSupport

Source/Runtime/Media/Private/MediaModule.cpp, строка 107 · function

```
void FMediaModule::RegisterCaptureSupport(IMediaCaptureSupport & Support)
```

Передаёт управление CaptureSupports.AddUnique с аргументами &Support. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает CaptureSupports.AddUnique(&Support)
```

<a id="sym-1462234"></a>

## FMediaModule::RegisterPlayerFactory

Source/Runtime/Media/Private/MediaModule.cpp, строка 112 · function

```
void FMediaModule::RegisterPlayerFactory(IMediaPlayerFactory & Factory)
```

Передаёт управление PlayerFactories.AddUnique с аргументами &Factory. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает PlayerFactories.AddUnique(&Factory)
```

<a id="sym-1462235"></a>

## FMediaModule::SetPlayerLifecycleManagerDelegate

Source/Runtime/Media/Private/MediaModule.cpp, строка 117 · function

```
void FMediaModule::SetPlayerLifecycleManagerDelegate(IMediaPlayerLifecycleManagerDelegate * Delegate)
```

Выполняет присваивание PlayerLifecycleManagerDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в PlayerLifecycleManagerDelegate значение Delegate
```

<a id="sym-1462236"></a>

## FMediaModule::GetPlayerLifecycleManagerDelegate

Source/Runtime/Media/Private/MediaModule.cpp, строка 122 · function

```
IMediaPlayerLifecycleManagerDelegate * FMediaModule::GetPlayerLifecycleManagerDelegate()
```

AST · строки 122–125

```
124 Возвращает PlayerLifecycleManagerDelegate
```

<a id="sym-1462237"></a>

## FMediaModule::CreateMediaPlayerInstanceID

Source/Runtime/Media/Private/MediaModule.cpp, строка 127 · function

```
uint64 FMediaModule::CreateMediaPlayerInstanceID()
```

AST · строки 127–133

```
129 Объявляет — uint64 InstanceID;
130 Цикл с условием — while ((InstanceID = NextMediaPlayerInstanceID++) == ~0)
131   Операция — ;
132 Возвращает InstanceID
```

<a id="sym-1462238"></a>

## FMediaModule::SetTimeSource

Source/Runtime/Media/Private/MediaModule.cpp, строка 135 · function

```
void FMediaModule::SetTimeSource(const TSharedPtr<IMediaTimeSource,ESPMode::ThreadSafe> & NewTimeSource)
```

Выполняет присваивание TimeSource из NewTimeSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в TimeSource значение NewTimeSource
```

<a id="sym-1462239"></a>

## FMediaModule::GetTimeSource

Source/Runtime/Media/Private/MediaModule.cpp, строка 140 · function

```
TSharedPtr<IMediaTimeSource,ESPMode::ThreadSafe> FMediaModule::GetTimeSource()
```

AST · строки 140–143

```
142 Возвращает TimeSource
```

<a id="sym-1462240"></a>

## FMediaModule::TickPostEngine

Source/Runtime/Media/Private/MediaModule.cpp, строка 145 · function

```
void FMediaModule::TickPostEngine()
```

AST · строки 145–156

```
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Media_TickFetch)
149 Вызывает Clock.TickFetch()
153 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Media_TickRender)
154 Вызывает Clock.TickRender()
```

<a id="sym-1462241"></a>

## FMediaModule::TickPostRender

Source/Runtime/Media/Private/MediaModule.cpp, строка 158 · function

```
void FMediaModule::TickPostRender()
```

AST · строки 158–162

```
160 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Media_TickOutput)
161 Вызывает Clock.TickOutput()
```

<a id="sym-1462242"></a>

## FMediaModule::TickPreEngine

Source/Runtime/Media/Private/MediaModule.cpp, строка 164 · function

```
void FMediaModule::TickPreEngine()
```

AST · строки 164–177

```
166 Записывает в FrameStartTime значение FPlatformTime::Seconds()
168 Если (TimeSource.IsValid())
170   Вызывает Clock.UpdateTimecode(TimeSource->GetTimecode(), TimecodeLocked)
173 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Media_TickInput)
174 Вызывает Clock.TickInput()
176 Вызывает OnTickPreEngineCompleted.Broadcast()
```

<a id="sym-1462243"></a>

## FMediaModule::TickPreSlate

Source/Runtime/Media/Private/MediaModule.cpp, строка 179 · function

```
void FMediaModule::TickPreSlate()
```

AST · строки 179–182

```
180 Пустое тело функции.
```

<a id="sym-1462244"></a>

## FMediaModule::UnregisterCaptureSupport

Source/Runtime/Media/Private/MediaModule.cpp, строка 184 · function

```
void FMediaModule::UnregisterCaptureSupport(IMediaCaptureSupport & Support)
```

Передаёт управление CaptureSupports.Remove с аргументами &Support. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает CaptureSupports.Remove(&Support)
```

<a id="sym-1462245"></a>

## FMediaModule::UnregisterPlayerFactory

Source/Runtime/Media/Private/MediaModule.cpp, строка 189 · function

```
void FMediaModule::UnregisterPlayerFactory(IMediaPlayerFactory & Factory)
```

Передаёт управление PlayerFactories.Remove с аргументами &Factory. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает PlayerFactories.Remove(&Factory)
```

<a id="sym-1462246"></a>

## FMediaModule::GetFrameStartTime

Source/Runtime/Media/Private/MediaModule.cpp, строка 194 · function

```
double FMediaModule::GetFrameStartTime() const
```

AST · строки 194–197

```
196 Возвращает FrameStartTime
```

<a id="sym-1462247"></a>

## FMediaModule::StartupModule

Source/Runtime/Media/Private/MediaModule.cpp, строка 203 · function

```
void FMediaModule::StartupModule()
```

AST · строки 203–209

```
205 Если (!IsRunningDedicatedServer())
207   Записывает в TickerThread значение FRunnableThread::Create(&Ticker, TEXT("FMediaTicker"))
```

<a id="sym-1462248"></a>

## FMediaModule::ShutdownModule

Source/Runtime/Media/Private/MediaModule.cpp, строка 211 · function

```
void FMediaModule::ShutdownModule()
```

AST · строки 211–222

```
213 Если (TickerThread != nullptr)
215   Вызывает TickerThread->Kill(true)
216   Операция — delete TickerThread
217   Записывает в TickerThread значение nullptr
220 Вызывает CaptureSupports.Reset()
221 Вызывает PlayerFactories.Reset()
```

<a id="sym-1462249"></a>

## FMediaModule::SupportsDynamicReloading

Source/Runtime/Media/Private/MediaModule.cpp, строка 224 · function

```
bool FMediaModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–227

```
226 Возвращает false
```

<a id="sym-1462250"></a>

## IMPLEMENT_MODULE

Source/Runtime/Media/Private/MediaModule.cpp, строка 268 · prototype

```
IMPLEMENT_MODULE(FMediaModule,Media)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1462251"></a>

## FMediaTicker::FMediaTicker

Source/Runtime/Media/Private/MediaTicker.cpp, строка 15 · function

```
FMediaTicker::FMediaTicker()
```

AST · строки 15–19

```
16 Инициализирует — : Stopping(false)
18 Записывает в WakeupEvent значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-1462252"></a>

## FMediaTicker::~FMediaTicker

Source/Runtime/Media/Private/MediaTicker.cpp, строка 22 · function

```
FMediaTicker::~FMediaTicker()
```

AST · строки 22–26

```
24 Вызывает FPlatformProcess::ReturnSynchEventToPool(WakeupEvent)
25 Записывает в WakeupEvent значение nullptr
```

<a id="sym-1462253"></a>

## FMediaTicker::Init

Source/Runtime/Media/Private/MediaTicker.cpp, строка 32 · function

```
bool FMediaTicker::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1462254"></a>

## FMediaTicker::Run

Source/Runtime/Media/Private/MediaTicker.cpp, строка 38 · function

```
uint32 FMediaTicker::Run()
```

AST · строки 38–53

```
40 Цикл с условием — while (!Stopping)
42   Если (WakeupEvent->Wait() && !Stopping)
44     Вызывает TickTickables()
45     Если (!Stopping)
47       Вызывает FPlatformProcess::Sleep(0.005f)
52 Возвращает 0
```

<a id="sym-1462255"></a>

## FMediaTicker::Stop

Source/Runtime/Media/Private/MediaTicker.cpp, строка 56 · function

```
void FMediaTicker::Stop()
```

AST · строки 56–60

```
58 Записывает в Stopping значение true
59 Вызывает WakeupEvent->Trigger()
```

<a id="sym-1462256"></a>

## FMediaTicker::Exit

Source/Runtime/Media/Private/MediaTicker.cpp, строка 63 · function

```
void FMediaTicker::Exit()
```

AST · строки 63–66

```
64 Пустое тело функции.
```

<a id="sym-1462257"></a>

## FMediaTicker::AddTickable

Source/Runtime/Media/Private/MediaTicker.cpp, строка 72 · function

```
void FMediaTicker::AddTickable(const TSharedRef<IMediaTickable,ESPMode::ThreadSafe> & Tickable)
```

AST · строки 72–77

```
74 Объявляет — FScopeLock Lock(&CriticalSection);
75 Вызывает Tickables.AddUnique(Tickable)
76 Вызывает WakeupEvent->Trigger()
```

<a id="sym-1462258"></a>

## FMediaTicker::RemoveTickable

Source/Runtime/Media/Private/MediaTicker.cpp, строка 80 · function

```
void FMediaTicker::RemoveTickable(const TSharedRef<IMediaTickable,ESPMode::ThreadSafe> & Tickable)
```

AST · строки 80–84

```
82 Объявляет — FScopeLock Lock(&CriticalSection);
83 Вызывает Tickables.Remove(Tickable)
```

<a id="sym-1462259"></a>

## FMediaTicker::TickTickables

Source/Runtime/Media/Private/MediaTicker.cpp, строка 90 · function

```
void FMediaTicker::TickTickables()
```

AST · строки 90–125

```
92 Вызывает TickablesCopy.Reset()
94 Объявляет — FScopeLock Lock(&CriticalSection);
96 Цикл — for (int32 TickableIndex = Tickables.Num() - 1; TickableIndex >= 0; --TickableIndex)
98   Объявляет — TSharedPtr<IMediaTickable, ESPMode::ThreadSafe> Tickable = Tickables[TickableIndex].Pin();
100   Если (Tickable.IsValid())
102     Вызывает TickablesCopy.Add(Tickable)
104   Иначе
106     Вызывает Tickables.RemoveAtSwap(TickableIndex)
110 Если (Tickables.Num() == 0)
112   Вызывает WakeupEvent->Reset()
116 Цикл — for (int32 i=0; i < TickablesCopy.Num(); ++i)
118   Объявляет — TSharedPtr<IMediaTickable, ESPMode::ThreadSafe> Tickable = TickablesCopy[i].Pin();
120   Если (Tickable.IsValid())
122     Вызывает Tickable->TickTickable()
```

<a id="sym-1462260"></a>

## FMediaTicker::FMediaTicker

Source/Runtime/Media/Private/MediaTicker.h, строка 27 · prototype

```
FMediaTicker::FMediaTicker()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462251)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1462261"></a>

## FMediaTicker::~FMediaTicker

Source/Runtime/Media/Private/MediaTicker.h, строка 30 · prototype

```
FMediaTicker::~FMediaTicker()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462252)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1462262"></a>

## FMediaTicker::Init

Source/Runtime/Media/Private/MediaTicker.h, строка 36 · prototype

```
bool FMediaTicker::Init()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462253)

<a id="sym-1462263"></a>

## FMediaTicker::Run

Source/Runtime/Media/Private/MediaTicker.h, строка 37 · prototype

```
uint32 FMediaTicker::Run()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462254)

<a id="sym-1462264"></a>

## FMediaTicker::Stop

Source/Runtime/Media/Private/MediaTicker.h, строка 38 · prototype

```
void FMediaTicker::Stop()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462255)

<a id="sym-1462265"></a>

## FMediaTicker::Exit

Source/Runtime/Media/Private/MediaTicker.h, строка 39 · prototype

```
void FMediaTicker::Exit()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462256)

<a id="sym-1462266"></a>

## FMediaTicker::AddTickable

Source/Runtime/Media/Private/MediaTicker.h, строка 45 · prototype

```
void FMediaTicker::AddTickable(const TSharedRef<IMediaTickable,ESPMode::ThreadSafe> & Tickable)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462257)

<a id="sym-1462267"></a>

## FMediaTicker::RemoveTickable

Source/Runtime/Media/Private/MediaTicker.h, строка 46 · prototype

```
void FMediaTicker::RemoveTickable(const TSharedRef<IMediaTickable,ESPMode::ThreadSafe> & Tickable)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462258)

<a id="sym-1462268"></a>

## FMediaTicker::TickTickables

Source/Runtime/Media/Private/MediaTicker.h, строка 51 · prototype

```
void FMediaTicker::TickTickables()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462259)

Комментарий исходника

```
Tick all tickables.
```

<a id="sym-1462269"></a>

## IMediaAudioSample::GetBuffer

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 52 · prototype

```
const void * IMediaAudioSample::GetBuffer()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462270"></a>

## IMediaAudioSample::GetChannels

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 60 · prototype

```
uint32 IMediaAudioSample::GetChannels() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462271"></a>

## IMediaAudioSample::GetDuration

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 71 · prototype

```
FTimespan IMediaAudioSample::GetDuration() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462272"></a>

## IMediaAudioSample::GetFormat

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 79 · prototype

```
EMediaAudioSampleFormat IMediaAudioSample::GetFormat() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462273"></a>

## IMediaAudioSample::GetFrames

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 89 · prototype

```
uint32 IMediaAudioSample::GetFrames() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462274"></a>

## IMediaAudioSample::GetSampleRate

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 97 · prototype

```
uint32 IMediaAudioSample::GetSampleRate() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462275"></a>

## IMediaAudioSample::GetTime

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 107 · prototype

```
FMediaTimeStamp IMediaAudioSample::GetTime() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462276"></a>

## IMediaAudioSample::GetTimecode

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 115 · function

```
TOptional<FTimecode> IMediaAudioSample::GetTimecode() const
```

AST · строки 115–115

```
115 Возвращает TOptional<FTimecode>()
```

<a id="sym-1462277"></a>

## IMediaAudioSample::~IMediaAudioSample

Source/Runtime/Media/Public/IMediaAudioSample.h, строка 120 · prototype

```
IMediaAudioSample::~IMediaAudioSample()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462278"></a>

## IMediaBinarySample::GetData

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 26 · prototype

```
const void * IMediaBinarySample::GetData()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462279"></a>

## IMediaBinarySample::GetDuration

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 37 · prototype

```
FTimespan IMediaBinarySample::GetDuration() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462280"></a>

## IMediaBinarySample::GetSize

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 44 · prototype

```
uint32 IMediaBinarySample::GetSize() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462281"></a>

## IMediaBinarySample::GetTime

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 54 · prototype

```
FMediaTimeStamp IMediaBinarySample::GetTime() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462282"></a>

## IMediaBinarySample::GetTimecode

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 62 · function

```
TOptional<FTimecode> IMediaBinarySample::GetTimecode() const
```

AST · строки 62–62

```
62 Возвращает TOptional<FTimecode>()
```

<a id="sym-1462283"></a>

## IMediaBinarySample::GetGUID

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 71 · function

```
FGuid IMediaBinarySample::GetGUID() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FGuid()
```

<a id="sym-1462284"></a>

## IMediaBinarySample::~IMediaBinarySample

Source/Runtime/Media/Public/IMediaBinarySample.h, строка 76 · prototype

```
IMediaBinarySample::~IMediaBinarySample()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462285"></a>

## IMediaCache::QueryCacheState

Source/Runtime/Media/Public/IMediaCache.h, строка 52 · function

```
bool IMediaCache::QueryCacheState(EMediaCacheState State,TRangeSet<FTimespan> & OutTimeRanges) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1462286"></a>

## IMediaCache::GetSampleCount

Source/Runtime/Media/Public/IMediaCache.h, строка 63 · function

```
int32 IMediaCache::GetSampleCount(EMediaCacheState State) const
```

AST · строки 63–66

```
65 Возвращает 0
```

<a id="sym-1462287"></a>

## IMediaCache::~IMediaCache

Source/Runtime/Media/Public/IMediaCache.h, строка 71 · prototype

```
IMediaCache::~IMediaCache()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462288"></a>

## IMediaCaptureSupport::EnumerateAudioCaptureDevices

Source/Runtime/Media/Public/IMediaCaptureSupport.h, строка 86 · prototype

```
void IMediaCaptureSupport::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462289"></a>

## IMediaCaptureSupport::EnumerateVideoCaptureDevices

Source/Runtime/Media/Public/IMediaCaptureSupport.h, строка 94 · prototype

```
void IMediaCaptureSupport::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462290"></a>

## IMediaCaptureSupport::~IMediaCaptureSupport

Source/Runtime/Media/Public/IMediaCaptureSupport.h, строка 99 · prototype

```
IMediaCaptureSupport::~IMediaCaptureSupport()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462291"></a>

## IMediaClock::GetTimecode

Source/Runtime/Media/Public/IMediaClock.h, строка 24 · prototype

```
FTimespan IMediaClock::GetTimecode() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462292"></a>

## IMediaClock::IsTimecodeLocked

Source/Runtime/Media/Public/IMediaClock.h, строка 32 · prototype

```
bool IMediaClock::IsTimecodeLocked() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462293"></a>

## IMediaClock::AddSink

Source/Runtime/Media/Public/IMediaClock.h, строка 42 · prototype

```
void IMediaClock::AddSink(const TSharedRef<IMediaClockSink,ESPMode::ThreadSafe> & Sink)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462294"></a>

## IMediaClock::RemoveSink

Source/Runtime/Media/Public/IMediaClock.h, строка 50 · prototype

```
void IMediaClock::RemoveSink(const TSharedRef<IMediaClockSink,ESPMode::ThreadSafe> & Sink)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462295"></a>

## IMediaClock::~IMediaClock

Source/Runtime/Media/Public/IMediaClock.h, строка 55 · prototype

```
IMediaClock::~IMediaClock()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462296"></a>

## IMediaClockSink::TickFetch

Source/Runtime/Media/Public/IMediaClockSink.h, строка 47 · function

```
void IMediaClockSink::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-1462297"></a>

## IMediaClockSink::TickInput

Source/Runtime/Media/Public/IMediaClockSink.h, строка 59 · function

```
void IMediaClockSink::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 59–62

```
60 Пустое тело функции.
```

<a id="sym-1462298"></a>

## IMediaClockSink::TickOutput

Source/Runtime/Media/Public/IMediaClockSink.h, строка 71 · function

```
void IMediaClockSink::TickOutput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-1462299"></a>

## IMediaClockSink::TickRender

Source/Runtime/Media/Public/IMediaClockSink.h, строка 83 · function

```
void IMediaClockSink::TickRender(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 83–86

```
84 Пустое тело функции.
```

<a id="sym-1462300"></a>

## IMediaClockSink::~IMediaClockSink

Source/Runtime/Media/Public/IMediaClockSink.h, строка 91 · prototype

```
IMediaClockSink::~IMediaClockSink()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462301"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Media/Public/IMediaControls.h, строка 110 · prototype

```
ENUM_CLASS_FLAGS(EMediaStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1462302"></a>

## IMediaControls::CanControl

Source/Runtime/Media/Public/IMediaControls.h, строка 150 · prototype

```
bool IMediaControls::CanControl(EMediaControl Control) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462303"></a>

## IMediaControls::GetDuration

Source/Runtime/Media/Public/IMediaControls.h, строка 158 · prototype

```
FTimespan IMediaControls::GetDuration() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462304"></a>

## IMediaControls::GetRate

Source/Runtime/Media/Public/IMediaControls.h, строка 166 · prototype

```
float IMediaControls::GetRate() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462305"></a>

## IMediaControls::GetState

Source/Runtime/Media/Public/IMediaControls.h, строка 174 · prototype

```
EMediaState IMediaControls::GetState() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462306"></a>

## IMediaControls::GetStatus

Source/Runtime/Media/Public/IMediaControls.h, строка 181 · prototype

```
EMediaStatus IMediaControls::GetStatus() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462307"></a>

## IMediaControls::GetSupportedRates

Source/Runtime/Media/Public/IMediaControls.h, строка 190 · prototype

```
TRangeSet<float> IMediaControls::GetSupportedRates(EMediaRateThinning Thinning) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462308"></a>

## IMediaControls::GetTime

Source/Runtime/Media/Public/IMediaControls.h, строка 198 · prototype

```
FTimespan IMediaControls::GetTime() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462309"></a>

## IMediaControls::IsLooping

Source/Runtime/Media/Public/IMediaControls.h, строка 206 · prototype

```
bool IMediaControls::IsLooping() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462310"></a>

## IMediaControls::Seek

Source/Runtime/Media/Public/IMediaControls.h, строка 215 · prototype

```
bool IMediaControls::Seek(const FTimespan & Time)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462311"></a>

## IMediaControls::SetLooping

Source/Runtime/Media/Public/IMediaControls.h, строка 223 · prototype

```
bool IMediaControls::SetLooping(bool Looping)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462312"></a>

## IMediaControls::SetRate

Source/Runtime/Media/Public/IMediaControls.h, строка 237 · prototype

```
bool IMediaControls::SetRate(float Rate)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462313"></a>

## IMediaControls::SetBlockingPlaybackHint

Source/Runtime/Media/Public/IMediaControls.h, строка 246 · function

```
void IMediaControls::SetBlockingPlaybackHint(bool bFacadeWillUseBlockingPlayback)
```

AST · строки 246–248

```
247 Пустое тело функции.
```

<a id="sym-1462314"></a>

## IMediaControls::Seek

Source/Runtime/Media/Public/IMediaControls.h, строка 255 · function

```
bool IMediaControls::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

Возвращает результат Seek с аргументами InNewTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает Seek(InNewTime)
```

<a id="sym-1462315"></a>

## IMediaControls::Pause

Source/Runtime/Media/Public/IMediaControls.h, строка 270 · function

```
bool IMediaControls::Pause()
```

Возвращает результат SetRate с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает SetRate(0.0f)
```

<a id="sym-1462316"></a>

## IMediaControls::Play

Source/Runtime/Media/Public/IMediaControls.h, строка 283 · function

```
bool IMediaControls::Play()
```

Возвращает результат SetRate с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает SetRate(1.0f)
```

<a id="sym-1462317"></a>

## IMediaControls::Seek

Source/Runtime/Media/Public/IMediaControls.h, строка 297 · function

```
bool IMediaControls::Seek(const FTimespan & TimeOffset,EMediaSeekDirection Direction)
```

AST · строки 297–321

```
299 Объявляет — FTimespan SeekTime;
301 Выбор ветви — switch (Direction)
303   Ветка EMediaSeekDirection::Backward
304     Записывает в SeekTime значение GetTime() - TimeOffset
305     Выходит из ближайшего цикла или switch — break;
307   Ветка EMediaSeekDirection::Beginning
308     Записывает в SeekTime значение TimeOffset
309     Выходит из ближайшего цикла или switch — break;
311   Ветка EMediaSeekDirection::End
312     Записывает в SeekTime значение GetDuration() - TimeOffset
313     Выходит из ближайшего цикла или switch — break;
315   Ветка EMediaSeekDirection::Forward
316     Записывает в SeekTime значение GetTime() + TimeOffset
317     Выходит из ближайшего цикла или switch — break;
320 Возвращает Seek(SeekTime)
```

<a id="sym-1462318"></a>

## IMediaControls::GetPlaybackTimeRange

Source/Runtime/Media/Public/IMediaControls.h, строка 323 · function

```
TRange<FTimespan> IMediaControls::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

AST · строки 323–326

```
325 Возвращает TRange<FTimespan>(FTimespan(0), GetDuration())
```

<a id="sym-1462319"></a>

## IMediaControls::SetPlaybackTimeRange

Source/Runtime/Media/Public/IMediaControls.h, строка 328 · function

```
bool IMediaControls::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–331

```
330 Возвращает false
```

<a id="sym-1462320"></a>

## IMediaControls::~IMediaControls

Source/Runtime/Media/Public/IMediaControls.h, строка 336 · prototype

```
IMediaControls::~IMediaControls()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462321"></a>

## IMediaEventSink::ReceiveMediaEvent

Source/Runtime/Media/Public/IMediaEventSink.h, строка 83 · prototype

```
void IMediaEventSink::ReceiveMediaEvent(EMediaEvent Event)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462322"></a>

## IMediaEventSink::~IMediaEventSink

Source/Runtime/Media/Public/IMediaEventSink.h, строка 88 · prototype

```
IMediaEventSink::~IMediaEventSink()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462323"></a>

## IMediaMetadataItem::~IMediaMetadataItem

Source/Runtime/Media/Public/IMediaMetadataItem.h, строка 14 · prototype

```
IMediaMetadataItem::~IMediaMetadataItem()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462324"></a>

## IMediaMetadataItem::GetLanguageCode

Source/Runtime/Media/Public/IMediaMetadataItem.h, строка 21 · prototype

```
const FString & IMediaMetadataItem::GetLanguageCode() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462325"></a>

## IMediaMetadataItem::GetMimeType

Source/Runtime/Media/Public/IMediaMetadataItem.h, строка 29 · prototype

```
const FString & IMediaMetadataItem::GetMimeType() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462326"></a>

## IMediaMetadataItem::GetValue

Source/Runtime/Media/Public/IMediaMetadataItem.h, строка 34 · prototype

```
const FVariant & IMediaMetadataItem::GetValue() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462327"></a>

## IMediaModule::GetPlatformName

Source/Runtime/Media/Public/IMediaModule.h, строка 43 · prototype

```
FName IMediaModule::GetPlatformName(const FGuid & PlatformGuid) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462328"></a>

## IMediaModule::GetPlatformGuid

Source/Runtime/Media/Public/IMediaModule.h, строка 48 · prototype

```
FGuid IMediaModule::GetPlatformGuid(const FName & PlatformName) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462329"></a>

## IMediaModule::GetCaptureSupports

Source/Runtime/Media/Public/IMediaModule.h, строка 58 · prototype

```
const TArray<IMediaCaptureSupport * > & IMediaModule::GetCaptureSupports() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462330"></a>

## IMediaModule::RegisterCaptureSupport

Source/Runtime/Media/Public/IMediaModule.h, строка 66 · prototype

```
void IMediaModule::RegisterCaptureSupport(IMediaCaptureSupport & Support)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462331"></a>

## IMediaModule::UnregisterCaptureSupport

Source/Runtime/Media/Public/IMediaModule.h, строка 74 · prototype

```
void IMediaModule::UnregisterCaptureSupport(IMediaCaptureSupport & Support)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462332"></a>

## IMediaModule::GetPlayerFactories

Source/Runtime/Media/Public/IMediaModule.h, строка 86 · prototype

```
const TArray<IMediaPlayerFactory * > & IMediaModule::GetPlayerFactories() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462333"></a>

## IMediaModule::GetPlayerFactory

Source/Runtime/Media/Public/IMediaModule.h, строка 95 · prototype

```
IMediaPlayerFactory * IMediaModule::GetPlayerFactory(const FName & FactoryName) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462334"></a>

## IMediaModule::GetPlayerFactory

Source/Runtime/Media/Public/IMediaModule.h, строка 104 · prototype

```
IMediaPlayerFactory * IMediaModule::GetPlayerFactory(const FGuid & PlayerPluginGuid) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462335"></a>

## IMediaModule::RegisterPlayerFactory

Source/Runtime/Media/Public/IMediaModule.h, строка 112 · prototype

```
void IMediaModule::RegisterPlayerFactory(IMediaPlayerFactory & Factory)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462336"></a>

## IMediaModule::UnregisterPlayerFactory

Source/Runtime/Media/Public/IMediaModule.h, строка 120 · prototype

```
void IMediaModule::UnregisterPlayerFactory(IMediaPlayerFactory & Factory)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462337"></a>

## IMediaModule::SetPlayerLifecycleManagerDelegate

Source/Runtime/Media/Public/IMediaModule.h, строка 126 · prototype

```
void IMediaModule::SetPlayerLifecycleManagerDelegate(IMediaPlayerLifecycleManagerDelegate * Delegate)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462338"></a>

## IMediaModule::GetPlayerLifecycleManagerDelegate

Source/Runtime/Media/Public/IMediaModule.h, строка 131 · prototype

```
IMediaPlayerLifecycleManagerDelegate * IMediaModule::GetPlayerLifecycleManagerDelegate()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462339"></a>

## IMediaModule::CreateMediaPlayerInstanceID

Source/Runtime/Media/Public/IMediaModule.h, строка 136 · prototype

```
uint64 IMediaModule::CreateMediaPlayerInstanceID()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462340"></a>

## IMediaModule::GetClock

Source/Runtime/Media/Public/IMediaModule.h, строка 148 · prototype

```
IMediaClock & IMediaModule::GetClock()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462341"></a>

## IMediaModule::GetTicker

Source/Runtime/Media/Public/IMediaModule.h, строка 156 · prototype

```
IMediaTicker & IMediaModule::GetTicker()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462342"></a>

## IMediaModule::GetFrameStartTime

Source/Runtime/Media/Public/IMediaModule.h, строка 161 · prototype

```
double IMediaModule::GetFrameStartTime() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462343"></a>

## IMediaModule::GetOnTickPreEngineCompleted

Source/Runtime/Media/Public/IMediaModule.h, строка 168 · prototype

```
FSimpleMulticastDelegate & IMediaModule::GetOnTickPreEngineCompleted()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462344"></a>

## IMediaModule::LockToTimecode

Source/Runtime/Media/Public/IMediaModule.h, строка 178 · prototype

```
void IMediaModule::LockToTimecode(bool Locked)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462345"></a>

## IMediaModule::SetTimeSource

Source/Runtime/Media/Public/IMediaModule.h, строка 185 · prototype

```
void IMediaModule::SetTimeSource(const TSharedPtr<IMediaTimeSource,ESPMode::ThreadSafe> & NewTimeSource)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462346"></a>

## IMediaModule::GetTimeSource

Source/Runtime/Media/Public/IMediaModule.h, строка 193 · prototype

```
TSharedPtr<IMediaTimeSource,ESPMode::ThreadSafe> IMediaModule::GetTimeSource()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462347"></a>

## IMediaModule::TickPostEngine

Source/Runtime/Media/Public/IMediaModule.h, строка 200 · prototype

```
void IMediaModule::TickPostEngine()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462348"></a>

## IMediaModule::TickPostRender

Source/Runtime/Media/Public/IMediaModule.h, строка 207 · prototype

```
void IMediaModule::TickPostRender()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462349"></a>

## IMediaModule::TickPreEngine

Source/Runtime/Media/Public/IMediaModule.h, строка 214 · prototype

```
void IMediaModule::TickPreEngine()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462350"></a>

## IMediaModule::TickPreSlate

Source/Runtime/Media/Public/IMediaModule.h, строка 221 · prototype

```
void IMediaModule::TickPreSlate()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462351"></a>

## IMediaModule::~IMediaModule

Source/Runtime/Media/Public/IMediaModule.h, строка 226 · prototype

```
IMediaModule::~IMediaModule()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462352"></a>

## IMediaOptions::FDataContainer::~FDataContainer

Source/Runtime/Media/Public/IMediaOptions.h, строка 21 · prototype

```
IMediaOptions::FDataContainer::~FDataContainer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462353"></a>

## IMediaOptions::GetDesiredPlayerName

Source/Runtime/Media/Public/IMediaOptions.h, строка 29 · prototype

```
FName IMediaOptions::GetDesiredPlayerName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462354"></a>

## IMediaOptions::GetMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 38 · prototype

```
bool IMediaOptions::GetMediaOption(const FName & Key,bool DefaultValue) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462355"></a>

## IMediaOptions::GetMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 47 · prototype

```
double IMediaOptions::GetMediaOption(const FName & Key,double DefaultValue) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462356"></a>

## IMediaOptions::GetMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 56 · prototype

```
int64 IMediaOptions::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462357"></a>

## IMediaOptions::GetMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 65 · prototype

```
FString IMediaOptions::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462358"></a>

## IMediaOptions::GetMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 74 · prototype

```
FText IMediaOptions::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462359"></a>

## IMediaOptions::GetMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 84 · function

```
TSharedPtr<FDataContainer,ESPMode::ThreadSafe> IMediaOptions::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

AST · строки 84–87

```
86 Возвращает DefaultValue
```

<a id="sym-1462360"></a>

## IMediaOptions::HasMediaOption

Source/Runtime/Media/Public/IMediaOptions.h, строка 95 · prototype

```
bool IMediaOptions::HasMediaOption(const FName & Key) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462361"></a>

## IMediaOptions::ToUObject

Source/Runtime/Media/Public/IMediaOptions.h, строка 101 · prototype

```
const UObject * IMediaOptions::ToUObject() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462362"></a>

## IMediaOverlaySample::GetDuration

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 40 · prototype

```
FTimespan IMediaOverlaySample::GetDuration() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462363"></a>

## IMediaOverlaySample::GetPosition

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 48 · prototype

```
TOptional<FVector2D> IMediaOverlaySample::GetPosition() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462364"></a>

## IMediaOverlaySample::GetText

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 56 · prototype

```
FText IMediaOverlaySample::GetText() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462365"></a>

## IMediaOverlaySample::GetTime

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 65 · prototype

```
FMediaTimeStamp IMediaOverlaySample::GetTime() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462366"></a>

## IMediaOverlaySample::GetTimecode

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 73 · function

```
TOptional<FTimecode> IMediaOverlaySample::GetTimecode() const
```

AST · строки 73–73

```
73 Возвращает TOptional<FTimecode>()
```

<a id="sym-1462367"></a>

## IMediaOverlaySample::GetType

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 81 · prototype

```
EMediaOverlaySampleType IMediaOverlaySample::GetType() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462368"></a>

## IMediaOverlaySample::GetGUID

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 88 · function

```
FGuid IMediaOverlaySample::GetGUID() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FGuid()
```

<a id="sym-1462369"></a>

## IMediaOverlaySample::~IMediaOverlaySample

Source/Runtime/Media/Public/IMediaOverlaySample.h, строка 93 · prototype

```
IMediaOverlaySample::~IMediaOverlaySample()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462370"></a>

## IMediaPlayer::Close

Source/Runtime/Media/Public/IMediaPlayer.h, строка 53 · prototype

```
void IMediaPlayer::Close()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462371"></a>

## IMediaPlayer::GetCache

Source/Runtime/Media/Public/IMediaPlayer.h, строка 63 · prototype

```
IMediaCache & IMediaPlayer::GetCache()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462372"></a>

## IMediaPlayer::GetControls

Source/Runtime/Media/Public/IMediaPlayer.h, строка 73 · prototype

```
IMediaControls & IMediaPlayer::GetControls()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462373"></a>

## IMediaPlayer::GetInfo

Source/Runtime/Media/Public/IMediaPlayer.h, строка 81 · prototype

```
FString IMediaPlayer::GetInfo() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462374"></a>

## IMediaPlayer::GetPlayerPluginGUID

Source/Runtime/Media/Public/IMediaPlayer.h, строка 89 · prototype

```
FGuid IMediaPlayer::GetPlayerPluginGUID() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462375"></a>

## IMediaPlayer::GetSamples

Source/Runtime/Media/Public/IMediaPlayer.h, строка 99 · prototype

```
IMediaSamples & IMediaPlayer::GetSamples()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462376"></a>

## IMediaPlayer::GetStats

Source/Runtime/Media/Public/IMediaPlayer.h, строка 107 · prototype

```
FString IMediaPlayer::GetStats() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462377"></a>

## IMediaPlayer::GetTracks

Source/Runtime/Media/Public/IMediaPlayer.h, строка 117 · prototype

```
IMediaTracks & IMediaPlayer::GetTracks()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462378"></a>

## IMediaPlayer::GetUrl

Source/Runtime/Media/Public/IMediaPlayer.h, строка 124 · prototype

```
FString IMediaPlayer::GetUrl() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462379"></a>

## IMediaPlayer::GetView

Source/Runtime/Media/Public/IMediaPlayer.h, строка 134 · prototype

```
IMediaView & IMediaPlayer::GetView()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462380"></a>

## IMediaPlayer::Open

Source/Runtime/Media/Public/IMediaPlayer.h, строка 153 · prototype

```
bool IMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462381"></a>

## IMediaPlayer::Open

Source/Runtime/Media/Public/IMediaPlayer.h, строка 173 · prototype

```
bool IMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462382"></a>

## IMediaPlayer::Open

Source/Runtime/Media/Public/IMediaPlayer.h, строка 183 · function

```
bool IMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

Возвращает результат Open с аргументами Url, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает Open(Url, Options)
```

<a id="sym-1462383"></a>

## IMediaPlayer::GetMediaInfo

Source/Runtime/Media/Public/IMediaPlayer.h, строка 195 · function

```
FVariant IMediaPlayer::GetMediaInfo(FName InfoName) const
```

Возвращает результат FVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FVariant()
```

<a id="sym-1462384"></a>

## IMediaPlayer::GetMediaMetadata

Source/Runtime/Media/Public/IMediaPlayer.h, строка 212 · function

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> IMediaPlayer::GetMediaMetadata() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 212–215

```
214 Возвращает nullptr
```

<a id="sym-1462385"></a>

## IMediaPlayer::GetMediaName

Source/Runtime/Media/Public/IMediaPlayer.h, строка 228 · function

```
FText IMediaPlayer::GetMediaName() const
```

AST · строки 228–238

```
230 Объявляет — const FString Url = GetUrl();
232 Если (Url.IsEmpty())
234   Возвращает FText::GetEmpty()
237 Возвращает FText::FromString(FPaths::GetBaseFilename(Url))
```

<a id="sym-1462386"></a>

## IMediaPlayer::SetGuid

Source/Runtime/Media/Public/IMediaPlayer.h, строка 245 · function

```
void IMediaPlayer::SetGuid(const FGuid & Guid)
```

AST · строки 245–248

```
246 Пустое тело функции.
```

<a id="sym-1462387"></a>

## IMediaPlayer::SetNativeVolume

Source/Runtime/Media/Public/IMediaPlayer.h, строка 256 · function

```
bool IMediaPlayer::SetNativeVolume(float Volume)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–259

```
258 Возвращает false
```

<a id="sym-1462388"></a>

## IMediaPlayer::SetLastAudioRenderedSampleTime

Source/Runtime/Media/Public/IMediaPlayer.h, строка 266 · function

```
void IMediaPlayer::SetLastAudioRenderedSampleTime(FTimespan SampleTime)
```

AST · строки 266–269

```
267 Пустое тело функции.
```

<a id="sym-1462389"></a>

## IMediaPlayer::TickAudio

Source/Runtime/Media/Public/IMediaPlayer.h, строка 279 · function

```
void IMediaPlayer::TickAudio()
```

AST · строки 279–282

```
280 Пустое тело функции.
```

<a id="sym-1462390"></a>

## IMediaPlayer::TickFetch

Source/Runtime/Media/Public/IMediaPlayer.h, строка 294 · function

```
void IMediaPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 294–297

```
295 Пустое тело функции.
```

<a id="sym-1462391"></a>

## IMediaPlayer::TickInput

Source/Runtime/Media/Public/IMediaPlayer.h, строка 309 · function

```
void IMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 309–312

```
310 Пустое тело функции.
```

<a id="sym-1462392"></a>

## IMediaPlayer::FlushOnSeekStarted

Source/Runtime/Media/Public/IMediaPlayer.h, строка 319 · function

```
bool IMediaPlayer::FlushOnSeekStarted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 319–322

```
321 Возвращает false
```

<a id="sym-1462393"></a>

## IMediaPlayer::FlushOnSeekCompleted

Source/Runtime/Media/Public/IMediaPlayer.h, строка 329 · function

```
bool IMediaPlayer::FlushOnSeekCompleted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–332

```
331 Возвращает true
```

<a id="sym-1462394"></a>

## IMediaPlayer::GetPlayerFeatureFlag

Source/Runtime/Media/Public/IMediaPlayer.h, строка 345 · function

```
bool IMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 345–349

```
348 Возвращает false
```

<a id="sym-1462395"></a>

## IMediaPlayer::IAsyncResourceReleaseNotification::~IAsyncResourceReleaseNotification

Source/Runtime/Media/Public/IMediaPlayer.h, строка 354 · prototype

```
IMediaPlayer::IAsyncResourceReleaseNotification::~IAsyncResourceReleaseNotification()
```

Явное объявление · строки 354–354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462396"></a>

## IMediaPlayer::IAsyncResourceReleaseNotification::Signal

Source/Runtime/Media/Public/IMediaPlayer.h, строка 355 · prototype

```
void IMediaPlayer::IAsyncResourceReleaseNotification::Signal(uint32 ResourceFlags)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462397"></a>

## IMediaPlayer::SetAsyncResourceReleaseNotification

Source/Runtime/Media/Public/IMediaPlayer.h, строка 362 · function

```
bool IMediaPlayer::SetAsyncResourceReleaseNotification(IAsyncResourceReleaseNotificationRef AsyncDestructNotification)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 362–366

```
365 Возвращает false
```

<a id="sym-1462398"></a>

## IMediaPlayer::GetNewResourcesOnOpen

Source/Runtime/Media/Public/IMediaPlayer.h, строка 371 · function

```
uint32 IMediaPlayer::GetNewResourcesOnOpen() const
```

AST · строки 371–376

```
375 Возвращает 0
```

<a id="sym-1462399"></a>

## IMediaPlayer::RecordSourceOpenedEvent

Source/Runtime/Media/Public/IMediaPlayer.h, строка 380 · function

```
void IMediaPlayer::RecordSourceOpenedEvent() const
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-1462400"></a>

## IMediaPlayer::ShouldAutoRecordSourceOpenedEvent

Source/Runtime/Media/Public/IMediaPlayer.h, строка 386 · function

```
bool IMediaPlayer::ShouldAutoRecordSourceOpenedEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 386–386

```
386 Возвращает true
```

<a id="sym-1462401"></a>

## IMediaPlayer::~IMediaPlayer

Source/Runtime/Media/Public/IMediaPlayer.h, строка 392 · prototype

```
IMediaPlayer::~IMediaPlayer()
```

Явное объявление · строки 392–392

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462402"></a>

## IMediaPlayerFactory::CanPlayUrl

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 79 · prototype

```
bool IMediaPlayerFactory::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462403"></a>

## IMediaPlayerFactory::CreatePlayer

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 87 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IMediaPlayerFactory::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462404"></a>

## IMediaPlayerFactory::GetDisplayName

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 95 · prototype

```
FText IMediaPlayerFactory::GetDisplayName() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462405"></a>

## IMediaPlayerFactory::GetPlayerName

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 103 · prototype

```
FName IMediaPlayerFactory::GetPlayerName() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462406"></a>

## IMediaPlayerFactory::GetPlayerPluginGUID

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 111 · prototype

```
FGuid IMediaPlayerFactory::GetPlayerPluginGUID() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462407"></a>

## IMediaPlayerFactory::GetSupportedPlatforms

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 122 · prototype

```
const TArray<FString> & IMediaPlayerFactory::GetSupportedPlatforms() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462408"></a>

## IMediaPlayerFactory::SupportsFeature

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 130 · prototype

```
bool IMediaPlayerFactory::SupportsFeature(EMediaFeature Feature) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462409"></a>

## IMediaPlayerFactory::CanPlayUrl

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 141 · function

```
bool IMediaPlayerFactory::CanPlayUrl(const FString & Url,const IMediaOptions * Options) const
```

Возвращает результат CanPlayUrl с аргументами Url, Options, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает CanPlayUrl(Url, Options, nullptr, nullptr)
```

<a id="sym-1462410"></a>

## IMediaPlayerFactory::GetPlayabilityConfidenceScore

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 155 · function

```
int32 IMediaPlayerFactory::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 155–158

```
157 Возвращает CanPlayUrl(Url, Options, OutWarnings, OutErrors) ? 100 : 0
```

<a id="sym-1462411"></a>

## IMediaPlayerFactory::SupportsPlatform

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 167 · function

```
bool IMediaPlayerFactory::SupportsPlatform(const FString & PlatformName) const
```

AST · строки 167–170

```
169 Возвращает GetSupportedPlatforms().Contains(PlatformName)
```

<a id="sym-1462412"></a>

## IMediaPlayerFactory::~IMediaPlayerFactory

Source/Runtime/Media/Public/IMediaPlayerFactory.h, строка 175 · prototype

```
IMediaPlayerFactory::~IMediaPlayerFactory()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462413"></a>

## IMediaSamples::FetchAudio

Source/Runtime/Media/Public/IMediaSamples.h, строка 37 · function

```
bool IMediaSamples::FetchAudio(TRange<FTimespan> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-1462414"></a>

## IMediaSamples::FetchAudio

Source/Runtime/Media/Public/IMediaSamples.h, строка 41 · function

```
bool IMediaSamples::FetchAudio(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-1462415"></a>

## IMediaSamples::FetchCaption

Source/Runtime/Media/Public/IMediaSamples.h, строка 54 · function

```
bool IMediaSamples::FetchCaption(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1462416"></a>

## IMediaSamples::FetchCaption

Source/Runtime/Media/Public/IMediaSamples.h, строка 58 · function

```
bool IMediaSamples::FetchCaption(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-1462417"></a>

## IMediaSamples::FetchMetadata

Source/Runtime/Media/Public/IMediaSamples.h, строка 71 · function

```
bool IMediaSamples::FetchMetadata(TRange<FTimespan> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1462418"></a>

## IMediaSamples::FetchMetadata

Source/Runtime/Media/Public/IMediaSamples.h, строка 75 · function

```
bool IMediaSamples::FetchMetadata(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-1462419"></a>

## IMediaSamples::FetchSubtitle

Source/Runtime/Media/Public/IMediaSamples.h, строка 88 · function

```
bool IMediaSamples::FetchSubtitle(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1462420"></a>

## IMediaSamples::FetchSubtitle

Source/Runtime/Media/Public/IMediaSamples.h, строка 92 · function

```
bool IMediaSamples::FetchSubtitle(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-1462421"></a>

## IMediaSamples::FetchVideo

Source/Runtime/Media/Public/IMediaSamples.h, строка 105 · function

```
bool IMediaSamples::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1462422"></a>

## IMediaSamples::FetchVideo

Source/Runtime/Media/Public/IMediaSamples.h, строка 109 · function

```
bool IMediaSamples::FetchVideo(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-1462423"></a>

## IMediaSamples::FlushSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 115 · function

```
void IMediaSamples::FlushSamples()
```

AST · строки 115–118

```
116 Пустое тело функции.
```

<a id="sym-1462424"></a>

## IMediaSamples::SetSampleBufferSize

Source/Runtime/Media/Public/IMediaSamples.h, строка 121 · function

```
void IMediaSamples::SetSampleBufferSize(int32 BufferSize)
```

Границы Ctags · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1462425"></a>

## IMediaSamples::FetchBestVideoSampleForTimeRange

Source/Runtime/Media/Public/IMediaSamples.h, строка 130 · function

```
EFetchBestSampleResult IMediaSamples::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

AST · строки 130–133

```
132 Возвращает EFetchBestSampleResult::NotSupported
```

<a id="sym-1462426"></a>

## IMediaSamples::SetMinExpectedNextSequenceIndex

Source/Runtime/Media/Public/IMediaSamples.h, строка 134 · function

```
void IMediaSamples::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1462427"></a>

## IMediaSamples::PeekVideoSampleTime

Source/Runtime/Media/Public/IMediaSamples.h, строка 136 · prototype

```
bool IMediaSamples::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462428"></a>

## IMediaSamples::PeekVideoSampleTimeRanges

Source/Runtime/Media/Public/IMediaSamples.h, строка 138 · function

```
bool IMediaSamples::PeekVideoSampleTimeRanges(TArray<TRange<FMediaTimeStamp>> & TimeRange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1462429"></a>

## IMediaSamples::PeekAudioSampleTimeRanges

Source/Runtime/Media/Public/IMediaSamples.h, строка 139 · function

```
bool IMediaSamples::PeekAudioSampleTimeRanges(TArray<TRange<FMediaTimeStamp>> & TimeRange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–139

```
139 Возвращает false
```

<a id="sym-1462430"></a>

## IMediaSamples::DiscardVideoSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 141 · function

```
bool IMediaSamples::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1462431"></a>

## IMediaSamples::DiscardAudioSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 142 · function

```
bool IMediaSamples::DiscardAudioSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-1462432"></a>

## IMediaSamples::DiscardCaptionSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 143 · function

```
bool IMediaSamples::DiscardCaptionSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-1462433"></a>

## IMediaSamples::DiscardSubtitleSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 144 · function

```
bool IMediaSamples::DiscardSubtitleSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1462434"></a>

## IMediaSamples::DiscardMetadataSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 145 · function

```
bool IMediaSamples::DiscardMetadataSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-1462435"></a>

## IMediaSamples::PurgeOutdatedVideoSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 147 · function

```
uint32 IMediaSamples::PurgeOutdatedVideoSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

AST · строки 147–147

```
147 Возвращает 0
```

<a id="sym-1462436"></a>

## IMediaSamples::PurgeOutdatedCaptionSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 148 · function

```
uint32 IMediaSamples::PurgeOutdatedCaptionSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

AST · строки 148–148

```
148 Возвращает 0
```

<a id="sym-1462437"></a>

## IMediaSamples::PurgeOutdatedSubtitleSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 149 · function

```
uint32 IMediaSamples::PurgeOutdatedSubtitleSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

AST · строки 149–149

```
149 Возвращает 0
```

<a id="sym-1462438"></a>

## IMediaSamples::PurgeOutdatedMetadataSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 150 · function

```
uint32 IMediaSamples::PurgeOutdatedMetadataSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

AST · строки 150–150

```
150 Возвращает 0
```

<a id="sym-1462439"></a>

## IMediaSamples::CanReceiveVideoSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 152 · function

```
bool IMediaSamples::CanReceiveVideoSamples(uint32 Num) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–152

```
152 Возвращает true
```

<a id="sym-1462440"></a>

## IMediaSamples::CanReceiveAudioSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 153 · function

```
bool IMediaSamples::CanReceiveAudioSamples(uint32 Num) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–153

```
153 Возвращает true
```

<a id="sym-1462441"></a>

## IMediaSamples::CanReceiveSubtitleSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 154 · function

```
bool IMediaSamples::CanReceiveSubtitleSamples(uint32 Num) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-1462442"></a>

## IMediaSamples::CanReceiveCaptionSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 155 · function

```
bool IMediaSamples::CanReceiveCaptionSamples(uint32 Num) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–155

```
155 Возвращает true
```

<a id="sym-1462443"></a>

## IMediaSamples::CanReceiveMetadataSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 156 · function

```
bool IMediaSamples::CanReceiveMetadataSamples(uint32 Num) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–156

```
156 Возвращает true
```

<a id="sym-1462444"></a>

## IMediaSamples::NumAudioSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 158 · function

```
int32 IMediaSamples::NumAudioSamples() const
```

AST · строки 158–158

```
158 Возвращает -1
```

<a id="sym-1462445"></a>

## IMediaSamples::NumCaptionSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 159 · function

```
int32 IMediaSamples::NumCaptionSamples() const
```

AST · строки 159–159

```
159 Возвращает -1
```

<a id="sym-1462446"></a>

## IMediaSamples::NumMetadataSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 160 · function

```
int32 IMediaSamples::NumMetadataSamples() const
```

AST · строки 160–160

```
160 Возвращает -1
```

<a id="sym-1462447"></a>

## IMediaSamples::NumSubtitleSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 161 · function

```
int32 IMediaSamples::NumSubtitleSamples() const
```

AST · строки 161–161

```
161 Возвращает -1
```

<a id="sym-1462448"></a>

## IMediaSamples::NumVideoSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 162 · function

```
int32 IMediaSamples::NumVideoSamples() const
```

AST · строки 162–162

```
162 Возвращает -1
```

<a id="sym-1462449"></a>

## IMediaSamples::GetNumDroppedVideoSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 164 · function

```
uint32 IMediaSamples::GetNumDroppedVideoSamples(bool bInClearToZero)
```

AST · строки 164–164

```
164 Возвращает 0U
```

<a id="sym-1462450"></a>

## IMediaSamples::GetNumDroppedAudioSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 165 · function

```
uint32 IMediaSamples::GetNumDroppedAudioSamples(bool bInClearToZero)
```

AST · строки 165–165

```
165 Возвращает 0U
```

<a id="sym-1462451"></a>

## IMediaSamples::GetNumDroppedSubtitleSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 166 · function

```
uint32 IMediaSamples::GetNumDroppedSubtitleSamples(bool bInClearToZero)
```

AST · строки 166–166

```
166 Возвращает 0U
```

<a id="sym-1462452"></a>

## IMediaSamples::GetNumDroppedCaptionSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 167 · function

```
uint32 IMediaSamples::GetNumDroppedCaptionSamples(bool bInClearToZero)
```

AST · строки 167–167

```
167 Возвращает 0U
```

<a id="sym-1462453"></a>

## IMediaSamples::GetNumDroppedMetadataSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 168 · function

```
uint32 IMediaSamples::GetNumDroppedMetadataSamples(bool bInClearToZero)
```

AST · строки 168–168

```
168 Возвращает 0U
```

<a id="sym-1462454"></a>

## IMediaSamples::~IMediaSamples

Source/Runtime/Media/Public/IMediaSamples.h, строка 173 · prototype

```
IMediaSamples::~IMediaSamples()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462455"></a>

## MediaTextureSampleFormat::EnumToString

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 136 · prototype

```
const TCHAR * MediaTextureSampleFormat::EnumToString(const EMediaTextureSampleFormat InSampleFormat)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462200)

<a id="sym-1462456"></a>

## MediaTextureSampleFormat::IsBlockCompressedFormat

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 138 · function

```
bool MediaTextureSampleFormat::IsBlockCompressedFormat(EMediaTextureSampleFormat InSampleFormat)
```

AST · строки 138–152

```
140 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
141 Выбор ветви — switch (InSampleFormat)
143   Ветка EMediaTextureSampleFormat::DXT1
144   Ветка EMediaTextureSampleFormat::DXT5
145   Ветка EMediaTextureSampleFormat::BC4
146   Ветка EMediaTextureSampleFormat::YCoCg_DXT5
147   Ветка EMediaTextureSampleFormat::YCoCg_DXT5_Alpha_BC4
148     Возвращает true
150 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
151 Возвращает false
```

<a id="sym-1462457"></a>

## FMediaTextureTilingDescription::IsValid

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 162 · function

```
bool FMediaTextureTilingDescription::IsValid() const
```

AST · строки 162–165

```
164 Возвращает TileNum.X > 0 && TileNum.Y > 0 && TileSize.X > 0 && TileSize.Y > 0
```

<a id="sym-1462458"></a>

## IMediaTextureSample::GetBuffer

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 215 · prototype

```
const void * IMediaTextureSample::GetBuffer()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462459"></a>

## IMediaTextureSample::GetDim

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 226 · prototype

```
FIntPoint IMediaTextureSample::GetDim() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462460"></a>

## IMediaTextureSample::GetNumMips

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 234 · function

```
uint8 IMediaTextureSample::GetNumMips() const
```

AST · строки 234–237

```
236 Возвращает 1
```

<a id="sym-1462461"></a>

## IMediaTextureSample::GetTilingDescription

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 245 · function

```
FMediaTextureTilingDescription IMediaTextureSample::GetTilingDescription() const
```

Возвращает результат FMediaTextureTilingDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FMediaTextureTilingDescription()
```

<a id="sym-1462462"></a>

## IMediaTextureSample::GetDuration

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 259 · prototype

```
FTimespan IMediaTextureSample::GetDuration() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462463"></a>

## IMediaTextureSample::GetFormat

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 267 · prototype

```
EMediaTextureSampleFormat IMediaTextureSample::GetFormat() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462464"></a>

## IMediaTextureSample::GetOutputDim

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 278 · prototype

```
FIntPoint IMediaTextureSample::GetOutputDim() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462465"></a>

## IMediaTextureSample::GetStride

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 286 · prototype

```
uint32 IMediaTextureSample::GetStride() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462466"></a>

## IMediaTextureSample::ShouldApplyColorConversion

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 292 · function

```
bool IMediaTextureSample::ShouldApplyColorConversion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 292–292

```
292 Возвращает true
```

<a id="sym-1462467"></a>

## IMediaTextureSample::GetTexture

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 302 · prototype

```
FRHITexture * IMediaTextureSample::GetTexture() const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462468"></a>

## IMediaTextureSample::GetMediaTextureSampleConverter

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 309 · function

```
IMediaTextureSampleConverter * IMediaTextureSample::GetMediaTextureSampleConverter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 309–312

```
311 Возвращает nullptr
```

<a id="sym-1462469"></a>

## IMediaTextureSample::GetMediaTextureSampleColorConverter

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 319 · function

```
IMediaTextureSampleColorConverter * IMediaTextureSample::GetMediaTextureSampleColorConverter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 319–322

```
321 Возвращает nullptr
```

<a id="sym-1462470"></a>

## IMediaTextureSample::GetIntermediateTargetCreateFlagsHint

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 329 · function

```
ETextureCreateFlags IMediaTextureSample::GetIntermediateTargetCreateFlagsHint() const
```

AST · строки 329–332

```
331 Возвращает static_cast<ETextureCreateFlags>(0)
```

<a id="sym-1462471"></a>

## IMediaTextureSample::GetTime

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 344 · prototype

```
FMediaTimeStamp IMediaTextureSample::GetTime() const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462472"></a>

## IMediaTextureSample::GetTimecode

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 352 · function

```
TOptional<FTimecode> IMediaTextureSample::GetTimecode() const
```

AST · строки 352–352

```
352 Возвращает TOptional<FTimecode>()
```

<a id="sym-1462473"></a>

## IMediaTextureSample::GetFramerate

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 361 · function

```
TOptional<FFrameRate> IMediaTextureSample::GetFramerate() const
```

AST · строки 361–361

```
361 Возвращает TOptional<FFrameRate>()
```

<a id="sym-1462474"></a>

## IMediaTextureSample::IsCacheable

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 371 · prototype

```
bool IMediaTextureSample::IsCacheable() const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462475"></a>

## IMediaTextureSample::IsOutputSrgb

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 378 · prototype

```
bool IMediaTextureSample::IsOutputSrgb() const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462476"></a>

## IMediaTextureSample::GetOrientation

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 385 · function

```
EMediaOrientation IMediaTextureSample::GetOrientation() const
```

AST · строки 385–388

```
387 Возвращает EMediaOrientation::Original
```

<a id="sym-1462477"></a>

## IMediaTextureSample::GetAspectRatio

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 395 · function

```
double IMediaTextureSample::GetAspectRatio() const
```

AST · строки 395–399

```
397 Объявляет — FIntPoint OutputDim = GetOutputDim();
398 Возвращает (double)OutputDim.X / (double)OutputDim.Y
```

<a id="sym-1462478"></a>

## IMediaTextureSample::IsExternalImage

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 404 · function

```
bool IMediaTextureSample::IsExternalImage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 404–407

```
406 Возвращает false
```

<a id="sym-1462479"></a>

## IMediaTextureSample::GetScaleRotation

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 417 · function

```
FLinearColor IMediaTextureSample::GetScaleRotation() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-1462480"></a>

## IMediaTextureSample::GetOffset

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 430 · function

```
FLinearColor IMediaTextureSample::GetOffset() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-1462481"></a>

## IMediaTextureSample::GetYUVToRGBMatrix

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 442 · function

```
const FMatrix & IMediaTextureSample::GetYUVToRGBMatrix() const
```

Границы Ctags · строки 442–445

```
444 Возвращает MediaShaders::YuvToRgbRec709Scaled
```

<a id="sym-1462482"></a>

## IMediaTextureSample::GetFullRange

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 450 · function

```
bool IMediaTextureSample::GetFullRange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 450–453

```
452 Возвращает false
```

<a id="sym-1462483"></a>

## IMediaTextureSample::GetSampleToRGBMatrix

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 460 · function

```
FMatrix44f IMediaTextureSample::GetSampleToRGBMatrix() const
```

AST · строки 460–478

```
462 Объявляет — FMatrix Pre = FMatrix::Identity;
463 Объявляет — FVector Off;
464 Выбор ветви — switch (GetFormat())
466   Ветка EMediaTextureSampleFormat::R4FL
466     Записывает в Off значение MediaShaders::YUVOffsetFloat
466     Выходит из ближайшего цикла или switch — break;
467   Ветка EMediaTextureSampleFormat::Y416
468   Ветка EMediaTextureSampleFormat::P010
469   Ветка EMediaTextureSampleFormat::ShortYUY2
470   Ветка EMediaTextureSampleFormat::YUVv216
470     Записывает в Off значение MediaShaders::YUVOffset16bits
470     Выходит из ближайшего цикла или switch — break;
471   Ветка EMediaTextureSampleFormat::YUVv210
471     Записывает в Off значение MediaShaders::YUVOffset10bits
471     Выходит из ближайшего цикла или switch — break;
472   Ветка default
472     Записывает в Off значение MediaShaders::YUVOffset8bits
472     Выходит из ближайшего цикла или switch — break;
474 Записывает в Pre.M[0][3] значение -Off.X
475 Записывает в Pre.M[1][3] значение -Off.Y
476 Записывает в Pre.M[2][3] значение -Off.Z
477 Возвращает FMatrix44f(MediaShaders::YuvToRgbRec709Scaled * Pre)
```

<a id="sym-1462484"></a>

## IMediaTextureSample::GetSourceColorSpace

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 483 · function

```
const UE::Color::FColorSpace & IMediaTextureSample::GetSourceColorSpace() const
```

Возвращает результат UE::Color::FColorSpace::GetSRGB без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 483–486

```
485 Возвращает UE::Color::FColorSpace::GetSRGB()
```

<a id="sym-1462485"></a>

## IMediaTextureSample::GetGamutToXYZMatrix

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 489 · function

```
FMatrix44d IMediaTextureSample::GetGamutToXYZMatrix() const
```

AST · строки 489–492

```
491 Возвращает FMatrix44d(GamutToXYZMatrix(EDisplayColorGamut::sRGB_D65))
```

<a id="sym-1462486"></a>

## IMediaTextureSample::GetWhitePoint

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 495 · function

```
FVector2d IMediaTextureSample::GetWhitePoint() const
```

Возвращает результат UE::Color::GetWhitePoint с аргументами UE::Color::EWhitePoint::CIE1931_D65. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает UE::Color::GetWhitePoint(UE::Color::EWhitePoint::CIE1931_D65)
```

<a id="sym-1462487"></a>

## IMediaTextureSample::GetDisplayPrimaryRed

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 501 · function

```
FVector2d IMediaTextureSample::GetDisplayPrimaryRed() const
```

Возвращает результат FVector2d с аргументами 0.64, 0.33. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает FVector2d(0.64, 0.33)
```

<a id="sym-1462488"></a>

## IMediaTextureSample::GetDisplayPrimaryGreen

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 507 · function

```
FVector2d IMediaTextureSample::GetDisplayPrimaryGreen() const
```

Возвращает результат FVector2d с аргументами 0.30, 0.60. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает FVector2d(0.30, 0.60)
```

<a id="sym-1462489"></a>

## IMediaTextureSample::GetDisplayPrimaryBlue

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 513 · function

```
FVector2d IMediaTextureSample::GetDisplayPrimaryBlue() const
```

Возвращает результат FVector2d с аргументами 0.15, 0.06. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает FVector2d(0.15, 0.06)
```

<a id="sym-1462490"></a>

## IMediaTextureSample::GetChromaticAdapationMethod

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 521 · function

```
UE::Color::EChromaticAdaptationMethod IMediaTextureSample::GetChromaticAdapationMethod() const
```

AST · строки 521–524

```
523 Возвращает UE::Color::DEFAULT_CHROMATIC_ADAPTATION_METHOD
```

<a id="sym-1462491"></a>

## IMediaTextureSample::GetEncodingType

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 529 · function

```
UE::Color::EEncoding IMediaTextureSample::GetEncodingType() const
```

AST · строки 529–532

```
531 Возвращает IsOutputSrgb() ? UE::Color::EEncoding::sRGB : UE::Color::EEncoding::Linear
```

<a id="sym-1462492"></a>

## IMediaTextureSample::GetHDRNitsNormalizationFactor

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 547 · function

```
float IMediaTextureSample::GetHDRNitsNormalizationFactor() const
```

AST · строки 547–550

```
549 Возвращает 1.0f
```

<a id="sym-1462493"></a>

## IMediaTextureSample::GetDisplayMasteringLuminance

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 555 · function

```
bool IMediaTextureSample::GetDisplayMasteringLuminance(float & OutMin,float & OutMax) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 555–558

```
557 Возвращает false
```

<a id="sym-1462494"></a>

## IMediaTextureSample::GetDisplayMasteringColorSpace

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 563 · function

```
TOptional<UE::Color::FColorSpace> IMediaTextureSample::GetDisplayMasteringColorSpace() const
```

AST · строки 563–566

```
565 Возвращает TOptional<UE::Color::FColorSpace>()
```

<a id="sym-1462495"></a>

## IMediaTextureSample::GetMaxLuminanceLevels

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 571 · function

```
bool IMediaTextureSample::GetMaxLuminanceLevels(uint16 & OutCLL,uint16 & OutFALL) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 571–574

```
573 Возвращает false
```

<a id="sym-1462496"></a>

## IMediaTextureSample::GetToneMapMethod

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 579 · function

```
MediaShaders::EToneMapMethod IMediaTextureSample::GetToneMapMethod() const
```

AST · строки 579–582

```
581 Возвращает MediaShaders::EToneMapMethod::None
```

<a id="sym-1462497"></a>

## IMediaTextureSample::Reset

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 587 · function

```
void IMediaTextureSample::Reset()
```

AST · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-1462498"></a>

## IMediaTextureSample::~IMediaTextureSample

Source/Runtime/Media/Public/IMediaTextureSample.h, строка 592 · prototype

```
IMediaTextureSample::~IMediaTextureSample()
```

Явное объявление · строки 592–592

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462499"></a>

## IMediaTextureSampleConverter::~IMediaTextureSampleConverter

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 17 · prototype

```
IMediaTextureSampleConverter::~IMediaTextureSampleConverter()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462500"></a>

## IMediaTextureSampleConverter::GetConverterInfoFlags

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 32 · function

```
uint32 IMediaTextureSampleConverter::GetConverterInfoFlags() const
```

AST · строки 32–35

```
34 Возвращает ConverterInfoFlags_Default
```

<a id="sym-1462501"></a>

## IMediaTextureSampleConverter::Convert

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 37 · prototype

```
bool IMediaTextureSampleConverter::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462502"></a>

## IMediaTextureSampleConverter::Convert

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 40 · function

```
bool IMediaTextureSampleConverter::Convert(FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 40–43

```
42 Возвращает Convert(FRHICommandListImmediate::Get(), InDstTexture, Hints)
```

<a id="sym-1462503"></a>

## IMediaTextureSampleColorConverter::~IMediaTextureSampleColorConverter

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 52 · prototype

```
IMediaTextureSampleColorConverter::~IMediaTextureSampleColorConverter()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462504"></a>

## IMediaTextureSampleColorConverter::ApplyColorConversion

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 58 · prototype

```
bool IMediaTextureSampleColorConverter::ApplyColorConversion(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InSrcTexture,FTextureRHIRef & InDstTexture)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462505"></a>

## IMediaTextureSampleColorConverter::ApplyColorConversion

Source/Runtime/Media/Public/IMediaTextureSampleConverter.h, строка 61 · function

```
bool IMediaTextureSampleColorConverter::ApplyColorConversion(FTextureRHIRef & InSrcTexture,FTextureRHIRef & InDstTexture)
```

AST · строки 61–64

```
63 Возвращает ApplyColorConversion(FRHICommandListImmediate::Get(), InSrcTexture, InDstTexture)
```

<a id="sym-1462506"></a>

## IMediaTickable::TickTickable

Source/Runtime/Media/Public/IMediaTickable.h, строка 14 · prototype

```
void IMediaTickable::TickTickable()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462507"></a>

## IMediaTickable::~IMediaTickable

Source/Runtime/Media/Public/IMediaTickable.h, строка 19 · prototype

```
IMediaTickable::~IMediaTickable()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462508"></a>

## IMediaTicker::AddTickable

Source/Runtime/Media/Public/IMediaTicker.h, строка 23 · prototype

```
void IMediaTicker::AddTickable(const TSharedRef<IMediaTickable,ESPMode::ThreadSafe> & Tickable)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462509"></a>

## IMediaTicker::RemoveTickable

Source/Runtime/Media/Public/IMediaTicker.h, строка 31 · prototype

```
void IMediaTicker::RemoveTickable(const TSharedRef<IMediaTickable,ESPMode::ThreadSafe> & Tickable)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462510"></a>

## IMediaTicker::~IMediaTicker

Source/Runtime/Media/Public/IMediaTicker.h, строка 36 · prototype

```
IMediaTicker::~IMediaTicker()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462511"></a>

## FMediaTimeStamp::FMediaTimeStamp

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 30 · function

```
FMediaTimeStamp::FMediaTimeStamp()
```

AST · строки 30–31

```
30 Инициализирует — : Time(FTimespan::MinValue())
31 Пустое тело функции.
```

<a id="sym-1462512"></a>

## FMediaTimeStamp::FMediaTimeStamp

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 32 · function

```
FMediaTimeStamp::FMediaTimeStamp(const FTimespan & InTime)
```

AST · строки 32–33

```
32 Инициализирует — : Time(InTime)
33 Пустое тело функции.
```

<a id="sym-1462513"></a>

## FMediaTimeStamp::FMediaTimeStamp

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 34 · function

```
FMediaTimeStamp::FMediaTimeStamp(const FTimespan & InTime,int64 InSequenceValue)
```

AST · строки 34–38

```
35 Инициализирует — : Time(InTime) , SequenceIndex(GetSequenceIndex(InSequenceValue)) , LoopIndex(GetLoopIndex(InSequenceValue))
38 Пустое тело функции.
```

<a id="sym-1462514"></a>

## FMediaTimeStamp::FMediaTimeStamp

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 39 · function

```
FMediaTimeStamp::FMediaTimeStamp(const FTimespan & InTime,int32 InSequenceIndex,int32 InLoopIndex)
```

AST · строки 39–43

```
40 Инициализирует — : Time(InTime) , SequenceIndex(InSequenceIndex) , LoopIndex(InLoopIndex)
43 Пустое тело функции.
```

<a id="sym-1462515"></a>

## FMediaTimeStamp::Invalidate

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 45 · function

```
void FMediaTimeStamp::Invalidate()
```

AST · строки 45–48

```
47 Записывает в Time значение FTimespan::MinValue()
```

<a id="sym-1462516"></a>

## FMediaTimeStamp::IsValid

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 49 · function

```
bool FMediaTimeStamp::IsValid() const
```

AST · строки 49–52

```
51 Возвращает Time != FTimespan::MinValue()
```

<a id="sym-1462517"></a>

## FMediaTimeStamp::operator ==

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 54 · function

```
bool FMediaTimeStamp::operator ==(const FMediaTimeStamp & Other) const
```

AST · строки 54–57

```
56 Возвращает SequenceIndex == Other.SequenceIndex && LoopIndex == Other.LoopIndex && Time == Other.Time
```

<a id="sym-1462518"></a>

## FMediaTimeStamp::operator !=

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 58 · function

```
bool FMediaTimeStamp::operator !=(const FMediaTimeStamp & Other) const
```

AST · строки 58–61

```
60 Возвращает SequenceIndex != Other.SequenceIndex || LoopIndex != Other.LoopIndex || Time != Other.Time
```

<a id="sym-1462519"></a>

## FMediaTimeStamp::operator <

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 62 · function

```
bool FMediaTimeStamp::operator <(const FMediaTimeStamp & Other) const
```

AST · строки 62–67

```
64 Возвращает (GetSequenceIndex() < Other.GetSequenceIndex()) || (GetSequenceIndex() == Other.GetSequenceIndex() && GetLoopIndex() < Other.GetLoopIndex()) || (GetSequenceIndex() == Other.GetSequenceIndex() && GetLoopIndex() == Other.GetLoopIndex() && GetTime() < Other.GetTime())
```

<a id="sym-1462520"></a>

## FMediaTimeStamp::operator <=

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 68 · function

```
bool FMediaTimeStamp::operator <=(const FMediaTimeStamp & Other) const
```

AST с фрагментами · строки 68–71

```
70 Возвращает this->operator==(Other) || this->operator<(Other)
```

<a id="sym-1462521"></a>

## FMediaTimeStamp::operator >

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 72 · function

```
bool FMediaTimeStamp::operator >(const FMediaTimeStamp & Other) const
```

AST с фрагментами · строки 72–75

```
74 Возвращает !this->operator<=(Other)
```

<a id="sym-1462522"></a>

## FMediaTimeStamp::operator >=

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 76 · function

```
bool FMediaTimeStamp::operator >=(const FMediaTimeStamp & Other) const
```

AST с фрагментами · строки 76–79

```
78 Возвращает !this->operator<(Other)
```

<a id="sym-1462523"></a>

## FMediaTimeStamp::SetTimeAndIndexValue

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 81 · function

```
FMediaTimeStamp & FMediaTimeStamp::SetTimeAndIndexValue(const FTimespan & InTime,int64 InIndexValue)
```

Границы Ctags · строки 81–87

```
83 Записывает в Time значение InTime
84 Записывает в SequenceIndex значение GetSequenceIndex(InIndexValue)
85 Записывает в LoopIndex значение GetLoopIndex(InIndexValue)
86 Возвращает *this
```

<a id="sym-1462524"></a>

## FMediaTimeStamp::SetTime

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 88 · function

```
FMediaTimeStamp & FMediaTimeStamp::SetTime(const FTimespan & InTime)
```

Границы Ctags · строки 88–92

```
90 Записывает в Time значение InTime
91 Возвращает *this
```

<a id="sym-1462525"></a>

## FMediaTimeStamp::SetSequenceIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 94 · function

```
FMediaTimeStamp & FMediaTimeStamp::SetSequenceIndex(int32 InSequenceIndex)
```

Границы Ctags · строки 94–98

```
96 Записывает в SequenceIndex значение InSequenceIndex
97 Возвращает *this
```

<a id="sym-1462526"></a>

## FMediaTimeStamp::SetLoopIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 99 · function

```
FMediaTimeStamp & FMediaTimeStamp::SetLoopIndex(int32 InLoopIndex)
```

Границы Ctags · строки 99–103

```
101 Записывает в LoopIndex значение InLoopIndex
102 Возвращает *this
```

<a id="sym-1462527"></a>

## FMediaTimeStamp::GetTime

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 105 · function

```
const FTimespan & FMediaTimeStamp::GetTime() const
```

Границы Ctags · строки 105–108

```
107 Возвращает Time
```

<a id="sym-1462528"></a>

## FMediaTimeStamp::GetIndexValue

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 109 · function

```
int64 FMediaTimeStamp::GetIndexValue() const
```

AST · строки 109–112

```
111 Возвращает (int64)(((uint64)SequenceIndex << 32) | (uint32)LoopIndex)
```

<a id="sym-1462529"></a>

## FMediaTimeStamp::AdjustLoopIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 114 · function

```
FMediaTimeStamp & FMediaTimeStamp::AdjustLoopIndex(int32 Add)
```

Границы Ctags · строки 114–118

```
116 Обновляет LoopIndex операцией += с Add
117 Возвращает *this
```

<a id="sym-1462530"></a>

## FMediaTimeStamp::GetSequenceIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 120 · function

```
int32 FMediaTimeStamp::GetSequenceIndex() const
```

AST · строки 120–123

```
122 Возвращает SequenceIndex
```

<a id="sym-1462531"></a>

## FMediaTimeStamp::GetLoopIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 125 · function

```
int32 FMediaTimeStamp::GetLoopIndex() const
```

AST · строки 125–128

```
127 Возвращает LoopIndex
```

<a id="sym-1462532"></a>

## FMediaTimeStamp::MakeIndexValue

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 131 · function

```
int64 FMediaTimeStamp::MakeIndexValue(int32 InSequenceIndex,int32 InLoopIndex)
```

AST · строки 131–134

```
133 Возвращает (int64)(((uint64)InSequenceIndex << 32) | (uint64)InLoopIndex)
```

<a id="sym-1462533"></a>

## FMediaTimeStamp::GetSequenceIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 136 · function

```
int32 FMediaTimeStamp::GetSequenceIndex(int64 InSequenceIndex)
```

AST · строки 136–139

```
138 Возвращает static_cast<int32>(InSequenceIndex >> 32)
```

<a id="sym-1462534"></a>

## FMediaTimeStamp::GetLoopIndex

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 141 · function

```
int32 FMediaTimeStamp::GetLoopIndex(int64 InSequenceIndex)
```

AST · строки 141–144

```
143 Возвращает static_cast<int32>(((uint64)InSequenceIndex) & 0xffffffff)
```

<a id="sym-1462535"></a>

## FMediaTimeStamp::operator +

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 146 · function

```
FMediaTimeStamp FMediaTimeStamp::operator +(const FTimespan & Other) const
```

Возвращает результат FMediaTimeStamp с аргументами Time + Other, SequenceIndex, LoopIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FMediaTimeStamp(Time + Other, SequenceIndex, LoopIndex)
```

<a id="sym-1462536"></a>

## FMediaTimeStamp::operator -

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 150 · function

```
FMediaTimeStamp FMediaTimeStamp::operator -(const FTimespan & Other) const
```

Возвращает результат FMediaTimeStamp с аргументами Time - Other, SequenceIndex, LoopIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FMediaTimeStamp(Time - Other, SequenceIndex, LoopIndex)
```

<a id="sym-1462537"></a>

## FMediaTimeStamp::operator -

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 155 · function

```
FMediaTimeStamp FMediaTimeStamp::operator -(const FMediaTimeStamp & Other) const
```

AST · строки 155–169

```
157 Если (Other.SequenceIndex == SequenceIndex && Other.LoopIndex == LoopIndex)
159   Возвращает FMediaTimeStamp(Time - Other.Time, MAX_int32, MAX_int32)
161 Иначе
161   Если (Other.SequenceIndex <= SequenceIndex || Other.LoopIndex <= LoopIndex)
163     Возвращает FMediaTimeStamp(FTimespan::MaxValue(), MAX_int32, MAX_int32)
165   Иначе
167     Возвращает FMediaTimeStamp(FTimespan::MinValue(), MAX_int32, MAX_int32)
```

<a id="sym-1462538"></a>

## FMediaTimeStamp::operator +=

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 171 · function

```
FMediaTimeStamp & FMediaTimeStamp::operator +=(const FTimespan & Other)
```

Границы Ctags · строки 171–175

```
173 Обновляет Time операцией += с Other
174 Возвращает *this
```

<a id="sym-1462539"></a>

## FMediaTimeStamp::operator -=

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 176 · function

```
FMediaTimeStamp & FMediaTimeStamp::operator -=(const FTimespan & Other)
```

Границы Ctags · строки 176–180

```
178 Обновляет Time операцией -= с Other
179 Возвращает *this
```

<a id="sym-1462540"></a>

## FMediaTimeStamp::operator -=

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 182 · function

```
FMediaTimeStamp & FMediaTimeStamp::operator -=(const FMediaTimeStamp & Other)
```

Границы Ctags · строки 182–188

```
184 Обновляет Time операцией -= с Other.Time
185 Записывает в SequenceIndex значение MAX_int32
186 Записывает в LoopIndex значение MAX_int32
187 Возвращает *this
```

<a id="sym-1462541"></a>

## FMediaTimeStampSample::FMediaTimeStampSample

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 199 · function

```
FMediaTimeStampSample::FMediaTimeStampSample()
```

AST · строки 199–199

```
199 Инициализирует — : SampledAtTime(-1.0)
199 Пустое тело функции.
```

<a id="sym-1462542"></a>

## FMediaTimeStampSample::FMediaTimeStampSample

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 200 · function

```
FMediaTimeStampSample::FMediaTimeStampSample(const FMediaTimeStamp & InTimeStamp,double InSampledAtTime)
```

AST · строки 200–200

```
200 Инициализирует — : TimeStamp(InTimeStamp), SampledAtTime(InSampledAtTime)
200 Пустое тело функции.
```

<a id="sym-1462543"></a>

## FMediaTimeStampSample::Invalidate

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 202 · function

```
void FMediaTimeStampSample::Invalidate()
```

AST · строки 202–202

```
202 Вызывает TimeStamp.Invalidate()
202 Записывает в SampledAtTime значение -1.0
```

<a id="sym-1462544"></a>

## FMediaTimeStampSample::IsValid

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 203 · function

```
bool FMediaTimeStampSample::IsValid() const
```

Возвращает результат TimeStamp.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает TimeStamp.IsValid()
```

<a id="sym-1462545"></a>

## IMediaTimeSource::GetTimecode

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 221 · prototype

```
FTimespan IMediaTimeSource::GetTimecode()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462546"></a>

## IMediaTimeSource::~IMediaTimeSource

Source/Runtime/Media/Public/IMediaTimeSource.h, строка 226 · prototype

```
IMediaTimeSource::~IMediaTimeSource()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462547"></a>

## IMediaTracks::GetTrackDuration

Source/Runtime/Media/Public/IMediaTracks.h, строка 106 · function

```
TOptional<FTimespan> IMediaTracks::GetTrackDuration(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 106–107

```
107 Возвращает TOptional<FTimespan>()
```

<a id="sym-1462548"></a>

## IMediaTracks::GetAudioTrackFormat

Source/Runtime/Media/Public/IMediaTracks.h, строка 118 · prototype

```
bool IMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462549"></a>

## IMediaTracks::GetNumTracks

Source/Runtime/Media/Public/IMediaTracks.h, строка 127 · prototype

```
int32 IMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462550"></a>

## IMediaTracks::GetNumTrackFormats

Source/Runtime/Media/Public/IMediaTracks.h, строка 137 · prototype

```
int32 IMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462551"></a>

## IMediaTracks::GetSelectedTrack

Source/Runtime/Media/Public/IMediaTracks.h, строка 146 · prototype

```
int32 IMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462552"></a>

## IMediaTracks::GetTrackDisplayName

Source/Runtime/Media/Public/IMediaTracks.h, строка 156 · prototype

```
FText IMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462553"></a>

## IMediaTracks::GetTrackFormat

Source/Runtime/Media/Public/IMediaTracks.h, строка 166 · prototype

```
int32 IMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462554"></a>

## IMediaTracks::GetTrackLanguage

Source/Runtime/Media/Public/IMediaTracks.h, строка 176 · prototype

```
FString IMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462555"></a>

## IMediaTracks::GetTrackName

Source/Runtime/Media/Public/IMediaTracks.h, строка 186 · prototype

```
FString IMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462556"></a>

## IMediaTracks::GetVideoTrackFormat

Source/Runtime/Media/Public/IMediaTracks.h, строка 197 · prototype

```
bool IMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462557"></a>

## IMediaTracks::SelectTrack

Source/Runtime/Media/Public/IMediaTracks.h, строка 211 · prototype

```
bool IMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462558"></a>

## IMediaTracks::SetTrackFormat

Source/Runtime/Media/Public/IMediaTracks.h, строка 226 · prototype

```
bool IMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462559"></a>

## IMediaTracks::SetVideoTrackFrameRate

Source/Runtime/Media/Public/IMediaTracks.h, строка 240 · function

```
bool IMediaTracks::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–243

```
242 Возвращает false
```

<a id="sym-1462560"></a>

## IMediaTracks::~IMediaTracks

Source/Runtime/Media/Public/IMediaTracks.h, строка 248 · prototype

```
IMediaTracks::~IMediaTracks()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462561"></a>

## FMediaTileCoordinate::FMediaTileCoordinate

Source/Runtime/Media/Public/IMediaView.h, строка 16 · prototype

```
FMediaTileCoordinate::FMediaTileCoordinate()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462562"></a>

## FMediaTileCoordinate::FMediaTileCoordinate

Source/Runtime/Media/Public/IMediaView.h, строка 18 · function

```
FMediaTileCoordinate::FMediaTileCoordinate(uint16 InX,uint16 InY)
```

AST · строки 18–22

```
19 Инициализирует — : X(InX) , Y(InY)
21 Пустое тело функции.
```

<a id="sym-1462563"></a>

## FMediaTileCoordinate::FMediaTileCoordinate

Source/Runtime/Media/Public/IMediaView.h, строка 24 · function

```
FMediaTileCoordinate::FMediaTileCoordinate(int32 InX,int32 InY)
```

AST · строки 24–28

```
25 Инициализирует — : X(IntCastChecked<uint16>(InX)) , Y(IntCastChecked<uint16>(InY))
27 Пустое тело функции.
```

<a id="sym-1462564"></a>

## FMediaTileCoordinate::FMediaTileCoordinate

Source/Runtime/Media/Public/IMediaView.h, строка 30 · function

```
FMediaTileCoordinate::FMediaTileCoordinate(EForceInit)
```

AST · строки 30–34

```
31 Инициализирует — : X(0u) , Y(0u)
33 Пустое тело функции.
```

<a id="sym-1462565"></a>

## FMediaTileCoordinate::operator ==

Source/Runtime/Media/Public/IMediaView.h, строка 36 · function

```
bool FMediaTileCoordinate::operator ==(const FMediaTileCoordinate & Other) const
```

AST · строки 36–39

```
38 Возвращает X == Other.X && Y == Other.Y
```

<a id="sym-1462566"></a>

## FMediaTileCoordinate::operator !=

Source/Runtime/Media/Public/IMediaView.h, строка 42 · function

```
bool FMediaTileCoordinate::operator !=(const FMediaTileCoordinate & Other) const
```

AST · строки 42–45

```
44 Возвращает X != Other.X || Y != Other.Y
```

<a id="sym-1462567"></a>

## FMediaTileCoordinate::Zero

Source/Runtime/Media/Public/IMediaView.h, строка 47 · function

```
FMediaTileCoordinate FMediaTileCoordinate::Zero()
```

Возвращает результат FMediaTileCoordinate с аргументами EForceInit::ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FMediaTileCoordinate(EForceInit::ForceInit)
```

<a id="sym-1462568"></a>

## GetTypeHash

Source/Runtime/Media/Public/IMediaView.h, строка 57 · function

```
uint32 GetTypeHash(const FMediaTileCoordinate & Coord)
```

Возвращает результат FCrc::TypeCrc32 с аргументами Coord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FCrc::TypeCrc32(Coord)
```

<a id="sym-1462569"></a>

## IMediaView::GetViewField

Source/Runtime/Media/Public/IMediaView.h, строка 103 · function

```
bool IMediaView::GetViewField(float & OutHorizontal,float & OutVertical) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–106

```
105 Возвращает false
```

<a id="sym-1462570"></a>

## IMediaView::GetViewOrientation

Source/Runtime/Media/Public/IMediaView.h, строка 115 · function

```
bool IMediaView::GetViewOrientation(FQuat & OutOrientation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1462571"></a>

## IMediaView::SetViewField

Source/Runtime/Media/Public/IMediaView.h, строка 129 · function

```
bool IMediaView::SetViewField(float Horizontal,float Vertical,bool Absolute)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-1462572"></a>

## IMediaView::SetViewOrientation

Source/Runtime/Media/Public/IMediaView.h, строка 142 · function

```
bool IMediaView::SetViewOrientation(const FQuat & Orientation,bool Absolute)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–145

```
144 Возвращает false
```

<a id="sym-1462573"></a>

## IMediaView::IsViewFocusEnabled

Source/Runtime/Media/Public/IMediaView.h, строка 156 · function

```
bool IMediaView::IsViewFocusEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–159

```
158 Возвращает false
```

<a id="sym-1462574"></a>

## IMediaView::SetViewFocusEnabled

Source/Runtime/Media/Public/IMediaView.h, строка 168 · function

```
bool IMediaView::SetViewFocusEnabled(bool Enabled)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-1462575"></a>

## IMediaView::SetViewFocusField

Source/Runtime/Media/Public/IMediaView.h, строка 181 · function

```
bool IMediaView::SetViewFocusField(float Horizontal,float Vertical)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–184

```
183 Возвращает false
```

<a id="sym-1462576"></a>

## IMediaView::SetViewFocusOffImportance

Source/Runtime/Media/Public/IMediaView.h, строка 193 · function

```
bool IMediaView::SetViewFocusOffImportance(float Importance)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–196

```
195 Возвращает false
```

<a id="sym-1462577"></a>

## IMediaView::SetViewFocusOrientation

Source/Runtime/Media/Public/IMediaView.h, строка 205 · function

```
bool IMediaView::SetViewFocusOrientation(const FQuat & Orientation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–208

```
207 Возвращает false
```

<a id="sym-1462578"></a>

## IMediaView::SetInteroccularDistance

Source/Runtime/Media/Public/IMediaView.h, строка 220 · function

```
bool IMediaView::SetInteroccularDistance(float Distance)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–223

```
222 Возвращает false
```

<a id="sym-1462579"></a>

## IMediaView::GetVisibleTiles

Source/Runtime/Media/Public/IMediaView.h, строка 237 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool IMediaView::GetVisibleTiles(TMap<int32,TSet<FMediaTileCoordinate>> & OutTiles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–240

```
239 Возвращает false
```

<a id="sym-1462580"></a>

## IMediaView::SetVisibleTiles

Source/Runtime/Media/Public/IMediaView.h, строка 250 · function

```
bool IMediaView::SetVisibleTiles(TMap<int32,TSet<FMediaTileCoordinate>> && InTiles)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–253

```
252 Возвращает false
```

<a id="sym-1462581"></a>

## IMediaView::~IMediaView

Source/Runtime/Media/Public/IMediaView.h, строка 259 · function

```
IMediaView::~IMediaView()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1462582"></a>

## FMediaSequenceInfo::IsTiled

Source/Runtime/MediaAssets/Internal/Assets/MediaSequenceInfo.h, строка 30 · function

```
bool FMediaSequenceInfo::IsTiled() const
```

AST · строки 30–33

```
32 Возвращает (TilingDescription.TileNum.X > 1) || (TilingDescription.TileNum.Y > 1)
```

<a id="sym-1462583"></a>

## FMediaSequenceInfo::GetPartialTileNum

Source/Runtime/MediaAssets/Internal/Assets/MediaSequenceInfo.h, строка 36 · function

```
FVector2f FMediaSequenceInfo::GetPartialTileNum(const int32 InMipLevel=0) const
```

AST · строки 36–45

```
38 Если (IsTiled())
40   Вызывает ensure(InMipLevel >= 0)
41   Возвращает (FVector2f(Dim) / FVector2f(TilingDescription.TileSize)) / static_cast<float>(1 << InMipLevel)
44 Возвращает FVector2f::One()
```

<a id="sym-1462584"></a>

## FMediaTileSelection::FMediaTileSelection

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 24 · prototype

```
FMediaTileSelection::FMediaTileSelection(int32 InNumTilesX,int32 InNumTilesY,bool bInDefaultVisibility=false)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462869)

Комментарий исходника

```
Create and initialize a new tile selection.

@param InNumTilesX Horizontal tile count.
@param InNumTilesY Vertical tile count.
@param bInDefaultVisibility Optional visibility for the entire region.
```

<a id="sym-1462585"></a>

## FMediaTileSelection::CreateForTargetMipLevel

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 34 · prototype

```
FMediaTileSelection FMediaTileSelection::CreateForTargetMipLevel(const FIntPoint & InMipZeroResolution,const FIntPoint & InTileSize,int32 InTargetMipLevel,bool bInDefaultVisibility=false)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462870)

Комментарий исходника

```
Create and initialize a new tile selection, adjusting tile counts for the specified higher mip level.

@param InMipZeroResolution Pixel resolution of Mip 0.
@param InTileSize Dimensions of tiles in pixels.
@param InTargetMipLevel Higher target mip level for the selection (usually 1 and above).
@param bInDefaultVisibility Optional visibility for the entire region.
```

<a id="sym-1462586"></a>

## FMediaTileSelection::FMediaTileSelection

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 36 · prototype

```
FMediaTileSelection::FMediaTileSelection()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462587"></a>

## FMediaTileSelection::~FMediaTileSelection

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 37 · prototype

```
FMediaTileSelection::~FMediaTileSelection()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462588"></a>

## FMediaTileSelection::FMediaTileSelection

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 39 · prototype

```
FMediaTileSelection::FMediaTileSelection(const FMediaTileSelection &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462589"></a>

## FMediaTileSelection::operator =

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 40 · prototype

```
FMediaTileSelection & FMediaTileSelection::operator =(const FMediaTileSelection &)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1462590"></a>

## FMediaTileSelection::FMediaTileSelection

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 42 · prototype

```
FMediaTileSelection::FMediaTileSelection(FMediaTileSelection &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462591"></a>

## FMediaTileSelection::operator =

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 43 · prototype

```
FMediaTileSelection & FMediaTileSelection::operator =(FMediaTileSelection &&)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1462592"></a>

## FMediaTileSelection::IsAnyVisible

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 46 · prototype

```
bool FMediaTileSelection::IsAnyVisible() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462871)

Комментарий исходника

```
True if any tile is visible.
```

<a id="sym-1462593"></a>

## FMediaTileSelection::IsVisible

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 49 · prototype

```
bool FMediaTileSelection::IsVisible(int32 InTileCoordX,int32 InTileCoordY) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462872)

Комментарий исходника

```
True if a specific tile is visible.
```

<a id="sym-1462594"></a>

## FMediaTileSelection::Contains

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 52 · prototype

```
bool FMediaTileSelection::Contains(const FMediaTileSelection & InOther) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462873)

Комментарий исходника

```
True if the currently visible tiles are also visible in another selection.
```

<a id="sym-1462595"></a>

## FMediaTileSelection::Include

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 55 · prototype

```
void FMediaTileSelection::Include(const FMediaTileSelection & InOther)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462874)

Комментарий исходника

```
Combine the current selection with another (assumes they are the same size).
```

<a id="sym-1462596"></a>

## FMediaTileSelection::SetVisible

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 58 · prototype

```
void FMediaTileSelection::SetVisible(int32 InTileCoordX,int32 InTileCoordY)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462875)

Комментарий исходника

```
Mark a tile as visible.
```

<a id="sym-1462597"></a>

## FMediaTileSelection::GetVisibleCoordinates

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 61 · prototype

```
TArray<FIntPoint> FMediaTileSelection::GetVisibleCoordinates() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462876)

Комментарий исходника

```
Returns the list of visible tile coordinates, in row and column order.
```

<a id="sym-1462598"></a>

## FMediaTileSelection::GetVisibleRegions

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 67 · prototype

```
TArray<FIntRect> FMediaTileSelection::GetVisibleRegions(const FMediaTileSelection * InCurrentTileSelection=nullptr) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462877)

Комментарий исходника

```
Returns a calculated list of contiguous visible tile regions. Only provides regions for the
missing tiles if CurrentTileSelection is specified.
```

<a id="sym-1462599"></a>

## FMediaTileSelection::GetVisibleRegion

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 70 · prototype

```
FIntRect FMediaTileSelection::GetVisibleRegion() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462879)

Комментарий исходника

```
Return the rectangular region bounding the visible tiles.
```

<a id="sym-1462600"></a>

## FMediaTileSelection::NumVisibleTiles

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 73 · prototype

```
int32 FMediaTileSelection::NumVisibleTiles() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462880)

Комментарий исходника

```
Returns the number of visible tiles.
```

<a id="sym-1462601"></a>

## FMediaTileSelection::GetDimensions

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 76 · function

```
FIntPoint FMediaTileSelection::GetDimensions() const
```

AST · строки 76–76

```
76 Возвращает Dimensions
```

<a id="sym-1462602"></a>

## FMediaTileSelection::ToIndex

Source/Runtime/MediaAssets/Internal/Assets/MediaTileSelection.h, строка 80 · function

```
int32 FMediaTileSelection::ToIndex(const int32 InCoordX,const int32 InCoordY,const FIntPoint & InDim)
```

AST · строки 80–83

```
82 Возвращает InCoordY * InDim.X + InCoordX
```

<a id="sym-1462603"></a>

## FMediaTileVisibilityRequest::Reset

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 29 · prototype

```
void FMediaTileVisibilityRequest::Reset()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462881)

Комментарий исходника

```
Reset to an empty state, preserving allocated capacity.
```

<a id="sym-1462604"></a>

## FMediaTileVisibilityRequest::Merge

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 32 · prototype

```
void FMediaTileVisibilityRequest::Merge(const FMediaTileVisibilityRequest & InOther)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462882)

Комментарий исходника

```
Merge another request into this one (OR tiles, min non-negative upscale level).
```

<a id="sym-1462605"></a>

## IMediaTileVisibilityProvider::~IMediaTileVisibilityProvider

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 49 · prototype

```
IMediaTileVisibilityProvider::~IMediaTileVisibilityProvider()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462606"></a>

## IMediaTileVisibilityProvider::GatherVisibleTiles

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 63 · prototype

```
void IMediaTileVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462607"></a>

## IMediaTileVisibilityProvider::IsAlive

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 67 · prototype

```
bool IMediaTileVisibilityProvider::IsAlive() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462608"></a>

## IMediaTileVisibilityProvider::AddOnInputsChangedHandler

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 76 · prototype

```
FDelegateHandle IMediaTileVisibilityProvider::AddOnInputsChangedHandler(const FSimpleDelegate & InHandler)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462609"></a>

## IMediaTileVisibilityProvider::RemoveOnInputsChangedHandler

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 77 · prototype

```
void IMediaTileVisibilityProvider::RemoveOnInputsChangedHandler(FDelegateHandle InHandle)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462610"></a>

## IMediaTileVisibilityProvider::BroadcastOnInputsChanged

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 78 · prototype

```
void IMediaTileVisibilityProvider::BroadcastOnInputsChanged()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1462611"></a>

## FMediaTileVisibilityProvider::AddOnInputsChangedHandler

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 91 · function

```
FDelegateHandle FMediaTileVisibilityProvider::AddOnInputsChangedHandler(const FSimpleDelegate & InHandler)
```

AST · строки 91–95

```
93 Объявляет — FScopeLock Lock(&OnInputsChangedMutex);
94 Возвращает OnInputsChanged.Add(InHandler)
```

<a id="sym-1462612"></a>

## FMediaTileVisibilityProvider::RemoveOnInputsChangedHandler

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 97 · function

```
void FMediaTileVisibilityProvider::RemoveOnInputsChangedHandler(FDelegateHandle InHandle)
```

AST · строки 97–101

```
99 Объявляет — FScopeLock Lock(&OnInputsChangedMutex);
100 Вызывает OnInputsChanged.Remove(InHandle)
```

<a id="sym-1462613"></a>

## FMediaTileVisibilityProvider::BroadcastOnInputsChanged

Source/Runtime/MediaAssets/Internal/Assets/MediaTileVisibility.h, строка 103 · function

```
void FMediaTileVisibilityProvider::BroadcastOnInputsChanged()
```

AST · строки 103–116

```
110 Объявляет — FSimpleMulticastDelegate Local;
112 Объявляет — FScopeLock Lock(&OnInputsChangedMutex);
113 Записывает в Local значение OnInputsChanged
115 Вызывает Local.Broadcast()
```

<a id="sym-1462614"></a>

## UE::MediaAssets::IsUNCPath

Source/Runtime/MediaAssets/Internal/MediaSourcePathValidation.h, строка 25 · prototype

```
bool UE::MediaAssets::IsUNCPath(FStringView InPath)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462932)

Комментарий исходника

```
Returns true if InPath denotes a Windows UNC / network path, by literal-
prefix scan after stripping a leading file:// scheme (case-insensitive).
Detected forms:
  - \\server\share        (standard UNC)
  - //server/share        (forward-slash UNC)
  - \\?\UNC\server\...    (Win32 file namespace UNC)
  - \\.\UNC\server\...    (Win32 device namespace UNC)
  - file://<any of the above>

Limitations: mapped network drives (e.g. Z:\ from 'net use') cannot be
detected from the path string alone. On non-Windows platforms, network
mounts appear as ordinary local paths (/Volumes/<share> on macOS,
arbitrary mount points on Linux) and are also not detected. Callers that
need cross-platform mount-aware detection must supplement this check.
```

<a id="sym-1462615"></a>

## UE::MediaAssets::AreNetworkPathsAllowed

Source/Runtime/MediaAssets/Internal/MediaSourcePathValidation.h, строка 37 · prototype

```
bool UE::MediaAssets::AreNetworkPathsAllowed()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462933)

Комментарий исходника

```
Returns true if media sources may resolve UNC / network paths.
Controlled by the MediaAssets.AllowNetworkPaths console variable; online
game servers can disable it to harden against UNC path injection
through media-source assets.

The cvar is read-only at runtime: it must be set in DefaultEngine.ini or
on the command line before the MediaAssets module loads. Console writes
after startup are silently ignored.
```

<a id="sym-1462616"></a>

## UE::MediaAssets::IsSourcePathAllowed

Source/Runtime/MediaAssets/Internal/MediaSourcePathValidation.h, строка 44 · prototype

```
bool UE::MediaAssets::IsSourcePathAllowed(FStringView InPath)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462934)

Комментарий исходника

```
Returns true if InPath is acceptable as a media source path: either it
is not a UNC / network path, or network paths are currently allowed by
the MediaAssets.AllowNetworkPaths console variable.
```

<a id="sym-1462617"></a>

## UBaseMediaSource::GetAssetRegistryTags

Source/Runtime/MediaAssets/Private/Assets/BaseMediaSource.cpp, строка 23 · function

```
void UBaseMediaSource::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 23–28

```
25 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
26 Вызывает Super::GetAssetRegistryTags(OutTags)
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1462618"></a>

## UBaseMediaSource::GetAssetRegistryTags

Source/Runtime/MediaAssets/Private/Assets/BaseMediaSource.cpp, строка 30 · function

```
void UBaseMediaSource::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 30–42

```
32 Объявляет — FString Url = GetUrl();
34 Если (!Url.IsEmpty())
36   Вызывает Context.AddTag(FAssetRegistryTag("Url", Url, FAssetRegistryTag::TT_Alphabetical))
39 Вызывает Context.AddTag(FAssetRegistryTag("Validate", Validate() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
41 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1462619"></a>

## UBaseMediaSource::PreSave

Source/Runtime/MediaAssets/Private/Assets/BaseMediaSource.cpp, строка 44 · function

```
void UBaseMediaSource::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 44–56

```
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
47   Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
48   Если (TargetPlatform)
51     Объявляет — const FName* PlatformPlayerName = PlatformPlayerNames.Find(TargetPlatform->IniPlatformName());
52     Записывает в PlayerName значение (PlatformPlayerName != nullptr) ? *PlatformPlayerName : NAME_None
55 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1462620"></a>

## UBaseMediaSource::Serialize

Source/Runtime/MediaAssets/Private/Assets/BaseMediaSource.cpp, строка 58 · function

```
void UBaseMediaSource::Serialize(FArchive & Ar)
```

AST · строки 58–177

```
60 Вызывает Super::Serialize(Ar)
62 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
63 Вызывает Ar.UsingCustomVersion(FMediaFrameworkObjectVersion::GUID)
65 Объявляет — auto MediaCustomVersion = Ar.CustomVer(FMediaFrameworkObjectVersion::GUID);
66 Объявляет — auto SeqCustomVersion = Ar.CustomVer(FSequencerObjectVersion::GUID);
68 Если (Ar.IsLoading() && (SeqCustomVersion < FSequencerObjectVersion::RenameMediaSourcePlatformPlayers))
70   Ветка препроцессора — #if WITH_EDITORONLY_DATA
71     Если (!Ar.IsFilterEditorOnly())
73       Объявляет — TMap<FGuid, FGuid> DummyPlatformPlayers;
74       Операция — Ar << DummyPlatformPlayers
78   Объявляет — FString DummyDefaultPlayer;
79   Операция — Ar << DummyDefaultPlayer
81 Иначе
83   Ветка препроцессора — #if WITH_EDITORONLY_DATA
84     Если (Ar.IsFilterEditorOnly())
87       Операция — Ar << PlayerName
89     Иначе
92       Объявляет — IMediaModule* MediaModule = static_cast<IMediaModule*>(FModuleManager::Get().GetModule(TEXT("Media")));
94       Если (Ar.IsLoading() && MediaCustomVersion < FMediaFrameworkObjectVersion::SerializeGUIDsInMediaSourceInsteadOfPlainNames)
96         Объявляет — TMap<FString, FName> OldPlatformPlayerNames;
99         Операция — Ar << OldPlatformPlayerNames
103         Вызывает PlatformPlayerNames.Empty()
104         Вызывает BlindPlatformGuidPlayerNames.Empty()
105         Если (MediaModule)
107           Перебор — for (auto Entry : OldPlatformPlayerNames)
109             Объявляет — FGuid PlatformGuid = MediaModule->GetPlatformGuid(FName(Entry.Key));
110             Если (PlatformGuid.IsValid())
112               Вызывает PlatformPlayerNames.Add(Entry)
117       Иначе
121         Объявляет — TMap<FGuid, FGuid> PlatformGuidPlayers;
123         Если (Ar.IsSaving())
125           Если (MediaModule)
127             Перебор — for (auto Entry : PlatformPlayerNames)
129               Объявляет — FGuid PlatformGuid = MediaModule->GetPlatformGuid(FName(Entry.Key));
131               Если (PlatformGuid.IsValid())
133                 Объявляет — IMediaPlayerFactory* Factory = MediaModule->GetPlayerFactory(Entry.Value);
134                 Если (Factory)
136                   Вызывает PlatformGuidPlayers.Add(TTuple<FGuid, FGuid>(PlatformGuid, Factory->GetPlayerPluginGUID()))
143           Перебор — for (auto BlindEntry : BlindPlatformGuidPlayerNames)
145             Вызывает PlatformGuidPlayers.FindOrAdd(BlindEntry.Key, BlindEntry.Value)
148           Операция — Ar << PlatformGuidPlayers
150         Иначе
150           Если (Ar.IsLoading())
152             Операция — Ar << PlatformGuidPlayers
154             Вызывает PlatformPlayerNames.Empty()
155             Вызывает BlindPlatformGuidPlayerNames.Empty()
156             Перебор — for (auto Entry : PlatformGuidPlayers)
158               Объявляет — FName PlatformName = MediaModule ? MediaModule->GetPlatformName(Entry.Key) : FName();
159               Объявляет — IMediaPlayerFactory* Factory = MediaModule ? MediaModule->GetPlayerFactory(Entry.Value) : nullptr;
161               Если (PlatformName.IsValid() && Factory)
163                 Вызывает PlatformPlayerNames.Add(TTuple<FString, FName>(PlatformName.ToString(), Factory->GetPlayerName()))
165               Иначе
167                 Вызывает BlindPlatformGuidPlayerNames.Add(Entry)
173     Ветка препроцессора — #else
174       Операция — Ar << PlayerName
```

<a id="sym-1462621"></a>

## UBaseMediaSource::GetDesiredPlayerName

Source/Runtime/MediaAssets/Private/Assets/BaseMediaSource.cpp, строка 183 · function

```
FName UBaseMediaSource::GetDesiredPlayerName() const
```

AST · строки 183–198

```
185 Ветка препроцессора — #if WITH_EDITORONLY_DATA
186   Объявляет — const FString RunningPlatformName(FPlatformProperties::IniPlatformName());
187   Объявляет — const FName* PlatformPlayerName = PlatformPlayerNames.Find(RunningPlatformName);
189   Если (PlatformPlayerName == nullptr)
191     Возвращает Super::GetDesiredPlayerName()
194   Возвращает *PlatformPlayerName
195   Ветка препроцессора — #else
196     Возвращает PlayerName
```

<a id="sym-1462622"></a>

## UFileMediaSource::GetFullPath

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 23 · function

```
FString UFileMediaSource::GetFullPath() const
```

AST · строки 23–27

```
25 Вызывает ResolveFullPath()
26 Возвращает ResolvedFullPath
```

<a id="sym-1462623"></a>

## UFileMediaSource::SetFilePath

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 30 · function

```
void UFileMediaSource::SetFilePath(const FString & Path)
```

AST · строки 30–50

```
32 Вызывает ClearResolvedFullPath()
33 Если (Path.IsEmpty() || Path.StartsWith(TEXT("./")))
35   Записывает в FilePath значение Path
37 Иначе
39   Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(Path);
40   Объявляет — const FString FullGameContentDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
42   Если (FullPath.StartsWith(FullGameContentDir))
44     Вызывает FPaths::MakePathRelativeTo(FullPath, *FullGameContentDir)
45     Записывает в FullPath значение FString("./") + FullPath
48   Записывает в FilePath значение FullPath
```

<a id="sym-1462624"></a>

## UFileMediaSource::PostEditChangeProperty

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 53 · function

```
void UFileMediaSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 53–70

```
57 Объявляет — bool bGenerateThumbnail = false;
58 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UFileMediaSource, FilePath))
60   Вызывает ClearResolvedFullPath()
61   Записывает в bGenerateThumbnail значение true
64 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
66 Если (bGenerateThumbnail)
68   Вызывает GenerateThumbnail()
```

<a id="sym-1462625"></a>

## UFileMediaSource::ClearResolvedFullPath

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 73 · function

```
void UFileMediaSource::ClearResolvedFullPath() const
```

Передаёт управление ResolvedFullPath.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает ResolvedFullPath.Empty()
```

<a id="sym-1462626"></a>

## UFileMediaSource::ResolveFullPath

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 78 · function

```
void UFileMediaSource::ResolveFullPath() const
```

AST с фрагментами · строки 78–138

```
80 Если (!ResolvedFullPath.IsEmpty())
82   Завершает вызов без значения
85 Операция — ON_SCOPE_EXIT { if (!UE::MediaAssets::IsSourcePathAllowed(ResolvedFullPath)) { UE_LOGF(LogMediaAssets, Warning, "Rejecting non-local file path: %ls", *ResolvedFullPath); ResolvedFullPath.Empty(); } }
94 Записывает в ResolvedFullPath значение FilePath
96 Если (!FPaths::IsRelative(FilePath))
98   Завершает вызов без значения
101 Если (ResolvedFullPath.StartsWith(TEXT("./")))
104   Объявляет — const TArray<FString> PossibleBasePaths = { FPaths::ProjectContentDir(), FPaths::ProjectDir() };
110   Перебор — for (const FString& BasePath : PossibleBasePaths)
112     Записывает в ResolvedFullPath значение FPaths::Combine(BasePath, FilePath.RightChop(2))
113     Объявляет — FString FinalFullPath = FPaths::ConvertRelativePathToFull(ResolvedFullPath);
114     Если (FPaths::FileExists(FinalFullPath))
116       Записывает в ResolvedFullPath значение FinalFullPath
117       Завершает вызов без значения
122 Объявляет — const TArray<FString>& RootDirectories = FPlatformMisc::GetAdditionalRootDirectories();
123 Объявляет — FString RelativeToRootPath = ResolvedFullPath;
124 Если ( ResolvedFullPath.StartsWith( FPaths::GetRelativePathToRoot() ) )
127   Записывает в RelativeToRootPath значение ResolvedFullPath.Mid( FPaths::GetRelativePathToRoot().Len())
129 Перебор — for (const FString& RootPath : RootDirectories)
131   Объявляет — FString FinalFullPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(RootPath, RelativeToRootPath));
132   Если (FPaths::FileExists(FinalFullPath))
134     Записывает в ResolvedFullPath значение FinalFullPath
```

<a id="sym-1462627"></a>

## UFileMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 143 · function

```
bool UFileMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 143–151

```
145 Если (Key == FileMediaSource::PrecacheFileOption)
147   Возвращает PrecacheFile
150 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462628"></a>

## UFileMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 154 · function

```
bool UFileMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 154–162

```
156 Если (Key == FileMediaSource::PrecacheFileOption)
158   Возвращает true
161 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-1462629"></a>

## UFileMediaSource::GetUrl

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 167 · function

```
FString UFileMediaSource::GetUrl() const
```

AST · строки 167–170

```
169 Возвращает FString("file://") + GetFullPath()
```

<a id="sym-1462630"></a>

## UFileMediaSource::Validate

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 172 · function

```
bool UFileMediaSource::Validate() const
```

AST · строки 172–182

```
174 Вызывает ResolveFullPath()
177 Вызывает check( !ResolvedFullPath.IsEmpty() || FilePath.IsEmpty() || !UE::MediaAssets::AreNetworkPathsAllowed() )
181 Возвращает FPaths::FileExists(ResolvedFullPath)
```

<a id="sym-1462631"></a>

## UFileMediaSource::GetDetailsPanelInfoElements

Source/Runtime/MediaAssets/Private/Assets/FileMediaSource.cpp, строка 185 · function

```
void UFileMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 185–191

```
187 Вызывает OutInfoElements.Add(FInfoElement( NSLOCTEXT("FileMediaSource", "MediaConfigurationHeader", "Media Configuration"), NSLOCTEXT("FileMediaSource", "FilePathLabel", "File Path"), FText::FromString(GetFullPath())))
```

<a id="sym-1462632"></a>

## UMediaComponent::UMediaComponent

Source/Runtime/MediaAssets/Private/Assets/MediaComponent.cpp, строка 10 · function

```
UMediaComponent::UMediaComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–24

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в PrimaryComponentTick.bCanEverTick значение true
14 Записывает в bAutoActivate значение true
16 Если (!HasAnyFlags(RF_ClassDefaultObject))
18   Записывает в MediaPlayer значение NewObject<UMediaPlayer>(this, "MediaPlayer", RF_Transient)
19   Вызывает MediaPlayer->SetLooping(false)
20   Записывает в MediaPlayer->PlayOnOpen значение false
22   Записывает в MediaTexture значение NewObject<UMediaTexture>(this, "MediaTexture", RF_Transient)
```

<a id="sym-1462633"></a>

## UMediaComponent::GetMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaComponent.cpp, строка 27 · function

```
UMediaPlayer * UMediaComponent::GetMediaPlayer() const
```

AST · строки 27–30

```
29 Возвращает MediaPlayer
```

<a id="sym-1462634"></a>

## UMediaComponent::GetMediaTexture

Source/Runtime/MediaAssets/Private/Assets/MediaComponent.cpp, строка 33 · function

```
UMediaTexture * UMediaComponent::GetMediaTexture() const
```

AST · строки 33–36

```
35 Возвращает MediaTexture
```

<a id="sym-1462635"></a>

## UMediaComponent::OnRegister

Source/Runtime/MediaAssets/Private/Assets/MediaComponent.cpp, строка 38 · function

```
void UMediaComponent::OnRegister()
```

AST · строки 38–50

```
40 Вызывает Super::OnRegister()
42 Если (MediaPlayer)
44   Если (MediaTexture)
46     Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
47     Вызывает MediaTexture->UpdateResource()
```

<a id="sym-1462636"></a>

## UMediaPlayer::UMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 48 · function

```
UMediaPlayer::UMediaPlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–75

```
49 Инициализирует — : Super(ObjectInitializer) , CacheAhead(FTimespan::FromMilliseconds(100)) , CacheBehind(FTimespan::FromMilliseconds(3000)) , CacheBehindGame(FTimespan::FromMilliseconds(100)) , PlayOnOpen(true) , Shuffle(false) , Loop(false) , Playlist(nullptr) , PlaylistIndex(INDEX_NONE) , TimeDelay(FTimespan::Zero()) , HorizontalFieldOfView(90.0f) , VerticalFieldOfView(60.0f) , ViewRotation(FRotator::ZeroRotator) , PlayerGuid(IsTemplate() ? FGuid() : FGuid::NewGuid()) , PlayOnNext(false) , RegisteredWithMediaModule(false) #if WITH_EDITORONLY_DATA , AffectedByPIEHandling(true) , WasPlayingInPIE(false)
70 Если (!HasAnyFlags(RF_ClassDefaultObject))
72   Записывает в PlayerFacade значение MakeShareable(new FMediaPlayerFacade(this))
73   Вызывает PlayerFacade->OnMediaEvent().AddUObject(this, &UMediaPlayer::HandlePlayerMediaEvent)
```

<a id="sym-1462637"></a>

## UMediaPlayer::CanPause

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 81 · function

```
bool UMediaPlayer::CanPause() const
```

Возвращает результат PlayerFacade->CanPause без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает PlayerFacade->CanPause()
```

<a id="sym-1462638"></a>

## UMediaPlayer::CanPlaySource

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 87 · function

```
bool UMediaPlayer::CanPlaySource(UMediaSource * MediaSource)
```

AST · строки 87–97

```
89 Если ((MediaSource == nullptr) || !MediaSource->Validate())
91   Возвращает false
94 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.CanPlaySource %ls", *GetFName().ToString(), *MediaSource->GetFName().ToString())
96 Возвращает PlayerFacade->CanPlayUrl(MediaSource->GetUrl(), MediaSource)
```

<a id="sym-1462639"></a>

## UMediaPlayer::CanPlayUrl

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 100 · function

```
bool UMediaPlayer::CanPlayUrl(const FString & Url)
```

AST · строки 100–110

```
102 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.CanPlayUrl %ls", *GetFName().ToString(), *Url)
104 Если (Url.IsEmpty())
106   Возвращает false
109 Возвращает PlayerFacade->CanPlayUrl(Url, GetDefault<UMediaSource>())
```

<a id="sym-1462640"></a>

## UMediaPlayer::EnsurePlaylist

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 113 · function

```
void UMediaPlayer::EnsurePlaylist() const
```

AST · строки 113–119

```
115 Если (!Playlist)
117   Вызывает SetPlaylistInternal(NewObject<UMediaPlaylist>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Transient))
```

<a id="sym-1462641"></a>

## UMediaPlayer::SetPlaylistInternal

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 122 · function

```
void UMediaPlayer::SetPlaylistInternal(UMediaPlaylist * InPlaylist) const
```

AST · строки 122–138

```
124 Если (Playlist && Playlist != InPlaylist && Playlist->IsRooted())
128   Вызывает Playlist->RemoveFromRoot()
131 Записывает в Playlist значение InPlaylist
133 Если (InPlaylist && GUObjectArray.IsDisregardForGC(this))
136   Вызывает Playlist->AddToRoot()
```

<a id="sym-1462642"></a>

## UMediaPlayer::Close

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 140 · function

```
void UMediaPlayer::Close()
```

AST · строки 140–150

```
142 Вызывает UE_LOGF(LogMediaAssets, VeryVerbose, "%ls.Close", *GetFName().ToString())
144 Вызывает PlayerFacade->Close()
146 Вызывает SetPlaylistInternal(nullptr)
148 Записывает в PlaylistIndex значение INDEX_NONE
149 Записывает в PlayOnNext значение false
```

<a id="sym-1462643"></a>

## UMediaPlayer::CleanUpBeforeDestroy

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 153 · function

```
void UMediaPlayer::CleanUpBeforeDestroy()
```

AST · строки 153–167

```
155 Если (!HasAnyFlags(RF_ClassDefaultObject))
157   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>(MediaModuleName);
159   Если (MediaModule != nullptr)
161     Вызывает UnregisterWithMediaModule()
162     Вызывает MediaModule->GetTicker().RemoveTickable(PlayerFacade.ToSharedRef())
165   Вызывает PlayerFacade->Close()
```

<a id="sym-1462644"></a>

## UMediaPlayer::GetAudioTrackChannels

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 170 · function

```
int32 UMediaPlayer::GetAudioTrackChannels(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetAudioTrackChannels с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает PlayerFacade->GetAudioTrackChannels(TrackIndex, FormatIndex)
```

<a id="sym-1462645"></a>

## UMediaPlayer::GetAudioTrackSampleRate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 176 · function

```
int32 UMediaPlayer::GetAudioTrackSampleRate(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetAudioTrackSampleRate с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает PlayerFacade->GetAudioTrackSampleRate(TrackIndex, FormatIndex)
```

<a id="sym-1462646"></a>

## UMediaPlayer::GetAudioTrackType

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 182 · function

```
FString UMediaPlayer::GetAudioTrackType(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetAudioTrackType с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает PlayerFacade->GetAudioTrackType(TrackIndex, FormatIndex)
```

<a id="sym-1462647"></a>

## UMediaPlayer::GetDesiredPlayerName

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 188 · function

```
FName UMediaPlayer::GetDesiredPlayerName() const
```

AST · строки 188–191

```
190 Возвращает PlayerFacade->DesiredPlayerName
```

<a id="sym-1462648"></a>

## UMediaPlayer::GetDuration

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 194 · function

```
FTimespan UMediaPlayer::GetDuration() const
```

Возвращает результат PlayerFacade->GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает PlayerFacade->GetDuration()
```

<a id="sym-1462649"></a>

## UMediaPlayer::GetHorizontalFieldOfView

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 200 · function

```
float UMediaPlayer::GetHorizontalFieldOfView() const
```

AST · строки 200–211

```
202 Объявляет — float OutHorizontal = 0.0f;
203 Объявляет — float OutVertical = 0.0f;
205 Если (!PlayerFacade->GetViewField(OutHorizontal, OutVertical))
207   Возвращает 0.0f
210 Возвращает OutHorizontal
```

<a id="sym-1462650"></a>

## UMediaPlayer::GetMediaName

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 214 · function

```
FText UMediaPlayer::GetMediaName() const
```

Возвращает результат PlayerFacade->GetMediaName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает PlayerFacade->GetMediaName()
```

<a id="sym-1462651"></a>

## UMediaPlayer::GetNumTracks

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 220 · function

```
int32 UMediaPlayer::GetNumTracks(EMediaPlayerTrack TrackType) const
```

AST · строки 220–223

```
222 Возвращает PlayerFacade->GetNumTracks((EMediaTrackType)TrackType)
```

<a id="sym-1462652"></a>

## UMediaPlayer::GetNumTrackFormats

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 226 · function

```
int32 UMediaPlayer::GetNumTrackFormats(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

AST · строки 226–229

```
228 Возвращает PlayerFacade->GetNumTrackFormats((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1462653"></a>

## UMediaPlayer::GetMediaInfo

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 232 · function

```
FVariant UMediaPlayer::GetMediaInfo(FName InfoName) const
```

Возвращает результат PlayerFacade->GetMediaInfo с аргументами InfoName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает PlayerFacade->GetMediaInfo(InfoName)
```

<a id="sym-1462654"></a>

## UMediaPlayer::GetMediaMetadata

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 237 · function

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> UMediaPlayer::GetMediaMetadata() const
```

Возвращает результат PlayerFacade->GetMediaMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает PlayerFacade->GetMediaMetadata()
```

<a id="sym-1462655"></a>

## UMediaPlayer::GetMediaMetadataItems

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 242 · function

```
TMap<FString,FMediaMetadataItemsBPT> UMediaPlayer::GetMediaMetadataItems() const
```

AST · строки 242–338

```
244 Объявляет — TMap<FString, FMediaMetadataItemsBPT> OutMetadata;
245 Если (const TMap<FString, TArray<TUniquePtr<IMediaMetadataItem>>>* MetadataPtr = GetMediaMetadata().Get())
247   Перебор — for(const TPair<FString, TArray<TUniquePtr<IMediaMetadataItem>>>& Data : *MetadataPtr)
249     Объявляет — FMediaMetadataItemsBPT OutItems;
250     Перебор — for(const TUniquePtr<IMediaMetadataItem>& Item : Data.Value)
252       Если (const IMediaMetadataItem* ItemPtr = Item.Get())
254         Объявляет — FMediaMetadataItemBPT OutItem;
255         Записывает в OutItem.LanguageCode значение ItemPtr->GetLanguageCode()
256         Записывает в OutItem.MimeType значение ItemPtr->GetMimeType()
257         Объявляет — FVariant TempItem = ItemPtr->GetValue();
259         Выбор ветви — switch (TempItem.GetType())
261           Ветка EVariantTypes::String
263             Записывает в OutItem.StringData значение TempItem.GetValue<FString>()
264             Выходит из ближайшего цикла или switch — break;
266           Ветка EVariantTypes::Ansichar
267           Ветка EVariantTypes::ByteArray
269             Записывает в OutItem.BinaryData значение TempItem.GetValue<TArray<uint8>>()
270             Выходит из ближайшего цикла или switch — break;
273           Ветка EVariantTypes::Bool
275             Записывает в OutItem.StringData значение TempItem.GetValue<bool>() ? TEXT("true") : TEXT("false")
276             Выходит из ближайшего цикла или switch — break;
278           Ветка EVariantTypes::Double
280             Записывает в OutItem.StringData значение FString::SanitizeFloat(TempItem.GetValue<double>())
281             Выходит из ближайшего цикла или switch — break;
283           Ветка EVariantTypes::Float
285             Записывает в OutItem.StringData значение FString::SanitizeFloat(TempItem.GetValue<float>())
286             Выходит из ближайшего цикла или switch — break;
288           Ветка EVariantTypes::UInt8
290             Записывает в OutItem.StringData значение FString::Printf(TEXT("%d"), TempItem.GetValue<uint8>())
291             Выходит из ближайшего цикла или switch — break;
293           Ветка EVariantTypes::Int8
295             Записывает в OutItem.StringData значение FString::Printf(TEXT("%d"), TempItem.GetValue<int8>())
296             Выходит из ближайшего цикла или switch — break;
298           Ветка EVariantTypes::UInt16
300             Записывает в OutItem.StringData значение FString::Printf(TEXT("%d"), TempItem.GetValue<uint16>())
301             Выходит из ближайшего цикла или switch — break;
303           Ветка EVariantTypes::Int16
305             Записывает в OutItem.StringData значение FString::Printf(TEXT("%d"), TempItem.GetValue<int16>())
306             Выходит из ближайшего цикла или switch — break;
308           Ветка EVariantTypes::UInt32
310             Записывает в OutItem.StringData значение FString::Printf(TEXT("%d"), TempItem.GetValue<int32>())
311             Выходит из ближайшего цикла или switch — break;
313           Ветка EVariantTypes::Int32
315             Записывает в OutItem.StringData значение FString::Printf(TEXT("%d"), TempItem.GetValue<uint32>())
316             Выходит из ближайшего цикла или switch — break;
318           Ветка EVariantTypes::UInt64
320             Записывает в OutItem.StringData значение FString::Printf(TEXT("%llu"), TempItem.GetValue<uint64>())
321             Выходит из ближайшего цикла или switch — break;
323           Ветка EVariantTypes::Int64
325             Записывает в OutItem.StringData значение FString::Printf(TEXT("%lld"), TempItem.GetValue<int64>())
326             Выходит из ближайшего цикла или switch — break;
328           Ветка default
329             Вызывает UE_LOGF(LogMediaAssets, Warning, "GetMediaMetadataItems() unhandled FVariant type!")
331         Вызывает OutItems.Items.Add(OutItem)
334     Вызывает OutMetadata.Add(Data.Key, OutItems)
337 Возвращает OutMetadata
```

<a id="sym-1462656"></a>

## UMediaPlayer::GetPlayerFacade

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 340 · function

```
TSharedRef<FMediaPlayerFacade,ESPMode::ThreadSafe> UMediaPlayer::GetPlayerFacade() const
```

Возвращает результат PlayerFacade.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает PlayerFacade.ToSharedRef()
```

<a id="sym-1462657"></a>

## UMediaPlayer::GetPlayerName

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 346 · function

```
FName UMediaPlayer::GetPlayerName() const
```

Возвращает результат PlayerFacade->GetPlayerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает PlayerFacade->GetPlayerName()
```

<a id="sym-1462658"></a>

## UMediaPlayer::GetRate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 352 · function

```
float UMediaPlayer::GetRate() const
```

Возвращает результат PlayerFacade->GetRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает PlayerFacade->GetRate()
```

<a id="sym-1462659"></a>

## UMediaPlayer::GetSelectedTrack

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 358 · function

```
int32 UMediaPlayer::GetSelectedTrack(EMediaPlayerTrack TrackType) const
```

AST · строки 358–361

```
360 Возвращает PlayerFacade->GetSelectedTrack((EMediaTrackType)TrackType)
```

<a id="sym-1462660"></a>

## UMediaPlayer::GetSupportedRates

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 364 · function

```
void UMediaPlayer::GetSupportedRates(TArray<FFloatRange> & OutRates,bool Unthinned) const
```

AST · строки 364–368

```
366 Объявляет — const TRangeSet<float> Rates = PlayerFacade->GetSupportedRates(Unthinned);
367 Вызывает Rates.GetRanges((TArray<TRange<float>>&)OutRates)
```

<a id="sym-1462661"></a>

## UMediaPlayer::GetTime

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 370 · function

```
FTimespan UMediaPlayer::GetTime() const
```

Возвращает результат PlayerFacade->GetTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает PlayerFacade->GetTime()
```

<a id="sym-1462662"></a>

## UMediaPlayer::GetDisplayTime

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 375 · function

```
FTimespan UMediaPlayer::GetDisplayTime() const
```

AST · строки 375–379

```
377 Объявляет — auto TimeStamp = PlayerFacade->GetDisplayTimeStamp();
378 Возвращает TimeStamp.IsValid() ? TimeStamp.Time : FTimespan::Zero()
```

<a id="sym-1462663"></a>

## UMediaPlayer::GetTimeStamp

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 381 · function

```
UMediaTimeStampInfo * UMediaPlayer::GetTimeStamp() const
```

AST · строки 381–391

```
383 Объявляет — UMediaTimeStampInfo *TimeStampInfo = NewObject<UMediaTimeStampInfo>();
384 Если (TimeStampInfo)
386   Объявляет — FMediaTimeStamp TimeStamp = PlayerFacade->GetTimeStamp();
387   Записывает в TimeStampInfo->Time значение TimeStamp.Time
388   Записывает в TimeStampInfo->SequenceIndex значение TimeStamp.GetIndexValue()
390 Возвращает TimeStampInfo
```

<a id="sym-1462664"></a>

## UMediaPlayer::GetDisplayTimeStamp

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 393 · function

```
UMediaTimeStampInfo * UMediaPlayer::GetDisplayTimeStamp() const
```

AST · строки 393–403

```
395 Объявляет — UMediaTimeStampInfo* TimeStampInfo = NewObject<UMediaTimeStampInfo>();
396 Если (TimeStampInfo)
398   Объявляет — FMediaTimeStamp TimeStamp = PlayerFacade->GetDisplayTimeStamp();
399   Записывает в TimeStampInfo->Time значение TimeStamp.Time
400   Записывает в TimeStampInfo->SequenceIndex значение TimeStamp.GetIndexValue()
402 Возвращает TimeStampInfo
```

<a id="sym-1462665"></a>

## UMediaPlayer::GetVideoTimecode

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 405 · function

```
TOptional<FTimecode> UMediaPlayer::GetVideoTimecode() const
```

Возвращает результат PlayerFacade->GetVideoTimecode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает PlayerFacade->GetVideoTimecode()
```

<a id="sym-1462666"></a>

## UMediaPlayer::GetTrackDisplayName

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 411 · function

```
FText UMediaPlayer::GetTrackDisplayName(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

AST · строки 411–414

```
413 Возвращает PlayerFacade->GetTrackDisplayName((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1462667"></a>

## UMediaPlayer::GetTrackFormat

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 417 · function

```
int32 UMediaPlayer::GetTrackFormat(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

AST · строки 417–420

```
419 Возвращает PlayerFacade->GetTrackFormat((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1462668"></a>

## UMediaPlayer::GetTrackLanguage

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 423 · function

```
FString UMediaPlayer::GetTrackLanguage(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

AST · строки 423–426

```
425 Возвращает PlayerFacade->GetTrackLanguage((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1462669"></a>

## UMediaPlayer::GetTrackDuration

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 429 · function

```
TOptional<FTimespan> UMediaPlayer::GetTrackDuration(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

AST · строки 429–432

```
431 Возвращает PlayerFacade->GetTrackDuration((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1462670"></a>

## UMediaPlayer::GetUrl

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 435 · function

```
const FString & UMediaPlayer::GetUrl() const
```

Возвращает результат PlayerFacade->GetUrl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 435–438

```
437 Возвращает PlayerFacade->GetUrl()
```

<a id="sym-1462671"></a>

## UMediaPlayer::GetVerticalFieldOfView

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 441 · function

```
float UMediaPlayer::GetVerticalFieldOfView() const
```

AST · строки 441–452

```
443 Объявляет — float OutHorizontal = 0.0f;
444 Объявляет — float OutVertical = 0.0f;
446 Если (!PlayerFacade->GetViewField(OutHorizontal, OutVertical))
448   Возвращает 0.0f
451 Возвращает OutVertical
```

<a id="sym-1462672"></a>

## UMediaPlayer::GetVideoTrackAspectRatio

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 455 · function

```
float UMediaPlayer::GetVideoTrackAspectRatio(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetVideoTrackAspectRatio с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает PlayerFacade->GetVideoTrackAspectRatio(TrackIndex, FormatIndex)
```

<a id="sym-1462673"></a>

## UMediaPlayer::GetVideoTrackDimensions

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 461 · function

```
FIntPoint UMediaPlayer::GetVideoTrackDimensions(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetVideoTrackDimensions с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает PlayerFacade->GetVideoTrackDimensions(TrackIndex, FormatIndex)
```

<a id="sym-1462674"></a>

## UMediaPlayer::GetVideoTrackFrameRate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 467 · function

```
float UMediaPlayer::GetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetVideoTrackFrameRate с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает PlayerFacade->GetVideoTrackFrameRate(TrackIndex, FormatIndex)
```

<a id="sym-1462675"></a>

## UMediaPlayer::GetVideoTrackFrameRates

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 473 · function

```
FFloatRange UMediaPlayer::GetVideoTrackFrameRates(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetVideoTrackFrameRates с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает PlayerFacade->GetVideoTrackFrameRates(TrackIndex, FormatIndex)
```

<a id="sym-1462676"></a>

## UMediaPlayer::GetVideoTrackType

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 479 · function

```
FString UMediaPlayer::GetVideoTrackType(int32 TrackIndex,int32 FormatIndex) const
```

Возвращает результат PlayerFacade->GetVideoTrackType с аргументами TrackIndex, FormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает PlayerFacade->GetVideoTrackType(TrackIndex, FormatIndex)
```

<a id="sym-1462677"></a>

## UMediaPlayer::GetViewRotation

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 485 · function

```
FRotator UMediaPlayer::GetViewRotation() const
```

AST · строки 485–495

```
487 Объявляет — FQuat OutOrientation;
489 Если (!PlayerFacade->GetViewOrientation(OutOrientation))
491   Возвращает FRotator::ZeroRotator
494 Возвращает OutOrientation.Rotator()
```

<a id="sym-1462678"></a>

## UMediaPlayer::GetTimeDelay

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 498 · function

```
FTimespan UMediaPlayer::GetTimeDelay() const
```

AST · строки 498–501

```
500 Возвращает PlayerFacade->TimeDelay
```

<a id="sym-1462679"></a>

## UMediaPlayer::HasError

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 504 · function

```
bool UMediaPlayer::HasError() const
```

Возвращает результат PlayerFacade->HasError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает PlayerFacade->HasError()
```

<a id="sym-1462680"></a>

## UMediaPlayer::IsBuffering

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 510 · function

```
bool UMediaPlayer::IsBuffering() const
```

Возвращает результат PlayerFacade->IsBuffering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает PlayerFacade->IsBuffering()
```

<a id="sym-1462681"></a>

## UMediaPlayer::IsConnecting

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 516 · function

```
bool UMediaPlayer::IsConnecting() const
```

Возвращает результат PlayerFacade->IsConnecting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает PlayerFacade->IsConnecting()
```

<a id="sym-1462682"></a>

## UMediaPlayer::IsLooping

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 522 · function

```
bool UMediaPlayer::IsLooping() const
```

Возвращает результат PlayerFacade->IsLooping без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает PlayerFacade->IsLooping()
```

<a id="sym-1462683"></a>

## UMediaPlayer::IsPaused

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 528 · function

```
bool UMediaPlayer::IsPaused() const
```

Возвращает результат PlayerFacade->IsPaused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает PlayerFacade->IsPaused()
```

<a id="sym-1462684"></a>

## UMediaPlayer::IsPlaying

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 534 · function

```
bool UMediaPlayer::IsPlaying() const
```

Возвращает результат PlayerFacade->IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает PlayerFacade->IsPlaying()
```

<a id="sym-1462685"></a>

## UMediaPlayer::IsPreparing

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 540 · function

```
bool UMediaPlayer::IsPreparing() const
```

Возвращает результат PlayerFacade->IsPreparing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает PlayerFacade->IsPreparing()
```

<a id="sym-1462686"></a>

## UMediaPlayer::IsClosed

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 546 · function

```
bool UMediaPlayer::IsClosed() const
```

Возвращает результат PlayerFacade->IsClosed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает PlayerFacade->IsClosed()
```

<a id="sym-1462687"></a>

## UMediaPlayer::IsReady

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 551 · function

```
bool UMediaPlayer::IsReady() const
```

Возвращает результат PlayerFacade->IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает PlayerFacade->IsReady()
```

<a id="sym-1462688"></a>

## UMediaPlayer::Next

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 557 · function

```
bool UMediaPlayer::Next()
```

AST · строки 557–589

```
559 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.Next", *GetFName().ToString())
561 Если (Playlist == nullptr)
563   Возвращает false
566 Объявляет — int32 RemainingAttempts = Playlist->Num();
568 Если (RemainingAttempts == 0)
570   Возвращает false
573 Обновляет PlayOnNext операцией |= с PlayerFacade->IsPlaying()
574 Вызывает RegisterWithMediaModule()
576 Цикл с условием — while (RemainingAttempts-- > 0)
578   Объявляет — UMediaSource* NextSource = Shuffle ? Playlist->GetRandom(PlaylistIndex) : Playlist->GetNext(PlaylistIndex);
582   Если ((NextSource != nullptr) && NextSource->Validate() && PlayerFacade->Open(NextSource->GetUrl(), NextSource))
584     Возвращает true
588 Возвращает false
```

<a id="sym-1462689"></a>

## UMediaPlayer::OpenFile

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 592 · function

```
bool UMediaPlayer::OpenFile(const FString & FilePath)
```

AST · строки 592–606

```
594 Вызывает Close()
596 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.OpenFile %ls", *GetFName().ToString(), *FilePath)
598 Вызывает EnsurePlaylist()
600 Если (Playlist == nullptr || !Playlist->AddFile(FilePath))
602   Возвращает false
605 Возвращает Next()
```

<a id="sym-1462690"></a>

## UMediaPlayer::OpenPlaylistIndex

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 609 · function

```
bool UMediaPlayer::OpenPlaylistIndex(UMediaPlaylist * InPlaylist,int32 Index)
```

AST · строки 609–646

```
611 Вызывает Close()
613 Если (InPlaylist == nullptr)
615   Вызывает UE_LOGF(LogMediaAssets, Warning, "%ls.OpenPlaylistIndex called with null MediaPlaylist", *GetFName().ToString())
616   Возвращает false
619 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.OpenSource %ls %i", *GetFName().ToString(), *InPlaylist->GetFName().ToString(), Index)
621 Вызывает SetPlaylistInternal(InPlaylist)
623 Если (Index == INDEX_NONE)
625   Возвращает true
628 Объявляет — UMediaSource* MediaSource = Playlist->Get(Index);
630 Если (MediaSource == nullptr)
632   Вызывает UE_LOGF(LogMediaAssets, Warning, "%ls.OpenPlaylistIndex called with invalid PlaylistIndex %i", *GetFName().ToString(), Index)
633   Возвращает false
636 Записывает в PlaylistIndex значение Index
638 Если (!MediaSource->Validate())
640   Вызывает UE_LOGF(LogMediaAssets, Error, "Failed to validate media source %ls (%ls)", *MediaSource->GetName(), *MediaSource->GetUrl())
641   Возвращает false
644 Вызывает RegisterWithMediaModule()
645 Возвращает PlayerFacade->Open(MediaSource->GetUrl(), MediaSource)
```

<a id="sym-1462691"></a>

## UMediaPlayer::OpenSourceInternal

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 654 · function

```
bool UMediaPlayer::OpenSourceInternal(UMediaSource * MediaSource,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 654–695

```
656 Вызывает Close()
658 Если (MediaSource == nullptr)
660   Вызывает UE_LOGF(LogMediaAssets, Warning, "%ls.OpenSource called with null MediaSource", *GetFName().ToString())
661   Возвращает false
664 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.OpenSource %ls", *GetFName().ToString(), *MediaSource->GetFName().ToString())
666 Если (!MediaSource->Validate())
668   Вызывает UE_LOGF(LogMediaAssets, Error, "Failed to validate media source %ls (%ls)", *MediaSource->GetName(), *MediaSource->GetUrl())
669   Возвращает false
672 Вызывает EnsurePlaylist()
674 Если (Playlist == nullptr)
676   Вызывает UE_LOGF(LogMediaAssets, Error, "Failed to create playlist on opening media source %ls (%ls)", *MediaSource->GetName(), *MediaSource->GetUrl())
677   Возвращает false
680 Вызывает Playlist->Add(MediaSource)
681 Обновляет PlayOnNext операцией |= с PlayerFacade->IsPlaying()
682 Вызывает Playlist->GetNext(PlaylistIndex)
684 Ветка препроцессора — #if WITH_EDITOR
685   Если (FEngineAnalytics::IsAvailable())
687     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
688     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MediaSourceType"), MediaSource->GetClass()->GetName()))
689     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.MediaSourceOpened"), EventAttributes)
693 Вызывает RegisterWithMediaModule()
694 Возвращает PlayerFacade->Open(MediaSource->GetUrl(), MediaSource, PlayerOptions)
```

<a id="sym-1462692"></a>

## UMediaPlayer::OpenSourceWithOptions

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 697 · function

```
bool UMediaPlayer::OpenSourceWithOptions(UMediaSource * MediaSource,const FMediaPlayerOptions & PlayerOptions)
```

Возвращает результат OpenSourceInternal с аргументами MediaSource, &PlayerOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает OpenSourceInternal(MediaSource, &PlayerOptions)
```

<a id="sym-1462693"></a>

## UMediaPlayer::OpenSource

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 702 · function

```
bool UMediaPlayer::OpenSource(UMediaSource * MediaSource)
```

Возвращает результат OpenSourceInternal с аргументами MediaSource, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает OpenSourceInternal(MediaSource, nullptr)
```

<a id="sym-1462694"></a>

## UMediaPlayer::OpenUrl

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 707 · function

```
bool UMediaPlayer::OpenUrl(const FString & Url)
```

AST · строки 707–721

```
709 Вызывает Close()
711 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.OpenUrl %ls", *GetFName().ToString(), *Url)
713 Вызывает EnsurePlaylist()
715 Если (Playlist == nullptr || !Playlist->AddUrl(Url))
717   Возвращает false
720 Возвращает Next()
```

<a id="sym-1462695"></a>

## UMediaPlayer::Pause

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 724 · function

```
bool UMediaPlayer::Pause()
```

AST · строки 724–728

```
726 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.Pause", *GetFName().ToString())
727 Возвращает PlayerFacade->SetRate(0.0f)
```

<a id="sym-1462696"></a>

## UMediaPlayer::Play

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 731 · function

```
bool UMediaPlayer::Play()
```

AST · строки 731–735

```
733 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.Play", *GetFName().ToString())
734 Возвращает PlayerFacade->SetRate(1.0f)
```

<a id="sym-1462697"></a>

## UMediaPlayer::PlayAndSeek

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 737 · function

```
void UMediaPlayer::PlayAndSeek()
```

AST · строки 737–747

```
739 Записывает в PlayOnNext значение false
740 Если (Play())
742   Если (PlayerFacade->ActivePlayerOptions.IsSet() && !PlayerFacade->ActivePlayerOptions->SeekTime.IsZero() && SupportsSeeking() && PlayerFacade->ActivePlayerOptions->SeekTimeType == EMediaPlayerOptionSeekTimeType::RelativeToStartTime)
744     Вызывает Seek(PlayerFacade->ActivePlayerOptions->SeekTime)
```

<a id="sym-1462698"></a>

## UMediaPlayer::Previous

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 750 · function

```
bool UMediaPlayer::Previous()
```

AST · строки 750–782

```
752 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.Previous", *GetFName().ToString())
754 Если (Playlist == nullptr)
756   Возвращает false
759 Объявляет — int32 RemainingAttempts = Playlist->Num();
761 Если (RemainingAttempts == 0)
763   Возвращает false
766 Обновляет PlayOnNext операцией |= с PlayerFacade->IsPlaying()
767 Вызывает RegisterWithMediaModule()
769 Цикл с условием — while (--RemainingAttempts >= 0)
771   Объявляет — UMediaSource* PrevSource = Shuffle ? Playlist->GetRandom(PlaylistIndex) : Playlist->GetPrevious(PlaylistIndex);
775   Если ((PrevSource != nullptr) && PrevSource->Validate() && PlayerFacade->Open(PrevSource->GetUrl(), PrevSource))
777     Возвращает true
781 Возвращает false
```

<a id="sym-1462699"></a>

## UMediaPlayer::Reopen

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 785 · function

```
bool UMediaPlayer::Reopen()
```

AST · строки 785–793

```
787 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.Reopen", *GetFName().ToString())
788 Если (Playlist == nullptr)
790   Возвращает false
792 Возвращает OpenPlaylistIndex(Playlist, PlaylistIndex)
```

<a id="sym-1462700"></a>

## UMediaPlayer::Rewind

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 796 · function

```
bool UMediaPlayer::Rewind()
```

AST · строки 796–800

```
798 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.Rewind", *GetFName().ToString())
799 Возвращает Seek(FTimespan::Zero())
```

<a id="sym-1462701"></a>

## UMediaPlayer::Seek

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 803 · function

```
bool UMediaPlayer::Seek(const FTimespan & Time)
```

AST · строки 803–807

```
805 Вызывает UE_LOGF(LogMediaAssets, VeryVerbose, "%ls.Seek %ls", *GetFName().ToString(), *Time.ToString(TEXT("%h:%m:%s.%t")))
806 Возвращает PlayerFacade->Seek(Time)
```

<a id="sym-1462702"></a>

## UMediaPlayer::Scrub

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 809 · function

```
bool UMediaPlayer::Scrub(const FTimespan & Time)
```

AST · строки 809–818

```
811 Если (PlayerFacade->IsSeeking())
813   Вызывает UE_LOGF(LogMediaAssets, VeryVerbose, "%ls.Scrub %ls", *GetFName().ToString(), *Time.ToString(TEXT("%h:%m:%s.%t")))
814   Вызывает PlayerFacade->SetNextSeek(Time)
815   Возвращает true
817 Возвращает Seek(Time)
```

<a id="sym-1462703"></a>

## UMediaPlayer::SelectTrack

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 820 · function

```
bool UMediaPlayer::SelectTrack(EMediaPlayerTrack TrackType,int32 TrackIndex)
```

AST · строки 820–824

```
822 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SelectTrack %ls %i", *GetFName().ToString(), *UEnum::GetValueAsString(TEXT("MediaAssets.EMediaPlayerTrack"), TrackType), TrackIndex)
823 Возвращает PlayerFacade->SelectTrack((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1462704"></a>

## UMediaPlayer::SetBlockOnTime

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 827 · function

```
void UMediaPlayer::SetBlockOnTime(const FTimespan & Time)
```

AST · строки 827–831

```
829 Вызывает UE_LOGF(LogMediaAssets, VeryVerbose, "%ls.SetBlockOnTime %ls", *GetFName().ToString(), *Time.ToString(TEXT("%h:%m:%s.%t")))
830 Возвращает PlayerFacade->SetBlockOnTime(Time)
```

<a id="sym-1462705"></a>

## UMediaPlayer::SetBlockOnTimeRange

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 834 · function

```
void UMediaPlayer::SetBlockOnTimeRange(const TRange<FTimespan> & TimeRange)
```

AST · строки 834–839

```
836 Вызывает UE_LOGF(LogMediaAssets, VeryVerbose, "%ls.SetBlockOnRange [%ls, %ls]", *GetFName().ToString(), *TimeRange.GetLowerBoundValue().ToString(TEXT("%h:%m:%s.%t")), *TimeRange.GetUpperBoundValue().ToString(TEXT("%h:%m:%s.%t")))
838 Возвращает PlayerFacade->SetBlockOnTimeRange(TimeRange)
```

<a id="sym-1462706"></a>

## UMediaPlayer::SetDesiredPlayerName

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 842 · function

```
void UMediaPlayer::SetDesiredPlayerName(FName PlayerName)
```

AST · строки 842–846

```
844 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetDesiredPlayerName %ls", *GetFName().ToString(), *PlayerName.ToString())
845 Записывает в PlayerFacade->DesiredPlayerName значение PlayerName
```

<a id="sym-1462707"></a>

## UMediaPlayer::SetLooping

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 849 · function

```
bool UMediaPlayer::SetLooping(bool Looping)
```

AST · строки 849–858

```
851 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
853 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetLooping %ls", *GetFName().ToString(), *(Looping ? CoreTexts.True : CoreTexts.False).ToString())
855 Записывает в Loop значение Looping
857 Возвращает PlayerFacade->SetLooping(Loop && (!Playlist || Playlist->Num() == 1))
```

<a id="sym-1462708"></a>

## UMediaPlayer::SetMediaOptions

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 861 · function

```
void UMediaPlayer::SetMediaOptions(const UMediaSource * Options)
```

AST · строки 861–865

```
863 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetMediaOptions", *GetFName().ToString())
864 Вызывает PlayerFacade->SetMediaOptions(Options)
```

<a id="sym-1462709"></a>

## UMediaPlayer::SetRate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 868 · function

```
bool UMediaPlayer::SetRate(float Rate)
```

AST · строки 868–872

```
870 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetRate %f", *GetFName().ToString(), Rate)
871 Возвращает PlayerFacade->SetRate(Rate)
```

<a id="sym-1462710"></a>

## UMediaPlayer::SetNativeVolume

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 875 · function

```
bool UMediaPlayer::SetNativeVolume(float Volume)
```

Возвращает результат PlayerFacade->SetNativeVolume с аргументами Volume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–878

```
877 Возвращает PlayerFacade->SetNativeVolume(Volume)
```

<a id="sym-1462711"></a>

## UMediaPlayer::SetTrackFormat

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 881 · function

```
bool UMediaPlayer::SetTrackFormat(EMediaPlayerTrack TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 881–885

```
883 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetTrackFormat %ls %i %i", *GetFName().ToString(), *UEnum::GetValueAsString(TEXT("MediaAssets.EMediaPlayerTrack"), TrackType), TrackIndex, FormatIndex)
884 Возвращает PlayerFacade->SetTrackFormat((EMediaTrackType)TrackType, TrackIndex, FormatIndex)
```

<a id="sym-1462712"></a>

## UMediaPlayer::SetVideoTrackFrameRate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 888 · function

```
bool UMediaPlayer::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

AST · строки 888–892

```
890 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetVideoTrackFrameRate %i %i %f", *GetFName().ToString(), TrackIndex, FormatIndex, FrameRate)
891 Возвращает PlayerFacade->SetVideoTrackFrameRate(TrackIndex, FormatIndex, FrameRate)
```

<a id="sym-1462713"></a>

## UMediaPlayer::SetViewField

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 894 · function

```
bool UMediaPlayer::SetViewField(float Horizontal,float Vertical,bool Absolute)
```

AST · строки 894–900

```
896 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
898 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetViewField %f %f %ls", *GetFName().ToString(), Horizontal, Vertical, *(Absolute ? CoreTexts.True : CoreTexts.False).ToString())
899 Возвращает PlayerFacade->SetViewField(Horizontal, Vertical, Absolute)
```

<a id="sym-1462714"></a>

## UMediaPlayer::SetViewRotation

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 903 · function

```
bool UMediaPlayer::SetViewRotation(const FRotator & Rotation,bool Absolute)
```

AST · строки 903–909

```
905 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
907 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetViewRotation %ls %ls", *GetFName().ToString(), *Rotation.ToString(), *(Absolute ? CoreTexts.True : CoreTexts.False).ToString())
908 Возвращает PlayerFacade->SetViewOrientation(FQuat(Rotation), Absolute)
```

<a id="sym-1462715"></a>

## UMediaPlayer::SetTimeDelay

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 912 · function

```
void UMediaPlayer::SetTimeDelay(FTimespan InTimeDelay)
```

AST · строки 912–916

```
914 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.SetTimeDelay %ls", *GetFName().ToString(), *InTimeDelay.ToString())
915 Записывает в PlayerFacade->TimeDelay значение InTimeDelay
```

<a id="sym-1462716"></a>

## UMediaPlayer::SupportsRate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 919 · function

```
bool UMediaPlayer::SupportsRate(float Rate,bool Unthinned) const
```

Возвращает результат PlayerFacade->SupportsRate с аргументами Rate, Unthinned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает PlayerFacade->SupportsRate(Rate, Unthinned)
```

<a id="sym-1462717"></a>

## UMediaPlayer::SupportsScrubbing

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 925 · function

```
bool UMediaPlayer::SupportsScrubbing() const
```

Возвращает результат PlayerFacade->CanScrub без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает PlayerFacade->CanScrub()
```

<a id="sym-1462718"></a>

## UMediaPlayer::SupportsSeeking

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 931 · function

```
bool UMediaPlayer::SupportsSeeking() const
```

Возвращает результат PlayerFacade->CanSeek без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–934

```
933 Возвращает PlayerFacade->CanSeek()
```

<a id="sym-1462719"></a>

## UMediaPlayer::SupportsPlaybackTimeRange

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 936 · function

```
bool UMediaPlayer::SupportsPlaybackTimeRange() const
```

Возвращает результат PlayerFacade->SupportsPlaybackTimeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–939

```
938 Возвращает PlayerFacade->SupportsPlaybackTimeRange()
```

<a id="sym-1462720"></a>

## UMediaPlayer::GetPlaybackTimeRange

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 941 · function

```
TRange<FTimespan> UMediaPlayer::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet)
```

Возвращает результат PlayerFacade->GetPlaybackTimeRange с аргументами InRangeToGet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–944

```
943 Возвращает PlayerFacade->GetPlaybackTimeRange(InRangeToGet)
```

<a id="sym-1462721"></a>

## UMediaPlayer::SetPlaybackTimeRange

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 946 · function

```
bool UMediaPlayer::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

AST · строки 946–951

```
948 Вызывает UE_LOGF(LogMediaAssets, VeryVerbose, "%ls.SetPlaybackTimeRange [%ls, %ls]", *GetFName().ToString(), *InTimeRange.GetLowerBoundValue().ToString(TEXT("%h:%m:%s.%t")), *InTimeRange.GetUpperBoundValue().ToString(TEXT("%h:%m:%s.%t")))
950 Возвращает PlayerFacade->SetPlaybackTimeRange(InTimeRange)
```

<a id="sym-1462722"></a>

## UMediaPlayer::GetPlaybackTimeRange

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 953 · function

```
FFloatInterval UMediaPlayer::GetPlaybackTimeRange(EMediaTimeRangeBPType InRangeToGet)
```

AST · строки 953–963

```
955 Объявляет — TRange<FTimespan> r = GetPlaybackTimeRange(static_cast<EMediaTimeRangeType>(InRangeToGet));
956 Объявляет — FDoubleInterval i;
957 Записывает в i.Min значение !r.IsEmpty() ? r.GetLowerBoundValue().GetTotalSeconds() : -1.0
958 Записывает в i.Max значение !r.IsEmpty() ? r.GetUpperBoundValue().GetTotalSeconds() : -1.0
959 Объявляет — FFloatInterval Imprecise;
960 Записывает в Imprecise.Min значение (float) i.Min
961 Записывает в Imprecise.Max значение (float) i.Max
962 Возвращает Imprecise
```

<a id="sym-1462723"></a>

## UMediaPlayer::SetPlaybackTimeRange

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 965 · function

```
bool UMediaPlayer::SetPlaybackTimeRange(FFloatInterval InTimeRange)
```

AST · строки 965–968

```
967 Возвращает SetPlaybackTimeRange(TRange<FTimespan>(FTimespan::FromSeconds(InTimeRange.Min), FTimespan::FromSeconds(InTimeRange.Max)))
```

<a id="sym-1462724"></a>

## UMediaPlayer::PausePIE

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 973 · function

```
void UMediaPlayer::PausePIE()
```

AST · строки 973–983

```
975 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.PausePIE", *GetFName().ToString())
977 Записывает в WasPlayingInPIE значение IsPlaying()
979 Если (WasPlayingInPIE)
981   Вызывает Pause()
```

<a id="sym-1462725"></a>

## UMediaPlayer::ResumePIE

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 986 · function

```
void UMediaPlayer::ResumePIE()
```

AST · строки 986–994

```
988 Вызывает UE_LOGF(LogMediaAssets, Verbose, "%ls.ResumePIE", *GetFName().ToString())
990 Если (WasPlayingInPIE)
992   Вызывает Play()
```

<a id="sym-1462726"></a>

## UMediaPlayer::BeginDestroy

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1002 · function

```
void UMediaPlayer::BeginDestroy()
```

AST · строки 1002–1007

```
1004 Вызывает CleanUpBeforeDestroy()
1006 Вызывает Super::BeginDestroy()
```

<a id="sym-1462727"></a>

## UMediaPlayer::GetDesc

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1009 · function

```
FString UMediaPlayer::GetDesc()
```

Возвращает результат TEXT с аргументами "UMediaPlayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1009–1012

```
1011 Возвращает TEXT("UMediaPlayer")
```

<a id="sym-1462728"></a>

## UMediaPlayer::PostDuplicate

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1015 · function

```
void UMediaPlayer::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1015–1029

```
1017 Вызывает Super::PostDuplicate(bDuplicateForPIE)
1019 Если (!HasAnyFlags(RF_ClassDefaultObject))
1021   Записывает в PlayerGuid значение FGuid::NewGuid()
1022   Вызывает PlayerFacade->SetGuid(PlayerGuid)
1024   Если (!Playlist)
1026     Записывает в Playlist значение NewObject<UMediaPlaylist>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Transient)
```

<a id="sym-1462729"></a>

## UMediaPlayer::PostInitProperties

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1032 · function

```
void UMediaPlayer::PostInitProperties()
```

AST · строки 1032–1043

```
1034 Вызывает Super::PostInitProperties()
1036 Если (!HasAnyFlags(RF_ClassDefaultObject))
1039   Вызывает PlayerFacade->SetGuid(PlayerGuid)
1041   Вызывает RegisterWithMediaModule()
```

<a id="sym-1462730"></a>

## UMediaPlayer::RegisterWithMediaModule

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1046 · function

```
void UMediaPlayer::RegisterWithMediaModule()
```

AST · строки 1046–1075

```
1048 Если (RegisteredWithMediaModule)
1050   Завершает вызов без значения
1053 Объявляет — IMediaModule* MediaModule = nullptr;
1054 Если (IsInGameThread())
1057   Записывает в MediaModule значение FModuleManager::LoadModulePtr<IMediaModule>(MediaModuleName)
1059 Иначе
1062   Записывает в MediaModule значение FModuleManager::GetModulePtr<IMediaModule>(MediaModuleName)
1065 Если (MediaModule != nullptr)
1068   Вызывает MediaModule->GetClock().AddSink(PlayerFacade.ToSharedRef())
1069   Записывает в RegisteredWithMediaModule значение true
1071 Иначе
1073   Вызывает UE_LOGF(LogMediaAssets, Warning, "Failed to register media player '%ls' due to module 'Media' not being loaded yet.", *GetName())
```

<a id="sym-1462731"></a>

## UMediaPlayer::UnregisterWithMediaModule

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1077 · function

```
void UMediaPlayer::UnregisterWithMediaModule()
```

AST · строки 1077–1084

```
1079 Если (IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>(MediaModuleName))
1081   Вызывает MediaModule->GetClock().RemoveSink(PlayerFacade.ToSharedRef())
1082   Записывает в RegisteredWithMediaModule значение false
```

<a id="sym-1462732"></a>

## UMediaPlayer::PostLoad

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1086 · function

```
void UMediaPlayer::PostLoad()
```

AST · строки 1086–1094

```
1088 Вызывает Super::PostLoad()
1090 Если (!HasAnyFlags(RF_ClassDefaultObject))
1092   Вызывает PlayerFacade->SetGuid(PlayerGuid)
```

<a id="sym-1462733"></a>

## UMediaPlayer::PostEditChangeProperty

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1099 · function

```
void UMediaPlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1099–1115

```
1101 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
1105 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMediaPlayer, Loop))
1107   Вызывает SetLooping(Loop)
1109 Иначе
1109   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMediaPlayer, TimeDelay))
1111     Вызывает SetTimeDelay(TimeDelay)
1114 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1462734"></a>

## UMediaPlayer::CreateProxyData

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1122 · function

```
TSharedPtr<Audio::IProxyData> UMediaPlayer::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 1122–1130

```
1125 Если (!Proxy.IsValid())
1127   Записывает в Proxy значение MakeShared<FMediaPlayerProxy, ESPMode::ThreadSafe>(this)
1129 Возвращает Proxy
```

<a id="sym-1462735"></a>

## UMediaPlayer::HandlePlayerMediaEvent

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1136 · function

```
void UMediaPlayer::HandlePlayerMediaEvent(EMediaEvent Event)
```

AST · строки 1136–1232

```
1138 Вызывает MediaEvent.Broadcast(Event)
1140 Объявляет — bool bPlayOnOpen = false;
1142 Выбор ветви — switch(Event)
1144   Ветка EMediaEvent::MediaClosed
1145     Вызывает OnMediaClosed.Broadcast()
1146     Выходит из ближайшего цикла или switch — break;
1148   Ветка EMediaEvent::MediaOpened
1149     Вызывает PlayerFacade->SetCacheWindow(CacheAhead, FApp::IsGame() ? CacheBehindGame : CacheBehind)
1150     Если (PlayerFacade->ActivePlayerOptions.IsSet() && PlayerFacade->ActivePlayerOptions->Loop != EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting)
1152       Вызывает PlayerFacade->SetLooping(PlayerFacade->ActivePlayerOptions->Loop == EMediaPlayerOptionBooleanOverride::Enabled)
1154     Иначе
1156       Вызывает PlayerFacade->SetLooping(Loop && (!Playlist || Playlist->Num() == 1))
1158     Вызывает PlayerFacade->SetViewField(HorizontalFieldOfView, VerticalFieldOfView, true)
1159     Вызывает PlayerFacade->SetViewOrientation(FQuat(ViewRotation), true)
1160     Записывает в PlayerFacade->TimeDelay значение TimeDelay
1162     Вызывает OnMediaOpened.Broadcast(PlayerFacade->GetUrl())
1164     Если (PlayerFacade->ActivePlayerOptions.IsSet() && PlayerFacade->ActivePlayerOptions->PlayOnOpen != EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting)
1166       Записывает в bPlayOnOpen значение (PlayerFacade->ActivePlayerOptions->PlayOnOpen == EMediaPlayerOptionBooleanOverride::Enabled)
1168     Иначе
1170       Записывает в bPlayOnOpen значение (PlayOnOpen || PlayOnNext)
1173     Если (bPlayOnOpen)
1175       Вызывает PlayAndSeek()
1177     Выходит из ближайшего цикла или switch — break;
1179   Ветка EMediaEvent::MediaOpenFailed
1180     Вызывает OnMediaOpenFailed.Broadcast(PlayerFacade->GetUrl())
1182     Если (Playlist)
1184       Если ((Loop && (Playlist->Num() != 1)) || (PlaylistIndex + 1 < Playlist->Num()))
1186         Вызывает Next()
1189     Выходит из ближайшего цикла или switch — break;
1191   Ветка EMediaEvent::PlaybackEndReached
1192     Вызывает OnEndReached.Broadcast()
1194     Если (Playlist)
1196       Если ((Loop && (Playlist->Num() != 1)) || (PlaylistIndex + 1 < Playlist->Num()))
1198         Записывает в PlayOnNext значение true
1199         Вызывает Next()
1202     Выходит из ближайшего цикла или switch — break;
1204   Ветка EMediaEvent::PlaybackResumed
1205     Вызывает OnPlaybackResumed.Broadcast()
1206     Выходит из ближайшего цикла или switch — break;
1208   Ветка EMediaEvent::PlaybackSuspended
1209     Вызывает OnPlaybackSuspended.Broadcast()
1210     Выходит из ближайшего цикла или switch — break;
1212   Ветка EMediaEvent::SeekCompleted
1213     Вызывает OnSeekCompleted.Broadcast()
1214     Выходит из ближайшего цикла или switch — break;
1216   Ветка EMediaEvent::TracksChanged
1217     Вызывает OnTracksChanged.Broadcast()
1218     Выходит из ближайшего цикла или switch — break;
1220   Ветка EMediaEvent::MetadataChanged
1221     Вызывает OnMetadataChanged.Broadcast()
1222     Выходит из ближайшего цикла или switch — break;
1224   Ветка EMediaEvent::MediaBuffering
1225     Вызывает OnBufferingStart.Broadcast()
1226     Выходит из ближайшего цикла или switch — break;
1228   Ветка EMediaEvent::MediaBufferingComplete
1229     Вызывает OnBufferingCompleted.Broadcast()
1230     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1462736"></a>

## FLatentOpenMediaSourceAction::FLatentOpenMediaSourceAction

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1251 · function

```
FLatentOpenMediaSourceAction::FLatentOpenMediaSourceAction(const FLatentActionInfo & LatentInfo,UMediaPlayer * InMediaPlayer,UMediaSource * InMediaSource,const FMediaPlayerOptions & InOptions,bool & InSuccess)
```

AST · строки 1251–1280

```
1252 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , MediaPlayer(InMediaPlayer) , TimeRemaining(10.0) , OutSuccess(InSuccess) , bSawError(false) , bSawMediaOpened(false) , bSawMediaOpenFailed(false) , bSawSeekCompleted(false) , Options(InOptions)
1264 Если (InMediaSource)
1266   Записывает в URL значение InMediaSource->GetUrl()
1268   Вызывает InMediaPlayer->OnMediaEvent().AddRaw(this, &FLatentOpenMediaSourceAction::HandleMediaPlayerEvent)
1269   Если (!InMediaPlayer->OpenSourceWithOptions(InMediaSource, InOptions))
1271     Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Failed initial open: %ls", *URL)
1272     Записывает в bSawError значение true
1275 Иначе
1277   Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Failed initial open because no media source given")
1278   Записывает в bSawError значение true
```

<a id="sym-1462737"></a>

## FLatentOpenMediaSourceAction::~FLatentOpenMediaSourceAction

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1282 · function

```
FLatentOpenMediaSourceAction::~FLatentOpenMediaSourceAction()
```

Передаёт управление UnregisterMediaEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1282–1285

```
1284 Вызывает UnregisterMediaEvent()
```

<a id="sym-1462738"></a>

## FLatentOpenMediaSourceAction::UnregisterMediaEvent

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1287 · function

```
void FLatentOpenMediaSourceAction::UnregisterMediaEvent()
```

AST · строки 1287–1293

```
1289 Если (MediaPlayer.IsValid())
1291   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
```

<a id="sym-1462739"></a>

## FLatentOpenMediaSourceAction::HandleMediaPlayerEvent

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1295 · function

```
void FLatentOpenMediaSourceAction::HandleMediaPlayerEvent(EMediaEvent Event)
```

AST · строки 1295–1311

```
1297 Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Saw event: %ls", *MediaUtils::EventToString(Event))
1299 Выбор ветви — switch (Event)
1301   Ветка EMediaEvent::MediaOpened
1302     Записывает в bSawMediaOpened значение true
1303     Выходит из ближайшего цикла или switch — break;
1304   Ветка EMediaEvent::MediaOpenFailed
1305     Записывает в bSawMediaOpenFailed значение true
1306     Выходит из ближайшего цикла или switch — break;
1307   Ветка EMediaEvent::SeekCompleted
1308     Записывает в bSawSeekCompleted значение true
1309     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1462740"></a>

## FLatentOpenMediaSourceAction::FailedOperation

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1313 · function

```
void FLatentOpenMediaSourceAction::FailedOperation(FLatentResponse & Response)
```

AST · строки 1313–1317

```
1315 Записывает в OutSuccess значение false
1316 Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1462741"></a>

## FLatentOpenMediaSourceAction::UpdateOperation

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1319 · function

```
void FLatentOpenMediaSourceAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 1319–1406

```
1321 Если (bSawMediaOpenFailed)
1323   Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Saw media open failed event. %ls", *URL)
1324   Вызывает FailedOperation(Response)
1325   Завершает вызов без значения
1328 Если (!MediaPlayer.IsValid() || MediaPlayer.IsStale())
1330   Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Media player object was deleted. %ls", *URL)
1331   Вызывает FailedOperation(Response)
1332   Завершает вызов без значения
1335 Если (bSawError || MediaPlayer->HasError())
1337   Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Media player is in Error state. %ls", *URL)
1338   Вызывает FailedOperation(Response)
1339   Завершает вызов без значения
1342 Если (MediaPlayer->IsClosed())
1344   Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Media player is closed. %ls", *URL)
1345   Вызывает FailedOperation(Response)
1346   Завершает вызов без значения
1349 Если (MediaPlayer->IsPreparing())
1351   Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Is preparing ...")
1353 Иначе
1353   Если (MediaPlayer->IsReady())
1355     Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: IsReady() ... %ls", *URL)
1357     Если (bSawMediaOpened)
1359       Если (!Options.SeekTime.IsZero())
1361         Если (bSawSeekCompleted)
1363           Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Triggering output pin after seek completed. Success: %d, %ls", OutSuccess, *URL)
1364           Записывает в OutSuccess значение true
1365           Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
1366           Завершает вызов без значения
1368         Иначе
1370           Если (Options.SeekTime < FTimespan::FromSeconds(0) || Options.SeekTime > MediaPlayer->GetDuration())
1372             Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Media player seeking to time out of bounds. Seek: %ls, Duration: %ls, URL: %ls", *Options.SeekTime.ToString(), *MediaPlayer->GetDuration().ToString(), *URL)
1374             Вызывает FailedOperation(Response)
1375             Завершает вызов без значения
1377           Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Waiting for seek completed event ...")
1380       Иначе
1382         Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Triggering output pin after opened event. Success: %d, %ls", OutSuccess, *URL)
1383         Записывает в OutSuccess значение true
1384         Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
1385         Завершает вызов без значения
1388     Иначе
1390       Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Waiting for opened event ...")
1393   Иначе
1395     Вызывает UE_LOGF(LogMediaAssets, Verbose, "Open Media Latent: Waiting for IsReady() ...")
1399 Обновляет TimeRemaining операцией -= с Response.ElapsedTime()
1400 Если (TimeRemaining <= 0.0f)
1402   Вызывает UE_LOGF(LogMediaAssets, Warning, "Open Media Latent: Timed out. %ls", *URL)
1403   Вызывает FailedOperation(Response)
1404   Завершает вызов без значения
```

<a id="sym-1462742"></a>

## FLatentOpenMediaSourceAction::GetDescription

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1410 · function

```
FString FLatentOpenMediaSourceAction::GetDescription() const
```

AST · строки 1410–1413

```
1412 Возвращает FString::Printf(TEXT("Opening Media: %s"), *URL)
```

<a id="sym-1462743"></a>

## UMediaPlayer::OpenSourceLatent

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1417 · function

```
void UMediaPlayer::OpenSourceLatent(const UObject * WorldContextObject,FLatentActionInfo LatentInfo,UMediaSource * MediaSource,const FMediaPlayerOptions & Options,bool & bSuccess)
```

AST · строки 1417–1430

```
1419 Записывает в bSuccess значение false
1421 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1423   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
1424   Если (LatentManager.FindExistingAction<FLatentOpenMediaSourceAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1426     Объявляет — FLatentOpenMediaSourceAction* NewAction = new FLatentOpenMediaSourceAction(LatentInfo, this, MediaSource, Options, bSuccess);
1427     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
```

<a id="sym-1462744"></a>

## FMediaPlayerProxy::FMediaPlayerProxy

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1435 · function

```
FMediaPlayerProxy::FMediaPlayerProxy(UMediaPlayer * Player)
```

AST · строки 1435–1439

```
1437 Записывает в PlayerFacade значение Player->GetPlayerFacade()
1438 Записывает в TypeHash значение GetTypeHash(Player)
```

<a id="sym-1462745"></a>

## FMediaPlayerProxy::FMediaPlayerProxy

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1441 · prototype

```
FMediaPlayerProxy::FMediaPlayerProxy(const FMediaPlayerProxy & Other)
```

Явное объявление · строки 1441–1441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462746"></a>

## FMediaPlayerProxy::~FMediaPlayerProxy

Source/Runtime/MediaAssets/Private/Assets/MediaPlayer.cpp, строка 1443 · function

```
FMediaPlayerProxy::~FMediaPlayerProxy()
```

AST · строки 1443–1445

```
1444 Пустое тело функции.
```

<a id="sym-1462747"></a>

## UMediaPlaylist::Add

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 19 · function

```
bool UMediaPlaylist::Add(UMediaSource * MediaSource)
```

AST · строки 19–29

```
21 Если (MediaSource == nullptr)
23   Возвращает false
26 Вызывает Items.Add(MediaSource)
28 Возвращает true
```

<a id="sym-1462748"></a>

## UMediaPlaylist::AddFile

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 32 · function

```
bool UMediaPlaylist::AddFile(const FString & FilePath)
```

AST · строки 32–46

```
34 Если (FilePath.IsEmpty())
36   Возвращает false
39 Объявляет — const FString FileName = FPaths::GetBaseFilename(FilePath);
40 Объявляет — const FName ObjectName = MakeUniqueObjectName(GetTransientPackage(), UFileMediaSource::StaticClass(), FName(*FileName));
42 Объявляет — auto MediaSource = NewObject<UFileMediaSource>(GetTransientPackage(), ObjectName, RF_Transactional | RF_Transient);
43 Вызывает MediaSource->SetFilePath(FilePath)
45 Возвращает Add(MediaSource)
```

<a id="sym-1462749"></a>

## UMediaPlaylist::AddUrl

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 49 · function

```
bool UMediaPlaylist::AddUrl(const FString & Url)
```

AST · строки 49–67

```
51 Если (Url.IsEmpty())
53   Возвращает false
56 Объявляет — auto MediaSource = NewObject<UStreamMediaSource>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Transient);
57 Записывает в MediaSource->StreamUrl значение Url
59 Если (!MediaSource->Validate())
61   Вызывает UE_LOGF(LogMediaAssets, Error, "Failed to validate URL %ls", *Url)
63   Возвращает false
66 Возвращает Add(MediaSource)
```

<a id="sym-1462750"></a>

## UMediaPlaylist::Get

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 70 · function

```
UMediaSource * UMediaPlaylist::Get(int32 Index)
```

AST · строки 70–78

```
72 Если (!Items.IsValidIndex(Index))
74   Возвращает nullptr
77 Возвращает Items[Index]
```

<a id="sym-1462751"></a>

## UMediaPlaylist::GetNext

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 81 · function

```
UMediaSource * UMediaPlaylist::GetNext(int32 & InOutIndex)
```

AST · строки 81–94

```
83 Если (Items.Num() > 0)
85   Записывает в InOutIndex значение FMath::Clamp(InOutIndex, (int32)INDEX_NONE, Items.Num() - 1) + 1
86   Обновляет InOutIndex операцией %= с Items.Num()
88   Возвращает Items[InOutIndex]
91 Записывает в InOutIndex значение INDEX_NONE
93 Возвращает nullptr
```

<a id="sym-1462752"></a>

## UMediaPlaylist::GetPrevious

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 97 · function

```
UMediaSource * UMediaPlaylist::GetPrevious(int32 & InOutIndex)
```

AST · строки 97–111

```
99 Если (Items.Num() > 0)
101   Записывает в InOutIndex значение FMath::Clamp(InOutIndex, 0, Items.Num()) - 1
102   Обновляет InOutIndex операцией += с Items.Num()
103   Обновляет InOutIndex операцией %= с Items.Num()
105   Возвращает Items[InOutIndex]
108 Записывает в InOutIndex значение INDEX_NONE
110 Возвращает nullptr
```

<a id="sym-1462753"></a>

## UMediaPlaylist::GetRandom

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 114 · function

```
UMediaSource * UMediaPlaylist::GetRandom(int32 & OutIndex)
```

AST · строки 114–126

```
116 Если (Items.Num() == 0)
118   Записывает в OutIndex значение INDEX_NONE
120   Возвращает nullptr
123 Записывает в OutIndex значение FMath::RandHelper(Items.Num() - 1)
125 Возвращает Items[OutIndex]
```

<a id="sym-1462754"></a>

## UMediaPlaylist::Insert

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 129 · function

```
void UMediaPlaylist::Insert(UMediaSource * MediaSource,int32 Index)
```

AST · строки 129–133

```
131 Записывает в Index значение FMath::Clamp(Index, 0, Items.Num())
132 Вызывает Items.Insert(MediaSource, Index)
```

<a id="sym-1462755"></a>

## UMediaPlaylist::Remove

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 136 · function

```
bool UMediaPlaylist::Remove(UMediaSource * MediaSource)
```

AST · строки 136–139

```
138 Возвращает (Items.Remove(MediaSource) > 0)
```

<a id="sym-1462756"></a>

## UMediaPlaylist::RemoveAt

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 142 · function

```
bool UMediaPlaylist::RemoveAt(int32 Index)
```

AST · строки 142–152

```
144 Если (!Items.IsValidIndex(Index))
146   Возвращает false
149 Вызывает Items.RemoveAt(Index)
151 Возвращает true
```

<a id="sym-1462757"></a>

## UMediaPlaylist::Replace

Source/Runtime/MediaAssets/Private/Assets/MediaPlaylist.cpp, строка 155 · function

```
bool UMediaPlaylist::Replace(int32 Index,UMediaSource * Replacement)
```

AST · строки 155–165

```
157 Если (!Items.IsValidIndex(Index))
159   Возвращает false
162 Записывает в Items[Index] значение Replacement
164 Возвращает true
```

<a id="sym-1462758"></a>

## FMediaSoundComponentClockSink::FMediaSoundComponentClockSink

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 38 · function

```
FMediaSoundComponentClockSink::FMediaSoundComponentClockSink(UMediaSoundComponent & InOwner)
```

AST · строки 38–40

```
39 Инициализирует — : Owner(&InOwner)
40 Пустое тело функции.
```

<a id="sym-1462759"></a>

## FMediaSoundComponentClockSink::~FMediaSoundComponentClockSink

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 41 · function

```
FMediaSoundComponentClockSink::~FMediaSoundComponentClockSink()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1462760"></a>

## FMediaSoundComponentClockSink::TickInput

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 44 · function

```
void FMediaSoundComponentClockSink::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 44–50

```
46 Если (UMediaSoundComponent* OwnerPtr = Owner.Get())
48   Вызывает OwnerPtr->UpdatePlayer()
```

<a id="sym-1462761"></a>

## FMediaSoundGenerator::FMediaSoundGenerator

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 56 · function

```
FMediaSoundGenerator::FMediaSoundGenerator(FSoundGeneratorParams & InParams)
```

AST · строки 56–73

```
57 Инициализирует — : Params(InParams)
60 Вызывает SpectrumAnalyzer.Init((float)InParams.SampleRate)
61 Вызывает Resampler.Initialize(InParams.NumChannels, InParams.SampleRate)
63 Объявляет — Audio::FEnvelopeFollowerInitParams EnvelopeInitParams;
64 Записывает в EnvelopeInitParams.SampleRate значение (float)InParams.SampleRate
65 Записывает в EnvelopeInitParams.NumChannels значение 1
66 Вызывает EnvelopeFollower.Init(EnvelopeInitParams)
68 Записывает в CachedRate значение Params.CachedRate
69 Записывает в CachedTime значение Params.CachedTime
70 Записывает в LastPlaySampleTime значение Params.LastPlaySampleTime
72 Вызывает UE_LOGF(LogMediaAssets, Verbose, "MediaSoundComponent: FMediaSoundGenerator Created.")
```

<a id="sym-1462762"></a>

## FMediaSoundGenerator::~FMediaSoundGenerator

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 75 · function

```
FMediaSoundGenerator::~FMediaSoundGenerator()
```

Передаёт управление UE_LOGF с аргументами LogMediaAssets, Verbose, "MediaSoundComponent: FMediaSoundGenerator Destroyed.". Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает UE_LOGF(LogMediaAssets, Verbose, "MediaSoundComponent: FMediaSoundGenerator Destroyed.")
```

<a id="sym-1462763"></a>

## FMediaSoundGenerator::OnEndGenerate

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 80 · function

```
void FMediaSoundGenerator::OnEndGenerate()
```

AST · строки 80–84

```
82 Вызывает UE_LOGF(LogMediaAssets, Verbose, "MediaSoundComponent: OnEndGenerate called.")
83 Вызывает Params.SampleQueue.Reset()
```

<a id="sym-1462764"></a>

## FMediaSoundGenerator::SetCachedData

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 86 · function

```
void FMediaSoundGenerator::SetCachedData(float InCachedRate,const FTimespan & InCachedTime)
```

AST · строки 86–90

```
88 Записывает в CachedRate значение InCachedRate
89 Записывает в CachedTime значение InCachedTime
```

<a id="sym-1462765"></a>

## FMediaSoundGenerator::SetLastPlaySampleTime

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 92 · function

```
void FMediaSoundGenerator::SetLastPlaySampleTime(const FTimespan & InLastPlaySampleTime)
```

Выполняет присваивание LastPlaySampleTime из InLastPlaySampleTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в LastPlaySampleTime значение InLastPlaySampleTime
```

<a id="sym-1462766"></a>

## FMediaSoundGenerator::SetEnableSpectralAnalysis

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 97 · function

```
void FMediaSoundGenerator::SetEnableSpectralAnalysis(bool bInSpectralAnlaysisEnabled)
```

AST · строки 97–101

```
99 Объявляет — FScopeLock Lock(&AnalysisCritSect);
100 Записывает в Params.bSpectralAnalysisEnabled значение bInSpectralAnlaysisEnabled
```

<a id="sym-1462767"></a>

## FMediaSoundGenerator::SetEnableEnvelopeFollowing

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 103 · function

```
void FMediaSoundGenerator::SetEnableEnvelopeFollowing(bool bInEnvelopeFollowingEnabled)
```

AST · строки 103–108

```
105 Объявляет — FScopeLock Lock(&AnalysisCritSect);
106 Записывает в Params.bEnvelopeFollowingEnabled значение bInEnvelopeFollowingEnabled
107 Записывает в CurrentEnvelopeValue значение 0.0f
```

<a id="sym-1462768"></a>

## FMediaSoundGenerator::SetSpectrumAnalyzerSettings

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 110 · function

```
void FMediaSoundGenerator::SetSpectrumAnalyzerSettings(Audio::FSpectrumAnalyzerSettings::EFFTSize InFFTSize,const TArray<float> & InFrequenciesToAnalyze)
```

AST · строки 110–116

```
112 Объявляет — FScopeLock Lock(&AnalysisCritSect);
113 Записывает в Params.SpectrumAnalyzerSettings.FFTSize значение InFFTSize
114 Записывает в Params.FrequenciesToAnalyze значение InFrequenciesToAnalyze
115 Вызывает SpectrumAnalyzer.SetSettings(Params.SpectrumAnalyzerSettings)
```

<a id="sym-1462769"></a>

## FMediaSoundGenerator::SetEnvelopeFollowingSettings

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 118 · function

```
void FMediaSoundGenerator::SetEnvelopeFollowingSettings(int32 InAttackTimeMsec,int32 InReleaseTimeMsec)
```

AST · строки 118–124

```
120 Объявляет — FScopeLock Lock(&AnalysisCritSect);
121 Записывает в Params.EnvelopeFollowerAttackTime значение InAttackTimeMsec
122 Записывает в Params.EnvelopeFollowerReleaseTime значение InReleaseTimeMsec
123 Записывает в bEnvelopeFollowerSettingsChanged значение true
```

<a id="sym-1462770"></a>

## FMediaSoundGenerator::SetSampleQueue

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 126 · function

```
void FMediaSoundGenerator::SetSampleQueue(TSharedPtr<FMediaAudioSampleQueue,ESPMode::ThreadSafe> & InSampleQueue)
```

AST · строки 126–133

```
128 Объявляет — FScopeLock Lock(&SampleQueueCritSect);
129 Записывает в Params.SampleQueue значение InSampleQueue
130 Записывает в Params.PreviousSampleQueueFlushCount значение Params.SampleQueue.IsValid() ? Params.SampleQueue->GetFlushCount() : 0
132 Вызывает UE_LOGF(LogMediaAssets, Verbose, "MediaSoundComponent: SetSampleQueue called with new sample queue.")
```

<a id="sym-1462771"></a>

## FMediaSoundGenerator::GetSpectralData

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 135 · function

```
TArray<FMediaSoundComponentSpectralData> FMediaSoundGenerator::GetSpectralData() const
```

AST · строки 135–155

```
137 Объявляет — FScopeLock Lock(&AnalysisCritSect);
139 Если (Params.bSpectralAnalysisEnabled)
141   Объявляет — Audio::FAsyncSpectrumAnalyzerScopeLock AnalyzerBufferLock(&SpectrumAnalyzer);
143   Объявляет — TArray<FMediaSoundComponentSpectralData> SpectralData;
145   Перебор — for (float Frequency : Params.FrequenciesToAnalyze)
147     Объявляет — FMediaSoundComponentSpectralData Data;
148     Записывает в Data.FrequencyHz значение Frequency
149     Записывает в Data.Magnitude значение SpectrumAnalyzer.GetMagnitudeForFrequency(Frequency)
150     Вызывает SpectralData.Add(Data)
152   Возвращает SpectralData
154 Возвращает TArray<FMediaSoundComponentSpectralData>()
```

<a id="sym-1462772"></a>

## FMediaSoundGenerator::GetNormalizedSpectralData

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 157 · function

```
TArray<FMediaSoundComponentSpectralData> FMediaSoundGenerator::GetNormalizedSpectralData() const
```

AST · строки 157–178

```
159 Объявляет — FScopeLock Lock(&AnalysisCritSect);
161 Если (Params.bSpectralAnalysisEnabled)
163   Объявляет — Audio::FAsyncSpectrumAnalyzerScopeLock AnalyzerBufferLock(&SpectrumAnalyzer);
165   Объявляет — TArray<FMediaSoundComponentSpectralData> SpectralData;
167   Перебор — for (float Frequency : Params.FrequenciesToAnalyze)
169     Объявляет — FMediaSoundComponentSpectralData Data;
170     Записывает в Data.FrequencyHz значение Frequency
171     Записывает в Data.Magnitude значение SpectrumAnalyzer.GetNormalizedMagnitudeForFrequency(Frequency)
172     Вызывает SpectralData.Add(Data)
175   Возвращает SpectralData
177 Возвращает TArray<FMediaSoundComponentSpectralData>()
```

<a id="sym-1462773"></a>

## UMediaSoundComponent::UMediaSoundComponent

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 188 · function

```
UMediaSoundComponent::UMediaSoundComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–213

```
189 Инициализирует — : Super(ObjectInitializer) , Channels(EMediaSoundChannels::Stereo) , DynamicRateAdjustment(false) , RateAdjustmentFactor(0.00000001f) , RateAdjustmentRange(FFloatRange(0.995f, 1.005f)) , CachedRate(0.0f) , CachedTime(FTimespan::Zero()) , RateAdjustment(1.0f) , LastPlaySampleTime(FTimespan::MinValue()) , EnvelopeFollowerAttackTime(10) , EnvelopeFollowerReleaseTime(100) , bSpectralAnalysisEnabled(false) , bEnvelopeFollowingEnabled(false)
203 Записывает в PrimaryComponentTick.bCanEverTick значение true
204 Записывает в bAutoActivate значение true
206 Ветка препроцессора — #if PLATFORM_MAC
207   Записывает в PreferredBufferLength значение 4 * 1024
210 Ветка препроцессора — #if WITH_EDITORONLY_DATA
211   Записывает в bVisualizeComponent значение true
```

<a id="sym-1462774"></a>

## UMediaSoundComponent::~UMediaSoundComponent

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 216 · function

```
UMediaSoundComponent::~UMediaSoundComponent()
```

Передаёт управление RemoveClockSink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает RemoveClockSink()
```

<a id="sym-1462775"></a>

## UMediaSoundComponent::BP_GetAttenuationSettingsToApply

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 225 · function

```
bool UMediaSoundComponent::BP_GetAttenuationSettingsToApply(FSoundAttenuationSettings & OutAttenuationSettings)
```

AST · строки 225–237

```
227 Объявляет — const FSoundAttenuationSettings* SelectedAttenuationSettings = GetSelectedAttenuationSettings();
229 Если (SelectedAttenuationSettings == nullptr)
231   Возвращает false
234 Записывает в OutAttenuationSettings значение *SelectedAttenuationSettings
236 Возвращает true
```

<a id="sym-1462776"></a>

## UMediaSoundComponent::GetMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 240 · function

```
UMediaPlayer * UMediaSoundComponent::GetMediaPlayer() const
```

Возвращает результат CurrentPlayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает CurrentPlayer.Get()
```

<a id="sym-1462777"></a>

## UMediaSoundComponent::SetMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 246 · function

```
void UMediaSoundComponent::SetMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

Выполняет присваивание CurrentPlayer из NewMediaPlayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в CurrentPlayer значение NewMediaPlayer
```

<a id="sym-1462778"></a>

## UMediaSoundComponent::SetDefaultMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 253 · function

```
void UMediaSoundComponent::SetDefaultMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

AST · строки 253–257

```
255 Записывает в MediaPlayer значение NewMediaPlayer
256 Записывает в CurrentPlayer значение MediaPlayer
```

<a id="sym-1462779"></a>

## UMediaSoundComponent::UpdatePlayer

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 262 · function

```
void UMediaSoundComponent::UpdatePlayer()
```

AST · строки 262–332

```
264 Объявляет — UMediaPlayer* CurrentPlayerPtr = CurrentPlayer.Get();
265 Если (CurrentPlayerPtr == nullptr)
267   Записывает в CachedRate значение 0.0f
268   Записывает в CachedTime значение FTimespan::Zero()
270   Объявляет — UE::TScopeLock Lock(CriticalSection);
271   Вызывает SampleQueue.Reset()
272   Вызывает MediaSoundGenerator.Reset()
273   Завершает вызов без значения
277 Объявляет — TSharedRef<FMediaPlayerFacade, ESPMode::ThreadSafe> PlayerFacade = CurrentPlayerPtr->GetPlayerFacade();
285 Если (PlayerFacade != CurrentPlayerFacade)
287   Если (IsActive())
289     Объявляет — const auto NewSampleQueue = MakeShared<FMediaAudioSampleQueue, ESPMode::ThreadSafe>(MaxAudioInputSamples);
290     Вызывает PlayerFacade->AddAudioSampleSink(NewSampleQueue)
292     Объявляет — UE::TScopeLock Lock(CriticalSection);
293     Записывает в SampleQueue значение NewSampleQueue
294     Если (MediaSoundGenerator.IsValid())
296       Вызывает static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get())->SetSampleQueue(SampleQueue)
299     Записывает в CurrentPlayerFacade значение PlayerFacade
302 Иначе
306   Если (!IsActive())
308     Объявляет — UE::TScopeLock Lock(CriticalSection);
309     Вызывает SampleQueue.Reset()
310     Вызывает CurrentPlayerFacade.Reset()
315 Записывает в CachedRate значение PlayerFacade->GetRate()
316 Записывает в CachedTime значение PlayerFacade->GetTime()
318 Если (MediaSoundGenerator.IsValid())
320   Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
323   Записывает в LastPlaySampleTime значение MediaGen->GetLastPlayTime()
325   Вызывает MediaGen->SetCachedData(CachedRate, CachedTime)
326   Вызывает PlayerFacade->SetLastAudioRenderedSampleTime(LastPlaySampleTime)
328 Иначе
330   Вызывает PlayerFacade->SetLastAudioRenderedSampleTime(FTimespan::MinValue())
```

<a id="sym-1462780"></a>

## UMediaSoundComponent::CollectAttenuationShapesForVisualization

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 338 · function

```
void UMediaSoundComponent::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,FBaseAttenuationSettings::AttenuationShapeDetails> & ShapeDetailsMap) const
```

AST · строки 338–346

```
340 Объявляет — const FSoundAttenuationSettings* SelectedAttenuationSettings = GetSelectedAttenuationSettings();
342 Если (SelectedAttenuationSettings != nullptr)
344   Вызывает SelectedAttenuationSettings->CollectAttenuationShapesForVisualization(ShapeDetailsMap)
```

<a id="sym-1462781"></a>

## UMediaSoundComponent::OnRegister

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 352 · function

```
void UMediaSoundComponent::OnRegister()
```

AST · строки 352–372

```
354 Вызывает Super::OnRegister()
356 Ветка препроцессора — #if WITH_EDITORONLY_DATA
357   Если (SpriteComponent != nullptr)
359     Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Sounds")
360     Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Sounds", "Sounds")
362     Если (bAutoActivate)
364       Вызывает SpriteComponent->SetSprite(LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EditorResources/AudioIcons/S_AudioComponent_AutoActivate.S_AudioComponent_AutoActivate")))
366     Иначе
368       Вызывает SpriteComponent->SetSprite(LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EditorResources/AudioIcons/S_AudioComponent.S_AudioComponent")))
```

<a id="sym-1462782"></a>

## UMediaSoundComponent::OnUnregister

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 374 · function

```
void UMediaSoundComponent::OnUnregister()
```

AST · строки 374–383

```
377 Объявляет — UE::TScopeLock Lock(CriticalSection);
378 Вызывает SampleQueue.Reset()
380 Вызывает CurrentPlayerFacade.Reset()
381 Вызывает MediaSoundGenerator.Reset()
382 Вызывает Super::OnUnregister()
```

<a id="sym-1462783"></a>

## UMediaSoundComponent::TickComponent

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 386 · function

```
void UMediaSoundComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 386–391

```
388 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
390 Вызывает UpdatePlayer()
```

<a id="sym-1462784"></a>

## UMediaSoundComponent::Activate

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 397 · function

```
void UMediaSoundComponent::Activate(bool bReset)
```

AST · строки 397–405

```
399 Если (bReset || ShouldActivate())
401   Вызывает SetComponentTickEnabled(true)
404 Вызывает Super::Activate(bReset)
```

<a id="sym-1462785"></a>

## UMediaSoundComponent::Deactivate

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 408 · function

```
void UMediaSoundComponent::Deactivate()
```

AST · строки 408–421

```
410 Если (!ShouldActivate())
412   Вызывает SetComponentTickEnabled(false)
414   Объявляет — UE::TScopeLock Lock(CriticalSection);
415   Вызывает SampleQueue.Reset()
417   Вызывает CurrentPlayerFacade.Reset()
418   Вызывает MediaSoundGenerator.Reset()
420 Вызывает Super::Deactivate()
```

<a id="sym-1462786"></a>

## UMediaSoundComponent::PostLoad

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 428 · function

```
void UMediaSoundComponent::PostLoad()
```

AST · строки 428–433

```
430 Вызывает Super::PostLoad()
432 Записывает в CurrentPlayer значение MediaPlayer
```

<a id="sym-1462787"></a>

## UMediaSoundComponent::PostEditChangeProperty

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 438 · function

```
void UMediaSoundComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 438–455

```
440 Объявляет — static const FName MediaPlayerName = GET_MEMBER_NAME_CHECKED(UMediaSoundComponent, MediaPlayer);
442 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
444 Если (PropertyThatChanged != nullptr)
446   Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
448   Если (PropertyName == MediaPlayerName)
450     Записывает в CurrentPlayer значение MediaPlayer
454 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1462788"></a>

## UMediaSoundComponent::Init

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 463 · function

```
bool UMediaSoundComponent::Init(int32 & SampleRate)
```

AST · строки 463–481

```
465 Вызывает Super::Init(SampleRate)
467 Если (Channels == EMediaSoundChannels::Mono)
469   Записывает в NumChannels значение 1
471 Иначе
471   Если (Channels == EMediaSoundChannels::Stereo)
473     Записывает в NumChannels значение 2
475   Иначе
477     Записывает в NumChannels значение 8
480 Возвращает true
```

<a id="sym-1462789"></a>

## UMediaSoundComponent::CreateSoundGenerator

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 483 · function

```
ISoundGeneratorPtr UMediaSoundComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

AST · строки 483–504

```
485 Объявляет — FMediaSoundGenerator::FSoundGeneratorParams Params;
486 Записывает в Params.SampleRate значение (int32)InParams.SampleRate
487 Записывает в Params.NumChannels значение InParams.NumChannels
489 Записывает в Params.bSpectralAnalysisEnabled значение bSpectralAnalysisEnabled
490 Записывает в Params.bEnvelopeFollowingEnabled значение bEnvelopeFollowingEnabled
491 Записывает в Params.EnvelopeFollowerAttackTime значение EnvelopeFollowerAttackTime
492 Записывает в Params.EnvelopeFollowerReleaseTime значение EnvelopeFollowerReleaseTime
493 Записывает в Params.SpectrumAnalyzerSettings значение SpectrumAnalyzerSettings
494 Записывает в Params.FrequenciesToAnalyze значение FrequenciesToAnalyze
496 Записывает в Params.CachedRate значение CachedRate
497 Записывает в Params.CachedTime значение CachedTime
498 Записывает в Params.LastPlaySampleTime значение LastPlaySampleTime
500 Объявляет — UE::TScopeLock Lock(CriticalSection);
501 Записывает в Params.SampleQueue значение SampleQueue
502 Записывает в Params.PreviousSampleQueueFlushCount значение Params.SampleQueue.IsValid() ? Params.SampleQueue->GetFlushCount() : 0
503 Возвращает MediaSoundGenerator = ISoundGeneratorPtr(new FMediaSoundGenerator(Params))
```

<a id="sym-1462790"></a>

## FMediaSoundGenerator::OnGenerateAudio

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 506 · function

```
int32 FMediaSoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 506–622

```
508 Вызывает CSV_SCOPED_TIMING_STAT(MediaStreaming, FMediaSoundGenerator_OnGenerateAudio)
510 Объявляет — int32 InitialSyncOffset = 0;
512 Объявляет — TSharedPtr<FMediaAudioSampleQueue, ESPMode::ThreadSafe> PinnedSampleQueue;
515 Объявляет — FScopeLock Lock(&SampleQueueCritSect);
516 Записывает в PinnedSampleQueue значение Params.SampleQueue
519 Объявляет — const float Rate = CachedRate.Load();
522 Объявляет — uint32 CurrentSampleQueueFlushCount = PinnedSampleQueue.IsValid() ? PinnedSampleQueue->GetFlushCount() : 0;
523 Объявляет — bool bStillGood = Rate != 0.0f && PinnedSampleQueue.IsValid() && CurrentSampleQueueFlushCount == Params.PreviousSampleQueueFlushCount;
524 Записывает в Params.PreviousSampleQueueFlushCount значение CurrentSampleQueueFlushCount
525 Если (bStillGood)
527   Объявляет — const FTimespan Time = CachedTime.Load();
530   Объявляет — const uint32 FramesRequested = uint32(NumSamples / Params.NumChannels);
531   Объявляет — uint32 JumpFrame = MAX_uint32;
532   Объявляет — FMediaTimeStamp OutTime = FMediaTimeStamp(FTimespan::Zero());
533   Объявляет — uint32 FramesWritten = Resampler.Generate(OutAudio, OutTime, FramesRequested, Rate, Time, *PinnedSampleQueue, JumpFrame);
536   Если (FramesWritten < FramesRequested)
538     Вызывает memset(OutAudio + FramesWritten * Params.NumChannels, 0, (NumSamples - FramesWritten * Params.NumChannels) * sizeof(float))
541   Если (FramesWritten == 0)
543     Возвращает NumSamples
547   Записывает в LastPlaySampleTime значение OutTime.Time
548   Вызывает PinnedSampleQueue->SetAudioTimeIfEqualFlushCount(FMediaTimeStampSample(OutTime, FPlatformTime::Seconds()), CurrentSampleQueueFlushCount)
550   Вызывает SET_FLOAT_STAT(STAT_MediaUtils_MediaSoundComponentSampleTime, OutTime.Time.GetTotalSeconds())
551   Вызывает SET_DWORD_STAT(STAT_Media_SoundCompQueued, PinnedSampleQueue->Num())
556   Если (Params.bSpectralAnalysisEnabled || Params.bEnvelopeFollowingEnabled)
558     Объявляет — float* BufferToUseForAnalysis = nullptr;
559     Объявляет — int32 NumFrames = NumSamples;
561     Если (Params.NumChannels == 2)
563       Записывает в NumFrames значение NumSamples / 2
566       Вызывает AudioScratchBuffer.Reset()
567       Вызывает AudioScratchBuffer.AddUninitialized(NumFrames)
568       Записывает в BufferToUseForAnalysis значение AudioScratchBuffer.GetData()
569       Объявляет — int32 SampleIndex = 0;
570       Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex, SampleIndex += Params.NumChannels)
572         Записывает в BufferToUseForAnalysis[FrameIndex] значение 0.5f * (OutAudio[SampleIndex] + OutAudio[SampleIndex + 1])
575     Иначе
577       Записывает в BufferToUseForAnalysis значение OutAudio
580     Если (Params.bSpectralAnalysisEnabled)
582       Вызывает SpectrumAnalyzer.PushAudio(BufferToUseForAnalysis, NumFrames)
583       Вызывает SpectrumAnalyzer.PerformAsyncAnalysisIfPossible(true)
587     Объявляет — FScopeLock ScopeLock(&AnalysisCritSect);
588     Если (Params.bEnvelopeFollowingEnabled)
590       Если (bEnvelopeFollowerSettingsChanged)
592         Вызывает EnvelopeFollower.SetAttackTime((float)Params.EnvelopeFollowerAttackTime)
593         Вызывает EnvelopeFollower.SetReleaseTime((float)Params.EnvelopeFollowerReleaseTime)
595         Записывает в bEnvelopeFollowerSettingsChanged значение false
598       Вызывает EnvelopeFollower.ProcessAudio(BufferToUseForAnalysis, NumFrames)
600       Объявляет — const TArray<float>& EnvelopeValues = EnvelopeFollower.GetEnvelopeValues();
601       Если (ensure(EnvelopeValues.Num() > 0))
603         Записывает в CurrentEnvelopeValue значение FMath::Clamp(EnvelopeValues[0], 0.f, 1.f)
605       Иначе
607         Записывает в CurrentEnvelopeValue значение 0.f
613 Иначе
615   Вызывает Resampler.Flush()
617   Записывает в LastPlaySampleTime значение FTimespan::MinValue()
618   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
620 Возвращает NumSamples
```

<a id="sym-1462791"></a>

## UMediaSoundComponent::SetEnableSpectralAnalysis

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 624 · function

```
void UMediaSoundComponent::SetEnableSpectralAnalysis(bool bInSpectralAnalysisEnabled)
```

AST · строки 624–632

```
626 Записывает в bSpectralAnalysisEnabled значение bInSpectralAnalysisEnabled
627 Если (MediaSoundGenerator.IsValid())
629   Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
630   Вызывает MediaGen->SetEnableSpectralAnalysis(bSpectralAnalysisEnabled)
```

<a id="sym-1462792"></a>

## UMediaSoundComponent::SetSpectralAnalysisSettings

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 634 · function

```
void UMediaSoundComponent::SetSpectralAnalysisSettings(TArray<float> InFrequenciesToAnalyze,EMediaSoundComponentFFTSize InFFTSize)
```

AST · строки 634–666

```
636 Объявляет — Audio::FSpectrumAnalyzerSettings::EFFTSize SpectrumAnalyzerSize;
638 Выбор ветви — switch (InFFTSize)
640   Ветка EMediaSoundComponentFFTSize::Min_64
641     Записывает в SpectrumAnalyzerSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Min_64
642     Выходит из ближайшего цикла или switch — break;
644   Ветка EMediaSoundComponentFFTSize::Small_256
645     Записывает в SpectrumAnalyzerSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Small_256
646     Выходит из ближайшего цикла или switch — break;
648   Ветка default
649   Ветка EMediaSoundComponentFFTSize::Medium_512
650     Записывает в SpectrumAnalyzerSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Medium_512
651     Выходит из ближайшего цикла или switch — break;
653   Ветка EMediaSoundComponentFFTSize::Large_1024
654     Записывает в SpectrumAnalyzerSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Large_1024
655     Выходит из ближайшего цикла или switch — break;
658 Записывает в SpectrumAnalyzerSettings.FFTSize значение SpectrumAnalyzerSize
659 Записывает в FrequenciesToAnalyze значение InFrequenciesToAnalyze
661 Если (MediaSoundGenerator.IsValid())
663   Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
664   Вызывает MediaGen->SetSpectrumAnalyzerSettings(SpectrumAnalyzerSize, InFrequenciesToAnalyze)
```

<a id="sym-1462793"></a>

## UMediaSoundComponent::GetSpectralData

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 668 · function

```
TArray<FMediaSoundComponentSpectralData> UMediaSoundComponent::GetSpectralData()
```

AST · строки 668–680

```
670 Если (bSpectralAnalysisEnabled)
672   Если (MediaSoundGenerator.IsValid())
674     Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
675     Возвращает MediaGen->GetSpectralData()
679 Возвращает TArray<FMediaSoundComponentSpectralData>()
```

<a id="sym-1462794"></a>

## UMediaSoundComponent::GetNormalizedSpectralData

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 682 · function

```
TArray<FMediaSoundComponentSpectralData> UMediaSoundComponent::GetNormalizedSpectralData()
```

AST · строки 682–694

```
684 Если (bSpectralAnalysisEnabled)
686   Если (MediaSoundGenerator.IsValid())
688     Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
689     Возвращает MediaGen->GetNormalizedSpectralData()
693 Возвращает TArray<FMediaSoundComponentSpectralData>()
```

<a id="sym-1462795"></a>

## UMediaSoundComponent::SetEnableEnvelopeFollowing

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 696 · function

```
void UMediaSoundComponent::SetEnableEnvelopeFollowing(bool bInEnvelopeFollowing)
```

AST · строки 696–705

```
698 Записывает в bEnvelopeFollowingEnabled значение bInEnvelopeFollowing
700 Если (MediaSoundGenerator.IsValid())
702   Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
703   Вызывает MediaGen->SetEnableEnvelopeFollowing(bInEnvelopeFollowing)
```

<a id="sym-1462796"></a>

## UMediaSoundComponent::SetEnvelopeFollowingsettings

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 707 · function

```
void UMediaSoundComponent::SetEnvelopeFollowingsettings(int32 AttackTimeMsec,int32 ReleaseTimeMsec)
```

AST · строки 707–717

```
709 Записывает в EnvelopeFollowerAttackTime значение AttackTimeMsec
710 Записывает в EnvelopeFollowerReleaseTime значение ReleaseTimeMsec
712 Если (MediaSoundGenerator.IsValid())
714   Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
715   Вызывает MediaGen->SetEnvelopeFollowingSettings(EnvelopeFollowerAttackTime, EnvelopeFollowerReleaseTime)
```

<a id="sym-1462797"></a>

## UMediaSoundComponent::GetEnvelopeValue

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 719 · function

```
float UMediaSoundComponent::GetEnvelopeValue() const
```

AST · строки 719–728

```
721 Если (MediaSoundGenerator.IsValid())
723   Объявляет — FMediaSoundGenerator* MediaGen = static_cast<FMediaSoundGenerator*>(MediaSoundGenerator.Get());
724   Возвращает MediaGen->GetCurrentEnvelopeValue()
727 Возвращает 0.0f
```

<a id="sym-1462798"></a>

## UMediaSoundComponent::AddClockSink

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 730 · function

```
void UMediaSoundComponent::AddClockSink()
```

AST · строки 730–742

```
732 Если (!ClockSink.IsValid())
734   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
736   Если (MediaModule != nullptr)
738     Записывает в ClockSink значение MakeShared<FMediaSoundComponentClockSink, ESPMode::ThreadSafe>(*this)
739     Вызывает MediaModule->GetClock().AddSink(ClockSink.ToSharedRef())
```

<a id="sym-1462799"></a>

## UMediaSoundComponent::RemoveClockSink

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 744 · function

```
void UMediaSoundComponent::RemoveClockSink()
```

AST · строки 744–757

```
746 Если (ClockSink.IsValid())
748   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
750   Если (MediaModule != nullptr)
752     Вызывает MediaModule->GetClock().RemoveSink(ClockSink.ToSharedRef())
755   Вызывает ClockSink.Reset()
```

<a id="sym-1462800"></a>

## UMediaSoundComponent::GetSelectedAttenuationSettings

Source/Runtime/MediaAssets/Private/Assets/MediaSoundComponent.cpp, строка 762 · function

```
const FSoundAttenuationSettings * UMediaSoundComponent::GetSelectedAttenuationSettings() const
```

AST · строки 762–775

```
764 Если (bOverrideAttenuation)
766   Возвращает &AttenuationOverrides
769 Если (AttenuationSettings != nullptr)
771   Возвращает &AttenuationSettings->Attenuation
774 Возвращает nullptr
```

<a id="sym-1462801"></a>

## UMediaSource::GenerateThumbnail

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 21 · function

```
void UMediaSource::GenerateThumbnail()
```

AST · строки 21–40

```
23 Если (MediaSourceRenderer == nullptr)
25   Объявляет — IMediaAssetsModule* MediaAssetsModule = FModuleManager::LoadModulePtr<IMediaAssetsModule>("MediaAssets");
26   Если (MediaAssetsModule != nullptr)
28     Записывает в MediaSourceRenderer значение MediaAssetsModule->CreateMediaSourceRenderer()
32 Если (MediaSourceRenderer != nullptr)
34   Объявляет — IMediaSourceRendererInterface* Interface = Cast<IMediaSourceRendererInterface>(MediaSourceRenderer);
35   Если (Interface != nullptr)
37     Записывает в ThumbnailImage значение Interface->Open(this)
```

<a id="sym-1462802"></a>

## UMediaSource::GetDetailsPanelInfoElements

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 42 · function

```
void UMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 42–48

```
44 Вызывает OutInfoElements.Add(FInfoElement( NSLOCTEXT("MediaSource", "MediaConfigurationHeader", "Media Configuration"), NSLOCTEXT("MediaSource", "UrlLabel", "Url"), FText::FromString(GetUrl())))
```

<a id="sym-1462803"></a>

## UMediaSource::RegisterSpawnFromFileExtension

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 51 · function

```
void UMediaSource::RegisterSpawnFromFileExtension(const FString & Extension,FMediaSourceSpawnDelegate InDelegate)
```

AST · строки 51–58

```
54 Объявляет — TMap<FString, FMediaSourceSpawnDelegate>& Delegates = GetSpawnFromFileExtensionDelegates();
57 Вызывает Delegates.Emplace(Extension, InDelegate)
```

<a id="sym-1462804"></a>

## UMediaSource::UnregisterSpawnFromFileExtension

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 60 · function

```
void UMediaSource::UnregisterSpawnFromFileExtension(const FString & Extension)
```

AST · строки 60–66

```
62 Объявляет — TMap<FString, FMediaSourceSpawnDelegate>& Delegates = GetSpawnFromFileExtensionDelegates();
65 Вызывает Delegates.Remove(Extension)
```

<a id="sym-1462805"></a>

## UMediaSource::SpawnMediaSourceForString

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 68 · function

```
UMediaSource * UMediaSource::SpawnMediaSourceForString(const FString & MediaPath,UObject * Outer)
```

AST · строки 68–104

```
70 Объявляет — TObjectPtr<UMediaSource> MediaSource = nullptr;
73 Объявляет — bool bIsUrl = MediaPath.Contains(TEXT("://"));
74 Если (bIsUrl)
76   Объявляет — TObjectPtr<UStreamMediaSource> StreamMediaSource = NewObject<UStreamMediaSource>(Outer, NAME_None, RF_Transactional);
77   Записывает в StreamMediaSource->StreamUrl значение MediaPath
78   Записывает в MediaSource значение StreamMediaSource
80 Иначе
83   Объявляет — FString FileExtension = FPaths::GetExtension(MediaPath);
84   Объявляет — TMap<FString, FMediaSourceSpawnDelegate>& Delegates = GetSpawnFromFileExtensionDelegates();
86   Объявляет — FMediaSourceSpawnDelegate* Delegate = Delegates.Find(FileExtension);
87   Если ((Delegate != nullptr) && (Delegate->IsBound()))
89     Записывает в MediaSource значение Delegate->Execute(MediaPath, Outer)
94 Если (MediaSource != nullptr)
96   Если (!MediaSource->Validate())
98     Вызывает UE_LOGF(LogMediaAssets, Error, "Failed to validate %ls", *MediaPath)
99     Записывает в MediaSource значение nullptr
103 Возвращает MediaSource
```

<a id="sym-1462806"></a>

## UMediaSource::GetSpawnFromFileExtensionDelegates

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 106 · function

```
TMap<FString,FMediaSourceSpawnDelegate> & UMediaSource::GetSpawnFromFileExtensionDelegates()
```

Границы Ctags · строки 106–110

```
108 Объявляет — static TMap<FString, FMediaSourceSpawnDelegate> Delegates;
109 Возвращает Delegates
```

<a id="sym-1462807"></a>

## UMediaSource::BeginDestroy

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 112 · function

```
void UMediaSource::BeginDestroy()
```

AST · строки 112–119

```
114 Ветка препроцессора — #if WITH_EDITOR
115   Записывает в MediaSourceRenderer значение nullptr
118 Вызывает Super::BeginDestroy()
```

<a id="sym-1462808"></a>

## UMediaSource::GetDesiredPlayerName

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 124 · function

```
FName UMediaSource::GetDesiredPlayerName() const
```

AST · строки 124–127

```
126 Возвращает NAME_None
```

<a id="sym-1462809"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 130 · function

```
bool UMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 130–141

```
132 Объявляет — const FVariant* Variant = GetMediaOptionDefault(Key);
133 Если ((Variant != nullptr) && (Variant->GetType() == EVariantTypes::Bool))
135   Возвращает Variant->GetValue<bool>()
137 Иначе
139   Возвращает DefaultValue
```

<a id="sym-1462810"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 144 · function

```
double UMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

AST · строки 144–155

```
146 Объявляет — const FVariant* Variant = GetMediaOptionDefault(Key);
147 Если ((Variant != nullptr) && (Variant->GetType() == EVariantTypes::Double))
149   Возвращает Variant->GetValue<double>()
151 Иначе
153   Возвращает DefaultValue
```

<a id="sym-1462811"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 158 · function

```
int64 UMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 158–169

```
160 Объявляет — const FVariant* Variant = GetMediaOptionDefault(Key);
161 Если ((Variant != nullptr) && (Variant->GetType() == EVariantTypes::Int64))
163   Возвращает Variant->GetValue<int64>()
165 Иначе
167   Возвращает DefaultValue
```

<a id="sym-1462812"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 172 · function

```
FString UMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 172–183

```
174 Объявляет — const FVariant* Variant = GetMediaOptionDefault(Key);
175 Если ((Variant != nullptr) && (Variant->GetType() == EVariantTypes::String))
177   Возвращает Variant->GetValue<FString>()
179 Иначе
181   Возвращает DefaultValue
```

<a id="sym-1462813"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 186 · function

```
FText UMediaSource::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

AST · строки 186–189

```
188 Возвращает DefaultValue
```

<a id="sym-1462814"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 192 · function

```
TSharedPtr<IMediaOptions::FDataContainer,ESPMode::ThreadSafe> UMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

AST · строки 192–195

```
194 Возвращает DefaultValue
```

<a id="sym-1462815"></a>

## UMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 198 · function

```
bool UMediaSource::HasMediaOption(const FName & Key) const
```

Возвращает результат MediaOptionsMap.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает MediaOptionsMap.Contains(Key)
```

<a id="sym-1462816"></a>

## UMediaSource::ToUObject

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 203 · function

```
const UObject * UMediaSource::ToUObject() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 203–206

```
205 Возвращает this
```

<a id="sym-1462817"></a>

## UMediaSource::SetMediaOptionBool

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 209 · function

```
void UMediaSource::SetMediaOptionBool(const FName & Key,bool Value)
```

AST · строки 209–213

```
211 Объявляет — FVariant Variant(Value);
212 Вызывает SetMediaOption(Key, Variant)
```

<a id="sym-1462818"></a>

## UMediaSource::SetMediaOptionFloat

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 216 · function

```
void UMediaSource::SetMediaOptionFloat(const FName & Key,float Value)
```

AST · строки 216–219

```
218 Вызывает SetMediaOptionDouble(Key, (double)Value)
```

<a id="sym-1462819"></a>

## UMediaSource::SetMediaOptionDouble

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 222 · function

```
void UMediaSource::SetMediaOptionDouble(const FName & Key,double Value)
```

AST · строки 222–226

```
224 Объявляет — FVariant Variant(Value);
225 Вызывает SetMediaOption(Key, Variant)
```

<a id="sym-1462820"></a>

## UMediaSource::SetMediaOptionInt64

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 229 · function

```
void UMediaSource::SetMediaOptionInt64(const FName & Key,int64 Value)
```

AST · строки 229–233

```
231 Объявляет — FVariant Variant(Value);
232 Вызывает SetMediaOption(Key, Variant)
```

<a id="sym-1462821"></a>

## UMediaSource::SetMediaOptionString

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 236 · function

```
void UMediaSource::SetMediaOptionString(const FName & Key,const FString & Value)
```

AST · строки 236–240

```
238 Объявляет — FVariant Variant(Value);
239 Вызывает SetMediaOption(Key, Variant)
```

<a id="sym-1462822"></a>

## UMediaSource::GetMediaOptionDefault

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 243 · function

```
const FVariant * UMediaSource::GetMediaOptionDefault(const FName & Key) const
```

Возвращает результат MediaOptionsMap.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает MediaOptionsMap.Find(Key)
```

<a id="sym-1462823"></a>

## UMediaSource::SetMediaOption

Source/Runtime/MediaAssets/Private/Assets/MediaSource.cpp, строка 249 · function

```
void UMediaSource::SetMediaOption(const FName & Key,FVariant & Value)
```

Передаёт управление MediaOptionsMap.Emplace с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает MediaOptionsMap.Emplace(Key, Value)
```

<a id="sym-1462824"></a>

## FMediaTextureClockSink::FMediaTextureClockSink

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 36 · function

```
FMediaTextureClockSink::FMediaTextureClockSink(UMediaTexture & InOwner)
```

AST · строки 36–38

```
37 Инициализирует — : Owner(&InOwner)
38 Пустое тело функции.
```

<a id="sym-1462825"></a>

## FMediaTextureClockSink::~FMediaTextureClockSink

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 40 · function

```
FMediaTextureClockSink::~FMediaTextureClockSink()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1462826"></a>

## FMediaTextureClockSink::TickRender

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 44 · function

```
void FMediaTextureClockSink::TickRender(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 44–52

```
46 Объявляет — FScopeLock Lock(&CriticalSection);
48 Если (UMediaTexture* OwnerPtr = Owner.Get())
50   Вызывает OwnerPtr->TickResource(Timecode)
```

<a id="sym-1462827"></a>

## FMediaTextureClockSink::OwnerDestroyed

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 57 · function

```
void FMediaTextureClockSink::OwnerDestroyed()
```

AST · строки 57–61

```
59 Объявляет — FScopeLock Lock(&CriticalSection);
60 Вызывает Owner.Reset()
```

<a id="sym-1462828"></a>

## UMediaTexture::UMediaTexture

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 75 · function

```
UMediaTexture::UMediaTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–100

```
76 Инициализирует — : Super(ObjectInitializer) , AddressX(TA_Clamp) , AddressY(TA_Clamp) , AutoClear(false) , ClearColor(FLinearColor::Black) , EnableGenMips(false) #if WITH_EDITORONLY_DATA , NumMips_DEPRECATED(1) #endif , NewStyleOutput(false) , CurrentAspectRatio(0.0f) , CurrentOrientation(MTORI_Original) , DefaultGuid(FGuid::NewGuid()) , Dimensions(FIntPoint::ZeroValue) , LastDimensions(FIntPoint::ZeroValue) , bIsCleared(false) , Size(0) , CachedNextSampleTime(FTimespan::MinValue()) , TextureNumMips(1) , MipMapBias(0.0f) , ColorspaceOverride(UE::Color::EColorSpace::None)
98 Записывает в NeverStream значение true
99 Записывает в SRGB значение true
```

<a id="sym-1462829"></a>

## UMediaTexture::GetAspectRatio

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 106 · function

```
float UMediaTexture::GetAspectRatio() const
```

AST · строки 106–114

```
108 Если (Dimensions.Y == 0)
110   Возвращает 0.0f
113 Возвращает (float)(Dimensions.X) / Dimensions.Y
```

<a id="sym-1462830"></a>

## UMediaTexture::GetHeight

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 117 · function

```
int32 UMediaTexture::GetHeight() const
```

AST · строки 117–120

```
119 Возвращает Dimensions.Y
```

<a id="sym-1462831"></a>

## UMediaTexture::GetMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 123 · function

```
UMediaPlayer * UMediaTexture::GetMediaPlayer() const
```

Возвращает результат CurrentPlayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает CurrentPlayer.Get()
```

<a id="sym-1462832"></a>

## UMediaTexture::GetWidth

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 129 · function

```
int32 UMediaTexture::GetWidth() const
```

AST · строки 129–132

```
131 Возвращает Dimensions.X
```

<a id="sym-1462833"></a>

## UMediaTexture::GetTextureNumMips

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 134 · function

```
int32 UMediaTexture::GetTextureNumMips() const
```

AST · строки 134–137

```
136 Возвращает TextureNumMips
```

<a id="sym-1462834"></a>

## UMediaTexture::SetMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 139 · function

```
void UMediaTexture::SetMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

Передаёт управление SetMediaPlayer с аргументами NewMediaPlayer, /*SampleQueue*/ nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает SetMediaPlayer(NewMediaPlayer, /*SampleQueue*/ nullptr)
```

<a id="sym-1462835"></a>

## UMediaTexture::SetMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 144 · function

```
void UMediaTexture::SetMediaPlayer(UMediaPlayer * NewMediaPlayer,TSharedPtr<FMediaTextureSampleQueue> InSampleQueue)
```

AST · строки 144–148

```
146 Записывает в CurrentPlayer значение NewMediaPlayer
147 Вызывает UpdatePlayerAndQueue(MoveTemp(InSampleQueue))
```

<a id="sym-1462836"></a>

## UMediaTexture::CacheNextAvailableSampleTime

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 150 · function

```
void UMediaTexture::CacheNextAvailableSampleTime(FTimespan InNextSampleTime)
```

Выполняет присваивание CachedNextSampleTime из InNextSampleTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в CachedNextSampleTime значение InNextSampleTime
```

<a id="sym-1462837"></a>

## UMediaTexture::SetDefaultMediaPlayer

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 157 · function

```
void UMediaTexture::SetDefaultMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

AST · строки 157–161

```
159 Записывает в MediaPlayer значение NewMediaPlayer
160 Записывает в CurrentPlayer значение MediaPlayer
```

<a id="sym-1462838"></a>

## UMediaTexture::CreateResource

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 169 · function

```
FTextureResource * UMediaTexture::CreateResource()
```

AST · строки 169–189

```
171 Если (!ClockSink.IsValid())
173   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
175   Если (MediaModule != nullptr)
177     Записывает в ClockSink значение MakeShared<FMediaTextureClockSink, ESPMode::ThreadSafe>(*this)
178     Вызывает MediaModule->GetClock().AddSink(ClockSink.ToSharedRef())
182 Если (!NewStyleOutput)
184   Записывает в Filter значение (TextureNumMips > 1) ? TF_Trilinear : TF_Bilinear
187 Объявляет — const uint8 MaxNumMips = static_cast<uint8>(GMaxTextureMipCount);
188 Возвращает new FMediaTextureResource(*this, Dimensions, Size, ClearColor, CurrentGuid.IsValid() ? CurrentGuid : DefaultGuid, EnableGenMips, MaxNumMips, ColorspaceOverride)
```

<a id="sym-1462839"></a>

## UMediaTexture::GetMaterialType

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 192 · function

```
EMaterialValueType UMediaTexture::GetMaterialType() const
```

AST · строки 192–199

```
194 Если (NewStyleOutput)
196   Возвращает MCT_Texture2D
198 Возвращает EnableGenMips ? MCT_Texture2D : MCT_TextureExternal
```

<a id="sym-1462840"></a>

## UMediaTexture::GetSurfaceWidth

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 202 · function

```
float UMediaTexture::GetSurfaceWidth() const
```

AST · строки 202–205

```
204 Возвращает (float)Dimensions.X
```

<a id="sym-1462841"></a>

## UMediaTexture::GetSurfaceHeight

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 208 · function

```
float UMediaTexture::GetSurfaceHeight() const
```

AST · строки 208–211

```
210 Возвращает (float)Dimensions.Y
```

<a id="sym-1462842"></a>

## UMediaTexture::GetExternalTextureGuid

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 214 · function

```
FGuid UMediaTexture::GetExternalTextureGuid() const
```

AST · строки 214–222

```
216 Если (EnableGenMips)
218   Возвращает FGuid()
220 Объявляет — FScopeLock Lock(&CriticalSection);
221 Возвращает CurrentRenderedGuid
```

<a id="sym-1462843"></a>

## UMediaTexture::SetRenderedExternalTextureGuid

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 224 · function

```
void UMediaTexture::SetRenderedExternalTextureGuid(const FGuid & InNewGuid)
```

AST · строки 224–230

```
226 Вызывает check(IsInRenderingThread())
228 Объявляет — FScopeLock Lock(&CriticalSection);
229 Записывает в CurrentRenderedGuid значение InNewGuid
```

<a id="sym-1462844"></a>

## UMediaTexture::CalcTextureMemorySizeEnum

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 233 · function

```
uint32 UMediaTexture::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

AST · строки 233–236

```
235 Возвращает Size
```

<a id="sym-1462845"></a>

## UMediaTexture::BeginDestroy

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 241 · function

```
void UMediaTexture::BeginDestroy()
```

AST · строки 241–270

```
243 Если (ClockSink.IsValid())
246   Вызывает ClockSink->OwnerDestroyed()
248   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
250   Если (MediaModule != nullptr)
252     Вызывает MediaModule->GetClock().RemoveSink(ClockSink.ToSharedRef())
255   Вызывает ClockSink.Reset()
259 Объявляет — const FGuid LastRendered = GetExternalTextureGuid();
260 Если (LastRendered.IsValid())
262   Вызывает ENQUEUE_RENDER_COMMAND(MediaTextureUnregisterGuid)( [LastRendered](FRHICommandList& RHICmdList) { FExternalTextureRegistry::Get().UnregisterExternalTexture(LastRendered); })
269 Вызывает Super::BeginDestroy()
```

<a id="sym-1462846"></a>

## UMediaTexture::BeginDestroy::__anone099a9480102

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 264 · function

```
UMediaTexture::BeginDestroy::__anone099a9480102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [LastRendered]
265 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(LastRendered)
```

<a id="sym-1462847"></a>

## UMediaTexture::GetDesc

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 273 · function

```
FString UMediaTexture::GetDesc()
```

AST · строки 273–276

```
275 Возвращает FString::Printf(TEXT("%ix%i [%s]"), Dimensions.X, Dimensions.Y, GPixelFormats[PF_B8G8R8A8].Name)
```

<a id="sym-1462848"></a>

## UMediaTexture::GetResourceSizeEx

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 279 · function

```
void UMediaTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 279–284

```
281 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
283 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(Size)
```

<a id="sym-1462849"></a>

## UMediaTexture::PostInitProperties

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 287 · function

```
void UMediaTexture::PostInitProperties()
```

AST · строки 287–297

```
289 Вызывает Super::PostInitProperties()
291 Ветка препроцессора — #if WITH_EDITORONLY_DATA
292   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
294     Записывает в NewStyleOutput значение true
```

<a id="sym-1462850"></a>

## UMediaTexture::PostLoad

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 299 · function

```
void UMediaTexture::PostLoad()
```

AST · строки 299–304

```
301 Вызывает Super::PostLoad()
303 Записывает в CurrentPlayer значение MediaPlayer
```

<a id="sym-1462851"></a>

## UMediaTexture::IsPostLoadThreadSafe

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 306 · function

```
bool UMediaTexture::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–309

```
308 Возвращает false
```

<a id="sym-1462852"></a>

## UMediaTexture::PostEditChangeProperty

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 313 · function

```
void UMediaTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 313–355

```
315 Объявляет — static const FName AddressXName = GET_MEMBER_NAME_CHECKED(UMediaTexture, AddressX);
316 Объявляет — static const FName AddressYName = GET_MEMBER_NAME_CHECKED(UMediaTexture, AddressY);
317 Объявляет — static const FName AutoClearName = GET_MEMBER_NAME_CHECKED(UMediaTexture, AutoClear);
318 Объявляет — static const FName ClearColorName = GET_MEMBER_NAME_CHECKED(UMediaTexture, ClearColor);
319 Объявляет — static const FName MediaPlayerName = GET_MEMBER_NAME_CHECKED(UMediaTexture, MediaPlayer);
321 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
323 Если (PropertyThatChanged == nullptr)
325   Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
327   Завершает вызов без значения
330 Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
332 Если (PropertyName == MediaPlayerName)
334   Записывает в CurrentPlayer значение MediaPlayer
338 Если ((PropertyName == AutoClearName) || (PropertyName == ClearColorName) || (PropertyName == MediaPlayerName))
342   Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
344   Завершает вызов без значения
347 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
350 Если ((PropertyName == AddressXName) || (PropertyName == AddressYName))
353   Вызывает NotifyMaterials()
```

<a id="sym-1462853"></a>

## UMediaTexture::TickResource

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 363 · function

```
void UMediaTexture::TickResource(FTimespan Timecode)
```

AST · строки 363–539

```
365 Объявляет — using namespace UE::MediaTexture::Private;
367 Если (GetResource() == nullptr)
369   Завершает вызов без значения
372 Объявляет — const FGuid PreviousGuid = CurrentGuid;
375 Вызывает UpdatePlayerAndQueue()
377 Ветка препроцессора — #if WITH_EDITOR
379   Если (LastDimensions != Dimensions)
381     Объявляет — FObjectCacheContextScope ObjectCache;
382     Перебор — for (UMaterialInterface* MaterialInterface : ObjectCache.GetContext().GetMaterialsAffectedByTexture(this))
384       Вызывает MaterialInterface->RecacheUniformExpressions(false)
386     Записывает в LastDimensions значение Dimensions
390 Если (!CurrentPlayer.IsValid())
392   Если ((LastClearColor == ClearColor) && (LastSrgb == SRGB) && (bIsCleared))
394     Завершает вызов без значения
398 Записывает в LastClearColor значение ClearColor
399 Записывает в LastSrgb значение SRGB
402 Объявляет — FMediaTextureResource::FRenderParams RenderParams;
404 Объявляет — bool bIsSampleValid = false;
405 Если (UMediaPlayer* CurrentPlayerPtr = CurrentPlayer.Get())
407   Если (CurrentPlayerPtr->GetPlayerFacade()->GetPlayer().IsValid())
409     Если (CurrentPlayerPtr->GetPlayerFacade()->GetPlayer()->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
416       Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
417       Цикл с условием — while (SampleQueue->Dequeue(Sample))
418         Операция — ;
420       Если (!Sample.IsValid())
424         Завершает вызов без значения
427       Вызывает UpdateSampleInfo(Sample)
429       Записывает в RenderParams.TextureSample значение Sample
431       Записывает в RenderParams.Rate значение CurrentPlayerPtr->GetRate()
432       Записывает в RenderParams.Time значение Sample->GetTime()
436       Записывает в SRGB значение Sample->IsOutputSrgb()
437       Записывает в LastSrgb значение SRGB
439       Записывает в TextureNumMips значение static_cast<int32>(CalcTextureNumMips(*Sample, EnableGenMips))
440       Записывает в bIsSampleValid значение true
442     Иначе
447       Объявляет — const bool PlayerActive = CurrentPlayerPtr->IsPaused() || CurrentPlayerPtr->IsPlaying() || CurrentPlayerPtr->IsPreparing();
448       Если (PlayerActive)
450         Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
451         Если (SampleQueue->Peek(Sample))
453           Вызывает UpdateSampleInfo(Sample)
456           Записывает в SRGB значение Sample->IsOutputSrgb()
457           Записывает в LastSrgb значение SRGB
459           Записывает в TextureNumMips значение static_cast<int32>(CalcTextureNumMips(*Sample, EnableGenMips))
460           Записывает в bIsSampleValid значение true
463         Записывает в RenderParams.SampleSource значение SampleQueue
465         Записывает в RenderParams.Rate значение CurrentPlayerPtr->GetRate()
466         Записывает в RenderParams.Time значение FMediaTimeStamp(CurrentPlayerPtr->GetTime())
468       Иначе
470         Записывает в CurrentAspectRatio значение 0.0f
471         Записывает в CurrentOrientation значение MTORI_Original
473         Если (!AutoClear)
475           Завершает вызов без значения
480   Иначе
482     Записывает в CurrentAspectRatio значение 0.0f
483     Записывает в CurrentOrientation значение MTORI_Original
485     Если (!AutoClear)
487       Завершает вызов без значения
491 Иначе
491   Если (!AutoClear && (CurrentGuid == PreviousGuid))
493     Завершает вызов без значения
497 Если (!NewStyleOutput)
499   Записывает в Filter значение (TextureNumMips > 1) ? TF_Trilinear : TF_Bilinear
503 Записывает в RenderParams.CanClear значение AutoClear
504 Записывает в RenderParams.ClearColor значение ClearColor
505 Записывает в RenderParams.PreviousGuid значение PreviousGuid
506 Записывает в RenderParams.CurrentGuid значение CurrentGuid
509 Объявляет — FMediaTextureResource* ResourceParam = (FMediaTextureResource*)GetResource();
511 Объявляет — const ERenderMode RenderModeParam = GetRenderMode();
512 Объявляет — const UTexture* TexturePtrNotDeferenced = this;
514 Вызывает ENQUEUE_RENDER_COMMAND(MediaTextureResourceRender)( [ResourceParam, RenderParams, RenderModeParam, TexturePtrNotDeferenced](FRHICommandListImmediate& RHICmdList) { check(ResourceParam); // Lock/Enqueue rect atlas refresh if that texture is used by a rect. light RectLightAtlas::FAtlasTextureInvalidationScope InvalidationScope(TexturePtrNotDeferenced); if (RenderModeParam == ERenderMode::JustInTime) { // Cache the render params if this is a just in time render mode. // User must call JustInTimeRender to update the resource. ResourceParam->SetJustInTimeRenderParams(RenderParams); } else { // Otherwise, render the texture right away ResourceParam->ResetJustInTimeRenderParams(); ResourceParam->Render(RenderParams); } })
538 Записывает в bIsCleared значение ((AutoClear) && (bIsSampleValid == false))
```

<a id="sym-1462854"></a>

## UMediaTexture::TickResource::__anone099a9480202

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 516 · function

```
UMediaTexture::TickResource::__anone099a9480202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 516–534

```
515 Захват лямбды — [ResourceParam, RenderParams, RenderModeParam, TexturePtrNotDeferenced]
517 Вызывает check(ResourceParam)
520 Объявляет — RectLightAtlas::FAtlasTextureInvalidationScope InvalidationScope(TexturePtrNotDeferenced);
522 Если (RenderModeParam == ERenderMode::JustInTime)
526   Вызывает ResourceParam->SetJustInTimeRenderParams(RenderParams)
528 Иначе
531   Вызывает ResourceParam->ResetJustInTimeRenderParams()
532   Вызывает ResourceParam->Render(RenderParams)
```

<a id="sym-1462855"></a>

## UMediaTexture::JustInTimeRender

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 541 · function

```
void UMediaTexture::JustInTimeRender()
```

AST · строки 541–547

```
543 Если (FMediaTextureResource* MediaResource = static_cast<FMediaTextureResource*>(GetResource()))
545   Вызывает MediaResource->JustInTimeRender()
```

<a id="sym-1462856"></a>

## UMediaTexture::UpdateSampleInfo

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 549 · function

```
void UMediaTexture::UpdateSampleInfo(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 549–560

```
551 Записывает в CurrentAspectRatio значение (float)Sample->GetAspectRatio()
552 Выбор ветви — switch (Sample->GetOrientation())
554   Ветка EMediaOrientation::Original
554     Записывает в CurrentOrientation значение MTORI_Original
554     Выходит из ближайшего цикла или switch — break;
555   Ветка EMediaOrientation::CW90
555     Записывает в CurrentOrientation значение MTORI_CW90
555     Выходит из ближайшего цикла или switch — break;
556   Ветка EMediaOrientation::CW180
556     Записывает в CurrentOrientation значение MTORI_CW180
556     Выходит из ближайшего цикла или switch — break;
557   Ветка EMediaOrientation::CW270
557     Записывает в CurrentOrientation значение MTORI_CW270
557     Выходит из ближайшего цикла или switch — break;
558   Ветка default
558     Записывает в CurrentOrientation значение MTORI_Original
```

<a id="sym-1462857"></a>

## UMediaTexture::UpdatePlayerAndQueue

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 562 · function

```
void UMediaTexture::UpdatePlayerAndQueue(TSharedPtr<FMediaTextureSampleQueue> InSampleQueue)
```

AST · строки 562–597

```
564 Если (UMediaPlayer* CurrentPlayerPtr = CurrentPlayer.Get())
566   Объявляет — const FGuid PlayerGuid = CurrentPlayerPtr->GetGuid();
569   Если (CurrentGuid != PlayerGuid)
571     Если (FMediaTextureResource* MediaResource = static_cast<FMediaTextureResource*>(GetResource()))
573       Вызывает MediaResource->FlushPendingData()
576     Записывает в SampleQueue значение InSampleQueue ? MoveTemp(InSampleQueue) : MakeShared<FMediaTextureSampleQueue, ESPMode::ThreadSafe>()
577     Вызывает CurrentPlayerPtr->GetPlayerFacade()->AddVideoSampleSink(SampleQueue.ToSharedRef())
578     Записывает в CurrentGuid значение PlayerGuid
581 Иначе
584   Если (CurrentGuid != DefaultGuid)
587     Вызывает SampleQueue.Reset()
588     Записывает в CurrentGuid значение DefaultGuid
590     Если (FMediaTextureResource* MediaResource = static_cast<FMediaTextureResource*>(GetResource()))
592       Вызывает MediaResource->FlushPendingData()
```

<a id="sym-1462858"></a>

## UMediaTexture::GetNextSampleTime

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 599 · function

```
FTimespan UMediaTexture::GetNextSampleTime() const
```

AST · строки 599–602

```
601 Возвращает CachedNextSampleTime
```

<a id="sym-1462859"></a>

## UMediaTexture::GetAvailableSampleCount

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 604 · function

```
int32 UMediaTexture::GetAvailableSampleCount() const
```

Возвращает результат SampleQueue->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает SampleQueue->Num()
```

<a id="sym-1462860"></a>

## UMediaTexture::GetCurrentAspectRatio

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 609 · function

```
float UMediaTexture::GetCurrentAspectRatio() const
```

AST · строки 609–612

```
611 Возвращает CurrentAspectRatio
```

<a id="sym-1462861"></a>

## UMediaTexture::GetCurrentOrientation

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 614 · function

```
MediaTextureOrientation UMediaTexture::GetCurrentOrientation() const
```

AST · строки 614–617

```
616 Возвращает CurrentOrientation
```

<a id="sym-1462862"></a>

## UMediaTexture::GetMipMapBias

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 619 · function

```
float UMediaTexture::GetMipMapBias() const
```

Возвращает результат FMath::Clamp с аргументами MipMapBias, -16.0f, 15.99f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–623

```
622 Возвращает FMath::Clamp(MipMapBias, -16.0f, 15.99f)
```

<a id="sym-1462863"></a>

## UMediaTexture::SetMipMapBias

Source/Runtime/MediaAssets/Private/Assets/MediaTexture.cpp, строка 625 · function

```
void UMediaTexture::SetMipMapBias(float InMipMapBias)
```

Выполняет присваивание MipMapBias из InMipMapBias. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 625–628

```
627 Записывает в MipMapBias значение InMipMapBias
```

<a id="sym-1462864"></a>

## FMediaTextureTracker::Get

Source/Runtime/MediaAssets/Private/Assets/MediaTextureTracker.cpp, строка 8 · function

```
FMediaTextureTracker & FMediaTextureTracker::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FMediaTextureTracker Engine;
11 Возвращает Engine
```

<a id="sym-1462865"></a>

## FMediaTextureTracker::RegisterTexture

Source/Runtime/MediaAssets/Private/Assets/MediaTextureTracker.cpp, строка 14 · function

```
void FMediaTextureTracker::RegisterTexture(TSharedPtr<FMediaTextureTrackerObject,ESPMode::ThreadSafe> & InInfo,TObjectPtr<UMediaTexture> InTexture)
```

AST · строки 14–43

```
17 Вызывает check(IsInGameThread())
20 Объявляет — TWeakObjectPtr<UMediaTexture> TexturePtr(InTexture);
21 Если (MediaTextures.Contains(TexturePtr) == false)
23   Вызывает MediaTextures.Emplace(TexturePtr)
24   Вызывает MapTextureToObject.Emplace(TexturePtr)
29 Объявляет — TArray<TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>>* FoundObjects = MapTextureToObject.Find(TexturePtr);
30 Объявляет — const bool bAlreadyRegistered = FoundObjects->ContainsByPredicate( [&InInfo](const TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>& InObject) { return InObject.Pin() == InInfo; });
35 Если (bAlreadyRegistered)
37   Завершает вызов без значения
40 Вызывает FoundObjects->Add(InInfo)
42 Вызывает ObjectRegisteredDelegate.Broadcast(InTexture, InInfo)
```

<a id="sym-1462866"></a>

## FMediaTextureTracker::RegisterTexture::__anon589ea5740102

Source/Runtime/MediaAssets/Private/Assets/MediaTextureTracker.cpp, строка 32 · function

```
FMediaTextureTracker::RegisterTexture::__anon589ea5740102(const TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>& InObject)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&InInfo]
33 Возвращает InObject.Pin() == InInfo
```

<a id="sym-1462867"></a>

## FMediaTextureTracker::UnregisterTexture

Source/Runtime/MediaAssets/Private/Assets/MediaTextureTracker.cpp, строка 45 · function

```
void FMediaTextureTracker::UnregisterTexture(TSharedPtr<FMediaTextureTrackerObject,ESPMode::ThreadSafe> & InInfo,TObjectPtr<UMediaTexture> InTexture)
```

AST · строки 45–93

```
48 Вызывает check(IsInGameThread())
50 Если (InTexture != nullptr)
52   Объявляет — TWeakObjectPtr<UMediaTexture> TexturePtr(InTexture);
53   Если (TArray<TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>>* FoundObjects = MapTextureToObject.Find(TexturePtr))
55     Если (FoundObjects->RemoveSwap(InInfo) > 0)
57       Вызывает ObjectUnregisteredDelegate.Broadcast(InTexture, InInfo)
61       Если (FoundObjects->IsEmpty())
63         Вызывает MapTextureToObject.Remove(TexturePtr)
64         Вызывает MediaTextures.RemoveSwap(TexturePtr)
68   Завершает вызов без значения
76 Объявляет — TArray<TWeakObjectPtr<UMediaTexture>, TInlineAllocator<1>> EmptiedTextures;
77 Перебор — for (TPair<TWeakObjectPtr<UMediaTexture>, TArray<TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>>>& Pair : MapTextureToObject)
79   Если (Pair.Value.RemoveSwap(InInfo) > 0)
81     Вызывает ObjectUnregisteredDelegate.Broadcast(Pair.Key.Get(), InInfo)
82     Если (Pair.Value.IsEmpty())
84       Вызывает EmptiedTextures.Add(Pair.Key)
88 Перебор — for (const TWeakObjectPtr<UMediaTexture>& Key : EmptiedTextures)
90   Вызывает MapTextureToObject.Remove(Key)
91   Вызывает MediaTextures.RemoveSwap(Key)
```

<a id="sym-1462868"></a>

## FMediaTextureTracker::GetObjects

Source/Runtime/MediaAssets/Private/Assets/MediaTextureTracker.cpp, строка 95 · function

```
const TArray<TWeakPtr<FMediaTextureTrackerObject,ESPMode::ThreadSafe>> * FMediaTextureTracker::GetObjects(TObjectPtr<UMediaTexture> InTexture) const
```

AST · строки 95–101

```
97 Вызывает check(IsInGameThread())
99 Объявляет — const TArray<TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>>* ObjectsPtr = MapTextureToObject.Find(InTexture);
100 Возвращает ObjectsPtr
```

<a id="sym-1462869"></a>

## FMediaTileSelection::FMediaTileSelection

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 7 · function

```
FMediaTileSelection::FMediaTileSelection(int32 InNumTilesX,int32 InNumTilesY,bool bInDefaultVisibility)
```

AST · строки 7–13

```
8 Инициализирует — : Tiles(bInDefaultVisibility, InNumTilesX * InNumTilesY) , Dimensions(InNumTilesX, InNumTilesY) , CachedVisibleRegion() , bCachedVisibleRegionDirty(true)
12 Пустое тело функции.
```

<a id="sym-1462870"></a>

## FMediaTileSelection::CreateForTargetMipLevel

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 15 · function

```
FMediaTileSelection FMediaTileSelection::CreateForTargetMipLevel(const FIntPoint & InMipZeroResolution,const FIntPoint & InTileSize,int32 InTargetMipLevel,bool bInDefaultVisibility)
```

AST · строки 15–32

```
17 Вызывает ensure(InTargetMipLevel >= 0)
19 Если (InTileSize.X == 0 || InTileSize.Y == 0)
21   Возвращает FMediaTileSelection(1, 1, bInDefaultVisibility)
26 Объявляет — const int32 ClampedMipLevel = FMath::Clamp(InTargetMipLevel, 0, 30);
27 Объявляет — const int32 MipLevelDiv = 1 << ClampedMipLevel;
28 Объявляет — int32 NumTilesX = FMath::Max(1, FMath::CeilToInt(static_cast<float>(InMipZeroResolution.X) / MipLevelDiv / InTileSize.X));
29 Объявляет — int32 NumTilesY = FMath::Max(1, FMath::CeilToInt(static_cast<float>(InMipZeroResolution.Y) / MipLevelDiv / InTileSize.Y));
31 Возвращает FMediaTileSelection(NumTilesX, NumTilesY, bInDefaultVisibility)
```

<a id="sym-1462871"></a>

## FMediaTileSelection::IsAnyVisible

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 34 · function

```
bool FMediaTileSelection::IsAnyVisible() const
```

Возвращает результат Tiles.Contains с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Tiles.Contains(true)
```

<a id="sym-1462872"></a>

## FMediaTileSelection::IsVisible

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 39 · function

```
bool FMediaTileSelection::IsVisible(int32 InTileCoordX,int32 InTileCoordY) const
```

AST · строки 39–42

```
41 Возвращает Tiles[ToIndex(InTileCoordX, InTileCoordY, Dimensions)]
```

<a id="sym-1462873"></a>

## FMediaTileSelection::Contains

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 44 · function

```
bool FMediaTileSelection::Contains(const FMediaTileSelection & InOther) const
```

AST · строки 44–81

```
48 Если (!ensureMsgf(Dimensions == InOther.Dimensions, TEXT("FMediaTileSelection::Contains dimension mismatch (%dx%d vs %dx%d)"), Dimensions.X, Dimensions.Y, InOther.Dimensions.X, InOther.Dimensions.Y))
52   Возвращает false
57 Объявляет — TBitArray<>::FConstWordIterator ThisIterator(Tiles);
58 Объявляет — TBitArray<>::FConstWordIterator OtherIterator(InOther.Tiles);
60 Вызывает ThisIterator.FillMissingBits(0u)
61 Вызывает OtherIterator.FillMissingBits(0u)
63 Цикл с условием — while (ThisIterator || OtherIterator)
65   Объявляет — const uint32 A = ThisIterator ? ThisIterator.GetWord() : 0u;
66   Объявляет — const uint32 B = OtherIterator ? OtherIterator.GetWord() : 0u;
67   Если (A != B)
70     Если ((A & B) != B)
72       Возвращает false
76   Операция — ++ThisIterator
77   Операция — ++OtherIterator
80 Возвращает true
```

<a id="sym-1462874"></a>

## FMediaTileSelection::Include

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 83 · function

```
void FMediaTileSelection::Include(const FMediaTileSelection & InOther)
```

AST · строки 83–88

```
85 Вызывает ensure(Tiles.Num() == InOther.Tiles.Num())
87 Записывает в Tiles значение TBitArray<>::BitwiseOR(Tiles, InOther.Tiles, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1462875"></a>

## FMediaTileSelection::SetVisible

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 90 · function

```
void FMediaTileSelection::SetVisible(int32 InTileCoordX,int32 InTileCoordY)
```

AST · строки 90–102

```
94 Вызывает ensureMsgf(0 <= InTileCoordX && InTileCoordX < Dimensions.X && 0 <= InTileCoordY && InTileCoordY < Dimensions.Y, TEXT("FMediaTileSelection::SetVisible out-of-range coord (%d, %d) for dimensions (%d, %d)"), InTileCoordX, InTileCoordY, Dimensions.X, Dimensions.Y)
97 Объявляет — const int32 ClampedX = FMath::Clamp(InTileCoordX, 0, Dimensions.X - 1);
98 Объявляет — const int32 ClampedY = FMath::Clamp(InTileCoordY, 0, Dimensions.Y - 1);
99 Объявляет — const int32 Index = ToIndex(ClampedX, ClampedY, Dimensions);
100 Записывает в Tiles[Index] значение true
101 Записывает в bCachedVisibleRegionDirty значение true
```

<a id="sym-1462876"></a>

## FMediaTileSelection::GetVisibleCoordinates

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 104 · function

```
TArray<FIntPoint> FMediaTileSelection::GetVisibleCoordinates() const
```

AST · строки 104–120

```
106 Объявляет — TArray<FIntPoint> OutCoordinates;
108 Цикл — for (int32 CoordY = 0; CoordY < Dimensions.Y; ++CoordY)
110   Цикл — for (int32 CoordX = 0; CoordX < Dimensions.X; ++CoordX)
112     Если (Tiles[ToIndex(CoordX, CoordY, Dimensions)])
114       Вызывает OutCoordinates.Emplace(CoordX, CoordY)
119 Возвращает OutCoordinates
```

<a id="sym-1462877"></a>

## FMediaTileSelection::GetVisibleRegions

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 122 · function

```
TArray<FIntRect> FMediaTileSelection::GetVisibleRegions(const FMediaTileSelection * InCurrentTileSelection) const
```

AST · строки 122–191

```
130 Объявляет — TArray<TArray<FIntRect>> RowsOfRegions;
132 Цикл — for (int32 CoordY = 0; CoordY < Dimensions.Y; ++CoordY)
134   Объявляет — TArray<FIntRect> RegionsPerRow;
135   Объявляет — TBitArray<> PreviousVisibleTiles(0, Dimensions.X);
136   Цикл — for (int32 CoordX = 0; CoordX < Dimensions.X; ++CoordX)
138     Объявляет — const int32 TileIndex = ToIndex(CoordX, CoordY, Dimensions);
140     Объявляет — bool bOnlyIncludeMissingTiles = InCurrentTileSelection != nullptr;
143     Объявляет — const bool bIsThisTileMissing = bOnlyIncludeMissingTiles ? (!Tiles[TileIndex] && InCurrentTileSelection->Tiles[TileIndex]) : (Tiles[TileIndex]);
144     Если (bIsThisTileMissing)
146       Объявляет — FIntPoint TileCoord(CoordX, CoordY);
147       Записывает в PreviousVisibleTiles[CoordX] значение true
148       Объявляет — const bool bIsPreviousRowTileVisible = (CoordX > 0) ? PreviousVisibleTiles[CoordX - 1] : false;
150       Если (bIsPreviousRowTileVisible)
152         Вызывает RegionsPerRow.Last().Include(TileCoord + 1)
154       Иначе
156         Вызывает RegionsPerRow.Emplace(TileCoord, TileCoord + 1)
161   Если (RegionsPerRow.Num() > 0)
163     Вызывает RowsOfRegions.Add(MoveTemp(RegionsPerRow))
167 Объявляет — TArray<FIntRect> FinalRegions;
169 Перебор — for (const TArray<FIntRect>& RegionsPerRow : RowsOfRegions)
171   Перебор — for (const FIntRect& Region : RegionsPerRow)
173     Объявляет — FIntRect* ContiguousRegion = FinalRegions.FindByPredicate([&Region](const FIntRect& BatchedRegion) { // Batch row regions if their width matches and if they are vertically contiguous. return (Region.Min.X == BatchedRegion.Min.X) && (Region.Max.X == BatchedRegion.Max.X) && (Region.Min.Y == BatchedRegion.Max.Y); });
179     Если (ContiguousRegion != nullptr)
181       Операция — ContiguousRegion->Max.Y++
183     Иначе
185       Вызывает FinalRegions.Add(Region)
190 Возвращает FinalRegions
```

<a id="sym-1462878"></a>

## FMediaTileSelection::GetVisibleRegions::__anon365e700b0102

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 174 · function

```
FMediaTileSelection::GetVisibleRegions::__anon365e700b0102(const FIntRect& BatchedRegion)
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [&Region]
176 Возвращает (Region.Min.X == BatchedRegion.Min.X) && (Region.Max.X == BatchedRegion.Max.X) && (Region.Min.Y == BatchedRegion.Max.Y)
```

<a id="sym-1462879"></a>

## FMediaTileSelection::GetVisibleRegion

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 193 · function

```
FIntRect FMediaTileSelection::GetVisibleRegion() const
```

AST · строки 193–230

```
198 Если (bCachedVisibleRegionDirty)
200   Объявляет — FIntPoint Min = TNumericLimits<int32>::Max();
201   Объявляет — FIntPoint Max = TNumericLimits<int32>::Min();
203   Цикл — for (int32 CoordY = 0; CoordY < Dimensions.Y; ++CoordY)
205     Цикл — for (int32 CoordX = 0; CoordX < Dimensions.X; ++CoordX)
207       Если (Tiles[ToIndex(CoordX, CoordY, Dimensions)])
209         Записывает в Min.X значение FMath::Min(Min.X, CoordX)
210         Записывает в Min.Y значение FMath::Min(Min.Y, CoordY)
211         Записывает в Max.X значение FMath::Max(Max.X, CoordX)
212         Записывает в Max.Y значение FMath::Max(Max.Y, CoordY)
217   Если (Max.X >= Min.X && Max.Y >= Min.Y)
219     Записывает в CachedVisibleRegion значение FIntRect(Min, Max + 1)
221   Иначе
223     Записывает в CachedVisibleRegion значение FIntRect()
226   Записывает в bCachedVisibleRegionDirty значение false
229 Возвращает CachedVisibleRegion
```

<a id="sym-1462880"></a>

## FMediaTileSelection::NumVisibleTiles

Source/Runtime/MediaAssets/Private/Assets/MediaTileSelection.cpp, строка 232 · function

```
int32 FMediaTileSelection::NumVisibleTiles() const
```

AST · строки 232–248

```
234 Объявляет — int32 NumVisibleTiles = 0;
236 Цикл — for (int32 CoordY = 0; CoordY < Dimensions.Y; ++CoordY)
238   Цикл — for (int32 CoordX = 0; CoordX < Dimensions.X; ++CoordX)
240     Если (Tiles[ToIndex(CoordX, CoordY, Dimensions)])
242       Операция — ++NumVisibleTiles
247 Возвращает NumVisibleTiles
```

<a id="sym-1462881"></a>

## FMediaTileVisibilityRequest::Reset

Source/Runtime/MediaAssets/Private/Assets/MediaTileVisibility.cpp, строка 8 · function

```
void FMediaTileVisibilityRequest::Reset()
```

AST · строки 8–12

```
10 Вызывает VisibleTiles.Reset()
11 Записывает в MipLevelToUpscale значение -1
```

<a id="sym-1462882"></a>

## FMediaTileVisibilityRequest::Merge

Source/Runtime/MediaAssets/Private/Assets/MediaTileVisibility.cpp, строка 14 · function

```
void FMediaTileVisibilityRequest::Merge(const FMediaTileVisibilityRequest & InOther)
```

AST · строки 14–52

```
16 Перебор — for (const TPair<int32, FMediaTileSelection>& Pair : InOther.VisibleTiles)
18   Если (FMediaTileSelection* Existing = VisibleTiles.Find(Pair.Key))
20     Если (Existing->GetDimensions() == Pair.Value.GetDimensions())
22       Вызывает Existing->Include(Pair.Value)
24     Иначе
29       Объявляет — const FIntPoint ExistingDim = Existing->GetDimensions();
30       Объявляет — const FIntPoint OtherDim = Pair.Value.GetDimensions();
31       Если (OtherDim.X * OtherDim.Y > ExistingDim.X * ExistingDim.Y)
33         Записывает в *Existing значение Pair.Value
35       Вызывает ensureMsgf(false, TEXT("FMediaTileVisibilityRequest::Merge: dimension mismatch at mip %d"), Pair.Key)
40   Иначе
42     Вызывает VisibleTiles.Add(Pair.Key, Pair.Value)
46 Если (InOther.MipLevelToUpscale >= 0)
48   Записывает в MipLevelToUpscale значение (MipLevelToUpscale >= 0) ? FMath::Min(MipLevelToUpscale, InOther.MipLevelToUpscale) : InOther.MipLevelToUpscale
```

<a id="sym-1462883"></a>

## UPlatformMediaSource::PreSave

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 19 · function

```
void UPlatformMediaSource::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 19–31

```
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
24   Если (TargetPlatform)
26     Объявляет — TObjectPtr<UMediaSource>* PlatformMediaSource = PlatformMediaSources.Find(TargetPlatform->IniPlatformName());
27     Записывает в MediaSource значение (PlatformMediaSource != nullptr) ? *PlatformMediaSource : nullptr
30 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1462884"></a>

## UPlatformMediaSource::GetUrl

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 36 · function

```
FString UPlatformMediaSource::GetUrl() const
```

AST · строки 36–49

```
39 Объявляет — static bool bIsGettingUrl = false;
40 Если (bIsGettingUrl)
42   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetUrl - Reentrant calls are not supported. Asset: %ls", *GetPathName())
43   Возвращает FString()
45 Объявляет — TGuardValue<bool> GettingUrlGuard(bIsGettingUrl, true);
47 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
48 Возвращает (PlatformMediaSource != nullptr) ? PlatformMediaSource->GetUrl() : FString()
```

<a id="sym-1462885"></a>

## UPlatformMediaSource::Serialize

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 52 · function

```
void UPlatformMediaSource::Serialize(FArchive & Ar)
```

AST · строки 52–159

```
54 Вызывает Super::Serialize(Ar)
56 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
57 Вызывает Ar.UsingCustomVersion(FMediaFrameworkObjectVersion::GUID)
59 Объявляет — auto MediaCustomVersion = Ar.CustomVer(FMediaFrameworkObjectVersion::GUID);
60 Объявляет — auto SeqCustomVersion = Ar.CustomVer(FSequencerObjectVersion::GUID);
62 Если (Ar.IsLoading() && (SeqCustomVersion < FSequencerObjectVersion::RenameMediaSourcePlatformPlayers))
64   Объявляет — FString DummyDefaultSource;
65   Операция — Ar << DummyDefaultSource
67   Ветка препроцессора — #if WITH_EDITORONLY_DATA
68     Операция — Ar << PlatformMediaSources
71 Иначе
73   Ветка препроцессора — #if WITH_EDITORONLY_DATA
74     Если (Ar.IsFilterEditorOnly())
76       Операция — Ar << MediaSource
78     Иначе
80       Объявляет — IMediaModule* MediaModule = static_cast<IMediaModule*>(FModuleManager::Get().GetModule(TEXT("Media")));
82       Если (Ar.IsLoading() && MediaCustomVersion < FMediaFrameworkObjectVersion::SerializeGUIDsInPlatformMediaSourceInsteadOfPlainNames)
85         Объявляет — decltype(PlatformMediaSources) OldPlatformMediaSources;
87         Операция — Ar << OldPlatformMediaSources
91         Вызывает PlatformMediaSources.Empty()
92         Вызывает BlindPlatformMediaSources.Empty()
93         Если (MediaModule)
95           Перебор — for (auto Entry : OldPlatformMediaSources)
97             Объявляет — FGuid PlatformGuid = MediaModule->GetPlatformGuid(FName(Entry.Key));
98             Если (PlatformGuid.IsValid())
100               Вызывает PlatformMediaSources.Add(Entry)
105       Иначе
108         Объявляет — TMap<FGuid, UMediaSource*> PlatformGuidMediaSources;
110         Если (Ar.IsSaving())
112           Если (MediaModule)
114             Перебор — for (auto Entry : PlatformMediaSources)
116               Объявляет — FGuid PlatformGuid = MediaModule->GetPlatformGuid(FName(Entry.Key));
118               Если (PlatformGuid.IsValid())
120                 Вызывает PlatformGuidMediaSources.Add(TTuple<FGuid, UMediaSource*>(PlatformGuid, Entry.Value))
126           Перебор — for (auto BlindEntry : BlindPlatformMediaSources)
128             Вызывает PlatformGuidMediaSources.FindOrAdd(BlindEntry.Key, BlindEntry.Value)
131           Операция — Ar << PlatformGuidMediaSources
133         Иначе
133           Если (Ar.IsLoading())
135             Операция — Ar << PlatformGuidMediaSources
137             Вызывает PlatformMediaSources.Empty()
138             Вызывает BlindPlatformMediaSources.Empty()
139             Перебор — for (auto Entry : PlatformGuidMediaSources)
141               Объявляет — FName PlatformName = MediaModule ? MediaModule->GetPlatformName(Entry.Key) : FName();
143               Если (PlatformName.IsValid())
145                 Вызывает PlatformMediaSources.Add(TTuple<FString, UMediaSource*>(PlatformName.ToString(), Entry.Value))
147               Иначе
149                 Вызывает BlindPlatformMediaSources.Add(Entry)
155     Ветка препроцессора — #else
156       Операция — Ar << MediaSource
```

<a id="sym-1462886"></a>

## UPlatformMediaSource::Validate

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 162 · function

```
bool UPlatformMediaSource::Validate() const
```

AST · строки 162–188

```
165 Объявляет — static bool bIsValidating = false;
166 Если (bIsValidating)
168   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::Validate - Reentrant calls are not supported. Asset: %ls", *GetPathName())
169   Возвращает false
171 Объявляет — TGuardValue<bool> ValidatingGuard(bIsValidating, true);
173 Ветка препроцессора — #if WITH_EDITORONLY_DATA
174   Перебор — for (auto PlatformNameMediaSourcePair : PlatformMediaSources)
176     Объявляет — UMediaSource* PlatformMediaSource = PlatformNameMediaSourcePair.Value;
178     Если (PlatformMediaSource != nullptr && PlatformMediaSource->Validate() == false)
180       Возвращает false
184   Возвращает PlatformMediaSources.Num() > 0
185   Ветка препроцессора — #else
186     Возвращает (MediaSource != nullptr) ? MediaSource->Validate() : false
```

<a id="sym-1462887"></a>

## UPlatformMediaSource::GetDescriptionString

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 191 · function

```
FString UPlatformMediaSource::GetDescriptionString() const
```

AST · строки 191–204

```
194 Объявляет — static bool bIsGettingConfigText = false;
195 Если (bIsGettingConfigText)
197   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetConfigurationDisplayText - Reentrant calls are not supported. Asset: %ls", *GetPathName())
198   Возвращает FString()
200 Объявляет — TGuardValue<bool> Guard(bIsGettingConfigText, true);
202 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
203 Возвращает (PlatformMediaSource != nullptr) ? PlatformMediaSource->GetDescriptionString() : FString()
```

<a id="sym-1462888"></a>

## UPlatformMediaSource::GetDetailsPanelInfoElements

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 206 · function

```
void UPlatformMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 206–222

```
209 Объявляет — static bool bIsGettingInfoElements = false;
210 Если (bIsGettingInfoElements)
212   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetDetailsPanelInfoElements - Reentrant calls are not supported. Asset: %ls", *GetPathName())
213   Завершает вызов без значения
215 Объявляет — TGuardValue<bool> Guard(bIsGettingInfoElements, true);
217 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
218 Если (PlatformMediaSource != nullptr)
220   Вызывает PlatformMediaSource->GetDetailsPanelInfoElements(OutInfoElements)
```

<a id="sym-1462889"></a>

## UPlatformMediaSource::GetMediaSource

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 228 · function

```
UMediaSource * UPlatformMediaSource::GetMediaSource() const
```

AST · строки 228–243

```
230 Ветка препроцессора — #if WITH_EDITORONLY_DATA
231   Объявляет — const FString RunningPlatformName(FPlatformProperties::IniPlatformName());
232   Объявляет — TObjectPtr<UMediaSource> const* PlatformMediaSource = PlatformMediaSources.Find(RunningPlatformName);
234   Если (PlatformMediaSource == nullptr)
236     Возвращает nullptr
239   Возвращает *PlatformMediaSource
240   Ветка препроцессора — #else
241     Возвращает MediaSource
```

<a id="sym-1462890"></a>

## UPlatformMediaSource::GetDesiredPlayerName

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 249 · function

```
FName UPlatformMediaSource::GetDesiredPlayerName() const
```

AST · строки 249–259

```
251 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
253 Если (PlatformMediaSource != nullptr)
255   Возвращает PlatformMediaSource->GetDesiredPlayerName()
258 Возвращает Super::GetDesiredPlayerName()
```

<a id="sym-1462891"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 262 · function

```
bool UPlatformMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 262–281

```
265 Объявляет — static bool bIsGettingOption = false;
266 Если (bIsGettingOption)
268   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
269   Возвращает DefaultValue
271 Объявляет — TGuardValue<bool> GettingOptionGuard(bIsGettingOption, true);
273 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
275 Если (PlatformMediaSource != nullptr)
277   Возвращает PlatformMediaSource->GetMediaOption(Key, DefaultValue)
280 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462892"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 284 · function

```
double UPlatformMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

AST · строки 284–303

```
287 Объявляет — static bool bIsGettingOption = false;
288 Если (bIsGettingOption)
290   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
291   Возвращает DefaultValue
293 Объявляет — TGuardValue<bool> GettingOptionGuard(bIsGettingOption, true);
295 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
297 Если (PlatformMediaSource != nullptr)
299   Возвращает PlatformMediaSource->GetMediaOption(Key, DefaultValue)
302 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462893"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 306 · function

```
int64 UPlatformMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 306–325

```
309 Объявляет — static bool bIsGettingOption = false;
310 Если (bIsGettingOption)
312   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
313   Возвращает DefaultValue
315 Объявляет — TGuardValue<bool> GettingOptionGuard(bIsGettingOption, true);
317 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
319 Если (PlatformMediaSource != nullptr)
321   Возвращает PlatformMediaSource->GetMediaOption(Key, DefaultValue)
324 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462894"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 328 · function

```
FString UPlatformMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 328–347

```
331 Объявляет — static bool bIsGettingOption = false;
332 Если (bIsGettingOption)
334   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
335   Возвращает DefaultValue
337 Объявляет — TGuardValue<bool> GettingOptionGuard(bIsGettingOption, true);
339 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
341 Если (PlatformMediaSource != nullptr)
343   Возвращает PlatformMediaSource->GetMediaOption(Key, DefaultValue)
346 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462895"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 350 · function

```
FText UPlatformMediaSource::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

AST · строки 350–369

```
353 Объявляет — static bool bIsGettingOption = false;
354 Если (bIsGettingOption)
356   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
357   Возвращает DefaultValue
359 Объявляет — TGuardValue<bool> GettingOptionGuard(bIsGettingOption, true);
361 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
363 Если (PlatformMediaSource != nullptr)
365   Возвращает PlatformMediaSource->GetMediaOption(Key, DefaultValue)
368 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462896"></a>

## UPlatformMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Private/Assets/PlatformMediaSource.cpp, строка 372 · function

```
bool UPlatformMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 372–391

```
375 Объявляет — static bool bIsHasOption = false;
376 Если (bIsHasOption)
378   Вызывает UE_LOGF(LogMediaAssets, Warning, "UPlatformMediaSource::HasMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
379   Возвращает false
381 Объявляет — TGuardValue<bool> HasOptionGuard(bIsHasOption, true);
383 Объявляет — UMediaSource* PlatformMediaSource = GetMediaSource();
385 Если (PlatformMediaSource != nullptr)
387   Возвращает PlatformMediaSource->HasMediaOption(Key)
390 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-1462897"></a>

## UStreamMediaSource::GetUrl

Source/Runtime/MediaAssets/Private/Assets/StreamMediaSource.cpp, строка 11 · function

```
FString UStreamMediaSource::GetUrl() const
```

AST · строки 11–14

```
13 Возвращает StreamUrl
```

<a id="sym-1462898"></a>

## UStreamMediaSource::Validate

Source/Runtime/MediaAssets/Private/Assets/StreamMediaSource.cpp, строка 17 · function

```
bool UStreamMediaSource::Validate() const
```

AST · строки 17–20

```
19 Возвращает StreamUrl.Contains(TEXT("://"))
```

<a id="sym-1462899"></a>

## UStreamMediaSource::PostEditChangeProperty

Source/Runtime/MediaAssets/Private/Assets/StreamMediaSource.cpp, строка 24 · function

```
void UStreamMediaSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 24–32

```
26 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
28 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UStreamMediaSource, StreamUrl))
30   Вызывает GenerateThumbnail()
```

<a id="sym-1462900"></a>

## UTimeSynchronizableMediaSource::UTimeSynchronizableMediaSource

Source/Runtime/MediaAssets/Private/Assets/TimeSynchronizableMediaSource.cpp, строка 9 · function

```
UTimeSynchronizableMediaSource::UTimeSynchronizableMediaSource()
```

AST · строки 9–13

```
10 Инициализирует — : bUseTimeSynchronization(false) , FrameDelay(0) , TimeDelay(0.0)
13 Пустое тело функции.
```

<a id="sym-1462901"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/TimeSynchronizableMediaSource.cpp, строка 20 · function

```
bool UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 20–33

```
22 Если (Key == TimeSynchronizableMedia::UseTimeSynchronizatioOption)
24   Возвращает bUseTimeSynchronization
27 Если (Key == TimeSynchronizableMedia::AutoDetect)
29   Возвращает bAutoDetectInput
32 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462902"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/TimeSynchronizableMediaSource.cpp, строка 35 · function

```
int64 UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 35–43

```
37 Если (Key == TimeSynchronizableMedia::FrameDelay)
39   Возвращает FMath::Clamp(FrameDelay, 0, 4)
42 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462903"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/TimeSynchronizableMediaSource.cpp, строка 45 · function

```
double UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

AST · строки 45–53

```
47 Если (Key == TimeSynchronizableMedia::TimeDelay)
49   Возвращает TimeDelay
52 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462904"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Private/Assets/TimeSynchronizableMediaSource.cpp, строка 55 · function

```
FString UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

Возвращает результат Super::GetMediaOption с аргументами Key, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-1462905"></a>

## UTimeSynchronizableMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Private/Assets/TimeSynchronizableMediaSource.cpp, строка 60 · function

```
bool UTimeSynchronizableMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 60–71

```
62 Если (Key == TimeSynchronizableMedia::UseTimeSynchronizatioOption || Key == TimeSynchronizableMedia::FrameDelay || Key == TimeSynchronizableMedia::TimeDelay || Key == TimeSynchronizableMedia::AutoDetect)
67   Возвращает true
70 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-1462906"></a>

## FMediaSourceColorSettings::UpdateColorSpaceChromaticities

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 8 · function

```
void FMediaSourceColorSettings::UpdateColorSpaceChromaticities()
```

AST · строки 8–15

```
10 Если (ColorSpaceOverride != ETextureColorSpace::TCS_Custom)
12   Объявляет — UE::Color::FColorSpace Chromaticities(static_cast<UE::Color::EColorSpace>(ColorSpaceOverride));
13   Вызывает Chromaticities.GetChromaticities(RedChromaticityCoordinate, GreenChromaticityCoordinate, BlueChromaticityCoordinate, WhiteChromaticityCoordinate)
```

<a id="sym-1462907"></a>

## FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 18 · function

```
FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings()
```

AST · строки 18–23

```
19 Инициализирует — : EncodingOverride(UE::Color::EEncoding::None) , ReferenceWhiteOverride(UE::Color::EReferenceWhite::None) , ColorSpaceOverride() , ChromaticAdaptationMethod(UE::Color::DEFAULT_CHROMATIC_ADAPTATION_METHOD)
23 Пустое тело функции.
```

<a id="sym-1462908"></a>

## FNativeMediaSourceColorSettings::~FNativeMediaSourceColorSettings

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 25 · prototype

```
FNativeMediaSourceColorSettings::~FNativeMediaSourceColorSettings()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462909"></a>

## FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 27 · function

```
FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings(const FNativeMediaSourceColorSettings & Other)
```

AST · строки 27–35

```
29 Вызывает EncodingOverride.store(Other.EncodingOverride)
30 Вызывает ReferenceWhiteOverride.store(Other.ReferenceWhiteOverride)
31 Вызывает ChromaticAdaptationMethod.store(Other.ChromaticAdaptationMethod)
33 Объявляет — FScopeLock Lock(&Other.ColorSpaceCriticalSection);
34 Записывает в ColorSpaceOverride значение Other.ColorSpaceOverride
```

<a id="sym-1462910"></a>

## FNativeMediaSourceColorSettings::operator =

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 37 · function

```
FNativeMediaSourceColorSettings & FNativeMediaSourceColorSettings::operator =(const FNativeMediaSourceColorSettings & Other)
```

Границы Ctags · строки 37–50

```
39 Если (this != &Other)
41   Вызывает EncodingOverride.store(Other.EncodingOverride)
42   Вызывает ReferenceWhiteOverride.store(Other.ReferenceWhiteOverride)
43   Вызывает ChromaticAdaptationMethod.store(Other.ChromaticAdaptationMethod)
45   Объявляет — FScopeLock Lock(&ColorSpaceCriticalSection);
46   Объявляет — FScopeLock LockOther(&Other.ColorSpaceCriticalSection);
47   Записывает в ColorSpaceOverride значение Other.ColorSpaceOverride
49 Возвращает *this
```

<a id="sym-1462911"></a>

## FNativeMediaSourceColorSettings::Update

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 52 · function

```
void FNativeMediaSourceColorSettings::Update(const FMediaSourceColorSettings & InSettings)
```

AST · строки 52–77

```
54 Записывает в EncodingOverride значение static_cast<UE::Color::EEncoding>(InSettings.EncodingOverride)
55 Записывает в ReferenceWhiteOverride значение static_cast<UE::Color::EReferenceWhite>(InSettings.ReferenceWhiteOverride)
56 Записывает в ChromaticAdaptationMethod значение static_cast<UE::Color::EChromaticAdaptationMethod>(InSettings.ChromaticAdaptationMethod)
58 Объявляет — FScopeLock Lock(&ColorSpaceCriticalSection);
60 Если (InSettings.ColorSpaceOverride == ETextureColorSpace::TCS_Custom)
62   Записывает в ColorSpaceOverride значение UE::Color::FColorSpace( InSettings.RedChromaticityCoordinate, InSettings.GreenChromaticityCoordinate, InSettings.BlueChromaticityCoordinate, InSettings.WhiteChromaticityCoordinate )
69 Иначе
69   Если (InSettings.ColorSpaceOverride != ETextureColorSpace::TCS_None)
71     Записывает в ColorSpaceOverride значение UE::Color::FColorSpace(static_cast<UE::Color::EColorSpace>(InSettings.ColorSpaceOverride))
73   Иначе
75     Вызывает ColorSpaceOverride.Reset()
```

<a id="sym-1462912"></a>

## FNativeMediaSourceColorSettings::HasColorSpaceOverride

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 79 · function

```
bool FNativeMediaSourceColorSettings::HasColorSpaceOverride() const
```

AST · строки 79–84

```
81 Объявляет — FScopeLock Lock(&ColorSpaceCriticalSection);
83 Возвращает ColorSpaceOverride.IsSet()
```

<a id="sym-1462913"></a>

## FNativeMediaSourceColorSettings::GetColorSpaceOverride

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 86 · function

```
const UE::Color::FColorSpace & FNativeMediaSourceColorSettings::GetColorSpaceOverride(const UE::Color::FColorSpace & InDefaultColorSpace) const
```

Границы Ctags · строки 86–96

```
88 Объявляет — FScopeLock Lock(&ColorSpaceCriticalSection);
90 Если (ColorSpaceOverride.IsSet())
92   Возвращает ColorSpaceOverride.GetValue()
95 Возвращает InDefaultColorSpace
```

<a id="sym-1462914"></a>

## FNativeMediaSourceColorSettings::SetColorSpaceOverride

Source/Runtime/MediaAssets/Private/BaseMediaSourceColorSettings.cpp, строка 98 · function

```
void FNativeMediaSourceColorSettings::SetColorSpaceOverride(const UE::Color::FColorSpace & InColorSpaceOverride)
```

AST · строки 98–103

```
100 Объявляет — FScopeLock Lock(&ColorSpaceCriticalSection);
102 Записывает в ColorSpaceOverride значение InColorSpaceOverride
```

<a id="sym-1462915"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaAssets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1462916"></a>

## FMediaAssetsModule::Exec_Runtime

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 31 · function

```
bool FMediaAssetsModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 31–58

```
33 Если (FParse::Command(&Cmd, TEXT("MEDIA")))
35   Объявляет — FString MovieCmd = FParse::Token(Cmd, 0);
37   Если (MovieCmd.Contains(TEXT("PLAY")))
39     Цикл — for (TObjectIterator<UMediaPlayer> It; It; ++It)
41       Объявляет — UMediaPlayer* MediaPlayer = *It;
42       Вызывает MediaPlayer->Play()
45   Иначе
45     Если (MovieCmd.Contains(TEXT("PAUSE")))
47       Цикл — for (TObjectIterator<UMediaPlayer> It; It; ++It)
49         Объявляет — UMediaPlayer* MediaPlayer = *It;
50         Вызывает MediaPlayer->Pause()
54   Возвращает true
57 Возвращает false
```

<a id="sym-1462917"></a>

## FMediaAssetsModule::RegisterGetPlayerFromObject

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 62 · function

```
int32 FMediaAssetsModule::RegisterGetPlayerFromObject(const FOnGetPlayerFromObject & Delegate)
```

AST · строки 62–67

```
64 Объявляет — int32 Index = GetPlayerFromObjectDelegates.Num();
65 Вызывает GetPlayerFromObjectDelegates.Add(Delegate)
66 Возвращает Index
```

<a id="sym-1462918"></a>

## FMediaAssetsModule::UnregisterGetPlayerFromObject

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 69 · function

```
void FMediaAssetsModule::UnregisterGetPlayerFromObject(int32 DelegateID)
```

AST · строки 69–72

```
71 Вызывает GetPlayerFromObjectDelegates[DelegateID].Unbind()
```

<a id="sym-1462919"></a>

## FMediaAssetsModule::GetPlayerFromObject

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 74 · function

```
UMediaPlayer * FMediaAssetsModule::GetPlayerFromObject(UObject * Object,UObject * & PlayerProxy)
```

AST · строки 74–93

```
76 Объявляет — UMediaPlayer* Player = nullptr;
77 Записывает в PlayerProxy значение nullptr
80 Перебор — for (FOnGetPlayerFromObject& Delegate : GetPlayerFromObjectDelegates)
82   Если (Delegate.IsBound())
84     Записывает в Player значение Delegate.Execute(Object, PlayerProxy)
85     Если (Player != nullptr)
87       Выходит из ближайшего цикла или switch — break;
92 Возвращает Player
```

<a id="sym-1462920"></a>

## FMediaAssetsModule::RegisterCreateMediaSourceRenderer

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 95 · function

```
void FMediaAssetsModule::RegisterCreateMediaSourceRenderer(const FOnCreateMediaSourceRenderer & Delegate)
```

Выполняет присваивание CreateMediaSourceRendererDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в CreateMediaSourceRendererDelegate значение Delegate
```

<a id="sym-1462921"></a>

## FMediaAssetsModule::UnregisterCreateMediaSourceRenderer

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 100 · function

```
void FMediaAssetsModule::UnregisterCreateMediaSourceRenderer()
```

Передаёт управление CreateMediaSourceRendererDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает CreateMediaSourceRendererDelegate.Unbind()
```

<a id="sym-1462922"></a>

## FMediaAssetsModule::RegisterOnMediaStateChangedEvent

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 105 · function

```
FDelegateHandle FMediaAssetsModule::RegisterOnMediaStateChangedEvent(FMediaStateChangedDelegate::FDelegate InStateChangedDelegate)
```

Возвращает результат OnMediaStateChanged.Add с аргументами InStateChangedDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает OnMediaStateChanged.Add(InStateChangedDelegate)
```

<a id="sym-1462923"></a>

## FMediaAssetsModule::UnregisterOnMediaStateChangedEvent

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 110 · function

```
void FMediaAssetsModule::UnregisterOnMediaStateChangedEvent(FDelegateHandle InHandle)
```

Передаёт управление OnMediaStateChanged.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает OnMediaStateChanged.Remove(InHandle)
```

<a id="sym-1462924"></a>

## FMediaAssetsModule::BroadcastOnMediaStateChangedEvent

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 115 · function

```
void FMediaAssetsModule::BroadcastOnMediaStateChangedEvent(const TArray<FString> & InActorsPathNames,uint8 EnumState,bool bRemoteBroadcast=false)
```

Передаёт управление OnMediaStateChanged.Broadcast с аргументами InActorsPathNames, EnumState, bRemoteBroadcast. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает OnMediaStateChanged.Broadcast(InActorsPathNames, EnumState, bRemoteBroadcast)
```

<a id="sym-1462925"></a>

## FMediaAssetsModule::CreateMediaSourceRenderer

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 120 · function

```
UObject * FMediaAssetsModule::CreateMediaSourceRenderer()
```

AST · строки 120–128

```
122 Объявляет — UObject* Renderer = nullptr;
123 Если (CreateMediaSourceRendererDelegate.IsBound())
125   Записывает в Renderer значение CreateMediaSourceRendererDelegate.Execute()
127 Возвращает Renderer
```

<a id="sym-1462926"></a>

## FMediaAssetsModule::StartupModule

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 132 · function

```
void FMediaAssetsModule::StartupModule()
```

AST · строки 132–141

```
135 Объявляет — FMediaSourceSpawnDelegate SpawnDelegate = FMediaSourceSpawnDelegate::CreateStatic(&FMediaAssetsModule::SpawnMediaSourceForString);
137 Перебор — for (const FString& Ext : FileExtensions)
139   Вызывает UMediaSource::RegisterSpawnFromFileExtension(Ext, SpawnDelegate)
```

<a id="sym-1462927"></a>

## FMediaAssetsModule::ShutdownModule

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 143 · function

```
void FMediaAssetsModule::ShutdownModule()
```

AST · строки 143–150

```
146 Перебор — for (const FString& Ext : FileExtensions)
148   Вызывает UMediaSource::UnregisterSpawnFromFileExtension(Ext)
```

<a id="sym-1462928"></a>

## FMediaAssetsModule::SupportsDynamicReloading

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 152 · function

```
bool FMediaAssetsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–155

```
154 Возвращает false
```

<a id="sym-1462929"></a>

## FMediaAssetsModule::SpawnMediaSourceForString

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 164 · function

```
UMediaSource * FMediaAssetsModule::SpawnMediaSourceForString(const FString & MediaPath,UObject * Outer)
```

AST · строки 164–171

```
166 Объявляет — TObjectPtr<UFileMediaSource> MediaSource = NewObject<UFileMediaSource>(Outer, NAME_None, RF_Transactional);
168 Вызывает MediaSource->SetFilePath(MediaPath)
170 Возвращает MediaSource
```

<a id="sym-1462930"></a>

## IMPLEMENT_MODULE

Source/Runtime/MediaAssets/Private/MediaAssetsModule.cpp, строка 192 · prototype

```
IMPLEMENT_MODULE(FMediaAssetsModule,MediaAssets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1462931"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/MediaAssets/Private/MediaAssetsPrivate.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaAssets,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-1462932"></a>

## UE::MediaAssets::IsUNCPath

Source/Runtime/MediaAssets/Private/MediaSourcePathValidation.cpp, строка 24 · function

```
bool UE::MediaAssets::IsUNCPath(FStringView InPath)
```

AST · строки 24–51

```
27 Объявляет — constexpr FStringView FileScheme = TEXTVIEW("file://");
28 Если (InPath.StartsWith(FileScheme, ESearchCase::IgnoreCase))
30   Записывает в InPath значение InPath.RightChop(FileScheme.Len())
34 Если (InPath.StartsWith(TEXTVIEW("//")))
36   Возвращает true
40 Если (InPath.StartsWith(TEXTVIEW("\\\\")))
42   Если (InPath.Len() >= 3 && (InPath[2] == TEXT('?') || InPath[2] == TEXT('.')))
44     Возвращает InPath.StartsWith(TEXTVIEW("\\\\?\\UNC\\"), ESearchCase::IgnoreCase) || InPath.StartsWith(TEXTVIEW("\\\\.\\UNC\\"), ESearchCase::IgnoreCase)
47   Возвращает true
50 Возвращает false
```

<a id="sym-1462933"></a>

## UE::MediaAssets::AreNetworkPathsAllowed

Source/Runtime/MediaAssets/Private/MediaSourcePathValidation.cpp, строка 53 · function

```
bool UE::MediaAssets::AreNetworkPathsAllowed()
```

Возвращает результат CVarAllowNetworkPaths.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает CVarAllowNetworkPaths.GetValueOnAnyThread()
```

<a id="sym-1462934"></a>

## UE::MediaAssets::IsSourcePathAllowed

Source/Runtime/MediaAssets/Private/MediaSourcePathValidation.cpp, строка 58 · function

```
bool UE::MediaAssets::IsSourcePathAllowed(FStringView InPath)
```

AST · строки 58–61

```
60 Возвращает AreNetworkPathsAllowed() || !IsUNCPath(InPath)
```

<a id="sym-1462935"></a>

## UMediaBlueprintFunctionLibrary::EnumerateAudioCaptureDevices

Source/Runtime/MediaAssets/Private/Misc/MediaBlueprintFunctionLibrary.cpp, строка 13 · function

```
void UMediaBlueprintFunctionLibrary::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDevice> & OutDevices,int32 Filter)
```

AST · строки 13–30

```
15 Объявляет — const auto FilterEnum = (EMediaAudioCaptureDeviceFilter)Filter;
17 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
18 Вызывает MediaCaptureSupport::EnumerateAudioCaptureDevices(DeviceInfos)
20 Перебор — for (const auto& DeviceInfo : DeviceInfos)
22   Если (((DeviceInfo.Type == EMediaCaptureDeviceType::Audio) && EnumHasAnyFlags(FilterEnum, EMediaAudioCaptureDeviceFilter::Unknown)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::AudioCard) && EnumHasAnyFlags(FilterEnum, EMediaAudioCaptureDeviceFilter::Card)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::AudioSoftware) && EnumHasAnyFlags(FilterEnum, EMediaAudioCaptureDeviceFilter::Software)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::Microphone) && EnumHasAnyFlags(FilterEnum, EMediaAudioCaptureDeviceFilter::Microphone)))
27     Вызывает OutDevices.Add(FMediaCaptureDevice(DeviceInfo.DisplayName, DeviceInfo.Url))
```

<a id="sym-1462936"></a>

## UMediaBlueprintFunctionLibrary::EnumerateVideoCaptureDevices

Source/Runtime/MediaAssets/Private/Misc/MediaBlueprintFunctionLibrary.cpp, строка 33 · function

```
void UMediaBlueprintFunctionLibrary::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDevice> & OutDevices,int32 Filter)
```

AST · строки 33–53

```
35 Объявляет — const auto FilterEnum = (EMediaVideoCaptureDeviceFilter)Filter;
37 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
38 Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(DeviceInfos)
40 Перебор — for (const auto& DeviceInfo : DeviceInfos)
42   Если (((DeviceInfo.Type == EMediaCaptureDeviceType::DepthSensor) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Webcam)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::Video) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Unknown)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::VideoCard) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Card)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::VideoSoftware) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Software)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::Webcam) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Webcam)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::WebcamFront) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Webcam)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::WebcamRear) && EnumHasAnyFlags(FilterEnum, EMediaVideoCaptureDeviceFilter::Webcam)))
50     Вызывает OutDevices.Add(FMediaCaptureDevice(DeviceInfo.DisplayName, DeviceInfo.Url))
```

<a id="sym-1462937"></a>

## UMediaBlueprintFunctionLibrary::EnumerateWebcamCaptureDevices

Source/Runtime/MediaAssets/Private/Misc/MediaBlueprintFunctionLibrary.cpp, строка 56 · function

```
void UMediaBlueprintFunctionLibrary::EnumerateWebcamCaptureDevices(TArray<FMediaCaptureDevice> & OutDevices,int32 Filter)
```

AST · строки 56–73

```
58 Объявляет — const auto FilterEnum = (EMediaWebcamCaptureDeviceFilter)Filter;
60 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
61 Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(DeviceInfos)
63 Перебор — for (const auto& DeviceInfo : DeviceInfos)
65   Если (((DeviceInfo.Type == EMediaCaptureDeviceType::DepthSensor) && EnumHasAnyFlags(FilterEnum, EMediaWebcamCaptureDeviceFilter::DepthSensor)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::Webcam) && EnumHasAnyFlags(FilterEnum, EMediaWebcamCaptureDeviceFilter::Unknown)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::WebcamFront) && EnumHasAnyFlags(FilterEnum, EMediaWebcamCaptureDeviceFilter::Front)) || ((DeviceInfo.Type == EMediaCaptureDeviceType::WebcamRear) && EnumHasAnyFlags(FilterEnum, EMediaWebcamCaptureDeviceFilter::Rear)))
70     Вызывает OutDevices.Add(FMediaCaptureDevice(DeviceInfo.DisplayName, DeviceInfo.Url))
```

<a id="sym-1462938"></a>

## UE::MediaTexture::Private::CalcMaxNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 66 · function

```
int32 UE::MediaTexture::Private::CalcMaxNumMips(const FIntPoint & InDim)
```

AST · строки 66–78

```
68 Объявляет — const int32 MaxDimension = FMath::Max(InDim.X, InDim.Y);
71 Если (MaxDimension <= 0)
73   Возвращает 1
76 Объявляет — const uint32 NumMips = 1u + FMath::FloorLog2NonZero(static_cast<uint32>(MaxDimension));
77 Возвращает static_cast<int32>(NumMips)
```

<a id="sym-1462939"></a>

## UE::MediaTexture::Private::ClampNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 80 · function

```
uint8 UE::MediaTexture::Private::ClampNumMips(uint8 InNumMips,const FIntPoint & InDim)
```

AST · строки 80–89

```
82 Если (InNumMips > 1u)
84   Объявляет — const uint8 MaxNumMips = static_cast<uint8>(FMath::Min(GMaxTextureMipCount, CalcMaxNumMips(InDim)));
85   Записывает в InNumMips значение FMath::Min(InNumMips, MaxNumMips)
88 Возвращает InNumMips
```

<a id="sym-1462940"></a>

## UE::MediaTexture::Private::CalcGeneratedNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 91 · function

```
uint8 UE::MediaTexture::Private::CalcGeneratedNumMips(const IMediaTextureSample & InSample,bool bInEnableGenMips)
```

AST · строки 91–99

```
93 Если (bInEnableGenMips && !MediaTextureSampleFormat::IsBlockCompressedFormat(InSample.GetFormat()))
95   Возвращает ClampNumMips(static_cast<uint8>(GMaxTextureMipCount), InSample.GetDim())
98 Возвращает 1u
```

<a id="sym-1462941"></a>

## UE::MediaTexture::Private::CalcTextureNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 101 · function

```
uint8 UE::MediaTexture::Private::CalcTextureNumMips(const IMediaTextureSample & InSample,bool bInEnableGenMips)
```

AST · строки 101–106

```
103 Объявляет — const uint8 SampleNumMips = InSample.GetNumMips();
105 Возвращает SampleNumMips > 1u ? SampleNumMips : CalcGeneratedNumMips(InSample, bInEnableGenMips)
```

<a id="sym-1462942"></a>

## TGPUsyncedDataDeleter::Create

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 114 · function

```
TSharedRef<TGPUsyncedDataDeleter<ObjectRefType>,ESPMode::ThreadSafe> TGPUsyncedDataDeleter::Create()
```

AST · строки 114–119

```
116 Объявляет — auto Ret = MakeShared<TGPUsyncedDataDeleter<ObjectRefType>, ESPMode::ThreadSafe>();
117 Записывает в Ret->WeakThis значение Ret
118 Возвращает Ret
```

<a id="sym-1462943"></a>

## TGPUsyncedDataDeleter::~TGPUsyncedDataDeleter

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 121 · function

```
TGPUsyncedDataDeleter::~TGPUsyncedDataDeleter()
```

AST · строки 121–136

```
124 Если (!Update())
127   Завершает вызов без значения
131 Объявляет — IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>(TEXT("MediaModule"));
132 Если (MediaModule)
134   Вызывает MediaModule->GetClock().AddSink(StaticCastSharedRef<IMediaClockSink, TGPUsyncedDataDeleter<ObjectRefType>, ESPMode::ThreadSafe>(WeakThis.Pin().ToSharedRef()))
```

<a id="sym-1462944"></a>

## TGPUsyncedDataDeleter::Retire

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 138 · function

```
void TGPUsyncedDataDeleter::Retire(FRHICommandListImmediate & RHICmdList,const ObjectRefType & Object)
```

AST · строки 138–152

```
141 Объявляет — FRetiringObjectInfo Info;
142 Записывает в Info.Object значение Object
143 Записывает в Info.GPUFence значение RHICreateGPUFence(TEXT("MediaTextureResourceReuseFence"))
144 Записывает в Info.RetireTime значение FPlatformTime::Seconds()
147 Вызывает RHICmdList.WriteGPUFence(Info.GPUFence)
150 Объявляет — FScopeLock Lock(&CS);
151 Вызывает Objects.Push(Info)
```

<a id="sym-1462945"></a>

## TGPUsyncedDataDeleter::Update

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 154 · function

```
bool TGPUsyncedDataDeleter::Update()
```

AST · строки 154–175

```
156 Объявляет — FScopeLock Lock(&CS);
159 Объявляет — int32 Idx = 0;
160 Цикл — for (; Idx < Objects.Num(); ++Idx)
163   Если (Objects[Idx].GPUFence.IsValid() && !Objects[Idx].GPUFence->Poll())
166     Выходит из ближайшего цикла или switch — break;
170 Если (Idx != 0)
172   Вызывает Objects.RemoveAt(0, Idx)
174 Возвращает Objects.Num() != 0
```

<a id="sym-1462946"></a>

## TGPUsyncedDataDeleter::TickInput

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 178 · function

```
void TGPUsyncedDataDeleter::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 178–190

```
181 Если (!Update())
184   Объявляет — IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>(TEXT("MediaModule"));
185   Если (MediaModule)
187     Вызывает MediaModule->GetClock().RemoveSink(StaticCastSharedRef<IMediaClockSink, TGPUsyncedDataDeleter<ObjectRefType>, ESPMode::ThreadSafe>(WeakThis.Pin().ToSharedRef()))
```

<a id="sym-1462947"></a>

## FPriorSamples::Create

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 208 · function

```
TSharedRef<FPriorSamples,ESPMode::ThreadSafe> FPriorSamples::Create()
```

AST · строки 208–211

```
210 Возвращает StaticCastSharedRef<FPriorSamples, BaseType, ESPMode::ThreadSafe>(BaseType::Create())
```

<a id="sym-1462948"></a>

## MediaTextureResourceHelpers::GetPixelFormat

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 225 · function

```
EPixelFormat MediaTextureResourceHelpers::GetPixelFormat(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 225–297

```
227 Выбор ветви — switch (Sample->GetFormat())
229   Ветка EMediaTextureSampleFormat::CharAYUV
230   Ветка EMediaTextureSampleFormat::CharBGRA
231   Ветка EMediaTextureSampleFormat::CharBMP
232   Ветка EMediaTextureSampleFormat::CharUYVY
233   Ветка EMediaTextureSampleFormat::CharYUY2
234   Ветка EMediaTextureSampleFormat::Char2VUY
235   Ветка EMediaTextureSampleFormat::CharYVYU
236     Возвращает PF_B8G8R8A8
238   Ветка EMediaTextureSampleFormat::CharRGBA
239     Возвращает PF_R8G8B8A8
241   Ветка EMediaTextureSampleFormat::CharNV12
242   Ветка EMediaTextureSampleFormat::CharNV21
243     Возвращает PF_G8
245   Ветка EMediaTextureSampleFormat::FloatRGB
246     Возвращает PF_FloatRGB
248   Ветка EMediaTextureSampleFormat::FloatRGBA
249     Возвращает PF_FloatRGBA
251   Ветка EMediaTextureSampleFormat::CharBGR10A2
252     Возвращает PF_A2B10G10R10
254   Ветка EMediaTextureSampleFormat::ABGR16
255     Возвращает PF_A16B16G16R16
257   Ветка EMediaTextureSampleFormat::RGBA16
258     Возвращает PF_R16G16B16A16_UNORM
260   Ветка EMediaTextureSampleFormat::ARGB16_BIG
261     Возвращает PF_R16G16B16A16_UINT
263   Ветка EMediaTextureSampleFormat::YUVv210
264     Возвращает PF_A2B10G10R10
266   Ветка EMediaTextureSampleFormat::YUVv216
267   Ветка EMediaTextureSampleFormat::ShortYUY2
268     Возвращает PF_A16B16G16R16
270   Ветка EMediaTextureSampleFormat::Y416
271     Возвращает PF_A16B16G16R16
273   Ветка EMediaTextureSampleFormat::R4FL
274     Возвращает PF_A32B32G32R32F
276   Ветка EMediaTextureSampleFormat::P010
277     Возвращает PF_G16
279   Ветка EMediaTextureSampleFormat::P010_RGB1010102
280     Возвращает PF_A2B10G10R10
282   Ветка EMediaTextureSampleFormat::DXT1
283     Возвращает PF_DXT1
285   Ветка EMediaTextureSampleFormat::DXT5
286     Возвращает PF_DXT5
288   Ветка EMediaTextureSampleFormat::BC4
289     Возвращает PF_BC4
291   Ветка EMediaTextureSampleFormat::YCoCg_DXT5
292     Возвращает PF_DXT5
294   Ветка default
295     Возвращает PF_Unknown
```

<a id="sym-1462949"></a>

## MediaTextureResourceHelpers::GetConvertedPixelFormat

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 299 · function

```
EPixelFormat MediaTextureResourceHelpers::GetConvertedPixelFormat(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 299–345

```
301 Выбор ветви — switch (Sample->GetFormat())
303   Ветка EMediaTextureSampleFormat::CharBGR10A2
304   Ветка EMediaTextureSampleFormat::YUVv210
306     Если (Sample->GetEncodingType() != UE::Color::EEncoding::Linear)
308       Возвращает PF_FloatRGB
310     Возвращает PF_A2B10G10R10
313   Ветка EMediaTextureSampleFormat::FloatRGB
314   Ветка EMediaTextureSampleFormat::P010
315   Ветка EMediaTextureSampleFormat::YUVv216
316   Ветка EMediaTextureSampleFormat::ShortYUY2
317     Возвращает PF_FloatRGB
319   Ветка EMediaTextureSampleFormat::Y416
320   Ветка EMediaTextureSampleFormat::R4FL
321   Ветка EMediaTextureSampleFormat::FloatRGBA
322   Ветка EMediaTextureSampleFormat::P010_RGB1010102
323     Возвращает PF_FloatRGBA
325   Ветка EMediaTextureSampleFormat::BC4
326     Возвращает PF_A8
328   Ветка EMediaTextureSampleFormat::RGBA16
329     Возвращает PF_R16G16B16A16_UNORM
331   Ветка EMediaTextureSampleFormat::ABGR16
332   Ветка EMediaTextureSampleFormat::ARGB16_BIG
333     Возвращает PF_A16B16G16R16
336   Ветка default
338     Если (Sample->GetEncodingType() != UE::Color::EEncoding::Linear && Sample->GetEncodingType() != UE::Color::EEncoding::sRGB)
340       Возвращает PF_FloatRGB
342     Возвращает PF_B8G8R8A8
```

<a id="sym-1462950"></a>

## MediaTextureResourceHelpers::CalcSampleStrideForMipLevel

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 351 · function

```
uint32 MediaTextureResourceHelpers::CalcSampleStrideForMipLevel(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & InSample,uint8 InMipLevel)
```

AST · строки 351–363

```
353 Объявляет — const uint32 MipStride = InSample->GetStride() >> InMipLevel;
354 Если (MipStride > 0)
356   Возвращает MipStride
360 Объявляет — const EPixelFormat PixelFormat = GetPixelFormat(InSample);
361 Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[PixelFormat];
362 Возвращает PixelFormatInfo.GetBlockCountForWidth(1) * PixelFormatInfo.BlockBytes
```

<a id="sym-1462951"></a>

## MediaTextureResourceHelpers::UpdateTextureFromSample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 368 · function

```
void MediaTextureResourceHelpers::UpdateTextureFromSample(FRHICommandListImmediate & InRhiCmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & InSample,uint8 InNumMips,const TRefCountPtr<FRHITexture> & InDestTexture)
```

AST · строки 368–397

```
374 Объявляет — const uint8* Data = (const uint8*)InSample->GetBuffer();
375 Вызывает check(Data)
376 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[GetPixelFormat(InSample)];
377 Объявляет — const FIntPoint SampleDim = InSample->GetDim();
379 Цикл — for (uint8 MipLevel = 0; MipLevel < InNumMips; ++MipLevel)
381   Объявляет — const uint32 Width = FMath::Max(1, SampleDim.X >> MipLevel);
382   Объявляет — const uint32 Height = FMath::Max(1, SampleDim.Y >> MipLevel);
383   Объявляет — const uint32 Stride = CalcSampleStrideForMipLevel(InSample, MipLevel);
386   Если (!ensure(Stride != 0))
388     Выходит из ближайшего цикла или switch — break;
391   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, Width, Height);
392   Вызывает InRhiCmdList.UpdateTexture2D(InDestTexture, MipLevel, Region, Stride, Data)
394   Объявляет — const uint32 HeightUnit = (Height + FormatInfo.BlockSizeY - 1) / FormatInfo.BlockSizeY;
395   Обновляет Data операцией += с Stride * HeightUnit
```

<a id="sym-1462952"></a>

## MediaTextureResourceHelpers::RequiresSrgbTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 399 · function

```
bool MediaTextureResourceHelpers::RequiresSrgbTexture(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

Возвращает результат Sample->IsOutputSrgb без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает Sample->IsOutputSrgb()
```

<a id="sym-1462953"></a>

## MediaTextureResourceHelpers::RequiresUAVTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 404 · function

```
bool MediaTextureResourceHelpers::RequiresUAVTexture(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,uint8 NumMips)
```

AST · строки 404–419

```
408 Объявляет — const IMediaTextureSampleConverter* Converter = Sample->GetMediaTextureSampleConverter();
410 Объявляет — bool bNeedsUAV = (Converter && ((Converter->GetConverterInfoFlags() & IMediaTextureSampleConverter::ConverterInfoFlags_NeedUAVOutputTexture) != 0));
412 Если (NumMips > 1)
414   Объявляет — EPixelFormat Format = MediaTextureResourceHelpers::GetConvertedPixelFormat(Sample);
415   Обновляет bNeedsUAV операцией |= с FGenerateMips::WillFormatSupportCompute(Format)
418 Возвращает bNeedsUAV
```

<a id="sym-1462954"></a>

## MediaTextureResourceHelpers::RequiresSrgbInputTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 422 · function

```
bool MediaTextureResourceHelpers::RequiresSrgbInputTexture(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 422–439

```
424 Если (!Sample->IsOutputSrgb())
426   Возвращает false
433 Объявляет — EMediaTextureSampleFormat Fmt = Sample->GetFormat();
434 Возвращает Fmt == EMediaTextureSampleFormat::CharBGRA || Fmt == EMediaTextureSampleFormat::CharRGBA || Fmt == EMediaTextureSampleFormat::CharBMP || Fmt == EMediaTextureSampleFormat::DXT1 || Fmt == EMediaTextureSampleFormat::DXT5
```

<a id="sym-1462955"></a>

## FMediaTextureResource::FMediaTextureResource

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 446 · function

```
FMediaTextureResource::FMediaTextureResource(UMediaTexture & InOwner,FIntPoint & InOwnerDim,SIZE_T & InOwnerSize,FLinearColor InClearColor,FGuid InTextureGuid,bool InEnableGenMips,uint8 InNumMips,UE::Color::EColorSpace OverrideColorSpaceType)
```

AST с фрагментами · строки 446–470

```
447 Инициализирует — : Cleared(false) , CurrentClearColor(InClearColor) , InitialTextureGuid(InTextureGuid) , Owner(InOwner) , OwnerDim(InOwnerDim) , OwnerSize(InOwnerSize) , bEnableGenMips(InEnableGenMips) , CurrentNumMips(InEnableGenMips ? InNumMips : 1) , CurrentSamplerFilter(ESamplerFilter_Num) , CurrentMipMapBias(-1) , PriorSamples(FPriorSamples::Create())
459 Фрагмент с неоднозначным синтаксисом — bUsesImageExternal =
460 Ветка препроцессора — #if PLATFORM_ANDROID
461   Операция — !FAndroidMisc::ShouldUseVulkan() && #endif !Owner.NewStyleOutput && GSupportsImageExternal
465   Если (OverrideColorSpaceType != UE::Color::EColorSpace::None)
467     Вызывает OverrideColorSpace.Reset(new UE::Color::FColorSpace(OverrideColorSpaceType))
468     Вызывает check(OverrideColorSpace.IsValid())
```

<a id="sym-1462956"></a>

## FMediaTextureResource::FlushPendingData

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 473 · function

```
void FMediaTextureResource::FlushPendingData()
```

AST · строки 473–477

```
475 Объявляет — FScopeLock Lock(&PriorSamplesCS);
476 Записывает в PriorSamples значение FPriorSamples::Create()
```

<a id="sym-1462957"></a>

## FMediaTextureResource::Render

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 482 · function

```
void FMediaTextureResource::Render(const FRenderParams & Params)
```

AST · строки 482–805

```
484 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
485 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaTextureResource, "MediaTextureResource")
487 Вызывает LLM_SCOPE(ELLMTag::MediaStreaming)
488 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaAssets_MediaTextureResourceRender)
489 Вызывает CSV_SCOPED_TIMING_STAT(MediaStreaming, FMediaTextureResource_Render)
491 Объявляет — TSharedPtr<FPriorSamples, ESPMode::ThreadSafe> LocalPriorSamples;
493 Объявляет — FScopeLock Lock(&PriorSamplesCS);
494 Записывает в LocalPriorSamples значение PriorSamples
497 Вызывает LocalPriorSamples->Update()
499 Объявляет — FLinearColor Rotation(1, 0, 0, 1);
500 Объявляет — FLinearColor Offset(0, 0, 0, 0);
502 Объявляет — TSharedPtr<FMediaTextureSampleSource, ESPMode::ThreadSafe> SampleSource = Params.SampleSource.Pin();
505 Если (SampleSource.IsValid() || Params.TextureSample.IsValid())
507   Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
508   Объявляет — bool UseSample;
511   Если (SampleSource.IsValid())
514     Записывает в UseSample значение false
517     Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> TestSample;
518     Цикл с условием — while (SampleSource->Peek(TestSample) && TestSample.IsValid())
520       Объявляет — const FMediaTimeStamp& StartTime = TestSample->GetTime();
521       Объявляет — const FMediaTimeStamp EndTime = StartTime + TestSample->GetDuration();
523       Если ((Params.Rate >= 0.0f) && (Params.Time < StartTime))
525         Выходит из ближайшего цикла или switch — break;
528       Если ((Params.Rate <= 0.0f) && (Params.Time >= EndTime))
530         Выходит из ближайшего цикла или switch — break;
533       Ветка препроцессора — #if UE_MEDIAUTILS_DEVELOPMENT_DELEGATE
534         Если (UseSample && Sample.IsValid())
536           Вызывает FMediaDelegates::OnSampleDiscarded_RenderThread.Broadcast(&Owner, Sample)
539       Записывает в UseSample значение SampleSource->Dequeue(Sample)
542   Иначе
546     Записывает в Sample значение Params.TextureSample
547     Записывает в UseSample значение Sample.IsValid()
550   Ветка препроцессора — #if UE_MEDIAUTILS_DEVELOPMENT_DELEGATE
551     Вызывает FMediaDelegates::OnPreSampleRender_RenderThread.Broadcast(&Owner, UseSample, Sample)
557   Если (UseSample && !(bUsesImageExternal && !bEnableGenMips))
563     Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
565       Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(GMediaCaptureTexture > 0, &RHICmdList, TEXT("FMediaTextureResource::Render"));
566       Записывает в GMediaCaptureTexture значение 0
569     Объявляет — const uint8 TargetNumMips = UE::MediaTexture::Private::CalcGeneratedNumMips(*Sample, bEnableGenMips);
571     Объявляет — bool ConvertOrCopyNeeded = false;
573     Если (Sample->GetOutputDim().GetMin() <= 0)
578       Вызывает ClearTexture(RHICmdList, FLinearColor::Red, false)
580     Иначе
580       Если (IMediaTextureSampleConverter *Converter = Sample->GetMediaTextureSampleConverter())
586         Объявляет — const uint8 SampleNumMips = Sample->GetNumMips();
588         Объявляет — IMediaTextureSampleConverter::FConversionHints Hints;
589         Записывает в Hints.NumMips значение (SampleNumMips > 1) ? SampleNumMips : TargetNumMips
591         Объявляет — const bool bNeedsUAVTexture = MediaTextureResourceHelpers::RequiresUAVTexture(Sample, Hints.NumMips);
594         Если ((Converter->GetConverterInfoFlags() & IMediaTextureSampleConverter::ConverterInfoFlags_WillCreateOutputTexture) == 0)
597           Если (Converter->GetConverterInfoFlags() & IMediaTextureSampleConverter::ConverterInfoFlags_PreprocessOnly)
600             Объявляет — FTextureRHIRef DummyTexture;
601             Если (Converter->Convert(RHICmdList, DummyTexture, Hints))
604               Записывает в ConvertOrCopyNeeded значение true
607           Иначе
611             Вызывает CreateIntermediateRenderTarget(RHICmdList, Sample->GetOutputDim(), MediaTextureResourceHelpers::GetConvertedPixelFormat(Sample), MediaTextureResourceHelpers::RequiresSrgbTexture(Sample), Params.ClearColor, Hints.NumMips, bNeedsUAVTexture, Sample->GetIntermediateTargetCreateFlagsHint())
612             Вызывает Converter->Convert(RHICmdList, RenderTargetTextureRHI, Hints)
615         Иначе
618           Объявляет — FTextureRHIRef OutTexture;
619           Если (Converter->Convert(RHICmdList, OutTexture, Hints))
622             Если (RequiresConversion(OutTexture, Sample->GetOutputDim(), TargetNumMips))
624               Вызывает CreateIntermediateRenderTarget(RHICmdList, Sample->GetOutputDim(), MediaTextureResourceHelpers::GetConvertedPixelFormat(Sample), MediaTextureResourceHelpers::RequiresSrgbTexture(Sample), Params.ClearColor, Hints.NumMips, bNeedsUAVTexture, Sample->GetIntermediateTargetCreateFlagsHint())
625               Вызывает ConvertTextureToOutput(RHICmdList, OutTexture.GetReference(), Sample)
627             Иначе
629               Вызывает UpdateTextureReference(RHICmdList, OutTexture)
630               Если (Converter->GetConverterInfoFlags() & IMediaTextureSampleConverter::ConverterInfoFlags_PreprocessOnly)
633                 Записывает в ConvertOrCopyNeeded значение true
639         Записывает в Cleared значение false
641       Иначе
646         Если (!Sample->IsExternalImage() && Sample->GetTexture() == nullptr && Sample->GetBuffer() == nullptr)
648           Записывает в UseSample значение false
650         Иначе
652           Записывает в ConvertOrCopyNeeded значение true
656     Если (UseSample)
658       Если (ConvertOrCopyNeeded)
660         Если (RequiresConversion(Sample, TargetNumMips))
665           Вызывает ConvertSample(RHICmdList, Sample, Params.ClearColor, TargetNumMips)
667         Иначе
672           Вызывает CopySample(RHICmdList, Sample, Params.ClearColor, TargetNumMips, Params.CurrentGuid)
676       Если (IMediaTextureSampleColorConverter* Converter = Sample->GetMediaTextureSampleColorConverter())
678         Объявляет — FTextureRHIRef TextureRef = IntermediateTarget ? IntermediateTarget : RenderTargetTextureRHI;
680         Если (bRecreateOutputTarget && TextureRef)
682           Объявляет — const static FLazyName ClassName(TEXT("FMediaTextureResource"));
684           Объявляет — const FRHITextureDesc& IntermediateTextureDesc = TextureRef->GetDesc();
686           Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("MediaTextureColorConversionOutput"), IntermediateTextureDesc.GetSize().X, IntermediateTextureDesc.GetSize().Y, IntermediateTextureDesc.Format) .SetNumMips(IntermediateTextureDesc.NumMips) .SetClearValue(IntermediateTextureDesc.ClearValue) .SetClassName(ClassName) .SetOwnerName(GetOwnerName()) .SetFlags(IntermediateTextureDesc.Flags);
697           Записывает в OutputTarget значение RHICmdList.CreateTexture(Desc)
698           Вызывает OutputTarget->SetName(TEXT("MediaTextureColorConversionOutput"))
699           Вызывает OutputTarget->SetOwnerName(GetOwnerName())
701           Записывает в bRecreateOutputTarget значение false
704         Вызывает Converter->ApplyColorConversion(RHICmdList, TextureRef, OutputTarget)
706         Если (RenderTargetTextureRHI != OutputTarget)
708           Вызывает UpdateTextureReference(RHICmdList, OutputTarget)
711       Иначе
711         Если (IntermediateTarget)
713           Записывает в OutputTarget значение IntermediateTarget
716       Записывает в Rotation значение Sample->GetScaleRotation()
717       Записывает в Offset значение Sample->GetOffset()
719       Если (CurrentSample)
722         Вызывает LocalPriorSamples->Retire(RHICmdList, CurrentSample)
723         Записывает в CurrentSample значение nullptr
727       Если (OutputTarget == RenderTargetTextureRHI)
730         Вызывает LocalPriorSamples->Retire(RHICmdList, Sample)
732       Иначе
735         Записывает в CurrentSample значение Sample
739       Если (CurrentNumMips > 1 && !Cleared && Sample->GetNumMips() == 1 && !IsBlockCompressedFormat(OutputTarget->GetFormat()))
741         Вызывает check(OutputTarget)
743         Вызывает CacheRenderTarget(OutputTarget, TEXT("MipGeneration"), MipGenerationCache)
745         Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
746         Объявляет — FRDGTextureRef MipOutputTexture = GraphBuilder.RegisterExternalTexture(MipGenerationCache);
747         Вызывает FGenerateMips::Execute(GraphBuilder, GetFeatureLevel(), MipOutputTexture, FGenerateMipsParams{ SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp })
748         Вызывает GraphBuilder.Execute()
751       Вызывает SET_FLOAT_STAT(STAT_MediaUtils_TextureSampleTime, Sample->GetTime().Time.GetTotalMilliseconds())
754       Вызывает FMediaDelegates::OnSampleRendered_RenderThread.Broadcast(this, Sample)
758 Иначе
758   Если (Params.CanClear)
765     Если (!Cleared || (Params.ClearColor != CurrentClearColor))
768       Вызывает ClearTexture(RHICmdList, Params.ClearColor, false)
770       Если (CurrentSample)
773         Вызывает LocalPriorSamples->Retire(RHICmdList, CurrentSample)
774         Записывает в CurrentSample значение nullptr
783 Вызывает CacheNextAvailableSampleTime(SampleSource)
787 Если (!Owner.NewStyleOutput && !bUsesImageExternal)
789   Вызывает SetupSampler()
791   Если (Params.CurrentGuid.IsValid())
793     Объявляет — FTextureRHIRef VideoTexture = (FTextureRHIRef)Owner.TextureReference.TextureReferenceRHI;
794     Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(Params.CurrentGuid, VideoTexture, SamplerStateRHI, Rotation, Offset)
797   Если (Params.PreviousGuid.IsValid() && (Params.PreviousGuid != Params.CurrentGuid))
799     Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(Params.PreviousGuid)
804 Вызывает Owner.SetRenderedExternalTextureGuid(Params.CurrentGuid)
```

<a id="sym-1462958"></a>

## FMediaTextureResource::GetSizeXY

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 811 · function

```
FIntPoint FMediaTextureResource::GetSizeXY() const
```

AST · строки 811–814

```
813 Возвращает FIntPoint(Owner.GetWidth(), Owner.GetHeight())
```

<a id="sym-1462959"></a>

## FMediaTextureResource::GetFriendlyName

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 820 · function

```
FString FMediaTextureResource::GetFriendlyName() const
```

Возвращает результат Owner.GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–823

```
822 Возвращает Owner.GetPathName()
```

<a id="sym-1462960"></a>

## FMediaTextureResource::GetSizeX

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 826 · function

```
uint32 FMediaTextureResource::GetSizeX() const
```

Возвращает результат Owner.GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает Owner.GetWidth()
```

<a id="sym-1462961"></a>

## FMediaTextureResource::GetSizeY

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 832 · function

```
uint32 FMediaTextureResource::GetSizeY() const
```

Возвращает результат Owner.GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает Owner.GetHeight()
```

<a id="sym-1462962"></a>

## FMediaTextureResource::SetupSampler

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 838 · function

```
void FMediaTextureResource::SetupSampler()
```

AST · строки 838–859

```
840 Объявляет — ESamplerFilter OwnerFilter = (CurrentNumMips > 1 || Owner.NewStyleOutput) ? (ESamplerFilter)UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetSamplerFilter(&Owner) : SF_Bilinear;
841 Объявляет — float OwnerMipMapBias = Owner.GetMipMapBias();
843 Если (CurrentSamplerFilter != OwnerFilter || !FMath::IsNearlyEqual(CurrentMipMapBias, OwnerMipMapBias))
845   Записывает в CurrentSamplerFilter значение OwnerFilter
846   Записывает в CurrentMipMapBias значение OwnerMipMapBias
849   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer( CurrentSamplerFilter, (Owner.AddressX == TA_Wrap) ? AM_Wrap : ((Owner.AddressX == TA_Clamp) ? AM_Clamp : AM_Mirror), (Owner.AddressY == TA_Wrap) ? AM_Wrap : ((Owner.AddressY == TA_Clamp) ? AM_Clamp : AM_Mirror), AM_Wrap, CurrentMipMapBias );
857   Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1462963"></a>

## FMediaTextureResource::InitRHI

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 862 · function

```
void FMediaTextureResource::InitRHI(FRHICommandListBase & RHICmdListBase)
```

AST · строки 862–884

```
864 Объявляет — FRHICommandListImmediate& RHICmdList = RHICmdListBase.GetAsImmediate();
866 Вызывает SetupSampler()
871 Вызывает ClearTexture(RHICmdList, CurrentClearColor, Owner.SRGB)
874 Вызывает check(TextureRHI.IsValid())
875 Вызывает check(RenderTargetTextureRHI.IsValid())
876 Вызывает check(IntermediateTarget.IsValid())
879 Если (!bUsesImageExternal)
881   Объявляет — FTextureRHIRef VideoTexture = (FTextureRHIRef)Owner.TextureReference.TextureReferenceRHI;
882   Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(InitialTextureGuid, VideoTexture, SamplerStateRHI)
```

<a id="sym-1462964"></a>

## FMediaTextureResource::ReleaseRHI

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 887 · function

```
void FMediaTextureResource::ReleaseRHI()
```

AST · строки 887–905

```
889 Если (RenderTargetTextureRHI.IsValid())
891   Вызывает FMediaDelegates::OnMediaTextureResourceReleased_RenderThread.Broadcast(RenderTargetTextureRHI.GetReference())
894 Записывает в Cleared значение false
896 Вызывает MipGenerationCache.SafeRelease()
898 Вызывает InputTarget.SafeRelease()
899 Вызывает IntermediateTarget.SafeRelease()
900 Вызывает OutputTarget.SafeRelease()
901 Вызывает RenderTargetTextureRHI.SafeRelease()
902 Вызывает TextureRHI.SafeRelease()
904 Вызывает UpdateTextureReference(FRHICommandListImmediate::Get(), nullptr)
```

<a id="sym-1462965"></a>

## FMediaTextureResource::SetJustInTimeRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 911 · function

```
void FMediaTextureResource::SetJustInTimeRenderParams(const FRenderParams & InJustInTimeRenderParams)
```

AST · строки 911–917

```
913 Вызывает check(IsInRenderingThread())
915 Записывает в JustInTimeRenderParams значение MakeUnique<FRenderParams>()
916 Записывает в *JustInTimeRenderParams значение InJustInTimeRenderParams
```

<a id="sym-1462966"></a>

## FMediaTextureResource::ResetJustInTimeRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 919 · function

```
void FMediaTextureResource::ResetJustInTimeRenderParams()
```

AST · строки 919–924

```
921 Вызывает check(IsInRenderingThread())
923 Вызывает JustInTimeRenderParams.Reset()
```

<a id="sym-1462967"></a>

## FMediaTextureResource::JustInTimeRender

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 926 · function

```
void FMediaTextureResource::JustInTimeRender()
```

AST · строки 926–935

```
928 Вызывает check(IsInRenderingThread())
930 Если (JustInTimeRenderParams.IsValid())
932   Вызывает Render(*JustInTimeRenderParams)
933   Вызывает JustInTimeRenderParams.Reset()
```

<a id="sym-1462968"></a>

## FMediaTextureResource::ClearTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 938 · function

```
void FMediaTextureResource::ClearTexture(FRHICommandListImmediate & RHICmdList,const FLinearColor & ClearColor,bool SrgbOutput)
```

AST · строки 938–958

```
941 Объявляет — constexpr uint8 NumMips = 1;
942 Объявляет — constexpr bool bNeedsUAVTexture = false;
943 Вызывает CreateIntermediateRenderTarget(RHICmdList, FIntPoint(2, 2), PF_B8G8R8A8, SrgbOutput, ClearColor, NumMips, bNeedsUAVTexture)
947 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaTextureResource, "FMediaTextureResource_ClearTexture")
949 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV))
951 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::Clear_Store);
952 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearTexture"))
953 Вызывает RHICmdList.EndRenderPass()
954 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
957 Записывает в Cleared значение true
```

<a id="sym-1462969"></a>

## FMediaTextureResource::RequiresConversion

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 961 · function

```
bool FMediaTextureResource::RequiresConversion(const FTextureRHIRef & SampleTexture,const FIntPoint & OutputDim,uint8 InTargetNumMips) const
```

AST · строки 961–992

```
963 Если (Owner.NewStyleOutput)
971   Если (SampleTexture->GetNumMips() == 1 && InTargetNumMips != 1)
973     Возвращает true
977 Если (SampleTexture->GetSizeXY() != OutputDim)
979   Возвращает true
985 Объявляет — const EPixelFormat Format = SampleTexture->GetFormat();
987 Возвращает ((Format != PF_B8G8R8A8) && (Format != PF_R8G8B8A8) && (Format != PF_FloatRGB) && (Format != PF_A16B16G16R16) && (Format != PF_FloatRGBA))
```

<a id="sym-1462970"></a>

## FMediaTextureResource::RequiresConversion

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 995 · function

```
bool FMediaTextureResource::RequiresConversion(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,uint8 InTargetNumMips) const
```

AST · строки 995–1084

```
997 Если (Owner.NewStyleOutput)
1003   Объявляет — FRHITexture *Texture = Sample->GetTexture();
1007   Если (Texture && Texture->GetNumMips() == 1 && InTargetNumMips != 1)
1009     Возвращает true
1021 Если (Sample->GetDim() != Sample->GetOutputDim())
1023   Возвращает true
1027 Объявляет — const UE::Color::FColorSpace& DestinationCS = OverrideColorSpace.IsValid() ? *OverrideColorSpace : UE::Color::FColorSpace::GetWorking();
1028 Если (Sample->ShouldApplyColorConversion())
1031   Если (!Sample->GetSourceColorSpace().Equals(DestinationCS))
1033     Возвращает true
1039   Объявляет — const float NormalizationFactor = Sample->GetHDRNitsNormalizationFactor();
1040   Если (!FMath::IsNearlyEqual(NormalizationFactor, 1.0f))
1042     Возвращает true
1047 Объявляет — UE::Color::EEncoding ColorEncoding = Sample->GetEncodingType();
1048 Объявляет — EMediaTextureSampleFormat Format = Sample->GetFormat();
1050 Объявляет — bool b8BitRGBA = (Format == EMediaTextureSampleFormat::CharBGRA || Format == EMediaTextureSampleFormat::CharRGBA || Format == EMediaTextureSampleFormat::DXT1 || Format == EMediaTextureSampleFormat::DXT5);
1055 Если (b8BitRGBA)
1058   Если (ColorEncoding == UE::Color::EEncoding::sRGB)
1061     Объявляет — auto Texture = Sample->GetTexture();
1062     Если (Texture == nullptr || ((uint32)Texture->GetFlags() & (uint32)TexCreate_SRGB))
1064       Возвращает false
1069 Объявляет — bool bRGBA = b8BitRGBA || Format == EMediaTextureSampleFormat::FloatRGB || Format == EMediaTextureSampleFormat::FloatRGBA || Format == EMediaTextureSampleFormat::ABGR16 || Format == EMediaTextureSampleFormat::RGBA16 || Format == EMediaTextureSampleFormat::CharBGR10A2;
1077 Если ((bRGBA && ColorEncoding == UE::Color::EEncoding::Linear ) || !Sample->ShouldApplyColorConversion())
1079   Возвращает false
1083 Возвращает true
```

<a id="sym-1462971"></a>

## FMediaTextureResource::ConvertSample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1088 · function

```
void FMediaTextureResource::ConvertSample(FRHICommandListImmediate & RHICmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,const FLinearColor & ClearColor,uint8 InTargetNumMips)
```

AST · строки 1088–1149

```
1090 Объявляет — const EPixelFormat InputPixelFormat = MediaTextureResourceHelpers::GetPixelFormat(Sample);
1092 Объявляет — const uint8 SampleNumMips = Sample->GetNumMips();
1095 Объявляет — FRHITexture* InputTexture = nullptr;
1101 Объявляет — FRHITexture* SampleTexture = Sample->GetTexture();
1103 Если (SampleTexture)
1107   Записывает в InputTexture значение SampleTexture
1108   Вызывает UpdateResourceSize()
1109   Записывает в InputTarget значение nullptr
1111 Иначе
1115   Объявляет — const bool SrgbTexture = MediaTextureResourceHelpers::RequiresSrgbInputTexture(Sample);
1116   Объявляет — const ETextureCreateFlags InputCreateFlags = SrgbTexture ? TexCreate_SRGB : TexCreate_None;
1117   Объявляет — const FIntPoint SampleDim = Sample->GetDim();
1120   Объявляет — const bool bInputSrgbMismatch = InputTarget.IsValid() && (EnumHasAnyFlags(InputTarget->GetFlags(), TexCreate_SRGB) != SrgbTexture);
1123   Если (!InputTarget.IsValid() || (InputTarget->GetSizeXY() != SampleDim) || (InputTarget->GetFormat() != InputPixelFormat) || ((InputTarget->GetFlags() & InputCreateFlags) != InputCreateFlags) || bInputSrgbMismatch || (InputTarget->GetNumMips() != SampleNumMips))
1125     Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FMediaTextureResource"), SampleDim, InputPixelFormat) .SetNumMips(SampleNumMips) .SetFlags(InputCreateFlags);
1130     Записывает в InputTarget значение RHICmdList.CreateTexture(Desc)
1132     Вызывает UpdateResourceSize()
1136   Вызывает MediaTextureResourceHelpers::UpdateTextureFromSample(RHICmdList, Sample, SampleNumMips, InputTarget)
1138   Записывает в InputTexture значение InputTarget
1143 Объявляет — const FIntPoint OutputDim = Sample->GetOutputDim();
1144 Объявляет — const uint8 NumMips = (SampleNumMips > 1) ? SampleNumMips : InTargetNumMips;
1145 Объявляет — const bool bNeedsUAVTexture = MediaTextureResourceHelpers::RequiresUAVTexture(Sample, NumMips);
1146 Вызывает CreateIntermediateRenderTarget(RHICmdList, OutputDim, MediaTextureResourceHelpers::GetConvertedPixelFormat(Sample), MediaTextureResourceHelpers::RequiresSrgbTexture(Sample), ClearColor, NumMips, bNeedsUAVTexture, Sample->GetIntermediateTargetCreateFlagsHint())
1148 Вызывает ConvertTextureToOutput(RHICmdList, InputTexture, Sample)
```

<a id="sym-1462972"></a>

## FMediaTextureResource::GetColorSpaceConversionMatrixForSample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1152 · function

```
void FMediaTextureResource::GetColorSpaceConversionMatrixForSample(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> Sample,FMatrix44f & ColorSpaceMtx)
```

AST · строки 1152–1171

```
1154 Объявляет — const UE::Color::FColorSpace& DestinationCS = OverrideColorSpace.IsValid() ? *OverrideColorSpace : UE::Color::FColorSpace::GetWorking();
1156 Если (Sample->GetMediaTextureSampleColorConverter() || Sample->GetSourceColorSpace().Equals(DestinationCS))
1158   Записывает в ColorSpaceMtx значение FMatrix44f::Identity
1160 Иначе
1163   Записывает в ColorSpaceMtx значение UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(Sample->GetSourceColorSpace(), DestinationCS, Sample->GetChromaticAdapationMethod()))
1166 Объявляет — const float NormalizationFactor = Sample->GetHDRNitsNormalizationFactor();
1167 Если (!FMath::IsNearlyEqual(NormalizationFactor, 1.0f))
1169   Записывает в ColorSpaceMtx значение ColorSpaceMtx.ApplyScale(NormalizationFactor)
```

<a id="sym-1462973"></a>

## FMediaTextureResource::ConvertTextureToOutput

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1174 · function

```
void FMediaTextureResource::ConvertTextureToOutput(FRHICommandListImmediate & RHICmdList,FRHITexture * InputTexture,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 1174–1516

```
1179 Вызывает check(Sample->GetNumMips() == 1)
1181 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaTextureResource, "FMediaTextureResource_Convert")
1185 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
1187 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1188 Объявляет — FRHITexture* RenderTarget = IntermediateTarget;
1189 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::Unknown, ERHIAccess::RTV))
1191 Объявляет — FIntPoint OutputDim(RenderTarget->GetSizeXYZ().X, RenderTarget->GetSizeXYZ().Y);
1195 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
1197 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::DontLoad_Store);
1198 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia"))
1200 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1201 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
1203 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1204 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
1205 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
1206 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
1209 Объявляет — auto ShaderMap = GetGlobalShaderMap(GetFeatureLevel());
1210 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
1212 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
1213 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1216 Объявляет — FShaderResourceViewRHIRef TempSRV0, TempSRV1;
1219 Объявляет — EMediaTextureSampleFormat SampleFormat = Sample->GetFormat();
1220 Выбор ветви — switch (SampleFormat)
1223   Ветка EMediaTextureSampleFormat::CharNV12
1224   Ветка EMediaTextureSampleFormat::CharNV21
1226     Объявляет — auto YUVMtx = Sample->GetSampleToRGBMatrix();
1227     Объявляет — FMatrix44f ColorSpaceMtx;
1228     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1230     Если (InputTexture->GetFormat() == PF_NV12)
1232       Объявляет — TShaderMapRef<FNV12ConvertPS> ConvertShader(ShaderMap);
1233       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1234       Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1235       Объявляет — FIntPoint TexDim = InputTexture->GetSizeXY();
1236       Записывает в TempSRV0 значение RHICmdList.CreateShaderResourceView( InputTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(InputTexture) .SetFormat(PF_G8))
1241       Записывает в TempSRV1 значение RHICmdList.CreateShaderResourceView( InputTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(InputTexture) .SetFormat(PF_R8G8))
1246       Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, TexDim, TempSRV0, TempSRV1, OutputDim, YUVMtx, Sample->GetEncodingType(), ColorSpaceMtx, SampleFormat == EMediaTextureSampleFormat::CharNV21, Sample->GetToneMapMethod())
1248     Иначе
1250       Объявляет — TShaderMapRef<FNV12ConvertAsBytesPS> ConvertShader(ShaderMap);
1251       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1252       Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1253       Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, YUVMtx, Sample->GetEncodingType(), ColorSpaceMtx, SampleFormat == EMediaTextureSampleFormat::CharNV21, Sample->GetToneMapMethod())
1256     Выходит из ближайшего цикла или switch — break;
1259   Ветка EMediaTextureSampleFormat::P010
1261     Объявляет — auto YUVMtx = Sample->GetSampleToRGBMatrix();
1262     Объявляет — FMatrix44f ColorSpaceMtx;
1263     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1265     Объявляет — FIntPoint TexDim = InputTexture->GetSizeXY();
1266     Если (InputTexture->GetFormat() == PF_P010)
1268       Объявляет — TShaderMapRef<FP010ConvertPS> ConvertShader(ShaderMap);
1269       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1270       Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1272       Объявляет — FShaderResourceViewRHIRef Y_SRV = RHICmdList.CreateShaderResourceView( InputTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(InputTexture) .SetFormat(PF_G16));
1277       Объявляет — FShaderResourceViewRHIRef UV_SRV = RHICmdList.CreateShaderResourceView( InputTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(InputTexture) .SetFormat(PF_G16R16));
1282       Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, TexDim, Y_SRV, UV_SRV, OutputDim, YUVMtx, ColorSpaceMtx, Sample->GetEncodingType(), Sample->GetToneMapMethod())
1284     Иначе
1286       Объявляет — TShaderMapRef<FP010ConvertAsUINT16sPS> ConvertShader(ShaderMap);
1287       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1288       Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1290       Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, TexDim, InputTexture, OutputDim, YUVMtx, ColorSpaceMtx, Sample->GetEncodingType(), Sample->GetToneMapMethod())
1293     Выходит из ближайшего цикла или switch — break;
1296   Ветка EMediaTextureSampleFormat::CharYUY2
1297   Ветка EMediaTextureSampleFormat::CharYVYU
1298   Ветка EMediaTextureSampleFormat::Char2VUY
1299   Ветка EMediaTextureSampleFormat::YUVv216
1300   Ветка EMediaTextureSampleFormat::ShortYUY2
1301   Ветка EMediaTextureSampleFormat::CharUYVY
1303     Объявляет — auto YUVMtx = Sample->GetSampleToRGBMatrix();
1304     Объявляет — FMatrix44f ColorSpaceMtx;
1305     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1307     Объявляет — TShaderMapRef<FYUVv216ConvertPS> ConvertShader(ShaderMap);
1308     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1309     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1310     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, YUVMtx, Sample->GetEncodingType(), ColorSpaceMtx, SampleFormat!= EMediaTextureSampleFormat::CharYUY2 && SampleFormat != EMediaTextureSampleFormat::CharYVYU && SampleFormat != EMediaTextureSampleFormat::ShortYUY2, // Y or Cb first InputTexture->GetFormat() == PF_B8G8R8A8, // ARGB vs. ABGR (memory order) SampleFormat == EMediaTextureSampleFormat::CharYVYU, // Cb / Cr swap Sample->GetToneMapMethod(), SampleFormat == EMediaTextureSampleFormat::CharUYVY)
1317     Выходит из ближайшего цикла или switch — break;
1320   Ветка EMediaTextureSampleFormat::YUVv210
1322     Объявляет — auto YUVMtx = Sample->GetSampleToRGBMatrix();
1323     Объявляет — FMatrix44f ColorSpaceMtx;
1324     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1326     Объявляет — TShaderMapRef<FYUVv210ConvertPS> ConvertShader(ShaderMap);
1327     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1328     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1329     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, YUVMtx, Sample->GetEncodingType(), ColorSpaceMtx, true, Sample->GetToneMapMethod())
1332     Выходит из ближайшего цикла или switch — break;
1335   Ветка EMediaTextureSampleFormat::CharAYUV
1336   Ветка EMediaTextureSampleFormat::Y416
1337   Ветка EMediaTextureSampleFormat::R4FL
1339     Объявляет — auto YUVMtx = Sample->GetSampleToRGBMatrix();
1340     Объявляет — FMatrix44f ColorSpaceMtx;
1341     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1343     Объявляет — TShaderMapRef<FYUVY416ConvertPS> ConvertShader(ShaderMap);
1344     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1345     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1346     Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( InputTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(InputTexture) .SetFormat((Sample->GetFormat() == EMediaTextureSampleFormat::Y416) ? PF_A16B16G16R16 : PF_A32B32G32R32F));
1352     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, SRV, YUVMtx, Sample->GetEncodingType(), ColorSpaceMtx, InputTexture->GetFormat() == PF_A8R8G8B8, Sample->GetToneMapMethod())
1355     Выходит из ближайшего цикла или switch — break;
1358   Ветка EMediaTextureSampleFormat::CharBGR10A2
1359   Ветка EMediaTextureSampleFormat::CharRGBA
1360   Ветка EMediaTextureSampleFormat::CharBGRA
1361   Ветка EMediaTextureSampleFormat::FloatRGB
1362   Ветка EMediaTextureSampleFormat::FloatRGBA
1363   Ветка EMediaTextureSampleFormat::RGBA16
1364   Ветка EMediaTextureSampleFormat::ABGR16
1369     Объявляет — UE::Color::EEncoding Encoding;
1370     Если ((uint32)InputTexture->GetFlags() & (uint32)TexCreate_SRGB)
1373       Записывает в Encoding значение UE::Color::EEncoding::Linear
1375     Иначе
1377       Записывает в Encoding значение Sample->GetEncodingType()
1380     Объявляет — FMatrix44f ColorSpaceMtx;
1381     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1383     Объявляет — TShaderMapRef<FRGBConvertPS> ConvertShader(ShaderMap);
1384     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1385     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1386     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, Encoding, ColorSpaceMtx, Sample->GetToneMapMethod())
1388     Выходит из ближайшего цикла или switch — break;
1390   Ветка EMediaTextureSampleFormat::ARGB16_BIG
1392     Объявляет — FMatrix44f ColorSpaceMtx;
1393     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1395     Объявляет — TShaderMapRef<FARGB16BigConvertPS> ConvertShader(ShaderMap);
1396     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1397     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1398     Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( InputTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(InputTexture) .SetFormat(PF_R16G16B16A16_UINT));
1404     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, SRV, OutputDim, Sample->GetEncodingType(), ColorSpaceMtx, Sample->GetToneMapMethod())
1406     Выходит из ближайшего цикла или switch — break;
1408   Ветка EMediaTextureSampleFormat::CharBMP
1411     Объявляет — TShaderMapRef<FBMPConvertPS> ConvertShader(ShaderMap);
1412     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1413     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1414     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, false)
1416     Выходит из ближайшего цикла или switch — break;
1418   Ветка EMediaTextureSampleFormat::DXT1
1419   Ветка EMediaTextureSampleFormat::DXT5
1424     Объявляет — UE::Color::EEncoding Encoding;
1425     Если ((uint32)InputTexture->GetFlags() & (uint32)TexCreate_SRGB)
1428       Записывает в Encoding значение UE::Color::EEncoding::Linear
1430     Иначе
1432       Записывает в Encoding значение Sample->GetEncodingType()
1435     Объявляет — FMatrix44f ColorSpaceMtx;
1436     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1440     Объявляет — TShaderMapRef<FRGBConvertPS> ConvertShader(ShaderMap);
1441     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1442     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1443     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, Encoding, ColorSpaceMtx, Sample->GetToneMapMethod())
1445     Выходит из ближайшего цикла или switch — break;
1447   Ветка EMediaTextureSampleFormat::BC4
1451     Объявляет — TShaderMapRef<FRGBConvertPS> ConvertShader(ShaderMap);
1452     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1453     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1454     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, UE::Color::EEncoding::Linear, SplatMtx)
1456     Выходит из ближайшего цикла или switch — break;
1458   Ветка EMediaTextureSampleFormat::YCoCg_DXT5
1461     Объявляет — UE::Color::EEncoding Encoding;
1462     Если ((uint32)InputTexture->GetFlags() & (uint32)TexCreate_SRGB)
1465       Записывает в Encoding значение UE::Color::EEncoding::Linear
1467     Иначе
1469       Записывает в Encoding значение Sample->GetEncodingType()
1472     Объявляет — FMatrix44f ColorSpaceMtx;
1473     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1477     Объявляет — TShaderMapRef<FYCoCgConvertPS> ConvertShader(ShaderMap);
1478     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1479     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1480     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, Encoding, ColorSpaceMtx, Sample->GetToneMapMethod())
1482     Выходит из ближайшего цикла или switch — break;
1484   Ветка EMediaTextureSampleFormat::ExternalVYU
1486     Объявляет — auto YUVMtx = Sample->GetSampleToRGBMatrix();
1487     Объявляет — FMatrix44f ColorSpaceMtx;
1488     Вызывает GetColorSpaceConversionMatrixForSample(Sample, ColorSpaceMtx)
1490     Объявляет — TShaderMapRef<FVYUConvertPS> ConvertShader(ShaderMap);
1491     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
1492     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1493     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTexture, OutputDim, YUVMtx, Sample->GetEncodingType(), ColorSpaceMtx, Sample->GetToneMapMethod())
1495     Выходит из ближайшего цикла или switch — break;
1497   Ветка default
1500     Вызывает RHICmdList.EndRenderPass()
1501     Завершает вызов без значения
1505 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
1507 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
1509 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
1511 Вызывает RHICmdList.EndRenderPass()
1512 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
1515 Записывает в Cleared значение false
```

<a id="sym-1462974"></a>

## FMediaTextureResource::CopySample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1519 · function

```
void FMediaTextureResource::CopySample(FRHICommandListImmediate & RHICmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,const FLinearColor & ClearColor,uint8 InTargetNumMips,const FGuid & TextureGUID)
```

AST · строки 1519–1596

```
1521 Объявляет — FRHITexture* SampleTexture = Sample->GetTexture();
1522 Объявляет — const uint8 SampleNumMips = Sample->GetNumMips();
1528 Если (SampleTexture != nullptr)
1531   Если (TextureRHI != SampleTexture)
1533     Вызывает UpdateTextureReference(RHICmdList, SampleTexture)
1535     Вызывает MipGenerationCache.SafeRelease()
1536     Вызывает IntermediateTarget.SafeRelease()
1538   Иначе
1541     Объявляет — const uint8 NumMips = (SampleNumMips > 1) ? SampleNumMips : InTargetNumMips;
1542     Объявляет — const bool bNeedsUAVTexture = MediaTextureResourceHelpers::RequiresUAVTexture(Sample, NumMips);
1543     Вызывает CreateIntermediateRenderTarget(RHICmdList, Sample->GetOutputDim(), MediaTextureResourceHelpers::GetPixelFormat(Sample), MediaTextureResourceHelpers::RequiresSrgbTexture(Sample), ClearColor, NumMips, bNeedsUAVTexture, Sample->GetIntermediateTargetCreateFlagsHint())
1546     Вызывает TransitionAndCopyTexture(RHICmdList, SampleTexture, IntermediateTarget, FRHICopyTextureInfo())
1549 Иначе
1552   Объявляет — const uint8 NumMips = (SampleNumMips > 1) ? SampleNumMips : InTargetNumMips;
1553   Объявляет — const bool bNeedsUAVTexture = MediaTextureResourceHelpers::RequiresUAVTexture(Sample, NumMips);
1554   Вызывает CreateIntermediateRenderTarget(RHICmdList, Sample->GetDim(), MediaTextureResourceHelpers::GetPixelFormat(Sample), MediaTextureResourceHelpers::RequiresSrgbTexture(Sample), ClearColor, NumMips, bNeedsUAVTexture, Sample->GetIntermediateTargetCreateFlagsHint())
1558   Если (!Sample->GetBuffer())
1561     Вызывает check(SampleNumMips == 1)
1563     Если (GSupportsImageExternal)
1565       Вызывает CopyFromExternalTexture(RHICmdList, Sample, TextureGUID)
1567     Иначе
1572       Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
1573       Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::Clear_Store);
1574       Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearTexture"))
1575       Вызывает RHICmdList.EndRenderPass()
1576       Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
1579   Иначе
1581     Объявляет — IMediaTextureSampleConverter::FConversionHints Hints;
1582     Записывает в Hints.NumMips значение NumMips
1583     Объявляет — IMediaTextureSampleConverter* Converter = Sample->GetMediaTextureSampleConverter();
1584     Если (!Converter || !Converter->Convert(RHICmdList, RenderTargetTextureRHI, Hints))
1587       Вызывает MediaTextureResourceHelpers::UpdateTextureFromSample(RHICmdList, Sample, SampleNumMips, RenderTargetTextureRHI)
1591     Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI.GetReference(), ERHIAccess::Unknown, ERHIAccess::SRVMask))
1595 Записывает в Cleared значение false
```

<a id="sym-1462975"></a>

## FMediaTextureResource::CopyFromExternalTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1599 · function

```
void FMediaTextureResource::CopyFromExternalTexture(FRHICommandListImmediate & RHICmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,const FGuid & TextureGUID)
```

AST · строки 1599–1659

```
1602 Объявляет — FTextureRHIRef SampleTexture;
1603 Объявляет — FSamplerStateRHIRef SamplerState;
1604 Если (!FExternalTextureRegistry::Get().GetExternalTexture(nullptr, TextureGUID, SampleTexture, SamplerState))
1607   Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::Clear_Store);
1608   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearTexture"))
1609   Вызывает RHICmdList.EndRenderPass()
1610   Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::SRVMask))
1611   Завершает вызов без значения
1614 Объявляет — FLinearColor Offset, ScaleRotation;
1615 Вызывает FExternalTextureRegistry::Get().GetExternalTextureCoordinateOffset(TextureGUID, Offset)
1616 Вызывает FExternalTextureRegistry::Get().GetExternalTextureCoordinateScaleRotation(TextureGUID, ScaleRotation)
1618 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, MediaTextureResource, "FMediaTextureResource_ConvertExternalTexture")
1620 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1621 Объявляет — FRHITexture* RenderTarget = RenderTargetTextureRHI.GetReference();
1623 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::DontLoad_Store);
1624 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia_ExternalTexture"))
1626 Объявляет — const FIntPoint OutputDim = Sample->GetOutputDim();
1628 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1629 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
1631 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1632 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
1633 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
1634 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
1637 Объявляет — auto ShaderMap = GetGlobalShaderMap(GetFeatureLevel());
1638 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
1640 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
1641 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1643 Объявляет — TShaderMapRef<FReadTextureExternalPS> CopyShader(ShaderMap);
1644 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение CopyShader.GetPixelShader()
1645 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1646 Вызывает SetShaderParametersLegacyPS(RHICmdList, CopyShader, SampleTexture, SamplerState, ScaleRotation, Offset)
1649 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
1650 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
1652 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
1654 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
1656 Вызывает RHICmdList.EndRenderPass()
1657 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::SRVMask))
```

<a id="sym-1462976"></a>

## FMediaTextureResource::UpdateResourceSize

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1662 · function

```
void FMediaTextureResource::UpdateResourceSize()
```

AST · строки 1662–1682

```
1664 Объявляет — SIZE_T ResourceSize = 0;
1666 Если (InputTarget.IsValid())
1668   Обновляет ResourceSize операцией += с CalcTextureSize(InputTarget->GetSizeX(), InputTarget->GetSizeY(), InputTarget->GetFormat(), 1)
1671 Если (IntermediateTarget.IsValid() && IntermediateTarget != OutputTarget)
1673   Обновляет ResourceSize операцией += с CalcTextureSize(IntermediateTarget->GetSizeX(), IntermediateTarget->GetSizeY(), IntermediateTarget->GetFormat(), 1)
1676 Если (OutputTarget.IsValid())
1678   Обновляет ResourceSize операцией += с CalcTextureSize(OutputTarget->GetSizeX(), OutputTarget->GetSizeY(), OutputTarget->GetFormat(), 1)
1681 Записывает в OwnerSize значение ResourceSize
```

<a id="sym-1462977"></a>

## FMediaTextureResource::UpdateTextureReference

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1685 · function

```
void FMediaTextureResource::UpdateTextureReference(FRHICommandListImmediate & RHICmdList,FRHITexture * NewTexture)
```

AST · строки 1685–1701

```
1687 Записывает в TextureRHI значение NewTexture
1688 Записывает в RenderTargetTextureRHI значение NewTexture
1690 Вызывает RHICmdList.UpdateTextureReference(Owner.TextureReference.TextureReferenceRHI, NewTexture)
1693 Если (RenderTargetTextureRHI != nullptr)
1695   Записывает в OwnerDim значение FIntPoint(RenderTargetTextureRHI->GetSizeX(), RenderTargetTextureRHI->GetSizeY())
1697 Иначе
1699   Записывает в OwnerDim значение FIntPoint::ZeroValue
```

<a id="sym-1462978"></a>

## FMediaTextureResource::CreateIntermediateRenderTarget

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1703 · function

```
void FMediaTextureResource::CreateIntermediateRenderTarget(FRHICommandListImmediate & RHICmdList,const FIntPoint & InDim,EPixelFormat InPixelFormat,bool bInSRGB,const FLinearColor & InClearColor,uint8 InNumMips,bool bNeedsUAVSupport,ETextureCreateFlags InExtraCreateFlags)
```

AST · строки 1703–1759

```
1706 Объявляет — ETextureCreateFlags OutputCreateFlags = bInSRGB ? TexCreate_SRGB : TexCreate_None;
1707 Обновляет OutputCreateFlags операцией |= с InExtraCreateFlags
1708 Если (bNeedsUAVSupport && UE::PixelFormat::HasCapabilities(InPixelFormat, EPixelFormatCapabilities::TypedUAVLoad))
1710   Обновляет OutputCreateFlags операцией |= с TexCreate_UAV
1714 Записывает в InNumMips значение UE::MediaTexture::Private::ClampNumMips(InNumMips, InDim)
1718 Если (!IsBlockCompressedFormat(InPixelFormat))
1720   Обновляет OutputCreateFlags операцией |= с ETextureCreateFlags::RenderTargetable
1724 Объявляет — const bool bSrgbFlagMismatch = IntermediateTarget.IsValid() && (EnumHasAnyFlags(IntermediateTarget->GetFlags(), TexCreate_SRGB) != bInSRGB);
1726 Если ((InClearColor != CurrentClearColor) || !IntermediateTarget.IsValid() || (IntermediateTarget->GetSizeXY() != InDim) || (IntermediateTarget->GetFormat() != InPixelFormat) || ((IntermediateTarget->GetFlags() & OutputCreateFlags) != OutputCreateFlags) || bSrgbFlagMismatch || CurrentNumMips != InNumMips)
1728   Вызывает MipGenerationCache.SafeRelease()
1730   Объявляет — const static FLazyName ClassName(TEXT("FMediaTextureResource"));
1731   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("MediaTextureResourceOutput")) .SetExtent(InDim) .SetFormat(InPixelFormat) .SetNumMips(InNumMips) .SetFlags(OutputCreateFlags | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding(InClearColor)) .SetClassName(ClassName) .SetOwnerName(GetOwnerName());
1742   Записывает в IntermediateTarget значение RHICmdList.CreateTexture(Desc)
1744   Вызывает IntermediateTarget->SetName(TEXT("MediaTextureResourceOutput"))
1745   Вызывает IntermediateTarget->SetOwnerName(GetOwnerName())
1747   Записывает в CurrentClearColor значение InClearColor
1748   Записывает в CurrentNumMips значение InNumMips
1749   Вызывает UpdateResourceSize()
1751   Записывает в Cleared значение false
1752   Записывает в bRecreateOutputTarget значение true
1755 Если (RenderTargetTextureRHI != IntermediateTarget)
1757   Вызывает UpdateTextureReference(RHICmdList, IntermediateTarget)
```

<a id="sym-1462979"></a>

## FMediaTextureResource::CacheNextAvailableSampleTime

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.cpp, строка 1761 · function

```
void FMediaTextureResource::CacheNextAvailableSampleTime(const TSharedPtr<FMediaTextureSampleSource,ESPMode::ThreadSafe> & InSampleQueue) const
```

AST · строки 1761–1775

```
1763 Объявляет — FTimespan SampleTime(FTimespan::MinValue());
1765 Если (InSampleQueue.IsValid())
1767   Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
1768   Если (InSampleQueue->Peek(Sample))
1770     Записывает в SampleTime значение Sample->GetTime().Time
1774 Вызывает Owner.CacheNextAvailableSampleTime(SampleTime)
```

<a id="sym-1462980"></a>

## UE::MediaTexture::Private::ClampNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 35 · prototype

```
uint8 UE::MediaTexture::Private::ClampNumMips(uint8 InNumMips,const FIntPoint & InDim)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462939)

Комментарий исходника

```
Clamps the number of mips to the maximum needed mips given the texture dimensions.
```

<a id="sym-1462981"></a>

## UE::MediaTexture::Private::CalcGeneratedNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 44 · prototype

```
uint8 UE::MediaTexture::Private::CalcGeneratedNumMips(const IMediaTextureSample & InSample,bool bInEnableGenMips)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462940)

Комментарий исходника

```
@brief Calculates the target number of generated mips for a given sample.

@param InSample Decoded sample.
@param bInEnableGenMips Indicate if mip generation is enabled.
@return Expected number of generated mips.
```

<a id="sym-1462982"></a>

## UE::MediaTexture::Private::CalcTextureNumMips

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 54 · prototype

```
uint8 UE::MediaTexture::Private::CalcTextureNumMips(const IMediaTextureSample & InSample,bool bInEnableGenMips)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462941)

Комментарий исходника

```
@brief Calculates the expected texture resource number of mips for the given sample.
Sample source mips take priority over generated ones.

@param InSample Decoded sample.
@param bInEnableGenMips Indicate if mip generation is enabled.
@return Expected number of mips.
```

<a id="sym-1462983"></a>

## FMediaTextureResource::FMediaTextureResource

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 77 · prototype

```
FMediaTextureResource::FMediaTextureResource(UMediaTexture & InOwner,FIntPoint & InOwnerDim,SIZE_T & InOwnerSize,FLinearColor InClearColor,FGuid InTextureGuid,bool bEnableGenMips,uint8 InNumMips,UE::Color::EColorSpace OverrideColorSpaceType)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462955)

Комментарий исходника

```
Creates and initializes a new instance.

@param InOwner The Movie texture object to create a resource for (must not be nullptr).
@param InOwnerDim Reference to the width and height of the texture that owns this resource (will be updated by resource).
@param InOwnerSize Reference to the size in bytes of the texture that owns this resource (will be updated by resource).
@param InClearColor The initial clear color.
@param InTextureGuid The initial external texture GUID.
@param bEnableGenMips If true mips generation will be enabled (possibly optimizing for NumMips == 1 case)
@param InNumMips The initial number of mips to be generated for the output texture
```

<a id="sym-1462984"></a>

## FMediaTextureResource::~FMediaTextureResource

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 80 · prototype

```
FMediaTextureResource::~FMediaTextureResource()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462985"></a>

## FMediaTextureResource::FRenderParams::FRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 88 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMediaTextureResource::FRenderParams::FRenderParams()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462986"></a>

## FMediaTextureResource::FRenderParams::FRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 89 · prototype

```
FMediaTextureResource::FRenderParams::FRenderParams(const FRenderParams & InOther)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462987"></a>

## FMediaTextureResource::FRenderParams::FRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 90 · prototype

```
FMediaTextureResource::FRenderParams::FRenderParams(FRenderParams && InOther)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1462988"></a>

## FMediaTextureResource::FRenderParams::operator =

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 91 · prototype

```
FRenderParams & FMediaTextureResource::FRenderParams::operator =(const FRenderParams &)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1462989"></a>

## FMediaTextureResource::FRenderParams::operator =

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 92 · prototype

```
FRenderParams & FMediaTextureResource::FRenderParams::operator =(FRenderParams &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1462990"></a>

## FMediaTextureResource::Render

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 132 · prototype

```
void FMediaTextureResource::Render(const FRenderParams & Params)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462957)

Комментарий исходника

```
Render the texture resource.

This method is called on the render thread by the MediaTexture that owns this
texture resource to clear or redraw the resource using the given parameters.

@param Params Render parameters.
```

<a id="sym-1462991"></a>

## FMediaTextureResource::FlushPendingData

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 138 · prototype

```
void FMediaTextureResource::FlushPendingData()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462956)

Комментарий исходника

```
Flush out any pending data like texture samples waiting for retirement etc.
@note this call can stall for noticable amounts of time under certain circumstances
```

<a id="sym-1462992"></a>

## FMediaTextureResource::SetJustInTimeRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 141 · prototype

```
void FMediaTextureResource::SetJustInTimeRenderParams(const FRenderParams & InJustInTimeRenderParams)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462965)

Комментарий исходника

```
Sets the just in time render parameters for later use when JustInTimeRender() gets called
```

<a id="sym-1462993"></a>

## FMediaTextureResource::ResetJustInTimeRenderParams

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 144 · prototype

```
void FMediaTextureResource::ResetJustInTimeRenderParams()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462966)

Комментарий исходника

```
Clears the just in time render params, in which case calling JustInTimeRender() would have no effect
```

<a id="sym-1462994"></a>

## FMediaTextureResource::JustInTimeRender

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 147 · prototype

```
void FMediaTextureResource::JustInTimeRender()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462967)

Комментарий исходника

```
Render the texture using the cached FRenderParams. Call from render thread only.
```

<a id="sym-1462995"></a>

## FMediaTextureResource::GetSizeXY

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 153 · prototype

```
FIntPoint FMediaTextureResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462958)

<a id="sym-1462996"></a>

## FMediaTextureResource::GetFriendlyName

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 159 · prototype

```
FString FMediaTextureResource::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462959)

<a id="sym-1462997"></a>

## FMediaTextureResource::GetSizeX

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 160 · prototype

```
uint32 FMediaTextureResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462960)

<a id="sym-1462998"></a>

## FMediaTextureResource::GetSizeY

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 161 · prototype

```
uint32 FMediaTextureResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462961)

<a id="sym-1462999"></a>

## FMediaTextureResource::InitRHI

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 162 · prototype

```
void FMediaTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462963)

<a id="sym-1463000"></a>

## FMediaTextureResource::ReleaseRHI

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 163 · prototype

```
void FMediaTextureResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462964)

