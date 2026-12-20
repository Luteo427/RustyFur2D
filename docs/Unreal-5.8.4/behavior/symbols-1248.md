# Записи 1247001–1248000

[По модулям](README.md) · [Предыдущий том](symbols-1247.md) · [Следующий том](symbols-1249.md)

<a id="sym-1247001"></a>

## FRemoteObjectReference::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1996 · function

```
bool FRemoteObjectReference::Serialize(FArchive & Ar)
```

AST · строки 1996–2010

```
1998 Объявляет — using namespace UE::RemoteObject::Transfer;
1999 Объявляет — using namespace UE::RemoteObject::Private;
2001 Операция — Ar << ObjectId
2002 Операция — Ar << ServerId
2004 Если (Ar.IsLoading() && IsRemoteObjectSystemCompiledInAndInitialized())
2006   Вызывает RegisterRemoteObjectId(ObjectId, ServerId)
2009 Возвращает true
```

<a id="sym-1247002"></a>

## UObject::PostMigrate

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 2013 · function

```
void UObject::PostMigrate(const FUObjectMigrationContext & MigrationContext)
```

AST · строки 2013–2021

```
2015 Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "PostMigrate %ls %ls", MigrationContext.MigrationSide == EObjectMigrationSide::Receive ? TEXT("Receiving") : TEXT("Sending"), *FRemoteObjectId(this).ToString(ERemoteIdToStringVerbosity::PathName))
2019 Вызывает checkf(UE::RemoteObject::Transfer::GTransactionalMigration == 0 || MigrationContext.MigrationSide != EObjectMigrationSide::Receive || AutoRTFM::IsClosed(), TEXT("PostMigrate when receiving %s can only be called inside of a transaction"), *FRemoteObjectId(this).ToString(ERemoteIdToStringVerbosity::PathName))
```

<a id="sym-1247003"></a>

## GenerateMarksForObject

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 26 · function

```
EObjectMark GenerateMarksForObject(const UObject * InObject,FSaveContext & SaveContext)
```

AST с фрагментами · строки 26–90

```
28 Объявляет — using namespace UE::SavePackageUtilities;
30 Объявляет — EObjectMark Marks = OBJECTMARK_NOMARKS;
33 Если (InObject->HasAnyFlags(RF_ClassDefaultObject))
35   Возвращает Marks
38 Если (!InObject->NeedsLoadForClient())
40   Записывает в Marks значение (EObjectMark)(Marks | OBJECTMARK_NotForClient)
43 Если (!InObject->NeedsLoadForServer())
45   Записывает в Marks значение (EObjectMark)(Marks | OBJECTMARK_NotForServer)
47 Ветка препроцессора — #if WITH_ENGINE
48   Объявляет — const ITargetPlatform* TargetPlatform = SaveContext.GetTargetPlatform();
49   Объявляет — bool bCheckTargetPlatform = false;
50   Если (TargetPlatform != nullptr)
53     Объявляет — const bool bIsEditorOnlyObject = (Marks & OBJECTMARK_NotForServer) && (Marks & OBJECTMARK_NotForClient);
54     Объявляет — const bool bTargetAllowsEditorObjects = TargetPlatform->AllowsEditorObjects();
57     Записывает в bCheckTargetPlatform значение !bIsEditorOnlyObject || bTargetAllowsEditorObjects
59   Если (bCheckTargetPlatform && TargetPlatform && (!InObject->NeedsLoadForTargetPlatform(TargetPlatform) || !TargetPlatform->AllowObject(InObject)))
62     Записывает в Marks значение (EObjectMark)(Marks | OBJECTMARK_NotForTargetPlatform)
66 Объявляет — EEditorOnlyObjectFlags EditorOnlyObjectFlags = SaveContext.GetEditorOnlyObjectFlags();
67 Объявляет — bool bApplyHasNonEditorOnlyReferences = EnumHasAnyFlags(EditorOnlyObjectFlags, EEditorOnlyObjectFlags::ApplyHasNonEditorOnlyReferences);
69 Ветка препроцессора — #if WITH_EDITORONLY_DATA
70   Объявляет — bool bIsEditorOnlyObject = UE::SavePackageUtilities::IsEditorOnlyObjectInternal(InObject, EditorOnlyObjectFlags, SaveContext.GetFunctorReadCachedEditorOnlyObject(), SaveContext.GetFunctorWriteCachedEditorOnlyObject());
74   Объявляет — bool bStrippableEditorOnlyObject = bIsEditorOnlyObject && UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports();
76   Если (bStrippableEditorOnlyObject)
78     Записывает в Marks значение (EObjectMark)(Marks | OBJECTMARK_EditorOnly)
80   Фрагмент с неоднозначным синтаксисом — else
83 Если ((Marks & OBJECTMARK_NotForClient) && (Marks & OBJECTMARK_NotForServer) && (!bApplyHasNonEditorOnlyReferences || !InObject->HasNonEditorOnlyReferences()))
86   Записывает в Marks значение (EObjectMark)(Marks | OBJECTMARK_EditorOnly)
89 Возвращает Marks
```

<a id="sym-1247004"></a>

## ConditionallyExcludeObjectForRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 92 · function

```
bool ConditionallyExcludeObjectForRealm(FSaveContext & SaveContext,TObjectPtr<UObject> ObjPtr,UE::SavePackageUtilities::FObjectStatus & ObjectStatus,ESaveRealm HarvestingContext)
```

AST · строки 92–185

```
95 Объявляет — using namespace UE::SavePackageUtilities;
97 Если (!ObjPtr || ObjPtr.GetPackage().GetFName() == GLongCoreUObjectPackageName)
100   Возвращает false
102 Объявляет — FHarvestedRealm& RealmBeingChecked = SaveContext.GetHarvestedRealm(HarvestingContext);
103 Если (RealmBeingChecked.IsExcluded(ObjPtr))
105   Возвращает true
107 Если (RealmBeingChecked.IsIncluded(ObjPtr))
109   Возвращает false
111 Если (RealmBeingChecked.IsNotExcluded(ObjPtr))
113   Возвращает false
116 Объявляет — const EObjectMark ExcludedObjectMarks = SaveContext.GetExcludedObjectMarks(HarvestingContext);
117 Объявляет — const ITargetPlatform* TargetPlatform = SaveContext.GetTargetPlatform();
119 Объявляет — UObject* Obj = SaveContext.ResolveForSave(ObjPtr, ObjectStatus);
121 Объявляет — EObjectMark ObjectMarks = GenerateMarksForObject(Obj, SaveContext);
122 Если (!!(ObjectMarks & ExcludedObjectMarks))
124   Вызывает RealmBeingChecked.AddExcluded(Obj)
125   Возвращает true
129 Объявляет — bool bApplyHasNonEditorOnlyReferences = EnumHasAnyFlags(SaveContext.GetEditorOnlyObjectFlags(), EEditorOnlyObjectFlags::ApplyHasNonEditorOnlyReferences);
131 Объявляет — bool bIgnoreEditorOnlyClass = bApplyHasNonEditorOnlyReferences && Obj->HasNonEditorOnlyReferences();
132 Если (!bIgnoreEditorOnlyClass)
134   Объявляет — TObjectPtr<UObject> Class = Obj->GetClass();
135   Объявляет — FObjectStatus& ClassStatus = SaveContext.GetCachedObjectStatus(Class);
136   Если (ConditionallyExcludeObjectForRealm(SaveContext, Class, ClassStatus, HarvestingContext))
138     Вызывает RealmBeingChecked.AddExcluded(Obj)
139     Возвращает true
144 Объявляет — TObjectPtr<UObject> Outer = Obj->GetOuter();
145 Объявляет — FObjectStatus& OuterStatus = SaveContext.GetCachedObjectStatus(Outer);
146 Если (ConditionallyExcludeObjectForRealm(SaveContext, Outer, OuterStatus, HarvestingContext))
148   Вызывает RealmBeingChecked.AddExcluded(Obj)
149   Возвращает true
152 Если (!bIgnoreEditorOnlyClass)
155   Объявляет — UStruct* ThisStruct = Cast<UStruct>(Obj);
156   Если (ThisStruct)
158     Объявляет — UObject* SuperStruct = ThisStruct->GetSuperStruct();
159     Если (SuperStruct)
161       Объявляет — FObjectStatus& SuperStructStatus = SaveContext.GetCachedObjectStatus(SuperStruct);
162       Если (ConditionallyExcludeObjectForRealm(SaveContext, SuperStruct, SuperStructStatus, HarvestingContext))
164         Вызывает RealmBeingChecked.AddExcluded(Obj)
165         Возвращает true
171   Объявляет — UObject* Archetype = Obj->GetArchetype();
172   Если (Archetype)
174     Объявляет — FObjectStatus& ArchetypeStatus = SaveContext.GetCachedObjectStatus(Archetype);
175     Если (ConditionallyExcludeObjectForRealm(SaveContext, Archetype, ArchetypeStatus, HarvestingContext))
177       Вызывает RealmBeingChecked.AddExcluded(Obj)
178       Возвращает true
183 Вызывает RealmBeingChecked.AddNotExcluded(Obj)
184 Возвращает false
```

<a id="sym-1247005"></a>

## DoesObjectNeedLoadForEditorGame

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 187 · function

```
bool DoesObjectNeedLoadForEditorGame(UObject * InObject)
```

AST · строки 187–204

```
189 Вызывает check(InObject)
190 Объявляет — bool bNeedsLoadForEditorGame = false;
192 Объявляет — UObject* Outer = InObject;
193 Цикл с условием — while (Outer && !bNeedsLoadForEditorGame)
195   Записывает в bNeedsLoadForEditorGame значение Outer->NeedsLoadForEditorGame()
196   Записывает в Outer значение Outer->GetOuter()
199 Если (InObject->HasAnyFlags(RF_ClassDefaultObject))
201   Записывает в bNeedsLoadForEditorGame значение bNeedsLoadForEditorGame || InObject->GetClass()->NeedsLoadForEditorGame()
203 Возвращает bNeedsLoadForEditorGame
```

<a id="sym-1247006"></a>

## UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::FArchiveSavePackageCollector

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 209 · function

```
UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::FArchiveSavePackageCollector(FArchiveSavePackageData & InSavePackageData,bool bFilterEditorOnly,bool bSaveUnversioned,bool bCooking)
```

AST · строки 209–214

```
211 Инициализирует — : FArchiveUObject()
213 Вызывает SetArchiveFlags(InSavePackageData, bFilterEditorOnly, bSaveUnversioned, bCooking)
```

<a id="sym-1247007"></a>

## UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::SetArchiveFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 216 · function

```
void UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::SetArchiveFlags(FArchiveSavePackageData & InSavePackageData,bool bFilterEditorOnly,bool bSaveUnversioned,bool bCooking)
```

AST · строки 216–229

```
219 Вызывает this->SetIsSaving(true)
220 Вызывает this->SetIsPersistent(true)
221 Записывает в ArIsObjectReferenceCollector значение true
222 Записывает в ArShouldSkipBulkData значение true
223 Записывает в ArIgnoreClassGeneratedByRef значение bCooking
225 Вызывает this->SetPortFlags(GetSavePackagePortFlags())
226 Вызывает this->SetFilterEditorOnly(bFilterEditorOnly)
227 Вызывает this->SetSavePackageData(&InSavePackageData)
228 Вызывает this->SetUseUnversionedPropertySerialization(bSaveUnversioned)
```

<a id="sym-1247008"></a>

## UE::SavePackageUtilities::Private::GetSavePackagePortFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 231 · function

```
uint32 UE::SavePackageUtilities::Private::GetSavePackagePortFlags()
```

AST · строки 231–234

```
233 Возвращает PPF_DeepCompareInstances | PPF_DeepCompareDSOsOnly
```

<a id="sym-1247009"></a>

## FPackageHarvester::FExportScope::FExportScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 238 · function

```
FPackageHarvester::FExportScope::FExportScope(FPackageHarvester & InHarvester,const FExportWithContext & InToProcess)
```

Границы Ctags · строки 238–269

```
244 Вызывает check(!Harvester.HasAnyExportHarvestingRealms())
245 Записывает в Harvester.CurrentExportDependencies значение { InToProcess.Export, InToProcess.CellExport }
246 Записывает в Harvester.CurrentExportHarvestingRealms значение InToProcess.HarvestedFromRealms
248 Если (Harvester.CurrentExportHarvestingRealms.Contains(ESaveRealm::Optional))
251   Вызывает check(Harvester.CurrentExportHarvestingRealms.Num() == 1)
254   Если (Harvester.SaveContext.IsSaveAutoOptional())
256     Вызывает Harvester.SetFilterEditorOnly(false)
261   Вызывает Harvester.SetSavingOptionalObject(true)
267   Вызывает checkf(Harvester.CurrentExportHarvestingRealms.Num() == 1, TEXT("Expecting only 1 realm when it's optional - if this trips, we will have to manage marking 'AllowedInOptional' object/fname properties to not bloat things"))
```

<a id="sym-1247010"></a>

## FPackageHarvester::FExportScope::~FExportScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 271 · function

```
FPackageHarvester::FExportScope::~FExportScope()
```

Границы Ctags · строки 271–277

```
273 Вызывает Harvester.AppendCurrentExportDependencies()
274 Записывает в Harvester.CurrentExportHarvestingRealms значение PreviousExportHarvestingRealms
275 Вызывает Harvester.SetFilterEditorOnly(bPreviousFilterEditorOnly)
276 Вызывает Harvester.SetSavingOptionalObject(bPreviousSavingOptionalObject)
```

<a id="sym-1247011"></a>

## FPackageHarvester::FIgnoreDependenciesScope::FIgnoreDependenciesScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 279 · function

```
FPackageHarvester::FIgnoreDependenciesScope::FIgnoreDependenciesScope(FPackageHarvester & InHarvester)
```

Выполняет присваивание Harvester.CurrentExportDependencies.bIgnoreDependencies из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 279–284

```
283 Записывает в Harvester.CurrentExportDependencies.bIgnoreDependencies значение true
```

<a id="sym-1247012"></a>

## FPackageHarvester::FIgnoreDependenciesScope::~FIgnoreDependenciesScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 286 · function

```
FPackageHarvester::FIgnoreDependenciesScope::~FIgnoreDependenciesScope()
```

Выполняет присваивание Harvester.CurrentExportDependencies.bIgnoreDependencies из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 286–289

```
288 Записывает в Harvester.CurrentExportDependencies.bIgnoreDependencies значение bPreviousValue
```

<a id="sym-1247013"></a>

## FPackageHarvester::FHarvestScope::FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 291 · function

```
FPackageHarvester::FHarvestScope::FHarvestScope(FPackageHarvester & InHarvester)
```

Границы Ctags · строки 291–296

```
295 Пустое тело функции.
```

<a id="sym-1247014"></a>

## FPackageHarvester::FHarvestScope::FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 298 · function

```
FPackageHarvester::FHarvestScope::FHarvestScope(FHarvestScope && Other)
```

Выполняет присваивание Other.bActive из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 298–304

```
303 Записывает в Other.bActive значение false
```

<a id="sym-1247015"></a>

## FPackageHarvester::FHarvestScope::~FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 306 · function

```
FPackageHarvester::FHarvestScope::~FHarvestScope()
```

Границы Ctags · строки 306–312

```
308 Если (bActive)
310   Записывает в Harvester.CurrentExportHarvestingRealms значение PreviousExportHarvestingRealms
```

<a id="sym-1247016"></a>

## FPackageHarvester::FHarvestScope::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 314 · function

```
bool FPackageHarvester::FHarvestScope::IsEmpty() const
```

Возвращает результат Harvester.CurrentExportHarvestingRealms.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–317

```
316 Возвращает Harvester.CurrentExportHarvestingRealms.IsEmpty()
```

<a id="sym-1247017"></a>

## FPackageHarvester::EnterRootReferencesScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 319 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterRootReferencesScope()
```

AST · строки 319–330

```
321 Вызывает check(!HasAnyExportHarvestingRealms())
322 Объявляет — FHarvestScope Scope(*this);
324 Вызывает CurrentExportHarvestingRealms.Add(ESaveRealm::Game)
325 Если (!SaveContext.IsCooking())
327   Вызывает CurrentExportHarvestingRealms.Add(ESaveRealm::Editor)
329 Возвращает Scope
```

<a id="sym-1247018"></a>

## FPackageHarvester::EnterRealmsArrayScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 332 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterRealmsArrayScope(FExportingRealmsArray & Array)
```

AST · строки 332–337

```
334 Объявляет — FHarvestScope Scope(*this);
335 Записывает в CurrentExportHarvestingRealms значение Array
336 Возвращает Scope
```

<a id="sym-1247019"></a>

## FPackageHarvester::EnterConditionalEditorOnlyScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 339 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterConditionalEditorOnlyScope(bool bIsEditorOnly)
```

AST · строки 339–356

```
341 Объявляет — FHarvestScope Scope(*this);
342 Если (bIsEditorOnly)
350   Если (!SaveContext.GetTargetPlatform() || !SaveContext.GetTargetPlatform()->AllowsEditorObjects())
352     Вызывает CurrentExportHarvestingRealms.RemoveSwap(ESaveRealm::Game, EAllowShrinking::No)
355 Возвращает Scope
```

<a id="sym-1247020"></a>

## FPackageHarvester::EnterConditionalOptionalObjectScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 358 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterConditionalOptionalObjectScope(TObjectPtr<UObject> Object)
```

AST · строки 358–396

```
360 Объявляет — FHarvestScope Scope(*this);
361 Если (!HasAnyExportHarvestingRealms())
363   Возвращает Scope
365 Объявляет — bool bIsOptionalObject = ShouldObjectBeHarvestedInOptionalRealm(Object, SaveContext);
366 Если (!bIsOptionalObject)
368   Возвращает Scope
374 Объявляет — UObject* Ref = CurrentExportDependencies.CurrentExport;
375 Если (Ref)
379   Объявляет — bool bEditorOnly = Ref->IsEditorOnly() || (!Ref->NeedsLoadForClient() && !Ref->NeedsLoadForServer());
380   Если (!bEditorOnly)
382     Вызывает ForEachExportHarvestingRealm([this, Ref, Object](ESaveRealm HarvestingRealm) { if (HarvestingRealm != ESaveRealm::Optional) { SaveContext.RecordIllegalReference(Ref, Object, EIllegalRefReason::ReferenceToOptional); } })
393 Вызывает CurrentExportHarvestingRealms.Reset()
394 Вызывает CurrentExportHarvestingRealms.Add(ESaveRealm::Optional)
395 Возвращает Scope
```

<a id="sym-1247021"></a>

## FPackageHarvester::EnterConditionalOptionalObjectScope::__anon911cb3dc0102

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 383 · function

```
FPackageHarvester::EnterConditionalOptionalObjectScope::__anon911cb3dc0102(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 383–388

```
382 Захват лямбды — [this, Ref, Object]
384 Если (HarvestingRealm != ESaveRealm::Optional)
386   Вызывает SaveContext.RecordIllegalReference(Ref, Object, EIllegalRefReason::ReferenceToOptional)
```

<a id="sym-1247022"></a>

## FPackageHarvester::EnterNewExportOnlyScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 398 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterNewExportOnlyScope(UObject * Export)
```

AST · строки 398–406

```
400 Объявляет — FHarvestScope Scope(*this);
401 Вызывает CurrentExportHarvestingRealms.RemoveAllSwap([this, Export](ESaveRealm HarvestingRealm) { return SaveContext.GetHarvestedRealm(HarvestingRealm).IsExport(Export); }, EAllowShrinking::No)
405 Возвращает Scope
```

<a id="sym-1247023"></a>

## FPackageHarvester::EnterNewExportOnlyScope::__anon911cb3dc0202

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 402 · function

```
FPackageHarvester::EnterNewExportOnlyScope::__anon911cb3dc0202(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this, Export]
403 Возвращает SaveContext.GetHarvestedRealm(HarvestingRealm).IsExport(Export)
```

<a id="sym-1247024"></a>

## FPackageHarvester::EnterNotExcludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 408 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterNotExcludedScope(TObjectPtr<UObject> Object,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 408–417

```
411 Объявляет — FHarvestScope Scope(*this);
412 Вызывает CurrentExportHarvestingRealms.RemoveAllSwap([this, Object, &ObjectStatus](ESaveRealm HarvestingRealm) { return ConditionallyExcludeObjectForRealm(SaveContext, Object, ObjectStatus, HarvestingRealm); }, EAllowShrinking::No)
416 Возвращает Scope
```

<a id="sym-1247025"></a>

## FPackageHarvester::EnterNotExcludedScope::__anon911cb3dc0302

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 413 · function

```
FPackageHarvester::EnterNotExcludedScope::__anon911cb3dc0302(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [this, Object, &ObjectStatus]
414 Возвращает ConditionallyExcludeObjectForRealm(SaveContext, Object, ObjectStatus, HarvestingRealm)
```

<a id="sym-1247026"></a>

## FPackageHarvester::EnterNotPreviouslyExcludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 419 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterNotPreviouslyExcludedScope(TObjectPtr<UObject> Object)
```

AST · строки 419–427

```
421 Объявляет — FHarvestScope Scope(*this);
422 Вызывает CurrentExportHarvestingRealms.RemoveAllSwap([this, Object](ESaveRealm HarvestingRealm) { return SaveContext.GetHarvestedRealm(HarvestingRealm).IsExcluded(Object); }, EAllowShrinking::No)
426 Возвращает Scope
```

<a id="sym-1247027"></a>

## FPackageHarvester::EnterNotPreviouslyExcludedScope::__anon911cb3dc0402

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 423 · function

```
FPackageHarvester::EnterNotPreviouslyExcludedScope::__anon911cb3dc0402(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [this, Object]
424 Возвращает SaveContext.GetHarvestedRealm(HarvestingRealm).IsExcluded(Object)
```

<a id="sym-1247028"></a>

## FPackageHarvester::EnterIncludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 429 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterIncludedScope(TObjectPtr<UObject> Object)
```

AST · строки 429–437

```
431 Объявляет — FHarvestScope Scope(*this);
432 Вызывает CurrentExportHarvestingRealms.RemoveAllSwap([this, Object](ESaveRealm HarvestingRealm) { return !SaveContext.GetHarvestedRealm(HarvestingRealm).IsIncluded(Object); }, EAllowShrinking::No)
436 Возвращает Scope
```

<a id="sym-1247029"></a>

## FPackageHarvester::EnterIncludedScope::__anon911cb3dc0502

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 433 · function

```
FPackageHarvester::EnterIncludedScope::__anon911cb3dc0502(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this, Object]
434 Возвращает !SaveContext.GetHarvestedRealm(HarvestingRealm).IsIncluded(Object)
```

<a id="sym-1247030"></a>

## FPackageHarvester::GetPreviouslyIncludedRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 439 · function

```
void FPackageHarvester::GetPreviouslyIncludedRealms(TObjectPtr<UObject> Object,FExportingRealmsArray & OutAlreadyIncluded,FExportingRealmsArray & OutNotAlreadyIncluded)
```

AST · строки 439–455

```
442 Вызывает OutAlreadyIncluded.Reset()
443 Вызывает OutNotAlreadyIncluded.Reset()
444 Перебор — for (ESaveRealm Realm : CurrentExportHarvestingRealms)
446   Если (SaveContext.GetHarvestedRealm(Realm).IsIncluded(Object))
448     Вызывает OutAlreadyIncluded.Add(Realm)
450   Иначе
452     Вызывает OutNotAlreadyIncluded.Add(Realm)
```

<a id="sym-1247031"></a>

## FPackageHarvester::EnterIncludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 457 · function

```
FPackageHarvester::FHarvestScope FPackageHarvester::EnterIncludedScope(Verse::VCell * Cell)
```

AST · строки 457–465

```
459 Объявляет — FHarvestScope Scope(*this);
460 Вызывает CurrentExportHarvestingRealms.RemoveAllSwap([this, Cell](ESaveRealm HarvestingRealm) { return !SaveContext.GetHarvestedRealm(HarvestingRealm).IsCellIncluded(Cell); }, EAllowShrinking::No)
464 Возвращает Scope
```

<a id="sym-1247032"></a>

## FPackageHarvester::EnterIncludedScope::__anon911cb3dc0602

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 461 · function

```
FPackageHarvester::EnterIncludedScope::__anon911cb3dc0602(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [this, Cell]
462 Возвращает !SaveContext.GetHarvestedRealm(HarvestingRealm).IsCellIncluded(Cell)
```

<a id="sym-1247033"></a>

## FPackageHarvester::GetPreviouslyIncludedRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 467 · function

```
void FPackageHarvester::GetPreviouslyIncludedRealms(Verse::VCell * Cell,FExportingRealmsArray & OutAlreadyIncluded,FExportingRealmsArray & OutNotAlreadyIncluded)
```

AST · строки 467–483

```
470 Вызывает OutAlreadyIncluded.Reset()
471 Вызывает OutNotAlreadyIncluded.Reset()
472 Перебор — for (ESaveRealm Realm : CurrentExportHarvestingRealms)
474   Если (SaveContext.GetHarvestedRealm(Realm).IsCellIncluded(Cell))
476     Вызывает OutAlreadyIncluded.Add(Realm)
478   Иначе
480     Вызывает OutNotAlreadyIncluded.Add(Realm)
```

<a id="sym-1247034"></a>

## FPackageHarvester::IsObjNative

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 485 · function

```
bool FPackageHarvester::IsObjNative(UObject * InObj)
```

AST · строки 485–495

```
487 Объявляет — bool bIsNative = InObj->IsNative();
488 Объявляет — UObject* Outer = InObj->GetOuter();
489 Цикл с условием — while (!bIsNative && Outer)
491   Обновляет bIsNative операцией |= с Cast<UClass>(Outer) != nullptr && Outer->IsNative()
492   Записывает в Outer значение Outer->GetOuter()
494 Возвращает bIsNative
```

<a id="sym-1247035"></a>

## FPackageHarvester::ShouldObjectBeHarvestedInOptionalRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 497 · function

```
bool FPackageHarvester::ShouldObjectBeHarvestedInOptionalRealm(TObjectPtr<UObject> InObj,FSaveContext & InContext)
```

AST · строки 497–504

```
499 Если (!InContext.IsCooking())
501   Возвращает false
503 Возвращает InObj.GetClass()->HasAnyClassFlags(CLASS_Optional)
```

<a id="sym-1247036"></a>

## FPackageHarvester::ForEachExportHarvestingRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 507 · function

```
void FPackageHarvester::ForEachExportHarvestingRealm(CallbackType && Callback)
```

AST · строки 507–513

```
509 Перебор — for (ESaveRealm HarvestingRealm : CurrentExportHarvestingRealms)
511   Вызывает Callback(HarvestingRealm)
```

<a id="sym-1247037"></a>

## FPackageHarvester::HasAnyExportHarvestingRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 515 · function

```
bool FPackageHarvester::HasAnyExportHarvestingRealms()
```

AST · строки 515–518

```
517 Возвращает !CurrentExportHarvestingRealms.IsEmpty()
```

<a id="sym-1247038"></a>

## FPackageHarvester::FPackageHarvester

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 520 · function

```
FPackageHarvester::FPackageHarvester(FSaveContext & InContext)
```

AST · строки 520–530

```
521 Инициализирует — : UE::SavePackageUtilities::Private::FArchiveSavePackageCollector(InContext.GetArchiveSavePackageData(), InContext.IsFilterEditorOnly(), InContext.IsSaveUnversionedProperties(), InContext.IsCooking()) , SaveContext(InContext)
525 Вызывает ResolveOverrides()
529 Вызывает SaveContext.ClearSaveableCache()
```

<a id="sym-1247039"></a>

## FPackageHarvester::PopExportToProcess

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 532 · function

```
FPackageHarvester::FExportWithContext FPackageHarvester::PopExportToProcess()
```

AST · строки 532–537

```
534 Объявляет — FExportWithContext ExportToProcess;
535 Вызывает ExportsToProcess.Dequeue(ExportToProcess)
536 Возвращает ExportToProcess
```

<a id="sym-1247040"></a>

## FPackageHarvester::ProcessExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 539 · function

```
void FPackageHarvester::ProcessExport(const FExportWithContext & InProcessContext)
```

AST · строки 539–691

```
541 Вызывает check(InProcessContext.Export && !InProcessContext.CellExport)
543 Объявляет — UObject* Export = InProcessContext.Export;
544 Объявляет — FExportScope HarvesterScope(*this, InProcessContext);
545 Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(Export, *this);
548 Объявляет — UClass* Class = Export->GetClass();
549 Операция — *this << Class
550 Вызывает ForEachExportHarvestingRealm([this, Class, Export](ESaveRealm HarvestingRealm) { if (HarvestingRealm == ESaveRealm::Game && !SaveContext.IsCooking()) { // During an EditorSave we mark objects as UsedInGame (!EditorOnly) by adding them to the Game realm. // But objects can be marked as UsedInGame even if their class is EditorOnly if they // return true from HasNonEditorOnlyReferences. So suppress this error that the class is // missing from the realm if the realm is Game and we are doing an editor save. return; } FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); if (!RealmData.IsIncluded(Class)) { SaveContext.RecordIllegalReference(Export, Class, EIllegalRefReason::UnsaveableClass, GetUnsaveableReason(Class, HarvestingRealm)); } })
569 Если (UObject* Outer = Export->GetOuter())
572   Объявляет — auto HarvestOuter = [this, &Outer](bool bShouldHarvestOuterAsDependencies) { if (bShouldHarvestOuterAsDependencies) { *this << Outer; } else { // Legacy behavior does not add an export outer as a preload dependency if that outer is also an export since those are handled already by the EDL FIgnoreDependenciesScope IgnoreDependencies(*this); *this << Outer; } };
586   Объявляет — bool bShouldHarvestOuterAsDependencies = !Outer->IsInPackage(SaveContext.GetPackage());
587   Если (!CurrentExportHarvestingRealms.Contains(ESaveRealm::Optional))
589     Вызывает HarvestOuter(bShouldHarvestOuterAsDependencies)
591   Иначе
594     Вызывает check(CurrentExportHarvestingRealms.Num() == 1)
595     Объявляет — bool bShouldHarvestOuterAsDependenciesInOptional = bShouldHarvestOuterAsDependencies || (Export->GetClass()->HasAnyClassFlags(CLASS_Optional) && !Outer->GetClass()->HasAnyClassFlags(CLASS_Optional));
597     Вызывает HarvestOuter(bShouldHarvestOuterAsDependenciesInOptional)
601   Вызывает ForEachExportHarvestingRealm([this, Outer, Export](ESaveRealm HarvestingRealm) { FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); if (!RealmData.IsIncluded(Outer)) { if (!Export->IsA<UPackage>() && Outer != SaveContext.GetPackage()) { SaveContext.RecordIllegalReference(Export, Outer, EIllegalRefReason::UnsaveableOuter, GetUnsaveableReason(Outer, HarvestingRealm)); } } })
616 Объявляет — UObject* Template = Export->GetArchetype();
617 Если (Template && (Template != Class->GetDefaultObject() || SaveContext.IsCooking()))
619   Операция — *this << Template
623 Если (UClass* ClassExport = Cast<UClass>(Export))
625   Ветка препроцессора — #if WITH_EDITORONLY_DATA
626     Вызывает SaveContext.GetCachedObjectStatus(ClassExport->ClassGeneratedBy)
631 Если (Export->HasAnyFlags(RF_ClassDefaultObject))
633   Вызывает Class->SerializeDefaultObject(Export, *this)
641 Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<128>(GetClassTraceScope(Export), TEXT("_SaveSerialize")))
642 Вызывает Export->Serialize(*this)
647 Объявляет — FObjectSaveContextData& ObjectSaveContext = SaveContext.GetObjectSaveContext();
648 Если (ObjectSaveContext.bRequestPostSaveSerialization)
650   Вызывает SaveContext.AddObjectToPostSaveSerialization(Export)
651   Записывает в ObjectSaveContext.bRequestPostSaveSerialization значение false
656 Если (SaveContext.IsCooking())
658   Объявляет — TArray<UObject*> Deps;
661   Объявляет — FIgnoreDependenciesScope IgnoreDependencies(*this);
663   Вызывает Export->GetPreloadDependencies(Deps)
664   Перебор — for (UObject* Dep : Deps)
667     Если (Dep && Dep->GetOutermost()->GetFName() != GLongCoreUObjectPackageName)
669       Операция — *this << Dep
674   Если (SaveContext.IsProcessingPrestreamingRequests())
676     Вызывает Deps.Reset()
677     Вызывает Export->GetPrestreamPackages(Deps)
678     Перебор — for (UObject* Dep : Deps)
680       Если (Dep)
682         Объявляет — UPackage* Pkg = Dep->GetOutermost();
683         Если (ensureAlways(!Pkg->HasAnyPackageFlags(PKG_CompiledIn)))
685           Вызывает SaveContext.AddPrestreamPackages(Pkg)
```

<a id="sym-1247041"></a>

## FPackageHarvester::ProcessExport::__anon911cb3dc0702

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 551 · function

```
FPackageHarvester::ProcessExport::__anon911cb3dc0702(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 551–566

```
550 Захват лямбды — [this, Class, Export]
552 Если (HarvestingRealm == ESaveRealm::Game && !SaveContext.IsCooking())
558   Завершает вызов без значения
560 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
561 Если (!RealmData.IsIncluded(Class))
563   Вызывает SaveContext.RecordIllegalReference(Export, Class, EIllegalRefReason::UnsaveableClass, GetUnsaveableReason(Class, HarvestingRealm))
```

<a id="sym-1247042"></a>

## FPackageHarvester::ProcessExport::__anon911cb3dc0802

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 573 · function

```
FPackageHarvester::ProcessExport::__anon911cb3dc0802(bool bShouldHarvestOuterAsDependencies)
```

Лямбда AST · строки 573–584

```
572 Захват лямбды — [this, &Outer]
574 Если (bShouldHarvestOuterAsDependencies)
576   Операция — *this << Outer
578 Иначе
581   Объявляет — FIgnoreDependenciesScope IgnoreDependencies(*this);
582   Операция — *this << Outer
```

<a id="sym-1247043"></a>

## FPackageHarvester::ProcessExport::__anon911cb3dc0902

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 602 · function

```
FPackageHarvester::ProcessExport::__anon911cb3dc0902(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 602–612

```
601 Захват лямбды — [this, Outer, Export]
603 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
604 Если (!RealmData.IsIncluded(Outer))
606   Если (!Export->IsA<UPackage>() && Outer != SaveContext.GetPackage())
608     Вызывает SaveContext.RecordIllegalReference(Export, Outer, EIllegalRefReason::UnsaveableOuter, GetUnsaveableReason(Outer, HarvestingRealm))
```

<a id="sym-1247044"></a>

## FPackageHarvester::TryHarvestExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 693 · function

```
void FPackageHarvester::TryHarvestExport(UObject * InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 693–723

```
695 Вызывает check(!HasAnyExportHarvestingRealms())
697 Объявляет — FHarvestScope ScopeSetHarvestingRealms(*this);
698 Объявляет — FExportingRealmsArray HarvestingRealms;
699 Если (ShouldObjectBeHarvestedInOptionalRealm(InObject, SaveContext))
702   Вызывает HarvestingRealms.Add(ESaveRealm::Optional)
704 Иначе
704   Если (SaveContext.CurrentHarvestingRealm == ESaveRealm::Optional)
708     Вызывает HarvestingRealms.Add(ESaveRealm::Optional)
710   Иначе
714     Вызывает HarvestingRealms.Add(ESaveRealm::Game)
715     Если (!SaveContext.IsCooking())
717       Вызывает HarvestingRealms.Add(ESaveRealm::Editor)
720 Записывает в CurrentExportHarvestingRealms значение HarvestingRealms
722 Вызывает TryHarvestExportInternal(InObject, ObjectStatus)
```

<a id="sym-1247045"></a>

## FPackageHarvester::TryHarvestExportInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 725 · function

```
void FPackageHarvester::TryHarvestExportInternal(UObject * InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 725–797

```
727 Объявляет — using namespace UE::SavePackageUtilities;
730 Вызывает check(InObject && ObjectStatus.IsInSavePackage(InObject, SaveContext.GetPackage()))
733 Объявляет — FHarvestScope OptionalObjectScope = EnterConditionalOptionalObjectScope(InObject);
735 Ветка препроцессора — #if WITH_EDITORONLY_DATA
737   Объявляет — bool bIsEditorOnlyObject = UE::SavePackageUtilities::IsEditorOnlyObjectInternal(InObject, SaveContext.GetEditorOnlyObjectFlags(), SaveContext.GetFunctorReadCachedEditorOnlyObject(), SaveContext.GetFunctorWriteCachedEditorOnlyObject());
741   Объявляет — bool bStrippableEditorOnlyObject = bIsEditorOnlyObject && !InObject->HasNonEditorOnlyReferences() && UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports();
744   Объявляет — FHarvestScope EditorOnlyScope = EnterConditionalEditorOnlyScope(bStrippableEditorOnlyObject);
748 Объявляет — FHarvestScope NewExportOnlyScope = EnterNewExportOnlyScope(InObject);
749 Если (NewExportOnlyScope.IsEmpty())
751   Завершает вызов без значения
755 Записывает в ObjectStatus.bAttemptedExport значение true
756 Если (SaveContext.IsUnsaveable(InObject, ObjectStatus))
758   Завершает вызов без значения
762 Объявляет — FHarvestScope NotExcludedScope = EnterNotExcludedScope(InObject, ObjectStatus);
763 Если (NotExcludedScope.IsEmpty())
765   Завершает вызов без значения
768 Вызывает HarvestExport(InObject, ObjectStatus)
773 Если (!FOverridableSerializationLogic::HasCapabilities(FOverridableSerializationLogic::ECapabilities::SubObjectsShadowSerialization) && FOverridableManager::Get().IsEnabled(InObject))
775   Цикл — for (TPropertyValueIterator<FObjectProperty> ObjPropIt(InObject->GetClass(), InObject); ObjPropIt; ++ObjPropIt)
777     Объявляет — const FObjectProperty* ObjProp = ObjPropIt.Key();
778     Если (ShouldSkipProperty(ObjProp))
780       Переходит к следующей итерации — continue;
783     Объявляет — UObject* ObjValue = ObjProp->GetObjectPropertyValue(ObjPropIt.Value());
784     Если (!ObjValue || !ObjValue->IsInOuter(InObject))
786       Переходит к следующей итерации — continue;
788     Объявляет — FObjectStatus& ObjValueStatus = SaveContext.GetCachedObjectStatus(ObjValue);
789     Если (!ObjValueStatus.IsInSavePackage(ObjValue, SaveContext.GetPackage()))
791       Переходит к следующей итерации — continue;
794     Вызывает TryHarvestExportInternal(ObjValue, ObjValueStatus)
```

<a id="sym-1247046"></a>

## FPackageHarvester::ProcessCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 800 · function

```
void FPackageHarvester::ProcessCellExport(const FExportWithContext & InProcessContext)
```

AST · строки 800–812

```
802 Вызывает check(!InProcessContext.Export && InProcessContext.CellExport)
804 Объявляет — Verse::VCell* Export = InProcessContext.CellExport;
805 Объявляет — FExportScope HarvesterScope(*this, InProcessContext);
807 Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
808 Объявляет — FStructuredArchiveFromArchive StructuredArchive(*this);
809 Объявляет — Verse::FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
810 Вызывает Export->GetCppClassInfo()->SerializeLayout(Context, Export, Visitor)
811 Вызывает Export->Serialize(Context, Visitor)
```

<a id="sym-1247047"></a>

## FPackageHarvester::TryHarvestCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 814 · function

```
void FPackageHarvester::TryHarvestCellExport(Verse::VCell * InCell)
```

AST · строки 814–825

```
816 Вызывает check(!HasAnyExportHarvestingRealms())
817 Вызывает check(SaveContext.IsCooking())
819 Объявляет — FHarvestScope ScopeSetHarvestingRealms(*this);
820 Объявляет — FExportingRealmsArray HarvestingRealms;
821 Вызывает HarvestingRealms.Add(ESaveRealm::Game)
822 Записывает в CurrentExportHarvestingRealms значение HarvestingRealms
824 Вызывает HarvestCellExport(InCell)
```

<a id="sym-1247048"></a>

## FPackageHarvester::TryHarvestImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 828 · function

```
void FPackageHarvester::TryHarvestImport(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST с фрагментами · строки 828–863

```
830 Вызывает UE_COOK_RESULTPROJECTION_SCOPED(UE::Cook::ResultProjection::PackageAndClass)
833 Вызывает check(InObject && !ObjectStatus.IsInSavePackage(InObject, SaveContext.GetPackage()))
834 Если (InObject == nullptr)
836   Завершает вызов без значения
840 Если (SaveContext.IsUnsaveable(InObject, ObjectStatus))
842   Завершает вызов без значения
846 Если (FCoreUObjectDelegates::ShouldCookPackageForPlatform.IsBound())
848   Если (!FCoreUObjectDelegates::ShouldCookPackageForPlatform.Execute(InObject.GetPackage(), CookingTarget()))
850     Завершает вызов без значения
855 Объявляет — FHarvestScope NotExcludedScope = EnterNotExcludedScope(InObject, ObjectStatus);
856 Если (NotExcludedScope.IsEmpty())
858   Завершает вызов без значения
861 Вызывает HarvestImport(InObject, ObjectStatus)
862 Вызывает ProcessImport(InObject, ObjectStatus)
```

<a id="sym-1247049"></a>

## FPackageHarvester::ProcessImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 865 · function

```
void FPackageHarvester::ProcessImport(TObjectPtr<UObject> InObjPtr,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST с фрагментами · строки 865–958

```
868 Операция — ++CurrentExportDependencies.ProcessImportDepth
869 Операция — ON_SCOPE_EXIT{ --CurrentExportDependencies.ProcessImportDepth; }
871 Объявляет — UObject* InObject = SaveContext.ResolveForSave(InObjPtr, ObjectStatus);
872 Объявляет — bool bIsNative = IsObjNative(InObject);
873 Объявляет — TObjectPtr<UObject> ObjOuter = InObject->GetOuter();
874 Объявляет — UClass* ObjClass = InObject->GetClass();
875 Объявляет — FName ObjName = InObject->GetFName();
876 Если (SaveContext.IsCooking())
879   Если (!bIsNative && !CurrentExportDependencies.bIgnoreDependencies)
881     Объявляет — UClass* ClassObj = Cast<UClass>(InObject);
882     Объявляет — UObject* CDO = ClassObj ? ClassObj->GetDefaultObject() : nullptr;
883     Если (CDO)
885       Объявляет — FIgnoreDependenciesScope IgnoreDependencies(*this);
888       Объявляет — TArray<UObject*> ObjectTemplates;
889       Вызывает ObjectTemplates.Add(CDO)
890       Вызывает UE::SavePackageUtilities::GetCDOSubobjects(CDO, ObjectTemplates)
891       Перебор — for (UObject* ObjTemplate : ObjectTemplates)
894         Если (ObjTemplate->HasAnyFlags(RF_Public))
896           Операция — *this << ObjTemplate
898         Иначе
902           Вызывает UE_LOGF(LogSavePackage, Warning, "Invalid subobject on a CDO; we will skip importing it. Found when saving package %ls which imported the CDO containing subobject %ls.", *SaveContext.GetPackage()->GetName(), *ObjTemplate->GetPathName())
912 Вызывает HarvestPackageHeaderName(ObjName)
915 Если (ObjOuter)
917   Операция — *this << ObjOuter
919 Объявляет — UPackage* Package = InObject->GetExternalPackage();
920 Если (Package && Package != InObject)
922   Операция — *this << Package
928   Если (SaveContext.IsIncluded(InObjPtr) && !SaveContext.IsIncluded(Package))
930     Вызывает SaveContext.RecordIllegalReference(CurrentExportDependencies.CurrentExport, InObjPtr, EIllegalRefReason::ExternalPackage, Package->GetName())
934 Иначе
934   Если (!IsFilterEditorOnly())
937     Вызывает HarvestPackageHeaderName(NAME_None)
942 Если (!ObjClass->IsNative())
944   Операция — *this << ObjClass
946 Иначе
948   Вызывает HarvestPackageHeaderName(ObjClass->GetFName())
949   Вызывает HarvestPackageHeaderName(ObjClass->GetOuter()->GetFName())
952 Ветка препроцессора — #if WITH_EDITORONLY_DATA
953   Если (!SaveContext.IsCooking())
955     Вызывает HarvestImportTypeHierarchyNames(InObject)
```

<a id="sym-1247050"></a>

## FPackageHarvester::GetArchiveName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 960 · function

```
FString FPackageHarvester::GetArchiveName() const
```

AST · строки 960–963

```
962 Возвращает FString::Printf(TEXT("PackageHarvester (%s)"), *SaveContext.GetPackage()->GetName())
```

<a id="sym-1247051"></a>

## FPackageHarvester::MarkSearchableName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 965 · function

```
void FPackageHarvester::MarkSearchableName(const TObjectPtr<const UObject> & TypeObject,const FName & ValueName) const
```

AST · строки 965–977

```
967 Если (TypeObject == nullptr)
969   Завершает вызов без значения
974 Объявляет — TObjectPtr<UObject> TempObject = TObjectPtr<UObject>(FObjectPtr(TypeObject.GetHandle()));
975 Объявляет — FPackageHarvester* MutableArchive = const_cast<FPackageHarvester*>(this);
976 Вызывает MutableArchive->HarvestSearchableName(TempObject, ValueName)
```

<a id="sym-1247052"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 979 · function

```
FArchive & FPackageHarvester::operator <<(UObject * & Obj)
```

Границы Ctags · строки 979–983

```
981 Объявляет — FObjectPtr ObjectPtr(Obj);
982 Возвращает *this << ObjectPtr
```

<a id="sym-1247053"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 985 · function

```
FArchive & FPackageHarvester::operator <<(FObjectPtr & ObjBase)
```

Границы Ctags · строки 985–1051

```
988 Если (!ObjBase)
990   Возвращает *this
992 Объявляет — TObjectPtr<UObject> Obj(ObjBase);
994 Ветка препроцессора — #if WITH_EDITORONLY_DATA
995   Объявляет — FHarvestScope EditorOnlyScope = EnterConditionalEditorOnlyScope(IsEditorOnlyPropertyOnTheStack());
999 Объявляет — FHarvestScope NotPreviouslyExcludedScope = EnterNotPreviouslyExcludedScope(Obj);
1000 Если (NotPreviouslyExcludedScope.IsEmpty())
1002   Возвращает *this
1006 Если (Obj == SaveContext.GetPackage())
1008   Вызывает HarvestPackageHeaderName(Obj->GetFName())
1009   Возвращает *this
1016 Объявляет — FExportingRealmsArray PreviouslyIncludedRealms;
1017 Объявляет — FExportingRealmsArray NewRealms;
1018 Вызывает GetPreviouslyIncludedRealms(Obj, PreviouslyIncludedRealms, NewRealms)
1020 Объявляет — UE::SavePackageUtilities::FObjectStatus& ObjectStatus = SaveContext.GetCachedObjectStatus(Obj);
1021 Если (!NewRealms.IsEmpty())
1025   Объявляет — FHarvestScope NewRealmsScope = EnterRealmsArrayScope(NewRealms);
1026   Если (ObjectStatus.IsInSavePackage(Obj, SaveContext.GetPackage()))
1028     Вызывает TryHarvestExportInternal(Obj, ObjectStatus)
1030   Иначе
1032     Вызывает TryHarvestImport(Obj, ObjectStatus)
1038 Объявляет — FHarvestScope ObjIncludedScope = EnterIncludedScope(Obj);
1039 Если (!ObjIncludedScope.IsEmpty())
1041   Объявляет — UObject* ResolvedObject = SaveContext.ResolveForSave(Obj, ObjectStatus);
1044   Вызывает HarvestDependency(Obj, IsObjNative(ResolvedObject))
1047   Вызывает EnterConditionalOptionalObjectScope(Obj)
1050 Возвращает *this
```

<a id="sym-1247054"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1054 · function

```
FArchive & FPackageHarvester::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 1054–1099

```
1056 Если (!Cell)
1058   Возвращает *this
1061 Объявляет — FExportingRealmsArray PreviouslyIncludedRealms;
1062 Объявляет — FExportingRealmsArray NewRealms;
1063 Вызывает GetPreviouslyIncludedRealms(Cell, PreviouslyIncludedRealms, NewRealms)
1064 Если (!NewRealms.IsEmpty())
1066   Объявляет — FHarvestScope NewRealmsScope = EnterRealmsArrayScope(NewRealms);
1068   Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
1069   Объявляет — Verse::VPackage* VersePackage = Context.PackageForCell(Cell);
1070   Если (!Cell->GetCppClassInfo()->SerializeIdentity || VersePackage == nullptr || VersePackage->GetUPackage() == SaveContext.GetPackage())
1072     Вызывает HarvestCellExport(Cell)
1074   Иначе
1077     Если (FCoreUObjectDelegates::ShouldCookPackageForPlatform.IsBound())
1079       Если (!FCoreUObjectDelegates::ShouldCookPackageForPlatform.Execute(VersePackage->GetUPackage(), CookingTarget()))
1081         Возвращает *this
1085     Вызывает HarvestCellImport(Cell)
1087     Объявляет — UPackage* Package = VersePackage->GetUPackage();
1088     Операция — *this << Package
1092 Объявляет — FHarvestScope CellIncludedScope = EnterIncludedScope(Cell);
1093 Если (!CellIncludedScope.IsEmpty())
1095   Вызывает CurrentExportDependencies.CellReferences.Add(Cell)
1098 Возвращает *this
```

<a id="sym-1247055"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1102 · function

```
FArchive & FPackageHarvester::operator <<(struct FWeakObjectPtr & Value)
```

Границы Ctags · строки 1102–1122

```
1104 Объявляет — UObject* Object = Value.Get(true);
1109 Объявляет — const UObject* CurrentExport = CurrentExportDependencies.CurrentExport;
1112 Если (IsCooking() || (Object && !Object->IsInPackage(SaveContext.GetPackage()) && (Object->GetOutermostObject() == CurrentExport->GetOutermostObject())))
1114   Операция — *this << Object
1116 Иначе
1118   Вызывает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
1121 Возвращает *this
```

<a id="sym-1247056"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1124 · function

```
FArchive & FPackageHarvester::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 1124–1130

```
1127 Объявляет — FUniqueObjectGuid ID;
1128 Записывает в ID значение LazyObjectPtr.GetUniqueID()
1129 Возвращает *this << ID
```

<a id="sym-1247057"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1132 · function

```
FArchive & FPackageHarvester::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 1132–1184

```
1135 Вызывает Value.SerializePath(*this)
1138 Вызывает ForEachExportHarvestingRealm([this, &Value](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).GetSoftObjectPathList().Add(Value); })
1142 Если (Value.IsValid())
1144   Объявляет — FSoftObjectPathThreadContext& ThreadContext = FSoftObjectPathThreadContext::Get();
1145   Объявляет — FName ReferencingPackageName, ReferencingPropertyName;
1146   Объявляет — ESoftObjectPathCollectType CollectType = ESoftObjectPathCollectType::AlwaysCollect;
1147   Объявляет — ESoftObjectPathSerializeType SerializeType = ESoftObjectPathSerializeType::AlwaysSerialize;
1149   Объявляет — FString Path = Value.ToString();
1150   Объявляет — FName PackageName = FName(*FPackageName::ObjectPathToPackageName(Path));
1152   Объявляет — bool bRecordedRuntimeDependency = false;
1155   Вызывает ThreadContext.GetSerializationOptions(ReferencingPackageName, ReferencingPropertyName, CollectType, SerializeType, this)
1156   Если (UE::SoftObjectPath::IsCollectable(CollectType))
1158     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1162       Объявляет — FHarvestScope EditorOnlyScope = EnterConditionalEditorOnlyScope(CollectType == ESoftObjectPathCollectType::EditorOnlyCollect);
1164     Вызывает HarvestPackageHeaderName(PackageName)
1165     Вызывает ForEachExportHarvestingRealm([this, PackageName, &bRecordedRuntimeDependency](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).GetSoftPackageReferenceList().Add(PackageName); bRecordedRuntimeDependency = true; })
1172   Если (!bRecordedRuntimeDependency)
1177     Вызывает ForEachExportHarvestingRealm([this, PackageName](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).GetUntrackedSoftPackageReferenceList().Add(PackageName); })
1183 Возвращает *this
```

<a id="sym-1247058"></a>

## FPackageHarvester::operator <<::__anon911cb3dc0a02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1139 · function

```
FPackageHarvester::operator <<::__anon911cb3dc0a02(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1139–1141

```
1138 Захват лямбды — [this, &Value]
1140 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).GetSoftObjectPathList().Add(Value)
```

<a id="sym-1247059"></a>

## FPackageHarvester::operator <<::__anon911cb3dc0b02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1166 · function

```
FPackageHarvester::operator <<::__anon911cb3dc0b02(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1166–1169

```
1165 Захват лямбды — [this, PackageName, &bRecordedRuntimeDependency]
1167 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).GetSoftPackageReferenceList().Add(PackageName)
1168 Записывает в bRecordedRuntimeDependency значение true
```

<a id="sym-1247060"></a>

## FPackageHarvester::operator <<::__anon911cb3dc0c02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1178 · function

```
FPackageHarvester::operator <<::__anon911cb3dc0c02(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1178–1180

```
1177 Захват лямбды — [this, PackageName]
1179 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).GetUntrackedSoftPackageReferenceList().Add(PackageName)
```

<a id="sym-1247061"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1186 · function

```
FArchive & FPackageHarvester::operator <<(FName & Name)
```

Границы Ctags · строки 1186–1190

```
1188 Вызывает HarvestExportDataName(Name)
1189 Возвращает *this
```

<a id="sym-1247062"></a>

## FPackageHarvester::ShouldSkipProperty

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1192 · function

```
bool FPackageHarvester::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 1192–1200

```
1194 Объявляет — const TSet<FProperty*>* Props = TransientPropertyOverrides.Find(CurrentExportDependencies.CurrentExport);
1195 Если (Props && Props->Contains(InProperty))
1197   Возвращает true
1199 Возвращает false
```

<a id="sym-1247063"></a>

## FPackageHarvester::ResolveOverrides

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1202 · function

```
void FPackageHarvester::ResolveOverrides()
```

AST · строки 1202–1244

```
1204 Перебор — for (auto& PairObjectOverrides : SaveContext.GetObjectSaveContext().SaveOverrides)
1206   Объявляет — TSet<FProperty*> Props;
1207   Перебор — for (const FPropertySaveOverride& Override : PairObjectOverrides.Value.PropOverrides)
1209     Если (FProperty* Prop = Override.bMarkTransient ? CastField<FProperty>(Override.PropertyPath.GetTyped(FProperty::StaticClass())) : nullptr)
1211       Объявляет — FProperty* InnerProp = Prop;
1212       Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(Prop))
1214         Записывает в InnerProp значение ArrayProp->Inner
1215         Вызывает checkf(InnerProp, TEXT("Missing InnerProp for ArrayProperty.Name: %s, Type: %s. Package: %s"), *Prop->GetName(), *Prop->GetClass()->GetName(), *GetNameSafe(SaveContext.GetPackage()))
1219       Вызывает HarvestExportDataName(Prop->GetFName())
1221       Вызывает Props.Add(Prop)
1223       Если (Prop != InnerProp)
1225         Если (Prop->GetFName() != InnerProp->GetFName())
1228           Вызывает HarvestExportDataName(InnerProp->GetFName())
1231         Вызывает Props.Add(InnerProp)
1235   Если (!Props.IsEmpty())
1237     Вызывает TransientPropertyOverrides.Add(PairObjectOverrides.Key, MoveTemp(Props))
1239   Если (!PairObjectOverrides.Key->HasAnyFlags(RF_Transient) && PairObjectOverrides.Value.bForceTransient)
1241     Записывает в SaveContext.GetCachedObjectStatus(PairObjectOverrides.Key).bSaveOverrideForcedTransient значение true
```

<a id="sym-1247064"></a>

## FPackageHarvester::ReleaseTransientPropertyOverrides

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1246 · function

```
TMap<UObject *,TSet<FProperty * >> FPackageHarvester::ReleaseTransientPropertyOverrides()
```

Возвращает результат MoveTemp с аргументами TransientPropertyOverrides. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1249

```
1248 Возвращает MoveTemp(TransientPropertyOverrides)
```

<a id="sym-1247065"></a>

## FPackageHarvester::HarvestDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1251 · function

```
void FPackageHarvester::HarvestDependency(TObjectPtr<UObject> InObj,bool bIsNative)
```

AST · строки 1251–1275

```
1253 Если (CurrentExportDependencies.ProcessImportDepth > 0 || // Skip if we are processing a transitive import found inside ProcessImport CurrentExportDependencies.bIgnoreDependencies || // Skip in stack-specific cases that put FIgnoreDependenciesScope on the stack (InObj.GetOuter() == nullptr && InObj.GetClass()->GetFName() == NAME_Package))
1257   Завершает вызов без значения
1260 Если (CurrentExportDependencies.CurrentExport)
1262   Если (bIsNative)
1264     Вызывает CurrentExportDependencies.NativeObjectReferences.Add(InObj)
1266   Иначе
1268     Вызывает CurrentExportDependencies.ObjectReferences.Add(InObj)
1271 Иначе
1271   Если (CurrentExportDependencies.CurrentCellExport)
1273     Вызывает CurrentExportDependencies.ObjectReferences.Add(InObj)
```

<a id="sym-1247066"></a>

## FPackageHarvester::CurrentExportHasDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1277 · function

```
bool FPackageHarvester::CurrentExportHasDependency(TObjectPtr<UObject> InObj,ESaveRealm HarvestingRealm) const
```

AST · строки 1277–1281

```
1279 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
1280 Возвращает RealmData.GetObjectDependencies().Contains(InObj) || RealmData.GetNativeObjectDependencies().Contains(InObj)
```

<a id="sym-1247067"></a>

## FPackageHarvester::HarvestExportDataName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1283 · function

```
void FPackageHarvester::HarvestExportDataName(FName Name)
```

AST · строки 1283–1289

```
1285 Вызывает ForEachExportHarvestingRealm([this, Name](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).GetNamesReferencedFromExportData().Add(Name.GetDisplayIndex()); })
```

<a id="sym-1247068"></a>

## FPackageHarvester::HarvestExportDataName::__anon911cb3dc0d02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1286 · function

```
FPackageHarvester::HarvestExportDataName::__anon911cb3dc0d02(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1286–1288

```
1285 Захват лямбды — [this, Name]
1287 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).GetNamesReferencedFromExportData().Add(Name.GetDisplayIndex())
```

<a id="sym-1247069"></a>

## FPackageHarvester::HarvestPackageHeaderName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1291 · function

```
void FPackageHarvester::HarvestPackageHeaderName(FName Name)
```

AST · строки 1291–1297

```
1293 Вызывает ForEachExportHarvestingRealm([this, Name](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).GetNamesReferencedFromPackageHeader().Add(Name.GetDisplayIndex()); })
```

<a id="sym-1247070"></a>

## FPackageHarvester::HarvestPackageHeaderName::__anon911cb3dc0e02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1294 · function

```
FPackageHarvester::HarvestPackageHeaderName::__anon911cb3dc0e02(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1294–1296

```
1293 Захват лямбды — [this, Name]
1295 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).GetNamesReferencedFromPackageHeader().Add(Name.GetDisplayIndex())
```

<a id="sym-1247071"></a>

## FPackageHarvester::HarvestSearchableName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1299 · function

```
void FPackageHarvester::HarvestSearchableName(TObjectPtr<UObject> TypeObject,FName Name)
```

AST · строки 1299–1321

```
1302 Объявляет — FHarvestScope EditorOnlyScope = EnterConditionalEditorOnlyScope(true);
1305 Объявляет — bool bAlreadyTrackedInAllHarvestingRealms = true;
1306 Вызывает ForEachExportHarvestingRealm([this, &bAlreadyTrackedInAllHarvestingRealms, TypeObject](ESaveRealm HarvestingRealm) { bAlreadyTrackedInAllHarvestingRealms &= CurrentExportHasDependency(TypeObject, HarvestingRealm); })
1310 Если (!bAlreadyTrackedInAllHarvestingRealms)
1312   Операция — (*this) << TypeObject
1315 Вызывает HarvestPackageHeaderName(Name)
1316 Вызывает ForEachExportHarvestingRealm([this, TypeObject, Name](ESaveRealm HarvestingRealm) { FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); RealmData.GetSearchableNamesObjectMap().FindOrAdd(TypeObject).AddUnique(Name); })
```

<a id="sym-1247072"></a>

## FPackageHarvester::HarvestSearchableName::__anon911cb3dc0f02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1307 · function

```
FPackageHarvester::HarvestSearchableName::__anon911cb3dc0f02(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1307–1309

```
1306 Захват лямбды — [this, &bAlreadyTrackedInAllHarvestingRealms, TypeObject]
1308 Обновляет bAlreadyTrackedInAllHarvestingRealms операцией &= с CurrentExportHasDependency(TypeObject, HarvestingRealm)
```

<a id="sym-1247073"></a>

## FPackageHarvester::HarvestSearchableName::__anon911cb3dc1002

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1317 · function

```
FPackageHarvester::HarvestSearchableName::__anon911cb3dc1002(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1317–1320

```
1316 Захват лямбды — [this, TypeObject, Name]
1318 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
1319 Вызывает RealmData.GetSearchableNamesObjectMap().FindOrAdd(TypeObject).AddUnique(Name)
```

<a id="sym-1247074"></a>

## FPackageHarvester::HarvestExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1323 · function

```
void FPackageHarvester::HarvestExport(UObject * InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 1323–1337

```
1325 Объявляет — bool bFromOptionalRef = CurrentExportDependencies.CurrentExport && CurrentExportDependencies.CurrentExport->GetClass()->HasAnyClassFlags(CLASS_Optional);
1327 Объявляет — FTaggedExport TaggedExport(InObject, !DoesObjectNeedLoadForEditorGame(InObject), bFromOptionalRef);
1329 Вызывает ForEachExportHarvestingRealm([this, &TaggedExport, InObject, &ObjectStatus](ESaveRealm HarvestingRealm) { FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); RealmData.AddExport(TaggedExport); RealmData.GetNamesReferencedFromPackageHeader().Add(InObject->GetFName().GetDisplayIndex()); SetInstigatorFromProcessingStack(ObjectStatus, HarvestingRealm); })
1336 Вызывает ExportsToProcess.Enqueue({ InObject, nullptr, CurrentExportHarvestingRealms })
```

<a id="sym-1247075"></a>

## FPackageHarvester::HarvestExport::__anon911cb3dc1102

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1330 · function

```
FPackageHarvester::HarvestExport::__anon911cb3dc1102(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1330–1335

```
1329 Захват лямбды — [this, &TaggedExport, InObject, &ObjectStatus]
1331 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
1332 Вызывает RealmData.AddExport(TaggedExport)
1333 Вызывает RealmData.GetNamesReferencedFromPackageHeader().Add(InObject->GetFName().GetDisplayIndex())
1334 Вызывает SetInstigatorFromProcessingStack(ObjectStatus, HarvestingRealm)
```

<a id="sym-1247076"></a>

## FPackageHarvester::HarvestImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1339 · function

```
void FPackageHarvester::HarvestImport(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 1339–1350

```
1341 Вызывает ForEachExportHarvestingRealm([this, InObject, &ObjectStatus](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).AddImport(InObject); if (CurrentExportDependencies.ProcessImportDepth == 0) { SaveContext.GetHarvestedRealm(HarvestingRealm).AddDirectImport(InObject); } SetInstigatorFromProcessingStack(ObjectStatus, HarvestingRealm); })
```

<a id="sym-1247077"></a>

## FPackageHarvester::HarvestImport::__anon911cb3dc1202

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1342 · function

```
FPackageHarvester::HarvestImport::__anon911cb3dc1202(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1342–1349

```
1341 Захват лямбды — [this, InObject, &ObjectStatus]
1343 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).AddImport(InObject)
1344 Если (CurrentExportDependencies.ProcessImportDepth == 0)
1346   Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).AddDirectImport(InObject)
1348 Вызывает SetInstigatorFromProcessingStack(ObjectStatus, HarvestingRealm)
```

<a id="sym-1247078"></a>

## FPackageHarvester::SetInstigatorFromProcessingStack

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1352 · function

```
void FPackageHarvester::SetInstigatorFromProcessingStack(UE::SavePackageUtilities::FObjectStatus & ObjectStatus,ESaveRealm HarvestingRealm)
```

AST · строки 1352–1377

```
1355 Объявляет — using namespace UE::SavePackageUtilities;
1357 Объявляет — FRealmInstigator& Instigator = ObjectStatus.RealmInstigator[(uint32)HarvestingRealm];
1358 Если (Instigator.Object)
1360   Завершает вызов без значения
1363 Записывает в Instigator.Property значение nullptr
1364 Если (CurrentExportDependencies.CurrentExport)
1366   Записывает в Instigator.Object значение CurrentExportDependencies.CurrentExport
1367   Объявляет — const FArchiveSerializedPropertyChain* PropertyChain = GetSerializedPropertyChain();
1368   Если (PropertyChain && PropertyChain->GetNumProperties() > 0)
1370     Записывает в Instigator.Property значение PropertyChain->GetPropertyFromRoot(0)
1373 Иначе
1375   Записывает в Instigator.Object значение SaveContext.GetPackage()
```

<a id="sym-1247079"></a>

## FPackageHarvester::HarvestCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1380 · function

```
void FPackageHarvester::HarvestCellExport(Verse::VCell * InCell)
```

AST · строки 1380–1391

```
1382 Вызывает ForEachExportHarvestingRealm([this, InCell](ESaveRealm HarvestingRealm) { FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); RealmData.AddCellExport(InCell); FName CppTypeInfo(InCell->GetCppClassInfo()->Name); RealmData.GetNamesReferencedFromPackageHeader().Add(CppTypeInfo.GetDisplayIndex()); })
1390 Вызывает ExportsToProcess.Enqueue({ nullptr, InCell, CurrentExportHarvestingRealms })
```

<a id="sym-1247080"></a>

## FPackageHarvester::HarvestCellExport::__anon911cb3dc1302

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1383 · function

```
FPackageHarvester::HarvestCellExport::__anon911cb3dc1302(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1383–1389

```
1382 Захват лямбды — [this, InCell]
1384 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
1385 Вызывает RealmData.AddCellExport(InCell)
1387 Объявляет — FName CppTypeInfo(InCell->GetCppClassInfo()->Name);
1388 Вызывает RealmData.GetNamesReferencedFromPackageHeader().Add(CppTypeInfo.GetDisplayIndex())
```

<a id="sym-1247081"></a>

## FPackageHarvester::HarvestCellImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1393 · function

```
void FPackageHarvester::HarvestCellImport(Verse::VCell * InCell)
```

AST · строки 1393–1399

```
1395 Вызывает ForEachExportHarvestingRealm([this, InCell](ESaveRealm HarvestingRealm) { SaveContext.GetHarvestedRealm(HarvestingRealm).AddCellImport(InCell); })
```

<a id="sym-1247082"></a>

## FPackageHarvester::HarvestCellImport::__anon911cb3dc1402

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1396 · function

```
FPackageHarvester::HarvestCellImport::__anon911cb3dc1402(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1396–1398

```
1395 Захват лямбды — [this, InCell]
1397 Вызывает SaveContext.GetHarvestedRealm(HarvestingRealm).AddCellImport(InCell)
```

<a id="sym-1247083"></a>

## FPackageHarvester::HarvestImportTypeHierarchyNames

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1404 · function

```
void FPackageHarvester::HarvestImportTypeHierarchyNames(const UObject * Import)
```

AST · строки 1404–1440

```
1406 Объявляет — const UStruct* Struct = Cast<UStruct>(Import);
1407 Если (Struct)
1411   Объявляет — bool bRequiresNames = UE::CanCreatePropertyBagPlaceholderForType(Struct->GetClass(), Struct) || (CurrentExportDependencies.CurrentExport && CurrentExportDependencies.CurrentExport->HasAnyFlags(RF_HasDynamicImports));
1413   Если (bRequiresNames)
1415     Объявляет — const UStruct* SuperStruct = Struct->GetSuperStruct();
1417     Цикл с условием — while (SuperStruct && (SuperStruct != UObject::StaticClass()))
1419       Объявляет — const UClass* SuperStructClass = SuperStruct->GetClass();
1420       Объявляет — const UPackage* SuperStructPackage = SuperStruct->GetPackage();
1422       Объявляет — FName TypeName = SuperStruct->GetFName();
1423       Объявляет — FName PackageName = SuperStructPackage ? SuperStructPackage->GetFName() : NAME_None;
1428       Объявляет — FName ClassName = SuperStructClass ? SuperStructClass->GetFName() : NAME_None;
1429       Объявляет — FName ClassPackageName = (SuperStructClass && SuperStructClass->GetPackage()) ? SuperStructClass->GetPackage()->GetFName() : NAME_None;
1431       Вызывает HarvestPackageHeaderName(TypeName)
1432       Вызывает HarvestPackageHeaderName(PackageName)
1433       Вызывает HarvestPackageHeaderName(ClassName)
1434       Вызывает HarvestPackageHeaderName(ClassPackageName)
1436       Записывает в SuperStruct значение SuperStruct->GetSuperStruct()
```

<a id="sym-1247084"></a>

## FPackageHarvester::AppendCurrentExportDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1443 · function

```
void FPackageHarvester::AppendCurrentExportDependencies()
```

AST · строки 1443–1472

```
1445 Вызывает check(CurrentExportDependencies.CurrentExport || CurrentExportDependencies.CurrentCellExport)
1446 Если (CurrentExportDependencies.CurrentExport)
1448   Вызывает ForEachExportHarvestingRealm([this](ESaveRealm HarvestingRealm) { FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); RealmData.GetObjectDependencies().Add(CurrentExportDependencies.CurrentExport, MoveTemp(CurrentExportDependencies.ObjectReferences)); RealmData.GetNativeObjectDependencies().Add(CurrentExportDependencies.CurrentExport, MoveTemp(CurrentExportDependencies.NativeObjectReferences)); RealmData.GetCellDependencies().Add(CurrentExportDependencies.CurrentExport, MoveTemp(CurrentExportDependencies.CellReferences)); })
1458   Записывает в CurrentExportDependencies.CurrentExport значение nullptr
1460 Иначе
1460   Если (CurrentExportDependencies.CurrentCellExport)
1462     Вызывает ForEachExportHarvestingRealm([this](ESaveRealm HarvestingRealm) { FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm); RealmData.GetCellObjectDependencies().Add(CurrentExportDependencies.CurrentCellExport, MoveTemp(CurrentExportDependencies.ObjectReferences)); RealmData.GetCellCellDependencies().Add(CurrentExportDependencies.CurrentCellExport, MoveTemp(CurrentExportDependencies.CellReferences)); })
1470     Записывает в CurrentExportDependencies.CurrentCellExport значение nullptr
```

<a id="sym-1247085"></a>

## FPackageHarvester::AppendCurrentExportDependencies::__anon911cb3dc1502

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1449 · function

```
FPackageHarvester::AppendCurrentExportDependencies::__anon911cb3dc1502(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1449–1457

```
1448 Захват лямбды — [this]
1450 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
1451 Вызывает RealmData.GetObjectDependencies().Add(CurrentExportDependencies.CurrentExport, MoveTemp(CurrentExportDependencies.ObjectReferences))
1453 Вызывает RealmData.GetNativeObjectDependencies().Add(CurrentExportDependencies.CurrentExport, MoveTemp(CurrentExportDependencies.NativeObjectReferences))
1455 Вызывает RealmData.GetCellDependencies().Add(CurrentExportDependencies.CurrentExport, MoveTemp(CurrentExportDependencies.CellReferences))
```

<a id="sym-1247086"></a>

## FPackageHarvester::AppendCurrentExportDependencies::__anon911cb3dc1602

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1463 · function

```
FPackageHarvester::AppendCurrentExportDependencies::__anon911cb3dc1602(ESaveRealm HarvestingRealm)
```

Лямбда AST · строки 1463–1469

```
1462 Захват лямбды — [this]
1464 Объявляет — FHarvestedRealm& RealmData = SaveContext.GetHarvestedRealm(HarvestingRealm);
1465 Вызывает RealmData.GetCellObjectDependencies().Add(CurrentExportDependencies.CurrentCellExport, MoveTemp(CurrentExportDependencies.ObjectReferences))
1467 Вызывает RealmData.GetCellCellDependencies().Add(CurrentExportDependencies.CurrentCellExport, MoveTemp(CurrentExportDependencies.CellReferences))
```

<a id="sym-1247087"></a>

## FPackageHarvester::GetUnsaveableReason

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1474 · function

```
FString FPackageHarvester::GetUnsaveableReason(UObject * Required,ESaveRealm RealmInWhichItIsUnsaveable)
```

AST · строки 1474–1494

```
1476 Объявляет — TObjectPtr<UObject> Culprit;
1477 Объявляет — FString Reason;
1478 Объявляет — ESaveableStatus Status = GetSaveableStatusForRealm(Required, RealmInWhichItIsUnsaveable, Culprit, Reason);
1479 Если (Status != ESaveableStatus::Success)
1481   Возвращает FString::Printf(TEXT("It %s."), *Reason)
1484 Объявляет — bool bShouldBeExport = Required->IsInPackage(SaveContext.GetPackage());
1485 Если (bShouldBeExport)
1487   Возвращает FString(TEXTVIEW("It should be an export but was excluded for an unknown reason."))
1489 Иначе
1491   Возвращает FString(TEXTVIEW("It should be an import but was excluded for an unknown reason."))
```

<a id="sym-1247088"></a>

## FPackageHarvester::GetSaveableStatusForRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.cpp, строка 1496 · function

```
ESaveableStatus FPackageHarvester::GetSaveableStatusForRealm(UObject * Obj,ESaveRealm RealmInWhichItIsUnsaveable,TObjectPtr<UObject> & OutCulprit,FString & OutReason)
```

AST · строки 1496–1613

```
1500 Если (!Obj || Obj->GetOutermost()->GetFName() == GLongCoreUObjectPackageName)
1503   Возвращает ESaveableStatus::Success
1506 Объявляет — UE::SavePackageUtilities::FObjectStatus& ObjectStatus = SaveContext.GetCachedObjectStatus(Obj);
1507 Вызывает SaveContext.UpdateSaveableStatus(Obj, ObjectStatus)
1508 Если (ObjectStatus.SaveableStatus != ESaveableStatus::Success)
1510   Если (ObjectStatus.SaveableStatus == ESaveableStatus::OuterUnsaveable)
1512     Вызывает check(ObjectStatus.SaveableStatusCulprit != nullptr && ObjectStatus.SaveableStatusCulpritStatus != ESaveableStatus::Success)
1514     Записывает в OutCulprit значение ObjectStatus.SaveableStatusCulprit
1515     Записывает в OutReason значение FString::Printf(TEXT("has outer %s which %s"), *OutCulprit.GetPathName(), LexToString(ObjectStatus.SaveableStatusCulpritStatus))
1518   Иначе
1520     Записывает в OutCulprit значение Obj
1521     Записывает в OutReason значение LexToString(ObjectStatus.SaveableStatus)
1523   Возвращает ObjectStatus.SaveableStatus
1526 Объявляет — const EObjectMark ExcludedObjectMarks = SaveContext.GetExcludedObjectMarks(RealmInWhichItIsUnsaveable);
1527 Объявляет — const ITargetPlatform* TargetPlatform = SaveContext.GetTargetPlatform();
1528 Объявляет — EObjectMark ObjectMarks = GenerateMarksForObject(Obj, SaveContext);
1529 Если (!!(ObjectMarks & ExcludedObjectMarks))
1531   Записывает в OutCulprit значение Obj
1532   Записывает в OutReason значение FString::Printf(TEXT("has ObjectMarks 0x%x that are excluded for the current cooking target"), (int32)(ObjectMarks & ExcludedObjectMarks))
1534   Возвращает ESaveableStatus::ExcludedByPlatform
1537 Объявляет — UObject* ObjOuter = Obj->GetOuter();
1538 Объявляет — FString RecursiveReason;
1539 Объявляет — ESaveableStatus RecursiveStatus;
1540 Если (ObjOuter)
1542   Записывает в RecursiveStatus значение GetSaveableStatusForRealm(ObjOuter, RealmInWhichItIsUnsaveable, OutCulprit, RecursiveReason)
1543   Если (RecursiveStatus != ESaveableStatus::Success)
1545     Вызывает check(OutCulprit)
1546     Если (RecursiveStatus == ESaveableStatus::OuterUnsaveable)
1548       Записывает в OutReason значение MoveTemp(RecursiveReason)
1550     Иначе
1552       Записывает в OutReason значение FString::Printf(TEXT("has outer %s which %s"), *OutCulprit->GetPathName(), *RecursiveReason)
1554     Возвращает ESaveableStatus::OuterUnsaveable
1558 Объявляет — UClass* ObjClass = Obj->GetClass();
1559 Если (ObjClass)
1561   Записывает в RecursiveStatus значение GetSaveableStatusForRealm(ObjClass, RealmInWhichItIsUnsaveable, OutCulprit, RecursiveReason)
1562   Если (RecursiveStatus != ESaveableStatus::Success)
1564     Записывает в OutCulprit значение ObjClass
1565     Записывает в OutReason значение FString::Printf(TEXT("has class %s which %s"), *ObjClass->GetPathName(), *RecursiveReason)
1566     Возвращает ESaveableStatus::ClassUnsaveable
1571 Объявляет — UStruct* ThisStruct = Cast<UStruct>(Obj);
1572 Объявляет — UObject* SuperStruct = ThisStruct ? ThisStruct->GetSuperStruct() : nullptr;
1573 Если (SuperStruct)
1575   Записывает в RecursiveStatus значение GetSaveableStatusForRealm(SuperStruct, RealmInWhichItIsUnsaveable, OutCulprit, RecursiveReason)
1576   Если (RecursiveStatus != ESaveableStatus::Success)
1578     Записывает в OutCulprit значение SuperStruct
1579     Записывает в OutReason значение FString::Printf(TEXT("has superclass %s which %s"), *SuperStruct->GetPathName(), *RecursiveReason)
1580     Возвращает ESaveableStatus::ClassUnsaveable
1585 Объявляет — UObject* Archetype = Obj->GetArchetype();
1586 Если (Archetype)
1588   Записывает в RecursiveStatus значение GetSaveableStatusForRealm(Archetype, RealmInWhichItIsUnsaveable, OutCulprit, RecursiveReason)
1589   Если (RecursiveStatus != ESaveableStatus::Success)
1591     Записывает в OutCulprit значение Archetype
1592     Записывает в OutReason значение FString::Printf(TEXT("has archetype %s which %s"), *Archetype->GetPathName(), *RecursiveReason)
1593     Возвращает ESaveableStatus::ClassUnsaveable
1597 Объявляет — bool bShouldBeExport = Obj->IsInPackage(SaveContext.GetPackage());
1598 Если (!bShouldBeExport)
1601   Объявляет — bool bExcludePackageFromCook = FCoreUObjectDelegates::ShouldCookPackageForPlatform.IsBound() ? !FCoreUObjectDelegates::ShouldCookPackageForPlatform.Execute(Obj->GetOutermost(), CookingTarget()) : false;
1603   Если (bExcludePackageFromCook)
1605     Записывает в OutCulprit значение Obj
1606     Записывает в OutReason значение FString::Printf(TEXT("is in package %s which is excluded from the cook by FCoreUObjectDelegates::ShouldCookPackageForPlatform."), *Obj->GetOutermost()->GetName())
1608     Возвращает ESaveableStatus::ExcludedByPlatform
1612 Возвращает ESaveableStatus::Success
```

<a id="sym-1247089"></a>

## FPackageHarvester::FExportWithContext::operator bool

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 39 · function

```
FPackageHarvester::FExportWithContext::operator bool() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Export != nullptr || CellExport != nullptr
```

<a id="sym-1247090"></a>

## FPackageHarvester::FHarvestScope::FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 49 · prototype

```
FPackageHarvester::FHarvestScope::FHarvestScope(FPackageHarvester & InHarvester)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247013)

<a id="sym-1247091"></a>

## FPackageHarvester::FHarvestScope::FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 50 · prototype

```
FPackageHarvester::FHarvestScope::FHarvestScope(FHarvestScope && Other)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247014)

<a id="sym-1247092"></a>

## FPackageHarvester::FHarvestScope::FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 51 · prototype

```
FPackageHarvester::FHarvestScope::FHarvestScope(const FHarvestScope & Other)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1247093"></a>

## FPackageHarvester::FHarvestScope::operator =

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 52 · prototype

```
FHarvestScope & FPackageHarvester::FHarvestScope::operator =(FHarvestScope && Other)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1247094"></a>

## FPackageHarvester::FHarvestScope::operator =

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 53 · prototype

```
FHarvestScope & FPackageHarvester::FHarvestScope::operator =(const FHarvestScope & Other)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1247095"></a>

## FPackageHarvester::FHarvestScope::~FHarvestScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 54 · prototype

```
FPackageHarvester::FHarvestScope::~FHarvestScope()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247015)

<a id="sym-1247096"></a>

## FPackageHarvester::FHarvestScope::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 55 · prototype

```
bool FPackageHarvester::FHarvestScope::IsEmpty() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247016)

<a id="sym-1247097"></a>

## FPackageHarvester::FPackageHarvester

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 63 · prototype

```
FPackageHarvester::FPackageHarvester(FSaveContext & InContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247038)

<a id="sym-1247098"></a>

## FPackageHarvester::PopExportToProcess

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 65 · prototype

```
FExportWithContext FPackageHarvester::PopExportToProcess()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247039)

<a id="sym-1247099"></a>

## FPackageHarvester::TryHarvestExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 67 · prototype

```
void FPackageHarvester::TryHarvestExport(UObject * InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247044)

<a id="sym-1247100"></a>

## FPackageHarvester::ProcessExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 69 · prototype

```
void FPackageHarvester::ProcessExport(const FExportWithContext & InProcessContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247040)

Комментарий исходника

```
Add objects/names/others that are referenced when an object is being saved
```

<a id="sym-1247101"></a>

## FPackageHarvester::TryHarvestCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 71 · prototype

```
void FPackageHarvester::TryHarvestCellExport(Verse::VCell * InCell)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247047)

<a id="sym-1247102"></a>

## FPackageHarvester::ProcessCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 72 · prototype

```
AUTORTFM_DISABLE void FPackageHarvester::ProcessCellExport(const FExportWithContext & InProcessContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247103"></a>

## FPackageHarvester::EnterRootReferencesScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 74 · prototype

```
FHarvestScope FPackageHarvester::EnterRootReferencesScope()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247017)

<a id="sym-1247104"></a>

## FPackageHarvester::HarvestExportDataName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 76 · prototype

```
void FPackageHarvester::HarvestExportDataName(FName Name)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247067)

<a id="sym-1247105"></a>

## FPackageHarvester::HarvestPackageHeaderName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 77 · prototype

```
void FPackageHarvester::HarvestPackageHeaderName(FName Name)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247069)

<a id="sym-1247106"></a>

## FPackageHarvester::HarvestSearchableName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 78 · prototype

```
void FPackageHarvester::HarvestSearchableName(TObjectPtr<UObject> TypeObject,FName Name)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247071)

<a id="sym-1247107"></a>

## FPackageHarvester::HarvestDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 79 · prototype

```
void FPackageHarvester::HarvestDependency(TObjectPtr<UObject> InObj,bool bIsNative)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247065)

<a id="sym-1247108"></a>

## FPackageHarvester::CurrentExportHasDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 81 · prototype

```
bool FPackageHarvester::CurrentExportHasDependency(TObjectPtr<UObject> InObj,ESaveRealm HarvestingRealm) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247066)

<a id="sym-1247109"></a>

## FPackageHarvester::ReleaseTransientPropertyOverrides

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 82 · prototype

```
TMap<UObject *,TSet<FProperty * >> FPackageHarvester::ReleaseTransientPropertyOverrides()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247064)

<a id="sym-1247110"></a>

## FPackageHarvester::GetArchiveName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 85 · prototype

```
FString FPackageHarvester::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247050)

Комментарий исходника

```
FArchiveUObject implementation
```

<a id="sym-1247111"></a>

## FPackageHarvester::MarkSearchableName

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 86 · prototype

```
void FPackageHarvester::MarkSearchableName(const TObjectPtr<const UObject> & TypeObject,const FName & ValueName) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247051)

<a id="sym-1247112"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 87 · prototype

```
FArchive & FPackageHarvester::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247052)

<a id="sym-1247113"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 88 · prototype

```
FArchive & FPackageHarvester::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247055)

<a id="sym-1247114"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 89 · prototype

```
FArchive & FPackageHarvester::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247056)

<a id="sym-1247115"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 90 · prototype

```
FArchive & FPackageHarvester::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247057)

<a id="sym-1247116"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 91 · prototype

```
FArchive & FPackageHarvester::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247061)

<a id="sym-1247117"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 92 · prototype

```
FArchive & FPackageHarvester::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247053)

<a id="sym-1247118"></a>

## FPackageHarvester::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 94 · prototype

```
FArchive & FPackageHarvester::operator <<(Verse::VCell * & Cell)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247054)

<a id="sym-1247119"></a>

## FPackageHarvester::ShouldSkipProperty

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 97 · prototype

```
bool FPackageHarvester::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247062)

<a id="sym-1247120"></a>

## FPackageHarvester::IsObjNative

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 100 · prototype

```
bool FPackageHarvester::IsObjNative(UObject * InObj)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247034)

Комментарий исходника

```
Return whether the Object and all its Outers are native.
```

<a id="sym-1247121"></a>

## FPackageHarvester::ShouldObjectBeHarvestedInOptionalRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 102 · prototype

```
bool FPackageHarvester::ShouldObjectBeHarvestedInOptionalRealm(TObjectPtr<UObject> InObj,FSaveContext & InSaveContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247035)

Комментарий исходника

```
Report whether the object should be put in the optional realm even if harvesting realm is non-optional.
```

<a id="sym-1247122"></a>

## FPackageHarvester::FExportScope::FExportScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 124 · prototype

```
FPackageHarvester::FExportScope::FExportScope(FPackageHarvester & InHarvester,const FExportWithContext & InToProcess)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247009)

<a id="sym-1247123"></a>

## FPackageHarvester::FExportScope::~FExportScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 125 · prototype

```
FPackageHarvester::FExportScope::~FExportScope()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247010)

<a id="sym-1247124"></a>

## FPackageHarvester::FIgnoreDependenciesScope::FIgnoreDependenciesScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 137 · prototype

```
FPackageHarvester::FIgnoreDependenciesScope::FIgnoreDependenciesScope(FPackageHarvester & InHarvester)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247011)

<a id="sym-1247125"></a>

## FPackageHarvester::FIgnoreDependenciesScope::~FIgnoreDependenciesScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 138 · prototype

```
FPackageHarvester::FIgnoreDependenciesScope::~FIgnoreDependenciesScope()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247012)

<a id="sym-1247126"></a>

## FPackageHarvester::ForEachExportHarvestingRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 148 · prototype

```
void FPackageHarvester::ForEachExportHarvestingRealm(CallbackType && Callback)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247036)

Комментарий исходника

```
Call void (ESaveRealm HarvestingRealm) on each Realm in CurrentExportHarvestingRealms
```

<a id="sym-1247127"></a>

## FPackageHarvester::HasAnyExportHarvestingRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 149 · prototype

```
bool FPackageHarvester::HasAnyExportHarvestingRealms()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247037)

<a id="sym-1247128"></a>

## FPackageHarvester::ResolveOverrides

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 151 · prototype

```
void FPackageHarvester::ResolveOverrides()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247063)

<a id="sym-1247129"></a>

## FPackageHarvester::TryHarvestExportInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 153 · prototype

```
void FPackageHarvester::TryHarvestExportInternal(UObject * InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247045)

<a id="sym-1247130"></a>

## FPackageHarvester::HarvestExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 154 · prototype

```
void FPackageHarvester::HarvestExport(UObject * InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247074)

<a id="sym-1247131"></a>

## FPackageHarvester::TryHarvestImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 155 · prototype

```
void FPackageHarvester::TryHarvestImport(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247048)

<a id="sym-1247132"></a>

## FPackageHarvester::HarvestImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 156 · prototype

```
void FPackageHarvester::HarvestImport(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247076)

<a id="sym-1247133"></a>

## FPackageHarvester::ProcessImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 158 · prototype

```
void FPackageHarvester::ProcessImport(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247049)

Комментарий исходника

```
Add objects/names/others that are referenced even when an object is just being imported
```

<a id="sym-1247134"></a>

## FPackageHarvester::SetInstigatorFromProcessingStack

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 159 · prototype

```
void FPackageHarvester::SetInstigatorFromProcessingStack(UE::SavePackageUtilities::FObjectStatus & ObjectStatus,ESaveRealm HarvestingRealm)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247078)

<a id="sym-1247135"></a>

## FPackageHarvester::HarvestCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 163 · prototype

```
void FPackageHarvester::HarvestCellExport(Verse::VCell * InCell)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247079)

<a id="sym-1247136"></a>

## FPackageHarvester::HarvestCellImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 164 · prototype

```
void FPackageHarvester::HarvestCellImport(Verse::VCell * InCell)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247081)

<a id="sym-1247137"></a>

## FPackageHarvester::HarvestImportTypeHierarchyNames

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 168 · prototype

```
void FPackageHarvester::HarvestImportTypeHierarchyNames(const UObject * Import)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247083)

<a id="sym-1247138"></a>

## FPackageHarvester::AppendCurrentExportDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 171 · prototype

```
void FPackageHarvester::AppendCurrentExportDependencies()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247084)

<a id="sym-1247139"></a>

## FPackageHarvester::GetUnsaveableReason

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 172 · prototype

```
FString FPackageHarvester::GetUnsaveableReason(UObject * Required,ESaveRealm RealmInWhichItIsUnsaveable)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247087)

<a id="sym-1247140"></a>

## FPackageHarvester::GetSaveableStatusForRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 173 · prototype

```
ESaveableStatus FPackageHarvester::GetSaveableStatusForRealm(UObject * Obj,ESaveRealm RealmInWhichItIsUnsaveable,TObjectPtr<UObject> & OutCulprit,FString & OutReason)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247088)

<a id="sym-1247141"></a>

## FPackageHarvester::EnterRealmsArrayScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 177 · prototype

```
FHarvestScope FPackageHarvester::EnterRealmsArrayScope(FExportingRealmsArray & Array)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247018)

Комментарий исходника

```
Set HarvestingRealms equal to the given Array.
```

<a id="sym-1247142"></a>

## FPackageHarvester::EnterConditionalEditorOnlyScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 179 · prototype

```
FHarvestScope FPackageHarvester::EnterConditionalEditorOnlyScope(bool bIsEditorOnly)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247019)

Комментарий исходника

```
If bIsEditorOnly is true, remove CurrentExportHarvestingRealms that do not follow editoronly references.
```

<a id="sym-1247143"></a>

## FPackageHarvester::EnterConditionalOptionalObjectScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 181 · prototype

```
FHarvestScope FPackageHarvester::EnterConditionalOptionalObjectScope(TObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247020)

Комментарий исходника

```
If the Object is optional, clear CurrentExportHarvestingRealms and populate it with the Optional Realm.
```

<a id="sym-1247144"></a>

## FPackageHarvester::EnterNewExportOnlyScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 183 · prototype

```
FHarvestScope FPackageHarvester::EnterNewExportOnlyScope(UObject * Export)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247022)

Комментарий исходника

```
Remove CurrentExportHarvestingRealms that already include Export.
```

<a id="sym-1247145"></a>

## FPackageHarvester::EnterNotExcludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 185 · prototype

```
FHarvestScope FPackageHarvester::EnterNotExcludedScope(TObjectPtr<UObject> Object,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247024)

Комментарий исходника

```
Remove CurrentExportHarvestingRealms that return false for ConditionallyExcludeObjectForRealm(Object).
```

<a id="sym-1247146"></a>

## FPackageHarvester::EnterNotPreviouslyExcludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 188 · prototype

```
FHarvestScope FPackageHarvester::EnterNotPreviouslyExcludedScope(TObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247026)

Комментарий исходника

```
Remove CurrentExportHarvestingRealms that return true for IsExcluded(Object).
```

<a id="sym-1247147"></a>

## FPackageHarvester::EnterIncludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 190 · prototype

```
FHarvestScope FPackageHarvester::EnterIncludedScope(TObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247028)

Комментарий исходника

```
Remove CurrentExportHarvestingRealms that return false for IsIncluded(Object).
```

<a id="sym-1247148"></a>

## FPackageHarvester::GetPreviouslyIncludedRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 192 · prototype

```
void FPackageHarvester::GetPreviouslyIncludedRealms(TObjectPtr<UObject> Object,FExportingRealmsArray & OutAlreadyIncluded,FExportingRealmsArray & OutNotAlreadyIncluded)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247030)

Комментарий исходника

```
Copy CurrentExportHarvestingRealms and split it into two arrays: AlreadyIncluded and NotAlreadyIncluded.
```

<a id="sym-1247149"></a>

## FPackageHarvester::EnterIncludedScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 195 · prototype

```
FHarvestScope FPackageHarvester::EnterIncludedScope(Verse::VCell * Cell)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247031)

<a id="sym-1247150"></a>

## FPackageHarvester::GetPreviouslyIncludedRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/PackageHarvester.h, строка 196 · prototype

```
void FPackageHarvester::GetPreviouslyIncludedRealms(Verse::VCell * Cell,FExportingRealmsArray & OutAlreadyIncluded,FExportingRealmsArray & OutNotAlreadyIncluded)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247033)

<a id="sym-1247151"></a>

## FSaveContext::GetHarvestedRealmsToSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 14 · function

```
TArray<ESaveRealm> FSaveContext::GetHarvestedRealmsToSave()
```

AST · строки 14–30

```
16 Объявляет — TArray<ESaveRealm> HarvestedContextsToSave;
17 Если (IsCooking())
19   Вызывает HarvestedContextsToSave.Add(ESaveRealm::Game)
20   Если (IsSaveOptional())
22     Вызывает HarvestedContextsToSave.Add(ESaveRealm::Optional)
25 Иначе
27   Вызывает HarvestedContextsToSave.Add(ESaveRealm::Editor)
29 Возвращает HarvestedContextsToSave
```

<a id="sym-1247152"></a>

## FSaveContext::IsUnsaveable

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 32 · function

```
bool FSaveContext::IsUnsaveable(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus,bool bEmitWarning)
```

AST · строки 32–65

```
35 Если (!InObject)
37   Возвращает false
39 Вызывает UpdateSaveableStatus(InObject, ObjectStatus)
40 Вызывает check(ObjectStatus.bSaveableStatusValid)
42 Если (bEmitWarning && ObjectStatus.SaveableStatus != ESaveableStatus::Success)
46   Ветка препроцессора — #if WITH_EDITORONLY_DATA
47     Вызывает ensureAlways(!ObjectStatus.bAttemptedExport || !InObject->HasAllFlags(RF_ClassDefaultObject) || (InObject->GetClass()->ClassGeneratedBy != nullptr && InObject->GetClass()->HasAnyFlags(RF_Transient)))
51   Если (ObjectStatus.SaveableStatus == ESaveableStatus::OuterUnsaveable && (ObjectStatus.SaveableStatusCulpritStatus == ESaveableStatus::AbstractClass || ObjectStatus.SaveableStatusCulpritStatus == ESaveableStatus::DeprecatedClass || ObjectStatus.SaveableStatusCulpritStatus == ESaveableStatus::NewerVersionExistsClass) && InObject.GetPackage() == GetPackage())
57     Вызывает check(ObjectStatus.SaveableStatusCulprit)
58     Вызывает UE_LOGF(LogSavePackage, Warning, "%ls has unsaveable outer %ls (outer is %ls), so it will not be saved.", *InObject.GetFullName(), *ObjectStatus.SaveableStatusCulprit->GetFullName(), LexToString(ObjectStatus.SaveableStatusCulpritStatus))
64 Возвращает ObjectStatus.SaveableStatus != ESaveableStatus::Success
```

<a id="sym-1247153"></a>

## FSaveContext::UpdateSaveableStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 67 · function

```
void FSaveContext::UpdateSaveableStatus(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 67–111

```
69 Если (ObjectStatus.bSaveableStatusValid)
71   Завершает вызов без значения
74 Записывает в ObjectStatus.bSaveableStatusValid значение true
75 Записывает в ObjectStatus.SaveableStatus значение ESaveableStatus::Success
77 Объявляет — ESaveableStatus StatusNoOuter = GetSaveableStatusNoOuter(InObject, ObjectStatus);
78 Если (StatusNoOuter != ESaveableStatus::Success)
80   Вызывает check(StatusNoOuter != ESaveableStatus::OuterUnsaveable && StatusNoOuter != ESaveableStatus::ClassUnsaveable)
82   Записывает в ObjectStatus.SaveableStatus значение StatusNoOuter
83   Завершает вызов без значения
86 Объявляет — TObjectPtr<UObject> Outer = InObject.GetOuter();
87 Если (Outer)
89   Объявляет — UE::SavePackageUtilities::FObjectStatus& OuterStatus = GetCachedObjectStatus(Outer);
90   Вызывает UpdateSaveableStatus(Outer, OuterStatus)
92   Записывает в ObjectStatus.bSaveableStatusValid значение true
93   Записывает в ObjectStatus.SaveableStatus значение ESaveableStatus::Success
94   Если (OuterStatus.SaveableStatus != ESaveableStatus::Success)
96     Записывает в ObjectStatus.SaveableStatus значение ESaveableStatus::OuterUnsaveable
97     Если (OuterStatus.SaveableStatus == ESaveableStatus::OuterUnsaveable)
99       Вызывает check(OuterStatus.SaveableStatusCulprit)
100       Вызывает check(OuterStatus.SaveableStatusCulpritStatus != ESaveableStatus::Success)
101       Записывает в ObjectStatus.SaveableStatusCulprit значение OuterStatus.SaveableStatusCulprit
102       Записывает в ObjectStatus.SaveableStatusCulpritStatus значение OuterStatus.SaveableStatusCulpritStatus
104     Иначе
106       Записывает в ObjectStatus.SaveableStatusCulprit значение Outer
107       Записывает в ObjectStatus.SaveableStatusCulpritStatus значение OuterStatus.SaveableStatus
```

<a id="sym-1247154"></a>

## FSaveContext::GetSaveableStatusNoOuter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 113 · function

```
ESaveableStatus FSaveContext::GetSaveableStatusNoOuter(TObjectPtr<UObject> ObjPtr,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

AST · строки 113–151

```
116 Объявляет — UObject* Obj = ResolveForSave(ObjPtr, ObjectStatus);
119 Если (!IsValidChecked(Obj))
121   Возвращает ESaveableStatus::PendingKill
125 Если (!Obj->IsNative())
127   Если (ObjectStatus.HasTransientFlag(Obj))
129     Возвращает ESaveableStatus::TransientFlag
131   Если (ObjectStatus.bSaveOverrideForcedTransient)
133     Возвращает ESaveableStatus::TransientOverride
137 Объявляет — UClass* Class = Obj->GetClass();
140 Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists /*| CLASS_Transient*/) && !Obj->HasAnyFlags(RF_ClassDefaultObject))
145   Возвращает Class->HasAnyClassFlags(CLASS_Abstract) ? ESaveableStatus::AbstractClass : Class->HasAnyClassFlags(CLASS_Deprecated) ? ESaveableStatus::DeprecatedClass : ESaveableStatus::NewerVersionExistsClass
150 Возвращает ESaveableStatus::Success
```

<a id="sym-1247155"></a>

## FSaveContext::ResolveForSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 153 · function

```
UObject * FSaveContext::ResolveForSave(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & Status)
```

AST · строки 153–189

```
155 Объявляет — using namespace UE::Cook;
158 Если ( // SavePackage Build dependencies are only added when cooking. Build dependencies in editor saves mean // management propagation dependencies and are only added from system-specific OnCookEvent overrides. IsCooking() // No need to consider build dependencies when resolving an export; the package and class of the export // are already present as dependencies. && !Status.IsInSavePackage(InObject, GetPackage()) )
167   Объявляет — UObject* Object = nullptr;
170   Вызывает UE_COOK_RESULTPROJECTION_SCOPED(UE::Cook::ResultProjection::None)
171   Записывает в Object значение InObject.Get()
173   Если (!Status.bDeclaredSaveBuildDependency && Object)
176     Ветка препроцессора — #if WITH_EDITOR
177       Объявляет — TArray<FCookDependency>& SaveDependencies = ObjectSaveContext.BuildResultDependencies.FindOrAdd(BuildResult::NAME_Save);
178       Вызывает SaveDependencies.Add(FCookDependency::Package(Object->GetPackage()->GetFName()))
179       Вызывает SaveDependencies.Add(FCookDependency::NativeClass(Object->GetClass()))
181     Записывает в Status.bDeclaredSaveBuildDependency значение true
183   Возвращает Object
185 Иначе
187   Возвращает InObject.Get()
```

<a id="sym-1247156"></a>

## FSaveContext::IsTransient

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 191 · function

```
bool FSaveContext::IsTransient(TObjectPtr<UObject> InObject)
```

AST · строки 191–194

```
193 Возвращает IsTransient(InObject, GetCachedObjectStatus(InObject))
```

<a id="sym-1247157"></a>

## FSaveContext::IsTransient

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 196 · function

```
bool FSaveContext::IsTransient(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & Status)
```

AST · строки 196–221

```
198 Если (!InObject)
200   Возвращает false
203 Объявляет — UObject* ObjectPtr = ResolveForSave(InObject, Status);
204 Если (ObjectPtr->HasAnyFlags(RF_Transient))
206   Возвращает true
209 Если (Status.bSaveOverrideForcedTransient)
211   Возвращает true
213 Если (Status.bAttemptedExport && Status.bSaveableStatusValid && Status.SaveableStatus != ESaveableStatus::Success)
217   Возвращает true
220 Возвращает false
```

<a id="sym-1247158"></a>

## FSaveContext::GetFinalResult

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 223 · function

```
FSavePackageResultStruct FSaveContext::GetFinalResult()
```

AST · строки 223–284

```
225 Если (Result != ESavePackageResult::Success)
227   Возвращает Result
230 Объявляет — ESavePackageResult FinalResult = IsStubRequested() ? ESavePackageResult::GenerateStub : ESavePackageResult::Success;
231 Объявляет — FSavePackageResultStruct ResultData(FinalResult, TotalPackageSizeUncompressed, SerializedPackageFlags);
233 Записывает в ResultData.SavedAssets значение MoveTemp(SavedAssets)
234 Объявляет — UClass* PackageClass = UPackage::StaticClass();
235 Перебор — for (TObjectPtr<UObject> Import : GetImports())
237   Если (Import.IsA(PackageClass))
239     Вызывает ResultData.ImportPackages.Add(Import.GetFName())
242 Объявляет — TSet<FName>& SoftPackageReferenceList = GetSoftPackageReferenceList();
243 Записывает в ResultData.SoftPackageReferences значение SoftPackageReferenceList.Array()
244 Объявляет — const TSet<FName>& UntrackedPackageReferenceList = GetUntrackedSoftPackageReferenceList();
245 Записывает в ResultData.UntrackedSoftPackageReferences значение UntrackedPackageReferenceList.Array()
247 Ветка препроцессора — #if WITH_EDITOR
248   Перебор — for (const FSoftObjectPath& RuntimeDependency : ObjectSaveContext.CookRuntimeDependencies)
250     Объявляет — FName PackageDependency = RuntimeDependency.GetLongPackageFName();
251     Если (!PackageDependency.IsNone())
253       Вызывает ResultData.SoftPackageReferences.Add(PackageDependency)
256   Записывает в ResultData.BuildResultDependencies значение MoveTemp(ObjectSaveContext.BuildResultDependencies)
258   Если (IsCooking())
263     Вызывает ResultData.Exports.Reserve(GetExports().Num() + 1)
264     Вызывает ResultData.Exports.Add(GetPackage())
265     Перебор — for (const FTaggedExport& ExportData : GetExports())
267       Объявляет — UObject* Export = ExportData.Obj.Get();
268       Вызывает check(Export)
269       Вызывает ResultData.Exports.Add(Export)
272     Вызывает ResultData.Imports.Reserve(GetImports().Num())
273     Перебор — for (TObjectPtr<UObject> ImportPtr : GetImports())
275       Объявляет — UObject* Import = ImportPtr.Get();
276       Вызывает check(Import)
277       Вызывает ResultData.Imports.Add(Import)
280     Записывает в ResultData.PreloadDependencies значение MoveTemp(GetPreloadDependencies())
283 Возвращает ResultData
```

<a id="sym-1247159"></a>

## FSaveContext::GetEditorOnlyObjectFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 286 · function

```
UE::SavePackageUtilities::EEditorOnlyObjectFlags FSaveContext::GetEditorOnlyObjectFlags() const
```

AST · строки 286–298

```
288 Объявляет — using namespace UE::SavePackageUtilities;
292 Объявляет — bool bApplyHasNonEditorOnlyReferences = GetTargetPlatform() == nullptr;
293 Возвращает EEditorOnlyObjectFlags::CheckRecursive | (bApplyHasNonEditorOnlyReferences ? EEditorOnlyObjectFlags::ApplyHasNonEditorOnlyReferences : EEditorOnlyObjectFlags::None)
```

<a id="sym-1247160"></a>

## FSaveContext::AddObjectToPostSaveSerialization

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 300 · function

```
void FSaveContext::AddObjectToPostSaveSerialization(UObject * Object)
```

Передаёт управление PostSaveObjectsToSerialize.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает PostSaveObjectsToSerialize.Add(Object)
```

<a id="sym-1247161"></a>

## FSaveContext::GetPostSaveObjectsToSerialize

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 305 · function

```
const TSet<UObject * > & FSaveContext::GetPostSaveObjectsToSerialize() const
```

Границы Ctags · строки 305–308

```
307 Возвращает PostSaveObjectsToSerialize
```

<a id="sym-1247162"></a>

## FSaveContext::SetupHarvestingRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 316 · function

```
void FSaveContext::SetupHarvestingRealms()
```

AST · строки 316–358

```
319 Вызывает HarvestedRealms.AddDefaulted((uint32)ESaveRealm::RealmCount)
322 Записывает в CurrentHarvestingRealm значение IsCooking() ? ESaveRealm::Game : ESaveRealm::Editor
325 Объявляет — static bool bAssetListGenerated = [](TArray<TSoftClassPtr<UObject>>& OutAssetList) { UE::ConfigAccessTracking::FIgnoreScope IgnoreScope; TArray<FString> AssetList; GConfig->GetArray(TEXT("CookSettings"), TEXT("AutomaticOptionalInclusionAssetType"), AssetList, GEditorIni); for (const FString& AssetType : AssetList) { TSoftClassPtr<UObject> SoftClassPath(AssetType); if (!SoftClassPath.IsNull()) { OutAssetList.Add(MoveTemp(SoftClassPath)); } else { UE_LOGF(LogSavePackage, Warning, "The asset type '%ls' found while building the allowlist for automatic optional data inclusion list is not a valid class path.", *AssetType); } } return true; }(AutomaticOptionalInclusionAssetTypeList);
346 Если (bAssetListGenerated && Asset)
349   Объявляет — UClass* AssetType = Cast<UClass>(Asset);
350   Записывает в AssetType значение AssetType ? AssetType : Asset->GetClass()
351   Объявляет — bool bAllowedClass = Algo::FindByPredicate(AutomaticOptionalInclusionAssetTypeList, [AssetType](const TSoftClassPtr<UObject>& InAssetClass) { const UClass* AssetClass = InAssetClass.Get(); return AssetClass && AssetType->IsChildOf(AssetClass); }) != nullptr;
356   Записывает в bIsSaveAutoOptional значение IsCooking() && IsSaveOptional() && bAllowedClass
```

<a id="sym-1247163"></a>

## FSaveContext::SetupHarvestingRealms::__anon044a8e700202

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 326 · function

```
FSaveContext::SetupHarvestingRealms::__anon044a8e700202(TArray<TSoftClassPtr<UObject>>& OutAssetList)
```

Лямбда AST · строки 326–344

```
325 Захват лямбды — []
327 Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreScope;
329 Объявляет — TArray<FString> AssetList;
330 Вызывает GConfig->GetArray(TEXT("CookSettings"), TEXT("AutomaticOptionalInclusionAssetType"), AssetList, GEditorIni)
331 Перебор — for (const FString& AssetType : AssetList)
333   Объявляет — TSoftClassPtr<UObject> SoftClassPath(AssetType);
334   Если (!SoftClassPath.IsNull())
336     Вызывает OutAssetList.Add(MoveTemp(SoftClassPath))
338   Иначе
340     Вызывает UE_LOGF(LogSavePackage, Warning, "The asset type '%ls' found while building the allowlist for automatic optional data inclusion list is not a valid class path.", *AssetType)
343 Возвращает true
```

<a id="sym-1247164"></a>

## FSaveContext::SetupHarvestingRealms::__anon044a8e700302

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 352 · function

```
FSaveContext::SetupHarvestingRealms::__anon044a8e700302(const TSoftClassPtr<UObject>& InAssetClass)
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [AssetType]
353 Объявляет — const UClass* AssetClass = InAssetClass.Get();
354 Возвращает AssetClass && AssetType->IsChildOf(AssetClass)
```

<a id="sym-1247165"></a>

## FSaveContext::GetExcludedObjectMarksForGameRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 360 · function

```
EObjectMark FSaveContext::GetExcludedObjectMarksForGameRealm(const ITargetPlatform * TargetPlatform)
```

AST · строки 360–370

```
362 Если (TargetPlatform)
364   Возвращает UE::SavePackageUtilities::GetExcludedObjectMarksForTargetPlatform(TargetPlatform)
366 Иначе
368   Возвращает static_cast<EObjectMark>(OBJECTMARK_NotForTargetPlatform | OBJECTMARK_EditorOnly)
```

<a id="sym-1247166"></a>

## FSaveContext::UpdateEditorRealmPackageBuildDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 372 · function

```
void FSaveContext::UpdateEditorRealmPackageBuildDependencies()
```

AST · строки 372–423

```
374 Объявляет — using namespace UE::Cook;
376 Вызывает PackageBuildDependencies.Empty()
379 Если (IsCooking())
381   Завершает вызов без значения
384 Ветка препроцессора — #if WITH_EDITOR
385   Перебор — for (const TPair<FName, TArray<FCookDependency>>& BuildResultPair : ObjectSaveContext.BuildResultDependencies)
390     Если (BuildResultPair.Key != UE::Cook::BuildResult::NAME_Load && BuildResultPair.Key != UE::Cook::BuildResult::NAME_Save)
392       Переходит к следующей итерации — continue;
394     Перебор — for (const UE::Cook::FCookDependency& CookDependency : BuildResultPair.Value)
396       Объявляет — FName PackageName = NAME_None;
397       Выбор ветви — switch (CookDependency.GetType())
399         Ветка ECookDependency::Package
399           Операция — [[fallthrough]];
400         Ветка ECookDependency::TransitiveBuild
401           Записывает в PackageName значение CookDependency.GetPackageName()
402           Выходит из ближайшего цикла или switch — break;
403         Ветка default
404           Выходит из ближайшего цикла или switch — break;
406       Если (PackageName.IsNone())
408         Переходит к следующей итерации — continue;
410       Вызывает PackageBuildDependencies.Add(PackageName)
413   Вызывает PackageBuildDependencies.Sort(FNameLexicalLess())
414   Вызывает PackageBuildDependencies.SetNum(Algo::Unique(PackageBuildDependencies))
416   Объявляет — FHarvestedRealm& HarvestedRealm = GetHarvestedRealm(ESaveRealm::Editor);
417   Объявляет — TSet<FNameEntryId>& NamesReferencedFromPackageHeader = HarvestedRealm.GetNamesReferencedFromPackageHeader();
418   Перебор — for (FName PackageBuildDependency : PackageBuildDependencies)
420     Вызывает NamesReferencedFromPackageHeader.Add(PackageBuildDependency.GetDisplayIndex())
```

<a id="sym-1247167"></a>

## FSaveContext::AddExportedClassesToDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 425 · function

```
void FSaveContext::AddExportedClassesToDependencies()
```

AST · строки 425–466

```
427 Ветка препроцессора — #if WITH_EDITOR
430   Объявляет — FName PackageName = GetPackage()->GetFName();
431   Объявляет — FAssetPackageData AssetPackageData;
432   Вызывает IAssetRegistryInterface::GetPtr()->TryGetAssetPackageData(PackageName, AssetPackageData)
435   Объявляет — const TSet<FTaggedExport>& ExportsSet = GetHarvestedRealm(ESaveRealm::Game).GetExports();
439   Объявляет — TStringBuilder<256> ClassPathName;
440   Объявляет — TSet<FName> ImportedClassesSet(AssetPackageData.ImportedClasses);
441   Объявляет — TSet<const UClass*> UniqueClassesToAdd;
442   Перебор — for (const FTaggedExport& Export : ExportsSet)
444     Объявляет — const UClass* ClassToExport = Export.Obj->GetClass();
446     Вызывает ClassPathName.Reset()
447     Вызывает ClassToExport->GetPathName(nullptr, ClassPathName)
448     Объявляет — bool AlreadyInEditorPackage = ImportedClassesSet.Find(FName(ClassPathName)) != nullptr;
449     Если (!AlreadyInEditorPackage)
451       Вызывает UniqueClassesToAdd.Add(ClassToExport)
456   Если (!UniqueClassesToAdd.IsEmpty())
458     Объявляет — TArray<UE::Cook::FCookDependency>& CookSaveDependencies = GetObjectSaveContext().BuildResultDependencies.FindOrAdd(UE::Cook::BuildResult::NAME_Save);
460     Перебор — for (const UClass* Class : UniqueClassesToAdd)
462       Вызывает CookSaveDependencies.Add(UE::Cook::FCookDependency::NativeClass(Class))
```

<a id="sym-1247168"></a>

## LexToString

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.cpp, строка 468 · function

```
const TCHAR * LexToString(ESaveableStatus Status)
```

AST · строки 468–485

```
470 Операция — static_assert(static_cast<int32>(ESaveableStatus::__Count) == 10);
471 Выбор ветви — switch (Status)
473   Ветка ESaveableStatus::Success
473     Возвращает TEXT("is saveable")
474   Ветка ESaveableStatus::PendingKill
474     Возвращает TEXT("is pendingkill")
475   Ветка ESaveableStatus::TransientFlag
475     Возвращает TEXT("is transient")
476   Ветка ESaveableStatus::TransientOverride
476     Возвращает TEXT("is Overriden as transient")
477   Ветка ESaveableStatus::AbstractClass
477     Возвращает TEXT("has a Class with CLASS_Abstract")
478   Ветка ESaveableStatus::DeprecatedClass
478     Возвращает TEXT("has a Class with CLASS_Deprecated")
479   Ветка ESaveableStatus::NewerVersionExistsClass
479     Возвращает TEXT("has a Class with CLASS_NewerVersionExists")
480   Ветка ESaveableStatus::OuterUnsaveable
480     Возвращает TEXT("has an unsaveable Outer")
481   Ветка ESaveableStatus::ClassUnsaveable
481     Возвращает TEXT("has an unsaveable Class")
482   Ветка ESaveableStatus::ExcludedByPlatform
482     Возвращает TEXT("is excluded by TargetPlatform")
483   Ветка default
483     Возвращает TEXT("Unknown")
```

<a id="sym-1247169"></a>

## FTaggedExport::FTaggedExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 52 · function

```
FTaggedExport::FTaggedExport()
```

AST · строки 52–57

```
53 Инициализирует — : Obj(nullptr) , bNotAlwaysLoadedForEditorGame(false) , bGeneratePublicHash(false) , bFromOptionalReference(false)
57 Пустое тело функции.
```

<a id="sym-1247170"></a>

## FTaggedExport::FTaggedExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 59 · function

```
FTaggedExport::FTaggedExport(TObjectPtr<UObject> InObj,bool bInNotAlwaysLoadedForEditorGame=true,bool bInFromOptionalReference=false)
```

AST · строки 59–64

```
60 Инициализирует — : Obj(InObj) , bNotAlwaysLoadedForEditorGame(bInNotAlwaysLoadedForEditorGame) , bGeneratePublicHash(false) , bFromOptionalReference(bInFromOptionalReference)
64 Пустое тело функции.
```

<a id="sym-1247171"></a>

## FTaggedExport::operator ==

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 66 · function

```
bool FTaggedExport::operator ==(const FTaggedExport & Other) const
```

Результат определяет оператор == для левого операнда Obj и правого операнда Other.Obj.

AST · строки 66–69

```
68 Возвращает Obj == Other.Obj
```

<a id="sym-1247172"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 72 · function

```
uint32 GetTypeHash(const FTaggedExport & Export)
```

Возвращает результат GetTypeHash с аргументами Export.Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает GetTypeHash(Export.Obj)
```

<a id="sym-1247173"></a>

## UE::SavePackageUtilities::FObjectStatus::FObjectStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 138 · function

```
UE::SavePackageUtilities::FObjectStatus::FObjectStatus()
```

AST · строки 138–144

```
139 Инициализирует — : bSaveOverrideForcedTransient(false) , bSaveableStatusValid(false), bEditorOnlyValid(false), bEditorOnly(false), bAttemptedExport(false) , bIsInSavePackageValid(false), bIsInSavePackage(false) , bDeclaredSaveBuildDependency(false)
143 Пустое тело функции.
```

<a id="sym-1247174"></a>

## UE::SavePackageUtilities::FObjectStatus::FObjectStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 145 · prototype

```
UE::SavePackageUtilities::FObjectStatus::FObjectStatus(const FObjectStatus &)
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1247175"></a>

## UE::SavePackageUtilities::FObjectStatus::FObjectStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 146 · prototype

```
UE::SavePackageUtilities::FObjectStatus::FObjectStatus(FObjectStatus &&)
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1247176"></a>

## UE::SavePackageUtilities::FObjectStatus::operator =

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 147 · prototype

```
FObjectStatus & UE::SavePackageUtilities::FObjectStatus::operator =(const FObjectStatus &)
```

Явное объявление · строки 147–147

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1247177"></a>

## UE::SavePackageUtilities::FObjectStatus::operator =

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 148 · prototype

```
FObjectStatus & UE::SavePackageUtilities::FObjectStatus::operator =(FObjectStatus &&)
```

Явное объявление · строки 148–148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1247178"></a>

## UE::SavePackageUtilities::FObjectStatus::HasTransientFlag

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 149 · function

```
bool UE::SavePackageUtilities::FObjectStatus::HasTransientFlag(const UObject * InObject)
```

AST · строки 149–153

```
151 Вызывает check(InObject)
152 Возвращает InObject->HasAnyFlags(RF_Transient)
```

<a id="sym-1247179"></a>

## UE::SavePackageUtilities::FObjectStatus::ClearSaveableStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 154 · function

```
void UE::SavePackageUtilities::FObjectStatus::ClearSaveableStatus()
```

AST · строки 154–159

```
156 Записывает в SaveableStatus значение ESaveableStatus::Success
157 Записывает в bSaveableStatusValid значение false
158 Записывает в SaveableStatusCulprit значение nullptr
```

<a id="sym-1247180"></a>

## UE::SavePackageUtilities::FObjectStatus::SetIsInSavePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 160 · function

```
void UE::SavePackageUtilities::FObjectStatus::SetIsInSavePackage(bool bInIsInSavePackage)
```

AST · строки 160–164

```
162 Записывает в bIsInSavePackageValid значение true
163 Записывает в bIsInSavePackage значение bInIsInSavePackage
```

<a id="sym-1247181"></a>

## UE::SavePackageUtilities::FObjectStatus::IsInSavePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 165 · function

```
TOptional<bool> UE::SavePackageUtilities::FObjectStatus::IsInSavePackage() const
```

AST · строки 165–168

```
167 Возвращает bIsInSavePackageValid ? TOptional<bool>(bIsInSavePackage) : TOptional<bool>()
```

<a id="sym-1247182"></a>

## UE::SavePackageUtilities::FObjectStatus::IsInSavePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 169 · function

```
bool UE::SavePackageUtilities::FObjectStatus::IsInSavePackage(TObjectPtr<UObject> InObject,UPackage * SavePackage)
```

AST · строки 169–176

```
171 Если (!bIsInSavePackageValid)
173   Вызывает SetIsInSavePackage(InObject.GetPackage() == SavePackage)
175 Возвращает bIsInSavePackage
```

<a id="sym-1247183"></a>

## FHarvestedRealm::~FHarvestedRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 197 · function

```
FHarvestedRealm::~FHarvestedRealm()
```

AST · строки 197–209

```
199 Вызывает CloseLinkerArchives()
201 Если (TempFilename.IsSet())
203   Вызывает IFileManager::Get().Delete(*TempFilename.GetValue())
205 Если (TextFormatTempFilename.IsSet())
207   Вызывает IFileManager::Get().Delete(*TextFormatTempFilename.GetValue())
```

<a id="sym-1247184"></a>

## FHarvestedRealm::AddDirectImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 211 · function

```
void FHarvestedRealm::AddDirectImport(TObjectPtr<UObject> InObject)
```

Передаёт управление DirectImports.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает DirectImports.Add(InObject)
```

<a id="sym-1247185"></a>

## FHarvestedRealm::AddImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 216 · function

```
void FHarvestedRealm::AddImport(TObjectPtr<UObject> InObject)
```

Передаёт управление Imports.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Imports.Add(InObject)
```

<a id="sym-1247186"></a>

## FHarvestedRealm::AddExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 221 · function

```
void FHarvestedRealm::AddExport(FTaggedExport InTagObj)
```

AST · строки 221–224

```
223 Вызывает Exports.Add(MoveTemp(InTagObj))
```

<a id="sym-1247187"></a>

## FHarvestedRealm::AddExcluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 226 · function

```
void FHarvestedRealm::AddExcluded(TObjectPtr<UObject> InObject)
```

Передаёт управление Excluded.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает Excluded.Add(InObject)
```

<a id="sym-1247188"></a>

## FHarvestedRealm::AddNotExcluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 231 · function

```
void FHarvestedRealm::AddNotExcluded(TObjectPtr<UObject> InObject)
```

Передаёт управление NotExcluded.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает NotExcluded.Add(InObject)
```

<a id="sym-1247189"></a>

## FHarvestedRealm::IsImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 236 · function

```
bool FHarvestedRealm::IsImport(TObjectPtr<UObject> InObject) const
```

Возвращает результат Imports.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает Imports.Contains(InObject)
```

<a id="sym-1247190"></a>

## FHarvestedRealm::IsExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 241 · function

```
bool FHarvestedRealm::IsExport(TObjectPtr<UObject> InObject) const
```

Возвращает результат Exports.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Exports.Contains(InObject)
```

<a id="sym-1247191"></a>

## FHarvestedRealm::IsIncluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 246 · function

```
bool FHarvestedRealm::IsIncluded(TObjectPtr<UObject> InObject) const
```

AST · строки 246–249

```
248 Возвращает IsImport(InObject) || IsExport(InObject)
```

<a id="sym-1247192"></a>

## FHarvestedRealm::IsExcluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 255 · function

```
bool FHarvestedRealm::IsExcluded(TObjectPtr<UObject> InObject) const
```

Возвращает результат Excluded.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает Excluded.Contains(InObject)
```

<a id="sym-1247193"></a>

## FHarvestedRealm::IsNotExcluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 260 · function

```
bool FHarvestedRealm::IsNotExcluded(TObjectPtr<UObject> InObject) const
```

Возвращает результат NotExcluded.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает NotExcluded.Contains(InObject)
```

<a id="sym-1247194"></a>

## FHarvestedRealm::AddCellImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 265 · function

```
void FHarvestedRealm::AddCellImport(Verse::VCell * InCell)
```

Передаёт управление CellImports.Add с аргументами InCell. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает CellImports.Add(InCell)
```

<a id="sym-1247195"></a>

## FHarvestedRealm::AddCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 270 · function

```
void FHarvestedRealm::AddCellExport(Verse::VCell * InCell)
```

Передаёт управление CellExports.Add с аргументами InCell. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает CellExports.Add(InCell)
```

<a id="sym-1247196"></a>

## FHarvestedRealm::IsCellImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 275 · function

```
bool FHarvestedRealm::IsCellImport(Verse::VCell * InCell) const
```

Возвращает результат CellImports.Contains с аргументами InCell. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает CellImports.Contains(InCell)
```

<a id="sym-1247197"></a>

## FHarvestedRealm::IsCellExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 280 · function

```
bool FHarvestedRealm::IsCellExport(Verse::VCell * InCell) const
```

Возвращает результат CellExports.Contains с аргументами InCell. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает CellExports.Contains(InCell)
```

<a id="sym-1247198"></a>

## FHarvestedRealm::IsCellIncluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 285 · function

```
bool FHarvestedRealm::IsCellIncluded(Verse::VCell * InCell) const
```

AST · строки 285–288

```
287 Возвращает IsCellImport(InCell) || IsCellExport(InCell)
```

<a id="sym-1247199"></a>

## FHarvestedRealm::GetExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 290 · function

```
TSet<FTaggedExport> & FHarvestedRealm::GetExports()
```

Границы Ctags · строки 290–293

```
292 Возвращает Exports
```

<a id="sym-1247200"></a>

## FHarvestedRealm::GetExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 295 · function

```
const TSet<FTaggedExport> & FHarvestedRealm::GetExports() const
```

Границы Ctags · строки 295–298

```
297 Возвращает Exports
```

<a id="sym-1247201"></a>

## FHarvestedRealm::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 300 · function

```
const TArray<UE::SavePackageUtilities::FPreloadDependency> & FHarvestedRealm::GetPreloadDependencies() const
```

Границы Ctags · строки 300–303

```
302 Возвращает PreloadDependencies
```

<a id="sym-1247202"></a>

## FHarvestedRealm::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 305 · function

```
TArray<UE::SavePackageUtilities::FPreloadDependency> & FHarvestedRealm::GetPreloadDependencies()
```

Границы Ctags · строки 305–308

```
307 Возвращает PreloadDependencies
```

<a id="sym-1247203"></a>

## FHarvestedRealm::GetDirectImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 310 · function

```
const TSet<TObjectPtr<UObject>> & FHarvestedRealm::GetDirectImports() const
```

Границы Ctags · строки 310–313

```
312 Возвращает DirectImports
```

<a id="sym-1247204"></a>

## FHarvestedRealm::GetImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 315 · function

```
const TSet<TObjectPtr<UObject>> & FHarvestedRealm::GetImports() const
```

Границы Ctags · строки 315–318

```
317 Возвращает Imports
```

<a id="sym-1247205"></a>

## FHarvestedRealm::GetCellExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 320 · function

```
const TSet<Verse::VCell * > & FHarvestedRealm::GetCellExports() const
```

Границы Ctags · строки 320–323

```
322 Возвращает CellExports
```

<a id="sym-1247206"></a>

## FHarvestedRealm::GetCellImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 325 · function

```
const TSet<Verse::VCell * > & FHarvestedRealm::GetCellImports() const
```

Границы Ctags · строки 325–328

```
327 Возвращает CellImports
```

<a id="sym-1247207"></a>

## FHarvestedRealm::GetSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 330 · function

```
const TSet<FName> & FHarvestedRealm::GetSoftPackageReferenceList() const
```

Границы Ctags · строки 330–333

```
332 Возвращает SoftPackageReferenceList
```

<a id="sym-1247208"></a>

## FHarvestedRealm::GetSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 335 · function

```
TSet<FName> & FHarvestedRealm::GetSoftPackageReferenceList()
```

Границы Ctags · строки 335–338

```
337 Возвращает SoftPackageReferenceList
```

<a id="sym-1247209"></a>

## FHarvestedRealm::GetUntrackedSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 340 · function

```
const TSet<FName> & FHarvestedRealm::GetUntrackedSoftPackageReferenceList() const
```

Границы Ctags · строки 340–343

```
342 Возвращает UntrackedSoftPackageReferenceList
```

<a id="sym-1247210"></a>

## FHarvestedRealm::GetUntrackedSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 345 · function

```
TSet<FName> & FHarvestedRealm::GetUntrackedSoftPackageReferenceList()
```

Границы Ctags · строки 345–348

```
347 Возвращает UntrackedSoftPackageReferenceList
```

<a id="sym-1247211"></a>

## FHarvestedRealm::GetSearchableNamesObjectMap

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 350 · function

```
const TMap<TObjectPtr<UObject>,TArray<FName>> & FHarvestedRealm::GetSearchableNamesObjectMap() const
```

Границы Ctags · строки 350–353

```
352 Возвращает SearchableNamesObjectMap
```

<a id="sym-1247212"></a>

## FHarvestedRealm::GetSearchableNamesObjectMap

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 355 · function

```
TMap<TObjectPtr<UObject>,TArray<FName>> & FHarvestedRealm::GetSearchableNamesObjectMap()
```

Границы Ctags · строки 355–358

```
357 Возвращает SearchableNamesObjectMap
```

<a id="sym-1247213"></a>

## FHarvestedRealm::GetNamesReferencedFromExportData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 360 · function

```
const TSet<FNameEntryId> & FHarvestedRealm::GetNamesReferencedFromExportData() const
```

Границы Ctags · строки 360–363

```
362 Возвращает NamesReferencedFromExportData
```

<a id="sym-1247214"></a>

## FHarvestedRealm::GetNamesReferencedFromExportData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 365 · function

```
TSet<FNameEntryId> & FHarvestedRealm::GetNamesReferencedFromExportData()
```

Границы Ctags · строки 365–368

```
367 Возвращает NamesReferencedFromExportData
```

<a id="sym-1247215"></a>

## FHarvestedRealm::GetNamesReferencedFromPackageHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 370 · function

```
const TSet<FNameEntryId> & FHarvestedRealm::GetNamesReferencedFromPackageHeader() const
```

Границы Ctags · строки 370–373

```
372 Возвращает NamesReferencedFromPackageHeader
```

<a id="sym-1247216"></a>

## FHarvestedRealm::GetNamesReferencedFromPackageHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 375 · function

```
TSet<FNameEntryId> & FHarvestedRealm::GetNamesReferencedFromPackageHeader()
```

Границы Ctags · строки 375–378

```
377 Возвращает NamesReferencedFromPackageHeader
```

<a id="sym-1247217"></a>

## FHarvestedRealm::GetSoftObjectPathList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 380 · function

```
const TSet<FSoftObjectPath> & FHarvestedRealm::GetSoftObjectPathList() const
```

Границы Ctags · строки 380–383

```
382 Возвращает SoftObjectPathList
```

<a id="sym-1247218"></a>

## FHarvestedRealm::GetSoftObjectPathList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 385 · function

```
TSet<FSoftObjectPath> & FHarvestedRealm::GetSoftObjectPathList()
```

Границы Ctags · строки 385–388

```
387 Возвращает SoftObjectPathList
```

<a id="sym-1247219"></a>

## FHarvestedRealm::GetObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 390 · function

```
const TMap<TObjectPtr<UObject>,TSet<TObjectPtr<UObject>>> & FHarvestedRealm::GetObjectDependencies() const
```

Границы Ctags · строки 390–393

```
392 Возвращает ExportObjectDependencies
```

<a id="sym-1247220"></a>

## FHarvestedRealm::GetObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 395 · function

```
TMap<TObjectPtr<UObject>,TSet<TObjectPtr<UObject>>> & FHarvestedRealm::GetObjectDependencies()
```

Границы Ctags · строки 395–398

```
397 Возвращает ExportObjectDependencies
```

<a id="sym-1247221"></a>

## FHarvestedRealm::GetNativeObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 400 · function

```
const TMap<TObjectPtr<UObject>,TSet<TObjectPtr<UObject>>> & FHarvestedRealm::GetNativeObjectDependencies() const
```

Границы Ctags · строки 400–403

```
402 Возвращает ExportNativeObjectDependencies
```

<a id="sym-1247222"></a>

## FHarvestedRealm::GetNativeObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 405 · function

```
TMap<TObjectPtr<UObject>,TSet<TObjectPtr<UObject>>> & FHarvestedRealm::GetNativeObjectDependencies()
```

Границы Ctags · строки 405–408

```
407 Возвращает ExportNativeObjectDependencies
```

<a id="sym-1247223"></a>

## FHarvestedRealm::GetCellDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 410 · function

```
const TMap<TObjectPtr<UObject>,TSet<Verse::VCell * >> & FHarvestedRealm::GetCellDependencies() const
```

Границы Ctags · строки 410–413

```
412 Возвращает ExportCellDependencies
```

<a id="sym-1247224"></a>

## FHarvestedRealm::GetCellDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 415 · function

```
TMap<TObjectPtr<UObject>,TSet<Verse::VCell * >> & FHarvestedRealm::GetCellDependencies()
```

Границы Ctags · строки 415–418

```
417 Возвращает ExportCellDependencies
```

<a id="sym-1247225"></a>

## FHarvestedRealm::GetCellObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 420 · function

```
const TMap<Verse::VCell *,TSet<TObjectPtr<UObject>>> & FHarvestedRealm::GetCellObjectDependencies() const
```

Границы Ctags · строки 420–423

```
422 Возвращает CellExportObjectDependencies
```

<a id="sym-1247226"></a>

## FHarvestedRealm::GetCellObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 425 · function

```
TMap<Verse::VCell *,TSet<TObjectPtr<UObject>>> & FHarvestedRealm::GetCellObjectDependencies()
```

Границы Ctags · строки 425–428

```
427 Возвращает CellExportObjectDependencies
```

<a id="sym-1247227"></a>

## FHarvestedRealm::GetCellCellDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 430 · function

```
const TMap<Verse::VCell *,TSet<Verse::VCell * >> & FHarvestedRealm::GetCellCellDependencies() const
```

Границы Ctags · строки 430–433

```
432 Возвращает CellExportCellDependencies
```

<a id="sym-1247228"></a>

## FHarvestedRealm::GetCellCellDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 435 · function

```
TMap<Verse::VCell *,TSet<Verse::VCell * >> & FHarvestedRealm::GetCellCellDependencies()
```

Границы Ctags · строки 435–438

```
437 Возвращает CellExportCellDependencies
```

<a id="sym-1247229"></a>

## FHarvestedRealm::NameExists

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 440 · function

```
bool FHarvestedRealm::NameExists(const FName & Name) const
```

AST · строки 440–448

```
446 Объявляет — const FNameEntryId DisplayId = Name.GetDisplayIndex();
447 Возвращает NamesReferencedFromExportData.Find(DisplayId) || NamesReferencedFromPackageHeader.Find(DisplayId)
```

<a id="sym-1247230"></a>

## FHarvestedRealm::GetLinker

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 450 · function

```
FLinkerSave * FHarvestedRealm::GetLinker() const
```

Возвращает результат Linker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает Linker.Get()
```

<a id="sym-1247231"></a>

## FHarvestedRealm::SetLinker

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 455 · function

```
void FHarvestedRealm::SetLinker(TPimplPtr<FLinkerSave> InLinker)
```

AST · строки 455–458

```
457 Записывает в Linker значение MoveTemp(InLinker)
```

<a id="sym-1247232"></a>

## FHarvestedRealm::CloseLinkerArchives

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 460 · function

```
bool FHarvestedRealm::CloseLinkerArchives()
```

AST · строки 460–471

```
462 Объявляет — bool bSuccess = true;
463 Если (Linker)
465   Записывает в bSuccess значение Linker->CloseAndDestroySaver()
467 Вызывает StructuredArchive.Reset()
468 Вызывает Formatter.Reset()
469 Вызывает TextFormatArchive.Reset()
470 Возвращает bSuccess
```

<a id="sym-1247233"></a>

## FHarvestedRealm::GetTextFormatArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 473 · function

```
FArchive * FHarvestedRealm::GetTextFormatArchive() const
```

Возвращает результат TextFormatArchive.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает TextFormatArchive.Get()
```

<a id="sym-1247234"></a>

## FHarvestedRealm::SetTextFormatArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 478 · function

```
void FHarvestedRealm::SetTextFormatArchive(TUniquePtr<FArchive> InTextArchive)
```

AST · строки 478–481

```
480 Записывает в TextFormatArchive значение MoveTemp(InTextArchive)
```

<a id="sym-1247235"></a>

## FHarvestedRealm::GetFormatter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 483 · function

```
FArchiveFormatterType * FHarvestedRealm::GetFormatter() const
```

Возвращает результат Formatter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает Formatter.Get()
```

<a id="sym-1247236"></a>

## FHarvestedRealm::SetFormatter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 488 · function

```
void FHarvestedRealm::SetFormatter(TUniquePtr<FArchiveFormatterType> InFormatter)
```

AST · строки 488–491

```
490 Записывает в Formatter значение MoveTemp(InFormatter)
```

<a id="sym-1247237"></a>

## FHarvestedRealm::GetStructuredArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 493 · function

```
FStructuredArchive * FHarvestedRealm::GetStructuredArchive() const
```

Возвращает результат StructuredArchive.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает StructuredArchive.Get()
```

<a id="sym-1247238"></a>

## FHarvestedRealm::SetStructuredArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 498 · function

```
void FHarvestedRealm::SetStructuredArchive(TUniquePtr<FStructuredArchive> InArchive)
```

AST · строки 498–501

```
500 Записывает в StructuredArchive значение MoveTemp(InArchive)
```

<a id="sym-1247239"></a>

## FHarvestedRealm::GetTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 503 · function

```
const TOptional<FString> & FHarvestedRealm::GetTempFilename() const
```

Границы Ctags · строки 503–506

```
505 Возвращает TempFilename
```

<a id="sym-1247240"></a>

## FHarvestedRealm::SetTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 508 · function

```
void FHarvestedRealm::SetTempFilename(TOptional<FString> InTemp)
```

AST · строки 508–511

```
510 Записывает в TempFilename значение MoveTemp(InTemp)
```

<a id="sym-1247241"></a>

## FHarvestedRealm::GetTextFormatTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 513 · function

```
const TOptional<FString> & FHarvestedRealm::GetTextFormatTempFilename() const
```

Границы Ctags · строки 513–516

```
515 Возвращает TextFormatTempFilename
```

<a id="sym-1247242"></a>

## FHarvestedRealm::SetTextFormatTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 518 · function

```
void FHarvestedRealm::SetTextFormatTempFilename(TOptional<FString> InTemp)
```

AST · строки 518–521

```
520 Записывает в TextFormatTempFilename значение MoveTemp(InTemp)
```

<a id="sym-1247243"></a>

## FSaveContext::FSetSaveRealmToSaveScope::FSetSaveRealmToSaveScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 592 · function

```
FSaveContext::FSetSaveRealmToSaveScope::FSetSaveRealmToSaveScope(FSaveContext & InContext,ESaveRealm InHarvestingRealm)
```

AST · строки 592–597

```
593 Инициализирует — : Context(InContext) , PreviousHarvestingRealm(InContext.CurrentHarvestingRealm)
596 Записывает в Context.CurrentHarvestingRealm значение InHarvestingRealm
```

<a id="sym-1247244"></a>

## FSaveContext::FSetSaveRealmToSaveScope::~FSetSaveRealmToSaveScope

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 599 · function

```
FSaveContext::FSetSaveRealmToSaveScope::~FSetSaveRealmToSaveScope()
```

Выполняет присваивание Context.CurrentHarvestingRealm из PreviousHarvestingRealm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 599–602

```
601 Записывает в Context.CurrentHarvestingRealm значение PreviousHarvestingRealm
```

<a id="sym-1247245"></a>

## FSaveContext::FSaveContext

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 610 · function

```
FSaveContext::FSaveContext(UPackage * InPackage,UObject * InAsset,const TCHAR * InFilename,const FSavePackageArgs & InSaveArgs)
```

AST · строки 610–684

```
611 Инициализирует — : Package(InPackage) , Asset(InAsset) , Filename(InFilename) , SaveArgs(InSaveArgs) , PackageWriter(InSaveArgs.SavePackageContext ? InSaveArgs.SavePackageContext->PackageWriter : nullptr) , ObjectSavePackageSerializeContext(ObjectSaveContext) , ArchiveSavePackageData(ObjectSavePackageSerializeContext, nullptr, nullptr) , GameRealmExcludedObjectMarks(GetExcludedObjectMarksForGameRealm(SaveArgs.GetTargetPlatform()))
621 Вызывает check(InPackage)
622 Вызывает check(InFilename)
624 Вызывает check(!IsCooking() || WITH_EDITOR)
625 Вызывает checkf(!IsCooking() || PackageWriter, TEXT("Cook saves require an IPackageWriter"))
628 Записывает в InitialPackageFlags значение Package->GetPackageFlags()
630 Записывает в SaveArgs.TopLevelFlags значение UE::SavePackageUtilities::NormalizeTopLevelFlags(SaveArgs.TopLevelFlags, IsCooking())
631 Если (PackageWriter)
633   Записывает в bIgnoreHeaderDiffs значение SaveArgs.SavePackageContext->PackageWriterCapabilities.bIgnoreHeaderDiffs
637 Если (Asset == nullptr)
639   Записывает в Asset значение InPackage->FindAssetInPackage()
642 Записывает в TargetPackagePath значение FPackagePath::FromLocalPath(InFilename)
643 Если (TargetPackagePath.GetHeaderExtension() == EPackageExtension::Unspecified)
645   Вызывает TargetPackagePath.SetHeaderExtension(EPackageExtension::EmptyString)
648 Записывает в bCanUseUnversionedPropertySerialization значение CanUseUnversionedPropertySerialization(SaveArgs.GetTargetPlatform())
649 Записывает в bTextFormat значение FString(Filename).EndsWith(FPackageName::GetTextAssetPackageExtension()) || FString(Filename).EndsWith(FPackageName::GetTextMapPackageExtension())
650 Объявляет — static const IConsoleVariable* ProcessPrestreamingRequests = IConsoleManager::Get().FindConsoleVariable(TEXT("s.ProcessPrestreamingRequests"));
651 Если (ProcessPrestreamingRequests)
653   Записывает в bIsProcessingPrestreamPackages значение ProcessPrestreamingRequests->GetInt() > 0
655 Объявляет — static const IConsoleVariable* FixupStandaloneFlags = IConsoleManager::Get().FindConsoleVariable(TEXT("save.FixupStandaloneFlags"));
656 Если (FixupStandaloneFlags)
658   Записывает в bIsFixupStandaloneFlags значение FixupStandaloneFlags->GetInt() != 0
661 Вызывает ObjectSaveContext.Set(InPackage, GetTargetPlatform(), TargetPackagePath, SaveArgs.SaveFlags)
662 Если (SaveArgs.ArchiveCookData)
664   Записывает в ObjectSaveContext.CookType значение SaveArgs.ArchiveCookData->CookContext.GetCookType()
665   Записывает в ObjectSaveContext.CookingDLC значение SaveArgs.ArchiveCookData->CookContext.GetCookingDLC()
666   Ветка препроцессора — #if WITH_EDITOR
667     Записывает в ObjectSaveContext.CookInfo значение SaveArgs.ArchiveCookData->CookContext.GetCookInfo()
670 Записывает в ArchiveSavePackageData.TargetPlatform значение ObjectSaveContext.TargetPlatform
671 Записывает в ArchiveSavePackageData.CookContext значение SaveArgs.ArchiveCookData ? &SaveArgs.ArchiveCookData->CookContext : nullptr
672 Если (SaveArgs.InOutSaveOverrides)
674   Записывает в ObjectSaveContext.SaveOverrides значение MoveTemp(*SaveArgs.InOutSaveOverrides)
676 Записывает в ObjectSaveContext.PackageWriter значение PackageWriter
677 Если (PackageWriter)
679   Записывает в ObjectSaveContext.bDeterminismDebug значение SaveArgs.SavePackageContext->PackageWriterCapabilities.bDeterminismDebug
683 Вызывает SetupHarvestingRealms()
```

<a id="sym-1247246"></a>

## FSaveContext::~FSaveContext

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 686 · function

```
FSaveContext::~FSaveContext()
```

AST · строки 686–699

```
688 Если (bPostSaveRootRequired && Asset)
690   Вызывает UE::SavePackageUtilities::CallPostSaveRoot(Asset, ObjectSaveContext, bNeedPreSaveCleanup)
695 Если (SaveArgs.InOutSaveOverrides)
697   Записывает в *SaveArgs.InOutSaveOverrides значение MoveTemp(ObjectSaveContext.SaveOverrides)
```

<a id="sym-1247247"></a>

## FSaveContext::GetInitialPackageFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 701 · function

```
uint32 FSaveContext::GetInitialPackageFlags() const
```

AST · строки 701–704

```
703 Возвращает InitialPackageFlags
```

<a id="sym-1247248"></a>

## FSaveContext::GetSaveArgs

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 706 · function

```
const FSavePackageArgs & FSaveContext::GetSaveArgs() const
```

Границы Ctags · строки 706–709

```
708 Возвращает SaveArgs
```

<a id="sym-1247249"></a>

## FSaveContext::GetArchiveSavePackageData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 711 · function

```
FArchiveSavePackageData & FSaveContext::GetArchiveSavePackageData()
```

Границы Ctags · строки 711–714

```
713 Возвращает ArchiveSavePackageData
```

<a id="sym-1247250"></a>

## FSaveContext::GetTargetPlatform

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 716 · function

```
const ITargetPlatform * FSaveContext::GetTargetPlatform() const
```

Возвращает результат SaveArgs.GetTargetPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–719

```
718 Возвращает SaveArgs.GetTargetPlatform()
```

<a id="sym-1247251"></a>

## FSaveContext::GetPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 721 · function

```
UPackage * FSaveContext::GetPackage() const
```

AST · строки 721–724

```
723 Возвращает Package
```

<a id="sym-1247252"></a>

## FSaveContext::GetAsset

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 726 · function

```
UObject * FSaveContext::GetAsset() const
```

AST · строки 726–729

```
728 Возвращает Asset
```

<a id="sym-1247253"></a>

## FSaveContext::GetFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 731 · function

```
const TCHAR * FSaveContext::GetFilename() const
```

AST · строки 731–734

```
733 Возвращает Filename
```

<a id="sym-1247254"></a>

## FSaveContext::GetTargetPackagePath

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 736 · function

```
const FPackagePath & FSaveContext::GetTargetPackagePath() const
```

Границы Ctags · строки 736–739

```
738 Возвращает TargetPackagePath
```

<a id="sym-1247255"></a>

## FSaveContext::GetExcludedObjectMarks

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 741 · function

```
EObjectMark FSaveContext::GetExcludedObjectMarks(ESaveRealm HarvestingRealm) const
```

AST · строки 741–756

```
743 Выбор ветви — switch (HarvestingRealm)
745   Ветка ESaveRealm::Optional
747     Возвращает (EObjectMark)(GameRealmExcludedObjectMarks & ~(EObjectMark::OBJECTMARK_EditorOnly | EObjectMark::OBJECTMARK_NotForTargetPlatform | EObjectMark::OBJECTMARK_NotForClient | EObjectMark::OBJECTMARK_NotForServer))
748   Ветка ESaveRealm::Game
749     Возвращает GameRealmExcludedObjectMarks
750   Ветка ESaveRealm::Editor
751     Возвращает EObjectMark::OBJECTMARK_NOMARKS
752   Ветка default
753     Вызывает checkNoEntry()
754     Возвращает EObjectMark::OBJECTMARK_NOMARKS
```

<a id="sym-1247256"></a>

## FSaveContext::GetTopLevelFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 758 · function

```
EObjectFlags FSaveContext::GetTopLevelFlags() const
```

AST · строки 758–761

```
760 Возвращает SaveArgs.TopLevelFlags
```

<a id="sym-1247257"></a>

## FSaveContext::IsUsingSlowTask

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 763 · function

```
bool FSaveContext::IsUsingSlowTask() const
```

AST · строки 763–766

```
765 Возвращает SaveArgs.bSlowTask
```

<a id="sym-1247258"></a>

## FSaveContext::GetError

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 768 · function

```
FOutputDevice * FSaveContext::GetError() const
```

AST · строки 768–771

```
770 Возвращает SaveArgs.Error
```

<a id="sym-1247259"></a>

## FSaveContext::GetFinalTimestamp

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 773 · function

```
const FDateTime & FSaveContext::GetFinalTimestamp() const
```

Границы Ctags · строки 773–776

```
775 Возвращает SaveArgs.FinalTimeStamp
```

<a id="sym-1247260"></a>

## FSaveContext::GetSavePackageContext

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 778 · function

```
FSavePackageContext * FSaveContext::GetSavePackageContext() const
```

AST · строки 778–781

```
780 Возвращает SaveArgs.SavePackageContext
```

<a id="sym-1247261"></a>

## FSaveContext::IsCooking

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 783 · function

```
bool FSaveContext::IsCooking() const
```

Возвращает результат SaveArgs.IsCooking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает SaveArgs.IsCooking()
```

<a id="sym-1247262"></a>

## FSaveContext::IsProceduralSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 788 · function

```
bool FSaveContext::IsProceduralSave() const
```

AST · строки 788–791

```
790 Возвращает ObjectSaveContext.bProceduralSave
```

<a id="sym-1247263"></a>

## FSaveContext::IsUpdatingLoadedPath

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 793 · function

```
bool FSaveContext::IsUpdatingLoadedPath() const
```

AST · строки 793–796

```
795 Возвращает ObjectSaveContext.bUpdatingLoadedPath
```

<a id="sym-1247264"></a>

## FSaveContext::IsFilterEditorOnly

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 798 · function

```
bool FSaveContext::IsFilterEditorOnly() const
```

Возвращает результат Package->HasAnyPackageFlags с аргументами PKG_FilterEditorOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает Package->HasAnyPackageFlags(PKG_FilterEditorOnly)
```

<a id="sym-1247265"></a>

## FSaveContext::IsStripEditorOnly

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 803 · function

```
bool FSaveContext::IsStripEditorOnly() const
```

AST · строки 803–806

```
805 Возвращает !(SaveArgs.SaveFlags & ESaveFlags::SAVE_KeepEditorOnlyCookedPackages)
```

<a id="sym-1247266"></a>

## FSaveContext::IsForceByteSwapping

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 808 · function

```
bool FSaveContext::IsForceByteSwapping() const
```

AST · строки 808–811

```
810 Возвращает SaveArgs.bForceByteSwapping
```

<a id="sym-1247267"></a>

## FSaveContext::IsWarningLongFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 813 · function

```
bool FSaveContext::IsWarningLongFilename() const
```

AST · строки 813–816

```
815 Возвращает SaveArgs.bWarnOfLongFilename
```

<a id="sym-1247268"></a>

## FSaveContext::IsTextFormat

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 818 · function

```
bool FSaveContext::IsTextFormat() const
```

AST · строки 818–821

```
820 Возвращает bTextFormat
```

<a id="sym-1247269"></a>

## FSaveContext::IsFromAutoSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 823 · function

```
bool FSaveContext::IsFromAutoSave() const
```

AST · строки 823–826

```
825 Возвращает !!(SaveArgs.SaveFlags & SAVE_FromAutosave)
```

<a id="sym-1247270"></a>

## FSaveContext::IsSaveToMemory

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 828 · function

```
bool FSaveContext::IsSaveToMemory() const
```

AST · строки 828–831

```
830 Возвращает !!(SaveArgs.SaveFlags & SAVE_Async) || PackageWriter
```

<a id="sym-1247271"></a>

## FSaveContext::IsGenerateSaveError

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 833 · function

```
bool FSaveContext::IsGenerateSaveError() const
```

AST · строки 833–836

```
835 Возвращает !(SaveArgs.SaveFlags & SAVE_NoError)
```

<a id="sym-1247272"></a>

## FSaveContext::IsKeepDirty

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 838 · function

```
bool FSaveContext::IsKeepDirty() const
```

AST · строки 838–841

```
840 Возвращает !!(SaveArgs.SaveFlags & SAVE_KeepDirty)
```

<a id="sym-1247273"></a>

## FSaveContext::IsSaveUnversionedNative

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 843 · function

```
bool FSaveContext::IsSaveUnversionedNative() const
```

AST · строки 843–846

```
845 Возвращает !!(SaveArgs.SaveFlags & SAVE_Unversioned_Native)
```

<a id="sym-1247274"></a>

## FSaveContext::IsSaveUnversionedProperties

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 848 · function

```
bool FSaveContext::IsSaveUnversionedProperties() const
```

AST · строки 848–851

```
850 Возвращает !!(SaveArgs.SaveFlags & SAVE_Unversioned_Properties) && bCanUseUnversionedPropertySerialization
```

<a id="sym-1247275"></a>

## FSaveContext::IsSaveOptional

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 853 · function

```
bool FSaveContext::IsSaveOptional() const
```

AST · строки 853–856

```
855 Возвращает !!(SaveArgs.SaveFlags & SAVE_Optional)
```

<a id="sym-1247276"></a>

## FSaveContext::IsSaveAutoOptional

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 858 · function

```
bool FSaveContext::IsSaveAutoOptional() const
```

AST · строки 858–861

```
860 Возвращает bIsSaveAutoOptional
```

<a id="sym-1247277"></a>

## FSaveContext::IsConcurrent

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 863 · function

```
bool FSaveContext::IsConcurrent() const
```

AST · строки 863–866

```
865 Возвращает !!(SaveArgs.SaveFlags & SAVE_Concurrent)
```

<a id="sym-1247278"></a>

## FSaveContext::IsIgnoringHeaderDiff

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 868 · function

```
bool FSaveContext::IsIgnoringHeaderDiff() const
```

AST · строки 868–871

```
870 Возвращает bIgnoreHeaderDiffs
```

<a id="sym-1247279"></a>

## FSaveContext::IsProcessingPrestreamingRequests

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 873 · function

```
bool FSaveContext::IsProcessingPrestreamingRequests() const
```

AST · строки 873–876

```
875 Возвращает bIsProcessingPrestreamPackages
```

<a id="sym-1247280"></a>

## FSaveContext::IsFixupStandaloneFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 878 · function

```
bool FSaveContext::IsFixupStandaloneFlags() const
```

AST · строки 878–881

```
880 Возвращает bIsFixupStandaloneFlags
```

<a id="sym-1247281"></a>

## FSaveContext::ShouldRehydratePayloads

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 883 · function

```
bool FSaveContext::ShouldRehydratePayloads() const
```

AST · строки 883–886

```
885 Возвращает (SaveArgs.SaveFlags & ESaveFlags::SAVE_RehydratePayloads) != 0
```

<a id="sym-1247282"></a>

## FSaveContext::ShouldKeepPersistentGUID

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 888 · function

```
bool FSaveContext::ShouldKeepPersistentGUID() const
```

AST · строки 888–891

```
890 Возвращает IsProceduralSave() || IsFromAutoSave() || (SaveArgs.SaveFlags & ESaveFlags::SAVE_KeepPersistentGUID) != 0
```

<a id="sym-1247283"></a>

## FSaveContext::GetPostSaveRootRequired

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 893 · function

```
bool FSaveContext::GetPostSaveRootRequired() const
```

AST · строки 893–896

```
895 Возвращает bPostSaveRootRequired
```

<a id="sym-1247284"></a>

## FSaveContext::SetPostSaveRootRequired

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 898 · function

```
void FSaveContext::SetPostSaveRootRequired(bool bInPostSaveRootRequired)
```

Выполняет присваивание bPostSaveRootRequired из bInPostSaveRootRequired. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 898–901

```
900 Записывает в bPostSaveRootRequired значение bInPostSaveRootRequired
```

<a id="sym-1247285"></a>

## FSaveContext::GetPreSaveCleanup

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 903 · function

```
bool FSaveContext::GetPreSaveCleanup() const
```

AST · строки 903–906

```
905 Возвращает bNeedPreSaveCleanup
```

<a id="sym-1247286"></a>

## FSaveContext::SetPreSaveCleanup

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 908 · function

```
void FSaveContext::SetPreSaveCleanup(bool bInNeedPreSaveCleanup)
```

Выполняет присваивание bNeedPreSaveCleanup из bInNeedPreSaveCleanup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 908–911

```
910 Записывает в bNeedPreSaveCleanup значение bInNeedPreSaveCleanup
```

<a id="sym-1247287"></a>

## FSaveContext::IsStubRequested

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 913 · function

```
bool FSaveContext::IsStubRequested() const
```

AST · строки 913–916

```
915 Возвращает bGenerateFileStub
```

<a id="sym-1247288"></a>

## FSaveContext::RequestStubFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 918 · function

```
void FSaveContext::RequestStubFile()
```

Выполняет присваивание bGenerateFileStub из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 918–921

```
920 Записывает в bGenerateFileStub значение true
```

<a id="sym-1247289"></a>

## FSaveContext::GetCurrentHarvestingRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 923 · function

```
ESaveRealm FSaveContext::GetCurrentHarvestingRealm() const
```

AST · строки 923–926

```
925 Возвращает CurrentHarvestingRealm
```

<a id="sym-1247290"></a>

## FSaveContext::GetHarvestedRealmsToSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 929 · prototype

```
TArray<ESaveRealm> FSaveContext::GetHarvestedRealmsToSave()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247151)

Комментарий исходника

```
Returns which save context should be saved.
```

<a id="sym-1247291"></a>

## FSaveContext::ResolveForSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 937 · prototype

```
UObject * FSaveContext::ResolveForSave(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & Status)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247155)

Комментарий исходника

```
Resolve a TObjectPtr into a raw UObject* for use during SavePackage. If the object is an import,
this function avoids the normal automatic behavior of marking the object's package as a generic build
dependency, and instead manually records a dependency on the PackageAndClass cook result projection,
which are the only dependencies necessary for generic saving of imports.
```

<a id="sym-1247292"></a>

## FSaveContext::IsTransient

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 939 · prototype

```
bool FSaveContext::IsTransient(TObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247156)

<a id="sym-1247293"></a>

## FSaveContext::IsTransient

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 940 · prototype

```
bool FSaveContext::IsTransient(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247157)

<a id="sym-1247294"></a>

## FSaveContext::IsUnsaveable

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 941 · prototype

```
bool FSaveContext::IsUnsaveable(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus,bool bEmitWarning=true)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247152)

<a id="sym-1247295"></a>

## FSaveContext::UpdateSaveableStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 943 · prototype

```
void FSaveContext::UpdateSaveableStatus(TObjectPtr<UObject> InObject,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247153)

<a id="sym-1247296"></a>

## FSaveContext::GetCachedObjectStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 944 · function

```
UE::SavePackageUtilities::FObjectStatus & FSaveContext::GetCachedObjectStatus(TObjectPtr<UObject> InObject)
```

Границы Ctags · строки 944–953

```
946 Объявляет — using namespace UE::SavePackageUtilities;
947 Объявляет — TUniquePtr<FObjectStatus>& ObjectStatus = ObjectStatusCache.FindOrAdd(InObject);
948 Если (!ObjectStatus)
950   Записывает в ObjectStatus значение MakeUnique<FObjectStatus>()
952 Возвращает *ObjectStatus
```

<a id="sym-1247297"></a>

## FSaveContext::FindCachedObjectStatus

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 955 · function

```
UE::SavePackageUtilities::FObjectStatus * FSaveContext::FindCachedObjectStatus(TObjectPtr<const UObject> InObject) const
```

AST · строки 955–963

```
957 Объявляет — using namespace UE::SavePackageUtilities;
958 Если (const TUniquePtr<FObjectStatus>* ObjectStatus = ObjectStatusCache.Find(InObject))
960   Возвращает ObjectStatus->Get()
962 Возвращает nullptr
```

<a id="sym-1247298"></a>

## FSaveContext::RecordIllegalReference

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 965 · function

```
void FSaveContext::RecordIllegalReference(UObject * InFrom,UObject * InTo,EIllegalRefReason InReason,FString && InOptionalReasonText=FString ())
```

AST · строки 965–968

```
967 Вызывает HarvestedIllegalReferences.Add({ InFrom, InTo, InReason, MoveTemp(InOptionalReasonText) })
```

<a id="sym-1247299"></a>

## FSaveContext::GetIllegalReferences

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 970 · function

```
const TArray<FIllegalReference> & FSaveContext::GetIllegalReferences() const
```

Границы Ctags · строки 970–973

```
972 Возвращает HarvestedIllegalReferences
```

<a id="sym-1247300"></a>

## FSaveContext::AddImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 975 · function

```
void FSaveContext::AddImport(UObject * InObject)
```

AST · строки 975–978

```
977 Вызывает GetHarvestedRealm().AddImport(InObject)
```

<a id="sym-1247301"></a>

## FSaveContext::AddDirectImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 980 · function

```
void FSaveContext::AddDirectImport(UObject * InObject)
```

AST · строки 980–983

```
982 Вызывает GetHarvestedRealm().AddDirectImport(InObject)
```

<a id="sym-1247302"></a>

## FSaveContext::AddExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 985 · function

```
void FSaveContext::AddExport(FTaggedExport InTagObj)
```

AST · строки 985–988

```
987 Вызывает GetHarvestedRealm().AddExport(MoveTemp(InTagObj))
```

<a id="sym-1247303"></a>

## FSaveContext::AddExcluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 990 · function

```
void FSaveContext::AddExcluded(UObject * InObject)
```

AST · строки 990–993

```
992 Вызывает GetHarvestedRealm().AddExcluded(InObject)
```

<a id="sym-1247304"></a>

## FSaveContext::IsImport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 995 · function

```
bool FSaveContext::IsImport(UObject * InObject) const
```

AST · строки 995–998

```
997 Возвращает GetHarvestedRealm().IsImport(InObject)
```

<a id="sym-1247305"></a>

## FSaveContext::IsExport

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1000 · function

```
bool FSaveContext::IsExport(UObject * InObject) const
```

AST · строки 1000–1003

```
1002 Возвращает GetHarvestedRealm().IsExport(InObject)
```

<a id="sym-1247306"></a>

## FSaveContext::IsIncluded

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1005 · function

```
bool FSaveContext::IsIncluded(TObjectPtr<UObject> InObject) const
```

AST · строки 1005–1008

```
1007 Возвращает GetHarvestedRealm().IsIncluded(InObject)
```

<a id="sym-1247307"></a>

## FSaveContext::GetExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1010 · function

```
TSet<FTaggedExport> & FSaveContext::GetExports()
```

Границы Ctags · строки 1010–1013

```
1012 Возвращает GetHarvestedRealm().GetExports()
```

<a id="sym-1247308"></a>

## FSaveContext::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1015 · function

```
TArray<UE::SavePackageUtilities::FPreloadDependency> & FSaveContext::GetPreloadDependencies()
```

Границы Ctags · строки 1015–1018

```
1017 Возвращает GetHarvestedRealm().GetPreloadDependencies()
```

<a id="sym-1247309"></a>

## FSaveContext::GetImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1020 · function

```
const TSet<TObjectPtr<UObject>> & FSaveContext::GetImports() const
```

Границы Ctags · строки 1020–1023

```
1022 Возвращает GetHarvestedRealm().GetImports()
```

<a id="sym-1247310"></a>

## FSaveContext::GetDirectImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1025 · function

```
const TSet<TObjectPtr<UObject>> & FSaveContext::GetDirectImports() const
```

Границы Ctags · строки 1025–1028

```
1027 Возвращает GetHarvestedRealm().GetDirectImports()
```

<a id="sym-1247311"></a>

## FSaveContext::GetImportsUsedInGame

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1030 · function

```
const TSet<TObjectPtr<UObject>> & FSaveContext::GetImportsUsedInGame() const
```

Границы Ctags · строки 1030–1033

```
1032 Возвращает GetHarvestedRealm(ESaveRealm::Game).GetImports()
```

<a id="sym-1247312"></a>

## FSaveContext::GetCellExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1035 · function

```
const TSet<Verse::VCell * > & FSaveContext::GetCellExports() const
```

Границы Ctags · строки 1035–1038

```
1037 Возвращает GetHarvestedRealm().GetCellExports()
```

<a id="sym-1247313"></a>

## FSaveContext::GetCellImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1040 · function

```
const TSet<Verse::VCell * > & FSaveContext::GetCellImports() const
```

Границы Ctags · строки 1040–1043

```
1042 Возвращает GetHarvestedRealm().GetCellImports()
```

<a id="sym-1247314"></a>

## FSaveContext::GetSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1045 · function

```
const TSet<FName> & FSaveContext::GetSoftPackageReferenceList() const
```

Границы Ctags · строки 1045–1048

```
1047 Возвращает GetHarvestedRealm().GetSoftPackageReferenceList()
```

<a id="sym-1247315"></a>

## FSaveContext::GetSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1050 · function

```
TSet<FName> & FSaveContext::GetSoftPackageReferenceList()
```

Границы Ctags · строки 1050–1053

```
1052 Возвращает GetHarvestedRealm().GetSoftPackageReferenceList()
```

<a id="sym-1247316"></a>

## FSaveContext::GetSoftPackagesUsedInGame

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1055 · function

```
const TSet<FName> & FSaveContext::GetSoftPackagesUsedInGame() const
```

Границы Ctags · строки 1055–1058

```
1057 Возвращает GetHarvestedRealm(ESaveRealm::Game).GetSoftPackageReferenceList()
```

<a id="sym-1247317"></a>

## FSaveContext::GetSoftPackagesUsedInGame

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1060 · function

```
TSet<FName> & FSaveContext::GetSoftPackagesUsedInGame()
```

Границы Ctags · строки 1060–1063

```
1062 Возвращает GetHarvestedRealm(ESaveRealm::Game).GetSoftPackageReferenceList()
```

<a id="sym-1247318"></a>

## FSaveContext::GetUntrackedSoftPackageReferenceList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1065 · function

```
const TSet<FName> & FSaveContext::GetUntrackedSoftPackageReferenceList() const
```

Границы Ctags · строки 1065–1068

```
1067 Возвращает GetHarvestedRealm().GetUntrackedSoftPackageReferenceList()
```

<a id="sym-1247319"></a>

## FSaveContext::GetPackageBuildDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1070 · function

```
const TArray<FName> & FSaveContext::GetPackageBuildDependencies(ESaveRealm SaveRealm=ESaveRealm::None)
```

Границы Ctags · строки 1070–1078

```
1072 Записывает в SaveRealm значение (SaveRealm == ESaveRealm::None) ? GetCurrentHarvestingRealm() : SaveRealm
1073 Если (SaveRealm == ESaveRealm::Editor)
1075   Возвращает PackageBuildDependencies
1077 Возвращает EmptyList
```

<a id="sym-1247320"></a>

## FSaveContext::UpdateEditorRealmPackageBuildDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1092 · prototype

```
void FSaveContext::UpdateEditorRealmPackageBuildDependencies()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247166)

Комментарий исходника

```
We copy manually-declared CookBuildDependencies from native class OnCookEvent functions into the AssetRegistry
dependencies recorded for the editor save of a package. These build dependencies are used for the management
database created by the AssetManager (UpdateManagementDatabase) that assigns chunks from PrimaryAssets out to
all of the Assets that each PrimaryAsset depends on. We need to include CookBuildDependencies in that graph
traversal because we can have some editoronly references that are read during cook to put data into the cooked
version of the package that references them. We also use editoronly references to hide references that are used
in game, but only on some platforms. To follow those references during the AssetManager's graph traversal, we
need to report them in some other way than as used-in-game dependencies (because used-in-game dependencies
would incorrectly mark them as used-in-game for all platforms). We implement that with build dependencies.
See FMaterialOverrideNanite for an example of editor-only dependencies that are used-in-game on some platforms.
```

<a id="sym-1247321"></a>

## FSaveContext::AddExportedClassesToDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1094 · prototype

```
void FSaveContext::AddExportedClassesToDependencies()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247167)

<a id="sym-1247322"></a>

## FSaveContext::GetSearchableNamesObjectMap

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1096 · function

```
const TMap<TObjectPtr<UObject>,TArray<FName>> & FSaveContext::GetSearchableNamesObjectMap() const
```

Границы Ctags · строки 1096–1099

```
1098 Возвращает GetHarvestedRealm().GetSearchableNamesObjectMap()
```

<a id="sym-1247323"></a>

## FSaveContext::GetSearchableNamesObjectMap

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1101 · function

```
TMap<TObjectPtr<UObject>,TArray<FName>> & FSaveContext::GetSearchableNamesObjectMap()
```

Границы Ctags · строки 1101–1104

```
1103 Возвращает GetHarvestedRealm().GetSearchableNamesObjectMap()
```

<a id="sym-1247324"></a>

## FSaveContext::GetNamesReferencedFromExportData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1106 · function

```
const TSet<FNameEntryId> & FSaveContext::GetNamesReferencedFromExportData() const
```

Границы Ctags · строки 1106–1109

```
1108 Возвращает GetHarvestedRealm().GetNamesReferencedFromExportData()
```

<a id="sym-1247325"></a>

## FSaveContext::GetNamesReferencedFromPackageHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1111 · function

```
const TSet<FNameEntryId> & FSaveContext::GetNamesReferencedFromPackageHeader() const
```

Границы Ctags · строки 1111–1114

```
1113 Возвращает GetHarvestedRealm().GetNamesReferencedFromPackageHeader()
```

<a id="sym-1247326"></a>

## FSaveContext::GetNamesReferencedFromPackageHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1116 · function

```
TSet<FNameEntryId> & FSaveContext::GetNamesReferencedFromPackageHeader()
```

Границы Ctags · строки 1116–1119

```
1118 Возвращает GetHarvestedRealm().GetNamesReferencedFromPackageHeader()
```

<a id="sym-1247327"></a>

## FSaveContext::GetSoftObjectPathList

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1121 · function

```
const TSet<FSoftObjectPath> & FSaveContext::GetSoftObjectPathList() const
```

Границы Ctags · строки 1121–1124

```
1123 Возвращает GetHarvestedRealm().GetSoftObjectPathList()
```

<a id="sym-1247328"></a>

## FSaveContext::GetObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1126 · function

```
const TMap<TObjectPtr<UObject>,TSet<TObjectPtr<UObject>>> & FSaveContext::GetObjectDependencies() const
```

Границы Ctags · строки 1126–1129

```
1128 Возвращает GetHarvestedRealm().GetObjectDependencies()
```

<a id="sym-1247329"></a>

## FSaveContext::GetNativeObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1131 · function

```
const TMap<TObjectPtr<UObject>,TSet<TObjectPtr<UObject>>> & FSaveContext::GetNativeObjectDependencies() const
```

Границы Ctags · строки 1131–1134

```
1133 Возвращает GetHarvestedRealm().GetNativeObjectDependencies()
```

<a id="sym-1247330"></a>

## FSaveContext::GetCellDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1136 · function

```
const TMap<TObjectPtr<UObject>,TSet<Verse::VCell * >> & FSaveContext::GetCellDependencies() const
```

Границы Ctags · строки 1136–1139

```
1138 Возвращает GetHarvestedRealm().GetCellDependencies()
```

<a id="sym-1247331"></a>

## FSaveContext::GetCellObjectDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1141 · function

```
const TMap<Verse::VCell *,TSet<TObjectPtr<UObject>>> & FSaveContext::GetCellObjectDependencies() const
```

Границы Ctags · строки 1141–1144

```
1143 Возвращает GetHarvestedRealm().GetCellObjectDependencies()
```

<a id="sym-1247332"></a>

## FSaveContext::GetCellCellDependeices

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1146 · function

```
const TMap<Verse::VCell *,TSet<Verse::VCell * >> & FSaveContext::GetCellCellDependeices() const
```

Границы Ctags · строки 1146–1149

```
1148 Возвращает GetHarvestedRealm().GetCellCellDependencies()
```

<a id="sym-1247333"></a>

## FSaveContext::NameExists

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1151 · function

```
bool FSaveContext::NameExists(const FName & Name) const
```

AST · строки 1151–1154

```
1153 Возвращает GetHarvestedRealm().NameExists(Name)
```

<a id="sym-1247334"></a>

## FSaveContext::GetCustomVersions

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1156 · function

```
const FCustomVersionContainer & FSaveContext::GetCustomVersions() const
```

Границы Ctags · строки 1156–1159

```
1158 Возвращает CustomVersions
```

<a id="sym-1247335"></a>

## FSaveContext::GetPrestreamPackages

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1161 · function

```
const TSet<TObjectPtr<UPackage>> & FSaveContext::GetPrestreamPackages() const
```

Границы Ctags · строки 1161–1164

```
1163 Возвращает PrestreamPackages
```

<a id="sym-1247336"></a>

## FSaveContext::GetPrestreamPackages

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1166 · function

```
TSet<TObjectPtr<UPackage>> & FSaveContext::GetPrestreamPackages()
```

Границы Ctags · строки 1166–1169

```
1168 Возвращает PrestreamPackages
```

<a id="sym-1247337"></a>

## FSaveContext::IsPrestreamPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1171 · function

```
bool FSaveContext::IsPrestreamPackage(TObjectPtr<UPackage> InPackage) const
```

Возвращает результат PrestreamPackages.Contains с аргументами InPackage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1174

```
1173 Возвращает PrestreamPackages.Contains(InPackage)
```

<a id="sym-1247338"></a>

## FSaveContext::AddPrestreamPackages

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1176 · function

```
void FSaveContext::AddPrestreamPackages(UPackage * InPackage)
```

Передаёт управление PrestreamPackages.Add с аргументами InPackage. Сам вызов записан как отдельная инструкция.

AST · строки 1176–1179

```
1178 Вызывает PrestreamPackages.Add(InPackage)
```

<a id="sym-1247339"></a>

## FSaveContext::SetCustomVersions

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1181 · function

```
void FSaveContext::SetCustomVersions(FCustomVersionContainer InCustomVersions)
```

AST · строки 1181–1184

```
1183 Записывает в CustomVersions значение MoveTemp(InCustomVersions)
```

<a id="sym-1247340"></a>

## FSaveContext::GetLinkers

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1186 · function

```
TArray<FLinkerSave * > FSaveContext::GetLinkers() const
```

AST · строки 1186–1197

```
1188 Объявляет — TArray<FLinkerSave*> Linkers;
1189 Перебор — for (const FHarvestedRealm& Realm : HarvestedRealms)
1191   Если (FLinkerSave* Linker = Realm.GetLinker())
1193     Вызывает Linkers.Add(Realm.GetLinker())
1196 Возвращает Linkers
```

<a id="sym-1247341"></a>

## FSaveContext::GetLinker

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1199 · function

```
FLinkerSave * FSaveContext::GetLinker() const
```

AST · строки 1199–1202

```
1201 Возвращает GetHarvestedRealm().GetLinker()
```

<a id="sym-1247342"></a>

## FSaveContext::UpdatePackageLinkerVersions

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1204 · function

```
void FSaveContext::UpdatePackageLinkerVersions()
```

AST · строки 1204–1211

```
1206 Объявляет — FLinkerSave* Linker = GetLinker();
1207 Вызывает check(Linker)
1208 Вызывает Package->SetLinkerPackageVersion(Linker->UEVer())
1209 Вызывает Package->SetLinkerLicenseeVersion(Linker->LicenseeUEVer())
1210 Вызывает Package->SetLinkerCustomVersions(Linker->GetCustomVersions())
```

<a id="sym-1247343"></a>

## FSaveContext::UpdatePackageFileSize

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1213 · function

```
void FSaveContext::UpdatePackageFileSize(int64 InFileSize)
```

Передаёт управление Package->SetFileSize с аргументами InFileSize. Сам вызов записан как отдельная инструкция.

AST · строки 1213–1216

```
1215 Вызывает Package->SetFileSize(InFileSize)
```

<a id="sym-1247344"></a>

## FSaveContext::SetLinker

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1218 · function

```
void FSaveContext::SetLinker(TPimplPtr<FLinkerSave> InLinker)
```

AST · строки 1218–1221

```
1220 Вызывает GetHarvestedRealm().SetLinker(MoveTemp(InLinker))
```

<a id="sym-1247345"></a>

## FSaveContext::CloseLinkerArchives

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1223 · function

```
bool FSaveContext::CloseLinkerArchives()
```

AST · строки 1223–1226

```
1225 Возвращает GetHarvestedRealm().CloseLinkerArchives()
```

<a id="sym-1247346"></a>

## FSaveContext::GetTextFormatArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1228 · function

```
FArchive * FSaveContext::GetTextFormatArchive() const
```

AST · строки 1228–1231

```
1230 Возвращает GetHarvestedRealm().GetTextFormatArchive()
```

<a id="sym-1247347"></a>

## FSaveContext::SetTextFormatArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1233 · function

```
void FSaveContext::SetTextFormatArchive(TUniquePtr<FArchive> InTextArchive)
```

AST · строки 1233–1236

```
1235 Вызывает GetHarvestedRealm().SetTextFormatArchive(MoveTemp(InTextArchive))
```

<a id="sym-1247348"></a>

## FSaveContext::GetFormatter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1238 · function

```
FArchiveFormatterType * FSaveContext::GetFormatter() const
```

AST · строки 1238–1241

```
1240 Возвращает GetHarvestedRealm().GetFormatter()
```

<a id="sym-1247349"></a>

## FSaveContext::SetFormatter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1243 · function

```
void FSaveContext::SetFormatter(TUniquePtr<FArchiveFormatterType> InFormatter)
```

AST · строки 1243–1246

```
1245 Вызывает GetHarvestedRealm().SetFormatter(MoveTemp(InFormatter))
```

<a id="sym-1247350"></a>

## FSaveContext::GetStructuredArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1248 · function

```
FStructuredArchive * FSaveContext::GetStructuredArchive() const
```

AST · строки 1248–1251

```
1250 Возвращает GetHarvestedRealm().GetStructuredArchive()
```

<a id="sym-1247351"></a>

## FSaveContext::SetStructuredArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1253 · function

```
void FSaveContext::SetStructuredArchive(TUniquePtr<FStructuredArchive> InArchive)
```

AST · строки 1253–1256

```
1255 Вызывает GetHarvestedRealm().SetStructuredArchive(MoveTemp(InArchive))
```

<a id="sym-1247352"></a>

## FSaveContext::GetTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1258 · function

```
const TOptional<FString> & FSaveContext::GetTempFilename() const
```

Границы Ctags · строки 1258–1261

```
1260 Возвращает GetHarvestedRealm().GetTempFilename()
```

<a id="sym-1247353"></a>

## FSaveContext::SetTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1263 · function

```
void FSaveContext::SetTempFilename(TOptional<FString> InTemp)
```

AST · строки 1263–1266

```
1265 Вызывает GetHarvestedRealm().SetTempFilename(MoveTemp(InTemp))
```

<a id="sym-1247354"></a>

## FSaveContext::GetTextFormatTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1268 · function

```
const TOptional<FString> & FSaveContext::GetTextFormatTempFilename() const
```

Границы Ctags · строки 1268–1271

```
1270 Возвращает GetHarvestedRealm().GetTextFormatTempFilename()
```

<a id="sym-1247355"></a>

## FSaveContext::SetTextFormatTempFilename

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1273 · function

```
void FSaveContext::SetTextFormatTempFilename(TOptional<FString> InTemp)
```

AST · строки 1273–1276

```
1275 Вызывает GetHarvestedRealm().SetTextFormatTempFilename(MoveTemp(InTemp))
```

<a id="sym-1247356"></a>

## FSaveContext::GetFinalResult

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1278 · prototype

```
FSavePackageResultStruct FSaveContext::GetFinalResult()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247158)

<a id="sym-1247357"></a>

## FSaveContext::GetObjectSaveContext

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1280 · function

```
FObjectSaveContextData & FSaveContext::GetObjectSaveContext()
```

Границы Ctags · строки 1280–1283

```
1282 Возвращает ObjectSaveContext
```

<a id="sym-1247358"></a>

## FSaveContext::GetPackageWriter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1285 · function

```
IPackageWriter * FSaveContext::GetPackageWriter() const
```

AST · строки 1285–1288

```
1287 Возвращает PackageWriter
```

<a id="sym-1247359"></a>

## FSaveContext::HasExternalImportValidations

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1290 · function

```
bool FSaveContext::HasExternalImportValidations() const
```

AST · строки 1290–1293

```
1292 Возвращает SaveArgs.SavePackageContext ? SaveArgs.SavePackageContext->GetExternalImportValidations().Num() > 0 : false
```

<a id="sym-1247360"></a>

## FSaveContext::GetExternalImportValidations

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1295 · function

```
const TArray<TFunction<FSavePackageSettings::ExternalImportValidationFunc>> & FSaveContext::GetExternalImportValidations() const
```

Границы Ctags · строки 1295–1299

```
1297 Вызывает check(SaveArgs.SavePackageContext)
1298 Возвращает SaveArgs.SavePackageContext->GetExternalImportValidations()
```

<a id="sym-1247361"></a>

## FSaveContext::HasExternalExportValidations

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1301 · function

```
bool FSaveContext::HasExternalExportValidations() const
```

AST · строки 1301–1304

```
1303 Возвращает SaveArgs.SavePackageContext ? SaveArgs.SavePackageContext->GetExternalExportValidations().Num() > 0 : false
```

<a id="sym-1247362"></a>

## FSaveContext::GetExternalExportValidations

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1306 · function

```
const TArray<TFunction<FSavePackageSettings::ExternalExportValidationFunc>> & FSaveContext::GetExternalExportValidations() const
```

Границы Ctags · строки 1306–1310

```
1308 Вызывает check(SaveArgs.SavePackageContext)
1309 Возвращает SaveArgs.SavePackageContext->GetExternalExportValidations()
```

<a id="sym-1247363"></a>

## FSaveContext::GetHarvestedRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1312 · function

```
const FHarvestedRealm & FSaveContext::GetHarvestedRealm(ESaveRealm Realm=ESaveRealm::None) const
```

Границы Ctags · строки 1312–1315

```
1314 Возвращает HarvestedRealms[(uint32)(Realm == ESaveRealm::None ? CurrentHarvestingRealm : Realm)]
```

<a id="sym-1247364"></a>

## FSaveContext::GetHarvestedRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1316 · function

```
FHarvestedRealm & FSaveContext::GetHarvestedRealm(ESaveRealm Realm=ESaveRealm::None)
```

Границы Ctags · строки 1316–1319

```
1318 Возвращает HarvestedRealms[(uint32)(Realm == ESaveRealm::None ? CurrentHarvestingRealm : Realm)]
```

<a id="sym-1247365"></a>

## FSaveContext::GetSavedAssets

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1321 · function

```
TArray<FAssetData> & FSaveContext::GetSavedAssets()
```

Границы Ctags · строки 1321–1324

```
1323 Возвращает SavedAssets
```

<a id="sym-1247366"></a>

## FSaveContext::GetTransientPropertyOverrides

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1326 · function

```
const TMap<UObject *,TSet<FProperty * >> & FSaveContext::GetTransientPropertyOverrides()
```

Границы Ctags · строки 1326–1329

```
1328 Возвращает TransientPropertyOverrides
```

<a id="sym-1247367"></a>

## FSaveContext::SetTransientPropertyOverrides

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1331 · function

```
void FSaveContext::SetTransientPropertyOverrides(TMap<UObject *,TSet<FProperty * >> && InTransientPropertyOverrides)
```

AST · строки 1331–1334

```
1333 Записывает в TransientPropertyOverrides значение MoveTemp(InTransientPropertyOverrides)
```

<a id="sym-1247368"></a>

## FSaveContext::ClearSaveableCache

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1336 · function

```
void FSaveContext::ClearSaveableCache()
```

AST · строки 1336–1342

```
1338 Перебор — for (TPair<TObjectPtr<UObject>, TUniquePtr<UE::SavePackageUtilities::FObjectStatus>>& Pair : ObjectStatusCache)
1340   Вызывает Pair.Value->ClearSaveableStatus()
```

<a id="sym-1247369"></a>

## FSaveContext::GetFunctorReadCachedEditorOnlyObject

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1345 · function

```
auto FSaveContext::GetFunctorReadCachedEditorOnlyObject()
```

AST · строки 1345–1355

```
1347 Объявляет — using namespace UE::SavePackageUtilities;
1348 Возвращает [this](const UObject* Obj) { FObjectStatus& Status = GetCachedObjectStatus(const_cast<UObject*>(Obj)); return !Status.bEditorOnlyValid ? EEditorOnlyObjectResult::Uninitialized : Status.bEditorOnly ? EEditorOnlyObjectResult::EditorOnly : EEditorOnlyObjectResult::NonEditorOnly; }
```

<a id="sym-1247370"></a>

## FSaveContext::GetFunctorReadCachedEditorOnlyObject::__anon8d855b950102

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1349 · function

```
FSaveContext::GetFunctorReadCachedEditorOnlyObject::__anon8d855b950102(const UObject* Obj)
```

Лямбда AST · строки 1349–1354

```
1348 Захват лямбды — [this]
1350 Объявляет — FObjectStatus& Status = GetCachedObjectStatus(const_cast<UObject*>(Obj));
1351 Возвращает !Status.bEditorOnlyValid ? EEditorOnlyObjectResult::Uninitialized : Status.bEditorOnly ? EEditorOnlyObjectResult::EditorOnly : EEditorOnlyObjectResult::NonEditorOnly
```

<a id="sym-1247371"></a>

## FSaveContext::GetFunctorWriteCachedEditorOnlyObject

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1356 · function

```
auto FSaveContext::GetFunctorWriteCachedEditorOnlyObject()
```

AST · строки 1356–1365

```
1358 Объявляет — using namespace UE::SavePackageUtilities;
1359 Возвращает [this](const UObject* Obj, bool bEditorOnly) { FObjectStatus& Status = GetCachedObjectStatus(const_cast<UObject*>(Obj)); Status.bEditorOnlyValid = true; Status.bEditorOnly = bEditorOnly; }
```

<a id="sym-1247372"></a>

## FSaveContext::GetFunctorWriteCachedEditorOnlyObject::__anon8d855b950202

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1360 · function

```
FSaveContext::GetFunctorWriteCachedEditorOnlyObject::__anon8d855b950202(const UObject* Obj, bool bEditorOnly)
```

Лямбда AST · строки 1360–1364

```
1359 Захват лямбды — [this]
1361 Объявляет — FObjectStatus& Status = GetCachedObjectStatus(const_cast<UObject*>(Obj));
1362 Записывает в Status.bEditorOnlyValid значение true
1363 Записывает в Status.bEditorOnly значение bEditorOnly
```

<a id="sym-1247373"></a>

## FSaveContext::GetEditorOnlyObjectFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1367 · prototype

```
UE::SavePackageUtilities::EEditorOnlyObjectFlags FSaveContext::GetEditorOnlyObjectFlags() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247159)

<a id="sym-1247374"></a>

## FSaveContext::AddObjectToPostSaveSerialization

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1369 · prototype

```
void FSaveContext::AddObjectToPostSaveSerialization(UObject * Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247160)

<a id="sym-1247375"></a>

## FSaveContext::GetPostSaveObjectsToSerialize

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1371 · prototype

```
const TSet<UObject * > & FSaveContext::GetPostSaveObjectsToSerialize() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247161)

<a id="sym-1247376"></a>

## FSaveContext::SetupHarvestingRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1392 · prototype

```
void FSaveContext::SetupHarvestingRealms()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247162)

Комментарий исходника

```
Create the harvesting contexts and automatic optional context gathering options
```

<a id="sym-1247377"></a>

## FSaveContext::GetSaveableStatusNoOuter

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1393 · prototype

```
ESaveableStatus FSaveContext::GetSaveableStatusNoOuter(TObjectPtr<UObject> Obj,UE::SavePackageUtilities::FObjectStatus & ObjectStatus)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247154)

<a id="sym-1247378"></a>

## FSaveContext::GetExcludedObjectMarksForGameRealm

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1395 · prototype

```
EObjectMark FSaveContext::GetExcludedObjectMarksForGameRealm(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247165)

<a id="sym-1247379"></a>

## LexToString

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SaveContext.h, строка 1463 · prototype

```
const TCHAR * LexToString(ESaveableStatus Status)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247168)

<a id="sym-1247380"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(LogSavePackage)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1247381"></a>

## FSavePackageStats::RegisterCookStats

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 76 · prototype

```
FCookStatsManager::FAutoRegisterCallback FSavePackageStats::RegisterCookStats(FSavePackageStats::AddSavePackageStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247382"></a>

## FSavePackageStats::AddSavePackageStats

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 78 · function

```
void FSavePackageStats::AddSavePackageStats(FCookStatsManager::AddStatFuncRef AddStat)
```

AST · строки 78–161

```
81 Объявляет — TArray<FCookStatsManager::StringKeyValue> StatsList;
82 Вызывает StatsList.Empty(15)
83 Операция — #define ADD_COOK_STAT(Name) StatsList.Emplace(TEXT(#Name), LexToString(Name))
84 Вызывает ADD_COOK_STAT(NumPackagesSaved)
85 Вызывает ADD_COOK_STAT(SavePackageTimeSec)
86 Вызывает ADD_COOK_STAT(TagPackageExportsPresaveTimeSec)
87 Вызывает ADD_COOK_STAT(TagPackageExportsTimeSec)
88 Вызывает ADD_COOK_STAT(FullyLoadLoadersTimeSec)
89 Вызывает ADD_COOK_STAT(ResetLoadersTimeSec)
90 Вызывает ADD_COOK_STAT(TagPackageExportsGetObjectsWithOuter)
91 Вызывает ADD_COOK_STAT(TagPackageExportsGetObjectsWithMarks)
92 Вызывает ADD_COOK_STAT(SerializeImportsTimeSec)
93 Вызывает ADD_COOK_STAT(SortExportsSeekfreeInnerTimeSec)
94 Вызывает ADD_COOK_STAT(SerializeExportsTimeSec)
95 Вызывает ADD_COOK_STAT(SerializeBulkDataTimeSec)
96 Вызывает ADD_COOK_STAT(AsyncWriteTimeSec)
97 Вызывает ADD_COOK_STAT(MBWritten)
99 Вызывает AddStat(TEXT("Package.Save"), StatsList)
102 Вызывает PackageDiffStats.ValueSort([](const FArchiveDiffStats& Lhs, const FArchiveDiffStats& Rhs) { return Lhs.NewFileTotalSize > Rhs.NewFileTotalSize; })
104 Вызывает StatsList.Empty(15)
105 Перебор — for (const TPair<FName, FArchiveDiffStats>& Stat : PackageDiffStats)
107   Вызывает StatsList.Emplace(Stat.Key.ToString(), LexToString((double)Stat.Value.NewFileTotalSize / 1024.0 / 1024.0))
110 Вызывает AddStat(TEXT("Package.DifferentPackagesSizeMBPerAsset"), StatsList)
114 Вызывает PackageDiffStats.ValueSort([](const FArchiveDiffStats& Lhs, const FArchiveDiffStats& Rhs) { return Lhs.NumDiffs > Rhs.NumDiffs; })
116 Вызывает StatsList.Empty(15)
117 Перебор — for (const TPair<FName, FArchiveDiffStats>& Stat : PackageDiffStats)
119   Вызывает StatsList.Emplace(Stat.Key.ToString(), LexToString(Stat.Value.NumDiffs))
122 Вызывает AddStat(TEXT("Package.NumberOfDifferencesInPackagesPerAsset"), StatsList)
126 Вызывает PackageDiffStats.ValueSort([](const FArchiveDiffStats& Lhs, const FArchiveDiffStats& Rhs) { return Lhs.DiffSize > Rhs.DiffSize; })
128 Вызывает StatsList.Empty(15)
129 Перебор — for (const TPair<FName, FArchiveDiffStats>& Stat : PackageDiffStats)
131   Вызывает StatsList.Emplace(Stat.Key.ToString(), LexToString((double)Stat.Value.DiffSize / 1024.0 / 1024.0))
134 Вызывает AddStat(TEXT("Package.PackageDifferencesSizeMBPerAsset"), StatsList)
137 Объявляет — int64 NewFileTotalSize = 0;
138 Объявляет — int64 NumDiffs = 0;
139 Объявляет — int64 DiffSize = 0;
140 Перебор — for (const TPair<FName, FArchiveDiffStats>& PackageStat : PackageDiffStats)
142   Обновляет NewFileTotalSize операцией += с PackageStat.Value.NewFileTotalSize
143   Обновляет NumDiffs операцией += с PackageStat.Value.NumDiffs
144   Обновляет DiffSize операцией += с PackageStat.Value.DiffSize
147 Объявляет — const double DifferentPackagesSizeMB = (double)NewFileTotalSize / 1024.0 / 1024.0;
148 Объявляет — const int64 NumberOfDifferencesInPackages = NumDiffs;
149 Объявляет — const double PackageDifferencesSizeMB = (double)DiffSize / 1024.0 / 1024.0;
151 Вызывает StatsList.Empty(15)
152 Вызывает ADD_COOK_STAT(NumberOfDifferentPackages)
153 Вызывает ADD_COOK_STAT(DifferentPackagesSizeMB)
154 Вызывает ADD_COOK_STAT(NumberOfDifferencesInPackages)
155 Вызывает ADD_COOK_STAT(PackageDifferencesSizeMB)
157 Вызывает AddStat(TEXT("Package.DiffTotal"), StatsList)
159 Операция — #undef ADD_COOK_STAT
160 Объявляет — const FString TotalString = "Total";
```

<a id="sym-1247383"></a>

## FSavePackageStats::AddSavePackageStats::__anone20a02d30102

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 102 · function

```
FSavePackageStats::AddSavePackageStats::__anone20a02d30102(const FArchiveDiffStats& Lhs, const FArchiveDiffStats& Rhs)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает Lhs.NewFileTotalSize > Rhs.NewFileTotalSize
```

<a id="sym-1247384"></a>

## FSavePackageStats::AddSavePackageStats::__anone20a02d30202

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 114 · function

```
FSavePackageStats::AddSavePackageStats::__anone20a02d30202(const FArchiveDiffStats& Lhs, const FArchiveDiffStats& Rhs)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — []
114 Возвращает Lhs.NumDiffs > Rhs.NumDiffs
```

<a id="sym-1247385"></a>

## FSavePackageStats::AddSavePackageStats::__anone20a02d30302

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 126 · function

```
FSavePackageStats::AddSavePackageStats::__anone20a02d30302(const FArchiveDiffStats& Lhs, const FArchiveDiffStats& Rhs)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает Lhs.DiffSize > Rhs.DiffSize
```

<a id="sym-1247386"></a>

## FSavePackageStats::MergeStats

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 163 · function

```
void FSavePackageStats::MergeStats(const TMap<FName,FArchiveDiffStats> & ToMerge)
```

AST · строки 163–171

```
165 Перебор — for (const TPair<FName, FArchiveDiffStats>& Stat : ToMerge)
167   Обновляет PackageDiffStats.FindOrAdd(Stat.Key).DiffSize операцией += с Stat.Value.DiffSize
168   Обновляет PackageDiffStats.FindOrAdd(Stat.Key).NewFileTotalSize операцией += с Stat.Value.NewFileTotalSize
169   Обновляет PackageDiffStats.FindOrAdd(Stat.Key).NumDiffs операцией += с Stat.Value.NumDiffs
```

<a id="sym-1247387"></a>

## UE::GetIsSavingPackageRef

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 189 · function

```
bool & UE::GetIsSavingPackageRef()
```

Границы Ctags с фрагментами · строки 189–199

```
191 Если (IsInGameThread())
193   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GIsSavingPackage;
195   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
198 Возвращает GIsSavingPackageTLS
```

<a id="sym-1247388"></a>

## UE::IsSavingPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 201 · function

```
bool UE::IsSavingPackage()
```

Возвращает результат GetIsSavingPackageRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает GetIsSavingPackageRef()
```

<a id="sym-1247389"></a>

## UE::IsSavingPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 206 · function

```
bool UE::IsSavingPackage(UObject * InOuter)
```

AST · строки 206–213

```
208 Если (InOuter == nullptr)
210   Возвращает IsSavingPackage()
212 Возвращает InOuter->GetPackage()->HasAnyPackageFlags(PKG_IsSaving)
```

<a id="sym-1247390"></a>

## UE::SetIsSavingPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 215 · function

```
void UE::SetIsSavingPackage(bool bValue)
```

AST · строки 215–218

```
217 Записывает в GetIsSavingPackageRef() значение bValue
```

<a id="sym-1247391"></a>

## FSavePackageSettings::GetDefaultSettings

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 221 · function

```
FSavePackageSettings & FSavePackageSettings::GetDefaultSettings()
```

Границы Ctags · строки 221–225

```
223 Объявляет — static FSavePackageSettings Default;
224 Возвращает Default
```

<a id="sym-1247392"></a>

## UE::SavePackageUtilities::FPackageBackupUtility::FPackageBackupUtility

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 242 · function

```
UE::SavePackageUtilities::FPackageBackupUtility::FPackageBackupUtility(const FPackagePath & InPackagePath)
```

AST · строки 242–246

```
243 Инициализирует — : PackagePath(InPackagePath)
244 Пустое тело функции.
```

<a id="sym-1247393"></a>

## UE::SavePackageUtilities::FPackageBackupUtility::RecordMovedFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 252 · function

```
void UE::SavePackageUtilities::FPackageBackupUtility::RecordMovedFile(const FString & OriginalPath,const FString & NewLocation)
```

Передаёт управление MovedOriginalFiles.Emplace с аргументами OriginalPath, NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает MovedOriginalFiles.Emplace(OriginalPath, NewLocation)
```

<a id="sym-1247394"></a>

## UE::SavePackageUtilities::FPackageBackupUtility::RecordNewFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 261 · function

```
void UE::SavePackageUtilities::FPackageBackupUtility::RecordNewFile(const FString & NewLocation)
```

Передаёт управление NewFiles.Add с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает NewFiles.Add(NewLocation)
```

<a id="sym-1247395"></a>

## UE::SavePackageUtilities::FPackageBackupUtility::RestorePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 267 · function

```
void UE::SavePackageUtilities::FPackageBackupUtility::RestorePackage()
```

AST · строки 267–290

```
269 Объявляет — IFileManager& FileSystem = IFileManager::Get();
271 Вызывает UE_LOGF(LogSavePackage, Verbose, "Restoring package '%ls'", *PackagePath.GetDebugName())
274 Перебор — for (const FString& Entry : NewFiles)
276   Если (!FileSystem.Delete(*Entry))
278     Вызывает UE_LOGF(LogSavePackage, Error, "Failed to delete newly added file '%ls' when trying to restore the package state and the package could be unstable, please revert in revision control!", *Entry)
283 Перебор — for (const TPair<FString, FString>& Entry : MovedOriginalFiles)
285   Если (!FileSystem.Move(*Entry.Key, *Entry.Value))
287     Вызывает UE_LOGF(LogSavePackage, Error, "Failed to restore package '%ls', the file '%ls' is in an incorrect state and the package could be unstable, please revert in revision control!", *PackagePath.GetDebugName(), *Entry.Key)
```

<a id="sym-1247396"></a>

## UE::SavePackageUtilities::FPackageBackupUtility::DiscardBackupFiles

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 293 · function

```
void UE::SavePackageUtilities::FPackageBackupUtility::DiscardBackupFiles()
```

AST · строки 293–303

```
295 Объявляет — IFileManager& FileSystem = IFileManager::Get();
299 Перебор — for (const TPair<FString, FString>& Entry : MovedOriginalFiles)
301   Вызывает FileSystem.Delete(*Entry.Value, /*RequireExists*/false, /*EvenReadOnly*/true)
```

<a id="sym-1247397"></a>

## UE::SavePackageUtilities::GetExcludedObjectMarksForTargetPlatform

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 319 · function

```
EObjectMark UE::SavePackageUtilities::GetExcludedObjectMarksForTargetPlatform(const class ITargetPlatform * TargetPlatform)
```

AST · строки 319–347

```
324 Объявляет — EObjectMark ObjectMarks = OBJECTMARK_NotForTargetPlatform;
326 Если (TargetPlatform)
328   Если (!TargetPlatform->AllowsEditorObjects())
330     Записывает в ObjectMarks значение (EObjectMark)(ObjectMarks | OBJECTMARK_EditorOnly)
333   Объявляет — const bool bIsServerOnly = TargetPlatform->IsServerOnly();
334   Объявляет — const bool bIsClientOnly = TargetPlatform->IsClientOnly();
336   Если (bIsServerOnly)
338     Записывает в ObjectMarks значение (EObjectMark)(ObjectMarks | OBJECTMARK_NotForServer)
340   Иначе
340     Если (bIsClientOnly)
342       Записывает в ObjectMarks значение (EObjectMark)(ObjectMarks | OBJECTMARK_NotForClient)
346 Возвращает ObjectMarks
```

<a id="sym-1247398"></a>

## UE::SavePackageUtilities::FindMostLikelyCulprit

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 360 · function

```
void UE::SavePackageUtilities::FindMostLikelyCulprit(const TArray<UObject * > & BadObjects,FSaveContext & SaveContext,ESaveRealm HarvestedRealm,UObject * & OutMostLikelyCulprit,UObject * & OutReferencer,const FProperty * & OutReferencerProperty,bool & OutIsCulpritArchetype,FString & OutDiagnosticText)
```

AST · строки 360–456

```
364 Объявляет — UObject* ArchetypeCulprit = nullptr;
365 Объявляет — UObject* ReferencedCulprit = nullptr;
366 Объявляет — const FProperty* CulpritReferencerProperty = nullptr;
367 Объявляет — UObject* CulpritReferencer = nullptr;
369 Записывает в OutMostLikelyCulprit значение nullptr
370 Записывает в OutReferencer значение nullptr
371 Записывает в OutReferencerProperty значение nullptr
372 Записывает в OutIsCulpritArchetype значение false
374 Объявляет — TStringBuilder<1024> DiagnosticText;
375 Операция — DiagnosticText << TEXT("SavePackage Invalid Reference Diagnostics:")
378 Цикл — for (int32 BadObjIndex = 0; BadObjIndex < BadObjects.Num(); BadObjIndex++)
380   Объявляет — UObject* Obj = BadObjects[BadObjIndex];
384   Если (Obj->HasAnyFlags(RF_ArchetypeObject | RF_DefaultSubObject | RF_ClassDefaultObject))
386     Вызывает DiagnosticText.Appendf(TEXT("\n\t%s is a private Archetype object"), *Obj->GetFullName())
387     Объявляет — TArray<const TCHAR*> Flags;
388     Объявляет — auto AddFlagIfPresent = [&Flags, Obj](EObjectFlags InFlag, const TCHAR* Descriptor) { if (Obj->HasAnyFlags(InFlag)) { Flags.Add(Descriptor); } };
395     Вызывает AddFlagIfPresent(RF_ArchetypeObject, TEXT("RF_ArchetypeObject"))
396     Вызывает AddFlagIfPresent(RF_ClassDefaultObject, TEXT("RF_ClassDefaultObject"))
397     Вызывает AddFlagIfPresent(RF_DefaultSubObject, TEXT("RF_DefaultSubObject"))
398     Вызывает DiagnosticText.Appendf(TEXT("\n\t\tThis object is an archetype (flags include %s) but is private. This is a code error from the generator of the object. All archetype objects must be public."), *FString::Join(Flags, TEXT("|")))
401     Если (ArchetypeCulprit == nullptr)
403       Записывает в ArchetypeCulprit значение Obj
405     Переходит к следующей итерации — continue;
408   Объявляет — FObjectStatus* ObjectStatus = SaveContext.FindCachedObjectStatus(Obj);
409   Объявляет — FRealmInstigator* Instigator = ObjectStatus ? &ObjectStatus->RealmInstigator[(uint32)HarvestedRealm] : nullptr;
410   Вызывает DiagnosticText.Appendf(TEXT("\n\tInstigator of %s:"), *Obj->GetFullName())
411   Если (!Instigator || !Instigator->Object)
413     Операция — DiagnosticText << TEXT("\n\t\tObject: <unknown>")
414     Операция — DiagnosticText << TEXT("\n\t\tProperty: <unknown>")
416   Иначе
418     Записывает в CulpritReferencer значение Instigator->Object
419     Записывает в CulpritReferencerProperty значение Instigator->Property
420     Вызывает DiagnosticText.Appendf(TEXT("\n\t\tObject: %s"), *Instigator->Object->GetFullName())
421     Вызывает DiagnosticText.Appendf(TEXT("\n\t\tProperty: %s"), Instigator->Property ? *Instigator->Property->GetPathName() : TEXT("<unknown>"))
426     Записывает в ReferencedCulprit значение Obj
430 Если (ArchetypeCulprit)
433   Записывает в OutMostLikelyCulprit значение ArchetypeCulprit
434   Записывает в OutIsCulpritArchetype значение true
436 Иначе
438   Записывает в OutMostLikelyCulprit значение ReferencedCulprit
439   Записывает в OutReferencer значение CulpritReferencer
440   Записывает в OutReferencerProperty значение CulpritReferencerProperty
443 Если (OutMostLikelyCulprit == nullptr)
446   Перебор — for (UObject* BadObject : BadObjects)
448     Если (BadObject)
450       Записывает в OutMostLikelyCulprit значение BadObject
451       Выходит из ближайшего цикла или switch — break;
455 Записывает в OutDiagnosticText значение DiagnosticText
```

<a id="sym-1247399"></a>

## UE::SavePackageUtilities::FindMostLikelyCulprit::__anone20a02d30402

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 389 · function

```
UE::SavePackageUtilities::FindMostLikelyCulprit::__anone20a02d30402(EObjectFlags InFlag, const TCHAR* Descriptor)
```

Лямбда AST · строки 389–394

```
388 Захват лямбды — [&Flags, Obj]
390 Если (Obj->HasAnyFlags(InFlag))
392   Вызывает Flags.Add(Descriptor)
```

<a id="sym-1247400"></a>

## UE::SavePackageUtilities::FinalizeTempOutputFiles

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 458 · function

```
ESavePackageResult UE::SavePackageUtilities::FinalizeTempOutputFiles(const FPackagePath & PackagePath,const FSavePackageOutputFileArray & OutputFiles,const FDateTime & FinalTimeStamp)
```

AST · строки 458–553

```
460 Вызывает UE_LOGF(LogSavePackage, Log, "Moving output files for package: %ls", *PackagePath.GetDebugName())
462 Объявляет — IFileManager& FileSystem = IFileManager::Get();
463 Объявляет — FPackageBackupUtility OriginalPackageState(PackagePath);
465 Вызывает UE_LOGF(LogSavePackage, Verbose, "Moving existing files to the temp directory")
467 Объявляет — TArray<bool, TInlineAllocator<4>> CanFileBeMoved;
468 Вызывает CanFileBeMoved.SetNum(OutputFiles.Num())
472 Цикл — for (int32 Index = 0; Index < OutputFiles.Num(); ++Index)
474   Объявляет — const FSavePackageOutputFile& File = OutputFiles[Index];
476   Если (File.FileMemoryBuffer.IsValid())
478     Вызывает ensureMsgf(false, TEXT("FinalizeTempOutputFiles does not handle async saving files! (%s)"), *PackagePath.GetDebugName())
479     Возвращает ESavePackageResult::Error
482   Если (!File.TempFilePath.IsEmpty())
484     Объявляет — FFileStatData FileStats = FileSystem.GetStatData(*File.TargetPath);
485     Если (FileStats.bIsValid && FileStats.bIsReadOnly)
487       Вызывает UE_LOGF(LogSavePackage, Error, "Cannot remove '%ls' as it is read only!", *File.TargetPath)
488       Возвращает ESavePackageResult::Error
490     Записывает в CanFileBeMoved[Index] значение FileStats.bIsValid
492   Иначе
494     Записывает в CanFileBeMoved[Index] значение false
500 Цикл — for (int32 Index = 0; Index < OutputFiles.Num(); ++Index)
502   Если (CanFileBeMoved[Index])
504     Объявляет — const FSavePackageOutputFile& File = OutputFiles[Index];
506     Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(File.TargetPath);
507     Объявляет — const FString TempFilePath = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), *BaseFilename.Left(32));
509     Если (FileSystem.Move(*TempFilePath, *File.TargetPath))
511       Вызывает OriginalPackageState.RecordMovedFile(File.TargetPath, TempFilePath)
513     Иначе
515       Вызывает UE_LOGF(LogSavePackage, Warning, "Failed to move '%ls' to temp directory", *File.TargetPath)
516       Вызывает OriginalPackageState.RestorePackage()
518       Возвращает ESavePackageResult::Error
524 Перебор — for (const FSavePackageOutputFile& File : OutputFiles)
526   Если (!File.TempFilePath.IsEmpty())
528     Вызывает UE_LOGF(LogSavePackage, Log, "Moving '%ls' to '%ls'", *File.TempFilePath, *File.TargetPath)
530     Если (FileSystem.Move(*File.TargetPath, *File.TempFilePath))
532       Вызывает OriginalPackageState.RecordNewFile(File.TargetPath)
534     Иначе
536       Вызывает UE_LOGF(LogSavePackage, Warning, "Failed to move '%ls' from temp directory", *File.TargetPath)
537       Вызывает OriginalPackageState.RestorePackage()
539       Возвращает ESavePackageResult::Error
542     Если (FinalTimeStamp != FDateTime::MinValue())
544       Вызывает FileSystem.SetTimeStamp(*File.TargetPath, FinalTimeStamp)
550 Вызывает OriginalPackageState.DiscardBackupFiles()
552 Возвращает ESavePackageResult::Success
```

<a id="sym-1247401"></a>

## UE::SavePackageUtilities::WriteToFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 555 · function

```
void UE::SavePackageUtilities::WriteToFile(const FString & Filename,const uint8 * InDataPtr,int64 InDataSize)
```

AST с фрагментами · строки 555–580

```
557 Объявляет — IFileManager& FileManager = IFileManager::Get();
559 Цикл — for (int tries = 0; tries < 3; ++tries)
561   Если (FArchive* Ar = FileManager.CreateFileWriter(*Filename))
563     Вызывает Ar->Serialize(/* grrr */ const_cast<uint8*>(InDataPtr), InDataSize)
564     Объявляет — bool bArchiveError = Ar->IsError();
565     Операция — delete Ar
567     Объявляет — int64 ActualSize = FileManager.FileSize(*Filename);
568     Если (ActualSize != InDataSize)
570       Вызывает FileManager.Delete(*Filename)
572       Вызывает UE_LOG(LogSavePackage, Fatal, TEXT("Could not save to %s! Tried to write %" INT64_FMT " bytes but resultant size was %" INT64_FMT ".%s"), *Filename, InDataSize, ActualSize, bArchiveError ? TEXT(" Ar->Serialize failed.") : TEXT(""))
575     Завершает вызов без значения
579 Вызывает UE_LOGF(LogSavePackage, Fatal, "Could not write to %ls!", *Filename)
```

<a id="sym-1247402"></a>

## UE::SavePackageUtilities::AsyncWriteFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 582 · function

```
void UE::SavePackageUtilities::AsyncWriteFile(FLargeMemoryPtr Data,const int64 DataSize,const TCHAR * Filename,EAsyncWriteOptions Options,TArrayView<const FFileRegion> InFileRegions)
```

AST · строки 582–602

```
584 Вызывает OutstandingAsyncWrites.Increment()
585 Объявляет — FString OutputFilename(Filename);
587 Вызывает UE::Tasks::Launch(TEXT("PackageAsyncFileWrite"), [Data = MoveTemp(Data), DataSize, OutputFilename = MoveTemp(OutputFilename), Options, FileRegions = TArray<FFileRegion>(InFileRegions)]() mutable { WriteToFile(OutputFilename, Data.Get(), DataSize); if (FileRegions.Num() > 0) { TArray<uint8> Memory; FMemoryWriter Ar(Memory); FFileRegion::SerializeFileRegions(Ar, FileRegions); WriteToFile(OutputFilename + FFileRegion::RegionsFileExtension, Memory.GetData(), Memory.Num()); } OutstandingAsyncWrites.Decrement(); })
```

<a id="sym-1247403"></a>

## UE::SavePackageUtilities::AsyncWriteFile::__anone20a02d30502

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 588 · function

```
UE::SavePackageUtilities::AsyncWriteFile::__anone20a02d30502()
```

Лямбда AST · строки 588–601

```
587 Захват лямбды — [Data = MoveTemp(Data), DataSize, OutputFilename = MoveTemp(OutputFilename), Options, FileRegions = TArray<FFileRegion>(InFileRegions)]
589 Вызывает WriteToFile(OutputFilename, Data.Get(), DataSize)
591 Если (FileRegions.Num() > 0)
593   Объявляет — TArray<uint8> Memory;
594   Объявляет — FMemoryWriter Ar(Memory);
595   Вызывает FFileRegion::SerializeFileRegions(Ar, FileRegions)
597   Вызывает WriteToFile(OutputFilename + FFileRegion::RegionsFileExtension, Memory.GetData(), Memory.Num())
600 Вызывает OutstandingAsyncWrites.Decrement()
```

<a id="sym-1247404"></a>

## UE::SavePackageUtilities::AsyncWriteFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 604 · function

```
void UE::SavePackageUtilities::AsyncWriteFile(EAsyncWriteOptions Options,FSavePackageOutputFile & File)
```

AST · строки 604–608

```
606 Вызывает checkf(File.TempFilePath.IsEmpty(), TEXT("AsyncWriteFile does not handle temp files!"))
607 Вызывает AsyncWriteFile(FLargeMemoryPtr(File.FileMemoryBuffer.Release()), File.DataSize, *File.TargetPath, Options, File.FileRegions)
```

<a id="sym-1247405"></a>

## UE::SavePackageUtilities::GetCDOSubobjects

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 611 · function

```
void UE::SavePackageUtilities::GetCDOSubobjects(UObject * CDO,TArray<UObject * > & Subobjects)
```

AST · строки 611–633

```
613 Объявляет — TArray<UObject*> CurrentSubobjects;
614 Объявляет — TArray<UObject*> NextSubobjects;
617 Вызывает GetObjectsWithOuter(CDO->GetClass(), NextSubobjects, EGetObjectsFlags::None)
618 Вызывает GetObjectsWithOuter(CDO, NextSubobjects, EGetObjectsFlags::None)
620 Цикл с условием — while (NextSubobjects.Num() > 0)
622   Записывает в CurrentSubobjects значение NextSubobjects
623   Вызывает NextSubobjects.Empty()
624   Перебор — for (UObject* SubObj : CurrentSubobjects)
626     Если (SubObj->HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject))
628       Вызывает Subobjects.Add(SubObj)
629       Вызывает GetObjectsWithOuter(SubObj, NextSubobjects, EGetObjectsFlags::None)
```

<a id="sym-1247406"></a>

## UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 636 · function

```
bool UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports()
```

AST с фрагментами · строки 636–651

```
639 Объявляет — static struct FCanStripEditorOnlyExportsAndImports { bool bCanStripEditorOnlyObjects; FCanStripEditorOnlyExportsAndImports() : bCanStripEditorOnlyObjects(true) { UE::ConfigAccessTracking::FIgnoreScope IgnoreScope; GConfig->GetBool(TEXT("Core.System"), TEXT("CanStripEditorOnlyExportsAndImports"), bCanStripEditorOnlyObjects, GEngineIni); } FORCEINLINE operator bool() const { return bCanStripEditorOnlyObjects; } } CanStripEditorOnlyExportsAndImportsData;
650 Возвращает CanStripEditorOnlyExportsAndImportsData
```

<a id="sym-1247407"></a>

## UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports::FCanStripEditorOnlyExportsAndImports::FCanStripEditorOnlyExportsAndImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 642 · function

```
UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports::FCanStripEditorOnlyExportsAndImports::FCanStripEditorOnlyExportsAndImports()
```

AST · строки 642–647

```
643 Инициализирует — : bCanStripEditorOnlyObjects(true)
645 Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreScope;
646 Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("CanStripEditorOnlyExportsAndImports"), bCanStripEditorOnlyObjects, GEngineIni)
```

<a id="sym-1247408"></a>

## UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports::FCanStripEditorOnlyExportsAndImports::operator bool

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 648 · function

```
UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports::FCanStripEditorOnlyExportsAndImports::operator bool() const
```

Границы Ctags · строки 648–648

```
648 Возвращает bCanStripEditorOnlyObjects
```

<a id="sym-1247409"></a>

## UE::SavePackageUtilities::IsUpdatingLoadedPath

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 654 · function

```
bool UE::SavePackageUtilities::IsUpdatingLoadedPath(bool bIsCooking,const FPackagePath & TargetPackagePath,uint32 SaveFlags)
```

AST · строки 654–664

```
656 Ветка препроцессора — #if WITH_EDITOR
657   Возвращает !bIsCooking && // Do not update the loadedpath if we're cooking
		TargetPackagePath.IsMountedPath() &&		// Do not update the loadedpath if the new path is not a viable mounted path
		!(SaveFlags & SAVE_BulkDataByReference) &&	// Do not update the loadedpath if it's an EditorDomainSave. TODO: Change the name of this flag. !(SaveFlags & SAVE_FromAutosave)
661   Ветка препроцессора — #else
662     Возвращает false
```

<a id="sym-1247410"></a>

## UE::SavePackageUtilities::IsProceduralSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 666 · function

```
bool UE::SavePackageUtilities::IsProceduralSave(bool bIsCooking,const FPackagePath & TargetPackagePath,uint32 SaveFlags)
```

AST · строки 666–674

```
668 Ветка препроцессора — #if WITH_EDITOR
669   Возвращает bIsCooking || // Cooking is a procedural save (SaveFlags & SAVE_BulkDataByReference)
671   Ветка препроцессора — #else
672     Возвращает false
```

<a id="sym-1247411"></a>

## UE::SavePackageUtilities::CallPreSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 676 · function

```
void UE::SavePackageUtilities::CallPreSave(UObject * Object,FObjectSaveContextData & ObjectSaveContext)
```

AST · строки 676–696

```
678 Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<256>(GetClassTraceScope(Object), TEXTVIEW("_PreSave")))
680 Вызывает LLM_SCOPE(ELLMTag::Untagged)
682 Объявляет — FObjectPreSaveContext ObjectPreSaveContext(ObjectSaveContext);
683 Записывает в ObjectSaveContext.bBaseClassCalled значение false
684 Записывает в ObjectSaveContext.NumRefPasses значение 0
685 Вызывает Object->PreSave(ObjectPreSaveContext)
686 Если (!ObjectSaveContext.bBaseClassCalled)
688   Вызывает UE_LOGF(LogSavePackage, Warning, "Class %ls did not call Super::PreSave", *Object->GetClass()->GetName())
691 Объявляет — constexpr bool bAllowPreSave = true;
692 Если (!bAllowPreSave && ObjectSaveContext.NumRefPasses > 1)
694   Вызывает UE_LOGF(LogSavePackage, Warning, "Class %ls overrides the deprecated PreSave function", *Object->GetClass()->GetName())
```

<a id="sym-1247412"></a>

## UE::SavePackageUtilities::CallCookEventPlatformCookDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 699 · function

```
void UE::SavePackageUtilities::CallCookEventPlatformCookDependencies(UObject * Object,FObjectSaveContextData & ObjectSaveContext)
```

AST · строки 699–706

```
701 Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<256>(GetClassTraceScope(Object), TEXTVIEW("_PlatformCookDependencies")))
703 Объявляет — using namespace UE::Cook;
704 Объявляет — FCookEventContext CookEventContext(ObjectSaveContext);
705 Вызывает Object->OnCookEvent(ECookEvent::PlatformCookDependencies, CookEventContext)
```

<a id="sym-1247413"></a>

## UE::SavePackageUtilities::CallPreSaveRoot

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 709 · function

```
void UE::SavePackageUtilities::CallPreSaveRoot(UObject * Object,FObjectSaveContextData & ObjectSaveContext)
```

AST · строки 709–716

```
711 Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<256>(GetClassTraceScope(Object), TEXTVIEW("_PreSave")))
713 Записывает в ObjectSaveContext.bCleanupRequired значение false
714 Записывает в ObjectSaveContext.Object значение Object
715 Вызывает Object->PreSaveRoot(FObjectPreSaveRootContext(ObjectSaveContext))
```

<a id="sym-1247414"></a>

## UE::SavePackageUtilities::CallPostSaveRoot

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 718 · function

```
void UE::SavePackageUtilities::CallPostSaveRoot(UObject * Object,FObjectSaveContextData & ObjectSaveContext,bool bNeedsCleanup)
```

AST · строки 718–725

```
720 Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<256>(GetClassTraceScope(Object), TEXTVIEW("_PreSave")))
722 Записывает в ObjectSaveContext.Object значение Object
723 Записывает в ObjectSaveContext.bCleanupRequired значение bNeedsCleanup
724 Вызывает Object->PostSaveRoot(FObjectPostSaveRootContext(ObjectSaveContext))
```

<a id="sym-1247415"></a>

## UE::SavePackageUtilities::NormalizeTopLevelFlags

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 727 · function

```
EObjectFlags UE::SavePackageUtilities::NormalizeTopLevelFlags(EObjectFlags TopLevelFlags,bool bIsCooking)
```

AST · строки 727–735

```
730 Если (TopLevelFlags != RF_NoFlags && !bIsCooking)
732   Обновляет TopLevelFlags операцией |= с RF_HasExternalPackage
734 Возвращает TopLevelFlags
```

<a id="sym-1247416"></a>

## UE::SavePackageUtilities::IncrementOutstandingAsyncWrites

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 737 · function

```
void UE::SavePackageUtilities::IncrementOutstandingAsyncWrites()
```

Передаёт управление OutstandingAsyncWrites.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает OutstandingAsyncWrites.Increment()
```

<a id="sym-1247417"></a>

## UE::SavePackageUtilities::DecrementOutstandingAsyncWrites

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 742 · function

```
void UE::SavePackageUtilities::DecrementOutstandingAsyncWrites()
```

Передаёт управление OutstandingAsyncWrites.Decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 742–745

```
744 Вызывает OutstandingAsyncWrites.Decrement()
```

<a id="sym-1247418"></a>

## UE::SavePackageUtilities::ResetCookStats

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 747 · function

```
void UE::SavePackageUtilities::ResetCookStats()
```

AST · строки 747–752

```
749 Ветка препроцессора — #if ENABLE_COOK_STATS
750   Записывает в FSavePackageStats::NumPackagesSaved значение 0
```

<a id="sym-1247419"></a>

## UE::SavePackageUtilities::GetNumPackagesSaved

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 754 · function

```
int32 UE::SavePackageUtilities::GetNumPackagesSaved()
```

AST · строки 754–761

```
756 Ветка препроцессора — #if ENABLE_COOK_STATS
757   Возвращает FSavePackageStats::NumPackagesSaved
758   Ветка препроцессора — #else
759     Возвращает 0
```

<a id="sym-1247420"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 770 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FObjectSaveContextData::FObjectSaveContextData()
```

Явное объявление · строки 770–770

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1247421"></a>

## FObjectSaveContextData::~FObjectSaveContextData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 771 · prototype

```
FObjectSaveContextData::~FObjectSaveContextData()
```

Явное объявление · строки 771–771

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1247422"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 772 · prototype

```
FObjectSaveContextData::FObjectSaveContextData(const FObjectSaveContextData & Other)
```

Явное объявление · строки 772–772

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1247423"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 773 · prototype

```
FObjectSaveContextData::FObjectSaveContextData(FObjectSaveContextData && Other)
```

Явное объявление · строки 773–773

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1247424"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 776 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FObjectSaveContextData::FObjectSaveContextData(UPackage * Package,const ITargetPlatform * InTargetPlatform,const TCHAR * InTargetFilename,uint32 InSaveFlags)
```

Передаёт управление Set с аргументами Package, InTargetPlatform, InTargetFilename, InSaveFlags. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает Set(Package, InTargetPlatform, InTargetFilename, InSaveFlags)
```

<a id="sym-1247425"></a>

## FObjectSaveContextData::FObjectSaveContextData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 781 · function

```
FObjectSaveContextData::FObjectSaveContextData(UPackage * Package,const ITargetPlatform * InTargetPlatform,const FPackagePath & TargetPath,uint32 InSaveFlags)
```

Передаёт управление Set с аргументами Package, InTargetPlatform, TargetPath, InSaveFlags. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает Set(Package, InTargetPlatform, TargetPath, InSaveFlags)
```

<a id="sym-1247426"></a>

## UE::SavePackageUtilities::HarvestCookRuntimeDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 790 · function

```
void UE::SavePackageUtilities::HarvestCookRuntimeDependencies(FObjectSaveContextData & Data,UObject * HarvestReferencesFrom)
```

AST · строки 790–826

```
792 Если (!HarvestReferencesFrom)
794   Завершает вызов без значения
796 Если (!Data.TargetPlatform)
798   Завершает вызов без значения
801 Объявляет — UPackage* PackageBeingSaved = nullptr;
805 Объявляет — FArchiveCookContext CookContext(PackageBeingSaved, Data.CookType, Data.CookingDLC, Data.TargetPlatform, Data.CookInfo);
806 Объявляет — FArchiveSavePackageDataBuffer SavePackageData(CookContext);
808 Объявляет — FImportExportCollector Collector(HarvestReferencesFrom->GetPackage());
809 Вызывает Collector.SetSavePackageData(&SavePackageData)
810 Вызывает Collector.SerializeObjectAndReferencedExports(HarvestReferencesFrom)
811 Перебор — for (const TPair<FName, ESoftObjectPathCollectType>& Pair : Collector.GetImportedPackages())
813   Если (Pair.Value != ESoftObjectPathCollectType::AlwaysCollect)
815     Переходит к следующей итерации — continue;
817   Объявляет — FName PackageName = Pair.Key;
818   Если (FPackageName::IsScriptPackage(WriteToString<256>(PackageName)))
821     Переходит к следующей итерации — continue;
823   Объявляет — FSoftObjectPath PackageSoftPath(FTopLevelAssetPath(PackageName, NAME_None));
824   Вызывает Data.CookRuntimeDependencies.Add(MoveTemp(PackageSoftPath))
```

<a id="sym-1247427"></a>

## FObjectPreSaveContext::IsDeterminismDebug

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 830 · function

```
bool FObjectPreSaveContext::IsDeterminismDebug() const
```

AST · строки 830–833

```
832 Возвращает Data.bDeterminismDebug
```

<a id="sym-1247428"></a>

## FObjectPreSaveContext::RegisterDeterminismHelper

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 835 · function

```
void FObjectPreSaveContext::RegisterDeterminismHelper(const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

AST · строки 835–842

```
838 Если (Data.PackageWriter)
840   Вызывает Data.PackageWriter->RegisterDeterminismHelper(Data.Object, DeterminismHelper)
```

<a id="sym-1247429"></a>

## FObjectSavePackageSerializeContext::IsHarvestingCookDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 844 · function

```
bool FObjectSavePackageSerializeContext::IsHarvestingCookDependencies() const
```

AST · строки 844–848

```
846 Возвращает (Data.ObjectSaveContextPhase == EObjectSaveContextPhase::Harvest) | (Data.ObjectSaveContextPhase == EObjectSaveContextPhase::CookDependencyHarvest)
```

<a id="sym-1247430"></a>

## FObjectSavePackageSerializeContext::AddCookLoadDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 849 · function

```
void FObjectSavePackageSerializeContext::AddCookLoadDependency(UE::Cook::FCookDependency BuildDependency)
```

AST · строки 849–859

```
851 Если (!IsHarvestingCookDependencies())
853   Вызывает UE_LOGF(LogSavePackage, Error, "AddCookLoadDependency called when !IsHarvestingCookDependencies(). This is invalid and will be ignored.")
855   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
856   Завершает вызов без значения
858 Вызывает Data.BuildResultDependencies.Add(UE::Cook::BuildResult::NAME_Load, MoveTemp(BuildDependency))
```

<a id="sym-1247431"></a>

## FObjectSavePackageSerializeContext::AddCookSaveDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 860 · function

```
void FObjectSavePackageSerializeContext::AddCookSaveDependency(UE::Cook::FCookDependency BuildDependency)
```

AST · строки 860–870

```
862 Если (!IsHarvestingCookDependencies())
864   Вызывает UE_LOGF(LogSavePackage, Error, "AddCookSaveDependency called when !IsHarvestingCookDependencies(). This is invalid and will be ignored.")
866   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
867   Завершает вызов без значения
869 Вызывает Data.BuildResultDependencies.Add(UE::Cook::BuildResult::NAME_Save, MoveTemp(BuildDependency))
```

<a id="sym-1247432"></a>

## FObjectSavePackageSerializeContext::AddCookRuntimeDependency

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 871 · function

```
void FObjectSavePackageSerializeContext::AddCookRuntimeDependency(FSoftObjectPath RuntimeDependency)
```

AST · строки 871–881

```
873 Если (!IsHarvestingCookDependencies())
875   Вызывает UE_LOGF(LogSavePackage, Error, "AddCookRuntimeDependency called when !IsHarvestingCookDependencies(). This is invalid and will be ignored.")
877   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
878   Завершает вызов без значения
880 Вызывает Data.CookRuntimeDependencies.Add(MoveTemp(RuntimeDependency))
```

<a id="sym-1247433"></a>

## FObjectSavePackageSerializeContext::HarvestCookRuntimeDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 882 · function

```
void FObjectSavePackageSerializeContext::HarvestCookRuntimeDependencies(UObject * HarvestReferencesFrom)
```

AST · строки 882–892

```
884 Если (GetPhase() != EObjectSaveContextPhase::Harvest)
886   Вызывает UE_LOGF(LogSavePackage, Error, "HarvestCookRuntimeDependencies called when GetPhase() != EObjectSaveContextPhase::Harvest. This is invalid and will be ignored.")
888   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
889   Завершает вызов без значения
891 Вызывает UE::SavePackageUtilities::HarvestCookRuntimeDependencies(Data, HarvestReferencesFrom)
```

<a id="sym-1247434"></a>

## FObjectSavePackageSerializeContext::IsDeterminismDebug

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 894 · function

```
bool FObjectSavePackageSerializeContext::IsDeterminismDebug() const
```

AST · строки 894–897

```
896 Возвращает Data.bDeterminismDebug
```

<a id="sym-1247435"></a>

## FObjectSavePackageSerializeContext::RegisterDeterminismHelper

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 899 · function

```
void FObjectSavePackageSerializeContext::RegisterDeterminismHelper(const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

AST · строки 899–913

```
902 Если (GetPhase() != EObjectSaveContextPhase::Harvest)
904   Вызывает UE_LOGF(LogSavePackage, Error, "RegisterDeterminismHelper called when GetPhase() != EObjectSaveContextPhase::Harvest. This is invalid and will be ignored.")
906   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
907   Завершает вызов без значения
909 Если (Data.PackageWriter)
911   Вызывает Data.PackageWriter->RegisterDeterminismHelper(Data.Object, DeterminismHelper)
```

<a id="sym-1247436"></a>

## FObjectSavePackageSerializeContext::RequestPostSaveSerialization

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 915 · function

```
void FObjectSavePackageSerializeContext::RequestPostSaveSerialization()
```

AST · строки 915–925

```
917 Если (GetPhase() != EObjectSaveContextPhase::Harvest || !IsCooking())
919   Вызывает UE_LOGF(LogSavePackage, Error, "RequestPostSaveSerialization called when GetPhase() != EObjectSaveContextPhase::Harvest or !IsCooking(). This is invalid and will be ignored.")
921   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Error)
922   Завершает вызов без значения
924 Записывает в Data.bRequestPostSaveSerialization значение true
```

<a id="sym-1247437"></a>

## FObjectSaveContextData::Set

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 929 · function

```
void FObjectSaveContextData::Set(UPackage * Package,const ITargetPlatform * InTargetPlatform,const TCHAR * InTargetFilename,uint32 InSaveFlags)
```

AST · строки 929–937

```
931 Объявляет — FPackagePath PackagePath(FPackagePath::FromLocalPath(InTargetFilename));
932 Если (PackagePath.GetHeaderExtension() == EPackageExtension::Unspecified)
934   Вызывает PackagePath.SetHeaderExtension(EPackageExtension::EmptyString)
936 Вызывает Set(Package, InTargetPlatform, PackagePath, InSaveFlags)
```

<a id="sym-1247438"></a>

## FObjectSaveContextData::Set

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 939 · function

```
void FObjectSaveContextData::Set(UPackage * Package,const ITargetPlatform * InTargetPlatform,const FPackagePath & TargetPath,uint32 InSaveFlags)
```

AST · строки 939–947

```
941 Записывает в TargetFilename значение TargetPath.GetLocalFullPath()
942 Записывает в TargetPlatform значение InTargetPlatform
943 Записывает в SaveFlags значение InSaveFlags
944 Записывает в OriginalPackageFlags значение Package ? Package->GetPackageFlags() : 0
945 Записывает в bProceduralSave значение UE::SavePackageUtilities::IsProceduralSave(InTargetPlatform != nullptr, TargetPath, InSaveFlags)
946 Записывает в bUpdatingLoadedPath значение UE::SavePackageUtilities::IsUpdatingLoadedPath(InTargetPlatform != nullptr, TargetPath, InSaveFlags)
```

<a id="sym-1247439"></a>

## IsEditorOnlyObject

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 950 · function

```
bool IsEditorOnlyObject(const UObject * InObject,bool bCheckRecursive)
```

AST · строки 950–956

```
952 Объявляет — using namespace UE::SavePackageUtilities;
953 Объявляет — EEditorOnlyObjectFlags Flags = EEditorOnlyObjectFlags::None;
954 Обновляет Flags операцией |= с bCheckRecursive ? EEditorOnlyObjectFlags::CheckRecursive : EEditorOnlyObjectFlags::None
955 Возвращает IsEditorOnlyObjectInternal(InObject, Flags)
```

<a id="sym-1247440"></a>

## IsEditorOnlyObject

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 958 · function

```
bool IsEditorOnlyObject(const UObject * InObject,bool bCheckRecursive,TFunctionRef<UE::SavePackageUtilities::EEditorOnlyObjectResult (const UObject *)> LookupInCache,TFunctionRef<void (const UObject *,bool)> AddToCache)
```

AST · строки 958–966

```
962 Объявляет — using namespace UE::SavePackageUtilities;
963 Объявляет — EEditorOnlyObjectFlags Flags = EEditorOnlyObjectFlags::None;
964 Обновляет Flags операцией |= с bCheckRecursive ? EEditorOnlyObjectFlags::CheckRecursive : EEditorOnlyObjectFlags::None
965 Возвращает IsEditorOnlyObjectInternal(InObject, Flags, LookupInCache, AddToCache)
```

<a id="sym-1247441"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectWithoutWritingCache

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 971 · function

```
bool UE::SavePackageUtilities::IsEditorOnlyObjectWithoutWritingCache(const UObject * InObject,EEditorOnlyObjectFlags Flags,TFunctionRef<EEditorOnlyObjectResult (const UObject *)> LookupInCache,TFunctionRef<void (const UObject *,bool)> AddToCache)
```

AST · строки 971–1059

```
975 Вызывает check(InObject)
977 Объявляет — bool bCheckRecursive = EnumHasAnyFlags(Flags, EEditorOnlyObjectFlags::CheckRecursive);
978 Объявляет — bool bIgnoreEditorOnlyClass = EnumHasAnyFlags(Flags, EEditorOnlyObjectFlags::ApplyHasNonEditorOnlyReferences) && InObject->HasNonEditorOnlyReferences();
981 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("IsEditorOnlyObject"), STAT_IsEditorOnlyObject, STATGROUP_LoadTime)
985 Если (!InObject->HasAnyFlags(RF_ClassDefaultObject))
987   Если (!bIgnoreEditorOnlyClass && InObject->IsEditorOnly())
989     Возвращает true
995 Объявляет — const bool bIsAPackage = InObject->IsA<UPackage>();
996 Объявляет — const UPackage* Package;
997 Если (bIsAPackage)
999   Если (InObject->HasAnyFlags(RF_ClassDefaultObject))
1003     Возвращает false
1005   Записывает в Package значение static_cast<const UPackage*>(InObject)
1007 Иначе
1013   Объявляет — UObject* HostObject = InObject->GetOutermostObject();
1014   Записывает в Package значение HostObject->GetPackage()
1017 Если (Package && Package->HasAnyPackageFlags(PKG_EditorOnly))
1019   Возвращает true
1022 Если (bCheckRecursive && !InObject->IsNative())
1024   Объявляет — UObject* Outer = InObject->GetOuter();
1025   Если (Outer && Outer != Package)
1027     Если (IsEditorOnlyObjectInternal(Outer, Flags, LookupInCache, AddToCache))
1029       Возвращает true
1032   Если (!bIgnoreEditorOnlyClass)
1034     Объявляет — const UStruct* InStruct = Cast<UStruct>(InObject);
1035     Если (InStruct)
1037       Объявляет — const UStruct* SuperStruct = InStruct->GetSuperStruct();
1038       Если (SuperStruct && IsEditorOnlyObjectInternal(SuperStruct, Flags, LookupInCache, AddToCache))
1040         Возвращает true
1043     Иначе
1045       Если (IsEditorOnlyObjectInternal(InObject->GetClass(), Flags, LookupInCache, AddToCache))
1047         Возвращает true
1050       Объявляет — UObject* Archetype = InObject->GetArchetype();
1051       Если (Archetype && IsEditorOnlyObjectInternal(Archetype, Flags, LookupInCache, AddToCache))
1053         Возвращает true
1058 Возвращает false
```

<a id="sym-1247442"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1061 · function

```
bool UE::SavePackageUtilities::IsEditorOnlyObjectInternal(const UObject * InObject,EEditorOnlyObjectFlags Flags)
```

AST · строки 1061–1071

```
1063 Возвращает IsEditorOnlyObjectInternal(InObject, Flags, [](const UObject* Object) { return EEditorOnlyObjectResult::Uninitialized; }, [](const UObject* Object, bool bEditorOnly) { })
```

<a id="sym-1247443"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectInternal::__anone20a02d30602

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1065 · function

```
UE::SavePackageUtilities::IsEditorOnlyObjectInternal::__anone20a02d30602(const UObject* Object)
```

Лямбда AST · строки 1065–1067

```
1064 Захват лямбды — []
1066 Возвращает EEditorOnlyObjectResult::Uninitialized
```

<a id="sym-1247444"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectInternal::__anone20a02d30702

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1069 · function

```
UE::SavePackageUtilities::IsEditorOnlyObjectInternal::__anone20a02d30702(const UObject* Object, bool bEditorOnly)
```

Лямбда AST · строки 1069–1070

```
1068 Захват лямбды — []
1069 Пустое тело функции.
```

<a id="sym-1247445"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1073 · function

```
bool UE::SavePackageUtilities::IsEditorOnlyObjectInternal(const UObject * InObject,EEditorOnlyObjectFlags Flags,TFunctionRef<EEditorOnlyObjectResult (const UObject *)> LookupInCache,TFunctionRef<void (const UObject *,bool)> AddToCache)
```

AST · строки 1073–1086

```
1077 Объявляет — EEditorOnlyObjectResult Result = LookupInCache(InObject);
1078 Если (Result != EEditorOnlyObjectResult::Uninitialized)
1080   Возвращает Result == EEditorOnlyObjectResult::EditorOnly
1083 Объявляет — bool bResult = IsEditorOnlyObjectWithoutWritingCache(InObject, Flags, LookupInCache, AddToCache);
1084 Вызывает AddToCache(InObject, bResult)
1085 Возвращает bResult
```

<a id="sym-1247446"></a>

## FObjectImportSortHelper::SortImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1092 · function

```
void FObjectImportSortHelper::SortImports(FLinkerSave * Linker)
```

AST · строки 1092–1137

```
1094 Объявляет — TArray<FObjectImport>& Imports = Linker->ImportMap;
1095 Если (Imports.IsEmpty())
1097   Завершает вызов без значения
1101 Объявляет — TMap<TObjectPtr<UObject>, FString> ObjectToFullNameMap;
1102 Вызывает ObjectToFullNameMap.Reserve(Imports.Num())
1104 Перебор — for (const FObjectImport& Import : Imports)
1106   Если (Import.XObject)
1108     Вызывает ObjectToFullNameMap.Add(Import.XObject, Import.XObject->GetFullName())
1112 Объявляет — auto CompareObjectImports = [&ObjectToFullNameMap](const FObjectImport& A, const FObjectImport& B) { int32 Result = 0; if (A.XObject == nullptr) { Result = 1; } else if (B.XObject == nullptr) { Result = -1; } else { const FString* FullNameA = ObjectToFullNameMap.Find(A.XObject); const FString* FullNameB = ObjectToFullNameMap.Find(B.XObject); checkSlow(FullNameA); checkSlow(FullNameB); Result = FCString::Stricmp(**FullNameA, **FullNameB); } return Result < 0; };
1136 Вызывает Algo::Sort(Linker->ImportMap, CompareObjectImports)
```

<a id="sym-1247447"></a>

## FObjectImportSortHelper::SortImports::__anone20a02d30802

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1113 · function

```
FObjectImportSortHelper::SortImports::__anone20a02d30802(const FObjectImport& A, const FObjectImport& B)
```

Лямбда AST · строки 1113–1134

```
1112 Захват лямбды — [&ObjectToFullNameMap]
1114 Объявляет — int32 Result = 0;
1115 Если (A.XObject == nullptr)
1117   Записывает в Result значение 1
1119 Иначе
1119   Если (B.XObject == nullptr)
1121     Записывает в Result значение -1
1123   Иначе
1125     Объявляет — const FString* FullNameA = ObjectToFullNameMap.Find(A.XObject);
1126     Объявляет — const FString* FullNameB = ObjectToFullNameMap.Find(B.XObject);
1127     Вызывает checkSlow(FullNameA)
1128     Вызывает checkSlow(FullNameB)
1130     Записывает в Result значение FCString::Stricmp(**FullNameA, **FullNameB)
1133 Возвращает Result < 0
```

<a id="sym-1247448"></a>

## FObjectExportSortHelper::SortExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1139 · function

```
void FObjectExportSortHelper::SortExports(FLinkerSave * Linker)
```

AST · строки 1139–1184

```
1141 Объявляет — TArray<FObjectExport>& Exports = Linker->ExportMap;
1142 Если (Exports.IsEmpty())
1144   Завершает вызов без значения
1148 Объявляет — TMap<UObject*, FString> ObjectToFullNameMap;
1149 Вызывает ObjectToFullNameMap.Reserve(Exports.Num())
1151 Перебор — for (const FObjectExport& Export : Exports)
1153   Если (Export.Object)
1155     Вызывает ObjectToFullNameMap.Add(Export.Object, Export.Object->GetFullName())
1159 Объявляет — auto CompareObjectExports = [&ObjectToFullNameMap](const FObjectExport& A, const FObjectExport& B) { int32 Result = 0; if (A.Object == nullptr) { Result = 1; } else if (B.Object == nullptr) { Result = -1; } else { const FString* FullNameA = ObjectToFullNameMap.Find(A.Object); const FString* FullNameB = ObjectToFullNameMap.Find(B.Object); checkSlow(FullNameA); checkSlow(FullNameB); Result = FCString::Stricmp(**FullNameA, **FullNameB); } return Result < 0; };
1183 Вызывает Algo::Sort(Linker->ExportMap, CompareObjectExports)
```

<a id="sym-1247449"></a>

## FObjectExportSortHelper::SortExports::__anone20a02d30902

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1160 · function

```
FObjectExportSortHelper::SortExports::__anone20a02d30902(const FObjectExport& A, const FObjectExport& B)
```

Лямбда AST · строки 1160–1181

```
1159 Захват лямбды — [&ObjectToFullNameMap]
1161 Объявляет — int32 Result = 0;
1162 Если (A.Object == nullptr)
1164   Записывает в Result значение 1
1166 Иначе
1166   Если (B.Object == nullptr)
1168     Записывает в Result значение -1
1170   Иначе
1172     Объявляет — const FString* FullNameA = ObjectToFullNameMap.Find(A.Object);
1173     Объявляет — const FString* FullNameB = ObjectToFullNameMap.Find(B.Object);
1174     Вызывает checkSlow(FullNameA)
1175     Вызывает checkSlow(FullNameB)
1177     Записывает в Result значение FCString::Stricmp(**FullNameA, **FullNameB)
1180 Возвращает Result < 0
```

<a id="sym-1247450"></a>

## FScopedSavingFlag::FScopedSavingFlag

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1186 · function

```
FScopedSavingFlag::FScopedSavingFlag(bool InSavingConcurrent,UPackage * InSavedPackage)
```

AST с фрагментами · строки 1186–1212

```
1187 Инициализирует — : bSavingConcurrent(InSavingConcurrent) , SavedPackage(InSavedPackage)
1190 Вызывает check(!IsGarbageCollecting())
1192 Если (IsInGameThread())
1196   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsSavingPackage = true;
1198   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1200 Иначе
1203   Вызывает FGCCSyncObject::Get().LockAsync()
1204   Записывает в GIsSavingPackageTLS значение true
1208 Если (SavedPackage)
1210   Вызывает SavedPackage->SetPackageFlags(PKG_IsSaving)
```

<a id="sym-1247451"></a>

## FScopedSavingFlag::~FScopedSavingFlag

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1214 · function

```
FScopedSavingFlag::~FScopedSavingFlag()
```

AST с фрагментами · строки 1214–1232

```
1216 Если (IsInGameThread())
1218   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsSavingPackage = false;
1220   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1222 Иначе
1224   Записывает в GIsSavingPackageTLS значение false
1225   Вызывает FGCCSyncObject::Get().UnlockAsync()
1228 Если (SavedPackage)
1230   Вызывает SavedPackage->ClearPackageFlags(PKG_IsSaving)
```

<a id="sym-1247452"></a>

## FCanSkipEditorReferencedPackagesWhenCooking::FCanSkipEditorReferencedPackagesWhenCooking

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1234 · function

```
FCanSkipEditorReferencedPackagesWhenCooking::FCanSkipEditorReferencedPackagesWhenCooking()
```

AST · строки 1234–1252

```
1237 Объявляет — static bool bWarned = false;
1238 Если (!bWarned)
1240   Записывает в bWarned значение true
1241   Объявляет — bool bResult = true;
1243   Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreScope;
1245   Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("CanSkipEditorReferencedPackagesWhenCooking"), bResult, GEngineIni)
1246   Если (bResult)
1248     Вызывает UE_LOGF(LogSavePackage, Warning, "Engine.ini:[Core.System]:CanSkipEditorReferencedPackagesWhenCooking is deprecated; it is replaced by Editor.ini:[CookSettings]:SkipOnlyEditorOnly. Remove this setting from your inis.")
```

<a id="sym-1247453"></a>

## UE::SavePackageUtilities::SaveThumbnails

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1264 · function

```
void UE::SavePackageUtilities::SaveThumbnails(UPackage * InOuter,FLinkerSave * Linker,FStructuredArchive::FSlot Slot)
```

AST · строки 1264–1389

```
1266 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1268 Записывает в Linker->Summary.ThumbnailTableOffset значение 0
1270 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1272   Если ( !(Linker->Summary.GetPackageFlags() & PKG_FilterEditorOnly) && InOuter->HasThumbnailMap() )
1274     Объявляет — const FThumbnailMap& PackageThumbnailMap = InOuter->GetThumbnailMap();
1280     Объявляет — TArray< FObjectFullNameAndThumbnail > ObjectsWithThumbnails;
1282     Если (PackageThumbnailMap.Num())
1284       Цикл — for( int32 i=0; i<Linker->ExportMap.Num(); i++ )
1286         Объявляет — FObjectExport& Export = Linker->ExportMap[i];
1287         Если ( Export.Object )
1289           Объявляет — const FName ObjectFullName( *Export.Object->GetFullName(), FNAME_Find );
1290           Объявляет — const FObjectThumbnail* ObjectThumbnail = nullptr;
1292           Если (!ObjectFullName.IsNone())
1294             Записывает в ObjectThumbnail значение PackageThumbnailMap.Find(ObjectFullName)
1299           Если (ObjectThumbnail == nullptr)
1302             Объявляет — FName OldPackageStyleObjectFullName = FName(*FString::Printf(TEXT("??? %s"), *Export.Object->GetPathName()), FNAME_Find);
1303             Если (!OldPackageStyleObjectFullName.IsNone())
1305               Записывает в ObjectThumbnail значение PackageThumbnailMap.Find(OldPackageStyleObjectFullName)
1308           Если ( ObjectThumbnail != nullptr )
1313             Вызывает ObjectsWithThumbnails.Add( FObjectFullNameAndThumbnail( ObjectFullName, ObjectThumbnail ) )
1320     Объявляет — const FObjectThumbnail* ObjectThumbnail = PackageThumbnailMap.Find(FName(*InOuter->GetFullName()));
1321     Если (ObjectThumbnail != nullptr)
1323       Вызывает ObjectsWithThumbnails.Add( FObjectFullNameAndThumbnail(FName(*InOuter->GetFullName()), ObjectThumbnail ) )
1327     Если ( ObjectsWithThumbnails.Num() > 0 )
1330       Объявляет — FStructuredArchive::FStream ThumbnailStream = Record.EnterStream(TEXT("Thumbnails"));
1332       Цикл — for( int32 CurObjectIndex = 0; CurObjectIndex < ObjectsWithThumbnails.Num(); ++CurObjectIndex )
1334         Объявляет — FObjectFullNameAndThumbnail& CurObjectThumb = ObjectsWithThumbnails[ CurObjectIndex ];
1337         Записывает в CurObjectThumb.FileOffset значение (int32)Linker->Tell()
1340         Объявляет — FObjectThumbnail* SerializableThumbnail = const_cast< FObjectThumbnail* >( CurObjectThumb.ObjectThumbnail );
1341         Вызывает SerializableThumbnail->Serialize(ThumbnailStream.EnterElement())
1347       Записывает в Linker->Summary.ThumbnailTableOffset значение (int32)Linker->Tell()
1350       Объявляет — int32 ThumbnailCount = ObjectsWithThumbnails.Num();
1351       Объявляет — FStructuredArchive::FArray IndexArray = Record.EnterField(TEXT("Index")).EnterArray(ThumbnailCount);
1354       Цикл — for( int32 CurObjectIndex = 0; CurObjectIndex < ObjectsWithThumbnails.Num(); ++CurObjectIndex )
1356         Объявляет — const FObjectFullNameAndThumbnail& CurObjectThumb = ObjectsWithThumbnails[ CurObjectIndex ];
1359         Объявляет — const FString ObjectFullName = CurObjectThumb.ObjectFullName.ToString();
1362         Объявляет — const int32 FirstSpaceIndex = ObjectFullName.Find( TEXT( " " ) );
1363         Вызывает check( FirstSpaceIndex != INDEX_NONE && FirstSpaceIndex > 0 )
1364         Объявляет — FString ObjectClassName = ObjectFullName.Left( FirstSpaceIndex );
1365         Объявляет — const FString ObjectPath = ObjectFullName.Mid( FirstSpaceIndex + 1 );
1369         Объявляет — FString ObjectPathWithoutPackageName = ObjectPath.Mid( ObjectPath.Find( TEXT( "." ) ) + 1 );
1372         Объявляет — int32 FileOffset = CurObjectThumb.FileOffset;
1374         Операция — IndexArray.EnterElement().EnterRecord() << SA_VALUE(TEXT("ObjectClassName"), ObjectClassName) << SA_VALUE(TEXT("ObjectPathWithoutPackageName"), ObjectPathWithoutPackageName) << SA_VALUE(TEXT("FileOffset"), FileOffset)
1384   Если ( !GIsEditor || IsRunningCommandlet() )
1386     Вызывает InOuter->SetThumbnailMap(nullptr)
```

<a id="sym-1247454"></a>

## UE::SavePackageUtilities::AppendAdditionalData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1391 · function

```
ESavePackageResult UE::SavePackageUtilities::AppendAdditionalData(FLinkerSave & Linker,int64 & InOutDataStartOffset,FSavePackageContext * SavePackageContext)
```

AST · строки 1391–1437

```
1393 Если (Linker.AdditionalDataToAppend.Num() == 0)
1395   Возвращает ESavePackageResult::Success
1398 Объявляет — IPackageWriter* PackageWriter = SavePackageContext ? SavePackageContext->PackageWriter : nullptr;
1399 Если (PackageWriter)
1401   Объявляет — bool bDeclareRegionForEachAdditionalFile = SavePackageContext->PackageWriterCapabilities.bDeclareRegionForEachAdditionalFile;
1402   Объявляет — FFileRegionMemoryWriter DataArchive;
1403   Перебор — for (FLinkerSave::AdditionalDataCallback& Callback : Linker.AdditionalDataToAppend)
1405     Если (bDeclareRegionForEachAdditionalFile)
1407       Вызывает DataArchive.PushFileRegionType(EFileRegionType::None)
1409     Вызывает Callback(Linker, DataArchive, InOutDataStartOffset + DataArchive.Tell())
1410     Если (bDeclareRegionForEachAdditionalFile)
1412       Вызывает DataArchive.PopFileRegionType()
1415   Объявляет — IPackageWriter::FLinkerAdditionalDataInfo DataInfo{ Linker.LinkerRoot->GetFName() };
1416   Объявляет — int64 DataSize = DataArchive.TotalSize();
1417   Объявляет — FIoBuffer DataBuffer = FIoBuffer(FIoBuffer::AssumeOwnership, DataArchive.ReleaseOwnership(), DataSize);
1418   Вызывает PackageWriter->WriteLinkerAdditionalData(DataInfo, DataBuffer, DataArchive.GetFileRegions())
1419   Обновляет InOutDataStartOffset операцией += с DataSize
1421 Иначе
1423   Объявляет — int64 LinkerStart = Linker.Tell();
1424   Объявляет — FArchive& Ar = Linker;
1425   Перебор — for (FLinkerSave::AdditionalDataCallback& Callback : Linker.AdditionalDataToAppend)
1427     Вызывает Callback(Linker, Linker, Linker.Tell())
1429   Обновляет InOutDataStartOffset операцией += с Linker.Tell() - LinkerStart
1432 Вызывает Linker.AdditionalDataToAppend.Empty()
1436 Возвращает ESavePackageResult::Success
```

<a id="sym-1247455"></a>

## UE::SavePackageUtilities::CreatePayloadSidecarFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1439 · function

```
ESavePackageResult UE::SavePackageUtilities::CreatePayloadSidecarFile(FLinkerSave & Linker,const FPackagePath & PackagePath,const bool bSaveToMemory,FSavePackageOutputFileArray & AdditionalPackageFiles,FSavePackageContext * SavePackageContext)
```

AST · строки 1439–1500

```
1441 Если (Linker.SidecarDataToAppend.IsEmpty())
1443   Возвращает ESavePackageResult::Success
1452 Вызывает checkf(!Linker.IsCooking(), TEXT("Cannot write a sidecar file during cooking! (%s)"), *PackagePath.GetDebugName())
1453 Объявляет — IPackageWriter* PackageWriter = SavePackageContext ? SavePackageContext->PackageWriter : nullptr;
1455 Объявляет — UE::FPackageTrailerBuilder Builder;
1457 Перебор — for (FLinkerSave::FSidecarStorageInfo& Info : Linker.SidecarDataToAppend)
1459   Вызывает Builder.AddPayload(Info.Identifier, Info.Payload, UE::Virtualization::EPayloadFilterReason::None)
1462 Вызывает Linker.SidecarDataToAppend.Empty()
1464 Объявляет — FLargeMemoryWriter Ar(0, true /* bIsPersistent */);
1465 Если (!Builder.BuildAndAppendTrailer(nullptr, Ar))
1467   Вызывает UE_LOGF(LogSavePackage, Error, "Failed to build sidecar package trailer for '%ls'", *PackagePath.GetDebugName())
1468   Возвращает ESavePackageResult::Error
1471 Объявляет — const int64 DataSize = Ar.TotalSize();
1472 Вызывает checkf(DataSize > 0, TEXT("Sidecar archive should not be empty! (%s)"), *PackagePath.GetDebugName())
1474 Объявляет — FString TargetFilePath = PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar);
1476 Если (PackageWriter)
1478   Объявляет — IPackageWriter::FAdditionalFileInfo SidecarSegmentInfo;
1479   Записывает в SidecarSegmentInfo.PackageName значение PackagePath.GetPackageFName()
1480   Записывает в SidecarSegmentInfo.Filename значение MoveTemp(TargetFilePath)
1481   Объявляет — FIoBuffer FileData(FIoBuffer::AssumeOwnership, Ar.ReleaseOwnership(), DataSize);
1482   Вызывает PackageWriter->WriteAdditionalFile(SidecarSegmentInfo, FileData)
1484 Иначе
1484   Если (bSaveToMemory)
1486     Вызывает AdditionalPackageFiles.Emplace(MoveTemp(TargetFilePath), FLargeMemoryPtr(Ar.ReleaseOwnership()), TArray<FFileRegion>(), DataSize)
1488   Иначе
1490     Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(TargetFilePath);
1491     Объявляет — FString TempFilePath = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), *BaseFilename.Left(32));
1493     Вызывает SavePackageUtilities::WriteToFile(TempFilePath, Ar.GetData(), DataSize)
1494     Вызывает UE_LOGF(LogSavePackage, Verbose, "Saved '%ls' as temp file '%ls'", *TargetFilePath, *TempFilePath)
1496     Вызывает AdditionalPackageFiles.Emplace(MoveTemp(TargetFilePath), MoveTemp(TempFilePath), DataSize)
1499 Возвращает ESavePackageResult::Success
```

<a id="sym-1247456"></a>

## UE::SavePackageUtilities::SaveMetaData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1502 · function

```
void UE::SavePackageUtilities::SaveMetaData(UPackage * InOuter,FLinkerSave * Linker,FStructuredArchive::FRecord Record)
```

AST · строки 1502–1534

```
1504 Записывает в Linker->Summary.MetaDataOffset значение (int32)Linker->Tell()
1506 Ветка препроцессора — #if WITH_METADATA
1507   Объявляет — FStructuredArchive::FRecord MetaDataRecord = Record.EnterRecord(TEXT("MetaData"));
1509   Объявляет — FMetaData& PackageMetaData = InOuter->GetMetaData();
1511   Объявляет — int32 NumObjectMetaDataMap = PackageMetaData.ObjectMetaDataMap.Num();
1512   Операция — MetaDataRecord << SA_VALUE(TEXT("NumObjectMetaDataMap"), NumObjectMetaDataMap)
1514   Объявляет — int32 NumRootMetaDataMap = PackageMetaData.RootMetaDataMap.Num();
1515   Операция — MetaDataRecord << SA_VALUE(TEXT("NumRootMetaDataMap"), NumRootMetaDataMap)
1518   Объявляет — FStructuredArchive::FStream ObjectMetaDataMapStream = MetaDataRecord.EnterStream(TEXT("ObjectMetaDataMap"));
1519   Перебор — for (TPair<FSoftObjectPath, TMap<FName, FString>>& ObjectMetaData : PackageMetaData.ObjectMetaDataMap)
1521     Операция — ObjectMetaDataMapStream.EnterElement() << ObjectMetaData
1526   Объявляет — FStructuredArchive::FStream RootMetaDataMapStream = MetaDataRecord.EnterStream(TEXT("RootMetaDataMap"));
1527   Перебор — for (TPair<FName, FString>& RootMetaData : PackageMetaData.RootMetaDataMap)
1529     Операция — RootMetaDataMapStream.EnterElement() << RootMetaData
```

<a id="sym-1247457"></a>

## UE::SavePackageUtilities::SaveWorldLevelInfo

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1536 · function

```
void UE::SavePackageUtilities::SaveWorldLevelInfo(UPackage * InOuter,FLinkerSave * Linker,FStructuredArchive::FRecord Record)
```

AST · строки 1536–1545

```
1538 Записывает в Linker->Summary.WorldTileInfoDataOffset значение 0
1540 Если (FWorldTileInfo* WorldTileInfo = InOuter->GetWorldTileInfo())
1542   Записывает в Linker->Summary.WorldTileInfoDataOffset значение (int32)Linker->Tell()
1543   Операция — Record << SA_VALUE(TEXT("WorldLevelInfo"), *WorldTileInfo)
```

<a id="sym-1247458"></a>

## UE::SavePackageUtilities::TryHashFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1547 · function

```
bool UE::SavePackageUtilities::TryHashFile(FStringView Filename,FIoHash & OutHash,int64 Offset,int64 Size)
```

AST · строки 1547–1558

```
1549 Объявляет — FBlake3 Builder;
1550 Если (!TryHashFile(Filename, Builder, Offset, Size))
1552   Записывает в OutHash значение FIoHash::Zero
1553   Возвращает false
1556 Записывает в OutHash значение FIoHash(Builder.Finalize())
1557 Возвращает true
```

<a id="sym-1247459"></a>

## UPackage::WaitForAsyncFileWrites

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1562 · function

```
void UPackage::WaitForAsyncFileWrites()
```

AST · строки 1562–1570

```
1564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackage::WaitForAsyncFileWrites)
1566 Цикл с условием — while (OutstandingAsyncWrites.GetValue())
1568   Вызывает FPlatformProcess::Sleep(0.0f)
```

<a id="sym-1247460"></a>

## UPackage::HasAsyncFileWrites

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1572 · function

```
bool UPackage::HasAsyncFileWrites()
```

AST · строки 1572–1575

```
1574 Возвращает OutstandingAsyncWrites.GetValue() > 0
```

<a id="sym-1247461"></a>

## UPackage::IsEmptyPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1577 · function

```
bool UPackage::IsEmptyPackage(UPackage * Package,const UObject * LastReferencer)
```

AST · строки 1577–1606

```
1580 Если ( Package != nullptr )
1583   Если ( !Package->IsFullyLoaded() )
1585     Вызывает Package->FullyLoad()
1588   Объявляет — bool bIsEmpty = true;
1589   Вызывает ForEachObjectWithPackage(Package, [LastReferencer, &bIsEmpty](UObject* InObject) { // if the package contains at least one object that has asset registry data and isn't the `LastReferencer` consider it not empty
			if (InObject->IsAsset() && InObject != LastReferencer)
			{
				bIsEmpty = false;
				// we can break out of the iteration as soon as we find one valid object
				return false;
			}
			return true;
		// Don't consider transient, class default or garbage objects }, EGetObjectsFlags::None, RF_Transient | RF_ClassDefaultObject, EInternalObjectFlags::Garbage)
1601   Возвращает bIsEmpty
1605 Возвращает false
```

<a id="sym-1247462"></a>

## UPackage::IsEmptyPackage::__anone20a02d30a02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1590 · function

```
UPackage::IsEmptyPackage::__anone20a02d30a02(UObject* InObject)
```

Лямбда AST · строки 1590–1600

```
1589 Захват лямбды — [LastReferencer, &bIsEmpty]
1592 Если (InObject->IsAsset() && InObject != LastReferencer)
1594   Записывает в bIsEmpty значение false
1596   Возвращает false
1598 Возвращает true
```

<a id="sym-1247463"></a>

## UE::AssetRegistry::WritePackageData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1612 · function

```
void UE::AssetRegistry::WritePackageData(FStructuredArchiveRecord & ParentRecord,bool bIsCooking,const UPackage * Package,FLinkerSave * Linker,const TSet<TObjectPtr<UObject>> & ImportsUsedInGame,const TSet<FName> & SoftPackagesUsedInGame,const ITargetPlatform * TargetPlatform,TArray<FAssetData> * OutAssetDatas)
```

AST · строки 1612–1628

```
1616 Если (TargetPlatform)
1618   Объявляет — FArchiveCookContext CookContext(const_cast<UPackage*>(Package), UE::Cook::ECookType::Unknown, UE::Cook::ECookingDLC::Unknown, TargetPlatform, nullptr /* CookInfo */);
1620   Вызывает WritePackageData(ParentRecord, &CookContext, Package, Linker, ImportsUsedInGame, SoftPackagesUsedInGame, OutAssetDatas, true /* bProceduralSave */)
1623 Иначе
1625   Вызывает WritePackageData(ParentRecord, nullptr, Package, Linker, ImportsUsedInGame, SoftPackagesUsedInGame, OutAssetDatas, false/* bProceduralSave */)
```

<a id="sym-1247464"></a>

## UE::AssetRegistry::WritePackageData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1630 · function

```
void UE::AssetRegistry::WritePackageData(FStructuredArchiveRecord & ParentRecord,FArchiveCookContext * CookContext,const UPackage * Package,FLinkerSave * Linker,const TSet<TObjectPtr<UObject>> & ImportsUsedInGame,const TSet<FName> & SoftPackagesUsedInGame,TArray<FAssetData> * OutAssetDatas,bool bProceduralSave)
```

AST · строки 1630–1646

```
1634 Объявляет — FWritePackageDataArgs Args;
1635 Записывает в Args.ParentRecord значение &ParentRecord
1636 Записывает в Args.Package значение Package
1637 Записывает в Args.Linker значение Linker
1638 Записывает в Args.ImportsUsedInGame значение &ImportsUsedInGame
1639 Записывает в Args.SoftPackagesUsedInGame значение &SoftPackagesUsedInGame
1640 Записывает в Args.bProceduralSave значение bProceduralSave
1641 Записывает в Args.CookContext значение CookContext
1642 Записывает в Args.OutAssetDatas значение OutAssetDatas
1643 Объявляет — TArray<FName> PackageBuildDependencies;
1644 Записывает в Args.PackageBuildDependencies значение &PackageBuildDependencies
1645 Вызывает WritePackageData(Args)
```

<a id="sym-1247465"></a>

## UE::AssetRegistry::WritePackageData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1649 · function

```
void UE::AssetRegistry::WritePackageData(FWritePackageDataArgs & Args)
```

AST · строки 1649–1863

```
1651 Записывает в Args.bProceduralSave значение Args.bProceduralSave || (Args.CookContext != nullptr)
1652 Объявляет — FLinkerSave* Linker = Args.Linker;
1653 Объявляет — IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr();
1658 Объявляет — bool bPreDependencyFormat = false;
1659 Объявляет — bool bWriteAssetsToPackage = true;
1661 Объявляет — bool bFullUpdate = !Args.bProceduralSave;
1662 Объявляет — FCookTagList* CookTagList = nullptr;
1663 Если (Args.CookContext)
1665   Записывает в bPreDependencyFormat значение true
1666   Записывает в bWriteAssetsToPackage значение false
1667   Записывает в CookTagList значение Args.CookContext->GetCookTagList()
1671 Объявляет — FArchive& BinaryArchive = Args.ParentRecord->GetUnderlyingArchive();
1672 Вызывает check(!BinaryArchive.IsTextFormat())
1675 Записывает в Linker->Summary.AssetRegistryDataOffset значение (int32)BinaryArchive.Tell()
1676 Объявляет — FStructuredArchiveRecord AssetRegistryRecord = Args.ParentRecord->EnterField(TEXT("AssetRegistry")).EnterRecord();
1679 Объявляет — int64 OffsetToAssetRegistryDependencyDataOffset = INDEX_NONE;
1680 Если (!bPreDependencyFormat)
1683   Записывает в OffsetToAssetRegistryDependencyDataOffset значение BinaryArchive.Tell()
1684   Объявляет — int64 AssetRegistryDependencyDataOffset = 0;
1685   Операция — AssetRegistryRecord << SA_VALUE(TEXT("AssetRegistryDependencyDataOffset"), AssetRegistryDependencyDataOffset)
1686   Вызывает check(BinaryArchive.Tell() == OffsetToAssetRegistryDependencyDataOffset + sizeof(AssetRegistryDependencyDataOffset))
1689 Объявляет — TArray<UObject*> AssetObjects;
1690 Цикл — for (int32 i = 0; i < Linker->ExportMap.Num(); i++)
1692   Объявляет — FObjectExport& Export = Linker->ExportMap[i];
1693   Если (Export.Object && Export.Object->IsAsset())
1695     Ветка препроцессора — #if WITH_EDITOR
1696       Если (Args.CookContext)
1698         Объявляет — TArray<UObject*> AdditionalObjects;
1699         Вызывает Export.Object->GetAdditionalAssetDataObjectsForCook(*Args.CookContext, AdditionalObjects)
1700         Перебор — for (UObject* Object : AdditionalObjects)
1702           Если (Object->IsAsset())
1704             Вызывает AssetObjects.Add(Object)
1709     Вызывает AssetObjects.Add(Export.Object)
1713 Объявляет — int32 ObjectCountInPackage = bWriteAssetsToPackage ? AssetObjects.Num() : 0;
1714 Объявляет — FStructuredArchive::FArray AssetArray = AssetRegistryRecord.EnterArray(TEXT("TagMap"), ObjectCountInPackage);
1715 Объявляет — FString PackageName = Args.Package->GetName();
1717 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < AssetObjects.Num(); ++ObjectIdx)
1719   Объявляет — const UObject* Object = AssetObjects[ObjectIdx];
1722   Объявляет — FString ObjectPath = Object->GetPathName(Args.Package);
1723   Объявляет — FString ObjectClassName = Object->GetClass()->GetPathName();
1725   Объявляет — FAssetRegistryTagsContextData TagsContextData(Object, EAssetRegistryTagsCaller::SavePackage);
1726   Записывает в TagsContextData.bProceduralSave значение Args.bProceduralSave
1727   Записывает в TagsContextData.TargetPlatform значение nullptr
1728   Если (Args.CookContext)
1730     Записывает в TagsContextData.TargetPlatform значение Args.CookContext->GetTargetPlatform()
1731     Записывает в TagsContextData.CookType значение Args.CookContext->GetCookType()
1732     Записывает в TagsContextData.CookingDLC значение Args.CookContext->GetCookingDLC()
1733     Записывает в TagsContextData.bWantsCookTags значение TagsContextData.CookType == UE::Cook::ECookType::ByTheBook
1735   Записывает в TagsContextData.bFullUpdateRequested значение bFullUpdate
1736   Объявляет — FAssetRegistryTagsContext TagsContext(TagsContextData);
1738   Если (AssetRegistry && !TagsContextData.bFullUpdateRequested)
1740     Объявляет — FAssetData ExistingAssetData;
1741     Если (AssetRegistry->TryGetAssetByObjectPath(FSoftObjectPath(Object), ExistingAssetData) == UE::AssetRegistry::EExists::Exists)
1744       Вызывает TagsContextData.Tags.Reserve(ExistingAssetData.TagsAndValues.Num())
1745       Вызывает ExistingAssetData.TagsAndValues.ForEach( [&TagsContextData](const TPair<FName, FAssetTagValueRef>& Pair) { TagsContextData.Tags.Add(Pair.Key, UObject::FAssetRegistryTag(Pair.Key, Pair.Value.GetStorageString(), UObject::FAssetRegistryTag::TT_Alphabetical)); })
1753   Если (CookTagList)
1755     Объявляет — TArray<FCookTagList::FTagNameValuePair>* CookTags = CookTagList->ObjectToTags.Find(Object);
1756     Если (CookTags)
1758       Перебор — for (FCookTagList::FTagNameValuePair& Pair : *CookTags)
1760         Вызывает TagsContext.AddCookTag(UObject::FAssetRegistryTag(Pair.Key, Pair.Value, UObject::FAssetRegistryTag::TT_Alphabetical))
1766   Вызывает Object->GetAssetRegistryTags(TagsContext)
1768   Объявляет — int32 TagCount = TagsContextData.Tags.Num();
1769   Вызывает TagsContextData.Tags.KeySort(FNameLexicalLess())
1771   Если (bWriteAssetsToPackage)
1773     Объявляет — FStructuredArchive::FRecord AssetRecord = AssetArray.EnterElement().EnterRecord();
1774     Операция — AssetRecord << SA_VALUE(TEXT("Path"), ObjectPath) << SA_VALUE(TEXT("Class"), ObjectClassName)
1776     Объявляет — FStructuredArchive::FMap TagMap = AssetRecord.EnterField(TEXT("Tags")).EnterMap(TagCount);
1778     Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContextData.Tags)
1780       Объявляет — const UObject::FAssetRegistryTag& Tag = TagPair.Value;
1781       Объявляет — FString Key = Tag.Name.ToString();
1782       Объявляет — FString Value = Tag.Value;
1784       Операция — TagMap.EnterElement(Key) << Value
1788   Если (Args.OutAssetDatas)
1790     Объявляет — FAssetDataTagMap TagsAndValues;
1791     Перебор — for (TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContextData.Tags)
1793       Объявляет — UObject::FAssetRegistryTag& Tag = TagPair.Value;
1794       Если (!Tag.Name.IsNone() && !Tag.Value.IsEmpty())
1796         Вызывает TagsAndValues.Add(Tag.Name, MoveTemp(Tag.Value))
1800     Объявляет — const bool bFullObjectPath = ObjectPath.StartsWith(TEXT("/"), ESearchCase::CaseSensitive);
1801     Если (!bFullObjectPath)
1804       Если (!ensureMsgf(!ObjectPath.Contains(TEXT("."), ESearchCase::CaseSensitive), TEXT("Cannot make FAssetData for sub object %s in package %s!"), *ObjectPath, *PackageName))
1807         Переходит к следующей итерации — continue;
1809       Записывает в ObjectPath значение PackageName + TEXT(".") + ObjectPath
1812     Вызывает Args.OutAssetDatas->Emplace(PackageName, ObjectPath, FTopLevelAssetPath(ObjectClassName), MoveTemp(TagsAndValues), Args.Package->GetChunkIDs(), Args.Package->GetPackageFlags())
1816 Если (bPreDependencyFormat)
1819   Завершает вызов без значения
1824 Объявляет — int64 AssetRegistryDependencyDataOffset = Linker->Tell();
1825 Вызывает BinaryArchive.Seek(OffsetToAssetRegistryDependencyDataOffset)
1826 Операция — BinaryArchive << AssetRegistryDependencyDataOffset
1827 Вызывает BinaryArchive.Seek(AssetRegistryDependencyDataOffset)
1829 Объявляет — FStructuredArchiveRecord DependencyDataRecord = Args.ParentRecord->EnterField(TEXT("AssetRegistryDependencyData")).EnterRecord();
1832 Объявляет — TBitArray<> ImportUsedInGameBits;
1833 Объявляет — TBitArray<> SoftPackageUsedInGameBits;
1834 Вызывает ImportUsedInGameBits.Reserve(Linker->ImportMap.Num())
1835 Цикл — for (int32 ImportIndex = 0; ImportIndex < Linker->ImportMap.Num(); ++ImportIndex)
1837   Вызывает ImportUsedInGameBits.Add(Args.ImportsUsedInGame->Contains(Linker->ImportMap[ImportIndex].XObject))
1839 Вызывает SoftPackageUsedInGameBits.Reserve(Linker->SoftPackageReferenceList.Num())
1840 Цикл — for (int32 SoftPackageIndex = 0; SoftPackageIndex < Linker->SoftPackageReferenceList.Num(); ++SoftPackageIndex)
1842   Вызывает SoftPackageUsedInGameBits.Add(Args.SoftPackagesUsedInGame->Contains( Linker->SoftPackageReferenceList[SoftPackageIndex]))
1847 Операция — DependencyDataRecord << SA_VALUE(TEXT("ImportUsedInGame"), ImportUsedInGameBits)
1848 Операция — DependencyDataRecord << SA_VALUE(TEXT("SoftPackageUsedInGame"), SoftPackageUsedInGameBits)
1854 Объявляет — TArray<TPair<FName, uint32>> ExtraPackageDependencies;
1855 Вызывает ExtraPackageDependencies.Reserve(Args.PackageBuildDependencies->Num())
1856 Объявляет — constexpr EExtraDependencyFlags BuildAndPropagate = EExtraDependencyFlags::Build | EExtraDependencyFlags::PropagateManage;
1858 Перебор — for (FName ExtraPackageName : *Args.PackageBuildDependencies)
1860   Вызывает ExtraPackageDependencies.Add({ ExtraPackageName, static_cast<uint32>(BuildAndPropagate) })
1862 Операция — DependencyDataRecord << SA_VALUE(TEXT("ExtraPackageDependencies"), ExtraPackageDependencies)
```

<a id="sym-1247466"></a>

## UE::AssetRegistry::WritePackageData::__anone20a02d30b02

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.cpp, строка 1747 · function

```
UE::AssetRegistry::WritePackageData::__anone20a02d30b02(const TPair<FName, FAssetTagValueRef>& Pair)
```

Лямбда AST · строки 1747–1750

```
1746 Захват лямбды — [&TagsContextData]
1748 Вызывает TagsContextData.Tags.Add(Pair.Key, UObject::FAssetRegistryTag(Pair.Key, Pair.Value.GetStorageString(), UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1247467"></a>

## FLargeMemoryDelete::operator ()

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 47 · function

```
void FLargeMemoryDelete::operator ()(uint8 * Ptr) const
```

AST · строки 47–53

```
49 Если (Ptr)
51   Вызывает FMemory::Free(Ptr)
```

<a id="sym-1247468"></a>

## FScopedSavingFlag::FScopedSavingFlag

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 65 · prototype

```
FScopedSavingFlag::FScopedSavingFlag(bool InSavingConcurrent,UPackage * InSavedPackage)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247450)

<a id="sym-1247469"></a>

## FScopedSavingFlag::~FScopedSavingFlag

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 66 · prototype

```
FScopedSavingFlag::~FScopedSavingFlag()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247451)

<a id="sym-1247470"></a>

## FCanSkipEditorReferencedPackagesWhenCooking::FCanSkipEditorReferencedPackagesWhenCooking

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 77 · prototype

```
FCanSkipEditorReferencedPackagesWhenCooking::FCanSkipEditorReferencedPackagesWhenCooking()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247452)

<a id="sym-1247471"></a>

## FSavePackageOutputFile::FSavePackageOutputFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 85 · function

```
FSavePackageOutputFile::FSavePackageOutputFile(const FString & InTargetPath,FLargeMemoryPtr && MemoryBuffer,const TArray<FFileRegion> & InFileRegions,int64 InDataSize)
```

AST · строки 85–92

```
86 Инициализирует — : TargetPath(InTargetPath) , FileMemoryBuffer(MoveTemp(MemoryBuffer)) , FileRegions(InFileRegions) , DataSize(InDataSize)
90 Пустое тело функции.
```

<a id="sym-1247472"></a>

## FSavePackageOutputFile::FSavePackageOutputFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 95 · function

```
FSavePackageOutputFile::FSavePackageOutputFile(const FString & InTargetPath,const FString & InTempFilePath,int64 InDataSize)
```

AST · строки 95–101

```
96 Инициализирует — : TargetPath(InTargetPath) , TempFilePath(InTempFilePath) , DataSize(InDataSize)
99 Пустое тело функции.
```

<a id="sym-1247473"></a>

## FObjectImportSortHelper::SortImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 132 · prototype

```
void FObjectImportSortHelper::SortImports(FLinkerSave * Linker)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247446)

Комментарий исходника

```
Sorts imports according to the order in which they occur in the list of imports.

@param	Linker				linker containing the imports that need to be sorted
```

<a id="sym-1247474"></a>

## FObjectExportSortHelper::SortExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 146 · prototype

```
void FObjectExportSortHelper::SortExports(FLinkerSave * Linker)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247448)

Комментарий исходника

```
Sorts exports alphabetically.

@param	Linker				linker containing the exports that need to be sorted
```

<a id="sym-1247475"></a>

## UE::SavePackageUtilities::SaveThumbnails

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 157 · prototype

```
void UE::SavePackageUtilities::SaveThumbnails(UPackage * InOuter,FLinkerSave * Linker,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247453)

<a id="sym-1247476"></a>

## UE::SavePackageUtilities::AppendAdditionalData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 170 · prototype

```
ESavePackageResult UE::SavePackageUtilities::AppendAdditionalData(FLinkerSave & Linker,int64 & InOutDataStartOffset,FSavePackageContext * SavePackageContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247454)

Комментарий исходника

```
Used to append additional data to the end of the package file by invoking callbacks stored in the linker.
They may be saved to the end of the file, or to a separate archive passed into the PackageWriter.

@param Linker The linker containing the exports. Provides the list of AdditionalData, and the data may write to it as their target archive.
@param InOutStartOffset In value is the offset in the Linker's archive where the datas will be put. If SavePackageContext settings direct
       the datas to write in a separate archive that will be combined after the linker, the value is the offset after the Linker archive's 
       totalsize and after any previous post-Linker archive data such as BulkDatas.
       Output value is incremented by the number of bytes written the Linker or the separate archive at the end of the linker.
@param SavePackageContext If non-null and configured to require it, data is passed to this PackageWriter on this context rather than appended to the Linker archive.
```

<a id="sym-1247477"></a>

## UE::SavePackageUtilities::CreatePayloadSidecarFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 173 · prototype

```
ESavePackageResult UE::SavePackageUtilities::CreatePayloadSidecarFile(FLinkerSave & Linker,const FPackagePath & PackagePath,const bool bSaveToMemory,FSavePackageOutputFileArray & AdditionalPackageFiles,FSavePackageContext * SavePackageContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247455)

Комментарий исходника

```
Used to create the sidecar file (.upayload) from payloads that have been added to the linker
```

<a id="sym-1247478"></a>

## UE::SavePackageUtilities::SaveMetaData

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 176 · prototype

```
void UE::SavePackageUtilities::SaveMetaData(UPackage * InOuter,FLinkerSave * Linker,FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247456)

<a id="sym-1247479"></a>

## UE::SavePackageUtilities::SaveWorldLevelInfo

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 177 · prototype

```
void UE::SavePackageUtilities::SaveWorldLevelInfo(UPackage * InOuter,FLinkerSave * Linker,FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247457)

<a id="sym-1247480"></a>

## UE::SavePackageUtilities::GetExcludedObjectMarksForTargetPlatform

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 178 · prototype

```
EObjectMark UE::SavePackageUtilities::GetExcludedObjectMarksForTargetPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247397)

<a id="sym-1247481"></a>

## UE::SavePackageUtilities::FindMostLikelyCulprit

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 179 · prototype

```
void UE::SavePackageUtilities::FindMostLikelyCulprit(const TArray<UObject * > & BadObjects,FSaveContext & SaveContext,ESaveRealm HarvestedRealm,UObject * & OutMostLikelyCulprit,UObject * & OutReferencer,const FProperty * & OutReferencerProperty,bool & OutIsCulpritArchetype,FString & OutDiagnosticText)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247398)

<a id="sym-1247482"></a>

## UE::SavePackageUtilities::FinalizeTempOutputFiles

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 189 · prototype

```
ESavePackageResult UE::SavePackageUtilities::FinalizeTempOutputFiles(const FPackagePath & PackagePath,const FSavePackageOutputFileArray & OutputFiles,const FDateTime & FinalTimeStamp)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247400)

Комментарий исходника

```
Search 'OutputFiles' for output files that were saved to the temp directory and move those files
to their final location. Output files that were not saved to the temp directory will be ignored.

If errors are encountered then the original state of the package will be restored and should continue to work.
```

<a id="sym-1247483"></a>

## UE::SavePackageUtilities::WriteToFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 191 · prototype

```
void UE::SavePackageUtilities::WriteToFile(const FString & Filename,const uint8 * InDataPtr,int64 InDataSize)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247401)

<a id="sym-1247484"></a>

## UE::SavePackageUtilities::AsyncWriteFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 192 · prototype

```
void UE::SavePackageUtilities::AsyncWriteFile(FLargeMemoryPtr Data,const int64 DataSize,const TCHAR * Filename,EAsyncWriteOptions Options,TArrayView<const FFileRegion> InFileRegions)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247402)

<a id="sym-1247485"></a>

## UE::SavePackageUtilities::AsyncWriteFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 193 · prototype

```
void UE::SavePackageUtilities::AsyncWriteFile(EAsyncWriteOptions Options,FSavePackageOutputFile & File)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247404)

<a id="sym-1247486"></a>

## UE::SavePackageUtilities::TryHashFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 196 · prototype

```
bool UE::SavePackageUtilities::TryHashFile(FStringView Filename,HashBuilderType & Builder,int64 Offset=0,int64 Size=-1)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247496)

<a id="sym-1247487"></a>

## UE::SavePackageUtilities::TryHashFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 197 · prototype

```
bool UE::SavePackageUtilities::TryHashFile(FStringView Filename,FIoHash & OutHash,int64 Offset=0,int64 Size=-1)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247458)

<a id="sym-1247488"></a>

## UE::SavePackageUtilities::GetCDOSubobjects

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 199 · prototype

```
void UE::SavePackageUtilities::GetCDOSubobjects(UObject * CDO,TArray<UObject * > & Subobjects)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247405)

<a id="sym-1247489"></a>

## UE::SavePackageUtilities::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 208 · prototype

```
UE::SavePackageUtilities::ENUM_CLASS_FLAGS(EEditorOnlyObjectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1247490"></a>

## UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 211 · prototype

```
bool UE::SavePackageUtilities::CanStripEditorOnlyImportsAndExports()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247406)

<a id="sym-1247491"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 214 · prototype

```
bool UE::SavePackageUtilities::IsEditorOnlyObjectInternal(const UObject * InObject,EEditorOnlyObjectFlags Flags,TFunctionRef<UE::SavePackageUtilities::EEditorOnlyObjectResult (const UObject *)> LookupInCache,TFunctionRef<void (const UObject *,bool)> AddToCache)
```

Комментарий исходника

```
Returns result of IsEditorOnlyObjectInternal if Engine:[Core.System]:CanStripEditorOnlyExportsAndImports (ini) is set to true
```

<a id="sym-1247492"></a>

## UE::SavePackageUtilities::IsEditorOnlyObjectInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 217 · prototype

```
bool UE::SavePackageUtilities::IsEditorOnlyObjectInternal(const UObject * InObject,EEditorOnlyObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247442)

<a id="sym-1247493"></a>

## UE::SavePackageUtilities::HarvestCookRuntimeDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 220 · prototype

```
void UE::SavePackageUtilities::HarvestCookRuntimeDependencies(FObjectSaveContextData & Data,UObject * HarvestReferencesFrom)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247426)

<a id="sym-1247494"></a>

## FSavePackageStats::AddSavePackageStats

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 244 · prototype

```
void FSavePackageStats::AddSavePackageStats(FCookStatsManager::AddStatFuncRef AddStat)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247382)

<a id="sym-1247495"></a>

## FSavePackageStats::MergeStats

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 245 · prototype

```
void FSavePackageStats::MergeStats(const TMap<FName,FArchiveDiffStats> & ToMerge)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247386)

<a id="sym-1247496"></a>

## UE::SavePackageUtilities::TryHashFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 259 · function

```
bool UE::SavePackageUtilities::TryHashFile(FStringView Filename,HashBuilderType & Builder,int64 Offset,int64 Size)
```

AST · строки 259–265

```
261 Возвращает FFileHelper::LoadFileInBlocks(Filename, [&Builder](FMemoryView Block) { Builder.Update(Block); }, Offset, Size)
```

<a id="sym-1247497"></a>

## UE::SavePackageUtilities::TryHashFile::__anon07065b380102

Source/Runtime/CoreUObject/Private/UObject/SavePackage/SavePackageUtilities.h, строка 262 · function

```
UE::SavePackageUtilities::TryHashFile::__anon07065b380102(FMemoryView Block)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [&Builder]
263 Вызывает Builder.Update(Block)
```

<a id="sym-1247498"></a>

## UPackage::SavePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 75 · function

```
bool UPackage::SavePackage(UPackage * InOuter,UObject * InAsset,const TCHAR * Filename,const FSavePackageArgs & SaveArgs)
```

AST · строки 75–79

```
77 Объявляет — const FSavePackageResultStruct Result = Save(InOuter, InAsset, Filename, SaveArgs);
78 Возвращает Result == ESavePackageResult::Success
```

<a id="sym-1247499"></a>

## FSavePackageContext::~FSavePackageContext

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 81 · function

```
FSavePackageContext::~FSavePackageContext()
```

AST · строки 81–84

```
83 Операция — delete PackageWriter
```

<a id="sym-1247500"></a>

## GetOutputCookingWarnings

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 88 · prototype

```
bool GetOutputCookingWarnings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1247501"></a>

## __anone0e448bf0111::WriteAdditionalFiles

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 115 · prototype

```
ESavePackageResult __anone0e448bf0111::WriteAdditionalFiles(FSaveContext & SaveContext,FScopedSlowTask & SlowTask,int64 & VirtualExportsFileOffset)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247562)

<a id="sym-1247502"></a>

## __anone0e448bf0111::ReturnSuccessOrCancel

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 117 · function

```
ESavePackageResult __anone0e448bf0111::ReturnSuccessOrCancel()
```

AST · строки 117–120

```
119 Возвращает !GWarn->ReceivedUserCancel() ? ESavePackageResult::Success : ESavePackageResult::Canceled
```

<a id="sym-1247503"></a>

## __anone0e448bf0111::ValidatePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 122 · function

```
ESavePackageResult __anone0e448bf0111::ValidatePackage(FSaveContext & SaveContext)
```

AST · строки 122–283

```
124 Вызывает SCOPED_SAVETIMER(UPackage_ValidatePackage)
127 Если (!FPlatformProperties::HasEditorOnlyData())
129   Возвращает ESavePackageResult::Error
133 Если (UE::IsSavingPackage() && !SaveContext.IsConcurrent())
135   Вызывает ensureMsgf(false, TEXT("Recursive SavePackage() is not supported"))
136   Возвращает ESavePackageResult::Error
139 Объявляет — FString FilenameStr(SaveContext.GetFilename());
142 Если (SaveContext.IsCooking())
144   Ветка препроцессора — #if WITH_EDITORONLY_DATA
148     Если (SaveContext.IsStripEditorOnly())
151       Если (SaveContext.GetPackage()->HasAnyPackageFlags(PKG_EditorOnly))
153         Вызывает UE_CLOGF(SaveContext.IsGenerateSaveError(), LogSavePackage, Verbose, "Package marked as editor-only: %ls. Package will not be saved.", *SaveContext.GetPackage()->GetName())
154         Возвращает ESavePackageResult::ContainsEditorOnlyData
160 Объявляет — UObject* Asset = SaveContext.GetAsset();
161 Если (Asset)
164   Если (!Asset->IsInPackage(SaveContext.GetPackage()))
166     Если (SaveContext.IsGenerateSaveError() && SaveContext.GetError())
168       Объявляет — FFormatNamedArguments Arguments;
169       Вызывает Arguments.Add(TEXT("Name"), FText::FromString(FilenameStr))
170       Объявляет — FText ErrorText = FText::Format(NSLOCTEXT("SavePackage2", "AssetSaveNotInPackage", "The Asset '{Name}' being saved is not in the provided package."), Arguments);
171       Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorText.ToString())
173     Возвращает ESavePackageResult::Error
178   Объявляет — EObjectFlags TopLevelFlags = SaveContext.GetTopLevelFlags();
179   Если (!SaveContext.IsCooking() && TopLevelFlags != RF_NoFlags && !Asset->HasAnyFlags(TopLevelFlags))
181     Если (SaveContext.IsFixupStandaloneFlags() && !Asset->GetExternalPackage() && EnumHasAnyFlags(TopLevelFlags, RF_Standalone))
183       Вызывает UE_LOGF(LogSavePackage, Warning, "The Asset %ls being saved is missing the RF_Standalone flag; adding it.", *Asset->GetPathName())
184       Вызывает Asset->SetFlags(RF_Standalone)
185       Вызывает check(Asset->HasAnyFlags(TopLevelFlags))
187     Иначе
189       Объявляет — FFormatNamedArguments Arguments;
190       Вызывает Arguments.Add(TEXT("Name"), FText::FromString(Asset->GetPathName()))
191       Операция — static_assert(sizeof(TopLevelFlags) <= sizeof(uint32), "Expect EObjectFlags to be uint32");
192       Вызывает Arguments.Add(TEXT("Flags"), FText::FromString(FString::Printf(TEXT("%x"), (uint32)TopLevelFlags)))
193       Объявляет — FText ErrorText;
194       Если (!Asset->GetExternalPackage() && EnumHasAnyFlags(TopLevelFlags, RF_Standalone))
196         Записывает в ErrorText значение FText::Format(NSLOCTEXT("SavePackage2", "AssetSaveMissingStandaloneFlag", "The Asset {Name} being saved does not have any of the provided object flags (0x{Flags}); saving the package would cause data loss. Run with -dpcvars=save.FixupStandaloneFlags=1 to add the RF_Standalone flag."), Arguments)
199       Иначе
201         Записывает в ErrorText значение FText::Format(NSLOCTEXT("SavePackage2", "AssetSaveMissingTopLevelFlags", "The Asset {Name} being saved does not have any of the provided object flags (0x{Flags}); saving the package would cause data loss."), Arguments)
204       Если (SaveContext.IsGenerateSaveError() && SaveContext.GetError())
206         Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorText.ToString())
208       Иначе
210         Вызывает UE_LOGF(LogSavePackage, Warning, "%ls", *ErrorText.ToString())
213       Возвращает ESavePackageResult::Error
219 Если (!SaveContext.IsCooking() && FCoreUObjectDelegates::IsPackageOKToSaveDelegate.IsBound())
221   Объявляет — bool bIsOKToSave = FCoreUObjectDelegates::IsPackageOKToSaveDelegate.Execute(SaveContext.GetPackage(), SaveContext.GetFilename(), SaveContext.GetError());
222   Если (!bIsOKToSave)
224     Если (SaveContext.IsGenerateSaveError())
226       Объявляет — FFormatNamedArguments Arguments;
227       Вызывает Arguments.Add(TEXT("Name"), FText::FromString(FilenameStr))
228       Объявляет — FText FormatText = SaveContext.GetPackage()->ContainsMap() ? NSLOCTEXT("SavePackage2", "MapSaveNotAllowed", "Map '{Name}' is not allowed to save (see log for reason)") : NSLOCTEXT("SavePackage2", "AssetSaveNotAllowed", "Asset '{Name}' is not allowed to save (see log for reason)");
231       Объявляет — FText ErrorText = FText::Format(FormatText, Arguments);
232       Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorText.ToString())
234     Возвращает ESavePackageResult::Error
239 Если (!SaveContext.GetPackage()->IsFullyLoaded())
241   Если (SaveContext.IsGenerateSaveError())
244     Объявляет — FFormatNamedArguments Arguments;
245     Вызывает Arguments.Add(TEXT("Name"), FText::FromString(FilenameStr))
246     Объявляет — FText FormatText = SaveContext.GetPackage()->ContainsMap() ? NSLOCTEXT("SavePackage2", "CannotSaveMapPartiallyLoaded", "Map '{Name}' cannot be saved as it has only been partially loaded") : NSLOCTEXT("SavePackage2", "CannotSaveAssetPartiallyLoaded", "Asset '{Name}' cannot be saved as it has only been partially loaded");
249     Объявляет — FText ErrorText = FText::Format(FormatText, Arguments);
250     Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorText.ToString())
252   Возвращает ESavePackageResult::Error
256 Если (SaveContext.IsWarningLongFilename())
258   Объявляет — int32 MaxFilenameLength = FPlatformMisc::GetMaxPathLength();
261   Объявляет — FString BaseFilename = FPaths::GetBaseFilename(FilenameStr);
262   Объявляет — FString CleanBaseFilename = BaseFilename;
263   Если (CleanBaseFilename.Find("_LOC_") == BaseFilename.Len() - 8)
265     Записывает в CleanBaseFilename значение BaseFilename.LeftChop(8)
267   Если (CleanBaseFilename.Len() > MaxFilenameLength)
269     Если (SaveContext.IsGenerateSaveError())
271       Объявляет — FFormatNamedArguments Arguments;
272       Вызывает Arguments.Add(TEXT("FileName"), FText::FromString(BaseFilename))
273       Вызывает Arguments.Add(TEXT("MaxLength"), FText::AsNumber(MaxFilenameLength))
274       Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *FText::Format(NSLOCTEXT("Core", "Error_FilenameIsTooLongForCooking", "Filename '{FileName}' is too long; this may interfere with cooking for consoles. Unreal filenames should be no longer than {MaxLength} characters."), Arguments).ToString())
276     Иначе
278       Вызывает UE_LOGF(LogSavePackage, Warning, "%ls", *FString::Printf(TEXT("Filename is too long (%d characters); this may interfere with cooking for consoles. Unreal filenames should be no longer than %d characters. Filename value: %s"), BaseFilename.Len(), MaxFilenameLength, *BaseFilename))
282 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247504"></a>

## __anone0e448bf0111::EnsurePackageLocalization

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 285 · function

```
void __anone0e448bf0111::EnsurePackageLocalization(UPackage * InPackage,const FSaveContext & InSaveContext)
```

AST · строки 285–306

```
287 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
288   Если (GIsEditor)
290     Объявляет — bool bAlwaysResetPackageLocIdOnSave = false;
291     Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("bAlwaysResetPackageLocIdOnSave"), bAlwaysResetPackageLocIdOnSave, GEditorIni)
292     Если (bAlwaysResetPackageLocIdOnSave && !InSaveContext.IsCooking())
296       Вызывает TextNamespaceUtil::ResetPackageNamespace(InPackage)
298     Иначе
302       Вызывает TextNamespaceUtil::EnsurePackageNamespace(InPackage)
```

<a id="sym-1247505"></a>

## __anone0e448bf0111::PreSavePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 308 · function

```
void __anone0e448bf0111::PreSavePackage(FSaveContext & SaveContext)
```

AST · строки 308–319

```
310 Ветка препроцессора — #if WITH_EDITOR
313   Объявляет — UPackage* Package = SaveContext.GetPackage();
314   Если (!SaveContext.ShouldKeepPersistentGUID() && !Package->GetLoadedPath().IsEmpty() && Package->GetLoadedPath() != SaveContext.GetTargetPackagePath())
316     Вызывает Package->SetPersistentGuid(FGuid::NewGuid())
```

<a id="sym-1247506"></a>

## __anone0e448bf0111::RoutePresave

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 321 · function

```
ESavePackageResult __anone0e448bf0111::RoutePresave(FSaveContext & SaveContext)
```

AST · строки 321–391

```
323 Вызывает SCOPED_SAVETIMER(UPackage_RoutePresave)
328 Объявляет — TArray<UObject*> ObjectsInPackage;
329 Вызывает GetObjectsWithPackage(SaveContext.GetPackage(), ObjectsInPackage)
331 Объявляет — FObjectSaveContextData& ObjectSaveContext = SaveContext.GetObjectSaveContext();
332 Перебор — for (UObject* Object : ObjectsInPackage)
336   Если (!SaveContext.IsUnsaveable(Object, SaveContext.GetCachedObjectStatus(Object), false/*bEmitWarning*/))
338     Записывает в ObjectSaveContext.Object значение Object
339     Если (SaveContext.IsCooking() && Object->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
341       Объявляет — FArchiveObjectCrc32 CrcArchive;
342       Записывает в CrcArchive.ArIsFilterEditorOnly значение true
343       Объявляет — FString PathNameBefore = Object->GetPathName();
344       Объявляет — int32 Before = CrcArchive.Crc32(Object);
345       Вызывает UE::SavePackageUtilities::CallPreSave(Object, ObjectSaveContext)
346       Ветка препроцессора — #if WITH_EDITOR
347         Вызывает UE::SavePackageUtilities::CallCookEventPlatformCookDependencies(Object, ObjectSaveContext)
349       Объявляет — int32 After = CrcArchive.Crc32(Object);
351       Если (Before != After)
353         Объявляет — FString PathNameAfter = Object->GetPathName();
354         Если (PathNameBefore == PathNameAfter)
356           Вызывает UE_ASSET_LOG( LogSavePackage, Warning, Object, TEXT("Non-deterministic cook warning - PreSave() has modified %s '%s' - a resave may be required"), Object->HasAnyFlags(RF_ClassDefaultObject) ? TEXT("CDO") : TEXT("archetype"), *Object->GetName() )
365         Иначе
367           Объявляет — UObject* ObjectUsedToReport = Object->IsInPackage(SaveContext.GetPackage()) ? Object : SaveContext.GetPackage();
368           Вызывает UE_ASSET_LOG( LogSavePackage, Warning, ObjectUsedToReport, TEXT("Non-deterministic cook warning - PreSave() has renamed %s '%s' to %s - a resave may be required"), Object->HasAnyFlags(RF_ClassDefaultObject) ? TEXT("CDO") : TEXT("archetype"), *PathNameBefore, *PathNameAfter )
380     Иначе
382       Вызывает UE::SavePackageUtilities::CallPreSave(Object, ObjectSaveContext)
383       Ветка препроцессора — #if WITH_EDITOR
384         Вызывает UE::SavePackageUtilities::CallCookEventPlatformCookDependencies(Object, ObjectSaveContext)
390 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247507"></a>

## __anone0e448bf0111::HarvestPackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 393 · function

```
AUTORTFM_DISABLE ESavePackageResult __anone0e448bf0111::HarvestPackage(FSaveContext & SaveContext)
```

AST · строки 393–579

```
395 Вызывает SCOPED_SAVETIMER(UPackage_Save_HarvestPackage)
397 Объявляет — FPackageHarvester Harvester(SaveContext);
398 Объявляет — EObjectFlags TopLevelFlags = SaveContext.GetTopLevelFlags();
399 Объявляет — UObject* Asset = SaveContext.GetAsset();
401 Объявляет — auto TryHarvestRootObject = [&Harvester, &SaveContext](UObject* InRoot) { // ForEachObjectWithPackage will filter out Transient objects but not objects with the bForceTransient Save Override // Perform one more check to cover this case UE::SavePackageUtilities::FObjectStatus& ObjectStatus = SaveContext.GetCachedObjectStatus(InRoot); if (SaveContext.IsTransient(InRoot, ObjectStatus)) { return; } Harvester.TryHarvestExport(InRoot, ObjectStatus); // if we are automatically generating an optional package output, re-harvest objects with that realm as the default if (SaveContext.IsSaveAutoOptional()) { //@todo: FH: the top level might have to be altered to use the editor one when auto harvesting optional data FSaveContext::FSetSaveRealmToSaveScope RealmScope(SaveContext, ESaveRealm::Optional); Harvester.TryHarvestExport(InRoot, ObjectStatus); } };
422 Если (TopLevelFlags == RF_NoFlags)
424   Вызывает TryHarvestRootObject(Asset)
427 Иначе
429   Вызывает ForEachObjectWithPackage(SaveContext.GetPackage(), [&TryHarvestRootObject, TopLevelFlags](UObject* InObject) { if (InObject->HasAnyFlags(TopLevelFlags)) { TryHarvestRootObject(InObject); } return true; }, EGetObjectsFlags::IncludeNestedObjects, RF_Transient)
438 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
439   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
440   Если (Verse::VPackage* VersePackage = Verse::GlobalProgram->LookupPackage(Context, SaveContext.GetPackage()))
442     Вызывает Harvester.TryHarvestCellExport(VersePackage)
446 Цикл с условием — while (FPackageHarvester::FExportWithContext ExportContext = Harvester.PopExportToProcess())
448   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
449     Если (ExportContext.Export)
451       Вызывает Harvester.ProcessExport(ExportContext)
453     Иначе
453       Если (ExportContext.CellExport)
455         Вызывает Harvester.ProcessCellExport(ExportContext)
457     Ветка препроцессора — #else
458       Вызывает Harvester.ProcessExport(ExportContext)
465 Если (!SaveContext.IsSaveAutoOptional() && SaveContext.IsSaveOptional() && SaveContext.IsCooking() && SaveContext.GetHarvestedRealm(ESaveRealm::Optional).GetExports().Num() && SaveContext.GetHarvestedRealm(ESaveRealm::Game).GetExports().Num())
471   Объявляет — bool bHasNonOptionalSelfReference = false;
472   Объявляет — FHarvestedRealm& OptionalContext = SaveContext.GetHarvestedRealm(ESaveRealm::Optional);
473   Цикл — for (auto It = OptionalContext.GetExports().CreateIterator(); It; ++It)
475     Если (!FPackageHarvester::ShouldObjectBeHarvestedInOptionalRealm(It->Obj, SaveContext))
478       Если (FTaggedExport* GameExport = SaveContext.GetHarvestedRealm(ESaveRealm::Game).GetExports().Find(It->Obj))
484         Вызывает OptionalContext.AddImport(It->Obj)
486         Записывает в bHasNonOptionalSelfReference значение true
487         Вызывает It.RemoveCurrent()
490       Иначе
490         Если (It->bFromOptionalReference)
500           Если (!SaveContext.GetTargetPlatform()->IsServerOnly())
502             Вызывает SaveContext.RecordIllegalReference(nullptr, It->Obj, EIllegalRefReason::ReferenceFromOptionalToMissingGameExport)
503             Вызывает It.RemoveCurrent()
506         Иначе
508           Вызывает It.RemoveCurrent()
513   Если (bHasNonOptionalSelfReference)
515     Вызывает OptionalContext.AddImport(SaveContext.GetPackage())
520 Объявляет — FPackageHarvester::FHarvestScope RootReferenceScope = Harvester.EnterRootReferencesScope();
522 Объявляет — TSet<TObjectPtr<UPackage>>& PrestreamPackages = SaveContext.GetPrestreamPackages();
523 Объявляет — TSet<TObjectPtr<UPackage>> KeptPrestreamPackages;
524 Перебор — for (TObjectPtr<UPackage> Pkg : PrestreamPackages)
527   Если (!SaveContext.IsImport(Pkg))
529     Вызывает KeptPrestreamPackages.Add(Pkg)
530     Операция — Harvester << Pkg
533 Вызывает Exchange(PrestreamPackages, KeptPrestreamPackages)
536 Если (PrestreamPackages.Num() > 0)
538   Вызывает Harvester.HarvestPackageHeaderName(UE::SavePackageUtilities::NAME_PrestreamPackage)
541 Ветка препроцессора — #if WITH_METADATA
543   Если (!SaveContext.IsCooking())
545     Объявляет — FMetaData& PackageMetaData = SaveContext.GetPackage()->GetMetaData();
546     Операция — Harvester << PackageMetaData
551 Если (FWorldTileInfo* WorldTileInfo = SaveContext.GetPackage()->GetWorldTileInfo())
553   Операция — Harvester << *WorldTileInfo
560 Если (!SaveContext.IsFilterEditorOnly())
562   Вызывает Harvester.UsingCustomVersion(FEditorObjectVersion::GUID)
563   Вызывает Harvester.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
565 Вызывает SaveContext.SetCustomVersions(Harvester.GetCustomVersions())
566 Вызывает SaveContext.SetTransientPropertyOverrides(Harvester.ReleaseTransientPropertyOverrides())
568 Если (SaveContext.IsCooking())
570   Вызывает SaveContext.AddExportedClassesToDependencies()
576 Вызывает SaveContext.UpdateEditorRealmPackageBuildDependencies()
578 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247508"></a>

## __anone0e448bf0111::HarvestPackage::__anone0e448bf0202

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 402 · function

```
__anone0e448bf0111::HarvestPackage::__anone0e448bf0202(UObject* InRoot)
```

Лямбда AST · строки 402–419

```
401 Захват лямбды — [&Harvester, &SaveContext]
405 Объявляет — UE::SavePackageUtilities::FObjectStatus& ObjectStatus = SaveContext.GetCachedObjectStatus(InRoot);
406 Если (SaveContext.IsTransient(InRoot, ObjectStatus))
408   Завершает вызов без значения
411 Вызывает Harvester.TryHarvestExport(InRoot, ObjectStatus)
413 Если (SaveContext.IsSaveAutoOptional())
416   Объявляет — FSaveContext::FSetSaveRealmToSaveScope RealmScope(SaveContext, ESaveRealm::Optional);
417   Вызывает Harvester.TryHarvestExport(InRoot, ObjectStatus)
```

<a id="sym-1247509"></a>

## __anone0e448bf0111::HarvestPackage::__anone0e448bf0302

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 430 · function

```
__anone0e448bf0111::HarvestPackage::__anone0e448bf0302(UObject* InObject)
```

Лямбда AST · строки 430–436

```
429 Захват лямбды — [&TryHarvestRootObject, TopLevelFlags]
431 Если (InObject->HasAnyFlags(TopLevelFlags))
433   Вызывает TryHarvestRootObject(InObject)
435 Возвращает true
```

<a id="sym-1247510"></a>

## __anone0e448bf0111::ValidateRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 581 · function

```
ESavePackageResult __anone0e448bf0111::ValidateRealms(FSaveContext & SaveContext)
```

AST · строки 581–655

```
583 Вызывает SCOPED_SAVETIMER(UPackage_Save_ValidateRealms)
584 Если (SaveContext.GetIllegalReferences().Num())
586   Перебор — for (const FIllegalReference& Reference : SaveContext.GetIllegalReferences())
588     Объявляет — FString ErrorMessage;
589     Выбор ветви — switch (Reference.Reason)
591       Ветка EIllegalRefReason::ReferenceToOptional
592         Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: Non-optional object (%s) has a reference to optional object (%s). Only optional objects can refer to other optional objects."), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"))
596         Выходит из ближайшего цикла или switch — break;
597       Ветка EIllegalRefReason::ReferenceFromOptionalToMissingGameExport
598         Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: Optional object (%s) has a reference to cooked object (%s) which is missing. Non optional objects referenced by optional objects needs to be present in cooked data."), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"))
602         Выходит из ближайшего цикла или switch — break;
603       Ветка EIllegalRefReason::UnsaveableClass
604         Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: Object (%s) is an export but is an instance of class (%s) which is unsaveable: %s"), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"), *Reference.FormatStringArg)
609         Выходит из ближайшего цикла или switch — break;
610       Ветка EIllegalRefReason::UnsaveableOuter
611         Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: Object (%s) is an export but is a subobject of (%s) which is unsaveable: %s"), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"), *Reference.FormatStringArg)
616         Выходит из ближайшего цикла или switch — break;
617       Ветка EIllegalRefReason::ExternalPackage
618         Если (Reference.From && Reference.To && Reference.From->GetOutermostObject() == Reference.To->GetOutermostObject() && SaveContext.IsCooking())
620           Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: export (%s) has a reference to export (%s) which still has its external package set to (%s)."), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"), !Reference.FormatStringArg.IsEmpty() ? *Reference.FormatStringArg : TEXT("Unknown"))
626         Иначе
628           Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: export (%s) has a reference to import (%s), but the import is in ExternalPackage (%s) which was marked unsaveable."), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"), !Reference.FormatStringArg.IsEmpty() ? *Reference.FormatStringArg : TEXT("Unknown"))
634         Выходит из ближайшего цикла или switch — break;
635       Ветка default
636         Записывает в ErrorMessage значение FString::Printf(TEXT("Can't save %s: Unknown Illegal reference from object (%s) to object (%s)"), SaveContext.GetFilename(), Reference.From ? *Reference.From->GetPathName() : TEXT("Unknown"), Reference.To ? *Reference.To->GetPathName() : TEXT("Unknown"))
642     Если (SaveContext.IsGenerateSaveError())
644       Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorMessage)
646     Иначе
648       Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *ErrorMessage)
652   Возвращает ESavePackageResult::Error
654 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247511"></a>

## __anone0e448bf0111::ValidateExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 657 · function

```
ESavePackageResult __anone0e448bf0111::ValidateExports(FSaveContext & SaveContext)
```

AST · строки 657–827

```
659 Вызывает SCOPED_SAVETIMER(UPackage_Save_ValidateExports)
662 Если (SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional)
665   Если (SaveContext.GetExports().Num() == 0)
667     Возвращает ESavePackageResult::EmptyRealm
669   Возвращает ReturnSuccessOrCancel()
674 Если (SaveContext.GetExports().Num() == 0 && SaveContext.GetCellExports().Num() == 0)
676   Вызывает UE_CLOGF(SaveContext.IsGenerateSaveError(), LogSavePackage, Verbose, "No exports found (or all exports are editor-only) for %ls. Package will not be saved.", SaveContext.GetFilename())
677   Возвращает SaveContext.IsCooking() ? ESavePackageResult::ContainsEditorOnlyData : ESavePackageResult::Error
681 Объявляет — UObject* Asset = SaveContext.GetAsset();
682 Если (Asset)
684   Если (!SaveContext.GetExports().Contains(FTaggedExport{ Asset }) && SaveContext.GetTopLevelFlags() != RF_NoFlags && !Asset->HasAnyFlags(SaveContext.GetTopLevelFlags()))
687     Объявляет — FString ErrorMessage = FString::Printf( TEXT("The asset to save %s in package %s does not contain any of the provided object flags."), *Asset->GetName(), *SaveContext.GetPackage()->GetName());
690     Если (SaveContext.IsGenerateSaveError())
692       Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorMessage)
694     Иначе
696       Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *ErrorMessage)
698     Возвращает ESavePackageResult::Error
703 Если (SaveContext.GetPackage()->ContainsMap())
705   Объявляет — bool bContainsMap = false;
706   Перебор — for (const FTaggedExport& Export : SaveContext.GetExports())
708     Объявляет — UObject* Object = Export.Obj;
710     Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object))
712       Записывает в Object значение Redirector->DestinationObject
714     Если (Object)
716       Объявляет — FName ClassName = Object->GetClass()->GetFName();
717       Обновляет bContainsMap операцией |= с (ClassName == UE::SavePackageUtilities::NAME_World || ClassName == UE::SavePackageUtilities::NAME_Level)
720   Если (!bContainsMap)
722     Вызывает ensureMsgf(false, TEXT("Attempting to save a map package '%s' that does not contain a map object."), *SaveContext.GetPackage()->GetName())
723     Вызывает UE_LOGF(LogSavePackage, Error, "Attempting to save a map package '%ls' that does not contain a map object.", *SaveContext.GetPackage()->GetName())
725     Если (SaveContext.IsGenerateSaveError())
727       Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *FText::Format(NSLOCTEXT("Core", "SavePackageNoMap", "Attempting to save a map asset '{0}' that does not contain a map object"), FText::FromString(SaveContext.GetFilename())).ToString())
729     Возвращает ESavePackageResult::Error
734 Ветка препроцессора — #if WITH_EDITOR
735   Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled())
737     Если (!UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled(UE::FPropertyBagRepository::EPlaceholderObjectFeature::AllowSavingPlaceholderExports))
739       Объявляет — TArray<const UObject*, TInlineAllocator<16>> PlaceholderExports;
740       Объявляет — const TSet<FTaggedExport>& AllExports = SaveContext.GetExports();
741       Перебор — for (const FTaggedExport& Export : AllExports)
743         Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject(Export.Obj))
745           Вызывает PlaceholderExports.Add(Export.Obj)
747         Иначе
747           Если (const UStruct* TypeExport = Cast<UStruct>(Export.Obj))
749             Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderType(TypeExport))
751               Вызывает PlaceholderExports.Add(TypeExport)
756       Если (PlaceholderExports.Num() == AllExports.Num())
759         Возвращает ESavePackageResult::ContainsEditorOnlyData
761       Иначе
761         Если (PlaceholderExports.Num() > 0)
763           Перебор — for (const UObject* PlaceholderExport : PlaceholderExports)
765             Вызывает check(PlaceholderExport)
766             Объявляет — UObject* Outer = PlaceholderExport->GetOuter();
767             Объявляет — FString ErrorMessage = FString::Printf(TEXT("Saving illegal placeholder object in package '%s'. Object Name '%s', Class '%s', Outer '%s', Outer Class '%s', Full Path '%s'. You might have unresolved classes or compilation failures to fix."), *SaveContext.GetPackage()->GetName(), *PlaceholderExport->GetName(), *PlaceholderExport->GetClass()->GetName(), Outer ? *Outer->GetName() : TEXT("None"), Outer ? *Outer->GetClass()->GetName() : TEXT("None"), *PlaceholderExport->GetFullName());
768             Если (SaveContext.IsGenerateSaveError())
770               Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorMessage)
772             Иначе
774               Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *ErrorMessage)
778           Возвращает ESavePackageResult::Error
785 Если (SaveContext.HasExternalExportValidations())
787   Объявляет — TSet<UObject*> Exports;
788   Вызывает Algo::Transform(SaveContext.GetExports(), Exports, [](const FTaggedExport& InExport) { return InExport.Obj; })
790   Объявляет — FExportsValidationContext::EFlags Flags = SaveContext.IsCooking() ? FExportsValidationContext::EFlags::IsCooking : FExportsValidationContext::EFlags::None;
793   Объявляет — FOutputDevice* OutputDevice = SaveContext.IsGenerateSaveError() ? SaveContext.GetError() : nullptr;
794   Перебор — for (const TFunction<FSavePackageSettings::ExternalExportValidationFunc>& ValidateExport : SaveContext.GetExternalExportValidations())
796     Записывает в SaveContext.Result значение ValidateExport({ SaveContext.GetPackage(), Exports, SaveContext.GetObjectSaveContext().SaveOverrides, Flags, SaveContext.GetTargetPlatform(), OutputDevice })
797     Если (SaveContext.Result != ESavePackageResult::Success)
799       Возвращает SaveContext.Result
805 Ветка препроцессора — #if WITH_EDITOR && !UE_FNAME_OUTLINE_NUMBER
806   Если (GetOutputCookingWarnings())
810     Если (SaveContext.NameExists(NAME_UniqueObjectNameForCooking))
812       Объявляет — const FNameEntryId UniqueObjectNameForCookingComparisonId = NAME_UniqueObjectNameForCooking.GetComparisonIndex();
813       Перебор — for (const FTaggedExport& Export : SaveContext.GetExports())
815         Объявляет — const FName NameInUse = Export.Obj->GetFName();
816         Если (NameInUse.GetComparisonIndex() == UniqueObjectNameForCookingComparisonId)
818           Объявляет — UObject* Outer = Export.Obj->GetOuter();
819           Вызывает UE_LOGF(LogSavePackage, Warning, "Saving object into cooked package %ls which was created at cook time, Object Name %ls, Full Path %ls, Class %ls, Outer %ls, Outer class %ls", SaveContext.GetFilename(), *NameInUse.ToString(), *Export.Obj->GetFullName(), *Export.Obj->GetClass()->GetName(), Outer ? *Outer->GetName() : TEXT("None"), Outer ? *Outer->GetClass()->GetName() : TEXT("None"))
826 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247512"></a>

## __anone0e448bf0111::ValidateExports::__anone0e448bf0402

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 788 · function

```
__anone0e448bf0111::ValidateExports::__anone0e448bf0402(const FTaggedExport& InExport)
```

Лямбда AST · строки 788–788

```
788 Захват лямбды — []
788 Возвращает InExport.Obj
```

<a id="sym-1247513"></a>

## __anone0e448bf0111::ValidateIllegalReferences

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 829 · function

```
ESavePackageResult __anone0e448bf0111::ValidateIllegalReferences(FSaveContext & SaveContext,TArray<UObject * > & PrivateObjects,TArray<UObject * > & PrivateContentObjects,TArray<UObject * > & ObjectsInOtherMaps,ESaveRealm HarvestedRealm)
```

AST · строки 829–905

```
833 Объявляет — FFormatNamedArguments Args;
835 Объявляет — TArray<UObject*>* ObjectsToCheck = nullptr;
836 Объявляет — FString ErrorPrologue;
837 Объявляет — FString ErrorEpilogue;
840 Если (ObjectsInOtherMaps.Num() > 0)
842   Записывает в ObjectsToCheck значение &ObjectsInOtherMaps
843   Записывает в ErrorPrologue значение FString::Printf(TEXT("Can't save '%s': Illegal reference to private object: "), SaveContext.GetFilename())
844   Записывает в ErrorEpilogue значение FString(" (private object belongs to an external map).")
846 Иначе
846   Если (PrivateObjects.Num() > 0)
848     Записывает в ObjectsToCheck значение &PrivateObjects
849     Записывает в ErrorPrologue значение FString::Printf(TEXT("Can't save '%s': Illegal reference to private object: "), SaveContext.GetFilename())
850     Записывает в ErrorEpilogue значение FString(".")
852   Иначе
852     Если (PrivateContentObjects.Num() > 0)
854       Записывает в ObjectsToCheck значение &PrivateContentObjects
855       Записывает в ErrorPrologue значение FString::Printf(TEXT("Can't save package: PKG_NotExternallyReferenceable: Package '%s' imports object: "), SaveContext.GetFilename())
856       Записывает в ErrorEpilogue значение FString(", which is in a different mount point and its package is marked as PKG_NotExternallyReferenceable.")
859 Если (ObjectsToCheck)
861   Объявляет — UObject* MostLikelyCulprit = nullptr;
862   Объявляет — UObject* Referencer = nullptr;
863   Объявляет — const FProperty* ReferencerProperty = nullptr;
864   Объявляет — bool IsCulpritArchetype;
865   Объявляет — FString CulpritDiagnostics;
866   Вызывает UE::SavePackageUtilities::FindMostLikelyCulprit(*ObjectsToCheck, SaveContext, HarvestedRealm, MostLikelyCulprit, Referencer, ReferencerProperty, IsCulpritArchetype, CulpritDiagnostics)
869   Объявляет — UObject* ReferencerOuter = Referencer ? Referencer->GetOuter() : nullptr;
871   Объявляет — FString ReferencerStr = Referencer ? Referencer->GetName() : TEXT("Unknown referencer");
872   Объявляет — FString ReferencerPropertyStr = ReferencerProperty ? *ReferencerProperty->GetName() : TEXT("Unknown property");
873   Объявляет — FString CulpritStr = MostLikelyCulprit ? *MostLikelyCulprit->GetFullName() : TEXT("Unknown");
874   Объявляет — FString ReferencerOuterStr = ReferencerOuter ? ReferencerOuter->GetPathName() : TEXT("Unknown owner");
876   Объявляет — FString ReferenceDescription;
878   Если (IsCulpritArchetype)
880     Записывает в ReferenceDescription значение FString::Printf(TEXT("'%s' referenced because it is an archetype object"), *CulpritStr)
882   Иначе
884     Записывает в ReferenceDescription значение FString::Printf(TEXT("'%s' referenced by '%s' (at '%s') in its '%s' property"), *CulpritStr, *ReferencerStr, *ReferencerOuterStr, *ReferencerPropertyStr)
888   Объявляет — FString ErrorMessage = FString::Printf(TEXT("%s%s%s"), *ErrorPrologue, *ReferenceDescription, *ErrorEpilogue);
890   Вызывает UE_LOGF(LogSavePackage, Warning, "%ls", *CulpritDiagnostics)
891   Если (SaveContext.IsGenerateSaveError())
893     Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *ErrorMessage)
895   Иначе
897     Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *ErrorMessage)
899   Возвращает ESavePackageResult::Error
901 Иначе
903   Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247514"></a>

## __anone0e448bf0111::ValidateImports

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 907 · function

```
ESavePackageResult __anone0e448bf0111::ValidateImports(FSaveContext & SaveContext)
```

AST · строки 907–1115

```
909 Вызывает SCOPED_SAVETIMER(UPackage_Save_ValidateImports)
911 Объявляет — TArray<UObject*> TopLevelObjects;
912 Объявляет — UPackage* Package = SaveContext.GetPackage();
913 Вызывает GetObjectsWithPackage(Package, TopLevelObjects, EGetObjectsFlags::None)
914 Объявляет — auto IsInAnyTopLevelObject = [&TopLevelObjects](UObject* InObject) -> bool { for (UObject* TopObject : TopLevelObjects) { if (InObject->IsInOuter(TopObject)) { return true; } } return false; };
925 Объявляет — auto AnyTopLevelObjectIsIn = [&TopLevelObjects](UObject* InObject) -> bool { for (UObject* TopObject : TopLevelObjects) { if (TopObject->IsInOuter(InObject)) { return true; } } return false; };
936 Объявляет — auto AnyTopLevelObjectHasSameOutermostObject = [&TopLevelObjects](UObject* InObject) -> bool { UObject* Outermost = InObject->GetOutermostObject(); for (UObject* TopObject : TopLevelObjects) { if (TopObject->GetOutermostObject() == Outermost) { return true; } } return false; };
949 Объявляет — auto IsSourcePackageReferenceAllowed = [](UPackage* InSourcePackage, UPackage* InImportPackage) -> bool { #if WITH_EDITORONLY_DATA // Generated packages must have the same persistent GUID as their source package if (InSourcePackage->GetPersistentGuid() == InImportPackage->GetPersistentGuid()) { // Generated packages can reference into their source package, or into other generated packages of the same source if (InSourcePackage->HasAnyPackageFlags(PKG_CookGenerated)) { return true; } } #endif return false; };
965 Объявляет — auto IsMapReferenceAllowed = [&SaveContext](UObject* InImport) -> bool { // If we have at least one export that is outered to an object in the import's package, consider the reference as allowed. // Ideally, we would like to only allow imports from exports that shares an outer in the same package, but this will be ok // for now. for (const FTaggedExport& Export : SaveContext.GetExports()) { if (Export.Obj->GetOuter()->GetPackage() == InImport->GetPackage()) { return true; } } if (!InImport->HasAnyFlags(RF_Public)) { return false; } // If we have a public import from a map (i.e. the world) only redirector are allowed to have a hard reference for (const auto& Pair : SaveContext.GetObjectDependencies()) { if (Pair.Key->GetClass() != UObjectRedirector::StaticClass()) { if (Pair.Value.Contains(InImport)) { return false; } } } return true; };
997 Объявляет — FString PackageName = Package->GetName();
1000 Объявляет — TArray<UObject*> PrivateObjects;
1001 Объявляет — TArray<UObject*> PrivateContentObjects;
1002 Объявляет — TArray<UObject*> ObjectsInOtherMaps;
1003 Объявляет — const TSet<TObjectPtr<UObject>>& Imports = SaveContext.GetImports();
1004 Объявляет — ESaveRealm HarvestedRealm = SaveContext.GetCurrentHarvestingRealm();
1005 Объявляет — const TSet<TObjectPtr<UObject>>& DirectImports = SaveContext.GetDirectImports();
1006 Вызывает UE_COOK_RESULTPROJECTION_SCOPED(UE::Cook::ResultProjection::PackageAndClass)
1007 Перебор — for (const TObjectPtr<UObject>& Import : Imports)
1009   Объявляет — TObjectPtr<UPackage> ImportPackage = Import.GetPackage();
1011   Вызывает ensureAlwaysMsgf(SaveContext.NameExists(Import.GetFName()) , TEXT("Missing import name %s while saving package %s. Did you rename an import during serialization?"), *Import->GetName(), *PackageName)
1013   Вызывает ensureAlwaysMsgf(SaveContext.NameExists(ImportPackage.GetFName()) , TEXT("Missing import package name %s while saving package %s. Did you rename an import during serialization?"), *ImportPackage->GetName(), *PackageName)
1015   Вызывает ensureAlwaysMsgf(SaveContext.NameExists(Import.GetClass()->GetFName()) , TEXT("Missing import class name %s while saving package %s"), *Import->GetClass()->GetName(), *PackageName)
1017   Вызывает ensureAlwaysMsgf(SaveContext.NameExists(Import.GetClass()->GetOuter()->GetFName()) , TEXT("Missing import class package name %s while saving package %s"), *Import.GetClass()->GetOuter()->GetName(), *PackageName)
1021   Если (SaveContext.IsPrestreamPackage(ImportPackage))
1023     Вызывает ensureAlwaysMsgf(Import == ImportPackage, TEXT("Found an import refrence %s in a prestream package %s while saving package %s"), *Import.GetName(), *ImportPackage.GetName(), *PackageName)
1025     Вызывает UE_LOGF(LogSavePackage, Display, "Prestreaming package %ls ", *ImportPackage.GetPathName())
1026     Переходит к следующей итерации — continue;
1030   Объявляет — const bool bWrongImport = Import->GetOuter() && Import->GetOuter()->IsInPackage(SaveContext.GetPackage()) && Import->GetExternalPackage() == nullptr // The optional context will have import that are actually in the same package, similar to external package && SaveContext.GetCurrentHarvestingRealm() != ESaveRealm::Optional;
1035   Если (bWrongImport)
1037     Если (!SaveContext.IsTransient(Import) || !Import->IsNative())
1039       Вызывает UE_LOGF(LogSavePackage, Warning, "Bad Object=%ls", *Import->GetFullName())
1041     Иначе
1047       Вызывает check(SaveContext.IsTransient(Import->GetOuter()) && Import->GetOuter()->IsNative())
1050   Вызывает check(!bWrongImport || SaveContext.IsTransient(Import) || Import->IsNative())
1053   Если ((!SaveContext.IsCooking() || SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional) && (IsInAnyTopLevelObject(Import) || AnyTopLevelObjectIsIn(Import) || AnyTopLevelObjectHasSameOutermostObject(Import)))
1056     Переходит к следующей итерации — continue;
1060   Если (!IsSourcePackageReferenceAllowed(Package, ImportPackage))
1063     Если (ImportPackage->ContainsMap() && !IsMapReferenceAllowed(Import))
1065       Вызывает ObjectsInOtherMaps.Add(Import)
1068     Если (!Import->HasAnyFlags(RF_Public) && (!SaveContext.IsCooking() || !ImportPackage->HasAnyPackageFlags(PKG_CompiledIn)))
1070       Вызывает PrivateObjects.Add(Import)
1077   Если ((ImportPackage->GetAssetAccessSpecifier() == EAssetAccessSpecifier::Private) && DirectImports.Contains(Import))
1079     Объявляет — FName MountPointName = FPackageName::GetPackageMountPoint(PackageName);
1081     Объявляет — FName ImportMountPointName = FPackageName::GetPackageMountPoint(FNameBuilder(ImportPackage->GetFName()).ToView());
1083     Если (!MountPointName.IsNone() && !ImportMountPointName.IsNone())
1085       Если (MountPointName != ImportMountPointName)
1087         Вызывает PrivateContentObjects.Add(Import)
1090     Иначе
1092       Вызывает PrivateContentObjects.Add(Import)
1096 Если (PrivateObjects.Num() > 0 || PrivateContentObjects.Num() > 0 || ObjectsInOtherMaps.Num() > 0)
1098   Возвращает ValidateIllegalReferences(SaveContext, PrivateObjects, PrivateContentObjects, ObjectsInOtherMaps, HarvestedRealm)
1102 Если (SaveContext.HasExternalImportValidations())
1104   Перебор — for (const TFunction<FSavePackageSettings::ExternalImportValidationFunc>& ValidateImport : SaveContext.GetExternalImportValidations())
1106     Записывает в SaveContext.Result значение ValidateImport({ SaveContext.GetPackage(), SaveContext.GetImports(), SaveContext.IsGenerateSaveError() ? SaveContext.GetError() : nullptr })
1107     Если (SaveContext.Result != ESavePackageResult::Success)
1109       Возвращает SaveContext.Result
1114 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247515"></a>

## __anone0e448bf0111::ValidateImports::__anone0e448bf0502

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 915 · function

```
bool __anone0e448bf0111::ValidateImports::__anone0e448bf0502(UObject* InObject)
```

Лямбда AST · строки 915–924

```
914 Захват лямбды — [&TopLevelObjects]
916 Перебор — for (UObject* TopObject : TopLevelObjects)
918   Если (InObject->IsInOuter(TopObject))
920     Возвращает true
923 Возвращает false
```

<a id="sym-1247516"></a>

## __anone0e448bf0111::ValidateImports::__anone0e448bf0602

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 926 · function

```
bool __anone0e448bf0111::ValidateImports::__anone0e448bf0602(UObject* InObject)
```

Лямбда AST · строки 926–935

```
925 Захват лямбды — [&TopLevelObjects]
927 Перебор — for (UObject* TopObject : TopLevelObjects)
929   Если (TopObject->IsInOuter(InObject))
931     Возвращает true
934 Возвращает false
```

<a id="sym-1247517"></a>

## __anone0e448bf0111::ValidateImports::__anone0e448bf0702

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 937 · function

```
bool __anone0e448bf0111::ValidateImports::__anone0e448bf0702(UObject* InObject)
```

Лямбда AST · строки 937–948

```
936 Захват лямбды — [&TopLevelObjects]
938 Объявляет — UObject* Outermost = InObject->GetOutermostObject();
939 Перебор — for (UObject* TopObject : TopLevelObjects)
941   Если (TopObject->GetOutermostObject() == Outermost)
943     Возвращает true
946 Возвращает false
```

<a id="sym-1247518"></a>

## __anone0e448bf0111::ValidateImports::__anone0e448bf0802

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 950 · function

```
bool __anone0e448bf0111::ValidateImports::__anone0e448bf0802(UPackage* InSourcePackage, UPackage* InImportPackage)
```

Лямбда AST · строки 950–963

```
949 Захват лямбды — []
951 Ветка препроцессора — #if WITH_EDITORONLY_DATA
953   Если (InSourcePackage->GetPersistentGuid() == InImportPackage->GetPersistentGuid())
956     Если (InSourcePackage->HasAnyPackageFlags(PKG_CookGenerated))
958       Возвращает true
962 Возвращает false
```

<a id="sym-1247519"></a>

## __anone0e448bf0111::ValidateImports::__anone0e448bf0902

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 966 · function

```
bool __anone0e448bf0111::ValidateImports::__anone0e448bf0902(UObject* InImport)
```

Лямбда AST · строки 966–995

```
965 Захват лямбды — [&SaveContext]
970 Перебор — for (const FTaggedExport& Export : SaveContext.GetExports())
972   Если (Export.Obj->GetOuter()->GetPackage() == InImport->GetPackage())
974     Возвращает true
978 Если (!InImport->HasAnyFlags(RF_Public))
980   Возвращает false
984 Перебор — for (const auto& Pair : SaveContext.GetObjectDependencies())
986   Если (Pair.Key->GetClass() != UObjectRedirector::StaticClass())
988     Если (Pair.Value.Contains(InImport))
990       Возвращает false
994 Возвращает true
```

<a id="sym-1247520"></a>

## __anone0e448bf0111::CreateLinker

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1117 · function

```
ESavePackageResult __anone0e448bf0111::CreateLinker(FSaveContext & SaveContext)
```

AST · строки 1117–1240

```
1119 Вызывает SCOPED_SAVETIMER(UPackage_Save_CreateLinkerSave)
1120 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(SaveContext.GetFilename());
1122 Объявляет — const bool bIsOptionalRealm = SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional;
1123 Объявляет — const bool bByteSwapping = SaveContext.IsForceByteSwapping();
1124 Объявляет — const bool bSaveUnversioned = SaveContext.IsSaveUnversionedNative();
1125 Объявляет — UPackage* const Package = SaveContext.GetPackage();
1126 Объявляет — const FName PackageName = Package->GetFName();
1127 Объявляет — IPackageWriter* PackageWriter = SaveContext.GetPackageWriter();
1129 Объявляет — TPimplPtr<FLinkerSave> LinkerSave = MakePimpl<FLinkerSave>(Package);
1130 Если (SaveContext.IsGenerateSaveError())
1132   Вызывает LinkerSave->SetOutputDevice(SaveContext.GetError())
1134 Вызывает LinkerSave->AssignSaveContext(&SaveContext)
1135 Вызывает LinkerSave->SetTransientPropertyOverrides(SaveContext.GetTransientPropertyOverrides())
1136 Записывает в LinkerSave->bUpdatingLoadedPath значение SaveContext.IsUpdatingLoadedPath()
1137 Записывает в LinkerSave->bProceduralSave значение SaveContext.IsProceduralSave()
1138 Записывает в LinkerSave->bRehydratePayloads значение SaveContext.ShouldRehydratePayloads()
1140 Если (PackageWriter)
1142   Вызывает check(!SaveContext.IsTextFormat())
1144   Объявляет — uint16 MultiOutputIndex = bIsOptionalRealm ? 1 : 0;
1145   Объявляет — TUniquePtr<FLargeMemoryWriter> ExportsArchive = PackageWriter->CreateLinkerArchive(PackageName, SaveContext.GetAsset(), MultiOutputIndex);
1147   Вызывает LinkerSave->AssignSaver(ExportsArchive.Release(), bByteSwapping, bSaveUnversioned)
1148   Вызывает SaveContext.SetFormatter(MakeUnique<FBinaryArchiveFormatter>(*LinkerSave))
1150 Иначе
1152   Вызывает check(!SaveContext.IsCooking())
1153   Вызывает check(!bIsOptionalRealm)
1155   Если (SaveContext.IsSaveToMemory())
1157     Вызывает check(!SaveContext.IsTextFormat())
1159     Объявляет — TUniquePtr<FLargeMemoryWriter> ExportsArchive(new FLargeMemoryWriter( 0 /* PreAllocateBytes */, false /* bPersistent */, // LinkerSave wraps this archive and reports Persistent=true *PackageName.ToString()));
1163     Вызывает LinkerSave->AssignSaver(ExportsArchive.Release(), bByteSwapping, bSaveUnversioned)
1164     Вызывает SaveContext.SetFormatter(MakeUnique<FBinaryArchiveFormatter>(*LinkerSave))
1166   Иначе
1166     Если (!SaveContext.IsTextFormat())
1171       Объявляет — FString TempFilename = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), *BaseFilename.Left(32));
1172       Вызывает SaveContext.SetTempFilename(TempFilename)
1173       Если (!LinkerSave->TryAssignFileSaver(TempFilename, bByteSwapping, bSaveUnversioned))
1175         Объявляет — FFormatNamedArguments Arguments;
1176         Вызывает Arguments.Add(TEXT("Name"), FText::FromString(*TempFilename))
1177         Объявляет — FText ErrorText = FText::Format( NSLOCTEXT("SavePackage", "CouldNotCreateSaveFile", "Could not create temporary save filename {Name}."), Arguments);
1180         Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *ErrorText.ToString())
1181         Если (SaveContext.IsGenerateSaveError())
1183           Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Error, TEXT("%s"), *ErrorText.ToString())
1185         Возвращает ESavePackageResult::Error
1187       Вызывает SaveContext.SetFormatter(MakeUnique<FBinaryArchiveFormatter>(*LinkerSave))
1189     Иначе
1191       Ветка препроцессора — #if !WITH_TEXT_ARCHIVE_SUPPORT
1192         Вызывает UE_LOGF(LogSavePackage, Error, "Could not save package to text format. Text Archive Support is not compiled into this version of the editor executable.")
1193         Возвращает ESavePackageResult::Error
1194         Ветка препроцессора — #else
1198           Объявляет — FString TempFilename = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), *BaseFilename.Left(32));
1199           Вызывает SaveContext.SetTempFilename(TempFilename)
1200           Если (!LinkerSave->TryAssignFileSaver(TempFilename, bByteSwapping, bSaveUnversioned))
1202             Вызывает UE_LOGF(LogSavePackage, Error, "Could not create temporary save filename %ls.", *TempFilename)
1203             Возвращает ESavePackageResult::Error
1206           Объявляет — FString TextFormatTempFilename = TempFilename + FPackageName::GetTextAssetPackageExtension();
1207           Вызывает SaveContext.SetTextFormatTempFilename(TextFormatTempFilename)
1208           Вызывает SaveContext.SetTextFormatArchive(TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*TextFormatTempFilename)))
1209           Объявляет — TUniquePtr<FJsonArchiveOutputFormatter> OutputFormatter = MakeUnique<FJsonArchiveOutputFormatter>(*SaveContext.GetTextFormatArchive());
1210           Вызывает OutputFormatter->SetObjectIndicesMap(&LinkerSave->ObjectIndicesMap)
1211           Вызывает SaveContext.SetFormatter(MoveTemp(OutputFormatter))
1217 Если ((SaveContext.GetSaveArgs().SaveFlags & SAVE_BulkDataByReference) != 0)
1219   Если (const FLinkerLoad* LinkerLoad = FLinkerLoad::FindExistingLinkerForPackage(Package))
1221     Объявляет — const UE::FPackageTrailer* Trailer = LinkerLoad->GetPackageTrailer();
1222     Если (Trailer && Trailer->GetNumPayloads(UE::EPayloadStorageType::Any) > 0)
1224       Записывает в LinkerSave->PackageTrailerBuilder значение UE::FPackageTrailerBuilder::CreateReferenceToTrailer( *Trailer, PackageName.ToString())
1231 Иначе
1231   Если (!SaveContext.IsProceduralSave() && !SaveContext.IsTextFormat())
1233     Записывает в LinkerSave->PackageTrailerBuilder значение MakeUnique<UE::FPackageTrailerBuilder>(PackageName.ToString())
1237 Вызывает SaveContext.SetLinker(MoveTemp(LinkerSave))
1238 Вызывает SaveContext.SetStructuredArchive(MakeUnique<FStructuredArchive>(*SaveContext.GetFormatter()))
1239 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247521"></a>

## __anone0e448bf0111::FNameEntryIdSortHelper::operator ()

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1245 · function

```
bool __anone0e448bf0111::FNameEntryIdSortHelper::operator ()(FNameEntryId A,FNameEntryId B) const
```

AST · строки 1245–1252

```
1247 Если (A == B)
1247   Возвращает false
1250 Если (int32 Compare = A.CompareLexical(B))
1250   Возвращает Compare < 0
1251 Возвращает A.CompareLexicalSensitive(B) < 0
```

<a id="sym-1247522"></a>

## __anone0e448bf0111::BuildLinker

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1255 · function

```
ESavePackageResult __anone0e448bf0111::BuildLinker(FSaveContext & SaveContext)
```

AST · строки 1255–1776

```
1258 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
1261 Вызывает Linker->Summary.SetCustomVersionContainer(SaveContext.GetCustomVersions())
1263 Вызывает Linker->SetPortFlags(UE::SavePackageUtilities::Private::GetSavePackagePortFlags())
1264 Если (SaveContext.IsSaveAutoOptional() && SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional)
1267   Вызывает Linker->SetFilterEditorOnly(false)
1269 Иначе
1271   Вызывает Linker->SetFilterEditorOnly(SaveContext.IsFilterEditorOnly())
1273 Вызывает Linker->SetSavePackageData(&SaveContext.GetArchiveSavePackageData())
1275 Объявляет — bool bUseUnversionedProperties = SaveContext.IsSaveUnversionedProperties();
1276 Вызывает Linker->SetUseUnversionedPropertySerialization(bUseUnversionedProperties)
1278 Ветка препроцессора — #if WITH_EDITOR
1279   Если (SaveContext.IsCooking())
1281     Вызывает Linker->SetDebugSerializationFlags(DSF_EnableCookerWarnings | Linker->GetDebugSerializationFlags())
1282     Вызывает Linker->SetSaveBulkDataToSeparateFiles(true)
1284     Если (const ITargetPlatform* TargetPlatform = SaveContext.GetTargetPlatform())
1286       Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::MemoryMappedFiles))
1288         Объявляет — int64 MemoryMapAlignment = GMemoryMappedBulkDataAlignment > 0 ? GMemoryMappedBulkDataAlignment : TargetPlatform->GetMemoryMappingAlignment();
1289         Вызывает Linker->SetMemoryMapAlignment(MemoryMapAlignment)
1291       Вызывает Linker->SetFileRegionsEnabled(TargetPlatform->SupportsFeature(ETargetPlatformFeatures::CookFileRegionMetadata))
1294   Иначе
1294     Если (SaveContext.GetPackageWriter() && SaveContext.GetSavePackageContext() && SaveContext.GetSavePackageContext()->PackageWriterCapabilities.bDeclareRegionForEachAdditionalFile)
1297       Вызывает Linker->SetFileRegionsEnabled(true)
1298       Вызывает Linker->SetDeclareRegionForEachAdditionalFile(true)
1301 Если (SaveContext.IsCooking() == false)
1303   Объявляет — const bool bSaveBulkDataByReference = (SaveContext.GetSaveArgs().SaveFlags & SAVE_BulkDataByReference) != 0;
1304   Вызывает Linker->SetSaveBulkDataByReference(bSaveBulkDataByReference)
1308 Вызывает SaveContext.UpdatePackageLinkerVersions()
1311 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1312   Записывает в Linker->Summary.PersistentGuid значение SaveContext.GetPackage()->GetPersistentGuid()
1314 Записывает в Linker->Summary.Generations значение TArray<FGenerationInfo>{ FGenerationInfo(0, 0) }
1315 Если (SaveContext.IsProceduralSave())
1319   Записывает в Linker->Summary.SavedByEngineVersion значение FEngineVersion()
1320   Записывает в Linker->Summary.CompatibleWithEngineVersion значение FEngineVersion()
1325 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildNameMap)
1326 Объявляет — const TSet<FNameEntryId>& NamesReferencedFromExportData = SaveContext.GetNamesReferencedFromExportData();
1327 Объявляет — TSet<FNameEntryId>& NamesReferencedFromPackageHeader = SaveContext.GetNamesReferencedFromPackageHeader();
1329 Вызывает Linker->NameMap.Reserve(NamesReferencedFromExportData.Num() + NamesReferencedFromPackageHeader.Num())
1330 Перебор — for (FNameEntryId NameEntryId : NamesReferencedFromExportData)
1332   Вызывает Linker->NameMap.Add(NameEntryId)
1334 Перебор — for (FNameEntryId NameEntryId : NamesReferencedFromPackageHeader)
1336   Если (!NamesReferencedFromExportData.Contains(NameEntryId))
1338     Вызывает Linker->NameMap.Add(NameEntryId)
1341 Записывает в Linker->Summary.NameOffset значение 0
1342 Записывает в Linker->Summary.NameCount значение Linker->NameMap.Num()
1343 Записывает в Linker->Summary.NamesReferencedFromExportDataCount значение NamesReferencedFromExportData.Num()
1345 Вызывает Algo::Sort(MakeArrayView(Linker->NameMap.GetData(), Linker->Summary.NamesReferencedFromExportDataCount), FNameEntryIdSortHelper())
1346 Вызывает Algo::Sort(MakeArrayView(Linker->NameMap.GetData() + Linker->Summary.NamesReferencedFromExportDataCount, Linker->Summary.NameCount - Linker->Summary.NamesReferencedFromExportDataCount), FNameEntryIdSortHelper())
1349 Если (!SaveContext.IsTextFormat())
1351   Цикл — for (int32 Index = 0; Index < Linker->NameMap.Num(); ++Index)
1353     Вызывает Linker->NameIndices.Add(Linker->NameMap[Index], Index)
1360 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildSoftObjectPathList)
1361 Записывает в Linker->Summary.SoftObjectPathsOffset значение 0
1362 Записывает в Linker->Summary.SoftObjectPathsCount значение 0
1366 Если (!SaveContext.IsCooking())
1368   Записывает в Linker->SoftObjectPathList значение SaveContext.GetSoftObjectPathList().Array()
1371 Если (!SaveContext.IsTextFormat())
1373   Цикл — for (int32 Index = 0; Index < Linker->SoftObjectPathList.Num(); ++Index)
1375     Вызывает Linker->SoftObjectPathIndices.Add(Linker->SoftObjectPathList[Index], Index)
1382 Записывает в Linker->Summary.GatherableTextDataOffset значение 0
1383 Записывает в Linker->Summary.GatherableTextDataCount значение 0
1384 Если (!SaveContext.IsFilterEditorOnly())
1386   Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildGatherableTextData)
1389   Записывает в SaveContext.GatherableTextResultFlags значение EPropertyLocalizationGathererResultFlags::Empty
1390   Вызывает FPropertyLocalizationDataGatherer(Linker->GatherableTextDataMap, SaveContext.GetPackage(), SaveContext.GatherableTextResultFlags)
1394 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1396   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
1397   Объявляет — TMap<Verse::VCell*, Verse::VUniqueString*> VersePathMap;
1399   Объявляет — TSet<Verse::VPackage*> VersePackages;
1400   Перебор — for (Verse::VCell* Import : SaveContext.GetCellImports())
1402     Вызывает VersePackages.Add(Context.PackageForCell(Import))
1404   Перебор — for (Verse::VCell* Export : SaveContext.GetCellExports())
1406     Если (Export->GetCppClassInfo()->SerializeIdentity)
1408       Если (Verse::VPackage* VersePackage = Context.PackageForCell(Export))
1410         Вызывает VersePackages.Add(VersePackage)
1415   Вызывает VersePathMap.Reserve(SaveContext.GetCellImports().Num() + SaveContext.GetCellExports().Num())
1416   Перебор — for (Verse::VPackage* VersePackage : VersePackages)
1418     Вызывает VersePathMap.Add(VersePackage, &VersePackage->GetRootPath())
1419     Цикл — for (int32 Index = 0; Index < VersePackage->NumDefinitions(); ++Index)
1421       Если (Verse::VCell* Cell = VersePackage->GetDefinition(Index).ExtractCell())
1424         Если (Context.PackageForCell(Cell) == VersePackage)
1426           Объявляет — Verse::VUniqueString* VersePath = &VersePackage->GetDefinitionName(Index);
1427           Вызывает VersePathMap.Add(Cell, VersePath)
1434   Объявляет — auto ProjectVersePath = [](FCellResource& CellResource) { return CellResource.VersePath->AsStringView(); };
1442 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildImportMap)
1443 Вызывает UE_COOK_RESULTPROJECTION_SCOPED(UE::Cook::ResultProjection::PackageAndClass)
1445 Перебор — for (TObjectPtr<UObject> Import : SaveContext.GetImports())
1447   Объявляет — UClass* ImportClass = Import.GetClass();
1448   Объявляет — FName ReplacedName = NAME_None;
1449   Объявляет — FObjectImport& ObjectImport = Linker->ImportMap.Add_GetRef(FObjectImport(Import, ImportClass));
1452   Если (ImportClass->HasAnyClassFlags(CLASS_Optional))
1454     Записывает в ObjectImport.bImportOptional значение true
1458   Если (SaveContext.IsPrestreamPackage(Cast<UPackage>(Import)))
1460     Записывает в ObjectImport.ClassName значение UE::SavePackageUtilities::NAME_PrestreamPackage
1463   Если (ReplacedName != NAME_None)
1465     Записывает в ObjectImport.ObjectName значение ReplacedName
1472 Объявляет — FObjectImportSortHelper ImportSortHelper;
1474 Вызывает SCOPED_SAVETIMER(UPackage_Save_SortImports)
1475 Вызывает ImportSortHelper.SortImports(Linker)
1477 Записывает в Linker->Summary.ImportCount значение Linker->ImportMap.Num()
1479 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1480   Перебор — for (Verse::VCell* const& Import : SaveContext.GetCellImports())
1482     Объявляет — FCellImport& CellImport = Linker->CellImportMap.Add_GetRef(FCellImport(Import));
1483     Вызывает ensure(Import->GetCppClassInfo()->SerializeIdentity)
1484     Записывает в CellImport.VersePath значение VersePathMap[Import]
1486   Вызывает Algo::SortBy(Linker->CellImportMap, ProjectVersePath)
1488 Записывает в Linker->Summary.CellImportCount значение Linker->CellImportMap.Num()
1493 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildExportMap)
1494 Перебор — for (const FTaggedExport& TaggedExport : SaveContext.GetExports())
1496   Объявляет — FObjectExport& Export = Linker->ExportMap.Add_GetRef(FObjectExport(TaggedExport.Obj, TaggedExport.bNotAlwaysLoadedForEditorGame));
1497   Записывает в Export.bGeneratePublicHash значение TaggedExport.bGeneratePublicHash
1499   Если (UPackage* Package = Cast<UPackage>(Export.Object))
1501     Записывает в Export.PackageFlags значение Package->GetPackageFlags()
1510 Объявляет — FObjectExportSortHelper ExportSortHelper;
1512 Вызывает SCOPED_SAVETIMER(UPackage_Save_SortExports)
1513 Вызывает ExportSortHelper.SortExports(Linker)
1515 Записывает в Linker->Summary.ExportCount значение Linker->ExportMap.Num()
1517 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1518   Объявляет — Verse::VUniqueString& EmptyVersePath = Verse::VUniqueString::New(Context, "");
1519   Перебор — for (Verse::VCell* const& Export : SaveContext.GetCellExports())
1521     Объявляет — FCellExport& CellExport = Linker->CellExportMap.Add_GetRef(FCellExport(Export));
1522     Если (Verse::VUniqueString** VersePath = VersePathMap.Find(Export))
1524       Записывает в CellExport.VersePath значение *VersePath
1526     Иначе
1528       Записывает в CellExport.VersePath значение &EmptyVersePath
1531   Вызывает Algo::SortBy(Linker->CellExportMap, ProjectVersePath)
1533 Записывает в Linker->Summary.CellExportCount значение Linker->CellExportMap.Num()
1538 Цикл — for (int32 ExportIndex = 0; ExportIndex < Linker->ExportMap.Num(); ++ExportIndex)
1540   Объявляет — UObject* Object = Linker->ExportMap[ExportIndex].Object;
1541   Вызывает check(Object)
1542   Вызывает Linker->ObjectIndicesMap.Add(Object, FPackageIndex::FromExport(ExportIndex))
1544 Цикл — for (int32 ImportIndex = 0; ImportIndex < Linker->ImportMap.Num(); ++ImportIndex)
1546   Объявляет — UObject* Object = Linker->ImportMap[ImportIndex].XObject;
1547   Вызывает check(Object)
1548   Вызывает Linker->ObjectIndicesMap.Add(Object, FPackageIndex::FromImport(ImportIndex))
1551 Объявляет — int32 CellExportOffset = Linker->ExportMap.Num();
1552 Цикл — for (int32 CellExportIndex = 0; CellExportIndex < Linker->CellExportMap.Num(); ++CellExportIndex)
1554   Объявляет — Verse::VCell* Cell = Linker->CellExportMap[CellExportIndex].Cell;
1555   Вызывает check(Cell)
1556   Вызывает Linker->CellIndicesMap.Add(Cell, FPackageIndex::FromExport(CellExportOffset + CellExportIndex))
1558 Объявляет — int32 CellImportOffset = Linker->ImportMap.Num();
1559 Цикл — for (int32 CellImportIndex = 0; CellImportIndex < Linker->CellImportMap.Num(); ++CellImportIndex)
1561   Объявляет — Verse::VCell* Cell = Linker->CellImportMap[CellImportIndex].Cell;
1562   Вызывает check(Cell)
1563   Вызывает Linker->CellIndicesMap.Add(Cell, FPackageIndex::FromImport(CellImportOffset + CellImportIndex))
1569 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildExportDependsMap)
1571 Вызывает Linker->DependsMap.AddZeroed(Linker->ExportMap.Num())
1572 Цикл — for (int32 ExpIndex = 0; ExpIndex < Linker->ExportMap.Num(); ++ExpIndex)
1574   Объявляет — UObject* Object = Linker->ExportMap[ExpIndex].Object;
1575   Объявляет — TArray<FPackageIndex>& DependIndices = Linker->DependsMap[ExpIndex];
1576   Объявляет — const TSet<TObjectPtr<UObject>>* SrcDepends = SaveContext.GetObjectDependencies().Find(Object);
1577   Вызывает checkf(SrcDepends, TEXT("Couldn't find dependency map for %s"), *Object->GetFullName())
1578   Вызывает DependIndices.Reserve(SrcDepends->Num())
1580   Перебор — for (TObjectPtr<UObject> DependentObject : *SrcDepends)
1582     Объявляет — FPackageIndex DependencyIndex = Linker->ObjectIndicesMap.FindRef(DependentObject);
1585     Вызывает checkf(!DependencyIndex.IsNull(), TEXT("Failed to find dependency index for %s (%s)"), *DependentObject->GetFullName(), *Object->GetFullName())
1588     Вызывает DependIndices.Add(DependencyIndex)
1595 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildSoftPackagesAndSearchableNames)
1596 Записывает в Linker->SoftPackageReferenceList значение SaveContext.GetSoftPackageReferenceList().Array()
1598 Если (!SaveContext.IsFilterEditorOnly())
1601   Перебор — for (TPair<TObjectPtr<UObject>, TArray<FName>>& SearchableNamePair : SaveContext.GetSearchableNamesObjectMap())
1603     Объявляет — const FPackageIndex PackageIndex = Linker->MapObject(SearchableNamePair.Key);
1605     Если (ensureMsgf(!PackageIndex.IsNull(), TEXT("%s: Searchable object %s with is not mapped"), *Linker->LinkerRoot->GetFullName(), *SearchableNamePair.Key->GetFullName()))
1607       Записывает в Linker->SearchableNamesMap.FindOrAdd(PackageIndex) значение MoveTemp(SearchableNamePair.Value)
1611 Вызывает SaveContext.GetSearchableNamesObjectMap().Empty()
1616 Вызывает SCOPED_SAVETIMER(UPackage_Save_MapExportIndices)
1618 Перебор — for (FObjectExport& Export : Linker->ExportMap)
1622   Объявляет — UClass* ObjClass = Export.Object->GetClass();
1623   Если (ObjClass != UClass::StaticClass())
1625     Записывает в Export.ClassIndex значение Linker->MapObject(ObjClass)
1627     Вызывает checkf(!Export.ClassIndex.IsNull(), TEXT("Export %s class is not mapped when saving %s"), *Export.Object->GetFullName(), *Linker->LinkerRoot->GetName())
1629   Иначе
1631     Записывает в Export.ClassIndex значение FPackageIndex()
1634   Если (SaveContext.IsCooking())
1636     Объявляет — UObject* Archetype = Export.Object->GetArchetype();
1637     Вызывает check(Archetype)
1638     Вызывает check(Archetype->IsA(Export.Object->HasAnyFlags(RF_ClassDefaultObject) ? ObjClass->GetSuperClass() : ObjClass))
1639     Записывает в Export.TemplateIndex значение Linker->MapObject(Archetype)
1640     Вызывает UE_CLOGF(Export.TemplateIndex.IsNull(), LogSavePackage, Fatal, "%ls was an archetype of %ls but returned a null index mapping the object.", *Archetype->GetFullName(), *Export.Object->GetFullName())
1641     Вызывает check(!Export.TemplateIndex.IsNull())
1645   Объявляет — UStruct* Struct = Cast<UStruct>(Export.Object);
1646   Если (Struct && Struct->GetSuperStruct() != nullptr)
1648     Записывает в Export.SuperIndex значение Linker->MapObject(Struct->GetSuperStruct())
1649     Вызывает checkf(!Export.SuperIndex.IsNull(), TEXT("Export Struct (%s) of type (%s) inheriting from (%s) of type (%s) has not mapped super struct."), *GetPathNameSafe(Struct), *(Struct->GetClass()->GetName()), *GetPathNameSafe(Struct->GetSuperStruct()), *(Struct->GetSuperStruct()->GetClass()->GetName()) )
1657   Иначе
1659     Записывает в Export.SuperIndex значение FPackageIndex()
1664   Записывает в Export.OuterIndex значение Export.Object->GetOuter() != SaveContext.GetPackage() ? Linker->MapObject(Export.Object->GetOuter()) : FPackageIndex()
1667   Вызывает ensureMsgf(Export.OuterIndex != FPackageIndex() || Export.Object->IsA(UPackage::StaticClass()) || Export.Object->GetOuter() == SaveContext.GetPackage(), TEXT("Export %s has no valid outer!"), *Export.Object->GetPathName())
1670 Перебор — for (FObjectImport& Import : Linker->ImportMap)
1672   Если (Import.XObject)
1675     Если (Import.XObject->GetOuter())
1677       Записывает в Import.OuterIndex значение Linker->MapObject(Import.XObject->GetOuter())
1680       Если (UPackage* ImportPackage = Import.XObject->GetExternalPackage())
1682         Вызывает Import.SetPackageName(ImportPackage->GetFName())
1685       Если (SaveContext.IsCooking())
1688         Вызывает ensureMsgf(Import.OuterIndex != FPackageIndex() || Import.ClassName == NAME_Package, TEXT("Import %s has no valid outer when cooking!"), *Import.XObject->GetPathName())
1692   Иначе
1694     Вызывает checkf(false, TEXT("NULL XObject for import - Object: %s Class: %s"), *Import.ObjectName.ToString(), *Import.ClassName.ToString())
1698 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1700   Если (!SaveContext.IsCooking())
1702     Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildImportTypeHierarchies)
1704     Перебор — for (FObjectExport& Export : Linker->ExportMap)
1706       Если (!Export.ClassIndex.IsNull())
1708         Объявляет — UObject* ClassObject = nullptr;
1709         Если (Export.ClassIndex.IsExport())
1711           Объявляет — FObjectExport& ClassExport = Linker->ExportMap[Export.ClassIndex.ToExport()];
1712           Записывает в ClassObject значение ClassExport.Object
1714         Иначе
1716           Объявляет — FObjectImport& ClassImport = Linker->ImportMap[Export.ClassIndex.ToImport()];
1717           Записывает в ClassObject значение ClassImport.XObject
1720         Если (ClassObject)
1722           Объявляет — UStruct* Struct = Cast<UStruct>(ClassObject);
1723           Если (Struct)
1725             Объявляет — const FPackageIndex PackageIndex = Linker->MapObject(ClassObject);
1727             Если (ensureMsgf(!PackageIndex.IsNull(), TEXT("%s: Struct object: '%s' is not mapped"), *Linker->LinkerRoot->GetFullName(), *Struct->GetFullName()))
1730               Если (!Linker->ImportTypeHierarchies.Contains(PackageIndex))
1734                 Объявляет — const bool bExportHasDynamicImports = ((Export.ObjectFlags & RF_HasDynamicImports) != 0);
1735                 Если (bExportHasDynamicImports || UE::CanCreatePropertyBagPlaceholderForType(Struct->GetClass(), Struct))
1737                   Объявляет — UE::Serialization::Private::FImportTypeHierarchy& ImportTypeHierarchy = Linker->ImportTypeHierarchies.Add(PackageIndex);
1739                   Объявляет — UStruct* SuperStruct = Struct->GetSuperStruct();
1741                   Цикл с условием — while (SuperStruct && (SuperStruct != UObject::StaticClass()))
1743                     Объявляет — UClass* SuperStructClass = SuperStruct->GetClass();
1744                     Объявляет — UPackage* SuperStructPackage = SuperStruct->GetPackage();
1746                     Объявляет — UE::Serialization::Private::FTypeResource SuperType;
1747                     Записывает в SuperType.TypeName значение SuperStruct->GetFName()
1748                     Записывает в SuperType.PackageName значение SuperStructPackage ? SuperStructPackage->GetFName() : NAME_None
1749                     Записывает в SuperType.ClassName значение SuperStructClass ? SuperStructClass->GetFName() : NAME_None
1750                     Записывает в SuperType.ClassPackageName значение (SuperStructClass && SuperStructClass->GetPackage()) ? SuperStructClass->GetPackage()->GetFName() : NAME_None
1752                     Вызывает ImportTypeHierarchy.AddSuperType(MoveTemp(SuperType))
1754                     Записывает в SuperStruct значение SuperStruct->GetSuperStruct()
1766 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1767   Перебор — for (FCellImport& CellImport : Linker->CellImportMap)
1769     Объявляет — Verse::VPackage* VersePackage = Context.PackageForCell(CellImport.Cell);
1770     Записывает в CellImport.PackageIndex значение Linker->MapObject(VersePackage->GetUPackage())
1771     Вызывает ensure(!CellImport.PackageIndex.IsNull())
1775 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247523"></a>

## __anone0e448bf0111::BuildLinker::__anone0e448bf0a02

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1435 · function

```
__anone0e448bf0111::BuildLinker::__anone0e448bf0a02(FCellResource& CellResource)
```

Лямбда AST · строки 1435–1437

```
1434 Захват лямбды — []
1436 Возвращает CellResource.VersePath->AsStringView()
```

<a id="sym-1247524"></a>

## __anone0e448bf0111::GetCellsWithOuter

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1779 · function

```
void __anone0e448bf0111::GetCellsWithOuter(Verse::FAllocationContext Context,FSaveContext & SaveContext,UObject * Outer,TArray<Verse::VCell * > & Stack,TSet<Verse::VCell * > & Results)
```

AST · строки 1779–1821

```
1781 Объявляет — struct FSubCellVisitor : UE::SavePackageUtilities::Private::FArchiveSavePackageCollector { TSet<Verse::VCell*>& SubCells; TArray<Verse::VCell*>& SubCellStack; FSubCellVisitor(FSaveContext& InContext, TSet<Verse::VCell*>& InSubCells, TArray<Verse::VCell*>& InSubCellStack) : FArchiveSavePackageCollector(InContext.GetArchiveSavePackageData(), InContext.IsFilterEditorOnly(), InContext.IsSaveUnversionedProperties(), InContext.IsCooking()) , SubCells(InSubCells) , SubCellStack(InSubCellStack) { } virtual FArchive& operator<<(Verse::VCell*& InCell) override { if (InCell && InCell->GetCppClassInfo()->InstancedCell) { // VObjects representing class instances are not currently instanced from CDOs, // so there is no need to traverse into them here. See VValueObject::InstancedCell. if (Verse::VObject* Object = InCell->DynamicCast<Verse::VObject>(); Object && !Object->IsStruct()) { return *this; } bool bIsAlreadyInSet = false; SubCells.Add(InCell, &bIsAlreadyInSet); if (!bIsAlreadyInSet) { SubCellStack.Push(InCell); } } return *this; } } Visitor{ SaveContext, Results, Stack };
1815 Вызывает Outer->Serialize(Visitor)
1816 Цикл с условием — while (Stack.Num() > 0)
1818   Объявляет — Verse::VCell* SubCell = Stack.Pop(EAllowShrinking::No);
1819   Вызывает SubCell->Serialize(Context, Visitor)
```

<a id="sym-1247525"></a>

## __anone0e448bf0111::GetCellsWithOuter::FSubCellVisitor::FSubCellVisitor

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1786 · function

```
__anone0e448bf0111::GetCellsWithOuter::FSubCellVisitor::FSubCellVisitor(FSaveContext & InContext,TSet<Verse::VCell * > & InSubCells,TArray<Verse::VCell * > & InSubCellStack)
```

AST · строки 1786–1792

```
1787 Инициализирует — : FArchiveSavePackageCollector(InContext.GetArchiveSavePackageData(), InContext.IsFilterEditorOnly(), InContext.IsSaveUnversionedProperties(), InContext.IsCooking()) , SubCells(InSubCells) , SubCellStack(InSubCellStack)
1791 Пустое тело функции.
```

<a id="sym-1247526"></a>

## __anone0e448bf0111::GetCellsWithOuter::FSubCellVisitor::operator <<

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1794 · function

```
FArchive & __anone0e448bf0111::GetCellsWithOuter::FSubCellVisitor::operator <<(Verse::VCell * & InCell)
```

Границы Ctags · строки 1794–1813

```
1796 Если (InCell && InCell->GetCppClassInfo()->InstancedCell)
1800   Если (Verse::VObject* Object = InCell->DynamicCast<Verse::VObject>(); Object && !Object->IsStruct())
1802     Возвращает *this
1805   Объявляет — bool bIsAlreadyInSet = false;
1806   Вызывает SubCells.Add(InCell, &bIsAlreadyInSet)
1807   Если (!bIsAlreadyInSet)
1809     Вызывает SubCellStack.Push(InCell)
1812 Возвращает *this
```

<a id="sym-1247527"></a>

## __anone0e448bf0111::SavePreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1824 · function

```
AUTORTFM_DISABLE void __anone0e448bf0111::SavePreloadDependencies(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 1824–2310

```
1826 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1827   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
1830 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
1831 Объявляет — TArray<UE::SavePackageUtilities::FPreloadDependency>& PreloadDependencies = SaveContext.GetPreloadDependencies();
1833 Объявляет — auto IncludeObjectAsDependency = [Linker, &SaveContext](int32 CallSite, TSet<FPackageIndex>& AddTo, TObjectPtr<UObject> ToTest, UObject* ForObj, bool bMandatory, bool bOnlyIfInLinkerTable) { // Skip transient, editor only, and excluded client/server objects if (ToTest) { TObjectPtr<UPackage> Outermost = ToTest.GetPackage(); check(Outermost); if (Outermost.GetFName() == GLongCoreUObjectPackageName) { return; // We assume nothing in coreuobject ever loads assets in a constructor } FPackageIndex Index = Linker->MapObject(ToTest, false); if (Index.IsNull() && bOnlyIfInLinkerTable) { return; } if (!Index.IsNull() && (SaveContext.IsTransient(ToTest) && !ToTest->IsNative())) { UE_LOGF(LogSavePackage, Warning, "A dependency '%ls' of '%ls' is in the linker table, but is transient. We will keep the dependency anyway (%d).", *ToTest.GetFullName(), *ForObj->GetFullName(), CallSite); } if (!Index.IsNull() && !IsValid(ToTest)) { UE_LOGF(LogSavePackage, Warning, "A dependency '%ls' of '%ls' is in the linker table, but is pending kill or garbage. We will keep the dependency anyway (%d).", *ToTest.GetFullName(), *ForObj->GetFullName(), CallSite); } bool bIncludedInHarvest = SaveContext.IsIncluded(ToTest); if (bMandatory && !bIncludedInHarvest) { UE_LOGF(LogSavePackage, Warning, "A dependency '%ls' of '%ls' was filtered, but is mandatory. This indicates a problem with editor only stripping. We will keep the dependency anyway (%d).", *ToTest.GetFullName(), *ForObj->GetFullName(), CallSite); bIncludedInHarvest = true; } if (bIncludedInHarvest) { if (!Index.IsNull()) { AddTo.Add(Index); return; } else if (!SaveContext.IsUnsaveable(ToTest, SaveContext.GetCachedObjectStatus(ToTest))) { UE_CLOGF(Outermost->HasAnyPackageFlags(PKG_CompiledIn), LogSavePackage, Verbose, "A compiled in dependency '%ls' of '%ls' was not actually in the linker tables and so will be ignored (%d).", *ToTest->GetFullName(), *ForObj->GetFullName(), CallSite); UE_CLOGF(!Outermost->HasAnyPackageFlags(PKG_CompiledIn), LogSavePackage, Fatal, "A dependency '%ls' of '%ls' was not actually in the linker tables and so will be ignored (%d).", *ToTest->GetFullName(), *ForObj->GetFullName(), CallSite); } } check(!bMandatory); } };
1880 Объявляет — auto IncludeIndexAsDependency = [Linker](TSet<FPackageIndex>& AddTo, FPackageIndex Dep) { if (!Dep.IsNull()) { UObject* ToTest = Dep.IsExport() ? Linker->Exp(Dep).Object : Linker->Imp(Dep).XObject; if (ToTest) { UPackage* Outermost = ToTest->GetOutermost(); if (Outermost && Outermost->GetFName() != GLongCoreUObjectPackageName) // We assume nothing in coreuobject ever loads assets in a constructor { AddTo.Add(Dep); } } } };
1896 Записывает в Linker->Summary.PreloadDependencyOffset значение (int32)Linker->Tell()
1897 Записывает в Linker->Summary.PreloadDependencyCount значение -1
1899 Если (SaveContext.IsCooking())
1901   Записывает в Linker->Summary.PreloadDependencyCount значение 0
1903   Объявляет — FStructuredArchive::FStream DepedenciesStream = StructuredArchiveRoot.EnterStream(TEXT("PreloadDependencies"));
1905   Объявляет — TArray<UObject*> Subobjects;
1906   Объявляет — TArray<UObject*> Deps;
1907   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1908     Объявляет — TSet<Verse::VCell*> SubCells;
1909     Объявляет — TArray<Verse::VCell*> SubCellStack;
1911   Объявляет — TSet<FPackageIndex> SerializationBeforeCreateDependencies;
1912   Объявляет — TSet<FPackageIndex> SerializationBeforeSerializationDependencies;
1913   Объявляет — TSet<FPackageIndex> CreateBeforeSerializationDependencies;
1914   Объявляет — TSet<FPackageIndex> CreateBeforeCreateDependencies;
1916   Цикл — for (int32 ExportIndex = 0; ExportIndex < Linker->ExportMap.Num(); ++ExportIndex)
1918     Объявляет — FObjectExport& Export = Linker->ExportMap[ExportIndex];
1919     Вызывает check(Export.Object)
1921     Вызывает SerializationBeforeCreateDependencies.Reset()
1922     Вызывает IncludeIndexAsDependency(SerializationBeforeCreateDependencies, Export.ClassIndex)
1923     Объявляет — UObject* CDO = Export.Object->GetArchetype();
1924     Вызывает IncludeObjectAsDependency(1, SerializationBeforeCreateDependencies, CDO, Export.Object, true, false)
1925     Вызывает Subobjects.Reset()
1926     Вызывает GetObjectsWithOuter(CDO, Subobjects)
1927     Перебор — for (UObject* SubObj : Subobjects)
1930       Если (SubObj->HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject))
1932         Цикл с условием — while (SaveContext.IsTransient(SubObj)) // transient components are stripped by the ICH, so find the one it will really use at runtime
1934           Объявляет — UObject* SubObjArch = SubObj->GetArchetype();
1935           Если (SubObjArch->GetClass()->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
1937             Выходит из ближайшего цикла или switch — break;
1939           Записывает в SubObj значение SubObjArch
1941         Если (IsValid(SubObj))
1943           Вызывает IncludeObjectAsDependency(2, SerializationBeforeCreateDependencies, SubObj, Export.Object, false, false)
1949     Вызывает SerializationBeforeSerializationDependencies.Reset()
1950     Вызывает Deps.Reset()
1951     Вызывает Export.Object->GetPreloadDependencies(Deps)
1953     Перебор — for (UObject* Obj : Deps)
1955       Вызывает IncludeObjectAsDependency(3, SerializationBeforeSerializationDependencies, Obj, Export.Object, false, true)
1957     Если (Export.Object->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
1959       Объявляет — UObject* Outer = Export.Object->GetOuter();
1960       Если (!Outer->IsA(UPackage::StaticClass()))
1962         Вызывает IncludeObjectAsDependency(4, SerializationBeforeSerializationDependencies, Outer, Export.Object, true, false)
1964       Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1969         Вызывает GetCellsWithOuter(Context, SaveContext, Export.Object, SubCellStack, SubCells)
1970         Перебор — for (Verse::VCell* SubCell : SubCells)
1972           Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[SubCell])
1974         Вызывает SubCells.Reset()
1977     Если (Export.Object->IsA(UClass::StaticClass()))
1980       Объявляет — UObject* CDO = CastChecked<UClass>(Export.Object)->GetDefaultObject();
1981       Вызывает Subobjects.Reset()
1982       Вызывает GetObjectsWithOuter(CDO, Subobjects)
1983       Перебор — for (UObject* SubObj : Subobjects)
1986         Если (SubObj->HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject))
1989           Если (!SaveContext.IsIncluded(SubObj))
1991             Переходит к следующей итерации — continue;
1994           Записывает в SubObj значение SubObj->GetArchetype()
1995           Цикл с условием — while (SaveContext.IsTransient(SubObj)) // transient components are stripped by the ICH, so find the one it will really use at runtime
1997             Объявляет — UObject* SubObjArch = SubObj->GetArchetype();
1998             Если (SubObjArch->GetClass()->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
2000               Выходит из ближайшего цикла или switch — break;
2002             Записывает в SubObj значение SubObjArch
2004           Если (IsValid(SubObj))
2006             Вызывает IncludeObjectAsDependency(5, SerializationBeforeSerializationDependencies, SubObj, Export.Object, false, false)
2011     Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
2013       Объявляет — Verse::VClass* Class = nullptr;
2014       Если (UVerseClass* VerseClass = Cast<UVerseClass>(Export.Object))
2016         Записывает в Class значение VerseClass->Class.Get()
2017         Вызывает check(Class != nullptr)
2019       Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Export.Object))
2021         Записывает в Class значение VerseStruct->Class.Get()
2022         Если (VerseStruct->IsTuple())
2024           Вызывает check(Class == nullptr)
2025           Объявляет — FUtf8String MangledNameString = VerseStruct->GetFName().ToUtf8String();
2026           Объявляет — Verse::VUniqueString& MangledName = Verse::VUniqueString::New(Context, MangledNameString);
2027           Объявляет — Verse::VTupleType* TupleType = Verse::GlobalProgram->LookupTupleType(Context, MangledName);
2028           Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[TupleType])
2030         Иначе
2032           Вызывает check(Class != nullptr)
2035       Если (Class != nullptr)
2038         Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[Class])
2042         Если (Class->IsNativeBound())
2044           Объявляет — Verse::VPackage* VersePackage = &Class->GetPackage();
2045           Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[VersePackage])
2051     Вызывает CreateBeforeSerializationDependencies.Reset()
2052     Объявляет — UClass* Class = Cast<UClass>(Export.Object);
2053     Объявляет — UObject* ClassCDO = Class ? Class->GetDefaultObject() : nullptr;
2055     Объявляет — TArray<FPackageIndex>& Depends = Linker->DependsMap[ExportIndex];
2056     Перебор — for (FPackageIndex Dep : Depends)
2058       Объявляет — UObject* ToTest = Dep.IsExport() ? Linker->Exp(Dep).Object : Linker->Imp(Dep).XObject;
2059       Если (ToTest != ClassCDO)
2061         Вызывает IncludeIndexAsDependency(CreateBeforeSerializationDependencies, Dep)
2066     Объявляет — const TSet<TObjectPtr<UObject>>& NativeDeps = SaveContext.GetNativeObjectDependencies()[Export.Object];
2067     Перебор — for (TObjectPtr<UObject> ToTest : NativeDeps)
2069       Если (ToTest != ClassCDO)
2071         Вызывает IncludeObjectAsDependency(6, CreateBeforeSerializationDependencies, ToTest, Export.Object, false, true)
2076     Объявляет — const TSet<Verse::VCell*>& CellDeps = SaveContext.GetCellDependencies()[Export.Object];
2077     Перебор — for (Verse::VCell* Cell : CellDeps)
2079       Объявляет — FPackageIndex Dep = Linker->CellIndicesMap.FindRef(Cell);
2080       Вызывает CreateBeforeSerializationDependencies.Add(Dep)
2085     Вызывает CreateBeforeCreateDependencies.Reset()
2086     Вызывает IncludeIndexAsDependency(CreateBeforeCreateDependencies, Export.OuterIndex)
2087     Вызывает IncludeIndexAsDependency(CreateBeforeCreateDependencies, Export.SuperIndex)
2089     Объявляет — auto AddArcForDepChecking = [&Linker, &Export, &PreloadDependencies](bool bExportIsSerialize, FPackageIndex Dep, bool bDepIsSerialize) { check(Export.Object); check(!Dep.IsNull()); UObject* DepObject = nullptr; if (Dep.IsExport()) { if (Linker->ExportMap.IsValidIndex(Dep.ToExport())) { DepObject = Linker->Exp(Dep).Object; check(DepObject); } else { int32 CellExport = Dep.ToExport() - Linker->ExportMap.Num(); check(Linker->CellExportMap.IsValidIndex(CellExport)); check(Linker->CellExportMap[CellExport].Cell); } } else { if (Linker->ImportMap.IsValidIndex(Dep.ToImport())) { DepObject = Linker->Imp(Dep).XObject; check(DepObject); } else { int32 CellImport = Dep.ToImport() - Linker->ImportMap.Num(); check(Linker->CellImportMap.IsValidIndex(CellImport)); check(Linker->CellImportMap[CellImport].Cell); } } Linker->DepListForErrorChecking.Add(Dep); PreloadDependencies.Add({ .SourceObject = Export.Object, .TargetObject = DepObject, .bSourceIsSerialize = bExportIsSerialize, .bTargetIsSerialize = bDepIsSerialize }); };
2132     Перебор — for (FPackageIndex Index : SerializationBeforeSerializationDependencies)
2134       Если (SerializationBeforeCreateDependencies.Contains(Index))
2136         Переходит к следующей итерации — continue;
2138       Если (Export.FirstExportDependency == -1)
2140         Записывает в Export.FirstExportDependency значение Linker->Summary.PreloadDependencyCount
2141         Вызывает check(Export.SerializationBeforeSerializationDependencies == 0 && Export.CreateBeforeSerializationDependencies == 0 && Export.SerializationBeforeCreateDependencies == 0 && Export.CreateBeforeCreateDependencies == 0)
2143       Операция — Linker->Summary.PreloadDependencyCount++
2144       Операция — Export.SerializationBeforeSerializationDependencies++
2145       Операция — DepedenciesStream.EnterElement() << Index
2146       Вызывает AddArcForDepChecking(true, Index, true)
2148     Перебор — for (FPackageIndex Index : CreateBeforeSerializationDependencies)
2150       Если (SerializationBeforeCreateDependencies.Contains(Index))
2152         Переходит к следующей итерации — continue;
2154       Если (SerializationBeforeSerializationDependencies.Contains(Index))
2156         Переходит к следующей итерации — continue;
2158       Если (CreateBeforeCreateDependencies.Contains(Index))
2160         Переходит к следующей итерации — continue;
2162       Если (Export.FirstExportDependency == -1)
2164         Записывает в Export.FirstExportDependency значение Linker->Summary.PreloadDependencyCount
2165         Вызывает check(Export.SerializationBeforeSerializationDependencies == 0 && Export.CreateBeforeSerializationDependencies == 0 && Export.SerializationBeforeCreateDependencies == 0 && Export.CreateBeforeCreateDependencies == 0)
2167       Операция — Linker->Summary.PreloadDependencyCount++
2168       Операция — Export.CreateBeforeSerializationDependencies++
2169       Операция — DepedenciesStream.EnterElement() << Index
2170       Вызывает AddArcForDepChecking(true, Index, false)
2172     Перебор — for (FPackageIndex Index : SerializationBeforeCreateDependencies)
2174       Если (Export.FirstExportDependency == -1)
2176         Записывает в Export.FirstExportDependency значение Linker->Summary.PreloadDependencyCount
2177         Вызывает check(Export.SerializationBeforeSerializationDependencies == 0 && Export.CreateBeforeSerializationDependencies == 0 && Export.SerializationBeforeCreateDependencies == 0 && Export.CreateBeforeCreateDependencies == 0)
2179       Операция — Linker->Summary.PreloadDependencyCount++
2180       Операция — Export.SerializationBeforeCreateDependencies++
2181       Операция — DepedenciesStream.EnterElement() << Index
2182       Вызывает AddArcForDepChecking(false, Index, true)
2184     Перебор — for (FPackageIndex Index : CreateBeforeCreateDependencies)
2186       Если (Export.FirstExportDependency == -1)
2188         Записывает в Export.FirstExportDependency значение Linker->Summary.PreloadDependencyCount
2189         Вызывает check(Export.SerializationBeforeSerializationDependencies == 0 && Export.CreateBeforeSerializationDependencies == 0 && Export.SerializationBeforeCreateDependencies == 0 && Export.CreateBeforeCreateDependencies == 0)
2191       Операция — Linker->Summary.PreloadDependencyCount++
2192       Операция — Export.CreateBeforeCreateDependencies++
2193       Операция — DepedenciesStream.EnterElement() << Index
2194       Вызывает AddArcForDepChecking(false, Index, false)
2197   Вызывает UE_LOGF(LogSavePackage, VeryVerbose, "Saved %d dependencies for %d exports.", Linker->Summary.PreloadDependencyCount, Linker->ExportMap.Num())
2199   Цикл — for (int32 CellExportIndex = 0; CellExportIndex < Linker->CellExportMap.Num(); ++CellExportIndex)
2201     Объявляет — FCellExport& Export = Linker->CellExportMap[CellExportIndex];
2202     Вызывает check(Export.Cell)
2204     Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
2207       Вызывает SerializationBeforeSerializationDependencies.Reset()
2208       Если (Verse::VMapBase* Map = Export.Cell->DynamicCast<Verse::VMapBase>())
2212         Перебор — for (TPair<Verse::VValue, Verse::VValue> Pair : *Map)
2214           Если (Verse::VCell* Key = Pair.Key.ExtractCell())
2216             Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[Key])
2220       Если (Verse::VClass* Class = Export.Cell->DynamicCast<Verse::VClass>())
2224         Перебор — for (Verse::TWriteBarrier<Verse::VClass>& Inherited : Class->GetInherited())
2226           Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[Inherited.Get()])
2228         Объявляет — Verse::VArchetype& Archetype = Class->GetArchetype();
2229         Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[&Archetype])
2230         Цикл — for (int32 Index = 0; Index < Archetype.NumEntries; ++Index)
2232           Объявляет — Verse::VArchetype::VEntry& Entry = Archetype.Entries[Index];
2234           Объявляет — Verse::VValue Type = Entry.Type.Follow();
2235           Если (Type.IsCellOfType<Verse::VType>())
2237             Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[Type.ExtractCell()])
2240           Объявляет — Verse::VValue Value = Entry.Value.Follow();
2241           Если (Value.IsCellOfType<Verse::VFunction>())
2243             Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[Value.ExtractCell()])
2247       Если (Verse::VValueObject* Object = Export.Cell->DynamicCast<Verse::VValueObject>())
2249         Объявляет — Verse::VClass& Class = Object->GetEmergentType()->Type->StaticCast<Verse::VClass>();
2250         Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[&Class])
2252       Если (Verse::VNativeStruct* NativeStruct = Export.Cell->DynamicCast<Verse::VNativeStruct>())
2254         Объявляет — Verse::VClass& Class = NativeStruct->GetEmergentType()->Type->StaticCast<Verse::VClass>();
2255         Вызывает SerializationBeforeSerializationDependencies.Add(Linker->CellIndicesMap[&Class])
2257         Объявляет — FPackageIndex Struct = Linker->ObjectIndicesMap.FindRef(Class.GetUEType<UObject>());
2258         Вызывает IncludeIndexAsDependency(SerializationBeforeSerializationDependencies, Struct)
2263     Вызывает CreateBeforeSerializationDependencies.Reset()
2265     Объявляет — const TSet<TObjectPtr<UObject>>& Depends = SaveContext.GetCellObjectDependencies()[Export.Cell];
2266     Перебор — for (TObjectPtr<UObject> Object : Depends)
2268       Объявляет — FPackageIndex Dep = Linker->ObjectIndicesMap.FindRef(Object);
2269       Вызывает IncludeIndexAsDependency(CreateBeforeSerializationDependencies, Dep)
2273     Объявляет — const TSet<Verse::VCell*>& CellDeps = SaveContext.GetCellCellDependeices()[Export.Cell];
2274     Перебор — for (Verse::VCell* Cell : CellDeps)
2276       Объявляет — FPackageIndex Dep = Linker->CellIndicesMap.FindRef(Cell);
2277       Вызывает CreateBeforeSerializationDependencies.Add(Dep)
2282     Перебор — for (FPackageIndex Index : SerializationBeforeSerializationDependencies)
2284       Если (Export.FirstExportDependency == -1)
2286         Записывает в Export.FirstExportDependency значение Linker->Summary.PreloadDependencyCount
2287         Вызывает check(Export.SerializationBeforeSerializationDependencies == 0 && Export.CreateBeforeSerializationDependencies == 0)
2289       Операция — Linker->Summary.PreloadDependencyCount++
2290       Операция — Export.SerializationBeforeSerializationDependencies++
2291       Операция — DepedenciesStream.EnterElement() << Index
2293     Перебор — for (FPackageIndex Index : CreateBeforeSerializationDependencies)
2295       Если (SerializationBeforeSerializationDependencies.Contains(Index))
2297         Переходит к следующей итерации — continue;
2299       Если (Export.FirstExportDependency == -1)
2301         Записывает в Export.FirstExportDependency значение Linker->Summary.PreloadDependencyCount
2302         Вызывает check(Export.SerializationBeforeSerializationDependencies == 0 && Export.CreateBeforeSerializationDependencies == 0)
2304       Операция — Linker->Summary.PreloadDependencyCount++
2305       Операция — Export.CreateBeforeSerializationDependencies++
2306       Операция — DepedenciesStream.EnterElement() << Index
```

<a id="sym-1247528"></a>

## __anone0e448bf0111::SavePreloadDependencies::__anone0e448bf0b02

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1834 · function

```
__anone0e448bf0111::SavePreloadDependencies::__anone0e448bf0b02(int32 CallSite, TSet<FPackageIndex>& AddTo, TObjectPtr<UObject> ToTest, UObject* ForObj, bool bMandatory, bool bOnlyIfInLinkerTable)
```

Лямбда AST · строки 1834–1878

```
1833 Захват лямбды — [Linker, &SaveContext]
1836 Если (ToTest)
1838   Объявляет — TObjectPtr<UPackage> Outermost = ToTest.GetPackage();
1839   Вызывает check(Outermost)
1840   Если (Outermost.GetFName() == GLongCoreUObjectPackageName)
1842     Завершает вызов без значения
1844   Объявляет — FPackageIndex Index = Linker->MapObject(ToTest, false);
1845   Если (Index.IsNull() && bOnlyIfInLinkerTable)
1847     Завершает вызов без значения
1849   Если (!Index.IsNull() && (SaveContext.IsTransient(ToTest) && !ToTest->IsNative()))
1851     Вызывает UE_LOGF(LogSavePackage, Warning, "A dependency '%ls' of '%ls' is in the linker table, but is transient. We will keep the dependency anyway (%d).", *ToTest.GetFullName(), *ForObj->GetFullName(), CallSite)
1853   Если (!Index.IsNull() && !IsValid(ToTest))
1855     Вызывает UE_LOGF(LogSavePackage, Warning, "A dependency '%ls' of '%ls' is in the linker table, but is pending kill or garbage. We will keep the dependency anyway (%d).", *ToTest.GetFullName(), *ForObj->GetFullName(), CallSite)
1857   Объявляет — bool bIncludedInHarvest = SaveContext.IsIncluded(ToTest);
1858   Если (bMandatory && !bIncludedInHarvest)
1860     Вызывает UE_LOGF(LogSavePackage, Warning, "A dependency '%ls' of '%ls' was filtered, but is mandatory. This indicates a problem with editor only stripping. We will keep the dependency anyway (%d).", *ToTest.GetFullName(), *ForObj->GetFullName(), CallSite)
1861     Записывает в bIncludedInHarvest значение true
1863   Если (bIncludedInHarvest)
1865     Если (!Index.IsNull())
1867       Вызывает AddTo.Add(Index)
1868       Завершает вызов без значения
1870     Иначе
1870       Если (!SaveContext.IsUnsaveable(ToTest, SaveContext.GetCachedObjectStatus(ToTest)))
1872         Вызывает UE_CLOGF(Outermost->HasAnyPackageFlags(PKG_CompiledIn), LogSavePackage, Verbose, "A compiled in dependency '%ls' of '%ls' was not actually in the linker tables and so will be ignored (%d).", *ToTest->GetFullName(), *ForObj->GetFullName(), CallSite)
1873         Вызывает UE_CLOGF(!Outermost->HasAnyPackageFlags(PKG_CompiledIn), LogSavePackage, Fatal, "A dependency '%ls' of '%ls' was not actually in the linker tables and so will be ignored (%d).", *ToTest->GetFullName(), *ForObj->GetFullName(), CallSite)
1876   Вызывает check(!bMandatory)
```

<a id="sym-1247529"></a>

## __anone0e448bf0111::SavePreloadDependencies::__anone0e448bf0c02

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 1881 · function

```
__anone0e448bf0111::SavePreloadDependencies::__anone0e448bf0c02(TSet<FPackageIndex>& AddTo, FPackageIndex Dep)
```

Лямбда AST · строки 1881–1894

```
1880 Захват лямбды — [Linker]
1882 Если (!Dep.IsNull())
1884   Объявляет — UObject* ToTest = Dep.IsExport() ? Linker->Exp(Dep).Object : Linker->Imp(Dep).XObject;
1885   Если (ToTest)
1887     Объявляет — UPackage* Outermost = ToTest->GetOutermost();
1888     Если (Outermost && Outermost->GetFName() != GLongCoreUObjectPackageName)
1890       Вызывает AddTo.Add(Dep)
```

<a id="sym-1247530"></a>

## __anone0e448bf0111::SavePreloadDependencies::__anone0e448bf0d02

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2090 · function

```
__anone0e448bf0111::SavePreloadDependencies::__anone0e448bf0d02(bool bExportIsSerialize, FPackageIndex Dep, bool bDepIsSerialize)
```

Лямбда AST · строки 2090–2130

```
2089 Захват лямбды — [&Linker, &Export, &PreloadDependencies]
2091 Вызывает check(Export.Object)
2092 Вызывает check(!Dep.IsNull())
2093 Объявляет — UObject* DepObject = nullptr;
2094 Если (Dep.IsExport())
2096   Если (Linker->ExportMap.IsValidIndex(Dep.ToExport()))
2098     Записывает в DepObject значение Linker->Exp(Dep).Object
2099     Вызывает check(DepObject)
2101   Иначе
2103     Объявляет — int32 CellExport = Dep.ToExport() - Linker->ExportMap.Num();
2104     Вызывает check(Linker->CellExportMap.IsValidIndex(CellExport))
2105     Вызывает check(Linker->CellExportMap[CellExport].Cell)
2108 Иначе
2110   Если (Linker->ImportMap.IsValidIndex(Dep.ToImport()))
2112     Записывает в DepObject значение Linker->Imp(Dep).XObject
2113     Вызывает check(DepObject)
2115   Иначе
2117     Объявляет — int32 CellImport = Dep.ToImport() - Linker->ImportMap.Num();
2118     Вызывает check(Linker->CellImportMap.IsValidIndex(CellImport))
2119     Вызывает check(Linker->CellImportMap[CellImport].Cell)
2123 Вызывает Linker->DepListForErrorChecking.Add(Dep)
2124 Вызывает PreloadDependencies.Add({ .SourceObject = Export.Object, .TargetObject = DepObject, .bSourceIsSerialize = bExportIsSerialize, .bTargetIsSerialize = bDepIsSerialize })
```

<a id="sym-1247531"></a>

## __anone0e448bf0111::WriteGatherableText

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2312 · function

```
void __anone0e448bf0111::WriteGatherableText(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 2312–2337

```
2314 Объявляет — FStructuredArchive::FStream Stream = StructuredArchiveRoot.EnterStream(TEXT("GatherableTextData"));
2316 Если (!SaveContext.IsCooking() && !SaveContext.IsFilterEditorOnly() // We can only cache packages that: // 1) Don't contain script data, as script data is very volatile and can only be safely gathered after it's been compiled (which happens automatically on asset load). // 2) Don't contain text keyed with an incorrect package localization ID, as these keys will be changed later during save.
		//	3) Don't contain text initialized from a string which includes text properties pasted into the property matrix && !EnumHasAnyFlags(SaveContext.GatherableTextResultFlags, EPropertyLocalizationGathererResultFlags::HasScript | EPropertyLocalizationGathererResultFlags::HasTextWithInvalidPackageLocalizationID | EPropertyLocalizationGathererResultFlags::HasTextInitializedFromString))
2324   Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
2328   Вызывает Linker->UsingCustomVersion(FEditorObjectVersion::GUID)
2330   Записывает в Linker->Summary.GatherableTextDataOffset значение (int32)Linker->Tell()
2331   Записывает в Linker->Summary.GatherableTextDataCount значение Linker->GatherableTextDataMap.Num()
2332   Перебор — for (FGatherableTextData& GatherableTextData : Linker->GatherableTextDataMap)
2334     Операция — Stream.EnterElement() << GatherableTextData
```

<a id="sym-1247532"></a>

## __anone0e448bf0111::WriteObjectDataResources

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2339 · function

```
int64 __anone0e448bf0111::WriteObjectDataResources(TArray<FObjectDataResource> & DataResources,FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 2339–2355

```
2341 Вызывает check(SaveContext.GetLinker())
2342 Объявляет — FLinkerSave& Linker = *SaveContext.GetLinker();
2345 Если (Linker.IsCooking() == false || DataResources.IsEmpty())
2347   Записывает в Linker.Summary.DataResourceOffset значение -1
2348   Возвращает 0
2351 Записывает в Linker.Summary.DataResourceOffset значение (int32)Linker.Tell()
2352 Вызывает FObjectDataResource::Serialize(StructuredArchiveRoot.EnterField(TEXT("DataResources")), DataResources)
2354 Возвращает Linker.Tell() - Linker.Summary.DataResourceOffset
```

<a id="sym-1247533"></a>

## __anone0e448bf0111::SetSummaryTotalHeaderSize

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2366 · function

```
ESavePackageResult __anone0e448bf0111::SetSummaryTotalHeaderSize(FSaveContext & SaveContext,int64 TotalHeaderSize)
```

AST с фрагментами · строки 2366–2382

```
2368 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
2370 Если (TotalHeaderSize <= MAX_int32)
2372   Записывает в Linker->Summary.TotalHeaderSize значение (int32)TotalHeaderSize
2373   Возвращает ESavePackageResult::Success
2375 Иначе
2377   Вызывает UE_LOG(LogSavePackage, Error, TEXT("Package header for '%s' is too large (%" UINT64_FMT " bytes), some package file summary offsets will be truncated when stored as a int32"), *SaveContext.GetPackage()->GetName(), TotalHeaderSize)
2380   Возвращает ESavePackageResult::Error
```

<a id="sym-1247534"></a>

## __anone0e448bf0111::WritePackageHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2384 · function

```
AUTORTFM_DISABLE ESavePackageResult __anone0e448bf0111::WritePackageHeader(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 2384–2603

```
2386 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
2387 Ветка препроцессора — #if WITH_EDITOR
2388   Объявляет — FArchiveStackTraceIgnoreScope IgnoreDiffScope(SaveContext.IsIgnoringHeaderDiff());
2393 Операция — StructuredArchiveRoot.GetUnderlyingArchive() << Linker->Summary
2395 Записывает в SaveContext.OffsetAfterPackageFileSummary значение (int32)Linker->Tell()
2398 Записывает в Linker->Summary.NameOffset значение SaveContext.OffsetAfterPackageFileSummary
2400 Вызывает SCOPED_SAVETIMER(UPackage_Save_BuildNameMap)
2401 Вызывает checkf(Linker->Summary.NameCount == Linker->NameMap.Num(), TEXT("Summary NameCount didn't match linker name map count when saving package header for '%s'"), *Linker->LinkerRoot->GetName())
2402 Перебор — for (const FNameEntryId NameEntryId : Linker->NameMap)
2404   Вызывает FName::GetEntry(NameEntryId)->Write(*Linker)
2410 Объявляет — TGuardValue<bool> Guard(Linker->bIsWritingHeaderSoftObjectPaths, true);
2412 Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveSoftObjectPaths)
2414 Записывает в Linker->Summary.SoftObjectPathsOffset значение (int32)Linker->Tell()
2415 Записывает в Linker->Summary.SoftObjectPathsCount значение Linker->SoftObjectPathList.Num()
2417 Объявляет — FStructuredArchive::FStream SoftObjectPathListStream = StructuredArchiveRoot.EnterStream(TEXT("SoftObjectPathList"));
2418 Перебор — for (FSoftObjectPath& Path : Linker->SoftObjectPathList)
2420   Операция — SoftObjectPathListStream.EnterElement() << Path
2426 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteGatherableTextData)
2427 Вызывает WriteGatherableText(StructuredArchiveRoot, SaveContext)
2430 Ветка препроцессора — #if WITH_METADATA
2432   Если (!SaveContext.IsCooking())
2434     Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteMetaData)
2435     Вызывает UE::SavePackageUtilities::SaveMetaData(SaveContext.GetPackage(), Linker, StructuredArchiveRoot)
2441 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteDummyImportMap)
2442 Записывает в Linker->Summary.ImportOffset значение (int32)Linker->Tell()
2443 Перебор — for (FObjectImport& Import : Linker->ImportMap)
2445   Операция — StructuredArchiveRoot.GetUnderlyingArchive() << Import
2448 Записывает в SaveContext.OffsetAfterImportMap значение (int32)Linker->Tell()
2452 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteDummyExportMap)
2453 Записывает в Linker->Summary.ExportOffset значение (int32)Linker->Tell()
2454 Перебор — for (FObjectExport& Export : Linker->ExportMap)
2456   Операция — *Linker << Export
2459 Записывает в SaveContext.OffsetAfterExportMap значение (int32)Linker->Tell()
2463 Записывает в Linker->Summary.CellImportOffset значение (int32)Linker->Tell()
2464 Перебор — for (FCellImport& CellImport : Linker->CellImportMap)
2466   Операция — *Linker << CellImport
2472 Записывает в Linker->Summary.CellExportOffset значение (int32)Linker->Tell()
2473 Перебор — for (FCellExport& CellExport : Linker->CellExportMap)
2475   Операция — *Linker << CellExport
2481 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteDependsMap)
2483 Объявляет — FStructuredArchive::FStream DependsStream = StructuredArchiveRoot.EnterStream(TEXT("DependsMap"));
2484 Записывает в Linker->Summary.DependsOffset значение (int32)Linker->Tell()
2485 Если (SaveContext.IsCooking())
2488   Объявляет — TArray<FPackageIndex> Depends;
2489   Цикл — for (int32 ExportIndex = 0; ExportIndex < Linker->ExportMap.Num(); ++ExportIndex)
2491     Операция — DependsStream.EnterElement() << Depends
2494 Иначе
2497   Вызывает check(Linker->DependsMap.Num() == Linker->ExportMap.Num())
2498   Перебор — for (TArray<FPackageIndex>& Depends : Linker->DependsMap)
2500     Операция — DependsStream.EnterElement() << Depends
2506 Объявляет — const bool bCookSoftPackagesReferences = SaveContext.IsCooking() && SaveContext.GetSaveArgs().SaveFlags & SAVE_CookSoftPackageReferences;
2507 Если (!SaveContext.IsFilterEditorOnly() || bCookSoftPackagesReferences)
2509   Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveSoftPackagesAndSearchableNames)
2512   Записывает в Linker->Summary.SoftPackageReferencesOffset значение (int32)Linker->Tell()
2513   Записывает в Linker->Summary.SoftPackageReferencesCount значение Linker->SoftPackageReferenceList.Num()
2515   Объявляет — FStructuredArchive::FStream SoftReferenceStream = StructuredArchiveRoot.EnterStream(TEXT("SoftReferences"));
2516   Перебор — for (FName& SoftPackageName : Linker->SoftPackageReferenceList)
2518     Операция — SoftReferenceStream.EnterElement() << SoftPackageName
2522   Если (!SaveContext.IsFilterEditorOnly())
2524     Записывает в Linker->Summary.SearchableNamesOffset значение (int32)Linker->Tell()
2525     Вызывает Linker->SerializeSearchableNamesMap(StructuredArchiveRoot.EnterField(TEXT("SearchableNames")))
2527   Иначе
2529     Записывает в Linker->Summary.SearchableNamesOffset значение 0
2533 Иначе
2535   Записывает в Linker->Summary.SoftPackageReferencesCount значение 0
2536   Записывает в Linker->Summary.SoftPackageReferencesOffset значение 0
2537   Записывает в Linker->Summary.SearchableNamesOffset значение 0
2541 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2542   Записывает в Linker->Summary.ImportTypeHierarchiesCount значение 0
2543   Записывает в Linker->Summary.ImportTypeHierarchiesOffset значение 0
2545   Если (!SaveContext.IsCooking())
2547     Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveImportTypeHierarchies)
2549     Записывает в Linker->Summary.ImportTypeHierarchiesOffset значение (int32)Linker->Tell()
2550     Записывает в Linker->Summary.ImportTypeHierarchiesCount значение Linker->ImportTypeHierarchies.Num()
2553     Вызывает Linker->ImportTypeHierarchies.KeySort(TLess<FPackageIndex>())
2555     Объявляет — FStructuredArchive::FStream ImportTypeHierarchyStream = StructuredArchiveRoot.EnterStream(TEXT("ImportTypeHierarchies"));
2557     Операция — ImportTypeHierarchyStream << Linker->ImportTypeHierarchies
2563 Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveThumbnails)
2564 Вызывает UE::SavePackageUtilities::SaveThumbnails(SaveContext.GetPackage(), Linker, StructuredArchiveRoot.EnterField(TEXT("Thumbnails")))
2568 Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveAssetRegistryData)
2569 Объявляет — FArchiveSavePackageData& ArchiveSavePackageData = SaveContext.GetArchiveSavePackageData();
2570 Объявляет — UE::AssetRegistry::FWritePackageDataArgs WriteARArgs;
2571 Записывает в WriteARArgs.ParentRecord значение &StructuredArchiveRoot
2572 Записывает в WriteARArgs.Package значение SaveContext.GetPackage()
2573 Записывает в WriteARArgs.Linker значение Linker
2574 Записывает в WriteARArgs.ImportsUsedInGame значение &SaveContext.GetImportsUsedInGame()
2575 Записывает в WriteARArgs.SoftPackagesUsedInGame значение &SaveContext.GetSoftPackagesUsedInGame()
2576 Записывает в WriteARArgs.PackageBuildDependencies значение &SaveContext.GetPackageBuildDependencies()
2577 Записывает в WriteARArgs.bProceduralSave значение SaveContext.IsProceduralSave()
2578 Записывает в WriteARArgs.CookContext значение ArchiveSavePackageData.CookContext
2579 Записывает в WriteARArgs.OutAssetDatas значение &SaveContext.GetSavedAssets()
2580 Вызывает UE::AssetRegistry::WritePackageData(WriteARArgs)
2584 Вызывает SCOPED_SAVETIMER(UPackage_Save_WorldLevelData)
2585 Вызывает UE::SavePackageUtilities::SaveWorldLevelInfo(SaveContext.GetPackage(), Linker, StructuredArchiveRoot)
2590 Вызывает SCOPED_SAVETIMER(UPackage_Save_PreloadDependencies)
2591 Вызывает SavePreloadDependencies(StructuredArchiveRoot, SaveContext)
2596 Объявляет — const ESavePackageResult Result = SetSummaryTotalHeaderSize(SaveContext, Linker->Tell());
2597 Если (Result != ESavePackageResult::Success)
2599   Возвращает Result
2602 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247535"></a>

## __anone0e448bf0111::WritePackageTextHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2605 · function

```
ESavePackageResult __anone0e448bf0111::WritePackageTextHeader(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 2605–2656

```
2607 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
2611 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteGatherableTextData)
2612 Вызывает WriteGatherableText(StructuredArchiveRoot, SaveContext)
2617 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteImportTable)
2618 Объявляет — FStructuredArchive::FStream ImportTableStream = StructuredArchiveRoot.EnterStream(TEXT("ImportTable"));
2619 Перебор — for (FObjectImport& Import : Linker->ImportMap)
2621   Операция — ImportTableStream.EnterElement() << Import
2627 Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteExportTable)
2628 Объявляет — FStructuredArchive::FStream ExportTableStream = StructuredArchiveRoot.EnterStream(TEXT("ExportTable"));
2629 Перебор — for (FObjectExport& Export : Linker->ExportMap)
2631   Операция — ExportTableStream.EnterElement() << Export
2637 Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveThumbnails)
2638 Вызывает UE::SavePackageUtilities::SaveThumbnails(SaveContext.GetPackage(), Linker, StructuredArchiveRoot.EnterField(TEXT("Thumbnails")))
2643 Вызывает SCOPED_SAVETIMER(UPackage_Save_WorldLevelData)
2644 Вызывает UE::SavePackageUtilities::SaveWorldLevelInfo(SaveContext.GetPackage(), Linker, StructuredArchiveRoot)
2647 Ветка препроцессора — #if WITH_METADATA
2650   Вызывает SCOPED_SAVETIMER(UPackage_Save_WriteMetaData)
2651   Вызывает UE::SavePackageUtilities::SaveMetaData(SaveContext.GetPackage(), Linker, StructuredArchiveRoot)
2655 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247536"></a>

## __anone0e448bf0111::WriteCookedExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2658 · function

```
ESavePackageResult __anone0e448bf0111::WriteCookedExports(FArchive & ExportsArchive,FSaveContext & SaveContext)
```

AST · строки 2658–2784

```
2661 Операция — struct FExportProxyArchive : public FArchiveProxy { FExportProxyArchive(FArchive& Inner) : FArchiveProxy(Inner) , Offset(Inner.Tell()) { } virtual void Seek(int64 Pos) { InnerArchive.Seek(Offset + Pos); } virtual int64 Tell() { return InnerArchive.Tell() - Offset; } virtual int64 TotalSize() { return InnerArchive.TotalSize() - Offset; } int64 Offset; }
2686 Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveExports)
2688 Вызывает check(SaveContext.GetLinker() && SaveContext.GetLinker()->IsCooking())
2689 Объявляет — FLinkerSave& Linker = *SaveContext.GetLinker();
2690 Объявляет — FScopedSlowTask SlowTask((float)Linker.ExportMap.Num(), FText(), SaveContext.IsUsingSlowTask());
2692 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
2694 Цикл — for (int32 ExportIndex = 0; ExportIndex < Linker.ExportMap.Num(); ExportIndex++)
2696   Если (GWarn->ReceivedUserCancel())
2698     Возвращает ESavePackageResult::Canceled
2700   Вызывает SlowTask.EnterProgressFrame()
2702   Объявляет — FObjectExport& Export = Linker.ExportMap[ExportIndex];
2703   Если (Export.Object == nullptr)
2705     Переходит к следующей итерации — continue;
2708   Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveExport)
2709   Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<128>(GetClassTraceScope(Export.Object), TEXT("_SaveSerialize")))
2711   Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(Export.Object, Linker);
2713   Записывает в Export.SerialOffset значение ExportsArchive.Tell()
2714   Записывает в Linker.CurrentlySavingExport значение FPackageIndex::FromExport(ExportIndex)
2715   Записывает в Linker.CurrentlySavingExportObject значение Export.Object
2717   Объявляет — FExportProxyArchive Ar(ExportsArchive);
2718   Объявляет — TGuardValue<FArchive*> GuardSaver(Linker.Saver, &Ar);
2720   Если (Export.Object->HasAnyFlags(RF_ClassDefaultObject))
2722     Вызывает Export.Object->GetClass()->SerializeDefaultObject(Export.Object, Linker)
2724   Иначе
2726     Вызывает Export.Object->Serialize(Linker)
2727     Ветка препроцессора — #if WITH_EDITOR
2728       Вызывает Export.Object->CookAdditionalFiles(SaveContext.GetFilename(), SaveContext.GetTargetPlatform(), [&SaveContext](const TCHAR* Filename, void* Data, int64 Size) { FLargeMemoryWriter& Writer = SaveContext.AdditionalFilesFromExports.Emplace_GetRef(0, true, Filename); Writer.Serialize(Data, Size); })
2737   Записывает в Linker.CurrentlySavingExport значение FPackageIndex()
2738   Записывает в Linker.CurrentlySavingExportObject значение nullptr
2739   Записывает в Export.SerialSize значение ExportsArchive.Tell() - Export.SerialOffset
2741   Если (Export.ScriptSerializationEndOffset - Export.ScriptSerializationStartOffset > 0)
2744     Вызывает check(Export.ScriptSerializationStartOffset >= 0)
2745     Вызывает check(Export.ScriptSerializationEndOffset <= Export.SerialSize)
2747   Иначе
2749     Вызывает check(Export.ScriptSerializationEndOffset == 0)
2750     Вызывает check(Export.ScriptSerializationStartOffset == 0)
2754 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
2755   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
2756   Цикл — for (int32 CellExportIndex = 0; CellExportIndex < Linker.CellExportMap.Num(); CellExportIndex++)
2758     Объявляет — FCellExport& Export = Linker.CellExportMap[CellExportIndex];
2760     Записывает в Export.SerialOffset значение ExportsArchive.Tell()
2762     Объявляет — FExportProxyArchive Ar(ExportsArchive);
2763     Объявляет — TGuardValue<FArchive*> GuardSaver(Linker.Saver, &Ar);
2766     Объявляет — FStructuredArchiveFromArchive StructuredArchive(Linker);
2767     Объявляет — Verse::FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
2768     Вызывает Export.CppClassInfo->SerializeLayout(Context, Export.Cell, Visitor)
2771     Записывает в Export.SerialLayoutSize значение ExportsArchive.Tell() - Export.SerialOffset
2774     Объявляет — FStructuredArchiveFromArchive StructuredArchive(Linker);
2775     Объявляет — Verse::FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
2776     Вызывает Export.Cell->Serialize(Context, Visitor)
2779     Записывает в Export.SerialSize значение ExportsArchive.Tell() - Export.SerialOffset
2783 Возвращает Linker.IsError() ? ESavePackageResult::Error : ReturnSuccessOrCancel()
```

<a id="sym-1247537"></a>

## __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::FExportProxyArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2664 · function

```
__anone0e448bf0111::WriteCookedExports::FExportProxyArchive::FExportProxyArchive(FArchive & Inner)
```

AST · строки 2664–2668

```
2665 Инициализирует — : FArchiveProxy(Inner) , Offset(Inner.Tell())
2667 Пустое тело функции.
```

<a id="sym-1247538"></a>

## __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::Seek

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2670 · function

```
void __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::Seek(int64 Pos)
```

Передаёт управление InnerArchive.Seek с аргументами Offset + Pos. Сам вызов записан как отдельная инструкция.

AST · строки 2670–2673

```
2672 Вызывает InnerArchive.Seek(Offset + Pos)
```

<a id="sym-1247539"></a>

## __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::Tell

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2674 · function

```
int64 __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::Tell()
```

AST · строки 2674–2677

```
2676 Возвращает InnerArchive.Tell() - Offset
```

<a id="sym-1247540"></a>

## __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::TotalSize

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2678 · function

```
int64 __anone0e448bf0111::WriteCookedExports::FExportProxyArchive::TotalSize()
```

AST · строки 2678–2681

```
2680 Возвращает InnerArchive.TotalSize() - Offset
```

<a id="sym-1247541"></a>

## __anone0e448bf0111::WriteCookedExports::__anone0e448bf0e02

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2730 · function

```
__anone0e448bf0111::WriteCookedExports::__anone0e448bf0e02(const TCHAR* Filename, void* Data, int64 Size)
```

Лямбда AST · строки 2730–2733

```
2729 Захват лямбды — [&SaveContext]
2731 Объявляет — FLargeMemoryWriter& Writer = SaveContext.AdditionalFilesFromExports.Emplace_GetRef(0, true, Filename);
2732 Вызывает Writer.Serialize(Data, Size)
```

<a id="sym-1247542"></a>

## __anone0e448bf0111::WriteExports

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2786 · function

```
ESavePackageResult __anone0e448bf0111::WriteExports(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 2786–2886

```
2789 Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveExports)
2790 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
2791 Объявляет — FScopedSlowTask SlowTask((float)Linker->ExportMap.Num(), FText(), SaveContext.IsUsingSlowTask());
2793 Объявляет — FStructuredArchive::FRecord ExportsRecord = StructuredArchiveRoot.EnterRecord(TEXT("Exports"));
2796 Объявляет — int32 LastExportSaveStep = 0;
2797 Цикл — for (int32 i = 0; i < Linker->ExportMap.Num(); i++)
2799   Если (GWarn->ReceivedUserCancel())
2801     Возвращает ESavePackageResult::Canceled
2803   Вызывает SlowTask.EnterProgressFrame()
2805   Объявляет — FObjectExport& Export = Linker->ExportMap[i];
2806   Если (Export.Object)
2808     Вызывает SCOPED_SAVETIMER(UPackage_Save_SaveExport)
2810     Объявляет — UE::FScopedObjectSerializeContext ObjectSerializeContext(Export.Object, ExportsRecord.GetUnderlyingArchive());
2813     Записывает в Export.SerialOffset значение Linker->Tell()
2814     Записывает в Linker->CurrentlySavingExport значение FPackageIndex::FromExport(i)
2815     Записывает в Linker->CurrentlySavingExportObject значение Export.Object
2817     Объявляет — FString ObjectName = Export.Object->GetPathName(SaveContext.GetPackage());
2818     Объявляет — FStructuredArchive::FSlot ExportSlot = ExportsRecord.EnterField(*ObjectName);
2820     Ветка препроцессора — #if WITH_EDITOR
2821       Объявляет — bool bSupportsText = UClass::IsSafeToSerializeToStructuredArchives(Export.Object->GetClass());
2822       Ветка препроцессора — #else
2823         Объявляет — bool bSupportsText = false;
2826     Вызывает SCOPED_SAVETIMER_TEXT(*WriteToString<128>(GetClassTraceScope(Export.Object), TEXT("_SaveSerialize")))
2827     Если (Export.Object->HasAnyFlags(RF_ClassDefaultObject))
2829       Если (bSupportsText)
2831         Вызывает Export.Object->GetClass()->SerializeDefaultObject(Export.Object, ExportSlot)
2833       Иначе
2835         Объявляет — FArchiveUObjectFromStructuredArchive Adapter(ExportSlot);
2836         Вызывает Export.Object->GetClass()->SerializeDefaultObject(Export.Object, Adapter.GetArchive())
2837         Вызывает Adapter.Close()
2840     Иначе
2842       Если (bSupportsText)
2844         Объявляет — FStructuredArchive::FRecord ExportRecord = ExportSlot.EnterRecord();
2845         Вызывает Export.Object->Serialize(ExportRecord)
2847       Иначе
2849         Объявляет — FArchiveUObjectFromStructuredArchive Adapter(ExportSlot);
2850         Вызывает Export.Object->Serialize(Adapter.GetArchive())
2851         Вызывает Adapter.Close()
2854       Ветка препроцессора — #if WITH_EDITOR
2855         Если (Linker->IsCooking())
2857           Вызывает Export.Object->CookAdditionalFiles(SaveContext.GetFilename(), SaveContext.GetTargetPlatform(), [&SaveContext](const TCHAR* Filename, void* Data, int64 Size) { FLargeMemoryWriter& Writer = SaveContext.AdditionalFilesFromExports.Emplace_GetRef(0, true, Filename); Writer.Serialize(Data, Size); })
2866     Записывает в Linker->CurrentlySavingExport значение FPackageIndex()
2867     Записывает в Linker->CurrentlySavingExportObject значение nullptr
2868     Записывает в Export.SerialSize значение Linker->Tell() - Export.SerialOffset
2870     Если (Export.ScriptSerializationEndOffset - Export.ScriptSerializationStartOffset > 0)
2872       Обновляет Export.ScriptSerializationStartOffset операцией -= с Export.SerialOffset
2873       Обновляет Export.ScriptSerializationEndOffset операцией -= с Export.SerialOffset
2874       Вызывает check(Export.ScriptSerializationStartOffset >= 0)
2875       Вызывает check(Export.ScriptSerializationEndOffset <= Export.SerialSize)
2877     Иначе
2879       Вызывает check(Export.ScriptSerializationEndOffset == 0)
2880       Вызывает check(Export.ScriptSerializationStartOffset == 0)
2885 Возвращает Linker->IsError() ? ESavePackageResult::Error : ReturnSuccessOrCancel()
```

<a id="sym-1247543"></a>

## __anone0e448bf0111::WriteExports::__anone0e448bf0f02

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2859 · function

```
__anone0e448bf0111::WriteExports::__anone0e448bf0f02(const TCHAR* Filename, void* Data, int64 Size)
```

Лямбда AST · строки 2859–2862

```
2858 Захват лямбды — [&SaveContext]
2860 Объявляет — FLargeMemoryWriter& Writer = SaveContext.AdditionalFilesFromExports.Emplace_GetRef(0, true, Filename);
2861 Вызывает Writer.Serialize(Data, Size)
```

<a id="sym-1247544"></a>

## __anone0e448bf0111::WriteBulkData

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2888 · function

```
ESavePackageResult __anone0e448bf0111::WriteBulkData(FSaveContext & SaveContext,int64 & VirtualExportsFileOffset)
```

AST с фрагментами · строки 2888–3022

```
2890 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FScopedDurationTimer SaveTimer(FSavePackageStats::SerializeBulkDataTimeSec))
2890 Операция — ;
2892 Объявляет — FLinkerSave& Linker = *SaveContext.GetLinker();
2894 Записывает в Linker.Summary.BulkDataStartOffset значение Linker.Tell()
2896 Если (Linker.IsCooking() == false)
2898   Вызывает check(!Linker.HasCookedIndexBulkData())
2899   Обновляет VirtualExportsFileOffset операцией += с Linker.GetBulkDataArchive(FBulkDataCookedIndex::Default).TotalSize()
2902 Объявляет — const bool bIsOptionalRealm = SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional;
2904 Объявляет — IPackageWriter* PackageWriter = SaveContext.GetPackageWriter();
2906 Если (PackageWriter == nullptr)
2910   Вызывает check(!Linker.HasCookedIndexBulkData())
2911   Вызывает check(Linker.IsCooking() == false)
2912   Вызывает check(bIsOptionalRealm == false)
2914   Объявляет — FFileRegionMemoryWriter& Ar = Linker.GetBulkDataArchive(FBulkDataCookedIndex::Default);
2915   Если (const int64 TotalSize = Ar.TotalSize(); TotalSize > 0)
2917     Объявляет — FIoBuffer Buffer(FIoBuffer::AssumeOwnership, Ar.ReleaseOwnership(), TotalSize);
2918     Вызывает Linker.Serialize(Buffer.GetData(), Buffer.GetSize())
2919     Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с TotalSize
2922   Возвращает ESavePackageResult::Success
2927 Если (Linker.IsCooking() == false)
2929   Объявляет — const bool bSaveBulkDataByReference = SaveContext.GetSaveArgs().SaveFlags & SAVE_BulkDataByReference;
2930   Если (bSaveBulkDataByReference)
2932     Если (Linker.bUpdatingLoadedPath)
2934       Вызывает UE_LOGF(LogSavePackage, Error, "Save bulk data '%ls' FAILED, reason '%ls'", SaveContext.GetFilename(), TEXT("SAVE_BulkDataByReference is incompatible with bUpdatingLoadedPath"))
2936       Возвращает ESavePackageResult::Error
2941 Объявляет — const FName PackageName = SaveContext.GetPackage()->GetFName();
2942 Объявляет — const FPackageId PackageId = FPackageId::FromName(PackageName);
2943 Объявляет — const uint16 MultiOutputIndex = bIsOptionalRealm ? 1 : 0;
2945 Объявляет — auto GetFilePath = [&SaveContext, bIsOptionalRealm](EPackageExtension Ext, FBulkDataCookedIndex CookedIndex = FBulkDataCookedIndex::Default) -> FString { if (CookedIndex.IsDefault()) { FString FileExt = bIsOptionalRealm ? FString(".o") + LexToString(Ext) : LexToString(Ext); return FPathViews::ChangeExtension(SaveContext.GetFilename(), FileExt); } else { FString FileExt = CookedIndex.GetAsExtension() + LexToString(Ext); return FPathViews::ChangeExtension(SaveContext.GetFilename(), FileExt); } };
2959 Объявляет — auto WriteToPackageWriter = [&SaveContext, PackageWriter, bIsOptionalRealm](FFileRegionMemoryWriter& Ar, IPackageWriter::FBulkDataInfo Info) -> int64 { if (int64 TotalSize = Ar.TotalSize(); TotalSize > 0) { checkf(bIsOptionalRealm == false || Info.BulkDataType != IPackageWriter::FBulkDataInfo::Mmap, TEXT("Memory mapped bulk data is currently not supported for optional package '%s'"), *SaveContext.GetPackage()->GetName()); FIoBuffer Buffer(FIoBuffer::AssumeOwnership, Ar.ReleaseOwnership(), TotalSize); PackageWriter->WriteBulkData(Info, Buffer, Ar.GetFileRegions()); return TotalSize; } return 0; };
2973 Объявляет — FScopedSlowTask Feedback(3.0f);
2975 Вызывает Linker.ForEachBulkDataCookedIndex([&SaveContext, &PackageName, &PackageId, &WriteToPackageWriter, &GetFilePath, MultiOutputIndex](FBulkDataCookedIndex CookedIndex, FFileRegionMemoryWriter& Ar) { SaveContext.TotalPackageSizeUncompressed += WriteToPackageWriter(Ar, IPackageWriter::FBulkDataInfo { PackageName, IPackageWriter::FBulkDataInfo::BulkSegment, GetFilePath(EPackageExtension::BulkDataDefault, CookedIndex), CreateBulkDataIoChunkId(PackageId.Value(), MultiOutputIndex, CookedIndex.GetValue(), EIoChunkType::BulkData), MultiOutputIndex }); }, EBulkDataPayloadType::BulkSegment)
2987 Вызывает Feedback.EnterProgressFrame()
2990 Если (bIsOptionalRealm == false)
2992   Вызывает Linker.ForEachBulkDataCookedIndex([&SaveContext, &PackageName, &PackageId, &WriteToPackageWriter, &GetFilePath, MultiOutputIndex](FBulkDataCookedIndex CookedIndex, FFileRegionMemoryWriter& Ar) { SaveContext.TotalPackageSizeUncompressed += WriteToPackageWriter(Ar, IPackageWriter::FBulkDataInfo { PackageName, IPackageWriter::FBulkDataInfo::Optional, GetFilePath(EPackageExtension::BulkDataOptional, CookedIndex), CreateBulkDataIoChunkId(PackageId.Value(), MultiOutputIndex, CookedIndex.GetValue(), EIoChunkType::OptionalBulkData), MultiOutputIndex }); }, EBulkDataPayloadType::Optional)
3005 Вызывает Feedback.EnterProgressFrame()
3007 Вызывает Linker.ForEachBulkDataCookedIndex([&SaveContext, &PackageName, &PackageId, &WriteToPackageWriter, &GetFilePath, MultiOutputIndex](FBulkDataCookedIndex CookedIndex, FFileRegionMemoryWriter& Ar) { SaveContext.TotalPackageSizeUncompressed += WriteToPackageWriter(Ar, IPackageWriter::FBulkDataInfo { PackageName, IPackageWriter::FBulkDataInfo::Mmap, GetFilePath(EPackageExtension::BulkDataMemoryMapped), CreateBulkDataIoChunkId(PackageId.Value(), MultiOutputIndex, CookedIndex.GetValue(), EIoChunkType::MemoryMappedBulkData), MultiOutputIndex }); }, EBulkDataPayloadType::MemoryMapped)
3019 Вызывает Feedback.EnterProgressFrame()
3021 Возвращает ESavePackageResult::Success
```

<a id="sym-1247545"></a>

## __anone0e448bf0111::WriteBulkData::__anone0e448bf1002

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2946 · function

```
FString __anone0e448bf0111::WriteBulkData::__anone0e448bf1002(EPackageExtension Ext, FBulkDataCookedIndex CookedIndex = FBulkDataCookedIndex::Default)
```

Лямбда AST · строки 2946–2957

```
2945 Захват лямбды — [&SaveContext, bIsOptionalRealm]
2947 Если (CookedIndex.IsDefault())
2949   Объявляет — FString FileExt = bIsOptionalRealm ? FString(".o") + LexToString(Ext) : LexToString(Ext);
2950   Возвращает FPathViews::ChangeExtension(SaveContext.GetFilename(), FileExt)
2952 Иначе
2954   Объявляет — FString FileExt = CookedIndex.GetAsExtension() + LexToString(Ext);
2955   Возвращает FPathViews::ChangeExtension(SaveContext.GetFilename(), FileExt)
```

<a id="sym-1247546"></a>

## __anone0e448bf0111::WriteBulkData::__anone0e448bf1102

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2960 · function

```
int64 __anone0e448bf0111::WriteBulkData::__anone0e448bf1102(FFileRegionMemoryWriter& Ar, IPackageWriter::FBulkDataInfo Info)
```

Лямбда AST · строки 2960–2971

```
2959 Захват лямбды — [&SaveContext, PackageWriter, bIsOptionalRealm]
2961 Если (int64 TotalSize = Ar.TotalSize(); TotalSize > 0)
2963   Вызывает checkf(bIsOptionalRealm == false || Info.BulkDataType != IPackageWriter::FBulkDataInfo::Mmap, TEXT("Memory mapped bulk data is currently not supported for optional package '%s'"), *SaveContext.GetPackage()->GetName())
2966   Объявляет — FIoBuffer Buffer(FIoBuffer::AssumeOwnership, Ar.ReleaseOwnership(), TotalSize);
2967   Вызывает PackageWriter->WriteBulkData(Info, Buffer, Ar.GetFileRegions())
2968   Возвращает TotalSize
2970 Возвращает 0
```

<a id="sym-1247547"></a>

## __anone0e448bf0111::WriteBulkData::__anone0e448bf1202

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2976 · function

```
__anone0e448bf0111::WriteBulkData::__anone0e448bf1202(FBulkDataCookedIndex CookedIndex, FFileRegionMemoryWriter& Ar)
```

Лямбда AST · строки 2976–2985

```
2975 Захват лямбды — [&SaveContext, &PackageName, &PackageId, &WriteToPackageWriter, &GetFilePath, MultiOutputIndex]
2977 Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с WriteToPackageWriter(Ar, IPackageWriter::FBulkDataInfo { PackageName, IPackageWriter::FBulkDataInfo::BulkSegment, GetFilePath(EPackageExtension::BulkDataDefault, CookedIndex), CreateBulkDataIoChunkId(PackageId.Value(), MultiOutputIndex, CookedIndex.GetValue(), EIoChunkType::BulkData), MultiOutputIndex })
```

<a id="sym-1247548"></a>

## __anone0e448bf0111::WriteBulkData::__anone0e448bf1302

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 2993 · function

```
__anone0e448bf0111::WriteBulkData::__anone0e448bf1302(FBulkDataCookedIndex CookedIndex, FFileRegionMemoryWriter& Ar)
```

Лямбда AST · строки 2993–3002

```
2992 Захват лямбды — [&SaveContext, &PackageName, &PackageId, &WriteToPackageWriter, &GetFilePath, MultiOutputIndex]
2994 Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с WriteToPackageWriter(Ar, IPackageWriter::FBulkDataInfo { PackageName, IPackageWriter::FBulkDataInfo::Optional, GetFilePath(EPackageExtension::BulkDataOptional, CookedIndex), CreateBulkDataIoChunkId(PackageId.Value(), MultiOutputIndex, CookedIndex.GetValue(), EIoChunkType::OptionalBulkData), MultiOutputIndex })
```

<a id="sym-1247549"></a>

## __anone0e448bf0111::WriteBulkData::__anone0e448bf1402

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3008 · function

```
__anone0e448bf0111::WriteBulkData::__anone0e448bf1402(FBulkDataCookedIndex CookedIndex, FFileRegionMemoryWriter& Ar)
```

Лямбда AST · строки 3008–3017

```
3007 Захват лямбды — [&SaveContext, &PackageName, &PackageId, &WriteToPackageWriter, &GetFilePath, MultiOutputIndex]
3009 Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с WriteToPackageWriter(Ar, IPackageWriter::FBulkDataInfo { PackageName, IPackageWriter::FBulkDataInfo::Mmap, GetFilePath(EPackageExtension::BulkDataMemoryMapped), CreateBulkDataIoChunkId(PackageId.Value(), MultiOutputIndex, CookedIndex.GetValue(), EIoChunkType::MemoryMappedBulkData), MultiOutputIndex })
```

<a id="sym-1247550"></a>

## __anone0e448bf0111::BuildAndWriteTrailer

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3024 · function

```
ESavePackageResult __anone0e448bf0111::BuildAndWriteTrailer(IPackageWriter * PackageWriter,FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext,int64 & InOutCurrentOffset)
```

AST · строки 3024–3065

```
3026 Записывает в SaveContext.GetLinker()->Summary.PayloadTocOffset значение INDEX_NONE
3028 Если (SaveContext.GetLinker()->PackageTrailerBuilder.IsValid())
3032   Вызывает checkf((SaveContext.GetSaveArgs().SaveFlags & SAVE_BulkDataByReference) != 0 || SaveContext.GetLinker()->PackageTrailerBuilder->GetNumReferencedPayloads() == 0, TEXT("Attempting to build a package trailer with referenced payloads but the SAVE_BulkDataByReference flag is not set. '%s'"), *SaveContext.GetPackage()->GetName())
3035   Вызывает checkf((SaveContext.GetSaveArgs().SaveFlags & SAVE_BulkDataByReference) == 0 || SaveContext.GetLinker()->PackageTrailerBuilder->GetNumLocalPayloads() == 0, TEXT("Attempting to build a package trailer with local payloads but the SAVE_BulkDataByReference flag is set. '%s'"), *SaveContext.GetPackage()->GetName())
3038   Вызывает checkf(SaveContext.IsTextFormat() == false, TEXT("Attempting to build a package trailer for text based asset '%s', this is not supported!"), *SaveContext.GetPackage()->GetName())
3040   Записывает в SaveContext.GetLinker()->Summary.PayloadTocOffset значение InOutCurrentOffset
3041   Если (!PackageWriter)
3043     Если (!SaveContext.GetLinker()->PackageTrailerBuilder->BuildAndAppendTrailer(SaveContext.GetLinker(), *SaveContext.GetLinker(), InOutCurrentOffset))
3045       Возвращает ESavePackageResult::Error
3048   Иначе
3050     Объявляет — FLargeMemoryWriter TrailerData(0, true /* IsPersistent */);
3051     Если (!SaveContext.GetLinker()->PackageTrailerBuilder->BuildAndAppendTrailer(SaveContext.GetLinker(), TrailerData, InOutCurrentOffset))
3053       Возвращает ESavePackageResult::Error
3056     Объявляет — IPackageWriter::FPackageTrailerInfo TrailerInfo;
3057     Записывает в TrailerInfo.PackageName значение SaveContext.GetPackage()->GetFName()
3058     Вызывает PackageWriter->WritePackageTrailer(TrailerInfo, FIoBuffer(FIoBuffer::AssumeOwnership, TrailerData.ReleaseOwnership(), TrailerData.TotalSize()))
3061   Вызывает SaveContext.GetLinker()->PackageTrailerBuilder.Reset()
3064 Возвращает ESavePackageResult::Success
```

<a id="sym-1247551"></a>

## __anone0e448bf0111::WriteAdditionalExportFiles

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3067 · function

```
ESavePackageResult __anone0e448bf0111::WriteAdditionalExportFiles(FSaveContext & SaveContext)
```

AST · строки 3067–3096

```
3069 Объявляет — FSavePackageContext* SavePackageContext = SaveContext.GetSavePackageContext();
3071 Если (SaveContext.IsCooking() && SaveContext.AdditionalFilesFromExports.Num() > 0)
3073   Вызывает checkf(SaveContext.GetCurrentHarvestingRealm() != ESaveRealm::Optional, TEXT("Addtional export files is currently unsupported with optional package multi output, Package %s"), *SaveContext.GetPackage()->GetName())
3074   Объявляет — IPackageWriter* PackageWriter = SavePackageContext ? SavePackageContext->PackageWriter : nullptr;
3075   Вызывает checkf(PackageWriter, TEXT("Cooking requires a PackageWriter"))
3076   Перебор — for (FLargeMemoryWriter& Writer : SaveContext.AdditionalFilesFromExports)
3078     Объявляет — const int64 Size = Writer.TotalSize();
3079     Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с Size
3081     Объявляет — IPackageWriter::FAdditionalFileInfo FileInfo;
3082     Записывает в FileInfo.PackageName значение SaveContext.GetPackage()->GetFName()
3083     Записывает в FileInfo.Filename значение *Writer.GetArchiveName()
3085     Вызывает UE_LOGF(LogSavePackage, Verbose, "SavePackage writing additional file '%ls' due to package '%ls'.", *FileInfo.Filename, *FileInfo.PackageName.ToString())
3087     Объявляет — FIoBuffer FileData(FIoBuffer::AssumeOwnership, Writer.ReleaseOwnership(), Size);
3091     Вызывает PackageWriter->WriteAdditionalFile(FileInfo, FileData)
3093   Вызывает SaveContext.AdditionalFilesFromExports.Empty()
3095 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247552"></a>

## __anone0e448bf0111::UpdatePackageHeader

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3098 · function

```
ESavePackageResult __anone0e448bf0111::UpdatePackageHeader(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 3098–3256

```
3100 Вызывает SCOPED_SAVETIMER(UPackage_Save_UpdatePackageHeader)
3102 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
3103 Объявляет — int64 OffsetBeforeUpdates = Linker->Tell();
3104 Ветка препроцессора — #if WITH_EDITOR
3105   Объявляет — FArchiveStackTraceIgnoreScope IgnoreDiffScope(SaveContext.IsIgnoringHeaderDiff());
3109 Если (!SaveContext.IsTextFormat())
3111   Вызывает Linker->Seek(Linker->Summary.ImportOffset)
3112   Объявляет — FStructuredArchive::FStream ImportTableStream = StructuredArchiveRoot.EnterStream(TEXT("ImportTable"));
3113   Перебор — for (FObjectImport& Import : Linker->ImportMap)
3115     Операция — ImportTableStream.EnterElement() << Import
3119 Если (!SaveContext.IsTextFormat())
3121   Вызывает check(Linker->Tell() == SaveContext.OffsetAfterImportMap)
3122   Вызывает Linker->Seek(Linker->Summary.ExportOffset)
3123   Объявляет — FStructuredArchive::FStream ExportTableStream = StructuredArchiveRoot.EnterStream(TEXT("ExportTable"));
3125   Перебор — for (FObjectExport& Export : Linker->ExportMap)
3127     Операция — ExportTableStream.EnterElement() << Export
3129   Вызывает check(Linker->Tell() == SaveContext.OffsetAfterExportMap)
3133 Если (!SaveContext.IsTextFormat())
3135   Вызывает Linker->Seek(Linker->Summary.CellImportOffset)
3136   Объявляет — FStructuredArchive::FStream CellExportTableStream = StructuredArchiveRoot.EnterStream(TEXT("CellImportTable"));
3138   Перебор — for (FCellImport& CellImport : Linker->CellImportMap)
3140     Операция — CellExportTableStream.EnterElement() << CellImport
3144 Если (!SaveContext.IsTextFormat())
3146   Вызывает Linker->Seek(Linker->Summary.CellExportOffset)
3147   Объявляет — FStructuredArchive::FStream CellExportTableStream = StructuredArchiveRoot.EnterStream(TEXT("CellExportTable"));
3149   Перебор — for (FCellExport& CellExport : Linker->CellExportMap)
3151     Операция — CellExportTableStream.EnterElement() << CellExport
3156 Объявляет — bool bContainsAsset = false;
3157 Перебор — for (FObjectExport& Export : Linker->ExportMap)
3159   Обновляет bContainsAsset операцией |= с Export.bIsAsset
3166 Записывает в Linker->Summary.Generations.Last().ExportCount значение Linker->Summary.ExportCount
3167 Записывает в Linker->Summary.Generations.Last().NameCount значение Linker->Summary.NameCount
3170 Ветка препроцессора — #if (UE_BUILD_SHIPPING && WITH_EDITOR)
3171   Записывает в Linker->Summary.PackageSource значение FMath::Rand() * FMath::Rand()
3172   Ветка препроцессора — #else
3173     Записывает в Linker->Summary.PackageSource значение FCrc::StrCrc_DEPRECATED(*FPaths::GetBaseFilename(SaveContext.GetFilename()).ToUpper())
3177 Вызывает Linker->LinkerRoot->ThisRequiresLocalizationGather(Linker->RequiresLocalizationGather())
3180 Объявляет — uint32 PackageFlags = Linker->LinkerRoot->GetPackageFlags();
3181 Если (SaveContext.IsCooking() && !bContainsAsset)
3183   Обновляет PackageFlags операцией |= с PKG_ContainsNoAsset
3185 Иначе
3187   Обновляет PackageFlags операцией &= с ~PKG_ContainsNoAsset
3190 Если (Linker->IsFilterEditorOnly())
3192   Обновляет PackageFlags операцией |= с PKG_FilterEditorOnly
3194 Иначе
3196   Обновляет PackageFlags операцией &= с ~PKG_FilterEditorOnly
3198 Вызывает Linker->Summary.SetPackageFlags(PackageFlags)
3203 Объявляет — bool bNewCustomVersionsUsed = false;
3204 Перебор — for (const FCustomVersion& LinkerCustomVer : Linker->GetCustomVersions().GetAllVersions())
3206   Если (Linker->Summary.GetCustomVersionContainer().GetVersion(LinkerCustomVer.Key) == nullptr)
3208     Вызывает UE_LOGF(LogSavePackage, Error, "Unexpected custom version \"%ls\" found when saving %ls. This usually happens when export tagging and final serialization paths differ. Package will not be saved.", *LinkerCustomVer.GetFriendlyName().ToString(), *Linker->LinkerRoot->GetName())
3211     Записывает в bNewCustomVersionsUsed значение true
3214 Если (bNewCustomVersionsUsed)
3216   Возвращает ESavePackageResult::Error
3220 Если (!SaveContext.IsTextFormat())
3223   Вызывает Linker->Seek(0)
3226   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3227     Вызывает Linker->Summary.SetSavedHash(FIoHash())
3230 Иначе
3236   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3237     Объявляет — FIoHash SavedHash = SaveContext.GetPackage()->GetSavedHash();
3238     Записывает в SaveContext.PackageSavedHash значение SavedHash
3239     Вызывает Linker->Summary.SetSavedHash(SavedHash)
3243 Операция — StructuredArchiveRoot.EnterField(TEXT("Summary")) << Linker->Summary
3246 Если (!SaveContext.IsTextFormat())
3248   Вызывает check(Linker->Tell() == SaveContext.OffsetAfterPackageFileSummary)
3251 Если (!SaveContext.IsTextFormat())
3253   Вызывает Linker->Seek(OffsetBeforeUpdates)
3255 Возвращает ReturnSuccessOrCancel()
```

<a id="sym-1247553"></a>

## __anone0e448bf0111::TryCalculateSavedHashAndWriteItBackToMemoryWriter

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3258 · function

```
bool __anone0e448bf0111::TryCalculateSavedHashAndWriteItBackToMemoryWriter(FLargeMemoryWriter * Writer,FPackageFileSummary & Summary,FStringView PackageDebugName,FIoHash & OutSavedHash)
```

AST с фрагментами · строки 3258–3297

```
3261 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3273   Объявляет — int64 HashEnd = Summary.PayloadTocOffset > 0 ? Summary.PayloadTocOffset : Writer->TotalSize();
3275   Записывает в OutSavedHash значение FIoHash::HashBuffer(Writer->GetData(), HashEnd)
3276   Вызывает Summary.SetSavedHash(OutSavedHash)
3278   Объявляет — int64 SavedHashOffset = Summary.GetSavedHashRelativeOffset();
3279   Если (SavedHashOffset < 0 || SavedHashOffset + static_cast<int64>(sizeof(FIoHash)) > Writer->TotalSize())
3282     Вызывает UE_LOG(LogSavePackage, Error, TEXT("Error writing PackageSaveHash for '%.*s': GetSavedHashRelativeOffset out of range: %" INT64_FMT " not in (0, %" INT64_FMT ")."), PackageDebugName.Len(), PackageDebugName.GetData(), SavedHashOffset, Writer->TotalSize())
3285     Возвращает false
3288   Объявляет — int64 SavedWriteOffset = Writer->Tell();
3289   Вызывает Writer->Seek(SavedHashOffset)
3290   Операция — *Writer << OutSavedHash
3291   Вызывает Writer->Seek(SavedWriteOffset)
3292   Возвращает true
3293   Ветка препроцессора — #else
3294     Записывает в OutSavedHash значение FIoHash::Zero
3295     Возвращает true
```

<a id="sym-1247554"></a>

## __anone0e448bf0111::TryCalculateSavedHashAndWriteItBackToFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3299 · function

```
bool __anone0e448bf0111::TryCalculateSavedHashAndWriteItBackToFile(const FString & Filename,FPackageFileSummary & Summary,bool bByteSwapping,FStringView PackageDebugName,FIoHash & OutSavedHash)
```

AST с фрагментами · строки 3299–3353

```
3302 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3303   Объявляет — bool bWroteSavedHash = false;
3307   Объявляет — int64 HashEnd = Summary.PayloadTocOffset > 0 ? Summary.PayloadTocOffset : -1;
3308   Если (!UE::SavePackageUtilities::TryHashFile(Filename, OutSavedHash, 0 /* RangeStart */, HashEnd))
3310     Вызывает UE_LOGF(LogSavePackage, Error, "Error writing PackageSaveHash for '%.*ls': Could not hash file %ls.", PackageDebugName.Len(), PackageDebugName.GetData(), *Filename)
3313     Возвращает false
3315   Вызывает Summary.SetSavedHash(OutSavedHash)
3317   Объявляет — TUniquePtr<FArchive> ReopenedFile(IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_Append));
3318   Если (!ReopenedFile)
3320     Вызывает UE_LOGF(LogSavePackage, Error, "Error writing PackageSaveHash for '%.*ls': Could not open for writing file %ls.", PackageDebugName.Len(), PackageDebugName.GetData(), *Filename)
3323     Возвращает false
3326   Объявляет — int64 SavedHashOffset = Summary.GetSavedHashRelativeOffset();
3327   Если (SavedHashOffset < 0 || SavedHashOffset + static_cast<int64>(sizeof(FIoHash)) > ReopenedFile->TotalSize())
3330     Вызывает UE_LOG(LogSavePackage, Error, TEXT("Error writing PackageSaveHash for '%.*s': GetSavedHashRelativeOffset out of range: %" INT64_FMT " not in (0, %" INT64_FMT ")."), PackageDebugName.Len(), PackageDebugName.GetData(), SavedHashOffset, ReopenedFile->TotalSize())
3333     Возвращает false
3336   Вызывает ReopenedFile->SetByteSwapping(bByteSwapping)
3337   Вызывает ReopenedFile->Seek(SavedHashOffset)
3338   Операция — *ReopenedFile << OutSavedHash
3340   Если (ReopenedFile->IsError())
3342     Вызывает UE_LOGF(LogSavePackage, Error, "Error writing PackageSaveHash for '%.*ls': Write failed to file %ls.", PackageDebugName.Len(), PackageDebugName.GetData(), *Filename)
3345     Возвращает false
3348   Возвращает true
3349   Ветка препроцессора — #else
3350     Записывает в OutSavedHash значение FIoHash::Zero
3351     Возвращает true
```

<a id="sym-1247555"></a>

## __anone0e448bf0111::FinalizeFile

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3355 · function

```
ESavePackageResult __anone0e448bf0111::FinalizeFile(FStructuredArchive::FRecord & StructuredArchiveRoot,FSaveContext & SaveContext)
```

AST · строки 3355–3522

```
3357 Вызывает SCOPED_SAVETIMER(UPackage_Save_FinalizeFile)
3359 Объявляет — FIoHash SavedHash;
3361 Объявляет — FSavePackageContext* SavePackageContext = SaveContext.GetSavePackageContext();
3362 Объявляет — IPackageWriter* PackageWriter = SavePackageContext ? SavePackageContext->PackageWriter : nullptr;
3363 Объявляет — bool bIsOptionalRealm = SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional;
3364 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
3365 Если (PackageWriter)
3367   Объявляет — FLargeMemoryWriter* Writer = static_cast<FLargeMemoryWriter*>(Linker->Saver);
3368   Если (!TryCalculateSavedHashAndWriteItBackToMemoryWriter(Writer, Linker->Summary, SaveContext.GetFilename(), SavedHash))
3371     Возвращает ESavePackageResult::Error
3374   Объявляет — IPackageWriter::FPackageInfo PackageInfo;
3375   Записывает в PackageInfo.PackageName значение SaveContext.GetPackage()->GetFName()
3377   Если (bIsOptionalRealm)
3380     Записывает в PackageInfo.LooseFilePath значение FPathViews::ChangeExtension(SaveContext.GetFilename(), TEXT("o.") + FPaths::GetExtension(SaveContext.GetFilename()))
3381     Записывает в PackageInfo.MultiOutputIndex значение 1
3383   Иначе
3385     Записывает в PackageInfo.LooseFilePath значение SaveContext.GetFilename()
3387   Записывает в PackageInfo.HeaderSize значение Linker->Summary.TotalHeaderSize
3389   Объявляет — FPackageId PackageId = FPackageId::FromName(PackageInfo.PackageName);
3390   Записывает в PackageInfo.ChunkId значение CreateIoChunkId(PackageId.Value(), PackageInfo.MultiOutputIndex, EIoChunkType::ExportBundleData)
3392   Вызывает PackageWriter->WritePackageData(PackageInfo, *Writer, Linker->FileRegions)
3393   Вызывает SaveContext.CloseLinkerArchives()
3395 Иначе
3397   Вызывает check(!SaveContext.IsCooking())
3398   Вызывает check(!bIsOptionalRealm)
3400   Если (SaveContext.IsSaveToMemory())
3402     Объявляет — FLargeMemoryWriter* Writer = static_cast<FLargeMemoryWriter*>(Linker->Saver);
3403     Если (!TryCalculateSavedHashAndWriteItBackToMemoryWriter(Writer, Linker->Summary, SaveContext.GetFilename(), SavedHash))
3406       Возвращает ESavePackageResult::Error
3409     Объявляет — EAsyncWriteOptions WriteOptions(EAsyncWriteOptions::None);
3412     Объявляет — int64 DataSize = Writer->TotalSize();
3413     Вызывает SaveContext.AdditionalPackageFiles.Emplace(SaveContext.GetFilename(), FLargeMemoryPtr(Writer->ReleaseOwnership()), Linker->FileRegions, DataSize)
3416     Перебор — for (FSavePackageOutputFile& Entry : SaveContext.AdditionalPackageFiles)
3418       Вызывает UE::SavePackageUtilities::AsyncWriteFile(WriteOptions, Entry)
3420     Вызывает SaveContext.CloseLinkerArchives()
3422   Иначе
3422     Если (!SaveContext.IsTextFormat())
3424       Вызывает checkf(SaveContext.GetTempFilename().IsSet(), TEXT("The package should've been saved to a tmp file first! (%s)"), SaveContext.GetFilename())
3426       Объявляет — const FString* TempFilename = SaveContext.GetTempFilename().GetPtrOrNull();
3429       Если (SaveContext.CloseLinkerArchives() == false)
3431         Вызывает UE_LOGF(LogSavePackage, Error, "Error writing temp file '%ls' for '%ls'", **TempFilename, SaveContext.GetFilename())
3433         Возвращает ESavePackageResult::Error
3436       Если (!TryCalculateSavedHashAndWriteItBackToFile(*TempFilename, Linker->Summary, Linker->IsByteSwapping(), SaveContext.GetFilename(), SavedHash))
3439         Возвращает ESavePackageResult::Error
3446       Вызывает SaveContext.AdditionalPackageFiles.Emplace(SaveContext.GetFilename(), *TempFilename, 0)
3448       Объявляет — ESavePackageResult FinalizeResult = UE::SavePackageUtilities::FinalizeTempOutputFiles( SaveContext.GetTargetPackagePath(), SaveContext.AdditionalPackageFiles, SaveContext.GetFinalTimestamp());
3451       Вызывает SaveContext.SetTempFilename(TOptional<FString>())
3452       Записывает в TempFilename значение nullptr
3454       Если (FinalizeResult != ESavePackageResult::Success)
3456         Если (SaveContext.IsGenerateSaveError())
3458           Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *FString::Printf(TEXT("Error saving '%s'"), SaveContext.GetFilename()))
3460           Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *FText::Format(NSLOCTEXT("Core", "SaveWarning", "Error saving '{0}'"), FText::FromString(FString(SaveContext.GetFilename()))).ToString())
3464         Иначе
3466           Вызывает UE_LOGF(LogSavePackage, Warning, "Error saving '%ls'", SaveContext.GetFilename())
3468         Возвращает FinalizeResult
3471     Иначе
3474       Если (SaveContext.CloseLinkerArchives() == false)
3476         Вызывает UE_LOGF(LogSavePackage, Error, "Error writing temp file '%ls' for '%ls'", SaveContext.GetTempFilename().IsSet() ? *SaveContext.GetTempFilename().GetValue() : TEXT("UNKNOWN"), SaveContext.GetFilename())
3478         Возвращает ESavePackageResult::Error
3482       Записывает в SavedHash значение SaveContext.PackageSavedHash
3485       Вызывает check(SaveContext.GetTempFilename().IsSet())
3486       Вызывает check(SaveContext.GetTextFormatTempFilename().IsSet())
3487       Вызывает IFileManager::Get().Delete(*SaveContext.GetTempFilename().GetValue())
3488       Вызывает SaveContext.SetTempFilename(SaveContext.GetTextFormatTempFilename())
3489       Вызывает SaveContext.SetTextFormatTempFilename(TOptional<FString>())
3493       Вызывает SaveContext.AdditionalPackageFiles.Emplace(SaveContext.GetFilename(), SaveContext.GetTempFilename().GetValue(), 0)
3495       Объявляет — ESavePackageResult FinalizeResult = UE::SavePackageUtilities::FinalizeTempOutputFiles(SaveContext.GetTargetPackagePath(), SaveContext.AdditionalPackageFiles, SaveContext.GetFinalTimestamp());
3498       Вызывает SaveContext.SetTempFilename(TOptional<FString>())
3500       Если (FinalizeResult != ESavePackageResult::Success)
3502         Если (SaveContext.IsGenerateSaveError())
3504           Вызывает UE_LOGF(LogSavePackage, Error, "%ls", *FString::Printf(TEXT("Error saving '%s'"), SaveContext.GetFilename()))
3505           Вызывает SaveContext.GetError()->Logf(ELogVerbosity::Warning, TEXT("%s"), *FText::Format(NSLOCTEXT("Core", "SaveWarning", "Error saving '{0}'"), FText::FromString(FString(SaveContext.GetFilename()))).ToString())
3507         Иначе
3509           Вызывает UE_LOGF(LogSavePackage, Warning, "%ls", *FString::Printf(TEXT("Error saving '%s'"), SaveContext.GetFilename()))
3511         Возвращает FinalizeResult
3516 Если (SaveContext.GetCurrentHarvestingRealm() != ESaveRealm::Optional)
3518   Записывает в SaveContext.PackageSavedHash значение SavedHash
3521 Возвращает ESavePackageResult::Success
```

<a id="sym-1247556"></a>

## __anone0e448bf0111::BeginCachePlatformCookedData

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3524 · function

```
ESavePackageResult __anone0e448bf0111::BeginCachePlatformCookedData(FSaveContext & SaveContext)
```

AST · строки 3524–3561

```
3526 Ветка препроцессора — #if WITH_EDITOR
3527   Если (!SaveContext.IsCooking() || SaveContext.IsConcurrent())
3531     Возвращает ESavePackageResult::Success
3533   Объявляет — ICookedPackageWriter* CookedWriter = SaveContext.GetPackageWriter()->AsCookedPackageWriter();
3534   Вызывает check(CookedWriter)
3537   Объявляет — TArray<UObject*> ObjectsInPackage;
3538   Объявляет — UPackage* Package = SaveContext.GetPackage();
3539   Вызывает GetObjectsWithPackage(Package, ObjectsInPackage)
3540   Вызывает ObjectsInPackage.RemoveAllSwap([&SaveContext](UObject* Object) { return SaveContext.IsUnsaveable(Object, SaveContext.GetCachedObjectStatus(Object)); })
3546   Объявляет — ICookedPackageWriter::FBeginCacheForCookedPlatformDataInfo Info{ Package->GetFName(), SaveContext.GetTargetPlatform(), TConstArrayView<UObject*>(ObjectsInPackage), SaveContext.GetSaveArgs().SaveFlags };
3550   Объявляет — EPackageWriterResult Result = CookedWriter->BeginCacheForCookedPlatformData(Info);
3551   Выбор ветви — switch (Result)
3553     Ветка EPackageWriterResult::Success
3553       Возвращает ESavePackageResult::Success
3554     Ветка EPackageWriterResult::Error
3554       Возвращает ESavePackageResult::Error
3555     Ветка EPackageWriterResult::Timeout
3555       Возвращает ESavePackageResult::Timeout
3556     Ветка default
3556       Возвращает ESavePackageResult::Error
3558   Ветка препроцессора — #else
3559     Возвращает ESavePackageResult::Success
```

<a id="sym-1247557"></a>

## __anone0e448bf0111::BeginCachePlatformCookedData::__anone0e448bf1502

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3541 · function

```
__anone0e448bf0111::BeginCachePlatformCookedData::__anone0e448bf1502(UObject* Object)
```

Лямбда AST · строки 3541–3543

```
3540 Захват лямбды — [&SaveContext]
3542 Возвращает SaveContext.IsUnsaveable(Object, SaveContext.GetCachedObjectStatus(Object))
```

<a id="sym-1247558"></a>

## __anone0e448bf0111::FPostSaveArchive::FPostSaveArchive

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3570 · function

```
__anone0e448bf0111::FPostSaveArchive::FPostSaveArchive(FSaveContext & InContext)
```

AST · строки 3570–3577

```
3571 Инициализирует — : FArchiveSavePackageCollector(InContext.GetArchiveSavePackageData(), InContext.IsFilterEditorOnly(), InContext.IsSaveUnversionedProperties(), InContext.IsCooking())
3575 Записывает в ArNoDelta значение true
3576 Записывает в ArNoIntraPropertyDelta значение true
```

<a id="sym-1247559"></a>

## __anone0e448bf0111::PostSavePackage

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3580 · function

```
void __anone0e448bf0111::PostSavePackage(FSaveContext & SaveContext)
```

AST · строки 3580–3673

```
3582 Объявляет — UPackage* Package = SaveContext.GetPackage();
3584 Вызывает Package->SetPackageFlagsTo(SaveContext.GetInitialPackageFlags())
3588 Объявляет — FPostSaveArchive PostSaveArchive(SaveContext);
3590 Объявляет — const TSet<UObject*>& ObjectsToSerialize = SaveContext.GetPostSaveObjectsToSerialize();
3591 Перебор — for (UObject* Object : ObjectsToSerialize)
3593   Вызывает Object->Serialize(PostSaveArchive)
3599 Если (SaveContext.Result != ESavePackageResult::Success)
3601   Завершает вызов без значения
3605 Если (!SaveContext.IsKeepDirty())
3607   Вызывает SaveContext.GetPackage()->SetDirtyFlag(false)
3611 Если (!SaveContext.IsFromAutoSave() && !SaveContext.IsProceduralSave())
3614   Вызывает Package->ClearPackageFlags(PKG_NewlyCreated)
3618 Объявляет — uint32 SerializedPackageFlags = SaveContext.GetLinker()->Summary.GetPackageFlags();
3620 Объявляет — bool bContainsNoAsset = true;
3621 Перебор — for (FLinkerSave* Linker : SaveContext.GetLinkers())
3624   Вызывает check(Linker)
3626   Объявляет — const bool bLinkerContainsNoAsset = Linker->Summary.GetPackageFlags() & PKG_ContainsNoAsset;
3627   Обновляет bContainsNoAsset операцией &= с bLinkerContainsNoAsset
3630   Объявляет — FObjectSaveContextData& ObjectSaveContext = SaveContext.GetObjectSaveContext();
3631   Записывает в ObjectSaveContext.Object значение nullptr
3632   Вызывает Linker->OnPostSave(SaveContext.GetTargetPackagePath(), FObjectPostSaveContext(SaveContext.GetObjectSaveContext()))
3635 Если (bContainsNoAsset)
3637   Обновляет SerializedPackageFlags операцией |= с PKG_ContainsNoAsset
3639 Иначе
3641   Обновляет SerializedPackageFlags операцией &= с ~PKG_ContainsNoAsset
3643 Записывает в SaveContext.SerializedPackageFlags значение SerializedPackageFlags
3647 Ветка препроцессора — #if WITH_EDITOR
3648   Если (SaveContext.IsCooking())
3650     Вызывает GRedirectCollector.CollectSavedSoftPackageReferences(Package->GetFName(), SaveContext.GetSoftPackagesUsedInGame(), false)
3656 Объявляет — const FPackagePath& PackagePath = SaveContext.GetTargetPackagePath();
3657 Если (SaveContext.IsUpdatingLoadedPath())
3659   Ветка препроцессора — #if WITH_EDITOR
3660     Вызывает Package->SetLoadedPath(PackagePath)
3663   Вызывает SaveContext.UpdatePackageFileSize(SaveContext.PackageHeaderAndExportSize)
3664   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3665     Вызывает Package->SetSavedHash(SaveContext.PackageSavedHash)
3670 Объявляет — FObjectSaveContextData& ObjectSaveContext = SaveContext.GetObjectSaveContext();
3671 Записывает в ObjectSaveContext.Object значение nullptr
3672 Вызывает UPackage::PackageSavedWithContextEvent.Broadcast(SaveContext.GetFilename(), Package, FObjectPostSaveContext(ObjectSaveContext))
```

<a id="sym-1247560"></a>

## __anone0e448bf0111::SaveHarvestedRealms

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3675 · function

```
AUTORTFM_DISABLE ESavePackageResult __anone0e448bf0111::SaveHarvestedRealms(FSaveContext & SaveContext,ESaveRealm HarvestingContextToSave)
```

AST · строки 3675–3903

```
3678 Объявляет — FSaveContext::FSetSaveRealmToSaveScope Scope(SaveContext, HarvestingContextToSave);
3681 Объявляет — const int32 TotalSaveSteps = 12;
3682 Объявляет — FScopedSlowTask SlowTask(TotalSaveSteps, FText(), SaveContext.IsUsingSlowTask());
3685 Вызывает SlowTask.EnterProgressFrame()
3686 Записывает в SaveContext.Result значение ValidateExports(SaveContext)
3687 Если (SaveContext.Result != ESavePackageResult::Success)
3690   Записывает в SaveContext.Result значение SaveContext.Result == ESavePackageResult::EmptyRealm ? ESavePackageResult::Success : SaveContext.Result
3691   Возвращает SaveContext.Result
3695 Вызывает SlowTask.EnterProgressFrame()
3696 Записывает в SaveContext.Result значение ValidateImports(SaveContext)
3697 Если (SaveContext.Result != ESavePackageResult::Success)
3699   Возвращает SaveContext.Result
3703 Вызывает SlowTask.EnterProgressFrame()
3704 Записывает в SaveContext.Result значение CreateLinker(SaveContext)
3705 Если (SaveContext.Result != ESavePackageResult::Success)
3707   Возвращает SaveContext.Result
3711 Вызывает SlowTask.EnterProgressFrame()
3712 Записывает в SaveContext.Result значение BuildLinker(SaveContext)
3713 Если (SaveContext.Result != ESavePackageResult::Success)
3715   Возвращает SaveContext.Result
3718 Объявляет — FStructuredArchive::FRecord StructuredArchiveRoot = SaveContext.GetStructuredArchive()->Open().EnterRecord();
3721 Вызывает SlowTask.EnterProgressFrame()
3722 Записывает в SaveContext.Result значение !SaveContext.IsTextFormat() ? WritePackageHeader(StructuredArchiveRoot, SaveContext) : WritePackageTextHeader(StructuredArchiveRoot, SaveContext)
3723 Если (SaveContext.Result != ESavePackageResult::Success)
3725   Возвращает SaveContext.Result
3730 Вызывает SlowTask.EnterProgressFrame()
3731 Объявляет — FLinkerSave& Linker = *SaveContext.GetLinker();
3734 Объявляет — bool bOriginalSavingOptionalObject = Linker.IsSavingOptionalObject();
3735 Вызывает Linker.SetSavingOptionalObject(HarvestingContextToSave == ESaveRealm::Optional)
3737 Если (Linker.IsCooking())
3740   Объявляет — const bool bIsOptionalRealm = SaveContext.GetCurrentHarvestingRealm() == ESaveRealm::Optional;
3741   Объявляет — TUniquePtr<FLargeMemoryWriter> ExportsArchive = SaveContext.GetPackageWriter()->CreateLinkerExportsArchive( SaveContext.GetPackage()->GetFName(), SaveContext.GetAsset(), bIsOptionalRealm ? 1 : 0);
3743   Записывает в SaveContext.Result значение WriteCookedExports(*ExportsArchive, SaveContext)
3745   Если (SaveContext.Result == ESavePackageResult::Success)
3748     Объявляет — const int64 DataResourceSize = WriteObjectDataResources(Linker.DataResourceMap, StructuredArchiveRoot, SaveContext);
3749     Вызывает check(DataResourceSize >= 0)
3752     Записывает в SaveContext.Result значение SetSummaryTotalHeaderSize(SaveContext, (int64)Linker.Summary.TotalHeaderSize + DataResourceSize)
3753     Если (SaveContext.Result != ESavePackageResult::Success)
3755       Возвращает SaveContext.Result
3760     Объявляет — FArchiveStackTraceDisabledScope _;
3761     Вызывает Linker.Serialize(ExportsArchive->GetData(), ExportsArchive->TotalSize())
3765     Перебор — for (FObjectExport& Export : Linker.ExportMap)
3767       Если (Export.Object)
3769         Обновляет Export.SerialOffset операцией += с Linker.Summary.TotalHeaderSize
3772     Перебор — for (FCellExport& CellExport : Linker.CellExportMap)
3774       Если (CellExport.Cell)
3776         Обновляет CellExport.SerialOffset операцией += с Linker.Summary.TotalHeaderSize
3781 Иначе
3783   Записывает в SaveContext.Result значение WriteExports(StructuredArchiveRoot, SaveContext)
3786 Если (SaveContext.Result != ESavePackageResult::Success)
3788   Возвращает SaveContext.Result
3791 Вызывает Linker.SetSavingOptionalObject(bOriginalSavingOptionalObject)
3794 Объявляет — const int64 EndOfExportsOffset = SaveContext.GetLinker()->Tell();
3801 Объявляет — int64 VirtualExportsFileOffset = EndOfExportsOffset;
3805 Вызывает SlowTask.EnterProgressFrame()
3807 Записывает в SaveContext.Result значение WriteBulkData(SaveContext, VirtualExportsFileOffset)
3808 Если (SaveContext.Result != ESavePackageResult::Success)
3810   Возвращает SaveContext.Result
3812 Вызывает SaveContext.GetLinker()->OnPostSaveBulkData()
3815 Объявляет — IPackageWriter* PackageWriter = SaveContext.GetPackageWriter();
3816 Записывает в SaveContext.Result значение WriteAdditionalFiles(SaveContext, SlowTask, VirtualExportsFileOffset /* In/Out */)
3817 Если (SaveContext.Result != ESavePackageResult::Success)
3819   Возвращает SaveContext.Result
3823 Если (PackageWriter)
3825   Обновляет VirtualExportsFileOffset операцией += с PackageWriter->GetExportsFooterSize()
3827 Иначе
3829   Если (!SaveContext.IsTextFormat())
3831     Объявляет — uint32 Tag = PACKAGE_FILE_TAG;
3832     Операция — StructuredArchiveRoot.GetUnderlyingArchive() << Tag
3833     Обновляет VirtualExportsFileOffset операцией += с sizeof(Tag)
3839 Вызывает SlowTask.EnterProgressFrame()
3840 Записывает в SaveContext.Result значение BuildAndWriteTrailer(PackageWriter, StructuredArchiveRoot, SaveContext, VirtualExportsFileOffset)
3841 Если (SaveContext.Result != ESavePackageResult::Success)
3843   Возвращает SaveContext.Result
3846 Если (PackageWriter)
3848   Вызывает checkf(SaveContext.GetLinker()->Tell() == EndOfExportsOffset, TEXT("The writing of additional files is not allowed to append to the LinkerSave when using a PackageWriter."))
3851 Иначе
3853   Вызывает ensureMsgf(!GValidateVirtualExportsFileOffset || SaveContext.GetLinker()->Tell() == VirtualExportsFileOffset, TEXT("VirtualExportsFileOffset is no longer in sync (%lld vs %lld) when writing out '%s'"), VirtualExportsFileOffset, SaveContext.GetLinker()->Tell(), * SaveContext.GetPackage()->GetName())
3859 Если (SaveContext.GetCurrentHarvestingRealm() != ESaveRealm::Optional)
3861   Записывает в SaveContext.PackageHeaderAndExportSize значение VirtualExportsFileOffset
3863 Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с VirtualExportsFileOffset
3864 Перебор — for (const FSavePackageOutputFile& File : SaveContext.AdditionalPackageFiles)
3866   Обновляет SaveContext.TotalPackageSizeUncompressed операцией += с File.DataSize
3870 Вызывает SlowTask.EnterProgressFrame()
3871 Записывает в SaveContext.Result значение UpdatePackageHeader(StructuredArchiveRoot, SaveContext)
3872 Если (SaveContext.Result != ESavePackageResult::Success)
3874   Возвращает SaveContext.Result
3878 Вызывает SlowTask.EnterProgressFrame()
3879 Записывает в SaveContext.Result значение FinalizeFile(StructuredArchiveRoot, SaveContext)
3880 Если (SaveContext.Result != ESavePackageResult::Success)
3882   Возвращает SaveContext.Result
3887 Вызывает SCOPED_SAVETIMER(UPackage_Save_MarkExportLoaded)
3888 Объявляет — FLinkerSave* Linker = SaveContext.GetLinker();
3894 Перебор — for (auto& Export : Linker->ExportMap)
3896   Если (Export.Object)
3898     Вызывает Export.Object->SetFlags(RF_WasLoaded | RF_LoadCompleted)
3902 Возвращает SaveContext.Result
```

<a id="sym-1247561"></a>

## __anone0e448bf0111::InnerSaveInternal

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3908 · function

```
AUTORTFM_DISABLE ESavePackageResult __anone0e448bf0111::InnerSaveInternal(FSaveContext & SaveContext)
```

AST · строки 3908–3968

```
3911 Объявляет — const int32 TotalSaveSteps = 3;
3912 Объявляет — FScopedSlowTask SlowTask(TotalSaveSteps, FText(), SaveContext.IsUsingSlowTask());
3913 Вызывает SlowTask.MakeDialogDelayed(3.0f, SaveContext.IsFromAutoSave())
3916 Вызывает SlowTask.EnterProgressFrame()
3917 Записывает в SaveContext.GetObjectSaveContext().ObjectSaveContextPhase значение EObjectSaveContextPhase::Harvest
3918 Записывает в SaveContext.Result значение HarvestPackage(SaveContext)
3919 Если (SaveContext.Result != ESavePackageResult::Success)
3921   Возвращает SaveContext.Result
3924 Вызывает SlowTask.EnterProgressFrame()
3925 Записывает в SaveContext.Result значение ValidateRealms(SaveContext)
3926 Если (SaveContext.Result != ESavePackageResult::Success)
3928   Возвращает SaveContext.Result
3936 Объявляет — FScopedSavingFlag IsSavingFlag(SaveContext.IsConcurrent(), SaveContext.GetPackage());
3950 Вызывает SlowTask.EnterProgressFrame()
3951 Записывает в SaveContext.GetObjectSaveContext().ObjectSaveContextPhase значение EObjectSaveContextPhase::Write
3952 Перебор — for (ESaveRealm HarvestingContext : SaveContext.GetHarvestedRealmsToSave())
3954   Записывает в SaveContext.Result значение SaveHarvestedRealms(SaveContext, HarvestingContext)
3955   Если (SaveContext.Result != ESavePackageResult::Success)
3957     Возвращает SaveContext.Result
3962 Вызывает SaveContext.GetPackage()->SetFlags(RF_WasLoaded | RF_LoadCompleted)
3963 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3964   Вызывает SaveContext.GetPackage()->SetHasBeenEndLoaded(true)
3967 Возвращает SaveContext.Result
```

<a id="sym-1247562"></a>

## __anone0e448bf0111::WriteAdditionalFiles

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 3977 · function

```
ESavePackageResult __anone0e448bf0111::WriteAdditionalFiles(FSaveContext & SaveContext,FScopedSlowTask & SlowTask,int64 & VirtualExportsFileOffset)
```

AST · строки 3977–4004

```
3979 Вызывает SlowTask.EnterProgressFrame()
3982 Объявляет — ESavePackageResult Result = UE::SavePackageUtilities::AppendAdditionalData(*SaveContext.GetLinker(), VirtualExportsFileOffset, SaveContext.GetSavePackageContext());
3983 Если (Result != ESavePackageResult::Success)
3985   Возвращает Result
3989 Записывает в Result значение UE::SavePackageUtilities::CreatePayloadSidecarFile(*SaveContext.GetLinker(), SaveContext.GetTargetPackagePath(), SaveContext.IsSaveToMemory(), SaveContext.AdditionalPackageFiles, SaveContext.GetSavePackageContext())
3991 Если (Result != ESavePackageResult::Success)
3993   Возвращает Result
3997 Вызывает SlowTask.EnterProgressFrame()
3998 Записывает в Result значение WriteAdditionalExportFiles(SaveContext)
3999 Если (Result != ESavePackageResult::Success)
4001   Возвращает Result
4003 Возвращает ESavePackageResult::Success
```

<a id="sym-1247563"></a>

## __anone0e448bf0111::GetSlowTaskStatusMessage

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4006 · function

```
FText __anone0e448bf0111::GetSlowTaskStatusMessage(const FSaveContext & SaveContext)
```

AST · строки 4006–4012

```
4008 Объявляет — FString CleanFilename = FPaths::GetCleanFilename(SaveContext.GetFilename());
4009 Объявляет — FFormatNamedArguments Args;
4010 Вызывает Args.Add(TEXT("CleanFilename"), FText::FromString(CleanFilename))
4011 Возвращает FText::Format(NSLOCTEXT("Core", "SavingFile", "Saving file: {CleanFilename}..."), Args)
```

<a id="sym-1247564"></a>

## __anone0e448bf0111::BeginSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4014 · function

```
void __anone0e448bf0111::BeginSave(FSaveContext & SaveContext,FScopedSlowTask * SlowTask=nullptr)
```

AST · строки 4014–4096

```
4016 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackage::BeginSave)
4018 Если (SlowTask)
4020   Вызывает SlowTask->EnterProgressFrame()
4023 Записывает в SaveContext.Result значение ValidatePackage(SaveContext)
4024 Если (SaveContext.Result != ESavePackageResult::Success)
4026   Завершает вызов без значения
4030 Если (SlowTask)
4032   Вызывает SlowTask->EnterProgressFrame()
4035 Если (!SaveContext.IsConcurrent())
4039   Объявляет — UPackage* Package = SaveContext.GetPackage();
4040   Вызывает ConditionalFlushAsyncLoadingForSave(Package)
4041   Вызывает (*GFlushStreamingFunc)()
4043   Вызывает EnsurePackageLocalization(Package, SaveContext)
4046   Вызывает EnsureLoadingComplete(Package)
4051 Если (SlowTask)
4053   Вызывает SlowTask->EnterProgressFrame()
4055 Вызывает PreSavePackage(SaveContext)
4056 Если (SaveContext.GetAsset() && !SaveContext.IsConcurrent())
4058   Объявляет — FObjectSaveContextData& ObjectSaveContext = SaveContext.GetObjectSaveContext();
4059   Вызывает UE::SavePackageUtilities::CallPreSaveRoot(SaveContext.GetAsset(), ObjectSaveContext)
4060   Вызывает SaveContext.SetPostSaveRootRequired(true)
4061   Вызывает SaveContext.SetPreSaveCleanup(ObjectSaveContext.bCleanupRequired)
4064 Если (SlowTask)
4066   Вызывает SlowTask->EnterProgressFrame()
4068 Если (!SaveContext.IsConcurrent())
4071   Объявляет — IPackageWriter* PackageWriter = SaveContext.GetPackageWriter();
4072   Если (!PackageWriter || !PackageWriter->IsPreSaveCompleted())
4074     Записывает в SaveContext.GetObjectSaveContext().ObjectSaveContextPhase значение EObjectSaveContextPhase::PreSave
4075     Записывает в SaveContext.Result значение RoutePresave(SaveContext)
4076     Если (SaveContext.Result != ESavePackageResult::Success)
4078       Завершает вызов без значения
4086   Записывает в SaveContext.Result значение BeginCachePlatformCookedData(SaveContext)
4087   Если (SaveContext.Result != ESavePackageResult::Success)
4089     Завершает вызов без значения
4094   Вызывает ResetLoadersForSave(SaveContext.GetPackage(), SaveContext.GetFilename())
```

<a id="sym-1247565"></a>

## __anone0e448bf0111::InnerSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4098 · function

```
AUTORTFM_DISABLE void __anone0e448bf0111::InnerSave(FSaveContext & SaveContext,FScopedSlowTask * SlowTask=nullptr)
```

AST · строки 4098–4105

```
4100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackage::InnerSave)
4102 Записывает в SaveContext.Result значение InnerSaveInternal(SaveContext)
```

<a id="sym-1247566"></a>

## __anone0e448bf0111::EndSave

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4107 · function

```
void __anone0e448bf0111::EndSave(FSaveContext & SaveContext,FScopedSlowTask * SlowTask=nullptr)
```

AST · строки 4107–4130

```
4109 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackage::EndSave)
4112 Если (SlowTask)
4114   Вызывает SlowTask->EnterProgressFrame()
4117 Если (SaveContext.GetPostSaveRootRequired() && SaveContext.GetAsset())
4119   Записывает в SaveContext.GetObjectSaveContext().ObjectSaveContextPhase значение EObjectSaveContextPhase::PostSave
4120   Вызывает UE::SavePackageUtilities::CallPostSaveRoot(SaveContext.GetAsset(), SaveContext.GetObjectSaveContext(), SaveContext.GetPreSaveCleanup())
4121   Вызывает SaveContext.SetPostSaveRootRequired(false)
4125 Если (SlowTask)
4127   Вызывает SlowTask->EnterProgressFrame()
4129 Вызывает PostSavePackage(SaveContext)
```

<a id="sym-1247567"></a>

## UPackage::SaveAsync

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4140 · function

```
UE::Tasks::TTask<FSavePackageResultStruct> UPackage::SaveAsync(UPackage * InPackage,UObject * InAsset,const TCHAR * InFilename,const FSavePackageArgs & SaveArgs)
```

AST · строки 4140–4210

```
4143 Вызывает AutoRTFM::UnreachableIfClosed("TODO: Mark this function as AUTORTFM_DISABLED and fixup callers")
4145 Вызывает COOK_STAT(FSavePackageStats::NumPackagesSaved++)
4147 Объявляет — auto SaveContext = MakeShared<FSaveContext>(InPackage, InAsset, InFilename, SaveArgs);
4152 Объявляет — auto AbortFlag = MakeShared<bool>(false);
4153 Объявляет — auto BeginTask = UE::Tasks::Launch( TEXT("BeginSave"), [SaveContext, AbortFlag]() { AutoRTFM::UnreachableIfClosed("This should never get called under autortfm"); COOK_SAVEPACKAGE_SCOPE(SaveContext->GetPackage()); BeginSave(*SaveContext); *AbortFlag = (SaveContext->Result != ESavePackageResult::Success); }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadHiPri );
4171 Объявляет — auto InnerTask = UE::Tasks::Launch( TEXT("InnerSave"), [SaveContext, AbortFlag]() { if (!*AbortFlag) { AutoRTFM::UnreachableIfClosed("This should never get called under autortfm"); COOK_SAVEPACKAGE_SCOPE(SaveContext->GetPackage()); InnerSave(*SaveContext); } }, BeginTask );
4188 Объявляет — auto EndTask = UE::Tasks::Launch( TEXT("EndSave"), [SaveContext, AbortFlag]() { if (!*AbortFlag) { AutoRTFM::UnreachableIfClosed("This should never get called under autortfm"); COOK_SAVEPACKAGE_SCOPE(SaveContext->GetPackage()); EndSave(*SaveContext); } return SaveContext->GetFinalResult(); }, InnerTask, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadHiPri );
4209 Возвращает EndTask
```

<a id="sym-1247568"></a>

## UPackage::SaveAsync::__anone0e448bf1602

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4157 · function

```
UPackage::SaveAsync::__anone0e448bf1602()
```

Лямбда AST · строки 4157–4165

```
4156 Захват лямбды — [SaveContext, AbortFlag]
4158 Вызывает AutoRTFM::UnreachableIfClosed("This should never get called under autortfm")
4160 Вызывает COOK_SAVEPACKAGE_SCOPE(SaveContext->GetPackage())
4162 Вызывает BeginSave(*SaveContext)
4164 Записывает в *AbortFlag значение (SaveContext->Result != ESavePackageResult::Success)
```

<a id="sym-1247569"></a>

## UPackage::SaveAsync::__anone0e448bf1702

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4175 · function

```
UPackage::SaveAsync::__anone0e448bf1702()
```

Лямбда AST · строки 4175–4184

```
4174 Захват лямбды — [SaveContext, AbortFlag]
4176 Если (!*AbortFlag)
4178   Вызывает AutoRTFM::UnreachableIfClosed("This should never get called under autortfm")
4180   Вызывает COOK_SAVEPACKAGE_SCOPE(SaveContext->GetPackage())
4182   Вызывает InnerSave(*SaveContext)
```

<a id="sym-1247570"></a>

## UPackage::SaveAsync::__anone0e448bf1802

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4192 · function

```
UPackage::SaveAsync::__anone0e448bf1802()
```

Лямбда AST · строки 4192–4203

```
4191 Захват лямбды — [SaveContext, AbortFlag]
4193 Если (!*AbortFlag)
4195   Вызывает AutoRTFM::UnreachableIfClosed("This should never get called under autortfm")
4197   Вызывает COOK_SAVEPACKAGE_SCOPE(SaveContext->GetPackage())
4199   Вызывает EndSave(*SaveContext)
4202 Возвращает SaveContext->GetFinalResult()
```

<a id="sym-1247571"></a>

## UPackage::Save

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4212 · function

```
FSavePackageResultStruct UPackage::Save(UPackage * InPackage,UObject * InAsset,const TCHAR * InFilename,const FSavePackageArgs & SaveArgs)
```

AST · строки 4212–4240

```
4215 Вызывает AutoRTFM::UnreachableIfClosed("TODO: Mark this function as AUTORTFM_DISABLED and fixup callers")
4217 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackage::Save)
4219 Вызывает COOK_SAVEPACKAGE_SCOPE(InPackage)
4220 Вызывает COOK_STAT(FSavePackageStats::NumPackagesSaved++)
4222 Объявляет — FSaveContext SaveContext(InPackage, InAsset, InFilename, SaveArgs);
4225 Объявляет — const int32 TotalSaveSteps = 8;
4226 Объявляет — FScopedSlowTask SlowTask(TotalSaveSteps, GetSlowTaskStatusMessage(SaveContext), SaveContext.IsUsingSlowTask());
4227 Вызывает SlowTask.MakeDialogDelayed(3.0f, SaveContext.IsFromAutoSave())
4229 Вызывает BeginSave(SaveContext, &SlowTask)
4230 Если (SaveContext.Result != ESavePackageResult::Success)
4232   Возвращает SaveContext.Result
4235 Вызывает SlowTask.EnterProgressFrame()
4236 Вызывает InnerSave(SaveContext, &SlowTask)
4237 Вызывает EndSave(SaveContext, &SlowTask)
4239 Возвращает SaveContext.GetFinalResult()
```

<a id="sym-1247572"></a>

## UPackage::SaveConcurrent

Source/Runtime/CoreUObject/Private/UObject/SavePackage2.cpp, строка 4244 · function

```
ESavePackageResult UPackage::SaveConcurrent(TArrayView<FPackageSaveInfo> InPackages,const FSavePackageArgs & SaveArgs,TArray<FSavePackageResultStruct> & OutResults)
```

AST с фрагментами · строки 4244–4332

```
4246 Вызывает AutoRTFM::UnreachableIfClosed("TODO: Mark this function as AUTORTFM_DISABLED and fixup callers")
4248 Объявляет — const int32 TotalSaveSteps = 4;
4249 Объявляет — FScopedSlowTask SlowTask(TotalSaveSteps, NSLOCTEXT("Core", "SavingFiles", "Saving files..."), SaveArgs.bSlowTask);
4250 Вызывает SlowTask.MakeDialogDelayed(3.0f, !!(SaveArgs.SaveFlags & SAVE_FromAutosave))
4253 Вызывает SlowTask.EnterProgressFrame()
4254 Объявляет — TArray<FSaveContext> PackageSaveContexts;
4256 Вызывает SCOPED_SAVETIMER(UPackage_SaveConcurrent_PreSave)
4257 Перебор — for (FPackageSaveInfo& PackageSaveInfo : InPackages)
4259   Объявляет — FSaveContext& SaveContext = PackageSaveContexts.Emplace_GetRef(PackageSaveInfo.Package, PackageSaveInfo.Package->FindAssetInPackage(), *PackageSaveInfo.Filename, SaveArgs);
4262   Записывает в SaveContext.Result значение ValidatePackage(SaveContext)
4263   Если (SaveContext.Result != ESavePackageResult::Success)
4265     Переходит к следующей итерации — continue;
4269   Вызывает EnsurePackageLocalization(SaveContext.GetPackage(), SaveContext)
4270   Вызывает EnsureLoadingComplete(SaveContext.GetPackage())
4273   Вызывает PreSavePackage(SaveContext)
4274   Если (SaveContext.GetAsset())
4276     Вызывает SCOPED_SAVETIMER(UPackage_SaveConcurrent_PreSaveRoot)
4277     Объявляет — FObjectSaveContextData& ObjectSaveContext = SaveContext.GetObjectSaveContext();
4278     Вызывает UE::SavePackageUtilities::CallPreSaveRoot(SaveContext.GetAsset(), ObjectSaveContext)
4279     Вызывает SaveContext.SetPreSaveCleanup(ObjectSaveContext.bCleanupRequired)
4283   Записывает в SaveContext.Result значение RoutePresave(SaveContext)
4284   Если (SaveContext.Result != ESavePackageResult::Success)
4286     Переходит к следующей итерации — continue;
4291 Вызывает SlowTask.EnterProgressFrame()
4294 Вызывает SCOPED_SAVETIMER(UPackage_SaveConcurrent_ResetLoadersForSave)
4295 Вызывает ResetLoadersForSave(InPackages)
4298 Вызывает SlowTask.EnterProgressFrame()
4300 Вызывает SCOPED_SAVETIMER(UPackage_SaveConcurrent)
4306 Вызывает ParallelFor(PackageSaveContexts.Num(), [&PackageSaveContexts] AUTORTFM_DISABLE (int32 PackageIdx) { InnerSaveInternal(PackageSaveContexts[PackageIdx]); })
4313 Вызывает SlowTask.EnterProgressFrame()
4315 Вызывает SCOPED_SAVETIMER(UPackage_SaveConcurrent_PostSave)
4316 Перебор — for (FSaveContext& SaveContext : PackageSaveContexts)
4319   Если (SaveContext.GetAsset())
4321     Вызывает UE::SavePackageUtilities::CallPostSaveRoot(SaveContext.GetAsset(), SaveContext.GetObjectSaveContext(), SaveContext.GetPreSaveCleanup())
4322     Вызывает SaveContext.SetPreSaveCleanup(false)
4326   Вызывает PostSavePackage(SaveContext)
4327   Вызывает OutResults.Add(SaveContext.GetFinalResult())
4331 Возвращает ESavePackageResult::Success
```

<a id="sym-1247573"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY(LogScriptFrame)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1247574"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogScriptCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1247575"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_ScriptVmTime_Total)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1247576"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_ScriptNativeTime_Total)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1247577"></a>

## CheckRunaway

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 113 · function

```
void CheckRunaway()
```

AST · строки 113–124

```
115 Объявляет — FBlueprintContextTracker& ContextTracker = FBlueprintContextTracker::Get();
116 Объявляет — int32 RunawayCount = ContextTracker.AddRunaway();
120 Если (UNLIKELY((RunawayCount & 0xFF) == 0))
122   Вызывает ContextTracker.EnforceScriptTimeLimit()
```

<a id="sym-1247578"></a>

## GInitRunaway

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 126 · function

```
void GInitRunaway()
```

AST · строки 126–129

```
128 Вызывает FBlueprintContextTracker::Get().ResetRunaway()
```

<a id="sym-1247579"></a>

## CheckRunaway

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 133 · function

```
void CheckRunaway()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1247580"></a>

## GInitRunaway

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 134 · function

```
void GInitRunaway()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1247581"></a>

## FBlueprintContext::FBlueprintContext

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 194 · function

```
FBlueprintContext::FBlueprintContext()
```

Границы Ctags · строки 194–204

```
203 Вызывает ensure(BlueprintContextVirtualStackAllocatorDecommitMode >= 0 && BlueprintContextVirtualStackAllocatorDecommitMode < (int)EVirtualStackAllocatorDecommitMode::NumModes)
```

<a id="sym-1247582"></a>

## FBlueprintContextGetThreadSingletonImpl

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 209 · function

```
FBlueprintContext * FBlueprintContextGetThreadSingletonImpl()
```

AST · строки 209–213

```
211 Объявляет — static thread_local FBlueprintContext ThreadLocalContext;
212 Возвращает &ThreadLocalContext
```

<a id="sym-1247583"></a>

## FBlueprintContext::GetThreadSingleton

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 215 · function

```
FBlueprintContext * FBlueprintContext::GetThreadSingleton()
```

AST с фрагментами · строки 215–223

```
217 Объявляет — FBlueprintContext* Result;
221 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { Result = FBlueprintContextGetThreadSingletonImpl(); }
222 Возвращает Result
```

<a id="sym-1247584"></a>

## FBlueprintCoreDelegates::ThrowScriptException

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 225 · function

```
void FBlueprintCoreDelegates::ThrowScriptException(const UObject * ActiveObject,FFrame & StackFrame,const FBlueprintExceptionInfo & Info)
```

AST · строки 225–275

```
227 Объявляет — bool bShouldLogWarning = true;
229 Выбор ветви — switch (Info.GetType())
231   Ветка EBlueprintExceptionType::Breakpoint
232   Ветка EBlueprintExceptionType::Tracepoint
233   Ветка EBlueprintExceptionType::WireTracepoint
235     Записывает в bShouldLogWarning значение false
236     Выходит из ближайшего цикла или switch — break;
237   Ветка препроцессора — #if WITH_EDITOR && DO_BLUEPRINT_GUARD
238     Ветка EBlueprintExceptionType::AccessViolation
239       Записывает в bShouldLogWarning значение FBlueprintContextTracker::Get().RecordAccessViolation(ActiveObject)
240       Выходит из ближайшего цикла или switch — break;
242   Ветка default
244     Выходит из ближайшего цикла или switch — break;
247 Если (bShouldLogWarning)
249   Вызывает UE_SUPPRESS(LogScript, Warning, const_cast<FFrame*>(&StackFrame)->Logf(TEXT("%s"), *(Info.GetDescription().ToString())))
253 Если (IsInGameThread())
255   Ветка препроцессора — #if DO_BLUEPRINT_GUARD
257     Если (bShouldLogWarning && (OnScriptException.IsBound() == false) && !GShortScriptWarnings)
259       Вызывает UE_LOGF(LogScript, Warning, "%ls", *StackFrame.GetStackTrace())
262   Вызывает OnScriptException.Broadcast(ActiveObject, StackFrame, Info)
265 Если (Info.GetType() == EBlueprintExceptionType::AbortExecution)
268   Записывает в StackFrame.bAbortingExecution значение true
271 Если (Info.GetType() == EBlueprintExceptionType::FatalError)
```

<a id="sym-1247585"></a>

## FBlueprintCoreDelegates::InstrumentScriptEvent

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 277 · function

```
void FBlueprintCoreDelegates::InstrumentScriptEvent(const FScriptInstrumentationSignal & Info)
```

Передаёт управление OnScriptProfilingEvent.Broadcast с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает OnScriptProfilingEvent.Broadcast(Info)
```

<a id="sym-1247586"></a>

## FBlueprintCoreDelegates::SetScriptMaximumLoopIterations

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 282 · function

```
void FBlueprintCoreDelegates::SetScriptMaximumLoopIterations(const int32 MaximumLoopIterations)
```

AST · строки 282–288

```
284 Если (ensure(MaximumLoopIterations > 0))
286   Записывает в GMaximumScriptLoopIterations значение MaximumLoopIterations
```

<a id="sym-1247587"></a>

## FBlueprintCoreDelegates::IsDebuggingEnabled

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 290 · function

```
bool FBlueprintCoreDelegates::IsDebuggingEnabled()
```

AST · строки 290–297

```
292 Ветка препроцессора — #if WITH_EDITORONLY_DATA
293   Возвращает GIsEditor
294   Ветка препроцессора — #else
295     Возвращает FBlueprintCoreDelegates::OnScriptException.IsBound()
```

<a id="sym-1247588"></a>

## FBlueprintContextTracker::Get

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 304 · function

```
FBlueprintContextTracker & FBlueprintContextTracker::Get()
```

Границы Ctags · строки 304–307

```
306 Возвращает TThreadSingleton<FBlueprintContextTracker>::Get()
```

<a id="sym-1247589"></a>

## FBlueprintContextTracker::TryGet

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 309 · function

```
const FBlueprintContextTracker * FBlueprintContextTracker::TryGet()
```

AST · строки 309–312

```
311 Возвращает TThreadSingleton<FBlueprintContextTracker>::TryGet()
```

<a id="sym-1247590"></a>

## FBlueprintContextTracker::ResetRunaway

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 314 · function

```
void FBlueprintContextTracker::ResetRunaway()
```

AST · строки 314–320

```
316 Записывает в Runaway значение 0
317 Записывает в Recurse значение 0
318 Записывает в bRanaway значение false
319 Записывает в bScriptTimedOut значение false
```

<a id="sym-1247591"></a>

## FBlueprintContextTracker::EnterScriptContext

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 322 · function

```
void FBlueprintContextTracker::EnterScriptContext(const UObject * ContextObject,const UFunction * ContextFunction)
```

AST · строки 322–331

```
324 Операция — ScriptEntryTag++
326 Если (IsInGameThread())
329   Вызывает OnEnterScriptContext.Broadcast(*this, ContextObject, ContextFunction)
```

<a id="sym-1247592"></a>

## FBlueprintContextTracker::ExitScriptContext

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 333 · function

```
void FBlueprintContextTracker::ExitScriptContext()
```

AST · строки 333–343

```
335 Если (IsInGameThread())
337   Вызывает OnExitScriptContext.Broadcast(*this)
340 Операция — ScriptEntryTag--
342 Вызывает check(ScriptEntryTag >= 0)
```

<a id="sym-1247593"></a>

## FBlueprintContextTracker::EnforceScriptTimeLimit

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 345 · function

```
void FBlueprintContextTracker::EnforceScriptTimeLimit()
```

AST · строки 345–354

```
347 Если (GMaximumScriptLoopIterations < INT32_MAX && UE::FScriptTimeLimiter::Get().HasExceededTimeLimit())
350   Записывает в Runaway значение GMaximumScriptLoopIterations + 1
351   Записывает в bRanaway значение true
352   Записывает в bScriptTimedOut значение true
```

<a id="sym-1247594"></a>

## FBlueprintContextTracker::RecordAccessViolation

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 356 · function

```
bool FBlueprintContextTracker::RecordAccessViolation(const UObject * Object)
```

AST · строки 356–382

```
359 Операция — struct FIntConfigValueHelper { int32 Value; FIntConfigValueHelper() : Value(0) { GConfig->GetInt(TEXT("ScriptErrorLog"), TEXT("MaxNumOfAccessViolation"), Value, GEditorIni); } }
369 Объявляет — static const FIntConfigValueHelper MaxNumOfAccessViolation;
370 Если (MaxNumOfAccessViolation.Value > 0)
372   Объявляет — const FName ActiveObjectName = Object ? Object->GetFName() : FName();
373   Объявляет — int32& Num = DisplayedWarningsMap.FindOrAdd(ActiveObjectName);
374   Операция — Num++
375   Если (Num > MaxNumOfAccessViolation.Value)
378     Возвращает false
381 Возвращает true
```

<a id="sym-1247595"></a>

## FBlueprintContextTracker::RecordAccessViolation::FIntConfigValueHelper::FIntConfigValueHelper

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 363 · function

```
FBlueprintContextTracker::RecordAccessViolation::FIntConfigValueHelper::FIntConfigValueHelper()
```

AST · строки 363–366

```
363 Инициализирует — : Value(0)
365 Вызывает GConfig->GetInt(TEXT("ScriptErrorLog"), TEXT("MaxNumOfAccessViolation"), Value, GEditorIni)
```

<a id="sym-1247596"></a>

## PrintScriptCallStackImpl

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 387 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void PrintScriptCallStackImpl()
```

AST с фрагментами · строки 387–440

```
389 Объявляет — TStringBuilder<4096> ScriptStack;
391 Ветка препроцессора — #if WITH_VERSE_VM
392   Объявляет — FString VerseVMStack = AutoRTFM::Open([] AUTORTFM_DISABLE { TStringBuilder<4096> VerseVMBuilder; if (const Verse::FNativeFrame* NativeFrame = Verse::FContext::NativeFrame()) { VerseVMBuilder << TEXT("\n\nVerse VM Call Stack:\n"); // We walk from the innermost native-frame boundary, not the interpreter's live PC/Frame/Task.
			// Those live on the interpreter's stack frame (FInterpreter::State) and aren't stored anywhere // the crash path can read. If a crash originates mid-bytecode in the interpreter loop, one or more // leaf VFrames will be missing from the printed stack. NativeFrame->WalkCallstackFrames( /*PC*/ nullptr, /*Frame*/ nullptr, /*Task*/ nullptr, [&VerseVMBuilder] AUTORTFM_DISABLE (const Verse::FOp* PC, const Verse::VFrame* Frame) { Frame->GetStackDescription(VerseVMBuilder, PC); }, [&VerseVMBuilder] AUTORTFM_DISABLE (const Verse::FNativeFrame* Frame) { Frame->GetStackDescription(VerseVMBuilder); }); } return FString(VerseVMBuilder); });
421   Операция — ScriptStack << MoveTemp(VerseVMStack)
424 Если (const FBlueprintContextTracker* BlueprintExceptionTracker = FBlueprintContextTracker::TryGet())
426   Объявляет — TArrayView<const FFrame* const> RawStack = BlueprintExceptionTracker->GetCurrentScriptStack();
427   Операция — ScriptStack << TEXT("\n\nScript Stack (") << RawStack.Num() << TEXT(" frames) :\n")
429   Цикл — for (int32 FrameIdx = RawStack.Num() - 1; FrameIdx >= 0; --FrameIdx)
431     Вызывает RawStack[FrameIdx]->GetStackDescription(ScriptStack)
432     Операция — ScriptStack << TEXT("\n")
436 Если (ScriptStack.Len() > 0)
438   Вызывает UE_LOGF(LogOutputDevice, Warning, "%ls", *ScriptStack)
```

<a id="sym-1247597"></a>

## FEditorScriptExecutionGuard::FEditorScriptExecutionGuard

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 450 · function

```
FEditorScriptExecutionGuard::FEditorScriptExecutionGuard()
```

AST · строки 450–461

```
451 Инициализирует — : bOldGAllowScriptExecutionInEditor(GAllowActorScriptExecutionInEditor)
453 Вызывает check(IsInGameThread())
455 Записывает в GAllowActorScriptExecutionInEditor значение true
457 Если ( GIsEditor && !FApp::IsGame() )
459   Вызывает GInitRunaway()
```

<a id="sym-1247598"></a>

## FEditorScriptExecutionGuard::~FEditorScriptExecutionGuard

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 463 · function

```
FEditorScriptExecutionGuard::~FEditorScriptExecutionGuard()
```

Выполняет присваивание GAllowActorScriptExecutionInEditor из bOldGAllowScriptExecutionInEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в GAllowActorScriptExecutionInEditor значение bOldGAllowScriptExecutionInEditor
```

<a id="sym-1247599"></a>

## IsValidCPPIdentifierChar

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 468 · function

```
bool IsValidCPPIdentifierChar(TCHAR Char)
```

AST · строки 468–474

```
470 Возвращает Char == TCHAR('_') || (Char >= TCHAR('a') && Char <= TCHAR('z')) || (Char >= TCHAR('A') && Char <= TCHAR('Z')) || (Char >= TCHAR('0') && Char <= TCHAR('9'))
```

<a id="sym-1247600"></a>

## ToValidCPPIdentifierChars

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 476 · function

```
FString ToValidCPPIdentifierChars(TCHAR Char)
```

AST · строки 476–508

```
478 Объявляет — FString Ret;
479 Объявляет — int32 RawValue = Char;
480 Объявляет — int32 Counter = 0;
481 Цикл с условием — while (RawValue != 0)
483   Объявляет — int32 Digit = RawValue % 63;
484   Записывает в RawValue значение (RawValue - Digit) / 63
486   Объявляет — TCHAR SafeChar;
487   Если (Digit <= 25)
489     Записывает в SafeChar значение TCHAR(TCHAR('a') + (25 - Digit))
491   Иначе
491     Если (Digit <= 51)
493       Записывает в SafeChar значение TCHAR(TCHAR('A') + (51 - Digit))
495     Иначе
495       Если (Digit <= 61)
497         Записывает в SafeChar значение TCHAR(TCHAR('0') + (61 - Digit))
499       Иначе
501         Вызывает check(Digit == 62)
502         Записывает в SafeChar значение TCHAR('_')
505   Вызывает Ret.AppendChar(SafeChar)
507 Возвращает Ret
```

<a id="sym-1247601"></a>

## UnicodeToCPPIdentifier

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 510 · function

```
FString UnicodeToCPPIdentifier(const FString & InName,bool bDeprecated,const TCHAR * Prefix)
```

AST · строки 510–549

```
518 Объявляет — FString Ret = InName;
521 Объявляет — FString Postfix = "__pf";
522 Перебор — for (auto& Char : Ret)
525   Если (!IsValidCPPIdentifierChar(Char))
529     Вызывает Postfix.Append(ToValidCPPIdentifierChars(Char))
530     Записывает в Char значение TCHAR('x')
534 Объявляет — FString PrefixStr(Prefix);
536 Если (!PrefixStr.Len() && Ret.Len() && FChar::IsDigit(Ret[0]))
538   Вызывает Ret.InsertAt(0, TCHAR('_'))
540 Записывает в Ret значение PrefixStr + Ret + Postfix
543 Если (InName == TEXT("Replicate to server"))
545   Записывает в Ret значение TEXT("MagicNameWorkaround")
548 Возвращает bDeprecated ? Ret + TEXT("_DEPRECATED") : Ret
```

<a id="sym-1247602"></a>

## FFrame::Step

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 555 · function

```
void FFrame::Step(UObject * Context,RESULT_DECL)
```

AST · строки 555–559

```
557 Объявляет — int32 B = *Code++;
558 Вызывает (GNatives[B])(Context,*this,RESULT_PARAM)
```

<a id="sym-1247603"></a>

## FFrame::StepExplicitProperty

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 561 · function

```
void FFrame::StepExplicitProperty(void * const Result,FProperty * Property)
```

AST · строки 561–585

```
563 Вызывает checkSlow(Result != NULL)
565 Если (Property->PropertyFlags & CPF_OutParm)
568   Объявляет — FOutParmRec* Out = OutParms;
569   Вызывает checkSlow(Out)
570   Цикл с условием — while (Out->Property != Property)
572     Записывает в Out значение Out->NextOutParm
573     Вызывает checkSlow(Out)
575   Записывает в MostRecentPropertyAddress значение Out->PropAddr
576   Записывает в MostRecentPropertyContainer значение nullptr
579 Иначе
581   Записывает в MostRecentPropertyAddress значение Property->ContainerPtrToValuePtr<uint8>(Locals)
582   Записывает в MostRecentPropertyContainer значение Locals
583   Вызывает Property->CopyCompleteValueToScriptVM_InContainer(Result, MostRecentPropertyContainer)
```

<a id="sym-1247604"></a>

## ShowKismetScriptStackOnWarnings

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 590 · function

```
bool ShowKismetScriptStackOnWarnings()
```

AST · строки 590–608

```
592 Объявляет — static bool ShowScriptStackForScriptWarning = false;
593 Объявляет — static bool CheckScriptWarningOptions = false;
595 Если (!CheckScriptWarningOptions)
597   Вызывает GConfig->GetBool(TEXT("Kismet"), TEXT("ScriptStackOnWarnings"), ShowScriptStackForScriptWarning, GEngineIni)
599   Если (FParse::Param(FCommandLine::Get(), TEXT("SCRIPTSTACKONWARNINGS")))
601     Записывает в ShowScriptStackForScriptWarning значение true
604   Записывает в CheckScriptWarningOptions значение true
607 Возвращает ShowScriptStackForScriptWarning
```

<a id="sym-1247605"></a>

## FFrame::GetScriptCallstack

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 610 · function

```
FString FFrame::GetScriptCallstack(bool bReturnEmpty,bool bTopOfStackOnly)
```

AST · строки 610–615

```
612 Объявляет — TStringBuilder<4096> ScriptStack;
613 Вызывает GetScriptCallstack(ScriptStack, bReturnEmpty, bTopOfStackOnly)
614 Возвращает FString(ScriptStack)
```

<a id="sym-1247606"></a>

## FFrame::GetScriptCallstack

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 617 · function

```
void FFrame::GetScriptCallstack(FStringBuilderBase & ScriptStack,bool bReturnEmpty,bool bTopOfStackOnly)
```

AST · строки 617–649

```
619 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
620   Объявляет — FBlueprintContextTracker& BlueprintExceptionTracker = FBlueprintContextTracker::Get();
621   Если (BlueprintExceptionTracker.ScriptStack.Num() > 0)
623     Объявляет — const bool bDisplayArrow = (BlueprintExceptionTracker.ScriptStack.Num() > 1) && !bTopOfStackOnly;
624     Объявляет — const int32 TopOfStackIndex = BlueprintExceptionTracker.ScriptStack.Num() - 1;
625     Объявляет — int32 i = TopOfStackIndex;
627     Тело цикла — do
629       Операция — ScriptStack << TEXT("\t")
630       Вызывает BlueprintExceptionTracker.ScriptStack[i]->GetStackDescription(ScriptStack)
631       Если ((i == TopOfStackIndex) && bDisplayArrow)
633         Операция — ScriptStack << TEXT(" <---")
635       Операция — ScriptStack << TEXT("\n")
636       Операция — --i
627     Условие продолжения — ((i >= 0) && !bTopOfStackOnly)
639   Иначе
639     Если (!bReturnEmpty)
641       Операция — ScriptStack << TEXT("\t[Empty] (FFrame::GetScriptCallstack() called from native code)")
643   Ветка препроцессора — #else
644     Если (!bReturnEmpty)
646       Операция — ScriptStack << TEXT("Unable to display Script Callstack. Compile with DO_BLUEPRINT_GUARD=1")
```

<a id="sym-1247607"></a>

## FFrame::GetStackDescription

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 651 · function

```
void FFrame::GetStackDescription(FStringBuilderBase & StringBuilder) const
```

AST · строки 651–655

```
653 Вызывает Node->GetOuter()->GetPathName(nullptr, StringBuilder)
654 Операция — StringBuilder << TEXT(".") << Node->GetName()
```

<a id="sym-1247608"></a>

## FFrame::InitPrintScriptCallstack

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 658 · function

```
void FFrame::InitPrintScriptCallstack()
```

AST · строки 658–661

```
660 Записывает в GPrintScriptCallStackFn значение &PrintScriptCallStackImpl
```

<a id="sym-1247609"></a>

## FFrame::PushThreadLocalTopStackFrame

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 664 · function

```
FFrame * FFrame::PushThreadLocalTopStackFrame(FFrame * NewTopStackFrame)
```

AST · строки 664–669

```
666 Объявляет — FFrame* Result = GTopTrackingStackFrame;
667 Записывает в GTopTrackingStackFrame значение NewTopStackFrame
668 Возвращает Result
```

<a id="sym-1247610"></a>

## FFrame::PopThreadLocalTopStackFrame

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 671 · function

```
void FFrame::PopThreadLocalTopStackFrame(FFrame * NewTopStackFrame)
```

Выполняет присваивание GTopTrackingStackFrame из NewTopStackFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 671–674

```
673 Записывает в GTopTrackingStackFrame значение NewTopStackFrame
```

<a id="sym-1247611"></a>

## FFrame::GetThreadLocalTopStackFrame

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 676 · function

```
FFrame * FFrame::GetThreadLocalTopStackFrame()
```

AST · строки 676–679

```
678 Возвращает GTopTrackingStackFrame
```

<a id="sym-1247612"></a>

## FFrame::KismetExecutionMessage

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 684 · function

```
void FFrame::KismetExecutionMessage(const TCHAR * Message,ELogVerbosity::Type Verbosity,FName WarningId)
```

AST с фрагментами · строки 684–749

```
686 Ветка препроцессора — #if !UE_BUILD_SHIPPING
688   Если (Verbosity <= ELogVerbosity::Warning && FParse::Param(FCommandLine::Get(), TEXT("FATALSCRIPTWARNINGS")))
690     Записывает в Verbosity значение ELogVerbosity::Fatal
692   Иначе
692     Если (Verbosity == ELogVerbosity::Warning && WarningId != FName())
695       Если ( FBlueprintSupport::ShouldTreatWarningAsError(WarningId) )
697         Записывает в Verbosity значение ELogVerbosity::Error
699       Иначе
699         Если (FBlueprintSupport::ShouldSuppressWarning(WarningId))
701           Завершает вызов без значения
706 Объявляет — TStringBuilder<4096> ScriptStack;
709 Вызывает ensureAlways(Verbosity > ELogVerbosity::Warning || FCString::Strlen(Message) > 0)
711 Ветка препроцессора — #if !UE_BUILD_SHIPPING
713   Объявляет — auto PopulateStackString = [](TStringBuilder<4096>& ScriptStack, ELogVerbosity::Type Verbosity) { #if DO_BLUEPRINT_GUARD if (Verbosity <= ELogVerbosity::Error || ShowKismetScriptStackOnWarnings()) { ScriptStack = TEXT("Script call stack:\n"); GetScriptCallstack(ScriptStack); return; } #endif if (const FFrame* CurrentFrame = GetThreadLocalTopStackFrame()) { ScriptStack = TEXT("Script Msg called by: "); ScriptStack << CurrentFrame->Object->GetFullName(); return; } };
731   Если (Verbosity <= ELogVerbosity::Warning)
733     Вызывает PopulateStackString(ScriptStack, Verbosity)
737 Если (Verbosity == ELogVerbosity::Fatal)
739   Вызывает UE_LOGF(LogScriptCore, Fatal, "Script Msg: %ls\n%ls", Message, *ScriptStack)
741 Ветка препроцессора — #if NO_LOGGING
742   Фрагмент с неоднозначным синтаксисом — else
743   Ветка препроцессора — #else
744     Объявляет — else if (!LogScriptCore.IsSuppressed(Verbosity))
747 Вызывает FScriptExceptionHandler::Get().HandleException(Verbosity, Message, *ScriptStack)
```

<a id="sym-1247613"></a>

## FFrame::KismetExecutionMessage::__anonb284b8900102

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 714 · function

```
FFrame::KismetExecutionMessage::__anonb284b8900102(TStringBuilder<4096>& ScriptStack, ELogVerbosity::Type Verbosity)
```

Лямбда AST · строки 714–730

```
713 Захват лямбды — []
715 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
716   Если (Verbosity <= ELogVerbosity::Error || ShowKismetScriptStackOnWarnings())
718     Записывает в ScriptStack значение TEXT("Script call stack:\n")
719     Вызывает GetScriptCallstack(ScriptStack)
720     Завершает вызов без значения
724 Если (const FFrame* CurrentFrame = GetThreadLocalTopStackFrame())
726   Записывает в ScriptStack значение TEXT("Script Msg called by: ")
727   Операция — ScriptStack << CurrentFrame->Object->GetFullName()
728   Завершает вызов без значения
```

<a id="sym-1247614"></a>

## FFrame::Serialize

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 751 · function

```
void FFrame::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST с фрагментами · строки 751–801

```
754 Если (Verbosity == ELogVerbosity::Warning)
756   Ветка препроцессора — #if !UE_BUILD_SHIPPING
757     Объявляет — static bool GTreatScriptWarningsFatal = FParse::Param(FCommandLine::Get(),TEXT("FATALSCRIPTWARNINGS"));
758     Если (GTreatScriptWarningsFatal)
760       Записывает в Verbosity значение ELogVerbosity::Error
764 Если ( Verbosity==ELogVerbosity::Error )
766   Вызывает UE_LOG(LogScriptCore, Fatal, TEXT("%s\r\n\t%s\r\n\t%s:%04" SIZE_T_X_FMT "\r\n\t%s"), V, *Object->GetFullName(), *Node->GetFullName(), Code - Node->Script.GetData(), *GetStackTrace() )
775 Иначе
777   Ветка препроцессора — #if DO_BLUEPRINT_GUARD
778     Если (GShortScriptWarnings)
780       Вызывает UE_LOG(LogScript, Warning, TEXT("%s Object(%s)  %s:%04" SIZE_T_X_FMT), V, *Object->GetName(), *Node->GetName(), Code - Node->Script.GetData() )
788     Иначе
790       Вызывает UE_LOG(LogScript, Warning, TEXT("%s\r\n\t%s\r\n\t%s:%04" SIZE_T_X_FMT "%s"), V, *Object->GetFullName(), *Node->GetFullName(), Code - Node->Script.GetData(), ShowKismetScriptStackOnWarnings() ? *(FString("\r\n") + GetStackTrace()) : TEXT("") )
```

<a id="sym-1247615"></a>

## FFrame::GetStackTrace

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 802 · function

```
FString FFrame::GetStackTrace() const
```

AST · строки 802–807

```
804 Объявляет — TStringBuilder<4096> Result;
805 Вызывает GetStackTrace(Result)
806 Возвращает FString(Result)
```

<a id="sym-1247616"></a>

## FFrame::GetStackTrace

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 809 · function

```
void FFrame::GetStackTrace(FStringBuilderBase & Result) const
```

AST · строки 809–835

```
812 Объявляет — TArray<const FFrame*> FrameStack;
813 Объявляет — const FFrame* CurrFrame = this;
814 Цикл с условием — while (CurrFrame != NULL)
816   Вызывает FrameStack.Add(CurrFrame)
817   Записывает в CurrFrame значение CurrFrame->PreviousFrame
821 Если (FrameStack.Num() > 0)
823   Операция — Result << TEXT("Script call stack:\n")
824   Перебор — for (const FFrame* Frame : ReverseIterate(FrameStack))
826     Операция — Result << TEXT("\t")
827     Вызывает Frame->Node->GetFullName(Result)
828     Операция — Result << TEXT("\n")
831 Иначе
833   Операция — Result << TEXT("Script call stack: [Empty] (FFrame::GetStackTrace() called from native code)")
```

<a id="sym-1247617"></a>

## FScriptInstrumentationSignal::FScriptInstrumentationSignal

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 840 · function

```
FScriptInstrumentationSignal::FScriptInstrumentationSignal(EScriptInstrumentation::Type InEventType,const UObject * InContextObject,const struct FFrame & InStackFrame,const FName EventNameIn)
```

AST · строки 840–848

```
841 Инициализирует — : EventType(InEventType) , ContextObject(InContextObject) , Function(InStackFrame.Node) , EventName(EventNameIn) , StackFramePtr(&InStackFrame) , LatentLinkId(INDEX_NONE)
847 Пустое тело функции.
```

<a id="sym-1247618"></a>

## FScriptInstrumentationSignal::GetClass

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 850 · function

```
const UClass * FScriptInstrumentationSignal::GetClass() const
```

AST · строки 850–853

```
852 Возвращает ContextObject ? ContextObject->GetClass() : nullptr
```

<a id="sym-1247619"></a>

## FScriptInstrumentationSignal::GetFunctionClassScope

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 855 · function

```
const UClass * FScriptInstrumentationSignal::GetFunctionClassScope() const
```

Возвращает результат Function->GetOuterUClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает Function->GetOuterUClass()
```

<a id="sym-1247620"></a>

## FScriptInstrumentationSignal::GetFunctionName

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 860 · function

```
FName FScriptInstrumentationSignal::GetFunctionName() const
```

AST · строки 860–863

```
862 Возвращает EventName.IsNone() ? Function->GetFName() : EventName
```

<a id="sym-1247621"></a>

## FScriptInstrumentationSignal::GetScriptCodeOffset

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 865 · function

```
int32 FScriptInstrumentationSignal::GetScriptCodeOffset() const
```

AST · строки 865–881

```
867 Объявляет — int32 CodeOffset = INDEX_NONE;
868 Если (EventType == EScriptInstrumentation::ResumeEvent)
871   Записывает в CodeOffset значение LatentLinkId
873 Иначе
873   Если (StackFramePtr != nullptr)
878     Записывает в CodeOffset значение static_cast<int32>(StackFramePtr->Code - StackFramePtr->Node->Script.GetData() - 1)
880 Возвращает CodeOffset
```

<a id="sym-1247622"></a>

## GRegisterNative

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 895 · function

```
uint8 GRegisterNative(int32 NativeBytecodeIndex,const FNativeFuncPtr & Func)
```

AST с фрагментами · строки 895–912

```
897 Если ( NativeBytecodeIndex != INDEX_NONE )
899   Если ( NativeBytecodeIndex<0 || NativeBytecodeIndex > GNatives.Num() || GNatives[NativeBytecodeIndex] != &UObject::execUndefined)
901     Вызывает CA_SUPPRESS(6385)
902     Если (!ReloadNotifyFunctionRemap(Func, GNatives[NativeBytecodeIndex]))
904       Записывает в GNativeDuplicate значение NativeBytecodeIndex
907   Записывает в CA_SUPPRESS(6386) GNatives[NativeBytecodeIndex] значение Func
911 Возвращает 0
```

<a id="sym-1247623"></a>

## GRegisterCast

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 916 · function

```
uint8 GRegisterCast(ECastToken CastCode,const FNativeFuncPtr & Func)
```

AST · строки 916–923

```
918 Если (CastCode != CST_Max)
920   Записывает в GCasts[CastCode] значение Func
922 Возвращает 0
```

<a id="sym-1247624"></a>

## UObject::SkipFunction

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 925 · function

```
void UObject::SkipFunction(FFrame & Stack,RESULT_DECL,UFunction * Function)
```

AST · строки 925–963

```
928 Вызывает UE_VSTACK_MAKE_FRAME(SkipFunctionBookmark, Stack.CachedThreadVirtualStackAllocator)
930 Объявляет — uint8* Frame = (uint8*)UE_VSTACK_ALLOC_ALIGNED(Stack.CachedThreadVirtualStackAllocator, Function->PropertiesSize, Function->GetMinAlignment());
931 Вызывает FMemory::Memzero(Frame, Function->PropertiesSize)
932 Цикл — for (FProperty* Property = (FProperty*)(Function->ChildProperties); *Stack.Code != EX_EndFunctionParms; Property = (FProperty*)Property->Next)
934   Записывает в Stack.MostRecentPropertyAddress значение nullptr
935   Записывает в Stack.MostRecentPropertyContainer значение nullptr
939   Вызывает Stack.Step(Stack.Object, (Property->PropertyFlags & CPF_OutParm) ? NULL : Property->ContainerPtrToValuePtr<uint8>(Frame))
943 Операция — Stack.Code++
947 Цикл — for (FProperty* Destruct = Function->DestructorLink; Destruct; Destruct = Destruct->DestructorLinkNext)
949   Если (!Destruct->HasAnyPropertyFlags(CPF_OutParm))
951     Вызывает Destruct->DestroyValue_InContainer(Frame)
955 Объявляет — FProperty* ReturnProp = Function->GetReturnProperty();
956 Если (ReturnProp != NULL)
959   Вызывает ReturnProp->DestroyValue(RESULT_PARAM)
961   Вызывает FMemory::Memzero(RESULT_PARAM, ReturnProp->ArrayDim * ReturnProp->GetElementSize())
```

<a id="sym-1247625"></a>

## ProcessScriptFunction

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 975 · function

```
void ProcessScriptFunction(UObject * Context,UFunction * Function,FFrame & Stack,RESULT_DECL,Exec ExecFtor)
```

AST с фрагментами · строки 975–1106

```
977 Вызывает check(!Function->HasAnyFunctionFlags(FUNC_Native))
981 Объявляет — FFrame NewStack(Context, Function, nullptr, &Stack, Function->ChildProperties);
982 Вызывает UE_VSTACK_MAKE_FRAME(ProcessScriptFunctionBookmark, NewStack.CachedThreadVirtualStackAllocator)
984 Объявляет — uint8* FrameMemory = Function->GetOuterUClassUnchecked()->GetPersistentUberGraphFrame(Context, Function);
986 Объявляет — bool bUsePersistentFrame = (nullptr != FrameMemory);
987 Если (!bUsePersistentFrame)
989   Записывает в FrameMemory значение (uint8*)UE_VSTACK_ALLOC_ALIGNED(NewStack.CachedThreadVirtualStackAllocator, Function->PropertiesSize, Function->GetMinAlignment())
990   Если (Function->PropertiesSize)
992     Вызывает FMemory::Memzero(FrameMemory, Function->PropertiesSize)
1001 Если ( Function->ReturnValueOffset != MAX_uint16 )
1003   Объявляет — FProperty* ReturnProperty = Function->GetReturnProperty();
1004   Если (ensure(ReturnProperty))
1006     Объявляет — FOutParmRec* RetVal = (FOutParmRec*)UE_VSTACK_ALLOC(NewStack.CachedThreadVirtualStackAllocator, sizeof(FOutParmRec));
1009     Вызывает check(RESULT_PARAM != NULL)
1010     Записывает в RetVal->PropAddr значение (uint8*)RESULT_PARAM
1011     Записывает в RetVal->Property значение ReturnProperty
1012     Записывает в NewStack.OutParms значение RetVal
1016 Записывает в NewStack.Locals значение FrameMemory
1017 Объявляет — FOutParmRec** LastOut = &NewStack.OutParms;
1019 Цикл — for (FProperty* Property = (FProperty*)(Function->ChildProperties); *Stack.Code != EX_EndFunctionParms; Property = (FProperty*)Property->Next)
1021   Вызывает checkfSlow(Property, TEXT("NULL Property in Function %s"), *Function->GetPathName())
1023   Записывает в Stack.MostRecentPropertyAddress значение nullptr
1024   Записывает в Stack.MostRecentPropertyContainer значение nullptr
1027   Объявляет — const bool bIsReturnParam = ((Property->PropertyFlags & CPF_ReturnParm) != 0);
1028   Если ( bIsReturnParam )
1030     Переходит к следующей итерации — continue;
1033   Если (Property->PropertyFlags & CPF_OutParm)
1036     Вызывает Stack.Step(Stack.Object, NULL)
1038     Вызывает CA_SUPPRESS(6263)
1039     Объявляет — FOutParmRec* Out = (FOutParmRec*)UE_VSTACK_ALLOC(NewStack.CachedThreadVirtualStackAllocator, sizeof(FOutParmRec));
1044     Вызывает ensureMsgf(Stack.MostRecentPropertyAddress, TEXT("MostRecentPropertyAddress was null. Blueprint callstack:\n%s"), *Stack.GetScriptCallstack())
1045     Записывает в Out->PropAddr значение (Stack.MostRecentPropertyAddress != NULL) ? Stack.MostRecentPropertyAddress : Property->ContainerPtrToValuePtr<uint8>(NewStack.Locals)
1046     Записывает в Out->Property значение Property
1049     Если (*LastOut)
1051       Записывает в (*LastOut)->NextOutParm значение Out
1052       Записывает в LastOut значение &(*LastOut)->NextOutParm
1054     Иначе
1056       Записывает в *LastOut значение Out
1059   Иначе
1062     Объявляет — uint8* Param = Property->ContainerPtrToValuePtr<uint8>(NewStack.Locals);
1063     Вызывает checkSlow(Param)
1065     Вызывает Property->InitializeValue_InContainer(NewStack.Locals)
1067     Вызывает Stack.Step(Stack.Object, Param)
1070 Операция — Stack.Code++
1072 Если (*LastOut)
1074   Записывает в (*LastOut)->NextOutParm значение NULL
1077 Если (!bUsePersistentFrame)
1080   Цикл — for (FProperty* LocalProp = Function->FirstPropertyToInit; LocalProp != nullptr; LocalProp = (FProperty*)(LocalProp->PostConstructLinkNext))
1082     Вызывает LocalProp->InitializeValue_InContainer(NewStack.Locals)
1086 Если ( Function->Script.Num() > 0)
1089   Вызывает ExecFtor( Context, NewStack, RESULT_PARAM )
1092 Если (!bUsePersistentFrame)
1095   Цикл — for (FProperty* Destruct = Function->DestructorLink; Destruct; Destruct = Destruct->DestructorLinkNext)
1097     Если (!Destruct->HasAnyPropertyFlags(CPF_OutParm))
1099       Вызывает Destruct->DestroyValue_InContainer(NewStack.Locals)
1105 Обновляет Stack.bAbortingExecution операцией |= с NewStack.bAbortingExecution
```

<a id="sym-1247626"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1108 · function

```
DEFINE_FUNCTION(UObject::execCallMathFunction)
```

AST · строки 1108–1130

```
1110 Объявляет — UFunction* Function = (UFunction*)Stack.ReadObject();
1111 Вызывает checkSlow(Function)
1112 Вызывает checkSlow(Function->FunctionFlags & FUNC_Native)
1114 Вызывает checkSlow(!Function->HasAnyFunctionFlags(FUNC_NetFuncFlags|FUNC_BlueprintAuthorityOnly|FUNC_BlueprintCosmetic|FUNC_NetRequest|FUNC_NetResponse))
1115 Объявляет — UObject* NewContext = Function->GetOuterUClassUnchecked()->GetDefaultObject(false);
1116 Вызывает checkSlow(NewContext)
1118 Ветка препроцессора — #if PER_FUNCTION_SCRIPT_STATS
1119   Объявляет — const bool bShouldTrackFunction = Stack.DepthCounter <= GMaxFunctionStatDepth;
1120   Объявляет — FScopeCycleCounterUObject FunctionScope(bShouldTrackFunction ? Function : nullptr);
1126 Объявляет — FNativeFuncPtr Func = Function->GetNativeFunc();
1127 Вызывает checkSlow(Func)
1128 Вызывает (*Func)(NewContext, Stack, RESULT_PARAM)
```

<a id="sym-1247627"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1131 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_CallMath,execCallMathFunction)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247628"></a>

## UObject::CallFunction

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1133 · function

```
void UObject::CallFunction(FFrame & Stack,RESULT_DECL,UFunction * Function)
```

AST · строки 1133–1210

```
1135 Ветка препроцессора — #if PER_FUNCTION_SCRIPT_STATS
1136   Объявляет — const bool bShouldTrackFunction = (Stack.DepthCounter <= GMaxFunctionStatDepth);
1137   Вызывает SCOPE_CYCLE_UOBJECT(FunctionScope, bShouldTrackFunction ? Function : nullptr)
1140 Вызывает SCOPE_CYCLE_UOBJECT(ContextScope, GVerboseScriptStats ? this : nullptr)
1141 Вызывает LLM_SCOPE(ELLMTag::UObject)
1142 Вызывает LLM_SCOPE_BYNAME(TEXT("UObject/UObjectInternals"))
1143 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
1144 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetClass(), ELLMTagSet::AssetClasses)
1145 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(this, GetClass())
1147 Вызывает checkSlow(Function)
1149 Если (Function->FunctionFlags & FUNC_Native)
1151   Объявляет — const bool bNetFunction = Function->HasAnyFunctionFlags(FUNC_NetFuncFlags|FUNC_BlueprintAuthorityOnly|FUNC_BlueprintCosmetic|FUNC_NetRequest|FUNC_NetResponse);
1152   Объявляет — const int32 FunctionCallspace = bNetFunction ? GetFunctionCallspace( Function, &Stack ) : FunctionCallspace::Local;
1154   Объявляет — uint8* SavedCode = NULL;
1155   Если (FunctionCallspace & FunctionCallspace::Remote)
1158     Объявляет — uint8* Buffer = (uint8*)UE_VSTACK_ALLOC_ALIGNED(Stack.CachedThreadVirtualStackAllocator, Function->ParmsSize, Function->GetMinAlignment());
1160     Записывает в SavedCode значение Stack.Code
1162     Вызывает FMemory::Memzero( Buffer, Function->ParmsSize )
1165     Цикл — for (TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags & (CPF_Parm|CPF_ReturnParm))==CPF_Parm; ++It)
1167       Объявляет — uint8* CurrentPropAddr = It->ContainerPtrToValuePtr<uint8>(Buffer);
1168       Если (CastField<FBoolProperty>(*It) && It->ArrayDim == 1)
1170         Объявляет — uint8 TempValue = 0;
1171         Вызывает Stack.Step(Stack.Object, &TempValue)
1172         Объявляет — const bool NewBoolValue = (TempValue != 0);
1174         Если (NewBoolValue)
1176           Вызывает ((FBoolProperty*)*It)->SetPropertyValue(CurrentPropAddr, true)
1179       Иначе
1181         Вызывает Stack.Step(Stack.Object, CurrentPropAddr)
1184     Вызывает checkSlow(*Stack.Code==EX_EndFunctionParms)
1186     Вызывает CallRemoteFunction(Function, Buffer, Stack.OutParms, &Stack)
1189   Если (FunctionCallspace & FunctionCallspace::Local)
1191     Если (SavedCode)
1193       Записывает в Stack.Code значение SavedCode
1197     Объявляет — FScopeCycleCounterUObject NativeContextScope(GVerboseScriptStats ? Stack.Object : nullptr);
1198     Вызывает Function->Invoke(this, Stack, RESULT_PARAM)
1200   Иначе
1203     Вызывает SkipFunction(Stack, RESULT_PARAM, Function)
1206 Иначе
1208   Вызывает ProcessScriptFunction(this, Function, Stack, RESULT_PARAM, ProcessInternal)
```

<a id="sym-1247629"></a>

## ClearReturnValue

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1213 · function

```
void ClearReturnValue(FProperty * ReturnProp,RESULT_DECL)
```

AST · строки 1213–1224

```
1215 Если (ReturnProp != NULL)
1217   Объявляет — uint8* Data = (uint8*)RESULT_PARAM;
1218   Цикл — for (int32 ArrayIdx = 0; ArrayIdx < ReturnProp->ArrayDim; ArrayIdx++, Data += ReturnProp->GetElementSize())
1221     Вызывает ReturnProp->ClearValue(Data)
```

<a id="sym-1247630"></a>

## ProcessLocalScriptFunction

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1226 · function

```
void ProcessLocalScriptFunction(UObject * Context,FFrame & Stack,RESULT_DECL)
```

AST с фрагментами · строки 1226–1325

```
1228 Объявляет — UFunction* Function = (UFunction*)Stack.Node;
1230 Вызывает MS_ALIGN(16)
1230 Объявляет — uint8 Buffer[MAX_SIMPLE_RETURN_VALUE_SIZE]
1230 Вызывает GCC_ALIGN(16)
1232 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
1233   Объявляет — FBlueprintContextTracker& BpET = FBlueprintContextTracker::Get();
1234   Если (BpET.bRanaway)
1237     Объявляет — FProperty* ReturnProp = (Function)->GetReturnProperty();
1238     Вызывает ClearReturnValue(ReturnProp, RESULT_PARAM)
1239     Завершает вызов без значения
1241   Иначе
1241     Если (++BpET.Recurse == GScriptRecurseLimit)
1244       Объявляет — FProperty* ReturnProp = (Function)->GetReturnProperty();
1245       Вызывает ClearReturnValue(ReturnProp, RESULT_PARAM)
1248       Объявляет — FBlueprintExceptionInfo InfiniteRecursionExceptionInfo( EBlueprintExceptionType::InfiniteLoop, FText::Format( LOCTEXT("InfiniteLoop", "Infinite script recursion ({0} calls) detected - see log for stack trace"), FText::AsNumber(GScriptRecurseLimit) ) );
1255       Вызывает FBlueprintCoreDelegates::ThrowScriptException(Context, Stack, InfiniteRecursionExceptionInfo)
1259       Записывает в BpET.bRanaway значение true
1261       Завершает вызов без значения
1265 Цикл с условием — while (*Stack.Code != EX_Return && !Stack.bAbortingExecution)
1267   Ветка препроцессора — #if DO_BLUEPRINT_GUARD
1268     Если (BpET.Runaway > GMaximumScriptLoopIterations)
1271       Объявляет — FProperty* ReturnProp = (Function)->GetReturnProperty();
1272       Вызывает ClearReturnValue(ReturnProp, RESULT_PARAM)
1275       Объявляет — FText ExceptionMessage;
1276       Если (BpET.bScriptTimedOut)
1278         Записывает в ExceptionMessage значение LOCTEXT("TimedOut", "Computation timed out - see log for stack trace")
1280       Иначе
1282         Записывает в ExceptionMessage значение FText::Format( LOCTEXT("RunawayLoop", "Runaway loop detected (over {0} iterations) - see log for stack trace"), FText::AsNumber(GMaximumScriptLoopIterations) )
1290       Записывает в BpET.Runaway значение 0
1292       Объявляет — FBlueprintExceptionInfo RunawayLoopExceptionInfo(EBlueprintExceptionType::InfiniteLoop, ExceptionMessage);
1293       Вызывает FBlueprintCoreDelegates::ThrowScriptException(Context, Stack, RunawayLoopExceptionInfo)
1294       Завершает вызов без значения
1298   Вызывает Stack.Step(Stack.Object, Buffer)
1301 Если (!Stack.bAbortingExecution)
1304   Операция — Stack.Code++
1306   Если (*Stack.Code != EX_Nothing)
1308     Вызывает Stack.Step(Stack.Object, RESULT_PARAM)
1310   Иначе
1312     Операция — Stack.Code++
1315 Иначе
1318   Объявляет — FProperty* ReturnProp = (Function)->GetReturnProperty();
1319   Вызывает ClearReturnValue(ReturnProp, RESULT_PARAM)
1322 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
1323   Операция — --BpET.Recurse
```

<a id="sym-1247631"></a>

## ProcessLocalFunction

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1327 · function

```
void ProcessLocalFunction(UObject * Context,UFunction * Fn,FFrame & Stack,RESULT_DECL)
```

AST с фрагментами · строки 1327–1362

```
1329 Вызывает checkSlow(Fn)
1331 Объявляет — auto ContinueProcessLocalFuntionInner = [&]() { if(Fn->HasAnyFunctionFlags(FUNC_Native)) { FScopeCycleCounterUObject NativeContextScope(GVerboseScriptStats ? Context : nullptr); Fn->Invoke(Context, Stack, RESULT_PARAM); } else { #if PER_FUNCTION_SCRIPT_STATS const bool bShouldTrackFunction = (Stack.DepthCounter <= GMaxFunctionStatDepth); SCOPE_CYCLE_UOBJECT(FunctionScope, bShouldTrackFunction ? Fn : nullptr); #endif // PER_FUNCTION_SCRIPT_STATS ProcessScriptFunction(Context, Fn, Stack, RESULT_PARAM, ProcessLocalScriptFunction); } };
1347 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
1348   Если (Context && FLowLevelMemTracker::IsEnabled())
1350     Вызывает LLM_SCOPE(ELLMTag::UObject)
1351     Вызывает LLM_SCOPE_BYNAME(TEXT("UObject/UObjectInternals"))
1352     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Context->GetPackage(), ELLMTagSet::Assets)
1353     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Context->GetClass(), ELLMTagSet::AssetClasses)
1354     Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Context, Context->GetClass())
1355     Возвращает ContinueProcessLocalFuntionInner()
1357   Фрагмент с неоднозначным синтаксисом — else
1360 Возвращает ContinueProcessLocalFuntionInner()
```

<a id="sym-1247632"></a>

## ProcessLocalFunction::__anonb284b8900202

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1331 · function

```
ProcessLocalFunction::__anonb284b8900202()
```

Лямбда AST · строки 1331–1345

```
1331 Захват лямбды — [&]
1332 Если (Fn->HasAnyFunctionFlags(FUNC_Native))
1334   Объявляет — FScopeCycleCounterUObject NativeContextScope(GVerboseScriptStats ? Context : nullptr);
1335   Вызывает Fn->Invoke(Context, Stack, RESULT_PARAM)
1337 Иначе
1339   Ветка препроцессора — #if PER_FUNCTION_SCRIPT_STATS
1340     Объявляет — const bool bShouldTrackFunction = (Stack.DepthCounter <= GMaxFunctionStatDepth);
1341     Вызывает SCOPE_CYCLE_UOBJECT(FunctionScope, bShouldTrackFunction ? Fn : nullptr)
1343   Вызывает ProcessScriptFunction(Context, Fn, Stack, RESULT_PARAM, ProcessLocalScriptFunction)
```

<a id="sym-1247633"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1364 · function

```
DEFINE_FUNCTION(UObject::ProcessInternal)
```

AST · строки 1364–1394

```
1366 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
1368   Если (P_THIS->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
1370     Если (!GIsReinstancing)
1372       Вызывает ensureMsgf(!P_THIS->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists), TEXT("Object '%s' is being used for execution, but its class is out of date and has been replaced with a recompiled class!"), *P_THIS->GetFullName())
1374     Завершает вызов без значения
1378 Объявляет — UFunction* Function = (UFunction*)Stack.Node;
1379 Объявляет — int32 FunctionCallspace = P_THIS->GetFunctionCallspace(Function, NULL);
1380 Если (FunctionCallspace & FunctionCallspace::Remote)
1382   Вызывает P_THIS->CallRemoteFunction(Function, Stack.Locals, Stack.OutParms, NULL)
1385 Если (FunctionCallspace & FunctionCallspace::Local)
1387   Вызывает ProcessLocalScriptFunction(Context, Stack, RESULT_PARAM)
1389 Иначе
1391   Объявляет — FProperty* ReturnProp = (Function)->GetReturnProperty();
1392   Вызывает ClearReturnValue(ReturnProp, RESULT_PARAM)
```

<a id="sym-1247634"></a>

## UObject::CallFunctionByNameWithArguments

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1396 · function

```
bool UObject::CallFunctionByNameWithArguments(const TCHAR * Str,FOutputDevice & Ar,UObject * Executor,bool bForceCallWithNonExec)
```

AST · строки 1396–1528

```
1399 Объявляет — FString MsgStr;
1400 Если (!FParse::Token(Str,MsgStr,true))
1402   Вызывает UE_LOGF(LogScriptCore, Verbose, "CallFunctionByNameWithArguments: Not Parsed '%ls'", Str)
1403   Возвращает false
1405 Объявляет — const FName Message = FName(*MsgStr,FNAME_Find);
1406 Если (Message == NAME_None)
1408   Вызывает UE_LOGF(LogScriptCore, Verbose, "CallFunctionByNameWithArguments: Name not found '%ls'", Str)
1409   Возвращает false
1411 Объявляет — UFunction* Function = FindFunction(Message);
1412 Если (nullptr == Function)
1414   Вызывает UE_LOGF(LogScriptCore, Verbose, "CallFunctionByNameWithArguments: Function not found '%ls'", Str)
1415   Возвращает false
1417 Если (0 == (Function->FunctionFlags & FUNC_Exec) && !bForceCallWithNonExec)
1419   Вызывает UE_LOGF(LogScriptCore, Verbose, "CallFunctionByNameWithArguments: Function not executable '%ls'", Str)
1420   Возвращает false
1423 Объявляет — FProperty* LastParameter = nullptr;
1426 Цикл — for ( TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags&(CPF_Parm|CPF_ReturnParm)) == CPF_Parm; ++It )
1428   Записывает в LastParameter значение *It
1432 Объявляет — uint8* Parms = (uint8*)FMemory_Alloca_Aligned(Function->ParmsSize, Function->GetMinAlignment());
1433 Вызывает FMemory::Memzero( Parms, Function->ParmsSize )
1435 Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
1437   Объявляет — FProperty* LocalProp = *It;
1438   Вызывает checkSlow(LocalProp)
1439   Если (!LocalProp->HasAnyPropertyFlags(CPF_ZeroConstructor))
1441     Вызывает LocalProp->InitializeValue_InContainer(Parms)
1445 Объявляет — const uint32 ExportFlags = PPF_None;
1446 Объявляет — bool bFailed = 0;
1447 Объявляет — int32 NumParamsEvaluated = 0;
1448 Цикл — for( TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags & (CPF_Parm|CPF_ReturnParm))==CPF_Parm; ++It, NumParamsEvaluated++ )
1450   Объявляет — FProperty* PropertyParam = *It;
1451   Вызывает checkSlow(PropertyParam)
1452   Если (NumParamsEvaluated == 0 && Executor)
1454     Объявляет — FObjectPropertyBase* Op = CastField<FObjectPropertyBase>(*It);
1455     Если ( Op && Executor->IsA(Op->PropertyClass) )
1458       Вызывает Op->SetObjectPropertyValue(Op->ContainerPtrToValuePtr<uint8>(Parms), Executor)
1459       Переходит к следующей итерации — continue;
1464   Объявляет — const TCHAR* RemainingStr = Str;
1467   Объявляет — FString ArgStr;
1468   Вызывает FParse::Token(Str, ArgStr, true)
1471   Объявляет — bool bFoundDefault = false;
1472   Объявляет — bool bFailedImport = true;
1473   Ветка препроцессора — #if WITH_EDITOR
1474     Если (!FCString::Strcmp(*ArgStr, TEXT("")))
1476       Объявляет — const FName DefaultPropertyKey(*(FString("CPP_Default_") + PropertyParam->GetName()));
1477       Объявляет — const FString& PropertyDefaultValue = Function->GetMetaData(DefaultPropertyKey);
1478       Если (!PropertyDefaultValue.IsEmpty())
1480         Записывает в bFoundDefault значение true
1482         Объявляет — const TCHAR* Result = It->ImportText_InContainer(*PropertyDefaultValue, Parms, nullptr, ExportFlags);
1483         Записывает в bFailedImport значение (Result == nullptr)
1488   Если (!bFoundDefault)
1493     Если (PropertyParam == LastParameter && PropertyParam->IsA<FStrProperty>() && FCString::Strcmp(Str, TEXT("")) != 0)
1495       Записывает в ArgStr значение FString(RemainingStr).TrimStart()
1498     Объявляет — const TCHAR* Result = It->ImportText_InContainer(*ArgStr, Parms, nullptr, ExportFlags);
1499     Записывает в bFailedImport значение (Result == nullptr)
1502   Если ( bFailedImport )
1504     Объявляет — FFormatNamedArguments Arguments;
1505     Вызывает Arguments.Add(TEXT("Message"), FText::FromName( Message ))
1506     Вызывает Arguments.Add(TEXT("PropertyName"), FText::FromName(It->GetFName()))
1507     Вызывает Arguments.Add(TEXT("FunctionName"), FText::FromName(Function->GetFName()))
1508     Вызывает Ar.Logf( TEXT("%s"), *FText::Format( NSLOCTEXT( "Core", "BadProperty", "'{Message}': Bad or missing property '{PropertyName}' when trying to call {FunctionName}" ), Arguments ).ToString() )
1509     Записывает в bFailed значение true
1511     Выходит из ближайшего цикла или switch — break;
1515 Если ( !bFailed )
1517   Вызывает ProcessEvent( Function, Parms )
1521 Цикл — for( TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It )
1523   Вызывает It->DestroyValue_InContainer(Parms)
1527 Возвращает true
```

<a id="sym-1247635"></a>

## UObject::FindFunction

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1530 · function

```
UFunction * UObject::FindFunction(FName InName) const
```

AST · строки 1530–1533

```
1532 Возвращает GetClass()->FindFunctionByName(InName)
```

<a id="sym-1247636"></a>

## UObject::FindFunctionChecked

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1535 · function

```
UFunction * UObject::FindFunctionChecked(FName InName) const
```

AST · строки 1535–1543

```
1537 Объявляет — UFunction* Result = FindFunction(InName);
1538 Если (Result == NULL)
1540   Вызывает UE_LOGF(LogScriptCore, Fatal, "Failed to find function %ls in %ls", *InName.ToString(), *GetFullName())
1542 Возвращает Result
```

<a id="sym-1247637"></a>

## FBlueprintEventTimer::FPausableScopeTimer::Start

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1546 · function

```
void FBlueprintEventTimer::FPausableScopeTimer::Start()
```

Границы Ctags · строки 1546–1561

```
1548 Объявляет — FPausableScopeTimer*& ActiveTimer = FThreadedTimerManager::Get().ActiveTimer;
1550 Объявляет — double CurrentTime = FPlatformTime::Seconds();
1551 Если (ActiveTimer)
1553   Вызывает ActiveTimer->Pause(CurrentTime)
1556 Записывает в PreviouslyActiveTimer значение ActiveTimer
1557 Записывает в StartTime значение CurrentTime
1558 Записывает в TotalTime значение 0.0
1560 Записывает в ActiveTimer значение this
```

<a id="sym-1247638"></a>

## FBlueprintEventTimer::FPausableScopeTimer::Stop

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1563 · function

```
double FBlueprintEventTimer::FPausableScopeTimer::Stop()
```

Границы Ctags · строки 1563–1571

```
1565 Если (PreviouslyActiveTimer)
1567   Вызывает PreviouslyActiveTimer->Resume()
1569 Записывает в FThreadedTimerManager::Get().ActiveTimer значение PreviouslyActiveTimer
1570 Возвращает TotalTime + (FPlatformTime::Seconds() - StartTime)
```

<a id="sym-1247639"></a>

## FBlueprintEventTimer::FScopedVMTimer::FScopedVMTimer

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1573 · function

```
FBlueprintEventTimer::FScopedVMTimer::FScopedVMTimer()
```

Границы Ctags · строки 1573–1585

```
1577 Если (IsInGameThread())
1579   Объявляет — FScopedVMTimer*& ActiveVMTimer = FThreadedTimerManager::Get().ActiveVMScope;
1580   Записывает в VMParent значение ActiveVMTimer
1582   Записывает в ActiveVMTimer значение this
1583   Вызывает Timer.Start()
```

<a id="sym-1247640"></a>

## FBlueprintEventTimer::FScopedVMTimer::~FScopedVMTimer

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1587 · function

```
FBlueprintEventTimer::FScopedVMTimer::~FScopedVMTimer()
```

Границы Ctags · строки 1587–1594

```
1589 Если (IsInGameThread())
1591   Вызывает INC_FLOAT_STAT_BY(STAT_ScriptVmTime_Total, Timer.Stop() * 1000.0)
1592   Записывает в FThreadedTimerManager::Get().ActiveVMScope значение VMParent
```

<a id="sym-1247641"></a>

## FBlueprintEventTimer::FScopedNativeTimer::FScopedNativeTimer

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1596 · function

```
FBlueprintEventTimer::FScopedNativeTimer::FScopedNativeTimer()
```

Границы Ctags · строки 1596–1603

```
1599 Если (IsInGameThread())
1601   Вызывает Timer.Start()
```

<a id="sym-1247642"></a>

## FBlueprintEventTimer::FScopedNativeTimer::~FScopedNativeTimer

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1605 · function

```
FBlueprintEventTimer::FScopedNativeTimer::~FScopedNativeTimer()
```

Границы Ctags · строки 1605–1617

```
1607 Если (IsInGameThread())
1609   Если (FThreadedTimerManager::Get().ActiveVMScope)
1611     Если (IsInGameThread())
1613       Вызывает INC_FLOAT_STAT_BY(STAT_ScriptNativeTime_Total, Timer.Stop()* 1000.0)
```

<a id="sym-1247643"></a>

## NBest

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1625 · function

```
void NBest(TArray<T> & OutBest,const T & NewEntry,TFunctionRef<bool (const T &,const T &)> IsBetter)
```

AST · строки 1625–1645

```
1627 Если (IsBetter(NewEntry, OutBest.Last()))
1630   Объявляет — int32 InsertIdx = INDEX_NONE;
1632   Цикл — for(int32 I = 0; I < OutBest.Num(); ++I)
1634     Если (IsBetter( NewEntry, OutBest[I] ))
1636       Записывает в InsertIdx значение I
1637       Выходит из ближайшего цикла или switch — break;
1642   Вызывает OutBest.Insert(NewEntry, InsertIdx)
1643   Вызывает OutBest.Pop()
```

<a id="sym-1247644"></a>

## OutputLongestFunctions

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1647 · function

```
void OutputLongestFunctions(FOutputDevice & Ar,int32 Num)
```

AST · строки 1647–1686

```
1650 Объявляет — TArray<UFunction*> LongestFunctions;
1651 Вызывает LongestFunctions.AddDefaulted(Num)
1653 Цикл — for( TObjectIterator<UClass> It; It; ++It)
1655   Объявляет — UClass* BPGC = *It;
1656   Цикл — for(TFieldIterator<UFunction> FuncIt(BPGC, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
1658     Объявляет — UFunction* Fn = *FuncIt;
1659     Объявляет — int32 LenScript = Fn->Script.Num();
1661     Вызывает NBest<UFunction*>(LongestFunctions, Fn, [LenScript](UFunction* A, UFunction* B) { return B == nullptr || LenScript > B->Script.Num(); } )
1670 Если (LongestFunctions.Num() == 0)
1672   Вызывает Ar.Log(TEXT("No script functions found when looking for longest functions."))
1674 Иначе
1676   Перебор — for(UFunction* Fn : LongestFunctions)
1678     Если (!Fn)
1680       Выходит из ближайшего цикла или switch — break;
1683     Вызывает Ar.Logf(TEXT("%s %s %d"), *Fn->GetName(), *Fn->GetOuter()->GetName(), Fn->Script.Num())
```

<a id="sym-1247645"></a>

## OutputLongestFunctions::__anonb284b8900302

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1663 · function

```
OutputLongestFunctions::__anonb284b8900302(UFunction* A, UFunction* B)
```

Лямбда AST · строки 1663–1665

```
1662 Захват лямбды — [LenScript]
1664 Возвращает B == nullptr || LenScript > B->Script.Num()
```

<a id="sym-1247646"></a>

## OutputMostFrequentlyCalledFunctions

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1688 · function

```
void OutputMostFrequentlyCalledFunctions(FOutputDevice & OutputAr,int32 Num)
```

AST · строки 1688–1851

```
1692 Операция — struct FCallFrequencyCounter { FCallFrequencyCounter(TArray<uint8>& InScript) : Script(InScript) { } TArray<uint8>& Script; TMap<UFunction*, int32>* FunctionCallCounts = nullptr; // Could try and get more context on vcalls, but for // this macro auditing tool name should be enough: TMap<FName, int32>* VirtualFunctionCallCounts = nullptr; void* GetLinker() { return nullptr; } EExprToken SerializeExpr(int32& iCode, FArchive& Ar) { #define SERIALIZEEXPR_INC #define SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS if(iCode < Script.Num()) { switch((EExprToken)Script[iCode]) { case EX_CallMath: case EX_LocalFinalFunction: case EX_FinalFunction: { // peak UFunction*: if(FunctionCallCounts) { UFunction* Fn = nullptr; FMemory::Memcpy( &Fn, &Script[iCode+1], sizeof(UFunction*) ); if(ensure(Fn)) { check(Fn->IsValidLowLevel()); FunctionCallCounts->FindOrAdd(Fn)++; } } } break; case EX_VirtualFunction: case EX_LocalVirtualFunction: { // peak function name: if(VirtualFunctionCallCounts) { FScriptName ScriptName; FMemory::Memcpy( &ScriptName, &Script[iCode+1], sizeof(FScriptName) ); VirtualFunctionCallCounts->FindOrAdd(ScriptNameToName(ScriptName))++; } } break; } } #include "UObject/ScriptSerialization.inl" return Expr; #undef SERIALIZEEXPR_INC #undef SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS } void CountCalls(TMap<UFunction*, int32>* InFunctionCallCounts, TMap<FName, int32>* InVirtualFunctionCallCounts) { FunctionCallCounts = InFunctionCallCounts; VirtualFunctionCallCounts = InVirtualFunctionCallCounts; int32 iCode = 0; const int32 ScriptSizeBytes = Script.Num(); FNullArchive DummyArchive; while (iCode < ScriptSizeBytes) { SerializeExpr(iCode, DummyArchive); } } }
1771 Объявляет — TMap<UFunction*, int32> FunctionCallCounts;
1772 Объявляет — TMap<FName, int32> VirtualFunctionCallCounts;
1774 Цикл — for( TObjectIterator<UClass> It; It; ++It)
1776   Объявляет — UClass* BPGC = *It;
1777   Цикл — for(TFieldIterator<UFunction> FuncIt(BPGC, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
1779     Объявляет — UFunction* Fn = *FuncIt;
1782     Объявляет — FCallFrequencyCounter Counter(Fn->Script);
1783     Вызывает Counter.CountCalls(&FunctionCallCounts, &VirtualFunctionCallCounts)
1789 Объявляет — TArray< TPair<UFunction*, int32> > FunctionCallsSorted;
1790 Вызывает FunctionCallsSorted.AddDefaulted(Num)
1791 Перебор — for(const TPair<UFunction*, int32>& Calls : FunctionCallCounts )
1793   Вызывает NBest<TPair<UFunction*, int32>>(FunctionCallsSorted, Calls, [](const TPair<UFunction*, int32>& A, const TPair<UFunction*, int32>& B) -> bool { return B.Key == nullptr || A.Value > B.Value; } )
1801 Если (FunctionCallsSorted.Num())
1803   Вызывает OutputAr.Logf(TEXT("Top %d function call targets"), FunctionCallsSorted.Num())
1804   Перебор — for(TPair<UFunction*, int32>& Calls : FunctionCallsSorted )
1806     Если (Calls.Key == nullptr)
1808       Выходит из ближайшего цикла или switch — break;
1811     Вызывает OutputAr.Logf(TEXT("%s %s %d"), *Calls.Key->GetName(), *Calls.Key->GetOuter()->GetName(), Calls.Value)
1814 Иначе
1816   Вызывает OutputAr.Log(TEXT("No function call instructions found in memory"))
1821 Объявляет — TArray< TPair<FName, int32>> VirtualFunctionCallsSorted;
1822 Вызывает VirtualFunctionCallsSorted.AddDefaulted(Num)
1823 Перебор — for(const TPair<FName, int32>& Calls : VirtualFunctionCallCounts )
1825   Вызывает NBest<TPair<FName, int32>>(VirtualFunctionCallsSorted, Calls, [](const TPair<FName, int32>& A, const TPair<FName, int32>& B) -> bool { return B.Key == FName() || A.Value > B.Value; } )
1833 Если (VirtualFunctionCallsSorted.Num())
1835   Вызывает OutputAr.Logf(TEXT("Top %d virtual function call targets"), VirtualFunctionCallsSorted.Num())
1836   Перебор — for(TPair<FName, int32>& Calls : VirtualFunctionCallsSorted )
1838     Если (Calls.Key == FName())
1840       Выходит из ближайшего цикла или switch — break;
1843     Вызывает OutputAr.Logf(TEXT("%s %d"), *(Calls.Key.ToString()), Calls.Value)
1846 Иначе
1848   Вызывает OutputAr.Log(TEXT("No virtual function call instructions in memory"))
```

<a id="sym-1247647"></a>

## OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::FCallFrequencyCounter

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1694 · function

```
OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::FCallFrequencyCounter(TArray<uint8> & InScript)
```

AST · строки 1694–1697

```
1695 Инициализирует — : Script(InScript)
1696 Пустое тело функции.
```

<a id="sym-1247648"></a>

## OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::GetLinker

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1705 · function

```
void * OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::GetLinker()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1705–1705

```
1705 Возвращает nullptr
```

<a id="sym-1247649"></a>

## OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::SerializeExpr

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1707 · function

```
EExprToken OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::SerializeExpr(int32 & iCode,FArchive & Ar)
```

AST · строки 1707–1753

```
1709 Операция — #define SERIALIZEEXPR_INC
1710 Операция — #define SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
1712 Если (iCode < Script.Num())
1714   Выбор ветви — switch((EExprToken)Script[iCode])
1716     Ветка EX_CallMath
1717     Ветка EX_LocalFinalFunction
1718     Ветка EX_FinalFunction
1721       Если (FunctionCallCounts)
1723         Объявляет — UFunction* Fn = nullptr;
1724         Вызывает FMemory::Memcpy( &Fn, &Script[iCode+1], sizeof(UFunction*) )
1725         Если (ensure(Fn))
1727           Вызывает check(Fn->IsValidLowLevel())
1728           Операция — FunctionCallCounts->FindOrAdd(Fn)++
1732       Выходит из ближайшего цикла или switch — break;
1733     Ветка EX_VirtualFunction
1734     Ветка EX_LocalVirtualFunction
1737       Если (VirtualFunctionCallCounts)
1739         Объявляет — FScriptName ScriptName;
1740         Вызывает FMemory::Memcpy( &ScriptName, &Script[iCode+1], sizeof(FScriptName) )
1741         Операция — VirtualFunctionCallCounts->FindOrAdd(ScriptNameToName(ScriptName))++
1744       Выходит из ближайшего цикла или switch — break;
1749 Операция — #include "UObject/ScriptSerialization.inl"
1750 Возвращает Expr
1751 Операция — #undef SERIALIZEEXPR_INC
1752 Операция — #undef SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
```

<a id="sym-1247650"></a>

## OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::CountCalls

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1755 · function

```
void OutputMostFrequentlyCalledFunctions::FCallFrequencyCounter::CountCalls(TMap<UFunction *,int32> * InFunctionCallCounts,TMap<FName,int32> * InVirtualFunctionCallCounts)
```

AST · строки 1755–1768

```
1757 Записывает в FunctionCallCounts значение InFunctionCallCounts
1758 Записывает в VirtualFunctionCallCounts значение InVirtualFunctionCallCounts
1760 Объявляет — int32 iCode = 0;
1761 Объявляет — const int32 ScriptSizeBytes = Script.Num();
1762 Объявляет — FNullArchive DummyArchive;
1764 Цикл с условием — while (iCode < ScriptSizeBytes)
1766   Вызывает SerializeExpr(iCode, DummyArchive)
```

<a id="sym-1247651"></a>

## OutputMostFrequentlyCalledFunctions::__anonb284b8900402

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1795 · function

```
bool OutputMostFrequentlyCalledFunctions::__anonb284b8900402(const TPair<UFunction*, int32>& A, const TPair<UFunction*, int32>& B)
```

Лямбда AST · строки 1795–1797

```
1794 Захват лямбды — []
1796 Возвращает B.Key == nullptr || A.Value > B.Value
```

<a id="sym-1247652"></a>

## OutputMostFrequentlyCalledFunctions::__anonb284b8900502

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1827 · function

```
bool OutputMostFrequentlyCalledFunctions::__anonb284b8900502(const TPair<FName, int32>& A, const TPair<FName, int32>& B)
```

Лямбда AST · строки 1827–1829

```
1826 Захват лямбды — []
1828 Возвращает B.Key == FName() || A.Value > B.Value
```

<a id="sym-1247653"></a>

## OutputMostFrequentlyUsedInstructions

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1853 · function

```
void OutputMostFrequentlyUsedInstructions(FOutputDevice & OutputAr,int32 Num)
```

AST · строки 1853–1965

```
1857 Операция — struct FInstructionFrequencyCounter { FInstructionFrequencyCounter(TArray<uint8>& InScript) : Script(InScript) { } TArray<uint8>& Script; TMap<EExprToken, int32>* InstructionCallCounts; void* GetLinker() { return nullptr; } EExprToken SerializeExpr(int32& iCode, FArchive& Ar) { #define SERIALIZEEXPR_INC #define SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS if(iCode < Script.Num()) { if(InstructionCallCounts) { InstructionCallCounts->FindOrAdd((EExprToken)Script[iCode])++; } } #include "UObject/ScriptSerialization.inl" return Expr; #undef SERIALIZEEXPR_INC #undef SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS } void CountInstructions(TMap<EExprToken, int32>* InInstructionCallCounts) { InstructionCallCounts = InInstructionCallCounts; int32 iCode = 0; const int32 ScriptSizeBytes = Script.Num(); FNullArchive DummyArchive; while (iCode < ScriptSizeBytes) { SerializeExpr(iCode, DummyArchive); } } }
1905 Объявляет — TMap<EExprToken, int32> InstructionCallCounts;
1907 Цикл — for( TObjectIterator<UClass> It; It; ++It)
1909   Объявляет — UClass* BPGC = *It;
1910   Цикл — for(TFieldIterator<UFunction> FuncIt(BPGC, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
1912     Объявляет — UFunction* Fn = *FuncIt;
1915     Объявляет — FInstructionFrequencyCounter Counter(Fn->Script);
1916     Вызывает Counter.CountInstructions(&InstructionCallCounts)
1922 Объявляет — TArray<TPair<EExprToken, int32>> InstructionCountsSorted;
1923 Вызывает InstructionCountsSorted.AddDefaulted(Num)
1925 Перебор — for(const TPair<EExprToken, int32>& Instruction : InstructionCallCounts )
1927   Вызывает NBest<TPair<EExprToken, int32>>(InstructionCountsSorted, Instruction, [](const TPair<EExprToken, int32>& A, const TPair<EExprToken, int32>& B) -> bool { return A.Value > B.Value; } )
1935 Если (InstructionCountsSorted.Num())
1937   Вызывает OutputAr.Logf(TEXT("Top %d bytecode instructions"), InstructionCountsSorted.Num())
1938   Перебор — for(TPair<EExprToken, int32>& Instruction : InstructionCountsSorted )
1940     Если (Instruction.Value == 0)
1942       Выходит из ближайшего цикла или switch — break;
1945     Ветка препроцессора — #if STORE_INSTRUCTION_NAMES
1946       Если (GNativeFuncNames[Instruction.Key])
1948         Объявляет — FString AsString = GNativeFuncNames[Instruction.Key];
1949         Вызывает OutputAr.Logf(TEXT("%s %d"), *AsString, Instruction.Value)
1951       Иначе
1953         Вызывает OutputAr.Logf(TEXT("0x%x %d"), Instruction.Key, Instruction.Value)
1955       Ветка препроцессора — #else
1956         Вызывает OutputAr.Logf(TEXT("0x%x %d"), Instruction.Key, Instruction.Value)
1960 Иначе
1962   Вызывает OutputAr.Log(TEXT("No instructions found in memory"))
```

<a id="sym-1247654"></a>

## OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::FInstructionFrequencyCounter

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1859 · function

```
OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::FInstructionFrequencyCounter(TArray<uint8> & InScript)
```

AST · строки 1859–1862

```
1860 Инициализирует — : Script(InScript)
1861 Пустое тело функции.
```

<a id="sym-1247655"></a>

## OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::GetLinker

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1867 · function

```
void * OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::GetLinker()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1867–1867

```
1867 Возвращает nullptr
```

<a id="sym-1247656"></a>

## OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::SerializeExpr

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1870 · function

```
EExprToken OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::SerializeExpr(int32 & iCode,FArchive & Ar)
```

AST · строки 1870–1887

```
1872 Операция — #define SERIALIZEEXPR_INC
1873 Операция — #define SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
1875 Если (iCode < Script.Num())
1877   Если (InstructionCallCounts)
1879     Операция — InstructionCallCounts->FindOrAdd((EExprToken)Script[iCode])++
1883 Операция — #include "UObject/ScriptSerialization.inl"
1884 Возвращает Expr
1885 Операция — #undef SERIALIZEEXPR_INC
1886 Операция — #undef SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
```

<a id="sym-1247657"></a>

## OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::CountInstructions

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1889 · function

```
void OutputMostFrequentlyUsedInstructions::FInstructionFrequencyCounter::CountInstructions(TMap<EExprToken,int32> * InInstructionCallCounts)
```

AST · строки 1889–1901

```
1891 Записывает в InstructionCallCounts значение InInstructionCallCounts
1893 Объявляет — int32 iCode = 0;
1894 Объявляет — const int32 ScriptSizeBytes = Script.Num();
1895 Объявляет — FNullArchive DummyArchive;
1897 Цикл с условием — while (iCode < ScriptSizeBytes)
1899   Вызывает SerializeExpr(iCode, DummyArchive)
```

<a id="sym-1247658"></a>

## OutputMostFrequentlyUsedInstructions::__anonb284b8900602

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1929 · function

```
bool OutputMostFrequentlyUsedInstructions::__anonb284b8900602(const TPair<EExprToken, int32>& A, const TPair<EExprToken, int32>& B)
```

Лямбда AST · строки 1929–1931

```
1928 Захват лямбды — []
1930 Возвращает A.Value > B.Value
```

<a id="sym-1247659"></a>

## OutputTotalBytecodeSize

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1967 · function

```
void OutputTotalBytecodeSize(FOutputDevice & Ar)
```

AST · строки 1967–1983

```
1969 Объявляет — uint32 TotalSize = 0;
1971 Цикл — for( TObjectIterator<UClass> It; It; ++It)
1973   Объявляет — UClass* BPGC = *It;
1974   Цикл — for(TFieldIterator<UFunction> FuncIt(BPGC, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
1976     Объявляет — UFunction* Fn = *FuncIt;
1978     Обновляет TotalSize операцией += с Fn->Script.Num()
1982 Вызывает Ar.Logf(TEXT("Total bytecode size: %d"), TotalSize)
```

<a id="sym-1247660"></a>

## FScriptAuditExec::Exec_Runtime

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1990 · prototype

```
bool FScriptAuditExec::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247661)

Комментарий исходника

```
FSelfRegisteringExec:
```

<a id="sym-1247661"></a>

## FScriptAuditExec::Exec_Runtime

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 1993 · function

```
bool FScriptAuditExec::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1993–2043

```
1995 Если (FParse::Command(&Cmd, TEXT("ScriptAudit")))
1997   Объявляет — FString ParsedCommand = FParse::Token(Cmd, 0);
1999   Если (ParsedCommand.Equals(TEXT("LongestFunctions"),ESearchCase::IgnoreCase))
2001     Объявляет — int32 NumToOutput = 20;
2003     Объявляет — FString Num = FParse::Token(Cmd, 0);
2004     Если (!Num.IsEmpty())
2006       Записывает в NumToOutput значение FCString::Atoi(*Num)
2008     Вызывает OutputLongestFunctions(Ar, NumToOutput)
2009     Возвращает true
2011   Иначе
2011     Если (ParsedCommand.Equals(TEXT("FrequentFunctionsCalled"),ESearchCase::IgnoreCase))
2013       Объявляет — int32 NumToOutput = 20;
2015       Объявляет — FString Num = FParse::Token(Cmd, 0);
2016       Если (!Num.IsEmpty())
2018         Записывает в NumToOutput значение FCString::Atoi(*Num)
2020       Вызывает OutputMostFrequentlyCalledFunctions(Ar, NumToOutput)
2021       Возвращает true
2023     Иначе
2023       Если (ParsedCommand.Equals(TEXT("FrequentInstructions"),ESearchCase::IgnoreCase))
2025         Объявляет — int32 NumToOutput = 20;
2027         Объявляет — FString Num = FParse::Token(Cmd, 0);
2028         Если (!Num.IsEmpty())
2030           Записывает в NumToOutput значение FCString::Atoi(*Num)
2032         Вызывает OutputMostFrequentlyUsedInstructions(Ar, NumToOutput)
2033         Возвращает true
2035       Иначе
2035         Если (ParsedCommand.Equals(TEXT("TotalBytecodeSize"),ESearchCase::IgnoreCase))
2037           Вызывает OutputTotalBytecodeSize(Ar)
2038           Возвращает true
2042 Возвращает false
```

<a id="sym-1247662"></a>

## UObject::ProcessEvent

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2055 · function

```
void UObject::ProcessEvent(UFunction * Function,void * Parms)
```

AST с фрагментами · строки 2055–2255

```
2059 Вызывает checkf(!IsUnreachable(), TEXT("Function '%s' called on Object '%s' that was marked unreachable. Object is possibly about to be garbage collected due to not being referenced. %s"), *Function->GetPathName(), *GetFullName(), !IsInGameThread() ? TEXT("Alternatively, this function was called from a non-GameThread which is unsafe.") : TEXT(""))
2061 Вызывает checkf(!FUObjectThreadContext::Get().IsRoutingPostLoad, TEXT("Cannot call UnrealScript (%s - %s) while PostLoading objects"), *GetFullName(), *Function->GetFullName())
2063 Ветка препроцессора — #if TOTAL_OVERHEAD_SCRIPT_STATS
2064   Объявляет — FBlueprintEventTimer::FScopedVMTimer VMTime;
2068 Если (!IsValidChecked(this))
2070   Завершает вызов без значения
2073 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2075   Если (GIntraFrameDebuggingGameThread)
2077     Если (GFirstFrameIntraFrameDebugging)
2079       Вызывает UE_LOGF(LogScriptCore, Warning, "Cannot call UnrealScript (%ls - %ls) while stopped at a breakpoint.", *GetFullName(), *Function->GetFullName())
2082     Завершает вызов без значения
2086 Если ((Function->FunctionFlags & FUNC_Native) != 0)
2088   Объявляет — int32 FunctionCallspace = GetFunctionCallspace(Function, NULL);
2089   Если (FunctionCallspace & FunctionCallspace::Remote)
2091     Вызывает CallRemoteFunction(Function, Parms, NULL, NULL)
2094   Если ((FunctionCallspace & FunctionCallspace::Local) == 0)
2096     Завершает вызов без значения
2099 Иначе
2099   Если (Function->Script.Num() == 0)
2101     Завершает вызов без значения
2103 Вызывает checkSlow((Function->ParmsSize == 0) || (Parms != NULL))
2105 Ветка препроцессора — #if PER_FUNCTION_SCRIPT_STATS
2106   Вызывает SCOPE_CYCLE_UOBJECT(FunctionScope, Function)
2109 Вызывает SCOPE_CYCLE_UOBJECT(ContextScope, GVerboseScriptStats ? this : nullptr)
2111 Вызывает LLM_SCOPE(ELLMTag::UObject)
2112 Вызывает LLM_SCOPE_BYNAME(TEXT("UObject/UObjectInternals"))
2113 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
2114 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetClass(), ELLMTagSet::AssetClasses)
2115 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(this, GetClass())
2117 Ветка препроцессора — #if LIGHTWEIGHT_PROCESS_EVENT_COUNTER
2118   Объявляет — TGuardValue<int32> PECounter(ProcessEventCounter, ProcessEventCounter + 1);
2119   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_BlueprintTime, IsInGameThread() && ProcessEventCounter == 1)
2122 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
2123   Объявляет — FBlueprintContextTracker& BlueprintContextTracker = FBlueprintContextTracker::Get();
2124   Объявляет — const int32 ProcessEventDepth = BlueprintContextTracker.GetScriptEntryTag();
2125   Вызывает BlueprintContextTracker.EnterScriptContext(this, Function)
2128   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_BlueprintTime, IsInGameThread() && BlueprintContextTracker.GetScriptEntryTag() == 1)
2131 Ветка препроцессора — #if UE_BLUEPRINT_EVENTGRAPH_FASTCALLS
2133   Объявляет — int32 EventGraphParams;
2134   Если (Function->EventGraphFunction != nullptr)
2137     Записывает в EventGraphParams значение Function->EventGraphCallOffset
2138     Записывает в Parms значение &EventGraphParams
2139     Записывает в Function значение Function->EventGraphFunction
2142     Вызывает checkSlow(Function->ParmsSize == sizeof(EventGraphParams))
2143     Вызывает checkSlow(Function->FirstPropertyToInit == nullptr)
2144     Вызывает checkSlow(Function->PostConstructLink == nullptr)
2150 Объявляет — uint8* Frame = nullptr;
2151 Если (Function->HasAnyFunctionFlags(FUNC_UbergraphFunction))
2153   Записывает в Frame значение Function->GetOuterUClassUnchecked()->GetPersistentUberGraphFrame(this, Function)
2156 Объявляет — FVirtualStackAllocator* VirtualStackAllocator = FBlueprintContext::GetThreadSingleton()->GetVirtualStackAllocator();
2157 Вызывает UE_VSTACK_MAKE_FRAME(ProcessEventBookmark, VirtualStackAllocator)
2158 Объявляет — const bool bUsePersistentFrame = (nullptr != Frame);
2159 Если (!bUsePersistentFrame)
2161   Записывает в Frame значение (uint8*)UE_VSTACK_ALLOC_ALIGNED(VirtualStackAllocator, Function->PropertiesSize, Function->GetMinAlignment())
2163   Объявляет — const int32 NonParmsPropertiesSize = Function->PropertiesSize - Function->ParmsSize;
2164   Если (NonParmsPropertiesSize)
2166     Вызывает FMemory::Memzero(Frame + Function->ParmsSize, NonParmsPropertiesSize)
2171 Если (Function->ParmsSize)
2173   Вызывает FMemory::Memcpy(Frame, Parms, Function->ParmsSize)
2177 Объявляет — FFrame NewStack(this, Function, Frame, NULL, Function->ChildProperties);
2179 Вызывает checkSlow(NewStack.Locals || Function->ParmsSize == 0)
2184 Если ( Function->HasAnyFunctionFlags(FUNC_HasOutParms) )
2186   Объявляет — FOutParmRec** LastOut = &NewStack.OutParms;
2187   Цикл — for ( FProperty* Property = (FProperty*)(Function->ChildProperties); Property && (Property->PropertyFlags&(CPF_Parm)) == CPF_Parm; Property = (FProperty*)Property->Next )
2192     Если ( Property->HasAnyPropertyFlags(CPF_OutParm) )
2194       Вызывает CA_SUPPRESS(6263)
2195       Объявляет — FOutParmRec* Out = (FOutParmRec*)UE_VSTACK_ALLOC(VirtualStackAllocator, sizeof(FOutParmRec));
2198       Записывает в Out->PropAddr значение Property->ContainerPtrToValuePtr<uint8>(Parms)
2199       Записывает в Out->Property значение Property
2202       Если (*LastOut)
2204         Записывает в (*LastOut)->NextOutParm значение Out
2205         Записывает в LastOut значение &(*LastOut)->NextOutParm
2207       Иначе
2209         Записывает в *LastOut значение Out
2215   Если (*LastOut)
2217     Записывает в (*LastOut)->NextOutParm значение NULL
2221 Если (!bUsePersistentFrame)
2223   Цикл — for (FProperty* LocalProp = Function->FirstPropertyToInit; LocalProp != nullptr; LocalProp = (FProperty*)LocalProp->PostConstructLinkNext)
2225     Вызывает LocalProp->InitializeValue_InContainer(NewStack.Locals)
2230 Объявляет — const bool bHasReturnParam = Function->ReturnValueOffset != MAX_uint16;
2231 Объявляет — uint8* ReturnValueAddress = bHasReturnParam ? ((uint8*)Parms + Function->ReturnValueOffset) : nullptr;
2232 Вызывает Function->Invoke(this, NewStack, ReturnValueAddress)
2234 Если (!bUsePersistentFrame)
2238   Цикл — for (FProperty* P = Function->DestructorLink; P; P = P->DestructorLinkNext)
2240     Если (!P->IsInContainer(Function->ParmsSize))
2242       Вызывает P->DestroyValue_InContainer(NewStack.Locals)
2244     Иначе
2244       Если (!(P->PropertyFlags & CPF_OutParm))
2246         Вызывает FMemory::Memcpy(P->ContainerPtrToValuePtr<uint8>(Parms), P->ContainerPtrToValuePtr<uint8>(NewStack.Locals), P->ArrayDim * P->GetElementSize())
2252 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
2253   Вызывает BlueprintContextTracker.ExitScriptContext()
```

<a id="sym-1247663"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2261 · function

```
DEFINE_FUNCTION(UObject::execUndefined)
```

AST · строки 2261–2270

```
2263 Объявляет — const FText LocalizedErrorMessage = FText::Format( LOCTEXT("UndefinedOpcode", "Encountered an undefined opcode ({0}) at byte offset {1}. The compiler may have generated an instruction sequence that was unexpected or incomplete."), FText::FromString(FString::Printf(TEXT("0x%02X"), Stack.Code[-1])), FText::AsNumber(Stack.Node ? reinterpret_cast<ScriptPointerType>(&Stack.Code[-1]) - reinterpret_cast<ScriptPointerType>(&Stack.Node->Script[0]) : 0) );
2269 Вызывает Stack.Log(ELogVerbosity::Error, LocalizedErrorMessage.ToString())
```

<a id="sym-1247664"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2272 · function

```
DEFINE_FUNCTION(UObject::execLocalVariable)
```

AST · строки 2272–2296

```
2274 Вызывает checkSlow(Stack.Object == P_THIS)
2275 Вызывает checkSlow(Stack.Locals != NULL)
2277 Объявляет — FProperty* VarProperty = Stack.ReadProperty();
2278 Если (VarProperty == nullptr)
2280   Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, LOCTEXT("MissingLocalVariable", "Attempted to access missing local variable. If this is a packaged/cooked build, are you attempting to use an editor-only property?"));
2281   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2283   Записывает в Stack.MostRecentPropertyAddress значение nullptr
2284   Записывает в Stack.MostRecentPropertyContainer значение nullptr
2286 Иначе
2288   Записывает в Stack.MostRecentPropertyAddress значение VarProperty->ContainerPtrToValuePtr<uint8>(Stack.Locals)
2289   Записывает в Stack.MostRecentPropertyContainer значение Stack.Locals
2291   Если (RESULT_PARAM)
2293     Вызывает VarProperty->CopyCompleteValueToScriptVM_InContainer(RESULT_PARAM, Stack.MostRecentPropertyContainer)
```

<a id="sym-1247665"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2297 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LocalVariable,execLocalVariable)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247666"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2299 · function

```
DEFINE_FUNCTION(UObject::execInstanceVariable)
```

AST · строки 2299–2322

```
2301 Объявляет — FProperty* VarProperty = (FProperty*)Stack.ReadPropertyUnchecked();
2303 Если (VarProperty == nullptr || !P_THIS->IsA((UClass*)VarProperty->InternalGetOwnerAsUObjectUnsafe()))
2305   Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, FText::Format(LOCTEXT("MissingProperty", "Attempted to access missing property '{0}'. If this is a packaged/cooked build, are you attempting to use an editor-only property?"), FText::FromString(GetNameSafe(VarProperty))));
2306   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2308   Записывает в Stack.MostRecentPropertyAddress значение nullptr
2309   Записывает в Stack.MostRecentPropertyContainer значение nullptr
2311 Иначе
2313   Записывает в Stack.MostRecentPropertyAddress значение VarProperty->ContainerPtrToValuePtr<uint8>(P_THIS)
2314   Записывает в Stack.MostRecentPropertyContainer значение (uint8*)P_THIS
2315   Если (RESULT_PARAM)
2317     Вызывает VarProperty->CopyCompleteValueToScriptVM_InContainer(RESULT_PARAM, Stack.MostRecentPropertyContainer)
```

<a id="sym-1247667"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2323 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_InstanceVariable,execInstanceVariable)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247668"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2325 · function

```
DEFINE_FUNCTION(UObject::execClassSparseDataVariable)
```

AST · строки 2325–2348

```
2327 Объявляет — FProperty* VarProperty = (FProperty*)Stack.ReadPropertyUnchecked();
2329 Если (VarProperty == nullptr || P_THIS->GetSparseClassDataStruct() == nullptr)
2331   Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, FText::Format(LOCTEXT("MissingSparseProperty", "Attempted to access missing sparse property '{0}' {1}, {2}. If this is a packaged/cooked build, are you attempting to use an editor-only property?"), FText::FromString(GetNameSafe(VarProperty)), FText::FromString(GetNameSafe(P_THIS->GetSparseClassDataStruct())), FText::FromString(GetNameSafe(VarProperty ? VarProperty->GetOwner<UClass>() : nullptr))));
2332   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2334   Записывает в Stack.MostRecentPropertyAddress значение nullptr
2335   Записывает в Stack.MostRecentPropertyContainer значение nullptr
2337 Иначе
2339   Объявляет — void* SparseDataBaseAddress = const_cast<void*>(P_THIS->GetClass()->GetSparseClassData(EGetSparseClassDataMethod::ArchetypeIfNull));
2340   Записывает в Stack.MostRecentPropertyAddress значение VarProperty->ContainerPtrToValuePtr<uint8>(SparseDataBaseAddress)
2341   Записывает в Stack.MostRecentPropertyContainer значение (uint8*)SparseDataBaseAddress
2343   Если (RESULT_PARAM)
2345     Вызывает VarProperty->CopyCompleteValueToScriptVM_InContainer(RESULT_PARAM, Stack.MostRecentPropertyContainer)
```

<a id="sym-1247669"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2349 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ClassSparseDataVariable,execClassSparseDataVariable)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247670"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2351 · function

```
DEFINE_FUNCTION(UObject::execDefaultVariable)
```

AST · строки 2351–2390

```
2353 Объявляет — FProperty* VarProperty = (FProperty*)Stack.ReadPropertyUnchecked();
2354 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2355 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2357 Объявляет — UObject* DefaultObject = nullptr;
2358 Если (P_THIS->HasAnyFlags(RF_ClassDefaultObject))
2360   Записывает в DefaultObject значение P_THIS
2362 Иначе
2367 Если (VarProperty == nullptr || (DefaultObject && !DefaultObject->IsA((UClass*)VarProperty->InternalGetOwnerAsUObjectUnsafe())))
2369   Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, LOCTEXT("MissingPropertyDefaultObject", "Attempted to access a missing property on a CDO. If this is a packaged/cooked build, are you attempting to use an editor-only property?"));
2370   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2372 Иначе
2374   Если (DefaultObject != nullptr)
2376     Записывает в Stack.MostRecentPropertyAddress значение VarProperty->ContainerPtrToValuePtr<uint8>(DefaultObject)
2377     Записывает в Stack.MostRecentPropertyContainer значение (uint8*)DefaultObject
2379     Если (RESULT_PARAM)
2381       Вызывает VarProperty->CopyCompleteValueToScriptVM_InContainer(RESULT_PARAM, Stack.MostRecentPropertyContainer)
2384   Иначе
2386     Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, LOCTEXT("AccessNoneDefaultObject", "Accessed None attempting to read a default property"));
2387     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
```

<a id="sym-1247671"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2391 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_DefaultVariable,execDefaultVariable)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247672"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2393 · function

```
DEFINE_FUNCTION(UObject::execLocalOutVariable)
```

AST · строки 2393–2415

```
2395 Вызывает checkSlow(Stack.Object == P_THIS)
2398 Объявляет — FProperty* VarProperty = Stack.ReadProperty();
2401 Объявляет — FOutParmRec* Out = Stack.OutParms;
2402 Вызывает checkSlow(Out)
2403 Цикл с условием — while (Out->Property != VarProperty)
2405   Записывает в Out значение Out->NextOutParm
2406   Вызывает checkSlow(Out)
2408 Записывает в Stack.MostRecentPropertyAddress значение Out->PropAddr
2411 Если (RESULT_PARAM && RESULT_PARAM != Stack.MostRecentPropertyAddress)
2413   Вызывает VarProperty->CopyCompleteValueToScriptVM(RESULT_PARAM, Stack.MostRecentPropertyAddress)
```

<a id="sym-1247673"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2416 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LocalOutVariable,execLocalOutVariable)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247674"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2418 · function

```
DEFINE_FUNCTION(UObject::execInterfaceContext)
```

AST · строки 2418–2429

```
2421 Объявляет — FScriptInterface InterfaceValue;
2422 Вызывает Stack.Step(P_THIS, &InterfaceValue)
2424 Если (RESULT_PARAM != NULL)
2427   Записывает в *(UObject**)RESULT_PARAM значение InterfaceValue.GetObject()
```

<a id="sym-1247675"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2430 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_InterfaceContext,execInterfaceContext)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247676"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2432 · function

```
DEFINE_FUNCTION(UObject::execClassContext)
```

AST · строки 2432–2480

```
2435 Объявляет — UClass* ClassContext = NULL;
2436 Вызывает Stack.Step(P_THIS, &ClassContext)
2439 Если (IsValid(ClassContext))
2441   Объявляет — UObject* DefaultObject = ClassContext->GetDefaultObject();
2442   Вызывает check(DefaultObject != NULL)
2444   Обновляет Stack.Code операцией += с sizeof(CodeSkipSizeType) // Code offset for NULL expressions. + sizeof(ScriptPointerType)
2446   Вызывает Stack.Step(DefaultObject, RESULT_PARAM)
2448 Иначе
2450   Если (Stack.MostRecentProperty != NULL)
2452     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, FText::Format( LOCTEXT("AccessedNoneClass", "Accessed None trying to read Class from property {0}"), FText::FromString(Stack.MostRecentProperty->GetName()) ) );
2459     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2461   Иначе
2463     Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, LOCTEXT("AccessedNoneClassUnknownProperty", "Accessed None reading a Class"));
2464     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2467   Объявляет — const CodeSkipSizeType wSkip = Stack.ReadCodeSkipCount();
2468   Объявляет — FProperty* RValueProperty = nullptr;
2469   Объявляет — const VariableSizeType bSize = Stack.ReadVariableSize(&RValueProperty);
2470   Обновляет Stack.Code операцией += с wSkip
2471   Записывает в Stack.MostRecentPropertyAddress значение nullptr
2472   Записывает в Stack.MostRecentPropertyContainer значение nullptr
2473   Записывает в Stack.MostRecentProperty значение nullptr
2475   Если (RESULT_PARAM && RValueProperty)
2477     Вызывает RValueProperty->ClearValue(RESULT_PARAM)
```

<a id="sym-1247677"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2481 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ClassContext,execClassContext)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247678"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2483 · function

```
DEFINE_FUNCTION(UObject::execEndOfScript)
```

AST · строки 2483–2498

```
2485 Ветка препроцессора — #if WITH_EDITOR
2486   Если (GIsEditor)
2488     Вызывает UE_LOGF(LogScriptCore, Warning, "--- Dumping bytecode for %ls on %ls ---", *Stack.Node->GetFullName(), *Stack.Object->GetFullName())
2489     Объявляет — const UFunction* Func = Stack.Node;
2490     Цикл — for(int32 i = 0; i < Func->Script.Num(); ++i)
2492       Вызывает UE_LOGF(LogScriptCore, Log, "0x%x", Func->Script[i])
2497 Вызывает UE_LOGF(LogScriptCore, Fatal,"Execution beyond end of script in %ls on %ls", *Stack.Node->GetFullName(), *Stack.Object->GetFullName())
```

<a id="sym-1247679"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2499 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_EndOfScript,execEndOfScript)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247680"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2501 · function

```
DEFINE_FUNCTION(UObject::execNothing)
```

AST · строки 2501–2504

```
2502 Пустое тело функции.
```

<a id="sym-1247681"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2505 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Nothing,execNothing)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247682"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2507 · function

```
DEFINE_FUNCTION(UObject::execNothingInt32)
```

AST · строки 2507–2510

```
2509 Объявляет — int32 Value = Stack.ReadInt<int32>();
```

<a id="sym-1247683"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2511 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_NothingInt32,execNothingInt32)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247684"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2513 · function

```
DEFINE_FUNCTION(UObject::execNothingOp4a)
```

AST · строки 2513–2516

```
2514 Пустое тело функции.
```

<a id="sym-1247685"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2517 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_DeprecatedOp4A,execNothingOp4a)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247686"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2519 · function

```
DEFINE_FUNCTION(UObject::execBreakpoint)
```

AST · строки 2519–2526

```
2521 Если (FBlueprintCoreDelegates::IsDebuggingEnabled())
2523   Объявляет — FBlueprintExceptionInfo BreakpointExceptionInfo(EBlueprintExceptionType::Breakpoint);
2524   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, BreakpointExceptionInfo)
```

<a id="sym-1247687"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2527 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Breakpoint,execBreakpoint)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247688"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2529 · function

```
DEFINE_FUNCTION(UObject::execTracepoint)
```

AST · строки 2529–2536

```
2531 Если (FBlueprintCoreDelegates::IsDebuggingEnabled())
2533   Объявляет — FBlueprintExceptionInfo TracepointExceptionInfo(EBlueprintExceptionType::Tracepoint);
2534   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, TracepointExceptionInfo)
```

<a id="sym-1247689"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2537 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Tracepoint,execTracepoint)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247690"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2539 · function

```
DEFINE_FUNCTION(UObject::execWireTracepoint)
```

AST · строки 2539–2546

```
2541 Если (FBlueprintCoreDelegates::IsDebuggingEnabled())
2543   Объявляет — FBlueprintExceptionInfo TracepointExceptionInfo(EBlueprintExceptionType::WireTracepoint);
2544   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, TracepointExceptionInfo)
```

<a id="sym-1247691"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2547 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_WireTracepoint,execWireTracepoint)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247692"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2549 · function

```
DEFINE_FUNCTION(UObject::execInstrumentation)
```

AST · строки 2549–2587

```
2551 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2552   Объявляет — const EScriptInstrumentation::Type EventType = static_cast<EScriptInstrumentation::Type>(Stack.PeekCode());
2553   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2554     Если (GIsEditor)
2556       Если (EventType == EScriptInstrumentation::NodeEntry)
2558         Объявляет — FBlueprintExceptionInfo TracepointExceptionInfo(EBlueprintExceptionType::Tracepoint);
2559         Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, TracepointExceptionInfo)
2561       Иначе
2561         Если (EventType == EScriptInstrumentation::NodeExit)
2563           Объявляет — FBlueprintExceptionInfo WiretraceExceptionInfo(EBlueprintExceptionType::WireTracepoint);
2564           Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, WiretraceExceptionInfo)
2566         Иначе
2566           Если (EventType == EScriptInstrumentation::NodeDebugSite)
2568             Объявляет — FBlueprintExceptionInfo TracepointExceptionInfo(EBlueprintExceptionType::Breakpoint);
2569             Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, TracepointExceptionInfo)
2573   Если (EventType == EScriptInstrumentation::InlineEvent)
2575     Объявляет — const FScriptName& EventName = *reinterpret_cast<FScriptName*>(&Stack.Code[1]);
2576     Объявляет — FScriptInstrumentationSignal InstrumentationEventInfo(EventType, P_THIS, Stack, ScriptNameToName(EventName));
2577     Вызывает FBlueprintCoreDelegates::InstrumentScriptEvent(InstrumentationEventInfo)
2578     Вызывает Stack.SkipCode(sizeof(FScriptName) + 1)
2580   Иначе
2582     Объявляет — FScriptInstrumentationSignal InstrumentationEventInfo(EventType, P_THIS, Stack);
2583     Вызывает FBlueprintCoreDelegates::InstrumentScriptEvent(InstrumentationEventInfo)
2584     Вызывает Stack.SkipCode(1)
```

<a id="sym-1247693"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2588 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_InstrumentationEvent,execInstrumentation)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247694"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2590 · function

```
DEFINE_FUNCTION(UObject::execEndFunctionParms)
```

AST · строки 2590–2594

```
2593 Операция — Stack.Code--
```

<a id="sym-1247695"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2595 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_EndFunctionParms,execEndFunctionParms)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247696"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2598 · function

```
DEFINE_FUNCTION(UObject::execJump)
```

AST · строки 2598–2605

```
2600 Вызывает CheckRunaway()
2603 Объявляет — CodeSkipSizeType Offset = Stack.ReadCodeSkipCount();
2604 Записывает в Stack.Code значение &Stack.Node->Script[Offset]
```

<a id="sym-1247697"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2606 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Jump,execJump)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247698"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2608 · function

```
DEFINE_FUNCTION(UObject::execComputedJump)
```

AST · строки 2608–2619

```
2610 Вызывает CheckRunaway()
2613 Объявляет — int32 ComputedOffset = 0;
2614 Вызывает Stack.Step( Stack.Object, &ComputedOffset )
2615 Вызывает check((ComputedOffset < Stack.Node->Script.Num()) && (ComputedOffset >= 0))
2618 Записывает в Stack.Code значение &Stack.Node->Script[ComputedOffset]
```

<a id="sym-1247699"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2620 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ComputedJump,execComputedJump)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247700"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2622 · function

```
DEFINE_FUNCTION(UObject::execJumpIfNot)
```

AST · строки 2622–2638

```
2624 Вызывает CheckRunaway()
2627 Объявляет — CodeSkipSizeType Offset = Stack.ReadCodeSkipCount();
2629 Объявляет — uint8 TempValue = 0;
2630 Вызывает Stack.Step(Stack.Object, &TempValue)
2631 Объявляет — const bool NewBoolValue = (TempValue != 0);
2634 Если (!NewBoolValue)
2636   Записывает в Stack.Code значение &Stack.Node->Script[Offset]
```

<a id="sym-1247701"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2639 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_JumpIfNot,execJumpIfNot)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247702"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2641 · function

```
DEFINE_FUNCTION(UObject::execAssert)
```

AST · строки 2641–2666

```
2644 Объявляет — int32 wLine = Stack.ReadWord();
2647 Объявляет — uint8 bDebug = *(uint8*)Stack.Code++;
2650 Объявляет — uint32 Value=0;
2651 Вызывает Stack.Step( Stack.Object, &Value )
2654 Если ( !Value )
2656   Вызывает Stack.Logf(TEXT("%s"), *Stack.GetStackTrace())
2657   Если (bDebug)
2659     Вызывает Stack.Logf(ELogVerbosity::Error, TEXT("Assertion failed, line %i"), wLine)
2661   Иначе
2663     Вызывает UE_SUPPRESS(LogScript, Warning, Stack.Logf(TEXT("Assertion failed, line %i"), wLine))
```

<a id="sym-1247703"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2667 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Assert,execAssert)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247704"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2669 · function

```
DEFINE_FUNCTION(UObject::execPushExecutionFlow)
```

AST · строки 2669–2674

```
2672 Объявляет — CodeSkipSizeType Offset = Stack.ReadCodeSkipCount();
2673 Вызывает Stack.FlowStack.Push(Offset)
```

<a id="sym-1247705"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2675 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_PushExecutionFlow,execPushExecutionFlow)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247706"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2677 · function

```
DEFINE_FUNCTION(UObject::execPopExecutionFlow)
```

AST · строки 2677–2693

```
2680 Вызывает CheckRunaway()
2683 Если (Stack.FlowStack.Num())
2685   Объявляет — CodeSkipSizeType Offset = Stack.FlowStack.Pop(EAllowShrinking::No);
2686   Записывает в Stack.Code значение &Stack.Node->Script[ Offset ]
2688 Иначе
2690   Вызывает UE_LOGF(LogScriptCore, Log, "%ls", *Stack.GetStackTrace())
2691   Вызывает Stack.Logf(ELogVerbosity::Error, TEXT("Tried to pop from an empty flow stack"))
```

<a id="sym-1247707"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2694 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_PopExecutionFlow,execPopExecutionFlow)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247708"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2696 · function

```
DEFINE_FUNCTION(UObject::execPopExecutionFlowIfNot)
```

AST · строки 2696–2719

```
2699 Вызывает CheckRunaway()
2701 Объявляет — uint8 TempValue = 0;
2702 Вызывает Stack.Step(Stack.Object, &TempValue)
2703 Объявляет — const bool NewBoolValue = (TempValue != 0);
2705 Если (!NewBoolValue)
2708   Если (Stack.FlowStack.Num())
2710     Объявляет — CodeSkipSizeType Offset = Stack.FlowStack.Pop(EAllowShrinking::No);
2711     Записывает в Stack.Code значение &Stack.Node->Script[ Offset ]
2713   Иначе
2715     Вызывает UE_LOGF(LogScriptCore, Log, "%ls", *Stack.GetStackTrace())
2716     Вызывает Stack.Logf(ELogVerbosity::Error, TEXT("Tried to pop from an empty flow stack"))
```

<a id="sym-1247709"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2720 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_PopExecutionFlowIfNot,execPopExecutionFlowIfNot)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247710"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2722 · function

```
DEFINE_FUNCTION(UObject::execLetValueOnPersistentFrame)
```

AST · строки 2722–2737

```
2724 Записывает в Stack.MostRecentProperty значение nullptr
2725 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2726 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2728 Объявляет — FProperty* DestProperty = Stack.ReadProperty();
2729 Вызывает checkSlow(DestProperty)
2730 Объявляет — UFunction* UberGraphFunction = CastChecked<UFunction>(DestProperty->GetOwnerStruct());
2731 Вызывает checkSlow(Stack.Object->GetClass()->IsChildOf(UberGraphFunction->GetOuterUClassUnchecked()))
2732 Объявляет — uint8* FrameBase = UberGraphFunction->GetOuterUClassUnchecked()->GetPersistentUberGraphFrame(Stack.Object, UberGraphFunction);
2733 Вызывает checkSlow(FrameBase)
2734 Объявляет — uint8* DestAddress = DestProperty->ContainerPtrToValuePtr<uint8>(FrameBase);
2736 Вызывает Stack.Step(Stack.Object, DestAddress)
```

<a id="sym-1247711"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2738 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LetValueOnPersistentFrame,execLetValueOnPersistentFrame)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247712"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2740 · function

```
DEFINE_FUNCTION(UObject::execSwitchValue)
```

AST · строки 2740–2806

```
2742 Объявляет — const int32 NumCases = Stack.ReadWord();
2743 Объявляет — const CodeSkipSizeType OffsetToEnd = Stack.ReadCodeSkipCount();
2745 Записывает в Stack.MostRecentProperty значение nullptr
2746 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2747 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2748 Вызывает Stack.Step(Stack.Object, nullptr)
2750 Объявляет — FProperty* IndexProperty = Stack.MostRecentProperty;
2751 Вызывает checkSlow(IndexProperty)
2753 Объявляет — uint8* IndexAdress = Stack.MostRecentPropertyAddress;
2754 Если (!ensure(IndexAdress))
2756   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format( LOCTEXT("SwitchValueIndex", "Switch statement failed to read property for index value for index property {0}"), FText::FromString(IndexProperty->GetName()) ) );
2763   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2766 Объявляет — bool bProperCaseUsed = false;
2768 Объявляет — auto LocalTempIndexMem = (uint8*)UE_VSTACK_ALLOC_ALIGNED(Stack.CachedThreadVirtualStackAllocator, IndexProperty->GetSize(), IndexProperty->GetMinAlignment());
2769 Вызывает IndexProperty->InitializeValue(LocalTempIndexMem)
2770 Цикл — for (int32 CaseIndex = 0; CaseIndex < NumCases; ++CaseIndex)
2772   Вызывает Stack.Step(Stack.Object, LocalTempIndexMem)
2773   Объявляет — const CodeSkipSizeType OffsetToNextCase = Stack.ReadCodeSkipCount();
2775   Если (IndexAdress && IndexProperty->Identical(IndexAdress, LocalTempIndexMem))
2777     Вызывает Stack.Step(Stack.Object, RESULT_PARAM)
2778     Записывает в bProperCaseUsed значение true
2779     Выходит из ближайшего цикла или switch — break;
2783   Записывает в Stack.Code значение &Stack.Node->Script[OffsetToNextCase]
2785 Вызывает IndexProperty->DestroyValue(LocalTempIndexMem)
2788 Если (bProperCaseUsed)
2790   Записывает в Stack.Code значение &Stack.Node->Script[OffsetToEnd]
2792 Иначе
2794   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format( LOCTEXT("SwitchValueOutOfBounds", "Switch statement failed to match case for index property {0}"), FText::FromString(IndexProperty->GetName()) ) );
2801   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2804   Вызывает Stack.Step(Stack.Object, RESULT_PARAM)
```

<a id="sym-1247713"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2807 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SwitchValue,execSwitchValue)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247714"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2809 · function

```
DEFINE_FUNCTION(UObject::execArrayGetByRef)
```

AST · строки 2809–2869

```
2812 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2813 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2814 Вызывает Stack.Step( Stack.Object, NULL )
2816 Если (Stack.MostRecentPropertyAddress == NULL)
2818   Объявляет — static FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AccessViolation, LOCTEXT("ArrayGetRefException", "Attempt to assign variable through None"));
2819   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2822 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
2823 Объявляет — FArrayProperty* ArrayProperty = ExactCastField<FArrayProperty>(Stack.MostRecentProperty);
2825 Объявляет — int32 ArrayIndex;
2826 Вызывает Stack.Step( Stack.Object, &ArrayIndex)
2828 Если (ArrayProperty == nullptr)
2830   Записывает в Stack.bArrayContextFailed значение true
2831   Завершает вызов без значения
2834 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayAddr);
2835 Записывает в Stack.MostRecentProperty значение ArrayProperty->Inner
2838 Если (ArrayHelper.IsValidIndex(ArrayIndex))
2840   Записывает в Stack.MostRecentPropertyAddress значение ArrayHelper.GetRawPtr(ArrayIndex)
2841   Записывает в Stack.MostRecentPropertyContainer значение nullptr
2843   Если (RESULT_PARAM)
2845     Вызывает ArrayProperty->Inner->CopyCompleteValueToScriptVM(RESULT_PARAM, ArrayHelper.GetRawPtr(ArrayIndex))
2848 Иначе
2851   Записывает в Stack.MostRecentPropertyAddress значение nullptr
2852   Записывает в Stack.MostRecentPropertyContainer значение nullptr
2856   Записывает в Stack.MostRecentProperty значение nullptr
2858   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, FText::Format( LOCTEXT("ArrayGetOutofBounds", "Attempted to access index {0} from array {1} of length {2}!"), FText::AsNumber(ArrayIndex), FText::FromString(*ArrayProperty->GetName()), FText::AsNumber(ArrayHelper.Num()) ) );
2867   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
```

<a id="sym-1247715"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2870 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ArrayGetByRef,execArrayGetByRef)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247716"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2872 · function

```
DEFINE_FUNCTION(UObject::execLet)
```

AST · строки 2872–2932

```
2874 Записывает в Stack.MostRecentProperty значение nullptr
2875 Объявляет — FProperty* LocallyKnownProperty = Stack.ReadPropertyUnchecked();
2878 Записывает в Stack.MostRecentProperty значение nullptr
2879 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2880 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2881 Вызывает Stack.Step(Stack.Object, nullptr)
2883 Объявляет — uint8* LocalTempResult = nullptr;
2884 Объявляет — uint8* PreviousPropertyAddress = nullptr;
2885 Объявляет — uint8* LocalPropertyContainer = Stack.MostRecentPropertyContainer;
2887 Если (Stack.MostRecentPropertyAddress == nullptr)
2889   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("LetAccessNone", "Attempted to assign to None"));
2892   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2894   Если (LocallyKnownProperty)
2896     Записывает в LocalTempResult значение (uint8*)UE_VSTACK_ALLOC_ALIGNED(Stack.CachedThreadVirtualStackAllocator, LocallyKnownProperty->GetSize(), LocallyKnownProperty->GetMinAlignment())
2897     Вызывает LocallyKnownProperty->InitializeValue(LocalTempResult)
2898     Записывает в Stack.MostRecentPropertyAddress значение LocalTempResult
2900   Иначе
2902     Записывает в Stack.MostRecentPropertyAddress значение (uint8*)UE_VSTACK_ALLOC(Stack.CachedThreadVirtualStackAllocator, 1024)
2903     Вызывает FMemory::Memzero(Stack.MostRecentPropertyAddress, sizeof(FString))
2906 Иначе
2906   Если (LocallyKnownProperty && LocallyKnownProperty->HasSetter())
2909     Записывает в LocalTempResult значение (uint8*)UE_VSTACK_ALLOC_ALIGNED(Stack.CachedThreadVirtualStackAllocator, LocallyKnownProperty->GetSize(), LocallyKnownProperty->GetMinAlignment())
2910     Вызывает LocallyKnownProperty->InitializeValue(LocalTempResult)
2911     Записывает в PreviousPropertyAddress значение Stack.MostRecentPropertyAddress
2912     Записывает в Stack.MostRecentPropertyAddress значение LocalTempResult
2916 Вызывает Stack.Step(Stack.Object, Stack.MostRecentPropertyAddress)
2918 Если (LocallyKnownProperty)
2921   Если (LocallyKnownProperty->HasSetter() && LocalPropertyContainer)
2923     Вызывает LocallyKnownProperty->SetValue_InContainer(LocalPropertyContainer, LocalTempResult)
2924     Записывает в Stack.MostRecentPropertyAddress значение PreviousPropertyAddress
2927   Если (LocalTempResult)
2929     Вызывает LocallyKnownProperty->DestroyValue(LocalTempResult)
```

<a id="sym-1247717"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2933 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Let,execLet)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247718"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2935 · function

```
DEFINE_FUNCTION(UObject::execLetObj)
```

AST · строки 2935–2979

```
2938 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2939 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2940 Вызывает Stack.Step( Stack.Object, NULL )
2942 Если (Stack.MostRecentPropertyAddress == NULL)
2944   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("LetObjAccessNone", "Accessed None attempting to assign variable on an object"));
2947   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2950 Объявляет — void* ObjAddr = Stack.MostRecentPropertyAddress;
2951 Объявляет — void* PropertyContainer = Stack.MostRecentPropertyContainer;
2952 Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Stack.MostRecentProperty);
2953 Если (ObjectProperty == NULL)
2955   Объявляет — FArrayProperty* ArrayProp = ExactCastField<FArrayProperty>(Stack.MostRecentProperty);
2956   Если (ArrayProp != NULL)
2958     Записывает в ObjectProperty значение CastField<FObjectPropertyBase>(ArrayProp->Inner)
2962 Объявляет — UObject* NewValue = NULL;
2964 Вызывает Stack.Step( Stack.Object, &NewValue )
2966 Если (ObjAddr)
2968   Вызывает checkSlow(ObjectProperty)
2969   Если (ObjectProperty->HasSetter())
2971     Вызывает check(PropertyContainer != nullptr)
2972     Вызывает ObjectProperty->SetValue_InContainer(PropertyContainer, &NewValue)
2974   Иначе
2976     Вызывает ObjectProperty->SetObjectPropertyValue(ObjAddr, NewValue)
```

<a id="sym-1247719"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2980 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LetObj,execLetObj)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247720"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 2982 · function

```
DEFINE_FUNCTION(UObject::execLetWeakObjPtr)
```

AST · строки 2982–3027

```
2985 Записывает в Stack.MostRecentPropertyAddress значение nullptr
2986 Записывает в Stack.MostRecentPropertyContainer значение nullptr
2987 Вызывает Stack.Step( Stack.Object, NULL )
2989 Если (Stack.MostRecentPropertyAddress == NULL)
2991   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("LetWeakObjAccessNone", "Accessed None attempting to assign variable on a weakly referenced object"));
2994   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
2997 Объявляет — void* ObjAddr = Stack.MostRecentPropertyAddress;
2998 Объявляет — void* PropertyContainer = Stack.MostRecentPropertyContainer;
2999 Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Stack.MostRecentProperty);
3000 Если (ObjectProperty == NULL)
3002   Объявляет — FArrayProperty* ArrayProp = ExactCastField<FArrayProperty>(Stack.MostRecentProperty);
3003   Если (ArrayProp != NULL)
3005     Записывает в ObjectProperty значение CastField<FObjectPropertyBase>(ArrayProp->Inner)
3009 Объявляет — UObject* NewValue = NULL;
3011 Вызывает Stack.Step( Stack.Object, &NewValue )
3013 Если (ObjAddr)
3015   Вызывает checkSlow(ObjectProperty)
3016   Если (ObjectProperty->HasSetter())
3018     Вызывает check(PropertyContainer != nullptr)
3019     Объявляет — FWeakObjectPtr NewWeakPtrValue(NewValue);
3020     Вызывает ObjectProperty->SetValue_InContainer(PropertyContainer, &NewWeakPtrValue)
3022   Иначе
3024     Вызывает ObjectProperty->SetObjectPropertyValue(ObjAddr, NewValue)
```

<a id="sym-1247721"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3028 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LetWeakObjPtr,execLetWeakObjPtr)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247722"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3030 · function

```
DEFINE_FUNCTION(UObject::execLetBool)
```

AST · строки 3030–3086

```
3032 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3033 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3034 Записывает в Stack.MostRecentProperty значение nullptr
3037 Вызывает Stack.Step( Stack.Object, NULL )
3052 Объявляет — uint8* BoolAddr = (uint8*)Stack.MostRecentPropertyAddress;
3053 Объявляет — void* PropertyContainer = Stack.MostRecentPropertyContainer;
3054 Объявляет — FBoolProperty* BoolProperty = ExactCastField<FBoolProperty>(Stack.MostRecentProperty);
3055 Если (BoolProperty == NULL)
3057   Объявляет — FArrayProperty* ArrayProp = ExactCastField<FArrayProperty>(Stack.MostRecentProperty);
3058   Если (ArrayProp != NULL)
3060     Записывает в BoolProperty значение ExactCastField<FBoolProperty>(ArrayProp->Inner)
3068 Объявляет — uint8 TempValue = 0;
3069 Вызывает Stack.Step(Stack.Object, &TempValue)
3071 Если (BoolAddr)
3073   Объявляет — const bool NewBoolValue = (TempValue != 0);
3075   Вызывает checkSlow(CastField<FBoolProperty>(BoolProperty))
3076   Если (BoolProperty->HasSetter())
3078     Вызывает check(PropertyContainer != nullptr)
3079     Вызывает BoolProperty->SetValue_InContainer(PropertyContainer, &NewBoolValue)
3081   Иначе
3083     Вызывает BoolProperty->SetPropertyValue(BoolAddr, NewBoolValue)
```

<a id="sym-1247723"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3087 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LetBool,execLetBool)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247724"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3090 · function

```
DEFINE_FUNCTION(UObject::execLetDelegate)
```

AST · строки 3090–3106

```
3093 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3094 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3095 Записывает в Stack.MostRecentProperty значение nullptr
3096 Вызывает Stack.Step( Stack.Object, NULL )
3098 Объявляет — FScriptDelegate* DelegateAddr = (FScriptDelegate*)Stack.MostRecentPropertyAddress;
3099 Объявляет — FScriptDelegate Delegate;
3100 Вызывает Stack.Step( Stack.Object, &Delegate )
3102 Если (DelegateAddr != NULL)
3104   Вызывает DelegateAddr->BindUFunction( Delegate.GetUObject(), Delegate.GetFunctionName() )
```

<a id="sym-1247725"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3107 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LetDelegate,execLetDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247726"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3110 · function

```
DEFINE_FUNCTION(UObject::execLetMulticastDelegate)
```

AST · строки 3110–3127

```
3113 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3114 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3115 Записывает в Stack.MostRecentProperty значение nullptr
3116 Вызывает Stack.Step( Stack.Object, NULL )
3118 Объявляет — FMulticastDelegateProperty* DelegateProp = CastFieldCheckedNullAllowed<FMulticastDelegateProperty>(Stack.MostRecentProperty);
3119 Объявляет — void* DelegateAddr = Stack.MostRecentPropertyAddress;
3120 Объявляет — FMulticastScriptDelegate Delegate;
3121 Вызывает Stack.Step( Stack.Object, &Delegate )
3123 Если (DelegateProp && DelegateAddr)
3125   Вызывает DelegateProp->SetMulticastDelegate(DelegateAddr, MoveTemp(Delegate))
```

<a id="sym-1247727"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3128 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LetMulticastDelegate,execLetMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247728"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3131 · function

```
DEFINE_FUNCTION(UObject::execSelf)
```

AST · строки 3131–3148

```
3134 Если (RESULT_PARAM != nullptr)
3136   Записывает в *(UObject**)RESULT_PARAM значение P_THIS
3140 Иначе
3142   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("AccessSelfAddress", "Attempted to reference 'self' as an addressable property.") );
3146   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
```

<a id="sym-1247729"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3149 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Self,execSelf)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247730"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3151 · function

```
DEFINE_FUNCTION(UObject::execContext)
```

Передаёт управление P_THIS->ProcessContextOpcode с аргументами Stack, RESULT_PARAM, /*bCanFailSilently=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 3151–3154

```
3153 Вызывает P_THIS->ProcessContextOpcode(Stack, RESULT_PARAM, /*bCanFailSilently=*/ false)
```

<a id="sym-1247731"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3155 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Context,execContext)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247732"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3157 · function

```
DEFINE_FUNCTION(UObject::execContext_FailSilent)
```

Передаёт управление P_THIS->ProcessContextOpcode с аргументами Stack, RESULT_PARAM, /*bCanFailSilently=*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 3157–3160

```
3159 Вызывает P_THIS->ProcessContextOpcode(Stack, RESULT_PARAM, /*bCanFailSilently=*/ true)
```

<a id="sym-1247733"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3161 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Context_FailSilent,execContext_FailSilent)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247734"></a>

## UObject::ProcessContextOpcode

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3163 · function

```
void UObject::ProcessContextOpcode(FFrame & Stack,RESULT_DECL,bool bCanFailSilently)
```

AST · строки 3163–3247

```
3165 Записывает в Stack.MostRecentProperty значение NULL
3168 Объявляет — UObject* NewContext = NULL;
3169 Вызывает Stack.Step( this, &NewContext )
3171 Объявляет — uint8* const OriginalCode = Stack.Code;
3172 Объявляет — const bool bValidContext = IsValid(NewContext);
3174 Если (bValidContext)
3176   Обновляет Stack.Code операцией += с sizeof(CodeSkipSizeType) // Code offset for NULL expressions. + sizeof(ScriptPointerType)
3178   Вызывает Stack.Step( NewContext, RESULT_PARAM )
3181 Если (!bValidContext || Stack.bArrayContextFailed)
3183   Если (Stack.bArrayContextFailed)
3185     Записывает в Stack.bArrayContextFailed значение false
3186     Записывает в Stack.Code значение OriginalCode
3189   Если (!bCanFailSilently)
3191     Если (NewContext && !IsValid(NewContext))
3193       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, FText::Format( LOCTEXT("AccessPendingKill", "Attempted to access {0} via property {1}, but {0} is not valid (pending kill or garbage)"), FText::FromString(GetNameSafe(NewContext)), FText::FromString(GetNameSafe(Stack.MostRecentProperty)) ) );
3201       Вызывает FBlueprintCoreDelegates::ThrowScriptException(this, Stack, ExceptionInfo)
3203     Иначе
3203       Если (Stack.MostRecentProperty != NULL)
3205         Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, Stack.MostRecentProperty->GetOwner<UClass>() ? FText::Format( LOCTEXT("AccessNoneUClassContext", "Accessed None trying to read {2} property {0} in {1}"), FText::FromString(Stack.MostRecentProperty->GetName()), FText::FromString(Stack.MostRecentProperty->GetOwner<UClass>()->GetPathName()), FText::FromString(Stack.MostRecentProperty->HasAllPropertyFlags(CPF_Virtual)?"(virtual)":"(real)")) : FText::Format( LOCTEXT("AccessNoneContext", "Accessed None trying to read {1} property {0} in not an UClass"), FText::FromString(Stack.MostRecentProperty->GetName()), FText::FromString(Stack.MostRecentProperty->HasAllPropertyFlags(CPF_Virtual) ? "(virtual)" : "(real)")) );
3218         Вызывает FBlueprintCoreDelegates::ThrowScriptException(this, Stack, ExceptionInfo)
3220       Иначе
3226         Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("AccessNoneNoContext", "Accessed None") );
3230         Вызывает FBlueprintCoreDelegates::ThrowScriptException(this, Stack, ExceptionInfo)
3234   Объявляет — const CodeSkipSizeType wSkip = Stack.ReadCodeSkipCount();
3235   Объявляет — FProperty* RValueProperty = nullptr;
3236   Объявляет — const VariableSizeType bSize = Stack.ReadVariableSize(&RValueProperty);
3237   Обновляет Stack.Code операцией += с wSkip
3238   Записывает в Stack.MostRecentPropertyAddress значение nullptr
3239   Записывает в Stack.MostRecentPropertyContainer значение nullptr
3240   Записывает в Stack.MostRecentProperty значение nullptr
3242   Если (RESULT_PARAM && RValueProperty)
3244     Вызывает RValueProperty->ClearValue(RESULT_PARAM)
```

<a id="sym-1247735"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3249 · function

```
DEFINE_FUNCTION(UObject::execStructMemberContext)
```

AST · строки 3249–3290

```
3252 Объявляет — FProperty* StructProperty = Stack.ReadProperty();
3253 Вызывает checkSlow(StructProperty)
3256 Записывает в Stack.MostRecentProperty значение nullptr
3257 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3258 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3259 Вызывает Stack.Step(Stack.Object, nullptr)
3261 Если (Stack.MostRecentProperty != nullptr)
3264   Записывает в Stack.MostRecentPropertyContainer значение Stack.MostRecentPropertyAddress
3265   Записывает в Stack.MostRecentPropertyAddress значение StructProperty->ContainerPtrToValuePtr<uint8>(Stack.MostRecentPropertyAddress)
3266   Записывает в Stack.MostRecentProperty значение StructProperty
3269   Если (RESULT_PARAM)
3271     Вызывает StructProperty->CopyCompleteValueToScriptVM_InContainer(RESULT_PARAM, Stack.MostRecentPropertyContainer)
3274 Иначе
3277   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, FText::Format( LOCTEXT("AccessNoneStructure", "Accessed None reading structure {0}"), FText::FromString(StructProperty->GetName()) ) );
3284   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
3286   Записывает в Stack.MostRecentPropertyAddress значение nullptr
3287   Записывает в Stack.MostRecentPropertyContainer значение nullptr
3288   Записывает в Stack.MostRecentProperty значение nullptr
```

<a id="sym-1247736"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3291 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_StructMemberContext,execStructMemberContext)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247737"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3293 · function

```
DEFINE_FUNCTION(UObject::execVirtualFunction)
```

AST · строки 3293–3297

```
3296 Вызывает P_THIS->CallFunction( Stack, RESULT_PARAM, P_THIS->FindFunctionChecked(Stack.ReadName()) )
```

<a id="sym-1247738"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3298 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_VirtualFunction,execVirtualFunction)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247739"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3300 · function

```
DEFINE_FUNCTION(UObject::execFinalFunction)
```

AST · строки 3300–3304

```
3303 Вызывает P_THIS->CallFunction( Stack, RESULT_PARAM, (UFunction*)Stack.ReadObject() )
```

<a id="sym-1247740"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3305 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_FinalFunction,execFinalFunction)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247741"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3307 · function

```
DEFINE_FUNCTION(UObject::execLocalVirtualFunction)
```

AST · строки 3307–3311

```
3310 Вызывает ProcessLocalFunction(Context, P_THIS->FindFunctionChecked(Stack.ReadName()), Stack, RESULT_PARAM)
```

<a id="sym-1247742"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3312 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LocalVirtualFunction,execLocalVirtualFunction)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247743"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3314 · function

```
DEFINE_FUNCTION(UObject::execLocalFinalFunction)
```

AST · строки 3314–3318

```
3317 Вызывает ProcessLocalFunction(Context, (UFunction*)Stack.ReadObject(), Stack, RESULT_PARAM)
```

<a id="sym-1247744"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3319 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_LocalFinalFunction,execLocalFinalFunction)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247745"></a>

## FCallDelegateHelper::CallMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3324 · function

```
void FCallDelegateHelper::CallMulticastDelegate(FFrame & Stack)
```

AST · строки 3324–3373

```
3327 Объявляет — UFunction* SignatureFunction = CastChecked<UFunction>(Stack.ReadObject());
3328 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3329 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3330 Записывает в Stack.MostRecentProperty значение nullptr
3331 Вызывает Stack.Step( Stack.Object, nullptr )
3332 Объявляет — FMulticastDelegateProperty* DelegateProp = CastFieldCheckedNullAllowed<FMulticastDelegateProperty>(Stack.MostRecentProperty);
3333 Объявляет — const FMulticastScriptDelegate* DelegateAddr = (DelegateProp ? DelegateProp->GetMulticastDelegate(Stack.MostRecentPropertyAddress) : nullptr);
3336 Объявляет — uint8* Parameters = (uint8*)UE_VSTACK_ALLOC_ALIGNED(Stack.CachedThreadVirtualStackAllocator, SignatureFunction->ParmsSize, SignatureFunction->GetMinAlignment());
3337 Вызывает FMemory::Memzero(Parameters, SignatureFunction->ParmsSize)
3338 Цикл — for (FProperty* Property = (FProperty*)(SignatureFunction->ChildProperties); *Stack.Code != EX_EndFunctionParms; Property = (FProperty*)Property->Next)
3340   Записывает в Stack.MostRecentPropertyAddress значение nullptr
3341   Записывает в Stack.MostRecentPropertyContainer значение nullptr
3342   Если (Property->PropertyFlags & CPF_OutParm)
3344     Вызывает Stack.Step(Stack.Object, NULL)
3345     Если (NULL != Stack.MostRecentPropertyAddress)
3347       Вызывает check(Property->IsInContainer(SignatureFunction->ParmsSize))
3348       Объявляет — uint8* ConstRefCopyParamAddress = Property->ContainerPtrToValuePtr<uint8>(Parameters);
3349       Вызывает Property->CopyCompleteValueToScriptVM(ConstRefCopyParamAddress, Stack.MostRecentPropertyAddress)
3352   Иначе
3354     Объявляет — uint8* Param = Property->ContainerPtrToValuePtr<uint8>(Parameters);
3355     Вызывает checkSlow(Param)
3356     Вызывает Property->InitializeValue_InContainer(Parameters)
3357     Вызывает Stack.Step(Stack.Object, Param)
3360 Операция — Stack.Code++
3363 Если (DelegateAddr)
3365   Вызывает DelegateAddr->ProcessDelegate<UObject>(Parameters)
3369 Цикл — for (FProperty* Destruct = SignatureFunction->DestructorLink; Destruct; Destruct = Destruct->DestructorLinkNext)
3371   Вызывает Destruct->DestroyValue_InContainer(Parameters)
```

<a id="sym-1247746"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3376 · function

```
DEFINE_FUNCTION(UObject::execCallMulticastDelegate)
```

Передаёт управление FCallDelegateHelper::CallMulticastDelegate с аргументами Stack. Сам вызов записан как отдельная инструкция.

AST · строки 3376–3379

```
3378 Вызывает FCallDelegateHelper::CallMulticastDelegate(Stack)
```

<a id="sym-1247747"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3380 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_CallMulticastDelegate,execCallMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247748"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3382 · function

```
DEFINE_FUNCTION(UObject::execAddMulticastDelegate)
```

AST · строки 3382–3400

```
3385 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3386 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3387 Записывает в Stack.MostRecentProperty значение nullptr
3388 Вызывает Stack.Step( Stack.Object, nullptr )
3390 Объявляет — FMulticastDelegateProperty* DelegateProp = CastFieldCheckedNullAllowed<FMulticastDelegateProperty>(Stack.MostRecentProperty);
3391 Объявляет — void* DelegateAddr = Stack.MostRecentPropertyAddress;
3393 Объявляет — FScriptDelegate Delegate;
3394 Вызывает Stack.Step( Stack.Object, &Delegate )
3396 Если (DelegateProp && DelegateAddr)
3398   Вызывает DelegateProp->AddDelegate(MoveTemp(Delegate), nullptr, DelegateAddr)
```

<a id="sym-1247749"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3401 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_AddMulticastDelegate,execAddMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247750"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3403 · function

```
DEFINE_FUNCTION(UObject::execRemoveMulticastDelegate)
```

AST · строки 3403–3421

```
3406 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3407 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3408 Записывает в Stack.MostRecentProperty значение nullptr
3409 Вызывает Stack.Step( Stack.Object, nullptr )
3411 Объявляет — FMulticastDelegateProperty* DelegateProp = CastFieldCheckedNullAllowed<FMulticastDelegateProperty>(Stack.MostRecentProperty);
3412 Объявляет — void* DelegateAddr = Stack.MostRecentPropertyAddress;
3414 Объявляет — FScriptDelegate Delegate;
3415 Вызывает Stack.Step( Stack.Object, &Delegate )
3417 Если (DelegateProp && DelegateAddr)
3419   Вызывает DelegateProp->RemoveDelegate(Delegate, nullptr, DelegateAddr)
```

<a id="sym-1247751"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3422 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_RemoveMulticastDelegate,execRemoveMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247752"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3424 · function

```
DEFINE_FUNCTION(UObject::execClearMulticastDelegate)
```

AST · строки 3424–3439

```
3427 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3428 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3429 Записывает в Stack.MostRecentProperty значение nullptr
3430 Вызывает Stack.Step( Stack.Object, nullptr )
3432 Объявляет — FMulticastDelegateProperty* DelegateProp = CastFieldCheckedNullAllowed<FMulticastDelegateProperty>(Stack.MostRecentProperty);
3433 Объявляет — void* DelegateAddr = Stack.MostRecentPropertyAddress;
3435 Если (DelegateProp && DelegateAddr)
3437   Вызывает DelegateProp->ClearDelegate(nullptr, DelegateAddr)
```

<a id="sym-1247753"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3440 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ClearMulticastDelegate,execClearMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247754"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3442 · function

```
DEFINE_FUNCTION(UObject::execIntConst)
```

AST · строки 3442–3445

```
3444 Записывает в *(int32*)RESULT_PARAM значение Stack.ReadInt<int32>()
```

<a id="sym-1247755"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3446 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_IntConst,execIntConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247756"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3448 · function

```
DEFINE_FUNCTION(UObject::execInt64Const)
```

AST · строки 3448–3451

```
3450 Записывает в *(int64*)RESULT_PARAM значение Stack.ReadInt<int64>()
```

<a id="sym-1247757"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3452 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Int64Const,execInt64Const)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247758"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3454 · function

```
DEFINE_FUNCTION(UObject::execUInt64Const)
```

AST · строки 3454–3457

```
3456 Записывает в *(uint64*)RESULT_PARAM значение Stack.ReadInt<uint64>()
```

<a id="sym-1247759"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3458 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_UInt64Const,execUInt64Const)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247760"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3460 · function

```
DEFINE_FUNCTION(UObject::execSkipOffsetConst)
```

AST · строки 3460–3464

```
3462 Объявляет — CodeSkipSizeType Literal = Stack.ReadCodeSkipCount();
3463 Записывает в *(int32*)RESULT_PARAM значение Literal
```

<a id="sym-1247761"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3465 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SkipOffsetConst,execSkipOffsetConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247762"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3467 · function

```
DEFINE_FUNCTION(UObject::execFloatConst)
```

AST · строки 3467–3470

```
3469 Записывает в *(float*)RESULT_PARAM значение Stack.ReadFloat()
```

<a id="sym-1247763"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3471 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_FloatConst,execFloatConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247764"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3475 · function

```
PGO_LINK_DISABLE_WARNINGS DEFINE_FUNCTION(UObject::execDoubleConst)
```

AST · строки 3475–3478

```
3477 Записывает в *(double*)RESULT_PARAM значение Stack.ReadInt<double>()
```

<a id="sym-1247765"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3479 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_DoubleConst,execDoubleConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247766"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3482 · function

```
PGO_LINK_ENABLE_WARNINGS DEFINE_FUNCTION(UObject::execStringConst)
```

AST · строки 3482–3488

```
3484 Записывает в *(FString*)RESULT_PARAM значение (ANSICHAR*)Stack.Code
3485 Цикл с условием — while( *Stack.Code )
3486   Операция — Stack.Code++
3487 Операция — Stack.Code++
```

<a id="sym-1247767"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3489 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_StringConst,execStringConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247768"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3491 · function

```
DEFINE_FUNCTION(UObject::execUnicodeStringConst)
```

AST · строки 3491–3501

```
3493 Объявляет — FString& ResultStr = *(FString*)RESULT_PARAM;
3494 Записывает в ResultStr значение FString((UCS2CHAR*)Stack.Code)
3496 Цикл с условием — while( *(uint16*)Stack.Code )
3498   Обновляет Stack.Code операцией += с sizeof(uint16)
3500 Обновляет Stack.Code операцией += с sizeof(uint16)
```

<a id="sym-1247769"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3502 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_UnicodeStringConst,execUnicodeStringConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247770"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3504 · function

```
DEFINE_FUNCTION(UObject::execTextConst)
```

AST · строки 3504–3578

```
3507 Объявляет — const EBlueprintTextLiteralType TextLiteralType = (EBlueprintTextLiteralType)*Stack.Code++;
3509 Выбор ветви — switch (TextLiteralType)
3511   Ветка EBlueprintTextLiteralType::Empty
3513     Записывает в *(FText*)RESULT_PARAM значение FText::GetEmpty()
3515     Выходит из ближайшего цикла или switch — break;
3517   Ветка EBlueprintTextLiteralType::LocalizedText
3518   Ветка EBlueprintTextLiteralType::LocalizedTextWithNotes
3520     Объявляет — FString SourceString;
3521     Вызывает Stack.Step(Stack.Object, &SourceString)
3523     Объявляет — FString KeyString;
3524     Вызывает Stack.Step(Stack.Object, &KeyString)
3526     Объявляет — FString Namespace;
3527     Вызывает Stack.Step(Stack.Object, &Namespace)
3529     Объявляет — FString DevNotes;
3530     Если (TextLiteralType == EBlueprintTextLiteralType::LocalizedTextWithNotes)
3532       Вызывает Stack.Step(Stack.Object, &DevNotes)
3534     Ветка препроцессора — #if WITH_EDITORONLY_DATA
3535       Записывает в *(FText*)RESULT_PARAM значение FText::AsLocalizable_Advanced(Namespace, KeyString, MoveTemp(SourceString), DevNotes)
3536       Ветка препроцессора — #else
3537         Записывает в *(FText*)RESULT_PARAM значение FText::AsLocalizable_Advanced(Namespace, KeyString, MoveTemp(SourceString))
3540     Выходит из ближайшего цикла или switch — break;
3542   Ветка EBlueprintTextLiteralType::InvariantText
3544     Объявляет — FString SourceString;
3545     Вызывает Stack.Step(Stack.Object, &SourceString)
3547     Записывает в *(FText*)RESULT_PARAM значение FText::AsCultureInvariant(MoveTemp(SourceString))
3549     Выходит из ближайшего цикла или switch — break;
3551   Ветка EBlueprintTextLiteralType::LiteralString
3553     Объявляет — FString SourceString;
3554     Вызывает Stack.Step(Stack.Object, &SourceString)
3556     Записывает в *(FText*)RESULT_PARAM значение FText::FromString(MoveTemp(SourceString))
3558     Выходит из ближайшего цикла или switch — break;
3560   Ветка EBlueprintTextLiteralType::StringTableEntry
3562     Вызывает Stack.ReadObject()
3564     Объявляет — FString TableIdString;
3565     Вызывает Stack.Step(Stack.Object, &TableIdString)
3567     Объявляет — FString KeyString;
3568     Вызывает Stack.Step(Stack.Object, &KeyString)
3570     Записывает в *(FText*)RESULT_PARAM значение FText::FromStringTable(FName(*TableIdString), KeyString)
3572     Выходит из ближайшего цикла или switch — break;
3574   Ветка default
3575     Вызывает checkf(false, TEXT("Unknown EBlueprintTextLiteralType! Please update UObject::execTextConst to handle this type of text."))
3576     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1247771"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3579 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_TextConst,execTextConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247772"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3581 · function

```
DEFINE_FUNCTION(UObject::execPropertyConst)
```

AST · строки 3581–3584

```
3583 Записывает в *(FProperty**)RESULT_PARAM значение (FProperty*)Stack.ReadPropertyUnchecked()
```

<a id="sym-1247773"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3585 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_PropertyConst,execPropertyConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247774"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3587 · function

```
DEFINE_FUNCTION(UObject::execObjectConst)
```

AST · строки 3587–3590

```
3589 Записывает в *(UObject**)RESULT_PARAM значение (UObject*)Stack.ReadObject()
```

<a id="sym-1247775"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3591 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ObjectConst,execObjectConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247776"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3593 · function

```
DEFINE_FUNCTION(UObject::execSoftObjectConst)
```

AST · строки 3593–3598

```
3595 Объявляет — FString LongPath;
3596 Вызывает Stack.Step(Stack.Object, &LongPath)
3597 Записывает в *(FSoftObjectPtr*)RESULT_PARAM значение FSoftObjectPath(LongPath)
```

<a id="sym-1247777"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3599 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SoftObjectConst,execSoftObjectConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247778"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3601 · function

```
DEFINE_FUNCTION(UObject::execFieldPathConst)
```

AST · строки 3601–3608

```
3603 Объявляет — FString StringPath;
3604 Вызывает Stack.Step(Stack.Object, &StringPath)
3605 Объявляет — FFieldPath FieldPath;
3606 Вызывает FieldPath.Generate(*StringPath)
3607 Записывает в *(FFieldPath*)RESULT_PARAM значение FieldPath
```

<a id="sym-1247779"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3609 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_FieldPathConst,execFieldPathConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247780"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3611 · function

```
DEFINE_FUNCTION(UObject::execInstanceDelegate)
```

AST · строки 3611–3615

```
3613 Объявляет — FName FunctionName = Stack.ReadName();
3614 Вызывает ((FScriptDelegate*)RESULT_PARAM)->BindUFunction( (FunctionName == NAME_None) ? NULL : P_THIS, FunctionName )
```

<a id="sym-1247781"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3616 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_InstanceDelegate,execInstanceDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247782"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3618 · function

```
DEFINE_FUNCTION(UObject::execBindDelegate)
```

AST · строки 3618–3637

```
3620 Объявляет — FName FunctionName = Stack.ReadName();
3623 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3624 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3625 Записывает в Stack.MostRecentProperty значение nullptr
3626 Вызывает Stack.Step( Stack.Object, nullptr )
3628 Объявляет — FScriptDelegate* DelegateAddr = (FScriptDelegate*)Stack.MostRecentPropertyAddress;
3630 Объявляет — UObject* ObjectForDelegate = NULL;
3631 Вызывает Stack.Step(Stack.Object, &ObjectForDelegate)
3633 Если (DelegateAddr)
3635   Вызывает DelegateAddr->BindUFunction(ObjectForDelegate, FunctionName)
```

<a id="sym-1247783"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3638 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_BindDelegate,execBindDelegate)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247784"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3640 · function

```
DEFINE_FUNCTION(UObject::execNameConst)
```

AST · строки 3640–3643

```
3642 Записывает в *(FName*)RESULT_PARAM значение Stack.ReadName()
```

<a id="sym-1247785"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3644 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_NameConst,execNameConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247786"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3646 · function

```
DEFINE_FUNCTION(UObject::execByteConst)
```

AST · строки 3646–3649

```
3648 Записывает в *(uint8*)RESULT_PARAM значение *Stack.Code++
```

<a id="sym-1247787"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3650 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ByteConst,execByteConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247788"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3652 · function

```
DEFINE_FUNCTION(UObject::execRotationConst)
```

AST · строки 3652–3657

```
3654 Записывает в ((FRotator*)RESULT_PARAM)->Pitch значение Stack.ReadDouble()
3655 Записывает в ((FRotator*)RESULT_PARAM)->Yaw значение Stack.ReadDouble()
3656 Записывает в ((FRotator*)RESULT_PARAM)->Roll значение Stack.ReadDouble()
```

<a id="sym-1247789"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3658 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_RotationConst,execRotationConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247790"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3660 · function

```
DEFINE_FUNCTION(UObject::execVectorConst)
```

AST · строки 3660–3665

```
3662 Записывает в ((FVector*)RESULT_PARAM)->X значение Stack.ReadDouble()
3663 Записывает в ((FVector*)RESULT_PARAM)->Y значение Stack.ReadDouble()
3664 Записывает в ((FVector*)RESULT_PARAM)->Z значение Stack.ReadDouble()
```

<a id="sym-1247791"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3666 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_VectorConst,execVectorConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247792"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3668 · function

```
DEFINE_FUNCTION(UObject::execVector3fConst)
```

AST · строки 3668–3673

```
3670 Записывает в ((FVector3f*)RESULT_PARAM)->X значение Stack.ReadFloat()
3671 Записывает в ((FVector3f*)RESULT_PARAM)->Y значение Stack.ReadFloat()
3672 Записывает в ((FVector3f*)RESULT_PARAM)->Z значение Stack.ReadFloat()
```

<a id="sym-1247793"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3674 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Vector3fConst,execVector3fConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247794"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3676 · function

```
DEFINE_FUNCTION(UObject::execTransformConst)
```

AST · строки 3676–3698

```
3679 Объявляет — FQuat TmpRotation;
3680 Записывает в TmpRotation.X значение Stack.ReadDouble()
3681 Записывает в TmpRotation.Y значение Stack.ReadDouble()
3682 Записывает в TmpRotation.Z значение Stack.ReadDouble()
3683 Записывает в TmpRotation.W значение Stack.ReadDouble()
3686 Объявляет — FVector TmpTranslation;
3687 Записывает в TmpTranslation.X значение Stack.ReadDouble()
3688 Записывает в TmpTranslation.Y значение Stack.ReadDouble()
3689 Записывает в TmpTranslation.Z значение Stack.ReadDouble()
3692 Объявляет — FVector TmpScale;
3693 Записывает в TmpScale.X значение Stack.ReadDouble()
3694 Записывает в TmpScale.Y значение Stack.ReadDouble()
3695 Записывает в TmpScale.Z значение Stack.ReadDouble()
3697 Вызывает ((FTransform*)RESULT_PARAM)->SetComponents(TmpRotation, TmpTranslation, TmpScale)
```

<a id="sym-1247795"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3699 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_TransformConst,execTransformConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247796"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3701 · function

```
DEFINE_FUNCTION(UObject::execStructConst)
```

AST · строки 3701–3731

```
3703 Объявляет — UScriptStruct* ScriptStruct = CastChecked<UScriptStruct>(Stack.ReadObject());
3704 Объявляет — int32 SerializedSize = Stack.ReadInt<int32>();
3707 Объявляет — bool bIsEditorOnlyStruct = false;
3709 Цикл — for( FProperty* StructProp = ScriptStruct->PropertyLink; StructProp; StructProp = StructProp->PropertyLinkNext )
3712   Если (StructProp->PropertyFlags & CPF_Transient || (!bIsEditorOnlyStruct && StructProp->PropertyFlags & CPF_EditorOnly))
3714     Переходит к следующей итерации — continue;
3717   Цикл — for (int32 ArrayIter = 0; ArrayIter < StructProp->ArrayDim; ++ArrayIter)
3719     Вызывает Stack.Step(Stack.Object, StructProp->ContainerPtrToValuePtr<uint8>(RESULT_PARAM, ArrayIter))
3723 Если (ScriptStruct->StructFlags & STRUCT_PostScriptConstruct)
3725   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = ScriptStruct->GetCppStructOps();
3726   Вызывает check(TheCppStructOps)
3727   Вызывает TheCppStructOps->PostScriptConstruct(RESULT_PARAM)
3730 Операция — P_FINISH
```

<a id="sym-1247797"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3732 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_StructConst,execStructConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247798"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3734 · function

```
DEFINE_FUNCTION(UObject::execSetArray)
```

AST · строки 3734–3755

```
3737 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3738 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3739 Записывает в Stack.MostRecentProperty значение nullptr
3740 Вызывает Stack.Step( Stack.Object, nullptr )
3742 Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Stack.MostRecentProperty);
3743 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Stack.MostRecentPropertyAddress);
3744 Вызывает ArrayHelper.EmptyValues()
3747 Объявляет — int32 i = 0;
3748 Цикл с условием — while(*Stack.Code != EX_EndArray)
3750   Вызывает ArrayHelper.AddValues(1)
3751   Вызывает Stack.Step(Stack.Object, ArrayHelper.GetRawPtr(i++))
3754 Операция — P_FINISH
```

<a id="sym-1247799"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3756 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SetArray,execSetArray)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247800"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3758 · function

```
DEFINE_FUNCTION(UObject::execSetSet)
```

AST · строки 3758–3789

```
3761 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3762 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3763 Записывает в Stack.MostRecentProperty значение nullptr
3764 Вызывает Stack.Step( Stack.Object, nullptr )
3765 Объявляет — const int32 Num = Stack.ReadInt<int32>();
3767 Объявляет — FSetProperty* SetProperty = CastFieldChecked<FSetProperty>(Stack.MostRecentProperty);
3768 Объявляет — FScriptSetHelper SetHelper(SetProperty, Stack.MostRecentPropertyAddress);
3769 Вызывает SetHelper.EmptyElements(Num)
3771 Если (Num > 0)
3773   Объявляет — FDefaultConstructedPropertyElement TempElement(SetProperty->ElementProp);
3776   Цикл с условием — while (*Stack.Code != EX_EndSet)
3779     Вызывает Stack.Step(Stack.Object, TempElement.GetObjAddress())
3780     Вызывает SetHelper.AddElement(TempElement.GetObjAddress())
3783 Иначе
3785   Вызывает check(*Stack.Code == EX_EndSet)
3788 Операция — P_FINISH
```

<a id="sym-1247801"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3790 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SetSet,execSetSet)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247802"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3792 · function

```
DEFINE_FUNCTION(UObject::execSetMap)
```

AST · строки 3792–3824

```
3795 Записывает в Stack.MostRecentPropertyAddress значение nullptr
3796 Записывает в Stack.MostRecentPropertyContainer значение nullptr
3797 Записывает в Stack.MostRecentProperty значение nullptr
3798 Вызывает Stack.Step( Stack.Object, nullptr )
3799 Объявляет — const int32 Num = Stack.ReadInt<int32>();
3801 Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(Stack.MostRecentProperty);
3802 Объявляет — FScriptMapHelper MapHelper(MapProperty, Stack.MostRecentPropertyAddress);
3803 Вызывает MapHelper.EmptyValues(Num)
3805 Если (Num > 0)
3807   Объявляет — FDefaultConstructedPropertyElement TempKey(MapProperty->KeyProp);
3808   Объявляет — FDefaultConstructedPropertyElement TempValue(MapProperty->ValueProp);
3811   Цикл с условием — while (*Stack.Code != EX_EndMap)
3813     Вызывает Stack.Step(Stack.Object, TempKey.GetObjAddress())
3814     Вызывает Stack.Step(Stack.Object, TempValue.GetObjAddress())
3815     Вызывает MapHelper.AddPair(TempKey.GetObjAddress(), TempValue.GetObjAddress())
3818 Иначе
3820   Вызывает check(*Stack.Code == EX_EndMap)
3823 Операция — P_FINISH
```

<a id="sym-1247803"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3825 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SetMap,execSetMap)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247804"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3827 · function

```
DEFINE_FUNCTION(UObject::execArrayConst)
```

AST · строки 3827–3844

```
3829 Объявляет — FProperty* InnerProperty = CastFieldChecked<FProperty>((FField*)Stack.ReadPropertyUnchecked());
3830 Объявляет — int32 Num = Stack.ReadInt<int32>();
3831 Вызывает check(RESULT_PARAM)
3832 Объявляет — FScriptArrayHelper ArrayHelper = FScriptArrayHelper::CreateHelperFormInnerProperty(InnerProperty, RESULT_PARAM);
3833 Вызывает ArrayHelper.EmptyValues(Num)
3835 Объявляет — int32 i = 0;
3836 Цикл с условием — while (*Stack.Code != EX_EndArrayConst)
3838   Вызывает ArrayHelper.AddValues(1)
3839   Вызывает Stack.Step(Stack.Object, ArrayHelper.GetRawPtr(i++))
3841 Вызывает ensure(i == Num)
3843 Операция — P_FINISH
```

<a id="sym-1247805"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3845 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ArrayConst,execArrayConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247806"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3847 · function

```
DEFINE_FUNCTION(UObject::execSetConst)
```

AST · строки 3847–3864

```
3849 Объявляет — FProperty* InnerProperty = CastFieldChecked<FProperty>((FField*)Stack.ReadPropertyUnchecked());
3850 Объявляет — int32 Num = Stack.ReadInt<int32>();
3851 Вызывает check(RESULT_PARAM)
3853 Объявляет — FScriptSetHelper SetHelper = FScriptSetHelper::CreateHelperFormElementProperty(InnerProperty, RESULT_PARAM);
3854 Вызывает SetHelper.EmptyElements(Num)
3856 Цикл с условием — while (*Stack.Code != EX_EndSetConst)
3858   Объявляет — int32 Index = SetHelper.AddDefaultValue_Invalid_NeedsRehash();
3859   Вызывает Stack.Step(Stack.Object, SetHelper.GetElementPtr(Index))
3861 Вызывает SetHelper.Rehash()
3863 Операция — P_FINISH
```

<a id="sym-1247807"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3865 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_SetConst,execSetConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247808"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3867 · function

```
DEFINE_FUNCTION(UObject::execMapConst)
```

AST · строки 3867–3886

```
3869 Объявляет — FProperty* KeyProperty = CastFieldChecked<FProperty>((FField*)Stack.ReadPropertyUnchecked());
3870 Объявляет — FProperty* ValProperty = CastFieldChecked<FProperty>((FField*)Stack.ReadPropertyUnchecked());
3871 Объявляет — int32 Num = Stack.ReadInt<int32>();
3872 Вызывает check(RESULT_PARAM)
3874 Объявляет — FScriptMapHelper MapHelper = FScriptMapHelper::CreateHelperFormInnerProperties(KeyProperty, ValProperty, RESULT_PARAM);
3875 Вызывает MapHelper.EmptyValues(Num)
3877 Цикл с условием — while (*Stack.Code != EX_EndMapConst)
3879   Объявляет — int32 Index = MapHelper.AddDefaultValue_Invalid_NeedsRehash();
3880   Вызывает Stack.Step(Stack.Object, MapHelper.GetKeyPtr(Index))
3881   Вызывает Stack.Step(Stack.Object, MapHelper.GetValuePtr(Index))
3883 Вызывает MapHelper.Rehash()
3885 Операция — P_FINISH
```

<a id="sym-1247809"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3887 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_MapConst,execMapConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247810"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3889 · function

```
DEFINE_FUNCTION(UObject::execBitFieldConst)
```

AST · строки 3889–3897

```
3891 Объявляет — FBoolProperty* BitProperty = CastFieldChecked<FBoolProperty>((FField*)Stack.ReadPropertyUnchecked());
3892 Объявляет — uint8 ByteValue = Stack.Read<uint8>();
3895 Вызывает checkSlow(ByteValue == 0 || ByteValue == 1)
3896 Вызывает BitProperty->SetPropertyValue(RESULT_PARAM, (bool)ByteValue)
```

<a id="sym-1247811"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3898 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_BitFieldConst,execBitFieldConst)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247812"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3900 · function

```
DEFINE_FUNCTION(UObject::execIntZero)
```

AST · строки 3900–3903

```
3902 Записывает в *(int32*)RESULT_PARAM значение 0
```

<a id="sym-1247813"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3904 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_IntZero,execIntZero)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247814"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3906 · function

```
DEFINE_FUNCTION(UObject::execIntOne)
```

AST · строки 3906–3909

```
3908 Записывает в *(int32*)RESULT_PARAM значение 1
```

<a id="sym-1247815"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3910 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_IntOne,execIntOne)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247816"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3912 · function

```
DEFINE_FUNCTION(UObject::execTrue)
```

AST · строки 3912–3915

```
3914 Записывает в *(bool*)RESULT_PARAM значение true
```

<a id="sym-1247817"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3916 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_True,execTrue)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247818"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3918 · function

```
DEFINE_FUNCTION(UObject::execFalse)
```

AST · строки 3918–3921

```
3920 Записывает в *(bool*)RESULT_PARAM значение false
```

<a id="sym-1247819"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3922 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_False,execFalse)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247820"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3924 · function

```
DEFINE_FUNCTION(UObject::execNoObject)
```

AST · строки 3924–3927

```
3926 Записывает в *(UObject**)RESULT_PARAM значение NULL
```

<a id="sym-1247821"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3928 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_NoObject,execNoObject)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247822"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3930 · function

```
DEFINE_FUNCTION(UObject::execNullInterface)
```

AST · строки 3930–3934

```
3932 Объявляет — FScriptInterface& InterfaceValue = *(FScriptInterface*)RESULT_PARAM;
3933 Вызывает InterfaceValue.SetObject(nullptr)
```

<a id="sym-1247823"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3935 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_NoInterface,execNullInterface)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247824"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3937 · function

```
DEFINE_FUNCTION(UObject::execIntConstByte)
```

AST · строки 3937–3940

```
3939 Записывает в *(int32*)RESULT_PARAM значение *Stack.Code++
```

<a id="sym-1247825"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3941 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_IntConstByte,execIntConstByte)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247826"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3944 · function

```
DEFINE_FUNCTION(UObject::execDynamicCast)
```

AST · строки 3944–3988

```
3947 Объявляет — UClass* ClassPtr = (UClass *)Stack.ReadObject();
3950 Объявляет — UObject* Castee = NULL;
3951 Вызывает Stack.Step( Stack.Object, &Castee )
3953 Записывает в *(UObject**)RESULT_PARAM значение NULL
3955 Если (ClassPtr)
3958   Если ( Castee == NULL )
3960     Если (ClassPtr->HasAnyClassFlags(CLASS_Interface) )
3962       Вызывает ((FScriptInterface*)RESULT_PARAM)->SetObject(NULL)
3964     Иначе
3966       Записывает в *(UObject**)RESULT_PARAM значение NULL
3968     Завершает вызов без значения
3973   Если (ClassPtr->HasAnyClassFlags(CLASS_Interface) )
3975     Если ( Castee->GetClass()->ImplementsInterface(ClassPtr) )
3978       Вызывает ((FScriptInterface*)RESULT_PARAM)->SetObject(Castee)
3979       Вызывает ((FScriptInterface*)RESULT_PARAM)->SetInterface(Castee->GetInterfaceAddress(ClassPtr))
3983   Иначе
3983     Если ( Castee->IsA(ClassPtr) )
3985       Записывает в *(UObject**)RESULT_PARAM значение Castee
```

<a id="sym-1247827"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3989 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_DynamicCast,execDynamicCast)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247828"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 3991 · function

```
DEFINE_FUNCTION(UObject::execMetaCast)
```

AST · строки 3991–4000

```
3993 Объявляет — UClass* MetaClass = (UClass*)Stack.ReadObject();
3996 Объявляет — UObject* Castee = nullptr;
3997 Вызывает Stack.Step( Stack.Object, &Castee )
3998 Объявляет — UClass* CasteeClass = dynamic_cast<UClass*>(Castee);
3999 Записывает в *(UObject**)RESULT_PARAM значение (CasteeClass && CasteeClass->IsChildOf(MetaClass)) ? Castee : nullptr
```

<a id="sym-1247829"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4001 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_MetaCast,execMetaCast)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247830"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4003 · function

```
DEFINE_FUNCTION(UObject::execCast)
```

AST · строки 4003–4007

```
4005 Объявляет — int32 B = *(Stack.Code)++;
4006 Вызывает (*GCasts[B])( Stack.Object, Stack, RESULT_PARAM )
```

<a id="sym-1247831"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4008 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_Cast,execCast)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247832"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4010 · function

```
DEFINE_FUNCTION(UObject::execInterfaceCast)
```

AST · строки 4010–4013

```
4012 Вызывает (*GCasts[CST_ObjectToInterface])(Stack.Object, Stack, RESULT_PARAM)
```

<a id="sym-1247833"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4014 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_ObjToInterfaceCast,execInterfaceCast)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247834"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4016 · function

```
DEFINE_FUNCTION(UObject::execDoubleToFloatCast)
```

AST · строки 4016–4029

```
4018 Если (Stack.StepAndCheckMostRecentProperty(Stack.Object, nullptr))
4020   Объявляет — const double* Source = reinterpret_cast<const double*>(Stack.MostRecentPropertyAddress);
4021   Объявляет — float* Destination = reinterpret_cast<float*>(RESULT_PARAM);
4023   Записывает в *Destination значение static_cast<float>(*Source)
4025 Иначе
4027   Вызывает UE_LOGF(LogScript, Verbose, "Cast failed: recent properties were null!")
```

<a id="sym-1247835"></a>

## IMPLEMENT_CAST_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4030 · function

```
IMPLEMENT_CAST_FUNCTION(CST_DoubleToFloat,execDoubleToFloatCast)
```

Границы Ctags · строки 4030–4045

```
4034 Если (Stack.StepAndCheckMostRecentProperty(Stack.Object, nullptr))
4036   Объявляет — const float* Source = reinterpret_cast<const float*>(Stack.MostRecentPropertyAddress);
4037   Объявляет — double* Destination = reinterpret_cast<double*>(RESULT_PARAM);
4039   Записывает в *Destination значение *Source
4041 Иначе
4043   Вызывает UE_LOGF(LogScript, Verbose, "Cast failed: recent properties were null!")
```

<a id="sym-1247836"></a>

## IMPLEMENT_CAST_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4046 · function

```
IMPLEMENT_CAST_FUNCTION(CST_FloatToDouble,execFloatToDoubleCast)
```

Границы Ctags · строки 4046–4053

```
4050 Объявляет — UObject* Obj=NULL;
4051 Вызывает Stack.Step( Stack.Object, &Obj )
4052 Записывает в *(bool*)RESULT_PARAM значение Obj != NULL
```

<a id="sym-1247837"></a>

## IMPLEMENT_CAST_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4054 · prototype

```
IMPLEMENT_CAST_FUNCTION(CST_ObjectToBool,execObjectToBool)
```

[Одноимённые определения макроса](macros.md#macro-630)

<a id="sym-1247838"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4056 · function

```
DEFINE_FUNCTION(UObject::execInterfaceToBool)
```

AST · строки 4056–4061

```
4058 Объявляет — FScriptInterface Interface;
4059 Вызывает Stack.Step( Stack.Object, &Interface)
4060 Записывает в *(bool*)RESULT_PARAM значение (Interface.GetObject() != NULL)
```

<a id="sym-1247839"></a>

## IMPLEMENT_CAST_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4062 · prototype

```
IMPLEMENT_CAST_FUNCTION(CST_InterfaceToBool,execInterfaceToBool)
```

[Одноимённые определения макроса](macros.md#macro-630)

<a id="sym-1247840"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4064 · function

```
DEFINE_FUNCTION(UObject::execObjectToInterface)
```

AST · строки 4064–4087

```
4066 Объявляет — FScriptInterface& InterfaceValue = *(FScriptInterface*)RESULT_PARAM;
4069 Объявляет — UClass* InterfaceClass = dynamic_cast<UClass*>(Stack.ReadObject());
4070 Вызывает checkSlow(InterfaceClass != NULL)
4073 Объявляет — UObject* ObjectValue = NULL;
4074 Вызывает Stack.Step( Stack.Object, &ObjectValue )
4076 Если ( ObjectValue && ObjectValue->GetClass()->ImplementsInterface(InterfaceClass) )
4078   Вызывает InterfaceValue.SetObject(ObjectValue)
4080   Объявляет — void* IAddress = ObjectValue->GetInterfaceAddress(InterfaceClass);
4081   Вызывает InterfaceValue.SetInterface(IAddress)
4083 Иначе
4085   Вызывает InterfaceValue.SetObject(NULL)
```

<a id="sym-1247841"></a>

## IMPLEMENT_CAST_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4088 · prototype

```
IMPLEMENT_CAST_FUNCTION(CST_ObjectToInterface,execObjectToInterface)
```

[Одноимённые определения макроса](macros.md#macro-630)

<a id="sym-1247842"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4090 · function

```
DEFINE_FUNCTION(UObject::execInterfaceToInterface)
```

AST · строки 4090–4115

```
4092 Объявляет — FScriptInterface& CastResult = *(FScriptInterface*)RESULT_PARAM;
4095 Объявляет — UClass* ClassToCastTo = dynamic_cast<UClass*>(Stack.ReadObject());
4096 Вызывает checkSlow(ClassToCastTo != NULL)
4097 Вызывает checkSlow(ClassToCastTo->HasAnyClassFlags(CLASS_Interface))
4100 Объявляет — FScriptInterface InterfaceInput;
4101 Вызывает Stack.Step(Stack.Object, &InterfaceInput)
4103 Объявляет — UObject* ObjectWithInterface = InterfaceInput.GetObjectRef();
4104 Если ((ObjectWithInterface != NULL) && ObjectWithInterface->GetClass()->ImplementsInterface(ClassToCastTo))
4106   Вызывает CastResult.SetObject(ObjectWithInterface)
4108   Объявляет — void* IAddress = ObjectWithInterface->GetInterfaceAddress(ClassToCastTo);
4109   Вызывает CastResult.SetInterface(IAddress)
4111 Иначе
4113   Вызывает CastResult.SetObject(NULL)
```

<a id="sym-1247843"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4116 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_CrossInterfaceCast,execInterfaceToInterface)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247844"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4118 · function

```
DEFINE_FUNCTION(UObject::execInterfaceToObject)
```

AST · строки 4118–4137

```
4121 Объявляет — UClass* ObjClassToCastTo = dynamic_cast<UClass*>(Stack.ReadObject());
4122 Вызывает checkSlow(ObjClassToCastTo != nullptr)
4125 Объявляет — FScriptInterface InterfaceInput;
4126 Вызывает Stack.Step(Stack.Object, &InterfaceInput)
4128 Объявляет — UObject* InputObjWithInterface = InterfaceInput.GetObjectRef();
4129 Если (InputObjWithInterface && InputObjWithInterface->IsA(ObjClassToCastTo))
4131   Записывает в *(UObject**)RESULT_PARAM значение InputObjWithInterface
4133 Иначе
4135   Записывает в *(UObject**)RESULT_PARAM значение nullptr
```

<a id="sym-1247845"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4138 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_InterfaceToObjCast,execInterfaceToObject)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247846"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4140 · function

```
DEFINE_FUNCTION(UObject::execAutoRtfmTransact)
```

AST с фрагментами · строки 4140–4221

```
4142 Объявляет — int32 TransactionId = Stack.ReadInt<int32>();
4143 Объявляет — CodeSkipSizeType JumpOffset = Stack.ReadCodeSkipCount();
4145 Объявляет — uint8* JumpTarget = &Stack.Node->Script[JumpOffset];
4149 Объявляет — bool bAbortParentOnCommit = false;
4152 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&]() { bool bKeepRunning = true; for (int i = 0; bKeepRunning; i++) { if(*Stack.Code == EX_AutoRtfmStopTransact) { Stack.Code++; int32 Value = Stack.ReadInt<int32>(); EAutoRtfmStopTransactMode Mode = Stack.Read<EAutoRtfmStopTransactMode>(); if (TransactionId == Value) { switch(Mode) { case EAutoRtfmStopTransactMode::GracefulExit: // gracefully terminate this transaction bKeepRunning = false; break; case EAutoRtfmStopTransactMode::AbortingExit: // abort this transaction AutoRTFM::AbortTransaction(); break; case EAutoRtfmStopTransactMode::AbortingExitAndAbortParent: // abort this transaction and also abort the parent UE_AUTORTFM_OPEN{ bAbortParentOnCommit = true; }; AutoRTFM::AbortTransaction(); break; } } } else { Stack.Step(Stack.Object, RESULT_PARAM); } } });
4192 Операция — P_NATIVE_BEGIN
4194 Если (UNLIKELY(Result == AutoRTFM::ETransactionResult::AbortedByLanguage))
4196   Объявляет — FBlueprintExceptionInfo AbortedByLanguage( EBlueprintExceptionType::FatalError, LOCTEXT("AbortedByLanguage", "AutoRTFM aborted because of unhandled constructs in the code (atomics, unhandled function calls, etc)") );
4201   Вызывает FBlueprintCoreDelegates::ThrowScriptException(Context, Stack, AbortedByLanguage)
4203   Если (AutoRTFM::IsTransactional())
4205     Вызывает AutoRTFM::CascadingAbortTransaction()
4209 Если (Result != AutoRTFM::ETransactionResult::Committed)
4212   Записывает в Stack.Code значение JumpTarget
4215 Если (bAbortParentOnCommit)
4217   Вызывает AutoRTFM::AbortTransaction()
4220 Операция — P_NATIVE_END
```

<a id="sym-1247847"></a>

## DEFINE_FUNCTION::__anonb284b8900702

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4153 · function

```
DEFINE_FUNCTION::__anonb284b8900702()
```

Лямбда AST с фрагментами · строки 4153–4190

```
4152 Захват лямбды — [&]
4154 Объявляет — bool bKeepRunning = true;
4155 Цикл — for (int i = 0; bKeepRunning; i++)
4157   Если (*Stack.Code == EX_AutoRtfmStopTransact)
4159     Операция — Stack.Code++
4160     Объявляет — int32 Value = Stack.ReadInt<int32>();
4161     Объявляет — EAutoRtfmStopTransactMode Mode = Stack.Read<EAutoRtfmStopTransactMode>();
4163     Если (TransactionId == Value)
4165       Выбор ветви — switch(Mode)
4167         Ветка EAutoRtfmStopTransactMode::GracefulExit
4169           Записывает в bKeepRunning значение false
4170           Выходит из ближайшего цикла или switch — break;
4172         Ветка EAutoRtfmStopTransactMode::AbortingExit
4174           Вызывает AutoRTFM::AbortTransaction()
4175           Выходит из ближайшего цикла или switch — break;
4177         Ветка EAutoRtfmStopTransactMode::AbortingExitAndAbortParent
4179           Операция — UE_AUTORTFM_OPEN{ bAbortParentOnCommit = true; }
4180           Вызывает AutoRTFM::AbortTransaction()
4181           Выходит из ближайшего цикла или switch — break;
4185   Иначе
4187     Вызывает Stack.Step(Stack.Object, RESULT_PARAM)
```

<a id="sym-1247848"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4222 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_AutoRtfmTransact,execAutoRtfmTransact)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247849"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4224 · function

```
DEFINE_FUNCTION(UObject::execAutoRtfmStopTransact)
```

AST · строки 4224–4232

```
4226 Вызывает Stack.ReadInt<int32>()
4227 Вызывает Stack.Read<EAutoRtfmStopTransactMode>()
```

<a id="sym-1247850"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4233 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_AutoRtfmStopTransact,execAutoRtfmStopTransact)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247851"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4235 · function

```
DEFINE_FUNCTION(UObject::execAutoRtfmAbortIfNot)
```

AST · строки 4235–4247

```
4238 Объявляет — uint8 TempValue = 0;
4239 Вызывает Stack.Step(Stack.Object, &TempValue)
4240 Объявляет — const bool NewBoolValue = (TempValue != 0);
4243 Если (!NewBoolValue)
4245   Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1247852"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4248 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_AutoRtfmAbortIfNot,execAutoRtfmAbortIfNot)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247853"></a>

## DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4250 · function

```
DEFINE_FUNCTION(UObject::execAutoRtfmAbort)
```

Передаёт управление AutoRTFM::AbortTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4250–4253

```
4252 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1247854"></a>

## IMPLEMENT_VM_FUNCTION

Source/Runtime/CoreUObject/Private/UObject/ScriptCore.cpp, строка 4254 · prototype

```
IMPLEMENT_VM_FUNCTION(EX_AutoRtfmAbort,execAutoRtfmAbort)
```

[Одноимённые определения макроса](macros.md#macro-682)

<a id="sym-1247855"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/ScriptStackTracker.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogScriptStackTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1247856"></a>

## FScriptStackTracker::CaptureStackTrace

Source/Runtime/CoreUObject/Private/UObject/ScriptStackTracker.cpp, строка 15 · function

```
void FScriptStackTracker::CaptureStackTrace(const FFrame * StackFrame,int32 EntriesToIgnore)
```

AST · строки 15–48

```
18 Если ( !bAvoidCapturing && bIsEnabled )
21   Записывает в bAvoidCapturing значение true
25   Объявляет — FString StackTrace = StackFrame->GetStackTrace();
26   Объявляет — uint32 CRC = FCrc::MemCrc_DEPRECATED( *StackTrace, StackTrace.Len() );
29   Объявляет — int32* IndexPtr = CRCToCallStackIndexMap.Find( CRC );
30   Если ( IndexPtr )
33     Операция — CallStacks[*IndexPtr].StackCount++
36   Иначе
38     Объявляет — FCallStack NewCallStack;
39     Записывает в NewCallStack.StackCount значение 1
40     Записывает в NewCallStack.StackTrace значение StackTrace
41     Объявляет — int32 Index = CallStacks.Add(NewCallStack);
42     Вызывает CRCToCallStackIndexMap.Add( CRC, Index )
46   Записывает в bAvoidCapturing значение false
```

<a id="sym-1247857"></a>

## FScriptStackTracker::DumpStackTraces

Source/Runtime/CoreUObject/Private/UObject/ScriptStackTracker.cpp, строка 53 · function

```
void FScriptStackTracker::DumpStackTraces(int32 StackThreshold,FOutputDevice & Ar)
```

AST с фрагментами · строки 53–112

```
56 Вызывает check( !bAvoidCapturing )
57 Записывает в bAvoidCapturing значение true
60 Объявляет — TArray<FCallStack> SortedCallStacks = CallStacks;
62 Операция — struct FCompareStackCount { FORCEINLINE bool operator()( const FCallStack& A, const FCallStack& B ) const { return B.StackCount < A.StackCount; } }
67 Вызывает SortedCallStacks.Sort( FCompareStackCount() )
70 Объявляет — uint64 TotalStackCount = 0;
71 Цикл — for( int32 CallStackIndex=0; CallStackIndex<SortedCallStacks.Num(); CallStackIndex++ )
73   Объявляет — const FCallStack& CallStack = SortedCallStacks[CallStackIndex];
74   Обновляет TotalStackCount операцией += с CallStack.StackCount
78 Объявляет — uint64 FramesCaptured = 0;
79 Если ( bIsEnabled )
81   Записывает в FramesCaptured значение GFrameCounter - StartFrameCounter
83 Иначе
85   Записывает в FramesCaptured значение StopFrameCounter - StartFrameCounter
89 Вызывает Ar.Logf(TEXT("Captured %i unique callstacks totalling %" UINT64_FMT " function calls over %" UINT64_FMT " frames, averaging %5.2f calls/frame"), SortedCallStacks.Num(), TotalStackCount, FramesCaptured, (float)TotalStackCount / (float)FramesCaptured)
93 Цикл — for( int32 CallStackIndex=0; CallStackIndex<SortedCallStacks.Num(); CallStackIndex++ )
95   Объявляет — const FCallStack& CallStack = SortedCallStacks[CallStackIndex];
98   Если ( CallStack.StackCount > StackThreshold )
101     Объявляет — FString CallStackString = FString::FromInt((int32)CallStack.StackCount);
102     Обновляет CallStackString операцией += с LINE_TERMINATOR
103     Обновляет CallStackString операцией += с CallStack.StackTrace
106     Вызывает Ar.Logf(TEXT(",%s"),*CallStackString)
111 Записывает в bAvoidCapturing значение false
```

<a id="sym-1247858"></a>

## FScriptStackTracker::DumpStackTraces::FCompareStackCount::operator ()

Source/Runtime/CoreUObject/Private/UObject/ScriptStackTracker.cpp, строка 64 · function

```
bool FScriptStackTracker::DumpStackTraces::FCompareStackCount::operator ()(const FCallStack & A,const FCallStack & B) const
```

Результат определяет оператор < для левого операнда B.StackCount и правого операнда A.StackCount.

AST · строки 64–64

```
64 Возвращает B.StackCount < A.StackCount
```

<a id="sym-1247859"></a>

## FScriptStackTracker::ResetTracking

Source/Runtime/CoreUObject/Private/UObject/ScriptStackTracker.cpp, строка 115 · function

```
void FScriptStackTracker::ResetTracking()
```

AST · строки 115–124

```
117 Вызывает check(!bAvoidCapturing)
118 Вызывает CRCToCallStackIndexMap.Empty()
119 Вызывает CallStacks.Empty()
122 Записывает в StartFrameCounter значение GFrameCounter
123 Записывает в StopFrameCounter значение GFrameCounter
```

<a id="sym-1247860"></a>

## FScriptStackTracker::ToggleTracking

Source/Runtime/CoreUObject/Private/UObject/ScriptStackTracker.cpp, строка 127 · function

```
void FScriptStackTracker::ToggleTracking()
```

AST · строки 127–142

```
129 Записывает в bIsEnabled значение !bIsEnabled
131 Если ( bIsEnabled )
133   Вызывает UE_LOGF(LogScriptStackTracker, Log, "Script stack tracking is now enabled.")
134   Записывает в StartFrameCounter значение GFrameCounter
137 Иначе
139   Записывает в StopFrameCounter значение GFrameCounter
140   Вызывает UE_LOGF(LogScriptStackTracker, Log, "Script stack tracking is now disabled.")
```

<a id="sym-1247861"></a>

## UE::FScriptTimeLimiter::Get

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 8 · function

```
UE::FScriptTimeLimiter & UE::FScriptTimeLimiter::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — thread_local FScriptTimeLimiter TimeLimiterSingleton;
11 Возвращает TimeLimiterSingleton
```

<a id="sym-1247862"></a>

## UE::FScriptTimeLimiter::StartTimer

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 14 · function

```
void UE::FScriptTimeLimiter::StartTimer()
```

Границы Ctags · строки 14–36

```
16 Вызывает check(IsInGameThread())
18 Если (NestingDepth == 0)
20   Записывает в StartingTime значение FPlatformTime::Seconds()
21   Записывает в TotalOverheadTime значение 0.0
23   Ветка препроцессора — #if WITH_VERSE_BPVM
24     Вызывает VerseHangDetection::InstallOverheadTracking( /* OnOverheadBegin */ nullptr, /* OnOverheadEnd */ [this](double Duration) { // Adjust overhead time based on time spent in this overhead scope. AddOverheadTime(Duration); } )
35 Операция — NestingDepth++
```

<a id="sym-1247863"></a>

## UE::FScriptTimeLimiter::StartTimer::__anon0e701c2c0102

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 27 · function

```
UE::FScriptTimeLimiter::StartTimer::__anon0e701c2c0102(double Duration)
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [this]
29 Вызывает AddOverheadTime(Duration)
```

<a id="sym-1247864"></a>

## UE::FScriptTimeLimiter::StopTimer

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 38 · function

```
void UE::FScriptTimeLimiter::StopTimer()
```

Границы Ctags · строки 38–54

```
40 Вызывает check(IsInGameThread())
42 Операция — NestingDepth--
43 Вызывает check(NestingDepth >= 0)
45 Если (NestingDepth == 0)
47   Ветка препроцессора — #if WITH_VERSE_BPVM
48     Вызывает VerseHangDetection::UninstallOverheadTracking()
51   Записывает в StartingTime значение 0.0
52   Записывает в TotalOverheadTime значение 0.0
```

<a id="sym-1247865"></a>

## UE::FScriptTimeLimiter::AddOverheadTime

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 56 · function

```
void UE::FScriptTimeLimiter::AddOverheadTime(double Duration)
```

Границы Ctags · строки 56–59

```
58 Обновляет TotalOverheadTime операцией += с Duration
```

<a id="sym-1247866"></a>

## UE::FScriptTimeLimiter::HasExceededTimeLimit

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 61 · function

```
bool UE::FScriptTimeLimiter::HasExceededTimeLimit()
```

Границы Ctags · строки 61–65

```
64 Возвращает HasExceededTimeLimit(VerseHangDetection::VerseHangThreshold())
```

<a id="sym-1247867"></a>

## UE::FScriptTimeLimiter::HasExceededTimeLimit

Source/Runtime/CoreUObject/Private/UObject/ScriptTimeLimiter.cpp, строка 67 · function

```
bool UE::FScriptTimeLimiter::HasExceededTimeLimit(double TimeLimit)
```

Границы Ctags · строки 67–74

```
70 Объявляет — const double AdjustedTimeLimit = VerseHangDetection::ShouldExcludeOverhead() ? TimeLimit + TotalOverheadTime : TimeLimit;
73 Возвращает VerseHangDetection::IsComputationLimitExceeded(StartingTime, AdjustedTimeLimit)
```

<a id="sym-1247868"></a>

## FSoftObjectPath::ConstructFromAssetPathAndSubpath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 44 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromAssetPathAndSubpath(FTopLevelAssetPath InAssetPath,TStringOverload<FWideString> InSubPathString)
```

AST · строки 44–47

```
46 Возвращает FSoftObjectPath(InAssetPath, FUtf8String(InSubPathString.MoveTemp()))
```

<a id="sym-1247869"></a>

## FSoftObjectPath::ConstructFromAssetPathAndSubpath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 49 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromAssetPathAndSubpath(FTopLevelAssetPath InAssetPath,TStringOverload<FUtf8String> InSubPathString)
```

AST · строки 49–52

```
51 Возвращает FSoftObjectPath(InAssetPath, InSubPathString.MoveTemp())
```

<a id="sym-1247870"></a>

## FSoftObjectPath::ConstructFromAssetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 54 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath InAssetPath)
```

Возвращает результат FSoftObjectPath с аргументами InAssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FSoftObjectPath(InAssetPath)
```

<a id="sym-1247871"></a>

## FSoftObjectPath::ConstructFromStringPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 59 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromStringPath(FString && InPath)
```

AST · строки 59–64

```
61 Объявляет — FSoftObjectPath Tmp;
62 Вызывает Tmp.SetPath(FStringView(InPath))
63 Возвращает Tmp
```

<a id="sym-1247872"></a>

## FSoftObjectPath::ConstructFromStringPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 66 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromStringPath(FStringView InPath)
```

AST · строки 66–71

```
68 Объявляет — FSoftObjectPath Tmp;
69 Вызывает Tmp.SetPath(InPath)
70 Возвращает Tmp
```

<a id="sym-1247873"></a>

## FSoftObjectPath::ConstructFromStringPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 73 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromStringPath(FUtf8StringView InPath)
```

AST · строки 73–78

```
75 Объявляет — FSoftObjectPath Tmp;
76 Вызывает Tmp.SetPath(InPath)
77 Возвращает Tmp
```

<a id="sym-1247874"></a>

## FSoftObjectPath::ConstructFromObject

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 80 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromObject(const FObjectPtr & InObject)
```

Возвращает результат FSoftObjectPath с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FSoftObjectPath(InObject)
```

<a id="sym-1247875"></a>

## FSoftObjectPath::ConstructFromObject

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 85 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromObject(const UObject * InObject)
```

Возвращает результат FSoftObjectPath с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FSoftObjectPath(InObject)
```

<a id="sym-1247876"></a>

## FSoftObjectPath::ToString

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 91 · function

```
FString FSoftObjectPath::ToString() const
```

AST · строки 91–102

```
94 Если (SubPathString.IsEmpty())
96   Возвращает GetAssetPathString()
99 Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
100 Операция — Builder << AssetPath << SUBOBJECT_DELIMITER_CHAR << SubPathString
101 Возвращает Builder.ToString()
```

<a id="sym-1247877"></a>

## FSoftObjectPath::ToString

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 104 · function

```
void FSoftObjectPath::ToString(FStringBuilderBase & Builder) const
```

Передаёт управление AppendString с аргументами Builder. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает AppendString(Builder)
```

<a id="sym-1247878"></a>

## FSoftObjectPath::ToString

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 109 · function

```
void FSoftObjectPath::ToString(FUtf8StringBuilderBase & Builder) const
```

Передаёт управление AppendString с аргументами Builder. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает AppendString(Builder)
```

<a id="sym-1247879"></a>

## FSoftObjectPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 114 · function

```
void FSoftObjectPath::AppendString(FStringBuilderBase & Builder) const
```

AST · строки 114–126

```
116 Если (AssetPath.IsNull())
118   Завершает вызов без значения
121 Операция — Builder << AssetPath
122 Если (SubPathString.Len() > 0)
124   Операция — Builder << SUBOBJECT_DELIMITER_CHAR << SubPathString
```

<a id="sym-1247880"></a>

## FSoftObjectPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 128 · function

```
void FSoftObjectPath::AppendString(FUtf8StringBuilderBase & Builder) const
```

AST · строки 128–140

```
130 Если (AssetPath.IsNull())
132   Завершает вызов без значения
135 Операция — Builder << AssetPath
136 Если (SubPathString.Len() > 0)
138   Операция — Builder << SUBOBJECT_DELIMITER_CHAR_ANSI << SubPathString
```

<a id="sym-1247881"></a>

## FSoftObjectPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 142 · function

```
void FSoftObjectPath::AppendString(FString & Builder) const
```

AST · строки 142–155

```
144 Если (AssetPath.IsNull())
146   Завершает вызов без значения
149 Вызывает AssetPath.AppendString(Builder)
150 Если (SubPathString.Len() > 0)
152   Обновляет Builder операцией += с SUBOBJECT_DELIMITER_CHAR
153   Обновляет Builder операцией += с SubPathString
```

<a id="sym-1247882"></a>

## GetObjectBeingSerializedForSoftObjectPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 158 · function

```
FString GetObjectBeingSerializedForSoftObjectPath()
```

AST · строки 158–167

```
160 Объявляет — FString Result;
161 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
162 Если (SerializeContext && SerializeContext->SerializedObject)
164   Записывает в Result значение FString::Printf(TEXT(" while serializing %s"), *SerializeContext->SerializedObject->GetFullName())
166 Возвращает Result
```

<a id="sym-1247883"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 169 · function

```
void FSoftObjectPath::SetPath(const FTopLevelAssetPath & InAssetPath)
```

AST · строки 169–173

```
171 Записывает в AssetPath значение InAssetPath
172 Вызывает SubPathString.Empty()
```

<a id="sym-1247884"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 175 · function

```
void FSoftObjectPath::SetPath(const FTopLevelAssetPath & InAssetPath,TStringOverload<FWideString> InSubPathString)
```

AST · строки 175–179

```
177 Записывает в AssetPath значение InAssetPath
178 Записывает в SubPathString значение FUtf8String(InSubPathString.MoveTemp())
```

<a id="sym-1247885"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 181 · function

```
void FSoftObjectPath::SetPath(const FTopLevelAssetPath & InAssetPath,TStringOverload<FUtf8String> InSubPathString)
```

AST · строки 181–185

```
183 Записывает в AssetPath значение InAssetPath
184 Записывает в SubPathString значение InSubPathString.MoveTemp()
```

<a id="sym-1247886"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 187 · function

```
void FSoftObjectPath::SetPath(FWideStringView Path)
```

AST · строки 187–249

```
189 Если (Path.IsEmpty() || Path.Equals(TEXT("None"), ESearchCase::CaseSensitive))
192   Вызывает Reset()
194 Иначе
197   Записывает в Path значение FPackageName::ExportTextPathToObjectPath(Path)
199   Объявляет — constexpr FAsciiSet Delimiters = FAsciiSet(".") + (char)SUBOBJECT_DELIMITER_CHAR;
200   Если ( !Path.StartsWith('/') // Must start with a package path || Delimiters.Contains(Path[Path.Len() - 1]) // Must not end with a trailing delimiter )
205     Вызывает Reset()
206     Завершает вызов без значения
211   Цикл — for (int32 i=2; i < Path.Len(); ++i) // Start by comparing index 2 and index 1 because index 0 is known to be '/'
213     Если (Delimiters.Contains(Path[i]) && Delimiters.Contains(Path[i-1]))
215       Вызывает Reset()
216       Завершает вызов без значения
220   Объявляет — FWideStringView PackageNameView = FAsciiSet::FindPrefixWithout(Path, Delimiters);
221   Если (PackageNameView.Len() == Path.Len())
224     Записывает в AssetPath значение FTopLevelAssetPath(FName(PackageNameView), FName())
225     Вызывает SubPathString.Empty()
226     Завершает вызов без значения
229   Вызывает Path.RightChopInline(PackageNameView.Len() + 1)
230   Вызывает check(!Path.IsEmpty() && !Delimiters.Contains(Path[0]))
232   Объявляет — FWideStringView AssetNameView = FAsciiSet::FindPrefixWithout(Path, Delimiters);
233   Если (AssetNameView.Len() == Path.Len())
236     Записывает в AssetPath значение FTopLevelAssetPath(FName(PackageNameView), FName(AssetNameView))
237     Вызывает SubPathString.Empty()
238     Завершает вызов без значения
241   Вызывает Path.RightChopInline(AssetNameView.Len() + 1)
242   Вызывает check(!Path.IsEmpty() && !Delimiters.Contains(Path[0]))
245   Записывает в AssetPath значение FTopLevelAssetPath(FName(PackageNameView), FName(AssetNameView))
246   Записывает в SubPathString значение UE_PRIVATE_TO_UTF8_STRING(Path)
247   Вызывает SubPathString.ReplaceCharInline(UTF8TEXT(SUBOBJECT_DELIMITER_CHAR_ANSI), UTF8TEXT('.'))
```

<a id="sym-1247887"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 251 · function

```
void FSoftObjectPath::SetPath(FAnsiStringView Path)
```

AST · строки 251–256

```
253 Объявляет — TStringBuilder<256> Wide;
254 Операция — Wide << Path
255 Вызывает SetPath(Wide)
```

<a id="sym-1247888"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 258 · function

```
void FSoftObjectPath::SetPath(FUtf8StringView Path)
```

AST · строки 258–263

```
260 Объявляет — TStringBuilder<256> Wide;
261 Операция — Wide << Path
262 Вызывает SetPath(Wide)
```

<a id="sym-1247889"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 265 · function

```
void FSoftObjectPath::SetPath(const UObject * InObject)
```

AST · строки 265–318

```
267 Если (!InObject)
269   Вызывает Reset()
270   Завершает вызов без значения
273 Объявляет — const UObject* ObjectOuter = InObject->GetOuter();
276 Если (!ObjectOuter)
278   Вызывает AssetPath.TrySetPath(CastChecked<UPackage>(InObject)->GetFName(), NAME_None)
279   Вызывает SubPathString.Empty()
280   Завершает вызов без значения
284 Если (!ObjectOuter->GetOuter())
286   Вызывает AssetPath.TrySetPath(CastChecked<UPackage>(ObjectOuter)->GetFName(), InObject->GetFName())
287   Вызывает SubPathString.Empty()
288   Завершает вызов без значения
292 Объявляет — TArray<FName, TInlineAllocator<64>> SubObjectPath;
294 Объявляет — const UObject* CurrentObject = InObject;
295 Объявляет — const UObject* CurrentObjectOuter = ObjectOuter;
297 Цикл с условием — while (CurrentObjectOuter->GetOuter())
299   Вызывает SubObjectPath.Push(CurrentObject->GetFName())
300   Записывает в CurrentObject значение CurrentObjectOuter
301   Записывает в CurrentObjectOuter значение CurrentObject->GetOuter()
304 Вызывает AssetPath.TrySetPath(CastChecked<UPackage>(CurrentObjectOuter)->GetFName(), CurrentObject->GetFName())
306 Объявляет — TStringBuilder<1024> SubPathStringBuilder;
308 Цикл с условием — while (!SubObjectPath.IsEmpty())
310   Объявляет — const FName ObjectName = SubObjectPath.Pop(EAllowShrinking::No);
311   Вызывает ObjectName.AppendString(SubPathStringBuilder)
312   Вызывает SubPathStringBuilder.AppendChar(TEXT('.'))
315 Вызывает SubPathStringBuilder.RemoveSuffix(1)
317 Записывает в SubPathString значение SubPathStringBuilder.ToString()
```

<a id="sym-1247890"></a>

## FSoftObjectPath::PreSavePath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 320 · function

```
bool FSoftObjectPath::PreSavePath(bool * bReportSoftObjectPathRedirects)
```

AST · строки 320–349

```
322 Ветка препроцессора — #if WITH_EDITOR
323   Если (IsNull())
325     Возвращает false
328   Объявляет — FSoftObjectPath FoundRedirection = GRedirectCollector.GetAssetPathRedirection(*this);
330   Если (!FoundRedirection.IsNull())
332     Если (*this != FoundRedirection && bReportSoftObjectPathRedirects)
334       Записывает в *bReportSoftObjectPathRedirects значение true
336     Записывает в *this значение FoundRedirection
337     Возвращает true
341 Если (SoftObjectPath::bResolveCoreRedirects)
343   Если (FixupCoreRedirects())
345     Возвращает true
348 Возвращает false
```

<a id="sym-1247891"></a>

## FSoftObjectPath::PostLoadPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 351 · function

```
void FSoftObjectPath::PostLoadPath(FArchive * InArchive) const
```

AST · строки 351–356

```
353 Ветка препроцессора — #if WITH_EDITOR
354   Вызывает GRedirectCollector.OnSoftObjectPathLoaded(*this, InArchive)
```

<a id="sym-1247892"></a>

## FSoftObjectPath::Serialize

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 358 · function

```
bool FSoftObjectPath::Serialize(FArchive & Ar)
```

AST · строки 358–364

```
361 Операция — Ar << *this
363 Возвращает true
```

<a id="sym-1247893"></a>

## FSoftObjectPath::Serialize

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 366 · function

```
bool FSoftObjectPath::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 366–372

```
369 Операция — Slot << *this
371 Возвращает true
```

<a id="sym-1247894"></a>

## FSoftObjectPath::SerializePath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 374 · function

```
void FSoftObjectPath::SerializePath(FArchive & Ar)
```

AST · строки 374–440

```
376 Объявляет — bool bSerializeInternals = true;
377 Ветка препроцессора — #if WITH_EDITOR
378   Если (Ar.IsSaving() && !(Ar.IsModifyingWeakAndStrongReferences() && Ar.IsObjectReferenceCollector()))
380     Вызывает PreSavePath(nullptr)
384   Объявляет — FName PackageName, PropertyName;
385   Объявляет — ESoftObjectPathCollectType CollectType = ESoftObjectPathCollectType::AlwaysCollect;
386   Объявляет — ESoftObjectPathSerializeType SerializeType = ESoftObjectPathSerializeType::AlwaysSerialize;
388   Объявляет — FSoftObjectPathThreadContext& ThreadContext = FSoftObjectPathThreadContext::Get();
389   Вызывает ThreadContext.GetSerializationOptions(PackageName, PropertyName, CollectType, SerializeType, &Ar)
391   Если (SerializeType == ESoftObjectPathSerializeType::NeverSerialize)
393     Записывает в bSerializeInternals значение false
395   Иначе
395     Если (SerializeType == ESoftObjectPathSerializeType::SkipSerializeIfArchiveHasSize)
397       Записывает в bSerializeInternals значение Ar.IsObjectReferenceCollector() || Ar.Tell() < 0
401 Если (bSerializeInternals)
403   Вызывает SerializePathWithoutFixup(Ar)
406 Ветка препроцессора — #if WITH_EDITOR
407   Если (Ar.IsLoading())
409     Если (Ar.IsPersistent())
411       Вызывает PostLoadPath(&Ar)
427       Если (GIsEditor && !GIsInitialLoad && UE::SoftObjectPath::IsPackageType(CollectType))
429         Вызывает PreSavePath(nullptr)
432     Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
436       Вызывает FixupForPIE()
```

<a id="sym-1247895"></a>

## SoftObjectPathLoadSubPathWorkaround

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 442 · function

```
void SoftObjectPathLoadSubPathWorkaround(FArchive & Ar,FUtf8String & OutStr)
```

AST с фрагментами · строки 442–524

```
444 Объявляет — int32 SaveNum = 0;
445 Операция — Ar << SaveNum
447 Если (SaveNum == 0)
451   Вызывает OutStr.Empty()
452   Завершает вызов без значения
455 Объявляет — bool bLoadUnicodeChar = SaveNum < 0;
456 Если (bLoadUnicodeChar)
461   Если (SaveNum == MIN_int32)
463     Вызывает Ar.SetCriticalError()
464     Вызывает UE_LOGF(LogCore, Error, "Archive is corrupted")
465     Завершает вызов без значения
468   Записывает в SaveNum значение -SaveNum
472 Объявляет — int64 MaxSerializeSize = Ar.GetMaxSerializeSize();
473 Если ((MaxSerializeSize > 0) && (SaveNum > MaxSerializeSize))
475   Вызывает Ar.SetCriticalError()
476   Вызывает UE_LOG(LogCore, Error, TEXT("String is too large (Size: %i, Max: %" INT64_FMT ")"), SaveNum, MaxSerializeSize)
477   Завершает вызов без значения
480 Объявляет — int32 NumSavedBytes = bLoadUnicodeChar ? SaveNum * sizeof(UCS2CHAR) : SaveNum * sizeof(ANSICHAR);
483 Объявляет — TArray<uint8> SavedBytes;
484 Вызывает SavedBytes.Empty(NumSavedBytes)
485 Вызывает SavedBytes.AddUninitialized(NumSavedBytes)
486 Вызывает Ar.Serialize(SavedBytes.GetData(), NumSavedBytes)
489 Если (bLoadUnicodeChar && Ar.IsByteSwapping())
491   Объявляет — UCS2CHAR* SavedBytesPtr = (UCS2CHAR*)SavedBytes.GetData();
492   Цикл — for (int32 CharIndex = 0; CharIndex < SaveNum; ++CharIndex)
494     Записывает в SavedBytesPtr[CharIndex] значение ByteSwap(SavedBytesPtr[CharIndex])
499 Если (bLoadUnicodeChar && ((UCS2CHAR*)SavedBytes.GetData())[SaveNum - 1] == (UCS2CHAR)0)
501   Объявляет — FString Temp = (UCS2CHAR*)SavedBytes.GetData();
506   Объявляет — int Index = 0;
507   Если (Temp.FindChar(0xffff, Index))
509     Записывает в Temp[Index] значение TEXT('\0')
510     Вызывает Temp.TrimToNullTerminator()
513   Записывает в OutStr значение FUtf8String(Temp)
514   Завершает вызов без значения
516 Иначе
516   Если (!bLoadUnicodeChar && ((ANSICHAR*)SavedBytes.GetData())[SaveNum - 1] == (ANSICHAR)0)
518     Записывает в OutStr значение FUtf8String::ConstructFromPtrSize((ANSICHAR*)SavedBytes.GetData(), SavedBytes.Num())
519     Завершает вызов без значения
523 Записывает в OutStr значение FUtf8String::ConstructFromPtrSize((UTF8CHAR*)SavedBytes.GetData(), SavedBytes.Num())
```

<a id="sym-1247896"></a>

## FSoftObjectPath::SerializePathWithoutFixup

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 526 · function

```
void FSoftObjectPath::SerializePathWithoutFixup(FArchive & Ar)
```

AST · строки 526–588

```
528 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
530 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_ADDED_SOFT_OBJECT_PATH)
532   Объявляет — FString Path;
533   Операция — Ar << Path
535   Если (Ar.UEVer() < VER_UE4_KEEP_ONLY_PACKAGE_NAMES_IN_STRING_ASSET_REFERENCES_MAP)
537     Записывает в Path значение FPackageName::GetNormalizedObjectPath(Path)
540   Вызывает SetPath(MoveTemp(Path))
542 Иначе
542   Если (Ar.IsLoading() && Ar.UEVer() < EUnrealEngineObjectUE5Version::FSOFTOBJECTPATH_REMOVE_ASSET_PATH_FNAMES)
544     Объявляет — FName AssetPathName;
545     Операция — Ar << AssetPathName
546     Записывает в AssetPath значение WriteToString<FName::StringBufferSize>(AssetPathName).ToView()
548     Объявляет — FWideString SubPathWide(SubPathString);
549     Операция — Ar << SubPathWide
550     Записывает в SubPathString значение FUtf8String(SubPathWide)
552   Иначе
554     Операция — Ar << AssetPath
556     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SoftObjectPathUtf8SubPaths)
558       Если (Ar.IsLoading())
566         Вызывает SoftObjectPathLoadSubPathWorkaround(Ar, SubPathString)
568       Иначе
570         Объявляет — FWideString WideSubPathString(SubPathString);
571         Операция — Ar << WideSubPathString
572         Записывает в SubPathString значение FUtf8String(WideSubPathString)
575     Иначе
577       Операция — Ar << SubPathString
579     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SoftObjectPathTrailingNULsMaintained)
581       Объявляет — int32 NonZeroChar = SubPathString.FindLastCharByPredicate([](UTF8CHAR Ch){ return Ch != '\0'; });
582       Если (NonZeroChar != INDEX_NONE)
584         Вызывает SubPathString.LeftInline(NonZeroChar + 1)
```

<a id="sym-1247897"></a>

## FSoftObjectPath::SerializePathWithoutFixup::__anon21ebcc320102

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 581 · function

```
FSoftObjectPath::SerializePathWithoutFixup::__anon21ebcc320102(UTF8CHAR Ch)
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — []
581 Возвращает Ch != '\0'
```

<a id="sym-1247898"></a>

## FSoftObjectPath::operator ==

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 590 · function

```
bool FSoftObjectPath::operator ==(FSoftObjectPath const & Other) const
```

AST · строки 590–593

```
592 Возвращает AssetPath == Other.AssetPath && SubPathString == Other.SubPathString
```

<a id="sym-1247899"></a>

## FSoftObjectPath::ExportTextItem

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 595 · function

```
bool FSoftObjectPath::ExportTextItem(FString & ValueStr,FSoftObjectPath const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 595–621

```
597 Если (!IsNull())
600   Объявляет — FSoftObjectPath Temp = *this;
601   Вызывает Temp.PreSavePath()
603   Объявляет — const FString UndelimitedValue = (PortFlags & PPF_SimpleObjectText) ? Temp.GetAssetName() : Temp.ToString();
605   Если (PortFlags & PPF_Delimited)
607     Обновляет ValueStr операцией += с TEXT("\"")
608     Обновляет ValueStr операцией += с UndelimitedValue.ReplaceQuotesWithEscapedQuotes()
609     Обновляет ValueStr операцией += с TEXT("\"")
611   Иначе
613     Обновляет ValueStr операцией += с UndelimitedValue
616 Иначе
618   Обновляет ValueStr операцией += с TEXT("None")
620 Возвращает true
```

<a id="sym-1247900"></a>

## FSoftObjectPath::ImportTextItem

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 623 · function

```
bool FSoftObjectPath::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST с фрагментами · строки 623–698

```
625 Объявляет — TStringBuilder<256> ImportedPath;
626 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, /* out */ ImportedPath, /* dotted names */ true);
627 Если (!NewBuffer)
629   Возвращает false
631 Записывает в Buffer значение NewBuffer
632 Если (ImportedPath == TEXTVIEW("None"))
634   Вызывает Reset()
636 Иначе
638   Если (*Buffer == TCHAR('('))
641     Операция — Buffer++
643     Если (*Buffer == TCHAR(')'))
645       Операция — Buffer++
646       Вызывает Reset()
647       Возвращает true
649     Иначе
652       Операция — Buffer--
653       Возвращает false
657   Если (*Buffer == TCHAR('\''))
663     Вызывает ImportedPath.Reset()
665     Объявляет — const int32 MaxTokenLength = FName::StringBufferSize - 1;
666     Записывает в NewBuffer значение FPropertyHelpers::ReadTerminatedToken(++Buffer, /*Out*/ImportedPath, TEXT('\''), &MaxTokenLength)
668     Если (!NewBuffer)
670       Возвращает false
672     Записывает в Buffer значение NewBuffer
673     Если (*Buffer++ != TCHAR('\''))
675       Возвращает false
679   Вызывает SetPath(ImportedPath)
682 Ветка препроцессора — #if WITH_EDITOR
683   Если (Parent && IsEditorOnlyObject(Parent))
686     Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::EditorOnlyCollect, ESoftObjectPathSerializeType::AlwaysSerialize);
688     Вызывает PostLoadPath(InSerializingArchive)
690   Фрагмент с неоднозначным синтаксисом — else
694 Вызывает PostLoadPath(InSerializingArchive)
697 Возвращает true
```

<a id="sym-1247901"></a>

## SerializeFromMismatchedTagTemplate

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 710 · function

```
bool SerializeFromMismatchedTagTemplate(FString & Output,const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 710–744

```
712 Если (Tag.Type == TypePolicy::GetTypeName())
714   Объявляет — typename TypePolicy::Type* ObjPtr = nullptr;
715   Операция — Slot << ObjPtr
716   Если (ObjPtr)
718     Записывает в Output значение ObjPtr->GetPathName()
720   Иначе
722     Записывает в Output значение FString()
724   Возвращает true
726 Иначе
726   Если (Tag.Type == NAME_NameProperty)
728     Объявляет — FName Name;
729     Операция — Slot << Name
731     Объявляет — FNameBuilder NameBuilder(Name);
732     Записывает в Output значение NameBuilder.ToView()
733     Возвращает true
735   Иначе
735     Если (Tag.Type == NAME_StrProperty)
737       Объявляет — FString String;
738       Операция — Slot << String
740       Записывает в Output значение String
741       Возвращает true
743 Возвращает false
```

<a id="sym-1247902"></a>

## FSoftObjectPath::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 746 · function

```
bool FSoftObjectPath::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST с фрагментами · строки 746–765

```
748 Операция — struct UObjectTypePolicy { typedef UObject Type; static const FName FORCEINLINE GetTypeName() { return NAME_ObjectProperty; } }
754 Объявляет — FString Path = ToString();
756 Объявляет — bool bReturn = SerializeFromMismatchedTagTemplate<UObjectTypePolicy>(Path, Tag, Slot);
758 Если (Slot.GetUnderlyingArchive().IsLoading())
760   Вызывает SetPath(MoveTemp(Path))
761   Вызывает PostLoadPath(&Slot.GetUnderlyingArchive())
764 Возвращает bReturn
```

<a id="sym-1247903"></a>

## FSoftObjectPath::SerializeFromMismatchedTag::UObjectTypePolicy::GetTypeName

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 751 · function

```
const FName FSoftObjectPath::SerializeFromMismatchedTag::UObjectTypePolicy::GetTypeName()
```

AST · строки 751–751

```
751 Возвращает NAME_ObjectProperty
```

<a id="sym-1247904"></a>

## FSoftObjectPath::RemapPackage

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 767 · function

```
bool FSoftObjectPath::RemapPackage(FName OldPackageName,FName NewPackageName)
```

Возвращает результат AssetPath.RemapPackage с аргументами OldPackageName, NewPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает AssetPath.RemapPackage(OldPackageName, NewPackageName)
```

<a id="sym-1247905"></a>

## FSoftObjectPath::TryLoad

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 772 · function

```
UObject * FSoftObjectPath::TryLoad(FUObjectSerializeContext * InLoadContext,ELoadFlags LoadFlags) const
```

AST · строки 772–829

```
774 Объявляет — UObject* LoadedObject = nullptr;
776 Если (!IsNull())
778   Если (IsSubobject())
781     Объявляет — FSoftObjectPath TopLevelPath = FSoftObjectPath::ConstructFromAssetPath(AssetPath);
782     Объявляет — UObject* TopLevelObject = TopLevelPath.TryLoad(InLoadContext);
785     Записывает в LoadedObject значение ResolveObject()
789     Если (!LoadedObject && TopLevelObject)
791       Вызывает TopLevelObject->ResolveSubobject(*UE_PRIVATE_TO_WIDE_STRING(SubPathString), LoadedObject, /*bLoadIfExists*/true)
794   Иначе
796     Объявляет — FString PathString = ToString();
797     Ветка препроцессора — #if WITH_EDITOR
798       Если (UE::GetPlayInEditorID() != INDEX_NONE)
801         Объявляет — FSoftObjectPath FixupObjectPath = *this;
802         Если (FixupObjectPath.FixupForPIE())
804           Записывает в PathString значение FixupObjectPath.ToString()
809     Записывает в LoadedObject значение StaticLoadObject(UObject::StaticClass(), nullptr, *PathString, nullptr, LoadFlags, nullptr, true)
812     Если (!LoadedObject && SoftObjectPath::bResolveCoreRedirects)
814       Объявляет — FSoftObjectPath FixupObjectPath = *this;
815       Если (FixupObjectPath.FixupCoreRedirects())
817         Записывает в LoadedObject значение LoadObject<UObject>(nullptr, *FixupObjectPath.ToString(), {}, LoadFlags)
821     Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(LoadedObject))
823       Записывает в LoadedObject значение Redirector->DestinationObject
828 Возвращает LoadedObject
```

<a id="sym-1247906"></a>

## FSoftObjectPath::LoadAsync

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 831 · function

```
int32 FSoftObjectPath::LoadAsync(FLoadSoftObjectPathAsyncDelegate InCompletionDelegate,FLoadAssetAsyncOptionalParams InOptionalParams) const
```

AST · строки 831–863

```
833 Объявляет — FSoftObjectPath RequestedPath = *this;
834 Объявляет — FSoftObjectPath PathToLoad = RequestedPath;
835 Ветка препроцессора — #if WITH_EDITOR
836   Если (UE::GetPlayInEditorID() != INDEX_NONE)
839     Вызывает PathToLoad.FixupForPIE()
843 Если (SoftObjectPath::bResolveCoreRedirects)
845   Вызывает PathToLoad.FixupCoreRedirects()
848 Объявляет — FLoadAssetAsyncDelegate WrapperDelegate = FLoadAssetAsyncDelegate::CreateLambda( [RequestedPath, PathToLoad, CompletionDelegate = MoveTemp(InCompletionDelegate)](const FTopLevelAssetPath& InAssetPath, UObject* InLoadedObject, EAsyncLoadingResult::Type InResult) mutable { // If this isn't a subobject, InLoadedObject is already correct if (PathToLoad.IsSubobject()) { // Resolve the entire path, including the subobject InLoadedObject = PathToLoad.ResolveObject(); } // Call delegate with original requested path CompletionDelegate.ExecuteIfBound(RequestedPath, InLoadedObject); });
862 Возвращает LoadAssetAsync(PathToLoad.GetAssetPath(), MoveTemp(WrapperDelegate), MoveTemp(InOptionalParams))
```

<a id="sym-1247907"></a>

## FSoftObjectPath::LoadAsync::__anon21ebcc320202

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 850 · function

```
FSoftObjectPath::LoadAsync::__anon21ebcc320202(const FTopLevelAssetPath& InAssetPath, UObject* InLoadedObject, EAsyncLoadingResult::Type InResult)
```

Лямбда AST · строки 850–860

```
849 Захват лямбды — [RequestedPath, PathToLoad, CompletionDelegate = MoveTemp(InCompletionDelegate)]
852 Если (PathToLoad.IsSubobject())
855   Записывает в InLoadedObject значение PathToLoad.ResolveObject()
859 Вызывает CompletionDelegate.ExecuteIfBound(RequestedPath, InLoadedObject)
```

<a id="sym-1247908"></a>

## FSoftObjectPath::ResolveObject

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 865 · function

```
UObject * FSoftObjectPath::ResolveObject() const
```

AST · строки 865–887

```
869 Если (IsNull() || (UE::IsSavingPackage() && !IsInAsyncLoadingThread()))
871   Возвращает nullptr
874 Ветка препроцессора — #if WITH_EDITOR
875   Если (UE::GetPlayInEditorID() != INDEX_NONE)
878     Объявляет — FSoftObjectPath FixupObjectPath = *this;
879     Если (FixupObjectPath.FixupForPIE())
881       Возвращает FixupObjectPath.ResolveObjectInternal()
886 Возвращает ResolveObjectInternal()
```

<a id="sym-1247909"></a>

## FSoftObjectPath::ResolveObjectInternal

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 889 · function

```
UObject * FSoftObjectPath::ResolveObjectInternal() const
```

AST · строки 889–929

```
891 Объявляет — UObject* FoundObject = FindObject<UObject>(AssetPath);
892 Если (FoundObject && !SubPathString.IsEmpty())
894   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
895   Операция — Builder << SubPathString
896   Записывает в FoundObject значение FindObject<UObject>(FoundObject, *Builder)
899 Если (!FoundObject && IsSubobject())
902   Объявляет — FSoftObjectPath TopLevelPath(AssetPath);
903   Объявляет — UObject* TopLevelObject = TopLevelPath.ResolveObject();
907   Если (TopLevelObject)
909     Вызывает TopLevelObject->ResolveSubobject(*UE_PRIVATE_TO_WIDE_STRING(SubPathString), FoundObject, /*bLoadIfExists*/false)
914 Если (!FoundObject && SoftObjectPath::bResolveCoreRedirects)
916   Объявляет — FSoftObjectPath FixupObjectPath = *this;
917   Если (FixupObjectPath.FixupCoreRedirects())
919     Записывает в FoundObject значение FindObject<UObject>(nullptr, *FixupObjectPath.ToString())
923 Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(FoundObject))
925   Записывает в FoundObject значение Redirector->DestinationObject
928 Возвращает FoundObject
```

<a id="sym-1247910"></a>

## FSoftObjectPath::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 931 · function

```
FSoftObjectPath FSoftObjectPath::GetOrCreateIDForObject(FObjectPtr Object)
```

AST · строки 931–935

```
933 Вызывает check(Object)
934 Возвращает FSoftObjectPath(Object)
```

<a id="sym-1247911"></a>

## FSoftObjectPath::AddPIEPackageName

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 937 · function

```
void FSoftObjectPath::AddPIEPackageName(FName NewPIEPackageName)
```

AST · строки 937–941

```
939 Объявляет — UE::TWriteScopeLock WriteLock(PIEPackageNamesLock);
940 Вызывает PIEPackageNames.Add(NewPIEPackageName)
```

<a id="sym-1247912"></a>

## FSoftObjectPath::ClearPIEPackageNames

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 943 · function

```
void FSoftObjectPath::ClearPIEPackageNames()
```

AST · строки 943–947

```
945 Объявляет — UE::TWriteScopeLock WriteLock(PIEPackageNamesLock);
946 Вызывает PIEPackageNames.Empty()
```

<a id="sym-1247913"></a>

## FSoftObjectPath::FixupForPIE

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 949 · function

```
bool FSoftObjectPath::FixupForPIE(int32 InPIEInstance,TFunctionRef<void (int32,FSoftObjectPath &)> InPreFixupForPIECustomFunction)
```

AST · строки 949–985

```
951 Ветка препроцессора — #if WITH_EDITOR
952   Если (InPIEInstance != INDEX_NONE && !IsNull())
954     Вызывает InPreFixupForPIECustomFunction(InPIEInstance, *this)
956     Объявляет — const FString Path = ToString();
959     Объявляет — const FString ShortPackageOuterAndName = FPackageName::GetLongPackageAssetName(Path);
960     Если (!ShortPackageOuterAndName.StartsWith(PLAYWORLD_PACKAGE_PREFIX))
963       Объявляет — const bool bIsChildOfLevel = SubPathString.StartsWith(TEXT("PersistentLevel."));
965       Объявляет — FString PIEPath = FString::Printf(TEXT("%s/%s_%d_%s"), *FPackageName::GetLongPackagePath(Path), PLAYWORLD_PACKAGE_PREFIX, InPIEInstance, *ShortPackageOuterAndName);
966       Объявляет — const FName PIEPackage = (!bIsChildOfLevel ? FName(*FPackageName::ObjectPathToPackageName(PIEPath)) : NAME_None);
969       Объявляет — bool bIsPIEPackage;
971       Объявляет — UE::TReadScopeLock ReadLock(PIEPackageNamesLock);
972       Записывает в bIsPIEPackage значение PIEPackageNames.Contains(PIEPackage)
974       Если (bIsChildOfLevel || bIsPIEPackage)
977         Вызывает SetPath(MoveTemp(PIEPath))
979         Возвращает true
984 Возвращает false
```

<a id="sym-1247914"></a>

## FSoftObjectPath::FixupForPIE

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 987 · function

```
bool FSoftObjectPath::FixupForPIE(TFunctionRef<void (int32,FSoftObjectPath &)> InPreFixupForPIECustomFunction)
```

AST · строки 987–990

```
989 Возвращает FixupForPIE(UE::GetPlayInEditorID(), InPreFixupForPIECustomFunction)
```

<a id="sym-1247915"></a>

## FSoftObjectPath::FixupCoreRedirects

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 992 · function

```
bool FSoftObjectPath::FixupCoreRedirects()
```

AST · строки 992–1022

```
995 Объявляет — FCoreRedirectObjectName OldName(*this);
996 Объявляет — FCoreRedirectObjectName NewName;
999 Объявляет — TStringBuilder<NAME_SIZE> OldPackageNameString;
1000 Вызывает OldName.PackageName.ToString(OldPackageNameString)
1004 Объявляет — const bool bIsNative = FPackageName::IsScriptPackage(OldPackageNameString);
1005 Записывает в NewName значение FCoreRedirects::GetRedirectedName(bIsNative ? ECoreRedirectFlags::Type_AllMask : ECoreRedirectFlags::Type_Object, OldName)
1008 Если (OldName != NewName)
1011   Объявляет — UObject* FoundOldObject = FindObjectSafe<UObject>(nullptr, *OldName.ToString());
1012   Объявляет — FString NewString = NewName.ToString();
1014   Если (!FoundOldObject || FoundOldObject->GetPathName() == NewString)
1016     Вызывает SetPath(NewString)
1017     Возвращает true
1021 Возвращает false
```

<a id="sym-1247916"></a>

## FSoftClassPath::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1024 · function

```
bool FSoftClassPath::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST с фрагментами · строки 1024–1044

```
1026 Операция — struct UClassTypePolicy { typedef UClass Type; // Class property shares the same tag id as Object property static const FName FORCEINLINE GetTypeName() { return NAME_ObjectProperty; } }
1033 Объявляет — FString Path = ToString();
1035 Объявляет — bool bReturn = SerializeFromMismatchedTagTemplate<UClassTypePolicy>(Path, Tag, Slot);
1037 Если (Slot.GetUnderlyingArchive().IsLoading())
1039   Вызывает SetPath(MoveTemp(Path))
1040   Вызывает PostLoadPath(&Slot.GetUnderlyingArchive())
1043 Возвращает bReturn
```

<a id="sym-1247917"></a>

## FSoftClassPath::SerializeFromMismatchedTag::UClassTypePolicy::GetTypeName

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1030 · function

```
const FName FSoftClassPath::SerializeFromMismatchedTag::UClassTypePolicy::GetTypeName()
```

AST · строки 1030–1030

```
1030 Возвращает NAME_ObjectProperty
```

<a id="sym-1247918"></a>

## FSoftClassPath::ResolveClass

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1046 · function

```
UClass * FSoftClassPath::ResolveClass() const
```

AST · строки 1046–1049

```
1048 Возвращает Cast<UClass>(ResolveObject())
```

<a id="sym-1247919"></a>

## FSoftClassPath::GetOrCreateIDForClass

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1051 · function

```
FSoftClassPath FSoftClassPath::GetOrCreateIDForClass(const UClass * InClass)
```

AST · строки 1051–1055

```
1053 Вызывает check(InClass)
1054 Возвращает FSoftClassPath(InClass)
```

<a id="sym-1247920"></a>

## FSoftObjectPathThreadContext::GetSerializationOptions

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1059 · function

```
UE_DEFINE_THREAD_SINGLETON_TLS (FSoftObjectPathThreadContext,)bool FSoftObjectPathThreadContext::GetSerializationOptions(FName & OutPackageName,FName & OutPropertyName,ESoftObjectPathCollectType & OutCollectType,ESoftObjectPathSerializeType & OutSerializeType,FArchive * Archive) const
```

AST · строки 1059–1153

```
1061 Объявляет — FName CurrentPackageName, CurrentPropertyName;
1062 Объявляет — ESoftObjectPathCollectType CurrentCollectType = ESoftObjectPathCollectType::AlwaysCollect;
1063 Объявляет — ESoftObjectPathSerializeType CurrentSerializeType = ESoftObjectPathSerializeType::AlwaysSerialize;
1064 Объявляет — bool bFoundAnything = false;
1065 Если (OptionStack.Num() > 0)
1068   Цикл — for (int32 i = OptionStack.Num() - 1; i >= 0; i--)
1070     Объявляет — const FSerializationOptions& Options = OptionStack[i];
1072     Если (Options.PackageName != NAME_None && CurrentPackageName == NAME_None)
1074       Записывает в CurrentPackageName значение Options.PackageName
1076     Если (Options.PropertyName != NAME_None && CurrentPropertyName == NAME_None)
1078       Записывает в CurrentPropertyName значение Options.PropertyName
1082     Если (Options.CollectType < CurrentCollectType)
1084       Записывает в CurrentCollectType значение Options.CollectType
1086     Если (Options.SerializeType < CurrentSerializeType)
1088       Записывает в CurrentSerializeType значение Options.SerializeType
1092   Записывает в bFoundAnything значение true
1096 Объявляет — FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
1097 Если (LoadContext && LoadContext->SerializedObject)
1099   Объявляет — FLinkerLoad* Linker = LoadContext->SerializedObject->GetLinker();
1100   Если (Linker)
1102     Если (CurrentPackageName == NAME_None)
1104       Записывает в CurrentPackageName значение Linker->GetPackagePath().GetPackageFName()
1106     Если (Archive == nullptr)
1109       Записывает в Archive значение Linker
1111     Записывает в bFoundAnything значение true
1116 Если (Archive)
1118   Объявляет — FProperty* CurrentProperty = Archive->GetSerializedProperty();
1120   Если (CurrentProperty && CurrentPropertyName == NAME_None)
1122     Записывает в CurrentPropertyName значение CurrentProperty->GetFName()
1124   Объявляет — bool bEditorOnly = false;
1125   Ветка препроцессора — #if WITH_EDITOR
1126     Записывает в bEditorOnly значение Archive->IsEditorOnlyPropertyOnTheStack()
1128     Если (CurrentProperty && CurrentProperty->GetOwnerProperty()->HasMetaData(FSoftObjectPath::NAME_Untracked))
1131       Записывает в CurrentCollectType значение FMath::Min(ESoftObjectPathCollectType::NeverCollect, CurrentCollectType)
1135   Если (bEditorOnly && CurrentCollectType == ESoftObjectPathCollectType::AlwaysCollect)
1137     Записывает в CurrentCollectType значение ESoftObjectPathCollectType::EditorOnlyCollect
1140   Записывает в bFoundAnything значение true
1143 Если (bFoundAnything)
1145   Записывает в OutPackageName значение CurrentPackageName
1146   Записывает в OutPropertyName значение CurrentPropertyName
1147   Записывает в OutCollectType значение CurrentCollectType
1148   Записывает в OutSerializeType значение CurrentSerializeType
1149   Возвращает true
1152 Возвращает bFoundAnything
```

<a id="sym-1247921"></a>

## SerializeForLog

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1157 · function

```
void SerializeForLog(FCbWriter & Writer,const FSoftObjectPath & Value)
```

AST · строки 1157–1166

```
1159 Вызывает Writer.BeginObject()
1160 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("SoftObjectPath"))
1161 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), WriteToUtf8String<256>(Value))
1162 Вызывает Writer.AddString(ANSITEXTVIEW("PackageName"), WriteToUtf8String<256>(Value.GetLongPackageFName()))
1163 Вызывает Writer.AddString(ANSITEXTVIEW("AssetName"), WriteToUtf8String<256>(Value.GetAssetFName()))
1164 Вызывает Writer.AddString(ANSITEXTVIEW("SubPath"), Value.GetSubPathUtf8String())
1165 Вызывает Writer.EndObject()
```

<a id="sym-1247922"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1175 · function

```
std::ostream & operator <<(std::ostream & Stream,const FSoftObjectPath & Value)
```

Границы Ctags · строки 1175–1180

```
1177 Объявляет — TStringBuilder<FName::StringBufferSize*2> Builder;
1178 Операция — Builder << Value
1179 Возвращает Stream << Builder.ToView()
```

<a id="sym-1247923"></a>

## Path

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1192 · prototype

```
FSoftObjectPath Path(String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247924"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1216 · prototype

```
Path. SetPath(PackageName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247925"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1225 · prototype

```
Path. SetPath(TopLevelPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247926"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1232 · prototype

```
Path. SetPath(PathWithWideChars)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247927"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1241 · prototype

```
Path. SetPath(TopLevelPathWrongSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247928"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1252 · prototype

```
Path. SetPath(PackageNameTrailingDot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247929"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1256 · prototype

```
Path. SetPath(PackageNameTrailingSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247930"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1260 · prototype

```
Path. SetPath(ObjectPathTrailingDot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247931"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1264 · prototype

```
Path. SetPath(ObjectPathTrailingSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247932"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1268 · prototype

```
Path. SetPath(PackageNameWithoutLeadingSlash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247933"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1272 · prototype

```
Path. SetPath(ObjectPathWithoutLeadingSlash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247934"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1276 · prototype

```
Path. SetPath(SubObjectPathWithSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247935"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1286 · prototype

```
Path. SetPath(SubObjectPathWithTrailingDot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247936"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1290 · prototype

```
Path. SetPath(SubObjectPathWithTrailingSeparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247937"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1294 · prototype

```
Path. SetPath(PathWithoutAssetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247938"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1298 · prototype

```
Path. SetPath(SubObjectPathWithDot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247939"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1308 · prototype

```
Path. SetPath(LongPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247940"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1318 · prototype

```
Path. SetPath(LongPathWithSeparatorInWrongPlace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247941"></a>

## SetPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1328 · prototype

```
Path. SetPath(LongPathWithConsecutiveDelimiters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247942"></a>

## SoftPath

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1340 · prototype

```
FSoftObjectPath SoftPath(TestOriginalPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247943"></a>

## FixupForPIE

Source/Runtime/CoreUObject/Private/UObject/SoftObjectPath.cpp, строка 1341 · prototype

```
SoftPath. FixupForPIE(PieInstanceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1247944"></a>

## UE::Reflection::DoesSparseClassDataOverrideArchetype

Source/Runtime/CoreUObject/Private/UObject/SparseClassDataUtils.cpp, строка 8 · function

```
bool UE::Reflection::DoesSparseClassDataOverrideArchetype(const UClass * Class,const TFunctionRef<bool (FProperty *)> & Filter)
```

Границы Ctags · строки 8–38

```
10 Объявляет — const UScriptStruct* SparseClassDataStruct = Class->GetSparseClassDataStruct();
11 Объявляет — const void* SCD = const_cast<UClass*>(Class)->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull);
12 Если (SparseClassDataStruct == nullptr || SCD == nullptr)
15   Возвращает false
18 Если (SparseClassDataStruct != Class->GetSparseClassDataArchetypeStruct())
20   Возвращает true
23 Объявляет — const void* ArchetypeSCD = Class->GetArchetypeForSparseClassData();
24 Если (!ArchetypeSCD)
26   Возвращает true
29 Цикл — for (TFieldIterator<FProperty> It(SparseClassDataStruct); It; ++It)
31   Если (Filter(*It) && !It->Identical_InContainer(ArchetypeSCD, SCD))
33     Возвращает true
37 Возвращает false
```

<a id="sym-1247945"></a>

## FSparseDelegateStorage::FObjectListener::~FObjectListener

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 14 · function

```
FSparseDelegateStorage::FObjectListener::~FObjectListener()
```

Границы Ctags · строки 14–21

```
17 Если (!IsEngineExitRequested())
19   Вызывает DisableListener()
```

<a id="sym-1247946"></a>

## FSparseDelegateStorage::FObjectListener::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 23 · function

```
void FSparseDelegateStorage::FObjectListener::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

Границы Ctags · строки 23–31

```
25 Объявляет — UE::TScopeLock SparseDelegateMapLock(FSparseDelegateStorage::SparseDelegateMapCritical);
26 Вызывает FSparseDelegateStorage::SparseDelegates.Remove(Object)
27 Если (FSparseDelegateStorage::SparseDelegates.Num() == 0)
29   Вызывает DisableListener()
```

<a id="sym-1247947"></a>

## FSparseDelegateStorage::FObjectListener::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 33 · function

```
void FSparseDelegateStorage::FObjectListener::OnUObjectArrayShutdown()
```

Границы Ctags · строки 33–38

```
35 Объявляет — UE::TScopeLock SparseDelegateMapLock(FSparseDelegateStorage::SparseDelegateMapCritical);
36 Вызывает FSparseDelegateStorage::SparseDelegates.Empty()
37 Вызывает DisableListener()
```

<a id="sym-1247948"></a>

## FSparseDelegateStorage::FObjectListener::EnableListener

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 40 · function

```
void FSparseDelegateStorage::FObjectListener::EnableListener()
```

Передаёт управление GUObjectArray.AddUObjectDeleteListener с аргументами this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 40–43

```
42 Вызывает GUObjectArray.AddUObjectDeleteListener(this)
```

<a id="sym-1247949"></a>

## FSparseDelegateStorage::FObjectListener::DisableListener

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 45 · function

```
void FSparseDelegateStorage::FObjectListener::DisableListener()
```

Передаёт управление GUObjectArray.RemoveUObjectDeleteListener с аргументами this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 45–48

```
47 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1247950"></a>

## FSparseDelegateStorage::RegisterDelegateOffset

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 50 · function

```
void FSparseDelegateStorage::RegisterDelegateOffset(const UObject * OwningObject,const FName DelegateName,const size_t DelegateOffsetToOwner)
```

AST · строки 50–54

```
52 Вызывает check(OwningObject)
53 Вызывает SparseDelegateObjectOffsets.Add(TPair<FName,FName>(OwningObject->GetClass()->GetFName(), DelegateName), DelegateOffsetToOwner)
```

<a id="sym-1247951"></a>

## FSparseDelegateStorage::ResolveSparseDelegate

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 56 · function

```
FSparseDelegate * FSparseDelegateStorage::ResolveSparseDelegate(const UObject * OwningObject,const FName DelegateName)
```

AST · строки 56–73

```
58 Объявляет — const UClass* OwningClass = OwningObject->GetClass();
59 Цикл с условием — while (OwningClass)
61   Если (OwningClass->HasAnyClassFlags(CLASS_Native) && !OwningClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
63     Если (size_t* DelegateOffset = SparseDelegateObjectOffsets.Find(TPair<FName, FName>(OwningClass->GetFName(), DelegateName)))
65       Возвращает reinterpret_cast<FSparseDelegate*>((uint8*)OwningObject + *DelegateOffset)
69   Записывает в OwningClass значение OwningClass->GetSuperClass()
71 Вызывает check(false)
72 Возвращает nullptr
```

<a id="sym-1247952"></a>

## FSparseDelegateStorage::ResolveSparseOwner

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 75 · function

```
UObject * FSparseDelegateStorage::ResolveSparseOwner(const FSparseDelegate & SparseDelegate,const FName OwningClassName,const FName DelegateName)
```

AST · строки 75–83

```
77 Если (size_t* DelegateOffset = SparseDelegateObjectOffsets.Find(TPair<FName, FName>(OwningClassName, DelegateName)))
79   Возвращает reinterpret_cast<UObject*>((uint8*)&SparseDelegate - *DelegateOffset)
81 Вызывает check(false)
82 Возвращает nullptr
```

<a id="sym-1247953"></a>

## FSparseDelegateStorage::GetMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 85 · function

```
FMulticastScriptDelegate * FSparseDelegateStorage::GetMulticastDelegate(const UObject * DelegateOwner,const FName DelegateName)
```

AST · строки 85–97

```
87 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
89 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
91   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
93     Возвращает MulticastDelegatePtr->Get()
96 Возвращает nullptr
```

<a id="sym-1247954"></a>

## FSparseDelegateStorage::GetSharedMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 99 · function

```
TSharedPtr<FMulticastScriptDelegate> FSparseDelegateStorage::GetSharedMulticastDelegate(const UObject * DelegateOwner,const FName DelegateName)
```

AST · строки 99–112

```
101 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
103 Объявляет — TSharedPtr<FMulticastScriptDelegate> Result;
104 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
106   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
108     Записывает в Result значение *MulticastDelegatePtr
111 Возвращает Result
```

<a id="sym-1247955"></a>

## FSparseDelegateStorage::SetMulticastDelegate

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 114 · function

```
void FSparseDelegateStorage::SetMulticastDelegate(const UObject * DelegateOwner,const FName DelegateName,FMulticastScriptDelegate Delegate)
```

AST · строки 114–132

```
116 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
118 Если (SparseDelegates.Num() == 0)
120   Вызывает SparseDelegateObjectListener.EnableListener()
123 Объявляет — FSparseDelegateMap& DelegateMap = SparseDelegates.FindOrAdd(DelegateOwner);
124 Объявляет — TSharedPtr<FMulticastScriptDelegate>& MulticastDelegate = DelegateMap.FindOrAdd(DelegateName);
126 Если (!MulticastDelegate.IsValid())
128   Записывает в MulticastDelegate значение MakeShared<FMulticastScriptDelegate>()
131 Записывает в *MulticastDelegate значение MoveTemp(Delegate)
```

<a id="sym-1247956"></a>

## FSparseDelegateStorage::Add

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 134 · function

```
bool FSparseDelegateStorage::Add(const UObject * DelegateOwner,const FName DelegateName,FScriptDelegate Delegate)
```

AST · строки 134–158

```
136 Объявляет — bool bDelegateWasBound = false;
137 Если (Delegate.IsBound())
139   Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
141   Если (SparseDelegates.Num() == 0)
143     Вызывает SparseDelegateObjectListener.EnableListener()
146   Объявляет — FSparseDelegateMap& DelegateMap = SparseDelegates.FindOrAdd(DelegateOwner);
147   Объявляет — TSharedPtr<FMulticastScriptDelegate>& MulticastDelegate = DelegateMap.FindOrAdd(DelegateName);
149   Если (!MulticastDelegate.IsValid())
151     Записывает в MulticastDelegate значение MakeShared<FMulticastScriptDelegate>()
154   Вызывает MulticastDelegate->Add(MoveTemp(Delegate))
155   Записывает в bDelegateWasBound значение true
157 Возвращает bDelegateWasBound
```

<a id="sym-1247957"></a>

## FSparseDelegateStorage::AddUnique

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 160 · function

```
bool FSparseDelegateStorage::AddUnique(const UObject * DelegateOwner,const FName DelegateName,FScriptDelegate Delegate)
```

AST · строки 160–184

```
162 Объявляет — bool bDelegateWasBound = false;
163 Если (Delegate.IsBound())
165   Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
167   Если (SparseDelegates.Num() == 0)
169     Вызывает SparseDelegateObjectListener.EnableListener()
172   Объявляет — FSparseDelegateMap& DelegateMap = SparseDelegates.FindOrAdd(DelegateOwner);
173   Объявляет — TSharedPtr<FMulticastScriptDelegate>& MulticastDelegate = DelegateMap.FindOrAdd(DelegateName);
175   Если (!MulticastDelegate.IsValid())
177     Записывает в MulticastDelegate значение MakeShared<FMulticastScriptDelegate>()
180   Вызывает MulticastDelegate->AddUnique(MoveTemp(Delegate))
181   Записывает в bDelegateWasBound значение true
183 Возвращает bDelegateWasBound
```

<a id="sym-1247958"></a>

## FSparseDelegateStorage::Contains

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 186 · function

```
bool FSparseDelegateStorage::Contains(const UObject * DelegateOwner,const FName DelegateName,const FScriptDelegate & Delegate)
```

AST · строки 186–203

```
188 Объявляет — bool bContainsDelegate = false;
189 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
191 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
193   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
195     Если (FMulticastScriptDelegate* MulticastDelegate = MulticastDelegatePtr->Get())
197       Записывает в bContainsDelegate значение MulticastDelegate->Contains(Delegate)
202 Возвращает bContainsDelegate
```

<a id="sym-1247959"></a>

## FSparseDelegateStorage::Contains

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 205 · function

```
bool FSparseDelegateStorage::Contains(const UObject * DelegateOwner,const FName DelegateName,const UObject * InObject,FName InFunctionName)
```

AST · строки 205–221

```
207 Объявляет — bool bContainsDelegate = false;
208 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
210 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
212   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
214     Если (FMulticastScriptDelegate* MulticastDelegate = MulticastDelegatePtr->Get())
216       Записывает в bContainsDelegate значение MulticastDelegate->Contains(InObject, InFunctionName)
220 Возвращает bContainsDelegate
```

<a id="sym-1247960"></a>

## FSparseDelegateStorage::Remove

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 223 · function

```
bool FSparseDelegateStorage::Remove(const UObject * DelegateOwner,const FName DelegateName,const FScriptDelegate & Delegate)
```

AST · строки 223–257

```
225 Объявляет — bool bSparseDelegateBound = false;
226 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
228 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
230   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
232     Если (FMulticastScriptDelegate* MulticastDelegate = MulticastDelegatePtr->Get())
234       Вызывает MulticastDelegate->Remove(Delegate)
235       Записывает в bSparseDelegateBound значение MulticastDelegate->IsBound()
236       Если (!bSparseDelegateBound)
238         Вызывает DelegateMap->Remove(DelegateName)
241     Иначе
243       Вызывает DelegateMap->Remove(DelegateName)
246   Если (DelegateMap->Num() == 0)
248     Вызывает SparseDelegates.Remove(DelegateOwner)
249     Если (SparseDelegates.Num() == 0)
251       Вызывает SparseDelegateObjectListener.DisableListener()
256 Возвращает bSparseDelegateBound
```

<a id="sym-1247961"></a>

## FSparseDelegateStorage::Remove

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 259 · function

```
bool FSparseDelegateStorage::Remove(const UObject * DelegateOwner,const FName DelegateName,const UObject * InObject,FName InFunctionName)
```

AST · строки 259–293

```
261 Объявляет — bool bSparseDelegateBound = false;
262 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
264 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
266   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
268     Если (FMulticastScriptDelegate* MulticastDelegate = MulticastDelegatePtr->Get())
270       Вызывает MulticastDelegate->Remove(InObject, InFunctionName)
271       Записывает в bSparseDelegateBound значение MulticastDelegate->IsBound()
272       Если (!bSparseDelegateBound)
274         Вызывает DelegateMap->Remove(DelegateName)
277     Иначе
279       Вызывает DelegateMap->Remove(DelegateName)
282   Если (DelegateMap->Num() == 0)
284     Вызывает SparseDelegates.Remove(DelegateOwner)
285     Если (SparseDelegates.Num() == 0)
287       Вызывает SparseDelegateObjectListener.DisableListener()
292 Возвращает bSparseDelegateBound
```

<a id="sym-1247962"></a>

## FSparseDelegateStorage::RemoveAll

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 295 · function

```
bool FSparseDelegateStorage::RemoveAll(const UObject * DelegateOwner,const FName DelegateName,const UObject * UserObject)
```

AST · строки 295–328

```
297 Объявляет — bool bSparseDelegateBound = false;
298 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
300 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
302   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
304     Если (FMulticastScriptDelegate* MulticastDelegate = MulticastDelegatePtr->Get())
306       Вызывает MulticastDelegate->RemoveAll(UserObject)
307       Записывает в bSparseDelegateBound значение MulticastDelegate->IsBound()
308       Если (!bSparseDelegateBound)
310         Вызывает DelegateMap->Remove(DelegateName)
313     Иначе
315       Вызывает DelegateMap->Remove(DelegateName)
318   Если (DelegateMap->Num() == 0)
320     Вызывает SparseDelegates.Remove(DelegateOwner)
321     Если (SparseDelegates.Num() == 0)
323       Вызывает SparseDelegateObjectListener.DisableListener()
327 Возвращает bSparseDelegateBound
```

<a id="sym-1247963"></a>

## FSparseDelegateStorage::Clear

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 330 · function

```
void FSparseDelegateStorage::Clear(const UObject * DelegateOwner,const FName DelegateName)
```

AST · строки 330–352

```
332 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
333 Если (FSparseDelegateMap* DelegateMap = SparseDelegates.Find(DelegateOwner))
335   Если (TSharedPtr<FMulticastScriptDelegate>* MulticastDelegatePtr = DelegateMap->Find(DelegateName))
337     Если (FMulticastScriptDelegate* MulticastDelegate = MulticastDelegatePtr->Get())
339       Вызывает MulticastDelegate->Clear()
341     Вызывает DelegateMap->Remove(DelegateName)
343   Если (DelegateMap->Num() == 0)
345     Вызывает SparseDelegates.Remove(DelegateOwner)
346     Если (SparseDelegates.Num() == 0)
348       Вызывает SparseDelegateObjectListener.DisableListener()
```

<a id="sym-1247964"></a>

## FSparseDelegateStorage::SparseDelegateReport

Source/Runtime/CoreUObject/Private/UObject/SparseDelegate.cpp, строка 360 · function

```
void FSparseDelegateStorage::SparseDelegateReport(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 360–473

```
362 Объявляет — UClass* ObjectType = nullptr;
363 Объявляет — FName ObjectName = NAME_None;
364 Объявляет — FName DelegateName = NAME_None;
365 Объявляет — bool bSummary = true;
366 Объявляет — bool bArgumentError = false;
368 Перебор — for (const FString& Arg : Args)
370   Если (Arg == TEXT("-details"))
372     Записывает в bSummary значение false
374   Иначе
374     Если (Arg.StartsWith(TEXT("name=")))
376       Объявляет — FString ObjName;
377       Вызывает Arg.Split(TEXT("="), nullptr, &ObjName, ESearchCase::CaseSensitive)
378       Записывает в ObjectName значение FName(*ObjName, EFindName::FNAME_Find)
379       Если (ObjectName.IsNone())
381         Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Invalid object name"))
382         Записывает в bArgumentError значение true
385     Иначе
385       Если (Arg.StartsWith(TEXT("delegate=")))
387         Объявляет — FString DelegateNameStr;
388         Вызывает Arg.Split(TEXT("="), nullptr, &DelegateNameStr, ESearchCase::CaseSensitive)
389         Записывает в DelegateName значение FName(*DelegateNameStr, EFindName::FNAME_Find)
390         Если (DelegateName.IsNone())
392           Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Invalid delegate name"))
393           Записывает в bArgumentError значение true
396       Иначе
396         Если (Arg.StartsWith(TEXT("class=")))
398           Объявляет — FString ClassName;
399           Вызывает Arg.Split(TEXT("="), nullptr, &ClassName, ESearchCase::CaseSensitive)
400           Записывает в ObjectType значение UClass::TryFindTypeSlow<UClass>(ClassName)
401           Если (ObjectType == nullptr)
403             Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("No class of specified name found."))
404             Записывает в bArgumentError значение true
409 Если (bArgumentError)
411   Завершает вызов без значения
414 Объявляет — TArray<FString> Details;
415 Объявляет — uint32 BoundObjects = 0;
416 Объявляет — uint32 BoundDelegates = 0;
419 Объявляет — UE::TScopeLock SparseDelegateMapLock(SparseDelegateMapCritical);
420 Перебор — for (const TPair<const UObjectBase*, FSparseDelegateMap>& ObjectAnnotation : SparseDelegates)
422   Объявляет — const UObject* Object = static_cast<const UObject*>(ObjectAnnotation.Key);
423   Если (ObjectName.IsNone() || Object->GetFName() == ObjectName)
425     Если (ObjectType == nullptr || Object->IsA(ObjectType))
427       Если (!bSummary)
429         Вызывает Details.Add(FString::Printf(TEXT("%s"), *Object->GetPathName()))
431       Операция — ++BoundObjects
432       Если (DelegateName.IsNone())
434         Обновляет BoundDelegates операцией += с ObjectAnnotation.Value.Num()
435         Если (!bSummary)
437           Перебор — for (const TPair<FName, TSharedPtr<FMulticastScriptDelegate>>& BoundDelegate : ObjectAnnotation.Value)
439             Вызывает Details.Add(FString::Printf(TEXT("   %s"), *BoundDelegate.Key.ToString()))
443       Иначе
443         Если (ObjectAnnotation.Value.Contains(DelegateName))
445           Операция — ++BoundDelegates
451 Объявляет — FString SummaryString = "Bound Sparse Delegates";
452 Если (ObjectType)
454   Обновляет SummaryString операцией += с FString::Printf(TEXT(" - Class=%s"), *ObjectType->GetName())
456 Если (!ObjectName.IsNone())
458   Обновляет SummaryString операцией += с FString::Printf(TEXT(" - Name=%s"), *ObjectName.ToString())
460 Если (!DelegateName.IsNone())
462   Обновляет SummaryString операцией += с FString::Printf(TEXT(" - Delegate=%s"), *DelegateName.ToString())
465 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("%s"), *SummaryString)
466 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Objects: %d"), BoundObjects)
467 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Delegates: %d"), BoundDelegates)
468 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("------------------------------------------------------------------------"))
469 Перебор — for (const FString& Detail : Details)
471   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("%s"), *Detail)
```

<a id="sym-1247965"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 27 · function

```
IMPLEMENT_FIELD(UE_STRPROPERTY_CLASS)
```

Границы Ctags · строки 27–32

```
31 Пустое тело функции.
```

<a id="sym-1247966"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 34 · function

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(FFieldVariant InOwner,const UECodeGen_Private::UE_STRPROPERTY_PROPERTYPARAMSSTRUCT & Prop)
```

AST · строки 34–37

```
35 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
36 Пустое тело функции.
```

<a id="sym-1247967"></a>

## UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 40 · function

```
UE_STRPROPERTY_CLASS::UE_STRPROPERTY_CLASS(UField * InField)
```

AST · строки 40–43

```
41 Инициализирует — : Super(InField)
42 Пустое тело функции.
```

<a id="sym-1247968"></a>

## UE_STRPROPERTY_CLASS::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 46 · function

```
EConvertFromTypeResult UE_STRPROPERTY_CLASS::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 46–88

```
48 Если (GetClass()->GetFName() == Tag.Type)
50   Возвращает EConvertFromTypeResult::UseSerializeItem
54 Если (Tag.Type==NAME_TextProperty)
56   Объявляет — FText Text;
57   Операция — Slot << Text
58   Объявляет — const UE_STRPROPERTY_STRINGTYPE String(FTextInspector::GetSourceString(Text) ? *FTextInspector::GetSourceString(Text) : TEXT(""));
59   Вызывает SetPropertyValue_InContainer(Data, String, Tag.ArrayIndex)
61 Иначе
61   Если (Tag.Type==NAME_StrProperty)
63     Объявляет — FString SavedStr;
64     Операция — Slot << SavedStr
65     Объявляет — const UE_STRPROPERTY_STRINGTYPE ConvertedString(SavedStr);
66     Вызывает SetPropertyValue_InContainer(Data, ConvertedString, Tag.ArrayIndex)
68   Иначе
68     Если (Tag.Type==NAME_Utf8StrProperty)
70       Объявляет — FUtf8String SavedStr;
71       Операция — Slot << SavedStr
72       Объявляет — const UE_STRPROPERTY_STRINGTYPE ConvertedString(SavedStr);
73       Вызывает SetPropertyValue_InContainer(Data, ConvertedString, Tag.ArrayIndex)
75     Иначе
75       Если (Tag.Type==NAME_AnsiStrProperty)
77         Объявляет — FAnsiString SavedStr;
78         Операция — Slot << SavedStr
79         Объявляет — const UE_STRPROPERTY_STRINGTYPE ConvertedString(SavedStr);
80         Вызывает SetPropertyValue_InContainer(Data, ConvertedString, Tag.ArrayIndex)
82       Иначе
84         Возвращает EConvertFromTypeResult::CannotConvert
87 Возвращает EConvertFromTypeResult::Converted
```

<a id="sym-1247969"></a>

## UE_STRPROPERTY_CLASS::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 90 · function

```
void UE_STRPROPERTY_CLASS::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 90–114

```
92 Объявляет — UE_STRPROPERTY_STRINGTYPE StringValue;
93 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
95   Вызывает GetValue_InContainer(PropertyValueOrContainer, &StringValue)
97 Иначе
99   Записывает в StringValue значение *(UE_STRPROPERTY_STRINGTYPE*)PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType)
102 Если (!(PortFlags & PPF_Delimited))
104   Обновляет ValueStr операцией += с StringValue
106 Иначе
106   Если ( StringValue.Len() > 0 )
108     Обновляет ValueStr операцией += с UE_STRPROPERTY_STRINGTYPE::Printf( CHARTEXT(UE_STRPROPERTY_STRINGTYPE::FmtCharType, "\"%s\""), *StringValue.ReplaceCharWithEscapedChar() )
110   Иначе
112     Обновляет ValueStr операцией += с CHARTEXT(UE_STRPROPERTY_STRINGTYPE::ElementType, "\"\"")
```

<a id="sym-1247970"></a>

## UE_STRPROPERTY_CLASS::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 115 · function

```
const TCHAR * UE_STRPROPERTY_CLASS::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 115–156

```
117 Объявляет — UE_STRPROPERTY_STRINGTYPE ImportedText;
118 Если ( !(PortFlags & PPF_Delimited) )
120   Записывает в ImportedText значение Buffer
123   Обновляет Buffer операцией += с FCString::Strlen(Buffer)
125 Иначе
128   Если (*Buffer != TCHAR('"'))
130     Вызывает ErrorText->Logf(TEXT("Missing opening '\"' in string property value: %s"), Buffer)
131     Возвращает NULL
133   Объявляет — const TCHAR* Start = Buffer;
134   Объявляет — FString Temp;
135   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, Temp)
136   Если (Buffer == NULL)
138     Возвращает NULL
140   Если (Buffer > Start && Buffer[-1] != TCHAR('"'))
142     Вызывает ErrorText->Logf(TEXT("Missing terminating '\"' in string property value: %s"), Start)
143     Возвращает NULL
145   Записывает в ImportedText значение UE_STRPROPERTY_STRINGTYPE(MoveTemp(Temp))
147 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
149   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, ImportedText)
151 Иначе
153   Записывает в *(UE_STRPROPERTY_STRINGTYPE*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType) значение MoveTemp(ImportedText)
155 Возвращает Buffer
```

<a id="sym-1247971"></a>

## UE_STRPROPERTY_CLASS::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/StrProperty.cpp.inl, строка 158 · function

```
uint32 UE_STRPROPERTY_CLASS::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 158–161

```
160 Возвращает GetTypeHash(*(const UE_STRPROPERTY_STRINGTYPE*)Src)
```

<a id="sym-1247972"></a>

## UEStrongObjectPtr_Private::ReleaseUObject

Source/Runtime/CoreUObject/Private/UObject/StrongObjectPtr.cpp, строка 10 · function

```
void UEStrongObjectPtr_Private::ReleaseUObject(const UObject * InObject)
```

AST · строки 10–16

```
12 Если (!GExitPurge)
14   Вызывает InObject->ReleaseRef()
```

<a id="sym-1247973"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 6 · function

```
FStructOnScope::FStructOnScope()
```

AST · строки 6–10

```
7 Инициализирует — : SampleStructMemory(nullptr) , OwnsMemory(false)
9 Пустое тело функции.
```

<a id="sym-1247974"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 12 · function

```
FStructOnScope::FStructOnScope(const UStruct * InScriptStruct)
```

AST · строки 12–18

```
13 Инициализирует — : ScriptStruct(InScriptStruct) , SampleStructMemory(nullptr) , OwnsMemory(false)
17 Вызывает Initialize()
```

<a id="sym-1247975"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 20 · function

```
FStructOnScope::FStructOnScope(const UStruct * InScriptStruct,uint8 * InData)
```

AST · строки 20–25

```
21 Инициализирует — : ScriptStruct(InScriptStruct) , SampleStructMemory(InData) , OwnsMemory(false)
24 Пустое тело функции.
```

<a id="sym-1247976"></a>

## FStructOnScope::FStructOnScope

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 27 · function

```
FStructOnScope::FStructOnScope(FStructOnScope && InOther)
```

AST · строки 27–35

```
29 Записывает в ScriptStruct значение InOther.ScriptStruct
30 Записывает в SampleStructMemory значение InOther.SampleStructMemory
31 Записывает в OwnsMemory значение InOther.OwnsMemory
33 Записывает в InOther.OwnsMemory значение false
34 Вызывает InOther.Reset()
```

<a id="sym-1247977"></a>

## FStructOnScope::~FStructOnScope

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 37 · function

```
FStructOnScope::~FStructOnScope()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Destroy()
```

<a id="sym-1247978"></a>

## FStructOnScope::GetPackage

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 43 · function

```
UPackage * FStructOnScope::GetPackage() const
```

Возвращает результат Package.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Package.Get()
```

<a id="sym-1247979"></a>

## FStructOnScope::SetPackage

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 48 · function

```
void FStructOnScope::SetPackage(UPackage * InPackage)
```

Выполняет присваивание Package из InPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в Package значение InPackage
```

<a id="sym-1247980"></a>

## FStructOnScope::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/StructOnScope.cpp, строка 53 · function

```
void FStructOnScope::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 53–67

```
55 Если (!SampleStructMemory)
57   Завершает вызов без значения
62 Если (const UScriptStruct* ResolvedPtr = CastChecked<UScriptStruct>(ScriptStruct.GetEvenIfUnreachable()))
64   Объявляет — TWeakObjectPtr<const UScriptStruct>& StructPointer = reinterpret_cast<TWeakObjectPtr<const UScriptStruct>&>(ScriptStruct);
65   Вызывает Collector.AddReferencedObjects(StructPointer, SampleStructMemory)
```

<a id="sym-1247981"></a>

## UE::FStructPostLoadContext::Get

Source/Runtime/CoreUObject/Private/UObject/StructPostLoadContext.cpp, строка 14 · function

```
FStructPostLoadContext & UE::FStructPostLoadContext::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает GStructPostLoadContext
```

<a id="sym-1247982"></a>

## UE::FStructPostLoadContext::RequestPostLoad

Source/Runtime/CoreUObject/Private/UObject/StructPostLoadContext.cpp, строка 19 · function

```
bool UE::FStructPostLoadContext::RequestPostLoad(TNotNull<const FUObjectSerializeContext * > Context)
```

AST · строки 19–38

```
21 Если (Context->SerializedObject)
23   Объявляет — FAnnotation Annotation = Annotations.GetAndRemoveAnnotation(Context->SerializedObject);
24   Если (Context->SerializedPropertyPath.GetSegmentCount() == 1 && Context->SerializedPropertyPath.GetSegment(0).Index == INDEX_NONE)
27     Вызывает Annotation.StructPaths.Add(Context->SerializedPropertyPath)
29   Иначе
31     Записывает в Annotation.bHasInvalidPropertyPathName значение true
34   Вызывает Annotations.AddAnnotation(Context->SerializedObject, MoveTemp(Annotation))
35   Возвращает true
37 Возвращает false
```

<a id="sym-1247983"></a>

## UE::FStructPostLoadContext::OnPostLoad

Source/Runtime/CoreUObject/Private/UObject/StructPostLoadContext.cpp, строка 40 · function

```
void UE::FStructPostLoadContext::OnPostLoad(TNotNull<UObjectBase * > Object)
```

AST · строки 40–79

```
42 Объявляет — const UE::FStructPostLoadContext::FAnnotation Annotation = Annotations.GetAndRemoveAnnotation(Object);
43 Если (!Annotation.IsDefault())
45   Объявляет — auto CallPostLoad = [](const FStructProperty* Property, void* PropertyValue) { UScriptStruct::ICppStructOps* TheCppStructOps = Property->Struct->GetCppStructOps(); check(TheCppStructOps); TheCppStructOps->PostLoad(PropertyValue); };
52   Если (!Annotation.bHasInvalidPropertyPathName)
54     Перебор — for (const FPropertyPathName& PathName : Annotation.StructPaths)
56       Объявляет — const FProperty* Property = Object->GetClass()->FindPropertyByName(PathName.GetSegment(0).Name);
57       Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(Property);
58       Если (ensure(StructProperty))
60         Объявляет — UObjectBase* Container = Object;
61         Объявляет — void* PropertyValue = StructProperty->ContainerPtrToValuePtr<void>(Container);
62         Вызывает CallPostLoad(StructProperty, PropertyValue)
66   Иначе
68     Цикл — for (TPropertyValueIterator<FStructProperty> It(Object->GetClass(), Object); It; ++It)
70       Объявляет — const FStructProperty* Property = It.Key();
71       Если (Property->Struct->StructFlags & STRUCT_PostLoad)
73         Объявляет — void* PropertyValue = (void*)It.Value();
74         Вызывает CallPostLoad(Property, PropertyValue)
```

<a id="sym-1247984"></a>

## UE::FStructPostLoadContext::OnPostLoad::__anon8a8044420102

Source/Runtime/CoreUObject/Private/UObject/StructPostLoadContext.cpp, строка 46 · function

```
UE::FStructPostLoadContext::OnPostLoad::__anon8a8044420102(const FStructProperty* Property, void* PropertyValue)
```

Лямбда AST · строки 46–50

```
45 Захват лямбды — []
47 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = Property->Struct->GetCppStructOps();
48 Вызывает check(TheCppStructOps)
49 Вызывает TheCppStructOps->PostLoad(PropertyValue)
```

<a id="sym-1247985"></a>

## FDeferredScriptLoader::FDeferredScriptLoader

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 22 · prototype

```
FDeferredScriptLoader::FDeferredScriptLoader(const FStructScriptLoader & RHS,UStruct * ScriptContainer)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247993)

<a id="sym-1247986"></a>

## FDeferredScriptLoader::Resolve

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 32 · prototype

```
bool FDeferredScriptLoader::Resolve(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247994)

Комментарий исходника

```
If the target script container is still valid, then this will load it 
with script bytecode from the supplied archiver (expects that the 
archiver is the same one that originally attempted to load the script).  

@param  Ar    The archiver that this script was originally supposed to load with.
@return True if the target was loaded with new bytecode, otherwise false.
```

<a id="sym-1247987"></a>

## FDeferredScriptTracker::FDeferredScriptTracker

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 47 · prototype

```
FDeferredScriptTracker::FDeferredScriptTracker()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247990)

<a id="sym-1247988"></a>

## FDeferredScriptTracker::AddDeferredScriptObject

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 57 · prototype

```
void FDeferredScriptTracker::AddDeferredScriptObject(FLinkerLoad * Linker,UStruct * TargetScriptContainer,const FStructScriptLoader & ScriptLoader)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247991)

Комментарий исходника

```
Stores the target struct along with the serialization offset, script 
size, etc. (so the script can be resolved at a later time).

@param  Linker					The loader responsible for serializing in the target struct's script.
@param  TargetScriptContainer    The struct that the script should ultimately be serialized into
@param  ScriptLoader				The script serialization helper that contains info on the script's serializtion offset (buffer size, etc.)
```

<a id="sym-1247989"></a>

## FDeferredScriptTracker::ResolveDeferredScripts

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 67 · prototype

```
int32 FDeferredScriptTracker::ResolveDeferredScripts(FLinkerLoad * Linker)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247992)

Комментарий исходника

```
Goes through every deferred script load associated with the specified 
linker and attempts to resolve each one (will fail to resolve any if the 
linker is still flagged with LOAD_DeferDependencyLoads).

@param  Linker    The linker that may have deferred script serialization (possibly for many functions).
@return The number of script loads that were successfully resolved.
```

<a id="sym-1247990"></a>

## FDeferredScriptTracker::FDeferredScriptTracker

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 80 · function

```
FDeferredScriptTracker::FDeferredScriptTracker()
```

Границы Ctags · строки 80–85

```
84 Пустое тело функции.
```

<a id="sym-1247991"></a>

## FDeferredScriptTracker::AddDeferredScriptObject

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 88 · function

```
void FDeferredScriptTracker::AddDeferredScriptObject(FLinkerLoad * Linker,UStruct * TargetScriptContainer,const FStructScriptLoader & ScriptLoader)
```

AST · строки 88–95

```
90 Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
91   Вызывает check(ResolvingLinker == nullptr)
94 Вызывает DeferredScriptLoads.Add(Linker, FDeferredScriptLoader(ScriptLoader, TargetScriptContainer))
```

<a id="sym-1247992"></a>

## FDeferredScriptTracker::ResolveDeferredScripts

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 98 · function

```
int32 FDeferredScriptTracker::ResolveDeferredScripts(FLinkerLoad * Linker)
```

AST · строки 98–129

```
100 Объявляет — FArchive& Ar = *Linker;
101 Если (FStructScriptLoader::ShouldDeferScriptSerialization(Ar))
103   Возвращает 0
106 Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
107   Объявляет — TGuardValue<FLinkerLoad*> ScopedResolvingLinker(ResolvingLinker, Linker);
110 Объявляет — TArray<FDeferredScriptLoader> DefferedLinkerScripts;
111 Вызывает DeferredScriptLoads.MultiFind(Linker, DefferedLinkerScripts)
114 Вызывает DeferredScriptLoads.Remove(Linker)
116 Объявляет — int64 const SerializationPosToRestore = Ar.Tell();
118 Объявляет — int32 ResolveCount = 0;
119 Перебор — for (FDeferredScriptLoader& DeferredScript : DefferedLinkerScripts)
121   Если (DeferredScript.Resolve(Ar))
123     Операция — ++ResolveCount
127 Вызывает Ar.Seek(SerializationPosToRestore)
128 Возвращает ResolveCount
```

<a id="sym-1247993"></a>

## FDeferredScriptLoader::FDeferredScriptLoader

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 132 · function

```
FDeferredScriptLoader::FDeferredScriptLoader(const FStructScriptLoader & RHS,UStruct * TargetScriptContainer)
```

AST · строки 132–136

```
133 Инициализирует — : FStructScriptLoader(RHS) , TargetScriptContainerPtr(TargetScriptContainer)
135 Пустое тело функции.
```

<a id="sym-1247994"></a>

## FDeferredScriptLoader::Resolve

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 139 · function

```
bool FDeferredScriptLoader::Resolve(FArchive & Ar)
```

AST · строки 139–146

```
141 Если (UStruct* Target = TargetScriptContainerPtr.Get())
143   Возвращает LoadStructWithScript(Target, Ar)
145 Возвращает false
```

<a id="sym-1247995"></a>

## FStructScriptLoader::FStructScriptLoader

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 153 · function

```
FStructScriptLoader::FStructScriptLoader(UStruct * TargetScriptContainer,FArchive & Ar)
```

AST · строки 153–172

```
154 Инициализирует — : BytecodeBufferSize(0) , SerializedScriptSize(0) , ScriptSerializationOffset(INDEX_NONE)
158 Если (!Ar.IsLoading())
160   Завершает вызов без значения
163 Операция — Ar << BytecodeBufferSize
164 Операция — Ar << SerializedScriptSize
166 Если (SerializedScriptSize > 0)
168   Записывает в ScriptSerializationOffset значение Ar.Tell()
171 Вызывает ClearScriptCode(TargetScriptContainer)
```

<a id="sym-1247996"></a>

## FStructScriptLoader::IsPrimed

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 175 · function

```
bool FStructScriptLoader::IsPrimed()
```

AST · строки 175–178

```
177 Возвращает (SerializedScriptSize > 0) && (ScriptSerializationOffset != INDEX_NONE)
```

<a id="sym-1247997"></a>

## FStructScriptLoader::ShouldDeferScriptSerialization

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 181 · function

```
bool FStructScriptLoader::ShouldDeferScriptSerialization(FArchive & Ar)
```

AST · строки 181–193

```
183 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
184   Если (Ar.IsLoading() && Ar.IsPersistent())
186     Если (auto Linker = Cast<FLinkerLoad>(Ar.GetLinker()))
188       Возвращает ((Linker->LoadFlags & LOAD_DeferDependencyLoads) != 0)
192 Возвращает false
```

<a id="sym-1247998"></a>

## FStructScriptLoader::LoadStructWithScript

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 196 · function

```
bool FStructScriptLoader::LoadStructWithScript(UStruct * DestScriptContainer,FArchive & Ar,bool bAllowDeferredSerialization)
```

AST с фрагментами · строки 196–299

```
198 Если (!Ar.IsLoading() || !IsPrimed() || GIsDuplicatingClassForReinstancing)
200   Возвращает false
203 Объявляет — bool const bIsLinkerLoader = Ar.IsPersistent() && (Ar.GetLinker() != nullptr);
204 Объявляет — int64 const ScriptEndOffset = ScriptSerializationOffset + SerializedScriptSize;
208 Объявляет — bool bSkipScriptSerialization = (Ar.UEVer() < VER_MIN_SCRIPTVM_UE4) || (Ar.LicenseeUEVer() < VER_MIN_SCRIPTVM_LICENSEEUE4);
209 Ветка препроцессора — #if WITH_EDITOR
210   Если (!bSkipScriptSerialization)
213     Если (!(GAllowCookedDataInEditorBuilds && Ar.GetLinker() && Ar.GetLinker()->LinkerRoot && Ar.GetLinker()->LinkerRoot->bIsCookedForEditor))
215       Объявляет — static const FBoolConfigValueHelper SkipByteCodeHelper(TEXT("StructSerialization"), TEXT("SkipByteCodeSerialization"));
218       Обновляет bSkipScriptSerialization операцией |= с (bool)SkipByteCodeHelper
222 Обновляет bSkipScriptSerialization операцией &= с bIsLinkerLoader
224 Если (bSkipScriptSerialization)
226   Объявляет — int32 TrackedBufferSize = BytecodeBufferSize;
227   Записывает в BytecodeBufferSize значение 0
228   Вызывает ClearScriptCode(DestScriptContainer)
229   Записывает в BytecodeBufferSize значение TrackedBufferSize
233   Вызывает Ar.Seek(ScriptEndOffset)
234   Возвращает false
237 Обновляет bAllowDeferredSerialization операцией &= с bIsLinkerLoader
238 Если (bAllowDeferredSerialization && ShouldDeferScriptSerialization(Ar))
240   Объявляет — FLinkerLoad* Linker = CastChecked<FLinkerLoad>(Ar.GetLinker());
241   Вызывает FDeferredScriptTracker::Get().AddDeferredScriptObject(Linker, DestScriptContainer, *this)
245   Вызывает Ar.Seek(ScriptEndOffset)
246   Возвращает false
249 Вызывает Ar.Seek(ScriptSerializationOffset)
250 Если (bIsLinkerLoader)
252   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // ScriptSHAHash is no longer supported; delete this if block when deleting it. auto LinkerLoad = CastChecked<FLinkerLoad>(Ar.GetLinker());
256   Объявляет — TArray<uint8> ShaScriptBuffer;
257   Вызывает ShaScriptBuffer.AddUninitialized(SerializedScriptSize)
259   Вызывает Ar.Serialize(ShaScriptBuffer.GetData(), SerializedScriptSize)
260   Вызывает ensure(ScriptEndOffset == Ar.Tell())
261   Вызывает LinkerLoad->UpdateScriptSHAKey(ShaScriptBuffer)
263   Вызывает Ar.Seek(ScriptSerializationOffset)
264   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
267 Вызывает DestScriptContainer->Script.Empty(BytecodeBufferSize)
268 Вызывает DestScriptContainer->Script.AddUninitialized(BytecodeBufferSize)
270 Объявляет — int32 BytecodeIndex = 0;
272 Объявляет — FPropertyProxyArchive PropertyAr(Ar, BytecodeIndex, DestScriptContainer);
273 Цикл с условием — while (BytecodeIndex < BytecodeBufferSize)
275   Вызывает DestScriptContainer->SerializeExpr(BytecodeIndex, PropertyAr)
278 Если (PropertyAr.UnresolvedProperties.Num())
280   Вызывает DestScriptContainer->SetUnresolvedScriptProperties(PropertyAr.UnresolvedProperties)
282 Иначе
285   Вызывает DestScriptContainer->DeleteUnresolvedScriptProperties()
288 Вызывает ensure(ScriptEndOffset == Ar.Tell())
289 Вызывает checkf(BytecodeIndex == BytecodeBufferSize, TEXT("'%s' script expression-count mismatch; Expected: %i, Got: %i"), *DestScriptContainer->GetName(), BytecodeBufferSize, BytecodeIndex)
291 Если (!GUObjectArray.IsDisregardForGC(DestScriptContainer))
293   Вызывает DestScriptContainer->ScriptAndPropertyObjectReferences.Empty()
294   Вызывает DestScriptContainer->CollectBytecodeReferencedObjects(MutableView(DestScriptContainer->ScriptAndPropertyObjectReferences))
298 Возвращает true
```

<a id="sym-1247999"></a>

## FStructScriptLoader::ResolveDeferredScriptLoads

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 302 · function

```
int32 FStructScriptLoader::ResolveDeferredScriptLoads(FLinkerLoad * Linker)
```

AST · строки 302–305

```
304 Возвращает FDeferredScriptTracker::Get().ResolveDeferredScripts(Linker)
```

<a id="sym-1248000"></a>

## FStructScriptLoader::ClearScriptCode

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.cpp, строка 308 · function

```
void FStructScriptLoader::ClearScriptCode(UStruct * ScriptContainer)
```

AST · строки 308–312

```
310 Вызывает ScriptContainer->Script.Empty(BytecodeBufferSize)
311 Вызывает ScriptContainer->ScriptAndPropertyObjectReferences.Empty()
```

