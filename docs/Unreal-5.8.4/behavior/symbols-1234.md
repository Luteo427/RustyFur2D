# Записи 1233001–1234000

[По модулям](README.md) · [Предыдущий том](symbols-1233.md) · [Следующий том](symbols-1235.md)

<a id="sym-1233001"></a>

## TMulticastScriptDelegate::TMulticastScriptDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1105 · prototype

```
TMulticastScriptDelegate::TMulticastScriptDelegate()
```

Явное объявление · строки 1105–1105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233002"></a>

## TMulticastScriptDelegate::TMulticastScriptDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1107 · function

```
TMulticastScriptDelegate::TMulticastScriptDelegate(const TMulticastScriptDelegate & Other)
```

AST · строки 1107–1117

```
1109 Объявляет — InvocationListType LocalCopy;
1112 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
1113 Записывает в LocalCopy значение Other.InvocationList
1116 Записывает в InvocationList значение MoveTemp(LocalCopy)
```

<a id="sym-1233003"></a>

## TMulticastScriptDelegate::operator =

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1119 · function

```
TMulticastScriptDelegate & TMulticastScriptDelegate::operator =(const TMulticastScriptDelegate & Other)
```

Границы Ctags · строки 1119–1133

```
1121 Объявляет — InvocationListType LocalCopy;
1123 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
1124 Записывает в LocalCopy значение Other.InvocationList
1128 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1129 Записывает в InvocationList значение MoveTemp(LocalCopy)
1132 Возвращает *this
```

<a id="sym-1233004"></a>

## TMulticastScriptDelegate::TMulticastScriptDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1135 · function

```
TMulticastScriptDelegate::TMulticastScriptDelegate(TMulticastScriptDelegate && Other)
```

AST · строки 1135–1145

```
1137 Объявляет — InvocationListType LocalStorage;
1140 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
1141 Записывает в LocalStorage значение MoveTemp(Other.InvocationList)
1144 Записывает в InvocationList значение MoveTemp(LocalStorage)
```

<a id="sym-1233005"></a>

## TMulticastScriptDelegate::operator =

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1147 · function

```
TMulticastScriptDelegate & TMulticastScriptDelegate::operator =(TMulticastScriptDelegate && Other)
```

Границы Ctags · строки 1147–1162

```
1149 Объявляет — InvocationListType LocalStorage;
1152 Объявляет — FReadAccessScope OtherReadScope = Other.GetReadAccessScope();
1153 Записывает в LocalStorage значение MoveTemp(Other.InvocationList)
1157 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1158 Записывает в InvocationList значение MoveTemp(LocalStorage)
1161 Возвращает *this
```

<a id="sym-1233006"></a>

## TMulticastScriptDelegate::IsBound

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1171 · function

```
bool TMulticastScriptDelegate::IsBound() const
```

AST · строки 1171–1176

```
1173 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1175 Возвращает InvocationList.Num() > 0
```

<a id="sym-1233007"></a>

## TMulticastScriptDelegate::Contains

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1184 · function

```
bool TMulticastScriptDelegate::Contains(const TScriptDelegate<ThreadSafetyMode> & InDelegate) const
```

AST · строки 1184–1197

```
1186 Объявляет — const UObject* Object;
1187 Объявляет — FName FunctionName;
1190 Объявляет — FReadAccessScope OtherReadScope = InDelegate.GetReadAccessScope();
1191 Записывает в Object значение InDelegate.Object.Get()
1192 Записывает в FunctionName значение InDelegate.FunctionName
1196 Возвращает Contains(Object, FunctionName)
```

<a id="sym-1233008"></a>

## TMulticastScriptDelegate::Contains

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1206 · function

```
bool TMulticastScriptDelegate::Contains(const UObject * InObject,FName InFunctionName) const
```

AST · строки 1206–1215

```
1210 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1212 Возвращает InvocationList.ContainsByPredicate( [=]( const UnicastDelegateType& Delegate ){ return Delegate.GetFunctionName() == InFunctionName && Delegate.IsBoundToObjectEvenIfUnreachable(InObject); } )
```

<a id="sym-1233009"></a>

## TMulticastScriptDelegate::Contains::__anon09bddcb20402

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1212 · function

```
TMulticastScriptDelegate::Contains::__anon09bddcb20402( const UnicastDelegateType& Delegate )
```

Лямбда AST · строки 1212–1214

```
1212 Захват лямбды — [=]
1213 Возвращает Delegate.GetFunctionName() == InFunctionName && Delegate.IsBoundToObjectEvenIfUnreachable(InObject)
```

<a id="sym-1233010"></a>

## TMulticastScriptDelegate::Add

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1222 · function

```
void TMulticastScriptDelegate::Add(const TScriptDelegate<ThreadSafetyMode> & InDelegate)
```

AST · строки 1222–1235

```
1224 Объявляет — UnicastDelegateType LocalCopy = UnicastDelegateType::CopyFrom(InDelegate);
1227 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1230 Вызывает CompactInvocationList()
1233 Вызывает AddInternal(MoveTemp(LocalCopy))
```

<a id="sym-1233011"></a>

## TMulticastScriptDelegate::AddUnique

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1243 · function

```
void TMulticastScriptDelegate::AddUnique(const TScriptDelegate<ThreadSafetyMode> & InDelegate)
```

AST · строки 1243–1256

```
1245 Объявляет — UnicastDelegateType LocalCopy = UnicastDelegateType::CopyFrom(InDelegate);
1248 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1251 Вызывает AddUniqueInternal(MoveTemp(LocalCopy))
1254 Вызывает CompactInvocationList()
```

<a id="sym-1233012"></a>

## TMulticastScriptDelegate::Remove

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1264 · function

```
void TMulticastScriptDelegate::Remove(const TScriptDelegate<ThreadSafetyMode> & InDelegate)
```

AST · строки 1264–1277

```
1266 Объявляет — UnicastDelegateType LocalCopy = UnicastDelegateType::CopyFrom(InDelegate);
1269 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1272 Вызывает RemoveInternal(LocalCopy)
1275 Вызывает CompactInvocationList()
```

<a id="sym-1233013"></a>

## TMulticastScriptDelegate::Remove

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1286 · function

```
void TMulticastScriptDelegate::Remove(const UObject * InObject,FName InFunctionName)
```

AST · строки 1286–1297

```
1290 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1293 Вызывает RemoveInternal( InObject, InFunctionName )
1296 Вызывает CompactInvocationList()
```

<a id="sym-1233014"></a>

## TMulticastScriptDelegate::RemoveAll

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1307 · function

```
void TMulticastScriptDelegate::RemoveAll(const UObject * Object)
```

AST · строки 1307–1320

```
1309 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1311 Цикл — for (int32 BindingIndex = InvocationList.Num() - 1; BindingIndex >= 0; --BindingIndex)
1313   Объявляет — const UnicastDelegateType& Binding = InvocationList[BindingIndex];
1315   Если (Binding.IsBoundToObject(Object) || Binding.IsCompactable())
1317     Вызывает InvocationList.RemoveAtSwap(BindingIndex)
```

<a id="sym-1233015"></a>

## TMulticastScriptDelegate::Clear

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1325 · function

```
void TMulticastScriptDelegate::Clear()
```

AST · строки 1325–1329

```
1327 Объявляет — FWriteAccessScope WriteScope = GetWriteAccessScope();
1328 Вызывает InvocationList.Empty()
```

<a id="sym-1233016"></a>

## TMulticastScriptDelegate::ToString

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1337 · function

```
FString TMulticastScriptDelegate::ToString() const
```

AST · строки 1337–1358

```
1339 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1341 Если ( IsBound() )
1343   Объявляет — FString AllDelegatesString = "[";
1344   Объявляет — bool bAddComma = false;
1345   Цикл — for( typename InvocationListType::TConstIterator CurDelegate( InvocationList ); CurDelegate; ++CurDelegate )
1347     Если (bAddComma)
1349       Обновляет AllDelegatesString операцией += с TEXT( ", " )
1351     Записывает в bAddComma значение true
1352     Обновляет AllDelegatesString операцией += с CurDelegate->template ToString<UObjectTemplate>()
1354   Обновляет AllDelegatesString операцией += с TEXT( "]" )
1355   Возвращает AllDelegatesString
1357 Возвращает TEXT( "<Unbound>" )
```

<a id="sym-1233017"></a>

## operator <<

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1361 · function

```
FArchive & operator <<(FArchive & Ar,TMulticastScriptDelegate & D)
```

Границы Ctags с фрагментами · строки 1361–1397

```
1364 Если (!Ar.IsSaving())
1366   Объявляет — FWriteAccessScope WriteScope = D.GetWriteAccessScope();
1367   Операция — Ar << D.InvocationList
1371   Если (Ar.IsLoading() #if UE_WITH_REMOTE_OBJECT_HANDLE && !Ar.HasAnyPortFlags(PPF_AvoidRemoteObjectMigration) #endif )
1377     Вызывает D.CompactInvocationList()
1380 Иначе
1382   Объявляет — FReadAccessScope ReadScope = D.GetReadAccessScope();
1385   Операция — typedef TArray<UnicastDelegateType, TInlineAllocator<4>> FInlineInvocationList;
1386   Объявляет — FInlineInvocationList CompactedList;
1387   Перебор — for (const UnicastDelegateType& Delegate : D.InvocationList)
1389     Если (!Delegate.IsCompactable())
1391       Вызывает CompactedList.Add(Delegate)
1394   Операция — Ar << CompactedList
1396 Возвращает Ar
```

<a id="sym-1233018"></a>

## operator <<

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1399 · function

```
void operator <<(FStructuredArchive::FSlot Slot,TMulticastScriptDelegate & D)
```

AST · строки 1399–1418

```
1401 Объявляет — FWriteAccessScope WriteScope = D.GetWriteAccessScope();
1403 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1405 Если (UnderlyingArchive.IsSaving())
1408   Вызывает D.CompactInvocationList()
1411 Операция — Slot << D.InvocationList
1413 Если (UnderlyingArchive.IsLoading())
1416   Вызывает D.CompactInvocationList()
```

<a id="sym-1233019"></a>

## TMulticastScriptDelegate::ProcessDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1429 · function

```
void TMulticastScriptDelegate::ProcessDelegate(void * Parameters) const
```

AST · строки 1429–1459

```
1432 Объявляет — FReadAccessScope ReadScope = const_cast<TMulticastScriptDelegate*>(this)->GetReadAccessScope();
1434 Если ( InvocationList.Num() > 0 )
1437   Операция — typedef TArray< UnicastDelegateType, TInlineAllocator< 4 > > FInlineInvocationList;
1438   Объявляет — FInlineInvocationList InvocationListCopy = FInlineInvocationList(InvocationList);
1441   Цикл — for( typename FInlineInvocationList::TConstIterator FunctionIt( InvocationListCopy ); FunctionIt; ++FunctionIt )
1443     Если ( FunctionIt->IsBound() )
1446       Вызывает FunctionIt->template ProcessDelegate<UObjectTemplate>(Parameters)
1453 Объявляет — FWriteAccessScope WriteScope = const_cast<TMulticastScriptDelegate*>(this)->GetWriteAccessScope();
1457 Вызывает CompactInvocationList()
```

<a id="sym-1233020"></a>

## TMulticastScriptDelegate::ProcessMulticastDelegate

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1463 · function

```
UE_REWRITE void TMulticastScriptDelegate::ProcessMulticastDelegate(void * Parameters) const
```

Передаёт управление ProcessDelegate с аргументами Parameters. Сам вызов записан как отдельная инструкция.

AST · строки 1463–1466

```
1465 Вызывает ProcessDelegate(Parameters)
```

<a id="sym-1233021"></a>

## TMulticastScriptDelegate::GetAllObjects

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1473 · function

```
TArray<UObject * > TMulticastScriptDelegate::GetAllObjects() const
```

AST · строки 1473–1487

```
1475 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1477 Объявляет — TArray< UObject* > OutputList;
1478 Цикл — for( typename InvocationListType::TIterator CurDelegate( InvocationList ); CurDelegate; ++CurDelegate )
1480   Объявляет — UObject* CurObject = CurDelegate->GetUObject();
1481   Если ( CurObject != nullptr )
1483     Вызывает OutputList.Add( CurObject )
1486 Возвращает OutputList
```

<a id="sym-1233022"></a>

## TMulticastScriptDelegate::GetAllObjectsEvenIfUnreachable

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1494 · function

```
TArray<UObject * > TMulticastScriptDelegate::GetAllObjectsEvenIfUnreachable() const
```

AST · строки 1494–1507

```
1496 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1497 Операция — using WeakPtrType = typename UnicastDelegateType::WeakPtrType;
1498 Объявляет — TArray<UObject*> Result;
1499 Цикл — for (typename InvocationListType::TIterator CurDelegate(InvocationList); CurDelegate; ++CurDelegate)
1501   Если (UObject* CurObjectPtr = CurDelegate->GetUObjectEvenIfUnreachable())
1503     Вызывает Result.Add(CurObjectPtr)
1506 Возвращает Result
```

<a id="sym-1233023"></a>

## TMulticastScriptDelegate::GetAllObjectRefsEvenIfUnreachable

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1511 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<typename UnicastDelegateType::WeakPtrType * > TMulticastScriptDelegate::GetAllObjectRefsEvenIfUnreachable() const
```

AST · строки 1511–1525

```
1513 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1514 Операция — using WeakPtrType = typename UnicastDelegateType::WeakPtrType;
1515 Объявляет — TArray< WeakPtrType* > OutputList;
1516 Цикл — for( typename InvocationListType::TIterator CurDelegate( InvocationList ); CurDelegate; ++CurDelegate )
1518   Объявляет — WeakPtrType& CurObject = CurDelegate->GetUObjectRef();
1519   Если ( CurObject.GetEvenIfUnreachable() != nullptr )
1521     Вызывает OutputList.Add( &CurObject )
1524 Возвращает OutputList
```

<a id="sym-1233024"></a>

## TMulticastScriptDelegate::GetAllocatedSize

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1531 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS SIZE_T TMulticastScriptDelegate::GetAllocatedSize() const
```

AST · строки 1531–1535

```
1533 Объявляет — FReadAccessScope ReadScope = GetReadAccessScope();
1534 Возвращает InvocationList.GetAllocatedSize()
```

<a id="sym-1233025"></a>

## TMulticastScriptDelegate::AddInternal

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1544 · function

```
void TMulticastScriptDelegate::AddInternal(UnicastDelegateType && InDelegate)
```

AST · строки 1544–1555

```
1546 Ветка препроцессора — #if DO_ENSURE
1548   Объявляет — const int32 NumFunctions = InvocationList.Num();
1549   Цикл — for( int32 CurFunctionIndex = 0; CurFunctionIndex < NumFunctions; ++CurFunctionIndex )
1551     Операция — (void)ensure( InvocationList[ CurFunctionIndex ] != InDelegate )
1554 Вызывает InvocationList.Add(MoveTemp(InDelegate))
```

<a id="sym-1233026"></a>

## TMulticastScriptDelegate::AddUniqueInternal

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1563 · function

```
void TMulticastScriptDelegate::AddUniqueInternal(UnicastDelegateType && InDelegate)
```

AST · строки 1563–1567

```
1566 Вызывает InvocationList.AddUnique(MoveTemp(InDelegate))
```

<a id="sym-1233027"></a>

## TMulticastScriptDelegate::RemoveInternal

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1575 · function

```
void TMulticastScriptDelegate::RemoveInternal(const UnicastDelegateType & InDelegate) const
```

Передаёт управление InvocationList.RemoveSingleSwap с аргументами InDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 1575–1578

```
1577 Вызывает InvocationList.RemoveSingleSwap(InDelegate)
```

<a id="sym-1233028"></a>

## TMulticastScriptDelegate::RemoveInternal

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1587 · function

```
void TMulticastScriptDelegate::RemoveInternal(const UObject * InObject,FName InFunctionName) const
```

AST · строки 1587–1597

```
1589 Объявляет — int32 FoundDelegate = InvocationList.IndexOfByPredicate([=](const UnicastDelegateType& Delegate) { return Delegate.GetFunctionName() == InFunctionName && Delegate.IsBoundToObjectEvenIfUnreachable(InObject); });
1593 Если (FoundDelegate != INDEX_NONE)
1595   Вызывает InvocationList.RemoveAtSwap(FoundDelegate, EAllowShrinking::No)
```

<a id="sym-1233029"></a>

## TMulticastScriptDelegate::RemoveInternal::__anon09bddcb20502

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1589 · function

```
TMulticastScriptDelegate::RemoveInternal::__anon09bddcb20502(const UnicastDelegateType& Delegate)
```

Лямбда AST · строки 1589–1591

```
1589 Захват лямбды — [=]
1590 Возвращает Delegate.GetFunctionName() == InFunctionName && Delegate.IsBoundToObjectEvenIfUnreachable(InObject)
```

<a id="sym-1233030"></a>

## TMulticastScriptDelegate::CompactInvocationList

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1600 · function

```
void TMulticastScriptDelegate::CompactInvocationList() const
```

AST · строки 1600–1605

```
1602 Вызывает InvocationList.RemoveAllSwap([](const UnicastDelegateType& Delegate){ return Delegate.IsCompactable(); })
```

<a id="sym-1233031"></a>

## TMulticastScriptDelegate::CompactInvocationList::__anon09bddcb20602

Source/Runtime/Core/Public/UObject/ScriptDelegates.h, строка 1602 · function

```
TMulticastScriptDelegate::CompactInvocationList::__anon09bddcb20602(const UnicastDelegateType& Delegate)
```

Лямбда AST · строки 1602–1604

```
1602 Захват лямбды — []
1603 Возвращает Delegate.IsCompactable()
```

<a id="sym-1233032"></a>

## FSequencerObjectVersion::FSequencerObjectVersion

Source/Runtime/Core/Public/UObject/SequencerObjectVersion.h, строка 63 · function

```
FSequencerObjectVersion::FSequencerObjectVersion()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1233033"></a>

## UEStrongObjectPtr_Private::ReleaseUObject

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 18 · prototype

```
void UEStrongObjectPtr_Private::ReleaseUObject(const UObject *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 128](symbols-1234.md#sym-1233048) · [строка 165](symbols-1234.md#sym-1233051)

<a id="sym-1233034"></a>

## TStrongObjectPtr::TStrongObjectPtr

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 30 · function

```
TStrongObjectPtr::TStrongObjectPtr(TStrongObjectPtr && InOther)
```

AST · строки 30–34

```
31 Инициализирует — : Object(InOther.Object)
33 Записывает в InOther.Object значение nullptr
```

<a id="sym-1233035"></a>

## TStrongObjectPtr::operator =

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 36 · function

```
TStrongObjectPtr & TStrongObjectPtr::operator =(TStrongObjectPtr && InOther)
```

Границы Ctags · строки 36–45

```
38 Если (this != &InOther)
40   Вызывает Reset()
41   Записывает в Object значение InOther.Object
42   Записывает в InOther.Object значение nullptr
44 Возвращает *this
```

<a id="sym-1233036"></a>

## TStrongObjectPtr::~TStrongObjectPtr

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 47 · function

```
UE_FORCEINLINE_HINT TStrongObjectPtr::~TStrongObjectPtr()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Reset()
```

<a id="sym-1233037"></a>

## TStrongObjectPtr::TStrongObjectPtr

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 52 · function

```
UE_FORCEINLINE_HINT TStrongObjectPtr::TStrongObjectPtr(TYPE_OF_NULLPTR=nullptr)
```

AST · строки 52–55

```
54 Операция — static_assert(TPointerIsConvertibleFromTo<ObjectType, const volatile UObject>::Value, "TStrongObjectPtr can only be constructed with UObject types");
```

<a id="sym-1233038"></a>

## TStrongObjectPtr::TStrongObjectPtr

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 57 · function

```
TStrongObjectPtr::TStrongObjectPtr(ObjectType * InObject)
```

AST · строки 57–61

```
59 Операция — static_assert(TPointerIsConvertibleFromTo<ObjectType, const volatile UObject>::Value, "TStrongObjectPtr can only be constructed with UObject types");
60 Вызывает Reset(InObject)
```

<a id="sym-1233039"></a>

## TStrongObjectPtr::TStrongObjectPtr

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 63 · function

```
UE_FORCEINLINE_HINT TStrongObjectPtr::TStrongObjectPtr(const TStrongObjectPtr & InOther)
```

AST · строки 63–66

```
65 Вызывает Reset(InOther.Get())
```

<a id="sym-1233040"></a>

## TStrongObjectPtr::TStrongObjectPtr

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 73 · function

```
UE_FORCEINLINE_HINT TStrongObjectPtr::TStrongObjectPtr(const TStrongObjectPtr<OtherObjectType,OtherReferencerNameProvider> & InOther)
```

AST · строки 73–76

```
75 Вызывает Reset(InOther.Get())
```

<a id="sym-1233041"></a>

## TStrongObjectPtr::operator =

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 78 · function

```
TStrongObjectPtr & TStrongObjectPtr::operator =(const TStrongObjectPtr & InOther)
```

Границы Ctags · строки 78–82

```
80 Вызывает Reset(InOther.Get())
81 Возвращает *this
```

<a id="sym-1233042"></a>

## TStrongObjectPtr::operator =

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 89 · function

```
TStrongObjectPtr & TStrongObjectPtr::operator =(const TStrongObjectPtr<OtherObjectType,OtherReferencerNameProvider> & InOther)
```

Границы Ctags · строки 89–93

```
91 Вызывает Reset(InOther.Get())
92 Возвращает *this
```

<a id="sym-1233043"></a>

## TStrongObjectPtr::operator *

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 95 · function

```
ObjectType & TStrongObjectPtr::operator *() const
```

Границы Ctags · строки 95–99

```
97 Вызывает check(IsValid())
98 Возвращает *(ObjectType*)Get()
```

<a id="sym-1233044"></a>

## TStrongObjectPtr::operator ->

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 101 · function

```
ObjectType * TStrongObjectPtr::operator ->() const
```

AST · строки 101–105

```
103 Вызывает check(IsValid())
104 Возвращает (ObjectType*)Get()
```

<a id="sym-1233045"></a>

## TStrongObjectPtr::IsValid

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 107 · function

```
UE_FORCEINLINE_HINT bool TStrongObjectPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 107–110

```
109 Возвращает Object != nullptr
```

<a id="sym-1233046"></a>

## TStrongObjectPtr::operator bool

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 112 · function

```
UE_FORCEINLINE_HINT TStrongObjectPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–115

```
114 Возвращает IsValid()
```

<a id="sym-1233047"></a>

## TStrongObjectPtr::Get

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 117 · function

```
UE_FORCEINLINE_HINT ObjectType * TStrongObjectPtr::Get() const
```

AST · строки 117–120

```
119 Возвращает (ObjectType*)Object
```

<a id="sym-1233048"></a>

## TStrongObjectPtr::Reset

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 122 · function

```
void TStrongObjectPtr::Reset()
```

AST · строки 122–131

```
124 Если (Object)
128   Вызывает UEStrongObjectPtr_Private::ReleaseUObject(Object)
129   Записывает в Object значение nullptr
```

<a id="sym-1233049"></a>

## TStrongObjectPtr::Attach

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 137 · function

```
void TStrongObjectPtr::Attach(ObjectType * InNewObject)
```

AST · строки 137–141

```
139 Вызывает Reset()
140 Записывает в Object значение InNewObject
```

<a id="sym-1233050"></a>

## TStrongObjectPtr::Detach

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 144 · function

```
ObjectType * TStrongObjectPtr::Detach()
```

AST · строки 144–149

```
146 Объявляет — ObjectType* DetachedObject = Get();
147 Записывает в Object значение nullptr
148 Возвращает DetachedObject
```

<a id="sym-1233051"></a>

## TStrongObjectPtr::Reset

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 152 · function

```
void TStrongObjectPtr::Reset(ObjectType * InNewObject)
```

AST · строки 152–174

```
154 Если (InNewObject)
156   Если (Object == InNewObject)
158     Завершает вызов без значения
161   Если (Object)
165     Вызывает UEStrongObjectPtr_Private::ReleaseUObject(Object)
167   Вызывает InNewObject->AddRef()
168   Записывает в Object значение InNewObject
170 Иначе
172   Вызывает Reset()
```

<a id="sym-1233052"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 176 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TStrongObjectPtr & InStrongObjectPtr)
```

AST · строки 176–179

```
178 Возвращает GetTypeHash(InStrongObjectPtr.Get())
```

<a id="sym-1233053"></a>

## operator ==

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 186 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TStrongObjectPtr & InLHS,const TStrongObjectPtr & InRHS)
```

AST · строки 186–189

```
188 Возвращает InLHS.Get() == InRHS.Get()
```

<a id="sym-1233054"></a>

## operator ==

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 191 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TStrongObjectPtr & InLHS,TYPE_OF_NULLPTR)
```

AST · строки 191–194

```
193 Возвращает !InLHS.IsValid()
```

<a id="sym-1233055"></a>

## operator ==

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 196 · function

```
UE_FORCEINLINE_HINT bool operator ==(TYPE_OF_NULLPTR,const TStrongObjectPtr & InRHS)
```

AST · строки 196–199

```
198 Возвращает !InRHS.IsValid()
```

<a id="sym-1233056"></a>

## operator ==

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 206 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TStrongObjectPtr & InLHS,const TStrongObjectPtr<RHSObjectType,RHSReferencerNameProvider> & InRHS)
```

AST · строки 206–209

```
208 Возвращает InLHS.Get() == InRHS.Get()
```

<a id="sym-1233057"></a>

## operator ==

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 216 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TStrongObjectPtr<LHSObjectType,LHSReferencerNameProvider> & InLHS,const TStrongObjectPtr & InRHS)
```

AST · строки 216–219

```
218 Возвращает InLHS.Get() == InRHS.Get()
```

<a id="sym-1233058"></a>

## operator !=

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 222 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TStrongObjectPtr & InLHS,const TStrongObjectPtr & InRHS)
```

AST · строки 222–225

```
224 Возвращает InLHS.Get() != InRHS.Get()
```

<a id="sym-1233059"></a>

## operator !=

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 227 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TStrongObjectPtr & InLHS,TYPE_OF_NULLPTR)
```

Возвращает результат InLHS.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает InLHS.IsValid()
```

<a id="sym-1233060"></a>

## operator !=

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 232 · function

```
UE_FORCEINLINE_HINT bool operator !=(TYPE_OF_NULLPTR,const TStrongObjectPtr & InRHS)
```

Возвращает результат InRHS.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает InRHS.IsValid()
```

<a id="sym-1233061"></a>

## operator !=

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 242 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TStrongObjectPtr & InLHS,const TStrongObjectPtr<RHSObjectType,RHSReferencerNameProvider> & InRHS)
```

AST · строки 242–245

```
244 Возвращает InLHS.Get() != InRHS.Get()
```

<a id="sym-1233062"></a>

## operator !=

Source/Runtime/Core/Public/UObject/StrongObjectPtrTemplates.h, строка 252 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TStrongObjectPtr<LHSObjectType,LHSReferencerNameProvider> & InLHS,const TStrongObjectPtr & InRHS)
```

AST · строки 252–255

```
254 Возвращает InLHS.Get() != InRHS.Get()
```

<a id="sym-1233063"></a>

## FUE5MainStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/UE5MainStreamObjectVersion.h, строка 24 · prototype

```
TMap<FGuid,FGuid> FUE5MainStreamObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203709)

<a id="sym-1233064"></a>

## FUE5MainStreamObjectVersion::FUE5MainStreamObjectVersion

Source/Runtime/Core/Public/UObject/UE5MainStreamObjectVersion.h, строка 26 · prototype

```
FUE5MainStreamObjectVersion::FUE5MainStreamObjectVersion()
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233065"></a>

## FUE5ReleaseStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/UE5ReleaseStreamObjectVersion.h, строка 24 · prototype

```
TMap<FGuid,FGuid> FUE5ReleaseStreamObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203711)

<a id="sym-1233066"></a>

## FUE5ReleaseStreamObjectVersion::FUE5ReleaseStreamObjectVersion

Source/Runtime/Core/Public/UObject/UE5ReleaseStreamObjectVersion.h, строка 26 · prototype

```
FUE5ReleaseStreamObjectVersion::FUE5ReleaseStreamObjectVersion()
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233067"></a>

## FUE5SpecialProjectStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Public/UObject/UE5SpecialProjectStreamObjectVersion.h, строка 23 · prototype

```
TMap<FGuid,FGuid> FUE5SpecialProjectStreamObjectVersion::GetSystemGuids()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203712)

<a id="sym-1233068"></a>

## FUE5SpecialProjectStreamObjectVersion::FUE5SpecialProjectStreamObjectVersion

Source/Runtime/Core/Public/UObject/UE5SpecialProjectStreamObjectVersion.h, строка 25 · prototype

```
FUE5SpecialProjectStreamObjectVersion::FUE5SpecialProjectStreamObjectVersion()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233069"></a>

## LexToString

Source/Runtime/Core/Public/UObject/UnrealNames.h, строка 28 · prototype

```
const TCHAR * LexToString(EName Ename)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203721)

<a id="sym-1233070"></a>

## ShouldReplicateAsInteger

Source/Runtime/Core/Public/UObject/UnrealNames.h, строка 40 · prototype

```
bool ShouldReplicateAsInteger(EName Ename,const class FName & Name)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204167)

<a id="sym-1233071"></a>

## FVRObjectVersion::FVRObjectVersion

Source/Runtime/Core/Public/UObject/VRObjectVersion.h, строка 33 · function

```
FVRObjectVersion::FVRObjectVersion()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1233072"></a>

## FVirtualProductionObjectVersion::FVirtualProductionObjectVersion

Source/Runtime/Core/Public/UObject/VirtualProductionObjectVersion.h, строка 26 · prototype

```
FVirtualProductionObjectVersion::FVirtualProductionObjectVersion()
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233073"></a>

## TWeakObjectPtr::TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 41 · prototype

```
TWeakObjectPtr::TWeakObjectPtr()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233074"></a>

## TWeakObjectPtr::TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 42 · prototype

```
TWeakObjectPtr::TWeakObjectPtr(const TWeakObjectPtr &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233075"></a>

## TWeakObjectPtr::operator =

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 43 · prototype

```
TWeakObjectPtr & TWeakObjectPtr::operator =(const TWeakObjectPtr &)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1233076"></a>

## TWeakObjectPtr::~TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 44 · prototype

