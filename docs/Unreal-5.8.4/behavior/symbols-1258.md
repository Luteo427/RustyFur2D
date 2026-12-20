# Записи 1257001–1258000

[По модулям](README.md) · [Предыдущий том](symbols-1257.md) · [Следующий том](symbols-1259.md)

<a id="sym-1257001"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 961 · prototype

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr()
```

Явное объявление · строки 961–961

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257002"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 963 · function

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr(ENoInit)
```

AST · строки 963–966

```
964 Инициализирует — : ObjectPtr{NoInit}
965 Пустое тело функции.
```

<a id="sym-1257003"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 968 · function

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr(T * Ptr)
```

AST · строки 968–971

```
969 Инициализирует — : ObjectPtr{Ptr}
970 Пустое тело функции.
```

<a id="sym-1257004"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 974 · function

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr(EConstEval,UObject * Ptr)
```

AST · строки 974–977

```
975 Инициализирует — : ObjectPtr{FObjectPtr(Ptr)}
976 Пустое тело функции.
```

<a id="sym-1257005"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 981 · function

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::TNonAccessTrackedObjectPtr(UE::CodeGen::ConstInit::TObjectRefParam<U> Ptr)
```

AST · строки 981–984

```
982 Инициализирует — : ObjectPtr{FObjectPtr(Ptr)}
983 Пустое тело функции.
```

<a id="sym-1257006"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 987 · function

```
TNonAccessTrackedObjectPtr & ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator =(T * Value)
```

Границы Ctags · строки 987–991

```
989 Записывает в ObjectPtr значение Value
990 Возвращает *this
```

<a id="sym-1257007"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 993 · function

```
T * ObjectPtr_Private::TNonAccessTrackedObjectPtr::Get() const
```

Возвращает результат ObjectPtr_Private::Friend::NoAccessTrackingGet с аргументами ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает ObjectPtr_Private::Friend::NoAccessTrackingGet(ObjectPtr)
```

<a id="sym-1257008"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetNoResolve

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 998 · function

```
UE_INTERNAL T * ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetNoResolve() const
```

Возвращает результат ObjectPtr_Private::Friend::NoAccessTrackingGetNoResolve с аргументами ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 998–1001

```
1000 Возвращает ObjectPtr_Private::Friend::NoAccessTrackingGetNoResolve(ObjectPtr)
```

<a id="sym-1257009"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetHandle

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1003 · function

```
UE_REWRITE FObjectHandle ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetHandle() const
```

Возвращает результат ObjectPtr.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1006

```
1005 Возвращает ObjectPtr.GetHandle()
```

<a id="sym-1257010"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator UPTRINT

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1008 · function

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator UPTRINT() const
```

Границы Ctags · строки 1008–1011

```
1010 Возвращает BitCast<UPTRINT>(Get())
```

<a id="sym-1257011"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1013 · function

```
TObjectPtr<T> & ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetAccessTrackedObjectPtr()
```

Границы Ctags · строки 1013–1016

```
1015 Возвращает ObjectPtr
```

<a id="sym-1257012"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetAccessTrackedObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1018 · function

```
const TObjectPtr<T> & ObjectPtr_Private::TNonAccessTrackedObjectPtr::GetAccessTrackedObjectPtr() const
```

Границы Ctags · строки 1018–1021

```
1020 Возвращает ObjectPtr
```

<a id="sym-1257013"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator T*

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1023 · function

```
ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator T*() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1023–1026

```
1025 Возвращает Get()
```

<a id="sym-1257014"></a>

## ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1028 · function

```
T * ObjectPtr_Private::TNonAccessTrackedObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает Get()
```

<a id="sym-1257015"></a>

## ObjectPtr_Private::Friend::GetHandleRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1039 · function

```
FObjectHandle & ObjectPtr_Private::Friend::GetHandleRef(TNonAccessTrackedObjectPtr<T> & Ptr)
```

Возвращает результат Ptr.ObjectPtr.GetHandleRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1039–1042

```
1041 Возвращает Ptr.ObjectPtr.GetHandleRef()
```

<a id="sym-1257016"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1046 · function

```
uint32 GetTypeHash(const TObjectPtr<T> & InObjectPtr)
```

Возвращает результат ObjectPtr_Private::Friend::GetPtrTypeHash с аргументами InObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает ObjectPtr_Private::Friend::GetPtrTypeHash(InObjectPtr)
```

<a id="sym-1257017"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1052 · function

```
FArchive & operator <<(FArchive & Ar,TObjectPtr<T> & InObjectPtr)
```

Возвращает результат ObjectPtr_Private::Friend::Serialize с аргументами Ar, InObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1052–1055

```
1054 Возвращает ObjectPtr_Private::Friend::Serialize(Ar, InObjectPtr)
```

<a id="sym-1257018"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1058 · function

```
void operator <<(FStructuredArchiveSlot Slot,TObjectPtr<T> & InObjectPtr)
```

Передаёт управление ObjectPtr_Private::Friend::SerializePtrStructured с аргументами Slot, InObjectPtr. Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает ObjectPtr_Private::Friend::SerializePtrStructured(Slot, InObjectPtr)
```

<a id="sym-1257019"></a>

## MakeObjectPtrUnsafe

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1064 · prototype

```
TPrivateObjectPtr<T> MakeObjectPtrUnsafe(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1258.md#sym-1257022)

<a id="sym-1257020"></a>

## TPrivateObjectPtr::TPrivateObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1070 · prototype

```
TPrivateObjectPtr::TPrivateObjectPtr(const TPrivateObjectPtr<T> & Other)
```

Явное объявление · строки 1070–1070

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257021"></a>

## TPrivateObjectPtr::TPrivateObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1074 · function

```
TPrivateObjectPtr::TPrivateObjectPtr(const UObject * InPointer)
```

AST · строки 1074–1077

```
1075 Инициализирует — : Pointer(InPointer)
1076 Пустое тело функции.
```

<a id="sym-1257022"></a>

## MakeObjectPtrUnsafe

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1086 · function

```
TPrivateObjectPtr<T> MakeObjectPtrUnsafe(const UObject * Obj)
```

AST · строки 1086–1089

```
1088 Возвращает TPrivateObjectPtr<T>{Obj}
```

<a id="sym-1257023"></a>

## ToObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1092 · function

```
TObjectPtr<T> ToObjectPtr(T * Obj)
```

AST · строки 1092–1095

```
1094 Возвращает TObjectPtr<T>{Obj}
```

<a id="sym-1257024"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1098 · function

```
T * ToRawPtr(const TObjectPtr<T> & Ptr)
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1102

```
1101 Возвращает Ptr.Get()
```

<a id="sym-1257025"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1105 · function

```
T * ToRawPtr(T * Ptr)
```

AST · строки 1105–1108

```
1107 Возвращает Ptr
```

<a id="sym-1257026"></a>

## ToRawPtrArrayUnsafe

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1114 · function

```
T ** ToRawPtrArrayUnsafe(TObjectPtr<T> (& ArrayOfPtr)[Size])
```

AST · строки 1114–1126

```
1116 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
1117   Перебор — for (TObjectPtr<T>& Item : ArrayOfPtr)
1120     Операция — (void)Item.Get()
1121     Вызывает check(Item.IsResolved())
1125 Возвращает reinterpret_cast<T**>(ArrayOfPtr)
```

<a id="sym-1257027"></a>

## ToRawPtrArray

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1131 · function

```
const T * const * ToRawPtrArray(const TObjectPtr<T> (& ArrayOfPtr)[Size])
```

AST · строки 1131–1139

```
1133 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
1134   Операция — using TypeCompat = TContainerElementTypeCompatibility<const TObjectPtr<T>>;
1135   Вызывает TypeCompat::ReinterpretRangeContiguous(&ArrayOfPtr[0], &ArrayOfPtr[Size], Size)
1138 Возвращает reinterpret_cast<const T* const *>(ArrayOfPtr)
```

<a id="sym-1257028"></a>

## ToRawPtrArrayUnsafe

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1142 · function

```
T ** ToRawPtrArrayUnsafe(T ** ArrayOfPtr)
```

AST · строки 1142–1145

```
1144 Возвращает ArrayOfPtr
```

<a id="sym-1257029"></a>

## ToRawPtrTArrayUnsafe

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1159 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const auto & ToRawPtrTArrayUnsafe(ArrayType && Array)
```

AST · строки 1159–1174

```
1161 Операция — using ArrayElementType = typename ArrayTypeNoRef::ElementType;
1162 Операция — using ArrayAllocatorType = typename ArrayTypeNoRef::AllocatorType;
1163 Операция — using RawPointerType = typename ObjectPtr_Private::TRawPointerType<ArrayElementType>::Type;
1164 Операция — using QualifiedRawPointerType = TCopyQualifiersFromTo_T<ArrayElementType, RawPointerType>;
1165 Операция — using NewArrayType = TArray<QualifiedRawPointerType, ArrayAllocatorType>;
1166 Операция — using RefQualifiedNewArrayType = typename TCopyQualifiersAndRefsFromTo<ArrayType, NewArrayType>::Type;
1168 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
1169   Операция — using TypeCompat = TContainerElementTypeCompatibility<ArrayElementType>;
1170   Вызывает TypeCompat::ReinterpretRange(Array.begin(), Array.end())
1173 Возвращает (RefQualifiedNewArrayType&)Array
```

<a id="sym-1257030"></a>

## TContainerElementTypeCompatibility::ReinterpretRange

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1187 · function

```
UE_OBJPTR_DEPRECATED (5.0,"Reinterpretation between ranges of one type to another type is deprecated.")void TContainerElementTypeCompatibility::ReinterpretRange(IterBeginType Iter,IterEndType IterEnd,OperatorType Operator=TContainerElementTypeCompatibility_DefaultOperatorFunc)
```

AST · строки 1187–1197

```
1189 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING || UE_WITH_REMOTE_OBJECT_HANDLE
1190   Цикл с условием — while (Iter != IterEnd)
1192     Операция — (void)Operator(Iter).Get()
1193     Вызывает check(UE_WITH_REMOTE_OBJECT_HANDLE || Operator(Iter).IsResolved())
1194     Операция — ++Iter
```

<a id="sym-1257031"></a>

## TContainerElementTypeCompatibility::ReinterpretRangeContiguous

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1201 · function

```
UE_OBJPTR_DEPRECATED (5.0,"Reinterpretation between ranges of one type to another type is deprecated.")void TContainerElementTypeCompatibility::ReinterpretRangeContiguous(IterBeginType Iter,IterEndType IterEnd,SizeType Size,OperatorType Operator=TContainerElementTypeCompatibility_DefaultOperatorFunc)
```

AST · строки 1201–1216

```
1203 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING || UE_WITH_REMOTE_OBJECT_HANDLE
1204   Объявляет — const TObjectPtr<T>* Begin = &*Iter;
1205   Цикл с условием — while (Iter != IterEnd)
1207     Объявляет — auto& Ptr = Operator(Iter);
1208     Объявляет — const FObjectPtr& ObjPtr = reinterpret_cast<const FObjectPtr&>(Ptr);
1209     Вызывает UE::CoreUObject::Private::ResolveObjectHandleNoRead(ObjPtr.GetHandleRef())
1210     Вызывает check(UE_WITH_REMOTE_OBJECT_HANDLE || ObjPtr.IsResolved())
1211     Операция — ++Iter
1213   Объявляет — const UObject* const* ObjPtr = reinterpret_cast<const UObject* const*>(Begin);
1214   Вызывает UE::CoreUObject::Private::OnHandleRead(TArrayView<const UObject* const>(ObjPtr, Size))
```

<a id="sym-1257032"></a>

## TContainerElementTypeCompatibility::CopyingFromOtherType

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1219 · function

```
UE_OBJPTR_DEPRECATED (5.0,"Copying ranges of one type to another type is deprecated.")void TContainerElementTypeCompatibility::CopyingFromOtherType()
```

AST · строки 1219–1219

```
1219 Пустое тело функции.
```

<a id="sym-1257033"></a>

## TContainerElementTypeCompatibility::ReinterpretRange

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1230 · function

```
UE_OBJPTR_DEPRECATED (5.0,"Reinterpretation between ranges of one type to another type is deprecated.")void TContainerElementTypeCompatibility::ReinterpretRange(IterBeginType Iter,IterEndType IterEnd,OperatorType Operator=TContainerElementTypeCompatibility_DefaultOperatorFunc)
```

AST · строки 1230–1240

```
1232 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING || UE_WITH_REMOTE_OBJECT_HANDLE
1233   Цикл с условием — while (Iter != IterEnd)
1235     Вызывает Operator(Iter).Get()
1236     Вызывает check(UE_WITH_REMOTE_OBJECT_HANDLE || Operator(Iter).IsResolved())
1237     Операция — ++Iter
```

<a id="sym-1257034"></a>

## TContainerElementTypeCompatibility::ReinterpretRangeContiguous

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1244 · function

```
UE_OBJPTR_DEPRECATED (5.0,"Reinterpretation between ranges of one type to another type is deprecated.")void TContainerElementTypeCompatibility::ReinterpretRangeContiguous(IterBeginType Iter,IterEndType IterEnd,SizeType Size,OperatorType Operator=TContainerElementTypeCompatibility_DefaultOperatorFunc)
```

AST · строки 1244–1259

```
1246 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING || UE_WITH_REMOTE_OBJECT_HANDLE
1247   Объявляет — const TObjectPtr<T>* Begin = &*Iter;
1248   Цикл с условием — while (Iter != IterEnd)
1250     Объявляет — auto& Ptr = Operator(Iter);
1251     Объявляет — const FObjectPtr& ObjPtr = reinterpret_cast<const FObjectPtr&>(Ptr);
1252     Вызывает UE::CoreUObject::Private::ResolveObjectHandleNoRead(ObjPtr.GetHandleRef())
1253     Вызывает check(UE_WITH_REMOTE_OBJECT_HANDLE || ObjPtr.IsResolved())
1254     Операция — ++Iter
1256   Объявляет — const UObject* const* ObjPtr = reinterpret_cast<const UObject* const*>(Begin);
1257   Вызывает UE::CoreUObject::Private::OnHandleRead(TArrayView<const UObject* const>(ObjPtr, Size))
```

<a id="sym-1257035"></a>

## TContainerElementTypeCompatibility::CopyingFromOtherType

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1262 · function

```
UE_OBJPTR_DEPRECATED (5.0,"Copying ranges of one type to another type is deprecated.")void TContainerElementTypeCompatibility::CopyingFromOtherType()
```

AST · строки 1262–1262

```
1262 Пустое тело функции.
```

<a id="sym-1257036"></a>

## TDereferenceWrapper::TDereferenceWrapper

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1284 · function

```
TDereferenceWrapper::TDereferenceWrapper(const PREDICATE_CLASS & InPredicate)
```

AST · строки 1284–1285

```
1285 Инициализирует — : Predicate(InPredicate)
1285 Пустое тело функции.
```

<a id="sym-1257037"></a>

## TDereferenceWrapper::operator ()

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1288 · function

```
bool TDereferenceWrapper::operator ()(const TObjectPtr<T> & A,const TObjectPtr<T> & B) const
```

Возвращает результат Predicate с аргументами *A, *B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1291

```
1290 Возвращает Predicate(*A, *B)
```

<a id="sym-1257038"></a>

## MakeWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1302 · function

```
TWeakObjectPtr<T> MakeWeakObjectPtr(TObjectPtr<T> Ptr)
```

AST с фрагментами · строки 1302–1314

```
1304 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1305   Если (Ptr.GetResidence() != EResidence::Local)
1307     Возвращает TWeakObjectPtr<T>(Ptr.GetRemoteId())
1309   Фрагмент с неоднозначным синтаксисом — else
1312 Возвращает TWeakObjectPtr<T>(Ptr)
```

<a id="sym-1257039"></a>

## FObjectPtr::ToTObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1316 · function

```
TObjectPtr<UObject> & FObjectPtr::ToTObjectPtr()
```

Границы Ctags · строки 1316–1319

```
1318 Возвращает *reinterpret_cast<TObjectPtr<UObject>*>(this)
```

<a id="sym-1257040"></a>

## FObjectPtr::ToTObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1321 · function

```
const TObjectPtr<UObject> & FObjectPtr::ToTObjectPtr() const
```

Границы Ctags · строки 1321–1324

```
1323 Возвращает *reinterpret_cast<const TObjectPtr<UObject>*>(this)
```

<a id="sym-1257041"></a>

## Swap

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1328 · function

```
void Swap(TObjectPtr<T> & A,T * & B)
```

AST · строки 1328–1331

```
1330 Вызывает Swap(static_cast<T*&>(MutableView(A)), B)
```

<a id="sym-1257042"></a>

## Swap

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1333 · function

```
void Swap(T * & A,TObjectPtr<T> & B)
```

AST · строки 1333–1336

```
1335 Вызывает Swap(A, static_cast<T*&>(MutableView(B)))
```

<a id="sym-1257043"></a>

## Swap

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1342 · function

```
void Swap(TArray<TObjectPtr<T>> & A,TArray<T * > & B)
```

AST · строки 1342–1345

```
1344 Вызывает Swap(ToRawPtrTArrayUnsafe(A), B)
```

<a id="sym-1257044"></a>

## Swap

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1347 · function

```
void Swap(TArray<T * > & A,TArray<TObjectPtr<T>> & B)
```

AST · строки 1347–1350

```
1349 Вызывает Swap(A, ToRawPtrTArrayUnsafe(B))
```

<a id="sym-1257045"></a>

## Exchange

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1355 · function

```
void Exchange(TObjectPtr<T> & A,T * & B)
```

AST · строки 1355–1358

```
1357 Вызывает Swap(static_cast<T*&>(MutableView(A)), B)
```

<a id="sym-1257046"></a>

## Exchange

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1360 · function

```
void Exchange(T * & A,TObjectPtr<T> & B)
```

AST · строки 1360–1363

```
1362 Вызывает Swap(A, static_cast<T*&>(MutableView(B)))
```

<a id="sym-1257047"></a>

## Exchange

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1369 · function

```
void Exchange(TArray<TObjectPtr<T>> & A,TArray<T * > & B)
```

AST · строки 1369–1372

```
1371 Вызывает Swap(ToRawPtrTArrayUnsafe(A), B)
```

<a id="sym-1257048"></a>

## Exchange

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1374 · function

```
void Exchange(TArray<T * > & A,TArray<TObjectPtr<T>> & B)
```

AST · строки 1374–1377

```
1376 Вызывает Swap(A, ToRawPtrTArrayUnsafe(B))
```

<a id="sym-1257049"></a>

## GetValid

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1384 · function

```
T * GetValid(const TObjectPtr<T> & Test)
```

AST · строки 1384–1388

```
1386 Объявляет — T* TestPtr = ToRawPtr(Test);
1387 Возвращает IsValid(TestPtr) ? TestPtr : nullptr
```

<a id="sym-1257050"></a>

## UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1462 · function

```
void UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions(const T &)
```

AST · строки 1462–1462

```
1462 Пустое тело функции.
```

<a id="sym-1257051"></a>

## UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1470 · function

```
void UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions(const TObjectPtr<T> & Value)
```

AST · строки 1470–1476

```
1472 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
1473   Операция — (void)Value.Get()
1474   Вызывает check(Value.IsResolved())
```

<a id="sym-1257052"></a>

## UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1484 · function

```
void UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions(const TSet<T> & Value)
```

AST · строки 1484–1490

```
1486 Перебор — for (const auto& V : Value)
1488   Вызывает TObjectPtrDecayTypeOf<T>::PerformDecayActions(V)
```

<a id="sym-1257053"></a>

## UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1498 · function

```
void UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions(const TMap<K,V> & Value)
```

AST · строки 1498–1505

```
1500 Перебор — for (const auto& KV : Value)
1502   Вызывает TObjectPtrDecayTypeOf<K>::PerformDecayActions(KV.Key)
1503   Вызывает TObjectPtrDecayTypeOf<V>::PerformDecayActions(KV.Value)
```

<a id="sym-1257054"></a>

## UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1513 · function

```
void UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions(const TArray<T> & Value)
```

AST · строки 1513–1519

```
1515 Перебор — for (const auto& V : Value)
1517   Вызывает TObjectPtrDecayTypeOf<T>::PerformDecayActions(V)
```

<a id="sym-1257055"></a>

## UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1527 · function

```
void UE::Core::Private::TObjectPtrDecayTypeOf::PerformDecayActions(const TNonNullPtr<TObjectPtr<T>> & Value)
```

AST · строки 1527–1532

```
1529 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_OBJECT_HANDLE_TRACKING
1530   Операция — (void)Value.GetRef().Get()
```

<a id="sym-1257056"></a>

## UE::Core::Private::Unsafe::Decay

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1576 · function

```
U & UE::Core::Private::Unsafe::Decay(T & A)
```

Границы Ctags · строки 1576–1580

```
1578 Вызывает DecayTraits::PerformDecayActions(A)
1579 Возвращает reinterpret_cast<U&>(A)
```

<a id="sym-1257057"></a>

## UE::Core::Private::TMutableViewTraits::Close

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1592 · function

```
void UE::Core::Private::TMutableViewTraits::Close(ViewType & View)
```

AST · строки 1592–1600

```
1594 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
1595   Если (UE::GC::GIsIncrementalReachabilityPending && View)
1597     Вызывает UE::GC::MarkAsReachable(View)
```

<a id="sym-1257058"></a>

## UE::Core::Private::TMutableViewTraits::Close

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1606 · function

```
void UE::Core::Private::TMutableViewTraits::Close(ViewType & View)
```

AST · строки 1606–1621

```
1608 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
1609   Если (UE::GC::GIsIncrementalReachabilityPending)
1611     Объявляет — const UObject* const* Data = reinterpret_cast<const UObject* const*>(View.GetData());
1612     Цикл — for (int32 Index = 0; Index < View.Num(); ++Index)
1614       Если (Data[Index])
1616         Вызывает UE::GC::MarkAsReachable(Data[Index])
```

<a id="sym-1257059"></a>

## UE::Core::Private::TMutableViewTraits::Close

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1627 · function

```
void UE::Core::Private::TMutableViewTraits::Close(ViewType & View)
```

AST · строки 1627–1641

```
1629 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
1630   Если (UE::GC::GIsIncrementalReachabilityPending)
1632     Перебор — for (const typename ViewType::ElementType& Element : View)
1634       Если (Element)
1636         Вызывает UE::GC::MarkAsReachable(Element)
```

<a id="sym-1257060"></a>

## UE::Core::Private::TMutableViewTraits::Close

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1647 · function

```
void UE::Core::Private::TMutableViewTraits::Close(ViewType & View)
```

AST · строки 1647–1674

```
1649 Ветка препроцессора — #if UE_OBJECT_PTR_GC_BARRIER
1650   Объявляет — static constexpr bool bKeyReference = TIsTObjectPtr_V<K>;
1651   Объявляет — static constexpr bool bValueReference = TIsTObjectPtr_V<V>;
1652   Операция — static_assert(bKeyReference || bValueReference);
1653   Если (UE::GC::GIsIncrementalReachabilityPending)
1655     Перебор — for (const typename ViewType::ElementType& Pair : View)
1657       Если (bKeyReference)
1659         Если (Pair.Key)
1661           Вызывает UE::GC::MarkAsReachable(Pair.Key)
1664       Если (bValueReference)
1666         Если (Pair.Value)
1668           Вызывает UE::GC::MarkAsReachable(Pair.Value)
```

<a id="sym-1257061"></a>

## UE::Core::Private::TMutableView::TMutableView

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1684 · function

```
UE::Core::Private::TMutableView::TMutableView(T & Value)
```

AST · строки 1684–1687

```
1685 Инициализирует — : View{&Unsafe::Decay(Value)}
1686 Пустое тело функции.
```

<a id="sym-1257062"></a>

## UE::Core::Private::TMutableView::~TMutableView

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1689 · function

```
UE::Core::Private::TMutableView::~TMutableView()
```

Передаёт управление TraitType::Close с аргументами *View. Сам вызов записан как отдельная инструкция.

AST · строки 1689–1692

```
1691 Вызывает TraitType::Close(*View)
```

<a id="sym-1257063"></a>

## UE::Core::Private::TMutableView::TMutableView

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1694 · prototype

```
UE::Core::Private::TMutableView::TMutableView(const TMutableView &)
```

Явное объявление · строки 1694–1694

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1257064"></a>

## UE::Core::Private::TMutableView::TMutableView

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1695 · prototype

```
UE::Core::Private::TMutableView::TMutableView(TMutableView &&)
```

Явное объявление · строки 1695–1695

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1257065"></a>

## UE::Core::Private::TMutableView::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1696 · prototype

```
TMutableView & UE::Core::Private::TMutableView::operator =(const TMutableView &)
```

Явное объявление · строки 1696–1696

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1257066"></a>

## UE::Core::Private::TMutableView::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1697 · prototype

```
TMutableView & UE::Core::Private::TMutableView::operator =(TMutableView &&)
```

Явное объявление · строки 1697–1697

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1257067"></a>

## UE::Core::Private::TMutableView::operator ViewType&

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1699 · function

```
UE::Core::Private::TMutableView::operator ViewType&() const
```

Границы Ctags · строки 1699–1702

```
1701 Возвращает *View
```

<a id="sym-1257068"></a>

## UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1718 · prototype

```
UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr()
```

Явное объявление · строки 1718–1718

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257069"></a>

## UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1720 · function

```
UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr(T * P)
```

AST · строки 1720–1724

```
1721 Инициализирует — : Ptr{P}
1723 Вызывает ConditionallyMarkAsReachable()
```

<a id="sym-1257070"></a>

## UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1726 · function

```
UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr(const TMaybeObjectPtr & Other)
```

AST · строки 1726–1729

```
1727 Инициализирует — : TMaybeObjectPtr{Other.Ptr}
1728 Пустое тело функции.
```

<a id="sym-1257071"></a>

## UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1731 · function

```
UE::Core::Private::TMaybeObjectPtr::TMaybeObjectPtr(TMaybeObjectPtr && Other)
```

AST · строки 1731–1734

```
1732 Инициализирует — : TMaybeObjectPtr{Other.Ptr}
1733 Пустое тело функции.
```

<a id="sym-1257072"></a>

## UE::Core::Private::TMaybeObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1736 · function

```
TMaybeObjectPtr & UE::Core::Private::TMaybeObjectPtr::operator =(const TMaybeObjectPtr & Other)
```

Границы Ctags · строки 1736–1739

```
1738 Возвращает *this = Other.Ptr
```

<a id="sym-1257073"></a>

## UE::Core::Private::TMaybeObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1741 · function

```
TMaybeObjectPtr & UE::Core::Private::TMaybeObjectPtr::operator =(TMaybeObjectPtr && Other)
```

Границы Ctags · строки 1741–1744

```
1743 Возвращает *this = Other
```

<a id="sym-1257074"></a>

## UE::Core::Private::TMaybeObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1746 · function

```
TMaybeObjectPtr & UE::Core::Private::TMaybeObjectPtr::operator =(T * P)
```

Границы Ctags · строки 1746–1751

```
1748 Записывает в Ptr значение P
1749 Вызывает ConditionallyMarkAsReachable()
1750 Возвращает *this
```

<a id="sym-1257075"></a>

## UE::Core::Private::TMaybeObjectPtr::operator T*

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1753 · function

```
UE::Core::Private::TMaybeObjectPtr::operator T*() const
```

Границы Ctags · строки 1753–1756

```
1755 Возвращает Ptr
```

<a id="sym-1257076"></a>

## UE::Core::Private::TMaybeObjectPtr::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1758 · function

```
void UE::Core::Private::TMaybeObjectPtr::AddReferencedObject(FReferenceCollector & Collector,UObject * ReferencingObject)
```

AST · строки 1758–1769

```
1760 Если (const UObject* Obj = Cast<UObject>(Ptr))
1762   Объявляет — TObjectPtr<UObject> ObjectPtr{const_cast<UObject*>(Obj)};
1763   Вызывает Collector.AddReferencedObject(ObjectPtr, ReferencingObject)
1764   Если (!ObjectPtr)
1766     Записывает в Ptr значение nullptr
```

<a id="sym-1257077"></a>

## UE::Core::Private::TMaybeObjectPtr::ConditionallyMarkAsReachable

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1772 · function

```
void UE::Core::Private::TMaybeObjectPtr::ConditionallyMarkAsReachable() const
```

AST · строки 1772–1778

```
1774 Если (const UObject* Obj = Cast<UObject>(Ptr); Obj && UE::GC::GIsIncrementalReachabilityPending)
1776   Вызывает UE::GC::MarkAsReachable(Obj)
```

<a id="sym-1257078"></a>

## MutableView

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1816 · function

```
decltype(auto) MutableView(T & A)
```

AST · строки 1816–1819

```
1818 Возвращает UE::Core::Private::TMutableView<T>{A}
```

<a id="sym-1257079"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1822 · function

```
decltype(auto) ToRawPtr(const UE::Core::Private::TMutableView<T> & X)
```

AST · строки 1822–1826

```
1824 Объявляет — typename std::remove_reference_t<decltype(X)>::ViewType& Ref = X;
1825 Возвращает &Ref
```

<a id="sym-1257080"></a>

## ObjectPtrDecay

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1842 · function

```
const U & ObjectPtrDecay(const T & Value)
```

Границы Ctags · строки 1842–1846

```
1844 Вызывает DecayTraits::PerformDecayActions(Value)
1845 Возвращает reinterpret_cast<const U&>(Value)
```

<a id="sym-1257081"></a>

## ObjectPtrWrap

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1853 · function

```
U & ObjectPtrWrap(T & Value)
```

Границы Ctags · строки 1853–1856

```
1855 Возвращает reinterpret_cast<U&>(Value)
```

<a id="sym-1257082"></a>

## ObjectPtrWrap

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1863 · function

```
const U & ObjectPtrWrap(const T & Value)
```

Границы Ctags · строки 1863–1866

```
1865 Возвращает reinterpret_cast<const U&>(Value)
```

<a id="sym-1257083"></a>

## StaticCastPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1870 · function

```
To * StaticCastPtr(const TObjectPtr<From> & P)
```

AST · строки 1870–1873

```
1872 Возвращает static_cast<To*>(P.Get())
```

<a id="sym-1257084"></a>

## ConstCast

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1876 · function

```
decltype(auto) ConstCast(const TObjectPtr<T> & P)
```

AST · строки 1876–1879

```
1878 Возвращает reinterpret_cast<TObjectPtr<std::remove_cv_t<T>>&>(const_cast<TObjectPtr<T>&>(P))
```

<a id="sym-1257085"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1887 · function

```
TNonNullPtr::TNonNullPtr(EDefaultConstructNonNullPtr)
```

Границы Ctags · строки 1887–1890

```
1889 Пустое тело функции.
```

<a id="sym-1257086"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1895 · function

```
TNonNullPtr::TNonNullPtr(TYPE_OF_NULLPTR)
```

AST · строки 1895–1899

```
1898 Операция — static_assert(sizeof(ObjectType) == 0, "Tried to initialize TNonNullPtr with a null pointer!");
```

<a id="sym-1257087"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1904 · function

```
TNonNullPtr::TNonNullPtr(TObjectPtr<ObjectType> InObject)
```

Границы Ctags · строки 1904–1908

```
1907 Вызывает ensureAlwaysMsgf(InObject, TEXT("Tried to initialize TNonNullPtr with a null pointer!"))
```

<a id="sym-1257088"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1917 · function

```
TNonNullPtr::TNonNullPtr(const TNonNullPtr<OtherObjectType> & Other)
```

Границы Ctags · строки 1917–1920

```
1919 Пустое тело функции.
```

<a id="sym-1257089"></a>

## TNonNullPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1925 · function

```
TNonNullPtr & TNonNullPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 1925–1930

```
1928 Операция — static_assert(sizeof(ObjectType) == 0, "Tried to assign a null pointer to a TNonNullPtr!");
1929 Возвращает *this
```

<a id="sym-1257090"></a>

## TNonNullPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1935 · function

```
TNonNullPtr & TNonNullPtr::operator =(ObjectType * InObject)
```

Границы Ctags · строки 1935–1940

```
1937 Вызывает ensureMsgf(InObject, TEXT("Tried to assign a null pointer to a TNonNullPtr!"))
1938 Записывает в Object значение InObject
1939 Возвращает *this
```

<a id="sym-1257091"></a>

## TNonNullPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1949 · function

```
TNonNullPtr & TNonNullPtr::operator =(const TNonNullPtr<OtherObjectType> & Other)
```

Границы Ctags · строки 1949–1953

```
1951 Записывает в Object значение Other.Object
1952 Возвращает *this
```

<a id="sym-1257092"></a>

## TNonNullPtr::operator ObjectType*

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1958 · function

```
TNonNullPtr::operator ObjectType*() const
```

AST · строки 1958–1962

```
1960 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
1961 Возвращает Object
```

<a id="sym-1257093"></a>

## TNonNullPtr::Get

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1967 · function

```
ObjectType * TNonNullPtr::Get() const
```

AST · строки 1967–1971

```
1969 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
1970 Возвращает Object
```

<a id="sym-1257094"></a>

## TNonNullPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1976 · function

```
ObjectType & TNonNullPtr::operator *() const
```

Границы Ctags · строки 1976–1980

```
1978 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
1979 Возвращает *Object
```

<a id="sym-1257095"></a>

## TNonNullPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1985 · function

```
ObjectType * TNonNullPtr::operator ->() const
```

AST · строки 1985–1989

```
1987 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
1988 Возвращает Object
```

<a id="sym-1257096"></a>

## TNonNullPtr::GetRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1991 · function

```
const TObjectPtr<ObjectType> & TNonNullPtr::GetRef() const
```

Границы Ctags · строки 1991–1995

```
1993 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
1994 Возвращает Object
```

<a id="sym-1257097"></a>

## TNonNullPtr::GetRef

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 1997 · function

```
TObjectPtr<ObjectType> & TNonNullPtr::GetRef()
```

Границы Ctags · строки 1997–2001

```
1999 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
2000 Возвращает Object
```

<a id="sym-1257098"></a>

## TNonNullPtr::IsInitialized

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 2003 · function

```
bool TNonNullPtr::IsInitialized() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 2003–2006

```
2005 Возвращает Object != nullptr
```

<a id="sym-1257099"></a>

## TNonNullPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 2011 · prototype

```
TNonNullPtr::operator bool() const
```

Явное объявление · строки 2011–2011

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1257100"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectPtr.h, строка 2014 · function

```
uint32 GetTypeHash(const TNonNullPtr & InPtr)
```

Возвращает результат GetTypeHash с аргументами InPtr.Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2014–2017

```
2016 Возвращает GetTypeHash(InPtr.Object)
```

<a id="sym-1257101"></a>

## TObjectPtrLinkedListBuilderNextLink::GetNextPtr

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListBuilder.h, строка 13 · function

```
UE_FORCEINLINE_HINT auto TObjectPtrLinkedListBuilderNextLink::GetNextPtr(ElementType & Element)
```

AST · строки 13–16

```
15 Возвращает &(Element.Next)
```

<a id="sym-1257102"></a>

## TObjectPtrLinkedListBuilder::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListBuilder.h, строка 32 · prototype

```
TObjectPtrLinkedListBuilder::UE_NONCOPYABLE(TObjectPtrLinkedListBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1257103"></a>

## TObjectPtrLinkedListBuilder::TObjectPtrLinkedListBuilder

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListBuilder.h, строка 36 · function

```
TObjectPtrLinkedListBuilder::TObjectPtrLinkedListBuilder(ElementType ** ListStartPtr)
```

AST · строки 36–39

```
37 Инициализирует — : Super(reinterpret_cast<PointerType*>(ListStartPtr))
38 Пустое тело функции.
```

<a id="sym-1257104"></a>

## TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 13 · prototype

```
TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257105"></a>

## TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 14 · function

```
TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase(ElementType * InStart)
```

AST · строки 14–17

```
15 Инициализирует — : Current(InStart)
16 Пустое тело функции.
```

<a id="sym-1257106"></a>

## TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 18 · prototype

```
TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase(const TObjectPtrLinkedListIteratorBase &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257107"></a>

## TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 19 · prototype

```
TObjectPtrLinkedListIteratorBase::TObjectPtrLinkedListIteratorBase(TObjectPtrLinkedListIteratorBase &&)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257108"></a>

## TObjectPtrLinkedListIteratorBase::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 20 · prototype

```
TObjectPtrLinkedListIteratorBase & TObjectPtrLinkedListIteratorBase::operator =(const TObjectPtrLinkedListIteratorBase &)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257109"></a>

## TObjectPtrLinkedListIteratorBase::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 21 · prototype

```
TObjectPtrLinkedListIteratorBase & TObjectPtrLinkedListIteratorBase::operator =(TObjectPtrLinkedListIteratorBase &&)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257110"></a>

## TObjectPtrLinkedListIteratorBase::operator ++

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 23 · function

```
TObjectPtrLinkedListIteratorBase & TObjectPtrLinkedListIteratorBase::operator ++()
```

Возвращает результат MoveNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–26

```
25 Возвращает MoveNext()
```

<a id="sym-1257111"></a>

## TObjectPtrLinkedListIteratorBase::operator ++

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 28 · function

```
TObjectPtrLinkedListIteratorBase TObjectPtrLinkedListIteratorBase::operator ++(int)
```

Возвращает результат MoveNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MoveNext()
```

<a id="sym-1257112"></a>

## TObjectPtrLinkedListIteratorBase::operator bool

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 33 · function

```
TObjectPtrLinkedListIteratorBase::operator bool()
```

Границы Ctags · строки 33–36

```
35 Возвращает !!Current
```

<a id="sym-1257113"></a>

## TObjectPtrLinkedListIteratorBase::operator *

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 38 · function

```
ElementType * TObjectPtrLinkedListIteratorBase::operator *() const
```

AST · строки 38–41

```
40 Возвращает Current
```

<a id="sym-1257114"></a>

## TObjectPtrLinkedListIteratorBase::operator ->

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 43 · function

```
ElementType * TObjectPtrLinkedListIteratorBase::operator ->() const
```

AST · строки 43–46

```
45 Возвращает Current
```

<a id="sym-1257115"></a>

## TObjectPtrLinkedListIteratorBase::operator ==

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 48 · function

```
bool TObjectPtrLinkedListIteratorBase::operator ==(const TObjectPtrLinkedListIteratorBase & Other) const
```

Результат определяет оператор == для левого операнда Current и правого операнда Other.Current.

AST · строки 48–51

```
50 Возвращает Current == Other.Current
```

<a id="sym-1257116"></a>

## TObjectPtrLinkedListIteratorBase::operator !=

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 54 · function

```
bool TObjectPtrLinkedListIteratorBase::operator !=(const TObjectPtrLinkedListIterator & Other) const
```

Результат определяет оператор != для левого операнда Current и правого операнда Other.Current.

AST · строки 54–57

```
56 Возвращает Current != Other.Current
```

<a id="sym-1257117"></a>

## TObjectPtrLinkedListIteratorBase::begin

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 60 · function

```
TObjectPtrLinkedListIteratorBase TObjectPtrLinkedListIteratorBase::begin()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 60–63

```
62 Возвращает *this
```

<a id="sym-1257118"></a>

## TObjectPtrLinkedListIteratorBase::end

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 64 · function

```
TObjectPtrLinkedListIteratorBase TObjectPtrLinkedListIteratorBase::end()
```

AST · строки 64–67

```
66 Возвращает TObjectPtrLinkedListIteratorBase{}
```

<a id="sym-1257119"></a>

## TObjectPtrLinkedListIteratorBase::MoveNext

Source/Runtime/CoreUObject/Public/UObject/ObjectPtrLinkedListIterator.h, строка 69 · function

```
TObjectPtrLinkedListIteratorBase & TObjectPtrLinkedListIteratorBase::MoveNext()
```

Границы Ctags с фрагментами · строки 69–80

```
71 Если (bNoAccessTracking)
73   Записывает в Current значение ObjectPtr_Private::Friend::NoAccessTrackingGet(Current->*InNextMember)
75 Иначе
77   Записывает в Current значение Current->*InNextMember.Get()
79 Возвращает *this
```

<a id="sym-1257120"></a>

## UObjectRedirector::PreSave

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 36 · prototype

```
void UObjectRedirector::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244863)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1257121"></a>

## UObjectRedirector::Serialize

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 37 · prototype

```
void UObjectRedirector::Serialize(FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1257122"></a>

## UObjectRedirector::Serialize

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 38 · prototype

```
void UObjectRedirector::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244865)

<a id="sym-1257123"></a>

## UObjectRedirector::NeedsLoadForEditorGame

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 39 · prototype

```
bool UObjectRedirector::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244866)

<a id="sym-1257124"></a>

## UObjectRedirector::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 40 · prototype

```
void UObjectRedirector::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244867)

<a id="sym-1257125"></a>

## UObjectRedirector::HasNonEditorOnlyReferences

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 41 · function

```
bool UObjectRedirector::HasNonEditorOnlyReferences() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-1257126"></a>

## UObjectRedirector::GetNativePropertyValues

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 58 · prototype

```
bool UObjectRedirector::GetNativePropertyValues(TMap<FString,FString> & out_PropertyValues,uint32 ExportFlags=0) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244868)

Комментарий исходника

```
Callback for retrieving a textual representation of natively serialized properties.  Child classes should implement this method if they wish
to have natively serialized property values included in things like diffcommandlet output.

@param	out_PropertyValues	receives the property names and values which should be reported for this object.  The map's key should be the name of
							the property and the map's value should be the textual representation of the property's value.  The property value should
							be formatted the same way that FProperty::ExportText formats property values (i.e. for arrays, wrap in quotes and use a comma
							as the delimiter between elements, etc.)
@param	ExportFlags			bitmask of EPropertyPortFlags used for modifying the format of the property values

@return	return true if property values were added to the map.
```

<a id="sym-1257127"></a>

## UObjectRedirector::IsSerializingDestinationObject

Source/Runtime/CoreUObject/Public/UObject/ObjectRedirector.h, строка 62 · function

```
bool UObjectRedirector::IsSerializingDestinationObject() const
```

AST · строки 62–65

```
64 Возвращает bIsSerializingDestinationObject
```

<a id="sym-1257128"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogObjectRef,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1257129"></a>

## UE::CoreUObject::Private::MakePackedObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 21 · prototype

```
FPackedObjectRef UE::CoreUObject::Private::MakePackedObjectRef(const FObjectRef & ObjectRef)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244735)

<a id="sym-1257130"></a>

## FObjectRef::FObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 32 · prototype

```
FObjectRef::FObjectRef()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257131"></a>

## FObjectRef::FObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 33 · prototype

```
FObjectRef::FObjectRef(FName PackageName,FName ClassPackageName,FName ClassName,UE::CoreUObject::Private::FObjectPathId ObjectPath)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244870)

<a id="sym-1257132"></a>

## FObjectRef::FObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 34 · prototype

```
FObjectRef::FObjectRef(const UObject * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244871)

<a id="sym-1257133"></a>

## FObjectRef::operator ==

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 36 · function

```
bool FObjectRef::operator ==(const FObjectRef && Other) const
```

AST · строки 36–39

```
38 Возвращает (PackageName == Other.PackageName) && (ObjectPathId == Other.ObjectPathId) && (ClassPackageName == Other.ClassPackageName) && (ClassName == Other.ClassName)
```

<a id="sym-1257134"></a>

## FObjectRef::GetClassPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 42 · function

```
FString FObjectRef::GetClassPathName(EObjectFullNameFlags Flags=EObjectFullNameFlags::IncludeClassPackage) const
```

AST · строки 42–47

```
44 Объявляет — TStringBuilder<FName::StringBufferSize> Result;
45 Вызывает AppendClassPathName(Result, Flags)
46 Возвращает FString(Result)
```

<a id="sym-1257135"></a>

## FObjectRef::AppendClassPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 50 · prototype

```
void FObjectRef::AppendClassPathName(FStringBuilderBase & OutClassPathNameBuilder,EObjectFullNameFlags Flags=EObjectFullNameFlags::IncludeClassPackage) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244874)

Комментарий исходника

```
Appends the path to the class for this object to the builder, does not reset builder.
```

<a id="sym-1257136"></a>

## FObjectRef::GetFName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 53 · prototype

```
FName FObjectRef::GetFName() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244873)

Комментарий исходника

```
Returns the name of the object in the form: ObjectName
```

<a id="sym-1257137"></a>

## FObjectRef::GetPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 56 · function

```
FString FObjectRef::GetPathName() const
```

AST · строки 56–61

```
58 Объявляет — TStringBuilder<FName::StringBufferSize> Result;
59 Вызывает AppendPathName(Result)
60 Возвращает FString(Result)
```

<a id="sym-1257138"></a>

## FObjectRef::AppendPathName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 64 · prototype

```
void FObjectRef::AppendPathName(FStringBuilderBase & OutPathNameBuilder) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244875)

Комментарий исходника

```
Appends the path to the object to the builder, does not reset builder.
```

<a id="sym-1257139"></a>

## FObjectRef::GetFullName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 67 · function

```
FString FObjectRef::GetFullName(EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

AST · строки 67–72

```
69 Объявляет — TStringBuilder<256> FullName;
70 Вызывает GetFullName(FullName, Flags)
71 Возвращает FString(FullName)
```

<a id="sym-1257140"></a>

## FObjectRef::GetFullName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 75 · function

```
void FObjectRef::GetFullName(FStringBuilderBase & OutFullNameBuilder,EObjectFullNameFlags Flags=EObjectFullNameFlags::None) const
```

AST · строки 75–81

```
77 Вызывает OutFullNameBuilder.Reset()
78 Вызывает AppendClassPathName(OutFullNameBuilder, Flags)
79 Вызывает OutFullNameBuilder.AppendChar(TEXT(' '))
80 Вызывает AppendPathName(OutFullNameBuilder)
```

<a id="sym-1257141"></a>

## FObjectRef::GetExportTextName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 84 · function

```
FString FObjectRef::GetExportTextName() const
```

AST · строки 84–89

```
86 Объявляет — TStringBuilder<256> ExportTextName;
87 Вызывает GetExportTextName(ExportTextName)
88 Возвращает FString(ExportTextName)
```

<a id="sym-1257142"></a>

## FObjectRef::GetExportTextName

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 92 · function

```
void FObjectRef::GetExportTextName(FStringBuilderBase & OutExportTextNameBuilder) const
```

AST · строки 92–99

```
94 Вызывает OutExportTextNameBuilder.Reset()
95 Вызывает AppendClassPathName(OutExportTextNameBuilder)
96 Вызывает OutExportTextNameBuilder.AppendChar(TEXT('\''))
97 Вызывает AppendPathName(OutExportTextNameBuilder)
98 Вызывает OutExportTextNameBuilder.AppendChar(TEXT('\''))
```

<a id="sym-1257143"></a>

## FObjectRef::IsNull

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 101 · function

```
bool FObjectRef::IsNull() const
```

AST · строки 101–104

```
103 Возвращает PackageName.IsNone() && ObjectPathId == 0
```

<a id="sym-1257144"></a>

## FObjectRef::ResolveObjectRefClass

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 106 · prototype

```
UClass * FObjectRef::ResolveObjectRefClass(uint32 LoadFlags=LOAD_None) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244877)

<a id="sym-1257145"></a>

## FObjectRef::Resolve

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 107 · prototype

```
UObject * FObjectRef::Resolve(uint32 LoadFlags=LOAD_None) const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244883)

<a id="sym-1257146"></a>

## FObjectRef::GetObjectPath

Source/Runtime/CoreUObject/Public/UObject/ObjectRef.h, строка 118 · prototype

```
UE::CoreUObject::Private::FObjectPathId FObjectRef::GetObjectPath() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244872)

<a id="sym-1257147"></a>

## UE::Object::RenameLeakedPackage

Source/Runtime/CoreUObject/Public/UObject/ObjectRename.h, строка 16 · prototype

```
void UE::Object::RenameLeakedPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244884)

Комментарий исходника

```
Helper function to rename a package which ought to have been freed but which can't be GC'd
because of outstanding references.
Allows a new copy of that package to be loaded.
Flushes any internal caches (e.g. async loading) that would be broken by simply renaming the object.
```

<a id="sym-1257148"></a>

## FPackageIndex::FPackageIndex

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 55 · function

```
UE_FORCEINLINE_HINT FPackageIndex::FPackageIndex(int32 InIndex)
```

Границы Ctags · строки 55–59

```
57 Пустое тело функции.
```

<a id="sym-1257149"></a>

## FPackageIndex::FPackageIndex

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 62 · function

```
UE_FORCEINLINE_HINT FPackageIndex::FPackageIndex()
```

Границы Ctags · строки 62–66

```
64 Пустое тело функции.
```

<a id="sym-1257150"></a>

## FPackageIndex::IsImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 68 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::IsImport() const
```

Результат определяет оператор < для левого операнда Index и правого операнда 0.

AST · строки 68–71

```
70 Возвращает Index < 0
```

<a id="sym-1257151"></a>

## FPackageIndex::IsExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 73 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::IsExport() const
```

Результат определяет оператор > для левого операнда Index и правого операнда 0.

AST · строки 73–76

```
75 Возвращает Index > 0
```

<a id="sym-1257152"></a>

## FPackageIndex::IsNull

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::IsNull() const
```

Результат определяет оператор == для левого операнда Index и правого операнда 0.

AST · строки 78–81

```
80 Возвращает Index == 0
```

<a id="sym-1257153"></a>

## FPackageIndex::ToImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 83 · function

```
int32 FPackageIndex::ToImport() const
```

AST · строки 83–87

```
85 Вызывает check(IsImport())
86 Возвращает -Index - 1
```

<a id="sym-1257154"></a>

## FPackageIndex::ToExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 89 · function

```
int32 FPackageIndex::ToExport() const
```

AST · строки 89–93

```
91 Вызывает check(IsExport())
92 Возвращает Index - 1
```

<a id="sym-1257155"></a>

## FPackageIndex::ForDebugging

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 95 · function

```
UE_FORCEINLINE_HINT int32 FPackageIndex::ForDebugging() const
```

AST · строки 95–98

```
97 Возвращает Index
```

<a id="sym-1257156"></a>

## FPackageIndex::FromImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 101 · function

```
FPackageIndex FPackageIndex::FromImport(int32 ImportIndex)
```

AST · строки 101–105

```
103 Вызывает check(ImportIndex >= 0)
104 Возвращает FPackageIndex(-ImportIndex - 1)
```

<a id="sym-1257157"></a>

## FPackageIndex::FromExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 107 · function

```
FPackageIndex FPackageIndex::FromExport(int32 ExportIndex)
```

AST · строки 107–111

```
109 Вызывает check(ExportIndex >= 0)
110 Возвращает FPackageIndex(ExportIndex + 1)
```

<a id="sym-1257158"></a>

## FPackageIndex::operator ==

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 114 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::operator ==(const FPackageIndex & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 114–117

```
116 Возвращает Index == Other.Index
```

<a id="sym-1257159"></a>

## FPackageIndex::operator !=

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 119 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::operator !=(const FPackageIndex & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 119–122

```
121 Возвращает Index != Other.Index
```

<a id="sym-1257160"></a>

## FPackageIndex::operator <

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 125 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::operator <(const FPackageIndex & Other) const
```

Результат определяет оператор < для левого операнда Index и правого операнда Other.Index.

AST · строки 125–128

```
127 Возвращает Index < Other.Index
```

<a id="sym-1257161"></a>

## FPackageIndex::operator >

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 129 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::operator >(const FPackageIndex & Other) const
```

Результат определяет оператор > для левого операнда Index и правого операнда Other.Index.

AST · строки 129–132

```
131 Возвращает Index > Other.Index
```

<a id="sym-1257162"></a>

## FPackageIndex::operator <=

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 133 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::operator <=(const FPackageIndex & Other) const
```

Результат определяет оператор <= для левого операнда Index и правого операнда Other.Index.

AST · строки 133–136

```
135 Возвращает Index <= Other.Index
```

<a id="sym-1257163"></a>

## FPackageIndex::operator >=

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 137 · function

```
UE_FORCEINLINE_HINT bool FPackageIndex::operator >=(const FPackageIndex & Other) const
```

Результат определяет оператор >= для левого операнда Index и правого операнда Other.Index.

AST · строки 137–140

```
139 Возвращает Index >= Other.Index
```

<a id="sym-1257164"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 147 · function

```
FArchive & operator <<(FArchive & Ar,FPackageIndex & Value)
```

Границы Ctags · строки 147–151

```
149 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Value
150 Возвращает Ar
```

<a id="sym-1257165"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 159 · function

```
UE_FORCEINLINE_HINT void operator <<(FStructuredArchive::FSlot Slot,FPackageIndex & Value)
```

AST · строки 159–162

```
161 Операция — Slot << Value.Index
```

<a id="sym-1257166"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 164 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FPackageIndex & In)
```

Возвращает результат uint32 с аргументами In.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает uint32(In.Index)
```

<a id="sym-1257167"></a>

## LexToString

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 175 · function

```
FString LexToString(const FPackageIndex & Value)
```

Возвращает результат FString::FromInt с аргументами Value.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FString::FromInt(Value.Index)
```

<a id="sym-1257168"></a>

## LexFromString

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 180 · function

```
void LexFromString(FPackageIndex & Value,const TCHAR * String)
```

AST · строки 180–183

```
182 Записывает в Value.Index значение FCString::Atoi(String)
```

<a id="sym-1257169"></a>

## FObjectResource::FObjectResource

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 214 · prototype

```
FObjectResource::FObjectResource()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244886)

<a id="sym-1257170"></a>

## FObjectResource::FObjectResource

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 215 · prototype

```
FObjectResource::FObjectResource(UObject * InObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244887)

<a id="sym-1257171"></a>

## FObjectExport::FObjectExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 378 · prototype

```
FObjectExport::FObjectExport()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244888)

Комментарий исходника

```
Constructors
```

<a id="sym-1257172"></a>

## FObjectExport::FObjectExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 379 · prototype

```
FObjectExport::FObjectExport(UObject * InObject,bool bInNotAlwaysLoadedForEditorGame=true)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244889)

<a id="sym-1257173"></a>

## FObjectExport::FObjectExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 383 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FObjectExport::FObjectExport(FObjectExport &&)
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257174"></a>

## FObjectExport::FObjectExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 384 · prototype

```
FObjectExport::FObjectExport(const FObjectExport &)
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257175"></a>

## FObjectExport::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 385 · prototype

```
FObjectExport & FObjectExport::operator =(FObjectExport &&)
```

Явное объявление · строки 385–385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257176"></a>

## FObjectExport::operator =

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 386 · prototype

```
FObjectExport & FObjectExport::operator =(const FObjectExport &)
```

Явное объявление · строки 386–386

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257177"></a>

## FObjectExport::ResetObject

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 390 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FObjectExport::ResetObject()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244890)

Комментарий исходника

```
Resets the stored Object and any transient flags
```

<a id="sym-1257178"></a>

## FObjectTextExport::FObjectTextExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 410 · function

```
FObjectTextExport::FObjectTextExport(FObjectExport & InExport,UObject * InOuter)
```

AST · строки 410–414

```
411 Инициализирует — : Export(InExport) , Outer(InOuter)
413 Пустое тело функции.
```

<a id="sym-1257179"></a>

## FObjectImport::FObjectImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 490 · prototype

```
FObjectImport::FObjectImport()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244894)

Комментарий исходника

```
Constructors
```

<a id="sym-1257180"></a>

## FObjectImport::FObjectImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 491 · prototype

```
FObjectImport::FObjectImport(UObject * InObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244895)

<a id="sym-1257181"></a>

## FObjectImport::FObjectImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 492 · prototype

```
FObjectImport::FObjectImport(UObject * InObject,UClass * InClass)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244896)

<a id="sym-1257182"></a>

## FObjectImport::HasPackageName

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 498 · function

```
bool FObjectImport::HasPackageName() const
```

AST · строки 498–501

```
500 Возвращает !PackageName.IsNone()
```

<a id="sym-1257183"></a>

## FObjectImport::GetPackageName

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 507 · function

```
FName FObjectImport::GetPackageName() const
```

AST · строки 507–510

```
509 Возвращает PackageName
```

<a id="sym-1257184"></a>

## FObjectImport::SetPackageName

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 516 · function

```
void FObjectImport::SetPackageName(FName InPackageName)
```

Выполняет присваивание PackageName из InPackageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 516–519

```
518 Записывает в PackageName значение InPackageName
```

<a id="sym-1257185"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 537 · prototype

```
ENUM_CLASS_FLAGS(EObjectDataResourceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1257186"></a>

## FObjectDataResource::Serialize

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 570 · prototype

```
FArchive & FObjectDataResource::Serialize(FArchive & Ar,TArray<FObjectDataResource> & DataResources)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244899)

Комментарий исходника

```
I/O functions.
```

<a id="sym-1257187"></a>

## FObjectDataResource::Serialize

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 571 · prototype

```
void FObjectDataResource::Serialize(FStructuredArchive::FSlot Slot,TArray<FObjectDataResource> & DataResources)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244900)

<a id="sym-1257188"></a>

## FCellExport::FCellExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 607 · prototype

```
FCellExport::FCellExport()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244902)

<a id="sym-1257189"></a>

## FCellExport::FCellExport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 609 · prototype

```
FCellExport::FCellExport(Verse::VCell * InCell)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244903)

<a id="sym-1257190"></a>

## FCellImport::FCellImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 623 · prototype

```
FCellImport::FCellImport()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244906)

<a id="sym-1257191"></a>

## FCellImport::FCellImport

Source/Runtime/CoreUObject/Public/UObject/ObjectResource.h, строка 624 · prototype

```
FCellImport::FCellImport(Verse::VCell * InCell)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244907)

<a id="sym-1257192"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 71 · prototype

```
FObjectSaveContextData::FObjectSaveContextData()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247420)

<a id="sym-1257193"></a>

## FObjectSaveContextData::~FObjectSaveContextData

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 72 · prototype

```
FObjectSaveContextData::~FObjectSaveContextData()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247421)

<a id="sym-1257194"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 73 · prototype

```
FObjectSaveContextData::FObjectSaveContextData(const FObjectSaveContextData & Other)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247422)

<a id="sym-1257195"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 74 · prototype

```
FObjectSaveContextData::FObjectSaveContextData(FObjectSaveContextData && Other)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247423)

<a id="sym-1257196"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 77 · prototype

```
FObjectSaveContextData::FObjectSaveContextData(UPackage * Package,const ITargetPlatform * InTargetPlatform,const TCHAR * InTargetFilename,uint32 InSaveFlags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247424)

Комментарий исходника

```
Standard constructor; calculates derived fields from the given externally-specified fields.
```

<a id="sym-1257197"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 78 · prototype

```
FObjectSaveContextData::FObjectSaveContextData(UPackage * Package,const ITargetPlatform * InTargetPlatform,const FPackagePath & TargetPath,uint32 InSaveFlags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247425)

<a id="sym-1257198"></a>

## FObjectSaveContextData::Set

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 81 · prototype

```
void FObjectSaveContextData::Set(UPackage * Package,const ITargetPlatform * InTargetPlatform,const TCHAR * InTargetFilename,uint32 InSaveFlags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247437)

Комментарий исходника

```
Set the fields set by the standard constructor.
```

<a id="sym-1257199"></a>

## FObjectSaveContextData::Set

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 82 · prototype

```
void FObjectSaveContextData::Set(UPackage * Package,const ITargetPlatform * InTargetPlatform,const FPackagePath & TargetPath,uint32 InSaveFlags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247438)

<a id="sym-1257200"></a>

## FObjectSaveContextData::AddSaveOverride

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 87 · function

```
void FObjectSaveContextData::AddSaveOverride(UObject * Target,FObjectSaveOverride InOverride)
```

AST · строки 87–97

```
89 Если (FObjectSaveOverride* MatchingSaveOverride = SaveOverrides.Find(Target))
91   Вызывает MatchingSaveOverride->Merge(InOverride)
93 Иначе
95   Вызывает SaveOverrides.Add(Target, MoveTemp(InOverride))
```

<a id="sym-1257201"></a>

## FObjectCollectSaveOverridesContext::FObjectCollectSaveOverridesContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 195 · function

```
FObjectCollectSaveOverridesContext::FObjectCollectSaveOverridesContext(FObjectSaveContextData & InData)
```

AST · строки 195–199

```
196 Инициализирует — : Data(InData)
197 Пустое тело функции.
```

<a id="sym-1257202"></a>

## FObjectCollectSaveOverridesContext::FObjectCollectSaveOverridesContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 201 · function

```
FObjectCollectSaveOverridesContext::FObjectCollectSaveOverridesContext(const FObjectCollectSaveOverridesContext & Other)
```

AST · строки 201–205

```
202 Инициализирует — : Data(Other.Data)
203 Пустое тело функции.
```

<a id="sym-1257203"></a>

## FObjectCollectSaveOverridesContext::IsCooking

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 208 · function

```
bool FObjectCollectSaveOverridesContext::IsCooking() const
```

Результат определяет оператор != для левого операнда Data.TargetPlatform и правого операнда nullptr.

AST · строки 208–208

```
208 Возвращает Data.TargetPlatform != nullptr
```

<a id="sym-1257204"></a>

## FObjectCollectSaveOverridesContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 211 · function

```
const ITargetPlatform * FObjectCollectSaveOverridesContext::GetTargetPlatform() const
```

AST · строки 211–211

```
211 Возвращает Data.TargetPlatform
```

<a id="sym-1257205"></a>

## FObjectCollectSaveOverridesContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 213 · function

```
bool FObjectCollectSaveOverridesContext::IsCookByTheBook() const
```

AST · строки 213–213

```
213 Возвращает GetCookType() == UE::Cook::ECookType::ByTheBook
```

<a id="sym-1257206"></a>

## FObjectCollectSaveOverridesContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 214 · function

```
bool FObjectCollectSaveOverridesContext::IsCookOnTheFly() const
```

AST · строки 214–214

```
214 Возвращает GetCookType() == UE::Cook::ECookType::OnTheFly
```

<a id="sym-1257207"></a>

## FObjectCollectSaveOverridesContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 215 · function

```
bool FObjectCollectSaveOverridesContext::IsCookTypeUnknown() const
```

AST · строки 215–215

```
215 Возвращает GetCookType() == UE::Cook::ECookType::Unknown
```

<a id="sym-1257208"></a>

## FObjectCollectSaveOverridesContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 216 · function

```
UE::Cook::ECookType FObjectCollectSaveOverridesContext::GetCookType() const
```

AST · строки 216–216

```
216 Возвращает Data.CookType
```

<a id="sym-1257209"></a>

## FObjectCollectSaveOverridesContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 217 · function

```
UE::Cook::ECookingDLC FObjectCollectSaveOverridesContext::GetCookingDLC() const
```

AST · строки 217–217

```
217 Возвращает Data.CookingDLC
```

<a id="sym-1257210"></a>

## FObjectCollectSaveOverridesContext::IsProceduralSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 224 · function

```
bool FObjectCollectSaveOverridesContext::IsProceduralSave() const
```

AST · строки 224–224

```
224 Возвращает Data.bProceduralSave
```

<a id="sym-1257211"></a>

## FObjectCollectSaveOverridesContext::GetSaveFlags

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 227 · function

```
uint32 FObjectCollectSaveOverridesContext::GetSaveFlags() const
```

AST · строки 227–227

```
227 Возвращает Data.SaveFlags
```

<a id="sym-1257212"></a>

## FObjectCollectSaveOverridesContext::AddSaveOverride

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 232 · function

```
void FObjectCollectSaveOverridesContext::AddSaveOverride(UObject * Target,FObjectSaveOverride InOverride)
```

AST · строки 232–235

```
234 Вызывает Data.AddSaveOverride(Target, MoveTemp(InOverride))
```

<a id="sym-1257213"></a>

## FObjectPreSaveContext::FObjectPreSaveContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 246 · function

```
FObjectPreSaveContext::FObjectPreSaveContext(FObjectSaveContextData & InData)
```

AST · строки 246–250

```
247 Инициализирует — : Data(InData)
249 Операция — ++Data.NumRefPasses
```

<a id="sym-1257214"></a>

## FObjectPreSaveContext::FObjectPreSaveContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 252 · function

```
FObjectPreSaveContext::FObjectPreSaveContext(const FObjectPreSaveContext & Other)
```

AST · строки 252–256

```
253 Инициализирует — : Data(Other.Data)
255 Операция — ++Data.NumRefPasses
```

<a id="sym-1257215"></a>

## FObjectPreSaveContext::GetTargetFilename

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 263 · function

```
const TCHAR * FObjectPreSaveContext::GetTargetFilename() const
```

AST · строки 263–263

```
263 Возвращает *Data.TargetFilename
```

<a id="sym-1257216"></a>

## FObjectPreSaveContext::IsCooking

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 266 · function

```
bool FObjectPreSaveContext::IsCooking() const
```

Результат определяет оператор != для левого операнда Data.TargetPlatform и правого операнда nullptr.

AST · строки 266–266

```
266 Возвращает Data.TargetPlatform != nullptr
```

<a id="sym-1257217"></a>

## FObjectPreSaveContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 269 · function

```
const ITargetPlatform * FObjectPreSaveContext::GetTargetPlatform() const
```

AST · строки 269–269

```
269 Возвращает Data.TargetPlatform
```

<a id="sym-1257218"></a>

## FObjectPreSaveContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 271 · function

```
bool FObjectPreSaveContext::IsCookByTheBook() const
```

AST · строки 271–271

```
271 Возвращает GetCookType() == UE::Cook::ECookType::ByTheBook
```

<a id="sym-1257219"></a>

## FObjectPreSaveContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 272 · function

```
bool FObjectPreSaveContext::IsCookOnTheFly() const
```

AST · строки 272–272

```
272 Возвращает GetCookType() == UE::Cook::ECookType::OnTheFly
```

<a id="sym-1257220"></a>

## FObjectPreSaveContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 273 · function

```
bool FObjectPreSaveContext::IsCookTypeUnknown() const
```

AST · строки 273–273

```
273 Возвращает GetCookType() == UE::Cook::ECookType::Unknown
```

<a id="sym-1257221"></a>

## FObjectPreSaveContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 274 · function

```
UE::Cook::ECookType FObjectPreSaveContext::GetCookType() const
```

AST · строки 274–274

```
274 Возвращает Data.CookType
```

<a id="sym-1257222"></a>

## FObjectPreSaveContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 275 · function

```
UE::Cook::ECookingDLC FObjectPreSaveContext::GetCookingDLC() const
```

AST · строки 275–275

```
275 Возвращает Data.CookingDLC
```

<a id="sym-1257223"></a>

## FObjectPreSaveContext::GetPhase

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 278 · function

```
EObjectSaveContextPhase FObjectPreSaveContext::GetPhase() const
```

AST · строки 278–278

```
278 Возвращает Data.ObjectSaveContextPhase
```

<a id="sym-1257224"></a>

## FObjectPreSaveContext::IsDeterminismDebug

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 285 · prototype

```
bool FObjectPreSaveContext::IsDeterminismDebug() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247427)

Комментарий исходника

```
Applicable only to cook saves: True if the SavePackage call should write extra debug data for debugging
cook determinism or incremental cook issues.
```

<a id="sym-1257225"></a>

## FObjectPreSaveContext::RegisterDeterminismHelper

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 290 · prototype

```
void FObjectPreSaveContext::RegisterDeterminismHelper(const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247428)

Комментарий исходника

```
Ignored unless IsDeterminismDebug()=true. An object should call this function to register
their callback class for adding determinism diagnostics the package save.
```

<a id="sym-1257226"></a>

## FObjectPreSaveContext::IsProceduralSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 298 · function

```
bool FObjectPreSaveContext::IsProceduralSave() const
```

AST · строки 298–298

```
298 Возвращает Data.bProceduralSave
```

<a id="sym-1257227"></a>

## FObjectPreSaveContext::IsFromAutoSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 303 · function

```
bool FObjectPreSaveContext::IsFromAutoSave() const
```

AST · строки 303–303

```
303 Возвращает (Data.SaveFlags & SAVE_FromAutosave) != 0
```

<a id="sym-1257228"></a>

## FObjectPreSaveContext::IsUpdatingLoadedPath

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 309 · function

```
bool FObjectPreSaveContext::IsUpdatingLoadedPath() const
```

AST · строки 309–309

```
309 Возвращает Data.bUpdatingLoadedPath
```

<a id="sym-1257229"></a>

## FObjectPreSaveContext::GetSaveFlags

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 312 · function

```
uint32 FObjectPreSaveContext::GetSaveFlags() const
```

AST · строки 312–312

```
312 Возвращает Data.SaveFlags
```

<a id="sym-1257230"></a>

## FObjectPreSaveContext::IsFirstConcurrentSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 318 · function

```
bool FObjectPreSaveContext::IsFirstConcurrentSave() const
```

AST · строки 318–318

```
318 Возвращает Data.bOuterConcurrentSave
```

<a id="sym-1257231"></a>

## FObjectSavePackageSerializeContext::FObjectSavePackageSerializeContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 329 · function

```
FObjectSavePackageSerializeContext::FObjectSavePackageSerializeContext(FObjectSaveContextData & InData)
```

AST · строки 329–332

```
330 Инициализирует — : Data(InData)
331 Пустое тело функции.
```

<a id="sym-1257232"></a>

## FObjectSavePackageSerializeContext::FObjectSavePackageSerializeContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 334 · function

```
FObjectSavePackageSerializeContext::FObjectSavePackageSerializeContext(const FObjectSavePackageSerializeContext & Other)
```

AST · строки 334–337

```
335 Инициализирует — : Data(Other.Data)
336 Пустое тело функции.
```

<a id="sym-1257233"></a>

## FObjectSavePackageSerializeContext::GetTargetFilename

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 344 · function

```
const TCHAR * FObjectSavePackageSerializeContext::GetTargetFilename() const
```

AST · строки 344–344

```
344 Возвращает *Data.TargetFilename
```

<a id="sym-1257234"></a>

## FObjectSavePackageSerializeContext::IsCooking

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 347 · function

```
bool FObjectSavePackageSerializeContext::IsCooking() const
```

Результат определяет оператор != для левого операнда Data.TargetPlatform и правого операнда nullptr.

AST · строки 347–347

```
347 Возвращает Data.TargetPlatform != nullptr
```

<a id="sym-1257235"></a>

## FObjectSavePackageSerializeContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 350 · function

```
const ITargetPlatform * FObjectSavePackageSerializeContext::GetTargetPlatform() const
```

AST · строки 350–350

```
350 Возвращает Data.TargetPlatform
```

<a id="sym-1257236"></a>

## FObjectSavePackageSerializeContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 352 · function

```
bool FObjectSavePackageSerializeContext::IsCookByTheBook() const
```

AST · строки 352–352

```
352 Возвращает GetCookType() == UE::Cook::ECookType::ByTheBook
```

<a id="sym-1257237"></a>

## FObjectSavePackageSerializeContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 353 · function

```
bool FObjectSavePackageSerializeContext::IsCookOnTheFly() const
```

AST · строки 353–353

```
353 Возвращает GetCookType() == UE::Cook::ECookType::OnTheFly
```

<a id="sym-1257238"></a>

## FObjectSavePackageSerializeContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 354 · function

```
bool FObjectSavePackageSerializeContext::IsCookTypeUnknown() const
```

AST · строки 354–354

```
354 Возвращает GetCookType() == UE::Cook::ECookType::Unknown
```

<a id="sym-1257239"></a>

## FObjectSavePackageSerializeContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 355 · function

```
UE::Cook::ECookType FObjectSavePackageSerializeContext::GetCookType() const
```

AST · строки 355–355

```
355 Возвращает Data.CookType
```

<a id="sym-1257240"></a>

## FObjectSavePackageSerializeContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 356 · function

```
UE::Cook::ECookingDLC FObjectSavePackageSerializeContext::GetCookingDLC() const
```

AST · строки 356–356

```
356 Возвращает Data.CookingDLC
```

<a id="sym-1257241"></a>

## FObjectSavePackageSerializeContext::GetPhase

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 359 · function

```
EObjectSaveContextPhase FObjectSavePackageSerializeContext::GetPhase() const
```

AST · строки 359–359

```
359 Возвращает Data.ObjectSaveContextPhase
```

<a id="sym-1257242"></a>

## FObjectSavePackageSerializeContext::IsHarvestingCookDependencies

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 367 · prototype

```
bool FObjectSavePackageSerializeContext::IsHarvestingCookDependencies() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247429)

Комментарий исходника

```
Return true if the archive is listening to AddCookLoadDependency and AddCookRuntimeDependency
calls. If it returns true, objects must add their dependencies, failing to do so will cause
false positive incremental skips.
```

<a id="sym-1257243"></a>

## FObjectSavePackageSerializeContext::AddCookLoadDependency

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 377 · prototype

```
void FObjectSavePackageSerializeContext::AddCookLoadDependency(UE::Cook::FCookDependency BuildDependency)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247430)

Комментарий исходника

```
Add the given FCookDependency to the build dependencies for the package being cook-saved. Incremental cooks will
invalidate the package and recook it if the CookDependency changes. Other packages that incorporate the loaded
data of the package into their own cooked results will also be recooked if this build dependency changes.
Calling this function during editor save (rather than cook save) has another meaning. It is ignored for
FCookDependency of type other than FCookDependency::Package, but for FCookDependency::Package it identifies
a reference that propagates chunk management in the AssetRegistry, but does not cause its target to be cooked.
```

<a id="sym-1257244"></a>

## FObjectSavePackageSerializeContext::AddCookSaveDependency

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 383 · prototype

```
void FObjectSavePackageSerializeContext::AddCookSaveDependency(UE::Cook::FCookDependency BuildDependency)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247431)

Комментарий исходника

```
Add the given FCookDependency to the build dependencies for the package being cook-saved. Incremental cooks will
invalidate the package and recook it if the CookDependency changes.
```

<a id="sym-1257245"></a>

## FObjectSavePackageSerializeContext::AddCookRuntimeDependency

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 389 · prototype

```
void FObjectSavePackageSerializeContext::AddCookRuntimeDependency(FSoftObjectPath Dependency)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247432)

Комментарий исходника

```
Add the given UObject's package as a runtime dependency for the package being cook-saved. It will
be cooked for the current platform even if it is not otherwise referenced, and even if the object
being PreSaved does not end up saving into the package's exports for the current platform.
```

<a id="sym-1257246"></a>

## FObjectSavePackageSerializeContext::HarvestCookRuntimeDependencies

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 391 · prototype

```
void FObjectSavePackageSerializeContext::HarvestCookRuntimeDependencies(UObject * HarvestReferencesFrom)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247433)

Комментарий исходника

```
Serialize an object to find all packages that it references, and AddCookRuntimeDependency for each one.
```

<a id="sym-1257247"></a>

## FObjectSavePackageSerializeContext::IsDeterminismDebug

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 397 · prototype

```
bool FObjectSavePackageSerializeContext::IsDeterminismDebug() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247434)

Комментарий исходника

```
Applicable only to cook saves: True if the SavePackage call should write extra debug data for debugging
cook determinism or incremental cook issues.
```

<a id="sym-1257248"></a>

## FObjectSavePackageSerializeContext::RegisterDeterminismHelper

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 402 · prototype

```
void FObjectSavePackageSerializeContext::RegisterDeterminismHelper(const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247435)

Комментарий исходника

```
Ignored unless IsDeterminismDebug()=true. An object should call this function to register
their callback class for adding determinism diagnostics the package save.
```

<a id="sym-1257249"></a>

## FObjectSavePackageSerializeContext::RequestPostSaveSerialization

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 404 · prototype

```
void FObjectSavePackageSerializeContext::RequestPostSaveSerialization()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247436)

Комментарий исходника

```
Called during the Harvest phase when the current object need to call Serialize again during the PostSave phase.
```

<a id="sym-1257250"></a>

## FObjectSavePackageSerializeContext::IsProceduralSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 412 · function

```
bool FObjectSavePackageSerializeContext::IsProceduralSave() const
```

AST · строки 412–412

```
412 Возвращает Data.bProceduralSave
```

<a id="sym-1257251"></a>

## FObjectSavePackageSerializeContext::IsFromAutoSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 417 · function

```
bool FObjectSavePackageSerializeContext::IsFromAutoSave() const
```

AST · строки 417–417

```
417 Возвращает (Data.SaveFlags & SAVE_FromAutosave) != 0
```

<a id="sym-1257252"></a>

## FObjectSavePackageSerializeContext::IsUpdatingLoadedPath

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 423 · function

```
bool FObjectSavePackageSerializeContext::IsUpdatingLoadedPath() const
```

AST · строки 423–423

```
423 Возвращает Data.bUpdatingLoadedPath
```

<a id="sym-1257253"></a>

## FObjectSavePackageSerializeContext::GetSaveFlags

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 426 · function

```
uint32 FObjectSavePackageSerializeContext::GetSaveFlags() const
```

AST · строки 426–426

```
426 Возвращает Data.SaveFlags
```

<a id="sym-1257254"></a>

## FObjectSavePackageSerializeContext::IsFirstConcurrentSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 432 · function

```
bool FObjectSavePackageSerializeContext::IsFirstConcurrentSave() const
```

AST · строки 432–432

```
432 Возвращает Data.bOuterConcurrentSave
```

<a id="sym-1257255"></a>

## FObjectPostSaveContext::FObjectPostSaveContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 442 · function

```
FObjectPostSaveContext::FObjectPostSaveContext(FObjectSaveContextData & InData)
```

AST · строки 442–446

```
443 Инициализирует — : Data(InData)
445 Операция — ++Data.NumRefPasses
```

<a id="sym-1257256"></a>

## FObjectPostSaveContext::FObjectPostSaveContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 448 · function

```
FObjectPostSaveContext::FObjectPostSaveContext(const FObjectPostSaveContext & Other)
```

AST · строки 448–452

```
449 Инициализирует — : Data(Other.Data)
451 Операция — ++Data.NumRefPasses
```

<a id="sym-1257257"></a>

## FObjectPostSaveContext::GetTargetFilename

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 459 · function

```
const TCHAR * FObjectPostSaveContext::GetTargetFilename() const
```

AST · строки 459–459

```
459 Возвращает *Data.TargetFilename
```

<a id="sym-1257258"></a>

## FObjectPostSaveContext::IsCooking

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 462 · function

```
bool FObjectPostSaveContext::IsCooking() const
```

Результат определяет оператор != для левого операнда Data.TargetPlatform и правого операнда nullptr.

AST · строки 462–462

```
462 Возвращает Data.TargetPlatform != nullptr
```

<a id="sym-1257259"></a>

## FObjectPostSaveContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 465 · function

```
const ITargetPlatform * FObjectPostSaveContext::GetTargetPlatform() const
```

AST · строки 465–465

```
465 Возвращает Data.TargetPlatform
```

<a id="sym-1257260"></a>

## FObjectPostSaveContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 467 · function

```
bool FObjectPostSaveContext::IsCookByTheBook() const
```

AST · строки 467–467

```
467 Возвращает GetCookType() == UE::Cook::ECookType::ByTheBook
```

<a id="sym-1257261"></a>

## FObjectPostSaveContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 468 · function

```
bool FObjectPostSaveContext::IsCookOnTheFly() const
```

AST · строки 468–468

```
468 Возвращает GetCookType() == UE::Cook::ECookType::OnTheFly
```

<a id="sym-1257262"></a>

## FObjectPostSaveContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 469 · function

```
bool FObjectPostSaveContext::IsCookTypeUnknown() const
```

AST · строки 469–469

```
469 Возвращает GetCookType() == UE::Cook::ECookType::Unknown
```

<a id="sym-1257263"></a>

## FObjectPostSaveContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 470 · function

```
UE::Cook::ECookType FObjectPostSaveContext::GetCookType() const
```

AST · строки 470–470

```
470 Возвращает Data.CookType
```

<a id="sym-1257264"></a>

## FObjectPostSaveContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 471 · function

```
UE::Cook::ECookingDLC FObjectPostSaveContext::GetCookingDLC() const
```

AST · строки 471–471

```
471 Возвращает Data.CookingDLC
```

<a id="sym-1257265"></a>

## FObjectPostSaveContext::IsProceduralSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 478 · function

```
bool FObjectPostSaveContext::IsProceduralSave() const
```

AST · строки 478–478

```
478 Возвращает Data.bProceduralSave
```

<a id="sym-1257266"></a>

## FObjectPostSaveContext::IsFromAutoSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 483 · function

```
bool FObjectPostSaveContext::IsFromAutoSave() const
```

AST · строки 483–483

```
483 Возвращает (Data.SaveFlags & SAVE_FromAutosave) != 0
```

<a id="sym-1257267"></a>

## FObjectPostSaveContext::IsUpdatingLoadedPath

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 489 · function

```
bool FObjectPostSaveContext::IsUpdatingLoadedPath() const
```

AST · строки 489–489

```
489 Возвращает Data.bUpdatingLoadedPath
```

<a id="sym-1257268"></a>

## FObjectPostSaveContext::GetSaveFlags

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 492 · function

```
uint32 FObjectPostSaveContext::GetSaveFlags() const
```

AST · строки 492–492

```
492 Возвращает Data.SaveFlags
```

<a id="sym-1257269"></a>

## FObjectPostSaveContext::GetOriginalPackageFlags

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 495 · function

```
uint32 FObjectPostSaveContext::GetOriginalPackageFlags() const
```

AST · строки 495–495

```
495 Возвращает Data.OriginalPackageFlags
```

<a id="sym-1257270"></a>

## FObjectPostSaveContext::SaveSucceeded

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 498 · function

```
bool FObjectPostSaveContext::SaveSucceeded() const
```

AST · строки 498–498

```
498 Возвращает Data.bSaveSucceeded
```

<a id="sym-1257271"></a>

## FObjectPostSaveContext::IsLastConcurrentSave

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 504 · function

```
bool FObjectPostSaveContext::IsLastConcurrentSave() const
```

AST · строки 504–504

```
504 Возвращает Data.bOuterConcurrentSave
```

<a id="sym-1257272"></a>

## FObjectPostSaveContext::GetPhase

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 507 · function

```
EObjectSaveContextPhase FObjectPostSaveContext::GetPhase() const
```

AST · строки 507–507

```
507 Возвращает Data.ObjectSaveContextPhase
```

<a id="sym-1257273"></a>

## FObjectPreSaveRootContext::FObjectPreSaveRootContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 518 · function

```
FObjectPreSaveRootContext::FObjectPreSaveRootContext(FObjectSaveContextData & InData)
```

AST · строки 518–521

```
519 Инициализирует — : FObjectPreSaveContext(InData)
520 Пустое тело функции.
```

<a id="sym-1257274"></a>

## FObjectPreSaveRootContext::FObjectPreSaveRootContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 523 · function

```
FObjectPreSaveRootContext::FObjectPreSaveRootContext(const FObjectPreSaveRootContext & Other)
```

AST · строки 523–526

```
524 Инициализирует — : FObjectPreSaveContext(Other.Data)
525 Пустое тело функции.
```

<a id="sym-1257275"></a>

## FObjectPreSaveRootContext::SetCleanupRequired

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 529 · function

```
void FObjectPreSaveRootContext::SetCleanupRequired(bool bCleanupRequired)
```

Выполняет присваивание Data.bCleanupRequired из bCleanupRequired. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 529–529

```
529 Записывает в Data.bCleanupRequired значение bCleanupRequired
```

<a id="sym-1257276"></a>

## FObjectPostSaveRootContext::FObjectPostSaveRootContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 537 · function

```
FObjectPostSaveRootContext::FObjectPostSaveRootContext(FObjectSaveContextData & InData)
```

AST · строки 537–540

```
538 Инициализирует — : FObjectPostSaveContext(InData)
539 Пустое тело функции.
```

<a id="sym-1257277"></a>

## FObjectPostSaveRootContext::FObjectPostSaveRootContext

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 542 · function

```
FObjectPostSaveRootContext::FObjectPostSaveRootContext(const FObjectPostSaveRootContext & Other)
```

AST · строки 542–545

```
543 Инициализирует — : FObjectPostSaveContext(Other.Data)
544 Пустое тело функции.
```

<a id="sym-1257278"></a>

## FObjectPostSaveRootContext::IsCleanupRequired

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveContext.h, строка 548 · function

```
bool FObjectPostSaveRootContext::IsCleanupRequired() const
```

AST · строки 548–548

```
548 Возвращает Data.bCleanupRequired
```

<a id="sym-1257279"></a>

## FPropertySaveOverride::Merge

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveOverride.h, строка 16 · function

```
void FPropertySaveOverride::Merge(const FPropertySaveOverride & Other)
```

AST · строки 16–20

```
18 Вызывает checkf(PropertyPath == Other.PropertyPath, TEXT("Merge called with an unrelated FPropertySaveOverride!"))
19 Обновляет bMarkTransient операцией |= с Other.bMarkTransient
```

<a id="sym-1257280"></a>

## FObjectSaveOverride::Merge

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveOverride.h, строка 29 · function

```
void FObjectSaveOverride::Merge(const FObjectSaveOverride & Other)
```

AST · строки 29–51

```
31 Обновляет bForceTransient операцией |= с Other.bForceTransient
33 Если (PropOverrides.IsEmpty())
35   Записывает в PropOverrides значение Other.PropOverrides
37 Иначе
37   Если (!Other.PropOverrides.IsEmpty())
39     Перебор — for (const FPropertySaveOverride& OtherPropOverride : Other.PropOverrides)
41       Если (FPropertySaveOverride* MatchingPropOverride = PropOverrides.FindByPredicate([&OtherPropOverride](const FPropertySaveOverride& PropOverride) { return PropOverride.PropertyPath == OtherPropOverride.PropertyPath; }))
43         Вызывает MatchingPropOverride->Merge(OtherPropOverride)
45       Иначе
47         Вызывает PropOverrides.Add(OtherPropOverride)
```

<a id="sym-1257281"></a>

## FObjectSaveOverride::Merge::__anonfcee85a10102

Source/Runtime/CoreUObject/Public/UObject/ObjectSaveOverride.h, строка 41 · function

```
FObjectSaveOverride::Merge::__anonfcee85a10102(const FPropertySaveOverride& PropOverride)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [&OtherPropOverride]
41 Возвращает PropOverride.PropertyPath == OtherPropOverride.PropertyPath
```

<a id="sym-1257282"></a>

## UE::Trace::FUObjectTrace::IsCapturingSnapshot

Source/Runtime/CoreUObject/Public/UObject/ObjectTrace.h, строка 39 · function

```
bool UE::Trace::FUObjectTrace::IsCapturingSnapshot()
```

AST · строки 39–39

```
39 Возвращает bIsCapturingSnapshot
```

<a id="sym-1257283"></a>

## UE::Trace::FUObjectTrace::StartCapturingSnapshot

Source/Runtime/CoreUObject/Public/UObject/ObjectTrace.h, строка 40 · prototype

```
void UE::Trace::FUObjectTrace::StartCapturingSnapshot(EUObjectTraceFlags Options=EUObjectTraceFlags::None)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244937)

<a id="sym-1257284"></a>

## UE::Trace::FUObjectTrace::OutputBeginSnapshot

Source/Runtime/CoreUObject/Public/UObject/ObjectTrace.h, строка 41 · prototype

```
void UE::Trace::FUObjectTrace::OutputBeginSnapshot(EUObjectTraceFlags Options=EUObjectTraceFlags::None)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244938)

<a id="sym-1257285"></a>

## UE::Trace::FUObjectTrace::OutputEndSnapshot

Source/Runtime/CoreUObject/Public/UObject/ObjectTrace.h, строка 42 · prototype

```
void UE::Trace::FUObjectTrace::OutputEndSnapshot(EUObjectTraceFlags Options=EUObjectTraceFlags::None)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244939)

<a id="sym-1257286"></a>

## UE::Trace::FUObjectTrace::OutputObjectSpec

Source/Runtime/CoreUObject/Public/UObject/ObjectTrace.h, строка 43 · prototype

```
bool UE::Trace::FUObjectTrace::OutputObjectSpec(UObjectBase * Object,EUObjectTraceFlags Options=EUObjectTraceFlags::None)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244940)

<a id="sym-1257287"></a>

## UE::Trace::FUObjectTrace::OutputObjectRef

Source/Runtime/CoreUObject/Public/UObject/ObjectTrace.h, строка 44 · prototype

```
void UE::Trace::FUObjectTrace::OutputObjectRef(UObjectBase * Referencer,UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244941)

<a id="sym-1257288"></a>

## UE::GetAsyncLoadingInternalFlagsExclusion

Source/Runtime/CoreUObject/Public/UObject/ObjectVisibility.h, строка 10 · prototype

```
EInternalObjectFlags UE::GetAsyncLoadingInternalFlagsExclusion()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244942)

<a id="sym-1257289"></a>

## FOverriddenPropertyAnnotation::IsDefault

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 30 · function

```
bool FOverriddenPropertyAnnotation::IsDefault() const
```

AST · строки 30–33

```
32 Возвращает !OverriddenProperties.IsValid()
```

<a id="sym-1257290"></a>

## FOverridableManager::Get

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 65 · function

```
FOverridableManager & FOverridableManager::Get()
```

Границы Ctags с фрагментами · строки 65–69

```
67 Операция — checkf(OverridableManager, TEXT("Expected the overridable manager to be created.")) return *OverridableManager
```

<a id="sym-1257291"></a>

## FOverridableManager::TryGet

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 74 · function

```
FOverridableManager * FOverridableManager::TryGet()
```

AST · строки 74–77

```
76 Возвращает OverridableManager
```

<a id="sym-1257292"></a>

## FOverridableManager::Create

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 81 · prototype

```
void FOverridableManager::Create()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244943)

Комментарий исходника

```
@return the static instance managing the overridability
```

<a id="sym-1257293"></a>

## FOverridableManager::IsEnabled

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 87 · prototype

```
bool FOverridableManager::IsEnabled(TNotNull<const UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244944)

Комментарий исходника

```
Lookup if the for the specified object has overridable serialization enabled
@param Object to check against
@return true if it uses the overridable serialization
```

<a id="sym-1257294"></a>

## FOverridableManager::Enable

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 92 · prototype

```
void FOverridableManager::Enable(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244945)

Комментарий исходника

```
Sets on the specified object to use overridable serialization
@param Object to enable
```

<a id="sym-1257295"></a>

## FOverridableManager::Disable

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 98 · prototype

```
void FOverridableManager::Disable(TNotNull<UObject * > Object,bool bPropagateToSubObjects=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244946)

Комментарий исходника

```
Sets on the specified object to not use overridable serialization
@param Object to disable
@param bPropagateToSubObjects true if wants to propagate the disable to all subobjects
```

<a id="sym-1257296"></a>

## FOverridableManager::DisableInstancedSubObject

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 105 · prototype

```
void FOverridableManager::DisableInstancedSubObject(TNotNull<const UObject * > Object,TNotNull<UObject * > InstancedSubObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244947)

Комментарий исходника

```
Sets on the specified object to not use overridable serialization
Sets the specified instanced subobject to not use overridable serialization if it is really owned by the referencer
@param Object referencing this subobject
@param InstancedSubObject the sub object to override all its properties
```

<a id="sym-1257297"></a>

## FOverridableManager::InheritEnabledFrom

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 111 · prototype

```
void FOverridableManager::InheritEnabledFrom(TNotNull<UObject * > Object,const UObject * DefaultData)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244948)

Комментарий исходника

```
Inherit if the specified object should enable overridable serialization. It inherits it from either its default object or its outer.
@param Object to be inherited on
@param DefaultData its default object
```

<a id="sym-1257298"></a>

## FOverridableManager::NeedSubObjectTemplateInstantiation

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 116 · prototype

```
bool FOverridableManager::NeedSubObjectTemplateInstantiation(TNotNull<const UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244949)

Комментарий исходника

```
Return true if this object needs subobject template instantiation
@param Object to be querying about
```

<a id="sym-1257299"></a>

## FOverridableManager::GetOverriddenProperties

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 126 · function

```
auto FOverridableManager::GetOverriddenProperties(InputType && Object)
```

AST · строки 126–137

```
129 Если (std::is_convertible_v<InputType, TNotNull<UObject*>>)
131   Возвращает GetOverriddenPropertiesInternal(TNotNull<UObject*>(Object))
133 Иначе
135   Возвращает GetOverriddenPropertiesInternal(TNotNull<const UObject*>(Object))
```

<a id="sym-1257300"></a>

## FOverridableManager::RestoreOverrideOperation

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 147 · prototype

```
FOverriddenPropertySet * FOverridableManager::RestoreOverrideOperation(TNotNull<UObject * > Object,EOverriddenPropertyOperation Operation,const bool bNeedsSubobjectTemplateInstantiation,const bool bDontClearOverrides=false)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244952)

Комментарий исходника

```
Restore the override operation from a saved state on this object, and it will enable it if it wasn't already enabled
@note: It will not restore a Modified state has this will be done automatically when sub properties overrides are restored
@param Object to set the override operation on
@param Operation the override operation to set on the object
@param bNeedsSubobjectTemplateInstantiation set to true if it will need a sub object template instantiation during postload, false will not do it.
@param bDontClearOverrides set to true if you don't want to stomp any overrides that currently exist
@return the overridden properties of the object
```

<a id="sym-1257301"></a>

## FOverridableManager::RestoreOverrideState

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 154 · prototype

```
void FOverridableManager::RestoreOverrideState(TNotNull<const UObject * > OldObject,TNotNull<UObject * > NewObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244953)

Комментарий исходника

```
Restore some of the overridden state that is not necessarily restored by the CPFUO
(ex: bWasAdded come from the owner of the object and reinstantiating the object does not preserve it)
@param OldObject to old object to restore from the overridden state
@param NewObject the new object to restore to the overridden state
```

<a id="sym-1257302"></a>

## FOverridableManager::GetOverriddenState

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 165 · prototype

```
EOverriddenState FOverridableManager::GetOverriddenState(TNotNull<UObject * > Object,const TFunction<bool (TNotNull<const FProperty * >)> & ConsiderPropertyForOverriddenState=TFunction<bool (TNotNull<const FProperty * >)> (),const FPropertyVisitorPath & Path=FPropertyVisitorPath (),bool * bOutInheritedState=nullptr,bool bSkipAddedState=false,const TFunction<bool (TNotNull<const UObject * >)> & ConsiderSubObjectForOverriddenState={})
```

[Разбор связанной реализации](symbols-1245.md#sym-1244954)

Комментарий исходника

```
Retrieve the overridden state for the specified property of the specified object
@param Object to fetch the overridden properties
@param ConsiderPropertyForOverriddenState optional parameter to consider or not properties in the overridden state evaluation
@param Path to the property to know its overridden state, empty will return the object overridden state
@param bOutInheritedState optional parameter to know if the operation returned was inherited from a parent property
@param bSkipAddedState Set to True if the actual state should be determined instead of just returning "Added", if this object is added.
@param ConsiderSubObjectForOverriddenState Predicate to decide whether a given SubObject should be included in the state determination.
@return the overridden state if the object has overridable serialization enabled
```

<a id="sym-1257303"></a>

## FOverridableManager::OverrideAllObjectProperties

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 173 · prototype

```
void FOverridableManager::OverrideAllObjectProperties(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244957)

Комментарий исходника

```
Override the entire object properties and all its instanced subobjects
@param Object to override all it properties
```

<a id="sym-1257304"></a>

## FOverridableManager::ClearOverrides

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 178 · prototype

```
void FOverridableManager::ClearOverrides(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244964)

Комментарий исходника

```
Clears all the overrides on the specified object
@param Object to clear them on
```

<a id="sym-1257305"></a>

## FOverridableManager::ClearInstancedSubObjectOverrides

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 184 · prototype

```
void FOverridableManager::ClearInstancedSubObjectOverrides(TNotNull<const UObject * > Object,TNotNull<UObject * > InstancedSubObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244965)

Комментарий исходника

```
Clear all overrides of the specified instanced subobject if it is really owned by the referencer
@param Object referencing the subobject
@param InstancedSubObject to clear overrides on
```

<a id="sym-1257306"></a>

## FOverridableManager::PropagateClearOverridesToInstancedSubObjects

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 189 · prototype

```
void FOverridableManager::PropagateClearOverridesToInstancedSubObjects(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244966)

Комментарий исходника

```
Propagate the clear overrides to all instanced suboject of the specified object
@param Object
```

<a id="sym-1257307"></a>

## FOverridableManager::OverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 196 · prototype

```
void FOverridableManager::OverrideProperty(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244958)

Комментарий исходника

```
Override a specific property of an object (Helper methods to call Pre/PostOverride)
Note: Supports object that does not have overridable serialization enabled
@param Object owning the property
@param PropertyPath leading to the property that is about to be overridden
```

<a id="sym-1257308"></a>

## FOverridableManager::ClearOverriddenProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 203 · function

```
bool FOverridableManager::ClearOverriddenProperty(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath)
```

AST · строки 203–206

```
205 Возвращает ClearOverriddenProperty(Object, PropertyPath.GetRootIterator())
```

<a id="sym-1257309"></a>

## FOverridableManager::PreOverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 214 · prototype

```
void FOverridableManager::PreOverrideProperty(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,const EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244960)

Комментарий исходника

```
To be called prior to override a property of the specified object
Note: Supports object that does not have overridable serialization enabled
@param Object owning the property
@param PropertyPath leading to the property about to be overridden
@param ChangeType optional current operation
```

<a id="sym-1257310"></a>

## FOverridableManager::PostOverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 222 · prototype

```
void FOverridableManager::PostOverrideProperty(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,const EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244961)

Комментарий исходника

```
To be called after the property of the specified object was overridden
Note: Supports object that does not have overridable serialization enabled
@param Object owning the property
@param PropertyPath leading to the property that was overridden
@param ChangeType of the current operation
```

<a id="sym-1257311"></a>

## FOverridableManager::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 230 · function

```
EOverriddenPropertyOperation FOverridableManager::GetOverriddenPropertyOperation(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,bool * bOutInheritedOperation=nullptr)
```

AST · строки 230–233

```
232 Возвращает GetOverriddenPropertyOperation(Object, PropertyPath.GetRootIterator(), bOutInheritedOperation)
```

<a id="sym-1257312"></a>

## FOverridableManager::SerializeOverriddenProperties

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 239 · prototype

```
void FOverridableManager::SerializeOverriddenProperties(TNotNull<UObject * > Object,FStructuredArchive::FRecord ObjectRecord)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244967)

Комментарий исходника

```
Serializes the overridden properties of the specified object into the record
@param Object to serialize the overridden property
@param ObjectRecord the record to use for serialization
```

<a id="sym-1257313"></a>

## FOverridableManager::OverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 247 · function

```
void FOverridableManager::OverrideProperty(TNotNull<UObject * > Object,const FPropertyChangedChainEvent & PropertyEvent)
```

AST · строки 247–250

```
249 Вызывает OverrideProperty(Object, FPropertyVisitorPath(PropertyEvent, PropertyEvent.PropertyChain))
```

<a id="sym-1257314"></a>

## FOverridableManager::ClearOverriddenProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 258 · function

```
bool FOverridableManager::ClearOverriddenProperty(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 258–261

```
260 Возвращает ClearOverriddenProperty(Object, FPropertyVisitorPath(PropertyEvent, PropertyChain))
```

<a id="sym-1257315"></a>

## FOverridableManager::PreOverridePropertyChain

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 268 · function

```
void FOverridableManager::PreOverridePropertyChain(UObject * Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 268–271

```
270 Вызывает PreOverrideProperty(Object, FPropertyVisitorPath(FPropertyChangedEvent(nullptr), PropertyChain))
```

<a id="sym-1257316"></a>

## FOverridableManager::PreOverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 278 · function

```
void FOverridableManager::PreOverrideProperty(UObject * Object,const FPropertyChangedChainEvent & PropertyChainEvent)
```

AST · строки 278–281

```
280 Вызывает PreOverrideProperty(Object, FPropertyVisitorPath(PropertyChainEvent, PropertyChainEvent.PropertyChain), PropertyChainEvent.ChangeType)
```

<a id="sym-1257317"></a>

## FOverridableManager::PostOverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 288 · function

```
void FOverridableManager::PostOverrideProperty(UObject * Object,const FPropertyChangedChainEvent & PropertyChainEvent)
```

AST · строки 288–291

```
290 Вызывает PostOverrideProperty(Object, FPropertyVisitorPath(PropertyChainEvent, PropertyChainEvent.PropertyChain), PropertyChainEvent.ChangeType)
```

<a id="sym-1257318"></a>

## FOverridableManager::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 300 · function

```
UE_FORCEINLINE_HINT EOverriddenPropertyOperation FOverridableManager::GetOverriddenPropertyOperation(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain,bool * bOutInheritedOperation=nullptr)
```

AST · строки 300–303

```
302 Возвращает GetOverriddenPropertyOperation(Object, FPropertyVisitorPath(PropertyEvent, PropertyChain), bOutInheritedOperation)
```

<a id="sym-1257319"></a>

## FOverridableManager::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 306 · prototype

```
void FOverridableManager::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244969)

<a id="sym-1257320"></a>

## FOverridableManager::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 307 · prototype

```
void FOverridableManager::HandleDeadObjectReferences(const TSet<UClass * > & DeadClasses,const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244970)

<a id="sym-1257321"></a>

## FOverridableManager::FOverridableManager

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 310 · prototype

```
FOverridableManager::FOverridableManager()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244968)

<a id="sym-1257322"></a>

## FOverridableManager::Find

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 315 · prototype

```
FOverriddenPropertySet * FOverridableManager::Find(TNotNull<const UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244971)

<a id="sym-1257323"></a>

## FOverridableManager::FindChecked

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 316 · prototype

```
FOverriddenPropertySet & FOverridableManager::FindChecked(TNotNull<const UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244972)

<a id="sym-1257324"></a>

## FOverridableManager::FindOrAdd

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 317 · prototype

```
FOverriddenPropertySet & FOverridableManager::FindOrAdd(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244973)

<a id="sym-1257325"></a>

## FOverridableManager::NotifyPropertyChange

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 323 · prototype

```
void FOverridableManager::NotifyPropertyChange(const EPropertyNotificationType Notification,TNotNull<UObject * > Object,FPropertyVisitorPath::Iterator PropertyIterator,const EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244962)

<a id="sym-1257326"></a>

## FOverridableManager::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 324 · prototype

```
EOverriddenPropertyOperation FOverridableManager::GetOverriddenPropertyOperation(TNotNull<UObject * > Object,FPropertyVisitorPath::Iterator PropertyIterator,bool * bOutInheritedOperation=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244963)

<a id="sym-1257327"></a>

## FOverridableManager::ClearOverriddenProperty

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 325 · prototype

```
bool FOverridableManager::ClearOverriddenProperty(TNotNull<UObject * > Object,FPropertyVisitorPath::Iterator PropertyIterator)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244959)

<a id="sym-1257328"></a>

## FOverridableManager::GetOverriddenPropertiesInternal

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 326 · prototype

```
FOverriddenPropertySet * FOverridableManager::GetOverriddenPropertiesInternal(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244950)

<a id="sym-1257329"></a>

## FOverridableManager::GetOverriddenPropertiesInternal

Source/Runtime/CoreUObject/Public/UObject/OverridableManager.h, строка 327 · prototype

```
const FOverriddenPropertySet * FOverridableManager::GetOverriddenPropertiesInternal(TNotNull<const UObject * > Object)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244951)

<a id="sym-1257330"></a>

## IClassPropertyArrayExternalOverridesHandler::GetExternalOverrides

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 15 · prototype

```
bool IClassPropertyArrayExternalOverridesHandler::GetExternalOverrides(UObject * Object,FOverridableObjectArrayOverrides * Overrides)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257331"></a>

## IClassPropertyArrayExternalOverridesHandler::IsSavingExternal

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 16 · prototype

```
bool IClassPropertyArrayExternalOverridesHandler::IsSavingExternal(UObject * Object)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257332"></a>

## IClassPropertyArrayExternalOverridesHandler::NotifyAdd

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 18 · prototype

```
void IClassPropertyArrayExternalOverridesHandler::NotifyAdd(UObject * InObject,UObject * AddedObject)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257333"></a>

## IClassPropertyArrayExternalOverridesHandler::NotifyRemove

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 19 · prototype

```
void IClassPropertyArrayExternalOverridesHandler::NotifyRemove(UObject * InObject,UObject * RemovedObject,UObject * RemovedObjectArchetype)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257334"></a>

## FPropertyArrayExternalObjectHandler::FPropertyKey::FPropertyKey

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 32 · prototype

```
FPropertyArrayExternalObjectHandler::FPropertyKey::FPropertyKey(UObject * Object,const class FProperty * Property)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244976)

<a id="sym-1257335"></a>

## FPropertyArrayExternalObjectHandler::FPropertyKey::FPropertyKey

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 33 · prototype

```
FPropertyArrayExternalObjectHandler::FPropertyKey::FPropertyKey(FName ClassName,FName PropertyName)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244975)

<a id="sym-1257336"></a>

## FPropertyArrayExternalObjectHandler::FPropertyKey::operator ==

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 35 · prototype

```
bool FPropertyArrayExternalObjectHandler::FPropertyKey::operator ==(const FPropertyKey &) const
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257337"></a>

## FPropertyArrayExternalObjectHandler::Get

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 41 · prototype

```
FPropertyArrayExternalObjectHandler & FPropertyArrayExternalObjectHandler::Get()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244983)

<a id="sym-1257338"></a>

## FPropertyArrayExternalObjectHandler::NotifyRemove

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 43 · prototype

```
bool FPropertyArrayExternalObjectHandler::NotifyRemove(UObject * Object,const class FProperty * Property,UObject * RemovedObject,UObject * RemovedArchetype)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244979)

<a id="sym-1257339"></a>

## FPropertyArrayExternalObjectHandler::NotifyAdd

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 44 · prototype

```
bool FPropertyArrayExternalObjectHandler::NotifyAdd(UObject * Object,const class FProperty * Property,UObject * AddedObject)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244980)

<a id="sym-1257340"></a>

## FPropertyArrayExternalObjectHandler::GetExternalOverrides

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 46 · prototype

```
bool FPropertyArrayExternalObjectHandler::GetExternalOverrides(UObject * Object,const class FProperty * Property,FOverridableObjectArrayOverrides * Overrides)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244977)

<a id="sym-1257341"></a>

## FPropertyArrayExternalObjectHandler::IsSavingExternal

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 47 · prototype

```
bool FPropertyArrayExternalObjectHandler::IsSavingExternal(UObject * Object,const class FProperty * Property)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244978)

<a id="sym-1257342"></a>

## FPropertyArrayExternalObjectHandler::RegisterHandler

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 49 · prototype

```
void FPropertyArrayExternalObjectHandler::RegisterHandler(UClass * Class,FName PropertyName,IClassPropertyArrayExternalOverridesHandler * Handler)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244981)

<a id="sym-1257343"></a>

## FPropertyArrayExternalObjectHandler::UnregisterHandler

Source/Runtime/CoreUObject/Public/UObject/OverriddenObjectsExternalHandler.h, строка 50 · prototype

```
void FPropertyArrayExternalObjectHandler::UnregisterHandler(IClassPropertyArrayExternalOverridesHandler * Handler)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244982)

<a id="sym-1257344"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOverridableObject,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1257345"></a>

## FOverridableObjectArrayOverrides::FOverridableObjectArrayOverrides

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 17 · prototype

```
FOverridableObjectArrayOverrides::FOverridableObjectArrayOverrides()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245069)

<a id="sym-1257346"></a>

## FOverridableSerializationLogic::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 55 · function

```
FOverridableSerializationLogic::FRIEND_ENUM_CLASS_FLAGS(FOverridableSerializationLogic::ECapabilities)
```

Границы Ctags · строки 55–66

```
63 Вызывает checkf(!bUseOverridableSerialization, TEXT("Nobody should use this method if overridable serialization is already enabled"))
64 Записывает в bUseOverridableSerialization значение true
65 Записывает в OverriddenProperties значение InOverriddenProperties
```

<a id="sym-1257347"></a>

## FOverridableSerializationLogic::Disable

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 71 · function

```
void FOverridableSerializationLogic::Disable()
```

AST · строки 71–76

```
73 Вызывает checkf(bUseOverridableSerialization, TEXT("Expecting overridable serialization to be already enabled"))
74 Записывает в OverriddenProperties значение nullptr
75 Записывает в bUseOverridableSerialization значение false
```

<a id="sym-1257348"></a>

## FOverridableSerializationLogic::IsEnabled

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 81 · function

```
bool FOverridableSerializationLogic::IsEnabled()
```

AST · строки 81–84

```
83 Возвращает bUseOverridableSerialization
```

<a id="sym-1257349"></a>

## FOverridableSerializationLogic::HasCapabilities

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 91 · prototype

```
bool FOverridableSerializationLogic::HasCapabilities(ECapabilities InCapabilities)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244996)

Комментарий исходника

```
Used to enable override features selectively during development
Capabilities driven by CVars
```

<a id="sym-1257350"></a>

## FOverridableSerializationLogic::GetOverriddenProperties

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 98 · function

```
FOverriddenPropertySet * FOverridableSerializationLogic::GetOverriddenProperties()
```

AST · строки 98–101

```
100 Возвращает OverriddenProperties
```

<a id="sym-1257351"></a>

## FOverridableSerializationLogic::GetOverriddenPropertiesSlow

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 108 · prototype

```
FOverriddenPropertySet * FOverridableSerializationLogic::GetOverriddenPropertiesSlow()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244997)

Комментарий исходника

```
Call during the serialization of an object to get its overriden properties
Note: Expects the current serialized object to use overridable serialization
Note this is not re-entrant and it stores information in a thread local storage
@return the overridden properties of the current object being serialized
```

<a id="sym-1257352"></a>

## FOverridableSerializationLogic::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 117 · prototype

```
EOverriddenPropertyOperation FOverridableSerializationLogic::GetOverriddenPropertyOperation(const FArchive & Ar,FProperty * Property=nullptr,uint8 * DataPtr=nullptr,const uint8 * DefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244998)

Комментарий исходника

```
Retrieve from the Archive and the current property the overridden property operation to know if it has to be serialized or not
@param Ar currently being used to serialize the current object (will be used to retrieve the current property serialized path)
@param Property the property about to be serialized, can be null
@param DataPtr to the memory of that property
@param DefaultValue memory pointer of that property
@return the overridden property operation
```

<a id="sym-1257353"></a>

## FOverridableSerializationLogic::GetOverriddenPropertyOperationForPortText

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 125 · prototype

```
EOverriddenPropertyOperation FOverridableSerializationLogic::GetOverriddenPropertyOperationForPortText(const void * DataPtr,const void * DefaultValue,int32 PortFlags)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244999)

Комментарий исходника

```
Use the port text path to retrieve the current overridden property operation to know if it has to be serialized or not
@param DataPtr to the memory of that property
@param DefaultValue memory pointer of that property
@param PortFlags for the import/export text operation
@return the overridden property operation
```

<a id="sym-1257354"></a>

## FOverridableSerializationLogic::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 135 · prototype

```
EOverriddenPropertyOperation FOverridableSerializationLogic::GetOverriddenPropertyOperation(const int32 PortFlags,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property,const void * DataPtr,const void * DefaultValue)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244992)

Комментарий исходника

```
Retrieve the current overridden property operation to know if it has to be serialized or not from a FArchiveSerializedPropertyChain
@param PortFlags for the import/export text operation
@param CurrentPropertyChain the current chain of property leading to the property if any
@param Property the property about to be serialized, can be null
@param DataPtr to the memory of that property
@param DefaultValue memory pointer of that property
@return the overridden property operation
```

<a id="sym-1257355"></a>

## FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 140 · prototype

```
FPropertyVisitorPath * FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath()
```

[Разбор связанной реализации](symbols-1245.md#sym-1245000)

Комментарий исходника

```
Call during the import text
@return the current text import property path
```

<a id="sym-1257356"></a>

## FOverridableSerializationLogic::SetOverriddenPortTextPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 145 · prototype

```
void FOverridableSerializationLogic::SetOverriddenPortTextPropertyPath(FPropertyVisitorPath & Path)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245001)

Комментарий исходника

```
Call during the import text to set the property path
@param Path to start tracking the property path
```

<a id="sym-1257357"></a>

## FOverridableSerializationLogic::ResetOverriddenPortTextPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 148 · prototype

```
void FOverridableSerializationLogic::ResetOverriddenPortTextPropertyPath()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245002)

Комментарий исходника

```
Call during the import text to reset property path
```

<a id="sym-1257358"></a>

## FOverridableSerializationLogic::ShouldPropertyShadowSerializeSubObject

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 151 · prototype

```
bool FOverridableSerializationLogic::ShouldPropertyShadowSerializeSubObject(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244993)

Комментарий исходника

```
To know if the specified property should shadow serialize its values for OS
```

<a id="sym-1257359"></a>

## FOverridableSerializationLogic::ShouldUseDedicatedInstancingGraph

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 168 · prototype

```
bool FOverridableSerializationLogic::ShouldUseDedicatedInstancingGraph(TNotNull<const UObject * > Object,TOptional<bool> UsesOverrides={})
```

[Разбор связанной реализации](symbols-1245.md#sym-1244994)

Комментарий исходника

```
Method to determine whether the object should use its own instancing object graph e.g. during import.
When importing hierarchies of objects with instanced sub-objects we don't want to use the
instancing graph of our outer objects since we need our dedicated instances.
For example:

A_CDO { SubObj }
PastedObj { A_1{ SubObj_1 } A_2{ SubObj_1 } }

by sharing the instancing graph, we end up with both SubObj_1 being the same pointer
by using a dedicated instancing graph, both SubObj_1 are newly created object pointer 

@param Object The object that should be tested.
@param UsesOverrides Whether the given object has or will have overrides enabled. If unset, this will be determined from the object itself.
@returns True if this object should use its own instancing object graph e.g. during import. Otherwise, false.
```

<a id="sym-1257360"></a>

## FOverridableSerializationLogic::ShouldUseDedicatedInstancingGraphForNewObject

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 177 · prototype

```
bool FOverridableSerializationLogic::ShouldUseDedicatedInstancingGraphForNewObject(TNotNull<const UClass * > Class,EObjectFlags Flags,const UObject * Template,bool bUsesOverrides)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244995)

Комментарий исходника

```
Method to determine whether the object should use its own instancing object graph e.g. during import.
@param Class The class that will be used to create the new object.
@param Flags The flags that will be used to create the new object.
@param Template The template that will be used to create the new object.
@param bUsesOverrides Whether the given object has or will have overrides enabled.
@see The other ShouldUseDedicatedInstancingGraph overload provides more information.
@returns True if a dedicated instancing object graph should be used when creating and loading the object. Otherwise, false.
```

<a id="sym-1257361"></a>

## FEnableOverridableSerializationScope::FEnableOverridableSerializationScope

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 198 · prototype

```
FEnableOverridableSerializationScope::FEnableOverridableSerializationScope(bool bEnableOverridableSerialization,FOverriddenPropertySet * OverriddenProperties)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245003)

<a id="sym-1257362"></a>

## FEnableOverridableSerializationScope::~FEnableOverridableSerializationScope

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 199 · prototype

```
FEnableOverridableSerializationScope::~FEnableOverridableSerializationScope()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245004)

<a id="sym-1257363"></a>

## FOverridableTextPortPropertyPathScope::FOverridableTextPortPropertyPathScope

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 216 · prototype

```
FOverridableTextPortPropertyPathScope::FOverridableTextPortPropertyPathScope(const FProperty * InProperty,int32 InIndex=INDEX_NONE,EPropertyVisitorInfoType InPropertyInfo=EPropertyVisitorInfoType::None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245005)

<a id="sym-1257364"></a>

## FOverridableTextPortPropertyPathScope::~FOverridableTextPortPropertyPathScope

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 217 · prototype

```
FOverridableTextPortPropertyPathScope::~FOverridableTextPortPropertyPathScope()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245006)

<a id="sym-1257365"></a>

## GetOverriddenOperationFromString

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 240 · function

```
TOptional<EOverriddenPropertyOperation> GetOverriddenOperationFromString(const FString & OverriddenOperationString)
```

AST · строки 240–249

```
242 Объявляет — int64 EnumValue = StaticEnum<EOverriddenPropertyOperation>()->GetValueByNameString(StaticEnum<EOverriddenPropertyOperation>()->GetName() + FString("::") + OverriddenOperationString);
243 Если (EnumValue == INDEX_NONE)
245   Возвращает TOptional<EOverriddenPropertyOperation>()
248 Возвращает TOptional((EOverriddenPropertyOperation)EnumValue)
```

<a id="sym-1257366"></a>

## GetOverriddenOperationFromName

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 251 · function

```
TOptional<EOverriddenPropertyOperation> GetOverriddenOperationFromName(const FName OverriddenOperationName)
```

AST · строки 251–254

```
253 Возвращает GetOverriddenOperationFromString(OverriddenOperationName.ToString())
```

<a id="sym-1257367"></a>

## GetOverriddenOperationString

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 256 · function

```
FString GetOverriddenOperationString(EOverriddenPropertyOperation Operation)
```

AST · строки 256–259

```
258 Возвращает UEnum::GetValueAsString(Operation).RightChop(StaticEnum<EOverriddenPropertyOperation>()->GetName().Len() + /*::*/2)
```

<a id="sym-1257368"></a>

## FOverriddenPropertyPath::FOverriddenPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 266 · prototype

```
FOverriddenPropertyPath::FOverriddenPropertyPath(const FName Name)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245007)

<a id="sym-1257369"></a>

## FOverriddenPropertyPath::FOverriddenPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 268 · prototype

```
FOverriddenPropertyPath::FOverriddenPropertyPath()
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257370"></a>

## FOverriddenPropertyPath::FOverriddenPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 269 · prototype

```
FOverriddenPropertyPath::FOverriddenPropertyPath(const FOverriddenPropertyPath &)
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257371"></a>

## FOverriddenPropertyPath::FOverriddenPropertyPath

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 270 · prototype

```
FOverriddenPropertyPath::FOverriddenPropertyPath(FOverriddenPropertyPath &&)
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257372"></a>

## FOverriddenPropertyPath::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 271 · prototype

```
FOverriddenPropertyPath & FOverriddenPropertyPath::operator =(const FOverriddenPropertyPath &)
```

Явное объявление · строки 271–271

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257373"></a>

## FOverriddenPropertyPath::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 272 · prototype

```
FOverriddenPropertyPath & FOverriddenPropertyPath::operator =(FOverriddenPropertyPath &&)
```

Явное объявление · строки 272–272

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257374"></a>

## FOverriddenPropertyPath::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 274 · prototype

```
FOverriddenPropertyPath & FOverriddenPropertyPath::operator =(const FName Name)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245008)

<a id="sym-1257375"></a>

## FOverriddenPropertyPath::operator +

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 275 · prototype

```
FOverriddenPropertyPath FOverriddenPropertyPath::operator +(const FName Name) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245009)

<a id="sym-1257376"></a>

## FOverriddenPropertyPath::operator +

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 276 · prototype

```
FOverriddenPropertyPath FOverriddenPropertyPath::operator +(const FOverriddenPropertyPath & Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245010)

<a id="sym-1257377"></a>

## FOverriddenPropertyPath::operator +=

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 277 · prototype

```
void FOverriddenPropertyPath::operator +=(const FName Name)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245011)

<a id="sym-1257378"></a>

## FOverriddenPropertyPath::operator +=

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 278 · prototype

```
void FOverriddenPropertyPath::operator +=(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245012)

<a id="sym-1257379"></a>

## FOverriddenPropertyPath::operator +=

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 279 · function

```
void FOverriddenPropertyPath::operator +=(const FOverriddenPropertyPath & Other)
```

AST с фрагментами · строки 279–282

```
281 Вызывает this->operator+=(Other.Path)
```

<a id="sym-1257380"></a>

## FOverriddenPropertyPath::operator ==

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 284 · function

```
bool FOverriddenPropertyPath::operator ==(const FOverriddenPropertyPath & Other) const
```

Результат определяет оператор == для левого операнда CachedHash и правого операнда Other.CachedHash.

AST · строки 284–287

```
286 Возвращает CachedHash == Other.CachedHash
```

<a id="sym-1257381"></a>

## FOverriddenPropertyPath::IsEmpty

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 289 · function

```
bool FOverriddenPropertyPath::IsEmpty() const
```

Возвращает результат Path.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает Path.IsEmpty()
```

<a id="sym-1257382"></a>

## FOverriddenPropertyPath::ToString

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 294 · prototype

```
FString FOverriddenPropertyPath::ToString() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245013)

<a id="sym-1257383"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 303 · function

```
uint32 GetTypeHash(const FOverriddenPropertyPath & MappableString)
```

AST · строки 303–306

```
305 Возвращает MappableString.CachedHash
```

<a id="sym-1257384"></a>

## FScopedPropertyValue::FScopedPropertyValue

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 312 · prototype

```
FScopedPropertyValue::FScopedPropertyValue()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257385"></a>

## FScopedPropertyValue::FScopedPropertyValue

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 313 · prototype

```
FScopedPropertyValue::FScopedPropertyValue(FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245070)

<a id="sym-1257386"></a>

## FScopedPropertyValue::~FScopedPropertyValue

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 314 · prototype

```
FScopedPropertyValue::~FScopedPropertyValue()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245071)

<a id="sym-1257387"></a>

## FScopedPropertyValue::FScopedPropertyValue

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 315 · prototype

```
FScopedPropertyValue::FScopedPropertyValue(FScopedPropertyValue && Other)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245072)

<a id="sym-1257388"></a>

## FScopedPropertyValue::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 316 · prototype

```
FScopedPropertyValue & FScopedPropertyValue::operator =(FScopedPropertyValue && Other)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245073)

<a id="sym-1257389"></a>

## FScopedPropertyValue::FScopedPropertyValue

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 317 · prototype

```
FScopedPropertyValue::FScopedPropertyValue(const FScopedPropertyValue & Other)
```

Явное объявление · строки 317–317

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1257390"></a>

## FScopedPropertyValue::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 318 · prototype

```
FScopedPropertyValue & FScopedPropertyValue::operator =(const FScopedPropertyValue & Other)
```

Явное объявление · строки 318–318

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1257391"></a>

## FScopedPropertyValue::operator bool

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 319 · prototype

```
FScopedPropertyValue::operator bool() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245074)

<a id="sym-1257392"></a>

## FScopedPropertyValue::GetData

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 320 · prototype

```
void * FScopedPropertyValue::GetData() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245075)

<a id="sym-1257393"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 332 · prototype

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245015)

<a id="sym-1257394"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 333 · prototype

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(TNotNull<const UObject * > InObject)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245017)

<a id="sym-1257395"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 334 · prototype

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(const FOverriddenPropertyNodeID & ParentNodeID,const FOverriddenPropertyNodeID & SubNodeID)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245016)

<a id="sym-1257396"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 336 · prototype

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257397"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 337 · prototype

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(const FOverriddenPropertyNodeID &)
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257398"></a>

## FOverriddenPropertyNodeID::FOverriddenPropertyNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 338 · prototype

```
FOverriddenPropertyNodeID::FOverriddenPropertyNodeID(FOverriddenPropertyNodeID &&)
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257399"></a>

## FOverriddenPropertyNodeID::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 339 · prototype

```
FOverriddenPropertyNodeID & FOverriddenPropertyNodeID::operator =(const FOverriddenPropertyNodeID &)
```

Явное объявление · строки 339–339

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257400"></a>

## FOverriddenPropertyNodeID::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 340 · prototype

```
FOverriddenPropertyNodeID & FOverriddenPropertyNodeID::operator =(FOverriddenPropertyNodeID &&)
```

Явное объявление · строки 340–340

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257401"></a>

## FOverriddenPropertyNodeID::RootNodeId

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 342 · prototype

```
FOverriddenPropertyNodeID FOverriddenPropertyNodeID::RootNodeId()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245018)

<a id="sym-1257402"></a>

## FOverriddenPropertyNodeID::FromMapKey

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 345 · prototype

```
FOverriddenPropertyNodeID FOverriddenPropertyNodeID::FromMapKey(const FProperty * KeyProperty,const void * KeyData)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245019)

Комментарий исходника

```
Overridden property node map helpers
```

<a id="sym-1257403"></a>

## FOverriddenPropertyNodeID::ToMapInternalIndex

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 346 · prototype

```
int32 FOverriddenPropertyNodeID::ToMapInternalIndex(FScriptMapHelper & MapHelper) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245020)

<a id="sym-1257404"></a>

## FOverriddenPropertyNodeID::ToMapKey

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 347 · prototype

```
FScopedPropertyValue FOverriddenPropertyNodeID::ToMapKey(FScriptMapHelper & MapHelper) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245021)

<a id="sym-1257405"></a>

## FOverriddenPropertyNodeID::operator ==

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 349 · prototype

```
bool FOverriddenPropertyNodeID::operator ==(const FOverriddenPropertyNodeID & Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245022)

<a id="sym-1257406"></a>

## FOverriddenPropertyNodeID::ToString

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 351 · function

```
FString FOverriddenPropertyNodeID::ToString() const
```

Возвращает результат Path.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает Path.ToString()
```

<a id="sym-1257407"></a>

## FOverriddenPropertyNodeID::ToDebugString

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 356 · function

```
FString FOverriddenPropertyNodeID::ToDebugString() const
```

AST · строки 356–359

```
358 Возвращает Path.ToString() + FString::Printf(TEXT(" (%s 0x%p)"), Object.IsValid() ? *Object->GetName() : TEXT("NULL"), Object.Get())
```

<a id="sym-1257408"></a>

## FOverriddenPropertyNodeID::IsValid

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 361 · function

```
bool FOverriddenPropertyNodeID::IsValid() const
```

AST · строки 361–364

```
363 Возвращает !Path.IsEmpty()
```

<a id="sym-1257409"></a>

## FOverriddenPropertyNodeID::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 366 · prototype

```
void FOverriddenPropertyNodeID::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & Map)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245023)

<a id="sym-1257410"></a>

## FOverriddenPropertyNodeID::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 367 · prototype

```
void FOverriddenPropertyNodeID::HandleDeadObjectReferences(const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245024)

<a id="sym-1257411"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 369 · function

```
uint32 GetTypeHash(const FOverriddenPropertyNodeID & NodeID)
```

Возвращает результат GetTypeHash с аргументами NodeID.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает GetTypeHash(NodeID.Path)
```

<a id="sym-1257412"></a>

## FOverriddenPropertyNode::FOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 394 · prototype

```
FOverriddenPropertyNode::FOverriddenPropertyNode()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257413"></a>

## FOverriddenPropertyNode::FOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 395 · prototype

```
FOverriddenPropertyNode::FOverriddenPropertyNode(const FOverriddenPropertyNode &)
```

Явное объявление · строки 395–395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257414"></a>

## FOverriddenPropertyNode::FOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 396 · prototype

```
FOverriddenPropertyNode::FOverriddenPropertyNode(FOverriddenPropertyNode &&)
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257415"></a>

## FOverriddenPropertyNode::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 397 · prototype

```
FOverriddenPropertyNode & FOverriddenPropertyNode::operator =(const FOverriddenPropertyNode &)
```

Явное объявление · строки 397–397

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257416"></a>

## FOverriddenPropertyNode::operator =

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 398 · prototype

```
FOverriddenPropertyNode & FOverriddenPropertyNode::operator =(FOverriddenPropertyNode &&)
```

Явное объявление · строки 398–398

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257417"></a>

## FOverriddenPropertyNode::FOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 400 · function

```
FOverriddenPropertyNode::FOverriddenPropertyNode(const FOverriddenPropertyNodeID & InNodeID)
```

AST · строки 400–402

```
401 Инициализирует — : NodeID(InNodeID)
402 Пустое тело функции.
```

<a id="sym-1257418"></a>

## FOverriddenPropertyNode::FOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 403 · function

```
FOverriddenPropertyNode::FOverriddenPropertyNode(FOverriddenPropertyNodeID && InNodeID)
```

AST · строки 403–405

```
404 Инициализирует — : NodeID(MoveTemp(InNodeID))
405 Пустое тело функции.
```

<a id="sym-1257419"></a>

## FOverriddenPropertyNode::GetNodeID

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 421 · function

```
const FOverriddenPropertyNodeID & FOverriddenPropertyNode::GetNodeID() const
```

Границы Ctags · строки 421–424

```
423 Возвращает NodeID
```

<a id="sym-1257420"></a>

## FOverriddenPropertyNode::GetOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 426 · function

```
EOverriddenPropertyOperation FOverriddenPropertyNode::GetOperation() const
```

AST · строки 426–429

```
428 Возвращает Operation
```

<a id="sym-1257421"></a>

## FOverriddenPropertyNode::SetOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 431 · prototype

```
void FOverriddenPropertyNode::SetOperation(EOverriddenPropertyOperation InOperation)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245026)

<a id="sym-1257422"></a>

## FOverriddenPropertyNode::GetSubPropertyNodes

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 433 · function

```
TArrayView<FOverriddenPropertyNode> FOverriddenPropertyNode::GetSubPropertyNodes()
```

AST · строки 433–436

```
435 Возвращает SubPropertyNodes
```

<a id="sym-1257423"></a>

## FOverriddenPropertyNode::GetSubPropertyNodes

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 438 · function

```
const TArray<FOverriddenPropertyNode> & FOverriddenPropertyNode::GetSubPropertyNodes() const
```

Границы Ctags · строки 438–441

```
440 Возвращает SubPropertyNodes
```

<a id="sym-1257424"></a>

## FOverriddenPropertyNode::FindOrAddNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 443 · prototype

```
FOverriddenPropertyNode & FOverriddenPropertyNode::FindOrAddNode(const FOverriddenPropertyNodeID & NodeID)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245027)

<a id="sym-1257425"></a>

## FOverriddenPropertyNode::RemoveSubPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 445 · prototype

```
bool FOverriddenPropertyNode::RemoveSubPropertyNode(const FOverriddenPropertyNodeID & NodeID)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245028)

<a id="sym-1257426"></a>

## FOverriddenPropertyNode::operator ==

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 447 · function

```
bool FOverriddenPropertyNode::operator ==(const FOverriddenPropertyNode & Other) const
```

Результат определяет оператор == для левого операнда NodeID и правого операнда Other.NodeID.

AST · строки 447–450

```
449 Возвращает NodeID == Other.NodeID
```

<a id="sym-1257427"></a>

## FOverriddenPropertyNode::Reset

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 452 · prototype

```
void FOverriddenPropertyNode::Reset()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245029)

<a id="sym-1257428"></a>

## FOverriddenPropertyNode::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 454 · prototype

```
void FOverriddenPropertyNode::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & Map)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245030)

<a id="sym-1257429"></a>

## FOverriddenPropertyNode::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 455 · prototype

```
void FOverriddenPropertyNode::HandleDeadObjectReferences(const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245031)

<a id="sym-1257430"></a>

## FOverriddenPropertyNode::Serialize

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 457 · prototype

```
UE_API bool FOverriddenPropertyNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245025)

<a id="sym-1257431"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 458 · function

```
FArchive & operator <<(FArchive & Ar,FOverriddenPropertyNode & P)
```

Границы Ctags · строки 458–462

```
460 Вызывает P.Serialize(Ar)
461 Возвращает Ar
```

<a id="sym-1257432"></a>

## FOverriddenPropertySet::FOverriddenPropertySet

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 497 · prototype

```
FOverriddenPropertySet::FOverriddenPropertySet()
```

Явное объявление · строки 497–497

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257433"></a>

## FOverriddenPropertySet::FOverriddenPropertySet

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 498 · function

```
FOverriddenPropertySet::FOverriddenPropertySet(TNotNull<UObject * > InOwner)
```

AST · строки 498–500

```
499 Инициализирует — : Owner(InOwner)
500 Пустое тело функции.
```

<a id="sym-1257434"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 507 · prototype

```
UE_API EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(FPropertyVisitorPath::Iterator PropertyIterator,bool * bOutInheritedOperation=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245049)

Комментарий исходника

```
Retrieve the overridable operation from the specified the edit property chain node
@param PropertyIterator leading to the property interested in, invalid iterator will return the operation of the object itself
@param bOutInheritedOperation optional parameter to know if the state returned was inherited from a parent property
@return the current type of override operation on the property
```

<a id="sym-1257435"></a>

## FOverriddenPropertySet::ClearOverriddenProperty

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 513 · prototype

```
UE_API bool FOverriddenPropertySet::ClearOverriddenProperty(FPropertyVisitorPath::Iterator PropertyIterator)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245050)

Комментарий исходника

```
Clear any properties from the serialized property chain node
@param PropertyIterator leading to the property to clear, invalid iterator will clear the overrides on the object itself
@return if the operation was successful
```

<a id="sym-1257436"></a>

## FOverriddenPropertySet::OverrideProperty

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 519 · prototype

```
UE_API void FOverriddenPropertySet::OverrideProperty(FPropertyVisitorPath::Iterator PropertyIterator,const void * Data)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245051)

Комментарий исходника

```
Utility methods that call NotifyPropertyChange(Pre/PostEdit)
@param PropertyIterator leading to the property that is changing, invalid iterator means it is the object itself that is changing
@param Data memory of the current property
```

<a id="sym-1257437"></a>

## FOverriddenPropertySet::SetExternalizedOverriddenProperty

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 525 · prototype

```
UE_API void FOverriddenPropertySet::SetExternalizedOverriddenProperty(const FOverriddenPropertyNodeID & NodeID,bool bExternal)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245052)

Комментарий исходника

```
Utility method that allows to indicate if an array property has its content externalized or not
@param Property The property in the set that is being externalized/internalized 
@param bExternal Indicate if the content will be stored externally
```

<a id="sym-1257438"></a>

## FOverriddenPropertySet::NotifyPropertyChange

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 533 · prototype

```
UE_API void FOverriddenPropertySet::NotifyPropertyChange(const EPropertyNotificationType Notification,FPropertyVisitorPath::Iterator PropertyIterator,const EPropertyChangeType::Type ChangeType,const void * Data)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245053)

Комментарий исходника

```
Handling and storing modification on a property of an object
@param Notification type either pre/post property overridden
@param PropertyIterator leading to the property that is changing, null means it is the object itself that is changing
@param ChangeType of the current operation
@param Data memory of the current property
```

<a id="sym-1257439"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 540 · prototype

```
UE_API EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245054)

Комментарий исходника

```
Retrieve the overridable operation from the specified the serialized property chain and the specified property
@param CurrentPropertyChain leading to the property being serialized if any, null or empty it will return the node of the object itself
@param Property being serialized if any, if null it will fallback on the last property of the chain
@return the current type of override operation on the property
```

<a id="sym-1257440"></a>

## FOverriddenPropertySet::RestoreOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 548 · prototype

```
UE_API FOverriddenPropertyNode * FOverriddenPropertySet::RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation Operation,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245055)

Комментарий исходника

```
Restores the overridable operation of the current property from the serialized property chain and the specified property
@param Operation to set for this property
@param CurrentPropertyChain leading to the property being serialized if any, null or empty it will return the node of the object itself
@param Property being serialized if any, if null it will fallback on the last property of the chain
@return the node containing the information of the overridden property
```

<a id="sym-1257441"></a>

## FOverriddenPropertySet::ConditionallyRestoreOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 557 · prototype

```
UE_API FOverriddenPropertyNode * FOverriddenPropertySet::ConditionallyRestoreOverriddenPropertyOperation(EOverriddenPropertyOperation Operation,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245056)

Комментарий исходника

```
Conditionally restores the overridable operation of the current property from the serialized property chain and the specified property
@note: This will not restore modified state, has restoring sub properties will do it anyway. 
@param Operation to set for this property
@param CurrentPropertyChain leading to the property being serialized if any, null or empty it will return the node of the object itself
@param Property being serialized if any, if null it will fallback on the last property of the chain
@return the node containing the information of the overridden property
```

<a id="sym-1257442"></a>

## FOverriddenPropertySet::GetOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 563 · prototype

```
UE_API const FOverriddenPropertyNode * FOverriddenPropertySet::GetOverriddenPropertyNode(const FArchiveSerializedPropertyChain * CurrentPropertyChain) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245057)

Комментарий исходника

```
Retrieve the overridden property node from the serialized property chain
@param CurrentPropertyChain leading to the property being serialized if any, null or empty it will return the node of the object itself
@return the node containing the information of the overridden property
```

<a id="sym-1257443"></a>

## FOverriddenPropertySet::GetOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 564 · prototype

```
UE_API const FOverriddenPropertyNode * FOverriddenPropertySet::GetOverriddenPropertyNode(const FOverriddenPropertyNodeID & NodeID) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245058)

<a id="sym-1257444"></a>

## FOverriddenPropertySet::GetRootOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 569 · function

```
const FOverriddenPropertyNode & FOverriddenPropertySet::GetRootOverriddenPropertyNode() const
```

Границы Ctags · строки 569–572

```
571 Возвращает RootNode
```

<a id="sym-1257445"></a>

## FOverriddenPropertySet::GetRootOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 577 · function

```
FOverriddenPropertyNode & FOverriddenPropertySet::GetRootOverriddenPropertyNode()
```

Границы Ctags · строки 577–580

```
579 Возвращает RootNode
```

<a id="sym-1257446"></a>

## FOverriddenPropertySet::GetSubPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 586 · prototype

```
UE_API EOverriddenPropertyOperation FOverriddenPropertySet::GetSubPropertyOperation(const FOverriddenPropertyNodeID & NodeID) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245061)

Комментарий исходника

```
Retrieve the overridable operation given the property key
@param NodeID that uniquely identify the property within the object 
@return the current type of override operation on the property
```

<a id="sym-1257447"></a>

## FOverriddenPropertySet::RestoreSubPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 594 · prototype

```
UE_API FOverriddenPropertyNode * FOverriddenPropertySet::RestoreSubPropertyOperation(EOverriddenPropertyOperation Operation,FOverriddenPropertyNode & Node,const FOverriddenPropertyNodeID & NodeID)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245062)

Комментарий исходника

```
Restores the overridable operation of a sub property of the specified node.
@param Operation to set for this property
@param Node from where the sub property is owned by
@param NodeID the ID of the sub property 
@return the node to the sub property
```

<a id="sym-1257448"></a>

## FOverriddenPropertySet::RestoreSubObjectOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 602 · prototype

```
UE_API FOverriddenPropertyNode * FOverriddenPropertySet::RestoreSubObjectOperation(EOverriddenPropertyOperation Operation,FOverriddenPropertyNode & Node,TNotNull<UObject * > SubObject)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245063)

Комментарий исходника

```
Restores the overridable operation of a sub object of the specified node.
@param Operation to set for this property
@param Node from where the sub property is owned by
@param SubObject of the operation
@return the node to the sub property
```

<a id="sym-1257449"></a>

## FOverriddenPropertySet::IsCDOOwningProperty

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 609 · prototype

```
UE_API bool FOverriddenPropertySet::IsCDOOwningProperty(const FProperty & Property) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245064)

Комментарий исходника

```
Check if this is an overridden property set of a CDO and that this property is owned by the class of this CDO
NOTE: this is used to know if a property should be serialized to keep its default CDO value.
@param Property 
@return
```

<a id="sym-1257450"></a>

## FOverriddenPropertySet::Reset

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 613 · prototype

```
UE_API void FOverriddenPropertySet::Reset(bool bShouldDirtyObject=true)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245065)

Комментарий исходника

```
Resets all overrides of the object
```

<a id="sym-1257451"></a>

## FOverriddenPropertySet::HandleObjectsReInstantiated

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 614 · prototype

```
UE_API void FOverriddenPropertySet::HandleObjectsReInstantiated(const TMap<UObject *,UObject * > & Map)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245066)

<a id="sym-1257452"></a>

## FOverriddenPropertySet::HandleDeadObjectReferences

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 615 · prototype

```
UE_API void FOverriddenPropertySet::HandleDeadObjectReferences(const TSet<UObject * > & ActiveInstances,const TSet<UObject * > & TemplateInstances)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245067)

<a id="sym-1257453"></a>

## FOverriddenPropertySet::WasAdded

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 618 · function

```
bool FOverriddenPropertySet::WasAdded() const
```

AST · строки 618–621

```
620 Возвращает bWasAdded
```

<a id="sym-1257454"></a>

## FOverriddenPropertySet::GetOwner

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 623 · function

```
TObjectPtr<UObject> FOverriddenPropertySet::GetOwner() const
```

AST · строки 623–626

```
625 Возвращает Owner
```

<a id="sym-1257455"></a>

## FOverriddenPropertySet::RestoreOverriddenState

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 632 · prototype

```
UE_API void FOverriddenPropertySet::RestoreOverriddenState(const FOverriddenPropertySet & FromOverriddenProperties)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245032)

Комментарий исходника

```
Restore some of the overridden state that is not necessarily restored by the CPFUO
(ex: bWasAdded come from the owner of the object and reinstantiating the object does not preserve it)
@param FromOverriddenProperties overridable properties to restore from
```

<a id="sym-1257456"></a>

## FOverriddenPropertySet::ToDebugString

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 637 · prototype

```
UE_API FString FOverriddenPropertySet::ToDebugString() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245077)

Комментарий исходника

```
Converts the state of all nodes in the property set into a string (for debug purposes).
@return a string representing all the nodes in the set
```

<a id="sym-1257457"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 641 · prototype

```
UE_API EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(const FOverriddenPropertyNode * ParentPropertyNode,FPropertyVisitorPath::Iterator PropertyIterator,bool * bOutInheritedOperation,const void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245033)

<a id="sym-1257458"></a>

## FOverriddenPropertySet::ClearOverriddenProperty

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 642 · prototype

```
UE_API bool FOverriddenPropertySet::ClearOverriddenProperty(FOverriddenPropertyNode & ParentPropertyNode,FPropertyVisitorPath::Iterator PropertyIterator,const void * Data)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245034)

<a id="sym-1257459"></a>

## FOverriddenPropertySet::NotifyPropertyChange

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 643 · prototype

```
UE_API void FOverriddenPropertySet::NotifyPropertyChange(FOverriddenPropertyNode * ParentPropertyNode,const EPropertyNotificationType Notification,FPropertyVisitorPath::Iterator PropertyIterator,const EPropertyChangeType::Type ChangeType,const void * Data,bool & bNeedsCleanup)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245036)

<a id="sym-1257460"></a>

## FOverriddenPropertySet::NotifyAllPropertyChange

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 644 · prototype

```
UE_API void FOverriddenPropertySet::NotifyAllPropertyChange(FOverriddenPropertyNode * ParentPropertyNode,const EPropertyNotificationType Notification,const EPropertyChangeType::Type ChangeType,TNotNull<const UStruct * > Struct,const void * Data)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245046)

<a id="sym-1257461"></a>

## FOverriddenPropertySet::GetOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 646 · prototype

```
UE_API EOverriddenPropertyOperation FOverriddenPropertySet::GetOverriddenPropertyOperation(const FOverriddenPropertyNode * ParentPropertyNode,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245059)

<a id="sym-1257462"></a>

## FOverriddenPropertySet::RestoreOverriddenPropertyOperation

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 647 · prototype

```
UE_API FOverriddenPropertyNode * FOverriddenPropertySet::RestoreOverriddenPropertyOperation(EOverriddenPropertyOperation Operation,FOverriddenPropertyNode & ParentPropertyNode,const FArchiveSerializedPropertyChain * CurrentPropertyChain,FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245060)

<a id="sym-1257463"></a>

## FOverriddenPropertySet::GetOverriddenPropertyNode

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 648 · prototype

```
UE_API const FOverriddenPropertyNode * FOverriddenPropertySet::GetOverriddenPropertyNode(const FOverriddenPropertyNode & ParentPropertyNode,const FArchiveSerializedPropertyChain * CurrentPropertyChain) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245068)

<a id="sym-1257464"></a>

## FOverriddenPropertySet::TryGetInstancedSubObjectValue

Source/Runtime/CoreUObject/Public/UObject/OverriddenPropertySet.h, строка 650 · prototype

```
UE_API UObject * FOverriddenPropertySet::TryGetInstancedSubObjectValue(const FObjectPropertyBase * FromProperty,const void * ValuePtr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245047)

<a id="sym-1257465"></a>

## UE::SendOverrideAllObjectPropertiesEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 14 · prototype

```
void UE::SendOverrideAllObjectPropertiesEvent(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245082)

Комментарий исходника

```
Helper method that calls the pre and post change notification responsible for overriding an object.
This is the preferred way to override because it will notify listeners
@param Object to override all it's properties
```

<a id="sym-1257466"></a>

## UE::SendClearOverridesEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 20 · prototype

```
void UE::SendClearOverridesEvent(TNotNull<UObject * > Object)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245083)

Комментарий исходника

```
Helper method that calls the pre and post change notification responsible for clearing the overrides of an object.
This is the preferred way to clear overrides because it will notify listeners
@param Object to clear overrides on
```

<a id="sym-1257467"></a>

## UE::SendOverridePropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 29 · prototype

```
void UE::SendOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245084)

Комментарий исходника

```
Helper method that calls the pre and post change notification responsible for overriding an object property.
This is the preferred way to override properties because it will notify listeners
Note: If you're also changing property values (especially if it's in a container) use SendPreOverridePropertyEvent and SendPostOverridePropertyEvent instead!
@param Object owning the property
@param PropertyPath leading to the property that is about to be overridden
@param ChangeType of the current operation
```

<a id="sym-1257468"></a>

## UE::SendOverridePropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 30 · prototype

```
void UE::SendOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245085)

<a id="sym-1257469"></a>

## UE::SendClearOverriddenPropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 38 · prototype

```
void UE::SendClearOverriddenPropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245086)

Комментарий исходника

```
Helper method that calls the pre and post change notification responsible for clearing a property override.
This is the preferred way to clear property overrides because it will notify listeners
@param Object owning the property to clear
@param PropertyPath to the property to clear from the root of the specified object
@return true if the property was successfully cleared.
```

<a id="sym-1257470"></a>

## UE::SendClearOverriddenPropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 39 · prototype

```
void UE::SendClearOverriddenPropertyEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245087)

<a id="sym-1257471"></a>

## UE::SendPreOverridePropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 46 · prototype

```
void UE::SendPreOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245088)

Комментарий исходника

```
Helper method that calls the pre-change notification responsible for overriding an object property.
This is the preferred way to override properties because it will notify listeners
@param Object owning the property
@param PropertyPath leading to the property about to be overridden
```

<a id="sym-1257472"></a>

## UE::SendPreOverridePropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 47 · prototype

```
void UE::SendPreOverridePropertyEvent(TNotNull<UObject * > Object,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245089)

<a id="sym-1257473"></a>

## UE::SendPostOverridePropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 55 · prototype

```
void UE::SendPostOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyVisitorPath & PropertyPath,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245090)

Комментарий исходника

```
Helper method that calls the post-change notification responsible for overriding an object property.
This is the preferred way to override properties because it will notify listeners
@param Object owning the property
@param PropertyPath leading to the property that was overridden
@param ChangeType of the current operation
```

<a id="sym-1257474"></a>

## UE::SendPostOverridePropertyEvent

Source/Runtime/CoreUObject/Public/UObject/OverrideEventHelper.h, строка 56 · prototype

```
void UE::SendPostOverridePropertyEvent(TNotNull<UObject * > Object,const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245091)

<a id="sym-1257475"></a>

## IsSuccessful

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 103 · function

```
bool IsSuccessful(ESavePackageResult Result)
```

AST · строки 103–109

```
105 Возвращает Result == ESavePackageResult::Success || Result == ESavePackageResult::GenerateStub || Result == ESavePackageResult::ReplaceCompletely
```

<a id="sym-1257476"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 172 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245095)

Комментарий исходника

```
Constructors, it will implicitly construct from the result enum
```

<a id="sym-1257477"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 173 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245096)

<a id="sym-1257478"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 174 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult,int64 InTotalFileSize)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245097)

<a id="sym-1257479"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 175 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult,int64 InTotalFileSize,uint32 InSerializedPackageFlags)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245098)

<a id="sym-1257480"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 178 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct(ESavePackageResult InResult,int64 InTotalFileSize,uint32 InSerializedPackageFlags,TPimplPtr<FLinkerSave> Linker)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245099)

<a id="sym-1257481"></a>

## FSavePackageResultStruct::FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 180 · prototype

```
FSavePackageResultStruct::FSavePackageResultStruct(FSavePackageResultStruct && Other)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245100)

<a id="sym-1257482"></a>

## FSavePackageResultStruct::operator =

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 181 · prototype

```
FSavePackageResultStruct & FSavePackageResultStruct::operator =(FSavePackageResultStruct && Other)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245101)

<a id="sym-1257483"></a>

## FSavePackageResultStruct::~FSavePackageResultStruct

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 182 · prototype

```
FSavePackageResultStruct::~FSavePackageResultStruct()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245102)

<a id="sym-1257484"></a>

## FSavePackageResultStruct::operator ==

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 184 · function

```
bool FSavePackageResultStruct::operator ==(const FSavePackageResultStruct & Other) const
```

Результат определяет оператор == для левого операнда Result и правого операнда Other.Result.

AST · строки 184–187

```
186 Возвращает Result == Other.Result
```

<a id="sym-1257485"></a>

## FSavePackageResultStruct::operator !=

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 189 · function

```
bool FSavePackageResultStruct::operator !=(const FSavePackageResultStruct & Other) const
```

Результат определяет оператор != для левого операнда Result и правого операнда Other.Result.

AST · строки 189–192

```
191 Возвращает Result != Other.Result
```

<a id="sym-1257486"></a>

## FSavePackageResultStruct::IsSuccessful

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 195 · function

```
bool FSavePackageResultStruct::IsSuccessful() const
```

AST · строки 195–198

```
197 Возвращает ::IsSuccessful(Result)
```

<a id="sym-1257487"></a>

## AssetAccessSpecifierAsText

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 209 · prototype

```
FText AssetAccessSpecifierAsText(EAssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245092)

<a id="sym-1257488"></a>

## UPackage::UPackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 221 · function

```
UPackage::UPackage(FVTableHelper & Helper)
```

AST · строки 221–224

```
222 Инициализирует — : Super(Helper)
223 Пустое тело функции.
```

<a id="sym-1257489"></a>

## UPackage::UPackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 230 · function

```
UPackage::UPackage(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 230–233

```
231 Инициализирует — : Super(ObjectInitializer)
232 Пустое тело функции.
```

<a id="sym-1257490"></a>

## UPackage::~UPackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 235 · prototype

```
UPackage::~UPackage()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257491"></a>

## UPackage::UPackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 238 · function

```
UPackage::UPackage(UE::CodeGen::ConstInit::FPackageParams InParams)
```

AST · строки 238–261

```
239 Инициализирует — : UObject(InParams.Object) , bDirty(false) #if WITH_EDITORONLY_DATA , bIsDynamicPIEPackagePending(false) #endif , bHasBeenFullyLoaded(false) , bCanBeImported(false) #if WITH_EDITORONLY_DATA , PersistentGuid(FGuid(InParams.BodiesHash, InParams.DeclarationsHash, 0, 0)) , ChunkIDs(ConstEval) #endif , PackageFlagsPrivate(InParams.Flags) , PackageId() , LoadedPath() #if WITH_METADATA , MetaData(ConstEval) #endif #if WITH_EDITORONLY_DATA , PIEInstanceID(INDEX_NONE)
259 Пустое тело функции.
```

<a id="sym-1257492"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 265 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageDirtyStateChanged,class UPackage *)
```

Явное объявление · строки 265–265

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageDirtyStateChanged,class UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1257493"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 267 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPackageSaved,const FString &,UObject *)
```

Явное объявление · строки 267–267

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageSaved,const FString &,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1257494"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 269 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPackageSavedWithContext,const FString &,UPackage *,FObjectPostSaveContext)
```

Явное объявление · строки 269–269

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageSavedWithContext,const FString &,UPackage *,FObjectPostSaveContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1257495"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 271 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPackageMarkedDirty,class UPackage *,bool)
```

Явное объявление · строки 271–271

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageMarkedDirty,class UPackage *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1257496"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 273 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_OneParam(FPreSavePackage,class UPackage *)
```

Явное объявление · строки 273–273

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreSavePackage,class UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1257497"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 275 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_TwoParams(FPreSavePackageWithContext,class UPackage *,FObjectPreSaveContext)
```

Явное объявление · строки 275–275

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreSavePackageWithContext,class UPackage *,FObjectPreSaveContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1257498"></a>

## UPackage::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 281 · prototype

```
UPackage::DECLARE_MULTICAST_DELEGATE_FourParams(FOnMetaDataTransferRequestedDelegate,const FMetaData & OldMetaData,FMetaData & NewMetaData,const UPackage * OldPackage,UPackage * NewPackage)
```

Явное объявление · строки 281–281

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaDataTransferRequestedDelegate,const FMetaData & OldMetaData,FMetaData & NewMetaData,const UPackage * OldPackage,UPackage * NewPackage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1257499"></a>

## UPackage::GetHasBeenEndLoaded

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 341 · function

```
bool UPackage::GetHasBeenEndLoaded() const
```

AST · строки 341–344

```
343 Возвращает bHasBeenEndLoaded.load(std::memory_order_acquire) != 0
```

<a id="sym-1257500"></a>

## UPackage::SetHasBeenEndLoaded

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 345 · function

```
void UPackage::SetHasBeenEndLoaded(bool bValue)
```

Передаёт управление bHasBeenEndLoaded.store с аргументами bValue, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает bHasBeenEndLoaded.store(bValue, std::memory_order_release)
```

<a id="sym-1257501"></a>

## UPackage::IsNameStableForNetworking

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 430 · function

```
bool UPackage::IsNameStableForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 430–430

```
430 Возвращает true
```

<a id="sym-1257502"></a>

## UPackage::NeedsLoadForClient

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 433 · function

```
bool UPackage::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 433–433

```
433 Возвращает true
```

<a id="sym-1257503"></a>

## UPackage::NeedsLoadForServer

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 434 · function

```
bool UPackage::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 434–434

```
434 Возвращает true
```

<a id="sym-1257504"></a>

## UPackage::IsPostLoadThreadSafe

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 435 · prototype

```
bool UPackage::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245118)

<a id="sym-1257505"></a>

## UPackage::Rename

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 436 · prototype

```
bool UPackage::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245119)

<a id="sym-1257506"></a>

## UPackage::SetDynamicPIEPackagePending

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 440 · function

```
void UPackage::SetDynamicPIEPackagePending(bool bInIsDynamicPIEPackagePending)
```

Выполняет присваивание bIsDynamicPIEPackagePending из bInIsDynamicPIEPackagePending. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–443

```
442 Записывает в bIsDynamicPIEPackagePending значение bInIsDynamicPIEPackagePending
```

<a id="sym-1257507"></a>

## UPackage::IsDynamicPIEPackagePending

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 445 · function

```
bool UPackage::IsDynamicPIEPackagePending() const
```

AST · строки 445–445

```
445 Возвращает bIsDynamicPIEPackagePending
```

<a id="sym-1257508"></a>

## UPackage::PostInitProperties

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 453 · prototype

```
void UPackage::PostInitProperties()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245103)

Комментарий исходника

```
Called after the C++ constructor and after the properties have been initialized, but before the config has been
loaded, etc. Mainly this is to emulate some behavior of when the constructor was called after the properties were
initialized.
```

<a id="sym-1257509"></a>

## UPackage::FinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 455 · prototype

```
void UPackage::FinishDestroy()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245117)

<a id="sym-1257510"></a>

## UPackage::Serialize

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 458 · prototype

```
void UPackage::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245105)

Комментарий исходника

```
Serializer
```

<a id="sym-1257511"></a>

## UPackage::IsAsset

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 461 · function

```
bool UPackage::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 461–461

```
461 Возвращает false
```

<a id="sym-1257512"></a>

## UPackage::IsInstanced

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 463 · function

```
bool UPackage::IsInstanced() const
```

AST · строки 463–467

```
465 Объявляет — const FName LoadedPathName = LoadedPath.GetPackageFName();
466 Возвращает !LoadedPathName.IsNone() && (LoadedPathName != GetFName())
```

<a id="sym-1257513"></a>

## UPackage::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 478 · prototype

```
void UPackage::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245106)

Комментарий исходника

```
Static class override of UObject::AddReferencedObjects
```

<a id="sym-1257514"></a>

## UPackage::SetLinker

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 488 · function

```
void UPackage::SetLinker(FLinkerLoad * InLinker)
```

AST · строки 488–500

```
490 Вызывает LLM_SCOPE_BYNAME(TEXT("Package/AdditionalInfo"))
491 Если (AdditionalInfo.IsValid())
493   Записывает в AdditionalInfo->LinkerLoad значение InLinker
495 Иначе
495   Если (InLinker != nullptr)
497     Записывает в AdditionalInfo значение MakeUnique<FAdditionalInfo>()
498     Записывает в AdditionalInfo->LinkerLoad значение InLinker
```

<a id="sym-1257515"></a>

## UPackage::SetLinkerPackageVersion

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 502 · function

```
void UPackage::SetLinkerPackageVersion(FPackageFileVersion InVersion)
```

AST · строки 502–514

```
504 Вызывает LLM_SCOPE_BYNAME(TEXT("Package/AdditionalInfo"))
505 Если (AdditionalInfo.IsValid())
507   Записывает в AdditionalInfo->LinkerPackageVersion значение MoveTemp(InVersion)
509 Иначе
509   Если (InVersion != GPackageFileUEVersion)
511     Записывает в AdditionalInfo значение MakeUnique<FAdditionalInfo>()
512     Записывает в AdditionalInfo->LinkerPackageVersion значение MoveTemp(InVersion)
```

<a id="sym-1257516"></a>

## UPackage::SetLinkerLicenseeVersion

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 516 · function

```
void UPackage::SetLinkerLicenseeVersion(int32 InVersion)
```

AST · строки 516–528

```
518 Вызывает LLM_SCOPE_BYNAME(TEXT("Package/AdditionalInfo"))
519 Если (AdditionalInfo.IsValid())
521   Записывает в AdditionalInfo->LinkerLicenseeVersion значение InVersion
523 Иначе
523   Если (InVersion != GPackageFileLicenseeUEVersion)
525     Записывает в AdditionalInfo значение MakeUnique<FAdditionalInfo>()
526     Записывает в AdditionalInfo->LinkerLicenseeVersion значение InVersion
```

<a id="sym-1257517"></a>

## UPackage::SetLinkerCustomVersions

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 530 · function

```
void UPackage::SetLinkerCustomVersions(FCustomVersionContainer InVersions)
```

AST · строки 530–542

```
532 Вызывает LLM_SCOPE_BYNAME(TEXT("Package/AdditionalInfo"))
533 Если (AdditionalInfo.IsValid())
535   Записывает в AdditionalInfo->LinkerCustomVersion значение MoveTemp(InVersions)
537 Иначе
537   Если (!InVersions.GetAllVersions().IsEmpty())
539     Записывает в AdditionalInfo значение MakeUnique<FAdditionalInfo>()
540     Записывает в AdditionalInfo->LinkerCustomVersion значение MoveTemp(InVersions)
```

<a id="sym-1257518"></a>

## UPackage::SetFileSize

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 544 · function

```
void UPackage::SetFileSize(int64 InFileSize)
```

AST · строки 544–556

```
546 Вызывает LLM_SCOPE_BYNAME(TEXT("Package/AdditionalInfo"))
547 Если (AdditionalInfo.IsValid())
549   Записывает в AdditionalInfo->FileSize значение InFileSize
551 Иначе
551   Если (InFileSize != 0)
553     Записывает в AdditionalInfo значение MakeUnique<FAdditionalInfo>()
554     Записывает в AdditionalInfo->FileSize значение MoveTemp(InFileSize)
```

<a id="sym-1257519"></a>

## UPackage::GetPIEInstanceID

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 563 · function

```
int32 UPackage::GetPIEInstanceID() const
```

AST · строки 563–570

```
565 Ветка препроцессора — #if WITH_EDITORONLY_DATA
566   Возвращает PIEInstanceID
567   Ветка препроцессора — #else
568     Возвращает INDEX_NONE
```

<a id="sym-1257520"></a>

## UPackage::SetPIEInstanceID

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 576 · function

```
void UPackage::SetPIEInstanceID(int32 InPIEInstanceID)
```

AST · строки 576–581

```
578 Ветка препроцессора — #if WITH_EDITORONLY_DATA
579   Записывает в PIEInstanceID значение InPIEInstanceID
```

<a id="sym-1257521"></a>

## UPackage::GetLinker

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 583 · function

```
FLinkerLoad * UPackage::GetLinker() const
```

AST · строки 583–586

```
585 Возвращает AdditionalInfo.IsValid() ? AdditionalInfo->LinkerLoad : nullptr
```

<a id="sym-1257522"></a>

## UPackage::GetLinkerPackageVersion

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 588 · function

```
const FPackageFileVersion & UPackage::GetLinkerPackageVersion() const
```

Границы Ctags · строки 588–591

```
590 Возвращает AdditionalInfo.IsValid() ? AdditionalInfo->LinkerPackageVersion : GPackageFileUEVersion
```

<a id="sym-1257523"></a>

## UPackage::GetLinkerLicenseeVersion

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 593 · function

```
int32 UPackage::GetLinkerLicenseeVersion() const
```

AST · строки 593–596

```
595 Возвращает AdditionalInfo.IsValid() ? AdditionalInfo->LinkerLicenseeVersion : GPackageFileLicenseeUEVersion
```

<a id="sym-1257524"></a>

## UPackage::GetLinkerCustomVersions

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 598 · function

```
const FCustomVersionContainer & UPackage::GetLinkerCustomVersions() const
```

Границы Ctags · строки 598–602

```
600 Объявляет — static FCustomVersionContainer EmptyVersions;
601 Возвращает AdditionalInfo.IsValid() ? AdditionalInfo->LinkerCustomVersion : EmptyVersions
```

<a id="sym-1257525"></a>

## UPackage::EmptyLinkerCustomVersion

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 605 · function

```
void UPackage::EmptyLinkerCustomVersion()
```

AST · строки 605–611

```
607 Если (AdditionalInfo.IsValid())
609   Вызывает AdditionalInfo->LinkerCustomVersion.Empty()
```

<a id="sym-1257526"></a>

## UPackage::SetLoadTime

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 617 · function

```
void UPackage::SetLoadTime(float InLoadTime)
```

AST · строки 617–622

```
619 Ветка препроцессора — #if !UE_BUILD_SHIPPING
620   Записывает в LoadTime значение InLoadTime
```

<a id="sym-1257527"></a>

## UPackage::GetLoadTime

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 629 · function

```
float UPackage::GetLoadTime() const
```

AST · строки 629–636

```
631 Ветка препроцессора — #if !UE_BUILD_SHIPPING
632   Возвращает LoadTime
633   Ветка препроцессора — #else
634     Возвращает 0.0f
```

<a id="sym-1257528"></a>

## UPackage::ClearDirtyFlag

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 641 · function

```
void UPackage::ClearDirtyFlag()
```

Выполняет присваивание bDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 641–644

```
643 Записывает в bDirty значение false
```

<a id="sym-1257529"></a>

## UPackage::SetDirtyFlag

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 649 · prototype

```
void UPackage::SetDirtyFlag(bool bIsDirty)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245104)

Комментарий исходника

```
Marks/Unmarks the package's bDirty flag, save the package to the transaction buffer if a transaction is ongoing
```

<a id="sym-1257530"></a>

## UPackage::IsDirty

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 656 · function

```
bool UPackage::IsDirty() const
```

AST · строки 656–659

```
658 Возвращает bDirty
```

<a id="sym-1257531"></a>

## UPackage::MarkAsNewlyCreated

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 665 · function

```
void UPackage::MarkAsNewlyCreated()
```

AST · строки 665–670

```
667 Вызывает MarkAsUnloaded()
668 Вызывает SetPackageFlags(PKG_NewlyCreated)
669 Вызывает SetFileSize(0)
```

<a id="sym-1257532"></a>

## UPackage::MarkAsUnloaded

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 675 · function

```
void UPackage::MarkAsUnloaded()
```

AST · строки 675–679

```
677 Записывает в bHasBeenFullyLoaded значение false
678 Вызывает ClearFlags(RF_WasLoaded)
```

<a id="sym-1257533"></a>

## UPackage::MarkAsFullyLoaded

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 685 · function

```
void UPackage::MarkAsFullyLoaded()
```

Выполняет присваивание bHasBeenFullyLoaded из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 685–688

```
687 Записывает в bHasBeenFullyLoaded значение true
```

<a id="sym-1257534"></a>

## UPackage::IsFullyLoaded

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 695 · prototype

```
bool UPackage::IsFullyLoaded() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245116)

Комментарий исходника

```
Returns whether the package is fully loaded.

@return true if fully loaded or no file associated on disk, false otherwise
```

<a id="sym-1257535"></a>

## UPackage::FullyLoad

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 700 · prototype

```
void UPackage::FullyLoad()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245113)

Комментарий исходника

```
Fully loads this package. Safe to call multiple times and won't clobber already loaded assets.
```

<a id="sym-1257536"></a>

## UPackage::GetLoadedPath

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 706 · prototype

```
const FPackagePath & UPackage::GetLoadedPath() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245114)

Комментарий исходника

```
Get the path this package was loaded from; may be different than packagename, and may not be set if the package
was not loaded from disk
```

<a id="sym-1257537"></a>

## UPackage::SetLoadedPath

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 711 · prototype

```
void UPackage::SetLoadedPath(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245115)

Комментарий исходника

```
Set the path this package was loaded from; typically called only by the linker during load
```

<a id="sym-1257538"></a>

## UPackage::SetCanBeImportedFlag

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 716 · function

```
void UPackage::SetCanBeImportedFlag(bool bInCanBeImported)
```

Выполняет присваивание bCanBeImported из bInCanBeImported. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 716–719

```
718 Записывает в bCanBeImported значение bInCanBeImported
```

<a id="sym-1257539"></a>

## UPackage::CanBeImported

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 726 · function

```
bool UPackage::CanBeImported() const
```

AST · строки 726–729

```
728 Возвращает bCanBeImported
```

<a id="sym-1257540"></a>

## UPackage::ThisContainsMap

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 734 · function

```
void UPackage::ThisContainsMap()
```

Передаёт управление SetPackageFlags с аргументами PKG_ContainsMap. Сам вызов записан как отдельная инструкция.

AST · строки 734–737

```
736 Вызывает SetPackageFlags(PKG_ContainsMap)
```

<a id="sym-1257541"></a>

## UPackage::ContainsMap

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 744 · function

```
bool UPackage::ContainsMap() const
```

Возвращает результат HasAnyPackageFlags с аргументами PKG_ContainsMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–747

```
746 Возвращает HasAnyPackageFlags(PKG_ContainsMap)
```

<a id="sym-1257542"></a>

## UPackage::ThisRequiresLocalizationGather

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 752 · function

```
void UPackage::ThisRequiresLocalizationGather(bool Value)
```

AST · строки 752–762

```
754 Если (Value)
756   Вызывает SetPackageFlags(PKG_RequiresLocalizationGather)
758 Иначе
760   Вызывает ClearPackageFlags(PKG_RequiresLocalizationGather)
```

<a id="sym-1257543"></a>

## UPackage::RequiresLocalizationGather

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 769 · function

```
bool UPackage::RequiresLocalizationGather() const
```

Возвращает результат HasAnyPackageFlags с аргументами PKG_RequiresLocalizationGather. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает HasAnyPackageFlags(PKG_RequiresLocalizationGather)
```

<a id="sym-1257544"></a>

## UPackage::ThisShouldLoadUncooked

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 780 · function

```
void UPackage::ThisShouldLoadUncooked(const FArchive & Ar)
```

AST · строки 780–786

```
782 Если (Ar.IsSaving() && Ar.IsCooking())
784   Вызывает SetPackageFlags(PKG_LoadUncooked)
```

<a id="sym-1257545"></a>

## UPackage::SetPackageFlagsTo

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 794 · function

```
void UPackage::SetPackageFlagsTo(uint32 NewFlags)
```

AST с фрагментами · строки 794–821

```
796 Объявляет — uint32 OldFlags = GetPackageFlags();
799 Если (NewFlags == OldFlags)
801   Завершает вызов без значения
804 Если (AutoRTFM::IsClosed())
806   Операция — UE_AUTORTFM_OPEN { OldFlags = PackageFlagsPrivate.exchange(NewFlags, std::memory_order_relaxed); }
812   Вызывает AutoRTFM::OnAbort([this, OldFlags] { PackageFlagsPrivate.store(OldFlags, std::memory_order_relaxed); })
817 Иначе
819   Вызывает PackageFlagsPrivate.store(NewFlags, std::memory_order_relaxed)
```

<a id="sym-1257546"></a>

## UPackage::SetPackageFlagsTo::__anon4de580870102

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 813 · function

```
UPackage::SetPackageFlagsTo::__anon4de580870102
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [this, OldFlags]
814 Вызывает PackageFlagsPrivate.store(OldFlags, std::memory_order_relaxed)
```

<a id="sym-1257547"></a>

## UPackage::SetPackageFlags

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 828 · function

```
void UPackage::SetPackageFlags(uint32 FlagsToSet)
```

AST с фрагментами · строки 828–863

```
830 Объявляет — uint32 OldFlags = GetPackageFlags();
831 Объявляет — uint32 NewFlags = OldFlags | FlagsToSet;
834 Если (NewFlags == OldFlags)
836   Завершает вызов без значения
839 Если (AutoRTFM::IsClosed())
841   Операция — UE_AUTORTFM_OPEN { OldFlags = PackageFlagsPrivate.fetch_or(FlagsToSet, std::memory_order_relaxed); }
847   Вызывает AutoRTFM::OnAbort([this, OldFlags, FlagsToSet] { uint32 MaskFlags = OldFlags; // Now just extract out the old flags that mattered (the ones we were setting). MaskFlags &= FlagsToSet; // And unmask the flags we didn't mention. MaskFlags |= ~FlagsToSet; PackageFlagsPrivate.fetch_and(MaskFlags, std::memory_order_relaxed); })
859 Иначе
861   Вызывает PackageFlagsPrivate.fetch_or(FlagsToSet, std::memory_order_relaxed)
```

<a id="sym-1257548"></a>

## UPackage::SetPackageFlags::__anon4de580870202

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 848 · function

```
UPackage::SetPackageFlags::__anon4de580870202
```

Лямбда AST · строки 848–857

```
847 Захват лямбды — [this, OldFlags, FlagsToSet]
849 Объявляет — uint32 MaskFlags = OldFlags;
852 Обновляет MaskFlags операцией &= с FlagsToSet
854 Обновляет MaskFlags операцией |= с ~FlagsToSet
856 Вызывает PackageFlagsPrivate.fetch_and(MaskFlags, std::memory_order_relaxed)
```

<a id="sym-1257549"></a>

## UPackage::ClearPackageFlags

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 870 · function

```
void UPackage::ClearPackageFlags(uint32 FlagsToClear)
```

AST с фрагментами · строки 870–903

```
872 Объявляет — uint32 OldFlags = GetPackageFlags();
873 Объявляет — uint32 NewFlags = OldFlags & ~FlagsToClear;
876 Если (NewFlags == OldFlags)
878   Завершает вызов без значения
881 Если (AutoRTFM::IsClosed())
883   Операция — UE_AUTORTFM_OPEN { OldFlags = PackageFlagsPrivate.fetch_and(~FlagsToClear, std::memory_order_relaxed); }
889   Вызывает AutoRTFM::OnAbort([this, OldFlags, FlagsToClear] { int32 MaskFlags = OldFlags; // Now just extract out the old flags that mattered (the ones we were setting). MaskFlags &= FlagsToClear; PackageFlagsPrivate.fetch_or(MaskFlags, std::memory_order_relaxed); })
899 Иначе
901   Вызывает PackageFlagsPrivate.fetch_and(~FlagsToClear, std::memory_order_relaxed)
```

<a id="sym-1257550"></a>

## UPackage::ClearPackageFlags::__anon4de580870302

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 890 · function

```
UPackage::ClearPackageFlags::__anon4de580870302
```

Лямбда AST · строки 890–897

```
889 Захват лямбды — [this, OldFlags, FlagsToClear]
891 Объявляет — int32 MaskFlags = OldFlags;
894 Обновляет MaskFlags операцией &= с FlagsToClear
896 Вызывает PackageFlagsPrivate.fetch_or(MaskFlags, std::memory_order_relaxed)
```

<a id="sym-1257551"></a>

## UPackage::HasAnyPackageFlags

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 913 · function

```
UE_FORCEINLINE_HINT bool UPackage::HasAnyPackageFlags(uint32 FlagsToCheck) const
```

AST · строки 913–916

```
915 Возвращает (GetPackageFlags() & FlagsToCheck) != 0
```

<a id="sym-1257552"></a>

## UPackage::HasAllPackagesFlags

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 924 · function

```
UE_FORCEINLINE_HINT bool UPackage::HasAllPackagesFlags(uint32 FlagsToCheck) const
```

AST · строки 924–927

```
926 Возвращает ((GetPackageFlags() & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1257553"></a>

## UPackage::GetPackageFlags

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 934 · function

```
uint32 UPackage::GetPackageFlags() const
```

AST с фрагментами · строки 934–944

```
936 Объявляет — uint32 Result = 0;
938 Операция — UE_AUTORTFM_OPEN { Result = PackageFlagsPrivate.load(std::memory_order_relaxed); }
943 Возвращает Result
```

<a id="sym-1257554"></a>

## UPackage::IsExternallyReferenceable

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 949 · function

```
UE_FORCEINLINE_HINT bool UPackage::IsExternallyReferenceable() const
```

AST · строки 949–952

```
951 Возвращает GetAssetAccessSpecifier() == EAssetAccessSpecifier::Public
```

<a id="sym-1257555"></a>

## UPackage::SetIsExternallyReferenceable

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 959 · function

```
UE_FORCEINLINE_HINT void UPackage::SetIsExternallyReferenceable(bool bValue)
```

Передаёт управление SetAssetAccessSpecifier с аргументами bValue ? EAssetAccessSpecifier::Public : EAssetAccessSpecifier::Private. Сам вызов записан как отдельная инструкция.

AST · строки 959–962

```
961 Вызывает SetAssetAccessSpecifier(bValue ? EAssetAccessSpecifier::Public : EAssetAccessSpecifier::Private)
```

<a id="sym-1257556"></a>

## UPackage::GetAssetAccessSpecifier

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 965 · function

```
EAssetAccessSpecifier UPackage::GetAssetAccessSpecifier() const
```

AST · строки 965–977

```
967 Если (HasAnyPackageFlags(PKG_NotExternallyReferenceable))
969   Возвращает EAssetAccessSpecifier::Private
971 Иначе
971   Если (HasAnyPackageFlags(PKG_AccessSpecifierEpicInternal))
973     Возвращает EAssetAccessSpecifier::EpicInternal
976 Возвращает EAssetAccessSpecifier::Public
```

<a id="sym-1257557"></a>

## UPackage::SetAssetAccessSpecifier

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 985 · function

```
bool UPackage::SetAssetAccessSpecifier(const EAssetAccessSpecifier InAccessSpecifier)
```

AST · строки 985–1008

```
987 Если (GetAssetAccessSpecifier() == InAccessSpecifier)
989   Возвращает false
992 Ветка препроцессора — #if WITH_EDITOR
993   Вызывает Modify()
996 Вызывает ClearPackageFlags(PKG_NotExternallyReferenceable | PKG_AccessSpecifierEpicInternal)
998 Если (EAssetAccessSpecifier::Private == InAccessSpecifier)
1000   Вызывает SetPackageFlags(PKG_NotExternallyReferenceable)
1002 Иначе
1002   Если (EAssetAccessSpecifier::EpicInternal == InAccessSpecifier)
1004     Вызывает SetPackageFlags(PKG_AccessSpecifierEpicInternal)
1007 Возвращает true
```

<a id="sym-1257558"></a>

## UPackage::HasThumbnailMap

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1012 · function

```
bool UPackage::HasThumbnailMap() const
```

Возвращает результат ThumbnailMap.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1015

```
1014 Возвращает ThumbnailMap.IsValid()
```

<a id="sym-1257559"></a>

## UPackage::GetThumbnailMap

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1018 · function

```
const FThumbnailMap & UPackage::GetThumbnailMap() const
```

Границы Ctags · строки 1018–1022

```
1020 Вызывает check( HasThumbnailMap() )
1021 Возвращает *ThumbnailMap
```

<a id="sym-1257560"></a>

## UPackage::AccessThumbnailMap

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1025 · function

```
FThumbnailMap & UPackage::AccessThumbnailMap()
```

Границы Ctags · строки 1025–1029

```
1027 Вызывает check( HasThumbnailMap() )
1028 Возвращает *ThumbnailMap
```

<a id="sym-1257561"></a>

## UPackage::SetThumbnailMap

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1032 · function

```
void UPackage::SetThumbnailMap(TUniquePtr<FThumbnailMap> InThumbnailMap)
```

AST · строки 1032–1035

```
1034 Записывает в ThumbnailMap значение MoveTemp(InThumbnailMap)
```

<a id="sym-1257562"></a>

## UPackage::GetPersistentGuid

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1038 · function

```
UE_FORCEINLINE_HINT FGuid UPackage::GetPersistentGuid() const
```

AST · строки 1038–1041

```
1040 Возвращает PersistentGuid
```

<a id="sym-1257563"></a>

## UPackage::SetPersistentGuid

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1043 · function

```
UE_FORCEINLINE_HINT void UPackage::SetPersistentGuid(FGuid NewPersistentGuid)
```

Выполняет присваивание PersistentGuid из NewPersistentGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1043–1046

```
1045 Записывает в PersistentGuid значение NewPersistentGuid
```

<a id="sym-1257564"></a>

## UPackage::GetSavedHash

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1049 · prototype

```
FIoHash UPackage::GetSavedHash() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245120)

Комментарий исходника

```
Hash of the package's .uasset/.umap file when it was last saved by the editor.
```

<a id="sym-1257565"></a>

## UPackage::SetSavedHash

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1050 · prototype

```
void UPackage::SetSavedHash(const FIoHash & InSavedHash)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245121)

<a id="sym-1257566"></a>

## UPackage::GetReloadDelegates

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1054 · function

```
const TArray<UFunction * > & UPackage::GetReloadDelegates() const
```

Границы Ctags · строки 1054–1057

```
1056 Возвращает Delegates
```

<a id="sym-1257567"></a>

## UPackage::SetReloadDelegates

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1059 · function

```
void UPackage::SetReloadDelegates(TArray<UFunction * > InDelegates)
```

AST · строки 1059–1062

```
1061 Записывает в Delegates значение MoveTemp(InDelegates)
```

<a id="sym-1257568"></a>

## UPackage::GetWorldTileInfo

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1066 · function

```
FWorldTileInfo * UPackage::GetWorldTileInfo() const
```

AST · строки 1066–1069

```
1068 Возвращает AdditionalInfo.IsValid() ? AdditionalInfo->WorldTileInfo.Get() : nullptr
```

<a id="sym-1257569"></a>

## UPackage::SetWorldTileInfo

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1072 · function

```
void UPackage::SetWorldTileInfo(TUniquePtr<FWorldTileInfo> InWorldTileInfo)
```

AST · строки 1072–1084

```
1074 Вызывает LLM_SCOPE_BYNAME(TEXT("Package/AdditionalInfo"))
1075 Если (AdditionalInfo.IsValid())
1077   Записывает в AdditionalInfo->WorldTileInfo значение MoveTemp(InWorldTileInfo)
1079 Иначе
1079   Если (InWorldTileInfo.IsValid())
1081     Записывает в AdditionalInfo значение MakeUnique<FAdditionalInfo>()
1082     Записывает в AdditionalInfo->WorldTileInfo значение MoveTemp(InWorldTileInfo)
```

<a id="sym-1257570"></a>

## UPackage::GetFileSize

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1087 · function

```
UE_FORCEINLINE_HINT int64 UPackage::GetFileSize() const
```

AST · строки 1087–1090

```
1089 Возвращает AdditionalInfo.IsValid() ? AdditionalInfo->FileSize : 0
```

<a id="sym-1257571"></a>

## UPackage::GetChunkIDs

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1093 · function

```
const TArray<int32> & UPackage::GetChunkIDs() const
```

Границы Ctags · строки 1093–1101

```
1095 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1096   Возвращает ChunkIDs
1097   Ветка препроцессора — #else
1098     Объявляет — static TArray<int32> Dummy;
1099     Возвращает Dummy
```

<a id="sym-1257572"></a>

## UPackage::SetChunkIDs

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1104 · function

```
UE_FORCEINLINE_HINT void UPackage::SetChunkIDs(const TArray<int32> & InChunkIDs)
```

AST · строки 1104–1109

```
1106 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1107   Записывает в ChunkIDs значение InChunkIDs
```

<a id="sym-1257573"></a>

## UPackage::GetPackageId

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1112 · function

```
UE_FORCEINLINE_HINT FPackageId UPackage::GetPackageId() const
```

AST · строки 1112–1115

```
1114 Возвращает PackageId
```

<a id="sym-1257574"></a>

## UPackage::SetPackageId

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1118 · function

```
UE_FORCEINLINE_HINT void UPackage::SetPackageId(FPackageId InPackageId)
```

Выполняет присваивание PackageId из InPackageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1118–1121

```
1120 Записывает в PackageId значение InPackageId
```

<a id="sym-1257575"></a>

## UPackage::GetPackageIdToLoad

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1124 · function

```
UE_FORCEINLINE_HINT FPackageId UPackage::GetPackageIdToLoad() const
```

AST · строки 1124–1127

```
1126 Возвращает FPackageId::FromName(LoadedPath.GetPackageFName())
```

<a id="sym-1257576"></a>

## UPackage::FindAssetInPackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1133 · prototype

```
UObject * UPackage::FindAssetInPackage(EObjectFlags RequiredTopLevelFlags=RF_NoFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245107)

Комментарий исходника

```
Utility function to find Asset in this package, if any
@return the asset in the package, if any
```

<a id="sym-1257577"></a>

## UPackage::GetExternalPackages

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1139 · prototype

```
TArray<UPackage * > UPackage::GetExternalPackages() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245109)

Комментарий исходника

```
Return the list of packages found assigned to object outer-ed to the top level objects of this package
@return the array of external packages
```

<a id="sym-1257578"></a>

## UPackage::GetMetaData

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1152 · prototype

```
FMetaData & UPackage::GetMetaData()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245112)

Комментарий исходника

```
Gets (after possibly creating) a metadata object for this package

@param	bAllowLoadObject				Can load an object to find it's FMetaData if not currently loaded.

@return A valid FMetaData pointer for all objects in this package
```

<a id="sym-1257579"></a>

## UPackage::SaveAsync

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1169 · prototype

```
UE::Tasks::TTask<FSavePackageResultStruct> UPackage::SaveAsync(UPackage * InPackage,UObject * InAsset,const TCHAR * InFilename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247567)

Комментарий исходника

```
Save one specific object asynchronously (along with any objects it references contained within the same Outer) into an Unreal package.

@param	InPackage		the package to save the asset into
@param	InAsset			the asset that should be saved into the package
@param	Filename		the name to use for the new package file
@param	SaveArgs		Extended arguments to control the save
@see		FSavePackageContext

@return	A task containing a FSavePackageResultStruct enum value with the result of saving a package as well as extra data

@note         Some tasks might need to execute on the gamethread. If the engine isn't ticking, it might be required
              to pump the gamethread task queue manually. (i.e. FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread) or similar).
```

<a id="sym-1257580"></a>

## UPackage::Save

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1183 · prototype

```
FSavePackageResultStruct UPackage::Save(UPackage * InOuter,UObject * InAsset,const TCHAR * Filename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247571)

Комментарий исходника

```
Save one specific object (along with any objects it references contained within the same Outer) into an Unreal package.

@param	InOuter			the outer to use for the new package
@param	InAsset			the object that should be saved into the package
@param	Filename		the name to use for the new package file
@param	SaveArgs		Extended arguments to control the save
@see		FSavePackageContext

@return	FSavePackageResultStruct enum value with the result of saving a package as well as extra data
```

<a id="sym-1257581"></a>

## UPackage::SaveConcurrent

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1190 · prototype

```
ESavePackageResult UPackage::SaveConcurrent(TArrayView<FPackageSaveInfo> InPackages,const FSavePackageArgs & SaveArgs,TArray<FSavePackageResultStruct> & OutResults)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247572)

Комментарий исходника

```
Save a list of packages concurrently.
SaveConcurrent is currently experimental and shouldn't be used until it can safely replace Save.
```

<a id="sym-1257582"></a>

## UPackage::SavePackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1204 · prototype

```
bool UPackage::SavePackage(UPackage * InOuter,UObject * InAsset,const TCHAR * Filename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247498)

Комментарий исходника

```
Save one specific object (along with any objects it references contained within the same Outer) into an Unreal package.

@param	InOuter			the outer to use for the new package
@param	InAsset			the object that should be saved into the package
@param	Filename		the name to use for the new package file
@param	SaveArgs		Extended arguments to control the save
@see		FSavePackageContext

@return	true if the package was saved successfully.
```

<a id="sym-1257583"></a>

## UPackage::WaitForAsyncFileWrites

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1208 · prototype

```
void UPackage::WaitForAsyncFileWrites()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247459)

Комментарий исходника

```
Wait for any SAVE_Async file writes to complete *
```

<a id="sym-1257584"></a>

## UPackage::HasAsyncFileWrites

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1211 · prototype

```
bool UPackage::HasAsyncFileWrites()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247460)

Комментарий исходника

```
Return true if SAVE_Async file writes are pending *
```

<a id="sym-1257585"></a>

## UPackage::IsEmptyPackage

Source/Runtime/CoreUObject/Public/UObject/Package.h, строка 1220 · prototype

```
bool UPackage::IsEmptyPackage(UPackage * Package,const UObject * LastReferencer=NULL)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247461)

Комментарий исходника

```
Determines if a package contains no more assets.

@param Package			the package to test
@param LastReferencer	the optional last UObject referencer to this package. This object will be excluded when determining if the package is empty
@return true if Package contains no more assets.
```

<a id="sym-1257586"></a>

## FGenerationInfo::FGenerationInfo

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 44 · prototype

```
FGenerationInfo::FGenerationInfo(int32 InExportCount,int32 InNameCount)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243970)

Комментарий исходника

```
Constructor
```

<a id="sym-1257587"></a>

## FGenerationInfo::Serialize

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 49 · prototype

```
void FGenerationInfo::Serialize(FArchive & Ar,const struct FPackageFileSummary & Summary)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243971)

Комментарий исходника

```
I/O function
we use a function instead of operator<< so we can pass in the package file summary for version tests, since archive version hasn't been set yet
```

<a id="sym-1257588"></a>

## FGenerationInfo::Serialize

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 50 · prototype

```
void FGenerationInfo::Serialize(FStructuredArchive::FSlot Slot,const struct FPackageFileSummary & Summary)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243972)

<a id="sym-1257589"></a>

## FPackageFileSummary::FPackageFileSummary

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 291 · prototype

```
FPackageFileSummary::FPackageFileSummary()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245122)

Комментарий исходника

```
Constructor
```

<a id="sym-1257590"></a>

## FPackageFileSummary::FPackageFileSummary

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 295 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPackageFileSummary::FPackageFileSummary(FPackageFileSummary &&)
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257591"></a>

## FPackageFileSummary::FPackageFileSummary

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 296 · prototype

```
FPackageFileSummary::FPackageFileSummary(const FPackageFileSummary &)
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257592"></a>

## FPackageFileSummary::operator =

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 297 · prototype

```
FPackageFileSummary & FPackageFileSummary::operator =(FPackageFileSummary &&)
```

Явное объявление · строки 297–297

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257593"></a>

## FPackageFileSummary::operator =

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 298 · prototype

```
FPackageFileSummary & FPackageFileSummary::operator =(const FPackageFileSummary &)
```

Явное объявление · строки 298–298

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257594"></a>

## FPackageFileSummary::GetFileVersionUE

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 301 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPackageFileVersion FPackageFileSummary::GetFileVersionUE() const
```

AST · строки 301–304

```
303 Возвращает FileVersionUE
```

<a id="sym-1257595"></a>

## FPackageFileSummary::GetFileVersionLicenseeUE

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 306 · function

```
int32 FPackageFileSummary::GetFileVersionLicenseeUE() const
```

AST · строки 306–309

```
308 Возвращает FileVersionLicenseeUE
```

<a id="sym-1257596"></a>

## FPackageFileSummary::GetCustomVersionContainer

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 311 · function

```
const FCustomVersionContainer & FPackageFileSummary::GetCustomVersionContainer() const
```

Границы Ctags · строки 311–314

```
313 Возвращает CustomVersionContainer
```

<a id="sym-1257597"></a>

## FPackageFileSummary::SetCustomVersionContainer

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 316 · prototype

```
void FPackageFileSummary::SetCustomVersionContainer(const FCustomVersionContainer & InContainer)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245130)

<a id="sym-1257598"></a>

## FPackageFileSummary::SetFileVersions

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 319 · prototype

```
void FPackageFileSummary::SetFileVersions(const int32 EpicUE4,const int32 EpicUE5,const int32 LicenseeUE,const bool bInSaveUnversioned=false)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245131)

Комментарий исходника

```
Used to manually set the package file and licensee versions
```

<a id="sym-1257599"></a>

## FPackageFileSummary::SetToLatestFileVersions

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 322 · function

```
void FPackageFileSummary::SetToLatestFileVersions(const bool bInSaveUnversioned)
```

AST · строки 322–328

```
324 Записывает в FileVersionUE значение GPackageFileUEVersion
325 Записывает в FileVersionLicenseeUE значение GPackageFileLicenseeUEVersion
327 Записывает в bUnversioned значение bInSaveUnversioned
```

<a id="sym-1257600"></a>

## FPackageFileSummary::IsFileVersionTooOld

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 331 · function

```
bool FPackageFileSummary::IsFileVersionTooOld() const
```

Результат определяет оператор < для левого операнда FileVersionUE и правого операнда VER_UE4_OLDEST_LOADABLE_PACKAGE.

AST · строки 331–334

```
333 Возвращает FileVersionUE < VER_UE4_OLDEST_LOADABLE_PACKAGE
```

<a id="sym-1257601"></a>

## FPackageFileSummary::IsFileVersionTooNew

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 337 · function

```
bool FPackageFileSummary::IsFileVersionTooNew() const
```

AST · строки 337–340

```
339 Возвращает FileVersionUE.FileVersionUE4 > GPackageFileUEVersion.FileVersionUE4 || FileVersionUE.FileVersionUE5 > GPackageFileUEVersion.FileVersionUE5
```

<a id="sym-1257602"></a>

## FPackageFileSummary::IsFileVersionValid

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 346 · prototype

```
bool FPackageFileSummary::IsFileVersionValid() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245132)

Комментарий исходника

```
Returns false if the summary is unversioned and the current process does not support that. 
If this returns false and the summary was loaded from disk then the serialization of the summary was aborted early!
```

<a id="sym-1257603"></a>

## FPackageFileSummary::GetPackageFlags

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 349 · function

```
uint32 FPackageFileSummary::GetPackageFlags() const
```

AST · строки 349–352

```
351 Возвращает PackageFlags
```

<a id="sym-1257604"></a>

## FPackageFileSummary::SetPackageFlags

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 355 · prototype

```
void FPackageFileSummary::SetPackageFlags(uint32 InPackageFlags)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245133)

Комментарий исходника

```
Set the summary package flags while stripping out temporary flags (i.e. NewlyCreated, IsSaving)
```

<a id="sym-1257605"></a>

## FPackageFileSummary::GetSavedHash

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 359 · prototype

```
FIoHash FPackageFileSummary::GetSavedHash() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245126)

Комментарий исходника

```
Hash of the package's .uasset/.umap file when it was last saved by the editor.
```

<a id="sym-1257606"></a>

## FPackageFileSummary::SetSavedHash

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 360 · prototype

```
void FPackageFileSummary::SetSavedHash(const FIoHash & InSavedHash)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245127)

<a id="sym-1257607"></a>

## FPackageFileSummary::GetSavedHashRelativeOffset

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 361 · prototype

```
int64 FPackageFileSummary::GetSavedHashRelativeOffset() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245128)

<a id="sym-1257608"></a>

## FPackageFileSummary::InvalidateFileVersion

Source/Runtime/CoreUObject/Public/UObject/PackageFileSummary.h, строка 375 · function

```
void FPackageFileSummary::InvalidateFileVersion()
```

AST · строки 375–378

```
377 Записывает в FileVersionUE значение FPackageFileVersion::CreateUE4Version((EUnrealEngineObjectUE4Version)(VER_UE4_OLDEST_LOADABLE_PACKAGE - 1))
```

<a id="sym-1257609"></a>

## FReloadPackageData::FReloadPackageData

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 27 · function

```
FReloadPackageData::FReloadPackageData()
```

AST · строки 27–31

```
28 Инициализирует — : PackageToReload(nullptr) , LoadFlags(LOAD_None)
30 Пустое тело функции.
```

<a id="sym-1257610"></a>

## FReloadPackageData::FReloadPackageData

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 33 · function

```
FReloadPackageData::FReloadPackageData(UPackage * InPackageToReload,const uint32 InLoadFlags)
```

AST · строки 33–37

```
34 Инициализирует — : PackageToReload(InPackageToReload) , LoadFlags(InLoadFlags)
36 Пустое тело функции.
```

<a id="sym-1257611"></a>

## FPackageReloadedEvent::FPackageReloadedEvent

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 69 · function

```
FPackageReloadedEvent::FPackageReloadedEvent(const UPackage * InOldPackage,const UPackage * InNewPackage,TMap<UObject *,UObject * > InRepointedObjects)
```

AST · строки 69–75

```
70 Инициализирует — : OldPackage(InOldPackage) , NewPackage(InNewPackage) , RepointedObjects(ObjectPtrWrap(MoveTemp(InRepointedObjects))) , ObjectReferencers()
74 Пустое тело функции.
```

<a id="sym-1257612"></a>

## FPackageReloadedEvent::GetOldPackage

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 80 · function

```
UE_FORCEINLINE_HINT const UPackage * FPackageReloadedEvent::GetOldPackage() const
```

AST · строки 80–83

```
82 Возвращает OldPackage
```

<a id="sym-1257613"></a>

## FPackageReloadedEvent::GetNewPackage

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 88 · function

```
UE_FORCEINLINE_HINT const UPackage * FPackageReloadedEvent::GetNewPackage() const
```

AST · строки 88–91

```
90 Возвращает NewPackage
```

<a id="sym-1257614"></a>

## FPackageReloadedEvent::GetRepointedObjects

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 96 · function

```
UE_FORCEINLINE_HINT const TMap<UObject *,UObject * > & FPackageReloadedEvent::GetRepointedObjects() const
```

Возвращает результат ObjectPtrDecay с аргументами RepointedObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–99

```
98 Возвращает ObjectPtrDecay(RepointedObjects)
```

<a id="sym-1257615"></a>

## FPackageReloadedEvent::GetRepointedObject

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 106 · function

```
bool FPackageReloadedEvent::GetRepointedObject(InObjectType * InObject,OutObjectType * & OutRepointedObject) const
```

AST · строки 106–110

```
108 Операция — static_assert(TPointerIsConvertibleFromTo<InObjectType, const volatile UObject>::Value && TPointerIsConvertibleFromTo<OutObjectType, const volatile UObject>::Value, "FPackageReloadedEvent::GetRepointedObject can only be used with UObject types");
109 Возвращает GetRepointedObjectInternal((const UObject*)InObject, (const UObject*&)OutRepointedObject)
```

<a id="sym-1257616"></a>

## FPackageReloadedEvent::RepointObject

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 117 · function

```
bool FPackageReloadedEvent::RepointObject(ObjectType * & Object) const
```

AST · строки 117–121

```
119 Операция — static_assert(TPointerIsConvertibleFromTo<ObjectType, const volatile UObject>::Value, "FPackageReloadedEvent::RepointObject can only be used with UObject types");
120 Возвращает GetRepointedObjectInternal((const UObject*)Object, (const UObject*&)Object)
```

<a id="sym-1257617"></a>

## FPackageReloadedEvent::GetObjectReferencers

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 127 · function

```
UE_FORCEINLINE_HINT const TArray<TWeakObjectPtr<UObject>> & FPackageReloadedEvent::GetObjectReferencers() const
```

Границы Ctags · строки 127–130

```
129 Возвращает ObjectReferencers
```

<a id="sym-1257618"></a>

## FPackageReloadedEvent::AddObjectReferencer

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 135 · function

```
UE_FORCEINLINE_HINT void FPackageReloadedEvent::AddObjectReferencer(UObject * InObject)
```

Передаёт управление ObjectReferencers.AddUnique с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает ObjectReferencers.AddUnique(InObject)
```

<a id="sym-1257619"></a>

## FPackageReloadedEvent::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 140 · function

```
void FPackageReloadedEvent::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами RepointedObjects. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает Collector.AddReferencedObjects(RepointedObjects)
```

<a id="sym-1257620"></a>

## FPackageReloadedEvent::GetRepointedObjectInternal

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 146 · function

```
bool FPackageReloadedEvent::GetRepointedObjectInternal(const UObject * InObject,const UObject * & OutRepointedObject) const
```

AST · строки 146–154

```
148 Если (InObject && RepointedObjects.Contains(InObject))
150   Записывает в OutRepointedObject значение RepointedObjects[InObject]
151   Возвращает true
153 Возвращает false
```

<a id="sym-1257621"></a>

## SortPackagesForReload

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 167 · prototype

```
void SortPackagesForReload(TArray<UPackage * > & PackagesToReload)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245168)

Комментарий исходника

```
Given an array of packages, sort them so that dependencies will be processed before the packages that depend on them.

@param	PackagesToReload		Array of packages to sort. Will be replaced with the sorted data.
```

<a id="sym-1257622"></a>

## ReloadPackage

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 177 · prototype

```
UPackage * ReloadPackage(UPackage * InPackageToReload,const uint32 InLoadFlags)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245169)

Комментарий исходника

```
Checks to see if a package has been loaded, and if so, unloads it before loading it again. Does nothing if the package isn't currently loaded.

@param	InPackageToReload		Pointer to the package to reload (pointer will become invalid if the package is reloaded successfully).
@param	InLoadFlags				Flags controlling loading behavior for the replacement package.

@return	Reloaded package if successful, null otherwise.
```

<a id="sym-1257623"></a>

## ReloadPackages

Source/Runtime/CoreUObject/Public/UObject/PackageReload.h, строка 187 · prototype

```
void ReloadPackages(const TArrayView<FReloadPackageData> & InPackagesToReload,TArray<UPackage * > & OutReloadedPackages,const int32 InNumPackagesPerBatch=1)
```

Комментарий исходника

```
Given an array of packages, checks to see if each package has been loaded, and if so, unloads it before loading it again. Does nothing if the package isn't currently loaded.
@note This doesn't re-order the loads to make sure that dependencies are re-loaded first, you must handle that in your calling code (@see SortPackagesForReload).

@param	InPackagesToReload		Array of packages to reload.
@param	OutReloadedPackages		Array of new package pointers. An entry will be present for every item from InPackagesToReload, however they may be null.
@param	InNumPackagesPerBatch	The number of packages to process before running a pointer fix-up and GC. More packages per-batch will process faster, but consume more memory.
```

<a id="sym-1257624"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 36 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPackageResourceManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1257625"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 37 · prototype

```
DECLARE_DELEGATE_RetVal(IPackageResourceManager *,FSetPackageResourceManager)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (IPackageResourceManager *,FSetPackageResourceManager). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1257626"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnClearPackageResourceManager)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClearPackageResourceManager). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1257627"></a>

## ExtensionToPackageFormat

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 49 · prototype

```
EPackageFormat ExtensionToPackageFormat(EPackageExtension Extension)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245242)

<a id="sym-1257628"></a>

## FOpenPackageResult::CopyMetaData

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 67 · function

```
void FOpenPackageResult::CopyMetaData(const FOpenPackageResult & Other)
```

AST · строки 67–71

```
69 Записывает в Format значение Other.Format
70 Записывает в bNeedsEngineVersionChecks значение Other.bNeedsEngineVersionChecks
```

<a id="sym-1257629"></a>

## FOpenAsyncPackageResult::FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 90 · prototype

```
FOpenAsyncPackageResult::FOpenAsyncPackageResult()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257630"></a>

## FOpenAsyncPackageResult::FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 91 · prototype

```
FOpenAsyncPackageResult::FOpenAsyncPackageResult(const FOpenAsyncPackageResult &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1257631"></a>

## FOpenAsyncPackageResult::FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 92 · prototype

```
FOpenAsyncPackageResult::FOpenAsyncPackageResult(FOpenAsyncPackageResult &&)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257632"></a>

## FOpenAsyncPackageResult::operator =

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 93 · prototype

```
FOpenAsyncPackageResult & FOpenAsyncPackageResult::operator =(const FOpenAsyncPackageResult &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1257633"></a>

## FOpenAsyncPackageResult::operator =

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 94 · prototype

```
FOpenAsyncPackageResult & FOpenAsyncPackageResult::operator =(FOpenAsyncPackageResult &&)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257634"></a>

## FOpenAsyncPackageResult::FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 96 · prototype

```
FOpenAsyncPackageResult::FOpenAsyncPackageResult(TUniquePtr<IAsyncReadFileHandle> && InHandle,EPackageFormat InFormat,bool bInNeedsEngineVersionChecks=true)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245243)

<a id="sym-1257635"></a>

## FOpenAsyncPackageResult::~FOpenAsyncPackageResult

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 97 · prototype

```
FOpenAsyncPackageResult::~FOpenAsyncPackageResult()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245244)

<a id="sym-1257636"></a>

## FOpenAsyncPackageResult::CopyMetaData

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 99 · function

```
void FOpenAsyncPackageResult::CopyMetaData(const FOpenPackageResult & Other)
```

AST · строки 99–103

```
101 Записывает в Format значение Other.Format
102 Записывает в bNeedsEngineVersionChecks значение Other.bNeedsEngineVersionChecks
```

<a id="sym-1257637"></a>

## IPackageResourceManager::Get

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 127 · prototype

```
IPackageResourceManager & IPackageResourceManager::Get()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245220)

Комментарий исходника

```
Returns the package resource manager. It is illegal to call Get before calling initialize.
```

<a id="sym-1257638"></a>

## IPackageResourceManager::~IPackageResourceManager

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 128 · prototype

```
IPackageResourceManager::~IPackageResourceManager()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257639"></a>

## IPackageResourceManager::SupportsLocalOnlyPaths

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 138 · prototype

```
bool IPackageResourceManager::SupportsLocalOnlyPaths()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257640"></a>

## IPackageResourceManager::SupportsPackageOnlyPaths

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 148 · prototype

```
bool IPackageResourceManager::SupportsPackageOnlyPaths()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257641"></a>

## IPackageResourceManager::DoesPackageExist

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 158 · prototype

```
bool IPackageResourceManager::DoesPackageExist(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245225)

Комментарий исходника

```
Report whether the package exists

@param PackagePath The package to look for
@param OutUpdatedPath If non-null and the package is found, PackagePath is copied into this path (noop if
       OutUpdatedPath == &PackagePath), and if the package exists, the specific extension found is set
@return true if the package exists, else false
```

<a id="sym-1257642"></a>

## IPackageResourceManager::FileSize

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 168 · prototype

```
int64 IPackageResourceManager::FileSize(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245226)

Комментарий исходника

```
Report the payload size of the package

@param PackagePath The package to look for
@param OutUpdatedPath If non-null and the package is found, PackagePath is copied into this path (noop if
       OutUpdatedPath == &PackagePath), and if the package exists, the specific extension found is set
@return The size in bytes of the package, or INDEX_NONE if it isn't found
```

<a id="sym-1257643"></a>

## IPackageResourceManager::OpenReadPackage

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 179 · prototype

```
FOpenPackageResult IPackageResourceManager::OpenReadPackage(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245227)

Комментарий исходника

```
Open an FArchive to read the bytes of the package

@param PackagePath The package to look for
@param OutUpdatedPath If non-null and the package is found, PackagePath is copied into this path (noop if
       OutUpdatedPath == &PackagePath), and if the package exists, the specific extension found is set
@return An FOpenPackageResult, with Result.Archive == archive for the bytes of the package or nullptr
        if it isn't found, and with other data describing the returned archive (see FOpenPackageResult)
```

<a id="sym-1257644"></a>

## IPackageResourceManager::OpenAsyncReadPackage

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 193 · prototype

```
FOpenAsyncPackageResult IPackageResourceManager::OpenAsyncReadPackage(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245228)

Комментарий исходника

```
Open an IAsyncReadFileHandle to asynchronously read the bytes of the package

If the PackagePath specifies the extension, this call does not hit the disk/network or block.
Otherwise, this call will read from network/disk to find the extension
This call will always return a non-null handle, even if the package does not exist

@param PackagePath The package to look for
@return An FOpenAsyncPackageResult, with Handle that will read from the package if it exists,
        or will be in the canceled state if the package does not exist, and with other data
        describing the returned archive (see FOpenAsyncPackageResult)
```

<a id="sym-1257645"></a>

## IPackageResourceManager::OpenMappedHandleToPackage

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 206 · prototype

```
IMappedFileHandle * IPackageResourceManager::OpenMappedHandleToPackage(const FPackagePath & PackagePath,FPackagePath * OutUpdatedPath=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245229)

Комментарий исходника

```
Open an IMappedFileHandle to the package, if the PackageResourceManager supports it

Will return nullptr if the package does not exist or if the PackageResourceManager
does not support MappedFilesHandles

@param PackagePath The package to look for
@param OutUpdatedPath If non-null and the package is found, PackagePath is copied into this path (noop if
       OutUpdatedPath == &PackagePath), and if the package exists, the specific extension found is set
@return IMappedFileHandle* or nullptr
```

<a id="sym-1257646"></a>

## IPackageResourceManager::TryMatchCaseOnDisk

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 218 · prototype

```
bool IPackageResourceManager::TryMatchCaseOnDisk(const FPackagePath & PackagePath,FPackagePath * OutNormalizedPath=nullptr)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257647"></a>

## IPackageResourceManager::OpenReadExternalResource

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 228 · prototype

```
TUniquePtr<FArchive> IPackageResourceManager::OpenReadExternalResource(EPackageExternalResource ResourceType,FStringView Identifier)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257648"></a>

## IPackageResourceManager::OpenAsyncReadExternalResource

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 243 · prototype

```
FOpenAsyncPackageResult IPackageResourceManager::OpenAsyncReadExternalResource(EPackageExternalResource ResourceType,FStringView Identifier)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257649"></a>

## IPackageResourceManager::DoesExternalResourceExist

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 254 · prototype

```
bool IPackageResourceManager::DoesExternalResourceExist(EPackageExternalResource ResourceType,FStringView Identifier)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257650"></a>

## IPackageResourceManager::FindPackagesRecursive

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 270 · prototype

```
void IPackageResourceManager::FindPackagesRecursive(TArray<FPackagePath> & OutPackages,FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FStringView BasenameWildcard)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245230)

Комментарий исходника

```
Search the given subdirectory of a package mount for all packages with the given package basename in the
package repository

@param OutPackages The list of packages found
@param PackageMount The package name of the mount point to look under
@param FileMount The local file path of the mount point to look under, must be the local file path that
       corresponds to PackageMount
@param RootRelPath A relative path from PackageMount that specifies the subdirectory of the mount point to use
       as the root of the search
@param BasenameWildcard The basenamewithoutpath to look for
BasenameWildcard can not include path or extension; / and . are invalid characters
BasenameWildcard can include *?-type wildcards (FString::MatchesWildcard)
```

<a id="sym-1257651"></a>

## IPackageResourceManager::IteratePackagesInPath

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 288 · prototype

```
void IPackageResourceManager::IteratePackagesInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackagePathVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245231)

Комментарий исходника

```
Call the callback on all packages in the package repository that are in the given subdirectory of a package mount

@param PackageMount The package name of the mount point's to look under
@param FileMount The local file path of the mount point to look under,
       must be the local file path that corresponds to PackageMount
@param RootRelPath A relative path from PackageMount that specifies the subdirectory of the mount point to use
       as the root of the search
@param Callback The callback called on each package
```

<a id="sym-1257652"></a>

## IPackageResourceManager::IteratePackagesInLocalOnlyDirectory

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 299 · prototype

```
void IPackageResourceManager::IteratePackagesInLocalOnlyDirectory(FStringView RootDir,FPackagePathVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245233)

Комментарий исходника

```
Call the callback on all packages in the given local path

PackageResourceManagers that do not support LocalOnly paths will return without calling the Callback

@param RootDir The local path on disk to search
@param Callback The callback called on each package
```

<a id="sym-1257653"></a>

## IPackageResourceManager::IteratePackagesStatInPath

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 312 · prototype

```
void IPackageResourceManager::IteratePackagesStatInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackagePathStatVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245235)

Комментарий исходника

```
Call the callback - with stat data - on all packages in the package repository that are in the given
subdirectory of a package mount

@param PackageMount The package name of the mount point's to look under
@param FileMount The local file path of the mount point to look under, must be the local file path that
       corresponds to PackageMount
@param RootRelPath A relative path from PackageMount that specifies the subdirectory of the mount point to use
       as the root of the search
@param Callback The callback called on each package
```

<a id="sym-1257654"></a>

## IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 325 · prototype

```
void IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory(FStringView RootDir,FPackagePathStatVisitor Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245237)

Комментарий исходника

```
Call the callback - with stat data - on all packages in the given local path

PackageResourceManagers that do not support LocalOnly paths will return without calling the Callback

@param RootDir The local path on disk to search
@param Callback The callback called on each package
@param bOutSupported If nonnull, receives a true or false value for whether this PackageResourceManager supports
       searching LocalOnlyDirectories
```

<a id="sym-1257655"></a>

## IPackageResourceManager::Initialize

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 331 · prototype

```
void IPackageResourceManager::Initialize()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245223)

Комментарий исходника

```
Call during engine startup to choose the appropriate PackageResourceManager for the current configuration and
construct it and bind it to be returned from Get
```

<a id="sym-1257656"></a>

## IPackageResourceManager::Shutdown

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 337 · prototype

```
void IPackageResourceManager::Shutdown()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245224)

Комментарий исходника

```
Call during engine shutdown to free the PackageResourceManager that was created by Initialize; Get will 
and return nullptr from this point on
```

<a id="sym-1257657"></a>

## IPackageResourceManager::GetSetPackageResourceManagerDelegate

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 339 · prototype

```
FSetPackageResourceManager & IPackageResourceManager::GetSetPackageResourceManagerDelegate()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245221)

<a id="sym-1257658"></a>

## IPackageResourceManager::GetOnClearPackageResourceManagerDelegate

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 340 · prototype

```
FOnClearPackageResourceManager & IPackageResourceManager::GetOnClearPackageResourceManagerDelegate()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245222)

<a id="sym-1257659"></a>

## IPackageResourceManager::DoesPackageExist

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 344 · prototype

```
bool IPackageResourceManager::DoesPackageExist(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257660"></a>

## IPackageResourceManager::FileSize

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 348 · prototype

```
int64 IPackageResourceManager::FileSize(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257661"></a>

## IPackageResourceManager::OpenReadPackage

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 352 · prototype

```
FOpenPackageResult IPackageResourceManager::OpenReadPackage(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257662"></a>

## IPackageResourceManager::OpenAsyncReadPackage

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 356 · prototype

```
FOpenAsyncPackageResult IPackageResourceManager::OpenAsyncReadPackage(const FPackagePath & PackagePath,FBulkDataCookedIndex CookedIndex,EPackageSegment PackageSegment)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257663"></a>

## IPackageResourceManager::OpenMappedHandleToPackage

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 359 · prototype

```
IMappedFileHandle * IPackageResourceManager::OpenMappedHandleToPackage(const FPackagePath & PackagePath,EPackageSegment PackageSegment,FPackagePath * OutUpdatedPath=nullptr)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257664"></a>

## IPackageResourceManager::FindPackagesRecursive

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 363 · prototype

```
void IPackageResourceManager::FindPackagesRecursive(TArray<TPair<FPackagePath,EPackageSegment>> & OutPackages,FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FStringView BasenameWildcard)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257665"></a>

## IPackageResourceManager::IteratePackagesInPath

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 372 · prototype

```
void IPackageResourceManager::IteratePackagesInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackageSegmentVisitor Callback)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257666"></a>

## IPackageResourceManager::IteratePackagesInLocalOnlyDirectory

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 376 · prototype

```
void IPackageResourceManager::IteratePackagesInLocalOnlyDirectory(FStringView RootDir,FPackageSegmentVisitor Callback)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257667"></a>

## IPackageResourceManager::IteratePackagesStatInPath

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 379 · prototype

```
void IPackageResourceManager::IteratePackagesStatInPath(FStringView PackageMount,FStringView FileMount,FStringView RootRelPath,FPackageSegmentStatVisitor Callback)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257668"></a>

## IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 383 · prototype

```
void IPackageResourceManager::IteratePackagesStatInLocalOnlyDirectory(FStringView RootDir,FPackageSegmentStatVisitor Callback)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1257669"></a>

## IPackageResourceManager::TryRegisterPreloadableArchive

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 403 · prototype

```
bool IPackageResourceManager::TryRegisterPreloadableArchive(const FPackagePath & PackagePath,const TSharedPtr<FPreloadableArchive> & PreloadableArchive,const FOpenPackageResult & PackageFormat)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245239)

Комментарий исходника

```
Try to register the given FPreloadableFile instance to handle the next call to TryTakePreloadableArchive for its PackagePath

Only works on PackagePaths with PackageName, will fail on unmounted LocalOnly paths.
Will fail if the instance has not been initialized or if another instance has already registered for the PackagePath.
Return whether the instance is currently registered. Returns true if the instance was already registered.
Registered files are referenced-counted, and the reference will not be dropped until
TryTakePreloadableArchive or UnRegister is called

@param PackagePath The path to registry to return the Archive
@param PreloadableArchive The archive to return from TryTakePreloadableArchive
@param PackageFormat The format of the archive, as returned from OpenReadPackage
@return True if and only if the archive is now registered for the packagepath, False if the packagepath could
        not be registered or a different archive was already registered
```

<a id="sym-1257670"></a>

## IPackageResourceManager::TryTakePreloadableArchive

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 415 · prototype

```
bool IPackageResourceManager::TryTakePreloadableArchive(const FPackagePath & PackagePath,FOpenPackageResult & OutResult)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245240)

Комментарий исходника

```
Look up an FPreloadableFile instance registered for the given PackagePath, and return an FOpenPackageResult from it

If found, removes the registration so no future call to TryTakePreloadableArchive can use the same FArchive.
If the instance is in PreloadHandle mode, the Lower-Level FArchive will be detached from the FPreloadableFile
and returned using DetachLowerLevel.
If the instance is in PreloadBytes mode, a ProxyArchive will be returned that forwards call to the FPreloadableFile
instance.
```

<a id="sym-1257671"></a>

## IPackageResourceManager::UnRegisterPreloadableArchive

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 422 · prototype

```
bool IPackageResourceManager::UnRegisterPreloadableArchive(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245241)

Комментарий исходника

```
Remove any FPreloadableArchive instance that is registered for the given PackagePath.

@return True if there was an archive registered for the PackagePath
```

<a id="sym-1257672"></a>

## IsEditorDomainEnabled

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManager.h, строка 441 · prototype

```
EEditorDomainEnabled IsEditorDomainEnabled()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245245)

Комментарий исходника

```
Report whether the EditorDomain is enabled by config, for systems that need to behave differently if editordomain
will be enabled and need to know before the PackageResourceManager is constructed.
```

<a id="sym-1257673"></a>

## MakePackageResourceManagerFile

Source/Runtime/CoreUObject/Public/UObject/PackageResourceManagerFile.h, строка 14 · prototype

```
IPackageResourceManager * MakePackageResourceManagerFile()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245270)

Комментарий исходника

```
Create an FPackageResourceManagerFile, which implements the IPackageResourceManager interface by reading from the local files on disk.
This is the most natural implementation, but does not support e.g. caching of upgrade steps or more efficient formats.
FPackageResourceManagerFile is kept private for implentation hiding, and this function is the only public way to access it.
```

<a id="sym-1257674"></a>

## UE::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 125 · prototype

```
UE::ENUM_CLASS_FLAGS(EPayloadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1257675"></a>

## UE::Private::FLookupTableEntry::FLookupTableEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 142 · prototype

```
UE::Private::FLookupTableEntry::FLookupTableEntry()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257676"></a>

## UE::Private::FLookupTableEntry::FLookupTableEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 143 · prototype

```
UE::Private::FLookupTableEntry::FLookupTableEntry(const FIoHash & InIdentifier,uint64 InRawSize)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245310)

<a id="sym-1257677"></a>

## UE::Private::FLookupTableEntry::Serialize

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 145 · prototype

```
void UE::Private::FLookupTableEntry::Serialize(FArchive & Ar,EPackageTrailerVersion PackageTrailerVersion)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245311)

<a id="sym-1257678"></a>

## UE::Private::FLookupTableEntry::IsLocal

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 147 · function

```
bool UE::Private::FLookupTableEntry::IsLocal() const
```

Результат определяет оператор == для левого операнда AccessMode и правого операнда EPayloadAccessMode::Local.

AST · строки 147–150

```
149 Возвращает AccessMode == EPayloadAccessMode::Local
```

<a id="sym-1257679"></a>

## UE::Private::FLookupTableEntry::IsReferenced

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 152 · function

```
bool UE::Private::FLookupTableEntry::IsReferenced() const
```

Результат определяет оператор == для левого операнда AccessMode и правого операнда EPayloadAccessMode::Referenced.

AST · строки 152–155

```
154 Возвращает AccessMode == EPayloadAccessMode::Referenced
```

<a id="sym-1257680"></a>

## UE::Private::FLookupTableEntry::IsVirtualized

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 157 · function

```
bool UE::Private::FLookupTableEntry::IsVirtualized() const
```

Результат определяет оператор == для левого операнда AccessMode и правого операнда EPayloadAccessMode::Virtualized.

AST · строки 157–160

```
159 Возвращает AccessMode == EPayloadAccessMode::Virtualized
```

<a id="sym-1257681"></a>

## UE::FPackageTrailerBuilder::CreateFromTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 213 · prototype

```
FPackageTrailerBuilder UE::FPackageTrailerBuilder::CreateFromTrailer(const class FPackageTrailer & Trailer,FArchive & Ar,FString DebugContext)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245312)

Комментарий исходника

```
Creates a builder from a pre-existing FPackageTrailer.
Payloads stored locally in the source trailer will be loaded from disk via the provided archive so that the
builder can write them to any future trailer that it creates.

@param Trailer		The trailer to create the builder from
@param Ar			An archive that the trailer can use to load payloads from 
@param DebugContext	The name or path of the of the file that owns the trailer. Used for error messages.
```

<a id="sym-1257682"></a>

## UE::FPackageTrailerBuilder::CreateReferenceToTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 223 · prototype

```
TUniquePtr<UE::FPackageTrailerBuilder> UE::FPackageTrailerBuilder::CreateReferenceToTrailer(const class FPackageTrailer & Trailer,FString DebugContext)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245313)

Комментарий исходника

```
Creates a builder from a pre-existing FPackageTrailer that will will reference the local payloads of the
source trailer. 
This means that there is no need to load the payloads.

@param Trailer		The trailer to create the reference from.
@param DebugContext	The name or path of the of the file that owns the trailer. Used for error messages.
```

<a id="sym-1257683"></a>

## UE::FPackageTrailerBuilder::FPackageTrailerBuilder

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 225 · prototype

```
UE::FPackageTrailerBuilder::FPackageTrailerBuilder()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257684"></a>

## UE::FPackageTrailerBuilder::FPackageTrailerBuilder

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 226 · prototype

```
UE::FPackageTrailerBuilder::FPackageTrailerBuilder(FString && DebugContext)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245314)

<a id="sym-1257685"></a>

## UE::FPackageTrailerBuilder::~FPackageTrailerBuilder

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 227 · prototype

```
UE::FPackageTrailerBuilder::~FPackageTrailerBuilder()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257686"></a>

## UE::FPackageTrailerBuilder::AddPayload

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 240 · prototype

```
void UE::FPackageTrailerBuilder::AddPayload(const FIoHash & Identifier,FCompressedBuffer Payload,UE::Virtualization::EPayloadFilterReason Filter,AdditionalDataCallback && Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245315)

Комментарий исходника

```
Adds a payload to the builder to be written to the trailer. Duplicate payloads will be discarded and only a 
single instance stored in the trailer.

@param Identifier	The identifier of the payload
@param Payload		The payload data
@param Flags			The custom flags to be applied to the payload
@param Callback		This callback will be invoked once the FPackageTrailer has been built and appended to disk.
```

<a id="sym-1257687"></a>

## UE::FPackageTrailerBuilder::AddPayload

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 241 · prototype

```
void UE::FPackageTrailerBuilder::AddPayload(const FIoHash & Identifier,FCompressedBuffer Payload,UE::Virtualization::EPayloadFilterReason Filter)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245316)

<a id="sym-1257688"></a>

## UE::FPackageTrailerBuilder::AddVirtualizedPayload

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 251 · prototype

```
void UE::FPackageTrailerBuilder::AddVirtualizedPayload(const FIoHash & Identifier,int64 RawSize)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245317)

Комментарий исходника

```
Adds an already virtualized payload to the builder to be written to the trailer. When the trailer is written
the payload will have EPayloadAccessMode::Virtualized set as it's access mode. It is assumed that the payload
is already stored in the virtualization backends and it is up to the calling code to confirm this.
Duplicate payloads will be discarded and only a single instance stored in the trailer.

@param Identifier	The identifier of the payload
@param RawSize		The size of the payload (in bytes) when uncompressed
```

<a id="sym-1257689"></a>

## UE::FPackageTrailerBuilder::UpdatePayloadAsLocal

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 262 · prototype

```
bool UE::FPackageTrailerBuilder::UpdatePayloadAsLocal(const FIoHash & Identifier,FCompressedBuffer Payload)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245318)

Комментарий исходника

```
Allows the caller to replace a payload in the builder that is already marked as virtualized and replace it
with one that will be stored locally.

@param Identifier	The identifier of the payload
@param Payload		The content of the payload

@return true if a virtualized payload was replaced, false if the payload was not in the builder at all
```

<a id="sym-1257690"></a>

## UE::FPackageTrailerBuilder::BuildAndAppendTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 269 · prototype

```
bool UE::FPackageTrailerBuilder::BuildAndAppendTrailer(FLinkerSave * Linker,FArchive & DataArchive)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245319)

Комментарий исходника

```
@param ExportsArchive	The linker associated with the package being written to disk.
@param DataArchive		The archive where the package data has been written to. This is where the FPackageTrailer will be written to
@return True if the builder was created and appended successfully and false if any error was encountered
```

<a id="sym-1257691"></a>

## UE::FPackageTrailerBuilder::BuildAndAppendTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 280 · prototype

```
bool UE::FPackageTrailerBuilder::BuildAndAppendTrailer(FLinkerSave * Linker,FArchive & DataArchive,int64 & InOutArchiveOffset)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245320)

Комментарий исходника

```
@param ExportsArchive		The linker associated with the package being written to disk.
@param DataArchive			The archive where the package data has been written to. This is where the FPackageTrailer will be written to
@param InOutArchiveOffset	The offset at which the trailer is written in the archive. In this function version, DataArchive might
							be an archive for the entire archive, or it might be a separate archive solely for the package trailer.
							The caller must provide the initial value with the accumulated offset, and the function will increment this
							value by how many bytes are written to DataArchive.
@return True if the builder was created and appended successfully and false if any error was encountered
```

<a id="sym-1257692"></a>

## UE::FPackageTrailerBuilder::IsEmpty

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 283 · prototype

```
bool UE::FPackageTrailerBuilder::IsEmpty() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245321)

Комментарий исходника

```
Returns if the builder has any payload entries or not
```

<a id="sym-1257693"></a>

## UE::FPackageTrailerBuilder::IsLocalPayloadEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 285 · prototype

```
bool UE::FPackageTrailerBuilder::IsLocalPayloadEntry(const FIoHash & Identifier) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245322)

<a id="sym-1257694"></a>

## UE::FPackageTrailerBuilder::IsReferencedPayloadEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 286 · prototype

```
bool UE::FPackageTrailerBuilder::IsReferencedPayloadEntry(const FIoHash & Identifier) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245323)

<a id="sym-1257695"></a>

## UE::FPackageTrailerBuilder::IsVirtualizedPayloadEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 287 · prototype

```
bool UE::FPackageTrailerBuilder::IsVirtualizedPayloadEntry(const FIoHash & Identifier) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245324)

<a id="sym-1257696"></a>

## UE::FPackageTrailerBuilder::CalculateTrailerLength

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 295 · prototype

```
uint64 UE::FPackageTrailerBuilder::CalculateTrailerLength()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245325)

Комментарий исходника

```
Returns the length of the trailer (in bytes) that the builder would currently create.

NOTE: At the moment this is not const as we need to check for and remove duplicate
payload entries as we do this before building the trailer not when gathering the entry info.
```

<a id="sym-1257697"></a>

## UE::FPackageTrailerBuilder::GetNumPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 298 · prototype

```
int32 UE::FPackageTrailerBuilder::GetNumPayloads() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245326)

Комментарий исходника

```
Returns the total number of payload entries in the builder
```

<a id="sym-1257698"></a>

## UE::FPackageTrailerBuilder::GetNumLocalPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 301 · prototype

```
int32 UE::FPackageTrailerBuilder::GetNumLocalPayloads() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245327)

Комментарий исходника

```
Returns the number of payload entries in the builder with the access mode EPayloadAccessMode::Local
```

<a id="sym-1257699"></a>

## UE::FPackageTrailerBuilder::GetNumReferencedPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 303 · prototype

```
int32 UE::FPackageTrailerBuilder::GetNumReferencedPayloads() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245328)

Комментарий исходника

```
Returns the number of payload entries in the builder with the access mode EPayloadAccessMode::Referenced
```

<a id="sym-1257700"></a>

## UE::FPackageTrailerBuilder::GetNumVirtualizedPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 305 · prototype

```
int32 UE::FPackageTrailerBuilder::GetNumVirtualizedPayloads() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245329)

Комментарий исходника

```
Returns the number of payload entries in the builder with the access mode EPayloadAccessMode::Virtualized
```

<a id="sym-1257701"></a>

## UE::FPackageTrailerBuilder::GetDebugContext

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 308 · function

```
const FString & UE::FPackageTrailerBuilder::GetDebugContext() const
```

Границы Ctags · строки 308–311

```
310 Возвращает DebugContext
```

<a id="sym-1257702"></a>

## UE::FPackageTrailerBuilder::LocalEntry::LocalEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 318 · prototype

```
UE::FPackageTrailerBuilder::LocalEntry::LocalEntry()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257703"></a>

## UE::FPackageTrailerBuilder::LocalEntry::LocalEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 319 · function

```
UE::FPackageTrailerBuilder::LocalEntry::LocalEntry(FCompressedBuffer && InPayload,Virtualization::EPayloadFilterReason InFilterFlags)
```

AST · строки 319–324

```
320 Инициализирует — : Payload(InPayload) , FilterFlags(InFilterFlags)
322 Пустое тело функции.
```

<a id="sym-1257704"></a>

## UE::FPackageTrailerBuilder::LocalEntry::~LocalEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 325 · prototype

```
UE::FPackageTrailerBuilder::LocalEntry::~LocalEntry()
```

Явное объявление · строки 325–325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257705"></a>

## UE::FPackageTrailerBuilder::ReferencedEntry::ReferencedEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 334 · prototype

```
UE::FPackageTrailerBuilder::ReferencedEntry::ReferencedEntry()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257706"></a>

## UE::FPackageTrailerBuilder::ReferencedEntry::ReferencedEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 335 · function

```
UE::FPackageTrailerBuilder::ReferencedEntry::ReferencedEntry(int64 InOffset,int64 InCompressedSize,int64 InRawSize)
```

AST · строки 335–341

```
336 Инициализирует — : Offset(InOffset) , CompressedSize(InCompressedSize) , RawSize(InRawSize)
339 Пустое тело функции.
```

<a id="sym-1257707"></a>

## UE::FPackageTrailerBuilder::ReferencedEntry::~ReferencedEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 342 · prototype

```
UE::FPackageTrailerBuilder::ReferencedEntry::~ReferencedEntry()
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257708"></a>

## UE::FPackageTrailerBuilder::VirtualizedEntry::VirtualizedEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 353 · prototype

```
UE::FPackageTrailerBuilder::VirtualizedEntry::VirtualizedEntry()
```

Явное объявление · строки 353–353

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257709"></a>

## UE::FPackageTrailerBuilder::VirtualizedEntry::VirtualizedEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 354 · function

```
UE::FPackageTrailerBuilder::VirtualizedEntry::VirtualizedEntry(int64 InRawSize)
```

AST · строки 354–358

```
355 Инициализирует — : RawSize(InRawSize)
356 Пустое тело функции.
```

<a id="sym-1257710"></a>

## UE::FPackageTrailerBuilder::VirtualizedEntry::~VirtualizedEntry

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 359 · prototype

```
UE::FPackageTrailerBuilder::VirtualizedEntry::~VirtualizedEntry()
```

Явное объявление · строки 359–359

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257711"></a>

## UE::FPackageTrailerBuilder::CalculatePotentialHeaderSize

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 365 · prototype

```
uint32 UE::FPackageTrailerBuilder::CalculatePotentialHeaderSize() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245330)

Комментарий исходника

```
Returns the total length of the header if we were to build a trailer right now
```

<a id="sym-1257712"></a>

## UE::FPackageTrailerBuilder::CalculatePotentialPayloadSize

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 367 · prototype

```
uint64 UE::FPackageTrailerBuilder::CalculatePotentialPayloadSize() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245331)

Комментарий исходника

```
Returns the total length of all payloads combined if we were to build a trailer right now
```

<a id="sym-1257713"></a>

## UE::FPackageTrailerBuilder::RemoveDuplicateEntries

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 369 · prototype

```
void UE::FPackageTrailerBuilder::RemoveDuplicateEntries()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245332)

<a id="sym-1257714"></a>

## UE::FPackageTrailer::TryLoadFromPackage

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 396 · prototype

```
bool UE::FPackageTrailer::TryLoadFromPackage(const FPackagePath & PackagePath,FPackageTrailer & OutTrailer)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245333)

Комментарий исходника

```
Try to load a trailer from a given package path. Note that it will always try to load the trailer from the workspace domain
```

<a id="sym-1257715"></a>

## UE::FPackageTrailer::TryLoadFromFile

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 399 · prototype

```
bool UE::FPackageTrailer::TryLoadFromFile(const FString & Path,FPackageTrailer & OutTrailer)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245334)

Комментарий исходника

```
Try to load a trailer from a given file path.
```

<a id="sym-1257716"></a>

## UE::FPackageTrailer::TryLoadFromArchive

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 402 · prototype

```
bool UE::FPackageTrailer::TryLoadFromArchive(FArchive & Ar,FPackageTrailer & OutTrailer)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245335)

Комментарий исходника

```
Try to load a trailer from a given archive. Assumes that the trailer is at the end of the archive
```

<a id="sym-1257717"></a>

## UE::FPackageTrailer::FPackageTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 404 · prototype

```
UE::FPackageTrailer::FPackageTrailer()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257718"></a>

## UE::FPackageTrailer::~FPackageTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 405 · prototype

```
UE::FPackageTrailer::~FPackageTrailer()
```

Явное объявление · строки 405–405

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257719"></a>

## UE::FPackageTrailer::FPackageTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 407 · prototype

```
UE::FPackageTrailer::FPackageTrailer(const FPackageTrailer & Other)
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257720"></a>

## UE::FPackageTrailer::operator =

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 408 · prototype

```
FPackageTrailer & UE::FPackageTrailer::operator =(const FPackageTrailer & Other)
```

Явное объявление · строки 408–408

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257721"></a>

## UE::FPackageTrailer::FPackageTrailer

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 410 · prototype

```
UE::FPackageTrailer::FPackageTrailer(FPackageTrailer && Other)
```

Явное объявление · строки 410–410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257722"></a>

## UE::FPackageTrailer::operator =

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 411 · prototype

```
FPackageTrailer & UE::FPackageTrailer::operator =(FPackageTrailer && Other)
```

Явное объявление · строки 411–411

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257723"></a>

## UE::FPackageTrailer::IsValid

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 417 · function

```
bool UE::FPackageTrailer::IsValid() const
```

Результат определяет оператор == для левого операнда Header.Tag и правого операнда FHeader::HeaderTag.

AST · строки 417–420

```
419 Возвращает Header.Tag == FHeader::HeaderTag
```

<a id="sym-1257724"></a>

## UE::FPackageTrailer::TryLoad

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 430 · prototype

```
bool UE::FPackageTrailer::TryLoad(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245336)

Комментарий исходника

```
Serializes the trailer from the given archive assuming that the seek position of the archive is already at the correct position
for the trailer.

@param Ar	The archive to load the trailer from
@return		True if a valid trailer was found and was able to be loaded, otherwise false. If the trailer was found but failed
			to load then the archive will be set to the error state.
```

<a id="sym-1257725"></a>

## UE::FPackageTrailer::TryLoadBackwards

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 440 · prototype

```
bool UE::FPackageTrailer::TryLoadBackwards(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245337)

Комментарий исходника

```
Serializes the trailer from the given archive BUT assumes that the seek position of the archive is at the end of the trailer
and so will attempt to read the footer first and use that to find the start of the trailer in order to read the header.

@param Ar	The archive to load the trailer from
@return		True if a valid trailer was found and was able to be loaded, otherwise false. If the trailer was found but failed
			to load then the archive will be set to the error state.
```

<a id="sym-1257726"></a>

## UE::FPackageTrailer::LoadLocalPayload

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 452 · prototype

```
FCompressedBuffer UE::FPackageTrailer::LoadLocalPayload(const FIoHash & Id,FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245338)

Комментарий исходника

```
Loads a payload that is stored locally within the package trailer. Payloads stored externally (either referenced
or virtualized) will not load.

@param Id The payload to load
@param Ar The archive from which the payload trailer was also loaded from

@return	The payload in the form of a FCompressedBuffer. If the payload does not exist in the trailer or is not
		stored locally in the trailer then the FCompressedBuffer will be null.
```

<a id="sym-1257727"></a>

## UE::FPackageTrailer::UpdatePayloadAsVirtualized

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 460 · prototype

```
bool UE::FPackageTrailer::UpdatePayloadAsVirtualized(const FIoHash & Identifier)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245339)

Комментарий исходника

```
Calling this indicates that the payload has been virtualized and will no longer be stored on disk. 

@param Identifier The payload that has been virtualized
@return True if the payload was in the trailer, otherwise false
```

<a id="sym-1257728"></a>

## UE::FPackageTrailer::ForEachPayload

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 465 · prototype

```
void UE::FPackageTrailer::ForEachPayload(TFunctionRef<void (const FIoHash &,uint64,uint64,EPayloadAccessMode,UE::Virtualization::EPayloadFilterReason)> Callback) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245340)

Комментарий исходника

```
Iterates over all payloads in the trailer and invokes the provoided callback on them
```

<a id="sym-1257729"></a>

## UE::FPackageTrailer::FindPayloadStatus

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 468 · prototype

```
EPayloadStatus UE::FPackageTrailer::FindPayloadStatus(const FIoHash & Id) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245341)

Комментарий исходника

```
Attempt to find the status of the given payload. @See EPayloadStatus
```

<a id="sym-1257730"></a>

## UE::FPackageTrailer::FindPayloadOffsetInFile

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 471 · prototype

```
int64 UE::FPackageTrailer::FindPayloadOffsetInFile(const FIoHash & Id) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245342)

Комментарий исходника

```
Returns the absolute offset of the payload in the package file, invalid and virtualized payloads will return INDEX_NONE
```

<a id="sym-1257731"></a>

## UE::FPackageTrailer::FindPayloadSizeOnDisk

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 474 · prototype

```
int64 UE::FPackageTrailer::FindPayloadSizeOnDisk(const FIoHash & Id) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245343)

Комментарий исходника

```
Returns the size of the payload on as stored on disk, invalid and virtualized payloads will return INDEX_NONE
```

<a id="sym-1257732"></a>

## UE::FPackageTrailer::GetTrailerLength

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 477 · prototype

```
int64 UE::FPackageTrailer::GetTrailerLength() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245344)

Комментарий исходника

```
Returns the total size of the of the trailer on disk in bytes
```

<a id="sym-1257733"></a>

## UE::FPackageTrailer::GetPayloadInfo

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 479 · prototype

```
FPayloadInfo UE::FPackageTrailer::GetPayloadInfo(const FIoHash & Id) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245345)

<a id="sym-1257734"></a>

## UE::FPackageTrailer::GetPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 482 · prototype

```
TArray<FIoHash> UE::FPackageTrailer::GetPayloads(EPayloadStorageType StorageType) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245346)

Комментарий исходника

```
Returns an array of the payloads with the given storage type. @See EPayloadStoragetype
```

<a id="sym-1257735"></a>

## UE::FPackageTrailer::GetNumPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 485 · prototype

```
int32 UE::FPackageTrailer::GetNumPayloads(EPayloadStorageType Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245347)

Комментарий исходника

```
Returns the number of payloads that the trailer owns with the given storage type. @See EPayloadStoragetype
```

<a id="sym-1257736"></a>

## UE::FPackageTrailer::GetPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 488 · prototype

```
TArray<FIoHash> UE::FPackageTrailer::GetPayloads(EPayloadFilter Filter) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245351)

Комментарий исходника

```
Returns an array of the payloads that match the given filter type. @See EPayloadFilter
```

<a id="sym-1257737"></a>

## UE::FPackageTrailer::GetNumPayloads

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 491 · prototype

```
int32 UE::FPackageTrailer::GetNumPayloads(EPayloadFilter Filter) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245352)

Комментарий исходника

```
Returns the number of payloads that the trailer owns that match the given filter type. @See EPayloadFilter
```

<a id="sym-1257738"></a>

## UE::FPackageTrailer::GetPackageTrailerOffset

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 494 · function

```
int64 UE::FPackageTrailer::GetPackageTrailerOffset() const
```

AST · строки 494–497

```
496 Возвращает PackageTrailerOffset
```

<a id="sym-1257739"></a>

## UE::FPackageTrailer::CreateFooter

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 554 · prototype

```
FFooter UE::FPackageTrailer::CreateFooter() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245354)

Комментарий исходника

```
Create a valid footer for the current trailer
```

<a id="sym-1257740"></a>

## UE::FindPayloadsInPackageFile

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 577 · prototype

```
bool UE::FindPayloadsInPackageFile(const FPackagePath & PackagePath,EPayloadStorageType Filter,TArray<FIoHash> & OutPayloadIds)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245357)

Комментарий исходника

```
Used to find the identifiers of the payload in a given package. Note that this will return the payloads included in the
package on disk and will not take into account any edits to the package if they are in memory and unsaved.

@param PackagePath	The package to look in.
@param Filter		What sort of payloads should be returned. @see EPayloadType
@param OutPayloadIds	This array will be filled with the FPayloadId values found in the package that passed the filter.
					Note that existing content in the array will be preserved. It is up to the caller to empty it.

@return 				True if the package was parsed successfully (although it might not have contained any payloads) and false if opening or parsing the package file failed.
```

<a id="sym-1257741"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 581 · function

```
TStringBuilderBase<CharType> & UE::operator <<(TStringBuilderBase<CharType> & Builder,EPayloadAccessMode Mode)
```

Границы Ctags · строки 581–600

```
583 Выбор ветви — switch (Mode)
585   Ветка UE::EPayloadAccessMode::Local
586     Операция — Builder << TEXT("Local")
587     Выходит из ближайшего цикла или switch — break;
588   Ветка UE::EPayloadAccessMode::Referenced
589     Операция — Builder << TEXT("Referenced")
590     Выходит из ближайшего цикла или switch — break;
591   Ветка UE::EPayloadAccessMode::Virtualized
592     Операция — Builder << TEXT("Virtualized")
593     Выходит из ближайшего цикла или switch — break;
594   Ветка default
595     Операция — Builder << TEXT("Invalid")
596     Выходит из ближайшего цикла или switch — break;
599 Возвращает Builder
```

<a id="sym-1257742"></a>

## LexToString

Source/Runtime/CoreUObject/Public/UObject/PackageTrailer.h, строка 605 · prototype

```
FString LexToString(UE::Virtualization::EPayloadFilterReason FilterFlags)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245358)

<a id="sym-1257743"></a>

## UE::CoreUObject::Private::FPackedObjectRef::FPackedObjectRef

Source/Runtime/CoreUObject/Public/UObject/PackedObjectRef.h, строка 18 · prototype

```
UE::CoreUObject::Private::FPackedObjectRef::FPackedObjectRef()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257744"></a>

## UE::CoreUObject::Private::FPackedObjectRef::FPackedObjectRef

Source/Runtime/CoreUObject/Public/UObject/PackedObjectRef.h, строка 20 · function

```
UE::CoreUObject::Private::FPackedObjectRef::FPackedObjectRef(UPTRINT InEncodedRef)
```

AST · строки 20–23

```
21 Инициализирует — : EncodedRef(InEncodedRef)
22 Пустое тело функции.
```

<a id="sym-1257745"></a>

## UE::CoreUObject::Private::FPackedObjectRef::operator ==

Source/Runtime/CoreUObject/Public/UObject/PackedObjectRef.h, строка 29 · function

```
bool UE::CoreUObject::Private::FPackedObjectRef::operator ==(FPackedObjectRef RHS) const
```

Результат определяет оператор == для левого операнда EncodedRef и правого операнда RHS.EncodedRef.

AST · строки 29–32

```
31 Возвращает EncodedRef == RHS.EncodedRef
```

<a id="sym-1257746"></a>

## UE::CoreUObject::Private::FPackedObjectRef::operator !=

Source/Runtime/CoreUObject/Public/UObject/PackedObjectRef.h, строка 34 · function

```
bool UE::CoreUObject::Private::FPackedObjectRef::operator !=(FPackedObjectRef RHS) const
```

Результат определяет оператор != для левого операнда EncodedRef и правого операнда RHS.EncodedRef.

AST · строки 34–37

```
36 Возвращает EncodedRef != RHS.EncodedRef
```

<a id="sym-1257747"></a>

## UE::CoreUObject::Private::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/PackedObjectRef.h, строка 39 · function

```
uint32 UE::CoreUObject::Private::GetTypeHash(FPackedObjectRef ObjectRef)
```

Возвращает результат GetTypeHashHelper с аргументами ObjectRef.EncodedRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает GetTypeHashHelper(ObjectRef.EncodedRef)
```

<a id="sym-1257748"></a>

## UE::CoreUObject::Private::FPackedObjectRef::IsNull

Source/Runtime/CoreUObject/Public/UObject/PackedObjectRef.h, строка 44 · function

```
bool UE::CoreUObject::Private::FPackedObjectRef::IsNull()
```

Результат определяет оператор == для левого операнда EncodedRef и правого операнда 0.

AST · строки 44–44

```
44 Возвращает EncodedRef == 0
```

<a id="sym-1257749"></a>

## PerPlatformProperty::Private::FNameFuncs::NameToKey

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 42 · function

```
FName PerPlatformProperty::Private::FNameFuncs::NameToKey(FName Name)
```

AST · строки 42–42

```
42 Возвращает Name
```

<a id="sym-1257750"></a>

## PerPlatformProperty::Private::FNameFuncs::SerializePerPlatformMap

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 45 · function

```
void PerPlatformProperty::Private::FNameFuncs::SerializePerPlatformMap(FArchive & Ar,TMap<FName,ValueType> & Map)
```

AST · строки 45–48

```
47 Операция — Ar << Map
```

<a id="sym-1257751"></a>

## PerPlatformProperty::Private::FNameFuncs::SerializePerPlatformMap

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 51 · function

```
void PerPlatformProperty::Private::FNameFuncs::SerializePerPlatformMap(FArchive & UnderlyingArchive,FStructuredArchive::FRecord & Record,TMap<FName,ValueType> & Map)
```

AST · строки 51–54

```
53 Операция — Record << SA_VALUE(TEXT("PerPlatform"), Map)
```

<a id="sym-1257752"></a>

## PPXPreviewOverrides::SetPPXPreviewOverrides

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 66 · prototype

```
void PPXPreviewOverrides::SetPPXPreviewOverrides(FName & InPerPlatformOverride,FName & InPerPlatformGroupOverride)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245360)

<a id="sym-1257753"></a>

## TPerPlatformProperty::GetValueForPlatform

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 82 · function

```
_ValueType TPerPlatformProperty::GetValueForPlatform(FName PlatformName) const
```

AST · строки 82–108

```
84 Объявляет — const _StructType* This = StaticCast<const _StructType*>(this);
85 Операция — using MapType = decltype(This->PerPlatform);
86 Операция — using KeyFuncs = typename PerPlatformProperty::Private::KeyFuncs<MapType>;
88 Объявляет — const _ValueType* Ptr = PlatformName != NAME_None ? This->PerPlatform.Find(PlatformName) : nullptr;
89 Если (Ptr == nullptr)
91   Ветка препроцессора — #if WITH_EDITOR
92     Объявляет — const FDataDrivenPlatformInfo& Info = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
93     Если (Info.PlatformGroupName != NAME_None)
95       Записывает в Ptr значение This->PerPlatform.Find(Info.PlatformGroupName)
97     Ветка препроцессора — #else
98       Ветка препроцессора — #if WITH_PREVIEW_PPX_DATA
99         Если (PPXPreviewOverrides::PerPlatformGroupOverride != NAME_None)
101           Записывает в Ptr значение This->PerPlatform.Find(PPXPreviewOverrides::PerPlatformGroupOverride)
107 Возвращает Ptr ? *Ptr : This->Default
```

<a id="sym-1257754"></a>

## TPerPlatformProperty::GetDefault

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 111 · function

```
_ValueType TPerPlatformProperty::GetDefault() const
```

AST · строки 111–115

```
113 Объявляет — const _StructType* This = StaticCast<const _StructType*>(this);
114 Возвращает This->Default
```

<a id="sym-1257755"></a>

## TPerPlatformProperty::GetValue

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 117 · function

```
_ValueType TPerPlatformProperty::GetValue() const
```

AST с фрагментами · строки 117–142

```
119 Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
120   Объявляет — FName PlatformName;
123   Если (UObject::OnGetPreviewPlatform.IsBound() && UObject::OnGetPreviewPlatform.Execute(PlatformName))
125     Возвращает GetValueForPlatform(PlatformName)
127   Фрагмент с неоднозначным синтаксисом — else
130 Ветка препроцессора — #if WITH_PREVIEW_PPX_DATA
131   Если (PPXPreviewOverrides::PerPlatformOverride != NAME_None || PPXPreviewOverrides::PerPlatformGroupOverride != NAME_None)
133     Возвращает GetValueForPlatform(PPXPreviewOverrides::PerPlatformOverride)
135   Фрагмент с неоднозначным синтаксисом — else
138 Объявляет — const _StructType* This = StaticCast<const _StructType*>(this);
139 Возвращает This->Default
```

<a id="sym-1257756"></a>

## TPerPlatformProperty::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 145 · function

```
bool TPerPlatformProperty::SerializeFromMismatchedTag(const FPropertyTag & Tag,FArchive & Ar)
```

AST · строки 145–156

```
147 Если (Tag.Type == _BasePropertyName)
149   Объявляет — _StructType* This = StaticCast<_StructType*>(this);
150   Объявляет — _ValueType OldValue;
151   Операция — Ar << OldValue
152   Записывает в *This значение _StructType(OldValue)
153   Возвращает true
155 Возвращает false
```

<a id="sym-1257757"></a>

## TPerPlatformProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 159 · function

```
bool TPerPlatformProperty::Serialize(FArchive & Ar)
```

AST · строки 159–163

```
161 Операция — Ar << *this
162 Возвращает true
```

<a id="sym-1257758"></a>

## TPerPlatformProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 166 · function

```
bool TPerPlatformProperty::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 166–170

```
168 Операция — Slot << *this
169 Возвращает true
```

<a id="sym-1257759"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 174 · prototype

```
FArchive & operator <<(FArchive & Ar,TPerPlatformProperty<_StructType,_ValueType,_BasePropertyName> & P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1257760"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 176 · prototype

```
void operator <<(FStructuredArchive::FSlot Slot,TPerPlatformProperty<_StructType,_ValueType,_BasePropertyName> & P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1257761"></a>

## FPerPlatformInt::GENERATED_USTRUCT_BODY

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 185 · prototype

```
FPerPlatformInt::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1257762"></a>

## FPerPlatformInt::FPerPlatformInt

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 195 · function

```
FPerPlatformInt::FPerPlatformInt()
```

AST · строки 195–198

```
196 Инициализирует — : Default(0)
197 Пустое тело функции.
```

<a id="sym-1257763"></a>

## FPerPlatformInt::FPerPlatformInt

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 200 · function

```
FPerPlatformInt::FPerPlatformInt(int32 InDefaultValue)
```

AST · строки 200–203

```
201 Инициализирует — : Default(InDefaultValue)
202 Пустое тело функции.
```

<a id="sym-1257764"></a>

## FPerPlatformInt::ToString

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 205 · prototype

```
FString FPerPlatformInt::ToString() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245361)

<a id="sym-1257765"></a>

## FPerPlatformFloat::GENERATED_USTRUCT_BODY

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 231 · prototype

```
FPerPlatformFloat::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1257766"></a>

## FPerPlatformFloat::FPerPlatformFloat

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 241 · function

```
FPerPlatformFloat::FPerPlatformFloat()
```

AST · строки 241–244

```
242 Инициализирует — : Default(0.f)
243 Пустое тело функции.
```

<a id="sym-1257767"></a>

## FPerPlatformFloat::FPerPlatformFloat

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 246 · function

```
FPerPlatformFloat::FPerPlatformFloat(float InDefaultValue)
```

AST · строки 246–249

```
247 Инициализирует — : Default(InDefaultValue)
248 Пустое тело функции.
```

<a id="sym-1257768"></a>

## FPerPlatformBool::GENERATED_USTRUCT_BODY

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 273 · prototype

```
FPerPlatformBool::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1257769"></a>

## FPerPlatformBool::FPerPlatformBool

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 283 · function

```
FPerPlatformBool::FPerPlatformBool()
```

AST · строки 283–286

```
284 Инициализирует — : Default(false)
285 Пустое тело функции.
```

<a id="sym-1257770"></a>

## FPerPlatformBool::FPerPlatformBool

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 288 · function

```
FPerPlatformBool::FPerPlatformBool(bool InDefaultValue)
```

AST · строки 288–291

```
289 Инициализирует — : Default(InDefaultValue)
290 Пустое тело функции.
```

<a id="sym-1257771"></a>

## FPerPlatformFrameRate::GENERATED_USTRUCT_BODY

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 314 · prototype

```
FPerPlatformFrameRate::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1257772"></a>

## FPerPlatformFrameRate::FPerPlatformFrameRate

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 324 · function

```
FPerPlatformFrameRate::FPerPlatformFrameRate()
```

AST · строки 324–327

```
325 Инициализирует — : Default(30, 1)
326 Пустое тело функции.
```

<a id="sym-1257773"></a>

## FPerPlatformFrameRate::FPerPlatformFrameRate

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 329 · function

```
FPerPlatformFrameRate::FPerPlatformFrameRate(FFrameRate InDefaultValue)
```

AST · строки 329–332

```
330 Инициализирует — : Default(InDefaultValue)
331 Пустое тело функции.
```

<a id="sym-1257774"></a>

## FPerPlatformFrameRate::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/PerPlatformProperties.h, строка 334 · function

```
bool FPerPlatformFrameRate::SerializeFromMismatchedTag(const FPropertyTag & Tag,FArchive & Ar)
```

AST · строки 334–347

```
336 Если (const UStruct* FrameRateStruct = FindObject<UStruct>(FTopLevelAssetPath("/Script/CoreUObject.FrameRate")))
338   Объявляет — FFrameRate Value;
339   Операция — Ar << Value.Denominator
340   Операция — Ar << Value.Numerator
341   Записывает в Default значение Value
343   Возвращает true
346 Возвращает false
```

<a id="sym-1257775"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/PerPlatformPropertiesImpl.inl, строка 23 · function

```
FArchive & operator <<(FArchive & Ar,TPerPlatformProperty<StructType,ValueType,BasePropertyName> & Property)
```

Границы Ctags с фрагментами · строки 23–89

```
25 Объявляет — bool bStripSerializeAllProperties = true;
26 Ветка препроцессора — #if WITH_EDITOR
27   Объявляет — bool bClientUsePreviewPPXData = false;
28   Если (Ar.IsCooking())
30     Объявляет — bool bIsClientOnly = Ar.CookingTarget()->IsClientOnly();
31     Объявляет — bool bIsServerOnly = Ar.CookingTarget()->IsServerOnly();
32     Объявляет — bool bHasEditorOnlyData = Ar.CookingTarget()->HasEditorOnlyData();
33     Если (bIsClientOnly || !(bIsClientOnly || bIsServerOnly || bHasEditorOnlyData))
35       Записывает в bClientUsePreviewPPXData значение Ar.CookingTarget()->GetConfigSystem()->GetBoolOrDefault(TEXT("CookedPreviewData"), TEXT("bClientUsePreviewPPXData"), false, GEngineIni)
38   Записывает в bStripSerializeAllProperties значение !bClientUsePreviewPPXData && Ar.IsCooking() && !Ar.IsSavingOptionalObject()
39   Ветка препроцессора — #elif WITH_PREVIEW_PPX_DATA
40     Записывает в bStripSerializeAllProperties значение false
43 Объявляет — StructType* This = StaticCast<StructType*>(&Property);
44 Операция — Ar << bStripSerializeAllProperties
45 Ветка препроцессора — #if WITH_EDITOR
46   Если (Ar.IsCooking() && !Ar.IsSavingOptionalObject())
49     Объявляет — ValueType Value = Property.GetValueForPlatform(*Ar.CookingTarget()->IniPlatformName());
50     Операция — Ar << Value
52   Фрагмент с неоднозначным синтаксисом — else
55 Операция — Ar << This->Default
58 Если (!bStripSerializeAllProperties)
60   Ветка препроцессора — #if WITH_EDITORONLY_DATA
61     Если (Ar.IsCooking() && !Ar.IsSavingOptionalObject())
63       Объявляет — TMap<FName, ValueType> ToBeCookedPerPlatform(This->PerPlatform);
64       Цикл — for (auto It = ToBeCookedPerPlatform.CreateIterator(); It; ++It)
66         Если (FDataDrivenPlatformInfoRegistry::GetPlatformInfo(It.Key()).bIsConfidential)
68           Вызывает It.RemoveCurrent()
71       Операция — Ar << ToBeCookedPerPlatform
73     Иначе
75       Операция — Ar << This->PerPlatform
77     Ветка препроцессора — #elif WITH_PREVIEW_PPX_DATA
79       Операция — Ar << This->PerPlatform
81       Ветка препроцессора — #else
83         Объявляет — TMap<FName, ValueType> TempPerPlatform;
84         Операция — Ar << TempPerPlatform
88 Возвращает Ar
```

<a id="sym-1257776"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/PerPlatformPropertiesImpl.inl, строка 93 · function

```
void operator <<(FStructuredArchive::FSlot Slot,TPerPlatformProperty<StructType,ValueType,BasePropertyName> & Property)
```

AST с фрагментами · строки 93–156

```
95 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
96 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
97 Объявляет — bool bStripSerializeAllProperties = true;
98 Ветка препроцессора — #if WITH_EDITOR
99   Объявляет — bool bClientUsePreviewPPXData = false;
100   Если (Ar.IsCooking())
102     Объявляет — bool bIsClientOnly = Ar.CookingTarget()->IsClientOnly();
103     Объявляет — bool bIsServerOnly = Ar.CookingTarget()->IsServerOnly();
104     Объявляет — bool bHasEditorOnlyData = Ar.CookingTarget()->HasEditorOnlyData();
105     Если (bIsClientOnly || !(bIsClientOnly || bIsServerOnly || bHasEditorOnlyData))
107       Записывает в bClientUsePreviewPPXData значение Ar.CookingTarget()->GetConfigSystem()->GetBoolOrDefault(TEXT("CookedPreviewData"), TEXT("bClientUsePreviewPPXData"), false, GEngineIni)
110   Записывает в bStripSerializeAllProperties значение !bClientUsePreviewPPXData && Ar.IsCooking() && !Ar.IsSavingOptionalObject()
111   Ветка препроцессора — #elif WITH_PREVIEW_PPX_DATA
112     Записывает в bStripSerializeAllProperties значение false
114 Объявляет — StructType* This = StaticCast<StructType*>(&Property);
115 Операция — Record << SA_VALUE(TEXT("bCooked"), bStripSerializeAllProperties)
116 Ветка препроцессора — #if WITH_EDITOR
117   Если (Ar.IsCooking() && !Ar.IsSavingOptionalObject())
120     Объявляет — ValueType Value = Property.GetValueForPlatform(*Ar.CookingTarget()->IniPlatformName());
121     Операция — Record << SA_VALUE(TEXT("Value"), Value)
123   Фрагмент с неоднозначным синтаксисом — else
126 Операция — Record << SA_VALUE(TEXT("Value"), This->Default)
129 Если (!bStripSerializeAllProperties)
131   Ветка препроцессора — #if WITH_EDITORONLY_DATA
132     Если (Ar.IsCooking() && !Ar.IsSavingOptionalObject())
134       Объявляет — TMap<FName, ValueType> ToBeCookedPerPlatform(This->PerPlatform);
135       Цикл — for (auto It = ToBeCookedPerPlatform.CreateIterator(); It; ++It)
137         Если (FDataDrivenPlatformInfoRegistry::GetPlatformInfo(It.Key()).bIsConfidential)
139           Вызывает It.RemoveCurrent()
142       Операция — Record << SA_VALUE(TEXT("PerPlatform"), ToBeCookedPerPlatform)
144     Иначе
146       Операция — Record << SA_VALUE(TEXT("PerPlatform"), This->PerPlatform)
148     Ветка препроцессора — #elif WITH_PREVIEW_PPX_DATA
149       Операция — Record << SA_VALUE(TEXT("PerPlatform"), This->PerPlatform)
150       Ветка препроцессора — #else
152         Объявляет — TMap<FName, ValueType> TempPerPlatform;
153         Операция — Record << SA_VALUE(TEXT("PerPlatform"), TempPerPlatform)
```

<a id="sym-1257777"></a>

## TPersistentObjectPtr::TPersistentObjectPtr

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 23 · function

```
UE_FORCEINLINE_HINT TPersistentObjectPtr::TPersistentObjectPtr()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Reset()
```

<a id="sym-1257778"></a>

## TPersistentObjectPtr::Reset

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 29 · function

```
void TPersistentObjectPtr::Reset()
```

AST · строки 29–33

```
31 Вызывает WeakPtr.Reset()
32 Вызывает ObjectID.Reset()
```

<a id="sym-1257779"></a>

## TPersistentObjectPtr::ResetWeakPtr

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 36 · function

```
UE_FORCEINLINE_HINT void TPersistentObjectPtr::ResetWeakPtr()
```

Передаёт управление WeakPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает WeakPtr.Reset()
```

<a id="sym-1257780"></a>

## TPersistentObjectPtr::TPersistentObjectPtr

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 42 · function

```
TPersistentObjectPtr::TPersistentObjectPtr(const TObjectID & InObjectID)
```

AST · строки 42–46

```
43 Инициализирует — : WeakPtr() , ObjectID(InObjectID)
45 Пустое тело функции.
```

<a id="sym-1257781"></a>

## TPersistentObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 49 · function

```
void TPersistentObjectPtr::operator =(const TObjectID & InObjectID)
```

AST · строки 49–53

```
51 Вызывает WeakPtr.Reset()
52 Записывает в ObjectID значение InObjectID
```

<a id="sym-1257782"></a>

## TPersistentObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 56 · function

```
void TPersistentObjectPtr::operator =(FObjectPtr Object)
```

AST · строки 56–74

```
58 Если (Object)
60   Записывает в ObjectID значение TObjectID::GetOrCreateIDForObject(Object)
61   Если (CanCacheObjectPointer(Object))
63     Записывает в WeakPtr значение Object
65   Иначе
67     Вызывает WeakPtr.Reset()
70 Иначе
72   Вызывает Reset()
```

<a id="sym-1257783"></a>

## TPersistentObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 75 · function

```
UE_FORCEINLINE_HINT void TPersistentObjectPtr::operator =(const UObject * Object)
```

AST · строки 75–78

```
77 Записывает в *this значение FObjectPtr(const_cast<UObject*>(Object))
```

<a id="sym-1257784"></a>

## TPersistentObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 80 · function

```
UE_FORCEINLINE_HINT void TPersistentObjectPtr::operator =(TObjectPtr<T> Object)
```

AST · строки 80–89

```
88 Записывает в *this значение FObjectPtr(Object)
```

<a id="sym-1257785"></a>

## TPersistentObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 92 · function

```
void TPersistentObjectPtr::operator =(const FWeakObjectPtr & Other)
```

AST · строки 92–97

```
95 Объявляет — const UObject* Object = Other.Get();
96 Записывает в *this значение Object
```

<a id="sym-1257786"></a>

## TPersistentObjectPtr::GetUniqueID

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 104 · function

```
UE_FORCEINLINE_HINT const TObjectID & TPersistentObjectPtr::GetUniqueID() const
```

Границы Ctags · строки 104–107

```
106 Возвращает ObjectID
```

<a id="sym-1257787"></a>

## TPersistentObjectPtr::GetUniqueID

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 110 · function

```
UE_FORCEINLINE_HINT TObjectID & TPersistentObjectPtr::GetUniqueID()
```

Границы Ctags · строки 110–113

```
112 Возвращает ObjectID
```

<a id="sym-1257788"></a>

## TPersistentObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 120 · function

```
UObject * TPersistentObjectPtr::Get() const
```

AST · строки 120–138

```
122 Объявляет — UObject* Object = WeakPtr.Get();
126 Если (!Object && ObjectID.IsValid())
128   Записывает в Object значение ObjectID.ResolveObject()
129   Если (CanCacheObjectPointer(FObjectPtr(Object)))
131     Записывает в WeakPtr значение Object
135   Возвращает ::GetValid(Object)
137 Возвращает Object
```

<a id="sym-1257789"></a>

## TPersistentObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 146 · function

```
UObject * TPersistentObjectPtr::Get(bool bEvenIfPendingKill) const
```

AST · строки 146–165

```
148 Объявляет — UObject* Object = WeakPtr.Get(bEvenIfPendingKill);
152 Если (!Object && ObjectID.IsValid())
154   Записывает в Object значение ObjectID.ResolveObject()
155   Объявляет — FWeakObjectPtr LocalWeakPtr = Object;
157   Если (CanCacheObjectPointer(FObjectPtr(Object)))
159     Записывает в WeakPtr значение Object
162   Записывает в Object значение LocalWeakPtr.Get(bEvenIfPendingKill)
164 Возвращает Object
```

<a id="sym-1257790"></a>

## TPersistentObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 168 · function

```
UE_FORCEINLINE_HINT UObject & TPersistentObjectPtr::operator *() const
```

Границы Ctags · строки 168–171

```
170 Возвращает *Get()
```

<a id="sym-1257791"></a>

## TPersistentObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 174 · function

```
UE_FORCEINLINE_HINT UObject * TPersistentObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Get()
```

<a id="sym-1257792"></a>

## TPersistentObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 180 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::operator ==(const TPersistentObjectPtr & Rhs) const
```

Результат определяет оператор == для левого операнда ObjectID и правого операнда Rhs.ObjectID.

AST · строки 180–183

```
182 Возвращает ObjectID == Rhs.ObjectID
```

<a id="sym-1257793"></a>

## TPersistentObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 185 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::operator ==(TYPE_OF_NULLPTR) const
```

AST · строки 185–188

```
187 Возвращает !IsValid()
```

<a id="sym-1257794"></a>

## TPersistentObjectPtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 191 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::operator !=(const TPersistentObjectPtr & Rhs) const
```

Результат определяет оператор != для левого операнда ObjectID и правого операнда Rhs.ObjectID.

AST · строки 191–194

```
193 Возвращает ObjectID != Rhs.ObjectID
```

<a id="sym-1257795"></a>

## TPersistentObjectPtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 196 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::operator !=(TYPE_OF_NULLPTR) const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает IsValid()
```

<a id="sym-1257796"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 202 · function

```
UE_FORCEINLINE_HINT bool operator ==(TYPE_OF_NULLPTR,const TPersistentObjectPtr & Rhs)
```

AST · строки 202–205

```
204 Возвращает !Rhs.IsValid()
```

<a id="sym-1257797"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 207 · function

```
UE_FORCEINLINE_HINT bool operator !=(TYPE_OF_NULLPTR,const TPersistentObjectPtr & Rhs)
```

Возвращает результат Rhs.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает Rhs.IsValid()
```

<a id="sym-1257798"></a>

## TPersistentObjectPtr::IsPending

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 218 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::IsPending() const
```

AST · строки 218–221

```
220 Возвращает Get() == nullptr && ObjectID.IsValid()
```

<a id="sym-1257799"></a>

## TPersistentObjectPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 228 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::IsValid() const
```

AST · строки 228–231

```
230 Возвращает !!Get()
```

<a id="sym-1257800"></a>

## TPersistentObjectPtr::IsStale

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 238 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::IsStale() const
```

Возвращает результат WeakPtr.IsStale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает WeakPtr.IsStale()
```

<a id="sym-1257801"></a>

## TPersistentObjectPtr::IsNull

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 247 · function

```
UE_FORCEINLINE_HINT bool TPersistentObjectPtr::IsNull() const
```

AST · строки 247–250

```
249 Возвращает !ObjectID.IsValid()
```

<a id="sym-1257802"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 253 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TPersistentObjectPtr & Ptr)
```

Возвращает результат GetTypeHash с аргументами Ptr.ObjectID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает GetTypeHash(Ptr.ObjectID)
```

<a id="sym-1257803"></a>

## TPersistentObjectPtr::CanCacheObjectPointer

Source/Runtime/CoreUObject/Public/UObject/PersistentObjectPtr.h, строка 262 · function

```
bool TPersistentObjectPtr::CanCacheObjectPointer(FObjectPtr Ptr) const
```

AST · строки 262–269

```
264 Если (IsInAsyncLoadingThread() && Ptr && Ptr->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
266   Возвращает false
268 Возвращает true
```

<a id="sym-1257804"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 32 · prototype

```
FPrimaryAssetType::FPrimaryAssetType()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257805"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 33 · function

```
FPrimaryAssetType::FPrimaryAssetType(FName InName)
```

AST · строки 33–33

```
33 Инициализирует — : Name(InName)
33 Пустое тело функции.
```

<a id="sym-1257806"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 34 · function

```
FPrimaryAssetType::FPrimaryAssetType(EName InName)
```

AST · строки 34–34

```
34 Инициализирует — : Name(FName(InName))
34 Пустое тело функции.
```

<a id="sym-1257807"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 35 · function

```
FPrimaryAssetType::FPrimaryAssetType(const WIDECHAR * InName)
```

AST · строки 35–35

```
35 Инициализирует — : Name(FName(InName))
35 Пустое тело функции.
```

<a id="sym-1257808"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 36 · function

```
FPrimaryAssetType::FPrimaryAssetType(const ANSICHAR * InName)
```

AST · строки 36–36

```
36 Инициализирует — : Name(FName(InName))
36 Пустое тело функции.
```

<a id="sym-1257809"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 38 · prototype

```
FPrimaryAssetType::FPrimaryAssetType(const FPrimaryAssetType &)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257810"></a>

## FPrimaryAssetType::FPrimaryAssetType

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 39 · prototype

```
FPrimaryAssetType::FPrimaryAssetType(FPrimaryAssetType &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257811"></a>

## FPrimaryAssetType::operator =

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 40 · prototype

```
FPrimaryAssetType & FPrimaryAssetType::operator =(const FPrimaryAssetType &)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257812"></a>

## FPrimaryAssetType::operator =

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 41 · prototype

```
FPrimaryAssetType & FPrimaryAssetType::operator =(FPrimaryAssetType &&)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257813"></a>

## FPrimaryAssetType::operator FName&

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 44 · function

```
FPrimaryAssetType::operator FName&()
```

Границы Ctags · строки 44–44

```
44 Возвращает Name
```

<a id="sym-1257814"></a>

## FPrimaryAssetType::operator const FName&

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 45 · function

```
FPrimaryAssetType::operator const FName&() const
```

Границы Ctags · строки 45–45

```
45 Возвращает Name
```

<a id="sym-1257815"></a>

## FPrimaryAssetType::GetName

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 48 · function

```
FName FPrimaryAssetType::GetName() const
```

AST · строки 48–51

```
50 Возвращает Name
```

<a id="sym-1257816"></a>

## FPrimaryAssetType::operator ==

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 53 · function

```
bool FPrimaryAssetType::operator ==(const FPrimaryAssetType & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 53–56

```
55 Возвращает Name == Other.Name
```

<a id="sym-1257817"></a>

## FPrimaryAssetType::operator !=

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 58 · function

```
bool FPrimaryAssetType::operator !=(const FPrimaryAssetType & Other) const
```

Результат определяет оператор != для левого операнда Name и правого операнда Other.Name.

AST · строки 58–61

```
60 Возвращает Name != Other.Name
```

<a id="sym-1257818"></a>

## FPrimaryAssetType::IsValid

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 64 · function

```
bool FPrimaryAssetType::IsValid() const
```

Результат определяет оператор != для левого операнда Name и правого операнда NAME_None.

AST · строки 64–67

```
66 Возвращает Name != NAME_None
```

<a id="sym-1257819"></a>

## FPrimaryAssetType::ToString

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 70 · function

```
FString FPrimaryAssetType::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Name.ToString()
```

<a id="sym-1257820"></a>

## FPrimaryAssetType::AppendString

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 76 · function

```
void FPrimaryAssetType::AppendString(FStringBuilderBase & Builder) const
```

Передаёт управление Name.AppendString с аргументами Builder. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Name.AppendString(Builder)
```

<a id="sym-1257821"></a>

## FPrimaryAssetType::ExportTextItem

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 82 · prototype

```
bool FPrimaryAssetType::ExportTextItem(FString & ValueStr,FPrimaryAssetType const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245362)

Комментарий исходника

```
UStruct Overrides
```

<a id="sym-1257822"></a>

## FPrimaryAssetType::ImportTextItem

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 83 · prototype

```
bool FPrimaryAssetType::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245363)

<a id="sym-1257823"></a>

## FPrimaryAssetType::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 84 · prototype

```
bool FPrimaryAssetType::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245364)

<a id="sym-1257824"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 86 · function

```
uint32 GetTypeHash(const FPrimaryAssetType & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает GetTypeHash(Key.Name)
```

<a id="sym-1257825"></a>

## FPrimaryAssetType::CompareLexical

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 92 · function

```
int32 FPrimaryAssetType::CompareLexical(const FPrimaryAssetType & Other) const
```

Возвращает результат Name.Compare с аргументами Other.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Name.Compare(Other.Name)
```

<a id="sym-1257826"></a>

## FPrimaryAssetType::LexicalLess

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 98 · function

```
bool FPrimaryAssetType::LexicalLess(const FPrimaryAssetType & Other) const
```

Возвращает результат Name.LexicalLess с аргументами Other.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Name.LexicalLess(Other.Name)
```

<a id="sym-1257827"></a>

## FPrimaryAssetType::FastLess

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 104 · function

```
bool FPrimaryAssetType::FastLess(const FPrimaryAssetType & Other) const
```

Возвращает результат Name.FastLess с аргументами Other.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Name.FastLess(Other.Name)
```

<a id="sym-1257828"></a>

## FPrimaryAssetId::FPrimaryAssetId

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 152 · prototype

```
FPrimaryAssetId::FPrimaryAssetId()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257829"></a>

## FPrimaryAssetId::FPrimaryAssetId

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 153 · function

```
FPrimaryAssetId::FPrimaryAssetId(FPrimaryAssetType InAssetType,FName InAssetName)
```

AST · строки 153–155

```
154 Инициализирует — : PrimaryAssetType(InAssetType), PrimaryAssetName(InAssetName)
155 Пустое тело функции.
```

<a id="sym-1257830"></a>

## FPrimaryAssetId::ParseTypeAndName

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 157 · prototype

```
FPrimaryAssetId FPrimaryAssetId::ParseTypeAndName(const TCHAR * TypeAndName,uint32 Len)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245365)

<a id="sym-1257831"></a>

## FPrimaryAssetId::ParseTypeAndName

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 158 · prototype

```
FPrimaryAssetId FPrimaryAssetId::ParseTypeAndName(FName TypeAndName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245366)

<a id="sym-1257832"></a>

## FPrimaryAssetId::ParseTypeAndName

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 159 · function

```
FPrimaryAssetId FPrimaryAssetId::ParseTypeAndName(const FString & TypeAndName)
```

AST · строки 159–162

```
161 Возвращает ParseTypeAndName(*TypeAndName, static_cast<uint32>(TypeAndName.Len()))
```

<a id="sym-1257833"></a>

## FPrimaryAssetId::FPrimaryAssetId

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 164 · function

```
FPrimaryAssetId::FPrimaryAssetId(const FString & TypeAndName)
```

AST · строки 164–166

```
165 Инициализирует — : FPrimaryAssetId(ParseTypeAndName(TypeAndName))
166 Пустое тело функции.
```

<a id="sym-1257834"></a>

## FPrimaryAssetId::FPrimaryAssetId

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 168 · prototype

```
FPrimaryAssetId::FPrimaryAssetId(const FPrimaryAssetId &)
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257835"></a>

## FPrimaryAssetId::FPrimaryAssetId

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 169 · prototype

```
FPrimaryAssetId::FPrimaryAssetId(FPrimaryAssetId &&)
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1257836"></a>

## FPrimaryAssetId::operator =

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 170 · prototype

```
FPrimaryAssetId & FPrimaryAssetId::operator =(const FPrimaryAssetId &)
```

Явное объявление · строки 170–170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257837"></a>

## FPrimaryAssetId::operator =

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 171 · prototype

```
FPrimaryAssetId & FPrimaryAssetId::operator =(FPrimaryAssetId &&)
```

Явное объявление · строки 171–171

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1257838"></a>

## FPrimaryAssetId::IsValid

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 174 · function

```
bool FPrimaryAssetId::IsValid() const
```

AST · строки 174–177

```
176 Возвращает PrimaryAssetType != NAME_None && PrimaryAssetName != NAME_None
```

<a id="sym-1257839"></a>

## FPrimaryAssetId::ToString

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 180 · function

```
FString FPrimaryAssetId::ToString() const
```

AST · строки 180–185

```
182 Объявляет — TStringBuilder<256> Builder;
183 Вызывает AppendString(Builder)
184 Возвращает FString::ConstructFromPtrSize(Builder.GetData(), Builder.Len())
```

<a id="sym-1257840"></a>

## FPrimaryAssetId::AppendString

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 188 · function

```
void FPrimaryAssetId::AppendString(FStringBuilderBase & Builder) const
```

AST · строки 188–196

```
190 Если (IsValid())
192   Вызывает PrimaryAssetType.AppendString(Builder)
193   Операция — Builder << TEXT(":")
194   Вызывает PrimaryAssetName.AppendString(Builder)
```

<a id="sym-1257841"></a>

## FPrimaryAssetId::FromString

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 199 · function

```
FPrimaryAssetId FPrimaryAssetId::FromString(const FString & String)
```

Возвращает результат FPrimaryAssetId с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FPrimaryAssetId(String)
```

<a id="sym-1257842"></a>

## FPrimaryAssetId::operator ==

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 204 · function

```
bool FPrimaryAssetId::operator ==(const FPrimaryAssetId & Other) const
```

AST · строки 204–207

```
206 Возвращает PrimaryAssetType == Other.PrimaryAssetType && PrimaryAssetName == Other.PrimaryAssetName
```

<a id="sym-1257843"></a>

## FPrimaryAssetId::operator !=

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 209 · function

```
bool FPrimaryAssetId::operator !=(const FPrimaryAssetId & Other) const
```

AST · строки 209–212

```
211 Возвращает PrimaryAssetType != Other.PrimaryAssetType || PrimaryAssetName != Other.PrimaryAssetName
```

<a id="sym-1257844"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 214 · function

```
FArchive & operator <<(FArchive & Ar,FPrimaryAssetId & Other)
```

Границы Ctags · строки 214–219

```
216 Операция — Ar << Other.PrimaryAssetType
217 Операция — Ar << Other.PrimaryAssetName
218 Возвращает Ar
```

<a id="sym-1257845"></a>

## FPrimaryAssetId::ExportTextItem

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 222 · prototype

```
bool FPrimaryAssetId::ExportTextItem(FString & ValueStr,FPrimaryAssetId const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245367)

Комментарий исходника

```
UStruct Overrides
```

<a id="sym-1257846"></a>

## FPrimaryAssetId::ImportTextItem

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 223 · prototype

```
bool FPrimaryAssetId::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245368)

<a id="sym-1257847"></a>

## FPrimaryAssetId::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 224 · prototype

```
bool FPrimaryAssetId::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245369)

<a id="sym-1257848"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 226 · function

```
uint32 GetTypeHash(const FPrimaryAssetId & Key)
```

AST · строки 226–233

```
228 Объявляет — uint32 Hash = 0;
230 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.PrimaryAssetType))
231 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.PrimaryAssetName))
232 Возвращает Hash
```

<a id="sym-1257849"></a>

## FPrimaryAssetId::CompareLexical

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 236 · function

```
int32 FPrimaryAssetId::CompareLexical(const FPrimaryAssetId & Other) const
```

AST · строки 236–245

```
238 Объявляет — const int32 AssetTypeCompare = PrimaryAssetType.CompareLexical(Other.PrimaryAssetType);
239 Если (AssetTypeCompare != 0)
241   Возвращает AssetTypeCompare
244 Возвращает PrimaryAssetName.Compare(Other.PrimaryAssetName)
```

<a id="sym-1257850"></a>

## FPrimaryAssetId::LexicalLess

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 248 · function

```
bool FPrimaryAssetId::LexicalLess(const FPrimaryAssetId & Other) const
```

AST · строки 248–251

```
250 Возвращает CompareLexical(Other) < 0
```

<a id="sym-1257851"></a>

## FPrimaryAssetId::SerializeForLog

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 254 · prototype

```
void FPrimaryAssetId::SerializeForLog(FCbWriter & Writer,const FPrimaryAssetId & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1257852"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/PrimaryAssetId.h, строка 271 · prototype

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const FPrimaryAssetId & Id)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245370)

<a id="sym-1257853"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/PrintStaleReferencesOptions.h, строка 24 · prototype

```
ENUM_CLASS_FLAGS(EPrintStaleReferencesOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1257854"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 45 · prototype

```
ENUM_CLASS_FLAGS(EPropertyAccessResultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1257855"></a>

## PropertyAccessUtil::GetPropertyValue_Object

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 118 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_Object(const FProperty * InObjectProp,const UObject * InObject,const FProperty * InDestProp,void * InDestValue,const int32 InArrayIndex)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245463)

Комментарий исходника

```
High-level function for getting the value of a property from an object.
@note This function calls CanGetPropertyValue internally.

@param InObjectProp Property to get the value of.
@param InObject Object containing the property.
@param InDestProp Property of the value to set (must be compatible with the source property).
@param InDestValue Instance to fill with the property value (must be a valid and constructed block of memory that is compatible with the property).
@param InArrayIndex For fixed-size array properties denotes which index of the array to get, or INDEX_NONE to get the entire property.

@return Flags describing whether the get was successful.
```

<a id="sym-1257856"></a>

## PropertyAccessUtil::GetPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 132 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_InContainer(const FProperty * InContainerProp,const void * InContainerData,const FProperty * InDestProp,void * InDestValue,const int32 InArrayIndex)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245464)

Комментарий исходника

```
High-level function for getting the value of a property from a property container (object or struct).
@note This function calls CanGetPropertyValue internally.

@param InContainerProp Property to get the value of.
@param InContainerData The instance data containing the property.
@param InDestProp Property of the value to set (must be compatible with the source property).
@param InDestValue Instance to fill with the property value (must be a valid and constructed block of memory that is compatible with the property).
@param InArrayIndex For fixed-size array properties denotes which index of the array to get, or INDEX_NONE to get the entire property.

@return Flags describing whether the get was successful.
```

<a id="sym-1257857"></a>

## PropertyAccessUtil::GetPropertyValue_DirectSingle

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 145 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_DirectSingle(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245465)

Комментарий исходника

```
High-level function for getting the single-element value of a property from memory.
@note This function calls CanGetPropertyValue internally.

@param InSrcProp Property to get the value of.
@param InSrcValue The property value to copy.
@param InDestProp Property of the value to set (must be compatible with the source property).
@param InDestValue Instance to fill with the property value (must be a valid and constructed block of memory that is compatible with the property).

@return Flags describing whether the get was successful.
```

<a id="sym-1257858"></a>

## PropertyAccessUtil::GetPropertyValue_DirectComplete

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 158 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue_DirectComplete(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245467)

Комментарий исходника

```
High-level function for getting the multi-element value of a property from memory.
@note This function calls CanGetPropertyValue internally.

@param InSrcProp Property to get the value of.
@param InSrcValue The property value to copy.
@param InDestProp Property of the value to set (must be compatible with the source property).
@param InDestValue Instance to fill with the property value (must be a valid and constructed block of memory that is compatible with the property).

@return Flags describing whether the get was successful.
```

<a id="sym-1257859"></a>

## PropertyAccessUtil::GetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 168 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::GetPropertyValue(const FPropertyAccessGetFunc & InGetFunc)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245469)

Комментарий исходника

```
Low-level function for getting the value of a property.
@note This function does *not* CanGetPropertyValue internally, you must call it yourself to validate the get.

@param InGetFunc Logic for getting the value of the property.

@return Flags describing whether the get was successful.
```

<a id="sym-1257860"></a>

## PropertyAccessUtil::CanGetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 177 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::CanGetPropertyValue(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245470)

Комментарий исходника

```
Low-level function for checking whether it's valid to get the value of a property.

@param InProp Property to query.

@return Flags describing whether it's valid to get the value of the property.
```

<a id="sym-1257861"></a>

## PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 188 · prototype

```
bool PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue(const FProperty * InObjectProp,UObject * InObject,TArray<UObject * > & OutArchetypeInstances)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245471)

Комментарий исходника

```
Finds all instances of an archetype object which are inheriting the given property's value from the archetype, then returns those instance UObjects.

@param InObjectProp Property to compare the value of.
@param InObject Archetype object containing the property.
@param OutArchetypeInstances Array to store results in.

@return True if archetype instances were searched and regardless of whether any instances were returned.
```

<a id="sym-1257862"></a>

## PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 199 · prototype

```
bool PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(const FProperty * InObjectProp,UObject * InObject,TArray<void * > & OutArchetypeInstContainers)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245472)

Комментарий исходника

```
Finds all instances of an archetype object which are inheriting the given property's value from the archetype, then returns the containers for the given property which is either the UObject's address or the sparse data struct.

@param InObjectProp Property to compare the value of.
@param InObject Archetype object containing the property.
@param OutArchetypeInstContainers Array to store results in. These are pointers to the container containing the given property value. If the property is sparse class data, these will point to the sparse data struct.

@return True if archetype instances were searched and regardless of whether any instances were returned.
```

<a id="sym-1257863"></a>

## PropertyAccessUtil::SetPropertyValue_Object

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 215 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_Object(const FProperty * InObjectProp,UObject * InObject,const FProperty * InSrcProp,const void * InSrcValue,const int32 InArrayIndex,const uint64 InReadOnlyFlags,const EPropertyAccessChangeNotifyMode InNotifyMode)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245473)

Комментарий исходника

```
High-level function for setting the value of a property on an object. If the object is an archetype, value will be propagated to instances that haven't modified the value.
@note This function calls CanSetPropertyValue internally, and will emit property change notifications for the object.

@param InObjectProp Property to set the value of.
@param InObject Object containing the property.
@param InSrcProp Property of the value to set (must be compatible with the dest property).
@param InSrcValue The value to set on the property.
@param InArrayIndex For fixed-size array properties denotes which index of the array to set, or INDEX_NONE to set the entire property.
@param InReadOnlyFlags Flags controlling which properties are considered read-only.
@param InNotifyMode When to emit property change notifications.

@return Flags describing whether the set was successful.
```

<a id="sym-1257864"></a>

## PropertyAccessUtil::SetPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 233 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_InContainer(const FProperty * InContainerProp,void * InContainerData,const TArray<void * > & InArchetypeInstContainerData,const FProperty * InSrcProp,const void * InSrcValue,const int32 InArrayIndex,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245475)

Комментарий исходника

```
High-level function for setting the value of a property on a property container (object or struct).
@note This function calls CanSetPropertyValue internally.

@param InContainerProp Property to set the value of.
@param InContainerData The instance data containing the property.
@param InArchetypeInstContainerData When the object is an archetype: container addresses of instances of the archetype to evaluate. Those with currently the same value as archetype will also have their property updates.
@param InSrcProp Property of the value to set (must be compatible with the dest property).
@param InSrcValue The value to set on the property.
@param InArrayIndex For fixed-size array properties denotes which index of the array to set, or INDEX_NONE to set the entire property.
@param InReadOnlyFlags Flags controlling which properties are considered read-only.
@param InOwnerIsTemplate True if the owner object is considered a template (see IsObjectTemplate).
@param InBuildChangeNotifyFunc Logic for building the information needed to emit property change notifications when setting a property value (can return nullptr if no notifications are needed or possible).

@return Flags describing whether the set was successful.
```

<a id="sym-1257865"></a>

## PropertyAccessUtil::SetPropertyValue_DirectSingle

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 250 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_DirectSingle(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue,const TArray<void * > & InArchetypeInstDestValues,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245476)

Комментарий исходника

```
High-level function for setting the single-element value of a property in memory.
@note This function calls CanSetPropertyValue internally.

@param InSrcProp Property to set the value of.
@param InSrcValue The value to set on the property.
@param InDestProp Property to get the value from (must be compatible with the source property).
@param InDestValue Instance to fill with the property value (must be a valid and constructed block of memory that is compatible with the property).
@param InArchetypeInstDestValues When the object is an archetype: direct value addresses of instances of the archetype to evaluate. Those with currently the same value as archetype will also have their property updates.
@param InReadOnlyFlags Flags controlling which properties are considered read-only.
@param InOwnerIsTemplate True if the owner object is considered a template (see IsObjectTemplate).
@param InBuildChangeNotifyFunc Logic for building the information needed to emit property change notifications when setting a property value (can return nullptr if no notifications are needed or possible).

@return Flags describing whether the set was successful.
```

<a id="sym-1257866"></a>

## PropertyAccessUtil::SetPropertyValue_DirectComplete

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 267 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue_DirectComplete(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue,const TArray<void * > & InArchetypeInstDestValues,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245478)

Комментарий исходника

```
High-level function for setting the multi-element value of a property in memory.
@note This function calls CanSetPropertyValue internally.

@param InSrcProp Property to set the value of.
@param InSrcValue The value to set on the property.
@param InDestProp Property to get the value from (must be compatible with the source property).
@param InDestValue Instance to fill with the property value (must be a valid and constructed block of memory that is compatible with the property).
@param InArchetypeInstDestValues When the object is an archetype: direct value addresses of instances of the archetype to evaluate. Those with currently the same value as archetype will also have their property updates.
@param InReadOnlyFlags Flags controlling which properties are considered read-only.
@param InOwnerIsTemplate True if the owner object is considered a template (see IsObjectTemplate).
@param InBuildChangeNotifyFunc Logic for building the information needed to emit property change notifications when setting a property value (can return nullptr if no notifications are needed or possible).

@return Flags describing whether the set was successful.
```

<a id="sym-1257867"></a>

## PropertyAccessUtil::SetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 278 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::SetPropertyValue(const FPropertyAccessSetFunc & InSetFunc,const FPropertyAccessBuildChangeNotifyFunc & InBuildChangeNotifyFunc)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245480)

Комментарий исходника

```
Low-level function for setting the value of a property.
@note This function does *not* CanSetPropertyValue internally, you must call it yourself to validate the set.

@param InSetFunc Logic for setting the value of the property (should call EmitPreChangeNotify and EmitPostChangeNotify using the given FPropertyAccessChangeNotify instance).
@param InBuildChangeNotifyFunc Logic for building the information needed to emit property change notifications when setting a property value (can return nullptr if no notifications are needed or possible).

@return Flags describing whether the get was successful.
```

<a id="sym-1257868"></a>

## PropertyAccessUtil::CanSetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 287 · prototype

```
EPropertyAccessResultFlags PropertyAccessUtil::CanSetPropertyValue(const FProperty * InProp,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245481)

Комментарий исходника

```
Low-level function for checking whether it's valid to set the value of a property.

@param InProp Property to query.

@return Flags describing whether it's valid to set the value of the property.
```

<a id="sym-1257869"></a>

## PropertyAccessUtil::EmitPreChangeNotify

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 295 · prototype

```
void PropertyAccessUtil::EmitPreChangeNotify(const FPropertyAccessChangeNotify * InChangeNotify,const bool InIdenticalValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245482)

Комментарий исходника

```
Low-level function called before modifying an object to notify that its value is about to change.

@param InChangeNotify Information needed to emit property change notifications, or nullptr if no notifications are needed or possible.
@param InIdenticalValue True if the value being set was identical to the current value, false otherwise.
```

<a id="sym-1257870"></a>

## PropertyAccessUtil::EmitPostChangeNotify

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 303 · prototype

```
void PropertyAccessUtil::EmitPostChangeNotify(const FPropertyAccessChangeNotify * InChangeNotify,const bool InIdenticalValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245483)

Комментарий исходника

```
Low-level function called after modifying an object to notify that its value has changed.

@param InChangeNotify Information needed to emit property change notifications, or nullptr if no notifications are needed or possible.
@param InIdenticalValue True if the value being set was identical to the current value, false otherwise.
```

<a id="sym-1257871"></a>

## PropertyAccessUtil::BuildBasicChangeNotify

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 315 · prototype

```
TUniquePtr<FPropertyAccessChangeNotify> PropertyAccessUtil::BuildBasicChangeNotify(const FProperty * InProp,const UObject * InObject,const EPropertyAccessChangeNotifyMode InNotifyMode,const EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245484)

Комментарий исходника

```
Low-level function to build the basic information needed to emit property change notifications.
@note This function can only build the notification for a property directly on the object instance, as more complex cases require external management as the reflection data doesn't let you backtrack over different types.

@param InProp Property being modified.
@param InObject Object being modified.
@param InNotifyMode When to emit property change notifications.

@return The information needed to emit property change notifications.
```

<a id="sym-1257872"></a>

## PropertyAccessUtil::IsObjectTemplate

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 324 · prototype

```
bool PropertyAccessUtil::IsObjectTemplate(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245485)

Комментарий исходника

```
Low-level function for checking whether the given object instance is considered a template for property access.

@param InObject Object to query.

@return True if the object instance is considered a template.
```

<a id="sym-1257873"></a>

## PropertyAccessUtil::FindPropertyByName

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 334 · prototype

```
FProperty * PropertyAccessUtil::FindPropertyByName(const FName InPropName,const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245486)

Комментарий исходника

```
Low-level function to find a property by its name, following redirectors if it cannot be found.

@param InPropName The name of the property to find.
@param InStruct The struct that should contain the property.

@return The found property, or null if the property cannot be found.
```

<a id="sym-1257874"></a>

## PropertyAccessUtil::ImportDefaultPropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 347 · prototype

```
bool PropertyAccessUtil::ImportDefaultPropertyValue(const FProperty * InProp,void * InPropValue,const FString & InDefaultValue,FOutputDevice * ErrorText=(FOutputDevice *)GWarn)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245487)

Комментарий исходника

```
Low-level function to import a default value to the given property.
@note This is useful for applying defaults to function properties (eg, parameter data from UEdGraphSchema_K2::FindFunctionParameterDefaultValue, or local data from 
      FBlueprintEditorUtils::FindLocalVariable), as these may have come from UHT which can sometimes have a slightly different form than ImportText can handle natively.

@param InProp The property to import the default value for.
@param InPropValue The destination location to receive the imported value.
@param InDefaultValue The default value to import.

@return True if the default value could be imported, false otherwise.
```

<a id="sym-1257875"></a>

## PropertyAccessUtil::ArePropertiesCompatible

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 357 · prototype

```
bool PropertyAccessUtil::ArePropertiesCompatible(const FProperty * InSrcProp,const FProperty * InDestProp)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245458)

Комментарий исходника

```
Low-level function to determine if two properties are compatible with each other (for use by CopySinglePropertyValue/CopyCompletePropertyValue).

@param InSrcProp Source property being compared.
@param InDestProp Destination property being compared.

@return True if the properties are compatible with each other, false otherwise.
```

<a id="sym-1257876"></a>

## PropertyAccessUtil::IsSinglePropertyIdentical

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 370 · prototype

```
bool PropertyAccessUtil::IsSinglePropertyIdentical(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,const void * InDestValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245459)

Комментарий исходника

```
Low-level function to determine if two properties have identical values (single property value, ignoring ArrayDim).
@note This function calls ArePropertiesCompatible internally.

@param InSrcProp Source property being compared.
@param InSrcValue Source value being compared.
@param InDestProp Destination property being compared.
@param InDestValue Destination value being compared.

@return True if the properties have identical values, false otherwise.
```

<a id="sym-1257877"></a>

## PropertyAccessUtil::IsCompletePropertyIdentical

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 383 · prototype

```
bool PropertyAccessUtil::IsCompletePropertyIdentical(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,const void * InDestValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245460)

Комментарий исходника

```
Low-level function to determine if two properties have identical values (complete property value, for each ArrayDim).
@note This function calls ArePropertiesCompatible internally.

@param InSrcProp Source property being compared.
@param InSrcValue Source value being compared.
@param InDestProp Destination property being compared.
@param InDestValue Destination value being compared.

@return True if the properties have identical values, false otherwise.
```

<a id="sym-1257878"></a>

## PropertyAccessUtil::CopySinglePropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 396 · prototype

```
bool PropertyAccessUtil::CopySinglePropertyValue(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245461)

Комментарий исходника

```
Low-level function to copy the value from one property to another (single property value, ignoring ArrayDim).
@note This function calls ArePropertiesCompatible internally.

@param InSrcProp Source property being copied from.
@param InSrcValue Source value being copied from.
@param InDestProp Destination property being copied to.
@param InDestValue Destination value being copied to.

@return True if the properties value was copied, false otherwise.
```

<a id="sym-1257879"></a>

## PropertyAccessUtil::CopyCompletePropertyValue

Source/Runtime/CoreUObject/Public/UObject/PropertyAccessUtil.h, строка 409 · prototype

```
bool PropertyAccessUtil::CopyCompletePropertyValue(const FProperty * InSrcProp,const void * InSrcValue,const FProperty * InDestProp,void * InDestValue)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245462)

Комментарий исходника

```
Low-level function to copy the value from one property to another (complete property value, for each ArrayDim).
@note This function calls ArePropertiesCompatible internally.

@param InSrcProp Source property being copied from.
@param InSrcValue Source value being copied from.
@param InDestProp Destination property being copied to.
@param InDestValue Destination value being copied to.

@return True if the properties value was copied, false otherwise.
```

<a id="sym-1257880"></a>

## TPropertyIterator::TPropertyIterator

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 25 · function

```
TPropertyIterator::TPropertyIterator()
```

AST · строки 25–39

```
26 Инициализирует — : Struct(nullptr) , Field(nullptr)
29 Если (ClassIterator)
31   Записывает в Struct значение *ClassIterator
32   Записывает в Field значение Struct->ChildProperties
34   Если (!Field || !Field->IsA<T>())
36     Вызывает IterateToNext()
```

<a id="sym-1257881"></a>

## TPropertyIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 42 · function

```
UE_FORCEINLINE_HINT TPropertyIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Field и правого операнда nullptr.

Границы Ctags · строки 42–45

```
44 Возвращает Field != nullptr
```

<a id="sym-1257882"></a>

## TPropertyIterator::operator !

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 47 · function

```
UE_FORCEINLINE_HINT bool TPropertyIterator::operator !() const
```

AST · строки 47–50

```
49 Возвращает !(bool)*this
```

<a id="sym-1257883"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 52 · function

```
bool operator ==(const TPropertyIterator<T> & Lhs,const TPropertyIterator<T> & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Field и правого операнда Rhs.Field.

AST · строки 52–52

```
52 Возвращает Lhs.Field == Rhs.Field
```

<a id="sym-1257884"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 53 · function

```
bool operator !=(const TPropertyIterator<T> & Lhs,const TPropertyIterator<T> & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Field и правого операнда Rhs.Field.

AST · строки 53–53

```
53 Возвращает Lhs.Field != Rhs.Field
```

<a id="sym-1257885"></a>

## TPropertyIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 55 · function

```
void TPropertyIterator::operator ++()
```

AST · строки 55–59

```
57 Вызывает checkSlow(Field)
58 Вызывает IterateToNext()
```

<a id="sym-1257886"></a>

## TPropertyIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 60 · function

```
T * TPropertyIterator::operator *()
```

AST · строки 60–64

```
62 Вызывает checkSlow(Field)
63 Возвращает (T*)Field
```

<a id="sym-1257887"></a>

## TPropertyIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 65 · function

```
T * TPropertyIterator::operator ->()
```

AST · строки 65–69

```
67 Вызывает checkSlow(Field)
68 Возвращает (T*)Field
```

<a id="sym-1257888"></a>

## TPropertyIterator::GetStruct

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 70 · function

```
const UStruct * TPropertyIterator::GetStruct()
```

AST · строки 70–73

```
72 Возвращает Struct
```

<a id="sym-1257889"></a>

## TPropertyIterator::IterateToNext

Source/Runtime/CoreUObject/Public/UObject/PropertyIterator.h, строка 75 · function

```
void TPropertyIterator::IterateToNext()
```

AST · строки 75–99

```
77 Объявляет — FField* NewField = Field;
78 Тело цикла — do
80   Если (NewField)
82     Записывает в NewField значение NewField->Next
84   Если (!NewField && ClassIterator)
86     Операция — ++ClassIterator
87     Если (ClassIterator)
89       Записывает в Struct значение *ClassIterator
90       Записывает в NewField значение Struct->ChildProperties
92     Иначе
94       Записывает в NewField значение nullptr
78 Условие продолжения — (ClassIterator && (!NewField || !NewField->IsA<T>()))
98 Записывает в Field значение NewField
```

<a id="sym-1257890"></a>

## FOptionalPropertyLayout::FOptionalPropertyLayout

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 16 · function

```
FOptionalPropertyLayout::FOptionalPropertyLayout(FProperty * InValueProperty)
```

AST · строки 16–20

```
17 Инициализирует — : ValueProperty(InValueProperty)
19 Вызывает check(ValueProperty)
```

<a id="sym-1257891"></a>

## FOptionalPropertyLayout::GetValueProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 22 · function

```
FProperty * FOptionalPropertyLayout::GetValueProperty() const
```

AST · строки 22–26

```
24 Вызывает checkf(ValueProperty, TEXT("Expected ValueProperty to be initialized"))
25 Возвращает ValueProperty
```

<a id="sym-1257892"></a>

## FOptionalPropertyLayout::IsSet

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 28 · function

```
bool FOptionalPropertyLayout::IsSet(const void * Data) const
```

AST · строки 28–34

```
30 Вызывает checkSlow(Data)
31 Возвращает ValueProperty->HasIntrusiveUnsetOptionalState() ? ValueProperty->IsIntrusiveOptionalValueSet(Data) : *GetIsSetPointer(Data)
```

<a id="sym-1257893"></a>

## FOptionalPropertyLayout::MarkSetAndGetInitializedValuePointerToReplace

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 35 · function

```
void * FOptionalPropertyLayout::MarkSetAndGetInitializedValuePointerToReplace(void * Data) const
```

AST · строки 35–57

```
37 Вызывает checkSlow(Data)
38 Если (ValueProperty->HasIntrusiveUnsetOptionalState())
40   Если (!IsSet(Data))
43     Вызывает ValueProperty->DestroyValue(Data)
44     Вызывает ValueProperty->InitializeValue(Data)
47 Иначе
49   Объявляет — bool* IsSetPointer = GetIsSetPointer(Data);
50   Если (!*IsSetPointer)
52     Вызывает ValueProperty->InitializeValue(Data)
53     Записывает в *IsSetPointer значение true
56 Возвращает Data
```

<a id="sym-1257894"></a>

## FOptionalPropertyLayout::MarkUnset

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 58 · function

```
void FOptionalPropertyLayout::MarkUnset(void * Data) const
```

AST · строки 58–74

```
60 Вызывает checkSlow(Data)
61 Если (ValueProperty->HasIntrusiveUnsetOptionalState())
63   Вызывает ValueProperty->ClearIntrusiveOptionalValue(Data)
65 Иначе
67   Объявляет — bool* IsSetPointer = GetIsSetPointer(Data);
68   Если (*IsSetPointer)
70     Вызывает ValueProperty->DestroyValue(Data)
71     Записывает в *IsSetPointer значение false
```

<a id="sym-1257895"></a>

## FOptionalPropertyLayout::GetValuePointerForRead

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 78 · function

```
const void * FOptionalPropertyLayout::GetValuePointerForRead(const void * Data) const
```

AST · строки 78–82

```
80 Вызывает checkSlow(Data && IsSet(Data))
81 Возвращает Data
```

<a id="sym-1257896"></a>

## FOptionalPropertyLayout::GetValuePointerForReplace

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 86 · function

```
void * FOptionalPropertyLayout::GetValuePointerForReplace(void * Data) const
```

AST · строки 86–90

```
88 Вызывает checkSlow(Data && IsSet(Data))
89 Возвращает Data
```

<a id="sym-1257897"></a>

## FOptionalPropertyLayout::GetValuePointerForReadIfSet

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 95 · function

```
const void * FOptionalPropertyLayout::GetValuePointerForReadIfSet(const void * Data) const
```

AST · строки 95–99

```
97 Вызывает checkSlow(Data)
98 Возвращает IsSet(Data) ? Data : nullptr
```

<a id="sym-1257898"></a>

## FOptionalPropertyLayout::GetValuePointerForReplaceIfSet

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 104 · function

```
void * FOptionalPropertyLayout::GetValuePointerForReplaceIfSet(void * Data) const
```

AST · строки 104–108

```
106 Вызывает checkSlow(Data)
107 Возвращает IsSet(Data) ? Data : nullptr
```

<a id="sym-1257899"></a>

## FOptionalPropertyLayout::GetValuePointerForReadOrReplace

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 113 · function

```
const void * FOptionalPropertyLayout::GetValuePointerForReadOrReplace(const void * Data) const
```

AST · строки 113–117

```
115 Вызывает checkSlow(Data && IsSet(Data))
116 Возвращает Data
```

<a id="sym-1257900"></a>

## FOptionalPropertyLayout::GetValuePointerForReadOrReplace

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 118 · function

```
void * FOptionalPropertyLayout::GetValuePointerForReadOrReplace(void * Data) const
```

AST · строки 118–122

```
120 Вызывает checkSlow(Data && IsSet(Data))
121 Возвращает Data
```

<a id="sym-1257901"></a>

## FOptionalPropertyLayout::GetValuePointerForReadOrReplaceIfSet

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 128 · function

```
const void * FOptionalPropertyLayout::GetValuePointerForReadOrReplaceIfSet(const void * Data) const
```

AST · строки 128–132

```
130 Вызывает checkSlow(Data)
131 Возвращает IsSet(Data) ? Data : nullptr
```

<a id="sym-1257902"></a>

## FOptionalPropertyLayout::GetValuePointerForReadOrReplaceIfSet

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 133 · function

```
void * FOptionalPropertyLayout::GetValuePointerForReadOrReplaceIfSet(void * Data) const
```

AST · строки 133–137

```
135 Вызывает checkSlow(Data)
136 Возвращает IsSet(Data) ? Data : nullptr
```

<a id="sym-1257903"></a>

## FOptionalPropertyLayout::CalcSize

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 139 · function

```
int32 FOptionalPropertyLayout::CalcSize() const
```

AST · строки 139–149

```
141 Если (ValueProperty->HasIntrusiveUnsetOptionalState())
143   Возвращает ValueProperty->GetSize()
145 Иначе
147   Возвращает Align(CalcIsSetOffset() + 1, ValueProperty->GetMinAlignment())
```

<a id="sym-1257904"></a>

## FOptionalPropertyLayout::FOptionalPropertyLayout

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 153 · function

```
FOptionalPropertyLayout::FOptionalPropertyLayout()
```

AST · строки 153–153

```
153 Инициализирует — : ValueProperty(nullptr)
153 Пустое тело функции.
```

<a id="sym-1257905"></a>

## FOptionalPropertyLayout::CalcIsSetOffset

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 158 · function

```
int32 FOptionalPropertyLayout::CalcIsSetOffset() const
```

AST · строки 158–168

```
160 Вызывает check(!ValueProperty->HasIntrusiveUnsetOptionalState())
161 Вызывает checkfSlow( ValueProperty->GetSize() == Align(ValueProperty->GetSize(), ValueProperty->GetMinAlignment()), TEXT("Expected optional value property to have aligned size, but got misaligned size %i for %s that has minimum alignment %i"), ValueProperty->GetSize(), *ValueProperty->GetFullName(), ValueProperty->GetMinAlignment())
167 Возвращает ValueProperty->GetSize()
```

<a id="sym-1257906"></a>

## FOptionalPropertyLayout::GetIsSetPointer

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 170 · function

```
UE_FORCEINLINE_HINT bool * FOptionalPropertyLayout::GetIsSetPointer(void * Data) const
```

AST · строки 170–173

```
172 Возвращает reinterpret_cast<bool*>(reinterpret_cast<uint8*>(Data) + CalcIsSetOffset())
```

<a id="sym-1257907"></a>

## FOptionalPropertyLayout::GetIsSetPointer

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 174 · function

```
UE_FORCEINLINE_HINT const bool * FOptionalPropertyLayout::GetIsSetPointer(const void * Data) const
```

AST · строки 174–177

```
176 Возвращает reinterpret_cast<const bool*>(reinterpret_cast<const uint8*>(Data) + CalcIsSetOffset())
```

<a id="sym-1257908"></a>

## FOptionalProperty::FOptionalProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 190 · prototype

```
UE_API FOptionalProperty::FOptionalProperty(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245968)

<a id="sym-1257909"></a>

## FOptionalProperty::FOptionalProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 192 · function

```
FOptionalProperty::FOptionalProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 192–192

```
192 Инициализирует — : FOptionalProperty(InOwner, InName)
192 Пустое тело функции.
```

<a id="sym-1257910"></a>

## FOptionalProperty::FOptionalProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 193 · prototype

```
UE_API FOptionalProperty::FOptionalProperty(FFieldVariant InOwner,const UECodeGen_Private::FGenericPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245969)

<a id="sym-1257911"></a>

## FOptionalProperty::FOptionalProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 196 · function

```
FOptionalProperty::FOptionalProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FProperty * InValueProperty)
```

AST · строки 196–204

```
200 Инициализирует — : Super(InBaseParams) , FOptionalPropertyLayout(InValueProperty)
202 Пустое тело функции.
```

<a id="sym-1257912"></a>

## FOptionalProperty::~FOptionalProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 207 · prototype

```
UE_API FOptionalProperty::~FOptionalProperty()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245970)

<a id="sym-1257913"></a>

## FOptionalProperty::SetValueProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 210 · prototype

```
UE_API void FOptionalProperty::SetValueProperty(FProperty * InValueProperty)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245971)

Комментарий исходника

```
Sets the optional property's value property.
```

<a id="sym-1257914"></a>

## FOptionalProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 213 · prototype

```
UE_API void FOptionalProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245975)

Комментарий исходника

```
UObject interface
```

<a id="sym-1257915"></a>

## FOptionalProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 214 · prototype

```
UE_API void FOptionalProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245976)

<a id="sym-1257916"></a>

## FOptionalProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 216 · prototype

```
void FOptionalProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242611)

<a id="sym-1257917"></a>

## FOptionalProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 221 · prototype

```
UE_API void FOptionalProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245977)

Комментарий исходника

```
Field interface
```

<a id="sym-1257918"></a>

## FOptionalProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 222 · prototype

```
UE_API FField * FOptionalProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245978)

<a id="sym-1257919"></a>

## FOptionalProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 223 · prototype

```
UE_API void FOptionalProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245979)

<a id="sym-1257920"></a>

## FOptionalProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 224 · prototype

```
UE_API void FOptionalProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245980)

<a id="sym-1257921"></a>

## FOptionalProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 228 · prototype

```
UE_API FString FOptionalProperty::GetCPPType(FString * ExtendedTypeText=NULL,uint32 CPPExportFlags=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245981)

Комментарий исходника

```
UHT interface
```

<a id="sym-1257922"></a>

## FOptionalProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 229 · prototype

```
UE_API FString FOptionalProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245982)

<a id="sym-1257923"></a>

## FOptionalProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 233 · prototype

```
UE_API void FOptionalProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245983)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1257924"></a>

## FOptionalProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 234 · prototype

```
UE_API bool FOptionalProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245984)

<a id="sym-1257925"></a>

## FOptionalProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 235 · prototype

```
UE_API void FOptionalProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245985)

<a id="sym-1257926"></a>

## FOptionalProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 236 · prototype

```
UE_API bool FOptionalProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245986)

<a id="sym-1257927"></a>

## FOptionalProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 237 · prototype

```
UE_API bool FOptionalProperty::SupportsNetSharedSerialization() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245987)

<a id="sym-1257928"></a>

## FOptionalProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 238 · prototype

```
UE_API void FOptionalProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245988)

<a id="sym-1257929"></a>

## FOptionalProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 239 · prototype

```
UE_API const TCHAR * FOptionalProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245989)

<a id="sym-1257930"></a>

## FOptionalProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 240 · prototype

```
UE_API void FOptionalProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245990)

<a id="sym-1257931"></a>

## FOptionalProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 241 · prototype

```
UE_API void FOptionalProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245991)

<a id="sym-1257932"></a>

## FOptionalProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 242 · prototype

```
UE_API void FOptionalProperty::InitializeValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245992)

<a id="sym-1257933"></a>

## FOptionalProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 243 · prototype

```
UE_API void FOptionalProperty::DestroyValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245993)

<a id="sym-1257934"></a>

## FOptionalProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 244 · prototype

```
UE_API bool FOptionalProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245994)

<a id="sym-1257935"></a>

## FOptionalProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 245 · prototype

```
UE_API void FOptionalProperty::FinishDestroyInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245995)

<a id="sym-1257936"></a>

## FOptionalProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 246 · prototype

```
UE_API void FOptionalProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245996)

<a id="sym-1257937"></a>

## FOptionalProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 247 · prototype

```
UE_API int32 FOptionalProperty::GetMinAlignment() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245997)

<a id="sym-1257938"></a>

## FOptionalProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 248 · prototype

```
UE_API bool FOptionalProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243649)

<a id="sym-1257939"></a>

## FOptionalProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 249 · prototype

```
UE_API void FOptionalProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243635)

<a id="sym-1257940"></a>

## FOptionalProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 250 · prototype

```
UE_API EConvertFromTypeResult FOptionalProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245998)

<a id="sym-1257941"></a>

## FOptionalProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 251 · prototype

```
UE_API uint32 FOptionalProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245999)

<a id="sym-1257942"></a>

## FOptionalProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 252 · prototype

```
UE_API void FOptionalProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245974)

<a id="sym-1257943"></a>

## FOptionalProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 253 · prototype

```
UE_API bool FOptionalProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1246000)

<a id="sym-1257944"></a>

## FOptionalProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 254 · prototype

```
UE_API bool FOptionalProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246001)

<a id="sym-1257945"></a>

## FOptionalProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 255 · prototype

```
UE_API void FOptionalProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246002)

<a id="sym-1257946"></a>

## FOptionalProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 256 · prototype

```
UE_API bool FOptionalProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246003)

<a id="sym-1257947"></a>

## FOptionalProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 257 · prototype

```
UE_API bool FOptionalProperty::HasIntrusiveUnsetOptionalState() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245972)

<a id="sym-1257948"></a>

## FOptionalProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 258 · prototype

```
UE_API bool FOptionalProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245973)

<a id="sym-1257949"></a>

## FOptionalProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 260 · prototype

```
UE_API EPropertyVisitorControlFlow FOptionalProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246004)

<a id="sym-1257950"></a>

## FOptionalProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyOptional.h, строка 261 · prototype

```
UE_API void * FOptionalProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246005)

<a id="sym-1257951"></a>

## UE::FindPropertyByNameAndTypeName

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 36 · prototype

```
UE_API FProperty * UE::FindPropertyByNameAndTypeName(const UStruct * Struct,FName Name,FPropertyTypeName TypeName)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246006)

Комментарий исходника

```
Find a property in Struct that matches both the name and the type.

Type matching uses FProperty::CanSerializeFromTypeName.

@return A matching property if found, otherwise null.
```

<a id="sym-1257952"></a>

## UE::FPropertyValueInContainer::operator bool

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 59 · function

```
UE::FPropertyValueInContainer::operator bool() const
```

Границы Ctags · строки 59–62

```
61 Возвращает !!Property
```

<a id="sym-1257953"></a>

## UE::FPropertyValueInContainer::GetValuePtr

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 66 · function

```
ValueType * UE::FPropertyValueInContainer::GetValuePtr() const
```

AST · строки 66–73

```
69 Возвращает [this]<typename PropertyType>(PropertyType* P) { return P->template ContainerPtrToValuePtr<ValueType>(Container, ArrayIndex); }(Property)
```

<a id="sym-1257954"></a>

## UE::FPropertyValueInContainer::IsDynamicContainerElement

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 76 · function

```
bool UE::FPropertyValueInContainer::IsDynamicContainerElement() const
```

Результат определяет оператор == для левого операнда Struct и правого операнда nullptr.

AST · строки 76–79

```
78 Возвращает Struct == nullptr
```

<a id="sym-1257955"></a>

## UE::FPropertyPathNameResolver::FPropertyPathNameResolver

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 87 · prototype

```
UE_API UE::FPropertyPathNameResolver::FPropertyPathNameResolver(const FPropertyPathName & Path,UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246009)

<a id="sym-1257956"></a>

## UE::FPropertyPathNameResolver::operator bool

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 96 · function

```
UE::FPropertyPathNameResolver::operator bool() const
```

Границы Ctags · строки 96–99

```
98 Возвращает !!Value
```

<a id="sym-1257957"></a>

## UE::FPropertyPathNameResolver::Next

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 102 · prototype

```
UE_API FPropertyPathNameResolver & UE::FPropertyPathNameResolver::Next()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246010)

Комментарий исходника

```
in the case of wildcarded paths, Next() will iterate to the next available index in the conatainer(s).
```

<a id="sym-1257958"></a>

## UE::FPropertyPathNameResolver::BuildChangeEvent

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 103 · prototype

```
UE_API bool UE::FPropertyPathNameResolver::BuildChangeEvent(TSharedPtr<FPropertyChangedChainEvent> & OutEvent,int32 ChangeType)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246011)

<a id="sym-1257959"></a>

## UE::FPropertyPathNameResolver::Reset

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 104 · prototype

```
UE_API void UE::FPropertyPathNameResolver::Reset()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246012)

<a id="sym-1257960"></a>

## UE::FPropertyPathNameResolver::Resolve

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 107 · prototype

```
FPropertyPathNameResolver & UE::FPropertyPathNameResolver::Resolve()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246013)

<a id="sym-1257961"></a>

## UE::TryResolvePropertyPath

Source/Runtime/CoreUObject/Public/UObject/PropertyPathFunctions.h, строка 132 · prototype

```
UE_API FPropertyValueInContainer UE::TryResolvePropertyPath(const FPropertyPathName & Path,UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246008)

Комментарий исходника

```
Try to resolve the property path to a property value within the object.

@param Path The non-empty property path to resolve.
@param Object The object representing the root of the property path to resolve.
@return A valid property value reference if resolved, otherwise an invalid reference.
```

<a id="sym-1257962"></a>

## UE::FPropertyPathNameSegment::PackNameWithIndex

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 32 · function

```
FName UE::FPropertyPathNameSegment::PackNameWithIndex() const
```

AST · строки 32–35

```
34 Возвращает FName(Name, NAME_EXTERNAL_TO_INTERNAL(Index))
```

<a id="sym-1257963"></a>

## UE::FPropertyPathNameSegment::SetNameWithIndex

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 37 · function

```
FPropertyPathNameSegment UE::FPropertyPathNameSegment::SetNameWithIndex(FName NameWithIndex) const
```

AST · строки 37–40

```
39 Возвращает {FName(NameWithIndex, NAME_NO_NUMBER_INTERNAL), Type, NAME_INTERNAL_TO_EXTERNAL(NameWithIndex.GetNumber())}
```

<a id="sym-1257964"></a>

## UE::FPropertyPathNameSegment::SetType

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 42 · function

```
FPropertyPathNameSegment UE::FPropertyPathNameSegment::SetType(FPropertyTypeName NewType) const
```

AST · строки 42–45

```
44 Возвращает {Name, NewType, Index}
```

<a id="sym-1257965"></a>

## UE::FPropertyPathNameSegment::ToJsonValue

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 47 · prototype

```
UE_API TSharedRef<FJsonValue> UE::FPropertyPathNameSegment::ToJsonValue() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246023)

<a id="sym-1257966"></a>

## UE::FPropertyPathNameSegment::FromJsonValue

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 48 · prototype

```
UE_API bool UE::FPropertyPathNameSegment::FromJsonValue(const TSharedPtr<FJsonValue> & JsonValue,FPropertyPathNameSegment & OutSegment)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246024)

<a id="sym-1257967"></a>

## UE::FPropertyPathName::FSegment::Unpack

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 65 · function

```
FPropertyPathNameSegment UE::FPropertyPathName::FSegment::Unpack() const
```

AST · строки 65–68

```
67 Возвращает FPropertyPathNameSegment().SetNameWithIndex(NameWithIndex).SetType(Type)
```

<a id="sym-1257968"></a>

## UE::FPropertyPathName::FSegment::Pack

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 70 · function

```
FSegment UE::FPropertyPathName::FSegment::Pack(const FPropertyPathNameSegment & Segment)
```

AST · строки 70–73

```
72 Возвращает {Segment.PackNameWithIndex(), Segment.Type}
```

<a id="sym-1257969"></a>

## UE::FPropertyPathName::FSegment::operator ==

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 75 · prototype

```
bool UE::FPropertyPathName::FSegment::operator ==(const FSegment & Segment) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246014)

<a id="sym-1257970"></a>

## UE::FPropertyPathName::FSegment::operator <

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 76 · prototype

```
bool UE::FPropertyPathName::FSegment::operator <(const FSegment & Segment) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246015)

<a id="sym-1257971"></a>

## UE::FPropertyPathName::FSegment::Compare

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 77 · prototype

```
int32 UE::FPropertyPathName::FSegment::Compare(const FSegment & Segment) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246016)

<a id="sym-1257972"></a>

## UE::FPropertyPathName::GetSegmentCount

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 82 · function

```
int32 UE::FPropertyPathName::GetSegmentCount() const
```

Возвращает результат Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Segments.Num()
```

<a id="sym-1257973"></a>

## UE::FPropertyPathName::GetSegment

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 88 · function

```
FPropertyPathNameSegment UE::FPropertyPathName::GetSegment(int32 Index) const
```

AST · строки 88–91

```
90 Возвращает Segments[Index].Unpack()
```

<a id="sym-1257974"></a>

## UE::FPropertyPathName::SetSegment

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 94 · function

```
void UE::FPropertyPathName::SetSegment(int32 Index,const FPropertyPathNameSegment & Segment)
```

AST · строки 94–97

```
96 Записывает в Segments[Index] значение FSegment::Pack(Segment)
```

<a id="sym-1257975"></a>

## UE::FPropertyPathName::Push

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 100 · function

```
void UE::FPropertyPathName::Push(const FPropertyPathNameSegment & Segment)
```

AST · строки 100–103

```
102 Вызывает Segments.Emplace(FSegment::Pack(Segment))
```

<a id="sym-1257976"></a>

## UE::FPropertyPathName::Pop

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 106 · function

```
void UE::FPropertyPathName::Pop()
```

Передаёт управление Segments.Pop с аргументами EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Segments.Pop(EAllowShrinking::No)
```

<a id="sym-1257977"></a>

## UE::FPropertyPathName::SetIndex

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 112 · function

```
void UE::FPropertyPathName::SetIndex(int32 Index)
```

AST · строки 112–118

```
114 Если (!Segments.IsEmpty())
116   Вызывает Segments.Last().NameWithIndex.SetNumber(NAME_EXTERNAL_TO_INTERNAL(Index))
```

<a id="sym-1257978"></a>

## UE::FPropertyPathName::IsEmpty

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 120 · function

```
bool UE::FPropertyPathName::IsEmpty() const
```

Возвращает результат Segments.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Segments.IsEmpty()
```

<a id="sym-1257979"></a>

## UE::FPropertyPathName::Empty

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 121 · function

```
void UE::FPropertyPathName::Empty()
```

Передаёт управление Segments.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает Segments.Empty()
```

<a id="sym-1257980"></a>

## UE::FPropertyPathName::Reset

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 122 · function

```
void UE::FPropertyPathName::Reset()
```

Передаёт управление Segments.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает Segments.Reset()
```

<a id="sym-1257981"></a>

## UE::FPropertyPathName::operator ==

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 124 · prototype

```
UE_API bool UE::FPropertyPathName::operator ==(const FPropertyPathName & Path) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246017)

<a id="sym-1257982"></a>

## UE::FPropertyPathName::operator <

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 125 · prototype

```
UE_API bool UE::FPropertyPathName::operator <(const FPropertyPathName & Path) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246018)

<a id="sym-1257983"></a>

## UE::FPropertyPathName::operator !=

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 127 · function

```
bool UE::FPropertyPathName::operator !=(const FPropertyPathName & Path) const
```

AST · строки 127–127

```
127 Возвращает !(*this == Path)
```

<a id="sym-1257984"></a>

## UE::FPropertyPathName::operator <=

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 128 · function

```
bool UE::FPropertyPathName::operator <=(const FPropertyPathName & Path) const
```

AST · строки 128–128

```
128 Возвращает !(Path < *this)
```

<a id="sym-1257985"></a>

## UE::FPropertyPathName::operator >=

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 129 · function

```
bool UE::FPropertyPathName::operator >=(const FPropertyPathName & Path) const
```

AST · строки 129–129

```
129 Возвращает !(*this < Path)
```

<a id="sym-1257986"></a>

## UE::FPropertyPathName::operator >

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 130 · function

```
bool UE::FPropertyPathName::operator >(const FPropertyPathName & Path) const
```

AST · строки 130–130

```
130 Возвращает (Path < *this)
```

<a id="sym-1257987"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 132 · function

```
FStringBuilderBase & UE::operator <<(FStringBuilderBase & Builder,const FPropertyPathName & Path)
```

Границы Ctags · строки 132–136

```
134 Вызывает Path.ToString(Builder)
135 Возвращает Builder
```

<a id="sym-1257988"></a>

## UE::FPropertyPathName::ToString

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 138 · prototype

```
UE_API void UE::FPropertyPathName::ToString(FStringBuilderBase & Out,FStringView Separator=TEXTVIEW (" -> ")) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246019)

<a id="sym-1257989"></a>

## UE::FPropertyPathName::ToJsonValue

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 140 · prototype

```
UE_API TSharedRef<FJsonValue> UE::FPropertyPathName::ToJsonValue() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246020)

<a id="sym-1257990"></a>

## UE::FPropertyPathName::FromJsonValue

Source/Runtime/CoreUObject/Public/UObject/PropertyPathName.h, строка 141 · prototype

```
UE_API bool UE::FPropertyPathName::FromJsonValue(const TSharedPtr<FJsonValue> & JsonValue,FPropertyPathName & OutPath)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246021)

<a id="sym-1257991"></a>

## FPropertyProxyArchive::FPropertyProxyArchive

Source/Runtime/CoreUObject/Public/UObject/PropertyProxyArchive.h, строка 30 · function

```
FPropertyProxyArchive::FPropertyProxyArchive(FArchive & InInnerArchive,int32 & InBytecodeIndex,UStruct * InContainer)
```

AST · строки 30–36

```
31 Инициализирует — : FArchiveProxy(InInnerArchive) , BytecodeIndex(InBytecodeIndex) , Container(InContainer)
35 Записывает в ArIsFilterEditorOnly значение InnerArchive.ArIsFilterEditorOnly
```

<a id="sym-1257992"></a>

## FPropertyProxyArchive::operator <<

Source/Runtime/CoreUObject/Public/UObject/PropertyProxyArchive.h, строка 37 · function

```
FArchive & FPropertyProxyArchive::operator <<(FField * & Value)
```

Границы Ctags · строки 37–58

```
39 Если (!IsPersistent() || IsObjectReferenceCollector())
42   Операция — InnerArchive << Value
46 Объявляет — TFieldPath<FField> PropertyPath(Value);
47 Операция — *this << PropertyPath
48 Если (IsLoading())
50   Записывает в Value значение PropertyPath.Get(Container)
51   Если (!Value && !PropertyPath.IsPathToFieldEmpty())
54     Вызывает UnresolvedProperties.Add(TPair<TFieldPath<FField>, int32>(PropertyPath, BytecodeIndex))
57 Возвращает *this
```

<a id="sym-1257993"></a>

## FPropertyTag::FPropertyTag

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 58 · prototype

```
FPropertyTag::FPropertyTag()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246210)

Комментарий исходника

```
Constructors.
```

<a id="sym-1257994"></a>

## FPropertyTag::FPropertyTag

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 59 · prototype

```
UE_INTERNAL FPropertyTag::FPropertyTag(FProperty * Property,int32 InIndex,uint8 * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1257995"></a>

## FPropertyTag::GetProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 61 · function

```
FProperty * FPropertyTag::GetProperty() const
```

AST · строки 61–64

```
63 Возвращает Prop
```

<a id="sym-1257996"></a>

## FPropertyTag::SetProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 66 · prototype

```
void FPropertyTag::SetProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246212)

<a id="sym-1257997"></a>

## FPropertyTag::SetPropertyGuid

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 67 · prototype

```
void FPropertyTag::SetPropertyGuid(const FGuid & InPropertyGuid)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246213)

<a id="sym-1257998"></a>

## FPropertyTag::GetType

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 69 · function

```
UE::FPropertyTypeName FPropertyTag::GetType() const
```

AST · строки 69–69

```
69 Возвращает TypeName
```

<a id="sym-1257999"></a>

## FPropertyTag::SetType

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 70 · prototype

```
void FPropertyTag::SetType(UE::FPropertyTypeName TypeName)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246214)

<a id="sym-1258000"></a>

## FPropertyTag::SerializeTaggedProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 77 · prototype

```
void FPropertyTag::SerializeTaggedProperty(FArchive & Ar,FProperty * Property,uint8 * Value,const uint8 * Defaults) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246224)

Комментарий исходника

```
Property serializer.
```

