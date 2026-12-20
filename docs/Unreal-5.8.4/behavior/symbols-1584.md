# Записи 1583001–1584000

[По модулям](README.md) · [Предыдущий том](symbols-1583.md) · [Следующий том](symbols-1585.md)

<a id="sym-1583001"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObjectExplicit

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 86 · prototype

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObjectExplicit(UObject * Object)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583002"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObjectExplicit

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 88 · prototype

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObjectExplicit(void * Object,TWeakObjectPtr<const UScriptStruct> TypeInfo)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583003"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObjectExplicit

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 91 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObjectExplicit(UObject * Object)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583004"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObjectExplicit

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 93 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObjectExplicit(void * Object)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583005"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObjectExplicit

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 96 · prototype

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObjectExplicit(const UObject * Object) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583006"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObjectExplicit

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 98 · prototype

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObjectExplicit(const void * Object) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583007"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::SupportsExtension

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 105 · prototype

```
bool UE::Editor::DataStorage::ICompatibilityProvider::SupportsExtension(FName Extension) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583008"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::ListExtensions

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 107 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583009"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::RegisterObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 116 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::RegisterObject(FObjectCompatibilityImmediateScope & Scope,void * Object,const UScriptStruct * TypeInfo,RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583025)

<a id="sym-1583010"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::SetPrevious

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 118 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::SetPrevious(FObjectCompatibilityImmediateScope & Scope,FObjectCompatibilityImmediateScope * InPrevious)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583026)

<a id="sym-1583011"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::GetPrevious

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 119 · prototype

```
FObjectCompatibilityImmediateScope * UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::GetPrevious(const FObjectCompatibilityImmediateScope & Scope)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583027)

<a id="sym-1583012"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListUObjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 121 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListUObjects(const FObjectCompatibilityImmediateScope & Scope,TFunctionRef<void (RowHandle,UObject *,const UClass *)> Callback)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583028)

<a id="sym-1583013"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListExternalObjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 123 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListExternalObjects(const FObjectCompatibilityImmediateScope & Scope,TFunctionRef<void (RowHandle,void *,const UScriptStruct *)> Callback)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583029)

<a id="sym-1583014"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::EnterImmediateMode

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 127 · prototype

```
UE_INTERNAL void UE::Editor::DataStorage::ICompatibilityProvider::EnterImmediateMode(FObjectCompatibilityImmediateScope & Scope)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583015"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::LeaveImmediateMode

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 129 · prototype

```
UE_INTERNAL void UE::Editor::DataStorage::ICompatibilityProvider::LeaveImmediateMode(FObjectCompatibilityImmediateScope & Scope)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583016"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FObjectCompatibilityImmediateScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 151 · prototype

```
UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FObjectCompatibilityImmediateScope(ICompatibilityProvider & InCompatibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583017"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::~FObjectCompatibilityImmediateScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 152 · prototype

```
UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::~FObjectCompatibilityImmediateScope()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583021)

<a id="sym-1583018"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FindObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 154 · prototype

```
RowHandle UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FindObject(const void * Object) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583022)

<a id="sym-1583019"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::GetObjectCount

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 155 · prototype

```
int32 UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::GetObjectCount() const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583024)

<a id="sym-1583020"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FObjectCompatibilityImmediateScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 175 · function

```
PRAGMA_DISABLE_INTERNAL_WARNINGS UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FObjectCompatibilityImmediateScope(ICompatibilityProvider & InCompatibility)
```

AST · строки 175–179

```
176 Инициализирует — : Compatibility(InCompatibility)
178 Вызывает InCompatibility.EnterImmediateMode(*this)
```

<a id="sym-1583021"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::~FObjectCompatibilityImmediateScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 181 · function

```
UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::~FObjectCompatibilityImmediateScope()
```

Передаёт управление Compatibility.LeaveImmediateMode с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает Compatibility.LeaveImmediateMode(*this)
```

<a id="sym-1583022"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FindObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 186 · function

```
RowHandle UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FindObject(const void * Object) const
```

AST · строки 186–190

```
188 Объявляет — const ObjectInfoType* Result = Objects.FindByPredicate([Object](const ObjectInfoType& Info) { return Info.Address == Object; });
189 Возвращает Result ? Result->Row : InvalidRowHandle
```

<a id="sym-1583023"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FindObject::__anon528147120102

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 188 · function

```
UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::FindObject::__anon528147120102(const ObjectInfoType& Info)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [Object]
188 Возвращает Info.Address == Object
```

<a id="sym-1583024"></a>

## UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::GetObjectCount

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 191 · function

```
int32 UE::Editor::DataStorage::FObjectCompatibilityImmediateScope::GetObjectCount() const
```

Возвращает результат Objects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает Objects.Num()
```

<a id="sym-1583025"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::RegisterObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 193 · function

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::RegisterObject(FObjectCompatibilityImmediateScope & Scope,void * Object,const UScriptStruct * TypeInfo,RowHandle Row)
```

Передаёт управление Scope.Objects.Add с аргументами  FObjectCompatibilityImmediateScope::ObjectInfoType { .Address = Object, .TypeInfo = TypeInfo, .Row = Row }. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 193–203

```
196 Вызывает Scope.Objects.Add( FObjectCompatibilityImmediateScope::ObjectInfoType { .Address = Object, .TypeInfo = TypeInfo, .Row = Row })
```

<a id="sym-1583026"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::SetPrevious

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 206 · function

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::SetPrevious(FObjectCompatibilityImmediateScope & Scope,FObjectCompatibilityImmediateScope * InPrevious)
```

Границы Ctags · строки 206–211

```
209 Вызывает checkf(Scope.Previous == nullptr, TEXT("A previous scope has already been set for FObjectCompatibilityImmediateScope."))
210 Записывает в Scope.Previous значение InPrevious
```

<a id="sym-1583027"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::GetPrevious

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 213 · function

```
FObjectCompatibilityImmediateScope * UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::GetPrevious(const FObjectCompatibilityImmediateScope & Scope)
```

Границы Ctags · строки 213–217

```
216 Возвращает Scope.Previous
```

<a id="sym-1583028"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListUObjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 219 · function

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListUObjects(const FObjectCompatibilityImmediateScope & Scope,TFunctionRef<void (RowHandle,UObject *,const UClass *)> Callback)
```

Границы Ctags · строки 219–229

```
222 Перебор — for (const FObjectCompatibilityImmediateScope::ObjectInfoType& Entry : Scope.Objects)
224   Если (!Entry.TypeInfo)
226     Вызывает Callback(Entry.Row, static_cast<UObject*>(Entry.Address), static_cast<UObject*>(Entry.Address)->GetClass())
```

<a id="sym-1583029"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListExternalObjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 231 · function

```
void UE::Editor::DataStorage::ICompatibilityProvider::FObjectCompatibilityImmediateScopeWriteAccess::ListExternalObjects(const FObjectCompatibilityImmediateScope & Scope,TFunctionRef<void (RowHandle,void *,const UScriptStruct *)> Callback)
```

Границы Ctags · строки 231–241

```
234 Перебор — for (const FObjectCompatibilityImmediateScope::ObjectInfoType& Entry : Scope.Objects)
236   Если (Entry.TypeInfo)
238     Вызывает Callback(Entry.Row, Entry.Address, Entry.TypeInfo)
```

<a id="sym-1583030"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 245 · function

```
PRAGMA_ENABLE_INTERNAL_WARNINGS Type * UE::Editor::DataStorage::GetRawPointer(const TWeakObjectPtr<Type> Object)
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает Object.Get()
```

<a id="sym-1583031"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 246 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(const TObjectPtr<Type> Object)
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает Object.Get()
```

<a id="sym-1583032"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 247 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(const TStrongObjectPtr<Type> Object)
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает Object.Get()
```

<a id="sym-1583033"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 248 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(const TObjectKey<Type> Object)
```

Возвращает результат Object.ResolveObjectPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает Object.ResolveObjectPtr()
```

<a id="sym-1583034"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 249 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(const TUniquePtr<Type> Object)
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает Object.Get()
```

<a id="sym-1583035"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 250 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(const TSharedPtr<Type> Object)
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает Object.Get()
```

<a id="sym-1583036"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 252 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(TNotNull<Type * > Object)
```

AST · строки 252–252

```
252 Возвращает Object
```

<a id="sym-1583037"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 254 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(Type * Object)
```

AST · строки 254–254

```
254 Возвращает Object
```

<a id="sym-1583038"></a>

## UE::Editor::DataStorage::GetRawPointer

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 255 · function

```
Type * UE::Editor::DataStorage::GetRawPointer(Type & Object)
```

Применяет унарный оператор & к Object и возвращает результат.

AST · строки 255–255

```
255 Возвращает &Object
```

<a id="sym-1583039"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 258 · function

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObject(ObjectType && Object)
```

AST · строки 258–271

```
260 Объявляет — auto RawPointer = GetRawPointer(Forward<ObjectType>(Object));
261 Операция — using BaseType = std::remove_cv_t<std::remove_pointer_t<decltype(RawPointer)>>;
263 Если (std::is_base_of_v<UObject, BaseType>)
265   Возвращает AddCompatibleObjectExplicit(RawPointer)
267 Иначе
269   Возвращает AddCompatibleObjectExplicit(RawPointer, BaseType::StaticStruct())
```

<a id="sym-1583040"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 274 · function

```
void UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObject(ObjectType && Object)
```

AST · строки 274–277

```
276 Вызывает RemoveCompatibleObjectExplicit(GetRawPointer(Forward<ObjectType>(Object)))
```

<a id="sym-1583041"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 280 · function

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObject(ObjectType && Object) const
```

AST · строки 280–283

```
282 Возвращает FindRowWithCompatibleObjectExplicit(GetRawPointer(Forward<ObjectType>(Object)))
```

<a id="sym-1583042"></a>

## UE::Editor::DataStorage::TTypedElementSubsystemTraits::RequiresGameThread

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 310 · function

```
bool UE::Editor::DataStorage::TTypedElementSubsystemTraits::RequiresGameThread()
```

AST · строки 310–323

```
312 Если (HasRequiresGameThreadVariable<Subsystem>::bAvailable)
314   Возвращает Subsystem::bRequiresGameThread
316 Иначе
318   Операция — static_assert(HasRequiresGameThreadVariable<Subsystem>::bAvailable, "Subsystem provided to the Typed Elements did not " "have a 'static constexpr bool bRequiresGameThread = true|false` declared or have a specialization for " "TTypedElementSubsystemTraits.");
321   Возвращает true
```

<a id="sym-1583043"></a>

## UE::Editor::DataStorage::TTypedElementSubsystemTraits::IsHotReloadable

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 325 · function

```
bool UE::Editor::DataStorage::TTypedElementSubsystemTraits::IsHotReloadable()
```

AST · строки 325–338

```
327 Если (HasIsHotReloadableVariable<Subsystem>::bAvailable)
329   Возвращает Subsystem::bIsHotReloadable
331 Иначе
333   Операция — static_assert(HasIsHotReloadableVariable<Subsystem>::bAvailable, "Subsystem provided to the Typed Elements did not " "have a 'static constexpr bool bIsHotReloadable = true|false` declared or have a specialization for " "TTypedElementSubsystemTraits.");
336   Возвращает false
```

<a id="sym-1583044"></a>

## UEditorDataStorageFactory::~UEditorDataStorageFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 24 · prototype

```
UEditorDataStorageFactory::~UEditorDataStorageFactory()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583045"></a>

## UEditorDataStorageFactory::GetOrder

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 30 · function

```
uint8 UEditorDataStorageFactory::GetOrder() const
```

AST · строки 30–30

```
30 Возвращает 127
```

<a id="sym-1583046"></a>

## UEditorDataStorageFactory::PreRegister

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 35 · function

```
void UEditorDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1583047"></a>

## UEditorDataStorageFactory::PostRegister

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 40 · function

```
void UEditorDataStorageFactory::PostRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1583048"></a>

## UEditorDataStorageFactory::RegisterTables

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 42 · function

```
void UEditorDataStorageFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1583049"></a>

## UEditorDataStorageFactory::RegisterTables

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 43 · function

```
void UEditorDataStorageFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatibility)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1583050"></a>

## UEditorDataStorageFactory::RegisterTickGroups

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 44 · function

```
void UEditorDataStorageFactory::RegisterTickGroups(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1583051"></a>

## UEditorDataStorageFactory::RegisterQueries

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 45 · function

```
void UEditorDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1583052"></a>

## UEditorDataStorageFactory::RegisterHierarchies

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 47 · function

```
void UEditorDataStorageFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1583053"></a>

## UEditorDataStorageFactory::RegisterRegistrationFilters

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 49 · function

```
void UEditorDataStorageFactory::RegisterRegistrationFilters(UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatibility) const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1583054"></a>

## UEditorDataStorageFactory::RegisterDealiaser

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 50 · function

```
void UEditorDataStorageFactory::RegisterDealiaser(UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatibility) const
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1583055"></a>

## UEditorDataStorageFactory::RegisterWidgetPurposes

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 52 · function

```
void UEditorDataStorageFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1583056"></a>

## UEditorDataStorageFactory::RegisterWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 53 · function

```
void UEditorDataStorageFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-1583057"></a>

## UEditorDataStorageFactory::RegisterPropertySearchers

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 61 · function

```
void UEditorDataStorageFactory::RegisterPropertySearchers(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1583058"></a>

## UEditorDataStorageFactory::RegisterPropertySorters

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 68 · function

```
void UEditorDataStorageFactory::RegisterPropertySorters(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1583059"></a>

## UEditorDataStorageFactory::PreShutdown

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageFactory.h, строка 73 · function

```
void UEditorDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1583060"></a>

## UE::Editor::DataStorage::TTypedElementColumnTypeList::operator TConstArrayView<const UScriptStruct*>

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 53 · function

```
UE::Editor::DataStorage::TTypedElementColumnTypeList::operator TConstArrayView<const UScriptStruct*>() const
```

Границы Ctags · строки 53–53

```
53 Возвращает ColumnTypes
```

<a id="sym-1583061"></a>

## UE::Editor::DataStorage::ICoreProvider::FindFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 182 · prototype

```
const UEditorDataStorageFactory * UE::Editor::DataStorage::ICoreProvider::FindFactory(const UClass * FactoryType) const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583062"></a>

## UE::Editor::DataStorage::ICoreProvider::FindFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 184 · prototype

```
UEditorDataStorageFactory * UE::Editor::DataStorage::ICoreProvider::FindFactory(const UClass * FactoryType)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583063"></a>

## UE::Editor::DataStorage::ICoreProvider::FindFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 188 · prototype

```
const FactoryT * UE::Editor::DataStorage::ICoreProvider::FindFactory() const
```

Комментарий исходника

```
Convenience function for FindFactory
```

<a id="sym-1583064"></a>

## UE::Editor::DataStorage::ICoreProvider::FindFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 191 · prototype

```
FactoryT * UE::Editor::DataStorage::ICoreProvider::FindFactory()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583227)

<a id="sym-1583065"></a>

## UE::Editor::DataStorage::ICoreProvider::ReserveRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 197 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::ReserveRow()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583066"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchReserveRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 204 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchReserveRows(int32 Count,TFunctionRef<void (RowHandle)> ReservationCallback)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583067"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchReserveRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 211 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchReserveRows(TArrayView<RowHandle> ReservedRows)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583068"></a>

## UE::Editor::DataStorage::ICoreProvider::AddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 214 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::AddRow(TableHandle Table)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583069"></a>

## UE::Editor::DataStorage::ICoreProvider::AddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 219 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::AddRow(TableHandle Table,RowCreationCallbackRef OnCreated)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583070"></a>

## UE::Editor::DataStorage::ICoreProvider::AddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 221 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::AddRow(RowHandle ReservedRow,TableHandle Table)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583071"></a>

## UE::Editor::DataStorage::ICoreProvider::AddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 226 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::AddRow(RowHandle ReservedRow,TableHandle Table,RowCreationCallbackRef OnCreated)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583072"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchAddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 232 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::BatchAddRow(TableHandle Table,int32 Count,RowCreationCallbackRef OnCreated)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583073"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchAddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 238 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::BatchAddRow(TableHandle Table,TConstArrayView<RowHandle> ReservedHandles,RowCreationCallbackRef OnCreated)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583074"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 241 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveRow(RowHandle Row)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583075"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchRemoveRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 244 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchRemoveRows(TConstArrayView<RowHandle> Rows)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583076"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveAllRowsWithColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 251 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveAllRowsWithColumns(TConstArrayView<const UScriptStruct * > Columns)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583077"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveAllRowsWith

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 259 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveAllRowsWith()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583236)

Комментарий исходника

```
Removes all rows that have at least the provided columns as template arguments.
This can be used to for instance remove all rows with a specific type tag, such as removing all rows with
an entity tag to remove all entities from the data storage.
```

<a id="sym-1583078"></a>

## UE::Editor::DataStorage::ICoreProvider::IsRowAvailable

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 262 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::IsRowAvailable(RowHandle Row) const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583079"></a>

## UE::Editor::DataStorage::ICoreProvider::IsRowAssigned

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 264 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::IsRowAssigned(RowHandle Row) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583080"></a>

## UE::Editor::DataStorage::ICoreProvider::FilterRowsBy

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 275 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::FilterRowsBy(FRowHandleArray & Result,FRowHandleArrayView Input,EFilterOptions Options,Queries::TConstQueryFunction<bool> & Filter) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583081"></a>

## UE::Editor::DataStorage::ICoreProvider::FilterRowsBy

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 279 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::FilterRowsBy(FRowHandleArray & Result,FRowHandleArrayView Input,EFilterOptions Options,FilterFunction && Filter) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583228)

Комментарий исходника

```
Filters the provided rows using the query filter and stores the results in the provided list.
```

<a id="sym-1583082"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 286 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583083"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 288 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1584.md#sym-1583229) · [вариант 2](symbols-1584.md#sym-1583237)

<a id="sym-1583084"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 293 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumnData(RowHandle Row,const UScriptStruct * ColumnType,const ColumnCreationCallbackRef Initializer,ColumnCopyOrMoveCallback Relocator)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583085"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 297 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,ColumnType && Column)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583244)

<a id="sym-1583086"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 310 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FValueTag & Tag,const FName & Value)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583087"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 313 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Tag)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583238)

<a id="sym-1583088"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 316 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Tag,const FName & Value)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583232)

<a id="sym-1583089"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 319 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Tag,const FName & Value)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583232)

<a id="sym-1583090"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 322 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,EnumT Value)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583235)

<a id="sym-1583091"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 325 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1584.md#sym-1583229) · [вариант 2](symbols-1584.md#sym-1583237)

<a id="sym-1583092"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 328 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Identifier)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583238)

<a id="sym-1583093"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 331 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Identifier,DynamicColumnTemplate && TemplateInstance)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583239)

<a id="sym-1583094"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 337 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > Columns)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583095"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 339 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddColumns(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583231)

<a id="sym-1583096"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 342 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583097"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 344 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1584.md#sym-1583230) · [вариант 2](symbols-1584.md#sym-1583242)

<a id="sym-1583098"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 347 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1584.md#sym-1583230) · [вариант 2](symbols-1584.md#sym-1583242)

<a id="sym-1583099"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 353 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const FValueTag & Tag)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583100"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 356 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const FName & Tag)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583233)

<a id="sym-1583101"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 359 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const FName & Identifier)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583234)

<a id="sym-1583102"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 362 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const FName & Tag)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583233)

<a id="sym-1583103"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 368 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > Columns)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583104"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 370 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumns(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583243)

<a id="sym-1583105"></a>

## UE::Editor::DataStorage::ICoreProvider::AddRemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 377 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::AddRemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583106"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchAddRemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 381 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchAddRemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583107"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 387 · prototype

```
void * UE::Editor::DataStorage::ICoreProvider::GetColumnData(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583108"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 388 · prototype

```
const void * UE::Editor::DataStorage::ICoreProvider::GetColumnData(RowHandle Row,const UScriptStruct * ColumnType) const
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583109"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 391 · prototype

```
ColumnType * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583247)

Комментарий исходника

```
Returns a pointer to the column of the given row or a nullptr if the type couldn't be found or the row doesn't exist.
```

<a id="sym-1583110"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 393 · prototype

```
const ColumnType * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583248)

<a id="sym-1583111"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 396 · prototype

```
ColumnTypeTemplate * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row,const FName & Identifer)
```

Комментарий исходника

```
Gets a dynamic column identified by the ColumnTypeTemplate and Identifier
```

<a id="sym-1583112"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 398 · prototype

```
const ColumnTypeTemplate * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row,const FName & Identifer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1583113"></a>

## UE::Editor::DataStorage::ICoreProvider::HasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 405 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583114"></a>

## UE::Editor::DataStorage::ICoreProvider::HasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 406 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasColumns(RowHandle Row,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes) const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583115"></a>

## UE::Editor::DataStorage::ICoreProvider::HasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 408 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasColumns(RowHandle Row) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583251)

<a id="sym-1583116"></a>

## UE::Editor::DataStorage::ICoreProvider::HasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 410 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasColumns(RowHandle Row,const ColumnTypes &...Columns) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583252)

<a id="sym-1583117"></a>

## UE::Editor::DataStorage::ICoreProvider::ListColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 417 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ListColumns(RowHandle Row,ColumnListCallbackRef Callback) const
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583118"></a>

## UE::Editor::DataStorage::ICoreProvider::ListColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 425 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ListColumns(RowHandle Row,ColumnListWithDataCallbackRef Callback)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583119"></a>

## UE::Editor::DataStorage::ICoreProvider::MatchesColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 428 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::MatchesColumns(RowHandle Row,const Queries::FConditions & Conditions) const
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583120"></a>

## UE::Editor::DataStorage::ICoreProvider::GenerateDynamicColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 435 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GenerateDynamicColumn(const FDynamicColumnDescription & Description)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583121"></a>

## UE::Editor::DataStorage::ICoreProvider::ForEachDynamicColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 440 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ForEachDynamicColumn(const UScriptStruct & Template,TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583122"></a>

## UE::Editor::DataStorage::ICoreProvider::ForEachDynamicColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 446 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ForEachDynamicColumn(TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583265)

Комментарий исходника

```
Executes the given callback for each known dynamic column that derives from the base template provided
```

<a id="sym-1583123"></a>

## UE::Editor::DataStorage::ICoreProvider::RegisterHierarchy

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 451 · prototype

```
UE::Editor::DataStorage::FHierarchyHandle UE::Editor::DataStorage::ICoreProvider::RegisterHierarchy(const UE::Editor::DataStorage::FHierarchyRegistrationParams & Params)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583124"></a>

## UE::Editor::DataStorage::ICoreProvider::FindHierarchyByName

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 452 · prototype

```
UE::Editor::DataStorage::FHierarchyHandle UE::Editor::DataStorage::ICoreProvider::FindHierarchyByName(const FName & Name) const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583125"></a>

## UE::Editor::DataStorage::ICoreProvider::IsValidHierarchyHandle

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 453 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::IsValidHierarchyHandle(FHierarchyHandle) const
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583126"></a>

## UE::Editor::DataStorage::ICoreProvider::GetChildTagType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 456 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GetChildTagType(FHierarchyHandle InHierarchyHandle) const
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583127"></a>

## UE::Editor::DataStorage::ICoreProvider::GetParentTagType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 458 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GetParentTagType(FHierarchyHandle InHierarchyHandle) const
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583128"></a>

## UE::Editor::DataStorage::ICoreProvider::GetHierarchyDataColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 462 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GetHierarchyDataColumnType(FHierarchyHandle InHierarchyHandle) const
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583129"></a>

## UE::Editor::DataStorage::ICoreProvider::GetParentChangedColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 465 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GetParentChangedColumnType(FHierarchyHandle InHierarchyHandle) const
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583130"></a>

## UE::Editor::DataStorage::ICoreProvider::ResolveHierarchy

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 470 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ResolveHierarchy(FHierarchyHandle InHierarchyHandle)
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583131"></a>

## UE::Editor::DataStorage::ICoreProvider::ListHierarchyNames

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 473 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ListHierarchyNames(TFunctionRef<void (const FName & HierarchyName)> Callback) const
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583132"></a>

## UE::Editor::DataStorage::ICoreProvider::SetParentRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 479 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::SetParentRow(FHierarchyHandle InHierarchyHandle,RowHandle Target,RowHandle Parent)
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583133"></a>

## UE::Editor::DataStorage::ICoreProvider::SetUnresolvedParent

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 489 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::SetUnresolvedParent(FHierarchyHandle InHierarchyHandle,RowHandle Target,FMapKey ParentId,FName MappingDomain)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583134"></a>

## UE::Editor::DataStorage::ICoreProvider::GetParentRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 496 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::GetParentRow(FHierarchyHandle InHierarchyHandle,RowHandle Target) const
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583135"></a>

## UE::Editor::DataStorage::ICoreProvider::CreateParentExtractionFunction

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 501 · prototype

```
TFunction<RowHandle (const void *,const UScriptStruct *)> UE::Editor::DataStorage::ICoreProvider::CreateParentExtractionFunction(FHierarchyHandle InHierarchyHandle) const
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583136"></a>

## UE::Editor::DataStorage::ICoreProvider::HasChildren

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 503 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasChildren(FHierarchyHandle InHierarchyHandle,RowHandle Row) const
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583137"></a>

## UE::Editor::DataStorage::ICoreProvider::WalkDepthFirst

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 517 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::WalkDepthFirst(FHierarchyHandle InHierarchyHandle,RowHandle Row,FHierarchyIterationCallback VisitFn,ETraversalOrder TraversalOrder=ETraversalOrder::PreOrder) const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583138"></a>

## UE::Editor::DataStorage::ICoreProvider::IterateChildren

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 534 · function

```
bool UE::Editor::DataStorage::ICoreProvider::IterateChildren(FHierarchyHandle InHierarchyHandle,RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,RowHandle Child)> VisitFn) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 534–540

```
539 Возвращает false
```

<a id="sym-1583139"></a>

## UE::Editor::DataStorage::ICoreProvider::DebugPrintQueryCallbacks

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 545 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::DebugPrintQueryCallbacks(FOutputDevice & Output)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583140"></a>

## UE::Editor::DataStorage::ICoreProvider::RegisterRelationType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 565 · prototype

```
RelationTypeHandle UE::Editor::DataStorage::ICoreProvider::RegisterRelationType(const FRelationRegistrationParams & Params)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583141"></a>

## UE::Editor::DataStorage::ICoreProvider::FindRelationType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 568 · prototype

```
RelationTypeHandle UE::Editor::DataStorage::ICoreProvider::FindRelationType(const FName & Name) const
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583142"></a>

## UE::Editor::DataStorage::ICoreProvider::IsValidRelationType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 571 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::IsValidRelationType(RelationTypeHandle Type) const
```

Явное объявление · строки 571–571

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583143"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationTypeTraits

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 574 · prototype

```
const FTedsRelationTraits * UE::Editor::DataStorage::ICoreProvider::GetRelationTypeTraits(RelationTypeHandle Type) const
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583144"></a>

## UE::Editor::DataStorage::ICoreProvider::ListRelationTypes

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 577 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ListRelationTypes(TFunctionRef<void (RelationTypeHandle,const FName &)> Callback) const
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583145"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationSubjectChangedColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 584 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GetRelationSubjectChangedColumn(RelationTypeHandle Type) const
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583146"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationObjectChangedColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 591 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::ICoreProvider::GetRelationObjectChangedColumn(RelationTypeHandle Type) const
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583147"></a>

## UE::Editor::DataStorage::ICoreProvider::CreateRelation

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 605 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::CreateRelation(RelationTypeHandle Type,RowHandle Subject,RowHandle Object)
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583148"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchCreateRelations

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 614 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchCreateRelations(RelationTypeHandle Type,TConstArrayView<RowHandle> Subjects,TConstArrayView<RowHandle> Objects,TArray<RowHandle> * OutRelationRows=nullptr)
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583149"></a>

## UE::Editor::DataStorage::ICoreProvider::DestroyRelation

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 624 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::DestroyRelation(RelationTypeHandle Type,RowHandle Subject,RowHandle Object)
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583150"></a>

## UE::Editor::DataStorage::ICoreProvider::HasRelation

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 629 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasRelation(RelationTypeHandle Type,RowHandle Subject,RowHandle Object) const
```

Явное объявление · строки 629–629

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583151"></a>

## UE::Editor::DataStorage::ICoreProvider::HasRelationObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 632 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasRelationObject(RelationTypeHandle Type,RowHandle Subject) const
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583152"></a>

## UE::Editor::DataStorage::ICoreProvider::HasRelationSubject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 635 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasRelationSubject(RelationTypeHandle Type,RowHandle Object) const
```

Явное объявление · строки 635–635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583153"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationObjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 645 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::GetRelationObjects(RelationTypeHandle Type,RowHandle Subject,TArray<RowHandle> & OutObjects) const
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583154"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 655 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::GetRelationObject(RelationTypeHandle Type,RowHandle Subject) const
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583155"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationSubjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 661 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::GetRelationSubjects(RelationTypeHandle Type,RowHandle Object,TArray<RowHandle> & OutSubjects) const
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583156"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRelationSubject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 671 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::GetRelationSubject(RelationTypeHandle Type,RowHandle Object) const
```

Явное объявление · строки 671–671

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583157"></a>

## UE::Editor::DataStorage::ICoreProvider::IsDescendantOf

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 681 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::IsDescendantOf(RelationTypeHandle Type,RowHandle Descendant,RowHandle Ancestor,bool bIncludeSelf=false) const
```

Явное объявление · строки 681–681

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583158"></a>

## UE::Editor::DataStorage::ICoreProvider::IsAncestorOf

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 692 · function

```
bool UE::Editor::DataStorage::ICoreProvider::IsAncestorOf(RelationTypeHandle Type,RowHandle Ancestor,RowHandle Descendant,bool bIncludeSelf=false) const
```

Возвращает результат IsDescendantOf с аргументами Type, Descendant, Ancestor, bIncludeSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–699

```
698 Возвращает IsDescendantOf(Type, Descendant, Ancestor, bIncludeSelf)
```

<a id="sym-1583159"></a>

## UE::Editor::DataStorage::ICoreProvider::GetHierarchyRoot

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 705 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::GetHierarchyRoot(RelationTypeHandle Type,RowHandle Row) const
```

Явное объявление · строки 705–705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583160"></a>

## UE::Editor::DataStorage::ICoreProvider::GetHierarchyDepth

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 711 · prototype

```
int32 UE::Editor::DataStorage::ICoreProvider::GetHierarchyDepth(RelationTypeHandle Type,RowHandle Row) const
```

Явное объявление · строки 711–711

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583161"></a>

## UE::Editor::DataStorage::ICoreProvider::GetDescendants

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 714 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::GetDescendants(RelationTypeHandle Type,RowHandle Ancestor,TArray<RowHandle> & OutDescendants) const
```

Явное объявление · строки 714–714

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583162"></a>

## UE::Editor::DataStorage::ICoreProvider::GetAncestors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 722 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::GetAncestors(RelationTypeHandle Type,RowHandle Descendant,TArray<RowHandle> & OutAncestors) const
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583163"></a>

## UE::Editor::DataStorage::ICoreProvider::TraverseDescendants

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 731 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::TraverseDescendants(RelationTypeHandle Type,RowHandle StartRow,FRelationTraversalCallback Callback,ETraversalOrder Order=ETraversalOrder::PreOrder,int32 MaxDepth=TNumericLimits<int32>::Max ()) const
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583164"></a>

## UE::Editor::DataStorage::ICoreProvider::ForEachRelationObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 744 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ForEachRelationObject(RelationTypeHandle Type,RowHandle Subject,TFunctionRef<void (RowHandle Object)> Callback) const
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583165"></a>

## UE::Editor::DataStorage::ICoreProvider::ForEachRelationSubject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 748 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ForEachRelationSubject(RelationTypeHandle Type,RowHandle Object,TFunctionRef<void (RowHandle Subject)> Callback) const
```

Явное объявление · строки 748–748

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583166"></a>

## UE::Editor::DataStorage::ICoreProvider::TraverseAncestors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 755 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::TraverseAncestors(RelationTypeHandle Type,RowHandle Descendant,TFunctionRef<bool (RowHandle Ancestor,int32 Depth)> Callback) const
```

Явное объявление · строки 755–755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583167"></a>

## UE::Editor::DataStorage::ICoreProvider::ComputeDescendantCount

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 759 · prototype

```
int32 UE::Editor::DataStorage::ICoreProvider::ComputeDescendantCount(RelationTypeHandle Type,RowHandle Ancestor) const
```

Явное объявление · строки 759–759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583168"></a>

## UE::Editor::DataStorage::ICoreProvider::HasRelationSubjects

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 762 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::HasRelationSubjects(RelationTypeHandle Type,RowHandle Object) const
```

Явное объявление · строки 762–762

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583169"></a>

## UE::Editor::DataStorage::ICoreProvider::RegisterQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 778 · prototype

```
QueryHandle UE::Editor::DataStorage::ICoreProvider::RegisterQuery(FQueryDescription && Query)
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583170"></a>

## UE::Editor::DataStorage::ICoreProvider::UnregisterQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 780 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::UnregisterQuery(QueryHandle Query)
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583171"></a>

## UE::Editor::DataStorage::ICoreProvider::GetQueryDescription

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 782 · prototype

```
const FQueryDescription & UE::Editor::DataStorage::ICoreProvider::GetQueryDescription(QueryHandle Query) const
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583172"></a>

## UE::Editor::DataStorage::ICoreProvider::CalculateQueryTablesTopologyHash

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 787 · prototype

```
uint64 UE::Editor::DataStorage::ICoreProvider::CalculateQueryTablesTopologyHash(QueryHandle Query) const
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583173"></a>

## UE::Editor::DataStorage::ICoreProvider::GetQueryTickGroupName

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 793 · prototype

```
FName UE::Editor::DataStorage::ICoreProvider::GetQueryTickGroupName(EQueryTickGroups Group) const
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583174"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 795 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query)
```

Явное объявление · строки 795–795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583175"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 800 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,DirectQueryCallbackRef Callback)
```

Явное объявление · строки 800–800

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583176"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 805 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,EDirectQueryExecutionFlags Flags,DirectQueryCallbackRef Callback)
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583177"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 810 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,const Queries::TQueryFunction<void> & Callback)
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583178"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 815 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,const Queries::TConstQueryFunction<void> & Callback) const
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583179"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 821 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Function && Callback)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583266)

Комментарий исходника

```
Directly runs a query. The callback will be called for batches of matching rows. During a single call to RunQuery the callback
may be called multiple times. If the query handle is invalid or has been deleted nothing happens and the callback won't be called.
```

<a id="sym-1583180"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 827 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Queries::TResult<ResultType> & Result,Function && Callback)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583267)

Комментарий исходника

```
Directly runs a query. The callback will be called for batches of matching rows. During a single call to RunQuery the callback
may be called multiple times. If the query handle is invalid or has been deleted nothing happens and the callback won't be called.
```

<a id="sym-1583181"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 833 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Function && Callback) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583268)

Комментарий исходника

```
Directly runs a query. The callback will be called for batches of matching rows. During a single call to RunQuery the callback
may be called multiple times. If the query handle is invalid or has been deleted nothing happens and the callback won't be called.
```

<a id="sym-1583182"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 839 · prototype

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Queries::TResult<ResultType> & Result,Function && Callback) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583269)

Комментарий исходника

```
Directly runs a query. The callback will be called for batches of matching rows. During a single call to RunQuery the callback
may be called multiple times. If the query handle is invalid or has been deleted nothing happens and the callback won't be called.
```

<a id="sym-1583183"></a>

## UE::Editor::DataStorage::ICoreProvider::ActivateQueries

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 845 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ActivateQueries(FName ActivationName)
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583184"></a>

## UE::Editor::DataStorage::ICoreProvider::LookupMappedRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 859 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::LookupMappedRow(const FName & Domain,const FMapKeyView & Key) const
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583185"></a>

## UE::Editor::DataStorage::ICoreProvider::MapRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 864 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::MapRow(const FName & Domain,FMapKey Key,RowHandle Row)
```

Явное объявление · строки 864–864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583186"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchMapRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 869 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchMapRows(const FName & Domain,TArrayView<TPair<FMapKey,RowHandle>> MapRowPairs)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583187"></a>

## UE::Editor::DataStorage::ICoreProvider::RemapRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 871 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemapRow(const FName & Domain,const FMapKeyView & OriginalKey,FMapKey NewKey)
```

Явное объявление · строки 871–871

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583188"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveRowMapping

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 873 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveRowMapping(const FName & Domain,const FMapKeyView & Key)
```

Явное объявление · строки 873–873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583189"></a>

## UE::Editor::DataStorage::ICoreProvider::OnUpdate

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 884 · prototype

```
FTypedElementOnDataStorageUpdate & UE::Editor::DataStorage::ICoreProvider::OnUpdate()
```

Явное объявление · строки 884–884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583190"></a>

## UE::Editor::DataStorage::ICoreProvider::OnUpdateCompleted

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 889 · prototype

```
FTypedElementOnDataStorageUpdate & UE::Editor::DataStorage::ICoreProvider::OnUpdateCompleted()
```

Явное объявление · строки 889–889

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583191"></a>

## UE::Editor::DataStorage::ICoreProvider::RegisterCooperativeUpdate

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 906 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RegisterCooperativeUpdate(const FName & TaskName,ECooperativeTaskPriority Priority,FOnCooperativeUpdate Callback)
```

Явное объявление · строки 906–906

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583192"></a>

## UE::Editor::DataStorage::ICoreProvider::UnregisterCooperativeUpdate

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 908 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::UnregisterCooperativeUpdate(const FName & TaskName)
```

Явное объявление · строки 908–908

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583193"></a>

## UE::Editor::DataStorage::ICoreProvider::IsAvailable

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 918 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::IsAvailable() const
```

Явное объявление · строки 918–918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583194"></a>

## UE::Editor::DataStorage::ICoreProvider::GetExternalSystemAddress

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 921 · prototype

```
void * UE::Editor::DataStorage::ICoreProvider::GetExternalSystemAddress(UClass * Target)
```

Явное объявление · строки 921–921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583195"></a>

## UE::Editor::DataStorage::ICoreProvider::GetExternalSystem

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 924 · prototype

```
SystemType * UE::Editor::DataStorage::ICoreProvider::GetExternalSystem()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583253)

Комментарий исходника

```
Returns a pointer to the registered external system if found, otherwise null.
```

<a id="sym-1583196"></a>

## UE::Editor::DataStorage::ICoreProvider::SupportsExtension

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 927 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::SupportsExtension(FName Extension) const
```

Явное объявление · строки 927–927

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583197"></a>

## UE::Editor::DataStorage::ICoreProvider::ListExtensions

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 929 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

Явное объявление · строки 929–929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583198"></a>

## UE::Editor::DataStorage::ICoreProvider::AddScopeRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 942 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::AddScopeRow()
```

Явное объявление · строки 942–942

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583199"></a>

## UE::Editor::DataStorage::ICoreProvider::AddScopeRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 944 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::AddScopeRow(FStringView Label)
```

Явное объявление · строки 944–944

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583200"></a>

## UE::Editor::DataStorage::ICoreProvider::AddScopeRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 946 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::AddScopeRow(FStringView Label,RowHandle Parent)
```

Явное объявление · строки 946–946

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583201"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveScopeRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 948 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveScopeRow(RowHandle Row)
```

Явное объявление · строки 948–948

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583202"></a>

## UE::Editor::DataStorage::ICoreProvider::SetParentScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 950 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::SetParentScope(RowHandle Child,RowHandle Parent)
```

Явное объявление · строки 950–950

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583203"></a>

## UE::Editor::DataStorage::ICoreProvider::GetParentScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 952 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::GetParentScope(RowHandle Row)
```

Явное объявление · строки 952–952

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583204"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeDataRaw

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 957 · prototype

```
const void * UE::Editor::DataStorage::ICoreProvider::GetScopeDataRaw(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 957–957

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583205"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeDataVersion

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 964 · prototype

```
Scope::FScopeDataVersion UE::Editor::DataStorage::ICoreProvider::GetScopeDataVersion(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583206"></a>

## UE::Editor::DataStorage::ICoreProvider::SetScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 970 · prototype

```
Scope::FScopeDataVersion UE::Editor::DataStorage::ICoreProvider::SetScopeData(RowHandle Row,const UScriptStruct * ColumnType,ColumnCreationCallbackRef Initializer,ColumnCopyOrMoveCallback Relocator)
```

Явное объявление · строки 970–970

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583207"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 976 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::RemoveScopeData(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583208"></a>

## UE::Editor::DataStorage::ICoreProvider::GetAllVisibleScopeColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 981 · prototype

```
TArray<const UScriptStruct * > UE::Editor::DataStorage::ICoreProvider::GetAllVisibleScopeColumns(RowHandle Row)
```

Явное объявление · строки 981–981

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583209"></a>

## UE::Editor::DataStorage::ICoreProvider::GetRootScope

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 983 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::GetRootScope() const
```

Явное объявление · строки 983–983

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583210"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeHierarchy

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 985 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::ICoreProvider::GetScopeHierarchy()
```

Явное объявление · строки 985–985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583211"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 989 · prototype

```
const T * UE::Editor::DataStorage::ICoreProvider::GetScopeData(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583270)

Комментарий исходника

```
Typed hierarchy-walking lookup from a specific row.
```

<a id="sym-1583212"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeDataVersion

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 992 · prototype

```
Scope::FScopeDataVersion UE::Editor::DataStorage::ICoreProvider::GetScopeDataVersion(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583271)

Комментарий исходника

```
Typed hierarchy-walking version query from a specific row.
```

<a id="sym-1583213"></a>

## UE::Editor::DataStorage::ICoreProvider::SetScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 995 · prototype

```
Scope::FScopeDataVersion UE::Editor::DataStorage::ICoreProvider::SetScopeData(RowHandle Row,T && Data)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583272)

Комментарий исходника

```
Template convenience: set scope data on a specific row.
```

<a id="sym-1583214"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 998 · prototype

```
bool UE::Editor::DataStorage::ICoreProvider::RemoveScopeData(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583275)

Комментарий исходника

```
Template convenience: remove scope data from a specific row.
```

<a id="sym-1583215"></a>

## UE::Editor::DataStorage::ICoreProvider::FindIndexedRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1004 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::FindIndexedRow(IndexHash Index) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583255)

Комментарий исходника

```
@section Deprecated
```

<a id="sym-1583216"></a>

## UE::Editor::DataStorage::ICoreProvider::IndexRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1006 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::IndexRow(IndexHash Index,RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583256)

<a id="sym-1583217"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchIndexRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1008 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchIndexRows(TConstArrayView<TPair<IndexHash,RowHandle>> IndexRowPairs)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583257)

<a id="sym-1583218"></a>

## UE::Editor::DataStorage::ICoreProvider::Reindex

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1010 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::Reindex(IndexHash OriginalIndex,IndexHash NewIndex)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583258)

<a id="sym-1583219"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveIndex

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1012 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveIndex(IndexHash Index)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583259)

<a id="sym-1583220"></a>

## UE::Editor::DataStorage::ICoreProvider::ReindexRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1014 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::ReindexRow(IndexHash OriginalIndex,IndexHash NewIndex,RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583254)

<a id="sym-1583221"></a>

## UE::Editor::DataStorage::ICoreProvider::LookupMappedRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1017 · prototype

```
RowHandle UE::Editor::DataStorage::ICoreProvider::LookupMappedRow(const FMapKeyView & Key) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583260)

<a id="sym-1583222"></a>

## UE::Editor::DataStorage::ICoreProvider::MapRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1019 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::MapRow(FMapKey Key,RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583261)

<a id="sym-1583223"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchMapRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1021 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::BatchMapRows(TArrayView<TPair<FMapKey,RowHandle>> MapRowPairs)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583262)

<a id="sym-1583224"></a>

## UE::Editor::DataStorage::ICoreProvider::RemapRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1023 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemapRow(const FMapKeyView & OriginalKey,FMapKey NewKey)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583263)

<a id="sym-1583225"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveRowMapping

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1025 · prototype

```
void UE::Editor::DataStorage::ICoreProvider::RemoveRowMapping(const FMapKeyView & Key)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583264)

<a id="sym-1583226"></a>

## UE::Editor::DataStorage::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1028 · function

```
UE::Editor::DataStorage::ENUM_CLASS_FLAGS(ICoreProvider::EFilterOptions) const
```

Границы Ctags · строки 1028–1036

```
1035 Возвращает static_cast<const FactoryT*>(FindFactory(FactoryT::StaticClass()))
```

<a id="sym-1583227"></a>

## UE::Editor::DataStorage::ICoreProvider::FindFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1039 · function

```
FactoryT * UE::Editor::DataStorage::ICoreProvider::FindFactory()
```

AST · строки 1039–1042

```
1041 Возвращает static_cast<FactoryT*>(FindFactory(FactoryT::StaticClass()))
```

<a id="sym-1583228"></a>

## UE::Editor::DataStorage::ICoreProvider::FilterRowsBy

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1045 · function

```
void UE::Editor::DataStorage::ICoreProvider::FilterRowsBy(FRowHandleArray & Result,FRowHandleArrayView Input,EFilterOptions Options,FilterFunction && Filter) const
```

AST · строки 1045–1048

```
1047 Вызывает FilterRowsBy(Result, Input, Options, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(Filter)))
```

<a id="sym-1583229"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1051 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row)
```

AST · строки 1051–1054

```
1053 Вызывает AddColumn(Row, Column::StaticStruct())
```

<a id="sym-1583230"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1057 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row)
```

AST · строки 1057–1060

```
1059 Вызывает RemoveColumn(Row, Column::StaticStruct())
```

<a id="sym-1583231"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1063 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumns(RowHandle Row)
```

AST · строки 1063–1066

```
1065 Вызывает AddColumns(Row, { Columns::StaticStruct()...})
```

<a id="sym-1583232"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1069 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Tag,const FName & Value)
```

Границы Ctags · строки 1069–1072

```
1071 Вызывает AddColumn(Row, FValueTag(Tag), Value)
```

<a id="sym-1583233"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1075 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const FName & Tag)
```

Границы Ctags · строки 1075–1079

```
1077 Объявляет — using namespace UE::Editor::DataStorage;
1078 Вызывает RemoveColumn(Row, FValueTag(Tag))
```

<a id="sym-1583234"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1082 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row,const FName & Identifier)
```

AST · строки 1082–1085

```
1084 Вызывает RemoveColumn(Row, FindDynamicColumnType<DynamicColumnTemplate>(Identifier))
```

<a id="sym-1583235"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1088 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,EnumT Value)
```

AST · строки 1088–1096

```
1090 Объявляет — const UEnum* Enum = StaticEnum<EnumT>();
1091 Объявляет — const FName ValueAsFName = *Enum->GetNameStringByValue(static_cast<int64>(Value));
1092 Если (ValueAsFName != NAME_None)
1094   Вызывает AddColumn(Row, FValueTag(Enum->GetFName()), ValueAsFName)
```

<a id="sym-1583236"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveAllRowsWith

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1099 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveAllRowsWith()
```

AST · строки 1099–1102

```
1101 Вызывает RemoveAllRowsWithColumns({ Columns::StaticStruct()... })
```

<a id="sym-1583237"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1105 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row)
```

AST · строки 1105–1108

```
1107 Вызывает AddColumn<EnumT>(Row, Value)
```

<a id="sym-1583238"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1111 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Identifier)
```

AST · строки 1111–1120

```
1113 Объявляет — const FDynamicColumnDescription Description { .TemplateType = DynamicColumnTemplate::StaticStruct(), .Identifier = Identifier };
1118 Объявляет — const UScriptStruct* StructInfo = GenerateDynamicColumn(Description);
1119 Вызывает AddColumn(Row, StructInfo)
```

<a id="sym-1583239"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1123 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,const FName & Identifier,DynamicColumnTemplate && TemplateInstance)
```

AST · строки 1123–1155

```
1125 Объявляет — const FDynamicColumnDescription Description { .TemplateType = DynamicColumnTemplate::StaticStruct(), .Identifier = Identifier };
1130 Объявляет — const UScriptStruct* StructInfo = GenerateDynamicColumn(Description);
1131 Вызывает AddColumnData(Row, StructInfo, [&TemplateInstance](void* ColumnData, const UScriptStruct&) { if constexpr (std::is_move_constructible_v<DynamicColumnTemplate>) { new(ColumnData) DynamicColumnTemplate(MoveTemp(TemplateInstance)); } else { new(ColumnData) DynamicColumnTemplate(TemplateInstance); } }, [](const UScriptStruct&, void* Destination, void* Source) { if constexpr (std::is_move_assignable_v<DynamicColumnTemplate>) { *static_cast<DynamicColumnTemplate*>(Destination) = MoveTemp(*static_cast<DynamicColumnTemplate*>(Source)); } else { *static_cast<DynamicColumnTemplate*>(Destination) = *static_cast<DynamicColumnTemplate*>(Source); } })
```

<a id="sym-1583240"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80102

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1133 · function

```
UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80102(void* ColumnData, const UScriptStruct&)
```

Лямбда AST · строки 1133–1142

```
1132 Захват лямбды — [&TemplateInstance]
1134 Если (std::is_move_constructible_v<DynamicColumnTemplate>)
1136   Операция — new(ColumnData) DynamicColumnTemplate(MoveTemp(TemplateInstance))
1138 Иначе
1140   Операция — new(ColumnData) DynamicColumnTemplate(TemplateInstance)
```

<a id="sym-1583241"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80202

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1144 · function

```
UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80202(const UScriptStruct&, void* Destination, void* Source)
```

Лямбда AST · строки 1144–1153

```
1143 Захват лямбды — []
1145 Если (std::is_move_assignable_v<DynamicColumnTemplate>)
1147   Записывает в *static_cast<DynamicColumnTemplate*>(Destination) значение MoveTemp(*static_cast<DynamicColumnTemplate*>(Source))
1149 Иначе
1151   Записывает в *static_cast<DynamicColumnTemplate*>(Destination) значение *static_cast<DynamicColumnTemplate*>(Source)
```

<a id="sym-1583242"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1158 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumn(RowHandle Row)
```

AST · строки 1158–1162

```
1160 Объявляет — const UEnum* Enum = StaticEnum<EnumT>();
1161 Вызывает RemoveColumn(Row, FValueTag(Enum->GetFName()))
```

<a id="sym-1583243"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1165 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveColumns(RowHandle Row)
```

AST · строки 1165–1168

```
1167 Вызывает RemoveColumns(Row, { Columns::StaticStruct()...})
```

<a id="sym-1583244"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1171 · function

```
void UE::Editor::DataStorage::ICoreProvider::AddColumn(RowHandle Row,ColumnType && Column)
```

AST · строки 1171–1196

```
1173 Вызывает AddColumnData(Row, ColumnType::StaticStruct(), [&Column](void* ColumnData, const UScriptStruct&) { if constexpr (std::is_move_constructible_v<ColumnType>) { new(ColumnData) ColumnType(MoveTemp(Column)); } else { new(ColumnData) ColumnType(Column); } }, [](const UScriptStruct&, void* Destination, void* Source) { if constexpr (std::is_move_assignable_v<ColumnType>) { *reinterpret_cast<ColumnType*>(Destination) = MoveTemp(*reinterpret_cast<ColumnType*>(Source)); } else { *reinterpret_cast<ColumnType*>(Destination) = *reinterpret_cast<ColumnType*>(Source); } })
```

<a id="sym-1583245"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80302

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1175 · function

```
UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80302(void* ColumnData, const UScriptStruct&)
```

Лямбда AST · строки 1175–1184

```
1174 Захват лямбды — [&Column]
1176 Если (std::is_move_constructible_v<ColumnType>)
1178   Операция — new(ColumnData) ColumnType(MoveTemp(Column))
1180 Иначе
1182   Операция — new(ColumnData) ColumnType(Column)
```

<a id="sym-1583246"></a>

## UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80402

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1186 · function

```
UE::Editor::DataStorage::ICoreProvider::AddColumn::__anon6ca8c2b80402(const UScriptStruct&, void* Destination, void* Source)
```

Лямбда AST · строки 1186–1195

```
1185 Захват лямбды — []
1187 Если (std::is_move_assignable_v<ColumnType>)
1189   Записывает в *reinterpret_cast<ColumnType*>(Destination) значение MoveTemp(*reinterpret_cast<ColumnType*>(Source))
1191 Иначе
1193   Записывает в *reinterpret_cast<ColumnType*>(Destination) значение *reinterpret_cast<ColumnType*>(Source)
```

<a id="sym-1583247"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1199 · function

```
ColumnType * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row)
```

AST · строки 1199–1202

```
1201 Возвращает reinterpret_cast<ColumnType*>(GetColumnData(Row, ColumnType::StaticStruct()))
```

<a id="sym-1583248"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1205 · function

```
const ColumnType * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row) const
```

AST · строки 1205–1208

```
1207 Возвращает reinterpret_cast<const ColumnType*>(GetColumnData(Row, ColumnType::StaticStruct()))
```

<a id="sym-1583249"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1211 · function

```
DynamicColumnTemplate * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row,const FName & Identifier)
```

AST · строки 1211–1224

```
1213 Объявляет — const FDynamicColumnDescription Description { .TemplateType = DynamicColumnTemplate::StaticStruct(), .Identifier = Identifier };
1218 Объявляет — const UScriptStruct* StructInfo = GenerateDynamicColumn(Description);
1219 Если (StructInfo)
1221   Возвращает static_cast<DynamicColumnTemplate*>(GetColumnData(Row, StructInfo))
1223 Возвращает nullptr
```

<a id="sym-1583250"></a>

## UE::Editor::DataStorage::ICoreProvider::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1227 · function

```
const DynamicColumnTemplate * UE::Editor::DataStorage::ICoreProvider::GetColumn(RowHandle Row,const FName & Identifier) const
```

AST · строки 1227–1234

```
1229 Если (const UScriptStruct* StructInfo = FindDynamicColumnType<DynamicColumnTemplate>(Identifier))
1231   Возвращает static_cast<const DynamicColumnTemplate*>(GetColumnData(Row, StructInfo))
1233 Возвращает nullptr
```

<a id="sym-1583251"></a>

## UE::Editor::DataStorage::ICoreProvider::HasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1237 · function

```
bool UE::Editor::DataStorage::ICoreProvider::HasColumns(RowHandle Row) const
```

AST · строки 1237–1240

```
1239 Возвращает HasColumns(Row, TConstArrayView<const UScriptStruct*>({ ColumnType::StaticStruct()... }))
```

<a id="sym-1583252"></a>

## UE::Editor::DataStorage::ICoreProvider::HasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1243 · function

```
bool UE::Editor::DataStorage::ICoreProvider::HasColumns(RowHandle Row,const ColumnTypes &...Columns) const
```

AST · строки 1243–1270

```
1245 Объявляет — TArray<const UScriptStruct*, TInlineAllocator<sizeof...(ColumnTypes)>> TypeInfo;
1246 Вызывает TypeInfo.Reserve(sizeof...(ColumnTypes))
1248 Объявляет — auto GetType = [this, &TypeInfo]<Queries::TColumnDescType ColumnType>(const ColumnType& Column) -> bool { const UScriptStruct* BaseColumnType = Column.TypeInfo.Get(); const UScriptStruct* Result = Column.Identifier.IsNone() ? BaseColumnType : (BaseColumnType ? FindDynamicColumnType(*BaseColumnType, Column.Identifier) : nullptr); if (Result) { TypeInfo.Add(Result); return true; } else { return false; } };
1265 Если (!(GetType(Columns) && ...))
1267   Возвращает false
1269 Возвращает HasColumns(Row, TConstArrayView<const UScriptStruct*>(TypeInfo))
```

<a id="sym-1583253"></a>

## UE::Editor::DataStorage::ICoreProvider::GetExternalSystem

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1273 · function

```
SystemType * UE::Editor::DataStorage::ICoreProvider::GetExternalSystem()
```

AST · строки 1273–1276

```
1275 Возвращает reinterpret_cast<SystemType*>(GetExternalSystemAddress(SystemType::StaticClass()))
```

<a id="sym-1583254"></a>

## UE::Editor::DataStorage::ICoreProvider::ReindexRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1278 · function

```
void UE::Editor::DataStorage::ICoreProvider::ReindexRow(IndexHash OriginalIndex,IndexHash NewIndex,RowHandle Row)
```

AST · строки 1278–1282

```
1281 Вызывает RemapRow(NAME_None, FMapKeyView(OriginalIndex), FMapKey(NewIndex))
```

<a id="sym-1583255"></a>

## UE::Editor::DataStorage::ICoreProvider::FindIndexedRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1284 · function

```
RowHandle UE::Editor::DataStorage::ICoreProvider::FindIndexedRow(IndexHash Index) const
```

AST · строки 1284–1287

```
1286 Возвращает LookupMappedRow(NAME_None, FMapKeyView(Index))
```

<a id="sym-1583256"></a>

## UE::Editor::DataStorage::ICoreProvider::IndexRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1289 · function

```
void UE::Editor::DataStorage::ICoreProvider::IndexRow(IndexHash Index,RowHandle Row)
```

AST · строки 1289–1292

```
1291 Вызывает MapRow(NAME_None, FMapKey(Index), Row)
```

<a id="sym-1583257"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchIndexRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1294 · function

```
void UE::Editor::DataStorage::ICoreProvider::BatchIndexRows(TConstArrayView<TPair<IndexHash,RowHandle>> IndexRowPairs)
```

AST · строки 1294–1300

```
1296 Перебор — for (const TPair<IndexHash, RowHandle>& Pair : IndexRowPairs)
1298   Вызывает MapRow(NAME_None, FMapKey(Pair.Key), Pair.Value)
```

<a id="sym-1583258"></a>

## UE::Editor::DataStorage::ICoreProvider::Reindex

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1302 · function

```
void UE::Editor::DataStorage::ICoreProvider::Reindex(IndexHash OriginalIndex,IndexHash NewIndex)
```

AST · строки 1302–1305

```
1304 Вызывает RemapRow(NAME_None, FMapKeyView(OriginalIndex), FMapKey(NewIndex))
```

<a id="sym-1583259"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveIndex

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1307 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveIndex(IndexHash Index)
```

AST · строки 1307–1310

```
1309 Вызывает RemoveRowMapping(NAME_None, FMapKeyView(Index))
```

<a id="sym-1583260"></a>

## UE::Editor::DataStorage::ICoreProvider::LookupMappedRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1312 · function

```
RowHandle UE::Editor::DataStorage::ICoreProvider::LookupMappedRow(const FMapKeyView & Key) const
```

Возвращает результат LookupMappedRow с аргументами NAME_None, Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1312–1315

```
1314 Возвращает LookupMappedRow(NAME_None, Key)
```

<a id="sym-1583261"></a>

## UE::Editor::DataStorage::ICoreProvider::MapRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1317 · function

```
void UE::Editor::DataStorage::ICoreProvider::MapRow(FMapKey Key,RowHandle Row)
```

Передаёт управление MapRow с аргументами NAME_None, Key, Row. Сам вызов записан как отдельная инструкция.

AST · строки 1317–1320

```
1319 Вызывает MapRow(NAME_None, Key, Row)
```

<a id="sym-1583262"></a>

## UE::Editor::DataStorage::ICoreProvider::BatchMapRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1322 · function

```
void UE::Editor::DataStorage::ICoreProvider::BatchMapRows(TArrayView<TPair<FMapKey,RowHandle>> MapRowPairs)
```

Передаёт управление BatchMapRows с аргументами NAME_None, MapRowPairs. Сам вызов записан как отдельная инструкция.

AST · строки 1322–1325

```
1324 Вызывает BatchMapRows(NAME_None, MapRowPairs)
```

<a id="sym-1583263"></a>

## UE::Editor::DataStorage::ICoreProvider::RemapRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1327 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemapRow(const FMapKeyView & OriginalKey,FMapKey NewKey)
```

Передаёт управление RemapRow с аргументами NAME_None, OriginalKey, NewKey. Сам вызов записан как отдельная инструкция.

AST · строки 1327–1330

```
1329 Вызывает RemapRow(NAME_None, OriginalKey, NewKey)
```

<a id="sym-1583264"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveRowMapping

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1332 · function

```
void UE::Editor::DataStorage::ICoreProvider::RemoveRowMapping(const FMapKeyView & Key)
```

Передаёт управление RemoveRowMapping с аргументами NAME_None, Key. Сам вызов записан как отдельная инструкция.

AST · строки 1332–1335

```
1334 Вызывает RemoveRowMapping(NAME_None, Key)
```

<a id="sym-1583265"></a>

## UE::Editor::DataStorage::ICoreProvider::ForEachDynamicColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1338 · function

```
void UE::Editor::DataStorage::ICoreProvider::ForEachDynamicColumn(TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

AST · строки 1338–1341

```
1340 Вызывает ForEachDynamicColumn(DynamicColumnTemplateType::StaticStruct(), Callback)
```

<a id="sym-1583266"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1344 · function

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Function && Callback)
```

AST · строки 1344–1347

```
1346 Возвращает RunQuery(Query, Flags, Queries::BuildQueryFunction<void>(Forward<Function>(Callback)))
```

<a id="sym-1583267"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1350 · function

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Queries::TResult<ResultType> & Result,Function && Callback)
```

AST · строки 1350–1353

```
1352 Возвращает RunQuery(Query, Flags, Queries::BuildQueryFunction(Result, Forward<Function>(Callback)))
```

<a id="sym-1583268"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1356 · function

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Function && Callback) const
```

AST · строки 1356–1359

```
1358 Возвращает RunQuery(Query, Flags, Queries::BuildConstQueryFunction<void>(Forward<Function>(Callback)))
```

<a id="sym-1583269"></a>

## UE::Editor::DataStorage::ICoreProvider::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1362 · function

```
FQueryResult UE::Editor::DataStorage::ICoreProvider::RunQuery(QueryHandle Query,ERunQueryFlags Flags,Queries::TResult<ResultType> & Result,Function && Callback) const
```

AST · строки 1362–1365

```
1364 Возвращает RunQuery(Query, Flags, Queries::BuildConstQueryFunction(Result, Forward<Function>(Callback)))
```

<a id="sym-1583270"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1370 · function

```
const T * UE::Editor::DataStorage::ICoreProvider::GetScopeData(RowHandle Row)
```

AST · строки 1370–1373

```
1372 Возвращает static_cast<const T*>(GetScopeDataRaw(Row, T::StaticStruct()))
```

<a id="sym-1583271"></a>

## UE::Editor::DataStorage::ICoreProvider::GetScopeDataVersion

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1376 · function

```
Scope::FScopeDataVersion UE::Editor::DataStorage::ICoreProvider::GetScopeDataVersion(RowHandle Row)
```

AST · строки 1376–1379

```
1378 Возвращает GetScopeDataVersion(Row, T::StaticStruct())
```

<a id="sym-1583272"></a>

## UE::Editor::DataStorage::ICoreProvider::SetScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1382 · function

```
Scope::FScopeDataVersion UE::Editor::DataStorage::ICoreProvider::SetScopeData(RowHandle Row,T && Data)
```

AST · строки 1382–1407

```
1384 Возвращает SetScopeData(Row, T::StaticStruct(), [&Data](void* ColumnData, const UScriptStruct&) { if constexpr (std::is_move_constructible_v<T>) { new(ColumnData) T(MoveTemp(Data)); } else { new(ColumnData) T(Data); } }, [](const UScriptStruct&, void* Destination, void* Source) { if constexpr (std::is_move_assignable_v<T>) { *static_cast<T*>(Destination) = MoveTemp(*static_cast<T*>(Source)); } else { *static_cast<T*>(Destination) = *static_cast<T*>(Source); } })
```

<a id="sym-1583273"></a>

## UE::Editor::DataStorage::ICoreProvider::SetScopeData::__anon6ca8c2b80502

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1386 · function

```
UE::Editor::DataStorage::ICoreProvider::SetScopeData::__anon6ca8c2b80502(void* ColumnData, const UScriptStruct&)
```

Лямбда AST · строки 1386–1395

```
1385 Захват лямбды — [&Data]
1387 Если (std::is_move_constructible_v<T>)
1389   Операция — new(ColumnData) T(MoveTemp(Data))
1391 Иначе
1393   Операция — new(ColumnData) T(Data)
```

<a id="sym-1583274"></a>

## UE::Editor::DataStorage::ICoreProvider::SetScopeData::__anon6ca8c2b80602

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1397 · function

```
UE::Editor::DataStorage::ICoreProvider::SetScopeData::__anon6ca8c2b80602(const UScriptStruct&, void* Destination, void* Source)
```

Лямбда AST · строки 1397–1406

```
1396 Захват лямбды — []
1398 Если (std::is_move_assignable_v<T>)
1400   Записывает в *static_cast<T*>(Destination) значение MoveTemp(*static_cast<T*>(Source))
1402 Иначе
1404   Записывает в *static_cast<T*>(Destination) значение *static_cast<T*>(Source)
```

<a id="sym-1583275"></a>

## UE::Editor::DataStorage::ICoreProvider::RemoveScopeData

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageInterface.h, строка 1410 · function

```
bool UE::Editor::DataStorage::ICoreProvider::RemoveScopeData(RowHandle Row)
```

AST · строки 1410–1413

```
1412 Возвращает RemoveScopeData(Row, T::StaticStruct())
```

<a id="sym-1583276"></a>

## FTedsWidgetConstructorBase::FTedsWidgetConstructorBase

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 43 · prototype

```
FTedsWidgetConstructorBase::FTedsWidgetConstructorBase(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581432)

<a id="sym-1583277"></a>

## FTedsWidgetConstructorBase::FTedsWidgetConstructorBase

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 44 · function

```
FTedsWidgetConstructorBase::FTedsWidgetConstructorBase(EForceInit)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1583278"></a>

## FTedsWidgetConstructorBase::~FTedsWidgetConstructorBase

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 45 · prototype

```
FTedsWidgetConstructorBase::~FTedsWidgetConstructorBase()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583279"></a>

## FTedsWidgetConstructorBase::Initialize

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 48 · prototype

```
bool FTedsWidgetConstructorBase::Initialize(const UE::Editor::DataStorage::FMetaDataView & InArguments,TArray<TWeakObjectPtr<const UScriptStruct>> InMatchedColumnTypes,UE::Editor::DataStorage::RowHandle FactoryRowHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581433)

Комментарий исходника

```
Initializes a new constructor based on the provided arguments.
```

<a id="sym-1583280"></a>

## FTedsWidgetConstructorBase::GetTypeInfo

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 52 · prototype

```
const UScriptStruct * FTedsWidgetConstructorBase::GetTypeInfo() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581435)

Комментарий исходника

```
Retrieves the type information for the constructor type.
```

<a id="sym-1583281"></a>

## FTedsWidgetConstructorBase::GetMatchedColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 54 · prototype

```
const TArray<TWeakObjectPtr<const UScriptStruct>> & FTedsWidgetConstructorBase::GetMatchedColumns() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581436)

Комментарий исходника

```
Retrieves the columns, if any, that were matched to this constructor when it was created.
```

<a id="sym-1583282"></a>

## FTedsWidgetConstructorBase::GetQueryConditions

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 57 · prototype

```
const UE::Editor::DataStorage::Queries::FConditions * FTedsWidgetConstructorBase::GetQueryConditions(const UE::Editor::DataStorage::ICoreProvider * Storage) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581437)

Комментарий исходника

```
Retrieves the query conditions that need to match for this widget constructor to produce a widget.
```

<a id="sym-1583283"></a>

## FTedsWidgetConstructorBase::Initialize_Internal

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 60 · prototype

```
bool FTedsWidgetConstructorBase::Initialize_Internal(const UE::Editor::DataStorage::FMetaDataView & InArguments,TArray<TWeakObjectPtr<const UScriptStruct>> InMatchedColumnTypes)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581434)

<a id="sym-1583284"></a>

## FTypedElementWidgetConstructor::FTypedElementWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 101 · prototype

```
FTypedElementWidgetConstructor::FTypedElementWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581438)

<a id="sym-1583285"></a>

## FTypedElementWidgetConstructor::FTypedElementWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 102 · function

```
FTypedElementWidgetConstructor::FTypedElementWidgetConstructor(EForceInit)
```

AST · строки 102–102

```
102 Инициализирует — : FTedsWidgetConstructorBase(ForceInit)
102 Пустое тело функции.
```

<a id="sym-1583286"></a>

## FTypedElementWidgetConstructor::~FTypedElementWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 104 · prototype

```
FTypedElementWidgetConstructor::~FTypedElementWidgetConstructor()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583287"></a>

## FTypedElementWidgetConstructor::GetAdditionalColumnsList

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 107 · prototype

```
TConstArrayView<const UScriptStruct * > FTypedElementWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581439)

Комментарий исходника

```
Returns a list of additional columns the widget requires to be added to its rows.
```

<a id="sym-1583288"></a>

## FTypedElementWidgetConstructor::CreateWidgetDisplayNameText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 118 · prototype

```
FText FTypedElementWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581441)

Комментарий исходника

```
Returns an FText of the friendly name for the data the created widget represents.
By default the associated column is used. If there are multiple columns associated with the constructor
the default implementation will attempt to find the longest common starting string for all the columns.
Individual widget constructors can override this function with a name specific to them.

If no row is specified, it will default to an InvalidRowHandle, assuming that we are asking for a display 
name for the whole widget and not a specific instance.
```

<a id="sym-1583289"></a>

## FTypedElementWidgetConstructor::ConstructFinalWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 129 · prototype

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::ConstructFinalWidget(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581442)

Комментарий исходника

```
Calls Construct() to create the internal widget, and then stores it in a container before returning.
In most cases you want to call this to first create the initial TEDS widget, to ensure the internal widget is
automatically created/destroyed if the row matches/unmatches the required columns.

Construct() can be called later to (re)create the internal widget if ever required.
@see Construct
```

<a id="sym-1583290"></a>

## FTypedElementWidgetConstructor::Construct

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 142 · prototype

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::Construct(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581443)

Комментарий исходника

```
Constructs the widget according to the provided information. Information is collected by calling
the below functions CreateWidget and AddColumns. It's recommended to overload those
functions to build widgets according to a standard recipe and to reduce the amount of code needed.
If a complexer situation is called for this function can also be directly overwritten.
In most cases, you want to call ConstructFinalWidget to create the actual widget.
```

<a id="sym-1583291"></a>

## FTypedElementWidgetConstructor::ConstructColumnSorters

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 154 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FTypedElementWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581444)

Комментарий исходника

```
Constructs a list of classes that are used to sort the rows with the column(s) associated with this widget constructor. 
If this widget constructor is used to create multiple widgets, for instance when used in a column of a grid view, these sorters can
be used to order the rows in a logical order described by the sorter. A widget constructor can provide multiple constructors which will
allow the same list of rows to be sorted in different orders.
```

<a id="sym-1583292"></a>

## FTypedElementWidgetConstructor::ConstructColumnSearchers

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 164 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FTypedElementWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581446)

Комментарий исходника

```
Constructs a list of classes that are used to convert the column data into a searchable string on the rows with the column(s)
associated with this widget constructor. A widget constructor can provide multiple searching constructors which will
allow the same list of rows to be searched in different ways.
```

<a id="sym-1583293"></a>

## FTypedElementWidgetConstructor::GetWidgetFactoryRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 172 · prototype

```
UE::Editor::DataStorage::RowHandle FTypedElementWidgetConstructor::GetWidgetFactoryRow() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581456)

Комментарий исходника

```
Helper function to get the row containing the widget factory this constructor was factoried from
```

<a id="sym-1583294"></a>

## FTypedElementWidgetConstructor::CreateWidgetDisplayName

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 185 · prototype

```
FString FTypedElementWidgetConstructor::CreateWidgetDisplayName(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581440)

Комментарий исходника

```
Returns a friendly name for the data the created widget represents.
By default the associated column is used. If there are multiple columns associated with the constructor
the default implementation will attempt to find the longest common starting string for all the columns.
Individual widget constructors can override this function with a name specific to them.
```

<a id="sym-1583295"></a>

## FTypedElementWidgetConstructor::Initialize

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 194 · prototype

```
bool FTypedElementWidgetConstructor::Initialize(const UE::Editor::DataStorage::FMetaDataView & InArguments,TArray<TWeakObjectPtr<const UScriptStruct>> InMatchedColumnTypes,const UE::Editor::DataStorage::Queries::FConditions & InQueryConditions)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581457)

Комментарий исходника

```
Initializes a new constructor based on the provided arguments..
```

<a id="sym-1583296"></a>

## FTypedElementWidgetConstructor::GetQueryConditions

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 199 · prototype

```
const UE::Editor::DataStorage::Queries::FConditions * FTypedElementWidgetConstructor::GetQueryConditions() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581458)

Комментарий исходника

```
Retrieves the query conditions that need to match for this widget constructor to produce a widget.
```

<a id="sym-1583297"></a>

## FTypedElementWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 203 · prototype

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581448)

Комментарий исходника

```
Create a new instance of the target widget. This is a required function.
```

<a id="sym-1583298"></a>

## FTypedElementWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 205 · prototype

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581449)

Комментарий исходника

```
Create a new instance of the target widget. This is a required function.
```

<a id="sym-1583299"></a>

## FTypedElementWidgetConstructor::SetColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 212 · prototype

```
bool FTypedElementWidgetConstructor::SetColumns(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581450)

Комментарий исходника

```
Set any values in columns if needed. The columns provided through GetAdditionalColumnsList() will have already been created.
```

<a id="sym-1583300"></a>

## FTypedElementWidgetConstructor::DescribeColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 215 · prototype

```
FText FTypedElementWidgetConstructor::DescribeColumnType(const UScriptStruct * ColumnType) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581451)

Комментарий исходника

```
Creates a (friendly) name for the provided column type.
```

<a id="sym-1583301"></a>

## FTypedElementWidgetConstructor::FinalizeWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 221 · prototype

```
bool FTypedElementWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581452)

Комментарий исходника

```
Last opportunity to configure anything in the widget or the row. This step can be needed to initialize widgets with data stored
in columns.
```

<a id="sym-1583302"></a>

## FTypedElementWidgetConstructor::AddDefaultWidgetColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 228 · prototype

```
void FTypedElementWidgetConstructor::AddDefaultWidgetColumns(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581453)

Комментарий исходника

```
Add the default misc columns we want a widget row to have.
```

<a id="sym-1583303"></a>

## FTypedElementWidgetConstructor::GetTargetRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 234 · prototype

```
UE::Editor::DataStorage::RowHandle FTypedElementWidgetConstructor::GetTargetRow(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle WidgetRow) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581454)

Комментарий исходника

```
Helper function to get the actual target row with the data the widget is operating on (if applicable). Returns InvalidRowHandle if there is no
target row
```

<a id="sym-1583304"></a>

## FTypedElementWidgetConstructor::ForAllColumnTypes

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 240 · prototype

```
void FTypedElementWidgetConstructor::ForAllColumnTypes(TFunctionRef<void (TNotNull<const UScriptStruct * >)> Function) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581455)

Комментарий исходника

```
Helper function to perform a function on all column types for this widget (includes matched dynamic templates)
```

<a id="sym-1583305"></a>

## FSimpleWidgetConstructor::FSimpleWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 253 · prototype

```
FSimpleWidgetConstructor::FSimpleWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581459)

Комментарий исходника

```
Call this constructor with StaticStruct() on your derived class to pass in the type information
```

<a id="sym-1583306"></a>

## FSimpleWidgetConstructor::FSimpleWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 255 · function

```
FSimpleWidgetConstructor::FSimpleWidgetConstructor()
```

AST · строки 255–255

```
255 Инициализирует — : Super(StaticStruct())
255 Пустое тело функции.
```

<a id="sym-1583307"></a>

## FSimpleWidgetConstructor::~FSimpleWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 257 · prototype

```
FSimpleWidgetConstructor::~FSimpleWidgetConstructor()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583308"></a>

## FSimpleWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 269 · prototype

```
TSharedPtr<SWidget> FSimpleWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581460)

Комментарий исходника

```
Required function to create the actual widget instance.

@param DataStorage A pointer to the TEDS data storage interface
@param DataStorageUi A pointer to the TEDS data storage UI interface
@param TargetRow The row for the actual data this widget is being created for (can be InvalidRowHandle if there is no target row attached to this widget)
@param WidgetRow The row that contains information about the widget itself
@param Arguments Any metadata arguments that were specified
@return The actual widget instance
```

<a id="sym-1583309"></a>

## FSimpleWidgetConstructor::SetColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 283 · prototype

```
bool FSimpleWidgetConstructor::SetColumns(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle WidgetRow)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581461)

Комментарий исходника

```
Override this function to add any columns to the WidgetRow before CreateWidget is called

@param DataStorage A pointer to the TEDS data storage interface
@param WidgetRow The row that contains information about the widget itself
@return Whether any columns were added
```

<a id="sym-1583310"></a>

## FSimpleWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 288 · prototype

```
TSharedPtr<SWidget> FSimpleWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581462)

Комментарий исходника

```
Old CreateWidget overload that exists for backwards compatibility, you should use the overload that provides the row instead
```

<a id="sym-1583311"></a>

## FSimpleWidgetConstructor::FinalizeWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 293 · prototype

```
bool FSimpleWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581463)

Комментарий исходника

```
Old function in the widget creation pipeline that isn't used anymore. All your logic should go in CreateWidget() itself
```

<a id="sym-1583312"></a>

## FSimpleWidgetConstructor::Construct

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 302 · prototype

```
TSharedPtr<SWidget> FSimpleWidgetConstructor::Construct(UE::Editor::DataStorage::RowHandle WidgetRow,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581464)

Комментарий исходника

```
Helper function to call SetColumns() and CreateWidget(), you should not need to override this for simple widget constructors
```

<a id="sym-1583313"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 385 · prototype

```
UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo(const FName & InNamespace,const FName & InName,const FName & InFrame,EPurposeType InPurposeType=EPurposeType::UniqueByNameAndColumn,const FText & InDescription=FText::GetEmpty (),const FPurposeID & InParent=FPurposeID ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581465)

Комментарий исходника

```
Default constructor for FPurposeInfo, the members with a default value are optional when you only need an FPurposeInfo to look up FPurposeID
```

<a id="sym-1583314"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 390 · prototype

```
UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo(const FName & InLegacyPurposeName,EPurposeType InPurposeType,const FText & InDescription,const FPurposeID & InParent=FPurposeID ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581466)

Комментарий исходника

```
Create an FPurposeInfo struct using a legacy purpose name to parse it as Namespace.Name.Frame (e.g "SceneOutliner.Cell.Large")
```

<a id="sym-1583315"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 394 · prototype

```
UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo(const FWidgetPurposeNameColumn & WidgetPurposeNameColumn)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581467)

Комментарий исходника

```
Create an FPurposeInfo struct using FWidgetPurposeNameColumn
```

<a id="sym-1583316"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::GeneratePurposeID

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 397 · prototype

```
FPurposeID UE::Editor::DataStorage::IUiProvider::FPurposeInfo::GeneratePurposeID() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581468)

Комментарий исходника

```
Convert this PurposeInfo to a PurposeID that can be used to look up the purpose row
```

<a id="sym-1583317"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::ToString

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 400 · prototype

```
FName UE::Editor::DataStorage::IUiProvider::FPurposeInfo::ToString() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581469)

Комментарий исходника

```
Convert this PurposeInfo to a human-readable name in the legacy format ("Namespace.Name.Frame")
```

<a id="sym-1583318"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetPurpose

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 428 · prototype

```
RowHandle UE::Editor::DataStorage::IUiProvider::RegisterWidgetPurpose(const FPurposeInfo & InPurposeInfo)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583319"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetPurpose

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 436 · prototype

```
RowHandle UE::Editor::DataStorage::IUiProvider::RegisterWidgetPurpose(const FPurposeID & PurposeID,const FPurposeInfo & InPurposeInfo)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583320"></a>

## UE::Editor::DataStorage::IUiProvider::FindPurpose

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 439 · prototype

```
RowHandle UE::Editor::DataStorage::IUiProvider::FindPurpose(const FPurposeID & PurposeID) const
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583321"></a>

## UE::Editor::DataStorage::IUiProvider::ListWidgetPurposes

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 442 · prototype

```
void UE::Editor::DataStorage::IUiProvider::ListWidgetPurposes(const WidgetPurposeCallback & Callback) const
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583322"></a>

## UE::Editor::DataStorage::IUiProvider::GetDefaultWidgetPurposeID

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 446 · prototype

```
FPurposeID UE::Editor::DataStorage::IUiProvider::GetDefaultWidgetPurposeID() const
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583323"></a>

## UE::Editor::DataStorage::IUiProvider::GetGeneralWidgetPurposeID

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 449 · prototype

```
FPurposeID UE::Editor::DataStorage::IUiProvider::GetGeneralWidgetPurposeID() const
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583324"></a>

## UE::Editor::DataStorage::IUiProvider::GetWidgetPurposeHierarchyHandle

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 452 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::IUiProvider::GetWidgetPurposeHierarchyHandle() const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583325"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 469 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow,const UScriptStruct * Constructor)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583326"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 479 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583365)

Комментарий исходника

```
Registers a widget factory that will be called when the purpose it's registered under is requested.
This version registers a generic type. Construction using these are typically cheaper as they can avoid
copying the Constructor and take up less memory. The downside is that they can't store additional configuration
options. If the purpose has not been registered the factory will not be recorded and a warning will be printed.
If registration is successful true will be returned otherwise false.
```

<a id="sym-1583327"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 489 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow,const UScriptStruct * Constructor,Queries::FConditions Columns)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583328"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 501 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow,Queries::FConditions Columns)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583367)

Комментарий исходника

```
Registers a widget factory that will be called when the purpose it's registered under is requested.
This version registers a generic type. Construction using these are typically cheaper as they can avoid
copying the Constructor and take up less memory. The downside is that they can't store additional configuration
options. If the purpose has not been registered the factory will not be recorded and a warning will be printed.
The provided columns will be used when matching the factory during widget construction.
If registration is successful true will be returned otherwise false.
```

<a id="sym-1583329"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterDecoratorWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 510 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterDecoratorWidgetFactory(RowHandle PurposeRow,const UScriptStruct * Constructor)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583368)

Комментарий исходника

```
Registers a decorator widget factory against a specific column
Decorator widgets are added onto TEDS UI widgets for the specified purpose when the widget row
has the column/tag they are registered against.
@see FTedsDecoratorWidgetConstructor
```

<a id="sym-1583330"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterDecoratorWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 518 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterDecoratorWidgetFactory(RowHandle PurposeRow,const UScriptStruct * Constructor,const UScriptStruct * Column)
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583331"></a>

## UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 528 · prototype

```
void UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors(RowHandle PurposeRow,const FMetaDataView & Arguments,const WidgetConstructionCallback & Callback)
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583332"></a>

## UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 540 · prototype

```
void UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors(RowHandle PurposeRow,EMatchApproach MatchApproach,TArray<TWeakObjectPtr<const UScriptStruct>> & Columns,const FMetaDataView & Arguments,const WidgetConstructionCallback & Callback)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583333"></a>

## UE::Editor::DataStorage::IUiProvider::ConstructWidgets

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 550 · prototype

```
void UE::Editor::DataStorage::IUiProvider::ConstructWidgets(RowHandle PurposeRow,const FMetaDataView & Arguments,const WidgetCreatedCallback & ConstructionCallback)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583334"></a>

## UE::Editor::DataStorage::IUiProvider::ConstructWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 558 · prototype

```
TSharedPtr<SWidget> UE::Editor::DataStorage::IUiProvider::ConstructWidget(RowHandle Row,FTypedElementWidgetConstructor & Constructor,const FMetaDataView & Arguments)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583335"></a>

## UE::Editor::DataStorage::IUiProvider::ConstructInternalWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 566 · prototype

```
TSharedPtr<SWidget> UE::Editor::DataStorage::IUiProvider::ConstructInternalWidget(RowHandle Row,FTypedElementWidgetConstructor & Constructor,const FMetaDataView & Arguments)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583336"></a>

## UE::Editor::DataStorage::IUiProvider::CreateContainerTedsWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 570 · prototype

```
TSharedPtr<ITedsWidget> UE::Editor::DataStorage::IUiProvider::CreateContainerTedsWidget(RowHandle UiRowHandle) const
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583337"></a>

## UE::Editor::DataStorage::IUiProvider::GetWidgetTable

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 573 · prototype

```
TableHandle UE::Editor::DataStorage::IUiProvider::GetWidgetTable() const
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583338"></a>

## UE::Editor::DataStorage::IUiProvider::GeneratePropertySearchers

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 586 · prototype

```
void UE::Editor::DataStorage::IUiProvider::GeneratePropertySearchers(TArray<TSharedPtr<const FColumnSearcherInterface>> & Results,TArrayView<TWeakObjectPtr<const UScriptStruct>> Columns) const
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583339"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterSearcherGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 590 · prototype

```
void UE::Editor::DataStorage::IUiProvider::RegisterSearcherGeneratorForProperty(const FFieldClass * PropertyType,PropertySearcherConstructorCallback PropertySearcherConstructor)
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583340"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterSearcherGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 595 · prototype

```
void UE::Editor::DataStorage::IUiProvider::RegisterSearcherGeneratorForProperty(PropertySearcherConstructorCallback PropertySearcherConstructor)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583369)

Комментарий исходника

```
Register a function to handle converting a property into a searcher.
```

<a id="sym-1583341"></a>

## UE::Editor::DataStorage::IUiProvider::UnregisterSearcherGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 598 · prototype

```
void UE::Editor::DataStorage::IUiProvider::UnregisterSearcherGeneratorForProperty(const FFieldClass * PropertyType)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583342"></a>

## UE::Editor::DataStorage::IUiProvider::UnregisterSearcherGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 602 · prototype

```
void UE::Editor::DataStorage::IUiProvider::UnregisterSearcherGeneratorForProperty()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583370)

Комментарий исходника

```
Unregister a function to handle converting a property into a searcher.
```

<a id="sym-1583343"></a>

## UE::Editor::DataStorage::IUiProvider::GeneratePropertySorters

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 615 · prototype

```
void UE::Editor::DataStorage::IUiProvider::GeneratePropertySorters(TArray<TSharedPtr<const FColumnSorterInterface>> & Results,TArrayView<TWeakObjectPtr<const UScriptStruct>> Columns) const
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583344"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterSorterGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 619 · prototype

```
void UE::Editor::DataStorage::IUiProvider::RegisterSorterGeneratorForProperty(const FFieldClass * PropertyType,PropertySorterConstructorCallback PropertySorterConstructor)
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583345"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterSorterGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 624 · prototype

```
void UE::Editor::DataStorage::IUiProvider::RegisterSorterGeneratorForProperty(PropertySorterConstructorCallback PropertySorterConstructor)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583371)

Комментарий исходника

```
Register a function to handle converting a property into a sorter.
```

<a id="sym-1583346"></a>

## UE::Editor::DataStorage::IUiProvider::UnregisterSorterGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 627 · prototype

```
void UE::Editor::DataStorage::IUiProvider::UnregisterSorterGeneratorForProperty(const FFieldClass * PropertyType)
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583347"></a>

## UE::Editor::DataStorage::IUiProvider::UnregisterSorterGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 631 · prototype

```
void UE::Editor::DataStorage::IUiProvider::UnregisterSorterGeneratorForProperty()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583372)

Комментарий исходника

```
Unregister a function to handle converting a property into a sorter.
```

<a id="sym-1583348"></a>

## UE::Editor::DataStorage::IUiProvider::SupportsExtension

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 638 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::SupportsExtension(FName Extension) const
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583349"></a>

## UE::Editor::DataStorage::IUiProvider::ListExtensions

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 640 · prototype

```
void UE::Editor::DataStorage::IUiProvider::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583350"></a>

## UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 654 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors(RowHandle PurposeRow,const FMetaDataView & Arguments,const WidgetConstructorCallback & Callback)
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583351"></a>

## UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 658 · prototype

```
void UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors(RowHandle PurposeRow,EMatchApproach MatchApproach,TArray<TWeakObjectPtr<const UScriptStruct>> & Columns,const FMetaDataView & Arguments,const WidgetConstructorCallback & Callback)
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583352"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 662 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow,TUniquePtr<FTypedElementWidgetConstructor> && Constructor)
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583353"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 665 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow,TUniquePtr<FTypedElementWidgetConstructor> && Constructor,Queries::FConditions Columns)
```

Явное объявление · строки 665–665

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583354"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetPurpose

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 669 · prototype

```
void UE::Editor::DataStorage::IUiProvider::RegisterWidgetPurpose(FName Purpose,EPurposeType Type,FText Description)
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583355"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 672 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose,const UScriptStruct * Constructor)
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583356"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 676 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583364)

<a id="sym-1583357"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 679 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose,const UScriptStruct * Constructor,Queries::FConditions Columns)
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583358"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 683 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose,Queries::FConditions Columns)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583366)

<a id="sym-1583359"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 686 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose,TUniquePtr<FTypedElementWidgetConstructor> && Constructor)
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583360"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 689 · prototype

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose,TUniquePtr<FTypedElementWidgetConstructor> && Constructor,Queries::FConditions Columns)
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583361"></a>

## UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 693 · prototype

```
void UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors(FName Purpose,const FMetaDataView & Arguments,const WidgetConstructorCallback & Callback)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583362"></a>

## UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 696 · prototype

```
void UE::Editor::DataStorage::IUiProvider::CreateWidgetConstructors(FName Purpose,EMatchApproach MatchApproach,TArray<TWeakObjectPtr<const UScriptStruct>> & Columns,const FMetaDataView & Arguments,const WidgetConstructorCallback & Callback)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583363"></a>

## UE::Editor::DataStorage::IUiProvider::ConstructWidgets

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 700 · prototype

```
void UE::Editor::DataStorage::IUiProvider::ConstructWidgets(FName Purpose,const FMetaDataView & Arguments,const WidgetCreatedCallback & ConstructionCallback)
```

Явное объявление · строки 700–700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583364"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 713 · function

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose)
```

AST с фрагментами · строки 713–718

```
715 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return this->RegisterWidgetFactory(Purpose, ConstructorType::StaticStruct());
717 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1583365"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 721 · function

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow)
```

AST · строки 721–724

```
723 Возвращает this->RegisterWidgetFactory(PurposeRow, ConstructorType::StaticStruct())
```

<a id="sym-1583366"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 727 · function

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(FName Purpose,Queries::FConditions Columns)
```

AST с фрагментами · строки 727–732

```
729 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return this->RegisterWidgetFactory(Purpose, ConstructorType::StaticStruct(), Columns);
731 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1583367"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 735 · function

```
bool UE::Editor::DataStorage::IUiProvider::RegisterWidgetFactory(RowHandle PurposeRow,Queries::FConditions Columns)
```

AST · строки 735–738

```
737 Возвращает this->RegisterWidgetFactory(PurposeRow, ConstructorType::StaticStruct(), Columns)
```

<a id="sym-1583368"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterDecoratorWidgetFactory

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 741 · function

```
bool UE::Editor::DataStorage::IUiProvider::RegisterDecoratorWidgetFactory(RowHandle PurposeRow,const UScriptStruct * Constructor)
```

AST · строки 741–744

```
743 Возвращает this->RegisterDecoratorWidgetFactory(PurposeRow, Constructor, ColumnType::StaticStruct())
```

<a id="sym-1583369"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterSearcherGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 747 · function

```
void UE::Editor::DataStorage::IUiProvider::RegisterSearcherGeneratorForProperty(PropertySearcherConstructorCallback PropertySearcherConstructor)
```

AST · строки 747–750

```
749 Вызывает RegisterSearcherGeneratorForProperty(PropertyClass::StaticClass(), PropertySearcherConstructor)
```

<a id="sym-1583370"></a>

## UE::Editor::DataStorage::IUiProvider::UnregisterSearcherGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 753 · function

```
void UE::Editor::DataStorage::IUiProvider::UnregisterSearcherGeneratorForProperty()
```

AST · строки 753–756

```
755 Вызывает UnregisterSearcherGeneratorForProperty(PropertyClass::StaticClass())
```

<a id="sym-1583371"></a>

## UE::Editor::DataStorage::IUiProvider::RegisterSorterGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 759 · function

```
void UE::Editor::DataStorage::IUiProvider::RegisterSorterGeneratorForProperty(PropertySorterConstructorCallback PropertySorterConstructor)
```

AST · строки 759–762

```
761 Вызывает RegisterSorterGeneratorForProperty(PropertyClass::StaticClass(), PropertySorterConstructor)
```

<a id="sym-1583372"></a>

## UE::Editor::DataStorage::IUiProvider::UnregisterSorterGeneratorForProperty

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageUiInterface.h, строка 765 · function

```
void UE::Editor::DataStorage::IUiProvider::UnregisterSorterGeneratorForProperty()
```

AST · строки 765–768

```
767 Вызывает UnregisterSorterGeneratorForProperty(PropertyClass::StaticClass())
```

<a id="sym-1583373"></a>

## UE::Editor::DataStorage::ICommonQueryContext::~ICommonQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 35 · prototype

```
UE::Editor::DataStorage::ICommonQueryContext::~ICommonQueryContext()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583374"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetRowCount

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 38 · prototype

```
uint32 UE::Editor::DataStorage::ICommonQueryContext::GetRowCount() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583375"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetRowHandles

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 43 · prototype

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::ICommonQueryContext::GetRowHandles() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583376"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 46 · prototype

```
const void * UE::Editor::DataStorage::ICommonQueryContext::GetColumn(const UScriptStruct * ColumnType) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583377"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 49 · prototype

```
const Column * UE::Editor::DataStorage::ICommonQueryContext::GetColumn() const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583437)

Комментарий исходника

```
Return the address of a immutable column matching the requested type or a nullptr if not found.
```

<a id="sym-1583378"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 51 · prototype

```
const TemplateType * UE::Editor::DataStorage::ICommonQueryContext::GetColumn(const FName & Identifier) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583438)

<a id="sym-1583379"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 53 · prototype

```
void * UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn(const UScriptStruct * ColumnType)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583380"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 56 · prototype

```
Column * UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn()
```

[Разбор связанной реализации](symbols-1584.md#sym-1583439)

Комментарий исходника

```
Return the address of a mutable column matching the requested type or a nullptr if not found.
```

<a id="sym-1583381"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 58 · prototype

```
TemplateType * UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn(const FName & Identifier)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583440)

<a id="sym-1583382"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 64 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583383"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumnsUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 71 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583384"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 78 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn(const UScriptStruct * ColumnType) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583385"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 85 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn() const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583441)

Комментарий исходника

```
Returns whether a column matches the requested type or not. This version only applies to the table that's currently set in
the context. This version is faster of checking in the current row or table, but the version using a row is needed to check
arbitrary rows.
```

<a id="sym-1583386"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 91 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583387"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 98 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn(RowHandle Row) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583442)

Комментарий исходника

```
Return whether a column matches the requested type or not. This can be used for arbitrary rows. If the row is in the
table that's set in the context, for instance because it's the current row, then the version that doesn't take a row
as an argument is recommended.
```

<a id="sym-1583388"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 101 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn(RowHandle Row,const FName & Identifier) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583443)

<a id="sym-1583389"></a>

## UE::Editor::DataStorage::ICommonQueryContext::SetParentRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 104 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::SetParentRow(RowHandle Target,RowHandle Parent)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583390"></a>

## UE::Editor::DataStorage::ICommonQueryContext::SetUnresolvedParent

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 113 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::SetUnresolvedParent(RowHandle Target,FMapKey ParentId,FName MappingDomain)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583391"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetParentRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 119 · prototype

```
RowHandle UE::Editor::DataStorage::ICommonQueryContext::GetParentRow(RowHandle Target) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583392"></a>

## UE::Editor::DataStorage::ICommonQueryContext::SetRelation

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 129 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::SetRelation(RelationTypeHandle Type,RowHandle Target,RowHandle NewObject)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583393"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetDeltaTimeSeconds

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 135 · prototype

```
float UE::Editor::DataStorage::ICommonQueryContext::GetDeltaTimeSeconds() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583394"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 155 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::PushCommand(T CommandContext)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583457)

Комментарий исходника

```
Creates a command that will run at the termination of an execution context.
Intended to be used for cases where the query callback requires doing some work that needs to be serialized
with respect to other callback invocations.
Note that commands will be executed in order with respect to the thread that pushed them and will be executed
on the query exection thread serially.

Usage:
 Define a command struct with a mutable operator() overload
 struct FMyCommand
 {
     void operator()() { DoSomethingWithSideEffects(MyActor) };
     TWeakObjectPtr<AActor> MyActor;
 };

 Context.PushCommand(FMyCommand{ .MyActor = Actor });
```

<a id="sym-1583395"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 157 · prototype

```
void UE::Editor::DataStorage::ICommonQueryContext::PushCommand(void (* CommandFunction)(void *),void * InCommandData)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583396"></a>

## UE::Editor::DataStorage::ICommonQueryContext::EmplaceObjectInScratch

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 168 · prototype

```
void * UE::Editor::DataStorage::ICommonQueryContext::EmplaceObjectInScratch(const FEmplaceObjectParams & Params)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583397"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 187 · prototype

```
const DynamicColumnTemplate * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetColumn(const FName & Identifier) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583444)

Комментарий исходника

```
Helper template that returns a const reference to the column array data for the range of rows being processed
Returns nullptr if type not found or column not assigned to row
@warning It is advised to only use this function in a query callback that handles multiple rows
         the returned reference will be to the first column in the table chunk, not necessarily
         the column corresponding to the row that the singular callback form is using.
```

<a id="sym-1583398"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 197 · prototype

```
DynamicColumnTemplate * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetMutableColumn(const FName & Identifier)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583445)

Комментарий исходника

```
Helper template that returns the reference to the column array data for the range of rows being processed
Returns nullptr if type not found or column not assigned to row
@warning It is advised to only use this function in a query callback that handles multiple rows
         the returned reference will be to the first column in the table chunk, not necessarily
         the column corresponding to the row that the singular callback form is using.
```

<a id="sym-1583399"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 203 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn(const FName & Identifier) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583446)

Комментарий исходника

```
Helper template to return whether a row has a given dynamic column.
```

<a id="sym-1583400"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 209 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn(RowHandle Row,const FName & Identifier) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583447)

Комментарий исходника

```
Helper template to return whether a row has a given dynamic column.
```

<a id="sym-1583401"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetUpdateCycleId

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 216 · prototype

```
uint64 UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetUpdateCycleId() const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583402"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::IsRowAvailable

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 219 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::IsRowAvailable(RowHandle Row) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583403"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::IsRowAssigned

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 221 · prototype

```
bool UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::IsRowAssigned(RowHandle Row) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583404"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::ActivateQueries

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 228 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::ActivateQueries(FName ActivationName)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583405"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 233 · prototype

```
RowHandle UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddRow(TableHandle Table)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583406"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 239 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveRow(RowHandle Row)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583407"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveRows

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 244 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveRows(TConstArrayView<RowHandle> Rows)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583408"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 253 · prototype

```
ColumnType & UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn(RowHandle Row,ColumnType && Column)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583448)

Комментарий исходника

```
Adds the provided column to the requested row.

Note: The addition of the column will not be immediately done. Instead it will be deferred until the end of the tick group. Changes
made to the return column will still be applied when the column is added to the row.
```

<a id="sym-1583409"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 262 · prototype

```
ColumnTypeTemplate * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn(RowHandle Row,const FName & Identifier)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583450)

Комментарий исходника

```
Helper template for adding a dynamic column to the requested row.  The resulting column will be default initialized.
@tparam ColumnTypeTemplate The template layout of the column
@param Row The row to add the column to
@param Identifier Combined with the template type, the dynamic column is uniquely identified with this parameter
@return An ephemeral reference to the data of the column.  The returned column will have been constructed.
```

<a id="sym-1583410"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 271 · prototype

```
ColumnTypeTemplate & UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn(RowHandle Row,const FName & Identifier,ColumnTypeTemplate && Column)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583451)

Комментарий исходника

```
Helper template for adding a dynamic column to the requested row
@tparam ColumnTypeTemplate The template layout of the column
@param Row The row to add the column to
@param Identifier Combined with the template type, the dynamic column is uniquely identified with this parameter
@return An ephemeral reference to the data of the column.  The returned column will have been constructed.
```

<a id="sym-1583411"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 277 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583453)

Комментарий исходника

```
Adds new empty columns to a row of the provided type. The addition will not be immediately done but delayed until the end of the
tick group.
```

<a id="sym-1583412"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 283 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(TConstArrayView<RowHandle> Rows)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583454)

Комментарий исходника

```
Adds new empty columns to the listed rows of the provided type. The addition will not be immediately done but delayed until the end of the
tick group.
```

<a id="sym-1583413"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 288 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583414"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 293 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583415"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 295 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<FDynamicColumnDescription> DynamicColumnDescriptions)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583416"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 304 · prototype

```
void * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ColumnType)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583417"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 313 · prototype

```
void * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized(RowHandle Row,const UScriptStruct * ObjectType,ObjectCopyOrMove Relocator)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583418"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 315 · prototype

```
void * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized(RowHandle Row,const FDynamicColumnDescription & DynamicColumnDescription,ObjectCopyOrMove Relocator)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583419"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 316 · prototype

```
void * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumnUninitialized(RowHandle Row,const FDynamicColumnDescription & DynamicColumnDescription)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583420"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 324 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns(RowHandle Row)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583455)

Комментарий исходника

```
Removes columns of the provided types from a row. The removal will not be immediately done but delayed until the end of the
tick group.
```

<a id="sym-1583421"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 330 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns(TConstArrayView<RowHandle> Rows)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583456)

Комментарий исходника

```
Removes columns of the provided types from the listed rows. The removal will not be immediately done but delayed until the end of the
tick group.
```

<a id="sym-1583422"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 335 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583423"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 340 · prototype

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583424"></a>

## UE::Editor::DataStorage::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 358 · prototype

```
UE::Editor::DataStorage::ENUM_CLASS_FLAGS(EDirectQueryExecutionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1583425"></a>

## UE::Editor::DataStorage::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 376 · prototype

```
UE::Editor::DataStorage::ENUM_CLASS_FLAGS(ERunQueryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1583426"></a>

## UE::Editor::DataStorage::IDirectQueryContext::~IDirectQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 383 · prototype

```
UE::Editor::DataStorage::IDirectQueryContext::~IDirectQueryContext()
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583427"></a>

## UE::Editor::DataStorage::ISubqueryContext::~ISubqueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 391 · prototype

```
UE::Editor::DataStorage::ISubqueryContext::~ISubqueryContext()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583428"></a>

## UE::Editor::DataStorage::IQueryContext::~IQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 400 · prototype

```
UE::Editor::DataStorage::IQueryContext::~IQueryContext()
```

Явное объявление · строки 400–400

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583429"></a>

## UE::Editor::DataStorage::IQueryContext::GetDependency

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 403 · prototype

```
const UObject * UE::Editor::DataStorage::IQueryContext::GetDependency(const UClass * DependencyClass)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583430"></a>

## UE::Editor::DataStorage::IQueryContext::GetMutableDependency

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 405 · prototype

```
UObject * UE::Editor::DataStorage::IQueryContext::GetMutableDependency(const UClass * DependencyClass)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583431"></a>

## UE::Editor::DataStorage::IQueryContext::GetDependencies

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 411 · prototype

```
void UE::Editor::DataStorage::IQueryContext::GetDependencies(TArrayView<UObject * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UClass>> DependencyTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583432"></a>

## UE::Editor::DataStorage::IQueryContext::LookupMappedRow

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 415 · prototype

```
RowHandle UE::Editor::DataStorage::IQueryContext::LookupMappedRow(const FName & Domain,const FMapKeyView & Index) const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583433"></a>

## UE::Editor::DataStorage::IQueryContext::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 422 · prototype

```
FQueryResult UE::Editor::DataStorage::IQueryContext::RunQuery(QueryHandle Query)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583434"></a>

## UE::Editor::DataStorage::IQueryContext::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 427 · prototype

```
FQueryResult UE::Editor::DataStorage::IQueryContext::RunSubquery(int32 SubqueryIndex)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583435"></a>

## UE::Editor::DataStorage::IQueryContext::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 432 · prototype

```
FQueryResult UE::Editor::DataStorage::IQueryContext::RunSubquery(int32 SubqueryIndex,SubqueryCallbackRef Callback)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583436"></a>

## UE::Editor::DataStorage::IQueryContext::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 439 · prototype

```
FQueryResult UE::Editor::DataStorage::IQueryContext::RunSubquery(int32 SubqueryIndex,RowHandle Row,SubqueryCallbackRef Callback)
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583437"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 464 · function

```
const Column * UE::Editor::DataStorage::ICommonQueryContext::GetColumn() const
```

AST · строки 464–467

```
466 Возвращает reinterpret_cast<const Column*>(GetColumn(Column::StaticStruct()))
```

<a id="sym-1583438"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 470 · function

```
const TemplateType * UE::Editor::DataStorage::ICommonQueryContext::GetColumn(const FName & Identifier) const
```

AST · строки 470–474

```
472 Объявляет — const UScriptStruct* DynamicColumnType = FindDynamicColumnType<TemplateType>(Identifier);
473 Возвращает static_cast<const TemplateType*>(GetColumn(DynamicColumnType))
```

<a id="sym-1583439"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 477 · function

```
Column * UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn()
```

AST · строки 477–480

```
479 Возвращает reinterpret_cast<Column*>(GetMutableColumn(Column::StaticStruct()))
```

<a id="sym-1583440"></a>

## UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 483 · function

```
TemplateType * UE::Editor::DataStorage::ICommonQueryContext::GetMutableColumn(const FName & Identifier)
```

AST · строки 483–487

```
485 Объявляет — const UScriptStruct* DynamicColumnType = FindDynamicColumnType<TemplateType>(Identifier);
486 Возвращает static_cast<TemplateType*>(GetMutableColumn(DynamicColumnType))
```

<a id="sym-1583441"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 490 · function

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn() const
```

AST · строки 490–493

```
492 Возвращает HasColumn(Column::StaticStruct())
```

<a id="sym-1583442"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 496 · function

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn(RowHandle Row) const
```

AST · строки 496–499

```
498 Возвращает HasColumn(Row, Column::StaticStruct())
```

<a id="sym-1583443"></a>

## UE::Editor::DataStorage::ICommonQueryContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 502 · function

```
bool UE::Editor::DataStorage::ICommonQueryContext::HasColumn(RowHandle Row,const FName & Identifier) const
```

AST · строки 502–506

```
504 Объявляет — const UScriptStruct* DynamicColumnType = FindDynamicColumnType<DynamicColumnTemplate>(Identifier);
505 Возвращает DynamicColumnType ? HasColumn(Row, DynamicColumnType) : false
```

<a id="sym-1583444"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 509 · function

```
const DynamicColumnTemplate * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetColumn(const FName & Identifier) const
```

AST · строки 509–519

```
511 Объявляет — using namespace UE::Editor::DataStorage;
512 Объявляет — const UScriptStruct* StructInfo = FindDynamicColumnType(*DynamicColumnTemplate::StaticStruct(), Identifier);
513 Если (StructInfo)
515   Объявляет — const void* ColumnData = GetColumn(StructInfo);
516   Возвращает static_cast<const DynamicColumnTemplate*>(ColumnData)
518 Возвращает nullptr
```

<a id="sym-1583445"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 522 · function

```
DynamicColumnTemplate * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::GetMutableColumn(const FName & Identifier)
```

AST · строки 522–532

```
524 Объявляет — using namespace UE::Editor::DataStorage;
525 Объявляет — const UScriptStruct* StructInfo = FindDynamicColumnType(*DynamicColumnTemplate::StaticStruct(), Identifier);
526 Если (StructInfo)
528   Объявляет — const void* ColumnData = GetMutableColumn(StructInfo);
529   Возвращает static_cast<const DynamicColumnTemplate*>(ColumnData)
531 Возвращает nullptr
```

<a id="sym-1583446"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 535 · function

```
bool UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn(const FName & Identifier) const
```

AST · строки 535–544

```
537 Объявляет — using namespace UE::Editor::DataStorage;
538 Объявляет — const UScriptStruct* StructInfo = FindDynamicColumnType(*DynamicColumnTemplate::StaticStruct(), Identifier);
539 Если (StructInfo)
541   Возвращает ICommonQueryContext::HasColumn(StructInfo)
543 Возвращает false
```

<a id="sym-1583447"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 547 · function

```
bool UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::HasColumn(RowHandle Row,const FName & Identifier) const
```

AST · строки 547–556

```
549 Объявляет — using namespace UE::Editor::DataStorage;
550 Объявляет — const UScriptStruct* StructInfo = FindDynamicColumnType(*DynamicColumnTemplate::StaticStruct(), Identifier);
551 Если (StructInfo)
553   Возвращает ICommonQueryContext::HasColumn(Row, StructInfo)
555 Возвращает false
```

<a id="sym-1583448"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 563 · function

```
ColumnType & UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn(RowHandle Row,ColumnType && Column)
```

Границы Ctags · строки 563–582

```
565 Объявляет — const UScriptStruct* TypeInfo = ColumnType::StaticStruct();
567 Если (std::is_move_constructible_v<ColumnType>)
569   Объявляет — void* Address = AddColumnUninitialized(Row, TypeInfo, [](const UScriptStruct&, void* Destination, void* Source) { *reinterpret_cast<ColumnType*>(Destination) = MoveTemp(*reinterpret_cast<ColumnType*>(Source)); });
574   Возвращает *(new(Address) ColumnType(Forward<ColumnType>(Column)))
576 Иначе
578   Объявляет — void* Address = AddColumnUninitialized(Row, TypeInfo);
579   Вызывает TypeInfo->CopyScriptStruct(Address, &Column)
580   Возвращает *reinterpret_cast<ColumnType*>(Address)
```

<a id="sym-1583449"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn::__anon483c37270102

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 571 · function

```
UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn::__anon483c37270102(const UScriptStruct&, void* Destination, void* Source)
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — []
572 Записывает в *reinterpret_cast<ColumnType*>(Destination) значение MoveTemp(*reinterpret_cast<ColumnType*>(Source))
```

<a id="sym-1583450"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 585 · function

```
ColumnTypeTemplate * UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn(RowHandle Row,const FName & Identifier)
```

AST · строки 585–607

```
587 Объявляет — const UScriptStruct* TemplateType = ColumnTypeTemplate::StaticStruct();
588 Объявляет — const FDynamicColumnDescription Description { .TemplateType = TemplateType, .Identifier = Identifier };
594 Если (TDataColumnType<ColumnTypeTemplate>)
596   Объявляет — ColumnTypeTemplate* ColumnData = static_cast<ColumnTypeTemplate*>(AddColumnUninitialized(Row, Description));
597   Операция — new (ColumnData) ColumnTypeTemplate()
598   Возвращает ColumnData
600 Если (TTagColumnType<ColumnTypeTemplate>)
602   Вызывает AddColumns({Row}, {Description})
603   Возвращает nullptr
606 Возвращает nullptr
```

<a id="sym-1583451"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 610 · function

```
ColumnTypeTemplate & UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn(RowHandle Row,const FName & Identifier,ColumnTypeTemplate && Column)
```

Границы Ctags · строки 610–634

```
612 Объявляет — const UScriptStruct* TemplateType = ColumnTypeTemplate::StaticStruct();
613 Объявляет — const FDynamicColumnDescription Description { .TemplateType = TemplateType, .Identifier = Identifier };
619 Если (std::is_move_constructible_v<ColumnTypeTemplate>)
621   Объявляет — void* Address = AddColumnUninitialized(Row, Description, [](const UScriptStruct&, void* Destination, void* Source) { *static_cast<ColumnTypeTemplate*>(Destination) = MoveTemp(*static_cast<ColumnTypeTemplate*>(Source)); });
626   Возвращает *(new(Address) ColumnTypeTemplate(Forward<ColumnTypeTemplate>(Column)))
628 Иначе
630   Объявляет — void* Address = AddColumnUninitialized(Row, Description);
631   Операция — new (Address) ColumnTypeTemplate(Forward<ColumnTypeTemplate>(Column))
632   Возвращает *static_cast<ColumnTypeTemplate*>(Address)
```

<a id="sym-1583452"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn::__anon483c37270202

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 623 · function

```
UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumn::__anon483c37270202(const UScriptStruct&, void* Destination, void* Source)
```

Лямбда AST · строки 623–625

```
622 Захват лямбды — []
624 Записывает в *static_cast<ColumnTypeTemplate*>(Destination) значение MoveTemp(*static_cast<ColumnTypeTemplate*>(Source))
```

<a id="sym-1583453"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 637 · function

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(RowHandle Row)
```

AST · строки 637–640

```
639 Вызывает AddColumns(Row, { Columns::StaticStruct()... })
```

<a id="sym-1583454"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 643 · function

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::AddColumns(TConstArrayView<RowHandle> Rows)
```

AST · строки 643–646

```
645 Вызывает AddColumns(Rows, { Columns::StaticStruct()... })
```

<a id="sym-1583455"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 649 · function

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns(RowHandle Row)
```

AST · строки 649–652

```
651 Вызывает RemoveColumns(Row, { Columns::StaticStruct()... })
```

<a id="sym-1583456"></a>

## UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 655 · function

```
void UE::Editor::DataStorage::ICommonQueryWithEnvironmentContext::RemoveColumns(TConstArrayView<RowHandle> Rows)
```

AST · строки 655–658

```
657 Вызывает RemoveColumns(Rows, { Columns::StaticStruct()... })
```

<a id="sym-1583457"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 661 · function

```
void UE::Editor::DataStorage::ICommonQueryContext::PushCommand(T CommandContext)
```

AST с фрагментами · строки 661–708

```
663 Если (std::is_empty_v<T>)
666   Вызывает PushCommand( [](void*) { T Instance; Instance.operator()(); }, nullptr)
673 Иначе
676   Объявляет — auto CommandFunction = [](void* InInstanceOfT) { T* Instance = static_cast<T*>(InInstanceOfT); Instance->operator()(); };
682   Объявляет — FEmplaceObjectParams Params;
684   Записывает в Params.ObjectSize значение sizeof(T)
685   Записывает в Params.Alignment значение alignof(T)
686   Записывает в Params.Construct значение [](void* Destination, void* SourceCommandContext) { T& SourceCommand = *static_cast<T*>(SourceCommandContext); new (Destination) T(MoveTemp(SourceCommand)); }
691   Если (std::is_trivially_destructible_v<T>)
693     Записывает в Params.Destroy значение nullptr
695   Иначе
697     Записывает в Params.Destroy значение [](void* EmplacedObject) { static_cast<T*>(EmplacedObject)->~T(); }
703   Записывает в Params.SourceObject значение &CommandContext
705   Объявляет — void* EmplacedCommandContext = EmplaceObjectInScratch(Params);
706   Вызывает PushCommand(CommandFunction, EmplacedCommandContext)
```

<a id="sym-1583458"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270302

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 668 · function

```
UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270302(void*)
```

Лямбда AST с фрагментами · строки 668–671

```
667 Захват лямбды — []
669 Объявляет — T Instance;
670 Вызывает Instance.operator()()
```

<a id="sym-1583459"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270402

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 677 · function

```
UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270402(void* InInstanceOfT)
```

Лямбда AST с фрагментами · строки 677–680

```
676 Захват лямбды — []
678 Объявляет — T* Instance = static_cast<T*>(InInstanceOfT);
679 Вызывает Instance->operator()()
```

<a id="sym-1583460"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270502

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 687 · function

```
UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270502(void* Destination, void* SourceCommandContext)
```

Лямбда AST · строки 687–690

```
686 Захват лямбды — []
688 Объявляет — T& SourceCommand = *static_cast<T*>(SourceCommandContext);
689 Операция — new (Destination) T(MoveTemp(SourceCommand))
```

<a id="sym-1583461"></a>

## UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270602

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementQueryStorageInterfaces.h, строка 698 · function

```
UE::Editor::DataStorage::ICommonQueryContext::PushCommand::__anon483c37270602(void* EmplacedObject)
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — []
699 Вызывает static_cast<T*>(EmplacedObject)->~T()
```

<a id="sym-1583462"></a>

## ITypedElementUiCapability::SLATE_METADATA_TYPE

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementUiCapabilities.h, строка 15 · prototype

```
ITypedElementUiCapability::SLATE_METADATA_TYPE(ITypedElementUiCapability,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1583463"></a>

## UE::Editor::RevisionControl::FindOrAddPackageRow

Source/Runtime/TypedElementFramework/Public/TedsRevisionControlStateHelper.h, строка 21 · prototype

```
UE::Editor::DataStorage::RowHandle UE::Editor::RevisionControl::FindOrAddPackageRow(UE::Editor::DataStorage::ICoreProvider & DataStorage,const FString & InFilename)
```

Комментарий исходника

```
Look up the package row for InFilename in the SourceControl mapping domain,
creating one if it doesn't exist. Returns InvalidRowHandle if the package
table hasn't been registered yet.
```

<a id="sym-1583464"></a>

## UE::Editor::RevisionControl::ApplySccStateUpdate

Source/Runtime/TypedElementFramework/Public/TedsRevisionControlStateHelper.h, строка 31 · prototype

```
void UE::Editor::RevisionControl::ApplySccStateUpdate(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle Row,const FSccStateColumn & NewState)
```

Комментарий исходника

```
Write NewState to Row, always add FSCCStatusUpdateEndedTag, and activate
UpdateSCCForActors so the viewport overlay refreshes. Callers build NewState
from their provider-specific state (FPerforceSourceControlState /
FSkeinSourceControlState) and hand it off.
```

<a id="sym-1583465"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 13 · function

```
void UE::Editor::DataStorage::Tests::Private::CopyKeyTest(const FMapKey & Original)
```

AST · строки 13–18

```
15 Объявляет — FMapKey Copy = Original;
16 Вызывает CHECK_MESSAGE(TEXT("Copied key was not empty as expected."), Copy.IsSet())
17 Вызывает CHECK_MESSAGE(TEXT("Original and copied key don't have the same value."), Original == Copy)
```

<a id="sym-1583466"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 20 · function

```
void UE::Editor::DataStorage::Tests::Private::MoveKeyTest(FMapKey && Original)
```

AST · строки 20–26

```
22 Объявляет — FMapKey Moved = MoveTemp(Original);
23 Вызывает CHECK_MESSAGE(TEXT("Original is still set after moving."), !Original.IsSet())
24 Вызывает CHECK_MESSAGE(TEXT("Moved key is empty."), Moved.IsSet())
25 Вызывает CHECK_MESSAGE(TEXT("Original and moved shouldn't have the same value."), Original != Moved)
```

<a id="sym-1583467"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 28 · function

```
void UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(const FMapKey & Key)
```

AST · строки 28–33

```
30 Объявляет — FMapKeyView View(Key);
31 Вызывает CHECK_MESSAGE(TEXT("Key to View comparison failed"), Key == View)
32 Вызывает CHECK_MESSAGE(TEXT("View to Key comparison failed"), View == Key)
```

<a id="sym-1583468"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 56 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583469"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 69 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583470"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 82 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583471"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 92 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583472"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 102 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583473"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 112 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583474"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 122 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583475"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 131 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestFName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583476"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 140 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583477"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 163 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583478"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 164 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583479"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 170 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583480"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 171 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583481"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 177 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583482"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 178 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583483"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 184 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583484"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 185 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583485"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 191 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583486"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 192 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583487"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 198 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583488"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 199 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583489"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 205 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583490"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 206 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583491"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 211 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestFName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583492"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 212 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583493"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 217 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583494"></a>

## UE::Editor::DataStorage::Tests::Private::CopyKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 218 · prototype

```
UE::Editor::DataStorage::Tests::Private::CopyKeyTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583495"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 237 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583496"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 238 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583497"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 244 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583498"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 245 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583499"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 251 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583500"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 252 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583501"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 258 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583502"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 259 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583503"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 265 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583504"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 266 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583505"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 272 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583506"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 273 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583507"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 279 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583508"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 280 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583509"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 285 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestFName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583510"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 286 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583511"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 291 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583512"></a>

## UE::Editor::DataStorage::Tests::Private::MoveKeyTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 292 · prototype

```
UE::Editor::DataStorage::Tests::Private::MoveKeyTest(MoveTemp (Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583513"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 316 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583514"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 328 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583515"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 340 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583516"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 349 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583517"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 358 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583518"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 367 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583519"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 376 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583520"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 393 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(TestFName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583521"></a>

## UE::Editor::DataStorage::Tests::Private::View

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 401 · prototype

```
FMapKeyView UE::Editor::DataStorage::Tests::Private::View(TestPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583522"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 414 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583523"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 420 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583524"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 421 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583525"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 427 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583526"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 428 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583527"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 434 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583528"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 435 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583529"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 441 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583530"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 442 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583531"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 448 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583532"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 449 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583533"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 455 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583534"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 456 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583535"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 462 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583536"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 463 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583537"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 468 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestFName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583538"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 469 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583539"></a>

## UE::Editor::DataStorage::Tests::Private::Key

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 474 · prototype

```
FMapKey UE::Editor::DataStorage::Tests::Private::Key(TestPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583540"></a>

## UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest

Source/Runtime/TypedElementFramework/Tests/Elements/Common/TypedElementMapKeyTests.cpp, строка 475 · prototype

```
UE::Editor::DataStorage::Tests::Private::ConvertKeyToKeyViewTest(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583541"></a>

## UE::Editor::DataStorage::Scope::Tests::CreateRow

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 23 · function

```
RowHandle UE::Editor::DataStorage::Scope::Tests::CreateRow()
```

AST · строки 23–28

```
25 Объявляет — RowHandle Row = Storage->AddScopeRow();
26 Вызывает CreatedRows.Add(Row)
27 Возвращает Row
```

<a id="sym-1583542"></a>

## UE::Editor::DataStorage::Scope::Tests::SetupParentChild

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 30 · function

```
void UE::Editor::DataStorage::Scope::Tests::SetupParentChild(RowHandle Parent,RowHandle Child)
```

Передаёт управление Storage->SetParentScope с аргументами Child, Parent. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Storage->SetParentScope(Child, Parent)
```

<a id="sym-1583543"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 35 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC(FEditorDataScopeTestFixture)
```

Границы Ctags · строки 35–812

```
40 Вызывает BeforeEach([this]() { Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); TestTrue(TEXT("TEDS ICoreProvider must be available"), Storage != nullptr); if (!Storage) return; // Reset TLS context SetCurrentScope(InvalidRowHandle); })
50 Вызывает AfterEach([this]() { if (Storage) { for (RowHandle Row : CreatedRows) { Storage->RemoveScopeRow(Row); } } CreatedRows.Empty(); SetCurrentScope(InvalidRowHandle); })
67 Вызывает Describe("TLS", [this] { It(TEXT("DefaultIsInvalid"), EAsyncExecution::TaskGraphMainTick, [this]() { TestEqual(TEXT("Default current context should be InvalidRowHandle"), GetCurrentScope(), InvalidRowHandle); }); It(TEXT("SetAndGet"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); SetCurrentScope(Row); TestEqual(TEXT("GetCurrentScope should return the row we set"), GetCurrentScope(), Row); SetCurrentScope(InvalidRowHandle); }); It(TEXT("ScopedPushRestore"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle RowA = CreateRow(); RowHandle RowB = CreateRow(); SetCurrentScope(RowA); { FPushScopeGuard Guard(RowB); TestEqual(TEXT("Inside scope: context should be RowB"), GetCurrentScope(), RowB); } TestEqual(TEXT("After scope: context should be restored to RowA"), GetCurrentScope(), RowA); SetCurrentScope(InvalidRowHandle); }); It(TEXT("NestedScoped"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle RowA = CreateRow(); RowHandle RowB = CreateRow(); RowHandle RowC = CreateRow(); SetCurrentScope(RowA); { FPushScopeGuard Guard1(RowB); TestEqual(TEXT("Level 1: context should be RowB"), GetCurrentScope(), RowB); { FPushScopeGuard Guard2(RowC); TestEqual(TEXT("Level 2: context should be RowC"), GetCurrentScope(), RowC); } TestEqual(TEXT("Back to level 1: context should be RowB"), GetCurrentScope(), RowB); } TestEqual(TEXT("Back to original: context should be RowA"), GetCurrentScope(), RowA); SetCurrentScope(InvalidRowHandle); }); })
125 Вызывает Describe("Hierarchy", [this] { It(TEXT("AddScopeRow"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); CreatedRows.Add(Row); TestTrue(TEXT("AddScopeRow should return valid handle"), Row != InvalidRowHandle); }); It(TEXT("ParentChild"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); Storage->SetParentScope(Child, Parent); RowHandle FoundParent = Storage->GetParentScope(Child); TestEqual(TEXT("GetParentScope should return the parent"), FoundParent, Parent); }); })
151 Вызывает Describe("Lookup", [this] { It(TEXT("DirectColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 42}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNotNull(TEXT("Should find column on same row"), Data); if (Data) { TestEqual(TEXT("Column value should match"), Data->TestInt, 42); } }); It(TEXT("InheritedColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 100}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("Should find inherited column from parent"), Data); if (Data) { TestEqual(TEXT("Inherited value should match parent"), Data->TestInt, 100); } }); It(TEXT("OverrideColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 100}); Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 200}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("Should find overridden column"), Data); if (Data) { TestEqual(TEXT("Should return child value, not parent"), Data->TestInt, 200); } }); It(TEXT("MissingColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); const FTestColumnString* Data = Storage->GetScopeData<FTestColumnString>(Row); TestNull(TEXT("Missing column should return nullptr"), Data); }); It(TEXT("UsesCurrentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 55}); SetCurrentScope(Row); const FTestColumnInt* Data = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("Should find data via current context"), Data); if (Data) { TestEqual(TEXT("Value should match"), Data->TestInt, 55); } SetCurrentScope(InvalidRowHandle); }); It(TEXT("ThreeLevelInheritance"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Grandparent = CreateRow(); RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Grandparent, Parent); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Grandparent, FTestColumnInt{.TestInt = 999}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("Should find column from grandparent"), Data); if (Data) { TestEqual(TEXT("Should be grandparent value"), Data->TestInt, 999); } }); })
244 Вызывает Describe("Version", [this] { It(TEXT("SetReturnsValid"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); TestTrue(TEXT("Version from SetScopeData should be valid"), V.IsValid()); }); It(TEXT("SetIncrements"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); FScopeDataVersion V2 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 2}); TestTrue(TEXT("Two updates should return different versions"), V1 != V2); }); It(TEXT("ReadVersionMatches"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestTrue(TEXT("GetScopeDataVersion should match last update"), V1 == V2); }); It(TEXT("DeleteReturnsTrue"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestTrue(TEXT("RemoveScopeData should return true when column existed"), Deleted); }); It(TEXT("DeleteReturnsFalse"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestFalse(TEXT("RemoveScopeData should return false when column absent"), Deleted); }); It(TEXT("DeleteClearsVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeData<FTestColumnInt>(Row); FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestFalse(TEXT("Version should be invalid after delete (column gone, walk finds nothing)"), V.IsValid()); }); It(TEXT("DeleteVersionDiffers"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion VUpdate = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeData<FTestColumnInt>(Row); FScopeDataVersion VDelete = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestTrue(TEXT("Version after delete should differ from update version"), VUpdate != VDelete); }); It(TEXT("SetAfterDelete"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeData<FTestColumnInt>(Row); FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row); FScopeDataVersion V3 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 2}); TestTrue(TEXT("V1 != V2 (update vs delete)"), V1 != V2); TestTrue(TEXT("V2 != V3 (delete vs re-update)"), V2 != V3); TestTrue(TEXT("V3 should be valid"), V3.IsValid()); // Verify the data is actually back const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNotNull(TEXT("Column should exist after re-update"), Data); if (Data) { TestEqual(TEXT("Re-updated value should match"), Data->TestInt, 2); } }); It(TEXT("NeverSetIsInvalid"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestFalse(TEXT("Version for never-set column should be invalid"), V.IsValid()); }); })
337 Вызывает Describe("HierVersion", [this] { It(TEXT("InheritedVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); FScopeDataVersion VParent = Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child); TestTrue(TEXT("Hierarchy version from child should be valid"), VFromChild.IsValid()); TestTrue(TEXT("Hierarchy version should match parent's version"), VParent == VFromChild); }); It(TEXT("OverriddenVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); FScopeDataVersion VChild = Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 20}); FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child); TestTrue(TEXT("Should get child's version, not parent's"), VChild == VFromChild); }); It(TEXT("DeleteOnChildFallsToParent"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); FScopeDataVersion VParent = Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 20}); Storage->RemoveScopeData<FTestColumnInt>(Child); // The child's version map entry was removed on delete, so the hierarchy walk // falls through to the parent. FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child); TestTrue(TEXT("After delete, hierarchy version should still be valid"), VFromChild.IsValid()); // The actual data lookup should now fall through to parent const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("GetScopeData should fall through to parent"), Data); if (Data) { TestEqual(TEXT("Data should come from parent"), Data->TestInt, 10); } }); })
394 Вызывает Describe("Integration", [this] { It(TEXT("FullWorkflow"), EAsyncExecution::TaskGraphMainTick, [this]() { // Build 3-level hierarchy: Root -> Mid -> Leaf RowHandle Root = CreateRow(); RowHandle Mid = CreateRow(); RowHandle Leaf = CreateRow(); SetupParentChild(Root, Mid); SetupParentChild(Mid, Leaf); // Publish on root FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Root, FTestColumnInt{.TestInt = 42}); TestTrue(TEXT("V1 should be valid"), V1.IsValid()); // Read from leaf const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Leaf); TestNotNull(TEXT("Leaf should inherit from root"), Data); if (Data) { TestEqual(TEXT("Inherited value should be 42"), Data->TestInt, 42); } // Detect version change on update FScopeDataVersion V2 = Storage->SetScopeData<FTestColumnInt>(Root, FTestColumnInt{.TestInt = 99}); TestTrue(TEXT("Version should change after update"), V1 != V2); // Verify new value propagates Data = Storage->GetScopeData<FTestColumnInt>(Leaf); TestNotNull(TEXT("Leaf should still inherit"), Data); if (Data) { TestEqual(TEXT("Updated value should be 99"), Data->TestInt, 99); } }); It(TEXT("ScopedCallStack"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle RowA = CreateRow(); RowHandle RowB = CreateRow(); Storage->SetScopeData<FTestColumnInt>(RowA, FTestColumnInt{.TestInt = 1}); Storage->SetScopeData<FTestColumnInt>(RowB, FTestColumnInt{.TestInt = 2}); { FPushScopeGuard GuardA(RowA); const FTestColumnInt* DataA = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("Level A: should find data"), DataA); if (DataA) { TestEqual(TEXT("Level A value"), DataA->TestInt, 1); } { FPushScopeGuard GuardB(RowB); const FTestColumnInt* DataB = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("Level B: should find data"), DataB); if (DataB) { TestEqual(TEXT("Level B value"), DataB->TestInt, 2); } } const FTestColumnInt* DataAfter = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("After B scope: should find A's data"), DataAfter); if (DataAfter) { TestEqual(TEXT("Should be A's value again"), DataAfter->TestInt, 1); } } }); It(TEXT("MultipleColumnTypes"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); FTestColumnString StrColumn; StrColumn.TestString = TEXT("hello"); Storage->SetScopeData<FTestColumnString>(Child, MoveTemp(StrColumn)); const FTestColumnInt* IntData = Storage->GetScopeData<FTestColumnInt>(Child); const FTestColumnString* StrData = Storage->GetScopeData<FTestColumnString>(Child); TestNotNull(TEXT("Int from parent should be found"), IntData); TestNotNull(TEXT("String from child should be found"), StrData); if (IntData) { TestEqual(TEXT("Int value from parent"), IntData->TestInt, 10); } if (StrData) { TestEqual(TEXT("String value from child"), StrData->TestString, FString(TEXT("hello"))); } }); It(TEXT("DeleteAndReAdd"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestTrue(TEXT("Delete should succeed"), Deleted); FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row); FScopeDataVersion V3 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 3}); TestTrue(TEXT("V1 != V2"), V1 != V2); TestTrue(TEXT("V2 != V3"), V2 != V3); TestTrue(TEXT("V1 != V3"), V1 != V3); }); })
510 Вызывает Describe("EditingVerseScope", [this] { It(TEXT("SetAndReadOnSameRow"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FEditingVerseScope Scope; Scope.EditingScopeVersePath = TEXT("/TestDomain/TestScope"); Storage->SetScopeData<FEditingVerseScope>(Row, MoveTemp(Scope)); const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Row); TestNotNull(TEXT("Should find FEditingVerseScope on same row"), Data); if (Data) { TestEqual(TEXT("VersePath should match"), Data->EditingScopeVersePath, FString(TEXT("/TestDomain/TestScope"))); } }); It(TEXT("InheritedFromParent"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); FEditingVerseScope Scope; Scope.EditingScopeVersePath = TEXT("/Game/Maps/TestLevel"); Storage->SetScopeData<FEditingVerseScope>(Parent, MoveTemp(Scope)); const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Child); TestNotNull(TEXT("Child should inherit FEditingVerseScope from parent"), Data); if (Data) { TestEqual(TEXT("Inherited path should match parent"), Data->EditingScopeVersePath, FString(TEXT("/Game/Maps/TestLevel"))); } }); It(TEXT("ChildOverridesParent"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Root = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Root, Child); FEditingVerseScope RootScope; RootScope.EditingScopeVersePath = TEXT("/Game/Maps/TestLevel"); Storage->SetScopeData<FEditingVerseScope>(Root, MoveTemp(RootScope)); FEditingVerseScope ChildScope; ChildScope.EditingScopeVersePath = TEXT("/Game/Prefabs/TestPrefab"); Storage->SetScopeData<FEditingVerseScope>(Child, MoveTemp(ChildScope)); const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Child); TestNotNull(TEXT("Should find overridden FEditingVerseScope"), Data); if (Data) { TestEqual(TEXT("Should return child scope, not parent"), Data->EditingScopeVersePath, FString(TEXT("/Game/Prefabs/TestPrefab"))); } // Parent should still have its own scope const FEditingVerseScope* ParentData = Storage->GetScopeData<FEditingVerseScope>(Root); TestNotNull(TEXT("Parent should still have its scope"), ParentData); if (ParentData) { TestEqual(TEXT("Parent scope should be unchanged"), ParentData->EditingScopeVersePath, FString(TEXT("/Game/Maps/TestLevel"))); } }); It(TEXT("ReadViaTLS"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FEditingVerseScope Scope; Scope.EditingScopeVersePath = TEXT("/TLS/TestScope"); Storage->SetScopeData<FEditingVerseScope>(Row, MoveTemp(Scope)); FPushScopeGuard Guard(Row); const FEditingVerseScope* Data = GetScopeData<FEditingVerseScope>(*Storage); TestNotNull(TEXT("Should find FEditingVerseScope via TLS current context"), Data); if (Data) { TestEqual(TEXT("TLS-based read should return correct path"), Data->EditingScopeVersePath, FString(TEXT("/TLS/TestScope"))); } }); It(TEXT("ThreeLevelHierarchy"), EAsyncExecution::TaskGraphMainTick, [this]() { // Simulate Root -> LevelEditor -> PrefabEditor hierarchy RowHandle Root = CreateRow(); RowHandle LevelEditor = CreateRow(); RowHandle PrefabEditor = CreateRow(); SetupParentChild(Root, LevelEditor); SetupParentChild(LevelEditor, PrefabEditor); FEditingVerseScope LevelScope; LevelScope.EditingScopeVersePath = TEXT("/Game/Maps/MyLevel"); Storage->SetScopeData<FEditingVerseScope>(LevelEditor, MoveTemp(LevelScope)); FEditingVerseScope PrefabScope; PrefabScope.EditingScopeVersePath = TEXT("/Game/Prefabs/MyPrefab"); Storage->SetScopeData<FEditingVerseScope>(PrefabEditor, MoveTemp(PrefabScope)); // PrefabEditor should see its own scope const FEditingVerseScope* PrefabData = Storage->GetScopeData<FEditingVerseScope>(PrefabEditor); TestNotNull(TEXT("PrefabEditor should have its own scope"), PrefabData); if (PrefabData) { TestEqual(TEXT("PrefabEditor scope"), PrefabData->EditingScopeVersePath, FString(TEXT("/Game/Prefabs/MyPrefab"))); } // LevelEditor should see its own scope const FEditingVerseScope* LevelData = Storage->GetScopeData<FEditingVerseScope>(LevelEditor); TestNotNull(TEXT("LevelEditor should have its own scope"), LevelData); if (LevelData) { TestEqual(TEXT("LevelEditor scope"), LevelData->EditingScopeVersePath, FString(TEXT("/Game/Maps/MyLevel"))); } // Root has no scope set -- should return nullptr const FEditingVerseScope* RootData = Storage->GetScopeData<FEditingVerseScope>(Root); TestNull(TEXT("Root should have no FEditingVerseScope"), RootData); }); })
638 Вызывает Describe("Edge", [this] { It(TEXT("RowNotInHierarchy"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 77}); // Row is not part of the scope hierarchy, should still check its own columns const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNotNull(TEXT("Should find data on the row itself"), Data); if (Data) { TestEqual(TEXT("Value should match"), Data->TestInt, 77); } }); It(TEXT("EmptyHierarchy"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); // No parent, no data const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNull(TEXT("No data on isolated row should return nullptr"), Data); }); })
667 Вызывает Describe("InvalidRow", [this] { It(TEXT("GetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(InvalidRowHandle); TestNull(TEXT("GetScopeData on InvalidRowHandle should return nullptr"), Data); }); It(TEXT("GetScopeDataVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(InvalidRowHandle); TestFalse(TEXT("GetScopeDataVersion on InvalidRowHandle should return invalid version"), V.IsValid()); }); It(TEXT("SetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(InvalidRowHandle, FTestColumnInt{.TestInt = 1}); TestFalse(TEXT("SetScopeData on InvalidRowHandle should return invalid version"), V.IsValid()); }); It(TEXT("RemoveScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(InvalidRowHandle); TestFalse(TEXT("RemoveScopeData on InvalidRowHandle should return false"), Deleted); }); It(TEXT("GetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = Storage->GetParentScope(InvalidRowHandle); TestEqual(TEXT("GetParentScope on InvalidRowHandle should return InvalidRowHandle"), Parent, InvalidRowHandle); }); It(TEXT("SetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { // Should not crash Storage->SetParentScope(InvalidRowHandle, InvalidRowHandle); }); It(TEXT("RemoveScopeRow"), EAsyncExecution::TaskGraphMainTick, [this]() { // Should not crash Storage->RemoveScopeRow(InvalidRowHandle); }); It(TEXT("GetAllVisibleScopeColumns"), EAsyncExecution::TaskGraphMainTick, [this]() { TArray<const UScriptStruct*> Columns = Storage->GetAllVisibleScopeColumns(InvalidRowHandle); TestEqual(TEXT("GetAllVisibleScopeColumns on InvalidRowHandle should return empty"), Columns.Num(), 0); }); It(TEXT("ReadViaTLSWhenUnset"), EAsyncExecution::TaskGraphMainTick, [this]() { SetCurrentScope(InvalidRowHandle); const FTestColumnInt* Data = GetScopeData<FTestColumnInt>(*Storage); TestNull(TEXT("GetScopeData via unset TLS should return nullptr"), Data); }); })
731 Вызывает Describe("DestroyedRow", [this] { It(TEXT("GetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 42}); Storage->RemoveScopeRow(Row); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNull(TEXT("GetScopeData on destroyed row should return nullptr"), Data); }); It(TEXT("GetScopeDataVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeRow(Row); FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestFalse(TEXT("GetScopeDataVersion on destroyed row should return invalid version"), V.IsValid()); }); It(TEXT("SetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->RemoveScopeRow(Row); FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); TestFalse(TEXT("SetScopeData on destroyed row should return invalid version"), V.IsValid()); }); It(TEXT("RemoveScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeRow(Row); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestFalse(TEXT("RemoveScopeData on destroyed row should return false"), Deleted); }); It(TEXT("GetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->RemoveScopeRow(Row); RowHandle Parent = Storage->GetParentScope(Row); TestEqual(TEXT("GetParentScope on destroyed row should return InvalidRowHandle"), Parent, InvalidRowHandle); }); It(TEXT("SetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); RowHandle Other = CreateRow(); Storage->RemoveScopeRow(Row); // Should not crash Storage->SetParentScope(Row, Other); }); It(TEXT("RemoveScopeRowTwice"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->RemoveScopeRow(Row); // Should not crash Storage->RemoveScopeRow(Row); }); It(TEXT("GetAllVisibleScopeColumns"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeRow(Row); TArray<const UScriptStruct*> Columns = Storage->GetAllVisibleScopeColumns(Row); TestEqual(TEXT("GetAllVisibleScopeColumns on destroyed row should return empty"), Columns.Num(), 0); }); })
```

<a id="sym-1583544"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 41 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0102()
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — [this]
42 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
43 Вызывает TestTrue(TEXT("TEDS ICoreProvider must be available"), Storage != nullptr)
44 Если (!Storage)
44   Завершает вызов без значения
47 Вызывает SetCurrentScope(InvalidRowHandle)
```

<a id="sym-1583545"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 51 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0202()
```

Лямбда AST · строки 51–61

```
50 Захват лямбды — [this]
52 Если (Storage)
54   Перебор — for (RowHandle Row : CreatedRows)
56     Вызывает Storage->RemoveScopeRow(Row)
59 Вызывает CreatedRows.Empty()
60 Вызывает SetCurrentScope(InvalidRowHandle)
```

<a id="sym-1583546"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 68 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302
```

Лямбда AST · строки 68–119

```
67 Захват лямбды — [this]
69 Вызывает It(TEXT("DefaultIsInvalid"), EAsyncExecution::TaskGraphMainTick, [this]() { TestEqual(TEXT("Default current context should be InvalidRowHandle"), GetCurrentScope(), InvalidRowHandle); })
75 Вызывает It(TEXT("SetAndGet"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); SetCurrentScope(Row); TestEqual(TEXT("GetCurrentScope should return the row we set"), GetCurrentScope(), Row); SetCurrentScope(InvalidRowHandle); })
84 Вызывает It(TEXT("ScopedPushRestore"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle RowA = CreateRow(); RowHandle RowB = CreateRow(); SetCurrentScope(RowA); { FPushScopeGuard Guard(RowB); TestEqual(TEXT("Inside scope: context should be RowB"), GetCurrentScope(), RowB); } TestEqual(TEXT("After scope: context should be restored to RowA"), GetCurrentScope(), RowA); SetCurrentScope(InvalidRowHandle); })
100 Вызывает It(TEXT("NestedScoped"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle RowA = CreateRow(); RowHandle RowB = CreateRow(); RowHandle RowC = CreateRow(); SetCurrentScope(RowA); { FPushScopeGuard Guard1(RowB); TestEqual(TEXT("Level 1: context should be RowB"), GetCurrentScope(), RowB); { FPushScopeGuard Guard2(RowC); TestEqual(TEXT("Level 2: context should be RowC"), GetCurrentScope(), RowC); } TestEqual(TEXT("Back to level 1: context should be RowB"), GetCurrentScope(), RowB); } TestEqual(TEXT("Back to original: context should be RowA"), GetCurrentScope(), RowA); SetCurrentScope(InvalidRowHandle); })
```

<a id="sym-1583547"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 70 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0402()
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [this]
71 Вызывает TestEqual(TEXT("Default current context should be InvalidRowHandle"), GetCurrentScope(), InvalidRowHandle)
```

<a id="sym-1583548"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 76 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0502()
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [this]
77 Объявляет — RowHandle Row = CreateRow();
78 Вызывает SetCurrentScope(Row)
79 Вызывает TestEqual(TEXT("GetCurrentScope should return the row we set"), GetCurrentScope(), Row)
81 Вызывает SetCurrentScope(InvalidRowHandle)
```

<a id="sym-1583549"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 85 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0602()
```

Лямбда AST · строки 85–98

```
84 Захват лямбды — [this]
86 Объявляет — RowHandle RowA = CreateRow();
87 Объявляет — RowHandle RowB = CreateRow();
89 Вызывает SetCurrentScope(RowA)
91 Объявляет — FPushScopeGuard Guard(RowB);
92 Вызывает TestEqual(TEXT("Inside scope: context should be RowB"), GetCurrentScope(), RowB)
95 Вызывает TestEqual(TEXT("After scope: context should be restored to RowA"), GetCurrentScope(), RowA)
97 Вызывает SetCurrentScope(InvalidRowHandle)
```

<a id="sym-1583550"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 101 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0302::__anon314489cf0702()
```

Лямбда AST · строки 101–118

```
100 Захват лямбды — [this]
102 Объявляет — RowHandle RowA = CreateRow();
103 Объявляет — RowHandle RowB = CreateRow();
104 Объявляет — RowHandle RowC = CreateRow();
106 Вызывает SetCurrentScope(RowA)
108 Объявляет — FPushScopeGuard Guard1(RowB);
109 Вызывает TestEqual(TEXT("Level 1: context should be RowB"), GetCurrentScope(), RowB)
111 Объявляет — FPushScopeGuard Guard2(RowC);
112 Вызывает TestEqual(TEXT("Level 2: context should be RowC"), GetCurrentScope(), RowC)
114 Вызывает TestEqual(TEXT("Back to level 1: context should be RowB"), GetCurrentScope(), RowB)
116 Вызывает TestEqual(TEXT("Back to original: context should be RowA"), GetCurrentScope(), RowA)
117 Вызывает SetCurrentScope(InvalidRowHandle)
```

<a id="sym-1583551"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 126 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0802
```

Лямбда AST · строки 126–145

```
125 Захват лямбды — [this]
127 Вызывает It(TEXT("AddScopeRow"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); CreatedRows.Add(Row); TestTrue(TEXT("AddScopeRow should return valid handle"), Row != InvalidRowHandle); })
135 Вызывает It(TEXT("ParentChild"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); Storage->SetParentScope(Child, Parent); RowHandle FoundParent = Storage->GetParentScope(Child); TestEqual(TEXT("GetParentScope should return the parent"), FoundParent, Parent); })
```

<a id="sym-1583552"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0802::__anon314489cf0902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 128 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0802::__anon314489cf0902()
```

Лямбда AST · строки 128–133

```
127 Захват лямбды — [this]
129 Объявляет — RowHandle Row = Storage->AddScopeRow();
130 Вызывает CreatedRows.Add(Row)
131 Вызывает TestTrue(TEXT("AddScopeRow should return valid handle"), Row != InvalidRowHandle)
```

<a id="sym-1583553"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0802::__anon314489cf0a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 136 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0802::__anon314489cf0a02()
```

Лямбда AST · строки 136–144

```
135 Захват лямбды — [this]
137 Объявляет — RowHandle Parent = CreateRow();
138 Объявляет — RowHandle Child = CreateRow();
139 Вызывает Storage->SetParentScope(Child, Parent)
141 Объявляет — RowHandle FoundParent = Storage->GetParentScope(Child);
142 Вызывает TestEqual(TEXT("GetParentScope should return the parent"), FoundParent, Parent)
```

<a id="sym-1583554"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 152 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02
```

Лямбда AST · строки 152–238

```
151 Захват лямбды — [this]
153 Вызывает It(TEXT("DirectColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 42}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNotNull(TEXT("Should find column on same row"), Data); if (Data) { TestEqual(TEXT("Column value should match"), Data->TestInt, 42); } })
166 Вызывает It(TEXT("InheritedColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 100}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("Should find inherited column from parent"), Data); if (Data) { TestEqual(TEXT("Inherited value should match parent"), Data->TestInt, 100); } })
182 Вызывает It(TEXT("OverrideColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 100}); Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 200}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("Should find overridden column"), Data); if (Data) { TestEqual(TEXT("Should return child value, not parent"), Data->TestInt, 200); } })
199 Вызывает It(TEXT("MissingColumn"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); const FTestColumnString* Data = Storage->GetScopeData<FTestColumnString>(Row); TestNull(TEXT("Missing column should return nullptr"), Data); })
206 Вызывает It(TEXT("UsesCurrentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 55}); SetCurrentScope(Row); const FTestColumnInt* Data = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("Should find data via current context"), Data); if (Data) { TestEqual(TEXT("Value should match"), Data->TestInt, 55); } SetCurrentScope(InvalidRowHandle); })
221 Вызывает It(TEXT("ThreeLevelInheritance"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Grandparent = CreateRow(); RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Grandparent, Parent); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Grandparent, FTestColumnInt{.TestInt = 999}); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("Should find column from grandparent"), Data); if (Data) { TestEqual(TEXT("Should be grandparent value"), Data->TestInt, 999); } })
```

<a id="sym-1583555"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 154 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0c02()
```

Лямбда AST · строки 154–164

```
153 Захват лямбды — [this]
155 Объявляет — RowHandle Row = CreateRow();
156 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 42})
158 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row);
159 Вызывает TestNotNull(TEXT("Should find column on same row"), Data)
160 Если (Data)
162   Вызывает TestEqual(TEXT("Column value should match"), Data->TestInt, 42)
```

<a id="sym-1583556"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 167 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0d02()
```

Лямбда AST · строки 167–180

```
166 Захват лямбды — [this]
168 Объявляет — RowHandle Parent = CreateRow();
169 Объявляет — RowHandle Child = CreateRow();
170 Вызывает SetupParentChild(Parent, Child)
172 Вызывает Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 100})
174 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child);
175 Вызывает TestNotNull(TEXT("Should find inherited column from parent"), Data)
176 Если (Data)
178   Вызывает TestEqual(TEXT("Inherited value should match parent"), Data->TestInt, 100)
```

<a id="sym-1583557"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 183 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0e02()
```

Лямбда AST · строки 183–197

```
182 Захват лямбды — [this]
184 Объявляет — RowHandle Parent = CreateRow();
185 Объявляет — RowHandle Child = CreateRow();
186 Вызывает SetupParentChild(Parent, Child)
188 Вызывает Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 100})
189 Вызывает Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 200})
191 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child);
192 Вызывает TestNotNull(TEXT("Should find overridden column"), Data)
193 Если (Data)
195   Вызывает TestEqual(TEXT("Should return child value, not parent"), Data->TestInt, 200)
```

<a id="sym-1583558"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 200 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf0f02()
```

Лямбда AST · строки 200–204

```
199 Захват лямбды — [this]
201 Объявляет — RowHandle Row = CreateRow();
202 Объявляет — const FTestColumnString* Data = Storage->GetScopeData<FTestColumnString>(Row);
203 Вызывает TestNull(TEXT("Missing column should return nullptr"), Data)
```

<a id="sym-1583559"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf1002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 207 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf1002()
```

Лямбда AST · строки 207–219

```
206 Захват лямбды — [this]
208 Объявляет — RowHandle Row = CreateRow();
209 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 55})
211 Вызывает SetCurrentScope(Row)
212 Объявляет — const FTestColumnInt* Data = GetScopeData<FTestColumnInt>(*Storage);
213 Вызывает TestNotNull(TEXT("Should find data via current context"), Data)
214 Если (Data)
216   Вызывает TestEqual(TEXT("Value should match"), Data->TestInt, 55)
218 Вызывает SetCurrentScope(InvalidRowHandle)
```

<a id="sym-1583560"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf1102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 222 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf0b02::__anon314489cf1102()
```

Лямбда AST · строки 222–237

```
221 Захват лямбды — [this]
223 Объявляет — RowHandle Grandparent = CreateRow();
224 Объявляет — RowHandle Parent = CreateRow();
225 Объявляет — RowHandle Child = CreateRow();
226 Вызывает SetupParentChild(Grandparent, Parent)
227 Вызывает SetupParentChild(Parent, Child)
229 Вызывает Storage->SetScopeData<FTestColumnInt>(Grandparent, FTestColumnInt{.TestInt = 999})
231 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child);
232 Вызывает TestNotNull(TEXT("Should find column from grandparent"), Data)
233 Если (Data)
235   Вызывает TestEqual(TEXT("Should be grandparent value"), Data->TestInt, 999)
```

<a id="sym-1583561"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 245 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202
```

Лямбда AST · строки 245–331

```
244 Захват лямбды — [this]
246 Вызывает It(TEXT("SetReturnsValid"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); TestTrue(TEXT("Version from SetScopeData should be valid"), V.IsValid()); })
253 Вызывает It(TEXT("SetIncrements"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); FScopeDataVersion V2 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 2}); TestTrue(TEXT("Two updates should return different versions"), V1 != V2); })
261 Вызывает It(TEXT("ReadVersionMatches"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestTrue(TEXT("GetScopeDataVersion should match last update"), V1 == V2); })
269 Вызывает It(TEXT("DeleteReturnsTrue"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestTrue(TEXT("RemoveScopeData should return true when column existed"), Deleted); })
277 Вызывает It(TEXT("DeleteReturnsFalse"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestFalse(TEXT("RemoveScopeData should return false when column absent"), Deleted); })
284 Вызывает It(TEXT("DeleteClearsVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeData<FTestColumnInt>(Row); FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestFalse(TEXT("Version should be invalid after delete (column gone, walk finds nothing)"), V.IsValid()); })
294 Вызывает It(TEXT("DeleteVersionDiffers"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion VUpdate = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeData<FTestColumnInt>(Row); FScopeDataVersion VDelete = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestTrue(TEXT("Version after delete should differ from update version"), VUpdate != VDelete); })
304 Вызывает It(TEXT("SetAfterDelete"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeData<FTestColumnInt>(Row); FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row); FScopeDataVersion V3 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 2}); TestTrue(TEXT("V1 != V2 (update vs delete)"), V1 != V2); TestTrue(TEXT("V2 != V3 (delete vs re-update)"), V2 != V3); TestTrue(TEXT("V3 should be valid"), V3.IsValid()); // Verify the data is actually back const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNotNull(TEXT("Column should exist after re-update"), Data); if (Data) { TestEqual(TEXT("Re-updated value should match"), Data->TestInt, 2); } })
325 Вызывает It(TEXT("NeverSetIsInvalid"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestFalse(TEXT("Version for never-set column should be invalid"), V.IsValid()); })
```

<a id="sym-1583562"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 247 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1302()
```

Лямбда AST · строки 247–251

```
246 Захват лямбды — [this]
248 Объявляет — RowHandle Row = CreateRow();
249 Объявляет — FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
250 Вызывает TestTrue(TEXT("Version from SetScopeData should be valid"), V.IsValid())
```

<a id="sym-1583563"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 254 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1402()
```

Лямбда AST · строки 254–259

```
253 Захват лямбды — [this]
255 Объявляет — RowHandle Row = CreateRow();
256 Объявляет — FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
257 Объявляет — FScopeDataVersion V2 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 2});
258 Вызывает TestTrue(TEXT("Two updates should return different versions"), V1 != V2)
```

<a id="sym-1583564"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 262 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1502()
```

Лямбда AST · строки 262–267

```
261 Захват лямбды — [this]
263 Объявляет — RowHandle Row = CreateRow();
264 Объявляет — FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
265 Объявляет — FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
266 Вызывает TestTrue(TEXT("GetScopeDataVersion should match last update"), V1 == V2)
```

<a id="sym-1583565"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 270 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1602()
```

Лямбда AST · строки 270–275

```
269 Захват лямбды — [this]
271 Объявляет — RowHandle Row = CreateRow();
272 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1})
273 Объявляет — bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row);
274 Вызывает TestTrue(TEXT("RemoveScopeData should return true when column existed"), Deleted)
```

<a id="sym-1583566"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 278 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1702()
```

Лямбда AST · строки 278–282

```
277 Захват лямбды — [this]
279 Объявляет — RowHandle Row = CreateRow();
280 Объявляет — bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row);
281 Вызывает TestFalse(TEXT("RemoveScopeData should return false when column absent"), Deleted)
```

<a id="sym-1583567"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 285 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1802()
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [this]
286 Объявляет — RowHandle Row = CreateRow();
287 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1})
288 Вызывает Storage->RemoveScopeData<FTestColumnInt>(Row)
290 Объявляет — FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
291 Вызывает TestFalse(TEXT("Version should be invalid after delete (column gone, walk finds nothing)"), V.IsValid())
```

<a id="sym-1583568"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 295 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1902()
```

Лямбда AST · строки 295–302

```
294 Захват лямбды — [this]
296 Объявляет — RowHandle Row = CreateRow();
297 Объявляет — FScopeDataVersion VUpdate = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
298 Вызывает Storage->RemoveScopeData<FTestColumnInt>(Row)
299 Объявляет — FScopeDataVersion VDelete = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
301 Вызывает TestTrue(TEXT("Version after delete should differ from update version"), VUpdate != VDelete)
```

<a id="sym-1583569"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 305 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1a02()
```

Лямбда AST · строки 305–323

```
304 Захват лямбды — [this]
306 Объявляет — RowHandle Row = CreateRow();
307 Объявляет — FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
308 Вызывает Storage->RemoveScopeData<FTestColumnInt>(Row)
309 Объявляет — FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
310 Объявляет — FScopeDataVersion V3 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 2});
312 Вызывает TestTrue(TEXT("V1 != V2 (update vs delete)"), V1 != V2)
313 Вызывает TestTrue(TEXT("V2 != V3 (delete vs re-update)"), V2 != V3)
314 Вызывает TestTrue(TEXT("V3 should be valid"), V3.IsValid())
317 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row);
318 Вызывает TestNotNull(TEXT("Column should exist after re-update"), Data)
319 Если (Data)
321   Вызывает TestEqual(TEXT("Re-updated value should match"), Data->TestInt, 2)
```

<a id="sym-1583570"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 326 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1202::__anon314489cf1b02()
```

Лямбда AST · строки 326–330

```
325 Захват лямбды — [this]
327 Объявляет — RowHandle Row = CreateRow();
328 Объявляет — FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
329 Вызывает TestFalse(TEXT("Version for never-set column should be invalid"), V.IsValid())
```

<a id="sym-1583571"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 338 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02
```

Лямбда AST · строки 338–388

```
337 Захват лямбды — [this]
339 Вызывает It(TEXT("InheritedVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); FScopeDataVersion VParent = Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child); TestTrue(TEXT("Hierarchy version from child should be valid"), VFromChild.IsValid()); TestTrue(TEXT("Hierarchy version should match parent's version"), VParent == VFromChild); })
352 Вызывает It(TEXT("OverriddenVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); FScopeDataVersion VChild = Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 20}); FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child); TestTrue(TEXT("Should get child's version, not parent's"), VChild == VFromChild); })
365 Вызывает It(TEXT("DeleteOnChildFallsToParent"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); FScopeDataVersion VParent = Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 20}); Storage->RemoveScopeData<FTestColumnInt>(Child); // The child's version map entry was removed on delete, so the hierarchy walk // falls through to the parent. FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child); TestTrue(TEXT("After delete, hierarchy version should still be valid"), VFromChild.IsValid()); // The actual data lookup should now fall through to parent const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child); TestNotNull(TEXT("GetScopeData should fall through to parent"), Data); if (Data) { TestEqual(TEXT("Data should come from parent"), Data->TestInt, 10); } })
```

<a id="sym-1583572"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02::__anon314489cf1d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 340 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02::__anon314489cf1d02()
```

Лямбда AST · строки 340–350

```
339 Захват лямбды — [this]
341 Объявляет — RowHandle Parent = CreateRow();
342 Объявляет — RowHandle Child = CreateRow();
343 Вызывает SetupParentChild(Parent, Child)
345 Объявляет — FScopeDataVersion VParent = Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10});
346 Объявляет — FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child);
348 Вызывает TestTrue(TEXT("Hierarchy version from child should be valid"), VFromChild.IsValid())
349 Вызывает TestTrue(TEXT("Hierarchy version should match parent's version"), VParent == VFromChild)
```

<a id="sym-1583573"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02::__anon314489cf1e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 353 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02::__anon314489cf1e02()
```

Лямбда AST · строки 353–363

```
352 Захват лямбды — [this]
354 Объявляет — RowHandle Parent = CreateRow();
355 Объявляет — RowHandle Child = CreateRow();
356 Вызывает SetupParentChild(Parent, Child)
358 Вызывает Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10})
359 Объявляет — FScopeDataVersion VChild = Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 20});
361 Объявляет — FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child);
362 Вызывает TestTrue(TEXT("Should get child's version, not parent's"), VChild == VFromChild)
```

<a id="sym-1583574"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02::__anon314489cf1f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 366 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf1c02::__anon314489cf1f02()
```

Лямбда AST · строки 366–387

```
365 Захват лямбды — [this]
367 Объявляет — RowHandle Parent = CreateRow();
368 Объявляет — RowHandle Child = CreateRow();
369 Вызывает SetupParentChild(Parent, Child)
371 Объявляет — FScopeDataVersion VParent = Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10});
372 Вызывает Storage->SetScopeData<FTestColumnInt>(Child, FTestColumnInt{.TestInt = 20})
373 Вызывает Storage->RemoveScopeData<FTestColumnInt>(Child)
377 Объявляет — FScopeDataVersion VFromChild = Storage->GetScopeDataVersion<FTestColumnInt>(Child);
378 Вызывает TestTrue(TEXT("After delete, hierarchy version should still be valid"), VFromChild.IsValid())
381 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Child);
382 Вызывает TestNotNull(TEXT("GetScopeData should fall through to parent"), Data)
383 Если (Data)
385   Вызывает TestEqual(TEXT("Data should come from parent"), Data->TestInt, 10)
```

<a id="sym-1583575"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 395 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002
```

Лямбда AST · строки 395–504

```
394 Захват лямбды — [this]
396 Вызывает It(TEXT("FullWorkflow"), EAsyncExecution::TaskGraphMainTick, [this]() { // Build 3-level hierarchy: Root -> Mid -> Leaf RowHandle Root = CreateRow(); RowHandle Mid = CreateRow(); RowHandle Leaf = CreateRow(); SetupParentChild(Root, Mid); SetupParentChild(Mid, Leaf); // Publish on root FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Root, FTestColumnInt{.TestInt = 42}); TestTrue(TEXT("V1 should be valid"), V1.IsValid()); // Read from leaf const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Leaf); TestNotNull(TEXT("Leaf should inherit from root"), Data); if (Data) { TestEqual(TEXT("Inherited value should be 42"), Data->TestInt, 42); } // Detect version change on update FScopeDataVersion V2 = Storage->SetScopeData<FTestColumnInt>(Root, FTestColumnInt{.TestInt = 99}); TestTrue(TEXT("Version should change after update"), V1 != V2); // Verify new value propagates Data = Storage->GetScopeData<FTestColumnInt>(Leaf); TestNotNull(TEXT("Leaf should still inherit"), Data); if (Data) { TestEqual(TEXT("Updated value should be 99"), Data->TestInt, 99); } })
430 Вызывает It(TEXT("ScopedCallStack"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle RowA = CreateRow(); RowHandle RowB = CreateRow(); Storage->SetScopeData<FTestColumnInt>(RowA, FTestColumnInt{.TestInt = 1}); Storage->SetScopeData<FTestColumnInt>(RowB, FTestColumnInt{.TestInt = 2}); { FPushScopeGuard GuardA(RowA); const FTestColumnInt* DataA = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("Level A: should find data"), DataA); if (DataA) { TestEqual(TEXT("Level A value"), DataA->TestInt, 1); } { FPushScopeGuard GuardB(RowB); const FTestColumnInt* DataB = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("Level B: should find data"), DataB); if (DataB) { TestEqual(TEXT("Level B value"), DataB->TestInt, 2); } } const FTestColumnInt* DataAfter = GetScopeData<FTestColumnInt>(*Storage); TestNotNull(TEXT("After B scope: should find A's data"), DataAfter); if (DataAfter) { TestEqual(TEXT("Should be A's value again"), DataAfter->TestInt, 1); } } })
465 Вызывает It(TEXT("MultipleColumnTypes"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10}); FTestColumnString StrColumn; StrColumn.TestString = TEXT("hello"); Storage->SetScopeData<FTestColumnString>(Child, MoveTemp(StrColumn)); const FTestColumnInt* IntData = Storage->GetScopeData<FTestColumnInt>(Child); const FTestColumnString* StrData = Storage->GetScopeData<FTestColumnString>(Child); TestNotNull(TEXT("Int from parent should be found"), IntData); TestNotNull(TEXT("String from child should be found"), StrData); if (IntData) { TestEqual(TEXT("Int value from parent"), IntData->TestInt, 10); } if (StrData) { TestEqual(TEXT("String value from child"), StrData->TestString, FString(TEXT("hello"))); } })
491 Вызывает It(TEXT("DeleteAndReAdd"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestTrue(TEXT("Delete should succeed"), Deleted); FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row); FScopeDataVersion V3 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 3}); TestTrue(TEXT("V1 != V2"), V1 != V2); TestTrue(TEXT("V2 != V3"), V2 != V3); TestTrue(TEXT("V1 != V3"), V1 != V3); })
```

<a id="sym-1583576"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 397 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2102()
```

Лямбда AST · строки 397–428

```
396 Захват лямбды — [this]
399 Объявляет — RowHandle Root = CreateRow();
400 Объявляет — RowHandle Mid = CreateRow();
401 Объявляет — RowHandle Leaf = CreateRow();
402 Вызывает SetupParentChild(Root, Mid)
403 Вызывает SetupParentChild(Mid, Leaf)
406 Объявляет — FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Root, FTestColumnInt{.TestInt = 42});
407 Вызывает TestTrue(TEXT("V1 should be valid"), V1.IsValid())
410 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Leaf);
411 Вызывает TestNotNull(TEXT("Leaf should inherit from root"), Data)
412 Если (Data)
414   Вызывает TestEqual(TEXT("Inherited value should be 42"), Data->TestInt, 42)
418 Объявляет — FScopeDataVersion V2 = Storage->SetScopeData<FTestColumnInt>(Root, FTestColumnInt{.TestInt = 99});
419 Вызывает TestTrue(TEXT("Version should change after update"), V1 != V2)
422 Записывает в Data значение Storage->GetScopeData<FTestColumnInt>(Leaf)
423 Вызывает TestNotNull(TEXT("Leaf should still inherit"), Data)
424 Если (Data)
426   Вызывает TestEqual(TEXT("Updated value should be 99"), Data->TestInt, 99)
```

<a id="sym-1583577"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 431 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2202()
```

Лямбда AST · строки 431–463

```
430 Захват лямбды — [this]
432 Объявляет — RowHandle RowA = CreateRow();
433 Объявляет — RowHandle RowB = CreateRow();
434 Вызывает Storage->SetScopeData<FTestColumnInt>(RowA, FTestColumnInt{.TestInt = 1})
435 Вызывает Storage->SetScopeData<FTestColumnInt>(RowB, FTestColumnInt{.TestInt = 2})
438 Объявляет — FPushScopeGuard GuardA(RowA);
439 Объявляет — const FTestColumnInt* DataA = GetScopeData<FTestColumnInt>(*Storage);
440 Вызывает TestNotNull(TEXT("Level A: should find data"), DataA)
441 Если (DataA)
443   Вызывает TestEqual(TEXT("Level A value"), DataA->TestInt, 1)
447 Объявляет — FPushScopeGuard GuardB(RowB);
448 Объявляет — const FTestColumnInt* DataB = GetScopeData<FTestColumnInt>(*Storage);
449 Вызывает TestNotNull(TEXT("Level B: should find data"), DataB)
450 Если (DataB)
452   Вызывает TestEqual(TEXT("Level B value"), DataB->TestInt, 2)
456 Объявляет — const FTestColumnInt* DataAfter = GetScopeData<FTestColumnInt>(*Storage);
457 Вызывает TestNotNull(TEXT("After B scope: should find A's data"), DataAfter)
458 Если (DataAfter)
460   Вызывает TestEqual(TEXT("Should be A's value again"), DataAfter->TestInt, 1)
```

<a id="sym-1583578"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 466 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2302()
```

Лямбда AST · строки 466–489

```
465 Захват лямбды — [this]
467 Объявляет — RowHandle Parent = CreateRow();
468 Объявляет — RowHandle Child = CreateRow();
469 Вызывает SetupParentChild(Parent, Child)
471 Вызывает Storage->SetScopeData<FTestColumnInt>(Parent, FTestColumnInt{.TestInt = 10})
472 Объявляет — FTestColumnString StrColumn;
473 Записывает в StrColumn.TestString значение TEXT("hello")
474 Вызывает Storage->SetScopeData<FTestColumnString>(Child, MoveTemp(StrColumn))
476 Объявляет — const FTestColumnInt* IntData = Storage->GetScopeData<FTestColumnInt>(Child);
477 Объявляет — const FTestColumnString* StrData = Storage->GetScopeData<FTestColumnString>(Child);
479 Вызывает TestNotNull(TEXT("Int from parent should be found"), IntData)
480 Вызывает TestNotNull(TEXT("String from child should be found"), StrData)
481 Если (IntData)
483   Вызывает TestEqual(TEXT("Int value from parent"), IntData->TestInt, 10)
485 Если (StrData)
487   Вызывает TestEqual(TEXT("String value from child"), StrData->TestString, FString(TEXT("hello")))
```

<a id="sym-1583579"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 492 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2002::__anon314489cf2402()
```

Лямбда AST · строки 492–503

```
491 Захват лямбды — [this]
493 Объявляет — RowHandle Row = CreateRow();
494 Объявляет — FScopeDataVersion V1 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
495 Объявляет — bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row);
496 Вызывает TestTrue(TEXT("Delete should succeed"), Deleted)
497 Объявляет — FScopeDataVersion V2 = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
498 Объявляет — FScopeDataVersion V3 = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 3});
500 Вызывает TestTrue(TEXT("V1 != V2"), V1 != V2)
501 Вызывает TestTrue(TEXT("V2 != V3"), V2 != V3)
502 Вызывает TestTrue(TEXT("V1 != V3"), V1 != V3)
```

<a id="sym-1583580"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 511 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502
```

Лямбда AST · строки 511–632

```
510 Захват лямбды — [this]
512 Вызывает It(TEXT("SetAndReadOnSameRow"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FEditingVerseScope Scope; Scope.EditingScopeVersePath = TEXT("/TestDomain/TestScope"); Storage->SetScopeData<FEditingVerseScope>(Row, MoveTemp(Scope)); const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Row); TestNotNull(TEXT("Should find FEditingVerseScope on same row"), Data); if (Data) { TestEqual(TEXT("VersePath should match"), Data->EditingScopeVersePath, FString(TEXT("/TestDomain/TestScope"))); } })
527 Вызывает It(TEXT("InheritedFromParent"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Parent, Child); FEditingVerseScope Scope; Scope.EditingScopeVersePath = TEXT("/Game/Maps/TestLevel"); Storage->SetScopeData<FEditingVerseScope>(Parent, MoveTemp(Scope)); const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Child); TestNotNull(TEXT("Child should inherit FEditingVerseScope from parent"), Data); if (Data) { TestEqual(TEXT("Inherited path should match parent"), Data->EditingScopeVersePath, FString(TEXT("/Game/Maps/TestLevel"))); } })
546 Вызывает It(TEXT("ChildOverridesParent"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Root = CreateRow(); RowHandle Child = CreateRow(); SetupParentChild(Root, Child); FEditingVerseScope RootScope; RootScope.EditingScopeVersePath = TEXT("/Game/Maps/TestLevel"); Storage->SetScopeData<FEditingVerseScope>(Root, MoveTemp(RootScope)); FEditingVerseScope ChildScope; ChildScope.EditingScopeVersePath = TEXT("/Game/Prefabs/TestPrefab"); Storage->SetScopeData<FEditingVerseScope>(Child, MoveTemp(ChildScope)); const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Child); TestNotNull(TEXT("Should find overridden FEditingVerseScope"), Data); if (Data) { TestEqual(TEXT("Should return child scope, not parent"), Data->EditingScopeVersePath, FString(TEXT("/Game/Prefabs/TestPrefab"))); } // Parent should still have its own scope const FEditingVerseScope* ParentData = Storage->GetScopeData<FEditingVerseScope>(Root); TestNotNull(TEXT("Parent should still have its scope"), ParentData); if (ParentData) { TestEqual(TEXT("Parent scope should be unchanged"), ParentData->EditingScopeVersePath, FString(TEXT("/Game/Maps/TestLevel"))); } })
578 Вызывает It(TEXT("ReadViaTLS"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); FEditingVerseScope Scope; Scope.EditingScopeVersePath = TEXT("/TLS/TestScope"); Storage->SetScopeData<FEditingVerseScope>(Row, MoveTemp(Scope)); FPushScopeGuard Guard(Row); const FEditingVerseScope* Data = GetScopeData<FEditingVerseScope>(*Storage); TestNotNull(TEXT("Should find FEditingVerseScope via TLS current context"), Data); if (Data) { TestEqual(TEXT("TLS-based read should return correct path"), Data->EditingScopeVersePath, FString(TEXT("/TLS/TestScope"))); } })
595 Вызывает It(TEXT("ThreeLevelHierarchy"), EAsyncExecution::TaskGraphMainTick, [this]() { // Simulate Root -> LevelEditor -> PrefabEditor hierarchy RowHandle Root = CreateRow(); RowHandle LevelEditor = CreateRow(); RowHandle PrefabEditor = CreateRow(); SetupParentChild(Root, LevelEditor); SetupParentChild(LevelEditor, PrefabEditor); FEditingVerseScope LevelScope; LevelScope.EditingScopeVersePath = TEXT("/Game/Maps/MyLevel"); Storage->SetScopeData<FEditingVerseScope>(LevelEditor, MoveTemp(LevelScope)); FEditingVerseScope PrefabScope; PrefabScope.EditingScopeVersePath = TEXT("/Game/Prefabs/MyPrefab"); Storage->SetScopeData<FEditingVerseScope>(PrefabEditor, MoveTemp(PrefabScope)); // PrefabEditor should see its own scope const FEditingVerseScope* PrefabData = Storage->GetScopeData<FEditingVerseScope>(PrefabEditor); TestNotNull(TEXT("PrefabEditor should have its own scope"), PrefabData); if (PrefabData) { TestEqual(TEXT("PrefabEditor scope"), PrefabData->EditingScopeVersePath, FString(TEXT("/Game/Prefabs/MyPrefab"))); } // LevelEditor should see its own scope const FEditingVerseScope* LevelData = Storage->GetScopeData<FEditingVerseScope>(LevelEditor); TestNotNull(TEXT("LevelEditor should have its own scope"), LevelData); if (LevelData) { TestEqual(TEXT("LevelEditor scope"), LevelData->EditingScopeVersePath, FString(TEXT("/Game/Maps/MyLevel"))); } // Root has no scope set -- should return nullptr const FEditingVerseScope* RootData = Storage->GetScopeData<FEditingVerseScope>(Root); TestNull(TEXT("Root should have no FEditingVerseScope"), RootData); })
```

<a id="sym-1583581"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 513 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2602()
```

Лямбда AST · строки 513–525

```
512 Захват лямбды — [this]
514 Объявляет — RowHandle Row = CreateRow();
515 Объявляет — FEditingVerseScope Scope;
516 Записывает в Scope.EditingScopeVersePath значение TEXT("/TestDomain/TestScope")
517 Вызывает Storage->SetScopeData<FEditingVerseScope>(Row, MoveTemp(Scope))
519 Объявляет — const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Row);
520 Вызывает TestNotNull(TEXT("Should find FEditingVerseScope on same row"), Data)
521 Если (Data)
523   Вызывает TestEqual(TEXT("VersePath should match"), Data->EditingScopeVersePath, FString(TEXT("/TestDomain/TestScope")))
```

<a id="sym-1583582"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 528 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2702()
```

Лямбда AST · строки 528–544

```
527 Захват лямбды — [this]
529 Объявляет — RowHandle Parent = CreateRow();
530 Объявляет — RowHandle Child = CreateRow();
531 Вызывает SetupParentChild(Parent, Child)
533 Объявляет — FEditingVerseScope Scope;
534 Записывает в Scope.EditingScopeVersePath значение TEXT("/Game/Maps/TestLevel")
535 Вызывает Storage->SetScopeData<FEditingVerseScope>(Parent, MoveTemp(Scope))
537 Объявляет — const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Child);
538 Вызывает TestNotNull(TEXT("Child should inherit FEditingVerseScope from parent"), Data)
539 Если (Data)
541   Вызывает TestEqual(TEXT("Inherited path should match parent"), Data->EditingScopeVersePath, FString(TEXT("/Game/Maps/TestLevel")))
```

<a id="sym-1583583"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 547 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2802()
```

Лямбда AST · строки 547–576

```
546 Захват лямбды — [this]
548 Объявляет — RowHandle Root = CreateRow();
549 Объявляет — RowHandle Child = CreateRow();
550 Вызывает SetupParentChild(Root, Child)
552 Объявляет — FEditingVerseScope RootScope;
553 Записывает в RootScope.EditingScopeVersePath значение TEXT("/Game/Maps/TestLevel")
554 Вызывает Storage->SetScopeData<FEditingVerseScope>(Root, MoveTemp(RootScope))
556 Объявляет — FEditingVerseScope ChildScope;
557 Записывает в ChildScope.EditingScopeVersePath значение TEXT("/Game/Prefabs/TestPrefab")
558 Вызывает Storage->SetScopeData<FEditingVerseScope>(Child, MoveTemp(ChildScope))
560 Объявляет — const FEditingVerseScope* Data = Storage->GetScopeData<FEditingVerseScope>(Child);
561 Вызывает TestNotNull(TEXT("Should find overridden FEditingVerseScope"), Data)
562 Если (Data)
564   Вызывает TestEqual(TEXT("Should return child scope, not parent"), Data->EditingScopeVersePath, FString(TEXT("/Game/Prefabs/TestPrefab")))
569 Объявляет — const FEditingVerseScope* ParentData = Storage->GetScopeData<FEditingVerseScope>(Root);
570 Вызывает TestNotNull(TEXT("Parent should still have its scope"), ParentData)
571 Если (ParentData)
573   Вызывает TestEqual(TEXT("Parent scope should be unchanged"), ParentData->EditingScopeVersePath, FString(TEXT("/Game/Maps/TestLevel")))
```

<a id="sym-1583584"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 579 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2902()
```

Лямбда AST · строки 579–593

```
578 Захват лямбды — [this]
580 Объявляет — RowHandle Row = CreateRow();
581 Объявляет — FEditingVerseScope Scope;
582 Записывает в Scope.EditingScopeVersePath значение TEXT("/TLS/TestScope")
583 Вызывает Storage->SetScopeData<FEditingVerseScope>(Row, MoveTemp(Scope))
585 Объявляет — FPushScopeGuard Guard(Row);
586 Объявляет — const FEditingVerseScope* Data = GetScopeData<FEditingVerseScope>(*Storage);
587 Вызывает TestNotNull(TEXT("Should find FEditingVerseScope via TLS current context"), Data)
588 Если (Data)
590   Вызывает TestEqual(TEXT("TLS-based read should return correct path"), Data->EditingScopeVersePath, FString(TEXT("/TLS/TestScope")))
```

<a id="sym-1583585"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 596 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2502::__anon314489cf2a02()
```

Лямбда AST · строки 596–631

```
595 Захват лямбды — [this]
598 Объявляет — RowHandle Root = CreateRow();
599 Объявляет — RowHandle LevelEditor = CreateRow();
600 Объявляет — RowHandle PrefabEditor = CreateRow();
601 Вызывает SetupParentChild(Root, LevelEditor)
602 Вызывает SetupParentChild(LevelEditor, PrefabEditor)
604 Объявляет — FEditingVerseScope LevelScope;
605 Записывает в LevelScope.EditingScopeVersePath значение TEXT("/Game/Maps/MyLevel")
606 Вызывает Storage->SetScopeData<FEditingVerseScope>(LevelEditor, MoveTemp(LevelScope))
608 Объявляет — FEditingVerseScope PrefabScope;
609 Записывает в PrefabScope.EditingScopeVersePath значение TEXT("/Game/Prefabs/MyPrefab")
610 Вызывает Storage->SetScopeData<FEditingVerseScope>(PrefabEditor, MoveTemp(PrefabScope))
613 Объявляет — const FEditingVerseScope* PrefabData = Storage->GetScopeData<FEditingVerseScope>(PrefabEditor);
614 Вызывает TestNotNull(TEXT("PrefabEditor should have its own scope"), PrefabData)
615 Если (PrefabData)
617   Вызывает TestEqual(TEXT("PrefabEditor scope"), PrefabData->EditingScopeVersePath, FString(TEXT("/Game/Prefabs/MyPrefab")))
621 Объявляет — const FEditingVerseScope* LevelData = Storage->GetScopeData<FEditingVerseScope>(LevelEditor);
622 Вызывает TestNotNull(TEXT("LevelEditor should have its own scope"), LevelData)
623 Если (LevelData)
625   Вызывает TestEqual(TEXT("LevelEditor scope"), LevelData->EditingScopeVersePath, FString(TEXT("/Game/Maps/MyLevel")))
629 Объявляет — const FEditingVerseScope* RootData = Storage->GetScopeData<FEditingVerseScope>(Root);
630 Вызывает TestNull(TEXT("Root should have no FEditingVerseScope"), RootData)
```

<a id="sym-1583586"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 639 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2b02
```

Лямбда AST · строки 639–661

```
638 Захват лямбды — [this]
640 Вызывает It(TEXT("RowNotInHierarchy"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 77}); // Row is not part of the scope hierarchy, should still check its own columns const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNotNull(TEXT("Should find data on the row itself"), Data); if (Data) { TestEqual(TEXT("Value should match"), Data->TestInt, 77); } })
654 Вызывает It(TEXT("EmptyHierarchy"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = CreateRow(); // No parent, no data const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNull(TEXT("No data on isolated row should return nullptr"), Data); })
```

<a id="sym-1583587"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2b02::__anon314489cf2c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 641 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2b02::__anon314489cf2c02()
```

Лямбда AST · строки 641–652

```
640 Захват лямбды — [this]
642 Объявляет — RowHandle Row = CreateRow();
643 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 77})
646 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row);
647 Вызывает TestNotNull(TEXT("Should find data on the row itself"), Data)
648 Если (Data)
650   Вызывает TestEqual(TEXT("Value should match"), Data->TestInt, 77)
```

<a id="sym-1583588"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2b02::__anon314489cf2d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 655 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2b02::__anon314489cf2d02()
```

Лямбда AST · строки 655–660

```
654 Захват лямбды — [this]
656 Объявляет — RowHandle Row = CreateRow();
658 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row);
659 Вызывает TestNull(TEXT("No data on isolated row should return nullptr"), Data)
```

<a id="sym-1583589"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 668 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02
```

Лямбда AST · строки 668–725

```
667 Захват лямбды — [this]
669 Вызывает It(TEXT("GetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(InvalidRowHandle); TestNull(TEXT("GetScopeData on InvalidRowHandle should return nullptr"), Data); })
675 Вызывает It(TEXT("GetScopeDataVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(InvalidRowHandle); TestFalse(TEXT("GetScopeDataVersion on InvalidRowHandle should return invalid version"), V.IsValid()); })
681 Вызывает It(TEXT("SetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(InvalidRowHandle, FTestColumnInt{.TestInt = 1}); TestFalse(TEXT("SetScopeData on InvalidRowHandle should return invalid version"), V.IsValid()); })
687 Вызывает It(TEXT("RemoveScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(InvalidRowHandle); TestFalse(TEXT("RemoveScopeData on InvalidRowHandle should return false"), Deleted); })
693 Вызывает It(TEXT("GetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Parent = Storage->GetParentScope(InvalidRowHandle); TestEqual(TEXT("GetParentScope on InvalidRowHandle should return InvalidRowHandle"), Parent, InvalidRowHandle); })
700 Вызывает It(TEXT("SetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { // Should not crash Storage->SetParentScope(InvalidRowHandle, InvalidRowHandle); })
706 Вызывает It(TEXT("RemoveScopeRow"), EAsyncExecution::TaskGraphMainTick, [this]() { // Should not crash Storage->RemoveScopeRow(InvalidRowHandle); })
712 Вызывает It(TEXT("GetAllVisibleScopeColumns"), EAsyncExecution::TaskGraphMainTick, [this]() { TArray<const UScriptStruct*> Columns = Storage->GetAllVisibleScopeColumns(InvalidRowHandle); TestEqual(TEXT("GetAllVisibleScopeColumns on InvalidRowHandle should return empty"), Columns.Num(), 0); })
719 Вызывает It(TEXT("ReadViaTLSWhenUnset"), EAsyncExecution::TaskGraphMainTick, [this]() { SetCurrentScope(InvalidRowHandle); const FTestColumnInt* Data = GetScopeData<FTestColumnInt>(*Storage); TestNull(TEXT("GetScopeData via unset TLS should return nullptr"), Data); })
```

<a id="sym-1583590"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf2f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 670 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf2f02()
```

Лямбда AST · строки 670–673

```
669 Захват лямбды — [this]
671 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(InvalidRowHandle);
672 Вызывает TestNull(TEXT("GetScopeData on InvalidRowHandle should return nullptr"), Data)
```

<a id="sym-1583591"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 676 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3002()
```

Лямбда AST · строки 676–679

```
675 Захват лямбды — [this]
677 Объявляет — FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(InvalidRowHandle);
678 Вызывает TestFalse(TEXT("GetScopeDataVersion on InvalidRowHandle should return invalid version"), V.IsValid())
```

<a id="sym-1583592"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 682 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3102()
```

Лямбда AST · строки 682–685

```
681 Захват лямбды — [this]
683 Объявляет — FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(InvalidRowHandle, FTestColumnInt{.TestInt = 1});
684 Вызывает TestFalse(TEXT("SetScopeData on InvalidRowHandle should return invalid version"), V.IsValid())
```

<a id="sym-1583593"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 688 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3202()
```

Лямбда AST · строки 688–691

```
687 Захват лямбды — [this]
689 Объявляет — bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(InvalidRowHandle);
690 Вызывает TestFalse(TEXT("RemoveScopeData on InvalidRowHandle should return false"), Deleted)
```

<a id="sym-1583594"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 694 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3302()
```

Лямбда AST · строки 694–698

```
693 Захват лямбды — [this]
695 Объявляет — RowHandle Parent = Storage->GetParentScope(InvalidRowHandle);
696 Вызывает TestEqual(TEXT("GetParentScope on InvalidRowHandle should return InvalidRowHandle"), Parent, InvalidRowHandle)
```

<a id="sym-1583595"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 701 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3402()
```

Лямбда AST · строки 701–704

```
700 Захват лямбды — [this]
703 Вызывает Storage->SetParentScope(InvalidRowHandle, InvalidRowHandle)
```

<a id="sym-1583596"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 707 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3502()
```

Лямбда AST · строки 707–710

```
706 Захват лямбды — [this]
709 Вызывает Storage->RemoveScopeRow(InvalidRowHandle)
```

<a id="sym-1583597"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 713 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3602()
```

Лямбда AST · строки 713–717

```
712 Захват лямбды — [this]
714 Объявляет — TArray<const UScriptStruct*> Columns = Storage->GetAllVisibleScopeColumns(InvalidRowHandle);
715 Вызывает TestEqual(TEXT("GetAllVisibleScopeColumns on InvalidRowHandle should return empty"), Columns.Num(), 0)
```

<a id="sym-1583598"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 720 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf2e02::__anon314489cf3702()
```

Лямбда AST · строки 720–724

```
719 Захват лямбды — [this]
721 Вызывает SetCurrentScope(InvalidRowHandle)
722 Объявляет — const FTestColumnInt* Data = GetScopeData<FTestColumnInt>(*Storage);
723 Вызывает TestNull(TEXT("GetScopeData via unset TLS should return nullptr"), Data)
```

<a id="sym-1583599"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 732 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802
```

Лямбда AST · строки 732–811

```
731 Захват лямбды — [this]
733 Вызывает It(TEXT("GetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 42}); Storage->RemoveScopeRow(Row); const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row); TestNull(TEXT("GetScopeData on destroyed row should return nullptr"), Data); })
743 Вызывает It(TEXT("GetScopeDataVersion"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeRow(Row); FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row); TestFalse(TEXT("GetScopeDataVersion on destroyed row should return invalid version"), V.IsValid()); })
753 Вызывает It(TEXT("SetScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->RemoveScopeRow(Row); FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); TestFalse(TEXT("SetScopeData on destroyed row should return invalid version"), V.IsValid()); })
762 Вызывает It(TEXT("RemoveScopeData"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeRow(Row); bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row); TestFalse(TEXT("RemoveScopeData on destroyed row should return false"), Deleted); })
772 Вызывает It(TEXT("GetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->RemoveScopeRow(Row); RowHandle Parent = Storage->GetParentScope(Row); TestEqual(TEXT("GetParentScope on destroyed row should return InvalidRowHandle"), Parent, InvalidRowHandle); })
782 Вызывает It(TEXT("SetParentScope"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); RowHandle Other = CreateRow(); Storage->RemoveScopeRow(Row); // Should not crash Storage->SetParentScope(Row, Other); })
792 Вызывает It(TEXT("RemoveScopeRowTwice"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->RemoveScopeRow(Row); // Should not crash Storage->RemoveScopeRow(Row); })
801 Вызывает It(TEXT("GetAllVisibleScopeColumns"), EAsyncExecution::TaskGraphMainTick, [this]() { RowHandle Row = Storage->AddScopeRow(); Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1}); Storage->RemoveScopeRow(Row); TArray<const UScriptStruct*> Columns = Storage->GetAllVisibleScopeColumns(Row); TestEqual(TEXT("GetAllVisibleScopeColumns on destroyed row should return empty"), Columns.Num(), 0); })
```

<a id="sym-1583600"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 734 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3902()
```

Лямбда AST · строки 734–741

```
733 Захват лямбды — [this]
735 Объявляет — RowHandle Row = Storage->AddScopeRow();
736 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 42})
737 Вызывает Storage->RemoveScopeRow(Row)
739 Объявляет — const FTestColumnInt* Data = Storage->GetScopeData<FTestColumnInt>(Row);
740 Вызывает TestNull(TEXT("GetScopeData on destroyed row should return nullptr"), Data)
```

<a id="sym-1583601"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 744 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3a02()
```

Лямбда AST · строки 744–751

```
743 Захват лямбды — [this]
745 Объявляет — RowHandle Row = Storage->AddScopeRow();
746 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1})
747 Вызывает Storage->RemoveScopeRow(Row)
749 Объявляет — FScopeDataVersion V = Storage->GetScopeDataVersion<FTestColumnInt>(Row);
750 Вызывает TestFalse(TEXT("GetScopeDataVersion on destroyed row should return invalid version"), V.IsValid())
```

<a id="sym-1583602"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 754 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3b02()
```

Лямбда AST · строки 754–760

```
753 Захват лямбды — [this]
755 Объявляет — RowHandle Row = Storage->AddScopeRow();
756 Вызывает Storage->RemoveScopeRow(Row)
758 Объявляет — FScopeDataVersion V = Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1});
759 Вызывает TestFalse(TEXT("SetScopeData on destroyed row should return invalid version"), V.IsValid())
```

<a id="sym-1583603"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 763 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3c02()
```

Лямбда AST · строки 763–770

```
762 Захват лямбды — [this]
764 Объявляет — RowHandle Row = Storage->AddScopeRow();
765 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1})
766 Вызывает Storage->RemoveScopeRow(Row)
768 Объявляет — bool Deleted = Storage->RemoveScopeData<FTestColumnInt>(Row);
769 Вызывает TestFalse(TEXT("RemoveScopeData on destroyed row should return false"), Deleted)
```

<a id="sym-1583604"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 773 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3d02()
```

Лямбда AST · строки 773–780

```
772 Захват лямбды — [this]
774 Объявляет — RowHandle Row = Storage->AddScopeRow();
775 Вызывает Storage->RemoveScopeRow(Row)
777 Объявляет — RowHandle Parent = Storage->GetParentScope(Row);
778 Вызывает TestEqual(TEXT("GetParentScope on destroyed row should return InvalidRowHandle"), Parent, InvalidRowHandle)
```

<a id="sym-1583605"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 783 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3e02()
```

Лямбда AST · строки 783–790

```
782 Захват лямбды — [this]
784 Объявляет — RowHandle Row = Storage->AddScopeRow();
785 Объявляет — RowHandle Other = CreateRow();
786 Вызывает Storage->RemoveScopeRow(Row)
789 Вызывает Storage->SetParentScope(Row, Other)
```

<a id="sym-1583606"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 793 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf3f02()
```

Лямбда AST · строки 793–799

```
792 Захват лямбды — [this]
794 Объявляет — RowHandle Row = Storage->AddScopeRow();
795 Вызывает Storage->RemoveScopeRow(Row)
798 Вызывает Storage->RemoveScopeRow(Row)
```

<a id="sym-1583607"></a>

## UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf4002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/EditorDataScopeTests.cpp, строка 802 · function

```
UE::Editor::DataStorage::Scope::Tests::END_DEFINE_SPEC::__anon314489cf3802::__anon314489cf4002()
```

Лямбда AST · строки 802–810

```
801 Захват лямбды — [this]
803 Объявляет — RowHandle Row = Storage->AddScopeRow();
804 Вызывает Storage->SetScopeData<FTestColumnInt>(Row, FTestColumnInt{.TestInt = 1})
805 Вызывает Storage->RemoveScopeRow(Row)
807 Объявляет — TArray<const UScriptStruct*> Columns = Storage->GetAllVisibleScopeColumns(Row);
808 Вызывает TestEqual(TEXT("GetAllVisibleScopeColumns on destroyed row should return empty"), Columns.Num(), 0)
```

<a id="sym-1583608"></a>

## UE::Editor::DataStorage::__anon7942fee40102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 23 · function

```
UE::Editor::DataStorage::__anon7942fee40102(const TArray<FString>& Args)
```

Лямбда AST · строки 23–37

```
22 Захват лямбды — []
24 Если (Args.Num() > 0)
26   Объявляет — int32 EntitiesToAdd;
27   Вызывает LexFromString(EntitiesToAdd, *Args[0])
29   Объявляет — ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
31   Вызывает DataStorageInterface->BatchAddRow(Private::PerformanceTestCommandTable, EntitiesToAdd, [DataStorageInterface](RowHandle Row) { FTest_PingPongPrePhys* Column = DataStorageInterface->GetColumn<FTest_PingPongPrePhys>(Row); Column->Value = 0; })
```

<a id="sym-1583609"></a>

## UE::Editor::DataStorage::__anon7942fee40102::__anon7942fee40202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 32 · function

```
UE::Editor::DataStorage::__anon7942fee40102::__anon7942fee40202(RowHandle Row)
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — [DataStorageInterface]
33 Объявляет — FTest_PingPongPrePhys* Column = DataStorageInterface->GetColumn<FTest_PingPongPrePhys>(Row);
34 Записывает в Column->Value значение 0
```

<a id="sym-1583610"></a>

## UE::Editor::DataStorage::__anon7942fee40302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 44 · function

```
UE::Editor::DataStorage::__anon7942fee40302(const TArray<FString>& Args)
```

Лямбда AST · строки 44–65

```
43 Захват лямбды — []
45 Объявляет — using namespace UE::Editor::DataStorage::Queries;
47 Объявляет — ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
49 Объявляет — QueryHandle Query = DataStorageInterface->RegisterQuery( Select().Where().All<FTest_PingPongPrePhys>().Compile());
52 Объявляет — TArray<RowHandle> RowsToDelete;
54 Вызывает DataStorageInterface->RunQuery(Query, CreateDirectQueryCallbackBinding([&RowsToDelete](const IDirectQueryContext& Context, const RowHandle* RowArray) { RowsToDelete.Insert(RowArray, Context.GetRowCount(), RowsToDelete.Num()); }))
59 Перебор — for (RowHandle Row : RowsToDelete)
61   Вызывает DataStorageInterface->RemoveRow(Row)
64 Вызывает DataStorageInterface->UnregisterQuery(Query)
```

<a id="sym-1583611"></a>

## UE::Editor::DataStorage::__anon7942fee40302::__anon7942fee40402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 55 · function

```
UE::Editor::DataStorage::__anon7942fee40302::__anon7942fee40402(const IDirectQueryContext& Context, const RowHandle* RowArray)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&RowsToDelete]
56 Вызывает RowsToDelete.Insert(RowArray, Context.GetRowCount(), RowsToDelete.Num())
```

<a id="sym-1583612"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterTables

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 69 · function

```
void UTest_PingPongBetweenPhaseFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 69–72

```
71 Записывает в UE::Editor::DataStorage::Private::PerformanceTestCommandTable значение DataStorage.RegisterTable({FTest_PingPongPrePhys::StaticStruct()}, TEXT("Test_PingPongPrePhys"))
```

<a id="sym-1583613"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterQueries

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 79 · function

```
void UTest_PingPongBetweenPhaseFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 79–150

```
81 Объявляет — using namespace UE::Editor::DataStorage::Queries;
83 Вызывает Super::RegisterQueries(DataStorage)
85 Вызывает DataStorage.RegisterQuery( Select(TEXT("PingPong PrePhysics->DurPhysics"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle* RowPtr, FTest_PingPongPrePhys* PingPongAPtr) { QUICK_SCOPE_CYCLE_COUNTER(PingPong_Pre_During); TArrayView<const RowHandle> Rows(RowPtr, Context.GetRowCount()); TArrayView<FTest_PingPongPrePhys> PingPongAs(PingPongAPtr, Context.GetRowCount()); const UScriptStruct* RemovedColumnStruct = FTest_PingPongPrePhys::StaticStruct(); for (int32 Index = 0, End = Context.GetRowCount(); Index < End; ++Index) { uint64 Value = PingPongAs[Index].Value; ++Value; Context.AddColumn(Rows[Index], FTest_PingPongDurPhys{.Value = Value}); Context.RemoveColumns(Rows[Index], {RemovedColumnStruct}); } }) .Where() .Compile())
107 Вызывает DataStorage.RegisterQuery( Select(TEXT("PingPong DurPhysics->PostPhysics"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle* RowPtr, FTest_PingPongDurPhys* PingPongBPtr) { QUICK_SCOPE_CYCLE_COUNTER(PingPong_During_Post); TArrayView<const RowHandle> Rows(RowPtr, Context.GetRowCount()); TArrayView<FTest_PingPongDurPhys> PingPongAs(PingPongBPtr, Context.GetRowCount()); const UScriptStruct* RemovedColumnStruct = FTest_PingPongDurPhys::StaticStruct(); for (int32 Index = 0, End = Context.GetRowCount(); Index < End; ++Index) { uint64 Value = PingPongAs[Index].Value; ++Value; Context.AddColumn(Rows[Index], FTest_PingPongPostPhys{.Value = Value}); Context.RemoveColumns(Rows[Index], {RemovedColumnStruct}); } }) .Where() .Compile())
129 Вызывает DataStorage.RegisterQuery( Select(TEXT("PingPong PostPhysics->PrePhysics"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle* RowPtr, FTest_PingPongPostPhys* PingPongBPtr) { QUICK_SCOPE_CYCLE_COUNTER(PingPong_Post_Pre); TArrayView<const RowHandle> Rows(RowPtr, Context.GetRowCount()); TArrayView<FTest_PingPongPostPhys> PingPongAs(PingPongBPtr, Context.GetRowCount()); const UScriptStruct* RemovedColumnStruct = FTest_PingPongPostPhys::StaticStruct(); for (int32 Index = 0, End = Context.GetRowCount(); Index < End; ++Index) { uint64 Value = PingPongAs[Index].Value; ++Value; Context.AddColumn(Rows[Index], FTest_PingPongPrePhys{.Value = Value}); Context.RemoveColumns(Rows[Index], {RemovedColumnStruct}); } }) .Where() .Compile())
```

<a id="sym-1583614"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterQueries::__anon7942fee40502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 90 · function

```
UTest_PingPongBetweenPhaseFactory::RegisterQueries::__anon7942fee40502(IQueryContext& Context, const RowHandle* RowPtr, FTest_PingPongPrePhys* PingPongAPtr)
```

Лямбда AST · строки 90–103

```
89 Захват лямбды — []
91 Вызывает QUICK_SCOPE_CYCLE_COUNTER(PingPong_Pre_During)
92 Объявляет — TArrayView<const RowHandle> Rows(RowPtr, Context.GetRowCount());
93 Объявляет — TArrayView<FTest_PingPongPrePhys> PingPongAs(PingPongAPtr, Context.GetRowCount());
95 Объявляет — const UScriptStruct* RemovedColumnStruct = FTest_PingPongPrePhys::StaticStruct();
96 Цикл — for (int32 Index = 0, End = Context.GetRowCount(); Index < End; ++Index)
98   Объявляет — uint64 Value = PingPongAs[Index].Value;
99   Операция — ++Value
100   Вызывает Context.AddColumn(Rows[Index], FTest_PingPongDurPhys{.Value = Value})
101   Вызывает Context.RemoveColumns(Rows[Index], {RemovedColumnStruct})
```

<a id="sym-1583615"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterQueries::__anon7942fee40602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 112 · function

```
UTest_PingPongBetweenPhaseFactory::RegisterQueries::__anon7942fee40602(IQueryContext& Context, const RowHandle* RowPtr, FTest_PingPongDurPhys* PingPongBPtr)
```

Лямбда AST · строки 112–125

```
111 Захват лямбды — []
113 Вызывает QUICK_SCOPE_CYCLE_COUNTER(PingPong_During_Post)
114 Объявляет — TArrayView<const RowHandle> Rows(RowPtr, Context.GetRowCount());
115 Объявляет — TArrayView<FTest_PingPongDurPhys> PingPongAs(PingPongBPtr, Context.GetRowCount());
117 Объявляет — const UScriptStruct* RemovedColumnStruct = FTest_PingPongDurPhys::StaticStruct();
118 Цикл — for (int32 Index = 0, End = Context.GetRowCount(); Index < End; ++Index)
120   Объявляет — uint64 Value = PingPongAs[Index].Value;
121   Операция — ++Value
122   Вызывает Context.AddColumn(Rows[Index], FTest_PingPongPostPhys{.Value = Value})
123   Вызывает Context.RemoveColumns(Rows[Index], {RemovedColumnStruct})
```

<a id="sym-1583616"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterQueries::__anon7942fee40702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.cpp, строка 134 · function

```
UTest_PingPongBetweenPhaseFactory::RegisterQueries::__anon7942fee40702(IQueryContext& Context, const RowHandle* RowPtr, FTest_PingPongPostPhys* PingPongBPtr)
```

Лямбда AST · строки 134–147

```
133 Захват лямбды — []
135 Вызывает QUICK_SCOPE_CYCLE_COUNTER(PingPong_Post_Pre)
136 Объявляет — TArrayView<const RowHandle> Rows(RowPtr, Context.GetRowCount());
137 Объявляет — TArrayView<FTest_PingPongPostPhys> PingPongAs(PingPongBPtr, Context.GetRowCount());
139 Объявляет — const UScriptStruct* RemovedColumnStruct = FTest_PingPongPostPhys::StaticStruct();
140 Цикл — for (int32 Index = 0, End = Context.GetRowCount(); Index < End; ++Index)
142   Объявляет — uint64 Value = PingPongAs[Index].Value;
143   Операция — ++Value
144   Вызывает Context.AddColumn(Rows[Index], FTest_PingPongPrePhys{.Value = Value})
145   Вызывает Context.RemoveColumns(Rows[Index], {RemovedColumnStruct})
```

<a id="sym-1583617"></a>

## UTest_PingPongBetweenPhaseFactory::~UTest_PingPongBetweenPhaseFactory

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.h, строка 53 · prototype

```
UTest_PingPongBetweenPhaseFactory::~UTest_PingPongBetweenPhaseFactory()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583618"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterTables

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.h, строка 55 · prototype

```
void UTest_PingPongBetweenPhaseFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583612)

<a id="sym-1583619"></a>

## UTest_PingPongBetweenPhaseFactory::RegisterQueries

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStoragePerformanceTestCommands.h, строка 56 · prototype

```
void UTest_PingPongBetweenPhaseFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583613)

<a id="sym-1583620"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::OnProcessorTestsEnabled

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 12 · prototype

```
void UE::Editor::DataStorage::Debug::ProcessorTests::OnProcessorTestsEnabled(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583630)

<a id="sym-1583621"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 29 · function

```
void UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors()
```

AST · строки 29–123

```
31 Объявляет — using namespace UE::Editor::DataStorage::Queries;
33 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
35 Если (PrimaryTable == InvalidTableHandle)
37   Записывает в PrimaryTable значение DataStorage->RegisterTable<FTEDSProcessorTestsReferenceColumn, FTEDSProcessorTests_PrimaryTag>(FName("ProcessorTests Primary Table"))
40 Если (SecondaryTable == InvalidTableHandle)
42   Записывает в SecondaryTable значение DataStorage->RegisterTable<FTEDSProcessorTestsReferenceColumn, FTEDSProcessorTests_SecondaryTag>(FName("ProcessorTests Secondary Table"))
47 Объявляет — QueryHandle PrimaryRowQuery = DataStorage->RegisterQuery( Select( TEXT("TEST: Creating a row for primary reference column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage->GetQueryTickGroupName(EQueryTickGroups::Default)), [](IQueryContext& Context, const RowHandle* Rows, FTEDSProcessorTestsReferenceColumn* ReferenceColumns) { const int32 RowCount = Context.GetRowCount(); TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount); TArrayView<FTEDSProcessorTestsReferenceColumn> ReferenceColumnsView = MakeArrayView(ReferenceColumns, RowCount); for (int32 Index = 0; Index < RowCount; ++Index) { FTEDSProcessorTestsReferenceColumn& PrimaryReferenceColumn = ReferenceColumnsView[Index]; // Auto-create a secondary row if this points to no row if (!Context.IsRowAvailable(PrimaryReferenceColumn.Reference)) { RowHandle SecondaryRow = Context.AddRow(SecondaryTable); // Initialize bi-directional row references PrimaryReferenceColumn.Reference = SecondaryRow; Context.AddColumn(SecondaryRow, FTEDSProcessorTestsReferenceColumn{.Reference = RowsView[Index]}); } } }) .Where() .All<FTEDSProcessorTests_PrimaryTag>() .None<FTEDSProcessorTests_Linked>() .Compile());
75 Вызывает RegisteredQueries.Emplace(PrimaryRowQuery)
77 Объявляет — QueryHandle UpdateTransformWidget = DataStorage->RegisterQuery( Select() .ReadOnly<FTEDSProcessorTestsReferenceColumn>() .Where() .All<FTEDSProcessorTests_PrimaryTag>() .None<FTEDSProcessorTests_Linked>() .Compile());
85 Вызывает RegisteredQueries.Emplace(UpdateTransformWidget)
87 Объявляет — QueryHandle SecondaryRowQuery = DataStorage->RegisterQuery( Select(TEXT("TEST: Creating a row for secondary reference column"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage->GetQueryTickGroupName(EQueryTickGroups::Default)), [](IQueryContext& Context, const RowHandle* Rows, FTEDSProcessorTestsReferenceColumn* ReferenceColumns) { const int32 RowCount = Context.GetRowCount(); TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount); TArrayView<FTEDSProcessorTestsReferenceColumn> ReferenceColumnsView = MakeArrayView(ReferenceColumns, RowCount); for (int32 Index = 0; Index < RowCount; ++Index) { const RowHandle& SecondaryRow = RowsView[Index]; Context.RunSubquery( 0, ReferenceColumnsView[Index].Reference, CreateSubqueryCallbackBinding( [SecondaryRow](ISubqueryContext& SubqueryContext, RowHandle PrimaryRow, const FTEDSProcessorTestsReferenceColumn& ReferenceColumn) { if (ReferenceColumn.Reference == SecondaryRow) { // Add these tags to prevent further processing SubqueryContext.AddColumns<FTEDSProcessorTests_Linked>(SecondaryRow); SubqueryContext.AddColumns<FTEDSProcessorTests_Linked>(PrimaryRow); } } )); } }) .Where() .All<FTEDSProcessorTests_SecondaryTag>() .None<FTEDSProcessorTests_Linked>() .DependsOn() .SubQuery(UpdateTransformWidget) .Compile());
122 Вызывает RegisteredQueries.Emplace(SecondaryRowQuery)
```

<a id="sym-1583622"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors::__anona36499330102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 52 · function

```
UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors::__anona36499330102(IQueryContext& Context, const RowHandle* Rows, FTEDSProcessorTestsReferenceColumn* ReferenceColumns)
```

Лямбда AST · строки 52–69

```
51 Захват лямбды — []
53 Объявляет — const int32 RowCount = Context.GetRowCount();
54 Объявляет — TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount);
55 Объявляет — TArrayView<FTEDSProcessorTestsReferenceColumn> ReferenceColumnsView = MakeArrayView(ReferenceColumns, RowCount);
57 Цикл — for (int32 Index = 0; Index < RowCount; ++Index)
59   Объявляет — FTEDSProcessorTestsReferenceColumn& PrimaryReferenceColumn = ReferenceColumnsView[Index];
61   Если (!Context.IsRowAvailable(PrimaryReferenceColumn.Reference))
63     Объявляет — RowHandle SecondaryRow = Context.AddRow(SecondaryTable);
65     Записывает в PrimaryReferenceColumn.Reference значение SecondaryRow
66     Вызывает Context.AddColumn(SecondaryRow, FTEDSProcessorTestsReferenceColumn{.Reference = RowsView[Index]})
```

<a id="sym-1583623"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors::__anona36499330202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 91 · function

```
UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors::__anona36499330202(IQueryContext& Context, const RowHandle* Rows, FTEDSProcessorTestsReferenceColumn* ReferenceColumns)
```

Лямбда AST · строки 91–114

```
90 Захват лямбды — []
92 Объявляет — const int32 RowCount = Context.GetRowCount();
93 Объявляет — TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount);
94 Объявляет — TArrayView<FTEDSProcessorTestsReferenceColumn> ReferenceColumnsView = MakeArrayView(ReferenceColumns, RowCount);
96 Цикл — for (int32 Index = 0; Index < RowCount; ++Index)
98   Объявляет — const RowHandle& SecondaryRow = RowsView[Index];
99   Вызывает Context.RunSubquery( 0, ReferenceColumnsView[Index].Reference, CreateSubqueryCallbackBinding( [SecondaryRow](ISubqueryContext& SubqueryContext, RowHandle PrimaryRow, const FTEDSProcessorTestsReferenceColumn& ReferenceColumn) { if (ReferenceColumn.Reference == SecondaryRow) { // Add these tags to prevent further processing SubqueryContext.AddColumns<FTEDSProcessorTests_Linked>(SecondaryRow); SubqueryContext.AddColumns<FTEDSProcessorTests_Linked>(PrimaryRow); } } ))
```

<a id="sym-1583624"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors::__anona36499330202::__anona36499330302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 104 · function

```
UE::Editor::DataStorage::Debug::ProcessorTests::RegisterProcessors::__anona36499330202::__anona36499330302(ISubqueryContext& SubqueryContext, RowHandle PrimaryRow, const FTEDSProcessorTestsReferenceColumn& ReferenceColumn)
```

Лямбда AST · строки 104–111

```
103 Захват лямбды — [SecondaryRow]
105 Если (ReferenceColumn.Reference == SecondaryRow)
108   Вызывает SubqueryContext.AddColumns<FTEDSProcessorTests_Linked>(SecondaryRow)
109   Вызывает SubqueryContext.AddColumns<FTEDSProcessorTests_Linked>(PrimaryRow)
```

<a id="sym-1583625"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::UnregisterProcessors

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 125 · function

```
void UE::Editor::DataStorage::Debug::ProcessorTests::UnregisterProcessors()
```

AST · строки 125–133

```
127 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
128 Перебор — for (const UE::Editor::DataStorage::QueryHandle& Handle : RegisteredQueries)
130   Вызывает DataStorage->UnregisterQuery(Handle)
132 Вызывает RegisteredQueries.Empty()
```

<a id="sym-1583626"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterCommands

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 135 · function

```
void UE::Editor::DataStorage::Debug::ProcessorTests::RegisterCommands()
```

AST · строки 135–157

```
137 Объявляет — IConsoleCommand* Command = IConsoleManager::Get().RegisterConsoleCommand(TEXT("TEDS.Tests.ProcessorTests.AddPrimaryRows"), TEXT(""), FConsoleCommandWithArgsDelegate::CreateLambda([](const TArray<FString>& Args) { int32 RowsToCreate = 0; if (Args.Num() != 1) { return; } TTypeFromString<int32>::FromString(RowsToCreate, *Args[0]); if (RowsToCreate <= 0) { return; } ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); DataStorage->BatchAddRow(PrimaryTable, RowsToCreate, [](UE::Editor::DataStorage::RowHandle Row) { }); }), ECVF_Default);
156 Вызывает RegisteredCommands.Emplace(Command)
```

<a id="sym-1583627"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterCommands::__anona36499330402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 138 · function

```
UE::Editor::DataStorage::Debug::ProcessorTests::RegisterCommands::__anona36499330402(const TArray<FString>& Args)
```

Лямбда AST · строки 138–154

```
137 Захват лямбды — []
139 Объявляет — int32 RowsToCreate = 0;
140 Если (Args.Num() != 1)
142   Завершает вызов без значения
144 Вызывает TTypeFromString<int32>::FromString(RowsToCreate, *Args[0])
145 Если (RowsToCreate <= 0)
147   Завершает вызов без значения
150 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
151 Вызывает DataStorage->BatchAddRow(PrimaryTable, RowsToCreate, [](UE::Editor::DataStorage::RowHandle Row) { })
```

<a id="sym-1583628"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::RegisterCommands::__anona36499330402::__anona36499330502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 152 · function

```
UE::Editor::DataStorage::Debug::ProcessorTests::RegisterCommands::__anona36499330402::__anona36499330502(UE::Editor::DataStorage::RowHandle Row)
```

Лямбда AST · строки 152–153

```
151 Захват лямбды — []
152 Пустое тело функции.
```

<a id="sym-1583629"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::UnregisterCommands

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 159 · function

```
void UE::Editor::DataStorage::Debug::ProcessorTests::UnregisterCommands()
```

AST · строки 159–166

```
161 Перебор — for (IConsoleCommand* Command : RegisteredCommands)
163   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Command)
165 Вызывает RegisteredCommands.Empty()
```

<a id="sym-1583630"></a>

## UE::Editor::DataStorage::Debug::ProcessorTests::OnProcessorTestsEnabled

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageProcessorTests.cpp, строка 168 · function

```
void UE::Editor::DataStorage::Debug::ProcessorTests::OnProcessorTestsEnabled(IConsoleVariable * Variable)
```

AST · строки 168–180

```
170 Если (Variable->GetBool())
172   Вызывает RegisterProcessors()
173   Вызывает RegisterCommands()
175 Иначе
177   Вызывает UnregisterProcessors()
178   Вызывает UnregisterCommands()
```

<a id="sym-1583631"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::~FSingleValueTestSorter

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 19 · prototype

```
UE::Editor::DataStorage::Tests::FSingleValueTestSorter::~FSingleValueTestSorter()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583632"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::Compare

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 21 · function

```
int32 UE::Editor::DataStorage::Tests::FSingleValueTestSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 21–31

```
23 Если (Values[static_cast<int32>(Left)] == Values[static_cast<int32>(Right)])
25   Возвращает 0
27 Иначе
29   Возвращает Values[static_cast<int32>(Left)] < Values[static_cast<int32>(Right)] ? -1 : 1
```

<a id="sym-1583633"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::CalculatePrefix

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 33 · function

```
FPrefixInfo UE::Editor::DataStorage::Tests::FSingleValueTestSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 33–36

```
35 Возвращает CreateSortPrefix(ByteIndex, Values[static_cast<int32>(Row)])
```

<a id="sym-1583634"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::GetSortType

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 38 · function

```
ESortType UE::Editor::DataStorage::Tests::FSingleValueTestSorter::GetSortType() const
```

AST · строки 38–41

```
40 Возвращает ESortType::HybridSort
```

<a id="sym-1583635"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::GetShortName

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 43 · function

```
FText UE::Editor::DataStorage::Tests::FSingleValueTestSorter::GetShortName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FText::GetEmpty()
```

<a id="sym-1583636"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::SortByPrefix

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 48 · function

```
void UE::Editor::DataStorage::Tests::FSingleValueTestSorter::SortByPrefix(const ICoreProvider & Storage,uint32 ByteIndex)
```

AST · строки 48–74

```
50 Операция — struct FData { uint64 Prefix; T Value; }
55 Объявляет — TArray<FData> Data;
56 Вызывает Data.Reserve(Values.Num())
58 Цикл — for (int32 Index = 0; Index < Values.Num(); ++Index)
60   Вызывает Data.Add(FData { .Prefix = CalculatePrefix(Storage, Index, ByteIndex).Prefix, .Value = MoveTemp(Values[Index]) })
67 Вызывает RadixSort64(Data.GetData(), Data.Num(), [](const FData& Entry) { return Entry.Prefix; })
69 Вызывает Values.Reset()
70 Перебор — for (FData& Entry : Data)
72   Вызывает Values.Add(MoveTemp(Entry.Value))
```

<a id="sym-1583637"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::SortByPrefix::__anonda04cb300102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 67 · function

```
UE::Editor::DataStorage::Tests::FSingleValueTestSorter::SortByPrefix::__anonda04cb300102(const FData& Entry)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Entry.Prefix
```

<a id="sym-1583638"></a>

## UE::Editor::DataStorage::Tests::FSingleValueTestSorter::Verify

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 76 · function

```
bool UE::Editor::DataStorage::Tests::FSingleValueTestSorter::Verify(const ICoreProvider & Storage)
```

AST · строки 76–86

```
78 Цикл — for (int32 Index = 0; Index < Values.Num() - 1; ++Index)
80   Если (Compare(Storage, Index, Index + 1) > 0)
82     Возвращает false
85 Возвращает true
```

<a id="sym-1583639"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::~FMultiValueTestSorter

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 95 · prototype

```
UE::Editor::DataStorage::Tests::FMultiValueTestSorter::~FMultiValueTestSorter()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583640"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::Compare

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 97 · function

```
int32 UE::Editor::DataStorage::Tests::FMultiValueTestSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 97–107

```
99 Если (Values[static_cast<int32>(Left)] == Values[static_cast<int32>(Right)])
101   Возвращает 0
103 Иначе
105   Возвращает Values[static_cast<int32>(Left)] < Values[static_cast<int32>(Right)] ? -1 : 1
```

<a id="sym-1583641"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::CalculatePrefix

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 109 · function

```
FPrefixInfo UE::Editor::DataStorage::Tests::FMultiValueTestSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 109–115

```
111 Возвращает Values[static_cast<int32>(Row)].ApplyAfter([this, ByteIndex](auto&&... TupleValues) { return CreateSortPrefix(ByteIndex, TupleValues...); })
```

<a id="sym-1583642"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::CalculatePrefix::__anonda04cb300202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 112 · function

```
UE::Editor::DataStorage::Tests::FMultiValueTestSorter::CalculatePrefix::__anonda04cb300202(auto&&... TupleValues)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this, ByteIndex]
113 Возвращает CreateSortPrefix(ByteIndex, TupleValues...)
```

<a id="sym-1583643"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::GetSortType

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 117 · function

```
ESortType UE::Editor::DataStorage::Tests::FMultiValueTestSorter::GetSortType() const
```

AST · строки 117–120

```
119 Возвращает ESortType::HybridSort
```

<a id="sym-1583644"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::GetShortName

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 122 · function

```
FText UE::Editor::DataStorage::Tests::FMultiValueTestSorter::GetShortName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FText::GetEmpty()
```

<a id="sym-1583645"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::SortByPrefix

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 127 · function

```
void UE::Editor::DataStorage::Tests::FMultiValueTestSorter::SortByPrefix(const ICoreProvider & Storage,uint32 ByteIndex,int32 RangeStart,int32 RangeEnd)
```

AST · строки 127–156

```
129 Операция — struct FData { uint64 Prefix; TTuple<Types...> ValueTuple; }
134 Объявляет — TArray<FData> Data;
135 Вызывает Data.Reserve(RangeEnd - RangeStart + 1)
137 Цикл — for (int32 Index = RangeStart; Index <= RangeEnd; ++Index)
139   Объявляет — uint64 Prefix = Values[Index].ApplyAfter([this, ByteIndex](auto&&... TupleValues) { return CreateSortPrefix(ByteIndex, TupleValues...); }).Prefix;
143   Вызывает Data.Add(FData { .Prefix = Prefix, .ValueTuple = MoveTemp(Values[Index]) })
150 Вызывает RadixSort64(Data.GetData(), Data.Num(), [](const FData& Entry) { return Entry.Prefix; })
152 Цикл — for (int32 Index = 0; Index <= RangeEnd - RangeStart; ++Index)
154   Записывает в Values[RangeStart + Index] значение MoveTemp(Data[Index].ValueTuple)
```

<a id="sym-1583646"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::SortByPrefix::__anonda04cb300302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 140 · function

```
UE::Editor::DataStorage::Tests::FMultiValueTestSorter::SortByPrefix::__anonda04cb300302(auto&&... TupleValues)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this, ByteIndex]
141 Возвращает CreateSortPrefix(ByteIndex, TupleValues...)
```

<a id="sym-1583647"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::SortByPrefix::__anonda04cb300402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 150 · function

```
UE::Editor::DataStorage::Tests::FMultiValueTestSorter::SortByPrefix::__anonda04cb300402(const FData& Entry)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает Entry.Prefix
```

<a id="sym-1583648"></a>

## UE::Editor::DataStorage::Tests::FMultiValueTestSorter::Verify

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 158 · function

```
bool UE::Editor::DataStorage::Tests::FMultiValueTestSorter::Verify(const ICoreProvider & Storage)
```

AST · строки 158–168

```
160 Цикл — for (int32 Index = 0; Index < Values.Num() - 1; ++Index)
162   Если (Compare(Storage, Index, Index + 1) > 0)
164     Возвращает false
167 Возвращает true
```

<a id="sym-1583649"></a>

## UE::Editor::DataStorage::Tests::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 490 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Add(SortStringView (String))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583650"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 494 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583651"></a>

## UE::Editor::DataStorage::Tests::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 498 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Add(SortStringView (String))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583652"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 502 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583653"></a>

## UE::Editor::DataStorage::Tests::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 506 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Add(SortStringView (String))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583654"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 510 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583655"></a>

## UE::Editor::DataStorage::Tests::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 514 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Add(SortStringView (String))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583656"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 518 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583657"></a>

## UE::Editor::DataStorage::Tests::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 522 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Add(SortStringView (String))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583658"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 529 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583659"></a>

## UE::Editor::DataStorage::Tests::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 533 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Add(SortStringView (String))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583660"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 540 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583661"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 559 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583662"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 570 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583663"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 581 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583664"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 592 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583665"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 603 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583666"></a>

## UE::Editor::DataStorage::Tests::Empty

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 617 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583667"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 629 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583668"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 642 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583669"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 663 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583670"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 684 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583671"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 697 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583672"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 710 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583673"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 731 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583674"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 752 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583675"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 765 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583676"></a>

## UE::Editor::DataStorage::Tests::Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementDataStorageUiSorterTests.cpp, строка 778 · prototype

```
Sorter.Values. UE::Editor::DataStorage::Tests::Append(Names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583677"></a>

## UE::Editor::DataStorage::Tests::AppendColumnName

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryBuilderTests.cpp, строка 20 · function

```
void UE::Editor::DataStorage::Tests::AppendColumnName(FString & Output,TWeakObjectPtr<const UScriptStruct> TypeInfo)
```

AST · строки 20–31

```
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — static FName DisplayNameName("DisplayName");
24   Если (const FString* Name = TypeInfo->FindMetaData(DisplayNameName))
26     Обновляет Output операцией += с *Name
28   Ветка препроцессора — #else
29     Обновляет Output операцией += с TEXT("<Unavailable>")
```

<a id="sym-1583678"></a>

## UE::Editor::DataStorage::Tests::TestMatching

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryBuilderTests.cpp, строка 33 · function

```
bool UE::Editor::DataStorage::Tests::TestMatching(FConditions & TestQuery,const TArray<FColumnBase> & RequestedColumns,bool Expected,bool Sort=false)
```

AST · строки 33–107

```
35 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
37 Вызывает TestQuery.Compile(FEditorStorageQueryConditionCompileContext(Storage))
39 Если (Sort)
41   Вызывает Algo::SortBy(RequestedColumns, [](const FColumnBase& Column) { return Column.TypeInfo.Get(); })
45 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> Matches;
46 Объявляет — bool Result = TestQuery.Verify(Matches, RequestedColumns);
48 Объявляет — FString Description = (Result == Expected) ? TEXT("[Pass] ") : TEXT("[Fail] ");
49 Вызывает TestQuery.AppendToString(Description)
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
53   Обновляет Description операцией += с " -> { "
54   Объявляет — auto It = RequestedColumns.begin();
55   Вызывает AppendColumnName(Description, (*It).TypeInfo)
56   Операция — ++It
57   Цикл — for (; It != RequestedColumns.end(); ++It)
59     Обновляет Description операцией += с ", "
60     Вызывает AppendColumnName(Description, (*It).TypeInfo)
62   Обновляет Description операцией += с " } "
66 Если (Expected)
68   Ветка препроцессора — #if WITH_EDITORONLY_DATA
69     Если (!Matches.IsEmpty())
71       Обновляет Description операцией += с " -> { "
72       Объявляет — auto It = Matches.begin();
73       Вызывает AppendColumnName(Description, *It)
74       Операция — ++It
75       Цикл — for (; It != Matches.end(); ++It)
77         Обновляет Description операцией += с ", "
78         Вызывает AppendColumnName(Description, *It)
80       Обновляет Description операцией += с " } "
84   Перебор — for (TWeakObjectPtr<const UScriptStruct> Match : Matches)
86     Объявляет — bool Found = false;
87     Перебор — for (const FColumnBase& Requested : RequestedColumns)
89       Если (Match == Requested.TypeInfo)
91         Записывает в Found значение true
92         Выходит из ближайшего цикла или switch — break;
96     Если (!Found)
98       Записывает в Result значение false
99       Обновляет Description операцией += с " [Match failed]"
100       Выходит из ближайшего цикла или switch — break;
105 Вызывает INFO(MoveTemp(Description))
106 Возвращает (Result == Expected)
```

<a id="sym-1583679"></a>

## UE::Editor::DataStorage::Tests::TestMatching::__anon41e5c3010102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryBuilderTests.cpp, строка 42 · function

```
UE::Editor::DataStorage::Tests::TestMatching::__anon41e5c3010102(const FColumnBase& Column)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает Column.TypeInfo.Get()
```

<a id="sym-1583680"></a>

## UE::Editor::DataStorage::Queries::Tests::FBoolAndResultAccumulator::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 19 · function

```
void UE::Editor::DataStorage::Queries::Tests::FBoolAndResultAccumulator::Add(RowHandle Row,bool ResultValue)
```

AST · строки 19–22

```
21 Записывает в Value значение Value && ResultValue
```

<a id="sym-1583681"></a>

## UE::Editor::DataStorage::Queries::Tests::FBoolOrResultAccumulator::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 29 · function

```
void UE::Editor::DataStorage::Queries::Tests::FBoolOrResultAccumulator::Add(RowHandle Row,bool ResultValue)
```

AST · строки 29–32

```
31 Записывает в Value значение Value || ResultValue
```

<a id="sym-1583682"></a>

## UE::Editor::DataStorage::Queries::Tests::FInt32ResultAccumulator::Add

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 39 · function

```
void UE::Editor::DataStorage::Queries::Tests::FInt32ResultAccumulator::Add(RowHandle Row,int32 ResultValue)
```

AST · строки 39–42

```
41 Обновляет Value операцией += с ResultValue
```

<a id="sym-1583683"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::~FTestQueryFunctionResponse

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 47 · prototype

```
UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::~FTestQueryFunctionResponse()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583684"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::GetBatchRows

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 49 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::GetBatchRows() const
```

AST · строки 49–53

```
51 Вызывает CHECK_MESSAGE(TEXT("Row count was not set in test."), !FakeRows.IsEmpty())
52 Возвращает FRowHandleArrayView(FakeRows.GetData(), FakeRows.Num(), FRowHandleArrayView::EFlags::None)
```

<a id="sym-1583685"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::GetConstColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 55 · function

```
void UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

AST · строки 55–75

```
57 Вызывает CHECK_MESSAGE(TEXT("Row count was not set in test."), !FakeRows.IsEmpty())
58 Цикл — for (int32 Index = 0, Num = ColumnTypes.Num(); Index < Num; ++Index)
60   Объявляет — const void* const* Data = ConstColumns.Find(ColumnTypes[Index]);
61   Если (Data == nullptr)
63     Записывает в Data значение MutableColumns.Find(ColumnTypes[Index])
65   Вызывает CHECK_MESSAGE(TEXT("Unable to retrieve const column data."), Data != nullptr && *Data != nullptr)
66   Если (Data != nullptr && *Data != nullptr)
68     Записывает в ColumnsData[Index] значение *Data
70   Иначе
72     Записывает в ColumnsData[Index] значение nullptr
```

<a id="sym-1583686"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::GetMutableColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 77 · function

```
void UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 77–93

```
79 Вызывает CHECK_MESSAGE(TEXT("Row count was not set in test."), !FakeRows.IsEmpty())
80 Цикл — for (int32 Index = 0, Num = ColumnTypes.Num(); Index < Num; ++Index)
82   Объявляет — void** Data = MutableColumns.Find(ColumnTypes[Index]);
83   Вызывает CHECK_MESSAGE(TEXT("Unable to retrieve mutable column data."), Data != nullptr && *Data != nullptr)
84   Если (Data != nullptr && *Data != nullptr)
86     Записывает в ColumnsData[Index] значение *Data
88   Иначе
90     Записывает в ColumnsData[Index] значение nullptr
```

<a id="sym-1583687"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetCurrentRow

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 95 · function

```
void UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetCurrentRow(RowHandle Row)
```

Выполняет присваивание CurrentRow из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в CurrentRow значение Row
```

<a id="sym-1583688"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetRowCount

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 100 · function

```
void UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetRowCount(int32 InRowCount)
```

AST · строки 100–109

```
102 Вызывает CHECK_MESSAGE(TEXT("Row count was not set in test."), InRowCount > 0)
103 Вызывает FakeRows.Reset()
104 Вызывает FakeRows.Reserve(InRowCount)
105 Цикл — for (RowHandle Row = 0; Row < InRowCount; ++Row)
107   Вызывает FakeRows.Add(Row)
```

<a id="sym-1583689"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetConstColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 112 · function

```
void UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetConstColumns(const ColumnType * ...Columns)
```

AST · строки 112–115

```
114 Операция — (ConstColumns.Add(ColumnType::StaticStruct(), Columns), ...)
```

<a id="sym-1583690"></a>

## UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetMutableColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 118 · function

```
void UE::Editor::DataStorage::Queries::Tests::FTestQueryFunctionResponse::SetMutableColumns(ColumnType * ...Columns)
```

Границы Ctags · строки 118–121

```
120 Операция — (MutableColumns.Add(ColumnType::StaticStruct(), Columns), ...)
```

<a id="sym-1583691"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 136 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130102()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Пустое тело функции.
```

<a id="sym-1583692"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 145 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130202()
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Возвращает false
```

<a id="sym-1583693"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 155 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130302()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [&bResult]
155 Возвращает bResult
```

<a id="sym-1583694"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 164 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130402(TQueryContext<SingleRowInfo> Context)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Пустое тело функции.
```

<a id="sym-1583695"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 175 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130502(FTestColumnInt& ColumnA, const FTestColumnString& ColumnB)
```

Лямбда AST · строки 175–176

```
174 Захват лямбды — []
175 Пустое тело функции.
```

<a id="sym-1583696"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 187 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130602(TQueryContext<SingleRowInfo> Context, FTestColumnInt& ColumnA, const FTestColumnString& ColumnB)
```

Лямбда AST · строки 187–188

```
186 Захват лямбды — []
187 Пустое тело функции.
```

<a id="sym-1583697"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 202 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130702(FTestColumnInt& ColumnA, TQueryContext<SingleRowInfo> Context, const FTestColumnString& ColumnB)
```

Лямбда AST · строки 202–203

```
201 Захват лямбды — []
202 Пустое тело функции.
```

<a id="sym-1583698"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 217 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130802(TQueryContext<RowBatchInfo> Context, TBatch<FTestColumnInt> ColumnsA, TConstBatch<FTestColumnString> ColumnB)
```

Лямбда AST · строки 217–218

```
216 Захват лямбды — []
217 Пустое тело функции.
```

<a id="sym-1583699"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 230 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130902()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Пустое тело функции.
```

<a id="sym-1583700"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 233 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583701"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 240 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130a02(TQueryContext<SingleRowInfo> Context)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — []
240 Пустое тело функции.
```

<a id="sym-1583702"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 243 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583703"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 252 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130b02()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — []
253 Возвращает true
```

<a id="sym-1583704"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 257 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583705"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 270 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130c02(FTestColumnString& Column)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — []
271 Записывает в Column.TestString значение TEXT("Callback")
```

<a id="sym-1583706"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 275 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583707"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 291 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130d02(FTestColumnString& ColumnA, const FTestColumnInt& ColumnB)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — []
292 Записывает в ColumnA.TestString значение FString::Printf(TEXT("Test: %i"), ColumnB.TestInt)
```

<a id="sym-1583708"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 296 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583709"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 314 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130e02(TQueryContext<RowBatchInfo> Context, TBatch<FTestColumnString> ColumnsA, TConstBatch<FTestColumnInt> ColumnsB)
```

Лямбда AST · строки 314–319

```
313 Захват лямбды — []
315 Вызывает Context.ForEachRow([](RowHandle Row, FTestColumnString& ColumnA, const FTestColumnInt& ColumnB) { ColumnA.TestString = FString::Printf(TEXT("Test: %i"), ColumnB.TestInt); }, ColumnsA, ColumnsB)
```

<a id="sym-1583710"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130e02::__anon5e3f14130f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 316 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14130e02::__anon5e3f14130f02(RowHandle Row, FTestColumnString& ColumnA, const FTestColumnInt& ColumnB)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — []
317 Записывает в ColumnA.TestString значение FString::Printf(TEXT("Test: %i"), ColumnB.TestInt)
```

<a id="sym-1583711"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 327 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583712"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 328 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131002()
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — []
328 Возвращает RowCount
```

<a id="sym-1583713"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 329 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131102()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [RowsView]
329 Возвращает RowsView
```

<a id="sym-1583714"></a>

## UE::Editor::DataStorage::Queries::Tests::SetRowCount

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 338 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetRowCount(RowCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583715"></a>

## UE::Editor::DataStorage::Queries::Tests::SetMutableColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 339 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetMutableColumns(ColumnsA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583716"></a>

## UE::Editor::DataStorage::Queries::Tests::SetConstColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 340 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetConstColumns(ColumnsB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583717"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 351 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131202(TQueryContext<SingleRowInfo, CurrentTableInfo> Context)
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — []
352 Вызывает Context.GetCurrentRow()
353 Вызывает Context.CurrentTableHasColumns<FTestColumnString>()
```

<a id="sym-1583718"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 357 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583719"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 362 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131302()
```

Лямбда AST · строки 362–365

```
361 Захват лямбды — [&bGetCurrentRowCalled]
363 Записывает в bGetCurrentRowCalled значение true
364 Возвращает 0
```

<a id="sym-1583720"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 370 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131402(TConstArrayView<const UScriptStruct*>)
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [&bCurrentTableHasColumnsCalled]
371 Записывает в bCurrentTableHasColumnsCalled значение true
372 Возвращает false
```

<a id="sym-1583721"></a>

## UE::Editor::DataStorage::Queries::Tests::Call

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 377 · prototype

```
Function. UE::Editor::DataStorage::Queries::Tests::Call(Context,Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583722"></a>

## UE::Editor::DataStorage::Queries::Tests::Reserve

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 388 · prototype

```
RowCheck. UE::Editor::DataStorage::Queries::Tests::Reserve(CheckRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583723"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 391 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131502(TQueryContext<SingleRowInfo> Context)
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — [&RowCheck]
392 Вызывает RowCheck.Add(Context.GetCurrentRow())
```

<a id="sym-1583724"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 396 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583725"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 401 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131602()
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [&Response]
402 Возвращает Response.CurrentRow
```

<a id="sym-1583726"></a>

## UE::Editor::DataStorage::Queries::Tests::SetRowCount

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 405 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetRowCount(CheckRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583727"></a>

## UE::Editor::DataStorage::Queries::Tests::Call

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 406 · prototype

```
Function. UE::Editor::DataStorage::Queries::Tests::Call(Context,Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583728"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 417 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131702()
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — []
417 Возвращает true
```

<a id="sym-1583729"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 420 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583730"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 437 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131802(TQueryContext<SingleRowInfo> Context, TResult<bool>& Result)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — []
438 Вызывает Result.Add(Context.GetCurrentRow(), true)
```

<a id="sym-1583731"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 442 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131902()
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — []
442 Возвращает RowHandle(1)
```

<a id="sym-1583732"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 443 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583733"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 460 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131a02(TQueryContext<RowBatchInfo> Context, TResult<int32>& Result, TConstBatch<FTestColumnInt> Columns)
```

Лямбда AST · строки 460–465

```
459 Захват лямбды — []
461 Вызывает Context.ForEachRow([&Result](RowHandle Row, const FTestColumnInt& Column) { Result.Add(Row, Column.TestInt); }, Columns)
```

<a id="sym-1583734"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131a02::__anon5e3f14131b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 462 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131a02::__anon5e3f14131b02(RowHandle Row, const FTestColumnInt& Column)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [&Result]
463 Вызывает Result.Add(Row, Column.TestInt)
```

<a id="sym-1583735"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 473 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583736"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 474 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131c02()
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — []
474 Возвращает RowCount
```

<a id="sym-1583737"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 475 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131d02()
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [RowsView]
475 Возвращает RowsView
```

<a id="sym-1583738"></a>

## UE::Editor::DataStorage::Queries::Tests::SetRowCount

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 488 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetRowCount(RowCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583739"></a>

## UE::Editor::DataStorage::Queries::Tests::SetConstColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 489 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetConstColumns(Columns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583740"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 500 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131e02(EFlowControl& Flow, const FTestColumnInt& Column)
```

Лямбда AST · строки 500–503

```
499 Захват лямбды — [&LastValue]
501 Записывает в LastValue значение Column.TestInt
502 Записывает в Flow значение EFlowControl::Break
```

<a id="sym-1583741"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 506 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583742"></a>

## UE::Editor::DataStorage::Queries::Tests::SetConstColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 516 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetConstColumns(Columns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583743"></a>

## UE::Editor::DataStorage::Queries::Tests::Call

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 518 · prototype

```
Function. UE::Editor::DataStorage::Queries::Tests::Call(Context,Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583744"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 527 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14131f02(TQueryContext<SingleRowInfo, CurrentTableInfo> Context, const FTestColumnInt& Column)
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — []
528 Вызывает Context.GetCurrentRow()
529 Вызывает Context.GetCurrentTable()
```

<a id="sym-1583745"></a>

## UE::Editor::DataStorage::Queries::Tests::Context

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 533 · prototype

```
QueryContextMock UE::Editor::DataStorage::Queries::Tests::Context(Environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583746"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14132002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 539 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14132002()
```

Лямбда AST · строки 539–542

```
538 Захват лямбды — [&bCurrentRowCalled]
540 Записывает в bCurrentRowCalled значение true
541 Возвращает 1
```

<a id="sym-1583747"></a>

## UE::Editor::DataStorage::Queries::Tests::__anon5e3f14132102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 545 · function

```
UE::Editor::DataStorage::Queries::Tests::__anon5e3f14132102()
```

Лямбда AST · строки 545–548

```
544 Захват лямбды — [&bCurrentTableCalled]
546 Записывает в bCurrentTableCalled значение true
547 Возвращает 1
```

<a id="sym-1583748"></a>

## UE::Editor::DataStorage::Queries::Tests::SetConstColumns

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 555 · prototype

```
Response. UE::Editor::DataStorage::Queries::Tests::SetConstColumns(Columns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583749"></a>

## UE::Editor::DataStorage::Queries::Tests::ContextRequest

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 558 · prototype

```
TQueryContext<SingleRowInfo,CurrentTableInfo> UE::Editor::DataStorage::Queries::Tests::ContextRequest(Context)
```

Комментарий исходника

```
This is an order that would typically happen inside a query callback that calls a utility function.
```

<a id="sym-1583750"></a>

## UE::Editor::DataStorage::Queries::Tests::ForwardedContext

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 559 · prototype

```
TForwardingQueryContext<SingleRowInfo> UE::Editor::DataStorage::Queries::Tests::ForwardedContext(ContextRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583751"></a>

## UE::Editor::DataStorage::Queries::Tests::Call

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryFunctionsTests.cpp, строка 561 · prototype

```
Function. UE::Editor::DataStorage::Queries::Tests::Call(ForwardedContext,Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583752"></a>

## UE::Editor::DataStorage::Tests::RegisterTestTable

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 28 · function

```
TableHandle UE::Editor::DataStorage::Tests::RegisterTestTable() const
```

AST · строки 28–43

```
30 Объявляет — const TableHandle Table = TedsInterface->FindTable(TestTableName);
32 Если (Table != InvalidTableHandle)
34   Возвращает Table
37 Возвращает TedsInterface->RegisterTable( { FTestColumnA::StaticStruct(), FTestTagColumnA::StaticStruct() }, TestTableName)
```

<a id="sym-1583753"></a>

## UE::Editor::DataStorage::Tests::CreateTestRow

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 45 · function

```
RowHandle UE::Editor::DataStorage::Tests::CreateTestRow(TableHandle InTableHandle)
```

AST · строки 45–50

```
47 Объявляет — RowHandle Row = TedsInterface->AddRow(InTableHandle);
48 Вызывает Rows.Add(Row)
49 Возвращает Row
```

<a id="sym-1583754"></a>

## UE::Editor::DataStorage::Tests::RegisterQuery

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 52 · function

```
QueryHandle UE::Editor::DataStorage::Tests::RegisterQuery(FQueryDescription && Query)
```

AST · строки 52–57

```
54 Объявляет — QueryHandle QueryHandle = TedsInterface->RegisterQuery(MoveTemp(Query));
55 Вызывает QueryHandles.Add(QueryHandle)
56 Возвращает QueryHandle
```

<a id="sym-1583755"></a>

## UE::Editor::DataStorage::Tests::RegisterTestTableRows

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 59 · function

```
void UE::Editor::DataStorage::Tests::RegisterTestTableRows()
```

AST · строки 59–85

```
61 Объявляет — RowHandle RowA = CreateTestRow(TestTable);
62 Вызывает TedsInterface->AddColumns<FTestColumnB, FTestColumnC, FTestColumnD>(RowA)
63 Вызывает TedsInterface->AddColumns<FTestTagColumnB, FTestTagColumnC, FTestTagColumnD>(RowA)
64 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowA, Identifier1)
65 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowA, Identifier2)
66 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowA, Identifier3)
68 Объявляет — RowHandle RowB = CreateTestRow(TestTable);
69 Вызывает TedsInterface->AddColumns<FTestColumnB, FTestColumnD>(RowB)
70 Вызывает TedsInterface->AddColumns<FTestTagColumnB, FTestTagColumnC>(RowB)
71 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowB, Identifier1)
73 Объявляет — RowHandle RowC = CreateTestRow(TestTable);
74 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowC, Identifier2)
76 Объявляет — RowHandle RowD = CreateTestRow(TestTable);
77 Вызывает TedsInterface->AddColumns<FTestColumnC, FTestColumnD>(RowD)
78 Вызывает TedsInterface->AddColumns<FTestTagColumnD>(RowD)
79 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowD, Identifier3)
81 Объявляет — RowHandle RowE = CreateTestRow(TestTable);
82 Вызывает TedsInterface->AddColumns<FTestColumnB, FTestColumnC, FTestColumnD>(RowE)
83 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowE, Identifier2)
84 Вызывает TedsInterface->AddColumn<FTestColumnDynamic>(RowE, Identifier3)
```

<a id="sym-1583756"></a>

## UE::Editor::DataStorage::Tests::RegisterAndRunQuery

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 87 · function

```
TSet<RowHandle> UE::Editor::DataStorage::Tests::RegisterAndRunQuery(FQueryDescription & Query)
```

AST · строки 87–98

```
89 Объявляет — QueryHandle QueryHandle = RegisterQuery(MoveTemp(Query));
90 Объявляет — TSet<RowHandle> OutputRows;
92 Вызывает TedsInterface->RunQuery(QueryHandle, CreateDirectQueryCallbackBinding([&OutputRows](const IDirectQueryContext& Context, const RowHandle* RowArray) { OutputRows.Append(Context.GetRowHandles()); }))
97 Возвращает OutputRows
```

<a id="sym-1583757"></a>

## UE::Editor::DataStorage::Tests::RegisterAndRunQuery::__anon141c374a0102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 93 · function

```
UE::Editor::DataStorage::Tests::RegisterAndRunQuery::__anon141c374a0102(const IDirectQueryContext& Context, const RowHandle* RowArray)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [&OutputRows]
94 Вызывает OutputRows.Append(Context.GetRowHandles())
```

<a id="sym-1583758"></a>

## UE::Editor::DataStorage::Tests::TestQueryMerge_Success

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 100 · function

```
void UE::Editor::DataStorage::Tests::TestQueryMerge_Success(FQueryDescription & Query1,FQueryDescription & Query2)
```

AST · строки 100–121

```
103 Объявляет — FQueryDescription MergedQuery = Query1;
104 Объявляет — FText Error;
106 Объявляет — bool bMerged = MergeQueries(MergedQuery, Query2, &Error);
108 Вызывает TestTrue(TEXT("Expected successful merge between simple queries"), bMerged)
110 Объявляет — TSet<RowHandle> Rows1 = RegisterAndRunQuery(Query1);
111 Объявляет — TSet<RowHandle> Rows2 = RegisterAndRunQuery(Query2);
112 Объявляет — TSet<RowHandle> RowsMerged = RegisterAndRunQuery(MergedQuery);
114 Вызывает TestTrue(TEXT("Expected Query1 to have valid results"), !Rows1.IsEmpty())
115 Вызывает TestTrue(TEXT("Expected Query2 to have valid results"), !Rows2.IsEmpty())
117 Объявляет — TSet<RowHandle> RowsMerged_Expected = Rows1.Intersect(Rows2);
118 Объявляет — bool bResultsSame = RowsMerged.Difference(RowsMerged_Expected).IsEmpty();
120 Вызывает TestTrue(TEXT("Expected merge query output to be the same as the intersection of the individual query outputs"), bResultsSame)
```

<a id="sym-1583759"></a>

## UE::Editor::DataStorage::Tests::TestQueryMerge_Failure

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 123 · function

```
void UE::Editor::DataStorage::Tests::TestQueryMerge_Failure(FQueryDescription & Query1,FQueryDescription & Query2,const FString & InvalidReason)
```

AST · строки 123–132

```
126 Объявляет — FQueryDescription MergedQuery = Query1;
127 Объявляет — FText Error;
129 Объявляет — bool bMerged = MergeQueries(MergedQuery, Query2, &Error);
131 Вызывает TestFalse(FString::Printf(TEXT("Expected merge to fail because of %s"), *InvalidReason), bMerged)
```

<a id="sym-1583760"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 135 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC(QueryMergeTestFixture)
```

Границы Ctags · строки 135–432

```
139 Вызывает BeforeEach([this]() { Identifier1 = FName("Identifier1"); Identifier2 = FName("Identifier2"); Identifier3 = FName("Identifier3"); TedsInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); TestTrue("", TedsInterface != nullptr); TestTable = RegisterTestTable(); RegisterTestTableRows(); })
151 Вызывает Describe("QueryMerge", [this] { Describe("ValidMerge", [this] { Describe("Where()", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB, FTestTagColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .Any<FTestColumnB, FTestColumnD>() .None<FTestColumnC>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB>() .None<FTestTagColumnC>() .Compile(); FQueryDescription MergedQuery = Query1; FText Error; TestQueryMerge_Success(Query1, Query2); }); }); Describe("Select()", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .ReadWrite<FTestColumnB>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .ReadWrite<FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); }); Describe("FConditions", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Simple::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnB>() || TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1) && TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); }); Describe("Combination", [this] { It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where() .All<FTestColumnB, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where() .Any<FTestColumnB, FTestColumnC, FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Select()+FConditions"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where(TColumn<FTestTagColumnB>() || TColumn<FTestColumnC>()) .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where(TColumn<FTestColumnDynamic>(Identifier2) || TColumn<FTestColumnDynamic>(Identifier3)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); }); }); Describe("InvalidMerge", [this] { It(TEXT("Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .None<FTestColumnA>() .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnA>() and .None<FTestColumnA>()")); }); It(TEXT("Where()::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnDynamic>(Identifier1) .Compile(); FQueryDescription Query2 = Select() .Where() .None<FTestColumnDynamic>(Identifier1) .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnDynamic>(Identifier1) and .None<FTestColumnDynamic>(Identifier1)")); }); It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadWrite<FTestColumnA, FTestColumnB>() .Where() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnB>() .All<FTestColumnA>() .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()")); }); It(TEXT("Select()+Where()::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadWrite<FTestColumnDynamic>(Identifier2) .Where() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnDynamic>(Identifier2) .All<FTestColumnDynamic>(Identifier1) .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()")); }); }); })
413 Вызывает AfterEach([this]() { for (RowHandle Row : Rows) { TedsInterface->RemoveRow(Row); } Rows.Empty(Rows.Num()); for (QueryHandle QueryHandle : QueryHandles) { TedsInterface->UnregisterQuery(QueryHandle); } QueryHandles.Empty(QueryHandles.Num()); TedsInterface = nullptr; Identifier1 = NAME_None; Identifier2 = NAME_None; Identifier3 = NAME_None; })
```

<a id="sym-1583761"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 140 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0202()
```

Лямбда AST · строки 140–149

```
139 Захват лямбды — [this]
141 Записывает в Identifier1 значение FName("Identifier1")
142 Записывает в Identifier2 значение FName("Identifier2")
143 Записывает в Identifier3 значение FName("Identifier3")
144 Записывает в TedsInterface значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
145 Вызывает TestTrue("", TedsInterface != nullptr)
147 Записывает в TestTable значение RegisterTestTable()
148 Вызывает RegisterTestTableRows()
```

<a id="sym-1583762"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 152 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302
```

Лямбда AST · строки 152–411

```
151 Захват лямбды — [this]
153 Вызывает Describe("ValidMerge", [this] { Describe("Where()", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB, FTestTagColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .Any<FTestColumnB, FTestColumnD>() .None<FTestColumnC>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB>() .None<FTestTagColumnC>() .Compile(); FQueryDescription MergedQuery = Query1; FText Error; TestQueryMerge_Success(Query1, Query2); }); }); Describe("Select()", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .ReadWrite<FTestColumnB>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .ReadWrite<FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); }); Describe("FConditions", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Simple::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnB>() || TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1) && TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); }); Describe("Combination", [this] { It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where() .All<FTestColumnB, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where() .Any<FTestColumnB, FTestColumnC, FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Select()+FConditions"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where(TColumn<FTestTagColumnB>() || TColumn<FTestColumnC>()) .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where(TColumn<FTestColumnDynamic>(Identifier2) || TColumn<FTestColumnDynamic>(Identifier3)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); }); })
335 Вызывает Describe("InvalidMerge", [this] { It(TEXT("Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .None<FTestColumnA>() .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnA>() and .None<FTestColumnA>()")); }); It(TEXT("Where()::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnDynamic>(Identifier1) .Compile(); FQueryDescription Query2 = Select() .Where() .None<FTestColumnDynamic>(Identifier1) .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnDynamic>(Identifier1) and .None<FTestColumnDynamic>(Identifier1)")); }); It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadWrite<FTestColumnA, FTestColumnB>() .Where() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnB>() .All<FTestColumnA>() .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()")); }); It(TEXT("Select()+Where()::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadWrite<FTestColumnDynamic>(Identifier2) .Where() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnDynamic>(Identifier2) .All<FTestColumnDynamic>(Identifier1) .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()")); }); })
```

<a id="sym-1583763"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 154 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402
```

Лямбда AST · строки 154–333

```
153 Захват лямбды — [this]
155 Вызывает Describe("Where()", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB, FTestTagColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .Any<FTestColumnB, FTestColumnD>() .None<FTestColumnC>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB>() .None<FTestTagColumnC>() .Compile(); FQueryDescription MergedQuery = Query1; FText Error; TestQueryMerge_Success(Query1, Query2); }); })
197 Вызывает Describe("Select()", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .ReadWrite<FTestColumnB>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .ReadWrite<FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); })
232 Вызывает Describe("FConditions", [this] { It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Simple::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Complex::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnB>() || TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1) && TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); })
295 Вызывает Describe("Combination", [this] { It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where() .All<FTestColumnB, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where() .Any<FTestColumnB, FTestColumnC, FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); }); It(TEXT("Select()+FConditions"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where(TColumn<FTestTagColumnB>() || TColumn<FTestColumnC>()) .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where(TColumn<FTestColumnDynamic>(Identifier2) || TColumn<FTestColumnDynamic>(Identifier3)) .Compile(); TestQueryMerge_Success(Query1, Query2); }); })
```

<a id="sym-1583764"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 156 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0502
```

Лямбда AST · строки 156–195

```
155 Захват лямбды — [this]
157 Вызывает It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB, FTestTagColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); })
174 Вызывает It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .Any<FTestColumnB, FTestColumnD>() .None<FTestColumnC>() .Compile(); FQueryDescription Query2 = Select() .Where() .All<FTestColumnB>() .None<FTestTagColumnC>() .Compile(); FQueryDescription MergedQuery = Query1; FText Error; TestQueryMerge_Success(Query1, Query2); })
```

<a id="sym-1583765"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0502::__anon141c374a0602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 158 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0502::__anon141c374a0602()
```

Лямбда AST · строки 158–172

```
157 Захват лямбды — [this]
159 Объявляет — FQueryDescription Query1 = Select() .Where() .All<FTestColumnA, FTestTagColumnA>() .Compile();
165 Объявляет — FQueryDescription Query2 = Select() .Where() .All<FTestColumnB, FTestTagColumnB>() .Compile();
171 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583766"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0502::__anon141c374a0702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 175 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0502::__anon141c374a0702()
```

Лямбда AST · строки 175–194

```
174 Захват лямбды — [this]
176 Объявляет — FQueryDescription Query1 = Select() .Where() .Any<FTestColumnB, FTestColumnD>() .None<FTestColumnC>() .Compile();
183 Объявляет — FQueryDescription Query2 = Select() .Where() .All<FTestColumnB>() .None<FTestTagColumnC>() .Compile();
190 Объявляет — FQueryDescription MergedQuery = Query1;
191 Объявляет — FText Error;
193 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583767"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 198 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0802
```

Лямбда AST · строки 198–230

```
197 Захват лямбды — [this]
199 Вызывает It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .Compile(); TestQueryMerge_Success(Query1, Query2); })
214 Вызывает It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .ReadWrite<FTestColumnB>() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .ReadWrite<FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); })
```

<a id="sym-1583768"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0802::__anon141c374a0902

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 200 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0802::__anon141c374a0902()
```

Лямбда AST · строки 200–212

```
199 Захват лямбды — [this]
201 Объявляет — FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Compile();
206 Объявляет — FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .Compile();
211 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583769"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0802::__anon141c374a0a02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 215 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0802::__anon141c374a0a02()
```

Лямбда AST · строки 215–229

```
214 Захват лямбды — [this]
216 Объявляет — FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .ReadWrite<FTestColumnB>() .Compile();
222 Объявляет — FQueryDescription Query2 = Select() .ReadOnly<FTestColumnB>() .ReadWrite<FTestColumnD>() .Compile();
228 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583770"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 233 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02
```

Лямбда AST · строки 233–293

```
232 Захват лямбды — [this]
234 Вызывает It(TEXT("Simple"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); })
249 Вызывает It(TEXT("Complex"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile(); TestQueryMerge_Success(Query1, Query2); })
264 Вызывает It(TEXT("Simple::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); })
279 Вызывает It(TEXT("Complex::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnB>() || TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1) && TColumn<FTestColumnDynamic>(Identifier2)) .Compile(); TestQueryMerge_Success(Query1, Query2); })
```

<a id="sym-1583771"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0c02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 235 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0c02()
```

Лямбда AST · строки 235–247

```
234 Захват лямбды — [this]
236 Объявляет — FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile();
241 Объявляет — FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile();
246 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583772"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0d02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 250 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0d02()
```

Лямбда AST · строки 250–262

```
249 Захват лямбды — [this]
251 Объявляет — FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnA>() && TColumn<FTestTagColumnA>()) .Compile();
256 Объявляет — FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnB>() && TColumn<FTestTagColumnB>()) .Compile();
261 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583773"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0e02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 265 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0e02()
```

Лямбда AST · строки 265–277

```
264 Захват лямбды — [this]
266 Объявляет — FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1)) .Compile();
271 Объявляет — FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier2)) .Compile();
276 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583774"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0f02

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 280 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a0b02::__anon141c374a0f02()
```

Лямбда AST · строки 280–292

```
279 Захват лямбды — [this]
281 Объявляет — FQueryDescription Query1 = Select() .Where(TColumn<FTestColumnB>() || TColumn<FTestColumnDynamic>(Identifier2)) .Compile();
286 Объявляет — FQueryDescription Query2 = Select() .Where(TColumn<FTestColumnDynamic>(Identifier1) && TColumn<FTestColumnDynamic>(Identifier2)) .Compile();
291 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583775"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a1002

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 296 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a1002
```

Лямбда AST · строки 296–332

```
295 Захват лямбды — [this]
297 Вызывает It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where() .All<FTestColumnB, FTestTagColumnA>() .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where() .Any<FTestColumnB, FTestColumnC, FTestColumnD>() .Compile(); TestQueryMerge_Success(Query1, Query2); })
316 Вызывает It(TEXT("Select()+FConditions"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where(TColumn<FTestTagColumnB>() || TColumn<FTestColumnC>()) .Compile(); FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where(TColumn<FTestColumnDynamic>(Identifier2) || TColumn<FTestColumnDynamic>(Identifier3)) .Compile(); TestQueryMerge_Success(Query1, Query2); })
```

<a id="sym-1583776"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a1002::__anon141c374a1102

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 298 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a1002::__anon141c374a1102()
```

Лямбда AST · строки 298–314

```
297 Захват лямбды — [this]
299 Объявляет — FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where() .All<FTestColumnB, FTestTagColumnA>() .Compile();
306 Объявляет — FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where() .Any<FTestColumnB, FTestColumnC, FTestColumnD>() .Compile();
313 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583777"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a1002::__anon141c374a1202

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 317 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a0402::__anon141c374a1002::__anon141c374a1202()
```

Лямбда AST · строки 317–331

```
316 Захват лямбды — [this]
318 Объявляет — FQueryDescription Query1 = Select() .ReadOnly<FTestColumnA>() .Where(TColumn<FTestTagColumnB>() || TColumn<FTestColumnC>()) .Compile();
324 Объявляет — FQueryDescription Query2 = Select() .ReadWrite<FTestColumnDynamic>(Identifier1) .Where(TColumn<FTestColumnDynamic>(Identifier2) || TColumn<FTestColumnDynamic>(Identifier3)) .Compile();
330 Вызывает TestQueryMerge_Success(Query1, Query2)
```

<a id="sym-1583778"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 336 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302
```

Лямбда AST · строки 336–409

```
335 Захват лямбды — [this]
337 Вызывает It(TEXT("Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnA>() .Compile(); FQueryDescription Query2 = Select() .Where() .None<FTestColumnA>() .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnA>() and .None<FTestColumnA>()")); })
354 Вызывает It(TEXT("Where()::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .Where() .All<FTestColumnDynamic>(Identifier1) .Compile(); FQueryDescription Query2 = Select() .Where() .None<FTestColumnDynamic>(Identifier1) .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnDynamic>(Identifier1) and .None<FTestColumnDynamic>(Identifier1)")); })
372 Вызывает It(TEXT("Select()+Where()"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadWrite<FTestColumnA, FTestColumnB>() .Where() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnB>() .All<FTestColumnA>() .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()")); })
391 Вызывает It(TEXT("Select()+Where()::Dynamic"), EAsyncExecution::TaskGraphMainTick, [this]() { FQueryDescription Query1 = Select() .ReadWrite<FTestColumnDynamic>(Identifier2) .Where() .Compile(); FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnDynamic>(Identifier2) .All<FTestColumnDynamic>(Identifier1) .Compile(); TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()")); })
```

<a id="sym-1583779"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1402

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 338 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1402()
```

Лямбда AST · строки 338–352

```
337 Захват лямбды — [this]
339 Объявляет — FQueryDescription Query1 = Select() .Where() .All<FTestColumnA>() .Compile();
345 Объявляет — FQueryDescription Query2 = Select() .Where() .None<FTestColumnA>() .Compile();
351 Вызывает TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnA>() and .None<FTestColumnA>()"))
```

<a id="sym-1583780"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1502

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 355 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1502()
```

Лямбда AST · строки 355–370

```
354 Захват лямбды — [this]
356 Объявляет — FQueryDescription Query1 = Select() .Where() .All<FTestColumnDynamic>(Identifier1) .Compile();
362 Объявляет — FQueryDescription Query2 = Select() .Where() .None<FTestColumnDynamic>(Identifier1) .Compile();
368 Вызывает TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .All<FTestColumnDynamic>(Identifier1) and .None<FTestColumnDynamic>(Identifier1)"))
```

<a id="sym-1583781"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1602

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 373 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1602()
```

Лямбда AST · строки 373–389

```
372 Захват лямбды — [this]
374 Объявляет — FQueryDescription Query1 = Select() .ReadWrite<FTestColumnA, FTestColumnB>() .Where() .Compile();
380 Объявляет — FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnB>() .All<FTestColumnA>() .Compile();
388 Вызывает TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()"))
```

<a id="sym-1583782"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1702

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 392 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a0302::__anon141c374a1302::__anon141c374a1702()
```

Лямбда AST · строки 392–408

```
391 Захват лямбды — [this]
393 Объявляет — FQueryDescription Query1 = Select() .ReadWrite<FTestColumnDynamic>(Identifier2) .Where() .Compile();
399 Объявляет — FQueryDescription Query2 = Select() .ReadOnly<FTestColumnC>() .Where() .None<FTestColumnDynamic>(Identifier2) .All<FTestColumnDynamic>(Identifier1) .Compile();
407 Вызывает TestQueryMerge_Failure(Query1, Query2, TEXT("Conflicting conditions .ReadWrite<FTestColumnB>() and .None<FTestColumnB>()"))
```

<a id="sym-1583783"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a1802

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementQueryMergeTests.cpp, строка 414 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon141c374a1802()
```

Лямбда AST · строки 414–431

```
413 Захват лямбды — [this]
415 Перебор — for (RowHandle Row : Rows)
417   Вызывает TedsInterface->RemoveRow(Row)
419 Вызывает Rows.Empty(Rows.Num())
421 Перебор — for (QueryHandle QueryHandle : QueryHandles)
423   Вызывает TedsInterface->UnregisterQuery(QueryHandle)
425 Вызывает QueryHandles.Empty(QueryHandles.Num())
427 Записывает в TedsInterface значение nullptr
428 Записывает в Identifier1 значение NAME_None
429 Записывает в Identifier2 значение NAME_None
430 Записывает в Identifier3 значение NAME_None
```

<a id="sym-1583784"></a>

## UE::Editor::DataStorage::Tests::Private::Compare

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 10 · function

```
bool UE::Editor::DataStorage::Tests::Private::Compare(const UE::Editor::DataStorage::FRowHandleArray & Array,TConstArrayView<UE::Editor::DataStorage::RowHandle> Rows)
```

AST · строки 10–35

```
12 Объявляет — using namespace UE::Editor::DataStorage;
14 Объявляет — FRowHandleArrayView StoredRows = Array.GetRows();
15 Если (StoredRows.Num() == Rows.Num())
17   Объявляет — const RowHandle* StoredFront = StoredRows.GetData();
18   Объявляет — const RowHandle* Front = Rows.GetData();
19   Объявляет — int32 Count = Rows.Num();
21   Цикл — for (int32 Counter = 0; Counter < Count; ++Counter)
23     Если (*StoredFront++ != *Front++)
25       Возвращает false
29   Возвращает true
31 Иначе
33   Возвращает false
```

<a id="sym-1583785"></a>

## UE::Editor::DataStorage::Tests::Private::VerifyIsSorted

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 37 · function

```
bool UE::Editor::DataStorage::Tests::Private::VerifyIsSorted(const UE::Editor::DataStorage::FRowHandleArray & Array)
```

AST · строки 37–54

```
39 Объявляет — using namespace UE::Editor::DataStorage;
41 Объявляет — const RowHandle* Previous = Array.GetRows().GetData();
42 Объявляет — const RowHandle* Front = Previous + 1;
43 Объявляет — const RowHandle* End = Previous + Array.GetRows().Num();
44 Цикл с условием — while (Front < End)
46   Если (*Previous > *Front)
48     Возвращает false
50   Операция — ++Previous
51   Операция — ++Front
53 Возвращает true
```

<a id="sym-1583786"></a>

## UE::Editor::DataStorage::Tests::Private::VerifyIsUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 56 · function

```
bool UE::Editor::DataStorage::Tests::Private::VerifyIsUnique(const UE::Editor::DataStorage::FRowHandleArray & Array)
```

AST · строки 56–74

```
58 Объявляет — using namespace UE::Editor::DataStorage;
60 Объявляет — const RowHandle* Begin = Array.GetRows().GetData();
61 Объявляет — const RowHandle* Previous = Begin;
62 Объявляет — const RowHandle* Front = Begin + 1;
63 Объявляет — const RowHandle* End = Begin + Array.GetRows().Num();
64 Цикл с условием — while (Front < End)
66   Если (*Previous == *Front)
68     Возвращает false
70   Операция — ++Previous
71   Операция — ++Front
73 Возвращает true
```

<a id="sym-1583787"></a>

## Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 127 · prototype

```
Array. Append(NewValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583788"></a>

## Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 146 · prototype

```
Array. Append(NewValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583789"></a>

## NewValues

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 160 · prototype

```
FRowHandleArrayView NewValues(ArrayData1,FRowHandleArrayView::EFlags::IsUnique)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583790"></a>

## Append

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 162 · prototype

```
Array. Append(NewValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583791"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 184 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsUnique))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583792"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 207 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsUnique))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583793"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 212 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583794"></a>

## Remove

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 225 · prototype

```
Array. Remove(RemoveRowsView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583795"></a>

## Remove

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 240 · prototype

```
Array. Remove(RemoveRowsView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583796"></a>

## Remove

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 255 · prototype

```
Array. Remove(RemoveRowsView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583797"></a>

## Remove

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 270 · prototype

```
Array. Remove(RemoveRowsView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583798"></a>

## Remove

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 285 · prototype

```
Array. Remove(RemoveRowsView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583799"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 303 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsUnique))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583800"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 311 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsUnique))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583801"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 320 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583802"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 333 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsUnique))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583803"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 335 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583804"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 353 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsUnique))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583805"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 355 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583806"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 368 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583807"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 376 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583808"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 384 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583809"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 385 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583810"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 394 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583811"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 402 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583812"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 403 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583813"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 411 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583814"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 412 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583815"></a>

## Reserve

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 422 · prototype

```
Array. Reserve(Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583816"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 428 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583817"></a>

## MakeUnique

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 429 · prototype

```
Array. MakeUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583818"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 438 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583819"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 446 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583820"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 447 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583821"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 455 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583822"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 456 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583823"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 464 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583824"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 465 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583825"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 473 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583826"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 474 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583827"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 483 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583828"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 484 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583829"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 492 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583830"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 493 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583831"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 501 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583832"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 502 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583833"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 510 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583834"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 511 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583835"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 519 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583836"></a>

## ReduceToDuplicates

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 520 · prototype

```
Array. ReduceToDuplicates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583837"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 531 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583838"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 553 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583839"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 575 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583840"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 596 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData0,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583841"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 597 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583842"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 607 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData0,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583843"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 619 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583844"></a>

## SortedMerge

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 620 · prototype

```
Array. SortedMerge(FRowHandleArrayView (ArrayData1,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583845"></a>

## SortedMerge

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 632 · prototype

```
Array. SortedMerge(FRowHandleArrayView (ArrayData1,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583846"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 641 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData0,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583847"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 642 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583848"></a>

## SortedMerge

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 643 · prototype

```
Array. SortedMerge(FRowHandleArrayView (ArrayData1,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583849"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 652 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (ArrayData0,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583850"></a>

## SortedMerge

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 654 · prototype

```
Array. SortedMerge(FRowHandleArrayView (ArrayData1,FRowHandleArrayView::EFlags::IsSorted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583851"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 664 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583852"></a>

## Reserve

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 685 · prototype

```
TestRange. Reserve(Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583853"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 692 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (Source,FRowHandleArrayView::EFlags::None))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583854"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 693 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583855"></a>

## Shrink

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 694 · prototype

```
Array. Shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583856"></a>

## MergeArray

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 697 · prototype

```
FRowHandleArray MergeArray(FRowHandleArrayView (Merge,FRowHandleArrayView::EFlags::None))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583857"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 698 · prototype

```
MergeArray. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583858"></a>

## SortedMerge

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 700 · prototype

```
Array. SortedMerge(MergeArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583859"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 702 · prototype

```
TestRange. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583860"></a>

## Reserve

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 711 · prototype

```
TestRange. Reserve(Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583861"></a>

## Array

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 718 · prototype

```
FRowHandleArray Array(FRowHandleArrayView (Source,FRowHandleArrayView::EFlags::None))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583862"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 719 · prototype

```
Array. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583863"></a>

## Reserve

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 720 · prototype

```
Array. Reserve(Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583864"></a>

## MergeArray

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 723 · prototype

```
FRowHandleArray MergeArray(FRowHandleArrayView (Merge,FRowHandleArrayView::EFlags::None))
```

Реализация для этой записи пока не установлена.

<a id="sym-1583865"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 724 · prototype

```
MergeArray. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583866"></a>

## SortedMerge

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 726 · prototype

```
Array. SortedMerge(MergeArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1583867"></a>

## Sort

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 728 · prototype

```
TestRange. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583868"></a>

## InvertOrder

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 737 · prototype

```
Array. InvertOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583869"></a>

## InvertOrder

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 753 · prototype

```
Array. InvertOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583870"></a>

## InvertOrder

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 769 · prototype

```
Array. InvertOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583871"></a>

## InvertOrder

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 779 · prototype

```
Array. InvertOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583872"></a>

## InvertOrder

Source/Runtime/TypedElementFramework/Tests/Elements/Framework/TypedElementRowHandleArrayTests.cpp, строка 780 · prototype

```
Array. InvertOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1583873"></a>

## FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromName

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementInterfaceCustomization.cpp, строка 6 · function

```
FTypedHandleTypeId FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromName(const FName InElementTypeName) const
```

AST · строки 6–9

```
8 Возвращает UTypedElementRegistry::GetInstance()->GetRegisteredElementTypeId(InElementTypeName)
```

<a id="sym-1583874"></a>

## FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromNameChecked

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementInterfaceCustomization.cpp, строка 11 · function

```
FTypedHandleTypeId FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromNameChecked(const FName InElementTypeName) const
```

AST · строки 11–16

```
13 Объявляет — const FTypedHandleTypeId ElementTypeId = GetElementTypeIdFromName(InElementTypeName);
14 Вызывает checkf(ElementTypeId > 0, TEXT("Element type '%s' has not been registered!"), *InElementTypeName.ToString())
15 Возвращает ElementTypeId
```

<a id="sym-1583875"></a>

## TypedElementListObjectUtil::GetObjectOfType

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 9 · function

```
UObject * TypedElementListObjectUtil::GetObjectOfType(const TTypedElement<ITypedElementObjectInterface> & InObjectElement,const UClass * InRequiredClass)
```

AST · строки 9–15

```
11 Объявляет — UObject* ElementObject = InObjectElement ? InObjectElement.GetObject() : nullptr;
12 Возвращает (ElementObject && (!InRequiredClass || ElementObject->IsA(InRequiredClass) || ElementObject->GetClass()->ImplementsInterface(InRequiredClass))) ? ElementObject : nullptr
```

<a id="sym-1583876"></a>

## TypedElementListObjectUtil::HasObjects

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 17 · function

```
bool TypedElementListObjectUtil::HasObjects(FTypedElementListConstRef InElementList,const UClass * InRequiredClass)
```

AST · строки 17–28

```
19 Объявляет — bool bHasObjects = false;
21 Вызывает ForEachObject(InElementList, [&bHasObjects](const UObject*) { bHasObjects = true; return false; }, InRequiredClass)
27 Возвращает bHasObjects
```

<a id="sym-1583877"></a>

## TypedElementListObjectUtil::HasObjects::__anon0f6b6b800102

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 22 · function

```
TypedElementListObjectUtil::HasObjects::__anon0f6b6b800102(const UObject*)
```

Лямбда AST · строки 22–25

```
21 Захват лямбды — [&bHasObjects]
23 Записывает в bHasObjects значение true
24 Возвращает false
```

<a id="sym-1583878"></a>

## TypedElementListObjectUtil::CountObjects

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 30 · function

```
int32 TypedElementListObjectUtil::CountObjects(FTypedElementListConstRef InElementList,const UClass * InRequiredClass)
```

AST · строки 30–41

```
32 Объявляет — int32 NumObjects = 0;
34 Вызывает ForEachObject(InElementList, [&NumObjects](const UObject*) { ++NumObjects; return true; }, InRequiredClass)
40 Возвращает NumObjects
```

<a id="sym-1583879"></a>

## TypedElementListObjectUtil::CountObjects::__anon0f6b6b800202

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 35 · function

```
TypedElementListObjectUtil::CountObjects::__anon0f6b6b800202(const UObject*)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [&NumObjects]
36 Операция — ++NumObjects
37 Возвращает true
```

<a id="sym-1583880"></a>

## TypedElementListObjectUtil::ForEachObject

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 43 · function

```
void TypedElementListObjectUtil::ForEachObject(FTypedElementListConstRef InElementList,TFunctionRef<bool (UObject *)> InCallback,const UClass * InRequiredClass)
```

AST · строки 43–53

```
45 Вызывает InElementList->ForEachElement<ITypedElementObjectInterface>([&InCallback, InRequiredClass](const TTypedElement<ITypedElementObjectInterface>& InObjectElement) { if (UObject* ElementObject = GetObjectOfType(InObjectElement, InRequiredClass)) { return InCallback(ElementObject); } return true; })
```

<a id="sym-1583881"></a>

## TypedElementListObjectUtil::ForEachObject::__anon0f6b6b800302

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 46 · function

```
TypedElementListObjectUtil::ForEachObject::__anon0f6b6b800302(const TTypedElement<ITypedElementObjectInterface>& InObjectElement)
```

Лямбда AST · строки 46–52

```
45 Захват лямбды — [&InCallback, InRequiredClass]
47 Если (UObject* ElementObject = GetObjectOfType(InObjectElement, InRequiredClass))
49   Возвращает InCallback(ElementObject)
51 Возвращает true
```

<a id="sym-1583882"></a>

## TypedElementListObjectUtil::GetObjects

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 55 · function

```
TArray<UObject * > TypedElementListObjectUtil::GetObjects(FTypedElementListConstRef InElementList,const UClass * InRequiredClass)
```

AST · строки 55–67

```
57 Объявляет — TArray<UObject*> SelectedObjects;
58 Вызывает SelectedObjects.Reserve(InElementList->Num())
60 Вызывает ForEachObject(InElementList, [&SelectedObjects](UObject* InObject) { SelectedObjects.Add(InObject); return true; }, InRequiredClass)
66 Возвращает SelectedObjects
```

<a id="sym-1583883"></a>

## TypedElementListObjectUtil::GetObjects::__anon0f6b6b800402

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 61 · function

```
TypedElementListObjectUtil::GetObjects::__anon0f6b6b800402(UObject* InObject)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [&SelectedObjects]
62 Вызывает SelectedObjects.Add(InObject)
63 Возвращает true
```

<a id="sym-1583884"></a>

## TypedElementListObjectUtil::GetTopObject

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 69 · function

```
UObject * TypedElementListObjectUtil::GetTopObject(FTypedElementListConstRef InElementList,const UClass * InRequiredClass)
```

AST · строки 69–83

```
71 Объявляет — TTypedElement<ITypedElementObjectInterface> TempElement;
72 Цикл — for (int32 ElementIndex = 0; ElementIndex < InElementList->Num(); ++ElementIndex)
74   Вызывает InElementList->GetElementAt(ElementIndex, TempElement)
76   Если (UObject* ElementObject = GetObjectOfType(TempElement, InRequiredClass))
78     Возвращает ElementObject
82 Возвращает nullptr
```

<a id="sym-1583885"></a>

## TypedElementListObjectUtil::GetBottomObject

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 85 · function

```
UObject * TypedElementListObjectUtil::GetBottomObject(FTypedElementListConstRef InElementList,const UClass * InRequiredClass)
```

AST · строки 85–99

```
87 Объявляет — TTypedElement<ITypedElementObjectInterface> TempElement;
88 Цикл — for (int32 ElementIndex = InElementList->Num() - 1; ElementIndex >= 0; --ElementIndex)
90   Вызывает InElementList->GetElementAt(ElementIndex, TempElement)
92   Если (UObject* ElementObject = GetObjectOfType(TempElement, InRequiredClass))
94     Возвращает ElementObject
98 Возвращает nullptr
```

<a id="sym-1583886"></a>

## TypedElementListObjectUtil::HasObjectsOfExactClass

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 101 · function

```
bool TypedElementListObjectUtil::HasObjectsOfExactClass(FTypedElementListConstRef InElementList,const UClass * InClass)
```

AST · строки 101–104

```
103 Возвращает CountObjectsOfExactClass(InElementList, InClass) > 0
```

<a id="sym-1583887"></a>

## TypedElementListObjectUtil::CountObjectsOfExactClass

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 106 · function

```
int32 TypedElementListObjectUtil::CountObjectsOfExactClass(FTypedElementListConstRef InElementList,const UClass * InClass)
```

AST · строки 106–109

```
108 Возвращает InElementList->GetCounter().GetCounterValue(NAME_Class, InClass)
```

<a id="sym-1583888"></a>

## TypedElementListObjectUtil::ForEachObjectClass

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 111 · function

```
void TypedElementListObjectUtil::ForEachObjectClass(FTypedElementListConstRef InElementList,TFunctionRef<bool (UClass *)> InCallback)
```

AST · строки 111–117

```
113 Вызывает InElementList->GetCounter().ForEachCounterValue<UClass*>(NAME_Class, [&InCallback](UClass* InClass, FTypedElementCounter::FCounterValue InCount) { return InCallback(InClass); })
```

<a id="sym-1583889"></a>

## TypedElementListObjectUtil::ForEachObjectClass::__anon0f6b6b800502

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementListObjectUtil.cpp, строка 114 · function

```
TypedElementListObjectUtil::ForEachObjectClass::__anon0f6b6b800502(UClass* InClass, FTypedElementCounter::FCounterValue InCount)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&InCallback]
115 Возвращает InCallback(InClass)
```

<a id="sym-1583890"></a>

## FTypedElementSelectionCustomization::GetNormalizedElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 32 · function

```
void FTypedElementSelectionCustomization::GetNormalizedElements(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListConstRef InSelectionSet,const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements)
```

AST · строки 32–48

```
36 Объявляет — FTypedElementHandle ElementToTest = InElementSelectionHandle;
37 Цикл с условием — while (TTypedElement<ITypedElementHierarchyInterface> ElementHierarchyHandle = InSelectionSet->GetElement<ITypedElementHierarchyInterface>(ElementToTest))
39   Записывает в ElementToTest значение ElementHierarchyHandle.GetParentElement()
40   Если (ElementToTest && InSelectionSet->Contains(ElementToTest))
42     Завершает вызов без значения
47 Вызывает OutNormalizedElements->Add(InElementSelectionHandle)
```

<a id="sym-1583891"></a>

## UTypedElementSelectionSet::UTypedElementSelectionSet

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 51 · function

```
UTypedElementSelectionSet::UTypedElementSelectionSet()
```

AST · строки 51–68

```
53 Если (!HasAnyFlags(RF_ClassDefaultObject))
55   Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
56   Вызывает Registry->OnElementReplaced().AddUObject(this, &UTypedElementSelectionSet::OnElementReplaced)
57   Вызывает Registry->OnElementUpdated().AddUObject(this, &UTypedElementSelectionSet::OnElementUpdated)
59   Записывает в ElementList значение Registry->CreateElementList()
60   Вызывает ElementList->OnPreChange().AddUObject(this, &UTypedElementSelectionSet::OnElementListPreChange)
61   Вызывает ElementList->OnChanged().AddUObject(this, &UTypedElementSelectionSet::OnElementListChanged)
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
66   Объявляет — static const FAutoRegisterTextReferenceCollectorCallback AutomaticRegistrationOfTextReferenceCollector(UTypedElementSelectionSet::StaticClass(), [](UObject* Object, FArchive& Ar) {});
```

<a id="sym-1583892"></a>

## UTypedElementSelectionSet::UTypedElementSelectionSet::__anon94cd2aa10102

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 66 · function

```
UTypedElementSelectionSet::UTypedElementSelectionSet::__anon94cd2aa10102(UObject* Object, FArchive& Ar)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — []
66 Пустое тело функции.
```

<a id="sym-1583893"></a>

## UTypedElementSelectionSet::PreEditUndo

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 71 · function

```
void UTypedElementSelectionSet::PreEditUndo()
```

AST · строки 71–81

```
73 Вызывает Super::PreEditUndo()
75 Вызывает checkf(!PendingUndoRedoState, TEXT("PendingUndoRedoState was set! Missing call to PostEditUndo?"))
76 Записывает в PendingUndoRedoState значение MakeUnique<FTypedElementSelectionSetState>(GetCurrentSelectionState())
78 Объявляет — FTypedElementSelectionSetState EmptySelectionState;
79 Записывает в EmptySelectionState.CreatedFromSelectionSet значение this
80 Вызывает RestoreSelectionState(EmptySelectionState)
```

<a id="sym-1583894"></a>

## UTypedElementSelectionSet::PostEditUndo

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 83 · function

```
void UTypedElementSelectionSet::PostEditUndo()
```

AST · строки 83–90

```
85 Вызывает Super::PostEditUndo()
87 Вызывает checkf(PendingUndoRedoState, TEXT("PendingUndoRedoState was null! Missing call to PreEditUndo?"))
88 Вызывает RestoreSelectionState(*PendingUndoRedoState)
89 Вызывает PendingUndoRedoState.Reset()
```

<a id="sym-1583895"></a>

## UTypedElementSelectionSet::Modify

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 92 · function

```
bool UTypedElementSelectionSet::Modify(bool bAlwaysMarkDirty)
```

AST · строки 92–112

```
94 Если (GUndo && CanModify() && !GUndo->ContainsObject(this))
96   Объявляет — bool bCanModify = true;
97   Вызывает ElementList->ForEachElement<ITypedElementSelectionInterface>([&bCanModify](const TTypedElement<ITypedElementSelectionInterface>& InSelectionElement) { bCanModify = !InSelectionElement.ShouldPreventTransactions(); return bCanModify; })
103   Если (!bCanModify)
105     Возвращает false
108   Возвращает Super::Modify(bAlwaysMarkDirty)
111 Возвращает false
```

<a id="sym-1583896"></a>

## UTypedElementSelectionSet::Modify::__anon94cd2aa10202

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 98 · function

```
UTypedElementSelectionSet::Modify::__anon94cd2aa10202(const TTypedElement<ITypedElementSelectionInterface>& InSelectionElement)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&bCanModify]
99 Записывает в bCanModify значение !InSelectionElement.ShouldPreventTransactions()
100 Возвращает bCanModify
```

<a id="sym-1583897"></a>

## UTypedElementSelectionSet::BeginDestroy

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 115 · function

```
void UTypedElementSelectionSet::BeginDestroy()
```

AST · строки 115–123

```
117 Если (ElementList)
119   Вызывает ElementList->Empty()
122 Вызывает Super::BeginDestroy()
```

<a id="sym-1583898"></a>

## UTypedElementSelectionSet::Serialize

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 125 · function

```
void UTypedElementSelectionSet::Serialize(FArchive & Ar)
```

AST · строки 125–183

```
127 Вызывает checkf(!Ar.IsPersistent() || this->HasAnyFlags(RF_ClassDefaultObject), TEXT("UTypedElementSelectionSet can only be serialized by transient archives!"))
130 Объявляет — const bool bIsUndoRedo = PendingUndoRedoState && Ar.IsTransacting();
132 Объявляет — FTypedElementSelectionSetState TmpSelectionState;
133 Записывает в TmpSelectionState.CreatedFromSelectionSet значение this
135 Объявляет — FTypedElementSelectionSetState& SelectionState = bIsUndoRedo ? *PendingUndoRedoState : TmpSelectionState;
137 Если (Ar.IsSaving())
139   Если (ElementList && !bIsUndoRedo)
141     Записывает в TmpSelectionState значение GetCurrentSelectionState()
144   Объявляет — int32 NumTransactedElements = SelectionState.TransactedElements.Num();
145   Операция — Ar << NumTransactedElements
147   Перебор — for (const TUniquePtr<ITypedElementTransactedElement>& TransactedElement : SelectionState.TransactedElements)
149     Объявляет — FTypedHandleTypeId TypeId = TransactedElement->GetElementType();
150     Операция — Ar << TypeId
152     Вызывает TransactedElement->Serialize(Ar)
155 Иначе
155   Если (Ar.IsLoading())
157     Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
159     Объявляет — int32 NumTransactedElements = 0;
160     Операция — Ar << NumTransactedElements
162     Вызывает SelectionState.TransactedElements.Reset(NumTransactedElements)
163     Цикл — for (int32 TransactedElementIndex = 0; TransactedElementIndex < NumTransactedElements; ++TransactedElementIndex)
165       Объявляет — FTypedHandleTypeId TypeId = 0;
166       Операция — Ar << TypeId
168       Объявляет — ITypedElementSelectionInterface* ElementTypeSelectionInterface = Registry->GetElementInterface<ITypedElementSelectionInterface>(TypeId);
169       Вызывает checkf(ElementTypeSelectionInterface, TEXT("Failed to find selection interface for a previously transacted element type!"))
171       Объявляет — TUniquePtr<ITypedElementTransactedElement> TransactedElement = ElementTypeSelectionInterface->CreateTransactedElement(TypeId);
172       Вызывает checkf(TransactedElement, TEXT("Failed to allocate a transacted element for a previously transacted element type!"))
174       Вызывает TransactedElement->Serialize(Ar)
175       Вызывает SelectionState.TransactedElements.Emplace(MoveTemp(TransactedElement))
178     Если (ElementList && !bIsUndoRedo)
180       Вызывает RestoreSelectionState(SelectionState)
```

<a id="sym-1583899"></a>

## UTypedElementSelectionSet::IsElementSelected

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 185 · function

```
bool UTypedElementSelectionSet::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementIsSelectedOptions InSelectionOptions) const
```

AST · строки 185–189

```
187 Объявляет — FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(InElementHandle);
188 Возвращает SelectionSetElement && SelectionSetElement.IsElementSelected(InSelectionOptions)
```

<a id="sym-1583900"></a>

## UTypedElementSelectionSet::CanSelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 191 · function

```
bool UTypedElementSelectionSet::CanSelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

AST · строки 191–195

```
193 Объявляет — FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(InElementHandle);
194 Возвращает SelectionSetElement && SelectionSetElement.CanSelectElement(InSelectionOptions)
```

<a id="sym-1583901"></a>

## UTypedElementSelectionSet::CanDeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 197 · function

```
bool UTypedElementSelectionSet::CanDeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

AST · строки 197–201

```
199 Объявляет — FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(InElementHandle);
200 Возвращает SelectionSetElement && SelectionSetElement.CanDeselectElement(InSelectionOptions)
```

<a id="sym-1583902"></a>

## UTypedElementSelectionSet::SelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 203 · function

```
bool UTypedElementSelectionSet::SelectElement(const FTypedElementHandle & InElementHandle,FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 203–237

```
205 Если (InSelectionOptions.GetNameForTEDSIntegration().IsNone())
207   Вызывает InSelectionOptions.SetNameForTEDSIntegration(ListNameForTedsIntegration)
210 Объявляет — bool bSelectionChanged = false;
212 Если (FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(InElementHandle))
214   Если (SelectionSetElement.CanSelectElement(InSelectionOptions))
216     Обновляет bSelectionChanged операцией |= с SelectionSetElement.SelectElement(InSelectionOptions)
220 Если (InSelectionOptions.GetChildElementInclusionMethod() != ETypedElementChildInclusionMethod::None)
222   Если (TTypedElement<ITypedElementHierarchyInterface> ElementHierarchyHandle = ElementList->GetElement<ITypedElementHierarchyInterface>(InElementHandle))
224     Объявляет — const FTypedElementSelectionOptions ChildSelectionOptions = FTypedElementSelectionOptions(InSelectionOptions) .SetChildElementInclusionMethod(InSelectionOptions.GetChildElementInclusionMethod() == ETypedElementChildInclusionMethod::Immediate ? ETypedElementChildInclusionMethod::None : InSelectionOptions.GetChildElementInclusionMethod());
227     Объявляет — TArray<FTypedElementHandle> ChildElementHandles;
228     Вызывает ElementHierarchyHandle.GetChildElements(ChildElementHandles, /*bAllowCreate*/true)
229     Перебор — for (const FTypedElementHandle& ChildElementHandle : ChildElementHandles)
231       Обновляет bSelectionChanged операцией |= с SelectElement(ChildElementHandle, ChildSelectionOptions)
236 Возвращает bSelectionChanged
```

<a id="sym-1583903"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 239 · function

```
bool UTypedElementSelectionSet::SelectElements(const TArray<FTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 239–242

```
241 Возвращает SelectElements(MakeArrayView(InElementHandles), InSelectionOptions)
```

<a id="sym-1583904"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 244 · function

```
bool UTypedElementSelectionSet::SelectElements(TArrayView<const FTypedElementHandle> InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 244–257

```
246 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
248 Объявляет — bool bSelectionChanged = false;
249 Вызывает ElementList->Reserve(ElementList->Num() + InElementHandles.Num())
251 Перебор — for (const FTypedElementHandle& ElementHandle : InElementHandles)
253   Обновляет bSelectionChanged операцией |= с SelectElement(ElementHandle, InSelectionOptions)
256 Возвращает bSelectionChanged
```

<a id="sym-1583905"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 259 · function

```
bool UTypedElementSelectionSet::SelectElements(FTypedElementListConstRef InElementList,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 259–273

```
261 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
263 Объявляет — bool bSelectionChanged = false;
264 Вызывает ElementList->Reserve(ElementList->Num() + InElementList->Num())
266 Вызывает InElementList->ForEachElementHandle([this, &bSelectionChanged, &InSelectionOptions](const FTypedElementHandle& ElementHandle) { bSelectionChanged |= SelectElement(ElementHandle, InSelectionOptions); return true; })
272 Возвращает bSelectionChanged
```

<a id="sym-1583906"></a>

## UTypedElementSelectionSet::SelectElements::__anon94cd2aa10302

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 267 · function

```
UTypedElementSelectionSet::SelectElements::__anon94cd2aa10302(const FTypedElementHandle& ElementHandle)
```

Лямбда AST · строки 267–270

```
266 Захват лямбды — [this, &bSelectionChanged, &InSelectionOptions]
268 Обновляет bSelectionChanged операцией |= с SelectElement(ElementHandle, InSelectionOptions)
269 Возвращает true
```

<a id="sym-1583907"></a>

## UTypedElementSelectionSet::DeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 275 · function

```
bool UTypedElementSelectionSet::DeselectElement(const FTypedElementHandle & InElementHandle,FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 275–309

```
277 Если (InSelectionOptions.GetNameForTEDSIntegration().IsNone())
279   Вызывает InSelectionOptions.SetNameForTEDSIntegration(ListNameForTedsIntegration)
282 Объявляет — bool bSelectionChanged = false;
284 Если (FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(InElementHandle))
286   Если (SelectionSetElement.CanDeselectElement(InSelectionOptions))
288     Обновляет bSelectionChanged операцией |= с SelectionSetElement.DeselectElement(InSelectionOptions)
292 Если (InSelectionOptions.GetChildElementInclusionMethod() != ETypedElementChildInclusionMethod::None)
294   Если (TTypedElement<ITypedElementHierarchyInterface> ElementHierarchyHandle = ElementList->GetElement<ITypedElementHierarchyInterface>(InElementHandle))
296     Объявляет — const FTypedElementSelectionOptions ChildSelectionOptions = FTypedElementSelectionOptions(InSelectionOptions) .SetChildElementInclusionMethod(InSelectionOptions.GetChildElementInclusionMethod() == ETypedElementChildInclusionMethod::Immediate ? ETypedElementChildInclusionMethod::None : InSelectionOptions.GetChildElementInclusionMethod());
299     Объявляет — TArray<FTypedElementHandle> ChildElementHandles;
300     Вызывает ElementHierarchyHandle.GetChildElements(ChildElementHandles, /*bAllowCreate*/false)
301     Перебор — for (const FTypedElementHandle& ChildElementHandle : ChildElementHandles)
303       Обновляет bSelectionChanged операцией |= с DeselectElement(ChildElementHandle, ChildSelectionOptions)
308 Возвращает bSelectionChanged
```

<a id="sym-1583908"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 311 · function

```
bool UTypedElementSelectionSet::DeselectElements(const TArray<FTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 311–314

```
313 Возвращает DeselectElements(MakeArrayView(InElementHandles), InSelectionOptions)
```

<a id="sym-1583909"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 316 · function

```
bool UTypedElementSelectionSet::DeselectElements(TArrayView<const FTypedElementHandle> InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 316–328

```
318 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
320 Объявляет — bool bSelectionChanged = false;
322 Перебор — for (const FTypedElementHandle& ElementHandle : InElementHandles)
324   Обновляет bSelectionChanged операцией |= с DeselectElement(ElementHandle, InSelectionOptions)
327 Возвращает bSelectionChanged
```

<a id="sym-1583910"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 330 · function

```
bool UTypedElementSelectionSet::DeselectElements(FTypedElementListConstRef InElementList,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 330–343

```
332 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
334 Объявляет — bool bSelectionChanged = false;
336 Вызывает InElementList->ForEachElementHandle([this, &bSelectionChanged, &InSelectionOptions](const FTypedElementHandle& ElementHandle) { bSelectionChanged |= DeselectElement(ElementHandle, InSelectionOptions); return true; })
342 Возвращает bSelectionChanged
```

<a id="sym-1583911"></a>

## UTypedElementSelectionSet::DeselectElements::__anon94cd2aa10402

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 337 · function

```
UTypedElementSelectionSet::DeselectElements::__anon94cd2aa10402(const FTypedElementHandle& ElementHandle)
```

Лямбда AST · строки 337–340

```
336 Захват лямбды — [this, &bSelectionChanged, &InSelectionOptions]
338 Обновляет bSelectionChanged операцией |= с DeselectElement(ElementHandle, InSelectionOptions)
339 Возвращает true
```

<a id="sym-1583912"></a>

## UTypedElementSelectionSet::ClearSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 345 · function

```
bool UTypedElementSelectionSet::ClearSelection(const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 345–376

```
347 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
349 Объявляет — bool bSelectionChanged = false;
354 Объявляет — TArray<FTypedElementHandle, TInlineAllocator<8>> ElementsCopy;
355 Вызывает ElementList->GetElementHandles(ElementsCopy)
356 Объявляет — FTypedElementSelectionOptions CopySelectionOptions(InSelectionOptions);
359 Вызывает CopySelectionOptions.SetAllowSubRootSelection(true)
360 Перебор — for (const FTypedElementHandle& ElementHandle : ElementsCopy)
362   Обновляет bSelectionChanged операцией |= с DeselectElement(ElementHandle, CopySelectionOptions)
369 Если (ElementList->Num() > 0)
371   Записывает в bSelectionChanged значение true
372   Вызывает ElementList->Reset()
375 Возвращает bSelectionChanged
```

<a id="sym-1583913"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 378 · function

```
bool UTypedElementSelectionSet::SetSelection(const TArray<FTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 378–381

```
380 Возвращает SetSelection(MakeArrayView(InElementHandles), InSelectionOptions)
```

<a id="sym-1583914"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 383 · function

```
bool UTypedElementSelectionSet::SetSelection(TArrayView<const FTypedElementHandle> InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 383–393

```
385 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
387 Объявляет — bool bSelectionChanged = false;
389 Обновляет bSelectionChanged операцией |= с ClearSelection(InSelectionOptions)
390 Обновляет bSelectionChanged операцией |= с SelectElements(InElementHandles, InSelectionOptions)
392 Возвращает bSelectionChanged
```

<a id="sym-1583915"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 395 · function

```
bool UTypedElementSelectionSet::SetSelection(FTypedElementListConstRef InElementList,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 395–405

```
397 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementList, InSelectionOptions.AllowLegacyNotifications());
399 Объявляет — bool bSelectionChanged = false;
401 Обновляет bSelectionChanged операцией |= с ClearSelection(InSelectionOptions)
402 Обновляет bSelectionChanged операцией |= с SelectElements(InElementList, InSelectionOptions)
404 Возвращает bSelectionChanged
```

<a id="sym-1583916"></a>

## UTypedElementSelectionSet::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 407 · function

```
bool UTypedElementSelectionSet::AllowSelectionModifiers(const FTypedElementHandle & InElementHandle) const
```

AST · строки 407–411

```
409 Объявляет — FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(InElementHandle);
410 Возвращает SelectionSetElement && SelectionSetElement.AllowSelectionModifiers()
```

<a id="sym-1583917"></a>

## UTypedElementSelectionSet::SetNameForTedsIntegration

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 413 · function

```
void UTypedElementSelectionSet::SetNameForTedsIntegration(FName InNameForIntegration)
```

Выполняет присваивание ListNameForTedsIntegration из InNameForIntegration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в ListNameForTedsIntegration значение InNameForIntegration
```

<a id="sym-1583918"></a>

## UTypedElementSelectionSet::GetNameForTedsIntegration

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 418 · function

```
FName UTypedElementSelectionSet::GetNameForTedsIntegration() const
```

AST · строки 418–421

```
420 Возвращает ListNameForTedsIntegration
```

<a id="sym-1583919"></a>

## UTypedElementSelectionSet::GetSelectionElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 423 · function

```
FTypedElementHandle UTypedElementSelectionSet::GetSelectionElement(const FTypedElementHandle & InElementHandle,const ETypedElementSelectionMethod InSelectionMethod) const
```

AST · строки 423–439

```
425 Объявляет — FTypedElementHandle HandleToUse = InElementHandle;
429 Если (TypedElementSelectionSetLocals::bResolveElementGetSelectionElementFirst)
431   Если (const TTypedElement<ITypedElementSelectionInterface> ElementSelectionInterface = GetElementList()->GetElement<ITypedElementSelectionInterface>(InElementHandle))
433     Записывает в HandleToUse значение ElementSelectionInterface.GetSelectionElement(GetElementList(), InSelectionMethod)
437 Объявляет — FTypedElementSelectionSetElement SelectionSetElement = ResolveSelectionSetElement(HandleToUse);
438 Возвращает SelectionSetElement ? SelectionSetElement.GetSelectionElement(InSelectionMethod) : FTypedElementHandle()
```

<a id="sym-1583920"></a>

## UTypedElementSelectionSet::GetNormalizedSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 441 · function

```
FTypedElementListRef UTypedElementSelectionSet::GetNormalizedSelection(const FTypedElementSelectionNormalizationOptions InNormalizationOptions) const
```

AST · строки 441–444

```
443 Возвращает GetNormalizedElementList(ElementList.ToSharedRef(), InNormalizationOptions)
```

<a id="sym-1583921"></a>

## UTypedElementSelectionSet::GetNormalizedSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 446 · function

```
void UTypedElementSelectionSet::GetNormalizedSelection(const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements) const
```

AST · строки 446–449

```
448 Вызывает GetNormalizedElementList(ElementList.ToSharedRef(), InNormalizationOptions, OutNormalizedElements)
```

<a id="sym-1583922"></a>

## UTypedElementSelectionSet::GetNormalizedElementList

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 451 · function

```
FTypedElementListRef UTypedElementSelectionSet::GetNormalizedElementList(FTypedElementListConstRef InElementList,const FTypedElementSelectionNormalizationOptions InNormalizationOptions) const
```

AST · строки 451–457

```
453 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
454 Объявляет — FTypedElementListRef NormalizedElementList(Registry->CreateElementList());
455 Вызывает GetNormalizedElementList(InElementList, InNormalizationOptions, NormalizedElementList)
456 Возвращает NormalizedElementList
```

<a id="sym-1583923"></a>

## UTypedElementSelectionSet::GetNormalizedElementList

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 459 · function

```
void UTypedElementSelectionSet::GetNormalizedElementList(FTypedElementListConstRef InElementList,const FTypedElementSelectionNormalizationOptions & InNormalizationOptions,FTypedElementListRef OutNormalizedElements) const
```

AST · строки 459–470

```
461 Вызывает OutNormalizedElements->Reset()
462 Вызывает InElementList->ForEachElement<ITypedElementSelectionInterface>([this, InElementList, &InNormalizationOptions, OutNormalizedElements](const TTypedElement<ITypedElementSelectionInterface>& InElementSelectionHandle) { // Note: FTypedElementSelectionSetElement needs a non-const FTypedElementList, but we won't call anything that will modify it... FTypedElementSelectionSetElement SelectionSetElement(InElementSelectionHandle, ConstCastSharedRef<FTypedElementList>(InElementList), GetInterfaceCustomizationByTypeId(InElementSelectionHandle.GetId().GetTypeId())); check(SelectionSetElement.IsSet()); SelectionSetElement.GetNormalizedElements(InNormalizationOptions, OutNormalizedElements); return true; })
```

<a id="sym-1583924"></a>

## UTypedElementSelectionSet::GetNormalizedElementList::__anon94cd2aa10502

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 463 · function

```
UTypedElementSelectionSet::GetNormalizedElementList::__anon94cd2aa10502(const TTypedElement<ITypedElementSelectionInterface>& InElementSelectionHandle)
```

Лямбда AST · строки 463–469

```
462 Захват лямбды — [this, InElementList, &InNormalizationOptions, OutNormalizedElements]
465 Объявляет — FTypedElementSelectionSetElement SelectionSetElement(InElementSelectionHandle, ConstCastSharedRef<FTypedElementList>(InElementList), GetInterfaceCustomizationByTypeId(InElementSelectionHandle.GetId().GetTypeId()));
466 Вызывает check(SelectionSetElement.IsSet())
467 Вызывает SelectionSetElement.GetNormalizedElements(InNormalizationOptions, OutNormalizedElements)
468 Возвращает true
```

<a id="sym-1583925"></a>

## UTypedElementSelectionSet::GetCurrentSelectionState

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 472 · function

```
FTypedElementSelectionSetState UTypedElementSelectionSet::GetCurrentSelectionState() const
```

AST · строки 472–489

```
474 Объявляет — FTypedElementSelectionSetState CurrentState;
476 Записывает в CurrentState.CreatedFromSelectionSet значение this
478 Вызывает CurrentState.TransactedElements.Reserve(ElementList->Num())
479 Вызывает ElementList->ForEachElement<ITypedElementSelectionInterface>([&CurrentState](const TTypedElement<ITypedElementSelectionInterface>& InSelectionElement) { if (TUniquePtr<ITypedElementTransactedElement> TransactedElement = InSelectionElement.CreateTransactedElement()) { CurrentState.TransactedElements.Emplace(MoveTemp(TransactedElement)); } return true; })
488 Возвращает CurrentState
```

<a id="sym-1583926"></a>

## UTypedElementSelectionSet::GetCurrentSelectionState::__anon94cd2aa10602

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 480 · function

```
UTypedElementSelectionSet::GetCurrentSelectionState::__anon94cd2aa10602(const TTypedElement<ITypedElementSelectionInterface>& InSelectionElement)
```

Лямбда AST · строки 480–486

```
479 Захват лямбды — [&CurrentState]
481 Если (TUniquePtr<ITypedElementTransactedElement> TransactedElement = InSelectionElement.CreateTransactedElement())
483   Вызывает CurrentState.TransactedElements.Emplace(MoveTemp(TransactedElement))
485 Возвращает true
```

<a id="sym-1583927"></a>

## UTypedElementSelectionSet::RestoreSelectionState

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 491 · function

```
void UTypedElementSelectionSet::RestoreSelectionState(const FTypedElementSelectionSetState & InSelectionState)
```

AST · строки 491–521

```
493 Если (InSelectionState.CreatedFromSelectionSet == this)
495   Объявляет — TArray<FTypedElementHandle, TInlineAllocator<256>> SelectedElements;
496   Вызывает SelectedElements.Reserve(InSelectionState.TransactedElements.Num())
498   Перебор — for (const TUniquePtr<ITypedElementTransactedElement>& TransactedElement : InSelectionState.TransactedElements)
500     Если (FTypedElementHandle SelectedElement = TransactedElement->GetElement())
502       Вызывает SelectedElements.Add(MoveTemp(SelectedElement))
507   Объявляет — TGuardValue<bool> GuardIsRestoringState(bIsRestoringState, true);
509   Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetAllowLegacyNotifications(false) .SetWarnIfLocked(false) .SetNameForTEDSIntegration(ListNameForTedsIntegration);
518   Вызывает SetSelection(SelectedElements, SelectionOptions)
```

<a id="sym-1583928"></a>

## UTypedElementSelectionSet::ResolveSelectionSetElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 523 · function

```
FTypedElementSelectionSetElement UTypedElementSelectionSet::ResolveSelectionSetElement(const FTypedElementHandle & InElementHandle) const
```

AST · строки 523–528

```
525 Возвращает InElementHandle ? FTypedElementSelectionSetElement(ElementList->GetElement<ITypedElementSelectionInterface>(InElementHandle), ElementList, GetInterfaceCustomizationByTypeId(InElementHandle.GetId().GetTypeId())) : FTypedElementSelectionSetElement()
```

<a id="sym-1583929"></a>

## UTypedElementSelectionSet::OnElementReplaced

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 530 · function

```
void UTypedElementSelectionSet::OnElementReplaced(TArrayView<const TTuple<FTypedElementHandle,FTypedElementHandle>> InReplacedElements)
```

AST · строки 530–568

```
532 Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetAllowLegacyNotifications(false) .SetWarnIfLocked(false);
540 Объявляет — FTypedElementList::FScopedClearNewPendingChange ScopedClearChanges = GetScopedClearNewPendingChange();
541 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySync(*ElementList, SelectionOptions.AllowLegacyNotifications());
543 Перебор — for (const TTuple<FTypedElementHandle, FTypedElementHandle>& ReplacedElement : InReplacedElements)
545   Если (ElementList->Num() == 0)
547     Выходит из ближайшего цикла или switch — break;
550   Объявляет — bool bDeselectedElement = false;
552   Объявляет — FTypedElementSelectionSetElement SelectionSetElementToRemove = ResolveSelectionSetElement(ReplacedElement.Key);
553   Если (SelectionSetElementToRemove && SelectionSetElementToRemove.CanDeselectElement(SelectionOptions))
555     Записывает в bDeselectedElement значение SelectionSetElementToRemove.DeselectElement(SelectionOptions)
557   Иначе
559     Записывает в bDeselectedElement значение ElementList->Remove(ReplacedElement.Key)
563   Если (bDeselectedElement && ReplacedElement.Value)
565     Вызывает SelectElement(ReplacedElement.Value, SelectionOptions)
```

<a id="sym-1583930"></a>

## UTypedElementSelectionSet::OnElementUpdated

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 570 · function

```
void UTypedElementSelectionSet::OnElementUpdated(TArrayView<const FTypedElementHandle> InUpdatedElements)
```

AST · строки 570–607

```
572 Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetAllowLegacyNotifications(false) .SetWarnIfLocked(false);
578 Если (ElementList->Num() == 0)
580   Завершает вызов без значения
585 Объявляет — FTypedElementList::FScopedClearNewPendingChange ScopedClearChanges = GetScopedClearNewPendingChange();
586 Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySync(*ElementList, SelectionOptions.AllowLegacyNotifications());
588 Перебор — for (const FTypedElementHandle& UpdatedElement : InUpdatedElements)
590   Объявляет — FTypedElementSelectionSetElement SelectionSetElementToUpdate = ResolveSelectionSetElement(UpdatedElement);
592   Объявляет — bool bDeselectedElement = false;
593   Если (SelectionSetElementToUpdate && SelectionSetElementToUpdate.CanDeselectElement(SelectionOptions))
595     Записывает в bDeselectedElement значение SelectionSetElementToUpdate.DeselectElement(SelectionOptions)
597   Иначе
599     Записывает в bDeselectedElement значение ElementList->Remove(UpdatedElement)
602   Если (bDeselectedElement && SelectionSetElementToUpdate.CanSelectElement(SelectionOptions))
604     Вызывает SelectionSetElementToUpdate.SelectElement(SelectionOptions)
```

<a id="sym-1583931"></a>

## UTypedElementSelectionSet::OnElementListPreChange

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 609 · function

```
void UTypedElementSelectionSet::OnElementListPreChange(const FTypedElementList & InElementList)
```

AST · строки 609–620

```
611 Вызывает check(&InElementList == ElementList.Get())
612 Вызывает OnPreChangeDelegate.Broadcast(this)
613 Вызывает OnPreSelectionChange.Broadcast(this)
615 Если (!bIsRestoringState)
618   Вызывает Modify()
```

<a id="sym-1583932"></a>

## UTypedElementSelectionSet::OnElementListChanged

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 622 · function

```
void UTypedElementSelectionSet::OnElementListChanged(const FTypedElementList & InElementList)
```

AST · строки 622–627

```
624 Вызывает check(&InElementList == ElementList.Get())
625 Вызывает OnChangedDelegate.Broadcast(this)
626 Вызывает OnSelectionChange.Broadcast(this)
```

<a id="sym-1583933"></a>

## UTypedElementSelectionSet::IsElementSelected

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 629 · function

```
bool UTypedElementSelectionSet::IsElementSelected(const FScriptTypedElementHandle & InElementHandle,const FTypedElementIsSelectedOptions InSelectionOptions) const
```

AST · строки 629–639

```
631 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
632 Если (!NativeHandle)
634   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
635   Возвращает false
638 Возвращает IsElementSelected(NativeHandle, InSelectionOptions)
```

<a id="sym-1583934"></a>

## UTypedElementSelectionSet::CanSelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 641 · function

```
bool UTypedElementSelectionSet::CanSelectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

AST · строки 641–651

```
643 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
644 Если (!NativeHandle)
646   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
647   Возвращает false
650 Возвращает CanSelectElement(NativeHandle, InSelectionOptions)
```

<a id="sym-1583935"></a>

## UTypedElementSelectionSet::CanDeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 653 · function

```
bool UTypedElementSelectionSet::CanDeselectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions) const
```

AST · строки 653–663

```
655 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
656 Если (!NativeHandle)
658   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
659   Возвращает false
662 Возвращает CanDeselectElement(NativeHandle, InSelectionOptions)
```

<a id="sym-1583936"></a>

## UTypedElementSelectionSet::SelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 665 · function

```
bool UTypedElementSelectionSet::SelectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 665–675

```
667 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
668 Если (!NativeHandle)
670   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
671   Возвращает false
674 Возвращает SelectElement(NativeHandle, InSelectionOptions)
```

<a id="sym-1583937"></a>

## UTypedElementSelectionSet::SelectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 677 · function

```
bool UTypedElementSelectionSet::SelectElements(const TArray<FScriptTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 677–681

```
679 Объявляет — TArray<FTypedElementHandle> NativeHandles = TypedElementUtil::ConvertToNativeElementArray(InElementHandles);
680 Возвращает SelectElements(NativeHandles, InSelectionOptions)
```

<a id="sym-1583938"></a>

## UTypedElementSelectionSet::DeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 684 · function

```
bool UTypedElementSelectionSet::DeselectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 684–694

```
686 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
687 Если (!NativeHandle)
689   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
690   Возвращает false
693 Возвращает DeselectElement(NativeHandle, InSelectionOptions)
```

<a id="sym-1583939"></a>

## UTypedElementSelectionSet::DeselectElements

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 696 · function

```
bool UTypedElementSelectionSet::DeselectElements(const TArray<FScriptTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 696–700

```
698 Объявляет — TArray<FTypedElementHandle> NativeHandles = TypedElementUtil::ConvertToNativeElementArray(InElementHandles);
699 Возвращает DeselectElements(NativeHandles, InSelectionOptions)
```

<a id="sym-1583940"></a>

## UTypedElementSelectionSet::SetSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 702 · function

```
bool UTypedElementSelectionSet::SetSelection(const TArray<FScriptTypedElementHandle> & InElementHandles,const FTypedElementSelectionOptions InSelectionOptions)
```

AST · строки 702–706

```
704 Объявляет — TArray<FTypedElementHandle> NativeHandles = TypedElementUtil::ConvertToNativeElementArray(InElementHandles);
705 Возвращает SetSelection(NativeHandles, InSelectionOptions)
```

<a id="sym-1583941"></a>

## UTypedElementSelectionSet::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 708 · function

```
bool UTypedElementSelectionSet::AllowSelectionModifiers(const FScriptTypedElementHandle & InElementHandle) const
```

AST · строки 708–718

```
710 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
711 Если (!NativeHandle)
713   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
714   Возвращает false
717 Возвращает AllowSelectionModifiers(NativeHandle)
```

<a id="sym-1583942"></a>

## UTypedElementSelectionSet::GetSelectionElement

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 721 · function

```
FScriptTypedElementHandle UTypedElementSelectionSet::GetSelectionElement(const FScriptTypedElementHandle & InElementHandle,const ETypedElementSelectionMethod InSelectionMethod) const
```

AST · строки 721–731

```
723 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
724 Если (!NativeHandle)
726   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
727   Возвращает FScriptTypedElementHandle()
730 Возвращает ElementList->GetRegistry()->CreateScriptHandle(GetSelectionElement(NativeHandle, InSelectionMethod).GetId())
```

<a id="sym-1583943"></a>

## UTypedElementSelectionSet::K2_GetSelectedElementHandles

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSet.cpp, строка 733 · function

```
TArray<FScriptTypedElementHandle> UTypedElementSelectionSet::K2_GetSelectedElementHandles(const TSubclassOf<UInterface> InBaseInterfaceType) const
```

AST · строки 733–737

```
735 Объявляет — TArray<FTypedElementHandle> NativeHandles = GetSelectedElementHandles(InBaseInterfaceType);
736 Возвращает TypedElementUtil::ConvertToScriptElementArray(NativeHandles, ElementList->GetRegistry())
```

<a id="sym-1583944"></a>

## UE::TypedElementFramework::Private::CheckForInvalidSelectionSet

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSetLibrary.h, строка 16 · function

```
bool UE::TypedElementFramework::Private::CheckForInvalidSelectionSet(UTypedElementSelectionSet * SelectionSet)
```

AST · строки 16–24

```
18 Если (!SelectionSet)
20   Вызывает FFrame::KismetExecutionMessage(TEXT("SelectionSet is null."), ELogVerbosity::Error)
23 Возвращает true
```

<a id="sym-1583945"></a>

## UTypedElementSelectionSetLibrary::SelectElementsFromList

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSetLibrary.h, строка 43 · function

```
bool UTypedElementSelectionSetLibrary::SelectElementsFromList(UTypedElementSelectionSet * SelectionSet,const FScriptTypedElementListProxy ElementList,const FTypedElementSelectionOptions SelectionOptions)
```

AST · строки 43–58

```
45 Если (!UE::TypedElementFramework::Private::CheckForInvalidSelectionSet(SelectionSet))
47   Возвращает false
50 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
51 Если (!NativeList)
53   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
54   Возвращает false
57 Возвращает SelectionSet->SelectElements(NativeList.ToSharedRef(), SelectionOptions)
```

<a id="sym-1583946"></a>

## UTypedElementSelectionSetLibrary::DeselectElementsFromList

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSetLibrary.h, строка 65 · function

```
bool UTypedElementSelectionSetLibrary::DeselectElementsFromList(UTypedElementSelectionSet * SelectionSet,const FScriptTypedElementListProxy ElementList,const FTypedElementSelectionOptions SelectionOptions)
```

AST · строки 65–80

```
67 Если (!UE::TypedElementFramework::Private::CheckForInvalidSelectionSet(SelectionSet))
69   Возвращает false
72 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
73 Если (!NativeList)
75   Вызывает FFrame::KismetExecutionMessage(TEXT("ElementList is in a invalid state."), ELogVerbosity::Error)
76   Возвращает false
79 Возвращает SelectionSet->DeselectElements(NativeList.ToSharedRef(), SelectionOptions)
```

<a id="sym-1583947"></a>

## UTypedElementSelectionSetLibrary::SetSelectionFromList

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSetLibrary.h, строка 88 · function

```
bool UTypedElementSelectionSetLibrary::SetSelectionFromList(UTypedElementSelectionSet * SelectionSet,const FScriptTypedElementListProxy ElementList,const FTypedElementSelectionOptions SelectionOptions)
```

AST · строки 88–99

```
90 Если (!UE::TypedElementFramework::Private::CheckForInvalidSelectionSet(SelectionSet))
92   Возвращает false
95 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
96 Возвращает NativeList ? SelectionSet->SetSelection(NativeList.ToSharedRef(), SelectionOptions) : SelectionSet->ClearSelection(SelectionOptions)
```

<a id="sym-1583948"></a>

## UTypedElementSelectionSetLibrary::GetNormalizedSelection

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSetLibrary.h, строка 106 · function

```
FScriptTypedElementListProxy UTypedElementSelectionSetLibrary::GetNormalizedSelection(UTypedElementSelectionSet * SelectionSet,const FTypedElementSelectionNormalizationOptions NormalizationOptions)
```

AST · строки 106–115

```
108 Если (!UE::TypedElementFramework::Private::CheckForInvalidSelectionSet(SelectionSet))
110   Возвращает FScriptTypedElementListProxy()
113 Объявляет — FScriptTypedElementListPtr NormalizedSelection = UE::TypedElementFramework::ConvertToScriptTypedElementList(SelectionSet->GetNormalizedSelection(NormalizationOptions));
114 Возвращает NormalizedSelection ? NormalizedSelection.ToSharedRef() : FScriptTypedElementListProxy()
```

<a id="sym-1583949"></a>

## UTypedElementSelectionSetLibrary::GetNormalizedElementList

Source/Runtime/TypedElementRuntime/Private/Elements/Framework/TypedElementSelectionSetLibrary.h, строка 122 · function

```
FScriptTypedElementListProxy UTypedElementSelectionSetLibrary::GetNormalizedElementList(UTypedElementSelectionSet * SelectionSet,const FScriptTypedElementListProxy ElementList,const FTypedElementSelectionNormalizationOptions NormalizationOptions)
```

AST · строки 122–131

```
124 Если (!UE::TypedElementFramework::Private::CheckForInvalidSelectionSet(SelectionSet))
126   Возвращает FScriptTypedElementListProxy()
129 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(ElementList.GetElementList());
130 Возвращает NativeList ? UE::TypedElementFramework::ConvertToScriptTypedElementList(SelectionSet->GetNormalizedElementList(NativeList.ToSharedRef(), NormalizationOptions)).ToSharedRef() : FScriptTypedElementListProxy()
```

<a id="sym-1583950"></a>

## ITypedElementAssetDataInterface::GetAllReferencedAssetDatas

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementAssetDataInterface.cpp, строка 9 · function

```
TArray<FAssetData> ITypedElementAssetDataInterface::GetAllReferencedAssetDatas(const FTypedElementHandle & InElementHandle,const FTypedElementAssetDataReferencedOptions & InOptions)
```

AST · строки 9–20

```
11 Объявляет — TArray<FAssetData> AssetDatas;
13 Объявляет — FAssetData ElementAssetData = GetAssetData(InElementHandle);
14 Если (ElementAssetData.IsValid())
16   Вызывает AssetDatas.Emplace(ElementAssetData)
19 Возвращает AssetDatas
```

<a id="sym-1583951"></a>

## ITypedElementAssetDataInterface::GetAssetData

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementAssetDataInterface.cpp, строка 22 · function

```
FAssetData ITypedElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

Возвращает результат FAssetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FAssetData()
```

<a id="sym-1583952"></a>

## ITypedElementAssetDataInterface::GetAllReferencedAssetDatas

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementAssetDataInterface.cpp, строка 27 · function

```
TArray<FAssetData> ITypedElementAssetDataInterface::GetAllReferencedAssetDatas(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 27–37

```
29 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
30 Если (!NativeHandle)
32   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
33   Возвращает {}
36 Возвращает GetAllReferencedAssetDatas(NativeHandle)
```

<a id="sym-1583953"></a>

## ITypedElementAssetDataInterface::GetAssetData

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementAssetDataInterface.cpp, строка 39 · function

```
FAssetData ITypedElementAssetDataInterface::GetAssetData(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 39–49

```
41 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
42 Если (!NativeHandle)
44   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
45   Возвращает FAssetData()
48 Возвращает GetAssetData(NativeHandle)
```

<a id="sym-1583954"></a>

## ITypedElementHierarchyInterface::GetParentElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementHierarchyInterface.cpp, строка 12 · function

```
FScriptTypedElementHandle ITypedElementHierarchyInterface::GetParentElement(const FScriptTypedElementHandle & InElementHandle,const bool bAllowCreate)
```

AST · строки 12–22

```
14 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
15 Если (!NativeHandle)
17   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
18   Возвращает FScriptTypedElementHandle()
21 Возвращает GetRegistry().CreateScriptHandle(GetParentElement(NativeHandle, bAllowCreate).GetId())
```

<a id="sym-1583955"></a>

## ITypedElementHierarchyInterface::GetChildElements

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementHierarchyInterface.cpp, строка 24 · function

```
void ITypedElementHierarchyInterface::GetChildElements(const FScriptTypedElementHandle & InElementHandle,TArray<FScriptTypedElementHandle> & OutElementHandles,const bool bAllowCreate)
```

AST · строки 24–37

```
26 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
27 Если (!NativeHandle)
29   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
30   Завершает вызов без значения
33 Объявляет — TArray<FTypedElementHandle> NativeChildHandles;
34 Вызывает GetChildElements(NativeHandle, NativeChildHandles, bAllowCreate)
36 Записывает в OutElementHandles значение TypedElementUtil::ConvertToScriptElementArray(NativeChildHandles, &GetRegistry())
```

<a id="sym-1583956"></a>

## ITypedElementHierarchyInterface::GetRegistry

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementHierarchyInterface.cpp, строка 39 · function

```
class:UTypedElementRegistry & ITypedElementHierarchyInterface::GetRegistry() const
```

Границы Ctags · строки 39–42

```
41 Возвращает *UTypedElementRegistry::GetInstance()
```

<a id="sym-1583957"></a>

## ITypedElementObjectInterface::GetObject

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementObjectInterface.cpp, строка 11 · function

```
UObject * ITypedElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 11–14

```
13 Возвращает nullptr
```

<a id="sym-1583958"></a>

## ITypedElementObjectInterface::GetObjectClass

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementObjectInterface.cpp, строка 16 · function

```
UClass * ITypedElementObjectInterface::GetObjectClass(const FTypedElementHandle & InElementHandle)
```

AST · строки 16–20

```
18 Объявляет — UObject* HandleAsObject = GetObject(InElementHandle);
19 Возвращает HandleAsObject ? HandleAsObject->GetClass() : nullptr
```

<a id="sym-1583959"></a>

## ITypedElementObjectInterface::GetObject

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementObjectInterface.cpp, строка 22 · function

```
UObject * ITypedElementObjectInterface::GetObject(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 22–32

```
24 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
25 Если (!NativeHandle)
27   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
28   Возвращает nullptr
31 Возвращает GetObject(NativeHandle)
```

<a id="sym-1583960"></a>

## ITypedElementObjectInterface::GetObjectClass

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementObjectInterface.cpp, строка 34 · function

```
UClass * ITypedElementObjectInterface::GetObjectClass(const FScriptTypedElementHandle & InElementHandle)
```

AST · строки 34–44

```
36 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
37 Если (!NativeHandle)
39   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
40   Возвращает nullptr
43 Возвращает GetObjectClass(NativeHandle)
```

<a id="sym-1583961"></a>

## ITypedElementPrimitiveCustomDataInterface::SetCustomData

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.cpp, строка 7 · function

```
void ITypedElementPrimitiveCustomDataInterface::SetCustomData(const FScriptTypedElementHandle & InElementHandle,const TArray<float> & CustomDataFloats,bool bMarkRenderStateDirty)
```

AST · строки 7–18

```
9 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
10 Если (!NativeHandle)
12   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
13   Завершает вызов без значения
16 Вызывает SetCustomData(NativeHandle, MakeArrayView(CustomDataFloats.GetData(), CustomDataFloats.Num()), bMarkRenderStateDirty)
```

<a id="sym-1583962"></a>

## ITypedElementPrimitiveCustomDataInterface::SetCustomDataValue

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementPrimitiveCustomDataInterface.cpp, строка 20 · function

```
void ITypedElementPrimitiveCustomDataInterface::SetCustomDataValue(const FScriptTypedElementHandle & InElementHandle,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty)
```

AST · строки 20–30

```
22 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
23 Если (!NativeHandle)
25   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
26   Завершает вызов без значения
29 Вызывает SetCustomDataValue(NativeHandle, CustomDataIndex, CustomDataValue, bMarkRenderStateDirty)
```

<a id="sym-1583963"></a>

## ITypedElementSelectionInterface::IsElementSelected

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 13 · function

```
bool ITypedElementSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 13–16

```
15 Возвращает InSelectionSet && InSelectionSet->Contains(InElementHandle)
```

<a id="sym-1583964"></a>

## ITypedElementSelectionInterface::SelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 18 · function

```
bool ITypedElementSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 18–21

```
20 Возвращает InSelectionSet && InSelectionSet->Add(InElementHandle)
```

<a id="sym-1583965"></a>

## ITypedElementSelectionInterface::DeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 23 · function

```
bool ITypedElementSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 23–26

```
25 Возвращает InSelectionSet && InSelectionSet->Remove(InElementHandle)
```

<a id="sym-1583966"></a>

## ITypedElementSelectionInterface::IsElementSelected

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 28 · function

```
bool ITypedElementSelectionInterface::IsElementSelected(const FScriptTypedElementHandle & InElementHandle,const FScriptTypedElementListProxy InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 28–45

```
30 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
31 Если (!NativeHandle)
33   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
34   Возвращает false
37 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(InSelectionSet.GetElementList());
38 Если (!NativeList)
40   Вызывает FFrame::KismetExecutionMessage(TEXT("InSelectionSet is in a invalid state."), ELogVerbosity::Error)
41   Возвращает false
44 Возвращает IsElementSelected(NativeHandle, NativeList, InSelectionOptions)
```

<a id="sym-1583967"></a>

## ITypedElementSelectionInterface::CanSelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 47 · function

```
bool ITypedElementSelectionInterface::CanSelectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 47–57

```
49 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
50 Если (!NativeHandle)
52   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
53   Возвращает false
56 Возвращает CanSelectElement(NativeHandle, InSelectionOptions)
```

<a id="sym-1583968"></a>

## ITypedElementSelectionInterface::CanDeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 59 · function

```
bool ITypedElementSelectionInterface::CanDeselectElement(const FScriptTypedElementHandle & InElementHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 59–69

```
61 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
62 Если (!NativeHandle)
64   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
65   Возвращает false
68 Возвращает CanDeselectElement(NativeHandle, InSelectionOptions)
```

<a id="sym-1583969"></a>

## ITypedElementSelectionInterface::SelectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 71 · function

```
bool ITypedElementSelectionInterface::SelectElement(const FScriptTypedElementHandle & InElementHandle,FScriptTypedElementListProxy InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 71–88

```
73 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
74 Если (!NativeHandle)
76   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
77   Возвращает false
80 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(InSelectionSet.GetElementList());
81 Если (!NativeList)
83   Вызывает FFrame::KismetExecutionMessage(TEXT("InSelectionSet is in a invalid state."), ELogVerbosity::Error)
84   Возвращает false
87 Возвращает SelectElement(NativeHandle, NativeList, InSelectionOptions)
```

<a id="sym-1583970"></a>

## ITypedElementSelectionInterface::DeselectElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 90 · function

```
bool ITypedElementSelectionInterface::DeselectElement(const FScriptTypedElementHandle & InElementHandle,FScriptTypedElementListProxy InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 90–107

```
92 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
93 Если (!NativeHandle)
95   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
96   Возвращает false
99 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(InSelectionSet.GetElementList());
100 Если (!NativeList)
102   Вызывает FFrame::KismetExecutionMessage(TEXT("InSelectionSet is in a invalid state."), ELogVerbosity::Error)
103   Возвращает false
106 Возвращает DeselectElement(NativeHandle, NativeList, InSelectionOptions)
```

<a id="sym-1583971"></a>

## ITypedElementSelectionInterface::AllowSelectionModifiers

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 109 · function

```
bool ITypedElementSelectionInterface::AllowSelectionModifiers(const FScriptTypedElementHandle & InElementHandle,const FScriptTypedElementListProxy InSelectionSet)
```

AST · строки 109–126

```
111 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
112 Если (!NativeHandle)
114   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
115   Возвращает false
118 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(InSelectionSet.GetElementList());
119 Если (!NativeList)
121   Вызывает FFrame::KismetExecutionMessage(TEXT("InSelectionSet is in a invalid state."), ELogVerbosity::Error)
122   Возвращает false
125 Возвращает AllowSelectionModifiers(NativeHandle, NativeList)
```

<a id="sym-1583972"></a>

## ITypedElementSelectionInterface::GetSelectionElement

Source/Runtime/TypedElementRuntime/Private/Elements/Interfaces/TypedElementSelectionInterface.cpp, строка 128 · function

```
FScriptTypedElementHandle ITypedElementSelectionInterface::GetSelectionElement(const FScriptTypedElementHandle & InElementHandle,const FScriptTypedElementListProxy InCurrentSelection,const ETypedElementSelectionMethod InSelectionMethod)
```

AST · строки 128–145

```
130 Объявляет — FTypedElementHandle NativeHandle = InElementHandle.GetTypedElementHandle();
131 Если (!NativeHandle)
133   Вызывает FFrame::KismetExecutionMessage(TEXT("InElementHandle is not a valid handle."), ELogVerbosity::Error)
134   Возвращает {}
137 Объявляет — FTypedElementListPtr NativeList = UE::TypedElementFramework::ConvertToNativeTypedElementList(InCurrentSelection.GetElementList());
138 Если (!NativeList)
140   Вызывает FFrame::KismetExecutionMessage(TEXT("InCurrentSelection is in a invalid state."), ELogVerbosity::Error)
141   Возвращает {}
144 Возвращает NativeList->GetRegistry()->CreateScriptHandle(GetSelectionElement(NativeHandle, NativeList, InSelectionMethod).GetId())
```

<a id="sym-1583973"></a>

## FTypedElementRuntimeModule::StartupModule

Source/Runtime/TypedElementRuntime/Private/TypedElementRuntimeModule.cpp, строка 8 · function

```
void FTypedElementRuntimeModule::StartupModule()
```

AST · строки 8–11

```
10 Вызывает FModuleManager::Get().LoadModuleChecked("TypedElementFramework")
```

<a id="sym-1583974"></a>

## FTypedElementInterfaceCustomizationRegistryBase::~FTypedElementInterfaceCustomizationRegistryBase

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 19 · prototype

```
FTypedElementInterfaceCustomizationRegistryBase::~FTypedElementInterfaceCustomizationRegistryBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583975"></a>

## FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromName

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 26 · prototype

```
FTypedHandleTypeId FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromName(const FName InElementTypeName) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583873)

Комментарий исходника

```
Given an element name, attempt to get its registered type ID from the global registry.
@return The registered type ID, or 0 if the element name is not registered.
```

<a id="sym-1583976"></a>

## FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromNameChecked

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 32 · prototype

```
FTypedHandleTypeId FTypedElementInterfaceCustomizationRegistryBase::GetElementTypeIdFromNameChecked(const FName InElementTypeName) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583874)

Комментарий исходника

```
Given an element name, attempt to get its registered type ID from the global registry.
@return The registered type ID, or asserts if the element name is not registered.
```

<a id="sym-1583977"></a>

## TTypedElementInterfaceCustomizationRegistry::TTypedElementInterfaceCustomizationRegistry

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 43 · function

```
TTypedElementInterfaceCustomizationRegistry::TTypedElementInterfaceCustomizationRegistry(TDefaultArgs &&...DefaultArgs)
```

AST · строки 43–46

```
44 Инициализирует — : DefaultInterfaceCustomization(MakeUnique<DefaultCustomizationType>(Forward<TDefaultArgs>(DefaultArgs)...))
45 Пустое тело функции.
```

<a id="sym-1583978"></a>

## TTypedElementInterfaceCustomizationRegistry::~TTypedElementInterfaceCustomizationRegistry

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 48 · prototype

```
TTypedElementInterfaceCustomizationRegistry::~TTypedElementInterfaceCustomizationRegistry()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1583979"></a>

## TTypedElementInterfaceCustomizationRegistry::TTypedElementInterfaceCustomizationRegistry

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 50 · prototype

```
TTypedElementInterfaceCustomizationRegistry::TTypedElementInterfaceCustomizationRegistry(const TTypedElementInterfaceCustomizationRegistry &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1583980"></a>

## TTypedElementInterfaceCustomizationRegistry::operator =

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 51 · prototype

```
TTypedElementInterfaceCustomizationRegistry & TTypedElementInterfaceCustomizationRegistry::operator =(const TTypedElementInterfaceCustomizationRegistry &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1583981"></a>

## TTypedElementInterfaceCustomizationRegistry::TTypedElementInterfaceCustomizationRegistry

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 53 · prototype

```
TTypedElementInterfaceCustomizationRegistry::TTypedElementInterfaceCustomizationRegistry(TTypedElementInterfaceCustomizationRegistry &&)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1583982"></a>

## TTypedElementInterfaceCustomizationRegistry::operator =

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 54 · prototype

```
TTypedElementInterfaceCustomizationRegistry & TTypedElementInterfaceCustomizationRegistry::operator =(TTypedElementInterfaceCustomizationRegistry &&)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1583983"></a>

## TTypedElementInterfaceCustomizationRegistry::SetDefaultInterfaceCustomization

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 59 · function

```
void TTypedElementInterfaceCustomizationRegistry::SetDefaultInterfaceCustomization(TUniquePtr<CustomizationBaseType> && InInterfaceCustomization)
```

AST · строки 59–63

```
61 Вызывает checkf(InInterfaceCustomization, TEXT("Default interface customization cannot be null!"))
62 Записывает в DefaultInterfaceCustomization значение MoveTemp(InInterfaceCustomization)
```

<a id="sym-1583984"></a>

## TTypedElementInterfaceCustomizationRegistry::GetDefaultInterfaceCustomization

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 68 · function

```
CustomizationBaseType * TTypedElementInterfaceCustomizationRegistry::GetDefaultInterfaceCustomization() const
```

Возвращает результат DefaultInterfaceCustomization.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает DefaultInterfaceCustomization.Get()
```

<a id="sym-1583985"></a>

## TTypedElementInterfaceCustomizationRegistry::RegisterInterfaceCustomizationByTypeName

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 76 · function

```
void TTypedElementInterfaceCustomizationRegistry::RegisterInterfaceCustomizationByTypeName(const FName InElementTypeName,TUniquePtr<CustomizationBaseType> && InInterfaceCustomization)
```

AST · строки 76–79

```
78 Вызывает RegisterInterfaceCustomizationByTypeId(GetElementTypeIdFromNameChecked(InElementTypeName), MoveTemp(InInterfaceCustomization))
```

<a id="sym-1583986"></a>

## TTypedElementInterfaceCustomizationRegistry::RegisterInterfaceCustomizationByTypeId

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 84 · function

```
void TTypedElementInterfaceCustomizationRegistry::RegisterInterfaceCustomizationByTypeId(const FTypedHandleTypeId InElementTypeId,TUniquePtr<CustomizationBaseType> && InInterfaceCustomization)
```

AST · строки 84–87

```
86 Записывает в RegisteredInterfaceCustomizations[InElementTypeId - 1] значение MoveTemp(InInterfaceCustomization)
```

<a id="sym-1583987"></a>

## TTypedElementInterfaceCustomizationRegistry::UnregisterInterfaceCustomizationByTypeName

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 92 · function

```
void TTypedElementInterfaceCustomizationRegistry::UnregisterInterfaceCustomizationByTypeName(const FName InElementTypeName)
```

AST · строки 92–95

```
94 Вызывает UnregisterInterfaceCustomizationByTypeId(GetElementTypeIdFromNameChecked(InElementTypeName))
```

<a id="sym-1583988"></a>

## TTypedElementInterfaceCustomizationRegistry::UnregisterInterfaceCustomizationByTypeId

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 100 · function

```
void TTypedElementInterfaceCustomizationRegistry::UnregisterInterfaceCustomizationByTypeId(const FTypedHandleTypeId InElementTypeId)
```

AST · строки 100–103

```
102 Вызывает RegisteredInterfaceCustomizations[InElementTypeId - 1].Reset()
```

<a id="sym-1583989"></a>

## TTypedElementInterfaceCustomizationRegistry::GetInterfaceCustomizationByTypeName

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 109 · function

```
CustomizationBaseType * TTypedElementInterfaceCustomizationRegistry::GetInterfaceCustomizationByTypeName(const FName InElementTypeName,const bool bAllowFallback=true) const
```

AST · строки 109–112

```
111 Возвращает GetInterfaceCustomizationByTypeId(GetElementTypeIdFromNameChecked(InElementTypeName), bAllowFallback)
```

<a id="sym-1583990"></a>

## TTypedElementInterfaceCustomizationRegistry::GetInterfaceCustomizationByTypeId

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementInterfaceCustomization.h, строка 118 · function

```
CustomizationBaseType * TTypedElementInterfaceCustomizationRegistry::GetInterfaceCustomizationByTypeId(const FTypedHandleTypeId InElementTypeId,const bool bAllowFallback=true) const
```

AST · строки 118–126

```
120 Объявляет — CustomizationBaseType* InterfaceCustomization = RegisteredInterfaceCustomizations[InElementTypeId - 1].Get();
121 Возвращает InterfaceCustomization ? InterfaceCustomization : bAllowFallback ? DefaultInterfaceCustomization.Get() : nullptr
```

<a id="sym-1583991"></a>

## TypedElementListObjectUtil::HasObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 22 · prototype

```
bool TypedElementListObjectUtil::HasObjects(FTypedElementListConstRef InElementList,const UClass * InRequiredClass=nullptr)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583876)

Комментарий исходника

```
Test whether there are any objects in the given list of elements.
```

<a id="sym-1583992"></a>

## TypedElementListObjectUtil::HasObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 28 · function

```
bool TypedElementListObjectUtil::HasObjects(FTypedElementListConstRef InElementList)
```

AST · строки 28–31

```
30 Возвращает HasObjects(InElementList, RequiredClassType::StaticClass())
```

<a id="sym-1583993"></a>

## TypedElementListObjectUtil::CountObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 36 · prototype

```
int32 TypedElementListObjectUtil::CountObjects(FTypedElementListConstRef InElementList,const UClass * InRequiredClass=nullptr)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583878)

Комментарий исходника

```
Count the number of objects in the given list of elements.
```

<a id="sym-1583994"></a>

## TypedElementListObjectUtil::CountObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 42 · function

```
int32 TypedElementListObjectUtil::CountObjects(FTypedElementListConstRef InElementList)
```

AST · строки 42–45

```
44 Возвращает CountObjects(InElementList, RequiredClassType::StaticClass())
```

<a id="sym-1583995"></a>

## TypedElementListObjectUtil::ForEachObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 51 · prototype

```
void TypedElementListObjectUtil::ForEachObject(FTypedElementListConstRef InElementList,TFunctionRef<bool (UObject *)> InCallback,const UClass * InRequiredClass=nullptr)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583880)

Комментарий исходника

```
Enumerate the objects from the given list of elements.
@note Return true from the callback to continue enumeration.
```

<a id="sym-1583996"></a>

## TypedElementListObjectUtil::ForEachObject

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 58 · function

```
void TypedElementListObjectUtil::ForEachObject(FTypedElementListConstRef InElementList,TFunctionRef<bool (RequiredClassType *)> InCallback)
```

AST · строки 58–64

```
60 Вызывает ForEachObject(InElementList, [&InCallback](UObject* InObject) { return InCallback(CastChecked<RequiredClassType>(InObject)); }, RequiredClassType::StaticClass())
```

<a id="sym-1583997"></a>

## TypedElementListObjectUtil::ForEachObject::__anon73123b690102

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 61 · function

```
TypedElementListObjectUtil::ForEachObject::__anon73123b690102(UObject* InObject)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&InCallback]
62 Возвращает InCallback(CastChecked<RequiredClassType>(InObject))
```

<a id="sym-1583998"></a>

## TypedElementListObjectUtil::GetObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 69 · prototype

```
TArray<UObject * > TypedElementListObjectUtil::GetObjects(FTypedElementListConstRef InElementList,const UClass * InRequiredClass=nullptr)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583882)

Комментарий исходника

```
Get the array of objects from the given list of elements.
```

<a id="sym-1583999"></a>

## TypedElementListObjectUtil::GetObjects

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 75 · function

```
TArray<RequiredClassType * > TypedElementListObjectUtil::GetObjects(FTypedElementListConstRef InElementList)
```

AST · строки 75–87

```
77 Объявляет — TArray<RequiredClassType*> SelectedObjects;
78 Вызывает SelectedObjects.Reserve(InElementList->Num())
80 Вызывает ForEachObject<RequiredClassType>(InElementList, [&SelectedObjects](RequiredClassType* InObject) { SelectedObjects.Add(InObject); return true; })
86 Возвращает SelectedObjects
```

<a id="sym-1584000"></a>

## TypedElementListObjectUtil::GetObjects::__anon73123b690202

Source/Runtime/TypedElementRuntime/Public/Elements/Framework/TypedElementListObjectUtil.h, строка 81 · function

```
TypedElementListObjectUtil::GetObjects::__anon73123b690202(RequiredClassType* InObject)
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [&SelectedObjects]
82 Вызывает SelectedObjects.Add(InObject)
83 Возвращает true
```