```
TWeakObjectPtr::~TWeakObjectPtr()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233077"></a>

## TWeakObjectPtr::TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 49 · function

```
TWeakObjectPtr::TWeakObjectPtr(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 49–52

```
51 Пустое тело функции.
```

<a id="sym-1233078"></a>

## TWeakObjectPtr::TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 62 · function

```
TWeakObjectPtr::TWeakObjectPtr(U Object)
```

Границы Ctags · строки 62–68

```
67 Операция — static_assert(std::is_convertible_v<T*, const volatile UObject*>, "TWeakObjectPtr can only be constructed with UObject types");
```

<a id="sym-1233079"></a>

## TWeakObjectPtr::TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 78 · function

```
TWeakObjectPtr::TWeakObjectPtr(const TWeakObjectPtr<OtherT,TWeakObjectPtrBase> & Other)
```

Границы Ctags · строки 78–81

```
80 Пустое тело функции.
```

<a id="sym-1233080"></a>

## TWeakObjectPtr::TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 84 · function

```
TWeakObjectPtr::TWeakObjectPtr(const FRemoteObjectId & RemoteId)
```

AST · строки 84–87

```
85 Инициализирует — : WeakPtr(RemoteId)
86 Пустое тело функции.
```

<a id="sym-1233081"></a>

## TWeakObjectPtr::Reset

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 93 · function

```
void TWeakObjectPtr::Reset()
```

Передаёт управление WeakPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает WeakPtr.Reset()
```

<a id="sym-1233082"></a>

## TWeakObjectPtr::operator =

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 106 · function

```
TWeakObjectPtr & TWeakObjectPtr::operator =(U * Object)
```

Границы Ctags · строки 106–111

```
108 Объявляет — T* TempObject = Object;
109 Записывает в WeakPtr значение TempObject
110 Возвращает *this
```

<a id="sym-1233083"></a>

## TWeakObjectPtr::operator =

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 121 · function

```
TWeakObjectPtr & TWeakObjectPtr::operator =(const TWeakObjectPtr<OtherT,TWeakObjectPtrBase> & Other)
```

Границы Ctags · строки 121–126

```
123 Записывает в WeakPtr значение Other.WeakPtr
125 Возвращает *this
```

<a id="sym-1233084"></a>

## TWeakObjectPtr::Get

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 133 · function

```
T * TWeakObjectPtr::Get(bool bEvenIfPendingKill) const
```

AST · строки 133–136

```
135 Возвращает (T*)WeakPtr.Get(bEvenIfPendingKill)
```

<a id="sym-1233085"></a>

## TWeakObjectPtr::Get

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 141 · function

```
T * TWeakObjectPtr::Get() const
```

AST · строки 141–144

```
143 Возвращает (T*)WeakPtr.Get()
```

<a id="sym-1233086"></a>

## TWeakObjectPtr::Pin

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 151 · function

```
TStrongObjectPtr<T> TWeakObjectPtr::Pin(bool bEvenIfPendingKill) const
```

AST · строки 151–156

```
153 Объявляет — TStrongObjectPtr<T> StrongPtr;
154 Вызывает StrongPtr.Attach((T*)WeakPtr.Pin(bEvenIfPendingKill).Detach())
155 Возвращает StrongPtr
```

<a id="sym-1233087"></a>

## TWeakObjectPtr::Pin

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 161 · function

```
TStrongObjectPtr<T> TWeakObjectPtr::Pin() const
```

AST · строки 161–166

```
163 Объявляет — TStrongObjectPtr<T> StrongPtr;
164 Вызывает StrongPtr.Attach((T*)WeakPtr.Pin().Detach())
165 Возвращает StrongPtr
```

<a id="sym-1233088"></a>

## TWeakObjectPtr::TryPin

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 174 · function

```
TStrongObjectPtr<T> TWeakObjectPtr::TryPin(bool & bOutPinValid,bool bEvenIfPendingKill) const
```

AST · строки 174–179

```
176 Объявляет — TStrongObjectPtr<T> StrongPtr;
177 Вызывает StrongPtr.Attach((T*)WeakPtr.TryPin(bOutPinValid, bEvenIfPendingKill).Detach())
178 Возвращает StrongPtr
```

<a id="sym-1233089"></a>

## TWeakObjectPtr::TryPin

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 184 · function

```
TStrongObjectPtr<T> TWeakObjectPtr::TryPin(bool & bOutPinValid) const
```

Возвращает результат TryPin с аргументами bOutPinValid, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает TryPin(bOutPinValid, false)
```

<a id="sym-1233090"></a>

## TWeakObjectPtr::GetEvenIfUnreachable

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 190 · function

```
T * TWeakObjectPtr::GetEvenIfUnreachable() const
```

AST · строки 190–193

```
192 Возвращает (T*)WeakPtr.GetEvenIfUnreachable()
```

<a id="sym-1233091"></a>

## TWeakObjectPtr::operator *

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 198 · function

```
T & TWeakObjectPtr::operator *() const
```

Границы Ctags · строки 198–201

```
200 Возвращает *Get()
```

<a id="sym-1233092"></a>

## TWeakObjectPtr::operator ->

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 206 · function

```
T * TWeakObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Get()
```

<a id="sym-1233093"></a>

## TWeakObjectPtr::operator bool

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 212 · prototype

```
TWeakObjectPtr::operator bool() const
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233094"></a>

## TWeakObjectPtr::operator TWeakObjectPtrBase

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 217 · function

```
TWeakObjectPtr::operator TWeakObjectPtrBase() const
```

Границы Ctags · строки 217–220

```
219 Возвращает WeakPtr
```

<a id="sym-1233095"></a>

## TWeakObjectPtr::IsValid

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 233 · function

```
bool TWeakObjectPtr::IsValid(bool bEvenIfPendingKill,bool bThreadsafeTest=false) const
```

Возвращает результат WeakPtr.IsValid с аргументами bEvenIfPendingKill, bThreadsafeTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает WeakPtr.IsValid(bEvenIfPendingKill, bThreadsafeTest)
```

<a id="sym-1233096"></a>

## TWeakObjectPtr::IsValid

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 245 · function

```
bool TWeakObjectPtr::IsValid() const
```

Возвращает результат WeakPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает WeakPtr.IsValid()
```

<a id="sym-1233097"></a>

## TWeakObjectPtr::IsStale

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 256 · function

```
bool TWeakObjectPtr::IsStale(bool bIncludingIfPendingKill=true,bool bThreadsafeTest=false) const
```

Возвращает результат WeakPtr.IsStale с аргументами bIncludingIfPendingKill, bThreadsafeTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает WeakPtr.IsStale(bIncludingIfPendingKill, bThreadsafeTest)
```

<a id="sym-1233098"></a>

## TWeakObjectPtr::IsExplicitlyNull

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 265 · function

```
bool TWeakObjectPtr::IsExplicitlyNull() const
```

Возвращает результат WeakPtr.IsExplicitlyNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает WeakPtr.IsExplicitlyNull()
```

<a id="sym-1233099"></a>

## TWeakObjectPtr::HasSameIndexAndSerialNumber

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 274 · function

```
bool TWeakObjectPtr::HasSameIndexAndSerialNumber(const TWeakObjectPtr & Other) const
```

Возвращает результат WeakPtr.HasSameIndexAndSerialNumber с аргументами Other.WeakPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает WeakPtr.HasSameIndexAndSerialNumber(Other.WeakPtr)
```

<a id="sym-1233100"></a>

## TWeakObjectPtr::HasSameIndexAndSerialNumber

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 287 · function

```
bool TWeakObjectPtr::HasSameIndexAndSerialNumber(const TWeakObjectPtr<OtherT,TWeakObjectPtrBase> & Other) const
```

Возвращает результат WeakPtr.HasSameIndexAndSerialNumber с аргументами Other.WeakPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает WeakPtr.HasSameIndexAndSerialNumber(Other.WeakPtr)
```

<a id="sym-1233101"></a>

## TWeakObjectPtr::HasSameObject

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 293 · function

```
bool TWeakObjectPtr::HasSameObject(const UObject * Other) const
```

Возвращает результат WeakPtr.HasSameObject с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает WeakPtr.HasSameObject(Other)
```

<a id="sym-1233102"></a>

## TWeakObjectPtr::GetRemoteId

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 298 · function

```
auto TWeakObjectPtr::GetRemoteId() const
```

Возвращает результат WeakPtr.GetRemoteId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает WeakPtr.GetRemoteId()
```

<a id="sym-1233103"></a>

## TWeakObjectPtr::IsRemote

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 305 · function

```
bool TWeakObjectPtr::IsRemote() const
```

AST · строки 305–308

```
307 Возвращает WeakPtr.GetResidence() == EResidence::Remote
```

<a id="sym-1233104"></a>

## TWeakObjectPtr::GetResidence

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 310 · function

```
EResidence TWeakObjectPtr::GetResidence() const
```

Возвращает результат WeakPtr.GetResidence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает WeakPtr.GetResidence()
```

<a id="sym-1233105"></a>

## TWeakObjectPtr::Serialize

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 318 · function

```
void TWeakObjectPtr::Serialize(FArchive & Ar)
```

AST · строки 318–321

```
320 Операция — Ar << WeakPtr
```

<a id="sym-1233106"></a>

## TWeakObjectPtr::GetWeakPtrTypeHash

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 324 · function

```
uint32 TWeakObjectPtr::GetWeakPtrTypeHash() const
```

Возвращает результат WeakPtr.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает WeakPtr.GetTypeHash()
```

<a id="sym-1233107"></a>

## TWeakObjectPtr::UEOpEquals

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 335 · function

```
FORCENOINLINE bool TWeakObjectPtr::UEOpEquals(const TWeakObjectPtr<RhsT,TWeakObjectPtrBase> & Rhs) const
```

Результат определяет оператор == для левого операнда WeakPtr и правого операнда Rhs.WeakPtr.

AST · строки 335–338

```
337 Возвращает WeakPtr == Rhs.WeakPtr
```

<a id="sym-1233108"></a>

## TWeakObjectPtr::UEOpEquals

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 341 · function

```
FORCENOINLINE bool TWeakObjectPtr::UEOpEquals(const RhsT * Rhs) const
```

AST · строки 341–345

```
344 Возвращает WeakPtr == TWeakObjectPtrBase(Rhs)
```

<a id="sym-1233109"></a>

## TWeakObjectPtr::UEOpEquals

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 347 · function

```
FORCENOINLINE bool TWeakObjectPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

AST · строки 347–350

```
349 Возвращает !IsValid()
```

<a id="sym-1233110"></a>

## TWeakObjectPtr::operator !=

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 358 · function

```
bool TWeakObjectPtr::operator !=(const TWeakObjectPtr<RhsT,TWeakObjectPtrBase> & Rhs) const
```

AST · строки 358–361

```
360 Возвращает !(*this == Rhs)
```

<a id="sym-1233111"></a>

## TWeakObjectPtr::operator !=

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 364 · function

```
bool TWeakObjectPtr::operator !=(const RhsT * Rhs) const
```

AST · строки 364–367

```
366 Возвращает !(*this == Rhs)
```

<a id="sym-1233112"></a>

## TWeakObjectPtr::operator !=

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 369 · function

```
bool TWeakObjectPtr::operator !=(TYPE_OF_NULLPTR) const
```

AST · строки 369–372

```
371 Возвращает !(*this == nullptr)
```

<a id="sym-1233113"></a>

## TWeakObjectPtr::Internal_GetObjectItem

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 376 · function

```
FUObjectItem * TWeakObjectPtr::Internal_GetObjectItem() const
```

Возвращает результат WeakPtr.Internal_GetObjectItem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает WeakPtr.Internal_GetObjectItem()
```

<a id="sym-1233114"></a>

## TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 385 · prototype

```
TWeakObjectPtr(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233115"></a>

## TWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 388 · prototype

```
TWeakObjectPtr(const TWeakObjectPtr<T> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233116"></a>

## MakeWeakObjectPtr

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 392 · function

```
TWeakObjectPtr<T> MakeWeakObjectPtr(T * Ptr)
```

AST · строки 392–395

```
394 Возвращает TWeakObjectPtr<T>(Ptr)
```

<a id="sym-1233117"></a>

## TWeakObjectPtrSetKeyFuncs::Matches

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 406 · function

```
bool TWeakObjectPtrSetKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат A.HasSameIndexAndSerialNumber с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает A.HasSameIndexAndSerialNumber(B)
```

<a id="sym-1233118"></a>

## TWeakObjectPtrSetKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 411 · function

```
uint32 TWeakObjectPtrSetKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает GetTypeHash(Key)
```

<a id="sym-1233119"></a>

## TWeakObjectPtrMapKeyFuncs::Matches

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 425 · function

```
bool TWeakObjectPtrMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат A.HasSameIndexAndSerialNumber с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает A.HasSameIndexAndSerialNumber(B)
```

<a id="sym-1233120"></a>

## TWeakObjectPtrMapKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 430 · function

```
uint32 TWeakObjectPtrMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает GetTypeHash(Key)
```

<a id="sym-1233121"></a>

## CopyFromWeakArray

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 444 · function

```
void CopyFromWeakArray(DestArrayType & Dest,const SourceArrayType & Src)
```

AST · строки 444–455

```
446 Объявляет — const int32 Count = Src.Num();
447 Вызывает Dest.Empty(Count)
448 Цикл — for (int32 Index = 0; Index < Count; Index++)
450   Если (auto Value = Src[Index].Get())
452     Вызывает Dest.Add(Value)
```

<a id="sym-1233122"></a>

## CopyToWeakArray

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 459 · function

```
void CopyToWeakArray(DestArrayType & Dest,const SourceArrayType & Src)
```

AST · строки 459–470

```
461 Объявляет — const int32 Count = Src.Num();
462 Вызывает Dest.Empty(Count)
463 Цикл — for (int32 Index = 0; Index < Count; Index++)
465   Если (auto* Value = Src[Index])
467     Вызывает Dest.Add(Value)
```

<a id="sym-1233123"></a>

## GetTypeHash

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 474 · function

```
uint32 GetTypeHash(const TWeakObjectPtr<T> & WeakObjectPtr)
```

Возвращает результат WeakObjectPtr.GetWeakPtrTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает WeakObjectPtr.GetWeakPtrTypeHash()
```

<a id="sym-1233124"></a>

## operator <<

Source/Runtime/Core/Public/UObject/WeakObjectPtrTemplates.h, строка 484 · function

```
FArchive & operator <<(FArchive & Ar,TWeakObjectPtr<T,TWeakObjectPtrBase> & WeakObjectPtr)
```

Границы Ctags · строки 484–488

```
486 Вызывает WeakObjectPtr.Serialize(Ar)
487 Возвращает Ar
```

<a id="sym-1233125"></a>

## FUnixErrorOutputDevice::FUnixErrorOutputDevice

Source/Runtime/Core/Public/Unix/UnixErrorOutputDevice.h, строка 15 · prototype

```
FUnixErrorOutputDevice::FUnixErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204177)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1233126"></a>

## FUnixErrorOutputDevice::Serialize

Source/Runtime/Core/Public/Unix/UnixErrorOutputDevice.h, строка 23 · prototype

```
void FUnixErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204178)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1233127"></a>

## FUnixErrorOutputDevice::HandleError

Source/Runtime/Core/Public/Unix/UnixErrorOutputDevice.h, строка 29 · prototype

```
void FUnixErrorOutputDevice::HandleError()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204179)

Комментарий исходника

```
Error handling function that is being called from within the system wide global
error handler, e.g. using structured exception handling on the PC.
```

<a id="sym-1233128"></a>

## FUnixErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/Core/Public/Unix/UnixErrorOutputDevice.h, строка 39 · prototype

```
void FUnixErrorOutputDevice::HandleErrorRestoreUI()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204180)

Комментарий исходника

```
Callback to allow FUnixApplicationErrorOutputDevice to restore the UI.
```

<a id="sym-1233129"></a>

## FUnixCrashContext::FUnixCrashContext

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 64 · function

```
FUnixCrashContext::FUnixCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 64–74

```
65 Инициализирует — : FGenericCrashContext(InType, InErrorMessage) , Signal(0) , Info(nullptr) , Context(nullptr) , bCapturedBacktrace(false) , BacktraceSymbols(nullptr)
72 Записывает в SignalDescription[ 0 ] значение 0
73 Записывает в MinidumpCallstackInfo[ 0 ] значение 0
```

<a id="sym-1233130"></a>

## FUnixCrashContext::~FUnixCrashContext

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 76 · prototype

```
FUnixCrashContext::~FUnixCrashContext()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204240)

<a id="sym-1233131"></a>

## FUnixCrashContext::InitFromSignal

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 85 · prototype

```
void FUnixCrashContext::InitFromSignal(int32 InSignal,siginfo_t * InInfo,void * InContext)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204241)

Комментарий исходника

```
Inits the crash context from data provided by a signal handler.

@param InSignal number (SIGSEGV, etc)
@param InInfo additional info (e.g. address we tried to read, etc)
@param InContext thread context
```

<a id="sym-1233132"></a>

## FUnixCrashContext::InitFromDiagnostics

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 92 · prototype

```
void FUnixCrashContext::InitFromDiagnostics(const void * InAddress=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204242)

Комментарий исходника

```
Inits the crash context from some diagnostic handler (ensure, stall, etc...)

@param InAddress address where the event happened, for optional callstack trimming
```

<a id="sym-1233133"></a>

## FUnixCrashContext::CaptureStackTrace

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 98 · prototype

```
void FUnixCrashContext::CaptureStackTrace(void * ErrorProgramCounter)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204249)

Комментарий исходника

```
Populates crash context stack trace and a few related fields for the calling thread
```

<a id="sym-1233134"></a>

## FUnixCrashContext::CaptureThreadStackTrace

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 105 · prototype

```
void FUnixCrashContext::CaptureThreadStackTrace(uint32_t ThreadId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204250)

Комментарий исходника

```
Populates crash context stack trace and a few related fields for another thread

@param ThreadId The thread to capture the stack trace from
```

<a id="sym-1233135"></a>

## FUnixCrashContext::GenerateCrashInfoAndLaunchReporter

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 112 · prototype

```
void FUnixCrashContext::GenerateCrashInfoAndLaunchReporter() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204262)

Комментарий исходника

```
Generates a new crash report containing information needed for the crash reporter and launches it; may not return.

@return If the crash type is not continuable, the function will not return
```

<a id="sym-1233136"></a>

## FUnixCrashContext::SetType

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 117 · function

```
void FUnixCrashContext::SetType(ECrashContextType InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в Type значение InType
```

<a id="sym-1233137"></a>

## FUnixCrashContext::SetFirstCrashHandlerFrame

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 122 · prototype

```
void FUnixCrashContext::SetFirstCrashHandlerFrame(uint64 * ProgramCounter)
```

Комментарий исходника

```
Sets the FirstCrashHandlerFrame only if it has not been set before
```

<a id="sym-1233138"></a>

## FUnixCrashContext::GetPortableCallStack

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 124 · prototype

```
void FUnixCrashContext::GetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames,TArray<FCrashStackFrame> & OutCallStack) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204255)

<a id="sym-1233139"></a>

## FUnixCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 126 · prototype

```
void FUnixCrashContext::AddPlatformSpecificProperties() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204261)

<a id="sym-1233140"></a>

## FUnixCrashContext::CaptureAllThreadContexts

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 132 · prototype

```
void FUnixCrashContext::CaptureAllThreadContexts()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204252)

Комментарий исходника

```
Captures callstacks from all threads for inclusion in crash reports.
Must be called after CaptureStackTrace() so the crashing thread's stack is available.
```

<a id="sym-1233141"></a>

## FUnixCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 135 · prototype

```
bool FUnixCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204254)

<a id="sym-1233142"></a>

## FUnixCrashContext::GenerateReport

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 142 · prototype

```
void FUnixCrashContext::GenerateReport(const FString & DiagnosticsPath) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204248)

Комментарий исходника

```
Dumps all the data from crash context to the "minidump" report.

@param DiagnosticsPath Path to put the file to
```

<a id="sym-1233143"></a>

## UnixCrashReporterTracker::PreInit

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 156 · prototype

```
void UnixCrashReporterTracker::PreInit()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204257)

Комментарий исходника

```
Initialize persistent data and tickers
```

<a id="sym-1233144"></a>

## UnixCrashReporterTracker::RemoveValidCrashReportTickerForChildProcess

Source/Runtime/Core/Public/Unix/UnixPlatformCrashContext.h, строка 163 · prototype

```
void UnixCrashReporterTracker::RemoveValidCrashReportTickerForChildProcess()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204259)

Комментарий исходника

```
Only call this function from a forked child process. The child process cannot be responsible for a sibling process.

This removes a valid Crash Reporter tracker from the calling process.
```

<a id="sym-1233145"></a>

## FUnixPlatformFile::NormalizeFilename

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 23 · prototype

```
FString FUnixPlatformFile::NormalizeFilename(const TCHAR * Filename,bool bIsForWriting)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204323)

<a id="sym-1233146"></a>

## FUnixPlatformFile::NormalizeDirectory

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 24 · prototype

```
FString FUnixPlatformFile::NormalizeDirectory(const TCHAR * Directory,bool bIsForWriting)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204324)

<a id="sym-1233147"></a>

## FUnixPlatformFile::FileExists

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 30 · prototype

```
AUTORTFM_OPEN bool FUnixPlatformFile::FileExists(const TCHAR * Filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233148"></a>

## FUnixPlatformFile::FileSize

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 31 · prototype

```
int64 FUnixPlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204326)

<a id="sym-1233149"></a>

## FUnixPlatformFile::DeleteFile

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 32 · prototype

```
bool FUnixPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204327)

<a id="sym-1233150"></a>

## FUnixPlatformFile::IsReadOnly

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 33 · prototype

```
bool FUnixPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204328)

<a id="sym-1233151"></a>

## FUnixPlatformFile::MoveFile

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 34 · prototype

```
bool FUnixPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204329)

<a id="sym-1233152"></a>

## FUnixPlatformFile::SetReadOnly

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 35 · prototype

```
bool FUnixPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204330)

<a id="sym-1233153"></a>

## FUnixPlatformFile::GetTimeStamp

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 38 · prototype

```
FDateTime FUnixPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204331)

<a id="sym-1233154"></a>

## FUnixPlatformFile::SetTimeStamp

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 40 · prototype

```
void FUnixPlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204332)

<a id="sym-1233155"></a>

## FUnixPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 42 · prototype

```
FDateTime FUnixPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204333)

<a id="sym-1233156"></a>

## FUnixPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 43 · prototype

```
FString FUnixPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204334)

<a id="sym-1233157"></a>

## FUnixPlatformFile::IsSymlink

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 45 · prototype

```
ESymlinkResult FUnixPlatformFile::IsSymlink(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204335)

<a id="sym-1233158"></a>

## FUnixPlatformFile::OpenRead

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 47 · prototype

```
IFileHandle * FUnixPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204336)

<a id="sym-1233159"></a>

## FUnixPlatformFile::OpenWrite

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 48 · prototype

```
IFileHandle * FUnixPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204337)

<a id="sym-1233160"></a>

## FUnixPlatformFile::OpenMappedEx

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 49 · prototype

```
FOpenMappedResult FUnixPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204338)

<a id="sym-1233161"></a>

## FUnixPlatformFile::OpenMappedEx2

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 50 · prototype

```
FOpenMappedResult FUnixPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204339)

<a id="sym-1233162"></a>

## FUnixPlatformFile::DirectoryExists

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 52 · prototype

```
bool FUnixPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204340)

<a id="sym-1233163"></a>

## FUnixPlatformFile::CreateDirectory

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 53 · prototype

```
bool FUnixPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204341)

<a id="sym-1233164"></a>

## FUnixPlatformFile::DeleteDirectory

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 54 · prototype

```
bool FUnixPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204342)

<a id="sym-1233165"></a>

## FUnixPlatformFile::GetStatData

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 56 · prototype

```
FFileStatData FUnixPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204343)

<a id="sym-1233166"></a>

## FUnixPlatformFile::CreateDirectoriesFromPath

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 58 · prototype

```
bool FUnixPlatformFile::CreateDirectoriesFromPath(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204350)

<a id="sym-1233167"></a>

## FUnixPlatformFile::IterateDirectory

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 60 · prototype

```
bool FUnixPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204344)

<a id="sym-1233168"></a>

## FUnixPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 61 · prototype

```
bool FUnixPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204346)

<a id="sym-1233169"></a>

## FUnixPlatformFile::CopyFile

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 63 · prototype

```
bool FUnixPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204349)

<a id="sym-1233170"></a>

## FUnixPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Public/Unix/UnixPlatformFile.h, строка 66 · prototype

```
bool FUnixPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (struct dirent *)> & Visitor)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204348)

<a id="sym-1233171"></a>

## FUnixPlatformGuid::CreateGuid

Source/Runtime/Core/Public/Unix/UnixPlatformGuid.h, строка 18 · prototype

```
AUTORTFM_OPEN FGuid FUnixPlatformGuid::CreateGuid()
```

Комментарий исходника

```
Create a GUID (UUID). The UUID will be generated by one of the standard algorithms in RFC 9562.
Historically this function used the random-data-only algorithm (UUID v4) until Unreal Engine 5.8, where it switched to time-and-random-data
(UUID v7).

@return New GUID, or Invalid() (Nil UUID—all zeroes) on error.
```

<a id="sym-1233172"></a>

## FUnixPlatformGuid::CreateGuidFromTimeAndRandom

Source/Runtime/Core/Public/Unix/UnixPlatformGuid.h, строка 25 · prototype

```
AUTORTFM_OPEN FGuid FUnixPlatformGuid::CreateGuidFromTimeAndRandom()
```

Комментарий исходника

```
Create a GUID (UUID) using the time-and-random-data method (UUID version 7).

@return New GUID, or Invalid() (Nil UUID—all zeroes) on error.
```

<a id="sym-1233173"></a>

## FUnixPlatformGuid::CreateGuidFromRandomOnly

Source/Runtime/Core/Public/Unix/UnixPlatformGuid.h, строка 32 · prototype

```
AUTORTFM_OPEN FGuid FUnixPlatformGuid::CreateGuidFromRandomOnly()
```

Комментарий исходника

```
Create a GUID (UUID) using the random data only method (UUID version 4).

@return New GUID, or Invalid() (Nil UUID—all zeroes) on error.
```

<a id="sym-1233174"></a>

## FLinuxPlatformMath::IsNaN

Source/Runtime/Core/Public/Unix/UnixPlatformMath.h, строка 21 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformMath::IsNaN(float A)
```

AST · строки 21–21

```
21 Возвращает isnan(A) != 0
```

<a id="sym-1233175"></a>

## FLinuxPlatformMath::IsNaN

Source/Runtime/Core/Public/Unix/UnixPlatformMath.h, строка 22 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformMath::IsNaN(double A)
```

AST · строки 22–22

```
22 Возвращает isnan(A) != 0
```

<a id="sym-1233176"></a>

## FLinuxPlatformMath::IsFinite

Source/Runtime/Core/Public/Unix/UnixPlatformMath.h, строка 23 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformMath::IsFinite(float A)
```

Возвращает результат isfinite с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает isfinite(A)
```

<a id="sym-1233177"></a>

## FLinuxPlatformMath::IsFinite

Source/Runtime/Core/Public/Unix/UnixPlatformMath.h, строка 24 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformMath::IsFinite(double A)
```

Возвращает результат isfinite с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает isfinite(A)
```

<a id="sym-1233178"></a>

## FUnixPlatformMemory::FUnixSharedMemoryRegion::GetFileDescriptor

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 65 · function

```
int FUnixPlatformMemory::FUnixSharedMemoryRegion::GetFileDescriptor() const
```

AST · строки 65–65

```
65 Возвращает Fd
```

<a id="sym-1233179"></a>

## FUnixPlatformMemory::FUnixSharedMemoryRegion::NeedsToUnlinkRegion

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 68 · function

```
bool FUnixPlatformMemory::FUnixSharedMemoryRegion::NeedsToUnlinkRegion() const
```

AST · строки 68–68

```
68 Возвращает bCreatedThisRegion
```

<a id="sym-1233180"></a>

## FUnixPlatformMemory::FUnixSharedMemoryRegion::FUnixSharedMemoryRegion

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 70 · function

```
FUnixPlatformMemory::FUnixSharedMemoryRegion::FUnixSharedMemoryRegion(const FString & InName,uint32 InAccessMode,void * InAddress,SIZE_T InSize,int InFd,bool bInCreatedThisRegion)
```

AST · строки 70–74

```
71 Инициализирует — : FSharedMemoryRegion(InName, InAccessMode, InAddress, InSize) , Fd(InFd) , bCreatedThisRegion(bInCreatedThisRegion)
74 Пустое тело функции.
```

<a id="sym-1233181"></a>

## FUnixPlatformMemory::Init

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 86 · prototype

```
void FUnixPlatformMemory::Init()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204376)

Комментарий исходника

```
~ Begin FGenericPlatformMemory Interface
```

<a id="sym-1233182"></a>

## FUnixPlatformMemory::BaseAllocator

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 87 · prototype

```
class:FMalloc * FUnixPlatformMemory::BaseAllocator()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204378)

<a id="sym-1233183"></a>

## FUnixPlatformMemory::GetStats

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 88 · prototype

```
FPlatformMemoryStats FUnixPlatformMemory::GetStats()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204394)

<a id="sym-1233184"></a>

## FUnixPlatformMemory::GetExtendedStats

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 89 · prototype

```
FExtendedPlatformMemoryStats FUnixPlatformMemory::GetExtendedStats()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204401)

<a id="sym-1233185"></a>

## FUnixPlatformMemory::GetConstants

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 90 · prototype

```
const FPlatformMemoryConstants & FUnixPlatformMemory::GetConstants()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204402)

<a id="sym-1233186"></a>

## FUnixPlatformMemory::PageProtect

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 91 · prototype

```
bool FUnixPlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204379)

<a id="sym-1233187"></a>

## FUnixPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 92 · prototype

```
void * FUnixPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204381)

<a id="sym-1233188"></a>

## FUnixPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 93 · prototype

```
void FUnixPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204382)

<a id="sym-1233189"></a>

## FUnixPlatformMemory::GetForkedPageAllocationInfo

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 95 · prototype

```
bool FUnixPlatformMemory::GetForkedPageAllocationInfo(TArray<FForkedPageAllocation> & OutPageAllocationInfos)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204400)

<a id="sym-1233190"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 101 · function

```
FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1233191"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 105 · function

```
FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(void * InPtr,uint32 InVMSizeDivVirtualSizeAlignment)
```

AST · строки 105–108

```
106 Инициализирует — : FBasicVirtualMemoryBlock(InPtr, InVMSizeDivVirtualSizeAlignment)
107 Пустое тело функции.
```

<a id="sym-1233192"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 109 · prototype

```
FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233193"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::operator =

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 110 · prototype

```
FPlatformVirtualMemoryBlock & FUnixPlatformMemory::FPlatformVirtualMemoryBlock::operator =(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1233194"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 112 · prototype

```
void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204387)

<a id="sym-1233195"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 113 · prototype

```
void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204388)

<a id="sym-1233196"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 114 · prototype

```
void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204386)

<a id="sym-1233197"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 116 · function

```
UE_FORCEINLINE_HINT void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 116–119

```
118 Вызывает Commit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1233198"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 121 · function

```
UE_FORCEINLINE_HINT void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 121–124

```
123 Вызывает Decommit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1233199"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 126 · function

```
UE_FORCEINLINE_HINT void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Commit()
```

AST · строки 126–129

```
128 Вызывает Commit(0, GetActualSize())
```

<a id="sym-1233200"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 131 · function

```
UE_FORCEINLINE_HINT void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Decommit()
```

AST · строки 131–134

```
133 Вызывает Decommit(0, GetActualSize())
```

<a id="sym-1233201"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 136 · function

```
UE_FORCEINLINE_HINT size_t FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize() const
```

AST · строки 136–139

```
138 Возвращает VMSizeDivVirtualSizeAlignment * GetVirtualSizeAlignment()
```

<a id="sym-1233202"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 141 · prototype

```
FPlatformVirtualMemoryBlock FUnixPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t Size,size_t InAlignment=FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment ())
```

[Разбор связанной реализации](symbols-1205.md#sym-1204385)

<a id="sym-1233203"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 142 · prototype

```
size_t FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204384)

<a id="sym-1233204"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 143 · prototype

```
size_t FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204383)

<a id="sym-1233205"></a>

## FUnixPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 146 · prototype

```
FSharedMemoryRegion * FUnixPlatformMemory::MapNamedSharedMemoryRegion(const FString & InName,bool bCreate,uint32 AccessMode,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204403)

<a id="sym-1233206"></a>

## FUnixPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 147 · prototype

```
bool FUnixPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204404)

<a id="sym-1233207"></a>

## FUnixPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 148 · prototype

```
bool FUnixPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204409)

<a id="sym-1233208"></a>

## FUnixPlatformMemory::OnOutOfMemory

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 149 · prototype

```
void FUnixPlatformMemory::OnOutOfMemory(uint64 Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204405)

<a id="sym-1233209"></a>

## FUnixPlatformMemory::HasForkPageProtectorEnabled

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 152 · prototype

```
bool FUnixPlatformMemory::HasForkPageProtectorEnabled()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204377)

<a id="sym-1233210"></a>

## FUnixPlatformMemory::CanOverallocateVirtualMemory

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 154 · prototype

```
bool FUnixPlatformMemory::CanOverallocateVirtualMemory()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204410)

<a id="sym-1233211"></a>

## FUnixPlatformMemory::IncSharedMemoryCOWBytes

Source/Runtime/Core/Public/Unix/UnixPlatformMemory.h, строка 156 · prototype

```
void FUnixPlatformMemory::IncSharedMemoryCOWBytes(size_t Bytes)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204411)

<a id="sym-1233212"></a>

## FUnixPlatformMisc::PlatformPreInit

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 24 · prototype

```
void FUnixPlatformMisc::PlatformPreInit()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204418)

<a id="sym-1233213"></a>

## FUnixPlatformMisc::PlatformInit

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 25 · prototype

```
void FUnixPlatformMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204419)

<a id="sym-1233214"></a>

## FUnixPlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 26 · prototype

```
void FUnixPlatformMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204421)

<a id="sym-1233215"></a>

## FUnixPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 27 · prototype

```
void FUnixPlatformMisc::SetGracefulTerminationHandler()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204267)

<a id="sym-1233216"></a>

## FUnixPlatformMisc::SetCrashHandler

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 28 · prototype

```
void FUnixPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

[Разбор связанной реализации](symbols-1205.md#sym-1204271)

<a id="sym-1233217"></a>

## FUnixPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 29 · prototype

```
int32 FUnixPlatformMisc::GetMaxPathLength()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204422)

<a id="sym-1233218"></a>

## FUnixPlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 31 · prototype

```
FString FUnixPlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204423)

<a id="sym-1233219"></a>

## FUnixPlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 32 · prototype

```
void FUnixPlatformMisc::SetEnvironmentVar(const TCHAR * VariableName,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204424)

<a id="sym-1233220"></a>

## FUnixPlatformMisc::GetMacAddress

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 33 · prototype

```
TArray<uint8> FUnixPlatformMisc::GetMacAddress()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204470)

<a id="sym-1233221"></a>

## FUnixPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 34 · prototype

```
bool FUnixPlatformMisc::IsRunningOnBattery()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204471)

<a id="sym-1233222"></a>

## FUnixPlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 37 · prototype

```
bool FUnixPlatformMisc::IsDebuggerPresent()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204466)

<a id="sym-1233223"></a>

## FUnixPlatformMisc::LowLevelOutputDebugString

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 40 · prototype

```
void FUnixPlatformMisc::LowLevelOutputDebugString(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204425)

<a id="sym-1233224"></a>

## FUnixPlatformMisc::RequestExit

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 42 · prototype

```
void FUnixPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204426)

<a id="sym-1233225"></a>

## FUnixPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 43 · prototype

```
void FUnixPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204427)

<a id="sym-1233226"></a>

## FUnixPlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 44 · prototype

```
const TCHAR * FUnixPlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204434)

<a id="sym-1233227"></a>

## FUnixPlatformMisc::GetLastError

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 45 · prototype

```
uint32 FUnixPlatformMisc::GetLastError()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204435)

<a id="sym-1233228"></a>

## FUnixPlatformMisc::NormalizePath

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 47 · prototype

```
void FUnixPlatformMisc::NormalizePath(FString & InPath)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204414)

<a id="sym-1233229"></a>

## FUnixPlatformMisc::NormalizePath

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 48 · prototype

```
void FUnixPlatformMisc::NormalizePath(FStringBuilderBase & InPath)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204415)

<a id="sym-1233230"></a>

## FUnixPlatformMisc::GetPathVarDelimiter

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 50 · function

