# Записи 203001–204000

[По модулям](README.md) · [Предыдущий том](symbols-0203.md) · [Следующий том](symbols-0205.md)

<a id="sym-203001"></a>

## UVariantObjectBinding::SortCapturedProperties::__anonbe1f38dc0102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 235 · function

```
UVariantObjectBinding::SortCapturedProperties::__anonbe1f38dc0102(const UPropertyValue& A, const UPropertyValue& B)
```

Лямбда AST · строки 235–245

```
234 Захват лямбды — []
236 Объявляет — uint32 OrderA = A.GetDisplayOrder();
237 Объявляет — uint32 OrderB = B.GetDisplayOrder();
239 Если (OrderA == OrderB)
241   Возвращает A.GetFullDisplayString() < B.GetFullDisplayString()
244 Возвращает OrderA < OrderB
```

<a id="sym-203002"></a>

## UVariantObjectBinding::AddFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 249 · function

```
void UVariantObjectBinding::AddFunctionCallers(const TArray<FFunctionCaller> & InFunctionCallers)
```

AST · строки 249–254

```
251 Вызывает Modify()
253 Вызывает FunctionCallers.Append(InFunctionCallers)
```

<a id="sym-203003"></a>

## UVariantObjectBinding::GetFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 256 · function

```
TArray<FFunctionCaller> & UVariantObjectBinding::GetFunctionCallers()
```

Границы Ctags · строки 256–259

```
258 Возвращает FunctionCallers
```

<a id="sym-203004"></a>

## UVariantObjectBinding::GetFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 261 · function

```
const TArray<FFunctionCaller> & UVariantObjectBinding::GetFunctionCallers() const
```

Границы Ctags · строки 261–264

```
263 Возвращает FunctionCallers
```

<a id="sym-203005"></a>

## UVariantObjectBinding::RemoveFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 266 · function

```
void UVariantObjectBinding::RemoveFunctionCallers(const TArray<FFunctionCaller * > & InFunctionCallers)
```

AST · строки 266–279

```
268 Вызывает Modify()
270 Ветка препроцессора — #if WITH_EDITORONLY_DATA
274   Вызывает FunctionCallers.RemoveAll([&](const FFunctionCaller& Item) { return InFunctionCallers.Contains(&Item); })
```

<a id="sym-203006"></a>

## UVariantObjectBinding::RemoveFunctionCallers::__anonbe1f38dc0202

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 275 · function

```
UVariantObjectBinding::RemoveFunctionCallers::__anonbe1f38dc0202(const FFunctionCaller& Item)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&]
276 Возвращает InFunctionCallers.Contains(&Item)
```

<a id="sym-203007"></a>

## __anonbe1f38dc0311::IsNonRefObjectParamNamed

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 283 · function

```
FObjectProperty * __anonbe1f38dc0311::IsNonRefObjectParamNamed(FProperty * Prop,FName ExpectedName)
```

AST · строки 283–299

```
285 Объявляет — FObjectProperty* ObjProp = CastField<FObjectProperty>(Prop);
286 Если (!ObjProp)
288   Возвращает nullptr
290 Если (ObjProp->GetFName() != ExpectedName)
292   Возвращает nullptr
294 Если ((ObjProp->GetPropertyFlags() & CPF_ReferenceParm) != 0)
296   Возвращает nullptr
298 Возвращает ObjProp
```

<a id="sym-203008"></a>

## __anonbe1f38dc0311::IsNonRefNameToStringMapParam

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 301 · function

```
bool __anonbe1f38dc0311::IsNonRefNameToStringMapParam(FProperty * Prop,FName ExpectedName)
```

AST · строки 301–321

```
303 Объявляет — FMapProperty* MapProp = CastField<FMapProperty>(Prop);
304 Если (!MapProp)
306   Возвращает false
308 Если (MapProp->GetFName() != ExpectedName)
310   Возвращает false
312 Если ((MapProp->GetPropertyFlags() & CPF_ReferenceParm) != 0)
314   Возвращает false
317 Объявляет — const FNameProperty* KeyProp = CastField<FNameProperty>(MapProp->KeyProp);
318 Объявляет — const FStrProperty* ValueProp = CastField<FStrProperty>(MapProp->ValueProp);
320 Возвращает (KeyProp != nullptr) && (ValueProp != nullptr)
```

<a id="sym-203009"></a>

## __anonbe1f38dc0311::ValidateTwoParamSignature

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 323 · function

```
bool __anonbe1f38dc0311::ValidateTwoParamSignature(UFunction * InFunc,UClass * & OutExpectedTargetClass)
```

AST · строки 323–339

```
325 Записывает в OutExpectedTargetClass значение nullptr
326 Объявляет — FProperty* P0 = InFunc ? InFunc->PropertyLink : nullptr;
327 Объявляет — FProperty* P1 = P0 ? P0->PropertyLinkNext : nullptr;
328 Объявляет — FObjectProperty* TargetProp = IsNonRefObjectParamNamed(P0, TARGET_PIN_NAME);
329 Если (!TargetProp || !P1 || P1->PropertyLinkNext)
331   Возвращает false
333 Если (!IsNonRefNameToStringMapParam(P1, TEXT("Arguments")))
335   Возвращает false
337 Записывает в OutExpectedTargetClass значение TargetProp->PropertyClass
338 Возвращает true
```

<a id="sym-203010"></a>

## __anonbe1f38dc0311::ValidateFiveParamSignature

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 341 · function

```
bool __anonbe1f38dc0311::ValidateFiveParamSignature(UFunction * InFunc,UClass * & OutExpectedTargetClass)
```

AST · строки 341–378

```
343 Записывает в OutExpectedTargetClass значение nullptr
344 Объявляет — FProperty* P0 = InFunc ? InFunc->PropertyLink : nullptr;
345 Объявляет — FProperty* P1 = P0 ? P0->PropertyLinkNext : nullptr;
346 Объявляет — FProperty* P2 = P1 ? P1->PropertyLinkNext : nullptr;
347 Объявляет — FProperty* P3 = P2 ? P2->PropertyLinkNext : nullptr;
348 Объявляет — FProperty* P4 = P3 ? P3->PropertyLinkNext : nullptr;
349 Объявляет — FObjectProperty* TargetProp = IsNonRefObjectParamNamed(P0, TARGET_PIN_NAME);
350 Объявляет — const FObjectProperty* LVSProp = CastField<FObjectProperty>(P1);
351 Объявляет — const FObjectProperty* VSProp = CastField<FObjectProperty>(P2);
352 Объявляет — const FObjectProperty* VProp = CastField<FObjectProperty>(P3);
353 Если (!TargetProp || !LVSProp || !VSProp || !VProp || !P4 || P4->PropertyLinkNext)
355   Возвращает false
357 Если ((LVSProp->GetPropertyFlags() & CPF_ReferenceParm) != 0 || (LVSProp->PropertyClass != ULevelVariantSets::StaticClass()))
360   Возвращает false
362 Если ((VSProp->GetPropertyFlags() & CPF_ReferenceParm) != 0 || (VSProp->PropertyClass != UVariantSet::StaticClass()))
365   Возвращает false
367 Если ((VProp->GetPropertyFlags() & CPF_ReferenceParm) != 0 || (VProp->PropertyClass != UVariant::StaticClass()))
370   Возвращает false
372 Если (!IsNonRefNameToStringMapParam(P4, TEXT("Arguments")))
374   Возвращает false
376 Записывает в OutExpectedTargetClass значение TargetProp->PropertyClass
377 Возвращает true
```

<a id="sym-203011"></a>

## UVariantObjectBinding::ExecuteTargetFunction

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 382 · function

```
void UVariantObjectBinding::ExecuteTargetFunction(FName FunctionName)
```

AST · строки 382–567

```
384 Объявляет — ULevelVariantSets* ParentLVS = GetTypedOuter<ULevelVariantSets>();
385 Если (!ParentLVS)
387   Завершает вызов без значения
390 Объявляет — UObject* BoundObject = GetObject();
391 Если (!BoundObject)
393   Завершает вызов без значения
396 Объявляет — UObject* DirectorInstance = ParentLVS->GetDirectorInstance(BoundObject);
397 Если (!DirectorInstance)
399   Завершает вызов без значения
402 Объявляет — UFunction* Func = DirectorInstance->FindFunction(FunctionName);
403 Если (!Func)
405   Завершает вызов без значения
409 Ветка препроцессора — #if WITH_EDITOR
410   Объявляет — const static FName NAME_CallInEditor(TEXT("CallInEditor"));
412   Объявляет — UWorld* World = DirectorInstance->GetWorld();
414   Если (World == nullptr)
416     Вызывает UE_LOGF(LogVariantContent, Warning, "Cannot call function '%ls' as Director Instance's World is null.", *FunctionName.ToString())
417     Завершает вызов без значения
420   Если (World->WorldType == EWorldType::Editor && !Func->HasMetaData(NAME_CallInEditor))
422     Вызывает UE_LOGF(LogVariantContent, Warning, "Cannot call function '%ls' as it doesn't have the CallInEditor option checked! Also note that calling this from the editor may have irreversible effects on the level.", *FunctionName.ToString())
423     Завершает вызов без значения
427 Если (Func->NumParms == 0)
429   Вызывает DirectorInstance->ProcessEvent(Func, nullptr)
432 Иначе
432   Если (Func->NumParms == 1)
434     Если (FObjectProperty* ObjectParameter = CastField<FObjectProperty>(Func->PropertyLink))
436       Если (!ObjectParameter->PropertyClass || BoundObject->IsA(ObjectParameter->PropertyClass))
438         Вызывает DirectorInstance->ProcessEvent(Func, &BoundObject)
440       Иначе
442         Вызывает UE_LOGF(LogVariantContent, Error, "Failed to call function '%ls' with object '%ls' because it is not the correct type. Function expects a '%ls' but target object is a '%ls'.", *Func->GetName(), *BoundObject->GetName(), *ObjectParameter->PropertyClass->GetName(), *BoundObject->GetClass()->GetName() )
451   Иначе
451     Если (Func->NumParms == 2)
453       Объявляет — UClass* ExpectedClass = nullptr;
454       Если (!ValidateTwoParamSignature(Func, ExpectedClass))
456         Вызывает UE_LOGF(LogVariantContent, Error, "Function '%ls' has NumParms==2 but does not match expected signature (Target, Arguments map).", *Func->GetName())
457         Завершает вызов без значения
460       Если (ExpectedClass && !BoundObject->IsA(ExpectedClass))
462         Вызывает UE_LOGF(LogVariantContent, Error, "Failed to call function '%ls' with object '%ls' because it is not the correct type. Function expects a '%ls' but target object is a '%ls'.", *Func->GetName(), *BoundObject->GetName(), *ExpectedClass->GetName(), *BoundObject->GetClass()->GetName())
463         Завершает вызов без значения
466       Объявляет — struct { UObject* Target = nullptr; TMap<FName, FString> Arguments; } FuncParams;
471       Записывает в FuncParams.Target значение BoundObject
473       Если (const FFunctionCaller* FunctionCaller = FunctionCallers.FindByPredicate([FunctionName](const FFunctionCaller& FunctionCaller) { return FunctionCaller.FunctionName == FunctionName; }))
475         Записывает в FuncParams.Arguments значение FunctionCaller->FunctionArguments
478       Вызывает DirectorInstance->ProcessEvent(Func, &FuncParams)
480     Иначе
480       Если (Func->NumParms == 4)
483         Объявляет — struct { UObject* Target = nullptr; ULevelVariantSets* LevelVariantSets = nullptr; UVariantSet* VariantSet = nullptr; UVariant* Variant = nullptr; } FuncParams;
490         Записывает в FuncParams.Target значение BoundObject
491         Записывает в FuncParams.Variant значение GetParent()
492         Записывает в FuncParams.VariantSet значение FuncParams.Variant ? FuncParams.Variant->GetParent() : nullptr
493         Записывает в FuncParams.LevelVariantSets значение FuncParams.VariantSet ? FuncParams.VariantSet->GetParent() : nullptr
496         Объявляет — bool bValidClass = false;
497         Объявляет — UClass* ExpectedClass = nullptr;
498         Цикл — for (TFieldIterator<FObjectProperty> Iter(Func); Iter; ++Iter)
500           Объявляет — FObjectProperty* Parameter = *Iter;
501           Если (!Parameter)
503             Переходит к следующей итерации — continue;
506           Если (Parameter->GetFName() == TARGET_PIN_NAME && (Parameter->GetPropertyFlags() & CPF_ReferenceParm) == 0)
508             Записывает в ExpectedClass значение Parameter->PropertyClass
509             Если (BoundObject->IsA(ExpectedClass))
511               Записывает в bValidClass значение true
513             Выходит из ближайшего цикла или switch — break;
517         Если (bValidClass)
519           Вызывает DirectorInstance->ProcessEvent(Func, &FuncParams)
521         Иначе
523           Вызывает UE_LOGF(LogVariantContent, Error, "Failed to call function '%ls' with object '%ls' because it is not the correct type. Function expects a '%ls' but target object is a '%ls'.", *Func->GetName(), *BoundObject->GetName(), ExpectedClass ? *ExpectedClass->GetName() : TEXT("nullptr"), *BoundObject->GetClass()->GetName() )
531       Иначе
531         Если (Func->NumParms == 5)
533           Объявляет — UClass* ExpectedClass = nullptr;
534           Если (!ValidateFiveParamSignature(Func, ExpectedClass))
536             Вызывает UE_LOGF(LogVariantContent, Error, "Function '%ls' has NumParms==5 but does not match expected signature (Target, LVS, VariantSet, Variant, Arguments map).", *Func->GetName())
537             Завершает вызов без значения
539           Если (ExpectedClass && !BoundObject->IsA(ExpectedClass))
541             Вызывает UE_LOGF(LogVariantContent, Error, "Failed to call function '%ls' with object '%ls' because it is not the correct type. Function expects a '%ls' but target object is a '%ls'.", *Func->GetName(), *BoundObject->GetName(), *ExpectedClass->GetName(), *BoundObject->GetClass()->GetName())
546             Завершает вызов без значения
549           Объявляет — struct { UObject* Target = nullptr; ULevelVariantSets* LevelVariantSets = nullptr; UVariantSet* VariantSet = nullptr; UVariant* Variant = nullptr; TMap<FName, FString> Arguments; } FuncParams;
557           Записывает в FuncParams.Target значение BoundObject
558           Записывает в FuncParams.Variant значение GetParent()
559           Записывает в FuncParams.VariantSet значение FuncParams.Variant ? FuncParams.Variant->GetParent() : nullptr
560           Записывает в FuncParams.LevelVariantSets значение FuncParams.VariantSet ? FuncParams.VariantSet->GetParent() : nullptr
561           Если (const FFunctionCaller* FunctionCaller = FunctionCallers.FindByPredicate([FunctionName](const FFunctionCaller& FunctionCaller) { return FunctionCaller.FunctionName == FunctionName; }))
563             Записывает в FuncParams.Arguments значение FunctionCaller->FunctionArguments
565           Вызывает DirectorInstance->ProcessEvent(Func, &FuncParams)
```

<a id="sym-203012"></a>

## UVariantObjectBinding::ExecuteTargetFunction::__anonbe1f38dc0502

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 473 · function

```
UVariantObjectBinding::ExecuteTargetFunction::__anonbe1f38dc0502(const FFunctionCaller& FunctionCaller)
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — [FunctionName]
473 Возвращает FunctionCaller.FunctionName == FunctionName
```

<a id="sym-203013"></a>

## UVariantObjectBinding::ExecuteTargetFunction::__anonbe1f38dc0802

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 561 · function

```
UVariantObjectBinding::ExecuteTargetFunction::__anonbe1f38dc0802(const FFunctionCaller& FunctionCaller)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [FunctionName]
561 Возвращает FunctionCaller.FunctionName == FunctionName
```

<a id="sym-203014"></a>

## UVariantObjectBinding::ExecuteAllTargetFunctions

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 569 · function

```
void UVariantObjectBinding::ExecuteAllTargetFunctions()
```

AST · строки 569–575

```
571 Перебор — for (FFunctionCaller& Caller : FunctionCallers)
573   Вызывает ExecuteTargetFunction(Caller.FunctionName)
```

<a id="sym-203015"></a>

## UVariantObjectBinding::UpdateFunctionCallerNames

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantObjectBinding.cpp, строка 578 · function

```
void UVariantObjectBinding::UpdateFunctionCallerNames()
```

AST · строки 578–613

```
580 Объявляет — ULevelVariantSets* ParentLVS = GetTypedOuter<ULevelVariantSets>();
581 Объявляет — UObject* DirectorInstance = ParentLVS ? ParentLVS->GetDirectorInstance(GetObject()) : nullptr;
582 Если (!DirectorInstance)
584   Завершает вызов без значения
587 Объявляет — bool bHasChanged = false;
589 Перебор — for (FFunctionCaller& Caller : FunctionCallers)
591   Объявляет — FName OldFunctionName = Caller.FunctionName;
593   Вызывает Caller.CacheFunctionName()
597   Объявляет — UFunction* Func = DirectorInstance->FindFunction(Caller.FunctionName);
598   Если (!Func)
600     Вызывает Caller.SetFunctionEntry(nullptr)
603   Если (Caller.FunctionName != OldFunctionName)
605     Записывает в bHasChanged значение true
609 Если (bHasChanged)
611   Вызывает MarkPackageDirty()
```

<a id="sym-203016"></a>

## VariantSetImpl::ResetVariantDependents

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 22 · function

```
void VariantSetImpl::ResetVariantDependents(UVariant * Variant)
```

AST · строки 22–51

```
24 Если ( !Variant )
26   Завершает вызов без значения
29 Объявляет — ULevelVariantSets* LevelVariantSets = Variant->GetTypedOuter<ULevelVariantSets>();
30 Если ( !LevelVariantSets )
32   Завершает вызов без значения
36 Объявляет — const bool bOnlyEnabledDependencies = false;
37 Перебор — for ( UVariant* Dependent : Variant->GetDependents( LevelVariantSets, bOnlyEnabledDependencies ) )
39   Цикл — for ( int32 DependencyIndex = Dependent->GetNumDependencies() - 1; DependencyIndex >= 0; --DependencyIndex )
41     Объявляет — FVariantDependency& Dependency = Dependent->GetDependency( DependencyIndex );
42     Объявляет — UVariant* TargetVariant = Dependency.Variant.Get();
43     Если ( TargetVariant == Variant )
47       Вызывает Dependent->DeleteDependency( DependencyIndex )
```

<a id="sym-203017"></a>

## UVariantSet::UVariantSet

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 54 · function

```
UVariantSet::UVariantSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–59

```
55 Инициализирует — : Super(ObjectInitializer)
57 Записывает в DisplayText значение FText::FromString(TEXT("Variant Set"))
58 Записывает в bExpanded значение true
```

<a id="sym-203018"></a>

## UVariantSet::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 61 · function

```
ULevelVariantSets * UVariantSet::GetParent()
```

AST · строки 61–64

```
63 Возвращает Cast<ULevelVariantSets>(GetOuter())
```

<a id="sym-203019"></a>

## UVariantSet::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 66 · function

```
void UVariantSet::Serialize(FArchive & Ar)
```

AST · строки 66–89

```
68 Вызывает Super::Serialize(Ar)
70 Вызывает Ar.UsingCustomVersion(FVariantManagerObjectVersion::GUID)
71 Объявляет — int32 CustomVersion = Ar.CustomVer(FVariantManagerObjectVersion::GUID);
73 Если (CustomVersion < FVariantManagerObjectVersion::CategoryFlagsAndManualDisplayText)
76   Если (Ar.IsLoading())
78     Если (!DisplayText_DEPRECATED.IsEmpty())
80       Записывает в DisplayText значение DisplayText_DEPRECATED
81       Записывает в DisplayText_DEPRECATED значение FText()
85 Иначе
87   Операция — Ar << DisplayText
```

<a id="sym-203020"></a>

## UVariantSet::IsExpanded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 91 · function

```
bool UVariantSet::IsExpanded() const
```

AST · строки 91–94

```
93 Возвращает bExpanded
```

<a id="sym-203021"></a>

## UVariantSet::SetExpanded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 96 · function

```
void UVariantSet::SetExpanded(bool bInExpanded)
```

Выполняет присваивание bExpanded из bInExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в bExpanded значение bInExpanded
```

<a id="sym-203022"></a>

## UVariantSet::SetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 101 · function

```
void UVariantSet::SetDisplayText(const FText & NewDisplayText)
```

AST · строки 101–106

```
103 Вызывает Modify()
105 Записывает в DisplayText значение NewDisplayText
```

<a id="sym-203023"></a>

## UVariantSet::GetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 108 · function

```
FText UVariantSet::GetDisplayText() const
```

AST · строки 108–111

```
110 Возвращает DisplayText
```

<a id="sym-203024"></a>

## UVariantSet::GetUniqueVariantName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 113 · function

```
FString UVariantSet::GetUniqueVariantName(const FString & InPrefix) const
```

AST · строки 113–149

```
115 Объявляет — TSet<FString> UniqueNames;
116 Перебор — for (UVariant* Variant : Variants)
118   Вызывает UniqueNames.Add(Variant->GetDisplayText().ToString())
121 Если (!UniqueNames.Contains(InPrefix))
123   Возвращает InPrefix
126 Объявляет — FString VarName = FString(InPrefix);
129 Объявляет — FString LastChar = VarName.Right(1);
130 Цикл с условием — while (LastChar.IsNumeric())
132   Вызывает VarName.LeftChopInline(1, EAllowShrinking::No)
133   Записывает в LastChar значение VarName.Right(1)
137 Если (UniqueNames.Contains(VarName) || VarName.IsEmpty())
139   Объявляет — int32 Suffix = 0;
140   Цикл с условием — while (UniqueNames.Contains(VarName + FString::FromInt(Suffix)))
142     Обновляет Suffix операцией += с 1
145   Записывает в VarName значение VarName + FString::FromInt(Suffix)
148 Возвращает VarName
```

<a id="sym-203025"></a>

## UVariantSet::AddVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 151 · function

```
void UVariantSet::AddVariants(const TArray<UVariant * > & NewVariants,int32 Index)
```

AST · строки 151–241

```
153 Вызывает Modify()
155 Если (Index == INDEX_NONE)
157   Записывает в Index значение Variants.Num()
160 Объявляет — TSet<FString> OldNames;
161 Перебор — for (UVariant* Var : Variants)
163   Вызывает OldNames.Add(Var->GetDisplayText().ToString())
167 Вызывает Variants.Insert(NewVariants, Index)
169 Объявляет — bool bIsMoveOperation = false;
170 Объявляет — TSet<UVariantSet*> ParentsModified;
171 Перебор — for (UVariant* NewVariant : NewVariants)
173   Если (NewVariant == nullptr)
175     Переходит к следующей итерации — continue;
178   Объявляет — UVariantSet* OldParent = NewVariant->GetParent();
181   Если (OldParent)
183     Если (OldParent != this)
185       Если (!ParentsModified.Contains(OldParent))
187         Вызывает OldParent->Modify()
188         Вызывает ParentsModified.Add(OldParent)
190       Вызывает OldParent->Variants.RemoveSingle(NewVariant)
191       Вызывает VariantSetImpl::ResetVariantDependents(NewVariant)
193     Иначе
195       Записывает в bIsMoveOperation значение true
199   Вызывает NewVariant->Modify()
200   Вызывает NewVariant->Rename(nullptr, this, REN_DontCreateRedirectors)
203   Объявляет — FString IncomingName = NewVariant->GetDisplayText().ToString();
204   Если (OldParent != this && OldNames.Contains(IncomingName))
206     Вызывает NewVariant->SetDisplayText(FText::FromString(GetUniqueVariantName(IncomingName)))
211 Если (bIsMoveOperation)
213   Объявляет — TSet<UVariant*> SetOfNewVariants = TSet<UVariant*>(NewVariants);
216   Цикл — for (int32 SweepIndex = Index-1; SweepIndex >= 0; SweepIndex--)
218     Если (SetOfNewVariants.Contains(Variants[SweepIndex]))
220       Записывает в Variants[SweepIndex] значение nullptr
224   Цикл — for (int32 SweepIndex = Index + NewVariants.Num(); SweepIndex < Variants.Num(); SweepIndex++)
226     Если (SetOfNewVariants.Contains(Variants[SweepIndex]))
228       Записывает в Variants[SweepIndex] значение nullptr
233   Цикл — for (int32 IterIndex = Variants.Num() - 1; IterIndex >= 0; IterIndex--)
235     Если (Variants[IterIndex] == nullptr)
237       Вызывает Variants.RemoveAt(IterIndex)
```

<a id="sym-203026"></a>

## UVariantSet::GetVariantIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 243 · function

```
int32 UVariantSet::GetVariantIndex(UVariant * Var) const
```

AST · строки 243–251

```
245 Если (Var == nullptr)
247   Возвращает INDEX_NONE
250 Возвращает Variants.Find(Var)
```

<a id="sym-203027"></a>

## UVariantSet::GetVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 253 · function

```
const TArray<UVariant * > & UVariantSet::GetVariants() const
```

Границы Ctags · строки 253–256

```
255 Возвращает Variants
```

<a id="sym-203028"></a>

## UVariantSet::RemoveVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 258 · function

```
void UVariantSet::RemoveVariants(const TArray<UVariant * > & InVariants)
```

AST · строки 258–268

```
260 Вызывает Modify()
262 Перебор — for (UVariant* Variant : InVariants)
264   Вызывает Variants.RemoveSingle(Variant)
265   Вызывает VariantSetImpl::ResetVariantDependents( Variant )
266   Вызывает Variant->Rename(nullptr, GetTransientPackage())
```

<a id="sym-203029"></a>

## UVariantSet::GetNumVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 270 · function

```
int32 UVariantSet::GetNumVariants() const
```

Возвращает результат Variants.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает Variants.Num()
```

<a id="sym-203030"></a>

## UVariantSet::GetVariant

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 275 · function

```
UVariant * UVariantSet::GetVariant(int32 VariantIndex)
```

AST · строки 275–283

```
277 Если (Variants.IsValidIndex(VariantIndex))
279   Возвращает Variants[VariantIndex]
282 Возвращает nullptr
```

<a id="sym-203031"></a>

## UVariantSet::GetVariantByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 285 · function

```
UVariant * UVariantSet::GetVariantByName(FString VariantName)
```

AST · строки 285–297

```
287 Объявляет — TObjectPtr<UVariant>* VarPtr = Variants.FindByPredicate([VariantName](const UVariant* Var) { return Var && Var->GetDisplayText().ToString() == VariantName; });
292 Если (VarPtr)
294   Возвращает *VarPtr
296 Возвращает nullptr
```

<a id="sym-203032"></a>

## UVariantSet::GetVariantByName::__anonf1579c960102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 288 · function

```
UVariantSet::GetVariantByName::__anonf1579c960102(const UVariant* Var)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [VariantName]
289 Возвращает Var && Var->GetDisplayText().ToString() == VariantName
```

<a id="sym-203033"></a>

## UVariantSet::GetVariantIndexByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 299 · function

```
int32 UVariantSet::GetVariantIndexByName(FString VariantName) const
```

AST · строки 299–305

```
301 Возвращает Variants.IndexOfByPredicate([VariantName](const UVariant* Var) { return Var && Var->GetDisplayText().ToString() == VariantName; })
```

<a id="sym-203034"></a>

## UVariantSet::GetVariantIndexByName::__anonf1579c960202

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 302 · function

```
UVariantSet::GetVariantIndexByName::__anonf1579c960202(const UVariant* Var)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — [VariantName]
303 Возвращает Var && Var->GetDisplayText().ToString() == VariantName
```

<a id="sym-203035"></a>

## UVariantSet::SetThumbnailFromObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 307 · function

```
void UVariantSet::SetThumbnailFromObject(UObject * ObjectThumbnail)
```

AST · строки 307–320

```
309 Если (ObjectThumbnail == nullptr)
311   Вызывает SetThumbnailInternal(nullptr)
313 Иначе
315   Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail(ObjectThumbnail))
317     Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-203036"></a>

## UVariantSet::SetThumbnailFromTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 322 · function

```
void UVariantSet::SetThumbnailFromTexture(UTexture2D * Texture)
```

AST · строки 322–335

```
324 Если (Texture == nullptr)
326   Вызывает SetThumbnailInternal(nullptr)
328 Иначе
330   Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromTexture(Texture))
332     Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-203037"></a>

## UVariantSet::SetThumbnailFromFile

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 337 · function

```
void UVariantSet::SetThumbnailFromFile(FString FilePath)
```

AST · строки 337–343

```
339 Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromFile(FilePath))
341   Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-203038"></a>

## UVariantSet::SetThumbnailFromCamera

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 345 · function

```
void UVariantSet::SetThumbnailFromCamera(UObject * WorldContextObject,const FTransform & CameraTransform,float FOVDegrees,float MinZ,float Gamma)
```

AST · строки 345–351

```
347 Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromCamera(WorldContextObject, CameraTransform, FOVDegrees, MinZ, Gamma))
349   Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-203039"></a>

## UVariantSet::SetThumbnailFromEditorViewport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 353 · function

```
void UVariantSet::SetThumbnailFromEditorViewport()
```

AST · строки 353–359

```
355 Если (UTexture2D* NewThumbnail = ThumbnailGenerator::GenerateThumbnailFromEditorViewport())
357   Вызывает SetThumbnailInternal(NewThumbnail)
```

<a id="sym-203040"></a>

## UVariantSet::GetThumbnail

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 361 · function

```
UTexture2D * UVariantSet::GetThumbnail()
```

AST · строки 361–364

```
363 Возвращает Thumbnail
```

<a id="sym-203041"></a>

## UVariantSet::SetThumbnailInternal

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Private/VariantSet.cpp, строка 366 · function

```
void UVariantSet::SetThumbnailInternal(UTexture2D * NewThumbnail)
```

AST · строки 366–380

```
368 Вызывает Modify()
370 Записывает в Thumbnail значение NewThumbnail
372 Если (NewThumbnail)
375   Вызывает NewThumbnail->Rename(nullptr, this)
376   Вызывает NewThumbnail->ClearFlags( RF_Transient | RF_Standalone )
379 Вызывает UVariantSet::OnThumbnailUpdated.Broadcast(this)
```

<a id="sym-203042"></a>

## FFunctionCaller::PostSerialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 29 · prototype

```
UE_API void FFunctionCaller::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202803)

Комментарий исходника

```
Called after this event has been serialized in order to cache the function pointer if necessary
```

<a id="sym-203043"></a>

## FFunctionCaller::GetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 55 · prototype

```
UE_API uint32 FFunctionCaller::GetDisplayOrder() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202800)

Комментарий исходника

```
Get the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-203044"></a>

## FFunctionCaller::SetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 60 · prototype

```
UE_API void FFunctionCaller::SetDisplayOrder(uint32 InDisplayOrder)
```

[Разбор связанной реализации](symbols-0203.md#sym-202801)

Комментарий исходника

```
Set the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-203045"></a>

## FFunctionCaller::CacheFunctionName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 65 · prototype

```
UE_API void FFunctionCaller::CacheFunctionName()
```

[Разбор связанной реализации](symbols-0203.md#sym-202802)

Комментарий исходника

```
Cache the function name to call from the blueprint function entry node. Will only cache the function if it has a valid signature.
```

<a id="sym-203046"></a>

## FFunctionCaller::IsBoundToBlueprint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 72 · prototype

```
UE_API bool FFunctionCaller::IsBoundToBlueprint() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202798)

Комментарий исходника

```
Check whether this event is bound to a valid blueprint entry node

@return true if this event is bound to a function entry node with a valid signature, false otherwise.
```

<a id="sym-203047"></a>

## FFunctionCaller::IsValidFunction

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 80 · prototype

```
UE_API bool FFunctionCaller::IsValidFunction(UK2Node_FunctionEntry * Node)
```

[Разбор связанной реализации](symbols-0203.md#sym-202799)

Комментарий исходника

```
Helper function to determine whether the specified function entry is valid for this event

@param Node         The node to test
@return true if the function entry node is compatible with a variant director specification, false otherwise
```

<a id="sym-203048"></a>

## FFunctionCaller::GetFunctionEntry

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 89 · prototype

```
UE_API UK2Node_FunctionEntry * FFunctionCaller::GetFunctionEntry() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202789)

Комментарий исходника

```
Retrieve the function entry node this event is bound to

@note Events may be bound to invalid function entries if they have been changed since they were assigned.
@see SetFunctionEntry, IsValidFunction
@return The function entry node if still available, nullptr if it has been destroyed, or was never assigned.
```

<a id="sym-203049"></a>

## FFunctionCaller::SetFunctionEntry

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 96 · prototype

```
UE_API void FFunctionCaller::SetFunctionEntry(UK2Node_FunctionEntry * Entry)
```

[Разбор связанной реализации](symbols-0203.md#sym-202790)

Комментарий исходника

```
Set the function entry that this event should trigger

@param Entry        The graph node to bind to
```

<a id="sym-203050"></a>

## FFunctionCaller::CanHaveArguments

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 103 · prototype

```
UE_API bool FFunctionCaller::CanHaveArguments() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202791)

Комментарий исходника

```
Returns true if bound to a function that can take arguments

@return true if bound and if function can take arguments.
```

<a id="sym-203051"></a>

## FFunctionCaller::CanHaveArguments

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/FunctionCaller.h, строка 111 · prototype

```
UE_API bool FFunctionCaller::CanHaveArguments(UK2Node_FunctionEntry * ThisFunc)
```

[Разбор связанной реализации](symbols-0203.md#sym-202797)

Комментарий исходника

```
Returns true if bound to a function that can take arguments

@param ThisFunc		The graph node to bind to
@return true if bound and if function can take arguments.
```

<a id="sym-203052"></a>

## ULevelVariantSets::BeginDestroy

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 24 · prototype

```
UE_API void ULevelVariantSets::BeginDestroy()
```

[Разбор связанной реализации](symbols-0203.md#sym-202806)

Комментарий исходника

```
UObject interface
```

<a id="sym-203053"></a>

## ULevelVariantSets::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 25 · prototype

```
UE_API void ULevelVariantSets::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202807)

<a id="sym-203054"></a>

## ULevelVariantSets::AddVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 28 · prototype

```
UE_API void ULevelVariantSets::AddVariantSets(const TArray<UVariantSet * > & NewVariantSets,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202808)

<a id="sym-203055"></a>

## ULevelVariantSets::GetVariantSetIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 29 · prototype

```
UE_API int32 ULevelVariantSets::GetVariantSetIndex(UVariantSet * VarSet)
```

[Разбор связанной реализации](symbols-0203.md#sym-202809)

<a id="sym-203056"></a>

## ULevelVariantSets::GetVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 30 · prototype

```
UE_API const TArray<UVariantSet * > & ULevelVariantSets::GetVariantSets() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202810)

<a id="sym-203057"></a>

## ULevelVariantSets::RemoveVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 31 · prototype

```
UE_API void ULevelVariantSets::RemoveVariantSets(const TArray<UVariantSet * > InVariantSets)
```

[Разбор связанной реализации](symbols-0203.md#sym-202811)

<a id="sym-203058"></a>

## ULevelVariantSets::GetUniqueVariantSetName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 33 · prototype

```
UE_API FString ULevelVariantSets::GetUniqueVariantSetName(const FString & Prefix)
```

[Разбор связанной реализации](symbols-0203.md#sym-202812)

<a id="sym-203059"></a>

## ULevelVariantSets::GetDirectorInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 36 · prototype

```
UE_API UObject * ULevelVariantSets::GetDirectorInstance(UObject * WorldContext)
```

[Разбор связанной реализации](symbols-0203.md#sym-202813)

Комментарий исходника

```
Return an existing or create a new director instance for the world that WorldContext is in
```

<a id="sym-203060"></a>

## ULevelVariantSets::GetNumVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 39 · prototype

```
UE_API int32 ULevelVariantSets::GetNumVariantSets()
```

[Разбор связанной реализации](symbols-0203.md#sym-202815)

<a id="sym-203061"></a>

## ULevelVariantSets::GetVariantSet

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 42 · prototype

```
UE_API UVariantSet * ULevelVariantSets::GetVariantSet(int32 VariantSetIndex)
```

[Разбор связанной реализации](symbols-0203.md#sym-202816)

<a id="sym-203062"></a>

## ULevelVariantSets::GetVariantSetByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 45 · prototype

```
UE_API UVariantSet * ULevelVariantSets::GetVariantSetByName(FString VariantSetName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202817)

<a id="sym-203063"></a>

## ULevelVariantSets::GetVariantSetIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 48 · prototype

```
UE_API int32 ULevelVariantSets::GetVariantSetIndex(FString VariantSetName) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202819)

<a id="sym-203064"></a>

## ULevelVariantSets::SetDirectorGeneratedBlueprint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 51 · prototype

```
UE_API void ULevelVariantSets::SetDirectorGeneratedBlueprint(UObject * InDirectorBlueprint)
```

[Разбор связанной реализации](symbols-0203.md#sym-202821)

<a id="sym-203065"></a>

## ULevelVariantSets::GetDirectorGeneratedBlueprint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 52 · prototype

```
UE_API UObject * ULevelVariantSets::GetDirectorGeneratedBlueprint()
```

[Разбор связанной реализации](symbols-0203.md#sym-202822)

<a id="sym-203066"></a>

## ULevelVariantSets::GetDirectorGeneratedClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 53 · prototype

```
UE_API UBlueprintGeneratedClass * ULevelVariantSets::GetDirectorGeneratedClass()
```

[Разбор связанной реализации](symbols-0203.md#sym-202823)

<a id="sym-203067"></a>

## ULevelVariantSets::OnDirectorBlueprintRecompiled

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 54 · prototype

```
UE_API void ULevelVariantSets::OnDirectorBlueprintRecompiled(UBlueprint * InBP)
```

[Разбор связанной реализации](symbols-0203.md#sym-202824)

<a id="sym-203068"></a>

## ULevelVariantSets::GetWorldContext

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 58 · prototype

```
UE_API UWorld * ULevelVariantSets::GetWorldContext(int32 & OutPIEInstanceID)
```

[Разбор связанной реализации](symbols-0203.md#sym-202825)

Комментарий исходника

```
Returns the current world, as well as its PIEInstanceID
This will break when the engine starts supporting multiple, concurrent worlds
```

<a id="sym-203069"></a>

## ULevelVariantSets::ResetWorldContext

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 59 · prototype

```
UE_API void ULevelVariantSets::ResetWorldContext()
```

[Разбор связанной реализации](symbols-0203.md#sym-202826)

<a id="sym-203070"></a>

## ULevelVariantSets::OnPieEvent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 64 · prototype

```
void ULevelVariantSets::OnPieEvent(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0203.md#sym-202827)

Комментарий исходника

```
Called on level transitions, invalidate our CurrentWorld pointer
```

<a id="sym-203071"></a>

## ULevelVariantSets::OnMapChange

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 65 · prototype

```
void ULevelVariantSets::OnMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0203.md#sym-202828)

<a id="sym-203072"></a>

## ULevelVariantSets::ComputeCurrentWorld

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 70 · prototype

```
UWorld * ULevelVariantSets::ComputeCurrentWorld(int32 & OutPIEInstanceID)
```

[Разбор связанной реализации](symbols-0203.md#sym-202829)

Комментарий исходника

```
Returns the first PIE world that we find or the Editor world
Also outputs the PIEInstanceID of the WorldContext, for convenience,
which will be -1 for editor worlds
```

<a id="sym-203073"></a>

## ULevelVariantSets::SubscribeToEditorDelegates

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 74 · prototype

```
void ULevelVariantSets::SubscribeToEditorDelegates()
```

[Разбор связанной реализации](symbols-0203.md#sym-202830)

Комментарий исходника

```
Sub/unsub to PIE/Map change events, which our CurrentWorld whenever
something happens
```

<a id="sym-203074"></a>

## ULevelVariantSets::UnsubscribeToEditorDelegates

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 75 · prototype

```
void ULevelVariantSets::UnsubscribeToEditorDelegates()
```

[Разбор связанной реализации](symbols-0203.md#sym-202831)

<a id="sym-203075"></a>

## ULevelVariantSets::SubscribeToDirectorCompiled

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 79 · prototype

```
void ULevelVariantSets::SubscribeToDirectorCompiled()
```

[Разбор связанной реализации](symbols-0203.md#sym-202832)

Комментарий исходника

```
Sub/unsub to whenever our director is recompiled, which allows us to
track when functions get deleted/renamed/updated
```

<a id="sym-203076"></a>

## ULevelVariantSets::UnsubscribeToDirectorCompiled

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 80 · prototype

```
void ULevelVariantSets::UnsubscribeToDirectorCompiled()
```

[Разбор связанной реализации](symbols-0203.md#sym-202833)

<a id="sym-203077"></a>

## ULevelVariantSets::HandleDirectorDestroyed

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSets.h, строка 86 · prototype

```
void ULevelVariantSets::HandleDirectorDestroyed(ULevelVariantSetsFunctionDirector * Director)
```

[Разбор связанной реализации](symbols-0203.md#sym-202834)

Комментарий исходника

```
Whenever a director is destroyed we remove it from our map, so next
time we need it we know we have to recreate it
```

<a id="sym-203078"></a>

## ALevelVariantSetsActor::ALevelVariantSetsActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsActor.h, строка 23 · prototype

```
UE_API ALevelVariantSetsActor::ALevelVariantSetsActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0203.md#sym-202835)

<a id="sym-203079"></a>

## ALevelVariantSetsActor::GetLevelVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsActor.h, строка 28 · prototype

```
UE_API ULevelVariantSets * ALevelVariantSetsActor::GetLevelVariantSets(bool bLoad=false)
```

[Разбор связанной реализации](symbols-0203.md#sym-202836)

Комментарий исходника

```
Non-const so that it doesn't show as pure in blueprints,
since it might trigger a load
```

<a id="sym-203080"></a>

## ALevelVariantSetsActor::SetLevelVariantSets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsActor.h, строка 31 · prototype

```
UE_API void ALevelVariantSetsActor::SetLevelVariantSets(ULevelVariantSets * InVariantSets)
```

[Разбор связанной реализации](symbols-0203.md#sym-202837)

<a id="sym-203081"></a>

## ALevelVariantSetsActor::SwitchOnVariantByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsActor.h, строка 34 · prototype

```
UE_API bool ALevelVariantSetsActor::SwitchOnVariantByName(FString VariantSetName,FString VariantName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202838)

<a id="sym-203082"></a>

## ALevelVariantSetsActor::SwitchOnVariantByIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsActor.h, строка 37 · prototype

```
UE_API bool ALevelVariantSetsActor::SwitchOnVariantByIndex(int32 VariantSetIndex,int32 VariantIndex)
```

[Разбор связанной реализации](symbols-0203.md#sym-202839)

<a id="sym-203083"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsFunctionDirector.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(OnDirectorDestroyed,ULevelVariantSetsFunctionDirector *)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDirectorDestroyed,ULevelVariantSetsFunctionDirector *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-203084"></a>

## ULevelVariantSetsFunctionDirector::~ULevelVariantSetsFunctionDirector

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsFunctionDirector.h, строка 19 · prototype

```
ULevelVariantSetsFunctionDirector::~ULevelVariantSetsFunctionDirector()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203085"></a>

## ULevelVariantSetsFunctionDirector::BeginDestroy

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsFunctionDirector.h, строка 21 · function

```
void ULevelVariantSetsFunctionDirector::BeginDestroy()
```

AST · строки 21–25

```
23 Вызывает OnDestroy.Broadcast(this)
24 Вызывает Super::BeginDestroy()
```

<a id="sym-203086"></a>

## ULevelVariantSetsFunctionDirector::GetOnDestroy

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsFunctionDirector.h, строка 27 · function

```
OnDirectorDestroyed & ULevelVariantSetsFunctionDirector::GetOnDestroy()
```

Границы Ctags · строки 27–30

```
29 Возвращает OnDestroy
```

<a id="sym-203087"></a>

## ULevelVariantSetsFunctionDirector::GetWorld

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/LevelVariantSetsFunctionDirector.h, строка 32 · prototype

```
UE_API UWorld * ULevelVariantSetsFunctionDirector::GetWorld() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202840)

<a id="sym-203088"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnPropertyRecorded)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyRecorded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-203089"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnPropertyApplied)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyApplied). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-203090"></a>

## FCapturedPropSegment::GENERATED_USTRUCT_BODY

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 44 · prototype

```
FCapturedPropSegment::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-203091"></a>

## UPropertyValue::Init

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 63 · prototype

```
UE_API void UPropertyValue::Init(const TArray<FCapturedPropSegment> & InCapturedPropSegments,FFieldClass * InLeafPropertyClass,const FString & InFullDisplayString,const FName & InPropertySetterName,EPropertyValueCategory InCategory=EPropertyValueCategory::Generic)
```

[Разбор связанной реализации](symbols-0203.md#sym-202849)

<a id="sym-203092"></a>

## UPropertyValue::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 65 · prototype

```
UE_API class UVariantObjectBinding * UPropertyValue::GetParent() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202852)

<a id="sym-203093"></a>

## UPropertyValue::GetPropertyPathHash

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 71 · prototype

```
UE_API uint32 UPropertyValue::GetPropertyPathHash()
```

[Разбор связанной реализации](symbols-0203.md#sym-202853)

Комментарий исходника

```
Combined hash of this property and its indices
We don't use GetTypeHash for this because almost always we want to hash UPropertyValues by
the pointer instead, for complete uniqueness even with the same propertypath
This is mostly just used for grouping UPropertyValues together for editing multiple at once
```

<a id="sym-203094"></a>

## UPropertyValue::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 74 · prototype

```
UE_API void UPropertyValue::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202854)

Комментарий исходника

```
UObject Interface
```

<a id="sym-203095"></a>

## UPropertyValue::BeginDestroy

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 75 · prototype

```
UE_API void UPropertyValue::BeginDestroy()
```

[Разбор связанной реализации](symbols-0203.md#sym-202850)

<a id="sym-203096"></a>

## UPropertyValue::Resolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 79 · prototype

```
UE_API bool UPropertyValue::Resolve(UObject * OnObject=nullptr)
```

[Разбор связанной реализации](symbols-0203.md#sym-202855)

Комментарий исходника

```
Tries to resolve the property value on the passed object, or the parent binding's bound object if the argument is nullptr
```

<a id="sym-203097"></a>

## UPropertyValue::HasValidResolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 80 · prototype

```
UE_API bool UPropertyValue::HasValidResolve() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202856)

<a id="sym-203098"></a>

## UPropertyValue::ClearLastResolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 81 · prototype

```
UE_API void UPropertyValue::ClearLastResolve()
```

[Разбор связанной реализации](symbols-0203.md#sym-202857)

<a id="sym-203099"></a>

## UPropertyValue::GetPropertyParentContainerAddress

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 83 · prototype

```
UE_API void * UPropertyValue::GetPropertyParentContainerAddress() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202858)

<a id="sym-203100"></a>

## UPropertyValue::GetPropertyParentContainerClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 84 · prototype

```
UE_API UStruct * UPropertyValue::GetPropertyParentContainerClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202859)

<a id="sym-203101"></a>

## UPropertyValue::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 87 · prototype

```
UE_API TArray<uint8> UPropertyValue::GetDataFromResolvedObject() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202860)

Комментарий исходника

```
Fetches the value bytes for this property from the resolved object
```

<a id="sym-203102"></a>

## UPropertyValue::RecordDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 90 · prototype

```
UE_API void UPropertyValue::RecordDataFromResolvedObject()
```

[Разбор связанной реализации](symbols-0203.md#sym-202861)

Комментарий исходника

```
Uses GetDataFromResolvedObject to update our recorded data
```

<a id="sym-203103"></a>

## UPropertyValue::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 93 · prototype

```
UE_API void UPropertyValue::ApplyDataToResolvedObject()
```

[Разбор связанной реализации](symbols-0203.md#sym-202862)

Комментарий исходника

```
Applies our recorded data to the PropertyValuePtr for the resolved object
```

<a id="sym-203104"></a>

## UPropertyValue::GetPropertyClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 98 · prototype

```
UE_API FFieldClass * UPropertyValue::GetPropertyClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202863)

Комментарий исходника

```
Returns the type of FProperty (FObjectProperty, FFloatProperty, etc)
If checking for Enums, prefer checking if GetEnumPropertyEnum() != nullptr, as it may be that
we received a FNumericProperty that actually represents an enum, which wouldn't be reflected here
```

<a id="sym-203105"></a>

## UPropertyValue::GetPropCategory

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 99 · prototype

```
UE_API EPropertyValueCategory UPropertyValue::GetPropCategory() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202864)

<a id="sym-203106"></a>

## UPropertyValue::GetStructPropertyStruct

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 100 · prototype

```
UE_API UScriptStruct * UPropertyValue::GetStructPropertyStruct() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202865)

<a id="sym-203107"></a>

## UPropertyValue::GetObjectPropertyObjectClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 101 · prototype

```
UE_API UClass * UPropertyValue::GetObjectPropertyObjectClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202866)

<a id="sym-203108"></a>

## UPropertyValue::GetEnumPropertyEnum

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 102 · prototype

```
UE_API UEnum * UPropertyValue::GetEnumPropertyEnum() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202867)

<a id="sym-203109"></a>

## UPropertyValue::ContainsProperty

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 103 · prototype

```
UE_API bool UPropertyValue::ContainsProperty(const FProperty * Prop) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202868)

<a id="sym-203110"></a>

## UPropertyValue::GetCapturedPropSegments

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 106 · prototype

```
UE_API const TArray<FCapturedPropSegment> & UPropertyValue::GetCapturedPropSegments() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202869)

Комментарий исходника

```
Returns an array of link segments that together describe the full property path
```

<a id="sym-203111"></a>

## UPropertyValue::GetValidEnumsFromPropertyOverride

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 109 · prototype

```
UE_API TArray<FName> UPropertyValue::GetValidEnumsFromPropertyOverride()
```

[Разбор связанной реализации](symbols-0203.md#sym-202870)

Комментарий исходника

```
Utility functions for UEnumProperties
```

<a id="sym-203112"></a>

## UPropertyValue::GetEnumDocumentationLink

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 110 · prototype

```
UE_API FString UPropertyValue::GetEnumDocumentationLink()
```

[Разбор связанной реализации](symbols-0203.md#sym-202871)

<a id="sym-203113"></a>

## UPropertyValue::GetRecordedDataAsEnumIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 112 · prototype

```
UE_API int32 UPropertyValue::GetRecordedDataAsEnumIndex()
```

[Разбор связанной реализации](symbols-0203.md#sym-202872)

Комментарий исходника

```
Used RecordedData as an enum value and gets the corresponding index for our Enum
```

<a id="sym-203114"></a>

## UPropertyValue::SetRecordedDataFromEnumIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 114 · prototype

```
UE_API void UPropertyValue::SetRecordedDataFromEnumIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0203.md#sym-202874)

Комментарий исходника

```
Sets our RecordedData with the value that matches Index, for our Enum
```

<a id="sym-203115"></a>

## UPropertyValue::SanitizeRecordedEnumData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 116 · prototype

```
UE_API void UPropertyValue::SanitizeRecordedEnumData()
```

[Разбор связанной реализации](symbols-0203.md#sym-202873)

Комментарий исходника

```
Makes sure RecordedData data is a valid Enum index for our Enum (_MAX is not allowed)
```

<a id="sym-203116"></a>

## UPropertyValue::IsNumericPropertySigned

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 117 · prototype

```
UE_API bool UPropertyValue::IsNumericPropertySigned()
```

[Разбор связанной реализации](symbols-0203.md#sym-202875)

<a id="sym-203117"></a>

## UPropertyValue::IsNumericPropertyUnsigned

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 118 · prototype

```
UE_API bool UPropertyValue::IsNumericPropertyUnsigned()
```

[Разбор связанной реализации](symbols-0203.md#sym-202876)

<a id="sym-203118"></a>

## UPropertyValue::IsNumericPropertyFloatingPoint

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 119 · prototype

```
UE_API bool UPropertyValue::IsNumericPropertyFloatingPoint()
```

[Разбор связанной реализации](symbols-0203.md#sym-202877)

<a id="sym-203119"></a>

## UPropertyValue::GetNamePropertyName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 122 · prototype

```
UE_API const FName & UPropertyValue::GetNamePropertyName() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202878)

Комментарий исходника

```
Utility functions for string properties
```

<a id="sym-203120"></a>

## UPropertyValue::GetStrPropertyString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 123 · prototype

```
UE_API const FString & UPropertyValue::GetStrPropertyString() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202879)

<a id="sym-203121"></a>

## UPropertyValue::GetTextPropertyText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 124 · prototype

```
UE_API const FText & UPropertyValue::GetTextPropertyText() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202880)

<a id="sym-203122"></a>

## UPropertyValue::GetPropertyName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 126 · prototype

```
UE_API FName UPropertyValue::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202881)

<a id="sym-203123"></a>

## UPropertyValue::GetPropertyTooltip

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 128 · prototype

```
UE_API FText UPropertyValue::GetPropertyTooltip() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202882)

<a id="sym-203124"></a>

## UPropertyValue::GetFullDisplayString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 130 · prototype

```
UE_API const FString & UPropertyValue::GetFullDisplayString() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202883)

<a id="sym-203125"></a>

## UPropertyValue::GetLeafDisplayString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 131 · prototype

```
UE_API FString UPropertyValue::GetLeafDisplayString() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202884)

<a id="sym-203126"></a>

## UPropertyValue::GetBaseDisplayString

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 132 · prototype

```
UE_API FString UPropertyValue::GetBaseDisplayString() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202885)

<a id="sym-203127"></a>

## UPropertyValue::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 133 · prototype

```
UE_API int32 UPropertyValue::GetValueSizeInBytes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202886)

<a id="sym-203128"></a>

## UPropertyValue::GetPropertyOffsetInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 134 · prototype

```
UE_API int32 UPropertyValue::GetPropertyOffsetInBytes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202887)

<a id="sym-203129"></a>

## UPropertyValue::HasRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 137 · prototype

```
UE_API bool UPropertyValue::HasRecordedData() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202888)

<a id="sym-203130"></a>

## UPropertyValue::GetRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 138 · prototype

```
UE_API const TArray<uint8> & UPropertyValue::GetRecordedData()
```

[Разбор связанной реализации](symbols-0203.md#sym-202889)

<a id="sym-203131"></a>

## UPropertyValue::SetRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 139 · prototype

```
UE_API void UPropertyValue::SetRecordedData(const uint8 * NewDataBytes,int32 NumBytes,int32 Offset=0)
```

[Разбор связанной реализации](symbols-0203.md#sym-202890)

<a id="sym-203132"></a>

## UPropertyValue::GetDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 140 · prototype

```
UE_API const TArray<uint8> & UPropertyValue::GetDefaultValue()
```

[Разбор связанной реализации](symbols-0203.md#sym-202894)

<a id="sym-203133"></a>

## UPropertyValue::ClearDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 141 · prototype

```
UE_API void UPropertyValue::ClearDefaultValue()
```

[Разбор связанной реализации](symbols-0203.md#sym-202895)

<a id="sym-203134"></a>

## UPropertyValue::IsRecordedDataCurrent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 144 · prototype

```
UE_API bool UPropertyValue::IsRecordedDataCurrent()
```

[Разбор связанной реализации](symbols-0203.md#sym-202896)

Комментарий исходника

```
Returns true if our recorded data would remain the same if we called
RecordDataFromResolvedObject right now
```

<a id="sym-203135"></a>

## UPropertyValue::GetOnPropertyApplied

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 146 · prototype

```
UE_API FOnPropertyApplied & UPropertyValue::GetOnPropertyApplied()
```

[Разбор связанной реализации](symbols-0203.md#sym-202897)

<a id="sym-203136"></a>

## UPropertyValue::GetOnPropertyRecorded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 147 · prototype

```
UE_API FOnPropertyRecorded & UPropertyValue::GetOnPropertyRecorded()
```

[Разбор связанной реализации](symbols-0203.md#sym-202898)

<a id="sym-203137"></a>

## UPropertyValue::GetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 153 · prototype

```
UE_API uint32 UPropertyValue::GetDisplayOrder() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202891)

Комментарий исходника

```
Get the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-203138"></a>

## UPropertyValue::SetDisplayOrder

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 158 · prototype

```
UE_API void UPropertyValue::SetDisplayOrder(uint32 InDisplayOrder)
```

[Разбор связанной реализации](symbols-0203.md#sym-202892)

Комментарий исходника

```
Set the order with which the VariantManager should display this in a property list. Lower values will be shown higher up
```

<a id="sym-203139"></a>

## UPropertyValue::SetRecordedDataInternal

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 163 · prototype

```
UE_API void UPropertyValue::SetRecordedDataInternal(const uint8 * NewDataBytes,int32 NumBytes,int32 Offset=0)
```

[Разбор связанной реализации](symbols-0203.md#sym-202893)

<a id="sym-203140"></a>

## UPropertyValue::GetProperty

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 165 · prototype

```
UE_API FProperty * UPropertyValue::GetProperty() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202899)

<a id="sym-203141"></a>

## UPropertyValue::ApplyViaFunctionSetter

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 169 · prototype

```
UE_API void UPropertyValue::ApplyViaFunctionSetter(UObject * TargetObject)
```

[Разбор связанной реализации](symbols-0203.md#sym-202900)

Комментарий исходника

```
Applies the recorded data to the TargetObject via the PropertySetter function
(e.g. SetIntensity instead of setting the Intensity UPROPERTY directly)
```

<a id="sym-203142"></a>

## UPropertyValue::ResolveUSCSNodeRecursive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 172 · prototype

```
UE_API bool UPropertyValue::ResolveUSCSNodeRecursive(const USCS_Node * Node,int32 SegmentIndex)
```

[Разбор связанной реализации](symbols-0203.md#sym-202901)

Комментарий исходника

```
Recursively navigate the component/USCS_Node hierarchy trying to resolve our property path
```

<a id="sym-203143"></a>

## UPropertyValue::ResolvePropertiesRecursive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 173 · prototype

```
UE_API bool UPropertyValue::ResolvePropertiesRecursive(UStruct * ContainerClass,void * ContainerAddress,int32 PropertyIndex)
```

[Разбор связанной реализации](symbols-0203.md#sym-202902)

<a id="sym-203144"></a>

## UPropertyValue::OnPIEEnded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 179 · prototype

```
UE_API void UPropertyValue::OnPIEEnded(const bool bIsSimulatingInEditor)
```

[Разбор связанной реализации](symbols-0203.md#sym-202851)

<a id="sym-203145"></a>

## UPropertyValueTransform::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 245 · prototype

```
UE_API void UPropertyValueTransform::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202904)

Комментарий исходника

```
UObject Interface
```

<a id="sym-203146"></a>

## UPropertyValueVisibility::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValue.h, строка 256 · prototype

```
UE_API void UPropertyValueVisibility::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202906)

Комментарий исходника

```
UObject Interface
```

<a id="sym-203147"></a>

## UPropertyValueColor::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueColor.h, строка 21 · prototype

```
UE_API TArray<uint8> UPropertyValueColor::GetDataFromResolvedObject() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202908)

Комментарий исходника

```
UPropertyValue interface
```

<a id="sym-203148"></a>

## UPropertyValueColor::GetStructPropertyStruct

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueColor.h, строка 22 · prototype

```
UE_API UScriptStruct * UPropertyValueColor::GetStructPropertyStruct() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202909)

<a id="sym-203149"></a>

## UPropertyValueColor::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueColor.h, строка 23 · prototype

```
UE_API int32 UPropertyValueColor::GetValueSizeInBytes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202910)

<a id="sym-203150"></a>

## UPropertyValueMaterial::GetMaterial

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 20 · prototype

```
UE_API UMaterialInterface * UPropertyValueMaterial::GetMaterial()
```

[Разбор связанной реализации](symbols-0203.md#sym-202912)

<a id="sym-203151"></a>

## UPropertyValueMaterial::SetMaterial

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 21 · prototype

```
UE_API void UPropertyValueMaterial::SetMaterial(UMaterialInterface * Mat)
```

[Разбор связанной реализации](symbols-0203.md#sym-202913)

<a id="sym-203152"></a>

## UPropertyValueMaterial::Resolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 28 · prototype

```
UE_API bool UPropertyValueMaterial::Resolve(UObject * OnObject=nullptr)
```

[Разбор связанной реализации](symbols-0203.md#sym-202914)

Комментарий исходника

```
Our leaf property will always be OverrideMaterials/OverrideMaterials[0] just for the
type/size/class information. It will normally fail to resolve if the StaticMeshComponent
is just using default materials though, so we have to intercept resolve calls and handle
them in a specific way. This will also let us zero out the value ptr and other things
that shouldn't be used by themselves
```

<a id="sym-203153"></a>

## UPropertyValueMaterial::ContainsProperty

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 30 · prototype

```
UE_API bool UPropertyValueMaterial::ContainsProperty(const FProperty * Prop) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202915)

<a id="sym-203154"></a>

## UPropertyValueMaterial::GetPropertyParentContainerClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 32 · prototype

```
UE_API UStruct * UPropertyValueMaterial::GetPropertyParentContainerClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202916)

<a id="sym-203155"></a>

## UPropertyValueMaterial::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 34 · prototype

```
UE_API TArray<uint8> UPropertyValueMaterial::GetDataFromResolvedObject() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202917)

<a id="sym-203156"></a>

## UPropertyValueMaterial::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 35 · prototype

```
UE_API void UPropertyValueMaterial::ApplyDataToResolvedObject()
```

[Разбор связанной реализации](symbols-0203.md#sym-202918)

<a id="sym-203157"></a>

## UPropertyValueMaterial::GetPropertyClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 37 · prototype

```
UE_API FFieldClass * UPropertyValueMaterial::GetPropertyClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202919)

<a id="sym-203158"></a>

## UPropertyValueMaterial::GetObjectPropertyObjectClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 38 · prototype

```
UE_API UClass * UPropertyValueMaterial::GetObjectPropertyObjectClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202920)

<a id="sym-203159"></a>

## UPropertyValueMaterial::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 40 · prototype

```
UE_API int32 UPropertyValueMaterial::GetValueSizeInBytes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202921)

<a id="sym-203160"></a>

## UPropertyValueMaterial::GetDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueMaterial.h, строка 42 · prototype

```
UE_API const TArray<uint8> & UPropertyValueMaterial::GetDefaultValue()
```

[Разбор связанной реализации](symbols-0203.md#sym-202922)

<a id="sym-203161"></a>

## UPropertyValueOption::Resolve

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueOption.h, строка 19 · prototype

```
UE_API bool UPropertyValueOption::Resolve(UObject * OnObject=nullptr)
```

[Разбор связанной реализации](symbols-0203.md#sym-202924)

Комментарий исходника

```
UPropertyValue interface
```

<a id="sym-203162"></a>

## UPropertyValueOption::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueOption.h, строка 20 · prototype

```
UE_API TArray<uint8> UPropertyValueOption::GetDataFromResolvedObject() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202925)

<a id="sym-203163"></a>

## UPropertyValueOption::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueOption.h, строка 21 · prototype

```
UE_API void UPropertyValueOption::ApplyDataToResolvedObject()
```

[Разбор связанной реализации](symbols-0203.md#sym-202926)

<a id="sym-203164"></a>

## UPropertyValueOption::GetDefaultValue

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueOption.h, строка 22 · prototype

```
UE_API const TArray<uint8> & UPropertyValueOption::GetDefaultValue()
```

[Разбор связанной реализации](symbols-0203.md#sym-202927)

<a id="sym-203165"></a>

## UPropertyValueOption::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueOption.h, строка 23 · prototype

```
UE_API int32 UPropertyValueOption::GetValueSizeInBytes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202928)

<a id="sym-203166"></a>

## UPropertyValueSoftObject::GetValueSizeInBytes

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 26 · prototype

```
UE_API int32 UPropertyValueSoftObject::GetValueSizeInBytes() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202930)

Комментарий исходника

```
UPropertyValue interface
```

<a id="sym-203167"></a>

## UPropertyValueSoftObject::GetPropertyClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 27 · prototype

```
UE_API FFieldClass * UPropertyValueSoftObject::GetPropertyClass() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202931)

<a id="sym-203168"></a>

## UPropertyValueSoftObject::ApplyDataToResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 29 · prototype

```
UE_API void UPropertyValueSoftObject::ApplyDataToResolvedObject()
```

[Разбор связанной реализации](symbols-0203.md#sym-202932)

<a id="sym-203169"></a>

## UPropertyValueSoftObject::GetDataFromResolvedObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 30 · prototype

```
UE_API TArray<uint8> UPropertyValueSoftObject::GetDataFromResolvedObject() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202933)

<a id="sym-203170"></a>

## UPropertyValueSoftObject::ApplyViaFunctionSetter

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 32 · prototype

```
UE_API void UPropertyValueSoftObject::ApplyViaFunctionSetter(UObject * TargetObject)
```

[Разбор связанной реализации](symbols-0203.md#sym-202934)

<a id="sym-203171"></a>

## UPropertyValueSoftObject::IsRecordedDataCurrent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 34 · prototype

```
UE_API bool UPropertyValueSoftObject::IsRecordedDataCurrent()
```

[Разбор связанной реализации](symbols-0203.md#sym-202936)

<a id="sym-203172"></a>

## UPropertyValueSoftObject::SetRecordedData

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/PropertyValueSoftObject.h, строка 36 · prototype

```
UE_API void UPropertyValueSoftObject::SetRecordedData(const uint8 * NewDataBytes,int32 NumBytes,int32 Offset=0)
```

[Разбор связанной реализации](symbols-0203.md#sym-202937)

<a id="sym-203173"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSwitchActorSwitch,int32)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSwitchActorSwitch,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-203174"></a>

## ASwitchActor::ASwitchActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 27 · prototype

```
UE_API ASwitchActor::ASwitchActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0203.md#sym-202939)

<a id="sym-203175"></a>

## ASwitchActor::GetOptions

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 30 · prototype

```
UE_API TArray<AActor * > ASwitchActor::GetOptions() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202940)

<a id="sym-203176"></a>

## ASwitchActor::GetSelectedOption

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 33 · prototype

```
UE_API int32 ASwitchActor::GetSelectedOption() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202942)

<a id="sym-203177"></a>

## ASwitchActor::SelectOption

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 36 · prototype

```
UE_API void ASwitchActor::SelectOption(int32 OptionIndex)
```

[Разбор связанной реализации](symbols-0203.md#sym-202943)

<a id="sym-203178"></a>

## ASwitchActor::GetOnSwitchDelegate

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 38 · prototype

```
UE_API FOnSwitchActorSwitch & ASwitchActor::GetOnSwitchDelegate()
```

[Разбор связанной реализации](symbols-0203.md#sym-202944)

<a id="sym-203179"></a>

## ASwitchActor::SetVisibility

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 43 · prototype

```
void ASwitchActor::SetVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0203.md#sym-202945)

Комментарий исходника

```
Dedicated function to set our visibility so that we can restore our component
hierarchy to the last-set option, in case e.g. we're overriden by a parent ASwitchActor
```

<a id="sym-203180"></a>

## ASwitchActor::PostLoad

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/SwitchActor.h, строка 45 · prototype

```
UE_API void ASwitchActor::PostLoad()
```

[Разбор связанной реализации](symbols-0203.md#sym-202946)

<a id="sym-203181"></a>

## ThumbnailGenerator::GenerateThumbnailFromTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/ThumbnailGenerator.h, строка 13 · prototype

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromTexture(UTexture2D * InImage)
```

[Разбор связанной реализации](symbols-0203.md#sym-202950)

<a id="sym-203182"></a>

## ThumbnailGenerator::GenerateThumbnailFromFile

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/ThumbnailGenerator.h, строка 14 · prototype

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromFile(FString FilePath)
```

[Разбор связанной реализации](symbols-0203.md#sym-202951)

<a id="sym-203183"></a>

## ThumbnailGenerator::GenerateThumbnailFromCamera

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/ThumbnailGenerator.h, строка 15 · prototype

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromCamera(UObject * WorldContextObject,const FTransform & CameraTransform,float FOVDegrees=50.0f,float MinZ=50.0f,float Gamma=2.2f)
```

[Разбор связанной реализации](symbols-0203.md#sym-202952)

<a id="sym-203184"></a>

## ThumbnailGenerator::GenerateThumbnailFromEditorViewport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/ThumbnailGenerator.h, строка 16 · prototype

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromEditorViewport()
```

[Разбор связанной реализации](symbols-0203.md#sym-202953)

<a id="sym-203185"></a>

## ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/ThumbnailGenerator.h, строка 17 · prototype

```
UTexture2D * ThumbnailGenerator::GenerateThumbnailFromObjectThumbnail(UObject * Object)
```

[Разбор связанной реализации](symbols-0203.md#sym-202954)

<a id="sym-203186"></a>

## FVariantDependency::GENERATED_USTRUCT_BODY

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 21 · prototype

```
FVariantDependency::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-203187"></a>

## UVariant::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 41 · prototype

```
UVariant::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVariantChanged,UVariant *)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVariantChanged,UVariant *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-203188"></a>

## UVariant::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 51 · prototype

```
UE_API class UVariantSet * UVariant::GetParent()
```

[Разбор связанной реализации](symbols-0203.md#sym-202957)

<a id="sym-203189"></a>

## UVariant::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 54 · prototype

```
UE_API void UVariant::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202958)

Комментарий исходника

```
UObject Interface
```

<a id="sym-203190"></a>

## UVariant::SetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 58 · prototype

```
UE_API void UVariant::SetDisplayText(const FText & NewDisplayText)
```

[Разбор связанной реализации](symbols-0203.md#sym-202959)

<a id="sym-203191"></a>

## UVariant::GetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 61 · prototype

```
UE_API FText UVariant::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202960)

<a id="sym-203192"></a>

## UVariant::AddBindings

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 64 · prototype

```
UE_API void UVariant::AddBindings(const TArray<UVariantObjectBinding * > & NewBindings,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0203.md#sym-202961)

Комментарий исходника

```
In case of a duplicate binding these will destroy the older bindings
```

<a id="sym-203193"></a>

## UVariant::GetBindingIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 65 · prototype

```
UE_API int32 UVariant::GetBindingIndex(UVariantObjectBinding * Binding)
```

[Разбор связанной реализации](symbols-0203.md#sym-202962)

<a id="sym-203194"></a>

## UVariant::GetBindings

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 66 · prototype

```
UE_API const TArray<UVariantObjectBinding * > & UVariant::GetBindings() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202963)

<a id="sym-203195"></a>

## UVariant::RemoveBindings

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 67 · prototype

```
UE_API void UVariant::RemoveBindings(const TArray<UVariantObjectBinding * > & Bindings)
```

[Разбор связанной реализации](symbols-0203.md#sym-202964)

<a id="sym-203196"></a>

## UVariant::GetNumActors

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 70 · prototype

```
UE_API int32 UVariant::GetNumActors()
```

[Разбор связанной реализации](symbols-0203.md#sym-202965)

<a id="sym-203197"></a>

## UVariant::GetActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 73 · prototype

```
UE_API AActor * UVariant::GetActor(int32 ActorIndex)
```

[Разбор связанной реализации](symbols-0203.md#sym-202966)

<a id="sym-203198"></a>

## UVariant::GetBindingByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 75 · prototype

```
UE_API UVariantObjectBinding * UVariant::GetBindingByName(const FString & ActorName)
```

[Разбор связанной реализации](symbols-0203.md#sym-202967)

<a id="sym-203199"></a>

## UVariant::SwitchOn

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 78 · prototype

```
UE_API void UVariant::SwitchOn()
```

[Разбор связанной реализации](symbols-0203.md#sym-202969)

<a id="sym-203200"></a>

## UVariant::IsActive

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 82 · prototype

```
UE_API bool UVariant::IsActive()
```

[Разбор связанной реализации](symbols-0203.md#sym-202970)

Комментарий исходника

```
Returns true if none of our properties are dirty
```

<a id="sym-203201"></a>

## UVariant::SetThumbnailFromObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 85 · prototype

```
UE_API void UVariant::SetThumbnailFromObject(UObject * ObjectThumbnail)
```

[Разбор связанной реализации](symbols-0203.md#sym-202971)

<a id="sym-203202"></a>

## UVariant::SetThumbnailFromTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 89 · prototype

```
UE_API void UVariant::SetThumbnailFromTexture(UTexture2D * NewThumbnail)
```

[Разбор связанной реализации](symbols-0203.md#sym-202972)

Комментарий исходника

```
Sets the thumbnail to use for this variant. Can receive nullptr to clear it
```

<a id="sym-203203"></a>

## UVariant::SetThumbnailFromFile

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 92 · prototype

```
UE_API void UVariant::SetThumbnailFromFile(FString FilePath)
```

[Разбор связанной реализации](symbols-0203.md#sym-202973)

<a id="sym-203204"></a>

## UVariant::SetThumbnailFromCamera

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 95 · prototype

```
UE_API void UVariant::SetThumbnailFromCamera(UObject * WorldContextObject,const FTransform & CameraTransform,float FOVDegrees=50.0f,float MinZ=50.0f,float Gamma=2.2f)
```

[Разбор связанной реализации](symbols-0203.md#sym-202974)

<a id="sym-203205"></a>

## UVariant::SetThumbnailFromEditorViewport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 99 · prototype

```
UE_API void UVariant::SetThumbnailFromEditorViewport()
```

[Разбор связанной реализации](symbols-0203.md#sym-202975)

Комментарий исходника

```
Sets the thumbnail from the active editor viewport. Doesn't do anything if the Editor is not available
```

<a id="sym-203206"></a>

## UVariant::GetThumbnail

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 103 · prototype

```
UE_API UTexture2D * UVariant::GetThumbnail()
```

[Разбор связанной реализации](symbols-0203.md#sym-202976)

Комментарий исходника

```
Gets the thumbnail currently used for this variant
```

<a id="sym-203207"></a>

## UVariant::GetDependents

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 107 · prototype

```
UE_API TArray<UVariant * > UVariant::GetDependents(ULevelVariantSets * LevelVariantSets,bool bOnlyEnabledDependencies)
```

[Разбор связанной реализации](symbols-0203.md#sym-202978)

Комментарий исходника

```
Returns all the variants that have this variant as a dependency
```

<a id="sym-203208"></a>

## UVariant::IsValidDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 110 · prototype

```
UE_API bool UVariant::IsValidDependency(const UVariant * Other) const
```

[Разбор связанной реализации](symbols-0203.md#sym-202979)

Комментарий исходника

```
Returns if we can safely trigger Other as a dependency without the danger of cycles
```

<a id="sym-203209"></a>

## UVariant::AddDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 113 · prototype

```
UE_API int32 UVariant::AddDependency(FVariantDependency & Dependency)
```

[Разбор связанной реализации](symbols-0203.md#sym-202980)

<a id="sym-203210"></a>

## UVariant::GetDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 118 · prototype

```
UE_API FVariantDependency & UVariant::GetDependency(int32 Index)
```

[Разбор связанной реализации](symbols-0203.md#sym-202981)

Комментарий исходника

```
Returning by reference in blueprint doesn't seem to work if we want to later modify the FVariantDependency, so
here we leave the return type without UPARAM(ref) so C++ code can use it as ref, while this function in blueprint returns by value
```

<a id="sym-203211"></a>

## UVariant::SetDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 121 · prototype

```
UE_API void UVariant::SetDependency(int32 Index,FVariantDependency & Dependency)
```

[Разбор связанной реализации](symbols-0203.md#sym-202982)

<a id="sym-203212"></a>

## UVariant::DeleteDependency

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 124 · prototype

```
UE_API void UVariant::DeleteDependency(int32 Index)
```

[Разбор связанной реализации](symbols-0203.md#sym-202983)

<a id="sym-203213"></a>

## UVariant::GetNumDependencies

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 127 · prototype

```
UE_API int32 UVariant::GetNumDependencies()
```

[Разбор связанной реализации](symbols-0203.md#sym-202984)

<a id="sym-203214"></a>

## UVariant::SetThumbnailInternal

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/Variant.h, строка 130 · prototype

```
UE_API void UVariant::SetThumbnailInternal(UTexture2D * NewThumbnail)
```

[Разбор связанной реализации](symbols-0203.md#sym-202977)

<a id="sym-203215"></a>

## IVariantManagerContentModule::Get

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantManagerContentModule.h, строка 13 · function

```
IVariantManagerContentModule & IVariantManagerContentModule::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает FModuleManager::LoadModuleChecked<IVariantManagerContentModule>(VARIANTMANAGERCONTENTMODULE_MODULE_NAME)
```

<a id="sym-203216"></a>

## IVariantManagerContentModule::IsAvailable

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantManagerContentModule.h, строка 18 · function

```
bool IVariantManagerContentModule::IsAvailable()
```

AST · строки 18–21

```
20 Возвращает FModuleManager::Get().IsModuleLoaded(VARIANTMANAGERCONTENTMODULE_MODULE_NAME)
```

<a id="sym-203217"></a>

## UVariantObjectBinding::SetObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 20 · prototype

```
UE_API void UVariantObjectBinding::SetObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0203.md#sym-202991)

<a id="sym-203218"></a>

## UVariantObjectBinding::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 22 · prototype

```
UE_API class UVariant * UVariantObjectBinding::GetParent()
```

[Разбор связанной реализации](symbols-0203.md#sym-202992)

<a id="sym-203219"></a>

## UVariantObjectBinding::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 25 · prototype

```
UE_API void UVariantObjectBinding::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0203.md#sym-202993)

Комментарий исходника

```
UObject Interface
```

<a id="sym-203220"></a>

## UVariantObjectBinding::GetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 28 · prototype

```
UE_API FText UVariantObjectBinding::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202994)

<a id="sym-203221"></a>

## UVariantObjectBinding::GetObjectPath

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 30 · prototype

```
UE_API FString UVariantObjectBinding::GetObjectPath() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202995)

<a id="sym-203222"></a>

## UVariantObjectBinding::GetObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 31 · prototype

```
UE_API UObject * UVariantObjectBinding::GetObject() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202996)

<a id="sym-203223"></a>

## UVariantObjectBinding::AddCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 33 · prototype

```
UE_API void UVariantObjectBinding::AddCapturedProperties(const TArray<UPropertyValue * > & Properties)
```

[Разбор связанной реализации](symbols-0203.md#sym-202997)

<a id="sym-203224"></a>

## UVariantObjectBinding::GetCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 34 · prototype

```
UE_API const TArray<UPropertyValue * > & UVariantObjectBinding::GetCapturedProperties() const
```

[Разбор связанной реализации](symbols-0203.md#sym-202998)

<a id="sym-203225"></a>

## UVariantObjectBinding::RemoveCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 35 · prototype

```
UE_API void UVariantObjectBinding::RemoveCapturedProperties(const TArray<UPropertyValue * > & Properties)
```

[Разбор связанной реализации](symbols-0203.md#sym-202999)

<a id="sym-203226"></a>

## UVariantObjectBinding::SortCapturedProperties

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 36 · prototype

```
UE_API void UVariantObjectBinding::SortCapturedProperties()
```

[Разбор связанной реализации](symbols-0203.md#sym-203000)

<a id="sym-203227"></a>

## UVariantObjectBinding::AddFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 38 · prototype

```
UE_API void UVariantObjectBinding::AddFunctionCallers(const TArray<FFunctionCaller> & InFunctionCallers)
```

[Разбор связанной реализации](symbols-0204.md#sym-203002)

<a id="sym-203228"></a>

## UVariantObjectBinding::GetFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 39 · prototype

```
UE_API TArray<FFunctionCaller> & UVariantObjectBinding::GetFunctionCallers()
```

[Разбор связанной реализации](symbols-0204.md#sym-203003)

<a id="sym-203229"></a>

## UVariantObjectBinding::GetFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 40 · prototype

```
UE_API const TArray<FFunctionCaller> & UVariantObjectBinding::GetFunctionCallers() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203004)

<a id="sym-203230"></a>

## UVariantObjectBinding::RemoveFunctionCallers

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 41 · prototype

```
UE_API void UVariantObjectBinding::RemoveFunctionCallers(const TArray<FFunctionCaller * > & InFunctionCallers)
```

[Разбор связанной реализации](symbols-0204.md#sym-203005)

<a id="sym-203231"></a>

## UVariantObjectBinding::ExecuteTargetFunction

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 42 · prototype

```
UE_API void UVariantObjectBinding::ExecuteTargetFunction(FName FunctionName)
```

[Разбор связанной реализации](symbols-0204.md#sym-203011)

<a id="sym-203232"></a>

## UVariantObjectBinding::ExecuteAllTargetFunctions

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 43 · prototype

```
UE_API void UVariantObjectBinding::ExecuteAllTargetFunctions()
```

[Разбор связанной реализации](symbols-0204.md#sym-203014)

<a id="sym-203233"></a>

## UVariantObjectBinding::UpdateFunctionCallerNames

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantObjectBinding.h, строка 46 · prototype

```
UE_API void UVariantObjectBinding::UpdateFunctionCallerNames()
```

[Разбор связанной реализации](symbols-0204.md#sym-203015)

<a id="sym-203234"></a>

## UVariantSet::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 20 · prototype

```
UVariantSet::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVariantSetChanged,UVariantSet *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVariantSetChanged,UVariantSet *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-203235"></a>

## UVariantSet::GetParent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 24 · prototype

```
UE_API class ULevelVariantSets * UVariantSet::GetParent()
```

[Разбор связанной реализации](symbols-0204.md#sym-203018)

<a id="sym-203236"></a>

## UVariantSet::Serialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 27 · prototype

```
UE_API void UVariantSet::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0204.md#sym-203019)

Комментарий исходника

```
UObject Interface
```

<a id="sym-203237"></a>

## UVariantSet::IsExpanded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 32 · prototype

```
UE_API bool UVariantSet::IsExpanded() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203020)

Комментарий исходника

```
Sets whether this variant set is expanded or not when displayed
in a variant manager
```

<a id="sym-203238"></a>

## UVariantSet::SetExpanded

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 33 · prototype

```
UE_API void UVariantSet::SetExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0204.md#sym-203021)

<a id="sym-203239"></a>

## UVariantSet::SetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 36 · prototype

```
UE_API void UVariantSet::SetDisplayText(const FText & NewDisplayText)
```

[Разбор связанной реализации](symbols-0204.md#sym-203022)

<a id="sym-203240"></a>

## UVariantSet::GetDisplayText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 39 · prototype

```
UE_API FText UVariantSet::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203023)

<a id="sym-203241"></a>

## UVariantSet::GetUniqueVariantName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 41 · prototype

```
UE_API FString UVariantSet::GetUniqueVariantName(const FString & InPrefix) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203024)

<a id="sym-203242"></a>

## UVariantSet::AddVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 43 · prototype

```
UE_API void UVariantSet::AddVariants(const TArray<UVariant * > & NewVariants,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0204.md#sym-203025)

<a id="sym-203243"></a>

## UVariantSet::GetVariantIndex

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 45 · prototype

```
UE_API int32 UVariantSet::GetVariantIndex(UVariant * Var) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203026)

<a id="sym-203244"></a>

## UVariantSet::GetVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 46 · prototype

```
UE_API const TArray<UVariant * > & UVariantSet::GetVariants() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203027)

<a id="sym-203245"></a>

## UVariantSet::RemoveVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 47 · prototype

```
UE_API void UVariantSet::RemoveVariants(const TArray<UVariant * > & InVariants)
```

[Разбор связанной реализации](symbols-0204.md#sym-203028)

<a id="sym-203246"></a>

## UVariantSet::GetNumVariants

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 50 · prototype

```
UE_API int32 UVariantSet::GetNumVariants() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203029)

<a id="sym-203247"></a>

## UVariantSet::GetVariant

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 53 · prototype

```
UE_API UVariant * UVariantSet::GetVariant(int32 VariantIndex)
```

[Разбор связанной реализации](symbols-0204.md#sym-203030)

<a id="sym-203248"></a>

## UVariantSet::GetVariantByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 56 · prototype

```
UE_API UVariant * UVariantSet::GetVariantByName(FString VariantName)
```

[Разбор связанной реализации](symbols-0204.md#sym-203031)

<a id="sym-203249"></a>

## UVariantSet::GetVariantIndexByName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 59 · prototype

```
UE_API int32 UVariantSet::GetVariantIndexByName(FString VariantName) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203033)

<a id="sym-203250"></a>

## UVariantSet::SetThumbnailFromObject

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 63 · prototype

```
UE_API void UVariantSet::SetThumbnailFromObject(UObject * ObjectThumbnail)
```

[Разбор связанной реализации](symbols-0204.md#sym-203035)

Комментарий исходника

```
Sets the thumbnail to use for this variant set. Can receive nullptr to clear it
```

<a id="sym-203251"></a>

## UVariantSet::SetThumbnailFromTexture

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 66 · prototype

```
UE_API void UVariantSet::SetThumbnailFromTexture(UTexture2D * NewThumbnail)
```

[Разбор связанной реализации](symbols-0204.md#sym-203036)

<a id="sym-203252"></a>

## UVariantSet::SetThumbnailFromFile

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 69 · prototype

```
UE_API void UVariantSet::SetThumbnailFromFile(FString FilePath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203037)

<a id="sym-203253"></a>

## UVariantSet::SetThumbnailFromCamera

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 72 · prototype

```
UE_API void UVariantSet::SetThumbnailFromCamera(UObject * WorldContextObject,const FTransform & CameraTransform,float FOVDegrees=50.0f,float MinZ=50.0f,float Gamma=2.2f)
```

[Разбор связанной реализации](symbols-0204.md#sym-203038)

<a id="sym-203254"></a>

## UVariantSet::SetThumbnailFromEditorViewport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 76 · prototype

```
UE_API void UVariantSet::SetThumbnailFromEditorViewport()
```

[Разбор связанной реализации](symbols-0204.md#sym-203039)

Комментарий исходника

```
Sets the thumbnail from the active editor viewport. Doesn't do anything if the Editor is not available
```

<a id="sym-203255"></a>

## UVariantSet::GetThumbnail

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 80 · prototype

```
UE_API UTexture2D * UVariantSet::GetThumbnail()
```

[Разбор связанной реализации](symbols-0204.md#sym-203040)

Комментарий исходника

```
Gets the thumbnail currently used for this variant set
```

<a id="sym-203256"></a>

## UVariantSet::SetThumbnailInternal

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/Public/VariantSet.h, строка 83 · prototype

```
void UVariantSet::SetThumbnailInternal(UTexture2D * NewThumbnail)
```

[Разбор связанной реализации](symbols-0204.md#sym-203041)

<a id="sym-203257"></a>

## UAssetDefinition_LevelVariantSets::GetAssetDisplayName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 17 · function

```
FText UAssetDefinition_LevelVariantSets::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_LevelVariantSets", "Level Variant Sets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_LevelVariantSets", "Level Variant Sets")
```

<a id="sym-203258"></a>

## UAssetDefinition_LevelVariantSets::GetAssetClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 22 · function

```
TSoftClassPtr<> UAssetDefinition_LevelVariantSets::GetAssetClass() const
```

Возвращает результат ULevelVariantSets::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ULevelVariantSets::StaticClass()
```

<a id="sym-203259"></a>

## UAssetDefinition_LevelVariantSets::OpenAssets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 27 · function

```
EAssetCommandResult UAssetDefinition_LevelVariantSets::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 27–36

```
29 Перебор — for (ULevelVariantSets* LevelVariantSets : OpenArgs.LoadObjects<ULevelVariantSets>())
31   Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = IVariantManagerContentEditorModule::Get();
32   Вызывает ContentEditorModule.GetOnLevelVariantSetsEditorOpened().ExecuteIfBound(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, LevelVariantSets)
35 Возвращает EAssetCommandResult::Handled
```

<a id="sym-203260"></a>

## UAssetDefinition_LevelVariantSets::GetAssetCategories

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 38 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelVariantSets::GetAssetCategories() const
```

AST · строки 38–45

```
40 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, LOCTEXT("LevelVariantSets", "Other"), ECategoryMenuType::Section) };
44 Возвращает Categories
```

<a id="sym-203261"></a>

## UAssetDefinition_LevelVariantSets::CanLocalize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 47 · function

```
FAssetSupportResponse UAssetDefinition_LevelVariantSets::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-203262"></a>

## UAssetDefinition_LevelVariantSets::GetAssetOpenSupport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 52 · function

```
FAssetOpenSupport UAssetDefinition_LevelVariantSets::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric)
```

<a id="sym-203263"></a>

## UAssetDefinition_LevelVariantSets::GetThumbnailBrush

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 57 · function

```
const FSlateBrush * UAssetDefinition_LevelVariantSets::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 57–60

```
59 Возвращает FVariantManagerContentStyle::Get().GetBrush("VariantManager.Icon")
```

<a id="sym-203264"></a>

## MenuExtension_LevelVariantSets::__anonb50a5af00102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 64 · function

```
MenuExtension_LevelVariantSets::__anonb50a5af00102
```

Лямбда AST · строки 64–96

```
64 Захват лямбды — []
65 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULevelVariantSets::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> Assets = CBContext->GetSelectedAssetsOfType(ULevelVariantSets::StaticClass()); InSection.AddMenuEntry( "LevelVariantSetAssetActions_CreateActorText", LOCTEXT("CreateActorText", "Create LevelVariantSets actor"), LOCTEXT("CreateActorTooltip", "Creates a new ALevelVariantSetsActor AActor and add it to the scene"), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { IVariantManagerContentEditorModule& ContentEditorModule = IVariantManagerContentEditorModule::Get(); for (ULevelVariantSets* LevelVariantSets : CBContext->LoadSelectedObjects<ULevelVariantSets>()) { ContentEditorModule.GetOrCreateLevelVariantSetsActor(LevelVariantSets, true); } } })); } })); }))
```

<a id="sym-203265"></a>

## MenuExtension_LevelVariantSets::__anonb50a5af00102::__anonb50a5af00202

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 66 · function

```
MenuExtension_LevelVariantSets::__anonb50a5af00102::__anonb50a5af00202()
```

Лямбда AST · строки 66–95

```
65 Захват лямбды — []
67 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
68 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULevelVariantSets::StaticClass());
70 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
71 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> Assets = CBContext->GetSelectedAssetsOfType(ULevelVariantSets::StaticClass()); InSection.AddMenuEntry( "LevelVariantSetAssetActions_CreateActorText", LOCTEXT("CreateActorText", "Create LevelVariantSets actor"), LOCTEXT("CreateActorTooltip", "Creates a new ALevelVariantSetsActor AActor and add it to the scene"), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { IVariantManagerContentEditorModule& ContentEditorModule = IVariantManagerContentEditorModule::Get(); for (ULevelVariantSets* LevelVariantSets : CBContext->LoadSelectedObjects<ULevelVariantSets>()) { ContentEditorModule.GetOrCreateLevelVariantSetsActor(LevelVariantSets, true); } } })); } }))
```

<a id="sym-203266"></a>

## MenuExtension_LevelVariantSets::__anonb50a5af00102::__anonb50a5af00202::__anonb50a5af00302

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 72 · function

```
MenuExtension_LevelVariantSets::__anonb50a5af00102::__anonb50a5af00202::__anonb50a5af00302(FToolMenuSection& InSection)
```

Лямбда AST · строки 72–94

```
71 Захват лямбды — []
73 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
75   Объявляет — TArray<FAssetData> Assets = CBContext->GetSelectedAssetsOfType(ULevelVariantSets::StaticClass());
77   Вызывает InSection.AddMenuEntry( "LevelVariantSetAssetActions_CreateActorText", LOCTEXT("CreateActorText", "Create LevelVariantSets actor"), LOCTEXT("CreateActorTooltip", "Creates a new ALevelVariantSetsActor AActor and add it to the scene"), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context)) { IVariantManagerContentEditorModule& ContentEditorModule = IVariantManagerContentEditorModule::Get(); for (ULevelVariantSets* LevelVariantSets : CBContext->LoadSelectedObjects<ULevelVariantSets>()) { ContentEditorModule.GetOrCreateLevelVariantSetsActor(LevelVariantSets, true); } } }))
```

<a id="sym-203267"></a>

## MenuExtension_LevelVariantSets::__anonb50a5af00102::__anonb50a5af00202::__anonb50a5af00302::__anonb50a5af00402

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.cpp, строка 83 · function

```
MenuExtension_LevelVariantSets::__anonb50a5af00102::__anonb50a5af00202::__anonb50a5af00302::__anonb50a5af00402(const FToolMenuContext& Context)
```

Лямбда AST · строки 83–92

```
82 Захват лямбды — []
84 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(Context))
86   Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = IVariantManagerContentEditorModule::Get();
87   Перебор — for (ULevelVariantSets* LevelVariantSets : CBContext->LoadSelectedObjects<ULevelVariantSets>())
89     Вызывает ContentEditorModule.GetOrCreateLevelVariantSetsActor(LevelVariantSets, true)
```

<a id="sym-203268"></a>

## UAssetDefinition_LevelVariantSets::GetAssetDisplayName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 19 · prototype

```
FText UAssetDefinition_LevelVariantSets::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203257)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-203269"></a>

## UAssetDefinition_LevelVariantSets::GetAssetColor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 20 · function

```
FLinearColor UAssetDefinition_LevelVariantSets::GetAssetColor() const
```

Возвращает результат FColor с аргументами 80, 80, 200. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FColor(80, 80, 200)
```

<a id="sym-203270"></a>

## UAssetDefinition_LevelVariantSets::GetAssetClass

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 21 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_LevelVariantSets::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-203271"></a>

## UAssetDefinition_LevelVariantSets::OpenAssets

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_LevelVariantSets::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203259)

<a id="sym-203272"></a>

## UAssetDefinition_LevelVariantSets::GetAssetCategories

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelVariantSets::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203260)

<a id="sym-203273"></a>

## UAssetDefinition_LevelVariantSets::CanImport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 24 · function

```
bool UAssetDefinition_LevelVariantSets::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-203274"></a>

## UAssetDefinition_LevelVariantSets::CanLocalize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 25 · prototype

```
FAssetSupportResponse UAssetDefinition_LevelVariantSets::CanLocalize(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203261)

<a id="sym-203275"></a>

## UAssetDefinition_LevelVariantSets::GetAssetOpenSupport

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 26 · prototype

```
FAssetOpenSupport UAssetDefinition_LevelVariantSets::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203262)

<a id="sym-203276"></a>

## UAssetDefinition_LevelVariantSets::GetThumbnailBrush

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/AssetDefinition_LevelVariantSets.h, строка 27 · prototype

```
const FSlateBrush * UAssetDefinition_LevelVariantSets::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203263)

<a id="sym-203277"></a>

## FLevelVariantSetsActorCustomization::FLevelVariantSetsActorCustomization

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.cpp, строка 20 · function

```
FLevelVariantSetsActorCustomization::FLevelVariantSetsActorCustomization()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-203278"></a>

## FLevelVariantSetsActorCustomization::MakeInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FLevelVariantSetsActorCustomization::MakeInstance()
```

AST · строки 24–27

```
26 Возвращает MakeShared<FLevelVariantSetsActorCustomization>()
```

<a id="sym-203279"></a>

## FLevelVariantSetsActorCustomization::CustomizeDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.cpp, строка 29 · function

```
void FLevelVariantSetsActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 29–73

```
32 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailLayoutBuilder.GetSelectedObjects();
33 Если (SelectedObjects.Num() != 1)
35   Завершает вызов без значения
38 Объявляет — TWeakObjectPtr<UObject> SelectedObject = SelectedObjects[0];
39 Если (!SelectedObject.IsValid())
41   Завершает вызов без значения
44 Объявляет — ALevelVariantSetsActor* Actor = Cast<ALevelVariantSetsActor>(SelectedObject.Get());
46 Объявляет — IDetailCategoryBuilder& ActionsCategory = DetailLayoutBuilder.EditCategory(TEXT("VariantManager"));
48 Операция — ActionsCategory.AddCustomRow(FText()) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("OpenVariantManager", "Open Variant Manager")) .OnClicked(this, &FLevelVariantSetsActorCustomization::OnOpenVariantManagerButtonClicked, Actor) ] ]
60 Операция — ActionsCategory.AddCustomRow(FText()) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("NewLevelVarSets", "Create new LevelVariantSets asset")) .OnClicked(this, &FLevelVariantSetsActorCustomization::OnCreateLevelVarSetsButtonClicked) ] ]
72 Вызывает ActionsCategory.AddProperty(DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ALevelVariantSetsActor, LevelVariantSets)))
```

<a id="sym-203280"></a>

## FLevelVariantSetsActorCustomization::OnOpenVariantManagerButtonClicked

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.cpp, строка 75 · function

```
FReply FLevelVariantSetsActorCustomization::OnOpenVariantManagerButtonClicked(ALevelVariantSetsActor * Actor)
```

AST · строки 75–91

```
77 Если (Actor == nullptr || !Actor->IsValidLowLevel())
79   Возвращает FReply::Unhandled()
82 Объявляет — ULevelVariantSets* LevelVarSets = Actor->GetLevelVariantSets(true);
83 Если (LevelVarSets == nullptr || !LevelVarSets->IsValidLowLevel())
85   Возвращает FReply::Unhandled()
88 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets({LevelVarSets})
90 Возвращает FReply::Handled()
```

<a id="sym-203281"></a>

## FLevelVariantSetsActorCustomization::OnCreateLevelVarSetsButtonClicked

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.cpp, строка 93 · function

```
FReply FLevelVariantSetsActorCustomization::OnCreateLevelVarSetsButtonClicked()
```

AST · строки 93–106

```
95 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
96 Объявляет — IVariantManagerContentEditorModule& ContentEditorModule = IVariantManagerContentEditorModule::Get();
98 Объявляет — UObject* NewAsset = ContentEditorModule.CreateLevelVariantSetsAssetWithDialog();
99 Если (!NewAsset)
101   Вызывает UE_LOGF(LogVariantManagerContentEditor, Error, "Did not find an asset factory for a ULevelVariantSets")
102   Возвращает FReply::Unhandled()
105 Возвращает FReply::Handled()
```

<a id="sym-203282"></a>

## FLevelVariantSetsActorCustomization::FLevelVariantSetsActorCustomization

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.h, строка 14 · prototype

```
FLevelVariantSetsActorCustomization::FLevelVariantSetsActorCustomization()
```

[Разбор связанной реализации](symbols-0204.md#sym-203277)

<a id="sym-203283"></a>

## FLevelVariantSetsActorCustomization::MakeInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FLevelVariantSetsActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0204.md#sym-203278)

<a id="sym-203284"></a>

## FLevelVariantSetsActorCustomization::CustomizeDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.h, строка 18 · prototype

```
void FLevelVariantSetsActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0204.md#sym-203279)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-203285"></a>

## FLevelVariantSetsActorCustomization::OnOpenVariantManagerButtonClicked

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.h, строка 22 · prototype

```
FReply FLevelVariantSetsActorCustomization::OnOpenVariantManagerButtonClicked(ALevelVariantSetsActor * Actor)
```

[Разбор связанной реализации](symbols-0204.md#sym-203280)

<a id="sym-203286"></a>

## FLevelVariantSetsActorCustomization::OnCreateLevelVarSetsButtonClicked

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorCustomization.h, строка 23 · prototype

```
FReply FLevelVariantSetsActorCustomization::OnCreateLevelVarSetsButtonClicked()
```

[Разбор связанной реализации](symbols-0204.md#sym-203281)

<a id="sym-203287"></a>

## ULevelVariantSetsActorFactory::ULevelVariantSetsActorFactory

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorFactory.cpp, строка 14 · function

```
ULevelVariantSetsActorFactory::ULevelVariantSetsActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в DisplayName значение LOCTEXT("ALevelVariantSetsActorDisplayName", "LevelVariantSetsActor")
18 Записывает в NewActorClass значение ALevelVariantSetsActor::StaticClass()
```

<a id="sym-203288"></a>

## ULevelVariantSetsActorFactory::CanCreateActorFrom

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorFactory.cpp, строка 21 · function

```
bool ULevelVariantSetsActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 21–35

```
23 Если ( UActorFactory::CanCreateActorFrom( AssetData, OutErrorMsg ) )
25   Возвращает true
28 Если ( AssetData.IsValid() && !AssetData.IsInstanceOf( ULevelVariantSets::StaticClass() ) )
30   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoLevelVariantSetsAsset", "A valid variant sets asset must be specified.")
31   Возвращает false
34 Возвращает true
```

<a id="sym-203289"></a>

## ULevelVariantSetsActorFactory::SpawnActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorFactory.cpp, строка 37 · function

```
AActor * ULevelVariantSetsActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 37–50

```
39 Объявляет — ALevelVariantSetsActor* NewActor = Cast<ALevelVariantSetsActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams));
41 Если (NewActor)
43   Если (ULevelVariantSets* LevelVariantSets = Cast<ULevelVariantSets>(InAsset))
45     Вызывает NewActor->SetLevelVariantSets(LevelVariantSets)
49 Возвращает NewActor
```

<a id="sym-203290"></a>

## ULevelVariantSetsActorFactory::GetAssetFromActorInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/LevelVariantSetsActorFactory.cpp, строка 52 · function

```
UObject * ULevelVariantSetsActorFactory::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 52–60

```
54 Если (ALevelVariantSetsActor* LevelVariantSetsActor = Cast<ALevelVariantSetsActor>(Instance))
56   Возвращает LevelVariantSetsActor->LevelVariantSets.TryLoad()
59 Возвращает nullptr
```

<a id="sym-203291"></a>

## FSwitchActorCustomization::FSwitchActorCustomization

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 15 · function

```
FSwitchActorCustomization::FSwitchActorCustomization()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-203292"></a>

## FSwitchActorCustomization::MakeInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FSwitchActorCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FSwitchActorCustomization>()
```

<a id="sym-203293"></a>

## FSwitchActorCustomization::CustomizeDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 24 · function

```
void FSwitchActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 24–84

```
27 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailLayoutBuilder.GetSelectedObjects();
28 Если (SelectedObjects.Num() != 1)
30   Завершает вызов без значения
33 Объявляет — TWeakObjectPtr<UObject> SelectedObject = SelectedObjects[0];
34 Если (!SelectedObject.IsValid())
36   Завершает вызов без значения
39 Записывает в CurrentActor значение Cast<ASwitchActor>(SelectedObject.Get())
40 Вызывает CurrentActor->GetOnSwitchDelegate().AddSP(this, &FSwitchActorCustomization::ForceRefreshDetails)
42 Объявляет — TArray<AActor*> ActorOptions = CurrentActor->GetOptions();
44 Вызывает Options.Reset()
45 Вызывает Algo::Transform(ActorOptions, Options, [](const AActor* Actor) { return MakeShared<FString>(Actor->GetActorLabel()); })
50 Объявляет — TSharedPtr<FString>* InitiallySelected = nullptr;
51 Объявляет — int32 SelectedIndex = CurrentActor->GetSelectedOption();
52 Если (Options.IsValidIndex(SelectedIndex))
54   Записывает в InitiallySelected значение &Options[SelectedIndex]
57 Объявляет — IDetailCategoryBuilder& ActionsCategory = DetailLayoutBuilder.EditCategory(TEXT("SwitchActor"));
58 Объявляет — const FText FilterStr = FText::FromString( SWITCH_ACTOR_SELECTED_OPTION_NAME );
59 Операция — ActionsCategory.AddCustomRow(FilterStr) .NameContent() [ SNew(STextBlock) .Text(FilterStr) .ToolTipText(LOCTEXT("SelectedOptionTooltip", "Which child actor is visible")) ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SAssignNew(ComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&Options) .InitiallySelectedItem(InitiallySelected? *InitiallySelected : nullptr) .OnComboBoxOpening(this, &FSwitchActorCustomization::OnComboBoxOpening) .OnSelectionChanged(this, &FSwitchActorCustomization::OnComboBoxOptionChanged) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty()); }) .Content() [ SNew(STextBlock).Text(this, &FSwitchActorCustomization::GetComboBoxSelectedOptionText) ] ]
```

<a id="sym-203294"></a>

## FSwitchActorCustomization::CustomizeDetails::__anon296387800102

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 46 · function

```
FSwitchActorCustomization::CustomizeDetails::__anon296387800102(const AActor* Actor)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает MakeShared<FString>(Actor->GetActorLabel())
```

<a id="sym-203295"></a>

## FSwitchActorCustomization::CustomizeDetails::__anon296387800202

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 76 · function

```
FSwitchActorCustomization::CustomizeDetails::__anon296387800202(TSharedPtr<FString> Item)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает SNew(STextBlock).Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty())
```

<a id="sym-203296"></a>

## FSwitchActorCustomization::CustomizeDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 86 · function

```
void FSwitchActorCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 86–90

```
88 Записывает в DetailBuilderWeakPtr значение DetailBuilder
89 Вызывает CustomizeDetails( *DetailBuilder )
```

<a id="sym-203297"></a>

## FSwitchActorCustomization::OnComboBoxOpening

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 92 · function

```
void FSwitchActorCustomization::OnComboBoxOpening()
```

AST · строки 92–118

```
94 Если (CurrentActor == nullptr)
96   Завершает вызов без значения
99 Объявляет — TArray<AActor*> Actors = CurrentActor->GetOptions();
101 Вызывает Options.Reset()
102 Вызывает Algo::Transform(Actors, Options, [](const AActor* Actor) { return MakeShared<FString>(Actor->GetActorLabel()); })
107 Вызывает ComboBox->ClearSelection()
108 Вызывает ComboBox->RefreshOptions()
113 Объявляет — int32 SelectedOption = CurrentActor->GetSelectedOption();
114 Если (Options.IsValidIndex(SelectedOption))
116   Вызывает ComboBox->SetSelectedItem(Options[SelectedOption])
```

<a id="sym-203298"></a>

## FSwitchActorCustomization::OnComboBoxOpening::__anon296387800302

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 103 · function

```
FSwitchActorCustomization::OnComboBoxOpening::__anon296387800302(const AActor* Actor)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает MakeShared<FString>(Actor->GetActorLabel())
```

<a id="sym-203299"></a>

## FSwitchActorCustomization::OnComboBoxOptionChanged

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 120 · function

```
void FSwitchActorCustomization::OnComboBoxOptionChanged(TSharedPtr<FString> NewOption,ESelectInfo::Type SelectType)
```

AST · строки 120–151

```
123 Если (CurrentActor == nullptr || !NewOption.IsValid() || SelectType == ESelectInfo::Direct)
125   Завершает вызов без значения
128 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("OptionChangedTransaction", "Switched '{0}' to option '{1}'"), FText::FromString(CurrentActor->GetActorLabel()), FText::FromString(NewOption.IsValid()? *NewOption : TEXT("None"))) );
135 Объявляет — int32 SelectedIndex = INDEX_NONE;
136 Цикл — for (int32 Index = 0; Index < Options.Num(); ++Index)
138   Объявляет — const TSharedPtr<FString>& Option = Options[Index];
139   Если (Option.IsValid() && *Option == *NewOption)
141     Записывает в SelectedIndex значение Index
142     Выходит из ближайшего цикла или switch — break;
146 Вызывает CurrentActor->SelectOption(SelectedIndex)
150 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-203300"></a>

## FSwitchActorCustomization::GetComboBoxSelectedOptionText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 153 · function

```
FText FSwitchActorCustomization::GetComboBoxSelectedOptionText() const
```

AST · строки 153–162

```
155 Объявляет — TSharedPtr<FString> SelectedItem = ComboBox->GetSelectedItem();
156 Если (SelectedItem.IsValid())
158   Возвращает FText::FromString(*SelectedItem)
161 Возвращает FText::GetEmpty()
```

<a id="sym-203301"></a>

## FSwitchActorCustomization::ForceRefreshDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.cpp, строка 164 · function

```
void FSwitchActorCustomization::ForceRefreshDetails(int32 NewOption)
```

AST · строки 164–172

```
167 Объявляет — IDetailLayoutBuilder* DetailLayoutBuilder = DetailBuilderWeakPtr.Pin().Get();
168 Если ( DetailLayoutBuilder )
170   Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-203302"></a>

## FSwitchActorCustomization::FSwitchActorCustomization

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 14 · prototype

```
FSwitchActorCustomization::FSwitchActorCustomization()
```

[Разбор связанной реализации](symbols-0204.md#sym-203291)

<a id="sym-203303"></a>

## FSwitchActorCustomization::MakeInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FSwitchActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0204.md#sym-203292)

<a id="sym-203304"></a>

## FSwitchActorCustomization::CustomizeDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 18 · prototype

```
void FSwitchActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0204.md#sym-203293)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-203305"></a>

## FSwitchActorCustomization::CustomizeDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 19 · prototype

```
void FSwitchActorCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0204.md#sym-203296)

<a id="sym-203306"></a>

## FSwitchActorCustomization::OnComboBoxOpening

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 23 · prototype

```
void FSwitchActorCustomization::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0204.md#sym-203297)

<a id="sym-203307"></a>

## FSwitchActorCustomization::OnComboBoxOptionChanged

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 24 · prototype

```
void FSwitchActorCustomization::OnComboBoxOptionChanged(TSharedPtr<FString> NewOption,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0204.md#sym-203299)

<a id="sym-203308"></a>

## FSwitchActorCustomization::GetComboBoxSelectedOptionText

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 25 · prototype

```
FText FSwitchActorCustomization::GetComboBoxSelectedOptionText() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203300)

<a id="sym-203309"></a>

## FSwitchActorCustomization::ForceRefreshDetails

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorCustomization.h, строка 26 · prototype

```
void FSwitchActorCustomization::ForceRefreshDetails(int32 NewOption)
```

[Разбор связанной реализации](symbols-0204.md#sym-203301)

<a id="sym-203310"></a>

## USwitchActorFactory::USwitchActorFactory

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/SwitchActorFactory.cpp, строка 8 · function

```
USwitchActorFactory::USwitchActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в DisplayName значение NSLOCTEXT("SwitchActorFactory", "SwitchActorDisplayName", "Switch Actor")
12 Записывает в NewActorClass значение ASwitchActor::StaticClass()
```

<a id="sym-203311"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVariantManagerContentEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-203312"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogVariantManagerContentEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-203313"></a>

## FVariantManagerContentEditorModule::StartupModule

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 27 · function

```
void FVariantManagerContentEditorModule::StartupModule()
```

AST · строки 27–34

```
29 Вызывает FVariantManagerContentStyle::Initialize()
31 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
32 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("LevelVariantSetsActor"), FOnGetDetailCustomizationInstance::CreateStatic(&FLevelVariantSetsActorCustomization::MakeInstance))
33 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("SwitchActor"), FOnGetDetailCustomizationInstance::CreateStatic(&FSwitchActorCustomization::MakeInstance))
```

<a id="sym-203314"></a>

## FVariantManagerContentEditorModule::ShutdownModule

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 36 · function

```
void FVariantManagerContentEditorModule::ShutdownModule()
```

AST · строки 36–45

```
38 Если (FPropertyEditorModule* PropertyModule = FModuleManager::LoadModulePtr< FPropertyEditorModule >(TEXT("PropertyEditor")))
40   Вызывает PropertyModule->UnregisterCustomClassLayout(TEXT("LevelVariantSetsActor"))
41   Вызывает PropertyModule->UnregisterCustomClassLayout(TEXT("SwitchActor"))
44 Вызывает FVariantManagerContentStyle::Shutdown()
```

<a id="sym-203315"></a>

## FVariantManagerContentEditorModule::RegisterOnLevelVariantSetsDelegate

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 47 · function

```
void FVariantManagerContentEditorModule::RegisterOnLevelVariantSetsDelegate(FOnLevelVariantSetsEditor Delegate)
```

Выполняет присваивание OnLevelVariantSetsEditor из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в OnLevelVariantSetsEditor значение Delegate
```

<a id="sym-203316"></a>

## FVariantManagerContentEditorModule::UnregisterOnLevelVariantSetsDelegate

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 52 · function

```
void FVariantManagerContentEditorModule::UnregisterOnLevelVariantSetsDelegate()
```

Передаёт управление OnLevelVariantSetsEditor.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает OnLevelVariantSetsEditor.Unbind()
```

<a id="sym-203317"></a>

## FVariantManagerContentEditorModule::GetOnLevelVariantSetsEditorOpened

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 57 · function

```
FOnLevelVariantSetsEditor FVariantManagerContentEditorModule::GetOnLevelVariantSetsEditorOpened() const
```

AST · строки 57–60

```
59 Возвращает OnLevelVariantSetsEditor
```

<a id="sym-203318"></a>

## FVariantManagerContentEditorModule::CreateLevelVariantSetsAsset

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 62 · function

```
UObject * FVariantManagerContentEditorModule::CreateLevelVariantSetsAsset(const FString & AssetName,const FString & PackagePath,bool bForceOverwrite)
```

AST · строки 62–132

```
64 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
65 Объявляет — UObject* NewAsset = nullptr;
67 Объявляет — FString SafePackagePath = UPackageTools::SanitizePackageName(PackagePath);
68 Объявляет — FString SafeAssetName = ObjectTools::SanitizeObjectName(AssetName);
70 Если (SafePackagePath.IsEmpty() || SafeAssetName.IsEmpty())
72   Вызывает UE_LOGF(LogVariantManagerContentEditor, Error, "Invalid ULevelVariantSets asset name or package path!")
73   Возвращает nullptr
77 Цикл — for (TObjectIterator<UClass> It ; It ; ++It)
79   Объявляет — UClass* CurrentClass = *It;
80   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
82     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
83     Если (Factory->CanCreateNew() && Factory->ImportPriority >= 0 && Factory->SupportedClass == ULevelVariantSets::StaticClass())
90       Если (bForceOverwrite)
92         Объявляет — const FString PackageName = SafePackagePath + TEXT("/") + SafeAssetName;
93         Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
96         Объявляет — UObject* ExistingObject = StaticFindObject( UObject::StaticClass(), Pkg, *SafeAssetName );
98         Если (ExistingObject != nullptr)
101           Если (ExistingObject->GetClass()->IsChildOf(UObjectRedirector::StaticClass()))
103             Вызывает AssetTools.FixupReferencers({Cast<UObjectRedirector>(ExistingObject)})
106           Объявляет — bool bDeleteSucceeded = ObjectTools::DeleteSingleObject( ExistingObject );
107           Если (bDeleteSucceeded)
110             Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
113             Записывает в Pkg значение CreatePackage(*PackageName)
114             Вызывает Pkg->MarkAsFullyLoaded()
117           Если (!bDeleteSucceeded || !IsUniqueObjectName(*AssetName, Pkg))
119             Вызывает UE_LOGF(LogVariantManagerContentEditor, Error, "Failed to delete old ULevelVariantSets asset at '%ls'. New asset can't be created.", *PackageName)
120             Возвращает nullptr
125       Записывает в NewAsset значение AssetTools.CreateAsset(SafeAssetName, SafePackagePath, ULevelVariantSets::StaticClass(), Factory)
126       Выходит из ближайшего цикла или switch — break;
131 Возвращает NewAsset
```

<a id="sym-203319"></a>

## FVariantManagerContentEditorModule::CreateLevelVariantSetsAssetWithDialog

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 134 · function

```
UObject * FVariantManagerContentEditorModule::CreateLevelVariantSetsAssetWithDialog()
```

AST · строки 134–155

```
136 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
137 Объявляет — UObject* NewAsset = nullptr;
140 Цикл — for (TObjectIterator<UClass> It ; It ; ++It)
142   Объявляет — UClass* CurrentClass = *It;
143   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
145     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
146     Если (Factory->CanCreateNew() && Factory->ImportPriority >= 0 && Factory->SupportedClass == ULevelVariantSets::StaticClass())
148       Записывает в NewAsset значение AssetTools.CreateAssetWithDialog(ULevelVariantSets::StaticClass(), Factory)
149       Выходит из ближайшего цикла или switch — break;
154 Возвращает NewAsset
```

<a id="sym-203320"></a>

## FVariantManagerContentEditorModule::GetOrCreateLevelVariantSetsActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 157 · function

```
AActor * FVariantManagerContentEditorModule::GetOrCreateLevelVariantSetsActor(UObject * LevelVariantSetsAsset,bool bForceCreate)
```

AST · строки 157–185

```
159 Если (!bForceCreate)
162   Объявляет — TArray< UObject* > WorldObjects;
163   Вызывает GetObjectsWithOuter( GWorld, WorldObjects )
165   Перебор — for( UObject* Object : WorldObjects )
167     Если ( ALevelVariantSetsActor* Actor = Cast< ALevelVariantSetsActor >( Object ) )
169       Если ( Actor->GetLevelVariantSets(true) == LevelVariantSetsAsset && !Actor->IsActorBeingDestroyed() )
171         Возвращает Actor
177 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ALevelVariantSetsActor::StaticClass());
178 Если (ActorFactory == nullptr)
180   Вызывает UE_LOGF(LogVariantManagerContentEditor, Error, "Failed to create LevelVariantSetsActor!")
181   Возвращает nullptr
184 Возвращает GEditor->UseActorFactory(ActorFactory, FAssetData(LevelVariantSetsAsset), &FTransform::Identity)
```

<a id="sym-203321"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentEditorModule.cpp, строка 191 · prototype

```
IMPLEMENT_MODULE(FVariantManagerContentEditorModule,VariantManagerContentEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-203322"></a>

## FVariantManagerContentStyle::FVariantManagerContentStyle

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.cpp, строка 10 · function

```
FVariantManagerContentStyle::FVariantManagerContentStyle()
```

AST · строки 10–27

```
10 Инициализирует — : FSlateStyleSet("VariantManagerContentStyle")
12 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("VariantManagerContent")))
14   Вызывает SetContentRoot(Plugin->GetContentDir())
18 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
19 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
20 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
21 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
23 Вызывает Set( "VariantManager.Icon", new IMAGE_BRUSH_SVG("VariantManager_64", Icon64x64) )
25 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-203323"></a>

## FVariantManagerContentStyle::Initialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.cpp, строка 29 · function

```
void FVariantManagerContentStyle::Initialize()
```

AST · строки 29–34

```
31 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-203324"></a>

## FVariantManagerContentStyle::Shutdown

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.cpp, строка 36 · function

```
void FVariantManagerContentStyle::Shutdown()
```

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-203325"></a>

## FVariantManagerContentStyle::GetAppStyleSetName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.cpp, строка 41 · function

```
const FName FVariantManagerContentStyle::GetAppStyleSetName()
```

Возвращает результат FName с аргументами "VariantManagerContentStyle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FName("VariantManagerContentStyle")
```

<a id="sym-203326"></a>

## FVariantManagerContentStyle::FVariantManagerContentStyle

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.h, строка 11 · prototype

```
FVariantManagerContentStyle::FVariantManagerContentStyle()
```

[Разбор связанной реализации](symbols-0204.md#sym-203322)

<a id="sym-203327"></a>

## FVariantManagerContentStyle::Initialize

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.h, строка 13 · prototype

```
void FVariantManagerContentStyle::Initialize()
```

[Разбор связанной реализации](symbols-0204.md#sym-203323)

<a id="sym-203328"></a>

## FVariantManagerContentStyle::Shutdown

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.h, строка 15 · prototype

```
void FVariantManagerContentStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0204.md#sym-203324)

<a id="sym-203329"></a>

## FVariantManagerContentStyle::GetAppStyleSetName

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.h, строка 17 · prototype

```
const FName FVariantManagerContentStyle::GetAppStyleSetName()
```

[Разбор связанной реализации](symbols-0204.md#sym-203325)

<a id="sym-203330"></a>

## FVariantManagerContentStyle::Get

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerContentStyle.h, строка 19 · function

```
FVariantManagerContentStyle & FVariantManagerContentStyle::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FVariantManagerContentStyle Inst;
22 Возвращает Inst
```

<a id="sym-203331"></a>

## UVariantManagerFactoryNew::UVariantManagerFactoryNew

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerFactoryNew.cpp, строка 9 · function

```
UVariantManagerFactoryNew::UVariantManagerFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение ULevelVariantSets::StaticClass()
```

<a id="sym-203332"></a>

## UVariantManagerFactoryNew::FactoryCreateNew

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerFactoryNew.cpp, строка 17 · function

```
UObject * UVariantManagerFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–22

```
19 Объявляет — ULevelVariantSets* VariantSets = NewObject<ULevelVariantSets>(InParent, Name, Flags|RF_Transactional);
21 Возвращает VariantSets
```

<a id="sym-203333"></a>

## UVariantManagerFactoryNew::ShouldShowInNewMenu

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerFactoryNew.cpp, строка 24 · function

```
bool UVariantManagerFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-203334"></a>

## AVariantManagerTestActor::AVariantManagerTestActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Private/VariantManagerTestActor.cpp, строка 9 · function

```
AVariantManagerTestActor::AVariantManagerTestActor(const FObjectInitializer & Init)
```

AST · строки 9–12

```
10 Инициализирует — : Super(Init)
11 Пустое тело функции.
```

<a id="sym-203335"></a>

## ULevelVariantSetsActorFactory::SpawnActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/LevelVariantSetsActorFactory.h, строка 20 · prototype

```
AActor * ULevelVariantSetsActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0204.md#sym-203289)

Комментарий исходника

```
Begin UActorFactory Interface
```

<a id="sym-203336"></a>

## ULevelVariantSetsActorFactory::CanCreateActorFrom

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/LevelVariantSetsActorFactory.h, строка 21 · prototype

```
bool ULevelVariantSetsActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0204.md#sym-203288)

<a id="sym-203337"></a>

## ULevelVariantSetsActorFactory::GetAssetFromActorInstance

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/LevelVariantSetsActorFactory.h, строка 22 · prototype

```
UObject * ULevelVariantSetsActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0204.md#sym-203290)

<a id="sym-203338"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 13 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLevelVariantSetsEditor,const EToolkitMode::Type,const TSharedPtr<class IToolkitHost> &,class ULevelVariantSets *)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLevelVariantSetsEditor,const EToolkitMode::Type,const TSharedPtr<class IToolkitHost> &,class ULevelVariantSets *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-203339"></a>

## IVariantManagerContentEditorModule::Get

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 18 · function

```
IVariantManagerContentEditorModule & IVariantManagerContentEditorModule::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::LoadModuleChecked<IVariantManagerContentEditorModule>(VARIANTMANAGERCONTENTEDITORMODULE_MODULE_NAME)
```

<a id="sym-203340"></a>

## IVariantManagerContentEditorModule::IsAvailable

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 23 · function

```
bool IVariantManagerContentEditorModule::IsAvailable()
```

AST · строки 23–26

```
25 Возвращает FModuleManager::Get().IsModuleLoaded(VARIANTMANAGERCONTENTEDITORMODULE_MODULE_NAME)
```

<a id="sym-203341"></a>

## IVariantManagerContentEditorModule::RegisterOnLevelVariantSetsDelegate

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 30 · prototype

```
void IVariantManagerContentEditorModule::RegisterOnLevelVariantSetsDelegate(FOnLevelVariantSetsEditor Delegate)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203342"></a>

## IVariantManagerContentEditorModule::UnregisterOnLevelVariantSetsDelegate

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 31 · prototype

```
void IVariantManagerContentEditorModule::UnregisterOnLevelVariantSetsDelegate()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203343"></a>

## IVariantManagerContentEditorModule::GetOnLevelVariantSetsEditorOpened

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 32 · prototype

```
FOnLevelVariantSetsEditor IVariantManagerContentEditorModule::GetOnLevelVariantSetsEditorOpened() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203344"></a>

## IVariantManagerContentEditorModule::CreateLevelVariantSetsAssetWithDialog

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 34 · prototype

```
UObject * IVariantManagerContentEditorModule::CreateLevelVariantSetsAssetWithDialog()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203345"></a>

## IVariantManagerContentEditorModule::CreateLevelVariantSetsAsset

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 35 · prototype

```
UObject * IVariantManagerContentEditorModule::CreateLevelVariantSetsAsset(const FString & AssetName,const FString & PackagePath,bool bForceOverwrite=false)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203346"></a>

## IVariantManagerContentEditorModule::GetOrCreateLevelVariantSetsActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerContentEditorModule.h, строка 36 · prototype

```
AActor * IVariantManagerContentEditorModule::GetOrCreateLevelVariantSetsActor(UObject * LevelVariantSetsAsset,bool bForceCreate=false)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203347"></a>

## UVariantManagerFactoryNew::FactoryCreateNew

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerFactoryNew.h, строка 16 · prototype

```
UObject * UVariantManagerFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0204.md#sym-203332)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-203348"></a>

## UVariantManagerFactoryNew::ShouldShowInNewMenu

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerFactoryNew.h, строка 17 · prototype

```
bool UVariantManagerFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203333)

<a id="sym-203349"></a>

## AVariantManagerTestActor::AVariantManagerTestActor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/Public/VariantManagerTestActor.h, строка 27 · prototype

```
UE_API AVariantManagerTestActor::AVariantManagerTestActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0204.md#sym-203334)

<a id="sym-203350"></a>

## FAIAssistantModule::StartupModule

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 40 · function

```
void FAIAssistantModule::StartupModule()
```

AST · строки 40–102

```
42 Записывает в CurrentConfig значение MakeShared<UE::AIAssistant::FCurrentConfig>()
43 Если (!CurrentConfig->IsEnabled())
43   Завершает вызов без значения
45 Вызывает FAIAssistantStyle::Initialize()
46 Вызывает FAIAssistantStyle::ReloadTextures()
48 Вызывает FAIAssistantCommands::Register()
50 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
52 Вызывает PluginCommands->MapAction( FAIAssistantCommands::Get().OpenAIAssistantTab, FExecuteAction::CreateRaw(this, &FAIAssistantModule::OnOpenPluginTab), FCanExecuteAction())
57 Вызывает PluginCommands->MapAction( FAIAssistantCommands::Get().SummonAIAssistantTab, FExecuteAction::CreateRaw(this, &FAIAssistantModule::OnTogglePluginTabBasedOnCursorLocation), FCanExecuteAction())
62 Вызывает PluginCommands->MapAction( FAIAssistantCommands::Get().AISlateQueryCommand, FExecuteAction::CreateRaw(this, &FAIAssistantModule::OnSlateQuery), FCanExecuteAction())
68 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FAIAssistantModule::RegisterMenus))
71 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(AIAssistantTabName, FOnSpawnTab::CreateRaw(this, &FAIAssistantModule::OnSpawnPluginTab)) .SetDisplayName(LOCTEXT("FAIAssistantTabTitle", "AI Assistant")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon("AIAssistantStyle","AIAssistant.OpenPluginWindow")) // Sidebar tabs stil cause some issue with the panel drawer .SetCanSidebarTab(false)
79 Записывает в InputProcessor значение MakeShared<FAIAssistantInputProcessor>(PluginCommands)
81 Объявляет — auto SetupWhenEditorIsReady = [this]() { RegisterStatusBarPanelDrawerSummon(); UE::AIAssistant::FFileLockManager::RegisterWithEditor(); };
86 Если (GEditor)
88   Вызывает SetupWhenEditorIsReady()
90 Иначе
92   Объявляет — FSimpleMulticastDelegate& OnPostEngineInit = FOnPostEngineInit<FCoreDelegates>::Get();
93   Записывает в OnPostEngineInitHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( OnPostEngineInit, OnPostEngineInit.AddLambda(MoveTemp(SetupWhenEditorIsReady)))
98 Если (FSlateApplication::IsInitialized())
100   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor)
```

<a id="sym-203351"></a>

## FAIAssistantModule::StartupModule::__anon286020980102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 82 · function

```
FAIAssistantModule::StartupModule::__anon286020980102()
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [this]
83 Вызывает RegisterStatusBarPanelDrawerSummon()
84 Вызывает UE::AIAssistant::FFileLockManager::RegisterWithEditor()
```

<a id="sym-203352"></a>

## FAIAssistantModule::ShutdownModule

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 105 · function

```
void FAIAssistantModule::ShutdownModule()
```

AST · строки 105–129

```
107 Если (!CurrentConfig->IsEnabled())
107   Завершает вызов без значения
109 Если (FSlateApplication::IsInitialized())
111   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
114 Вызывает UnregisterStatusBarPanelDrawerSummon()
115 Вызывает InputProcessor.Reset()
118 Вызывает UToolMenus::UnRegisterStartupCallback(this)
120 Вызывает UToolMenus::UnregisterOwner(this)
122 Вызывает FAIAssistantStyle::Shutdown()
124 Вызывает FAIAssistantCommands::Unregister()
126 Вызывает UE::AIAssistant::FFileLockManager::UnregisterFromEditor()
128 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(AIAssistantTabName)
```

<a id="sym-203353"></a>

## FAIAssistantModule::OnOpenPluginTab

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 131 · function

```
void FAIAssistantModule::OnOpenPluginTab()
```

AST · строки 131–134

```
133 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(AIAssistantTabName)
```

<a id="sym-203354"></a>

## FAIAssistantModule::OnTogglePluginTabBasedOnCursorLocation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 136 · function

```
void FAIAssistantModule::OnTogglePluginTabBasedOnCursorLocation()
```

AST · строки 136–156

```
138 Объявляет — FWidgetPath WidgetPath = UE::AIAssistant::SlateQuerier::GetWidgetPathUnderCursor();
140 Объявляет — TSharedPtr<FTabManager> TabManager;
141 Если (WidgetPath.IsValid())
143   Записывает в TabManager значение FGlobalTabmanager::Get()->GetSubTabManagerForWindow(WidgetPath.GetWindow())
147 Если (TabManager)
150   Вызывает TabManager->TryToggleTabInPanelDrawer(AIAssistantTabName, {})
152 Иначе
154   Вызывает OnOpenPluginTab()
```

<a id="sym-203355"></a>

## FAIAssistantModule::OnOpenPluginTab

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 158 · function

```
void FAIAssistantModule::OnOpenPluginTab(const FWidgetPath & InWidgetPath)
```

AST · строки 158–176

```
160 Объявляет — TSharedPtr<FTabManager> TabManager;
161 Если (InWidgetPath.IsValid())
163   Записывает в TabManager значение FGlobalTabmanager::Get()->GetSubTabManagerForWindow(InWidgetPath.GetWindow())
167 Если (TabManager)
170   Вызывает TabManager->TryOpenTabInPanelDrawer(AIAssistantTabName, {})
172 Иначе
174   Вызывает OnOpenPluginTab()
```

<a id="sym-203356"></a>

## FAIAssistantModule::OnSlateQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 178 · function

```
void FAIAssistantModule::OnSlateQuery()
```

AST · строки 178–212

```
180 Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
181 Если (EditorEngine && EditorEngine->IsPlayingSessionInEditor())
184   Если (GEngine->GameViewport)
186     Объявляет — FSceneViewport* SceneViewport = GEngine->GameViewport->GetGameViewport();
187     Если (SceneViewport)
189       Если (SceneViewport->HasMouseCapture())
192         Завершает вызов без значения
198 Объявляет — FWidgetPath WidgetPath = UE::AIAssistant::SlateQuerier::GetWidgetPathUnderCursor();
199 Если (WidgetPath.IsValid())
201   Вызывает OnOpenPluginTab(WidgetPath)
204   Если (!GetAIAssistantWebBrowserWidget().IsValid())
206     Вызывает UE_LOGF( LogAIAssistant, Warning, "Cannot query UI: AI Assistant tab failed to open.")
208     Завершает вызов без значения
210   Вызывает UE::AIAssistant::SlateQuerier::QueryAIAssistantAboutSlateWidget(WidgetPath)
```

<a id="sym-203357"></a>

## FAIAssistantModule::GetAIAssistantWebBrowserWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 215 · function

```
TSharedPtr<SAIAssistantWebBrowser> FAIAssistantModule::GetAIAssistantWebBrowserWidget()
```

AST · строки 215–218

```
217 Возвращает AIAssistantWebBrowserWidget
```

<a id="sym-203358"></a>

## FAIAssistantModule::ShowContextMenu

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 221 · function

```
void FAIAssistantModule::ShowContextMenu(const FString & SelectedString,const FVector2f & ClientLocation) const
```

AST · строки 221–264

```
223 Если (!AIAssistantWebBrowserWidget.IsValid())
225   Завершает вызов без значения
228 Объявляет — const bool bIsSelectedTextValid = (!SelectedString.IsEmpty());
231 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
233 Вызывает MenuBuilder.AddMenuEntry( FText::FromString("Copy"), FText::FromString("Copy selected text to the clipboard."), FSlateIcon("AIAssistantStyle", "AIAssistant.Copy"), FUIAction( FExecuteAction::CreateLambda([SelectedString]() -> void { // When chosen. FPlatformApplicationMisc::ClipboardCopy(*SelectedString); }), FCanExecuteAction::CreateLambda([bIsSelectedTextValid]() -> bool { // Whether is enabled. return bIsSelectedTextValid; }) ) )
254 Объявляет — const FGeometry Geometry = AIAssistantWebBrowserWidget->GetCachedGeometry();
255 Объявляет — const FVector2f ScreenLocation = Geometry.LocalToAbsolute(ClientLocation);
257 Вызывает FSlateApplication::Get().PushMenu( AIAssistantWebBrowserWidget.ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), ScreenLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-203359"></a>

## FAIAssistantModule::ShowContextMenu::__anon286020980202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 239 · function

```
void FAIAssistantModule::ShowContextMenu::__anon286020980202()
```

Лямбда AST · строки 239–243

```
238 Захват лямбды — [SelectedString]
242 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedString)
```

<a id="sym-203360"></a>

## FAIAssistantModule::ShowContextMenu::__anon286020980302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 245 · function

```
bool FAIAssistantModule::ShowContextMenu::__anon286020980302()
```

Лямбда AST · строки 245–249

```
244 Захват лямбды — [bIsSelectedTextValid]
248 Возвращает bIsSelectedTextValid
```

<a id="sym-203361"></a>

## FAIAssistantModule::RegisterMenus

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 267 · function

```
void FAIAssistantModule::RegisterMenus()
```

AST · строки 267–280

```
270 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
273 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Window");
275 Объявляет — FToolMenuSection& Section = Menu->AddSection("Assistance", LOCTEXT("AIAssistantMenuSection_Label", "Assistance"), FToolMenuInsert("GetContent", EToolMenuInsertType::Before));
277 Вызывает Section.AddMenuEntryWithCommandList(FAIAssistantCommands::Get().OpenAIAssistantTab, PluginCommands, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon("AIAssistantStyle", "AIAssistant.OpenPluginWindow"))
```

<a id="sym-203362"></a>

## FAIAssistantModule::RegisterStatusBarPanelDrawerSummon

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 282 · function

```
void FAIAssistantModule::RegisterStatusBarPanelDrawerSummon()
```

AST · строки 282–295

```
284 Если (GEditor)
287   Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("StatusBar"))
288   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
290     Записывает в StatusBarPanelDrawerSummonHandle значение StatusBarSubsystem->RegisterPanelDrawerSummon( UStatusBarSubsystem::FRegisterPanelDrawerSummonDelegate::FDelegate::CreateRaw(this, &FAIAssistantModule::GenerateStatusBarPanelDrawerSummon) )
```

<a id="sym-203363"></a>

## FAIAssistantModule::UnregisterStatusBarPanelDrawerSummon

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 297 · function

```
void FAIAssistantModule::UnregisterStatusBarPanelDrawerSummon()
```

AST · строки 297–306

```
299 Если (GEditor)
301   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
303     Вызывает StatusBarSubsystem->UnregisterPanelDrawerSummon(StatusBarPanelDrawerSummonHandle)
```

<a id="sym-203364"></a>

## FAIAssistantModule::GenerateStatusBarPanelDrawerSummon

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 308 · function

```
void FAIAssistantModule::GenerateStatusBarPanelDrawerSummon(TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> & OutTabIdsAndLabels,const TSharedRef<SDockTab> & InParentTab) const
```

AST · строки 308–311

```
310 Вызывает OutTabIdsAndLabels.Emplace(AIAssistantTabName, LOCTEXT("StatusBarSummonAI", "Ask AI"))
```

<a id="sym-203365"></a>

## FAIAssistantModule::OnSpawnPluginTab

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 313 · function

```
TSharedRef<SDockTab> FAIAssistantModule::OnSpawnPluginTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 313–331

```
315 Объявляет — TSharedRef<SDockTab> DockTabWidget = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .OnTabClosed_Lambda( [this](TSharedRef<SDockTab>) -> void { AIAssistantWebBrowserWidget.Reset(); });
324 Записывает в AIAssistantWebBrowserWidget значение SNew(SAIAssistantWebBrowser, DockTabWidget) .Clipping(EWidgetClipping::ClipToBounds) .CurrentConfig(CurrentConfig)
328 Вызывает DockTabWidget->SetContent(AIAssistantWebBrowserWidget.ToSharedRef())
330 Возвращает DockTabWidget
```

<a id="sym-203366"></a>

## FAIAssistantModule::OnSpawnPluginTab::__anon286020980402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.cpp, строка 319 · function

```
void FAIAssistantModule::OnSpawnPluginTab::__anon286020980402(TSharedRef<SDockTab>)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [this]
320 Вызывает AIAssistantWebBrowserWidget.Reset()
```

<a id="sym-203367"></a>

## FAIAssistantModule::StartupModule

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 37 · prototype

```
void FAIAssistantModule::StartupModule()
```

[Разбор связанной реализации](symbols-0204.md#sym-203350)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-203368"></a>

## FAIAssistantModule::ShutdownModule

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 38 · prototype

```
void FAIAssistantModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0204.md#sym-203352)

<a id="sym-203369"></a>

## FAIAssistantModule::GetAIAssistantWebBrowserWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 45 · prototype

```
TSharedPtr<SAIAssistantWebBrowser> FAIAssistantModule::GetAIAssistantWebBrowserWidget()
```

[Разбор связанной реализации](symbols-0204.md#sym-203357)

Комментарий исходника

```
Get the AI Assistant's web browser widget.
@return The AI Assistant's web browser widget.
```

<a id="sym-203370"></a>

## FAIAssistantModule::OnOpenPluginTab

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 54 · prototype

```
void FAIAssistantModule::OnOpenPluginTab()
```

[Разбор связанной реализации](symbols-0204.md#sym-203353)

Комментарий исходника

```
This bring up the plugin tab.
```

<a id="sym-203371"></a>

## FAIAssistantModule::OnTogglePluginTabBasedOnCursorLocation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 59 · prototype

```
void FAIAssistantModule::OnTogglePluginTabBasedOnCursorLocation()
```

[Разбор связанной реализации](symbols-0204.md#sym-203354)

Комментарий исходника

```
This bring up the plugin tab but select a drawer if needed based on the cursor location. Close the drawer if already open at the location.
```

<a id="sym-203372"></a>

## FAIAssistantModule::OnOpenPluginTab

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 64 · prototype

```
void FAIAssistantModule::OnOpenPluginTab(const class FWidgetPath & InWidgetPath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203355)

Комментарий исходника

```
This function will find the best tab manager to open the plugin tab into and open it in a panel drawer if available
```

<a id="sym-203373"></a>

## FAIAssistantModule::OnSlateQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 69 · prototype

```
void FAIAssistantModule::OnSlateQuery()
```

[Разбор связанной реализации](symbols-0204.md#sym-203356)

Комментарий исходника

```
This function will be bound to a Command. It will use AI Assistant to query the Slate UI at the current mouse position.
```

<a id="sym-203374"></a>

## FAIAssistantModule::ShowContextMenu

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 81 · prototype

```
void FAIAssistantModule::ShowContextMenu(const FString & SelectedString,const FVector2f & ClientLocation) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203358)

Комментарий исходника

```
DEPRECATED?
Everything left in this method can be done in JavaScript.

Pops up a context menu related to the contents in the AI Assistant web browser.
We usually get here via JavaScript, which provides these parameters.
@param SelectedString String for that is selected in web browser.
@param ClientLocation The location where the menu should appear.
```

<a id="sym-203375"></a>

## FAIAssistantModule::RegisterMenus

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 83 · prototype

```
void FAIAssistantModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0204.md#sym-203361)

<a id="sym-203376"></a>

## FAIAssistantModule::RegisterStatusBarPanelDrawerSummon

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 85 · prototype

```
void FAIAssistantModule::RegisterStatusBarPanelDrawerSummon()
```

[Разбор связанной реализации](symbols-0204.md#sym-203362)

<a id="sym-203377"></a>

## FAIAssistantModule::UnregisterStatusBarPanelDrawerSummon

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 86 · prototype

```
void FAIAssistantModule::UnregisterStatusBarPanelDrawerSummon()
```

[Разбор связанной реализации](symbols-0204.md#sym-203363)

<a id="sym-203378"></a>

## FAIAssistantModule::GenerateStatusBarPanelDrawerSummon

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 87 · prototype

```
void FAIAssistantModule::GenerateStatusBarPanelDrawerSummon(TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> & OutTabIdsAndLabels,const TSharedRef<SDockTab> & InParentTab) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203364)

<a id="sym-203379"></a>

## FAIAssistantModule::OnSpawnPluginTab

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistant.h, строка 89 · prototype

```
TSharedRef<SDockTab> FAIAssistantModule::OnSpawnPluginTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0204.md#sym-203365)

<a id="sym-203380"></a>

## FAIAssistantCommands::FAIAssistantCommands

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCommands.cpp, строка 12 · function

```
FAIAssistantCommands::FAIAssistantCommands()
```

AST · строки 12–15

```
12 Инициализирует — : TCommands<FAIAssistantCommands>(TEXT("AIAssistant"), NSLOCTEXT("Contexts", "AIAssistant", "AIAssistant Plugin"), NAME_None, FAIAssistantStyle::GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-203381"></a>

## FAIAssistantCommands::RegisterCommands

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCommands.cpp, строка 18 · function

```
void FAIAssistantCommands::RegisterCommands()
```

AST · строки 18–23

```
20 Вызывает UI_COMMAND(OpenAIAssistantTab, "AI Assistant", "Open the AI Assistant Tab", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(SummonAIAssistantTab, "Summon AI Assistant", "Summon or dismiss the AI Assistant", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::F1))
22 Вызывает UI_COMMAND(AISlateQueryCommand, "Query UI with AI Assistant", "Query the UI widget under the mouse with the AI Assistant", EUserInterfaceActionType::Button, FInputChord(EKeys::F1))
```

<a id="sym-203382"></a>

## FAIAssistantCommands::FAIAssistantCommands

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCommands.h, строка 10 · prototype

```
FAIAssistantCommands::FAIAssistantCommands()
```

[Разбор связанной реализации](symbols-0204.md#sym-203380)

<a id="sym-203383"></a>

## FAIAssistantCommands::RegisterCommands

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCommands.h, строка 13 · prototype

```
void FAIAssistantCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0204.md#sym-203381)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-203384"></a>

## UE::AIAssistant::FConfig::GetDefaultSearchDirectories

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.cpp, строка 20 · function

```
TArray<FString> UE::AIAssistant::FConfig::GetDefaultSearchDirectories()
```

AST · строки 20–48

```
22 Объявляет — TArray<FString> BaseSearchPaths = { FPaths::EngineConfigDir(), FPaths::EngineUserDir(), FPaths::EngineVersionAgnosticUserDir(), };
28 Объявляет — TArray<FString> AllPathsToSearch;
29 Объявляет — TArray<TOptional<FPaths::EPathConversion>> PathConversions = { TOptional(FPaths::EPathConversion::Engine_NotForLicensees), TOptional(FPaths::EPathConversion::Engine_NoRedist), TOptional(FPaths::EPathConversion::Engine_LimitedAccess), TOptional<FPaths::EPathConversion>(), };
36 Перебор — for (const TOptional<FPaths::EPathConversion>& PathConversion : PathConversions)
38   Перебор — for (const FString& BaseSearchPath : BaseSearchPaths)
40     Вызывает AllPathsToSearch.Emplace( PathConversion.IsSet() ? FPaths::ConvertPath(BaseSearchPath, PathConversion.GetValue()) : BaseSearchPath)
47 Возвращает AllPathsToSearch
```

<a id="sym-203385"></a>

## UE::AIAssistant::FConfig::FindConfigFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.cpp, строка 50 · function

```
FString UE::AIAssistant::FConfig::FindConfigFile(const TArray<FString> & SearchDirectories)
```

AST · строки 50–64

```
52 Перебор — for (auto SearchDirectory : SearchDirectories)
54   Объявляет — auto FullFilename = FPaths::Combine(SearchDirectory, DefaultFilename);
55   Вызывает UE_LOGF( LogAIAssistant, Verbose, "Searching for AI assistant config in %ls", *FullFilename)
58   Если (FPaths::FileExists(FullFilename))
60     Возвращает FullFilename
63 Возвращает FString()
```

<a id="sym-203386"></a>

## UE::AIAssistant::FConfig::Load

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.cpp, строка 66 · function

```
FConfig UE::AIAssistant::FConfig::Load(const FString & Filename)
```

AST · строки 66–85

```
68 Объявляет — FString Json(TEXT("{}"));
69 Если (!Filename.IsEmpty() && !FFileHelper::LoadFileToString(Json, *Filename))
71   Вызывает UE_LOGF( LogAIAssistant, Error, "Failed to load AI assistant config from \"%ls\".", *Filename)
75 Объявляет — FConfig Config;
76 Если (!Config.FromJson(Json))
78   Вызывает UE_LOGF( LogAIAssistant, Error, "Failed to load AI assistant config \"%ls\" from \"%ls\".", *Json, *Filename)
82   Операция — (void)Config.FromJson(FString())
84 Возвращает Config
```

<a id="sym-203387"></a>

## UE::AIAssistant::FConfig::GetDefaultSearchDirectories

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.h, строка 37 · prototype

```
UE::AIAssistant::FConfig::GetDefaultSearchDirectories()
```

Комментарий исходника

```
Get the default configuration search directories with the most specific overrides first.

For example, when searching the engine configuration directory:
* Engine/Restricted/NotForLicensees/Config/
* Engine/Restricted/NoRedist/Config/
* Engine/Restricted/LimitedAccess/Config/
* Engine/Config/

The base directories that are searched with overrides are:
* Engine configuration directory: Engine/Config/
* Engine directory: Engine/
* Engine user directory (if installed): On Windows %LOCALAPPDATA%/UnrealEngine/Common/
```

<a id="sym-203388"></a>

## UE::AIAssistant::FConfig::FindConfigFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.h, строка 40 · prototype

```
FString UE::AIAssistant::FConfig::FindConfigFile(const TArray<FString> & SearchDirectories)
```

[Разбор связанной реализации](symbols-0204.md#sym-203385)

Комментарий исходника

```
Search for the assistant configuration file in the specified set of directories.
```

<a id="sym-203389"></a>

## UE::AIAssistant::FConfig::Load

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.h, строка 45 · prototype

```
FConfig UE::AIAssistant::FConfig::Load(const FString & Filename)
```

[Разбор связанной реализации](symbols-0204.md#sym-203386)

Комментарий исходника

```
Attempt to the load the configuration from the specified filename. If the filename is empty
return the default configuration. If configuration loading fails, an error is logged and the
default configuration is returned.
```

<a id="sym-203390"></a>

## UE::AIAssistant::FConfig::Load

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConfig.h, строка 48 · function

```
FConfig UE::AIAssistant::FConfig::Load()
```

AST · строки 48–51

```
50 Возвращает Load(FindConfigFile(GetDefaultSearchDirectories()))
```

<a id="sym-203391"></a>

## UE::AIAssistant::FUefnModeSubscription::FUefnModeSubscription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.cpp, строка 28 · function

```
UE::AIAssistant::FUefnModeSubscription::FUefnModeSubscription(TFunction<void (bool)> && OnUefnModeFunction)
```

AST · строки 28–37

```
28 Инициализирует — : OnUefnMode(MoveTemp(OnUefnModeFunction))
32 Объявляет — UE::TUniqueLock Lock(SubscriptionsLock);
33 Вызывает Subscriptions.AddHead(this)
35 Вызывает InitializeUefnModeConsoleVariableSink()
36 Вызывает OnUefnMode(bIsUefnModeConsoleVariableValue)
```

<a id="sym-203392"></a>

## UE::AIAssistant::FUefnModeSubscription::~FUefnModeSubscription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.cpp, строка 39 · function

```
UE::AIAssistant::FUefnModeSubscription::~FUefnModeSubscription()
```

AST · строки 39–43

```
41 Объявляет — UE::TUniqueLock Lock(SubscriptionsLock);
42 Вызывает Subscriptions.RemoveNode(this)
```

<a id="sym-203393"></a>

## UE::AIAssistant::FUefnModeSubscription::InitializeUefnModeConsoleVariableSink

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.cpp, строка 45 · function

```
void UE::AIAssistant::FUefnModeSubscription::InitializeUefnModeConsoleVariableSink()
```

AST · строки 45–51

```
47 Объявляет — static FAutoConsoleVariableSink SubscriptionSink( FConsoleCommandDelegate::CreateStatic(NotifyUefnModeConsoleVariableUpdated));
49 Операция — (void)SubscriptionSink
50 Записывает в bPreviousIsUefnModeConsoleVariableValue значение bIsUefnModeConsoleVariableValue
```

<a id="sym-203394"></a>

## UE::AIAssistant::FUefnModeSubscription::NotifyUefnModeConsoleVariableUpdated

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.cpp, строка 53 · function

```
void UE::AIAssistant::FUefnModeSubscription::NotifyUefnModeConsoleVariableUpdated()
```

AST · строки 53–65

```
55 Объявляет — UE::TUniqueLock Lock(SubscriptionsLock);
56 Объявляет — bool bIsUefnMode = bIsUefnModeConsoleVariableValue;
57 Если (bPreviousIsUefnModeConsoleVariableValue != bIsUefnMode)
59   Перебор — for (auto& Subscription : Subscriptions)
61     Вызывает Subscription->OnUefnMode(bIsUefnModeConsoleVariableValue)
63   Записывает в bPreviousIsUefnModeConsoleVariableValue значение bIsUefnMode
```

<a id="sym-203395"></a>

## UE::AIAssistant::FUefnModeSubscription::FUefnModeSubscription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.h, строка 20 · prototype

```
UE::AIAssistant::FUefnModeSubscription::FUefnModeSubscription(TFunction<void (bool)> && OnUefnModeFunction)
```

[Разбор связанной реализации](symbols-0204.md#sym-203391)

Комментарий исходника

```
The supplied function is called once on construction with the current mode and again if
the mode changes.
```

<a id="sym-203396"></a>

## UE::AIAssistant::FUefnModeSubscription::FUefnModeSubscription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.h, строка 23 · prototype

```
UE::AIAssistant::FUefnModeSubscription::FUefnModeSubscription(const FUefnModeSubscription &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203397"></a>

## UE::AIAssistant::FUefnModeSubscription::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.h, строка 24 · prototype

```
FUefnModeSubscription & UE::AIAssistant::FUefnModeSubscription::operator =(const FUefnModeSubscription &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203398"></a>

## UE::AIAssistant::FUefnModeSubscription::~FUefnModeSubscription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.h, строка 26 · prototype

```
UE::AIAssistant::FUefnModeSubscription::~FUefnModeSubscription()
```

[Разбор связанной реализации](symbols-0204.md#sym-203392)

<a id="sym-203399"></a>

## UE::AIAssistant::FUefnModeSubscription::InitializeUefnModeConsoleVariableSink

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.h, строка 30 · prototype

```
void UE::AIAssistant::FUefnModeSubscription::InitializeUefnModeConsoleVariableSink()
```

[Разбор связанной реализации](symbols-0204.md#sym-203393)

Комментарий исходника

```
Initializes subscription to console variable changes.
```

<a id="sym-203400"></a>

## UE::AIAssistant::FUefnModeSubscription::NotifyUefnModeConsoleVariableUpdated

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConsole.h, строка 33 · prototype

```
void UE::AIAssistant::FUefnModeSubscription::NotifyUefnModeConsoleVariableUpdated()
```

[Разбор связанной реализации](symbols-0204.md#sym-203394)

Комментарий исходника

```
Called when the mode console variable is updated.
```

<a id="sym-203401"></a>

## UE::AIAssistant::FConversationReadyExecutor::FConversationReadyExecutor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 12 · function

```
UE::AIAssistant::FConversationReadyExecutor::FConversationReadyExecutor(FGetExecuteWhenReadyStateFunc && GetExecuteWhenReadyStateFunc)
```

AST · строки 12–17

```
13 Инициализирует — : GetExecuteWhenReadyStateDelegate(MoveTemp(GetExecuteWhenReadyStateFunc))
16 Вызывает Reset()
```

<a id="sym-203402"></a>

## UE::AIAssistant::FConversationReadyExecutor::Reset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 19 · function

```
void UE::AIAssistant::FConversationReadyExecutor::Reset()
```

AST · строки 19–24

```
21 Объявляет — UE::TUniqueLock Lock(StateMutex);
22 Записывает в bConfiguredAgentEnvironment значение false
23 Записывает в bCreatingConversation значение false
```

<a id="sym-203403"></a>

## UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentConfigured

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 26 · function

```
void UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentConfigured()
```

AST · строки 26–33

```
29 Объявляет — UE::TUniqueLock Lock(StateMutex);
30 Записывает в bConfiguredAgentEnvironment значение true
32 Вызывает UpdateExecuteWhenReady()
```

<a id="sym-203404"></a>

## UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentReconfiguring

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 35 · function

```
void UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentReconfiguring()
```

AST · строки 35–41

```
38 Объявляет — UE::TUniqueLock Lock(StateMutex);
39 Записывает в bConfiguredAgentEnvironment значение false
```

<a id="sym-203405"></a>

## UE::AIAssistant::FConversationReadyExecutor::SetCreatingConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 43 · function

```
bool UE::AIAssistant::FConversationReadyExecutor::SetCreatingConversation(bool bNewCreatingConversation)
```

AST · строки 43–64

```
45 Объявляет — bool bPreviousCreatingConversation;
46 Объявляет — bool bCreatingNewConversation;
47 Объявляет — bool bCreatedNewConversation;
49 Объявляет — UE::TUniqueLock Lock(StateMutex);
50 Записывает в bPreviousCreatingConversation значение bCreatingConversation
51 Записывает в bCreatingConversation значение bNewCreatingConversation
52 Записывает в bCreatingNewConversation значение !bPreviousCreatingConversation && bCreatingConversation
53 Записывает в bCreatedNewConversation значение bPreviousCreatingConversation && !bCreatingConversation
55 Если (bCreatingNewConversation)
57   Вызывает ResetExecuteWhenReady()
59 Если (bCreatedNewConversation)
61   Вызывает UpdateExecuteWhenReady()
63 Возвращает bPreviousCreatingConversation
```

<a id="sym-203406"></a>

## UE::AIAssistant::FConversationReadyExecutor::GetExecuteWhenReadyState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 66 · function

```
FExecuteWhenReady::EExecuteWhenReadyState UE::AIAssistant::FConversationReadyExecutor::GetExecuteWhenReadyState()
```

AST · строки 66–80

```
68 Если (GetExecuteWhenReadyStateDelegate)
70   Объявляет — auto ExecuteWhenReadyState = GetExecuteWhenReadyStateDelegate();
71   Если (ExecuteWhenReadyState != EExecuteWhenReadyState::Execute)
73     Возвращает ExecuteWhenReadyState
76 Объявляет — UE::TUniqueLock Lock(StateMutex);
77 Возвращает !bConfiguredAgentEnvironment || bCreatingConversation ? EExecuteWhenReadyState::Wait : EExecuteWhenReadyState::Execute
```

<a id="sym-203407"></a>

## UE::AIAssistant::FConversationReadyExecutor::ClearExecutionQueueIfCreatingConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.cpp, строка 82 · function

```
void UE::AIAssistant::FConversationReadyExecutor::ClearExecutionQueueIfCreatingConversation()
```

AST · строки 82–89

```
84 Объявляет — UE::TUniqueLock Lock(StateMutex);
85 Если (bCreatingConversation)
87   Вызывает ResetExecuteWhenReady()
```

<a id="sym-203408"></a>

## UE::AIAssistant::FConversationReadyExecutor::FConversationReadyExecutor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 20 · prototype

```
UE::AIAssistant::FConversationReadyExecutor::FConversationReadyExecutor(FGetExecuteWhenReadyStateFunc && GetExecuteWhenReadyStateDelegate=FGetExecuteWhenReadyStateFunc ())
```

[Разбор связанной реализации](symbols-0204.md#sym-203401)

Комментарий исходника

```
Construct with a delegate that retrieves additional execution when ready state.
```

<a id="sym-203409"></a>

## UE::AIAssistant::FConversationReadyExecutor::~FConversationReadyExecutor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 24 · prototype

```
UE::AIAssistant::FConversationReadyExecutor::~FConversationReadyExecutor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203410"></a>

## UE::AIAssistant::FConversationReadyExecutor::Reset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 27 · prototype

```
void UE::AIAssistant::FConversationReadyExecutor::Reset()
```

[Разбор связанной реализации](symbols-0204.md#sym-203402)

Комментарий исходника

```
Reset to the initial state.
```

<a id="sym-203411"></a>

## UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentConfigured

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 30 · prototype

```
void UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentConfigured()
```

[Разбор связанной реализации](symbols-0204.md#sym-203403)

Комментарий исходника

```
Notify the executor that the agent environment has been configured.
```

<a id="sym-203412"></a>

## UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentReconfiguring

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 33 · prototype

```
void UE::AIAssistant::FConversationReadyExecutor::NotifyAgentEnvironmentReconfiguring()
```

[Разбор связанной реализации](symbols-0204.md#sym-203404)

Комментарий исходника

```
Notify the executor that the agent environment is being reconfigured.
```

<a id="sym-203413"></a>

## UE::AIAssistant::FConversationReadyExecutor::IsAgentEnvironmentConfigured

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 36 · function

```
bool UE::AIAssistant::FConversationReadyExecutor::IsAgentEnvironmentConfigured() const
```

AST · строки 36–36

```
36 Возвращает bConfiguredAgentEnvironment
```

<a id="sym-203414"></a>

## UE::AIAssistant::FConversationReadyExecutor::SetCreatingConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 39 · prototype

```
bool UE::AIAssistant::FConversationReadyExecutor::SetCreatingConversation(bool bNewCreatingConversation)
```

[Разбор связанной реализации](symbols-0204.md#sym-203405)

Комментарий исходника

```
Set the creating conversation flag returning the previous value.
```

<a id="sym-203415"></a>

## UE::AIAssistant::FConversationReadyExecutor::ExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 42 · function

```
void UE::AIAssistant::FConversationReadyExecutor::ExecuteWhenReady(CallableType && Callable)
```

AST · строки 42–46

```
44 Вызывает ClearExecutionQueueIfCreatingConversation()
45 Вызывает FExecuteWhenReady::ExecuteWhenReady(Forward<CallableType>(Callable))
```

<a id="sym-203416"></a>

## UE::AIAssistant::FConversationReadyExecutor::GetExecuteWhenReadyState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 49 · prototype

```
FExecuteWhenReady::EExecuteWhenReadyState UE::AIAssistant::FConversationReadyExecutor::GetExecuteWhenReadyState()
```

[Разбор связанной реализации](symbols-0204.md#sym-203406)

<a id="sym-203417"></a>

## UE::AIAssistant::FConversationReadyExecutor::ClearExecutionQueueIfCreatingConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantConversationReadyExecutor.h, строка 52 · prototype

```
void UE::AIAssistant::FConversationReadyExecutor::ClearExecutionQueueIfCreatingConversation()
```

[Разбор связанной реализации](symbols-0204.md#sym-203407)

<a id="sym-203418"></a>

## UE::AIAssistant::FCurrentConfig::FCurrentConfig

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.cpp, строка 12 · function

```
UE::AIAssistant::FCurrentConfig::FCurrentConfig(const FConstructorArgs & Args)
```

AST · строки 12–22

```
12 Инициализирует — : bIsExiting(false), OnPreExitDelegate(Args.OnPreExit ? *Args.OnPreExit : FCoreDelegates::OnPreExit), OnPreExitDelegateHandle( UE::ToolsetRegistry::FDelegateHandleRaii::Create( OnPreExitDelegate, OnPreExitDelegate.AddRaw(this, &FCurrentConfig::OnPreExitHandler)))
20 Вызывает GConfig->GetBool( TEXT("AIAssistant"), TEXT("bIsEnabled"), bIsEnabled, Args.EditorIniFilename)
```

<a id="sym-203419"></a>

## UE::AIAssistant::FCurrentConfig::Load

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.cpp, строка 24 · function

```
TSharedPtr<const FConfig> UE::AIAssistant::FCurrentConfig::Load()
```

AST · строки 24–29

```
26 Объявляет — auto LoadedConfig = MakeShared<const FConfig>(FConfig::Load());
27 Записывает в Config значение LoadedConfig
28 Возвращает LoadedConfig
```

<a id="sym-203420"></a>

## UE::AIAssistant::FCurrentConfig::GetOrLoad

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.cpp, строка 31 · function

```
TSharedPtr<const FConfig> UE::AIAssistant::FCurrentConfig::GetOrLoad()
```

AST · строки 31–36

```
33 Объявляет — auto LoadedConfig = Config;
34 Если (LoadedConfig)
34   Возвращает LoadedConfig
35 Возвращает Load()
```

<a id="sym-203421"></a>

## UE::AIAssistant::FCurrentConfig::OnPreExitHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.cpp, строка 38 · function

```
void UE::AIAssistant::FCurrentConfig::OnPreExitHandler()
```

Передаёт управление bIsExiting.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает bIsExiting.store(true)
```

<a id="sym-203422"></a>

## UE::AIAssistant::FCurrentConfig::FConstructorArgs::FConstructorArgs

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 30 · function

```
UE::AIAssistant::FCurrentConfig::FConstructorArgs::FConstructorArgs()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-203423"></a>

## UE::AIAssistant::FCurrentConfig::FCurrentConfig

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 38 · prototype

```
UE::AIAssistant::FCurrentConfig::FCurrentConfig(const FConstructorArgs & Args=FConstructorArgs ())
```

[Разбор связанной реализации](symbols-0204.md#sym-203418)

<a id="sym-203424"></a>

## UE::AIAssistant::FCurrentConfig::~FCurrentConfig

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 39 · prototype

```
UE::AIAssistant::FCurrentConfig::~FCurrentConfig()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203425"></a>

## UE::AIAssistant::FCurrentConfig::Load

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 42 · prototype

```
TSharedPtr<const FConfig> UE::AIAssistant::FCurrentConfig::Load()
```

[Разбор связанной реализации](symbols-0204.md#sym-203419)

Комментарий исходника

```
Load or reload the static configuration.
```

<a id="sym-203426"></a>

## UE::AIAssistant::FCurrentConfig::GetOrLoad

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 45 · prototype

```
TSharedPtr<const FConfig> UE::AIAssistant::FCurrentConfig::GetOrLoad()
```

[Разбор связанной реализации](symbols-0204.md#sym-203420)

Комментарий исходника

```
Get the currently loaded configuration.
```

<a id="sym-203427"></a>

## UE::AIAssistant::FCurrentConfig::IsEnabled

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 49 · function

```
bool UE::AIAssistant::FCurrentConfig::IsEnabled() const
```

AST · строки 49–49

```
49 Возвращает bIsEnabled
```

<a id="sym-203428"></a>

## UE::AIAssistant::FCurrentConfig::OnPreExit

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 52 · function

```
FSimpleMulticastDelegate & UE::AIAssistant::FCurrentConfig::OnPreExit() const
```

Границы Ctags · строки 52–52

```
52 Возвращает OnPreExitDelegate
```

<a id="sym-203429"></a>

## UE::AIAssistant::FCurrentConfig::IsExiting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 55 · function

```
bool UE::AIAssistant::FCurrentConfig::IsExiting() const
```

Возвращает результат bIsExiting.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает bIsExiting.load()
```

<a id="sym-203430"></a>

## UE::AIAssistant::FCurrentConfig::OnPreExitHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantCurrentConfig.h, строка 59 · prototype

```
void UE::AIAssistant::FCurrentConfig::OnPreExitHandler()
```

[Разбор связанной реализации](symbols-0204.md#sym-203421)

Комментарий исходника

```
Handles OnPreExit event.
```

<a id="sym-203431"></a>

## UE::AIAssistant::GetEnumValueDescription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantEnum.h, строка 129 · function

```
TOptional<const FString * > UE::AIAssistant::GetEnumValueDescription(const TStaticArray<EnumValueDescription<T>,Size> & EnumValueDescriptions,T EnumValue)
```

AST · строки 129–142

```
132 Объявляет — TOptional<const FString*> ReturnValue;
133 Перебор — for (auto& EnumValueDescription : EnumValueDescriptions)
135   Если (EnumValueDescription.Value == EnumValue)
137     Вызывает ReturnValue.Emplace(&EnumValueDescription.Description)
138     Выходит из ближайшего цикла или switch — break;
141 Возвращает ReturnValue
```

<a id="sym-203432"></a>

## UE::AIAssistant::GetEnumValueFromDescription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantEnum.h, строка 146 · function

```
TOptional<T> UE::AIAssistant::GetEnumValueFromDescription(const TStaticArray<EnumValueDescription<T>,Size> & EnumValueDescriptions,const FString & Description,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

AST · строки 146–160

```
150 Объявляет — TOptional<T> ReturnValue;
151 Перебор — for (auto& EnumValueDescription : EnumValueDescriptions)
153   Если (EnumValueDescription.Description.Compare(Description, SearchCase) == 0)
155     Вызывает ReturnValue.Emplace(EnumValueDescription.Value)
156     Выходит из ближайшего цикла или switch — break;
159 Возвращает ReturnValue
```

<a id="sym-203433"></a>

## UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 10 · function

```
UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady(FExecuteWhenReady && Other)
```

Передаёт управление MoveFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 10–13

```
12 Вызывает MoveFrom(Other)
```

<a id="sym-203434"></a>

## UE::AIAssistant::FExecuteWhenReady::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 16 · function

```
UE::AIAssistant::FExecuteWhenReady & UE::AIAssistant::FExecuteWhenReady::operator =(FExecuteWhenReady && RHS)
```

Границы Ctags · строки 16–21

```
18 Вызывает MoveFrom(RHS)
20 Возвращает *this
```

<a id="sym-203435"></a>

## UE::AIAssistant::FExecuteWhenReady::Enqueue

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 24 · function

```
void UE::AIAssistant::FExecuteWhenReady::Enqueue(FDeferredExecutionFunction && DeferredExecutionFunction)
```

Границы Ctags · строки 24–36

```
26 Если (GetExecuteWhenReadyState() == EExecuteWhenReadyState::Execute)
28   Вызывает DeferredExecutionFunction()
30 Иначе
32   Объявляет — FWriteScopeLock WriteScopeLock(DeferredExecutionFunctionRWLock);
34   Вызывает DeferredExecutionFunctions.Add(MoveTemp(DeferredExecutionFunction))
```

<a id="sym-203436"></a>

## UE::AIAssistant::FExecuteWhenReady::UpdateExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 39 · function

```
void UE::AIAssistant::FExecuteWhenReady::UpdateExecuteWhenReady()
```

Границы Ctags · строки 39–55

```
41 Если (GetExecuteWhenReadyState() == EExecuteWhenReadyState::Execute)
43   Объявляет — FWriteScopeLock WriteScopeLock(DeferredExecutionFunctionRWLock);
45   Перебор — for (TArray<FDeferredExecutionFunction> Functions = MoveTemp(DeferredExecutionFunctions); FDeferredExecutionFunction& Function : Functions)
48     Вызывает Function()
51 Иначе
51   Если (GetExecuteWhenReadyState() == EExecuteWhenReadyState::Reject)
53     Вызывает ResetExecuteWhenReady()
```

<a id="sym-203437"></a>

## UE::AIAssistant::FExecuteWhenReady::ResetExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 58 · function

```
void UE::AIAssistant::FExecuteWhenReady::ResetExecuteWhenReady()
```

Границы Ctags · строки 58–63

```
60 Объявляет — FWriteScopeLock WriteScopeLock(DeferredExecutionFunctionRWLock);
62 Вызывает DeferredExecutionFunctions.Empty()
```

<a id="sym-203438"></a>

## UE::AIAssistant::FExecuteWhenReady::GetNumDeferredExecutionFunctions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 66 · function

```
int32 UE::AIAssistant::FExecuteWhenReady::GetNumDeferredExecutionFunctions() const
```

Границы Ctags · строки 66–71

```
68 Объявляет — FReadScopeLock ReadScopedLock(DeferredExecutionFunctionRWLock);
70 Возвращает DeferredExecutionFunctions.Num()
```

<a id="sym-203439"></a>

## UE::AIAssistant::FExecuteWhenReady::IsExecuteWhenReadyPending

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 74 · function

```
bool UE::AIAssistant::FExecuteWhenReady::IsExecuteWhenReadyPending() const
```

Границы Ctags · строки 74–77

```
76 Возвращает GetNumDeferredExecutionFunctions() > 0
```

<a id="sym-203440"></a>

## UE::AIAssistant::FExecuteWhenReady::MoveFrom

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.cpp, строка 80 · function

```
void UE::AIAssistant::FExecuteWhenReady::MoveFrom(FExecuteWhenReady & Other)
```

Границы Ctags · строки 80–103

```
82 Если (this == &Other)
84   Завершает вызов без значения
95 Объявляет — const bool bLockThisBeforeOther = std::less<const FExecuteWhenReady*>()(this, &Other);
96 Объявляет — FWriteScopeLock WriteScopeLock1((bLockThisBeforeOther ? this : &Other)->DeferredExecutionFunctionRWLock);
97 Объявляет — FWriteScopeLock WriteScopeLock2((bLockThisBeforeOther ? &Other : this)->DeferredExecutionFunctionRWLock);
102 Записывает в DeferredExecutionFunctions значение MoveTemp(Other.DeferredExecutionFunctions)
```

<a id="sym-203441"></a>

## UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 38 · prototype

```
UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203442"></a>

## UE::AIAssistant::FExecuteWhenReady::~FExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 39 · prototype

```
UE::AIAssistant::FExecuteWhenReady::~FExecuteWhenReady()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203443"></a>

## UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 42 · prototype

```
UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady(const FExecuteWhenReady &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203444"></a>

## UE::AIAssistant::FExecuteWhenReady::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 43 · prototype

```
FExecuteWhenReady & UE::AIAssistant::FExecuteWhenReady::operator =(const FExecuteWhenReady &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203445"></a>

## UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 46 · prototype

```
UE::AIAssistant::FExecuteWhenReady::FExecuteWhenReady(FExecuteWhenReady &&)
```

[Разбор связанной реализации](symbols-0204.md#sym-203433)

Комментарий исходника

```
Allow moves.
```

<a id="sym-203446"></a>

## UE::AIAssistant::FExecuteWhenReady::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 47 · prototype

```
FExecuteWhenReady & UE::AIAssistant::FExecuteWhenReady::operator =(FExecuteWhenReady &&)
```

[Разбор связанной реализации](symbols-0204.md#sym-203434)

<a id="sym-203447"></a>

## UE::AIAssistant::FExecuteWhenReady::ExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 61 · function

```
void UE::AIAssistant::FExecuteWhenReady::ExecuteWhenReady(CallableType && Callable)
```

AST · строки 61–64

```
63 Вызывает Enqueue(FDeferredExecutionFunction(Forward<CallableType>(Callable)))
```

<a id="sym-203448"></a>

## UE::AIAssistant::FExecuteWhenReady::GetExecuteWhenReadyState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 78 · prototype

```
EExecuteWhenReadyState UE::AIAssistant::FExecuteWhenReady::GetExecuteWhenReadyState()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203449"></a>

## UE::AIAssistant::FExecuteWhenReady::UpdateExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 86 · prototype

```
void UE::AIAssistant::FExecuteWhenReady::UpdateExecuteWhenReady()
```

[Разбор связанной реализации](symbols-0204.md#sym-203436)

Комментарий исходника

```
Calls and clears deferred execution functions if ready state is set to execute.
Clears deferred execution functions if ready state is set to reject.
Otherwise ignores deferred execution functions for now.
```

<a id="sym-203450"></a>

## UE::AIAssistant::FExecuteWhenReady::ResetExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 91 · prototype

```
void UE::AIAssistant::FExecuteWhenReady::ResetExecuteWhenReady()
```

[Разбор связанной реализации](symbols-0204.md#sym-203437)

Комментарий исходника

```
Clear deferred execution functions.
```

<a id="sym-203451"></a>

## UE::AIAssistant::FExecuteWhenReady::GetNumDeferredExecutionFunctions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 98 · prototype

```
int32 UE::AIAssistant::FExecuteWhenReady::GetNumDeferredExecutionFunctions() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203438)

Комментарий исходника

```
How many deferred execution functions are stored? Will be 0 after execution or rejection.
@return Current number of deferred execution functions stored.
```

<a id="sym-203452"></a>

## UE::AIAssistant::FExecuteWhenReady::IsExecuteWhenReadyPending

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 104 · prototype

```
bool UE::AIAssistant::FExecuteWhenReady::IsExecuteWhenReadyPending() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203439)

Комментарий исходника

```
Tells us if there are any deferred execution functions waiting to execute.
@return If there are any deferred execution functions waiting to execute.
```

<a id="sym-203453"></a>

## UE::AIAssistant::FExecuteWhenReady::Enqueue

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 114 · prototype

```
void UE::AIAssistant::FExecuteWhenReady::Enqueue(FDeferredExecutionFunction && DeferredExecutionFunction)
```

[Разбор связанной реализации](symbols-0204.md#sym-203435)

Комментарий исходника

```
Either executes incoming deferred execution function if ready now, or saves it to execute when ready later.
```

<a id="sym-203454"></a>

## UE::AIAssistant::FExecuteWhenReady::MoveFrom

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantExecuteWhenReady.h, строка 120 · prototype

```
void UE::AIAssistant::FExecuteWhenReady::MoveFrom(FExecuteWhenReady & Other)
```

[Разбор связанной реализации](symbols-0204.md#sym-203440)

Комментарий исходника

```
Used for custom moves.
```

<a id="sym-203455"></a>

## __anon0d3e281c0111::FFileLockManagerState::Reset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 26 · function

```
void __anon0d3e281c0111::FFileLockManagerState::Reset()
```

AST · строки 26–31

```
28 Объявляет — UE::TUniqueLock Lock(Mutex);
29 Вызывает LockedFiles.Empty()
30 Вызывает AssetOpenedHandle.Reset()
```

<a id="sym-203456"></a>

## __anon0d3e281c0111::NormalizePath

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 36 · function

```
FString __anon0d3e281c0111::NormalizePath(const FString & PackagePath)
```

AST · строки 36–48

```
38 Объявляет — FString NormalizedPath = PackagePath.TrimStartAndEnd();
39 Если (NormalizedPath.IsEmpty())
41   Возвращает NormalizedPath
43 Если (!NormalizedPath.StartsWith(TEXT("/")))
45   Записывает в NormalizedPath значение TEXT("/") + NormalizedPath
47 Возвращает NormalizedPath
```

<a id="sym-203457"></a>

## __anon0d3e281c0111::OnAssetOpenedInEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 50 · function

```
void __anon0d3e281c0111::OnAssetOpenedInEditor(UObject * Asset,IAssetEditorInstance * EditorInstance)
```

AST · строки 50–100

```
52 Объявляет — using UE::AIAssistant::FFileLockManager;
54 Если (!Asset || !EditorInstance)
56   Завершает вызов без значения
59 Объявляет — UPackage* Package = Asset->GetPackage();
60 Если (!Package || !FFileLockManager::IsFileLocked(Package->GetName()))
62   Завершает вызов без значения
66 Если (EditorInstance->GetOpenMethod() == EAssetOpenMethod::View)
68   Завершает вызов без значения
73 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [WeakAsset = TWeakObjectPtr<UObject>(Asset)](float) -> bool { UObject* AssetPtr = WeakAsset.Get(); if (!GEditor || !AssetPtr) { return false; } UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>(); if (!Subsystem) { return false; } // Close and reopen the asset in View mode. // If the user has edits to the file they will not be lost, they will remain // in-memory and be reflected when the asset editor is reopened. Subsystem->CloseAllEditorsForAsset(AssetPtr); bool bShowProgressWindow = true; Subsystem->OpenEditorForAsset( AssetPtr, EToolkitMode::Standalone, TSharedPtr<IToolkitHost>(), bShowProgressWindow, EAssetTypeActivationOpenedMethod::View); return false; }), 0.0f)
```

<a id="sym-203458"></a>

## __anon0d3e281c0111::OnAssetOpenedInEditor::__anon0d3e281c0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 76 · function

```
bool __anon0d3e281c0111::OnAssetOpenedInEditor::__anon0d3e281c0202(float)
```

Лямбда AST · строки 76–98

```
75 Захват лямбды — [WeakAsset = TWeakObjectPtr<UObject>(Asset)]
77 Объявляет — UObject* AssetPtr = WeakAsset.Get();
78 Если (!GEditor || !AssetPtr)
80   Возвращает false
82 Объявляет — UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
84 Если (!Subsystem)
86   Возвращает false
91 Вызывает Subsystem->CloseAllEditorsForAsset(AssetPtr)
92 Объявляет — bool bShowProgressWindow = true;
93 Вызывает Subsystem->OpenEditorForAsset( AssetPtr, EToolkitMode::Standalone, TSharedPtr<IToolkitHost>(), bShowProgressWindow, EAssetTypeActivationOpenedMethod::View)
97 Возвращает false
```

<a id="sym-203459"></a>

## UE::AIAssistant::FFileLockManager::AddLockedFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 106 · function

```
bool UE::AIAssistant::FFileLockManager::AddLockedFile(const FString & PackagePath)
```

AST · строки 106–118

```
108 Объявляет — FString NormalizedPath = NormalizePath(PackagePath);
109 Если (NormalizedPath.IsEmpty())
111   Возвращает false
114 Объявляет — UE::TUniqueLock Lock(FileLockManagerState.Mutex);
115 Объявляет — bool bAlreadyInSet = false;
116 Вызывает FileLockManagerState.LockedFiles.Add(NormalizedPath, &bAlreadyInSet)
117 Возвращает !bAlreadyInSet
```

<a id="sym-203460"></a>

## UE::AIAssistant::FFileLockManager::RemoveLockedFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 120 · function

```
bool UE::AIAssistant::FFileLockManager::RemoveLockedFile(const FString & PackagePath)
```

AST · строки 120–130

```
122 Объявляет — FString NormalizedPath = NormalizePath(PackagePath);
123 Если (NormalizedPath.IsEmpty())
125   Возвращает false
128 Объявляет — UE::TUniqueLock Lock(FileLockManagerState.Mutex);
129 Возвращает FileLockManagerState.LockedFiles.Remove(NormalizedPath) > 0
```

<a id="sym-203461"></a>

## UE::AIAssistant::FFileLockManager::IsFileLocked

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 132 · function

```
bool UE::AIAssistant::FFileLockManager::IsFileLocked(const FString & PackagePath)
```

AST · строки 132–148

```
134 Объявляет — FString NormalizedPath = NormalizePath(PackagePath);
136 Объявляет — UE::TUniqueLock Lock(FileLockManagerState.Mutex);
139 Перебор — for (const FString& LockedPath : FileLockManagerState.LockedFiles)
141   Если (NormalizedPath == LockedPath || NormalizedPath.StartsWith(LockedPath + TEXT(".")))
143     Возвращает true
147 Возвращает false
```

<a id="sym-203462"></a>

## UE::AIAssistant::FFileLockManager::GetLockedFiles

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 150 · function

```
TSet<FString> UE::AIAssistant::FFileLockManager::GetLockedFiles()
```

AST · строки 150–154

```
152 Объявляет — UE::TUniqueLock Lock(FileLockManagerState.Mutex);
153 Возвращает FileLockManagerState.LockedFiles
```

<a id="sym-203463"></a>

## UE::AIAssistant::FFileLockManager::ClearLockedFiles

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 156 · function

```
void UE::AIAssistant::FFileLockManager::ClearLockedFiles()
```

AST · строки 156–160

```
158 Объявляет — UE::TUniqueLock Lock(FileLockManagerState.Mutex);
159 Вызывает FileLockManagerState.LockedFiles.Empty()
```

<a id="sym-203464"></a>

## UE::AIAssistant::FFileLockManager::RegisterWithEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 162 · function

```
void UE::AIAssistant::FFileLockManager::RegisterWithEditor()
```

AST · строки 162–185

```
164 Если (!GEditor)
166   Вызывает UE_LOGF(LogAIAssistant, Warning, "RegisterWithEditor called without a valid GEditor")
167   Завершает вызов без значения
170 Если (FileLockManagerState.AssetOpenedHandle.IsValid())
172   Завершает вызов без значения
174 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
176 Если (!AssetEditorSubsystem)
178   Вызывает UE_LOGF(LogAIAssistant, Warning, "Could not access AssetEditorSubsystem")
179   Завершает вызов без значения
183 Записывает в FileLockManagerState.AssetOpenedHandle значение AssetEditorSubsystem->OnAssetOpenedInEditor().AddStatic(&OnAssetOpenedInEditor)
```

<a id="sym-203465"></a>

## UE::AIAssistant::FFileLockManager::UnregisterFromEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 187 · function

```
void UE::AIAssistant::FFileLockManager::UnregisterFromEditor()
```

AST · строки 187–201

```
189 Если (!GEditor)
191   Завершает вызов без значения
194 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
195 Если (AssetEditorSubsystem)
197   Вызывает AssetEditorSubsystem->OnAssetOpenedInEditor().Remove(FileLockManagerState.AssetOpenedHandle)
200 Вызывает FileLockManagerState.Reset()
```

<a id="sym-203466"></a>

## __anon0d3e281c0311::LockFileCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 209 · function

```
void __anon0d3e281c0311::LockFileCommand(const TArray<FString> & Args)
```

AST · строки 209–236

```
211 Объявляет — using UE::AIAssistant::FFileLockManager;
213 Если (Args.Num() == 0)
215   Вызывает UE_LOGF( LogAIAssistant, Warning, "AIAssistant.LockFile: Please provide a package path. " "Usage: AIAssistant.LockFile <PackagePath>")
219   Завершает вызов без значения
222 Объявляет — FString PackagePath = Args[0];
224 Если (FFileLockManager::AddLockedFile(PackagePath))
226   Вызывает UE_LOGF( LogAIAssistant, Log, "AIAssistant.LockFile: Successfully locked file: %ls", *PackagePath)
230 Иначе
232   Вызывает UE_LOGF( LogAIAssistant, Warning, "AIAssistant.LockFile: File is already locked: %ls", *PackagePath)
```

<a id="sym-203467"></a>

## __anon0d3e281c0311::UnlockFileCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 238 · function

```
void __anon0d3e281c0311::UnlockFileCommand(const TArray<FString> & Args)
```

AST · строки 238–265

```
240 Объявляет — using UE::AIAssistant::FFileLockManager;
242 Если (Args.Num() == 0)
244   Вызывает UE_LOGF( LogAIAssistant, Warning, "AIAssistant.UnlockFile: Please provide a package path. " "Usage: AIAssistant.UnlockFile <PackagePath>")
248   Завершает вызов без значения
251 Объявляет — FString PackagePath = Args[0];
253 Если (FFileLockManager::RemoveLockedFile(PackagePath))
255   Вызывает UE_LOGF( LogAIAssistant, Log, "AIAssistant.UnlockFile: Successfully unlocked file: %ls", *PackagePath)
259 Иначе
261   Вызывает UE_LOGF( LogAIAssistant, Warning, "AIAssistant.UnlockFile: File was not locked: %ls", *PackagePath)
```

<a id="sym-203468"></a>

## __anon0d3e281c0311::ListLockedFilesCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 267 · function

```
void __anon0d3e281c0311::ListLockedFilesCommand()
```

AST · строки 267–287

```
269 Объявляет — const TSet<FString> LockedFiles = UE::AIAssistant::FFileLockManager::GetLockedFiles();
271 Если (LockedFiles.Num() == 0)
273   Вызывает UE_LOGF( LogAIAssistant, Log, "AIAssistant.ListLockedFiles: No files are currently locked.")
277 Иначе
279   Вызывает UE_LOGF( LogAIAssistant, Log, "AIAssistant.ListLockedFiles: %d file(s) are locked:", LockedFiles.Num())
282   Перебор — for (const FString& FilePath : LockedFiles)
284     Вызывает UE_LOGF(LogAIAssistant, Log, "  - %ls", *FilePath)
```

<a id="sym-203469"></a>

## __anon0d3e281c0311::ClearLockedFilesCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.cpp, строка 289 · function

```
void __anon0d3e281c0311::ClearLockedFilesCommand()
```

AST · строки 289–294

```
291 Вызывает UE::AIAssistant::FFileLockManager::ClearLockedFiles()
292 Вызывает UE_LOGF( LogAIAssistant, Log, "AIAssistant.ClearLockedFiles: All locked files have been cleared.")
```

<a id="sym-203470"></a>

## UE::AIAssistant::FFileLockManager::AddLockedFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 16 · prototype

```
bool UE::AIAssistant::FFileLockManager::AddLockedFile(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203459)

Комментарий исходника

```
Add a file to the locked files list. Returns true if added, false if already present.
```

<a id="sym-203471"></a>

## UE::AIAssistant::FFileLockManager::RemoveLockedFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 19 · prototype

```
bool UE::AIAssistant::FFileLockManager::RemoveLockedFile(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203460)

Комментарий исходника

```
Remove a file from the locked files list. Returns true if removed, false if not found.
```

<a id="sym-203472"></a>

## UE::AIAssistant::FFileLockManager::IsFileLocked

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 22 · prototype

```
bool UE::AIAssistant::FFileLockManager::IsFileLocked(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203461)

Комментарий исходника

```
Check if a file is locked by package path (e.g., "/Game/MyAsset").
```

<a id="sym-203473"></a>

## UE::AIAssistant::FFileLockManager::GetLockedFiles

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 25 · prototype

```
TSet<FString> UE::AIAssistant::FFileLockManager::GetLockedFiles()
```

[Разбор связанной реализации](symbols-0204.md#sym-203462)

Комментарий исходника

```
Get all locked files.
```

<a id="sym-203474"></a>

## UE::AIAssistant::FFileLockManager::ClearLockedFiles

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 28 · prototype

```
void UE::AIAssistant::FFileLockManager::ClearLockedFiles()
```

[Разбор связанной реализации](symbols-0204.md#sym-203463)

Комментарий исходника

```
Clear all locked files.
```

<a id="sym-203475"></a>

## UE::AIAssistant::FFileLockManager::RegisterWithEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 31 · prototype

```
void UE::AIAssistant::FFileLockManager::RegisterWithEditor()
```

[Разбор связанной реализации](symbols-0204.md#sym-203464)

Комментарий исходника

```
Register file locking hooks with the editor (asset open callback and read-only filter).
```

<a id="sym-203476"></a>

## UE::AIAssistant::FFileLockManager::UnregisterFromEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantFileLockManager.h, строка 34 · prototype

```
void UE::AIAssistant::FFileLockManager::UnregisterFromEditor()
```

[Разбор связанной реализации](symbols-0204.md#sym-203465)

Комментарий исходника

```
Unregister file locking hooks from the editor.
```

<a id="sym-203477"></a>

## FAIAssistantInputProcessor::FAIAssistantInputProcessor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantInputProcessor.cpp, строка 21 · function

```
FAIAssistantInputProcessor::FAIAssistantInputProcessor(const TSharedPtr<FUICommandList> & InCommands)
```

AST · строки 21–25

```
21 Инициализирует — : Commands(InCommands)
23 Пустое тело функции.
```

<a id="sym-203478"></a>

## FAIAssistantInputProcessor::Tick

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantInputProcessor.cpp, строка 28 · function

```
void FAIAssistantInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-203479"></a>

## FAIAssistantInputProcessor::HandleKeyDownEvent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantInputProcessor.cpp, строка 34 · function

```
bool FAIAssistantInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & KeyEvent)
```

AST · строки 34–46

```
38 Если (const TSharedPtr<FUICommandList> PinnedCommands = Commands.Pin())
40   Возвращает PinnedCommands->ProcessCommandBindings(KeyEvent)
42 Иначе
44   Возвращает false
```

<a id="sym-203480"></a>

## FAIAssistantInputProcessor::FAIAssistantInputProcessor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantInputProcessor.h, строка 31 · prototype

```
FAIAssistantInputProcessor::FAIAssistantInputProcessor(const TSharedPtr<FUICommandList> & InCommands)
```

[Разбор связанной реализации](symbols-0204.md#sym-203477)

<a id="sym-203481"></a>

## FAIAssistantInputProcessor::Tick

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantInputProcessor.h, строка 33 · prototype

```
void FAIAssistantInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-0204.md#sym-203478)

<a id="sym-203482"></a>

## FAIAssistantInputProcessor::HandleKeyDownEvent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantInputProcessor.h, строка 34 · prototype

```
bool FAIAssistantInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0204.md#sym-203479)

<a id="sym-203483"></a>

## UE::AIAssistant::TJsonVariantSerializer::TJsonVariantSerializer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantJsonVariantSerializer.h, строка 47 · function

```
UE::AIAssistant::TJsonVariantSerializer::TJsonVariantSerializer(const TCHAR * VariantTypeFieldNameToSerialize,VariantTypeEnumT & VariantTypeFieldToSerialize,const TCHAR * VariantFieldNameToSerialize,VariantT & VariantToSerialize,FJsonSerializerBase & CurrentSerializer)
```

AST · строки 47–67

```
52 Инициализирует — : VariantTypeFieldName(VariantTypeFieldNameToSerialize), VariantTypeField(VariantTypeFieldToSerialize), VariantFieldName(VariantFieldNameToSerialize), VariantField(VariantToSerialize), Serializer(CurrentSerializer)
59 Операция — static_assert(std::is_enum_v<VariantTypeEnumT>);
60 Операция — static_assert(TIsVariant_V<VariantT>);
61 Если (Serializer.IsLoading())
63   Объявляет — FString VariantTypeJson;
64   Вызывает Serializer.Serialize(VariantTypeFieldName, VariantTypeJson)
65   Вызывает LexFromString(VariantTypeField, *VariantTypeJson)
```

<a id="sym-203484"></a>

## UE::AIAssistant::TJsonVariantSerializer::TJsonVariantSerializer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantJsonVariantSerializer.h, строка 69 · prototype

```
UE::AIAssistant::TJsonVariantSerializer::TJsonVariantSerializer(const TJsonVariantSerializer &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203485"></a>

## UE::AIAssistant::TJsonVariantSerializer::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantJsonVariantSerializer.h, строка 70 · prototype

```
TJsonVariantSerializer & UE::AIAssistant::TJsonVariantSerializer::operator =(const TJsonVariantSerializer &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203486"></a>

## UE::AIAssistant::TJsonVariantSerializer::Serialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantJsonVariantSerializer.h, строка 75 · function

```
void UE::AIAssistant::TJsonVariantSerializer::Serialize(VariantTypeEnumT VariantTypeEnumValueToMatch)
```

AST · строки 75–106

```
77 Если (Serializer.IsLoading())
79   Если (VariantTypeEnumValueToMatch == VariantTypeField)
81     Объявляет — auto VariantJsonObj = Serializer.GetObject()->GetObjectField(VariantFieldName);
82     Если (VariantJsonObj.IsValid())
84       Вызывает VariantField.template Emplace<T>()
85       Вызывает VariantField.template Get<T>().FromJson(VariantJsonObj)
87     Иначе
89       Вызывает UE_LOGF(LogAIAssistant, Warning, "Failed to load variant from field '%ls' as it is missing.", VariantFieldName)
95 Иначе
97   Если (VariantField.template IsType<T>())
99     Объявляет — FString VariantTypeJson = LexToString(VariantTypeField);
100     Вызывает Serializer.Serialize(VariantTypeFieldName, VariantTypeJson)
101     Вызывает Serializer.StartObject(VariantFieldName)
102     Вызывает VariantField.template Get<T>().Serialize(Serializer, true)
103     Вызывает Serializer.EndObject()
```

<a id="sym-203487"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAIAssistant)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-203488"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAIAssistant,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-203489"></a>

## UE::AIAssistant::RunSequential

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantRunSequential.h, строка 19 · function

```
TFuture<void> UE::AIAssistant::RunSequential(TArray<FArgument> Arguments,FPredicate Predicate,int32 Index=0,TSharedPtr<TPromise<void>> InPromise=nullptr)
```

AST · строки 19–48

```
25 Объявляет — bool bIsTopLevel = !InPromise;
26 Объявляет — auto Promise = bIsTopLevel ? MakeShared<TPromise<void>>() : InPromise;
28 Если (Index >= Arguments.Num())
30   Вызывает Promise->SetValue()
31   Возвращает bIsTopLevel ? Promise->GetFuture() : TFuture<void>()
34 Вызывает Predicate(Arguments[Index]).Next( [Promise, Arguments = MoveTemp(Arguments), Predicate, Index]() mutable { RunSequential(MoveTemp(Arguments), Predicate, Index + 1, Promise); })
42 Объявляет — TFuture<void> ResultFuture;
43 Если (bIsTopLevel)
45   Записывает в ResultFuture значение Promise->GetFuture()
47 Возвращает ResultFuture
```

<a id="sym-203490"></a>

## UE::AIAssistant::RunSequential::__anona1a12ecd0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantRunSequential.h, строка 36 · function

```
UE::AIAssistant::RunSequential::__anona1a12ecd0102()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [Promise, Arguments = MoveTemp(Arguments), Predicate, Index]
37 Вызывает RunSequential(MoveTemp(Arguments), Predicate, Index + 1, Promise)
```

<a id="sym-203491"></a>

## UE::AIAssistant::SlateQuerier::GetWidgetPathUnderCursor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 45 · function

```
FWidgetPath UE::AIAssistant::SlateQuerier::GetWidgetPathUnderCursor()
```

Границы Ctags · строки 45–50

```
47 Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
48 Объявляет — const TArray<TSharedRef<SWindow>>& Windows = FSlateApplication::Get().GetTopLevelWindows();
49 Возвращает FSlateApplication::Get().LocateWindowUnderMouse(CursorPos, Windows, true)
```

<a id="sym-203492"></a>

## UE::AIAssistant::SlateQuerier::QueryAIAssistantAboutSlateWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 52 · function

```
void UE::AIAssistant::SlateQuerier::QueryAIAssistantAboutSlateWidget(const FWidgetPath & InWidgetPath)
```

Границы Ctags · строки 52–65

```
54 Если (!InWidgetPath.IsValid())
56   Вызывает UE_LOGF(LogAIAssistant, Warning, "No valid widget path found to generate widget query.")
57   Завершает вызов без значения
60 Объявляет — FSlateQuerier SlateQuerier = FSlateQuerier(InWidgetPath);
61 Если (!SlateQuerier.GenerateAndSendQuery())
63   Вызывает UE_LOGF(LogAIAssistant, Warning, "Could not generate query for widget.")
```

<a id="sym-203493"></a>

## FSlateQuerier::FSlateQuerier

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 67 · function

```
FSlateQuerier::FSlateQuerier(const FWidgetPath & InWidgetPath)
```

AST · строки 67–70

```
68 Инициализирует — : OriginalWidgetPath(InWidgetPath), WidgetPath(InWidgetPath), bIsUIWidget(false), bIsObject(false), bIsInAssistantPanel(false), GeneratedQuery(), StructuredContext()
70 Пустое тело функции.
```

<a id="sym-203494"></a>

## FSlateQuerier::GenerateAndSendQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 72 · function

```
bool FSlateQuerier::GenerateAndSendQuery()
```

AST · строки 72–82

```
74 Вызывает IdentifyObjectOfQuery()
75 Вызывает GenerateQuery()
76 Если (IsValid())
78   Вызывает GenerateStructuredContext()
79   Вызывает SendQuery()
81 Возвращает IsValid()
```

<a id="sym-203495"></a>

## FSlateQuerier::IdentifyObjectOfQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 84 · function

```
void FSlateQuerier::IdentifyObjectOfQuery()
```

AST · строки 84–116

```
88 Если (Utility::FindClosestMenuItem(OriginalWidgetPath))
90   Объявляет — TSharedPtr<SWidget> RootWidget = FSlateApplication::Get().GetMenuHostWidget();
91   Если (RootWidget.IsValid())
93     Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(RootWidget.ToSharedRef(), WidgetPath)
97 Если (!WidgetPath.IsValid())
99   Завершает вызов без значения
103 Записывает в CurrentToolTipText значение Utility::FindCurrentToolTipText()
106 Вызывает FindEditorName()
109 Вызывает FindTabName()
112 Записывает в TextUnderCursor значение Utility::FindTextUnderCursor(WidgetPath)
115 Вызывает FindItemName()
```

<a id="sym-203496"></a>

## FSlateQuerier::GenerateQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 118 · function

```
void FSlateQuerier::GenerateQuery()
```

AST · строки 118–198

```
120 Объявляет — FText FormattedItemName;
121 Если (!ItemName.IsEmpty())
123   Объявляет — FFormatNamedArguments Args;
124   Вызывает Args.Add(TEXT("ItemName"), ItemName)
125   Вызывает Args.Add(TEXT("ItemDescriptor"), ItemDescriptor)
126   Записывает в FormattedItemName значение FText::Format(LOCTEXT("ItemName_Format", " the \"{ItemName}\" {ItemDescriptor}"), Args)
129 Объявляет — FText NameToQuery;
130 Если (bIsInAssistantPanel)
132   Записывает в NameToQuery значение LOCTEXT("ItemName_Assistant", "the AI Assistant")
134 Иначе
134   Если (FormattedItemName.IsEmpty() && !TextUnderCursor.IsEmpty())
136     Записывает в NameToQuery значение TextUnderCursor
138   Иначе
138     Если (!FormattedItemName.IsEmpty() || !FormattedTabName.IsEmpty() || !FormattedWindowName.IsEmpty())
140       Записывает в NameToQuery значение (!FormattedItemName.IsEmpty()) ? FormattedItemName : (!FormattedTabName.IsEmpty()) ? FormattedTabName : FormattedWindowName
144 Объявляет — const FText QueryFormatWidget = LOCTEXT("QueryFormat1", "I would like to know what {NameToQuery} does.");
145 Объявляет — const FText QueryFormatGeneral = LOCTEXT("QueryFormat2", "I would like to know what \"{NameToQuery}\" means.");
146 Объявляет — const FText QueryFormatObject = LOCTEXT("QueryFormat3", "I would like to know about {NameToQuery}.");
147 Объявляет — const FText QueryFormatAssistant = LOCTEXT("QueryFormat4", "Tell me about yourself.");
149 Объявляет — static const FText QueryInstructionsWidgetFormat = INVTEXT( "Provide an easily readable, informative, accurate answer that describes what the widget does in the Unreal Editor UI. {QueryAdditionalInstructions} {StyleInstructions}");
151 Объявляет — static const FText QueryInstructionsObjectFormat = INVTEXT( "Provide an easily readable, informative, accurate answer that describes what I should know about it in the Unreal Editor UI. {QueryAdditionalInstructions} {StyleInstructions}");
153 Объявляет — static const FText QueryInstructionsAssistantFormat = INVTEXT( "Provide an easily readable, informative, accurate answer that describes what I should know about yourself and what you can do for me. {StyleInstructions}");
155 Объявляет — static const FText QueryAdditionalInstructionsWidget = INVTEXT( "Explain what happens if I select or click on it.");
157 Объявляет — static const FText QueryAdditionalInstructionsObject = INVTEXT( "Describe what the object is or what it does.");
159 Объявляет — static const FText QueryAdditionalInstructionsGeneral = INVTEXT( "If the object is clickable, like a button, then explain what happens if I click on it. If the object is something you select, like an asset or a blueprint node, describe what the object is or what it does.");
161 Объявляет — static const FText StyleInstructions = INVTEXT( "Use bold text to emphasize Unreal Engine specific terms. Start with a quick overview paragraph, then add key points limited to one or two formatted sections with headers and bullet points. Don't include a summary at the end.");
164 Если (!NameToQuery.IsEmpty())
166   Объявляет — FFormatNamedArguments QueryArgs;
167   Вызывает QueryArgs.Add(TEXT("NameToQuery"), NameToQuery)
168   Объявляет — FFormatNamedArguments InstructionArgs;
170   Если (bIsInAssistantPanel)
172     Записывает в GeneratedQuery значение FText::Format(QueryFormatAssistant, QueryArgs)
173     Вызывает InstructionArgs.Add(TEXT("StyleInstructions"), StyleInstructions)
174     Записывает в GeneratedQueryInstructions значение FText::Format(QueryInstructionsAssistantFormat, InstructionArgs)
176   Иначе
176     Если (bIsObject)
178       Записывает в GeneratedQuery значение FText::Format(QueryFormatObject, QueryArgs)
179       Вызывает InstructionArgs.Add(TEXT("QueryAdditionalInstructions"), QueryAdditionalInstructionsObject)
180       Вызывает InstructionArgs.Add(TEXT("StyleInstructions"), StyleInstructions)
181       Записывает в GeneratedQueryInstructions значение FText::Format(QueryInstructionsObjectFormat, InstructionArgs)
183     Иначе
183       Если (bIsUIWidget)
185         Записывает в GeneratedQuery значение FText::Format(QueryFormatWidget, QueryArgs)
186         Вызывает InstructionArgs.Add(TEXT("QueryAdditionalInstructions"), QueryAdditionalInstructionsWidget)
187         Вызывает InstructionArgs.Add(TEXT("StyleInstructions"), StyleInstructions)
188         Записывает в GeneratedQueryInstructions значение FText::Format(QueryInstructionsWidgetFormat, InstructionArgs)
190       Иначе
192         Записывает в GeneratedQuery значение FText::Format(QueryFormatWidget, QueryArgs)
193         Вызывает InstructionArgs.Add(TEXT("QueryAdditionalInstructions"), QueryAdditionalInstructionsGeneral)
194         Вызывает InstructionArgs.Add(TEXT("StyleInstructions"), StyleInstructions)
195         Записывает в GeneratedQueryInstructions значение FText::Format(QueryInstructionsWidgetFormat, InstructionArgs)
```

<a id="sym-203497"></a>

## FSlateQuerier::GenerateStructuredContext

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 200 · function

```
void FSlateQuerier::GenerateStructuredContext()
```

AST · строки 200–279

```
202 Записывает в StructuredContext.UnrealEditorVersion значение FEngineVersion::Current().ToString()
203 Записывает в StructuredContext.UnrealEditorLanguage значение FInternationalization::Get().GetCurrentLanguage()->GetDisplayName()
204 Записывает в StructuredContext.UnrealEditorLocale значение FInternationalization::Get().GetCurrentLocale()->GetName()
206 Объявляет — static const FText LanguageInstructionsFormat = INVTEXT(" Please respond in language \"{0}\". ");
207 Объявляет — const FText Language = FText::FromString(StructuredContext.UnrealEditorLanguage);
208 Записывает в LanguageInstructions значение FText::Format(LanguageInstructionsFormat, Language)
210 Записывает в StructuredContext.ToolTipText значение CurrentToolTipText.ToString()
212 Если (!StructuredContext.ActorClass || StructuredContext.ActorClass->IsEmpty())
215   Объявляет — const TSharedPtr<SWidget> DetailsView = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SDetailsView");
216   Если (DetailsView.IsValid())
218     Объявляет — const TSharedPtr<IDetailsView> DetailsViewCast = StaticCastSharedPtr<IDetailsView>(DetailsView);
219     Если (DetailsViewCast->GetSelectedActors().Num() > 0)
221       Объявляет — FString ActorName;
222       Вызывает DetailsViewCast->GetSelectedActors()[0]->GetClass()->GetName(ActorName)
223       Записывает в StructuredContext.ActorClass значение ActorName
225     Иначе
225       Если (DetailsViewCast->GetSelectedObjects().Num() > 0)
227         Объявляет — FString ObjectName;
228         Вызывает DetailsViewCast->GetSelectedObjects()[0]->GetClass()->GetName(ObjectName)
229         Записывает в StructuredContext.ActorClass значение ObjectName
234 Если (!ItemName.IsEmpty())
236   Записывает в StructuredContext.ItemName значение ItemName.ToString()
237   Записывает в StructuredContext.ItemDescriptor значение ItemDescriptor.ToString()
240 Если (!TextUnderCursor.IsEmpty())
242   Записывает в StructuredContext.TextUnderCursor значение TextUnderCursor.ToString()
246 Объявляет — TSharedRef<SWindow> WidgetWindow = WidgetPath.GetWindow();
247 Объявляет — FText WindowTitle = WidgetWindow->GetTitle();
248 Если (!WindowTitle.IsEmpty())
250   Записывает в StructuredContext.TopWindowName значение WindowTitle.ToString()
254 Если (LastPickedWidget.IsValid())
256   Записывает в StructuredContext.WidgetType значение LastPickedWidget->GetType().ToString()
259 Если (ItemName.IsEmpty() && !bIsInAssistantPanel)
261   Записывает в StructuredContext.WidgetPath значение TArray<FString>()
263   Цикл — for (int32 WidgetIndex = 0; WidgetIndex < WidgetPath.Widgets.Num(); WidgetIndex++)
265     Объявляет — const FArrangedWidget* ArrangedWidget = &WidgetPath.Widgets[WidgetIndex];
266     Объявляет — const TSharedRef<SWidget>& ThisWidget = ArrangedWidget->Widget;
267     Объявляет — FString NextWidgetString = ThisWidget->GetType().ToString();
269     Если (NextWidgetString != TEXT("SBorder") && NextWidgetString != TEXT("SBox") && NextWidgetString != TEXT("SScrollBorder") && NextWidgetString != TEXT("SOverlay") && NextWidgetString != TEXT("SVerticalBox") && NextWidgetString != TEXT("SHorizontalBox") && NextWidgetString != TEXT("SSplitter") && NextWidgetString != TEXT("SDockingSplitter"))
275       Вызывает StructuredContext.WidgetPath->Add(NextWidgetString)
```

<a id="sym-203498"></a>

## FSlateQuerier::SendQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 281 · function

```
void FSlateQuerier::SendQuery()
```

AST · строки 281–304

```
283 Объявляет — TSharedPtr<SAIAssistantWebBrowser> WebBrowser = UAIAssistantSubsystem::GetAIAssistantWebBrowserWidget();
285 Если (!WebBrowser.IsValid())
287   Вызывает UE_LOGF( LogAIAssistant, Warning, "Cannot send query: AI Assistant web browser widget is not available.")
290   Завершает вызов без значения
292 Вызывает WebBrowser->CreateConversation()
294 Объявляет — const FString VisiblePromptString = Utility::CleanExtraWhiteSpaceFromString(GeneratedQuery.ToString());
297 Объявляет — const FString HiddenContextString = Utility::CleanExtraWhiteSpaceFromString(GeneratedQueryInstructions.ToString()) + LanguageInstructions.ToString() + TEXT(" ContextData=") + StructuredContext.ToJson(false);
303 Вызывает WebBrowser->AddUserMessageToConversation(VisiblePromptString, HiddenContextString)
```

<a id="sym-203499"></a>

## FSlateQuerier::FindEditorName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 306 · function

```
bool FSlateQuerier::FindEditorName()
```

AST · строки 306–364

```
308 Объявляет — FText OutName = FText();
310 Если (!WidgetPath.IsValid())
312   Записывает в FormattedWindowName значение OutName
313   Возвращает false
317 Объявляет — TSharedPtr<SWidget> StatusBar = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SStatusBar");
318 Если (StatusBar.IsValid())
320   Записывает в LastPickedWidget значение StatusBar
321   Записывает в StructuredContext.TabName значение TEXT("StatusBar")
322   Записывает в FormattedWindowName значение LOCTEXT("TabName_StatusBar", " the Status Bar")
323   Возвращает true
326 Если (IsInEditor())
328   Возвращает true
332 Если (IsInDrawer())
334   Возвращает true
337 Объявляет — TSharedRef<SWindow> WidgetWindow = WidgetPath.GetWindow();
339 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
341   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
342   Если (WidgetWindow.ToSharedPtr() == MainFrameModule.GetParentWindow())
344     Записывает в StructuredContext.WindowName значение TEXT("MainFrame")
345     Записывает в FormattedWindowName значение LOCTEXT("WindowMainFrame_Title", " the editor's main window")
346     Возвращает true
351 Объявляет — FText WindowTitle = WidgetWindow->GetTitle();
352 Если (!WindowTitle.IsEmpty())
354   Записывает в StructuredContext.WindowName значение WindowTitle.ToString()
355   Записывает в LastPickedWidget значение WidgetWindow.ToSharedPtr()
356   Объявляет — FFormatNamedArguments Args;
357   Вызывает Args.Add(TEXT("WindowTitle"), WindowTitle)
358   Записывает в FormattedWindowName значение FText::Format(LOCTEXT("WindowNameFormat_Title", " the {WindowTitle} window"), Args)
359   Возвращает true
363 Возвращает false
```

<a id="sym-203500"></a>

## FSlateQuerier::FindTabName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 366 · function

```
bool FSlateQuerier::FindTabName()
```

AST · строки 366–395

```
368 Объявляет — bool bFoundTabName = false;
370 Объявляет — TSharedPtr<SWidget> TabStack = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SDockingTabStack");
371 Если (TabStack.IsValid())
373   Объявляет — TArray<TSharedRef<SWidget>> DockTabs;
374   Вызывает Utility::FindChildWidgetsOfType(DockTabs, TabStack, "SDockTab")
375   Перебор — for (auto& ThisTab : DockTabs)
377     Объявляет — TSharedRef<SDockTab> ThisTabCast = StaticCastSharedRef<SDockTab>(ThisTab);
378     Если (ThisTabCast->GetTabRole() == ETabRole::MajorTab || ThisTabCast->GetTabRole() == ETabRole::DocumentTab)
380       Выходит из ближайшего цикла или switch — break;
382     Если (ThisTabCast->IsForeground())
384       Записывает в LastPickedWidget значение TabStack
385       Записывает в StructuredContext.TabName значение ThisTabCast->GetTabLabel().ToString()
386       Объявляет — FFormatNamedArguments Args;
387       Вызывает Args.Add(TEXT("PanelName"), ThisTabCast->GetTabLabel())
388       Записывает в FormattedTabName значение FText::Format(LOCTEXT("TabName_Format", " the {PanelName} panel"), Args)
389       Записывает в bFoundTabName значение true
394 Возвращает bFoundTabName
```

<a id="sym-203501"></a>

## FSlateQuerier::IsInEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 397 · function

```
bool FSlateQuerier::IsInEditor()
```

AST · строки 397–541

```
399 Объявляет — static const TSet<FEditorModeID> BlockedModeIDs = TSet<FEditorModeID>({ FBuiltinEditorModes::EM_Default, "EditMode.SubTrackEditMode" });
405 Объявляет — TSharedPtr<SWidget> LevelEditor = Utility::FindFirstWidgetPtrOfType(WidgetPath, "SLevelEditor");
406 Если (LevelEditor)
408   Записывает в StructuredContext.EditorName значение TEXT("LevelEditor")
409   Объявляет — FText ModeString;
410   Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
411   Если (FEditorModeTools* ModeManager = LevelEditorSubsystem->GetLevelEditorModeManager())
413     Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
414     Объявляет — TArray<FEditorModeInfo> ModeInfos = AssetEditorSubsystem->GetEditorModeInfoOrderedByPriority();
415     Перебор — for (const FEditorModeInfo& ModeInfo : ModeInfos)
417       Если (UEdMode* EdMode = ModeManager->GetActiveScriptableMode(ModeInfo.ID))
419         Объявляет — TWeakPtr<FModeToolkit> ModeToolkit = EdMode->GetToolkit();
420         Если (ModeToolkit.IsValid())
422           Объявляет — FText ToolDisplayName = ModeToolkit.Pin()->GetActiveToolDisplayName();
423           Если (!ToolDisplayName.IsEmpty())
425             Записывает в StructuredContext.ActiveToolName значение ToolDisplayName.ToString()
429       Если (ModeString.IsEmpty() && ModeManager->IsModeActive(ModeInfo.ID) && !BlockedModeIDs.Contains(ModeInfo.ID))
431         Объявляет — FFormatNamedArguments Args;
432         Вызывает Args.Add(TEXT("ModeName"), ModeInfo.Name)
433         Записывает в ModeString значение FText::Format(LOCTEXT("EditorName_ModeFormat", "with {ModeName} mode active"), Args)
434         Записывает в StructuredContext.EditorMode значение ModeInfo.Name.ToString()
438   Записывает в LastPickedWidget значение LevelEditor
439   Если (ModeString.IsEmpty())
441     Записывает в FormattedWindowName значение LOCTEXT("EditorName_LevelEditor", " the Level Editor")
443   Иначе
445     Объявляет — FFormatNamedArguments Args;
446     Вызывает Args.Add(TEXT("WithModeActive"), ModeString)
447     Записывает в FormattedWindowName значение FText::Format(LOCTEXT("EditorName_LevelEditorAndMode", " the Level Editor {WithModeActive}"), Args)
450   Если (!GEditor->IsPlaySessionInProgress())
453     Объявляет — bool bActorIsSelected = false;
454     Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
456     Объявляет — TArray<AActor*> SelectedActors = EditorActorSubsystem->GetSelectedLevelActors();
457     Перебор — for (AActor* Actor : SelectedActors)
459       Если (Actor)
461         Записывает в SelectedActorName значение Actor->GetName()
462         Записывает в SelectedActorClass значение Actor->GetClass()->GetName()
463         Записывает в bActorIsSelected значение true
464         Выходит из ближайшего цикла или switch — break;
469     Если (!bActorIsSelected && Utility::FindClosestWidgetPtrOfType(WidgetPath, "SViewport"))
471       Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
472       Если (ActiveViewport)
474         Объявляет — FIntPoint MousePos;
475         Вызывает ActiveViewport->GetMousePos(MousePos)
476         Объявляет — HHitProxy* HitProxy = ActiveViewport->GetHitProxy(MousePos.X, MousePos.Y);
477         Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
479           Объявляет — HActor* TargetProxy = static_cast<HActor*>(HitProxy);
480           Объявляет — AActor* TargetActor = TargetProxy->Actor;
481           Если (TargetActor)
483             Записывает в SelectedActorName значение TargetActor->GetName()
484             Записывает в SelectedActorClass значение TargetActor->GetClass()->GetName()
485             Записывает в bActorIsSelected значение true
492   Возвращает true
496 Объявляет — TSharedPtr<SWidget> StandaloneAssetEditorHost = Utility::FindFirstWidgetPtrOfType(WidgetPath, "SStandaloneAssetEditorToolkitHost");
497 Если (StandaloneAssetEditorHost)
499   Объявляет — TArray<TSharedRef<SWidget>> TabStacks;
500   Вызывает Utility::FindChildWidgetsOfType(TabStacks, StandaloneAssetEditorHost, "SDockingTabStack")
501   Перебор — for (auto& ThisTabStack : TabStacks)
503     Объявляет — TArray<TSharedRef<SWidget>> DockTabs;
504     Вызывает Utility::FindChildWidgetsOfType(DockTabs, ThisTabStack.ToSharedPtr(), "SDockTab")
506     Перебор — for (auto& ThisTab : DockTabs)
508       Объявляет — TSharedRef<SDockTab> ThisTabCast = StaticCastSharedRef<SDockTab>(ThisTab);
509       Если (ThisTabCast->IsForeground())
511         Объявляет — TSharedPtr<FTabManager> PickedWidgetTabManager = ThisTabCast->GetTabManagerPtr();
513         Если (PickedWidgetTabManager.IsValid())
515           Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
516           Объявляет — TArray<UObject*> AllEditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
517           Перебор — for (auto& ThisEditedAsset : AllEditedAssets)
519             Объявляет — IAssetEditorInstance* ThisEditor = AssetEditorSubsystem->FindEditorForAsset(ThisEditedAsset, false);
520             Если (ThisEditor && ThisEditor->GetAssociatedTabManager() == PickedWidgetTabManager)
522               Записывает в StructuredContext.EditorName значение ThisEditor->GetEditorName().ToString()
523               Записывает в LastPickedWidget значение ThisTabStack.ToSharedPtr()
524               Объявляет — FFormatNamedArguments Args;
525               Вызывает Args.Add(TEXT("AssetEditorName"), FText::FromName(ThisEditor->GetEditorName()))
526               Записывает в FormattedWindowName значение FText::Format( LOCTEXT("EditorName_AssetEditorFormat", " the {AssetEditorName} editor"), Args)
529               Записывает в SelectedActorName значение ThisEditedAsset->GetName()
530               Записывает в SelectedActorClass значение ThisEditedAsset->GetClass()->GetName()
532               Возвращает true
540 Возвращает false
```

<a id="sym-203502"></a>

## FSlateQuerier::IsInDrawer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 543 · function

```
bool FSlateQuerier::IsInDrawer()
```

AST · строки 543–580

```
545 Объявляет — TSharedPtr<SWidget> DrawerOverlay = Utility::FindFirstWidgetPtrOfType(WidgetPath, "SDrawerOverlay");
546 Если (DrawerOverlay.IsValid())
548   Объявляет — FText DrawerName;
549   Объявляет — TSharedPtr<SWidget> DrawerWidget = Utility::FindChildWidgetOfType(DrawerOverlay, "SContentBrowser");
550   Если (!DrawerWidget)
552     Записывает в DrawerWidget значение Utility::FindChildWidgetOfType(DrawerOverlay, "SOutputLog")
555   Если (DrawerWidget)
557     Если (DrawerWidget->GetType() == "SContentBrowser")
559       Записывает в DrawerName значение LOCTEXT("DrawerName_ContentBrowser", "ContentBrowser")
561     Иначе
561       Если (DrawerWidget->GetType() == "SOutputLog")
563         Записывает в DrawerName значение LOCTEXT("DrawerName_OutputLog", "OutputLog")
567     Если (!DrawerName.IsEmpty())
569       Записывает в StructuredContext.WindowName значение DrawerOverlay->GetType().ToString()
570       Записывает в StructuredContext.TabName значение DrawerName.ToString()
571       Записывает в LastPickedWidget значение DrawerWidget
572       Объявляет — FFormatNamedArguments Args;
573       Вызывает Args.Add(TEXT("DrawerName"), DrawerName)
574       Записывает в FormattedWindowName значение FText::Format(LOCTEXT("DrawerNameFormat", "the {DrawerName} drawer"), Args)
575       Возвращает true
579 Возвращает false
```

<a id="sym-203503"></a>

## FSlateQuerier::FindItemName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 582 · function

```
bool FSlateQuerier::FindItemName()
```

AST · строки 582–620

```
584 Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Generic", "control")
586 Если (!WidgetPath.IsValid())
588   Возвращает false
591 Если (// Is it a graph node? ItemIsGraphNode() || // Is it a search/filter field? ItemIsSearchBox() || // Is it a console input box? ItemIsConsoleInputBox() || // Is it a details panel property? ItemIsDetailsProperty() || // Is it a plugin in the plugins browser ? ItemIsPlugin() || // Is it a breadcrumb trail button? ItemIsBreadcrumbTrailButton() || // Is it an asset item? ItemIsAsset() || // Is it an Actor in Outliner, or an instance or component in the SubobjectInstanceEditor? ItemIsOutlinerActorOrSubobject() || // Is it one of the Details panel checkboxes that filter the detail properties viewed? ItemIsDetailPanelFilterCheckbox() || // Does the widget path end up in a Viewport? ItemIsInViewport() || // Is it a menu item? ItemIsMenuItem() || // Is it a button? ItemIsButton())
616   Возвращает true
619 Возвращает false
```

<a id="sym-203504"></a>

## FSlateQuerier::ItemIsInViewport

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 622 · function

```
bool FSlateQuerier::ItemIsInViewport()
```

AST · строки 622–655

```
624 Объявляет — TSharedPtr<SWidget> Viewport = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SViewport");
625 Если (Viewport.IsValid())
629   Объявляет — TSharedPtr<SWidget> WebBrowser = Viewport->GetParentWidget();
630   Если (WebBrowser.IsValid() && WebBrowser->GetType() == "SWebBrowserView")
632     Объявляет — TSharedPtr<SWidget> AssistantPane = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SAIAssistantWebBrowser");
633     Если (AssistantPane.IsValid())
635       Записывает в bIsInAssistantPanel значение true
636       Записывает в LastPickedWidget значение AssistantPane
637       Возвращает true
640   Иначе
643     Если (!SelectedActorName.IsEmpty())
645       Записывает в bIsObject значение true
646       Записывает в LastPickedWidget значение Viewport
647       Записывает в ItemName значение FText::FromString(SelectedActorName)
648       Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_SelectedActor", "actor")
649       Записывает в StructuredContext.ActorClass значение SelectedActorClass
650       Возвращает true
654 Возвращает false
```

<a id="sym-203505"></a>

## FSlateQuerier::ItemIsGraphNode

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 657 · function

```
bool FSlateQuerier::ItemIsGraphNode()
```

AST · строки 657–687

```
662 Объявляет — TSharedPtr<SGraphEditor> GraphEditor;
663 Цикл — for (int32 WidgetIndex = WidgetPath.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
665   Объявляет — const FArrangedWidget* ArrangedWidget = &WidgetPath.Widgets[WidgetIndex];
666   Объявляет — const TSharedRef<SWidget>& ThisWidget = ArrangedWidget->Widget;
667   Если (ThisWidget->GetType() == "SGraphEditor")
669     Цикл — for (int32 EditorDescendantIndex = WidgetIndex; EditorDescendantIndex < WidgetPath.Widgets.Num(); EditorDescendantIndex++)
671       Объявляет — const FArrangedWidget* DescendantArrangedWidget = &WidgetPath.Widgets[EditorDescendantIndex];
672       Объявляет — const TSharedRef<SWidget>& ThisDescendantWidget = DescendantArrangedWidget->Widget;
673       Если (ThisDescendantWidget->GetType() == "SGraphPanel" && (EditorDescendantIndex + 1 < WidgetPath.Widgets.Num()))
675         Объявляет — const FArrangedWidget* NodeArrangedWidget = &WidgetPath.Widgets[EditorDescendantIndex+1];
676         Объявляет — const TSharedRef<SWidget>& ThisNodeWidget = NodeArrangedWidget->Widget;
677         Объявляет — const TSharedPtr<SGraphNode> AsGraphNode = StaticCastSharedPtr<SGraphNode>(ThisNodeWidget.ToSharedPtr());
678         Записывает в LastPickedWidget значение ThisNodeWidget.ToSharedPtr()
679         Записывает в ItemName значение AsGraphNode->GetNodeObj()->GetNodeTitle(ENodeTitleType::MenuTitle)
680         Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_GraphNode", "graph node")
681         Возвращает true
686 Возвращает false
```

<a id="sym-203506"></a>

## FSlateQuerier::ItemIsSearchBox

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 689 · function

```
bool FSlateQuerier::ItemIsSearchBox()
```

AST · строки 689–720

```
691 Объявляет — static const TSet<FName> SearchBoxTypes = TSet<FName>({"SSearchBox", "SFilterSearchBox"});
692 Объявляет — TSharedPtr<SWidget> SearchBox = Utility::FindClosestWidgetPtrOfTypes(WidgetPath, SearchBoxTypes);
694 Если (SearchBox.IsValid())
696   Объявляет — FText HintText;
697   Если (SearchBox->GetType() == "SSearchBox")
699     Объявляет — TSharedPtr<SSearchBox> ThisSearchBoxCast = StaticCastSharedPtr<SSearchBox>(SearchBox);
700     Записывает в HintText значение ThisSearchBoxCast->GetHintText()
702   Иначе
704     Объявляет — TSharedPtr<SWidget> EditableText = Utility::FindChildWidgetOfType(SearchBox, "SEditableText");
705     Если (EditableText)
707       Объявляет — TSharedPtr<SEditableText> ThisEditableTextCast = StaticCastSharedPtr<SEditableText>(EditableText);
708       Записывает в HintText значение ThisEditableTextCast->GetHintText()
711   Записывает в ItemName значение FText::Format(LOCTEXT("SearchBoxFormat", "{0}"), (HintText.IsEmpty()) ? LOCTEXT("SearchBoxDefaultName", "default") : HintText)
713   Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_SearchBox", "search box")
714   Записывает в LastPickedWidget значение SearchBox
715   Записывает в bIsUIWidget значение true
716   Возвращает true
719 Возвращает false
```

<a id="sym-203507"></a>

## FSlateQuerier::ItemIsConsoleInputBox

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 722 · function

```
bool FSlateQuerier::ItemIsConsoleInputBox()
```

AST · строки 722–742

```
724 Объявляет — TSharedPtr<SWidget> ConsoleInputBox = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SConsoleInputBox");
725 Если (ConsoleInputBox.IsValid())
727   Объявляет — FText HintText;
728   Объявляет — TSharedPtr<SWidget> EditableText = Utility::FindChildWidgetOfType(ConsoleInputBox, "SMultiLineEditableTextBox");
729   Если (EditableText.IsValid())
731     Объявляет — TSharedPtr<SMultiLineEditableTextBox> ThisMultiLineEditableTextBoxCast = StaticCastSharedPtr<SMultiLineEditableTextBox>(EditableText);
732     Записывает в HintText значение ThisMultiLineEditableTextBoxCast->GetHintText()
734   Записывает в ItemName значение FText::Format(LOCTEXT("ConsoleInputBoxFormat", "{0}"), (HintText.IsEmpty() ? LOCTEXT("ConsoleInputBoxDefaultName","Console") : HintText))
736   Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_ConsoleInputBox", "input box")
737   Записывает в LastPickedWidget значение ConsoleInputBox
738   Записывает в bIsUIWidget значение true
739   Возвращает true
741 Возвращает false
```

<a id="sym-203508"></a>

## FSlateQuerier::ItemIsDetailsProperty

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 744 · function

```
bool FSlateQuerier::ItemIsDetailsProperty()
```

AST · строки 744–806

```
747 Объявляет — TSharedPtr<SWidget> PropertyRow = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SDetailSingleItemRow");
748 Если (PropertyRow.IsValid())
750   Объявляет — FText ChildText;
752   Записывает в LastPickedWidget значение PropertyRow
754   Объявляет — TSharedPtr<SWidget> PropertyNameWidget = Utility::FindChildWidgetOfType(PropertyRow, "SPropertyNameWidget");
755   Если (PropertyNameWidget.IsValid())
757     Записывает в ChildText значение Utility::FindChildWidgetWithText(PropertyNameWidget)
758     Если (!ChildText.IsEmpty())
760       Записывает в ItemName значение ChildText
761       Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Property", "setting")
764   Иначе
767     Записывает в ChildText значение Utility::FindChildWidgetWithText(PropertyRow)
768     Если (!ChildText.IsEmpty())
770       Записывает в ItemName значение ChildText
771       Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Property", "setting")
776   Если (PropertyRow->IsParentValid())
778     Объявляет — TSharedPtr<SWidget> ListPanel = PropertyRow->GetParentWidget();
779     Объявляет — TSharedRef<SWidget> PreviousDetailCategory = SNullWidget::NullWidget;
780     Цикл — for (int32 ChildIdx = 0; ChildIdx < ListPanel->GetChildren()->Num(); ChildIdx++)
782       Объявляет — TSharedRef<SWidget> ThisWidget = ListPanel->GetChildren()->GetChildAt(ChildIdx);
783       Если (ThisWidget == PropertyRow)
785         Выходит из ближайшего цикла или switch — break;
787       Если (ThisWidget->GetType() == "SDetailCategoryTableRow")
789         Записывает в PreviousDetailCategory значение ThisWidget
792     Если (PreviousDetailCategory->GetType() != "SNullWidgetContent")
794       Записывает в ChildText значение Utility::FindChildWidgetWithText(PreviousDetailCategory)
795       Если (!ChildText.IsEmpty())
797         Записывает в StructuredContext.CategoryName значение ChildText.ToString()
798         Записывает в ItemDescriptor значение FText::Format( LOCTEXT("ItemDescriptor_PropertyWithCategory", "setting in the {0} category"), ChildText)
803   Возвращает true
805 Возвращает false
```

<a id="sym-203509"></a>

## FSlateQuerier::ItemIsPlugin

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 808 · function

```
bool FSlateQuerier::ItemIsPlugin()
```

AST · строки 808–853

```
811 Объявляет — TSharedPtr<SWidget> PluginBrowser = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SPluginBrowser");
812 Если (PluginBrowser.IsValid())
814   Объявляет — FText ChildText;
815   Объявляет — TSharedPtr<SWidget> PluginCategoryTree = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SPluginCategoryTree");
816   Объявляет — TSharedPtr<SWidget> PluginTileList = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SPluginTileList");
817   Если (PluginCategoryTree.IsValid())
819     Записывает в LastPickedWidget значение PluginCategoryTree
820     Объявляет — TSharedPtr<SWidget> PluginCategory = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SPluginCategory");
821     Если (PluginCategory.IsValid())
823       Записывает в LastPickedWidget значение PluginCategory
824       Записывает в ChildText значение Utility::FindChildWidgetWithText(PluginCategory)
825       Если (!ChildText.IsEmpty())
827         Записывает в ItemName значение ChildText
828         Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_PluginCategory", "plugin category")
829         Записывает в bIsObject значение true
830         Возвращает true
834   Иначе
834     Если (PluginTileList.IsValid())
836       Записывает в LastPickedWidget значение PluginTileList
837       Объявляет — TSharedPtr<SWidget> PluginTile = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SPluginTile");
838       Если (PluginTile.IsValid())
840         Записывает в LastPickedWidget значение PluginTile
841         Записывает в ChildText значение Utility::FindChildWidgetWithText(PluginTile)
842         Если (!ChildText.IsEmpty())
844           Записывает в ItemName значение ChildText
845           Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_PluginTile", "plugin")
846           Записывает в bIsObject значение true
847           Возвращает true
852 Возвращает false
```

<a id="sym-203510"></a>

## FSlateQuerier::ItemIsBreadcrumbTrailButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 855 · function

```
bool FSlateQuerier::ItemIsBreadcrumbTrailButton()
```

AST · строки 855–869

```
857 Объявляет — TSharedPtr<SWidget> BreadcrumbTrail = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SBreadcrumbTrail<FNavigationCrumb>");
858 Объявляет — TSharedPtr<SWidget> BreadcrumbButton = BreadcrumbTrail ? Utility::FindClosestWidgetPtrOfType(WidgetPath, "SButton") : nullptr;
859 Объявляет — FText ChildText = Utility::FindChildWidgetWithText(BreadcrumbButton);
860 Если (!ChildText.IsEmpty())
862   Записывает в ItemName значение ChildText
863   Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Breadcrumb", "navigation breadcrumb")
864   Записывает в LastPickedWidget значение BreadcrumbButton
865   Записывает в bIsUIWidget значение true
866   Возвращает true
868 Возвращает false
```

<a id="sym-203511"></a>

## FSlateQuerier::ItemIsAsset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 871 · function

```
bool FSlateQuerier::ItemIsAsset()
```

AST · строки 871–927

```
873 Объявляет — FText ChildText;
876 Объявляет — TSharedPtr<SWidget> AssetTileItem = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SAssetTileItem");
877 Если (AssetTileItem.IsValid())
879   Объявляет — TSharedPtr<SWidget> AssetThumbnail = Utility::FindChildWidgetOfType(AssetTileItem, "SAssetThumbnail");
880   Если (AssetThumbnail.IsValid())
882     Записывает в ChildText значение Utility::FindChildWidgetWithText(AssetThumbnail)
883     Если (!ChildText.IsEmpty())
885       Объявляет — FFormatNamedArguments Args;
886       Вызывает Args.Add(TEXT("AssetType"), ChildText)
887       Записывает в ItemDescriptor значение FText::Format(LOCTEXT("ItemDescriptor_Asset", "{AssetType} asset"), Args)
890     Если (!CurrentToolTipText.IsEmpty())
893       Записывает в ItemName значение CurrentToolTipText
895     Записывает в LastPickedWidget значение AssetThumbnail
896     Записывает в bIsObject значение true
898   Иначе
900     Записывает в ChildText значение Utility::FindChildWidgetWithText(AssetTileItem)
901     Если (!ChildText.IsEmpty())
903       Записывает в ItemName значение ChildText
904       Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Folder", "asset folder")
905       Записывает в LastPickedWidget значение AssetTileItem
906       Записывает в bIsObject значение true
909   Возвращает true
913 Объявляет — TSharedPtr<SWidget> AssetTreeItem = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SAssetTreeItem");
914 Если (AssetTreeItem.IsValid())
916   Записывает в ChildText значение Utility::FindChildWidgetWithText(AssetTreeItem)
917   Если (!ChildText.IsEmpty())
919     Записывает в ItemName значение ChildText
920     Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Folder", "asset folder")
921     Записывает в LastPickedWidget значение AssetTreeItem
922     Записывает в bIsObject значение true
923     Возвращает true
926 Возвращает false
```

<a id="sym-203512"></a>

## FSlateQuerier::ItemIsOutlinerActorOrSubobject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 929 · function

```
bool FSlateQuerier::ItemIsOutlinerActorOrSubobject()
```

AST · строки 929–972

```
931 Объявляет — FText ChildText;
934 Объявляет — TSharedPtr<SWidget> Outliner = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SSceneOutliner");
935 Объявляет — TSharedPtr<SWidget> ActorTreeLabel = Outliner ? Utility::FindClosestWidgetPtrOfType(WidgetPath, "SActorTreeLabel") : nullptr;
936 Объявляет — TSharedPtr<SWidget> OutlinerRow = Outliner ? Utility::FindClosestWidgetPtrOfType(WidgetPath, "SSceneOutlinerTreeRow") : nullptr;
938 Если (!ActorTreeLabel.IsValid() && OutlinerRow.IsValid())
940   Записывает в ActorTreeLabel значение Utility::FindChildWidgetOfType(OutlinerRow, "SActorTreeLabel")
943 Если (ActorTreeLabel.IsValid())
945   Записывает в ChildText значение Utility::FindChildWidgetWithText(ActorTreeLabel)
946   Если (!ChildText.IsEmpty())
948     Записывает в ItemName значение ChildText
949     Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_OutlinerActor", "actor")
950     Записывает в LastPickedWidget значение ActorTreeLabel
951     Записывает в bIsObject значение true
952     Возвращает true
957 Объявляет — TSharedPtr<SWidget> SubobjectInstanceEditor = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SSubobjectInstanceEditor");
958 Объявляет — TSharedPtr<SWidget> SubObjectRow = SubobjectInstanceEditor ? Utility::FindClosestWidgetPtrOfType(WidgetPath, "SSubobject_RowWidget") : nullptr;
959 Объявляет — TSharedPtr<SWidget> NameWidget = SubObjectRow ? Utility::FindChildWidgetOfType(SubObjectRow, "SInlineEditableTextBlock") : nullptr;
961 Если (NameWidget.IsValid())
963   Записывает в ChildText значение Utility::FindChildWidgetWithText(NameWidget)
964   Записывает в ItemName значение ChildText
965   Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_SubobjectInstance", "instance")
966   Записывает в LastPickedWidget значение SubObjectRow
967   Записывает в bIsObject значение true
968   Возвращает true
971 Возвращает false
```

<a id="sym-203513"></a>

## FSlateQuerier::ItemIsDetailPanelFilterCheckbox

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 974 · function

```
bool FSlateQuerier::ItemIsDetailPanelFilterCheckbox()
```

AST · строки 974–993

```
976 Объявляет — TSharedPtr<SWidget> ActorDetails = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SActorDetails");
977 Если (!ActorDetails)
979   Возвращает false
982 Объявляет — TSharedPtr<SWidget> DetailsView = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SDetailsView");
983 Объявляет — TSharedPtr<SWidget> DetailsNameArea = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SDetailsNameArea");
984 Объявляет — TSharedPtr<SWidget> SubobjectInstanceEditor = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SSubobjectInstanceEditor");
985 Объявляет — TSharedPtr<SWidget> WrapBox = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SWrapBox");
986 Объявляет — TSharedPtr<SWidget> CheckBox = Utility::FindClosestWidgetPtrOfType(WidgetPath, "SCheckBox");
988 Если (!DetailsView && !DetailsNameArea && !SubobjectInstanceEditor && WrapBox && CheckBox)
990   Возвращает SetItemAsButton(CheckBox, LOCTEXT("ItemDescriptor_PropertyFilter", "property filter"))
992 Возвращает false
```

<a id="sym-203514"></a>

## FSlateQuerier::ItemIsMenuItem

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 995 · function

```
bool FSlateQuerier::ItemIsMenuItem()
```

AST · строки 995–1012

```
998 Объявляет — TSharedPtr<SWidget> MenuItemBlock = Utility::FindClosestMenuItem(WidgetPath);
999 Если (MenuItemBlock.IsValid())
1001   Объявляет — FText ChildText = Utility::FindChildWidgetWithText(MenuItemBlock);
1002   Если (!ChildText.IsEmpty())
1004     Записывает в ItemName значение ChildText
1005     Записывает в ItemDescriptor значение LOCTEXT("ItemDescriptor_Menu", "menu item")
1006     Записывает в LastPickedWidget значение MenuItemBlock
1007     Записывает в bIsUIWidget значение true
1008     Возвращает true
1011 Возвращает false
```

<a id="sym-203515"></a>

## FSlateQuerier::ItemIsButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 1014 · function

```
bool FSlateQuerier::ItemIsButton()
```

AST · строки 1014–1028

```
1016 Объявляет — static const TSet<FName> ToolbarButtonTypes = TSet<FName>({ "SToolBarButtonBlock", "SToolBarComboButtonBlock" });
1020 Объявляет — static const TSet<FName> SimpleButtonTypes = TSet<FName>({ "SButton", "SPrimaryButton", "SCheckBox" });
1026 Возвращает (ItemIsButtonType(ToolbarButtonTypes, LOCTEXT("ItemDescriptor_ToolbarButton", "toolbar button")) || ItemIsButtonType(SimpleButtonTypes, LOCTEXT("ItemDescriptor_Button", "button")))
```

<a id="sym-203516"></a>

## FSlateQuerier::ItemIsButtonType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 1030 · function

```
bool FSlateQuerier::ItemIsButtonType(const TSet<FName> ButtonWidgetTypes,FText InItemDescriptor)
```

AST · строки 1030–1048

```
1032 Объявляет — TSharedPtr<SWidget> Button = Utility::FindClosestWidgetPtrOfTypes(WidgetPath, ButtonWidgetTypes);
1035 Если (!Button.IsValid() && WidgetPath.GetLastWidget()->GetChildren()->Num() > 0)
1037   Цикл — for (int32 ChildIdx = 0; ChildIdx < WidgetPath.GetLastWidget()->GetChildren()->Num(); ChildIdx++)
1039     Объявляет — TSharedRef<SWidget> ThisWidget = WidgetPath.GetLastWidget()->GetChildren()->GetChildAt(ChildIdx);
1040     Если (ButtonWidgetTypes.Contains(ThisWidget->GetType()))
1042       Записывает в Button значение ThisWidget.ToSharedPtr()
1047 Возвращает Button.IsValid() && SetItemAsButton(Button, InItemDescriptor)
```

<a id="sym-203517"></a>

## FSlateQuerier::SetItemAsButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.cpp, строка 1050 · function

```
bool FSlateQuerier::SetItemAsButton(const TSharedPtr<SWidget> Button,FText InItemDescriptor)
```

AST · строки 1050–1070

```
1052 Объявляет — FText ChildText = Utility::FindChildWidgetWithText(Button);
1053 Если (!ChildText.IsEmpty() || !CurrentToolTipText.IsEmpty())
1055   Если (!ChildText.IsEmpty())
1057     Записывает в ItemName значение ChildText
1059   Иначе
1062     Записывает в ItemName значение CurrentToolTipText
1064   Записывает в ItemDescriptor значение InItemDescriptor
1065   Записывает в LastPickedWidget значение Button
1066   Записывает в bIsUIWidget значение true
1067   Возвращает true
1069 Возвращает false
```

<a id="sym-203518"></a>

## UE::AIAssistant::SlateQuerier::GetWidgetPathUnderCursor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 21 · prototype

```
FWidgetPath UE::AIAssistant::SlateQuerier::GetWidgetPathUnderCursor()
```

[Разбор связанной реализации](symbols-0204.md#sym-203491)

Комментарий исходника

```
Get the widget path under the cursor
```

<a id="sym-203519"></a>

## UE::AIAssistant::SlateQuerier::QueryAIAssistantAboutSlateWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 26 · prototype

```
void UE::AIAssistant::SlateQuerier::QueryAIAssistantAboutSlateWidget(const FWidgetPath & InWidgetPath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203492)

Комментарий исходника

```
Initiates an AI Assistant query to describe a Slate widget.
```

<a id="sym-203520"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::FSlateQuerier

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 78 · prototype

```
UE::AIAssistant::SlateQuerier::FSlateQuerier::FSlateQuerier(const FWidgetPath & InWidgetPath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203493)

<a id="sym-203521"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::GenerateAndSendQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 83 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::GenerateAndSendQuery()
```

[Разбор связанной реализации](symbols-0204.md#sym-203494)

Комментарий исходника

```
Inspects widget path, determines query parameters, and sends query to Assistant backend.
```

<a id="sym-203522"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::IsValid

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 88 · function

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::IsValid()
```

AST · строки 88–88

```
88 Возвращает !GeneratedQuery.IsEmpty()
```

<a id="sym-203523"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::IdentifyObjectOfQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 94 · prototype

```
void UE::AIAssistant::SlateQuerier::FSlateQuerier::IdentifyObjectOfQuery()
```

[Разбор связанной реализации](symbols-0204.md#sym-203495)

Комментарий исходника

```
Inspect widget path to determine query parameters.
```

<a id="sym-203524"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::GenerateQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 99 · prototype

```
void UE::AIAssistant::SlateQuerier::FSlateQuerier::GenerateQuery()
```

[Разбор связанной реализации](symbols-0204.md#sym-203496)

Комментарий исходника

```
Generate query and hidden instructions to Assistant.
```

<a id="sym-203525"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::GenerateStructuredContext

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 104 · prototype

```
void UE::AIAssistant::SlateQuerier::FSlateQuerier::GenerateStructuredContext()
```

[Разбор связанной реализации](symbols-0204.md#sym-203497)

Комментарий исходника

```
Generate context packet JSON to send to Assistant for additonal context clues.
```

<a id="sym-203526"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::SendQuery

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 109 · prototype

```
void UE::AIAssistant::SlateQuerier::FSlateQuerier::SendQuery()
```

[Разбор связанной реализации](symbols-0204.md#sym-203498)

Комментарий исходника

```
Send query off to Assistant backend API.
```

<a id="sym-203527"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::FindEditorName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 115 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::FindEditorName()
```

[Разбор связанной реализации](symbols-0204.md#sym-203499)

Комментарий исходника

```
Determine editor or window info from the widget path for purposes of querying the Assistant.
Return true if successful.
```

<a id="sym-203528"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::FindTabName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 121 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::FindTabName()
```

[Разбор связанной реализации](symbols-0204.md#sym-203500)

Комментарий исходника

```
Determine tab or panel info from the widget path for purposes of querying the Assistant.
Return true if successful.
```

<a id="sym-203529"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::IsInEditor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 126 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::IsInEditor()
```

[Разбор связанной реализации](symbols-0204.md#sym-203501)

Комментарий исходника

```
Return true and store information if widget path is in a level or asset editor.
```

<a id="sym-203530"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::IsInDrawer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 131 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::IsInDrawer()
```

[Разбор связанной реализации](symbols-0204.md#sym-203502)

Комментарий исходника

```
Return true and store information if widget path is in a drawer overlay.
```

<a id="sym-203531"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::FindItemName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 137 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::FindItemName()
```

[Разбор связанной реализации](symbols-0204.md#sym-203503)

Комментарий исходника

```
Determine what type of widget the widget path is on for purposes of querying the Assistant.
Return true if successful.
```

<a id="sym-203532"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsInViewport

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 142 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsInViewport()
```

[Разбор связанной реализации](symbols-0204.md#sym-203504)

Комментарий исходника

```
Return true and store information if widget path is in a viewport.
```

<a id="sym-203533"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsGraphNode

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 147 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsGraphNode()
```

[Разбор связанной реализации](symbols-0204.md#sym-203505)

Комментарий исходника

```
Return true and store information if widget path is in a graph node.
```

<a id="sym-203534"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsSearchBox

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 152 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsSearchBox()
```

[Разбор связанной реализации](symbols-0204.md#sym-203506)

Комментарий исходника

```
Return true and store information if widget path is in a search box.
```

<a id="sym-203535"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsConsoleInputBox

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 157 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsConsoleInputBox()
```

[Разбор связанной реализации](symbols-0204.md#sym-203507)

Комментарий исходника

```
Return true and store information if widget path is in a console input box.
```

<a id="sym-203536"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsDetailsProperty

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 162 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsDetailsProperty()
```

[Разбор связанной реализации](symbols-0204.md#sym-203508)

Комментарий исходника

```
Return true and store information if widget path is in a Details panel property.
```

<a id="sym-203537"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsPlugin

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 167 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsPlugin()
```

[Разбор связанной реализации](symbols-0204.md#sym-203509)

Комментарий исходника

```
Return true and store information if widget path is in a plugin in Plugins browser.
```

<a id="sym-203538"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsBreadcrumbTrailButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 172 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsBreadcrumbTrailButton()
```

[Разбор связанной реализации](symbols-0204.md#sym-203510)

Комментарий исходника

```
Return true and store information if widget path is on a navigation breadcrumb trail button.
```

<a id="sym-203539"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsAsset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 177 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsAsset()
```

[Разбор связанной реализации](symbols-0204.md#sym-203511)

Комментарий исходника

```
Return true and store information if widget path is on an asset in Content Browser.
```

<a id="sym-203540"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsOutlinerActorOrSubobject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 183 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsOutlinerActorOrSubobject()
```

[Разбор связанной реализации](symbols-0204.md#sym-203512)

Комментарий исходника

```
Return true and store information if widget path is on an Actor in the Outliner panel, or on an
instance or component in the SubobjectInstanceEditor.
```

<a id="sym-203541"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsDetailPanelFilterCheckbox

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 188 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsDetailPanelFilterCheckbox()
```

[Разбор связанной реализации](symbols-0204.md#sym-203513)

Комментарий исходника

```
Return true and store information if widget path is on a Details panel filter checkbox.
```

<a id="sym-203542"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsMenuItem

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 193 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsMenuItem()
```

[Разбор связанной реализации](symbols-0204.md#sym-203514)

Комментарий исходника

```
Return true and store information if widget path is on a menu item.
```

<a id="sym-203543"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 198 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsButton()
```

[Разбор связанной реализации](symbols-0204.md#sym-203515)

Комментарий исходника

```
Return true and store information if widget path is on a button.
```

<a id="sym-203544"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsButtonType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 204 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::ItemIsButtonType(const TSet<FName> InButtonWidgetTypes,FText InItemDescriptor)
```

[Разбор связанной реализации](symbols-0204.md#sym-203516)

Комментарий исходника

```
Helper method for ItemIsButton
Return true and store information if widget path is on a button.
```

<a id="sym-203545"></a>

## UE::AIAssistant::SlateQuerier::FSlateQuerier::SetItemAsButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerier.h, строка 210 · prototype

```
bool UE::AIAssistant::SlateQuerier::FSlateQuerier::SetItemAsButton(const TSharedPtr<SWidget> Button,FText InItemDescriptor)
```

[Разбор связанной реализации](symbols-0204.md#sym-203517)

Комментарий исходника

```
Helper method for buttons.  Returns true if method was able to successfully infer a name for the
button.
```

<a id="sym-203546"></a>

## Utility::CleanExtraWhiteSpaceFromString

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.cpp, строка 13 · function

```
FString Utility::CleanExtraWhiteSpaceFromString(const FString & InString)
```

AST · строки 13–28

```
15 Объявляет — FString CleanString = "";
16 Объявляет — static const FRegexPattern WhiteSpacePattern(TEXT("(\\S+)"));
17 Объявляет — FRegexMatcher Matcher(WhiteSpacePattern, InString);
18 Цикл с условием — while (Matcher.FindNext())
20   Если (!CleanString.IsEmpty())
22     Обновляет CleanString операцией += с " "
24   Обновляет CleanString операцией += с Matcher.GetCaptureGroup(1)
27 Возвращает MoveTemp(CleanString)
```

<a id="sym-203547"></a>

## Utility::GetWidgetText

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.cpp, строка 30 · function

```
FText Utility::GetWidgetText(const TSharedRef<SWidget> InWidget)
```

AST · строки 30–57

```
32 Объявляет — FText OutText;
34 Объявляет — const FRegexPattern AlphaPattern(TEXT("[A-Za-z]+"));
35 Объявляет — FText WidgetText;
37 Если (InWidget->GetType() == "STextBlock")
39   Объявляет — TSharedRef<STextBlock> TextBlock = StaticCastSharedRef<STextBlock>(InWidget);
40   Записывает в WidgetText значение TextBlock->GetText()
42 Иначе
42   Если (InWidget->GetType() == "SRichTextBlock")
44     Объявляет — TSharedRef<SRichTextBlock> TextBlock = StaticCastSharedRef<SRichTextBlock>(InWidget);
45     Записывает в WidgetText значение TextBlock->GetText()
47 Если (!WidgetText.IsEmpty())
49   Объявляет — FRegexMatcher AlphaMatcher(AlphaPattern, WidgetText.ToString());
50   Если (AlphaMatcher.FindNext())
52     Записывает в OutText значение WidgetText
56 Возвращает OutText
```

<a id="sym-203548"></a>

## Utility::FindTextUnderCursor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.cpp, строка 59 · function

```
FText Utility::FindTextUnderCursor(const FWidgetPath & InWidgetPath)
```

AST · строки 59–62

```
61 Возвращает InWidgetPath.IsValid() ? Utility::GetWidgetText(InWidgetPath.GetLastWidget()) : FText()
```

<a id="sym-203549"></a>

## Utility::FindChildWidgetWithText

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.cpp, строка 64 · function

```
FText Utility::FindChildWidgetWithText(const TSharedPtr<SWidget> InWidget)
```

AST · строки 64–87

```
66 Если (InWidget.IsValid())
68   Объявляет — FText WidgetText = Utility::GetWidgetText(InWidget.ToSharedRef());
69   Если (!WidgetText.IsEmpty())
71     Возвращает WidgetText
75   Цикл — for (int32 ChildIdx = 0; ChildIdx < InWidget->GetChildren()->Num(); ChildIdx++)
77     Объявляет — TSharedRef<SWidget> ThisWidget = InWidget->GetChildren()->GetChildAt(ChildIdx);
78     Объявляет — const FText ChildText = Utility::FindChildWidgetWithText(ThisWidget.ToSharedPtr());
79     Если (!ChildText.IsEmpty())
81       Возвращает ChildText
86 Возвращает FText()
```

<a id="sym-203550"></a>

## Utility::FindCurrentToolTipText

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.cpp, строка 89 · function

```
FText Utility::FindCurrentToolTipText()
```

AST · строки 89–101

```
91 Перебор — for (const TArray<TSharedRef<SWindow>> AllWindows = FSlateApplication::Get().GetTopLevelWindows(); const TSharedRef<SWindow>& ThisWindow : AllWindows)
94   Если (ThisWindow->GetType() == EWindowType::ToolTip && ThisWindow->IsVisible())
96     Возвращает Utility::FindChildWidgetWithText(ThisWindow)
100 Возвращает FText()
```

<a id="sym-203551"></a>

## UE::AIAssistant::SlateQuerier::Utility::CleanExtraWhiteSpaceFromString

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.h, строка 15 · prototype

```
FString UE::AIAssistant::SlateQuerier::Utility::CleanExtraWhiteSpaceFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0204.md#sym-203546)

Комментарий исходника

```
Return copy of InString cleaned of redundant whitespace.
```

<a id="sym-203552"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindTextUnderCursor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.h, строка 20 · prototype

```
FText UE::AIAssistant::SlateQuerier::Utility::FindTextUnderCursor(const FWidgetPath & InWidgetPath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203548)

Комментарий исходника

```
Look for text in widget under cursor and return it.  Return empty FText if not found.
```

<a id="sym-203553"></a>

## UE::AIAssistant::SlateQuerier::Utility::GetWidgetText

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.h, строка 25 · prototype

```
FText UE::AIAssistant::SlateQuerier::Utility::GetWidgetText(const TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0204.md#sym-203547)

Комментарий исходника

```
Return text from InWidget if it is a text item.  Return empty FText if not found.
```

<a id="sym-203554"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindChildWidgetWithText

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.h, строка 31 · prototype

```
FText UE::AIAssistant::SlateQuerier::Utility::FindChildWidgetWithText(const TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0204.md#sym-203549)

Комментарий исходника

```
Search children of InWidget and return text from first one found with alphabetic text.
Return empty FText if not found.
```

<a id="sym-203555"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindCurrentToolTipText

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtils.h, строка 36 · prototype

```
FText UE::AIAssistant::SlateQuerier::Utility::FindCurrentToolTipText()
```

[Разбор связанной реализации](symbols-0204.md#sym-203550)

Комментарий исходника

```
Return first active tooltip text found.  Return empty FText if not found.
```

<a id="sym-203556"></a>

## Utility::FindClosestWidgetPtrOfTypes

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 7 · function

```
TSharedPtr<SWidget> Utility::FindClosestWidgetPtrOfTypes(const FWidgetPath & InWidgetPath,const TSet<FName> InWidgetTypes)
```

AST · строки 7–21

```
9 Объявляет — TSharedPtr<SWidget> ClosestWidget;
10 Цикл — for (int32 WidgetIndex = InWidgetPath.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
12   Объявляет — const FArrangedWidget* ArrangedWidget = &InWidgetPath.Widgets[WidgetIndex];
13   Объявляет — const TSharedRef<SWidget>& ThisWidget = ArrangedWidget->Widget;
14   Если (InWidgetTypes.Contains(ThisWidget->GetType()))
16     Записывает в ClosestWidget значение ThisWidget.ToSharedPtr()
17     Выходит из ближайшего цикла или switch — break;
20 Возвращает ClosestWidget
```

<a id="sym-203557"></a>

## Utility::FindClosestWidgetPtrOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 23 · function

```
TSharedPtr<SWidget> Utility::FindClosestWidgetPtrOfType(const FWidgetPath & InWidgetPath,const FName & InWidgetType)
```

AST · строки 23–27

```
25 Объявляет — const TSet<FName> WidgetTypes = TSet<FName>({InWidgetType});
26 Возвращает Utility::FindClosestWidgetPtrOfTypes(InWidgetPath, WidgetTypes)
```

<a id="sym-203558"></a>

## Utility::FindClosestWidgetPtrOfSortedTypes

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 29 · function

```
TSharedPtr<SWidget> Utility::FindClosestWidgetPtrOfSortedTypes(const FWidgetPath & InWidgetPath,const TConstArrayView<FName> & InWidgetTypes)
```

AST · строки 29–42

```
32 Перебор — for (FName WidgetType : InWidgetTypes)
34   Объявляет — TSharedPtr<SWidget> ClosestWidget = Utility::FindClosestWidgetPtrOfType(InWidgetPath, WidgetType);
35   Если (ClosestWidget.IsValid())
37     Возвращает ClosestWidget
41 Возвращает nullptr
```

<a id="sym-203559"></a>

## Utility::FindFirstWidgetPtrOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 44 · function

```
TSharedPtr<SWidget> Utility::FindFirstWidgetPtrOfType(const FWidgetPath & InWidgetPath,const FName & InWidgetType)
```

AST · строки 44–58

```
46 Объявляет — TSharedPtr<SWidget> FirstWidget;
47 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < InWidgetPath.Widgets.Num(); WidgetIndex++)
49   Объявляет — const FArrangedWidget* ArrangedWidget = &InWidgetPath.Widgets[WidgetIndex];
50   Объявляет — const TSharedRef<SWidget>& ThisWidget = ArrangedWidget->Widget;
51   Если (ThisWidget->GetType() == InWidgetType)
53     Записывает в FirstWidget значение ThisWidget.ToSharedPtr()
54     Выходит из ближайшего цикла или switch — break;
57 Возвращает FirstWidget
```

<a id="sym-203560"></a>

## Utility::FindChildWidgetsOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 60 · function

```
void Utility::FindChildWidgetsOfType(TArray<TSharedRef<SWidget>> & OutWidgets,TSharedPtr<SWidget> InWidget,const FName & InWidgetType)
```

AST · строки 60–74

```
62 Если (InWidget.IsValid())
64   Цикл — for (int32 ChildIdx = 0; ChildIdx < InWidget->GetChildren()->Num(); ChildIdx++)
66     Объявляет — TSharedRef<SWidget> ThisWidget = InWidget->GetChildren()->GetChildAt(ChildIdx);
67     Если (ThisWidget->GetType() == InWidgetType)
69       Вызывает OutWidgets.Add(ThisWidget)
71     Вызывает Utility::FindChildWidgetsOfType(OutWidgets, ThisWidget.ToSharedPtr(), InWidgetType)
```

<a id="sym-203561"></a>

## Utility::FindChildWidgetOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 78 · function

```
TSharedPtr<SWidget> Utility::FindChildWidgetOfType(const TSharedPtr<SWidget> InWidget,const FName & InWidgetType)
```

AST · строки 78–100

```
80 Если (InWidget.IsValid())
82   Цикл — for (int32 ChildIdx = 0; ChildIdx < InWidget->GetChildren()->Num(); ChildIdx++)
84     Объявляет — TSharedRef<SWidget> ThisWidget = InWidget->GetChildren()->GetChildAt(ChildIdx);
85     Если (ThisWidget->GetType() == InWidgetType)
87       Возвращает ThisWidget.ToSharedPtr()
89     Иначе
91       Объявляет — TSharedPtr<SWidget> ChildWidget = Utility::FindChildWidgetOfType(ThisWidget.ToSharedPtr(), InWidgetType);
92       Если (ChildWidget.IsValid() && ChildWidget->GetType() == InWidgetType)
94         Возвращает ChildWidget
99 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-203562"></a>

## Utility::FindClosestMenuItem

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.cpp, строка 102 · function

```
TSharedPtr<SWidget> Utility::FindClosestMenuItem(const FWidgetPath & WidgetPath)
```

AST · строки 102–133

```
104 Объявляет — TSharedPtr<SWidget> MenuItemBlock;
105 Если (WidgetPath.IsValid())
108   Объявляет — static const TStaticArray<FName, 2> MenuTypes = {"SMenuEntryBlock", "SWidgetBlock"};
109   Записывает в MenuItemBlock значение Utility::FindClosestWidgetPtrOfSortedTypes(WidgetPath, MenuTypes)
112   Если (!MenuItemBlock.IsValid())
114     Если (WidgetPath.GetLastWidget()->GetChildren()->Num() > 0)
116       Цикл — for (int32 ChildIdx = 0; ChildIdx < WidgetPath.GetLastWidget()->GetChildren()->Num(); ChildIdx++)
118         Объявляет — TSharedRef<SWidget> ThisWidget = WidgetPath.GetLastWidget()->GetChildren()->GetChildAt(ChildIdx);
119         Перебор — for (FName MenuType : MenuTypes)
121           Если (ThisWidget->GetType() == MenuType)
123             Записывает в MenuItemBlock значение ThisWidget.ToSharedPtr()
124             Выходит из ближайшего цикла или switch — break;
132 Возвращает MenuItemBlock
```

<a id="sym-203563"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindClosestWidgetPtrOfTypes

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 14 · prototype

```
TSharedPtr<SWidget> UE::AIAssistant::SlateQuerier::Utility::FindClosestWidgetPtrOfTypes(const FWidgetPath & InWidgetPath,const TSet<FName> InWidgetTypes)
```

[Разбор связанной реализации](symbols-0204.md#sym-203556)

Комментарий исходника

```
Search backwards from end of InWidgetPath and return first widget that matches any type in WidgetTypes.
Return null ptr if not found.
```

<a id="sym-203564"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindClosestWidgetPtrOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 20 · prototype

```
TSharedPtr<SWidget> UE::AIAssistant::SlateQuerier::Utility::FindClosestWidgetPtrOfType(const FWidgetPath & InWidgetPath,const FName & InWidgetType)
```

[Разбор связанной реализации](symbols-0204.md#sym-203557)

Комментарий исходника

```
Search backwards from end of InWidgetPath and return first widget that matches WidgetType.
Return null ptr if not found.
```

<a id="sym-203565"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindClosestWidgetPtrOfSortedTypes

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 27 · prototype

```
TSharedPtr<SWidget> UE::AIAssistant::SlateQuerier::Utility::FindClosestWidgetPtrOfSortedTypes(const FWidgetPath & InWidgetPath,const TConstArrayView<FName> & InWidgetTypes)
```

[Разбор связанной реализации](symbols-0204.md#sym-203558)

Комментарий исходника

```
Search backwards from end of InWidgetPath and return first widget that matches a type in WidgetTypes,
testing each type in order.
Return null ptr if not found.
```

<a id="sym-203566"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindFirstWidgetPtrOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 34 · prototype

```
TSharedPtr<SWidget> UE::AIAssistant::SlateQuerier::Utility::FindFirstWidgetPtrOfType(const FWidgetPath & InWidgetPath,const FName & InWidgetType)
```

[Разбор связанной реализации](symbols-0204.md#sym-203559)

Комментарий исходника

```
Search forward from start of InWidgetPath and return first widget that matches WidgetType.
Return null ptr if not found.
```

<a id="sym-203567"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindChildWidgetsOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 39 · prototype

```
void UE::AIAssistant::SlateQuerier::Utility::FindChildWidgetsOfType(TArray<TSharedRef<SWidget>> & OutWidgets,TSharedPtr<SWidget> InWidget,const FName & InWidgetType)
```

[Разбор связанной реализации](symbols-0204.md#sym-203560)

Комментарий исходника

```
Search children of InWidget for any widgets that match InWidgetType; return all found widgets in OutWidgets.
```

<a id="sym-203568"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindChildWidgetOfType

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 45 · prototype

```
TSharedPtr<SWidget> UE::AIAssistant::SlateQuerier::Utility::FindChildWidgetOfType(const TSharedPtr<SWidget> InWidget,const FName & InWidgetType)
```

[Разбор связанной реализации](symbols-0204.md#sym-203561)

Комментарий исходника

```
Search children of InWidget and return first widget that matches InWidgetType.
Return null ptr if not found.
```

<a id="sym-203569"></a>

## UE::AIAssistant::SlateQuerier::Utility::FindClosestMenuItem

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSlateQuerierUtilsTypeSearch.h, строка 51 · prototype

```
TSharedPtr<SWidget> UE::AIAssistant::SlateQuerier::Utility::FindClosestMenuItem(const FWidgetPath & InWidgetPath)
```

[Разбор связанной реализации](symbols-0204.md#sym-203562)

Комментарий исходника

```
Search backwards from end of InWidgetPath and return first menu item type widget found.
Return null ptr if not found.
```

<a id="sym-203570"></a>

## FAIAssistantStyle::Initialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.cpp, строка 24 · function

```
void FAIAssistantStyle::Initialize()
```

AST · строки 24–31

```
26 Если (!StyleInstance.IsValid())
28   Записывает в StyleInstance значение Create()
29   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-203571"></a>

## FAIAssistantStyle::Shutdown

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.cpp, строка 34 · function

```
void FAIAssistantStyle::Shutdown()
```

AST · строки 34–39

```
36 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
37 Вызывает ensure(StyleInstance.IsUnique())
38 Вызывает StyleInstance.Reset()
```

<a id="sym-203572"></a>

## FAIAssistantStyle::GetStyleSetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.cpp, строка 42 · function

```
FName FAIAssistantStyle::GetStyleSetName()
```

AST · строки 42–46

```
44 Объявляет — static FName StyleSetName(TEXT("AIAssistantStyle"));
45 Возвращает StyleSetName
```

<a id="sym-203573"></a>

## FAIAssistantStyle::Create

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.cpp, строка 49 · function

```
TSharedRef<FSlateStyleSet> FAIAssistantStyle::Create()
```

AST · строки 49–58

```
51 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShareable(new FSlateStyleSet("AIAssistantStyle"));
52 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir() / TEXT("Resources") / TEXT("Icons"))
54 Вызывает Style->Set("AIAssistant.OpenPluginWindow", new IMAGE_BRUSH_SVG(TEXT("AIAssistant"), Icon16x16))
55 Вызывает Style->Set("AIAssistant.Copy", new IMAGE_BRUSH_SVG(TEXT("Copy"), Icon18x18))
57 Возвращает Style
```

<a id="sym-203574"></a>

## FAIAssistantStyle::ReloadTextures

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.cpp, строка 61 · function

```
void FAIAssistantStyle::ReloadTextures()
```

AST · строки 61–67

```
63 Если (FSlateApplication::IsInitialized())
65   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-203575"></a>

## FAIAssistantStyle::Get

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.cpp, строка 70 · function

```
const ISlateStyle & FAIAssistantStyle::Get()
```

Границы Ctags · строки 70–73

```
72 Возвращает *StyleInstance
```

<a id="sym-203576"></a>

## FAIAssistantStyle::Initialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.h, строка 20 · prototype

```
void FAIAssistantStyle::Initialize()
```

[Разбор связанной реализации](symbols-0204.md#sym-203570)

<a id="sym-203577"></a>

## FAIAssistantStyle::Shutdown

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.h, строка 21 · prototype

```
void FAIAssistantStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0204.md#sym-203571)

<a id="sym-203578"></a>

## FAIAssistantStyle::ReloadTextures

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.h, строка 23 · prototype

```
void FAIAssistantStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0204.md#sym-203574)

<a id="sym-203579"></a>

## FAIAssistantStyle::Get

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.h, строка 25 · prototype

```
const ISlateStyle & FAIAssistantStyle::Get()
```

[Разбор связанной реализации](symbols-0204.md#sym-203575)

<a id="sym-203580"></a>

## FAIAssistantStyle::GetStyleSetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.h, строка 27 · prototype

```
FName FAIAssistantStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0204.md#sym-203572)

<a id="sym-203581"></a>

## FAIAssistantStyle::Create

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantStyle.h, строка 33 · prototype

```
TSharedRef<class FSlateStyleSet> FAIAssistantStyle::Create()
```

[Разбор связанной реализации](symbols-0204.md#sym-203573)

<a id="sym-203582"></a>

## UAIAssistantSubsystem::Get

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 27 · function

```
TValueOrError<TObjectPtr<UAIAssistantSubsystem>,FString> UAIAssistantSubsystem::Get(const FString & WarningMessage)
```

AST · строки 27–54

```
31 Объявляет — auto MaybeWarnOnError = [&WarningMessage](const FString& ErrorMessage) { if (!WarningMessage.IsEmpty()) { UE_LOGF(LogAIAssistant, Warning, "%ls: %ls", *WarningMessage, *ErrorMessage); } return MakeError(ErrorMessage); };
40 Если (!GEditor)
42   Возвращает MaybeWarnOnError(TEXT("Editor is not available"))
45 Объявляет — TObjectPtr<UAIAssistantSubsystem> AssistantSubsystem( GEditor->GetEditorSubsystem<UAIAssistantSubsystem>());
48 Если (!AssistantSubsystem)
50   Возвращает MaybeWarnOnError(TEXT("AI Assistant subsystem is not available"))
53 Возвращает MakeValue(AssistantSubsystem)
```

<a id="sym-203583"></a>

## UAIAssistantSubsystem::Get::__anonfce0fbc70102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 32 · function

```
UAIAssistantSubsystem::Get::__anonfce0fbc70102(const FString& ErrorMessage)
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — [&WarningMessage]
33 Если (!WarningMessage.IsEmpty())
35   Вызывает UE_LOGF(LogAIAssistant, Warning, "%ls: %ls", *WarningMessage, *ErrorMessage)
37 Возвращает MakeError(ErrorMessage)
```

<a id="sym-203584"></a>

## UAIAssistantSubsystem::GetAIAssistantModule

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 56 · function

```
FAIAssistantModule & UAIAssistantSubsystem::GetAIAssistantModule()
```

Границы Ctags · строки 56–59

```
58 Возвращает FModuleManager::LoadModuleChecked<FAIAssistantModule>(UE_PLUGIN_NAME)
```

<a id="sym-203585"></a>

## UAIAssistantSubsystem::GetAIAssistantWebBrowserWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 62 · function

```
TSharedPtr<SAIAssistantWebBrowser> UAIAssistantSubsystem::GetAIAssistantWebBrowserWidget()
```

AST · строки 62–67

```
64 Объявляет — auto AIAssistantWebBrowserWidget = GetAIAssistantModule().GetAIAssistantWebBrowserWidget();
65 Вызывает check(AIAssistantWebBrowserWidget.IsValid())
66 Возвращает AIAssistantWebBrowserWidget
```

<a id="sym-203586"></a>

## UAIAssistantSubsystem::Initialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 73 · function

```
void UAIAssistantSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 73–77

```
75 Вызывает Super::Initialize(Collection)
76 Вызывает UToolsetRegistry::RegisterToolsetClass(UAIAssistantToolset::StaticClass())
```

<a id="sym-203587"></a>

## UAIAssistantSubsystem::Deinitialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 79 · function

```
void UAIAssistantSubsystem::Deinitialize()
```

AST · строки 79–83

```
81 Вызывает UToolsetRegistry::UnregisterToolsetClass(UAIAssistantToolset::StaticClass())
82 Вызывает Super::Deinitialize()
```

<a id="sym-203588"></a>

## UAIAssistantSubsystem::ShowContextMenuViaJavaScript

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.cpp, строка 85 · function

```
void UAIAssistantSubsystem::ShowContextMenuViaJavaScript(const FString & SelectedString,const int32 ClientX,const int32 ClientY) const
```

AST · строки 85–88

```
87 Вызывает GetAIAssistantModule().ShowContextMenu(SelectedString, FVector2f(ClientX, ClientY))
```

<a id="sym-203589"></a>

## UAIAssistantSubsystem::Initialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.h, строка 29 · prototype

```
void UAIAssistantSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0204.md#sym-203586)

Комментарий исходника

```
UEditorSubsystem interface
```

<a id="sym-203590"></a>

## UAIAssistantSubsystem::Deinitialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.h, строка 30 · prototype

```
void UAIAssistantSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0204.md#sym-203587)

<a id="sym-203591"></a>

## UAIAssistantSubsystem::ShowContextMenuViaJavaScript

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.h, строка 38 · prototype

```
void UAIAssistantSubsystem::ShowContextMenuViaJavaScript(const FString & SelectedString,const int32 ClientX,const int32 ClientY) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203588)

Комментарий исходника

```
See NOTE_JAVASCRIPT_CPP_FUNCTIONS in C++ code for how to call this from JavaScript.
```

<a id="sym-203592"></a>

## UAIAssistantSubsystem::Get

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.h, строка 43 · prototype

```
TValueOrError<TObjectPtr<UAIAssistantSubsystem>,FString> UAIAssistantSubsystem::Get(const FString & WarningMessage=FString ())
```

[Разбор связанной реализации](symbols-0204.md#sym-203582)

Комментарий исходника

```
Get the assistant subsystem.  Optionally log a warning if passed a non-empty string (the warning
message will start with the passed-in string).
```

<a id="sym-203593"></a>

## UAIAssistantSubsystem::GetAIAssistantModule

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.h, строка 46 · prototype

```
FAIAssistantModule & UAIAssistantSubsystem::GetAIAssistantModule()
```

[Разбор связанной реализации](symbols-0204.md#sym-203584)

Комментарий исходника

```
Get the assistant module.
```

<a id="sym-203594"></a>

## UAIAssistantSubsystem::GetAIAssistantWebBrowserWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantSubsystem.h, строка 48 · prototype

```
TSharedPtr<SAIAssistantWebBrowser> UAIAssistantSubsystem::GetAIAssistantWebBrowserWidget()
```

[Разбор связанной реализации](symbols-0204.md#sym-203585)

Комментарий исходника

```
Get the assistant web browser.
```

<a id="sym-203595"></a>

## UE::AIAssistant::CreateUserMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTextMessage.cpp, строка 11 · function

```
FAddMessageToConversationOptions UE::AIAssistant::CreateUserMessage(const FString & VisiblePrompt,const FString & HiddenContext)
```

AST · строки 11–34

```
14 Объявляет — FAddMessageToConversationOptions Options;
15 Объявляет — auto& Message = Options.Message;
16 Записывает в Message.MessageRole значение EMessageRole::User
17 Объявляет — auto& MessageContent = Message.MessageContent;
18 Перебор — for (const auto& PromptAndVisible : { TPair<const FString&, bool>(VisiblePrompt, true), TPair<const FString&, bool>(HiddenContext, false), })
23   Объявляет — const auto& Prompt = PromptAndVisible.Key;
24   Объявляет — bool bVisible = PromptAndVisible.Value;
25   Если (Prompt.IsEmpty())
25     Переходит к следующей итерации — continue;
27   Объявляет — auto& MessageContentItem = MessageContent.Emplace_GetRef();
28   Записывает в MessageContentItem.bVisibleToUser значение bVisible
29   Записывает в MessageContentItem.ContentType значение EMessageContentType::Text
30   Вызывает MessageContentItem.Content.Emplace<FTextMessageContent>()
31   Записывает в MessageContentItem.Content.Get<FTextMessageContent>().Text значение Prompt
33 Возвращает MoveTemp(Options)
```

<a id="sym-203596"></a>

## UE::AIAssistant::CreateUserMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTextMessage.h, строка 12 · prototype

```
FAddMessageToConversationOptions UE::AIAssistant::CreateUserMessage(const FString & VisiblePrompt,const FString & HiddenContext)
```

[Разбор связанной реализации](symbols-0204.md#sym-203595)

Комментарий исходника

```
Create a user message from visible and hidden prompt.
```

<a id="sym-203597"></a>

## UE::AIAssistant::CreateToolResponseMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantToolResponse.cpp, строка 15 · function

```
FAddMessageToConversationOptions UE::AIAssistant::CreateToolResponseMessage(const FString & ToolName,const FString & ToolCallId,const TValueOrError<FString,FString> & ToolResult)
```

AST · строки 15–44

```
21 Объявляет — FAddMessageToConversationOptions Options;
22 Объявляет — auto& ResponseMessage = Options.Message;
23 Записывает в ResponseMessage.MessageRole значение EMessageRole::User
24 Объявляет — auto& MessageContent = Options.Message.MessageContent.Emplace_GetRef();
25 Записывает в MessageContent.bVisibleToUser значение false
26 Записывает в MessageContent.ContentType значение EMessageContentType::ToolResponse
27 Вызывает MessageContent.Content.Emplace<FToolResponseContent>()
28 Объявляет — auto& ToolResponse = MessageContent.Content.Get<FToolResponseContent>();
29 Записывает в ToolResponse.Name значение ToolName
30 Записывает в ToolResponse.ToolCallId значение ToolCallId
31 Вызывает ToolResponse.Success.Emplace(ToolResult.HasValue())
32 Если (*ToolResponse.Success)
34   Записывает в ToolResponse.ResponseRawJson значение ToolResult.GetValue()
36 Иначе
40   Записывает в ToolResponse.ResponseRawJson значение TEXT("{}")
41   Записывает в ToolResponse.ErrorMessage значение ToolResult.GetError()
43 Возвращает Options
```

<a id="sym-203598"></a>

## UE::AIAssistant::CreateToolResponseMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantToolResponse.h, строка 13 · prototype

```
FAddMessageToConversationOptions UE::AIAssistant::CreateToolResponseMessage(const FString & ToolName,const FString & ToolCallId,const TValueOrError<FString,FString> & ToolResult)
```

[Разбор связанной реализации](symbols-0204.md#sym-203597)

Комментарий исходника

```
Create a tool response message content.
```

<a id="sym-203599"></a>

## UAIAssistantToolset::GetProjectContext

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantToolset.cpp, строка 25 · function

```
FAIAssistantContext UAIAssistantToolset::GetProjectContext()
```

AST · строки 25–52

```
27 Объявляет — FAIAssistantContext CombinedContext;
29 Объявляет — TArray<FString> EngineTips({ TEXT("Folder paths always need to end in /"), TEXT("100 units is 1 meter"), TEXT("Screen space coordinates are normalized coordinates where 0, 0 is the upper left corner " "and 1, 1 is the lower right corner."), TEXT("Colors with a max of 1 are LDR. No max means HDR."), TEXT("If you aren't sure what the user is referring to, try to see what they have selected."), TEXT("Class refPath is the full soft class path e.g. /Script/Engine.Actor."), });
39 Записывает в CombinedContext.UnrealContext значение FString::Join(EngineTips, TEXT("\n"))
41 Объявляет — const UAIAssistantContextProject* ProjectSettings = GetDefault<UAIAssistantContextProject>();
42 Если (ProjectSettings)
44   Записывает в CombinedContext.ProjectContext значение ProjectSettings->Prompt
46 Объявляет — const UAIAssistantContextUser* UserSettings = GetDefault<UAIAssistantContextUser>();
47 Если (UserSettings)
49   Записывает в CombinedContext.UserContext значение UserSettings->Prompt
51 Возвращает CombinedContext
```

<a id="sym-203600"></a>

## UAIAssistantToolset::GetDockedContext

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantToolset.cpp, строка 54 · function

```
FAIAssistantDockContext UAIAssistantToolset::GetDockedContext()
```

AST · строки 54–136

```
56 Объявляет — TSharedPtr<SAIAssistantWebBrowser> BrowserWidget = UAIAssistantSubsystem::GetAIAssistantModule().GetAIAssistantWebBrowserWidget();
58 Если (!BrowserWidget)
60   Возвращает FAIAssistantDockContext()
64 Объявляет — TSharedPtr<SWidget> Current = BrowserWidget;
65 Объявляет — TSharedPtr<SWidget> StandaloneAssetEditorHost;
66 Цикл с условием — while (Current)
68   Если (Current->GetTypeAsString() == "SStandaloneAssetEditorToolkitHost")
70     Записывает в StandaloneAssetEditorHost значение Current
71     Выходит из ближайшего цикла или switch — break;
73   Записывает в Current значение Current->GetParentWidget()
77 Если (StandaloneAssetEditorHost)
79   Объявляет — TArray<TSharedRef<SWidget>> TabStacks;
80   Вызывает Utility::FindChildWidgetsOfType(TabStacks, StandaloneAssetEditorHost, "SDockingTabStack")
81   Перебор — for (auto& ThisTabStack : TabStacks)
83     Объявляет — TArray<TSharedRef<SWidget>> DockTabs;
84     Вызывает Utility::FindChildWidgetsOfType(DockTabs, ThisTabStack.ToSharedPtr(), "SDockTab")
86     Перебор — for (auto& ThisTab : DockTabs)
88       Объявляет — TSharedRef<SDockTab> ThisTabCast = StaticCastSharedRef<SDockTab>(ThisTab);
89       Если (ThisTabCast->IsForeground())
91         Объявляет — TSharedPtr<FTabManager> PickedWidgetTabManager = ThisTabCast->GetTabManagerPtr();
93         Если (PickedWidgetTabManager.IsValid())
95           Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
96           Объявляет — TArray<UObject*> AllEditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
97           Перебор — for (auto& ThisEditedAsset : AllEditedAssets)
99             Объявляет — IAssetEditorInstance* ThisEditor = AssetEditorSubsystem->FindEditorForAsset(ThisEditedAsset, false);
100             Если (ThisEditor && ThisEditor->GetAssociatedTabManager() == PickedWidgetTabManager)
104               Объявляет — FAIAssistantDockContext AssetInfo;
105               Записывает в AssetInfo.Asset значение ThisEditedAsset
106               Объявляет — FGraphPanelSelectionSet SelectedNodes;
107               Если (ThisEditedAsset->IsA<UBlueprint>())
109                 Объявляет — FBlueprintEditor* BlueprintEditor = static_cast<FBlueprintEditor*>(ThisEditor);
110                 Записывает в AssetInfo.Graph значение BlueprintEditor->GetFocusedGraph()
111                 Записывает в SelectedNodes значение BlueprintEditor->GetSelectedNodes()
113               Иначе
113                 Если (UMaterial* Material = Cast<UMaterial>(ThisEditedAsset))
115                   Объявляет — IMaterialEditor* MaterialEditor = static_cast<IMaterialEditor*>(ThisEditor);
116                   Записывает в AssetInfo.Graph значение Material->MaterialGraph.Get()
117                   Записывает в SelectedNodes значение MaterialEditor->GetSelectedNodes()
119               Перебор — for (auto& Node : SelectedNodes)
121                 Если (UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Node))
123                   Вызывает AssetInfo.SelectedNodes.Add(GraphNode)
126               Возвращает AssetInfo
135 Возвращает FAIAssistantDockContext()
```

<a id="sym-203601"></a>

## UAIAssistantToolset::GetProjectContext

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantToolset.h, строка 85 · prototype

```
FAIAssistantContext UAIAssistantToolset::GetProjectContext()
```

[Разбор связанной реализации](symbols-0204.md#sym-203599)

Комментарий исходника

```
Returns important information about the current project and/or current user.
```

<a id="sym-203602"></a>

## UAIAssistantToolset::GetDockedContext

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantToolset.h, строка 92 · prototype

```
FAIAssistantDockContext UAIAssistantToolset::GetDockedContext()
```

[Разбор связанной реализации](symbols-0204.md#sym-203600)

Комментарий исходника

```
Returns information about the part of the unreal UI that the assistant is docked into.
For example, if the assistant is docked with a Blueprint asset editor, this returns
the Blueprint asset that is being edited, which graph is in focus, etc.  If the assistant
is closed or not docked to an asset editor, this information will be empty.
```

<a id="sym-203603"></a>

## __anone2541ff30111::FTransactionBufferManagerState::Reset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 29 · function

```
void __anone2541ff30111::FTransactionBufferManagerState::Reset()
```

AST · строки 29–34

```
31 Записывает в SavedGlobalBuffer значение nullptr
32 Записывает в bIsOverrideActive значение false
33 Вызывает BufferRegistry.Empty()
```

<a id="sym-203604"></a>

## UE::AIAssistant::FTransactionBufferManager::GetTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 45 · function

```
TObjectPtr<UTransBuffer> UE::AIAssistant::FTransactionBufferManager::GetTransactionBuffer(const FString & BufferName)
```

AST · строки 45–55

```
47 Вызывает check(IsInGameThread())
49 Если (TObjectPtr<UTransBuffer>* Result = TransactionBufferManagerState.BufferRegistry.Find(BufferName))
52   Возвращает *Result
54 Возвращает nullptr
```

<a id="sym-203605"></a>

## UE::AIAssistant::FTransactionBufferManager::GetOrCreateTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 57 · function

```
TObjectPtr<UTransBuffer> UE::AIAssistant::FTransactionBufferManager::GetOrCreateTransactionBuffer(const FString & BufferName)
```

AST · строки 57–83

```
60 Вызывает check(IsInGameThread())
61 Вызывает check(GConfig)
63 Если (TObjectPtr<UTransBuffer> ExistingBuffer = GetTransactionBuffer(BufferName))
65   Возвращает ExistingBuffer
68 Объявляет — TObjectPtr<UTransBuffer> NewBuffer = NewObject<UTransBuffer>();
69 Вызывает check(NewBuffer)
73 Объявляет — int32 UndoBufferSize = -1;
74 Если (!GConfig->GetInt(TEXT("Undo"), TEXT("UndoBufferSize"), UndoBufferSize, GEditorPerProjectIni) || UndoBufferSize < 0)
77   Записывает в UndoBufferSize значение DefaultUndoBufferSizeMb
79 Вызывает NewBuffer->AddToRoot()
80 Вызывает NewBuffer->Initialize(static_cast<SIZE_T>(UndoBufferSize) * 1024 * 1024)
81 Вызывает TransactionBufferManagerState.BufferRegistry.Add(BufferName, NewBuffer)
82 Возвращает NewBuffer
```

<a id="sym-203606"></a>

## UE::AIAssistant::FTransactionBufferManager::DestroyTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 85 · function

```
bool UE::AIAssistant::FTransactionBufferManager::DestroyTransactionBuffer(const FString & BufferName)
```

AST · строки 85–127

```
87 Вызывает check(IsInGameThread())
88 Вызывает check(GEditor)
90 Объявляет — TObjectPtr<UTransBuffer>* BufferPtr = TransactionBufferManagerState.BufferRegistry.Find(BufferName);
92 Если (!BufferPtr)
94   Возвращает false
97 Объявляет — UTransBuffer* Buffer = BufferPtr->Get();
100 Если (GEditor->Trans == Buffer)
102   Вызывает UE_LOGF( LogAIAssistant, Warning, "Cannot destroy transaction buffer '%ls' while it is active as override", *BufferName)
106   Возвращает false
110 Если (TransactionBufferManagerState.SavedGlobalBuffer == Buffer)
112   Вызывает UE_LOGF( LogAIAssistant, Warning, "Cannot destroy transaction buffer '%ls' while it is saved as the global buffer", *BufferName)
116   Возвращает false
120 Если (Buffer)
122   Вызывает Buffer->RemoveFromRoot()
125 Вызывает TransactionBufferManagerState.BufferRegistry.Remove(BufferName)
126 Возвращает true
```

<a id="sym-203607"></a>

## UE::AIAssistant::FTransactionBufferManager::Shutdown

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 129 · function

```
void UE::AIAssistant::FTransactionBufferManager::Shutdown()
```

AST · строки 129–148

```
131 Вызывает check(IsInGameThread())
134 Если (TransactionBufferManagerState.bIsOverrideActive)
136   Вызывает RestoreGlobalBuffer()
140 Перебор — for (auto& Pair : TransactionBufferManagerState.BufferRegistry)
142   Если (Pair.Value)
144     Вызывает Pair.Value->RemoveFromRoot()
147 Вызывает TransactionBufferManagerState.Reset()
```

<a id="sym-203608"></a>

## UE::AIAssistant::FTransactionBufferManager::SetOverrideBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 150 · function

```
bool UE::AIAssistant::FTransactionBufferManager::SetOverrideBuffer(UTransactor * InOverrideBuffer)
```

AST · строки 150–176

```
152 Вызывает check(IsInGameThread())
153 Вызывает check(GEditor)
155 Если (!InOverrideBuffer)
157   Вызывает UE_LOGF( LogAIAssistant, Warning, "SetOverrideBuffer: OverrideBuffer is null, use RestoreGlobalBuffer() to restore")
160   Возвращает false
163 Если (TransactionBufferManagerState.bIsOverrideActive)
165   Вызывает UE_LOGF( LogAIAssistant, Warning, "SetOverrideBuffer: Cannot set override while another override is active. " "Call RestoreGlobalBuffer() first.")
169   Возвращает false
172 Записывает в TransactionBufferManagerState.SavedGlobalBuffer значение GEditor->Trans
173 Записывает в TransactionBufferManagerState.bIsOverrideActive значение true
174 Записывает в GEditor->Trans значение InOverrideBuffer
175 Возвращает true
```

<a id="sym-203609"></a>

## UE::AIAssistant::FTransactionBufferManager::RestoreGlobalBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 178 · function

```
void UE::AIAssistant::FTransactionBufferManager::RestoreGlobalBuffer()
```

AST · строки 178–204

```
180 Вызывает check(IsInGameThread())
181 Вызывает check(GEditor)
183 Если (!TransactionBufferManagerState.bIsOverrideActive)
185   Вызывает UE_LOGF( LogAIAssistant, Warning, "RestoreGlobalBuffer: No override active (global buffer was never saved)")
188   Завершает вызов без значения
191 Если (TransactionBufferManagerState.SavedGlobalBuffer && !IsValid(TransactionBufferManagerState.SavedGlobalBuffer))
194   Вызывает UE_LOGF( LogAIAssistant, Warning, "RestoreGlobalBuffer: Saved global buffer was invalid, keeping current buffer")
197   Записывает в TransactionBufferManagerState.SavedGlobalBuffer значение nullptr
198   Записывает в TransactionBufferManagerState.bIsOverrideActive значение false
199   Завершает вызов без значения
201 Записывает в GEditor->Trans значение TransactionBufferManagerState.SavedGlobalBuffer
202 Записывает в TransactionBufferManagerState.SavedGlobalBuffer значение nullptr
203 Записывает в TransactionBufferManagerState.bIsOverrideActive значение false
```

<a id="sym-203610"></a>

## UE::AIAssistant::FTransactionBufferManager::IsOverrideActive

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 206 · function

```
bool UE::AIAssistant::FTransactionBufferManager::IsOverrideActive()
```

AST · строки 206–211

```
208 Вызывает check(IsInGameThread())
210 Возвращает TransactionBufferManagerState.bIsOverrideActive
```

<a id="sym-203611"></a>

## UE::AIAssistant::FTransactionBufferManager::GetFilenamesFromUndoStack

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 213 · function

```
TSet<FString> UE::AIAssistant::FTransactionBufferManager::GetFilenamesFromUndoStack(const UTransBuffer * UndoStack)
```

AST · строки 213–246

```
215 Объявляет — TSet<FString> Filenames;
216 Если (!UndoStack)
218   Возвращает Filenames
222 Объявляет — const int32 ActiveTransactionCount = UndoStack->GetQueueLength() - UndoStack->GetUndoCount();
223 Цикл — for (int32 Index = 0; Index < ActiveTransactionCount; ++Index)
225   Объявляет — const FTransaction* Transaction = UndoStack->GetTransaction(Index);
226   Если (Transaction)
229     Объявляет — TArray<UObject*> TransactionObjects;
230     Вызывает Transaction->GetTransactionObjects(TransactionObjects)
232     Перебор — for (UObject* Object : TransactionObjects)
235       Объявляет — UPackage* Package = Object ? Object->GetOutermost() : nullptr;
236       Если (Package)
238         Объявляет — FString PackagePath = Package->GetPathName();
239         Вызывает Filenames.Add(MoveTemp(PackagePath))
245 Возвращает Filenames
```

<a id="sym-203612"></a>

## __anone2541ff30211::SetTransactionBufferOverrideCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 254 · function

```
void __anone2541ff30211::SetTransactionBufferOverrideCommand(const TArray<FString> & Args)
```

AST · строки 254–276

```
256 Объявляет — using UE::AIAssistant::FTransactionBufferManager;
258 Если (Args.Num() < 1)
260   Вызывает UE_LOGF(LogAIAssistant, Warning, "Usage: TransactionBuffer.SetOverride <BufferName>")
261   Завершает вызов без значения
263 Объявляет — const FString& BufferName = Args[0];
264 Объявляет — UTransBuffer* Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(BufferName);
265 Если (Buffer && FTransactionBufferManager::SetOverrideBuffer(Buffer))
267   Вызывает UE_LOGF( LogAIAssistant, Log, "Set transaction buffer override to '%ls'", *BufferName)
271 Иначе
273   Вызывает UE_LOGF(LogAIAssistant, Error, "Failed to set transaction buffer override to '%ls'", *BufferName)
```

<a id="sym-203613"></a>

## __anone2541ff30211::RestoreTransactionBufferCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 278 · function

```
void __anone2541ff30211::RestoreTransactionBufferCommand()
```

AST · строки 278–282

```
280 Вызывает UE::AIAssistant::FTransactionBufferManager::RestoreGlobalBuffer()
281 Вызывает UE_LOGF(LogAIAssistant, Log, "Restored global transaction buffer")
```

<a id="sym-203614"></a>

## __anone2541ff30211::DestroyTransactionBufferCommand

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.cpp, строка 284 · function

```
void __anone2541ff30211::DestroyTransactionBufferCommand(const TArray<FString> & Args)
```

AST · строки 284–307

```
286 Объявляет — using UE::AIAssistant::FTransactionBufferManager;
288 Если (Args.Num() < 1)
290   Вызывает UE_LOGF(LogAIAssistant, Warning, "Usage: TransactionBuffer.Destroy <BufferName>")
291   Завершает вызов без значения
294 Объявляет — FString BufferName(Args[0]);
295 Если (FTransactionBufferManager::DestroyTransactionBuffer(BufferName))
297   Вызывает UE_LOGF( LogAIAssistant, Log, "Destroyed transaction buffer '%ls'", *BufferName)
301 Иначе
303   Вызывает UE_LOGF( LogAIAssistant, Error, "Failed to destroy transaction buffer '%ls'", *BufferName)
```

<a id="sym-203615"></a>

## UE::AIAssistant::FTransactionBufferManager::GetTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 20 · prototype

```
TObjectPtr<UTransBuffer> UE::AIAssistant::FTransactionBufferManager::GetTransactionBuffer(const FString & BufferName)
```

[Разбор связанной реализации](symbols-0204.md#sym-203604)

Комментарий исходника

```
Get an existing transaction buffer by name.

@param BufferName Name of the transaction buffer to retrieve
@return The transaction buffer if found, nullptr otherwise
```

<a id="sym-203616"></a>

## UE::AIAssistant::FTransactionBufferManager::GetOrCreateTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 27 · prototype

```
TObjectPtr<UTransBuffer> UE::AIAssistant::FTransactionBufferManager::GetOrCreateTransactionBuffer(const FString & BufferName)
```

[Разбор связанной реализации](symbols-0204.md#sym-203605)

Комментарий исходника

```
Create a new transaction buffer with the given name.
If a buffer with this name already exists, returns the existing buffer.

@param BufferName Unique name for the transaction buffer
@return The created or existing transaction buffer
```

<a id="sym-203617"></a>

## UE::AIAssistant::FTransactionBufferManager::DestroyTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 35 · prototype

```
bool UE::AIAssistant::FTransactionBufferManager::DestroyTransactionBuffer(const FString & BufferName)
```

[Разбор связанной реализации](symbols-0204.md#sym-203606)

Комментарий исходника

```
Destroy a transaction buffer by name.
Removes it from the registry and releases the root reference.
Cannot destroy a buffer that is currently active as an override.

@param BufferName Name of the transaction buffer to destroy
@return True if the buffer was destroyed, false if not found or currently active
```

<a id="sym-203618"></a>

## UE::AIAssistant::FTransactionBufferManager::Shutdown

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 40 · prototype

```
void UE::AIAssistant::FTransactionBufferManager::Shutdown()
```

[Разбор связанной реализации](symbols-0204.md#sym-203607)

Комментарий исходника

```
Shutdown and cleanup all transaction buffers.
Should be called during module shutdown.
Restores any active overrides and clears all registered buffers.
```

<a id="sym-203619"></a>

## UE::AIAssistant::FTransactionBufferManager::SetOverrideBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 47 · prototype

```
bool UE::AIAssistant::FTransactionBufferManager::SetOverrideBuffer(UTransactor * OverrideBuffer)
```

[Разбор связанной реализации](symbols-0204.md#sym-203608)

Комментарий исходника

```
Override the global undo buffer with the provided buffer.
The original global undo buffer is saved on first call and can be restored at any time.

@param OverrideBuffer The transaction buffer to use as override.
@return True if the override was set successfully, false otherwise.
```

<a id="sym-203620"></a>

## UE::AIAssistant::FTransactionBufferManager::RestoreGlobalBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 51 · prototype

```
void UE::AIAssistant::FTransactionBufferManager::RestoreGlobalBuffer()
```

[Разбор связанной реализации](symbols-0204.md#sym-203609)

Комментарий исходника

```
Clears the current override and restores the global undo buffer that was saved when
SetOverrideBuffer was first called.
```

<a id="sym-203621"></a>

## UE::AIAssistant::FTransactionBufferManager::IsOverrideActive

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 56 · prototype

```
bool UE::AIAssistant::FTransactionBufferManager::IsOverrideActive()
```

[Разбор связанной реализации](symbols-0204.md#sym-203610)

Комментарий исходника

```
Check if there is currently an override buffer active.

@return True if an override buffer is active, false otherwise
```

<a id="sym-203622"></a>

## UE::AIAssistant::FTransactionBufferManager::GetFilenamesFromUndoStack

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTransactionBufferManager.h, строка 64 · prototype

```
TSet<FString> UE::AIAssistant::FTransactionBufferManager::GetFilenamesFromUndoStack(const UTransBuffer * UndoStack)
```

[Разбор связанной реализации](symbols-0204.md#sym-203611)

Комментарий исходника

```
Extract all package path names from an undo stack.
Iterates through active transactions (those that haven't been undone) and collects
the package paths of all objects that were modified.

@param UndoStack The transaction buffer to extract filenames from
@return Set of package path names for all modified objects
```

<a id="sym-203623"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DECLARE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 31 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DECLARE(EMessageRole,UE_AI_ASSISTANT_MESSAGE_ROLE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1937)

<a id="sym-203624"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DECLARE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 48 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DECLARE(EMessageContentType,UE_AI_ASSISTANT_MESSAGE_CONTENT_TYPE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1937)

<a id="sym-203625"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DECLARE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 65 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DECLARE(EConversationUpdateType,UE_AI_ASSISTANT_CONVERSATION_UPDATE_TYPE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1937)

<a id="sym-203626"></a>

## UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 150 · prototype

```
UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT(EMessageContentType::Unknown,FUnknownMessageContent)
```

[Одноимённые определения макроса](macros.md#macro-1946)

<a id="sym-203627"></a>

## UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 151 · prototype

```
UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT(EMessageContentType::Text,FTextMessageContent)
```

[Одноимённые определения макроса](macros.md#macro-1946)

<a id="sym-203628"></a>

## UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 152 · prototype

```
UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT(EMessageContentType::ToolCall,FToolCallContent)
```

[Одноимённые определения макроса](macros.md#macro-1946)

<a id="sym-203629"></a>

## UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 153 · prototype

```
UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT(EMessageContentType::ToolResponse,FToolResponseContent)
```

[Одноимённые определения макроса](macros.md#macro-1946)

<a id="sym-203630"></a>

## UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT_END

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 154 · prototype

```
UE::AIAssistant::FMessageContent::UE_JSON_SERIALIZE_ENUM_VARIANT_END()
```

[Одноимённые определения макроса](macros.md#macro-1947)

<a id="sym-203631"></a>

## UE::AIAssistant::FMessageId::operator ==

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 168 · function

```
bool UE::AIAssistant::FMessageId::operator ==(const FMessageId & Other) const
```

AST · строки 168–171

```
170 Возвращает Id == Other.Id && Type == Other.Type
```

<a id="sym-203632"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DECLARE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 277 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DECLARE(EPendingFileStatus,UE_AI_ASSISTANT_PENDING_FILE_STATUS_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1937)

<a id="sym-203633"></a>

## UE::AIAssistant::FWebApiBoolResult::operator bool

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 449 · function

```
UE::AIAssistant::FWebApiBoolResult::operator bool() const
```

Границы Ctags · строки 449–449

```
449 Возвращает bValue
```

<a id="sym-203634"></a>

## GetTypeHash

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantTypes.h, строка 457 · function

```
uint32 GetTypeHash(const UE::AIAssistant::FMessageId & Id)
```

AST · строки 457–460

```
459 Возвращает HashCombine(GetTypeHash(Id.Id), GetTypeHash(Id.Type))
```

<a id="sym-203635"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DEFINE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 17 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DEFINE(EMessageRole,UE_AI_ASSISTANT_MESSAGE_ROLE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1938)

<a id="sym-203636"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DEFINE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 18 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DEFINE(EMessageContentType,UE_AI_ASSISTANT_MESSAGE_CONTENT_TYPE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1938)

<a id="sym-203637"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DEFINE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 19 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DEFINE(EPendingFileStatus,UE_AI_ASSISTANT_PENDING_FILE_STATUS_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1938)

<a id="sym-203638"></a>

## UE::AIAssistant::UE_ENUM_METADATA_DEFINE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 20 · prototype

```
UE::AIAssistant::UE_ENUM_METADATA_DEFINE(EConversationUpdateType,UE_AI_ASSISTANT_CONVERSATION_UPDATE_TYPE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1938)

<a id="sym-203639"></a>

## UE::AIAssistant::FWebApi::FWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 72 · function

```
UE::AIAssistant::FWebApi::FWebApi(IWebJavaScriptExecutor & JavaScriptExecutor,IWebJavaScriptDelegateBinder & JavaScriptDelegateBinder,FSimpleMulticastDelegate & UnbindDelegate)
```

AST · строки 72–81

```
75 Инициализирует — : WebJavaScriptExecutor(JavaScriptExecutor), WebJavaScriptDelegateBinder(JavaScriptDelegateBinder), WebJavaScriptResultDelegate(NewObject<UAIAssistantWebJavaScriptResultDelegate>())
80 Вызывает WebJavaScriptResultDelegate->Bind(*this, UnbindDelegate)
```

<a id="sym-203640"></a>

## UE::AIAssistant::FWebApi::~FWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 83 · function

```
UE::AIAssistant::FWebApi::~FWebApi()
```

AST · строки 83–91

```
87 Если (WebJavaScriptResultDelegate.IsValid())
89   Вызывает WebJavaScriptResultDelegate->Unbind()
```

<a id="sym-203641"></a>

## UE::AIAssistant::FWebApi::IsAvailable

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 93 · function

```
TFuture<TValueOrError<FWebApiBoolResult,FString>> UE::AIAssistant::FWebApi::IsAvailable()
```

AST · строки 93–96

```
95 Возвращает ExecutionFunctionParseJson<FWebApiBoolResult>(nullptr, *WebApiAvailableFunction)
```

<a id="sym-203642"></a>

## UE::AIAssistant::FWebApi::AddMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 98 · function

```
void UE::AIAssistant::FWebApi::AddMessageToConversation(const FAddMessageToConversationOptions & Options)
```

AST · строки 98–102

```
100 Операция — (void)ExecuteFunctionWithJsonArgument( *WebApiObjectName, TEXT("addMessageToConversation"), Options)
```

<a id="sym-203643"></a>

## UE::AIAssistant::FWebApi::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 104 · function

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FWebApi::CreateConversation()
```

AST · строки 104–107

```
106 Возвращает ExecutionFunctionParseJson<void>(*WebApiObjectName, TEXT("createConversation"))
```

<a id="sym-203644"></a>

## UE::AIAssistant::FWebApi::GetConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 109 · function

```
TFuture<TValueOrError<FConversation,FString>> UE::AIAssistant::FWebApi::GetConversation(const TOptional<FConversationId> & ConversationId)
```

AST · строки 109–122

```
112 Если (ConversationId.IsSet())
114   Возвращает ExecutionFunctionParseJson<FConversation>( *WebApiObjectName, TEXT("getConversation"), *ConversationId)
117 Иначе
119   Возвращает ExecutionFunctionParseJson<FConversation>( *WebApiObjectName, TEXT("getConversation"), nullptr)
```

<a id="sym-203645"></a>

## UE::AIAssistant::FWebApi::AddAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 124 · function

```
TFuture<TValueOrError<FAgentEnvironmentHandle,FString>> UE::AIAssistant::FWebApi::AddAgentEnvironment(const FAgentEnvironment & AgentEnvironment)
```

AST · строки 124–129

```
127 Возвращает ExecutionFunctionParseJson<FAgentEnvironmentHandle>( *WebApiObjectName, TEXT("addAgentEnvironment"), AgentEnvironment)
```

<a id="sym-203646"></a>

## UE::AIAssistant::FWebApi::SetAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 131 · function

```
void UE::AIAssistant::FWebApi::SetAgentEnvironment(const FAgentEnvironmentId & AgentEnvironmentId)
```

AST · строки 131–135

```
133 Операция — (void)ExecuteFunctionWithJsonArgument( *WebApiObjectName, TEXT("setAgentEnvironment"), AgentEnvironmentId)
```

<a id="sym-203647"></a>

## UE::AIAssistant::FWebApi::UpdateGlobalLocale

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 137 · function

```
void UE::AIAssistant::FWebApi::UpdateGlobalLocale(const FString & LocaleString)
```

AST · строки 137–142

```
139 Операция — (void)ExecuteFunction( *WebApiObjectName, TEXT("updateGlobalLocale"), *FString::Printf(TEXT("\"%s\""), *LocaleString))
```

<a id="sym-203648"></a>

## UE::AIAssistant::FWebApi::RegisterOnConversationUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 145 · function

```
TFuture<TValueOrError<FWebApi::FEventCallbackHandle,FString>> UE::AIAssistant::FWebApi::RegisterOnConversationUpdate(FOnConversationUpdateCallback OnConversationUpdate)
```

AST · строки 145–154

```
148 Возвращает RegisterEventCallback<FConversationUpdateEvent>( TEXT("registerOnConversationUpdate"), [OnConversationUpdate = MoveTemp(OnConversationUpdate)]( const FConversationUpdateEvent& Event) { return OnConversationUpdate(Event); })
```

<a id="sym-203649"></a>

## UE::AIAssistant::FWebApi::RegisterOnConversationUpdate::__anon7a7447f00102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 151 · function

```
UE::AIAssistant::FWebApi::RegisterOnConversationUpdate::__anon7a7447f00102( const FConversationUpdateEvent& Event)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [OnConversationUpdate = MoveTemp(OnConversationUpdate)]
152 Возвращает OnConversationUpdate(Event)
```

<a id="sym-203650"></a>

## UE::AIAssistant::FWebApi::UnregisterOnConversationUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 156 · function

```
void UE::AIAssistant::FWebApi::UnregisterOnConversationUpdate(const FEventCallbackHandle & Handle)
```

AST · строки 156–159

```
158 Вызывает UnregisterEventCallback(TEXT("unregisterOnConversationUpdate"), Handle)
```

<a id="sym-203651"></a>

## UE::AIAssistant::FWebApi::UpdatePendingFileList

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 161 · function

```
void UE::AIAssistant::FWebApi::UpdatePendingFileList(const FUpdatePendingFileListOptions & Options)
```

AST · строки 161–165

```
163 Операция — (void)ExecuteFunctionWithJsonArgument( *WebApiObjectName, TEXT("updatePendingFileList"), Options)
```

<a id="sym-203652"></a>

## UE::AIAssistant::FWebApi::RegisterOnPendingFileDecision

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 168 · function

```
TFuture<TValueOrError<FWebApi::FEventCallbackHandle,FString>> UE::AIAssistant::FWebApi::RegisterOnPendingFileDecision(FOnPendingFileDecisionCallback OnPendingFileDecision)
```

AST · строки 168–178

```
171 Возвращает RegisterEventCallback<FOnPendingFileDecisionOptions>( TEXT("registerOnPendingFileDecision"), [OnPendingFileDecision = MoveTemp(OnPendingFileDecision)]( const FOnPendingFileDecisionOptions& Options) { OnPendingFileDecision(Options); return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; })
```

<a id="sym-203653"></a>

## UE::AIAssistant::FWebApi::RegisterOnPendingFileDecision::__anon7a7447f00202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 174 · function

```
UE::AIAssistant::FWebApi::RegisterOnPendingFileDecision::__anon7a7447f00202( const FOnPendingFileDecisionOptions& Options)
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [OnPendingFileDecision = MoveTemp(OnPendingFileDecision)]
175 Вызывает OnPendingFileDecision(Options)
176 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-203654"></a>

## UE::AIAssistant::FWebApi::UnregisterOnPendingFileDecision

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 180 · function

```
void UE::AIAssistant::FWebApi::UnregisterOnPendingFileDecision(const FEventCallbackHandle & Handle)
```

AST · строки 180–183

```
182 Вызывает UnregisterEventCallback(TEXT("unregisterOnPendingFileDecision"), Handle)
```

<a id="sym-203655"></a>

## UE::AIAssistant::FWebApi::UnregisterEventCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 185 · function

```
void UE::AIAssistant::FWebApi::UnregisterEventCallback(const TCHAR * JsFunctionName,const FEventCallbackHandle & Handle)
```

AST · строки 185–198

```
189 Объявляет — auto& [HandlerId, CallbackHandle] = Handle;
190 Если (!WebJavaScriptResultDelegate.IsValid())
192   Завершает вызов без значения
194 Операция — (void)ExecuteFunction( *WebApiObjectName, JsFunctionName, *FString::Printf(TEXT("%s"), *CallbackHandle))
197 Вызывает WebJavaScriptResultDelegate->UnregisterResultHandler(HandlerId)
```

<a id="sym-203656"></a>

## UE::AIAssistant::FWebApi::FormatFunctionCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 200 · function

```
FString UE::AIAssistant::FWebApi::FormatFunctionCall(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const FString & HandlerId) const
```

AST · строки 200–219

```
204 Вызывает check(FunctionName)
205 Вызывает check(Arguments)
206 Объявляет — auto Handlers = FormatResultAndErrorHandlers(HandlerId);
207 Объявляет — FString Function = InstanceName && *InstanceName != '\0' ? FString(InstanceName) + TEXT(".") + FunctionName : FunctionName;
211 Возвращает FString::Format( *FunctionCallFormatTemplate, { { TEXT("Function"), Function }, { TEXT("Arguments"), Arguments }, { TEXT("NotifyHandlerOfResult"), Handlers.Key }, { TEXT("NotifyHandlerOfError"), Handlers.Value }, })
```

<a id="sym-203657"></a>

## UE::AIAssistant::FWebApi::FormatFunctionCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 221 · function

```
FString UE::AIAssistant::FWebApi::FormatFunctionCallback(const FString & HandlerId) const
```

AST · строки 221–229

```
223 Объявляет — auto Handlers = FormatResultAndErrorHandlers(HandlerId);
224 Возвращает FString::Format( *FunctionCallbackFormatTemplate, FStringFormatNamedArguments { { TEXT("NotifyHandlerOfResult"), Handlers.Key } })
```

<a id="sym-203658"></a>

## UE::AIAssistant::FWebApi::FormatResultAndErrorHandlers

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 231 · function

```
TPair<FString,FString> UE::AIAssistant::FWebApi::FormatResultAndErrorHandlers(const FString & HandlerId) const
```

AST · строки 231–242

```
233 Если (!HandlerId.IsEmpty())
235   Объявляет — FString HandlerFormat = WebJavaScriptResultDelegate->FormatJavaScriptHandler(HandlerId);
237   Возвращает TPair<FString, FString>( FString::Format(*HandlerFormat, { TEXT("result"), TEXT("false") }), FString::Format(*HandlerFormat, { *ConvertErrorToString, TEXT("true") }))
241 Возвращает TPair<FString, FString>()
```

<a id="sym-203659"></a>

## UE::AIAssistant::FWebApi::ExecuteFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 244 · function

```
TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult> UE::AIAssistant::FWebApi::ExecuteFunction(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments)
```

AST · строки 244–250

```
247 Объявляет — auto HandlerIdAndFuture = WebJavaScriptResultDelegate->RegisterResultHandlerForFuture();
248 Вызывает ExecuteAsyncFunction(InstanceName, FunctionName, Arguments, *HandlerIdAndFuture.Key)
249 Возвращает MoveTemp(HandlerIdAndFuture.Value)
```

<a id="sym-203660"></a>

## UE::AIAssistant::FWebApi::RegisterCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 252 · function

```
FString UE::AIAssistant::FWebApi::RegisterCallback(TFunction<UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus (UAIAssistantWebJavaScriptResultDelegate::FResult)> Callback)
```

Возвращает результат WebJavaScriptResultDelegate->RegisterResultHandlerForCallback с аргументами Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–257

```
256 Возвращает WebJavaScriptResultDelegate->RegisterResultHandlerForCallback(Callback)
```

<a id="sym-203661"></a>

## UE::AIAssistant::FWebApi::ExecuteAsyncFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 259 · function

```
void UE::AIAssistant::FWebApi::ExecuteAsyncFunction(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const TCHAR * HandlerId)
```

AST · строки 259–265

```
263 Вызывает WebJavaScriptExecutor.ExecuteJavaScript( FormatFunctionCall(InstanceName, FunctionName, Arguments, HandlerId))
```

<a id="sym-203662"></a>

## UE::AIAssistant::FWebApi::BindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 267 · function

```
void UE::AIAssistant::FWebApi::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление WebJavaScriptDelegateBinder.BindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает WebJavaScriptDelegateBinder.BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-203663"></a>

## UE::AIAssistant::FWebApi::UnbindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.cpp, строка 272 · function

```
void UE::AIAssistant::FWebApi::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 272–276

```
274 Вызывает WebJavaScriptDelegateBinder.UnbindUObject(Name, Object, bIsPermanent)
275 Вызывает WebJavaScriptResultDelegate.Reset()
```

<a id="sym-203664"></a>

## UE::AIAssistant::FWebApi::FWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 29 · prototype

```
UE::AIAssistant::FWebApi::FWebApi(IWebJavaScriptExecutor & JavaScriptExecutor,IWebJavaScriptDelegateBinder & JavaScriptDelegateBinder,FSimpleMulticastDelegate & UnbindDelegate)
```

[Разбор связанной реализации](symbols-0204.md#sym-203639)

<a id="sym-203665"></a>

## UE::AIAssistant::FWebApi::FWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 35 · prototype

```
UE::AIAssistant::FWebApi::FWebApi(const FWebApi &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203666"></a>

## UE::AIAssistant::FWebApi::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 36 · prototype

```
FWebApi & UE::AIAssistant::FWebApi::operator =(const FWebApi &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203667"></a>

## UE::AIAssistant::FWebApi::~FWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 38 · prototype

```
UE::AIAssistant::FWebApi::~FWebApi()
```

[Разбор связанной реализации](symbols-0204.md#sym-203640)

<a id="sym-203668"></a>

## UE::AIAssistant::FWebApi::IsAvailable

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 41 · prototype

```
TFuture<TValueOrError<FWebApiBoolResult,FString>> UE::AIAssistant::FWebApi::IsAvailable()
```

[Разбор связанной реализации](symbols-0204.md#sym-203641)

Комментарий исходника

```
Whether the web API is available in the current execution environment.
```

<a id="sym-203669"></a>

## UE::AIAssistant::FWebApi::AddMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 44 · prototype

```
void UE::AIAssistant::FWebApi::AddMessageToConversation(const FAddMessageToConversationOptions & Options)
```

[Разбор связанной реализации](symbols-0204.md#sym-203642)

Комментарий исходника

```
Add a message to a conversation.
```

<a id="sym-203670"></a>

## UE::AIAssistant::FWebApi::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 47 · prototype

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FWebApi::CreateConversation()
```

[Разбор связанной реализации](symbols-0204.md#sym-203643)

Комментарий исходника

```
Create a new conversation.
```

<a id="sym-203671"></a>

## UE::AIAssistant::FWebApi::GetConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 51 · prototype

```
TFuture<TValueOrError<FConversation,FString>> UE::AIAssistant::FWebApi::GetConversation(const TOptional<FConversationId> & ConversationId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203644)

Комментарий исходника

```
Get a conversation by ID.
If no ID is specified, the current conversation should be returned.
```

<a id="sym-203672"></a>

## UE::AIAssistant::FWebApi::AddAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 57 · prototype

```
TFuture<TValueOrError<FAgentEnvironmentHandle,FString>> UE::AIAssistant::FWebApi::AddAgentEnvironment(const FAgentEnvironment & AgentEnvironment)
```

[Разбор связанной реализации](symbols-0204.md#sym-203645)

Комментарий исходника

```
Add an agent environment for the currently logged in user
returning the ID. If a matching environment already exists for the
user, this should return the existing environment (i.e upsert).
```

<a id="sym-203673"></a>

## UE::AIAssistant::FWebApi::SetAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 61 · prototype

```
void UE::AIAssistant::FWebApi::SetAgentEnvironment(const FAgentEnvironmentId & AgentEnvironmentId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203646)

Комментарий исходника

```
Set agent environment for the conversational UI.
```

<a id="sym-203674"></a>

## UE::AIAssistant::FWebApi::UpdateGlobalLocale

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 64 · prototype

```
void UE::AIAssistant::FWebApi::UpdateGlobalLocale(const FString & LocaleString)
```

[Разбор связанной реализации](symbols-0204.md#sym-203647)

Комментарий исходника

```
Update the global locale state.
```

<a id="sym-203675"></a>

## UE::AIAssistant::FWebApi::RegisterOnConversationUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 74 · prototype

```
TFuture<TValueOrError<FEventCallbackHandle,FString>> UE::AIAssistant::FWebApi::RegisterOnConversationUpdate(FOnConversationUpdateCallback OnConversationUpdate)
```

Комментарий исходника

```
Register for conversation updates. To unregister the callback return
EHandlerStatus::Unregister or explicitly call UnregisterOnConversationUpdate.
```

<a id="sym-203676"></a>

## UE::AIAssistant::FWebApi::UnregisterOnConversationUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 79 · prototype

```
void UE::AIAssistant::FWebApi::UnregisterOnConversationUpdate(const FEventCallbackHandle & Registration)
```

[Разбор связанной реализации](symbols-0204.md#sym-203650)

Комментарий исходника

```
Unregister conversation update callback using the CallbackRegistration returned from
RegisterOnConversationUpdate.
```

<a id="sym-203677"></a>

## UE::AIAssistant::FWebApi::UpdatePendingFileList

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 83 · prototype

```
void UE::AIAssistant::FWebApi::UpdatePendingFileList(const FUpdatePendingFileListOptions & Options)
```

[Разбор связанной реализации](symbols-0204.md#sym-203651)

Комментарий исходника

```
Update the list of pending files modified by tool calls for a conversation.
Called by the C++ backend after each tool call to report which files were modified.
```

<a id="sym-203678"></a>

## UE::AIAssistant::FWebApi::RegisterOnPendingFileDecision

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 88 · prototype

```
TFuture<TValueOrError<FEventCallbackHandle,FString>> UE::AIAssistant::FWebApi::RegisterOnPendingFileDecision(FOnPendingFileDecisionCallback OnPendingFileDecision)
```

Комментарий исходника

```
Register a callback for when the user approves or rejects pending file changes.
```

<a id="sym-203679"></a>

## UE::AIAssistant::FWebApi::UnregisterOnPendingFileDecision

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 93 · prototype

```
void UE::AIAssistant::FWebApi::UnregisterOnPendingFileDecision(const FEventCallbackHandle & Registration)
```

[Разбор связанной реализации](symbols-0204.md#sym-203654)

Комментарий исходника

```
Unregister pending file decision callback using the handle returned from
RegisterOnPendingFileDecision.
```

<a id="sym-203680"></a>

## UE::AIAssistant::FWebApi::FormatFunctionCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 97 · prototype

```
FString UE::AIAssistant::FWebApi::FormatFunctionCall(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments=TEXT (""),const FString & HandlerId=FString ()) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203656)

Комментарий исходника

```
Format a function call of a member with result handling.
```

<a id="sym-203681"></a>

## UE::AIAssistant::FWebApi::FormatFunctionCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 102 · prototype

```
FString UE::AIAssistant::FWebApi::FormatFunctionCallback(const FString & HandlerId) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203657)

Комментарий исходника

```
Format a function callback which calls a given handler ID with a result.
```

<a id="sym-203682"></a>

## UE::AIAssistant::FWebApi::FormatResultAndErrorHandlers

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 105 · prototype

```
TPair<FString,FString> UE::AIAssistant::FWebApi::FormatResultAndErrorHandlers(const FString & HandlerId) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203658)

Комментарий исходника

```
Format JavaScript for result and error handler function calls.
```

<a id="sym-203683"></a>

## UE::AIAssistant::FWebApi::ExecuteFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 108 · prototype

```
TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult> UE::AIAssistant::FWebApi::ExecuteFunction(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments=TEXT (""))
```

[Разбор связанной реализации](symbols-0204.md#sym-203659)

Комментарий исходника

```
Execute a javascript function getting the result as a JSON encoded string.
```

<a id="sym-203684"></a>

## UE::AIAssistant::FWebApi::RegisterCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 115 · prototype

```
FString UE::AIAssistant::FWebApi::RegisterCallback(TFunction<UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus (UAIAssistantWebJavaScriptResultDelegate::FResult)> Callback)
```

[Разбор связанной реализации](symbols-0204.md#sym-203660)

Комментарий исходника

```
Register a callback with Javascript, allowing the given TFunction to be called multiple
times from Javascript. This is virtual so that the returned handler ID can be captured
in tests.
```

<a id="sym-203685"></a>

## UE::AIAssistant::FWebApi::ExecuteAsyncFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 122 · prototype

```
void UE::AIAssistant::FWebApi::ExecuteAsyncFunction(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const TCHAR * HandlerId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203661)

Комментарий исходника

```
Execute a javascript function handling the result with the specified handler.
NOTE: This is virtual so tests can capture the function, arguments and handler ID before
they're inserted into a script.
```

<a id="sym-203686"></a>

## UE::AIAssistant::FWebApi::ExecuteFunctionWithJsonArgument

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 128 · function

```
TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult> UE::AIAssistant::FWebApi::ExecuteFunctionWithJsonArgument(const TCHAR * InstanceName,const TCHAR * FunctionName,const JsonSerializableArgType & Argument)
```

AST · строки 128–133

```
132 Возвращает ExecuteFunction(InstanceName, FunctionName, *Argument.ToJson(false))
```

<a id="sym-203687"></a>

## UE::AIAssistant::FWebApi::ExecuteFunctionWithJsonArgument

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 136 · function

```
TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult> UE::AIAssistant::FWebApi::ExecuteFunctionWithJsonArgument(const TCHAR * InstanceName,const TCHAR * FunctionName,std::nullptr_t NullPtr)
```

AST · строки 136–141

```
140 Возвращает ExecuteFunction(InstanceName, FunctionName, TEXT("null"))
```

<a id="sym-203688"></a>

## UE::AIAssistant::FWebApi::CreatePromiseAndHandlerForFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 149 · function

```
TTuple<TSharedPtr<TPromise<TValueOrError<JsonSerializableReturnType,FString>>>,TFunction<void (const TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult> &)>> UE::AIAssistant::FWebApi::CreatePromiseAndHandlerForFunction()
```

AST · строки 149–170

```
151 Объявляет — auto Result = MakeShared<TPromise<TValueOrError<JsonSerializableReturnType, FString>>>();
153 Объявляет — auto ResultHandler = [Result]( const TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult>& ExecutionResultFuture) mutable -> void { auto ExecutionResult = ExecutionResultFuture.Get(); const FString& Json = ExecutionResult.Json; if (ExecutionResult.bJsonIsError) { Result->SetValue(MakeError(Json)); } else { Result->SetValue(ParseJsonIfNotVoid<JsonSerializableReturnType>(Json)); } };
169 Возвращает MakeTuple(Result, MoveTemp(ResultHandler))
```

<a id="sym-203689"></a>

## UE::AIAssistant::FWebApi::CreatePromiseAndHandlerForFunction::__anonf2f2b5150102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 157 · function

```
void UE::AIAssistant::FWebApi::CreatePromiseAndHandlerForFunction::__anonf2f2b5150102( const TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult>& ExecutionResultFuture)
```

Лямбда AST · строки 157–168

```
154 Захват лямбды — [Result]
158 Объявляет — auto ExecutionResult = ExecutionResultFuture.Get();
159 Объявляет — const FString& Json = ExecutionResult.Json;
160 Если (ExecutionResult.bJsonIsError)
162   Вызывает Result->SetValue(MakeError(Json))
164 Иначе
166   Вызывает Result->SetValue(ParseJsonIfNotVoid<JsonSerializableReturnType>(Json))
```

<a id="sym-203690"></a>

## UE::AIAssistant::FWebApi::ExecutionFunctionParseJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 176 · function

```
TFuture<TValueOrError<JsonSerializableReturnType,FString>> UE::AIAssistant::FWebApi::ExecutionFunctionParseJson(const TCHAR * InstanceName,const TCHAR * FunctionName)
```

AST · строки 176–181

```
178 Объявляет — auto ResultAndHandler = CreatePromiseAndHandlerForFunction<JsonSerializableReturnType>();
179 Вызывает ExecuteFunction(InstanceName, FunctionName).Then(MoveTemp(ResultAndHandler.Value))
180 Возвращает ResultAndHandler.Key->GetFuture()
```

<a id="sym-203691"></a>

## UE::AIAssistant::FWebApi::ExecutionFunctionParseJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 187 · function

```
TFuture<TValueOrError<JsonSerializableReturnType,FString>> UE::AIAssistant::FWebApi::ExecutionFunctionParseJson(const TCHAR * InstanceName,const TCHAR * FunctionName,const JsonSerializableArgType & Argument)
```

AST · строки 187–196

```
192 Объявляет — auto ResultAndHandler = CreatePromiseAndHandlerForFunction<JsonSerializableReturnType>();
193 Вызывает ExecuteFunctionWithJsonArgument(InstanceName, FunctionName, Argument).Then( MoveTemp(ResultAndHandler.Value))
195 Возвращает ResultAndHandler.Key->GetFuture()
```

<a id="sym-203692"></a>

## UE::AIAssistant::FWebApi::ParseJsonIfNotVoid

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 200 · function

```
TValueOrError<JsonSerializableReturnType,FString> UE::AIAssistant::FWebApi::ParseJsonIfNotVoid(const FString & Json)
```

AST · строки 200–208

```
202 Объявляет — JsonSerializableReturnType Parsed;
203 Если (!Parsed.FromJson(Json))
205   Возвращает MakeError(FString(TEXT("Failed to parse: ")) + Json)
207 Возвращает MakeValue(MoveTemp(Parsed))
```

<a id="sym-203693"></a>

## UE::AIAssistant::FWebApi::ParseJsonIfNotVoid

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 212 · function

```
TValueOrError<void,FString> UE::AIAssistant::FWebApi::ParseJsonIfNotVoid(const FString & UnusedJson)
```

Возвращает результат MakeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает MakeValue()
```

<a id="sym-203694"></a>

## UE::AIAssistant::FWebApi::RegisterEventCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 221 · function

```
TFuture<TValueOrError<FEventCallbackHandle,FString>> UE::AIAssistant::FWebApi::RegisterEventCallback(const TCHAR * JsFunctionName,TFunction<UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus (const OptionsType &)> InternalCallback)
```

AST · строки 221–269

```
226 Операция — using FResult = UAIAssistantWebJavaScriptResultDelegate::FResult;
227 Объявляет — FString HandlerId = RegisterCallback( [InternalCallback = MoveTemp(InternalCallback)](FResult Result) { OptionsType ParsedOptions; if (Result.bJsonIsError || !ParsedOptions.FromJson(Result.Json)) { UE_LOGF( LogAIAssistant, Error, "Javascript Error running callback: %ls", *Result.Json); return UAIAssistantWebJavaScriptResultDelegate:: EHandlerStatus::Unregister; } return InternalCallback(ParsedOptions); });
242 Объявляет — TFuture<FResult> Future = ExecuteFunction( *WebApiObjectName, JsFunctionName, *FormatFunctionCallback(HandlerId));
246 Объявляет — TWeakObjectPtr<UAIAssistantWebJavaScriptResultDelegate> WeakDelegate( WebJavaScriptResultDelegate.Get());
249 Возвращает Future.Next( [HandlerId, WeakDelegate](const FResult& Result) -> TValueOrError<FEventCallbackHandle, FString> { if (Result.bJsonIsError) { // The JS registration failed; the handler will never fire. // Clean it up to avoid leaking it in the delegate's map. if (UAIAssistantWebJavaScriptResultDelegate* Delegate = WeakDelegate.Get()) { Delegate->UnregisterResultHandler(HandlerId); } return MakeError(Result.Json); } return MakeValue(FEventCallbackHandle { HandlerId, Result.Json }); })
```

<a id="sym-203695"></a>

## UE::AIAssistant::FWebApi::RegisterEventCallback::__anonf2f2b5150202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 228 · function

```
UE::AIAssistant::FWebApi::RegisterEventCallback::__anonf2f2b5150202(FResult Result)
```

Лямбда AST · строки 228–240

```
228 Захват лямбды — [InternalCallback = MoveTemp(InternalCallback)]
229 Объявляет — OptionsType ParsedOptions;
230 Если (Result.bJsonIsError || !ParsedOptions.FromJson(Result.Json))
232   Вызывает UE_LOGF( LogAIAssistant, Error, "Javascript Error running callback: %ls", *Result.Json)
236   Возвращает UAIAssistantWebJavaScriptResultDelegate:: EHandlerStatus::Unregister
239 Возвращает InternalCallback(ParsedOptions)
```

<a id="sym-203696"></a>

## UE::AIAssistant::FWebApi::RegisterEventCallback::__anonf2f2b5150302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 252 · function

```
TValueOrError<FEventCallbackHandle,FString> UE::AIAssistant::FWebApi::RegisterEventCallback::__anonf2f2b5150302(const FResult& Result)
```

Лямбда AST · строки 252–268

```
250 Захват лямбды — [HandlerId, WeakDelegate]
253 Если (Result.bJsonIsError)
257   Если (UAIAssistantWebJavaScriptResultDelegate* Delegate = WeakDelegate.Get())
259     Вызывает Delegate->UnregisterResultHandler(HandlerId)
261   Возвращает MakeError(Result.Json)
263 Возвращает MakeValue(FEventCallbackHandle { HandlerId, Result.Json })
```

<a id="sym-203697"></a>

## UE::AIAssistant::FWebApi::UnregisterEventCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 272 · prototype

```
void UE::AIAssistant::FWebApi::UnregisterEventCallback(const TCHAR * JsFunctionName,const FEventCallbackHandle & Handle)
```

[Разбор связанной реализации](symbols-0204.md#sym-203655)

Комментарий исходника

```
Unregister a previously registered event callback.
```

<a id="sym-203698"></a>

## UE::AIAssistant::FWebApi::BindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 277 · prototype

```
void UE::AIAssistant::FWebApi::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-0204.md#sym-203662)

Комментарий исходника

```
Call the underlying binder.
```

<a id="sym-203699"></a>

## UE::AIAssistant::FWebApi::UnbindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApi.h, строка 281 · prototype

```
void UE::AIAssistant::FWebApi::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-0204.md#sym-203663)

Комментарий исходника

```
Unbind from the underlying binder and remove the reference to
WebJavaScriptResultDelegate as it is likely being destroyed.
```

<a id="sym-203700"></a>

## UE::AIAssistant::__anon309ccd8a0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 34 · function

```
FExecuteWhenReady::EExecuteWhenReadyState UE::AIAssistant::__anon309ccd8a0102()
```

Лямбда AST · строки 34–42

```
33 Захват лямбды — [this]
37 Возвращает LoadState == ELoadState::Error ? FExecuteWhenReady::EExecuteWhenReadyState::Reject : IsLoaded() ? FExecuteWhenReady::EExecuteWhenReadyState::Execute : FExecuteWhenReady::EExecuteWhenReadyState::Wait
```

<a id="sym-203701"></a>

## UE::AIAssistant::FWebApplication::FWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 29 · function

```
UE::AIAssistant::FWebApplication::FWebApplication(TFunction<TSharedPtr<FWebApi> ()> && WebApiFactory,const FString & InDevOptionsRawJson)
```

AST · строки 29–52

```
31 Инициализирует — : ConversationReadyExecutor( [this]() -> FExecuteWhenReady::EExecuteWhenReadyState { // Extend the conversation ready executor to query the current URL and block // execution if an error has occurred. return LoadState == ELoadState::Error ? FExecuteWhenReady::EExecuteWhenReadyState::Reject : IsLoaded() ? FExecuteWhenReady::EExecuteWhenReadyState::Execute : FExecuteWhenReady::EExecuteWhenReadyState::Wait; }), CreateWebApi(MoveTemp(WebApiFactory)), DevOptionsRawJson(InDevOptionsRawJson)
46 Объявляет — TSharedPtr<FJsonObject> DevOptions;
47 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(DevOptionsRawJson);
48 Если (FJsonSerializer::Deserialize(Reader, DevOptions) && DevOptions.IsValid())
50   Вызывает DevOptions->TryGetBoolField(TEXT("EnableUndoBuffer"), bEnableUndoBuffer)
```

<a id="sym-203702"></a>

## UE::AIAssistant::FWebApplication::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 54 · function

```
void UE::AIAssistant::FWebApplication::CreateConversation()
```

AST · строки 54–78

```
56 Операция — (void)WithWebApi( [this](FWebApi& WebApi) -> void { UE_LOGF(LogAIAssistant, Display, "Create conversation..."); if (!ConversationReadyExecutor.SetCreatingConversation(true)) { WebApi.CreateConversation().Next( [WeakThis = SharedThis(this).ToWeakPtr()]( const TValueOrError<void, FString>& Result) -> void { auto This = WeakThis.Pin(); if (This) { UE_LOGF( LogAIAssistant, Display, "Create conversation %s", Result.HasError() ? "failed" : "succeeded"); This->ConversationReadyExecutor.SetCreatingConversation(false); (void)This->HandleErrorResult(TEXT("CreateConversation"), Result); } }); } })
```

<a id="sym-203703"></a>

## UE::AIAssistant::FWebApplication::CreateConversation::__anon309ccd8a0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 58 · function

```
void UE::AIAssistant::FWebApplication::CreateConversation::__anon309ccd8a0202(FWebApi& WebApi)
```

Лямбда AST · строки 58–77

```
57 Захват лямбды — [this]
59 Вызывает UE_LOGF(LogAIAssistant, Display, "Create conversation...")
60 Если (!ConversationReadyExecutor.SetCreatingConversation(true))
62   Вызывает WebApi.CreateConversation().Next( [WeakThis = SharedThis(this).ToWeakPtr()]( const TValueOrError<void, FString>& Result) -> void { auto This = WeakThis.Pin(); if (This) { UE_LOGF( LogAIAssistant, Display, "Create conversation %s", Result.HasError() ? "failed" : "succeeded"); This->ConversationReadyExecutor.SetCreatingConversation(false); (void)This->HandleErrorResult(TEXT("CreateConversation"), Result); } })
```

<a id="sym-203704"></a>

## UE::AIAssistant::FWebApplication::CreateConversation::__anon309ccd8a0202::__anon309ccd8a0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 65 · function

```
void UE::AIAssistant::FWebApplication::CreateConversation::__anon309ccd8a0202::__anon309ccd8a0302( const TValueOrError<void, FString>& Result)
```

Лямбда AST · строки 65–75

```
63 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
66 Объявляет — auto This = WeakThis.Pin();
67 Если (This)
69   Вызывает UE_LOGF( LogAIAssistant, Display, "Create conversation %s", Result.HasError() ? "failed" : "succeeded")
72   Вызывает This->ConversationReadyExecutor.SetCreatingConversation(false)
73   Операция — (void)This->HandleErrorResult(TEXT("CreateConversation"), Result)
```

<a id="sym-203705"></a>

## UE::AIAssistant::FWebApplication::AddUserMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 80 · function

```
void UE::AIAssistant::FWebApplication::AddUserMessageToConversation(FAddMessageToConversationOptions && Options)
```

AST · строки 80–94

```
83 Вызывает UE_LOGF(LogAIAssistant, Verbose, "Add message to conversation, waiting...")
84 Вызывает WithWebApiWhenConversationReady( [WeakThis = SharedThis(this).ToWeakPtr(), Options = MoveTemp(Options)](FWebApi& WebApi) -> void { auto This = WeakThis.Pin(); UE_LOGF( LogAIAssistant, Verbose, "Add message to conversation %s", This ? "ready" : "aborted"); if (This) WebApi.AddMessageToConversation(Options); })
```

<a id="sym-203706"></a>

## UE::AIAssistant::FWebApplication::AddUserMessageToConversation::__anon309ccd8a0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 87 · function

```
void UE::AIAssistant::FWebApplication::AddUserMessageToConversation::__anon309ccd8a0402(FWebApi& WebApi)
```

Лямбда AST · строки 87–93

```
85 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), Options = MoveTemp(Options)]
88 Объявляет — auto This = WeakThis.Pin();
89 Вызывает UE_LOGF( LogAIAssistant, Verbose, "Add message to conversation %s", This ? "ready" : "aborted")
92 Если (This)
92   Вызывает WebApi.AddMessageToConversation(Options)
```

<a id="sym-203707"></a>

## UE::AIAssistant::FWebApplication::UpdatePendingFileList

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 96 · function

```
void UE::AIAssistant::FWebApplication::UpdatePendingFileList(FUpdatePendingFileListOptions && Options)
```

AST · строки 96–106

```
99 Вызывает WithWebApiWhenConversationReady( [WeakThis = SharedThis(this).ToWeakPtr(), Options = MoveTemp(Options)](FWebApi& WebApi) -> void { auto This = WeakThis.Pin(); if (This) WebApi.UpdatePendingFileList(Options); })
```

<a id="sym-203708"></a>

## UE::AIAssistant::FWebApplication::UpdatePendingFileList::__anon309ccd8a0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 102 · function

```
void UE::AIAssistant::FWebApplication::UpdatePendingFileList::__anon309ccd8a0502(FWebApi& WebApi)
```

Лямбда AST · строки 102–105

```
100 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), Options = MoveTemp(Options)]
103 Объявляет — auto This = WeakThis.Pin();
104 Если (This)
104   Вызывает WebApi.UpdatePendingFileList(Options)
```

<a id="sym-203709"></a>

## UE::AIAssistant::FWebApplication::OnBeforeNavigation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 108 · function

```
void UE::AIAssistant::FWebApplication::OnBeforeNavigation(const FString & Url,const FWebNavigationRequest & Request)
```

AST · строки 108–116

```
111 Операция — (void)Url
112 Операция — (void)Request
113 Объявляет — UE::TUniqueLock StateLock(StateMutex);
114 Вызывает ResetPageState()
115 Записывает в LoadState значение ELoadState::NotLoaded
```

<a id="sym-203710"></a>

## UE::AIAssistant::FWebApplication::OnPageLoadComplete

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 118 · function

```
void UE::AIAssistant::FWebApplication::OnPageLoadComplete()
```

AST · строки 118–154

```
120 Вызывает EnsureInitialized()
121 Записывает в bPageLoaded значение true
123 Вызывает UE_LOGF(LogAIAssistant, Log, "Page load complete, waiting...")
124 Вызывает EnsureWebApi()->IsAvailable().Next( [WeakThis = SharedThis(this).ToWeakPtr()](const auto& IsAvailable) mutable { auto This = WeakThis.Pin(); UE_LOGF( LogAIAssistant, Log, "Page load complete %s", This ? "ready" : "aborted"); if (!This) return; // If the assistant isn't loaded, reset the application's state. if (This->HandleErrorResult(TEXT("IsAvailable"), IsAvailable)) { return; } if (!(IsAvailable.HasValue() && IsAvailable.GetValue())) { UE_LOGF(LogAIAssistant, Display, "Assistant not available, resetting..."); This->ResetState(); return; } UE::TUniqueLock StateLock(This->StateMutex); This->bApplicationAvailable = true; // Configure the assistant and execute any pending operations. This->OnCultureChanged(); This->TryUpdateAgentEnvironment(This->bRequestedAgentEnvironmentIsUefn); This->ConversationReadyExecutor.UpdateExecuteWhenReady(); This->RegisterForConversationUpdates(); })
```

<a id="sym-203711"></a>

## UE::AIAssistant::FWebApplication::OnPageLoadComplete::__anon309ccd8a0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 126 · function

```
UE::AIAssistant::FWebApplication::OnPageLoadComplete::__anon309ccd8a0602(const auto& IsAvailable)
```

Лямбда AST · строки 126–153

```
125 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
127 Объявляет — auto This = WeakThis.Pin();
128 Вызывает UE_LOGF( LogAIAssistant, Log, "Page load complete %s", This ? "ready" : "aborted")
130 Если (!This)
130   Завершает вызов без значения
133 Если (This->HandleErrorResult(TEXT("IsAvailable"), IsAvailable))
135   Завершает вызов без значения
137 Если (!(IsAvailable.HasValue() && IsAvailable.GetValue()))
139   Вызывает UE_LOGF(LogAIAssistant, Display, "Assistant not available, resetting...")
140   Вызывает This->ResetState()
141   Завершает вызов без значения
144 Объявляет — UE::TUniqueLock StateLock(This->StateMutex);
145 Записывает в This->bApplicationAvailable значение true
148 Вызывает This->OnCultureChanged()
149 Вызывает This->TryUpdateAgentEnvironment(This->bRequestedAgentEnvironmentIsUefn)
150 Вызывает This->ConversationReadyExecutor.UpdateExecuteWhenReady()
152 Вызывает This->RegisterForConversationUpdates()
```

<a id="sym-203712"></a>

## UE::AIAssistant::FWebApplication::OnPageLoadError

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 156 · function

```
void UE::AIAssistant::FWebApplication::OnPageLoadError()
```

Передаёт управление ResetState с аргументами ELoadState::Error. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает ResetState(ELoadState::Error)
```

<a id="sym-203713"></a>

## UE::AIAssistant::FWebApplication::GetLoadState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 161 · function

```
FWebApplication::ELoadState UE::AIAssistant::FWebApplication::GetLoadState() const
```

AST · строки 161–165

```
163 Объявляет — UE::TUniqueLock StateLock(StateMutex);
164 Возвращает LoadState
```

<a id="sym-203714"></a>

## UE::AIAssistant::FWebApplication::OnCultureChanged

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 167 · function

```
void UE::AIAssistant::FWebApplication::OnCultureChanged()
```

AST · строки 167–177

```
169 Операция — (void)WithWebApi( [](FWebApi& WebApi) -> void { const FString& Language = FInternationalization::Get().GetCurrentLanguage()->GetName(); UE_LOGF(LogAIAssistant, Verbose, "Update locale to %ls", *Language); WebApi.UpdateGlobalLocale(Language); })
```

<a id="sym-203715"></a>

## UE::AIAssistant::FWebApplication::OnCultureChanged::__anon309ccd8a0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 171 · function

```
void UE::AIAssistant::FWebApplication::OnCultureChanged::__anon309ccd8a0702(FWebApi& WebApi)
```

Лямбда AST · строки 171–176

```
170 Захват лямбды — []
172 Объявляет — const FString& Language = FInternationalization::Get().GetCurrentLanguage()->GetName();
174 Вызывает UE_LOGF(LogAIAssistant, Verbose, "Update locale to %ls", *Language)
175 Вызывает WebApi.UpdateGlobalLocale(Language)
```

<a id="sym-203716"></a>

## UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 179 · function

```
void UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment(bool bUseUefnMode,bool bForce)
```

AST · строки 179–238

```
181 Записывает в bRequestedAgentEnvironmentIsUefn значение bUseUefnMode
183 Объявляет — bool bUefnModeChanged = !bAgentEnvironmentIsUefn.IsSet() || bAgentEnvironmentIsUefn.GetValue() != bRequestedAgentEnvironmentIsUefn;
186 Если (!bForce && !bUefnModeChanged && ConversationReadyExecutor.IsAgentEnvironmentConfigured())
186   Завершает вызов без значения
189 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentReconfiguring()
191 Объявляет — const uint32 AgentUpdateGeneration = ++AgentEnvironmentUpdateGeneration;
193 Если (!WithWebApi( [this, bUseUefnMode, AgentUpdateGeneration](FWebApi& WebApi) -> void { UE_LOGF(LogAIAssistant, Log, "Update agent environment..."); // Configure the agent's environment. WebApi.AddAgentEnvironment(*GetAgentEnvironment(bUseUefnMode)).Next( [WeakThis = SharedThis(this).ToWeakPtr(), bUseUefnMode, AgentUpdateGeneration]( const auto& Result) mutable -> void { auto This = WeakThis.Pin(); UE_LOGF( LogAIAssistant, Log, "Update agent environment %s", This ? "complete" : "aborted"); if (!This) return; if (This->HandleErrorResult(TEXT("UpdateAgentEnvironment"), Result)) { return; } const auto& EnvironmentId = Result.GetValue().Id; if (!This->WithWebApi( [&This, AgentUpdateGeneration, bUseUefnMode, &EnvironmentId](FWebApi& WebApi) { UE_LOGF( LogAIAssistant, Log, "Set agent environment to %ls", *EnvironmentId.Id); WebApi.SetAgentEnvironment(EnvironmentId); This->bAgentEnvironmentIsUefn.Emplace(bUseUefnMode); // notify agent configured when all in-flight updates are completed if (AgentUpdateGeneration == This->AgentEnvironmentUpdateGeneration) { This->ConversationReadyExecutor.NotifyAgentEnvironmentConfigured(); This->LoadState = ELoadState::Complete; } })) { This->ResetState(ELoadState::Error); } }); }))
236   Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
```

<a id="sym-203717"></a>

## UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment::__anon309ccd8a0802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 195 · function

```
void UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment::__anon309ccd8a0802(FWebApi& WebApi)
```

Лямбда AST · строки 195–233

```
194 Захват лямбды — [this, bUseUefnMode, AgentUpdateGeneration]
196 Вызывает UE_LOGF(LogAIAssistant, Log, "Update agent environment...")
198 Вызывает WebApi.AddAgentEnvironment(*GetAgentEnvironment(bUseUefnMode)).Next( [WeakThis = SharedThis(this).ToWeakPtr(), bUseUefnMode, AgentUpdateGeneration]( const auto& Result) mutable -> void { auto This = WeakThis.Pin(); UE_LOGF( LogAIAssistant, Log, "Update agent environment %s", This ? "complete" : "aborted"); if (!This) return; if (This->HandleErrorResult(TEXT("UpdateAgentEnvironment"), Result)) { return; } const auto& EnvironmentId = Result.GetValue().Id; if (!This->WithWebApi( [&This, AgentUpdateGeneration, bUseUefnMode, &EnvironmentId](FWebApi& WebApi) { UE_LOGF( LogAIAssistant, Log, "Set agent environment to %ls", *EnvironmentId.Id); WebApi.SetAgentEnvironment(EnvironmentId); This->bAgentEnvironmentIsUefn.Emplace(bUseUefnMode); // notify agent configured when all in-flight updates are completed if (AgentUpdateGeneration == This->AgentEnvironmentUpdateGeneration) { This->ConversationReadyExecutor.NotifyAgentEnvironmentConfigured(); This->LoadState = ELoadState::Complete; } })) { This->ResetState(ELoadState::Error); } })
```

<a id="sym-203718"></a>

## UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment::__anon309ccd8a0802::__anon309ccd8a0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 201 · function

```
UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment::__anon309ccd8a0802::__anon309ccd8a0902( const auto& Result)
```

Лямбда AST · строки 201–232

```
199 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), bUseUefnMode, AgentUpdateGeneration]
202 Объявляет — auto This = WeakThis.Pin();
203 Вызывает UE_LOGF( LogAIAssistant, Log, "Update agent environment %s", This ? "complete" : "aborted")
206 Если (!This)
206   Завершает вызов без значения
208 Если (This->HandleErrorResult(TEXT("UpdateAgentEnvironment"), Result))
210   Завершает вызов без значения
212 Объявляет — const auto& EnvironmentId = Result.GetValue().Id;
213 Если (!This->WithWebApi( [&This, AgentUpdateGeneration, bUseUefnMode, &EnvironmentId](FWebApi& WebApi) { UE_LOGF( LogAIAssistant, Log, "Set agent environment to %ls", *EnvironmentId.Id); WebApi.SetAgentEnvironment(EnvironmentId); This->bAgentEnvironmentIsUefn.Emplace(bUseUefnMode); // notify agent configured when all in-flight updates are completed if (AgentUpdateGeneration == This->AgentEnvironmentUpdateGeneration) { This->ConversationReadyExecutor.NotifyAgentEnvironmentConfigured(); This->LoadState = ELoadState::Complete; } }))
230   Вызывает This->ResetState(ELoadState::Error)
```

<a id="sym-203719"></a>

## UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment::__anon309ccd8a0802::__anon309ccd8a0902::__anon309ccd8a0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 215 · function

```
UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment::__anon309ccd8a0802::__anon309ccd8a0902::__anon309ccd8a0a02(FWebApi& WebApi)
```

Лямбда AST · строки 215–228

```
214 Захват лямбды — [&This, AgentUpdateGeneration, bUseUefnMode, &EnvironmentId]
216 Вызывает UE_LOGF( LogAIAssistant, Log, "Set agent environment to %ls", *EnvironmentId.Id)
219 Вызывает WebApi.SetAgentEnvironment(EnvironmentId)
220 Вызывает This->bAgentEnvironmentIsUefn.Emplace(bUseUefnMode)
223 Если (AgentUpdateGeneration == This->AgentEnvironmentUpdateGeneration)
225   Вызывает This->ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
226   Записывает в This->LoadState значение ELoadState::Complete
```

<a id="sym-203720"></a>

## UE::AIAssistant::FWebApplication::GetToolsetRegistry

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 240 · function

```
UE::ToolsetRegistry::FToolsetRegistry & UE::AIAssistant::FWebApplication::GetToolsetRegistry()
```

Границы Ctags · строки 240–247

```
242 Вызывает check(GEditor)
243 Объявляет — UToolsetRegistrySubsystem* ToolsetRegistrySubsystem = GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>();
245 Вызывает check(ToolsetRegistrySubsystem)
246 Возвращает ToolsetRegistrySubsystem->ToolsetRegistry
```

<a id="sym-203721"></a>

## UE::AIAssistant::FWebApplication::OnConversationUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 249 · function

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FWebApplication::OnConversationUpdate(const FConversationId & ConversationId)
```

AST · строки 249–293

```
252 Объявляет — auto Promise = MakeShared<TPromise<TValueOrError<void, FString>>>();
253 Если (!WithWebApi( [this, ConversationId, Promise](FWebApi& WebApi) -> void { WebApi.GetConversation(ConversationId).Next( [WeakThis = SharedThis(this).ToWeakPtr(), ConversationId, Promise]( const auto& Result) -> void { auto This = WeakThis.Pin(); if (!This) { Promise->SetValue(MakeError(WebApplicationShutDownMessage)); return; } if (Result.HasError()) { Promise->SetValue(MakeError(Result.GetError())); return; } const auto& Conversation = Result.GetValue(); // Track tool calls that have already been handled. This->TrackToolResponses(Conversation.Messages); // A new conversation update means a new generation round; // clear any previous cancellation for this conversation. { UE::TUniqueLock StateLock(This->StateMutex); This->CancelledConversationIds.Remove(ConversationId.Id); } // Process each message in the conversation. for (const FMessage& Message : Conversation.Messages) { This->ProcessMessage(Message, ConversationId.Id); } Promise->SetValue(MakeValue()); }); }))
290   Вызывает Promise->SetValue(MakeError(WebApplicationShutDownMessage))
292 Возвращает Promise->GetFuture()
```

<a id="sym-203722"></a>

## UE::AIAssistant::FWebApplication::OnConversationUpdate::__anon309ccd8a0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 255 · function

```
void UE::AIAssistant::FWebApplication::OnConversationUpdate::__anon309ccd8a0b02(FWebApi& WebApi)
```

Лямбда AST · строки 255–287

```
254 Захват лямбды — [this, ConversationId, Promise]
256 Вызывает WebApi.GetConversation(ConversationId).Next( [WeakThis = SharedThis(this).ToWeakPtr(), ConversationId, Promise]( const auto& Result) -> void { auto This = WeakThis.Pin(); if (!This) { Promise->SetValue(MakeError(WebApplicationShutDownMessage)); return; } if (Result.HasError()) { Promise->SetValue(MakeError(Result.GetError())); return; } const auto& Conversation = Result.GetValue(); // Track tool calls that have already been handled. This->TrackToolResponses(Conversation.Messages); // A new conversation update means a new generation round; // clear any previous cancellation for this conversation. { UE::TUniqueLock StateLock(This->StateMutex); This->CancelledConversationIds.Remove(ConversationId.Id); } // Process each message in the conversation. for (const FMessage& Message : Conversation.Messages) { This->ProcessMessage(Message, ConversationId.Id); } Promise->SetValue(MakeValue()); })
```

<a id="sym-203723"></a>

## UE::AIAssistant::FWebApplication::OnConversationUpdate::__anon309ccd8a0b02::__anon309ccd8a0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 259 · function

```
void UE::AIAssistant::FWebApplication::OnConversationUpdate::__anon309ccd8a0b02::__anon309ccd8a0c02( const auto& Result)
```

Лямбда AST · строки 259–286

```
257 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ConversationId, Promise]
260 Объявляет — auto This = WeakThis.Pin();
261 Если (!This)
263   Вызывает Promise->SetValue(MakeError(WebApplicationShutDownMessage))
264   Завершает вызов без значения
266 Если (Result.HasError())
268   Вызывает Promise->SetValue(MakeError(Result.GetError()))
269   Завершает вызов без значения
271 Объявляет — const auto& Conversation = Result.GetValue();
273 Вызывает This->TrackToolResponses(Conversation.Messages)
277 Объявляет — UE::TUniqueLock StateLock(This->StateMutex);
278 Вызывает This->CancelledConversationIds.Remove(ConversationId.Id)
281 Перебор — for (const FMessage& Message : Conversation.Messages)
283   Вызывает This->ProcessMessage(Message, ConversationId.Id)
285 Вызывает Promise->SetValue(MakeValue())
```

<a id="sym-203724"></a>

## UE::AIAssistant::FSequentialToolCallProcessor::FSequentialToolCallProcessor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 302 · function

```
UE::AIAssistant::FSequentialToolCallProcessor::FSequentialToolCallProcessor(TWeakPtr<FWebApplication> InWebApplication,FString InConversationId,FMessage InMessage)
```

AST · строки 302–309

```
305 Инициализирует — : WeakWebApplication(MoveTemp(InWebApplication)), ConversationId(MoveTemp(InConversationId)), Message(MoveTemp(InMessage))
309 Пустое тело функции.
```

<a id="sym-203725"></a>

## UE::AIAssistant::FSequentialToolCallProcessor::operator ()

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 311 · function

```
TFuture<void> UE::AIAssistant::FSequentialToolCallProcessor::operator ()(const FToolCallContent & ToolCall)
```

AST · строки 311–362

```
313 Объявляет — TSharedPtr<FWebApplication> WebApplication = WeakWebApplication.Pin();
314 Если (!WebApplication)
316   Возвращает MakeFulfilledPromise<void>().GetFuture()
320 Если (CancellationReason == ECancellationReason::None && WebApplication->IsConversationCancelled(ConversationId))
323   Записывает в CancellationReason значение ECancellationReason::User
326 Если (CancellationReason != ECancellationReason::None)
329   Объявляет — FString AbortReason = CancellationReason == ECancellationReason::User ? TEXT("Tool call aborted: user stopped generation") : TEXT("Tool call aborted due to previous failure");
332   Объявляет — TValueOrError<FString, FString> AbortResult = MakeError(AbortReason);
333   Если (ToolCall.ToolCallId.IsSet())
335     Вызывает WebApplication->AddUserMessageToConversation(CreateToolResponseMessage( ToolCall.Name, *ToolCall.ToolCallId, AbortResult))
338   Возвращает MakeFulfilledPromise<void>().GetFuture()
340 Возвращает WebApplication->ProcessToolCallContent(ToolCall, ConversationId).Next( [this](TValueOrError<void, FString> Result) { if (Result.HasError()) { CancellationReason = ECancellationReason::ToolCallFailure; UE_LOGF( LogAIAssistant, Verbose, "Error processing tool call for message %ls: %ls", *Message.MessageId.Get(FMessageId()).Id, *Result.GetError()); } // Check for user cancellation after tool execution so that // the next tool call in the sequence will be aborted. TSharedPtr<FWebApplication> WebApp = WeakWebApplication.Pin(); if (CancellationReason == ECancellationReason::None && WebApp && WebApp->IsConversationCancelled(ConversationId)) { CancellationReason = ECancellationReason::User; } })
```

<a id="sym-203726"></a>

## UE::AIAssistant::FSequentialToolCallProcessor::operator ()::__anon309ccd8a0d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 342 · function

```
UE::AIAssistant::FSequentialToolCallProcessor::operator ()::__anon309ccd8a0d02(TValueOrError<void, FString> Result)
```

Лямбда AST · строки 342–361

```
341 Захват лямбды — [this]
343 Если (Result.HasError())
345   Записывает в CancellationReason значение ECancellationReason::ToolCallFailure
346   Вызывает UE_LOGF( LogAIAssistant, Verbose, "Error processing tool call for message %ls: %ls", *Message.MessageId.Get(FMessageId()).Id, *Result.GetError())
355 Объявляет — TSharedPtr<FWebApplication> WebApp = WeakWebApplication.Pin();
356 Если (CancellationReason == ECancellationReason::None && WebApp && WebApp->IsConversationCancelled(ConversationId))
359   Записывает в CancellationReason значение ECancellationReason::User
```

<a id="sym-203727"></a>

## UE::AIAssistant::FWebApplication::TrackToolResponses

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 382 · function

```
void UE::AIAssistant::FWebApplication::TrackToolResponses(const TArray<FMessage> & Messages)
```

AST · строки 382–392

```
384 Перебор — for (const FMessage& Message : Messages)
386   Перебор — for (const FMessageContent& Content : Message.MessageContent)
388     Объявляет — const FToolResponseContent* ToolResponse = Content.Content.TryGet<FToolResponseContent>();
389     Если (ToolResponse)
389       Вызывает ProcessedToolCallIds.Add(ToolResponse->ToolCallId)
```

<a id="sym-203728"></a>

## UE::AIAssistant::FWebApplication::ProcessMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 394 · function

```
bool UE::AIAssistant::FWebApplication::ProcessMessage(const FMessage & Message,const FString & ConversationId)
```

AST · строки 394–425

```
397 Если (!Message.MessageId.IsSet() || ProcessedMessageIds.Contains(*Message.MessageId))
399   Возвращает false
401 Вызывает ProcessedMessageIds.Add(*Message.MessageId)
404 Объявляет — TArray<FToolCallContent> ToolCalls;
405 Вызывает Algo::TransformIf( Message.MessageContent, ToolCalls, [](const auto& Item) { const FToolCallContent* ToolCall = Item.Content.template TryGet<FToolCallContent>(); return ToolCall && ToolCall->ResponseRequired.Get(false); }, [](const auto& Item) { return Item.Content.template Get<FToolCallContent>(); })
416 Объявляет — auto Processor = MakeShared<FSequentialToolCallProcessor>( SharedThis(this).ToWeakPtr(), ConversationId, Message);
418 Вызывает RunSequential( MoveTemp(ToolCalls), [Processor](const FToolCallContent& ToolCall) -> TFuture<void> { return (*Processor)(ToolCall); })
424 Возвращает true
```

<a id="sym-203729"></a>

## UE::AIAssistant::FWebApplication::ProcessMessage::__anon309ccd8a0e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 408 · function

```
UE::AIAssistant::FWebApplication::ProcessMessage::__anon309ccd8a0e02(const auto& Item)
```

Лямбда AST · строки 408–411

```
408 Захват лямбды — []
409 Объявляет — const FToolCallContent* ToolCall = Item.Content.template TryGet<FToolCallContent>();
410 Возвращает ToolCall && ToolCall->ResponseRequired.Get(false)
```

<a id="sym-203730"></a>

## UE::AIAssistant::FWebApplication::ProcessMessage::__anon309ccd8a0f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 412 · function

```
UE::AIAssistant::FWebApplication::ProcessMessage::__anon309ccd8a0f02(const auto& Item)
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — []
412 Возвращает Item.Content.template Get<FToolCallContent>()
```

<a id="sym-203731"></a>

## UE::AIAssistant::FWebApplication::ProcessMessage::__anon309ccd8a1002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 421 · function

```
TFuture<void> UE::AIAssistant::FWebApplication::ProcessMessage::__anon309ccd8a1002(const FToolCallContent& ToolCall)
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [Processor]
422 Возвращает (*Processor)(ToolCall)
```

<a id="sym-203732"></a>

## UE::AIAssistant::FWebApplication::ProcessToolCallContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 427 · function

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FWebApplication::ProcessToolCallContent(const FToolCallContent & ToolCall,const FString & ConversationId)
```

AST · строки 427–489

```
430 Объявляет — UE::ToolsetRegistry::FToolsetRegistry& ToolsetRegistry = GetToolsetRegistry();
431 Объявляет — auto ToolCallId = ToolCall.ToolCallId;
432 Объявляет — auto Name = ToolCall.Name;
434 Если (!ToolCallId.IsSet())
436   Объявляет — FString ErrorMessage = FString::Printf( TEXT("Tool call '%s' with arguments '%s' requires a response but has no ID"), *Name, *ToolCall.ArgumentsRawJson);
439   Возвращает MakeFulfilledPromise<TValueOrError<void, FString>>( MakeError(ErrorMessage)).GetFuture()
443 Если (ProcessedToolCallIds.Contains(ToolCallId.GetValue()))
445   Возвращает MakeFulfilledPromise<TValueOrError<void, FString>>(MakeValue()).GetFuture()
449 Объявляет — TObjectPtr<UTransBuffer> TransactionBuffer;
450 Если (bEnableUndoBuffer)
452   Записывает в TransactionBuffer значение FTransactionBufferManager::GetOrCreateTransactionBuffer(ConversationId)
454   Вызывает FTransactionBufferManager::SetOverrideBuffer(TransactionBuffer.Get())
455   Вызывает GEditor->BeginTransaction(FText::FromString(TEXT("Tool Transaction")))
459 Возвращает ToolsetRegistry.ExecuteTool(Name, ToolCall.ArgumentsRawJson).Next( [WeakThis = SharedThis(this).ToWeakPtr(), ConversationId, Name, ToolCallId, TransactionBuffer]( const TValueOrError<FString, FString>& ToolResult) -> TValueOrError<void, FString> { if (TransactionBuffer) { // Always restore the global transaction buffer, even if the application is // shutting down. GEditor->EndTransaction(); FTransactionBufferManager::RestoreGlobalBuffer(); } auto This = WeakThis.Pin(); if (!This) return MakeError(WebApplicationShutDownMessage); if (TransactionBuffer) { This->UpdatePendingFileList( This->BuildPendingFileListOptions(ConversationId, TransactionBuffer)); } This->ProcessedToolCallIds.Add(*ToolCallId); This->AddUserMessageToConversation( CreateToolResponseMessage(Name, *ToolCallId, ToolResult)); if (ToolResult.HasError()) return MakeError(ToolResult.GetError()); return MakeValue(); })
```

<a id="sym-203733"></a>

## UE::AIAssistant::FWebApplication::ProcessToolCallContent::__anon309ccd8a1102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 463 · function

```
TValueOrError<void,FString> UE::AIAssistant::FWebApplication::ProcessToolCallContent::__anon309ccd8a1102( const TValueOrError<FString, FString>& ToolResult)
```

Лямбда AST · строки 463–488

```
460 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ConversationId, Name, ToolCallId, TransactionBuffer]
464 Если (TransactionBuffer)
468   Вызывает GEditor->EndTransaction()
469   Вызывает FTransactionBufferManager::RestoreGlobalBuffer()
472 Объявляет — auto This = WeakThis.Pin();
473 Если (!This)
473   Возвращает MakeError(WebApplicationShutDownMessage)
475 Если (TransactionBuffer)
477   Вызывает This->UpdatePendingFileList( This->BuildPendingFileListOptions(ConversationId, TransactionBuffer))
481 Вызывает This->ProcessedToolCallIds.Add(*ToolCallId)
483 Вызывает This->AddUserMessageToConversation( CreateToolResponseMessage(Name, *ToolCallId, ToolResult))
486 Если (ToolResult.HasError())
486   Возвращает MakeError(ToolResult.GetError())
487 Возвращает MakeValue()
```

<a id="sym-203734"></a>

## UE::AIAssistant::FWebApplication::OnPendingFileDecision

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 491 · function

```
void UE::AIAssistant::FWebApplication::OnPendingFileDecision(const FOnPendingFileDecisionOptions & Options)
```

AST · строки 491–522

```
493 Объявляет — const FString& ConversationId = Options.ConversationId.Id;
496 Объявляет — FUpdatePendingFileListOptions ClearOptions;
497 Вызывает ClearOptions.ConversationId.Emplace()
498 Записывает в ClearOptions.ConversationId->Id значение ConversationId
499 Записывает в ClearOptions.ConversationId->Type значение TEXT("ConversationId")
501 Вызывает UpdatePendingFileList(MoveTemp(ClearOptions))
504 Объявляет — TObjectPtr<UTransBuffer> TransactionBuffer = FTransactionBufferManager::GetTransactionBuffer(ConversationId);
507 Если (TransactionBuffer)
510   Если (!Options.bAccepted)
513     Цикл с условием — while (TransactionBuffer->CanUndo())
515       Вызывает TransactionBuffer->Undo()
520   Вызывает FTransactionBufferManager::DestroyTransactionBuffer(ConversationId)
```

<a id="sym-203735"></a>

## UE::AIAssistant::FWebApplication::OnStopGenerating

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 524 · function

```
void UE::AIAssistant::FWebApplication::OnStopGenerating(const FConversationId & ConversationId)
```

AST · строки 524–532

```
526 Объявляет — UE::TUniqueLock StateLock(StateMutex);
527 Вызывает CancelledConversationIds.Add(ConversationId.Id)
528 Вызывает UE_LOGF( LogAIAssistant, Display, "Stop generating requested for conversation: %ls", *ConversationId.Id)
```

<a id="sym-203736"></a>

## UE::AIAssistant::FWebApplication::IsConversationCancelled

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 534 · function

```
bool UE::AIAssistant::FWebApplication::IsConversationCancelled(const FString & ConversationId) const
```

AST · строки 534–538

```
536 Объявляет — UE::TUniqueLock StateLock(StateMutex);
537 Возвращает CancelledConversationIds.Contains(ConversationId)
```

<a id="sym-203737"></a>

## UE::AIAssistant::FWebApplication::EnsureInitialized

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 540 · function

```
void UE::AIAssistant::FWebApplication::EnsureInitialized()
```

AST · строки 540–581

```
542 Объявляет — UE::TUniqueLock Lock(InitializationMutex);
547 Если (!CultureChangeDelegateHandle.IsValid())
549   Объявляет — auto& OnCultureChanged = FInternationalization::Get().OnCultureChanged();
550   Записывает в CultureChangeDelegateHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( OnCultureChanged, OnCultureChanged.AddSP(SharedThis(this), &FWebApplication::OnCultureChanged))
556 Если (!UefnModeSubscription.IsSet())
558   Вызывает UefnModeSubscription.Emplace( [WeakThis = SharedThis(this).ToWeakPtr()](bool bIsUefnMode) -> void { auto This = WeakThis.Pin(); if (This) This->TryUpdateAgentEnvironment(bIsUefnMode); })
567 Объявляет — auto& Delegate = GetToolsetRegistry().OnToolsetRegistered();
568 Записывает в OnToolsetRegisteredCallbackHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( Delegate, Delegate.AddLambda([WeakThis = SharedThis(this).ToWeakPtr()]() { auto This = WeakThis.Pin(); if (!This) return; UE_LOGF( LogAIAssistant, Display, "New toolset detected, reloading environment"); This->TryUpdateAgentEnvironment( This->bRequestedAgentEnvironmentIsUefn, true); }))
```

<a id="sym-203738"></a>

## UE::AIAssistant::FWebApplication::EnsureInitialized::__anon309ccd8a1202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 560 · function

```
void UE::AIAssistant::FWebApplication::EnsureInitialized::__anon309ccd8a1202(bool bIsUefnMode)
```

Лямбда AST · строки 560–563

```
559 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
561 Объявляет — auto This = WeakThis.Pin();
562 Если (This)
562   Вызывает This->TryUpdateAgentEnvironment(bIsUefnMode)
```

<a id="sym-203739"></a>

## UE::AIAssistant::FWebApplication::EnsureInitialized::__anon309ccd8a1302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 571 · function

```
UE::AIAssistant::FWebApplication::EnsureInitialized::__anon309ccd8a1302()
```

Лямбда AST · строки 571–580

```
570 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
572 Объявляет — auto This = WeakThis.Pin();
573 Если (!This)
573   Завершает вызов без значения
575 Вызывает UE_LOGF( LogAIAssistant, Display, "New toolset detected, reloading environment")
578 Вызывает This->TryUpdateAgentEnvironment( This->bRequestedAgentEnvironmentIsUefn, true)
```

<a id="sym-203740"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 583 · function

```
void UE::AIAssistant::FWebApplication::RegisterForConversationUpdates()
```

AST · строки 583–688

```
585 Если (OnConversationUpdateHandle.IsSet() && OnPendingFileDecisionHandle.IsSet())
587   Завершает вызов без значения
590 Операция — (void)WithWebApi( [WeakThis = SharedThis(this).ToWeakPtr()](FWebApi& WebApi) { auto This = WeakThis.Pin(); if (!This) return; if (!This->OnConversationUpdateHandle.IsSet()) { WebApi.RegisterOnConversationUpdate( [WeakThis](FConversationUpdateEvent Event) -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { auto This = WeakThis.Pin(); if (!This) { return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; } switch (Event.UpdateType) { case EConversationUpdateType::Stopped: { This->OnStopGenerating(Event.ConversationId); break; } case EConversationUpdateType::MessagesUpdated: { This->OnConversationUpdate(Event.ConversationId).Next( [WeakThis](const auto& Result) { auto This = WeakThis.Pin(); if (!This) return; // A "canceled" result means the frontend aborted the // request (e.g., AbortController to discard a stale // fetch). This is benign -- a subsequent // "messagesUpdated" event will trigger a fresh fetch. if (Result.HasError() && Result.GetError() == UAIAssistantWebJavaScriptResultDelegate::CanceledError) { return; } (void)This->HandleErrorResult( TEXT("OnConversationUpdate"), Result); }); break; } case EConversationUpdateType::Complete: { // "complete" signals end-of-generation on the frontend. // No C++ action is required. break; } case EConversationUpdateType::Unknown: { // Unknown types are expected when a newer frontend sends event // types this build doesn't know about. This is not an error. UE_LOGF( LogAIAssistant, Verbose, "Unknown conversation update type received"); break; } } return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; }).Next([WeakThis](auto HandleOrError) { auto This = WeakThis.Pin(); if (!This) return; if (This->HandleErrorResult( TEXT("Error registering OnConversationUpdate"), HandleOrError)) { return; } This->OnConversationUpdateHandle.Emplace(HandleOrError.GetValue()); }); } if (!This->OnPendingFileDecisionHandle.IsSet()) { WebApi.RegisterOnPendingFileDecision( [WeakThis](FOnPendingFileDecisionOptions Options) { auto This = WeakThis.Pin(); if (!This) return; This->OnPendingFileDecision(Options); }).Next([WeakThis](auto HandleOrError) { auto This = WeakThis.Pin(); if (!This) return; if (This->HandleErrorResult( TEXT("Error registering OnPendingFileDecision"), HandleOrError)) { return; } This->OnPendingFileDecisionHandle.Emplace(HandleOrError.GetValue()); }); } })
```

<a id="sym-203741"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 592 · function

```
UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402(FWebApi& WebApi)
```

Лямбда AST · строки 592–687

```
591 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
593 Объявляет — auto This = WeakThis.Pin();
594 Если (!This)
594   Завершает вызов без значения
596 Если (!This->OnConversationUpdateHandle.IsSet())
598   Вызывает WebApi.RegisterOnConversationUpdate( [WeakThis](FConversationUpdateEvent Event) -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { auto This = WeakThis.Pin(); if (!This) { return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; } switch (Event.UpdateType) { case EConversationUpdateType::Stopped: { This->OnStopGenerating(Event.ConversationId); break; } case EConversationUpdateType::MessagesUpdated: { This->OnConversationUpdate(Event.ConversationId).Next( [WeakThis](const auto& Result) { auto This = WeakThis.Pin(); if (!This) return; // A "canceled" result means the frontend aborted the // request (e.g., AbortController to discard a stale // fetch). This is benign -- a subsequent // "messagesUpdated" event will trigger a fresh fetch. if (Result.HasError() && Result.GetError() == UAIAssistantWebJavaScriptResultDelegate::CanceledError) { return; } (void)This->HandleErrorResult( TEXT("OnConversationUpdate"), Result); }); break; } case EConversationUpdateType::Complete: { // "complete" signals end-of-generation on the frontend. // No C++ action is required. break; } case EConversationUpdateType::Unknown: { // Unknown types are expected when a newer frontend sends event // types this build doesn't know about. This is not an error. UE_LOGF( LogAIAssistant, Verbose, "Unknown conversation update type received"); break; } } return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; }).Next([WeakThis](auto HandleOrError) { auto This = WeakThis.Pin(); if (!This) return; if (This->HandleErrorResult( TEXT("Error registering OnConversationUpdate"), HandleOrError)) { return; } This->OnConversationUpdateHandle.Emplace(HandleOrError.GetValue()); })
666 Если (!This->OnPendingFileDecisionHandle.IsSet())
668   Вызывает WebApi.RegisterOnPendingFileDecision( [WeakThis](FOnPendingFileDecisionOptions Options) { auto This = WeakThis.Pin(); if (!This) return; This->OnPendingFileDecision(Options); }).Next([WeakThis](auto HandleOrError) { auto This = WeakThis.Pin(); if (!This) return; if (This->HandleErrorResult( TEXT("Error registering OnPendingFileDecision"), HandleOrError)) { return; } This->OnPendingFileDecisionHandle.Emplace(HandleOrError.GetValue()); })
```

<a id="sym-203742"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 601 · function

```
UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1502(FConversationUpdateEvent Event)
```

Лямбда AST · строки 601–653

```
599 Захват лямбды — [WeakThis]
602 Объявляет — auto This = WeakThis.Pin();
603 Если (!This)
605   Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister
609 Выбор ветви — switch (Event.UpdateType)
611   Ветка EConversationUpdateType::Stopped
613     Вызывает This->OnStopGenerating(Event.ConversationId)
614     Выходит из ближайшего цикла или switch — break;
616   Ветка EConversationUpdateType::MessagesUpdated
618     Вызывает This->OnConversationUpdate(Event.ConversationId).Next( [WeakThis](const auto& Result) { auto This = WeakThis.Pin(); if (!This) return; // A "canceled" result means the frontend aborted the // request (e.g., AbortController to discard a stale // fetch). This is benign -- a subsequent // "messagesUpdated" event will trigger a fresh fetch. if (Result.HasError() && Result.GetError() == UAIAssistantWebJavaScriptResultDelegate::CanceledError) { return; } (void)This->HandleErrorResult( TEXT("OnConversationUpdate"), Result); })
634     Выходит из ближайшего цикла или switch — break;
636   Ветка EConversationUpdateType::Complete
640     Выходит из ближайшего цикла или switch — break;
642   Ветка EConversationUpdateType::Unknown
646     Вызывает UE_LOGF( LogAIAssistant, Verbose, "Unknown conversation update type received")
649     Выходит из ближайшего цикла или switch — break;
652 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-203743"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1502::__anon309ccd8a1602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 619 · function

```
UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1502::__anon309ccd8a1602(const auto& Result)
```

Лямбда AST · строки 619–633

```
619 Захват лямбды — [WeakThis]
620 Объявляет — auto This = WeakThis.Pin();
621 Если (!This)
621   Завершает вызов без значения
626 Если (Result.HasError() && Result.GetError() == UAIAssistantWebJavaScriptResultDelegate::CanceledError)
629   Завершает вызов без значения
631 Операция — (void)This->HandleErrorResult( TEXT("OnConversationUpdate"), Result)
```

<a id="sym-203744"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 653 · function

```
UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1702(auto HandleOrError)
```

Лямбда AST · строки 653–663

```
653 Захват лямбды — [WeakThis]
654 Объявляет — auto This = WeakThis.Pin();
655 Если (!This)
655   Завершает вызов без значения
657 Если (This->HandleErrorResult( TEXT("Error registering OnConversationUpdate"), HandleOrError))
660   Завершает вызов без значения
662 Вызывает This->OnConversationUpdateHandle.Emplace(HandleOrError.GetValue())
```

<a id="sym-203745"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 670 · function

```
UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1802(FOnPendingFileDecisionOptions Options)
```

Лямбда AST · строки 670–675

```
669 Захват лямбды — [WeakThis]
671 Объявляет — auto This = WeakThis.Pin();
672 Если (!This)
672   Завершает вызов без значения
674 Вызывает This->OnPendingFileDecision(Options)
```

<a id="sym-203746"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 675 · function

```
UE::AIAssistant::FWebApplication::RegisterForConversationUpdates::__anon309ccd8a1402::__anon309ccd8a1902(auto HandleOrError)
```

Лямбда AST · строки 675–685

```
675 Захват лямбды — [WeakThis]
676 Объявляет — auto This = WeakThis.Pin();
677 Если (!This)
677   Завершает вызов без значения
679 Если (This->HandleErrorResult( TEXT("Error registering OnPendingFileDecision"), HandleOrError))
682   Завершает вызов без значения
684 Вызывает This->OnPendingFileDecisionHandle.Emplace(HandleOrError.GetValue())
```

<a id="sym-203747"></a>

## UE::AIAssistant::FWebApplication::EnsureWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 690 · function

```
TSharedPtr<FWebApi> UE::AIAssistant::FWebApplication::EnsureWebApi()
```

AST · строки 690–695

```
692 Объявляет — UE::TUniqueLock StateLock(StateMutex);
693 Если (!MaybeWebApi)
693   Записывает в MaybeWebApi значение CreateWebApi()
694 Возвращает MaybeWebApi
```

<a id="sym-203748"></a>

## UE::AIAssistant::FWebApplication::WithWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 697 · function

```
bool UE::AIAssistant::FWebApplication::WithWebApi(TFunction<void (FWebApi &)> && UsingWebApi)
```

AST · строки 697–704

```
700 Если (!IsLoaded())
700   Возвращает false
702 Вызывает UsingWebApi(*EnsureWebApi())
703 Возвращает true
```

<a id="sym-203749"></a>

## UE::AIAssistant::FWebApplication::WithWebApiWhenConversationReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 706 · function

```
void UE::AIAssistant::FWebApplication::WithWebApiWhenConversationReady(TFunction<void (FWebApi &)> && UsingWebApi)
```

AST · строки 706–716

```
709 Вызывает ConversationReadyExecutor.ExecuteWhenReady( [WeakThis = SharedThis(this).ToWeakPtr(), UsingWebApi = MoveTemp(UsingWebApi)]() mutable -> void { auto This = WeakThis.Pin(); if (This) (void)This->WithWebApi(MoveTemp(UsingWebApi)); })
```

<a id="sym-203750"></a>

## UE::AIAssistant::FWebApplication::WithWebApiWhenConversationReady::__anon309ccd8a1a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 712 · function

```
UE::AIAssistant::FWebApplication::WithWebApiWhenConversationReady::__anon309ccd8a1a02()
```

Лямбда AST · строки 712–715

```
710 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), UsingWebApi = MoveTemp(UsingWebApi)]
713 Объявляет — auto This = WeakThis.Pin();
714 Если (This)
714   Операция — (void)This->WithWebApi(MoveTemp(UsingWebApi))
```

<a id="sym-203751"></a>

## UE::AIAssistant::FWebApplication::ResetConversationState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 718 · function

```
void UE::AIAssistant::FWebApplication::ResetConversationState()
```

AST · строки 718–733

```
720 Если (MaybeWebApi.IsValid())
722   Если (OnConversationUpdateHandle.IsSet())
724     Вызывает MaybeWebApi->UnregisterOnConversationUpdate(*OnConversationUpdateHandle)
726   Если (OnPendingFileDecisionHandle.IsSet())
728     Вызывает MaybeWebApi->UnregisterOnPendingFileDecision(*OnPendingFileDecisionHandle)
731 Вызывает OnConversationUpdateHandle.Reset()
732 Вызывает OnPendingFileDecisionHandle.Reset()
```

<a id="sym-203752"></a>

## UE::AIAssistant::FWebApplication::ResetPageState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 735 · function

```
void UE::AIAssistant::FWebApplication::ResetPageState()
```

AST · строки 735–748

```
737 Объявляет — UE::TUniqueLock StateLock(StateMutex);
738 Вызывает ResetConversationState()
739 Записывает в AgentEnvironmentUpdateGeneration значение 0
740 Вызывает ProcessedMessageIds.Empty()
741 Вызывает ProcessedToolCallIds.Empty()
742 Вызывает CancelledConversationIds.Empty()
743 Вызывает MaybeWebApi.Reset()
744 Вызывает bAgentEnvironmentIsUefn.Reset()
745 Вызывает ConversationReadyExecutor.Reset()
746 Записывает в bPageLoaded значение false
747 Записывает в bApplicationAvailable значение false
```

<a id="sym-203753"></a>

## UE::AIAssistant::FWebApplication::ResetState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 750 · function

```
void UE::AIAssistant::FWebApplication::ResetState(const TOptional<ELoadState> && NewLoadState)
```

AST · строки 750–756

```
752 Объявляет — UE::TUniqueLock StateLock(StateMutex);
753 Вызывает ResetPageState()
754 Вызывает OnToolsetRegisteredCallbackHandle.Reset()
755 Если (NewLoadState.IsSet())
755   Записывает в LoadState значение NewLoadState.GetValue()
```

<a id="sym-203754"></a>

## UE::AIAssistant::FWebApplication::IsLoaded

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 758 · function

```
bool UE::AIAssistant::FWebApplication::IsLoaded() const
```

AST · строки 758–763

```
761 Возвращает bApplicationAvailable && bPageLoaded && GetLoadState() != ELoadState::Error
```

<a id="sym-203755"></a>

## UE::AIAssistant::FWebApplication::CreateWebApiFactory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 765 · function

```
TFunction<TSharedPtr<FWebApi> ()> UE::AIAssistant::FWebApplication::CreateWebApiFactory(IWebJavaScriptExecutor & JavaScriptExecutor,IWebJavaScriptDelegateBinder & JavaScriptDelegateBinder,FSimpleMulticastDelegate & UnbindDelegate)
```

AST · строки 765–776

```
770 Возвращает [&JavaScriptExecutor, &JavaScriptDelegateBinder, &UnbindDelegate]() -> TSharedPtr<FWebApi> { return MakeShared<FWebApi>( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate); }
```

<a id="sym-203756"></a>

## UE::AIAssistant::FWebApplication::CreateWebApiFactory::__anon309ccd8a1b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 772 · function

```
TSharedPtr<FWebApi> UE::AIAssistant::FWebApplication::CreateWebApiFactory::__anon309ccd8a1b02()
```

Лямбда AST · строки 772–775

```
770 Захват лямбды — [&JavaScriptExecutor, &JavaScriptDelegateBinder, &UnbindDelegate]
773 Возвращает MakeShared<FWebApi>( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate)
```

<a id="sym-203757"></a>

## UE::AIAssistant::FWebApplication::GetAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 778 · function

```
TUniquePtr<FAgentEnvironment> UE::AIAssistant::FWebApplication::GetAgentEnvironment(bool bUseUefnMode)
```

AST · строки 778–788

```
780 Объявляет — auto AgentEnvironment = MakeUnique<FAgentEnvironment>();
781 Объявляет — auto& Descriptor = AgentEnvironment->Descriptor;
782 Записывает в Descriptor.EnvironmentName значение bUseUefnMode ? TEXT("UEFN") : TEXT("UE")
783 Записывает в Descriptor.EnvironmentVersion значение FEngineVersion::Current().ToString()
784 Записывает в Descriptor.DevOptionsRawJson значение DevOptionsRawJson.IsEmpty() ? TEXT("{}") : DevOptionsRawJson
785 Объявляет — auto& Schema = AgentEnvironment->Schema.Emplace();
786 Записывает в Schema.ToolsetsRawJson значение GetToolsetRegistry().GetToolsetJsonSchemas()
787 Возвращает AgentEnvironment
```

<a id="sym-203758"></a>

## UE::AIAssistant::FWebApplication::BuildPendingFileListOptions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.cpp, строка 790 · function

```
FUpdatePendingFileListOptions UE::AIAssistant::FWebApplication::BuildPendingFileListOptions(const FString & ConversationId,const UTransBuffer * TransactionBuffer)
```

AST · строки 790–812

```
793 Объявляет — FUpdatePendingFileListOptions Options;
794 Вызывает Options.ConversationId.Emplace()
795 Записывает в Options.ConversationId->Id значение ConversationId
796 Записывает в Options.ConversationId->Type значение TEXT("ConversationId")
798 Объявляет — TSet<FString> ModifiedFiles = FTransactionBufferManager::GetFilenamesFromUndoStack(TransactionBuffer);
800 Перебор — for (const FString& Filename : ModifiedFiles)
802   Объявляет — FPendingFileMetadata& FileMetadata = Options.Files.AddDefaulted_GetRef();
803   Записывает в FileMetadata.FullPath значение Filename
805   Записывает в FileMetadata.DisplayName значение FPaths::GetCleanFilename(Filename)
808   Записывает в FileMetadata.Status значение EPendingFileStatus::Modified
811 Возвращает Options
```

<a id="sym-203759"></a>

## UE::AIAssistant::FWebApplication::FWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 45 · prototype

```
UE::AIAssistant::FWebApplication::FWebApplication(TFunction<TSharedPtr<FWebApi> ()> && WebApiFactory,const FString & DevOptionsRawJson=FString ())
```

[Разбор связанной реализации](symbols-0204.md#sym-203701)

Комментарий исходника

```
This *must* be constructed using MakeShared.
```

<a id="sym-203760"></a>

## UE::AIAssistant::FWebApplication::~FWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 49 · prototype

```
UE::AIAssistant::FWebApplication::~FWebApplication()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203761"></a>

## UE::AIAssistant::FWebApplication::FWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 52 · prototype

```
UE::AIAssistant::FWebApplication::FWebApplication(const FWebApplication &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203762"></a>

## UE::AIAssistant::FWebApplication::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 53 · prototype

```
FWebApplication & UE::AIAssistant::FWebApplication::operator =(const FWebApplication &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203763"></a>

## UE::AIAssistant::FWebApplication::FWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 54 · prototype

```
UE::AIAssistant::FWebApplication::FWebApplication(FWebApplication &&)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203764"></a>

## UE::AIAssistant::FWebApplication::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 55 · prototype

```
FWebApplication & UE::AIAssistant::FWebApplication::operator =(FWebApplication &&)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203765"></a>

## UE::AIAssistant::FWebApplication::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 58 · prototype

```
void UE::AIAssistant::FWebApplication::CreateConversation()
```

[Разбор связанной реализации](symbols-0204.md#sym-203702)

Комментарий исходника

```
Create a new conversation.
```

<a id="sym-203766"></a>

## UE::AIAssistant::FWebApplication::AddUserMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 61 · prototype

```
void UE::AIAssistant::FWebApplication::AddUserMessageToConversation(FAddMessageToConversationOptions && Options)
```

[Разбор связанной реализации](symbols-0204.md#sym-203705)

Комментарий исходника

```
Add a user message to the existing conversation.
```

<a id="sym-203767"></a>

## UE::AIAssistant::FWebApplication::UpdatePendingFileList

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 65 · prototype

```
void UE::AIAssistant::FWebApplication::UpdatePendingFileList(FUpdatePendingFileListOptions && Options)
```

[Разбор связанной реализации](symbols-0204.md#sym-203707)

Комментарий исходника

```
Add pending files modified by tool calls to the conversation.
```

<a id="sym-203768"></a>

## UE::AIAssistant::FWebApplication::OnBeforeNavigation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 68 · prototype

```
void UE::AIAssistant::FWebApplication::OnBeforeNavigation(const FString & Url,const FWebNavigationRequest & Request)
```

[Разбор связанной реализации](symbols-0204.md#sym-203709)

Комментарий исходника

```
Should be called before navigation to a new webpage occurs.
```

<a id="sym-203769"></a>

## UE::AIAssistant::FWebApplication::OnPageLoadComplete

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 71 · prototype

```
void UE::AIAssistant::FWebApplication::OnPageLoadComplete()
```

[Разбор связанной реализации](symbols-0204.md#sym-203710)

Комментарий исходника

```
Should be called to notify that a page load is complete.
```

<a id="sym-203770"></a>

## UE::AIAssistant::FWebApplication::OnPageLoadError

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 74 · prototype

```
void UE::AIAssistant::FWebApplication::OnPageLoadError()
```

[Разбор связанной реализации](symbols-0204.md#sym-203712)

Комментарий исходника

```
Notify the application that a page load error occurred.
```

<a id="sym-203771"></a>

## UE::AIAssistant::FWebApplication::GetLoadState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 79 · prototype

```
ELoadState UE::AIAssistant::FWebApplication::GetLoadState() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203713)

Комментарий исходника

```
Get the load state of the application.
If the application enters ELoadState::Error a new instance of this object must be
created to use the application.
```

<a id="sym-203772"></a>

## UE::AIAssistant::FWebApplication::GetAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 82 · prototype

```
TUniquePtr<FAgentEnvironment> UE::AIAssistant::FWebApplication::GetAgentEnvironment(bool bUseUefnMode)
```

[Разбор связанной реализации](symbols-0204.md#sym-203757)

Комментарий исходника

```
Get the current agent environment.
```

<a id="sym-203773"></a>

## UE::AIAssistant::FWebApplication::OnCultureChanged

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 88 · prototype

```
void UE::AIAssistant::FWebApplication::OnCultureChanged()
```

[Разбор связанной реализации](symbols-0204.md#sym-203714)

Комментарий исходника

```
Handle language / culture changed notification.
```

<a id="sym-203774"></a>

## UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 91 · prototype

```
void UE::AIAssistant::FWebApplication::TryUpdateAgentEnvironment(bool bUseUefnMode,bool bForce=false)
```

[Разбор связанной реализации](symbols-0204.md#sym-203716)

Комментарий исходника

```
Update the agent environment exposed to the assistant.
```

<a id="sym-203775"></a>

## UE::AIAssistant::FWebApplication::HandleErrorResult

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 96 · function

```
bool UE::AIAssistant::FWebApplication::HandleErrorResult(const FString & HandlerContext,const TValueOrError<ValueType,FString> & Result)
```

AST · строки 96–110

```
100 Если (Result.HasError())
102   Вызывает UE_LOGF( LogAIAssistant, Error, "JavaScript Execution Failed %ls: '%ls'", *HandlerContext, *Result.GetError())
106   Вызывает ResetState(ELoadState::Error)
107   Возвращает true
109 Возвращает false
```

<a id="sym-203776"></a>

## UE::AIAssistant::FWebApplication::EnsureInitialized

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 113 · prototype

```
void UE::AIAssistant::FWebApplication::EnsureInitialized()
```

[Разбор связанной реализации](symbols-0204.md#sym-203737)

Комментарий исходника

```
Ensure state that needs to lazily initialized is initialized.
```

<a id="sym-203777"></a>

## UE::AIAssistant::FWebApplication::RegisterForConversationUpdates

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 116 · prototype

```
void UE::AIAssistant::FWebApplication::RegisterForConversationUpdates()
```

[Разбор связанной реализации](symbols-0204.md#sym-203740)

Комментарий исходника

```
Register for conversation updates. Called when IsLoaded() becomes true.
```

<a id="sym-203778"></a>

## UE::AIAssistant::FWebApplication::EnsureWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 119 · prototype

```
TSharedPtr<FWebApi> UE::AIAssistant::FWebApplication::EnsureWebApi()
```

[Разбор связанной реализации](symbols-0204.md#sym-203747)

Комментарий исходника

```
Get / create the web API.
```

<a id="sym-203779"></a>

## UE::AIAssistant::FWebApplication::WithWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 127 · prototype

```
bool UE::AIAssistant::FWebApplication::WithWebApi(TFunction<void (FWebApi &)> && UsingWebApi)
```

[Разбор связанной реализации](symbols-0204.md#sym-203748)

Комментарий исходника

```
Ensure the web API is initialized and get a reference to it if possible.
Returns true if the function was executed, false if the web API was not available.

NOTE: The provided reference to the web API is only valid within the current stack
frame. If the web API needs to be accessed later (e.g in a future continuation) it
should be requested again using this method.
```

<a id="sym-203780"></a>

## UE::AIAssistant::FWebApplication::WithWebApiWhenConversationReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 133 · prototype

```
void UE::AIAssistant::FWebApplication::WithWebApiWhenConversationReady(TFunction<void (FWebApi &)> && UsingWebApi)
```

[Разбор связанной реализации](symbols-0204.md#sym-203749)

Комментарий исходника

```
Use the web API when the conversation is ready.
IMPORTANT: See caveats in WithWebApi() documentation.
NOTE: It's possible that UsingWebApi is never called if ConversationReadyExecutor's
queue is flushed.
```

<a id="sym-203781"></a>

## UE::AIAssistant::FWebApplication::ResetConversationState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 137 · prototype

```
void UE::AIAssistant::FWebApplication::ResetConversationState()
```

[Разбор связанной реализации](symbols-0204.md#sym-203751)

Комментарий исходника

```
Reset the conversation state.
```

<a id="sym-203782"></a>

## UE::AIAssistant::FWebApplication::ResetPageState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 140 · prototype

```
void UE::AIAssistant::FWebApplication::ResetPageState()
```

[Разбор связанной реализации](symbols-0204.md#sym-203752)

Комментарий исходника

```
Resets load/conversation state without tearing down the WebApi.
```

<a id="sym-203783"></a>

## UE::AIAssistant::FWebApplication::IsLoaded

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 143 · prototype

```
bool UE::AIAssistant::FWebApplication::IsLoaded() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203754)

Комментарий исходника

```
Whether the assistant application has been loaded.
```

<a id="sym-203784"></a>

## UE::AIAssistant::FWebApplication::ResetState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 147 · prototype

```
void UE::AIAssistant::FWebApplication::ResetState(const TOptional<ELoadState> && NewLoadState=TOptional<ELoadState> ())
```

[Разбор связанной реализации](symbols-0204.md#sym-203753)

Комментарий исходника

```
Reset the application state.
```

<a id="sym-203785"></a>

## UE::AIAssistant::FWebApplication::GetToolsetRegistry

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 150 · prototype

```
UE::ToolsetRegistry::FToolsetRegistry & UE::AIAssistant::FWebApplication::GetToolsetRegistry()
```

[Разбор связанной реализации](symbols-0204.md#sym-203720)

Комментарий исходника

```
Get the toolset registry. This is virtual to allow overriding in tests.
```

<a id="sym-203786"></a>

## UE::AIAssistant::FWebApplication::OnConversationUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 153 · prototype

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FWebApplication::OnConversationUpdate(const FConversationId & ConversationId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203721)

Комментарий исходника

```
Handle updates to the conversation.
```

<a id="sym-203787"></a>

## UE::AIAssistant::FWebApplication::OnPendingFileDecision

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 156 · prototype

```
void UE::AIAssistant::FWebApplication::OnPendingFileDecision(const FOnPendingFileDecisionOptions & Options)
```

[Разбор связанной реализации](symbols-0204.md#sym-203734)

Комментарий исходника

```
Handle pending file decision (accept/reject) from the user.
```

<a id="sym-203788"></a>

## UE::AIAssistant::FWebApplication::OnStopGenerating

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 159 · prototype

```
void UE::AIAssistant::FWebApplication::OnStopGenerating(const FConversationId & ConversationId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203735)

Комментарий исходника

```
Handle stop generating notification from the frontend.
```

<a id="sym-203789"></a>

## UE::AIAssistant::FWebApplication::IsConversationCancelled

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 162 · prototype

```
bool UE::AIAssistant::FWebApplication::IsConversationCancelled(const FString & ConversationId) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203736)

Комментарий исходника

```
Check whether a conversation has been cancelled by the user.
```

<a id="sym-203790"></a>

## UE::AIAssistant::FWebApplication::ProcessMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 165 · prototype

```
bool UE::AIAssistant::FWebApplication::ProcessMessage(const FMessage & Message,const FString & ConversationId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203728)

Комментарий исходника

```
Process a message from the conversation.
```

<a id="sym-203791"></a>

## UE::AIAssistant::FWebApplication::TrackToolResponses

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 169 · prototype

```
void UE::AIAssistant::FWebApplication::TrackToolResponses(const TArray<FMessage> & Messages)
```

[Разбор связанной реализации](symbols-0204.md#sym-203727)

Комментарий исходника

```
Extract all tool call IDs from their responses in a set of messages and store
them in ProcessedToolCallIds.
```

<a id="sym-203792"></a>

## UE::AIAssistant::FWebApplication::ProcessToolCallContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 172 · prototype

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FWebApplication::ProcessToolCallContent(const FToolCallContent & ToolCall,const FString & ConversationId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203732)

Комментарий исходника

```
Process a tool call message.
```

<a id="sym-203793"></a>

## UE::AIAssistant::FWebApplication::BuildPendingFileListOptions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 176 · prototype

```
FUpdatePendingFileListOptions UE::AIAssistant::FWebApplication::BuildPendingFileListOptions(const FString & ConversationId,const UTransBuffer * TransactionBuffer)
```

[Разбор связанной реализации](symbols-0204.md#sym-203758)

Комментарий исходника

```
Build pending file list options from a set of filenames.
```

<a id="sym-203794"></a>

## UE::AIAssistant::FWebApplication::CreateWebApiFactory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebApplication.h, строка 239 · prototype

```
TFunction<TSharedPtr<FWebApi> ()> UE::AIAssistant::FWebApplication::CreateWebApiFactory(IWebJavaScriptExecutor & JavaScriptExecutor,IWebJavaScriptDelegateBinder & JavaScriptDelegateBinder,FSimpleMulticastDelegate & UnbindDelegate)
```

[Разбор связанной реализации](symbols-0204.md#sym-203755)

Комментарий исходника

```
Create a factory for web API instances.
```

<a id="sym-203795"></a>

## SAIAssistantWebBrowser::Construct

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 29 · function

```
void SAIAssistantWebBrowser::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & InParentTab)
```

AST с фрагментами · строки 29–212

```
31 Вызывает verify(InArgs._CurrentConfig.IsValid())
32 Записывает в CurrentConfig значение InArgs._CurrentConfig
34 Объявляет — auto Config = CurrentConfig->Load();
37 Вызывает SAssignNew(WebConnectionWidget, SAIAssistantWebConnectionWidget) .WhenDisconnectedMessage( LOCTEXT("SAIAssistantWebBrowser_NotConnected", "AI Assistant is Not Connected")) .OnRequestConnectionState([this]() -> SAIAssistantWebConnectionWidget::EConnectionState { return GetConnectionState(); }) .OnReconnect_Lambda([this, Config]() -> void { if (WebBrowserWidget.IsValid()) { UE_LOGF(LogAIAssistant, Display, "Reconnecting..."); // Must reload to (1) clear any error page, (2) make sure the correct page is // actually loaded. InitializeWebApplication(); LoadUrl(Config->MainUrl, EOpenBrowserMode::Embedded); } else { UE_LOGF( LogAIAssistant, Error, "Failed to reconnect, web browser widget is not available!"); } })
66 Объявляет — IWebBrowserModule& WebBrowserModule = IWebBrowserModule::Get();
67 Если (!IWebBrowserModule::IsAvailable() || !WebBrowserModule.IsWebModuleAvailable())
69   Вызывает UE_LOGF( LogAIAssistant, Error, "WebBrowserModule is not available! Can't create WebBrowserWindow")
72   Завершает вызов без значения
75 Объявляет — TSharedPtr<IWebBrowserWindow> WebBrowserWindow = WebBrowserModule.GetSingleton()->CreateBrowserWindow(FCreateBrowserWindowSettings());
76 Если (!WebBrowserWindow.IsValid())
78   Вызывает UE_LOGF( LogAIAssistant, Error, "Could not create WebBrowserWindow from WebBrowserModule!")
81   Завершает вызов без значения
86 Фрагмент с неоднозначным синтаксисом — SAssignNew(WebBrowserWidget, SWebBrowser, /*passed to SWebBrowser ctr..*/ WebBrowserWindow) #if
87 Вызывает UE_AIA_SET_INITIAL_URL_VIA_WEB_BROWSER_SLATE_ARG .InitialURL(Config->MainUrl) #endif .ShowControls(false) .ShowErrorMessage(false) // ..suppress showing error pages .Visibility(EVisibility::Visible) .OnBeforeNavigation_Lambda([this](const FString& Url, const FWebNavigationRequest& Request) -> bool { UE_LOGF(LogAIAssistant, Display, "Navigating to %ls", *Url); // 'Navigation' means an attempt to redirect the current browser window. bool bBlockNavigation = false; EnsureWebApplication(); WithWebApplication( [this, &Url, &Request]( TSharedRef<FWebApplication> WebApplication) -> void { WebApplication->OnBeforeNavigation(Url, Request); }); return bBlockNavigation; }) .OnBeforePopup_Lambda([this](/*no const&*/FString Url, /*no const&*/FString Frame) -> bool { UE_LOGF(LogAIAssistant, Display, "Opening %ls in external browser", *Url); // 'Popup' means an attempt to open a new browser window. LoadUrl(Url, EOpenBrowserMode::System); return true; // ..means block navigation in THIS browser }) .OnConsoleMessage_Lambda([]( const FString& Message, const FString& Source, int32 Line, EWebBrowserConsoleLogSeverity WebBrowserConsoleLogSeverity) -> void { // Receives messages from JavaScript. switch (WebBrowserConsoleLogSeverity) { case EWebBrowserConsoleLogSeverity::Error: // fall through. case EWebBrowserConsoleLogSeverity::Fatal: UE_LOGF(LogAIAssistant, Display, "JavaScript Error: '%ls' @ %ls:%d", *Message, *Source, Line); break; case EWebBrowserConsoleLogSeverity::Warning: UE_LOGF(LogAIAssistant, Display, "JavaScript Warning: '%ls' @ %ls:%d", *Message, *Source, Line); break; default: UE_LOGF(LogAIAssistant, Display, "JavaScript: '%ls' @ %ls:%d", *Message, *Source, Line); break; } }) .OnLoadError_Lambda([this]() -> void { UE_LOGF(LogAIAssistant, Error, "Load failed"); if (WebConnectionWidget.IsValid()) { UE_LOGF(LogAIAssistant, Display, "Disconnect web connection widget"); WebConnectionWidget->Disconnect(); } EnsureWebApplication(); WithWebApplication( [this](TSharedRef<FWebApplication> WebApplication) -> void { UE_LOGF(LogAIAssistant, Display, "Attempting to reset"); WebApplication->OnPageLoadError(); }); }) .OnLoadCompleted_Lambda([this]() -> void { WithWebApplication( [this](TSharedRef<FWebApplication> WebApplication) -> void { WebApplication->OnPageLoadComplete(); }); // Set keyboard focus. This makes sure that a blinking cursor will appear in text // boxes that are clicked on. Without this, this isn't always the case.
			// NOTE - Make sure we run this in Game Thread, so FSlateApplication::Get() doesn't // assert. On Mac, the lambda we're in now will often get called from an AppKit thread. { TWeakPtr<SWebBrowser> WebBrowserWidgetWeak = WebBrowserWidget; AsyncTask(ENamedThreads::GameThread, [WebBrowserWidgetWeak]() -> void { // Safety checks, since we can rarely end up here during Editor shutdown. if (const TSharedPtr<SWebBrowser> WebBrowserWidget = WebBrowserWidgetWeak.Pin(); WebBrowserWidget.IsValid() && FSlateApplication::IsInitialized()) { FSlateApplication::Get().SetKeyboardFocus( WebBrowserWidget, EFocusCause::SetDirectly); } }); } })
181 Объявляет — TSharedRef<SWidget> WebBrowserSharedRef = WebBrowserWidget.ToSharedRef();
182 Объявляет — TSharedRef<SWidget> WebConnectionSharedRef = WebConnectionWidget.ToSharedRef();
183 Операция — SAssignNew(WebBrowserOrWebConnectionSwitcherWidget, SWidgetSwitcher) .WidgetIndex_Lambda([this, WebBrowserSharedRef, WebConnectionSharedRef]() -> int32 { auto SelectedWidget = WebConnectionWidget->GetConnectionState() == SAIAssistantWebConnectionWidget::EConnectionState::Connected ? WebBrowserSharedRef : WebConnectionSharedRef; return WebBrowserOrWebConnectionSwitcherWidget->GetWidgetIndex(SelectedWidget); }) +SWidgetSwitcher::Slot() [ WebBrowserSharedRef ] +SWidgetSwitcher::Slot() [ WebConnectionSharedRef ]
202 Операция — ChildSlot [ WebBrowserOrWebConnectionSwitcherWidget.ToSharedRef() ]
208 Ветка препроцессора — #if !UE_AIA_SET_INITIAL_URL_VIA_WEB_BROWSER_SLATE_ARG
209   Вызывает InitializeWebApplication()
210   Вызывает LoadUrl(Config->MainUrl, EOpenBrowserMode::Embedded)
```

<a id="sym-203796"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 41 · function

```
SAIAssistantWebConnectionWidget::EConnectionState SAIAssistantWebBrowser::Construct::__anon07931d3a0102()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Возвращает GetConnectionState()
```

<a id="sym-203797"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 45 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0202()
```

Лямбда AST · строки 45–60

```
44 Захват лямбды — [this, Config]
46 Если (WebBrowserWidget.IsValid())
48   Вызывает UE_LOGF(LogAIAssistant, Display, "Reconnecting...")
51   Вызывает InitializeWebApplication()
52   Вызывает LoadUrl(Config->MainUrl, EOpenBrowserMode::Embedded)
54 Иначе
56   Вызывает UE_LOGF( LogAIAssistant, Error, "Failed to reconnect, web browser widget is not available!")
```

<a id="sym-203798"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 94 · function

```
bool SAIAssistantWebBrowser::Construct::__anon07931d3a0302(const FString& Url, const FWebNavigationRequest& Request)
```

Лямбда AST · строки 94–106

```
93 Захват лямбды — [this]
95 Вызывает UE_LOGF(LogAIAssistant, Display, "Navigating to %ls", *Url)
97 Объявляет — bool bBlockNavigation = false;
98 Вызывает EnsureWebApplication()
99 Вызывает WithWebApplication( [this, &Url, &Request]( TSharedRef<FWebApplication> WebApplication) -> void { WebApplication->OnBeforeNavigation(Url, Request); })
105 Возвращает bBlockNavigation
```

<a id="sym-203799"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0302::__anon07931d3a0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 102 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0302::__anon07931d3a0402( TSharedRef<FWebApplication> WebApplication)
```

Лямбда AST · строки 102–104

```
100 Захват лямбды — [this, &Url, &Request]
103 Вызывает WebApplication->OnBeforeNavigation(Url, Request)
```

<a id="sym-203800"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 108 · function

```
bool SAIAssistantWebBrowser::Construct::__anon07931d3a0502( FString Url, FString Frame)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — [this]
109 Вызывает UE_LOGF(LogAIAssistant, Display, "Opening %ls in external browser", *Url)
111 Вызывает LoadUrl(Url, EOpenBrowserMode::System)
112 Возвращает true
```

<a id="sym-203801"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 117 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0602( const FString& Message, const FString& Source, int32 Line, EWebBrowserConsoleLogSeverity WebBrowserConsoleLogSeverity)
```

Лямбда AST · строки 117–136

```
114 Захват лямбды — []
119 Выбор ветви — switch (WebBrowserConsoleLogSeverity)
121   Ветка EWebBrowserConsoleLogSeverity::Error
123   Ветка EWebBrowserConsoleLogSeverity::Fatal
124     Вызывает UE_LOGF(LogAIAssistant, Display, "JavaScript Error: '%ls' @ %ls:%d", *Message, *Source, Line)
126     Выходит из ближайшего цикла или switch — break;
127   Ветка EWebBrowserConsoleLogSeverity::Warning
128     Вызывает UE_LOGF(LogAIAssistant, Display, "JavaScript Warning: '%ls' @ %ls:%d", *Message, *Source, Line)
130     Выходит из ближайшего цикла или switch — break;
131   Ветка default
132     Вызывает UE_LOGF(LogAIAssistant, Display, "JavaScript: '%ls' @ %ls:%d", *Message, *Source, Line)
134     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-203802"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 138 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0702()
```

Лямбда AST · строки 138–152

```
137 Захват лямбды — [this]
139 Вызывает UE_LOGF(LogAIAssistant, Error, "Load failed")
140 Если (WebConnectionWidget.IsValid())
142   Вызывает UE_LOGF(LogAIAssistant, Display, "Disconnect web connection widget")
143   Вызывает WebConnectionWidget->Disconnect()
145 Вызывает EnsureWebApplication()
146 Вызывает WithWebApplication( [this](TSharedRef<FWebApplication> WebApplication) -> void { UE_LOGF(LogAIAssistant, Display, "Attempting to reset"); WebApplication->OnPageLoadError(); })
```

<a id="sym-203803"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0702::__anon07931d3a0802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 148 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0702::__anon07931d3a0802(TSharedRef<FWebApplication> WebApplication)
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [this]
149 Вызывает UE_LOGF(LogAIAssistant, Display, "Attempting to reset")
150 Вызывает WebApplication->OnPageLoadError()
```

<a id="sym-203804"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 154 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0902()
```

Лямбда AST · строки 154–178

```
153 Захват лямбды — [this]
155 Вызывает WithWebApplication( [this](TSharedRef<FWebApplication> WebApplication) -> void { WebApplication->OnPageLoadComplete(); })
166 Объявляет — TWeakPtr<SWebBrowser> WebBrowserWidgetWeak = WebBrowserWidget;
167 Вызывает AsyncTask(ENamedThreads::GameThread, [WebBrowserWidgetWeak]() -> void { // Safety checks, since we can rarely end up here during Editor shutdown. if (const TSharedPtr<SWebBrowser> WebBrowserWidget = WebBrowserWidgetWeak.Pin(); WebBrowserWidget.IsValid() && FSlateApplication::IsInitialized()) { FSlateApplication::Get().SetKeyboardFocus( WebBrowserWidget, EFocusCause::SetDirectly); } })
```

<a id="sym-203805"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0902::__anon07931d3a0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 157 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0902::__anon07931d3a0a02(TSharedRef<FWebApplication> WebApplication)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [this]
158 Вызывает WebApplication->OnPageLoadComplete()
```

<a id="sym-203806"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0902::__anon07931d3a0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 168 · function

```
void SAIAssistantWebBrowser::Construct::__anon07931d3a0902::__anon07931d3a0b02()
```

Лямбда AST · строки 168–176

```
167 Захват лямбды — [WebBrowserWidgetWeak]
170 Если (const TSharedPtr<SWebBrowser> WebBrowserWidget = WebBrowserWidgetWeak.Pin(); WebBrowserWidget.IsValid() && FSlateApplication::IsInitialized())
173   Вызывает FSlateApplication::Get().SetKeyboardFocus( WebBrowserWidget, EFocusCause::SetDirectly)
```

<a id="sym-203807"></a>

## SAIAssistantWebBrowser::Construct::__anon07931d3a0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 185 · function

```
int32 SAIAssistantWebBrowser::Construct::__anon07931d3a0c02()
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [this, WebBrowserSharedRef, WebConnectionSharedRef]
186 Объявляет — auto SelectedWidget = WebConnectionWidget->GetConnectionState() == SAIAssistantWebConnectionWidget::EConnectionState::Connected ? WebBrowserSharedRef : WebConnectionSharedRef;
190 Возвращает WebBrowserOrWebConnectionSwitcherWidget->GetWidgetIndex(SelectedWidget)
```

<a id="sym-203808"></a>

## SAIAssistantWebBrowser::~SAIAssistantWebBrowser

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 214 · function

```
SAIAssistantWebBrowser::~SAIAssistantWebBrowser()
```

AST · строки 214–223

```
216 Вызывает InitializeWebApplication()
219 Если (WebConnectionWidget.IsValid())
221   Вызывает WebConnectionWidget->StopReconnecting()
```

<a id="sym-203809"></a>

## SAIAssistantWebBrowser::InitializeWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 225 · function

```
void SAIAssistantWebBrowser::InitializeWebApplication()
```

AST · строки 225–233

```
227 Объявляет — UE::TUniqueLock WebApplicationLock(WebApplicationMutex);
228 Если (!CurrentConfig->IsExiting())
230   Записывает в MaybeWebApplication значение CreateWebApplication( *this, *this, CurrentConfig->OnPreExit())
```

<a id="sym-203810"></a>

## SAIAssistantWebBrowser::CreateWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 235 · function

```
TSharedPtr<FWebApplication> SAIAssistantWebBrowser::CreateWebApplication(IWebJavaScriptExecutor & Executor,IWebJavaScriptDelegateBinder & Binder,FSimpleMulticastDelegate & OnPreExit)
```

AST · строки 235–245

```
240 Объявляет — auto Config = CurrentConfig->GetOrLoad();
241 Объявляет — FString DevOptionsRawJson = Config.IsValid() ? Config->DevOptionsRawJson : FString();
242 Возвращает MakeShared<FWebApplication>( FWebApplication::CreateWebApiFactory(Executor, Binder, OnPreExit), DevOptionsRawJson)
```

<a id="sym-203811"></a>

## SAIAssistantWebBrowser::EnsureWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 247 · function

```
void SAIAssistantWebBrowser::EnsureWebApplication()
```

AST · строки 247–251

```
249 Объявляет — UE::TUniqueLock WebApplicationLock(WebApplicationMutex);
250 Если (!MaybeWebApplication)
250   Вызывает InitializeWebApplication()
```

<a id="sym-203812"></a>

## SAIAssistantWebBrowser::WithWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 253 · function

```
void SAIAssistantWebBrowser::WithWebApplication(TFunction<void (TSharedRef<FWebApplication>)> && UsingWebApplication,bool bCheckUsingWebApplicationIsCalled) const
```

AST · строки 253–267

```
257 Объявляет — UE::TUniqueLock WebApplicationLock(WebApplicationMutex);
258 Объявляет — bool bIsExiting = CurrentConfig->IsExiting();
259 Если (!bIsExiting && MaybeWebApplication.IsValid())
261   Вызывает UsingWebApplication(MaybeWebApplication.ToSharedRef())
263 Иначе
265   Вызывает check(!bCheckUsingWebApplicationIsCalled || bIsExiting)
```

<a id="sym-203813"></a>

## SAIAssistantWebBrowser::LoadUrl

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 269 · function

```
void SAIAssistantWebBrowser::LoadUrl(const FString & Url,EOpenBrowserMode Mode) const
```

AST · строки 269–292

```
271 Выбор ветви — switch (Mode)
273   Ветка EOpenBrowserMode::System
275     Объявляет — FString ErrorString;
276     Вызывает FPlatformProcess::LaunchURL(*Url, TEXT(""), &ErrorString)
277     Если (!ErrorString.IsEmpty())
279       Вызывает UE_LOGF( LogAIAssistant, Error, "%s() - Could not open URL '%ls' - '%ls'.", __func__, *Url, *ErrorString)
283     Выходит из ближайшего цикла или switch — break;
285   Ветка EOpenBrowserMode::Embedded
287     Вызывает check(WebBrowserWidget)
288     Вызывает WebBrowserWidget->LoadURL(Url)
289     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-203814"></a>

## SAIAssistantWebBrowser::ExecuteJavaScript

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 294 · function

```
void SAIAssistantWebBrowser::ExecuteJavaScript(const FString & JavaScript)
```

AST · строки 294–298

```
296 Вызывает check(WebBrowserWidget)
297 Вызывает WebBrowserWidget->ExecuteJavascript(JavaScript)
```

<a id="sym-203815"></a>

## SAIAssistantWebBrowser::BindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 300 · function

```
void SAIAssistantWebBrowser::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 300–304

```
302 Вызывает check(WebBrowserWidget)
303 Вызывает WebBrowserWidget->BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-203816"></a>

## SAIAssistantWebBrowser::UnbindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 306 · function

```
void SAIAssistantWebBrowser::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 306–310

```
308 Вызывает check(WebBrowserWidget)
309 Вызывает WebBrowserWidget->UnbindUObject(Name, Object, bIsPermanent)
```

<a id="sym-203817"></a>

## SAIAssistantWebBrowser::OnKeyDown

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 312 · function

```
FReply SAIAssistantWebBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает FReply::Handled()
```

<a id="sym-203818"></a>

## SAIAssistantWebBrowser::OnKeyUp

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 317 · function

```
FReply SAIAssistantWebBrowser::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает FReply::Handled()
```

<a id="sym-203819"></a>

## SAIAssistantWebBrowser::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 322 · function

```
void SAIAssistantWebBrowser::CreateConversation()
```

AST · строки 322–329

```
324 Вызывает WithWebApplication( [](TSharedRef<FWebApplication> WebApplication) -> void { WebApplication->CreateConversation(); })
```

<a id="sym-203820"></a>

## SAIAssistantWebBrowser::CreateConversation::__anon07931d3a0d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 326 · function

```
void SAIAssistantWebBrowser::CreateConversation::__anon07931d3a0d02(TSharedRef<FWebApplication> WebApplication)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — []
327 Вызывает WebApplication->CreateConversation()
```

<a id="sym-203821"></a>

## SAIAssistantWebBrowser::AddUserMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 331 · function

```
void SAIAssistantWebBrowser::AddUserMessageToConversation(const FString & VisiblePrompt,const FString & HiddenContext)
```

AST · строки 331–340

```
334 Вызывает WithWebApplication( [&VisiblePrompt, &HiddenContext](TSharedRef<FWebApplication> WebApplication) -> void { WebApplication->AddUserMessageToConversation( CreateUserMessage(VisiblePrompt, HiddenContext)); })
```

<a id="sym-203822"></a>

## SAIAssistantWebBrowser::AddUserMessageToConversation::__anon07931d3a0e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 336 · function

```
void SAIAssistantWebBrowser::AddUserMessageToConversation::__anon07931d3a0e02(TSharedRef<FWebApplication> WebApplication)
```

Лямбда AST · строки 336–339

```
335 Захват лямбды — [&VisiblePrompt, &HiddenContext]
337 Вызывает WebApplication->AddUserMessageToConversation( CreateUserMessage(VisiblePrompt, HiddenContext))
```

<a id="sym-203823"></a>

## SAIAssistantWebBrowser::GetConnectionState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 342 · function

```
SAIAssistantWebConnectionWidget::EConnectionState SAIAssistantWebBrowser::GetConnectionState() const
```

AST · строки 342–367

```
344 Объявляет — SAIAssistantWebConnectionWidget::EConnectionState ConnectionState = SAIAssistantWebConnectionWidget::EConnectionState::Reconnecting;
346 Вызывает WithWebApplication( [&ConnectionState](TSharedRef<FWebApplication> WebApplication) -> void { switch (WebApplication->GetLoadState()) { case FWebApplication::ELoadState::NotLoaded: ConnectionState = SAIAssistantWebConnectionWidget::EConnectionState::Reconnecting; break; case FWebApplication::ELoadState::Error: ConnectionState = SAIAssistantWebConnectionWidget::EConnectionState::Disconnected; break; case FWebApplication::ELoadState::Complete: ConnectionState = SAIAssistantWebConnectionWidget::EConnectionState::Connected; break; } }, false)
366 Возвращает ConnectionState
```

<a id="sym-203824"></a>

## SAIAssistantWebBrowser::GetConnectionState::__anon07931d3a0f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.cpp, строка 348 · function

```
void SAIAssistantWebBrowser::GetConnectionState::__anon07931d3a0f02(TSharedRef<FWebApplication> WebApplication)
```

Лямбда AST · строки 348–364

```
347 Захват лямбды — [&ConnectionState]
349 Выбор ветви — switch (WebApplication->GetLoadState())
351   Ветка FWebApplication::ELoadState::NotLoaded
352     Записывает в ConnectionState значение SAIAssistantWebConnectionWidget::EConnectionState::Reconnecting
354     Выходит из ближайшего цикла или switch — break;
355   Ветка FWebApplication::ELoadState::Error
356     Записывает в ConnectionState значение SAIAssistantWebConnectionWidget::EConnectionState::Disconnected
358     Выходит из ближайшего цикла или switch — break;
359   Ветка FWebApplication::ELoadState::Complete
360     Записывает в ConnectionState значение SAIAssistantWebConnectionWidget::EConnectionState::Connected
362     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-203825"></a>

## SAIAssistantWebBrowser::SLATE_BEGIN_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 49 · function

```
SAIAssistantWebBrowser::SLATE_BEGIN_ARGS(SAIAssistantWebBrowser)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-203826"></a>

## SAIAssistantWebBrowser::SLATE_ARGUMENT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 51 · prototype

```
SAIAssistantWebBrowser::SLATE_ARGUMENT(TSharedPtr<UE::AIAssistant::FCurrentConfig>,CurrentConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
This *must* be set to construct this widget.
```

<a id="sym-203827"></a>

## SAIAssistantWebBrowser::SLATE_END_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 52 · prototype

```
SAIAssistantWebBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-203828"></a>

## SAIAssistantWebBrowser::~SAIAssistantWebBrowser

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 56 · prototype

```
SAIAssistantWebBrowser::~SAIAssistantWebBrowser()
```

[Разбор связанной реализации](symbols-0204.md#sym-203808)

<a id="sym-203829"></a>

## SAIAssistantWebBrowser::LoadUrl

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 62 · prototype

```
void SAIAssistantWebBrowser::LoadUrl(const FString & Url,UE::AIAssistant::EOpenBrowserMode Mode) const
```

Комментарий исходника

```
Loads a URL.
@param Url Url to load.
@param Mode Where to open the URL.
```

<a id="sym-203830"></a>

## SAIAssistantWebBrowser::ExecuteJavaScript

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 68 · prototype

```
void SAIAssistantWebBrowser::ExecuteJavaScript(const FString & JavaScript)
```

[Разбор связанной реализации](symbols-0204.md#sym-203814)

Комментарий исходника

```
JavaScript string to immediately execute in the web browser.
@param JavaScript
```

<a id="sym-203831"></a>

## SAIAssistantWebBrowser::BindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 71 · prototype

```
void SAIAssistantWebBrowser::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-0204.md#sym-203815)

Комментарий исходника

```
See IWebBrowserWindow::BindUObject() / IWebBrowserWindow::UnbindUObject().
```

<a id="sym-203832"></a>

## SAIAssistantWebBrowser::UnbindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 72 · prototype

```
void SAIAssistantWebBrowser::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-0204.md#sym-203816)

<a id="sym-203833"></a>

## SAIAssistantWebBrowser::OnKeyDown

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 75 · prototype

```
FReply SAIAssistantWebBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0204.md#sym-203817)

Комментарий исходника

```
Treat all keys as handled by this widget when it has focus. This prevents hotkeys from firing when users chat with the assistant.
```

<a id="sym-203834"></a>

## SAIAssistantWebBrowser::OnKeyUp

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 76 · prototype

```
FReply SAIAssistantWebBrowser::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0204.md#sym-203818)

<a id="sym-203835"></a>

## SAIAssistantWebBrowser::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 82 · prototype

```
void SAIAssistantWebBrowser::CreateConversation()
```

[Разбор связанной реализации](symbols-0204.md#sym-203819)

Комментарий исходника

```
Asynchronously create a new conversation.
```

<a id="sym-203836"></a>

## SAIAssistantWebBrowser::AddUserMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 87 · prototype

```
void SAIAssistantWebBrowser::AddUserMessageToConversation(const FString & VisiblePrompt,const FString & HiddenContext=FString ())
```

[Разбор связанной реализации](symbols-0204.md#sym-203821)

Комментарий исходника

```
Add a message to the existing conversation.
If a new conversation is being currently being created, clear enqueued messages and
enqueue the specified message.
```

<a id="sym-203837"></a>

## SAIAssistantWebBrowser::CreateWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 93 · prototype

```
TSharedPtr<UE::AIAssistant::FWebApplication> SAIAssistantWebBrowser::CreateWebApplication(UE::AIAssistant::IWebJavaScriptExecutor & Executor,UE::AIAssistant::IWebJavaScriptDelegateBinder & Binder,FSimpleMulticastDelegate & OnPreExit)
```

Комментарий исходника

```
Create the WebApplication for this browser. Override to provide a custom
WebApplication subclass (e.g. for testing).
```

<a id="sym-203838"></a>

## SAIAssistantWebBrowser::InitializeWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 101 · prototype

```
void SAIAssistantWebBrowser::InitializeWebApplication()
```

[Разбор связанной реализации](symbols-0204.md#sym-203809)

Комментарий исходника

```
Initialize this object to its initial state.
This is used on construction and when reloading the page after the system has gone offline.
```

<a id="sym-203839"></a>

## SAIAssistantWebBrowser::EnsureWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 104 · prototype

```
void SAIAssistantWebBrowser::EnsureWebApplication()
```

[Разбор связанной реализации](symbols-0204.md#sym-203811)

Комментарий исходника

```
Initialize the web application if it's not already initialized.
```

<a id="sym-203840"></a>

## SAIAssistantWebBrowser::WithWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 110 · prototype

```
void SAIAssistantWebBrowser::WithWebApplication(TFunction<void (TSharedRef<UE::AIAssistant::FWebApplication>)> && UsingWebApplication,bool bCheckUsingWebApplicationIsCalled=true) const
```

Комментарий исходника

```
Get a reference to the current web application, if it's valid.
If the reference is not valid and the editor is not shutting down,
assert / check on if bCheckUsingWebApplicationIsCalled is true.
When the editor is shutting down UsingWebApplication will not be called.
```

<a id="sym-203841"></a>

## SAIAssistantWebBrowser::GetConnectionState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebBrowser.h, строка 115 · prototype

```
SAIAssistantWebConnectionWidget::EConnectionState SAIAssistantWebBrowser::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203823)

Комментарий исходника

```
Get the current connection state.
```

<a id="sym-203842"></a>

## SAIAssistantWebConnectionWidget::Construct

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 29 · function

```
void SAIAssistantWebConnectionWidget::Construct(const FArguments & InArgs)
```

AST · строки 29–133

```
31 Записывает в bUseReconnectingTicker значение InArgs._bUseReconnectingTicker
32 Записывает в OnConnectedDelegate значение InArgs._OnConnected
33 Записывает в OnDisconnectedDelegate значение InArgs._OnDisconnected
34 Записывает в OnReconnectDelegate значение InArgs._OnReconnect
35 Записывает в OnRequestConnectionStateFunction значение InArgs._OnRequestConnectionState
39 Если (LastReconnectAttemptSeconds <= 0.0)
41   Записывает в LastReconnectAttemptSeconds значение FPlatformTime::Seconds() - ReconnectingTickerCheckPeriodSeconds
45 Объявляет — auto IsReconnectWaiting = [this]() -> bool { return ((FPlatformTime::Seconds() - LastReconnectAttemptSeconds) < ReconnectingTickerCheckPeriodSeconds); };
51 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .MaxDesiredWidth(800.0f) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) .BorderImage(FAppStyle::GetBrush("HomeScreen.NoInternet.Border")) .Padding(16.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(24.0f) .HeightOverride(24.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this, IsReconnectWaiting]() -> int32 { return (ConnectionState == EConnectionState::Reconnecting || IsReconnectWaiting() ? 1 : 0); }) + SWidgetSwitcher::Slot() [ SNew(SImage) .Image(FAppStyle::GetBrush("HomeScreen.NoInternet.Icon")) ] + SWidgetSwitcher::Slot() [ SNew(SCircularThrobber) .NumPieces(8) .Period(1.2f) .Radius(12.0f) ] ] ] + SVerticalBox::Slot() .FillHeight(0.5f) .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(InArgs._WhenDisconnectedMessage) .ColorAndOpacity(FStyleColors::White) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SButton) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HomeScreen.MyFolderButton") .Text(LOCTEXT("AIAssistantWebConnection_Reconnect", "Reconnect")) .IsEnabled_Lambda([this, IsReconnectWaiting]() -> bool { return ((ConnectionState == EConnectionState::Disconnected) && !IsReconnectWaiting()); }) .OnClicked_Lambda([this]() -> FReply { StartReconnecting(); return FReply::Handled(); }) ] ] ] ] ] ]
```

<a id="sym-203843"></a>

## SAIAssistantWebConnectionWidget::Construct::__anona490084a0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 46 · function

```
bool SAIAssistantWebConnectionWidget::Construct::__anona490084a0102()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this]
47 Возвращает ((FPlatformTime::Seconds() - LastReconnectAttemptSeconds) < ReconnectingTickerCheckPeriodSeconds)
```

<a id="sym-203844"></a>

## SAIAssistantWebConnectionWidget::Construct::__anona490084a0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 84 · function

```
int32 SAIAssistantWebConnectionWidget::Construct::__anona490084a0202()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this, IsReconnectWaiting]
85 Возвращает (ConnectionState == EConnectionState::Reconnecting || IsReconnectWaiting() ? 1 : 0)
```

<a id="sym-203845"></a>

## SAIAssistantWebConnectionWidget::Construct::__anona490084a0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 118 · function

```
bool SAIAssistantWebConnectionWidget::Construct::__anona490084a0302()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this, IsReconnectWaiting]
119 Возвращает ((ConnectionState == EConnectionState::Disconnected) && !IsReconnectWaiting())
```

<a id="sym-203846"></a>

## SAIAssistantWebConnectionWidget::Construct::__anona490084a0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 122 · function

```
FReply SAIAssistantWebConnectionWidget::Construct::__anona490084a0402()
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [this]
123 Вызывает StartReconnecting()
125 Возвращает FReply::Handled()
```

<a id="sym-203847"></a>

## SAIAssistantWebConnectionWidget::GetConnectionState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 136 · function

```
SAIAssistantWebConnectionWidget::EConnectionState SAIAssistantWebConnectionWidget::GetConnectionState() const
```

AST · строки 136–139

```
138 Возвращает ConnectionState
```

<a id="sym-203848"></a>

## SAIAssistantWebConnectionWidget::Disconnect

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 142 · function

```
void SAIAssistantWebConnectionWidget::Disconnect()
```

AST · строки 142–154

```
144 Если (ConnectionState == EConnectionState::Disconnected)
146   Завершает вызов без значения
150 Вызывает StopReconnecting()
152 Записывает в ConnectionState значение EConnectionState::Disconnected
153 Вызывает OnDisconnectedDelegate.ExecuteIfBound()
```

<a id="sym-203849"></a>

## SAIAssistantWebConnectionWidget::StartReconnecting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 157 · function

```
void SAIAssistantWebConnectionWidget::StartReconnecting()
```

AST · строки 157–176

```
159 Если (ConnectionState == EConnectionState::Connected || ConnectionState == EConnectionState::Reconnecting)
161   Завершает вызов без значения
165 Записывает в LastReconnectAttemptSeconds значение FPlatformTime::Seconds()
167 Если (bUseReconnectingTicker)
169   Записывает в ReconnectingTicker значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSP(this, &SAIAssistantWebConnectionWidget::ReceiveReconnectingTickerUpdate), ReconnectingTickerCheckPeriodSeconds)
174 Записывает в ConnectionState значение EConnectionState::Reconnecting
175 Вызывает OnReconnectDelegate.ExecuteIfBound()
```

<a id="sym-203850"></a>

## SAIAssistantWebConnectionWidget::StopReconnecting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 179 · function

```
void SAIAssistantWebConnectionWidget::StopReconnecting()
```

AST · строки 179–194

```
181 Если (ConnectionState != EConnectionState::Reconnecting)
183   Завершает вызов без значения
187 Если (ReconnectingTicker.IsValid())
189   Вызывает FTSTicker::RemoveTicker(ReconnectingTicker)
190   Вызывает ReconnectingTicker.Reset()
```

<a id="sym-203851"></a>

## SAIAssistantWebConnectionWidget::UpdateReconnecting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 197 · function

```
void SAIAssistantWebConnectionWidget::UpdateReconnecting()
```

AST · строки 197–219

```
199 Если (ConnectionState == EConnectionState::Connected || ConnectionState == EConnectionState::Disconnected)
201   Завершает вызов без значения
204 Если (const EConnectionState RequestedConnectionState = (OnRequestConnectionStateFunction ? OnRequestConnectionStateFunction() : EConnectionState::Connected); RequestedConnectionState == EConnectionState::Connected)
207   Вызывает StopReconnecting()
209   Записывает в ConnectionState значение EConnectionState::Connected
210   Вызывает OnConnectedDelegate.ExecuteIfBound()
212 Иначе
212   Если (RequestedConnectionState == EConnectionState::Disconnected)
214     Вызывает StopReconnecting()
216     Записывает в ConnectionState значение EConnectionState::Disconnected
217     Вызывает OnDisconnectedDelegate.ExecuteIfBound()
```

<a id="sym-203852"></a>

## SAIAssistantWebConnectionWidget::ReceiveReconnectingTickerUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.cpp, строка 222 · function

```
bool SAIAssistantWebConnectionWidget::ReceiveReconnectingTickerUpdate(float DeltaTime)
```

AST · строки 222–227

```
224 Вызывает UpdateReconnecting()
226 Возвращает (ConnectionState == EConnectionState::Reconnecting)
```

<a id="sym-203853"></a>

## SAIAssistantWebConnectionWidget::DECLARE_DELEGATE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 24 · prototype

```
SAIAssistantWebConnectionWidget::DECLARE_DELEGATE(FOnConnected)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-203854"></a>

## SAIAssistantWebConnectionWidget::DECLARE_DELEGATE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 25 · prototype

```
SAIAssistantWebConnectionWidget::DECLARE_DELEGATE(FOnDisconnected)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisconnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-203855"></a>

## SAIAssistantWebConnectionWidget::DECLARE_DELEGATE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 26 · prototype

```
SAIAssistantWebConnectionWidget::DECLARE_DELEGATE(FOnReconnect)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReconnect). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-203856"></a>

## SAIAssistantWebConnectionWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 40 · function

```
SAIAssistantWebConnectionWidget::SLATE_BEGIN_ARGS(SAIAssistantWebConnectionWidget)
```

AST · строки 40–44

```
40 Инициализирует — : _WhenDisconnectedMessage(LOCTEXT("AIAssistantWebConnection_NoInternetConnection", "No Internet Connection")), _bUseReconnectingTicker(true)
43 Пустое тело функции.
```

<a id="sym-203857"></a>

## SAIAssistantWebConnectionWidget::SLATE_ARGUMENT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 45 · prototype

```
SAIAssistantWebConnectionWidget::SLATE_ARGUMENT(FText,WhenDisconnectedMessage)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-203858"></a>

## SAIAssistantWebConnectionWidget::GetConnectionState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 60 · prototype

```
EConnectionState SAIAssistantWebConnectionWidget::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203847)

Комментарий исходника

```
@return The current connection state.
```

<a id="sym-203859"></a>

## SAIAssistantWebConnectionWidget::Disconnect

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 65 · prototype

```
void SAIAssistantWebConnectionWidget::Disconnect()
```

[Разбор связанной реализации](symbols-0204.md#sym-203848)

Комментарий исходника

```
Force disconnected state.
```

<a id="sym-203860"></a>

## SAIAssistantWebConnectionWidget::StartReconnecting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 70 · prototype

```
void SAIAssistantWebConnectionWidget::StartReconnecting()
```

[Разбор связанной реализации](symbols-0204.md#sym-203849)

Комментарий исходника

```
Start attempt to acquire connected state.
```

<a id="sym-203861"></a>

## SAIAssistantWebConnectionWidget::StopReconnecting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 75 · prototype

```
void SAIAssistantWebConnectionWidget::StopReconnecting()
```

[Разбор связанной реализации](symbols-0204.md#sym-203850)

Комментарий исходника

```
Stop attempting to acquire connected state.
```

<a id="sym-203862"></a>

## SAIAssistantWebConnectionWidget::UpdateReconnecting

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 80 · prototype

```
void SAIAssistantWebConnectionWidget::UpdateReconnecting()
```

[Разбор связанной реализации](symbols-0204.md#sym-203851)

Комментарий исходника

```
Update to check reconnection. Should probably only call this if not using the reconnecting ticker, which calls this automatically.
```

<a id="sym-203863"></a>

## SAIAssistantWebConnectionWidget::ReceiveReconnectingTickerUpdate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebConnectionWidget.h, строка 86 · prototype

```
bool SAIAssistantWebConnectionWidget::ReceiveReconnectingTickerUpdate(float DeltaTime)
```

[Разбор связанной реализации](symbols-0204.md#sym-203852)

<a id="sym-203864"></a>

## UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::FScopedWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.cpp, строка 10 · function

```
UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::FScopedWebJavaScriptDelegateBinder(IWebJavaScriptDelegateBinder & Binder,const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 10–20

```
12 Инициализирует — : WebJavaScriptDelegateBinder(Binder), BoundObjectName(Name), BoundObject(Object), bIsPermanentBinding(bIsPermanent)
18 Вызывает WebJavaScriptDelegateBinder.BindUObject( BoundObjectName, BoundObject, bIsPermanentBinding)
```

<a id="sym-203865"></a>

## UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::~FScopedWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.cpp, строка 22 · function

```
UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::~FScopedWebJavaScriptDelegateBinder()
```

Передаёт управление WebJavaScriptDelegateBinder.UnbindUObject с аргументами  BoundObjectName, BoundObject, bIsPermanentBinding. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
24 Вызывает WebJavaScriptDelegateBinder.UnbindUObject( BoundObjectName, BoundObject, bIsPermanentBinding)
```

<a id="sym-203866"></a>

## UE::AIAssistant::IWebJavaScriptDelegateBinder::~IWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 14 · prototype

```
UE::AIAssistant::IWebJavaScriptDelegateBinder::~IWebJavaScriptDelegateBinder()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203867"></a>

## UE::AIAssistant::IWebJavaScriptDelegateBinder::BindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 20 · prototype

```
void UE::AIAssistant::IWebJavaScriptDelegateBinder::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203868"></a>

## UE::AIAssistant::IWebJavaScriptDelegateBinder::UnbindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 25 · prototype

```
void UE::AIAssistant::IWebJavaScriptDelegateBinder::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203869"></a>

## UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::FScopedWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 33 · prototype

```
UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::FScopedWebJavaScriptDelegateBinder(IWebJavaScriptDelegateBinder & Binder,const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-0204.md#sym-203864)

<a id="sym-203870"></a>

## UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::FScopedWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 38 · prototype

```
UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::FScopedWebJavaScriptDelegateBinder(const FScopedWebJavaScriptDelegateBinder &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-203871"></a>

## UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 39 · prototype

```
FScopedWebJavaScriptDelegateBinder & UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::operator =(const FScopedWebJavaScriptDelegateBinder &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-203872"></a>

## UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::~FScopedWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptDelegateBinder.h, строка 42 · prototype

```
UE::AIAssistant::FScopedWebJavaScriptDelegateBinder::~FScopedWebJavaScriptDelegateBinder()
```

[Разбор связанной реализации](symbols-0204.md#sym-203865)

<a id="sym-203873"></a>

## UE::AIAssistant::IWebJavaScriptExecutor::~IWebJavaScriptExecutor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptExecutor.h, строка 12 · prototype

```
UE::AIAssistant::IWebJavaScriptExecutor::~IWebJavaScriptExecutor()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-203874"></a>

## UE::AIAssistant::IWebJavaScriptExecutor::ExecuteJavaScript

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptExecutor.h, строка 17 · prototype

```
void UE::AIAssistant::IWebJavaScriptExecutor::ExecuteJavaScript(const FString & JavaScriptText)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-203875"></a>

## UAIAssistantWebJavaScriptResultDelegate::Bind

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 16 · function

```
void UAIAssistantWebJavaScriptResultDelegate::Bind(UE::AIAssistant::IWebJavaScriptDelegateBinder & WebJavaScriptDelegateBinder,FSimpleMulticastDelegate & UnbindDelegate)
```

AST · строки 16–26

```
20 Вызывает ScopedWebJavaScriptDelegateBinder.Emplace( WebJavaScriptDelegateBinder, GetName(), this, true /* bIsPermanent */)
22 Записывает в OnPreExitDelegateHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( UnbindDelegate, UnbindDelegate.AddUObject( this, &UAIAssistantWebJavaScriptResultDelegate::Unbind))
```

<a id="sym-203876"></a>

## UAIAssistantWebJavaScriptResultDelegate::Unbind

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 28 · function

```
void UAIAssistantWebJavaScriptResultDelegate::Unbind()
```

AST · строки 28–33

```
30 Вызывает ScopedWebJavaScriptDelegateBinder.Reset()
31 Вызывает CompleteAllPendingPromises()
32 Вызывает OnPreExitDelegateHandle.Reset()
```

<a id="sym-203877"></a>

## UAIAssistantWebJavaScriptResultDelegate::CreateHandlerId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 35 · function

```
FString UAIAssistantWebJavaScriptResultDelegate::CreateHandlerId()
```

AST · строки 35–38

```
37 Возвращает FGuid::NewGuid().ToString(EGuidFormats::DigitsLower)
```

<a id="sym-203878"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerWithId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 40 · function

```
void UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerWithId(FResultHandler && Handler,const FString & HandlerId)
```

AST · строки 40–45

```
43 Объявляет — UE::TUniqueLock Lock(ResultHandlersByIdLock);
44 Вызывает ResultHandlersById.Emplace(HandlerId, MakeShared<FResultHandler>(MoveTemp(Handler)))
```

<a id="sym-203879"></a>

## UAIAssistantWebJavaScriptResultDelegate::UnregisterResultHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 47 · function

```
void UAIAssistantWebJavaScriptResultDelegate::UnregisterResultHandler(const FString & HandlerId)
```

AST · строки 47–51

```
49 Объявляет — UE::TUniqueLock Lock(ResultHandlersByIdLock);
50 Вызывает ResultHandlersById.Remove(HandlerId)
```

<a id="sym-203880"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 53 · function

```
FString UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandler(FResultHandler && Handler)
```

AST · строки 53–58

```
55 Объявляет — FString HandlerId = CreateHandlerId();
56 Вызывает RegisterResultHandlerWithId(MoveTemp(Handler), HandlerId)
57 Возвращает HandlerId
```

<a id="sym-203881"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForFuture

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 61 · function

```
TPair<FString,TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult>> UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForFuture()
```

AST · строки 61–73

```
63 Объявляет — FString HandlerId = CreateHandlerId();
64 Объявляет — TFuture<FResult> Future = CreatePromiseAndGetFuture(HandlerId);
65 Вызывает RegisterResultHandlerWithId( [this](FResultHandlerContext&& ResultHandlerContext) mutable -> EHandlerStatus { TryCompletePendingPromise(MoveTemp(ResultHandlerContext)); return EHandlerStatus::Unregister; }, HandlerId)
72 Возвращает TPair<FString, TFuture<FResult>>(MoveTemp(HandlerId), MoveTemp(Future))
```

<a id="sym-203882"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForFuture::__anon504504e70102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 67 · function

```
UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForFuture::__anon504504e70102(FResultHandlerContext&& ResultHandlerContext)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [this]
68 Вызывает TryCompletePendingPromise(MoveTemp(ResultHandlerContext))
69 Возвращает EHandlerStatus::Unregister
```

<a id="sym-203883"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 75 · function

```
FString UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForCallback(TFunction<EHandlerStatus (FResult)> Callback)
```

AST · строки 75–87

```
78 Объявляет — FString HandlerId = CreateHandlerId();
79 Вызывает RegisterResultHandlerWithId( [Callback=MoveTemp(Callback)](FResultHandlerContext ResultHandlerContext) mutable -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { return Callback(MoveTemp(ResultHandlerContext)); }, HandlerId)
86 Возвращает HandlerId
```

<a id="sym-203884"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForCallback::__anon504504e70202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 82 · function

```
UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForCallback::__anon504504e70202(FResultHandlerContext ResultHandlerContext)
```

Лямбда AST · строки 82–84

```
80 Захват лямбды — [Callback=MoveTemp(Callback)]
83 Возвращает Callback(MoveTemp(ResultHandlerContext))
```

<a id="sym-203885"></a>

## UAIAssistantWebJavaScriptResultDelegate::HandleResult

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 89 · function

```
void UAIAssistantWebJavaScriptResultDelegate::HandleResult(const FString & HandlerId,const FString & ResultJson,bool bResultJsonIsError)
```

AST · строки 89–105

```
92 Объявляет — TSharedPtr<FResultHandler> Handler;
94 Объявляет — UE::TUniqueLock Lock(ResultHandlersByIdLock);
95 Объявляет — TSharedPtr<FResultHandler>* HandlerPtrPtr = ResultHandlersById.Find(HandlerId);
96 Если (!HandlerPtrPtr)
96   Завершает вызов без значения
97 Записывает в Handler значение *HandlerPtrPtr
99 Объявляет — EHandlerStatus Result = (*Handler)(FResultHandlerContext{ { ResultJson, bResultJsonIsError }, HandlerId });
101 Если (Result == EHandlerStatus::Unregister)
103   Вызывает UnregisterResultHandler(HandlerId)
```

<a id="sym-203886"></a>

## UAIAssistantWebJavaScriptResultDelegate::FormatJavaScriptHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 107 · function

```
FString UAIAssistantWebJavaScriptResultDelegate::FormatJavaScriptHandler(const FString & HandlerId) const
```

AST · строки 107–115

```
109 Возвращает FString::Printf( TEXT(R"js(window.ue.%s.%s("%s", JSON.stringify({0}), {1});)js"), *GetName(), *GET_FUNCTION_NAME_CHECKED( UAIAssistantWebJavaScriptResultDelegate, HandleResult).ToString().ToLower(), *HandlerId)
```

<a id="sym-203887"></a>

## UAIAssistantWebJavaScriptResultDelegate::GetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 117 · function

```
const FString & UAIAssistantWebJavaScriptResultDelegate::GetName() const
```

Границы Ctags · строки 117–127

```
119 Объявляет — UE::TUniqueLock Lock(NameLock);
120 Если (Name.IsEmpty())
122   Записывает в Name значение FString::Printf( TEXT("%s_%s"), *BaseName, *FGuid::NewGuid().ToString(EGuidFormats::DigitsLower))
126 Возвращает Name
```

<a id="sym-203888"></a>

## UAIAssistantWebJavaScriptResultDelegate::BeginDestroy

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 129 · function

```
void UAIAssistantWebJavaScriptResultDelegate::BeginDestroy()
```

AST · строки 129–133

```
131 Вызывает Super::BeginDestroy()
132 Вызывает Unbind()
```

<a id="sym-203889"></a>

## UAIAssistantWebJavaScriptResultDelegate::CompleteAllPendingPromises

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 135 · function

```
void UAIAssistantWebJavaScriptResultDelegate::CompleteAllPendingPromises()
```

AST · строки 135–143

```
137 Объявляет — UE::TUniqueLock Lock(PendingPromisesByIdLock);
138 Перебор — for (auto& HandlerIdAndPromise : PendingPromisesById)
140   Вызывает HandlerIdAndPromise.Value.SetValue(FResult{ CanceledError, true })
142 Вызывает PendingPromisesById.Empty()
```

<a id="sym-203890"></a>

## UAIAssistantWebJavaScriptResultDelegate::CreatePromiseAndGetFuture

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 146 · function

```
TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult> UAIAssistantWebJavaScriptResultDelegate::CreatePromiseAndGetFuture(const FString & HandlerId)
```

AST · строки 146–151

```
149 Объявляет — UE::TUniqueLock Lock(PendingPromisesByIdLock);
150 Возвращает PendingPromisesById.Add(HandlerId).GetFuture()
```

<a id="sym-203891"></a>

## UAIAssistantWebJavaScriptResultDelegate::TryCompletePendingPromise

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.cpp, строка 153 · function

```
void UAIAssistantWebJavaScriptResultDelegate::TryCompletePendingPromise(FResultHandlerContext && ResultHandlerContext)
```

AST · строки 153–175

```
156 Объявляет — bool bFulfillPromise = false;
157 Объявляет — TPromise<FResult> PromiseToFulfill;
159 Объявляет — UE::TUniqueLock Lock(PendingPromisesByIdLock);
160 Объявляет — FString HandlerId = ResultHandlerContext.HandlerId;
161 Объявляет — auto* Promise = PendingPromisesById.Find(HandlerId);
162 Если (Promise)
164   Записывает в PromiseToFulfill значение MoveTemp(*Promise)
165   Записывает в bFulfillPromise значение true
166   Вызывает PendingPromisesById.Remove(HandlerId)
169 Если (bFulfillPromise)
173   Вызывает PromiseToFulfill.SetValue(MoveTemp(ResultHandlerContext))
```

<a id="sym-203892"></a>

## UAIAssistantWebJavaScriptResultDelegate::Bind

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 70 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::Bind(UE::AIAssistant::IWebJavaScriptDelegateBinder & WebJavaScriptDelegateBinder,FSimpleMulticastDelegate & UnbindDelegate=FCoreDelegates::OnPreExit)
```

[Разбор связанной реализации](symbols-0204.md#sym-203875)

Комментарий исходника

```
Bind this object to a JavaScript execution environment as Name ("aiassistantresultdelegate").
```

<a id="sym-203893"></a>

## UAIAssistantWebJavaScriptResultDelegate::Unbind

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 78 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::Unbind()
```

[Разбор связанной реализации](symbols-0204.md#sym-203876)

Комментарий исходника

```
Unregister this object from the previous JavaScript delegate binder.
NOTE: This must be called before the bound IWebJavaScriptDelegateBinder is destroyed. It's not
possible to rely upon automatic object lifetimes as this is a UObject and therefore can be
garbage collected way far later than all references to it are dropped.
```

<a id="sym-203894"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 82 · prototype

```
FString UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandler(FResultHandler && Handler)
```

[Разбор связанной реализации](symbols-0204.md#sym-203880)

Комментарий исходника

```
Register a handler for a JavaScript execution returning the ID that should be passed to this
delegate.
```

<a id="sym-203895"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForFuture

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 86 · prototype

```
TPair<FString,TFuture<FResult>> UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForFuture()
```

Комментарий исходника

```
Register a handler that completes a future when it's executed.
This handler will always only be executed once.
```

<a id="sym-203896"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 90 · prototype

```
FString UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerForCallback(TFunction<EHandlerStatus (FResult)> Callback)
```

[Разбор связанной реализации](symbols-0204.md#sym-203883)

Комментарий исходника

```
Register a callback that may be called multiple times. Return EHandlerStatus::Unregister
from the callback to unregister the handler, or explicitly call UnregisterResultHandler.
```

<a id="sym-203897"></a>

## UAIAssistantWebJavaScriptResultDelegate::UnregisterResultHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 93 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::UnregisterResultHandler(const FString & HandlerId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203879)

Комментарий исходника

```
Unregister a previously registered handler with the specified ID.
```

<a id="sym-203898"></a>

## UAIAssistantWebJavaScriptResultDelegate::FormatJavaScriptHandler

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 99 · prototype

```
FString UAIAssistantWebJavaScriptResultDelegate::FormatJavaScriptHandler(const FString & HandlerId) const
```

[Разбор связанной реализации](symbols-0204.md#sym-203886)

Комментарий исходника

```
Generate a FString::Format() format string to call the JavaScript function associated with
the handler using the specified ID. The returned format string has two arguments "{0}"
that expects to accept an object that can be serialized as JSON to pass to the
ResultHandler and "{1}" which should be truthy if the result is an error, falsey otherwise.
```

<a id="sym-203899"></a>

## UAIAssistantWebJavaScriptResultDelegate::GetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 102 · prototype

```
const FString & UAIAssistantWebJavaScriptResultDelegate::GetName() const
```

[Разбор связанной реализации](symbols-0204.md#sym-203887)

Комментарий исходника

```
Get the name of the delegate.
```

<a id="sym-203900"></a>

## UAIAssistantWebJavaScriptResultDelegate::HandleResult

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 109 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::HandleResult(const FString & HandlerId,const FString & ResultJson,bool bResultJsonIsError)
```

[Разбор связанной реализации](symbols-0204.md#sym-203885)

Комментарий исходника

```
Handle the result of an execution.
HandlerId is the unique ID of the execution, ResultJson is the result of the execution or
an error as JSON and bResultJsonIsError is true if ResultJson is an error.
```

<a id="sym-203901"></a>

## UAIAssistantWebJavaScriptResultDelegate::BeginDestroy

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 114 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::BeginDestroy()
```

[Разбор связанной реализации](symbols-0204.md#sym-203888)

Комментарий исходника

```
Called when the object starts being destroyed, this unbinds and cancels all pending
promises.
```

<a id="sym-203902"></a>

## UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerWithId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 118 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::RegisterResultHandlerWithId(FResultHandler && Handler,const FString & HandlerId)
```

[Разбор связанной реализации](symbols-0204.md#sym-203878)

Комментарий исходника

```
Register a handler for a JavaScript execution with the specified ID.
```

<a id="sym-203903"></a>

## UAIAssistantWebJavaScriptResultDelegate::CompleteAllPendingPromises

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 121 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::CompleteAllPendingPromises()
```

[Разбор связанной реализации](symbols-0204.md#sym-203889)

Комментарий исходника

```
Complete all pending promises.
```

<a id="sym-203904"></a>

## UAIAssistantWebJavaScriptResultDelegate::CreatePromiseAndGetFuture

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 124 · prototype

```
TFuture<FResult> UAIAssistantWebJavaScriptResultDelegate::CreatePromiseAndGetFuture(const FString & HandlerId)
```

Комментарий исходника

```
Create a promise for a handler and get a future from the promise.
```

<a id="sym-203905"></a>

## UAIAssistantWebJavaScriptResultDelegate::TryCompletePendingPromise

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 127 · prototype

```
void UAIAssistantWebJavaScriptResultDelegate::TryCompletePendingPromise(FResultHandlerContext && ResultContext)
```

[Разбор связанной реализации](symbols-0204.md#sym-203891)

Комментарий исходника

```
Complete a pending promise if the handler associated with the result is still available.
```

<a id="sym-203906"></a>

## UAIAssistantWebJavaScriptResultDelegate::CreateHandlerId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/AIAssistantWebJavaScriptResultDelegate.h, строка 145 · prototype

```
FString UAIAssistantWebJavaScriptResultDelegate::CreateHandlerId()
```

[Разбор связанной реализации](symbols-0204.md#sym-203877)

Комментарий исходника

```
Create a handler ID.
```

<a id="sym-203907"></a>

## FAIAssistantConfigTestHasDefaultSearchDirectories::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConfigTest.cpp, строка 22 · function

```
bool FAIAssistantConfigTestHasDefaultSearchDirectories::RunTest(const FString & UnusedParameters)
```

AST · строки 22–28

```
24 Объявляет — const auto DefaultSearchDirectories = FConfig::GetDefaultSearchDirectories();
25 Операция — (void)TestNotEqual( TEXT("NumDefaultSearchDirectories"), DefaultSearchDirectories.Num(), 0)
27 Возвращает true
```

<a id="sym-203908"></a>

## FAIAssistantConfigTestFindConfigFileExists::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConfigTest.cpp, строка 35 · function

```
bool FAIAssistantConfigTestFindConfigFileExists::RunTest(const FString & UnusedParameters)
```

AST · строки 35–47

```
37 Объявляет — const FTemporaryDirectory TemporaryDirectoryUnused;
38 Объявляет — const FTemporaryDirectory TemporaryDirectoryWithConfig;
39 Объявляет — const FString ConfigFilename = FPaths::Combine(*TemporaryDirectoryWithConfig, FConfig::DefaultFilename);
41 Вызывает TestTrue(TEXT("WriteConfigFile"), FFileHelper::SaveStringToFile(TEXT(""), *ConfigFilename))
42 Операция — (void)TestEqual( TEXT("FindConfigFileExists"), FConfig::FindConfigFile({ *TemporaryDirectoryUnused, *TemporaryDirectoryWithConfig }), ConfigFilename)
46 Возвращает true
```

<a id="sym-203909"></a>

## FAIAssistantConfigTestFindConfigFileMissing::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConfigTest.cpp, строка 54 · function

```
bool FAIAssistantConfigTestFindConfigFileMissing::RunTest(const FString & UnusedParameters)
```

AST · строки 54–62

```
56 Объявляет — const FTemporaryDirectory TemporaryDirectory;
57 Операция — (void)TestEqual( TEXT("FindConfigFileMissing"), FConfig::FindConfigFile({ *TemporaryDirectory }), "")
61 Возвращает true
```

<a id="sym-203910"></a>

## FAIAssistantConfigTestLoadDefault::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConfigTest.cpp, строка 69 · function

```
bool FAIAssistantConfigTestLoadDefault::RunTest(const FString & UnusedParameters)
```

AST · строки 69–74

```
71 Объявляет — const FConfig Config = FConfig::Load("");
72 Операция — (void)TestEqual("main_url", Config.MainUrl, FConfig::DefaultMainUrl)
73 Возвращает true
```

<a id="sym-203911"></a>

## FAIAssistantConfigTestLoadMainUrl::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConfigTest.cpp, строка 81 · function

```
bool FAIAssistantConfigTestLoadMainUrl::RunTest(const FString & UnusedParameters)
```

AST · строки 81–92

```
83 Объявляет — const FTemporaryDirectory TemporaryDirectory;
84 Объявляет — const FString ConfigFilename(FPaths::Combine(*TemporaryDirectory, FConfig::DefaultFilename));
85 Вызывает verify( FFileHelper::SaveStringToFile( FString(TEXT(R"json({"main_url": "https://localhost/assistant"})json")), *ConfigFilename))
89 Объявляет — FConfig Config = FConfig::Load(ConfigFilename);
90 Операция — (void)TestEqual(TEXT("main_url"), Config.MainUrl, "https://localhost/assistant")
91 Возвращает true
```

<a id="sym-203912"></a>

## FAIAssistantConfigTestIgnoresAdditionalFields::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConfigTest.cpp, строка 99 · function

```
bool FAIAssistantConfigTestIgnoresAdditionalFields::RunTest(const FString & UnusedParameters)
```

AST · строки 99–110

```
101 Объявляет — const FTemporaryDirectory TemporaryDirectory;
102 Объявляет — const FString ConfigFilename(FPaths::Combine(*TemporaryDirectory, FConfig::DefaultFilename));
103 Вызывает verify( FFileHelper::SaveStringToFile( FString(TEXT(R"json({"ignore_me": "stuff to ignore"})json")), *ConfigFilename))
107 Объявляет — const FConfig Config = FConfig::Load(ConfigFilename);
108 Операция — (void)TestEqual(TEXT("main_url"), Config.MainUrl, FConfig::DefaultMainUrl)
109 Возвращает true
```

<a id="sym-203913"></a>

## FAIAssistantConsoleTestUefnModeVariableExists::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 22 · function

```
bool FAIAssistantConsoleTestUefnModeVariableExists::RunTest(const FString & UnusedParameters)
```

AST · строки 22–27

```
24 Возвращает TestTrue( *FString::Printf(TEXT("%s Exists"), *UefnModeConsoleVariableName), FindUefnModeConsoleVariable() != nullptr)
```

<a id="sym-203914"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnConstruction::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 34 · function

```
bool FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnConstruction::RunTest(const FString & UnusedParameters)
```

AST · строки 34–48

```
37 Если (!FindUefnModeConsoleVariable())
37   Возвращает false
39 Объявляет — ScopedUefnModeConsoleVariableRestorer Restorer;
40 Объявляет — bool bCalledOnConstruction = false;
41 Объявляет — FUefnModeSubscription Subscription( [&bCalledOnConstruction](bool) -> void { bCalledOnConstruction = true; });
47 Возвращает TestTrue(TEXT("NotifiedOnConstruction"), bCalledOnConstruction)
```

<a id="sym-203915"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnConstruction::RunTest::__anonc6e6444d0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 43 · function

```
void FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnConstruction::RunTest::__anonc6e6444d0102(bool)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [&bCalledOnConstruction]
44 Записывает в bCalledOnConstruction значение true
```

<a id="sym-203916"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnChange::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 55 · function

```
bool FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnChange::RunTest(const FString & UnusedParameters)
```

AST · строки 55–96

```
58 Объявляет — auto* UefnModeConsoleVariable = FindUefnModeConsoleVariable();
59 Если (!UefnModeConsoleVariable)
59   Возвращает false
61 Объявляет — auto Restorer = MakeShared<ScopedUefnModeConsoleVariableRestorer>();
62 Объявляет — auto NumberOfNotifications = MakeShared<int>(0);
63 Объявляет — auto bLastValue = MakeShared<TOptional<bool>>();
64 Объявляет — auto Subscription = MakeShared<FUefnModeSubscription>( [NumberOfNotifications, bLastValue](bool bValue) -> void { (*NumberOfNotifications)++; bLastValue->Emplace(bValue); });
71 Объявляет — bool bNewValue = !IsUefnMode();
72 Вызывает UefnModeConsoleVariable->Set(bNewValue)
76 Вызывает AddCommand( new FDelayedFunctionLatentCommand( [this, NumberOfNotifications, bLastValue, UefnModeConsoleVariable, bNewValue, Subscription, Restorer] { // 1 for construction + 1 for an initial change. int ExpectedNumberOfNotifications = 2; (void)TestEqual( TEXT("ExpectedNotifications"), *NumberOfNotifications, ExpectedNumberOfNotifications); if (bLastValue->IsSet()) { (void)TestEqual( TEXT("NotifiedWithValue"), bNewValue, bLastValue->GetValue()); } }, ConsoleVariableUpdateDelayInSeconds))
95 Возвращает true
```

<a id="sym-203917"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnChange::RunTest::__anonc6e6444d0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 66 · function

```
void FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnChange::RunTest::__anonc6e6444d0202(bool bValue)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [NumberOfNotifications, bLastValue]
67 Операция — (*NumberOfNotifications)++
68 Вызывает bLastValue->Emplace(bValue)
```

<a id="sym-203918"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnChange::RunTest::__anonc6e6444d0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 80 · function

```
FAIAssistantConsoleTestUefnModeSubscriptionNotifyOnChange::RunTest::__anonc6e6444d0302
```

Лямбда AST · строки 80–92

```
78 Захват лямбды — [this, NumberOfNotifications, bLastValue, UefnModeConsoleVariable, bNewValue, Subscription, Restorer]
82 Объявляет — int ExpectedNumberOfNotifications = 2;
83 Операция — (void)TestEqual( TEXT("ExpectedNotifications"), *NumberOfNotifications, ExpectedNumberOfNotifications)
87 Если (bLastValue->IsSet())
89   Операция — (void)TestEqual( TEXT("NotifiedWithValue"), bNewValue, bLastValue->GetValue())
```

<a id="sym-203919"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWithNoChange::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 103 · function

```
bool FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWithNoChange::RunTest(const FString & UnusedParameters)
```

AST · строки 103–133

```
106 Объявляет — auto* UefnModeConsoleVariable = FindUefnModeConsoleVariable();
107 Если (!UefnModeConsoleVariable)
107   Возвращает false
109 Объявляет — auto Restorer = MakeShared<ScopedUefnModeConsoleVariableRestorer>();
110 Объявляет — auto NumberOfNotifications = MakeShared<int>(0);
111 Объявляет — auto Subscription = MakeShared<FUefnModeSubscription>( [NumberOfNotifications](bool) -> void { (*NumberOfNotifications)++; });
117 Объявляет — bool bNewValue = IsUefnMode();
118 Вызывает UefnModeConsoleVariable->Set(bNewValue)
122 Вызывает AddCommand( new FDelayedFunctionLatentCommand( [this, NumberOfNotifications, UefnModeConsoleVariable, Subscription, Restorer] { int ExpectedNumberOfNotifications = 1; // 1 for construction (void)TestEqual( TEXT("ExpectedNotifications"), *NumberOfNotifications, ExpectedNumberOfNotifications); }, ConsoleVariableUpdateDelayInSeconds))
132 Возвращает true
```

<a id="sym-203920"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWithNoChange::RunTest::__anonc6e6444d0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 113 · function

```
void FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWithNoChange::RunTest::__anonc6e6444d0402(bool)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [NumberOfNotifications]
114 Операция — (*NumberOfNotifications)++
```

<a id="sym-203921"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWithNoChange::RunTest::__anonc6e6444d0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 125 · function

```
FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWithNoChange::RunTest::__anonc6e6444d0502
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [this, NumberOfNotifications, UefnModeConsoleVariable, Subscription, Restorer]
126 Объявляет — int ExpectedNumberOfNotifications = 1;
127 Операция — (void)TestEqual( TEXT("ExpectedNotifications"), *NumberOfNotifications, ExpectedNumberOfNotifications)
```

<a id="sym-203922"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWhenUnsubscribed::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 140 · function

```
bool FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWhenUnsubscribed::RunTest(const FString & UnusedParameters)
```

AST · строки 140–172

```
143 Объявляет — auto* UefnModeConsoleVariable = FindUefnModeConsoleVariable();
144 Если (!UefnModeConsoleVariable)
144   Возвращает false
146 Объявляет — auto Restorer = MakeShared<ScopedUefnModeConsoleVariableRestorer>();
147 Объявляет — auto NumberOfNotifications = MakeShared<int>(0);
149 Объявляет — FUefnModeSubscription Subscription( [NumberOfNotifications](bool) -> void { (*NumberOfNotifications)++; });
156 Объявляет — bool bNewValue = !IsUefnMode();
157 Вызывает UefnModeConsoleVariable->Set(bNewValue)
161 Вызывает AddCommand( new FDelayedFunctionLatentCommand( [this, NumberOfNotifications, UefnModeConsoleVariable, Restorer] { int ExpectedNumberOfNotifications = 1; // 1 for construction (void)TestEqual( TEXT("ExpectedNotifications"), *NumberOfNotifications, ExpectedNumberOfNotifications); }, ConsoleVariableUpdateDelayInSeconds))
171 Возвращает true
```

<a id="sym-203923"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWhenUnsubscribed::RunTest::__anonc6e6444d0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 151 · function

```
void FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWhenUnsubscribed::RunTest::__anonc6e6444d0602(bool)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [NumberOfNotifications]
152 Операция — (*NumberOfNotifications)++
```

<a id="sym-203924"></a>

## FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWhenUnsubscribed::RunTest::__anonc6e6444d0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConsoleTest.cpp, строка 164 · function

```
FAIAssistantConsoleTestUefnModeSubscriptionNotNotifiedWhenUnsubscribed::RunTest::__anonc6e6444d0702
```

Лямбда AST · строки 164–169

```
163 Захват лямбды — [this, NumberOfNotifications, UefnModeConsoleVariable, Restorer]
165 Объявляет — int ExpectedNumberOfNotifications = 1;
166 Операция — (void)TestEqual( TEXT("ExpectedNotifications"), *NumberOfNotifications, ExpectedNumberOfNotifications)
```

<a id="sym-203925"></a>

## FAIAssistantConversationReadyExecutorSetCreatingConversationTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 19 · function

```
bool FAIAssistantConversationReadyExecutorSetCreatingConversationTest::RunTest(const FString & UnusedParameters)
```

AST · строки 19–39

```
22 Объявляет — FConversationReadyExecutor ConversationReadyExecutor;
23 Операция — (void)TestFalse( TEXT("No change to conversation state"), ConversationReadyExecutor.SetCreatingConversation(false))
26 Операция — (void)TestFalse( TEXT("Creating conversation"), ConversationReadyExecutor.SetCreatingConversation(true))
29 Операция — (void)TestTrue( TEXT("Still creating conversation"), ConversationReadyExecutor.SetCreatingConversation(true))
32 Операция — (void)TestTrue( TEXT("Created conversation"), ConversationReadyExecutor.SetCreatingConversation(false))
35 Операция — (void)TestFalse( TEXT("No change to conversation state after creation"), ConversationReadyExecutor.SetCreatingConversation(false))
38 Возвращает true
```

<a id="sym-203926"></a>

## FAIAssistantConversationReadyExecutorExecuteOnConstructionTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 46 · function

```
bool FAIAssistantConversationReadyExecutorExecuteOnConstructionTest::RunTest(const FString & UnusedParameters)
```

AST · строки 46–62

```
49 Объявляет — FConversationReadyExecutor ConversationReadyExecutor;
50 Операция — (void)TestFalse( TEXT("NotConfigured"), ConversationReadyExecutor.IsAgentEnvironmentConfigured())
54 Объявляет — bool bExecuted = false;
55 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&bExecuted]() -> void { bExecuted = true; })
56 Операция — (void)TestFalse(TEXT("Not configured on construction"), bExecuted)
58 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
59 Операция — (void)TestTrue(TEXT("Ready when configured"), bExecuted)
60 Операция — (void)TestTrue(TEXT("Configured"), ConversationReadyExecutor.IsAgentEnvironmentConfigured())
61 Возвращает true
```

<a id="sym-203927"></a>

## FAIAssistantConversationReadyExecutorExecuteOnConstructionTest::RunTest::__anon41a1c9b90102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 55 · function

```
void FAIAssistantConversationReadyExecutorExecuteOnConstructionTest::RunTest::__anon41a1c9b90102()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [&bExecuted]
55 Записывает в bExecuted значение true
```

<a id="sym-203928"></a>

## FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 69 · function

```
bool FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest(const FString & UnusedParameters)
```

AST · строки 69–95

```
72 Объявляет — FConversationReadyExecutor ConversationReadyExecutor;
73 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
75 Операция — (void)ConversationReadyExecutor.SetCreatingConversation(true)
77 Объявляет — int ExecutedCount = 0;
78 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&ExecutedCount]() -> void { ++ExecutedCount; })
80 Вызывает ConversationReadyExecutor.Reset()
81 Операция — (void)TestEqual(TEXT("NothingExecuted"), ExecutedCount, 0)
84 Операция — (void)TestFalse(TEXT("WasReset"), ConversationReadyExecutor.SetCreatingConversation(true))
85 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&ExecutedCount]() -> void { ++ExecutedCount; })
87 Операция — (void)ConversationReadyExecutor.SetCreatingConversation(false)
88 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
89 Операция — (void)TestEqual(TEXT("ExecutedOnce"), ExecutedCount, 1)
92 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&ExecutedCount]() -> void { ++ExecutedCount; })
93 Операция — (void)TestEqual(TEXT("ExecutedTwice"), ExecutedCount, 2)
94 Возвращает true
```

<a id="sym-203929"></a>

## FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest::__anon41a1c9b90202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 78 · function

```
void FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest::__anon41a1c9b90202()
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [&ExecutedCount]
78 Операция — ++ExecutedCount
```

<a id="sym-203930"></a>

## FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest::__anon41a1c9b90302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 85 · function

```
void FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest::__anon41a1c9b90302()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&ExecutedCount]
85 Операция — ++ExecutedCount
```

<a id="sym-203931"></a>

## FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest::__anon41a1c9b90402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 92 · function

```
void FAIAssistantConversationReadyExecutorExecuteAfterResetTest::RunTest::__anon41a1c9b90402()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [&ExecutedCount]
92 Операция — ++ExecutedCount
```

<a id="sym-203932"></a>

## FAIAssistantConversationReadyExecutorExecuteAfterConversationCreatedTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 102 · function

```
bool FAIAssistantConversationReadyExecutorExecuteAfterConversationCreatedTest::RunTest(const FString & UnusedParameters)
```

AST · строки 102–115

```
105 Объявляет — FConversationReadyExecutor ConversationReadyExecutor;
106 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
107 Операция — (void)ConversationReadyExecutor.SetCreatingConversation(true)
108 Объявляет — bool bExecuted = false;
109 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&bExecuted]() -> void { bExecuted = true; })
110 Операция — (void)TestFalse(TEXT("Not executed while creating conversation"), bExecuted)
112 Операция — (void)ConversationReadyExecutor.SetCreatingConversation(false)
113 Операция — (void)TestTrue(TEXT("Executed after conversation created"), bExecuted)
114 Возвращает true
```

<a id="sym-203933"></a>

## FAIAssistantConversationReadyExecutorExecuteAfterConversationCreatedTest::RunTest::__anon41a1c9b90502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 109 · function

```
void FAIAssistantConversationReadyExecutorExecuteAfterConversationCreatedTest::RunTest::__anon41a1c9b90502()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [&bExecuted]
109 Записывает в bExecuted значение true
```

<a id="sym-203934"></a>

## FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 123 · function

```
bool FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest(const FString & UnusedParameters)
```

AST · строки 123–138

```
126 Объявляет — FConversationReadyExecutor ConversationReadyExecutor;
127 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
128 Операция — (void)ConversationReadyExecutor.SetCreatingConversation(true)
129 Объявляет — int ExecutedItem = 0;
130 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&ExecutedItem]() -> void { ExecutedItem = 1; })
131 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&ExecutedItem]() -> void { ExecutedItem = 2; })
132 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&ExecutedItem]() -> void { ExecutedItem = 3; })
133 Операция — (void)TestEqual(TEXT("Not executed while creating conversation"), ExecutedItem, 0)
135 Операция — (void)ConversationReadyExecutor.SetCreatingConversation(false)
136 Операция — (void)TestEqual(TEXT("Executed after conversation created"), ExecutedItem, 3)
137 Возвращает true
```

<a id="sym-203935"></a>

## FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest::__anon41a1c9b90602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 130 · function

```
void FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest::__anon41a1c9b90602()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [&ExecutedItem]
130 Записывает в ExecutedItem значение 1
```

<a id="sym-203936"></a>

## FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest::__anon41a1c9b90702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 131 · function

```
void FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest::__anon41a1c9b90702()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [&ExecutedItem]
131 Записывает в ExecutedItem значение 2
```

<a id="sym-203937"></a>

## FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest::__anon41a1c9b90802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 132 · function

```
void FAIAssistantConversationReadyExecutorOnlyExecuteLastAfterConversationCreatedTest::RunTest::__anon41a1c9b90802()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [&ExecutedItem]
132 Записывает в ExecutedItem значение 3
```

<a id="sym-203938"></a>

## FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 145 · function

```
bool FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest(const FString & UnusedParameters)
```

AST · строки 145–180

```
148 Объявляет — FExecuteWhenReady::EExecuteWhenReadyState ExecuteWhenReadyState = FExecuteWhenReady::EExecuteWhenReadyState::Wait;
150 Объявляет — FConversationReadyExecutor ConversationReadyExecutor( [&ExecuteWhenReadyState]() -> FExecuteWhenReady::EExecuteWhenReadyState { return ExecuteWhenReadyState; });
155 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
157 Объявляет — const FString LastExecutionNothing = TEXT("Nothing");
158 Объявляет — FString LastExecution = LastExecutionNothing;
159 Вызывает ConversationReadyExecutor.ExecuteWhenReady( [&LastExecution]() -> void { LastExecution = TEXT("First"); })
161 Операция — (void)TestEqual(TEXT("Should wait on the delegate"), LastExecution, LastExecutionNothing)
163 Записывает в ExecuteWhenReadyState значение FExecuteWhenReady::EExecuteWhenReadyState::Reject
164 Вызывает ConversationReadyExecutor.UpdateExecuteWhenReady()
165 Операция — (void)TestEqual( TEXT("Pending execution should be cleared from the queue."), LastExecution, LastExecutionNothing)
169 Записывает в ExecuteWhenReadyState значение FExecuteWhenReady::EExecuteWhenReadyState::Execute
170 Объявляет — const FString LastExecutionLast = TEXT("Nothing");
171 Вызывает ConversationReadyExecutor.ExecuteWhenReady( [&LastExecution, &LastExecutionLast]() -> void { LastExecution = LastExecutionLast; })
176 Операция — (void)TestEqual( TEXT("Only the most recent function should be executed."), LastExecution, LastExecutionLast)
179 Возвращает true
```

<a id="sym-203939"></a>

## FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest::__anon41a1c9b90902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 152 · function

```
FExecuteWhenReady::EExecuteWhenReadyState FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest::__anon41a1c9b90902()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [&ExecuteWhenReadyState]
153 Возвращает ExecuteWhenReadyState
```

<a id="sym-203940"></a>

## FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest::__anon41a1c9b90a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 160 · function

```
void FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest::__anon41a1c9b90a02()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [&LastExecution]
160 Записывает в LastExecution значение TEXT("First")
```

<a id="sym-203941"></a>

## FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest::__anon41a1c9b90b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 173 · function

```
void FAIAssistantConversationReadyExecutorDelegateReadyStateTest::RunTest::__anon41a1c9b90b02()
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [&LastExecution, &LastExecutionLast]
174 Записывает в LastExecution значение LastExecutionLast
```

<a id="sym-203942"></a>

## FAIAssistantConversationReadyExecutorNotifyAgentEnvironmentReconfiguringTest::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 187 · function

```
bool FAIAssistantConversationReadyExecutorNotifyAgentEnvironmentReconfiguringTest::RunTest(const FString & UnusedParameters)
```

AST · строки 187–208

```
190 Объявляет — FConversationReadyExecutor ConversationReadyExecutor;
191 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
192 Операция — (void)TestTrue(TEXT("Configured"), ConversationReadyExecutor.IsAgentEnvironmentConfigured())
195 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentReconfiguring()
196 Операция — (void)TestFalse(TEXT("NotConfiguredAfterReconfiguring"), ConversationReadyExecutor.IsAgentEnvironmentConfigured())
199 Объявляет — bool bExecuted = false;
200 Вызывает ConversationReadyExecutor.ExecuteWhenReady([&bExecuted]() -> void { bExecuted = true; })
201 Операция — (void)TestFalse(TEXT("NotExecutedWhileReconfiguring"), bExecuted)
204 Вызывает ConversationReadyExecutor.NotifyAgentEnvironmentConfigured()
205 Операция — (void)TestTrue(TEXT("ExecutedAfterReconfigured"), bExecuted)
206 Операция — (void)TestTrue(TEXT("ConfiguredAgain"), ConversationReadyExecutor.IsAgentEnvironmentConfigured())
207 Возвращает true
```

<a id="sym-203943"></a>

## FAIAssistantConversationReadyExecutorNotifyAgentEnvironmentReconfiguringTest::RunTest::__anon41a1c9b90c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantConversationReadyExecutorTest.cpp, строка 200 · function

```
void FAIAssistantConversationReadyExecutorNotifyAgentEnvironmentReconfiguringTest::RunTest::__anon41a1c9b90c02()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [&bExecuted]
200 Записывает в bExecuted значение true
```

<a id="sym-203944"></a>

## FEditorIniFile::FEditorIniFile

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 24 · function

```
FEditorIniFile::FEditorIniFile(bool bEnableAssistant)
```

AST · строки 24–35

```
25 Записывает в Filename значение FPaths::Combine(*Directory, TEXT("Editor.ini"))
26 Если (!FFileHelper::SaveStringToFile( FString::Printf( TEXT( "[AIAssistant]\n" "bIsEnabled = %s\n"), bEnableAssistant ? TEXT("true") : TEXT("false")), *Filename))
33   Вызывает Filename.Empty()
```

<a id="sym-203945"></a>

## FEditorIniFile::With

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 37 · function

```
void FEditorIniFile::With(FAutomationSpecBase & Test,const TFunction<void (const FString &)> & Function)
```

AST · строки 37–41

```
38 Если (Test.TestTrue(TEXT("Created editor ini file"), !Filename.IsEmpty()))
39   Вызывает Function(Filename)
```

<a id="sym-203946"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 50 · function

```
AIAssistantCurrentConfig,"AI.Assistant.CurrentConfig",AIAssistantTest::Flags END_DEFINE_SPEC(AIAssistantCurrentConfig)
```

Границы Ctags · строки 50–179

```
54 Вызывает Describe(TEXT("Load"), [this] { It(TEXT("Should load the configuration"), [this] { FConfig ExpectedConfig = FConfig::Load(); FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.Load(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; (void)TestEqual(TEXT("Config matches expected"), LoadedConfig->ToJson(), ExpectedConfig.ToJson()); }); It(TEXT("Should reload the configuration"), [this] { FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.Load(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; const auto InitialMainUrl = LoadedConfig->MainUrl; // Mutate the configuration, this should *not* be performed outside of this test. const_cast<FConfig*>(LoadedConfig.Get())->MainUrl = TEXT("https://test-assistant"); auto ReloadedConfig = CurrentConfig.Load(); if (!ReloadedConfig) return; (void)TestNotEqual(TEXT("Reloaded config should be a different instance"), LoadedConfig, ReloadedConfig); (void)TestNotEqual(TEXT("Reloaded config should differ"), LoadedConfig->ToJson(), ReloadedConfig->ToJson()); (void)TestEqual(TEXT("Reloaded config should have the original config value"), ReloadedConfig->MainUrl, InitialMainUrl); }); })
86 Вызывает Describe(TEXT("GetOrLoad"), [this] { It(TEXT("Should load the configuration"), [this] { FConfig ExpectedConfig = FConfig::Load(); FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.GetOrLoad(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; (void)TestEqual(TEXT("Config matches expected"), LoadedConfig->ToJson(), ExpectedConfig.ToJson()); }); It(TEXT("Should return the currently loaded configuration"), [this] { FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.GetOrLoad(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; auto Config = CurrentConfig.GetOrLoad(); (void)TestEqual(TEXT("Config instance should not change"), Config, LoadedConfig); }); })
109 Вызывает Describe(TEXT("IsEnabled"), [this] { It(TEXT("Should return true if enabled in the editor configuration file"), [this] { FEditorIniFile EditorIniFile(true); EditorIniFile.With( *this, [this](const FString& EditorIniFilename) -> void { FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.EditorIniFilename = EditorIniFilename; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestTrue( TEXT("Assistant is enabled"), CurrentConfig.IsEnabled()); }); }); It(TEXT("Should return false if disable in the editor configuration file"), [this] { FEditorIniFile EditorIniFile(false); EditorIniFile.With( *this, [this](const FString& EditorIniFilename) -> void { FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.EditorIniFilename = EditorIniFilename; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestFalse( TEXT("Assistant is disable"), CurrentConfig.IsEnabled()); }); }); })
140 Вызывает Describe(TEXT("OnPreExit"), [this] { It(TEXT("Should default to the application OnPreExit delegate"), [this] { FCurrentConfig CurrentConfig; (void)TestEqual( TEXT("OnPreExit"), &CurrentConfig.OnPreExit(), &FCoreDelegates::OnPreExit); }); It(TEXT("Should be overridable"), [this] { FSimpleMulticastDelegate OnTest; FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.OnPreExit = &OnTest; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestEqual(TEXT("OnPreExit"), &CurrentConfig.OnPreExit(), &OnTest); }); })
161 Вызывает Describe(TEXT("IsExiting"), [this] { It(TEXT("Should default to false"), [this] { FCurrentConfig CurrentConfig; (void)TestFalse(TEXT("IsExiting"), CurrentConfig.IsExiting()); }); It(TEXT("Should be true after OnPreExit event"), [this] { FSimpleMulticastDelegate OnTest; FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.OnPreExit = &OnTest; FCurrentConfig CurrentConfig(ConstructorArgs); OnTest.Broadcast(); (void)TestTrue(TEXT("IsExiting"), CurrentConfig.IsExiting()); }); })
```

<a id="sym-203947"></a>

## END_DEFINE_SPEC::__anon9fbf66130102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 55 · function

```
END_DEFINE_SPEC::__anon9fbf66130102
```

Лямбда AST · строки 55–84

```
54 Захват лямбды — [this]
56 Вызывает It(TEXT("Should load the configuration"), [this] { FConfig ExpectedConfig = FConfig::Load(); FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.Load(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; (void)TestEqual(TEXT("Config matches expected"), LoadedConfig->ToJson(), ExpectedConfig.ToJson()); })
66 Вызывает It(TEXT("Should reload the configuration"), [this] { FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.Load(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; const auto InitialMainUrl = LoadedConfig->MainUrl; // Mutate the configuration, this should *not* be performed outside of this test. const_cast<FConfig*>(LoadedConfig.Get())->MainUrl = TEXT("https://test-assistant"); auto ReloadedConfig = CurrentConfig.Load(); if (!ReloadedConfig) return; (void)TestNotEqual(TEXT("Reloaded config should be a different instance"), LoadedConfig, ReloadedConfig); (void)TestNotEqual(TEXT("Reloaded config should differ"), LoadedConfig->ToJson(), ReloadedConfig->ToJson()); (void)TestEqual(TEXT("Reloaded config should have the original config value"), ReloadedConfig->MainUrl, InitialMainUrl); })
```

<a id="sym-203948"></a>

## END_DEFINE_SPEC::__anon9fbf66130102::__anon9fbf66130202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 57 · function

```
END_DEFINE_SPEC::__anon9fbf66130102::__anon9fbf66130202
```

Лямбда AST · строки 57–64

```
56 Захват лямбды — [this]
58 Объявляет — FConfig ExpectedConfig = FConfig::Load();
59 Объявляет — FCurrentConfig CurrentConfig;
60 Объявляет — auto LoadedConfig = CurrentConfig.Load();
61 Если (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid()))
61   Завершает вызов без значения
62 Операция — (void)TestEqual(TEXT("Config matches expected"), LoadedConfig->ToJson(), ExpectedConfig.ToJson())
```

<a id="sym-203949"></a>

## END_DEFINE_SPEC::__anon9fbf66130102::__anon9fbf66130302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon9fbf66130102::__anon9fbf66130302
```

Лямбда AST · строки 67–83

```
66 Захват лямбды — [this]
68 Объявляет — FCurrentConfig CurrentConfig;
69 Объявляет — auto LoadedConfig = CurrentConfig.Load();
70 Если (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid()))
70   Завершает вызов без значения
71 Объявляет — const auto InitialMainUrl = LoadedConfig->MainUrl;
73 Записывает в const_cast<FConfig*>(LoadedConfig.Get())->MainUrl значение TEXT("https://test-assistant")
75 Объявляет — auto ReloadedConfig = CurrentConfig.Load();
76 Если (!ReloadedConfig)
76   Завершает вызов без значения
77 Операция — (void)TestNotEqual(TEXT("Reloaded config should be a different instance"), LoadedConfig, ReloadedConfig)
79 Операция — (void)TestNotEqual(TEXT("Reloaded config should differ"), LoadedConfig->ToJson(), ReloadedConfig->ToJson())
81 Операция — (void)TestEqual(TEXT("Reloaded config should have the original config value"), ReloadedConfig->MainUrl, InitialMainUrl)
```

<a id="sym-203950"></a>

## END_DEFINE_SPEC::__anon9fbf66130402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 87 · function

```
END_DEFINE_SPEC::__anon9fbf66130402
```

Лямбда AST · строки 87–107

```
86 Захват лямбды — [this]
88 Вызывает It(TEXT("Should load the configuration"), [this] { FConfig ExpectedConfig = FConfig::Load(); FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.GetOrLoad(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; (void)TestEqual(TEXT("Config matches expected"), LoadedConfig->ToJson(), ExpectedConfig.ToJson()); })
98 Вызывает It(TEXT("Should return the currently loaded configuration"), [this] { FCurrentConfig CurrentConfig; auto LoadedConfig = CurrentConfig.GetOrLoad(); if (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid())) return; auto Config = CurrentConfig.GetOrLoad(); (void)TestEqual(TEXT("Config instance should not change"), Config, LoadedConfig); })
```

<a id="sym-203951"></a>

## END_DEFINE_SPEC::__anon9fbf66130402::__anon9fbf66130502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 89 · function

```
END_DEFINE_SPEC::__anon9fbf66130402::__anon9fbf66130502
```

Лямбда AST · строки 89–96

```
88 Захват лямбды — [this]
90 Объявляет — FConfig ExpectedConfig = FConfig::Load();
91 Объявляет — FCurrentConfig CurrentConfig;
92 Объявляет — auto LoadedConfig = CurrentConfig.GetOrLoad();
93 Если (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid()))
93   Завершает вызов без значения
94 Операция — (void)TestEqual(TEXT("Config matches expected"), LoadedConfig->ToJson(), ExpectedConfig.ToJson())
```

<a id="sym-203952"></a>

## END_DEFINE_SPEC::__anon9fbf66130402::__anon9fbf66130602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 99 · function

```
END_DEFINE_SPEC::__anon9fbf66130402::__anon9fbf66130602
```

Лямбда AST · строки 99–106

```
98 Захват лямбды — [this]
100 Объявляет — FCurrentConfig CurrentConfig;
101 Объявляет — auto LoadedConfig = CurrentConfig.GetOrLoad();
102 Если (!TestTrue(TEXT("Config is loaded"), LoadedConfig.IsValid()))
102   Завершает вызов без значения
103 Объявляет — auto Config = CurrentConfig.GetOrLoad();
104 Операция — (void)TestEqual(TEXT("Config instance should not change"), Config, LoadedConfig)
```

<a id="sym-203953"></a>

## END_DEFINE_SPEC::__anon9fbf66130702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 110 · function

```
END_DEFINE_SPEC::__anon9fbf66130702
```

Лямбда AST · строки 110–138

```
109 Захват лямбды — [this]
111 Вызывает It(TEXT("Should return true if enabled in the editor configuration file"), [this] { FEditorIniFile EditorIniFile(true); EditorIniFile.With( *this, [this](const FString& EditorIniFilename) -> void { FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.EditorIniFilename = EditorIniFilename; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestTrue( TEXT("Assistant is enabled"), CurrentConfig.IsEnabled()); }); })
125 Вызывает It(TEXT("Should return false if disable in the editor configuration file"), [this] { FEditorIniFile EditorIniFile(false); EditorIniFile.With( *this, [this](const FString& EditorIniFilename) -> void { FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.EditorIniFilename = EditorIniFilename; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestFalse( TEXT("Assistant is disable"), CurrentConfig.IsEnabled()); }); })
```

<a id="sym-203954"></a>

## END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 112 · function

```
END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130802
```

Лямбда AST · строки 112–123

```
111 Захват лямбды — [this]
113 Объявляет — FEditorIniFile EditorIniFile(true);
114 Вызывает EditorIniFile.With( *this, [this](const FString& EditorIniFilename) -> void { FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.EditorIniFilename = EditorIniFilename; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestTrue( TEXT("Assistant is enabled"), CurrentConfig.IsEnabled()); })
```

<a id="sym-203955"></a>

## END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130802::__anon9fbf66130902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 116 · function

```
void END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130802::__anon9fbf66130902(const FString& EditorIniFilename)
```

Лямбда AST · строки 116–122

```
116 Захват лямбды — [this]
117 Объявляет — FCurrentConfig::FConstructorArgs ConstructorArgs;
118 Записывает в ConstructorArgs.EditorIniFilename значение EditorIniFilename
119 Объявляет — FCurrentConfig CurrentConfig(ConstructorArgs);
120 Операция — (void)TestTrue( TEXT("Assistant is enabled"), CurrentConfig.IsEnabled())
```

<a id="sym-203956"></a>

## END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130a02
```

Лямбда AST · строки 126–137

```
125 Захват лямбды — [this]
127 Объявляет — FEditorIniFile EditorIniFile(false);
128 Вызывает EditorIniFile.With( *this, [this](const FString& EditorIniFilename) -> void { FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.EditorIniFilename = EditorIniFilename; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestFalse( TEXT("Assistant is disable"), CurrentConfig.IsEnabled()); })
```

<a id="sym-203957"></a>

## END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130a02::__anon9fbf66130b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 130 · function

```
void END_DEFINE_SPEC::__anon9fbf66130702::__anon9fbf66130a02::__anon9fbf66130b02(const FString& EditorIniFilename)
```

Лямбда AST · строки 130–136

```
130 Захват лямбды — [this]
131 Объявляет — FCurrentConfig::FConstructorArgs ConstructorArgs;
132 Записывает в ConstructorArgs.EditorIniFilename значение EditorIniFilename
133 Объявляет — FCurrentConfig CurrentConfig(ConstructorArgs);
134 Операция — (void)TestFalse( TEXT("Assistant is disable"), CurrentConfig.IsEnabled())
```

<a id="sym-203958"></a>

## END_DEFINE_SPEC::__anon9fbf66130c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 141 · function

```
END_DEFINE_SPEC::__anon9fbf66130c02
```

Лямбда AST · строки 141–159

```
140 Захват лямбды — [this]
142 Вызывает It(TEXT("Should default to the application OnPreExit delegate"), [this] { FCurrentConfig CurrentConfig; (void)TestEqual( TEXT("OnPreExit"), &CurrentConfig.OnPreExit(), &FCoreDelegates::OnPreExit); })
151 Вызывает It(TEXT("Should be overridable"), [this] { FSimpleMulticastDelegate OnTest; FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.OnPreExit = &OnTest; FCurrentConfig CurrentConfig(ConstructorArgs); (void)TestEqual(TEXT("OnPreExit"), &CurrentConfig.OnPreExit(), &OnTest); })
```

<a id="sym-203959"></a>

## END_DEFINE_SPEC::__anon9fbf66130c02::__anon9fbf66130d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 143 · function

```
END_DEFINE_SPEC::__anon9fbf66130c02::__anon9fbf66130d02
```

Лямбда AST · строки 143–149

```
142 Захват лямбды — [this]
144 Объявляет — FCurrentConfig CurrentConfig;
145 Операция — (void)TestEqual( TEXT("OnPreExit"), &CurrentConfig.OnPreExit(), &FCoreDelegates::OnPreExit)
```

<a id="sym-203960"></a>

## END_DEFINE_SPEC::__anon9fbf66130c02::__anon9fbf66130e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 152 · function

```
END_DEFINE_SPEC::__anon9fbf66130c02::__anon9fbf66130e02
```

Лямбда AST · строки 152–158

```
151 Захват лямбды — [this]
153 Объявляет — FSimpleMulticastDelegate OnTest;
154 Объявляет — FCurrentConfig::FConstructorArgs ConstructorArgs;
155 Записывает в ConstructorArgs.OnPreExit значение &OnTest
156 Объявляет — FCurrentConfig CurrentConfig(ConstructorArgs);
157 Операция — (void)TestEqual(TEXT("OnPreExit"), &CurrentConfig.OnPreExit(), &OnTest)
```

<a id="sym-203961"></a>

## END_DEFINE_SPEC::__anon9fbf66130f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 162 · function

```
END_DEFINE_SPEC::__anon9fbf66130f02
```

Лямбда AST · строки 162–178

```
161 Захват лямбды — [this]
163 Вызывает It(TEXT("Should default to false"), [this] { FCurrentConfig CurrentConfig; (void)TestFalse(TEXT("IsExiting"), CurrentConfig.IsExiting()); })
169 Вызывает It(TEXT("Should be true after OnPreExit event"), [this] { FSimpleMulticastDelegate OnTest; FCurrentConfig::FConstructorArgs ConstructorArgs; ConstructorArgs.OnPreExit = &OnTest; FCurrentConfig CurrentConfig(ConstructorArgs); OnTest.Broadcast(); (void)TestTrue(TEXT("IsExiting"), CurrentConfig.IsExiting()); })
```

<a id="sym-203962"></a>

## END_DEFINE_SPEC::__anon9fbf66130f02::__anon9fbf66131002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anon9fbf66130f02::__anon9fbf66131002
```

Лямбда AST · строки 164–167

```
163 Захват лямбды — [this]
165 Объявляет — FCurrentConfig CurrentConfig;
166 Операция — (void)TestFalse(TEXT("IsExiting"), CurrentConfig.IsExiting())
```

<a id="sym-203963"></a>

## END_DEFINE_SPEC::__anon9fbf66130f02::__anon9fbf66131102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantCurrentConfigTest.cpp, строка 170 · function

```
END_DEFINE_SPEC::__anon9fbf66130f02::__anon9fbf66131102
```

Лямбда AST · строки 170–177

```
169 Захват лямбды — [this]
171 Объявляет — FSimpleMulticastDelegate OnTest;
172 Объявляет — FCurrentConfig::FConstructorArgs ConstructorArgs;
173 Записывает в ConstructorArgs.OnPreExit значение &OnTest
174 Объявляет — FCurrentConfig CurrentConfig(ConstructorArgs);
175 Вызывает OnTest.Broadcast()
176 Операция — (void)TestTrue(TEXT("IsExiting"), CurrentConfig.IsExiting())
```

<a id="sym-203964"></a>

## FE2EWebApplication::GetLastAgentResponse

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 40 · function

```
FString FE2EWebApplication::GetLastAgentResponse() const
```

AST · строки 40–40

```
40 Возвращает LastAgentResponse
```

<a id="sym-203965"></a>

## FE2EWebApplication::HasAgentResponse

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 43 · function

```
bool FE2EWebApplication::HasAgentResponse() const
```

AST · строки 43–43

```
43 Возвращает !LastAgentResponse.IsEmpty()
```

<a id="sym-203966"></a>

## FE2EWebApplication::HasProcessedToolCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 46 · function

```
bool FE2EWebApplication::HasProcessedToolCall() const
```

AST · строки 46–46

```
46 Возвращает ProcessedToolCallNames.Num() > 0
```

<a id="sym-203967"></a>

## FE2EWebApplication::GetProcessedToolCallNames

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 49 · function

```
const TArray<FString> & FE2EWebApplication::GetProcessedToolCallNames() const
```

Границы Ctags · строки 49–49

```
49 Возвращает ProcessedToolCallNames
```

<a id="sym-203968"></a>

## FE2EWebApplication::ProcessMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 52 · function

```
bool FE2EWebApplication::ProcessMessage(const FMessage & Message,const FString & ConversationId)
```

AST · строки 52–72

```
54 Объявляет — bool bProcessedMessage = FWebApplication::ProcessMessage(Message, ConversationId);
56 Перебор — for (const FMessageContent& ContentItem : Message.MessageContent)
58   Если (ContentItem.ContentType == EMessageContentType::ToolCall)
60     Объявляет — const FToolCallContent& ToolCall = ContentItem.Content.Get<FToolCallContent>();
62     Вызывает ProcessedToolCallNames.Add(ToolCall.Name)
64   Если (Message.MessageRole == EMessageRole::Agent && ContentItem.ContentType == EMessageContentType::Text)
67     Записывает в LastAgentResponse значение ContentItem.Content.Get<FTextMessageContent>().Text
71 Возвращает bProcessedMessage
```

<a id="sym-203969"></a>

## SE2EWebBrowser::SLATE_BEGIN_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 84 · function

```
SE2EWebBrowser::SLATE_BEGIN_ARGS(SE2EWebBrowser)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-203970"></a>

## SE2EWebBrowser::SLATE_ARGUMENT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 85 · prototype

```
SE2EWebBrowser::SLATE_ARGUMENT(TSharedPtr<FCurrentConfig>,CurrentConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-203971"></a>

## SE2EWebBrowser::SLATE_END_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 86 · function

```
SE2EWebBrowser::SLATE_END_ARGS()
```

Границы Ctags · строки 86–94

```
90 Вызывает SAIAssistantWebBrowser::Construct( SAIAssistantWebBrowser::FArguments() .CurrentConfig(InArgs._CurrentConfig), InParentTab)
```

<a id="sym-203972"></a>

## SE2EWebBrowser::GetE2EWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 96 · function

```
TSharedPtr<FE2EWebApplication> SE2EWebBrowser::GetE2EWebApplication() const
```

AST · строки 96–99

```
98 Возвращает E2EWebApplication
```

<a id="sym-203973"></a>

## SE2EWebBrowser::CreateWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 102 · function

```
TSharedPtr<FWebApplication> SE2EWebBrowser::CreateWebApplication(IWebJavaScriptExecutor & Executor,IWebJavaScriptDelegateBinder & Binder,FSimpleMulticastDelegate & OnPreExit)
```

AST · строки 102–111

```
107 Объявляет — auto Factory = FWebApplication::CreateWebApiFactory( Executor, Binder, OnPreExit);
109 Записывает в E2EWebApplication значение MakeShared<FE2EWebApplication>(MoveTemp(Factory))
110 Возвращает E2EWebApplication
```

<a id="sym-203974"></a>

## FE2ETestEnvironment::FE2ETestEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 127 · function

```
FE2ETestEnvironment::FE2ETestEnvironment(FAutomationTestBase & InSpec)
```

AST · строки 127–127

```
127 Инициализирует — : Spec(InSpec)
127 Пустое тело функции.
```

<a id="sym-203975"></a>

## FE2ETestEnvironment::Initialize

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 129 · function

```
bool FE2ETestEnvironment::Initialize()
```

AST · строки 129–147

```
131 Объявляет — FCurrentConfig::FConstructorArgs ConfigArgs;
132 Записывает в ConfigArgs.OnPreExit значение &OnPreExit
133 Объявляет — TSharedPtr<FCurrentConfig> Config = MakeShared<FCurrentConfig>(ConfigArgs);
137 Объявляет — TSharedRef<SDockTab> DummyDockTab = SNew(SDockTab);
139 Записывает в Browser значение SNew(SE2EWebBrowser, DummyDockTab).CurrentConfig(Config)
140 Если (!Browser.IsValid())
142   Возвращает false
145 Записывает в WebApplication значение Browser->GetE2EWebApplication()
146 Возвращает WebApplication.IsValid()
```

<a id="sym-203976"></a>

## FE2ETestEnvironment::QueueWaitForReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 150 · function

```
void FE2ETestEnvironment::QueueWaitForReady()
```

AST · строки 150–166

```
152 Объявляет — TSharedPtr<FE2ETestEnvironment> Self = AsShared();
153 Вызывает Spec.AddCommand(new FUntilCommand( [Self]() { return Self->WebApplication->GetLoadState() == FWebApplication::ELoadState::Complete; }, [Self]() { Self->Spec.AddError( TEXT("E2E: WebApplication did not reach Complete state")); return true; }, 60.0f))
```

<a id="sym-203977"></a>

## FE2ETestEnvironment::QueueWaitForReady::__anon6345a08b0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 155 · function

```
FE2ETestEnvironment::QueueWaitForReady::__anon6345a08b0102()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [Self]
156 Возвращает Self->WebApplication->GetLoadState() == FWebApplication::ELoadState::Complete
```

<a id="sym-203978"></a>

## FE2ETestEnvironment::QueueWaitForReady::__anon6345a08b0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 160 · function

```
FE2ETestEnvironment::QueueWaitForReady::__anon6345a08b0202()
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — [Self]
161 Вызывает Self->Spec.AddError( TEXT("E2E: WebApplication did not reach Complete state"))
163 Возвращает true
```

<a id="sym-203979"></a>

## FE2ETestEnvironment::QueueSendMessageAndWaitForResponse

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 170 · function

```
void FE2ETestEnvironment::QueueSendMessageAndWaitForResponse(const FString & MessageText,double ResponseTimeoutSeconds)
```

AST · строки 170–218

```
173 Объявляет — TSharedPtr<FE2ETestEnvironment> Self = AsShared();
176 Вызывает Spec.AddCommand(new FDelayedFunctionLatentCommand( [Self, MessageText]() { Self->WebApplication->AddUserMessageToConversation( CreateUserMessage(MessageText, TEXT(""))); }, 0.0f))
185 Вызывает Spec.AddCommand(new FUntilCommand( [Self]() { return Self->WebApplication->HasAgentResponse(); }, [Self]() { Self->Spec.AddError(TEXT("E2E: Timed out waiting for agent response")); return true; }, static_cast<float>(ResponseTimeoutSeconds)))
198 Вызывает Spec.AddCommand(new FDelayedFunctionLatentCommand( [Self]() { FString Response = Self->WebApplication->GetLastAgentResponse(); UE_LOGF(LogAIAssistant, Display, "E2E Agent Response: %ls", *Response); Self->Spec.AddInfo(FString::Printf( TEXT("Agent Response: %s"), *Response)); (void)Self->Spec.TestFalse( TEXT("E2E_ResponseNotEmpty"), Response.IsEmpty()); (void)Self->Spec.TestNotEqual( TEXT("E2E_StillHealthy"), Self->WebApplication->GetLoadState(), FWebApplication::ELoadState::Error); }, 0.0f))
```

<a id="sym-203980"></a>

## FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 178 · function

```
FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0302()
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [Self, MessageText]
179 Вызывает Self->WebApplication->AddUserMessageToConversation( CreateUserMessage(MessageText, TEXT("")))
```

<a id="sym-203981"></a>

## FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 187 · function

```
FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0402()
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [Self]
188 Возвращает Self->WebApplication->HasAgentResponse()
```

<a id="sym-203982"></a>

## FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 191 · function

```
FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0502()
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [Self]
192 Вызывает Self->Spec.AddError(TEXT("E2E: Timed out waiting for agent response"))
193 Возвращает true
```

<a id="sym-203983"></a>

## FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 200 · function

```
FE2ETestEnvironment::QueueSendMessageAndWaitForResponse::__anon6345a08b0602()
```

Лямбда AST · строки 200–216

```
199 Захват лямбды — [Self]
201 Объявляет — FString Response = Self->WebApplication->GetLastAgentResponse();
203 Вызывает UE_LOGF(LogAIAssistant, Display, "E2E Agent Response: %ls", *Response)
205 Вызывает Self->Spec.AddInfo(FString::Printf( TEXT("Agent Response: %s"), *Response))
208 Операция — (void)Self->Spec.TestFalse( TEXT("E2E_ResponseNotEmpty"), Response.IsEmpty())
212 Операция — (void)Self->Spec.TestNotEqual( TEXT("E2E_StillHealthy"), Self->WebApplication->GetLoadState(), FWebApplication::ELoadState::Error)
```

<a id="sym-203984"></a>

## FE2ETestEnvironment::RegisterDemoPythonToolset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 222 · function

```
bool FE2ETestEnvironment::RegisterDemoPythonToolset()
```

AST · строки 222–235

```
224 Если (!IPythonScriptPlugin::Get()->IsPythonAvailable())
226   Возвращает false
229 Объявляет — FPythonCommandEx PythonCommand;
230 Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::EvaluateStatement
231 Записывает в PythonCommand.Command значение TEXT( "exec('from toolset_registry.tests.demo_toolset import DemoPythonToolset') " "or unreal.ToolsetRegistry.register_toolset_class(DemoPythonToolset)")
234 Возвращает IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand)
```

<a id="sym-203985"></a>

## FE2ETestEnvironment::UnregisterDemoPythonToolset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 238 · function

```
void FE2ETestEnvironment::UnregisterDemoPythonToolset()
```

AST · строки 238–251

```
240 Если (!IPythonScriptPlugin::Get()->IsPythonAvailable())
242   Завершает вызов без значения
245 Объявляет — FPythonCommandEx PythonCommand;
246 Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::EvaluateStatement
247 Записывает в PythonCommand.Command значение TEXT( "exec('from toolset_registry.tests.demo_toolset import DemoPythonToolset') " "or unreal.ToolsetRegistry.unregister_toolset_class(DemoPythonToolset)")
250 Вызывает IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand)
```

<a id="sym-203986"></a>

## FE2ETestEnvironment::~FE2ETestEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 253 · function

```
FE2ETestEnvironment::~FE2ETestEnvironment()
```

AST · строки 253–259

```
255 Вызывает OnPreExit.Broadcast()
256 Вызывает Browser.Reset()
257 Вызывает WebApplication.Reset()
258 Вызывает UnregisterDemoPythonToolset()
```

<a id="sym-203987"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 265 · function

```
FAIAssistantEndToEndTest,"AI.Assistant.EndToEnd",AIAssistantTest::Flags END_DEFINE_SPEC(FAIAssistantEndToEndTest)
```

Границы Ctags · строки 265–341

```
270 Если (GIsBuildMachine)
272   Завершает вызов без значения
275 Вызывает Describe(TEXT("SendMessage"), [this] { It(TEXT("should send a simple message without error"), [this] { TSharedPtr<FE2ETestEnvironment> Env = MakeShared<FE2ETestEnvironment>(*this); if (!TestTrue(TEXT("E2E_Initialize"), Env->Initialize())) { return; } Env->QueueWaitForReady(); Env->QueueSendMessageAndWaitForResponse(TEXT("hi"), 30.0); }); })
290 Вызывает Describe(TEXT("ToolCall"), [this] { It(TEXT("should trigger a tool call and remain healthy"), [this] { TSharedPtr<FE2ETestEnvironment> Env = MakeShared<FE2ETestEnvironment>(*this); if (!TestTrue(TEXT("E2E_Initialize"), Env->Initialize())) { return; } if (!TestTrue(TEXT("E2E_RegisterToolset"), Env->RegisterDemoPythonToolset())) { return; } Env->QueueWaitForReady(); Env->QueueSendMessageAndWaitForResponse( TEXT("Please call the hello_world tool with " "msg set to 'E2E test'"), 60.0); // Verify the hello_world tool was actually invoked. AddCommand(new FDelayedFunctionLatentCommand( [this, Env]() { (void)TestTrue( TEXT("E2E_ToolCallProcessed"), Env->WebApplication->HasProcessedToolCall()); const TArray<FString>& ToolCallNames = Env->WebApplication->GetProcessedToolCallNames(); (void)TestTrue( TEXT("E2E_HelloWorldToolCalled"), ToolCallNames.FindLastByPredicate( [](const FString& ToolCall) { return ToolCall.Contains(TEXT("hello_world")); }) != INDEX_NONE); // Verify the tool output appeared in the agent // response. DemoPythonToolset.hello_world returns // "Hello, world! <msg> from demo toolset". FString Response = Env->WebApplication->GetLastAgentResponse(); (void)TestTrue( TEXT("E2E_ResponseContainsToolOutput"), Response.Contains(TEXT("Hello, world!"))); }, 0.0f)); }); })
```

<a id="sym-203988"></a>

## END_DEFINE_SPEC::__anon6345a08b0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 276 · function

```
END_DEFINE_SPEC::__anon6345a08b0702
```

Лямбда AST · строки 276–288

```
275 Захват лямбды — [this]
277 Вызывает It(TEXT("should send a simple message without error"), [this] { TSharedPtr<FE2ETestEnvironment> Env = MakeShared<FE2ETestEnvironment>(*this); if (!TestTrue(TEXT("E2E_Initialize"), Env->Initialize())) { return; } Env->QueueWaitForReady(); Env->QueueSendMessageAndWaitForResponse(TEXT("hi"), 30.0); })
```

<a id="sym-203989"></a>

## END_DEFINE_SPEC::__anon6345a08b0702::__anon6345a08b0802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 278 · function

```
END_DEFINE_SPEC::__anon6345a08b0702::__anon6345a08b0802
```

Лямбда AST · строки 278–287

```
277 Захват лямбды — [this]
279 Объявляет — TSharedPtr<FE2ETestEnvironment> Env = MakeShared<FE2ETestEnvironment>(*this);
281 Если (!TestTrue(TEXT("E2E_Initialize"), Env->Initialize()))
283   Завершает вызов без значения
285 Вызывает Env->QueueWaitForReady()
286 Вызывает Env->QueueSendMessageAndWaitForResponse(TEXT("hi"), 30.0)
```

<a id="sym-203990"></a>

## END_DEFINE_SPEC::__anon6345a08b0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 291 · function

```
END_DEFINE_SPEC::__anon6345a08b0902
```

Лямбда AST · строки 291–340

```
290 Захват лямбды — [this]
292 Вызывает It(TEXT("should trigger a tool call and remain healthy"), [this] { TSharedPtr<FE2ETestEnvironment> Env = MakeShared<FE2ETestEnvironment>(*this); if (!TestTrue(TEXT("E2E_Initialize"), Env->Initialize())) { return; } if (!TestTrue(TEXT("E2E_RegisterToolset"), Env->RegisterDemoPythonToolset())) { return; } Env->QueueWaitForReady(); Env->QueueSendMessageAndWaitForResponse( TEXT("Please call the hello_world tool with " "msg set to 'E2E test'"), 60.0); // Verify the hello_world tool was actually invoked. AddCommand(new FDelayedFunctionLatentCommand( [this, Env]() { (void)TestTrue( TEXT("E2E_ToolCallProcessed"), Env->WebApplication->HasProcessedToolCall()); const TArray<FString>& ToolCallNames = Env->WebApplication->GetProcessedToolCallNames(); (void)TestTrue( TEXT("E2E_HelloWorldToolCalled"), ToolCallNames.FindLastByPredicate( [](const FString& ToolCall) { return ToolCall.Contains(TEXT("hello_world")); }) != INDEX_NONE); // Verify the tool output appeared in the agent // response. DemoPythonToolset.hello_world returns // "Hello, world! <msg> from demo toolset". FString Response = Env->WebApplication->GetLastAgentResponse(); (void)TestTrue( TEXT("E2E_ResponseContainsToolOutput"), Response.Contains(TEXT("Hello, world!"))); }, 0.0f)); })
```

<a id="sym-203991"></a>

## END_DEFINE_SPEC::__anon6345a08b0902::__anon6345a08b0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anon6345a08b0902::__anon6345a08b0a02
```

Лямбда AST · строки 293–339

```
292 Захват лямбды — [this]
294 Объявляет — TSharedPtr<FE2ETestEnvironment> Env = MakeShared<FE2ETestEnvironment>(*this);
296 Если (!TestTrue(TEXT("E2E_Initialize"), Env->Initialize()))
298   Завершает вызов без значения
300 Если (!TestTrue(TEXT("E2E_RegisterToolset"), Env->RegisterDemoPythonToolset()))
303   Завершает вызов без значения
306 Вызывает Env->QueueWaitForReady()
307 Вызывает Env->QueueSendMessageAndWaitForResponse( TEXT("Please call the hello_world tool with " "msg set to 'E2E test'"), 60.0)
313 Вызывает AddCommand(new FDelayedFunctionLatentCommand( [this, Env]() { (void)TestTrue( TEXT("E2E_ToolCallProcessed"), Env->WebApplication->HasProcessedToolCall()); const TArray<FString>& ToolCallNames = Env->WebApplication->GetProcessedToolCallNames(); (void)TestTrue( TEXT("E2E_HelloWorldToolCalled"), ToolCallNames.FindLastByPredicate( [](const FString& ToolCall) { return ToolCall.Contains(TEXT("hello_world")); }) != INDEX_NONE); // Verify the tool output appeared in the agent // response. DemoPythonToolset.hello_world returns // "Hello, world! <msg> from demo toolset". FString Response = Env->WebApplication->GetLastAgentResponse(); (void)TestTrue( TEXT("E2E_ResponseContainsToolOutput"), Response.Contains(TEXT("Hello, world!"))); }, 0.0f))
```

<a id="sym-203992"></a>

## END_DEFINE_SPEC::__anon6345a08b0902::__anon6345a08b0a02::__anon6345a08b0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 315 · function

```
END_DEFINE_SPEC::__anon6345a08b0902::__anon6345a08b0a02::__anon6345a08b0b02()
```

Лямбда AST · строки 315–337

```
314 Захват лямбды — [this, Env]
316 Операция — (void)TestTrue( TEXT("E2E_ToolCallProcessed"), Env->WebApplication->HasProcessedToolCall())
320 Объявляет — const TArray<FString>& ToolCallNames = Env->WebApplication->GetProcessedToolCallNames();
322 Операция — (void)TestTrue( TEXT("E2E_HelloWorldToolCalled"), ToolCallNames.FindLastByPredicate( [](const FString& ToolCall) { return ToolCall.Contains(TEXT("hello_world")); }) != INDEX_NONE)
332 Объявляет — FString Response = Env->WebApplication->GetLastAgentResponse();
334 Операция — (void)TestTrue( TEXT("E2E_ResponseContainsToolOutput"), Response.Contains(TEXT("Hello, world!")))
```

<a id="sym-203993"></a>

## END_DEFINE_SPEC::__anon6345a08b0902::__anon6345a08b0a02::__anon6345a08b0b02::__anon6345a08b0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEndToEndTest.cpp, строка 325 · function

```
END_DEFINE_SPEC::__anon6345a08b0902::__anon6345a08b0a02::__anon6345a08b0b02::__anon6345a08b0c02(const FString& ToolCall)
```

Лямбда AST · строки 325–327

```
325 Захват лямбды — []
326 Возвращает ToolCall.Contains(TEXT("hello_world"))
```

<a id="sym-203994"></a>

## UE_ENUM_VALUE_DESCRIPTION_TYPE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 30 · prototype

```
const UE_ENUM_VALUE_DESCRIPTION_TYPE(EAdjective,ADJECTIVE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1939)

<a id="sym-203995"></a>

## FAIAssistantEnumTestCount::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 42 · function

```
bool FAIAssistantEnumTestCount::RunTest(const FString & UnusedParameters)
```

AST · строки 42–45

```
44 Возвращает TestEqual(TEXT("EnumCount"), static_cast<int>(AdjectivesCount), 2)
```

<a id="sym-203996"></a>

## FAIAssistantEnumTestQueryValues::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 53 · function

```
bool FAIAssistantEnumTestQueryValues::RunTest(const FString & UnusedParameters)
```

AST · строки 53–58

```
55 Операция — (void)TestEqual(TEXT("Adjectives[0]"), Adjectives[0], EAdjective::Bish)
56 Операция — (void)TestEqual(TEXT("Adjectives[1]"), Adjectives[1], EAdjective::Bosh)
57 Возвращает true
```

<a id="sym-203997"></a>

## FAIAssistantEnumTestGetEnumValueDescription::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 66 · function

```
bool FAIAssistantEnumTestGetEnumValueDescription::RunTest(const FString & UnusedParameters)
```

AST · строки 66–77

```
68 Операция — (void)TestEqual( TEXT("EAdjective::Bish"), **GetEnumValueDescription(AdjectiveDescriptions, EAdjective::Bish), TEXT("Whack"))
72 Операция — (void)TestEqual( TEXT("EAdjective::Bosh"), **GetEnumValueDescription(AdjectiveDescriptions, EAdjective::Bosh), TEXT("Kapow"))
76 Возвращает true
```

<a id="sym-203998"></a>

## FAIAssistantEnumTestGetEnumValueDescriptionOutOfRange::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 85 · function

```
bool FAIAssistantEnumTestGetEnumValueDescriptionOutOfRange::RunTest(const FString & UnusedParameters)
```

AST · строки 85–94

```
87 Операция — (void)TestFalse( TEXT("-1"), GetEnumValueDescription(AdjectiveDescriptions, static_cast<EAdjective>(-1)).IsSet())
90 Операция — (void)TestFalse( TEXT("99"), GetEnumValueDescription(AdjectiveDescriptions, static_cast<EAdjective>(99)).IsSet())
93 Возвращает true
```

<a id="sym-203999"></a>

## FAIAssistantEnumTestGetEnumValueFromDescription::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 102 · function

```
bool FAIAssistantEnumTestGetEnumValueFromDescription::RunTest(const FString & UnusedParameters)
```

AST · строки 102–113

```
104 Операция — (void)TestEqual( TEXT("EAdjective::Bish"), GetEnumValueFromDescription(AdjectiveDescriptions, TEXT("Whack")), TOptional<EAdjective>(EAdjective::Bish))
108 Операция — (void)TestEqual( TEXT("EAdjective::Bosh"), GetEnumValueFromDescription(AdjectiveDescriptions, TEXT("Kapow")), TOptional<EAdjective>(EAdjective::Bosh))
112 Возвращает true
```

<a id="sym-204000"></a>

## FAIAssistantEnumTestGetEnumValueFromDescriptionInvalid::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 121 · function

```
bool FAIAssistantEnumTestGetEnumValueFromDescriptionInvalid::RunTest(const FString & UnusedParameters)
```

AST · строки 121–127

```
123 Операция — (void)TestFalse( TEXT("No value"), GetEnumValueFromDescription(AdjectiveDescriptions, TEXT("Invalid")).IsSet())
126 Возвращает true
```

