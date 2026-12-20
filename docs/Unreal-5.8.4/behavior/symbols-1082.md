# Записи 1081001–1082000

[По модулям](README.md) · [Предыдущий том](symbols-1081.md) · [Следующий том](symbols-1083.md)

<a id="sym-1081001"></a>

## FComplexPropertyNode::AsComplexNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1363 · function

```
FComplexPropertyNode * FComplexPropertyNode::AsComplexNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1363–1363

```
1363 Возвращает this
```

<a id="sym-1081002"></a>

## FComplexPropertyNode::AsComplexNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1364 · function

```
const FComplexPropertyNode * FComplexPropertyNode::AsComplexNode() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1364–1364

```
1364 Возвращает this
```

<a id="sym-1081003"></a>

## FComplexPropertyNode::AsStructureNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1366 · function

```
FStructurePropertyNode * FComplexPropertyNode::AsStructureNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1366–1366

```
1366 Возвращает nullptr
```

<a id="sym-1081004"></a>

## FComplexPropertyNode::AsStructureNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1367 · function

```
const FStructurePropertyNode * FComplexPropertyNode::AsStructureNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1367–1367

```
1367 Возвращает nullptr
```

<a id="sym-1081005"></a>

## FComplexPropertyNode::SetDisplayNameOverride

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1369 · prototype

```
void FComplexPropertyNode::SetDisplayNameOverride(const FText & InDisplayNameOverride)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080802)

<a id="sym-1081006"></a>

## FComplexPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1370 · prototype

```
FText FComplexPropertyNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080803)

<a id="sym-1081007"></a>

## FComplexPropertyNode::GetBaseStructure

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1372 · prototype

```
UStruct * FComplexPropertyNode::GetBaseStructure()
```

Явное объявление · строки 1372–1372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081008"></a>

## FComplexPropertyNode::GetBaseStructure

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1373 · prototype

```
const UStruct * FComplexPropertyNode::GetBaseStructure() const
```

Явное объявление · строки 1373–1373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081009"></a>

## FComplexPropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1376 · prototype

```
TArray<UStruct * > FComplexPropertyNode::GetAllStructures()
```

Явное объявление · строки 1376–1376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081010"></a>

## FComplexPropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1377 · prototype

```
TArray<const UStruct * > FComplexPropertyNode::GetAllStructures() const
```

Явное объявление · строки 1377–1377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081011"></a>

## FComplexPropertyNode::GetInstancesNum

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1379 · prototype

```
int32 FComplexPropertyNode::GetInstancesNum() const
```

Явное объявление · строки 1379–1379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081012"></a>

## FComplexPropertyNode::GetMemoryOfInstance

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1380 · prototype

```
uint8 * FComplexPropertyNode::GetMemoryOfInstance(int32 Index) const
```

Явное объявление · строки 1380–1380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081013"></a>

## FComplexPropertyNode::GetValuePtrOfInstance

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1385 · prototype

```
uint8 * FComplexPropertyNode::GetValuePtrOfInstance(int32 Index,const FProperty * InProperty,const FPropertyNode * InParentNode) const
```

Явное объявление · строки 1385–1385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081014"></a>

## FComplexPropertyNode::GetInstanceAsUObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1386 · prototype

```
TWeakObjectPtr<UObject> FComplexPropertyNode::GetInstanceAsUObject(int32 Index) const
```

Явное объявление · строки 1386–1386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081015"></a>

## FComplexPropertyNode::GetPropertyType

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1387 · prototype

```
EPropertyType FComplexPropertyNode::GetPropertyType() const
```

Явное объявление · строки 1387–1387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081016"></a>

## FComplexPropertyNode::Disconnect

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1389 · prototype

```
void FComplexPropertyNode::Disconnect()
```

Явное объявление · строки 1389–1389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081017"></a>

## FComplexPropertyNode::GenerateSingleChild

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1392 · prototype

```
TSharedPtr<FPropertyNode> FComplexPropertyNode::GenerateSingleChild(FName ChildPropertyName)
```

Явное объявление · строки 1392–1392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081018"></a>

## FPropertyPath::ToPropertyPathName

Source/Editor/PropertyEditor/Private/PropertyPath.cpp, строка 9 · function

```
TArray<UE::FPropertyPathName> FPropertyPath::ToPropertyPathName() const
```

AST · строки 9–66

```
11 Объявляет — using namespace UE;
13 Объявляет — TArray<FPropertyPathName> PathNames;
14 Объявляет — FPropertyPathName PathName;
16 Цикл — for (int32 PropIndex = 0; PropIndex < Properties.Num(); ++PropIndex)
18   Объявляет — const FPropertyInfo& Info = Properties[PropIndex];
19   Объявляет — FPropertyTypeNameBuilder TypeName;
20   Вызывает Info.Property->SaveTypeName(TypeName)
21   Объявляет — int32 ArrayIndex = Info.ArrayIndex;
23   Если (Info.Property->IsA<FArrayProperty>() || Info.Property->IsA<FSetProperty>() || Info.Property->IsA<FMapProperty>())
26     Операция — ++PropIndex
28     Если (PropIndex < Properties.Num())
30       Записывает в ArrayIndex значение Properties[PropIndex].ArrayIndex
34   Вызывает PathName.Push({ Info.Property->GetFName(), TypeName.Build(), ArrayIndex })
36   Если (PropIndex < Properties.Num())
38     Если (FMapProperty* AsMapProperty = CastField<FMapProperty>(Info.Property.Get()))
41       Объявляет — const FPropertyInfo& InnerInfo = Properties[PropIndex];
42       Если (InnerInfo.Property.Get() == AsMapProperty->KeyProp)
44         Вызывает PathName.Push({ UE::NAME_Key })
46       Иначе
46         Если (InnerInfo.Property.Get() == AsMapProperty->ValueProp)
48           Вызывает PathName.Push({ UE::NAME_Value })
53   Если (Info.Property->IsA<FObjectPropertyBase>())
55     Вызывает PathNames.Emplace(MoveTemp(PathName))
56     Вызывает PathName.Reset()
60 Если (!PathName.IsEmpty())
62   Вызывает PathNames.Emplace(MoveTemp(PathName))
65 Возвращает PathNames
```

<a id="sym-1081019"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogPropertyEditorPermissionList)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1081020"></a>

## operator ==

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 31 · function

```
bool operator ==(const FPropertyPermissionList::FPermissionListUpdate & A,const FPropertyPermissionList::FPermissionListUpdate & B)
```

AST · строки 31–34

```
33 Возвращает A.ObjectStruct == B.ObjectStruct && A.OwnerName == B.OwnerName
```

<a id="sym-1081021"></a>

## GetTypeHash

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 36 · function

```
uint32 GetTypeHash(const FPropertyPermissionList::FPermissionListUpdate & PermisisonList)
```

AST · строки 36–41

```
38 Возвращает HashCombine( GetTypeHash(PermisisonList.ObjectStruct), GetTypeHash(PermisisonList.OwnerName))
```

<a id="sym-1081022"></a>

## FPropertyPermissionList::FPropertyPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 43 · function

```
FPropertyPermissionList::FPropertyPermissionList()
```

AST · строки 43–50

```
45 Если (!IsRunningCommandlet())
47   Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FPropertyPermissionList::Tick), 1.0f)
49 Вызывает FCoreUObjectDelegates::OnObjectPostCDOCompiled.AddRaw(this, &FPropertyPermissionList::OnObjectPostCDOCompiled)
```

<a id="sym-1081023"></a>

## FPropertyPermissionList::~FPropertyPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 52 · function

```
FPropertyPermissionList::~FPropertyPermissionList()
```

AST · строки 52–59

```
54 Если (OnTickHandle.IsValid())
56   Вызывает FTSTicker::RemoveTicker(OnTickHandle)
58 Вызывает FCoreUObjectDelegates::OnObjectPostCDOCompiled.RemoveAll(this)
```

<a id="sym-1081024"></a>

## FPropertyPermissionList::Tick

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 61 · function

```
bool FPropertyPermissionList::Tick(float DeltaTime)
```

AST · строки 61–80

```
63 Объявляет — TArray<FPermissionListUpdate> PendingUpdatesCopy;
65 Объявляет — FWriteScopeLock _(PermissionListRW);
66 Если (PendingUpdates.Num() == 0)
68   Возвращает true
71 Записывает в PendingUpdatesCopy значение PendingUpdates.Array()
72 Вызывает PendingUpdates.Reset()
75 Перебор — for (const FPermissionListUpdate& PermissionListUpdate : PendingUpdatesCopy)
77   Вызывает PermissionListUpdatedDelegate.Broadcast(PermissionListUpdate.ObjectStruct, PermissionListUpdate.OwnerName)
79 Возвращает true
```

<a id="sym-1081025"></a>

## FPropertyPermissionList::OnObjectPostCDOCompiled

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 82 · function

```
void FPropertyPermissionList::OnObjectPostCDOCompiled(UObject * CDO,const FObjectPostCDOCompiledContext & Context)
```

AST · строки 82–94

```
84 Если (Context.bIsRegeneratingOnLoad)
87   Завершает вызов без значения
91 Объявляет — FWriteScopeLock _(PermissionListRW);
92 Вызывает ClearCacheForClass_NoLock(CDO->GetClass())
```

<a id="sym-1081026"></a>

## FPropertyPermissionList::ClearCacheAndQueueBroadcast_NoLock

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 96 · function

```
void FPropertyPermissionList::ClearCacheAndQueueBroadcast_NoLock(TSoftObjectPtr<const UStruct> ObjectStruct,FName OwnerName)
```

AST · строки 96–106

```
100 Вызывает CachedPropertyPermissionList.Reset()
102 Если (!bSuppressUpdateDelegate && OnTickHandle.IsValid())
104   Вызывает PendingUpdates.Add({ObjectStruct, OwnerName})
```

<a id="sym-1081027"></a>

## FPropertyPermissionList::ClearCacheForClass_NoLock

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 108 · function

```
void FPropertyPermissionList::ClearCacheForClass_NoLock(const UClass * Class)
```

AST · строки 108–122

```
110 Если (CachedPropertyPermissionList.Remove(Class) == 0)
113   Завершает вызов без значения
116 Объявляет — TArray<UClass*> DerivedClasses;
117 Вызывает GetDerivedClasses(Class, DerivedClasses, /*bRecursive*/false)
118 Перебор — for (const UClass* DerivedClass : DerivedClasses)
120   Вызывает ClearCacheForClass_NoLock(DerivedClass)
```

<a id="sym-1081028"></a>

## FPropertyPermissionList::AddPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 124 · function

```
void FPropertyPermissionList::AddPermissionList(TSoftObjectPtr<const UStruct> Struct,const FNamePermissionList & PermissionList,const EPropertyPermissionListRules Rules,const TConstArrayView<FName> InAdditionalOwnerNames)
```

AST · строки 124–142

```
126 Объявляет — FWriteScopeLock _(PermissionListRW);
128 Объявляет — FPropertyPermissionListEntry& Entry = RawPropertyPermissionList.FindOrAdd(Struct);
129 Записывает в Entry.PermissionList значение PermissionList
133 Записывает в Entry.AdditionalOwnerNames значение InAdditionalOwnerNames
136 Если (Entry.Rules > Rules)
138   Записывает в Entry.Rules значение Rules
141 Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct)
```

<a id="sym-1081029"></a>

## FPropertyPermissionList::AddPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 144 · function

```
void FPropertyPermissionList::AddPermissionList(TSoftObjectPtr<const UStruct> Struct,const FNamePermissionList & PermissionList,const EPropertyPermissionListRules Rules)
```

Передаёт управление AddPermissionList с аргументами Struct, PermissionList, Rules, {}. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает AddPermissionList(Struct, PermissionList, Rules, {})
```

<a id="sym-1081030"></a>

## FPropertyPermissionList::RemovePermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 149 · function

```
void FPropertyPermissionList::RemovePermissionList(TSoftObjectPtr<const UStruct> Struct)
```

AST · строки 149–157

```
151 Объявляет — FWriteScopeLock _(PermissionListRW);
153 Если (RawPropertyPermissionList.Remove(Struct) > 0)
155   Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct)
```

<a id="sym-1081031"></a>

## FPropertyPermissionList::ClearPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 159 · function

```
void FPropertyPermissionList::ClearPermissionList()
```

AST · строки 159–165

```
161 Объявляет — FWriteScopeLock _(PermissionListRW);
163 Вызывает RawPropertyPermissionList.Reset()
164 Вызывает ClearCacheAndQueueBroadcast_NoLock()
```

<a id="sym-1081032"></a>

## FPropertyPermissionList::UnregisterOwner

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 167 · function

```
void FPropertyPermissionList::UnregisterOwner(const FName Owner)
```

AST · строки 167–189

```
169 Объявляет — FWriteScopeLock _(PermissionListRW);
171 Объявляет — TArray<TSoftObjectPtr<const UStruct>> StructsToRemove;
173 Перебор — for (TPair<TSoftObjectPtr<const UStruct>, FPropertyPermissionListEntry>& Pair : RawPropertyPermissionList)
175   Вызывает Pair.Value.PermissionList.UnregisterOwner(Owner)
176   Вызывает Pair.Value.AdditionalOwnerNames.Remove(Owner)
177   Если (Pair.Value.AdditionalOwnerNames.Num() == 0 && Pair.Value.PermissionList.GetOwnerNames().Num() == 0)
179     Вызывает StructsToRemove.Add(Pair.Key)
183 Перебор — for (const TSoftObjectPtr<const UStruct>& StructToRemove : StructsToRemove)
185   Вызывает RawPropertyPermissionList.Remove(StructToRemove)
188 Вызывает ClearCacheAndQueueBroadcast_NoLock(nullptr, Owner)
```

<a id="sym-1081033"></a>

## FPropertyPermissionList::AddToAllowList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 191 · function

```
void FPropertyPermissionList::AddToAllowList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

AST · строки 191–200

```
193 Объявляет — FWriteScopeLock _(PermissionListRW);
195 Объявляет — FPropertyPermissionListEntry& Entry = RawPropertyPermissionList.FindOrAdd(Struct);
196 Если (Entry.PermissionList.AddAllowListItem(Owner, PropertyName))
198   Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct, Owner)
```

<a id="sym-1081034"></a>

## FPropertyPermissionList::AddToAllowList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 202 · function

```
void FPropertyPermissionList::AddToAllowList(TSoftObjectPtr<const UStruct> Struct,const TArray<FName> & PropertyNames,const FName Owner)
```

AST · строки 202–220

```
204 Объявляет — FWriteScopeLock _(PermissionListRW);
206 Объявляет — FPropertyPermissionListEntry& Entry = RawPropertyPermissionList.FindOrAdd(Struct);
207 Объявляет — bool bAddedItem = false;
208 Перебор — for (const FName& PropertyName : PropertyNames)
210   Если (Entry.PermissionList.AddAllowListItem(Owner, PropertyName))
212     Записывает в bAddedItem значение true
216 Если (bAddedItem)
218   Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct, Owner)
```

<a id="sym-1081035"></a>

## FPropertyPermissionList::RemoveFromAllowList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 222 · function

```
void FPropertyPermissionList::RemoveFromAllowList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

AST · строки 222–231

```
224 Объявляет — FWriteScopeLock _(PermissionListRW);
226 Объявляет — FPropertyPermissionListEntry& Entry = RawPropertyPermissionList.FindOrAdd(Struct);
227 Если (Entry.PermissionList.RemoveAllowListItem(Owner, PropertyName))
229   Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct, Owner)
```

<a id="sym-1081036"></a>

## FPropertyPermissionList::AddToDenyList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 233 · function

```
void FPropertyPermissionList::AddToDenyList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

AST · строки 233–242

```
235 Объявляет — FWriteScopeLock _(PermissionListRW);
237 Объявляет — FPropertyPermissionListEntry& Entry = RawPropertyPermissionList.FindOrAdd(Struct);
238 Если (Entry.PermissionList.AddDenyListItem(Owner, PropertyName))
240   Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct, Owner)
```

<a id="sym-1081037"></a>

## FPropertyPermissionList::RemoveFromDenyList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 244 · function

```
void FPropertyPermissionList::RemoveFromDenyList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

AST · строки 244–253

```
246 Объявляет — FWriteScopeLock _(PermissionListRW);
248 Объявляет — FPropertyPermissionListEntry& Entry = RawPropertyPermissionList.FindOrAdd(Struct);
249 Если (Entry.PermissionList.RemoveDenyListItem(Owner, PropertyName))
251   Вызывает ClearCacheAndQueueBroadcast_NoLock(Struct, Owner)
```

<a id="sym-1081038"></a>

## FPropertyPermissionList::RegisterCustomDetailsTreeNodePermissionDelegate

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 255 · function

```
void FPropertyPermissionList::RegisterCustomDetailsTreeNodePermissionDelegate(TSoftObjectPtr<const UStruct> Struct,FCustomDetailTreeNodePermissionDelegate InDelegate)
```

AST · строки 255–261

```
257 Если (Struct && InDelegate.IsBound())
259   Вызывает CustomDetailTreeNodePermissionDelegates.Add(Struct, InDelegate)
```

<a id="sym-1081039"></a>

## FPropertyPermissionList::UnregisterCustomDetailsTreeNodePermissionDelegate

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 263 · function

```
void FPropertyPermissionList::UnregisterCustomDetailsTreeNodePermissionDelegate(TSoftObjectPtr<const UStruct> Struct)
```

AST · строки 263–269

```
265 Если (Struct && CustomDetailTreeNodePermissionDelegates.Contains(Struct))
267   Вызывает CustomDetailTreeNodePermissionDelegates.Remove(Struct)
```

<a id="sym-1081040"></a>

## FPropertyPermissionList::SetEnabled

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 271 · function

```
void FPropertyPermissionList::SetEnabled(bool bEnable,bool bAnnounce)
```

AST · строки 271–282

```
273 Записывает в EnablePermissionList значение FDelegateEnablePathFilter::CreateLambda([bEnable]() { return bEnable; })
278 Если (bAnnounce)
280   Вызывает PermissionListEnabledDelegate.Broadcast()
```

<a id="sym-1081041"></a>

## FPropertyPermissionList::SetEnabled::__anon4464ea3b0102

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 274 · function

```
FPropertyPermissionList::SetEnabled::__anon4464ea3b0102()
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [bEnable]
275 Возвращает bEnable
```

<a id="sym-1081042"></a>

## FPropertyPermissionList::SetEnabled

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 284 · function

```
void FPropertyPermissionList::SetEnabled(const FDelegateEnablePathFilter & bEnable,bool bAnnounce)
```

AST · строки 284–292

```
286 Записывает в EnablePermissionList значение bEnable
288 Если (bAnnounce)
290   Вызывает PermissionListEnabledDelegate.Broadcast()
```

<a id="sym-1081043"></a>

## FPropertyPermissionList::ClearCache

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 294 · function

```
void FPropertyPermissionList::ClearCache()
```

AST · строки 294–299

```
296 Объявляет — FWriteScopeLock _(PermissionListRW);
298 Вызывает CachedPropertyPermissionList.Reset()
```

<a id="sym-1081044"></a>

## FPropertyPermissionList::HasFiltering

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 301 · function

```
bool FPropertyPermissionList::HasFiltering(const UStruct * ObjectStruct) const
```

AST · строки 301–309

```
303 Если (ObjectStruct && IsEnabled())
305   Объявляет — TSharedRef<const FCachedPermissionList> CachedPermissionList = GetCachedPermissionListEntryForStruct(ObjectStruct);
306   Возвращает CachedPermissionList->PermissionList->HasFiltering()
308 Возвращает false
```

<a id="sym-1081045"></a>

## FPropertyPermissionList::DoesPropertyPassFilter

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 311 · function

```
bool FPropertyPermissionList::DoesPropertyPassFilter(const UStruct * ObjectStruct,FName PropertyName) const
```

AST · строки 311–319

```
313 Если (ObjectStruct && IsEnabled())
315   Объявляет — TSharedRef<const FCachedPermissionList> CachedPermissionList = GetCachedPermissionListEntryForStruct(ObjectStruct);
316   Возвращает CachedPermissionList->PermissionList->PassesFilter(PropertyName)
318 Возвращает true
```

<a id="sym-1081046"></a>

## FPropertyPermissionList::DoesDetailTreeNodePassFilter

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 321 · function

```
bool FPropertyPermissionList::DoesDetailTreeNodePassFilter(const UStruct * ObjectStruct,TSharedRef<FDetailTreeNode> DetailTreeNode)
```

AST · строки 321–339

```
323 Если (ObjectStruct && IsEnabled())
325   Если (CustomDetailTreeNodePermissionDelegates.Contains(ObjectStruct) && CustomDetailTreeNodePermissionDelegates[ObjectStruct].IsBound())
327     Объявляет — TOptional<bool> CustomPermissionResult = CustomDetailTreeNodePermissionDelegates[ObjectStruct].Execute(DetailTreeNode);
328     Если (CustomPermissionResult.IsSet())
330       Возвращает CustomPermissionResult.GetValue()
334   Объявляет — TSharedRef<const FCachedPermissionList> CachedPermissionList = GetCachedPermissionListEntryForStruct(ObjectStruct);
335   Возвращает CachedPermissionList->PermissionList->PassesFilter(DetailTreeNode->GetNodeName())
338 Возвращает true
```

<a id="sym-1081047"></a>

## FPropertyPermissionList::GetCachedPermissionListForStructIfEnabled

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 341 · function

```
TSharedPtr<const FNamePermissionList> FPropertyPermissionList::GetCachedPermissionListForStructIfEnabled(const UStruct * Struct) const
```

AST · строки 341–348

```
343 Если (Struct && IsEnabled())
345   Возвращает GetCachedPermissionListEntryForStruct(Struct)->PermissionList
347 Возвращает nullptr
```

<a id="sym-1081048"></a>

## FPropertyPermissionList::GetCachedPermissionListEntryForStruct

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 350 · function

```
TSharedRef<const FPropertyPermissionList::FCachedPermissionList> FPropertyPermissionList::GetCachedPermissionListEntryForStruct(const UStruct * Struct) const
```

AST · строки 350–496

```
352 Вызывает check(Struct)
354 Ветка препроцессора — #if !UE_BUILD_SHIPPING
355   Если (!PropertyEditorPermissionList::ClassToDebug.IsEmpty())
357     Объявляет — FNameBuilder StructPathName;
358     Вызывает Struct->GetPathName(nullptr, StructPathName)
359     Если (StructPathName.ToView().Contains(PropertyEditorPermissionList::ClassToDebug))
361       Объявляет — bool bSetBreakpointHere = true;
366 Объявляет — TOptional<FPropertyPermissionListEntry> EntryCopy;
368 Объявляет — FReadScopeLock _(PermissionListRW);
371 Если (const TSharedRef<const FCachedPermissionList>* CachedPermissionListPtr = CachedPropertyPermissionList.Find(Struct))
373   Возвращает *CachedPermissionListPtr
377 Если (const FPropertyPermissionListEntry* Found = RawPropertyPermissionList.Find(Struct))
379   Вызывает EntryCopy.Emplace(*Found)
383 Объявляет — FNamePermissionList NewPermissionList;
385 Объявляет — auto AllowAllFields = [&NewPermissionList](const UStruct* InStruct, const EFieldIterationFlags InIterationFlags) { for (TFieldIterator<FProperty> Property(InStruct, InIterationFlags); Property; ++Property) { NewPermissionList.AddAllowListItem(PropertyEditorPermissionList::PropertyPermissionListOwner, Property->GetFName()); } if (PropertyEditorPermissionList::bSupportAllowAllFunctions) { for (TFieldIterator<UFunction> FunctionIter(InStruct, InIterationFlags); FunctionIter; ++FunctionIter) { UFunction* TestFunction = *FunctionIter; if ((TestFunction->ParmsSize == 0) && TestFunction->GetBoolMetaData(PropertyEditorPermissionList::NAME_CallInEditor)) { NewPermissionList.AddAllowListItem(PropertyEditorPermissionList::PropertyPermissionListOwner, TestFunction->GetFName()); } } } };
407 Объявляет — UStruct* SuperStruct = Struct->GetSuperStruct();
408 Объявляет — EPropertyPermissionListRules SuperEntryRule = EPropertyPermissionListRules::UseExistingPermissionList;
409 Если (SuperStruct)
411   Объявляет — TSharedRef<const FCachedPermissionList> SuperPermissionList = GetCachedPermissionListEntryForStruct(SuperStruct);
412   Записывает в SuperEntryRule значение SuperPermissionList->Rules
413   Вызывает NewPermissionList.Append(*SuperPermissionList->PermissionList)
417 Объявляет — const FPropertyPermissionListEntry* Entry = EntryCopy.GetPtrOrNull();
418 Объявляет — EPropertyPermissionListRules EntryRule = EPropertyPermissionListRules::UseExistingPermissionList;
419 Если (Entry)
423   Если (Entry->PermissionList.GetAllowList().Num() == 0 || Entry->Rules == EPropertyPermissionListRules::AllowListAllProperties)
425     Записывает в EntryRule значение EPropertyPermissionListRules::AllowListAllProperties
427   Иначе
427     Если (Entry->Rules == EPropertyPermissionListRules::AllowListAllSubclassProperties)
429       Записывает в EntryRule значение EPropertyPermissionListRules::AllowListAllSubclassProperties
432 Иначе
435   Записывает в EntryRule значение SuperEntryRule
439 Если (Entry)
441   Если (EntryRule == EPropertyPermissionListRules::AllowListAllProperties)
445     Если (NewPermissionList.GetAllowList().Num() > 0)
447       Вызывает AllowAllFields(Struct, EFieldIterationFlags::None)
451     Объявляет — FNamePermissionList DuplicatePermissionList = Entry->PermissionList;
453     Объявляет — TMap<FName, FPermissionListOwners>& AllowList = const_cast<TMap<FName, FPermissionListOwners>&>(DuplicatePermissionList.GetAllowList());
454     Вызывает AllowList.Empty()
455     Вызывает NewPermissionList.Append(DuplicatePermissionList)
457   Иначе
459     Вызывает check(Entry->PermissionList.GetAllowList().Num() > 0)
462     Если (SuperEntryRule == EPropertyPermissionListRules::AllowListAllProperties && NewPermissionList.GetAllowList().Num() == 0)
464       Вызывает check(SuperStruct)
465       Вызывает AllowAllFields(SuperStruct, EFieldIterationFlags::IncludeSuper)
467     Вызывает NewPermissionList.Append(Entry->PermissionList)
472 Объявляет — EPropertyPermissionListRules EntryRuleToPropagate = EntryRule;
473 Если ((!Entry || EntryRule == EPropertyPermissionListRules::AllowListAllProperties) && SuperEntryRule == EPropertyPermissionListRules::AllowListAllSubclassProperties)
475   Записывает в EntryRuleToPropagate значение EPropertyPermissionListRules::AllowListAllSubclassProperties
476   Если (NewPermissionList.GetAllowList().Num() > 0)
478     Вызывает AllowAllFields(Struct, EFieldIterationFlags::None)
483 Объявляет — FWriteScopeLock _(PermissionListRW);
486 Если (const TSharedRef<const FCachedPermissionList>* CachedPermissionListPtr = CachedPropertyPermissionList.Find(Struct))
488   Возвращает *CachedPermissionListPtr
491 Возвращает CachedPropertyPermissionList.Add(Struct, MakeShared<FCachedPermissionList>( MoveTemp(NewPermissionList), EntryRuleToPropagate ))
```

<a id="sym-1081049"></a>

## FPropertyPermissionList::GetCachedPermissionListEntryForStruct::__anon4464ea3b0202

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 387 · function

```
FPropertyPermissionList::GetCachedPermissionListEntryForStruct::__anon4464ea3b0202(const UStruct* InStruct, const EFieldIterationFlags InIterationFlags)
```

Лямбда AST · строки 387–404

```
386 Захват лямбды — [&NewPermissionList]
388 Цикл — for (TFieldIterator<FProperty> Property(InStruct, InIterationFlags); Property; ++Property)
390   Вызывает NewPermissionList.AddAllowListItem(PropertyEditorPermissionList::PropertyPermissionListOwner, Property->GetFName())
393 Если (PropertyEditorPermissionList::bSupportAllowAllFunctions)
395   Цикл — for (TFieldIterator<UFunction> FunctionIter(InStruct, InIterationFlags); FunctionIter; ++FunctionIter)
397     Объявляет — UFunction* TestFunction = *FunctionIter;
398     Если ((TestFunction->ParmsSize == 0) && TestFunction->GetBoolMetaData(PropertyEditorPermissionList::NAME_CallInEditor))
400       Вызывает NewPermissionList.AddAllowListItem(PropertyEditorPermissionList::PropertyPermissionListOwner, TestFunction->GetFName())
```

<a id="sym-1081050"></a>

## FPropertyPermissionList::HasSpecificList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 498 · function

```
bool FPropertyPermissionList::HasSpecificList(const UStruct * ObjectStruct) const
```

AST · строки 498–502

```
500 Объявляет — FReadScopeLock _(PermissionListRW);
501 Возвращает RawPropertyPermissionList.Find(ObjectStruct) != nullptr
```

<a id="sym-1081051"></a>

## FPropertyPermissionList::IsSpecificPropertyAllowListed

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 504 · function

```
bool FPropertyPermissionList::IsSpecificPropertyAllowListed(const UStruct * ObjectStruct,FName PropertyName) const
```

AST · строки 504–512

```
506 Объявляет — FReadScopeLock _(PermissionListRW);
507 Если (const FPropertyPermissionListEntry* Entry = RawPropertyPermissionList.Find(ObjectStruct))
509   Возвращает Entry->PermissionList.GetAllowList().Contains(PropertyName)
511 Возвращает false
```

<a id="sym-1081052"></a>

## FPropertyPermissionList::IsSpecificPropertyDenyListed

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 514 · function

```
bool FPropertyPermissionList::IsSpecificPropertyDenyListed(const UStruct * ObjectStruct,FName PropertyName) const
```

AST · строки 514–522

```
516 Объявляет — FReadScopeLock _(PermissionListRW);
517 Если (const FPropertyPermissionListEntry* Entry = RawPropertyPermissionList.Find(ObjectStruct))
519   Возвращает Entry->PermissionList.GetDenyList().Contains(PropertyName)
521 Возвращает false
```

<a id="sym-1081053"></a>

## FPropertyEditorPermissionList::Get

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 524 · function

```
FPropertyEditorPermissionList & FPropertyEditorPermissionList::Get()
```

Границы Ctags · строки 524–528

```
526 Объявляет — static FPropertyEditorPermissionList PermissionList;
527 Возвращает PermissionList
```

<a id="sym-1081054"></a>

## FPropertyEditorPermissionList::IsEnabledForPackage

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 530 · function

```
bool FPropertyEditorPermissionList::IsEnabledForPackage(const UPackage * Package) const
```

AST · строки 530–533

```
532 Возвращает !IsEnabledForPackageDelegate.IsBound() || IsEnabledForPackageDelegate.Execute(Package)
```

<a id="sym-1081055"></a>

## FHiddenPropertyPermissionList::Get

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 535 · function

```
FHiddenPropertyPermissionList & FHiddenPropertyPermissionList::Get()
```

Границы Ctags · строки 535–539

```
537 Объявляет — static FHiddenPropertyPermissionList PermissionList;
538 Возвращает PermissionList
```

<a id="sym-1081056"></a>

## FEnumValuePermissionList::AddPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 542 · function

```
void FEnumValuePermissionList::AddPermissionList(TSoftObjectPtr<const UEnum> Enum,const FNamePermissionList & InPermissionList)
```

AST · строки 542–546

```
544 Объявляет — FNamePermissionList& Entry = PermissionList.FindOrAdd(Enum);
545 Записывает в Entry значение InPermissionList
```

<a id="sym-1081057"></a>

## FEnumValuePermissionList::RemovePermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 548 · function

```
void FEnumValuePermissionList::RemovePermissionList(TSoftObjectPtr<const UEnum> Enum)
```

Передаёт управление PermissionList.Remove с аргументами Enum. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает PermissionList.Remove(Enum)
```

<a id="sym-1081058"></a>

## FEnumValuePermissionList::ClearPermissionList

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 553 · function

```
void FEnumValuePermissionList::ClearPermissionList()
```

Передаёт управление PermissionList.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает PermissionList.Reset()
```

<a id="sym-1081059"></a>

## FEnumValuePermissionList::DoesEnumValuePassFilter

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 558 · function

```
bool FEnumValuePermissionList::DoesEnumValuePassFilter(const UEnum * Enum,FName ValueName) const
```

AST · строки 558–571

```
560 Если (!bEnablePermissionList)
562   Возвращает true
565 Объявляет — const FNamePermissionList* Entry = PermissionList.Find(Enum);
566 Если (Entry)
568   Возвращает Entry->PassesFilter(ValueName)
570 Возвращает true
```

<a id="sym-1081060"></a>

## FEnumValuePermissionList::HasFiltering

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 573 · function

```
bool FEnumValuePermissionList::HasFiltering(const UEnum * Enum) const
```

AST · строки 573–582

```
575 Если (!bEnablePermissionList)
577   Возвращает false
580 Объявляет — const FNamePermissionList* Entry = PermissionList.Find(Enum);
581 Возвращает Entry != nullptr
```

<a id="sym-1081061"></a>

## FEnumValuePermissionList::Get

Source/Editor/PropertyEditor/Private/PropertyPermissionList.cpp, строка 584 · function

```
FEnumValuePermissionList & FEnumValuePermissionList::Get()
```

Границы Ctags · строки 584–588

```
586 Объявляет — static FEnumValuePermissionList Instance;
587 Возвращает Instance
```

<a id="sym-1081062"></a>

## FPropertyRestriction::IsValueHidden

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 8 · function

```
bool FPropertyRestriction::IsValueHidden(const FString & InValue) const
```

AST · строки 8–18

```
10 Перебор — for (const FString& Value : HiddenValues)
12   Если (InValue == Value)
14     Возвращает true
17 Возвращает false
```

<a id="sym-1081063"></a>

## FPropertyRestriction::IsValueDisabled

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 20 · function

```
bool FPropertyRestriction::IsValueDisabled(const FString & InValue) const
```

AST · строки 20–30

```
22 Перебор — for (const FString& Value : DisabledValues)
24   Если (InValue == Value)
26     Возвращает true
29 Возвращает false
```

<a id="sym-1081064"></a>

## FPropertyRestriction::AddHiddenValue

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 32 · function

```
void FPropertyRestriction::AddHiddenValue(FString InValue)
```

AST · строки 32–35

```
34 Вызывает HiddenValues.Add(MoveTemp(InValue))
```

<a id="sym-1081065"></a>

## FPropertyRestriction::AddDisabledValue

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 37 · function

```
void FPropertyRestriction::AddDisabledValue(FString InValue)
```

AST · строки 37–40

```
39 Вызывает DisabledValues.Add(MoveTemp(InValue))
```

<a id="sym-1081066"></a>

## FPropertyRestriction::AddClassFilter

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 42 · function

```
void FPropertyRestriction::AddClassFilter(TSharedRef<IClassViewerFilter> InValue)
```

AST · строки 42–45

```
44 Вызывает ClassViewFilter.Add(MoveTemp(InValue))
```

<a id="sym-1081067"></a>

## FPropertyRestriction::RemoveHiddenValue

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 47 · function

```
void FPropertyRestriction::RemoveHiddenValue(FString Value)
```

Передаёт управление HiddenValues.Remove с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает HiddenValues.Remove(Value)
```

<a id="sym-1081068"></a>

## FPropertyRestriction::RemoveDisabledValue

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 52 · function

```
void FPropertyRestriction::RemoveDisabledValue(FString Value)
```

Передаёт управление DisabledValues.Remove с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает DisabledValues.Remove(Value)
```

<a id="sym-1081069"></a>

## FPropertyRestriction::RemoveClassFilter

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 57 · function

```
void FPropertyRestriction::RemoveClassFilter(TSharedRef<IClassViewerFilter> Value)
```

Передаёт управление ClassViewFilter.Remove с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает ClassViewFilter.Remove(Value)
```

<a id="sym-1081070"></a>

## FPropertyRestriction::RemoveAll

Source/Editor/PropertyEditor/Private/PropertyRestriction.cpp, строка 62 · function

```
void FPropertyRestriction::RemoveAll()
```

AST · строки 62–67

```
64 Вызывает HiddenValues.Empty()
65 Вызывает DisabledValues.Empty()
66 Вызывает ClassViewFilter.Empty()
```

<a id="sym-1081071"></a>

## FPropertyRowGeneratorUtilities::FPropertyRowGeneratorUtilities

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 22 · function

```
FPropertyRowGeneratorUtilities::FPropertyRowGeneratorUtilities(FPropertyRowGenerator & InGenerator)
```

AST · строки 22–25

```
23 Инициализирует — : Generator(&InGenerator)
24 Пустое тело функции.
```

<a id="sym-1081072"></a>

## FPropertyRowGeneratorUtilities::ResetGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 27 · function

```
void FPropertyRowGeneratorUtilities::ResetGenerator()
```

Выполняет присваивание Generator из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в Generator значение nullptr
```

<a id="sym-1081073"></a>

## FPropertyRowGeneratorUtilities::GetNotifyHook

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 33 · function

```
class:FNotifyHook * FPropertyRowGeneratorUtilities::GetNotifyHook() const
```

AST · строки 33–36

```
35 Возвращает Generator != nullptr ? Generator->GetNotifyHook() : nullptr
```

<a id="sym-1081074"></a>

## FPropertyRowGeneratorUtilities::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 37 · function

```
bool FPropertyRowGeneratorUtilities::AreFavoritesEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-1081075"></a>

## FPropertyRowGeneratorUtilities::ToggleFavorite

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 42 · function

```
void FPropertyRowGeneratorUtilities::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1081076"></a>

## FPropertyRowGeneratorUtilities::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 43 · function

```
void FPropertyRowGeneratorUtilities::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1081077"></a>

## FPropertyRowGeneratorUtilities::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 44 · function

```
void FPropertyRowGeneratorUtilities::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

AST · строки 44–48

```
46 Вызывает checkf(Generator != nullptr, TEXT("Can not enqueue action, generator is no longer valid"))
47 Вызывает Generator->EnqueueDeferredAction(DeferredAction)
```

<a id="sym-1081078"></a>

## FPropertyRowGeneratorUtilities::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 49 · function

```
bool FPropertyRowGeneratorUtilities::IsPropertyEditingEnabled() const
```

AST · строки 49–52

```
51 Возвращает Generator != nullptr && Generator->IsPropertyEditingEnabled()
```

<a id="sym-1081079"></a>

## FPropertyRowGeneratorUtilities::ForceRefresh

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 54 · function

```
void FPropertyRowGeneratorUtilities::ForceRefresh()
```

AST · строки 54–60

```
56 Если (Generator != nullptr)
58   Вызывает Generator->ForceRefresh()
```

<a id="sym-1081080"></a>

## FPropertyRowGeneratorUtilities::RequestRefresh

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 61 · function

```
void FPropertyRowGeneratorUtilities::RequestRefresh()
```

AST · строки 61–67

```
63 Если (Generator != nullptr)
65   Вызывает Generator->RequestRefresh()
```

<a id="sym-1081081"></a>

## FPropertyRowGeneratorUtilities::RequestForceRefresh

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 68 · function

```
void FPropertyRowGeneratorUtilities::RequestForceRefresh()
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–72

```
71 Вызывает RequestRefresh()
```

<a id="sym-1081082"></a>

## FPropertyRowGeneratorUtilities::GetThumbnailPool

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 74 · function

```
TSharedPtr<class FAssetThumbnailPool> FPropertyRowGeneratorUtilities::GetThumbnailPool() const
```

AST · строки 74–79

```
76 Возвращает Generator != nullptr ? Generator->GetThumbnailPool() : TSharedPtr<class FAssetThumbnailPool>()
```

<a id="sym-1081083"></a>

## FPropertyRowGeneratorUtilities::NotifyStartedChangingProperties

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 81 · function

```
void FPropertyRowGeneratorUtilities::NotifyStartedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 81–87

```
83 Если (Generator != nullptr)
85   Вызывает Generator->OnNotifyStartedChangingProperties().Broadcast(PropertyChangedEvent)
```

<a id="sym-1081084"></a>

## FPropertyRowGeneratorUtilities::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 89 · function

```
void FPropertyRowGeneratorUtilities::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 89–95

```
91 Если (Generator)
93   Вызывает Generator->OnFinishedChangingProperties().Broadcast(PropertyChangedEvent)
```

<a id="sym-1081085"></a>

## FPropertyRowGeneratorUtilities::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 97 · function

```
bool FPropertyRowGeneratorUtilities::DontUpdateValueWhileEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1081086"></a>

## FPropertyRowGeneratorUtilities::GetSelectedObjects

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 99 · function

```
const TArray<TWeakObjectPtr<UObject>> & FPropertyRowGeneratorUtilities::GetSelectedObjects() const
```

Границы Ctags · строки 99–110

```
101 Если (Generator != nullptr)
103   Возвращает Generator->GetSelectedObjects()
105 Иначе
107   Объявляет — static TArray<TWeakObjectPtr<UObject>> NullSelectedObjects;
108   Возвращает NullSelectedObjects
```

<a id="sym-1081087"></a>

## FPropertyRowGeneratorUtilities::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 112 · function

```
bool FPropertyRowGeneratorUtilities::HasClassDefaultObject() const
```

AST · строки 112–115

```
114 Возвращает Generator != nullptr && Generator->HasClassDefaultObject()
```

<a id="sym-1081088"></a>

## FPropertyRowGeneratorUtilities::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 117 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyRowGeneratorUtilities::GetClassViewerFilters() const
```

Границы Ctags · строки 117–128

```
119 Если (Generator != nullptr)
121   Возвращает Generator->GetClassViewerFilters()
123 Иначе
125   Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> NullFilters;
126   Возвращает NullFilters
```

<a id="sym-1081089"></a>

## FPropertyRowGeneratorGenerationUtilities::FPropertyRowGeneratorGenerationUtilities

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 138 · function

```
FPropertyRowGeneratorGenerationUtilities::FPropertyRowGeneratorGenerationUtilities(FPropertyRowGenerator & InGenerator)
```

AST · строки 138–141

```
139 Инициализирует — : Generator(&InGenerator)
140 Пустое тело функции.
```

<a id="sym-1081090"></a>

## FPropertyRowGeneratorGenerationUtilities::ResetGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 143 · function

```
void FPropertyRowGeneratorGenerationUtilities::ResetGenerator()
```

Выполняет присваивание Generator из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в Generator значение nullptr
```

<a id="sym-1081091"></a>

## FPropertyRowGeneratorGenerationUtilities::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 148 · function

```
const FCustomPropertyTypeLayoutMap & FPropertyRowGeneratorGenerationUtilities::GetInstancedPropertyTypeLayoutMap() const
```

Возвращает результат Generator->GetInstancedPropertyTypeLayoutMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает Generator->GetInstancedPropertyTypeLayoutMap()
```

<a id="sym-1081092"></a>

## FPropertyRowGeneratorGenerationUtilities::RebuildTreeNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 153 · function

```
void FPropertyRowGeneratorGenerationUtilities::RebuildTreeNodes()
```

AST · строки 153–159

```
155 Если (Generator != nullptr)
157   Вызывает Generator->UpdateDetailRows()
```

<a id="sym-1081093"></a>

## FPropertyRowGenerator::FPropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 165 · function

```
FPropertyRowGenerator::FPropertyRowGenerator(const FPropertyRowGeneratorArgs & InArgs)
```

AST · строки 165–171

```
166 Инициализирует — : Args(InArgs) , PropertyUtilities(new FPropertyRowGeneratorUtilities(*this)) , PropertyGenerationUtilities(new FPropertyRowGeneratorGenerationUtilities(*this))
170 Записывает в CurrentFilter.bShowAllAdvanced значение true
```

<a id="sym-1081094"></a>

## FPropertyRowGenerator::FPropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 173 · function

```
FPropertyRowGenerator::FPropertyRowGenerator(const FPropertyRowGeneratorArgs & InArgs,TSharedPtr<FAssetThumbnailPool> InThumbnailPool)
```

AST · строки 173–179

```
174 Инициализирует — : Args(InArgs) , PropertyUtilities(new FPropertyRowGeneratorUtilities(*this)) , PropertyGenerationUtilities(new FPropertyRowGeneratorGenerationUtilities(*this))
178 Записывает в CurrentFilter.bShowAllAdvanced значение true
```

<a id="sym-1081095"></a>

## FPropertyRowGenerator::~FPropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 181 · function

```
FPropertyRowGenerator::~FPropertyRowGenerator()
```

AST · строки 181–185

```
183 Вызывает StaticCastSharedRef<FPropertyRowGeneratorUtilities>(PropertyUtilities)->ResetGenerator()
184 Вызывает StaticCastSharedRef<FPropertyRowGeneratorGenerationUtilities>(PropertyGenerationUtilities)->ResetGenerator()
```

<a id="sym-1081096"></a>

## FPropertyRowGenerator::SetObjects

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 187 · function

```
void FPropertyRowGenerator::SetObjects(const TArray<UObject * > & InObjects)
```

AST · строки 187–215

```
189 Вызывает PreSetObject(InObjects.Num(), /*bHasStructRoots=*/false)
191 Записывает в bViewingClassDefaultObject значение InObjects.Num() > 0 ? true : false
193 Вызывает SelectedObjects.Reset(InObjects.Num())
195 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < InObjects.Num(); ++ObjectIndex)
197   Объявляет — UObject* Object = InObjects[ObjectIndex];
199   Вызывает SelectedObjects.Add(Object)
201   Обновляет bViewingClassDefaultObject операцией &= с Object->HasAnyFlags(RF_ClassDefaultObject)
203   Если (Args.bAllowMultipleTopLevelObjects)
205     Вызывает check(RootPropertyNodes.Num() == InObjects.Num())
206     Вызывает RootPropertyNodes[ObjectIndex]->AsObjectNode()->AddObject(Object)
208   Иначе
210     Вызывает RootPropertyNodes[0]->AsObjectNode()->AddObject(Object)
214 Вызывает PostSetObject()
```

<a id="sym-1081097"></a>

## FPropertyRowGenerator::SetStructure

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 217 · function

```
void FPropertyRowGenerator::SetStructure(const TSharedPtr<FStructOnScope> & InStruct)
```

AST · строки 217–225

```
219 Вызывает PreSetObject(1, /*bHasStructRoots=*/true)
221 Вызывает check(RootPropertyNodes.Num() == 1)
222 Вызывает RootPropertyNodes[0]->AsStructureNode()->SetStructure(InStruct)
224 Вызывает PostSetObject()
```

<a id="sym-1081098"></a>

## FPropertyRowGenerator::SetStructure

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 227 · function

```
void FPropertyRowGenerator::SetStructure(const TSharedPtr<IStructureDataProvider> & InStructProvider)
```

AST · строки 227–235

```
229 Вызывает PreSetObject(1, /*bHasStructRoots=*/true)
231 Вызывает check(RootPropertyNodes.Num() == 1)
232 Вызывает RootPropertyNodes[0]->AsStructureNode()->SetStructure(InStructProvider)
234 Вызывает PostSetObject()
```

<a id="sym-1081099"></a>

## FPropertyRowGenerator::GetRootTreeNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 237 · function

```
const TArray<TSharedRef<IDetailTreeNode>> & FPropertyRowGenerator::GetRootTreeNodes() const
```

Границы Ctags · строки 237–240

```
239 Возвращает RootTreeNodes
```

<a id="sym-1081100"></a>

## FPropertyRowGenerator::FindTreeNode

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 242 · function

```
TSharedPtr<IDetailTreeNode> FPropertyRowGenerator::FindTreeNode(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 242–267

```
244 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
246   Объявляет — TArray<TSharedPtr<IDetailTreeNode>> NodesToCheck;
247   Вызывает NodesToCheck.Append(RootTreeNodes)
248   Объявляет — TSharedPtr<FPropertyNode> PropertyNodeWeAreAfter = StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode();
250   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
251   Цикл с условием — while(NodesToCheck.Num())
253     Объявляет — TSharedPtr<IDetailTreeNode> Node = NodesToCheck.Pop(EAllowShrinking::No);
254     Объявляет — TSharedPtr<FDetailTreeNode> TreeNodeImpl = StaticCastSharedPtr<FDetailTreeNode>(Node);
255     Объявляет — TSharedPtr<FPropertyNode> PropertyNode = TreeNodeImpl->GetPropertyNode();
257     Если (UNLIKELY(PropertyNode.IsValid() && PropertyNode == PropertyNodeWeAreAfter))
259       Возвращает Node
262     Вызывает Node->GetChildren(Children)
263     Вызывает NodesToCheck.Append(Children)
266 Возвращает nullptr
```

<a id="sym-1081101"></a>

## FPropertyRowGenerator::FindTreeNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 269 · function

```
TArray<TSharedPtr<IDetailTreeNode>> FPropertyRowGenerator::FindTreeNodes(const TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

AST · строки 269–315

```
271 Объявляет — TArray<TSharedPtr<IDetailTreeNode>> NodesToCheck;
272 Вызывает NodesToCheck.Append(RootTreeNodes)
275 Объявляет — TMap<TSharedPtr<FPropertyNode>, int32> PropertyNodesWeAreAfter;
276 Цикл — for (int32 Index = 0, NumHandle = PropertyHandles.Num(); Index < NumHandle; ++Index)
278   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandles[Index])->GetPropertyNode();
280   Вызывает ensure(!PropertyNodesWeAreAfter.Contains(PropertyNode))
281   Вызывает PropertyNodesWeAreAfter.Add(MoveTemp(PropertyNode), Index)
283 Объявляет — TArray<TSharedPtr<IDetailTreeNode>> Results;
284 Вызывает Results.AddDefaulted(PropertyHandles.Num())
286 Объявляет — int32 NumNotFound = Results.Num();
288 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
289 Цикл с условием — while (NodesToCheck.Num())
291   Объявляет — TSharedPtr<IDetailTreeNode> Node = NodesToCheck.Pop(EAllowShrinking::No);
292   Объявляет — TSharedPtr<FDetailTreeNode> TreeNodeImpl = StaticCastSharedPtr<FDetailTreeNode>(Node);
293   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = TreeNodeImpl->GetPropertyNode();
295   Если (PropertyNode.IsValid())
297     Если (int32* HandleIndex = PropertyNodesWeAreAfter.Find(PropertyNode))
299       Записывает в Results[*HandleIndex] значение Node
300       Операция — --NumNotFound
303     Вызывает check(NumNotFound >= 0)
304     Если (NumNotFound == 0)
306       Выходит из ближайшего цикла или switch — break;
310   Вызывает Node->GetChildren(Children)
311   Вызывает NodesToCheck.Append(Children)
314 Возвращает Results
```

<a id="sym-1081102"></a>

## FPropertyRowGenerator::RegisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 317 · function

```
void FPropertyRowGenerator::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 317–326

```
319 Вызывает check(Class)
321 Объявляет — FDetailLayoutCallback Callback;
322 Записывает в Callback.DetailLayoutDelegate значение DetailLayoutDelegate
323 Записывает в Callback.Order значение InstancedClassToDetailLayoutMap.Num()
325 Вызывает InstancedClassToDetailLayoutMap.Add(Class, Callback)
```

<a id="sym-1081103"></a>

## FPropertyRowGenerator::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 328 · function

```
void FPropertyRowGenerator::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 328–345

```
330 Объявляет — FPropertyTypeLayoutCallback Callback;
331 Записывает в Callback.PropertyTypeLayoutDelegate значение PropertyTypeLayoutDelegate
332 Записывает в Callback.PropertyTypeIdentifier значение Identifier
334 Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = InstancedTypeToLayoutMap.Find(PropertyTypeName);
335 Если (LayoutCallbacks)
337   Вызывает LayoutCallbacks->Add(Callback)
339 Иначе
341   Объявляет — FPropertyTypeLayoutCallbackList NewLayoutCallbacks;
342   Вызывает NewLayoutCallbacks.Add(Callback)
343   Вызывает InstancedTypeToLayoutMap.Add(PropertyTypeName, NewLayoutCallbacks)
```

<a id="sym-1081104"></a>

## FPropertyRowGenerator::UnregisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 347 · function

```
void FPropertyRowGenerator::UnregisterInstancedCustomPropertyLayout(UStruct * Class)
```

AST · строки 347–352

```
349 Вызывает check(Class)
351 Вызывает InstancedClassToDetailLayoutMap.Remove(Class)
```

<a id="sym-1081105"></a>

## FPropertyRowGenerator::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 354 · function

```
void FPropertyRowGenerator::UnregisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 354–362

```
356 Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = InstancedTypeToLayoutMap.Find(PropertyTypeName);
358 Если (LayoutCallbacks)
360   Вызывает LayoutCallbacks->Remove(Identifier)
```

<a id="sym-1081106"></a>

## FPropertyRowGenerator::InvalidateCachedState

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 364 · function

```
void FPropertyRowGenerator::InvalidateCachedState()
```

AST · строки 364–370

```
366 Перебор — for (const TSharedPtr<FComplexPropertyNode>& ComplexRootNode : RootPropertyNodes)
368   Вызывает ComplexRootNode->InvalidateCachedState()
```

<a id="sym-1081107"></a>

## FPropertyRowGenerator::FilterNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 372 · function

```
void FPropertyRowGenerator::FilterNodes(const TArray<FString> & InFilterStrings)
```

AST · строки 372–376

```
374 Записывает в CurrentFilter.FilterStrings значение InFilterStrings
375 Вызывает UpdateDetailRows()
```

<a id="sym-1081108"></a>

## FPropertyRowGenerator::Tick

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 378 · function

```
void FPropertyRowGenerator::Tick(float DeltaTime)
```

AST · строки 378–428

```
380 Перебор — for (TSharedPtr<IDetailCustomization>& Customization : CustomizationClassInstancesPendingDelete)
382   Вызывает ensure(Customization.IsUnique())
386 Перебор — for (TSharedPtr<FComplexPropertyNode>& PendingKillNode : RootNodesPendingKill)
388   Если (PendingKillNode.IsValid())
390     Вызывает PendingKillNode->Disconnect()
391     Вызывает PendingKillNode.Reset()
395 Вызывает RootNodesPendingKill.Empty()
396 Вызывает CustomizationClassInstancesPendingDelete.Empty()
398 Если (DeferredActions.Num() > 0)
401   Перебор — for (FSimpleDelegate& Action : DeferredActions)
403     Вызывает Action.ExecuteIfBound()
405   Вызывает DeferredActions.Empty()
408 Если (bRefreshPending)
410   Записывает в bRefreshPending значение false
412   Вызывает ForceRefresh()
415 Объявляет — bool bFullRefresh = ValidatePropertyNodes(RootPropertyNodes);
417 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
419   Если (LayoutData.DetailLayout.IsValid())
421     Если (!bFullRefresh)
423       Вызывает ValidatePropertyNodes(LayoutData.DetailLayout->GetExternalRootPropertyNodes())
425     Вызывает LayoutData.DetailLayout->Tick(DeltaTime)
```

<a id="sym-1081109"></a>

## FPropertyRowGenerator::GetStatId

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 430 · function

```
TStatId FPropertyRowGenerator::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPropertyRowGenerator, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPropertyRowGenerator, STATGROUP_Tickables)
```

<a id="sym-1081110"></a>

## FPropertyRowGenerator::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 435 · function

```
void FPropertyRowGenerator::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

Передаёт управление DeferredActions.Add с аргументами DeferredAction. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает DeferredActions.Add(DeferredAction)
```

<a id="sym-1081111"></a>

## FPropertyRowGenerator::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 440 · function

```
bool FPropertyRowGenerator::IsPropertyEditingEnabled() const
```

AST · строки 440–448

```
442 Если (!Args.bAllowEditingClassDefaultObjects)
444   Возвращает !bViewingClassDefaultObject
447 Возвращает true
```

<a id="sym-1081112"></a>

## FPropertyRowGenerator::ForceRefresh

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 450 · function

```
void FPropertyRowGenerator::ForceRefresh()
```

AST · строки 450–483

```
452 Объявляет — TArray<UObject*> NewObjectList;
453 Объявляет — TSharedPtr<IStructureDataProvider> StructureProvider = nullptr;
455 Перебор — for (const TSharedPtr<FComplexPropertyNode>& ComplexRootNode : RootPropertyNodes)
457   Если (FObjectPropertyNode* RootNode = ComplexRootNode->AsObjectNode())
460     Цикл — for (TPropObjectIterator Itor(RootNode->ObjectIterator()); Itor; ++Itor)
462       Объявляет — TWeakObjectPtr<UObject> Object = *Itor;
463       Если (Object.IsValid())
465         Вызывает NewObjectList.Add(Object.Get())
469   Иначе
469     Если (FStructurePropertyNode* StructRootNode = ComplexRootNode->AsStructureNode())
471       Записывает в StructureProvider значение StructRootNode->GetStructProvider()
475 Если (StructureProvider)
477   Вызывает SetStructure(StructureProvider)
479 Иначе
481   Вызывает SetObjects(NewObjectList)
```

<a id="sym-1081113"></a>

## FPropertyRowGenerator::GetThumbnailPool

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 485 · function

```
TSharedPtr<class FAssetThumbnailPool> FPropertyRowGenerator::GetThumbnailPool() const
```

AST · строки 485–488

```
487 Возвращает UThumbnailManager::Get().GetSharedThumbnailPool()
```

<a id="sym-1081114"></a>

## FPropertyRowGenerator::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 490 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyRowGenerator::GetClassViewerFilters() const
```

Границы Ctags · строки 490–495

```
493 Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> NotImplemented;
494 Возвращает NotImplemented
```

<a id="sym-1081115"></a>

## FPropertyRowGenerator::SetPropertyGenerationAllowListPaths

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 497 · function

```
void FPropertyRowGenerator::SetPropertyGenerationAllowListPaths(const TSet<FString> & InPropertyPathsToGeneratePropertyNodes)
```

Выполняет присваивание PropertyGenerationAllowListPaths из InPropertyPathsToGeneratePropertyNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–500

```
499 Записывает в PropertyGenerationAllowListPaths значение InPropertyPathsToGeneratePropertyNodes
```

<a id="sym-1081116"></a>

## FPropertyRowGenerator::PreSetObject

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 502 · function

```
void FPropertyRowGenerator::PreSetObject(int32 NumNewObjects,bool bHasStructRoots)
```

AST · строки 502–542

```
505 Перебор — for (TSharedPtr<FComplexPropertyNode>& RootNode : RootPropertyNodes)
507   Вызывает RootNodesPendingKill.Add(RootNode)
508   Если (FObjectPropertyNode* RootObjectNode = RootNode->AsObjectNode())
510     Вызывает RootObjectNode->RemoveAllObjects()
511     Вызывает RootObjectNode->ClearObjectPackageOverrides()
513   Иначе
515     Объявляет — FStructurePropertyNode* RootStructNode = RootNode->AsStructureNode();
516     Вызывает RootStructNode->RemoveStructure()
518   Вызывает RootNode->ClearCachedReadAddresses(true)
521 Вызывает RootPropertyNodes.Empty(NumNewObjects)
523 Если (!bHasStructRoots)
525   Если (Args.bAllowMultipleTopLevelObjects)
527     Цикл — for (int32 NewRootIndex = 0; NewRootIndex < NumNewObjects; ++NewRootIndex)
529       Вызывает RootPropertyNodes.Add(MakeShared<FObjectPropertyNode>())
532   Иначе
534     Вызывает RootPropertyNodes.Add(MakeShared<FObjectPropertyNode>())
537 Иначе
539   Вызывает RootPropertyNodes.Add(MakeShared<FStructurePropertyNode>())
```

<a id="sym-1081117"></a>

## FPropertyRowGenerator::PostSetObject

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 544 · function

```
void FPropertyRowGenerator::PostSetObject()
```

AST · строки 544–577

```
546 Объявляет — FPropertyNodeInitParams InitParams;
547 Записывает в InitParams.ParentNode значение nullptr
548 Записывает в InitParams.Property значение nullptr
549 Записывает в InitParams.ArrayOffset значение 0
550 Записывает в InitParams.ArrayIndex значение INDEX_NONE
551 Записывает в InitParams.bAllowChildren значение true
552 Записывает в InitParams.bForceHiddenPropertyVisibility значение FPropertySettings::Get().ShowHiddenProperties() || Args.bShouldShowHiddenProperties
554 Выбор ветви — switch (Args.DefaultsOnlyVisibility)
556   Ветка EEditDefaultsOnlyNodeVisibility::Hide
557     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение false
558     Выходит из ближайшего цикла или switch — break;
559   Ветка EEditDefaultsOnlyNodeVisibility::Show
560     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение true
561     Выходит из ближайшего цикла или switch — break;
562   Ветка EEditDefaultsOnlyNodeVisibility::Automatic
563     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение HasClassDefaultObject()
564     Выходит из ближайшего цикла или switch — break;
565   Ветка default
566     Вызывает check(false)
569 Перебор — for (TSharedPtr<FComplexPropertyNode>& ComplexRootNode : RootPropertyNodes)
571   Вызывает ComplexRootNode->InitNode(InitParams)
574 Вызывает UpdatePropertyMaps()
576 Вызывает UpdateDetailRows()
```

<a id="sym-1081118"></a>

## FPropertyRowGenerator::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 579 · function

```
const FCustomPropertyTypeLayoutMap & FPropertyRowGenerator::GetInstancedPropertyTypeLayoutMap() const
```

Границы Ctags · строки 579–582

```
581 Возвращает InstancedTypeToLayoutMap
```

<a id="sym-1081119"></a>

## FPropertyRowGenerator::UpdateDetailRows

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 584 · function

```
void FPropertyRowGenerator::UpdateDetailRows()
```

AST · строки 584–650

```
586 Вызывает RootTreeNodes.Reset()
588 Объявляет — FDetailNodeList InitialRootNodeList;
592 Цикл — for (int32 RootNodeIndex = 0; RootNodeIndex < RootPropertyNodes.Num(); ++RootNodeIndex)
594   Объявляет — TSharedPtr<FComplexPropertyNode>& RootPropertyNode = RootPropertyNodes[RootNodeIndex];
595   Если (RootPropertyNode.IsValid())
597     Вызывает RootPropertyNode->FilterNodes(CurrentFilter.FilterStrings)
598     Вызывает RootPropertyNode->ProcessSeenFlags(true)
600     Объявляет — TSharedPtr<FDetailLayoutBuilderImpl>& DetailLayout = DetailLayouts[RootNodeIndex].DetailLayout;
601     Если (DetailLayout.IsValid())
603       Объявляет — const FRootPropertyNodeList& ExternalPropertyNodeList = DetailLayout->GetExternalRootPropertyNodes();
604       Цикл — for (int32 NodeIndex = 0; NodeIndex < ExternalPropertyNodeList.Num(); ++NodeIndex)
606         Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ExternalPropertyNodeList[NodeIndex];
608         Если (PropertyNode.IsValid())
610           Вызывает PropertyNode->FilterNodes(CurrentFilter.FilterStrings)
611           Вызывает PropertyNode->ProcessSeenFlags(true)
615       Вызывает DetailLayout->FilterDetailLayout(CurrentFilter)
617       Объявляет — FDetailNodeList& LayoutRoots = DetailLayout->GetFilteredRootTreeNodes();
618       Если (LayoutRoots.Num() > 0)
623         Вызывает InitialRootNodeList.Append(LayoutRoots)
631 Перебор — for (TSharedRef<class FDetailTreeNode> RootNode : InitialRootNodeList)
633   Если (RootNode->ShouldShowOnlyChildren())
635     Объявляет — FDetailNodeList TreeNodes;
636     Вызывает RootNode->GetChildren(TreeNodes)
637     Перебор — for (auto& Node : TreeNodes)
639       Вызывает RootTreeNodes.Add(Node)
642   Иначе
644     Вызывает RootTreeNodes.Add(RootNode)
648 Вызывает RowsRefreshedDelegate.Broadcast()
```

<a id="sym-1081120"></a>

## FPropertyRowGenerator::UpdatePropertyMaps

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 652 · function

```
void FPropertyRowGenerator::UpdatePropertyMaps()
```

AST · строки 652–688

```
654 Вызывает RootTreeNodes.Empty()
656 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
660   Вызывает check(!LayoutData.DetailLayout.IsValid() || LayoutData.DetailLayout.IsUnique())
663   Вызывает CustomizationClassInstancesPendingDelete.Append(LayoutData.CustomizationClassInstances)
665   Перебор — for (auto ExternalRootNode : LayoutData.DetailLayout->GetExternalRootPropertyNodes())
667     Если (ExternalRootNode.IsValid())
669       Объявляет — FComplexPropertyNode* ComplexNode = ExternalRootNode->AsComplexNode();
670       Если (ComplexNode)
672         Вызывает ComplexNode->Disconnect()
678 Вызывает DetailLayouts.Empty(RootPropertyNodes.Num())
681 Вызывает DetailLayouts.AddDefaulted(RootPropertyNodes.Num())
683 Цикл — for (int32 RootNodeIndex = 0; RootNodeIndex < RootPropertyNodes.Num(); ++RootNodeIndex)
685   Объявляет — FDetailLayoutData& LayoutData = DetailLayouts[RootNodeIndex];
686   Вызывает UpdateSinglePropertyMap(RootPropertyNodes[RootNodeIndex], LayoutData)
```

<a id="sym-1081121"></a>

## FPropertyRowGenerator::UpdateSinglePropertyMap

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 690 · function

```
void FPropertyRowGenerator::UpdateSinglePropertyMap(TSharedPtr<FComplexPropertyNode> InRootPropertyNode,FDetailLayoutData & LayoutData)
```

AST · строки 690–715

```
693 Вызывает LayoutData.ClassToPropertyMap.Empty()
695 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> DetailLayout = MakeShareable(new FDetailLayoutBuilderImpl(InRootPropertyNode, LayoutData.ClassToPropertyMap, PropertyUtilities, PropertyGenerationUtilities, nullptr, false));
696 Вызывает DetailLayout->AddNodeVisibilityChangedHandler(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPropertyRowGenerator::LayoutNodeVisibilityChanged))
697 Записывает в LayoutData.DetailLayout значение DetailLayout
698 Вызывает LayoutData.DetailLayout->SetPropertyGenerationAllowListPaths(PropertyGenerationAllowListPaths)
700 Объявляет — TSharedPtr<FComplexPropertyNode> RootPropertyNode = InRootPropertyNode;
701 Вызывает check(RootPropertyNode.IsValid())
703 Объявляет — DetailLayoutHelpers::FUpdatePropertyMapArgs LayoutArgs;
705 Записывает в LayoutArgs.LayoutData значение &LayoutData
706 Записывает в LayoutArgs.InstancedPropertyTypeToDetailLayoutMap значение &InstancedTypeToLayoutMap
707 Записывает в LayoutArgs.bEnableFavoriteSystem значение false
708 Записывает в LayoutArgs.bUpdateFavoriteSystemOnly значение false
710 Вызывает DetailLayoutHelpers::UpdateSinglePropertyMapRecursive(*RootPropertyNode, NAME_None, RootPropertyNode.Get(), LayoutArgs)
712 Вызывает DetailLayoutHelpers::QueryCustomDetailLayout(LayoutData, InstancedClassToDetailLayoutMap, FOnGetDetailCustomizationInstance())
714 Вызывает LayoutData.DetailLayout->GenerateDetailLayout()
```

<a id="sym-1081122"></a>

## FPropertyRowGenerator::ValidatePropertyNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 718 · function

```
bool FPropertyRowGenerator::ValidatePropertyNodes(const FRootPropertyNodeList & PropertyNodeList)
```

AST · строки 718–755

```
720 Если (CustomValidatePropertyNodesFunction.IsBound())
722   Возвращает CustomValidatePropertyNodesFunction.Execute(PropertyNodeList)
725 Объявляет — bool bFullRefresh = false;
727 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
730   Если (FObjectPropertyNode* ObjectRoot = RootPropertyNode->AsObjectNode())
732     Вызывает ObjectRoot->PurgeKilledObjects()
735   Объявляет — EPropertyDataValidationResult Result = RootPropertyNode->EnsureDataIsValid();
736   Если (Result == EPropertyDataValidationResult::PropertiesChanged || Result == EPropertyDataValidationResult::EditInlineNewValueChanged)
738     Вызывает UpdatePropertyMaps()
739     Вызывает UpdateDetailRows()
740     Выходит из ближайшего цикла или switch — break;
742   Иначе
742     Если (Result == EPropertyDataValidationResult::ArraySizeChanged || Result == EPropertyDataValidationResult::ChildrenRebuilt)
744       Вызывает UpdateDetailRows()
746     Иначе
746       Если (Result == EPropertyDataValidationResult::ObjectInvalid)
748         Вызывает ForceRefresh()
749         Записывает в bFullRefresh значение true
750         Выходит из ближайшего цикла или switch — break;
754 Возвращает bFullRefresh
```

<a id="sym-1081123"></a>

## FPropertyRowGenerator::FindTreeNodeRecursive

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 757 · function

```
TSharedPtr<IDetailTreeNode> FPropertyRowGenerator::FindTreeNodeRecursive(const TSharedPtr<IDetailTreeNode> & StartNode,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 757–779

```
759 Объявляет — TSharedPtr<FDetailTreeNode> TreeNodeImpl = StaticCastSharedPtr<FDetailTreeNode>(StartNode);
761 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = TreeNodeImpl->GetPropertyNode();
762 Если (PropertyNode.IsValid() && PropertyNode == StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode())
764   Возвращает StartNode
767 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
768 Вызывает StartNode->GetChildren(Children)
769 Перебор — for (TSharedRef<IDetailTreeNode>& Child : Children)
771   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(Child, PropertyHandle);
772   Если (FoundNode.IsValid())
774     Возвращает FoundNode
778 Возвращает nullptr
```

<a id="sym-1081124"></a>

## FPropertyRowGenerator::LayoutNodeVisibilityChanged

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.cpp, строка 781 · function

```
void FPropertyRowGenerator::LayoutNodeVisibilityChanged()
```

Передаёт управление UpdateDetailRows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает UpdateDetailRows()
```

<a id="sym-1081125"></a>

## FPropertyNodeMap::FPropertyNodeMap

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 27 · function

```
FPropertyNodeMap::FPropertyNodeMap()
```

AST · строки 27–29

```
28 Инициализирует — : ParentProperty(NULL)
29 Пустое тело функции.
```

<a id="sym-1081126"></a>

## FPropertyNodeMap::Contains

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 37 · function

```
bool FPropertyNodeMap::Contains(FName PropertyName) const
```

Возвращает результат PropertyNameToNode.Contains с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает PropertyNameToNode.Contains(PropertyName)
```

<a id="sym-1081127"></a>

## FPropertyNodeMap::Add

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 42 · function

```
void FPropertyNodeMap::Add(FName PropertyName,TSharedPtr<FPropertyNode> & PropertyNode)
```

Передаёт управление PropertyNameToNode.Add с аргументами PropertyName, PropertyNode. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает PropertyNameToNode.Add(PropertyName, PropertyNode)
```

<a id="sym-1081128"></a>

## FPropertyRowGenerator::FPropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 74 · prototype

```
FPropertyRowGenerator::FPropertyRowGenerator(const FPropertyRowGeneratorArgs & InArgs)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081093)

<a id="sym-1081129"></a>

## FPropertyRowGenerator::FPropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 77 · prototype

```
FPropertyRowGenerator::FPropertyRowGenerator(const FPropertyRowGeneratorArgs & InArgs,TSharedPtr<FAssetThumbnailPool> InThumbnailPool)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081094)

<a id="sym-1081130"></a>

## FPropertyRowGenerator::~FPropertyRowGenerator

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 79 · prototype

```
FPropertyRowGenerator::~FPropertyRowGenerator()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081095)

<a id="sym-1081131"></a>

## FPropertyRowGenerator::DECLARE_DERIVED_EVENT

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 81 · prototype

```
FPropertyRowGenerator::DECLARE_DERIVED_EVENT(FPropertyRowGenerator,IPropertyRowGenerator::FOnRowsRefreshed,FOnRowsRefreshed)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1081132"></a>

## FPropertyRowGenerator::SetObjects

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 84 · prototype

```
void FPropertyRowGenerator::SetObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081096)

Комментарий исходника

```
IPropertyRowGenerator interface
```

<a id="sym-1081133"></a>

## FPropertyRowGenerator::SetStructure

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 85 · prototype

```
void FPropertyRowGenerator::SetStructure(const TSharedPtr<FStructOnScope> & InStruct)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081097)

<a id="sym-1081134"></a>

## FPropertyRowGenerator::SetStructure

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 86 · prototype

```
void FPropertyRowGenerator::SetStructure(const TSharedPtr<IStructureDataProvider> & InStructProvider)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081098)

<a id="sym-1081135"></a>

## FPropertyRowGenerator::GetSelectedObjects

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 87 · function

```
const TArray<TWeakObjectPtr<UObject>> & FPropertyRowGenerator::GetSelectedObjects() const
```

Границы Ctags · строки 87–87

```
87 Возвращает SelectedObjects
```

<a id="sym-1081136"></a>

## FPropertyRowGenerator::GetRootTreeNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 88 · prototype

```
const TArray<TSharedRef<IDetailTreeNode>> & FPropertyRowGenerator::GetRootTreeNodes() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081099)

<a id="sym-1081137"></a>

## FPropertyRowGenerator::FindTreeNode

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 89 · prototype

```
TSharedPtr<IDetailTreeNode> FPropertyRowGenerator::FindTreeNode(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081100)

<a id="sym-1081138"></a>

## FPropertyRowGenerator::FindTreeNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 90 · prototype

```
TArray<TSharedPtr<IDetailTreeNode>> FPropertyRowGenerator::FindTreeNodes(const TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081101)

<a id="sym-1081139"></a>

## FPropertyRowGenerator::OnRowsRefreshed

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 91 · function

```
FOnRowsRefreshed & FPropertyRowGenerator::OnRowsRefreshed()
```

Границы Ctags · строки 91–91

```
91 Возвращает RowsRefreshedDelegate
```

<a id="sym-1081140"></a>

## FPropertyRowGenerator::RegisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 92 · prototype

```
void FPropertyRowGenerator::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081102)

<a id="sym-1081141"></a>

## FPropertyRowGenerator::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 93 · prototype

```
void FPropertyRowGenerator::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081103)

<a id="sym-1081142"></a>

## FPropertyRowGenerator::UnregisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 94 · prototype

```
void FPropertyRowGenerator::UnregisterInstancedCustomPropertyLayout(UStruct * Class)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081104)

<a id="sym-1081143"></a>

## FPropertyRowGenerator::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 95 · prototype

```
void FPropertyRowGenerator::UnregisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081105)

<a id="sym-1081144"></a>

## FPropertyRowGenerator::SetCustomValidatePropertyNodesFunction

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 96 · function

```
void FPropertyRowGenerator::SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes InCustomValidatePropertyNodesFunction)
```

AST · строки 96–99

```
98 Записывает в CustomValidatePropertyNodesFunction значение MoveTemp(InCustomValidatePropertyNodesFunction)
```

<a id="sym-1081145"></a>

## FPropertyRowGenerator::SetPropertyGenerationAllowListPaths

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 101 · prototype

```
void FPropertyRowGenerator::SetPropertyGenerationAllowListPaths(const TSet<FString> & InPropertyGenerationAllowListPaths)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081115)

Комментарий исходника

```
This function sets property paths to generate PropertyNodes.This improves the performance for cases where PropertyView is only showing a few properties of the object by not generating all other PropertyNodes
```

<a id="sym-1081146"></a>

## FPropertyRowGenerator::InvalidateCachedState

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 102 · prototype

```
void FPropertyRowGenerator::InvalidateCachedState()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081106)

<a id="sym-1081147"></a>

## FPropertyRowGenerator::FilterNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 103 · prototype

```
void FPropertyRowGenerator::FilterNodes(const TArray<FString> & InFilterStrings)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081107)

<a id="sym-1081148"></a>

## FPropertyRowGenerator::GetTickableTickType

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 106 · function

```
ETickableTickType FPropertyRowGenerator::GetTickableTickType() const
```

AST · строки 106–106

```
106 Возвращает ETickableTickType::Always
```

<a id="sym-1081149"></a>

## FPropertyRowGenerator::Tick

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 107 · prototype

```
void FPropertyRowGenerator::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081108)

<a id="sym-1081150"></a>

## FPropertyRowGenerator::GetStatId

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 108 · prototype

```
TStatId FPropertyRowGenerator::GetStatId() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081109)

<a id="sym-1081151"></a>

## FPropertyRowGenerator::GetNotifyHook

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 111 · function

```
class:FNotifyHook * FPropertyRowGenerator::GetNotifyHook() const
```

AST · строки 111–111

```
111 Возвращает Args.NotifyHook
```

<a id="sym-1081152"></a>

## FPropertyRowGenerator::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 112 · prototype

```
void FPropertyRowGenerator::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081110)

<a id="sym-1081153"></a>

## FPropertyRowGenerator::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 113 · prototype

```
bool FPropertyRowGenerator::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081111)

<a id="sym-1081154"></a>

## FPropertyRowGenerator::ForceRefresh

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 114 · prototype

```
void FPropertyRowGenerator::ForceRefresh()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081112)

<a id="sym-1081155"></a>

## FPropertyRowGenerator::RequestRefresh

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 115 · function

```
void FPropertyRowGenerator::RequestRefresh()
```

Выполняет присваивание bRefreshPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–115

```
115 Записывает в bRefreshPending значение true
```

<a id="sym-1081156"></a>

## FPropertyRowGenerator::GetThumbnailPool

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 116 · prototype

```
TSharedPtr<class FAssetThumbnailPool> FPropertyRowGenerator::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081113)

<a id="sym-1081157"></a>

## FPropertyRowGenerator::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 117 · function

```
bool FPropertyRowGenerator::HasClassDefaultObject() const
```

AST · строки 117–117

```
117 Возвращает bViewingClassDefaultObject
```

<a id="sym-1081158"></a>

## FPropertyRowGenerator::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 118 · prototype

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyRowGenerator::GetClassViewerFilters() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081114)

<a id="sym-1081159"></a>

## FPropertyRowGenerator::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 120 · prototype

```
const FCustomPropertyTypeLayoutMap & FPropertyRowGenerator::GetInstancedPropertyTypeLayoutMap() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081118)

<a id="sym-1081160"></a>

## FPropertyRowGenerator::UpdateDetailRows

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 121 · prototype

```
void FPropertyRowGenerator::UpdateDetailRows()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081119)

<a id="sym-1081161"></a>

## FPropertyRowGenerator::OnNotifyStartedChangingProperties

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 122 · function

```
FOnNotifyStartedChangingProperties & FPropertyRowGenerator::OnNotifyStartedChangingProperties()
```

Границы Ctags · строки 122–122

```
122 Возвращает OnNotifyStartedChangingPropertiesDelegate
```

<a id="sym-1081162"></a>

## FPropertyRowGenerator::OnFinishedChangingProperties

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 123 · function

```
FOnFinishedChangingProperties & FPropertyRowGenerator::OnFinishedChangingProperties()
```

Границы Ctags · строки 123–123

```
123 Возвращает OnFinishedChangingPropertiesDelegate
```

<a id="sym-1081163"></a>

## FPropertyRowGenerator::PreSetObject

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 126 · prototype

```
void FPropertyRowGenerator::PreSetObject(int32 NumNewObjects,bool bHasStructRoots)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081116)

<a id="sym-1081164"></a>

## FPropertyRowGenerator::PostSetObject

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 127 · prototype

```
void FPropertyRowGenerator::PostSetObject()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081117)

<a id="sym-1081165"></a>

## FPropertyRowGenerator::UpdatePropertyMaps

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 128 · prototype

```
void FPropertyRowGenerator::UpdatePropertyMaps()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081120)

<a id="sym-1081166"></a>

## FPropertyRowGenerator::UpdateSinglePropertyMap

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 129 · prototype

```
void FPropertyRowGenerator::UpdateSinglePropertyMap(TSharedPtr<FComplexPropertyNode> InRootPropertyNode,FDetailLayoutData & LayoutData)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081121)

<a id="sym-1081167"></a>

## FPropertyRowGenerator::ValidatePropertyNodes

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 130 · prototype

```
bool FPropertyRowGenerator::ValidatePropertyNodes(const FRootPropertyNodeList & PropertyNodeList)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081122)

<a id="sym-1081168"></a>

## FPropertyRowGenerator::FindTreeNodeRecursive

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 131 · prototype

```
TSharedPtr<IDetailTreeNode> FPropertyRowGenerator::FindTreeNodeRecursive(const TSharedPtr<IDetailTreeNode> & StartNode,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081123)

<a id="sym-1081169"></a>

## FPropertyRowGenerator::LayoutNodeVisibilityChanged

Source/Editor/PropertyEditor/Private/PropertyRowGenerator.h, строка 132 · prototype

```
void FPropertyRowGenerator::LayoutNodeVisibilityChanged()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081124)

<a id="sym-1081170"></a>

## FPropertyTextUtilities::PropertyToTextHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.cpp, строка 13 · function

```
void FPropertyTextUtilities::PropertyToTextHelper(FString & OutString,const FPropertyNode * InPropertyNode,const FProperty * Property,const uint8 * ValueAddress,UObject * Object,EPropertyPortFlags PortFlags)
```

AST · строки 13–23

```
15 Если (InPropertyNode->GetArrayIndex() != INDEX_NONE || Property->ArrayDim == 1)
17   Вызывает Property->ExportText_Direct(OutString, ValueAddress, ValueAddress, Object, PortFlags)
19 Иначе
21   Вызывает FArrayProperty::ExportTextInnerItem(OutString, Property, ValueAddress, Property->ArrayDim, ValueAddress, Property->ArrayDim, Object, PortFlags)
```

<a id="sym-1081171"></a>

## FPropertyTextUtilities::PropertyToTextHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.cpp, строка 25 · function

```
void FPropertyTextUtilities::PropertyToTextHelper(FString & OutString,const FPropertyNode * InPropertyNode,const FProperty * Property,const FObjectBaseAddress & ObjectAddress,EPropertyPortFlags PortFlags)
```

Передаёт управление PropertyToTextHelper с аргументами OutString, InPropertyNode, Property, ObjectAddress.BaseAddress, ObjectAddress.Object, PortFlags. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает PropertyToTextHelper(OutString, InPropertyNode, Property, ObjectAddress.BaseAddress, ObjectAddress.Object, PortFlags)
```

<a id="sym-1081172"></a>

## FPropertyTextUtilities::TextToPropertyHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.cpp, строка 30 · function

```
void FPropertyTextUtilities::TextToPropertyHelper(const TCHAR * Buffer,const FPropertyNode * InPropertyNode,const FProperty * Property,uint8 * ValueAddress,UObject * Object,EPropertyPortFlags PortFlags)
```

AST · строки 30–40

```
32 Если (InPropertyNode->GetArrayIndex() != INDEX_NONE || Property->ArrayDim == 1)
34   Вызывает Property->ImportText_Direct(Buffer, ValueAddress, Object, PortFlags)
36 Иначе
38   Вызывает FArrayProperty::ImportTextInnerItem(Buffer, Property, ValueAddress, PortFlags, Object)
```

<a id="sym-1081173"></a>

## FPropertyTextUtilities::TextToPropertyHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.cpp, строка 42 · function

```
void FPropertyTextUtilities::TextToPropertyHelper(const TCHAR * Buffer,const FPropertyNode * InPropertyNode,const FProperty * Property,const FObjectBaseAddress & ObjectAddress,EPropertyPortFlags PortFlags)
```

Передаёт управление TextToPropertyHelper с аргументами Buffer, InPropertyNode, Property, ObjectAddress.BaseAddress, ObjectAddress.Object, PortFlags. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает TextToPropertyHelper(Buffer, InPropertyNode, Property, ObjectAddress.BaseAddress, ObjectAddress.Object, PortFlags)
```

<a id="sym-1081174"></a>

## FPropertyTextUtilities::PropertyToTextHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.h, строка 17 · prototype

```
void FPropertyTextUtilities::PropertyToTextHelper(FString & OutString,const FPropertyNode * InPropertyNode,const FProperty * Property,const uint8 * ValueAddress,UObject * Object,EPropertyPortFlags PortFlags)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081170)

<a id="sym-1081175"></a>

## FPropertyTextUtilities::PropertyToTextHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.h, строка 18 · prototype

```
void FPropertyTextUtilities::PropertyToTextHelper(FString & OutString,const FPropertyNode * InPropertyNode,const FProperty * Property,const FObjectBaseAddress & ObjectAddress,EPropertyPortFlags PortFlags)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081171)

<a id="sym-1081176"></a>

## FPropertyTextUtilities::TextToPropertyHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.h, строка 19 · prototype

```
void FPropertyTextUtilities::TextToPropertyHelper(const TCHAR * Buffer,const FPropertyNode * InPropertyNode,const FProperty * Property,uint8 * ValueAddress,UObject * Object,EPropertyPortFlags PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081172)

<a id="sym-1081177"></a>

## FPropertyTextUtilities::TextToPropertyHelper

Source/Editor/PropertyEditor/Private/PropertyTextUtilities.h, строка 20 · prototype

```
void FPropertyTextUtilities::TextToPropertyHelper(const TCHAR * Buffer,const FPropertyNode * InPropertyNode,const FProperty * Property,const FObjectBaseAddress & ObjectAddress,EPropertyPortFlags PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081173)

<a id="sym-1081178"></a>

## SConstrainedBox::Construct

Source/Editor/PropertyEditor/Private/SConstrainedBox.cpp, строка 10 · function

```
void SConstrainedBox::Construct(const FArguments & InArgs)
```

AST · строки 10–19

```
12 Записывает в MinWidth значение InArgs._MinWidth
13 Записывает в MaxWidth значение InArgs._MaxWidth
15 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1081179"></a>

## SConstrainedBox::ComputeDesiredSize

Source/Editor/PropertyEditor/Private/SConstrainedBox.cpp, строка 21 · function

```
FVector2D SConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 21–42

```
23 Объявляет — const float MinWidthVal = MinWidth.Get().Get(0.0f);
24 Объявляет — const float MaxWidthVal = MaxWidth.Get().Get(0.0f);
26 Если (MinWidthVal == 0.0f && MaxWidthVal == 0.0f)
28   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
30 Иначе
32   Объявляет — FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
34   Объявляет — double XVal = FMath::Max(MinWidthVal, ChildSize.X);
35   Если (MaxWidthVal > MinWidthVal)
37     Записывает в XVal значение FMath::Min(MaxWidthVal, XVal)
40   Возвращает FVector2D(XVal, ChildSize.Y)
```

<a id="sym-1081180"></a>

## SConstrainedBox::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SConstrainedBox.h, строка 17 · function

```
SConstrainedBox::SLATE_BEGIN_ARGS(SConstrainedBox)
```

AST · строки 17–20

```
18 Инициализирует — : _MinWidth() , _MaxWidth()
20 Пустое тело функции.
```

<a id="sym-1081181"></a>

## SConstrainedBox::SLATE_DEFAULT_SLOT

Source/Editor/PropertyEditor/Private/SConstrainedBox.h, строка 21 · prototype

```
SConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1081182"></a>

## SConstrainedBox::ComputeDesiredSize

Source/Editor/PropertyEditor/Private/SConstrainedBox.h, строка 27 · prototype

```
FVector2D SConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081179)

<a id="sym-1081183"></a>

## SDetailCategoryTableRow::Construct

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 24 · function

```
void SDetailCategoryTableRow::Construct(const FArguments & InArgs,TSharedRef<FDetailTreeNode> InOwnerTreeNode,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST с фрагментами · строки 24–223

```
26 Записывает в OwnerTreeNode значение InOwnerTreeNode
28 Записывает в DisplayName значение InArgs._DisplayName
29 Записывает в bIsInnerCategory значение InArgs._InnerCategory
30 Записывает в bShowBorder значение InArgs._ShowBorder
31 Записывает в bShowHeader значение InArgs._ShowHeader
32 Записывает в bIsEmpty значение InArgs._IsEmpty
34 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = InOwnerTreeNode->GetDetailsViewSharedPtr();
35 Объявляет — FDetailColumnSizeData& ColumnSizeData = DetailsView->GetColumnSizeData();
36 Записывает в DisplayManager значение DetailsView->GetDisplayManager()
38 Если (DisplayManager.IsValid() && DisplayManager->GetDetailsViewStyle())
40   Записывает в DetailsViewStyle значение DisplayManager->GetDetailsViewStyle()
43 Если (DisplayManager.IsValid())
45   Вызывает DisplayManager->SetIsOuterCategory( !bIsInnerCategory )
48 Вызывает PulseAnimation.AddCurve(0.0f, UE::PropertyEditor::Private::PulseAnimationLength, ECurveEaseFunction::CubicInOut)
49 Записывает в CopyAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailCategoryTableRow::OnCopyCategory)
50 Записывает в CopyAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailCategoryTableRow::CanCopyCategory)
52 Если (InArgs._PasteFromText.IsValid())
54   Записывает в OnPasteFromTextDelegate значение InArgs._PasteFromText
56 Если (InArgs._CopyToText.IsValid())
58   Записывает в OnCopyToTextDelegate значение InArgs._CopyToText
61 Записывает в PasteAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailCategoryTableRow::OnPasteCategory)
62 Записывает в PasteAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailCategoryTableRow::CanPasteCategory)
64 Записывает в ResetToDefault.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailCategoryTableRow::OnResetToDefaultCategory)
65 Записывает в ResetToDefault.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailCategoryTableRow::CanResetToDefaultCategory)
67 Объявляет — TSharedRef<SHorizontalBox> HeaderBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SDetailRowIndent, SharedThis(this)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SDetailExpanderArrow, SharedThis(this)) //if this is a stub category .Visibility_Lambda([this] { if (bIsEmpty) { return EVisibility::Hidden; } return EVisibility::Visible; }) ];
93 Если (!InArgs._WholeRowHeaderContent)
95   Операция — HeaderBox->AddSlot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .FillWidth(1) [ SNew(STextBlock) .Text(InArgs._DisplayName) .Font(FAppStyle::Get().GetFontStyle(bIsInnerCategory ? PropertyEditorConstants::PropertyFontStyle : PropertyEditorConstants::CategoryFontStyle)) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ]
107 Если (InArgs._HeaderContent.IsValid())
109   Операция — HeaderBox->AddSlot() .VAlign(VAlign_Center) .FillWidth(1) [ InArgs._HeaderContent.ToSharedRef() ]
117 Записывает в OwnerTableViewWeak значение InOwnerTableView
119 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DisplayManager->CanConstructPropertyUpdatedWidgetBuilder())
122 Объявляет — TSharedPtr<FPropertyNode> Node = InOwnerTreeNode->GetPropertyNode();
123 Объявляет — FConstructPropertyUpdatedWidgetBuilderArgs Args;
124 Записывает в Args.InvalidateCachedState значение FExecuteAction::CreateSPLambda(this, [DetailsView] { if (DetailsView.IsValid()) { DetailsView->InvalidateCachedState(); } })
132 Записывает в Args.ResetToDefaultAction значение FExecuteAction::CreateSPLambda(this, [this] { if(ResetToDefault.CanExecute()) { ResetToDefault.Execute(); } if (TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin()) { if (TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePinned->GetDetailsViewSharedPtr()) { DetailsView->RequestForceRefresh(); } } })
147 Записывает в Args.PropertyPath значение nullptr
148 Записывает в Args.Category значение InOwnerTreeNode->GetNodeName()
149 Записывает в Args.Objects значение InArgs._Objects
151 Записывает в PropertyUpdatedWidgetBuilder значение DisplayManager->ConstructPropertyUpdatedWidgetBuilder(Args)
152 Если (PropertyUpdatedWidgetBuilder.IsValid())
154   Объявляет — TAttribute<bool> IsHovered = TAttribute<bool>::CreateSP( this, &SDetailCategoryTableRow::IsHovered);
155   Вызывает PropertyUpdatedWidgetBuilder->Bind_IsRowHovered(IsHovered)
158 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding_Lambda([this] { return DetailsViewStyle ? DetailsViewStyle->GetRowPadding(!bIsInnerCategory) : 0; }) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(this, &SDetailCategoryTableRow::GetBackgroundImage) .BorderBackgroundColor(this, &SDetailCategoryTableRow::GetInnerBackgroundColor) .Padding(0.0f) .Visibility(bShowHeader ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SBox) .MinDesiredHeight(PropertyEditorConstants::PropertyRowHeight) [ HeaderBox ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ SNew(SBorder) .BorderImage(new FSlateColorBrush(FLinearColor::Transparent)) .Visibility(EVisibility::Visible) .Padding_Lambda([this] { return DetailsViewStyle ? DetailsViewStyle->GetCategoryButtonsMargin() : 0; }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ PropertyUpdatedWidgetBuilder.IsValid() ? PropertyUpdatedWidgetBuilder-> Bind_IsVisible(TAttribute<EVisibility>::CreateLambda([this] { return EVisibility::Visible; })) .GenerateWidget().ToSharedRef() : SNullWidget::NullWidget ] ] ] ] ];
217 Вызывает STableRow< TSharedPtr< FDetailTreeNode > >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-1081184"></a>

## SDetailCategoryTableRow::Construct::__anon2896aef50102

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 84 · function

```
SDetailCategoryTableRow::Construct::__anon2896aef50102
```

Лямбда AST · строки 84–90

```
83 Захват лямбды — [this]
85 Если (bIsEmpty)
87   Возвращает EVisibility::Hidden
89 Возвращает EVisibility::Visible
```

<a id="sym-1081185"></a>

## SDetailCategoryTableRow::Construct::__anon2896aef50202

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 125 · function

```
SDetailCategoryTableRow::Construct::__anon2896aef50202
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [DetailsView]
126 Если (DetailsView.IsValid())
128   Вызывает DetailsView->InvalidateCachedState()
```

<a id="sym-1081186"></a>

## SDetailCategoryTableRow::Construct::__anon2896aef50302

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 133 · function

```
SDetailCategoryTableRow::Construct::__anon2896aef50302
```

Лямбда AST · строки 133–146

```
132 Захват лямбды — [this]
134 Если (ResetToDefault.CanExecute())
136   Вызывает ResetToDefault.Execute()
139 Если (TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin())
141   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePinned->GetDetailsViewSharedPtr())
143     Вызывает DetailsView->RequestForceRefresh()
```

<a id="sym-1081187"></a>

## SDetailCategoryTableRow::Construct::__anon2896aef50402

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 165 · function

```
SDetailCategoryTableRow::Construct::__anon2896aef50402
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Возвращает DetailsViewStyle ? DetailsViewStyle->GetRowPadding(!bIsInnerCategory) : 0
```

<a id="sym-1081188"></a>

## SDetailCategoryTableRow::Construct::__anon2896aef50502

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 192 · function

```
SDetailCategoryTableRow::Construct::__anon2896aef50502
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Возвращает DetailsViewStyle ? DetailsViewStyle->GetCategoryButtonsMargin() : 0
```

<a id="sym-1081189"></a>

## SDetailCategoryTableRow::Construct::__anon2896aef50602

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 206 · function

```
SDetailCategoryTableRow::Construct::__anon2896aef50602
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [this]
207 Возвращает EVisibility::Visible
```

<a id="sym-1081190"></a>

## SDetailCategoryTableRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 225 · function

```
FReply SDetailCategoryTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 225–250

```
227 Если (MouseEvent.GetModifierKeys().IsShiftDown())
229   Объявляет — bool bIsHandled = false;
230   Если (CopyAction.CanExecute() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
232     Вызывает CopyAction.Execute()
233     Вызывает PulseAnimation.Play(SharedThis(this))
234     Записывает в bIsHandled значение true
236   Иначе
236     Если (PasteAction.CanExecute() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
238       Вызывает PasteAction.Execute()
239       Вызывает PulseAnimation.Play(SharedThis(this))
240       Записывает в bIsHandled значение true
243   Если (bIsHandled)
245     Возвращает FReply::Handled()
249 Возвращает SDetailTableRowBase::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1081191"></a>

## SDetailCategoryTableRow::PopulateContextMenu

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 252 · function

```
void SDetailCategoryTableRow::PopulateContextMenu(UToolMenu * ToolMenu)
```

AST · строки 252–301

```
254 Вызывает SDetailTableRowBase::PopulateContextMenu(ToolMenu)
256 Объявляет — FToolMenuSection& EditSection = ToolMenu->FindOrAddSection(TEXT("Edit"));
259 Если (CopyAction.IsBound() && PasteAction.IsBound())
261   Объявляет — bool bLongDisplayName = false;
266   Объявляет — FToolMenuEntry& CopyMenuEntry = EditSection.AddMenuEntry( TEXT("Copy"), NSLOCTEXT("PropertyView", "CopyCategoryProperties", "Copy All Properties in Category"), TAttribute<FText>::CreateLambda([this]() { return CanCopyCategory() ? NSLOCTEXT("PropertyView", "CopyCategoryProperties_ToolTip", "Copy all properties in this category") : NSLOCTEXT("PropertyView", "CantCopyCategoryProperties_ToolTip", "None of the properties in this category can be copied"); }), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyAction);
278   Записывает в CopyMenuEntry.InputBindingLabel значение FInputChord(EModifierKey::Shift, EKeys::RightMouseButton).GetInputText(bLongDisplayName)
283   Объявляет — FToolMenuEntry& PasteMenuEntry = EditSection.AddMenuEntry( TEXT("Paste"), NSLOCTEXT("PropertyView", "PasteCategoryProperties", "Paste All Properties in Category"), TAttribute<FText>::CreateLambda([this]() { return CanPasteCategory() ? NSLOCTEXT("PropertyView", "PasteCategoryProperties_ToolTip", "Paste the copied property values here") // @note: this is specific to the constraint that the destination category has to match the source category (copied from) exactly : NSLOCTEXT("PropertyView", "CantPasteCategoryProperties_ToolTip", "The properties in this category don't match the contents of the clipboard, or the properties aren't editable"); }), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), PasteAction);
296   Записывает в PasteMenuEntry.InputBindingLabel значение FInputChord(EModifierKey::Shift, EKeys::LeftMouseButton).GetInputText(bLongDisplayName)
```

<a id="sym-1081192"></a>

## SDetailCategoryTableRow::PopulateContextMenu::__anon2896aef50702

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 270 · function

```
SDetailCategoryTableRow::PopulateContextMenu::__anon2896aef50702()
```

Лямбда AST · строки 270–274

```
269 Захват лямбды — [this]
271 Возвращает CanCopyCategory() ? NSLOCTEXT("PropertyView", "CopyCategoryProperties_ToolTip", "Copy all properties in this category") : NSLOCTEXT("PropertyView", "CantCopyCategoryProperties_ToolTip", "None of the properties in this category can be copied")
```

<a id="sym-1081193"></a>

## SDetailCategoryTableRow::PopulateContextMenu::__anon2896aef50802

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 287 · function

```
SDetailCategoryTableRow::PopulateContextMenu::__anon2896aef50802()
```

Лямбда AST · строки 287–292

```
286 Захват лямбды — [this]
288 Возвращает CanPasteCategory() ? NSLOCTEXT("PropertyView", "PasteCategoryProperties_ToolTip", "Paste the copied property values here") // @note: this is specific to the constraint that the destination category has to match the source category (copied from) exactly : NSLOCTEXT("PropertyView", "CantPasteCategoryProperties_ToolTip", "The properties in this category don't match the contents of the clipboard, or the properties aren't editable")
```

<a id="sym-1081194"></a>

## SDetailCategoryTableRow::CanFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 303 · function

```
bool SDetailCategoryTableRow::CanFavoriteRow(bool bInAddToFavorite)
```

AST · строки 303–353

```
305 Объявляет — const TSharedPtr<FDetailTreeNode> OwnerNode = OwnerTreeNode.Pin();
306 Если (!OwnerNode)
308   Возвращает false
312 Объявляет — TFunction<bool(const TSharedPtr<FDetailTreeNode>&, bool)> IsFavoriteCategoryNode = [&IsFavoriteCategoryNode](const TSharedPtr<FDetailTreeNode>& InNode, bool bInRecurse) { if (!InNode) { return false; } if (InNode->GetNodeType() == EDetailNodeType::Category) { const TSharedPtr<FDetailCategoryImpl> CategoryNode = StaticCastSharedPtr<FDetailCategoryImpl>(InNode); if (CategoryNode->IsFavoriteCategory()) { return true; } } return bInRecurse ? IsFavoriteCategoryNode(InNode->GetParentNode().Pin(), bInRecurse) : false; };
333 Объявляет — const bool bIsRowInFavorites = IsFavoriteCategoryNode(OwnerNode, /** Recurse */true);
334 Если (bInAddToFavorite && bIsRowInFavorites)
336   Возвращает false
339 Объявляет — bool bCanFavoriteRow = false;
340 Вызывает ForEachImmediateChildPropertyNode([bInAddToFavorite, &bCanFavoriteRow](const TSharedPtr<FPropertyNode>& PropertyNode) { if (PropertyNode->IsFavorite() != bInAddToFavorite) { bCanFavoriteRow = true; return false; // Break } return true; // Continue } )
352 Возвращает bCanFavoriteRow
```

<a id="sym-1081195"></a>

## SDetailCategoryTableRow::CanFavoriteRow::__anon2896aef50902

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 313 · function

```
SDetailCategoryTableRow::CanFavoriteRow::__anon2896aef50902(const TSharedPtr<FDetailTreeNode>& InNode, bool bInRecurse)
```

Лямбда AST · строки 313–329

```
312 Захват лямбды — [&IsFavoriteCategoryNode]
314 Если (!InNode)
316   Возвращает false
319 Если (InNode->GetNodeType() == EDetailNodeType::Category)
321   Объявляет — const TSharedPtr<FDetailCategoryImpl> CategoryNode = StaticCastSharedPtr<FDetailCategoryImpl>(InNode);
322   Если (CategoryNode->IsFavoriteCategory())
324     Возвращает true
328 Возвращает bInRecurse ? IsFavoriteCategoryNode(InNode->GetParentNode().Pin(), bInRecurse) : false
```

<a id="sym-1081196"></a>

## SDetailCategoryTableRow::CanFavoriteRow::__anon2896aef50a02

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 341 · function

```
SDetailCategoryTableRow::CanFavoriteRow::__anon2896aef50a02(const TSharedPtr<FPropertyNode>& PropertyNode)
```

Лямбда AST · строки 341–349

```
340 Захват лямбды — [bInAddToFavorite, &bCanFavoriteRow]
342 Если (PropertyNode->IsFavorite() != bInAddToFavorite)
344   Записывает в bCanFavoriteRow значение true
345   Возвращает false
348 Возвращает true
```

<a id="sym-1081197"></a>

## SDetailCategoryTableRow::OnFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 355 · function

```
void SDetailCategoryTableRow::OnFavoriteRow(bool bInAddToFavorite)
```

AST · строки 355–371

```
357 Объявляет — bool bRefresh = false;
358 Вызывает ForEachImmediateChildPropertyNode([bInAddToFavorite, &bRefresh](const TSharedPtr<FPropertyNode>& PropertyNode) { PropertyNode->SetFavorite(bInAddToFavorite); bRefresh = true; return true; // Continue } )
366 Если (bRefresh)
369   Вызывает ForceRefresh()
```

<a id="sym-1081198"></a>

## SDetailCategoryTableRow::OnFavoriteRow::__anon2896aef50b02

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 359 · function

```
SDetailCategoryTableRow::OnFavoriteRow::__anon2896aef50b02(const TSharedPtr<FPropertyNode>& PropertyNode)
```

Лямбда AST · строки 359–363

```
358 Захват лямбды — [bInAddToFavorite, &bRefresh]
360 Вызывает PropertyNode->SetFavorite(bInAddToFavorite)
361 Записывает в bRefresh значение true
362 Возвращает true
```

<a id="sym-1081199"></a>

## SDetailCategoryTableRow::ForEachImmediateChildPropertyNode

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 373 · function

```
void SDetailCategoryTableRow::ForEachImmediateChildPropertyNode(TFunctionRef<bool (TSharedPtr<FPropertyNode> &)> InFunctor)
```

AST · строки 373–406

```
375 Объявляет — const TSharedPtr<FDetailTreeNode> TreeNode = OwnerTreeNode.Pin();
376 Если (!TreeNode)
378   Завершает вызов без значения
381 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
382 Вызывает TreeNode->GetChildren(ChildNodes)
383 Если (ChildNodes.IsEmpty())
385   Завершает вызов без значения
388 Перебор — for (const TSharedRef<IDetailTreeNode>& Child : ChildNodes)
390   Если (TSharedPtr<IPropertyHandle> PropertyHandle = Child->CreatePropertyHandle())
392     Перебор — for (TSharedPtr<FPropertyNode>& PropertyNode : GetPropertyNodesFromHandles({PropertyHandle}))
394       Если (PropertyNode.IsValid())
396         Объявляет — const bool bContinue = InFunctor(PropertyNode);
398         Если (!bContinue)
400           Завершает вызов без значения
```

<a id="sym-1081200"></a>

## SDetailCategoryTableRow::IsSeparatorVisible

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 408 · function

```
EVisibility SDetailCategoryTableRow::IsSeparatorVisible() const
```

AST · строки 408–411

```
410 Возвращает bIsInnerCategory || IsItemExpanded() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1081201"></a>

## SDetailCategoryTableRow::GetBackgroundImage

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 414 · function

```
const FSlateBrush * SDetailCategoryTableRow::GetBackgroundImage() const
```

AST · строки 414–429

```
416 Если (bShowBorder)
418   Если (bIsInnerCategory)
420     Возвращает FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
423   Объявляет — const bool bIsScrollBarNeeded = IsScrollBarVisible(OwnerTableViewWeak);
424   Вызывает DisplayManager->SetIsScrollBarNeeded(bIsScrollBarNeeded)
425   Объявляет — const bool bIsCategoryExpanded = IsItemExpanded() && !bIsEmpty;
426   Возвращает DetailsViewStyle ? DetailsViewStyle->GetBackgroundImageForCategoryRow(bShowBorder, bIsInnerCategory, bIsCategoryExpanded) : nullptr
428 Возвращает nullptr
```

<a id="sym-1081202"></a>

## SDetailCategoryTableRow::GetBackgroundImageForScrollBarWell

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 431 · function

```
const FSlateBrush * SDetailCategoryTableRow::GetBackgroundImageForScrollBarWell() const
```

AST · строки 431–441

```
433 Если (bShowBorder)
435   Объявляет — const bool bIsCategoryExpanded = IsItemExpanded() && !bIsEmpty;
436   Объявляет — const bool bIsScrollBarVisible = IsScrollBarVisible(OwnerTableViewWeak);
437   Возвращает DetailsViewStyle ? DetailsViewStyle->GetBackgroundImageForScrollBarWell( bShowBorder, bIsInnerCategory, bIsCategoryExpanded, bIsScrollBarVisible) : nullptr
440 Возвращает nullptr
```

<a id="sym-1081203"></a>

## SDetailCategoryTableRow::GetInnerBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 443 · function

```
FSlateColor SDetailCategoryTableRow::GetInnerBackgroundColor() const
```

AST · строки 443–467

```
445 Объявляет — FSlateColor Color = FSlateColor(FLinearColor::White);
447 Если (bShowBorder && bIsInnerCategory)
449   Объявляет — int32 IndentLevel = -1;
450   Если (OwnerTablePtr.IsValid())
452     Записывает в IndentLevel значение GetIndentLevel()
455   Записывает в IndentLevel значение FMath::Max(IndentLevel - 1, 0)
457   Записывает в Color значение PropertyEditorConstants::GetRowBackgroundColor(IndentLevel, this->IsHovered())
460 Если (PulseAnimation.IsPlaying())
462   Объявляет — float Lerp = PulseAnimation.GetLerp();
463   Возвращает FMath::Lerp(FAppStyle::Get().GetSlateColor("Colors.Hover2").GetSpecifiedColor(), Color.GetSpecifiedColor(), Lerp)
466 Возвращает Color
```

<a id="sym-1081204"></a>

## SDetailCategoryTableRow::GetOuterBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 469 · function

```
FSlateColor SDetailCategoryTableRow::GetOuterBackgroundColor() const
```

AST · строки 469–477

```
471 Если (IsHovered())
473   Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
476 Возвращает FAppStyle::Get().GetSlateColor("Colors.Panel")
```

<a id="sym-1081205"></a>

## SDetailCategoryTableRow::OnCopyCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 479 · function

```
void SDetailCategoryTableRow::OnCopyCategory()
```

AST · строки 479–546

```
481 Если (!OwnerTreeNode.IsValid())
483   Завершает вызов без значения
486 Если (TArray<TSharedPtr<IPropertyHandle>> CategoryProperties = GetPropertyHandles(true); !CategoryProperties.IsEmpty())
489   Объявляет — TArray<FString> PropertiesNotCopied;
490   Вызывает PropertiesNotCopied.Reserve(CategoryProperties.Num())
492   Объявляет — TMap<FString, FString> PropertyValues;
493   Вызывает PropertyValues.Reserve(CategoryProperties.Num())
495   Объявляет — const FGuid OperationGuid = FGuid::NewGuid();
497   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : CategoryProperties)
499     Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
501       Объявляет — FString PropertyPath = UE::PropertyEditor::GetPropertyPath(PropertyHandle);
503       Объявляет — FString PropertyValueStr;
506       Если (OnCopyToTextDelegate.IsValid())
508         Вызывает OnCopyToTextDelegate->Broadcast(PropertyHandle, PropertyValueStr, OperationGuid)
511       Если (!PropertyValueStr.IsEmpty())
513         Вызывает PropertyValues.Add(PropertyPath, PropertyValueStr)
515       Иначе
515         Если (PropertyHandle->GetValueAsFormattedString(PropertyValueStr, PPF_Copy) == FPropertyAccess::Success)
517           Вызывает PropertyValues.Add(PropertyPath, PropertyValueStr)
519         Иначе
521           Вызывает PropertiesNotCopied.Add(PropertyHandle->GetPropertyDisplayName().ToString())
526   Если (!PropertiesNotCopied.IsEmpty())
528     Вызывает UE_LOGF( LogPropertyNode, Warning, "One or more of the properties in category \"%ls\" was not copied:\n%ls", *DisplayName.ToString(), *FString::Join(PropertiesNotCopied, TEXT("\n")))
536   Вызывает FPropertyEditorClipboard::ClipboardCopy([&PropertyValues](TMap<FName, FString>& OutTaggedClipboard) { for (const TPair<FString, FString>& PropertyValuePair : PropertyValues) { OutTaggedClipboard.Add(FName(PropertyValuePair.Key), PropertyValuePair.Value); } })
544   Вызывает PulseAnimation.Play(SharedThis(this))
```

<a id="sym-1081206"></a>

## SDetailCategoryTableRow::OnCopyCategory::__anon2896aef50c02

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 537 · function

```
SDetailCategoryTableRow::OnCopyCategory::__anon2896aef50c02(TMap<FName, FString>& OutTaggedClipboard)
```

Лямбда AST · строки 537–542

```
536 Захват лямбды — [&PropertyValues]
538 Перебор — for (const TPair<FString, FString>& PropertyValuePair : PropertyValues)
540   Вызывает OutTaggedClipboard.Add(FName(PropertyValuePair.Key), PropertyValuePair.Value)
```

<a id="sym-1081207"></a>

## SDetailCategoryTableRow::CanCopyCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 548 · function

```
bool SDetailCategoryTableRow::CanCopyCategory() const
```

AST · строки 548–557

```
550 Если (!OwnerTreeNode.IsValid())
552   Возвращает false
555 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles = GetPropertyHandles(true);
556 Возвращает !PropertyHandles.IsEmpty()
```

<a id="sym-1081208"></a>

## SDetailCategoryTableRow::OnPasteCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 559 · function

```
void SDetailCategoryTableRow::OnPasteCategory()
```

AST · строки 559–600

```
561 Если (!OwnerTreeNode.IsValid() || !CanPasteCategory())
564   Завершает вызов без значения
567 Если (const TArray<TSharedPtr<IPropertyHandle>> CategoryProperties = GetPropertyHandles(true); !CategoryProperties.IsEmpty())
570   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "PasteCategoryProperties", "Paste Category Properties"));
572   Объявляет — TArray<FString> PropertiesNotPasted;
573   Вызывает PropertiesNotPasted.Reserve(CategoryProperties.Num())
577   Объявляет — const FGuid OperationGuid = FGuid::NewGuid();
578   Перебор — for (const TPair<FName, FString>& KVP : PreviousClipboardData.PropertyValues)
580     Если (OnPasteFromTextDelegate.IsValid())
582       Вызывает OnPasteFromTextDelegate->Broadcast(KVP.Key.ToString(), KVP.Value, OperationGuid)
587   Если (!PropertiesNotPasted.IsEmpty())
589     Вызывает UE_LOGF( LogPropertyNode, Warning, "One or more of the properties in category \"%ls\" was not pasted:\n%ls", *DisplayName.ToString(), *FString::Join(PropertiesNotPasted, TEXT("\n")))
597   Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
598   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1081209"></a>

## SDetailCategoryTableRow::CanPasteCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 602 · function

```
bool SDetailCategoryTableRow::CanPasteCategory()
```

AST · строки 602–669

```
604 Если (!OwnerTreeNode.IsValid())
606   Возвращает false
609 Объявляет — const TArray<TSharedPtr<IPropertyHandle>> PropertyHandles = GetPropertyHandles(true);
610 Объявляет — const TArray<TSharedPtr<FPropertyNode>> PropertyNodes = GetPropertyNodesFromHandles(PropertyHandles);
613 Объявляет — const bool bHasEditables = Algo::AnyOf(PropertyNodes, [](const TSharedPtr<FPropertyNode>& InPropertyNode) { constexpr bool bIncludeEditConditionForConstCheck = false; return !InPropertyNode->IsEditConst(bIncludeEditConditionForConstCheck); });
620 Если (!bHasEditables)
622   Возвращает false
625 Объявляет — FString ClipboardContent;
626 Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardContent)
628 Объявляет — const bool bChildrenHaveChanged = PreviousClipboardData.PreviousPropertyHandleNum != PropertyHandles.Num();
631 Если (!bChildrenHaveChanged && PreviousClipboardData.Content.Get({}).Equals(ClipboardContent))
634   Возвращает PreviousClipboardData.bIsApplicable
638 Вызывает PreviousClipboardData.Reset()
641 Если (!UE::PropertyEditor::Internal::IsJsonString(ClipboardContent))
643   Возвращает false
646 Вызывает PreviousClipboardData.Reserve(PropertyHandles.Num())
648 Если (!UE::PropertyEditor::Internal::TryParseClipboard(ClipboardContent, PreviousClipboardData.PropertyValues))
650   Возвращает false
653 Вызывает PreviousClipboardData.PropertyValues.GenerateKeyArray(PreviousClipboardData.PropertyNames)
655 Объявляет — TArray<FString> PropertyNames;
656 Вызывает Algo::Transform(PropertyHandles, PropertyNames, [](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { return UE::PropertyEditor::GetPropertyPath(InPropertyHandle); })
661 Вызывает PreviousClipboardData.PropertyNames.Sort(FNameLexicalLess())
662 Вызывает PropertyNames.Sort()
665 Записывает в PreviousClipboardData.Content значение ClipboardContent
667 Записывает в PreviousClipboardData.PreviousPropertyHandleNum значение PropertyHandles.Num()
668 Возвращает PreviousClipboardData.bIsApplicable = Algo::Compare(PreviousClipboardData.PropertyNames, PropertyNames)
```

<a id="sym-1081210"></a>

## SDetailCategoryTableRow::CanPasteCategory::__anon2896aef50d02

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 614 · function

```
SDetailCategoryTableRow::CanPasteCategory::__anon2896aef50d02(const TSharedPtr<FPropertyNode>& InPropertyNode)
```

Лямбда AST · строки 614–617

```
613 Захват лямбды — []
615 Объявляет — constexpr bool bIncludeEditConditionForConstCheck = false;
616 Возвращает !InPropertyNode->IsEditConst(bIncludeEditConditionForConstCheck)
```

<a id="sym-1081211"></a>

## SDetailCategoryTableRow::CanPasteCategory::__anon2896aef50e02

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 657 · function

```
SDetailCategoryTableRow::CanPasteCategory::__anon2896aef50e02(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 657–659

```
656 Захват лямбды — []
658 Возвращает UE::PropertyEditor::GetPropertyPath(InPropertyHandle)
```

<a id="sym-1081212"></a>

## SDetailCategoryTableRow::OnResetToDefaultCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 671 · function

```
void SDetailCategoryTableRow::OnResetToDefaultCategory()
```

AST · строки 671–686

```
673 Если (!OwnerTreeNode.IsValid())
675   Завершает вызов без значения
678 Если (TArray<TSharedPtr<IPropertyHandle>> CategoryProperties = GetPropertyHandles(true); !CategoryProperties.IsEmpty())
681   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : CategoryProperties)
683     Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1081213"></a>

## SDetailCategoryTableRow::CanResetToDefaultCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 688 · function

```
bool SDetailCategoryTableRow::CanResetToDefaultCategory() const
```

AST · строки 688–697

```
690 Если (!OwnerTreeNode.IsValid())
692   Возвращает false
695 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles = GetPropertyHandles(true);
696 Возвращает !PropertyHandles.IsEmpty()
```

<a id="sym-1081214"></a>

## SDetailCategoryTableRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 699 · function

```
FReply SDetailCategoryTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 699–714

```
701 Если (MouseEvent.GetModifierKeys().IsShiftDown())
704   Возвращает FReply::Unhandled()
707 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
709   Вызывает ToggleExpansion()
710   Возвращает FReply::Handled()
713 Возвращает FReply::Unhandled()
```

<a id="sym-1081215"></a>

## SDetailCategoryTableRow::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.cpp, строка 716 · function

```
FReply SDetailCategoryTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–719

```
718 Возвращает OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-1081216"></a>

## SDetailCategoryTableRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 19 · function

```
SDetailCategoryTableRow::SLATE_BEGIN_ARGS(SDetailCategoryTableRow)
```

AST · строки 19–26

```
20 Инициализирует — : _InnerCategory(false) , _WholeRowHeaderContent(false) , _ShowBorder(true) , _ShowHeader(true) , _IsEmpty(false) , _Objects(nullptr)
26 Пустое тело функции.
```

<a id="sym-1081217"></a>

## SDetailCategoryTableRow::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 27 · prototype

```
SDetailCategoryTableRow::SLATE_ARGUMENT(FText,DisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1081218"></a>

## SDetailCategoryTableRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 45 · prototype

```
FReply SDetailCategoryTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081190)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1081219"></a>

## SDetailCategoryTableRow::PopulateContextMenu

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 50 · prototype

```
void SDetailCategoryTableRow::PopulateContextMenu(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081191)

Комментарий исходника

```
~ Begin SDetailTableRowBase
```

<a id="sym-1081220"></a>

## SDetailCategoryTableRow::CanFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 51 · prototype

```
bool SDetailCategoryTableRow::CanFavoriteRow(bool bInAddToFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081194)

<a id="sym-1081221"></a>

## SDetailCategoryTableRow::OnFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 52 · prototype

```
void SDetailCategoryTableRow::OnFavoriteRow(bool bInAddToFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081197)

<a id="sym-1081222"></a>

## SDetailCategoryTableRow::ForEachImmediateChildPropertyNode

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 57 · prototype

```
void SDetailCategoryTableRow::ForEachImmediateChildPropertyNode(TFunctionRef<bool (TSharedPtr<FPropertyNode> &)> InFunctor)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081199)

Комментарий исходника

```
Process immediate children property nodes of this category, return false to break
```

<a id="sym-1081223"></a>

## SDetailCategoryTableRow::IsSeparatorVisible

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 59 · prototype

```
EVisibility SDetailCategoryTableRow::IsSeparatorVisible() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081200)

<a id="sym-1081224"></a>

## SDetailCategoryTableRow::GetBackgroundImage

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 64 · prototype

```
const FSlateBrush * SDetailCategoryTableRow::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081201)

Комментарий исходника

```
Gets the @code const FSlateBrush* @endcode which holds the background image for the Category Row, minus the ScrollBar Well
```

<a id="sym-1081225"></a>

## SDetailCategoryTableRow::GetBackgroundImageForScrollBarWell

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 69 · prototype

```
const FSlateBrush * SDetailCategoryTableRow::GetBackgroundImageForScrollBarWell() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081202)

Комментарий исходника

```
Gets the @code const FSlateBrush* @endcode which holds the background image for the ScrollBar Well
```

<a id="sym-1081226"></a>

## SDetailCategoryTableRow::GetInnerBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 70 · prototype

```
FSlateColor SDetailCategoryTableRow::GetInnerBackgroundColor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081203)

<a id="sym-1081227"></a>

## SDetailCategoryTableRow::GetOuterBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 71 · prototype

```
FSlateColor SDetailCategoryTableRow::GetOuterBackgroundColor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081204)

<a id="sym-1081228"></a>

## SDetailCategoryTableRow::OnCopyCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 73 · prototype

```
void SDetailCategoryTableRow::OnCopyCategory()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081205)

<a id="sym-1081229"></a>

## SDetailCategoryTableRow::CanCopyCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 74 · prototype

```
bool SDetailCategoryTableRow::CanCopyCategory() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081207)

<a id="sym-1081230"></a>

## SDetailCategoryTableRow::OnPasteCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 75 · prototype

```
void SDetailCategoryTableRow::OnPasteCategory()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081208)

<a id="sym-1081231"></a>

## SDetailCategoryTableRow::CanPasteCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 76 · prototype

```
bool SDetailCategoryTableRow::CanPasteCategory()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081209)

<a id="sym-1081232"></a>

## SDetailCategoryTableRow::OnResetToDefaultCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 77 · prototype

```
void SDetailCategoryTableRow::OnResetToDefaultCategory()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081212)

<a id="sym-1081233"></a>

## SDetailCategoryTableRow::CanResetToDefaultCategory

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 78 · prototype

```
bool SDetailCategoryTableRow::CanResetToDefaultCategory() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081213)

<a id="sym-1081234"></a>

## SDetailCategoryTableRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 80 · prototype

```
FReply SDetailCategoryTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081214)

<a id="sym-1081235"></a>

## SDetailCategoryTableRow::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/SDetailCategoryTableRow.h, строка 81 · prototype

```
FReply SDetailCategoryTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081215)

<a id="sym-1081236"></a>

## SDetailExpanderArrow::Construct

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.cpp, строка 9 · function

```
void SDetailExpanderArrow::Construct(const FArguments & InArgs,TSharedRef<SDetailTableRowBase> DetailsRow)
```

AST · строки 9–34

```
11 Записывает в Row значение DetailsRow
13 Операция — ChildSlot [ SNew(SConstrainedBox) .MinWidth(12.0f) .Visibility(this, &SDetailExpanderArrow::GetExpanderVisibility) [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &SDetailExpanderArrow::OnExpanderClicked) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(this, &SDetailExpanderArrow::GetExpanderImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ]
```

<a id="sym-1081237"></a>

## SDetailExpanderArrow::GetExpanderVisibility

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.cpp, строка 36 · function

```
EVisibility SDetailExpanderArrow::GetExpanderVisibility() const
```

AST · строки 36–45

```
38 Объявляет — TSharedPtr<SDetailTableRowBase> RowPtr = Row.Pin();
39 Если (!RowPtr.IsValid())
41   Возвращает EVisibility::Collapsed
44 Возвращает RowPtr->DoesItemHaveChildren() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1081238"></a>

## SDetailExpanderArrow::GetExpanderImage

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.cpp, строка 47 · function

```
const FSlateBrush * SDetailExpanderArrow::GetExpanderImage() const
```

AST · строки 47–86

```
49 Объявляет — TSharedPtr<SDetailTableRowBase> RowPtr = Row.Pin();
50 Если (!RowPtr.IsValid())
52   Возвращает FAppStyle::Get().GetBrush("NoBrush")
55 Объявляет — const bool bIsItemExpanded = RowPtr->IsItemExpanded();
57 Объявляет — FName ResourceName;
58 Если (bIsItemExpanded)
60   Если (ExpanderArrow->IsHovered())
62     Объявляет — static const FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
63     Записывает в ResourceName значение ExpandedHoveredName
65   Иначе
67     Объявляет — static const FName ExpandedName = "TreeArrow_Expanded";
68     Записывает в ResourceName значение ExpandedName
71 Иначе
73   Если (ExpanderArrow->IsHovered())
75     Объявляет — static const FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
76     Записывает в ResourceName значение CollapsedHoveredName
78   Иначе
80     Объявляет — static const FName CollapsedName = "TreeArrow_Collapsed";
81     Записывает в ResourceName значение CollapsedName
85 Возвращает FAppStyle::Get().GetBrush(ResourceName)
```

<a id="sym-1081239"></a>

## SDetailExpanderArrow::OnExpanderClicked

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.cpp, строка 88 · function

```
FReply SDetailExpanderArrow::OnExpanderClicked()
```

AST · строки 88–108

```
90 Объявляет — TSharedPtr<SDetailTableRowBase> RowPtr = Row.Pin();
91 Если (!RowPtr.IsValid())
93   Возвращает FReply::Unhandled()
97 Объявляет — const FModifierKeysState ModKeyState = FSlateApplication::Get().GetModifierKeys();
98 Если (ModKeyState.IsShiftDown())
100   Вызывает RowPtr->Private_OnExpanderArrowShiftClicked()
102 Иначе
104   Вызывает RowPtr->ToggleExpansion()
107 Возвращает FReply::Handled()
```

<a id="sym-1081240"></a>

## SDetailExpanderArrow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.h, строка 14 · function

```
SDetailExpanderArrow::SLATE_BEGIN_ARGS(SDetailExpanderArrow)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1081241"></a>

## SDetailExpanderArrow::SLATE_END_ARGS

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.h, строка 15 · prototype

```
SDetailExpanderArrow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1081242"></a>

## SDetailExpanderArrow::GetExpanderVisibility

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.h, строка 21 · prototype

```
EVisibility SDetailExpanderArrow::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081237)

<a id="sym-1081243"></a>

## SDetailExpanderArrow::GetExpanderImage

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.h, строка 22 · prototype

```
const FSlateBrush * SDetailExpanderArrow::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081238)

<a id="sym-1081244"></a>

## SDetailExpanderArrow::OnExpanderClicked

Source/Editor/PropertyEditor/Private/SDetailExpanderArrow.h, строка 23 · prototype

```
FReply SDetailExpanderArrow::OnExpanderClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081239)

<a id="sym-1081245"></a>

## SDetailNameArea::Construct

Source/Editor/PropertyEditor/Private/SDetailNameArea.cpp, строка 23 · function

```
void SDetailNameArea::Construct(const FArguments & InArgs,const TArray<TWeakObjectPtr<UObject>> * SelectedObjects)
```

AST · строки 23–31

```
25 Записывает в OnLockButtonClicked значение InArgs._OnLockButtonClicked
26 Записывает в IsLocked значение InArgs._IsLocked
27 Записывает в SelectionTip значение InArgs._SelectionTip
28 Записывает в bShowLockButton значение InArgs._ShowLockButton
29 Записывает в bShowObjectLabel значение InArgs._ShowObjectLabel
30 Записывает в CustomContent значение SNullWidget::NullWidget
```

<a id="sym-1081246"></a>

## SDetailNameArea::Refresh

Source/Editor/PropertyEditor/Private/SDetailNameArea.cpp, строка 33 · function

```
void SDetailNameArea::Refresh(const TArray<TWeakObjectPtr<UObject>> & SelectedObjects,int32 NameAreaSettings)
```

AST · строки 33–74

```
35 Объявляет — TArray< TWeakObjectPtr<UObject> > FinalSelectedObjects;
36 Вызывает FinalSelectedObjects.Reserve(SelectedObjects.Num())
39 Если ((NameAreaSettings & FDetailsViewArgs::ActorsUseNameArea) && FinalSelectedObjects.Num() == 0)
41   Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
43     Если (AActor* Actor = Cast<AActor>(Object.Get()))
45       Вызывает FinalSelectedObjects.Add(Actor)
49 Если ((NameAreaSettings & FDetailsViewArgs::ComponentsAndActorsUseNameArea) && FinalSelectedObjects.Num() == 0)
51   Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
53     Если (UActorComponent* ActorComp = Cast<UActorComponent>(Object.Get()))
55       Если (AActor* Actor = ActorComp->GetOwner())
57         Вызывает FinalSelectedObjects.AddUnique(Actor)
62 Если ((NameAreaSettings & FDetailsViewArgs::ObjectsUseNameArea) && FinalSelectedObjects.Num() == 0)
64   Записывает в FinalSelectedObjects значение SelectedObjects
67 Объявляет — const FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
68 Вызывает EditorWidgetsModule.GetDetailNameAreaObjectFilterRegistry()->ApplyAllFiltersToSelectedObjects(FinalSelectedObjects)
70 Операция — ChildSlot [ BuildObjectNameArea( FinalSelectedObjects ) ]
```

<a id="sym-1081247"></a>

## SDetailNameArea::OnGetLockButtonImageResource

Source/Editor/PropertyEditor/Private/SDetailNameArea.cpp, строка 76 · function

```
const FSlateBrush * SDetailNameArea::OnGetLockButtonImageResource() const
```

AST · строки 76–86

```
78 Если ( IsLocked.Get() )
80   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Locked"))
82 Иначе
84   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-1081248"></a>

## SDetailNameArea::BuildObjectNameArea

Source/Editor/PropertyEditor/Private/SDetailNameArea.cpp, строка 88 · function

```
TSharedRef<SWidget> SDetailNameArea::BuildObjectNameArea(const TArray<TWeakObjectPtr<UObject>> & SelectedObjects)
```

AST · строки 88–208

```
91 Объявляет — UClass* BaseClass = NULL;
92 Цикл — for( int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex )
94   Объявляет — TWeakObjectPtr<UObject> ObjectWeakPtr = SelectedObjects[ObjectIndex];
95   Если ( ObjectWeakPtr.IsValid() )
97     Объявляет — UClass* ObjClass = ObjectWeakPtr->GetClass();
99     Если (!BaseClass)
101       Записывает в BaseClass значение ObjClass
104     Цикл с условием — while (!ObjClass->IsChildOf(BaseClass))
106       Записывает в BaseClass значение BaseClass->GetSuperClass()
111 Объявляет — TSharedRef< SHorizontalBox > ObjectNameArea = SNew( SHorizontalBox );
113 Если (BaseClass)
116   Объявляет — const FSlateBrush* ActorIcon = FSlateIconFinder::FindIconBrushForClass(BaseClass);
118   Операция — ObjectNameArea->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f) [ SNew(SImage) .Image(ActorIcon) .ToolTip(FEditorClassUtils::GetTooltip(BaseClass)) ]
132 Объявляет — const int32 NumSelectedSurfaces = AssetSelectionUtils::GetNumSelectedSurfaces( GWorld );
133 Если ( SelectedObjects.Num() > 0 )
135   Если ( bShowObjectLabel )
137     Объявляет — FEditorWidgetsModule& EdWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>(TEXT("EditorWidgets"));
138     Объявляет — TSharedRef<IObjectNameEditableTextBox> ObjectNameBox = EdWidgetsModule.CreateObjectNameEditableTextBox(SelectedObjects);
140     Операция — ObjectNameArea->AddSlot() .FillWidth(1.0f) .Padding(8.0f, 0.0f, 3.0f, 0.0f) [ SNew(SBox) .WidthOverride(200.0f) .VAlign(VAlign_Center) [ ObjectNameBox ] ]
153   Объявляет — const TWeakObjectPtr< UObject > ObjectWeakPtr = SelectedObjects.Num() == 1 ? SelectedObjects[0] : NULL;
154   Вызывает BuildObjectNameAreaSelectionLabel( ObjectNameArea, ObjectWeakPtr, SelectedObjects.Num() )
156   Операция — ObjectNameArea->AddSlot() .Expose(CustomContentSlot) .AutoWidth() [ CustomContent.ToSharedRef() ]
163   Если ( bShowLockButton )
165     Операция — ObjectNameArea->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f,0.0f,4.0f,0.0f) .AutoWidth() [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked( OnLockButtonClicked ) .ContentPadding(FMargin(4,2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText( LOCTEXT("LockSelectionButton_ToolTip", "Locks the current selection into the Details panel") ) [ SNew( SImage ) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( this, &SDetailNameArea::OnGetLockButtonImageResource ) ] ]
186 Иначе
188   Если ( SelectionTip.Get() && NumSelectedSurfaces == 0 )
190     Операция — ObjectNameArea->AddSlot() .FillWidth( 1.0f ) .HAlign( HAlign_Center ) .Padding( 2.0f, 24.0f, 2.0f, 2.0f ) [ SNew( STextBlock ) .Text( LOCTEXT("NoObjectsSelected", "Select an object to view details.") ) .TextStyle( FAppStyle::Get(), "HintText") ]
200   Иначе
203     Вызывает ObjectNameArea->AddSlot()
207 Возвращает ObjectNameArea
```

<a id="sym-1081249"></a>

## SDetailNameArea::BuildObjectNameAreaSelectionLabel

Source/Editor/PropertyEditor/Private/SDetailNameArea.cpp, строка 210 · function

```
void SDetailNameArea::BuildObjectNameAreaSelectionLabel(TSharedRef<SHorizontalBox> SelectionLabelBox,const TWeakObjectPtr<UObject> ObjectWeakPtr,const int32 NumSelectedObjects)
```

AST · строки 210–226

```
212 Вызывает check( NumSelectedObjects > 1 || ObjectWeakPtr.IsValid() )
214 Если (NumSelectedObjects > 1)
216   Объявляет — const FText SelectionText = FText::Format( LOCTEXT("MultipleObjectsSelectedFmt", "{0} objects"), FText::AsNumber(NumSelectedObjects) );
217   Операция — SelectionLabelBox->AddSlot() .VAlign(VAlign_Center) .HAlign( HAlign_Left ) .FillWidth( 1.0f ) [ SNew(STextBlock) .Text( SelectionText ) ]
```

<a id="sym-1081250"></a>

## SDetailNameArea::SetCustomContent

Source/Editor/PropertyEditor/Private/SDetailNameArea.cpp, строка 229 · function

```
void SDetailNameArea::SetCustomContent(TSharedRef<SWidget> & InCustomContent)
```

AST · строки 229–239

```
231 Записывает в CustomContent значение InCustomContent
233 Если (CustomContentSlot != nullptr)
235   Объявляет — SHorizontalBox::FSlot& T = *CustomContentSlot;
236   Операция — T[InCustomContent]
```

<a id="sym-1081251"></a>

## SDetailNameArea::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 23 · function

```
SDetailNameArea::SLATE_BEGIN_ARGS(SDetailNameArea)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1081252"></a>

## SDetailNameArea::SLATE_EVENT

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 24 · prototype

```
SDetailNameArea::SLATE_EVENT(FOnClicked,OnLockButtonClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1081253"></a>

## SDetailNameArea::Refresh

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 38 · prototype

```
void SDetailNameArea::Refresh(const TArray<TWeakObjectPtr<UObject>> & SelectedObjects,int32 NameAreaSettings)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081246)

Комментарий исходника

```
Refreshes the name area when selection changes

@param SelectedObjects	the new list of selected objects
```

<a id="sym-1081254"></a>

## SDetailNameArea::SetCustomContent

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 43 · prototype

```
void SDetailNameArea::SetCustomContent(TSharedRef<SWidget> & InCustomContent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081250)

Комментарий исходника

```
Inserts Custom Content (typically tool buttons) before the lock
```

<a id="sym-1081255"></a>

## SDetailNameArea::OnGetLockButtonImageResource

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 47 · prototype

```
const FSlateBrush * SDetailNameArea::OnGetLockButtonImageResource() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081247)

Комментарий исходника

```
@return the Slate brush to use for the lock image
```

<a id="sym-1081256"></a>

## SDetailNameArea::BuildObjectNameArea

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 49 · prototype

```
TSharedRef<SWidget> SDetailNameArea::BuildObjectNameArea(const TArray<TWeakObjectPtr<UObject>> & SelectedObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081248)

<a id="sym-1081257"></a>

## SDetailNameArea::BuildObjectNameAreaSelectionLabel

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 51 · prototype

```
void SDetailNameArea::BuildObjectNameAreaSelectionLabel(TSharedRef<SHorizontalBox> SelectionLabelBox,const TWeakObjectPtr<UObject> ObjectWeakPtr,const int32 NumSelectedObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081249)

<a id="sym-1081258"></a>

## SDetailNameArea::OnEditBlueprintClicked

Source/Editor/PropertyEditor/Private/SDetailNameArea.h, строка 53 · prototype

```
void SDetailNameArea::OnEditBlueprintClicked(TWeakObjectPtr<UBlueprint> InBlueprint,TWeakObjectPtr<UObject> InAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1081259"></a>

## SDetailRowIndent::Construct

Source/Editor/PropertyEditor/Private/SDetailRowIndent.cpp, строка 9 · function

```
void SDetailRowIndent::Construct(const FArguments & InArgs,TSharedRef<SDetailTableRowBase> DetailsRow)
```

AST · строки 9–18

```
11 Записывает в Row значение DetailsRow
13 Операция — ChildSlot [ SNew(SBox) .WidthOverride(this, &SDetailRowIndent::GetIndentWidth) ]
```

<a id="sym-1081260"></a>

## SDetailRowIndent::OnPaint

Source/Editor/PropertyEditor/Private/SDetailRowIndent.cpp, строка 20 · function

```
int32 SDetailRowIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 20–54

```
22 Объявляет — TSharedPtr<SDetailTableRowBase> RowPtr = Row.Pin();
23 Если (!RowPtr.IsValid())
25   Возвращает LayerId
28 Объявляет — const FSlateBrush* BackgroundBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle");
29 Объявляет — const FSlateBrush* DropShadowBrush = FAppStyle::Get().GetBrush("DetailsView.ArrayDropShadow");
31 Объявляет — int32 IndentLevel = RowPtr->GetIndentLevelForBackgroundColor();
32 Цикл — for (int32 i = 0; i < IndentLevel; ++i)
34   Объявляет — FSlateColor BackgroundColor = GetRowBackgroundColor(i);
36   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(16.f, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(16.f * i, 0.f))), BackgroundBrush, ESlateDrawEffect::None, BackgroundColor.GetColor(InWidgetStyle) )
45   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(16.f, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(16.f * i, 0.f))), DropShadowBrush )
53 Возвращает LayerId + 1
```

<a id="sym-1081261"></a>

## SDetailRowIndent::GetIndentWidth

Source/Editor/PropertyEditor/Private/SDetailRowIndent.cpp, строка 56 · function

```
FOptionalSize SDetailRowIndent::GetIndentWidth() const
```

AST · строки 56–67

```
58 Объявляет — int32 IndentLevel = 0;
60 Объявляет — TSharedPtr<SDetailTableRowBase> RowPtr = Row.Pin();
61 Если (RowPtr.IsValid())
63   Записывает в IndentLevel значение RowPtr->GetIndentLevelForBackgroundColor()
66 Возвращает IndentLevel * 16.0f
```

<a id="sym-1081262"></a>

## SDetailRowIndent::GetRowBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailRowIndent.cpp, строка 69 · function

```
FSlateColor SDetailRowIndent::GetRowBackgroundColor(int32 IndentLevel) const
```

AST · строки 69–73

```
71 Объявляет — TSharedPtr<SDetailTableRowBase> RowPtr = Row.Pin();
72 Возвращает PropertyEditorConstants::GetRowBackgroundColor(IndentLevel, RowPtr.IsValid() && RowPtr->IsHovered())
```

<a id="sym-1081263"></a>

## SDetailRowIndent::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailRowIndent.h, строка 16 · function

```
SDetailRowIndent::SLATE_BEGIN_ARGS(SDetailRowIndent)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1081264"></a>

## SDetailRowIndent::SLATE_END_ARGS

Source/Editor/PropertyEditor/Private/SDetailRowIndent.h, строка 17 · prototype

```
SDetailRowIndent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1081265"></a>

## SDetailRowIndent::OnPaint

Source/Editor/PropertyEditor/Private/SDetailRowIndent.h, строка 22 · prototype

```
int32 SDetailRowIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081260)

<a id="sym-1081266"></a>

## SDetailRowIndent::GetIndentWidth

Source/Editor/PropertyEditor/Private/SDetailRowIndent.h, строка 23 · prototype

```
FOptionalSize SDetailRowIndent::GetIndentWidth() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081261)

<a id="sym-1081267"></a>

## SDetailRowIndent::GetRowBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailRowIndent.h, строка 24 · prototype

```
FSlateColor SDetailRowIndent::GetRowBackgroundColor(int32 IndentLevel) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081262)

<a id="sym-1081268"></a>

## SDetailSingleItemRow_Helper::RecursivelyGetItemShow

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 46 · function

```
void SDetailSingleItemRow_Helper::RecursivelyGetItemShow(TSharedRef<FDetailTreeNode> ParentItem,int32 & ItemShowNum)
```

AST · строки 46–62

```
48 Если (ParentItem->GetVisibility() == ENodeVisibility::Visible)
50   Операция — ItemShowNum++
53 Если (ParentItem->ShouldBeExpanded())
55   Объявляет — TArray< TSharedRef<FDetailTreeNode> > Childrens;
56   Вызывает ParentItem->GetChildren(Childrens)
57   Перебор — for (TSharedRef<FDetailTreeNode> ItemChild : Childrens)
59     Вызывает RecursivelyGetItemShow(ItemChild, ItemShowNum)
```

<a id="sym-1081269"></a>

## SDetailSingleItemRow::OnArrayOrCustomDragLeave

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 65 · function

```
void SDetailSingleItemRow::OnArrayOrCustomDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 65–72

```
67 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
68 Если (DecoratedOp.IsValid())
70   Вызывает DecoratedOp->ResetToDefaultToolTip()
```

<a id="sym-1081270"></a>

## ComputeNewIndex

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 75 · function

```
int32 ComputeNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone)
```

AST · строки 75–92

```
77 Вызывает check(DropZone != EItemDropZone::OntoItem)
79 Объявляет — int32 NewIndex = DropOntoIndex;
80 Если (DropZone == EItemDropZone::BelowItem)
83   Операция — NewIndex++
85 Если (OriginalIndex < NewIndex)
88   Операция — NewIndex--
91 Возвращает ensure(NewIndex >= 0) ? NewIndex : 0
```

<a id="sym-1081271"></a>

## SDetailSingleItemRow::CheckValidDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 94 · function

```
bool SDetailSingleItemRow::CheckValidDrop(const TSharedPtr<SDetailSingleItemRow> RowPtr,EItemDropZone DropZone) const
```

AST · строки 94–121

```
97 Если (DropZone == EItemDropZone::OntoItem)
99   Возвращает false
102 Объявляет — TSharedPtr<FPropertyNode> SwappingPropertyNode = RowPtr->SwappablePropertyNode;
103 Если (SwappingPropertyNode.IsValid() && SwappablePropertyNode.IsValid() && SwappingPropertyNode != SwappablePropertyNode)
105   Объявляет — const int32 OriginalIndex = SwappingPropertyNode->GetArrayIndex();
106   Объявляет — const int32 NewIndex = ComputeNewIndex(OriginalIndex, SwappablePropertyNode->GetArrayIndex(), DropZone);
108   Если (OriginalIndex != NewIndex)
110     Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
111     Объявляет — TSharedPtr<IPropertyHandle> SwappingHandle = PropertyEditorHelpers::GetPropertyHandle(SwappingPropertyNode.ToSharedRef(), DetailsView->GetNotifyHook(), DetailsView->GetPropertyUtilities());
112     Объявляет — TSharedPtr<IPropertyHandleArray> ParentHandle = SwappingHandle->GetParentHandle()->AsArray();
114     Если (ParentHandle.IsValid() && SwappablePropertyNode->GetParentNode() == SwappingPropertyNode->GetParentNode())
116       Возвращает true
120 Возвращает false
```

<a id="sym-1081272"></a>

## SDetailSingleItemRow::OnArrayAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 123 · function

```
FReply SDetailSingleItemRow::OnArrayAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> TargetItem)
```

AST · строки 123–171

```
125 Объявляет — TSharedPtr<FArrayRowDragDropOp> ArrayDropOp = DragDropEvent.GetOperationAs< FArrayRowDragDropOp >();
126 Если (!ArrayDropOp.IsValid())
128   Возвращает FReply::Unhandled()
131 Объявляет — TSharedPtr<SDetailSingleItemRow> RowPtr = ArrayDropOp->Row.Pin();
132 Если (!RowPtr.IsValid())
134   Возвращает FReply::Unhandled()
137 Если (!CheckValidDrop(RowPtr, DropZone))
139   Возвращает FReply::Unhandled()
142 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
144 Объявляет — TSharedPtr<FPropertyNode> SwappingPropertyNode = RowPtr->SwappablePropertyNode;
145 Объявляет — TSharedPtr<IPropertyHandle> SwappingHandle = PropertyEditorHelpers::GetPropertyHandle(SwappingPropertyNode.ToSharedRef(), DetailsView->GetNotifyHook(), DetailsView->GetPropertyUtilities());
146 Объявляет — TSharedPtr<IPropertyHandleArray> ParentHandle = SwappingHandle->GetParentHandle()->AsArray();
147 Объявляет — const int32 OriginalIndex = SwappingPropertyNode->GetArrayIndex();
148 Объявляет — const int32 NewIndex = ComputeNewIndex(OriginalIndex, SwappablePropertyNode->GetArrayIndex(), DropZone);
151 Объявляет — bool bOriginalSwappableExpansion = SwappablePropertyNode->HasNodeFlags(EPropertyNodeFlags::Expanded) != 0;
152 Объявляет — bool bOriginalSwappingExpansion = SwappingPropertyNode->HasNodeFlags(EPropertyNodeFlags::Expanded) != 0;
153 Вызывает SwappablePropertyNode->SetNodeFlags(EPropertyNodeFlags::Expanded, bOriginalSwappingExpansion)
154 Вызывает SwappingPropertyNode->SetNodeFlags(EPropertyNodeFlags::Expanded, bOriginalSwappableExpansion)
156 Вызывает DetailsView->SaveExpandedItems(SwappablePropertyNode->GetParentNodeSharedPtr().ToSharedRef())
157 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MoveRow", "Move Row"));
159 Вызывает SwappingHandle->GetParentHandle()->NotifyPreChange()
161 Вызывает ParentHandle->MoveElementTo(OriginalIndex, NewIndex)
163 Объявляет — FPropertyChangedEvent MoveEvent(SwappingHandle->GetParentHandle()->GetProperty(), EPropertyChangeType::ArrayMove);
164 Вызывает SwappingHandle->GetParentHandle()->NotifyPostChange(EPropertyChangeType::ArrayMove)
165 Если (DetailsView->GetPropertyUtilities().IsValid())
167   Вызывает DetailsView->GetPropertyUtilities()->NotifyFinishedChangingProperties(MoveEvent)
170 Возвращает FReply::Handled()
```

<a id="sym-1081273"></a>

## SDetailSingleItemRow::OnArrayCanAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 173 · function

```
TOptional<EItemDropZone> SDetailSingleItemRow::OnArrayCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> TargetItem)
```

AST · строки 173–202

```
175 Объявляет — TSharedPtr<FArrayRowDragDropOp> ArrayDropOp = DragDropEvent.GetOperationAs< FArrayRowDragDropOp >();
176 Если (!ArrayDropOp.IsValid())
178   Возвращает TOptional<EItemDropZone>()
181 Объявляет — TSharedPtr<SDetailSingleItemRow> RowPtr = ArrayDropOp->Row.Pin();
182 Если (!RowPtr.IsValid())
184   Возвращает TOptional<EItemDropZone>()
188 Объявляет — const FGeometry& Geometry = GetTickSpaceGeometry();
189 Объявляет — const float LocalPointerY = Geometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()).Y;
190 Объявляет — const EItemDropZone OverrideDropZone = LocalPointerY < Geometry.GetLocalSize().Y * 0.5f ? EItemDropZone::AboveItem : EItemDropZone::BelowItem;
192 Объявляет — const bool IsValidDrop = CheckValidDrop(RowPtr, OverrideDropZone);
194 Вызывает ArrayDropOp->SetValidTarget(IsValidDrop)
196 Если (!IsValidDrop)
198   Возвращает TOptional<EItemDropZone>()
201 Возвращает OverrideDropZone
```

<a id="sym-1081274"></a>

## SDetailSingleItemRow::OnArrayHeaderAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 204 · function

```
FReply SDetailSingleItemRow::OnArrayHeaderAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> Type)
```

AST · строки 204–208

```
206 Вызывает OnArrayOrCustomDragLeave(DragDropEvent)
207 Возвращает FReply::Handled()
```

<a id="sym-1081275"></a>

## SDetailSingleItemRow::OnCustomAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 210 · function

```
FReply SDetailSingleItemRow::OnCustomAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> TargetItem)
```

AST · строки 210–221

```
213 Если (ensure(WidgetRow.CustomDragDropHandler))
215   Если (WidgetRow.CustomDragDropHandler->AcceptDrop(DragDropEvent, DropZone))
217     Возвращает FReply::Handled()
220 Возвращает FReply::Unhandled()
```

<a id="sym-1081276"></a>

## SDetailSingleItemRow::OnCustomCanAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 223 · function

```
TOptional<EItemDropZone> SDetailSingleItemRow::OnCustomCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> Type)
```

AST · строки 223–231

```
226 Если (ensure(WidgetRow.CustomDragDropHandler))
228   Возвращает WidgetRow.CustomDragDropHandler->CanAcceptDrop(DragDropEvent, DropZone)
230 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1081277"></a>

## SDetailSingleItemRow::GetPropertyNode

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 233 · function

```
TSharedPtr<FPropertyNode> SDetailSingleItemRow::GetPropertyNode() const
```

AST · строки 233–252

```
235 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Customization->GetPropertyNode();
236 Если (!PropertyNode.IsValid() && Customization->DetailGroup.IsValid())
238   Записывает в PropertyNode значение Customization->DetailGroup->GetHeaderPropertyNode()
242 Если (!PropertyNode.IsValid() && Customization->HasCustomBuilder())
244   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Customization->CustomBuilderRow->GetPropertyHandle();
245   Если (PropertyHandle.IsValid())
247     Записывает в PropertyNode значение StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode()
251 Возвращает PropertyNode
```

<a id="sym-1081278"></a>

## SDetailSingleItemRow::GetPropertyHandle

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 254 · function

```
TSharedPtr<IPropertyHandle> SDetailSingleItemRow::GetPropertyHandle() const
```

AST · строки 254–274

```
256 Объявляет — TSharedPtr<IPropertyHandle> Handle;
257 Если (const TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode())
259   Если (const TSharedPtr<FDetailTreeNode> OwnerTreeNodePtr = OwnerTreeNode.Pin())
261     Если (TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePtr->GetDetailsViewSharedPtr())
263       Записывает в Handle значение PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), DetailsView->GetNotifyHook(), DetailsView->GetPropertyUtilities())
267 Иначе
267   Если (WidgetRow.PropertyHandles.Num() > 0)
270     Записывает в Handle значение WidgetRow.PropertyHandles[0]
273 Возвращает Handle
```

<a id="sym-1081279"></a>

## SDetailSingleItemRow::UpdateResetToDefault

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 276 · function

```
void SDetailSingleItemRow::UpdateResetToDefault()
```

AST · строки 276–297

```
278 Записывает в bCachedResetToDefaultVisible значение false
280 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
281 Если (WidgetRow.CustomResetToDefault.IsSet())
283   Записывает в bCachedResetToDefaultVisible значение WidgetRow.CustomResetToDefault.GetValue().IsResetToDefaultVisible(PropertyHandle)
284   Завершает вызов без значения
287 Если (PropertyHandle.IsValid())
289   Если (PropertyHandle->HasMetaData("NoResetToDefault") || PropertyHandle->GetInstanceMetaData("NoResetToDefault"))
291     Записывает в bCachedResetToDefaultVisible значение false
292     Завершает вызов без значения
295   Записывает в bCachedResetToDefaultVisible значение PropertyHandle->CanResetToDefault()
```

<a id="sym-1081280"></a>

## SDetailSingleItemRow::Construct

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 299 · function

```
void SDetailSingleItemRow::Construct(const FArguments & InArgs,FDetailLayoutCustomization * InCustomization,bool bHasMultipleColumns,TSharedRef<FDetailTreeNode> InOwnerTreeNode,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST с фрагментами · строки 299–896

```
301 Записывает в OwnerTreeNode значение InOwnerTreeNode
302 Записывает в bAllowFavoriteSystem значение InArgs._AllowFavoriteSystem
303 Записывает в Customization значение InCustomization
305 Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
307 Объявляет — FOnTableRowDragLeave DragLeaveDelegate;
308 Объявляет — FOnAcceptDrop AcceptDropDelegate;
309 Объявляет — FOnCanAcceptDrop CanAcceptDropDelegate;
311 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = InOwnerTreeNode->GetDetailsViewSharedPtr();
312 Объявляет — const FDetailColumnSizeData& ColumnSizeData = DetailsView ? DetailsView->GetColumnSizeData() : FDetailColumnSizeData();
314 Вызывает PulseAnimation.AddCurve(0.0f, UE::PropertyEditor::Private::PulseAnimationLength, ECurveEaseFunction::CubicInOut)
317 Объявляет — const TSharedPtr<FPropertyNode> AssociatedPropertyNode = GetPropertyNode();
318 Если (DetailsView && DetailsView->IsNodeAnimating(AssociatedPropertyNode))
321   Объявляет — float AnimationTime = DetailsView->GetNodeAnimationTime(AssociatedPropertyNode);
322   Вызывает PulseAnimation.Play(SharedThis(this), false, AnimationTime)
325 Объявляет — TSharedPtr<FDetailCategoryImpl> Category = InOwnerTreeNode->GetParentCategory();
327 Объявляет — const bool bIsValidTreeNode = InOwnerTreeNode->GetParentCategory().IsValid() && InOwnerTreeNode->GetParentCategory()->IsParentLayoutValid();
328 Если (bIsValidTreeNode)
330   Если (Customization->IsValidCustomization())
332     Объявляет — TSharedPtr<FDetailGroup> Group = nullptr;
333     Записывает в WidgetRow значение Customization->GetWidgetRow()
336     Вызывает PopulateExtensionWidget()
340     Если (WidgetRow.IsCopyPasteBound())
342       Записывает в CopyAction значение WidgetRow.CopyMenuAction
343       Записывает в PasteAction значение WidgetRow.PasteMenuAction
345     Иначе
347       Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
348       Объявляет — static const FName DisableCopyPasteMetaDataName("DisableCopyPaste");
349       Если (PropertyNode.IsValid() && !PropertyNode->ParentOrSelfHasMetaData(DisableCopyPasteMetaDataName))
351         Записывает в CopyAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnCopyProperty)
352         Записывает в PasteAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnPasteProperty)
353         Записывает в PasteAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailSingleItemRow::CanPasteProperty)
355       Иначе
355         Если (Group = Customization->DetailGroup; Group.IsValid())
358           Записывает в CopyAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnCopyGroup)
359           Записывает в CopyAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailSingleItemRow::CanCopyGroup)
361           Записывает в PasteAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnPasteGroup)
362           Записывает в PasteAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailSingleItemRow::CanPasteGroup)
364         Иначе
366           Записывает в CopyAction.ExecuteAction значение FExecuteAction::CreateLambda([]() {})
367           Записывает в CopyAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([]() { return false; })
368           Записывает в PasteAction.ExecuteAction значение FExecuteAction::CreateLambda([]() {})
369           Записывает в PasteAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([]() { return false; })
373     Если (WidgetRow.IsCopyToTextBound())
375       Записывает в OnCopyToTextDelegate значение WidgetRow.OnCopyToTextDelegate.Pin()
377     Иначе
377       Если (Category.IsValid())
379         Записывает в OnCopyToTextDelegate значение Category->OnCopyToText()
382       Иначе
382         Если (Group.IsValid())
384           Если (TSharedPtr<FOnCopyToText> GroupOnCopyToTextDelegate = Group->OnCopyToText())
386             Записывает в OnCopyToTextDelegate значение GroupOnCopyToTextDelegate
390     Объявляет — bool bIncludeEditCondition = true;
392     Если (WidgetRow.IsPasteFromTextBound())
394       Записывает в OnPasteFromTextDelegate значение WidgetRow.OnPasteFromTextDelegate.Pin()
396     Иначе
396       Если (Category.IsValid())
398         Записывает в OnPasteFromTextDelegate значение Category->OnPasteFromText()
403         Записывает в bIncludeEditCondition значение false
406       Иначе
406         Если (Group.IsValid())
408           Если (TSharedPtr<FOnPasteFromText> GroupOnPasteFromTextDelegate = Group->OnPasteFromText())
410             Записывает в OnPasteFromTextDelegate значение GroupOnPasteFromTextDelegate
416     Если (OnPasteFromTextDelegate.IsValid())
418       Вызывает OnPasteFromTextDelegate->AddSP(this, &SDetailSingleItemRow::OnPasteFromText, bIncludeEditCondition)
422     Объявляет — TSharedPtr<SWidget> NameWidget = WidgetRow.NameWidget.Widget;
424     Объявляет — TSharedPtr<SWidget> ValueWidget = SNew(SConstrainedBox) .MinWidth(WidgetRow.ValueWidget.MinWidth) .MaxWidth(WidgetRow.ValueWidget.MaxWidth) [ WidgetRow.ValueWidget.Widget ];
432     Объявляет — TSharedPtr<SWidget> ExtensionWidget = WidgetRow.ExtensionWidget.Widget;
435     Объявляет — TAttribute<bool> PropertyEnabledAttribute = InOwnerTreeNode->IsPropertyEditingEnabled();
436     Объявляет — TAttribute<bool> RowEditConditionAttribute = WidgetRow.EditConditionValue;
437     Объявляет — TAttribute<bool> RowIsEnabledAttribute = WidgetRow.IsEnabledAttr;
439     Объявляет — TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::CreateLambda( [PropertyEnabledAttribute, RowIsEnabledAttribute, RowEditConditionAttribute]() { return PropertyEnabledAttribute.Get(true) && RowIsEnabledAttribute.Get(true) && RowEditConditionAttribute.Get(true); });
445     Объявляет — TAttribute<bool> RowIsValueEnabledAttribute = WidgetRow.IsValueEnabledAttr;
446     Объявляет — TAttribute<bool> IsValueEnabledAttribute = TAttribute<bool>::CreateLambda( [IsEnabledAttribute, RowIsValueEnabledAttribute]() { return IsEnabledAttribute.Get() && RowIsValueEnabledAttribute.Get(true); });
452     Вызывает NameWidget->SetEnabled(IsEnabledAttribute)
453     Вызывает ValueWidget->SetEnabled(IsValueEnabledAttribute)
454     Вызывает ExtensionWidget->SetEnabled(IsEnabledAttribute)
456     Объявляет — TSharedRef<SSplitter> Splitter = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .HighlightedHandleIndex(ColumnSizeData.GetHoveredSplitterIndex()) .OnHandleHovered(ColumnSizeData.GetOnSplitterHandleHovered());
463     Записывает в Widget значение SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SDetailSingleItemRow::GetInnerBackgroundColor) .Padding(0.0f) [ Splitter ]
473     Объявляет — TSharedRef<SHorizontalBox> NameColumnBox = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand);
477     Операция — NameColumnBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0.0f) .AutoWidth() [ SNew(SDetailRowIndent, SharedThis(this)) ]
486     Если (WidgetRow.CustomDragDropHandler)
488       Объявляет — TSharedPtr<SDetailSingleItemRow> InRow = SharedThis(this);
491       Если (WidgetRow.CustomDragDropHandler->UseHandleWidget())
493         Объявляет — TSharedRef<SWidget> ReorderHandle = PropertyEditorHelpers::MakePropertyReorderHandle(InRow, IsEnabledAttribute);
495         Операция — NameColumnBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(-4.0f, 0.0f, -10.0f, 0.0f) .AutoWidth() [ ReorderHandle ]
505       Записывает в DragLeaveDelegate значение FOnTableRowDragLeave::CreateSP(this, &SDetailSingleItemRow::OnArrayOrCustomDragLeave)
506       Записывает в AcceptDropDelegate значение FOnAcceptDrop::CreateSP(this, &SDetailSingleItemRow::OnCustomAcceptDrop)
507       Записывает в CanAcceptDropDelegate значение FOnCanAcceptDrop::CreateSP(this, &SDetailSingleItemRow::OnCustomCanAcceptDrop)
509     Иначе
509       Если (TSharedPtr<FPropertyNode> PropertyNode = Customization->GetPropertyNode())
511         Если (PropertyNode->IsReorderable())
513           Объявляет — TSharedPtr<SDetailSingleItemRow> InRow = SharedThis(this);
514           Объявляет — TSharedRef<SWidget> ArrayHandle = PropertyEditorHelpers::MakePropertyReorderHandle(InRow, IsEnabledAttribute);
516           Операция — NameColumnBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(-4.0f, 0.0f, -10.0f, 0.0f) .AutoWidth() [ ArrayHandle ]
525           Записывает в SwappablePropertyNode значение PropertyNode
528         Если (PropertyNode->IsReorderable() || (CastField<FArrayProperty>(PropertyNode->GetProperty()) != nullptr && CastField<FObjectProperty>(CastField<FArrayProperty>(PropertyNode->GetProperty())->Inner) != nullptr))
532           Записывает в DragLeaveDelegate значение FOnTableRowDragLeave::CreateSP(this, &SDetailSingleItemRow::OnArrayOrCustomDragLeave)
533           Записывает в AcceptDropDelegate значение FOnAcceptDrop::CreateSP(this, PropertyNode->IsReorderable() ? &SDetailSingleItemRow::OnArrayAcceptDrop : &SDetailSingleItemRow::OnArrayHeaderAcceptDrop)
534           Записывает в CanAcceptDropDelegate значение FOnCanAcceptDrop::CreateSP(this, &SDetailSingleItemRow::OnArrayCanAcceptDrop)
538     Операция — NameColumnBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f,0.0f,0.0f,0.0f) .AutoWidth() [ SNew(SDetailExpanderArrow, SharedThis(this)) ]
547     Операция — NameColumnBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f,0.0f,0.0f,0.0f) .AutoWidth() [ SNew(SEditConditionWidget) .EditConditionValue(WidgetRow.EditConditionValue) .OnEditConditionValueChanged(WidgetRow.OnEditConditionValueChanged) ]
558     Если (bHasMultipleColumns)
560       Операция — NameColumnBox->AddSlot() .HAlign(WidgetRow.NameWidget.HorizontalAlignment) .VAlign(WidgetRow.NameWidget.VerticalAlignment) .Padding(2.0f,0.0f,0.0f,0.0f) [ NameWidget.ToSharedRef() ]
570       Операция — Splitter->AddSlot() .Value(ColumnSizeData.GetNameColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnNameColumnResized()) [ GetNameWidget(NameColumnBox, GetPropertyNode()) ]
579       Операция — Splitter->AddSlot() .Value(ColumnSizeData.GetValueColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnValueColumnResized()) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(WidgetRow.ValueWidget.HorizontalAlignment) .VAlign(WidgetRow.ValueWidget.VerticalAlignment) .Padding(DetailWidgetConstants::RightRowPadding) [ ValueWidget.ToSharedRef() ] // extension widget + SHorizontalBox::Slot() .HAlign(WidgetRow.ExtensionWidget.HorizontalAlignment) .VAlign(WidgetRow.ExtensionWidget.VerticalAlignment) .Padding(5.0f,0.0f,0.0f,0.0f) .AutoWidth() [ ExtensionWidget.ToSharedRef() ] ]
603     Иначе
607       Вызывает NameColumnBox->SetEnabled(IsEnabledAttribute)
608       Операция — NameColumnBox->AddSlot() .HAlign(WidgetRow.WholeRowWidget.HorizontalAlignment) .VAlign(WidgetRow.WholeRowWidget.VerticalAlignment) .Padding(2.0f,0.0f,0.0f,0.0f) [ WidgetRow.WholeRowWidget.Widget ]
616       Операция — Splitter->AddSlot() .Value(ColumnSizeData.GetWholeRowColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnWholeRowColumnResized()) [ NameColumnBox ]
624     Объявляет — TSharedPtr<SWidget> RightmostWidget;
625     Если (GetPropertyNode().IsValid() && DetailsView && DetailsView->GetDisplayManager().IsValid())
629       Объявляет — TSharedPtr<FDetailsDisplayManager> DisplayManagerLocal = DetailsView->GetDisplayManager();
631       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DisplayManagerLocal->CanConstructPropertyUpdatedWidgetBuilder())
634       Записывает в DisplayManager значение MoveTemp(DisplayManagerLocal)
636       Объявляет — auto FindParentUObject = [](FPropertyNode* Cursor) -> FObjectPropertyNode* { while(Cursor) { FObjectPropertyNode* ParentObjectNode = Cursor->AsObjectNode(); if (ParentObjectNode) { return ParentObjectNode; } else { Cursor = Cursor->GetParentNode(); } } return nullptr; };
653       Объявляет — FObjectPropertyNode* OwningObjectNode = FindParentUObject(Customization->GetPropertyNode().Get());
654       Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
655       Если (OwningObjectNode)
657         Вызывает Objects.Reserve(OwningObjectNode->GetNumObjects())
658         Цикл — for(int32 Index = 0, End = OwningObjectNode->GetNumObjects(); Index < End; ++Index)
660           Если (UObject* CategoryObject = OwningObjectNode->GetUObject(Index))
662             Вызывает Objects.Add(CategoryObject)
667       Объявляет — TSharedPtr<FPropertyNode> PropertyNode = InOwnerTreeNode->GetPropertyNode();
668       Объявляет — TStrongObjectPtr<UObject> PinnedObject;
669       Если (!Objects.IsEmpty())
671         Записывает в PinnedObject значение Objects[0].Pin()
673       Если (PropertyNode && PinnedObject.IsValid())
675         Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyNode::CreatePropertyPath( PropertyNode.ToSharedRef() );
677         Если (PropertyPath->IsValid())
679           Объявляет — FConstructPropertyUpdatedWidgetBuilderArgs Args;
680           Записывает в Args.ResetToDefaultAction значение FExecuteAction::CreateSPLambda(this, [this] { this->OnResetToDefaultClicked(); if (TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin()) { if (TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePinned->GetDetailsViewSharedPtr()) { DetailsView->RequestForceRefresh(); } } })
692           Записывает в Args.Objects значение &Objects
693           Записывает в Args.PropertyPath значение PropertyPath
694           Записывает в Args.Category значение Category.IsValid() ? Category->GetCategoryName() : NAME_None
696           Записывает в PropertyUpdatedWidgetBuilder значение DisplayManager->ConstructPropertyUpdatedWidgetBuilder(Args)
698           Если (PropertyUpdatedWidgetBuilder.IsValid())
700             Объявляет — TAttribute<bool> IsHovered = TAttribute<bool>::CreateSP( this, &SDetailSingleItemRow::IsHovered);
701             Вызывает PropertyUpdatedWidgetBuilder->Bind_IsRowHovered(IsHovered)
706       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
709     Если (PropertyUpdatedWidgetBuilder.IsValid())
711       Записывает в RightmostWidget значение PropertyUpdatedWidgetBuilder->GenerateWidget()
716     Если (RightmostWidget.IsValid())
720     Иначе
720       Если (WidgetRow.HasResetToDefaultContent())
722         Записывает в RightmostWidget значение WidgetRow.ResetToDefaultWidget.Widget
724       Иначе
726         Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
728         Вызывает UpdateResetToDefault()
729         Объявляет — FPropertyRowExtensionButton& ResetToDefault = ExtensionButtons.AddDefaulted_GetRef();
730         Записывает в ResetToDefault.Label значение NSLOCTEXT("PropertyEditor", "ResetToDefault", "Reset to Default")
731         Записывает в ResetToDefault.UIAction значение FUIAction( FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnResetToDefaultClicked), FCanExecuteAction::CreateLambda([this, IsValueEnabledAttribute]() { return IsResetToDefaultVisible() && IsValueEnabledAttribute.Get(true); }) )
742         Объявляет — static FSlateIcon EnabledResetToDefaultIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault");
743         Объявляет — static FSlateIcon DisabledResetToDefaultIcon(FAppStyle::Get().GetStyleSetName(), "NoBrush");
744         Записывает в ResetToDefault.Icon значение TAttribute<FSlateIcon>::Create([this]() { return IsResetToDefaultVisible() ? EnabledResetToDefaultIcon : DisabledResetToDefaultIcon; })
751         Записывает в ResetToDefault.ToolTip значение TAttribute<FText>::Create([this]() { return IsResetToDefaultVisible() ? NSLOCTEXT("PropertyEditor", "ResetToDefaultPropertyValueToolTip", "Reset this property to its default value.") : FText::GetEmpty(); })
758         Вызывает CreateGlobalExtensionWidgets(ExtensionButtons)
760         Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
761         Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
762         Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
763         Вызывает ToolbarBuilder.SetIsFocusable(false)
765         Перебор — for (const FPropertyRowExtensionButton& Extension : ExtensionButtons)
767           Вызывает ToolbarBuilder.AddToolBarButton(Extension.UIAction, NAME_None, Extension.Label, Extension.ToolTip, Extension.Icon)
770         Записывает в RightmostWidget значение ToolbarBuilder.MakeWidget()
773     Операция — Splitter->AddSlot() .Value(ColumnSizeData.GetRightColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnRightColumnResized()) .MinSize(ColumnSizeData.GetRightColumnMinWidth()) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SDetailSingleItemRow::GetOuterBackgroundColor) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.0f) [ RightmostWidget.ToSharedRef() ] ]
790 Иначе
794   Записывает в Widget значение SNew(SSpacer)
797 Записывает в OwnerTableViewWeak значение InOwnerTableView
798 Объявляет — auto GetScrollbarWellBrush = [this]() { return SDetailTableRowBase::IsScrollBarVisible(OwnerTableViewWeak) ? FAppStyle::Get().GetBrush("DetailsView.GridLine") : FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle"); };
805 Объявляет — auto GetScrollbarWellTint = [this]() { return SDetailTableRowBase::IsScrollBarVisible(OwnerTableViewWeak) ? FStyleColors::White : this->GetOuterBackgroundColor(); };
812 Объявляет — auto GetHighlightBorderPadding = [this]() { return this->IsHighlighted() ? FMargin(1) : FMargin(0); };
817 Объявляет — static const FDetailsViewStyleKey& PrimaryKey = SDetailsView::GetPrimaryDetailsViewStyleKey();
820 Если (Category.IsValid() && Category->IsEmpty())
822   Операция — this->ChildSlot [ SNullWidget::NullWidget ]
827 Иначе
829   Объявляет — TSharedRef<SWidget> ContentBorder = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0.0f, 0.0f, 0.0f, 1.0f)) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SBox) .MinDesiredHeight(PropertyEditorConstants::PropertyRowHeight) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.Highlight")) .Padding_Lambda(GetHighlightBorderPadding) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SDetailSingleItemRow::GetOuterBackgroundColor) .Padding(0.0f) [ Widget ] ] ] ] ];
858   Если (Category.IsValid() && Category->GetColor().IsSet())
860     Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f) .MaxWidth(2.f) [ SNew(SColorBlock) .Color(Category->GetColor().GetValue()) ] + SHorizontalBox::Slot() .Padding(0.f) .FillContentWidth(1.0f) [ ContentBorder ] ]
878   Иначе
880     Операция — this->ChildSlot [ ContentBorder ]
887 Вызывает STableRow< TSharedPtr< FDetailTreeNode > >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false) .OnDragLeave(DragLeaveDelegate) .OnAcceptDrop(AcceptDropDelegate) .OnCanAcceptDrop(CanAcceptDropDelegate), InOwnerTableView )
```

<a id="sym-1081281"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00102

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 366 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00102()
```

Лямбда AST · строки 366–366

```
366 Захват лямбды — []
366 Пустое тело функции.
```

<a id="sym-1081282"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00202

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 367 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00202()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — []
367 Возвращает false
```

<a id="sym-1081283"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00302

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 368 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00302()
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — []
368 Пустое тело функции.
```

<a id="sym-1081284"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00402

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 369 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00402()
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — []
369 Возвращает false
```

<a id="sym-1081285"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00502

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 441 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00502()
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — [PropertyEnabledAttribute, RowIsEnabledAttribute, RowEditConditionAttribute]
442 Возвращает PropertyEnabledAttribute.Get(true) && RowIsEnabledAttribute.Get(true) && RowEditConditionAttribute.Get(true)
```

<a id="sym-1081286"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00602

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 448 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00602()
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [IsEnabledAttribute, RowIsValueEnabledAttribute]
449 Возвращает IsEnabledAttribute.Get() && RowIsValueEnabledAttribute.Get(true)
```

<a id="sym-1081287"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00702

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 637 · function

```
FObjectPropertyNode * SDetailSingleItemRow::Construct::__anonfdb15de00702(FPropertyNode* Cursor)
```

Лямбда AST · строки 637–651

```
636 Захват лямбды — []
638 Цикл с условием — while(Cursor)
640   Объявляет — FObjectPropertyNode* ParentObjectNode = Cursor->AsObjectNode();
641   Если (ParentObjectNode)
643     Возвращает ParentObjectNode
645   Иначе
647     Записывает в Cursor значение Cursor->GetParentNode()
650 Возвращает nullptr
```

<a id="sym-1081288"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00802

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 681 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00802
```

Лямбда AST · строки 681–691

```
680 Захват лямбды — [this]
682 Вызывает this->OnResetToDefaultClicked()
684 Если (TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin())
686   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePinned->GetDetailsViewSharedPtr())
688     Вызывает DetailsView->RequestForceRefresh()
```

<a id="sym-1081289"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00902

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 734 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00902()
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — [this, IsValueEnabledAttribute]
735 Возвращает IsResetToDefaultVisible() && IsValueEnabledAttribute.Get(true)
```

<a id="sym-1081290"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00a02

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 745 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00a02()
```

Лямбда AST · строки 745–749

```
744 Захват лямбды — [this]
746 Возвращает IsResetToDefaultVisible() ? EnabledResetToDefaultIcon : DisabledResetToDefaultIcon
```

<a id="sym-1081291"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00b02

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 752 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00b02()
```

Лямбда AST · строки 752–756

```
751 Захват лямбды — [this]
753 Возвращает IsResetToDefaultVisible() ? NSLOCTEXT("PropertyEditor", "ResetToDefaultPropertyValueToolTip", "Reset this property to its default value.") : FText::GetEmpty()
```

<a id="sym-1081292"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00c02

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 799 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00c02()
```

Лямбда AST · строки 799–803

```
798 Захват лямбды — [this]
800 Возвращает SDetailTableRowBase::IsScrollBarVisible(OwnerTableViewWeak) ? FAppStyle::Get().GetBrush("DetailsView.GridLine") : FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-1081293"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00d02

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 806 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00d02()
```

Лямбда AST · строки 806–810

```
805 Захват лямбды — [this]
807 Возвращает SDetailTableRowBase::IsScrollBarVisible(OwnerTableViewWeak) ? FStyleColors::White : this->GetOuterBackgroundColor()
```

<a id="sym-1081294"></a>

## SDetailSingleItemRow::Construct::__anonfdb15de00e02

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 813 · function

```
SDetailSingleItemRow::Construct::__anonfdb15de00e02()
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [this]
814 Возвращает this->IsHighlighted() ? FMargin(1) : FMargin(0)
```

<a id="sym-1081295"></a>

## SDetailSingleItemRow::SetPropertyColorationTarget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 898 · function

```
void SDetailSingleItemRow::SetPropertyColorationTarget(bool bSelectActors)
```

AST · строки 898–920

```
900 Объявляет — const TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
901 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
903 Если (PropertyNode.IsValid() && PropertyHandle.IsValid())
905   Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
906   Объявляет — TSharedPtr<IPropertyHandle> Handle = PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), DetailsView->GetNotifyHook(), DetailsView->GetPropertyUtilities());
908   Объявляет — FString Value;
909   Если (Handle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
911     Объявляет — FProperty* Property = PropertyHandle->GetProperty();
913     Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = PropertyNode->BuildPropertyChain(Property);
914     Вызывает check(PropertyChain.IsUnique())
916     Объявляет — FProperty* TopProperty = PropertyChain->GetHead()->GetValue();
917     Вызывает GEditor->SetPropertyColorationTarget(GWorld, Value, Property, TopProperty->GetOwnerClass(), &PropertyChain, bSelectActors)
```

<a id="sym-1081296"></a>

## SDetailSingleItemRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 922 · function

```
FReply SDetailSingleItemRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 922–958

```
924 Если (MouseEvent.GetModifierKeys().IsShiftDown())
926   Объявляет — bool bIsHandled = false;
927   Если (CopyAction.CanExecute() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
929     Вызывает CopyAction.Execute()
930     Вызывает PulseAnimation.Play(SharedThis(this))
931     Записывает в bIsHandled значение true
934   Иначе
934     Если (PasteAction.CanExecute() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OwnerTreeNode.Pin()->GetDetailsViewSharedPtr()->IsPropertyEditingEnabled())
936       Вызывает PasteAction.Execute()
937       Вызывает PulseAnimation.Play(SharedThis(this))
938       Если (TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode())
941         Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
942         Вызывает DetailsView->MarkNodeAnimating(PropertyNode, UE::PropertyEditor::Private::PulseAnimationLength)
944       Записывает в bIsHandled значение true
947   Если (bIsHandled)
949     Возвращает FReply::Handled()
952 Иначе
952   Если (MouseEvent.GetModifierKeys().IsControlDown() && GEditor && GWorld)
954     Вызывает SetPropertyColorationTarget()
957 Возвращает SDetailTableRowBase::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1081297"></a>

## SDetailSingleItemRow::IsResetToDefaultVisible

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 960 · function

```
bool SDetailSingleItemRow::IsResetToDefaultVisible() const
```

AST · строки 960–963

```
962 Возвращает bCachedResetToDefaultVisible
```

<a id="sym-1081298"></a>

## SDetailSingleItemRow::OnResetToDefaultClicked

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 965 · function

```
void SDetailSingleItemRow::OnResetToDefaultClicked() const
```

AST · строки 965–988

```
967 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
968 Если (WidgetRow.CustomResetToDefault.IsSet())
970   Вызывает WidgetRow.CustomResetToDefault.GetValue().OnResetToDefaultClicked(PropertyHandle)
972 Иначе
972   Если (PropertyHandle.IsValid())
974     Объявляет — TSharedPtr<IPropertyHandleOptional> OptionalHandle = PropertyHandle->AsOptional();
975     Если (!OptionalHandle.IsValid())
978       Записывает в OptionalHandle значение PropertyHandle->GetParentHandle()->AsOptional()
979       Если (OptionalHandle.IsValid())
981         Записывает в PropertyHandle значение PropertyHandle->GetParentHandle()
985     Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1081299"></a>

## SDetailSingleItemRow::GetOuterBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 991 · function

```
FSlateColor SDetailSingleItemRow::GetOuterBackgroundColor() const
```

AST · строки 991–999

```
993 Если (IsHighlighted() || DragOperation.IsValid())
995   Возвращает FAppStyle::Get().GetSlateColor("Colors.Hover")
998 Возвращает PropertyEditorConstants::GetRowBackgroundColor(0, this->IsHovered())
```

<a id="sym-1081300"></a>

## SDetailSingleItemRow::GetInnerBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1002 · function

```
FSlateColor SDetailSingleItemRow::GetInnerBackgroundColor() const
```

AST · строки 1002–1023

```
1004 Объявляет — FSlateColor Color;
1006 Если (IsHighlighted())
1008   Записывает в Color значение FAppStyle::Get().GetSlateColor("Colors.Hover")
1010 Иначе
1012   Объявляет — const int32 IndentLevel = GetIndentLevelForBackgroundColor();
1013   Записывает в Color значение PropertyEditorConstants::GetRowBackgroundColor(IndentLevel, this->IsHovered())
1016 Если (PulseAnimation.IsPlaying())
1018   Объявляет — float Lerp = PulseAnimation.GetLerp();
1019   Возвращает FMath::Lerp(FAppStyle::Get().GetSlateColor("Colors.Hover2").GetSpecifiedColor(), Color.GetSpecifiedColor(), Lerp)
1022 Возвращает Color
```

<a id="sym-1081301"></a>

## SDetailSingleItemRow::OnCopyGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1025 · function

```
void SDetailSingleItemRow::OnCopyGroup()
```

AST · строки 1025–1092

```
1027 Если (!OwnerTreeNode.IsValid())
1029   Завершает вызов без значения
1032 Если (TArray<TSharedPtr<IPropertyHandle>> GroupProperties = GetPropertyHandles(true); !GroupProperties.IsEmpty())
1035   Объявляет — TArray<FString> PropertiesNotCopied;
1036   Вызывает PropertiesNotCopied.Reserve(GroupProperties.Num())
1038   Объявляет — TMap<FString, FString> PropertyValues;
1039   Вызывает PropertyValues.Reserve(GroupProperties.Num())
1041   Объявляет — const FGuid OperationGuid = FGuid::NewGuid();
1043   Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : GroupProperties)
1045     Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
1047       Объявляет — FString PropertyPath = UE::PropertyEditor::GetPropertyPath(PropertyHandle);
1049       Объявляет — FString PropertyValueStr;
1052       Если (OnCopyToTextDelegate.IsValid())
1054         Вызывает OnCopyToTextDelegate->Broadcast(PropertyHandle, PropertyValueStr, OperationGuid)
1057       Если (!PropertyValueStr.IsEmpty())
1059         Вызывает PropertyValues.Add(PropertyPath, PropertyValueStr)
1061       Иначе
1061         Если (PropertyHandle->GetValueAsFormattedString(PropertyValueStr, PPF_Copy) == FPropertyAccess::Success)
1063           Вызывает PropertyValues.Add(PropertyPath, PropertyValueStr)
1065         Иначе
1067           Вызывает PropertiesNotCopied.Add(PropertyHandle->GetPropertyDisplayName().ToString())
1072   Если (!PropertiesNotCopied.IsEmpty())
1074     Вызывает UE_LOGF( LogPropertyNode, Warning, "One or more of the properties in group \"%ls\" was not copied:\n%ls", *GetRowNameText(), *FString::Join(PropertiesNotCopied, TEXT("\n")))
1082   Вызывает FPropertyEditorClipboard::ClipboardCopy([&PropertyValues](TMap<FName, FString>& OutTaggedClipboard) { for (const TPair<FString, FString>& PropertyValuePair : PropertyValues) { OutTaggedClipboard.Add(FName(PropertyValuePair.Key), PropertyValuePair.Value); } })
1090   Вызывает PulseAnimation.Play(SharedThis(this))
```

<a id="sym-1081302"></a>

## SDetailSingleItemRow::OnCopyGroup::__anonfdb15de00f02

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1083 · function

```
SDetailSingleItemRow::OnCopyGroup::__anonfdb15de00f02(TMap<FName, FString>& OutTaggedClipboard)
```

Лямбда AST · строки 1083–1088

```
1082 Захват лямбды — [&PropertyValues]
1084 Перебор — for (const TPair<FString, FString>& PropertyValuePair : PropertyValues)
1086   Вызывает OutTaggedClipboard.Add(FName(PropertyValuePair.Key), PropertyValuePair.Value)
```

<a id="sym-1081303"></a>

## SDetailSingleItemRow::CanCopyGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1094 · function

```
bool SDetailSingleItemRow::CanCopyGroup() const
```

AST · строки 1094–1103

```
1096 Если (!OwnerTreeNode.IsValid())
1098   Возвращает false
1101 Объявляет — TArray<TSharedPtr<IPropertyHandle>> GroupPropertyHandles = GetPropertyHandles(true);
1102 Возвращает !GroupPropertyHandles.IsEmpty()
```

<a id="sym-1081304"></a>

## SDetailSingleItemRow::OnPasteGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1105 · function

```
void SDetailSingleItemRow::OnPasteGroup()
```

AST · строки 1105–1145

```
1107 Если (!OwnerTreeNode.IsValid() || !CanPasteGroup())
1110   Завершает вызов без значения
1113 Если (OnPasteFromTextDelegate.IsValid())
1115   Если (const TArray<TSharedPtr<IPropertyHandle>> GroupProperties = GetPropertyHandles(true); !GroupProperties.IsEmpty())
1118     Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "PasteGroupProperties", "Paste Group Properties"));
1120     Объявляет — TArray<FString> PropertiesNotPasted;
1121     Вызывает PropertiesNotPasted.Reserve(GroupProperties.Num())
1124     Объявляет — const FGuid OperationGuid = FGuid::NewGuid();
1126     Перебор — for (const TPair<FName, FString>& PropertyNameValuePair : PreviousClipboardData.PropertyValues)
1128       Вызывает OnPasteFromTextDelegate->Broadcast(PropertyNameValuePair.Key.ToString(), PropertyNameValuePair.Value, OperationGuid)
1132     Если (!PropertiesNotPasted.IsEmpty())
1134       Вызывает UE_LOGF( LogPropertyNode, Warning, "One or more of the properties in group \"%ls\" was not pasted:\n%ls", *GetRowNameText(), *FString::Join(PropertiesNotPasted, TEXT("\n")))
1142     Вызывает ForceRefresh()
```

<a id="sym-1081305"></a>

## SDetailSingleItemRow::CanPasteGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1147 · function

```
bool SDetailSingleItemRow::CanPasteGroup()
```

AST · строки 1147–1210

```
1149 Если (!OwnerTreeNode.IsValid())
1151   Возвращает false
1154 Объявляет — const TArray<TSharedPtr<IPropertyHandle>> GroupPropertyHandles = GetPropertyHandles(true);
1155 Объявляет — const TArray<TSharedPtr<FPropertyNode>> GroupPropertyNodes = GetPropertyNodesFromHandles(GroupPropertyHandles);
1158 Объявляет — const bool bHasEditables = Algo::AnyOf(GroupPropertyNodes, [](const TSharedPtr<FPropertyNode>& InPropertyNode) { constexpr bool bIncludeEditConditionForConstCheck = false; return !InPropertyNode->IsEditConst(bIncludeEditConditionForConstCheck); });
1165 Если (!bHasEditables)
1167   Возвращает false
1170 Объявляет — FString ClipboardContent;
1171 Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardContent)
1174 Если (PreviousClipboardData.Content.Get({}).Equals(ClipboardContent))
1176   Возвращает PreviousClipboardData.bIsApplicable
1180 Вызывает PreviousClipboardData.Reset()
1183 Если (!UE::PropertyEditor::Internal::IsJsonString(ClipboardContent))
1185   Возвращает false
1188 Вызывает PreviousClipboardData.Reserve(GroupPropertyHandles.Num())
1190 Если (!UE::PropertyEditor::Internal::TryParseClipboard(ClipboardContent, PreviousClipboardData.PropertyValues))
1192   Возвращает false
1195 Вызывает PreviousClipboardData.PropertyValues.GenerateKeyArray(PreviousClipboardData.PropertyNames)
1197 Объявляет — TArray<FString> PropertyNames;
1198 Вызывает Algo::Transform(GroupPropertyHandles, PropertyNames, [](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { return UE::PropertyEditor::GetPropertyPath(InPropertyHandle); })
1203 Вызывает PreviousClipboardData.PropertyNames.Sort(FNameLexicalLess())
1204 Вызывает PropertyNames.Sort()
1207 Записывает в PreviousClipboardData.Content значение ClipboardContent
1209 Возвращает PreviousClipboardData.bIsApplicable = Algo::Compare(PreviousClipboardData.PropertyNames, PropertyNames)
```

<a id="sym-1081306"></a>

## SDetailSingleItemRow::CanPasteGroup::__anonfdb15de01002

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1159 · function

```
SDetailSingleItemRow::CanPasteGroup::__anonfdb15de01002(const TSharedPtr<FPropertyNode>& InPropertyNode)
```

Лямбда AST · строки 1159–1162

```
1158 Захват лямбды — []
1160 Объявляет — constexpr bool bIncludeEditConditionForConstCheck = false;
1161 Возвращает !InPropertyNode->IsEditConst(bIncludeEditConditionForConstCheck)
```

<a id="sym-1081307"></a>

## SDetailSingleItemRow::CanPasteGroup::__anonfdb15de01102

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1199 · function

```
SDetailSingleItemRow::CanPasteGroup::__anonfdb15de01102(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 1199–1201

```
1198 Захват лямбды — []
1200 Возвращает UE::PropertyEditor::GetPropertyPath(InPropertyHandle)
```

<a id="sym-1081308"></a>

## SDetailSingleItemRow::PopulateContextMenu

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1212 · function

```
void SDetailSingleItemRow::PopulateContextMenu(UToolMenu * ToolMenu)
```

AST · строки 1212–1426

```
1214 Вызывает SDetailTableRowBase::PopulateContextMenu(ToolMenu)
1216 Объявляет — TSharedPtr<IDetailsViewPrivate> OwningDetailsView;
1217 Если (TSharedPtr<FDetailTreeNode> OwnerTreeNodePtr = OwnerTreeNode.Pin())
1219   Записывает в OwningDetailsView значение OwnerTreeNodePtr->GetDetailsViewSharedPtr()
1222 Объявляет — FToolMenuSection& EditSection = ToolMenu->FindOrAddSection(TEXT("Edit"));
1224 Если (CopyAction.IsBound() && PasteAction.IsBound())
1226   Объявляет — constexpr bool bLongDisplayName = false;
1227   Объявляет — const bool bIsGroup = Customization->IsValidCustomization() && Customization->DetailGroup.IsValid();
1231   Объявляет — TAttribute<FText> Label;
1232   Объявляет — TAttribute<FText> ToolTip;
1234   Если (bIsGroup)
1236     Записывает в Label значение NSLOCTEXT("PropertyView", "CopyGroupProperties", "Copy All Properties in Group")
1237     Записывает в ToolTip значение TAttribute<FText>::CreateLambda([this]() { return CanCopyGroup() ? NSLOCTEXT("PropertyView", "CopyGroupProperties_ToolTip", "Copy all properties in this group") : NSLOCTEXT("PropertyView", "CantCopyGroupProperties_ToolTip", "None of the properties in this group can be copied"); })
1244   Иначе
1246     Записывает в Label значение NSLOCTEXT("PropertyView", "CopyProperty", "Copy")
1247     Записывает в ToolTip значение NSLOCTEXT("PropertyView", "CopyProperty_ToolTip", "Copy this property value")
1251   Объявляет — FUIAction WrappedCopyAction(CopyAction);
1252   Записывает в WrappedCopyAction.ExecuteAction значение FExecuteAction::CreateSPLambda(this, [this]() { if (CopyAction.Execute()) { PulseAnimation.Play(SharedThis(this)); } } )
1262   Объявляет — FToolMenuEntry& CopyMenuEntry = EditSection.AddMenuEntry( TEXT("Copy"), Label, ToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), WrappedCopyAction);
1269   Записывает в CopyMenuEntry.InputBindingLabel значение FInputChord(EModifierKey::Shift, EKeys::RightMouseButton).GetInputText(bLongDisplayName)
1275   Если (OwningDetailsView && OwningDetailsView->IsPropertyEditingEnabled() && WidgetRow.EditConditionValue.Get(true /*DefaultValue*/))
1277     Объявляет — TAttribute<FText> Label;
1278     Объявляет — TAttribute<FText> ToolTip;
1280     Если (bIsGroup)
1282       Записывает в Label значение NSLOCTEXT("PropertyView", "PasteGroupProperties", "Paste All Properties in Group")
1283       Записывает в ToolTip значение TAttribute<FText>::CreateLambda([this]() { return CanPasteGroup() ? NSLOCTEXT("PropertyView", "PasteGroupProperties_ToolTip", "Paste the copied property values here") // @note: this is specific to the constraint that the destination group has to match the source group (copied from) exactly : NSLOCTEXT("PropertyView", "CantPasteGroupProperties_ToolTip", "The properties in this group don't match the contents of the clipboard, or the properties aren't editable"); })
1291     Иначе
1293       Записывает в Label значение NSLOCTEXT("PropertyView", "PasteProperty", "Paste")
1294       Записывает в ToolTip значение NSLOCTEXT("PropertyView", "PasteProperty_ToolTip", "Paste the copied value here")
1298     Объявляет — FUIAction WrappedPasteAction(PasteAction);
1299     Записывает в WrappedPasteAction.ExecuteAction значение FExecuteAction::CreateSPLambda(this, [this]() { if (PasteAction.Execute()) { PulseAnimation.Play(SharedThis(this)); } } )
1309     Объявляет — FToolMenuEntry& PasteMenuEntry = EditSection.AddMenuEntry( TEXT("Paste"), Label, ToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), WrappedPasteAction);
1316     Записывает в PasteMenuEntry.InputBindingLabel значение FInputChord(EModifierKey::Shift, EKeys::LeftMouseButton).GetInputText(bLongDisplayName)
1323 Объявляет — FUIAction CopyDisplayNameAction = FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnCopyPropertyDisplayName);
1324 Записывает в CopyDisplayNameAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailSingleItemRow::CanCopyPropertyDisplayName)
1326 Объявляет — static const FTextFormat TooltipFormat = NSLOCTEXT("PropertyView_Single", "CopyPropertyDisplayName_ToolTip", "Copy the display name of this property to the system clipboard:\n{0}");
1328 Вызывает EditSection.AddMenuEntry( TEXT("CopyDisplayName"), NSLOCTEXT("PropertyView", "CopyPropertyDisplayName", "Copy Display Name"), FText::Format(TooltipFormat, GetPropertyDisplayName()), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyDisplayNameAction)
1338 Объявляет — FUIAction CopyInternalNameAction = FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnCopyPropertyInternalName);
1339 Записывает в CopyInternalNameAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &SDetailSingleItemRow::CanCopyPropertyInternalName)
1341 Объявляет — static const FTextFormat TooltipFormat = NSLOCTEXT("PropertyView_Single", "CopyPropertyInternalName_ToolTip", "Copy the internal name of this property to the system clipboard:\n{0}");
1343 Вызывает EditSection.AddMenuEntry( TEXT("CopyInternalName"), NSLOCTEXT("PropertyView", "CopyPropertyInternalName", "Copy Internal Name"), FText::Format(TooltipFormat, FText::FromString(GetPropertyInternalName())), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyInternalNameAction)
1353 Объявляет — FUIAction SelectByPropertyAction = FExecuteAction::CreateSP(this, &SDetailSingleItemRow::SetPropertyColorationTarget, true);
1354 Записывает в SelectByPropertyAction.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateSP(this, &SDetailSingleItemRow::CanSelectByProperty)
1356 Объявляет — static const FTextFormat TooltipFormat = NSLOCTEXT("PropertyView_Single", "SelectActorsByProperty_ToolTip", "Select all actors with the same value for the property named:\n{0}");
1358 Вызывает EditSection.AddMenuEntry( TEXT("SelectByProperty"), NSLOCTEXT("PropertyView", "SelectActorsByProperty", "Select Actors by Property"), FText::Format(TooltipFormat, GetPropertyDisplayName()), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.SelectAll"), SelectByPropertyAction)
1366 Если (FPropertyEditorPermissionList::Get().ShouldShowMenuEntries())
1369   Если (EditSection.Blocks.Num() > 1)
1371     Вызывает EditSection.AddSeparator(NAME_None)
1374   Вызывает EditSection.AddMenuEntry( TEXT("CopyRowName"), NSLOCTEXT("PropertyView", "CopyRowName", "Copy internal row name"), NSLOCTEXT("PropertyView", "CopyRowName_ToolTip", "Copy the row's parent struct and internal name to use in the property editor's allow/deny lists."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDetailSingleItemRow::CopyRowNameText)))
1381   Вызывает EditSection.AddMenuEntry( TEXT("AddAllowList"), NSLOCTEXT("PropertyView", "AddAllowList", "Add to Allowed"), NSLOCTEXT("PropertyView", "AddAllowList_ToolTip", "Add this row to the property editor's allowed properties list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnToggleAllowList), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailSingleItemRow::IsAllowListChecked)), EUserInterfaceActionType::Check, NAME_None)
1393   Вызывает EditSection.AddMenuEntry( TEXT("AddDenyList"), NSLOCTEXT("PropertyView", "AddDenyList", "Add to Denied"), NSLOCTEXT("PropertyView", "AddDenyList_ToolTip", "Add this row to the property editor's denied properties list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailSingleItemRow::OnToggleDenyList), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailSingleItemRow::IsDenyListChecked)), EUserInterfaceActionType::Check, NAME_None)
1406 Если (WidgetRow.CustomMenuItems.Num() > 0)
1409   Если (EditSection.Blocks.Num() > 1)
1411     Вызывает EditSection.AddSeparator(NAME_None)
1414   Перебор — for (const FDetailWidgetRow::FCustomMenuData& CustomMenuData : WidgetRow.CustomMenuItems)
1417     Вызывает EditSection.AddMenuEntry( CustomMenuData.GetEntryName(), CustomMenuData.Name, CustomMenuData.Tooltip, CustomMenuData.SlateIcon, CustomMenuData.Action)
```

<a id="sym-1081309"></a>

## SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01202

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1238 · function

```
SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01202()
```

Лямбда AST · строки 1238–1242

```
1237 Захват лямбды — [this]
1239 Возвращает CanCopyGroup() ? NSLOCTEXT("PropertyView", "CopyGroupProperties_ToolTip", "Copy all properties in this group") : NSLOCTEXT("PropertyView", "CantCopyGroupProperties_ToolTip", "None of the properties in this group can be copied")
```

<a id="sym-1081310"></a>

## SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01302

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1254 · function

```
SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01302()
```

Лямбда AST · строки 1254–1259

```
1253 Захват лямбды — [this]
1255 Если (CopyAction.Execute())
1257   Вызывает PulseAnimation.Play(SharedThis(this))
```

<a id="sym-1081311"></a>

## SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01402

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1284 · function

```
SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01402()
```

Лямбда AST · строки 1284–1289

```
1283 Захват лямбды — [this]
1285 Возвращает CanPasteGroup() ? NSLOCTEXT("PropertyView", "PasteGroupProperties_ToolTip", "Paste the copied property values here") // @note: this is specific to the constraint that the destination group has to match the source group (copied from) exactly : NSLOCTEXT("PropertyView", "CantPasteGroupProperties_ToolTip", "The properties in this group don't match the contents of the clipboard, or the properties aren't editable")
```

<a id="sym-1081312"></a>

## SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01502

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1301 · function

```
SDetailSingleItemRow::PopulateContextMenu::__anonfdb15de01502()
```

Лямбда AST · строки 1301–1306

```
1300 Захват лямбды — [this]
1302 Если (PasteAction.Execute())
1304   Вызывает PulseAnimation.Play(SharedThis(this))
```

<a id="sym-1081313"></a>

## SDetailSingleItemRow::GetPropertyHandles

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1428 · function

```
TArray<TSharedPtr<IPropertyHandle>> SDetailSingleItemRow::GetPropertyHandles(const bool bRecursive) const
```

AST · строки 1428–1437

```
1430 Если (TArray<TSharedPtr<IPropertyHandle>> PropertyHandles = SDetailTableRowBase::GetPropertyHandles(bRecursive); !PropertyHandles.IsEmpty())
1433   Возвращает PropertyHandles
1436 Возвращает WidgetRow.GetPropertyHandles()
```

<a id="sym-1081314"></a>

## SDetailSingleItemRow::GetPrimaryPropertyHandle

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1439 · function

```
TSharedPtr<IPropertyHandle> SDetailSingleItemRow::GetPrimaryPropertyHandle() const
```

AST · строки 1439–1454

```
1441 Объявляет — TSharedPtr<IPropertyHandle> PrimaryPropertyHandle = SDetailTableRowBase::GetPrimaryPropertyHandle();
1442 Если (PrimaryPropertyHandle.IsValid())
1444   Возвращает PrimaryPropertyHandle
1447 Если (const TArray<TSharedPtr<IPropertyHandle>>& WidgetPropertyHandles = WidgetRow.GetPropertyHandles(); !WidgetPropertyHandles.IsEmpty())
1450   Возвращает WidgetPropertyHandles[0]
1453 Возвращает nullptr
```

<a id="sym-1081315"></a>

## SDetailSingleItemRow::CanFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1456 · function

```
bool SDetailSingleItemRow::CanFavoriteRow(bool bInAddToFavorite)
```

AST · строки 1456–1476

```
1458 Если (bInAddToFavorite == IsFavorite())
1460   Возвращает false
1463 Если (Customization->HasPropertyNode())
1465   Возвращает true
1468 Если (Customization->HasCustomBuilder())
1470   Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = Customization->CustomBuilderRow->GetPropertyHandle();
1471   Объявляет — const FString& OriginalPath = Customization->CustomBuilderRow->GetOriginalPath();
1472   Возвращает PropertyHandle.IsValid() || !OriginalPath.IsEmpty()
1475 Возвращает false
```

<a id="sym-1081316"></a>

## SDetailSingleItemRow::OnFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1478 · function

```
void SDetailSingleItemRow::OnFavoriteRow(bool bInAddToFavorite)
```

AST · строки 1478–1529

```
1480 Объявляет — const TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin();
1481 Если (!OwnerTreeNodePinned.IsValid())
1483   Завершает вызов без значения
1486 Объявляет — const TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePinned->GetDetailsViewSharedPtr();
1487 Если (!DetailsView)
1489   Завершает вызов без значения
1492 Если (Customization->HasPropertyNode())
1494   Объявляет — const TSharedPtr<FPropertyNode> PropertyNode = Customization->GetPropertyNode();
1495   Вызывает PropertyNode->SetFavorite(bInAddToFavorite)
1497 Иначе
1497   Если (Customization->HasCustomBuilder())
1499     Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = Customization->CustomBuilderRow->GetPropertyHandle();
1500     Объявляет — const FString& OriginalPath = Customization->CustomBuilderRow->GetOriginalPath();
1502     Если (PropertyHandle.IsValid())
1504       Вызывает StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode()->SetFavorite(bInAddToFavorite)
1506     Иначе
1506       Если (!OriginalPath.IsEmpty())
1508         Вызывает DetailsView->SetCustomBuilderFavorite(OriginalPath, bInAddToFavorite)
1513 Объявляет — int32 ExpandSize = 0;
1514 Если (OwnerTreeNodePinned->ShouldBeExpanded())
1516   Вызывает SDetailSingleItemRow_Helper::RecursivelyGetItemShow(OwnerTreeNodePinned.ToSharedRef(), ExpandSize)
1518 Иначе
1521   Записывает в ExpandSize значение 1
1525 Вызывает DetailsView->MoveScrollOffset(bInAddToFavorite ? ExpandSize : -ExpandSize)
1528 Вызывает ForceRefresh()
```

<a id="sym-1081317"></a>

## SDetailSingleItemRow::OnCopyProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1531 · function

```
void SDetailSingleItemRow::OnCopyProperty()
```

AST · строки 1531–1549

```
1533 Если (OwnerTreeNode.IsValid())
1535   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1536   Если (PropertyNode.IsValid())
1538     Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
1539     Объявляет — TSharedPtr<IPropertyHandle> Handle = PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), DetailsView->GetNotifyHook(), DetailsView->GetPropertyUtilities());
1541     Объявляет — FString Value;
1542     Если (Handle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
1544       Вызывает FPropertyEditorClipboard::ClipboardCopy(*Value)
1545       Вызывает PulseAnimation.Play(SharedThis(this))
```

<a id="sym-1081318"></a>

## SDetailSingleItemRow::GetPropertyDisplayName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1551 · function

```
FText SDetailSingleItemRow::GetPropertyDisplayName() const
```

AST · строки 1551–1570

```
1553 Если (!OwnerTreeNode.IsValid())
1555   Возвращает { }
1558 Объявляет — const TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1559 Если (!PropertyNode.IsValid())
1561   Возвращает { }
1564 Если (PropertyEditorHelpers::IsChildOfOption(*PropertyNode))
1566   Возвращает PropertyNode->GetParentNode()->GetDisplayName()
1569 Возвращает PropertyNode->GetDisplayName()
```

<a id="sym-1081319"></a>

## SDetailSingleItemRow::OnCopyPropertyDisplayName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1572 · function

```
void SDetailSingleItemRow::OnCopyPropertyDisplayName()
```

AST · строки 1572–1575

```
1574 Вызывает FPropertyEditorClipboard::ClipboardCopy(*GetPropertyDisplayName().ToString())
```

<a id="sym-1081320"></a>

## SDetailSingleItemRow::CanCopyPropertyDisplayName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1577 · function

```
bool SDetailSingleItemRow::CanCopyPropertyDisplayName()
```

AST · строки 1577–1580

```
1579 Возвращает !GetPropertyDisplayName().IsEmpty()
```

<a id="sym-1081321"></a>

## SDetailSingleItemRow::GetPropertyInternalName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1582 · function

```
FString SDetailSingleItemRow::GetPropertyInternalName() const
```

AST · строки 1582–1608

```
1584 Если (!OwnerTreeNode.IsValid())
1586   Возвращает { }
1589 Объявляет — const TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1590 Если (!PropertyNode.IsValid())
1592   Возвращает { }
1595 Объявляет — const FProperty* Property = PropertyEditorHelpers::IsChildOfOption(*PropertyNode) ? PropertyEditorHelpers::GetOptionParent(*PropertyNode) : PropertyNode->GetProperty();
1596 Если (!Property)
1598   Возвращает { }
1601 Объявляет — const UStruct* OwnerStruct = Property->GetOwnerStruct();
1602 Если (!OwnerStruct)
1604   Возвращает { }
1607 Возвращает OwnerStruct->GetAuthoredNameForField(Property)
```

<a id="sym-1081322"></a>

## SDetailSingleItemRow::OnCopyPropertyInternalName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1610 · function

```
void SDetailSingleItemRow::OnCopyPropertyInternalName()
```

AST · строки 1610–1617

```
1612 Объявляет — const FString InternalName = GetPropertyInternalName();
1613 Если (!InternalName.IsEmpty())
1615   Вызывает FPropertyEditorClipboard::ClipboardCopy(*InternalName)
```

<a id="sym-1081323"></a>

## SDetailSingleItemRow::CanCopyPropertyInternalName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1619 · function

```
bool SDetailSingleItemRow::CanCopyPropertyInternalName()
```

AST · строки 1619–1622

```
1621 Возвращает !GetPropertyInternalName().IsEmpty()
```

<a id="sym-1081324"></a>

## SDetailSingleItemRow::CanSelectByProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1624 · function

```
bool SDetailSingleItemRow::CanSelectByProperty()
```

AST · строки 1624–1627

```
1626 Возвращает GEditor && GEditor->IsPropertyColorationModeActive()
```

<a id="sym-1081325"></a>

## SDetailSingleItemRow::CanPasteProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1629 · function

```
bool SDetailSingleItemRow::CanPasteProperty() const
```

AST · строки 1629–1645

```
1631 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1632 Вызывает check(PropertyNode.IsValid())
1635 Объявляет — constexpr bool bIncludeEditConditionForConstCheck = false;
1636 Если (PropertyNode->IsEditConst(bIncludeEditConditionForConstCheck))
1638   Возвращает false
1641 Объявляет — FString ClipboardContent;
1642 Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardContent)
1644 Возвращает CanPasteFromText(TEXT(""), ClipboardContent)
```

<a id="sym-1081326"></a>

## SDetailSingleItemRow::GetNameWidget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1647 · function

```
TSharedRef<SWidget> SDetailSingleItemRow::GetNameWidget(TSharedRef<SWidget> NameWidget,const TSharedPtr<FPropertyNode> & Node) const
```

AST · строки 1647–1669

```
1649 Если (Node.IsValid() && OwnerTreeNode.IsValid() )
1651   Объявляет — const TSharedPtr<FDetailTreeNode> DetailTreeNodeSP = OwnerTreeNode.Pin();
1653   Если (DetailTreeNodeSP.IsValid())
1655     Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailTreeNodeSP->GetDetailsViewSharedPtr())
1657       Объявляет — const TSharedPtr<FDetailsNameWidgetOverrideCustomization> DetailsNameWidgetOverrideCustomization = DetailsView->GetDetailsNameWidgetOverrideCustomization();
1660       Если (DetailsNameWidgetOverrideCustomization.IsValid())
1662         Объявляет — const TSharedRef< FPropertyPath > Path = FPropertyNode::CreatePropertyPath(Node.ToSharedRef());
1663         Возвращает DetailsNameWidgetOverrideCustomization->CustomizeName(NameWidget, Path.Get())
1668 Возвращает NameWidget
```

<a id="sym-1081327"></a>

## SDetailSingleItemRow::CanPasteFromText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1671 · function

```
bool SDetailSingleItemRow::CanPasteFromText(const FString & InTag,const FString & InText,const bool bIncludeEditCondition) const
```

AST · строки 1671–1728

```
1673 Если (InText.IsEmpty())
1675   Возвращает false
1678 Объявляет — const TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1681 Если (!PropertyNode.IsValid())
1683   Возвращает false
1686 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
1689 Если (!PropertyHandle.IsValid())
1691   Возвращает false
1694 Если (const bool bIsTagged = !InTag.IsEmpty(); bIsTagged)
1697   Объявляет — const FString PropertyPath = UE::PropertyEditor::Private::GetPropertyPath( [&]() { return GetPropertyHandle(); }, [&]() { return PropertyNode; });
1702   Если (!InTag.Equals(PropertyPath))
1704     Возвращает false
1711 Объявляет — TSharedPtr<FDetailPropertyRow> PropertyRow = Customization->PropertyRow;
1713 Если (!PropertyRow.IsValid() && Customization->DetailGroup.IsValid())
1715   Записывает в PropertyRow значение Customization->DetailGroup->GetHeaderPropertyRow()
1718 Если (PropertyRow.IsValid())
1720   Если (const FPropertyEditor* PropertyEditor = PropertyRow->GetPropertyEditor().Get())
1722     Возвращает !PropertyEditor->IsEditConst(bIncludeEditCondition)
1727 Возвращает true
```

<a id="sym-1081328"></a>

## SDetailSingleItemRow::CanPasteFromText::__anonfdb15de01602

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1698 · function

```
SDetailSingleItemRow::CanPasteFromText::__anonfdb15de01602()
```

Лямбда AST · строки 1698–1698

```
1698 Захват лямбды — [&]
1698 Возвращает GetPropertyHandle()
```

<a id="sym-1081329"></a>

## SDetailSingleItemRow::CanPasteFromText::__anonfdb15de01702

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1699 · function

```
SDetailSingleItemRow::CanPasteFromText::__anonfdb15de01702()
```

Лямбда AST · строки 1699–1699

```
1699 Захват лямбды — [&]
1699 Возвращает PropertyNode
```

<a id="sym-1081330"></a>

## SDetailSingleItemRow::OnPasteProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1730 · function

```
void SDetailSingleItemRow::OnPasteProperty()
```

AST · строки 1730–1757

```
1732 Объявляет — FString ClipboardContent;
1734 Объявляет — const TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1735 Объявляет — const FString PropertyPath = UE::PropertyEditor::Private::GetPropertyPath( [&]() { return GetPropertyHandle(); }, [&]() { return PropertyNode; });
1739 Если (PropertyPath.IsEmpty())
1741   Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardContent)
1743 Иначе
1745   Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardContent, FName(PropertyPath))
1748 Если (PasteFromText(TEXT(""), ClipboardContent))
1751   Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
1752   Вызывает DetailsView->MarkNodeAnimating(PropertyNode, UE::PropertyEditor::Private::PulseAnimationLength)
1755   Вызывает ForceRefresh()
```

<a id="sym-1081331"></a>

## SDetailSingleItemRow::OnPasteProperty::__anonfdb15de01802

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1736 · function

```
SDetailSingleItemRow::OnPasteProperty::__anonfdb15de01802()
```

Лямбда AST · строки 1736–1736

```
1736 Захват лямбды — [&]
1736 Возвращает GetPropertyHandle()
```

<a id="sym-1081332"></a>

## SDetailSingleItemRow::OnPasteProperty::__anonfdb15de01902

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1737 · function

```
SDetailSingleItemRow::OnPasteProperty::__anonfdb15de01902()
```

Лямбда AST · строки 1737–1737

```
1737 Захват лямбды — [&]
1737 Возвращает PropertyNode
```

<a id="sym-1081333"></a>

## SDetailSingleItemRow::OnPasteFromText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1759 · function

```
void SDetailSingleItemRow::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,const bool bIncludeEditCondition)
```

AST · строки 1759–1771

```
1761 Если (PasteFromText(InTag, InText, bIncludeEditCondition))
1763   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
1764   Если (PropertyNode.IsValid())
1767     Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNode.Pin()->GetDetailsViewSharedPtr();
1768     Вызывает DetailsView->MarkNodeAnimating(PropertyNode, UE::PropertyEditor::Private::PulseAnimationLength, InOperationId)
```

<a id="sym-1081334"></a>

## SDetailSingleItemRow::PasteFromText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1773 · function

```
bool SDetailSingleItemRow::PasteFromText(const FString & InTag,const FString & InText,const bool bIncludeEditCondition)
```

AST · строки 1773–1824

```
1775 Если (!CanPasteFromText(InTag, InText, bIncludeEditCondition))
1777   Возвращает false
1783 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "PasteProperty", "Paste Property"));
1785 Объявляет — EPropertyValueSetFlags::Type PropertyValueSetFlags = EPropertyValueSetFlags::InstanceObjects;
1787 Объявляет — const bool bIsTagged = !InTag.IsEmpty();
1791 Если (bIsTagged)
1793   Обновляет PropertyValueSetFlags операцией |= с EPropertyValueSetFlags::NotTransactable
1796 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
1797 Если (!PropertyHandle.IsValid())
1799   Возвращает false
1802 Если (PropertyHandle->SetValueFromFormattedString(InText, PropertyValueSetFlags) != FPropertyAccess::Success)
1804   Возвращает false
1807 Если (bIsTagged)
1809   Объявляет — TArray<UObject*> OuterObjects;
1810   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
1811   Перебор — for (UObject* Object : OuterObjects)
1813     Если (!Object->HasAnyFlags(RF_Transactional))
1815       Вызывает Object->SetFlags(RF_Transactional)
1818     Вызывает SaveToTransactionBuffer(Object, false)
1819     Вызывает SnapshotTransactionBuffer(Object)
1823 Возвращает true
```

<a id="sym-1081335"></a>

## GetExactStructForProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1828 · function

```
const UStruct * GetExactStructForProperty(const UStruct * MostDerivedStruct,const FName PropertyName)
```

AST · строки 1828–1835

```
1830 Если (FProperty* Property = MostDerivedStruct->FindPropertyByName(PropertyName))
1832   Возвращает Property->GetOwnerStruct()
1834 Возвращает MostDerivedStruct
```

<a id="sym-1081336"></a>

## SDetailSingleItemRow::GetRowNameText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1837 · function

```
FString SDetailSingleItemRow::GetRowNameText() const
```

AST · строки 1837–1849

```
1839 Если (const TSharedPtr<FDetailTreeNode> Owner = OwnerTreeNode.Pin())
1841   Объявляет — const UStruct* BaseStructure = Owner->GetParentBaseStructure();
1842   Если (BaseStructure)
1844     Объявляет — const UStruct* ExactStruct = GetExactStructForProperty(Owner->GetParentBaseStructure(), Owner->GetNodeName());
1845     Возвращает FString::Printf(TEXT("(%s, %s)"), *FSoftObjectPtr(ExactStruct).ToString(), *Owner->GetNodeName().ToString())
1848 Возвращает FString()
```

<a id="sym-1081337"></a>

## SDetailSingleItemRow::CopyRowNameText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1851 · function

```
void SDetailSingleItemRow::CopyRowNameText() const
```

AST · строки 1851–1858

```
1853 Объявляет — const FString RowNameText = GetRowNameText();
1854 Если (!RowNameText.IsEmpty())
1856   Вызывает FPropertyEditorClipboard::ClipboardCopy(*RowNameText)
```

<a id="sym-1081338"></a>

## SDetailSingleItemRow::OnToggleAllowList

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1860 · function

```
void SDetailSingleItemRow::OnToggleAllowList() const
```

AST · строки 1860–1878

```
1862 Объявляет — const TSharedPtr<FDetailTreeNode> Owner = OwnerTreeNode.Pin();
1863 Если (Owner)
1865   Объявляет — const FName OwnerName = "DetailRowContextMenu";
1866   Объявляет — const UStruct* ExactStruct = GetExactStructForProperty(Owner->GetParentBaseStructure(), Owner->GetNodeName());
1867   Если (IsAllowListChecked())
1869     Вызывает FPropertyEditorPermissionList::Get().RemoveFromAllowList(ExactStruct, Owner->GetNodeName(), OwnerName)
1870     Вызывает UE_LOGF(LogPropertyEditorPermissionList, Log, "Removing %ls from AllowList", *GetRowNameText())
1872   Иначе
1874     Вызывает FPropertyEditorPermissionList::Get().AddToAllowList(ExactStruct, Owner->GetNodeName(), OwnerName)
1875     Вызывает UE_LOGF(LogPropertyEditorPermissionList, Log, "Adding %ls to AllowList", *GetRowNameText())
```

<a id="sym-1081339"></a>

## SDetailSingleItemRow::IsAllowListChecked

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1880 · function

```
bool SDetailSingleItemRow::IsAllowListChecked() const
```

AST · строки 1880–1888

```
1882 Если (const TSharedPtr<FDetailTreeNode> Owner = OwnerTreeNode.Pin())
1884   Объявляет — const UStruct* ExactStruct = GetExactStructForProperty(Owner->GetParentBaseStructure(), Owner->GetNodeName());
1885   Возвращает FPropertyEditorPermissionList::Get().IsSpecificPropertyAllowListed(ExactStruct, Owner->GetNodeName())
1887 Возвращает false
```

<a id="sym-1081340"></a>

## SDetailSingleItemRow::OnToggleDenyList

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1890 · function

```
void SDetailSingleItemRow::OnToggleDenyList() const
```

AST · строки 1890–1908

```
1892 Объявляет — const TSharedPtr<FDetailTreeNode> Owner = OwnerTreeNode.Pin();
1893 Если (Owner)
1895   Объявляет — const FName OwnerName = "DetailRowContextMenu";
1896   Объявляет — const UStruct* ExactStruct = GetExactStructForProperty(Owner->GetParentBaseStructure(), Owner->GetNodeName());
1897   Если (IsDenyListChecked())
1899     Вызывает FPropertyEditorPermissionList::Get().RemoveFromDenyList(ExactStruct, Owner->GetNodeName(), OwnerName)
1900     Вызывает UE_LOGF(LogPropertyEditorPermissionList, Log, "Removing %ls from DenyList", *GetRowNameText())
1902   Иначе
1904     Вызывает FPropertyEditorPermissionList::Get().AddToDenyList(ExactStruct, Owner->GetNodeName(), OwnerName)
1905     Вызывает UE_LOGF(LogPropertyEditorPermissionList, Log, "Adding %ls to DenyList", *GetRowNameText())
```

<a id="sym-1081341"></a>

## SDetailSingleItemRow::IsDenyListChecked

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1910 · function

```
bool SDetailSingleItemRow::IsDenyListChecked() const
```

AST · строки 1910–1917

```
1912 Если (const TSharedPtr<FDetailTreeNode> Owner = OwnerTreeNode.Pin())
1914   Возвращает FPropertyEditorPermissionList::Get().IsSpecificPropertyDenyListed(Owner->GetParentBaseStructure(), Owner->GetNodeName())
1916 Возвращает false
```

<a id="sym-1081342"></a>

## SDetailSingleItemRow::PopulateExtensionWidget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1919 · function

```
void SDetailSingleItemRow::PopulateExtensionWidget()
```

AST · строки 1919–1937

```
1921 Объявляет — TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin();
1922 Если (OwnerTreeNodePinned.IsValid())
1924   Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = OwnerTreeNodePinned->GetDetailsViewSharedPtr();
1925   Объявляет — TSharedPtr<IDetailPropertyExtensionHandler> ExtensionHandler = DetailsView->GetExtensionHandler();
1926   Если (Customization->HasPropertyNode() && ExtensionHandler.IsValid())
1928     Объявляет — TSharedPtr<IPropertyHandle> Handle = PropertyEditorHelpers::GetPropertyHandle(Customization->GetPropertyNode().ToSharedRef(), nullptr, nullptr);
1929     Объявляет — const UClass* ObjectClass = Handle->GetOuterBaseClass();
1930     Если (Handle->IsValidHandle() && ExtensionHandler->IsPropertyExtendable(ObjectClass, *Handle))
1932       Объявляет — IDetailLayoutBuilder& DetailLayout = OwnerTreeNodePinned->GetParentCategory()->GetParentLayout();
1933       Вызывает ExtensionHandler->ExtendWidgetRow(WidgetRow, DetailLayout, ObjectClass, Handle)
```

<a id="sym-1081343"></a>

## SDetailSingleItemRow::IsFavorite

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1939 · function

```
bool SDetailSingleItemRow::IsFavorite() const
```

AST · строки 1939–1972

```
1941 Если (Customization->HasPropertyNode())
1943   Возвращает Customization->GetPropertyNode()->IsFavorite()
1946 Если (Customization->HasCustomBuilder())
1948   Объявляет — TSharedPtr<FDetailTreeNode> OwnerTreeNodePinned = OwnerTreeNode.Pin();
1949   Если (OwnerTreeNodePinned.IsValid())
1951     Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategory = OwnerTreeNodePinned->GetParentCategory();
1952     Если (ParentCategory.IsValid() && ParentCategory->IsFavoriteCategory())
1954       Возвращает true
1957     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Customization->CustomBuilderRow->GetPropertyHandle();
1958     Если (PropertyHandle.IsValid())
1960       Возвращает PropertyHandle->IsFavorite()
1963     Объявляет — const FString& OriginalPath = Customization->CustomBuilderRow->GetOriginalPath();
1964     Если (!OriginalPath.IsEmpty())
1966       Возвращает OwnerTreeNodePinned->GetDetailsViewSharedPtr()->IsCustomBuilderFavorite(OriginalPath)
1971 Возвращает false
```

<a id="sym-1081344"></a>

## SDetailSingleItemRow::CreateGlobalExtensionWidgets

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1974 · function

```
void SDetailSingleItemRow::CreateGlobalExtensionWidgets(TArray<FPropertyRowExtensionButton> & OutExtensions) const
```

AST · строки 1974–1993

```
1977 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1979 Объявляет — FOnGenerateGlobalRowExtensionArgs Args;
1980 Записывает в Args.OwnerTreeNode значение OwnerTreeNode
1982 Если (Customization->HasPropertyNode())
1984   Записывает в Args.PropertyHandle значение PropertyEditorHelpers::GetPropertyHandle(Customization->GetPropertyNode().ToSharedRef(), nullptr, nullptr)
1986 Иначе
1986   Если (const TSharedPtr<IPropertyHandle> PrimaryPropertyHandle = GetPrimaryPropertyHandle(); PrimaryPropertyHandle.IsValid() && PrimaryPropertyHandle->IsValidHandle())
1989     Записывает в Args.PropertyHandle значение PrimaryPropertyHandle
1992 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(Args, OutExtensions)
```

<a id="sym-1081345"></a>

## SDetailSingleItemRow::IsHighlighted

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 1995 · function

```
bool SDetailSingleItemRow::IsHighlighted() const
```

AST · строки 1995–1999

```
1997 Объявляет — TSharedPtr<FDetailTreeNode> OwnerTreeNodePtr = OwnerTreeNode.Pin();
1998 Возвращает OwnerTreeNodePtr.IsValid() ? OwnerTreeNodePtr->IsHighlighted() : false
```

<a id="sym-1081346"></a>

## SDetailSingleItemRow::CreateDragDropOperation

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2001 · function

```
TSharedPtr<FDragDropOperation> SDetailSingleItemRow::CreateDragDropOperation()
```

AST · строки 2001–2016

```
2003 Если (WidgetRow.CustomDragDropHandler)
2005   Объявляет — TSharedPtr<FDragDropOperation> DragOp = WidgetRow.CustomDragDropHandler->CreateDragDropOperation();
2006   Записывает в DragOperation значение DragOp
2007   Возвращает DragOp
2009 Иначе
2011   Объявляет — TSharedPtr<FArrayRowDragDropOp> ArrayDragOp = MakeShareable(new FArrayRowDragDropOp(SharedThis(this)));
2012   Вызывает ArrayDragOp->Init()
2013   Записывает в DragOperation значение ArrayDragOp
2014   Возвращает ArrayDragOp
```

<a id="sym-1081347"></a>

## SDetailSingleItemRow::Tick

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2018 · function

```
void SDetailSingleItemRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление UpdateResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2018–2021

```
2020 Вызывает UpdateResetToDefault()
```

<a id="sym-1081348"></a>

## SArrayRowHandle::Construct

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2023 · function

```
void SArrayRowHandle::Construct(const FArguments & InArgs)
```

AST · строки 2023–2031

```
2025 Записывает в ParentRow значение InArgs._ParentRow
2027 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1081349"></a>

## SArrayRowHandle::OnDragDetected

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2033 · function

```
FReply SArrayRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2033–2045

```
2035 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
2037   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = ParentRow.Pin()->CreateDragDropOperation();
2038   Если (DragDropOp.IsValid())
2040     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
2044 Возвращает FReply::Unhandled()
```

<a id="sym-1081350"></a>

## FArrayRowDragDropOp::FArrayRowDragDropOp

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2047 · function

```
FArrayRowDragDropOp::FArrayRowDragDropOp(TSharedPtr<SDetailSingleItemRow> InRow)
```

AST · строки 2047–2052

```
2049 Вызывает check(InRow.IsValid())
2050 Записывает в Row значение InRow
2051 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-1081351"></a>

## FArrayRowDragDropOp::Init

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2054 · function

```
void FArrayRowDragDropOp::Init()
```

AST · строки 2054–2059

```
2056 Вызывает SetValidTarget(false)
2057 Вызывает SetupDefaults()
2058 Вызывает Construct()
```

<a id="sym-1081352"></a>

## FArrayRowDragDropOp::SetValidTarget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.cpp, строка 2061 · function

```
void FArrayRowDragDropOp::SetValidTarget(bool IsValidTarget)
```

AST · строки 2061–2073

```
2063 Если (IsValidTarget)
2065   Записывает в CurrentHoverText значение NSLOCTEXT("ArrayDragDrop", "PlaceRowHere", "Place Row Here")
2066   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.OK")
2068 Иначе
2070   Записывает в CurrentHoverText значение NSLOCTEXT("ArrayDragDrop", "CannotPlaceRowHere", "Cannot Place Row Here")
2071   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-1081353"></a>

## SArrayRowHandle::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 27 · function

```
SArrayRowHandle::SLATE_BEGIN_ARGS(SArrayRowHandle)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-1081354"></a>

## SArrayRowHandle::SLATE_DEFAULT_SLOT

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 29 · prototype

```
SArrayRowHandle::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1081355"></a>

## SArrayRowHandle::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 35 · function

```
FReply SArrayRowHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 35–38

```
37 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1081356"></a>

## SArrayRowHandle::OnDragDetected

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 40 · prototype

```
FReply SArrayRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081349)

<a id="sym-1081357"></a>

## SDetailSingleItemRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 52 · function

```
SDetailSingleItemRow::SLATE_BEGIN_ARGS(SDetailSingleItemRow)
```

AST · строки 52–53

```
53 Инициализирует — : _ColumnSizeData()
53 Пустое тело функции.
```

<a id="sym-1081358"></a>

## SDetailSingleItemRow::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 54 · prototype

```
SDetailSingleItemRow::SLATE_ARGUMENT(FDetailColumnSizeData,ColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1081359"></a>

## SDetailSingleItemRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 64 · prototype

```
FReply SDetailSingleItemRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081296)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1081360"></a>

## SDetailSingleItemRow::Tick

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 65 · prototype

```
void SDetailSingleItemRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081347)

<a id="sym-1081361"></a>

## SDetailSingleItemRow::CreateDragDropOperation

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 68 · prototype

```
TSharedPtr<FDragDropOperation> SDetailSingleItemRow::CreateDragDropOperation()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081346)

<a id="sym-1081362"></a>

## SDetailSingleItemRow::PopulateContextMenu

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 72 · prototype

```
void SDetailSingleItemRow::PopulateContextMenu(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081308)

Комментарий исходника

```
~ Begin SDetailTableRowBase
```

<a id="sym-1081363"></a>

## SDetailSingleItemRow::GetPropertyHandles

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 73 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> SDetailSingleItemRow::GetPropertyHandles(const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081313)

<a id="sym-1081364"></a>

## SDetailSingleItemRow::GetPrimaryPropertyHandle

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 74 · prototype

```
TSharedPtr<IPropertyHandle> SDetailSingleItemRow::GetPrimaryPropertyHandle() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081314)

<a id="sym-1081365"></a>

## SDetailSingleItemRow::CanFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 75 · prototype

```
bool SDetailSingleItemRow::CanFavoriteRow(bool bInAddToFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081315)

<a id="sym-1081366"></a>

## SDetailSingleItemRow::OnFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 76 · prototype

```
void SDetailSingleItemRow::OnFavoriteRow(bool bInAddToFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081316)

<a id="sym-1081367"></a>

## SDetailSingleItemRow::OnCopyProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 80 · prototype

```
void SDetailSingleItemRow::OnCopyProperty()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081317)

<a id="sym-1081368"></a>

## SDetailSingleItemRow::OnCopyPropertyDisplayName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 81 · prototype

```
void SDetailSingleItemRow::OnCopyPropertyDisplayName()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081319)

<a id="sym-1081369"></a>

## SDetailSingleItemRow::CanCopyPropertyDisplayName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 82 · prototype

```
bool SDetailSingleItemRow::CanCopyPropertyDisplayName()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081320)

<a id="sym-1081370"></a>

## SDetailSingleItemRow::OnCopyPropertyInternalName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 83 · prototype

```
void SDetailSingleItemRow::OnCopyPropertyInternalName()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081322)

<a id="sym-1081371"></a>

## SDetailSingleItemRow::CanCopyPropertyInternalName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 84 · prototype

```
bool SDetailSingleItemRow::CanCopyPropertyInternalName()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081323)

<a id="sym-1081372"></a>

## SDetailSingleItemRow::CanSelectByProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 85 · prototype

```
bool SDetailSingleItemRow::CanSelectByProperty()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081324)

<a id="sym-1081373"></a>

## SDetailSingleItemRow::OnPasteProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 86 · prototype

```
void SDetailSingleItemRow::OnPasteProperty()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081330)

<a id="sym-1081374"></a>

## SDetailSingleItemRow::CanPasteProperty

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 87 · prototype

```
bool SDetailSingleItemRow::CanPasteProperty() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081325)

<a id="sym-1081375"></a>

## SDetailSingleItemRow::OnCopyGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 89 · prototype

```
void SDetailSingleItemRow::OnCopyGroup()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081301)

<a id="sym-1081376"></a>

## SDetailSingleItemRow::CanCopyGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 90 · prototype

```
bool SDetailSingleItemRow::CanCopyGroup() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081303)

<a id="sym-1081377"></a>

## SDetailSingleItemRow::OnPasteGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 91 · prototype

```
void SDetailSingleItemRow::OnPasteGroup()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081304)

<a id="sym-1081378"></a>

## SDetailSingleItemRow::CanPasteGroup

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 92 · prototype

```
bool SDetailSingleItemRow::CanPasteGroup()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081305)

<a id="sym-1081379"></a>

## SDetailSingleItemRow::GetPropertyInternalName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 94 · prototype

```
FString SDetailSingleItemRow::GetPropertyInternalName() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081321)

<a id="sym-1081380"></a>

## SDetailSingleItemRow::GetPropertyDisplayName

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 95 · prototype

```
FText SDetailSingleItemRow::GetPropertyDisplayName() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081318)

<a id="sym-1081381"></a>

## SDetailSingleItemRow::GetNameWidget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 104 · prototype

```
TSharedRef<SWidget> SDetailSingleItemRow::GetNameWidget(TSharedRef<SWidget> NameWidget,const TSharedPtr<FPropertyNode> & Node) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081326)

Комментарий исходника

```
Returns the TSharedRef<SWidget> for the Name column widget

@param NameWidget 
@param Node 
@return
```

<a id="sym-1081382"></a>

## SDetailSingleItemRow::CanPasteFromText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 109 · prototype

```
bool SDetailSingleItemRow::CanPasteFromText(const FString & InTag,const FString & InText,const bool bIncludeEditCondition=true) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081327)

Комментарий исходника

```
@return True if the (optionally tagged) input contents can be pasted
```

<a id="sym-1081383"></a>

## SDetailSingleItemRow::OnPasteFromText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 114 · prototype

```
void SDetailSingleItemRow::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,const bool bIncludeEditCondition)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081333)

Комментарий исходника

```
Delegate handling pasting an optionally tagged text snippet
```

<a id="sym-1081384"></a>

## SDetailSingleItemRow::PasteFromText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 119 · prototype

```
bool SDetailSingleItemRow::PasteFromText(const FString & InTag,const FString & InText,const bool bIncludeEditCondition=true)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081334)

Комментарий исходника

```
Handle pasting an optionally tagged text snippet
```

<a id="sym-1081385"></a>

## SDetailSingleItemRow::GetOuterBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 121 · prototype

```
FSlateColor SDetailSingleItemRow::GetOuterBackgroundColor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081299)

<a id="sym-1081386"></a>

## SDetailSingleItemRow::GetInnerBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 122 · prototype

```
FSlateColor SDetailSingleItemRow::GetInnerBackgroundColor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081300)

<a id="sym-1081387"></a>

## SDetailSingleItemRow::CreateGlobalExtensionWidgets

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 124 · prototype

```
void SDetailSingleItemRow::CreateGlobalExtensionWidgets(TArray<FPropertyRowExtensionButton> & ExtensionButtons) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081344)

<a id="sym-1081388"></a>

## SDetailSingleItemRow::PopulateExtensionWidget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 125 · prototype

```
void SDetailSingleItemRow::PopulateExtensionWidget()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081342)

<a id="sym-1081389"></a>

## SDetailSingleItemRow::UpdateResetToDefault

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 127 · prototype

```
void SDetailSingleItemRow::UpdateResetToDefault()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081279)

<a id="sym-1081390"></a>

## SDetailSingleItemRow::OnResetToDefaultClicked

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 128 · prototype

```
void SDetailSingleItemRow::OnResetToDefaultClicked() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081298)

<a id="sym-1081391"></a>

## SDetailSingleItemRow::IsResetToDefaultVisible

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 129 · prototype

```
bool SDetailSingleItemRow::IsResetToDefaultVisible() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081297)

<a id="sym-1081392"></a>

## SDetailSingleItemRow::IsHighlighted

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 131 · prototype

```
bool SDetailSingleItemRow::IsHighlighted() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081345)

<a id="sym-1081393"></a>

## SDetailSingleItemRow::IsFavorite

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 132 · prototype

```
bool SDetailSingleItemRow::IsFavorite() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081343)

<a id="sym-1081394"></a>

## SDetailSingleItemRow::GetRowNameText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 135 · prototype

```
FString SDetailSingleItemRow::GetRowNameText() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081336)

Комментарий исходника

```
UIActions to help populate the PropertyEditorPermissionList, which must first be turned on through FPropertyEditorPermissionList::Get().SetShouldShowMenuEntries
```

<a id="sym-1081395"></a>

## SDetailSingleItemRow::CopyRowNameText

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 136 · prototype

```
void SDetailSingleItemRow::CopyRowNameText() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081337)

<a id="sym-1081396"></a>

## SDetailSingleItemRow::OnToggleAllowList

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 137 · prototype

```
void SDetailSingleItemRow::OnToggleAllowList() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081338)

<a id="sym-1081397"></a>

## SDetailSingleItemRow::IsAllowListChecked

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 138 · prototype

```
bool SDetailSingleItemRow::IsAllowListChecked() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081339)

<a id="sym-1081398"></a>

## SDetailSingleItemRow::OnToggleDenyList

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 139 · prototype

```
void SDetailSingleItemRow::OnToggleDenyList() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081340)

<a id="sym-1081399"></a>

## SDetailSingleItemRow::IsDenyListChecked

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 140 · prototype

```
bool SDetailSingleItemRow::IsDenyListChecked() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081341)

<a id="sym-1081400"></a>

## SDetailSingleItemRow::OnArrayOrCustomDragLeave

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 142 · prototype

```
void SDetailSingleItemRow::OnArrayOrCustomDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081269)

<a id="sym-1081401"></a>

## SDetailSingleItemRow::OnArrayAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 143 · prototype

```
FReply SDetailSingleItemRow::OnArrayAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> TargetItem)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081272)

<a id="sym-1081402"></a>

## SDetailSingleItemRow::OnArrayHeaderAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 144 · prototype

```
FReply SDetailSingleItemRow::OnArrayHeaderAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> TargetItem)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081274)

<a id="sym-1081403"></a>

## SDetailSingleItemRow::OnArrayCanAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 146 · prototype

```
TOptional<EItemDropZone> SDetailSingleItemRow::OnArrayCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> Type)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081273)

<a id="sym-1081404"></a>

## SDetailSingleItemRow::OnCustomAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 148 · prototype

```
FReply SDetailSingleItemRow::OnCustomAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> TargetItem)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081275)

<a id="sym-1081405"></a>

## SDetailSingleItemRow::OnCustomCanAcceptDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 149 · prototype

```
TOptional<EItemDropZone> SDetailSingleItemRow::OnCustomCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDetailTreeNode> Type)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081276)

<a id="sym-1081406"></a>

## SDetailSingleItemRow::CheckValidDrop

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 153 · prototype

```
bool SDetailSingleItemRow::CheckValidDrop(const TSharedPtr<SDetailSingleItemRow> RowPtr,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081271)

Комментарий исходника

```
Checks if the current drop event is being dropped into a valid location
```

<a id="sym-1081407"></a>

## SDetailSingleItemRow::GetPropertyNode

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 155 · prototype

```
TSharedPtr<FPropertyNode> SDetailSingleItemRow::GetPropertyNode() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081277)

<a id="sym-1081408"></a>

## SDetailSingleItemRow::GetPropertyHandle

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 156 · prototype

```
TSharedPtr<IPropertyHandle> SDetailSingleItemRow::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081278)

<a id="sym-1081409"></a>

## SDetailSingleItemRow::SetPropertyColorationTarget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 158 · prototype

```
void SDetailSingleItemRow::SetPropertyColorationTarget(bool bSelectActors=false)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081295)

<a id="sym-1081410"></a>

## FArrayRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 187 · prototype

```
FArrayRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FArrayRowDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1081411"></a>

## FArrayRowDragDropOp::Init

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 192 · prototype

```
void FArrayRowDragDropOp::Init()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081351)

Комментарий исходника

```
Inits the tooltip, needs to be called after constructing
```

<a id="sym-1081412"></a>

## FArrayRowDragDropOp::SetValidTarget

Source/Editor/PropertyEditor/Private/SDetailSingleItemRow.h, строка 195 · prototype

```
void FArrayRowDragDropOp::SetValidTarget(bool IsValidTarget)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081352)

Комментарий исходника

```
Update the drag tool tip indicating whether the current drop target is valid
```

<a id="sym-1081413"></a>

## SDetailTableRowBase::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 12 · function

```
FReply SDetailTableRowBase::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 12–56

```
14 Если ( OwnerTreeNode.IsValid() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !StaticCastSharedRef<STableViewBase>( OwnerTablePtr.Pin()->AsWidget() )->IsRightClickScrolling() )
16   Объявляет — FDetailNodeList VisibleChildren;
17   Вызывает OwnerTreeNode.Pin()->GetChildren( VisibleChildren )
20   Объявляет — bool bShouldOpenMenu = true;
22   Если ( bShouldOpenMenu )
24     Если (UToolMenus* ToolMenus = UToolMenus::Get())
26       Если (UToolMenu* ToolMenu = ToolMenus->FindMenu(UE::PropertyEditor::RowContextMenuName))
28         Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
30         Объявляет — UDetailRowMenuContext* RowMenuContext = NewObject<UDetailRowMenuContext>();
31         Записывает в RowMenuContext->PropertyHandles значение GetPropertyHandles(true)
32         Записывает в RowMenuContext->DetailsView значение OwnerTreeNode.Pin()->GetDetailsViewSharedPtr()
33         Вызывает RowMenuContext->ForceRefreshWidget().AddSPLambda(this, [this] { ForceRefresh(); })
38         Объявляет — UDetailRowMenuContextPrivate* RowMenuContextPrivate = NewObject<UDetailRowMenuContextPrivate>();
39         Записывает в RowMenuContextPrivate->Row значение SharedThis(this)
41         Объявляет — FToolMenuContext MenuContext;
42         Вызывает MenuContext.AddObject(RowMenuContext)
43         Вызывает MenuContext.AddObject(RowMenuContextPrivate)
45         Объявляет — const TSharedRef<SWidget> ToolMenuWidget = ToolMenus->GenerateWidget(UE::PropertyEditor::RowContextMenuName, MenuContext);
47         Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, ToolMenuWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu)
51     Возвращает FReply::Handled()
55 Возвращает STableRow< TSharedPtr< FDetailTreeNode > >::OnMouseButtonUp( MyGeometry, MouseEvent )
```

<a id="sym-1081414"></a>

## SDetailTableRowBase::OnMouseButtonUp::__anon2af6af120102

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 34 · function

```
SDetailTableRowBase::OnMouseButtonUp::__anon2af6af120102
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [this]
35 Вызывает ForceRefresh()
```

<a id="sym-1081415"></a>

## SDetailTableRowBase::GetIndentLevelForBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 58 · function

```
int32 SDetailTableRowBase::GetIndentLevelForBackgroundColor() const
```

AST · строки 58–80

```
60 Объявляет — int32 IndentLevel = 0;
61 Если (OwnerTablePtr.IsValid())
64   Записывает в IndentLevel значение GetIndentLevel() - 1
67 Если (TSharedPtr<FDetailTreeNode> DetailTreeNode = OwnerTreeNode.Pin())
69   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailTreeNode->GetDetailsViewSharedPtr())
71     Если (DetailsView->ContainsMultipleTopLevelObjects())
74       Операция — --IndentLevel
79 Возвращает FMath::Max(0, IndentLevel)
```

<a id="sym-1081416"></a>

## SDetailTableRowBase::IsScrollBarVisible

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 82 · function

```
bool SDetailTableRowBase::IsScrollBarVisible(TWeakPtr<STableViewBase> OwnerTableViewWeak)
```

AST · строки 82–90

```
84 Объявляет — TSharedPtr<STableViewBase> OwnerTableView = OwnerTableViewWeak.Pin();
85 Если (OwnerTableView.IsValid())
87   Возвращает OwnerTableView->GetScrollbarVisibility() == EVisibility::Visible
89 Возвращает false
```

<a id="sym-1081417"></a>

## SDetailTableRowBase::PopulateContextMenu

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 92 · function

```
void SDetailTableRowBase::PopulateContextMenu(UToolMenu * ToolMenu)
```

AST · строки 92–160

```
94 Объявляет — const TSharedPtr<FDetailTreeNode> DetailTreeNode = OwnerTreeNode.Pin();
96 Если (!DetailTreeNode)
98   Завершает вызов без значения
101 Объявляет — FToolMenuSection& ExpansionSection = ToolMenu->FindOrAddSection(TEXT("Expansion"));
103 Объявляет — FDetailNodeList VisibleChildren;
104 Вызывает DetailTreeNode->GetChildren( VisibleChildren )
107 Если ( VisibleChildren.Num() )
109   Объявляет — const FUIAction CollapseAllAction( FExecuteAction::CreateSP( this, &SDetailTableRowBase::OnCollapseAllClicked ) );
110   Вызывает ExpansionSection.AddMenuEntry( TEXT("CollapseAll"), NSLOCTEXT("PropertyView", "CollapseAll", "Collapse All"), NSLOCTEXT("PropertyView", "CollapseAll_ToolTip", "Collapses this item and all children"), FSlateIcon(), CollapseAllAction)
117   Объявляет — const FUIAction ExpandAllAction( FExecuteAction::CreateSP( this, &SDetailTableRowBase::OnExpandAllClicked ) );
118   Вызывает ExpansionSection.AddMenuEntry( TEXT("ExpandAll"), NSLOCTEXT("PropertyView", "ExpandAll", "Expand All"), NSLOCTEXT("PropertyView", "ExpandAll_ToolTip", "Expands this item and all children"), FSlateIcon(), ExpandAllAction)
127 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsPanel = DetailTreeNode->GetDetailsViewSharedPtr();
128 Если (DetailsPanel && DetailsPanel->IsFavoritingEnabled())
130   Объявляет — FToolMenuSection& FavoritesSection = ToolMenu->FindOrAddSection(TEXT("Favorites"));
132   Объявляет — bool bAddFavorites = true;
133   Вызывает FavoritesSection.AddMenuEntry( TEXT("FavoriteAll"), NSLOCTEXT("PropertyView", "FavoriteRow", "Add To Favorites"), NSLOCTEXT("PropertyView", "FavoriteRow_ToolTip", "Add this row to favorites"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "DetailsView.PropertyIsFavorite"), FUIAction( FExecuteAction::CreateSP(this, &SDetailTableRowBase::OnFavoriteRow, bAddFavorites), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDetailTableRowBase::CanFavoriteRow, bAddFavorites) ) )
146   Записывает в bAddFavorites значение false
147   Вызывает FavoritesSection.AddMenuEntry( TEXT("UnFavoriteAll"), NSLOCTEXT("PropertyView", "UnFavoriteRow", "Remove From Favorites"), NSLOCTEXT("PropertyView", "UnFavoriteRow_ToolTip", "Remove this row from favorites"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "DetailsView.PropertyIsNotFavorite"), FUIAction( FExecuteAction::CreateSP(this, &SDetailTableRowBase::OnFavoriteRow, bAddFavorites), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDetailTableRowBase::CanFavoriteRow, bAddFavorites) ) )
```

<a id="sym-1081418"></a>

## SDetailTableRowBase::GetPropertyNodes

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 162 · function

```
TArray<TSharedPtr<FPropertyNode>> SDetailTableRowBase::GetPropertyNodes(const bool bRecursive) const
```

AST · строки 162–166

```
164 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles = GetPropertyHandles(bRecursive);
165 Возвращает GetPropertyNodesFromHandles(PropertyHandles)
```

<a id="sym-1081419"></a>

## SDetailTableRowBase::GetPropertyNodesFromHandles

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 168 · function

```
TArray<TSharedPtr<FPropertyNode>> SDetailTableRowBase::GetPropertyNodesFromHandles(const TConstArrayView<TSharedPtr<IPropertyHandle>> & InPropertyHandles) const
```

AST · строки 168–182

```
170 Объявляет — TArray<TSharedPtr<FPropertyNode>> PropertyNodes;
171 Вызывает PropertyNodes.Reserve(InPropertyHandles.Num())
173 Перебор — for (const TSharedPtr<IPropertyHandle>& PropertyHandle : InPropertyHandles)
175   Если (PropertyHandle->IsValidHandle())
177     Вызывает PropertyNodes.Add(StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode())
181 Возвращает PropertyNodes
```

<a id="sym-1081420"></a>

## SDetailTableRowBase::GetPropertyHandles

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 184 · function

```
TArray<TSharedPtr<IPropertyHandle>> SDetailTableRowBase::GetPropertyHandles(const bool bRecursive) const
```

AST · строки 184–223

```
186 Объявляет — TFunction<bool(const TSharedPtr<IDetailTreeNode>&, TArray<TSharedPtr<IPropertyHandle>>&)> AppendPropertyHandles;
187 Записывает в AppendPropertyHandles значение [&AppendPropertyHandles, bRecursive] (const TSharedPtr<IDetailTreeNode>& InParent, TArray<TSharedPtr<IPropertyHandle>>& OutPropertyHandles) { // Parent in first call is actually parent of this row, so these are the nodes for this row TArray<TSharedRef<IDetailTreeNode>> ChildNodes; InParent->GetChildren(ChildNodes, true); if (ChildNodes.IsEmpty() || !bRecursive) { return false; } OutPropertyHandles.Reserve(OutPropertyHandles.Num() + ChildNodes.Num()); for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes) { // @fixme: this won't return when there's multiple properties in a single row, or the row is custom TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildNode->CreatePropertyHandle(); if (ChildPropertyHandle.IsValid() && ChildPropertyHandle->IsValidHandle()) { OutPropertyHandles.Add(ChildPropertyHandle); } AppendPropertyHandles(ChildNode, OutPropertyHandles); } return true; }
214 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles;
215 Если (const TSharedPtr<FDetailTreeNode> OwnerTreeNodePtr = OwnerTreeNode.Pin())
217   Вызывает AppendPropertyHandles(OwnerTreeNodePtr, PropertyHandles)
220 Вызывает PropertyHandles.Remove(nullptr)
222 Возвращает PropertyHandles
```

<a id="sym-1081421"></a>

## SDetailTableRowBase::GetPropertyHandles::__anon2af6af120202

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 189 · function

```
SDetailTableRowBase::GetPropertyHandles::__anon2af6af120202(const TSharedPtr<IDetailTreeNode>& InParent, TArray<TSharedPtr<IPropertyHandle>>& OutPropertyHandles)
```

Лямбда AST · строки 189–212

```
187 Захват лямбды — [&AppendPropertyHandles, bRecursive]
191 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
192 Вызывает InParent->GetChildren(ChildNodes, true)
194 Если (ChildNodes.IsEmpty() || !bRecursive)
196   Возвращает false
199 Вызывает OutPropertyHandles.Reserve(OutPropertyHandles.Num() + ChildNodes.Num())
200 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
203   Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildNode->CreatePropertyHandle();
204   Если (ChildPropertyHandle.IsValid() && ChildPropertyHandle->IsValidHandle())
206     Вызывает OutPropertyHandles.Add(ChildPropertyHandle)
208   Вызывает AppendPropertyHandles(ChildNode, OutPropertyHandles)
211 Возвращает true
```

<a id="sym-1081422"></a>

## SDetailTableRowBase::GetPrimaryPropertyHandle

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 225 · function

```
TSharedPtr<IPropertyHandle> SDetailTableRowBase::GetPrimaryPropertyHandle() const
```

AST · строки 225–245

```
227 Если (const TSharedPtr<FDetailTreeNode> OwnerTreeNodePtr = OwnerTreeNode.Pin())
229   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = OwnerTreeNodePtr->CreatePropertyHandle();
230   Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
232     Возвращает PropertyHandle
237   Объявляет — const TArray<TSharedPtr<IPropertyHandle>> PropertyHandles = GetPropertyHandles(false);
238   Если (!PropertyHandles.IsEmpty())
240     Возвращает PropertyHandles[0]
244 Возвращает nullptr
```

<a id="sym-1081423"></a>

## SDetailTableRowBase::ForceRefresh

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 247 · function

```
void SDetailTableRowBase::ForceRefresh()
```

AST · строки 247–257

```
249 Если (const TSharedPtr<FDetailTreeNode> Owner = OwnerTreeNode.Pin(); Owner.IsValid())
252   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = Owner->GetDetailsViewSharedPtr())
254     Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1081424"></a>

## SDetailTableRowBase::OnFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 259 · function

```
void SDetailTableRowBase::OnFavoriteRow(bool bInAddToFavorite)
```

AST · строки 259–262

```
260 Пустое тело функции.
```

<a id="sym-1081425"></a>

## SDetailTableRowBase::CanFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.cpp, строка 264 · function

```
bool SDetailTableRowBase::CanFavoriteRow(bool bInAddToFavorite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 264–267

```
266 Возвращает false
```

<a id="sym-1081426"></a>

## SDetailTableRowBase::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 25 · prototype

```
FReply SDetailTableRowBase::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081413)

<a id="sym-1081427"></a>

## SDetailTableRowBase::GetIndentLevelForBackgroundColor

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 27 · prototype

```
int32 SDetailTableRowBase::GetIndentLevelForBackgroundColor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081415)

<a id="sym-1081428"></a>

## SDetailTableRowBase::IsScrollBarVisible

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 29 · prototype

```
bool SDetailTableRowBase::IsScrollBarVisible(TWeakPtr<STableViewBase> OwnerTableViewWeak)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081416)

<a id="sym-1081429"></a>

## SDetailTableRowBase::PopulateContextMenu

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 33 · prototype

```
void SDetailTableRowBase::PopulateContextMenu(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081417)

Комментарий исходника

```
Called to register/extend the row context menu.
```

<a id="sym-1081430"></a>

## SDetailTableRowBase::GetPropertyNodes

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 44 · prototype

```
TArray<TSharedPtr<FPropertyNode>> SDetailTableRowBase::GetPropertyNodes(const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081418)

Комментарий исходника

```
Retrieve all property nodes represented by this row, and it's children if Recursive specified.
```

<a id="sym-1081431"></a>

## SDetailTableRowBase::GetPropertyNodesFromHandles

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 47 · prototype

```
TArray<TSharedPtr<FPropertyNode>> SDetailTableRowBase::GetPropertyNodesFromHandles(const TConstArrayView<TSharedPtr<IPropertyHandle>> & InPropertyHandles) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081419)

Комментарий исходника

```
Retrieve all property nodes represented by the given property handles.
```

<a id="sym-1081432"></a>

## SDetailTableRowBase::GetPropertyHandles

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 55 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> SDetailTableRowBase::GetPropertyHandles(const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081420)

Комментарий исходника

```
Retrieve all property handles represented by this row, and it's children if Recursive specified.
@note: This only returns the visible property handles, not the "primary" one (although often these are the same),
for example FVector will give you the X, Y and Z handles, not the FVector itself.
For the "primary" property handle, use GetPrimaryPropertyHandle.
```

<a id="sym-1081433"></a>

## SDetailTableRowBase::GetPrimaryPropertyHandle

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 58 · prototype

```
TSharedPtr<IPropertyHandle> SDetailTableRowBase::GetPrimaryPropertyHandle() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081422)

Комментарий исходника

```
Retrieve the primary property handle for this row, ie. an FVector should return the Struct itself, not it's X, Y, Z properties.
```

<a id="sym-1081434"></a>

## SDetailTableRowBase::ForceRefresh

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 61 · prototype

```
void SDetailTableRowBase::ForceRefresh()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081423)

Комментарий исходника

```
Refreshes widget and associated list views.
```

<a id="sym-1081435"></a>

## SDetailTableRowBase::OnFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 64 · prototype

```
void SDetailTableRowBase::OnFavoriteRow(bool bInAddToFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081424)

Комментарий исходника

```
Called when row favoriting is toggled
```

<a id="sym-1081436"></a>

## SDetailTableRowBase::CanFavoriteRow

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 67 · prototype

```
bool SDetailTableRowBase::CanFavoriteRow(bool bInAddToFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081425)

Комментарий исходника

```
Is row favoriting allowed
```

<a id="sym-1081437"></a>

## SDetailTableRowBase::OnExpandAllClicked

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 70 · function

```
void SDetailTableRowBase::OnExpandAllClicked()
```

AST · строки 70–79

```
72 Объявляет — TSharedPtr<FDetailTreeNode> OwnerTreeNodePin = OwnerTreeNode.Pin();
73 Если ( OwnerTreeNodePin.IsValid() )
75   Объявляет — const bool bRecursive = true;
76   Объявляет — const bool bIsExpanded = true;
77   Вызывает OwnerTreeNodePin->GetDetailsViewSharedPtr()->SetNodeExpansionState( OwnerTreeNodePin.ToSharedRef(), bIsExpanded, bRecursive )
```

<a id="sym-1081438"></a>

## SDetailTableRowBase::OnCollapseAllClicked

Source/Editor/PropertyEditor/Private/SDetailTableRowBase.h, строка 81 · function

```
void SDetailTableRowBase::OnCollapseAllClicked()
```

AST · строки 81–90

```
83 Объявляет — TSharedPtr<FDetailTreeNode> OwnerTreeNodePin = OwnerTreeNode.Pin();
84 Если ( OwnerTreeNodePin.IsValid() )
86   Объявляет — const bool bRecursive = true;
87   Объявляет — const bool bIsExpanded = false;
88   Вызывает OwnerTreeNodePin->GetDetailsViewSharedPtr()->SetNodeExpansionState( OwnerTreeNodePin.ToSharedRef(), bIsExpanded, bRecursive )
```

<a id="sym-1081439"></a>

## DetailsSplitterHelpers::GetObjects

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 17 · function

```
const TArray<TWeakObjectPtr<UObject>> * DetailsSplitterHelpers::GetObjects(const TSharedPtr<FDetailTreeNode> & TreeNode)
```

AST · строки 17–24

```
19 Если (TSharedPtr<const IDetailsViewPrivate> DetailsView = TreeNode->GetDetailsViewSharedPtr())
21   Возвращает &DetailsView->GetSelectedObjects()
23 Возвращает nullptr
```

<a id="sym-1081440"></a>

## DetailsSplitterHelpers::TryGetSourceContainer

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 35 · function

```
bool DetailsSplitterHelpers::TryGetSourceContainer(TSharedPtr<FDetailTreeNode> DetailsNode,FPropertyNode * & OutPropNode)
```

AST · строки 35–50

```
37 Если ((OutPropNode = DetailsNode->GetPropertyNode().Get()) == nullptr)
39   Возвращает false
41 Если ((OutPropNode = OutPropNode->GetParentNode()) == nullptr)
43   Возвращает false
45 Если (CastField<ContainerPropertyType>(OutPropNode->GetProperty()) != nullptr)
47   Возвращает true
49 Возвращает false
```

<a id="sym-1081441"></a>

## DetailsSplitterHelpers::TryGetDestinationContainer

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 53 · function

```
bool DetailsSplitterHelpers::TryGetDestinationContainer(TSharedPtr<FDetailTreeNode> DetailsNode,FPropertyNode * & OutPropNode,int32 & OutInsertIndex)
```

AST · строки 53–74

```
55 Если ((OutPropNode = DetailsNode->GetPropertyNode().Get()) == nullptr)
57   Возвращает false
59 Если (CastField<ContainerPropertyType>(OutPropNode->GetProperty()) != nullptr)
61   Записывает в OutInsertIndex значение 0
62   Возвращает true
64 Записывает в OutInsertIndex значение OutPropNode->GetArrayIndex() + 1
65 Цикл с условием — while((OutPropNode = OutPropNode->GetParentNode()) != nullptr)
67   Если (CastField<ContainerPropertyType>(OutPropNode->GetProperty()) != nullptr)
69     Возвращает true
71   Записывает в OutInsertIndex значение OutPropNode->GetArrayIndex() + 1
73 Возвращает false
```

<a id="sym-1081442"></a>

## DetailsSplitterHelpers::TryGetSourceContainer

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 77 · function

```
bool DetailsSplitterHelpers::TryGetSourceContainer(TSharedPtr<FDetailTreeNode> DetailsNode,FPropertyNode * & OutPropNode,TArray<TUniquePtr<HelperType>> & OutContainerHelper)
```

AST · строки 77–98

```
79 Операция — using ContainerPropertyType = TContainerPropertyType<HelperType>;
80 Если (TryGetSourceContainer<ContainerPropertyType>(DetailsNode, OutPropNode))
82   Объявляет — const FPropertySoftPath SoftPropertyPath(FPropertyNode::CreatePropertyPath(OutPropNode->AsShared()).Get());
83   Если (const TArray<TWeakObjectPtr<UObject>>* Objects = DetailsSplitterHelpers::GetObjects(DetailsNode))
85     Перебор — for (const TWeakObjectPtr<UObject> WeakObject : *Objects)
87       Если (const UObject* Object = WeakObject.Get())
89         Объявляет — const FResolvedProperty Resolved = SoftPropertyPath.Resolve(Object);
90         Объявляет — const ContainerPropertyType* ContainerProperty = CastFieldChecked<ContainerPropertyType>(Resolved.Property);
91         Вызывает OutContainerHelper.Add(MakeUnique<HelperType>(ContainerProperty, ContainerProperty->template ContainerPtrToValuePtr<UObject*>(Resolved.Object)))
95   Возвращает true
97 Возвращает false
```

<a id="sym-1081443"></a>

## DetailsSplitterHelpers::TryGetDestinationContainer

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 101 · function

```
bool DetailsSplitterHelpers::TryGetDestinationContainer(TSharedPtr<FDetailTreeNode> DetailsNode,FPropertyNode * & OutPropNode,TArray<TUniquePtr<HelperType>> & OutContainerHelper,int32 & OutInsertIndex)
```

AST · строки 101–122

```
103 Операция — using ContainerPropertyType = TContainerPropertyType<HelperType>;
104 Если (TryGetDestinationContainer<ContainerPropertyType>(DetailsNode, OutPropNode, OutInsertIndex))
106   Объявляет — const FPropertySoftPath SoftPropertyPath(FPropertyNode::CreatePropertyPath(OutPropNode->AsShared()).Get());
107   Если (const TArray<TWeakObjectPtr<UObject>>* Objects = DetailsSplitterHelpers::GetObjects(DetailsNode))
109     Перебор — for (const TWeakObjectPtr<UObject> WeakObject : *Objects)
111       Если (const UObject* Object = WeakObject.Get())
113         Объявляет — const FResolvedProperty Resolved = SoftPropertyPath.Resolve(Object);
114         Объявляет — const ContainerPropertyType* ContainerProperty = CastFieldChecked<ContainerPropertyType>(Resolved.Property);
115         Вызывает OutContainerHelper.Add(MakeUnique<HelperType>(ContainerProperty, ContainerProperty->template ContainerPtrToValuePtr<UObject*>(Resolved.Object)))
119   Возвращает true
121 Возвращает false
```

<a id="sym-1081444"></a>

## DetailsSplitterHelpers::CopyPropertyValueForInsert

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 124 · function

```
void DetailsSplitterHelpers::CopyPropertyValueForInsert(const TSharedPtr<FDetailTreeNode> & SourceDetailsNode,const TSharedPtr<FDetailTreeNode> & DestinationDetailsNode)
```

AST · строки 124–213

```
126 Объявляет — const TSharedPtr<IPropertyHandle> DestinationHandle = DestinationDetailsNode->CreatePropertyHandle();
127 Объявляет — const TSharedPtr<IPropertyHandle> SourceHandle = SourceDetailsNode->CreatePropertyHandle();
130 Объявляет — TArray<TUniquePtr<FScriptArrayHelper>> SourceArrays;
131 Объявляет — FPropertyNode* SourceArrayPropertyNode;
132 Если (TryGetSourceContainer(SourceDetailsNode, SourceArrayPropertyNode, SourceArrays))
134   Объявляет — int32 InsertIndex;
135   Объявляет — TArray<TUniquePtr<FScriptArrayHelper>> DestinationArrays;
136   Объявляет — FPropertyNode* DestinationArrayPropertyNode;
137   Если (ensure(TryGetDestinationContainer(DestinationDetailsNode, DestinationArrayPropertyNode, DestinationArrays, InsertIndex)))
139     Вызывает ensure(SourceArrays.Num() == DestinationArrays.Num())
141     Вызывает GEditor->BeginTransaction(TEXT("DetailsSplitter"), FText::Format(LOCTEXT("InsertPropertyValueTransaction","Insert {0}"), SourceHandle->GetPropertyDisplayName()), nullptr)
142     Вызывает DestinationHandle->NotifyPreChange()
143     Цикл — for (int32 ArrayNum = 0; ArrayNum < SourceArrays.Num(); ++ ArrayNum)
145       Вызывает DestinationArrays[ArrayNum]->InsertValues(InsertIndex, 1)
146       Объявляет — const void* SourceData = SourceArrays[ArrayNum]->GetElementPtr(SourceDetailsNode->GetPropertyNode()->GetArrayIndex());
147       Объявляет — void* DestinationData = DestinationArrays[ArrayNum]->GetElementPtr(InsertIndex);
148       Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(DestinationArrayPropertyNode->GetProperty());
149       Объявляет — const FProperty* ElementProperty = ArrayProperty->Inner;
150       Вызывает ElementProperty->CopySingleValue(DestinationData, SourceData)
153     Вызывает DestinationHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
154     Вызывает DestinationHandle->NotifyFinishedChangingProperties()
155     Вызывает GEditor->EndTransaction()
157   Завершает вызов без значения
161 Объявляет — TArray<TUniquePtr<FScriptSetHelper>> SourceSets;
162 Объявляет — FPropertyNode* SourceSetPropertyNode;
163 Если (TryGetSourceContainer(SourceDetailsNode, SourceSetPropertyNode, SourceSets))
165   Объявляет — int32 InsertIndex;
166   Объявляет — TArray<TUniquePtr<FScriptSetHelper>> DestinationSets;
167   Объявляет — FPropertyNode* DestinationPropertyNode;
168   Если (ensure(TryGetDestinationContainer(DestinationDetailsNode, DestinationPropertyNode, DestinationSets, InsertIndex)))
170     Вызывает ensure(SourceSets.Num() == DestinationSets.Num())
171     Вызывает GEditor->BeginTransaction(TEXT("DetailsSplitter"), FText::Format(LOCTEXT("InsertPropertyValueTransaction","Insert {0}"), SourceHandle->GetPropertyDisplayName()), nullptr)
172     Вызывает DestinationHandle->NotifyPreChange()
173     Цикл — for (int32 SetNum = 0; SetNum < SourceSets.Num(); ++ SetNum)
175       Объявляет — const void* SourceData = SourceSets[SetNum]->FindNthElementPtr(SourceDetailsNode->GetPropertyNode()->GetArrayIndex());
176       Вызывает DestinationSets[SetNum]->AddElement(SourceData)
179     Вызывает DestinationHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
180     Вызывает DestinationHandle->NotifyFinishedChangingProperties()
181     Вызывает GEditor->EndTransaction()
183   Завершает вызов без значения
187 Объявляет — TArray<TUniquePtr<FScriptMapHelper>> SourceMaps;
188 Объявляет — FPropertyNode* SourceMapPropertyNode;
189 Если (TryGetSourceContainer(SourceDetailsNode, SourceMapPropertyNode, SourceMaps))
191   Объявляет — int32 InsertIndex;
192   Объявляет — TArray<TUniquePtr<FScriptMapHelper>> DestinationMaps;
193   Объявляет — FPropertyNode* DestinationPropertyNode;
194   Если (ensure(TryGetDestinationContainer(DestinationDetailsNode, DestinationPropertyNode, DestinationMaps, InsertIndex)))
196     Вызывает ensure(SourceMaps.Num() == DestinationMaps.Num())
197     Вызывает GEditor->BeginTransaction(TEXT("DetailsSplitter"), FText::Format(LOCTEXT("InsertPropertyValueTransaction","Insert {0}"), SourceHandle->GetPropertyDisplayName()), nullptr)
198     Вызывает DestinationHandle->NotifyPreChange()
199     Цикл — for (int32 MapNum = 0; MapNum < SourceMaps.Num(); ++ MapNum)
201       Объявляет — const int32 Index = SourceMaps[MapNum]->FindInternalIndex(SourceDetailsNode->GetPropertyNode()->GetArrayIndex());
202       Объявляет — const void* SourceKey = SourceMaps[MapNum]->GetKeyPtr(Index);
203       Объявляет — const void* SourceVal = SourceMaps[MapNum]->GetValuePtr(Index);
204       Вызывает DestinationMaps[MapNum]->AddPair(SourceKey, SourceVal)
207     Вызывает DestinationHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
208     Вызывает DestinationHandle->NotifyFinishedChangingProperties()
209     Вызывает GEditor->EndTransaction()
211   Завершает вызов без значения
```

<a id="sym-1081445"></a>

## DetailsSplitterHelpers::AssignPropertyValue

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 215 · function

```
void DetailsSplitterHelpers::AssignPropertyValue(const TSharedPtr<IPropertyHandle> & SourceHandle,const TSharedPtr<IPropertyHandle> & DestinationHandle)
```

AST · строки 215–220

```
217 Объявляет — TArray<FString> SourceValues;
218 Вызывает SourceHandle->GetPerObjectValues(SourceValues)
219 Вызывает DestinationHandle->SetPerObjectValues(SourceValues)
```

<a id="sym-1081446"></a>

## DetailsSplitterHelpers::CopyPropertyValue

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 222 · function

```
void DetailsSplitterHelpers::CopyPropertyValue(const TSharedPtr<FDetailTreeNode> & SourceDetailsNode,const TSharedPtr<FDetailTreeNode> & DestinationDetailsNode,ETreeDiffResult Diff)
```

AST · строки 222–283

```
224 Выбор ветви — switch(Diff)
227   Ветка ETreeDiffResult::DifferentValues
228     Выходит из ближайшего цикла или switch — break;
231   Ветка ETreeDiffResult::MissingFromTree1
232   Ветка ETreeDiffResult::MissingFromTree2
233     Вызывает CopyPropertyValueForInsert(SourceDetailsNode, DestinationDetailsNode)
234     Завершает вызов без значения
237   Ветка ETreeDiffResult::Invalid
238   Ветка ETreeDiffResult::Identical
239   Ветка default
240     Завершает вызов без значения
244 Объявляет — const TSharedPtr<IPropertyHandle> SourceHandle = SourceDetailsNode->CreatePropertyHandle();
245 Объявляет — const TSharedPtr<IPropertyHandle> DestinationHandle = DestinationDetailsNode->CreatePropertyHandle();
246 Если (!ensure(SourceHandle && DestinationHandle))
248   Завершает вызов без значения
251 Если (!SourceHandle->GetProperty()->SameType(DestinationHandle->GetProperty()))
254   Вызывает AssignPropertyValue(SourceHandle, DestinationHandle)
255   Завершает вызов без значения
258 Объявляет — TArray<void*> SourceData;
259 Объявляет — TArray<void*> DestinationData;
260 Вызывает SourceHandle->AccessRawData(SourceData)
261 Вызывает DestinationHandle->AccessRawData(DestinationData)
262 Если (!ensure(SourceData.Num() == DestinationData.Num()))
264   Завершает вызов без значения
267 Вызывает GEditor->BeginTransaction(TEXT("DetailsSplitter"), FText::Format(LOCTEXT("CopyPropertyValueTransaction","Copy {0}"), SourceHandle->GetPropertyDisplayName()), nullptr)
268 Вызывает DestinationHandle->NotifyPreChange()
269 Цикл — for (int32 I = 0; I < SourceData.Num(); ++I)
271   Если (DestinationHandle->GetArrayIndex() != INDEX_NONE)
273     Вызывает DestinationHandle->GetProperty()->CopySingleValue(DestinationData[I], SourceData[I])
275   Иначе
277     Вызывает DestinationHandle->GetProperty()->CopyCompleteValue(DestinationData[I], SourceData[I])
280 Вызывает DestinationHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
281 Вызывает DestinationHandle->NotifyFinishedChangingProperties()
282 Вызывает GEditor->EndTransaction()
```

<a id="sym-1081447"></a>

## DetailsSplitterHelpers::CanCopyPropertyValueForInsert

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 286 · function

```
bool DetailsSplitterHelpers::CanCopyPropertyValueForInsert(const TSharedPtr<FDetailTreeNode> & SourceDetailsNode,const TSharedPtr<FDetailTreeNode> & DestinationDetailsNode)
```

AST · строки 286–326

```
288 Объявляет — FPropertyNode* SourceArrayPropertyNode;
289 Если (TryGetSourceContainer<FArrayProperty>(SourceDetailsNode, SourceArrayPropertyNode))
291   Объявляет — FPropertyNode* DestinationArrayPropertyNode;
292   Объявляет — int32 InsertIndex;
293   Если (TryGetDestinationContainer<FArrayProperty>(DestinationDetailsNode, DestinationArrayPropertyNode, InsertIndex))
295     Возвращает true
297   Возвращает false
300 Объявляет — FPropertyNode* SourceSetPropertyNode;
301 Если (TryGetSourceContainer<FSetProperty>(SourceDetailsNode, SourceSetPropertyNode))
303   Объявляет — FPropertyNode* DestinationSetPropertyNode;
304   Объявляет — int32 InsertIndex;
305   Если (TryGetDestinationContainer<FSetProperty>(DestinationDetailsNode, DestinationSetPropertyNode, InsertIndex))
307     Возвращает true
309   Возвращает false
312 Объявляет — FPropertyNode* SourceMapPropertyNode;
313 Если (TryGetSourceContainer<FMapProperty>(SourceDetailsNode, SourceMapPropertyNode))
315   Объявляет — FPropertyNode* DestinationMapPropertyNode;
316   Объявляет — int32 InsertIndex;
317   Если (TryGetDestinationContainer<FMapProperty>(DestinationDetailsNode, DestinationMapPropertyNode, InsertIndex))
319     Возвращает true
321   Возвращает false
325 Возвращает false
```

<a id="sym-1081448"></a>

## DetailsSplitterHelpers::CanAssignPropertyValue

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 328 · function

```
bool DetailsSplitterHelpers::CanAssignPropertyValue(const TSharedPtr<IPropertyHandle> & SourceHandle,const TSharedPtr<IPropertyHandle> & DestinationHandle)
```

AST · строки 328–343

```
330 Объявляет — TArray<FString> SourceValues;
331 Объявляет — TArray<FString> OldDestinationValues;
332 Вызывает SourceHandle->GetPerObjectValues(SourceValues)
333 Вызывает DestinationHandle->GetPerObjectValues(OldDestinationValues)
335 Объявляет — FPropertyAccess::Result Result = DestinationHandle->SetPerObjectValues(SourceValues, EPropertyValueSetFlags::NotTransactable);
336 Объявляет — TArray<FString> ChangedDestinationValues;
337 Вызывает DestinationHandle->GetPerObjectValues(ChangedDestinationValues)
340 Вызывает DestinationHandle->SetPerObjectValues(OldDestinationValues, EPropertyValueSetFlags::NotTransactable)
342 Возвращает Result != FPropertyAccess::Fail && OldDestinationValues != ChangedDestinationValues
```

<a id="sym-1081449"></a>

## DetailsSplitterHelpers::CanCopyPropertyValue

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 345 · function

```
bool DetailsSplitterHelpers::CanCopyPropertyValue(const TSharedPtr<FDetailTreeNode> & SourceDetailsNode,const TSharedPtr<FDetailTreeNode> & DestinationDetailsNode,ETreeDiffResult Diff)
```

AST · строки 345–401

```
347 Если (!SourceDetailsNode || !DestinationDetailsNode)
349   Возвращает false
353 Объявляет — const TArray<TWeakObjectPtr<UObject>>* SourceObjects = DetailsSplitterHelpers::GetObjects(SourceDetailsNode);
354 Объявляет — const TArray<TWeakObjectPtr<UObject>>* DestinationObjects = DetailsSplitterHelpers::GetObjects(DestinationDetailsNode);
355 Если (!SourceObjects || !DestinationObjects || SourceObjects->Num() != DestinationObjects->Num())
357   Возвращает false
360 Выбор ветви — switch (Diff)
363   Ветка ETreeDiffResult::DifferentValues
365     Объявляет — const TSharedPtr<IPropertyHandle> SourceHandle = SourceDetailsNode->CreatePropertyHandle();
366     Объявляет — const TSharedPtr<IPropertyHandle> DestinationHandle = DestinationDetailsNode->CreatePropertyHandle();
367     Если (SourceHandle && DestinationHandle && SourceHandle->GetProperty() && DestinationHandle->GetProperty())
369       Объявляет — TArray<void*> SourceData;
370       Объявляет — TArray<void*> DestinationData;
371       Вызывает SourceHandle->AccessRawData(SourceData)
372       Вызывает DestinationHandle->AccessRawData(DestinationData)
373       Если (SourceData == DestinationData && SourceHandle->GetProperty() == DestinationHandle->GetProperty())
376         Возвращает false
378       Если (SourceHandle->GetProperty()->SameType(DestinationHandle->GetProperty()))
380         Возвращает true
382       Если (CanAssignPropertyValue(SourceHandle, DestinationHandle))
384         Возвращает true
387     Возвращает false
391   Ветка ETreeDiffResult::MissingFromTree1
392   Ветка ETreeDiffResult::MissingFromTree2
393     Возвращает CanCopyPropertyValueForInsert(SourceDetailsNode, DestinationDetailsNode)
396   Ветка ETreeDiffResult::Invalid
397   Ветка ETreeDiffResult::Identical
398   Ветка default
399     Возвращает false
```

<a id="sym-1081450"></a>

## SDetailsSplitter::Construct

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 405 · function

```
void SDetailsSplitter::Construct(const FArguments & InArgs)
```

AST · строки 405–430

```
407 Записывает в Splitter значение SNew(SSplitter).PhysicalSplitterHandleSize(5.f)
409 Записывает в GetRowHighlightColor значение InArgs._RowHighlightColor.IsBound() ? InArgs._RowHighlightColor : FRowHighlightColor::CreateStatic( [](const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>&) { return FLinearColor(0.f, 1.f, 1.f, .7f); })
415 Записывает в GetShouldHighlightRow значение InArgs._ShouldHighlightRow.IsBound() ? InArgs._ShouldHighlightRow : FShouldHighlightRow::CreateStatic( [](const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode) { return DiffNode->DiffResult != ETreeDiffResult::Identical; })
421 Перебор — for(const FSlot::FSlotArguments& SlotArgs : InArgs._Slots)
423   Вызывает AddSlot(SlotArgs)
426 Операция — ChildSlot [ Splitter.ToSharedRef() ]
```

<a id="sym-1081451"></a>

## SDetailsSplitter::Construct::__anonce88ef210102

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 411 · function

```
SDetailsSplitter::Construct::__anonce88ef210102(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>&)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — []
412 Возвращает FLinearColor(0.f, 1.f, 1.f, .7f)
```

<a id="sym-1081452"></a>

## SDetailsSplitter::Construct::__anonce88ef210202

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 417 · function

```
SDetailsSplitter::Construct::__anonce88ef210202(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — []
418 Возвращает DiffNode->DiffResult != ETreeDiffResult::Identical
```

<a id="sym-1081453"></a>

## SDetailsSplitter::AddSlot

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 432 · function

```
void SDetailsSplitter::AddSlot(const FSlot::FSlotArguments & SlotArgs,int32 Index)
```

AST · строки 432–453

```
434 Если (Index == INDEX_NONE)
436   Записывает в Index значение Panels.Num()
439 Операция — Splitter->AddSlot(Index) .Value(SlotArgs._Value) [ SNew(SBox).Padding(15.f,0.f, 15.f,0.f) [ SlotArgs._DetailsView ? SlotArgs._DetailsView.ToSharedRef() : SNullWidget::NullWidget ] ]
447 Вызывает Panels.Insert({ SlotArgs._DetailsView, SlotArgs._IsReadonly, SlotArgs._DifferencesWithRightPanel, SlotArgs._ShouldIgnoreRow.IsBound() ? SlotArgs._ShouldIgnoreRow : FShouldIgnoreRow::CreateStatic([](const TWeakPtr<FDetailTreeNode>&){return false;}) }, Index)
```

<a id="sym-1081454"></a>

## SDetailsSplitter::AddSlot::__anonce88ef210302

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 451 · function

```
SDetailsSplitter::AddSlot::__anonce88ef210302(const TWeakPtr<FDetailTreeNode>&)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — []
451 Возвращает false
```

<a id="sym-1081455"></a>

## SDetailsSplitter::GetPanel

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 455 · function

```
SDetailsSplitter::FPanel & SDetailsSplitter::GetPanel(int32 Index)
```

Возвращает результат индексирования Panels значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Panels.

Границы Ctags · строки 455–458

```
457 Возвращает Panels[Index]
```

<a id="sym-1081456"></a>

## ShortenToPathFromLastObject

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 461 · function

```
void ShortenToPathFromLastObject(const UObject * & InOutObject,FPropertyPath & InOutPath)
```

AST · строки 461–485

```
463 Объявляет — TArray<FPropertyInfo> PathFromSubObjectReversed;
464 Вызывает PathFromSubObjectReversed.Add(InOutPath.GetLeafMostProperty())
465 Записывает в InOutPath значение *InOutPath.TrimPath(1)
466 Цикл с условием — while (InOutPath.IsValid())
470   Объявляет — const FResolvedProperty Resolved = FPropertySoftPath(InOutPath).Resolve(InOutObject);
471   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Resolved.Property))
473     Записывает в InOutObject значение ObjectProperty->GetObjectPropertyValue(ObjectProperty->ContainerPtrToValuePtr<void>(Resolved.Object))
474     Выходит из ближайшего цикла или switch — break;
476   Вызывает PathFromSubObjectReversed.Add(InOutPath.GetLeafMostProperty())
477   Записывает в InOutPath значение *InOutPath.TrimPath(1)
480 Записывает в InOutPath значение {}
481 Цикл с условием — while(!PathFromSubObjectReversed.IsEmpty())
483   Вызывает InOutPath.AddProperty(PathFromSubObjectReversed.Pop())
```

<a id="sym-1081457"></a>

## SDetailsSplitter::HighlightFromMergeResults

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 487 · function

```
void SDetailsSplitter::HighlightFromMergeResults(const TMap<FString,TMap<FPropertySoftPath,ETreeDiffResult>> & CustomHighlights)
```

AST · строки 487–522

```
489 Записывает в GetRowHighlightColor значение FRowHighlightColor::CreateLambda([CustomHighlights](const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode) { const TSharedPtr<FDetailTreeNode> DetailNode = DiffNode->ValueA.IsValid() ? DiffNode->ValueA.Pin() : DiffNode->ValueB.Pin(); FPropertyPath Path = DetailNode->GetPropertyPath(); const UObject* OwningObject = DetailNode->GetDetailsViewSharedPtr()->GetSelectedObjects()[0].Get(); if (OwningObject && Path.IsValid()) { FPropertyPath PathFromSubObject; ShortenToPathFromLastObject(OwningObject, Path); if (OwningObject) { if (const TMap<FPropertySoftPath, ETreeDiffResult>* Highlights = CustomHighlights.Find(OwningObject->GetPathName(OwningObject->GetPackage()))) { if (const ETreeDiffResult* DiffResult = Highlights->Find(FPropertySoftPath(Path))) { switch(*DiffResult) { case ETreeDiffResult::MissingFromTree1: // fall through case ETreeDiffResult::MissingFromTree2: // fall through case ETreeDiffResult::DifferentValues: // color is intentionally using values greater than 1 so that it stays very saturated return FLinearColor(1.5f, 0.3f, 0.3f); default:; // ignore identical and invalid } } } } } return FLinearColor(0.f, 1.f, 1.f, .7f); })
```

<a id="sym-1081458"></a>

## SDetailsSplitter::HighlightFromMergeResults::__anonce88ef210402

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 490 · function

```
SDetailsSplitter::HighlightFromMergeResults::__anonce88ef210402(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode)
```

Лямбда AST · строки 490–521

```
489 Захват лямбды — [CustomHighlights]
491 Объявляет — const TSharedPtr<FDetailTreeNode> DetailNode = DiffNode->ValueA.IsValid() ? DiffNode->ValueA.Pin() : DiffNode->ValueB.Pin();
493 Объявляет — FPropertyPath Path = DetailNode->GetPropertyPath();
494 Объявляет — const UObject* OwningObject = DetailNode->GetDetailsViewSharedPtr()->GetSelectedObjects()[0].Get();
495 Если (OwningObject && Path.IsValid())
497   Объявляет — FPropertyPath PathFromSubObject;
498   Вызывает ShortenToPathFromLastObject(OwningObject, Path)
499   Если (OwningObject)
501     Если (const TMap<FPropertySoftPath, ETreeDiffResult>* Highlights = CustomHighlights.Find(OwningObject->GetPathName(OwningObject->GetPackage())))
503       Если (const ETreeDiffResult* DiffResult = Highlights->Find(FPropertySoftPath(Path)))
505         Выбор ветви — switch(*DiffResult)
507           Ветка ETreeDiffResult::MissingFromTree1
508           Ветка ETreeDiffResult::MissingFromTree2
509           Ветка ETreeDiffResult::DifferentValues
511             Возвращает FLinearColor(1.5f, 0.3f, 0.3f)
513           Ветка default
513             Операция — ;
520 Возвращает FLinearColor(0.f, 1.f, 1.f, .7f)
```

<a id="sym-1081459"></a>

## SDetailsSplitter::SetRowHighlightColorDelegate

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 524 · function

```
void SDetailsSplitter::SetRowHighlightColorDelegate(const FRowHighlightColor & Delegate)
```

Выполняет присваивание GetRowHighlightColor из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 524–527

```
526 Записывает в GetRowHighlightColor значение Delegate
```

<a id="sym-1081460"></a>

## SDetailsSplitter::Slot

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 529 · function

```
SDetailsSplitter::FSlot::FSlotArguments SDetailsSplitter::Slot()
```

AST · строки 529–532

```
531 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1081461"></a>

## SDetailsSplitter::OnPaint

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 534 · function

```
int32 SDetailsSplitter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 534–671

```
538 Объявляет — int32 MaxLayerId = LayerId;
539 Записывает в MaxLayerId значение Splitter->Paint(Args,AllottedGeometry,MyCullingRect,OutDrawElements,MaxLayerId,InWidgetStyle,bParentEnabled)
540 Операция — ++MaxLayerId
542 Объявляет — TMap<FSlateRect, FLinearColor> RowHighlights;
543 Цикл — for (int32 LeftIndex = 0; LeftIndex < Panels.Num(); ++LeftIndex)
545   Объявляет — const FPanel& LeftPanel = Panels[LeftIndex];
546   Если (!LeftPanel.DiffRight.IsSet())
548     Переходит к следующей итерации — continue;
551   Если (const TSharedPtr<FAsyncDetailViewDiff> Diff = LeftPanel.DiffRight.Get())
553     Объявляет — FSlateRect PrevLeftPropertyRect;
554     Объявляет — FSlateRect PrevRightPropertyRect;
556     Объявляет — TSharedPtr<FDetailTreeNode> LastSeenRightDetailsNode;
557     Объявляет — TSharedPtr<FDetailTreeNode> LastSeenLeftDetailsNode;
559     Вызывает Diff->ForEachRow([&](const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode, int32, int32)->ETreeTraverseControl { const bool bShouldHighlightRow = GetShouldHighlightRow.Execute(DiffNode); const FLinearColor Color = GetRowHighlightColor.Execute(DiffNode); FSlateRect LeftPropertyRect; if (const TSharedPtr<FDetailTreeNode> LeftDetailNode = DiffNode->ValueA.Pin()) { LastSeenLeftDetailsNode = LeftDetailNode; // if the other tree doesn't have a matching node, treat this and all it's children as a single group const bool bIncludeChildren = !DiffNode->ValueB.IsValid(); LeftPropertyRect = LeftPanel.DetailsView->GetPaintSpacePropertyBounds(LeftDetailNode.ToSharedRef(), bIncludeChildren); } if (!LeftPropertyRect.IsValid() && PrevLeftPropertyRect.IsValid()) { LeftPropertyRect = PrevLeftPropertyRect; LeftPropertyRect.Top = LeftPropertyRect.Bottom; } if (LeftPropertyRect.IsValid() && bShouldHighlightRow) { if (!LeftPanel.ShouldIgnoreRow.Execute(DiffNode->ValueA)) { RowHighlights.Add(LeftPropertyRect, Color); } } const int32 RightIndex = LeftIndex + 1; FSlateRect RightPropertyRect; if (Panels.IsValidIndex(RightIndex)) { const FPanel& RightPanel = Panels[RightIndex]; if (const TSharedPtr<FDetailTreeNode> RightDetailNode = DiffNode->ValueB.Pin()) { LastSeenRightDetailsNode = RightDetailNode; // if the other tree doesn't have a matching node, treat this and all it's children as a single group const bool bIncludeChildren = !DiffNode->ValueA.IsValid(); RightPropertyRect = RightPanel.DetailsView->GetPaintSpacePropertyBounds(RightDetailNode.ToSharedRef(), bIncludeChildren); } if (!RightPropertyRect.IsValid() && PrevRightPropertyRect.IsValid()) { RightPropertyRect = PrevRightPropertyRect; RightPropertyRect.Top = RightPropertyRect.Bottom; } if (RightPropertyRect.IsValid() && bShouldHighlightRow) { if (!RightPanel.ShouldIgnoreRow.Execute(DiffNode->ValueB)) { RowHighlights.Add(RightPropertyRect, Color); } } if (LeftPropertyRect.IsValid() && RightPropertyRect.IsValid() && bShouldHighlightRow) { if (!LeftPanel.ShouldIgnoreRow.Execute(DiffNode->ValueA) && !RightPanel.ShouldIgnoreRow.Execute(DiffNode->ValueB)) { FLinearColor FillColor = Color.Desaturate(.3f) * FLinearColor(0.053f,0.053f,0.053f); FillColor.A = 0.43f; const FLinearColor OutlineColor = Color; PaintPropertyConnector(OutDrawElements, MaxLayerId, LeftPropertyRect, RightPropertyRect, FillColor, OutlineColor); ++MaxLayerId; if (!RightPanel.IsReadonly.Get(true) && DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenLeftDetailsNode, LastSeenRightDetailsNode, DiffNode->DiffResult)) { PaintCopyPropertyButton(OutDrawElements, MaxLayerId, DiffNode, LeftPropertyRect, RightPropertyRect, EPropertyCopyDirection::CopyLeftToRight); } if (!LeftPanel.IsReadonly.Get(true) && DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenRightDetailsNode, LastSeenLeftDetailsNode, DiffNode->DiffResult)) { PaintCopyPropertyButton(OutDrawElements, MaxLayerId, DiffNode, LeftPropertyRect, RightPropertyRect, EPropertyCopyDirection::CopyRightToLeft); } ++MaxLayerId; } } } PrevLeftPropertyRect = MoveTemp(LeftPropertyRect); PrevRightPropertyRect = MoveTemp(RightPropertyRect); // only traverse children if both trees have them if (!DiffNode->ValueA.IsValid() || !DiffNode->ValueB.IsValid()) { return ETreeTraverseControl::SkipChildren; } return ETreeTraverseControl::Continue; })
649 Перебор — for (const auto& [PropertyRect, Color] : RowHighlights)
651   Объявляет — FLinearColor FillColor = Color.Desaturate(.3f) * FLinearColor(0.053f,0.053f,0.053f);
652   Записывает в FillColor.A значение 0.43f
654   Объявляет — FPaintGeometry Geometry( PropertyRect.GetTopLeft() + FVector2D{0.f,2.f}, PropertyRect.GetSize() - FVector2D{0.f,4.f}, 1.f );
660   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 8, // draw in front of background but behind text, buttons, etc Geometry, FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FillColor )
670 Возвращает MaxLayerId
```

<a id="sym-1081462"></a>

## SDetailsSplitter::OnPaint::__anonce88ef210502

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 560 · function

```
ETreeTraverseControl SDetailsSplitter::OnPaint::__anonce88ef210502(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode, int32, int32)
```

Лямбда AST · строки 560–645

```
559 Захват лямбды — [&]
561 Объявляет — const bool bShouldHighlightRow = GetShouldHighlightRow.Execute(DiffNode);
562 Объявляет — const FLinearColor Color = GetRowHighlightColor.Execute(DiffNode);
564 Объявляет — FSlateRect LeftPropertyRect;
565 Если (const TSharedPtr<FDetailTreeNode> LeftDetailNode = DiffNode->ValueA.Pin())
567   Записывает в LastSeenLeftDetailsNode значение LeftDetailNode
569   Объявляет — const bool bIncludeChildren = !DiffNode->ValueB.IsValid();
570   Записывает в LeftPropertyRect значение LeftPanel.DetailsView->GetPaintSpacePropertyBounds(LeftDetailNode.ToSharedRef(), bIncludeChildren)
572 Если (!LeftPropertyRect.IsValid() && PrevLeftPropertyRect.IsValid())
574   Записывает в LeftPropertyRect значение PrevLeftPropertyRect
575   Записывает в LeftPropertyRect.Top значение LeftPropertyRect.Bottom
577 Если (LeftPropertyRect.IsValid() && bShouldHighlightRow)
579   Если (!LeftPanel.ShouldIgnoreRow.Execute(DiffNode->ValueA))
581     Вызывает RowHighlights.Add(LeftPropertyRect, Color)
585 Объявляет — const int32 RightIndex = LeftIndex + 1;
586 Объявляет — FSlateRect RightPropertyRect;
587 Если (Panels.IsValidIndex(RightIndex))
589   Объявляет — const FPanel& RightPanel = Panels[RightIndex];
590   Если (const TSharedPtr<FDetailTreeNode> RightDetailNode = DiffNode->ValueB.Pin())
592     Записывает в LastSeenRightDetailsNode значение RightDetailNode
594     Объявляет — const bool bIncludeChildren = !DiffNode->ValueA.IsValid();
595     Записывает в RightPropertyRect значение RightPanel.DetailsView->GetPaintSpacePropertyBounds(RightDetailNode.ToSharedRef(), bIncludeChildren)
597   Если (!RightPropertyRect.IsValid() && PrevRightPropertyRect.IsValid())
599     Записывает в RightPropertyRect значение PrevRightPropertyRect
600     Записывает в RightPropertyRect.Top значение RightPropertyRect.Bottom
602   Если (RightPropertyRect.IsValid() && bShouldHighlightRow)
604     Если (!RightPanel.ShouldIgnoreRow.Execute(DiffNode->ValueB))
606       Вызывает RowHighlights.Add(RightPropertyRect, Color)
610   Если (LeftPropertyRect.IsValid() && RightPropertyRect.IsValid() && bShouldHighlightRow)
612     Если (!LeftPanel.ShouldIgnoreRow.Execute(DiffNode->ValueA) && !RightPanel.ShouldIgnoreRow.Execute(DiffNode->ValueB))
614       Объявляет — FLinearColor FillColor = Color.Desaturate(.3f) * FLinearColor(0.053f,0.053f,0.053f);
615       Записывает в FillColor.A значение 0.43f
617       Объявляет — const FLinearColor OutlineColor = Color;
618       Вызывает PaintPropertyConnector(OutDrawElements, MaxLayerId, LeftPropertyRect, RightPropertyRect, FillColor, OutlineColor)
619       Операция — ++MaxLayerId
621       Если (!RightPanel.IsReadonly.Get(true) && DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenLeftDetailsNode, LastSeenRightDetailsNode, DiffNode->DiffResult))
623         Вызывает PaintCopyPropertyButton(OutDrawElements, MaxLayerId, DiffNode, LeftPropertyRect, RightPropertyRect, EPropertyCopyDirection::CopyLeftToRight)
625       Если (!LeftPanel.IsReadonly.Get(true) && DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenRightDetailsNode, LastSeenLeftDetailsNode, DiffNode->DiffResult))
627         Вызывает PaintCopyPropertyButton(OutDrawElements, MaxLayerId, DiffNode, LeftPropertyRect, RightPropertyRect, EPropertyCopyDirection::CopyRightToLeft)
629       Операция — ++MaxLayerId
635 Записывает в PrevLeftPropertyRect значение MoveTemp(LeftPropertyRect)
636 Записывает в PrevRightPropertyRect значение MoveTemp(RightPropertyRect)
639 Если (!DiffNode->ValueA.IsValid() || !DiffNode->ValueB.IsValid())
641   Возвращает ETreeTraverseControl::SkipChildren
643 Возвращает ETreeTraverseControl::Continue
```

<a id="sym-1081463"></a>

## SDetailsSplitter::OnMouseMove

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 673 · function

```
FReply SDetailsSplitter::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 673–781

```
675 Записывает в HoveredCopyButton значение {}
676 Объявляет — const FVector2D MousePosition = MouseEvent.GetScreenSpacePosition();
678 Цикл — for (int32 LeftIndex = 0; LeftIndex < Panels.Num() - 1; ++LeftIndex)
680   Объявляет — const FPanel& LeftPanel = Panels[LeftIndex];
681   Если (!LeftPanel.DiffRight.IsSet())
683     Переходит к следующей итерации — continue;
687   Объявляет — const int32 RightIndex = LeftIndex + 1;
688   Объявляет — const FPanel& RightPanel = Panels[RightIndex];
689   Если (LeftPanel.IsReadonly.Get(true) && RightPanel.IsReadonly.Get(true))
691     Переходит к следующей итерации — continue;
693   Если (const TSharedPtr<FAsyncDetailViewDiff> Diff = LeftPanel.DiffRight.Get())
696     Объявляет — TSharedPtr<FDetailTreeNode> LastSeenRightDetailsNode;
697     Объявляет — TSharedPtr<FDetailTreeNode> LastSeenLeftDetailsNode;
698     Вызывает Diff->ForEachRow([&LastSeenLeftDetailsNode, &LastSeenRightDetailsNode, &LeftPanel, &RightPanel, &MousePosition, &HoveredCopyButton = HoveredCopyButton] (const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode, int32, int32)->ETreeTraverseControl { FSlateRect LeftPropertyRect; if (const TSharedPtr<FDetailTreeNode> LeftDetailNode = DiffNode->ValueA.Pin()) { LastSeenLeftDetailsNode = LeftDetailNode; const bool bIncludeChildren = !DiffNode->ValueB.IsValid(); LeftPropertyRect = LeftPanel.DetailsView->GetTickSpacePropertyBounds(LeftDetailNode.ToSharedRef(), bIncludeChildren); } FSlateRect RightPropertyRect; if (const TSharedPtr<FDetailTreeNode> RightDetailNode = DiffNode->ValueB.Pin()) { LastSeenRightDetailsNode = RightDetailNode; const bool bIncludeChildren = !DiffNode->ValueA.IsValid(); RightPropertyRect = RightPanel.DetailsView->GetTickSpacePropertyBounds(RightDetailNode.ToSharedRef(), bIncludeChildren); } if (DiffNode->DiffResult == ETreeDiffResult::Identical) { return ETreeTraverseControl::Continue; } if (LeftPropertyRect.IsValid() && !RightPanel.IsReadonly.Get(true)) { const FSlateRect CopyButtonZoneLeftToRight = FSlateRect( LeftPropertyRect.Right, LeftPropertyRect.Top, LeftPropertyRect.Right + 15.f, LeftPropertyRect.Bottom ); if (CopyButtonZoneLeftToRight.ContainsPoint(MousePosition)) { if (DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenLeftDetailsNode, LastSeenRightDetailsNode, DiffNode->DiffResult)) { HoveredCopyButton = { LastSeenLeftDetailsNode, LastSeenRightDetailsNode, DiffNode->DiffResult, EPropertyCopyDirection::CopyLeftToRight }; } return ETreeTraverseControl::Break; } } if (RightPropertyRect.IsValid() && !LeftPanel.IsReadonly.Get(true)) { const FSlateRect CopyButtonZoneRightToLeft = FSlateRect( RightPropertyRect.Left - 15.f, RightPropertyRect.Top, RightPropertyRect.Left, RightPropertyRect.Bottom ); if (CopyButtonZoneRightToLeft.ContainsPoint(MousePosition)) { if (DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenRightDetailsNode, LastSeenLeftDetailsNode, DiffNode->DiffResult)) { HoveredCopyButton = { LastSeenRightDetailsNode, LastSeenLeftDetailsNode, DiffNode->DiffResult, EPropertyCopyDirection::CopyRightToLeft }; } return ETreeTraverseControl::Break; } } return ETreeTraverseControl::Continue; })
774     Если (HoveredCopyButton.CopyDirection != EPropertyCopyDirection::Copy_None)
776       Выходит из ближайшего цикла или switch — break;
780 Возвращает SCompoundWidget::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1081464"></a>

## SDetailsSplitter::OnMouseMove::__anonce88ef210602

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 700 · function

```
ETreeTraverseControl SDetailsSplitter::OnMouseMove::__anonce88ef210602(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode, int32, int32)
```

Лямбда AST · строки 700–772

```
698 Захват лямбды — [&LastSeenLeftDetailsNode, &LastSeenRightDetailsNode, &LeftPanel, &RightPanel, &MousePosition, &HoveredCopyButton = HoveredCopyButton]
702 Объявляет — FSlateRect LeftPropertyRect;
703 Если (const TSharedPtr<FDetailTreeNode> LeftDetailNode = DiffNode->ValueA.Pin())
705   Записывает в LastSeenLeftDetailsNode значение LeftDetailNode
706   Объявляет — const bool bIncludeChildren = !DiffNode->ValueB.IsValid();
707   Записывает в LeftPropertyRect значение LeftPanel.DetailsView->GetTickSpacePropertyBounds(LeftDetailNode.ToSharedRef(), bIncludeChildren)
710 Объявляет — FSlateRect RightPropertyRect;
711 Если (const TSharedPtr<FDetailTreeNode> RightDetailNode = DiffNode->ValueB.Pin())
713   Записывает в LastSeenRightDetailsNode значение RightDetailNode
714   Объявляет — const bool bIncludeChildren = !DiffNode->ValueA.IsValid();
715   Записывает в RightPropertyRect значение RightPanel.DetailsView->GetTickSpacePropertyBounds(RightDetailNode.ToSharedRef(), bIncludeChildren)
718 Если (DiffNode->DiffResult == ETreeDiffResult::Identical)
720   Возвращает ETreeTraverseControl::Continue
723 Если (LeftPropertyRect.IsValid() && !RightPanel.IsReadonly.Get(true))
725   Объявляет — const FSlateRect CopyButtonZoneLeftToRight = FSlateRect( LeftPropertyRect.Right, LeftPropertyRect.Top, LeftPropertyRect.Right + 15.f, LeftPropertyRect.Bottom );
732   Если (CopyButtonZoneLeftToRight.ContainsPoint(MousePosition))
734     Если (DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenLeftDetailsNode, LastSeenRightDetailsNode, DiffNode->DiffResult))
736       Записывает в HoveredCopyButton значение { LastSeenLeftDetailsNode, LastSeenRightDetailsNode, DiffNode->DiffResult, EPropertyCopyDirection::CopyLeftToRight }
743     Возвращает ETreeTraverseControl::Break
747 Если (RightPropertyRect.IsValid() && !LeftPanel.IsReadonly.Get(true))
749   Объявляет — const FSlateRect CopyButtonZoneRightToLeft = FSlateRect( RightPropertyRect.Left - 15.f, RightPropertyRect.Top, RightPropertyRect.Left, RightPropertyRect.Bottom );
756   Если (CopyButtonZoneRightToLeft.ContainsPoint(MousePosition))
758     Если (DetailsSplitterHelpers::CanCopyPropertyValue(LastSeenRightDetailsNode, LastSeenLeftDetailsNode, DiffNode->DiffResult))
760       Записывает в HoveredCopyButton значение { LastSeenRightDetailsNode, LastSeenLeftDetailsNode, DiffNode->DiffResult, EPropertyCopyDirection::CopyRightToLeft }
767     Возвращает ETreeTraverseControl::Break
771 Возвращает ETreeTraverseControl::Continue
```

<a id="sym-1081465"></a>

## SDetailsSplitter::OnMouseLeave

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 783 · function

```
void SDetailsSplitter::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 783–787

```
785 Записывает в HoveredCopyButton значение {}
786 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1081466"></a>

## SDetailsSplitter::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 789 · function

```
FReply SDetailsSplitter::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 789–806

```
791 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
793   Возвращает FReply::Unhandled()
796 Если (HoveredCopyButton.CopyDirection == EPropertyCopyDirection::Copy_None)
798   Возвращает FReply::Unhandled()
801 Вызывает DetailsSplitterHelpers::CopyPropertyValue( HoveredCopyButton.SourceDetailsNode.Pin(), HoveredCopyButton.DestinationDetailsNode.Pin(), HoveredCopyButton.DiffResult)
805 Возвращает FReply::Handled()
```

<a id="sym-1081467"></a>

## SDetailsSplitter::PaintPropertyConnector

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 808 · function

```
void SDetailsSplitter::PaintPropertyConnector(FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & LeftPropertyRect,const FSlateRect & RightPropertyRect,const FLinearColor & FillColor,const FLinearColor & OutlineColor) const
```

AST · строки 808–937

```
811 Объявляет — FVector2D TopLeft = LeftPropertyRect.GetTopRight();
812 Объявляет — FVector2D BottomLeft = LeftPropertyRect.GetBottomRight();
814 Объявляет — FVector2D TopRight = RightPropertyRect.GetTopLeft();
815 Объявляет — FVector2D BottomRight = RightPropertyRect.GetBottomLeft();
818 Объявляет — constexpr float YPadding = 2.f;
819 Если (BottomLeft.Y - TopLeft.Y > YPadding * 2.f)
821   Обновляет BottomLeft.Y операцией -= с YPadding
822   Обновляет TopLeft.Y операцией += с YPadding
824 Если (BottomRight.Y - TopRight.Y > YPadding * 2.f)
826   Обновляет BottomRight.Y операцией -= с YPadding
827   Обновляет TopRight.Y операцией += с YPadding
831 Объявляет — TArray<FSlateVertex> FillVerts;
832 Объявляет — TArray<SlateIndex> FillIndices;
833 Объявляет — TArray<FVector2D> TopBoarderLine;
834 Объявляет — TArray<FVector2D> BottomBoarderLine;
836 Объявляет — auto AddVert = [&FillVerts, &FillIndices](const FVector2D& Position, const FColor& VertColor) { FillVerts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( FSlateRenderTransform(), FVector2f(Position), {0.f,0.f}, VertColor )); if (FillVerts.Num() >= 3) { FillIndices.Add(FillVerts.Num()-3); FillIndices.Add(FillVerts.Num()-2); FillIndices.Add(FillVerts.Num()-1); } };
853 Объявляет — constexpr float StepSize = 1.f / 30.f;
854 Объявляет — constexpr float InterpBoarder = .3f;
856 Вызывает FillVerts.Empty()
857 Вызывает FillIndices.Empty()
858 Вызывает TopBoarderLine.Empty()
859 Вызывает BottomBoarderLine.Empty()
861 Объявляет — float Alpha = 0.f;
862 Цикл с условием — while (true)
864   Объявляет — constexpr float Exp = 3.f;
865   Объявляет — const float TopAlpha = FMath::Clamp(Alpha, 0.f, 1.f);
866   Объявляет — const float BottomAlpha = FMath::Clamp(Alpha, 0.f, 1.f);
867   Объявляет — const double TopX = FMath::Lerp(TopLeft.X, TopRight.X, TopAlpha);
868   Объявляет — const double BottomX = FMath::Lerp(TopLeft.X, TopRight.X, BottomAlpha);
870   Объявляет — constexpr float InterpolationRange = 1.f - 2.f * InterpBoarder;
872   Объявляет — const float TopTransformedAlpha = FMath::Clamp((TopAlpha - InterpBoarder) / InterpolationRange, 0.f, 1.f);
873   Объявляет — const float BottomTransformedAlpha = FMath::Clamp((BottomAlpha - InterpBoarder) / InterpolationRange, 0.f, 1.f);
875   Объявляет — const double TopY = FMath::InterpEaseInOut(TopLeft.Y, TopRight.Y, TopTransformedAlpha, Exp);
876   Объявляет — const double BottomY = FMath::InterpEaseInOut(BottomLeft.Y, BottomRight.Y, BottomTransformedAlpha, Exp);
878   Объявляет — FLinearColor ColumnColor = FillColor;
879   Если (Alpha <= 0.5f)
881     Записывает в ColumnColor.A значение FMath::InterpEaseOut(FillColor.A, 1.f, Alpha * 2.f, 2.f)
883   Иначе
885     Записывает в ColumnColor.A значение FMath::InterpEaseIn( 1.f,FillColor.A, (Alpha - 0.5f) * 2.f, 2.f)
888   Вызывает TopBoarderLine.Emplace(TopX,TopY)
889   Объявляет — FLinearColor TopColor = ColumnColor.Desaturate(0.5f);
890   Вызывает AddVert(TopBoarderLine.Last(), TopColor.ToFColorSRGB())
892   Вызывает BottomBoarderLine.Emplace(BottomX,BottomY)
893   Объявляет — FLinearColor BottomColor = ColumnColor;
894   Вызывает AddVert(BottomBoarderLine.Last(), BottomColor.ToFColorSRGB())
896   Если (Alpha >= 1.f)
898     Выходит из ближайшего цикла или switch — break;
900   Записывает в Alpha значение FMath::Clamp(Alpha + StepSize, 0.f, 1.f)
903 Объявляет — const FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*FAppStyle::GetBrush("WhiteBrush"));
904 Вызывает FSlateDrawElement::MakeCustomVerts( OutDrawElements, LayerId, ResourceHandle, FillVerts, FillIndices, nullptr, 0, 0, ESlateDrawEffect::None )
916 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, FPaintGeometry(), TopBoarderLine, ESlateDrawEffect::None, OutlineColor, true, 0.5f )
927 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, FPaintGeometry(), BottomBoarderLine, ESlateDrawEffect::None, OutlineColor, true, 0.5f )
```

<a id="sym-1081468"></a>

## SDetailsSplitter::PaintPropertyConnector::__anonce88ef210702

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 837 · function

```
SDetailsSplitter::PaintPropertyConnector::__anonce88ef210702(const FVector2D& Position, const FColor& VertColor)
```

Лямбда AST · строки 837–850

```
836 Захват лямбды — [&FillVerts, &FillIndices]
838 Вызывает FillVerts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( FSlateRenderTransform(), FVector2f(Position), {0.f,0.f}, VertColor ))
844 Если (FillVerts.Num() >= 3)
846   Вызывает FillIndices.Add(FillVerts.Num()-3)
847   Вызывает FillIndices.Add(FillVerts.Num()-2)
848   Вызывает FillIndices.Add(FillVerts.Num()-1)
```

<a id="sym-1081469"></a>

## SDetailsSplitter::PaintCopyPropertyButton

Source/Editor/PropertyEditor/Private/SDetailsSplitter.cpp, строка 939 · function

```
void SDetailsSplitter::PaintCopyPropertyButton(FSlateWindowElementList & OutDrawElements,int32 LayerId,const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode,const FSlateRect & LeftPropertyRect,const FSlateRect & RightPropertyRect,EPropertyCopyDirection CopyDirection) const
```

AST · строки 939–1003

```
942 Объявляет — constexpr float ButtonScale = 15.f;
943 Объявляет — FPaintGeometry Geometry;
944 Объявляет — const FSlateBrush* Brush = nullptr;
945 Объявляет — FLinearColor ButtonColor = FStyleColors::Foreground.GetSpecifiedColor();
946 Выбор ветви — switch (CopyDirection)
948   Ветка EPropertyCopyDirection::CopyLeftToRight
949     Если (LeftPropertyRect.GetSize().Y < UE_SMALL_NUMBER)
952       Завершает вызов без значения
954     Записывает в Geometry значение FPaintGeometry( FVector2D(LeftPropertyRect.Right, LeftPropertyRect.GetCenter().Y - 0.5f * ButtonScale), FVector2D(ButtonScale), 1.f )
959     Записывает в Brush значение FAppStyle::GetBrush("BlueprintDif.CopyPropertyRight")
961     Если (HoveredCopyButton.CopyDirection == EPropertyCopyDirection::CopyLeftToRight)
963       Если (HoveredCopyButton.SourceDetailsNode == DiffNode->ValueA)
965         Записывает в ButtonColor значение FStyleColors::ForegroundHover.GetSpecifiedColor()
968     Выходит из ближайшего цикла или switch — break;
969   Ветка EPropertyCopyDirection::CopyRightToLeft
970     Если (RightPropertyRect.GetSize().Y < UE_SMALL_NUMBER)
973       Завершает вызов без значения
975     Записывает в Geometry значение FPaintGeometry( FVector2D(RightPropertyRect.Left - ButtonScale, RightPropertyRect.GetCenter().Y - 0.5f * ButtonScale), FVector2D(ButtonScale), 1.f )
980     Записывает в Brush значение FAppStyle::GetBrush("BlueprintDif.CopyPropertyLeft")
982     Если (HoveredCopyButton.CopyDirection == EPropertyCopyDirection::CopyRightToLeft)
984       Если (HoveredCopyButton.SourceDetailsNode == DiffNode->ValueB)
986         Записывает в ButtonColor значение FStyleColors::ForegroundHover.GetSpecifiedColor()
989     Выходит из ближайшего цикла или switch — break;
990   Ветка default
991     Завершает вызов без значения
995 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, // draw in front of background but behind text, buttons, etc Geometry, Brush, ESlateDrawEffect::None, ButtonColor )
```

<a id="sym-1081470"></a>

## SDetailsView::~SDetailsView

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 52 · function

```
SDetailsView::~SDetailsView()
```

AST · строки 52–61

```
54 Объявляет — const FRootPropertyNodeList& RootNodes = GetRootNodes();
55 Перебор — for(const TSharedPtr<FComplexPropertyNode>& RootNode : RootNodes)
57   Вызывает SaveExpandedItems(RootNode.ToSharedRef())
60 Вызывает FEditorDelegates::PostUndoRedo.Remove(PostUndoRedoDelegateHandle)
```

<a id="sym-1081471"></a>

## SDetailsView::Construct

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 68 · function

```
void SDetailsView::Construct(const FArguments & InArgs,const FDetailsViewArgs & InDetailsViewArgs)
```

AST · строки 68–519

```
70 Записывает в DetailsViewArgs значение InDetailsViewArgs
71 Записывает в DetailsNameWidgetOverrideCustomization значение DetailsViewArgs.DetailsNameWidgetOverrideCustomization
73 Вызывает BindCommands()
75 Объявляет — const FDetailsViewConfig* ViewConfig = GetConstViewConfig();
76 Если (ViewConfig != nullptr)
78   Если (ViewConfig->ValueColumnWidth != 0 && ViewConfig->ValueColumnWidth != DetailsViewArgs.ColumnWidth)
80     Записывает в DetailsViewArgs.ColumnWidth значение ViewConfig->ValueColumnWidth
83   Если (DetailsViewArgs.bShowSectionSelector)
85     Записывает в DetailsViewArgs.bShowSectionSelector значение ViewConfig->bShowSections
88   Записывает в CurrentFilter.bShowFavoritesCategory значение ViewConfig->bShowFavoritesCategory
91 Записывает в CurrentFilter.bShowLooseProperties значение InDetailsViewArgs.bShowLooseProperties
92 Записывает в CurrentFilter.bShowHeaders значение InDetailsViewArgs.bShowHeaders
93 Записывает в CurrentFilter.ShouldForceHideProperty значение InDetailsViewArgs.ShouldForceHideProperty
95 Если (DetailsViewArgs.InitialSections.Num() > 0)
97   Записывает в CurrentFilter.VisibleSections значение DetailsViewArgs.InitialSections
99 Если (DetailsViewArgs.InitialCategories.Num() > 0)
101   Записывает в CurrentFilter.VisibleCategories значение DetailsViewArgs.InitialCategories
104 Вызывает ColumnSizeData.SetValueColumnWidth(DetailsViewArgs.ColumnWidth)
105 Вызывает ColumnSizeData.SetRightColumnMinWidth(DetailsViewArgs.RightColumnMinWidth)
107 Вызывает SetObjectFilter(InDetailsViewArgs.ObjectFilter)
108 Вызывает SetClassViewerFilters(InDetailsViewArgs.ClassViewerFilters)
110 Записывает в bViewingClassDefaultObject значение false
111 Записывает в bIsRefreshing значение false
113 Записывает в PropertyUtilities значение MakeShareable( new FPropertyDetailsUtilities( *this ) )
114 Записывает в PropertyGenerationUtilities значение MakeShareable( new FDetailsViewPropertyGenerationUtilities(*this) )
116 Записывает в PostUndoRedoDelegateHandle значение FEditorDelegates::PostUndoRedo.AddSP(this, &SDetailsView::OnPostUndoRedo)
122 Объявляет — const TSharedRef<SScrollBar> ExternalScrollbar = InDetailsViewArgs.ExternalScrollbar ? InDetailsViewArgs.ExternalScrollbar.ToSharedRef() : SNew(SScrollBar);
123 Вызывает ExternalScrollbar->SetVisibility( TAttribute<EVisibility>( this, &SDetailsView::GetScrollBarVisibility ) )
125 Объявляет — FMenuBuilder DetailViewOptions(true, InternalCommands, InDetailsViewArgs.OptionsExtender);
126 Объявляет — const bool bDisplayShowSectionHeadingText = InDetailsViewArgs.OptionsExtender.IsValid() && (InDetailsViewArgs.OptionsExtender->NumExtensions() > 0);
127 Вызывает DetailViewOptions.BeginSection("DetailsViewShowOptions", (bDisplayShowSectionHeadingText ? LOCTEXT("ShowSectionHeading", "Show") : FText::GetEmpty()))
129 Если (DetailsViewArgs.bShowModifiedPropertiesOption)
131   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyModified", "Show Only Modified Properties"), LOCTEXT("ShowOnlyModified_ToolTip", "Displays only properties which have been changed from their default"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDetailsView::OnShowOnlyModifiedClicked ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDetailsView::IsShowOnlyModifiedChecked ) ), NAME_None, EUserInterfaceActionType::Check )
145 Если (DetailsViewArgs.bShowCustomFilterOption)
147   Объявляет — TAttribute<FText> CustomFilterLabelDelegate;
148   Вызывает CustomFilterLabelDelegate.BindRaw(this, &SDetailsView::GetCustomFilterLabel)
149   Вызывает DetailViewOptions.AddMenuEntry( CustomFilterLabelDelegate, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnCustomFilterClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsCustomFilterChecked) ), NAME_None, EUserInterfaceActionType::Check )
163 Если (DetailsViewArgs.bShowDifferingPropertiesOption)
165   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyDiffering", "Show Only Differing Properties"), LOCTEXT("ShowOnlyDiffering_ToolTip", "Displays only properties in this instance which have been changed or added from the instance being compared"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnShowOnlyAllowedClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsShowOnlyAllowedChecked) ), NAME_None, EUserInterfaceActionType::Check )
179 Если (DetailsViewArgs.bShowKeyablePropertiesOption)
181   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyKeyable", "Show Only Keyable Properties"), LOCTEXT("ShowOnlyKeyable_ToolTip", "Displays only properties which are keyable"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnShowKeyableClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsShowKeyableChecked) ), NAME_None, EUserInterfaceActionType::Check )
195 Если (DetailsViewArgs.bShowAnimatedPropertiesOption)
197   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowAnimated", "Show Only Animated Properties"), LOCTEXT("ShowAnimated_ToolTip", "Displays only properties which are animated (have tracks)"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnShowAnimatedClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsShowAnimatedChecked) ), NAME_None, EUserInterfaceActionType::Check )
211 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowAllAdvanced", "Show All Advanced Details"), LOCTEXT("ShowAllAdvanced_ToolTip", "Shows all advanced detail sections in each category"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDetailsView::OnShowAllAdvancedClicked ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDetailsView::IsShowAllAdvancedChecked ) ), NAME_None, EUserInterfaceActionType::Check )
224 Если (DetailsViewArgs.bShowHiddenPropertiesWhilePlayingOption)
226   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowHiddenPropertiesWhilePlaying", "Show Hidden Properties while Playing"), LOCTEXT("ShowHiddenPropertiesWhilePlaying_ToolTip", "When Playing or Simulating, shows all properties (even non-visible and non-editable properties), if the object belongs to a simulating world.  This is useful for debugging."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnShowHiddenPropertiesWhilePlayingClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsShowHiddenPropertiesWhilePlayingChecked) ), NAME_None, EUserInterfaceActionType::Check )
240 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowAllChildrenIfCategoryMatches", "Show Child On Category Match"), LOCTEXT("ShowAllChildrenIfCategoryMatches_ToolTip", "Shows children if their category matches the search criteria"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDetailsView::OnShowAllChildrenIfCategoryMatchesClicked ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDetailsView::IsShowAllChildrenIfCategoryMatchesChecked ) ), NAME_None, EUserInterfaceActionType::Check )
253 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowSections", "Show Sections"), LOCTEXT("ShowSections_ToolTip", "Shows the sections list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnShowSectionsClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsShowSectionsChecked) ), NAME_None, EUserInterfaceActionType::Check )
266 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowHelperSections", "Show Helper Sections"), LOCTEXT("ShowHelperSectionsToolTip", "Specifies whether helper sections like Favorites, Modified are shown in the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDetailsView::OnShowHelperSectionsClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDetailsView::IsShowHelperSectionsChecked) ), NAME_None, EUserInterfaceActionType::Check )
279 Вызывает DetailViewOptions.EndSection()
280 Вызывает DetailViewOptions.BeginSection("DetailsViewCategories")
283 Вызывает DetailViewOptions.AddMenuEntry(FPropertyEditorCommands::Get().CollapseAll)
284 Вызывает DetailViewOptions.AddMenuEntry(FPropertyEditorCommands::Get().ExpandAll)
286 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
288 Вызывает DetailViewOptions.EndSection()
291 Вызывает SAssignNew(NameArea, SDetailNameArea, &SelectedObjects) // the name area is only for actors .Visibility(this, &SDetailsView::GetActorNameAreaVisibility) .OnLockButtonClicked(this, &SDetailsView::OnLockButtonClicked) .IsLocked(this, &SDetailsView::IsLocked) .ShowLockButton(DetailsViewArgs.bLockable) .ShowObjectLabel(DetailsViewArgs.bShowObjectLabel) // only show the selection tip if we're not selecting objects .SelectionTip(!DetailsViewArgs.bHideSelectionTip)
301 Если ( !DetailsViewArgs.bCustomNameAreaLocation )
303   Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ NameArea.ToSharedRef() ]
311 Объявляет — TSharedRef<SHorizontalBox> FilterRowHBox = SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding(6.f) .FillWidth(1.0f) [ // Create the search box SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchDetailsHint", "Search")) .OnTextChanged(this, &SDetailsView::OnFilterTextChanged) .OnTextCommitted(this, &SDetailsView::OnFilterTextCommitted) .AddMetaData<FTagMetaData>(TEXT("Details.Search")) ];
326 Операция — FilterRowHBox->AddSlot() .Padding(0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ // Create the property matrix button SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SDetailsView::OnOpenRawPropertyEditorClicked) .IsEnabled(this, &SDetailsView::CanOpenRawPropertyEditor) .Visibility(this, &SDetailsView::CanShowRawPropertyEditorButton, DetailsViewArgs.bShowPropertyMatrixButton) .ToolTipText(LOCTEXT("RawPropertyEditorButtonLabel", "Edit Selection in Property Matrix")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("DetailsView.EditRawProperties")) ] ]
347 Если (DetailsViewArgs.bAllowFavoriteSystem)
349   Операция — FilterRowHBox->AddSlot() .Padding(0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ // Create the toggle favorites button SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SDetailsView::OnToggleFavoritesClicked) .ToolTipText(LOCTEXT("ToggleFavorites", "Toggle Favorites")) .AddMetaData<FTagMetaData>(TEXT("Details.ToggleFavorites")) [ SNew(SImage) .ColorAndOpacity(this, &SDetailsView::GetToggleFavoritesColor) .Image(FAppStyle::Get().GetBrush("Icons.Star")) ] ]
369 Если (DetailsViewArgs.bShowOptions)
371   Объявляет — TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground());
376   Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>(this, &SDetailsView::GetViewOptionsBadgeIcon))
378   Операция — FilterRowHBox->AddSlot() .Padding(0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew( SComboButton ) .HasDownArrow(false) .ContentPadding(0.0f) .ForegroundColor( FSlateColor::UseForeground() ) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ DetailViewOptions.MakeWidget() ] .ButtonContent() [ FilterImage.ToSharedRef() ] ]
401 Объявляет — TSharedRef<SVerticalBox> FilterRowVBox = SNew(SVerticalBox) .Visibility( this, &SDetailsView::GetFilterBoxVisibility ) + SVerticalBox::Slot() .AutoHeight() [ FilterRowHBox ];
409 Операция — FilterRowVBox->AddSlot() .Padding(8.0f, 2.0f, 8.0f, 7.0f) .AutoHeight() [ SAssignNew(SectionSelectorBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4.0f,4.0f)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SectionView"))) ]
419 Вызывает RebuildSectionSelector()
421 Записывает в FilterRow значение FilterRowVBox
423 Если ( !DetailsViewArgs.bCustomFilterAreaLocation )
425   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ FilterRow.ToSharedRef() ] ]
436 Операция — VerticalBox->AddSlot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Visibility(DetailsViewArgs.ScrollbarAlignment == HAlign_Left ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(16.0f) [ ExternalScrollbar ] ] +SHorizontalBox::Slot() [ SNew(SBorder) .Padding_Lambda([this] { if (DisplayManager.IsValid()) { return DisplayManager->GetTablePadding(); } static const FMargin Margin{0}; return Margin; }) .BorderImage_Lambda([this] { static const FSlateBrush* Background = FAppStyle::GetBrush("DetailsView.GridLine"); static const FSlateBrush* Panel = FAppStyle::GetBrush("Brushes.Panel"); return RootPropertyNodes.Num() == 0 ? Panel : Background; }) .Visibility(this, &SDetailsView::GetTreeVisibility) [ ConstructTreeView(ExternalScrollbar) ] ] ] + SOverlay::Slot() .HAlign(DetailsViewArgs.ScrollbarAlignment) [ SNew(SBox) .Visibility(DetailsViewArgs.ScrollbarAlignment == HAlign_Left ? EVisibility::Collapsed : EVisibility::Visible) .WidthOverride(16.0f) [ ExternalScrollbar ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .Padding(2.0f, 24.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("AllItemsFiltered", "All results have been filtered.\nTry changing your active filters above.")) .AutoWrapText(true) .Justification(ETextJustify::Center) .Visibility_Lambda([this]() { return ((this->GetFilterBoxVisibility() == EVisibility::Visible) && !this->CurrentFilter.IsEmptyFilter() && RootTreeNodes.Num() == 0) ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) ] + SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::GetBrush("Searching.SearchActiveBorder")) .Visibility_Lambda([this]() { return (this->GetFilterBoxVisibility() == EVisibility::Visible) && this->HasActiveSearch() ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) ] + SOverlay::Slot() [ SAssignNew(ExternalOverlayContainer, SBox) .Visibility(DisplayManager.IsValid() && DisplayManager->SupportsDetailTreeOverlay() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed) .Content() [ DisplayManager.IsValid() && DisplayManager->SupportsDetailTreeOverlay() ? DisplayManager->ConstructDetailTreeOverlay() : SNullWidget::NullWidget ] ] ]
515 Операция — ChildSlot [ VerticalBox ]
```

<a id="sym-1081472"></a>

## SDetailsView::Construct::__anon024110450102

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 459 · function

```
SDetailsView::Construct::__anon024110450102
```

Лямбда AST · строки 459–466

```
458 Захват лямбды — [this]
460 Если (DisplayManager.IsValid())
462   Возвращает DisplayManager->GetTablePadding()
464 Объявляет — static const FMargin Margin{0};
465 Возвращает Margin
```

<a id="sym-1081473"></a>

## SDetailsView::Construct::__anon024110450202

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 468 · function

```
SDetailsView::Construct::__anon024110450202
```

Лямбда AST · строки 468–473

```
467 Захват лямбды — [this]
469 Объявляет — static const FSlateBrush* Background = FAppStyle::GetBrush("DetailsView.GridLine");
470 Объявляет — static const FSlateBrush* Panel = FAppStyle::GetBrush("Brushes.Panel");
472 Возвращает RootPropertyNodes.Num() == 0 ? Panel : Background
```

<a id="sym-1081474"></a>

## SDetailsView::Construct::__anon024110450302

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 496 · function

```
SDetailsView::Construct::__anon024110450302()
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — [this]
496 Возвращает ((this->GetFilterBoxVisibility() == EVisibility::Visible) && !this->CurrentFilter.IsEmptyFilter() && RootTreeNodes.Num() == 0) ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1081475"></a>

## SDetailsView::Construct::__anon024110450402

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 502 · function

```
SDetailsView::Construct::__anon024110450402()
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — [this]
502 Возвращает (this->GetFilterBoxVisibility() == EVisibility::Visible) && this->HasActiveSearch() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1081476"></a>

## SDetailsView::ConstructTreeView

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 521 · function

```
TSharedRef<SDetailTree> SDetailsView::ConstructTreeView(const TSharedRef<SScrollBar> & ScrollBar)
```

AST · строки 521–538

```
523 Вызывает check( !DetailTree.IsValid() || DetailTree.IsUnique() )
525 Возвращает SAssignNew(DetailTree, SDetailTree) .Visibility(this, &SDetailsView::GetTreeVisibility) .TreeItemsSource(&RootTreeNodes) .OnGetChildren(this, &SDetailsView::OnGetChildrenForDetailTree) .OnSetExpansionRecursive(this, &SDetailsView::SetNodeExpansionStateRecursive) .OnGenerateRow(this, &SDetailsView::OnGenerateRowForDetailTree) .OnRowReleased(this, &SDetailsView::OnRowReleasedForDetailTree) .OnExpansionChanged(this, &SDetailsView::OnItemExpansionChanged) .SelectionMode(ESelectionMode::None) .HandleDirectionalNavigation(false) .AllowOverscroll(DetailsViewArgs.bShowScrollBar ? EAllowOverscroll::Yes : EAllowOverscroll::No) .ExternalScrollbar(ScrollBar)
```

<a id="sym-1081477"></a>

## SDetailsView::CanOpenRawPropertyEditor

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 540 · function

```
bool SDetailsView::CanOpenRawPropertyEditor() const
```

AST · строки 540–543

```
542 Возвращает SelectedObjects.Num() > 0 && IsPropertyEditingEnabled()
```

<a id="sym-1081478"></a>

## SDetailsView::CanShowRawPropertyEditorButton

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 545 · function

```
EVisibility SDetailsView::CanShowRawPropertyEditorButton(const bool bAllowedByDetailsViewArgs) const
```

AST · строки 545–563

```
547 Объявляет — auto SelectionContainsNonActors = [this]() -> bool { for (const TWeakObjectPtr<UObject> Object : SelectedObjects) { if (Object.IsValid() && !Object->IsA<AActor>() && !Object->IsA<UActorComponent>()) { return true; } } return false; };
559 Объявляет — const FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
560 Объявляет — const bool bShowPropertyMatrixOverride = PropertyModule.GetCanUsePropertyMatrix();
561 Возвращает (DetailsViewArgs.bShowPropertyMatrixButton && bShowPropertyMatrixOverride && (PropertyModule.CVarAllowPropertyMatrixForNonActors.GetValueOnAnyThread() || !SelectionContainsNonActors())) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1081479"></a>

## SDetailsView::CanShowRawPropertyEditorButton::__anon024110450502

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 548 · function

```
bool SDetailsView::CanShowRawPropertyEditorButton::__anon024110450502()
```

Лямбда AST · строки 548–557

```
547 Захват лямбды — [this]
549 Перебор — for (const TWeakObjectPtr<UObject> Object : SelectedObjects)
551   Если (Object.IsValid() && !Object->IsA<AActor>() && !Object->IsA<UActorComponent>())
553     Возвращает true
556 Возвращает false
```

<a id="sym-1081480"></a>

## SDetailsView::OnOpenRawPropertyEditorClicked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 565 · function

```
FReply SDetailsView::OnOpenRawPropertyEditorClicked()
```

AST · строки 565–571

```
567 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
568 Вызывает PropertyEditorModule.CreatePropertyEditorToolkit(TSharedPtr<IToolkitHost>(), SelectedObjects )
570 Возвращает FReply::Handled()
```

<a id="sym-1081481"></a>

## SDetailsView::GetActorNameAreaVisibility

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 573 · function

```
EVisibility SDetailsView::GetActorNameAreaVisibility() const
```

AST · строки 573–577

```
575 Объявляет — const bool bVisible = DetailsViewArgs.NameAreaSettings != FDetailsViewArgs::HideNameArea && !bViewingClassDefaultObject;
576 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1081482"></a>

## SDetailsView::ForceRefresh

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 579 · function

```
void SDetailsView::ForceRefresh()
```

AST · строки 579–602

```
581 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SDetailsView::ForceRefresh")
583 Вызывает ClearPendingRefreshTimer()
585 Объявляет — TArray<UObject*> NewObjectList;
586 Вызывает NewObjectList.Reserve(UnfilteredSelectedObjects.Num())
587 Объявляет — TArray<TWeakObjectPtr<UObject>> ValidSelectedObjects;
588 Вызывает ValidSelectedObjects.Reserve(UnfilteredSelectedObjects.Num())
590 Перебор — for (const TWeakObjectPtr<UObject>& Object : UnfilteredSelectedObjects)
592   Если (Object.IsValid())
594     Вызывает ValidSelectedObjects.Add(Object)
595     Вызывает NewObjectList.Add(Object.Get())
599 Записывает в UnfilteredSelectedObjects значение MoveTemp(ValidSelectedObjects)
601 Вызывает SetObjectArrayPrivate(NewObjectList)
```

<a id="sym-1081483"></a>

## SDetailsView::MoveScrollOffset

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 604 · function

```
void SDetailsView::MoveScrollOffset(int32 DeltaOffset)
```

AST · строки 604–607

```
606 Вызывает DetailTree->AddScrollOffset((float)DeltaOffset)
```

<a id="sym-1081484"></a>

## SDetailsView::SetObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 609 · function

```
void SDetailsView::SetObjects(const TArray<UObject * > & InObjects,bool bForceRefresh,bool bOverrideLock)
```

AST · строки 609–629

```
611 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SDetailsView::SetObjects")
612 Если (!IsLocked() || bOverrideLock)
614   Если ( bForceRefresh || ShouldSetNewObjects(InObjects) )
617     Вызывает UnfilteredSelectedObjects.Empty(InObjects.Num())
618     Перебор — for (UObject* InObject : InObjects)
620       Если (InObject)
622         Вызывает UnfilteredSelectedObjects.Add(InObject)
626     Вызывает SetObjectArrayPrivate(InObjects)
```

<a id="sym-1081485"></a>

## SDetailsView::SetObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 631 · function

```
void SDetailsView::SetObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects,bool bForceRefresh,bool bOverrideLock)
```

AST · строки 631–644

```
633 Объявляет — TArray<UObject*> SourceObjects;
634 Вызывает SourceObjects.Reserve(InObjects.Num())
635 Перебор — for (const TWeakObjectPtr<UObject>& Object : InObjects)
637   Если (Object.IsValid())
639     Вызывает SourceObjects.Add(Object.Get())
643 Вызывает SetObjects(SourceObjects, bForceRefresh, bOverrideLock)
```

<a id="sym-1081486"></a>

## SDetailsView::SetObject

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 646 · function

```
void SDetailsView::SetObject(UObject * InObject,bool bForceRefresh)
```

AST · строки 646–654

```
648 Объявляет — TArray<UObject*> SourceObjects;
649 Вызывает SourceObjects.Reserve(1)
651 Вызывает SourceObjects.Add(InObject)
653 Вызывает SetObjects(SourceObjects, bForceRefresh)
```

<a id="sym-1081487"></a>

## SDetailsView::RemoveInvalidObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 656 · function

```
void SDetailsView::RemoveInvalidObjects()
```

Передаёт управление ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает ForceRefresh()
```

<a id="sym-1081488"></a>

## SDetailsView::SetObjectPackageOverrides

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 661 · function

```
void SDetailsView::SetObjectPackageOverrides(const TMap<TWeakObjectPtr<UObject>,TWeakObjectPtr<UPackage>> & InMapping)
```

AST · строки 661–671

```
663 Перебор — for(TSharedPtr<FComplexPropertyNode>& ComplexRootNode : RootPropertyNodes)
665   Объявляет — FObjectPropertyNode* RootNode = ComplexRootNode->AsObjectNode();
666   Если (RootNode)
668     Вызывает RootNode->SetObjectPackageOverrides(InMapping)
```

<a id="sym-1081489"></a>

## SDetailsView::SetRootObjectCustomizationInstance

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 673 · function

```
void SDetailsView::SetRootObjectCustomizationInstance(TSharedPtr<IDetailRootObjectCustomization> InRootObjectCustomization)
```

AST · строки 673–677

```
675 Записывает в RootObjectCustomization значение InRootObjectCustomization
676 Вызывает RerunCurrentFilter()
```

<a id="sym-1081490"></a>

## SDetailsView::SetObjectFilter

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 679 · function

```
void SDetailsView::SetObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InFilter)
```

AST · строки 679–693

```
681 Записывает в ObjectFilter значение InFilter
683 Если (!ObjectFilter.IsValid())
685   Записывает в ObjectFilter значение MakeShared<FDetailsViewDefaultObjectFilter>(!!DetailsViewArgs.bAllowMultipleTopLevelObjects)
688 Вызывает RefreshDisplayManager()
692 Вызывает DisplayManager->OnDetailsNeedsUpdate.BindSP(this, &SDetailsView::ForceRefresh)
```

<a id="sym-1081491"></a>

## SDetailsView::SetClassViewerFilters

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 695 · function

```
void SDetailsView::SetClassViewerFilters(const TArray<TSharedRef<class IClassViewerFilter>> & InFilters)
```

Выполняет присваивание ClassViewerFilters из InFilters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 695–698

```
697 Записывает в ClassViewerFilters значение InFilters
```

<a id="sym-1081492"></a>

## SDetailsView::ShouldSetNewObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 700 · function

```
bool SDetailsView::ShouldSetNewObjects(const TArray<UObject * > & InObjects) const
```

AST · строки 700–784

```
702 Объявляет — bool bShouldSetObjects = false;
704 Объявляет — const bool bHadBSPBrushSelected = SelectedActorInfo.bHaveBSPBrush;
705 Если ( bHadBSPBrushSelected == true )
708   Записывает в bShouldSetObjects значение true
710 Иначе
710   Если ( InObjects.Num() != GetNumObjects() )
713     Записывает в bShouldSetObjects значение true
715   Иначе
715     Если (InObjects.Num() == 0)
718       Записывает в bShouldSetObjects значение true
720     Иначе
723       Объявляет — TSet<UObject*> NewObjects;
724       Вызывает NewObjects.Append(InObjects)
726       Если (RootPropertyNodes.Num() > 1)
730         Цикл — for(int32 RootNodeIndex = 0; RootNodeIndex < RootPropertyNodes.Num(); ++RootNodeIndex)
732           Объявляет — FObjectPropertyNode* RootPropertyNode = RootPropertyNodes[RootNodeIndex]->AsObjectNode();
734           Если (RootPropertyNode && RootPropertyNode->GetNumObjects() > 0)
736             Если (!NewObjects.Contains(RootPropertyNode->GetUObject(0)))
738               Записывает в bShouldSetObjects значение true
739               Выходит из ближайшего цикла или switch — break;
742           Иначе
744             Записывает в bShouldSetObjects значение true
745             Выходит из ближайшего цикла или switch — break;
749       Иначе
751         Объявляет — FObjectPropertyNode* RootPropertyNode = RootPropertyNodes[0]->AsObjectNode();
752         Если ( RootPropertyNode )
754           Цикл — for(TPropObjectIterator Itor(RootPropertyNode->ObjectIterator()); Itor; ++Itor)
756             Объявляет — TWeakObjectPtr<UObject> Object = *Itor;
757             Если (Object.IsValid() && !NewObjects.Contains(Object.Get()))
760               Записывает в bShouldSetObjects значение true
761               Выходит из ближайшего цикла или switch — break;
763             Иначе
763               Если (!Object.IsValid())
766                 Записывает в bShouldSetObjects значение true
767                 Выходит из ближайшего цикла или switch — break;
771         Иначе
773           Записывает в bShouldSetObjects значение true
778 Если (!bShouldSetObjects && AssetSelectionUtils::IsAnySurfaceSelected(nullptr))
780   Записывает в bShouldSetObjects значение true
783 Возвращает bShouldSetObjects
```

<a id="sym-1081493"></a>

## SDetailsView::GetNumObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 786 · function

```
int32 SDetailsView::GetNumObjects() const
```

AST · строки 786–798

```
788 Если (RootPropertyNodes.Num() > 1)
790   Возвращает RootPropertyNodes.Num()
792 Иначе
792   Если ( RootPropertyNodes.Num() > 0 && RootPropertyNodes[0]->AsObjectNode())
794     Возвращает RootPropertyNodes[0]->AsObjectNode()->GetNumObjects()
797 Возвращает 0
```

<a id="sym-1081494"></a>

## SDetailsView::SetObjectArrayPrivate

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 800 · function

```
void SDetailsView::SetObjectArrayPrivate(const TArray<UObject * > & InObjects)
```

AST · строки 800–913

```
802 Если (bIsRefreshing)
805   Завершает вызов без значения
808 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsView::SetObjectArrayPrivate)
810 Объявляет — TGuardValue<bool> RefreshGuard(bIsRefreshing, true);
812 Объявляет — double StartTime = FPlatformTime::Seconds();
814 Объявляет — const TArray<FDetailsViewObjectRoot> Roots = ObjectFilter->FilterObjects(InObjects);
816 Вызывает UpdateStyleKey()
818 Вызывает PreSetObject(Roots.Num())
821 Объявляет — TArray<AActor*> SelectedRawActors;
823 Записывает в bViewingClassDefaultObject значение InObjects.Num() > 0 ? true : false
824 Объявляет — bool bOwnedByLockedLevel = false;
826 Вызывает check(RootPropertyNodes.Num() == Roots.Num())
828 Цикл — for(int32 RootIndex = 0; RootIndex < Roots.Num(); ++RootIndex)
830   Объявляет — const FDetailsViewObjectRoot& Root = Roots[RootIndex];
832   Объявляет — FObjectPropertyNode* RootNode = RootPropertyNodes[RootIndex]->AsObjectNode();
834   Перебор — for(const TWeakObjectPtr<UObject> Object : Root.Objects)
836     Если (Object.IsValid())
838       Обновляет bViewingClassDefaultObject операцией &= с Object->HasAnyFlags(RF_ClassDefaultObject)
840       Вызывает RootNode->AddObject(Object.Get())
842       Вызывает SelectedObjects.Add(Object)
843       Если (AActor* Actor = Cast<AActor>(Object.Get()))
845         Вызывает SelectedActors.Add(Actor)
846         Вызывает SelectedRawActors.Add(Actor)
852 Если (SelectedObjects.Num() == 0)
855   Записывает в bIsLocked значение false
859 Вызывает NameArea->Refresh(SelectedObjects, DetailsViewArgs.NameAreaSettings)
862 Записывает в SelectedActorInfo значение AssetSelectionUtils::BuildSelectedActorInfo(SelectedRawActors)
864 Вызывает PostSetObject(Roots)
868 Объявляет — FString Title;
870 Если (SelectedObjects.Num() == 0 )
872   Записывает в Title значение NSLOCTEXT("PropertyView", "NothingSelectedTitle", "Nothing selected").ToString()
874 Иначе
874   Если (Roots.Num() == 1 && RootPropertyNodes[0]->AsObjectNode()->GetNumObjects() == 1)
877     Объявляет — UObject* Object = RootPropertyNodes[0]->AsObjectNode()->GetUObject(0);
879     Объявляет — FString ObjectName;
880     Если ( Object && Object->GetClass()->GetDefaultObject() == Object )
882       Записывает в ObjectName значение Object->GetClass()->GetName()
884     Иначе
884       Если ( Object )
886         Записывает в ObjectName значение Object->GetName()
888         Объявляет — const AActor* Actor = Cast<const AActor >( Object );
889         Если ( Actor != nullptr)
892           Записывает в ObjectName значение Actor->GetActorLabel()
896     Записывает в Title значение ObjectName
898   Иначе
898     Если (Roots.Num() > 1)
900       Записывает в Title значение FText::Format(NSLOCTEXT("PropertyView", "MultipleToLevelObjectsSelectedFmt", "{0} selected"), Roots.Num()).ToString()
902     Иначе
904       Объявляет — FObjectPropertyNode* RootPropertyNode = RootPropertyNodes[0]->AsObjectNode();
905       Записывает в Title значение FText::Format( NSLOCTEXT("PropertyView", "MultipleSelected", "{0} ({1} selected)"), FText::FromString(RootPropertyNode->GetObjectBaseClass()->GetName()), RootPropertyNode->GetNumObjects() ).ToString()
908 Вызывает OnObjectArrayChanged.ExecuteIfBound(Title, InObjects)
910 Вызывает RebuildSectionSelector()
912 Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
```

<a id="sym-1081495"></a>

## SDetailsView::ReplaceObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 915 · function

```
void SDetailsView::ReplaceObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

AST · строки 915–949

```
917 Объявляет — TArray<UObject*> NewObjectList;
918 Вызывает NewObjectList.Reserve(UnfilteredSelectedObjects.Num())
919 Объявляет — TArray<TWeakObjectPtr<UObject>> NewUnfilteredSelectedObjects;
920 Вызывает NewUnfilteredSelectedObjects.Reserve(UnfilteredSelectedObjects.Num())
922 Объявляет — bool bNeedRefresh = false;
923 Перебор — for (const TWeakObjectPtr<UObject>& Object : UnfilteredSelectedObjects)
926   Объявляет — UObject* Replacement = OldToNewObjectMap.FindRef(Object.GetEvenIfUnreachable());
927   Если (Replacement)
929     Вызывает NewObjectList.Add(Replacement)
930     Вызывает NewUnfilteredSelectedObjects.Add(Replacement)
931     Записывает в bNeedRefresh значение true
933   Иначе
933     Если (Object.IsValid())
935       Вызывает NewObjectList.Add(Object.Get())
936       Вызывает NewUnfilteredSelectedObjects.Add(Object)
938     Иначе
940       Записывает в bNeedRefresh значение true
944 Если (bNeedRefresh)
946   Записывает в UnfilteredSelectedObjects значение MoveTemp(NewUnfilteredSelectedObjects)
947   Вызывает SetObjectArrayPrivate(NewObjectList)
```

<a id="sym-1081496"></a>

## SDetailsView::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 951 · function

```
void SDetailsView::RemoveDeletedObjects(const TArray<UObject * > & DeletedObjects)
```

AST · строки 951–972

```
953 Объявляет — TArray<UObject*> NewObjectList;
954 Вызывает NewObjectList.Reserve(UnfilteredSelectedObjects.Num())
955 Объявляет — TArray<TWeakObjectPtr<UObject>> NewUnfilteredSelectedObjects;
956 Вызывает NewUnfilteredSelectedObjects.Reserve(UnfilteredSelectedObjects.Num())
958 Перебор — for (const TWeakObjectPtr<UObject>& Object : UnfilteredSelectedObjects)
960   Если (Object.IsValid() && !DeletedObjects.Contains(Object.Get()))
962     Вызывает NewUnfilteredSelectedObjects.Add(Object)
963     Вызывает NewObjectList.Add(Object.Get())
967 Если (NewUnfilteredSelectedObjects.Num() != UnfilteredSelectedObjects.Num())
969   Записывает в UnfilteredSelectedObjects значение MoveTemp(NewUnfilteredSelectedObjects)
970   Вызывает SetObjectArrayPrivate(NewObjectList)
```

<a id="sym-1081497"></a>

## SDetailsView::PreSetObject

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 975 · function

```
void SDetailsView::PreSetObject(int32 InNewNumObjects)
```

AST · строки 975–1015

```
977 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsView::PreSetObject)
980 Перебор — for(TSharedPtr<FComplexPropertyNode>& RootNode : RootPropertyNodes)
982   Вызывает SaveExpandedItems(RootNode.ToSharedRef())
984   Вызывает RootNodesPendingKill.Add(RootNode)
985   Объявляет — FObjectPropertyNode* RootObjectNode = RootNode->AsObjectNode();
986   Вызывает RootObjectNode->RemoveAllObjects()
987   Вызывает RootObjectNode->ClearCachedReadAddresses(true)
988   Вызывает RootObjectNode->ClearObjectPackageOverrides()
991 Перебор — for(const FDetailLayoutData& Layout : DetailLayouts)
993   Объявляет — FRootPropertyNodeList& ExternalRootPropertyNodes = Layout.DetailLayout->GetExternalRootPropertyNodes();
994   Перебор — for (TSharedPtr<FComplexPropertyNode>& ExternalRootNode : ExternalRootPropertyNodes)
996     Если (ExternalRootNode.IsValid())
998       Вызывает SaveExpandedItems(ExternalRootNode.ToSharedRef())
1000       Вызывает ExternalRootNode->Disconnect()
1005 Вызывает RootPropertyNodes.Empty(InNewNumObjects)
1006 Вызывает ExpandedDetailNodes.Clear()
1008 Цикл — for (int32 NewRootIndex = 0; NewRootIndex < InNewNumObjects; ++NewRootIndex)
1010   Вызывает RootPropertyNodes.Add(MakeShareable(new FObjectPropertyNode))
1013 Вызывает SelectedActors.Empty()
1014 Вызывает SelectedObjects.Empty()
```

<a id="sym-1081498"></a>

## SDetailsView::PostSetObject

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1018 · function

```
void SDetailsView::PostSetObject(const TArray<FDetailsViewObjectRoot> & Roots)
```

AST · строки 1018–1088

```
1020 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsView::PostSetObject)
1022 Записывает в ColorPropertyNode значение nullptr
1026 Объявляет — bool bShowHiddenPropertiesWhilePlaying = false;
1027 Если (IsShowHiddenPropertiesWhilePlayingChecked())
1029   Цикл — for( int32 RootNodeIndex = 0; RootNodeIndex < RootPropertyNodes.Num(); ++RootNodeIndex )
1031     Объявляет — FObjectPropertyNode* RootPropertyNode = RootPropertyNodes[ RootNodeIndex ]->AsObjectNode();
1032     Если ( RootPropertyNode != nullptr )
1034       Объявляет — const int32 ObjectCount = RootPropertyNode->GetNumObjects();
1035       Цикл — for( int32 ObjectIndex = 0; ObjectIndex < ObjectCount; ++ObjectIndex )
1037         Объявляет — UObject* Object = RootPropertyNode->GetUObject( ObjectIndex );
1038         Если ( Object->GetOutermost()->HasAnyPackageFlags( PKG_PlayInEditor ) )
1040           Записывает в bShowHiddenPropertiesWhilePlaying значение true
1041           Выходит из ближайшего цикла или switch — break;
1048 Объявляет — FPropertyNodeInitParams InitParams;
1049 Записывает в InitParams.ParentNode значение nullptr
1050 Записывает в InitParams.Property значение nullptr
1051 Записывает в InitParams.ArrayOffset значение 0
1052 Записывает в InitParams.ArrayIndex значение INDEX_NONE
1053 Записывает в InitParams.bAllowChildren значение true
1054 Если (DisplayManager && DisplayManager->OverrideCreateCategoryNodes().IsSet())
1056   Записывает в InitParams.bCreateCategoryNodes значение DisplayManager->OverrideCreateCategoryNodes().GetValue()
1058 Записывает в InitParams.bForceHiddenPropertyVisibility значение FPropertySettings::Get().ShowHiddenProperties() || bShowHiddenPropertiesWhilePlaying || DetailsViewArgs.bForceHiddenPropertyVisibility
1062 Записывает в InitParams.bResolveInstanceDataObjects значение DetailsViewArgs.bResolveInstanceDataObjects.Get(UE::PropertyEditor::GPanelResolveInstanceDataObjectsDefault)
1064 Выбор ветви — switch ( DetailsViewArgs.DefaultsOnlyVisibility )
1066   Ветка EEditDefaultsOnlyNodeVisibility::Hide
1067     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение false
1068     Выходит из ближайшего цикла или switch — break;
1069   Ветка EEditDefaultsOnlyNodeVisibility::Show
1070     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение true
1071     Выходит из ближайшего цикла или switch — break;
1072   Ветка EEditDefaultsOnlyNodeVisibility::Automatic
1073     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение HasClassDefaultObject()
1074     Выходит из ближайшего цикла или switch — break;
1075   Ветка default
1076     Вызывает checkNoEntry()
1079 Перебор — for( TSharedPtr<FComplexPropertyNode>& ComplexRootNode : RootPropertyNodes )
1081   Объявляет — FObjectPropertyNode* RootPropertyNode = ComplexRootNode->AsObjectNode();
1083   Вызывает RootPropertyNode->InitNode( InitParams )
1086 Вызывает UpdatePropertyMapsWithItemExpansions()
1087 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081499"></a>

## SDetailsView::SetOnObjectArrayChanged

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1090 · function

```
void SDetailsView::SetOnObjectArrayChanged(FOnObjectArrayChanged OnObjectArrayChangedDelegate)
```

Выполняет присваивание OnObjectArrayChanged из OnObjectArrayChangedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1090–1093

```
1092 Записывает в OnObjectArrayChanged значение OnObjectArrayChangedDelegate
```

<a id="sym-1081500"></a>

## SDetailsView::OnPostUndoRedo

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1095 · function

```
void SDetailsView::OnPostUndoRedo()
```

Передаёт управление InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1095–1098

```
1097 Вызывает InvalidateCachedState()
```

<a id="sym-1081501"></a>

## SDetailsView::InvalidateCachedState

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1100 · function

```
void SDetailsView::InvalidateCachedState()
```

AST · строки 1100–1106

```
1102 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootNode : RootPropertyNodes)
1104   Вызывает RootNode->InvalidateCachedState()
```

<a id="sym-1081502"></a>

## SDetailsView::IsConnected

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1108 · function

```
bool SDetailsView::IsConnected() const
```

AST · строки 1108–1111

```
1110 Возвращает GetNumObjects() > 0
```

<a id="sym-1081503"></a>

## SDetailsView::OnGetLockButtonImageResource

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1113 · function

```
const FSlateBrush * SDetailsView::OnGetLockButtonImageResource() const
```

AST · строки 1113–1123

```
1115 Если (bIsLocked)
1117   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Locked"))
1119 Иначе
1121   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-1081504"></a>

## SDetailsView::IsShowHiddenPropertiesWhilePlayingChecked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1125 · function

```
bool SDetailsView::IsShowHiddenPropertiesWhilePlayingChecked() const
```

AST · строки 1125–1134

```
1127 Объявляет — const FDetailsViewConfig* ViewConfig = GetConstViewConfig();
1128 Если (ViewConfig != nullptr)
1130   Возвращает ViewConfig->bShowHiddenPropertiesWhilePlaying
1133 Возвращает GetDefault<UEditorStyleSettings>()->bShowHiddenPropertiesWhilePlaying
```

<a id="sym-1081505"></a>

## SDetailsView::OnShowHiddenPropertiesWhilePlayingClicked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1136 · function

```
void SDetailsView::OnShowHiddenPropertiesWhilePlayingClicked()
```

AST · строки 1136–1151

```
1138 Объявляет — const bool bNewValue = !IsShowHiddenPropertiesWhilePlayingChecked();
1140 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1141 Если (ViewConfig != nullptr)
1143   Записывает в ViewConfig->bShowHiddenPropertiesWhilePlaying значение bNewValue
1144   Вызывает SaveViewConfig()
1147 Вызывает GConfig->SetBool(TEXT("/Script/UnrealEd.EditorStyleSettings"), TEXT("bShowHiddenPropertiesWhilePlaying"), bNewValue, GEditorPerProjectIni)
1150 Вызывает ForceRefresh()
```

<a id="sym-1081506"></a>

## SDetailsView::OnShowSectionsClicked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1153 · function

```
void SDetailsView::OnShowSectionsClicked()
```

AST · строки 1153–1171

```
1155 Записывает в DetailsViewArgs.bShowSectionSelector значение !DetailsViewArgs.bShowSectionSelector
1157 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1158 Если (ViewConfig != nullptr)
1160   Записывает в ViewConfig->bShowSections значение DetailsViewArgs.bShowSectionSelector
1161   Вызывает SaveViewConfig()
1164 Если (!DetailsViewArgs.bShowSectionSelector)
1166   Вызывает CurrentFilter.VisibleSections.Reset()
1169 Вызывает RebuildSectionSelector()
1170 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081507"></a>

## SDetailsView::IsShowHelperSectionsChecked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1173 · function

```
bool SDetailsView::IsShowHelperSectionsChecked() const
```

AST · строки 1173–1177

```
1175 Объявляет — const FDetailsViewConfig* ViewConfig = GetConstViewConfig();
1176 Возвращает ViewConfig && ViewConfig->bShowHelperSections
```

<a id="sym-1081508"></a>

## SDetailsView::OnShowHelperSectionsClicked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1179 · function

```
void SDetailsView::OnShowHelperSectionsClicked()
```

AST · строки 1179–1189

```
1181 Если (FDetailsViewConfig* ViewConfig = GetMutableViewConfig())
1183   Записывает в ViewConfig->bShowHelperSections значение !ViewConfig->bShowHelperSections
1185   Вызывает SaveViewConfig()
1186   Вызывает RebuildSectionSelector()
1187   Вызывает UpdateFilteredDetails()
```

<a id="sym-1081509"></a>

## SDetailsView::GetToggleFavoritesColor

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1191 · function

```
FSlateColor SDetailsView::GetToggleFavoritesColor() const
```

AST · строки 1191–1201

```
1193 Если (DetailsViewArgs.bAllowFavoriteSystem && CurrentFilter.bShowFavoritesCategory)
1195   Возвращает FSlateColor(EStyleColor::AccentBlue)
1197 Иначе
1199   Возвращает FSlateColor(EStyleColor::Foreground)
```

<a id="sym-1081510"></a>

## SDetailsView::OnToggleFavoritesClicked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1203 · function

```
FReply SDetailsView::OnToggleFavoritesClicked()
```

AST · строки 1203–1217

```
1205 Записывает в CurrentFilter.bShowFavoritesCategory значение !CurrentFilter.bShowFavoritesCategory
1207 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1208 Если (ViewConfig != nullptr)
1210   Записывает в ViewConfig->bShowFavoritesCategory значение CurrentFilter.bShowFavoritesCategory
1211   Вызывает SaveViewConfig()
1214 Вызывает RerunCurrentFilter()
1216 Возвращает FReply::Handled()
```

<a id="sym-1081511"></a>

## IsInEditorMetadataList

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1219 · function

```
bool IsInEditorMetadataList(FName ListKey,FStringView Value,const TArray<TSharedPtr<FComplexPropertyNode>> & RootPropertyNodes)
```

AST · строки 1219–1251

```
1221 Если (Value.IsEmpty())
1223   Возвращает false
1226 Объявляет — UEditorMetadataOverrides* EditorMetadata = GEditor->GetEditorSubsystem<UEditorMetadataOverrides>();
1227 Если (!EditorMetadata)
1229   Возвращает false
1232 Объявляет — const FString ValueString(Value);
1234 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1236   Объявляет — const UStruct* BaseStruct = RootPropertyNode->GetBaseStructure();
1237   Если (BaseStruct != nullptr)
1239     Объявляет — TArray<FString> ValueList;
1240     Если (EditorMetadata->GetArrayMetadata(BaseStruct, ListKey, ValueList))
1242       Если (ValueList.Contains(ValueString))
1244         Возвращает true
1250 Возвращает false
```

<a id="sym-1081512"></a>

## AddToEditorMetadataList

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1253 · function

```
void AddToEditorMetadataList(FName ListKey,FStringView Value,const TArray<TSharedPtr<FComplexPropertyNode>> & RootPropertyNodes)
```

AST · строки 1253–1287

```
1255 Если (Value.IsEmpty())
1257   Завершает вызов без значения
1260 Объявляет — UEditorMetadataOverrides* MetadataOverrides = GEditor->GetEditorSubsystem<UEditorMetadataOverrides>();
1261 Если (!MetadataOverrides)
1263   Завершает вызов без значения
1266 Объявляет — const FString ValueString(Value);
1268 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1270   Объявляет — const UStruct* BaseStruct = RootPropertyNode->GetBaseStructure();
1271   Если (BaseStruct != nullptr)
1274     Объявляет — TArray<FString> ValueList;
1275     Если (MetadataOverrides->GetArrayMetadata(BaseStruct, ListKey, ValueList))
1277       Вызывает ValueList.AddUnique(ValueString)
1278       Вызывает MetadataOverrides->SetArrayMetadata(BaseStruct, ListKey, ValueList)
1280     Иначе
1282       Вызывает ValueList.Add(ValueString)
1283       Вызывает MetadataOverrides->SetArrayMetadata(BaseStruct, ListKey, ValueList)
```

<a id="sym-1081513"></a>

## RemoveFromEditorMetadataList

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1289 · function

```
void RemoveFromEditorMetadataList(FName ListKey,FStringView Value,const TArray<TSharedPtr<FComplexPropertyNode>> & RootPropertyNodes)
```

AST · строки 1289–1317

```
1291 Если (Value.IsEmpty())
1293   Завершает вызов без значения
1296 Объявляет — UEditorMetadataOverrides* MetadataOverrides = GEditor->GetEditorSubsystem<UEditorMetadataOverrides>();
1297 Если (!MetadataOverrides)
1299   Завершает вызов без значения
1302 Объявляет — const FString ValueString(Value);
1304 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1306   Объявляет — const UStruct* BaseStruct = RootPropertyNode->GetBaseStructure();
1307   Если (BaseStruct != nullptr)
1309     Объявляет — TArray<FString> ValueList;
1310     Если (MetadataOverrides->GetArrayMetadata(BaseStruct, ListKey, ValueList))
1312       Вызывает ValueList.Remove(ValueString)
1313       Вызывает MetadataOverrides->SetArrayMetadata(BaseStruct, ListKey, ValueList)
```

<a id="sym-1081514"></a>

## SDetailsView::IsGroupFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1319 · function

```
bool SDetailsView::IsGroupFavorite(FStringView GroupPath) const
```

AST · строки 1319–1323

```
1321 Объявляет — static const FName FavoriteGroupsName("FavoriteGroups");
1322 Возвращает IsInEditorMetadataList(FavoriteGroupsName, GroupPath, RootPropertyNodes)
```

<a id="sym-1081515"></a>

## SDetailsView::SetGroupFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1325 · function

```
void SDetailsView::SetGroupFavorite(FStringView GroupPath,bool IsFavorite)
```

AST · строки 1325–1336

```
1327 Объявляет — static const FName FavoriteGroupsName("FavoriteGroups");
1328 Если (IsFavorite)
1330   Вызывает AddToEditorMetadataList(FavoriteGroupsName, GroupPath, RootPropertyNodes)
1332 Иначе
1334   Вызывает RemoveFromEditorMetadataList(FavoriteGroupsName, GroupPath, RootPropertyNodes)
```

<a id="sym-1081516"></a>

## SDetailsView::IsCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1338 · function

```
bool SDetailsView::IsCustomBuilderFavorite(FStringView Path) const
```

AST · строки 1338–1342

```
1340 Объявляет — static const FName FavoriteCustomBuildersName("FavoriteCustomBuilders");
1341 Возвращает IsInEditorMetadataList(FavoriteCustomBuildersName, Path, RootPropertyNodes)
```

<a id="sym-1081517"></a>

## SDetailsView::SetCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1344 · function

```
void SDetailsView::SetCustomBuilderFavorite(FStringView Path,bool IsFavorite)
```

AST · строки 1344–1355

```
1346 Объявляет — static const FName FavoriteCustomBuildersName("FavoriteCustomBuilders");
1347 Если (IsFavorite)
1349   Вызывает AddToEditorMetadataList(FavoriteCustomBuildersName, Path, RootPropertyNodes)
1351 Иначе
1353   Вызывает RemoveFromEditorMetadataList(FavoriteCustomBuildersName, Path, RootPropertyNodes)
```

<a id="sym-1081518"></a>

## SDetailsView::RebuildSectionSelector

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1357 · function

```
void SDetailsView::RebuildSectionSelector()
```

AST · строки 1357–1479

```
1359 Вызывает SectionSelectorBox->ClearChildren()
1360 Вызывает SectionSelectorBox->SetVisibility(EVisibility::Collapsed)
1362 Если (!DetailsViewArgs.bShowSectionSelector)
1364   Завершает вызов без значения
1367 Объявляет — const TMap<FName, SDetailsView::FSection> AllSections = GetAllSections();
1368 Если (AllSections.IsEmpty())
1371   Вызывает CurrentFilter.VisibleSections.Reset()
1372   Завершает вызов без значения
1375 Объявляет — auto CreateSection = [this](FName SectionName, FText SectionDisplayName) -> TSharedRef<SWidget> { return SNew(SBox) .Padding(FMargin(0.0f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SDetailsView::OnSectionCheckedChanged, SectionName) .IsChecked(this, &SDetailsView::IsSectionChecked, SectionName) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(SectionDisplayName) ] ]; };
1393 Операция — struct FOrderedSection { FName Name; int32 Order = 0; }
1399 Объявляет — TArray<FOrderedSection> SortedKeys;
1400 Вызывает SortedKeys.Reserve(AllSections.Num())
1402 Перебор — for (const TPair<FName, SDetailsView::FSection>& SectionPair : AllSections)
1404   Вызывает SortedKeys.Emplace(FOrderedSection{ SectionPair.Key, SectionPair.Value.Order })
1407 Вызывает SortedKeys.Sort([](const FOrderedSection& A, const FOrderedSection& B) { static const FName General("General"); static const FName All("All"); // General first, All last, rest ordered then alphabetical if (A.Name.IsEqual(General) || B.Name.IsEqual(All)) { return true; } if (A.Name.IsEqual(All) || B.Name.IsEqual(General)) { return false; } if (A.Order != B.Order) { return A.Order < B.Order; } return A.Name.LexicalLess(B.Name); })
1428 Перебор — for (const FOrderedSection& Key : SortedKeys)
1430   Операция — SectionSelectorBox->AddSlot() [ CreateSection(Key.Name, AllSections[Key.Name].DisplayName) ]
1436 Операция — SectionSelectorBox->AddSlot() [ CreateSection(FName("All"), NSLOCTEXT("UObjectSection", "All", "All")) ]
1441 Объявляет — const bool bAddHelperSections = IsShowHelperSectionsChecked();
1443 Если (bAddHelperSections && DetailsViewArgs.bShowOptions && DetailsViewArgs.bAllowFavoriteSystem)
1447   Операция — SectionSelectorBox->AddSlot() [ CreateSection(FName("Favorites"), NSLOCTEXT("UObjectSection", "Favorites", "Favorites")) ]
1453 Если (bAddHelperSections && DetailsViewArgs.bShowOptions && DetailsViewArgs.bShowModifiedPropertiesOption)
1457   Операция — SectionSelectorBox->AddSlot() [ CreateSection(FName("Modified"), NSLOCTEXT("UObjectSection", "Modified", "Modified")) ]
1463 Вызывает SectionSelectorBox->SetVisibility(EVisibility::Visible)
1465 Вызывает CurrentFilter.VisibleSections.Reset()
1467 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1469   Объявляет — const UStruct* RootBaseStruct = RootPropertyNode->GetBaseStructure();
1470   Если (const FDetailsViewConfig* ViewConfig = GetConstViewConfig())
1472     Объявляет — const FDetailsSectionSelection* SectionSelection = ViewConfig->SelectedSections.Find(RootBaseStruct->GetFName());
1473     Если (SectionSelection != nullptr)
1475       Записывает в CurrentFilter.VisibleSections значение SectionSelection->SectionNames
```

<a id="sym-1081519"></a>

## SDetailsView::RebuildSectionSelector::__anon024110450602

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1377 · function

```
TSharedRef<SWidget> SDetailsView::RebuildSectionSelector::__anon024110450602(FName SectionName, FText SectionDisplayName)
```

Лямбда AST · строки 1377–1391

```
1375 Захват лямбды — [this]
1378 Возвращает SNew(SBox) .Padding(FMargin(0.0f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SDetailsView::OnSectionCheckedChanged, SectionName) .IsChecked(this, &SDetailsView::IsSectionChecked, SectionName) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(SectionDisplayName) ] ]
```

<a id="sym-1081520"></a>

## SDetailsView::RebuildSectionSelector::__anon024110450702

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1408 · function

```
SDetailsView::RebuildSectionSelector::__anon024110450702(const FOrderedSection& A, const FOrderedSection& B)
```

Лямбда AST · строки 1408–1426

```
1407 Захват лямбды — []
1409 Объявляет — static const FName General("General");
1410 Объявляет — static const FName All("All");
1413 Если (A.Name.IsEqual(General) || B.Name.IsEqual(All))
1415   Возвращает true
1417 Если (A.Name.IsEqual(All) || B.Name.IsEqual(General))
1419   Возвращает false
1421 Если (A.Order != B.Order)
1423   Возвращает A.Order < B.Order
1425 Возвращает A.Name.LexicalLess(B.Name)
```

<a id="sym-1081521"></a>

## SDetailsView::OnSectionCheckedChanged

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1481 · function

```
void SDetailsView::OnSectionCheckedChanged(ECheckBoxState State,FName SectionName)
```

AST · строки 1481–1528

```
1483 Объявляет — const bool IsControlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
1485 Если (State == ECheckBoxState::Unchecked)
1487   Если (IsControlDown)
1489     Вызывает CurrentFilter.VisibleSections.Remove(SectionName)
1491   Иначе
1493     Вызывает CurrentFilter.VisibleSections.Reset()
1495     Если (SectionName != "All")
1497       Вызывает CurrentFilter.VisibleSections.Add(SectionName)
1501 Иначе
1501   Если (State == ECheckBoxState::Checked)
1503     Если (!IsControlDown)
1505       Вызывает CurrentFilter.VisibleSections.Reset()
1508     Если (SectionName != "All")
1510       Вызывает CurrentFilter.VisibleSections.Add(SectionName)
1514 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1516   Объявляет — const UStruct* RootBaseStruct = RootPropertyNode->GetBaseStructure();
1517   Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1518   Если (ViewConfig != nullptr)
1520     Объявляет — FDetailsSectionSelection& SectionSelection = ViewConfig->SelectedSections.FindOrAdd(RootBaseStruct->GetFName());
1521     Записывает в SectionSelection.SectionNames значение CurrentFilter.VisibleSections
1523     Вызывает SaveViewConfig()
1527 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081522"></a>

## SDetailsView::IsSectionChecked

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1530 · function

```
ECheckBoxState SDetailsView::IsSectionChecked(FName Section) const
```

AST · строки 1530–1546

```
1532 Если (CurrentFilter.VisibleSections.IsEmpty() && Section == "All")
1534   Возвращает ECheckBoxState::Checked
1537 Перебор — for (FName VisibleSection : CurrentFilter.VisibleSections)
1539   Если (Section == VisibleSection)
1541     Возвращает ECheckBoxState::Checked
1545 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1081523"></a>

## SDetailsView::GetAllSections

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1548 · function

```
TMap<FName,SDetailsView::FSection> SDetailsView::GetAllSections() const
```

AST · строки 1548–1613

```
1550 Объявляет — static const FName PropertyEditor("PropertyEditor");
1551 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
1553 Объявляет — TMap<FName, SDetailsView::FSection> AllSections;
1559 Объявляет — TArray<FName> LayoutCategories;
1560 Объявляет — auto AddCategoryIfNotEmpty = [&LayoutCategories](const TSharedRef<IDetailTreeNode>& CategoryNode) { TArray<TSharedRef<IDetailTreeNode>> Children; const bool bInIgnoreVisibility = true; CategoryNode->GetChildren(Children, bInIgnoreVisibility); if (!Children.IsEmpty()) { LayoutCategories.Add(CategoryNode->GetNodeName()); } };
1574 Перебор — for (const FDetailLayoutData& Layout : DetailLayouts)
1576   Перебор — for (const TSharedRef<FDetailTreeNode>& TreeNode : Layout.DetailLayout->GetAllRootTreeNodes())
1578     Если (TreeNode->GetNodeType() == EDetailNodeType::Category)
1580       Вызывает AddCategoryIfNotEmpty(TreeNode)
1582     Иначе
1582       Если (TreeNode->GetNodeType() == EDetailNodeType::Object)
1584         Объявляет — TArray<TSharedRef<IDetailTreeNode>> RootObjectChildren;
1585         Вызывает TreeNode->GetChildren(RootObjectChildren)
1587         Перебор — for (const TSharedRef<IDetailTreeNode>& RootObjectChild : RootObjectChildren)
1589           Если (RootObjectChild->GetNodeType() == EDetailNodeType::Category)
1591             Вызывает AddCategoryIfNotEmpty(RootObjectChild)
1598 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1600   Объявляет — const UStruct* RootBaseStruct = RootPropertyNode->GetBaseStructure();
1602   Перебор — for (const FName& Category : LayoutCategories)
1604     Объявляет — TArray<TSharedPtr<FPropertySection>> SectionsForCategory = PropertyModule.FindSectionsForCategory(RootBaseStruct, Category);
1605     Перебор — for (const TSharedPtr<FPropertySection>& Section : SectionsForCategory)
1607       Вызывает AllSections.Add(Section->GetName(), SDetailsView::FSection{ Section->GetDisplayName(), Section->GetOrder() })
1612 Возвращает MoveTemp(AllSections)
```

<a id="sym-1081524"></a>

## SDetailsView::GetAllSections::__anon024110450802

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1561 · function

```
SDetailsView::GetAllSections::__anon024110450802(const TSharedRef<IDetailTreeNode>& CategoryNode)
```

Лямбда AST · строки 1561–1569

```
1560 Захват лямбды — [&LayoutCategories]
1562 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
1563 Объявляет — const bool bInIgnoreVisibility = true;
1564 Вызывает CategoryNode->GetChildren(Children, bInIgnoreVisibility)
1565 Если (!Children.IsEmpty())
1567   Вызывает LayoutCategories.Add(CategoryNode->GetNodeName())
```

<a id="sym-1081525"></a>

## SDetailsView::ResetToDefaultSection

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1615 · function

```
bool SDetailsView::ResetToDefaultSection()
```

AST · строки 1615–1639

```
1617 Если (RootPropertyNodes.IsEmpty())
1619   Возвращает false
1622 Объявляет — bool bResetViewConfig = false;
1623 Вызывает CurrentFilter.VisibleSections.Reset()
1624 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1626   Если (const UStruct* RootBaseStruct = RootPropertyNode->GetBaseStructure())
1628     Если (FDetailsViewConfig* MutableViewConfig = GetMutableViewConfig())
1630       Объявляет — FDetailsSectionSelection& SectionSelection = MutableViewConfig->SelectedSections.FindOrAdd(RootBaseStruct->GetFName());
1631       Записывает в SectionSelection.SectionNames значение CurrentFilter.VisibleSections
1632       Вызывает SaveViewConfig()
1633       Обновляет bResetViewConfig операцией |= с true
1638 Возвращает bResetViewConfig
```

<a id="sym-1081526"></a>

## SDetailsView::GetViewOptionsBadgeIcon

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1641 · function

```
const FSlateBrush * SDetailsView::GetViewOptionsBadgeIcon() const
```

AST · строки 1641–1650

```
1644 Объявляет — bool bHasBadge = (DetailsViewArgs.bShowModifiedPropertiesOption && IsShowOnlyModifiedChecked() ) || (DetailsViewArgs.bShowDifferingPropertiesOption && IsShowOnlyAllowedChecked() ) || (DetailsViewArgs.bShowKeyablePropertiesOption && IsShowKeyableChecked() ) || (DetailsViewArgs.bShowAnimatedPropertiesOption && IsShowAnimatedChecked() );
1649 Возвращает bHasBadge ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr
```

<a id="sym-1081527"></a>

## SDetailsView::IsDefaultStyle

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1652 · function

```
bool SDetailsView::IsDefaultStyle() const
```

AST · строки 1652–1655

```
1654 Возвращает StyleKeySP.IsValid() && *StyleKeySP.Get() == GetPrimaryDetailsViewStyleKey()
```

<a id="sym-1081528"></a>

## SDetailsView::GetDetailsNameWidgetOverrideCustomization

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1657 · function

```
TSharedPtr<FDetailsNameWidgetOverrideCustomization> SDetailsView::GetDetailsNameWidgetOverrideCustomization()
```

AST · строки 1657–1660

```
1659 Возвращает DetailsNameWidgetOverrideCustomization
```

<a id="sym-1081529"></a>

## SDetailsView::UpdateStyleKey

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1662 · function

```
void SDetailsView::UpdateStyleKey()
```

AST · строки 1662–1680

```
1664 Объявляет — const bool IsDefault = FDetailsViewStyleKeys::IsDefault(DisplayManager->GetDetailsViewStyleKey());
1666 Если (IsDefault && DetailsViewArgs.StyleKey.IsValid())
1668   Записывает в StyleKeySP значение DetailsViewArgs.StyleKey
1670 Иначе
1670   Если (!IsDefault)
1672     Объявляет — FDetailsViewStyleKey Key = DisplayManager->GetDetailsViewStyleKey();
1673     Записывает в StyleKeySP значение MakeShared<FDetailsViewStyleKey>(Key)
1675   Иначе
1678     Записывает в StyleKeySP значение MakeShared<FDetailsViewStyleKey>(GetPrimaryDetailsViewStyleKey())
```

<a id="sym-1081530"></a>

## SDetailsView::GetStyleKey

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1682 · function

```
const FDetailsViewStyleKey & SDetailsView::GetStyleKey()
```

Границы Ctags · строки 1682–1686

```
1684 Объявляет — const FDetailsViewStyleKey& PrimaryKey = GetPrimaryDetailsViewStyleKey();
1685 Возвращает StyleKeySP.IsValid() ? *StyleKeySP.Get() : PrimaryKey
```

<a id="sym-1081531"></a>

## SDetailsView::RefreshDisplayManager

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1688 · function

```
void SDetailsView::RefreshDisplayManager()
```

AST · строки 1688–1712

```
1690 Объявляет — TSharedPtr<FDetailsDisplayManager> OldDisplayManager = DisplayManager;
1691 Если (ObjectFilter.IsValid())
1693   Записывает в DisplayManager значение ObjectFilter->GetDisplayManager()
1695 Если (!DisplayManager.IsValid())
1697   Записывает в DisplayManager значение MakeShared<FDetailsDisplayManager>()
1699 Если (OldDisplayManager != DisplayManager && ExternalOverlayContainer.IsValid())
1701   Если (DisplayManager->SupportsDetailTreeOverlay())
1703     Вызывает ExternalOverlayContainer->SetVisibility(EVisibility::SelfHitTestInvisible)
1704     Вызывает ExternalOverlayContainer->SetContent(DisplayManager->ConstructDetailTreeOverlay())
1706   Иначе
1708     Вызывает ExternalOverlayContainer->SetVisibility(EVisibility::Collapsed)
1709     Вызывает ExternalOverlayContainer->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1081532"></a>

## SDetailsView::GetDisplayManager

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1714 · function

```
TSharedPtr<FDetailsDisplayManager> SDetailsView::GetDisplayManager()
```

AST · строки 1714–1718

```
1716 Вызывает RefreshDisplayManager()
1717 Возвращает DisplayManager
```

<a id="sym-1081533"></a>

## SDetailsView::GetPrimaryDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/SDetailsView.cpp, строка 1720 · function

```
const FDetailsViewStyleKey & SDetailsView::GetPrimaryDetailsViewStyleKey()
```

Границы Ctags · строки 1720–1727

```
1722 Если (CVarDetailsPanelEnableCardLayout.GetValueOnAnyThread())
1724   Возвращает FDetailsViewStyleKeys::Card()
1726 Возвращает FDetailsViewStyleKeys::Classic()
```

<a id="sym-1081534"></a>

## SDetailsView::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 24 · function

```
SDetailsView::SLATE_BEGIN_ARGS(SDetailsView)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1081535"></a>

## SDetailsView::~SDetailsView

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 27 · prototype

```
SLATE_END_ARGS () SDetailsView::~SDetailsView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1081536"></a>

## SDetailsView::ForceRefresh

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 30 · prototype

```
void SDetailsView::ForceRefresh()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081482)

Комментарий исходника

```
Causes the details view to be refreshed (new widgets generated) with the current set of objects
```

<a id="sym-1081537"></a>

## SDetailsView::InvalidateCachedState

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 33 · prototype

```
void SDetailsView::InvalidateCachedState()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081501)

Комментарий исходника

```
Invalidates cached state such as the "revert to default" arrow and edit conditions, without rebuilding the entire panel.
```

<a id="sym-1081538"></a>

## SDetailsView::MoveScrollOffset

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 36 · prototype

```
void SDetailsView::MoveScrollOffset(int32 DeltaOffset)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081483)

Комментарий исходника

```
Move the scrolling offset (by item), but do not refresh the tree
```

<a id="sym-1081539"></a>

## SDetailsView::Construct

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 41 · prototype

```
void SDetailsView::Construct(const FArguments & InArgs,const FDetailsViewArgs & InDetailsViewArgs)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081471)

Комментарий исходника

```
Constructs the property view widgets
```

<a id="sym-1081540"></a>

## SDetailsView::SetObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 44 · prototype

```
void SDetailsView::SetObjects(const TArray<UObject * > & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081484)

Комментарий исходника

```
IDetailsView interface
```

<a id="sym-1081541"></a>

## SDetailsView::SetObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 45 · prototype

```
void SDetailsView::SetObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081485)

<a id="sym-1081542"></a>

## SDetailsView::SetObject

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 46 · prototype

```
void SDetailsView::SetObject(UObject * InObject,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081486)

<a id="sym-1081543"></a>

## SDetailsView::IsGroupFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 47 · prototype

```
bool SDetailsView::IsGroupFavorite(FStringView GroupPath) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081514)

<a id="sym-1081544"></a>

## SDetailsView::SetGroupFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 48 · prototype

```
void SDetailsView::SetGroupFavorite(FStringView GroupPath,bool IsFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081515)

<a id="sym-1081545"></a>

## SDetailsView::IsCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 49 · prototype

```
bool SDetailsView::IsCustomBuilderFavorite(FStringView Path) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081516)

<a id="sym-1081546"></a>

## SDetailsView::SetCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 50 · prototype

```
void SDetailsView::SetCustomBuilderFavorite(FStringView Path,bool IsFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081517)

<a id="sym-1081547"></a>

## SDetailsView::RemoveInvalidObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 52 · prototype

```
void SDetailsView::RemoveInvalidObjects()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081487)

<a id="sym-1081548"></a>

## SDetailsView::SetObjectPackageOverrides

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 53 · prototype

```
void SDetailsView::SetObjectPackageOverrides(const TMap<TWeakObjectPtr<UObject>,TWeakObjectPtr<UPackage>> & InMapping)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081488)

<a id="sym-1081549"></a>

## SDetailsView::SetRootObjectCustomizationInstance

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 54 · prototype

```
void SDetailsView::SetRootObjectCustomizationInstance(TSharedPtr<IDetailRootObjectCustomization> InRootObjectCustomization)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081489)

<a id="sym-1081550"></a>

## SDetailsView::SetObjectFilter

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 55 · prototype

```
void SDetailsView::SetObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InFilter)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081490)

<a id="sym-1081551"></a>

## SDetailsView::SetClassViewerFilters

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 56 · prototype

```
void SDetailsView::SetClassViewerFilters(const TArray<TSharedRef<class IClassViewerFilter>> & InFilters)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081491)

<a id="sym-1081552"></a>

## SDetailsView::ReplaceObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 63 · prototype

```
void SDetailsView::ReplaceObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081495)

Комментарий исходника

```
Replaces objects being observed by the view with new objects

@param OldToNewObjectMap	Mapping from objects to replace to their replacement
```

<a id="sym-1081553"></a>

## SDetailsView::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 70 · prototype

```
void SDetailsView::RemoveDeletedObjects(const TArray<UObject * > & DeletedObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081496)

Комментарий исходника

```
Removes objects from the view because they are about to be deleted

@param DeletedObjects	The objects to delete
```

<a id="sym-1081554"></a>

## SDetailsView::SetOnObjectArrayChanged

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 73 · prototype

```
void SDetailsView::SetOnObjectArrayChanged(FOnObjectArrayChanged OnObjectArrayChangedDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081499)

Комментарий исходника

```
Sets the callback for when the property view changes
```

<a id="sym-1081555"></a>

## SDetailsView::GetSelectedObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 76 · function

```
const TArray<TWeakObjectPtr<UObject>> & SDetailsView::GetSelectedObjects() const
```

Границы Ctags · строки 76–79

```
78 Возвращает SelectedObjects
```

<a id="sym-1081556"></a>

## SDetailsView::GetSelectedActors

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 82 · function

```
const TArray<TWeakObjectPtr<AActor>> & SDetailsView::GetSelectedActors() const
```

Границы Ctags · строки 82–85

```
84 Возвращает SelectedActors
```

<a id="sym-1081557"></a>

## SDetailsView::GetSelectedActorInfo

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 88 · function

```
const FSelectedActorInfo & SDetailsView::GetSelectedActorInfo() const
```

Границы Ctags · строки 88–91

```
90 Возвращает SelectedActorInfo
```

<a id="sym-1081558"></a>

## SDetailsView::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 93 · function

```
bool SDetailsView::HasClassDefaultObject() const
```

AST · строки 93–96

```
95 Возвращает bViewingClassDefaultObject
```

<a id="sym-1081559"></a>

## SDetailsView::IsConnected

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 98 · prototype

```
bool SDetailsView::IsConnected() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081502)

<a id="sym-1081560"></a>

## SDetailsView::GetRootNodes

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 100 · function

```
FRootPropertyNodeList & SDetailsView::GetRootNodes()
```

Границы Ctags · строки 100–103

```
102 Возвращает RootPropertyNodes
```

<a id="sym-1081561"></a>

## SDetailsView::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 105 · function

```
bool SDetailsView::DontUpdateValueWhileEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1081562"></a>

## SDetailsView::ContainsMultipleTopLevelObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 110 · function

```
bool SDetailsView::ContainsMultipleTopLevelObjects() const
```

AST · строки 110–113

```
112 Возвращает DetailsViewArgs.bAllowMultipleTopLevelObjects && GetNumObjects() > 1
```

<a id="sym-1081563"></a>

## SDetailsView::GetRootObjectCustomization

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 115 · function

```
TSharedPtr<IDetailRootObjectCustomization> SDetailsView::GetRootObjectCustomization() const
```

AST · строки 115–118

```
117 Возвращает RootObjectCustomization
```

<a id="sym-1081564"></a>

## SDetailsView::GetPrimaryDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 127 · prototype

```
const FDetailsViewStyleKey & SDetailsView::GetPrimaryDetailsViewStyleKey()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081533)

Комментарий исходника

```
Gets the Shared pointer which points to the @code const FDetailsViewStyleKey& @endcode which is used for
@code SDetailsView @endcode instances for which no other @code FDetailsViewStyleKey @endcode has been provided,
for example through @code FDetailsViewArgs @endcode or an @code FDetailsViewObjectFilter @endcode.

@return the shared pointer for the Primary details style key
```

<a id="sym-1081565"></a>

## SDetailsView::IsDefaultStyle

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 132 · prototype

```
bool SDetailsView::IsDefaultStyle() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081527)

Комментарий исходника

```
Returns a bool indicating whether the given @code FDetailsViewStyleKey @endcode is the default Details View Style
```

<a id="sym-1081566"></a>

## SDetailsView::ResetToDefaultSection

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 139 · prototype

```
bool SDetailsView::ResetToDefaultSection()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081525)

Комментарий исходника

```
Resets the selected sections to the default 'All' section.

@return whether the operation succeeded.
```

<a id="sym-1081567"></a>

## SDetailsView::GetDetailsNameWidgetOverrideCustomization

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 153 · prototype

```
TSharedPtr<FDetailsNameWidgetOverrideCustomization> SDetailsView::GetDetailsNameWidgetOverrideCustomization()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081528)

Комментарий исходника

```
returns a pointer to a Customization that can be applied to all name widgets, if one exists
```

<a id="sym-1081568"></a>

## SDetailsView::SetObjectArrayPrivate

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 155 · prototype

```
void SDetailsView::SetObjectArrayPrivate(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081494)

<a id="sym-1081569"></a>

## SDetailsView::ConstructTreeView

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 157 · prototype

```
TSharedRef<SDetailTree> SDetailsView::ConstructTreeView(const TSharedRef<SScrollBar> & ScrollBar)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081476)

<a id="sym-1081570"></a>

## SDetailsView::ShouldSetNewObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 166 · prototype

```
bool SDetailsView::ShouldSetNewObjects(const TArray<UObject * > & InObjects) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081492)

Комментарий исходника

```
Returns whether or not new objects need to be set. If the new objects being set are identical to the objects 
already in the details panel, nothing needs to be set

@param InObjects The potential new objects to set
@return true if the new objects should be set
```

<a id="sym-1081571"></a>

## SDetailsView::GetNumObjects

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 171 · prototype

```
int32 SDetailsView::GetNumObjects() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081493)

Комментарий исходника

```
Returns the number of objects being edited by this details panel.
```

<a id="sym-1081572"></a>

## SDetailsView::PreSetObject

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 174 · prototype

```
void SDetailsView::PreSetObject(int32 InNewNumObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081497)

Комментарий исходника

```
Called before during SetObjectArray before we change the objects being observed
```

<a id="sym-1081573"></a>

## SDetailsView::PostSetObject

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 177 · prototype

```
void SDetailsView::PostSetObject(const TArray<FDetailsViewObjectRoot> & Roots)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081498)

Комментарий исходника

```
Called at the end of SetObjectArray after we change the objects being observed
```

<a id="sym-1081574"></a>

## SDetailsView::GetActorNameAreaVisibility

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 180 · prototype

```
EVisibility SDetailsView::GetActorNameAreaVisibility() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081481)

Комментарий исходника

```
Called to get the visibility of the actor name area
```

<a id="sym-1081575"></a>

## SDetailsView::OnGetLockButtonImageResource

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 183 · prototype

```
const FSlateBrush * SDetailsView::OnGetLockButtonImageResource() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081503)

Комментарий исходника

```
Returns the name of the image used for the icon on the locked button
```

<a id="sym-1081576"></a>

## SDetailsView::CanOpenRawPropertyEditor

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 186 · prototype

```
bool SDetailsView::CanOpenRawPropertyEditor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081477)

Комментарий исходника

```
Whether the property matrix button should be enabled
```

<a id="sym-1081577"></a>

## SDetailsView::CanShowRawPropertyEditorButton

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 189 · prototype

```
EVisibility SDetailsView::CanShowRawPropertyEditorButton(const bool bAllowedByDetailsViewArgs) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081478)

Комментарий исходника

```
Whether the property matrix button should be shown
```

<a id="sym-1081578"></a>

## SDetailsView::OnOpenRawPropertyEditorClicked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 194 · prototype

```
FReply SDetailsView::OnOpenRawPropertyEditorClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081480)

Комментарий исходника

```
Called to open the raw property editor (property matrix)
```

<a id="sym-1081579"></a>

## SDetailsView::IsShowHiddenPropertiesWhilePlayingChecked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 197 · prototype

```
bool SDetailsView::IsShowHiddenPropertiesWhilePlayingChecked() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081504)

Комментарий исходника

```
@return Returns true if show hidden properties while playing is checked
```

<a id="sym-1081580"></a>

## SDetailsView::OnShowHiddenPropertiesWhilePlayingClicked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 200 · prototype

```
void SDetailsView::OnShowHiddenPropertiesWhilePlayingClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081505)

Комментарий исходника

```
Called when show hidden properties while playing is clicked
```

<a id="sym-1081581"></a>

## SDetailsView::IsShowSectionsChecked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 203 · function

```
bool SDetailsView::IsShowSectionsChecked() const
```

AST · строки 203–203

```
203 Возвращает DetailsViewArgs.bShowSectionSelector
```

<a id="sym-1081582"></a>

## SDetailsView::OnShowSectionsClicked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 206 · prototype

```
void SDetailsView::OnShowSectionsClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081506)

Комментарий исходника

```
Called when Show Sections is clicked
```

<a id="sym-1081583"></a>

## SDetailsView::IsShowHelperSectionsChecked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 209 · prototype

```
bool SDetailsView::IsShowHelperSectionsChecked() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081507)

Комментарий исходника

```
@return true if Show Helper Sections is checked.
```

<a id="sym-1081584"></a>

## SDetailsView::OnShowHelperSectionsClicked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 212 · prototype

```
void SDetailsView::OnShowHelperSectionsClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081508)

Комментарий исходника

```
Called when Show Helper Sections is clicked
```

<a id="sym-1081585"></a>

## SDetailsView::GetToggleFavoritesColor

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 215 · prototype

```
FSlateColor SDetailsView::GetToggleFavoritesColor() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081509)

Комментарий исходника

```
Get the color of the toggle favorites button.
```

<a id="sym-1081586"></a>

## SDetailsView::OnToggleFavoritesClicked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 218 · prototype

```
FReply SDetailsView::OnToggleFavoritesClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081510)

Комментарий исходника

```
Called when the toggle favorites button is clicked.
```

<a id="sym-1081587"></a>

## SDetailsView::OnPostUndoRedo

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 221 · prototype

```
void SDetailsView::OnPostUndoRedo()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081500)

Комментарий исходника

```
Called after an undo or redo operation occurs in the editor.
```

<a id="sym-1081588"></a>

## SDetailsView::GetAllSections

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 224 · prototype

```
TMap<FName,FSection> SDetailsView::GetAllSections() const
```

Комментарий исходника

```
Get all sections, keyed by name for the objects currently selected in the view.
```

<a id="sym-1081589"></a>

## SDetailsView::RebuildSectionSelector

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 227 · prototype

```
void SDetailsView::RebuildSectionSelector()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081518)

Комментарий исходника

```
Rebuild the section selector widget after a selection has been changed.
```

<a id="sym-1081590"></a>

## SDetailsView::OnSectionCheckedChanged

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 230 · prototype

```
void SDetailsView::OnSectionCheckedChanged(ECheckBoxState State,FName NewSelection)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081521)

Комментарий исходника

```
Refilter the details view after the user has selected a new section.
```

<a id="sym-1081591"></a>

## SDetailsView::IsSectionChecked

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 233 · prototype

```
ECheckBoxState SDetailsView::IsSectionChecked(FName Section) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081522)

Комментарий исходника

```
Get the currently selected section.
```

<a id="sym-1081592"></a>

## SDetailsView::GetViewOptionsBadgeIcon

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 236 · prototype

```
const FSlateBrush * SDetailsView::GetViewOptionsBadgeIcon() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081526)

Комментарий исходника

```
Get the badge for the view options icon (if there are any options active
```

<a id="sym-1081593"></a>

## SDetailsView::UpdateStyleKey

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 241 · prototype

```
void SDetailsView::UpdateStyleKey()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081529)

Комментарий исходника

```
Updates @code FDetailsViewStyleKey& StyleKey @endcode for the current @code SDetailsView @endcode state
```

<a id="sym-1081594"></a>

## SDetailsView::GetStyleKey

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 246 · prototype

```
const FDetailsViewStyleKey & SDetailsView::GetStyleKey()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081530)

Комментарий исходника

```
Gets the @code FDetailsViewStyleKey& @endcode which provides a Key to the current style for a Details View
```

<a id="sym-1081595"></a>

## SDetailsView::GetDisplayManager

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 251 · prototype

```
TSharedPtr<FDetailsDisplayManager> SDetailsView::GetDisplayManager()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081532)

Комментарий исходника

```
Returns a @code TSharedPtr @endcode to the @code FDetailsDisplayManager @endcode
```

<a id="sym-1081596"></a>

## SDetailsView::RefreshDisplayManager

Source/Editor/PropertyEditor/Private/SDetailsView.h, строка 259 · prototype

```
void SDetailsView::RefreshDisplayManager()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081531)

Комментарий исходника

```
Refreshes the class member @code TSharedPtr<FDetailsDisplayManager> DisplayManager @endcode. This is required
anytime the data in the display manager may have grown stale.
```

<a id="sym-1081597"></a>

## SDetailsViewBase::ResetTransientPerViewDetailExpansion

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 37 · function

```
void SDetailsViewBase::ResetTransientPerViewDetailExpansion()
```

AST · строки 37–42

```
39 Вызывает GConfig->RemoveSectionFromBranch(*TransientPerViewDetailPropertyExpansion, *GEditorPerProjectIni)
40 Вызывает GConfig->RemoveSectionFromBranch(*TransientPerViewDetailCustomWidgetExpansion, *GEditorPerProjectIni)
41 Вызывает GConfig->RemoveSectionFromBranch(*FDetailCategoryImpl::TransientPerViewDetailCategories, *GEditorPerProjectIni)
```

<a id="sym-1081598"></a>

## SDetailsViewBase::ResetPersistentPerViewDetailExpansion

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 44 · function

```
void SDetailsViewBase::ResetPersistentPerViewDetailExpansion()
```

AST · строки 44–49

```
46 Вызывает GConfig->RemoveSectionFromBranch(*PersistentPerViewDetailPropertyExpansion, *GEditorPerProjectIni)
47 Вызывает GConfig->RemoveSectionFromBranch(*PersistentPerViewDetailCustomWidgetExpansion, *GEditorPerProjectIni)
48 Вызывает GConfig->RemoveSectionFromBranch(*FDetailCategoryImpl::PersistentPerViewDetailCategories, *GEditorPerProjectIni)
```

<a id="sym-1081599"></a>

## SDetailsViewBase::SDetailsViewBase

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 63 · function

```
SDetailsViewBase::SDetailsViewBase()
```

AST · строки 63–89

```
63 Инициализирует — : NumVisibleTopLevelObjectNodes(0) , bIsLocked(false) , bHasOpenColorPicker(false) , bDisableCustomDetailLayouts(false) , bPendingCleanupTimerSet(false) , bRunningDeferredActions(false)
71 Вызывает UDetailsConfig::Initialize()
72 Вызывает UDetailsConfig::Get()->LoadEditorConfig()
74 Объявляет — const FDetailsViewConfig* ViewConfig = GetConstViewConfig();
75 Если (ViewConfig != nullptr)
77   Записывает в CurrentFilter.bShowAllAdvanced значение ViewConfig->bShowAllAdvanced
78   Записывает в CurrentFilter.bShowAllChildrenIfCategoryMatches значение ViewConfig->bShowAllChildrenIfCategoryMatches
79   Записывает в CurrentFilter.bShowOnlyAnimated значение ViewConfig->bShowOnlyAnimated
80   Записывает в CurrentFilter.bShowOnlyKeyable значение ViewConfig->bShowOnlyKeyable
81   Записывает в CurrentFilter.bShowOnlyModified значение ViewConfig->bShowOnlyModified
85 Записывает в PropertyPermissionListChangedDelegate значение FPropertyEditorPermissionList::Get().PermissionListUpdatedDelegate.AddLambda([this](TSoftObjectPtr<const UStruct> Struct, FName Owner) { RequestForceRefresh(); })
86 Записывает в PropertyPermissionListEnabledDelegate значение FPropertyEditorPermissionList::Get().PermissionListEnabledDelegate.AddRaw(this, &SDetailsViewBase::RequestForceRefresh)
88 Записывает в OnCultureChangedDelegate значение FInternationalization::Get().OnCultureChanged().AddRaw(this, &SDetailsViewBase::RequestForceRefresh)
```

<a id="sym-1081600"></a>

## SDetailsViewBase::SDetailsViewBase::__anon42ad2ca00102

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 85 · function

```
SDetailsViewBase::SDetailsViewBase::__anon42ad2ca00102(TSoftObjectPtr<const UStruct> Struct, FName Owner)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Вызывает RequestForceRefresh()
```

<a id="sym-1081601"></a>

## SDetailsViewBase::~SDetailsViewBase

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 91 · function

```
SDetailsViewBase::~SDetailsViewBase()
```

AST · строки 91–100

```
93 Вызывает FPropertyEditorPermissionList::Get().PermissionListUpdatedDelegate.Remove(PropertyPermissionListChangedDelegate)
94 Вызывает FPropertyEditorPermissionList::Get().PermissionListEnabledDelegate.Remove(PropertyPermissionListEnabledDelegate)
96 Если (FInternationalization::IsAvailable())
98   Вызывает FInternationalization::Get().OnCultureChanged().Remove(OnCultureChangedDelegate)
```

<a id="sym-1081602"></a>

## SDetailsViewBase::ClearSearch

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 102 · function

```
void SDetailsViewBase::ClearSearch()
```

AST · строки 102–107

```
104 Вызывает CurrentFilter.FilterStrings.Empty()
105 Вызывает SearchBox->SetText(FText::GetEmpty())
106 Вызывает RerunCurrentFilter()
```

<a id="sym-1081603"></a>

## SDetailsViewBase::SetSearchText

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 109 · function

```
void SDetailsViewBase::SetSearchText(const FText & InSearch)
```

Передаёт управление SearchBox->SetText с аргументами InSearch. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает SearchBox->SetText(InSearch)
```

<a id="sym-1081604"></a>

## SDetailsViewBase::OnGetChildrenForDetailTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 114 · function

```
void SDetailsViewBase::OnGetChildrenForDetailTree(TSharedRef<FDetailTreeNode> InTreeNode,TArray<TSharedRef<FDetailTreeNode>> & OutChildren)
```

Передаёт управление InTreeNode->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает InTreeNode->GetChildren(OutChildren)
```

<a id="sym-1081605"></a>

## SDetailsViewBase::OnGenerateRowForDetailTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 119 · function

```
TSharedRef<ITableRow> SDetailsViewBase::OnGenerateRowForDetailTree(TSharedRef<FDetailTreeNode> InTreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат InTreeNode->GenerateWidgetForTableView с аргументами OwnerTable, DetailsViewArgs.bAllowFavoriteSystem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает InTreeNode->GenerateWidgetForTableView(OwnerTable, DetailsViewArgs.bAllowFavoriteSystem)
```

<a id="sym-1081606"></a>

## SDetailsViewBase::ClearKeyboardFocusIfWithin

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 124 · function

```
void SDetailsViewBase::ClearKeyboardFocusIfWithin(const TSharedRef<SWidget> & Widget) const
```

AST · строки 124–138

```
127 Объявляет — TSharedPtr<SWidget> CurrentWidget = FSlateApplication::Get().GetKeyboardFocusedWidget();
128 Цикл с условием — while (CurrentWidget.IsValid())
130   Если (CurrentWidget == Widget)
133     Вызывает FSlateApplication::Get().ClearKeyboardFocus()
134     Завершает вызов без значения
136   Записывает в CurrentWidget значение CurrentWidget->GetParentWidget()
```

<a id="sym-1081607"></a>

## SDetailsViewBase::CreateDetailFilter

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 140 · function

```
FDetailFilter SDetailsViewBase::CreateDetailFilter()
```

AST · строки 140–155

```
142 Объявляет — FDetailFilter Filter = CurrentFilter;
145 Обновляет Filter.bShowFavoritesCategory операцией |= с CurrentFilter.VisibleSections.Contains(TEXT("Favorites"))
148 Если (CurrentFilter.VisibleSections.Contains(TEXT("Modified")))
150   Вызывает Filter.VisibleSections.Empty()
151   Обновляет Filter.bShowOnlyModified операцией |= с true
154 Возвращает Filter
```

<a id="sym-1081608"></a>

## SDetailsViewBase::BindCommands

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 157 · function

```
void SDetailsViewBase::BindCommands()
```

AST · строки 157–178

```
159 Если (InternalCommands.IsValid())
161   Завершает вызов без значения
165 Вызывает FPropertyEditorCommands::Register()
166 Объявляет — const FPropertyEditorCommands& PropertyEditorCommands = FPropertyEditorCommands::Get();
168 Записывает в InternalCommands значение MakeShared<FUICommandList>()
169 Вызывает InternalCommands->MapAction( PropertyEditorCommands.CollapseAll, FExecuteAction::CreateSP(this, &SDetailsViewBase::SetRootExpansionStates, /** Expand */false, /** Recurse */false) )
174 Вызывает InternalCommands->MapAction( PropertyEditorCommands.ExpandAll, FExecuteAction::CreateSP(this, &SDetailsViewBase::SetRootExpansionStates, /** Expand */true, /** Recurse */false) )
```

<a id="sym-1081609"></a>

## SDetailsViewBase::OnRowReleasedForDetailTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 180 · function

```
void SDetailsViewBase::OnRowReleasedForDetailTree(const TSharedRef<ITableRow> & TableRow)
```

AST · строки 180–183

```
182 Вызывает ClearKeyboardFocusIfWithin(TableRow->AsWidget())
```

<a id="sym-1081610"></a>

## SDetailsViewBase::SetRootExpansionStates

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 185 · function

```
void SDetailsViewBase::SetRootExpansionStates(const bool bExpand,const bool bRecurse)
```

AST · строки 185–208

```
187 Если (ContainsMultipleTopLevelObjects())
189   Объявляет — FDetailNodeList Children;
190   Цикл — for(auto Iter = RootTreeNodes.CreateIterator(); Iter; ++Iter)
192     Вызывает Children.Reset()
193     Вызывает (*Iter)->GetChildren(Children)
195     Перебор — for(TSharedRef<FDetailTreeNode>& Child : Children)
197       Вызывает SetNodeExpansionState(Child, bExpand, bRecurse)
201 Иначе
203   Цикл — for(auto Iter = RootTreeNodes.CreateIterator(); Iter; ++Iter)
205     Вызывает SetNodeExpansionState(*Iter, bExpand, bRecurse)
```

<a id="sym-1081611"></a>

## SDetailsViewBase::SetNodeExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 210 · function

```
void SDetailsViewBase::SetNodeExpansionState(TSharedRef<FDetailTreeNode> InTreeNode,bool bExpand,bool bRecursive)
```

AST · строки 210–242

```
212 Объявляет — TArray< TSharedRef<FDetailTreeNode> > Children;
213 Вызывает InTreeNode->GetChildren(Children)
215 Вызывает RequestItemExpanded(InTreeNode, bExpand)
216 Объявляет — constexpr bool bShouldSaveState = true;
217 Вызывает InTreeNode->OnItemExpansionChanged(bExpand, bShouldSaveState)
219 Если (bRecursive && !Children.IsEmpty())
221   Объявляет — TArray<FString> TypesToIgnoreForRecursiveExpansion;
222   Вызывает GConfig->GetArray(TEXT("DetailPropertyExpansion"), TEXT("TypesToIgnoreForRecursiveExpansion"), TypesToIgnoreForRecursiveExpansion, GEditorPerProjectIni)
224   Перебор — for (const TSharedRef<FDetailTreeNode>& Child : Children)
226     Если (bExpand)
228       Объявляет — const FProperty* ChildProperty = Child->GetPropertyNode().IsValid() ? Child->GetPropertyNode()->GetProperty() : nullptr;
229       Если (ChildProperty != nullptr)
231         Если (TypesToIgnoreForRecursiveExpansion.Contains(ChildProperty->GetClass()->GetName()))
233           Переходит к следующей итерации — continue;
239     Вызывает SetNodeExpansionState(Child, bExpand, bRecursive)
```

<a id="sym-1081612"></a>

## SDetailsViewBase::SetNodeExpansionStateRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 244 · function

```
void SDetailsViewBase::SetNodeExpansionStateRecursive(TSharedRef<FDetailTreeNode> InTreeNode,bool bIsItemExpanded)
```

Передаёт управление SetNodeExpansionState с аргументами InTreeNode, bIsItemExpanded, true. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает SetNodeExpansionState(InTreeNode, bIsItemExpanded, true)
```

<a id="sym-1081613"></a>

## SDetailsViewBase::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 249 · function

```
void SDetailsViewBase::OnItemExpansionChanged(TSharedRef<FDetailTreeNode> InTreeNode,bool bIsItemExpanded)
```

Передаёт управление SetNodeExpansionState с аргументами InTreeNode, bIsItemExpanded, false. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает SetNodeExpansionState(InTreeNode, bIsItemExpanded, false)
```

<a id="sym-1081614"></a>

## SDetailsViewBase::OnLockButtonClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 254 · function

```
FReply SDetailsViewBase::OnLockButtonClicked()
```

AST · строки 254–258

```
256 Записывает в bIsLocked значение !bIsLocked
257 Возвращает FReply::Handled()
```

<a id="sym-1081615"></a>

## SDetailsViewBase::HideFilterArea

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 260 · function

```
void SDetailsViewBase::HideFilterArea(bool bHide)
```

AST · строки 260–263

```
262 Записывает в DetailsViewArgs.bAllowSearch значение !bHide
```

<a id="sym-1081616"></a>

## GetPropertiesInOrderDisplayedRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 265 · function

```
void GetPropertiesInOrderDisplayedRecursive(const TArray<TSharedRef<FDetailTreeNode>> & TreeNodes,TArray<FPropertyPath> & OutLeaves)
```

AST · строки 265–290

```
267 Перебор — for( const TSharedRef<FDetailTreeNode>& TreeNode : TreeNodes )
269   Объявляет — const bool bIsPropertyRoot = TreeNode->IsLeaf() || ( TreeNode->GetPropertyNode() && TreeNode->GetPropertyNode()->GetProperty() );
272   Если ( bIsPropertyRoot )
274     Объявляет — FPropertyPath Path = TreeNode->GetPropertyPath();
278     Если ( Path.GetNumProperties() != 0 )
280       Вызывает OutLeaves.Push(Path)
283   Иначе
285     Объявляет — TArray< TSharedRef<FDetailTreeNode> > Children;
286     Вызывает TreeNode->GetChildren(Children)
287     Вызывает GetPropertiesInOrderDisplayedRecursive(Children, OutLeaves)
```

<a id="sym-1081617"></a>

## SDetailsViewBase::GetPropertiesInOrderDisplayed

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 291 · function

```
TArray<FPropertyPath> SDetailsViewBase::GetPropertiesInOrderDisplayed() const
```

AST · строки 291–296

```
293 Объявляет — TArray< FPropertyPath > Ret;
294 Вызывает GetPropertiesInOrderDisplayedRecursive(RootTreeNodes, Ret)
295 Возвращает Ret
```

<a id="sym-1081618"></a>

## GetPropertyRowRowNumbersRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 298 · function

```
void GetPropertyRowRowNumbersRecursive(const TArray<TSharedRef<FDetailTreeNode>> & TreeNodes,int32 & CurrentRowNumber,const TSharedPtr<SDetailTree> & DetailTree,TArray<TPair<int32,FPropertyPath>> & OutResults)
```

AST · строки 298–318

```
300 Перебор — for (const TSharedRef<FDetailTreeNode>& TreeNode : TreeNodes)
303   Объявляет — FPropertyPath Path = TreeNode->GetPropertyPath();
305   Если (Path.IsValid())
307     Вызывает OutResults.Add(TPair<int32, FPropertyPath>(CurrentRowNumber, Path))
309   Операция — ++CurrentRowNumber
311   Если (!TreeNode->IsLeaf() && DetailTree->IsItemExpanded(TreeNode))
313     Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
314     Вызывает TreeNode->GetChildren(Children)
315     Вызывает GetPropertyRowRowNumbersRecursive(Children, CurrentRowNumber, DetailTree, OutResults)
```

<a id="sym-1081619"></a>

## SDetailsViewBase::GetPropertyRowNumbers

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 320 · function

```
TArray<TPair<int32,FPropertyPath>> SDetailsViewBase::GetPropertyRowNumbers() const
```

AST · строки 320–326

```
322 Объявляет — TArray<TPair<int32, FPropertyPath>> Results;
323 Объявляет — int32 OverallIdx = 0;
324 Вызывает GetPropertyRowRowNumbersRecursive(RootTreeNodes, OverallIdx, DetailTree, Results)
325 Возвращает Results
```

<a id="sym-1081620"></a>

## CountRowsRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 328 · function

```
int32 CountRowsRecursive(const TArray<TSharedRef<FDetailTreeNode>> & TreeNodes,const TSharedPtr<SDetailTree> & DetailTree)
```

AST · строки 328–343

```
330 Объявляет — int32 Count = 0;
331 Перебор — for (const TSharedRef<FDetailTreeNode>& TreeNode : TreeNodes)
333   Операция — ++Count
335   Если (!TreeNode->IsLeaf() && DetailTree->IsItemExpanded(TreeNode))
337     Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
338     Вызывает TreeNode->GetChildren(Children)
339     Обновляет Count операцией += с CountRowsRecursive(Children, DetailTree)
342 Возвращает Count
```

<a id="sym-1081621"></a>

## SDetailsViewBase::CountRows

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 345 · function

```
int32 SDetailsViewBase::CountRows() const
```

Возвращает результат CountRowsRecursive с аргументами RootTreeNodes, DetailTree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает CountRowsRecursive(RootTreeNodes, DetailTree)
```

<a id="sym-1081622"></a>

## GetPropertyPathToTreeNodes

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 351 · function

```
void GetPropertyPathToTreeNodes(const TArray<TSharedRef<FDetailTreeNode>> & RootTreeNodes,TMap<FString,TSharedRef<FDetailTreeNode>> & OutMap)
```

AST · строки 351–366

```
353 Перебор — for (const TSharedRef<FDetailTreeNode>& TreeNode : RootTreeNodes)
355   Объявляет — FPropertyPath Path = TreeNode->GetPropertyPath();
356   Если (Path.IsValid())
358     Вызывает OutMap.Add(Path.ToString(), TreeNode)
362   Объявляет — TArray< TSharedRef<FDetailTreeNode> > Children;
363   Вызывает TreeNode->GetChildren(Children)
364   Вызывает GetPropertyPathToTreeNodes(Children, OutMap)
```

<a id="sym-1081623"></a>

## FindBestFitTreeNodeFromProperty

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 370 · function

```
TSharedPtr<FDetailTreeNode> FindBestFitTreeNodeFromProperty(const TArray<TSharedRef<FDetailTreeNode>> & RootTreeNodes,FPropertyPath Property)
```

AST · строки 370–384

```
372 Объявляет — TMap<FString, TSharedRef<FDetailTreeNode>> PropertyPathToTreeNodes;
373 Вызывает GetPropertyPathToTreeNodes(RootTreeNodes, PropertyPathToTreeNodes)
375 Объявляет — TSharedRef< FDetailTreeNode >* TreeNode = PropertyPathToTreeNodes.Find(Property.ToString());
378 Цикл с условием — while (!TreeNode && Property.GetNumProperties() > 1)
380   Записывает в Property значение *Property.TrimPath(1)
381   Записывает в TreeNode значение PropertyPathToTreeNodes.Find(Property.ToString())
383 Возвращает TreeNode? *TreeNode : TSharedPtr<FDetailTreeNode>()
```

<a id="sym-1081624"></a>

## SDetailsViewBase::HighlightProperty

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 386 · function

```
void SDetailsViewBase::HighlightProperty(const FPropertyPath & Property)
```

AST · строки 386–419

```
388 Объявляет — TSharedPtr<FDetailTreeNode> PrevHighlightedNodePtr = CurrentlyHighlightedNode.Pin();
389 Если (PrevHighlightedNodePtr.IsValid())
391   Вызывает PrevHighlightedNodePtr->SetIsHighlighted(false)
394 Если (!Property.IsValid())
396   Записывает в CurrentlyHighlightedNode значение nullptr
397   Завершает вызов без значения
400 Объявляет — const TSharedPtr< FDetailTreeNode > TreeNode = FindBestFitTreeNodeFromProperty(RootTreeNodes, Property);
401 Если (TreeNode.IsValid())
404   Вызывает TreeNode->SetIsHighlighted(true)
407   Объявляет — TSharedPtr< FDetailTreeNode > Ancestor = TreeNode;
408   Цикл с условием — while(Ancestor->GetParentNode().IsValid())
410     Записывает в Ancestor значение Ancestor->GetParentNode().Pin()
411     Вызывает DetailTree->SetItemExpansion(Ancestor.ToSharedRef(), true)
415   Вызывает DetailTree->RequestScrollIntoView(TreeNode.ToSharedRef())
418 Записывает в CurrentlyHighlightedNode значение TreeNode
```

<a id="sym-1081625"></a>

## SDetailsViewBase::ScrollPropertyIntoView

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 421 · function

```
void SDetailsViewBase::ScrollPropertyIntoView(const FPropertyPath & Property,const bool bExpandProperty)
```

AST · строки 421–447

```
423 Если (!Property.IsValid())
425   Завершает вызов без значения
428 Объявляет — const TSharedPtr<FDetailTreeNode> TreeNode = FindBestFitTreeNodeFromProperty(RootTreeNodes, Property);
429 Если (TreeNode.IsValid())
432   Объявляет — TSharedPtr<FDetailTreeNode> Ancestor = TreeNode;
433   Цикл с условием — while(Ancestor->GetParentNode().IsValid())
435     Записывает в Ancestor значение Ancestor->GetParentNode().Pin()
436     Вызывает DetailTree->SetItemExpansion(Ancestor.ToSharedRef(), true)
439   Если (bExpandProperty)
441     Вызывает DetailTree->SetItemExpansion(TreeNode.ToSharedRef(), true)
445   Вызывает DetailTree->RequestScrollIntoView(TreeNode.ToSharedRef())
```

<a id="sym-1081626"></a>

## ExpandPaintSpacePropertyBoundsRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 449 · function

```
void ExpandPaintSpacePropertyBoundsRecursive(const TArray<TSharedRef<FDetailTreeNode>> & TreeNodes,TSharedPtr<SDetailTree> DetailTree,FSlateRect & InOutRect)
```

AST · строки 449–469

```
451 Перебор — for(const TSharedRef<FDetailTreeNode>& TreeNode : TreeNodes)
453   Если (const TSharedPtr<ITableRow> Row = DetailTree->WidgetFromItem(TreeNode))
455     Если (const TSharedPtr<SWidget> Widget = Row->AsWidget())
457       Объявляет — FSlateRect ChildRect = Widget->GetPaintSpaceGeometry().GetLayoutBoundingRect();
458       Записывает в InOutRect значение InOutRect.IsValid() ? InOutRect.Expand(ChildRect) : ChildRect
462   Если (!TreeNode->IsLeaf() && DetailTree->IsItemExpanded(TreeNode))
464     Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
465     Вызывает TreeNode->GetChildren(Children)
466     Вызывает ExpandPaintSpacePropertyBoundsRecursive(Children, DetailTree, InOutRect)
```

<a id="sym-1081627"></a>

## SDetailsViewBase::GetPaintSpacePropertyBounds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 471 · function

```
FSlateRect SDetailsViewBase::GetPaintSpacePropertyBounds(const TSharedRef<FDetailTreeNode> & InDetailTreeNode,bool bIncludeChildren) const
```

AST · строки 471–489

```
473 Объявляет — const TSharedRef<FDetailTreeNode> DetailTreeNode = StaticCastSharedRef<FDetailTreeNode>(InDetailTreeNode);
474 Объявляет — FSlateRect Result{-1,-1,-1,-1};
475 Если (const TSharedPtr<ITableRow> Row = DetailTree->WidgetFromItem(DetailTreeNode))
477   Если (const TSharedPtr<SWidget> Widget = Row->AsWidget())
479     Записывает в Result значение Widget->GetPaintSpaceGeometry().GetLayoutBoundingRect()
482 Если (bIncludeChildren && !DetailTreeNode->IsLeaf() && DetailTree->IsItemExpanded(DetailTreeNode))
484   Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
485   Вызывает DetailTreeNode->GetChildren(Children)
486   Вызывает ExpandPaintSpacePropertyBoundsRecursive(Children, DetailTree, Result)
488 Возвращает Result
```

<a id="sym-1081628"></a>

## ExpandTickSpacePropertyBoundsRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 491 · function

```
void ExpandTickSpacePropertyBoundsRecursive(const TArray<TSharedRef<FDetailTreeNode>> & TreeNodes,TSharedPtr<SDetailTree> DetailTree,FSlateRect & InOutRect)
```

AST · строки 491–511

```
493 Перебор — for(const TSharedRef<FDetailTreeNode>& TreeNode : TreeNodes)
495   Если (const TSharedPtr<ITableRow> Row = DetailTree->WidgetFromItem(TreeNode))
497     Если (const TSharedPtr<SWidget> Widget = Row->AsWidget())
499       Объявляет — FSlateRect ChildRect = Widget->GetTickSpaceGeometry().GetLayoutBoundingRect();
500       Записывает в InOutRect значение InOutRect.IsValid() ? InOutRect.Expand(ChildRect) : ChildRect
504   Если (!TreeNode->IsLeaf() && DetailTree->IsItemExpanded(TreeNode))
506     Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
507     Вызывает TreeNode->GetChildren(Children)
508     Вызывает ExpandTickSpacePropertyBoundsRecursive(Children, DetailTree, InOutRect)
```

<a id="sym-1081629"></a>

## SDetailsViewBase::GetTickSpacePropertyBounds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 513 · function

```
FSlateRect SDetailsViewBase::GetTickSpacePropertyBounds(const TSharedRef<FDetailTreeNode> & InDetailTreeNode,bool bIncludeChildren) const
```

AST · строки 513–531

```
515 Объявляет — const TSharedRef<FDetailTreeNode> DetailTreeNode = StaticCastSharedRef<FDetailTreeNode>(InDetailTreeNode);
516 Объявляет — FSlateRect Result{-1,-1,-1,-1};
517 Если (const TSharedPtr<ITableRow> Row = DetailTree->WidgetFromItem(DetailTreeNode))
519   Если (const TSharedPtr<SWidget> Widget = Row->AsWidget())
521     Записывает в Result значение Widget->GetTickSpaceGeometry().GetLayoutBoundingRect()
524 Если (bIncludeChildren && !DetailTreeNode->IsLeaf() && DetailTree->IsItemExpanded(DetailTreeNode))
526   Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
527   Вызывает DetailTreeNode->GetChildren(Children)
528   Вызывает ExpandTickSpacePropertyBoundsRecursive(Children, DetailTree, Result)
530 Возвращает Result
```

<a id="sym-1081630"></a>

## SDetailsViewBase::IsAncestorCollapsed

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 533 · function

```
bool SDetailsViewBase::IsAncestorCollapsed(const TSharedRef<IDetailTreeNode> & Node) const
```

AST · строки 533–544

```
536 Объявляет — bool bIsCollapsed = false;
537 Объявляет — TSharedPtr<FDetailTreeNode> Ancestor = StaticCastSharedRef<FDetailTreeNode>(Node)->GetParentNode().Pin();
538 Цикл с условием — while (!bIsCollapsed && Ancestor)
540   Записывает в bIsCollapsed значение !Ancestor->ShouldShowOnlyChildren() && !DetailTree->IsItemExpanded(Ancestor.ToSharedRef())
541   Записывает в Ancestor значение Ancestor->GetParentNode().Pin()
543 Возвращает bIsCollapsed
```

<a id="sym-1081631"></a>

## SDetailsViewBase::ShowAllAdvancedProperties

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 546 · function

```
void SDetailsViewBase::ShowAllAdvancedProperties()
```

Выполняет присваивание CurrentFilter.bShowAllAdvanced из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 546–549

```
548 Записывает в CurrentFilter.bShowAllAdvanced значение true
```

<a id="sym-1081632"></a>

## SDetailsViewBase::SetOnDisplayedPropertiesChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 551 · function

```
void SDetailsViewBase::SetOnDisplayedPropertiesChanged(FOnDisplayedPropertiesChanged InOnDisplayedPropertiesChangedDelegate)
```

Выполняет присваивание OnDisplayedPropertiesChangedDelegate из InOnDisplayedPropertiesChangedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в OnDisplayedPropertiesChangedDelegate значение InOnDisplayedPropertiesChangedDelegate
```

<a id="sym-1081633"></a>

## SDetailsViewBase::GetHeadNodes

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 556 · function

```
void SDetailsViewBase::GetHeadNodes(TArray<TWeakPtr<FDetailTreeNode>> & OutNodes)
```

AST · строки 556–562

```
558 Перебор — for (TSharedRef<FDetailTreeNode>& Node : RootTreeNodes)
560   Вызывает OutNodes.Add(Node.ToWeakPtr())
```

<a id="sym-1081634"></a>

## SDetailsViewBase::GetRightColumnMinWidth

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 564 · function

```
float SDetailsViewBase::GetRightColumnMinWidth() const
```

AST · строки 564–567

```
566 Возвращает ColumnSizeData.GetRightColumnMinWidth().Get(0)
```

<a id="sym-1081635"></a>

## SDetailsViewBase::SetRightColumnMinWidth

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 569 · function

```
void SDetailsViewBase::SetRightColumnMinWidth(float InMinWidth)
```

Передаёт управление ColumnSizeData.SetRightColumnMinWidth с аргументами InMinWidth. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает ColumnSizeData.SetRightColumnMinWidth(InMinWidth)
```

<a id="sym-1081636"></a>

## SDetailsViewBase::RerunCurrentFilter

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 574 · function

```
void SDetailsViewBase::RerunCurrentFilter()
```

Передаёт управление UpdateFilteredDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081637"></a>

## SDetailsViewBase::GetTreeVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 579 · function

```
EVisibility SDetailsViewBase::GetTreeVisibility() const
```

AST · строки 579–590

```
581 Перебор — for(const FDetailLayoutData& Data : DetailLayouts)
583   Если (Data.DetailLayout.IsValid() && Data.DetailLayout->HasDetails())
585     Возвращает EVisibility::Visible
589 Возвращает DetailTree->IsPendingRefresh() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1081638"></a>

## SDetailsViewBase::GetScrollBarVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 592 · function

```
EVisibility SDetailsViewBase::GetScrollBarVisibility() const
```

AST · строки 592–598

```
594 Объявляет — const bool bHasAnythingToShow = RootTreeNodes.Num() > 0;
595 Объявляет — const bool bIsScrollbarNeeded = DisplayManager.IsValid() ? DisplayManager->GetIsScrollBarNeeded() : true;
596 Объявляет — const bool bShowScrollBar = DetailsViewArgs.bShowScrollBar && bHasAnythingToShow && bIsScrollbarNeeded;
597 Возвращает bShowScrollBar ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1081639"></a>

## SDetailsViewBase::OnGetFilterButtonImageResource

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 601 · function

```
const FSlateBrush * SDetailsViewBase::OnGetFilterButtonImageResource() const
```

AST · строки 601–611

```
603 Если (HasActiveSearch())
605   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.FilterCancel"))
607 Иначе
609   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.FilterSearch"))
```

<a id="sym-1081640"></a>

## SDetailsViewBase::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 613 · function

```
void SDetailsViewBase::EnqueueDeferredAction(FSimpleDelegate & DeferredAction)
```

Передаёт управление DeferredActions.Add с аргументами DeferredAction. Сам вызов записан как отдельная инструкция.

AST · строки 613–616

```
615 Вызывает DeferredActions.Add(DeferredAction)
```

<a id="sym-1081641"></a>

## UE::PropertyEditor::Private::SDetailsViewBase_SetColor

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 621 · function

```
void UE::PropertyEditor::Private::SDetailsViewBase_SetColor(FLinearColor NewColor,TWeakPtr<IPropertyHandle> WeakPropertyHandle)
```

AST · строки 621–641

```
623 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
625   Объявляет — const FProperty* NodeProperty = PropertyHandle->GetProperty();
626   Вызывает check(NodeProperty)
628   Объявляет — const UScriptStruct* Struct = CastField<FStructProperty>(NodeProperty)->Struct;
629   Если (Struct->GetFName() == NAME_Color)
631     Объявляет — const bool bSRGB = true;
632     Объявляет — FColor NewFColor = NewColor.ToFColor(bSRGB);
633     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(NewFColor.ToString(), EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
635   Иначе
637     Вызывает check(Struct->GetFName() == NAME_LinearColor)
638     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(NewColor.ToString(), EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-1081642"></a>

## SDetailsViewBase::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 644 · function

```
void SDetailsViewBase::CreateColorPickerWindow(const TSharedRef<FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

AST · строки 644–690

```
646 Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
647 Вызывает check(Property)
649 Объявляет — FReadAddressList ReadAddresses;
650 Вызывает PropertyEditor->GetPropertyNode()->GetReadAddress(false, ReadAddresses, false)
652 Объявляет — TOptional<FLinearColor> DefaultColor;
653 Объявляет — bool bClampValue = false;
654 Если (ReadAddresses.Num())
656   Цикл — for (int32 ColorIndex = 0; ColorIndex < ReadAddresses.Num(); ++ColorIndex)
658     Объявляет — const uint8* Addr = ReadAddresses.GetAddress(ColorIndex);
659     Если (Addr)
661       Если (CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_Color)
663         Записывает в DefaultColor значение *reinterpret_cast<const FColor*>(Addr)
664         Записывает в bClampValue значение true
666       Иначе
668         Вызывает check(CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor)
669         Записывает в DefaultColor значение *reinterpret_cast<const FLinearColor*>(Addr)
675 Если (DefaultColor.IsSet())
677   Записывает в bHasOpenColorPicker значение true
678   Записывает в ColorPropertyNode значение PropertyEditor->GetPropertyNode()
680   Объявляет — TWeakPtr<IPropertyHandle> WeakPropertyHandle = PropertyEditor->GetPropertyHandle();
681   Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(DefaultColor.GetValue(), FOnLinearColorValueChanged::CreateStatic(&UE::PropertyEditor::Private::SDetailsViewBase_SetColor, WeakPropertyHandle));
682   Записывает в PickerArgs.ParentWidget значение AsShared()
683   Записывает в PickerArgs.bUseAlpha значение bUseAlpha
684   Записывает в PickerArgs.bClampValue значение bClampValue
685   Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
686   Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &SDetailsViewBase::OnColorPickerWindowClosed)
687   Записывает в PickerArgs.OptionalOwningDetailsView значение AsShared()
688   Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1081643"></a>

## SDetailsViewBase::UpdatePropertyMaps

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 692 · function

```
void SDetailsViewBase::UpdatePropertyMaps()
```

AST · строки 692–734

```
694 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsView::UpdatePropertyMaps)
696 Вызывает RootTreeNodes.Empty()
698 Перебор — for(FDetailLayoutData& LayoutData : DetailLayouts)
701   Перебор — for (TSharedPtr<IDetailCustomization>& DetailCustomization : LayoutData.CustomizationClassInstances)
703     Если (DetailCustomization.IsValid())
705       Вызывает DetailCustomization->PendingDelete()
710   Вызывает CustomizationClassInstancesPendingDelete.Append(LayoutData.CustomizationClassInstances)
713   Вызывает DetailLayoutsPendingDelete.Add(LayoutData.DetailLayout)
716 Если (DetailLayouts.Num() > 0)
719   Вызывает SetPendingCleanupTimer()
722 Объявляет — FRootPropertyNodeList& RootPropertyNodes = GetRootNodes();
724 Вызывает DetailLayouts.Empty(RootPropertyNodes.Num())
727 Вызывает DetailLayouts.AddDefaulted(RootPropertyNodes.Num())
729 Цикл — for(int32 RootNodeIndex = 0; RootNodeIndex < RootPropertyNodes.Num(); ++RootNodeIndex)
731   Объявляет — FDetailLayoutData& LayoutData = DetailLayouts[RootNodeIndex];
732   Вызывает UpdateSinglePropertyMap(RootPropertyNodes[RootNodeIndex], LayoutData, false)
```

<a id="sym-1081644"></a>

## SDetailsViewBase::GetExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 736 · function

```
void SDetailsViewBase::GetExpansionState(UStruct * BaseStruct,FStringPrefixTree & OutPrefixTree) const
```

AST · строки 736–746

```
739 Объявляет — TArray<FString> DetailPropertyExpansionStrings;
740 Цикл — for (UStruct* Struct = BaseStruct; Struct && ((BaseStruct == Struct) || (Struct != AActor::StaticClass())); Struct = Struct->GetSuperStruct())
742   Вызывает GConfig->GetSingleLineArray(*GetDetailPropertyExpansionSection(), *GetStructExpansionConfigKey(BaseStruct), DetailPropertyExpansionStrings, GEditorPerProjectIni)
745 Вызывает OutPrefixTree.InsertAll(DetailPropertyExpansionStrings)
```

<a id="sym-1081645"></a>

## SDetailsViewBase::UpdatePropertyMapsWithItemExpansions

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 748 · function

```
void SDetailsViewBase::UpdatePropertyMapsWithItemExpansions()
```

AST · строки 748–782

```
754 Объявляет — TMap<UStruct*, FStringPrefixTree> ExpansionStates;
755 Перебор — for (TSharedPtr<FComplexPropertyNode>& RootPropertyNode : GetRootNodes())
757   Вызывает check(RootPropertyNode.IsValid())
758   Объявляет — UStruct* BaseStruct = GetExpansionStruct(RootPropertyNode.ToSharedRef());
759   Объявляет — FStringPrefixTree& PrefixTree = ExpansionStates.Add(BaseStruct);
760   Вызывает GetExpansionState(BaseStruct, PrefixTree)
763 Перебор — for (const FDetailLayoutData& LayoutData : DetailLayouts)
765   Объявляет — FRootPropertyNodeList& ExternalRootPropertyNodes = LayoutData.DetailLayout->GetExternalRootPropertyNodes();
766   Перебор — for (TSharedPtr<FComplexPropertyNode>& ExternalRootPropertyNode : ExternalRootPropertyNodes)
768     Вызывает check(ExternalRootPropertyNode.IsValid())
769     Объявляет — UStruct* BaseStruct = GetExpansionStruct(ExternalRootPropertyNode.ToSharedRef());
770     Объявляет — FStringPrefixTree& PrefixTree = ExpansionStates.Add(BaseStruct);
771     Вызывает GetExpansionState(BaseStruct, PrefixTree)
776 Вызывает RestoreAllExpandedItems(&ExpansionStates)
778 Вызывает UpdatePropertyMaps()
781 Вызывает RestoreAllExpandedItems(&ExpansionStates)
```

<a id="sym-1081646"></a>

## SDetailsViewBase::UpdateSinglePropertyMap

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 784 · function

```
void SDetailsViewBase::UpdateSinglePropertyMap(TSharedPtr<FComplexPropertyNode> InRootPropertyNode,FDetailLayoutData & LayoutData,bool bIsExternal)
```

AST · строки 784–840

```
787 Вызывает LayoutData.ClassToPropertyMap.Empty()
789 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> DetailLayout = MakeShareable(new FDetailLayoutBuilderImpl(InRootPropertyNode, LayoutData.ClassToPropertyMap, PropertyUtilities.ToSharedRef(), PropertyGenerationUtilities.ToSharedRef(), SharedThis(this), bIsExternal));
790 Записывает в LayoutData.DetailLayout значение DetailLayout
792 Объявляет — TSharedPtr<FComplexPropertyNode> RootPropertyNode = InRootPropertyNode;
793 Вызывает check(RootPropertyNode.IsValid())
795 Объявляет — const bool bEnableFavoriteSystem = IsEngineExitRequested() ? false : DetailsViewArgs.bAllowFavoriteSystem;
797 Объявляет — DetailLayoutHelpers::FUpdatePropertyMapArgs Args;
799 Записывает в Args.LayoutData значение &LayoutData
800 Записывает в Args.InstancedPropertyTypeToDetailLayoutMap значение &InstancedTypeToLayoutMap
801 Записывает в Args.bEnableFavoriteSystem значение bEnableFavoriteSystem
802 Записывает в Args.bUpdateFavoriteSystemOnly значение false
803 Вызывает DetailLayoutHelpers::UpdateSinglePropertyMapRecursive(*RootPropertyNode, NAME_None, RootPropertyNode.Get(), Args)
805 Вызывает DetailLayout->AddEmptyCategoryIfNeeded(RootPropertyNode)
807 Вызывает CustomUpdatePropertyMap(LayoutData.DetailLayout)
813 Если (!bDisableCustomDetailLayouts)
815   Вызывает DetailLayoutHelpers::QueryCustomDetailLayout(LayoutData, InstancedClassToDetailLayoutMap, GenericLayoutDelegate)
818 Если (bEnableFavoriteSystem && InRootPropertyNode->GetInstancesNum() > 0)
820   Объявляет — static const FName FavoritesCategoryName("Favorites");
821   Объявляет — FDetailCategoryImpl& FavoritesCategory = LayoutData.DetailLayout->DefaultCategory(FavoritesCategoryName);
822   Вызывает FavoritesCategory.SetSortOrder(0)
823   Вызывает FavoritesCategory.SetCategoryAsSpecialFavorite()
825   Если (FavoritesCategory.GetNumCustomizations() == 0)
827     Операция — FavoritesCategory.AddCustomRow(NSLOCTEXT("DetailLayoutHelpers", "Favorites", "Favorites")) .WholeRowContent() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("DetailLayoutHelpers", "AddToFavoritesDescription", "Right-click on a property to add it to your Favorites.")) .TextStyle(FAppStyle::Get(), "HintText") ]
839 Вызывает LayoutData.DetailLayout->GenerateDetailLayout()
```

<a id="sym-1081647"></a>

## SDetailsViewBase::OnColorPickerWindowClosed

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 842 · function

```
void SDetailsViewBase::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 842–847

```
845 Записывает в bHasOpenColorPicker значение false
846 Вызывает ColorPropertyNode.Reset()
```

<a id="sym-1081648"></a>

## SDetailsViewBase::SetIsPropertyVisibleDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 849 · function

```
void SDetailsViewBase::SetIsPropertyVisibleDelegate(FIsPropertyVisible InIsPropertyVisible)
```

Выполняет присваивание IsPropertyVisibleDelegate из InIsPropertyVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 849–852

```
851 Записывает в IsPropertyVisibleDelegate значение InIsPropertyVisible
```

<a id="sym-1081649"></a>

## SDetailsViewBase::SetIsPropertyReadOnlyDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 854 · function

```
void SDetailsViewBase::SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly InIsPropertyReadOnly)
```

Выполняет присваивание IsPropertyReadOnlyDelegate из InIsPropertyReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 854–857

```
856 Записывает в IsPropertyReadOnlyDelegate значение InIsPropertyReadOnly
```

<a id="sym-1081650"></a>

## SDetailsViewBase::SetIsCustomRowVisibleDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 859 · function

```
void SDetailsViewBase::SetIsCustomRowVisibleDelegate(FIsCustomRowVisible InIsCustomRowVisible)
```

Выполняет присваивание IsCustomRowVisibleDelegate из InIsCustomRowVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 859–862

```
861 Записывает в IsCustomRowVisibleDelegate значение InIsCustomRowVisible
```

<a id="sym-1081651"></a>

## SDetailsViewBase::SetIsCustomRowReadOnlyDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 864 · function

```
void SDetailsViewBase::SetIsCustomRowReadOnlyDelegate(FIsCustomRowReadOnly InIsCustomRowReadOnly)
```

Выполняет присваивание IsCustomRowReadOnlyDelegate из InIsCustomRowReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 864–867

```
866 Записывает в IsCustomRowReadOnlyDelegate значение InIsCustomRowReadOnly
```

<a id="sym-1081652"></a>

## SDetailsViewBase::SetIsPropertyEditingEnabledDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 869 · function

```
void SDetailsViewBase::SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled IsPropertyEditingEnabled)
```

Выполняет присваивание IsPropertyEditingEnabledDelegate из IsPropertyEditingEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 869–872

```
871 Записывает в IsPropertyEditingEnabledDelegate значение IsPropertyEditingEnabled
```

<a id="sym-1081653"></a>

## SDetailsViewBase::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 874 · function

```
bool SDetailsViewBase::IsPropertyEditingEnabled() const
```

AST · строки 874–878

```
877 Возвращает !IsPropertyEditingEnabledDelegate.IsBound() || IsPropertyEditingEnabledDelegate.Execute()
```

<a id="sym-1081654"></a>

## SDetailsViewBase::SetKeyframeHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 880 · function

```
void SDetailsViewBase::SetKeyframeHandler(TSharedPtr<class IDetailKeyframeHandler> InKeyframeHandler)
```

AST · строки 880–899

```
884 Объявляет — float ExtraWidth = 0;
885 Если (!KeyframeHandler.IsValid() && InKeyframeHandler.IsValid())
887   Записывает в ExtraWidth значение 22
889 Иначе
889   Если (KeyframeHandler.IsValid() && !InKeyframeHandler.IsValid())
891     Записывает в ExtraWidth значение -22
894 Объявляет — const float NewWidth = ColumnSizeData.GetRightColumnMinWidth().Get(0) + ExtraWidth;
895 Вызывает ColumnSizeData.SetRightColumnMinWidth(NewWidth)
897 Записывает в KeyframeHandler значение InKeyframeHandler
898 Вызывает RefreshTree()
```

<a id="sym-1081655"></a>

## SDetailsViewBase::SetExtensionHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 901 · function

```
void SDetailsViewBase::SetExtensionHandler(TSharedPtr<class IDetailPropertyExtensionHandler> InExtensionHandler)
```

Выполняет присваивание ExtensionHandler из InExtensionHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 901–904

```
903 Записывает в ExtensionHandler значение InExtensionHandler
```

<a id="sym-1081656"></a>

## SDetailsViewBase::SetChildrenCustomizationHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 906 · function

```
void SDetailsViewBase::SetChildrenCustomizationHandler(TSharedPtr<IDetailPropertyChildrenCustomizationHandler> InChildrenHandler)
```

Выполняет присваивание ChildrenCustomizationHandler из InChildrenHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 906–909

```
908 Записывает в ChildrenCustomizationHandler значение InChildrenHandler
```

<a id="sym-1081657"></a>

## SDetailsViewBase::SetGenericLayoutDetailsDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 911 · function

```
void SDetailsViewBase::SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance OnGetGenericDetails)
```

Выполняет присваивание GenericLayoutDelegate из OnGetGenericDetails. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 911–914

```
913 Записывает в GenericLayoutDelegate значение OnGetGenericDetails
```

<a id="sym-1081658"></a>

## SDetailsViewBase::RefreshRootObjectVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 916 · function

```
void SDetailsViewBase::RefreshRootObjectVisibility()
```

Передаёт управление RerunCurrentFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 916–919

```
918 Вызывает RerunCurrentFilter()
```

<a id="sym-1081659"></a>

## SDetailsViewBase::GetThumbnailPool

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 921 · function

```
TSharedPtr<FAssetThumbnailPool> SDetailsViewBase::GetThumbnailPool() const
```

AST · строки 921–924

```
923 Возвращает UThumbnailManager::Get().GetSharedThumbnailPool()
```

<a id="sym-1081660"></a>

## SDetailsViewBase::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 926 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & SDetailsViewBase::GetClassViewerFilters() const
```

Границы Ctags · строки 926–929

```
928 Возвращает ClassViewerFilters
```

<a id="sym-1081661"></a>

## SDetailsViewBase::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 931 · function

```
void SDetailsViewBase::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление OnFinishedChangingPropertiesDelegate.Broadcast с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 931–934

```
933 Вызывает OnFinishedChangingPropertiesDelegate.Broadcast(PropertyChangedEvent)
```

<a id="sym-1081662"></a>

## SDetailsViewBase::RequestItemExpanded

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 936 · function

```
void SDetailsViewBase::RequestItemExpanded(TSharedRef<FDetailTreeNode> TreeNode,bool bExpand)
```

Передаёт управление FilteredNodesRequestingExpansionState.Add с аргументами TreeNode, bExpand. Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает FilteredNodesRequestingExpansionState.Add(TreeNode, bExpand)
```

<a id="sym-1081663"></a>

## SDetailsViewBase::RefreshTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 941 · function

```
void SDetailsViewBase::RefreshTree()
```

AST · строки 941–949

```
943 Если (OnDisplayedPropertiesChangedDelegate.IsBound())
945   Вызывает OnDisplayedPropertiesChangedDelegate.Execute()
948 Вызывает DetailTree->RequestTreeRefresh()
```

<a id="sym-1081664"></a>

## SDetailsViewBase::RequestForceRefresh

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 951 · function

```
void SDetailsViewBase::RequestForceRefresh()
```

Передаёт управление SetPendingRefreshTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 951–954

```
953 Вызывает SetPendingRefreshTimer()
```

<a id="sym-1081665"></a>

## SDetailsViewBase::SaveCustomExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 956 · function

```
void SDetailsViewBase::SaveCustomExpansionState(const FString & NodePath,bool bIsExpanded)
```

AST · строки 956–966

```
958 Если (bIsExpanded)
960   Вызывает ExpandedDetailNodes.Insert(NodePath)
962 Иначе
964   Вызывает ExpandedDetailNodes.Remove(NodePath)
```

<a id="sym-1081666"></a>

## SDetailsViewBase::GetCustomSavedExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 968 · function

```
bool SDetailsViewBase::GetCustomSavedExpansionState(const FString & NodePath) const
```

Возвращает результат ExpandedDetailNodes.Contains с аргументами NodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает ExpandedDetailNodes.Contains(NodePath)
```

<a id="sym-1081667"></a>

## SDetailsViewBase::GetViewIdentifier

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 973 · function

```
FName SDetailsViewBase::GetViewIdentifier() const
```

AST · строки 973–976

```
975 Возвращает DetailsViewArgs.ViewIdentifier
```

<a id="sym-1081668"></a>

## SDetailsViewBase::GetExpansionPersistenceMethod

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 978 · function

```
FDetailsViewArgs::EExpansionPersistenceMethod SDetailsViewBase::GetExpansionPersistenceMethod() const
```

AST · строки 978–981

```
980 Возвращает DetailsViewArgs.ExpansionPersistenceMethod
```

<a id="sym-1081669"></a>

## SDetailsViewBase::IsPropertyVisible

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 983 · function

```
bool SDetailsViewBase::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 983–986

```
985 Возвращает IsPropertyVisibleDelegate.IsBound() ? IsPropertyVisibleDelegate.Execute(PropertyAndParent) : true
```

<a id="sym-1081670"></a>

## SDetailsViewBase::IsPropertyReadOnly

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 988 · function

```
bool SDetailsViewBase::IsPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 988–991

```
990 Возвращает IsPropertyReadOnlyDelegate.IsBound() ? IsPropertyReadOnlyDelegate.Execute(PropertyAndParent) : false
```

<a id="sym-1081671"></a>

## SDetailsViewBase::IsCustomRowVisible

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 993 · function

```
bool SDetailsViewBase::IsCustomRowVisible(FName InRowName,FName InParentName) const
```

AST · строки 993–996

```
995 Возвращает IsCustomRowVisibleDelegate.IsBound() ? IsCustomRowVisibleDelegate.Execute(InRowName, InParentName) : true
```

<a id="sym-1081672"></a>

## SDetailsViewBase::IsCustomRowReadOnly

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 998 · function

```
bool SDetailsViewBase::IsCustomRowReadOnly(FName InRowName,FName InParentName) const
```

AST · строки 998–1001

```
1000 Возвращает IsCustomRowReadOnlyDelegate.IsBound() ? IsCustomRowReadOnlyDelegate.Execute(InRowName, InParentName) : false
```

<a id="sym-1081673"></a>

## SDetailsViewBase::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1003 · function

```
TSharedPtr<IPropertyUtilities> SDetailsViewBase::GetPropertyUtilities()
```

AST · строки 1003–1006

```
1005 Возвращает PropertyUtilities
```

<a id="sym-1081674"></a>

## SDetailsViewBase::GetConstViewConfig

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1008 · function

```
const FDetailsViewConfig * SDetailsViewBase::GetConstViewConfig() const
```

AST · строки 1008–1016

```
1010 Если (DetailsViewArgs.ViewIdentifier.IsNone())
1012   Возвращает nullptr
1015 Возвращает UDetailsConfig::Get()->Views.Find(DetailsViewArgs.ViewIdentifier)
```

<a id="sym-1081675"></a>

## SDetailsViewBase::GetMutableViewConfig

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1018 · function

```
FDetailsViewConfig * SDetailsViewBase::GetMutableViewConfig()
```

AST · строки 1018–1026

```
1020 Если (DetailsViewArgs.ViewIdentifier.IsNone())
1022   Возвращает nullptr
1025 Возвращает &UDetailsConfig::Get()->Views.FindOrAdd(DetailsViewArgs.ViewIdentifier)
```

<a id="sym-1081676"></a>

## SDetailsViewBase::SaveViewConfig

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1028 · function

```
void SDetailsViewBase::SaveViewConfig()
```

AST · строки 1028–1031

```
1030 Вызывает UDetailsConfig::Get()->SaveEditorConfig()
```

<a id="sym-1081677"></a>

## SDetailsViewBase::OnShowOnlyModifiedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1033 · function

```
void SDetailsViewBase::OnShowOnlyModifiedClicked()
```

AST · строки 1033–1045

```
1035 Записывает в CurrentFilter.bShowOnlyModified значение !CurrentFilter.bShowOnlyModified
1037 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1038 Если (ViewConfig != nullptr)
1040   Записывает в ViewConfig->bShowOnlyModified значение CurrentFilter.bShowOnlyModified
1041   Вызывает SaveViewConfig()
1044 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081678"></a>

## SDetailsViewBase::OnCustomFilterClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1047 · function

```
void SDetailsViewBase::OnCustomFilterClicked()
```

AST · строки 1047–1054

```
1049 Если (CustomFilterDelegate.IsBound())
1051   Вызывает CustomFilterDelegate.Execute()
1052   Записывает в bCustomFilterActive значение !bCustomFilterActive
```

<a id="sym-1081679"></a>

## SDetailsViewBase::OnShowAllAdvancedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1056 · function

```
void SDetailsViewBase::OnShowAllAdvancedClicked()
```

AST · строки 1056–1068

```
1058 Записывает в CurrentFilter.bShowAllAdvanced значение !CurrentFilter.bShowAllAdvanced
1060 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1061 Если (ViewConfig != nullptr)
1063   Записывает в ViewConfig->bShowAllAdvanced значение CurrentFilter.bShowAllAdvanced
1064   Вызывает SaveViewConfig()
1067 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081680"></a>

## SDetailsViewBase::OnShowOnlyAllowedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1070 · function

```
void SDetailsViewBase::OnShowOnlyAllowedClicked()
```

AST · строки 1070–1075

```
1072 Записывает в CurrentFilter.bShowOnlyAllowed значение !CurrentFilter.bShowOnlyAllowed
1074 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081681"></a>

## SDetailsViewBase::OnShowAllChildrenIfCategoryMatchesClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1077 · function

```
void SDetailsViewBase::OnShowAllChildrenIfCategoryMatchesClicked()
```

AST · строки 1077–1089

```
1079 Записывает в CurrentFilter.bShowAllChildrenIfCategoryMatches значение !CurrentFilter.bShowAllChildrenIfCategoryMatches
1081 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1082 Если (ViewConfig != nullptr)
1084   Записывает в ViewConfig->bShowAllChildrenIfCategoryMatches значение CurrentFilter.bShowAllChildrenIfCategoryMatches
1085   Вызывает SaveViewConfig()
1088 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081682"></a>

## SDetailsViewBase::OnShowKeyableClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1091 · function

```
void SDetailsViewBase::OnShowKeyableClicked()
```

AST · строки 1091–1102

```
1093 Записывает в CurrentFilter.bShowOnlyKeyable значение !CurrentFilter.bShowOnlyKeyable
1095 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1096 Если (ViewConfig != nullptr)
1098   Записывает в ViewConfig->bShowOnlyKeyable значение CurrentFilter.bShowOnlyKeyable
1099   Вызывает SaveViewConfig()
1101 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081683"></a>

## SDetailsViewBase::OnShowAnimatedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1104 · function

```
void SDetailsViewBase::OnShowAnimatedClicked()
```

AST · строки 1104–1116

```
1106 Записывает в CurrentFilter.bShowOnlyAnimated значение !CurrentFilter.bShowOnlyAnimated
1108 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1109 Если (ViewConfig != nullptr)
1111   Записывает в ViewConfig->bShowOnlyAnimated значение CurrentFilter.bShowOnlyAnimated
1112   Вызывает SaveViewConfig()
1115 Вызывает UpdateFilteredDetails()
```

<a id="sym-1081684"></a>

## SDetailsViewBase::OnFilterTextChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1119 · function

```
void SDetailsViewBase::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1119–1122

```
1121 Вызывает FilterView(InFilterText.ToString())
```

<a id="sym-1081685"></a>

## SDetailsViewBase::OnFilterTextCommitted

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1124 · function

```
void SDetailsViewBase::OnFilterTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

AST · строки 1124–1132

```
1126 Если (InCommitType == ETextCommit::OnCleared)
1128   Вызывает SearchBox->SetText(FText::GetEmpty())
1129   Вызывает OnFilterTextChanged(FText::GetEmpty())
1130   Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
```

<a id="sym-1081686"></a>

## SDetailsViewBase::GetNameAreaWidget

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1134 · function

```
TSharedPtr<SWidget> SDetailsViewBase::GetNameAreaWidget()
```

Выбирает возвращаемое выражение по условию DetailsViewArgs.bCustomNameAreaLocation. При истинном условии вычисляется NameArea, при ложном — nullptr.

AST · строки 1134–1137

```
1136 Возвращает DetailsViewArgs.bCustomNameAreaLocation ? NameArea : nullptr
```

<a id="sym-1081687"></a>

## SDetailsViewBase::SetNameAreaCustomContent

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1139 · function

```
void SDetailsViewBase::SetNameAreaCustomContent(TSharedRef<SWidget> & InCustomContent)
```

Передаёт управление NameArea->SetCustomContent с аргументами InCustomContent. Сам вызов записан как отдельная инструкция.

AST · строки 1139–1142

```
1141 Вызывает NameArea->SetCustomContent(InCustomContent)
```

<a id="sym-1081688"></a>

## SDetailsViewBase::GetFilterAreaWidget

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1144 · function

```
TSharedPtr<SWidget> SDetailsViewBase::GetFilterAreaWidget()
```

Выбирает возвращаемое выражение по условию DetailsViewArgs.bCustomFilterAreaLocation. При истинном условии вычисляется FilterRow, при ложном — nullptr.

AST · строки 1144–1147

```
1146 Возвращает DetailsViewArgs.bCustomFilterAreaLocation ? FilterRow : nullptr
```

<a id="sym-1081689"></a>

## SDetailsViewBase::GetHostCommandList

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1149 · function

```
TSharedPtr<FUICommandList> SDetailsViewBase::GetHostCommandList() const
```

AST · строки 1149–1152

```
1151 Возвращает DetailsViewArgs.HostCommandList
```

<a id="sym-1081690"></a>

## SDetailsViewBase::GetHostTabManager

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1154 · function

```
TSharedPtr<FTabManager> SDetailsViewBase::GetHostTabManager() const
```

AST · строки 1154–1157

```
1156 Возвращает DetailsViewArgs.HostTabManager
```

<a id="sym-1081691"></a>

## SDetailsViewBase::SetHostTabManager

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1159 · function

```
void SDetailsViewBase::SetHostTabManager(TSharedPtr<FTabManager> InTabManager)
```

Выполняет присваивание DetailsViewArgs.HostTabManager из InTabManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1159–1162

```
1161 Записывает в DetailsViewArgs.HostTabManager значение InTabManager
```

<a id="sym-1081692"></a>

## SDetailsViewBase::FilterView

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1169 · function

```
void SDetailsViewBase::FilterView(const FString & InFilter)
```

AST · строки 1169–1193

```
1171 Объявляет — bool bHadActiveFilter = CurrentFilter.FilterStrings.Num() > 0;
1173 Объявляет — TArray<FString> CurrentFilterStrings;
1175 Объявляет — FString ParseString = InFilter;
1177 Вызывает ParseString.TrimStartAndEndInline()
1178 Вызывает ParseString.ParseIntoArray(CurrentFilterStrings, TEXT(" "), true)
1180 Записывает в CurrentFilter.FilterStrings значение CurrentFilterStrings
1182 Если (!bHadActiveFilter && CurrentFilter.FilterStrings.Num() > 0)
1184   Вызывает SavePreSearchExpandedItems()
1187 Вызывает UpdateFilteredDetails()
1189 Если (bHadActiveFilter && CurrentFilter.FilterStrings.Num() == 0)
1191   Вызывает RestorePreSearchExpandedItems()
```

<a id="sym-1081693"></a>

## SDetailsViewBase::GetFilterBoxVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1195 · function

```
EVisibility SDetailsViewBase::GetFilterBoxVisibility() const
```

AST · строки 1195–1208

```
1197 Объявляет — EVisibility Result = EVisibility::Collapsed;
1199 Если (DetailsViewArgs.bAllowSearch && IsConnected())
1201   Если (RootTreeNodes.Num() > 0 || HasActiveSearch() || !CurrentFilter.IsEmptyFilter())
1203     Записывает в Result значение EVisibility::Visible
1207 Возвращает Result
```

<a id="sym-1081694"></a>

## SDetailsViewBase::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1210 · function

```
bool SDetailsViewBase::SupportsKeyboardFocus() const
```

AST · строки 1210–1213

```
1212 Возвращает DetailsViewArgs.bSearchInitialKeyFocus && SearchBox->SupportsKeyboardFocus() && GetFilterBoxVisibility() == EVisibility::Visible
```

<a id="sym-1081695"></a>

## SDetailsViewBase::OnFocusReceived

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1215 · function

```
FReply SDetailsViewBase::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 1215–1225

```
1217 Объявляет — FReply Reply = FReply::Handled();
1219 Если (InFocusEvent.GetCause() != EFocusCause::Cleared)
1221   Вызывает Reply.SetUserFocus(SearchBox.ToSharedRef(), InFocusEvent.GetCause())
1224 Возвращает Reply
```

<a id="sym-1081696"></a>

## SDetailsViewBase::SetPendingCleanupTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1227 · function

```
void SDetailsViewBase::SetPendingCleanupTimer()
```

AST · строки 1227–1237

```
1229 Если (!bPendingCleanupTimerSet)
1231   Если (GEditor && GEditor->IsTimerManagerValid())
1233     Записывает в bPendingCleanupTimerSet значение true
1234     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDetailsViewBase::HandlePendingCleanupTimer))
```

<a id="sym-1081697"></a>

## SDetailsViewBase::HandlePendingCleanupTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1239 · function

```
void SDetailsViewBase::HandlePendingCleanupTimer()
```

AST · строки 1239–1252

```
1241 Записывает в bPendingCleanupTimerSet значение false
1243 Вызывает HandlePendingCleanup()
1245 Цикл — for (auto It = FilteredNodesRequestingExpansionState.CreateIterator(); It; ++It)
1247   Если (!It->Key.IsValid())
1249     Вызывает It.RemoveCurrent()
```

<a id="sym-1081698"></a>

## SDetailsViewBase::HandlePendingCleanup

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1254 · function

```
void SDetailsViewBase::HandlePendingCleanup()
```

AST · строки 1254–1277

```
1256 Цикл — for (int32 i = 0; i < CustomizationClassInstancesPendingDelete.Num(); ++i)
1258   Вызывает ensure(CustomizationClassInstancesPendingDelete[i].IsUnique())
1262 Перебор — for ( TSharedPtr<FComplexPropertyNode>& PendingKillNode : RootNodesPendingKill )
1264   Если ( PendingKillNode.IsValid() )
1266     Вызывает PendingKillNode->Disconnect()
1267     Вызывает PendingKillNode.Reset()
1270 Вызывает RootNodesPendingKill.Empty()
1273 Вызывает CustomizationClassInstancesPendingDelete.Empty()
1276 Вызывает DetailLayoutsPendingDelete.Empty()
```

<a id="sym-1081699"></a>

## SDetailsViewBase::SetPendingRefreshTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1279 · function

```
void SDetailsViewBase::SetPendingRefreshTimer()
```

AST · строки 1279–1288

```
1281 Если (!PendingRefreshTimerHandle.IsValid())
1283   Если (GEditor && GEditor->IsTimerManagerValid())
1285     Записывает в PendingRefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDetailsViewBase::HandlePendingRefreshTimer))
```

<a id="sym-1081700"></a>

## SDetailsViewBase::ClearPendingRefreshTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1290 · function

```
void SDetailsViewBase::ClearPendingRefreshTimer()
```

AST · строки 1290–1300

```
1292 Если (PendingRefreshTimerHandle.IsValid())
1294   Если (GEditor && GEditor->IsTimerManagerValid())
1296     Вызывает GEditor->GetTimerManager()->ClearTimer(PendingRefreshTimerHandle)
1298   Вызывает PendingRefreshTimerHandle.Invalidate()
```

<a id="sym-1081701"></a>

## SDetailsViewBase::HandlePendingRefreshTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1302 · function

```
void SDetailsViewBase::HandlePendingRefreshTimer()
```

AST · строки 1302–1306

```
1304 Вызывает PendingRefreshTimerHandle.Invalidate()
1305 Вызывает ForceRefresh()
```

<a id="sym-1081702"></a>

## SDetailsViewBase::Tick

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1309 · function

```
void SDetailsViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST с фрагментами · строки 1309–1499

```
1311 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsViewBase::Tick)
1313 Вызывает HandlePendingCleanup()
1315 Объявляет — FDetailsViewConfig* ViewConfig = GetMutableViewConfig();
1316 Если (ViewConfig != nullptr && ViewConfig->ValueColumnWidth != ColumnSizeData.GetValueColumnWidth().Get(0))
1319   Записывает в ViewConfig->ValueColumnWidth значение ColumnSizeData.GetValueColumnWidth().Get(0)
1320   Вызывает SaveViewConfig()
1323 Объявляет — FRootPropertyNodeList& RootPropertyNodes = GetRootNodes();
1325 Объявляет — bool bHadDeferredActions = DeferredActions.Num() > 0;
1326 Объявляет — bool bDidPurgeObjects = false;
1327 Объявляет — auto PreProcessRootNode = [bHadDeferredActions, &bDidPurgeObjects, this](TSharedPtr<FComplexPropertyNode> RootPropertyNode) { check(RootPropertyNode.IsValid()); // Purge any objects that are marked pending kill from the object list if (FObjectPropertyNode* ObjectRoot = RootPropertyNode->AsObjectNode()) { bDidPurgeObjects |= ObjectRoot->PurgeKilledObjects(); } if (bHadDeferredActions) { // Any deferred actions are likely to cause the node tree to be at least partially rebuilt // Save the expansion state of existing nodes so we can expand them later SaveExpandedItems(RootPropertyNode.ToSharedRef()); } };
1345 Перебор — for (TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1347   Вызывает PreProcessRootNode(RootPropertyNode)
1350 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
1352   Объявляет — FRootPropertyNodeList& ExternalRootPropertyNodes = LayoutData.DetailLayout->GetExternalRootPropertyNodes();
1353   Перебор — for (TSharedPtr<FComplexPropertyNode>& ExternalRootPropertyNode : ExternalRootPropertyNodes)
1355     Вызывает PreProcessRootNode(ExternalRootPropertyNode)
1359 Если (bHadDeferredActions)
1363   Записывает в bRunningDeferredActions значение true
1364   Операция — ON_SCOPE_EXIT{ bRunningDeferredActions = false; }
1366   Объявляет — TArray<FSimpleDelegate> DeferredActionsCopy;
1368   Тело цикла — do
1371     Записывает в DeferredActionsCopy значение MoveTemp(DeferredActions)
1372     Вызывает DeferredActions.Reset()
1375     Перебор — for (const FSimpleDelegate& DeferredAction : DeferredActionsCopy)
1377       Вызывает DeferredAction.ExecuteIfBound()
1368   Условие продолжения — (DeferredActions.Num() > 0)
1382   Вызывает RestoreAllExpandedItems()
1385 Объявляет — TSharedPtr<FComplexPropertyNode> LastRootPendingKill;
1386 Если (RootNodesPendingKill.Num() > 0 )
1388   Записывает в LastRootPendingKill значение RootNodesPendingKill.Last()
1391 Объявляет — bool bValidateExternalNodes = true;
1393 Объявляет — int32 FoundIndex = RootPropertyNodes.Find(LastRootPendingKill);
1394 Объявляет — bool bUpdateFilteredDetails = false;
1395 Если (FoundIndex != INDEX_NONE || bDidPurgeObjects)
1398   Вызывает ForceRefresh()
1401   Записывает в bValidateExternalNodes значение false
1403 Иначе
1405   Если (CustomValidatePropertyNodesFunction.IsBound())
1407     Объявляет — bool bIsValid = CustomValidatePropertyNodesFunction.Execute(RootPropertyNodes);
1409   Иначе
1411     Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1413       Объявляет — EPropertyDataValidationResult Result = RootPropertyNode->EnsureDataIsValid();
1414       Если (Result == EPropertyDataValidationResult::PropertiesChanged || Result == EPropertyDataValidationResult::EditInlineNewValueChanged)
1416         Вызывает UpdatePropertyMaps()
1417         Записывает в bUpdateFilteredDetails значение true
1419       Иначе
1419         Если (Result == EPropertyDataValidationResult::ArraySizeChanged)
1421           Записывает в bUpdateFilteredDetails значение true
1423         Иначе
1423           Если (Result == EPropertyDataValidationResult::ChildrenRebuilt)
1425             Вызывает RootPropertyNode->MarkChildrenAsRebuilt()
1427             Записывает в bUpdateFilteredDetails значение true
1429           Иначе
1429             Если (Result == EPropertyDataValidationResult::ObjectInvalid)
1431               Записывает в bValidateExternalNodes значение false
1433               Вызывает ForceRefresh()
1434               Выходит из ближайшего цикла или switch — break;
1440 Если (bValidateExternalNodes)
1442   Перебор — for (const FDetailLayoutData& LayoutData : DetailLayouts)
1444     Перебор — for (const TSharedPtr<FComplexPropertyNode>& PropertyNode : LayoutData.DetailLayout->GetExternalRootPropertyNodes())
1446       Объявляет — EPropertyDataValidationResult Result = PropertyNode->EnsureDataIsValid();
1447       Если (Result == EPropertyDataValidationResult::PropertiesChanged || Result == EPropertyDataValidationResult::EditInlineNewValueChanged)
1450         Вызывает LayoutData.DetailLayout->ClearExternalRootPropertyNodes()
1452         Вызывает UpdatePropertyMaps()
1453         Записывает в bUpdateFilteredDetails значение true
1455         Выходит из ближайшего цикла или switch — break;
1457       Иначе
1457         Если (Result == EPropertyDataValidationResult::ArraySizeChanged || Result == EPropertyDataValidationResult::ChildrenRebuilt)
1459           Записывает в bUpdateFilteredDetails значение true
1465 Если (bUpdateFilteredDetails)
1467   Вызывает UpdateFilteredDetails()
1470 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
1472   Если (LayoutData.DetailLayout.IsValid())
1474     Вызывает LayoutData.DetailLayout->Tick(InDeltaTime)
1478 Если (!ColorPropertyNode.IsValid() && bHasOpenColorPicker)
1481   Вызывает DestroyColorPicker()
1482   Записывает в bHasOpenColorPicker значение false
1485 Если (FilteredNodesRequestingExpansionState.Num() > 0)
1488   Цикл — for (TMap<TWeakPtr<FDetailTreeNode>, bool>::TConstIterator It(FilteredNodesRequestingExpansionState); It; ++It)
1490     Объявляет — TSharedPtr<FDetailTreeNode> DetailTreeNode = It.Key().Pin();
1491     Если (DetailTreeNode.IsValid())
1493       Вызывает DetailTree->SetItemExpansion(DetailTreeNode.ToSharedRef(), It.Value())
1497   Вызывает FilteredNodesRequestingExpansionState.Empty()
```

<a id="sym-1081703"></a>

## SDetailsViewBase::Tick::__anon42ad2ca00202

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1328 · function

```
SDetailsViewBase::Tick::__anon42ad2ca00202(TSharedPtr<FComplexPropertyNode> RootPropertyNode)
```

Лямбда AST · строки 1328–1343

```
1327 Захват лямбды — [bHadDeferredActions, &bDidPurgeObjects, this]
1329 Вызывает check(RootPropertyNode.IsValid())
1332 Если (FObjectPropertyNode* ObjectRoot = RootPropertyNode->AsObjectNode())
1334   Обновляет bDidPurgeObjects операцией |= с ObjectRoot->PurgeKilledObjects()
1337 Если (bHadDeferredActions)
1341   Вызывает SaveExpandedItems(RootPropertyNode.ToSharedRef())
```

<a id="sym-1081704"></a>

## SDetailsViewBase::OnKeyDown

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1501 · function

```
FReply SDetailsViewBase::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1501–1509

```
1503 Если (InternalCommands.IsValid() && InternalCommands->ProcessCommandBindings(InKeyEvent))
1505   Возвращает FReply::Handled()
1508 Возвращает IDetailsViewPrivate::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-1081705"></a>

## SDetailsViewBase::FAnimatingNodeCollection::FAnimatingNodeCollection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1511 · function

```
SDetailsViewBase::FAnimatingNodeCollection::FAnimatingNodeCollection(const TConstArrayView<TSharedPtr<FPropertyPath>> & InNodePaths,const FGuid & InBatchId)
```

Границы Ctags · строки 1511–1531

```
1518 Если (!InBatchId.IsValid())
1520   Объявляет — FGuid CombinedBatchId;
1521   Перебор — for (const TSharedPtr<FPropertyPath>& NodePath : NodePaths)
1523     Если (NodePath.IsValid())
1525       Записывает в CombinedBatchId значение FGuid::Combine(CombinedBatchId, GetIdForNodePath(NodePath))
1529   Записывает в BatchId значение CombinedBatchId
```

<a id="sym-1081706"></a>

## SDetailsViewBase::FAnimatingNodeCollection::GetIdForNodePath

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1533 · function

```
FGuid SDetailsViewBase::FAnimatingNodeCollection::GetIdForNodePath(const TSharedPtr<FPropertyPath> & InNodePath)
```

Границы Ctags · строки 1533–1536

```
1535 Возвращает InNodePath.IsValid() ? FGuid::NewDeterministicGuid(InNodePath->ToString()) : FGuid()
```

<a id="sym-1081707"></a>

## SDetailsViewBase::FAnimatingNodeCollection::IsValid

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1538 · function

```
bool SDetailsViewBase::FAnimatingNodeCollection::IsValid() const
```

Границы Ctags · строки 1538–1545

```
1540 Возвращает Algo::AllOf(NodePaths, [](const TSharedPtr<FPropertyPath>& InNodePath) { return InNodePath.IsValid(); })
```

<a id="sym-1081708"></a>

## SDetailsViewBase::FAnimatingNodeCollection::IsValid::__anon42ad2ca00302

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1542 · function

```
SDetailsViewBase::FAnimatingNodeCollection::IsValid::__anon42ad2ca00302(const TSharedPtr<FPropertyPath>& InNodePath)
```

Лямбда AST · строки 1542–1544

```
1541 Захват лямбды — []
1543 Возвращает InNodePath.IsValid()
```

<a id="sym-1081709"></a>

## SDetailsViewBase::FAnimatingNodeCollection::ResetElapsedSeconds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1547 · function

```
void SDetailsViewBase::FAnimatingNodeCollection::ResetElapsedSeconds()
```

Границы Ctags · строки 1547–1550

```
1549 Записывает в CreationTime значение FPlatformTime::Seconds()
```

<a id="sym-1081710"></a>

## SDetailsViewBase::FAnimatingNodeCollection::GetElapsedSeconds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1552 · function

```
float SDetailsViewBase::FAnimatingNodeCollection::GetElapsedSeconds() const
```

Границы Ctags · строки 1552–1555

```
1554 Возвращает FPlatformTime::Seconds() - CreationTime
```

<a id="sym-1081711"></a>

## GetExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1563 · function

```
void GetExpandedItems(TSharedPtr<FPropertyNode> InPropertyNode,FStringPrefixTree & OutExpandedItems)
```

AST · строки 1563–1579

```
1565 Если (InPropertyNode->HasNodeFlags(EPropertyNodeFlags::Expanded))
1567   Объявляет — const bool bWithArrayIndex = true;
1568   Объявляет — FString Path;
1569   Вызывает Path.Empty(128)
1570   Вызывает InPropertyNode->GetQualifiedName(Path, bWithArrayIndex)
1572   Вызывает OutExpandedItems.Insert(Path)
1575 Цикл — for (int32 ChildIndex = 0; ChildIndex < InPropertyNode->GetNumChildNodes(); ++ChildIndex)
1577   Вызывает GetExpandedItems(InPropertyNode->GetChildNode(ChildIndex), OutExpandedItems)
```

<a id="sym-1081712"></a>

## SetExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1587 · function

```
void SetExpandedItems(TSharedPtr<FPropertyNode> InPropertyNode,const FStringPrefixTree & InExpandedItems,bool bCollapseRest)
```

AST · строки 1587–1610

```
1589 Объявляет — const bool bWithArrayIndex = true;
1590 Объявляет — FString Path;
1591 Вызывает Path.Empty(128)
1592 Вызывает InPropertyNode->GetQualifiedName(Path, bWithArrayIndex)
1594 Если (InExpandedItems.Contains(Path))
1596   Вызывает InPropertyNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
1598 Иначе
1598   Если (bCollapseRest)
1600     Вызывает InPropertyNode->SetNodeFlags(EPropertyNodeFlags::Expanded, false)
1603 Если (InExpandedItems.AnyStartsWith(Path))
1605   Цикл — for (int32 NodeIndex = 0; NodeIndex < InPropertyNode->GetNumChildNodes(); ++NodeIndex)
1607     Вызывает SetExpandedItems(InPropertyNode->GetChildNode(NodeIndex), InExpandedItems, bCollapseRest)
```

<a id="sym-1081713"></a>

## SDetailsViewBase::GetDetailPropertyExpansionSection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1612 · function

```
const FString & SDetailsViewBase::GetDetailPropertyExpansionSection() const
```

Границы Ctags · строки 1612–1624

```
1614 Если (DetailsViewArgs.ExpansionPersistenceMethod == FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier)
1616   Возвращает TransientPerViewDetailPropertyExpansion
1618 Иначе
1618   Если (DetailsViewArgs.ExpansionPersistenceMethod == FDetailsViewArgs::EExpansionPersistenceMethod::PersistentPerViewIdentifier)
1620     Возвращает PersistentPerViewDetailPropertyExpansion
1623 Возвращает DetailPropertyExpansion
```

<a id="sym-1081714"></a>

## SDetailsViewBase::GetDetailCustomWidgetExpansionSection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1626 · function

```
const FString & SDetailsViewBase::GetDetailCustomWidgetExpansionSection() const
```

Границы Ctags · строки 1626–1638

```
1628 Если (DetailsViewArgs.ExpansionPersistenceMethod == FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier)
1630   Возвращает TransientPerViewDetailCustomWidgetExpansion
1632 Иначе
1632   Если (DetailsViewArgs.ExpansionPersistenceMethod == FDetailsViewArgs::EExpansionPersistenceMethod::PersistentPerViewIdentifier)
1634     Возвращает PersistentPerViewDetailCustomWidgetExpansion
1637 Возвращает DetailCustomWidgetExpansion
```

<a id="sym-1081715"></a>

## SDetailsViewBase::GetStructExpansionConfigKey

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1640 · function

```
FString SDetailsViewBase::GetStructExpansionConfigKey(UStruct * InStruct) const
```

AST · строки 1640–1656

```
1642 Если (DetailsViewArgs.ExpansionPersistenceMethod == FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier || DetailsViewArgs.ExpansionPersistenceMethod == FDetailsViewArgs::EExpansionPersistenceMethod::PersistentPerViewIdentifier)
1645   Если (ensure(!DetailsViewArgs.ViewIdentifier.IsNone()))
1647     Объявляет — TStringBuilder<128> ViewIdentifierString;
1648     Вызывает ViewIdentifierString.Append(DetailsViewArgs.ViewIdentifier.ToString())
1649     Вызывает ViewIdentifierString.Append(".")
1650     Вызывает ViewIdentifierString.Append(InStruct->GetName())
1651     Возвращает ViewIdentifierString.ToString()
1655 Возвращает InStruct->GetName()
```

<a id="sym-1081716"></a>

## SDetailsViewBase::SavePreSearchExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1658 · function

```
void SDetailsViewBase::SavePreSearchExpandedItems()
```

AST · строки 1658–1691

```
1660 Вызывает PreSearchExpandedItems.Clear()
1662 Объявляет — FRootPropertyNodeList& RootPropertyNodes = GetRootNodes();
1664 Перебор — for (TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1666   Вызывает GetExpandedItems(RootPropertyNode.ToSharedRef(), PreSearchExpandedItems)
1669 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
1671   Объявляет — FRootPropertyNodeList& ExternalRootPropertyNodes = LayoutData.DetailLayout->GetExternalRootPropertyNodes();
1672   Перебор — for (TSharedPtr<FComplexPropertyNode>& ExternalRootPropertyNode : ExternalRootPropertyNodes)
1674     Вызывает GetExpandedItems(ExternalRootPropertyNode.ToSharedRef(), PreSearchExpandedItems)
1678 Вызывает PreSearchExpandedCategories.Clear()
1680 Перебор — for (const TSharedRef<FDetailTreeNode>& RootNode : RootTreeNodes)
1682   Если (RootNode->GetNodeType() == EDetailNodeType::Category)
1684     Объявляет — FDetailCategoryImpl& Category = (FDetailCategoryImpl&) RootNode.Get();
1685     Если (Category.ShouldBeExpanded())
1687       Вызывает PreSearchExpandedCategories.Insert(Category.GetCategoryPathName())
```

<a id="sym-1081717"></a>

## SDetailsViewBase::RestorePreSearchExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1693 · function

```
void SDetailsViewBase::RestorePreSearchExpandedItems()
```

AST · строки 1693–1725

```
1695 Объявляет — FRootPropertyNodeList& RootPropertyNodes = GetRootNodes();
1697 Перебор — for (TSharedPtr<FComplexPropertyNode>& RootPropertyNode : RootPropertyNodes)
1699   Вызывает SetExpandedItems(RootPropertyNode, PreSearchExpandedItems, true)
1702 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
1704   Объявляет — FRootPropertyNodeList& ExternalRootPropertyNodes = LayoutData.DetailLayout->GetExternalRootPropertyNodes();
1705   Перебор — for (TSharedPtr<FComplexPropertyNode>& ExternalRootPropertyNode : ExternalRootPropertyNodes)
1707     Вызывает SetExpandedItems(ExternalRootPropertyNode, PreSearchExpandedItems, true)
1711 Вызывает PreSearchExpandedItems.Clear()
1713 Перебор — for (const TSharedRef<FDetailTreeNode>& RootNode : RootTreeNodes)
1715   Если (RootNode->GetNodeType() == EDetailNodeType::Category)
1717     Объявляет — FDetailCategoryImpl& Category = (FDetailCategoryImpl&) RootNode.Get();
1719     Объявляет — bool bShouldBeExpanded = PreSearchExpandedCategories.Contains(Category.GetCategoryPathName());
1720     Вызывает RequestItemExpanded(RootNode, bShouldBeExpanded)
1724 Вызывает PreSearchExpandedCategories.Clear()
```

<a id="sym-1081718"></a>

## SDetailsViewBase::GetExpansionStruct

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1727 · function

```
UStruct * SDetailsViewBase::GetExpansionStruct(const TSharedRef<FPropertyNode> & StartNode)
```

AST · строки 1727–1774

```
1729 Объявляет — FComplexPropertyNode* ComplexParent = StartNode->FindComplexParent();
1730 Объявляет — UStruct* BaseStructure = ComplexParent->GetBaseStructure();
1732 Объявляет — FString FuncName;
1733 Если (BaseStructure && BaseStructure->GetStringMetaDataHierarchical("GetExpansionStructFunc", &FuncName))
1735   Если (const FObjectPropertyNode* ObjectNode = ComplexParent->AsObjectNode())
1737     Объявляет — const UClass* BaseClass = Cast<UClass>(BaseStructure);
1738     Объявляет — const int32 InstancesNum = ObjectNode->GetInstancesNum();
1740     Если (InstancesNum > 0 && BaseClass)
1742       Если (UFunction* Function = BaseClass->FindFunctionByName(FName(FuncName)))
1744         Если (Function->HasAnyFunctionFlags(FUNC_Static))
1746           Объявляет — struct FFunctionParams { TArray<UObject*> Objects; const UStruct* Struct; } Params;
1752           Вызывает Params.Objects.Reserve(InstancesNum)
1753           Цикл — for (int32 i = 0; i < InstancesNum; ++i)
1755             Если (UObject* Object = ObjectNode->GetInstanceAsUObject(i).Get())
1757               Вызывает Params.Objects.Add(Object)
1761           Вызывает BaseStructure->ProcessEvent(Function, &Params)
1763           Если (Params.Struct)
1765             Возвращает const_cast<UStruct*>(Params.Struct)
1773 Возвращает BaseStructure
```

<a id="sym-1081719"></a>

## SDetailsViewBase::SaveExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1776 · function

```
void SDetailsViewBase::SaveExpandedItems(TSharedRef<FPropertyNode> StartNode)
```

AST · строки 1776–1845

```
1778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsView::SaveExpandedItems)
1780 Если (bRunningDeferredActions)
1785   Завершает вызов без значения
1788 Объявляет — UStruct* BestBaseStruct = GetExpansionStruct(StartNode);
1790 Объявляет — FStringPrefixTree ExpandedPropertyItemSet;
1791 Вызывает GetExpandedItems(StartNode, ExpandedPropertyItemSet)
1793 Объявляет — TArray<FString> ExpandedPropertyItems = ExpandedPropertyItemSet.GetAllEntries();
1796 Перебор — for (FString& String : ExpandedPropertyItems)
1798   Вызывает String.InsertAt(0, '"')
1799   Вызывает String.AppendChar('"')
1803 Цикл — for (UStruct* Struct = BestBaseStruct; Struct && ((BestBaseStruct == Struct) || (Struct != AActor::StaticClass())); Struct = Struct->GetSuperStruct())
1805   Если (StartNode->GetNumChildNodes() > 0)
1807     Объявляет — bool bShouldSave = ExpandedPropertyItems.Num() > 0;
1808     Если (!bShouldSave)
1810       Объявляет — TArray<FString> DummyExpandedPropertyItems;
1811       Вызывает GConfig->GetSingleLineArray(*GetDetailPropertyExpansionSection(), *GetStructExpansionConfigKey(Struct), DummyExpandedPropertyItems, GEditorPerProjectIni)
1812       Записывает в bShouldSave значение DummyExpandedPropertyItems.Num() > 0
1815     Если (bShouldSave)
1817       Вызывает GConfig->SetSingleLineArray(*GetDetailPropertyExpansionSection(), *GetStructExpansionConfigKey(Struct), ExpandedPropertyItems, GEditorPerProjectIni)
1822 Если (DetailLayouts.Num() > 0 && BestBaseStruct)
1824   Объявляет — TArray<FString> ExpandedCustomItems = ExpandedDetailNodes.GetAllEntries();
1828   Объявляет — TStringBuilder<256> ExpandedCustomItemsBuilder;
1829   Вызывает ExpandedCustomItemsBuilder.Join(ExpandedCustomItems, TEXT(","))
1832   Объявляет — bool bShouldSave = ExpandedCustomItemsBuilder.Len() > 0;
1833   Если (!bShouldSave)
1835     Объявляет — FString DummyExpandedCustomItemsString;
1836     Вызывает GConfig->GetString(*GetDetailCustomWidgetExpansionSection(), *GetStructExpansionConfigKey(BestBaseStruct), DummyExpandedCustomItemsString, GEditorPerProjectIni)
1837     Записывает в bShouldSave значение !DummyExpandedCustomItemsString.IsEmpty()
1840   Если (bShouldSave)
1842     Вызывает GConfig->SetString(*GetDetailCustomWidgetExpansionSection(), *GetStructExpansionConfigKey(BestBaseStruct), *ExpandedCustomItemsBuilder, GEditorPerProjectIni)
```

<a id="sym-1081720"></a>

## SDetailsViewBase::RestoreAllExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1847 · function

```
void SDetailsViewBase::RestoreAllExpandedItems(TMap<UStruct *,FStringPrefixTree> * OptionalExpansionStates)
```

AST · строки 1847–1874

```
1849 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsViewBase::RestoreAllExpandedItems)
1851 Если (bRunningDeferredActions)
1856   Завершает вызов без значения
1859 Перебор — for (TSharedPtr<FComplexPropertyNode>& RootPropertyNode : GetRootNodes())
1861   Вызывает check(RootPropertyNode.IsValid())
1862   Вызывает RestoreExpandedItems(RootPropertyNode.ToSharedRef(), OptionalExpansionStates)
1865 Перебор — for (FDetailLayoutData& LayoutData : DetailLayouts)
1867   Объявляет — FRootPropertyNodeList& ExternalRootPropertyNodes = LayoutData.DetailLayout->GetExternalRootPropertyNodes();
1868   Перебор — for (TSharedPtr<FComplexPropertyNode>& ExternalRootPropertyNode : ExternalRootPropertyNodes)
1870     Вызывает check(ExternalRootPropertyNode.IsValid())
1871     Вызывает RestoreExpandedItems(ExternalRootPropertyNode.ToSharedRef(), OptionalExpansionStates)
```

<a id="sym-1081721"></a>

## SDetailsViewBase::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1876 · function

```
void SDetailsViewBase::RestoreExpandedItems(TSharedRef<FPropertyNode> StartNode)
```

Передаёт управление RestoreExpandedItems с аргументами StartNode, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1876–1879

```
1878 Вызывает RestoreExpandedItems(StartNode, nullptr)
```

<a id="sym-1081722"></a>

## SDetailsViewBase::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1881 · function

```
void SDetailsViewBase::RestoreExpandedItems(TSharedRef<FPropertyNode> StartNode,TMap<UStruct *,FStringPrefixTree> * OptionalExpansionStates)
```

AST · строки 1881–1918

```
1883 Если (bRunningDeferredActions)
1888   Завершает вызов без значения
1891 Объявляет — UStruct* BestBaseStruct = GetExpansionStruct(StartNode);
1893 Если (OptionalExpansionStates)
1895   Объявляет — const FStringPrefixTree* PrefixTree = OptionalExpansionStates->Find(BestBaseStruct);
1896   Если (PrefixTree)
1898     Вызывает SetExpandedItems(StartNode, *PrefixTree, false)
1901 Иначе
1903   Объявляет — FStringPrefixTree PrefixTree;
1904   Вызывает GetExpansionState(BestBaseStruct, PrefixTree)
1905   Вызывает SetExpandedItems(StartNode, PrefixTree, false)
1908 Если (BestBaseStruct)
1910   Объявляет — FString ExpandedCustomItems;
1911   Вызывает GConfig->GetString(*GetDetailCustomWidgetExpansionSection(), *GetStructExpansionConfigKey(BestBaseStruct), ExpandedCustomItems, GEditorPerProjectIni)
1913   Объявляет — TArray<FString> ExpandedCustomItemsArray;
1914   Вызывает ExpandedCustomItems.ParseIntoArray(ExpandedCustomItemsArray, TEXT(","), true)
1916   Вызывает ExpandedDetailNodes.InsertAll(ExpandedCustomItemsArray)
```

<a id="sym-1081723"></a>

## SDetailsViewBase::MarkNodeAnimating

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1920 · function

```
void SDetailsViewBase::MarkNodeAnimating(TSharedPtr<FPropertyNode> InNode,float InAnimationDuration,TOptional<FGuid> InAnimationBatchId)
```

AST · строки 1920–1975

```
1922 Если (InNode.IsValid() && InAnimationDuration > 0.0f)
1924   Объявляет — TSharedPtr<FPropertyPath> NodePropertyPath = FPropertyNode::CreatePropertyPath(InNode.ToSharedRef());
1927   Объявляет — FAnimatingNodeCollection* AnimatingNode = GetAnimatingNodeCollectionForPropertyNode(InNode);
1930   Если (AnimatingNode)
1932     Если (AnimatingNode->NodePaths.Num() > 1 || (InAnimationBatchId.IsSet() && AnimatingNode->BatchId == InAnimationBatchId))
1935       Завершает вызов без значения
1940   Если (!AnimatingNode && InAnimationBatchId.IsSet())
1942     Записывает в AnimatingNode значение CurrentlyAnimatingNodeCollections.FindByPredicate( [InAnimationBatchId](const FAnimatingNodeCollection& AnimatingNode) { return AnimatingNode.BatchId == InAnimationBatchId; })
1948     Если (AnimatingNode != nullptr)
1950       Вызывает AnimatingNode->NodePaths.Add(NodePropertyPath)
1953       Завершает вызов без значения
1958   Если (AnimatingNode == nullptr)
1960     Записывает в AnimatingNode значение &CurrentlyAnimatingNodeCollections.Add_GetRef(FAnimatingNodeCollection({ NodePropertyPath }))
1961     Если (InAnimationBatchId.IsSet())
1963       Записывает в AnimatingNode->BatchId значение InAnimationBatchId.GetValue()
1967   Иначе
1969     Вызывает AnimatingNode->ResetElapsedSeconds()
1970     Вызывает GEditor->GetTimerManager()->ClearTimer(AnimatingNode->NodeTimer)
1973   Вызывает GEditor->GetTimerManager()->SetTimer(AnimatingNode->NodeTimer, FTimerDelegate::CreateSP(this, &SDetailsViewBase::HandleNodeAnimationComplete, AnimatingNode), InAnimationDuration, false)
```

<a id="sym-1081724"></a>

## SDetailsViewBase::MarkNodeAnimating::__anon42ad2ca00402

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1944 · function

```
SDetailsViewBase::MarkNodeAnimating::__anon42ad2ca00402(const FAnimatingNodeCollection& AnimatingNode)
```

Лямбда AST · строки 1944–1946

```
1943 Захват лямбды — [InAnimationBatchId]
1945 Возвращает AnimatingNode.BatchId == InAnimationBatchId
```

<a id="sym-1081725"></a>

## SDetailsViewBase::IsNodeAnimating

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1977 · function

```
bool SDetailsViewBase::IsNodeAnimating(TSharedPtr<FPropertyNode> InNode)
```

AST · строки 1977–1985

```
1979 Если (!InNode.IsValid())
1981   Возвращает false
1984 Возвращает GetAnimatingNodeCollectionForPropertyNode(InNode) != nullptr
```

<a id="sym-1081726"></a>

## SDetailsViewBase::GetNodeAnimationTime

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1987 · function

```
float SDetailsViewBase::GetNodeAnimationTime(TSharedPtr<FPropertyNode> InNode)
```

AST · строки 1987–1995

```
1989 Если (const FAnimatingNodeCollection* AnimatingNodeCollection = GetAnimatingNodeCollectionForPropertyNode(InNode))
1991   Возвращает AnimatingNodeCollection->GetElapsedSeconds()
1994 Возвращает 0.0f
```

<a id="sym-1081727"></a>

## SDetailsViewBase::HandleNodeAnimationComplete

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 1997 · function

```
void SDetailsViewBase::HandleNodeAnimationComplete(FAnimatingNodeCollection * InAnimatedNode)
```

AST · строки 1997–2007

```
1999 Если (InAnimatedNode)
2001   Вызывает GEditor->GetTimerManager()->ClearTimer(InAnimatedNode->NodeTimer)
2002   Вызывает CurrentlyAnimatingNodeCollections.RemoveAll([InAnimatedNode](FAnimatingNodeCollection& AnimatedNode) { return AnimatedNode == *InAnimatedNode; })
```

<a id="sym-1081728"></a>

## SDetailsViewBase::HandleNodeAnimationComplete::__anon42ad2ca00502

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2003 · function

```
SDetailsViewBase::HandleNodeAnimationComplete::__anon42ad2ca00502(FAnimatingNodeCollection& AnimatedNode)
```

Лямбда AST · строки 2003–2005

```
2002 Захват лямбды — [InAnimatedNode]
2004 Возвращает AnimatedNode == *InAnimatedNode
```

<a id="sym-1081729"></a>

## SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2009 · function

```
SDetailsViewBase::FAnimatingNodeCollection * SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode(const TSharedPtr<FPropertyNode> & InNode)
```

AST · строки 2009–2027

```
2011 Если (!InNode.IsValid())
2013   Возвращает nullptr
2016 Объявляет — TSharedRef<FPropertyPath> InNodePath = FPropertyNode::CreatePropertyPath(InNode.ToSharedRef());
2017 Возвращает CurrentlyAnimatingNodeCollections.FindByPredicate( [InNodePath](const FAnimatingNodeCollection& AnimatingNode) { return Algo::AnyOf( AnimatingNode.NodePaths, [InNodePath](const TSharedPtr<FPropertyPath>& NodePath) { return FPropertyPath::AreEqual(NodePath.ToSharedRef(), InNodePath); }); })
```

<a id="sym-1081730"></a>

## SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode::__anon42ad2ca00602

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2019 · function

```
SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode::__anon42ad2ca00602(const FAnimatingNodeCollection& AnimatingNode)
```

Лямбда AST · строки 2019–2026

```
2018 Захват лямбды — [InNodePath]
2020 Возвращает Algo::AnyOf( AnimatingNode.NodePaths, [InNodePath](const TSharedPtr<FPropertyPath>& NodePath) { return FPropertyPath::AreEqual(NodePath.ToSharedRef(), InNodePath); })
```

<a id="sym-1081731"></a>

## SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode::__anon42ad2ca00602::__anon42ad2ca00702

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2023 · function

```
SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode::__anon42ad2ca00602::__anon42ad2ca00702(const TSharedPtr<FPropertyPath>& NodePath)
```

Лямбда AST · строки 2023–2025

```
2022 Захват лямбды — [InNodePath]
2024 Возвращает FPropertyPath::AreEqual(NodePath.ToSharedRef(), InNodePath)
```

<a id="sym-1081732"></a>

## SDetailsViewBase::FilterRootNode

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2029 · function

```
void SDetailsViewBase::FilterRootNode(const TSharedPtr<FComplexPropertyNode> & RootNode)
```

AST · строки 2029–2040

```
2031 Если (RootNode.IsValid())
2033   Вызывает SaveExpandedItems(RootNode.ToSharedRef())
2035   Вызывает RootNode->FilterNodes(CurrentFilter.FilterStrings)
2036   Вызывает RootNode->ProcessSeenFlags(true)
2038   Вызывает RestoreExpandedItems(RootNode.ToSharedRef())
```

<a id="sym-1081733"></a>

## SDetailsViewBase::UpdateFilteredDetails

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2042 · function

```
void SDetailsViewBase::UpdateFilteredDetails()
```

AST · строки 2042–2096

```
2044 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDetailsViewBase::UpdateFilteredDetails)
2046 Вызывает RootTreeNodes.Reset()
2048 Объявляет — const FDetailFilter Filter = CreateDetailFilter();
2050 Объявляет — FDetailNodeList InitialRootNodeList;
2051 Записывает в NumVisibleTopLevelObjectNodes значение 0
2053 Объявляет — const FRootPropertyNodeList& RootPropertyNodes = GetRootNodes();
2054 Цикл — for (int32 RootNodeIndex = 0; RootNodeIndex < RootPropertyNodes.Num(); ++RootNodeIndex)
2056   Если (RootPropertyNodes[RootNodeIndex].IsValid())
2058     Вызывает FilterRootNode(RootPropertyNodes[RootNodeIndex])
2060     Объявляет — const TSharedPtr<FDetailLayoutBuilderImpl>& DetailLayout = DetailLayouts[RootNodeIndex].DetailLayout;
2061     Если (DetailLayout.IsValid())
2063       Перебор — for (const TSharedPtr<FComplexPropertyNode>& ExternalRootNode : DetailLayout->GetExternalRootPropertyNodes())
2065         Вызывает FilterRootNode(ExternalRootNode)
2068       Вызывает DetailLayout->FilterDetailLayout(Filter)
2070       Объявляет — const FDetailNodeList& LayoutRoots = DetailLayout->GetFilteredRootTreeNodes();
2071       Если (LayoutRoots.Num() > 0)
2074         Операция — ++NumVisibleTopLevelObjectNodes
2076         Вызывает InitialRootNodeList.Append(LayoutRoots)
2083 Перебор — for (const TSharedRef<FDetailTreeNode>& RootNode : InitialRootNodeList)
2085   Если (RootNode->ShouldShowOnlyChildren())
2087     Вызывает RootNode->GetChildren(RootTreeNodes)
2089   Иначе
2091     Вызывает RootTreeNodes.Add(RootNode)
2095 Вызывает RefreshTree()
```

<a id="sym-1081734"></a>

## SDetailsViewBase::RegisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2098 · function

```
void SDetailsViewBase::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 2098–2108

```
2100 Вызывает check( Class )
2102 Объявляет — FDetailLayoutCallback Callback;
2103 Записывает в Callback.DetailLayoutDelegate значение DetailLayoutDelegate
2105 Записывает в Callback.Order значение InstancedClassToDetailLayoutMap.Num()
2107 Вызывает InstancedClassToDetailLayoutMap.Add( Class, Callback )
```

<a id="sym-1081735"></a>

## SDetailsViewBase::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2110 · function

```
void SDetailsViewBase::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 2110–2127

```
2112 Объявляет — FPropertyTypeLayoutCallback Callback;
2113 Записывает в Callback.PropertyTypeLayoutDelegate значение PropertyTypeLayoutDelegate
2114 Записывает в Callback.PropertyTypeIdentifier значение Identifier
2116 Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = InstancedTypeToLayoutMap.Find(PropertyTypeName);
2117 Если (LayoutCallbacks)
2119   Вызывает LayoutCallbacks->Add(Callback)
2121 Иначе
2123   Объявляет — FPropertyTypeLayoutCallbackList NewLayoutCallbacks;
2124   Вызывает NewLayoutCallbacks.Add(Callback)
2125   Вызывает InstancedTypeToLayoutMap.Add(PropertyTypeName, NewLayoutCallbacks)
```

<a id="sym-1081736"></a>

## SDetailsViewBase::UnregisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2129 · function

```
void SDetailsViewBase::UnregisterInstancedCustomPropertyLayout(UStruct * Class)
```

AST · строки 2129–2134

```
2131 Вызывает check( Class )
2133 Вызывает InstancedClassToDetailLayoutMap.Remove( Class )
```

<a id="sym-1081737"></a>

## SDetailsViewBase::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2136 · function

```
void SDetailsViewBase::UnregisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 2136–2144

```
2138 Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = InstancedTypeToLayoutMap.Find(PropertyTypeName);
2140 Если (LayoutCallbacks)
2142   Вызывает LayoutCallbacks->Remove(Identifier)
```

<a id="sym-1081738"></a>

## SDetailsViewBase::GetDisplayManager

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2146 · function

```
TSharedPtr<FDetailsDisplayManager> SDetailsViewBase::GetDisplayManager()
```

AST · строки 2146–2153

```
2148 Если (!DisplayManager.IsValid())
2150   Записывает в DisplayManager значение MakeShared<FDetailsDisplayManager>()
2152 Возвращает DisplayManager
```

<a id="sym-1081739"></a>

## SDetailsViewBase::GetScrollDistance

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2155 · function

```
FVector2D SDetailsViewBase::GetScrollDistance()
```

AST · строки 2155–2164

```
2157 Если (!DetailTree.IsValid())
2159   Возвращает FVector2D::ZeroVector
2162 Возвращает DetailTree->GetScrollDistance()
```

<a id="sym-1081740"></a>

## SDetailsViewBase::GetScrollDistanceRemaining

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2166 · function

```
FVector2D SDetailsViewBase::GetScrollDistanceRemaining()
```

AST · строки 2166–2175

```
2168 Если (!DetailTree.IsValid())
2170   Возвращает FVector2D::ZeroVector
2173 Возвращает DetailTree->GetScrollDistanceRemaining()
```

<a id="sym-1081741"></a>

## SDetailsViewBase::GetScrollWidget

Source/Editor/PropertyEditor/Private/SDetailsViewBase.cpp, строка 2177 · function

```
TSharedRef<SWidget> SDetailsViewBase::GetScrollWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2177–2180

```
2179 Возвращает SharedThis(this)
```

<a id="sym-1081742"></a>

## SDetailsViewBase::ResetTransientPerViewDetailExpansion

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 53 · prototype

```
void SDetailsViewBase::ResetTransientPerViewDetailExpansion()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081597)

Комментарий исходника

```
Global method to remove saved transient detail expansions
```

<a id="sym-1081743"></a>

## SDetailsViewBase::ResetPersistentPerViewDetailExpansion

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 56 · prototype

```
void SDetailsViewBase::ResetPersistentPerViewDetailExpansion()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081598)

Комментарий исходника

```
Global method to remove saved persistent detail expansions
```

<a id="sym-1081744"></a>

## SDetailsViewBase::SDetailsViewBase

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 59 · prototype

```
SDetailsViewBase::SDetailsViewBase()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081599)

<a id="sym-1081745"></a>

## SDetailsViewBase::~SDetailsViewBase

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 60 · prototype

```
SDetailsViewBase::~SDetailsViewBase()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081601)

<a id="sym-1081746"></a>

## SDetailsViewBase::IsUpdatable

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 65 · function

```
bool SDetailsViewBase::IsUpdatable() const
```

AST · строки 65–68

```
67 Возвращает DetailsViewArgs.bUpdatesFromSelection
```

<a id="sym-1081747"></a>

## SDetailsViewBase::HasActiveSearch

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 70 · function

```
bool SDetailsViewBase::HasActiveSearch() const
```

AST · строки 70–73

```
72 Возвращает CurrentFilter.FilterStrings.Num() > 0
```

<a id="sym-1081748"></a>

## SDetailsViewBase::ClearSearch

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 75 · prototype

```
void SDetailsViewBase::ClearSearch()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081602)

<a id="sym-1081749"></a>

## SDetailsViewBase::SetSearchText

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 76 · prototype

```
void SDetailsViewBase::SetSearchText(const FText & InSearch)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081603)

<a id="sym-1081750"></a>

## SDetailsViewBase::GetNumVisibleTopLevelObjects

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 78 · function

```
int32 SDetailsViewBase::GetNumVisibleTopLevelObjects() const
```

AST · строки 78–81

```
80 Возвращает NumVisibleTopLevelObjectNodes
```

<a id="sym-1081751"></a>

## SDetailsViewBase::GetIdentifier

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 84 · function

```
FName SDetailsViewBase::GetIdentifier() const
```

AST · строки 84–87

```
86 Возвращает DetailsViewArgs.ViewIdentifier
```

<a id="sym-1081752"></a>

## SDetailsViewBase::HideFilterArea

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 92 · prototype

```
void SDetailsViewBase::HideFilterArea(bool bHide)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081615)

Комментарий исходника

```
Sets the visible state of the filter box/property grid area
```

<a id="sym-1081753"></a>

## SDetailsViewBase::GetPropertiesInOrderDisplayed

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 97 · prototype

```
TArray<FPropertyPath> SDetailsViewBase::GetPropertiesInOrderDisplayed() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081617)

Комментарий исходника

```
IDetailsView interface
```

<a id="sym-1081754"></a>

## SDetailsViewBase::GetPropertyRowNumbers

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 98 · prototype

```
TArray<TPair<int32,FPropertyPath>> SDetailsViewBase::GetPropertyRowNumbers() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081619)

<a id="sym-1081755"></a>

## SDetailsViewBase::CountRows

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 99 · prototype

```
int32 SDetailsViewBase::CountRows() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081621)

<a id="sym-1081756"></a>

## SDetailsViewBase::HighlightProperty

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 100 · prototype

```
void SDetailsViewBase::HighlightProperty(const FPropertyPath & Property)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081624)

<a id="sym-1081757"></a>

## SDetailsViewBase::ScrollPropertyIntoView

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 101 · prototype

```
void SDetailsViewBase::ScrollPropertyIntoView(const FPropertyPath & Property,bool bExpandProperty=false)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081625)

<a id="sym-1081758"></a>

## SDetailsViewBase::GetPaintSpacePropertyBounds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 102 · prototype

```
FSlateRect SDetailsViewBase::GetPaintSpacePropertyBounds(const TSharedRef<FDetailTreeNode> & InDetailTreeNode,bool bIncludeChildren=true) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081627)

<a id="sym-1081759"></a>

## SDetailsViewBase::GetTickSpacePropertyBounds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 103 · prototype

```
FSlateRect SDetailsViewBase::GetTickSpacePropertyBounds(const TSharedRef<FDetailTreeNode> & InDetailTreeNode,bool bIncludeChildren=true) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081629)

<a id="sym-1081760"></a>

## SDetailsViewBase::IsAncestorCollapsed

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 104 · prototype

```
bool SDetailsViewBase::IsAncestorCollapsed(const TSharedRef<IDetailTreeNode> & Node) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081630)

<a id="sym-1081761"></a>

## SDetailsViewBase::ShowAllAdvancedProperties

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 105 · prototype

```
void SDetailsViewBase::ShowAllAdvancedProperties()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081631)

<a id="sym-1081762"></a>

## SDetailsViewBase::SetOnDisplayedPropertiesChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 106 · prototype

```
void SDetailsViewBase::SetOnDisplayedPropertiesChanged(FOnDisplayedPropertiesChanged InOnDisplayedPropertiesChangedDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081632)

<a id="sym-1081763"></a>

## SDetailsViewBase::GetOnDisplayedPropertiesChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 107 · function

```
FOnDisplayedPropertiesChanged & SDetailsViewBase::GetOnDisplayedPropertiesChanged()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnDisplayedPropertiesChangedDelegate
```

<a id="sym-1081764"></a>

## SDetailsViewBase::SetDisableCustomDetailLayouts

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 108 · function

```
void SDetailsViewBase::SetDisableCustomDetailLayouts(bool bInDisableCustomDetailLayouts)
```

Выполняет присваивание bDisableCustomDetailLayouts из bInDisableCustomDetailLayouts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в bDisableCustomDetailLayouts значение bInDisableCustomDetailLayouts
```

<a id="sym-1081765"></a>

## SDetailsViewBase::SetIsPropertyVisibleDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 109 · prototype

```
void SDetailsViewBase::SetIsPropertyVisibleDelegate(FIsPropertyVisible InIsPropertyVisible)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081648)

<a id="sym-1081766"></a>

## SDetailsViewBase::GetIsPropertyVisibleDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 110 · function

```
FIsPropertyVisible & SDetailsViewBase::GetIsPropertyVisibleDelegate()
```

Границы Ctags · строки 110–110

```
110 Возвращает IsPropertyVisibleDelegate
```

<a id="sym-1081767"></a>

## SDetailsViewBase::SetIsCustomRowVisibleDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 111 · prototype

```
void SDetailsViewBase::SetIsCustomRowVisibleDelegate(FIsCustomRowVisible InIsCustomRowVisible)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081650)

<a id="sym-1081768"></a>

## SDetailsViewBase::GetIsCustomRowVisibleDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 112 · function

```
FIsCustomRowVisible & SDetailsViewBase::GetIsCustomRowVisibleDelegate()
```

Границы Ctags · строки 112–112

```
112 Возвращает IsCustomRowVisibleDelegate
```

<a id="sym-1081769"></a>

## SDetailsViewBase::SetIsPropertyReadOnlyDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 113 · prototype

```
void SDetailsViewBase::SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly InIsPropertyReadOnly)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081649)

<a id="sym-1081770"></a>

## SDetailsViewBase::GetIsCustomRowReadOnlyDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 114 · function

```
FIsCustomRowReadOnly & SDetailsViewBase::GetIsCustomRowReadOnlyDelegate()
```

Границы Ctags · строки 114–114

```
114 Возвращает IsCustomRowReadOnlyDelegate
```

<a id="sym-1081771"></a>

## SDetailsViewBase::SetIsCustomRowReadOnlyDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 115 · prototype

```
void SDetailsViewBase::SetIsCustomRowReadOnlyDelegate(FIsCustomRowReadOnly InIsCustomRowReadOnly)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081651)

<a id="sym-1081772"></a>

## SDetailsViewBase::GetIsPropertyReadOnlyDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 116 · function

```
FIsPropertyReadOnly & SDetailsViewBase::GetIsPropertyReadOnlyDelegate()
```

Границы Ctags · строки 116–116

```
116 Возвращает IsPropertyReadOnlyDelegate
```

<a id="sym-1081773"></a>

## SDetailsViewBase::SetIsPropertyEditingEnabledDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 117 · prototype

```
void SDetailsViewBase::SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled IsPropertyEditingEnabled)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081652)

<a id="sym-1081774"></a>

## SDetailsViewBase::GetIsPropertyEditingEnabledDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 118 · function

```
FIsPropertyEditingEnabled & SDetailsViewBase::GetIsPropertyEditingEnabledDelegate()
```

Границы Ctags · строки 118–118

```
118 Возвращает IsPropertyEditingEnabledDelegate
```

<a id="sym-1081775"></a>

## SDetailsViewBase::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 119 · prototype

```
bool SDetailsViewBase::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081653)

<a id="sym-1081776"></a>

## SDetailsViewBase::SetKeyframeHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 120 · prototype

```
void SDetailsViewBase::SetKeyframeHandler(TSharedPtr<IDetailKeyframeHandler> InKeyframeHandler)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081654)

<a id="sym-1081777"></a>

## SDetailsViewBase::GetKeyframeHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 121 · function

```
TSharedPtr<IDetailKeyframeHandler> SDetailsViewBase::GetKeyframeHandler() const
```

AST · строки 121–121

```
121 Возвращает KeyframeHandler
```

<a id="sym-1081778"></a>

## SDetailsViewBase::SetExtensionHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 122 · prototype

```
void SDetailsViewBase::SetExtensionHandler(TSharedPtr<IDetailPropertyExtensionHandler> InExtensionHandler)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081655)

<a id="sym-1081779"></a>

## SDetailsViewBase::GetExtensionHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 123 · function

```
TSharedPtr<IDetailPropertyExtensionHandler> SDetailsViewBase::GetExtensionHandler() const
```

AST · строки 123–123

```
123 Возвращает ExtensionHandler
```

<a id="sym-1081780"></a>

## SDetailsViewBase::SetChildrenCustomizationHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 124 · prototype

```
void SDetailsViewBase::SetChildrenCustomizationHandler(TSharedPtr<IDetailPropertyChildrenCustomizationHandler> InChildrenHandler)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081656)

<a id="sym-1081781"></a>

## SDetailsViewBase::GetChildrenCustomizationHandler

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 125 · function

```
TSharedPtr<IDetailPropertyChildrenCustomizationHandler> SDetailsViewBase::GetChildrenCustomizationHandler() const
```

AST · строки 125–125

```
125 Возвращает ChildrenCustomizationHandler
```

<a id="sym-1081782"></a>

## SDetailsViewBase::IsPropertyVisible

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 126 · prototype

```
bool SDetailsViewBase::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081669)

<a id="sym-1081783"></a>

## SDetailsViewBase::IsPropertyReadOnly

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 127 · prototype

```
bool SDetailsViewBase::IsPropertyReadOnly(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081670)

<a id="sym-1081784"></a>

## SDetailsViewBase::IsCustomRowVisible

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 128 · prototype

```
bool SDetailsViewBase::IsCustomRowVisible(FName InRowName,FName InParentName) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081671)

<a id="sym-1081785"></a>

## SDetailsViewBase::IsCustomRowReadOnly

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 129 · prototype

```
bool SDetailsViewBase::IsCustomRowReadOnly(FName InRowName,FName InParentName) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081672)

<a id="sym-1081786"></a>

## SDetailsViewBase::SetGenericLayoutDetailsDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 130 · prototype

```
void SDetailsViewBase::SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance OnGetGenericDetails)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081657)

<a id="sym-1081787"></a>

## SDetailsViewBase::GetGenericLayoutDetailsDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 131 · function

```
FOnGetDetailCustomizationInstance & SDetailsViewBase::GetGenericLayoutDetailsDelegate()
```

Границы Ctags · строки 131–131

```
131 Возвращает GenericLayoutDelegate
```

<a id="sym-1081788"></a>

## SDetailsViewBase::IsLocked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 132 · function

```
bool SDetailsViewBase::IsLocked() const
```

AST · строки 132–132

```
132 Возвращает bIsLocked
```

<a id="sym-1081789"></a>

## SDetailsViewBase::RefreshRootObjectVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 133 · prototype

```
void SDetailsViewBase::RefreshRootObjectVisibility()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081658)

<a id="sym-1081790"></a>

## SDetailsViewBase::OnFinishedChangingProperties

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 134 · function

```
FOnFinishedChangingProperties & SDetailsViewBase::OnFinishedChangingProperties() const
```

Границы Ctags · строки 134–134

```
134 Возвращает OnFinishedChangingPropertiesDelegate
```

<a id="sym-1081791"></a>

## SDetailsViewBase::RegisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 135 · prototype

```
void SDetailsViewBase::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081734)

<a id="sym-1081792"></a>

## SDetailsViewBase::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 136 · prototype

```
void SDetailsViewBase::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081735)

<a id="sym-1081793"></a>

## SDetailsViewBase::UnregisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 137 · prototype

```
void SDetailsViewBase::UnregisterInstancedCustomPropertyLayout(UStruct * Class)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081736)

<a id="sym-1081794"></a>

## SDetailsViewBase::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 138 · prototype

```
void SDetailsViewBase::UnregisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081737)

<a id="sym-1081795"></a>

## SDetailsViewBase::SetCustomValidatePropertyNodesFunction

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 139 · function

```
void SDetailsViewBase::SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes InCustomValidatePropertyNodesFunction)
```

AST · строки 139–142

```
141 Записывает в CustomValidatePropertyNodesFunction значение MoveTemp(InCustomValidatePropertyNodesFunction)
```

<a id="sym-1081796"></a>

## SDetailsViewBase::GetRightColumnMinWidth

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 143 · prototype

```
float SDetailsViewBase::GetRightColumnMinWidth() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081634)

<a id="sym-1081797"></a>

## SDetailsViewBase::SetRightColumnMinWidth

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 144 · prototype

```
void SDetailsViewBase::SetRightColumnMinWidth(float InMinWidth)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081635)

<a id="sym-1081798"></a>

## SDetailsViewBase::RerunCurrentFilter

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 147 · prototype

```
void SDetailsViewBase::RerunCurrentFilter()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081636)

Комментарий исходника

```
IDetailsViewPrivate interface
```

<a id="sym-1081799"></a>

## SDetailsViewBase::SetNodeExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 148 · prototype

```
void SDetailsViewBase::SetNodeExpansionState(TSharedRef<FDetailTreeNode> InTreeNode,bool bExpand,bool bRecursive)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081611)

<a id="sym-1081800"></a>

## SDetailsViewBase::SaveCustomExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 149 · prototype

```
void SDetailsViewBase::SaveCustomExpansionState(const FString & NodePath,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081665)

<a id="sym-1081801"></a>

## SDetailsViewBase::GetCustomSavedExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 150 · prototype

```
bool SDetailsViewBase::GetCustomSavedExpansionState(const FString & NodePath) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081666)

<a id="sym-1081802"></a>

## SDetailsViewBase::GetViewIdentifier

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 151 · prototype

```
FName SDetailsViewBase::GetViewIdentifier() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081667)

<a id="sym-1081803"></a>

## SDetailsViewBase::GetExpansionPersistenceMethod

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 152 · prototype

```
FDetailsViewArgs::EExpansionPersistenceMethod SDetailsViewBase::GetExpansionPersistenceMethod() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081668)

<a id="sym-1081804"></a>

## SDetailsViewBase::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 153 · prototype

```
void SDetailsViewBase::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081661)

<a id="sym-1081805"></a>

## SDetailsViewBase::RefreshTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 154 · prototype

```
void SDetailsViewBase::RefreshTree()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081663)

<a id="sym-1081806"></a>

## SDetailsViewBase::RequestForceRefresh

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 155 · prototype

```
void SDetailsViewBase::RequestForceRefresh()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081664)

<a id="sym-1081807"></a>

## SDetailsViewBase::GetThumbnailPool

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 156 · prototype

```
TSharedPtr<FAssetThumbnailPool> SDetailsViewBase::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081659)

<a id="sym-1081808"></a>

## SDetailsViewBase::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 157 · prototype

```
const TArray<TSharedRef<IClassViewerFilter>> & SDetailsViewBase::GetClassViewerFilters() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081660)

<a id="sym-1081809"></a>

## SDetailsViewBase::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 158 · prototype

```
TSharedPtr<IPropertyUtilities> SDetailsViewBase::GetPropertyUtilities()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081673)

<a id="sym-1081810"></a>

## SDetailsViewBase::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 159 · prototype

```
void SDetailsViewBase::CreateColorPickerWindow(const TSharedRef<FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081642)

<a id="sym-1081811"></a>

## SDetailsViewBase::UpdateSinglePropertyMap

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 160 · prototype

```
void SDetailsViewBase::UpdateSinglePropertyMap(TSharedPtr<FComplexPropertyNode> InRootPropertyNode,FDetailLayoutData & LayoutData,bool bIsExternal)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081646)

<a id="sym-1081812"></a>

## SDetailsViewBase::GetNotifyHook

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 161 · function

```
FNotifyHook * SDetailsViewBase::GetNotifyHook() const
```

AST · строки 161–161

```
161 Возвращает DetailsViewArgs.NotifyHook
```

<a id="sym-1081813"></a>

## SDetailsViewBase::GetCustomPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 162 · function

```
const FCustomPropertyTypeLayoutMap & SDetailsViewBase::GetCustomPropertyTypeLayoutMap() const
```

Границы Ctags · строки 162–162

```
162 Возвращает InstancedTypeToLayoutMap
```

<a id="sym-1081814"></a>

## SDetailsViewBase::SaveExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 163 · prototype

```
void SDetailsViewBase::SaveExpandedItems(TSharedRef<FPropertyNode> StartNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081719)

<a id="sym-1081815"></a>

## SDetailsViewBase::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 164 · prototype

```
void SDetailsViewBase::RestoreExpandedItems(TSharedRef<FPropertyNode> StartNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081721)

<a id="sym-1081816"></a>

## SDetailsViewBase::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 165 · prototype

```
void SDetailsViewBase::RestoreExpandedItems(TSharedRef<FPropertyNode> StartNode,TMap<UStruct *,FStringPrefixTree> * OptionalExpansionStates)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081722)

<a id="sym-1081817"></a>

## SDetailsViewBase::MarkNodeAnimating

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 166 · prototype

```
void SDetailsViewBase::MarkNodeAnimating(TSharedPtr<FPropertyNode> InNode,float InAnimationDuration,TOptional<FGuid> InAnimationBatchId)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081723)

<a id="sym-1081818"></a>

## SDetailsViewBase::IsNodeAnimating

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 167 · prototype

```
bool SDetailsViewBase::IsNodeAnimating(TSharedPtr<FPropertyNode> InNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081725)

<a id="sym-1081819"></a>

## SDetailsViewBase::GetNodeAnimationTime

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 168 · prototype

```
float SDetailsViewBase::GetNodeAnimationTime(TSharedPtr<FPropertyNode> InNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081726)

<a id="sym-1081820"></a>

## SDetailsViewBase::GetColumnSizeData

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 169 · function

```
FDetailColumnSizeData & SDetailsViewBase::GetColumnSizeData()
```

Границы Ctags · строки 169–169

```
169 Возвращает ColumnSizeData
```

<a id="sym-1081821"></a>

## SDetailsViewBase::IsFavoritingEnabled

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 170 · function

```
bool SDetailsViewBase::IsFavoritingEnabled() const
```

AST · строки 170–170

```
170 Возвращает DetailsViewArgs.bAllowFavoriteSystem
```

<a id="sym-1081822"></a>

## SDetailsViewBase::IsConnected

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 171 · prototype

```
bool SDetailsViewBase::IsConnected() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081823"></a>

## SDetailsViewBase::GetRootNodes

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 172 · prototype

```
FRootPropertyNodeList & SDetailsViewBase::GetRootNodes()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1081824"></a>

## SDetailsViewBase::GetHeadNodes

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 173 · prototype

```
void SDetailsViewBase::GetHeadNodes(TArray<TWeakPtr<FDetailTreeNode>> &)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081633)

<a id="sym-1081825"></a>

## SDetailsViewBase::OnColorPickerWindowClosed

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 178 · prototype

```
void SDetailsViewBase::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081647)

Комментарий исходника

```
Called when the open color picker window associated with this details view is closed
```

<a id="sym-1081826"></a>

## SDetailsViewBase::RequestItemExpanded

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 186 · prototype

```
void SDetailsViewBase::RequestItemExpanded(TSharedRef<FDetailTreeNode> TreeNode,bool bExpand)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081662)

Комментарий исходника

```
Requests that an item in the tree be expanded or collapsed

@param TreeNode	The tree node to expand
@param bExpand	true if the item should be expanded, false otherwise
```

<a id="sym-1081827"></a>

## SDetailsViewBase::SetRootExpansionStates

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 194 · prototype

```
void SDetailsViewBase::SetRootExpansionStates(const bool bExpand,const bool bRecurse)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081610)

Комментарий исходника

```
Sets the expansion state all root nodes and optionally all of their children

@param bExpand			The new expansion state
@param bRecurse			Whether or not to apply the expansion change to any children
```

<a id="sym-1081828"></a>

## SDetailsViewBase::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 199 · prototype

```
void SDetailsViewBase::EnqueueDeferredAction(FSimpleDelegate & DeferredAction)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081640)

Комментарий исходника

```
Adds an action to execute next tick
```

<a id="sym-1081829"></a>

## SDetailsViewBase::RestoreAllExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 202 · prototype

```
void SDetailsViewBase::RestoreAllExpandedItems(TMap<UStruct *,FStringPrefixTree> * OptionalExpansionStates=nullptr)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081720)

Комментарий исходника

```
Restore all expanded items in root nodes and external root nodes.
```

<a id="sym-1081830"></a>

## SDetailsViewBase::GetDisplayManager

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 208 · prototype

```
TSharedPtr<FDetailsDisplayManager> SDetailsViewBase::GetDisplayManager()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081738)

Комментарий исходника

```
Returns a @code TSharedPtr @endcode to the @code FDetailsDisplayManager @endcode for this
details view
```

<a id="sym-1081831"></a>

## SDetailsViewBase::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 211 · prototype

```
bool SDetailsViewBase::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081694)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1081832"></a>

## SDetailsViewBase::OnFocusReceived

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 212 · prototype

```
FReply SDetailsViewBase::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081695)

<a id="sym-1081833"></a>

## SDetailsViewBase::Tick

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 213 · prototype

```
void SDetailsViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081702)

<a id="sym-1081834"></a>

## SDetailsViewBase::OnKeyDown

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 214 · prototype

```
FReply SDetailsViewBase::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081704)

<a id="sym-1081835"></a>

## SDetailsViewBase::GetScrollDistance

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 218 · prototype

```
FVector2D SDetailsViewBase::GetScrollDistance()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081739)

Комментарий исходника

```
IScrollableWidget interface
```

<a id="sym-1081836"></a>

## SDetailsViewBase::GetScrollDistanceRemaining

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 219 · prototype

```
FVector2D SDetailsViewBase::GetScrollDistanceRemaining()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081740)

<a id="sym-1081837"></a>

## SDetailsViewBase::GetScrollWidget

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 220 · prototype

```
TSharedRef<SWidget> SDetailsViewBase::GetScrollWidget()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081741)

<a id="sym-1081838"></a>

## SDetailsViewBase::ResetToDefaultSection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 229 · function

```
bool SDetailsViewBase::ResetToDefaultSection()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–229

```
229 Возвращает false
```

<a id="sym-1081839"></a>

## SDetailsViewBase::SetColorPropertyFromColorPicker

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 235 · prototype

```
void SDetailsViewBase::SetColorPropertyFromColorPicker(FLinearColor NewColor)
```

Комментарий исходника

```
Called when a color property is changed from a color picker
```

<a id="sym-1081840"></a>

## SDetailsViewBase::FAnimatingNodeCollection::FAnimatingNodeCollection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 240 · function

```
SDetailsViewBase::FAnimatingNodeCollection::FAnimatingNodeCollection()
```

AST · строки 240–244

```
241 Инициализирует — : BatchId(FGuid::NewGuid()) , CreationTime(FPlatformTime::Seconds())
243 Пустое тело функции.
```

<a id="sym-1081841"></a>

## SDetailsViewBase::FAnimatingNodeCollection::FAnimatingNodeCollection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 247 · prototype

```
SDetailsViewBase::FAnimatingNodeCollection::FAnimatingNodeCollection(const TConstArrayView<TSharedPtr<FPropertyPath>> & InNodePaths,const FGuid & InBatchId=FGuid ())
```

[Разбор связанной реализации](symbols-1082.md#sym-1081705)

Комментарий исходника

```
Creates a collection for the given node(s). If a BatchId is not specified, it's calculated based on the provided nodes.
```

<a id="sym-1081842"></a>

## SDetailsViewBase::FAnimatingNodeCollection::GetIdForNodePath

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 257 · prototype

```
FGuid SDetailsViewBase::FAnimatingNodeCollection::GetIdForNodePath(const TSharedPtr<FPropertyPath> & InNodePath)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081706)

Комментарий исходника

```
Utility function that provides a deterministic Id for the given NodePath.
```

<a id="sym-1081843"></a>

## SDetailsViewBase::FAnimatingNodeCollection::IsValid

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 260 · prototype

```
bool SDetailsViewBase::FAnimatingNodeCollection::IsValid() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081707)

Комментарий исходника

```
Get validity of this AnimatingNode, determined by it's node path.
```

<a id="sym-1081844"></a>

## SDetailsViewBase::FAnimatingNodeCollection::operator ==

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 262 · function

```
bool SDetailsViewBase::FAnimatingNodeCollection::operator ==(const FAnimatingNodeCollection & Other) const
```

AST · строки 262–289

```
264 Если (NodePaths.Num() != Other.NodePaths.Num())
266   Возвращает false
269 Если (BatchId.IsValid())
271   Возвращает BatchId == Other.BatchId
274 Цикл — for (int32 Idx = 0; Idx < NodePaths.Num(); ++Idx)
276   Если (!NodePaths[Idx].IsValid() || !Other.NodePaths[Idx].IsValid())
279     Переходит к следующей итерации — continue;
282   Если (!FPropertyPath::AreEqual(NodePaths[Idx].ToSharedRef(), Other.NodePaths[Idx].ToSharedRef()))
284     Возвращает false
288 Возвращает true
```

<a id="sym-1081845"></a>

## SDetailsViewBase::FAnimatingNodeCollection::operator !=

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 291 · function

```
bool SDetailsViewBase::FAnimatingNodeCollection::operator !=(const FAnimatingNodeCollection & Other) const
```

AST · строки 291–294

```
293 Возвращает !(*this == Other)
```

<a id="sym-1081846"></a>

## SDetailsViewBase::FAnimatingNodeCollection::ResetElapsedSeconds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 297 · prototype

```
void SDetailsViewBase::FAnimatingNodeCollection::ResetElapsedSeconds()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081709)

Комментарий исходника

```
Effectively resets the stored animation time.
```

<a id="sym-1081847"></a>

## SDetailsViewBase::FAnimatingNodeCollection::GetElapsedSeconds

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 299 · prototype

```
float SDetailsViewBase::FAnimatingNodeCollection::GetElapsedSeconds() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081710)

<a id="sym-1081848"></a>

## SDetailsViewBase::GetDetailPropertyExpansionSection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 307 · prototype

```
const FString & SDetailsViewBase::GetDetailPropertyExpansionSection() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081713)

Комментарий исходника

```
Return string key for the given struct in config .ini for this details view's properties
```

<a id="sym-1081849"></a>

## SDetailsViewBase::GetDetailCustomWidgetExpansionSection

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 310 · prototype

```
const FString & SDetailsViewBase::GetDetailCustomWidgetExpansionSection() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081714)

Комментарий исходника

```
Return string key for the given struct in config .ini for this details view's custom widgets
```

<a id="sym-1081850"></a>

## SDetailsViewBase::GetStructExpansionConfigKey

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 313 · prototype

```
FString SDetailsViewBase::GetStructExpansionConfigKey(UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081715)

Комментарий исходника

```
Return string key for the given struct in config .ini for this details view
```

<a id="sym-1081851"></a>

## SDetailsViewBase::HandleNodeAnimationComplete

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 316 · prototype

```
void SDetailsViewBase::HandleNodeAnimationComplete(FAnimatingNodeCollection * InAnimatedNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081727)

Комментарий исходника

```
Called when a node collection animation completes
```

<a id="sym-1081852"></a>

## SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 319 · prototype

```
FAnimatingNodeCollection * SDetailsViewBase::GetAnimatingNodeCollectionForPropertyNode(const TSharedPtr<FPropertyNode> & InNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081729)

Комментарий исходника

```
Returns the owning FAnimatingNodeCollection for the provided PropertyNode, if any.
```

<a id="sym-1081853"></a>

## SDetailsViewBase::UpdatePropertyMaps

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 322 · prototype

```
void SDetailsViewBase::UpdatePropertyMaps()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081643)

Комментарий исходника

```
Updates the property map for access when customizing the details view.  Generates default layout for properties
```

<a id="sym-1081854"></a>

## SDetailsViewBase::CustomUpdatePropertyMap

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 324 · function

```
void SDetailsViewBase::CustomUpdatePropertyMap(TSharedPtr<FDetailLayoutBuilderImpl> & InDetailLayout)
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-1081855"></a>

## SDetailsViewBase::GetExpansionState

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 326 · prototype

```
void SDetailsViewBase::GetExpansionState(UStruct * BaseStruct,FStringPrefixTree & OutPrefixTree) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081644)

<a id="sym-1081856"></a>

## SDetailsViewBase::GetExpansionStruct

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 327 · prototype

```
UStruct * SDetailsViewBase::GetExpansionStruct(const TSharedRef<FPropertyNode> & StartNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081718)

<a id="sym-1081857"></a>

## SDetailsViewBase::UpdatePropertyMapsWithItemExpansions

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 330 · prototype

```
void SDetailsViewBase::UpdatePropertyMapsWithItemExpansions()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081645)

Комментарий исходника

```
Updates the property map while keeping the expansion state of all items
```

<a id="sym-1081858"></a>

## SDetailsViewBase::GetTreeVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 333 · prototype

```
EVisibility SDetailsViewBase::GetTreeVisibility() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081637)

Комментарий исходника

```
Called to get the visibility of the tree view
```

<a id="sym-1081859"></a>

## SDetailsViewBase::GetScrollBarVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 336 · prototype

```
EVisibility SDetailsViewBase::GetScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081638)

Комментарий исходника

```
Called to get the visibility of the scrollbar based on options, needs to be dynamic to avoid layout changing on expansion
```

<a id="sym-1081860"></a>

## SDetailsViewBase::OnGetFilterButtonImageResource

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 339 · prototype

```
const FSlateBrush * SDetailsViewBase::OnGetFilterButtonImageResource() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081639)

Комментарий исходника

```
Returns the name of the image used for the icon on the filter button
```

<a id="sym-1081861"></a>

## SDetailsViewBase::OnLockButtonClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 342 · prototype

```
FReply SDetailsViewBase::OnLockButtonClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081614)

Комментарий исходника

```
Called when the locked button is clicked
```

<a id="sym-1081862"></a>

## SDetailsViewBase::SetNodeExpansionStateRecursive

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 350 · prototype

```
void SDetailsViewBase::SetNodeExpansionStateRecursive(TSharedRef<FDetailTreeNode> InTreeNode,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081612)

Комментарий исходника

```
Called to recursively expand/collapse the children of the given item

@param InTreeNode		The node that was expanded or collapsed
@param bIsItemExpanded	True if the item is expanded, false if it is collapsed
```

<a id="sym-1081863"></a>

## SDetailsViewBase::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 358 · prototype

```
void SDetailsViewBase::OnItemExpansionChanged(TSharedRef<FDetailTreeNode> InTreeNode,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081613)

Комментарий исходника

```
Called when an item is expanded or collapsed in the detail tree

@param InTreeNode		The node that was expanded or collapsed
@param bIsItemExpanded	True if the item is expanded, false if it is collapsed
```

<a id="sym-1081864"></a>

## SDetailsViewBase::OnGetChildrenForDetailTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 366 · prototype

```
void SDetailsViewBase::OnGetChildrenForDetailTree(TSharedRef<FDetailTreeNode> InTreeNode,TArray<TSharedRef<FDetailTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081604)

Комментарий исходника

```
Function called through a delegate on the TreeView to request children of a tree node 

@param InTreeNode		The tree node to get children from
@param OutChildren		The list of children of InTreeNode that should be visible
```

<a id="sym-1081865"></a>

## SDetailsViewBase::OnGenerateRowForDetailTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 371 · prototype

```
TSharedRef<ITableRow> SDetailsViewBase::OnGenerateRowForDetailTree(TSharedRef<FDetailTreeNode> InTreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081605)

Комментарий исходника

```
Returns an SWidget used as the visual representation of a node in the treeview.
```

<a id="sym-1081866"></a>

## SDetailsViewBase::OnRowReleasedForDetailTree

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 374 · prototype

```
void SDetailsViewBase::OnRowReleasedForDetailTree(const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081609)

Комментарий исходника

```
Clear focus when the row is scrolled out of view.
```

<a id="sym-1081867"></a>

## SDetailsViewBase::IsShowOnlyModifiedChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 377 · function

```
bool SDetailsViewBase::IsShowOnlyModifiedChecked() const
```

AST · строки 377–377

```
377 Возвращает CurrentFilter.bShowOnlyModified
```

<a id="sym-1081868"></a>

## SDetailsViewBase::IsCustomFilterChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 380 · function

```
bool SDetailsViewBase::IsCustomFilterChecked() const
```

AST · строки 380–380

```
380 Возвращает bCustomFilterActive
```

<a id="sym-1081869"></a>

## SDetailsViewBase::IsShowAllAdvancedChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 383 · function

```
bool SDetailsViewBase::IsShowAllAdvancedChecked() const
```

AST · строки 383–383

```
383 Возвращает CurrentFilter.bShowAllAdvanced
```

<a id="sym-1081870"></a>

## SDetailsViewBase::IsShowOnlyAllowedChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 386 · function

```
bool SDetailsViewBase::IsShowOnlyAllowedChecked() const
```

AST · строки 386–386

```
386 Возвращает CurrentFilter.bShowOnlyAllowed
```

<a id="sym-1081871"></a>

## SDetailsViewBase::IsShowAllChildrenIfCategoryMatchesChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 389 · function

```
bool SDetailsViewBase::IsShowAllChildrenIfCategoryMatchesChecked() const
```

AST · строки 389–389

```
389 Возвращает CurrentFilter.bShowAllChildrenIfCategoryMatches
```

<a id="sym-1081872"></a>

## SDetailsViewBase::IsShowKeyableChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 392 · function

```
bool SDetailsViewBase::IsShowKeyableChecked() const
```

AST · строки 392–392

```
392 Возвращает CurrentFilter.bShowOnlyKeyable
```

<a id="sym-1081873"></a>

## SDetailsViewBase::IsShowAnimatedChecked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 395 · function

```
bool SDetailsViewBase::IsShowAnimatedChecked() const
```

AST · строки 395–395

```
395 Возвращает CurrentFilter.bShowOnlyAnimated
```

<a id="sym-1081874"></a>

## SDetailsViewBase::OnShowOnlyModifiedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 398 · prototype

```
void SDetailsViewBase::OnShowOnlyModifiedClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081677)

Комментарий исходника

```
Called when show only modified is clicked
```

<a id="sym-1081875"></a>

## SDetailsViewBase::OnCustomFilterClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 401 · prototype

```
void SDetailsViewBase::OnCustomFilterClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081678)

Комментарий исходника

```
Called when custom filter is clicked
```

<a id="sym-1081876"></a>

## SDetailsViewBase::OnShowAllAdvancedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 404 · prototype

```
void SDetailsViewBase::OnShowAllAdvancedClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081679)

Комментарий исходника

```
Called when show all advanced is clicked
```

<a id="sym-1081877"></a>

## SDetailsViewBase::OnShowOnlyAllowedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 407 · prototype

```
void SDetailsViewBase::OnShowOnlyAllowedClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081680)

Комментарий исходника

```
Called when show only differing is clicked
```

<a id="sym-1081878"></a>

## SDetailsViewBase::OnShowAllChildrenIfCategoryMatchesClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 410 · prototype

```
void SDetailsViewBase::OnShowAllChildrenIfCategoryMatchesClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081681)

Комментарий исходника

```
Called when show all children if category matches is clicked
```

<a id="sym-1081879"></a>

## SDetailsViewBase::OnShowKeyableClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 413 · prototype

```
void SDetailsViewBase::OnShowKeyableClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081682)

Комментарий исходника

```
Called when show keyable is clicked
```

<a id="sym-1081880"></a>

## SDetailsViewBase::OnShowAnimatedClicked

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 416 · prototype

```
void SDetailsViewBase::OnShowAnimatedClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081683)

Комментарий исходника

```
Called when show animated is clicked
```

<a id="sym-1081881"></a>

## SDetailsViewBase::FilterRootNode

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 419 · prototype

```
void SDetailsViewBase::FilterRootNode(const TSharedPtr<FComplexPropertyNode> & RootNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081732)

Комментарий исходника

```
Apply the CurrentFilter to the given root node.
```

<a id="sym-1081882"></a>

## SDetailsViewBase::UpdateFilteredDetails

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 422 · prototype

```
void SDetailsViewBase::UpdateFilteredDetails()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081733)

Комментарий исходника

```
Updates the details with the CurrentFilter
```

<a id="sym-1081883"></a>

## SDetailsViewBase::OnFilterTextChanged

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 425 · prototype

```
void SDetailsViewBase::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081684)

Комментарий исходника

```
Called when the filter text changes.  This filters specific property nodes out of view
```

<a id="sym-1081884"></a>

## SDetailsViewBase::OnFilterTextCommitted

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 428 · prototype

```
void SDetailsViewBase::OnFilterTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081685)

Комментарий исходника

```
Called when the filter text is cleared. Resets the filters
```

<a id="sym-1081885"></a>

## SDetailsViewBase::UpdatePropertyAllowList

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 431 · function

```
void SDetailsViewBase::UpdatePropertyAllowList(const TSet<FPropertyPath> & InAllowedProperties)
```

Выполняет присваивание CurrentFilter.PropertyAllowList из InAllowedProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–431

```
431 Записывает в CurrentFilter.PropertyAllowList значение InAllowedProperties
```

<a id="sym-1081886"></a>

## SDetailsViewBase::GetNameAreaWidget

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 433 · prototype

```
TSharedPtr<SWidget> SDetailsViewBase::GetNameAreaWidget()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081686)

<a id="sym-1081887"></a>

## SDetailsViewBase::SetNameAreaCustomContent

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 434 · prototype

```
void SDetailsViewBase::SetNameAreaCustomContent(TSharedRef<SWidget> & InCustomContent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081687)

<a id="sym-1081888"></a>

## SDetailsViewBase::GetFilterAreaWidget

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 435 · prototype

```
TSharedPtr<SWidget> SDetailsViewBase::GetFilterAreaWidget()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081688)

<a id="sym-1081889"></a>

## SDetailsViewBase::GetHostCommandList

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 436 · prototype

```
TSharedPtr<FUICommandList> SDetailsViewBase::GetHostCommandList() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081689)

<a id="sym-1081890"></a>

## SDetailsViewBase::GetHostTabManager

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 437 · prototype

```
TSharedPtr<FTabManager> SDetailsViewBase::GetHostTabManager() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081690)

<a id="sym-1081891"></a>

## SDetailsViewBase::SetHostTabManager

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 438 · prototype

```
void SDetailsViewBase::SetHostTabManager(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081691)

<a id="sym-1081892"></a>

## SDetailsViewBase::FilterView

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 445 · prototype

```
void SDetailsViewBase::FilterView(const FString & InFilterText)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081692)

Комментарий исходника

```
Hides or shows properties based on the passed in filter text

@param InFilterText	The filter text
```

<a id="sym-1081893"></a>

## SDetailsViewBase::GetFilterBoxVisibility

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 448 · prototype

```
EVisibility SDetailsViewBase::GetFilterBoxVisibility() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081693)

Комментарий исходника

```
Called to get the visibility of the filter box
```

<a id="sym-1081894"></a>

## SDetailsViewBase::SetCustomFilterDelegate

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 451 · function

```
void SDetailsViewBase::SetCustomFilterDelegate(FSimpleDelegate InOverride)
```

Выполняет присваивание CustomFilterDelegate из InOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 451–454

```
453 Записывает в CustomFilterDelegate значение InOverride
```

<a id="sym-1081895"></a>

## SDetailsViewBase::SetCustomFilterLabel

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 456 · function

```
void SDetailsViewBase::SetCustomFilterLabel(FText InText)
```

Выполняет присваивание CustomFilterLabel из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 456–459

```
458 Записывает в CustomFilterLabel значение InText
```

<a id="sym-1081896"></a>

## SDetailsViewBase::GetCustomFilterLabel

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 461 · function

```
FText SDetailsViewBase::GetCustomFilterLabel() const
```

AST · строки 461–464

```
463 Возвращает CustomFilterLabel
```

<a id="sym-1081897"></a>

## SDetailsViewBase::SetPendingCleanupTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 467 · prototype

```
void SDetailsViewBase::SetPendingCleanupTimer()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081696)

Комментарий исходника

```
Free memory that is pending delete next editor tick even when widget not visible or ticking
```

<a id="sym-1081898"></a>

## SDetailsViewBase::HandlePendingCleanupTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 469 · prototype

```
void SDetailsViewBase::HandlePendingCleanupTimer()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081697)

Комментарий исходника

```
Free memory that is pending delete during editor tick
```

<a id="sym-1081899"></a>

## SDetailsViewBase::HandlePendingCleanup

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 471 · prototype

```
void SDetailsViewBase::HandlePendingCleanup()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081698)

Комментарий исходника

```
Free memory that is pending delete
```

<a id="sym-1081900"></a>

## SDetailsViewBase::SetPendingRefreshTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 474 · prototype

```
void SDetailsViewBase::SetPendingRefreshTimer()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081699)

Комментарий исходника

```
Set timer to force refresh if one not already set
```

<a id="sym-1081901"></a>

## SDetailsViewBase::ClearPendingRefreshTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 476 · prototype

```
void SDetailsViewBase::ClearPendingRefreshTimer()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081700)

Комментарий исходника

```
Clear timer to force refresh if set
```

<a id="sym-1081902"></a>

## SDetailsViewBase::HandlePendingRefreshTimer

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 478 · prototype

```
void SDetailsViewBase::HandlePendingRefreshTimer()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081701)

Комментарий исходника

```
Force refresh during editor tick
```

<a id="sym-1081903"></a>

## SDetailsViewBase::SavePreSearchExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 480 · prototype

```
void SDetailsViewBase::SavePreSearchExpandedItems()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081716)

<a id="sym-1081904"></a>

## SDetailsViewBase::RestorePreSearchExpandedItems

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 481 · prototype

```
void SDetailsViewBase::RestorePreSearchExpandedItems()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081717)

<a id="sym-1081905"></a>

## SDetailsViewBase::GetMutableViewConfig

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 488 · prototype

```
struct:FDetailsViewConfig * SDetailsViewBase::GetMutableViewConfig()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081675)

Комментарий исходника

```
Get a mutable version of the view config for setting values.
@returns		The view config for this view. 
@note		If DetailsViewArgs.ViewIdentifier is not set, it is not possible to store settings for this view.
```

<a id="sym-1081906"></a>

## SDetailsViewBase::GetConstViewConfig

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 495 · prototype

```
const FDetailsViewConfig * SDetailsViewBase::GetConstViewConfig() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081674)

Комментарий исходника

```
Get a const version of the view config for getting values.
@returns		The view config for this view. 
@note		If DetailsViewArgs.ViewIdentifier is not set, it is not possible to retrieve settings for this view.
```

<a id="sym-1081907"></a>

## SDetailsViewBase::SaveViewConfig

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 496 · prototype

```
void SDetailsViewBase::SaveViewConfig()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081676)

<a id="sym-1081908"></a>

## SDetailsViewBase::ClearKeyboardFocusIfWithin

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 499 · prototype

```
void SDetailsViewBase::ClearKeyboardFocusIfWithin(const TSharedRef<SWidget> & Widget) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081606)

Комментарий исходника

```
Clear the keyboard focus if it's inside the given widget.
```

<a id="sym-1081909"></a>

## SDetailsViewBase::CreateDetailFilter

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 502 · prototype

```
FDetailFilter SDetailsViewBase::CreateDetailFilter()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081607)

Комментарий исходника

```
Creates details filter before filtering nodes
```

<a id="sym-1081910"></a>

## SDetailsViewBase::BindCommands

Source/Editor/PropertyEditor/Private/SDetailsViewBase.h, строка 504 · prototype

```
void SDetailsViewBase::BindCommands()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081608)

<a id="sym-1081911"></a>

## SOverridePropertiesWidget::Construct

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 19 · function

```
void SOverridePropertiesWidget::Construct(const typename SOverridePropertiesWidget::FArguments & InArgs)
```

AST · строки 19–25

```
21 Записывает в this->OnGenerateWidget значение InArgs._OnGenerateWidget
22 Записывает в this->OnAddEntry значение InArgs._OnAddEntry
23 Записывает в this->OnRemoveEntry значение InArgs._OnRemoveEntry
24 Записывает в this->EntryNames значение InArgs._EntryNames
```

<a id="sym-1081912"></a>

## SOverridePropertiesWidget::RemoveEntry

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 28 · function

```
FReply SOverridePropertiesWidget::RemoveEntry(FName OverrideName)
```

AST · строки 28–36

```
30 Если (OnRemoveEntry.IsBound() && OnRemoveEntry.Execute(OverrideName))
32   Вызывает ConstructChildren()
33   Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
35 Возвращает FReply::Handled()
```

<a id="sym-1081913"></a>

## SOverridePropertiesWidget::MakeOverrideWidget

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 38 · function

```
TSharedRef<SWidget> SOverridePropertiesWidget::MakeOverrideWidget(FName InName,FText InDisplayText,const TArray<FName> & InEntries,FMenuBuilder & InAddMenuBuilder)
```

AST · строки 38–121

```
40 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
42 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .ToolTipText((InName == NAME_None) ? NSLOCTEXT("SPerQualityLevelPropertiesWidget", "DefaultQualityLevelDesc", "This property can have per quality level overrides.\nThis is the default value used when no override has been set for a specific quality level.") : FText::Format(NSLOCTEXT("SPerQualityLevelPropertiesWidget", "QualityLevelDesc", "Override for {0}"), InDisplayText)) .Padding(FMargin(0.0f, 2.0f, 4.0f, 2.0f)) .MinDesiredWidth(50.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 0.0f, 2.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InDisplayText) ] ] + SVerticalBox::Slot() .AutoHeight() [ OnGenerateWidget.Execute(InName) ] ];
72 Если (InName != NAME_None)
74   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SOverridePropertiesWidget::RemoveEntry, InName) .ToolTipText(FText::Format(NSLOCTEXT("SOverridePropertiesWidget", "RemoveOverrideFor", "Remove Override for {0}"), InDisplayText)) .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ]
94 Иначе
96   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .Visibility_Lambda([this]() { return bAddedMenuItem ? EVisibility::Visible : EVisibility::Hidden; }) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] .MenuContent() [ InAddMenuBuilder.MakeWidget() ] .ToolTipText(NSLOCTEXT("SOverridePropertiesWidget", "AddOverrideToolTip", "Add an override for a specific quality level")) ]
120 Возвращает Widget
```

<a id="sym-1081914"></a>

## SOverridePropertiesWidget::MakeOverrideWidget::__anond4e4a41d0102

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 102 · function

```
SOverridePropertiesWidget::MakeOverrideWidget::__anond4e4a41d0102()
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Возвращает bAddedMenuItem ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1081915"></a>

## SOverridePropertiesWidget::AddEntryToMenu

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 123 · function

```
void SOverridePropertiesWidget::AddEntryToMenu(const FName & EntryName,const FTextFormat Format,FMenuBuilder & AddEntryMenuBuilder)
```

AST · строки 123–133

```
125 Объявляет — const FText MenuText = FText::Format(FText::FromString(TEXT("{0}")), FText::AsCultureInvariant(EntryName.ToString()));
126 Объявляет — const FText MenuTooltipText = FText::Format(Format, FText::AsCultureInvariant(EntryName.ToString()));
127 Вызывает AddEntryMenuBuilder.AddMenuEntry( MenuText, MenuTooltipText, FSlateIcon(FAppStyle::GetAppStyleSetName(), "OverridePropertiesWidget.AddEntry"), FUIAction(FExecuteAction::CreateSP(this, &SOverridePropertiesWidget::AddEntry, EntryName)) )
```

<a id="sym-1081916"></a>

## SOverridePropertiesWidget::AddEntry

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 135 · function

```
void SOverridePropertiesWidget::AddEntry(FName EntryName)
```

AST · строки 135–142

```
137 Если (OnAddEntry.IsBound() && OnAddEntry.Execute(EntryName))
139   Вызывает ConstructChildren()
140   Вызывает Invalidate(EInvalidateWidget::LayoutAndVolatility)
```

<a id="sym-1081917"></a>

## SPerQualityLevelPropertiesWidget::Construct

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 144 · function

```
void SPerQualityLevelPropertiesWidget::Construct(const typename SOverridePropertiesWidget::FArguments & InArgs)
```

AST · строки 144–151

```
146 Записывает в ToolTip значение FString(TEXT("Add an override for a specific quality level"))
148 Вызывает SOverridePropertiesWidget::Construct(InArgs)
150 Вызывает ConstructChildren()
```

<a id="sym-1081918"></a>

## SPerQualityLevelPropertiesWidget::ConstructChildren

Source/Editor/PropertyEditor/Private/SPerQualityLevelPropertiesWidget.cpp, строка 154 · function

```
void SPerQualityLevelPropertiesWidget::ConstructChildren()
```

AST · строки 154–213

```
156 Объявляет — TSharedPtr<SWrapBox> WrapBox;
158 Объявляет — TArray<FName> Overrides = EntryNames.Get();
159 Записывает в LastEntryNames значение Overrides.Num()
161 Операция — ChildSlot .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(WrapBox, SWrapBox) .UseAllottedSize(true) ]
169 Если (OnGenerateWidget.IsBound())
172   Записывает в bAddedMenuItem значение false
173   Объявляет — FMenuBuilder AddMenuBuilder(true, nullptr, nullptr, true);
175   Объявляет — const FName Section(TEXT("PlatformGroupSection"));
176   Вызывает AddMenuBuilder.BeginSection(Section, FText::FromString(TEXT("Quality Levels")))
178   Объявляет — int32 QualityLevelCount = 0;
179   Цикл с условием — while (QualityLevelCount < static_cast<int32>(EPerQualityLevels::Num))
181     Объявляет — FName QualityName = QualityLevelProperty::QualityLevelToFName(QualityLevelCount++);
182     Объявляет — const FTextFormat Format = NSLOCTEXT("SPerQualityLevelPropertiesWidget", "AddOverrideGroupFor", "Add Override specifically for {0}");
183     Вызывает AddEntryToMenu(QualityName, Format, AddMenuBuilder)
184     Записывает в bAddedMenuItem значение true
188   Вызывает AddMenuBuilder.EndSection()
191   Операция — WrapBox->AddSlot() [ MakeOverrideWidget(NAME_None, NSLOCTEXT("SPerQualityLevelPropertiesWidget", "DefaultQuality", "Default"), Overrides, AddMenuBuilder) ]
196   Перебор — for (FName Override : Overrides)
198     Операция — WrapBox->AddSlot() [ MakeOverrideWidget(Override, FText::AsCultureInvariant(Override.ToString()), Overrides, AddMenuBuilder) ]
204 Иначе
206   Операция — WrapBox->AddSlot() [ SNew(STextBlock) .Text(NSLOCTEXT("SPerQualityLevelPropertiesWidget", "OnGenerateWidgetWarning", "No OnGenerateWidget() Provided")) .ColorAndOpacity(FLinearColor::Red) ]
```

<a id="sym-1081919"></a>

## FPropertyUtilitiesTreeView::FPropertyUtilitiesTreeView

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 33 · function

```
FPropertyUtilitiesTreeView::FPropertyUtilitiesTreeView(SPropertyTreeViewImpl & InView)
```

AST · строки 33–37

```
34 Инициализирует — : View( InView )
36 Записывает в EditConditionParser значение MakeShared<FEditConditionParser>()
```

<a id="sym-1081920"></a>

## FPropertyUtilitiesTreeView::GetNotifyHook

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 39 · function

```
class:FNotifyHook * FPropertyUtilitiesTreeView::GetNotifyHook() const
```

Возвращает результат View.GetNotifyHook без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает View.GetNotifyHook()
```

<a id="sym-1081921"></a>

## FPropertyUtilitiesTreeView::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 44 · function

```
bool FPropertyUtilitiesTreeView::AreFavoritesEnabled() const
```

Возвращает результат View.AreFavoritesEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает View.AreFavoritesEnabled()
```

<a id="sym-1081922"></a>

## FPropertyUtilitiesTreeView::ToggleFavorite

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 49 · function

```
void FPropertyUtilitiesTreeView::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

Передаёт управление View.ToggleFavorite с аргументами  PropertyEditor . Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает View.ToggleFavorite( PropertyEditor )
```

<a id="sym-1081923"></a>

## FPropertyUtilitiesTreeView::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 54 · function

```
void FPropertyUtilitiesTreeView::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

Передаёт управление View.CreateColorPickerWindow с аргументами  PropertyEditor, bUseAlpha . Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает View.CreateColorPickerWindow( PropertyEditor, bUseAlpha )
```

<a id="sym-1081924"></a>

## FPropertyUtilitiesTreeView::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 59 · function

```
void FPropertyUtilitiesTreeView::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

Передаёт управление View.EnqueueDeferredAction с аргументами  DeferredAction . Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает View.EnqueueDeferredAction( DeferredAction )
```

<a id="sym-1081925"></a>

## FPropertyUtilitiesTreeView::ForceRefresh

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 64 · function

```
void FPropertyUtilitiesTreeView::ForceRefresh()
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает RequestRefresh()
```

<a id="sym-1081926"></a>

## FPropertyUtilitiesTreeView::RequestRefresh

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 69 · function

```
void FPropertyUtilitiesTreeView::RequestRefresh()
```

Передаёт управление View.RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает View.RequestRefresh()
```

<a id="sym-1081927"></a>

## FPropertyUtilitiesTreeView::RequestForceRefresh

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 74 · function

```
void FPropertyUtilitiesTreeView::RequestForceRefresh()
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает RequestRefresh()
```

<a id="sym-1081928"></a>

## FPropertyUtilitiesTreeView::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 80 · function

```
bool FPropertyUtilitiesTreeView::IsPropertyEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–83

```
82 Возвращает true
```

<a id="sym-1081929"></a>

## FPropertyUtilitiesTreeView::GetThumbnailPool

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 85 · function

```
TSharedPtr<class FAssetThumbnailPool> FPropertyUtilitiesTreeView::GetThumbnailPool() const
```

AST · строки 85–88

```
87 Возвращает NULL
```

<a id="sym-1081930"></a>

## FPropertyUtilitiesTreeView::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 90 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyUtilitiesTreeView::GetClassViewerFilters() const
```

Границы Ctags · строки 90–95

```
93 Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> NotImplemented;
94 Возвращает NotImplemented
```

<a id="sym-1081931"></a>

## FPropertyUtilitiesTreeView::NotifyStartedChangingProperties

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 97 · function

```
void FPropertyUtilitiesTreeView::NotifyStartedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1081932"></a>

## FPropertyUtilitiesTreeView::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 98 · function

```
void FPropertyUtilitiesTreeView::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1081933"></a>

## FPropertyUtilitiesTreeView::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 100 · function

```
bool FPropertyUtilitiesTreeView::DontUpdateValueWhileEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-1081934"></a>

## FPropertyUtilitiesTreeView::GetSelectedObjects

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 105 · function

```
const TArray<TWeakObjectPtr<UObject>> & FPropertyUtilitiesTreeView::GetSelectedObjects() const
```

Границы Ctags · строки 105–109

```
107 Объявляет — static TArray<TWeakObjectPtr<UObject>> NotSupported;
108 Возвращает NotSupported
```

<a id="sym-1081935"></a>

## FPropertyUtilitiesTreeView::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 111 · function

```
bool FPropertyUtilitiesTreeView::HasClassDefaultObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-1081936"></a>

## FPropertyUtilitiesTreeView::GetEditConditionParser

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 116 · function

```
TSharedPtr<FEditConditionParser> FPropertyUtilitiesTreeView::GetEditConditionParser() const
```

AST · строки 116–119

```
118 Возвращает EditConditionParser
```

<a id="sym-1081937"></a>

## SPropertyTreeViewImpl::SPropertyTreeViewImpl

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 127 · function

```
SPropertyTreeViewImpl::SPropertyTreeViewImpl()
```

AST · строки 127–131

```
128 Инициализирует — : RootPath( FPropertyPath::CreateEmpty() )
129 Пустое тело функции.
```

<a id="sym-1081938"></a>

## SPropertyTreeViewImpl::Construct

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 139 · function

```
void SPropertyTreeViewImpl::Construct(const FArguments & InArgs)
```

AST · строки 139–174

```
141 Записывает в bLockable значение InArgs._IsLockable
142 Записывает в bHasActiveFilter значение false
143 Записывает в bIsLocked значение false
144 Записывает в bAllowSearch значение InArgs._AllowSearch
145 Записывает в bFavoritesAllowed значение InArgs._AllowFavorites
146 Записывает в bShowTopLevelPropertyNodes значение InArgs._ShowTopLevelNodes
147 Записывает в NotifyHook значение InArgs._NotifyHook
148 Записывает в bForceHiddenPropertyVisibility значение InArgs._HiddenPropertyVis
149 Записывает в InitialNameColumnWidth значение InArgs._NameColumnWidth
150 Записывает в bNodeTreeExternallyManaged значение false
151 Записывает в OnPropertySelectionChanged значение InArgs._OnPropertySelectionChanged
152 Записывает в OnPropertyMiddleClicked значение InArgs._OnPropertyMiddleClicked
153 Записывает в ConstructExternalColumnHeaders значение InArgs._ConstructExternalColumnHeaders
154 Записывает в ConstructExternalColumnCell значение InArgs._ConstructExternalColumnCell
156 Если ( !GConfig->GetBool(TEXT("PropertyWindow"), TEXT("ShowFavoritesWindow"), bFavoritesEnabled, GEditorPerProjectIni) )
158   Записывает в bFavoritesEnabled значение false
161 Записывает в bFavoritesEnabled значение bFavoritesEnabled && bFavoritesAllowed
164 Записывает в RootPropertyNode значение MakeShared<FObjectPropertyNode>()
166 Записывает в PropertySettings значение MakeShared<FPropertyUtilitiesTreeView>(*this)
168 Вызывает ConstructPropertyTree()
170 Вызывает FPropertyEditorPermissionList::Get().PermissionListUpdatedDelegate.AddSP(this, &SPropertyTreeViewImpl::OnPermissionListUpdated)
171 Вызывает FPropertyEditorPermissionList::Get().PermissionListEnabledDelegate.AddSP(this, &SPropertyTreeViewImpl::RequestRefresh)
173 Вызывает FInternationalization::Get().OnCultureChanged().AddSP(this, &SPropertyTreeViewImpl::RequestRefresh)
```

<a id="sym-1081939"></a>

## SPropertyTreeViewImpl::OnPermissionListUpdated

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 176 · function

```
void SPropertyTreeViewImpl::OnPermissionListUpdated(TSoftObjectPtr<const UStruct>,FName)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает RequestRefresh()
```

<a id="sym-1081940"></a>

## SPropertyTreeViewImpl::ConstructPropertyTree

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 182 · function

```
void SPropertyTreeViewImpl::ConstructPropertyTree()
```

AST · строки 182–321

```
184 Объявляет — const FString OldFilterText = CurrentFilterText;
185 Вызывает CurrentFilterText.Empty()
187 Вызывает FavoritesTree.Reset()
188 Вызывает PropertyTree.Reset()
189 Вызывает FilterTextBox.Reset()
192 Объявляет — float PaddingBeforeFilter = ( bAllowSearch || bFavoritesAllowed || bLockable ) ? 5.0f : 0.0f;
193 Объявляет — float PaddingAfterFilter = ( bAllowSearch || bFavoritesAllowed || bLockable ) ? 10.0f : 0.0f;
195 Объявляет — ESelectionMode::Type SelectionMode = ESelectionMode::None;
196 Если ( OnPropertySelectionChanged.IsBound() )
198   Записывает в SelectionMode значение ESelectionMode::Single
201 Операция — this->ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .VAlign( VAlign_Fill ) .Padding( PaddingBeforeFilter ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .HAlign( HAlign_Fill ) .FillWidth(1.0f) .Padding(0,0,3,0) [ SAssignNew( FilterTextBox, SSearchBox ) .Visibility( bAllowSearch ? EVisibility::Visible : EVisibility::Collapsed ) .OnTextChanged( this, &SPropertyTreeViewImpl::OnFilterTextChanged ) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SButton ) .Visibility( bFavoritesAllowed ? EVisibility::Visible : EVisibility::Collapsed ) .OnClicked( this, &SPropertyTreeViewImpl::OnToggleFavoritesClicked ) .ContentPadding(1.0f) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) [ SNew( SImage ) .Image( this, &SPropertyTreeViewImpl::OnGetFavoriteButtonImageResource ) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SButton ) .Visibility( bLockable ? EVisibility::Visible : EVisibility::Collapsed ) .OnClicked( this, &SPropertyTreeViewImpl::OnLockButtonClicked ) .ContentPadding(1.0f) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) [ SNew( SImage ) .Image( this, &SPropertyTreeViewImpl::OnGetLockButtonImageResource ) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SVerticalBox::Slot() .AutoHeight() .VAlign( VAlign_Top ) .MaxHeight(200.0f) [ SAssignNew( FavoritesTree, SPropertyTree ) .Visibility( this, &SPropertyTreeViewImpl::OnGetFavoritesVisibility ) .TreeItemsSource( &TopLevelFavorites ) .OnGetChildren( this, &SPropertyTreeViewImpl::OnGetChildFavoritesForPropertyNode ) .OnGenerateRow( this, &SPropertyTreeViewImpl::OnGenerateRowForPropertyTree ) .SelectionMode( ESelectionMode::None ) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(PropertyTreeConstants::ColumnId_Name) .DefaultLabel(PropertyTreeConstants::ColumnText_Name) .FillWidth(200) +SHeaderRow::Column(PropertyTreeConstants::ColumnId_Property) .DefaultLabel(PropertyTreeConstants::ColumnText_Property) .FillWidth(800) ) ] +SVerticalBox::Slot() .VAlign( VAlign_Fill ) .FillHeight(1.0f) .Padding( 0.0f, PaddingAfterFilter, 0.0f, 0.0f ) [ SAssignNew( PropertyTree, SPropertyTree ) .TreeItemsSource( &TopLevelPropertyNodes ) .OnGetChildren( this, &SPropertyTreeViewImpl::OnGetChildrenForPropertyNode ) .OnGenerateRow( this, &SPropertyTreeViewImpl::OnGenerateRowForPropertyTree ) .OnSelectionChanged( this, &SPropertyTreeViewImpl::OnSelectionChanged ) .SelectionMode( SelectionMode ) .HeaderRow ( SAssignNew(ColumnHeaderRow, SHeaderRow) +SHeaderRow::Column(PropertyTreeConstants::ColumnId_Name) .FillWidth(InitialNameColumnWidth) [ SNew(SBorder) .Padding(3.0f) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ SNew(STextBlock) .Text( NSLOCTEXT("PropertyEditor", "NameColumn", "Name") ) ] ] +SHeaderRow::Column(PropertyTreeConstants::ColumnId_Property) .FillWidth(1.0f) [ SNew(SBorder) .Padding(3.0f) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ SNew(STextBlock) .Text( NSLOCTEXT("PropertyEditor", "PropertyColumn", "Value") ) ] ] ) ] ]
315 Если (!OldFilterText.IsEmpty())
317   Вызывает SetFilterText(FText::FromString(OldFilterText))
320 Вызывает ConstructExternalColumnHeaders.ExecuteIfBound( ColumnHeaderRow.ToSharedRef() )
```

<a id="sym-1081941"></a>

## SPropertyTreeViewImpl::OnToggleFavoritesClicked

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 323 · function

```
FReply SPropertyTreeViewImpl::OnToggleFavoritesClicked()
```

AST · строки 323–334

```
325 Вызывает check( RootPropertyNode.IsValid() )
328 Записывает в bFavoritesEnabled значение !bFavoritesEnabled
331 Вызывает GConfig->SetBool(TEXT("PropertyWindow"), TEXT("ShowFavoritesWindow"), bFavoritesEnabled, GEditorPerProjectIni)
333 Возвращает FReply::Handled()
```

<a id="sym-1081942"></a>

## SPropertyTreeViewImpl::OnLockButtonClicked

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 336 · function

```
FReply SPropertyTreeViewImpl::OnLockButtonClicked()
```

AST · строки 336–340

```
338 Записывает в bIsLocked значение !bIsLocked
339 Возвращает FReply::Handled()
```

<a id="sym-1081943"></a>

## SPropertyTreeViewImpl::SetFilterText

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 342 · function

```
void SPropertyTreeViewImpl::SetFilterText(const FText & InFilterText)
```

Передаёт управление FilterTextBox->SetText с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает FilterTextBox->SetText(InFilterText)
```

<a id="sym-1081944"></a>

## SPropertyTreeViewImpl::OnFilterTextChanged

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 348 · function

```
void SPropertyTreeViewImpl::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 348–376

```
350 Объявляет — const bool bFilterCleared = InFilterText.ToString().Len() == 0 && CurrentFilterText.Len() > 0;
351 Объявляет — const bool bFilterJustActivated = CurrentFilterText.Len() == 0 && InFilterText.ToString().Len() > 0;
353 Записывает в CurrentFilterText значение InFilterText.ToString()
355 Если ( bFilterJustActivated )
359   Вызывает PreFilterExpansionSet.Empty()
360   Вызывает PropertyTree->GetExpandedItems( PreFilterExpansionSet )
363 Вызывает FilterView( CurrentFilterText )
365 Если ( bFilterCleared )
368   Вызывает PropertyTree->ClearExpandedItems()
371   Цикл — for( TSet< TSharedPtr<FPropertyNode> >::TConstIterator It( PreFilterExpansionSet ); It; ++It )
373     Вызывает PropertyTree->SetItemExpansion( *It, true )
```

<a id="sym-1081945"></a>

## SPropertyTreeViewImpl::OnGetFavoritesVisibility

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 379 · function

```
EVisibility SPropertyTreeViewImpl::OnGetFavoritesVisibility() const
```

AST · строки 379–388

```
381 Если ( bFavoritesEnabled )
383   Возвращает EVisibility::Visible
387 Возвращает EVisibility::Collapsed
```

<a id="sym-1081946"></a>

## SPropertyTreeViewImpl::OnGetFilterButtonImageResource

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 391 · function

```
const FSlateBrush * SPropertyTreeViewImpl::OnGetFilterButtonImageResource() const
```

AST · строки 391–401

```
393 Если ( bHasActiveFilter )
395   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.FilterCancel"))
397 Иначе
399   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.FilterSearch"))
```

<a id="sym-1081947"></a>

## SPropertyTreeViewImpl::OnGetFavoriteButtonImageResource

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 404 · function

```
const FSlateBrush * SPropertyTreeViewImpl::OnGetFavoriteButtonImageResource() const
```

AST · строки 404–414

```
406 Если ( bFavoritesEnabled )
408   Возвращает FAppStyle::GetBrush(TEXT("Icons.Star"))
410 Иначе
412   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Favorites_Disabled"))
```

<a id="sym-1081948"></a>

## SPropertyTreeViewImpl::OnGetLockButtonImageResource

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 417 · function

```
const FSlateBrush * SPropertyTreeViewImpl::OnGetLockButtonImageResource() const
```

AST · строки 417–427

```
419 Если ( bIsLocked )
421   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Locked"))
423 Иначе
425   Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-1081949"></a>

## SetExpandedItems

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 437 · function

```
void SetExpandedItems(const TSharedPtr<FPropertyNode> & InPropertyNode,TSharedRef<SPropertyTree> & InPropertyTree,const TArray<FString> & InExpandedItems)
```

AST · строки 437–460

```
440 Объявляет — const bool bWithArrayIndex = true;
442 Объявляет — FString Path;
443 Вызывает Path.Empty(128)
444 Вызывает InPropertyNode->GetQualifiedName(Path, bWithArrayIndex)
446 Цикл — for (int32 i = 0; i < InExpandedItems.Num(); ++i)
448   Если ( InExpandedItems[i] == Path )
450     Вызывает InPropertyNode->SetNodeFlags( EPropertyNodeFlags::Expanded, true )
451     Вызывает InPropertyTree->SetItemExpansion( InPropertyNode, true )
452     Выходит из ближайшего цикла или switch — break;
456 Цикл — for( int32 NodeIndex = 0; NodeIndex < InPropertyNode->GetNumChildNodes(); ++NodeIndex )
458   Вызывает SetExpandedItems( InPropertyNode->GetChildNode( NodeIndex ), InPropertyTree, InExpandedItems )
```

<a id="sym-1081950"></a>

## SPropertyTreeViewImpl::SaveExpandedItems

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 465 · function

```
void SPropertyTreeViewImpl::SaveExpandedItems()
```

AST · строки 465–505

```
467 Если ( RootPropertyNode->GetNumChildNodes() > 0 )
469   Объявляет — TSet< TSharedPtr<FPropertyNode> > ExpandedNodes;
470   Вызывает PropertyTree->GetExpandedItems(ExpandedNodes)
472   Объявляет — TArray<FString> ExpandedItemNames;
474   Цикл — for( TSet< TSharedPtr<FPropertyNode> >::TConstIterator It(ExpandedNodes); It; ++It )
476     Объявляет — TSharedPtr<FPropertyNode> PropertyNode = *It;
479     Если (PropertyNode->GetParentNode())
481       Объявляет — const bool bWithArrayIndex = true;
482       Объявляет — FString Path;
483       Вызывает Path.Empty(128)
484       Вызывает PropertyNode->GetQualifiedName(Path, bWithArrayIndex)
486       Операция — new( ExpandedItemNames )FString( Path )
491   Объявляет — UClass* BestBaseClass = RootPropertyNode->GetObjectBaseClass();
493   Цикл — for( UClass* Class = BestBaseClass; Class && ((BestBaseClass == Class) || (Class!=AActor::StaticClass())); Class = Class->GetSuperClass() )
495     Объявляет — FString ExpansionName = Class->GetName();
502     Вызывает GConfig->SetSingleLineArray(TEXT("PropertyWindowExpansion"), *ExpansionName, ExpandedItemNames, GEditorPerProjectIni)
```

<a id="sym-1081951"></a>

## SPropertyTreeViewImpl::SaveColumnWidths

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 507 · function

```
void SPropertyTreeViewImpl::SaveColumnWidths()
```

AST · строки 507–516

```
509 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ColumnHeaderRow->GetColumns();
510 Цикл — for (int32 Idx = 0; Idx < Columns.Num(); ++Idx)
512   Объявляет — const SHeaderRow::FColumn& Column = Columns[Idx];
513   Объявляет — const float Width = Column.GetWidth();
514   Вызывает GConfig->SetFloat(TEXT("PropertyWindowWidths"), *Column.ColumnId.ToString(), Width, GEditorPerProjectIni)
```

<a id="sym-1081952"></a>

## SPropertyTreeViewImpl::ExpandAllNodes

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 518 · function

```
void SPropertyTreeViewImpl::ExpandAllNodes()
```

AST · строки 518–524

```
520 Цикл — for (int32 Idx = 0; Idx < TopLevelPropertyNodes.Num(); ++Idx)
522   Вызывает RequestItemExpanded(TopLevelPropertyNodes[Idx], true, false)
```

<a id="sym-1081953"></a>

## SPropertyTreeViewImpl::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 527 · function

```
void SPropertyTreeViewImpl::RestoreExpandedItems()
```

AST · строки 527–547

```
529 Объявляет — TArray<FString> ExpandedItems;
530 Объявляет — UClass* BestBaseClass = RootPropertyNode->GetObjectBaseClass();
532 Цикл — for( UClass* Class = BestBaseClass; Class && ((BestBaseClass == Class) || (Class!=AActor::StaticClass())); Class = Class->GetSuperClass() )
534   Объявляет — FString ExpansionName = Class->GetName();
541   Вызывает GConfig->GetSingleLineArray(TEXT("PropertyWindowExpansion"), *ExpansionName, ExpandedItems, GEditorPerProjectIni)
543   Объявляет — TSharedRef<SPropertyTree> PropertyTreeRef = PropertyTree.ToSharedRef();
544   Вызывает SetExpandedItems( RootPropertyNode, PropertyTreeRef, ExpandedItems )
```

<a id="sym-1081954"></a>

## SPropertyTreeViewImpl::RestoreColumnWidths

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 549 · function

```
void SPropertyTreeViewImpl::RestoreColumnWidths()
```

AST · строки 549–561

```
551 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ColumnHeaderRow->GetColumns();
552 Цикл — for (int32 Idx = 0; Idx < Columns.Num(); ++Idx)
554   Объявляет — const SHeaderRow::FColumn& Column = Columns[Idx];
555   Объявляет — float Width = 1.0f;
556   Если ( GConfig->GetFloat(TEXT("PropertyWindowWidths"), *Column.ColumnId.ToString(), Width, GEditorPerProjectIni) )
558     Вызывает ColumnHeaderRow->SetColumnWidth( Column.ColumnId, Width )
```

<a id="sym-1081955"></a>

## SPropertyTreeViewImpl::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 563 · function

```
void SPropertyTreeViewImpl::EnqueueDeferredAction(FSimpleDelegate & DeferredAction)
```

Передаёт управление DeferredActions.Add с аргументами  DeferredAction . Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает DeferredActions.Add( DeferredAction )
```

<a id="sym-1081956"></a>

## SPropertyTreeViewImpl::SetFromExistingTree

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 568 · function

```
void SPropertyTreeViewImpl::SetFromExistingTree(TSharedPtr<FObjectPropertyNode> RootNode,TSharedPtr<FPropertyNode> PropertyToView)
```

AST · строки 568–597

```
570 Записывает в RootPropertyNode значение RootNode
572 Объявляет — TSharedPtr<FPropertyNode> ParentPropertyNode = PropertyToView->GetParentNodeSharedPtr();
573 Если ( ParentPropertyNode.IsValid() && ParentPropertyNode->GetProperty() && ParentPropertyNode->GetProperty()->IsA( FArrayProperty::StaticClass() ) )
576   Вызывает UpdateTopLevelPropertyNodes( ParentPropertyNode )
577   Объявляет — const bool bExpand = true;
578   Объявляет — bool bRecrsiveExpand = false;
581   Вызывает RequestItemExpanded( ParentPropertyNode, bExpand, bRecrsiveExpand )
584   Записывает в bRecrsiveExpand значение true
585   Вызывает RequestItemExpanded( PropertyToView, bExpand, bRecrsiveExpand )
587 Иначе
590   Вызывает UpdateTopLevelPropertyNodes( PropertyToView )
592   Вызывает RequestItemExpanded( PropertyToView, true, true )
595 Записывает в bNodeTreeExternallyManaged значение true
596 Вызывает RequestRefresh()
```

<a id="sym-1081957"></a>

## SPropertyTreeViewImpl::UpdateTopLevelPropertyNodes

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 600 · function

```
void SPropertyTreeViewImpl::UpdateTopLevelPropertyNodes(TSharedPtr<FPropertyNode> FirstVisibleNode)
```

AST · строки 600–618

```
602 Вызывает TopLevelPropertyNodes.Empty()
604 Если ( FirstVisibleNode.IsValid() )
606   Объявляет — FObjectPropertyNode* ObjNode = FirstVisibleNode->AsObjectNode();
607   Если ( ObjNode || !bShowTopLevelPropertyNodes )
611     Вызывает OnGetChildrenForPropertyNode( FirstVisibleNode, TopLevelPropertyNodes )
613   Иначе
613     Если ( bShowTopLevelPropertyNodes )
615       Вызывает TopLevelPropertyNodes.Add( FirstVisibleNode )
```

<a id="sym-1081958"></a>

## SPropertyTreeViewImpl::MarkFavorites

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 623 · function

```
void SPropertyTreeViewImpl::MarkFavorites()
```

AST · строки 623–630

```
625 Вызывает check( RootPropertyNode.IsValid() )
627 Вызывает TopLevelFavorites.Empty()
628 Вызывает MarkFavoritesInternal( RootPropertyNode, false )
629 Вызывает RootPropertyNode->ProcessSeenFlagsForFavorites()
```

<a id="sym-1081959"></a>

## SPropertyTreeViewImpl::MarkFavoritesInternal

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 638 · function

```
void SPropertyTreeViewImpl::MarkFavoritesInternal(TSharedPtr<FPropertyNode> InPropertyNode,bool bAnyParentIsFavorite)
```

AST · строки 638–670

```
640 Объявляет — FString Path;
641 Вызывает Path.Empty(256)
643 Объявляет — bool bShouldBeFavorite = false;
646 Объявляет — const bool bWithArrayIndex = false;
647 Вызывает InPropertyNode->GetQualifiedName(Path, bWithArrayIndex)
651 Если ( FavoritesList.Find( Path ) )
653   Записывает в bShouldBeFavorite значение true
656 Вызывает InPropertyNode->SetNodeFlags(EPropertyNodeFlags::IsFavorite, bShouldBeFavorite)
658 Если ( bShouldBeFavorite && !bAnyParentIsFavorite )
660   Вызывает TopLevelFavorites.Add( InPropertyNode )
664 Цикл — for( int32 x = 0 ; x < InPropertyNode->GetNumChildNodes(); ++x )
666   Объявляет — TSharedPtr<FPropertyNode> ChildTreeNode = InPropertyNode->GetChildNode(x);
667   Вызывает check( ChildTreeNode.IsValid() )
668   Вызывает MarkFavoritesInternal( ChildTreeNode, bShouldBeFavorite | bAnyParentIsFavorite )
```

<a id="sym-1081960"></a>

## SPropertyTreeViewImpl::IsPropertyNodeVisible

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 672 · function

```
bool SPropertyTreeViewImpl::IsPropertyNodeVisible(TSharedPtr<FPropertyNode> InPropertyNode)
```

AST · строки 672–750

```
675 Если (InPropertyNode->AsObjectNode())
677   Возвращает true
681 Если (!InPropertyNode->IsVisible())
683   Возвращает false
687 Если (InPropertyNode->AsCategoryNode())
689   Объявляет — bool bHasVisibleChild = false;
692   Если (FPropertyEditorPermissionList::Get().IsEnabled())
694     Цикл — for( int32 GrandChildIndex = 0; GrandChildIndex < InPropertyNode->GetNumChildNodes(); ++GrandChildIndex )
696       Объявляет — const TSharedPtr<FPropertyNode> GrandChildNode = InPropertyNode->GetChildNode( GrandChildIndex );
698       Если (IsPropertyNodeVisible(GrandChildNode) && GrandChildNode->IsVisible())
700         Записывает в bHasVisibleChild значение true
701         Выходит из ближайшего цикла или switch — break;
706   Иначе
708     Записывает в bHasVisibleChild значение InPropertyNode->GetNumChildNodes() > 0
711   Возвращает bHasVisibleChild
715 Объявляет — bool bPropertyVisible = true;
717 Объявляет — const FProperty* Property = InPropertyNode->GetProperty();
718 Если (Property != NULL)
721   Если (FPropertyEditorPermissionList::Get().IsEnabled())
723     Обновляет bPropertyVisible операцией &= с FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(FDetailTreeNode::GetPropertyNodeBaseStructure(InPropertyNode->GetParentNode()), Property->GetFName())
725     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < RootPropertyNode->GetNumObjects(); ++ObjectIndex)
727       Объявляет — UObject* ObjectToCheck = RootPropertyNode->GetUObject(ObjectIndex);
729       Объявляет — const UClass* ObjClass = Cast<UClass>(ObjectToCheck);
730       Если (ObjClass == nullptr)
732         Записывает в ObjClass значение ObjectToCheck->GetClass()
735       Если (ObjClass)
737         Обновляет bPropertyVisible операцией &= с FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(ObjClass, Property->GetFName())
742   Если (IsPropertyVisible.IsBound())
744     Объявляет — const FPropertyAndParent PropertyAndParent(InPropertyNode.ToSharedRef());
745     Обновляет bPropertyVisible операцией &= с IsPropertyVisible.Execute(PropertyAndParent)
749 Возвращает bPropertyVisible
```

<a id="sym-1081961"></a>

## SPropertyTreeViewImpl::OnGetChildrenForPropertyNode

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 752 · function

```
void SPropertyTreeViewImpl::OnGetChildrenForPropertyNode(TSharedPtr<FPropertyNode> InPropertyNode,TArray<TSharedPtr<FPropertyNode>> & OutChildren)
```

AST · строки 752–806

```
754 Если ( CurrentFilterText.Len() > 0 )
756   Если ( InPropertyNode->HasNodeFlags( EPropertyNodeFlags::IsSeenDueToChildFiltering ) )
759     Вызывает RequestItemExpanded( InPropertyNode, true )
761   Иначе
761     Если ( InPropertyNode->HasNodeFlags( EPropertyNodeFlags::AutoExpanded ) )
765       Вызывает InPropertyNode->SetNodeFlags( EPropertyNodeFlags::AutoExpanded, false )
766       Вызывает RequestItemExpanded( InPropertyNode, false )
769 Иначе
772   Если ( InPropertyNode->HasNodeFlags(EPropertyNodeFlags::Expanded) != 0 && InPropertyNode->HasNodeFlags(EPropertyNodeFlags::HasEverBeenExpanded) == 0 )
774     Вызывает RequestItemExpanded( InPropertyNode, true )
778   Вызывает InPropertyNode->SetNodeFlags( EPropertyNodeFlags::AutoExpanded, false )
782 Вызывает InPropertyNode->SetNodeFlags(EPropertyNodeFlags::HasEverBeenExpanded, true)
784 Цикл — for( int32 ChildIndex = 0; ChildIndex < InPropertyNode->GetNumChildNodes(); ++ChildIndex )
786   Объявляет — TSharedPtr<FPropertyNode> ChildNode = InPropertyNode->GetChildNode( ChildIndex );
788   Объявляет — const bool bPropertyVisible = IsPropertyNodeVisible(ChildNode);
790   Если (bPropertyVisible)
792     Объявляет — const FObjectPropertyNode* ObjNode = ChildNode->AsObjectNode();
794     Если ( ObjNode )
798       Вызывает OnGetChildrenForPropertyNode( ChildNode, OutChildren )
800     Иначе
802       Вызывает OutChildren.Add(ChildNode)
```

<a id="sym-1081962"></a>

## SPropertyTreeViewImpl::OnGetChildFavoritesForPropertyNode

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 809 · function

```
void SPropertyTreeViewImpl::OnGetChildFavoritesForPropertyNode(TSharedPtr<FPropertyNode> InPropertyNode,TArray<TSharedPtr<FPropertyNode>> & OutChildren)
```

AST · строки 809–836

```
811 Цикл — for( int32 ChildIndex = 0; ChildIndex < InPropertyNode->GetNumChildNodes(); ++ChildIndex )
813   Объявляет — TSharedPtr<FPropertyNode> ChildNode = InPropertyNode->GetChildNode( ChildIndex );
814   Объявляет — FObjectPropertyNode* ObjNode = ChildNode->AsObjectNode();
815   Объявляет — FCategoryPropertyNode* CatNode = ChildNode->AsCategoryNode();
817   Объявляет — bool bIsChildOfFavorite = ChildNode->IsChildOfFavorite();
818   Если ( ObjNode || (CatNode && !bIsChildOfFavorite) )
823     Вызывает OnGetChildFavoritesForPropertyNode( ChildNode, OutChildren )
825   Иначе
827     Если ( ChildNode->HasNodeFlags( EPropertyNodeFlags::IsFavorite ) || ChildNode->HasNodeFlags( EPropertyNodeFlags::IsSeenDueToChildFavorite ) || bIsChildOfFavorite )
831       Вызывает OutChildren.Add( ChildNode )
```

<a id="sym-1081963"></a>

## SPropertyTreeViewImpl::RequestRefresh

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 838 · function

```
void SPropertyTreeViewImpl::RequestRefresh()
```

AST · строки 838–842

```
840 Вызывает PropertyTree->RequestTreeRefresh()
841 Вызывает FavoritesTree->RequestTreeRefresh()
```

<a id="sym-1081964"></a>

## SPropertyTreeViewImpl::SetObjectArray

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 844 · function

```
void SPropertyTreeViewImpl::SetObjectArray(const TArray<UObject * > & InObjects)
```

AST · строки 844–897

```
846 Вызывает check( RootPropertyNode.IsValid() )
848 Вызывает PreSetObject()
850 Объявляет — TArray<UObject*> SetObjects;
851 Вызывает SetObjects.Reserve(InObjects.Num())
853 Объявляет — bool bOwnedByLockedLevel = false;
854 Перебор — for(UObject* Object : InObjects)
856   Вызывает RootPropertyNode->AddObject(Object)
862 Вызывает PostSetObject()
865 Если ( !RootPropertyNode->GetObjectBaseClass() )
867   Записывает в Title значение NSLOCTEXT("PropertyView", "NothingSelectedTitle", "Nothing selected").ToString()
869 Иначе
869   Если ( RootPropertyNode->GetNumObjects() == 1 )
872     Объявляет — const UObject* Object = RootPropertyNode->ObjectConstIterator()->Get();
873     Объявляет — FString ObjectName = Object->GetName();
874     Если ( Object->GetClass()->GetDefaultObject() == Object )
876       Записывает в ObjectName значение Object->GetClass()->GetName()
878     Иначе
881       Объявляет — const AActor* Actor = Cast<const AActor >( Object );
882       Если ( Actor != NULL && !Object->IsTemplate() )
885         Записывает в ObjectName значение Actor->GetActorLabel()
889     Записывает в Title значение ObjectName
891   Иначе
893     Записывает в Title значение FText::Format( NSLOCTEXT("PropertyView", "MultipleSelectedFmt", "{0} ({1} selected)"), FText::FromString(RootPropertyNode->GetObjectBaseClass()->GetName()), RootPropertyNode->GetNumObjects() ).ToString()
896 Вызывает OnObjectArrayChanged.ExecuteIfBound(Title, SetObjects)
```

<a id="sym-1081965"></a>

## SPropertyTreeViewImpl::GetRootPath

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 899 · function

```
TSharedRef<FPropertyPath> SPropertyTreeViewImpl::GetRootPath() const
```

AST · строки 899–902

```
901 Возвращает RootPath
```

<a id="sym-1081966"></a>

## SPropertyTreeViewImpl::SetRootPath

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 904 · function

```
void SPropertyTreeViewImpl::SetRootPath(const TSharedPtr<FPropertyPath> & Path)
```

AST · строки 904–923

```
906 Если ( Path.IsValid() )
908   Записывает в RootPath значение Path.ToSharedRef()
910 Иначе
912   Записывает в RootPath значение FPropertyPath::CreateEmpty()
915 Вызывает ConstructPropertyTree()
916 Вызывает UpdateTopLevelPropertyNodes( FPropertyNode::FindPropertyNodeByPath( RootPath, RootPropertyNode.ToSharedRef() ) )
919 Вызывает RestoreExpandedItems()
922 Вызывает RestoreColumnWidths()
```

<a id="sym-1081967"></a>

## SPropertyTreeViewImpl::ReplaceObjects

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 925 · function

```
void SPropertyTreeViewImpl::ReplaceObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

AST · строки 925–963

```
928 Объявляет — TArray<UObject*> NewObjectList;
929 Объявляет — bool bObjectsReplaced = false;
931 Объявляет — TArray< FObjectPropertyNode* > ObjectNodes;
932 Вызывает PropertyEditorHelpers::CollectObjectNodes( RootPropertyNode, ObjectNodes )
934 Цикл — for( int32 ObjectNodeIndex = 0; ObjectNodeIndex < ObjectNodes.Num(); ++ObjectNodeIndex )
936   Объявляет — FObjectPropertyNode* CurrentNode = ObjectNodes[ObjectNodeIndex];
939   Цикл — for ( TPropObjectIterator Itor( CurrentNode->ObjectIterator() ); Itor; ++Itor )
941     Объявляет — UObject* Replacement = OldToNewObjectMap.FindRef( Itor->Get() );
942     Если ( Replacement )
944       Записывает в bObjectsReplaced значение true
945       Если ( CurrentNode == RootPropertyNode.Get() )
948         Вызывает NewObjectList.Add( Replacement )
951     Иначе
951       Если ( CurrentNode == RootPropertyNode.Get() )
954         Вызывает NewObjectList.Add( Itor->Get() )
959 Если ( bObjectsReplaced )
961   Вызывает SetObjectArray( NewObjectList )
```

<a id="sym-1081968"></a>

## SPropertyTreeViewImpl::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 965 · function

```
void SPropertyTreeViewImpl::RemoveDeletedObjects(const TArray<UObject * > & DeletedObjects)
```

AST · строки 965–990

```
967 Объявляет — TArray<UObject*> NewObjectList;
968 Объявляет — bool bObjectsRemoved = false;
971 Цикл — for ( TPropObjectIterator Itor( RootPropertyNode->ObjectIterator() ); Itor; ++Itor )
973   Если ( DeletedObjects.Contains( Itor->Get() ) )
976     Записывает в bObjectsRemoved значение true
978   Иначе
981     Вызывает NewObjectList.Add( Itor->Get() )
986 Если ( bObjectsRemoved )
988   Вызывает SetObjectArray( NewObjectList )
```

<a id="sym-1081969"></a>

## SPropertyTreeViewImpl::RemoveInvalidActors

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 997 · function

```
void SPropertyTreeViewImpl::RemoveInvalidActors(const TSet<AActor * > & ValidActors)
```

AST · строки 997–1023

```
999 Объявляет — TArray<UObject*> ResetArray;
1001 Объявляет — bool bAllFound = true;
1002 Цикл — for ( TPropObjectIterator Itor( RootPropertyNode->ObjectIterator() ); Itor; ++Itor )
1004   Объявляет — AActor* Actor = Cast<AActor>( Itor->Get() );
1006   Объявляет — bool bFound = ValidActors.Contains( Actor );
1009   Если ( bFound )
1011     Вызывает ResetArray.Add(Actor)
1013   Иначе
1015     Записывает в bAllFound значение false
1019 Если ( !bAllFound )
1021   Вызывает SetObjectArray( ResetArray )
```

<a id="sym-1081970"></a>

## SPropertyTreeViewImpl::PreSetObject

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1027 · function

```
void SPropertyTreeViewImpl::PreSetObject()
```

AST · строки 1027–1038

```
1029 Вызывает check( RootPropertyNode.IsValid() )
1032 Вызывает SaveExpandedItems()
1035 Вызывает SaveColumnWidths()
1037 Вызывает RootPropertyNode->RemoveAllObjects()
```

<a id="sym-1081971"></a>

## SPropertyTreeViewImpl::PostSetObject

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1041 · function

```
void SPropertyTreeViewImpl::PostSetObject()
```

AST · строки 1041–1073

```
1043 Вызывает check( RootPropertyNode.IsValid() )
1044 Вызывает check( !bNodeTreeExternallyManaged )
1046 Вызывает DestroyColorPicker()
1049 Вызывает ConstructPropertyTree()
1051 Объявляет — FPropertyNodeInitParams InitParams;
1052 Записывает в InitParams.ParentNode значение NULL
1053 Записывает в InitParams.Property значение NULL
1054 Записывает в InitParams.ArrayOffset значение 0
1055 Записывает в InitParams.ArrayIndex значение INDEX_NONE
1056 Записывает в InitParams.bAllowChildren значение true
1057 Записывает в InitParams.bForceHiddenPropertyVisibility значение bForceHiddenPropertyVisibility
1059 Вызывает RootPropertyNode->InitNode( InitParams )
1061 Вызывает RootPropertyNode->ProcessSeenFlags(true)
1062 Вызывает UpdateTopLevelPropertyNodes( FPropertyNode::FindPropertyNodeByPath( RootPath, RootPropertyNode.ToSharedRef() ) )
1064 Вызывает LoadFavorites()
1067 Вызывает RestoreExpandedItems()
1070 Вызывает RestoreColumnWidths()
1072 Вызывает RequestRefresh()
```

<a id="sym-1081972"></a>

## SPropertyTreeViewImpl::FilterView

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1080 · function

```
void SPropertyTreeViewImpl::FilterView(const FString & InFilterText)
```

AST · строки 1080–1101

```
1082 Объявляет — TArray<FString> FilterStrings;
1084 Объявляет — FString ParseString = InFilterText;
1086 Вызывает ParseString.TrimStartAndEndInline()
1087 Вызывает ParseString.ParseIntoArray(FilterStrings, TEXT(" "), true)
1089 Вызывает RootPropertyNode->FilterNodes( FilterStrings )
1090 Вызывает RootPropertyNode->ProcessSeenFlags(true)
1092 Записывает в bHasActiveFilter значение FilterStrings.Num() > 0
1094 Если ( !bNodeTreeExternallyManaged )
1096   Вызывает UpdateTopLevelPropertyNodes( FPropertyNode::FindPropertyNodeByPath( RootPath, RootPropertyNode.ToSharedRef() ) )
1100 Вызывает RequestRefresh()
```

<a id="sym-1081973"></a>

## SPropertyTreeViewImpl::Tick

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1104 · function

```
void SPropertyTreeViewImpl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1104–1151

```
1106 Вызывает check( RootPropertyNode.IsValid() )
1109 Вызывает RootPropertyNode->PurgeKilledObjects()
1111 Цикл — for( int32 ActionIndex = 0; ActionIndex < DeferredActions.Num(); ++ActionIndex )
1113   Вызывает DeferredActions[ActionIndex].ExecuteIfBound()
1115 Вызывает DeferredActions.Empty()
1117 Объявляет — EPropertyDataValidationResult Result = RootPropertyNode->EnsureDataIsValid();
1118 Если ( Result == EPropertyDataValidationResult::PropertiesChanged || Result == EPropertyDataValidationResult::ArraySizeChanged || Result == EPropertyDataValidationResult::EditInlineNewValueChanged )
1121   Вызывает FilterView( CurrentFilterText )
1123 Иначе
1123   Если ( Result == EPropertyDataValidationResult::ObjectInvalid && !bNodeTreeExternallyManaged )
1125     Объявляет — TArray<UObject*> ResetArray;
1126     Цикл — for ( TPropObjectIterator Itor( RootPropertyNode->ObjectIterator() ) ; Itor ; ++Itor )
1128       Объявляет — TWeakObjectPtr<UObject> Object = *Itor;
1130       Если ( Object.IsValid() )
1132         Вызывает ResetArray.Add( Object.Get() )
1136     Вызывает SetObjectArray(ResetArray)
1140 Если ( FilteredNodesRequestingExpansionState.Num() > 0 )
1143   Цикл — for( TMap<TSharedPtr<FPropertyNode>, bool >::TConstIterator It(FilteredNodesRequestingExpansionState); It; ++It )
1145     Вызывает PropertyTree->SetItemExpansion( It.Key(), It.Value() )
1146     Вызывает It.Key()->SetNodeFlags( EPropertyNodeFlags::Expanded, It.Value() )
1149   Вызывает FilteredNodesRequestingExpansionState.Empty()
```

<a id="sym-1081974"></a>

## SPropertyTreeViewImpl::CreatePropertyEditor

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1158 · function

```
TSharedRef<ITableRow> SPropertyTreeViewImpl::CreatePropertyEditor(TSharedPtr<FPropertyNode> InPropertyNode,const TSharedPtr<STableViewBase> & OwnerTable)
```

AST · строки 1158–1177

```
1160 Объявляет — FCategoryPropertyNode* CategoryNode = InPropertyNode->AsCategoryNode();
1162 Если (CategoryNode != nullptr)
1166   Возвращает SNew( SPropertyTreeCategoryRow, OwnerTable.ToSharedRef() ) .DisplayName( CategoryNode->GetDisplayName() )
1169 Иначе
1171   Объявляет — TSharedRef< IPropertyUtilities > PropertyUtilities = PropertySettings.ToSharedRef();
1172   Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( InPropertyNode.ToSharedRef(), PropertyUtilities );
1173   Возвращает SNew( SPropertyEditorTableRow, PropertyEditor, PropertyUtilities, OwnerTable.ToSharedRef() ) .OnMiddleClicked( OnPropertyMiddleClicked ) .ConstructExternalColumnCell( ConstructExternalColumnCell )
```

<a id="sym-1081975"></a>

## SPropertyTreeViewImpl::OnGenerateRowForPropertyTree

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1182 · function

```
TSharedRef<ITableRow> SPropertyTreeViewImpl::OnGenerateRowForPropertyTree(TSharedPtr<FPropertyNode> InPropertyNode,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат CreatePropertyEditor с аргументами  InPropertyNode, OwnerTable . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1186

```
1185 Возвращает CreatePropertyEditor( InPropertyNode, OwnerTable )
```

<a id="sym-1081976"></a>

## SPropertyTreeViewImpl::OnSelectionChanged

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1188 · function

```
void SPropertyTreeViewImpl::OnSelectionChanged(TSharedPtr<FPropertyNode> InPropertyNode,ESelectInfo::Type SelectInfo)
```

AST · строки 1188–1194

```
1190 Если (InPropertyNode.IsValid())
1192   Вызывает OnPropertySelectionChanged.ExecuteIfBound( InPropertyNode->GetProperty() )
```

<a id="sym-1081977"></a>

## SPropertyTreeViewImpl::ToggleFavorite

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1201 · function

```
void SPropertyTreeViewImpl::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor)
```

AST · строки 1201–1226

```
1203 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
1204 Объявляет — FString NodeName;
1205 Вызывает PropertyNode->GetQualifiedName(NodeName, false)
1207 Если ( PropertyNode->HasNodeFlags( EPropertyNodeFlags::IsFavorite ) )
1210   Вызывает FavoritesList.Remove( NodeName )
1212 Иначе
1215   Вызывает FavoritesList.Add( NodeName )
1219 Вызывает SaveFavorites()
1222 Вызывает MarkFavorites()
1225 Вызывает FavoritesTree->RequestTreeRefresh()
```

<a id="sym-1081978"></a>

## SPropertyTreeViewImpl::LoadFavorites

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1231 · function

```
void SPropertyTreeViewImpl::LoadFavorites()
```

AST · строки 1231–1257

```
1233 Вызывает FavoritesList.Empty()
1235 Если ( RootPropertyNode.IsValid() )
1237   Объявляет — UClass* BestClass = RootPropertyNode->GetObjectBaseClass();
1238   Если ( BestClass != NULL )
1240     Объявляет — FString ContextName = BestClass->GetName() + TEXT("Favorites");
1242     Объявляет — TArray<FString> OutFavoritesList;
1243     Вызывает GConfig->GetSingleLineArray(TEXT("PropertyWindow"), *ContextName, OutFavoritesList, GEditorPerProjectIni)
1245     Цикл — for(int32 i=0; i<OutFavoritesList.Num(); i++)
1248       Если ( !OutFavoritesList[i].IsNumeric() )
1250         Вызывает FavoritesList.Add( OutFavoritesList[i] )
1255   Вызывает MarkFavorites()
```

<a id="sym-1081979"></a>

## SPropertyTreeViewImpl::SaveFavorites

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1262 · function

```
void SPropertyTreeViewImpl::SaveFavorites()
```

AST · строки 1262–1280

```
1264 Если ( RootPropertyNode.IsValid() )
1266   Объявляет — UClass* BestClass = RootPropertyNode->GetObjectBaseClass();
1267   Если (BestClass)
1269     Объявляет — FString ContextName = BestClass->GetName() + TEXT("Favorites");
1270     Объявляет — TArray<FString> FavoritesArray;
1272     Цикл — for( TSet<FString>::TConstIterator It(FavoritesList); It; ++It )
1274       Вызывает FavoritesArray.Add( *It )
1277     Вызывает GConfig->SetSingleLineArray(TEXT("PropertyWindow"), *ContextName, FavoritesArray, GEditorPerProjectIni)
```

<a id="sym-1081980"></a>

## UE::PropertyEditor::Private::CreateColorPickerWindow_SetColor

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1285 · function

```
void UE::PropertyEditor::Private::CreateColorPickerWindow_SetColor(FLinearColor NewColor,TWeakPtr<IPropertyHandle> WeakPropertyHandle)
```

AST · строки 1285–1305

```
1287 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
1289   Объявляет — FProperty* NodeProperty = PropertyHandle->GetProperty();
1290   Вызывает check(NodeProperty)
1292   Объявляет — const UScriptStruct* Struct = CastField<FStructProperty>(NodeProperty)->Struct;
1293   Если (Struct->GetFName() == NAME_Color)
1295     Объявляет — const bool bSRGB = true;
1296     Объявляет — FColor NewFColor = NewColor.ToFColor(bSRGB);
1297     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(NewFColor.ToString(), EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
1299   Иначе
1301     Вызывает check(Struct->GetFName() == NAME_LinearColor)
1302     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(NewColor.ToString(), EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-1081981"></a>

## SPropertyTreeViewImpl::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1308 · function

```
void SPropertyTreeViewImpl::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

AST · строки 1308–1348

```
1310 Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
1311 Вызывает check(Property)
1313 Объявляет — FReadAddressList ReadAddresses;
1314 Вызывает PropertyEditor->GetPropertyNode()->GetReadAddress(false, ReadAddresses, false)
1317 Объявляет — TOptional<FLinearColor> DefaultColor;
1318 Объявляет — bool bClampValue = false;
1319 Если (ReadAddresses.Num())
1321   Объявляет — const uint8* Addr = ReadAddresses.GetAddress(0);
1322   Если (Addr)
1324     Если (CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_Color)
1326       Записывает в DefaultColor значение *reinterpret_cast<const FColor*>(Addr)
1327       Записывает в bClampValue значение true
1329     Иначе
1331       Вызывает check(CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor)
1332       Записывает в DefaultColor значение *reinterpret_cast<const FLinearColor*>(Addr)
1337 Если (DefaultColor.IsSet())
1339   Объявляет — TWeakPtr<IPropertyHandle> WeakPropertyHandle = PropertyEditor->GetPropertyHandle();
1340   Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(DefaultColor.GetValue(), FOnLinearColorValueChanged::CreateStatic(&UE::PropertyEditor::Private::CreateColorPickerWindow_SetColor, WeakPropertyHandle));
1341   Записывает в PickerArgs.ParentWidget значение AsShared()
1342   Записывает в PickerArgs.bUseAlpha значение bUseAlpha
1343   Записывает в PickerArgs.bClampValue значение bClampValue
1344   Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
1346   Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1081982"></a>

## SPropertyTreeViewImpl::SetOnObjectArrayChanged

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1350 · function

```
void SPropertyTreeViewImpl::SetOnObjectArrayChanged(FOnObjectArrayChanged OnObjectArrayChangedDelegate)
```

Выполняет присваивание OnObjectArrayChanged из OnObjectArrayChangedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1350–1353

```
1352 Записывает в OnObjectArrayChanged значение OnObjectArrayChangedDelegate
```

<a id="sym-1081983"></a>

## SPropertyTreeViewImpl::SetIsPropertyVisible

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1355 · function

```
void SPropertyTreeViewImpl::SetIsPropertyVisible(FIsPropertyVisible IsPropertyVisibleDelegate)
```

AST · строки 1355–1370

```
1357 Записывает в IsPropertyVisible значение IsPropertyVisibleDelegate
1359 Если ( RootPropertyNode.IsValid() )
1361   Объявляет — TArray<UObject*> Objects;
1362   Цикл — for( int32 ObjIndex = 0; ObjIndex < RootPropertyNode->GetNumObjects(); ++ObjIndex )
1364     Вызывает Objects.Add( RootPropertyNode->GetUObject( ObjIndex ) )
1368   Вызывает SetObjectArray( Objects )
```

<a id="sym-1081984"></a>

## SPropertyTreeViewImpl::RequestItemExpanded

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1372 · function

```
void SPropertyTreeViewImpl::RequestItemExpanded(TSharedPtr<FPropertyNode> PropertyNode,bool bExpand,bool bRecursiveExpansion)
```

AST · строки 1372–1394

```
1375 Если ( PropertyTree->IsItemExpanded(PropertyNode) != bExpand )
1377   Вызывает PropertyNode->SetNodeFlags( EPropertyNodeFlags::AutoExpanded, true )
1378   Вызывает FilteredNodesRequestingExpansionState.Add( PropertyNode, bExpand )
1381 Если (bRecursiveExpansion)
1383   Вызывает check(PropertyNode.IsValid())
1384   Объявляет — int32 NumChildren = PropertyNode->GetNumChildNodes();
1385   Цикл — for (int32 Index = 0; Index < NumChildren; ++Index)
1387     Объявляет — TSharedPtr<FPropertyNode> ChildNode = PropertyNode->GetChildNode(Index);
1388     Если (ChildNode.IsValid())
1390       Вызывает RequestItemExpanded(ChildNode, bExpand, bRecursiveExpansion)
```

<a id="sym-1081985"></a>

## SPropertyTreeViewImpl::IsPropertySelected

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1396 · function

```
bool SPropertyTreeViewImpl::IsPropertySelected(const FString & InName,const int32 InArrayIndex)
```

Возвращает результат IsPropertyOrChildrenSelected с аргументами InName, InArrayIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает IsPropertyOrChildrenSelected(InName, InArrayIndex, false)
```

<a id="sym-1081986"></a>

## SPropertyTreeViewImpl::IsPropertyOrChildrenSelected

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.cpp, строка 1401 · function

```
bool SPropertyTreeViewImpl::IsPropertyOrChildrenSelected(const FString & InName,const int32 InArrayIndex,const bool CheckChildren)
```

AST · строки 1401–1457

```
1404 Если (PropertyTree->GetSelectedItems().Num() == 0)
1406   Возвращает false
1409 Объявляет — TSharedPtr<FPropertyNode> PropNode = PropertyTree->GetSelectedItems()[0];
1411 Тело цикла — do
1413   Объявляет — bool bMatch = true;
1415   Объявляет — FProperty *Prop = PropNode->GetProperty();
1416   Объявляет — int32 Index = PropNode->GetArrayIndex();
1417   Если ( Prop )
1419     Объявляет — FString Name = Prop->GetName();
1420     Если ( Index >= 0 )
1422       Объявляет — FPropertyNode* ParentPropNode = PropNode->GetParentNode();
1423       Если ( ParentPropNode )
1425         Объявляет — FProperty* ParentProp = ParentPropNode->GetProperty();
1426         Если ( ParentProp )
1428           Записывает в Name значение ParentProp->GetName()
1432     Если ( Name != InName )
1434       Записывает в bMatch значение false
1437   Иначе
1439     Записывает в bMatch значение false
1442   Если ( Index != InArrayIndex )
1444     Записывает в bMatch значение false
1447   Если ( bMatch == true )
1449     Возвращает true
1452   Записывает в PropNode значение PropNode->GetParentNodeSharedPtr()
1411 Условие продолжения — ( CheckChildren && ( PropNode.IsValid() ) )
1456 Возвращает false
```

<a id="sym-1081987"></a>

## SPropertyTreeViewImpl::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 27 · function

```
SPropertyTreeViewImpl::SLATE_BEGIN_ARGS(SPropertyTreeViewImpl)
```

AST · строки 27–39

```
28 Инициализирует — : _IsLockable(true) , _HiddenPropertyVis( false ) , _AllowFavorites(true) , _AllowSearch( true ) , _ShowTopLevelNodes( true ) , _NotifyHook( NULL ) , _NameColumnWidth( 0.20f ) , _OnPropertySelectionChanged() , _OnPropertyMiddleClicked() , _ConstructExternalColumnHeaders() , _ConstructExternalColumnCell()
39 Пустое тело функции.
```

<a id="sym-1081988"></a>

## SPropertyTreeViewImpl::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 41 · prototype

```
SPropertyTreeViewImpl::SLATE_ARGUMENT(bool,IsLockable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1081989"></a>

## SPropertyTreeViewImpl::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 43 · prototype

```
SPropertyTreeViewImpl::SLATE_ARGUMENT(bool,AllowFavorites)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1081990"></a>

## SPropertyTreeViewImpl::Construct

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 59 · prototype

```
void SPropertyTreeViewImpl::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081938)

Комментарий исходника

```
Constructs the property view widgets
```

<a id="sym-1081991"></a>

## SPropertyTreeViewImpl::RequestRefresh

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 62 · prototype

```
void SPropertyTreeViewImpl::RequestRefresh()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081963)

Комментарий исходника

```
Tells the property treeview to refresh its elements during the next tick
```

<a id="sym-1081992"></a>

## SPropertyTreeViewImpl::SetObjectArray

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 69 · prototype

```
void SPropertyTreeViewImpl::SetObjectArray(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081964)

Комментарий исходника

```
Sets the objects that this property view will observe

@param InObjects	The list of objects to observe
```

<a id="sym-1081993"></a>

## SPropertyTreeViewImpl::GetRootPath

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 71 · prototype

```
TSharedRef<FPropertyPath> SPropertyTreeViewImpl::GetRootPath() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081965)

<a id="sym-1081994"></a>

## SPropertyTreeViewImpl::SetRootPath

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 73 · prototype

```
void SPropertyTreeViewImpl::SetRootPath(const TSharedPtr<FPropertyPath> & Path)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081966)

<a id="sym-1081995"></a>

## SPropertyTreeViewImpl::ReplaceObjects

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 80 · prototype

```
void SPropertyTreeViewImpl::ReplaceObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081967)

Комментарий исходника

```
Replaces objects being observed by the view with new objects

@param OldToNewObjectMap	Mapping from objects to replace to their replacement
```

<a id="sym-1081996"></a>

## SPropertyTreeViewImpl::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 87 · prototype

```
void SPropertyTreeViewImpl::RemoveDeletedObjects(const TArray<UObject * > & DeletedObjects)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081968)

Комментарий исходника

```
Removes objects from the view because they are about to be deleted

@param DeletedObjects	The objects to delete
```

<a id="sym-1081997"></a>

## SPropertyTreeViewImpl::RemoveInvalidActors

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 94 · prototype

```
void SPropertyTreeViewImpl::RemoveInvalidActors(const TSet<AActor * > & ValidActors)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081969)

Комментарий исходника

```
Removes actors from the property nodes object array which are no longer available

@param ValidActors	The list of actors which are still valid
```

<a id="sym-1081998"></a>

## SPropertyTreeViewImpl::ToggleFavorite

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 101 · prototype

```
void SPropertyTreeViewImpl::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081977)

Комментарий исходника

```
Marks or unmarks a property node as a favorite.  

@param InPropertyNode	The node to toggle favorite on
```

<a id="sym-1081999"></a>

## SPropertyTreeViewImpl::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 106 · function

```
bool SPropertyTreeViewImpl::AreFavoritesEnabled() const
```

AST · строки 106–106

```
106 Возвращает bFavoritesEnabled
```

<a id="sym-1082000"></a>

## SPropertyTreeViewImpl::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 114 · prototype

```
void SPropertyTreeViewImpl::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081981)

Комментарий исходника

```
Creates the color picker window for this property view.

@param Node				The slate property node to edit.
@param bUseAlpha			Whether or not alpha is supported
```