```
const TCHAR * FUnixPlatformMisc::GetPathVarDelimiter()
```

Возвращает результат TEXT с аргументами ":". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT(":")
```

<a id="sym-1233231"></a>

## FUnixPlatformMisc::MessageBoxExt

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 55 · prototype

```
EAppReturnType::Type FUnixPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204436)

<a id="sym-1233232"></a>

## FUnixPlatformMisc::MemoryBarrier

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 57 · function

```
UE_FORCEINLINE_HINT void FUnixPlatformMisc::MemoryBarrier()
```

Передаёт управление __sync_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает __sync_synchronize()
```

<a id="sym-1233233"></a>

## FUnixPlatformMisc::NumberOfCores

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 62 · prototype

```
int32 FUnixPlatformMisc::NumberOfCores()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204437)

<a id="sym-1233234"></a>

## FUnixPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 63 · prototype

```
int32 FUnixPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204438)

<a id="sym-1233235"></a>

## FUnixPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 64 · prototype

```
FString FUnixPlatformMisc::GetOperatingSystemId()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204468)

<a id="sym-1233236"></a>

## FUnixPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 65 · prototype

```
bool FUnixPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204469)

<a id="sym-1233237"></a>

## FUnixPlatformMisc::GetPageFaultStats

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 66 · prototype

```
bool FUnixPlatformMisc::GetPageFaultStats(FPageFaultStats & OutStats,EPageFaultFlags Flags=EPageFaultFlags::All)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204662)

<a id="sym-1233238"></a>

## FUnixPlatformMisc::GetBlockingIOStats

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 67 · prototype

```
bool FUnixPlatformMisc::GetBlockingIOStats(FProcessIOStats & OutStats,EInputOutputFlags Flags=EInputOutputFlags::All)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204663)

<a id="sym-1233239"></a>

## FUnixPlatformMisc::GetContextSwitchStats

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 68 · prototype

```
bool FUnixPlatformMisc::GetContextSwitchStats(FContextSwitchStats & OutStats,EContextSwitchFlags Flags=EContextSwitchFlags::All)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204664)

<a id="sym-1233240"></a>

## FUnixPlatformMisc::GetNullRHIShaderFormat

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 75 · prototype

```
const TCHAR * FUnixPlatformMisc::GetNullRHIShaderFormat()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204439)

Комментарий исходника

```
Determines the shader format for the platform

@return	Returns the shader format to be used by that platform
```

<a id="sym-1233241"></a>

## FUnixPlatformMisc::HasCPUIDInstruction

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 77 · prototype

```
bool FUnixPlatformMisc::HasCPUIDInstruction()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204456)

<a id="sym-1233242"></a>

## FUnixPlatformMisc::GetCPUVendor

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 78 · prototype

```
FString FUnixPlatformMisc::GetCPUVendor()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204457)

<a id="sym-1233243"></a>

## FUnixPlatformMisc::GetCPUBrand

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 79 · prototype

```
FString FUnixPlatformMisc::GetCPUBrand()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204459)

<a id="sym-1233244"></a>

## FUnixPlatformMisc::GetCPUModelID

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 80 · prototype

```
uint32 FUnixPlatformMisc::GetCPUModelID()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204460)

<a id="sym-1233245"></a>

## FUnixPlatformMisc::GetCPUMicrocodeRevision

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 81 · prototype

```
uint32 FUnixPlatformMisc::GetCPUMicrocodeRevision()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204461)

<a id="sym-1233246"></a>

## FUnixPlatformMisc::GetCPUInfo

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 97 · prototype

```
uint32 FUnixPlatformMisc::GetCPUInfo()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204458)

Комментарий исходника

```
Uses cpuid instruction to get the vendor string

@return	CPU info bitfield

		Bits 0-3	Stepping ID
		Bits 4-7	Model
		Bits 8-11	Family
		Bits 12-13	Processor type (Intel) / Reserved (AMD)
		Bits 14-15	Reserved
		Bits 16-19	Extended model
		Bits 20-27	Extended family
		Bits 28-31	Reserved
```

<a id="sym-1233247"></a>

## FUnixPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 99 · prototype

```
FString FUnixPlatformMisc::GetPrimaryGPUBrand()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204465)

<a id="sym-1233248"></a>

## FUnixPlatformMisc::UngrabAllInput

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 104 · prototype

```
void FUnixPlatformMisc::UngrabAllInput()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204473)

Комментарий исходника

```
Ungrabs input (useful before breaking into debugging)
```

<a id="sym-1233249"></a>

## FUnixPlatformMisc::HasBeenStartedRemotely

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 109 · prototype

```
bool FUnixPlatformMisc::HasBeenStartedRemotely()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204467)

Комментарий исходника

```
Returns whether the program has been started remotely (e.g. over SSH)
```

<a id="sym-1233250"></a>

## FUnixPlatformMisc::StartNewPGOCollection

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 112 · prototype

```
bool FUnixPlatformMisc::StartNewPGOCollection(const FString & AbsoluteFileName)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204486)

<a id="sym-1233251"></a>

## FUnixPlatformMisc::IsPGIActive

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 113 · prototype

```
bool FUnixPlatformMisc::IsPGIActive()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204487)

<a id="sym-1233252"></a>

## FUnixPlatformMisc::StopPGOCollectionAndCloseFile

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 114 · prototype

```
bool FUnixPlatformMisc::StopPGOCollectionAndCloseFile()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204488)

<a id="sym-1233253"></a>

## FUnixPlatformMisc::HasOverriddenReturnCode

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 124 · prototype

```
bool FUnixPlatformMisc::HasOverriddenReturnCode(uint8 * OverriddenReturnCodeToUsePtr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204428)

Комментарий исходника

```
Determines if return code has been overriden and returns it.

@param OverriddenReturnCodeToUsePtr pointer to an variable that will hold an overriden return code, if any. Can be null.

@return true if the error code has been overriden, false if not
```

<a id="sym-1233254"></a>

## FUnixPlatformMisc::GetOSVersions

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 125 · prototype

```
void FUnixPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204432)

<a id="sym-1233255"></a>

## FUnixPlatformMisc::GetOSVersion

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 126 · prototype

```
FString FUnixPlatformMisc::GetOSVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233256"></a>

## FUnixPlatformMisc::GetLoginId

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 127 · prototype

```
FString FUnixPlatformMisc::GetLoginId()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204474)

<a id="sym-1233257"></a>

## FUnixPlatformMisc::CreateGuid

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 129 · prototype

```
void FUnixPlatformMisc::CreateGuid(FGuid & Result)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204472)

<a id="sym-1233258"></a>

## FUnixPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 131 · prototype

```
IPlatformChunkInstall * FUnixPlatformMisc::GetPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204475)

<a id="sym-1233259"></a>

## FUnixPlatformMisc::SetStoredValues

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 133 · prototype

```
bool FUnixPlatformMisc::SetStoredValues(const FString & InStoreId,const FString & InSectionName,const TMap<FString,FString> & InKeyValues)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204476)

<a id="sym-1233260"></a>

## FUnixPlatformMisc::NumberOfWorkerThreadsToSpawn

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 135 · prototype

```
int32 FUnixPlatformMisc::NumberOfWorkerThreadsToSpawn()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204477)

<a id="sym-1233261"></a>

## FUnixPlatformMisc::SetupSyscallFilters

Source/Runtime/Core/Public/Unix/UnixPlatformMisc.h, строка 140 · prototype

```
bool FUnixPlatformMisc::SetupSyscallFilters()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204482)

Комментарий исходника

```
Explicitly call this function to setup syscall filters based on a file passed in from the command line
-allowsyscallfilterfile=PATH_TO_FILE
```

<a id="sym-1233262"></a>

## UE::FUnixSystemWideMutex::FUnixSystemWideMutex

Source/Runtime/Core/Public/Unix/UnixPlatformMutex.h, строка 19 · prototype

```
UE::FUnixSystemWideMutex::FUnixSystemWideMutex(const FUnixSystemWideMutex &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233263"></a>

## UE::FUnixSystemWideMutex::operator =

Source/Runtime/Core/Public/Unix/UnixPlatformMutex.h, строка 20 · prototype

```
FUnixSystemWideMutex & UE::FUnixSystemWideMutex::operator =(const FUnixSystemWideMutex &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233264"></a>

## UE::FUnixSystemWideMutex::FUnixSystemWideMutex

Source/Runtime/Core/Public/Unix/UnixPlatformMutex.h, строка 23 · prototype

```
UE::FUnixSystemWideMutex::FUnixSystemWideMutex(const FString & InName,FTimespan InTimeout=FTimespan::Zero ())
```

[Разбор связанной реализации](symbols-1205.md#sym-1204489)

Комментарий исходника

```
Construct a named, system-wide mutex and attempt to get access/ownership of it.
```

<a id="sym-1233265"></a>

## UE::FUnixSystemWideMutex::~FUnixSystemWideMutex

Source/Runtime/Core/Public/Unix/UnixPlatformMutex.h, строка 26 · prototype

```
UE::FUnixSystemWideMutex::~FUnixSystemWideMutex()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204490)

Комментарий исходника

```
Destructor releases system-wide mutex if it is currently owned.
```

<a id="sym-1233266"></a>

## UE::FUnixSystemWideMutex::IsValid

Source/Runtime/Core/Public/Unix/UnixPlatformMutex.h, строка 33 · prototype

```
bool UE::FUnixSystemWideMutex::IsValid() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204491)

Комментарий исходника

```
Does the calling thread have ownership of the system-wide mutex?

@return True if obtained. WARNING: Returns true for an owned but previously abandoned locks so shared resources can be in undetermined states. You must handle shared data robustly.
```

<a id="sym-1233267"></a>

## UE::FUnixSystemWideMutex::Release

Source/Runtime/Core/Public/Unix/UnixPlatformMutex.h, строка 36 · prototype

```
void UE::FUnixSystemWideMutex::Release()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204492)

Комментарий исходника

```
Releases system-wide mutex if it is currently owned.
```

<a id="sym-1233268"></a>

## FUnixOutputDevices::GetAbsoluteLogFilename

Source/Runtime/Core/Public/Unix/UnixPlatformOutputDevices.h, строка 18 · prototype

```
FString FUnixOutputDevices::GetAbsoluteLogFilename()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204493)

<a id="sym-1233269"></a>

## FUnixOutputDevices::GetEventLog

Source/Runtime/Core/Public/Unix/UnixPlatformOutputDevices.h, строка 19 · prototype

```
FOutputDevice * FUnixOutputDevices::GetEventLog()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204494)

<a id="sym-1233270"></a>

## FUnixOutputDevices::GetError

Source/Runtime/Core/Public/Unix/UnixPlatformOutputDevices.h, строка 20 · prototype

```
FOutputDeviceError * FUnixOutputDevices::GetError()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204495)

<a id="sym-1233271"></a>

## FProcState::FProcState

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 23 · function

```
FProcState::FProcState()
```

AST · строки 23–30

```
24 Инициализирует — : ProcessId(0) , bIsRunning(false) , bHasBeenWaitedFor(false) , ReturnCode(-1) , bFireAndForget(false)
29 Пустое тело функции.
```

<a id="sym-1233272"></a>

## FProcState::FProcState

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 33 · prototype

```
FProcState::FProcState(pid_t InProcessId,bool bInFireAndForget)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204547)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1233273"></a>

## FProcState::~FProcState

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 36 · prototype

```
FProcState::~FProcState()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204548)

Комментарий исходника

```
Destructor.
```

<a id="sym-1233274"></a>

## FProcState::GetProcessId

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 39 · function

```
UE_FORCEINLINE_HINT pid_t FProcState::GetProcessId() const
```

AST · строки 39–42

```
41 Возвращает ProcessId
```

<a id="sym-1233275"></a>

## FProcState::IsRunning

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 49 · prototype

```
bool FProcState::IsRunning()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204549)

Комментарий исходника

```
Returns whether this process is running.

@return true if running
```

<a id="sym-1233276"></a>

## FProcState::GetReturnCode

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 58 · prototype

```
bool FProcState::GetReturnCode(int32 * ReturnCodePtr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204550)

Комментарий исходника

```
Returns child's return code (only valid to call if not running)

@param ReturnCode set to return code if not NULL (use the value only if method returned true)

@return return whether we have the return code (we don't if it crashed)
```

<a id="sym-1233277"></a>

## FProcState::Wait

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 64 · prototype

```
void FProcState::Wait()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204551)

Комментарий исходника

```
Waits for the process to end.
Has a side effect (stores child's return code).
```

<a id="sym-1233278"></a>

## FProcState::FProcState

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 71 · function

```
FProcState::FProcState(const FProcState & Other)
```

AST · строки 71–79

```
72 Инициализирует — : ProcessId(Other.ProcessId) , bIsRunning(Other.bIsRunning) // assume it is , bHasBeenWaitedFor(Other.bHasBeenWaitedFor) , ReturnCode(Other.ReturnCode) , bFireAndForget(Other.bFireAndForget)
78 Вызывает checkf(false, TEXT("FProcState should not be copied"))
```

<a id="sym-1233279"></a>

## FProcState::operator =

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 82 · function

```
FProcState & FProcState::operator =(const FProcState & Other)
```

Границы Ctags · строки 82–86

```
84 Вызывает checkf(false, TEXT("FProcState should not be copied"))
85 Возвращает *this
```

<a id="sym-1233280"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 123 · function

```
FProcHandle::FProcHandle()
```

AST · строки 123–126

```
124 Инициализирует — : ProcInfo(nullptr), OpenedStartTime(0), OpenedPid(-1)
125 Пустое тело функции.
```

<a id="sym-1233281"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 128 · function

```
FProcHandle::FProcHandle(FProcState * InHandle)
```

AST · строки 128–131

```
129 Инициализирует — : ProcInfo(InHandle), OpenedStartTime(0), OpenedPid(-1)
130 Пустое тело функции.
```

<a id="sym-1233282"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 133 · function

```
FProcHandle::FProcHandle(pid_t InProcPid)
```

AST · строки 133–136

```
134 Инициализирует — : ProcInfo(nullptr), OpenedStartTime(0), OpenedPid(InProcPid)
135 Пустое тело функции.
```

<a id="sym-1233283"></a>

## FProcHandle::Get

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 139 · function

```
UE_FORCEINLINE_HINT pid_t FProcHandle::Get() const
```

AST · строки 139–142

```
141 Возвращает ProcInfo ? ProcInfo->GetProcessId() : OpenedPid
```

<a id="sym-1233284"></a>

## FProcHandle::Reset

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 145 · function

```
void FProcHandle::Reset()
```

AST · строки 145–150

```
147 Записывает в ProcInfo значение nullptr
148 Записывает в OpenedStartTime значение 0
149 Записывает в OpenedPid значение -1
```

<a id="sym-1233285"></a>

## FProcHandle::IsValid

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 153 · function

```
UE_FORCEINLINE_HINT bool FProcHandle::IsValid() const
```

AST · строки 153–156

```
155 Возвращает ProcInfo != nullptr || OpenedPid != -1
```

<a id="sym-1233286"></a>

## FProcHandle::GetProcessInfo

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 159 · function

```
UE_FORCEINLINE_HINT FProcState * FProcHandle::GetProcessInfo() const
```

AST · строки 159–162

```
161 Возвращает ProcInfo
```

<a id="sym-1233287"></a>

## FPipeHandle::FPipeHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 168 · function

```
FPipeHandle::FPipeHandle(int Fd,int PairFd)
```

AST · строки 168–172

```
169 Инициализирует — : PipeDesc(Fd) , PairDesc(PairFd)
171 Пустое тело функции.
```

<a id="sym-1233288"></a>

## FPipeHandle::~FPipeHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 174 · prototype

```
FPipeHandle::~FPipeHandle()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204518)

<a id="sym-1233289"></a>

## FPipeHandle::Read

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 179 · prototype

```
FString FPipeHandle::Read()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204519)

Комментарий исходника

```
Reads until EOF.
```

<a id="sym-1233290"></a>

## FPipeHandle::ReadToArray

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 184 · prototype

```
bool FPipeHandle::ReadToArray(TArray<uint8> & Output)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204520)

Комментарий исходника

```
Reads until EOF.
```

<a id="sym-1233291"></a>

## FPipeHandle::GetHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 189 · function

```
int FPipeHandle::GetHandle() const
```

AST · строки 189–192

```
191 Возвращает PipeDesc
```

<a id="sym-1233292"></a>

## FPipeHandle::GetPairHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 197 · function

```
int FPipeHandle::GetPairHandle() const
```

AST · строки 197–200

```
199 Возвращает PairDesc
```

<a id="sym-1233293"></a>

## FUnixPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 222 · prototype

```
FUnixPlatformProcess::FProcEnumerator::FProcEnumerator()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204578)

Комментарий исходника

```
Constructor
```

<a id="sym-1233294"></a>

## FUnixPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 223 · prototype

```
FUnixPlatformProcess::FProcEnumerator::FProcEnumerator(const FProcEnumerator &)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233295"></a>

## FUnixPlatformProcess::FProcEnumerator::operator =

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 224 · prototype

```
FProcEnumerator & FUnixPlatformProcess::FProcEnumerator::operator =(const FProcEnumerator &)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233296"></a>

## FUnixPlatformProcess::FProcEnumerator::~FProcEnumerator

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 227 · prototype

```
FUnixPlatformProcess::FProcEnumerator::~FProcEnumerator()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204581)

Комментарий исходника

```
Destructor
```

<a id="sym-1233297"></a>

## FUnixPlatformProcess::FProcEnumerator::GetCurrent

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 230 · prototype

```
FProcEnumInfo FUnixPlatformProcess::FProcEnumerator::GetCurrent() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204582)

Комментарий исходника

```
Gets current process enumerator info.
```

<a id="sym-1233298"></a>

## FUnixPlatformProcess::FProcEnumerator::MoveNext

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 237 · prototype

```
bool FUnixPlatformProcess::FProcEnumerator::MoveNext()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204583)

Комментарий исходника

```
Moves current to the next process.

@returns True if succeeded. False otherwise.
```

<a id="sym-1233299"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetPID

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 251 · prototype

```
uint32 FUnixPlatformProcess::FProcEnumInfo::GetPID() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204585)

Комментарий исходника

```
Gets process PID.
```

<a id="sym-1233300"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetParentPID

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 254 · prototype

```
uint32 FUnixPlatformProcess::FProcEnumInfo::GetParentPID() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204586)

Комментарий исходника

```
Gets parent process PID.
```

<a id="sym-1233301"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetName

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 257 · prototype

```
FString FUnixPlatformProcess::FProcEnumInfo::GetName() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204588)

Комментарий исходника

```
Gets process name. I.e. exec name.
```

<a id="sym-1233302"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetFullPath

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 260 · prototype

```
FString FUnixPlatformProcess::FProcEnumInfo::GetFullPath() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204587)

Комментарий исходника

```
Gets process full image path. I.e. full path of the exec file.
```

<a id="sym-1233303"></a>

## FUnixPlatformProcess::FProcEnumInfo::FProcEnumInfo

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 264 · prototype

```
FUnixPlatformProcess::FProcEnumInfo::FProcEnumInfo(uint32 InPID)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204584)

Комментарий исходника

```
Private constructor.
```

<a id="sym-1233304"></a>

## FUnixPlatformProcess::GetDllHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 270 · prototype

```
void * FUnixPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204499)

<a id="sym-1233305"></a>

## FUnixPlatformProcess::FreeDllHandle

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 271 · prototype

```
void FUnixPlatformProcess::FreeDllHandle(void * DllHandle)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204500)

<a id="sym-1233306"></a>

## FUnixPlatformProcess::GetDllExport

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 272 · prototype

```
void * FUnixPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204501)

<a id="sym-1233307"></a>

## FUnixPlatformProcess::ComputerName

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 273 · prototype

```
const TCHAR * FUnixPlatformProcess::ComputerName()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204504)

<a id="sym-1233308"></a>

## FUnixPlatformProcess::UserName

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 274 · prototype

```
const TCHAR * FUnixPlatformProcess::UserName(bool bOnlyAlphaNumeric=true)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204505)

<a id="sym-1233309"></a>

## FUnixPlatformProcess::UserTempDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 275 · prototype

```
const TCHAR * FUnixPlatformProcess::UserTempDir()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204506)

<a id="sym-1233310"></a>

## FUnixPlatformProcess::UserDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 276 · prototype

```
const TCHAR * FUnixPlatformProcess::UserDir()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204507)

<a id="sym-1233311"></a>

## FUnixPlatformProcess::UserSettingsDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 277 · prototype

```
const TCHAR * FUnixPlatformProcess::UserSettingsDir()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204509)

<a id="sym-1233312"></a>

## FUnixPlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 278 · prototype

```
const TCHAR * FUnixPlatformProcess::ApplicationSettingsDir()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204510)

<a id="sym-1233313"></a>

## FUnixPlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 279 · prototype

```
FString FUnixPlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204511)

<a id="sym-1233314"></a>

## FUnixPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 280 · prototype

```
void FUnixPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204567)

<a id="sym-1233315"></a>

## FUnixPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 281 · prototype

```
FString FUnixPlatformProcess::GetCurrentWorkingDirectory()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204568)

<a id="sym-1233316"></a>

## FUnixPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 282 · prototype

```
FString FUnixPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204516)

<a id="sym-1233317"></a>

## FUnixPlatformProcess::GetApplicationName

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 283 · prototype

```
FString FUnixPlatformProcess::GetApplicationName(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204517)

<a id="sym-1233318"></a>

## FUnixPlatformProcess::SetProcessLimits

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 284 · prototype

```
bool FUnixPlatformProcess::SetProcessLimits(EProcessResource::Type Resource,uint64 Limit)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204512)

<a id="sym-1233319"></a>

## FUnixPlatformProcess::ExecutablePath

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 285 · prototype

```
const TCHAR * FUnixPlatformProcess::ExecutablePath()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204514)

<a id="sym-1233320"></a>

## FUnixPlatformProcess::ExecutableName

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 286 · prototype

```
const TCHAR * FUnixPlatformProcess::ExecutableName(bool bRemoveExtension=true)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204515)

<a id="sym-1233321"></a>

## FUnixPlatformProcess::GetModulePrefix

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 287 · prototype

```
const TCHAR * FUnixPlatformProcess::GetModulePrefix()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204502)

<a id="sym-1233322"></a>

## FUnixPlatformProcess::GetModuleExtension

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 288 · prototype

```
const TCHAR * FUnixPlatformProcess::GetModuleExtension()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204503)

<a id="sym-1233323"></a>

## FUnixPlatformProcess::ClosePipe

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 289 · prototype

```
void FUnixPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204521)

<a id="sym-1233324"></a>

## FUnixPlatformProcess::CreatePipe

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 290 · prototype

```
bool FUnixPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204522)

<a id="sym-1233325"></a>

## FUnixPlatformProcess::ReadPipe

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 291 · prototype

```
FString FUnixPlatformProcess::ReadPipe(void * ReadPipe)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204523)

<a id="sym-1233326"></a>

## FUnixPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 292 · prototype

```
bool FUnixPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204524)

<a id="sym-1233327"></a>

## FUnixPlatformProcess::WritePipe

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 293 · prototype

```
bool FUnixPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204525)

<a id="sym-1233328"></a>

## FUnixPlatformProcess::WritePipe

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 294 · prototype

```
bool FUnixPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204526)

<a id="sym-1233329"></a>

## FUnixPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 295 · prototype

```
class:FRunnableThread * FUnixPlatformProcess::CreateRunnableThread()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204527)

<a id="sym-1233330"></a>

## FUnixPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 296 · prototype

```
const FString FUnixPlatformProcess::GetModulesDirectory()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204513)

<a id="sym-1233331"></a>

## FUnixPlatformProcess::CanLaunchURL

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 297 · prototype

```
bool FUnixPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204528)

<a id="sym-1233332"></a>

## FUnixPlatformProcess::LaunchURL

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 298 · prototype

```
void FUnixPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204529)

<a id="sym-1233333"></a>

## FUnixPlatformProcess::CreateProc

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 299 · prototype

```
FProcHandle FUnixPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204535)

<a id="sym-1233334"></a>

## FUnixPlatformProcess::CreateProc

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 300 · prototype

```
FProcHandle FUnixPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204536)

<a id="sym-1233335"></a>

## FUnixPlatformProcess::CreateProc

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 301 · prototype

```
TTuple<FProcHandle,UE::HAL::EProcessId> FUnixPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204537)

<a id="sym-1233336"></a>

## FUnixPlatformProcess::OpenProcess

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 302 · prototype

```
FProcHandle FUnixPlatformProcess::OpenProcess(uint32 ProcessID)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204546)

<a id="sym-1233337"></a>

## FUnixPlatformProcess::IsProcRunning

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 303 · prototype

```
bool FUnixPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204552)

<a id="sym-1233338"></a>

## FUnixPlatformProcess::WaitForProc

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 304 · prototype

```
void FUnixPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204553)

<a id="sym-1233339"></a>

## FUnixPlatformProcess::CloseProc

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 305 · prototype

```
void FUnixPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204554)

<a id="sym-1233340"></a>

## FUnixPlatformProcess::TerminateProc

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 306 · prototype

```
void FUnixPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204555)

<a id="sym-1233341"></a>

## FUnixPlatformProcess::WaitAndFork

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 307 · prototype

```
EWaitAndForkResult FUnixPlatformProcess::WaitAndFork()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204556)

<a id="sym-1233342"></a>

## FUnixPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 308 · prototype

```
uint32 FUnixPlatformProcess::GetCurrentProcessId()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204565)

<a id="sym-1233343"></a>

## FUnixPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 309 · prototype

```
uint32 FUnixPlatformProcess::GetCurrentCoreNumber()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204566)

<a id="sym-1233344"></a>

## FUnixPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 310 · prototype

```
bool FUnixPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204570)

<a id="sym-1233345"></a>

## FUnixPlatformProcess::Daemonize

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 311 · prototype

```
bool FUnixPlatformProcess::Daemonize()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204571)

<a id="sym-1233346"></a>

## FUnixPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 312 · prototype

```
bool FUnixPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204572)

<a id="sym-1233347"></a>

## FUnixPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 313 · prototype

```
bool FUnixPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204573)

<a id="sym-1233348"></a>

## FUnixPlatformProcess::ExecProcess

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 314 · prototype

```
bool FUnixPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory=NULL,bool bShouldEndWithParentProcess=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204575)

<a id="sym-1233349"></a>

## FUnixPlatformProcess::ExploreFolder

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 315 · prototype

```
void FUnixPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204577)

<a id="sym-1233350"></a>

## FUnixPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 316 · prototype

```
bool FUnixPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms=NULL,ELaunchVerb::Type Verb=ELaunchVerb::Open,bool bPromptToOpenOnFailure=true)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204576)

<a id="sym-1233351"></a>

## FUnixPlatformProcess::OnChildEndFramePostFork

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 317 · prototype

```
void FUnixPlatformProcess::OnChildEndFramePostFork()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204589)

<a id="sym-1233352"></a>

## FUnixPlatformProcess::TranslateThreadPriority

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 318 · prototype

```
int32 FUnixPlatformProcess::TranslateThreadPriority(EThreadPriority Priority)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204590)

<a id="sym-1233353"></a>

## FUnixPlatformProcess::SetThreadNiceValue

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 319 · prototype

```
void FUnixPlatformProcess::SetThreadNiceValue(uint32_t ThreadId,int32 NiceValue)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204591)

<a id="sym-1233354"></a>

## FUnixPlatformProcess::SetThreadPriority

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 320 · prototype

```
void FUnixPlatformProcess::SetThreadPriority(EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204592)

<a id="sym-1233355"></a>

## FUnixPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 321 · prototype

```
bool FUnixPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204569)

<a id="sym-1233356"></a>

## FUnixPlatformProcess::UserHomeDir

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 329 · prototype

```
const TCHAR * FUnixPlatformProcess::UserHomeDir()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204508)

Комментарий исходника

```
@brief Returns user home directory (i.e. $HOME).

Like other directory functions, cannot return nullptr!
```

<a id="sym-1233357"></a>

## FUnixPlatformProcess::CreateProcInternal

Source/Runtime/Core/Public/Unix/UnixPlatformProcess.h, строка 332 · prototype

```
FProcHandle FUnixPlatformProcess::CreateProcInternal(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild,bool bInheritHandles)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204541)

<a id="sym-1233358"></a>

## FRunnableThreadUnix::AllocCrashHandlerStack

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 48 · prototype

```
void * FRunnableThreadUnix::AllocCrashHandlerStack()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204268)

<a id="sym-1233359"></a>

## FRunnableThreadUnix::FreeCrashHandlerStack

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 49 · prototype

```
void FRunnableThreadUnix::FreeCrashHandlerStack(void * StackBuffer)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204269)

<a id="sym-1233360"></a>

## FRunnableThreadUnix::GetCrashHandlerStackSize

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 50 · prototype

```
uint64 FRunnableThreadUnix::GetCrashHandlerStackSize()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204270)

<a id="sym-1233361"></a>

## FRunnableThreadUnix::FRunnableThreadUnix

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 52 · function

```
FRunnableThreadUnix::FRunnableThreadUnix()
```

AST · строки 52–59

```
53 Инициализирует — : FRunnableThreadPThread() , ThreadCrashHandlingStack(nullptr) , StackGuardPageAddress(nullptr) , BaselineNiceValue(0) , bGotBaselineNiceValue(false)
58 Пустое тело функции.
```

<a id="sym-1233362"></a>

## FRunnableThreadUnix::~FRunnableThreadUnix

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 61 · function

```
FRunnableThreadUnix::~FRunnableThreadUnix()
```

Передаёт управление FRunnableThreadPThread_DestructorBody без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–65

```
64 Вызывает FRunnableThreadPThread_DestructorBody()
```

<a id="sym-1233363"></a>

## FRunnableThreadUnix::SetupSignalHandlerStack

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 79 · prototype

```
bool FRunnableThreadUnix::SetupSignalHandlerStack(void * StackBuffer,const size_t StackBufferSize,void ** OutStackGuardPageAddress)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204593)

Комментарий исходника

```
Sets up an alt stack for signal (including crash) handling on this thread.

This includes guard page at the end of the stack to make running out of stack more obvious.
Should be run in the context of the thread.

@param StackBuffer pointer to the beginning of the stack buffer (note: on x86_64 will be the bottom of the stack, not its beginning)
@param StackSize size of the stack buffer
@param OutStackGuardPageAddress pointer to the variable that will receive the address of the guard page. Can be null. Will not be set if guard page wasn't successfully set.

@return true if setting the alt stack succeeded. Inability to set guard page will not affect success of the operation.
```

<a id="sym-1233364"></a>

## FRunnableThreadUnix::TranslateThreadPriority

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 84 · prototype

```
int32 FRunnableThreadUnix::TranslateThreadPriority(EThreadPriority Priority)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204594)

Комментарий исходника

```
on Unix, this translates to ranges of setpriority(). Note that not all range may be available
```

<a id="sym-1233365"></a>

## FRunnableThreadUnix::SetThreadPriority

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 86 · prototype

```
void FRunnableThreadUnix::SetThreadPriority(EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204595)

<a id="sym-1233366"></a>

## FRunnableThreadUnix::SetThreadPriority

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 88 · prototype

```
void FRunnableThreadUnix::SetThreadPriority(pthread_t InThread,EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204596)

<a id="sym-1233367"></a>

## FRunnableThreadUnix::PreRun

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 95 · prototype

```
void FRunnableThreadUnix::PreRun()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204597)

Комментарий исходника

```
Allows a platform subclass to setup anything needed on the thread before running the Run function
```

<a id="sym-1233368"></a>

## FRunnableThreadUnix::PostRun

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 97 · prototype

```
void FRunnableThreadUnix::PostRun()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204598)

<a id="sym-1233369"></a>

## FRunnableThreadUnix::AdjustStackSize

Source/Runtime/Core/Public/Unix/UnixPlatformRunnableThread.h, строка 102 · prototype

```
uint32 FRunnableThreadUnix::AdjustStackSize(uint32 InStackSize)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204599)

Комментарий исходника

```
Allows platforms to adjust stack size
```

<a id="sym-1233370"></a>

## FUnixPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 16 · prototype

```
void FUnixPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233371"></a>

## FUnixPlatformStackWalk::ProgramCounterToHumanReadableString

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 17 · prototype

```
bool FUnixPlatformStackWalk::ProgramCounterToHumanReadableString(int32 CurrentCallDepth,uint64 ProgramCounter,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,FGenericCrashContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204623)

<a id="sym-1233372"></a>

## FUnixPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 18 · prototype

```
uint32 FUnixPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233373"></a>

## FUnixPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 21 · prototype

```
uint32 FUnixPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking(uint64 * BackTrace,uint32 MaxDepth)
```

Комментарий исходника

```
Fast stack backtrace, only for tracing.
Will NOT work from signal handlers, is NOT suitable for crashreporting. Will not see inline functions.
```

<a id="sym-1233374"></a>

## FUnixPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 22 · prototype

```
void FUnixPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233375"></a>

## FUnixPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 23 · prototype

```
void FUnixPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204625)

<a id="sym-1233376"></a>

## FUnixPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 24 · prototype

```
void FUnixPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 Flags,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233377"></a>

## FUnixPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 25 · prototype

```
void FUnixPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,uint32 Flags,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233378"></a>

## FUnixPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 26 · prototype

```
uint32 FUnixPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233379"></a>

## FUnixPlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 27 · prototype

```
void FUnixPlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233380"></a>

## FUnixPlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 28 · prototype

```
int32 FUnixPlatformStackWalk::GetProcessModuleCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233381"></a>

## FUnixPlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Public/Unix/UnixPlatformStackWalk.h, строка 29 · prototype

```
int32 FUnixPlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233382"></a>

## FUnixPlatformString::Strlen

Source/Runtime/Core/Public/Unix/UnixPlatformString.h, строка 14 · function

```
int32 FUnixPlatformString::Strlen(const CHAR * String)
```

AST · строки 14–26

```
16 Если (!String)
17   Возвращает 0
19 Объявляет — int Len = 0;
20 Цикл с условием — while(*String++)
22   Операция — ++Len
25 Возвращает Len
```

<a id="sym-1233383"></a>

## FUnixTLS::GetCurrentThreadId

Source/Runtime/Core/Public/Unix/UnixPlatformTLS.h, строка 26 · function

```
uint32 FUnixTLS::GetCurrentThreadId(void)
```

AST · строки 26–54

```
29 Ветка препроцессора — #if defined(_GNU_SOURCE)
33   Ветка препроцессора — #if !IS_MONOLITHIC
34     Объявляет — uint32 ThreadIdTLS = static_cast<uint32>(reinterpret_cast<UPTRINT>(GetTlsValue(ThreadIdTLSKey)));
36   Если (UNLIKELY(ThreadIdTLS == 0))
38     Объявляет — pid_t ThreadId = static_cast<pid_t>(syscall(SYS_gettid));
39     Операция — static_assert(sizeof(pid_t) <= sizeof(uint32), "pid_t is larger than uint32, reconsider implementation of GetCurrentThreadId()");
40     Записывает в ThreadIdTLS значение static_cast<uint32>(ThreadId)
41     Вызывает checkf(ThreadIdTLS != 0, TEXT("ThreadId is 0 - reconsider implementation of GetCurrentThreadId() (syscall changed?)"))
43     Ветка препроцессора — #if !IS_MONOLITHIC
44       Вызывает SetTlsValue(ThreadIdTLSKey, reinterpret_cast<void *>(static_cast<UPTRINT>(ThreadIdTLS)))
47   Возвращает ThreadIdTLS
49   Ветка препроцессора — #else
51     Операция — static_assert(sizeof(uint32) == sizeof(pthread_t), "pthread_t cannot be converted to uint32 one to one - different number of bits. Review FUnixTLS::GetCurrentThreadId() implementation.");
52     Возвращает static_cast< uint32 >(pthread_self())
```

<a id="sym-1233384"></a>

## FUnixTLS::ClearThreadIdTLS

Source/Runtime/Core/Public/Unix/UnixPlatformTLS.h, строка 56 · function

```
void FUnixTLS::ClearThreadIdTLS(void)
```

AST · строки 56–63

```
58 Ветка препроцессора — #if IS_MONOLITHIC
59   Записывает в ThreadIdTLS значение 0
60   Ветка препроцессора — #else
61     Вызывает SetTlsValue(ThreadIdTLSKey, nullptr)
```

<a id="sym-1233385"></a>

## FUnixTLS::AllocTlsSlot

Source/Runtime/Core/Public/Unix/UnixPlatformTLS.h, строка 68 · function

```
uint32 FUnixTLS::AllocTlsSlot(void)
```

AST · строки 68–99

```
71 Объявляет — pthread_key_t Key = 0;
72 Если (pthread_key_create(&Key, nullptr) != 0)
74   Возвращает static_cast<uint32>(INDEX_NONE)
79 Если (static_cast<uint32>(Key) == static_cast<uint32>(INDEX_NONE))
81   Объявляет — pthread_key_t NewKey = 0;
82   Объявляет — int SecondKeyAllocResult = pthread_key_create(&NewKey, nullptr);
84   Вызывает pthread_key_delete((pthread_key_t)Key)
86   Если (SecondKeyAllocResult != 0)
89     Возвращает static_cast<uint32>(INDEX_NONE)
93   Вызывает checkf(NewKey != static_cast<uint32>(INDEX_NONE), TEXT("Could not allocate a usable TLS slot id."))
95   Записывает в Key значение NewKey
98 Возвращает Key
```

<a id="sym-1233386"></a>

## FUnixTLS::SetTlsValue

Source/Runtime/Core/Public/Unix/UnixPlatformTLS.h, строка 107 · function

```
UE_FORCEINLINE_HINT void FUnixTLS::SetTlsValue(uint32 SlotIndex,void * Value)
```

AST · строки 107–110

```
109 Вызывает pthread_setspecific((pthread_key_t)SlotIndex, Value)
```

<a id="sym-1233387"></a>

## FUnixTLS::GetTlsValue

Source/Runtime/Core/Public/Unix/UnixPlatformTLS.h, строка 117 · function

```
UE_FORCEINLINE_HINT void * FUnixTLS::GetTlsValue(uint32 SlotIndex)
```

AST · строки 117–120

```
119 Возвращает pthread_getspecific((pthread_key_t)SlotIndex)
```

<a id="sym-1233388"></a>

## FUnixTLS::FreeTlsSlot

Source/Runtime/Core/Public/Unix/UnixPlatformTLS.h, строка 127 · function

```
UE_FORCEINLINE_HINT void FUnixTLS::FreeTlsSlot(uint32 SlotIndex)
```

AST · строки 127–130

```
129 Вызывает pthread_key_delete((pthread_key_t)SlotIndex)
```

<a id="sym-1233389"></a>

## FUnixTime::InitTiming

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 19 · prototype

```
double FUnixTime::InitTiming()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204652)

<a id="sym-1233390"></a>

## FUnixTime::Seconds

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 21 · function

```
double FUnixTime::Seconds()
```

AST · строки 21–26

```
23 Объявляет — struct timespec ts;
24 Вызывает clock_gettime(GetClockSource(), &ts)
25 Возвращает static_cast<double>(ts.tv_sec) + static_cast<double>(ts.tv_nsec) / 1e9
```

<a id="sym-1233391"></a>

## FUnixTime::Cycles

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 28 · function

```
uint32 FUnixTime::Cycles()
```

AST · строки 28–33

```
30 Объявляет — struct timespec ts;
31 Вызывает clock_gettime(GetClockSource(), &ts)
32 Возвращает static_cast<uint32>(static_cast<uint64>(ts.tv_sec) * (uint64)1e6 + static_cast<uint64>(ts.tv_nsec) / 1000ULL)
```

<a id="sym-1233392"></a>

## FUnixTime::Cycles64

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 35 · function

```
uint64 FUnixTime::Cycles64()
```

AST · строки 35–40

```
37 Объявляет — struct timespec ts;
38 Вызывает clock_gettime(GetClockSource(), &ts)
39 Возвращает static_cast<uint64>(static_cast<uint64>(ts.tv_sec) * (uint64)1e7 + static_cast<uint64>(ts.tv_nsec) / 100ULL)
```

<a id="sym-1233393"></a>

## FUnixTime::UpdateCPUTime

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 42 · prototype

```
bool FUnixTime::UpdateCPUTime(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204655)

<a id="sym-1233394"></a>

## FUnixTime::UpdateThreadCPUTime

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 43 · prototype

```
bool FUnixTime::UpdateThreadCPUTime(float=0.0)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204656)

<a id="sym-1233395"></a>

## FUnixTime::AutoUpdateGameThreadCPUTime

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 44 · prototype

```
void FUnixTime::AutoUpdateGameThreadCPUTime(double UpdateInterval)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204657)

<a id="sym-1233396"></a>

## FUnixTime::GetCPUTime

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 46 · prototype

```
FCPUTime FUnixTime::GetCPUTime()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204653)

<a id="sym-1233397"></a>

## FUnixTime::GetThreadCPUTime

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 47 · prototype

```
FCPUTime FUnixTime::GetThreadCPUTime()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204654)

<a id="sym-1233398"></a>

## FUnixTime::GetLastIntervalThreadCPUTimeInSeconds

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 48 · prototype

```
double FUnixTime::GetLastIntervalThreadCPUTimeInSeconds()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204658)

<a id="sym-1233399"></a>

## FUnixTime::PrintCalibrationLog

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 53 · prototype

```
void FUnixTime::PrintCalibrationLog()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204661)

Комментарий исходника

```
Calibration log to be printed at later time
```

<a id="sym-1233400"></a>

## FUnixTime::GetClockSource

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 58 · function

```
clockid_t FUnixTime::GetClockSource()
```

AST · строки 58–66

```
60 Если (UNLIKELY(ClockSource < 0))
62   Записывает в ClockSource значение CalibrateAndSelectClock()
65 Возвращает ClockSource
```

<a id="sym-1233401"></a>

## FUnixTime::CalibrateAndSelectClock

Source/Runtime/Core/Public/Unix/UnixPlatformTime.h, строка 76 · prototype

```
clockid_t FUnixTime::CalibrateAndSelectClock()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204660)

Комментарий исходника

```
Benchmarks clock_gettime() and returns the best available clock.
```

<a id="sym-1233402"></a>

## FUnixSignalGameHitchHeartBeat::Get

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 15 · prototype

```
FUnixSignalGameHitchHeartBeat & FUnixSignalGameHitchHeartBeat::Get()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204666)

Комментарий исходника

```
Gets the heartbeat singleton
```

<a id="sym-1233403"></a>

## FUnixSignalGameHitchHeartBeat::GetNoInit

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 16 · prototype

```
FUnixSignalGameHitchHeartBeat * FUnixSignalGameHitchHeartBeat::GetNoInit()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204669)

<a id="sym-1233404"></a>

## FUnixSignalGameHitchHeartBeat::FrameStart

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 21 · prototype

```
void FUnixSignalGameHitchHeartBeat::FrameStart(bool bSkipThisFrame=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204676)

Комментарий исходника

```
Called at the start of a frame to register the time we are looking to detect a hitch
```

<a id="sym-1233405"></a>

## FUnixSignalGameHitchHeartBeat::GetFrameStartTime

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 23 · prototype

```
double FUnixSignalGameHitchHeartBeat::GetFrameStartTime()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204677)

<a id="sym-1233406"></a>

## FUnixSignalGameHitchHeartBeat::GetCurrentTime

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 24 · prototype

```
double FUnixSignalGameHitchHeartBeat::GetCurrentTime()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204678)

<a id="sym-1233407"></a>

## FUnixSignalGameHitchHeartBeat::SuspendHeartBeat

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 29 · prototype

```
void FUnixSignalGameHitchHeartBeat::SuspendHeartBeat()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204679)

Комментарий исходника

```
Suspend heartbeat hitch detection. Must call ResumeHeartBeat later to resume.
```

<a id="sym-1233408"></a>

## FUnixSignalGameHitchHeartBeat::ResumeHeartBeat

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 34 · prototype

```
void FUnixSignalGameHitchHeartBeat::ResumeHeartBeat()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204680)

Комментарий исходника

```
Resume heartbeat hitch detection. Call only after first calling SuspendHeartBeat.
```

<a id="sym-1233409"></a>

## FUnixSignalGameHitchHeartBeat::IsStartedSuspended

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 39 · prototype

```
bool FUnixSignalGameHitchHeartBeat::IsStartedSuspended()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204681)

Комментарий исходника

```
Check if started suspended.
```

<a id="sym-1233410"></a>

## FUnixSignalGameHitchHeartBeat::Restart

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 41 · prototype

```
void FUnixSignalGameHitchHeartBeat::Restart()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204682)

<a id="sym-1233411"></a>

## FUnixSignalGameHitchHeartBeat::Stop

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 42 · prototype

```
void FUnixSignalGameHitchHeartBeat::Stop()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204683)

<a id="sym-1233412"></a>

## FUnixSignalGameHitchHeartBeat::PostFork

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 44 · prototype

```
void FUnixSignalGameHitchHeartBeat::PostFork()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204684)

<a id="sym-1233413"></a>

## FUnixSignalGameHitchHeartBeat::InitSettings

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 46 · prototype

```
void FUnixSignalGameHitchHeartBeat::InitSettings()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204675)

<a id="sym-1233414"></a>

## FUnixSignalGameHitchHeartBeat::FUnixSignalGameHitchHeartBeat

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 49 · prototype

```
FUnixSignalGameHitchHeartBeat::FUnixSignalGameHitchHeartBeat()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204672)

<a id="sym-1233415"></a>

## FUnixSignalGameHitchHeartBeat::~FUnixSignalGameHitchHeartBeat

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 50 · prototype

```
FUnixSignalGameHitchHeartBeat::~FUnixSignalGameHitchHeartBeat()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204673)

<a id="sym-1233416"></a>

## FUnixSignalGameHitchHeartBeat::Init

Source/Runtime/Core/Public/Unix/UnixSignalHeartBeat.h, строка 52 · prototype

```
void FUnixSignalGameHitchHeartBeat::Init()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204674)

<a id="sym-1233417"></a>

## FUtf8Iterator::UE_NONCOPYABLE

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 34 · prototype

```
FUtf8Iterator::UE_NONCOPYABLE(FUtf8Iterator)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1233418"></a>

## FUtf8Iterator::FUtf8Iterator

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 40 · prototype

```
FUtf8Iterator::FUtf8Iterator(FUtf8StringView InView)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204687)

Комментарий исходника

```
Construct an iterator positioned at the start of the given UTF-8 view.
```

<a id="sym-1233419"></a>

## FUtf8Iterator::operator bool

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 46 · function

```
UE_REWRITE FUtf8Iterator::operator bool() const
```

Результат определяет оператор != для левого операнда ViewEnd и правого операнда nullptr.

Границы Ctags · строки 46–49

```
48 Возвращает ViewEnd != nullptr
```

<a id="sym-1233420"></a>

## FUtf8Iterator::operator *

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 55 · function

```
UE_REWRITE UTF32CHAR FUtf8Iterator::operator *() const
```

AST · строки 55–58

```
57 Возвращает CachedCodepoint
```

<a id="sym-1233421"></a>

## FUtf8Iterator::operator ++

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 61 · prototype

```
void FUtf8Iterator::operator ++()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204688)

Комментарий исходника

```
Advance to the next codepoint.
```

<a id="sym-1233422"></a>

## FUtf8Iterator::operator ++

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 62 · function

```
UE_REWRITE void FUtf8Iterator::operator ++(int)
```

AST · строки 62–65

```
64 Операция — ++(*this)
```

<a id="sym-1233423"></a>

## FUtf8Iterator::DecodeNext

Source/Runtime/Core/Public/Utf8/Utf8Iterator.h, строка 70 · prototype

```
void FUtf8Iterator::DecodeNext()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204689)

Комментарий исходника

```
Decode the sequence at Pos, store the result in CachedCodepoint, and
 advance Pos to the first byte of the following sequence.
```

<a id="sym-1233424"></a>

## UE::Virtualization::IPayloadProvider::IPayloadProvider

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 91 · prototype

```
UE::Virtualization::IPayloadProvider::IPayloadProvider()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233425"></a>

## UE::Virtualization::IPayloadProvider::~IPayloadProvider

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 92 · prototype

```
UE::Virtualization::IPayloadProvider::~IPayloadProvider()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233426"></a>

## UE::Virtualization::IPayloadProvider::RequestPayload

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 98 · prototype

```
FCompressedBuffer UE::Virtualization::IPayloadProvider::RequestPayload(const FIoHash & Identifier)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233427"></a>

## UE::Virtualization::IPayloadProvider::GetPayloadSize

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 101 · prototype

```
uint64 UE::Virtualization::IPayloadProvider::GetPayloadSize(const FIoHash & Identifier)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233428"></a>

## UE::Virtualization::FPushResult::FPushResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 132 · prototype

```
UE::Virtualization::FPushResult::FPushResult()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233429"></a>

## UE::Virtualization::FPushResult::~FPushResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 133 · prototype

```
UE::Virtualization::FPushResult::~FPushResult()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233430"></a>

## UE::Virtualization::FPushResult::GetAsError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 135 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsError()
```

Возвращает результат FPushResult с аргументами EStatus::Error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FPushResult(EStatus::Error)
```

<a id="sym-1233431"></a>

## UE::Virtualization::FPushResult::GetAsProcessDisabled

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 140 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsProcessDisabled()
```

Возвращает результат FPushResult с аргументами EStatus::ProcessDisabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает FPushResult(EStatus::ProcessDisabled)
```

<a id="sym-1233432"></a>

## UE::Virtualization::FPushResult::GetAsNoBackend

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 145 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsNoBackend()
```

Возвращает результат FPushResult с аргументами EStatus::NoBackend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FPushResult(EStatus::NoBackend)
```

<a id="sym-1233433"></a>

## UE::Virtualization::FPushResult::GetAsInvalid

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 150 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsInvalid()
```

Возвращает результат FPushResult с аргументами EStatus::Invalid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FPushResult(EStatus::Invalid)
```

<a id="sym-1233434"></a>

## UE::Virtualization::FPushResult::GetAsFiltered

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 155 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsFiltered(EPayloadFilterReason Reason)
```

Возвращает результат FPushResult с аргументами EStatus::Filtered, Reason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FPushResult(EStatus::Filtered, Reason)
```

<a id="sym-1233435"></a>

## UE::Virtualization::FPushResult::GetAsAlreadyExists

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 160 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsAlreadyExists()
```

Возвращает результат FPushResult с аргументами EStatus::AlreadyExisted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FPushResult(EStatus::AlreadyExisted)
```

<a id="sym-1233436"></a>

## UE::Virtualization::FPushResult::GetAsPushed

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 165 · function

```
FPushResult UE::Virtualization::FPushResult::GetAsPushed()
```

Возвращает результат FPushResult с аргументами EStatus::Pushed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FPushResult(EStatus::Pushed)
```

<a id="sym-1233437"></a>

## UE::Virtualization::FPushResult::WasPushed

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 171 · function

```
bool UE::Virtualization::FPushResult::WasPushed() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EStatus::Pushed.

AST · строки 171–174

```
173 Возвращает Status == EStatus::Pushed
```

<a id="sym-1233438"></a>

## UE::Virtualization::FPushResult::WasError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 177 · function

```
bool UE::Virtualization::FPushResult::WasError() const
```

Результат определяет оператор < для левого операнда Status и правого операнда EStatus::Pending.

AST · строки 177–180

```
179 Возвращает Status < EStatus::Pending
```

<a id="sym-1233439"></a>

## UE::Virtualization::FPushResult::IsVirtualized

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 183 · function

```
bool UE::Virtualization::FPushResult::IsVirtualized() const
```

Результат определяет оператор > для левого операнда Status и правого операнда EStatus::Pending.

AST · строки 183–186

```
185 Возвращает Status > EStatus::Pending
```

<a id="sym-1233440"></a>

## UE::Virtualization::FPushResult::IsFiltered

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 189 · function

```
bool UE::Virtualization::FPushResult::IsFiltered() const
```

AST · строки 189–201

```
191 Если (Status == EStatus::Filtered)
194   Вызывает check(FilterReason != EPayloadFilterReason::None)
195   Возвращает true
197 Иначе
199   Возвращает false
```

<a id="sym-1233441"></a>

## UE::Virtualization::FPushResult::GetFilterReason

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 204 · function

```
EPayloadFilterReason UE::Virtualization::FPushResult::GetFilterReason() const
```

AST · строки 204–207

```
206 Возвращает FilterReason
```

<a id="sym-1233442"></a>

## UE::Virtualization::FPushResult::FPushResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 211 · function

```
UE::Virtualization::FPushResult::FPushResult(EStatus InStatus)
```

AST · строки 211–215

```
212 Инициализирует — : Status(InStatus)
214 Вызывает check(Status != EStatus::Pending)
```

<a id="sym-1233443"></a>

## UE::Virtualization::FPushResult::FPushResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 217 · function

```
UE::Virtualization::FPushResult::FPushResult(EStatus InStatus,EPayloadFilterReason InReason)
```

AST · строки 217–223

```
218 Инициализирует — : Status(InStatus) , FilterReason(InReason)
221 Вызывает check(Status != EStatus::Pending)
222 Вызывает check(FilterReason != EPayloadFilterReason::None)
```

<a id="sym-1233444"></a>

## UE::Virtualization::FPushRequest::FPushRequest

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 237 · prototype

```
UE::Virtualization::FPushRequest::FPushRequest()
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233445"></a>

## UE::Virtualization::FPushRequest::~FPushRequest

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 238 · prototype

```
UE::Virtualization::FPushRequest::~FPushRequest()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233446"></a>

## UE::Virtualization::FPushRequest::FPushRequest

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 247 · function

```
UE::Virtualization::FPushRequest::FPushRequest(const FIoHash & InIdentifier,const FCompressedBuffer & InPayload,const FString & InContext)
```

AST · строки 247–253

```
248 Инициализирует — : Identifier(InIdentifier) , Payload(InPayload) , Context(InContext)
251 Пустое тело функции.
```

<a id="sym-1233447"></a>

## UE::Virtualization::FPushRequest::FPushRequest

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 262 · function

```
UE::Virtualization::FPushRequest::FPushRequest(const FIoHash & InIdentifier,FCompressedBuffer && InPayload,FString && InContext)
```

AST · строки 262–268

```
263 Инициализирует — : Identifier(InIdentifier) , Payload(InPayload) , Context(InContext)
266 Пустое тело функции.
```

<a id="sym-1233448"></a>

## UE::Virtualization::FPushRequest::FPushRequest

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 277 · function

```
UE::Virtualization::FPushRequest::FPushRequest(const FIoHash & InIdentifier,IPayloadProvider & InProvider,FString && InContext)
```

AST · строки 277–283

```
278 Инициализирует — : Identifier(InIdentifier) , Provider(&InProvider) , Context(InContext)
281 Пустое тело функции.
```

<a id="sym-1233449"></a>

## UE::Virtualization::FPushRequest::GetIdentifier

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 286 · function

```
const FIoHash & UE::Virtualization::FPushRequest::GetIdentifier() const
```

Границы Ctags · строки 286–289

```
288 Возвращает Identifier
```

<a id="sym-1233450"></a>

## UE::Virtualization::FPushRequest::GetPayloadSize

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 292 · function

```
uint64 UE::Virtualization::FPushRequest::GetPayloadSize() const
```

AST · строки 292–302

```
294 Если (Provider != nullptr)
296   Возвращает Provider->GetPayloadSize(Identifier)
298 Иначе
300   Возвращает Payload.GetCompressedSize()
```

<a id="sym-1233451"></a>

## UE::Virtualization::FPushRequest::GetPayload

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 305 · function

```
FCompressedBuffer UE::Virtualization::FPushRequest::GetPayload() const
```

AST · строки 305–315

```
307 Если (Provider != nullptr)
309   Возвращает Provider->RequestPayload(Identifier)
311 Иначе
313   Возвращает Payload
```

<a id="sym-1233452"></a>

## UE::Virtualization::FPushRequest::GetContext

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 318 · function

```
const FString & UE::Virtualization::FPushRequest::GetContext() const
```

Границы Ctags · строки 318–321

```
320 Возвращает Context
```

<a id="sym-1233453"></a>

## UE::Virtualization::FPushRequest::ResetResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 323 · function

```
void UE::Virtualization::FPushRequest::ResetResult()
```

AST · строки 323–326

```
325 Записывает в Result значение FPushResult()
```

<a id="sym-1233454"></a>

## UE::Virtualization::FPushRequest::SetResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 328 · function

```
void UE::Virtualization::FPushRequest::SetResult(FPushResult InResult)
```

Выполняет присваивание Result из InResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–331

```
330 Записывает в Result значение InResult
```

<a id="sym-1233455"></a>

## UE::Virtualization::FPushRequest::GetResult

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 333 · function

```
const FPushResult & UE::Virtualization::FPushRequest::GetResult() const
```

Границы Ctags · строки 333–336

```
335 Возвращает Result
```

<a id="sym-1233456"></a>

## UE::Virtualization::FPullRequest::FPullRequest

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 366 · function

```
UE::Virtualization::FPullRequest::FPullRequest(const FIoHash & InIdentifier)
```

AST · строки 366–370

```
367 Инициализирует — : Identifier(InIdentifier)
368 Пустое тело функции.
```

<a id="sym-1233457"></a>

## UE::Virtualization::FPullRequest::GetIdentifier

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 372 · function

```
const FIoHash & UE::Virtualization::FPullRequest::GetIdentifier() const
```

Границы Ctags · строки 372–375

```
374 Возвращает Identifier
```

<a id="sym-1233458"></a>

## UE::Virtualization::FPullRequest::GetPayload

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 377 · function

```
const FCompressedBuffer & UE::Virtualization::FPullRequest::GetPayload() const
```

Границы Ctags · строки 377–380

```
379 Возвращает Payload
```

<a id="sym-1233459"></a>

## UE::Virtualization::FPullRequest::IsSuccess

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 382 · function

```
bool UE::Virtualization::FPullRequest::IsSuccess() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EStatus::Success.

AST · строки 382–385

```
384 Возвращает Status == EStatus::Success
```

<a id="sym-1233460"></a>

## UE::Virtualization::FPullRequest::SetError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 387 · function

```
void UE::Virtualization::FPullRequest::SetError()
```

AST · строки 387–391

```
389 Записывает в Status значение EStatus::Error
390 Вызывает Payload.Reset()
```

<a id="sym-1233461"></a>

## UE::Virtualization::FPullRequest::SetPayload

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 393 · function

```
void UE::Virtualization::FPullRequest::SetPayload(const FCompressedBuffer & InPayload)
```

AST · строки 393–397

```
395 Записывает в Payload значение InPayload
396 Записывает в Status значение Payload ? EStatus::Success : EStatus::Error
```

<a id="sym-1233462"></a>

## UE::Virtualization::FPullRequest::SetPayload

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 399 · function

```
void UE::Virtualization::FPullRequest::SetPayload(FCompressedBuffer && InPayload)
```

AST · строки 399–403

```
401 Записывает в Payload значение MoveTemp(InPayload)
402 Записывает в Status значение Payload ? EStatus::Success : EStatus::Error
```

<a id="sym-1233463"></a>

## UE::Virtualization::FVirtualizationResult::WasSuccessful

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 434 · function

```
bool UE::Virtualization::FVirtualizationResult::WasSuccessful() const
```

Возвращает результат Errors.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает Errors.IsEmpty()
```

<a id="sym-1233464"></a>

## UE::Virtualization::FVirtualizationResult::AddError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 440 · function

```
void UE::Virtualization::FVirtualizationResult::AddError(const FText & ErrorMsg)
```

Передаёт управление Errors.Add с аргументами ErrorMsg. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает Errors.Add(ErrorMsg)
```

<a id="sym-1233465"></a>

## UE::Virtualization::FVirtualizationResult::AddError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 446 · function

```
void UE::Virtualization::FVirtualizationResult::AddError(FText && ErrorMsg)
```

AST · строки 446–449

```
448 Вызывает Errors.Add(MoveTemp(ErrorMsg))
```

<a id="sym-1233466"></a>

## UE::Virtualization::FVirtualizationResult::GetNumErrors

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 452 · function

```
int32 UE::Virtualization::FVirtualizationResult::GetNumErrors() const
```

Возвращает результат Errors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает Errors.Num()
```

<a id="sym-1233467"></a>

## UE::Virtualization::FRehydrationResult::WasSuccessful

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 479 · function

```
bool UE::Virtualization::FRehydrationResult::WasSuccessful() const
```

Возвращает результат Errors.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает Errors.IsEmpty()
```

<a id="sym-1233468"></a>

## UE::Virtualization::FRehydrationResult::AddError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 485 · function

```
void UE::Virtualization::FRehydrationResult::AddError(const FText & ErrorMsg)
```

Передаёт управление Errors.Add с аргументами ErrorMsg. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает Errors.Add(ErrorMsg)
```

<a id="sym-1233469"></a>

## UE::Virtualization::FRehydrationResult::AddError

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 491 · function

```
void UE::Virtualization::FRehydrationResult::AddError(FText && ErrorMsg)
```

AST · строки 491–494

```
493 Вызывает Errors.Add(MoveTemp(ErrorMsg))
```

<a id="sym-1233470"></a>

## UE::Virtualization::FRehydrationResult::GetNumErrors

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 497 · function

```
int32 UE::Virtualization::FRehydrationResult::GetNumErrors() const
```

Возвращает результат Errors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает Errors.Num()
```

<a id="sym-1233471"></a>

## UE::Virtualization::FInitParams::FInitParams

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 511 · function

```
UE::Virtualization::FInitParams::FInitParams(FStringView InProjectName,const FConfigFile & InConfigFile)
```

AST · строки 511–516

```
512 Инициализирует — : ProjectName(InProjectName) , ConfigFile(InConfigFile)
514 Пустое тело функции.
```

<a id="sym-1233472"></a>

## UE::Virtualization::Initialize

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 532 · prototype

```
void UE::Virtualization::Initialize(EInitializationFlags Flags)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204712)

Комментарий исходника

```
Creates the global IVirtualizationSystem if it has not already been set up. This can be called explicitly
during process start up but it will also be called by IVirtualizationSystem::Get if it detects that the
IVirtualizationSystem has not yet been set up.

This version will use the default values of FInitParams.
```

<a id="sym-1233473"></a>

## UE::Virtualization::Initialize

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 537 · prototype

```
void UE::Virtualization::Initialize(const FInitParams & InitParams,EInitializationFlags Flags)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204713)

Комментарий исходника

```
This version of ::Initialize takes parameters via the FInitParams structure.
```

<a id="sym-1233474"></a>

## UE::Virtualization::ShouldInitializePreSlate

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 555 · prototype

```
bool UE::Virtualization::ShouldInitializePreSlate()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204714)

Комментарий исходника

```
Returns if the system should be initialized before the slate system has been initialized or not.

Originally the VA system would be initialized as early as possible, but this would occur before
slate has been set up and prevents us from initiating interactive dialogs. Now that we have
the firm rule that engine content cannot be virtualized it should be safe for us to initialize
the system after slate allowing dialogs.

This function exists so that a project could opt into the original behavior by setting the 
config file value "engine.ini:[Core.ContentVirtualization]:InitPreSlate=true"
This is only provided as a way for teams to quickly fix any issue that the later initialization
might cause and is not a long term feature. This will be deprecated and removed in future releases.

Note that this is only really supported in the editor as we use the global config file, not one
provided. Standalone programs should just initialize the system as needed.
```

<a id="sym-1233475"></a>

## UE::Virtualization::Shutdown

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 561 · prototype

```
void UE::Virtualization::Shutdown()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204715)

Комментарий исходника

```
Shutdowns the global IVirtualizationSystem if it exists. 
Calling this is optional as the system will shut itself down along with the rest of the engine.
```

<a id="sym-1233476"></a>

## UE::Virtualization::GetAnalyticsRecordEvent

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 578 · prototype

```
FAnalyticsRecordEvent & UE::Virtualization::GetAnalyticsRecordEvent()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204716)

Комментарий исходника

```
This event is used by the virtualization system to send analytics events. Telemetry systems that wish to process asset virtualization
events should register to this. Note that these events could be raised on different threads so the listener will need to be threadsafe.
```

<a id="sym-1233477"></a>

## UE::Virtualization::IVirtualizationSystem::IVirtualizationSystem

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 597 · prototype

```
UE::Virtualization::IVirtualizationSystem::IVirtualizationSystem()
```

Явное объявление · строки 597–597

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233478"></a>

## UE::Virtualization::IVirtualizationSystem::~IVirtualizationSystem

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 598 · prototype

```
UE::Virtualization::IVirtualizationSystem::~IVirtualizationSystem()
```

Явное объявление · строки 598–598

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233479"></a>

## UE::Virtualization::IVirtualizationSystem::Initialize

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 613 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::Initialize(const FInitParams & InitParams)
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233480"></a>

## UE::Virtualization::IVirtualizationSystem::IsInitialized

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 616 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::IsInitialized()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204717)

Комментарий исходника

```
Returns true if a virtualization system has been initialized and false if not
```

<a id="sym-1233481"></a>

## UE::Virtualization::IVirtualizationSystem::GetSystemName

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 619 · prototype

```
FName UE::Virtualization::IVirtualizationSystem::GetSystemName()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204718)

Комментарий исходника

```
Returns the name of the currently initialized system, will be NAME_None if initialization failed or the system is not enabled
```

<a id="sym-1233482"></a>

## UE::Virtualization::IVirtualizationSystem::Get

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 625 · prototype

```
IVirtualizationSystem & UE::Virtualization::IVirtualizationSystem::Get()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204719)

Комментарий исходника

```
Gain access to the current virtualization system active for the project. If the system has not yet been 
initialized then calling this method will initialize it.
```

<a id="sym-1233483"></a>

## UE::Virtualization::IVirtualizationSystem::IsEnabled

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 628 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::IsEnabled() const
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233484"></a>

## UE::Virtualization::IVirtualizationSystem::IsPushingEnabled

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 631 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::IsPushingEnabled(EStorageType StorageType) const
```

Явное объявление · строки 631–631

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233485"></a>

## UE::Virtualization::IVirtualizationSystem::FilterPayload

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 641 · prototype

```
EPayloadFilterReason UE::Virtualization::IVirtualizationSystem::FilterPayload(const UObject * Owner) const
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233486"></a>

## UE::Virtualization::IVirtualizationSystem::AllowSubmitIfVirtualizationFailed

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 654 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::AllowSubmitIfVirtualizationFailed() const
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233487"></a>

## UE::Virtualization::IVirtualizationSystem::PushData

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 669 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::PushData(TArrayView<FPushRequest> Requests,EStorageType StorageType)
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233488"></a>

## UE::Virtualization::IVirtualizationSystem::PushData

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 684 · function

```
bool UE::Virtualization::IVirtualizationSystem::PushData(FPushRequest Request,EStorageType StorageType)
```

AST · строки 684–687

```
686 Возвращает PushData(MakeArrayView(&Request, 1), StorageType)
```

<a id="sym-1233489"></a>

## UE::Virtualization::IVirtualizationSystem::PushData

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 705 · function

```
bool UE::Virtualization::IVirtualizationSystem::PushData(const FIoHash & Id,const FCompressedBuffer & Payload,const FString & Context,EStorageType StorageType)
```

AST · строки 705–709

```
707 Объявляет — FPushRequest Request(Id, Payload, Context);
708 Возвращает PushData(MakeArrayView(&Request, 1), StorageType)
```

<a id="sym-1233490"></a>

## UE::Virtualization::IVirtualizationSystem::PullData

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 717 · prototype

```
bool UE::Virtualization::IVirtualizationSystem::PullData(TArrayView<FPullRequest> Requests)
```

Явное объявление · строки 717–717

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233491"></a>

## UE::Virtualization::IVirtualizationSystem::PullData

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 726 · function

```
FCompressedBuffer UE::Virtualization::IVirtualizationSystem::PullData(const FIoHash & Id)
```

AST · строки 726–738

```
728 Объявляет — FPullRequest Request(Id);
730 Если (PullData(MakeArrayView(&Request, 1)))
732   Возвращает Request.GetPayload()
734 Иначе
736   Возвращает FCompressedBuffer()
```

<a id="sym-1233492"></a>

## UE::Virtualization::IVirtualizationSystem::PullData

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 747 · function

```
bool UE::Virtualization::IVirtualizationSystem::PullData(FPullRequest Request)
```

AST · строки 747–750

```
749 Возвращает PullData(MakeArrayView(&Request, 1))
```

<a id="sym-1233493"></a>

## UE::Virtualization::IVirtualizationSystem::QueryPayloadStatuses

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 763 · prototype

```
EQueryResult UE::Virtualization::IVirtualizationSystem::QueryPayloadStatuses(TArrayView<const FIoHash> Ids,EStorageType StorageType,TArray<EPayloadStatus> & OutStatuses)
```

Явное объявление · строки 763–763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233494"></a>

## UE::Virtualization::IVirtualizationSystem::TryVirtualizePackages

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 782 · prototype

```
FVirtualizationResult UE::Virtualization::IVirtualizationSystem::TryVirtualizePackages(TConstArrayView<FString> PackagePaths,EVirtualizationOptions Options)
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233495"></a>

## UE::Virtualization::IVirtualizationSystem::TryRehydratePackages

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 795 · prototype

```
FRehydrationResult UE::Virtualization::IVirtualizationSystem::TryRehydratePackages(TConstArrayView<FString> PackagePaths,ERehydrationOptions Options)
```

Явное объявление · строки 795–795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233496"></a>

## UE::Virtualization::IVirtualizationSystem::TryRehydratePackages

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 813 · prototype

```
ERehydrationResult UE::Virtualization::IVirtualizationSystem::TryRehydratePackages(TConstArrayView<FString> PackagePaths,uint64 PaddingAlignment,TArray<FText> & OutErrors,TArray<FSharedBuffer> & OutPackages,TArray<FRehydrationInfo> * OutInfo)
```

Явное объявление · строки 813–813

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233497"></a>

## UE::Virtualization::IVirtualizationSystem::DumpStats

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 816 · prototype

```
void UE::Virtualization::IVirtualizationSystem::DumpStats() const
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233498"></a>

## UE::Virtualization::IVirtualizationSystem::GetBackendStatistics

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 821 · prototype

```
TArray<FBackendStats> UE::Virtualization::IVirtualizationSystem::GetBackendStatistics() const
```

Явное объявление · строки 821–821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233499"></a>

## UE::Virtualization::IVirtualizationSystem::GetSystemStatistics

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 824 · prototype

```
FPayloadActivityInfo UE::Virtualization::IVirtualizationSystem::GetSystemStatistics() const
```

Явное объявление · строки 824–824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233500"></a>

## UE::Virtualization::IVirtualizationSystem::GatherAnalytics

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 827 · prototype

```
void UE::Virtualization::IVirtualizationSystem::GatherAnalytics(TArray<FAnalyticsEventAttribute> & Attributes) const
```

Явное объявление · строки 827–827

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233501"></a>

## UE::Virtualization::IVirtualizationSystem::GetNotificationEvent

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 844 · prototype

```
FOnNotification & UE::Virtualization::IVirtualizationSystem::GetNotificationEvent()
```

Явное объявление · строки 844–844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233502"></a>

## UE::Virtualization::Private::IVirtualizationSystemFactory::Create

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 858 · prototype

```
TUniquePtr<IVirtualizationSystem> UE::Virtualization::Private::IVirtualizationSystemFactory::Create()
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233503"></a>

## UE::Virtualization::Private::IVirtualizationSystemFactory::GetName

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 861 · prototype

```
FName UE::Virtualization::Private::IVirtualizationSystemFactory::GetName()
```

Явное объявление · строки 861–861

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233504"></a>

## UE::Virtualization::Experimental::IVirtualizationSourceControlUtilities::SyncPayloadSidecarFile

Source/Runtime/Core/Public/Virtualization/VirtualizationSystem.h, строка 907 · prototype

```
bool UE::Virtualization::Experimental::IVirtualizationSourceControlUtilities::SyncPayloadSidecarFile(const FPackagePath & PackagePath)
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1233505"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Virtualization/VirtualizationTypes.h, строка 85 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(EPayloadFilterReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1233506"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Virtualization/VirtualizationTypes.h, строка 95 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(EVirtualizationOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1233507"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Virtualization/VirtualizationTypes.h, строка 105 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(ERehydrationOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1233508"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Virtualization/VirtualizationTypes.h, строка 116 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(EInitializationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1233509"></a>

## FWindowsErrorOutputDevice::FWindowsErrorOutputDevice

Source/Runtime/Core/Public/Windows/WindowsErrorOutputDevice.h, строка 13 · prototype

```
FWindowsErrorOutputDevice::FWindowsErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204754)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1233510"></a>

## FWindowsErrorOutputDevice::Serialize

Source/Runtime/Core/Public/Windows/WindowsErrorOutputDevice.h, строка 21 · prototype

```
void FWindowsErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204755)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1233511"></a>

## FWindowsErrorOutputDevice::HandleError

Source/Runtime/Core/Public/Windows/WindowsErrorOutputDevice.h, строка 27 · prototype

```
void FWindowsErrorOutputDevice::HandleError()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204756)

Комментарий исходника

```
Error handling function that is being called from within the system wide global
error handler, e.g. using structured exception handling on the PC.
```

<a id="sym-1233512"></a>

## FWindowsErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/Core/Public/Windows/WindowsErrorOutputDevice.h, строка 33 · prototype

```
void FWindowsErrorOutputDevice::HandleErrorRestoreUI()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204757)

Комментарий исходника

```
Callback to allow FWindowsApplicationErrorOutputDevice to restore the UI.
```

<a id="sym-1233513"></a>

## FWindowsEventLogOutputDevice::FWindowsEventLogOutputDevice

Source/Runtime/Core/Public/Windows/WindowsEventLogOutputDevice.h, строка 24 · prototype

```
FWindowsEventLogOutputDevice::FWindowsEventLogOutputDevice()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204765)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1233514"></a>

## FWindowsEventLogOutputDevice::~FWindowsEventLogOutputDevice

Source/Runtime/Core/Public/Windows/WindowsEventLogOutputDevice.h, строка 27 · prototype

```
FWindowsEventLogOutputDevice::~FWindowsEventLogOutputDevice()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204766)

Комментарий исходника

```
Destructor that cleans up any remaining resources
```

<a id="sym-1233515"></a>

## FWindowsEventLogOutputDevice::Serialize

Source/Runtime/Core/Public/Windows/WindowsEventLogOutputDevice.h, строка 29 · prototype

```
void FWindowsEventLogOutputDevice::Serialize(const TCHAR * Buffer,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204767)

<a id="sym-1233516"></a>

## FWindowsEventLogOutputDevice::Flush

Source/Runtime/Core/Public/Windows/WindowsEventLogOutputDevice.h, строка 32 · prototype

```
void FWindowsEventLogOutputDevice::Flush(void)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204768)

Комментарий исходника

```
Does nothing
```

<a id="sym-1233517"></a>

## FWindowsEventLogOutputDevice::TearDown

Source/Runtime/Core/Public/Windows/WindowsEventLogOutputDevice.h, строка 37 · prototype

```
void FWindowsEventLogOutputDevice::TearDown(void)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204769)

Комментарий исходника

```
Closes any event log handles that are open
```

<a id="sym-1233518"></a>

## FWindowsPlatformAffinity::GetRenderingThreadPriority

Source/Runtime/Core/Public/Windows/WindowsPlatformAffinity.h, строка 10 · function

```
EThreadPriority FWindowsPlatformAffinity::GetRenderingThreadPriority()
```

AST · строки 10–13

```
12 Возвращает TPri_AboveNormal
```

<a id="sym-1233519"></a>

## FWindowsPlatformAffinity::GetRHIThreadPriority

Source/Runtime/Core/Public/Windows/WindowsPlatformAffinity.h, строка 15 · function

```
EThreadPriority FWindowsPlatformAffinity::GetRHIThreadPriority()
```

AST · строки 15–18

```
17 Возвращает TPri_AboveNormal
```

<a id="sym-1233520"></a>

## FWindowsPlatformAffinity::GetGameThreadPriority

Source/Runtime/Core/Public/Windows/WindowsPlatformAffinity.h, строка 20 · function

```
EThreadPriority FWindowsPlatformAffinity::GetGameThreadPriority()
```

AST · строки 20–23

```
22 Возвращает TPri_AboveNormal
```

<a id="sym-1233521"></a>

## FWindowsPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 34 · function

```
int8 FWindowsPlatformAtomics::InterlockedIncrement(volatile int8 * Value)
```

AST · строки 34–37

```
36 Возвращает (int8)::_InterlockedExchangeAdd8((char*)Value, 1) + 1
```

<a id="sym-1233522"></a>

## FWindowsPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 39 · function

```
int16 FWindowsPlatformAtomics::InterlockedIncrement(volatile int16 * Value)
```

AST · строки 39–42

```
41 Возвращает (int16)::_InterlockedIncrement16((short*)Value)
```

<a id="sym-1233523"></a>

## FWindowsPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 44 · function

```
int32 FWindowsPlatformAtomics::InterlockedIncrement(volatile int32 * Value)
```

AST · строки 44–47

```
46 Возвращает (int32)::_InterlockedIncrement((long*)Value)
```

<a id="sym-1233524"></a>

## FWindowsPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 49 · function

```
int64 FWindowsPlatformAtomics::InterlockedIncrement(volatile int64 * Value)
```

AST · строки 49–52

```
51 Возвращает (int64)::_InterlockedIncrement64((long long*)Value)
```

<a id="sym-1233525"></a>

## FWindowsPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 54 · function

```
int8 FWindowsPlatformAtomics::InterlockedDecrement(volatile int8 * Value)
```

AST · строки 54–57

```
56 Возвращает (int8)::_InterlockedExchangeAdd8((char*)Value, -1) - 1
```

<a id="sym-1233526"></a>

## FWindowsPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 59 · function

```
int16 FWindowsPlatformAtomics::InterlockedDecrement(volatile int16 * Value)
```

AST · строки 59–62

```
61 Возвращает (int16)::_InterlockedDecrement16((short*)Value)
```

<a id="sym-1233527"></a>

## FWindowsPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 64 · function

```
int32 FWindowsPlatformAtomics::InterlockedDecrement(volatile int32 * Value)
```

AST · строки 64–67

```
66 Возвращает (int32)::_InterlockedDecrement((long*)Value)
```

<a id="sym-1233528"></a>

## FWindowsPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 69 · function

```
int64 FWindowsPlatformAtomics::InterlockedDecrement(volatile int64 * Value)
```

AST · строки 69–72

```
71 Возвращает (int64)::_InterlockedDecrement64((long long*)Value)
```

<a id="sym-1233529"></a>

## FWindowsPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 74 · function

```
int8 FWindowsPlatformAtomics::InterlockedAdd(volatile int8 * Value,int8 Amount)
```

AST · строки 74–77

```
76 Возвращает (int8)::_InterlockedExchangeAdd8((char*)Value, (char)Amount)
```

<a id="sym-1233530"></a>

## FWindowsPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 79 · function

```
int16 FWindowsPlatformAtomics::InterlockedAdd(volatile int16 * Value,int16 Amount)
```

AST · строки 79–82

```
81 Возвращает (int16)::_InterlockedExchangeAdd16((short*)Value, (short)Amount)
```

<a id="sym-1233531"></a>

## FWindowsPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 84 · function

```
int32 FWindowsPlatformAtomics::InterlockedAdd(volatile int32 * Value,int32 Amount)
```

AST · строки 84–87

```
86 Возвращает (int32)::_InterlockedExchangeAdd((long*)Value, (long)Amount)
```

<a id="sym-1233532"></a>

## FWindowsPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 89 · function

```
int64 FWindowsPlatformAtomics::InterlockedAdd(volatile int64 * Value,int64 Amount)
```

AST · строки 89–92

```
91 Возвращает (int64)::_InterlockedExchangeAdd64((int64*)Value, (int64)Amount)
```

<a id="sym-1233533"></a>

## FWindowsPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 94 · function

```
int8 FWindowsPlatformAtomics::InterlockedExchange(volatile int8 * Value,int8 Exchange)
```

AST · строки 94–97

```
96 Возвращает (int8)::_InterlockedExchange8((char*)Value, (char)Exchange)
```

<a id="sym-1233534"></a>

## FWindowsPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 99 · function

```
int16 FWindowsPlatformAtomics::InterlockedExchange(volatile int16 * Value,int16 Exchange)
```

AST · строки 99–102

```
101 Возвращает (int16)::_InterlockedExchange16((short*)Value, (short)Exchange)
```

<a id="sym-1233535"></a>

## FWindowsPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 104 · function

```
int32 FWindowsPlatformAtomics::InterlockedExchange(volatile int32 * Value,int32 Exchange)
```

AST · строки 104–107

```
106 Возвращает (int32)::_InterlockedExchange((long*)Value, (long)Exchange)
```

<a id="sym-1233536"></a>

## FWindowsPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 109 · function

```
int64 FWindowsPlatformAtomics::InterlockedExchange(volatile int64 * Value,int64 Exchange)
```

AST · строки 109–112

```
111 Возвращает (int64)::_InterlockedExchange64((long long*)Value, (long long)Exchange)
```

<a id="sym-1233537"></a>

## FWindowsPlatformAtomics::InterlockedExchangePtr

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 114 · function

```
void * FWindowsPlatformAtomics::InterlockedExchangePtr(void * volatile * Dest,void * Exchange)
```

AST · строки 114–124

```
116 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
117   Если (IsAligned(Dest, alignof(void*)) == false)
119     Вызывает HandleAtomicsFailure(TEXT("InterlockedExchangePointer requires Dest pointer to be aligned to %d bytes"), (int)alignof(void*))
123 Возвращает ::_InterlockedExchangePointer(Dest, Exchange)
```

<a id="sym-1233538"></a>

## FWindowsPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 126 · function

```
int8 FWindowsPlatformAtomics::InterlockedCompareExchange(volatile int8 * Dest,int8 Exchange,int8 Comparand)
```

AST · строки 126–129

```
128 Возвращает (int8)::_InterlockedCompareExchange8((char*)Dest, (char)Exchange, (char)Comparand)
```

<a id="sym-1233539"></a>

## FWindowsPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 131 · function

```
int16 FWindowsPlatformAtomics::InterlockedCompareExchange(volatile int16 * Dest,int16 Exchange,int16 Comparand)
```

AST · строки 131–134

```
133 Возвращает (int16)::_InterlockedCompareExchange16((short*)Dest, (short)Exchange, (short)Comparand)
```

<a id="sym-1233540"></a>

## FWindowsPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 136 · function

```
int32 FWindowsPlatformAtomics::InterlockedCompareExchange(volatile int32 * Dest,int32 Exchange,int32 Comparand)
```

AST · строки 136–139

```
138 Возвращает (int32)::_InterlockedCompareExchange((long*)Dest, (long)Exchange, (long)Comparand)
```

<a id="sym-1233541"></a>

## FWindowsPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 141 · function

```
int64 FWindowsPlatformAtomics::InterlockedCompareExchange(volatile int64 * Dest,int64 Exchange,int64 Comparand)
```

AST · строки 141–151

```
143 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
144   Если (IsAligned(Dest, alignof(int64)) == false)
146     Вызывает HandleAtomicsFailure(TEXT("InterlockedCompareExchange int64 requires Dest pointer to be aligned to %d bytes"), (int)alignof(int64))
150 Возвращает (int64)::_InterlockedCompareExchange64(Dest, Exchange, Comparand)
```

<a id="sym-1233542"></a>

## FWindowsPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 153 · function

```
int8 FWindowsPlatformAtomics::InterlockedAnd(volatile int8 * Value,const int8 AndValue)
```

AST · строки 153–156

```
155 Возвращает (int8)::_InterlockedAnd8((volatile char*)Value, (char)AndValue)
```

<a id="sym-1233543"></a>

## FWindowsPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 158 · function

```
int16 FWindowsPlatformAtomics::InterlockedAnd(volatile int16 * Value,const int16 AndValue)
```

AST · строки 158–161

```
160 Возвращает (int16)::_InterlockedAnd16((volatile short*)Value, (short)AndValue)
```

<a id="sym-1233544"></a>

## FWindowsPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 163 · function

```
int32 FWindowsPlatformAtomics::InterlockedAnd(volatile int32 * Value,const int32 AndValue)
```

AST · строки 163–166

```
165 Возвращает (int32)::_InterlockedAnd((volatile long*)Value, (long)AndValue)
```

<a id="sym-1233545"></a>

## FWindowsPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 168 · function

```
int64 FWindowsPlatformAtomics::InterlockedAnd(volatile int64 * Value,const int64 AndValue)
```

AST · строки 168–171

```
170 Возвращает (int64)::_InterlockedAnd64((volatile long long*)Value, (long long)AndValue)
```

<a id="sym-1233546"></a>

## FWindowsPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 173 · function

```
int8 FWindowsPlatformAtomics::InterlockedOr(volatile int8 * Value,const int8 OrValue)
```

AST · строки 173–176

```
175 Возвращает (int8)::_InterlockedOr8((volatile char*)Value, (char)OrValue)
```

<a id="sym-1233547"></a>

## FWindowsPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 178 · function

```
int16 FWindowsPlatformAtomics::InterlockedOr(volatile int16 * Value,const int16 OrValue)
```

AST · строки 178–181

```
180 Возвращает (int16)::_InterlockedOr16((volatile short*)Value, (short)OrValue)
```

<a id="sym-1233548"></a>

## FWindowsPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 183 · function

```
int32 FWindowsPlatformAtomics::InterlockedOr(volatile int32 * Value,const int32 OrValue)
```

AST · строки 183–186

```
185 Возвращает (int32)::_InterlockedOr((volatile long*)Value, (long)OrValue)
```

<a id="sym-1233549"></a>

## FWindowsPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 188 · function

```
int64 FWindowsPlatformAtomics::InterlockedOr(volatile int64 * Value,const int64 OrValue)
```

AST · строки 188–191

```
190 Возвращает (int64)::_InterlockedOr64((volatile long long*)Value, (long long)OrValue)
```

<a id="sym-1233550"></a>

## FWindowsPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 193 · function

```
int8 FWindowsPlatformAtomics::InterlockedXor(volatile int8 * Value,const int8 XorValue)
```

AST · строки 193–196

```
195 Возвращает (int8)::_InterlockedXor8((volatile char*)Value, (char)XorValue)
```

<a id="sym-1233551"></a>

## FWindowsPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 198 · function

```
int16 FWindowsPlatformAtomics::InterlockedXor(volatile int16 * Value,const int16 XorValue)
```

AST · строки 198–201

```
200 Возвращает (int16)::_InterlockedXor16((volatile short*)Value, (short)XorValue)
```

<a id="sym-1233552"></a>

## FWindowsPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 203 · function

```
int32 FWindowsPlatformAtomics::InterlockedXor(volatile int32 * Value,const int32 XorValue)
```

AST · строки 203–206

```
205 Возвращает (int32)::_InterlockedXor((volatile long*)Value, (int32)XorValue)
```

<a id="sym-1233553"></a>

## FWindowsPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 208 · function

```
int64 FWindowsPlatformAtomics::InterlockedXor(volatile int64 * Value,const int64 XorValue)
```

AST · строки 208–211

```
210 Возвращает (int64)::_InterlockedXor64((volatile long long*)Value, (long long)XorValue)
```

<a id="sym-1233554"></a>

## FWindowsPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 213 · function

```
int8 FWindowsPlatformAtomics::AtomicRead(volatile const int8 * Src)
```

AST · строки 213–216

```
215 Возвращает ((std::atomic<int8>*)(Src))->load()
```

<a id="sym-1233555"></a>

## FWindowsPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 218 · function

```
int16 FWindowsPlatformAtomics::AtomicRead(volatile const int16 * Src)
```

AST · строки 218–221

```
220 Возвращает ((std::atomic<int16>*)(Src))->load()
```

<a id="sym-1233556"></a>

## FWindowsPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 223 · function

```
int32 FWindowsPlatformAtomics::AtomicRead(volatile const int32 * Src)
```

AST · строки 223–226

```
225 Возвращает ((std::atomic<int32>*)(Src))->load()
```

<a id="sym-1233557"></a>

## FWindowsPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 228 · function

```
int64 FWindowsPlatformAtomics::AtomicRead(volatile const int64 * Src)
```

AST · строки 228–231

```
230 Возвращает ((std::atomic<int64>*)(Src))->load()
```

<a id="sym-1233558"></a>

## FWindowsPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 233 · function

```
int8 FWindowsPlatformAtomics::AtomicRead_Relaxed(volatile const int8 * Src)
```

AST · строки 233–236

```
235 Возвращает ((std::atomic<int8>*)(Src))->load(std::memory_order_relaxed)
```

<a id="sym-1233559"></a>

## FWindowsPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 238 · function

```
int16 FWindowsPlatformAtomics::AtomicRead_Relaxed(volatile const int16 * Src)
```

AST · строки 238–241

```
240 Возвращает ((std::atomic<int16>*)(Src))->load(std::memory_order_relaxed)
```

<a id="sym-1233560"></a>

## FWindowsPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 243 · function

```
int32 FWindowsPlatformAtomics::AtomicRead_Relaxed(volatile const int32 * Src)
```

AST · строки 243–246

```
245 Возвращает ((std::atomic<int32>*)(Src))->load(std::memory_order_relaxed)
```

<a id="sym-1233561"></a>

## FWindowsPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 248 · function

```
int64 FWindowsPlatformAtomics::AtomicRead_Relaxed(volatile const int64 * Src)
```

AST · строки 248–251

```
250 Возвращает ((std::atomic<int64>*)(Src))->load(std::memory_order_relaxed)
```

<a id="sym-1233562"></a>

## FWindowsPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 253 · function

```
void FWindowsPlatformAtomics::AtomicStore(volatile int8 * Src,int8 Val)
```

AST · строки 253–256

```
255 Вызывает ((std::atomic<int8>*)(Src))->store(Val)
```

<a id="sym-1233563"></a>

## FWindowsPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 258 · function

```
void FWindowsPlatformAtomics::AtomicStore(volatile int16 * Src,int16 Val)
```

AST · строки 258–261

```
260 Вызывает ((std::atomic<int16>*)(Src))->store(Val)
```

<a id="sym-1233564"></a>

## FWindowsPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 263 · function

```
void FWindowsPlatformAtomics::AtomicStore(volatile int32 * Src,int32 Val)
```

AST · строки 263–266

```
265 Вызывает ((std::atomic<int32>*)(Src))->store(Val)
```

<a id="sym-1233565"></a>

## FWindowsPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 268 · function

```
void FWindowsPlatformAtomics::AtomicStore(volatile int64 * Src,int64 Val)
```

AST · строки 268–271

```
270 Вызывает ((std::atomic<int64>*)(Src))->store(Val)
```

<a id="sym-1233566"></a>

## FWindowsPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 273 · function

```
void FWindowsPlatformAtomics::AtomicStore_Relaxed(volatile int8 * Src,int8 Val)
```

AST · строки 273–276

```
275 Вызывает ((std::atomic<int8>*)(Src))->store(Val, std::memory_order_relaxed)
```

<a id="sym-1233567"></a>

## FWindowsPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 278 · function

```
void FWindowsPlatformAtomics::AtomicStore_Relaxed(volatile int16 * Src,int16 Val)
```

AST · строки 278–281

```
280 Вызывает ((std::atomic<int16>*)(Src))->store(Val, std::memory_order_relaxed)
```

<a id="sym-1233568"></a>

## FWindowsPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 283 · function

```
void FWindowsPlatformAtomics::AtomicStore_Relaxed(volatile int32 * Src,int32 Val)
```

AST · строки 283–286

```
285 Вызывает ((std::atomic<int32>*)(Src))->store(Val, std::memory_order_relaxed)
```

<a id="sym-1233569"></a>

## FWindowsPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 288 · function

```
void FWindowsPlatformAtomics::AtomicStore_Relaxed(volatile int64 * Src,int64 Val)
```

AST · строки 288–291

```
290 Вызывает ((std::atomic<int64>*)(Src))->store(Val, std::memory_order_relaxed)
```

<a id="sym-1233570"></a>

## FWindowsPlatformAtomics::InterlockedCompareExchange128

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 304 · function

```
bool FWindowsPlatformAtomics::InterlockedCompareExchange128(volatile FInt128 * Dest,const FInt128 & Exchange,FInt128 * Comparand)
```

AST · строки 304–318

```
306 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
307   Если (IsAligned(Dest,16) == false)
309     Вызывает HandleAtomicsFailure(TEXT("InterlockedCompareExchange128 requires Dest pointer to be aligned to 16 bytes") )
311   Если (IsAligned(Comparand,16) == false)
313     Вызывает HandleAtomicsFailure(TEXT("InterlockedCompareExchange128 requires Comparand pointer to be aligned to 16 bytes") )
317 Возвращает ::_InterlockedCompareExchange128((int64 volatile *)Dest, Exchange.High, Exchange.Low, (int64*)Comparand) == 1
```

<a id="sym-1233571"></a>

## FWindowsPlatformAtomics::AtomicRead128

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 322 · function

```
void FWindowsPlatformAtomics::AtomicRead128(const volatile FInt128 * Src,FInt128 * OutResult)
```

AST · строки 322–329

```
324 Объявляет — FInt128 Zero;
325 Записывает в Zero.High значение 0
326 Записывает в Zero.Low значение 0
327 Записывает в *OutResult значение Zero
328 Вызывает InterlockedCompareExchange128((FInt128*)Src, Zero, OutResult)
```

<a id="sym-1233572"></a>

## FWindowsPlatformAtomics::InterlockedCompareExchangePointer

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 333 · function

```
void * FWindowsPlatformAtomics::InterlockedCompareExchangePointer(void * volatile * Dest,void * Exchange,void * Comparand)
```

AST · строки 333–343

```
335 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
336   Если (IsAligned(Dest, alignof(void*)) == false)
338     Вызывает HandleAtomicsFailure(TEXT("InterlockedCompareExchangePointer requires Dest pointer to be aligned to %d bytes"), (int)alignof(void*))
342 Возвращает ::_InterlockedCompareExchangePointer(Dest, Exchange, Comparand)
```

<a id="sym-1233573"></a>

## FWindowsPlatformAtomics::CanUseCompareExchange128

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 349 · function

```
bool FWindowsPlatformAtomics::CanUseCompareExchange128()
```

AST · строки 349–352

```
351 Возвращает !!Windows::IsProcessorFeaturePresent( WINDOWS_PF_COMPARE_EXCHANGE128 )
```

<a id="sym-1233574"></a>

## FWindowsPlatformAtomics::HandleAtomicsFailure

Source/Runtime/Core/Public/Windows/WindowsPlatformAtomics.h, строка 362 · prototype

```
void FWindowsPlatformAtomics::HandleAtomicsFailure(const TCHAR * InFormat,...)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204770)

Комментарий исходника

```
Handles atomics function failure.

Since 'check' has not yet been declared here we need to call external function to use it.

@param InFormat - The string format string.
```

<a id="sym-1233575"></a>

## FWindowsPlatformCrashContext::FWindowsPlatformCrashContext

Source/Runtime/Core/Public/Windows/WindowsPlatformCrashContext.h, строка 11 · function

```
FWindowsPlatformCrashContext::FWindowsPlatformCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 11–14

```
12 Инициализирует — : FMicrosoftPlatformCrashContext(InType, InErrorMessage)
13 Пустое тело функции.
```

<a id="sym-1233576"></a>

## FWindowsPlatformCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Public/Windows/WindowsPlatformCrashContext.h, строка 17 · prototype

```
void FWindowsPlatformCrashContext::AddPlatformSpecificProperties() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204780)

<a id="sym-1233577"></a>

## FWindowsPlatformCrashContext::CopyPlatformSpecificFiles

Source/Runtime/Core/Public/Windows/WindowsPlatformCrashContext.h, строка 18 · prototype

```
void FWindowsPlatformCrashContext::CopyPlatformSpecificFiles(const TCHAR * OutputDirectory,void * Context)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204781)

<a id="sym-1233578"></a>

## FWindowsPlatformCrashContext::AddOptionalAttachment

Source/Runtime/Core/Public/Windows/WindowsPlatformCrashContext.h, строка 24 · prototype

```
void FWindowsPlatformCrashContext::AddOptionalAttachment(const FString & OptionalAttachmentFilepath)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204776)

Комментарий исходника

```
Windows crash contexts support "optional attachments", which are
extra files copied into a subdirectory within the main crash report folder.
Optional attachments are specifically distinguished from other attachments
as they will not be uploaded by the crash report client by default.
```

<a id="sym-1233579"></a>

## FWindowsPlatformCrashContext::CopyOptionalAttachments

Source/Runtime/Core/Public/Windows/WindowsPlatformCrashContext.h, строка 27 · prototype

```
void FWindowsPlatformCrashContext::CopyOptionalAttachments(const TCHAR * BaseOutputDirectory) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204777)

<a id="sym-1233580"></a>

## FWindowsPlatformCrashContext::WriteOptionalAttachmentsXML

Source/Runtime/Core/Public/Windows/WindowsPlatformCrashContext.h, строка 28 · prototype

```
void FWindowsPlatformCrashContext::WriteOptionalAttachmentsXML(const FString & Filepath) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204778)

<a id="sym-1233581"></a>

## FPlatformMemoryStats::FPlatformMemoryStats

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 22 · function

```
FPlatformMemoryStats::FPlatformMemoryStats()
```

AST · строки 22–26

```
23 Инициализирует — : FGenericPlatformMemoryStats() , WindowsSpecificMemoryStat(0) , MemoryPressureStatus(EMemoryPressureStatus::Unknown)
26 Пустое тело функции.
```

<a id="sym-1233582"></a>

## FPlatformMemoryStats::GetMemoryPressureStatus

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 28 · function

```
EMemoryPressureStatus FPlatformMemoryStats::GetMemoryPressureStatus() const
```

AST · строки 28–31

```
30 Возвращает MemoryPressureStatus
```

<a id="sym-1233583"></a>

## FWindowsPlatformMemory::FWindowsSharedMemoryRegion::GetMapping

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 67 · function

```
Windows::HANDLE FWindowsPlatformMemory::FWindowsSharedMemoryRegion::GetMapping() const
```

AST · строки 67–67

```
67 Возвращает Mapping
```

<a id="sym-1233584"></a>

## FWindowsPlatformMemory::FWindowsSharedMemoryRegion::FWindowsSharedMemoryRegion

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 69 · function

```
FWindowsPlatformMemory::FWindowsSharedMemoryRegion::FWindowsSharedMemoryRegion(const FString & InName,uint32 InAccessMode,void * InAddress,SIZE_T InSize,Windows::HANDLE InMapping)
```

AST · строки 69–72

```
70 Инициализирует — : FSharedMemoryRegion(InName, InAccessMode, InAddress, InSize) , Mapping(InMapping)
72 Пустое тело функции.
```

<a id="sym-1233585"></a>

## FWindowsPlatformMemory::Init

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 81 · prototype

```
void FWindowsPlatformMemory::Init()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204992)

Комментарий исходника

```
~ Begin FGenericPlatformMemory Interface
```

<a id="sym-1233586"></a>

## FWindowsPlatformMemory::GetBackMemoryPoolSize

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 82 · function

```
uint32 FWindowsPlatformMemory::GetBackMemoryPoolSize()
```

AST · строки 82–92

```
91 Возвращает 32 * 1024 * 1024
```

<a id="sym-1233587"></a>

## FWindowsPlatformMemory::BaseAllocator

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 94 · prototype

```
class:FMalloc * FWindowsPlatformMemory::BaseAllocator()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204993)

<a id="sym-1233588"></a>

## FWindowsPlatformMemory::GetStats

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 95 · prototype

```
FPlatformMemoryStats FWindowsPlatformMemory::GetStats()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204995)

<a id="sym-1233589"></a>

## FWindowsPlatformMemory::GetStatsForMallocProfiler

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 96 · prototype

```
void FWindowsPlatformMemory::GetStatsForMallocProfiler(FGenericMemoryStats & out_Stats)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204996)

<a id="sym-1233590"></a>

## FWindowsPlatformMemory::GetConstants

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 97 · prototype

```
const FPlatformMemoryConstants & FWindowsPlatformMemory::GetConstants()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204997)

<a id="sym-1233591"></a>

## FWindowsPlatformMemory::PageProtect

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 98 · prototype

```
bool FWindowsPlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204998)

<a id="sym-1233592"></a>

## FWindowsPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 99 · prototype

```
void * FWindowsPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204999)

<a id="sym-1233593"></a>

## FWindowsPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 100 · prototype

```
void FWindowsPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1205000)

<a id="sym-1233594"></a>

## FWindowsPlatformMemory::MiMallocInit

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 101 · prototype

```
void FWindowsPlatformMemory::MiMallocInit()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205020)

<a id="sym-1233595"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 107 · function

```
FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1233596"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 111 · function

```
FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(void * InPtr,uint32 InVMSizeDivVirtualSizeAlignment)
```

AST · строки 111–114

```
112 Инициализирует — : FBasicVirtualMemoryBlock(InPtr, InVMSizeDivVirtualSizeAlignment)
113 Пустое тело функции.
```

<a id="sym-1233597"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 115 · prototype

```
FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233598"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::operator =

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 116 · prototype

```
FPlatformVirtualMemoryBlock & FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::operator =(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1233599"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 118 · prototype

```
void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205005)

<a id="sym-1233600"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 119 · prototype

```
void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205006)

<a id="sym-1233601"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 120 · prototype

```
void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205004)

<a id="sym-1233602"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 122 · function

```
UE_FORCEINLINE_HINT void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 122–125

```
124 Вызывает Commit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1233603"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 127 · function

```
UE_FORCEINLINE_HINT void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 127–130

```
129 Вызывает Decommit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1233604"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 132 · function

```
UE_FORCEINLINE_HINT void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Commit()
```

AST · строки 132–135

```
134 Вызывает Commit(0, GetActualSize())
```

<a id="sym-1233605"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 137 · function

```
UE_FORCEINLINE_HINT void FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::Decommit()
```

AST · строки 137–140

```
139 Вызывает Decommit(0, GetActualSize())
```

<a id="sym-1233606"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 142 · function

```
UE_FORCEINLINE_HINT size_t FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize() const
```

AST · строки 142–145

```
144 Возвращает VMSizeDivVirtualSizeAlignment * GetVirtualSizeAlignment()
```

<a id="sym-1233607"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 147 · prototype

```
FPlatformVirtualMemoryBlock FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t Size,size_t InAlignment=FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment ())
```

[Разбор связанной реализации](symbols-1206.md#sym-1205003)

<a id="sym-1233608"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 148 · prototype

```
size_t FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205002)

<a id="sym-1233609"></a>

## FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 149 · prototype

```
size_t FWindowsPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205001)

<a id="sym-1233610"></a>

## FWindowsPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 152 · prototype

```
FSharedMemoryRegion * FWindowsPlatformMemory::MapNamedSharedMemoryRegion(const FString & InName,bool bCreate,uint32 AccessMode,SIZE_T Size,const void * pSecurityAttributes=nullptr)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205007)

<a id="sym-1233611"></a>

## FWindowsPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 153 · prototype

```
bool FWindowsPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205008)

<a id="sym-1233612"></a>

## FWindowsPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 154 · prototype

```
bool FWindowsPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205012)

<a id="sym-1233613"></a>

## FWindowsPlatformMemory::InternalUpdateStats

Source/Runtime/Core/Public/Windows/WindowsPlatformMemory.h, строка 158 · prototype

```
void FWindowsPlatformMemory::InternalUpdateStats(const FPlatformMemoryStats & MemoryStats)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205009)

<a id="sym-1233614"></a>

## FWindowsOSVersionHelper::GetOSVersions

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 27 · prototype

```
int32 FWindowsOSVersionHelper::GetOSVersions(FString & OutOSVersion,FString & OutOSSubVersion)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205022)

<a id="sym-1233615"></a>

## LexToString

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 60 · prototype

```
const TCHAR * LexToString(EStorageDeviceType StorageType)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205033)

<a id="sym-1233616"></a>

## LexToString

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 94 · prototype

```
const TCHAR * LexToString(ETDRLevel TDRLevel)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205034)

<a id="sym-1233617"></a>

## FWindowsPlatformMisc::PlatformPreInit

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 116 · prototype

```
void FWindowsPlatformMisc::PlatformPreInit()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205039)

<a id="sym-1233618"></a>

## FWindowsPlatformMisc::PlatformInit

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 117 · prototype

```
void FWindowsPlatformMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205040)

<a id="sym-1233619"></a>

## FWindowsPlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 118 · prototype

```
void FWindowsPlatformMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205041)

<a id="sym-1233620"></a>

## FWindowsPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 119 · prototype

```
void FWindowsPlatformMisc::SetGracefulTerminationHandler()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205043)

<a id="sym-1233621"></a>

## FWindowsPlatformMisc::CallGracefulTerminationHandler

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 120 · prototype

```
void FWindowsPlatformMisc::CallGracefulTerminationHandler()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205044)

<a id="sym-1233622"></a>

## FWindowsPlatformMisc::GetCrashHandlingType

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 121 · prototype

```
ECrashHandlingType FWindowsPlatformMisc::GetCrashHandlingType()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205045)

<a id="sym-1233623"></a>

## FWindowsPlatformMisc::SetCrashHandlingType

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 122 · prototype

```
ECrashHandlingType FWindowsPlatformMisc::SetCrashHandlingType(ECrashHandlingType)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205046)

<a id="sym-1233624"></a>

## FWindowsPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 123 · prototype

```
int32 FWindowsPlatformMisc::GetMaxPathLength()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205047)

<a id="sym-1233625"></a>

## FWindowsPlatformMisc::GetExternalAppMaxPathLength

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 124 · prototype

```
int32 FWindowsPlatformMisc::GetExternalAppMaxPathLength()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205049)

<a id="sym-1233626"></a>

## FWindowsPlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 126 · prototype

```
FString FWindowsPlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205050)

<a id="sym-1233627"></a>

## FWindowsPlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 127 · prototype

```
void FWindowsPlatformMisc::SetEnvironmentVar(const TCHAR * VariableName,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205051)

<a id="sym-1233628"></a>

## FWindowsPlatformMisc::GetMacAddress

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 129 · prototype

```
TArray<uint8> FWindowsPlatformMisc::GetMacAddress()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205052)

<a id="sym-1233629"></a>

## FWindowsPlatformMisc::SubmitErrorReport

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 130 · prototype

```
void FWindowsPlatformMisc::SubmitErrorReport(const TCHAR * InErrorHist,EErrorReportMode::Type InMode)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205054)

<a id="sym-1233630"></a>

## FWindowsPlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 133 · prototype

```
bool FWindowsPlatformMisc::IsDebuggerPresent()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205055)

<a id="sym-1233631"></a>

## FWindowsPlatformMisc::GetProcessDiagnostics

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 134 · prototype

```
EProcessDiagnosticFlags FWindowsPlatformMisc::GetProcessDiagnostics()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205056)

<a id="sym-1233632"></a>

## FWindowsPlatformMisc::MemoryBarrier

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 137 · function

```
void FWindowsPlatformMisc::MemoryBarrier()
```

AST · строки 137–144

```
139 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
140   Вызывает _mm_sfence()
141   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
142     Вызывает __dmb(_ARM64_BARRIER_SY)
```

<a id="sym-1233633"></a>

## FWindowsPlatformMisc::AsymmetricThreadFenceHeavy

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 146 · prototype

```
void FWindowsPlatformMisc::AsymmetricThreadFenceHeavy()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205058)

<a id="sym-1233634"></a>

## FWindowsPlatformMisc::AsymmetricThreadFenceLight

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 148 · function

```
UE_FORCEINLINE_HINT void FWindowsPlatformMisc::AsymmetricThreadFenceLight()
```

Передаёт управление _ReadWriteBarrier без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает _ReadWriteBarrier()
```

<a id="sym-1233635"></a>

## FWindowsPlatformMisc::IsRemoteSession

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 153 · prototype

```
bool FWindowsPlatformMisc::IsRemoteSession()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205059)

<a id="sym-1233636"></a>

## FWindowsPlatformMisc::SetUTF8Output

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 155 · prototype

```
void FWindowsPlatformMisc::SetUTF8Output()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205060)

<a id="sym-1233637"></a>

## FWindowsPlatformMisc::LocalPrint

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 156 · prototype

```
void FWindowsPlatformMisc::LocalPrint(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205061)

<a id="sym-1233638"></a>

## FWindowsPlatformMisc::IsLocalPrintThreadSafe

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 158 · function

```
bool FWindowsPlatformMisc::IsLocalPrintThreadSafe()
```

Возвращает результат IsDebuggerPresent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–164

```
163 Возвращает IsDebuggerPresent()
```

<a id="sym-1233639"></a>

## FWindowsPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 166 · prototype

```
void FWindowsPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205063)

<a id="sym-1233640"></a>

## FWindowsPlatformMisc::RequestExit

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 167 · prototype

```
void FWindowsPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205062)

<a id="sym-1233641"></a>

## FWindowsPlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 168 · prototype

```
const TCHAR * FWindowsPlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205064)

<a id="sym-1233642"></a>

## FWindowsPlatformMisc::CreateGuid

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 169 · prototype

```
void FWindowsPlatformMisc::CreateGuid(struct FGuid & Result)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205065)

<a id="sym-1233643"></a>

## FWindowsPlatformMisc::MessageBoxExt

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 170 · prototype

```
EAppReturnType::Type FWindowsPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205080)

<a id="sym-1233644"></a>

## FWindowsPlatformMisc::CommandLineCommands

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 171 · prototype

```
bool FWindowsPlatformMisc::CommandLineCommands()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205085)

<a id="sym-1233645"></a>

## FWindowsPlatformMisc::IsValidAbsolutePathFormat

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 172 · prototype

```
bool FWindowsPlatformMisc::IsValidAbsolutePathFormat(const FString & Path)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205089)

<a id="sym-1233646"></a>

## FWindowsPlatformMisc::NumberOfCores

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 173 · prototype

```
int32 FWindowsPlatformMisc::NumberOfCores()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205091)

<a id="sym-1233647"></a>

## FWindowsPlatformMisc::GetProcessorGroupDesc

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 174 · prototype

```
const FProcessorGroupDesc & FWindowsPlatformMisc::GetProcessorGroupDesc()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205093)

<a id="sym-1233648"></a>

## FWindowsPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 175 · prototype

```
int32 FWindowsPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205094)

<a id="sym-1233649"></a>

## FWindowsPlatformMisc::NumberOfWorkerThreadsToSpawn

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 176 · prototype

```
int32 FWindowsPlatformMisc::NumberOfWorkerThreadsToSpawn()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205096)

<a id="sym-1233650"></a>

## FWindowsPlatformMisc::GetPlatformFeaturesModuleName

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 178 · prototype

```
const TCHAR * FWindowsPlatformMisc::GetPlatformFeaturesModuleName()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205095)

<a id="sym-1233651"></a>

## FWindowsPlatformMisc::GetDefaultLanguage

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 180 · prototype

```
FString FWindowsPlatformMisc::GetDefaultLanguage()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205105)

<a id="sym-1233652"></a>

## FWindowsPlatformMisc::GetDefaultLocale

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 181 · prototype

```
FString FWindowsPlatformMisc::GetDefaultLocale()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205106)

<a id="sym-1233653"></a>

## FWindowsPlatformMisc::GetLastError

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 183 · prototype

```
uint32 FWindowsPlatformMisc::GetLastError()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205107)

<a id="sym-1233654"></a>

## FWindowsPlatformMisc::SetLastError

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 184 · prototype

```
void FWindowsPlatformMisc::SetLastError(uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205108)

<a id="sym-1233655"></a>

## FWindowsPlatformMisc::RaiseException

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 185 · prototype

```
void FWindowsPlatformMisc::RaiseException(uint32 ExceptionCode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1511](symbols-1206.md#sym-1205063)

<a id="sym-1233656"></a>

## FWindowsPlatformMisc::SetStoredValue

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 186 · prototype

```
bool FWindowsPlatformMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205101)

<a id="sym-1233657"></a>

## FWindowsPlatformMisc::GetStoredValue

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 187 · prototype

```
bool FWindowsPlatformMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205102)

<a id="sym-1233658"></a>

## FWindowsPlatformMisc::DeleteStoredValue

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 188 · prototype

```
bool FWindowsPlatformMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205103)

<a id="sym-1233659"></a>

## FWindowsPlatformMisc::DeleteStoredSection

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 189 · prototype

```
bool FWindowsPlatformMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205104)

<a id="sym-1233660"></a>

## FWindowsPlatformMisc::CoInitialize

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 191 · prototype

```
bool FWindowsPlatformMisc::CoInitialize(ECOMModel Model=ECOMModel::Singlethreaded)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205109)

<a id="sym-1233661"></a>

## FWindowsPlatformMisc::CoUninitialize

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 192 · prototype

```
void FWindowsPlatformMisc::CoUninitialize()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205110)

<a id="sym-1233662"></a>

## FWindowsPlatformMisc::OsExecute

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 203 · prototype

```
bool FWindowsPlatformMisc::OsExecute(const TCHAR * CommandType,const TCHAR * Command,const TCHAR * CommandLine=NULL)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205097)

Комментарий исходника

```
Has the OS execute a command and path pair (such as launch a browser)

@param ComandType OS hint as to the type of command 
@param Command the command to execute
@param CommandLine the commands to pass to the executable

@return whether the command was successful or not
```

<a id="sym-1233663"></a>

## FWindowsPlatformMisc::GetTopLevelWindowHandle

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 214 · prototype

```
Windows::HWND FWindowsPlatformMisc::GetTopLevelWindowHandle(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205099)

Комментарий исходника

```
Attempts to get the handle to a top-level window of the specified process.

If the process has a single main window (root), its handle will be returned.
If the process has multiple top-level windows, the first one found is returned.

@param ProcessId The identifier of the process to get the window for.
@return Window handle, or 0 if not found.
```

<a id="sym-1233664"></a>

## FWindowsPlatformMisc::VerifyWindowsVersion

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 224 · prototype

```
bool FWindowsPlatformMisc::VerifyWindowsVersion(uint32 MajorVersion,uint32 MinorVersion,uint32 BuildNumber=0)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205086)

Комментарий исходника

```
Determines if we are running on the Windows version or newer

See the 'Remarks' section of https://msdn.microsoft.com/en-us/library/windows/desktop/ms724833(v=vs.85).aspx
for a list of MajorVersion/MinorVersion version combinations for Microsoft Windows.

@return	Returns true if the current Windows version if equal or newer than MajorVersion
```

<a id="sym-1233665"></a>

## FWindowsPlatformMisc::IsWine

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 231 · prototype

```
bool FWindowsPlatformMisc::IsWine()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205087)

Комментарий исходника

```
Determines if we are running under Wine rather than a real version of Windows

@return	Returns true if the current runtime environment is Wine
```

<a id="sym-1233666"></a>

## FWindowsPlatformMisc::PromptForRemoteDebugging

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 234 · prototype

```
void FWindowsPlatformMisc::PromptForRemoteDebugging(bool bIsEnsure)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205111)

<a id="sym-1233667"></a>

## FWindowsPlatformMisc::HasCPUIDInstruction

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 243 · prototype

```
bool FWindowsPlatformMisc::HasCPUIDInstruction()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205126)

Комментарий исходника

```
Determines if the cpuid instruction is supported on this processor

@return	Returns true if cpuid is supported
```

<a id="sym-1233668"></a>

## FWindowsPlatformMisc::HasTPM2Support

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 245 · prototype

```
bool FWindowsPlatformMisc::HasTPM2Support()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205131)

<a id="sym-1233669"></a>

## FWindowsPlatformMisc::HasSecureBootSupport

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 246 · prototype

```
bool FWindowsPlatformMisc::HasSecureBootSupport()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205133)

<a id="sym-1233670"></a>

## FWindowsPlatformMisc::SupportsWindows11

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 251 · prototype

```
bool FWindowsPlatformMisc::SupportsWindows11()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205135)

Комментарий исходника

```
Checks whether this device has the required hardware and software capabilities required to run Windows 11.
@return True if the Windows 11 min spec is met.
```

<a id="sym-1233671"></a>

## FWindowsPlatformMisc::GetCPUVendor

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 253 · prototype

```
FString FWindowsPlatformMisc::GetCPUVendor()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205127)

<a id="sym-1233672"></a>

## FWindowsPlatformMisc::GetCPUBrand

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 254 · prototype

```
FString FWindowsPlatformMisc::GetCPUBrand()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205128)

<a id="sym-1233673"></a>

## FWindowsPlatformMisc::GetCPUModelID

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 255 · prototype

```
uint32 FWindowsPlatformMisc::GetCPUModelID()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205129)

<a id="sym-1233674"></a>

## FWindowsPlatformMisc::GetCPUMicrocodeRevision

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 256 · prototype

```
uint32 FWindowsPlatformMisc::GetCPUMicrocodeRevision()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205130)

<a id="sym-1233675"></a>

## FWindowsPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 258 · prototype

```
FString FWindowsPlatformMisc::GetPrimaryGPUBrand()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205137)

<a id="sym-1233676"></a>

## FWindowsPlatformMisc::GetGPUDriverInfo

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 259 · prototype

```
struct:FGPUDriverInfo FWindowsPlatformMisc::GetGPUDriverInfo(const FString & DeviceDescription,bool bVerbose=true)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205141)

<a id="sym-1233677"></a>

## FWindowsPlatformMisc::GetTDRInfo

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 260 · prototype

```
struct:FTDRInfo FWindowsPlatformMisc::GetTDRInfo()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205142)

<a id="sym-1233678"></a>

## FWindowsPlatformMisc::GetOSVersions

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 261 · prototype

```
void FWindowsPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205143)

<a id="sym-1233679"></a>

## FWindowsPlatformMisc::GetOSVersion

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 262 · prototype

```
FString FWindowsPlatformMisc::GetOSVersion()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205145)

<a id="sym-1233680"></a>

## FWindowsPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 263 · prototype

```
bool FWindowsPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205147)

<a id="sym-1233681"></a>

## FWindowsPlatformMisc::GetPageFaultStats

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 264 · prototype

```
bool FWindowsPlatformMisc::GetPageFaultStats(FPageFaultStats & OutStats,EPageFaultFlags Flags=EPageFaultFlags::All)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205148)

<a id="sym-1233682"></a>

## FWindowsPlatformMisc::GetBlockingIOStats

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 265 · prototype

```
bool FWindowsPlatformMisc::GetBlockingIOStats(FProcessIOStats & OutStats,EInputOutputFlags Flags=EInputOutputFlags::All)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205149)

<a id="sym-1233683"></a>

## FWindowsPlatformMisc::GetCPUInfo

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 281 · prototype

```
uint32 FWindowsPlatformMisc::GetCPUInfo()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205150)

Комментарий исходника

```
Uses cpuid instruction to get the vendor string

@return	CPU info bitfield

		Bits 0-3	Stepping ID
		Bits 4-7	Model
		Bits 8-11	Family
		Bits 12-13	Processor type (Intel) / Reserved (AMD)
		Bits 14-15	Reserved
		Bits 16-19	Extended model
		Bits 20-27	Extended family
		Bits 28-31	Reserved
```

<a id="sym-1233684"></a>

## FWindowsPlatformMisc::HasTimedPauseCPUFeature

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 284 · prototype

```
bool FWindowsPlatformMisc::HasTimedPauseCPUFeature()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205151)

Комментарий исходника

```
@return whether this cpu has timed pause instruction support or not
```

<a id="sym-1233685"></a>

## FWindowsPlatformMisc::GetHostArchitecture

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 287 · prototype

```
FString FWindowsPlatformMisc::GetHostArchitecture()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205163)

Комментарий исходника

```
@return architecture of the host machine (x64, arm64) *
```

<a id="sym-1233686"></a>

## FWindowsPlatformMisc::QueryRegKey

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 299 · prototype

```
bool FWindowsPlatformMisc::QueryRegKey(const Windows::HKEY InKey,const TCHAR * InSubKey,const TCHAR * InValueName,FString & OutData)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205152)

Комментарий исходника

```
Provides a simpler interface for fetching and cleanup of registry value queries

@param	InKey		The Key (folder) in the registry to search under
@param	InSubKey	The Sub Key (folder) within the main Key to look for
@param	InValueName	The Name of the Value (file) withing the Sub Key to look for
@param	OutData		The Data entered into the Value

@return	true, if it successfully found the Value
```

<a id="sym-1233687"></a>

## FWindowsPlatformMisc::GetVSComnTools

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 309 · prototype

```
bool FWindowsPlatformMisc::GetVSComnTools(int32 Version,FString & OutData)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205153)

Комментарий исходника

```
Gets Visual Studio common tools path.

@param Version Version of VS to get (11 - 2012, 12 - 2013).
@param OutData Output parameter with common tools path.

@return Returns if succeeded.
```

<a id="sym-1233688"></a>

## FWindowsPlatformMisc::GetDefaultPathSeparator

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 314 · prototype

```
const TCHAR * FWindowsPlatformMisc::GetDefaultPathSeparator()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205154)

Комментарий исходника

```
@return Windows path separator.
```

<a id="sym-1233689"></a>

## FWindowsPlatformMisc::GetFileManagerName

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 317 · prototype

```
FText FWindowsPlatformMisc::GetFileManagerName()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205155)

Комментарий исходника

```
@return Get the name of the platform specific file manager (Explorer)
```

<a id="sym-1233690"></a>

## FWindowsPlatformMisc::HasActiveWiFiConnection

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 322 · function

```
bool FWindowsPlatformMisc::HasActiveWiFiConnection()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 322–326

```
325 Возвращает true
```

<a id="sym-1233691"></a>

## FWindowsPlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 331 · prototype

```
ENetworkConnectionType FWindowsPlatformMisc::GetNetworkConnectionType()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205184)

Комментарий исходника

```
Returns the current network connection type using NLM (Network List Manager).
```

<a id="sym-1233692"></a>

## FWindowsPlatformMisc::StartNetworkConnectionMonitoring

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 337 · prototype

```
void FWindowsPlatformMisc::StartNetworkConnectionMonitoring()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205185)

Комментарий исходника

```
Starts event-driven network connection monitoring via INetworkListManagerEvents.
Called from PlatformInit(). Updates network connection status on connectivity changes.
```

<a id="sym-1233693"></a>

## FWindowsPlatformMisc::StopNetworkConnectionMonitoring

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 343 · prototype

```
void FWindowsPlatformMisc::StopNetworkConnectionMonitoring()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205186)

Комментарий исходника

```
Stops network connection monitoring and releases NLM COM resources.
Called from PlatformTearDown().
```

<a id="sym-1233694"></a>

## FWindowsPlatformMisc::IsDeviceGamingHandheld

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 348 · prototype

```
bool FWindowsPlatformMisc::IsDeviceGamingHandheld()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205156)

Комментарий исходника

```
Returns whether the device is considered a gaming handheld device. It's not a dynamic property, the status is cached at startup.
```

<a id="sym-1233695"></a>

## FWindowsPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 353 · prototype

```
bool FWindowsPlatformMisc::IsRunningOnBattery()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205159)

Комментарий исходника

```
Returns whether the platform is running on battery power or not. For Windows laptops this is true regardless of charging state.
```

<a id="sym-1233696"></a>

## FWindowsPlatformMisc::GetBatteryLevel

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 358 · prototype

```
int FWindowsPlatformMisc::GetBatteryLevel()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205160)

Комментарий исходника

```
Returns the current battery level between 0 and 100, or -1 if a battery is not present or if the current battery level cannot be retrieved.
```

<a id="sym-1233697"></a>

## FWindowsPlatformMisc::IsUsingBatterySaver

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 363 · prototype

```
bool FWindowsPlatformMisc::IsUsingBatterySaver()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205161)

Комментарий исходника

```
Returns whether the platform is currently running with battery saver enabled.
```

<a id="sym-1233698"></a>

## FWindowsPlatformMisc::ChooseHDRDeviceAndColorGamut

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 365 · function

```
void FWindowsPlatformMisc::ChooseHDRDeviceAndColorGamut(uint32 DeviceId,uint32 DisplayNitLevel,EDisplayOutputFormat & OutputDevice,EDisplayColorGamut & ColorGamut)
```

AST · строки 365–379

```
368 Ветка препроцессора — #if WITH_EDITOR
370   Записывает в OutputDevice значение (DisplayNitLevel == 1000) ? EDisplayOutputFormat::HDR_ACES_1000nit_ScRGB : EDisplayOutputFormat::HDR_ACES_2000nit_ScRGB
372   Записывает в ColorGamut значение EDisplayColorGamut::sRGB_D65
373   Ветка препроцессора — #else
375     Записывает в OutputDevice значение (DisplayNitLevel == 1000) ? EDisplayOutputFormat::HDR_ACES_1000nit_ST2084 : EDisplayOutputFormat::HDR_ACES_2000nit_ST2084
377     Записывает в ColorGamut значение EDisplayColorGamut::Rec2020_D65
```

<a id="sym-1233699"></a>

## FWindowsPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 384 · prototype

```
FString FWindowsPlatformMisc::GetOperatingSystemId()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205162)

Комментарий исходника

```
Gets a globally unique ID the represents a particular operating system install.
```

<a id="sym-1233700"></a>

## FWindowsPlatformMisc::GetConvertibleLaptopMode

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 386 · prototype

```
EConvertibleLaptopMode FWindowsPlatformMisc::GetConvertibleLaptopMode()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205164)

<a id="sym-1233701"></a>

## FWindowsPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 388 · prototype

```
IPlatformChunkInstall * FWindowsPlatformMisc::GetPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205165)

<a id="sym-1233702"></a>

## FWindowsPlatformMisc::PumpMessagesOutsideMainLoop

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 390 · prototype

```
void FWindowsPlatformMisc::PumpMessagesOutsideMainLoop()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205166)

<a id="sym-1233703"></a>

## FWindowsPlatformMisc::GetFileVersion

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 392 · prototype

```
uint64 FWindowsPlatformMisc::GetFileVersion(const FString & FileName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205167)

<a id="sym-1233704"></a>

## FWindowsPlatformMisc::GetMaxRefreshRate

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 394 · prototype

```
int32 FWindowsPlatformMisc::GetMaxRefreshRate()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205168)

<a id="sym-1233705"></a>

## FWindowsPlatformMisc::UpdateDriveFreeSpace

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 400 · prototype

```
void FWindowsPlatformMisc::UpdateDriveFreeSpace()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205169)

Комментарий исходника

```
Update statistics of free/used bytes on all drives.
NOTE: This call will block (if GCollectStorageInformationAsync is enabled) until stats are available
```

<a id="sym-1233706"></a>

## FWindowsPlatformMisc::GetDriveStats

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 406 · prototype

```
const FPlatformDriveStats * FWindowsPlatformMisc::GetDriveStats(WIDECHAR DriveLetter)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205170)

Комментарий исходника

```
Retrieve information about a drive, or nullptr if no information is available.
NOTE: This call will block (if GCollectStorageInformationAsync is enabled) until stats are available
```

<a id="sym-1233707"></a>

## FWindowsPlatformMisc::ApplyWindowsCompatConfigRules

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 408 · prototype

```
void FWindowsPlatformMisc::ApplyWindowsCompatConfigRules(void)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205171)

<a id="sym-1233708"></a>

## FWindowsPlatformMisc::GetConfigRuleVars

Source/Runtime/Core/Public/Windows/WindowsPlatformMisc.h, строка 409 · prototype

```
const class TMap & FWindowsPlatformMisc::GetConfigRuleVars()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205172)

<a id="sym-1233709"></a>

## UE::FWindowsRecursiveMutex::FWindowsRecursiveMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 22 · prototype

```
UE::FWindowsRecursiveMutex::FWindowsRecursiveMutex(const FWindowsRecursiveMutex &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233710"></a>

## UE::FWindowsRecursiveMutex::operator =

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 23 · prototype

```
FWindowsRecursiveMutex & UE::FWindowsRecursiveMutex::operator =(const FWindowsRecursiveMutex &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233711"></a>

## UE::FWindowsRecursiveMutex::FWindowsRecursiveMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 25 · function

```
UE::FWindowsRecursiveMutex::FWindowsRecursiveMutex()
```

AST · строки 25–29

```
27 Вызывает CA_SUPPRESS(28125)
28 Вызывает Windows::InitializeCriticalSectionAndSpinCount(&CriticalSection, 4000)
```

<a id="sym-1233712"></a>

## UE::FWindowsRecursiveMutex::~FWindowsRecursiveMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 31 · function

```
UE_FORCEINLINE_HINT UE::FWindowsRecursiveMutex::~FWindowsRecursiveMutex()
```

Передаёт управление Windows::DeleteCriticalSection с аргументами &CriticalSection. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Windows::DeleteCriticalSection(&CriticalSection)
```

<a id="sym-1233713"></a>

## UE::FWindowsRecursiveMutex::TryLock

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 36 · function

```
UE_FORCEINLINE_HINT bool UE::FWindowsRecursiveMutex::TryLock()
```

AST · строки 36–39

```
38 Возвращает !!Windows::TryEnterCriticalSection(&CriticalSection)
```

<a id="sym-1233714"></a>

## UE::FWindowsRecursiveMutex::Lock

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 41 · function

```
UE_FORCEINLINE_HINT void UE::FWindowsRecursiveMutex::Lock()
```

Передаёт управление Windows::EnterCriticalSection с аргументами &CriticalSection. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Windows::EnterCriticalSection(&CriticalSection)
```

<a id="sym-1233715"></a>

## UE::FWindowsRecursiveMutex::Unlock

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 46 · function

```
UE_FORCEINLINE_HINT void UE::FWindowsRecursiveMutex::Unlock()
```

Передаёт управление Windows::LeaveCriticalSection с аргументами &CriticalSection. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Windows::LeaveCriticalSection(&CriticalSection)
```

<a id="sym-1233716"></a>

## UE::FWindowsSharedMutex::FWindowsSharedMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 65 · prototype

```
UE::FWindowsSharedMutex::FWindowsSharedMutex(const FWindowsSharedMutex &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233717"></a>

## UE::FWindowsSharedMutex::operator =

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 66 · prototype

```
FWindowsSharedMutex & UE::FWindowsSharedMutex::operator =(const FWindowsSharedMutex &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233718"></a>

## UE::FWindowsSharedMutex::FWindowsSharedMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 68 · prototype

```
UE::FWindowsSharedMutex::FWindowsSharedMutex()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1233719"></a>

## UE::FWindowsSharedMutex::~FWindowsSharedMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 70 · function

```
UE::FWindowsSharedMutex::~FWindowsSharedMutex()
```

AST · строки 70–73

```
72 Вызывает checkf(!IsLocked(), TEXT("Destroying a lock that is still held!"))
```

<a id="sym-1233720"></a>

## UE::FWindowsSharedMutex::TryLock

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 75 · function

```
UE_FORCEINLINE_HINT bool UE::FWindowsSharedMutex::TryLock()
```

AST · строки 75–78

```
77 Возвращает !!Windows::TryAcquireSRWLockExclusive(&Mutex)
```

<a id="sym-1233721"></a>

## UE::FWindowsSharedMutex::Lock

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 80 · function

```
UE_FORCEINLINE_HINT void UE::FWindowsSharedMutex::Lock()
```

Передаёт управление Windows::AcquireSRWLockExclusive с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Windows::AcquireSRWLockExclusive(&Mutex)
```

<a id="sym-1233722"></a>

## UE::FWindowsSharedMutex::Unlock

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 85 · function

```
UE_FORCEINLINE_HINT void UE::FWindowsSharedMutex::Unlock()
```

Передаёт управление Windows::ReleaseSRWLockExclusive с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Windows::ReleaseSRWLockExclusive(&Mutex)
```

<a id="sym-1233723"></a>

## UE::FWindowsSharedMutex::TryLockShared

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 90 · function

```
UE_FORCEINLINE_HINT bool UE::FWindowsSharedMutex::TryLockShared()
```

AST · строки 90–93

```
92 Возвращает !!Windows::TryAcquireSRWLockShared(&Mutex)
```

<a id="sym-1233724"></a>

## UE::FWindowsSharedMutex::LockShared

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 95 · function

```
UE_FORCEINLINE_HINT void UE::FWindowsSharedMutex::LockShared()
```

Передаёт управление Windows::AcquireSRWLockShared с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Windows::AcquireSRWLockShared(&Mutex)
```

<a id="sym-1233725"></a>

## UE::FWindowsSharedMutex::UnlockShared

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 100 · function

```
UE_FORCEINLINE_HINT void UE::FWindowsSharedMutex::UnlockShared()
```

Передаёт управление Windows::ReleaseSRWLockShared с аргументами &Mutex. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Windows::ReleaseSRWLockShared(&Mutex)
```

<a id="sym-1233726"></a>

## UE::FWindowsSharedMutex::IsLocked

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 106 · function

```
bool UE::FWindowsSharedMutex::IsLocked()
```

AST · строки 106–114

```
108 Если (Windows::TryAcquireSRWLockExclusive(&Mutex))
110   Вызывает Windows::ReleaseSRWLockExclusive(&Mutex)
111   Возвращает false
113 Возвращает true
```

<a id="sym-1233727"></a>

## UE::FWindowsSystemWideMutex::FWindowsSystemWideMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 123 · prototype

```
UE::FWindowsSystemWideMutex::FWindowsSystemWideMutex(const FWindowsSystemWideMutex &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233728"></a>

## UE::FWindowsSystemWideMutex::operator =

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 124 · prototype

```
FWindowsSystemWideMutex & UE::FWindowsSystemWideMutex::operator =(const FWindowsSystemWideMutex &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233729"></a>

## UE::FWindowsSystemWideMutex::FWindowsSystemWideMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 127 · prototype

```
UE::FWindowsSystemWideMutex::FWindowsSystemWideMutex(const FString & InName,FTimespan InTimeout=FTimespan::Zero ())
```

[Разбор связанной реализации](symbols-1206.md#sym-1205187)

Комментарий исходника

```
Construct a named, system-wide mutex and attempt to get access/ownership of it.
```

<a id="sym-1233730"></a>

## UE::FWindowsSystemWideMutex::~FWindowsSystemWideMutex

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 130 · prototype

```
UE::FWindowsSystemWideMutex::~FWindowsSystemWideMutex()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205188)

Комментарий исходника

```
Destructor releases system-wide mutex if it is currently owned.
```

<a id="sym-1233731"></a>

## UE::FWindowsSystemWideMutex::IsValid

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 137 · prototype

```
bool UE::FWindowsSystemWideMutex::IsValid() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205189)

Комментарий исходника

```
Does the calling thread have ownership of the system-wide mutex?

@return True if obtained. WARNING: Returns true for an owned but previously abandoned locks so shared resources can be in undetermined states. You must handle shared data robustly.
```

<a id="sym-1233732"></a>

## UE::FWindowsSystemWideMutex::Release

Source/Runtime/Core/Public/Windows/WindowsPlatformMutex.h, строка 140 · prototype

```
void UE::FWindowsSystemWideMutex::Release()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205190)

Комментарий исходника

```
Releases system-wide mutex if it is currently owned.
```

<a id="sym-1233733"></a>

## FWindowsPlatformNamedPipe::FWindowsPlatformNamedPipe

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 21 · prototype

```
FWindowsPlatformNamedPipe::FWindowsPlatformNamedPipe()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205192)

<a id="sym-1233734"></a>

## FWindowsPlatformNamedPipe::~FWindowsPlatformNamedPipe

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 22 · prototype

```
FWindowsPlatformNamedPipe::~FWindowsPlatformNamedPipe()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205193)

<a id="sym-1233735"></a>

## FWindowsPlatformNamedPipe::FWindowsPlatformNamedPipe

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 24 · prototype

```
FWindowsPlatformNamedPipe::FWindowsPlatformNamedPipe(const FWindowsPlatformNamedPipe &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233736"></a>

## FWindowsPlatformNamedPipe::operator =

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 25 · prototype

```
FWindowsPlatformNamedPipe & FWindowsPlatformNamedPipe::operator =(const FWindowsPlatformNamedPipe &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233737"></a>

## FWindowsPlatformNamedPipe::Create

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 31 · prototype

```
bool FWindowsPlatformNamedPipe::Create(const FString & PipeName,bool bAsServer,bool bAsync)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205194)

<a id="sym-1233738"></a>

## FWindowsPlatformNamedPipe::Destroy

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 32 · prototype

```
bool FWindowsPlatformNamedPipe::Destroy()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205195)

<a id="sym-1233739"></a>

## FWindowsPlatformNamedPipe::OpenConnection

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 33 · prototype

```
bool FWindowsPlatformNamedPipe::OpenConnection()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205196)

<a id="sym-1233740"></a>

## FWindowsPlatformNamedPipe::BlockForAsyncIO

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 34 · prototype

```
bool FWindowsPlatformNamedPipe::BlockForAsyncIO()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205197)

<a id="sym-1233741"></a>

## FWindowsPlatformNamedPipe::IsReadyForRW

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 35 · prototype

```
bool FWindowsPlatformNamedPipe::IsReadyForRW() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205199)

<a id="sym-1233742"></a>

## FWindowsPlatformNamedPipe::UpdateAsyncStatus

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 36 · prototype

```
bool FWindowsPlatformNamedPipe::UpdateAsyncStatus()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205200)

<a id="sym-1233743"></a>

## FWindowsPlatformNamedPipe::WriteBytes

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 37 · prototype

```
bool FWindowsPlatformNamedPipe::WriteBytes(int32 NumBytes,const void * Data)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205201)

<a id="sym-1233744"></a>

## FWindowsPlatformNamedPipe::ReadBytes

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 38 · prototype

```
bool FWindowsPlatformNamedPipe::ReadBytes(int32 NumBytes,void * OutData)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205202)

<a id="sym-1233745"></a>

## FWindowsPlatformNamedPipe::IsCreated

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 39 · prototype

```
bool FWindowsPlatformNamedPipe::IsCreated() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205203)

<a id="sym-1233746"></a>

## FWindowsPlatformNamedPipe::HasFailed

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 40 · prototype

```
bool FWindowsPlatformNamedPipe::HasFailed() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205204)

<a id="sym-1233747"></a>

## FWindowsPlatformNamedPipe::LogInternals

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 44 · prototype

```
void FWindowsPlatformNamedPipe::LogInternals(const char * Context) const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205205)

<a id="sym-1233748"></a>

## FWindowsPlatformNamedPipe::UpdateAsyncStatusAfterRW

Source/Runtime/Core/Public/Windows/WindowsPlatformNamedPipe.h, строка 64 · prototype

```
bool FWindowsPlatformNamedPipe::UpdateAsyncStatusAfterRW()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205198)

<a id="sym-1233749"></a>

## FWindowsPlatformOutputDevices::GetEventLog

Source/Runtime/Core/Public/Windows/WindowsPlatformOutputDevices.h, строка 16 · prototype

```
FOutputDevice * FWindowsPlatformOutputDevices::GetEventLog()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205206)

<a id="sym-1233750"></a>

## FWindowsPlatformOutputDevices::GetError

Source/Runtime/Core/Public/Windows/WindowsPlatformOutputDevices.h, строка 17 · prototype

```
FOutputDeviceError * FWindowsPlatformOutputDevices::GetError()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205207)

<a id="sym-1233751"></a>

## FWindowsPlatformPerfCounters::Init

Source/Runtime/Core/Public/Windows/WindowsPlatformPerfCounters.h, строка 10 · prototype

```
void FWindowsPlatformPerfCounters::Init()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205221)

<a id="sym-1233752"></a>

## FWindowsPlatformPerfCounters::Shutdown

Source/Runtime/Core/Public/Windows/WindowsPlatformPerfCounters.h, строка 11 · prototype

```
void FWindowsPlatformPerfCounters::Shutdown()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205222)

<a id="sym-1233753"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 20 · function

```
UE_FORCEINLINE_HINT  FProcHandle::FProcHandle()
```

Границы Ctags · строки 20–22

```
22 Пустое тело функции.
```

<a id="sym-1233754"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 25 · function

```
UE_FORCEINLINE_HINT FProcHandle::FProcHandle(HandleType Other)
```

Границы Ctags · строки 25–27

```
27 Пустое тело функции.
```

<a id="sym-1233755"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::Lock

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 42 · prototype

```
void FWindowsPlatformProcess::FWindowsSemaphore::Lock()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205312)

<a id="sym-1233756"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::TryLock

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 43 · prototype

```
bool FWindowsPlatformProcess::FWindowsSemaphore::TryLock(uint64 NanosecondsToWait)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205313)

<a id="sym-1233757"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::Unlock

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 44 · prototype

```
void FWindowsPlatformProcess::FWindowsSemaphore::Unlock()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205314)

<a id="sym-1233758"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::GetSemaphore

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 47 · function

```
Windows::HANDLE FWindowsPlatformProcess::FWindowsSemaphore::GetSemaphore()
```

AST · строки 47–47

```
47 Возвращает Semaphore
```

<a id="sym-1233759"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 50 · prototype

```
FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore(const FString & InName,Windows::HANDLE InSemaphore)
```

Комментарий исходника

```
Constructor
```

<a id="sym-1233760"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 53 · prototype

```
FWindowsPlatformProcess::FWindowsSemaphore::FWindowsSemaphore(const TCHAR * InName,Windows::HANDLE InSemaphore)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205310)

Комментарий исходника

```
Allocation free constructor
```

<a id="sym-1233761"></a>

## FWindowsPlatformProcess::FWindowsSemaphore::~FWindowsSemaphore

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 56 · prototype

```
FWindowsPlatformProcess::FWindowsSemaphore::~FWindowsSemaphore()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205311)

Комментарий исходника

```
Destructor
```

<a id="sym-1233762"></a>

## FWindowsPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 73 · prototype

```
FWindowsPlatformProcess::FProcEnumerator::FProcEnumerator()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205331)

Комментарий исходника

```
Constructor
```

<a id="sym-1233763"></a>

## FWindowsPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 74 · prototype

```
FWindowsPlatformProcess::FProcEnumerator::FProcEnumerator(const FProcEnumerator &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1233764"></a>

## FWindowsPlatformProcess::FProcEnumerator::operator =

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 75 · prototype

```
FProcEnumerator & FWindowsPlatformProcess::FProcEnumerator::operator =(const FProcEnumerator &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1233765"></a>

## FWindowsPlatformProcess::FProcEnumerator::~FProcEnumerator

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 78 · prototype

```
FWindowsPlatformProcess::FProcEnumerator::~FProcEnumerator()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205332)

Комментарий исходника

```
Destructor
```

<a id="sym-1233766"></a>

## FWindowsPlatformProcess::FProcEnumerator::GetCurrent

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 81 · prototype

```
FProcEnumInfo FWindowsPlatformProcess::FProcEnumerator::GetCurrent() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205336)

Комментарий исходника

```
Gets current process enumerator info.
```

<a id="sym-1233767"></a>

## FWindowsPlatformProcess::FProcEnumerator::MoveNext

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 88 · prototype

```
bool FWindowsPlatformProcess::FProcEnumerator::MoveNext()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205335)

Комментарий исходника

```
Moves current to the next process.

@returns True if succeeded. False otherwise.
```

<a id="sym-1233768"></a>

## FWindowsPlatformProcess::FProcEnumInfo::~FProcEnumInfo

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 105 · prototype

```
FWindowsPlatformProcess::FProcEnumInfo::~FProcEnumInfo()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205334)

Комментарий исходника

```
Destructor
```

<a id="sym-1233769"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetPID

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 108 · prototype

```
uint32 FWindowsPlatformProcess::FProcEnumInfo::GetPID() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205337)

Комментарий исходника

```
Gets process PID.
```

<a id="sym-1233770"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetParentPID

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 111 · prototype

```
uint32 FWindowsPlatformProcess::FProcEnumInfo::GetParentPID() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205338)

Комментарий исходника

```
Gets parent process PID.
```

<a id="sym-1233771"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetName

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 114 · prototype

```
FString FWindowsPlatformProcess::FProcEnumInfo::GetName() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205339)

Комментарий исходника

```
Gets process name. I.e. exec name.
```

<a id="sym-1233772"></a>

## FWindowsPlatformProcess::FProcEnumInfo::GetFullPath

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 117 · prototype

```
FString FWindowsPlatformProcess::FProcEnumInfo::GetFullPath() const
```

[Разбор связанной реализации](symbols-1206.md#sym-1205340)

Комментарий исходника

```
Gets process full image path. I.e. full path of the exec file.
```

<a id="sym-1233773"></a>

## FWindowsPlatformProcess::FProcEnumInfo::FProcEnumInfo

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 121 · prototype

```
FWindowsPlatformProcess::FProcEnumInfo::FProcEnumInfo(const Windows::PROCESSENTRY32 & InInfo)
```

Комментарий исходника

```
Private constructor.
```

<a id="sym-1233774"></a>

## FWindowsPlatformProcess::SetProcessAffinity

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 129 · prototype

```
bool FWindowsPlatformProcess::SetProcessAffinity(uint32 NumCoresForAffinity,bool bPhysicalCoresOnly)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205226)

<a id="sym-1233775"></a>

## FWindowsPlatformProcess::IsProcessAffinitySet

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 130 · prototype

```
bool FWindowsPlatformProcess::IsProcessAffinitySet()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205227)

<a id="sym-1233776"></a>

## FWindowsPlatformProcess::GetDllHandle

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 134 · prototype

```
void * FWindowsPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205230)

<a id="sym-1233777"></a>

## FWindowsPlatformProcess::FreeDllHandle

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 135 · prototype

```
void FWindowsPlatformProcess::FreeDllHandle(void * DllHandle)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205231)

<a id="sym-1233778"></a>

## FWindowsPlatformProcess::GetDllExport

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 136 · prototype

```
void * FWindowsPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205234)

<a id="sym-1233779"></a>

## FWindowsPlatformProcess::AddDllDirectory

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 137 · prototype

```
void FWindowsPlatformProcess::AddDllDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205228)

<a id="sym-1233780"></a>

## FWindowsPlatformProcess::GetDllDirectories

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 138 · prototype

```
void FWindowsPlatformProcess::GetDllDirectories(TArray<FString> & OutDllDirectories)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205229)

<a id="sym-1233781"></a>

## FWindowsPlatformProcess::PushDllDirectory

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 139 · prototype

```
void FWindowsPlatformProcess::PushDllDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205235)

<a id="sym-1233782"></a>

## FWindowsPlatformProcess::PopDllDirectory

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 140 · prototype

```
void FWindowsPlatformProcess::PopDllDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205236)

<a id="sym-1233783"></a>

## FWindowsPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 141 · prototype

```
uint32 FWindowsPlatformProcess::GetCurrentProcessId()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205256)

<a id="sym-1233784"></a>

## FWindowsPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 142 · prototype

```
uint32 FWindowsPlatformProcess::GetCurrentCoreNumber()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205257)

<a id="sym-1233785"></a>

## FWindowsPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 143 · prototype

```
void FWindowsPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205258)

<a id="sym-1233786"></a>

## FWindowsPlatformProcess::SetThreadName

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 144 · prototype

```
void FWindowsPlatformProcess::SetThreadName(const TCHAR * ThreadName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205350)

<a id="sym-1233787"></a>

## FWindowsPlatformProcess::SetThreadPriority

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 145 · prototype

```
void FWindowsPlatformProcess::SetThreadPriority(EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205351)

<a id="sym-1233788"></a>

## FWindowsPlatformProcess::BaseDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 146 · prototype

```
const TCHAR * FWindowsPlatformProcess::BaseDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205270)

<a id="sym-1233789"></a>

## FWindowsPlatformProcess::UserDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 147 · prototype

```
const TCHAR * FWindowsPlatformProcess::UserDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205272)

<a id="sym-1233790"></a>

## FWindowsPlatformProcess::UserTempDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 148 · prototype

```
const TCHAR * FWindowsPlatformProcess::UserTempDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205273)

<a id="sym-1233791"></a>

## FWindowsPlatformProcess::UserSettingsDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 149 · prototype

```
const TCHAR * FWindowsPlatformProcess::UserSettingsDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205274)

<a id="sym-1233792"></a>

## FWindowsPlatformProcess::UserHomeDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 150 · prototype

```
const TCHAR * FWindowsPlatformProcess::UserHomeDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205275)

<a id="sym-1233793"></a>

## FWindowsPlatformProcess::UserSettingsDirMediumIntegrity

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 151 · prototype

```
const TCHAR * FWindowsPlatformProcess::UserSettingsDirMediumIntegrity()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205277)

<a id="sym-1233794"></a>

## FWindowsPlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 152 · prototype

```
const TCHAR * FWindowsPlatformProcess::ApplicationSettingsDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205278)

<a id="sym-1233795"></a>

## FWindowsPlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 153 · prototype

```
FString FWindowsPlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205279)

<a id="sym-1233796"></a>

## FWindowsPlatformProcess::WindowsSystemDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 154 · prototype

```
const TCHAR * FWindowsPlatformProcess::WindowsSystemDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205280)

<a id="sym-1233797"></a>

## FWindowsPlatformProcess::ComputerName

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 155 · prototype

```
const TCHAR * FWindowsPlatformProcess::ComputerName()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205281)

<a id="sym-1233798"></a>

## FWindowsPlatformProcess::UserName

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 156 · prototype

```
const TCHAR * FWindowsPlatformProcess::UserName(bool bOnlyAlphaNumeric=true)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205282)

<a id="sym-1233799"></a>

## FWindowsPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 157 · prototype

```
void FWindowsPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205283)

<a id="sym-1233800"></a>

## FWindowsPlatformProcess::SetBaseDirForTesting

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 160 · prototype

```
void FWindowsPlatformProcess::SetBaseDirForTesting(const TCHAR * InBaseDir)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205271)

Комментарий исходника

```
Test-only: overwrite GBaseDirectory so we can force paths that would normally fail. Not thread safe.
```

<a id="sym-1233801"></a>

## FWindowsPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 162 · prototype

```
FString FWindowsPlatformProcess::GetCurrentWorkingDirectory()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205284)

<a id="sym-1233802"></a>

## FWindowsPlatformProcess::ShaderWorkingDir

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 163 · prototype

```
const FString FWindowsPlatformProcess::ShaderWorkingDir()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205285)

<a id="sym-1233803"></a>

## FWindowsPlatformProcess::ExecutablePath

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 164 · prototype

```
const TCHAR * FWindowsPlatformProcess::ExecutablePath()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205286)

<a id="sym-1233804"></a>

## FWindowsPlatformProcess::ExecutableName

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 165 · prototype

```
const TCHAR * FWindowsPlatformProcess::ExecutableName(bool bRemoveExtension=true)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205287)

<a id="sym-1233805"></a>

## FWindowsPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 166 · prototype

```
FString FWindowsPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205232)

<a id="sym-1233806"></a>

## FWindowsPlatformProcess::GetArchitectureSuffix

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 167 · prototype

```
const TCHAR * FWindowsPlatformProcess::GetArchitectureSuffix()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205233)

<a id="sym-1233807"></a>

## FWindowsPlatformProcess::GetModuleExtension

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 168 · prototype

```
const TCHAR * FWindowsPlatformProcess::GetModuleExtension()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205288)

<a id="sym-1233808"></a>

## FWindowsPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 169 · prototype

```
const TCHAR * FWindowsPlatformProcess::GetBinariesSubdirectory()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205289)

<a id="sym-1233809"></a>

## FWindowsPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 170 · prototype

```
const FString FWindowsPlatformProcess::GetModulesDirectory()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205290)

<a id="sym-1233810"></a>

## FWindowsPlatformProcess::CreateProc

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 171 · prototype

```
FProcHandle FWindowsPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild=nullptr)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205242)

<a id="sym-1233811"></a>

## FWindowsPlatformProcess::CreateProc

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 172 · prototype

```
FProcHandle FWindowsPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205243)

<a id="sym-1233812"></a>

## FWindowsPlatformProcess::CreateProc

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 173 · prototype

```
TTuple<FProcHandle,UE::HAL::EProcessId> FWindowsPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205244)

<a id="sym-1233813"></a>

## FWindowsPlatformProcess::SetProcPriority

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 174 · prototype

```
bool FWindowsPlatformProcess::SetProcPriority(FProcHandle & InProcHandle,int32 PriorityModifier)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205247)

<a id="sym-1233814"></a>

## FWindowsPlatformProcess::OpenProcess

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 175 · prototype

```
FProcHandle FWindowsPlatformProcess::OpenProcess(uint32 ProcessID)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205248)

<a id="sym-1233815"></a>

## FWindowsPlatformProcess::IsProcRunning

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 176 · prototype

```
bool FWindowsPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205249)

<a id="sym-1233816"></a>

## FWindowsPlatformProcess::WaitForProc

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 177 · prototype

```
void FWindowsPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205250)

<a id="sym-1233817"></a>

## FWindowsPlatformProcess::CloseProc

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 178 · prototype

```
void FWindowsPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205251)

<a id="sym-1233818"></a>

## FWindowsPlatformProcess::TerminateProc

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 179 · prototype

```
void FWindowsPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree=false)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205252)

<a id="sym-1233819"></a>

## FWindowsPlatformProcess::TerminateProcTreeWithPredicate

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 180 · prototype

```
void FWindowsPlatformProcess::TerminateProcTreeWithPredicate(FProcHandle & ProcessHandle,TFunctionRef<bool (uint32 ProcessId,const TCHAR * ApplicationName)> Predicate)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205255)

<a id="sym-1233820"></a>

## FWindowsPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 183 · prototype

```
bool FWindowsPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205259)

<a id="sym-1233821"></a>

## FWindowsPlatformProcess::GetApplicationMemoryUsage

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 184 · prototype

```
bool FWindowsPlatformProcess::GetApplicationMemoryUsage(uint32 ProcessId,SIZE_T * OutMemoryUsage)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205260)

<a id="sym-1233822"></a>

## FWindowsPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 185 · prototype

```
bool FWindowsPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205261)

<a id="sym-1233823"></a>

## FWindowsPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 186 · prototype

```
bool FWindowsPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205262)

<a id="sym-1233824"></a>

## FWindowsPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 187 · prototype

```
bool FWindowsPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205263)

<a id="sym-1233825"></a>

## FWindowsPlatformProcess::GetApplicationName

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 188 · prototype

```
FString FWindowsPlatformProcess::GetApplicationName(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205264)

<a id="sym-1233826"></a>

## FWindowsPlatformProcess::ExecProcess

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 189 · prototype

```
bool FWindowsPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory=NULL,bool bShouldEndWithParentProcess=false)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205266)

<a id="sym-1233827"></a>

## FWindowsPlatformProcess::ExecElevatedProcess

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 190 · prototype

```
bool FWindowsPlatformProcess::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205268)

<a id="sym-1233828"></a>

## FWindowsPlatformProcess::CreateElevatedProcess

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 191 · prototype

```
FProcHandle FWindowsPlatformProcess::CreateElevatedProcess(const TCHAR * URL,const TCHAR * Params)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205269)

<a id="sym-1233829"></a>

## FWindowsPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 192 · prototype

```
bool FWindowsPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms=NULL,ELaunchVerb::Type Verb=ELaunchVerb::Open,bool bPromptToOpenOnFailure=true)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205291)

<a id="sym-1233830"></a>

## FWindowsPlatformProcess::ExploreFolder

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 193 · prototype

```
void FWindowsPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205292)

<a id="sym-1233831"></a>

## FWindowsPlatformProcess::ResolveNetworkPath

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 194 · prototype

```
bool FWindowsPlatformProcess::ResolveNetworkPath(FString InUNCPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205293)

<a id="sym-1233832"></a>

## FWindowsPlatformProcess::Sleep

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 195 · prototype

```
void FWindowsPlatformProcess::Sleep(float Seconds)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205294)

<a id="sym-1233833"></a>

## FWindowsPlatformProcess::SleepNoStats

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 196 · prototype

```
void FWindowsPlatformProcess::SleepNoStats(float Seconds)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205295)

<a id="sym-1233834"></a>

## FWindowsPlatformProcess::SleepInfinite

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 197 · prototype

```
void FWindowsPlatformProcess::SleepInfinite()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205296)

<a id="sym-1233835"></a>

## FWindowsPlatformProcess::YieldThread

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 198 · prototype

```
void FWindowsPlatformProcess::YieldThread()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205297)

<a id="sym-1233836"></a>

## FWindowsPlatformProcess::CreateSynchEvent

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 200 · prototype

```
class:FEvent * FWindowsPlatformProcess::CreateSynchEvent(bool bIsManualReset=false)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205298)

<a id="sym-1233837"></a>

## FWindowsPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 201 · prototype

```
class:FRunnableThread * FWindowsPlatformProcess::CreateRunnableThread()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205302)

<a id="sym-1233838"></a>

## FWindowsPlatformProcess::ClosePipe

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 202 · prototype

```
void FWindowsPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205303)

<a id="sym-1233839"></a>

## FWindowsPlatformProcess::CreatePipe

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 203 · prototype

```
bool FWindowsPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal=false)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205304)

<a id="sym-1233840"></a>

## FWindowsPlatformProcess::ReadPipe

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 204 · prototype

```
FString FWindowsPlatformProcess::ReadPipe(void * ReadPipe)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205305)

<a id="sym-1233841"></a>

## FWindowsPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 205 · prototype

```
bool FWindowsPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205306)

<a id="sym-1233842"></a>

## FWindowsPlatformProcess::WritePipe

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 206 · prototype

```
bool FWindowsPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten=nullptr)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205307)

<a id="sym-1233843"></a>

## FWindowsPlatformProcess::WritePipe

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 207 · prototype

```
bool FWindowsPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength=nullptr)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205308)

<a id="sym-1233844"></a>

## FWindowsPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 208 · prototype

```
FSemaphore * FWindowsPlatformProcess::NewInterprocessSynchObject(const FString & Name,bool bCreate,uint32 MaxLocks=1)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205315)

<a id="sym-1233845"></a>

## FWindowsPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 209 · prototype

```
FSemaphore * FWindowsPlatformProcess::NewInterprocessSynchObject(const TCHAR * Name,bool bCreate,uint32 MaxLocks=1)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205316)

<a id="sym-1233846"></a>

## FWindowsPlatformProcess::DeleteInterprocessSynchObject

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 210 · prototype

```
bool FWindowsPlatformProcess::DeleteInterprocessSynchObject(FSemaphore * Object)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205317)

<a id="sym-1233847"></a>

## FWindowsPlatformProcess::Daemonize

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 211 · prototype

```
bool FWindowsPlatformProcess::Daemonize()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205318)

<a id="sym-1233848"></a>

## FWindowsPlatformProcess::SetupGameThread

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 212 · prototype

```
void FWindowsPlatformProcess::SetupGameThread()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205341)

<a id="sym-1233849"></a>

## FWindowsPlatformProcess::SetupAudioThread

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 213 · prototype

```
void FWindowsPlatformProcess::SetupAudioThread()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205319)

<a id="sym-1233850"></a>

## FWindowsPlatformProcess::TeardownAudioThread

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 214 · prototype

```
void FWindowsPlatformProcess::TeardownAudioThread()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205320)

<a id="sym-1233851"></a>

## FWindowsPlatformProcess::IsFirstInstance

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 215 · prototype

```
bool FWindowsPlatformProcess::IsFirstInstance()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205342)

<a id="sym-1233852"></a>

## FWindowsPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 216 · prototype

```
TSharedPtr<IProcessSentinel> FWindowsPlatformProcess::CreateProcessSentinelObject()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205355)

<a id="sym-1233853"></a>

## FWindowsPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 221 · prototype

```
void FWindowsPlatformProcess::CeaseBeingFirstInstance()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205343)

Комментарий исходника

```
@brief Releases locks that we held for IsFirstInstance check
```

<a id="sym-1233854"></a>

## FWindowsPlatformProcess::TryGetMemoryUsage

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 223 · prototype

```
bool FWindowsPlatformProcess::TryGetMemoryUsage(FProcHandle & ProcessHandle,FPlatformProcessMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205344)

<a id="sym-1233855"></a>

## FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 231 · prototype

```
bool FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205346)

Комментарий исходника

```
Whether to expect to run at a low process integrity level or not. This affects the paths that must be used for user and temp storage.
The process may launch at default (medium) integrity level and then downgrade itself to low later for security benefits, so checking
the current integrity level alone is not sufficient.

@return true if low integrity level should be expected, otherwise false.
```

<a id="sym-1233856"></a>

## FWindowsPlatformProcess::CanLaunchURL

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 237 · prototype

```
bool FWindowsPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205239)

<a id="sym-1233857"></a>

## FWindowsPlatformProcess::LaunchURL

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 238 · prototype

```
void FWindowsPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205240)

<a id="sym-1233858"></a>

## FWindowsPlatformProcess::ReadFromPipes

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 249 · prototype

```
void FWindowsPlatformProcess::ReadFromPipes(FString * OutStrings[],Windows::HANDLE InPipes[],int32 PipeCount)
```

Комментарий исходника

```
Reads from a collection of anonymous pipes.

@param OutStrings Will hold the read data.
@param InPipes The pipes to read from.
@param PipeCount The number of pipes.
```

<a id="sym-1233859"></a>

## FWindowsPlatformProcess::CreateProcInternal

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 253 · prototype

```
FProcHandle FWindowsPlatformProcess::CreateProcInternal(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,bool bBreakawayFromJob,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild,bool bInheritHandles)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205245)

<a id="sym-1233860"></a>

## FWindowsPlatformProcess::LaunchURLInternal

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 255 · prototype

```
void FWindowsPlatformProcess::LaunchURLInternal(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205241)

<a id="sym-1233861"></a>

## FWindowsPlatformProcess::LoadLibraryWithSearchPaths

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 280 · prototype

```
void * FWindowsPlatformProcess::LoadLibraryWithSearchPaths(const FString & FileName,TConstArrayView<FString> SearchPaths)
```

Комментарий исходника

```
Replacement implementation of the Win32 LoadLibrary function which searches the given list of directories for dependent imports, and attempts
to load them from the correct location first. The normal LoadLibrary function (pre-Win8) only searches a limited list of locations. 

@param FileName Path to the library to load
@param SearchPaths Search directories to scan for imports
```

<a id="sym-1233862"></a>

## FWindowsPlatformProcess::ResolveImport

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 289 · prototype

```
bool FWindowsPlatformProcess::ResolveImport(const FString & Name,TConstArrayView<FString> SearchPaths,FString & OutFileName)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205324)

Комментарий исходника

```
Resolve an individual import.

@param ImportName Name of the imported module
@param OutFileName On success, receives the path to the imported file
@return true if an import was found.
```

<a id="sym-1233863"></a>

## FWindowsPlatformProcess::ResolveMissingImportsRecursive

Source/Runtime/Core/Public/Windows/WindowsPlatformProcess.h, строка 299 · prototype

```
void FWindowsPlatformProcess::ResolveMissingImportsRecursive(const FString & FileName,TConstArrayView<FString> SearchPaths,TArray<FString> & ImportFileNames,TSet<FString> & VisitedImportNames)
```

Комментарий исходника

```
Resolve all the imports for the given library, searching through a set of directories.

@param FileName Path to the library to load
@param SearchPaths Search directories to scan for imports
@param ImportFileNames Array which is filled with a list of the resolved imports found in the given search directories
@param VisitedImportNames Array which stores a list of imports which have been checked
```

<a id="sym-1233864"></a>

## FWindowsPlatformProperties::HasEditorOnlyData

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 16 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::HasEditorOnlyData()
```

AST · строки 16–19

```
18 Возвращает HAS_EDITOR_DATA
```

<a id="sym-1233865"></a>

## FWindowsPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 21 · function

```
UE_FORCEINLINE_HINT const char * FWindowsPlatformProperties::IniPlatformName()
```

AST · строки 21–24

```
23 Возвращает "Windows"
```

<a id="sym-1233866"></a>

## FWindowsPlatformProperties::GetRuntimeSettingsClassName

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 26 · function

```
UE_FORCEINLINE_HINT const TCHAR * FWindowsPlatformProperties::GetRuntimeSettingsClassName()
```

Возвращает результат TEXT с аргументами "/Script/WindowsTargetPlatform.WindowsTargetSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings")
```

<a id="sym-1233867"></a>

## FWindowsPlatformProperties::IsGameOnly

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 31 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::IsGameOnly()
```

AST · строки 31–34

```
33 Возвращает UE_GAME
```

<a id="sym-1233868"></a>

## FWindowsPlatformProperties::IsServerOnly

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 36 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::IsServerOnly()
```

AST · строки 36–39

```
38 Возвращает IS_DEDICATED_SERVER
```

<a id="sym-1233869"></a>

## FWindowsPlatformProperties::IsClientOnly

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 41 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::IsClientOnly()
```

AST · строки 41–44

```
43 Возвращает IS_CLIENT_ONLY
```

<a id="sym-1233870"></a>

## FWindowsPlatformProperties::PlatformName

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 46 · function

```
const char * FWindowsPlatformProperties::PlatformName()
```

AST · строки 46–64

```
48 Если (IS_DEDICATED_SERVER)
50   Возвращает "WindowsServer"
53 Если (HAS_EDITOR_DATA)
55   Возвращает "WindowsEditor"
58 Если (IS_CLIENT_ONLY)
60   Возвращает "WindowsClient"
63 Возвращает "Windows"
```

<a id="sym-1233871"></a>

## FWindowsPlatformProperties::RequiresCookedData

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 66 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::RequiresCookedData()
```

Возвращает результат применения оператора ! к HAS_EDITOR_DATA.

AST · строки 66–69

```
68 Возвращает !HAS_EDITOR_DATA
```

<a id="sym-1233872"></a>

## FWindowsPlatformProperties::HasSecurePackageFormat

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 71 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::HasSecurePackageFormat()
```

AST · строки 71–74

```
73 Возвращает IS_DEDICATED_SERVER
```

<a id="sym-1233873"></a>

## FWindowsPlatformProperties::SupportsMemoryMappedFiles

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 76 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsMemoryMappedFiles()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-1233874"></a>

## FWindowsPlatformProperties::SupportsAudioStreaming

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 81 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsAudioStreaming()
```

AST · строки 81–84

```
83 Возвращает !IsServerOnly()
```

<a id="sym-1233875"></a>

## FWindowsPlatformProperties::SupportsMeshLODStreaming

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 86 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsMeshLODStreaming()
```

AST · строки 86–89

```
88 Возвращает !IsServerOnly() && !HasEditorOnlyData()
```

<a id="sym-1233876"></a>

## FWindowsPlatformProperties::SupportsRayTracing

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 91 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsRayTracing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-1233877"></a>

## FWindowsPlatformProperties::SupportsGrayscaleSRGB

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 96 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsGrayscaleSRGB()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-1233878"></a>

## FWindowsPlatformProperties::SupportsMultipleGameInstances

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 101 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsMultipleGameInstances()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-1233879"></a>

## FWindowsPlatformProperties::SupportsWindowedMode

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 106 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsWindowedMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-1233880"></a>

## FWindowsPlatformProperties::HasFixedResolution

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 111 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::HasFixedResolution()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-1233881"></a>

## FWindowsPlatformProperties::SupportsQuit

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 116 · function

```
UE_FORCEINLINE_HINT bool FWindowsPlatformProperties::SupportsQuit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-1233882"></a>

## FWindowsPlatformProperties::GetVariantPriority

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 121 · function

```
float FWindowsPlatformProperties::GetVariantPriority()
```

AST · строки 121–139

```
123 Если (IS_DEDICATED_SERVER)
125   Возвращает 0.0f
128 Если (HAS_EDITOR_DATA)
130   Возвращает 0.0f
133 Если (IS_CLIENT_ONLY)
135   Возвращает 0.0f
138 Возвращает 1.0f
```

<a id="sym-1233883"></a>

## FWindowsPlatformProperties::GetMemoryMappingAlignment

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 141 · function

```
UE_FORCEINLINE_HINT int64 FWindowsPlatformProperties::GetMemoryMappingAlignment()
```

AST · строки 141–144

```
143 Возвращает 4096
```

<a id="sym-1233884"></a>

## FWindowsPlatformProperties::GetMaxSupportedVirtualMemoryAlignment

Source/Runtime/Core/Public/Windows/WindowsPlatformProperties.h, строка 146 · function

```
UE_FORCEINLINE_HINT int FWindowsPlatformProperties::GetMaxSupportedVirtualMemoryAlignment()
```

AST · строки 146–149

```
148 Возвращает 65536
```

<a id="sym-1233885"></a>

## FWindowsPlatformStackWalk::InitStackWalking

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 14 · prototype

```
bool FWindowsPlatformStackWalk::InitStackWalking()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205395)

<a id="sym-1233886"></a>

## FWindowsPlatformStackWalk::InitStackWalkingForProcess

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 15 · prototype

```
bool FWindowsPlatformStackWalk::InitStackWalkingForProcess(const FProcHandle & Process)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205396)

<a id="sym-1233887"></a>

## FWindowsPlatformStackWalk::GetStack

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 17 · prototype

```
TArray<FProgramCounterSymbolInfo> FWindowsPlatformStackWalk::GetStack(int32 IgnoreCount,int32 MaxDepth=100,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233888"></a>

## FWindowsPlatformStackWalk::EnumerateSymbolInfosForProgramCounter

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 19 · prototype

```
void FWindowsPlatformStackWalk::EnumerateSymbolInfosForProgramCounter(uint64 ProgramCounter,bool bIncludeInlineFrames,TFunctionRef<void (FProgramCounterSymbolInfo & OutSymbolInfo)> Callback)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 486](symbols-1206.md#sym-1205376)

<a id="sym-1233889"></a>

## FWindowsPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 21 · prototype

```
void FWindowsPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 589](symbols-1206.md#sym-1205379)

<a id="sym-1233890"></a>

## FWindowsPlatformStackWalk::ProgramCounterToSymbolInfoEx

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 22 · prototype

```
void FWindowsPlatformStackWalk::ProgramCounterToSymbolInfoEx(uint64 ProgramCounter,FProgramCounterSymbolInfoEx & out_SymbolInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233891"></a>

## FWindowsPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 23 · prototype

```
FORCENOINLINE uint32 FWindowsPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233892"></a>

## FWindowsPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 24 · prototype

```
uint32 FWindowsPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233893"></a>

## FWindowsPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 25 · prototype

```
FORCENOINLINE void FWindowsPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233894"></a>

## FWindowsPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 26 · prototype

```
void FWindowsPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,void * Context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233895"></a>

## FWindowsPlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 27 · prototype

```
void FWindowsPlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233896"></a>

## FWindowsPlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 29 · prototype

```
int32 FWindowsPlatformStackWalk::GetProcessModuleCount()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205385)

<a id="sym-1233897"></a>

## FWindowsPlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 30 · prototype

```
int32 FWindowsPlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233898"></a>

## FWindowsPlatformStackWalk::RegisterOnModulesChanged

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 32 · prototype

```
void FWindowsPlatformStackWalk::RegisterOnModulesChanged()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205397)

<a id="sym-1233899"></a>

## FWindowsPlatformStackWalk::UploadLocalSymbols

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 42 · prototype

```
bool FWindowsPlatformStackWalk::UploadLocalSymbols()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205381)

Комментарий исходника

```
Upload localy built symbols to network symbol storage.

Use case:
  Game designers use game from source (without prebuild game .dll-files).
  In this case all game .dll-files are compiled locally.
  For post-mortem debug programmers need .dll and .pdb files from designers.
```

<a id="sym-1233900"></a>

## FWindowsPlatformStackWalk::GetDownstreamStorage

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 47 · prototype

```
FString FWindowsPlatformStackWalk::GetDownstreamStorage()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205388)

Комментарий исходника

```
Get downstream storage with downloaded from remote symbol storage files.
```

<a id="sym-1233901"></a>

## FWindowsPlatformStackWalk::MakeThreadContextWrapper

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 49 · prototype

```
void * FWindowsPlatformStackWalk::MakeThreadContextWrapper(void * Context,void * ThreadHandle)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205389)

<a id="sym-1233902"></a>

## FWindowsPlatformStackWalk::ReleaseThreadContextWrapper

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 50 · prototype

```
void FWindowsPlatformStackWalk::ReleaseThreadContextWrapper(void * ThreadContext)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205390)

<a id="sym-1233903"></a>

## FWindowsPlatformStackWalk::GetFunctionDefinitionLocation

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 66 · prototype

```
bool FWindowsPlatformStackWalk::GetFunctionDefinitionLocation(const FString & FunctionSymbolName,const FString & FunctionModuleName,FString & OutPathname,uint32 & OutLineNumber,uint32 & OutColumnNumber)
```

Комментарий исходника

```
Returns the source file pathname, line and column where the specified function is defined.

The implementation extracts the information from the debug engine and the debug symbols and
takes care of loading the debug symbols if the debug engine was configured to load symbols
on demand. This function can be expensive if the debug symbols needs to be loaded.
FMovieSceneEventParameters*
@param FunctionSymbolName The function name to lookup.
@param FunctionModuleName The module name containing the function to lookup.
@param OutPathname The source file pathname.
@param OutLineNumber The line at which the function is defined in the source file.
@param OutColumnNumber The offset on the line at which the function is defined in the source file.
@return True if the the function location is found, false otherwise.
```

<a id="sym-1233904"></a>

## FWindowsPlatformStackWalk::CaptureStackTraceByProcess

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 69 · prototype

```
void FWindowsPlatformStackWalk::CaptureStackTraceByProcess(uint64 * OutBacktrace,uint32 MaxDepth,void * InContext,void * InThreadHandle,uint32 * OutDepth,bool bExternalProcess)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205373)

<a id="sym-1233905"></a>

## FWindowsPlatformStackWalk::InitStackWalkingInternal

Source/Runtime/Core/Public/Windows/WindowsPlatformStackWalk.h, строка 71 · prototype

```
bool FWindowsPlatformStackWalk::InitStackWalkingInternal(void * Process,bool bForceReinitOnProcessMismatch)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1191](symbols-1206.md#sym-1205395) · [строка 1198](symbols-1206.md#sym-1205396)

<a id="sym-1233906"></a>

## WindowsPlatformTLS_Private::AllocThreadStorage

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 26 · prototype

```
void ** WindowsPlatformTLS_Private::AllocThreadStorage()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205411)

<a id="sym-1233907"></a>

## FWindowsPlatformTLS::GetCurrentThreadId

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 42 · function

```
UE_FORCEINLINE_HINT uint32 FWindowsPlatformTLS::GetCurrentThreadId(void)
```

Возвращает результат Windows::GetCurrentThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Windows::GetCurrentThreadId()
```

<a id="sym-1233908"></a>

## FWindowsPlatformTLS::AllocTlsSlot

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 53 · prototype

```
uint32 FWindowsPlatformTLS::AllocTlsSlot()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205412)

<a id="sym-1233909"></a>

## FWindowsPlatformTLS::AllocTlsSlot

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 55 · function

```
UE_FORCEINLINE_HINT uint32 FWindowsPlatformTLS::AllocTlsSlot()
```

Возвращает результат Windows::TlsAlloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Windows::TlsAlloc()
```

<a id="sym-1233910"></a>

## FWindowsPlatformTLS::FreeTlsSlot

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 68 · prototype

```
void FWindowsPlatformTLS::FreeTlsSlot(uint32 SlotIndex)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205413)

<a id="sym-1233911"></a>

## FWindowsPlatformTLS::FreeTlsSlot

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 70 · function

```
UE_FORCEINLINE_HINT void FWindowsPlatformTLS::FreeTlsSlot(uint32 SlotIndex)
```

Передаёт управление Windows::TlsFree с аргументами SlotIndex. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Windows::TlsFree(SlotIndex)
```

<a id="sym-1233912"></a>

## FWindowsPlatformTLS::SetTlsValue

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 82 · function

```
void FWindowsPlatformTLS::SetTlsValue(uint32 SlotIndex,void * Value)
```

AST · строки 82–98

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Объявляет — using namespace WindowsPlatformTLS_Private;
87   Вызывает checkf(SlotIndex < MaxSlots, TEXT("Invalid slot index %u"), SlotIndex)
89   Объявляет — void** ThreadStorage = (void**)Windows::FlsGetValue(PrimarySlot);
90   Если (ThreadStorage == 0)
92     Записывает в ThreadStorage значение AllocThreadStorage()
94   Записывает в ThreadStorage[SlotIndex] значение Value
95   Ветка препроцессора — #else
96     Вызывает Windows::TlsSetValue(SlotIndex, Value)
```

<a id="sym-1233913"></a>

## FWindowsPlatformTLS::GetTlsValue

Source/Runtime/Core/Public/Windows/WindowsPlatformTLS.h, строка 106 · function

```
void * FWindowsPlatformTLS::GetTlsValue(uint32 SlotIndex)
```

AST · строки 106–118

```
108 Ветка препроцессора — #if WITH_EDITOR
109   Объявляет — using namespace WindowsPlatformTLS_Private;
111   Вызывает checkf(SlotIndex < MaxSlots, TEXT("Invalid slot index %u"), SlotIndex)
113   Объявляет — void** ThreadStorage = (void**)Windows::FlsGetValue(PrimarySlot);
114   Возвращает ThreadStorage ? ThreadStorage[SlotIndex] : nullptr
115   Ветка препроцессора — #else
116     Возвращает Windows::TlsGetValue(SlotIndex)
```

<a id="sym-1233914"></a>

## FWindowsPlatformTime::InitTiming

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 21 · prototype

```
double FWindowsPlatformTime::InitTiming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233915"></a>

## FWindowsPlatformTime::Seconds

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 23 · function

```
double FWindowsPlatformTime::Seconds()
```

AST · строки 23–30

```
25 Объявляет — Windows::LARGE_INTEGER Cycles;
26 Вызывает Windows::QueryPerformanceCounter(&Cycles)
29 Возвращает (double)Cycles.QuadPart * GetSecondsPerCycle() + GetSecondsTimeOffset()
```

<a id="sym-1233916"></a>

## FWindowsPlatformTime::Cycles

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 32 · function

```
uint32 FWindowsPlatformTime::Cycles()
```

AST · строки 32–37

```
34 Объявляет — Windows::LARGE_INTEGER Cycles;
35 Вызывает Windows::QueryPerformanceCounter(&Cycles)
36 Возвращает (uint32)Cycles.QuadPart
```

<a id="sym-1233917"></a>

## FWindowsPlatformTime::Cycles64

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 39 · function

```
uint64 FWindowsPlatformTime::Cycles64()
```

AST · строки 39–44

```
41 Объявляет — Windows::LARGE_INTEGER Cycles;
42 Вызывает QueryPerformanceCounter(&Cycles)
43 Возвращает Cycles.QuadPart
```

<a id="sym-1233918"></a>

## FWindowsPlatformTime::GetSecondsTimeOffset

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 46 · function

```
double FWindowsPlatformTime::GetSecondsTimeOffset()
```

AST · строки 46–49

```
48 Возвращает 16777216.0
```

<a id="sym-1233919"></a>

## FWindowsPlatformTime::SystemTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 51 · prototype

```
void FWindowsPlatformTime::SystemTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205415)

<a id="sym-1233920"></a>

## FWindowsPlatformTime::UtcTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 52 · prototype

```
void FWindowsPlatformTime::UtcTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205416)

<a id="sym-1233921"></a>

## FWindowsPlatformTime::UpdateCPUTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 54 · prototype

```
bool FWindowsPlatformTime::UpdateCPUTime(float DeltaTime)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205419)

<a id="sym-1233922"></a>

## FWindowsPlatformTime::UpdateThreadCPUTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 55 · prototype

```
bool FWindowsPlatformTime::UpdateThreadCPUTime(float=0.0)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205420)

<a id="sym-1233923"></a>

## FWindowsPlatformTime::AutoUpdateGameThreadCPUTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 56 · prototype

```
void FWindowsPlatformTime::AutoUpdateGameThreadCPUTime(double UpdateInterval)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205421)

<a id="sym-1233924"></a>

## FWindowsPlatformTime::GetCPUTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 57 · prototype

```
FCPUTime FWindowsPlatformTime::GetCPUTime()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205422)

<a id="sym-1233925"></a>

## FWindowsPlatformTime::GetThreadCPUTime

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 58 · prototype

```
FCPUTime FWindowsPlatformTime::GetThreadCPUTime()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205423)

<a id="sym-1233926"></a>

## FWindowsPlatformTime::GetLastIntervalThreadCPUTimeInSeconds

Source/Runtime/Core/Public/Windows/WindowsPlatformTime.h, строка 59 · prototype

```
double FWindowsPlatformTime::GetLastIntervalThreadCPUTimeInSeconds()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205424)

<a id="sym-1233927"></a>

## FWindowsSemaphore::UE_NONCOPYABLE

Source/Runtime/Core/Public/Windows/WindowsSemaphore.h, строка 13 · prototype

```
FWindowsSemaphore::UE_NONCOPYABLE(FWindowsSemaphore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1233928"></a>

## FWindowsSemaphore::FWindowsSemaphore

Source/Runtime/Core/Public/Windows/WindowsSemaphore.h, строка 15 · function

```
FWindowsSemaphore::FWindowsSemaphore(int32 InitialCount,int32 MaxCount)
```

AST · строки 15–19

```
16 Инициализирует — : Semaphore(CreateSemaphore(nullptr, InitialCount, MaxCount, nullptr))
18 Вызывает checkfSlow(Semaphore, TEXT("CreateSemaphore failed: %u"), GetLastError())
```

<a id="sym-1233929"></a>

## FWindowsSemaphore::~FWindowsSemaphore

Source/Runtime/Core/Public/Windows/WindowsSemaphore.h, строка 21 · function

```
FWindowsSemaphore::~FWindowsSemaphore()
```

Передаёт управление CloseHandle с аргументами Semaphore. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает CloseHandle(Semaphore)
```

<a id="sym-1233930"></a>

## FWindowsSemaphore::Acquire

Source/Runtime/Core/Public/Windows/WindowsSemaphore.h, строка 26 · function

```
void FWindowsSemaphore::Acquire()
```

AST · строки 26–30

```
28 Объявляет — DWORD Res = WaitForSingleObject(Semaphore, INFINITE);
29 Вызывает checkfSlow(Res == WAIT_OBJECT_0, TEXT("Acquiring semaphore failed: %d (%u)"), Res, GetLastError())
```

<a id="sym-1233931"></a>

## FWindowsSemaphore::TryAcquire

Source/Runtime/Core/Public/Windows/WindowsSemaphore.h, строка 32 · function

```
bool FWindowsSemaphore::TryAcquire(FTimespan Timeout=FTimespan::Zero ())
```

AST · строки 32–37

```
34 Объявляет — DWORD Res = WaitForSingleObject(Semaphore, (DWORD)Timeout.GetTotalMilliseconds());
35 Вызывает checkfSlow(Res == WAIT_OBJECT_0 || Res == WAIT_TIMEOUT, TEXT("Acquiring semaphore failed: %d (%u)"), Res, GetLastError())
36 Возвращает Res == WAIT_OBJECT_0
```

<a id="sym-1233932"></a>

## FWindowsSemaphore::Release

Source/Runtime/Core/Public/Windows/WindowsSemaphore.h, строка 39 · function

```
void FWindowsSemaphore::Release(int32 Count=1)
```

AST · строки 39–44

```
41 Вызывает checkfSlow(Count > 0, TEXT("Releasing semaphore with Count = %d, that should be greater than 0"), Count)
42 Объявляет — bool bRes = ReleaseSemaphore(Semaphore, Count, nullptr);
43 Вызывает checkfSlow(bRes, TEXT("Releasing semaphore for %d failed: %u"), Count, GetLastError())
```

<a id="sym-1233933"></a>

## __anon104afe7a0102

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 17 · function

```
__anon104afe7a0102(int32 Element)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает Element > 1 ? TArray<int32>{ Element - 1 } : TArray<int32>{}
```

<a id="sym-1233934"></a>

## __anon104afe7a0202

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 25 · function

```
__anon104afe7a0202(int32 Element)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает Element < 3 ? TArray<int32>{ Element + 1 } : TArray<int32>{}
```

<a id="sym-1233935"></a>

## __anon104afe7a0302

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 33 · function

```
__anon104afe7a0302(int32 Element)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает TArray<int32>{ 1 + Element % 2 }
```

<a id="sym-1233936"></a>

## __anon104afe7a0402

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 37 · function

```
__anon104afe7a0402(int32 Element)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает TArray<int32>{ 1 + Element % 2 }
```

<a id="sym-1233937"></a>

## Add

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 44 · prototype

```
Array. Add(Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233938"></a>

## __anon104afe7a0502

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 48 · function

```
__anon104afe7a0502(int32 Element)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает Element == 500 ? TArray<int32>{} : TArray<int32>{ 500 }
```

<a id="sym-1233939"></a>

## __anon104afe7a0602

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 78 · function

```
__anon104afe7a0602(int32 Element)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [&Links]
78 Объявляет — TArray<int32> Dependencies;
78 Вызывает Links.MultiFind(Element, Dependencies)
78 Возвращает Dependencies
```

<a id="sym-1233940"></a>

## __anon104afe7a0702

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 100 · function

```
__anon104afe7a0702(int32 Element)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&Links]
100 Объявляет — TArray<int32> Dependencies;
100 Вызывает Links.MultiFind(Element, Dependencies)
100 Возвращает Dependencies
```

<a id="sym-1233941"></a>

## __anon104afe7a0802

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 117 · function

```
__anon104afe7a0802(int32 Element)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [&Links]
117 Объявляет — TArray<int32> Dependencies;
117 Вызывает Links.MultiFind(Element, Dependencies)
117 Возвращает Dependencies
```

<a id="sym-1233942"></a>

## __anon104afe7a0902

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 135 · function

```
__anon104afe7a0902(int32 Element)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [&Links]
135 Объявляет — TArray<int32> Dependencies;
135 Вызывает Links.MultiFind(Element, Dependencies)
135 Возвращает Dependencies
```

<a id="sym-1233943"></a>

## __anon104afe7a0a02

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 156 · function

```
__anon104afe7a0a02(int32 Element)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [&Links]
156 Объявляет — TArray<int32> Dependencies;
156 Вызывает Links.MultiFind(Element, Dependencies)
156 Возвращает Dependencies
```

<a id="sym-1233944"></a>

## __anon104afe7a0b02

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 181 · function

```
__anon104afe7a0b02(int32 Element)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [&Links]
181 Объявляет — TArray<int32> Dependencies;
181 Вызывает Links.MultiFind(Element, Dependencies)
181 Возвращает Dependencies
```

<a id="sym-1233945"></a>

## __anon104afe7a0c02

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 226 · function

```
__anon104afe7a0c02(int32 Element)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [&Links]
226 Объявляет — TArray<int32> Dependencies;
226 Вызывает Links.MultiFind(Element, Dependencies)
226 Возвращает Dependencies
```

<a id="sym-1233946"></a>

## __anon104afe7a0d02

Source/Runtime/Core/Tests/Algo/TopologicalSort.cpp, строка 264 · function

```
__anon104afe7a0d02(int32 Element)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [&Links]
264 Объявляет — TArray<int32> Dependencies;
264 Вызывает Links.MultiFind(Element, Dependencies)
264 Возвращает Dependencies
```

<a id="sym-1233947"></a>

## SetNum

Source/Runtime/Core/Tests/Algo/UniqueTest.cpp, строка 23 · prototype

```
Array. SetNum(Unique (Array))
```

Реализация для этой записи пока не установлена.

<a id="sym-1233948"></a>

## SetNum

Source/Runtime/Core/Tests/Algo/UniqueTest.cpp, строка 28 · prototype

```
Array. SetNum(Unique (Array))
```

Реализация для этой записи пока не установлена.

<a id="sym-1233949"></a>

## SetNum

Source/Runtime/Core/Tests/Algo/UniqueTest.cpp, строка 33 · prototype

```
Array. SetNum(Unique (Array))
```

Реализация для этой записи пока не установлена.

<a id="sym-1233950"></a>

## SetNum

Source/Runtime/Core/Tests/Algo/UniqueTest.cpp, строка 67 · prototype

```
Array. SetNum(UniqueBy (Array,& FIntPair::Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1233951"></a>

## SetNum

Source/Runtime/Core/Tests/Algo/UniqueTest.cpp, строка 72 · prototype

```
Array. SetNum(UniqueBy (Array,& FIntPair::Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1233952"></a>

## SetNum

Source/Runtime/Core/Tests/Algo/UniqueTest.cpp, строка 77 · prototype

```
Array. SetNum(UniqueBy (Array,& FIntPair::Key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1233953"></a>

## AsyncTestUtils::__anonfdb217ce0102

Source/Runtime/Core/Tests/Async/AsyncTest.cpp, строка 16 · function

```
AsyncTestUtils::__anonfdb217ce0102
```

Лямбда AST · строки 16–18

```
16 Захват лямбды — []
17 Возвращает 123
```

<a id="sym-1233954"></a>

## AsyncTestUtils::__anonfdb217ce0202

Source/Runtime/Core/Tests/Async/AsyncTest.cpp, строка 22 · function

```
AsyncTestUtils::__anonfdb217ce0202
```

Лямбда AST · строки 22–24

```
22 Захват лямбды — []
23 Записывает в bHasVoidTaskFinished значение true
```

<a id="sym-1233955"></a>

## Get

Source/Runtime/Core/Tests/Async/AsyncTest.cpp, строка 64 · prototype

```
Future. Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233956"></a>

## __anonfdb217ce0302

Source/Runtime/Core/Tests/Async/AsyncTest.cpp, строка 77 · function

```
__anonfdb217ce0302
```

Лямбда AST · строки 77–80

```
77 Захват лямбды — [&]
78 Записывает в Completed значение true
79 Вызывает CompletedEvent->Trigger()
```

<a id="sym-1233957"></a>

## FPlatformProcess::ReturnSynchEventToPool

Source/Runtime/Core/Tests/Async/AsyncTest.cpp, строка 88 · prototype

```
FPlatformProcess::ReturnSynchEventToPool(CompletedEvent)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 935](symbols-1189.md#sym-1188607) · [строка 1202](symbols-1189.md#sym-1188621) · [строка 1996](symbols-1189.md#sym-1188665) · [строка 494](symbols-1191.md#sym-1190827)

<a id="sym-1233958"></a>

## AsyncWorkTestImpl::FInnerTask::DoWork

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 17 · function

```
void AsyncWorkTestImpl::FInnerTask::DoWork()
```

AST · строки 17–21

```
19 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInnerTask::DoWork)
20 Вызывает FPlatformProcess::Sleep(0.01f)
```

<a id="sym-1233959"></a>

## AsyncWorkTestImpl::FInnerTask::GetStatId

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 23 · function

```
TStatId AsyncWorkTestImpl::FInnerTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FInnerTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FInnerTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1233960"></a>

## AsyncWorkTestImpl::FOuterTask::DoWork

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 33 · function

```
void AsyncWorkTestImpl::FOuterTask::DoWork()
```

AST · строки 33–52

```
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOuterTask::DoWork)
37 Записывает в bIsOuterTaskRunning значение true
38 Объявляет — TArray<FAsyncTask<FInnerTask>> InnerTasks;
39 Вызывает InnerTasks.SetNum(InnerTaskCount)
41 Цикл — for (int32 Index = 0; Index < InnerTasks.Num(); ++Index)
43   Вызывает InnerTasks[Index].StartBackgroundTask(ThreadPool)
46 Цикл — for (int32 Index = 0; Index < InnerTasks.Num(); ++Index)
48   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOuterTask::EnsureCompletion)
49   Вызывает InnerTasks[Index].EnsureCompletion()
51 Записывает в bIsOuterTaskRunning значение false
```

<a id="sym-1233961"></a>

## AsyncWorkTestImpl::FOuterTask::GetStatId

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 54 · function

```
TStatId AsyncWorkTestImpl::FOuterTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRootTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRootTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1233962"></a>

## AsyncWorkTestImpl::FCompletionTask::DoWork

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 64 · function

```
void AsyncWorkTestImpl::FCompletionTask::DoWork()
```

AST · строки 64–76

```
66 Вызывает checkf(!bIsOuterTaskRunning, TEXT("We got picked by the busywait of the outer task we are going to wait on, we are now deadlocked"))
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompletionTask::DoWork)
73 Вызывает FPlatformProcess::Sleep(0.01f)
75 Вызывает OtherTask->EnsureCompletion()
```

<a id="sym-1233963"></a>

## AsyncWorkTestImpl::FCompletionTask::GetStatId

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 78 · function

```
TStatId AsyncWorkTestImpl::FCompletionTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCompletionTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCompletionTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1233964"></a>

## TRACE_CPUPROFILER_EVENT_SCOPE

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 88 · prototype

```
TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncWorkEnsureCompletionBusyWaitDeadLockTest::RunTest)
```

[Одноимённые определения макроса](macros.md#macro-1876)

Употребления имени в той же области · [строка 62](symbols-1190.md#sym-1189556) · [строка 91](symbols-1199.md#sym-1198630) · [строка 159](symbols-1199.md#sym-1198631) · [строка 222](symbols-1199.md#sym-1198632)

<a id="sym-1233965"></a>

## GetTask

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 96 · prototype

```
OuterTask. GetTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233966"></a>

## GetTask

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 97 · prototype

```
OuterTask. GetTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233967"></a>

## GetTask

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 103 · prototype

```
CompletionTasks[Index]. GetTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233968"></a>

## StartBackgroundTask

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 107 · prototype

```
OuterTask. StartBackgroundTask(ThreadPool,EQueuedWorkPriority::Normal,EQueuedWorkFlags::None)
```

Комментарий исходника

```
Start the task that all the other tasks will try to complete as fast as possible
```

<a id="sym-1233969"></a>

## StartBackgroundTask

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 123 · prototype

```
CompletionTasks[Index]. StartBackgroundTask(ThreadPool,EQueuedWorkPriority::Highest,QueuedWorkFlags)
```

Комментарий исходника

```
Use Highest priority so we have a chance to run before all the inner tasks are finished
```

<a id="sym-1233970"></a>

## EnsureCompletion

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 129 · prototype

```
CompletionTasks[Index]. EnsureCompletion(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233971"></a>

## EnsureCompletion

Source/Runtime/Core/Tests/Async/AsyncWorkTest.cpp, строка 131 · prototype

```
OuterTask. EnsureCompletion(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233972"></a>

## UE::MainMutex

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 35 · prototype

```
TExternalMutex<FExternalMutexTestParams> UE::MainMutex(ExternalState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233973"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 36 · prototype

```
MainMutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233974"></a>

## UE::__anon5bb254260102

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 43 · function

```
UE::__anon5bb254260102
```

Лямбда AST · строки 43–54

```
42 Захват лямбды — [&TasksComplete, &ExternalState, Index]
44 Объявляет — TExternalMutex<FExternalMutexTestParams> Mutex(ExternalState);
45 Цикл с условием — while (!Mutex.TryLock()) // spin on attempting to acquire the lock
47   Вызывает FPlatformProcess::YieldThread()
49 Вызывает CHECK(Mutex.IsLocked())
50 Вызывает CHECK(!Mutex.TryLock())
51 Вызывает CHECK(ExternalState.load() & ThirdBit)
52 Операция — TasksComplete++
53 Вызывает Mutex.Unlock()
```

<a id="sym-1233975"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 57 · prototype

```
MainMutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233976"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 67 · prototype

```
Thread. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233977"></a>

## UE::MainMutex

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 81 · prototype

```
TExternalMutex<FExternalMutexTestParams> UE::MainMutex(ExternalState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233978"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 82 · prototype

```
MainMutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233979"></a>

## UE::__anon5bb254260202

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 89 · function

```
UE::__anon5bb254260202
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [&TasksComplete, &ExternalState, Index]
90 Объявляет — TExternalMutex<FExternalMutexTestParams> Mutex(ExternalState);
91 Объявляет — TUniqueLock Lock(Mutex);
92 Вызывает CHECK(Mutex.IsLocked())
93 Вызывает CHECK(ExternalState.load() & ThirdBit)
94 Операция — TasksComplete++
```

<a id="sym-1233980"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 98 · prototype

```
MainMutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233981"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/ExternalMutexTest.cpp, строка 108 · prototype

```
Thread. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233982"></a>

## InheritedContextTests::GetAccessorFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 20 · function

```
bool InheritedContextTests::GetAccessorFlag()
```

AST · строки 20–20

```
20 Возвращает GAccessorFlag
```

<a id="sym-1233983"></a>

## InheritedContextTests::SetAccessorFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 21 · function

```
void InheritedContextTests::SetAccessorFlag(bool Value)
```

Выполняет присваивание GAccessorFlag из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в GAccessorFlag значение Value
```

<a id="sym-1233984"></a>

## InheritedContextTests::GetTime

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 30 · function

```
uint64 InheritedContextTests::GetTime()
```

Возвращает результат FPlatformTime::Cycles64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FPlatformTime::Cycles64()
```

<a id="sym-1233985"></a>

## InheritedContextTests::SumTime

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 32 · function

```
void InheritedContextTests::SumTime(const uint64 & Start,FTaskTime & Time)
```

AST · строки 32–42

```
34 Если (IsInGameThread())
36   Вызывает Time.GameThreadTime.fetch_add(FPlatformTime::Cycles64() - Start, std::memory_order_relaxed)
38 Иначе
40   Вызывает Time.WorkerThreadTime.fetch_add(FPlatformTime::Cycles64() - Start, std::memory_order_relaxed)
```

<a id="sym-1233986"></a>

## InheritedContextTests::__anon580605910102

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 51 · function

```
bool & InheritedContextTests::__anon580605910102()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает GTestFlag
```

<a id="sym-1233987"></a>

## InheritedContextTests::Guard

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 53 · prototype

```
TGuardValue<bool> InheritedContextTests::Guard(GTestFlag,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1233988"></a>

## InheritedContextTests::ActivateFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 56 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::ActivateFlag(GTestFlagExt)
```

Комментарий исходника

```
Activate extension - tasks launched here will capture GTestFlag
```

<a id="sym-1233989"></a>

## InheritedContextTests::__anon580605910202

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 62 · function

```
InheritedContextTests::__anon580605910202()
```

Лямбда AST · строки 62–79

```
61 Захват лямбды — [&EventA]
63 Вызывает CHECK(GTestFlag)
65 Объявляет — FTaskEvent EventB(TEXT("EventB"));
66 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { CHECK(GTestFlag); EventB.Trigger(); });
73 Вызывает EventB.Wait()
77 Вызывает TaskB.Wait()
78 Вызывает EventA.Trigger()
```

<a id="sym-1233990"></a>

## InheritedContextTests::__anon580605910202::__anon580605910302

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 67 · function

```
InheritedContextTests::__anon580605910202::__anon580605910302()
```

Лямбда AST · строки 67–71

```
66 Захват лямбды — [&EventB]
68 Вызывает CHECK(GTestFlag)
70 Вызывает EventB.Trigger()
```

<a id="sym-1233991"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 81 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233992"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 85 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1233993"></a>

## InheritedContextTests::__anon580605910402

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 96 · function

```
bool & InheritedContextTests::__anon580605910402()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает GTestFlag
```

<a id="sym-1233994"></a>

## InheritedContextTests::__anon580605910502

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 102 · function

```
InheritedContextTests::__anon580605910502()
```

Лямбда AST · строки 102–119

```
101 Захват лямбды — [&EventA]
103 Вызывает CHECK(GTestFlag)
105 Объявляет — FTaskEvent EventB(TEXT("EventB"));
106 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { CHECK(GTestFlag); EventB.Trigger(); });
113 Вызывает EventB.Wait()
117 Вызывает TaskB.Wait()
118 Вызывает EventA.Trigger()
```

<a id="sym-1233995"></a>

## InheritedContextTests::__anon580605910502::__anon580605910602

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 107 · function

```
InheritedContextTests::__anon580605910502::__anon580605910602()
```

Лямбда AST · строки 107–111

```
106 Захват лямбды — [&EventB]
108 Вызывает CHECK(GTestFlag)
110 Вызывает EventB.Trigger()
```

<a id="sym-1233996"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 121 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1233997"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 125 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1233998"></a>

## InheritedContextTests::__anon580605910702

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 134 · function

```
bool & InheritedContextTests::__anon580605910702()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает GTestFlag
```

<a id="sym-1233999"></a>

## InheritedContextTests::Guard

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 136 · prototype

```
TInheritedGuardValue<bool> InheritedContextTests::Guard(GTestFlagExt,GTestFlag,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234000"></a>

## InheritedContextTests::__anon580605910802

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 140 · function

```
InheritedContextTests::__anon580605910802()
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — [&EventA]
141 Вызывает CHECK(GTestFlag)
143 Вызывает EventA.Trigger()
```

