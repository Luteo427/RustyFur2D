# Записи 694001–695000

[По модулям](README.md) · [Предыдущий том](symbols-0694.md) · [Следующий том](symbols-0696.md)

<a id="sym-694001"></a>

## FMVVMViewClass_Source::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 266 · function

```
FMVVMViewClass_Source::FToStringArgs FMVVMViewClass_Source::FToStringArgs::All()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–269

```
268 Возвращает FToStringArgs()
```

<a id="sym-694002"></a>

## FMVVMViewClass_Source::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 271 · function

```
FString FMVVMViewClass_Source::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

AST с фрагментами · строки 271–447

```
273 Вызывает check(ViewClass)
275 Объявляет — TStringBuilder<512> StringBuilder;
276 Операция — StringBuilder << TEXT("Type: ")
277 Ветка препроцессора — #if WITH_EDITOR
278   Если (Args.bUseDisplayName)
280     Операция — StringBuilder << ExpectedSourceType->GetDisplayNameText().ToString()
282   Фрагмент с неоднозначным синтаксисом — else
285 Операция — StringBuilder << ExpectedSourceType->GetPathName()
288 Операция — StringBuilder << TEXT(", SourceName: ")
289 Операция — StringBuilder << GetName()
291 Объявляет — bool bHasFlag = false;
292 Объявляет — auto AddPipe = [&StringBuilder, &bHasFlag]() { if (bHasFlag) { StringBuilder << TEXT('|'); } bHasFlag = true; };
301 Если (Args.bAddFields)
303   Операция — StringBuilder << TEXT("\n    FieldIds: ")
304   Записывает в bHasFlag значение false
305   Перебор — for (const FMVVMViewClass_FieldId& FieldId : GetFieldIds())
307     Вызывает AddPipe()
308     Операция — StringBuilder << FieldId.GetName()
312 Если (Args.bAddBindings)
314   Операция — StringBuilder << TEXT("\n    Bindings: ")
315   Записывает в bHasFlag значение false
316   Перебор — for (const FMVVMViewClass_SourceBinding& SourceBinding : GetBindings())
318     Операция — StringBuilder << TEXT("\n        FieldId: ")
319     Операция — StringBuilder << SourceBinding.GetFieldId().GetFieldName()
320     Операция — StringBuilder << TEXT(" BindingIndex: ")
321     Операция — StringBuilder << SourceBinding.GetBindingKey().GetIndex()
322     Операция — StringBuilder << TEXT(" Flags: ")
323     Если (SourceBinding.ExecuteAtInitialization())
325       Операция — StringBuilder << TEXT("ExecuteAtInit ")
330 Если (Args.bAddFlags)
332   Операция — StringBuilder << TEXT("\n    Flags: ")
333   Записывает в bHasFlag значение false
334   Если (IsUserWidget())
336     Вызывает AddPipe()
337     Операция — StringBuilder << TEXT("UserWidget")
339   Если (IsUserWidgetProperty())
341     Вызывает AddPipe()
342     Операция — StringBuilder << TEXT("Property")
344   Если (RequireSettingUserWidgetProperty())
346     Вызывает AddPipe()
347     Операция — StringBuilder << TEXT("SetProperty")
349   Если (CanBeSet())
351     Вызывает AddPipe()
352     Операция — StringBuilder << TEXT("CanBeSet")
354   Если (CanBeEvaluated())
356     Вызывает AddPipe()
357     Операция — StringBuilder << TEXT("CanBeEvaluated")
359   Если (HasEvaluateBindings())
361     Вызывает AddPipe()
362     Операция — StringBuilder << TEXT("HasEvaluateBindings")
364   Если (IsOptional())
366     Вызывает AddPipe()
367     Операция — StringBuilder << TEXT("Optional")
369   Если (HasTickBindings())
371     Вызывает AddPipe()
372     Операция — StringBuilder << TEXT("HasTickBindings")
374   Если (IsViewModel())
376     Вызывает AddPipe()
377     Операция — StringBuilder << TEXT("IsViewModel")
379   Если ((Flags & (uint16)EFlags::IsViewModelInstanceExposed) != 0)
381     Вызывает AddPipe()
382     Операция — StringBuilder << TEXT("EditDefaultOnly")
384   Если (RequireGlobalViewModelCollectionUpdate())
386     Вызывает AddPipe()
387     Операция — StringBuilder << TEXT("GlobalCollectionAutoUpdate")
389   Если (AlwaysExecuteBindingsOnSetSource())
391     Вызывает AddPipe()
392     Операция — StringBuilder << TEXT("AlwaysExecuteBindingsOnSetSource")
396 Если (Args.bAddCreationMode)
398   Операция — StringBuilder << TEXT("\n    CreationType: ")
399   Если ((Flags & (uint16)EFlags::TypeCreateInstance) != 0)
401     Операция — StringBuilder << TEXT("CreateInstance")
402     Если ((Flags & (uint16)EFlags::IsViewModelInstanceExposed) != 0)
404       Операция — StringBuilder << TEXT(", InstanceExposed")
407   Иначе
407     Если (Resolver)
409       Операция — StringBuilder << Resolver->GetClass()->GetFullName()
411     Иначе
411       Если (GlobalViewModelInstance.IsValid())
413         Операция — StringBuilder << TEXT("GlobalCollection={")
414         Если (GlobalViewModelInstance.ContextClass)
416           Операция — StringBuilder << GlobalViewModelInstance.ContextClass->GetPathName()
418         Иначе
420           Операция — StringBuilder << TEXT("<Invalid>")
422         Операция — StringBuilder << TEXT(", ")
423         Операция — StringBuilder << GlobalViewModelInstance.ContextName
424         Операция — StringBuilder << TEXT("}")
426       Иначе
426         Если (FieldPath.IsValid())
428           Операция — StringBuilder << TEXT("Path=")
429           Объявляет — TValueOrError<FString, FString> FieldPathString = ViewClass->GetBindingLibrary().FieldPathToString(FieldPath, Args.bUseDisplayName);
430           Если (FieldPathString.HasValue())
432             Операция — StringBuilder << FieldPathString.GetValue()
434           Иначе
436             Операция — StringBuilder << TEXT("<Error>")
437             Операция — StringBuilder << FieldPathString.GetError()
440         Иначе
442           Операция — StringBuilder << TEXT("None")
446 Возвращает StringBuilder.ToString()
```

<a id="sym-694003"></a>

## FMVVMViewClass_Source::ToString::__anon906a2b530302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 293 · function

```
FMVVMViewClass_Source::ToString::__anon906a2b530302()
```

Лямбда AST · строки 293–299

```
292 Захват лямбды — [&StringBuilder, &bHasFlag]
294 Если (bHasFlag)
296   Операция — StringBuilder << TEXT('|')
298 Записывает в bHasFlag значение true
```

<a id="sym-694004"></a>

## FMVVMViewClass_Binding::GetExecuteMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 463 · function

```
EMVVMExecutionMode FMVVMViewClass_Binding::GetExecuteMode() const
```

AST · строки 463–481

```
465 Операция — struct FLocal { FLocal() { IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode")); if (ensure(CVarDefaultExecutionMode)) { DefaultMode = (EMVVMExecutionMode)CVarDefaultExecutionMode->GetInt(); } } EMVVMExecutionMode DefaultMode = EMVVMExecutionMode::DelayedWhenSharedElseImmediate; }
477 Объявляет — static FLocal Local;
479 Объявляет — EMVVMExecutionMode Result = (Flags & (uint8)EFlags::OverrideExecuteMode) == 0 ? Local.DefaultMode : ExecutionMode;
480 Возвращает Result == EMVVMExecutionMode::DelayedWhenSharedElseImmediate ? (IsShared() ? EMVVMExecutionMode::Delayed : EMVVMExecutionMode::Immediate) : Result
```

<a id="sym-694005"></a>

## FMVVMViewClass_Binding::GetExecuteMode::FLocal::FLocal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 467 · function

```
FMVVMViewClass_Binding::GetExecuteMode::FLocal::FLocal()
```

AST · строки 467–474

```
469 Объявляет — IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode"));
470 Если (ensure(CVarDefaultExecutionMode))
472   Записывает в DefaultMode значение (EMVVMExecutionMode)CVarDefaultExecutionMode->GetInt()
```

<a id="sym-694006"></a>

## FMVVMViewClass_Binding::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 484 · function

```
FMVVMViewClass_Binding::FToStringArgs FMVVMViewClass_Binding::FToStringArgs::Short()
```

Границы Ctags · строки 484–493

```
486 Объявляет — FToStringArgs Result;
487 Записывает в Result.bUseDisplayName значение false
488 Записывает в Result.bAddFlags значение false
489 Записывает в Result.bAddBindingId значение false
490 Записывает в Result.bAddBindingFields значение true
491 Записывает в Result.bAddSources значение false
492 Возвращает Result
```

<a id="sym-694007"></a>

## FMVVMViewClass_Binding::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 495 · function

```
FMVVMViewClass_Binding::FToStringArgs FMVVMViewClass_Binding::FToStringArgs::All()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 495–498

```
497 Возвращает FToStringArgs()
```

<a id="sym-694008"></a>

## FMVVMViewClass_Binding::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 500 · function

```
FString FMVVMViewClass_Binding::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

AST с фрагментами · строки 500–680

```
502 Объявляет — TStringBuilder<1024> StringBuilder;
504 Объявляет — bool bAddNewLine = false;
505 Объявляет — auto AddNewLine = [&StringBuilder, &bAddNewLine]() { if (bAddNewLine) { StringBuilder << TEXT("\n    "); } bAddNewLine = true; };
514 Ветка препроцессора — #if WITH_EDITOR
515   Если (Args.bAddBindingId)
517     Вызывает AddNewLine()
518     Операция — StringBuilder << TEXT("BindingId: ")
519     Вызывает EditorId.AppendString(StringBuilder)
523 Если (Args.bAddBindingFields)
525   Если (GetBinding().IsValid())
527     Вызывает AddNewLine()
528     Операция — StringBuilder << TEXT("Binding: ")
530     Объявляет — FString SourceString;
531     Объявляет — FString DestinationString;
532     Объявляет — FString ConversionString;
533     Объявляет — bool bErrorStrings = false;
534     Если (GetBinding().GetSourceFieldPath().IsValid())
536       Объявляет — TValueOrError<FString, FString> SourceFieldPathString = ViewClass->GetBindingLibrary().FieldPathToString(GetBinding().GetSourceFieldPath(), Args.bUseDisplayName);
537       Записывает в SourceString значение SourceFieldPathString.HasValue() ? SourceFieldPathString.StealValue() : SourceFieldPathString.StealError()
538       Записывает в bErrorStrings значение bErrorStrings || SourceFieldPathString.HasError()
541     Объявляет — TValueOrError<FString, FString> DestinationFieldPathString = ViewClass->GetBindingLibrary().FieldPathToString(GetBinding().GetDestinationFieldPath(), Args.bUseDisplayName);
542     Записывает в DestinationString значение DestinationFieldPathString.HasValue() ? DestinationFieldPathString.StealValue() : DestinationFieldPathString.StealError()
543     Записывает в bErrorStrings значение bErrorStrings || DestinationFieldPathString.HasError()
545     Если (GetBinding().GetConversionFunctionFieldPath().IsValid())
547       Объявляет — TValueOrError<FString, FString> ConversionFieldPathString = ViewClass->GetBindingLibrary().FieldPathToString(GetBinding().GetConversionFunctionFieldPath(), Args.bUseDisplayName);
548       Записывает в ConversionString значение ConversionFieldPathString.HasValue() ? ConversionFieldPathString.StealValue() : ConversionFieldPathString.StealError()
549       Записывает в bErrorStrings значение bErrorStrings || ConversionFieldPathString.HasError()
552     Если (bErrorStrings)
554       Операция — StringBuilder << TEXT("Error: ")
557     Если (Args.bUseDisplayName)
559       Операция — StringBuilder << TEXT('"')
561     Операция — StringBuilder << DestinationString
562     Если (Args.bUseDisplayName)
564       Операция — StringBuilder << TEXT('"')
567     Если (GetBinding().IsRuntimeBinding())
569       Операция — StringBuilder << TEXT(" = ")
570       Если (GetBinding().GetConversionFunctionFieldPath().IsValid())
572         Если (Args.bUseDisplayName)
574           Операция — StringBuilder << TEXT('"')
576         Операция — StringBuilder << ConversionString
577         Если (Args.bUseDisplayName)
579           Операция — StringBuilder << TEXT('"')
581         Операция — StringBuilder << TEXT(" ( ")
584       Если (!GetBinding().HasComplexConversionFunction())
586         Если (Args.bUseDisplayName)
588           Операция — StringBuilder << TEXT('"')
590         Операция — StringBuilder << SourceString
591         Если (Args.bUseDisplayName)
593           Операция — StringBuilder << TEXT('"')
597       Если (GetBinding().GetConversionFunctionFieldPath().IsValid())
599         Операция — StringBuilder << TEXT(" )")
602     Иначе
604       Операция — StringBuilder << TEXT("()")
607   Иначе
609     Операция — StringBuilder << TEXT("!!Invalid Binding Error!!")
613 Если (Args.bAddSources)
615   Вызывает AddNewLine()
616   Операция — StringBuilder << TEXT("Sources: 0x")
617   Операция — StringBuilder << FString::Printf(TEXT("%" UINT64_x_FMT), SourceBitField)
620 Если (Args.bAddFlags)
622   Вызывает AddNewLine()
623   Если ((Flags & (uint8)EFlags::OverrideExecuteMode) != 0)
625     Операция — StringBuilder << TEXT(", Mode: ")
626     Операция — StringBuilder << StaticEnum<EMVVMExecutionMode>()->GetNameByValue((int64)ExecutionMode)
629   Операция — StringBuilder << TEXT(", Flags: ")
631   Объявляет — bool bAddPipe = false;
632   Объявляет — auto AddPipe = [&StringBuilder, &bAddPipe]() { if (bAddPipe) { StringBuilder << TEXT('|'); } bAddPipe = true; };
641   Если ((Flags & (uint8)EFlags::OneWay) != 0)
643     Вызывает AddPipe()
644     Операция — StringBuilder << TEXT("OneWay")
646   Если ((Flags & (uint8)EFlags::Shared) != 0)
648     Вызывает AddPipe()
649     Операция — StringBuilder << TEXT("Shared")
651   Если ((Flags & (uint8)EFlags::OverrideExecuteMode) != 0)
653     Вызывает AddPipe()
654     Операция — StringBuilder << TEXT("OverrideExecuteMode")
656   Если ((Flags & (uint8)EFlags::EnabledByDefault) != 0)
658     Вызывает AddPipe()
659     Операция — StringBuilder << TEXT("Enabled")
662   Если (GetBinding().IsComplexBinding())
664     Вызывает AddPipe()
665     Операция — StringBuilder << TEXT("Complex")
667   Иначе
667     Если (GetBinding().HasComplexConversionFunction())
669       Вызывает AddPipe()
670       Операция — StringBuilder << TEXT("ComplexConversion")
672     Иначе
672       Если (GetBinding().HasSimpleConversionFunction())
674         Вызывает AddPipe()
675         Операция — StringBuilder << TEXT("SimpleConversion")
679 Возвращает StringBuilder.ToString()
```

<a id="sym-694009"></a>

## FMVVMViewClass_Binding::ToString::__anon906a2b530402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 506 · function

```
FMVVMViewClass_Binding::ToString::__anon906a2b530402()
```

Лямбда AST · строки 506–512

```
505 Захват лямбды — [&StringBuilder, &bAddNewLine]
507 Если (bAddNewLine)
509   Операция — StringBuilder << TEXT("\n    ")
511 Записывает в bAddNewLine значение true
```

<a id="sym-694010"></a>

## FMVVMViewClass_Binding::ToString::__anon906a2b530502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 633 · function

```
FMVVMViewClass_Binding::ToString::__anon906a2b530502()
```

Лямбда AST · строки 633–639

```
632 Захват лямбды — [&StringBuilder, &bAddPipe]
634 Если (bAddPipe)
636   Операция — StringBuilder << TEXT('|')
638 Записывает в bAddPipe значение true
```

<a id="sym-694011"></a>

## FMVVMViewClass_EvaluateSource::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 687 · function

```
FMVVMViewClass_EvaluateSource::FToStringArgs FMVVMViewClass_EvaluateSource::FToStringArgs::Short()
```

Границы Ctags · строки 687–692

```
689 Объявляет — FToStringArgs Result;
690 Записывает в Result.bUseDisplayName значение false
691 Возвращает Result
```

<a id="sym-694012"></a>

## FMVVMViewClass_EvaluateSource::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 694 · function

```
FMVVMViewClass_EvaluateSource::FToStringArgs FMVVMViewClass_EvaluateSource::FToStringArgs::All()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 694–697

```
696 Возвращает FToStringArgs()
```

<a id="sym-694013"></a>

## FMVVMViewClass_EvaluateSource::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 699 · function

```
FString FMVVMViewClass_EvaluateSource::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

AST · строки 699–722

```
701 Объявляет — TStringBuilder<1024> StringBuilder;
703 Если (ParentSource.IsValid())
705   Операция — StringBuilder << TEXT("Parent: ")
706   Операция — StringBuilder << ViewClass->GetSource(ParentSource).GetName()
709 Если (ParentFieldId.IsValid())
711   Операция — StringBuilder << TEXT("FieldId: ")
712   Операция — StringBuilder << ParentFieldId.GetFieldName()
715 Если (ToEvaluate.IsValid())
717   Операция — StringBuilder << TEXT("Source: ")
718   Операция — StringBuilder << ViewClass->GetSource(ToEvaluate).GetName()
721 Возвращает StringBuilder.ToString()
```

<a id="sym-694014"></a>

## FMVVMViewClass_Event::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 729 · function

```
FMVVMViewClass_Event::FToStringArgs FMVVMViewClass_Event::FToStringArgs::Short()
```

Границы Ctags · строки 729–734

```
731 Объявляет — FToStringArgs Result;
732 Записывает в Result.bUseDisplayName значение false
733 Возвращает Result
```

<a id="sym-694015"></a>

## FMVVMViewClass_Event::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 736 · function

```
FMVVMViewClass_Event::FToStringArgs FMVVMViewClass_Event::FToStringArgs::All()
```

Границы Ctags · строки 736–741

```
738 Объявляет — FToStringArgs Result;
739 Записывает в Result.bUseDisplayName значение true
740 Возвращает Result
```

<a id="sym-694016"></a>

## FMVVMViewClass_Event::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 743 · function

```
FString FMVVMViewClass_Event::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

AST · строки 743–775

```
745 Объявляет — TStringBuilder<1024> StringBuilder;
747 Если (GetMulticastDelegatePath().IsValid())
749   Операция — StringBuilder << TEXT("Event: ")
751   Если (Args.bUseDisplayName)
753     Операция — StringBuilder << TEXT('"')
756   Объявляет — TValueOrError<FString, FString> SourceFieldPathString = ViewClass->GetBindingLibrary().FieldPathToString(GetMulticastDelegatePath(), Args.bUseDisplayName);
757   Операция — StringBuilder << (SourceFieldPathString.HasValue() ? SourceFieldPathString.StealValue() : SourceFieldPathString.StealError())
759   Если (Args.bUseDisplayName)
761     Операция — StringBuilder << TEXT("\"\n")
765 Если (SourceToReevaluate.IsValid())
767   Операция — StringBuilder << TEXT("SourceName: ")
768   Операция — StringBuilder << ViewClass->GetSource(SourceToReevaluate).GetName()
771 Операция — StringBuilder << TEXT(", Function: ")
772 Операция — StringBuilder << GetUserWidgetFunctionName()
774 Возвращает StringBuilder.ToString()
```

<a id="sym-694017"></a>

## UMVVMViewClass::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 782 · function

```
void UMVVMViewClass::Initialize(UUserWidget * UserWidget)
```

AST · строки 782–791

```
784 Вызывает ensure(UserWidget->GetExtension<UMVVMView>() == nullptr)
785 Объявляет — UMVVMView* View = UserWidget->AddExtension<UMVVMView>();
786 Если (ensure(View))
788   Вызывает View->SetFlags(RF_Transient)
789   Вызывает View->ConstructView(this)
```

<a id="sym-694018"></a>

## UMVVMViewClass::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 793 · function

```
void UMVVMViewClass::Construct(UUserWidget * UserWidget)
```

AST · строки 793–828

```
795 Операция — ++ViewCounter
796 Вызывает ensure(ViewCounter <= std::numeric_limits<int32>::max())
798 Если (ViewCounter == 1)
800   Вызывает BindingLibrary.Load()
803   Перебор — for (const FMVVMViewClass_Source& Source : Sources)
805     Объявляет — const TArrayView<const FMVVMViewClass_FieldId> SourceFieldIds = Source.GetFieldIds();
806     Если (SourceFieldIds.Num() > 0)
808       Объявляет — const UClass* SourceClass = CastChecked<UClass>(Source.GetSourceClass());
809       Вызывает check(SourceClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
810       Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = SourceClass->GetDefaultObject();
812       Перебор — for (const FMVVMViewClass_FieldId& SourceFieldId : SourceFieldIds)
814         Объявляет — UE::FieldNotification::FFieldId FieldId = Interface->GetFieldNotificationDescriptor().GetField(SourceClass, SourceFieldId.GetName());
815         Записывает в const_cast<FMVVMViewClass_FieldId&>(SourceFieldId).FieldIndex значение FieldId.GetIndex()
821 Ветка препроцессора — #if WITH_EDITOR
822   Если (GEditor)
824     Объявляет — FModelViewViewModelModule& Module = FModuleManager::GetModuleChecked<FModelViewViewModelModule>("ModelViewViewModel");
825     Вызывает Module.OnBlueprintCompiled.AddUObject(this, &UMVVMViewClass::HandleBlueprintCompiled)
```

<a id="sym-694019"></a>

## UMVVMViewClass::Destruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 831 · function

```
void UMVVMViewClass::Destruct(UUserWidget * UserWidget)
```

AST · строки 831–870

```
833 Ветка препроцессора — #if WITH_EDITOR
834   Если (UserWidget)
836     Объявляет — bool bIsAnyViewFromThisClass = false;
837     Перебор — for (UUserWidgetExtension* Extension : UserWidget->GetExtensions(UMVVMView::StaticClass()))
839       Если (UMVVMView* View = Cast<UMVVMView>(Extension))
841         Если (View->GetViewClass() == this)
843           Записывает в bIsAnyViewFromThisClass значение true
844           Выходит из ближайшего цикла или switch — break;
849     Если (!bIsAnyViewFromThisClass)
851       Завершает вызов без значения
856 Операция — --ViewCounter
857 Вызывает ensure(ViewCounter >= 0)
858 Если (ViewCounter == 0)
860   Вызывает BindingLibrary.Unload()
863 Ветка препроцессора — #if WITH_EDITOR
864   Если (GEditor && BlueprintCompiledHandle.IsValid())
866     Объявляет — FModelViewViewModelModule& Module = FModuleManager::GetModuleChecked<FModelViewViewModelModule>("ModelViewViewModel");
867     Вызывает Module.OnBlueprintCompiled.Remove(BlueprintCompiledHandle)
```

<a id="sym-694020"></a>

## UMVVMViewClass::BeginDestroy

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 873 · function

```
void UMVVMViewClass::BeginDestroy()
```

AST · строки 873–881

```
875 Если (GEditor && BlueprintCompiledHandle.IsValid())
877   Вызывает GEditor->OnBlueprintCompiled().Remove(BlueprintCompiledHandle)
878   Вызывает BlueprintCompiledHandle.Reset()
880 Вызывает Super::BeginDestroy()
```

<a id="sym-694021"></a>

## UMVVMViewClass::HandleBlueprintCompiled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 883 · function

```
void UMVVMViewClass::HandleBlueprintCompiled()
```

AST · строки 883–890

```
886 Если (ViewCounter > 0)
888   Вызывает BindingLibraryDirty.store(true, std::memory_order_relaxed)
```

<a id="sym-694022"></a>

## UMVVMViewClass::ReloadIfDirty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 892 · function

```
void UMVVMViewClass::ReloadIfDirty() const
```

AST · строки 892–902

```
894 Если (BindingLibraryDirty.load(std::memory_order_relaxed))
896   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMVVMViewClass::ReloadIfDirty)
897   Объявляет — UMVVMViewClass* MutableThis = const_cast<UMVVMViewClass*>(this);
898   Вызывает MutableThis->BindingLibraryDirty.store(false, std::memory_order_relaxed)
899   Вызывает MutableThis->BindingLibrary.Unload()
900   Вызывает MutableThis->BindingLibrary.Load()
```

<a id="sym-694023"></a>

## UMVVMViewClass::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 907 · function

```
UMVVMViewClass::FToStringArgs UMVVMViewClass::FToStringArgs::Short()
```

Границы Ctags · строки 907–914

```
909 Объявляет — FToStringArgs Result;
910 Записывает в Result.Source значение FMVVMViewClass_Source::FToStringArgs::Short()
911 Записывает в Result.Binding значение FMVVMViewClass_Binding::FToStringArgs::Short()
912 Записывает в Result.Event значение FMVVMViewClass_Event::FToStringArgs::Short()
913 Возвращает Result
```

<a id="sym-694024"></a>

## UMVVMViewClass::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 916 · function

```
UMVVMViewClass::FToStringArgs UMVVMViewClass::FToStringArgs::All()
```

Границы Ctags · строки 916–923

```
918 Объявляет — FToStringArgs Result;
919 Записывает в Result.Source значение FMVVMViewClass_Source::FToStringArgs::All()
920 Записывает в Result.Binding значение FMVVMViewClass_Binding::FToStringArgs::All()
921 Записывает в Result.Event значение FMVVMViewClass_Event::FToStringArgs::All()
922 Возвращает Result
```

<a id="sym-694025"></a>

## UMVVMViewClass::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewClass.cpp, строка 925 · function

```
FString UMVVMViewClass::ToString(FToStringArgs Args) const
```

AST · строки 925–979

```
927 Объявляет — bool bPreviousLoad = ViewCounter > 0;
928 Если (!bPreviousLoad)
930   Вызывает const_cast<UMVVMViewClass*>(this)->BindingLibrary.Load()
933 Объявляет — TStringBuilder<2048> Builder;
934 Операция — Builder << TEXT("Sources: ")
935 Цикл — for (int32 Index = 0; Index < GetSources().Num(); ++Index)
937   Объявляет — const FMVVMViewClass_Source& Source = GetSources()[Index];
938   Операция — Builder << TEXT("\n")
939   Операция — Builder << TEXT('(') << Index << TEXT(')')
940   Операция — Builder << Source.ToString(this, Args.Source)
943 Операция — Builder << TEXT("\nBindings: ")
944 Операция — Builder << TEXT("Sources: ")
945 Цикл — for (int32 Index = 0; Index < GetBindings().Num(); ++Index)
947   Объявляет — const FMVVMViewClass_Binding& Binding = GetBindings()[Index];
948   Операция — Builder << TEXT("\n")
949   Операция — Builder << TEXT('(') << Index << TEXT(')')
950   Операция — Builder << Binding.ToString(this, Args.Binding)
953 Операция — Builder << TEXT("\nEvaluates: ")
954 Цикл — for (int32 Index = 0; Index < GetEvaluateSources().Num(); ++Index)
956   Объявляет — const FMVVMViewClass_EvaluateSource& EvaluateSource = GetEvaluateSources()[Index];
957   Операция — Builder << TEXT("\n")
958   Операция — Builder << TEXT('(') << Index << TEXT(')')
959   Операция — Builder << EvaluateSource.ToString(this, Args.Evaluate)
962 Операция — Builder << TEXT("\nEvents: ")
963 Цикл — for (int32 Index = 0; Index < GetEvents().Num(); ++Index)
965   Объявляет — const FMVVMViewClass_Event& Event = GetEvents()[Index];
966   Операция — Builder << TEXT("\n")
967   Операция — Builder << TEXT('(') << Index << TEXT(')')
968   Операция — Builder << Event.ToString(this, Args.Event)
971 Если (!bPreviousLoad)
973   Ветка препроцессора — #if WITH_EDITOR
974     Вызывает const_cast<UMVVMViewClass*>(this)->BindingLibrary.Unload()
978 Возвращает Builder.ToString()
```

<a id="sym-694026"></a>

## UMVVMViewModelContextResolver::DoesSupportViewModelClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewModelContextResolver.cpp, строка 12 · function

```
bool UMVVMViewModelContextResolver::DoesSupportViewModelClass(const UClass * Class) const
```

AST · строки 12–48

```
14 Если (Class == nullptr)
16   Возвращает false
19 Объявляет — auto ContainsByPredicate = [Class](const TArray<FSoftClassPath>& List) { return List.ContainsByPredicate( [Class](const FSoftClassPath& Other) { const UClass* OtherClass = Other.ResolveClass(); return OtherClass ? Class->IsChildOf(OtherClass) : false; }); };
29 Если (AllowedViewModelClasses.Num() > 0)
31   Объявляет — bool bContains = ContainsByPredicate(AllowedViewModelClasses);
32   Если (!bContains)
34     Возвращает false
38 Если (DeniedViewModelClasses.Num() > 0)
40   Объявляет — bool bContains = ContainsByPredicate(DeniedViewModelClasses);
41   Если (bContains)
43     Возвращает false
47 Возвращает true
```

<a id="sym-694027"></a>

## UMVVMViewModelContextResolver::DoesSupportViewModelClass::__anon7b4936e50102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewModelContextResolver.cpp, строка 20 · function

```
UMVVMViewModelContextResolver::DoesSupportViewModelClass::__anon7b4936e50102(const TArray<FSoftClassPath>& List)
```

Лямбда AST · строки 20–27

```
19 Захват лямбды — [Class]
21 Возвращает List.ContainsByPredicate( [Class](const FSoftClassPath& Other) { const UClass* OtherClass = Other.ResolveClass(); return OtherClass ? Class->IsChildOf(OtherClass) : false; })
```

<a id="sym-694028"></a>

## UMVVMViewModelContextResolver::DoesSupportViewModelClass::__anon7b4936e50102::__anon7b4936e50202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/View/MVVMViewModelContextResolver.cpp, строка 23 · function

```
UMVVMViewModelContextResolver::DoesSupportViewModelClass::__anon7b4936e50102::__anon7b4936e50202(const FSoftClassPath& Other)
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [Class]
24 Объявляет — const UClass* OtherClass = Other.ResolveClass();
25 Возвращает OtherClass ? Class->IsChildOf(OtherClass) : false
```

<a id="sym-694029"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 10 · function

```
FDelegateHandle UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate(UObject * InOwner,UE::FieldNotification::FFieldId InFieldId,INotifyFieldValueChanged::FFieldValueChangedDelegate InNewDelegate)
```

AST · строки 10–23

```
12 Объявляет — FDelegateHandle Result;
13 Если (InFieldId.IsValid())
15   Записывает в Result значение Delegates.Add(InOwner, InFieldId, MoveTemp(InNewDelegate))
16   Если (Result.IsValid())
18     Вызывает EnabledFieldNotifications.PadToNum(InFieldId.GetIndex() + 1, false)
19     Записывает в EnabledFieldNotifications[InFieldId.GetIndex()] значение true
22 Возвращает Result
```

<a id="sym-694030"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 26 · function

```
void UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate(UObject * InOwner,const UE::FieldNotification::FFieldId InFieldId,const FFieldValueChangedDynamicDelegate & InDelegate)
```

AST · строки 26–37

```
28 Если (InFieldId.IsValid())
30   Объявляет — FDelegateHandle Result = Delegates.Add(InOwner, InFieldId, InDelegate);
31   Если (Result.IsValid())
33     Вызывает EnabledFieldNotifications.PadToNum(InFieldId.GetIndex() + 1, false)
34     Записывает в EnabledFieldNotifications[InFieldId.GetIndex()] значение true
```

<a id="sym-694031"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 40 · function

```
bool UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate(UObject * InOwner,UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

AST · строки 40–50

```
42 Объявляет — bool bResult = false;
43 Если (InFieldId.IsValid() && InHandle.IsValid() && EnabledFieldNotifications.IsValidIndex(InFieldId.GetIndex()) && EnabledFieldNotifications[InFieldId.GetIndex()])
45   Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult RemoveResult = Delegates.RemoveFrom(InOwner, InFieldId, InHandle);
46   Записывает в bResult значение RemoveResult.bRemoved
47   Записывает в EnabledFieldNotifications[InFieldId.GetIndex()] значение RemoveResult.bHasOtherBoundDelegates
49 Возвращает bResult
```

<a id="sym-694032"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 53 · function

```
bool UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate(UObject * InOwner,const UE::FieldNotification::FFieldId InFieldId,const FFieldValueChangedDynamicDelegate & InDelegate)
```

AST · строки 53–63

```
55 Объявляет — bool bResult = false;
56 Если (InFieldId.IsValid() && EnabledFieldNotifications.IsValidIndex(InFieldId.GetIndex()) && EnabledFieldNotifications[InFieldId.GetIndex()])
58   Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult RemoveResult = Delegates.RemoveFrom(InOwner, InFieldId, InDelegate);
59   Записывает в bResult значение RemoveResult.bRemoved
60   Записывает в EnabledFieldNotifications[InFieldId.GetIndex()] значение RemoveResult.bHasOtherBoundDelegates
62 Возвращает bResult
```

<a id="sym-694033"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 66 · function

```
int32 UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates(UObject * InOwner,FDelegateUserObjectConst InUserObject)
```

AST · строки 66–76

```
68 Объявляет — int32 bResult = 0;
69 Если (InUserObject)
71   Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveAllResult RemoveResult = Delegates.RemoveAll(InOwner, InUserObject);
72   Записывает в bResult значение RemoveResult.RemoveCount
73   Записывает в EnabledFieldNotifications значение RemoveResult.HasFields
75 Возвращает bResult
```

<a id="sym-694034"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 79 · function

```
int32 UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates(UObject * InOwner,UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

AST · строки 79–89

```
81 Объявляет — int32 bResult = 0;
82 Если (InFieldId.IsValid() && InUserObject)
84   Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveAllResult RemoveResult = Delegates.RemoveAll(InOwner, InFieldId, InUserObject);
85   Записывает в bResult значение RemoveResult.RemoveCount
86   Записывает в EnabledFieldNotifications значение RemoveResult.HasFields
88 Возвращает bResult
```

<a id="sym-694035"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 92 · function

```
void UE::MVVM::FMVVMFieldNotificationDelegates::BroadcastFieldValueChanged(UObject * InOwner,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 92–98

```
94 Если (InFieldId.IsValid() && EnabledFieldNotifications.IsValidIndex(InFieldId.GetIndex()) && EnabledFieldNotifications[InFieldId.GetIndex()])
96   Вызывает Delegates.Broadcast(InOwner, InFieldId)
```

<a id="sym-694036"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMFieldNotificationDelegates.cpp, строка 100 · function

```
TArray<UE::FieldNotification::FFieldMulticastDelegate::FDelegateView> UE::MVVM::FMVVMFieldNotificationDelegates::GetView() const
```

Возвращает результат Delegates.GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Delegates.GetView()
```

<a id="sym-694037"></a>

## UMVVMInstancedViewModelGeneratedClass::GetAuthoritativeClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 10 · function

```
UClass * UMVVMInstancedViewModelGeneratedClass::GetAuthoritativeClass()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 10–13

```
12 Возвращает this
```

<a id="sym-694038"></a>

## UMVVMInstancedViewModelGeneratedClass::PurgeClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 15 · function

```
void UMVVMInstancedViewModelGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

AST · строки 15–19

```
17 Вызывает Super::PurgeClass(bRecompilingOnLoad)
18 Вызывает PurgeNativeRepNotifyFunctions()
```

<a id="sym-694039"></a>

## UMVVMInstancedViewModelGeneratedClass::AddNativeRepNotifyFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 21 · function

```
void UMVVMInstancedViewModelGeneratedClass::AddNativeRepNotifyFunction(UFunction * Function,const FProperty * Property)
```

AST · строки 21–28

```
23 Если (Property && Function && Property->RepNotifyFunc == Function->GetFName())
25   Вызывает OnRepFunctionToLink.Add(Function)
26   Вызывает OnRepToPropertyMap.Add(Function, Property)
```

<a id="sym-694040"></a>

## UMVVMInstancedViewModelGeneratedClass::PurgeNativeRepNotifyFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 30 · function

```
void UMVVMInstancedViewModelGeneratedClass::PurgeNativeRepNotifyFunctions()
```

AST · строки 30–34

```
32 Вызывает OnRepFunctionToLink.Empty()
33 Вызывает OnRepToPropertyMap.Empty()
```

<a id="sym-694041"></a>

## UMVVMInstancedViewModelGeneratedClass::Link

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 37 · function

```
void UMVVMInstancedViewModelGeneratedClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 37–60

```
39 Вызывает Super::Link(Ar, bRelinkExistingProperties)
41 Вызывает OnRepFunctionToLink.RemoveAllSwap([](UFunction* Other){ return Other == nullptr; }, EAllowShrinking::Yes)
43 Перебор — for (UFunction* OnRep : OnRepFunctionToLink)
45   Вызывает NativeFunctionLookupTable.Emplace(OnRep->GetFName(), &UMVVMInstancedViewModelGeneratedClass::K2_CallNativeOnRep)
48 Вызывает OnRepToPropertyMap.Empty()
49 Цикл — for (TFieldIterator<FProperty> PropertyIter(this, EFieldIteratorFlags::ExcludeSuper); PropertyIter; ++PropertyIter)
51   Если (!PropertyIter->RepNotifyFunc.IsNone())
53     Объявляет — TObjectPtr<UFunction>* FoundFunction = OnRepFunctionToLink.FindByPredicate([FunctionName = PropertyIter->RepNotifyFunc](const UFunction* Other){ return Other->GetFName() == FunctionName; });
54     Если (FoundFunction)
56       Вызывает OnRepToPropertyMap.Add(FoundFunction->Get(), *PropertyIter)
```

<a id="sym-694042"></a>

## UMVVMInstancedViewModelGeneratedClass::Link::__anonefacfd3d0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 41 · function

```
UMVVMInstancedViewModelGeneratedClass::Link::__anonefacfd3d0102(UFunction* Other)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает Other == nullptr
```

<a id="sym-694043"></a>

## UMVVMInstancedViewModelGeneratedClass::Link::__anonefacfd3d0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 53 · function

```
UMVVMInstancedViewModelGeneratedClass::Link::__anonefacfd3d0202(const UFunction* Other)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [FunctionName = PropertyIter->RepNotifyFunc]
53 Возвращает Other->GetFName() == FunctionName
```

<a id="sym-694044"></a>

## DEFINE_FUNCTION

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 62 · function

```
DEFINE_FUNCTION(UMVVMInstancedViewModelGeneratedClass::K2_CallNativeOnRep)
```

AST · строки 62–89

```
64 Объявляет — UObject* CallingObject = P_THIS_OBJECT;
66 Операция — P_NATIVE_BEGIN
68 Если (CallingObject == nullptr || !CallingObject->GetClass()->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
70   Завершает вызов без значения
72 Объявляет — UMVVMInstancedViewModelGeneratedClass* GeneratedClass = Cast<UMVVMInstancedViewModelGeneratedClass>(CallingObject->GetClass());
73 Если (!ensure(GeneratedClass))
75   Завершает вызов без значения
78 Объявляет — FName PropertyName;
80 Объявляет — const UFunction* Function = Stack.CurrentNativeFunction;
81 Объявляет — const FProperty* const* FoundProperty = GeneratedClass->OnRepToPropertyMap.Find(TObjectKey<UFunction>(Function));
82 Если (FoundProperty)
84   Вызывает GeneratedClass->OnPropertyReplicated(CallingObject, *FoundProperty)
88 Операция — P_NATIVE_END
```

<a id="sym-694045"></a>

## UMVVMInstancedViewModelGeneratedClass::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 91 · function

```
void UMVVMInstancedViewModelGeneratedClass::BroadcastFieldValueChanged(UObject * Object,const FProperty * Property)
```

AST · строки 91–99

```
93 Объявляет — TScriptInterface<INotifyFieldValueChanged> CallingInterface = Object;
94 Объявляет — UE::FieldNotification::FFieldId FieldId = CallingInterface->GetFieldNotificationDescriptor().GetField(Object->GetClass(), Property->GetFName());
95 Если (FieldId.IsValid())
97   Вызывает CallingInterface->BroadcastFieldValueChanged(FieldId)
```

<a id="sym-694046"></a>

## UMVVMInstancedViewModelGeneratedClass::OnPropertyReplicated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Private/ViewModel/MVVMInstancedViewModelGeneratedClass.cpp, строка 101 · function

```
void UMVVMInstancedViewModelGeneratedClass::OnPropertyReplicated(UObject * Object,const FProperty * Property)
```

Передаёт управление BroadcastFieldValueChanged с аргументами Object, Property. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает BroadcastFieldValueChanged(Object, Property)
```

<a id="sym-694047"></a>

## UMVVMFontConversionLibrary::Conv_SetScalarParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 38 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetScalarParameter(FSlateFontInfo Font,FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693709)

Комментарий исходника

```
Sets a scalar value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694048"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 48 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameter(FSlateFontInfo Font,FName ParameterName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693710)

Комментарий исходника

```
Sets a vector value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694049"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameter_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 58 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameter_FColor(FSlateFontInfo Font,FName ParameterName,FColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693711)

Комментарий исходника

```
Sets a vector value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694050"></a>

## UMVVMFontConversionLibrary::Conv_SetTextureParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 68 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetTextureParameter(FSlateFontInfo Font,FName ParameterName,UTexture * Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693712)

Комментарий исходника

```
Sets a texture value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694051"></a>

## UMVVMFontConversionLibrary::Conv_SetScalarParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 79 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetScalarParameterMID(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693713)

Комментарий исходника

```
Sets a scalar value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on
@param Material		Material to set on the font
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694052"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 90 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameterMID(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693714)

Комментарий исходника

```
Sets a vector value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on
@param Material		Material to set on the font
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694053"></a>

## UMVVMFontConversionLibrary::Conv_SetVectorParameterMID_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 101 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetVectorParameterMID_FColor(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,FColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693715)

Комментарий исходника

```
Sets a vector value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on
@param Material		Material to set on the font
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694054"></a>

## UMVVMFontConversionLibrary::Conv_SetTextureParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 112 · prototype

```
UE_API FSlateFontInfo UMVVMFontConversionLibrary::Conv_SetTextureParameterMID(FSlateFontInfo Font,UMaterialInterface * Material,FName ParameterName,UTexture * Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693716)

Комментарий исходника

```
Sets a texture value on a font material assuming it exists, handles MID existance appropriately

@param Font			Font with a material we want to set a parameter on
@param Material		Material to set on the font
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694055"></a>

## UMVVMFontConversionLibrary::TryGetDynamicMaterial

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMFontConversionLibrary.h, строка 119 · prototype

```
UMaterialInstanceDynamic * UMVVMFontConversionLibrary::TryGetDynamicMaterial(FSlateFontInfo & InFont,UObject * InOuter,UMaterialInterface * InMaterial=nullptr)
```

[Разбор связанной реализации](symbols-0694.md#sym-693717)

Комментарий исходника

```
Tries to get a Material Instance Dynamic from the font, will create one if possible using the provided outer, else returns nullptr
```

<a id="sym-694056"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 38 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameter(FSlateBrush Brush,FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693718)

Комментарий исходника

```
Sets a scalar value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694057"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 48 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter(FSlateBrush Brush,FName ParameterName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693719)

Комментарий исходника

```
Sets a vector value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694058"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 58 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameter_FColor(FSlateBrush Brush,FName ParameterName,FColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693720)

Комментарий исходника

```
Sets a vector value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694059"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 69 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameter(FSlateBrush Brush,FName ParameterName,UTexture * Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693721)

Комментарий исходника

```
Sets a texture value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on 
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694060"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 80 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetScalarParameterMID(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693722)

Комментарий исходника

```
Sets a scalar value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on
@param Material		Material to set on the brush
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694061"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 91 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693723)

Комментарий исходника

```
Sets a vector value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on
@param Material		Material to set on the brush
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694062"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID_FColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 102 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetVectorParameterMID_FColor(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,FColor Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693724)

Комментарий исходника

```
Sets a vector value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on
@param Material		Material to set on the brush
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694063"></a>

## UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameterMID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 114 · prototype

```
UE_API FSlateBrush UMVVMSlateBrushConversionLibrary::Conv_SetTextureParameterMID(FSlateBrush Brush,UMaterialInterface * Material,FName ParameterName,UTexture * Value)
```

[Разбор связанной реализации](symbols-0694.md#sym-693725)

Комментарий исходника

```
Sets a texture value on a brush material assuming it exists, handles MID existance appropriately

@param Brush			Brush with a material we want to set a parameter on
@param Material		Material to set on the brush
@param ParameterName	Name of material parameter to set
@param Value			Value to set material parameter to
```

<a id="sym-694064"></a>

## UMVVMSlateBrushConversionLibrary::TryGetDynamicMaterial

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ConversionLibraries/MVVMSlateBrushConversionLibrary.h, строка 121 · prototype

```
UMaterialInstanceDynamic * UMVVMSlateBrushConversionLibrary::TryGetDynamicMaterial(FSlateBrush & InBrush,UObject * InOuter,UMaterialInterface * InMaterial=nullptr)
```

[Разбор связанной реализации](symbols-0694.md#sym-693726)

Комментарий исходника

```
Tries to get a Material Instance Dynamic from the brush, will create one if possible using the provided outer, else returns nullptr
```

<a id="sym-694065"></a>

## FMVVMImplicitConverter::FMVVMImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ImplicitConverters/MVVMImplicitConverter.h, строка 13 · prototype

```
FMVVMImplicitConverter::FMVVMImplicitConverter()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694066"></a>

## FMVVMImplicitConverter::~FMVVMImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ImplicitConverters/MVVMImplicitConverter.h, строка 14 · prototype

```
FMVVMImplicitConverter::~FMVVMImplicitConverter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694067"></a>

## FMVVMImplicitConverter::CanConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ImplicitConverters/MVVMImplicitConverter.h, строка 16 · prototype

```
bool FMVVMImplicitConverter::CanConvertImplicitly(const FProperty * Source,const FProperty * Destination)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-694068"></a>

## FMVVMImplicitConverter::ConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ImplicitConverters/MVVMImplicitConverter.h, строка 17 · prototype

```
void FMVVMImplicitConverter::ConvertImplicitly(const FProperty * Source,const FProperty * Destination,void * Data)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-694069"></a>

## FMVVMNumericImplicitConverter::CanConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ImplicitConverters/MVVMNumericImplicitConverter.h, строка 13 · prototype

```
bool FMVVMNumericImplicitConverter::CanConvertImplicitly(const FProperty * Source,const FProperty * Destination)
```

[Разбор связанной реализации](symbols-0694.md#sym-693727)

<a id="sym-694070"></a>

## FMVVMNumericImplicitConverter::ConvertImplicitly

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/ImplicitConverters/MVVMNumericImplicitConverter.h, строка 14 · prototype

```
void FMVVMNumericImplicitConverter::ConvertImplicitly(const FProperty * Source,const FProperty * Destination,void * Data)
```

[Разбор связанной реализации](symbols-0694.md#sym-693728)

<a id="sym-694071"></a>

## UE::MVVM::BindingHelper::IsValidForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 23 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForSourceBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693730)

Комментарий исходника

```
Is the Property usable as a source (readable) by the binding system. It may required a Getter to read it.
```

<a id="sym-694072"></a>

## UE::MVVM::BindingHelper::IsValidForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 29 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForSourceBinding(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693732)

Комментарий исходника

```
Is the Function usable as a source (readable) by the binding system.
@note It may be a BlueprintGetter and binding to the Property would be better in the editor.
```

<a id="sym-694073"></a>

## UE::MVVM::BindingHelper::IsValidForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 35 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForSourceBinding(const FMVVMConstFieldVariant InField)
```

[Разбор связанной реализации](symbols-0694.md#sym-693734)

Комментарий исходника

```
Is the Field usable as a source (readable) by the binding system.
@note It may be a BlueprintGetter and binding to the Property would be better in the editor.
```

<a id="sym-694074"></a>

## UE::MVVM::BindingHelper::IsValidForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 38 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForDestinationBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693731)

Комментарий исходника

```
Is the Property usable as a destination (settable) by the binding system. It may required a Setter to write it.
```

<a id="sym-694075"></a>

## UE::MVVM::BindingHelper::IsValidForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 44 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForDestinationBinding(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693733)

Комментарий исходника

```
Is the Function usable as a destination (settable) by the binding system.
@note It may be a BlueprintSetter and binding to the Property would be better in the editor.
```

<a id="sym-694076"></a>

## UE::MVVM::BindingHelper::IsValidForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 50 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForDestinationBinding(const FMVVMConstFieldVariant InVariant)
```

[Разбор связанной реализации](symbols-0694.md#sym-693735)

Комментарий исходника

```
Is the Field usable as a destination (settable) by the binding system.
@note It may be a BlueprintSetter and binding to the Property would be better in the editor.
```

<a id="sym-694077"></a>

## UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 56 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693737)

Комментарий исходника

```
Is the Function usable as a conversion function by the binding system without any wrapper.
A simple conversion takes a single argument and returns a single value.
```

<a id="sym-694078"></a>

## UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 62 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693738)

Комментарий исходника

```
Is the Function usable as a conversion function by the binding system with a wrapper.
A complex conversion takes a no argument and returns a single value.
```

<a id="sym-694079"></a>

## UE::MVVM::BindingHelper::IsValidForDelegateSignatureBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 68 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForDelegateSignatureBinding(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693739)

Комментарий исходника

```
Is the Function usable as a delegate signature binding.
Delegate signature functions are used for binding to generated events
```

<a id="sym-694080"></a>

## UE::MVVM::BindingHelper::IsValidForEventBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 74 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForEventBinding(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693740)

Комментарий исходника

```
Is the Function usable as an event binding.
Events can trigger functions with any number of parameters and any return values.
```

<a id="sym-694081"></a>

## UE::MVVM::BindingHelper::IsValidForEventBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 79 · prototype

```
bool UE::MVVM::BindingHelper::IsValidForEventBinding(const FMVVMConstFieldVariant InVariant)
```

[Разбор связанной реализации](symbols-0694.md#sym-693736)

Комментарий исходника

```
Is the Field usable as an event binding by the binding system.
```

<a id="sym-694082"></a>

## UE::MVVM::BindingHelper::IsAccessibleDirectlyForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 83 · prototype

```
bool UE::MVVM::BindingHelper::IsAccessibleDirectlyForSourceBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693741)

Комментарий исходника

```
Is the Property usable as a source by the binding system and can it be read directly or it requires a Getter.
```

<a id="sym-694083"></a>

## UE::MVVM::BindingHelper::IsAccessibleDirectlyForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 86 · prototype

```
bool UE::MVVM::BindingHelper::IsAccessibleDirectlyForDestinationBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693742)

Комментарий исходника

```
Is the Property usable as a destination by the binding system and can it be write directly or it requires a Setter.
```

<a id="sym-694084"></a>

## UE::MVVM::BindingHelper::IsAccessibleWithGetterForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 89 · prototype

```
bool UE::MVVM::BindingHelper::IsAccessibleWithGetterForSourceBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693743)

Комментарий исходника

```
Is the Property usable as a source by the binding system and a Getter exists.
```

<a id="sym-694085"></a>

## UE::MVVM::BindingHelper::IsAccessibleWithSetterForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 92 · prototype

```
bool UE::MVVM::BindingHelper::IsAccessibleWithSetterForDestinationBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693744)

Комментарий исходника

```
Is the Property usable as a destination by the binding system and a Setter exists.
```

<a id="sym-694086"></a>

## UE::MVVM::BindingHelper::GetDelegateSignatureName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 98 · prototype

```
FName UE::MVVM::BindingHelper::GetDelegateSignatureName(FName InGraphName)
```

[Разбор связанной реализации](symbols-0694.md#sym-693745)

Комментарий исходника

```
Converts a given graph / function name into it's delegate signature name (By appending the correct UE suffix).
```

<a id="sym-694087"></a>

## UE::MVVM::BindingHelper::FindFieldByName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 104 · prototype

```
FMVVMFieldVariant UE::MVVM::BindingHelper::FindFieldByName(const UStruct * Container,FMVVMBindingName BindingName)
```

[Разбор связанной реализации](symbols-0694.md#sym-693746)

Комментарий исходника

```
Returns the Property or the Function that matches that BindingName.
@note It doesn't check for BlueprintGetter or BlueprintSetter.
```

<a id="sym-694088"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 106 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(const FMVVMConstFieldVariant & InField)
```

[Разбор связанной реализации](symbols-0694.md#sym-693751)

<a id="sym-694089"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 107 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(const FMVVMConstFieldVariant & InField)
```

[Разбор связанной реализации](symbols-0694.md#sym-693754)

<a id="sym-694090"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 108 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693749)

<a id="sym-694091"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 109 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0694.md#sym-693752)

<a id="sym-694092"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 110 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693750)

<a id="sym-694093"></a>

## UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 111 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693753)

<a id="sym-694094"></a>

## UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 114 · prototype

```
TValueOrError<const FProperty *,FText> UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693755)

Комментарий исходника

```
Returns the return property for a conversion function, or an error if the function is not valid as a conversion function.
```

<a id="sym-694095"></a>

## UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 117 · prototype

```
TValueOrError<TArray<const FProperty * >,FText> UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693756)

Комментарий исходника

```
Returns the argument properties for a conversion function, or an error if the function is not valid as a conversion function.
```

<a id="sym-694096"></a>

## UE::MVVM::BindingHelper::ArePropertiesCompatible

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 120 · prototype

```
bool UE::MVVM::BindingHelper::ArePropertiesCompatible(const FProperty * Source,const FProperty * Destination)
```

[Разбор связанной реализации](symbols-0694.md#sym-693761)

Комментарий исходника

```
Are type the same or could be converted at runtime.
```

<a id="sym-694097"></a>

## UE::MVVM::BindingHelper::GetReturnProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 129 · prototype

```
const FProperty * UE::MVVM::BindingHelper::GetReturnProperty(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693762)

Комментарий исходника

```
Returns the "return" property of the function. It can be a none-const ref/out argument.
int Foo(double) -> returns int
void Foo(int&, double) -> returns int
void Foo(const int&, double) -> returns null
int Foo(int&, double) -> returns null
```

<a id="sym-694098"></a>

## UE::MVVM::BindingHelper::GetFirstArgumentProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 137 · prototype

```
const FProperty * UE::MVVM::BindingHelper::GetFirstArgumentProperty(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693764)

Комментарий исходника

```
Returns the first argument property. Ref/Out argument have to be const.
int Foo(double) -> returns double
void Foo(int& Out, double) -> returns double
void Foo(const int& Out, double) -> returns int
```

<a id="sym-694099"></a>

## UE::MVVM::BindingHelper::GetAllArgumentProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 143 · prototype

```
TArray<const FProperty * > UE::MVVM::BindingHelper::GetAllArgumentProperties(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693765)

Комментарий исходника

```
Returns all argument properties of this function.
```

<a id="sym-694100"></a>

## UE::MVVM::BindingHelper::IsValidArgumentProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 148 · prototype

```
bool UE::MVVM::BindingHelper::IsValidArgumentProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0694.md#sym-693763)

Комментарий исходника

```
Returns true if the given property is a valid function argument property.
```

<a id="sym-694101"></a>

## UE::MVVM::BindingHelper::ExecuteBinding_NoCheck

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 162 · prototype

```
void UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(const FFieldContext & Source,const FFieldContext & Destination)
```

[Разбор связанной реализации](symbols-0694.md#sym-693768)

Комментарий исходника

```
Execute a binding that can be
  LocalValue = Src.Property; Dst.Property = LocalValue;
  LocalValue = Src.Property; Dst.SetProperty(LocalValue);
  LocalValue = Src.GetProperty(); Dst.Property = LocalValue;
  LocalValue = Src.GetProperty(); Dst.SetProperty(LocalValue);
with conversion from float to double or integral to integral between the getter and the setter.

@note No test is performed to see if the Src Property can be safely assign to the Destination Property. Use with caution.
@note No test is performed to see if the Src.GetProperty can be safely executed. Use with caution.
@note No test is performed to see if the Dst.SetProperty can be safely executed. Use with caution.
```

<a id="sym-694102"></a>

## UE::MVVM::BindingHelper::ExecuteBinding_NoCheck

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 173 · prototype

```
void UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(const FFieldContext & Destination,const FFunctionContext & ConversionFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693769)

Комментарий исходника

```
Execute a binding that can be
  LocalValue = ConcFuncOwner.ConversionFunction(LocalValue); Dst.Property = LocalValue;
  LocalValue = ConcFuncOwner.ConversionFunction(LocalValue); Dst.SetProperty(LocalValue);
with conversion from float to double or integral to integral between the getter and the conversion function and/or the conversion function and the setter.

@note No test is performed to see if the Dst.SetProperty can be safely executed. Use with caution.
@note No test is performed to see if the ConversionFunction can be safely executed. Use with caution.
```

<a id="sym-694103"></a>

## UE::MVVM::BindingHelper::ExecuteBinding_NoCheck

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 188 · prototype

```
void UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(const FFieldContext & Source,const FFieldContext & Destination,const FFunctionContext & ConversionFunction)
```

[Разбор связанной реализации](symbols-0694.md#sym-693770)

Комментарий исходника

```
Execute a binding that can be
  LocalValue = Src.Property; LocalValue = ConcFuncOwner.ConversionFunction(LocalValue); Dst.Property = LocalValue;
  LocalValue = Src.Property; LocalValue = ConcFuncOwner.ConversionFunction(LocalValue); Dst.SetProperty(LocalValue);
  LocalValue = Src.GetProperty(); LocalValue = ConcFuncOwner.ConversionFunction(LocalValue); Dst.Property = LocalValue;
  LocalValue = Src.GetProperty(); LocalValue = ConcFuncOwner.ConversionFunction(LocalValue); Dst.SetProperty(LocalValue);
with conversion from float to double between the getter and the conversion function and/or the conversion function and the setter.

@note No test is performed to see if the Src Property can be safely assign to the Destination Property. Use with caution.
@note No test is performed to see if the Src.GetProperty can be safely executed. Use with caution.
@note No test is performed to see if the Dst.SetProperty can be safely executed. Use with caution.
@note No test is performed to see if the ConversionFunction can be safely executed. Use with caution.
```

<a id="sym-694104"></a>

## UE::MVVM::BindingHelper::ExecuteFunction_NoReturnValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMBindingHelper.h, строка 195 · prototype

```
void UE::MVVM::BindingHelper::ExecuteFunction_NoReturnValue(UFunction * InFunction,UObject * UserWidget)
```

[Разбор связанной реализации](symbols-0694.md#sym-693766)

Комментарий исходника

```
Execute a function with no parameters and no return value

@note No test is performed to verify the function doesn't have parameters and return value. Use with caution.
```

<a id="sym-694105"></a>

## FMVVMVCompiledFields::GetPropertyNum

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 32 · function

```
int32 FMVVMVCompiledFields::GetPropertyNum() const
```

Выбирает возвращаемое выражение по условию ClassOrScriptStruct. При истинном условии вычисляется NumberOfProperties, при ложном — 0.

AST · строки 32–35

```
34 Возвращает ClassOrScriptStruct ? NumberOfProperties : 0
```

<a id="sym-694106"></a>

## FMVVMVCompiledFields::GetFunctionNum

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 37 · function

```
int32 FMVVMVCompiledFields::GetFunctionNum() const
```

Выбирает возвращаемое выражение по условию ClassOrScriptStruct. При истинном условии вычисляется NumberOfFunctions, при ложном — 0.

AST · строки 37–40

```
39 Возвращает ClassOrScriptStruct ? NumberOfFunctions : 0
```

<a id="sym-694107"></a>

## FMVVMVCompiledFields::GetPropertyName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 42 · function

```
FName FMVVMVCompiledFields::GetPropertyName(const TArrayView<const FName> Names,int32 Index) const
```

AST · строки 42–47

```
44 Вызывает check(Index < NumberOfProperties && Index >= 0)
45 Вызывает check(Names.IsValidIndex(LibraryStartIndex + Index))
46 Возвращает Names[LibraryStartIndex + Index]
```

<a id="sym-694108"></a>

## FMVVMVCompiledFields::GetFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 49 · function

```
FName FMVVMVCompiledFields::GetFunctionName(const TArrayView<const FName> Names,int32 Index) const
```

AST · строки 49–54

```
51 Вызывает check(Index < NumberOfFunctions && Index >= 0)
52 Вызывает check(Names.IsValidIndex(LibraryStartIndex + NumberOfProperties + Index))
53 Возвращает Names[LibraryStartIndex + NumberOfProperties + Index]
```

<a id="sym-694109"></a>

## FMVVMVCompiledFields::GetStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 56 · function

```
const UStruct * FMVVMVCompiledFields::GetStruct() const
```

AST · строки 56–59

```
58 Возвращает ClassOrScriptStruct
```

<a id="sym-694110"></a>

## FMVVMVCompiledFields::GetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 62 · prototype

```
UE_API FProperty * FMVVMVCompiledFields::GetProperty(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693772)

Комментарий исходника

```
Find the FProperty from the  Class.
```

<a id="sym-694111"></a>

## FMVVMVCompiledFields::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 65 · prototype

```
UE_API UFunction * FMVVMVCompiledFields::GetFunction(FName FunctionName) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693773)

Комментарий исходника

```
Find the UFunction from the Class.
```

<a id="sym-694112"></a>

## FMVVMVCompiledFieldPath::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 91 · function

```
bool FMVVMVCompiledFieldPath::IsValid() const
```

Результат определяет оператор >= для левого операнда Num и правого операнда 0.

AST · строки 91–94

```
93 Возвращает Num >= 0
```

<a id="sym-694113"></a>

## FMVVMVCompiledFieldPath::GetStartIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 96 · function

```
int16 FMVVMVCompiledFieldPath::GetStartIndex() const
```

AST · строки 96–99

```
98 Возвращает StartIndex
```

<a id="sym-694114"></a>

## FMVVMCompiledLoadedPropertyOrFunctionIndex::FMVVMCompiledLoadedPropertyOrFunctionIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 126 · function

```
FMVVMCompiledLoadedPropertyOrFunctionIndex::FMVVMCompiledLoadedPropertyOrFunctionIndex()
```

AST · строки 126–131

```
128 Записывает в bIsObjectProperty значение false
129 Записывает в bIsScriptStructProperty значение false
130 Записывает в bIsProperty значение false
```

<a id="sym-694115"></a>

## FMVVMVCompiledBinding::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 162 · function

```
bool FMVVMVCompiledBinding::IsValid() const
```

AST · строки 162–168

```
164 Объявляет — const bool bSourceValid = SourceFieldPath.IsValid() || HasComplexConversionFunction() || IsComplexBinding();
165 Объявляет — const bool bDestinationValid = DestinationFieldPath.IsValid();
166 Объявляет — const bool bFunctionValid = ConversionFunctionFieldPath.IsValid() || (EType)Type == EType::None || IsComplexBinding();
167 Возвращает bSourceValid && bDestinationValid && bFunctionValid
```

<a id="sym-694116"></a>

## FMVVMVCompiledBinding::GetSourceFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 170 · function

```
FMVVMVCompiledFieldPath FMVVMVCompiledBinding::GetSourceFieldPath() const
```

AST · строки 170–173

```
172 Возвращает SourceFieldPath
```

<a id="sym-694117"></a>

## FMVVMVCompiledBinding::GetDestinationFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 175 · function

```
FMVVMVCompiledFieldPath FMVVMVCompiledBinding::GetDestinationFieldPath() const
```

AST · строки 175–178

```
177 Возвращает DestinationFieldPath
```

<a id="sym-694118"></a>

## FMVVMVCompiledBinding::GetConversionFunctionFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 180 · function

```
FMVVMVCompiledFieldPath FMVVMVCompiledBinding::GetConversionFunctionFieldPath() const
```

AST · строки 180–183

```
182 Возвращает ConversionFunctionFieldPath
```

<a id="sym-694119"></a>

## FMVVMVCompiledBinding::HasSimpleConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 190 · function

```
bool FMVVMVCompiledBinding::HasSimpleConversionFunction() const
```

AST · строки 190–193

```
192 Возвращает (EType)Type == EType::HasConversionFunction
```

<a id="sym-694120"></a>

## FMVVMVCompiledBinding::HasComplexConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 202 · function

```
bool FMVVMVCompiledBinding::HasComplexConversionFunction() const
```

AST · строки 202–205

```
204 Возвращает (EType)Type == EType::HasComplexConversionFunction
```

<a id="sym-694121"></a>

## FMVVMVCompiledBinding::IsRuntimeBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 211 · function

```
bool FMVVMVCompiledBinding::IsRuntimeBinding() const
```

AST · строки 211–214

```
213 Возвращает (EType)Type != EType::BindingComplex
```

<a id="sym-694122"></a>

## FMVVMVCompiledBinding::IsComplexBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 220 · function

```
bool FMVVMVCompiledBinding::IsComplexBinding() const
```

AST · строки 220–223

```
222 Возвращает (EType)Type == EType::BindingComplex
```

<a id="sym-694123"></a>

## FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 264 · prototype

```
UE_API FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary()
```

[Разбор связанной реализации](symbols-0694.md#sym-693777)

<a id="sym-694124"></a>

## FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 266 · prototype

```
UE_API FMVVMCompiledBindingLibrary::FMVVMCompiledBindingLibrary(FGuid LibraryId)
```

[Разбор связанной реализации](symbols-0694.md#sym-693778)

<a id="sym-694125"></a>

## FMVVMCompiledBindingLibrary::LexToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 280 · prototype

```
UE_API FText FMVVMCompiledBindingLibrary::LexToText(EExecutionFailingReason Reason)
```

[Разбор связанной реализации](symbols-0694.md#sym-693779)

<a id="sym-694126"></a>

## FMVVMCompiledBindingLibrary::Load

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 292 · prototype

```
UE_API void FMVVMCompiledBindingLibrary::Load()
```

[Разбор связанной реализации](symbols-0694.md#sym-693780)

Комментарий исходника

```
Fetch the FProperty and UFunction.
```

<a id="sym-694127"></a>

## FMVVMCompiledBindingLibrary::Unload

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 294 · prototype

```
UE_API void FMVVMCompiledBindingLibrary::Unload()
```

[Разбор связанной реализации](symbols-0694.md#sym-693782)

Комментарий исходника

```
Release the acquired FProperty and UFunction.
```

<a id="sym-694128"></a>

## FMVVMCompiledBindingLibrary::IsLoaded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 296 · prototype

```
UE_API bool FMVVMCompiledBindingLibrary::IsLoaded() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693781)

Комментарий исходника

```
FProperty and UFunction are fetched.
```

<a id="sym-694129"></a>

## FMVVMCompiledBindingLibrary::Execute

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 304 · prototype

```
UE_API TValueOrError<void,EExecutionFailingReason> FMVVMCompiledBindingLibrary::Execute(UObject * ExecutionSource,const FMVVMVCompiledBinding & Binding,EConversionFunctionType ConversionType) const
```

Комментарий исходника

```
Execute a binding, in one direction.
The ExecutionSource is the View (UserWidget) instance.
The Source of the binding (ViewModel, UserWidget, Widget, ...) can be provided if already known.
The Destination or the binding (ViewModel, UserWidget, Widget, ...) can be provided if already known.
```

<a id="sym-694130"></a>

## FMVVMCompiledBindingLibrary::ExecuteWithSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 305 · prototype

```
UE_API TValueOrError<void,EExecutionFailingReason> FMVVMCompiledBindingLibrary::ExecuteWithSource(UObject * ExecutionSource,const FMVVMVCompiledBinding & Binding,UObject * Source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-694131"></a>

## FMVVMCompiledBindingLibrary::EvaluateFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 312 · prototype

```
UE_API TValueOrError<UE::MVVM::FFieldContext,void> FMVVMCompiledBindingLibrary::EvaluateFieldPath(UObject * ExecutionSource,const FMVVMVCompiledFieldPath & FieldPath) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693789)

Комментарий исходника

```
Evaluate the path to find the container use by a binding.
ExecutionSource is the View (UserWidget) instance.
@returns the container and the last segment of the path. The last segment can be a property or a function.
```

<a id="sym-694132"></a>

## FMVVMCompiledBindingLibrary::FieldPathToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 315 · prototype

```
UE_API TValueOrError<FString,FString> FMVVMCompiledBindingLibrary::FieldPathToString(FMVVMVCompiledFieldPath FieldPath,bool bUseDisplayName) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693791)

Комментарий исходника

```
Return a readable version of the FieldPath.
```

<a id="sym-694133"></a>

## FMVVMCompiledBindingLibrary::ExecuteImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 318 · prototype

```
UE_API TValueOrError<void,EExecutionFailingReason> FMVVMCompiledBindingLibrary::ExecuteImpl(UObject * ExecutionSource,const FMVVMVCompiledBinding & Binding,UObject * Source,EConversionFunctionType ConversionType) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-0694.md#sym-693783) · [строка 183](symbols-0694.md#sym-693784)

<a id="sym-694134"></a>

## FMVVMCompiledBindingLibrary::ExecuteImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 319 · prototype

```
UE_API TValueOrError<void,EExecutionFailingReason> FMVVMCompiledBindingLibrary::ExecuteImpl(UE::MVVM::FFieldContext & Source,UE::MVVM::FFieldContext & Destination,UE::MVVM::FFunctionContext & ConversionFunction,EConversionFunctionType ConversionType) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-0694.md#sym-693783) · [строка 183](symbols-0694.md#sym-693784)

<a id="sym-694135"></a>

## FMVVMCompiledBindingLibrary::GetFinalFieldFromPathImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 321 · prototype

```
UE_API TValueOrError<UE::MVVM::FMVVMFieldVariant,void> FMVVMCompiledBindingLibrary::GetFinalFieldFromPathImpl(UE::MVVM::FObjectVariant CurrentContainer,const FMVVMVCompiledFieldPath & FieldPath) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693790)

<a id="sym-694136"></a>

## FMVVMCompiledBindingLibrary::CanAccessLoadedProperiesAtIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 323 · prototype

```
UE_API bool FMVVMCompiledBindingLibrary::CanAccessLoadedProperiesAtIndex(int16 index) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693788)

<a id="sym-694137"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::FLoadedFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 328 · prototype

```
FMVVMCompiledBindingLibrary::FLoadedFunction::FLoadedFunction()
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694138"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::FLoadedFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 329 · prototype

```
FMVVMCompiledBindingLibrary::FLoadedFunction::FLoadedFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-0694.md#sym-693774)

<a id="sym-694139"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 335 · prototype

```
UFunction * FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693775)

<a id="sym-694140"></a>

## FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMCompiledBindingLibrary.h, строка 336 · prototype

```
UFunction * FMVVMCompiledBindingLibrary::FLoadedFunction::GetFunction(const UObject * CallingContext) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693776)

<a id="sym-694141"></a>

## UMVVMConversionLibrary::Conv_BoolToSlateVisibility

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMConversionLibrary.h, строка 19 · prototype

```
ESlateVisibility UMVVMConversionLibrary::Conv_BoolToSlateVisibility(bool bIsVisible,ESlateVisibility TrueVisibility=ESlateVisibility::Visible,ESlateVisibility FalseVisibility=ESlateVisibility::Collapsed)
```

[Разбор связанной реализации](symbols-0694.md#sym-693792)

Комментарий исходника

```
Converts a bool to a slate visibility.
```

<a id="sym-694142"></a>

## UE::MVVM::FieldPathHelper::GenerateFieldPathList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 43 · prototype

```
TValueOrError<TArray<FMVVMConstFieldVariant>,FText> UE::MVVM::FieldPathHelper::GenerateFieldPathList(const UClass * From,FStringView FieldPath,bool bForSourceBinding)
```

[Разбор связанной реализации](symbols-0694.md#sym-693797)

<a id="sym-694143"></a>

## UE::MVVM::FieldPathHelper::GenerateFieldPathList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 46 · prototype

```
TValueOrError<TArray<FMVVMConstFieldVariant>,FText> UE::MVVM::FieldPathHelper::GenerateFieldPathList(TArrayView<const FMVVMConstFieldVariant> Fields,bool bForSourceBinding)
```

[Разбор связанной реализации](symbols-0694.md#sym-693798)

<a id="sym-694144"></a>

## UE::MVVM::FieldPathHelper::GetNotifyBindingInfoFromFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 53 · prototype

```
TValueOrError<FParsedNotifyBindingInfo,FText> UE::MVVM::FieldPathHelper::GetNotifyBindingInfoFromFieldPath(const UClass * Accessor,TArrayView<const FMVVMConstFieldVariant> Fields)
```

[Разбор связанной реализации](symbols-0694.md#sym-693799)

Комментарий исходника

```
Generate the FParsedNotifyBindingInfo from the parsed field path.
This gives us which FieldId and Viewmodel that will be used by the path.
Note. The code may have changed since the binding was created in the editor. As an example, a sub-object can be a viewmodel now.
```

<a id="sym-694145"></a>

## UE::MVVM::FieldPathHelper::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 56 · prototype

```
FString UE::MVVM::FieldPathHelper::ToString(TArrayView<const FMVVMFieldVariant> Fields)
```

[Разбор связанной реализации](symbols-0694.md#sym-693800)

<a id="sym-694146"></a>

## UE::MVVM::FieldPathHelper::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 57 · prototype

```
FString UE::MVVM::FieldPathHelper::ToString(TArrayView<const FMVVMConstFieldVariant> Fields)
```

[Разбор связанной реализации](symbols-0694.md#sym-693801)

<a id="sym-694147"></a>

## UE::MVVM::FieldPathHelper::ToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 58 · prototype

```
FText UE::MVVM::FieldPathHelper::ToText(TArrayView<const FMVVMFieldVariant> Fields)
```

[Разбор связанной реализации](symbols-0694.md#sym-693802)

<a id="sym-694148"></a>

## UE::MVVM::FieldPathHelper::ToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 59 · prototype

```
FText UE::MVVM::FieldPathHelper::ToText(TArrayView<const FMVVMConstFieldVariant> Fields)
```

[Разбор связанной реализации](symbols-0694.md#sym-693803)

<a id="sym-694149"></a>

## UE::MVVM::FieldPathHelper::EvaluateObjectProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 62 · prototype

```
TValueOrError<UObject *,void> UE::MVVM::FieldPathHelper::EvaluateObjectProperty(const FFieldContext & InSource)
```

[Разбор связанной реализации](symbols-0694.md#sym-693804)

Комментарий исходника

```
Returns the object value from the FieldContext.
```

<a id="sym-694150"></a>

## UE::MVVM::FieldPathHelper::GetFieldAsContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 70 · prototype

```
TValueOrError<const UStruct *,void> UE::MVVM::FieldPathHelper::GetFieldAsContainer(const UE::MVVM::FMVVMConstFieldVariant Field)
```

[Разбор связанной реализации](symbols-0694.md#sym-693805)

Комментарий исходника

```
Returns the container that the field represents.
If the field is a Object property, then returns the PropertyClass.
If the field is a Struct property, then returns the Struct.
If the field is a Function, then returns the return value property's container.
```

<a id="sym-694151"></a>

## UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Bindings/MVVMFieldPathHelper.h, строка 77 · prototype

```
const UWidgetBlueprintGeneratedClass * UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(TArray<UE::MVVM::FMVVMConstFieldVariant> ComponentPaths,const UWidgetBlueprintGeneratedClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693806)

Комментарий исходника

```
Returns the generated widget blueprint class of the widget that owns this component.
Accessor: the widget blueprint class that owns the binding.
ComponentPaths: The path to a field on a component.
```

<a id="sym-694152"></a>

## UE::MVVM::FDebugging::FView::FView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 31 · prototype

```
UE::MVVM::FDebugging::FView::FView()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694153"></a>

## UE::MVVM::FDebugging::FView::FView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 32 · prototype

```
UE::MVVM::FDebugging::FView::FView(const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693807)

<a id="sym-694154"></a>

## UE::MVVM::FDebugging::FView::FView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 33 · prototype

```
UE::MVVM::FDebugging::FView::FView(const UUserWidget * UserWidget,const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693808)

<a id="sym-694155"></a>

## UE::MVVM::FDebugging::FView::GetUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 36 · function

```
const UUserWidget * UE::MVVM::FDebugging::FView::GetUserWidget() const
```

AST · строки 36–39

```
38 Возвращает UserWidget
```

<a id="sym-694156"></a>

## UE::MVVM::FDebugging::FView::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 41 · function

```
const UMVVMView * UE::MVVM::FDebugging::FView::GetView() const
```

AST · строки 41–44

```
43 Возвращает View
```

<a id="sym-694157"></a>

## UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 54 · prototype

```
UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams(FDebugging,FViewConstructed,const FView &,const FViewConstructedArgs &)
```

Явное объявление · строки 54–54

```
Объявляет событие. Аргументы объявления — (FDebugging,FViewConstructed,const FView &,const FViewConstructedArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-694158"></a>

## UE::MVVM::FDebugging::BroadcastViewConstructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 57 · prototype

```
void UE::MVVM::FDebugging::BroadcastViewConstructed(const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693809)

<a id="sym-694159"></a>

## UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 64 · prototype

```
UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams(FDebugging,FViewDestructing,const FView &,const FViewBeginDestructionArgs &)
```

Явное объявление · строки 64–64

```
Объявляет событие. Аргументы объявления — (FDebugging,FViewDestructing,const FView &,const FViewBeginDestructionArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-694160"></a>

## UE::MVVM::FDebugging::BroadcastViewBeginDestruction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 67 · prototype

```
void UE::MVVM::FDebugging::BroadcastViewBeginDestruction(const UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693810)

<a id="sym-694161"></a>

## UE::MVVM::FDebugging::FViewSourceValueArgs::FViewSourceValueArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 72 · prototype

```
UE::MVVM::FDebugging::FViewSourceValueArgs::FViewSourceValueArgs(const FMVVMViewClass_SourceKey & Class,const FMVVMView_SourceKey & View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693811)

<a id="sym-694162"></a>

## UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 77 · prototype

```
UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams(FDebugging,FViewSourceValueChanged,const FView &,const FViewSourceValueArgs &)
```

Явное объявление · строки 77–77

```
Объявляет событие. Аргументы объявления — (FDebugging,FViewSourceValueChanged,const FView &,const FViewSourceValueArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-694163"></a>

## UE::MVVM::FDebugging::BroadcastViewSourceValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 80 · prototype

```
void UE::MVVM::FDebugging::BroadcastViewSourceValueChanged(const UMVVMView * View,const FMVVMViewClass_SourceKey ClassSourceKey,const FMVVMView_SourceKey ViewSourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693812)

<a id="sym-694164"></a>

## UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 85 · prototype

```
UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs(FMVVMViewClass_BindingKey Binding)
```

[Разбор связанной реализации](symbols-0694.md#sym-693813)

<a id="sym-694165"></a>

## UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 86 · prototype

```
UE::MVVM::FDebugging::FLibraryBindingExecutedArgs::FLibraryBindingExecutedArgs(FMVVMViewClass_BindingKey Binding,FMVVMCompiledBindingLibrary::EExecutionFailingReason Result)
```

[Разбор связанной реализации](symbols-0694.md#sym-693814)

<a id="sym-694166"></a>

## UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 92 · prototype

```
UE::MVVM::FDebugging::DECLARE_EVENT_TwoParams(FDebugging,FLibraryBindingExecuted,const FView &,const FLibraryBindingExecutedArgs &)
```

Явное объявление · строки 92–92

```
Объявляет событие. Аргументы объявления — (FDebugging,FLibraryBindingExecuted,const FView &,const FLibraryBindingExecutedArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-694167"></a>

## UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 95 · prototype

```
void UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(const UMVVMView * View,const FLibraryBindingExecutedArgs & Args)
```

[Разбор связанной реализации](symbols-0694.md#sym-693815)

<a id="sym-694168"></a>

## UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 96 · prototype

```
void UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(const UMVVMView * View,FMVVMViewClass_BindingKey Binding)
```

[Разбор связанной реализации](symbols-0694.md#sym-693816)

<a id="sym-694169"></a>

## UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Debugging/MVVMDebugging.h, строка 97 · prototype

```
void UE::MVVM::FDebugging::BroadcastLibraryBindingExecuted(const UMVVMView * View,FMVVMViewClass_BindingKey Binding,FMVVMCompiledBindingLibrary::EExecutionFailingReason Result)
```

[Разбор связанной реализации](symbols-0694.md#sym-693817)

<a id="sym-694170"></a>

## UMVVMViewExtension::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 24 · function

```
UMVVMView * UMVVMViewExtension::GetView() const
```

Возвращает результат GetOuterUMVVMView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GetOuterUMVVMView()
```

<a id="sym-694171"></a>

## UMVVMViewClassExtension::ViewConstructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 43 · function

```
UMVVMViewExtension * UMVVMViewClassExtension::ViewConstructed(UUserWidget * UserWidget,UMVVMView * View)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 43–46

```
45 Возвращает nullptr
```

<a id="sym-694172"></a>

## UMVVMViewClassExtension::OnSourcesInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 47 · function

```
void UMVVMViewClassExtension::OnSourcesInitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-694173"></a>

## UMVVMViewClassExtension::OnBindingsInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 48 · function

```
void UMVVMViewClassExtension::OnBindingsInitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-694174"></a>

## UMVVMViewClassExtension::OnEventsInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 49 · function

```
void UMVVMViewClassExtension::OnEventsInitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-694175"></a>

## UMVVMViewClassExtension::OnEventsUninitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 50 · function

```
void UMVVMViewClassExtension::OnEventsUninitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-694176"></a>

## UMVVMViewClassExtension::OnBindingsUninitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 51 · function

```
void UMVVMViewClassExtension::OnBindingsUninitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-694177"></a>

## UMVVMViewClassExtension::OnSourcesUninitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 52 · function

```
void UMVVMViewClassExtension::OnSourcesUninitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-694178"></a>

## UMVVMViewClassExtension::OnViewDestructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewClassExtension.h, строка 53 · function

```
void UMVVMViewClassExtension::OnViewDestructed(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

Границы Ctags · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-694179"></a>

## UMVVMViewListViewBaseClassExtension::OnSourcesInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewListViewBaseExtension.h, строка 23 · prototype

```
UE_API void UMVVMViewListViewBaseClassExtension::OnSourcesInitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

[Разбор связанной реализации](symbols-0694.md#sym-693819)

Комментарий исходника

```
~ Begin UMVVMViewClassExtension overrides
```

<a id="sym-694180"></a>

## UMVVMViewListViewBaseClassExtension::OnSourcesUninitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewListViewBaseExtension.h, строка 24 · prototype

```
UE_API void UMVVMViewListViewBaseClassExtension::OnSourcesUninitialized(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

[Разбор связанной реализации](symbols-0694.md#sym-693820)

<a id="sym-694181"></a>

## UMVVMViewListViewBaseClassExtension::FInitListViewBaseExtensionArgs::FInitListViewBaseExtensionArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewListViewBaseExtension.h, строка 30 · function

```
UMVVMViewListViewBaseClassExtension::FInitListViewBaseExtensionArgs::FInitListViewBaseExtensionArgs(FName InWidgetName,FName InEntryViewModelName,const FMVVMVCompiledFieldPath & InWidgetPath)
```

AST · строки 30–34

```
31 Инициализирует — : WidgetName(InWidgetName), EntryViewModelName(InEntryViewModelName), WidgetPath(InWidgetPath)
34 Пустое тело функции.
```

<a id="sym-694182"></a>

## UMVVMViewListViewBaseClassExtension::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewListViewBaseExtension.h, строка 41 · prototype

```
UE_API void UMVVMViewListViewBaseClassExtension::Initialize(FInitListViewBaseExtensionArgs InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-694183"></a>

## UMVVMViewListViewBaseClassExtension::GetEntryViewModelName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewListViewBaseExtension.h, строка 44 · function

```
FName UMVVMViewListViewBaseClassExtension::GetEntryViewModelName() const
```

AST · строки 44–47

```
46 Возвращает EntryViewModelName
```

<a id="sym-694184"></a>

## UMVVMViewListViewBaseClassExtension::HandleSetViewModelOnEntryWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewListViewBaseExtension.h, строка 50 · prototype

```
UE_API void UMVVMViewListViewBaseClassExtension::HandleSetViewModelOnEntryWidget(UUserWidget & EntryWidget,UUserWidget * OwningUserWidget,UListViewBase * ListWidget,FName EntryViewmodelName)
```

[Разбор связанной реализации](symbols-0694.md#sym-693821)

<a id="sym-694185"></a>

## UMVVMPanelWidgetViewExtension::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 22 · prototype

```
UE_API void UMVVMPanelWidgetViewExtension::Initialize(UMVVMViewPanelWidgetClassExtension * ClassExtension,UPanelWidget * PanelWidget)
```

[Разбор связанной реализации](symbols-0694.md#sym-693822)

<a id="sym-694186"></a>

## UMVVMPanelWidgetViewExtension::BP_SetItems

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 25 · prototype

```
UE_API void UMVVMPanelWidgetViewExtension::BP_SetItems(const TArray<UObject * > & InItems)
```

[Разбор связанной реализации](symbols-0694.md#sym-693823)

<a id="sym-694187"></a>

## UMVVMPanelWidgetViewExtension::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 27 · prototype

```
UMVVMPanelWidgetViewExtension::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnItemsChanged)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-694188"></a>

## UMVVMPanelWidgetViewExtension::SetViewModelOnEntryWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 33 · prototype

```
void UMVVMPanelWidgetViewExtension::SetViewModelOnEntryWidget(UUserWidget * EntryWidget,UObject * ViewModelObject,UUserWidget * OwningUserWidget)
```

[Разбор связанной реализации](symbols-0694.md#sym-693825)

<a id="sym-694189"></a>

## UMVVMPanelWidgetViewExtension::ReplaceAllSlots

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 34 · prototype

```
void UMVVMPanelWidgetViewExtension::ReplaceAllSlots(TArrayView<TTuple<UPanelSlot *,UWidget * >> NewSlots)
```

[Разбор связанной реализации](symbols-0694.md#sym-693826)

<a id="sym-694190"></a>

## UMVVMPanelWidgetViewExtension::GetUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 35 · prototype

```
UUserWidget * UMVVMPanelWidgetViewExtension::GetUserWidget() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693827)

<a id="sym-694191"></a>

## UMVVMViewPanelWidgetClassExtension::ViewConstructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 52 · prototype

```
UE_API UMVVMViewExtension * UMVVMViewPanelWidgetClassExtension::ViewConstructed(UUserWidget * UserWidget,UMVVMView * View)
```

[Разбор связанной реализации](symbols-0694.md#sym-693829)

Комментарий исходника

```
~ Begin UMVVMViewClassExtension overrides
```

<a id="sym-694192"></a>

## UMVVMViewPanelWidgetClassExtension::OnViewDestructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 53 · prototype

```
UE_API void UMVVMViewPanelWidgetClassExtension::OnViewDestructed(UUserWidget * UserWidget,UMVVMView * View,UMVVMViewExtension * Extension)
```

[Разбор связанной реализации](symbols-0694.md#sym-693830)

<a id="sym-694193"></a>

## UMVVMViewPanelWidgetClassExtension::FInitPanelWidgetExtensionArgs::FInitPanelWidgetExtensionArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 59 · function

```
UMVVMViewPanelWidgetClassExtension::FInitPanelWidgetExtensionArgs::FInitPanelWidgetExtensionArgs(FName InWidgetName,FName InEntryViewModelName,const FMVVMVCompiledFieldPath & InWidgetPath,const TSubclassOf<UUserWidget> & InEntryWidgetClass,UPanelSlot * InSlotTemplate,FName InPanelPropertyName,UClass * InEntryViewModelClass)
```

AST · строки 59–67

```
60 Инициализирует — : WidgetName(InWidgetName), EntryViewModelName(InEntryViewModelName), WidgetPath(InWidgetPath), EntryWidgetClass(InEntryWidgetClass), SlotTemplate(InSlotTemplate), PanelPropertyName(InPanelPropertyName), EntryViewModelClass(InEntryViewModelClass)
67 Пустое тело функции.
```

<a id="sym-694194"></a>

## UMVVMViewPanelWidgetClassExtension::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 78 · prototype

```
UE_API void UMVVMViewPanelWidgetClassExtension::Initialize(FInitPanelWidgetExtensionArgs InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-694195"></a>

## UMVVMViewPanelWidgetClassExtension::GetWidgetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 83 · function

```
FName UMVVMViewPanelWidgetClassExtension::GetWidgetName() const
```

AST · строки 83–86

```
85 Возвращает WidgetName
```

<a id="sym-694196"></a>

## UMVVMViewPanelWidgetClassExtension::GetEntryViewModelName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 88 · function

```
FName UMVVMViewPanelWidgetClassExtension::GetEntryViewModelName() const
```

AST · строки 88–91

```
90 Возвращает EntryViewModelName
```

<a id="sym-694197"></a>

## UMVVMViewPanelWidgetClassExtension::GetSlotTemplate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 93 · function

```
UPanelSlot * UMVVMViewPanelWidgetClassExtension::GetSlotTemplate() const
```

AST · строки 93–96

```
95 Возвращает SlotTemplate
```

<a id="sym-694198"></a>

## UMVVMViewPanelWidgetClassExtension::GetEntryWidgetClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 98 · function

```
TSubclassOf<UUserWidget> UMVVMViewPanelWidgetClassExtension::GetEntryWidgetClass() const
```

AST · строки 98–101

```
100 Возвращает EntryWidgetClass
```

<a id="sym-694199"></a>

## UMVVMViewPanelWidgetClassExtension::GetEntryViewModelClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Extensions/MVVMViewPanelWidgetExtension.h, строка 103 · function

```
UClass * UMVVMViewPanelWidgetClassExtension::GetEntryViewModelClass() const
```

AST · строки 103–106

```
105 Возвращает EntryViewModelClass
```

<a id="sym-694200"></a>

## IModelViewViewModelModule::RegisterImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/IModelViewViewModelModule.h, строка 13 · prototype

```
void IModelViewViewModelModule::RegisterImplicitConverter(const TSharedRef<FMVVMImplicitConverter> & Converter)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-694201"></a>

## IModelViewViewModelModule::UnregisterImplicitConverter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/IModelViewViewModelModule.h, строка 14 · prototype

```
void IModelViewViewModelModule::UnregisterImplicitConverter(const TSharedRef<FMVVMImplicitConverter> & Converter)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-694202"></a>

## UMVVMBlueprintLibrary::SetViewModelByClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMBlueprintLibrary.h, строка 15 · prototype

```
void UMVVMBlueprintLibrary::SetViewModelByClass(UUserWidget * Widget,TScriptInterface<INotifyFieldValueChanged> ViewModel)
```

[Разбор связанной реализации](symbols-0694.md#sym-693831)

<a id="sym-694203"></a>

## UMVVMGameSubsystem::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMGameSubsystem.h, строка 22 · prototype

```
UE_API void UMVVMGameSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0694.md#sym-693832)

Комментарий исходника

```
~ Begin UEngineSubsystem interface
```

<a id="sym-694204"></a>

## UMVVMGameSubsystem::Deinitialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMGameSubsystem.h, строка 23 · prototype

```
UE_API void UMVVMGameSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0694.md#sym-693833)

<a id="sym-694205"></a>

## UMVVMGameSubsystem::GetViewModelCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMGameSubsystem.h, строка 27 · function

```
UMVVMViewModelCollectionObject * UMVVMGameSubsystem::GetViewModelCollection() const
```

AST · строки 27–30

```
29 Возвращает ViewModelCollection
```

<a id="sym-694206"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMVVM,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-694207"></a>

## UE::MVVM::FMessageLog::FMessageLog

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 25 · prototype

```
UE_API UE::MVVM::FMessageLog::FMessageLog(const UUserWidget * InUserWidget)
```

[Разбор связанной реализации](symbols-0694.md#sym-693838)

<a id="sym-694208"></a>

## UE::MVVM::FMessageLog::Message

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 29 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Message(EMessageSeverity::Type InSeverity,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0694.md#sym-693839)

<a id="sym-694209"></a>

## UE::MVVM::FMessageLog::Error

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 30 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Error(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0694.md#sym-693840)

<a id="sym-694210"></a>

## UE::MVVM::FMessageLog::PerformanceWarning

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 31 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::PerformanceWarning(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0694.md#sym-693841)

<a id="sym-694211"></a>

## UE::MVVM::FMessageLog::Warning

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 32 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Warning(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0694.md#sym-693842)

<a id="sym-694212"></a>

## UE::MVVM::FMessageLog::Info

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 33 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UE::MVVM::FMessageLog::Info(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0694.md#sym-693843)

<a id="sym-694213"></a>

## UE::MVVM::FMessageLog::AddBindingToken

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMMessageLog.h, строка 35 · prototype

```
UE_API void UE::MVVM::FMessageLog::AddBindingToken(TSharedRef<FTokenizedMessage> NewMessage,const UMVVMViewClass * Class,const FMVVMViewClass_Binding & ClassBinding,FMVVMViewClass_BindingKey Key)
```

[Разбор связанной реализации](symbols-0694.md#sym-693844)

<a id="sym-694214"></a>

## UMVVMSubsystem::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 34 · prototype

```
UE_API void UMVVMSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0694.md#sym-693845)

Комментарий исходника

```
~ Begin UEngineSubsystem interface
```

<a id="sym-694215"></a>

## UMVVMSubsystem::Deinitialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 35 · prototype

```
UE_API void UMVVMSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0694.md#sym-693846)

<a id="sym-694216"></a>

## UMVVMSubsystem::K2_CompareFloatValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 39 · prototype

```
UE_API bool UMVVMSubsystem::K2_CompareFloatValues(EMVVMConditionOperation Operation,float Value,float CompareValue,float CompareMaxValue=0.0f)
```

[Разбор связанной реализации](symbols-0694.md#sym-693847)

<a id="sym-694217"></a>

## UMVVMSubsystem::K2_GetViewFromUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 42 · prototype

```
UE_API UMVVMView * UMVVMSubsystem::K2_GetViewFromUserWidget(const UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693848)

<a id="sym-694218"></a>

## UMVVMSubsystem::GetViewFromUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 44 · prototype

```
UE_API UMVVMView * UMVVMSubsystem::GetViewFromUserWidget(const UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-0694.md#sym-693849)

<a id="sym-694219"></a>

## UMVVMSubsystem::DoesWidgetTreeContainedWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 47 · prototype

```
UE_API bool UMVVMSubsystem::DoesWidgetTreeContainedWidget(const UWidgetTree * WidgetTree,const UWidget * ViewWidget) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693850)

<a id="sym-694220"></a>

## UMVVMSubsystem::K2_GetAvailableBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 51 · prototype

```
UE_API TArray<FMVVMAvailableBinding> UMVVMSubsystem::K2_GetAvailableBindings(const UClass * Class,const UClass * Accessor) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693861)

Комментарий исходника

```
@return The list of all the AvailableBindings that are available for the Class.
```

<a id="sym-694221"></a>

## UMVVMSubsystem::GetAvailableBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 53 · prototype

```
UE_API TArray<FMVVMAvailableBinding> UMVVMSubsystem::GetAvailableBindings(const UClass * Class,const UClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693862)

<a id="sym-694222"></a>

## UMVVMSubsystem::GetAvailableBindingsForStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 59 · prototype

```
UE_API TArray<FMVVMAvailableBinding> UMVVMSubsystem::GetAvailableBindingsForStruct(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-0694.md#sym-693863)

Комментарий исходника

```
@return The list of all the AvailableBindings that are available from the SriptStuct.
@note When FMVVMAvailableBinding::HasNotify is false, a notification can still be triggered by the owner of the struct. The struct changed but which property of the struct changed is unknown.
```

<a id="sym-694223"></a>

## UMVVMSubsystem::GetAvailableBindingsForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 61 · prototype

```
UE_API TArray<FMVVMAvailableBinding> UMVVMSubsystem::GetAvailableBindingsForEvent(const UClass * Class,const UClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693864)

<a id="sym-694224"></a>

## UMVVMSubsystem::K2_GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 65 · prototype

```
UE_API FMVVMAvailableBinding UMVVMSubsystem::K2_GetAvailableBinding(const UClass * Class,FMVVMBindingName BindingName,const UClass * Accessor) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693865)

Комментарий исходника

```
@return The AvailableBinding from a BindingName.
```

<a id="sym-694225"></a>

## UMVVMSubsystem::GetAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 67 · prototype

```
UE_API FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBinding(const UClass * Class,FMVVMBindingName BindingName,const UClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693866)

<a id="sym-694226"></a>

## UMVVMSubsystem::GetAvailableBindingForField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 70 · prototype

```
UE_API FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBindingForField(UE::MVVM::FMVVMConstFieldVariant Variant,const UClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693867)

Комментарий исходника

```
@return The AvailableBinding from a field.
```

<a id="sym-694227"></a>

## UMVVMSubsystem::GetAvailableBindingForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 72 · prototype

```
UE_API FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBindingForEvent(UE::MVVM::FMVVMConstFieldVariant FieldVariant,const UClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693868)

<a id="sym-694228"></a>

## UMVVMSubsystem::GetAvailableBindingForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 74 · prototype

```
UE_API FMVVMAvailableBinding UMVVMSubsystem::GetAvailableBindingForEvent(const UClass * Class,FMVVMBindingName BindingName,const UClass * Accessor)
```

[Разбор связанной реализации](symbols-0694.md#sym-693869)

<a id="sym-694229"></a>

## UMVVMSubsystem::GetGlobalViewModelCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 78 · prototype

```
UE_API UMVVMViewModelCollectionObject * UMVVMSubsystem::GetGlobalViewModelCollection() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693870)

<a id="sym-694230"></a>

## UMVVMSubsystem::FDirectionalBindingArgs::ToConst

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 93 · function

```
FConstDirectionalBindingArgs UMVVMSubsystem::FDirectionalBindingArgs::ToConst() const
```

AST · строки 93–100

```
95 Объявляет — FConstDirectionalBindingArgs ConstArgs;
96 Записывает в ConstArgs.SourceBinding значение SourceBinding
97 Записывает в ConstArgs.DestinationBinding значение DestinationBinding
98 Записывает в ConstArgs.ConversionFunction значение ConversionFunction
99 Возвращает MoveTemp(ConstArgs)
```

<a id="sym-694231"></a>

## UMVVMSubsystem::IsBindingValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 110 · prototype

```
UE_API TValueOrError<bool,FText> UMVVMSubsystem::IsBindingValid(FConstDirectionalBindingArgs Args) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693873)

<a id="sym-694232"></a>

## UMVVMSubsystem::IsBindingValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 111 · prototype

```
UE_API TValueOrError<bool,FText> UMVVMSubsystem::IsBindingValid(FDirectionalBindingArgs Args) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693872)

<a id="sym-694233"></a>

## UMVVMSubsystem::IsBindingValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMSubsystem.h, строка 112 · prototype

```
UE_API TValueOrError<bool,FText> UMVVMSubsystem::IsBindingValid(FBindingArgs Args) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693871)

<a id="sym-694234"></a>

## UMVVMViewModelBase::FFieldNotificationClassDescriptor::ForEachField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 49 · prototype

```
UE_API void UMVVMViewModelBase::FFieldNotificationClassDescriptor::ForEachField(const UClass * Class,TFunctionRef<bool (UE::FieldNotification::FFieldId FielId)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-694235"></a>

## UMVVMViewModelBase::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 54 · prototype

```
UE_API FDelegateHandle UMVVMViewModelBase::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

[Разбор связанной реализации](symbols-0694.md#sym-693875)

Комментарий исходника

```
~ Begin INotifyFieldValueChanged Interface
```

<a id="sym-694236"></a>

## UMVVMViewModelBase::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 55 · prototype

```
UE_API bool UMVVMViewModelBase::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0694.md#sym-693877)

<a id="sym-694237"></a>

## UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 56 · prototype

```
UE_API int32 UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0694.md#sym-693879)

<a id="sym-694238"></a>

## UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 57 · prototype

```
UE_API int32 UMVVMViewModelBase::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0694.md#sym-693880)

<a id="sym-694239"></a>

## UMVVMViewModelBase::GetFieldNotificationDescriptor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 58 · prototype

```
UE_API const UE::FieldNotification::IClassDescriptor & UMVVMViewModelBase::GetFieldNotificationDescriptor() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693882)

<a id="sym-694240"></a>

## UMVVMViewModelBase::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 59 · prototype

```
UE_API void UMVVMViewModelBase::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

[Разбор связанной реализации](symbols-0694.md#sym-693884)

<a id="sym-694241"></a>

## UMVVMViewModelBase::GetNotificationDelegateView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 62 · prototype

```
UE_API TArray<UE::FieldNotification::FFieldMulticastDelegate::FDelegateView> UMVVMViewModelBase::GetNotificationDelegateView() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693881)

<a id="sym-694242"></a>

## UMVVMViewModelBase::K2_AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 65 · prototype

```
UE_API void UMVVMViewModelBase::K2_AddFieldValueChangedDelegate(FFieldNotificationId FieldId,FFieldValueChangedDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-0694.md#sym-693876)

<a id="sym-694243"></a>

## UMVVMViewModelBase::K2_RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 68 · prototype

```
UE_API void UMVVMViewModelBase::K2_RemoveFieldValueChangedDelegate(FFieldNotificationId FieldId,FFieldValueChangedDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-0694.md#sym-693878)

<a id="sym-694244"></a>

## UMVVMViewModelBase::K2_BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 73 · prototype

```
UE_API void UMVVMViewModelBase::K2_BroadcastFieldValueChanged(FFieldNotificationId FieldId)
```

[Разбор связанной реализации](symbols-0694.md#sym-693885)

<a id="sym-694245"></a>

## UMVVMViewModelBase::K2_SetPropertyValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 77 · prototype

```
UE_API bool UMVVMViewModelBase::K2_SetPropertyValue(const int32 & OldValue,const int32 & NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-694246"></a>

## UMVVMViewModelBase::SetPropertyValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 81 · function

```
bool UMVVMViewModelBase::SetPropertyValue(T & Value,const U & NewValue,UE::FieldNotification::FFieldId FieldId)
```

AST · строки 81–91

```
83 Если (Value == NewValue)
85   Возвращает false
88 Записывает в Value значение NewValue
89 Вызывает BroadcastFieldValueChanged(FieldId)
90 Возвращает true
```

<a id="sym-694247"></a>

## UMVVMViewModelBase::SetPropertyValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 93 · function

```
bool UMVVMViewModelBase::SetPropertyValue(FText & Value,const FText & NewValue,UE::FieldNotification::FFieldId FieldId)
```

AST · строки 93–103

```
95 Если (Value.IdenticalTo(NewValue))
97   Возвращает false
100 Записывает в Value значение NewValue
101 Вызывает BroadcastFieldValueChanged(FieldId)
102 Возвращает true
```

<a id="sym-694248"></a>

## UMVVMViewModelBase::SetPropertyValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 105 · function

```
bool UMVVMViewModelBase::SetPropertyValue(TArray<FText> & Value,const TArray<FText> & NewValue,UE::FieldNotification::FFieldId FieldId)
```

AST · строки 105–118

```
107 Если (Algo::Compare(Value, NewValue, [](const FText& LHS, const FText& RHS) { return LHS.IdenticalTo(RHS); }))
112   Возвращает false
115 Записывает в Value значение NewValue
116 Вызывает BroadcastFieldValueChanged(FieldId)
117 Возвращает true
```

<a id="sym-694249"></a>

## UMVVMViewModelBase::SetPropertyValue::__anon824d4a480202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 108 · function

```
UMVVMViewModelBase::SetPropertyValue::__anon824d4a480202(const FText& LHS, const FText& RHS)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает LHS.IdenticalTo(RHS)
```

<a id="sym-694250"></a>

## UMVVMViewModelBase::DECLARE_FUNCTION

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/MVVMViewModelBase.h, строка 121 · prototype

```
UMVVMViewModelBase::DECLARE_FUNCTION(execK2_SetPropertyValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-694251"></a>

## FMVVMAvailableBinding::FMVVMAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 16 · prototype

```
FMVVMAvailableBinding::FMVVMAvailableBinding()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694252"></a>

## FMVVMAvailableBinding::FMVVMAvailableBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 18 · function

```
FMVVMAvailableBinding::FMVVMAvailableBinding(FMVVMBindingName InBindingName,bool bInReadable,bool bInWritable,bool bInHasNotify)
```

AST · строки 18–25

```
19 Инициализирует — : BindingName(InBindingName) , bIsReadable(bInReadable) , bIsWritable(bInWritable) , bHasNotify(bInHasNotify)
23 Пустое тело функции.
```

<a id="sym-694253"></a>

## FMVVMAvailableBinding::GetBindingName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 28 · function

```
FMVVMBindingName FMVVMAvailableBinding::GetBindingName() const
```

AST · строки 28–31

```
30 Возвращает BindingName
```

<a id="sym-694254"></a>

## FMVVMAvailableBinding::HasNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 33 · function

```
bool FMVVMAvailableBinding::HasNotify() const
```

AST · строки 33–36

```
35 Возвращает bHasNotify
```

<a id="sym-694255"></a>

## FMVVMAvailableBinding::IsReadable

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 38 · function

```
bool FMVVMAvailableBinding::IsReadable() const
```

AST · строки 38–41

```
40 Возвращает bIsReadable
```

<a id="sym-694256"></a>

## FMVVMAvailableBinding::IsWritable

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 43 · function

```
bool FMVVMAvailableBinding::IsWritable() const
```

AST · строки 43–46

```
45 Возвращает bIsWritable
```

<a id="sym-694257"></a>

## FMVVMAvailableBinding::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 48 · function

```
bool FMVVMAvailableBinding::IsValid() const
```

Возвращает результат BindingName.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает BindingName.IsValid()
```

<a id="sym-694258"></a>

## FMVVMAvailableBinding::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 53 · function

```
bool FMVVMAvailableBinding::operator ==(const FMVVMAvailableBinding & Other) const
```

AST · строки 53–59

```
55 Возвращает BindingName == Other.BindingName && bIsReadable == Other.bIsReadable && bIsWritable == Other.bIsWritable && bHasNotify == Other.bHasNotify
```

<a id="sym-694259"></a>

## FMVVMAvailableBinding::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 61 · function

```
bool FMVVMAvailableBinding::operator !=(const FMVVMAvailableBinding & Other) const
```

AST с фрагментами · строки 61–64

```
63 Возвращает !(this->operator==(Other))
```

<a id="sym-694260"></a>

## GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMAvailableBinding.h, строка 66 · function

```
int32 GetTypeHash(const FMVVMAvailableBinding & Value)
```

Возвращает результат GetTypeHash с аргументами Value.BindingName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GetTypeHash(Value.BindingName)
```

<a id="sym-694261"></a>

## UE::MVVM::IsForwardBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingMode.h, строка 22 · prototype

```
bool UE::MVVM::IsForwardBinding(EMVVMBindingMode Mode)
```

[Разбор связанной реализации](symbols-0694.md#sym-693908)

<a id="sym-694262"></a>

## UE::MVVM::IsBackwardBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingMode.h, строка 23 · prototype

```
bool UE::MVVM::IsBackwardBinding(EMVVMBindingMode Mode)
```

[Разбор связанной реализации](symbols-0694.md#sym-693909)

<a id="sym-694263"></a>

## UE::MVVM::IsOneTimeBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingMode.h, строка 24 · prototype

```
bool UE::MVVM::IsOneTimeBinding(EMVVMBindingMode Mode)
```

[Разбор связанной реализации](symbols-0694.md#sym-693910)

<a id="sym-694264"></a>

## FMVVMBindingName::FMVVMBindingName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 14 · prototype

```
FMVVMBindingName::FMVVMBindingName()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694265"></a>

## FMVVMBindingName::FMVVMBindingName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 16 · function

```
FMVVMBindingName::FMVVMBindingName(FName InBindingName)
```

AST · строки 16–20

```
17 Инициализирует — : BindingName(InBindingName)
18 Пустое тело функции.
```

<a id="sym-694266"></a>

## FMVVMBindingName::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 23 · function

```
bool FMVVMBindingName::IsValid() const
```

AST · строки 23–26

```
25 Возвращает !BindingName.IsNone()
```

<a id="sym-694267"></a>

## FMVVMBindingName::ToName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 28 · function

```
FName FMVVMBindingName::ToName() const
```

AST · строки 28–31

```
30 Возвращает BindingName
```

<a id="sym-694268"></a>

## FMVVMBindingName::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 33 · function

```
FString FMVVMBindingName::ToString() const
```

Возвращает результат BindingName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает BindingName.ToString()
```

<a id="sym-694269"></a>

## FMVVMBindingName::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 38 · function

```
bool FMVVMBindingName::operator ==(const FMVVMBindingName & Other) const
```

Результат определяет оператор == для левого операнда BindingName и правого операнда Other.BindingName.

AST · строки 38–41

```
40 Возвращает BindingName == Other.BindingName
```

<a id="sym-694270"></a>

## FMVVMBindingName::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 43 · function

```
bool FMVVMBindingName::operator !=(const FMVVMBindingName & Other) const
```

Результат определяет оператор != для левого операнда BindingName и правого операнда Other.BindingName.

AST · строки 43–46

```
45 Возвращает BindingName != Other.BindingName
```

<a id="sym-694271"></a>

## GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMBindingName.h, строка 49 · function

```
int32 GetTypeHash(const FMVVMBindingName & Value)
```

Возвращает результат GetTypeHash с аргументами Value.BindingName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GetTypeHash(Value.BindingName)
```

<a id="sym-694272"></a>

## LexToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMConditionOperation.h, строка 22 · prototype

```
const TCHAR * LexToString(EMVVMConditionOperation Enum)
```

[Разбор связанной реализации](symbols-0694.md#sym-693911)

<a id="sym-694273"></a>

## UE::MVVM::FFieldContext::GetObjectVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldContext.h, строка 18 · function

```
const UE::MVVM::FObjectVariant & UE::MVVM::FFieldContext::GetObjectVariant() const
```

Границы Ctags · строки 18–21

```
20 Возвращает Get<0>()
```

<a id="sym-694274"></a>

## UE::MVVM::FFieldContext::GetFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldContext.h, строка 22 · function

```
const UE::MVVM::FMVVMFieldVariant & UE::MVVM::FFieldContext::GetFieldVariant() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Get<1>()
```

<a id="sym-694275"></a>

## UE::MVVM::FConstFieldContext::GetObjectVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldContext.h, строка 34 · function

```
const UE::MVVM::FConstObjectVariant & UE::MVVM::FConstFieldContext::GetObjectVariant() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Get<0>()
```

<a id="sym-694276"></a>

## UE::MVVM::FConstFieldContext::GetFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldContext.h, строка 38 · function

```
const UE::MVVM::FMVVMConstFieldVariant & UE::MVVM::FConstFieldContext::GetFieldVariant() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Get<1>()
```

<a id="sym-694277"></a>

## UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 36 · prototype

```
UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694278"></a>

## UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 38 · function

```
UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant(FFieldVariant InVariant)
```

AST · строки 38–50

```
40 Если (PropertyType* Property = InVariant.Get<PropertyType>())
42   Записывает в Binding.Property значение Property
43   Записывает в Type значение EVariantType::Property
45 Иначе
45   Если (FunctionType* Function = InVariant.Get<FunctionType>())
47     Записывает в Binding.Function значение Function
48     Записывает в Type значение EVariantType::Function
```

<a id="sym-694279"></a>

## UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 52 · function

```
UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant(PropertyType * InValue)
```

AST · строки 52–56

```
54 Записывает в Binding.Property значение InValue
55 Записывает в Type значение EVariantType::Property
```

<a id="sym-694280"></a>

## UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 58 · function

```
UE::MVVM::TMVVMFieldVariant::TMVVMFieldVariant(FunctionType * InValue)
```

AST · строки 58–62

```
60 Записывает в Binding.Function значение InValue
61 Записывает в Type значение EVariantType::Function
```

<a id="sym-694281"></a>

## UE::MVVM::TMVVMFieldVariant::IsProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 64 · function

```
bool UE::MVVM::TMVVMFieldVariant::IsProperty() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EVariantType::Property.

AST · строки 64–67

```
66 Возвращает Type == EVariantType::Property
```

<a id="sym-694282"></a>

## UE::MVVM::TMVVMFieldVariant::GetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 69 · function

```
PropertyType * UE::MVVM::TMVVMFieldVariant::GetProperty() const
```

AST · строки 69–73

```
71 Вызывает check(Type == EVariantType::Property)
72 Возвращает Binding.Property
```

<a id="sym-694283"></a>

## UE::MVVM::TMVVMFieldVariant::SetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 75 · function

```
void UE::MVVM::TMVVMFieldVariant::SetProperty(PropertyType * InValue)
```

AST · строки 75–79

```
77 Записывает в Binding.Property значение InValue
78 Записывает в Type значение EVariantType::Property
```

<a id="sym-694284"></a>

## UE::MVVM::TMVVMFieldVariant::IsFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 81 · function

```
bool UE::MVVM::TMVVMFieldVariant::IsFunction() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EVariantType::Function.

AST · строки 81–84

```
83 Возвращает Type == EVariantType::Function
```

<a id="sym-694285"></a>

## UE::MVVM::TMVVMFieldVariant::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 86 · function

```
FunctionType * UE::MVVM::TMVVMFieldVariant::GetFunction() const
```

AST · строки 86–90

```
88 Вызывает check(Type == EVariantType::Function)
89 Возвращает Binding.Function
```

<a id="sym-694286"></a>

## UE::MVVM::TMVVMFieldVariant::SetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 92 · function

```
void UE::MVVM::TMVVMFieldVariant::SetFunction(FunctionType * InValue)
```

AST · строки 92–96

```
94 Записывает в Binding.Function значение InValue
95 Записывает в Type значение EVariantType::Function
```

<a id="sym-694287"></a>

## UE::MVVM::TMVVMFieldVariant::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 98 · function

```
FName UE::MVVM::TMVVMFieldVariant::GetName() const
```

AST · строки 98–109

```
100 Если (Type == EVariantType::Property)
102   Возвращает Binding.Property ? Binding.Property->GetFName() : FName()
104 Иначе
104   Если (Type == EVariantType::Function)
106     Возвращает Binding.Function ? Binding.Function->GetFName() : FName()
108 Возвращает FName()
```

<a id="sym-694288"></a>

## UE::MVVM::TMVVMFieldVariant::GetOwner

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 111 · function

```
UStruct * UE::MVVM::TMVVMFieldVariant::GetOwner() const
```

AST · строки 111–122

```
113 Если (Type == EVariantType::Property)
115   Возвращает Binding.Property ? Binding.Property->GetOwnerStruct() : nullptr
117 Иначе
117   Если (Type == EVariantType::Function)
119     Возвращает Binding.Function ? Binding.Function->GetOwnerClass() : nullptr
121 Возвращает nullptr
```

<a id="sym-694289"></a>

## UE::MVVM::TMVVMFieldVariant::HasAnyFlags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 125 · function

```
bool UE::MVVM::TMVVMFieldVariant::HasAnyFlags(EObjectFlags InFlags) const
```

AST · строки 125–132

```
127 Если (Type == EVariantType::Function)
129   Возвращает Binding.Function ? Binding.Function->HasAnyFlags(InFlags) : false
131 Возвращает false
```

<a id="sym-694290"></a>

## UE::MVVM::TMVVMFieldVariant::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 134 · function

```
bool UE::MVVM::TMVVMFieldVariant::IsValid() const
```

AST · строки 134–145

```
136 Если (Type == EVariantType::Property)
138   Возвращает Binding.Property != nullptr
140 Иначе
140   Если (Type == EVariantType::Function)
142     Возвращает Binding.Function != nullptr
144 Возвращает false
```

<a id="sym-694291"></a>

## UE::MVVM::TMVVMFieldVariant::IsEmpty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 147 · function

```
bool UE::MVVM::TMVVMFieldVariant::IsEmpty() const
```

AST · строки 147–150

```
149 Возвращает Type == EVariantType::Empty || Binding.Function == nullptr
```

<a id="sym-694292"></a>

## UE::MVVM::TMVVMFieldVariant::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 152 · function

```
void UE::MVVM::TMVVMFieldVariant::Reset()
```

AST · строки 152–156

```
154 Записывает в Binding.Function значение nullptr
155 Записывает в Type значение EVariantType::Empty
```

<a id="sym-694293"></a>

## UE::MVVM::TMVVMFieldVariant::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 159 · function

```
bool UE::MVVM::TMVVMFieldVariant::operator ==(const TMVVMFieldVariant<bOtherConst> & B) const
```

AST · строки 159–170

```
161 Если (Type != B.Type)
163   Возвращает false
165 Если (IsEmpty())
167   Возвращает true
169 Возвращает Binding.Function == B.Binding.Function
```

<a id="sym-694294"></a>

## UE::MVVM::TMVVMFieldVariant::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 173 · function

```
bool UE::MVVM::TMVVMFieldVariant::operator !=(const TMVVMFieldVariant<bOtherConst> & B) const
```

AST · строки 173–176

```
175 Возвращает !(*this == B)
```

<a id="sym-694295"></a>

## UE::MVVM::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 178 · function

```
int32 UE::MVVM::GetTypeHash(const TMVVMFieldVariant<bConst> & Variant)
```

AST · строки 178–188

```
180 Выбор ветви — switch (Variant.Type)
182   Ветка EVariantType::Function
183     Возвращает GetTypeHash(Variant.Binding.Function)
184   Ветка EVariantType::Property
185     Возвращает GetTypeHash(Variant.Binding.Property)
187 Возвращает 0
```

<a id="sym-694296"></a>

## UE::MVVM::FMVVMConstFieldVariant::FMVVMConstFieldVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 210 · function

```
UE::MVVM::FMVVMConstFieldVariant::FMVVMConstFieldVariant(const FMVVMFieldVariant & OtherVariant)
```

AST · строки 210–220

```
212 Если (OtherVariant.IsProperty())
214   Вызывает SetProperty(OtherVariant.GetProperty())
216 Иначе
216   Если (OtherVariant.IsFunction())
218     Вызывает SetFunction(OtherVariant.GetFunction())
```

<a id="sym-694297"></a>

## UE::MVVM::FMVVMConstFieldVariant::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFieldVariant.h, строка 222 · function

```
FMVVMConstFieldVariant & UE::MVVM::FMVVMConstFieldVariant::operator =(const FMVVMFieldVariant & OtherVariant)
```

Границы Ctags · строки 222–226

```
224 Записывает в *this значение FMVVMConstFieldVariant(OtherVariant)
225 Возвращает *this
```

<a id="sym-694298"></a>

## UE::MVVM::TFunctionContext::TFunctionContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 20 · prototype

```
UE::MVVM::TFunctionContext::TFunctionContext()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694299"></a>

## UE::MVVM::TFunctionContext::TFunctionContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 21 · function

```
UE::MVVM::TFunctionContext::TFunctionContext(ObjectType InObject,FunctionType InFunction)
```

AST · строки 21–28

```
22 Инициализирует — : ObjectPtr(InObject) , FunctionPtr(InFunction)
25 Вызывает check(ObjectPtr)
26 Вызывает check(InFunction)
27 Вызывает check(ObjectPtr->GetClass()->IsChildOf(FunctionPtr->GetOuterUClass()))
```

<a id="sym-694300"></a>

## UE::MVVM::TFunctionContext::GetObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 31 · function

```
ObjectType UE::MVVM::TFunctionContext::GetObject() const
```

AST · строки 31–34

```
33 Возвращает ObjectPtr
```

<a id="sym-694301"></a>

## UE::MVVM::TFunctionContext::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 36 · function

```
FunctionType UE::MVVM::TFunctionContext::GetFunction() const
```

AST · строки 36–39

```
38 Возвращает FunctionPtr
```

<a id="sym-694302"></a>

## UE::MVVM::TFunctionContext::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 41 · function

```
void UE::MVVM::TFunctionContext::Reset()
```

AST · строки 41–44

```
43 Записывает в *this значение TFunctionContext()
```

<a id="sym-694303"></a>

## UE::MVVM::TFunctionContext::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 47 · function

```
bool UE::MVVM::TFunctionContext::operator ==(const TFunctionContext<bOtherConst> & Other) const
```

AST · строки 47–50

```
49 Возвращает ObjectPtr == Other.ObjectPtr && FunctionPtr == Other.FunctionPtr
```

<a id="sym-694304"></a>

## UE::MVVM::TFunctionContext::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 53 · function

```
bool UE::MVVM::TFunctionContext::operator !=(const TObjectVariant<bOtherConst> & Other) const
```

AST · строки 53–56

```
55 Возвращает !(*this == Other)
```

<a id="sym-694305"></a>

## UE::MVVM::FFunctionContext::MakeStaticFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 70 · function

```
FFunctionContext UE::MVVM::FFunctionContext::MakeStaticFunction(FunctionType InFunction)
```

AST · строки 70–74

```
72 Вызывает check(InFunction && InFunction->HasAnyFunctionFlags(FUNC_Static))
73 Возвращает FFunctionContext(InFunction->GetOuterUClass()->GetDefaultObject(), InFunction)
```

<a id="sym-694306"></a>

## UE::MVVM::FConstFunctionContext::FConstFunctionContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 85 · function

```
UE::MVVM::FConstFunctionContext::FConstFunctionContext(const FFunctionContext & Other)
```

AST · строки 85–88

```
86 Инициализирует — : TFunctionContext<true>(Other.GetObject(), Other.GetFunction())
87 Пустое тело функции.
```

<a id="sym-694307"></a>

## UE::MVVM::FConstFunctionContext::MakeStaticFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 90 · function

```
FConstFunctionContext UE::MVVM::FConstFunctionContext::MakeStaticFunction(FunctionType InFunction)
```

AST · строки 90–94

```
92 Вызывает check(InFunction && InFunction->HasAnyFunctionFlags(FUNC_Static))
93 Возвращает FConstFunctionContext(InFunction->GetOuterUClass()->GetDefaultObject(), InFunction)
```

<a id="sym-694308"></a>

## UE::MVVM::FConstFunctionContext::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMFunctionContext.h, строка 96 · function

```
FConstFunctionContext & UE::MVVM::FConstFunctionContext::operator =(const FFunctionContext & Other)
```

Границы Ctags · строки 96–100

```
98 Записывает в *this значение FConstFunctionContext(Other)
99 Возвращает *this
```

<a id="sym-694309"></a>

## UE::MVVM::TObjectVariant::FScriptStructStackedContainer::FScriptStructStackedContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 25 · prototype

```
UE::MVVM::TObjectVariant::FScriptStructStackedContainer::FScriptStructStackedContainer()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694310"></a>

## UE::MVVM::TObjectVariant::FScriptStructStackedContainer::FScriptStructStackedContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 26 · function

```
UE::MVVM::TObjectVariant::FScriptStructStackedContainer::FScriptStructStackedContainer(const UScriptStruct * InScriptStruct,ContainerType InContainer)
```

AST · строки 26–28

```
27 Инициализирует — : ScriptStruct(InScriptStruct), Container(InContainer)
28 Пустое тело функции.
```

<a id="sym-694311"></a>

## UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::FScriptStructAllocatedContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 35 · prototype

```
UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::FScriptStructAllocatedContainer()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694312"></a>

## UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::FScriptStructAllocatedContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 36 · prototype

```
UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::FScriptStructAllocatedContainer(const FScriptStructAllocatedContainer &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-694313"></a>

## UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 37 · prototype

```
FScriptStructAllocatedContainer & UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::operator =(const FScriptStructAllocatedContainer &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-694314"></a>

## UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::FScriptStructAllocatedContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 39 · function

```
UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::FScriptStructAllocatedContainer(const UScriptStruct * InScriptStruct)
```

AST · строки 39–47

```
40 Инициализирует — : ScriptStruct(InScriptStruct), Container(nullptr)
42 Если (InScriptStruct)
44   Записывает в Container значение FMemory::Malloc(InScriptStruct->GetStructureSize() ? InScriptStruct->GetStructureSize() : 1)
45   Вызывает InScriptStruct->InitializeStruct(Container)
```

<a id="sym-694315"></a>

## UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::~FScriptStructAllocatedContainer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 48 · function

```
UE::MVVM::TObjectVariant::FScriptStructAllocatedContainer::~FScriptStructAllocatedContainer()
```

AST · строки 48–59

```
50 Если (Container)
52   Объявляет — const UScriptStruct* ScriptStructPtr = ScriptStruct.Get();
53   Если (ensureAlwaysMsgf(ScriptStructPtr, TEXT("The script struct is null, that may cause resource leak.")))
55     Вызывает ScriptStruct->DestroyStruct(Container)
57   Вызывает FMemory::Free(Container)
```

<a id="sym-694316"></a>

## UE::MVVM::TObjectVariant::TObjectVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 69 · prototype

```
UE::MVVM::TObjectVariant::TObjectVariant()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694317"></a>

## UE::MVVM::TObjectVariant::TObjectVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 71 · function

```
UE::MVVM::TObjectVariant::TObjectVariant(UObjectType * InValue)
```

AST · строки 71–74

```
73 Записывает в Binding значение VariantType(TInPlaceType<UObjectType*>(), InValue)
```

<a id="sym-694318"></a>

## UE::MVVM::TObjectVariant::TObjectVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 76 · function

```
UE::MVVM::TObjectVariant::TObjectVariant(const UScriptStruct * InScriptStruct,ContainerType InValue)
```

AST · строки 76–79

```
78 Записывает в Binding значение VariantType(TInPlaceType<UScriptStructType>(), InScriptStruct, InValue)
```

<a id="sym-694319"></a>

## UE::MVVM::TObjectVariant::IsUObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 81 · function

```
bool UE::MVVM::TObjectVariant::IsUObject() const
```

AST · строки 81–84

```
83 Возвращает Binding.template IsType<UObjectType*>()
```

<a id="sym-694320"></a>

## UE::MVVM::TObjectVariant::GetUObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 86 · function

```
UObjectType * UE::MVVM::TObjectVariant::GetUObject() const
```

AST · строки 86–89

```
88 Возвращает Binding.template Get<UObjectType*>()
```

<a id="sym-694321"></a>

## UE::MVVM::TObjectVariant::GetUClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 91 · function

```
const UClass * UE::MVVM::TObjectVariant::GetUClass() const
```

AST · строки 91–95

```
93 Объявляет — UObjectType* Instance = Binding.template Get<UObjectType*>();
94 Возвращает Instance ? Instance->GetClass() : nullptr
```

<a id="sym-694322"></a>

## UE::MVVM::TObjectVariant::SetUObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 97 · function

```
void UE::MVVM::TObjectVariant::SetUObject(UObjectType * InValue)
```

AST · строки 97–100

```
99 Вызывает Binding.template Set<UObjectType*>(InValue)
```

<a id="sym-694323"></a>

## UE::MVVM::TObjectVariant::IsUScriptStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 102 · function

```
bool UE::MVVM::TObjectVariant::IsUScriptStruct() const
```

AST · строки 102–105

```
104 Возвращает Binding.template IsType<UScriptStructType>()
```

<a id="sym-694324"></a>

## UE::MVVM::TObjectVariant::GetUScriptStructData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 107 · function

```
ContainerType UE::MVVM::TObjectVariant::GetUScriptStructData() const
```

AST · строки 107–110

```
109 Возвращает Binding.template Get<UScriptStructType>().Container
```

<a id="sym-694325"></a>

## UE::MVVM::TObjectVariant::GetUScriptStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 112 · function

```
const UScriptStruct * UE::MVVM::TObjectVariant::GetUScriptStruct() const
```

AST · строки 112–115

```
114 Возвращает Binding.template Get<UScriptStructType>().ScriptStruct
```

<a id="sym-694326"></a>

## UE::MVVM::TObjectVariant::SetUScriptStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 117 · function

```
void UE::MVVM::TObjectVariant::SetUScriptStruct(const UScriptStruct * InScriptStruct,ContainerType InValue)
```

AST · строки 117–120

```
119 Вызывает Binding.template Set<UScriptStructType>(FScriptStructStackedContainer(InScriptStruct, InValue))
```

<a id="sym-694327"></a>

## UE::MVVM::TObjectVariant::GetData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 122 · function

```
ContainerType UE::MVVM::TObjectVariant::GetData() const
```

AST · строки 122–125

```
124 Возвращает IsUObject() ? reinterpret_cast<ContainerType>(GetUObject()) : IsUScriptStruct() ? GetUScriptStructData() : nullptr
```

<a id="sym-694328"></a>

## UE::MVVM::TObjectVariant::GetOwner

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 127 · function

```
const UStruct * UE::MVVM::TObjectVariant::GetOwner() const
```

AST · строки 127–138

```
129 Если (IsUObject())
131   Возвращает GetUClass()
133 Иначе
133   Если (IsUScriptStruct())
135     Возвращает Binding.template Get<UScriptStructType>().ScriptStruct
137 Возвращает nullptr
```

<a id="sym-694329"></a>

## UE::MVVM::TObjectVariant::IsEmpty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 140 · function

```
bool UE::MVVM::TObjectVariant::IsEmpty() const
```

AST · строки 140–143

```
142 Возвращает Binding.template IsType<FEmptyVariantState>()
```

<a id="sym-694330"></a>

## UE::MVVM::TObjectVariant::IsNull

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 145 · function

```
bool UE::MVVM::TObjectVariant::IsNull() const
```

AST · строки 145–148

```
147 Возвращает IsUObject() ? GetUObject() == nullptr : IsUScriptStruct() ? GetUScriptStructData() == nullptr : true
```

<a id="sym-694331"></a>

## UE::MVVM::TObjectVariant::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 150 · function

```
void UE::MVVM::TObjectVariant::Reset()
```

AST · строки 150–153

```
152 Записывает в Binding значение VariantType()
```

<a id="sym-694332"></a>

## UE::MVVM::TObjectVariant::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 156 · function

```
bool UE::MVVM::TObjectVariant::operator ==(const TObjectVariant<bOtherConst> & B) const
```

AST · строки 156–171

```
158 Если (Binding.GetIndex() != B.Binding.GetIndex())
160   Возвращает false
162 Если (IsEmpty())
164   Возвращает true
166 Если (IsUObject())
168   Возвращает GetUObject() == B.GetUObject()
170 Возвращает GetUScriptStructData() == B.GetUScriptStructData()
```

<a id="sym-694333"></a>

## UE::MVVM::TObjectVariant::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 174 · function

```
bool UE::MVVM::TObjectVariant::operator !=(const TObjectVariant<bOtherConst> & B) const
```

AST · строки 174–177

```
176 Возвращает !(*this == B)
```

<a id="sym-694334"></a>

## UE::MVVM::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 179 · function

```
int32 UE::MVVM::GetTypeHash(const TObjectVariant<bConst> & Variant)
```

AST · строки 179–190

```
181 Если (Variant.IsUObject())
183   Возвращает GetTypeHash(Variant.GetUObject())
185 Если (Variant.IsUScriptStruct())
187   Возвращает GetTypeHash(Variant.GetUScriptStructData())
189 Возвращает 0
```

<a id="sym-694335"></a>

## UE::MVVM::FConstObjectVariant::FConstObjectVariant

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 211 · function

```
UE::MVVM::FConstObjectVariant::FConstObjectVariant(const FObjectVariant & OtherVariant)
```

AST · строки 211–221

```
213 Если (OtherVariant.IsUObject())
215   Вызывает SetUObject(OtherVariant.GetUObject())
217 Иначе
217   Если (OtherVariant.IsUScriptStruct())
219     Вызывает SetUScriptStruct(CastChecked<UScriptStruct>(OtherVariant.GetOwner()), OtherVariant.GetUScriptStructData())
```

<a id="sym-694336"></a>

## UE::MVVM::FConstObjectVariant::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMObjectVariant.h, строка 223 · function

```
FConstObjectVariant & UE::MVVM::FConstObjectVariant::operator =(const FObjectVariant & OtherVariant)
```

Границы Ctags · строки 223–227

```
225 Записывает в *this значение FConstObjectVariant(OtherVariant)
226 Возвращает *this
```

<a id="sym-694337"></a>

## FMVVMViewModelCollection::FindViewModelInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 20 · prototype

```
UE_API UMVVMViewModelBase * FMVVMViewModelCollection::FindViewModelInstance(FMVVMViewModelContext Context) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693912)

<a id="sym-694338"></a>

## FMVVMViewModelCollection::FindFirstViewModelInstanceOfType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 21 · prototype

```
UE_API UMVVMViewModelBase * FMVVMViewModelCollection::FindFirstViewModelInstanceOfType(const TSubclassOf<UMVVMViewModelBase> & ViewModelClass) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693914)

<a id="sym-694339"></a>

## FMVVMViewModelCollection::AddInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 23 · prototype

```
UE_API bool FMVVMViewModelCollection::AddInstance(FMVVMViewModelContext Context,UMVVMViewModelBase * ViewModel)
```

[Разбор связанной реализации](symbols-0694.md#sym-693916)

<a id="sym-694340"></a>

## FMVVMViewModelCollection::RemoveInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 24 · prototype

```
UE_API bool FMVVMViewModelCollection::RemoveInstance(FMVVMViewModelContext Context)
```

[Разбор связанной реализации](symbols-0694.md#sym-693918)

<a id="sym-694341"></a>

## FMVVMViewModelCollection::RemoveAllInstances

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 25 · prototype

```
UE_API int32 FMVVMViewModelCollection::RemoveAllInstances(UMVVMViewModelBase * ViewModel)
```

[Разбор связанной реализации](symbols-0694.md#sym-693920)

<a id="sym-694342"></a>

## FMVVMViewModelCollection::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 27 · prototype

```
UE_API void FMVVMViewModelCollection::Reset()
```

[Разбор связанной реализации](symbols-0694.md#sym-693922)

<a id="sym-694343"></a>

## FMVVMViewModelCollection::OnCollectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 29 · function

```
FSimpleMulticastDelegate & FMVVMViewModelCollection::OnCollectionChanged()
```

Границы Ctags · строки 29–32

```
31 Возвращает OnCollectionChangedDelegate
```

<a id="sym-694344"></a>

## UMVVMViewModelCollectionObject::FindViewModelInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 50 · function

```
UMVVMViewModelBase * UMVVMViewModelCollectionObject::FindViewModelInstance(FMVVMViewModelContext Context) const
```

Возвращает результат ViewModelCollection.FindViewModelInstance с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает ViewModelCollection.FindViewModelInstance(Context)
```

<a id="sym-694345"></a>

## UMVVMViewModelCollectionObject::FindFirstViewModelInstanceOfType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 60 · function

```
UMVVMViewModelBase * UMVVMViewModelCollectionObject::FindFirstViewModelInstanceOfType(const TSubclassOf<UMVVMViewModelBase> & ViewModelClass) const
```

Возвращает результат ViewModelCollection.FindFirstViewModelInstanceOfType с аргументами ViewModelClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает ViewModelCollection.FindFirstViewModelInstanceOfType(ViewModelClass)
```

<a id="sym-694346"></a>

## UMVVMViewModelCollectionObject::AddViewModelInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 66 · function

```
bool UMVVMViewModelCollectionObject::AddViewModelInstance(FMVVMViewModelContext Context,UMVVMViewModelBase * ViewModel)
```

Возвращает результат ViewModelCollection.AddInstance с аргументами Context, ViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ViewModelCollection.AddInstance(Context, ViewModel)
```

<a id="sym-694347"></a>

## UMVVMViewModelCollectionObject::RemoveViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 72 · function

```
bool UMVVMViewModelCollectionObject::RemoveViewModel(FMVVMViewModelContext Context)
```

Возвращает результат ViewModelCollection.RemoveInstance с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ViewModelCollection.RemoveInstance(Context)
```

<a id="sym-694348"></a>

## UMVVMViewModelCollectionObject::RemoveAllViewModelInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 78 · function

```
int32 UMVVMViewModelCollectionObject::RemoveAllViewModelInstance(UMVVMViewModelBase * ViewModel)
```

Возвращает результат ViewModelCollection.RemoveAllInstances с аргументами ViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает ViewModelCollection.RemoveAllInstances(ViewModel)
```

<a id="sym-694349"></a>

## UMVVMViewModelCollectionObject::OnCollectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelCollection.h, строка 83 · function

```
FSimpleMulticastDelegate & UMVVMViewModelCollectionObject::OnCollectionChanged()
```

Возвращает результат ViewModelCollection.OnCollectionChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–86

```
85 Возвращает ViewModelCollection.OnCollectionChanged()
```

<a id="sym-694350"></a>

## FMVVMViewModelContext::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContext.h, строка 28 · prototype

```
UE_API bool FMVVMViewModelContext::IsValid() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693923)

<a id="sym-694351"></a>

## FMVVMViewModelContext::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContext.h, строка 29 · prototype

```
UE_API bool FMVVMViewModelContext::operator ==(const FMVVMViewModelContext & Other) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693924)

<a id="sym-694352"></a>

## FMVVMViewModelContext::IsCompatibleWith

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContext.h, строка 30 · prototype

```
UE_API bool FMVVMViewModelContext::IsCompatibleWith(const FMVVMViewModelContext & Other) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693925)

<a id="sym-694353"></a>

## FMVVMViewModelContext::IsCompatibleWith

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContext.h, строка 31 · prototype

```
UE_API bool FMVVMViewModelContext::IsCompatibleWith(const TSubclassOf<UMVVMViewModelBase> & OtherClass) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693926)

<a id="sym-694354"></a>

## FMVVMViewModelContext::IsCompatibleWith

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContext.h, строка 32 · prototype

```
UE_API bool FMVVMViewModelContext::IsCompatibleWith(const UMVVMViewModelBase * Other) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693927)

<a id="sym-694355"></a>

## FMVVMViewModelContextInstance::FMVVMViewModelContextInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContextInstance.h, строка 19 · prototype

```
FMVVMViewModelContextInstance::FMVVMViewModelContextInstance()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694356"></a>

## FMVVMViewModelContextInstance::FMVVMViewModelContextInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContextInstance.h, строка 20 · function

```
FMVVMViewModelContextInstance::FMVVMViewModelContextInstance(FMVVMViewModelContext InContext,UMVVMViewModelBase * InInstance)
```

AST · строки 20–28

```
21 Инициализирует — : Context(InContext) , Instance(InInstance)
24 Если (!Context.IsCompatibleWith(Instance))
26   Записывает в Instance значение nullptr
```

<a id="sym-694357"></a>

## FMVVMViewModelContextInstance::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContextInstance.h, строка 31 · function

```
bool FMVVMViewModelContextInstance::IsValid() const
```

AST · строки 31–34

```
33 Возвращает Context.IsValid() && Instance.Get()
```

<a id="sym-694358"></a>

## FMVVMViewModelContextInstance::GetContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContextInstance.h, строка 36 · function

```
FMVVMViewModelContext FMVVMViewModelContextInstance::GetContext() const
```

AST · строки 36–39

```
38 Возвращает Context
```

<a id="sym-694359"></a>

## FMVVMViewModelContextInstance::GetViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContextInstance.h, строка 41 · function

```
UMVVMViewModelBase * FMVVMViewModelContextInstance::GetViewModel()
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Instance.Get()
```

<a id="sym-694360"></a>

## FMVVMViewModelContextInstance::GetViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/Types/MVVMViewModelContextInstance.h, строка 46 · function

```
const UMVVMViewModelBase * FMVVMViewModelContextInstance::GetViewModel() const
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Instance.Get()
```

<a id="sym-694361"></a>

## UMVVMView::ConstructView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 73 · prototype

```
UE_API void UMVVMView::ConstructView(const UMVVMViewClass * InGeneratedViewClass)
```

[Разбор связанной реализации](symbols-0694.md#sym-693949)

<a id="sym-694362"></a>

## UMVVMView::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 77 · prototype

```
UE_API void UMVVMView::Construct()
```

[Разбор связанной реализации](symbols-0694.md#sym-693950)

Комментарий исходника

```
~ Begin UUserWidgetExtension implementation
virtual void Initialize() override;
```

<a id="sym-694363"></a>

## UMVVMView::Destruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 78 · prototype

```
UE_API void UMVVMView::Destruct()
```

[Разбор связанной реализации](symbols-0694.md#sym-693951)

<a id="sym-694364"></a>

## UMVVMView::IsConstructed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 82 · function

```
bool UMVVMView::IsConstructed() const
```

AST · строки 82–85

```
84 Возвращает bConstructed
```

<a id="sym-694365"></a>

## UMVVMView::InitializeSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 93 · prototype

```
UE_API void UMVVMView::InitializeSources()
```

[Разбор связанной реализации](symbols-0694.md#sym-693952)

Комментарий исходника

```
Initialize the sources if they are not already initialized.
Initializing the sources will also initialize the bindings if the option bInitializeBindingsOnConstruct is enabled.
@note A sources can be a viewmodel or any other object used by a binding.
```

<a id="sym-694366"></a>

## UMVVMView::UninitializeSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 99 · prototype

```
UE_API void UMVVMView::UninitializeSources()
```

[Разбор связанной реализации](symbols-0694.md#sym-693953)

Комментарий исходника

```
Uninitialize the sources if they are already initialized.
It will uninitialized the bindings.
```

<a id="sym-694367"></a>

## UMVVMView::AreSourcesInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 102 · function

```
bool UMVVMView::AreSourcesInitialized() const
```

AST · строки 102–105

```
104 Возвращает bSourcesInitialized
```

<a id="sym-694368"></a>

## UMVVMView::InitializeBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 112 · prototype

```
UE_API void UMVVMView::InitializeBindings()
```

[Разбор связанной реализации](symbols-0694.md#sym-693960)

Комментарий исходника

```
Initialize the bindings if they are not already initialized.
Initializing the bindings will execute them.
```

<a id="sym-694369"></a>

## UMVVMView::UninitializeBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 115 · prototype

```
UE_API void UMVVMView::UninitializeBindings()
```

[Разбор связанной реализации](symbols-0694.md#sym-693962)

Комментарий исходника

```
Uninitialize the bindings if they are already initialized.
```

<a id="sym-694370"></a>

## UMVVMView::AreBindingsInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 118 · function

```
bool UMVVMView::AreBindingsInitialized() const
```

AST · строки 118–121

```
120 Возвращает bBindingsInitialized
```

<a id="sym-694371"></a>

## UMVVMView::InitializeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 125 · prototype

```
UE_API void UMVVMView::InitializeEvents()
```

[Разбор связанной реализации](symbols-0694.md#sym-693984)

Комментарий исходника

```
Initialize the events if they are not already initialized.
```

<a id="sym-694372"></a>

## UMVVMView::UninitializeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 128 · prototype

```
UE_API void UMVVMView::UninitializeEvents()
```

[Разбор связанной реализации](symbols-0694.md#sym-693985)

Комментарий исходника

```
Uninitialize the events if they are already initialized.
```

<a id="sym-694373"></a>

## UMVVMView::AreEventsInitialized

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 131 · function

```
bool UMVVMView::AreEventsInitialized() const
```

AST · строки 131–134

```
133 Возвращает bEventsInitialized
```

<a id="sym-694374"></a>

## UMVVMView::GetViewClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 137 · function

```
const UMVVMViewClass * UMVVMView::GetViewClass() const
```

AST · строки 137–140

```
139 Возвращает GeneratedViewClass
```

<a id="sym-694375"></a>

## UMVVMView::GetSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 143 · function

```
const TArrayView<const FMVVMView_Source> UMVVMView::GetSources() const
```

AST · строки 143–146

```
145 Возвращает Sources
```

<a id="sym-694376"></a>

## UMVVMView::GetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 149 · function

```
const FMVVMView_Source & UMVVMView::GetSource(FMVVMView_SourceKey Key) const
```

Границы Ctags · строки 149–153

```
151 Вызывает check(Sources.IsValidIndex(Key.GetIndex()))
152 Возвращает Sources[Key.GetIndex()]
```

<a id="sym-694377"></a>

## UMVVMView::ExecuteDelayedBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 155 · prototype

```
UE_API void UMVVMView::ExecuteDelayedBinding(const FMVVMViewClass_BindingKey & DelayedBinding) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693971)

<a id="sym-694378"></a>

## UMVVMView::ExecuteTickBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 156 · prototype

```
UE_API void UMVVMView::ExecuteTickBindings() const
```

[Разбор связанной реализации](symbols-0694.md#sym-693973)

<a id="sym-694379"></a>

## UMVVMView::GetViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 160 · prototype

```
UE_API TScriptInterface<INotifyFieldValueChanged> UMVVMView::GetViewModel(FName ViewModelName) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693974)

Комментарий исходника

```
Find and return the viewmodel with the specified name.
```

<a id="sym-694380"></a>

## UMVVMView::SetViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 168 · prototype

```
UE_API bool UMVVMView::SetViewModel(FName ViewModelName,TScriptInterface<INotifyFieldValueChanged> ViewModel)
```

[Разбор связанной реализации](symbols-0694.md#sym-693976)

Комментарий исходника

```
Set the viewmodel of the specified name.
The viewmodel needs to be settable and the type should match (child of the defined viewmodel).
If the view is initialized, all bindings that uses that viewmodel will be re-executed with the new viewmodel instance.
```

<a id="sym-694381"></a>

## UMVVMView::SetViewModelByClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 176 · prototype

```
UE_API bool UMVVMView::SetViewModelByClass(TScriptInterface<INotifyFieldValueChanged> NewValue)
```

[Разбор связанной реализации](symbols-0694.md#sym-693978)

Комментарий исходника

```
Set the first viewmodel matching the exact specified type. If none is found, set the first viewmodel matching a child of the specified type
The viewmodel needs to be settable and it should have a valid name.
If the view is initialized, all bindings that uses that viewmodel will be re-executed with the new viewmodel instance.
```

<a id="sym-694382"></a>

## UMVVMView::ExecuteViewModelBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 182 · prototype

```
UE_API bool UMVVMView::ExecuteViewModelBindings(FName ViewModelName)
```

[Разбор связанной реализации](symbols-0694.md#sym-693980)

Комментарий исходника

```
Execute all the bindings that use the viewmodel.
```

<a id="sym-694383"></a>

## UMVVMView::AreSourcesValidForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 191 · prototype

```
UE_API bool UMVVMView::AreSourcesValidForEvent(int32 EventKey) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693990)

Комментарий исходника

```
Set the viewmodel of the specified name.
The viewmodel needs to be settable and the type should match (child of the defined viewmodel).
If the view is initialized, all bindings that uses that viewmodel will be re-executed with the new viewmodel instance.
```

<a id="sym-694384"></a>

## UMVVMView::AreSourcesValidForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 198 · prototype

```
UE_API bool UMVVMView::AreSourcesValidForBinding(int32 BindingKey) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693991)

Комментарий исходника

```
Checks if all source bindings (Src / Dst objects) are valid for a binding
Currently used to verify if after effects of async conversion functions are safe to trigger.
```

<a id="sym-694385"></a>

## UMVVMView::InitializeSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 202 · prototype

```
UE_API void UMVVMView::InitializeSource(FMVVMView_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693954)

Комментарий исходника

```
~ Source
```

<a id="sym-694386"></a>

## UMVVMView::InitializeSourceInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 203 · prototype

```
UE_API void UMVVMView::InitializeSourceInternal(UObject * NewSource,FMVVMViewClass_SourceKey SourceKey,const FMVVMViewClass_Source & ClassSource,FMVVMView_Source & ViewSource)
```

[Разбор связанной реализации](symbols-0694.md#sym-693955)

<a id="sym-694387"></a>

## UMVVMView::UninitializeSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 204 · prototype

```
UE_API void UMVVMView::UninitializeSource(FMVVMView_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693956)

<a id="sym-694388"></a>

## UMVVMView::SetSourceInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 205 · prototype

```
UE_API bool UMVVMView::SetSourceInternal(FMVVMViewClass_SourceKey SourceKey,TScriptInterface<INotifyFieldValueChanged> ViewModel,bool bForDynamicSource)
```

[Разбор связанной реализации](symbols-0694.md#sym-693979)

<a id="sym-694389"></a>

## UMVVMView::InitializeSourceParentBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 207 · prototype

```
void UMVVMView::InitializeSourceParentBinding(FMVVMView_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693957)

<a id="sym-694390"></a>

## UMVVMView::UninitializeSourceParentBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 208 · prototype

```
void UMVVMView::UninitializeSourceParentBinding(FMVVMView_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693959)

<a id="sym-694391"></a>

## UMVVMView::InitializeSourceBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 211 · prototype

```
UE_API void UMVVMView::InitializeSourceBindings(FMVVMView_SourceKey SourceKey,bool bRunAllBindings)
```

[Разбор связанной реализации](symbols-0694.md#sym-693963)

Комментарий исходника

```
~ Bindings
```

<a id="sym-694392"></a>

## UMVVMView::InitializeSourceBindingsCommon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 212 · prototype

```
UE_API void UMVVMView::InitializeSourceBindingsCommon()
```

[Разбор связанной реализации](symbols-0694.md#sym-693961)

<a id="sym-694393"></a>

## UMVVMView::UninitializeSourceBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 213 · prototype

```
UE_API void UMVVMView::UninitializeSourceBindings(FMVVMViewClass_SourceKey SourceKey,const FMVVMViewClass_Source & ClassSource,FMVVMView_Source & ViewSource)
```

[Разбор связанной реализации](symbols-0694.md#sym-693964)

<a id="sym-694394"></a>

## UMVVMView::HandledLibraryBindingValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 214 · prototype

```
UE_API void UMVVMView::HandledLibraryBindingValueChanged(UObject * InSource,UE::FieldNotification::FFieldId InFieldId,FMVVMView_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693967)

<a id="sym-694395"></a>

## UMVVMView::ExecuteBindingInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 215 · prototype

```
UE_API void UMVVMView::ExecuteBindingInternal(const FMVVMViewClass_SourceBinding & SourceBinding) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693969)

<a id="sym-694396"></a>

## UMVVMView::ExecuteBindingImmediately

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 216 · prototype

```
UE_API void UMVVMView::ExecuteBindingImmediately(const FMVVMViewClass_Binding & ClassBinding,FMVVMViewClass_BindingKey KeyForLog) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693965)

<a id="sym-694397"></a>

## UMVVMView::ExecuteViewModelBindingsInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 217 · prototype

```
UE_API void UMVVMView::ExecuteViewModelBindingsInternal(FMVVMViewClass_SourceKey SourceKey)
```

[Разбор связанной реализации](symbols-0694.md#sym-693982)

<a id="sym-694398"></a>

## UMVVMView::ExecuteConditionInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 219 · prototype

```
UE_API void UMVVMView::ExecuteConditionInternal(const FMVVMViewClass_SourceCondition & SourceCondition) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693968)

<a id="sym-694399"></a>

## UMVVMView::EvaluateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 222 · prototype

```
UE_API bool UMVVMView::EvaluateSource(FMVVMViewClass_SourceKey SourceIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693966)

Комментарий исходника

```
~ evaluate source
```

<a id="sym-694400"></a>

## UMVVMView::HandleViewModelCollectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 223 · prototype

```
UE_API void UMVVMView::HandleViewModelCollectionChanged()
```

[Разбор связанной реализации](symbols-0694.md#sym-693983)

<a id="sym-694401"></a>

## UMVVMView::BindEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 226 · prototype

```
UE_API void UMVVMView::BindEvent(const FMVVMViewClass_Event & ClassItem,FMVVMViewClass_EventKey KeyForLog)
```

[Разбор связанной реализации](symbols-0694.md#sym-693986)

Комментарий исходника

```
~ events
```

<a id="sym-694402"></a>

## UMVVMView::UnbindEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 227 · prototype

```
UE_API void UMVVMView::UnbindEvent(int32 BoundEventIndex)
```

[Разбор связанной реализации](symbols-0694.md#sym-693988)

<a id="sym-694403"></a>

## UMVVMView::ReinitializeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 228 · prototype

```
UE_API void UMVVMView::ReinitializeEvents(FMVVMViewClass_SourceKey SourceKey,UObject * PreviousValue,UObject * NewValue)
```

[Разбор связанной реализации](symbols-0694.md#sym-693989)

<a id="sym-694404"></a>

## UMVVMView::HandleBlueprintPreCompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMView.h, строка 230 · prototype

```
void UMVVMView::HandleBlueprintPreCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0694.md#sym-693992)

<a id="sym-694405"></a>

## FMVVMViewClass_SourceBinding::GetFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 41 · function

```
FFieldNotificationId FMVVMViewClass_SourceBinding::GetFieldId() const
```

AST · строки 41–44

```
43 Возвращает FieldId
```

<a id="sym-694406"></a>

## FMVVMViewClass_SourceBinding::GetBindingKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 47 · function

```
FMVVMViewClass_BindingKey FMVVMViewClass_SourceBinding::GetBindingKey() const
```

AST · строки 47–50

```
49 Возвращает BindingKey
```

<a id="sym-694407"></a>

## FMVVMViewClass_SourceBinding::ExecuteAtInitialization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 53 · function

```
bool FMVVMViewClass_SourceBinding::ExecuteAtInitialization() const
```

AST · строки 53–56

```
55 Возвращает (Flags & (uint8)EFlags::ExecuteAtInitialization) != 0
```

<a id="sym-694408"></a>

## FMVVMViewClass_SourceCondition::GetFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 90 · function

```
FFieldNotificationId FMVVMViewClass_SourceCondition::GetFieldId() const
```

AST · строки 90–93

```
92 Возвращает FieldId
```

<a id="sym-694409"></a>

## FMVVMViewClass_SourceCondition::GetConditionKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 96 · function

```
FMVVMViewClass_ConditionKey FMVVMViewClass_SourceCondition::GetConditionKey() const
```

AST · строки 96–99

```
98 Возвращает ConditionKey
```

<a id="sym-694410"></a>

## FMVVMViewClass_Binding::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 122 · function

```
const FMVVMVCompiledBinding & FMVVMViewClass_Binding::GetBinding() const
```

Границы Ctags · строки 122–125

```
124 Возвращает Binding
```

<a id="sym-694411"></a>

## FMVVMViewClass_Binding::IsShared

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 128 · function

```
bool FMVVMViewClass_Binding::IsShared() const
```

AST · строки 128–131

```
130 Возвращает (Flags & (uint8)EFlags::Shared) != 0
```

<a id="sym-694412"></a>

## FMVVMViewClass_Binding::IsOneWay

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 134 · function

```
bool FMVVMViewClass_Binding::IsOneWay() const
```

AST · строки 134–137

```
136 Возвращает (Flags & (uint8)EFlags::OneWay) != 0
```

<a id="sym-694413"></a>

## FMVVMViewClass_Binding::GetSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 144 · function

```
uint64 FMVVMViewClass_Binding::GetSources() const
```

AST · строки 144–147

```
146 Возвращает SourceBitField
```

<a id="sym-694414"></a>

## FMVVMViewClass_Binding::GetExecuteMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 150 · prototype

```
EMVVMExecutionMode FMVVMViewClass_Binding::GetExecuteMode() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694004)

Комментарий исходника

```
How/when the binding should be executed.
```

<a id="sym-694415"></a>

## FMVVMViewClass_Binding::GetEditorId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 154 · function

```
FGuid FMVVMViewClass_Binding::GetEditorId() const
```

AST · строки 154–157

```
156 Возвращает EditorId
```

<a id="sym-694416"></a>

## FMVVMViewClass_Binding::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 169 · prototype

```
FToStringArgs FMVVMViewClass_Binding::FToStringArgs::Short()
```

[Разбор связанной реализации](symbols-0695.md#sym-694006)

<a id="sym-694417"></a>

## FMVVMViewClass_Binding::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 170 · prototype

```
FToStringArgs FMVVMViewClass_Binding::FToStringArgs::All()
```

[Разбор связанной реализации](symbols-0695.md#sym-694007)

<a id="sym-694418"></a>

## FMVVMViewClass_Binding::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 174 · prototype

```
FString FMVVMViewClass_Binding::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694008)

Комментарий исходника

```
@return a human readable version of the source that can be use for debugging purposes.
```

<a id="sym-694419"></a>

## FMVVMViewClass_EvaluateSource::GetFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 220 · function

```
FFieldNotificationId FMVVMViewClass_EvaluateSource::GetFieldId() const
```

AST · строки 220–223

```
222 Возвращает ParentFieldId
```

<a id="sym-694420"></a>

## FMVVMViewClass_EvaluateSource::GetParentSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 226 · function

```
FMVVMViewClass_SourceKey FMVVMViewClass_EvaluateSource::GetParentSource() const
```

AST · строки 226–229

```
228 Возвращает ParentSource
```

<a id="sym-694421"></a>

## FMVVMViewClass_EvaluateSource::GetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 232 · function

```
FMVVMViewClass_SourceKey FMVVMViewClass_EvaluateSource::GetSource() const
```

AST · строки 232–235

```
234 Возвращает ToEvaluate
```

<a id="sym-694422"></a>

## FMVVMViewClass_EvaluateSource::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 242 · prototype

```
FToStringArgs FMVVMViewClass_EvaluateSource::FToStringArgs::Short()
```

[Разбор связанной реализации](symbols-0695.md#sym-694011)

<a id="sym-694423"></a>

## FMVVMViewClass_EvaluateSource::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 243 · prototype

```
FToStringArgs FMVVMViewClass_EvaluateSource::FToStringArgs::All()
```

[Разбор связанной реализации](symbols-0695.md#sym-694012)

<a id="sym-694424"></a>

## FMVVMViewClass_EvaluateSource::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 247 · prototype

```
FString FMVVMViewClass_EvaluateSource::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694013)

Комментарий исходника

```
@return a human readable version of the source that can be use for debugging purposes.
```

<a id="sym-694425"></a>

## FMVVMViewClass_Source::GetOrCreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 274 · prototype

```
UObject * FMVVMViewClass_Source::GetOrCreateInstance(const UMVVMViewClass * ViewClass,UMVVMView * View,UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693994)

Комментарий исходника

```
Get or create the instance used to register the bindings.
```

<a id="sym-694426"></a>

## FMVVMViewClass_Source::ReleaseInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 277 · prototype

```
void FMVVMViewClass_Source::ReleaseInstance(UObject * ViewModel,const UMVVMView * View) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693996)

Комментарий исходника

```
The source is not needed anymore.
```

<a id="sym-694427"></a>

## FMVVMViewClass_Source::GetGlobalCollectionViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 280 · prototype

```
TScriptInterface<INotifyFieldValueChanged> FMVVMViewClass_Source::GetGlobalCollectionViewModel(UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693997)

Комментарий исходника

```
Returns the viewmodel inside the global viewmodel collection.
```

<a id="sym-694428"></a>

## FMVVMViewClass_Source::GetParentSupplyingSourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 297 · prototype

```
FParentSourceInfo FMVVMViewClass_Source::GetParentSupplyingSourceClass(UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-0694.md#sym-693998)

Комментарий исходника

```
Get the parent vm view that has a matching vm class source
```

<a id="sym-694429"></a>

## FMVVMViewClass_Source::GetSourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 300 · function

```
UClass * FMVVMViewClass_Source::GetSourceClass() const
```

Возвращает результат ExpectedSourceType.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает ExpectedSourceType.Get()
```

<a id="sym-694430"></a>

## FMVVMViewClass_Source::IsUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 306 · function

```
bool FMVVMViewClass_Source::IsUserWidget() const
```

AST · строки 306–309

```
308 Возвращает (Flags & (uint16)EFlags::SelfReference) != 0
```

<a id="sym-694431"></a>

## FMVVMViewClass_Source::IsViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 312 · function

```
bool FMVVMViewClass_Source::IsViewModel() const
```

AST · строки 312–315

```
314 Возвращает (Flags & (uint16)EFlags::IsViewModel) != 0
```

<a id="sym-694432"></a>

## FMVVMViewClass_Source::IsUserWidgetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 321 · function

```
bool FMVVMViewClass_Source::IsUserWidgetProperty() const
```

AST · строки 321–324

```
323 Возвращает (Flags & (uint16)EFlags::IsUserWidgetProperty) != 0
```

<a id="sym-694433"></a>

## FMVVMViewClass_Source::RequireSettingUserWidgetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 327 · function

```
bool FMVVMViewClass_Source::RequireSettingUserWidgetProperty() const
```

AST · строки 327–330

```
329 Возвращает (Flags & (uint16)EFlags::SetUserWidgetProperty) != 0
```

<a id="sym-694434"></a>

## FMVVMViewClass_Source::CanBeSet

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 333 · function

```
bool FMVVMViewClass_Source::CanBeSet() const
```

AST · строки 333–336

```
335 Возвращает (Flags & (uint16)EFlags::CanBeSet) != 0
```

<a id="sym-694435"></a>

## FMVVMViewClass_Source::CanBeEvaluated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 339 · function

```
bool FMVVMViewClass_Source::CanBeEvaluated() const
```

AST · строки 339–342

```
341 Возвращает (Flags & (uint16)EFlags::CanBeEvaluated) != 0
```

<a id="sym-694436"></a>

## FMVVMViewClass_Source::HasEvaluateBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 345 · function

```
bool FMVVMViewClass_Source::HasEvaluateBindings() const
```

AST · строки 345–348

```
347 Возвращает (Flags & (uint16)EFlags::HasEvaluatedBindings) != 0
```

<a id="sym-694437"></a>

## FMVVMViewClass_Source::RequireGlobalViewModelCollectionUpdate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 351 · function

```
bool FMVVMViewClass_Source::RequireGlobalViewModelCollectionUpdate() const
```

AST · строки 351–354

```
353 Возвращает (Flags & (uint16)EFlags::GlobalViewModelCollectionUpdate) != 0
```

<a id="sym-694438"></a>

## FMVVMViewClass_Source::AlwaysExecuteBindingsOnSetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 357 · function

```
bool FMVVMViewClass_Source::AlwaysExecuteBindingsOnSetSource() const
```

AST · строки 357–360

```
359 Возвращает (Flags & (uint16)EFlags::AlwaysExecuteBindingsOnSetSource) != 0
```

<a id="sym-694439"></a>

## FMVVMViewClass_Source::IsParentContextReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 363 · function

```
bool FMVVMViewClass_Source::IsParentContextReference() const
```

AST · строки 363–366

```
365 Возвращает (Flags & (uint16)EFlags::ParentContextReference) != 0
```

<a id="sym-694440"></a>

## FMVVMViewClass_Source::IsOptional

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 372 · function

```
bool FMVVMViewClass_Source::IsOptional() const
```

AST · строки 372–375

```
374 Возвращает (Flags & (uint16)EFlags::IsOptional) != 0
```

<a id="sym-694441"></a>

## FMVVMViewClass_Source::HasTickBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 378 · function

```
bool FMVVMViewClass_Source::HasTickBindings() const
```

AST · строки 378–381

```
380 Возвращает (Flags & (uint16)EFlags::HasTickBindings) != 0
```

<a id="sym-694442"></a>

## FMVVMViewClass_Source::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 384 · function

```
FName FMVVMViewClass_Source::GetName() const
```

AST · строки 384–387

```
386 Возвращает PropertyName
```

<a id="sym-694443"></a>

## FMVVMViewClass_Source::GetUserWidgetPropertyName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 390 · function

```
FName FMVVMViewClass_Source::GetUserWidgetPropertyName() const
```

AST · строки 390–393

```
392 Возвращает IsUserWidgetProperty() ? PropertyName : FName()
```

<a id="sym-694444"></a>

## FMVVMViewClass_Source::GetFieldIds

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 399 · function

```
const TArrayView<const FMVVMViewClass_FieldId> FMVVMViewClass_Source::GetFieldIds() const
```

AST · строки 399–402

```
401 Возвращает FieldToRegisterTo
```

<a id="sym-694445"></a>

## FMVVMViewClass_Source::GetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 405 · function

```
const TArrayView<const FMVVMViewClass_SourceBinding> FMVVMViewClass_Source::GetBindings() const
```

AST · строки 405–408

```
407 Возвращает Bindings
```

<a id="sym-694446"></a>

## FMVVMViewClass_Source::GetConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 410 · function

```
const TArrayView<const FMVVMViewClass_SourceCondition> FMVVMViewClass_Source::GetConditions() const
```

AST · строки 410–413

```
412 Возвращает Conditions
```

<a id="sym-694447"></a>

## FMVVMViewClass_Source::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 425 · prototype

```
FToStringArgs FMVVMViewClass_Source::FToStringArgs::Short()
```

[Разбор связанной реализации](symbols-0694.md#sym-694000)

<a id="sym-694448"></a>

## FMVVMViewClass_Source::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 426 · prototype

```
FToStringArgs FMVVMViewClass_Source::FToStringArgs::All()
```

[Разбор связанной реализации](symbols-0695.md#sym-694001)

<a id="sym-694449"></a>

## FMVVMViewClass_Source::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 430 · prototype

```
FString FMVVMViewClass_Source::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694002)

Комментарий исходника

```
@return a human readable version of the source that can be use for debugging purposes.
```

<a id="sym-694450"></a>

## FMVVMViewClass_Event::GetMulticastDelegatePath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 511 · function

```
const FMVVMVCompiledFieldPath & FMVVMViewClass_Event::GetMulticastDelegatePath() const
```

Границы Ctags · строки 511–514

```
513 Возвращает FieldPath
```

<a id="sym-694451"></a>

## FMVVMViewClass_Event::GetUserWidgetFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 517 · function

```
const FName FMVVMViewClass_Event::GetUserWidgetFunctionName() const
```

AST · строки 517–520

```
519 Возвращает UserWidgetFunctionName
```

<a id="sym-694452"></a>

## FMVVMViewClass_Event::GetSourceKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 526 · function

```
FMVVMViewClass_SourceKey FMVVMViewClass_Event::GetSourceKey() const
```

AST · строки 526–529

```
528 Возвращает SourceToReevaluate
```

<a id="sym-694453"></a>

## FMVVMViewClass_Event::GetSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 536 · function

```
uint64 FMVVMViewClass_Event::GetSources() const
```

AST · строки 536–539

```
538 Возвращает SourceBitField
```

<a id="sym-694454"></a>

## FMVVMViewClass_Event::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 546 · prototype

```
FToStringArgs FMVVMViewClass_Event::FToStringArgs::Short()
```

[Разбор связанной реализации](symbols-0695.md#sym-694014)

<a id="sym-694455"></a>

## FMVVMViewClass_Event::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 547 · prototype

```
FToStringArgs FMVVMViewClass_Event::FToStringArgs::All()
```

[Разбор связанной реализации](symbols-0695.md#sym-694015)

<a id="sym-694456"></a>

## FMVVMViewClass_Event::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 550 · prototype

```
UE_API FString FMVVMViewClass_Event::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694016)

Комментарий исходника

```
@return a human readable version of the binding that can be use for debugging purposes.
```

<a id="sym-694457"></a>

## FMVVMViewClass_Condition::GetUserWidgetFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 577 · function

```
const FName FMVVMViewClass_Condition::GetUserWidgetFunctionName() const
```

AST · строки 577–580

```
579 Возвращает UserWidgetFunctionName
```

<a id="sym-694458"></a>

## FMVVMViewClass_Condition::GetSourceKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 586 · function

```
FMVVMViewClass_SourceKey FMVVMViewClass_Condition::GetSourceKey() const
```

AST · строки 586–589

```
588 Возвращает SourceToReevaluate
```

<a id="sym-694459"></a>

## FMVVMViewClass_Condition::GetSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 596 · function

```
uint64 FMVVMViewClass_Condition::GetSources() const
```

AST · строки 596–599

```
598 Возвращает SourceBitField
```

<a id="sym-694460"></a>

## FMVVMViewClass_Condition::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 606 · prototype

```
FToStringArgs FMVVMViewClass_Condition::FToStringArgs::Short()
```

Реализация для этой записи пока не установлена.

<a id="sym-694461"></a>

## FMVVMViewClass_Condition::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 607 · prototype

```
FToStringArgs FMVVMViewClass_Condition::FToStringArgs::All()
```

Реализация для этой записи пока не установлена.

<a id="sym-694462"></a>

## FMVVMViewClass_Condition::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 610 · prototype

```
UE_API FString FMVVMViewClass_Condition::ToString(const UMVVMViewClass * ViewClass,FToStringArgs Args) const
```

Комментарий исходника

```
@return a human readable version of the binding that can be use for debugging purposes.
```

<a id="sym-694463"></a>

## UMVVMViewClass::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 636 · prototype

```
UE_API void UMVVMViewClass::Initialize(UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-0695.md#sym-694017)

Комментарий исходника

```
~ Begin UWidgetBlueprintGeneratedClassExtension
```

<a id="sym-694464"></a>

## UMVVMViewClass::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 637 · prototype

```
UE_API void UMVVMViewClass::Construct(UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-0695.md#sym-694018)

<a id="sym-694465"></a>

## UMVVMViewClass::Destruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 638 · prototype

```
UE_API void UMVVMViewClass::Destruct(UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-0695.md#sym-694019)

<a id="sym-694466"></a>

## UMVVMViewClass::BeginDestroy

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 640 · prototype

```
UE_API void UMVVMViewClass::BeginDestroy()
```

[Разбор связанной реализации](symbols-0695.md#sym-694020)

<a id="sym-694467"></a>

## UMVVMViewClass::DoesInitializeSourcesOnConstruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 646 · function

```
bool UMVVMViewClass::DoesInitializeSourcesOnConstruct() const
```

AST · строки 646–649

```
648 Возвращает bInitializeSourcesOnConstruct
```

<a id="sym-694468"></a>

## UMVVMViewClass::DoesInitializeBindingsOnConstruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 652 · function

```
bool UMVVMViewClass::DoesInitializeBindingsOnConstruct() const
```

AST · строки 652–655

```
654 Возвращает bInitializeBindingsOnConstruct
```

<a id="sym-694469"></a>

## UMVVMViewClass::DoesInitializeEventsOnConstruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 658 · function

```
bool UMVVMViewClass::DoesInitializeEventsOnConstruct() const
```

AST · строки 658–661

```
660 Возвращает bInitializeEventsOnConstruct
```

<a id="sym-694470"></a>

## UMVVMViewClass::DoesListenToViewModelCollectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 664 · function

```
bool UMVVMViewClass::DoesListenToViewModelCollectionChanged() const
```

AST · строки 664–667

```
666 Возвращает bListenToViewModelCollectionChanged
```

<a id="sym-694471"></a>

## UMVVMViewClass::IsCreatedWithoutBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 670 · function

```
bool UMVVMViewClass::IsCreatedWithoutBindings() const
```

AST · строки 670–673

```
672 Возвращает bCreateViewWithoutBindings
```

<a id="sym-694472"></a>

## UMVVMViewClass::GetBindingLibrary

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 676 · function

```
const FMVVMCompiledBindingLibrary & UMVVMViewClass::GetBindingLibrary() const
```

Границы Ctags · строки 676–682

```
678 Ветка препроцессора — #if WITH_EDITOR
679   Вызывает ReloadIfDirty()
681 Возвращает BindingLibrary
```

<a id="sym-694473"></a>

## UMVVMViewClass::GetOptionalSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 685 · function

```
uint64 UMVVMViewClass::GetOptionalSources() const
```

AST · строки 685–688

```
687 Возвращает OptionalSources
```

<a id="sym-694474"></a>

## UMVVMViewClass::GetSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 691 · function

```
const TArrayView<const FMVVMViewClass_Source> UMVVMViewClass::GetSources() const
```

Возвращает результат MakeArrayView с аргументами Sources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает MakeArrayView(Sources)
```

<a id="sym-694475"></a>

## UMVVMViewClass::GetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 697 · function

```
const FMVVMViewClass_Source & UMVVMViewClass::GetSource(FMVVMViewClass_SourceKey Key) const
```

Границы Ctags · строки 697–701

```
699 Вызывает check(Sources.IsValidIndex(Key.GetIndex()))
700 Возвращает Sources[Key.GetIndex()]
```

<a id="sym-694476"></a>

## UMVVMViewClass::GetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 704 · function

```
const TArrayView<const FMVVMViewClass_Binding> UMVVMViewClass::GetBindings() const
```

AST · строки 704–707

```
706 Возвращает Bindings
```

<a id="sym-694477"></a>

## UMVVMViewClass::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 710 · function

```
const FMVVMViewClass_Binding & UMVVMViewClass::GetBinding(FMVVMViewClass_BindingKey Key) const
```

Границы Ctags · строки 710–714

```
712 Вызывает check(Bindings.IsValidIndex(Key.GetIndex()))
713 Возвращает Bindings[Key.GetIndex()]
```

<a id="sym-694478"></a>

## UMVVMViewClass::GetEvaluateSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 717 · function

```
const TArrayView<const FMVVMViewClass_EvaluateSource> UMVVMViewClass::GetEvaluateSources() const
```

AST · строки 717–720

```
719 Возвращает EvaluateSources
```

<a id="sym-694479"></a>

## UMVVMViewClass::GetEvaluateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 723 · function

```
const FMVVMViewClass_EvaluateSource & UMVVMViewClass::GetEvaluateSource(FMVVMViewClass_EvaluateBindingKey Key) const
```

Границы Ctags · строки 723–727

```
725 Вызывает check(EvaluateSources.IsValidIndex(Key.GetIndex()))
726 Возвращает EvaluateSources[Key.GetIndex()]
```

<a id="sym-694480"></a>

## UMVVMViewClass::GetEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 730 · function

```
const TArrayView<const FMVVMViewClass_Event> UMVVMViewClass::GetEvents() const
```

AST · строки 730–733

```
732 Возвращает Events
```

<a id="sym-694481"></a>

## UMVVMViewClass::GetEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 736 · function

```
const FMVVMViewClass_Event & UMVVMViewClass::GetEvent(FMVVMViewClass_EventKey Key) const
```

Границы Ctags · строки 736–740

```
738 Вызывает check(Events.IsValidIndex(Key.GetIndex()))
739 Возвращает Events[Key.GetIndex()]
```

<a id="sym-694482"></a>

## UMVVMViewClass::GetConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 743 · function

```
const TArrayView<const FMVVMViewClass_Condition> UMVVMViewClass::GetConditions() const
```

AST · строки 743–746

```
745 Возвращает Conditions
```

<a id="sym-694483"></a>

## UMVVMViewClass::GetCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 749 · function

```
const FMVVMViewClass_Condition & UMVVMViewClass::GetCondition(FMVVMViewClass_ConditionKey Key) const
```

Границы Ctags · строки 749–753

```
751 Вызывает check(Conditions.IsValidIndex(Key.GetIndex()))
752 Возвращает Conditions[Key.GetIndex()]
```

<a id="sym-694484"></a>

## UMVVMViewClass::GetViewClassExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 756 · function

```
const TArrayView<const TObjectPtr<UMVVMViewClassExtension>> UMVVMViewClass::GetViewClassExtensions() const
```

AST · строки 756–759

```
758 Возвращает ViewClassExtensions
```

<a id="sym-694485"></a>

## UMVVMViewClass::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 769 · prototype

```
FToStringArgs UMVVMViewClass::FToStringArgs::Short()
```

[Разбор связанной реализации](symbols-0695.md#sym-694023)

<a id="sym-694486"></a>

## UMVVMViewClass::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 770 · prototype

```
FToStringArgs UMVVMViewClass::FToStringArgs::All()
```

[Разбор связанной реализации](symbols-0695.md#sym-694024)

<a id="sym-694487"></a>

## UMVVMViewClass::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 772 · prototype

```
UE_API FString UMVVMViewClass::ToString(FToStringArgs SourceArgs) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694025)

<a id="sym-694488"></a>

## UMVVMViewClass::HandleBlueprintCompiled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 777 · prototype

```
UE_API void UMVVMViewClass::HandleBlueprintCompiled()
```

[Разбор связанной реализации](symbols-0695.md#sym-694021)

<a id="sym-694489"></a>

## UMVVMViewClass::ReloadIfDirty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewClass.h, строка 778 · prototype

```
UE_API void UMVVMViewClass::ReloadIfDirty() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694022)

<a id="sym-694490"></a>

## FMVVMVCompiledFieldId::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 26 · function

```
bool FMVVMVCompiledFieldId::IsValid() const
```

Результат определяет оператор >= для левого операнда FieldIdIndex и правого операнда 0.

AST · строки 26–29

```
28 Возвращает FieldIdIndex >= 0
```

<a id="sym-694491"></a>

## FMVVMViewClass_SourceCreator::CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 85 · function

```
UObject * FMVVMViewClass_SourceCreator::CreateInstance(const UMVVMViewClass * ViewClass,UMVVMView * View,UUserWidget * UserWidget) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 85–88

```
87 Возвращает nullptr
```

<a id="sym-694492"></a>

## FMVVMViewClass_SourceCreator::DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 90 · function

```
void FMVVMViewClass_SourceCreator::DestroyInstance(const UObject * ViewModel,const UMVVMView * View) const
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-694493"></a>

## FMVVMViewClass_SourceCreator::GetSourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 94 · function

```
UClass * FMVVMViewClass_SourceCreator::GetSourceClass() const
```

Возвращает результат ExpectedSourceType.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает ExpectedSourceType.Get()
```

<a id="sym-694494"></a>

## FMVVMViewClass_SourceCreator::IsSourceAUserWidgetProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 99 · function

```
bool FMVVMViewClass_SourceCreator::IsSourceAUserWidgetProperty() const
```

AST · строки 99–102

```
101 Возвращает (Flags & (uint8)ESourceFlags::IsUserWidgetProperty) != 0
```

<a id="sym-694495"></a>

## FMVVMViewClass_SourceCreator::CanBeSet

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 104 · function

```
bool FMVVMViewClass_SourceCreator::CanBeSet() const
```

AST · строки 104–107

```
106 Возвращает (Flags & (uint8)ESourceFlags::CanBeSet) != 0
```

<a id="sym-694496"></a>

## FMVVMViewClass_SourceCreator::CanBeEvaluated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 109 · function

```
bool FMVVMViewClass_SourceCreator::CanBeEvaluated() const
```

AST · строки 109–112

```
111 Возвращает (Flags & (uint8)ESourceFlags::CanBeEvaluated) != 0
```

<a id="sym-694497"></a>

## FMVVMViewClass_SourceCreator::IsOptional

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 114 · function

```
bool FMVVMViewClass_SourceCreator::IsOptional() const
```

AST · строки 114–117

```
116 Возвращает (Flags & (uint8)ESourceFlags::IsOptional) != 0
```

<a id="sym-694498"></a>

## FMVVMViewClass_SourceCreator::GetSourceName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 119 · function

```
FName FMVVMViewClass_SourceCreator::GetSourceName() const
```

AST · строки 119–122

```
121 Возвращает PropertyName
```

<a id="sym-694499"></a>

## FMVVMViewClass_SourceCreator::GetParentSourceName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 124 · function

```
FName FMVVMViewClass_SourceCreator::GetParentSourceName() const
```

AST · строки 124–127

```
126 Возвращает ParentSourceName
```

<a id="sym-694500"></a>

## FMVVMViewClass_SourceCreator::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 136 · function

```
FToStringArgs FMVVMViewClass_SourceCreator::FToStringArgs::Short()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает FToStringArgs()
```

<a id="sym-694501"></a>

## FMVVMViewClass_SourceCreator::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 137 · function

```
FToStringArgs FMVVMViewClass_SourceCreator::FToStringArgs::All()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает FToStringArgs()
```

<a id="sym-694502"></a>

## FMVVMViewClass_SourceCreator::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 139 · function

```
FString FMVVMViewClass_SourceCreator::ToString(const FMVVMCompiledBindingLibrary & CompiledBindingLibrary,FToStringArgs Args) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает FString()
```

<a id="sym-694503"></a>

## FMVVMViewClass_CompiledBinding::GetSourceFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 180 · function

```
FMVVMVCompiledFieldId FMVVMViewClass_CompiledBinding::GetSourceFieldId() const
```

AST · строки 180–183

```
182 Возвращает FieldId
```

<a id="sym-694504"></a>

## FMVVMViewClass_CompiledBinding::GetSourceName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 185 · function

```
FName FMVVMViewClass_CompiledBinding::GetSourceName() const
```

AST · строки 185–188

```
187 Возвращает SourcePropertyName
```

<a id="sym-694505"></a>

## FMVVMViewClass_CompiledBinding::GetEvaluateSourceCreatorBindingIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 190 · function

```
int32 FMVVMViewClass_CompiledBinding::GetEvaluateSourceCreatorBindingIndex() const
```

AST · строки 190–193

```
192 Возвращает EvaluateSourceCreatorIndex
```

<a id="sym-694506"></a>

## FMVVMViewClass_CompiledBinding::IsSourceUserWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 195 · function

```
bool FMVVMViewClass_CompiledBinding::IsSourceUserWidget() const
```

AST · строки 195–198

```
197 Возвращает (Flags & EBindingFlags::SourceObjectIsSelf) != 0
```

<a id="sym-694507"></a>

## FMVVMViewClass_CompiledBinding::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 200 · function

```
const FMVVMVCompiledBinding & FMVVMViewClass_CompiledBinding::GetBinding() const
```

Границы Ctags · строки 200–203

```
202 Возвращает Binding
```

<a id="sym-694508"></a>

## FMVVMViewClass_CompiledBinding::NeedsExecutionAtInitialization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 205 · function

```
bool FMVVMViewClass_CompiledBinding::NeedsExecutionAtInitialization() const
```

AST · строки 205–208

```
207 Возвращает (Flags & EBindingFlags::ExecuteAtInitialization) != 0
```

<a id="sym-694509"></a>

## FMVVMViewClass_CompiledBinding::IsOneTime

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 210 · function

```
bool FMVVMViewClass_CompiledBinding::IsOneTime() const
```

AST · строки 210–213

```
212 Возвращает (Flags & EBindingFlags::OneTime) != 0
```

<a id="sym-694510"></a>

## FMVVMViewClass_CompiledBinding::IsEnabledByDefault

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 215 · function

```
bool FMVVMViewClass_CompiledBinding::IsEnabledByDefault() const
```

AST · строки 215–218

```
217 Возвращает (Flags & EBindingFlags::EnabledByDefault) != 0
```

<a id="sym-694511"></a>

## FMVVMViewClass_CompiledBinding::IsRegistrationOptional

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 220 · function

```
bool FMVVMViewClass_CompiledBinding::IsRegistrationOptional() const
```

AST · строки 220–223

```
222 Возвращает (Flags & EBindingFlags::ViewModelOptional) != 0
```

<a id="sym-694512"></a>

## FMVVMViewClass_CompiledBinding::IsEvaluateSourceCreatorBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 225 · function

```
bool FMVVMViewClass_CompiledBinding::IsEvaluateSourceCreatorBinding() const
```

Результат определяет оператор != для левого операнда EvaluateSourceCreatorIndex и правого операнда INDEX_NONE.

AST · строки 225–228

```
227 Возвращает EvaluateSourceCreatorIndex != INDEX_NONE
```

<a id="sym-694513"></a>

## FMVVMViewClass_CompiledBinding::IsConversionFunctionComplex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 230 · function

```
bool FMVVMViewClass_CompiledBinding::IsConversionFunctionComplex() const
```

Возвращает результат Binding.HasComplexConversionFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает Binding.HasComplexConversionFunction()
```

<a id="sym-694514"></a>

## FMVVMViewClass_CompiledBinding::GetExecuteMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 235 · function

```
EMVVMExecutionMode FMVVMViewClass_CompiledBinding::GetExecuteMode() const
```

AST · строки 235–238

```
237 Возвращает (Flags & EBindingFlags::OverrideExecuteMode) != 0 ? ExecutionMode : EMVVMExecutionMode::Immediate
```

<a id="sym-694515"></a>

## FMVVMViewClass_CompiledBinding::FToStringArgs::Short

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 249 · function

```
FToStringArgs FMVVMViewClass_CompiledBinding::FToStringArgs::Short()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FToStringArgs()
```

<a id="sym-694516"></a>

## FMVVMViewClass_CompiledBinding::FToStringArgs::All

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 253 · function

```
FToStringArgs FMVVMViewClass_CompiledBinding::FToStringArgs::All()
```

Возвращает результат FToStringArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает FToStringArgs()
```

<a id="sym-694517"></a>

## FMVVMViewClass_CompiledBinding::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 260 · function

```
FString FMVVMViewClass_CompiledBinding::ToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FString()
```

<a id="sym-694518"></a>

## FMVVMViewClass_CompiledBinding::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 264 · function

```
FString FMVVMViewClass_CompiledBinding::ToString(const FMVVMCompiledBindingLibrary & CompiledBindingLibrary,FToStringArgs Args) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FString()
```

<a id="sym-694519"></a>

## FMVVMViewClass_CompiledBinding::GetEditorId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 271 · function

```
FGuid FMVVMViewClass_CompiledBinding::GetEditorId() const
```

AST · строки 271–274

```
273 Возвращает EditorId
```

<a id="sym-694520"></a>

## FMVVMViewClass_CompiledEvent::GetSourceName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 321 · function

```
FName FMVVMViewClass_CompiledEvent::GetSourceName() const
```

AST · строки 321–324

```
323 Возвращает SourceName
```

<a id="sym-694521"></a>

## FMVVMViewClass_CompiledEvent::GetMulticastDelegatePath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 326 · function

```
const FMVVMVCompiledFieldPath & FMVVMViewClass_CompiledEvent::GetMulticastDelegatePath() const
```

Границы Ctags · строки 326–329

```
328 Возвращает FieldPath
```

<a id="sym-694522"></a>

## FMVVMViewClass_CompiledEvent::GetUserWidgetFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 331 · function

```
const FName FMVVMViewClass_CompiledEvent::GetUserWidgetFunctionName() const
```

AST · строки 331–334

```
333 Возвращает FunctionName
```

<a id="sym-694523"></a>

## FMVVMViewClass_CompiledEvent::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewDeprecatedTypes.h, строка 341 · function

```
FString FMVVMViewClass_CompiledEvent::ToString(const FMVVMCompiledBindingLibrary & CompiledBindingLibrary,FToStringArgs Args) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает FString()
```

<a id="sym-694524"></a>

## UMVVMViewModelContextResolver::CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewModelContextResolver.h, строка 25 · function

```
UObject * UMVVMViewModelContextResolver::CreateInstance(const UClass * ExpectedType,const UUserWidget * UserWidget,const UMVVMView * View) const
```

AST · строки 25–28

```
27 Возвращает K2_CreateInstance(ExpectedType, UserWidget).GetObject()
```

<a id="sym-694525"></a>

## UMVVMViewModelContextResolver::K2_CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewModelContextResolver.h, строка 31 · prototype

```
UE_API TScriptInterface<INotifyFieldValueChanged> UMVVMViewModelContextResolver::K2_CreateInstance(const UClass * ExpectedType,const UUserWidget * UserWidget) const
```

Явное объявление · строки 31–31

```
31 Объявляет событие UMVVMViewModelContextResolver::K2_CreateInstance для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-694526"></a>

## UMVVMViewModelContextResolver::DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewModelContextResolver.h, строка 33 · function

```
void UMVVMViewModelContextResolver::DestroyInstance(UObject * ViewModel,const UMVVMView * View) const
```

Передаёт управление K2_DestroyInstance с аргументами ViewModel, View. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает K2_DestroyInstance(ViewModel, View)
```

<a id="sym-694527"></a>

## UMVVMViewModelContextResolver::K2_DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewModelContextResolver.h, строка 39 · prototype

```
UE_API void UMVVMViewModelContextResolver::K2_DestroyInstance(UObject * ViewModel,const UMVVMView * View) const
```

Явное объявление · строки 39–39

```
39 Объявляет событие UMVVMViewModelContextResolver::K2_DestroyInstance для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-694528"></a>

## UMVVMViewModelContextResolver::DoesSupportViewModelClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewModelContextResolver.h, строка 43 · prototype

```
UE_API bool UMVVMViewModelContextResolver::DoesSupportViewModelClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694026)

<a id="sym-694529"></a>

## FMVVMViewClass_FieldId::FMVVMViewClass_FieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 26 · prototype

```
FMVVMViewClass_FieldId::FMVVMViewClass_FieldId()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694530"></a>

## FMVVMViewClass_FieldId::FMVVMViewClass_FieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 27 · function

```
FMVVMViewClass_FieldId::FMVVMViewClass_FieldId(UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 27–31

```
29 Записывает в FieldName значение InFieldId.GetName()
30 Записывает в FieldIndex значение InFieldId.GetIndex()
```

<a id="sym-694531"></a>

## FMVVMViewClass_FieldId::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 33 · function

```
bool FMVVMViewClass_FieldId::IsValid() const
```

AST · строки 33–36

```
35 Возвращает FieldIndex != INDEX_NONE && !FieldName.IsNone()
```

<a id="sym-694532"></a>

## FMVVMViewClass_FieldId::GetFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 38 · function

```
UE::FieldNotification::FFieldId FMVVMViewClass_FieldId::GetFieldId() const
```

Возвращает результат UE::FieldNotification::FFieldId с аргументами FieldName, FieldIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает UE::FieldNotification::FFieldId(FieldName, FieldIndex)
```

<a id="sym-694533"></a>

## FMVVMViewClass_FieldId::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 43 · function

```
FName FMVVMViewClass_FieldId::GetName() const
```

AST · строки 43–46

```
45 Возвращает FieldName
```

<a id="sym-694534"></a>

## FMVVMViewClass_FieldId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 48 · function

```
bool FMVVMViewClass_FieldId::operator ==(const FMVVMViewClass_FieldId & Other) const
```

AST · строки 48–51

```
50 Возвращает FieldName == Other.FieldName && FieldIndex == Other.FieldIndex
```

<a id="sym-694535"></a>

## FMVVMViewClass_SourceKey::FMVVMViewClass_SourceKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 69 · prototype

```
FMVVMViewClass_SourceKey::FMVVMViewClass_SourceKey()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694536"></a>

## FMVVMViewClass_SourceKey::FMVVMViewClass_SourceKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 70 · function

```
FMVVMViewClass_SourceKey::FMVVMViewClass_SourceKey(int32 InIndex)
```

AST · строки 70–72

```
71 Инициализирует — : Index(InIndex)
72 Пустое тело функции.
```

<a id="sym-694537"></a>

## FMVVMViewClass_SourceKey::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 74 · function

```
bool FMVVMViewClass_SourceKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 74–77

```
76 Возвращает Index != INDEX_NONE
```

<a id="sym-694538"></a>

## FMVVMViewClass_SourceKey::GetBit

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 79 · function

```
uint64 FMVVMViewClass_SourceKey::GetBit() const
```

AST · строки 79–83

```
82 Возвращает (uint64)1 << Index
```

<a id="sym-694539"></a>

## FMVVMViewClass_SourceKey::GetIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 85 · function

```
int32 FMVVMViewClass_SourceKey::GetIndex() const
```

AST · строки 85–88

```
87 Возвращает Index
```

<a id="sym-694540"></a>

## FMVVMViewClass_SourceKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 90 · function

```
bool FMVVMViewClass_SourceKey::operator ==(const FMVVMViewClass_SourceKey & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 90–93

```
92 Возвращает Index == Other.Index
```

<a id="sym-694541"></a>

## FMVVMViewClass_BindingKey::FMVVMViewClass_BindingKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 109 · prototype

```
FMVVMViewClass_BindingKey::FMVVMViewClass_BindingKey()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694542"></a>

## FMVVMViewClass_BindingKey::FMVVMViewClass_BindingKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 110 · function

```
FMVVMViewClass_BindingKey::FMVVMViewClass_BindingKey(int32 InIndex)
```

AST · строки 110–112

```
111 Инициализирует — : Index(InIndex)
112 Пустое тело функции.
```

<a id="sym-694543"></a>

## FMVVMViewClass_BindingKey::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 113 · function

```
bool FMVVMViewClass_BindingKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 113–116

```
115 Возвращает Index != INDEX_NONE
```

<a id="sym-694544"></a>

## FMVVMViewClass_BindingKey::GetIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 118 · function

```
int32 FMVVMViewClass_BindingKey::GetIndex() const
```

AST · строки 118–121

```
120 Возвращает Index
```

<a id="sym-694545"></a>

## FMVVMViewClass_BindingKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 123 · function

```
bool FMVVMViewClass_BindingKey::operator ==(const FMVVMViewClass_BindingKey & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 123–126

```
125 Возвращает Index == Other.Index
```

<a id="sym-694546"></a>

## FMVVMViewClass_EvaluateBindingKey::FMVVMViewClass_EvaluateBindingKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 144 · prototype

```
FMVVMViewClass_EvaluateBindingKey::FMVVMViewClass_EvaluateBindingKey()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694547"></a>

## FMVVMViewClass_EvaluateBindingKey::FMVVMViewClass_EvaluateBindingKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 145 · function

```
FMVVMViewClass_EvaluateBindingKey::FMVVMViewClass_EvaluateBindingKey(int32 InIndex)
```

AST · строки 145–147

```
146 Инициализирует — : Index(InIndex)
147 Пустое тело функции.
```

<a id="sym-694548"></a>

## FMVVMViewClass_EvaluateBindingKey::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 148 · function

```
bool FMVVMViewClass_EvaluateBindingKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 148–151

```
150 Возвращает Index != INDEX_NONE
```

<a id="sym-694549"></a>

## FMVVMViewClass_EvaluateBindingKey::GetIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 153 · function

```
int32 FMVVMViewClass_EvaluateBindingKey::GetIndex() const
```

AST · строки 153–156

```
155 Возвращает Index
```

<a id="sym-694550"></a>

## FMVVMViewClass_EvaluateBindingKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 158 · function

```
bool FMVVMViewClass_EvaluateBindingKey::operator ==(const FMVVMViewClass_EvaluateBindingKey & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 158–161

```
160 Возвращает Index == Other.Index
```

<a id="sym-694551"></a>

## FMVVMViewClass_EventKey::FMVVMViewClass_EventKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 179 · prototype

```
FMVVMViewClass_EventKey::FMVVMViewClass_EventKey()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694552"></a>

## FMVVMViewClass_EventKey::FMVVMViewClass_EventKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 180 · function

```
FMVVMViewClass_EventKey::FMVVMViewClass_EventKey(int32 InIndex)
```

AST · строки 180–182

```
181 Инициализирует — : Index(InIndex)
182 Пустое тело функции.
```

<a id="sym-694553"></a>

## FMVVMViewClass_EventKey::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 183 · function

```
bool FMVVMViewClass_EventKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 183–186

```
185 Возвращает Index != INDEX_NONE
```

<a id="sym-694554"></a>

## FMVVMViewClass_EventKey::GetIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 188 · function

```
int32 FMVVMViewClass_EventKey::GetIndex() const
```

AST · строки 188–191

```
190 Возвращает Index
```

<a id="sym-694555"></a>

## FMVVMViewClass_EventKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 193 · function

```
bool FMVVMViewClass_EventKey::operator ==(const FMVVMViewClass_EventKey & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 193–196

```
195 Возвращает Index == Other.Index
```

<a id="sym-694556"></a>

## FMVVMViewClass_ConditionKey::FMVVMViewClass_ConditionKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 214 · prototype

```
FMVVMViewClass_ConditionKey::FMVVMViewClass_ConditionKey()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694557"></a>

## FMVVMViewClass_ConditionKey::FMVVMViewClass_ConditionKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 215 · function

```
FMVVMViewClass_ConditionKey::FMVVMViewClass_ConditionKey(int32 InIndex)
```

AST · строки 215–217

```
216 Инициализирует — : Index(InIndex)
217 Пустое тело функции.
```

<a id="sym-694558"></a>

## FMVVMViewClass_ConditionKey::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 218 · function

```
bool FMVVMViewClass_ConditionKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 218–221

```
220 Возвращает Index != INDEX_NONE
```

<a id="sym-694559"></a>

## FMVVMViewClass_ConditionKey::GetIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 223 · function

```
int32 FMVVMViewClass_ConditionKey::GetIndex() const
```

AST · строки 223–226

```
225 Возвращает Index
```

<a id="sym-694560"></a>

## FMVVMViewClass_ConditionKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 228 · function

```
bool FMVVMViewClass_ConditionKey::operator ==(const FMVVMViewClass_ConditionKey & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 228–231

```
230 Возвращает Index == Other.Index
```

<a id="sym-694561"></a>

## FMVVMView_SourceKey::FMVVMView_SourceKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 248 · prototype

```
FMVVMView_SourceKey::FMVVMView_SourceKey()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-694562"></a>

## FMVVMView_SourceKey::FMVVMView_SourceKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 249 · function

```
FMVVMView_SourceKey::FMVVMView_SourceKey(int32 InIndex)
```

AST · строки 249–251

```
250 Инициализирует — : Index(InIndex)
251 Пустое тело функции.
```

<a id="sym-694563"></a>

## FMVVMView_SourceKey::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 253 · function

```
bool FMVVMView_SourceKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 253–256

```
255 Возвращает Index != INDEX_NONE
```

<a id="sym-694564"></a>

## FMVVMView_SourceKey::GetIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 258 · function

```
int32 FMVVMView_SourceKey::GetIndex() const
```

AST · строки 258–261

```
260 Возвращает Index
```

<a id="sym-694565"></a>

## FMVVMView_SourceKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/View/MVVMViewTypes.h, строка 263 · function

```
bool FMVVMView_SourceKey::operator ==(const FMVVMView_SourceKey & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 263–266

```
265 Возвращает Index == Other.Index
```

<a id="sym-694566"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 19 · prototype

```
UE_API FDelegateHandle UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate(UObject * Owner,UE::FieldNotification::FFieldId InFieldId,INotifyFieldValueChanged::FFieldValueChangedDelegate InNewDelegate)
```

[Разбор связанной реализации](symbols-0695.md#sym-694029)

<a id="sym-694567"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 20 · prototype

```
UE_API void UE::MVVM::FMVVMFieldNotificationDelegates::AddFieldValueChangedDelegate(UObject * Owner,UE::FieldNotification::FFieldId FieldId,const FFieldValueChangedDynamicDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0695.md#sym-694030)

<a id="sym-694568"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 21 · prototype

```
UE_API bool UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate(UObject * Owner,UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0695.md#sym-694031)

<a id="sym-694569"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 22 · prototype

```
UE_API bool UE::MVVM::FMVVMFieldNotificationDelegates::RemoveFieldValueChangedDelegate(UObject * Owner,UE::FieldNotification::FFieldId FieldId,const FFieldValueChangedDynamicDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0695.md#sym-694032)

<a id="sym-694570"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 23 · prototype

```
UE_API int32 UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates(UObject * Owner,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0695.md#sym-694033)

<a id="sym-694571"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 24 · prototype

```
UE_API int32 UE::MVVM::FMVVMFieldNotificationDelegates::RemoveAllFieldValueChangedDelegates(UObject * Owner,UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0695.md#sym-694034)

<a id="sym-694572"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 25 · prototype

```
UE_API void UE::MVVM::FMVVMFieldNotificationDelegates::BroadcastFieldValueChanged(UObject * Owner,UE::FieldNotification::FFieldId InFieldId)
```

[Разбор связанной реализации](symbols-0695.md#sym-694035)

<a id="sym-694573"></a>

## UE::MVVM::FMVVMFieldNotificationDelegates::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMFieldNotificationDelegates.h, строка 26 · prototype

```
UE_API TArray<UE::FieldNotification::FFieldMulticastDelegate::FDelegateView> UE::MVVM::FMVVMFieldNotificationDelegates::GetView() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694036)

<a id="sym-694574"></a>

## UMVVMInstancedViewModelGeneratedClass::Link

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 21 · prototype

```
UE_API void UMVVMInstancedViewModelGeneratedClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-0695.md#sym-694041)

<a id="sym-694575"></a>

## UMVVMInstancedViewModelGeneratedClass::GetAuthoritativeClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 24 · prototype

```
UE_API UClass * UMVVMInstancedViewModelGeneratedClass::GetAuthoritativeClass()
```

[Разбор связанной реализации](symbols-0695.md#sym-694037)

<a id="sym-694576"></a>

## UMVVMInstancedViewModelGeneratedClass::PurgeClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 25 · prototype

```
UE_API void UMVVMInstancedViewModelGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-0695.md#sym-694038)

<a id="sym-694577"></a>

## UMVVMInstancedViewModelGeneratedClass::AddNativeRepNotifyFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 26 · prototype

```
UE_API void UMVVMInstancedViewModelGeneratedClass::AddNativeRepNotifyFunction(UFunction * Function,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0695.md#sym-694039)

<a id="sym-694578"></a>

## UMVVMInstancedViewModelGeneratedClass::PurgeNativeRepNotifyFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 27 · prototype

```
UE_API void UMVVMInstancedViewModelGeneratedClass::PurgeNativeRepNotifyFunctions()
```

[Разбор связанной реализации](symbols-0695.md#sym-694040)

<a id="sym-694579"></a>

## UMVVMInstancedViewModelGeneratedClass::DECLARE_FUNCTION

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 31 · prototype

```
UE_API UMVVMInstancedViewModelGeneratedClass::DECLARE_FUNCTION(K2_CallNativeOnRep)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-694580"></a>

## UMVVMInstancedViewModelGeneratedClass::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 33 · prototype

```
UE_API void UMVVMInstancedViewModelGeneratedClass::BroadcastFieldValueChanged(UObject * Object,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0695.md#sym-694045)

<a id="sym-694581"></a>

## UMVVMInstancedViewModelGeneratedClass::OnPropertyReplicated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/Public/ViewModel/MVVMInstancedViewModelGeneratedClass.h, строка 34 · prototype

```
UE_API void UMVVMInstancedViewModelGeneratedClass::OnPropertyReplicated(UObject * Object,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0695.md#sym-694046)

<a id="sym-694582"></a>

## UE::MVVM::Private::FAssetSearchIndexer::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/MVVMAssetSearchIndexer.h, строка 29 · function

```
FString UE::MVVM::Private::FAssetSearchIndexer::GetName() const
```

Возвращает результат TEXT с аргументами "MVVM". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("MVVM")
```

<a id="sym-694583"></a>

## UE::MVVM::Private::FAssetSearchIndexer::GetVersion

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/MVVMAssetSearchIndexer.h, строка 34 · function

```
int32 UE::MVVM::Private::FAssetSearchIndexer::GetVersion() const
```

AST · строки 34–37

```
36 Возвращает (int32)EIndexerVersion::LatestVersion
```

<a id="sym-694584"></a>

## UE::MVVM::Private::FAssetSearchIndexer::IndexAsset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/MVVMAssetSearchIndexer.h, строка 39 · function

```
void UE::MVVM::Private::FAssetSearchIndexer::IndexAsset(const UObject * InAssetObject,FSearchSerializer & Serializer) const
```

AST · строки 39–52

```
41 Объявляет — const UMVVMWidgetBlueprintExtension_View* AssetObject = CastChecked<UMVVMWidgetBlueprintExtension_View>(InAssetObject);
43 Если (const UMVVMBlueprintView* View = AssetObject->GetBlueprintView())
45   Вызывает Serializer.BeginIndexingObject(View, TEXT("$self"))
46   Вызывает FIndexerUtilities::IterateIndexableProperties(View, [&Serializer](const FProperty* Property, const FString& Value) { Serializer.IndexProperty(Property, Value); UE_LOGF(LogTemp, Warning, "--%ls [Serialized]", *Property->GetName()); })
50   Вызывает Serializer.EndIndexingObject()
```

<a id="sym-694585"></a>

## UE::MVVM::Private::FAssetSearchIndexer::IndexAsset::__anon9da6bc780102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/MVVMAssetSearchIndexer.h, строка 46 · function

```
UE::MVVM::Private::FAssetSearchIndexer::IndexAsset::__anon9da6bc780102(const FProperty* Property, const FString& Value)
```

Лямбда AST · строки 46–49

```
46 Захват лямбды — [&Serializer]
47 Вызывает Serializer.IndexProperty(Property, Value)
48 Вызывает UE_LOGF(LogTemp, Warning, "--%ls [Serialized]", *Property->GetName())
```

<a id="sym-694586"></a>

## FMVVMAssetSearchModule::StartupModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/ModelViewViewModelAssetSearchModule.cpp, строка 17 · function

```
void FMVVMAssetSearchModule::StartupModule()
```

AST · строки 17–27

```
19 Если (IAssetSearchModule* Ptr = FModuleManager::GetModulePtr<IAssetSearchModule>(ModuleName))
21   Вызывает RegisterAssetIndexer()
23 Иначе
25   Записывает в ModuleChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FMVVMAssetSearchModule::HandleModulesChanged)
```

<a id="sym-694587"></a>

## FMVVMAssetSearchModule::ShutdownModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/ModelViewViewModelAssetSearchModule.cpp, строка 29 · function

```
void FMVVMAssetSearchModule::ShutdownModule()
```

AST · строки 29–36

```
31 Если (ModuleChangedHandle.IsValid())
33   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
34   Вызывает ModuleChangedHandle.Reset()
```

<a id="sym-694588"></a>

## FMVVMAssetSearchModule::HandleModulesChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/ModelViewViewModelAssetSearchModule.cpp, строка 39 · function

```
void FMVVMAssetSearchModule::HandleModulesChanged(FName InModuleName,EModuleChangeReason InReason)
```

AST · строки 39–46

```
41 Если (InModuleName == ModuleName && InReason == EModuleChangeReason::ModuleLoaded)
43   Вызывает RegisterAssetIndexer()
44   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
```

<a id="sym-694589"></a>

## FMVVMAssetSearchModule::RegisterAssetIndexer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/ModelViewViewModelAssetSearchModule.cpp, строка 48 · function

```
void FMVVMAssetSearchModule::RegisterAssetIndexer()
```

AST · строки 48–51

```
50 Вызывает IAssetSearchModule::Get().RegisterAssetIndexer(UMVVMWidgetBlueprintExtension_View::StaticClass(), MakeUnique<UE::MVVM::Private::FAssetSearchIndexer>())
```

<a id="sym-694590"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/Private/ModelViewViewModelAssetSearchModule.cpp, строка 59 · prototype

```
IMPLEMENT_MODULE(FMVVMAssetSearchModule,ModelViewViewModelAssetSearch)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-694591"></a>

## UE::MVVM::Private::FRawField::IsSameField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 41 · function

```
bool UE::MVVM::Private::FRawField::IsSameField(const FRawField & Other) const
```

Результат определяет оператор == для левого операнда Field и правого операнда Other.Field.

AST · строки 41–44

```
43 Возвращает Field == Other.Field
```

<a id="sym-694592"></a>

## UE::MVVM::Private::FRawFieldPath::IsSameFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 59 · function

```
bool UE::MVVM::Private::FRawFieldPath::IsSameFieldPath(const FRawFieldPath & Other) const
```

Результат определяет оператор == для левого операнда Other.RawFieldIndexes и правого операнда RawFieldIndexes.

AST · строки 59–62

```
61 Возвращает Other.RawFieldIndexes == RawFieldIndexes
```

<a id="sym-694593"></a>

## UE::MVVM::Private::FRawBinding::IsSameBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 79 · function

```
bool UE::MVVM::Private::FRawBinding::IsSameBinding(const FRawBinding & Binding) const
```

AST · строки 79–84

```
81 Возвращает Binding.SourcePathHandle == SourcePathHandle && Binding.DestinationPathHandle == DestinationPathHandle && Binding.ConversionFunctionPathHandle == ConversionFunctionPathHandle
```

<a id="sym-694594"></a>

## UE::MVVM::Private::FCompiledBindingLibraryCompilerImpl::FCompiledBindingLibraryCompilerImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 91 · function

```
UE::MVVM::Private::FCompiledBindingLibraryCompilerImpl::FCompiledBindingLibraryCompilerImpl(const UBlueprint * Context)
```

AST · строки 91–93

```
92 Инициализирует — : BlueprintContext(Context)
93 Пустое тело функции.
```

<a id="sym-694595"></a>

## UE::MVVM::Private::FCompiledBindingLibraryCompilerImpl::AddUniqueField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 104 · function

```
int32 UE::MVVM::Private::FCompiledBindingLibraryCompilerImpl::AddUniqueField(FMVVMConstFieldVariant InFieldVariant)
```

AST · строки 104–123

```
106 Объявляет — int32 FoundFieldPath = Fields.IndexOfByPredicate([InFieldVariant](const Private::FRawField& Other) { return Other.Field == InFieldVariant; });
110 Если (FoundFieldPath == INDEX_NONE)
112   Объявляет — FRawField RawField;
113   Записывает в RawField.Field значение InFieldVariant
114   Вызывает check(!InFieldVariant.IsEmpty())
115   Объявляет — const FProperty* FieldProperty = InFieldVariant.IsProperty() ? InFieldVariant.GetProperty() : BindingHelper::GetReturnProperty(InFieldVariant.GetFunction());
117   Записывает в RawField.bPropertyIsObjectProperty значение CastField<FObjectPropertyBase>(FieldProperty) != nullptr
118   Записывает в RawField.bPropertyIsStructProperty значение CastField<FStructProperty>(FieldProperty) != nullptr
120   Записывает в FoundFieldPath значение Fields.Add(RawField)
122 Возвращает FoundFieldPath
```

<a id="sym-694596"></a>

## UE::MVVM::Private::FCompiledBindingLibraryCompilerImpl::AddUniqueField::__anona9412d820102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 107 · function

```
UE::MVVM::Private::FCompiledBindingLibraryCompilerImpl::AddUniqueField::__anona9412d820102(const Private::FRawField& Other)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [InFieldVariant]
108 Возвращает Other.Field == InFieldVariant
```

<a id="sym-694597"></a>

## UE::MVVM::Private::GetSavedGeneratedStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 150 · function

```
const UStruct * UE::MVVM::Private::GetSavedGeneratedStruct(FMVVMConstFieldVariant Field)
```

AST · строки 150–167

```
152 Объявляет — const UStruct* Result = Field.GetOwner();
153 Объявляет — const UClass* Class = Cast<UClass>(Result);
154 Если (!Class || Class->HasAnyClassFlags(CLASS_Native) || Class->bCooked || !Field.IsValid())
156   Возвращает Result
159 Объявляет — const UBlueprint* Blueprint = Cast<const UBlueprint>(Class->ClassGeneratedBy);
160 Если (!Blueprint)
162   Возвращает Result
165 Вызывает ensure(Blueprint->GeneratedClass)
166 Возвращает Blueprint->GeneratedClass
```

<a id="sym-694598"></a>

## UE::MVVM::Private::GetSavedGeneratedStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 170 · function

```
const UClass * UE::MVVM::Private::GetSavedGeneratedStruct(const UClass * Class)
```

AST · строки 170–185

```
172 Если (!Class || Class->HasAnyClassFlags(CLASS_Native) || Class->bCooked)
174   Возвращает Class
177 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy);
178 Если (!Blueprint)
180   Возвращает Class
183 Вызывает ensure(Blueprint->GeneratedClass)
184 Возвращает Blueprint->GeneratedClass
```

<a id="sym-694599"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FCompileResult::FCompileResult

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 202 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::FCompileResult::FCompileResult(FGuid LibraryId)
```

Границы Ctags · строки 202–206

```
204 Пустое тело функции.
```

<a id="sym-694600"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FCompiledBindingLibraryCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 211 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::FCompiledBindingLibraryCompiler(UBlueprint * GeneratingFor)
```

AST · строки 211–215

```
212 Инициализирует — : Impl(MakePimpl<Private::FCompiledBindingLibraryCompilerImpl>(GeneratingFor))
213 Пустое тело функции.
```

<a id="sym-694601"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 217 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldIdHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldId(const UClass * InSourceClass,FName FieldId)
```

AST · строки 217–262

```
219 Записывает в Impl->bCompiled значение false
221 Объявляет — const UClass* SourceClass = FBlueprintEditorUtils::GetMostUpToDateClass(InSourceClass);
223 Если (FieldId.IsNone())
225   Возвращает MakeError(LOCTEXT("FieldNotDefined", "The Field does not have the specifier FieldNotify or cannot be used as a binding source. You may want to use the 'One Time' binding mode or make sure it is readable."))
228 Если (!SourceClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
230   Возвращает MakeError(FText::Format(LOCTEXT("ClassDoesNotImplementInterface", "'{0}' doesn't implement the NotifyFieldValueChanged interface.") , SourceClass->GetDisplayNameText()))
234 Объявляет — const TScriptInterface<INotifyFieldValueChanged> ScriptObject = SourceClass->GetDefaultObject();
235 Если (ensure(ScriptObject.GetInterface()))
237   Объявляет — UE::FieldNotification::FFieldId FoundFieldId = ScriptObject->GetFieldNotificationDescriptor().GetField(SourceClass, FieldId);
238   Если (!FoundFieldId.IsValid())
240     Возвращает MakeError(FText::Format(LOCTEXT("FieldNotifyNotSupported", "The FieldNotify '{0}' is not supported by '{1}'.") , FText::FromName(FieldId) , SourceClass->GetDisplayNameText()))
245   Объявляет — int32 FoundFieldIdIndex = Impl->FieldIds.IndexOfByPredicate([FoundFieldId, SourceClass](const Private::FRawFieldId& Other) { return Other.FieldId == FoundFieldId && Other.NotifyFieldValueChangedClass == SourceClass; });
249   Если (FoundFieldIdIndex == INDEX_NONE)
251     Объявляет — Private::FRawFieldId RawFieldId;
252     Записывает в RawFieldId.NotifyFieldValueChangedClass значение SourceClass
253     Записывает в RawFieldId.FieldId значение FoundFieldId
254     Записывает в RawFieldId.IdHandle значение FFieldIdHandle::MakeHandle()
255     Записывает в FoundFieldIdIndex значение Impl->FieldIds.Add(MoveTemp(RawFieldId))
258   Возвращает MakeValue(Impl->FieldIds[FoundFieldIdIndex].IdHandle)
261 Возвращает MakeError(LOCTEXT("UnexpectedCaseInAddFieldId", "Unexpected case with AddFieldId."))
```

<a id="sym-694602"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldId::__anona9412d820202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 246 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldId::__anona9412d820202(const Private::FRawFieldId& Other)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [FoundFieldId, SourceClass]
247 Возвращает Other.FieldId == FoundFieldId && Other.NotifyFieldValueChangedClass == SourceClass
```

<a id="sym-694603"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 265 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPath(TArrayView<const FMVVMConstFieldVariant> InFieldPath,bool bInRead)
```

AST · строки 265–270

```
267 Записывает в Impl->bCompiled значение false
269 Возвращает AddFieldPathImpl(InFieldPath, bInRead)
```

<a id="sym-694604"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 273 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl(TArrayView<const FMVVMConstFieldVariant> InFieldPath,bool bInRead)
```

AST · строки 273–433

```
275 Записывает в Impl->bCompiled значение false
277 Объявляет — auto ValidateContainer = [](const FProperty* Property, bool bShouldBeInsideContainer, bool bIsObjectOrScriptStruct) -> FText { const UStruct* OwnerStruct = Property->GetOwnerStruct(); if (OwnerStruct == nullptr) { return FText::Format(LOCTEXT("FieldHasInvalidOwner", "The field {0} has an invalid owner struct."), Property->GetDisplayNameText()); } if (bShouldBeInsideContainer) { if (!Cast<UScriptStruct>(OwnerStruct) && !Cast<UClass>(OwnerStruct)) { return FText::Format(LOCTEXT("FieldDoesNotHaveValidOwnerForPath", "The field {0} doesn't have a valid owner for that path."), Property->GetDisplayNameText()); } } if (bIsObjectOrScriptStruct) { if (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property)) { return FText::GetEmpty(); } else if (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property)) { if (StructProperty->HasGetter() || Property->HasMetaData(Private::NAME_BlueprintGetter)) { return FText::Format(LOCTEXT("GetterNotSupported", "Property {0} has getter accessor. Accessor not supported on FStructProperty since it would create a temporary structure and we would not able to return a valid container from that structure."), StructProperty->GetDisplayNameText()); } return FText::GetEmpty(); } return FText::Format(LOCTEXT("FieldCanOnlyBeObjectOrStruct", "Field can only be object properties or struct properties. {0} is a {1}"), Property->GetDisplayNameText(), Property->GetClass()->GetDisplayNameText()); } return FText::GetEmpty(); };
313 Объявляет — TArray<int32> RawFieldIndexes;
314 Вызывает RawFieldIndexes.Reserve(InFieldPath.Num())
316 Объявляет — const UBlueprint* BlueprintContext = Impl->BlueprintContext.Get();
317 Если (BlueprintContext == nullptr)
319   Возвращает MakeError(LOCTEXT("InvalidBlueprint", "The Blueprint is invalid."))
322 Объявляет — const UStruct* CurrentContainer = BlueprintContext->GeneratedClass ? BlueprintContext->GeneratedClass : BlueprintContext->SkeletonGeneratedClass;
324 Цикл — for (int32 Index = 0; Index < InFieldPath.Num(); ++Index)
326   Если (CurrentContainer == nullptr)
328     Возвращает MakeError(LOCTEXT("InvalidContainer", "The path has an invalid container."))
332   Объявляет — FMVVMConstFieldVariant FieldVariant = InFieldPath[Index];
333   Если (!FieldVariant.IsValid())
335     Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotHaveValidOwner", "The field {0} doesn't have a valid owner."), FText::FromName(InFieldPath[Index].GetName())))
338   Объявляет — const bool bIsLast = Index == InFieldPath.Num() - 1;
339   Если (FieldVariant.IsProperty())
342     Если (bIsLast && !bInRead)
344       Если (!BindingHelper::IsValidForDestinationBinding(FieldVariant.GetProperty()))
346         Возвращает MakeError(FText::Format(LOCTEXT("PropertyNotWritableAtRuntime", "Property '{0}' is not writable at runtime."), FieldVariant.GetProperty()->GetDisplayNameText()))
349     Иначе
349       Если (!BindingHelper::IsValidForSourceBinding(FieldVariant.GetProperty()))
351         Возвращает MakeError(FText::Format(LOCTEXT("PropertyNotReadableAtRuntime", "Property '{0}' is not readable at runtime."), FieldVariant.GetProperty()->GetDisplayNameText()))
354     Объявляет — FText ValidatedStr = ValidateContainer(FieldVariant.GetProperty(), true, !bIsLast);
355     Если (!ValidatedStr.IsEmpty())
357       Возвращает MakeError(ValidatedStr)
360     Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsPropertyAllowed(Impl->BlueprintContext.Get(), CurrentContainer, FieldVariant.GetProperty()))
362       Возвращает MakeError(LOCTEXT("PropertyNotAllow", "A property is not allowed."))
365     Вызывает RawFieldIndexes.Add(Impl->AddUniqueField(FieldVariant))
367   Иначе
367     Если (FieldVariant.IsFunction())
369       Если (bIsLast && !bInRead)
371         Если (!BindingHelper::IsValidForDestinationBinding(FieldVariant.GetFunction()))
373           Возвращает MakeError(FText::Format(LOCTEXT("FunctionNotWritableAtRuntime", "Function '{0}' is not writable at runtime."), FieldVariant.GetFunction()->GetDisplayNameText()))
376       Иначе
376         Если (!BindingHelper::IsValidForSourceBinding(FieldVariant.GetFunction()))
378           Возвращает MakeError(FText::Format(LOCTEXT("FunctionNotReadableAtRuntime", "Function '{0}' is not readable at runtime."), FieldVariant.GetFunction()->GetDisplayNameText()))
381       Объявляет — const UClass* CurrentContainerAsClass = Cast<const UClass>(CurrentContainer);
382       Если (CurrentContainerAsClass == nullptr)
384         Возвращает MakeError(LOCTEXT("InvalidContainer", "The path has an invalid container."))
387       Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsFunctionAllowed(Impl->BlueprintContext.Get(), CurrentContainerAsClass, FieldVariant.GetFunction()))
389         Возвращает MakeError(LOCTEXT("FunctionNotAllow", "A function is not allowed."))
392       Если (bIsLast && !bInRead)
394         Объявляет — const FProperty* FirstProperty = BindingHelper::GetFirstArgumentProperty(FieldVariant.GetFunction());
395         Вызывает ValidateContainer(FirstProperty, false, bIsLast)
396         Вызывает RawFieldIndexes.Add(Impl->AddUniqueField(FieldVariant))
398       Иначе
400         Объявляет — const FProperty* ReturnProperty = BindingHelper::GetReturnProperty(FieldVariant.GetFunction());
401         Вызывает ValidateContainer(ReturnProperty, false, bIsLast)
402         Вызывает RawFieldIndexes.Add(Impl->AddUniqueField(FieldVariant))
405     Иначе
407       Возвращает MakeError(LOCTEXT("InvalidFieldInPath", "There is an invalid field in the field path."))
410   Объявляет — TValueOrError<const UStruct*, void> FieldAsContainerResult = UE::MVVM::FieldPathHelper::GetFieldAsContainer(FieldVariant);
411   Записывает в CurrentContainer значение FieldAsContainerResult.HasValue() ? FieldAsContainerResult.GetValue() : nullptr
414 Объявляет — int32 FoundFieldPath = Impl->FieldPaths.IndexOfByPredicate([&RawFieldIndexes](const Private::FRawFieldPath& Other) { return Other.RawFieldIndexes == RawFieldIndexes; });
418 Если (FoundFieldPath != INDEX_NONE)
420   Записывает в Impl->FieldPaths[FoundFieldPath].bIsReadable значение Impl->FieldPaths[FoundFieldPath].bIsReadable || bInRead
421   Записывает в Impl->FieldPaths[FoundFieldPath].bIsWritable значение Impl->FieldPaths[FoundFieldPath].bIsWritable || !bInRead
422   Возвращает MakeValue(Impl->FieldPaths[FoundFieldPath].PathHandle)
425 Объявляет — Private::FRawFieldPath RawFieldPath;
426 Записывает в RawFieldPath.RawFieldIndexes значение RawFieldIndexes
427 Записывает в RawFieldPath.PathHandle значение FFieldPathHandle::MakeHandle()
428 Записывает в RawFieldPath.bIsReadable значение bInRead
429 Записывает в RawFieldPath.bIsWritable значение !bInRead
430 Записывает в FoundFieldPath значение Impl->FieldPaths.Add(MoveTemp(RawFieldPath))
432 Возвращает MakeValue(Impl->FieldPaths[FoundFieldPath].PathHandle)
```

<a id="sym-694605"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl::__anona9412d820302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 278 · function

```
FText UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl::__anona9412d820302(const FProperty* Property, bool bShouldBeInsideContainer, bool bIsObjectOrScriptStruct)
```

Лямбда AST · строки 278–311

```
277 Захват лямбды — []
279 Объявляет — const UStruct* OwnerStruct = Property->GetOwnerStruct();
280 Если (OwnerStruct == nullptr)
282   Возвращает FText::Format(LOCTEXT("FieldHasInvalidOwner", "The field {0} has an invalid owner struct."), Property->GetDisplayNameText())
285 Если (bShouldBeInsideContainer)
287   Если (!Cast<UScriptStruct>(OwnerStruct) && !Cast<UClass>(OwnerStruct))
289     Возвращает FText::Format(LOCTEXT("FieldDoesNotHaveValidOwnerForPath", "The field {0} doesn't have a valid owner for that path."), Property->GetDisplayNameText())
293 Если (bIsObjectOrScriptStruct)
295   Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
297     Возвращает FText::GetEmpty()
299   Иначе
299     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
301       Если (StructProperty->HasGetter() || Property->HasMetaData(Private::NAME_BlueprintGetter))
303         Возвращает FText::Format(LOCTEXT("GetterNotSupported", "Property {0} has getter accessor. Accessor not supported on FStructProperty since it would create a temporary structure and we would not able to return a valid container from that structure."), StructProperty->GetDisplayNameText())
305       Возвращает FText::GetEmpty()
307   Возвращает FText::Format(LOCTEXT("FieldCanOnlyBeObjectOrStruct", "Field can only be object properties or struct properties. {0} is a {1}"), Property->GetDisplayNameText(), Property->GetClass()->GetDisplayNameText())
310 Возвращает FText::GetEmpty()
```

<a id="sym-694606"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl::__anona9412d820402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 415 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl::__anona9412d820402(const Private::FRawFieldPath& Other)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [&RawFieldIndexes]
416 Возвращает Other.RawFieldIndexes == RawFieldIndexes
```

<a id="sym-694607"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddObjectFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 436 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddObjectFieldPath(TArrayView<const UE::MVVM::FMVVMConstFieldVariant> FieldPath,const UClass * ExpectedType,bool bInRead)
```

AST · строки 436–469

```
438 Записывает в Impl->bCompiled значение false
440 Вызывает check(ExpectedType)
442 Если (FieldPath.Num() == 0)
444   Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotReturnTypeEmptyPath", "The field does not return a '{0}', Field path was empty."), ExpectedType->GetDisplayNameText()))
447 Объявляет — UE::MVVM::FMVVMConstFieldVariant Last = FieldPath.Last();
449 Объявляет — const FObjectPropertyBase* ObjectPropertyBase = nullptr;
450 Если (Last.IsProperty())
452   Записывает в ObjectPropertyBase значение CastField<const FObjectPropertyBase>(Last.GetProperty())
454 Иначе
454   Если (Last.IsFunction())
456     Записывает в ObjectPropertyBase значение CastField<const FObjectPropertyBase>(BindingHelper::GetReturnProperty(Last.GetFunction()))
459 Если (ObjectPropertyBase == nullptr)
461   Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotReturnTypeNoProperty", "The field does not return a '{0}', Object Property not found."), ExpectedType->GetDisplayNameText()))
463 Если (ObjectPropertyBase->PropertyClass == nullptr || !ObjectPropertyBase->PropertyClass->IsChildOf(ExpectedType))
465   Возвращает MakeError(FText::Format(LOCTEXT("FieldDoesNotReturnType", "The field does not return a '{0}'."), ExpectedType->GetDisplayNameText()))
468 Возвращает AddFieldPathImpl(FieldPath, bInRead)
```

<a id="sym-694608"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddConversionFunctionFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 472 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddConversionFunctionFieldPath(const UClass * InSourceClass,const UFunction * InFunction)
```

AST · строки 472–487

```
474 Объявляет — auto ValidateConversionFunction = [](const UFunction* Function) { const bool bIsSimpleFunction = BindingHelper::IsValidForSimpleRuntimeConversion(Function); const bool bIsComplexFunction = BindingHelper::IsValidForComplexRuntimeConversion(Function); if (!bIsSimpleFunction && !bIsComplexFunction) { return FText::Format(LOCTEXT("FunctionCannotBeUsedAsConversionFunction", "Function {0} cannot be used as a runtime conversion function."), Function->GetDisplayNameText()); } return FText::GetEmpty(); };
486 Возвращает AddFunctionFieldPathImpl(InSourceClass, InFunction, ValidateConversionFunction)
```

<a id="sym-694609"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddConversionFunctionFieldPath::__anona9412d820502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 475 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddConversionFunctionFieldPath::__anona9412d820502(const UFunction* Function)
```

Лямбда AST · строки 475–484

```
474 Захват лямбды — []
476 Объявляет — const bool bIsSimpleFunction = BindingHelper::IsValidForSimpleRuntimeConversion(Function);
477 Объявляет — const bool bIsComplexFunction = BindingHelper::IsValidForComplexRuntimeConversion(Function);
478 Если (!bIsSimpleFunction && !bIsComplexFunction)
480   Возвращает FText::Format(LOCTEXT("FunctionCannotBeUsedAsConversionFunction", "Function {0} cannot be used as a runtime conversion function."), Function->GetDisplayNameText())
483 Возвращает FText::GetEmpty()
```

<a id="sym-694610"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddDelegateSignatureFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 489 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddDelegateSignatureFieldPath(const UClass * InSourceClass,const UFunction * InFunction)
```

AST · строки 489–503

```
491 Объявляет — auto ValidateDelegate = [](const UFunction* Function) { const bool bIsEvent = BindingHelper::IsValidForDelegateSignatureBinding(Function); if (!bIsEvent) { return FText::Format(LOCTEXT("EventCannotBeUsedAsDelegateSignature", "Event {0} cannot be used as a runtime delegate signature function."), Function->GetDisplayNameText()); } return FText::GetEmpty(); };
502 Возвращает AddFunctionFieldPathImpl(InSourceClass, InFunction, ValidateDelegate)
```

<a id="sym-694611"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddDelegateSignatureFieldPath::__anona9412d820602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 492 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddDelegateSignatureFieldPath::__anona9412d820602(const UFunction* Function)
```

Лямбда AST · строки 492–500

```
491 Захват лямбды — []
493 Объявляет — const bool bIsEvent = BindingHelper::IsValidForDelegateSignatureBinding(Function);
494 Если (!bIsEvent)
496   Возвращает FText::Format(LOCTEXT("EventCannotBeUsedAsDelegateSignature", "Event {0} cannot be used as a runtime delegate signature function."), Function->GetDisplayNameText())
499 Возвращает FText::GetEmpty()
```

<a id="sym-694612"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 506 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding(FFieldPathHandle InSourceHandle,FFieldPathHandle InDestinationHandle)
```

AST · строки 506–509

```
508 Возвращает AddBindingImpl(InSourceHandle, InDestinationHandle, FFieldPathHandle(), false)
```

<a id="sym-694613"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 512 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding(FFieldPathHandle InSourceHandle,FFieldPathHandle InDestinationHandle,FFieldPathHandle InConversionFunctionHandle)
```

Возвращает результат AddBindingImpl с аргументами InSourceHandle, InDestinationHandle, InConversionFunctionHandle, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает AddBindingImpl(InSourceHandle, InDestinationHandle, InConversionFunctionHandle, false)
```

<a id="sym-694614"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddComplexBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 518 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddComplexBinding(FFieldPathHandle InDestinationHandle,FFieldPathHandle InConversionFunctionHandle)
```

AST · строки 518–521

```
520 Возвращает AddBindingImpl(FFieldPathHandle(), InDestinationHandle, InConversionFunctionHandle, true)
```

<a id="sym-694615"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 524 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl(FFieldPathHandle InSourceHandle,FFieldPathHandle InDestinationHandle,FFieldPathHandle InConversionFunctionHandle,bool bInIsComplexBinding)
```

AST · строки 524–651

```
526 Записывает в Impl->bCompiled значение false
528 Объявляет — UMVVMSubsystem::FConstDirectionalBindingArgs DirectionBindingArgs;
531 Если (!bInIsComplexBinding)
533   Объявляет — const int32 FoundSourceFieldPath = Impl->FieldPaths.IndexOfByPredicate([InSourceHandle](const Private::FRawFieldPath& Other) { return Other.PathHandle == InSourceHandle; });
537   Если (FoundSourceFieldPath == INDEX_NONE)
539     Возвращает MakeError(LOCTEXT("SourceHandleInvalid", "The source handle is invalid."))
542   Объявляет — Private::FRawFieldPath& SourceRawFieldPath = Impl->FieldPaths[FoundSourceFieldPath];
543   Если (!SourceRawFieldPath.bIsReadable)
545     Возвращает MakeError(LOCTEXT("SourceHandleNotReadable", "The source handle was not constructed as a readable path."))
547   Если (SourceRawFieldPath.RawFieldIndexes.Num() == 0)
549     Возвращает MakeError(LOCTEXT("SourceHandleNotRegistered", "The source handle was not registered correctly."))
552   Объявляет — Private::FRawField& RawField = Impl->Fields[SourceRawFieldPath.RawFieldIndexes.Last()];
553   Если (RawField.Field.IsEmpty())
555     Возвращает MakeError(LOCTEXT("SourceHandleNotRegistered", "The source handle was not registered correctly."))
558   Записывает в DirectionBindingArgs.SourceBinding значение RawField.Field
562 Объявляет — const int32 FoundDestinationFieldPath = Impl->FieldPaths.IndexOfByPredicate([InDestinationHandle](const Private::FRawFieldPath& Other) { return Other.PathHandle == InDestinationHandle; });
566 Если (FoundDestinationFieldPath == INDEX_NONE)
568   Возвращает MakeError(LOCTEXT("DestinationHandleInvalid", "The destination handle is invalid."))
571 Объявляет — Private::FRawFieldPath& DestinationRawFieldPath = Impl->FieldPaths[FoundDestinationFieldPath];
572 Если (!DestinationRawFieldPath.bIsWritable)
574   Возвращает MakeError(LOCTEXT("DestinationHandleNotWritable", "The destination handle was not constructed as a writable path."))
576 Если (DestinationRawFieldPath.RawFieldIndexes.Num() == 0)
578   Возвращает MakeError(LOCTEXT("DestinationHandleNotRegistered", "The destination handle was not registered correctly."))
581 Объявляет — Private::FRawField& RawField = Impl->Fields[DestinationRawFieldPath.RawFieldIndexes.Last()];
582 Если (RawField.Field.IsEmpty())
584   Возвращает MakeError(LOCTEXT("DestinationHandleNotRegistered", "The destination handle was not registered correctly."))
587 Записывает в DirectionBindingArgs.DestinationBinding значение RawField.Field
590 Если (InConversionFunctionHandle.IsValid())
592   Объявляет — const int32 FoundFunctionFieldPath = Impl->FieldPaths.IndexOfByPredicate([InConversionFunctionHandle](const Private::FRawFieldPath& Other) { return Other.PathHandle == InConversionFunctionHandle; });
596   Если (FoundFunctionFieldPath == INDEX_NONE)
598     Возвращает MakeError(LOCTEXT("FunctionHandleInvalid", "The function handle is invalid."))
601   Объявляет — Private::FRawFieldPath& ConversionFunctinRawFieldPath = Impl->FieldPaths[FoundFunctionFieldPath];
602   Если (ConversionFunctinRawFieldPath.RawFieldIndexes.Num() == 0)
604     Возвращает MakeError(LOCTEXT("FunctionHandleNotRegistered", "The function handle was not registered as a function."))
607   Объявляет — Private::FRawField& RawField = Impl->Fields[ConversionFunctinRawFieldPath.RawFieldIndexes.Last()];
608   Если (!RawField.Field.IsFunction())
610     Возвращает MakeError(LOCTEXT("FunctionHandleNotRegistered", "The function handle was not registered as a function."))
613   Записывает в DirectionBindingArgs.ConversionFunction значение RawField.Field.GetFunction()
616 Объявляет — TValueOrError<bool, FText> IsValidBinding = GEngine->GetEngineSubsystem<UMVVMSubsystem>()->IsBindingValid(DirectionBindingArgs);
617 Если (IsValidBinding.HasError())
619   Возвращает MakeError(IsValidBinding.StealError())
622 Объявляет — Private::FRawBinding NewBinding;
623 Записывает в NewBinding.SourcePathHandle значение InSourceHandle
624 Записывает в NewBinding.DestinationPathHandle значение InDestinationHandle
625 Записывает в NewBinding.ConversionFunctionPathHandle значение InConversionFunctionHandle
626 Записывает в NewBinding.bIsConversionFunctionComplex значение bInIsComplexBinding
627 Объявляет — const int32 FoundSameBindingIndex = Impl->Bindings.IndexOfByPredicate([&NewBinding](const Private::FRawBinding& Binding) { return NewBinding.IsSameBinding(Binding); });
632 Если (FoundSameBindingIndex != INDEX_NONE)
634   Если (!bInIsComplexBinding)
636     Возвращает MakeError(LOCTEXT("BindingAlreadyAdded", "The binding already exist."))
638   Иначе
640     Операция — ++Impl->Bindings[FoundSameBindingIndex].BindingCount
641     Возвращает MakeValue(Impl->Bindings[FoundSameBindingIndex].BindingHandle)
644 Иначе
646   Объявляет — FCompiledBindingLibraryCompiler::FBindingHandle ResultBindingHandle = FBindingHandle::MakeHandle();
647   Записывает в NewBinding.BindingHandle значение ResultBindingHandle
648   Вызывает Impl->Bindings.Add(MoveTemp(NewBinding))
649   Возвращает MakeValue(ResultBindingHandle)
```

<a id="sym-694616"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 534 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820702(const Private::FRawFieldPath& Other)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [InSourceHandle]
535 Возвращает Other.PathHandle == InSourceHandle
```

<a id="sym-694617"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 563 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820802(const Private::FRawFieldPath& Other)
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — [InDestinationHandle]
564 Возвращает Other.PathHandle == InDestinationHandle
```

<a id="sym-694618"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 593 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820902(const Private::FRawFieldPath& Other)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [InConversionFunctionHandle]
594 Возвращает Other.PathHandle == InConversionFunctionHandle
```

<a id="sym-694619"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 628 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl::__anona9412d820a02(const Private::FRawBinding& Binding)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — [&NewBinding]
629 Возвращает NewBinding.IsSameBinding(Binding)
```

<a id="sym-694620"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFunctionFieldPathImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 653 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFunctionFieldPathImpl(const UClass * InSourceClass,const UFunction * InFunction,TFunctionRef<FText (const UFunction *)> ValidateFunctionCallback)
```

AST · строки 653–710

```
655 Записывает в Impl->bCompiled значение false
657 Объявляет — const UClass* SourceClass = FBlueprintEditorUtils::GetMostUpToDateClass(InSourceClass);
658 Объявляет — const UFunction* Function = FBlueprintEditorUtils::GetMostUpToDateFunction(InFunction);
661 Объявляет — bool bTransientConversionFunction = false;
662 Если (Function == nullptr && InFunction && InFunction->GetTypedOuter<UClass>() == InSourceClass)
664   Записывает в Function значение InFunction
665   Записывает в bTransientConversionFunction значение true
668 Если (SourceClass == nullptr)
670   Возвращает MakeError(LOCTEXT("SourceClassInvalid", "The source class is invalid."))
672 Если (Function == nullptr)
674   Возвращает MakeError(LOCTEXT("FunctionPathEmpty", "The function path is empty."))
677 Объявляет — FText FunctionValidationError = ValidateFunctionCallback(Function);
678 Если (!FunctionValidationError.IsEmpty())
680   Возвращает MakeError(FunctionValidationError)
683 Если (!Function->HasAllFunctionFlags(FUNC_Static))
685   Если (!SourceClass->IsChildOf(Function->GetOuterUClass()) && !bTransientConversionFunction)
687     Возвращает MakeError(FText::Format(LOCTEXT("FunctionHasInvalidSelf", "Function {0} is going to be executed with an invalid self."), Function->GetDisplayNameText()))
691 Объявляет — TArray<int32> RawFieldIndexes;
692 Вызывает RawFieldIndexes.Add(Impl->AddUniqueField(FMVVMConstFieldVariant(Function)))
693 Объявляет — const int32 FoundFieldPath = Impl->FieldPaths.IndexOfByPredicate([&RawFieldIndexes](const Private::FRawFieldPath& Other) { return Other.RawFieldIndexes == RawFieldIndexes; });
697 Если (FoundFieldPath != INDEX_NONE)
699   Возвращает MakeValue(Impl->FieldPaths[FoundFieldPath].PathHandle)
702 Объявляет — Private::FRawFieldPath RawFieldPath;
703 Записывает в RawFieldPath.RawFieldIndexes значение MoveTemp(RawFieldIndexes)
704 Записывает в RawFieldPath.PathHandle значение FFieldPathHandle::MakeHandle()
705 Записывает в RawFieldPath.bIsReadable значение false
706 Записывает в RawFieldPath.bIsWritable значение false
708 Объявляет — const int32 NewFieldPathIndex = Impl->FieldPaths.Add(MoveTemp(RawFieldPath));
709 Возвращает MakeValue(Impl->FieldPaths[NewFieldPathIndex].PathHandle)
```

<a id="sym-694621"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFunctionFieldPathImpl::__anona9412d820b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 694 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::AddFunctionFieldPathImpl::__anona9412d820b02(const Private::FRawFieldPath& Other)
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [&RawFieldIndexes]
695 Возвращает Other.RawFieldIndexes == RawFieldIndexes
```

<a id="sym-694622"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 713 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FCompileResult,FText> UE::MVVM::FCompiledBindingLibraryCompiler::Compile(FGuid LibraryId)
```

AST · строки 713–919

```
715 Записывает в Impl->bCompiled значение false
717 Операция — struct FCompiledClassInfo { TArray<int32> RawFieldIndex; TArray<int32> RawFieldIdIndex; }
724 Объявляет — TMap<const UStruct*, FCompiledClassInfo> MapOfFieldInClass;
726 Цикл — for (int32 Index = 0; Index < Impl->Fields.Num(); ++Index)
728   Объявляет — const Private::FRawField& RawField = Impl->Fields[Index];
729   Вызывает check(!RawField.Field.IsEmpty())
731   Объявляет — const UStruct* FinalOwner = Private::GetSavedGeneratedStruct(RawField.Field);
732   Вызывает check(FinalOwner)
733   Объявляет — FCompiledClassInfo& ClassInfo = MapOfFieldInClass.FindOrAdd(FinalOwner);
737   Объявляет — FMVVMConstFieldVariant FieldToTest = RawField.Field;
738   Объявляет — const TArray<Private::FRawField>& ListOfFields = Impl->Fields;
739   Объявляет — const bool bContains = ClassInfo.RawFieldIndex.ContainsByPredicate([FieldToTest, &ListOfFields](int32 OtherIndex) { return ListOfFields[OtherIndex].Field == FieldToTest; });
743   Вызывает check(!bContains)
746   Вызывает ClassInfo.RawFieldIndex.Add(Index)
756 Объявляет — FCompileResult Result = FCompileResult(LibraryId);
759 Объявляет — int32 TotalNumberOfProperties = 0;
760 Объявляет — int32 TotalNumberOfFunctions = 0;
761 Перебор — for (TPair<const UStruct*, FCompiledClassInfo>& StructCompiledFields : MapOfFieldInClass)
763   Объявляет — FMVVMVCompiledFields CompiledFields;
764   Записывает в CompiledFields.ClassOrScriptStruct значение StructCompiledFields.Key
765   Вызывает check(StructCompiledFields.Key)
767   Объявляет — TArray<FName> PropertyNames;
768   Объявляет — TArray<FName> FunctionNames;
769   Объявляет — TArray<FName> FieldIdNames;
770   Перебор — for (const int32 FieldIndex : StructCompiledFields.Value.RawFieldIndex)
772     Вызывает check(Impl->Fields.IsValidIndex(FieldIndex))
773     Объявляет — Private::FRawField& RawField = Impl->Fields[FieldIndex];
774     Объявляет — const FMVVMConstFieldVariant& Field = RawField.Field;
776     Если (Field.IsProperty())
779       Вызывает Result.Library.LoadedProperties.Add(const_cast<FProperty*>(Field.GetProperty()))
780       Вызывает PropertyNames.Add(Field.GetName())
781       Записывает в RawField.LoadedPropertyOrFunctionIndex значение TotalNumberOfProperties
782       Операция — ++TotalNumberOfProperties
784     Иначе
786       Вызывает check(Field.IsFunction())
788       Вызывает Result.Library.LoadedFunctions.Emplace(Field.GetFunction())
789       Вызывает FunctionNames.Add(Field.GetName())
790       Записывает в RawField.LoadedPropertyOrFunctionIndex значение TotalNumberOfFunctions
791       Операция — ++TotalNumberOfFunctions
795   Если (PropertyNames.Num() > std::numeric_limits<FMVVMVCompiledBinding::IndexType>::max())
797     Возвращает MakeError(FText::Format(LOCTEXT("TooManyPropertiesBound", "There are too many properties bound to struct '{0}'"), StructCompiledFields.Key->GetDisplayNameText()))
799   Записывает в CompiledFields.NumberOfProperties значение static_cast<int16>(PropertyNames.Num())
801   Если (FunctionNames.Num() > std::numeric_limits<FMVVMVCompiledBinding::IndexType>::max())
803     Возвращает MakeError(FText::Format(LOCTEXT("TooManyFunctionsBound", "There are too many functions bound to struct '{0}'"), StructCompiledFields.Key->GetDisplayNameText()))
805   Записывает в CompiledFields.NumberOfFunctions значение static_cast<int16>(FunctionNames.Num())
807   Объявляет — int32 LibraryStartIndex = Result.Library.CompiledFieldNames.Num();
808   Если (LibraryStartIndex > std::numeric_limits<FMVVMVCompiledBinding::IndexType>::max())
810     Возвращает MakeError(LOCTEXT("TooManyPropertiesAndFunctionsBound", "There are too many properties and functions bound in the library."))
812   Записывает в CompiledFields.LibraryStartIndex значение static_cast<int16>(LibraryStartIndex)
814   Вызывает Result.Library.CompiledFieldNames.Append(PropertyNames)
815   Вызывает PropertyNames.Reset()
816   Вызывает Result.Library.CompiledFieldNames.Append(FunctionNames)
817   Вызывает FunctionNames.Reset()
818   Если (Result.Library.CompiledFieldNames.Num() > std::numeric_limits<FMVVMVCompiledBinding::IndexType>::max())
820     Возвращает MakeError(LOCTEXT("TooManyPropertiesBoundInLibrary", "There are too many properties bound in the library."))
823   Вызывает Result.Library.CompiledFields.Add(CompiledFields)
825   Вызывает check(Result.Library.LoadedProperties.Num() + Result.Library.LoadedFunctions.Num() == Result.Library.CompiledFieldNames.Num())
826   Вызывает check(Result.Library.LoadedProperties.Num() == TotalNumberOfProperties)
827   Вызывает check(Result.Library.LoadedFunctions.Num() == TotalNumberOfFunctions)
831 Перебор — for (Private::FRawFieldPath& FieldPath : Impl->FieldPaths)
833   Записывает в FieldPath.CompiledFieldPath.CompiledBindingLibraryId значение Result.Library.CompiledBindingLibraryId
834   Записывает в FieldPath.CompiledFieldPath.StartIndex значение INDEX_NONE
835   Записывает в FieldPath.CompiledFieldPath.Num значение FieldPath.RawFieldIndexes.Num()
836   Если (FieldPath.RawFieldIndexes.Num())
838     Записывает в FieldPath.CompiledFieldPath.StartIndex значение Result.Library.FieldPaths.Num()
839     Перебор — for (const int32 RawFieldIndex : FieldPath.RawFieldIndexes)
841       Объявляет — const Private::FRawField& RawField = Impl->Fields[RawFieldIndex];
842       Вызывает check(!RawField.Field.IsEmpty())
844       Объявляет — FMVVMCompiledLoadedPropertyOrFunctionIndex FieldIndex;
845       Записывает в FieldIndex.Index значение RawField.LoadedPropertyOrFunctionIndex
846       Записывает в FieldIndex.bIsObjectProperty значение RawField.bPropertyIsObjectProperty
847       Записывает в FieldIndex.bIsScriptStructProperty значение RawField.bPropertyIsStructProperty
848       Записывает в FieldIndex.bIsProperty значение RawField.Field.IsProperty()
849       Вызывает Result.Library.FieldPaths.Add(FieldIndex)
851       Если (FieldIndex.bIsProperty)
853         Вызывает check(Result.Library.LoadedProperties.IsValidIndex(FieldIndex.Index))
855       Иначе
857         Вызывает check(Result.Library.LoadedFunctions.IsValidIndex(FieldIndex.Index))
862   Вызывает Result.FieldPaths.Add(FieldPath.PathHandle, FieldPath.CompiledFieldPath)
866 Перебор — for (Private::FRawFieldId& FieldId: Impl->FieldIds)
868   Вызывает Result.FieldIds.Add(FieldId.IdHandle, FieldId.FieldId)
871 Объявляет — auto GetCompiledFieldPath = [this](const FFieldPathHandle Handle) { const Private::FRawFieldPath* FoundBinding = Impl->FieldPaths.FindByPredicate([Handle](const Private::FRawFieldPath& Other) { return Other.PathHandle == Handle; }); if (FoundBinding) { return FoundBinding->CompiledFieldPath; } return FMVVMVCompiledFieldPath(); };
885 Перебор — for (Private::FRawBinding& Binding : Impl->Bindings)
887   Записывает в Binding.CompiledBinding.CompiledBindingLibraryId значение Result.Library.CompiledBindingLibraryId
888   Вызывает check(Binding.CompiledBinding.CompiledBindingLibraryId.IsValid())
890   Записывает в Binding.CompiledBinding.SourceFieldPath значение GetCompiledFieldPath(Binding.SourcePathHandle)
891   Вызывает check(Binding.bIsConversionFunctionComplex || Binding.CompiledBinding.SourceFieldPath.IsValid())
893   Записывает в Binding.CompiledBinding.DestinationFieldPath значение GetCompiledFieldPath(Binding.DestinationPathHandle)
894   Вызывает check(Binding.CompiledBinding.DestinationFieldPath.IsValid())
896   Записывает в Binding.CompiledBinding.ConversionFunctionFieldPath значение GetCompiledFieldPath(Binding.ConversionFunctionPathHandle)
898   Если (Binding.bIsConversionFunctionComplex)
900     Записывает в Binding.CompiledBinding.Type значение (uint8)FMVVMVCompiledBinding::EType::HasComplexConversionFunction
902   Иначе
902     Если (Binding.ConversionFunctionPathHandle.IsValid())
904       Записывает в Binding.CompiledBinding.Type значение (uint8)FMVVMVCompiledBinding::EType::HasConversionFunction
906     Иначе
908       Записывает в Binding.CompiledBinding.Type значение (uint8)FMVVMVCompiledBinding::EType::None
911   Вызывает Result.Bindings.Add(Binding.BindingHandle, Binding.CompiledBinding)
914 Вызывает Result.Library.LoadedProperties.Reset()
915 Вызывает Result.Library.LoadedFunctions.Reset()
917 Записывает в Impl->bCompiled значение true
918 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-694623"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::Compile::__anona9412d820c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 740 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::Compile::__anona9412d820c02(int32 OtherIndex)
```

Лямбда AST · строки 740–742

```
739 Захват лямбды — [FieldToTest, &ListOfFields]
741 Возвращает ListOfFields[OtherIndex].Field == FieldToTest
```

<a id="sym-694624"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::Compile::__anona9412d820d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 872 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::Compile::__anona9412d820d02(const FFieldPathHandle Handle)
```

Лямбда AST · строки 872–882

```
871 Захват лямбды — [this]
873 Объявляет — const Private::FRawFieldPath* FoundBinding = Impl->FieldPaths.FindByPredicate([Handle](const Private::FRawFieldPath& Other) { return Other.PathHandle == Handle; });
877 Если (FoundBinding)
879   Возвращает FoundBinding->CompiledFieldPath
881 Возвращает FMVVMVCompiledFieldPath()
```

<a id="sym-694625"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::Compile::__anona9412d820d02::__anona9412d820e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMCompiledBindingLibraryCompiler.cpp, строка 874 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::Compile::__anona9412d820d02::__anona9412d820e02(const Private::FRawFieldPath& Other)
```

Лямбда AST · строки 874–876

```
873 Захват лямбды — [Handle]
875 Возвращает Other.PathHandle == Handle
```

<a id="sym-694626"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 49 · function

```
UMVVMBlueprintView * UE::MVVM::ConversionFunctionHelper::Private::GetView(const UBlueprint * Blueprint)
```

AST · строки 49–57

```
51 Объявляет — const TObjectPtr<UBlueprintExtension>* ExtensionViewPtr = Blueprint->GetExtensions().FindByPredicate([](const UBlueprintExtension* Other) { return Other && Other->GetClass() == UMVVMWidgetBlueprintExtension_View::StaticClass(); });
52 Если (ExtensionViewPtr)
54   Возвращает CastChecked<UMVVMWidgetBlueprintExtension_View>(*ExtensionViewPtr)->GetBlueprintView()
56 Возвращает nullptr
```

<a id="sym-694627"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetView::__anon631449b60102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 51 · function

```
UE::MVVM::ConversionFunctionHelper::Private::GetView::__anon631449b60102(const UBlueprintExtension* Other)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает Other && Other->GetClass() == UMVVMWidgetBlueprintExtension_View::StaticClass()
```

<a id="sym-694628"></a>

## UE::MVVM::ConversionFunctionHelper::Private::IsSystemInputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 59 · function

```
bool UE::MVVM::ConversionFunctionHelper::Private::IsSystemInputPin(const UEdGraphPin * Pin)
```

AST · строки 59–62

```
61 Возвращает Pin && Pin->PinName != UEdGraphSchema_K2::PN_Execute && Pin->Direction == EGPD_Input && (!Pin->bOrphanedPin || Pin->ShouldSavePinIfOrphaned()) && !Pin->bHidden
```

<a id="sym-694629"></a>

## UE::MVVM::ConversionFunctionHelper::Private::MarkAsConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 64 · function

```
void UE::MVVM::ConversionFunctionHelper::Private::MarkAsConversionFunction(const UK2Node * FunctionNode,const UEdGraph * Graph)
```

AST · строки 64–68

```
66 Вызывает check(FunctionNode != nullptr)
67 Вызывает FunctionNode->GetPackage()->GetMetaData().SetValue(FunctionNode, ConversionFunctionMetadataKey.Resolve(), TEXT(""))
```

<a id="sym-694630"></a>

## UE::MVVM::ConversionFunctionHelper::Private::FindFunctionEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 70 · function

```
UK2Node_FunctionEntry * UE::MVVM::ConversionFunctionHelper::Private::FindFunctionEntry(const UEdGraph * Graph)
```

AST · строки 70–80

```
72 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
74   Если (UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Node))
76     Возвращает FunctionEntry
79 Возвращает nullptr
```

<a id="sym-694631"></a>

## UE::MVVM::ConversionFunctionHelper::Private::FindEventEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 82 · function

```
UK2Node_Event * UE::MVVM::ConversionFunctionHelper::Private::FindEventEntry(const UEdGraph * Graph)
```

AST · строки 82–92

```
84 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
86   Если (UK2Node_Event* EventEntry = Cast<UK2Node_Event>(Node))
88     Возвращает EventEntry
91 Возвращает nullptr
```

<a id="sym-694632"></a>

## UE::MVVM::ConversionFunctionHelper::Private::FindFunctionResult

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 94 · function

```
UK2Node_FunctionResult * UE::MVVM::ConversionFunctionHelper::Private::FindFunctionResult(const UEdGraph * Graph)
```

AST · строки 94–104

```
96 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
98   Если (UK2Node_FunctionResult* FunctionResult = Cast<UK2Node_FunctionResult>(Node))
100     Возвращает FunctionResult
103 Возвращает nullptr
```

<a id="sym-694633"></a>

## UE::MVVM::ConversionFunctionHelper::Private::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 124 · function

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::Private::CreateGraph(UBlueprint * Blueprint,FName GraphName,const UFunction * FunctionEntryDefinition,FCreateGraphParams InParams)
```

AST · строки 124–220

```
126 Если (UObject* ExistingObject = StaticFindObject(nullptr, Blueprint, *GraphName.ToString(), EFindObjectFlags::ExactClass))
128   Вызывает FunctionGraphHelper::RenameObjectToTransientPackage(ExistingObject)
131 Объявляет — FName UniqueFunctionName = FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, GraphName.ToString());
135 Если (InParams.bCreateUbergraphPage)
137   Записывает в UniqueFunctionName значение GraphName
140 Вызывает ensure(GraphName == UniqueFunctionName)
143 Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, UniqueFunctionName, UEdGraph::StaticClass(), UMVVMConversionFunctionGraphSchema::StaticClass());
144 Вызывает ensure(FunctionGraph->GetFName() == GraphName)
146 Записывает в FunctionGraph->bEditable значение InParams.bIsEditable
147 Если (InParams.bAddToBlueprint)
149   Вызывает Blueprint->FunctionGraphs.Add(FunctionGraph)
151 Иначе
153   Вызывает FunctionGraph->SetFlags(RF_Transient)
156 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UMVVMConversionFunctionGraphSchema>();
157 Вызывает Schema->MarkFunctionEntryAsEditable(FunctionGraph, InParams.bIsEditable)
158 Вызывает Schema->CreateDefaultNodesForGraph(*FunctionGraph)
160 Объявляет — FCreateGraphResult Result;
163 Если (!InParams.bCreateUbergraphPage)
165   Объявляет — FGraphNodeCreator<UK2Node_FunctionEntry> FunctionEntryCreator(*FunctionGraph);
166   Объявляет — UK2Node_FunctionEntry* FunctionEntry = FunctionEntryCreator.CreateNode();
167   Если (FunctionEntryDefinition)
169     Объявляет — UClass* OwnerClass = FunctionEntryDefinition->GetOwnerClass();
170     Вызывает FunctionEntry->FunctionReference.SetExternalMember(FunctionEntryDefinition->GetFName(), OwnerClass)
171     Записывает в FunctionEntry->CustomGeneratedFunctionName значение GraphName
173   Иначе
175     Вызывает FunctionEntry->FunctionReference.SetSelfMember(FunctionGraph->GetFName())
177   Если (InParams.bIsConst)
179     Вызывает FunctionEntry->AddExtraFlags(FUNC_BlueprintCallable | FUNC_BlueprintPure | FUNC_Const | FUNC_Protected | FUNC_Final)
181   Иначе
183     Вызывает FunctionEntry->AddExtraFlags(FUNC_BlueprintCallable | FUNC_Protected | FUNC_Final)
185   Записывает в FunctionEntry->bIsEditable значение InParams.bIsEditable
186   Записывает в FunctionEntry->MetaData.Category значение FText::FromName(ConversionFunctionCategory.Resolve())
187   Записывает в FunctionEntry->NodePosX значение -500
188   Записывает в FunctionEntry->NodePosY значение 0
189   Вызывает FunctionEntryCreator.Finalize()
191   Объявляет — FGraphNodeCreator<UK2Node_FunctionResult> FunctionResultCreator(*FunctionGraph);
192   Объявляет — UK2Node_FunctionResult* FunctionResult = FunctionResultCreator.CreateNode();
193   Вызывает FunctionResult->FunctionReference.SetSelfMember(FunctionGraph->GetFName())
194   Записывает в FunctionResult->bIsEditable значение InParams.bIsEditable
195   Записывает в FunctionResult->NodePosX значение 500
196   Записывает в FunctionResult->NodePosY значение 0
197   Вызывает FunctionResultCreator.Finalize()
199   Записывает в Result.FunctionEntry значение FunctionEntry
200   Записывает в Result.FunctionResult значение FunctionResult
202 Иначе
204   Объявляет — FGraphNodeCreator<UK2Node_GeneratedBoundEvent> EventEntryCreator(*FunctionGraph);
205   Объявляет — UK2Node_GeneratedBoundEvent* EventEntry = EventEntryCreator.CreateNode();
207   Вызывает EventEntry->EventReference.SetSelfMember(FunctionGraph->GetFName())
208   Записывает в EventEntry->bIsEditable значение InParams.bIsEditable
209   Записывает в EventEntry->CustomFunctionName значение UE::MVVM::BindingHelper::GetDelegateSignatureName(FunctionGraph->GetFName())
210   Записывает в EventEntry->NodePosX значение -750
211   Записывает в EventEntry->NodePosY значение 0
212   Вызывает EventEntryCreator.Finalize()
214   Записывает в Result.EventEntry значение EventEntry
217 Записывает в Result.FunctionGraph значение FunctionGraph
219 Возвращает Result
```

<a id="sym-694634"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathGraphNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 222 · function

```
TArray<TTuple<UEdGraphNode *,UEdGraphPin * >> UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathGraphNode(const UEdGraphPin * StartPin)
```

AST · строки 222–257

```
224 Объявляет — TArray<TTuple<UEdGraphNode*, UEdGraphPin*>> NodesInPath;
226 Объявляет — auto AddNode = [&NodesInPath](const UEdGraphPin* Pin) { UEdGraphNode* Result = nullptr; if (Private::IsSystemInputPin(Pin) && Pin->LinkedTo.Num() == 1) { Result = Pin->LinkedTo[0]->GetOwningNode(); if (Result && !IsAutoPromoteNode(Result)) { NodesInPath.Emplace(Result, Pin->LinkedTo[0]); } } return Result; };
240 Объявляет — UEdGraphNode* CurrentNode = AddNode(StartPin);
241 Цикл с условием — while (CurrentNode)
243   Объявляет — TArray<UEdGraphPin*>& Pins = CurrentNode->Pins;
244   Записывает в CurrentNode значение nullptr
245   Перебор — for (UEdGraphPin* Pin : Pins)
247     Если (UEdGraphNode* NewNode = AddNode(Pin))
249       Записывает в CurrentNode значение NewNode
250       Выходит из ближайшего цикла или switch — break;
255 Вызывает Algo::Reverse(NodesInPath)
256 Возвращает NodesInPath
```

<a id="sym-694635"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathGraphNode::__anon631449b60202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 227 · function

```
UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathGraphNode::__anon631449b60202(const UEdGraphPin* Pin)
```

Лямбда AST · строки 227–238

```
226 Захват лямбды — [&NodesInPath]
228 Объявляет — UEdGraphNode* Result = nullptr;
229 Если (Private::IsSystemInputPin(Pin) && Pin->LinkedTo.Num() == 1)
231   Записывает в Result значение Pin->LinkedTo[0]->GetOwningNode()
232   Если (Result && !IsAutoPromoteNode(Result))
234     Вызывает NodesInPath.Emplace(Result, Pin->LinkedTo[0])
237 Возвращает Result
```

<a id="sym-694636"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 259 · function

```
FMVVMBlueprintPropertyPath UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin(const UBlueprint * Blueprint,const UEdGraphPin * StartPin,bool bSkipResolve)
```

AST · строки 259–395

```
261 Если (!IsInputPin(StartPin))
263   Возвращает FMVVMBlueprintPropertyPath()
266 Объявляет — UMVVMBlueprintView* BlueprintView = GetView(Blueprint);
267 Если (BlueprintView == nullptr)
269   Возвращает FMVVMBlueprintPropertyPath()
272 Объявляет — FMVVMBlueprintPropertyPath ResultPath;
274 Объявляет — auto AddRoot = [&ResultPath, BlueprintView, Blueprint, bSkipResolve](FMemberReference& Member) { if (bSkipResolve) { // if the generated class hasn't yet been generated we can blindly forge ahead and try to figure out if it's a widget or a viewmodel if (const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView->FindViewModel(Member.GetMemberName())) { ResultPath.SetViewModelId(ViewModel->GetViewModelId()); } else { ResultPath.SetWidgetName(Member.GetMemberName()); ensure(Member.GetMemberName() != Blueprint->GetFName()); } } else { if (const FObjectProperty* Property = CastField<FObjectProperty>(Member.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass))) { if (Property->PropertyClass->IsChildOf<UWidget>() || Property->PropertyClass->IsChildOf<UBlueprint>()) { ResultPath.SetWidgetName(Property->GetFName()); ensure(Property->GetFName() != Blueprint->GetFName()); } else if (Property->PropertyClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass())) { if (const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView->FindViewModel(Property->GetFName())) { ResultPath.SetViewModelId(ViewModel->GetViewModelId()); } } } } };
309 Объявляет — auto AddPropertyPath = [&ResultPath, Blueprint](FMemberReference& MemberReference) { if (UFunction* Function = MemberReference.ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass)) { ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(Function)); } else if (const FProperty* Property = MemberReference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)) { ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(Property)); } };
321 Объявляет — auto AddBreakNode = [&ResultPath, Blueprint](UScriptStruct* Struct, FName PropertyName) { FProperty* FoundProperty = Struct->FindPropertyByName(PropertyName); if (ensure(FoundProperty)) { ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(FoundProperty)); } };
330 Объявляет — bool bFirst = true;
331 Объявляет — TArray<TTuple<UEdGraphNode*, UEdGraphPin*>> NodesToSearch = GetPropertyPathGraphNode(StartPin);
332 Перебор — for (const TTuple<UEdGraphNode*, UEdGraphPin*>& NodePair : NodesToSearch)
334   Объявляет — UEdGraphNode* Node = NodePair.Get<UEdGraphNode*>();
335   Если (UK2Node_VariableGet* GetNode = Cast<UK2Node_VariableGet>(Node))
337     Если (bFirst)
339       Вызывает AddRoot(GetNode->VariableReference)
341     Иначе
343       Вызывает AddPropertyPath(GetNode->VariableReference)
346   Иначе
346     Если (UK2Node_CallFunction* FunctionNode = Cast<UK2Node_CallFunction>(Node))
349       Если (UFunction* Function = FunctionNode->FunctionReference.ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass))
351         Объявляет — bool bAddPropertyPath = true;
352         Объявляет — const FProperty* ArgumentProperty = UE::MVVM::BindingHelper::GetFirstArgumentProperty(Function);
353         Объявляет — const FStructProperty* ArgumentStructProperty = CastField<FStructProperty>(ArgumentProperty);
354         Если (ArgumentStructProperty && ArgumentStructProperty->Struct)
356           Объявляет — const FString& MetaData = ArgumentStructProperty->Struct->GetMetaData(FBlueprintMetadata::MD_NativeBreakFunction);
357           Если (MetaData.Len() > 0)
359             Если (const UFunction* NativeBreakFunction = FindObject<UFunction>(nullptr, *MetaData, EFindObjectFlags::ExactClass))
361               Вызывает AddBreakNode(ArgumentStructProperty->Struct, NodePair.Get<UEdGraphPin*>()->GetFName())
362               Записывает в bAddPropertyPath значение false
367         Если (bAddPropertyPath)
369           Вызывает ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(Function))
373     Иначе
373       Если (UK2Node_BreakStruct* StructNode = Cast<UK2Node_BreakStruct>(Node))
375         Если (ensure(StructNode->StructType))
377           Вызывает AddBreakNode(StructNode->StructType, NodePair.Get<UEdGraphPin*>()->GetFName())
380       Иначе
380         Если (UK2Node_Self* Self = Cast<UK2Node_Self>(Node))
382           Если (bFirst)
384             Вызывает ResultPath.SetSelfContext()
386           Иначе
388             Вызывает ensure(false)
391   Записывает в bFirst значение false
394 Возвращает ResultPath
```

<a id="sym-694637"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin::__anon631449b60302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 275 · function

```
UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin::__anon631449b60302(FMemberReference& Member)
```

Лямбда AST · строки 275–307

```
274 Захват лямбды — [&ResultPath, BlueprintView, Blueprint, bSkipResolve]
276 Если (bSkipResolve)
279   Если (const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView->FindViewModel(Member.GetMemberName()))
281     Вызывает ResultPath.SetViewModelId(ViewModel->GetViewModelId())
283   Иначе
285     Вызывает ResultPath.SetWidgetName(Member.GetMemberName())
286     Вызывает ensure(Member.GetMemberName() != Blueprint->GetFName())
289 Иначе
291   Если (const FObjectProperty* Property = CastField<FObjectProperty>(Member.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass)))
293     Если (Property->PropertyClass->IsChildOf<UWidget>() || Property->PropertyClass->IsChildOf<UBlueprint>())
295       Вызывает ResultPath.SetWidgetName(Property->GetFName())
296       Вызывает ensure(Property->GetFName() != Blueprint->GetFName())
298     Иначе
298       Если (Property->PropertyClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
300         Если (const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView->FindViewModel(Property->GetFName()))
302           Вызывает ResultPath.SetViewModelId(ViewModel->GetViewModelId())
```

<a id="sym-694638"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin::__anon631449b60402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 310 · function

```
UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin::__anon631449b60402(FMemberReference& MemberReference)
```

Лямбда AST · строки 310–319

```
309 Захват лямбды — [&ResultPath, Blueprint]
311 Если (UFunction* Function = MemberReference.ResolveMember<UFunction>(Blueprint->SkeletonGeneratedClass))
313   Вызывает ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(Function))
315 Иначе
315   Если (const FProperty* Property = MemberReference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass))
317     Вызывает ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(Property))
```

<a id="sym-694639"></a>

## UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin::__anon631449b60502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 322 · function

```
UE::MVVM::ConversionFunctionHelper::Private::GetPropertyPathForPin::__anon631449b60502(UScriptStruct* Struct, FName PropertyName)
```

Лямбда AST · строки 322–328

```
321 Захват лямбды — [&ResultPath, Blueprint]
323 Объявляет — FProperty* FoundProperty = Struct->FindPropertyByName(PropertyName);
324 Если (ensure(FoundProperty))
326   Вызывает ResultPath.AppendPropertyPath(Blueprint, UE::MVVM::FMVVMConstFieldVariant(FoundProperty))
```

<a id="sym-694640"></a>

## UE::MVVM::ConversionFunctionHelper::Private::FindNewOutputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 397 · function

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::Private::FindNewOutputPin(const UEdGraphNode * NewNode)
```

AST · строки 397–416

```
399 Если (!NewNode)
401   Возвращает nullptr
405 Перебор — for (UEdGraphPin* Pin : NewNode->Pins)
407   Если (Pin->Direction == EGPD_Output)
409     Если (Pin->PinName != UEdGraphSchema_K2::PN_Then && Pin->PinName != UEdGraphSchema_K2::PN_Completed)
411       Возвращает Pin
415 Возвращает nullptr
```

<a id="sym-694641"></a>

## UE::MVVM::ConversionFunctionHelper::Private::BuildPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 418 · function

```
TValueOrError<TArray<UEdGraphPin * >,void> UE::MVVM::ConversionFunctionHelper::Private::BuildPropertyPath(const UBlueprint * Blueprint,UEdGraph * FunctionGraph,const FMVVMBlueprintPropertyPath & PropertyPath,int32 NumberOfFieldExcludingThePropertyPathSource,FVector2f EndLocation)
```

AST · строки 418–684

```
421 Если (!PropertyPath.IsValid())
423   Возвращает MakeError()
426 Объявляет — auto CanNewConnections = [](UEdGraphPin* Pin, UEdGraphPin* PreviousDataPin, const UClass* Context) { return Pin->Direction == EGPD_Input && Pin->PinName != UEdGraphSchema_K2::PN_Execute && GetDefault<UMVVMConversionFunctionGraphSchema>()->ArePinsCompatible(PreviousDataPin, Pin, Context); };
433 Записывает в NumberOfFieldExcludingThePropertyPathSource значение FMath::Clamp(NumberOfFieldExcludingThePropertyPathSource, 0, PropertyPath.GetFieldPaths().Num())
435 Объявляет — const FVector2f LocationDelta = FVector2f(300.0f, 0.f);
436 Объявляет — FVector2f Location = EndLocation;
437 Обновляет Location.X операцией -= с LocationDelta.X * (NumberOfFieldExcludingThePropertyPathSource + 1)
438 Объявляет — UClass* BlueprintClass = Blueprint->SkeletonGeneratedClass ? Blueprint->SkeletonGeneratedClass : Blueprint->GeneratedClass;
440 Объявляет — UEdGraphPin* PreviousDataPin = nullptr;
441 Объявляет — UClass* PreviousClass = nullptr;
442 Объявляет — const FProperty* PreviousProperty = nullptr;
445 Объявляет — const FProperty* RootProperty = nullptr;
446 Объявляет — bool bCreateSelfNodeForRootProperty = false;
448 Выбор ветви — switch (PropertyPath.GetSource(Blueprint))
450   Ветка EMVVMBlueprintFieldPathSource::SelfContext
451     Записывает в bCreateSelfNodeForRootProperty значение true
452     Выходит из ближайшего цикла или switch — break;
453   Ветка EMVVMBlueprintFieldPathSource::ViewModel
455     Объявляет — UMVVMBlueprintView* View = Private::GetView(Blueprint);
456     Объявляет — const FMVVMBlueprintViewModelContext* Context = View ? View->FindViewModel(PropertyPath.GetViewModelId()) : nullptr;
457     Записывает в RootProperty значение Context ? Blueprint->SkeletonGeneratedClass->FindPropertyByName(Context->GetViewModelName()) : nullptr
458     Вызывает ensureAlwaysMsgf(RootProperty, TEXT("Could not find root property %s in blueprint %s"), *Context->GetViewModelName().ToString(), *GetNameSafe(Blueprint))
459     Выходит из ближайшего цикла или switch — break;
461   Ветка EMVVMBlueprintFieldPathSource::Widget
462     Если (PropertyPath.IsComponent())
464       Объявляет — const UWidgetBlueprintGeneratedClass* ComponentSource = FieldPathHelper::GetComponentPropertyPathSource(PropertyPath.GetFields(BlueprintClass), Cast<UWidgetBlueprintGeneratedClass>(BlueprintClass));
465       Если (ComponentSource == BlueprintClass)
467         Записывает в bCreateSelfNodeForRootProperty значение true
468         Выходит из ближайшего цикла или switch — break;
472     Записывает в RootProperty значение Blueprint->SkeletonGeneratedClass->FindPropertyByName(PropertyPath.GetWidgetName())
473     Вызывает ensureAlwaysMsgf(RootProperty, TEXT("Could not find root property %s in blueprint %s"), *PropertyPath.GetWidgetName().ToString(), *GetNameSafe(Blueprint))
474     Выходит из ближайшего цикла или switch — break;
475   Ветка default
476     Вызывает check(false)
477     Возвращает MakeError()
481 Если (bCreateSelfNodeForRootProperty)
483   Объявляет — FGraphNodeCreator<UK2Node_Self> RootGetterCreator(*FunctionGraph);
484   Объявляет — UK2Node_Self* RootSelfNode = RootGetterCreator.CreateNode();
485   Записывает в RootSelfNode->NodePosX значение Location.X
486   Записывает в RootSelfNode->NodePosY значение Location.Y
487   Вызывает RootGetterCreator.Finalize()
489   Записывает в PreviousDataPin значение RootSelfNode->FindPinChecked(UEdGraphSchema_K2::PSC_Self)
490   Записывает в PreviousDataPin->PinType.PinSubCategoryObject значение Blueprint->SkeletonGeneratedClass
491   Записывает в PreviousClass значение Blueprint->SkeletonGeneratedClass
492   Записывает в PreviousProperty значение RootProperty
494 Иначе
496   Если (RootProperty == nullptr)
498     Вызывает ensureMsgf(false, TEXT("Could not resolve root property!"))
499     Возвращает MakeError()
502   Объявляет — FGraphNodeCreator<UK2Node_VariableGet> RootGetterCreator(*FunctionGraph);
503   Объявляет — UK2Node_VariableGet* RootGetterNode = RootGetterCreator.CreateNode();
504   Записывает в RootGetterNode->NodePosX значение Location.X
505   Записывает в RootGetterNode->NodePosY значение Location.Y
506   Вызывает RootGetterNode->VariableReference.SetFromField<FProperty>(RootProperty, true, BlueprintClass)
507   Вызывает RootGetterCreator.Finalize()
509   Записывает в PreviousDataPin значение RootGetterNode->Pins[0]
510   Записывает в PreviousClass значение CastField<FObjectProperty>(RootProperty)->PropertyClass
511   Записывает в PreviousProperty значение RootProperty
514 Обновляет Location операцией += с LocationDelta
517 Объявляет — TArray<UEdGraphPin*> Result;
518 Вызывает Result.Reserve(NumberOfFieldExcludingThePropertyPathSource)
519 Вызывает Result.Add(PreviousDataPin)
521 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = PropertyPath.GetFields(BlueprintClass);
524 Цикл — for (int32 Index = 0; Index < NumberOfFieldExcludingThePropertyPathSource; ++Index)
526   Объявляет — const UE::MVVM::FMVVMConstFieldVariant& Field = Fields[Index];
527   Объявляет — UEdGraphNode* NewNode = nullptr;
528   Объявляет — UEdGraphPin* NewPreviousDataPin = nullptr;
529   Объявляет — UClass* NewPreviousClass = nullptr;
530   Объявляет — const FProperty* NewPreviousProperty = nullptr;
531   Если (Field.IsProperty())
533     Объявляет — const FProperty* Property = Field.GetProperty();
535     Если (const FStructProperty* PreviousStructProperty = CastField<FStructProperty>(PreviousProperty))
537       Объявляет — const FString& MetaData = PreviousStructProperty->Struct->GetMetaData(FBlueprintMetadata::MD_NativeBreakFunction);
538       Если (MetaData.Len() > 0)
540         Если (const UFunction* Function = FindObject<UFunction>(nullptr, *MetaData, EFindObjectFlags::ExactClass))
542           Объявляет — FGraphNodeCreator<UK2Node_CallFunction> MakeStructCreator(*FunctionGraph);
543           Объявляет — UK2Node_CallFunction* FunctionNode = MakeStructCreator.CreateNode(false);
544           Вызывает FunctionNode->SetFromFunction(Function)
545           Вызывает MakeStructCreator.Finalize()
547           Записывает в NewNode значение FunctionNode
548           Записывает в NewPreviousProperty значение UE::MVVM::BindingHelper::GetReturnProperty(Function)
550         Иначе
552           Вызывает UE_LOGFMT(LogMVVM, Error, "BuildPropertyPath: a function in path couldn't be resolved. Blueprint '{Blueprint}' Function '{Function}'.", ("Blueprint", Blueprint->GetName()), ("Function", MetaData))
555           Возвращает MakeError()
558       Иначе
560         Объявляет — FGraphNodeCreator<UK2Node_BreakStruct> BreakCreator(*FunctionGraph);
561         Объявляет — UK2Node_BreakStruct* BreakNode = BreakCreator.CreateNode();
562         Записывает в BreakNode->StructType значение PreviousStructProperty->Struct
563         Вызывает BreakNode->AllocateDefaultPins()
564         Вызывает BreakCreator.Finalize()
566         Записывает в NewNode значение BreakNode
567         Записывает в NewPreviousProperty значение Property
570       Записывает в NewPreviousDataPin значение nullptr
571       Перебор — for (UEdGraphPin* Pin : NewNode->Pins)
573         Если (Pin->Direction == EGPD_Output)
575           Если (Pin->PinName == Property->GetFName())
577             Записывает в NewPreviousDataPin значение Pin
578             Выходит из ближайшего цикла или switch — break;
583     Иначе
583       Если (PreviousClass != nullptr)
585         Объявляет — FGraphNodeCreator<UK2Node_VariableGet> GetterCreator(*FunctionGraph);
586         Объявляет — UK2Node_VariableGet* GetterNode = GetterCreator.CreateNode();
587         Вызывает GetterNode->SetFromProperty(Property, false, PreviousClass)
588         Вызывает GetterNode->AllocateDefaultPins()
589         Вызывает GetterCreator.Finalize()
591         Записывает в NewNode значение GetterNode
592         Записывает в NewPreviousProperty значение Property
593         Записывает в NewPreviousDataPin значение FindNewOutputPin(NewNode)
595       Иначе
597         Вызывает UE_LOGFMT(LogMVVM, Error, "BuildPropertyPath: cannot create getter node — no previous class context for property '{Property}' in blueprint '{Blueprint}'.", ("Property", Property ? Property->GetFName() : NAME_None), ("Blueprint", GetNameSafe(Blueprint)))
600         Возвращает MakeError()
603   Иначе
603     Если (Field.IsFunction())
605       Если (CastField<FStructProperty>(PreviousProperty))
607         Вызывает UE_LOGFMT(LogMVVM, Error, "BuildPropertyPath: cannot call a function on struct property '{Property}' in blueprint '{Blueprint}'.", ("Property", PreviousProperty ? PreviousProperty->GetFName() : NAME_None), ("Blueprint", GetNameSafe(Blueprint)))
610         Возвращает MakeError()
613       Если (const UFunction* Function = Field.GetFunction())
615         Объявляет — FGraphNodeCreator<UK2Node_CallFunction> CallFunctionCreator(*FunctionGraph);
616         Объявляет — UK2Node_CallFunction* FunctionNode = CallFunctionCreator.CreateNode();
617         Вызывает FunctionNode->SetFromFunction(Function)
618         Вызывает FunctionNode->AllocateDefaultPins()
619         Вызывает CallFunctionCreator.Finalize()
621         Записывает в NewNode значение FunctionNode
622         Записывает в NewPreviousProperty значение UE::MVVM::BindingHelper::GetReturnProperty(Function)
623         Записывает в NewPreviousDataPin значение FindNewOutputPin(NewNode)
625       Иначе
627         Объявляет — const TArrayView<const FMVVMBlueprintFieldPath> FieldPaths = PropertyPath.GetFieldPaths();
628         Объявляет — FName FunctionName;
629         Если (FieldPaths.IsValidIndex(Index))
631           Записывает в FunctionName значение FieldPaths[Index].GetRawFieldName()
633         Вызывает UE_LOGFMT(LogMVVM, Error, "BuildPropertyPath: a function in path couldn't be resolved. Blueprint '{Blueprint}' Function '{Function}'.", ("Blueprint", Blueprint->GetName()), ("Function", FunctionName))
636         Возвращает MakeError()
639     Иначе
641       Вызывает UE_LOGFMT(LogMVVM, Error, "BuildPropertyPath: invalid path, empty field in path for blueprint '{Blueprint}'.", ("Blueprint", GetNameSafe(Blueprint)))
643       Возвращает MakeError()
646   Вызывает check(NewNode)
647   Записывает в NewNode->NodePosX значение Location.X
648   Записывает в NewNode->NodePosY значение Location.Y
649   Обновляет Location операцией += с LocationDelta
651   Если (!NewPreviousDataPin)
653     Вызывает UE_LOGFMT(LogMVVM, Error, "BuildPropertyPath: a node in path doesn't have a return value. Node '{Node}'.", ("Node", GetPathNameSafe(NewNode)))
655     Возвращает MakeError()
659   Перебор — for (UEdGraphPin* Pin : NewNode->Pins)
661     Если (CanNewConnections(Pin, PreviousDataPin, PreviousClass))
663       Вызывает GetDefault<UMVVMConversionFunctionGraphSchema>()->TryCreateConnection(Pin, PreviousDataPin)
667   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(NewPreviousProperty))
669     Записывает в NewPreviousClass значение ObjectProperty->PropertyClass
671   Иначе
673     Записывает в NewPreviousClass значение nullptr
677   Записывает в PreviousDataPin значение NewPreviousDataPin
678   Записывает в PreviousClass значение NewPreviousClass
679   Записывает в PreviousProperty значение NewPreviousProperty
681   Вызывает Result.Add(PreviousDataPin)
683 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-694642"></a>

## UE::MVVM::ConversionFunctionHelper::Private::BuildPropertyPath::__anon631449b60602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 427 · function

```
UE::MVVM::ConversionFunctionHelper::Private::BuildPropertyPath::__anon631449b60602(UEdGraphPin* Pin, UEdGraphPin* PreviousDataPin, const UClass* Context)
```

Лямбда AST · строки 427–431

```
426 Захват лямбды — []
428 Возвращает Pin->Direction == EGPD_Input && Pin->PinName != UEdGraphSchema_K2::PN_Execute && GetDefault<UMVVMConversionFunctionGraphSchema>()->ArePinsCompatible(PreviousDataPin, Pin, Context)
```

<a id="sym-694643"></a>

## UE::MVVM::ConversionFunctionHelper::Private::CanCreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 700 · function

```
TValueOrError<FCanSetterGraphResult,FText> UE::MVVM::ConversionFunctionHelper::Private::CanCreateSetterGraph(UBlueprint * WidgetBlueprint,const TArrayView<FMVVMConstFieldVariant> Path,const bool bIsForEvent)
```

AST · строки 700–788

```
716 Если (Path.Num() == 0)
718   Возвращает MakeError(LOCTEXT("SetterGraph_NoPath", "The path is empty."))
722 Объявляет — FCanSetterGraphResult Result;
723 Цикл — for (int32 Index = 0; Index < Path.Num() - 1; ++Index)
725   Объявляет — const FMVVMConstFieldVariant& Field = Path[Index];
726   Объявляет — TValueOrError<const UStruct*, void> ContainerAsResult = FieldPathHelper::GetFieldAsContainer(Field);
727   Если (ContainerAsResult.HasError())
729     Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_NoContainer", "Can't find the container for field {0}."), FText::FromName(Field.GetName())))
733   Если (!BindingHelper::IsValidForSourceBinding(Field))
735     Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_InvalidGetter", "The getter for field {0} can't be used."), FText::FromName(Field.GetName())))
739   Если (const UClass* Class = Cast<const UClass>(ContainerAsResult.GetValue()))
742     Записывает в Result значение FCanSetterGraphResult()
743     Записывает в Result.LocalContainerPathIndex значение Index
745   Иначе
745     Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(ContainerAsResult.GetValue()))
748       Если (!Result.bSplitPin)
750         Записывает в Result.LocalContainerPathIndex значение Index
752       Записывает в Result.bSplitPin значение true
756 Объявляет — const FMVVMConstFieldVariant& LastField = Path.Last();
757 Если (bIsForEvent)
759   Если (!BindingHelper::IsValidForEventBinding(LastField))
761     Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_InvalidSetter", "The setter for field {0} can't be used."), FText::FromName(LastField.GetName())))
764 Иначе
764   Если (!BindingHelper::IsValidForDestinationBinding(LastField))
766     Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_InvalidSetter", "The setter for field {0} can't be used."), FText::FromName(LastField.GetName())))
769 Если (Result.bSplitPin)
772   Вызывает check(Path.IsValidIndex(Result.LocalContainerPathIndex))
773   Объявляет — const FMVVMConstFieldVariant& Field = Path[Result.LocalContainerPathIndex];
774   Если (bIsForEvent)
776     Если (!BindingHelper::IsValidForEventBinding(LastField))
778       Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_ContainerSetter", "The path contains a getter of a struct that can't be set. See field {0}."), FText::FromName(Field.GetName())))
781   Иначе
781     Если (!BindingHelper::IsValidForDestinationBinding(Field))
783       Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_ContainerSetter", "The path contains a getter of a struct that can't be set. See field {0}."), FText::FromName(Field.GetName())))
787 Возвращает MakeValue(Result)
```

<a id="sym-694644"></a>

## UE::MVVM::ConversionFunctionHelper::Private::RemoveGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 790 · function

```
void UE::MVVM::ConversionFunctionHelper::Private::RemoveGraph(UBlueprint * Blueprint,bool bAddToBlueprint,Private::FCreateGraphResult & CreateGraphInternalResult)
```

AST · строки 790–796

```
792 Если (CreateGraphInternalResult.FunctionGraph && bAddToBlueprint)
794   Вызывает Blueprint->FunctionGraphs.RemoveSingleSwap(CreateGraphInternalResult.FunctionGraph)
```

<a id="sym-694645"></a>

## UE::MVVM::ConversionFunctionHelper::Private::CreateCallFunctionAndLinkNodes

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 798 · function

```
UE::MVVM::ConversionFunctionHelper::FCreateGraphResult UE::MVVM::ConversionFunctionHelper::Private::CreateCallFunctionAndLinkNodes(const TSubclassOf<UK2Node> & Node,UE::MVVM::ConversionFunctionHelper::FCreateGraphParams & InParams,UE::MVVM::ConversionFunctionHelper::Private::FCreateGraphResult & CreateGraphInternalResult,TFunctionRef<void (UK2Node *)> InitNodeCallback)
```

AST · строки 798–881

```
803 Объявляет — UE::MVVM::ConversionFunctionHelper::FCreateGraphResult Result;
804 Записывает в Result.NewGraph значение CreateGraphInternalResult.FunctionGraph
805 Записывает в Result.WrappedNode значение nullptr
806 Записывает в Result.bIsUbergraphPage значение InParams.bCreateUbergraphPage
808 Объявляет — const UMVVMConversionFunctionGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
810 Объявляет — UK2Node* CallFunctionNode = nullptr;
812 Объявляет — FGraphNodeCreator<UK2Node> CallFunctionCreator(*CreateGraphInternalResult.FunctionGraph);
813 Записывает в CallFunctionNode значение CallFunctionCreator.CreateNode(true, Node)
814 Вызывает InitNodeCallback(CallFunctionNode)
815 Записывает в CallFunctionNode->NodePosX значение 0
816 Вызывает CallFunctionCreator.Finalize()
817 Вызывает Private::MarkAsConversionFunction(CallFunctionNode, CreateGraphInternalResult.FunctionGraph)
820 Записывает в Result.WrappedNode значение CallFunctionNode
821 Вызывает Result.NamedNodes.Add(Private::NamedNodes::GeneratedCallFunction, CallFunctionNode)
824 Объявляет — UEdGraphPin* CallFunctionOutputPin = Private::FindNewOutputPin(CallFunctionNode);
825 Если (!Result.bIsUbergraphPage && CallFunctionOutputPin)
827   Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>();
828   Записывает в PinInfo->PinType значение CallFunctionOutputPin->PinType
829   Записывает в PinInfo->PinName значение CallFunctionOutputPin->GetFName()
830   Записывает в PinInfo->DesiredPinDirection значение EGPD_Input
831   Вызывает CreateGraphInternalResult.FunctionResult->UserDefinedPins.Add(PinInfo)
832   Вызывает CreateGraphInternalResult.FunctionResult->ReconstructNode()
836 Если (!Result.bIsUbergraphPage)
838   Объявляет — UEdGraphPin* FunctionEntryThenPin = CreateGraphInternalResult.FunctionEntry->GetThenPin();
839   Объявляет — UEdGraphPin* FunctionResultExecPin = CreateGraphInternalResult.FunctionResult->GetExecPin();
841   Если (!CallFunctionNode->IsNodePure())
843     Объявляет — UEdGraphPin* CallFunctionExecPin = CallFunctionNode->GetExecPin();
844     Объявляет — UEdGraphPin* CallFunctionThenPin = CallFunctionNode->GetThenPin();
846     Вызывает GraphSchema->TryCreateConnection(FunctionEntryThenPin, CallFunctionExecPin)
847     Вызывает GraphSchema->TryCreateConnection(CallFunctionThenPin, FunctionResultExecPin)
849     Записывает в CallFunctionNode->NodePosY значение 0
851   Иначе
853     Вызывает GraphSchema->TryCreateConnection(FunctionEntryThenPin, FunctionResultExecPin)
854     Записывает в CallFunctionNode->NodePosY значение 100
857 Иначе
859   Объявляет — UEdGraphPin* EventEntryThenPin = CreateGraphInternalResult.EventEntry->GetThenPin();
861   Если (!CallFunctionNode->IsNodePure())
863     Объявляет — UEdGraphPin* CallFunctionExecPin = CallFunctionNode->GetExecPin();
864     Объявляет — UEdGraphPin* CallFunctionThenPin = CallFunctionNode->GetThenPin();
866     Вызывает GraphSchema->TryCreateConnection(EventEntryThenPin, CallFunctionExecPin)
868     Записывает в CallFunctionNode->NodePosY значение 0
872 Если (!Result.bIsUbergraphPage && CallFunctionOutputPin)
874   Объявляет — UEdGraphPin* FunctionResultPin = CreateGraphInternalResult.FunctionResult->FindPin(CallFunctionOutputPin->GetFName(), EGPD_Input);
875   Вызывает check(FunctionResultPin)
877   Вызывает GraphSchema->TryCreateConnection(CallFunctionOutputPin, FunctionResultPin)
880 Возвращает Result
```

<a id="sym-694646"></a>

## UE::MVVM::ConversionFunctionHelper::Private::CreateSetterAndLinkNodes

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 883 · function

```
const TValueOrError<UE::MVVM::ConversionFunctionHelper::FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::Private::CreateSetterAndLinkNodes(const FMVVMBlueprintPropertyPath & PropertyPath,UBlueprint * Blueprint,UE::MVVM::ConversionFunctionHelper::FCreateGraphParams & InParams,UE::MVVM::ConversionFunctionHelper::FCreateGraphResult & Result,UE::MVVM::ConversionFunctionHelper::Private::FCanSetterGraphResult & CanCreateSetterGraphResult,UE::MVVM::ConversionFunctionHelper::Private::FCreateGraphResult & CreateGraphInternalResult)
```

AST · строки 883–1041

```
890 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = PropertyPath.GetCompleteFields(Blueprint);
892 Объявляет — const bool bIsEditable = false;
893 Объявляет — const bool bAddToBlueprint = !InParams.bTransient;
895 Записывает в Result.bIsUbergraphPage значение InParams.bCreateUbergraphPage
897 Объявляет — const UMVVMConversionFunctionGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
900 Объявляет — UK2Node* SetterNode = nullptr;
902 Объявляет — int32 WrapperFieldIndex = CanCreateSetterGraphResult.bSplitPin ? CanCreateSetterGraphResult.LocalContainerPathIndex : (CanCreateSetterGraphResult.LocalContainerPathIndex + 1);
903 Вызывает check(Fields.IsValidIndex(WrapperFieldIndex))
904 Объявляет — const FMVVMConstFieldVariant& WrapperField = Fields[WrapperFieldIndex];
906 Если (WrapperField.IsProperty())
908   Объявляет — FGraphNodeCreator<UK2Node_VariableSet> CallFunctionCreator(*CreateGraphInternalResult.FunctionGraph);
909   Объявляет — UK2Node_VariableSet* VariableNode = CallFunctionCreator.CreateNode(false);
910   Вызывает UEdGraphSchema_K2::ConfigureVarNode(VariableNode, WrapperField.GetName(), WrapperField.GetOwner(), Blueprint)
911   Записывает в VariableNode->NodePosX значение Result.bIsUbergraphPage ? 500 : 0
912   Вызывает CallFunctionCreator.Finalize()
914   Записывает в SetterNode значение VariableNode
916 Иначе
918   Вызывает check(!CanCreateSetterGraphResult.bSplitPin)
919   Вызывает check(WrapperField.IsFunction())
921   Объявляет — FGraphNodeCreator<UK2Node_CallFunction> CallFunctionCreator(*CreateGraphInternalResult.FunctionGraph);
922   Объявляет — UK2Node_CallFunction* CallFunctionNode = CallFunctionCreator.CreateNode();
923   Вызывает CallFunctionNode->SetFromFunction(WrapperField.GetFunction())
924   Записывает в CallFunctionNode->NodePosX значение Result.bIsUbergraphPage ? 500 : 0
925   Вызывает CallFunctionCreator.Finalize()
927   Записывает в SetterNode значение CallFunctionNode
931 Если (!Result.bIsUbergraphPage)
933   Записывает в Result.WrappedNode значение SetterNode
936 Вызывает Result.NamedNodes.Add(Private::NamedNodes::GeneratedSetter, SetterNode)
937 Вызывает Private::MarkAsConversionFunction(Result.WrappedNode, Result.NewGraph)
941 Если (CreateGraphInternalResult.FunctionResult)
943   Объявляет — UEdGraphPin* FunctionEntryThenPin = InParams.bCreateUbergraphPage ? CreateGraphInternalResult.EventEntry->GetThenPin() : CreateGraphInternalResult.FunctionEntry->GetThenPin();
944   Объявляет — UEdGraphPin* FunctionResultExecPin = CreateGraphInternalResult.FunctionResult->GetExecPin();
946   Если (SetterNode->IsNodePure())
948     Вызывает GraphSchema->TryCreateConnection(FunctionEntryThenPin, FunctionResultExecPin)
950   Иначе
952     Вызывает GraphSchema->TryCreateConnection(FunctionEntryThenPin, SetterNode->GetExecPin())
953     Вызывает GraphSchema->TryCreateConnection(SetterNode->GetThenPin(), FunctionResultExecPin)
955     Записывает в SetterNode->NodePosY значение 0
960 Объявляет — UEdGraphPin* SplitPin = nullptr;
961 Если (ensure(Fields.Num() > 0))
963   Объявляет — UEdGraphPin* WrapperSelfPin = SetterNode->FindPinChecked(UEdGraphSchema_K2::PSC_Self);
964   Объявляет — int32 ArgumentIndex = SetterNode->Pins.IndexOfByKey(WrapperSelfPin);
965   Объявляет — const float PosX = SetterNode->NodePosX;
966   Объявляет — const float PosY = SetterNode->NodePosY + ArgumentIndex * 100.0f;
968   Объявляет — EMVVMBlueprintFieldPathSource PropertyPathSource = PropertyPath.GetSource(Blueprint);
969   Объявляет — int32 NumberOfFieldExcludingThePropertyPathSource = PropertyPath.IsComponent() || PropertyPathSource == EMVVMBlueprintFieldPathSource::SelfContext ? CanCreateSetterGraphResult.LocalContainerPathIndex + 1 : CanCreateSetterGraphResult.LocalContainerPathIndex;
970   Объявляет — TValueOrError<TArray<UEdGraphPin*>, void> PropertyPathPinsResult = Private::BuildPropertyPath(Blueprint, CreateGraphInternalResult.FunctionGraph, PropertyPath, NumberOfFieldExcludingThePropertyPathSource, FVector2f(PosX, PosY));
971   Если (PropertyPathPinsResult.HasError())
973     Вызывает Private::RemoveGraph(Blueprint, bAddToBlueprint, CreateGraphInternalResult)
974     Возвращает MakeError(LOCTEXT("SetterGraph_BuildPropertyPathFail", "Can't build the path to the setter."))
978   Объявляет — int32 DeltaIndex = CanCreateSetterGraphResult.bSplitPin ? -1 : 0;
979   Объявляет — int32 WrapperPinIndex = PropertyPathPinsResult.GetValue().Num() - 1 + DeltaIndex;
980   Объявляет — UEdGraphPin* ToLinkPin = PropertyPathPinsResult.GetValue()[WrapperPinIndex];
982   Вызывает GraphSchema->TryCreateConnection(ToLinkPin, WrapperSelfPin)
984   Записывает в SplitPin значение CanCreateSetterGraphResult.bSplitPin ? PropertyPathPinsResult.GetValue().Last() : nullptr
988 Если (CanCreateSetterGraphResult.bSplitPin && SplitPin)
991   Объявляет — UK2Node* CurrentNode = SetterNode;
992   Вызывает check(CurrentNode)
993   Объявляет — TArrayView<UEdGraphPin*> InPins = CurrentNode->Pins;
994   Объявляет — TArrayView<UEdGraphPin*> OutPins = TArrayView<UEdGraphPin*>(&SplitPin, 1);
995   Объявляет — FName PinName;
996   Цикл — for (int32 Index = CanCreateSetterGraphResult.LocalContainerPathIndex; Index < Fields.Num(); ++Index)
998     Объявляет — const FMVVMConstFieldVariant& NewWrapperField = Fields[Index];
1000     Если (PinName.IsNone())
1002       Записывает в PinName значение NewWrapperField.GetName()
1004     Иначе
1006       Записывает в PinName значение FName(*FString::Printf(TEXT("%s_%s"), *PinName.ToString(), *NewWrapperField.GetName().ToString()))
1007       Цикл — for (int32 SubPinIndex = 0; SubPinIndex < InPins.Num(); ++SubPinIndex)
1009         Если (OutPins[SubPinIndex]->GetFName() != PinName)
1011           Вызывает GraphSchema->TryCreateConnection(OutPins[SubPinIndex], InPins[SubPinIndex])
1012           Записывает в InPins[SubPinIndex]->bHidden значение true
1017     Объявляет — bool bLastItem = Index == Fields.Num() - 1;
1018     Если (!bLastItem)
1020       Объявляет — UEdGraphPin** FoundInPinPtr = InPins.FindByPredicate([PinName](const UEdGraphPin* Other) { return Other->GetFName() == PinName && Other->Direction == EGPD_Input && !Other->bHidden; });
1021       Объявляет — UEdGraphPin** FoundOutPinPtr = OutPins.FindByPredicate([PinName](const UEdGraphPin* Other) { return Other->GetFName() == PinName && Other->Direction == EGPD_Output && !Other->bHidden; });
1022       Если (FoundInPinPtr == nullptr || FoundOutPinPtr == nullptr || !GraphSchema->CanSplitStructPin(**FoundInPinPtr) || !GraphSchema->CanSplitStructPin(**FoundOutPinPtr))
1027         Вызывает Private::RemoveGraph(Blueprint, bAddToBlueprint, CreateGraphInternalResult)
1028         Возвращает MakeError(FText::Format(LOCTEXT("SetterGraph_CantSplitPin", "The pin {0} can't be split."), FText::FromName(NewWrapperField.GetName())))
1031       Вызывает GraphSchema->SplitPin(*FoundInPinPtr, false)
1032       Вызывает GraphSchema->SplitPin(*FoundOutPinPtr, false)
1034       Записывает в InPins значение (*FoundInPinPtr)->SubPins
1035       Записывает в OutPins значение (*FoundOutPinPtr)->SubPins
1040 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-694647"></a>

## UE::MVVM::ConversionFunctionHelper::Private::CreateSetterAndLinkNodes::__anon631449b60702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1020 · function

```
UE::MVVM::ConversionFunctionHelper::Private::CreateSetterAndLinkNodes::__anon631449b60702(const UEdGraphPin* Other)
```

Лямбда AST · строки 1020–1020

```
1020 Захват лямбды — [PinName]
1020 Возвращает Other->GetFName() == PinName && Other->Direction == EGPD_Input && !Other->bHidden
```

<a id="sym-694648"></a>

## UE::MVVM::ConversionFunctionHelper::Private::CreateSetterAndLinkNodes::__anon631449b60802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1021 · function

```
UE::MVVM::ConversionFunctionHelper::Private::CreateSetterAndLinkNodes::__anon631449b60802(const UEdGraphPin* Other)
```

Лямбда AST · строки 1021–1021

```
1021 Захват лямбды — [PinName]
1021 Возвращает Other->GetFName() == PinName && Other->Direction == EGPD_Output && !Other->bHidden
```

<a id="sym-694649"></a>

## UE::MVVM::ConversionFunctionHelper::Private::RemoveNodesFromPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1043 · function

```
void UE::MVVM::ConversionFunctionHelper::Private::RemoveNodesFromPin(UEdGraph * FunctionGraph,UEdGraphPin * PathPin)
```

AST · строки 1043–1051

```
1045 Объявляет — TArray<TTuple<UEdGraphNode*, UEdGraphPin*>> AllNodesForPath = GetPropertyPathGraphNode(PathPin);
1046 Перебор — for (const TTuple<UEdGraphNode*, UEdGraphPin*>& Pair : AllNodesForPath)
1048   Объявляет — UEdGraphNode* Node = Pair.Get<UEdGraphNode*>();
1049   Вызывает FunctionGraph->RemoveNode(Node, true)
```

<a id="sym-694650"></a>

## UE::MVVM::ConversionFunctionHelper::Private::LinkAllNodes

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1053 · function

```
void UE::MVVM::ConversionFunctionHelper::Private::LinkAllNodes(UEdGraph * FunctionGraph,UEdGraphPin * EntryPin,UEdGraphNode * Wrapper,UK2Node_FunctionResult * FunctionResult)
```

AST · строки 1053–1092

```
1055 Вызывает check(FunctionGraph && EntryPin && Wrapper && FunctionResult)
1056 Объявляет — const UEdGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
1058 Объявляет — UEdGraphPin* ThenPin = EntryPin;
1059 Вызывает check(ThenPin)
1060 Вызывает ThenPin->BreakAllPinLinks()
1063 Перебор — for (UEdGraphPin* Pin : Wrapper->Pins)
1065   Объявляет — TArray<TTuple<UEdGraphNode*, UEdGraphPin*>> AllNodesForPath = Private::GetPropertyPathGraphNode(Pin);
1066   Перебор — for (const TTuple<UEdGraphNode*, UEdGraphPin*>& Pair : AllNodesForPath)
1068     Объявляет — UEdGraphNode* PathNode = Pair.Get<UEdGraphNode*>();
1069     Если (UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(PathNode))
1072       Если (UEdGraphPin* ExecPin = CallFunction->FindPin(UEdGraphSchema_K2::PN_Execute))
1074         Вызывает ThenPin->BreakAllPinLinks()
1075         Вызывает GraphSchema->TryCreateConnection(ThenPin, ExecPin)
1076         Записывает в ThenPin значение CallFunction->FindPinChecked(UEdGraphSchema_K2::PN_Then)
1083 Если (UEdGraphPin* CallFunctionExecPin = Wrapper->FindPin(UEdGraphSchema_K2::PN_Execute))
1085   Вызывает GraphSchema->TryCreateConnection(ThenPin, CallFunctionExecPin)
1087 Иначе
1089   Объявляет — UEdGraphPin* FunctionResultExecPin = FunctionResult->GetExecPin();
1090   Вызывает GraphSchema->TryCreateConnection(ThenPin, FunctionResultExecPin)
```

<a id="sym-694651"></a>

## UE::MVVM::ConversionFunctionHelper::Private::LinkAllNodesForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1094 · function

```
void UE::MVVM::ConversionFunctionHelper::Private::LinkAllNodesForEvent(UEdGraph * FunctionGraph,UK2Node_Event * EventEntry,UEdGraphNode * Wrapper)
```

AST · строки 1094–1128

```
1096 Вызывает check(FunctionGraph && EventEntry && Wrapper)
1097 Объявляет — const UEdGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
1099 Объявляет — UEdGraphPin* ThenPin = EventEntry->FindPinChecked(UEdGraphSchema_K2::PN_Then);
1100 Вызывает check(ThenPin)
1101 Вызывает ThenPin->BreakAllPinLinks()
1104 Перебор — for (UEdGraphPin* Pin : Wrapper->Pins)
1106   Объявляет — TArray<TTuple<UEdGraphNode*, UEdGraphPin*>> AllNodesForPath = Private::GetPropertyPathGraphNode(Pin);
1107   Перебор — for (const TTuple<UEdGraphNode*, UEdGraphPin*>& Pair : AllNodesForPath)
1109     Объявляет — UEdGraphNode* PathNode = Pair.Get<UEdGraphNode*>();
1110     Если (UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(PathNode))
1113       Если (UEdGraphPin* ExecPin = CallFunction->FindPin(UEdGraphSchema_K2::PN_Execute))
1115         Вызывает ThenPin->BreakAllPinLinks()
1116         Вызывает GraphSchema->TryCreateConnection(ThenPin, ExecPin)
1117         Записывает в ThenPin значение CallFunction->FindPinChecked(UEdGraphSchema_K2::PN_Then)
1124 Если (UEdGraphPin* CallFunctionExecPin = Wrapper->FindPin(UEdGraphSchema_K2::PN_Execute))
1126   Вызывает GraphSchema->TryCreateConnection(ThenPin, CallFunctionExecPin)
```

<a id="sym-694652"></a>

## UE::MVVM::ConversionFunctionHelper::RequiresWrapper

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1131 · function

```
bool UE::MVVM::ConversionFunctionHelper::RequiresWrapper(const UFunction * ConversionFunction)
```

AST · строки 1131–1144

```
1133 Если (ConversionFunction == nullptr)
1135   Возвращает false
1138 Объявляет — TValueOrError<TArray<const FProperty*>, FText> ArgumentsResult = UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(ConversionFunction);
1139 Если (ArgumentsResult.HasValue())
1141   Возвращает (ArgumentsResult.GetValue().Num() > 1)
1143 Возвращает false
```

<a id="sym-694653"></a>

## UE::MVVM::ConversionFunctionHelper::IsInputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1146 · function

```
bool UE::MVVM::ConversionFunctionHelper::IsInputPin(const UEdGraphPin * Pin)
```

AST · строки 1146–1149

```
1148 Возвращает Private::IsSystemInputPin(Pin) && Pin->PinName != UEdGraphSchema_K2::PN_Self
```

<a id="sym-694654"></a>

## UE::MVVM::ConversionFunctionHelper::CreateWrapperName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1151 · function

```
FName UE::MVVM::ConversionFunctionHelper::CreateWrapperName(const FMVVMBlueprintViewBinding & Binding,bool bSourceToDestination)
```

AST · строки 1151–1159

```
1153 Объявляет — TStringBuilder<256> StringBuilder;
1154 Операция — StringBuilder << TEXT("__")
1155 Операция — StringBuilder << Binding.GetFName()
1156 Операция — StringBuilder << (bSourceToDestination ? TEXT("_SourceToDest") : TEXT("_DestToSource"))
1158 Возвращает FName(StringBuilder.ToString())
```

<a id="sym-694655"></a>

## UE::MVVM::ConversionFunctionHelper::CanCreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1161 · function

```
TValueOrError<void,FText> UE::MVVM::ConversionFunctionHelper::CanCreateSetterGraph(UBlueprint * Blueprint,const FMVVMBlueprintPropertyPath & PropertyPath)
```

AST · строки 1161–1170

```
1163 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = PropertyPath.GetCompleteFields(Blueprint);
1164 Объявляет — TValueOrError<Private::FCanSetterGraphResult, FText> Result = Private::CanCreateSetterGraph(Blueprint, Fields, false);
1165 Если (Result.HasError())
1167   Возвращает MakeError(Result.StealError())
1169 Возвращает MakeValue()
```

<a id="sym-694656"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1172 · function

```
TValueOrError<FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(UBlueprint * Blueprint,FName GraphName,const UFunction * Signature,const FMVVMBlueprintPropertyPath & PropertyPath,FCreateGraphParams InParams)
```

AST · строки 1172–1202

```
1174 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = PropertyPath.GetCompleteFields(Blueprint);
1175 Объявляет — TValueOrError<Private::FCanSetterGraphResult, FText> CanCreateSetterGraphResult = Private::CanCreateSetterGraph(Blueprint, Fields, InParams.bIsForEvent);
1176 Если (CanCreateSetterGraphResult.HasError())
1178   Возвращает MakeError(CanCreateSetterGraphResult.StealError())
1181 Объявляет — const bool bIsEditable = false;
1182 Объявляет — const bool bAddToBlueprint = !InParams.bTransient;
1184 Объявляет — Private::FCreateGraphParams CreateGraphParams;
1185 Записывает в CreateGraphParams.bIsConst значение InParams.bIsConst
1186 Записывает в CreateGraphParams.bIsEditable значение bIsEditable
1187 Записывает в CreateGraphParams.bAddToBlueprint значение bAddToBlueprint
1189 Объявляет — Private::FCreateGraphResult CreateGraphInternalResult = Private::CreateGraph(Blueprint, GraphName, Signature, CreateGraphParams);
1191 Если (CreateGraphInternalResult.FunctionGraph == nullptr || CreateGraphInternalResult.FunctionEntry == nullptr)
1193   Вызывает Private::RemoveGraph(Blueprint, bAddToBlueprint, CreateGraphInternalResult)
1194   Возвращает MakeError(LOCTEXT("SetterGraph_CreateGraphFail", "Can create the graph object."))
1197 Объявляет — FCreateGraphResult Result;
1198 Записывает в Result.NewGraph значение CreateGraphInternalResult.FunctionGraph
1199 Записывает в Result.WrappedNode значение nullptr
1201 Возвращает Private::CreateSetterAndLinkNodes(PropertyPath, Blueprint, InParams, Result, CanCreateSetterGraphResult.GetValue(), CreateGraphInternalResult)
```

<a id="sym-694657"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1204 · function

```
TValueOrError<FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(UBlueprint * Blueprint,FName GraphName,const TSubclassOf<UK2Node> Node,const FMVVMBlueprintPropertyPath & PropertyPath,FCreateGraphParams InParams)
```

AST · строки 1204–1287

```
1206 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = PropertyPath.GetCompleteFields(Blueprint);
1207 Объявляет — TValueOrError<Private::FCanSetterGraphResult, FText> CanCreateSetterGraphResult = Private::CanCreateSetterGraph(Blueprint, Fields, InParams.bIsForEvent);
1208 Если (CanCreateSetterGraphResult.HasError())
1210   Возвращает MakeError(CanCreateSetterGraphResult.StealError())
1213 Объявляет — const bool bIsEditable = false;
1214 Объявляет — const bool bAddToBlueprint = !InParams.bTransient;
1216 Объявляет — Private::FCreateGraphParams CreateGraphParams;
1217 Записывает в CreateGraphParams.bIsConst значение InParams.bIsConst
1218 Записывает в CreateGraphParams.bIsEditable значение bIsEditable
1219 Записывает в CreateGraphParams.bAddToBlueprint значение bAddToBlueprint
1220 Записывает в CreateGraphParams.bCreateUbergraphPage значение InParams.bCreateUbergraphPage
1222 Объявляет — Private::FCreateGraphResult CreateGraphInternalResult = Private::CreateGraph(Blueprint, GraphName, nullptr, CreateGraphParams);
1224 Если (CreateGraphInternalResult.FunctionGraph == nullptr || (!CreateGraphInternalResult.FunctionEntry && !CreateGraphInternalResult.EventEntry))
1226   Вызывает Private::RemoveGraph(Blueprint, bAddToBlueprint, CreateGraphInternalResult)
1227   Возвращает MakeError(LOCTEXT("SetterGraph_CreateGraphFail", "Can create the graph object."))
1230 Объявляет — FCreateGraphResult Result = CreateCallFunctionAndLinkNodes(Node, InParams, CreateGraphInternalResult, [](UK2Node*) {});
1233 Объявляет — TValueOrError<FCreateGraphResult, FText> LinkedSetterGraph = Private::CreateSetterAndLinkNodes(PropertyPath, Blueprint, InParams, Result, CanCreateSetterGraphResult.GetValue(), CreateGraphInternalResult);
1235 Объявляет — const UMVVMAsyncConversionFunctionGraphSchema* GraphSchema = GetDefault<UMVVMAsyncConversionFunctionGraphSchema>();
1237 Если (!LinkedSetterGraph.HasError())
1239   Объявляет — UK2Node** SetterNodeItr = LinkedSetterGraph.GetValue().NamedNodes.Find(Private::NamedNodes::GeneratedSetter);
1240   Объявляет — UK2Node** CallFunctionNodeItr = LinkedSetterGraph.GetValue().NamedNodes.Find(Private::NamedNodes::GeneratedCallFunction);
1242   Если (SetterNodeItr && CallFunctionNodeItr)
1244     Объявляет — UK2Node* SetterNode = *SetterNodeItr;
1245     Объявляет — UK2Node* CallFunctionNode = *CallFunctionNodeItr;
1246     Объявляет — UEdGraphPin* AsyncCompletedPin = CallFunctionNode->FindPinChecked(UEdGraphSchema_K2::PN_Completed);
1249     Если (AsyncCompletedPin)
1251       Объявляет — UMVVMK2Node_AreSourcesValidForBinding* BranchNode = nullptr;
1253       Объявляет — FGraphNodeCreator<UMVVMK2Node_AreSourcesValidForBinding> BranchNodeCreator(*LinkedSetterGraph.GetValue().NewGraph);
1254       Записывает в BranchNode значение BranchNodeCreator.CreateNode(false, UMVVMK2Node_AreSourcesValidForBinding::StaticClass())
1255       Записывает в BranchNode->NodePosX значение SetterNode->NodePosX
1256       Записывает в BranchNode->NodePosY значение SetterNode->NodePosY - 300
1257       Вызывает BranchNodeCreator.Finalize()
1260       Если (ensure(BranchNode))
1262         Вызывает GraphSchema->TryCreateConnection(AsyncCompletedPin, BranchNode->GetExecPin())
1263         Вызывает GraphSchema->TryCreateConnection(BranchNode->GetThenPin(), SetterNode->GetExecPin())
1268     Если (AsyncCompletedPin)
1270       Объявляет — UClass* BlueprintClass = Blueprint->SkeletonGeneratedClass ? Blueprint->SkeletonGeneratedClass : Blueprint->GeneratedClass;
1272       Если (UEdGraphPin* SetterParamPin = SetterNode->FindPin(PropertyPath.GetFieldNames(BlueprintClass).Last()))
1274         Вызывает GraphSchema->TryCreateConnection(CallFunctionNode->GetAllPins().Last(), SetterParamPin)
1276       Иначе
1279         Вызывает GraphSchema->TryCreateConnection(CallFunctionNode->GetAllPins().Last(), SetterNode->GetAllPins().Last())
1286 Возвращает LinkedSetterGraph
```

<a id="sym-694658"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph::__anon631449b60902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1230 · function

```
UE::MVVM::ConversionFunctionHelper::CreateSetterGraph::__anon631449b60902(UK2Node*)
```

Лямбда AST · строки 1230–1230

```
1230 Захват лямбды — []
1230 Пустое тело функции.
```

<a id="sym-694659"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1289 · function

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * Blueprint,FName GraphName,const UFunction * Signature,const UFunction * FunctionToWrap,FCreateGraphParams InParams)
```

AST · строки 1289–1357

```
1291 Объявляет — bool bIsEditable = false;
1292 Объявляет — bool bAddToBlueprint = !InParams.bTransient;
1293 Объявляет — bool bIsUbergraphPage = false;
1295 Объявляет — Private::FCreateGraphParams CreateGraphParams;
1296 Записывает в CreateGraphParams.bIsConst значение InParams.bIsConst
1297 Записывает в CreateGraphParams.bIsEditable значение bIsEditable
1298 Записывает в CreateGraphParams.bAddToBlueprint значение bAddToBlueprint
1299 Записывает в CreateGraphParams.bCreateUbergraphPage значение bIsUbergraphPage
1301 Объявляет — Private::FCreateGraphResult NewGraph = Private::CreateGraph(Blueprint, GraphName, Signature, CreateGraphParams);
1302 Объявляет — const UMVVMConversionFunctionGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
1305 Объявляет — const FProperty* ReturnProperty = UE::MVVM::BindingHelper::GetReturnProperty(FunctionToWrap);
1306 Если (ReturnProperty)
1308   Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>();
1309   Вызывает GraphSchema->ConvertPropertyToPinType(ReturnProperty, PinInfo->PinType)
1310   Записывает в PinInfo->PinName значение ReturnProperty->GetFName()
1311   Записывает в PinInfo->DesiredPinDirection значение EGPD_Input
1312   Вызывает NewGraph.FunctionResult->UserDefinedPins.Add(PinInfo)
1313   Вызывает NewGraph.FunctionResult->ReconstructNode()
1316 Объявляет — UK2Node_CallFunction* CallFunctionNode = nullptr;
1318 Объявляет — FGraphNodeCreator<UK2Node_CallFunction> CallFunctionCreator(*NewGraph.FunctionGraph);
1319 Записывает в CallFunctionNode значение CallFunctionCreator.CreateNode()
1320 Вызывает CallFunctionNode->SetFromFunction(FunctionToWrap)
1321 Записывает в CallFunctionNode->NodePosX значение 0
1322 Вызывает CallFunctionCreator.Finalize()
1323 Вызывает Private::MarkAsConversionFunction(CallFunctionNode, NewGraph.FunctionGraph)
1328 Объявляет — UEdGraphPin* FunctionEntryThenPin = NewGraph.FunctionEntry->GetThenPin();
1329 Объявляет — UEdGraphPin* FunctionResultExecPin = NewGraph.FunctionResult->GetExecPin();
1331 Если (!CallFunctionNode->IsNodePure())
1333   Объявляет — UEdGraphPin* CallFunctionExecPin = CallFunctionNode->GetExecPin();
1334   Объявляет — UEdGraphPin* CallFunctionThenPin = CallFunctionNode->GetThenPin();
1336   Вызывает GraphSchema->TryCreateConnection(FunctionEntryThenPin, CallFunctionExecPin)
1337   Вызывает GraphSchema->TryCreateConnection(CallFunctionThenPin, FunctionResultExecPin)
1339   Записывает в CallFunctionNode->NodePosY значение 0
1341 Иначе
1343   Вызывает GraphSchema->TryCreateConnection(FunctionEntryThenPin, FunctionResultExecPin)
1344   Записывает в CallFunctionNode->NodePosY значение 100
1348 Если (ReturnProperty)
1350   Объявляет — UEdGraphPin* FunctionReturnPin = CallFunctionNode->FindPin(ReturnProperty->GetName(), EGPD_Output);
1351   Объявляет — UEdGraphPin* FunctionResultPin = NewGraph.FunctionResult->FindPin(ReturnProperty->GetFName(), EGPD_Input);
1352   Вызывает check(FunctionResultPin && FunctionReturnPin)
1353   Вызывает GraphSchema->TryCreateConnection(FunctionReturnPin, FunctionResultPin)
1356 Возвращает FCreateGraphResult{ NewGraph.FunctionGraph , CallFunctionNode, TMap<FName, UK2Node*>{}, bIsUbergraphPage }
```

<a id="sym-694660"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1359 · function

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * Blueprint,FName GraphName,const UFunction * Signature,TSubclassOf<UK2Node> NodeType,FCreateGraphParams InParams,TFunctionRef<void (UK2Node *)> InitNodeCallback)
```

AST · строки 1359–1374

```
1361 Объявляет — bool bIsEditable = false;
1362 Объявляет — bool bAddToBlueprint = !InParams.bTransient;
1364 Объявляет — Private::FCreateGraphParams CreateGraphParams;
1365 Записывает в CreateGraphParams.bIsConst значение InParams.bIsConst
1366 Записывает в CreateGraphParams.bIsEditable значение bIsEditable
1367 Записывает в CreateGraphParams.bAddToBlueprint значение bAddToBlueprint
1368 Записывает в CreateGraphParams.bCreateUbergraphPage значение InParams.bCreateUbergraphPage
1370 Объявляет — Private::FCreateGraphResult CreateGraphInternalResult = Private::CreateGraph(Blueprint, GraphName, Signature, CreateGraphParams);
1371 Объявляет — FCreateGraphResult Result = CreateCallFunctionAndLinkNodes(NodeType, InParams, CreateGraphInternalResult, InitNodeCallback);
1373 Возвращает Result
```

<a id="sym-694661"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1378 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TValueOrError<FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const FMVVMBlueprintPropertyPath & PropertyPath,bool bIsConst,bool bTransient,const bool bIsForEvent)
```

AST · строки 1378–1386

```
1380 Объявляет — FCreateGraphParams Params;
1381 Записывает в Params.bIsConst значение bIsConst
1382 Записывает в Params.bTransient значение bTransient
1383 Записывает в Params.bIsForEvent значение bIsForEvent
1385 Возвращает CreateSetterGraph(WidgetBlueprint, GraphName, Signature, PropertyPath, Params)
```

<a id="sym-694662"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1388 · function

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const UFunction * FunctionToWrap,bool bIsConst,bool bTransient)
```

AST · строки 1388–1395

```
1390 Объявляет — FCreateGraphParams Params;
1391 Записывает в Params.bIsConst значение bIsConst
1392 Записывает в Params.bTransient значение bTransient
1394 Возвращает CreateGraph(WidgetBlueprint, GraphName, Signature, FunctionToWrap, Params)
```

<a id="sym-694663"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1397 · function

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const TSubclassOf<UK2Node> Node,bool bIsConst,bool bTransient,TFunctionRef<void (UK2Node *)> InitNodeCallback)
```

AST · строки 1397–1404

```
1399 Объявляет — FCreateGraphParams Params;
1400 Записывает в Params.bIsConst значение bIsConst
1401 Записывает в Params.bTransient значение bTransient
1403 Возвращает CreateGraph(WidgetBlueprint, GraphName, Signature, Node, Params, InitNodeCallback)
```

<a id="sym-694664"></a>

## UE::MVVM::ConversionFunctionHelper::InsertEarlyExitBranchNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1408 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UK2Node * UE::MVVM::ConversionFunctionHelper::InsertEarlyExitBranchNode(UEdGraph * Graph,TSubclassOf<UK2Node> BranchNodeType)
```

AST · строки 1408–1441

```
1410 Если (Graph == nullptr || BranchNodeType.Get() == nullptr)
1412   Возвращает nullptr
1415 Объявляет — UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(Graph);
1416 Если (FunctionEntry == nullptr)
1418   Возвращает nullptr
1421 Объявляет — UK2Node* BranchNode = nullptr;
1423 Объявляет — FGraphNodeCreator<UK2Node> BranchNodeCreator(*Graph);
1424 Записывает в BranchNode значение BranchNodeCreator.CreateNode(true, BranchNodeType.Get())
1425 Записывает в BranchNode->NodePosX значение FunctionEntry->NodePosX
1426 Записывает в BranchNode->NodePosY значение FunctionEntry->NodePosY+100
1427 Вызывает BranchNodeCreator.Finalize()
1430 Объявляет — const UEdGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
1432 Объявляет — UEdGraphPin* EntryThenPin = FunctionEntry->FindPinChecked(UEdGraphSchema_K2::PN_Then);
1433 Объявляет — UEdGraphPin* BranchThenPin = BranchNode->FindPinChecked(UEdGraphSchema_K2::PN_Then, EEdGraphPinDirection::EGPD_Output);
1434 Вызывает GraphSchema->MovePinLinks(*EntryThenPin, *BranchThenPin, true, false)
1436 Объявляет — UEdGraphPin* BranchInputPin = BranchNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute, EEdGraphPinDirection::EGPD_Input);
1437 Вызывает GraphSchema->TryCreateConnection(EntryThenPin, BranchInputPin)
1440 Возвращает BranchNode
```

<a id="sym-694665"></a>

## UE::MVVM::ConversionFunctionHelper::GetWrapperNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1443 · function

```
UK2Node * UE::MVVM::ConversionFunctionHelper::GetWrapperNode(const UEdGraph * Graph)
```

AST · строки 1443–1476

```
1445 Если (Graph == nullptr)
1447   Возвращает nullptr
1450 Объявляет — FName ConversionFunctionMetadataKey = Private::ConversionFunctionMetadataKey.Resolve();
1451 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1454   Если (Cast<UK2Node>(Node) && Node->GetPackage()->GetMetaData().HasValue(Node, ConversionFunctionMetadataKey))
1456     Возвращает CastChecked<UK2Node>(Node)
1460 Если (UK2Node_FunctionResult* FunctionResult = Private::FindFunctionResult(Graph))
1462   Перебор — for (UEdGraphPin* GraphPin : FunctionResult->Pins)
1464     Если (GraphPin->GetFName() != UEdGraphSchema_K2::PN_Execute && GraphPin->LinkedTo.Num() == 1)
1466       Если (UK2Node* Node = Cast<UK2Node>(GraphPin->LinkedTo[0]->GetOwningNode()))
1468         Вызывает Private::MarkAsConversionFunction(Node, Graph)
1469         Возвращает Node
1475 Возвращает nullptr
```

<a id="sym-694666"></a>

## UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1478 · function

```
FMVVMBlueprintPropertyPath UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin(const UBlueprint * Blueprint,const UEdGraphPin * Pin,bool bSkipResolve)
```

AST · строки 1478–1486

```
1480 Если (Pin == nullptr || Pin->LinkedTo.Num() == 0)
1482   Возвращает FMVVMBlueprintPropertyPath()
1485 Возвращает Private::GetPropertyPathForPin(Blueprint, Pin, bSkipResolve)
```

<a id="sym-694667"></a>

## UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1488 · function

```
void UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(const UBlueprint * Blueprint,const FMVVMBlueprintPropertyPath & PropertyPath,UEdGraphPin * PathPin)
```

AST · строки 1488–1586

```
1490 Если (PathPin == nullptr)
1492   Завершает вызов без значения
1495 Объявляет — UEdGraphNode* ConversionNode = PathPin->GetOwningNode();
1496 Объявляет — UEdGraph* FunctionGraph = ConversionNode ? ConversionNode->GetGraph() : nullptr;
1497 Объявляет — const UEdGraphSchema* Schema = GetDefault<UMVVMConversionFunctionGraphSchema>();
1499 Объявляет — UK2Node* K2ConversionNode = Cast<UK2Node>(ConversionNode);
1500 Если (K2ConversionNode && FunctionGraph)
1502   Если (UE::MVVM::ConversionFunctionHelper::IsAsyncNode(K2ConversionNode->GetClass()))
1504     Объявляет — UK2Node_Event* ConversionEventEntry = Private::FindEventEntry(FunctionGraph);
1507     Вызывает Private::RemoveNodesFromPin(FunctionGraph, PathPin)
1510     Если (PropertyPath.IsValid())
1512       Объявляет — const int32 ArgumentIndex = K2ConversionNode->Pins.IndexOfByPredicate([PathPin](const UEdGraphPin* Other){ return Other == PathPin; });
1513       Если (!ensure(K2ConversionNode->Pins.IsValidIndex(ArgumentIndex)))
1515         Завершает вызов без значения
1518       Объявляет — const int32 NumberOfFields = PropertyPath.IsComponent() ? PropertyPath.GetCompleteFields(Blueprint).Num() : PropertyPath.GetFieldPaths().Num();
1519       Объявляет — const float PosX = K2ConversionNode->NodePosX;
1520       Объявляет — const float PosY = K2ConversionNode->NodePosY + ArgumentIndex * 100;
1521       Объявляет — TValueOrError<TArray<UEdGraphPin*>, void> BuildPropertyPathResult = Private::BuildPropertyPath(Blueprint, FunctionGraph, PropertyPath, NumberOfFields, FVector2f(PosX, PosY));
1522       Если (BuildPropertyPathResult.HasError())
1524         Завершает вызов без значения
1528       Вызывает Schema->TryCreateConnection(BuildPropertyPathResult.GetValue().Last(), PathPin)
1532     Вызывает Private::LinkAllNodesForEvent(FunctionGraph, ConversionEventEntry, K2ConversionNode)
1536 Если (!FunctionGraph || !ConversionNode)
1538   Завершает вызов без значения
1541 Объявляет — UK2Node_FunctionEntry* ConversionFunctionEntry = Private::FindFunctionEntry(FunctionGraph);
1542 Объявляет — UK2Node_FunctionResult* ConversionFunctionResult = Private::FindFunctionResult(FunctionGraph);
1544 Если (!ConversionFunctionEntry || !ConversionFunctionResult)
1546   Завершает вызов без значения
1550 Вызывает Private::RemoveNodesFromPin(FunctionGraph, PathPin)
1552 Объявляет — UEdGraphPin* EntryPin = ConversionFunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then);
1554 Если (UEdGraphPin* ExecutePin = ConversionNode->FindPin(UEdGraphSchema_K2::PN_Execute))
1556   Если (!ExecutePin->LinkedTo.IsEmpty())
1558     Записывает в EntryPin значение ExecutePin->LinkedTo[0]
1563 Если (PropertyPath.IsValid())
1565   Объявляет — const int32 ArgumentIndex = ConversionNode->Pins.IndexOfByPredicate([PathPin](const UEdGraphPin* Other){ return Other == PathPin; });
1566   Если (!ensure(ConversionNode->Pins.IsValidIndex(ArgumentIndex)))
1568     Завершает вызов без значения
1571   Объявляет — const int32 NumberOfFields = PropertyPath.IsComponent() ? PropertyPath.GetCompleteFields(Blueprint).Num() : PropertyPath.GetFieldPaths().Num();
1572   Объявляет — const float PosX = ConversionNode->NodePosX;
1573   Объявляет — const float PosY = ConversionNode->NodePosY + ArgumentIndex * 100;
1574   Объявляет — TValueOrError<TArray<UEdGraphPin*>, void> BuildPropertyPathResult = Private::BuildPropertyPath(Blueprint, FunctionGraph, PropertyPath, NumberOfFields, FVector2f(PosX, PosY));
1575   Если (BuildPropertyPathResult.HasError())
1577     Завершает вызов без значения
1581   Вызывает Schema->TryCreateConnection(BuildPropertyPathResult.GetValue().Last(), PathPin)
1585 Вызывает Private::LinkAllNodes(FunctionGraph, EntryPin, ConversionNode, ConversionFunctionResult)
```

<a id="sym-694668"></a>

## UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin::__anon631449b60a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1512 · function

```
UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin::__anon631449b60a02(const UEdGraphPin* Other)
```

Лямбда AST · строки 1512–1512

```
1512 Захват лямбды — [PathPin]
1512 Возвращает Other == PathPin
```

<a id="sym-694669"></a>

## UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin::__anon631449b60b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1565 · function

```
UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin::__anon631449b60b02(const UEdGraphPin* Other)
```

Лямбда AST · строки 1565–1565

```
1565 Захват лямбды — [PathPin]
1565 Возвращает Other == PathPin
```

<a id="sym-694670"></a>

## UE::MVVM::ConversionFunctionHelper::GetPropertyPathForArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1588 · function

```
FMVVMBlueprintPropertyPath UE::MVVM::ConversionFunctionHelper::GetPropertyPathForArgument(const UBlueprint * WidgetBlueprint,const UK2Node_CallFunction * FunctionNode,FName ArgumentName,bool bSkipResolve)
```

AST · строки 1588–1592

```
1590 Объявляет — const UEdGraphPin* ArgumentPin = FunctionNode->FindPin(ArgumentName, EGPD_Input);
1591 Возвращает GetPropertyPathForPin(WidgetBlueprint, ArgumentPin, bSkipResolve)
```

<a id="sym-694671"></a>

## UE::MVVM::ConversionFunctionHelper::FindPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1594 · function

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::FindPin(const UEdGraph * Graph,const TArrayView<const FName> PinNames)
```

AST · строки 1594–1603

```
1596 Если (PinNames.Num() == 0 || Graph == nullptr)
1598   Возвращает nullptr
1601 Объявляет — const UEdGraphNode* CurrentGraphNode = GetWrapperNode(Graph);
1602 Возвращает FindPin(CurrentGraphNode, PinNames)
```

<a id="sym-694672"></a>

## UE::MVVM::ConversionFunctionHelper::FindPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1605 · function

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::FindPin(const UEdGraphNode * Node,const TArrayView<const FName> PinNames)
```

AST · строки 1605–1629

```
1607 Если (PinNames.Num() == 0 || Node == nullptr)
1609   Возвращает nullptr
1612 Цикл — for (int32 Index = 0; Index < PinNames.Num() - 1; ++Index)
1614   Объявляет — FName PinName = PinNames[Index];
1615   Объявляет — const UEdGraphPin* Pin = Node->FindPin(PinName);
1616   Если (Pin == nullptr || Pin->LinkedTo.Num() != 1)
1618     Возвращает nullptr
1620   Записывает в Node значение Pin->LinkedTo[0]->GetOwningNode()
1621   Если (Node == nullptr)
1623     Возвращает nullptr
1627 Возвращает Node ? Node->FindPin(PinNames.Last()) : nullptr
```

<a id="sym-694673"></a>

## UE::MVVM::ConversionFunctionHelper::FindPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1631 · function

```
TArray<FName> UE::MVVM::ConversionFunctionHelper::FindPinId(const UEdGraphPin * GraphPin)
```

AST · строки 1631–1661

```
1633 Если (GraphPin == nullptr)
1635   Возвращает TArray<FName>()
1638 Объявляет — const UEdGraphNode* ConversionFunctionNode = GetWrapperNode(GraphPin->GetOwningNode()->GetGraph());
1639 Если (ConversionFunctionNode == nullptr)
1641   Возвращает TArray<FName>()
1644 Объявляет — TArray<FName> Result;
1645 Цикл с условием — while (GraphPin)
1647   Вызывает Result.Insert(GraphPin->GetFName(), 0)
1648   Объявляет — const UEdGraphNode* CurrentGraphNode = GraphPin->GetOwningNode();
1649   Если (ConversionFunctionNode == CurrentGraphNode)
1651     Выходит из ближайшего цикла или switch — break;
1653   Объявляет — const UEdGraphPin* OutputPin = Private::FindNewOutputPin(CurrentGraphNode);
1654   Если (OutputPin->LinkedTo.Num() != 1)
1656     Выходит из ближайшего цикла или switch — break;
1658   Записывает в GraphPin значение OutputPin->LinkedTo[0]
1660 Возвращает Result
```

<a id="sym-694674"></a>

## UE::MVVM::ConversionFunctionHelper::FindInputPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1663 · function

```
TArray<UEdGraphPin * > UE::MVVM::ConversionFunctionHelper::FindInputPins(const UK2Node * Node)
```

AST · строки 1663–1680

```
1665 Объявляет — TArray<UEdGraphPin*> Result;
1666 Если (Node == nullptr)
1668   Возвращает Result
1671 Вызывает Result.Reserve(Node->Pins.Num())
1672 Перебор — for (UEdGraphPin* GraphPin : Node->Pins)
1674   Если (IsInputPin(GraphPin))
1676     Вызывает Result.Add(GraphPin)
1679 Возвращает Result
```

<a id="sym-694675"></a>

## UE::MVVM::ConversionFunctionHelper::FindOutputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1682 · function

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::FindOutputPin(const UK2Node * Node)
```

AST · строки 1682–1685

```
1684 Возвращает Node? Private::FindNewOutputPin(Node) : nullptr
```

<a id="sym-694676"></a>

## UE::MVVM::ConversionFunctionHelper::SetMetaData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1687 · function

```
void UE::MVVM::ConversionFunctionHelper::SetMetaData(UEdGraph * NewGraph,FName MetaData,FStringView Value)
```

AST · строки 1687–1697

```
1689 Если (NewGraph == nullptr || MetaData.IsNone())
1691   Завершает вызов без значения
1693 Если (UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(NewGraph))
1695   Вызывает FunctionEntry->MetaData.SetMetaData(MetaData, Value)
```

<a id="sym-694677"></a>

## UE::MVVM::ConversionFunctionHelper::MarkNodeAsAutoPromote

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1699 · function

```
void UE::MVVM::ConversionFunctionHelper::MarkNodeAsAutoPromote(UEdGraphNode * Node)
```

AST · строки 1699–1705

```
1701 Если (Node && !Node->NodeComment.Contains(Private::AutoPromoteFunctionMetadataKey))
1703   Вызывает Node->NodeComment.Append(Private::AutoPromoteFunctionMetadataKey)
```

<a id="sym-694678"></a>

## UE::MVVM::ConversionFunctionHelper::IsAutoPromoteNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1707 · function

```
bool UE::MVVM::ConversionFunctionHelper::IsAutoPromoteNode(const UEdGraphNode * Node)
```

AST · строки 1707–1710

```
1709 Возвращает Node && Node->NodeComment.Contains(Private::AutoPromoteFunctionMetadataKey)
```

<a id="sym-694679"></a>

## UE::MVVM::ConversionFunctionHelper::IsAsyncNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1712 · function

```
bool UE::MVVM::ConversionFunctionHelper::IsAsyncNode(const TSubclassOf<UK2Node> Node)
```

AST · строки 1712–1724

```
1717 Если (!Node)
1719   Возвращает false
1722 Возвращает Node->GetDefaultObject<UK2Node>()->IsCompatibleWithGraph(UMVVMFakeTestUbergraph::StaticClass()->GetDefaultObject<UEdGraph>()) && !Node->GetDefaultObject<UK2Node>()->IsCompatibleWithGraph(UMVVMFakeTestFunctiongraph::StaticClass()->GetDefaultObject<UEdGraph>())
```

<a id="sym-694680"></a>

## UE::MVVM::ConversionFunctionHelper::MarkNodeToKeepConnections

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1726 · function

```
void UE::MVVM::ConversionFunctionHelper::MarkNodeToKeepConnections(const UK2Node * Node)
```

AST · строки 1726–1728

```
1727 Пустое тело функции.
```

<a id="sym-694681"></a>

## UE::MVVM::ConversionFunctionHelper::IsNodeMarkedToKeepConnections

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Bindings/MVVMConversionFunctionHelper.cpp, строка 1730 · function

```
bool UE::MVVM::ConversionFunctionHelper::IsNodeMarkedToKeepConnections(const UK2Node * Node)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1730–1733

```
1732 Возвращает false
```

<a id="sym-694682"></a>

## UMVVMBlueprintViewExtension_ListViewBase::Precompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintListViewBaseExtension.cpp, строка 21 · function

```
void UMVVMBlueprintViewExtension_ListViewBase::Precompile(UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile * Compiler,UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 21–149

```
23 Вызывает check (Compiler)
24 Объявляет — auto VerifyViewmodelTypeMatch = [this, Compiler](const TSubclassOf<UUserWidget> EntryWidgetClass, const FMVVMBlueprintPropertyPath& EntryViewModelPath, const FName& ContainerWidgetName) { bool bFoundSetterBinding = false; // Find bindings that have write fields with metadata "ViewmodelBlueprintWidgetExtension", these are setter functions for assigning a viewmodel array. // Use their corresponding read field to get the expected type of entry viewmodel, and compare it against the one that user selected in the details panel. for (const UE::MVVM::Compiler::FCompilerBindingHandle& Binding : Compiler->GetAllBindings()) { TArray<UE::MVVM::FMVVMConstFieldVariant> WriteFields = Compiler->GetBindingWriteFields(Binding); for (int32 FieldIndex = 1; FieldIndex < WriteFields.Num(); FieldIndex++) { UE::MVVM::FMVVMConstFieldVariant& PathField = WriteFields[FieldIndex]; UE::MVVM::FMVVMConstFieldVariant& ParentPathField = WriteFields[FieldIndex - 1]; if (PathField.IsFunction() && ParentPathField.IsProperty() && ContainerWidgetName == ParentPathField.GetName()) { const FString MetaData = PathField.GetFunction()->GetMetaData("ViewmodelBlueprintWidgetExtension"); if (MetaData.Equals("EntryViewmodel", ESearchCase::IgnoreCase)) { if (const FProperty* SourceProperty = Compiler->GetBindingSourceProperty(Binding)) { if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SourceProperty)) { // This is the viewmodel that the user selected from the details panel TArray<UE::MVVM::FMVVMConstFieldVariant> SelectedVMFields = EntryViewModelPath.GetFields(EntryWidgetClass); if (SelectedVMFields.Num() > 0) { UE::MVVM::FMVVMConstFieldVariant SelectedVMPropertyField = SelectedVMFields.Last(); if (SelectedVMPropertyField.IsProperty()) { bFoundSetterBinding = true; const FProperty* SelectedVMProperty = SelectedVMPropertyField.GetProperty(); if (!ArrayProperty->Inner->SameType(SelectedVMProperty)) { const FText UserSelectedViewmodelType = FText::FromString(SelectedVMProperty->GetCPPType()); const FText ArraySetterFunctionViewmodelType = FText::FromString(ArrayProperty->Inner->GetCPPType()); Compiler->AddMessageForBinding(Binding, FText::Format(LOCTEXT("EntryViewModelTypeMismatch", "The entry viewmodel type {0} does not match the array of viewmodels of type {1}."), UserSelectedViewmodelType, ArraySetterFunctionViewmodelType), UE::MVVM::Compiler::EMessageType::Error); Compiler->MarkPrecompileStepInvalid(); break; } } } } } // No need to look into the next fields of this write path, we have found the field with ViewmodelBlueprintWidgetExtension metadata. // We will go to the next binding break; } } } } if (!bFoundSetterBinding && EntryViewModelId.IsValid()) { Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionNoSetterBindingFound", "No binding found from an array of viewmodels to {0} -> SetListItems. Please add this binding or remove the Viewmodel extension on widget {0} from its details panel."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Warning); } };
83 Если (UWidget* const* FoundList = Compiler->GetWidgetNameToWidgetPointerMap().Find(WidgetName))
85   Если (UListViewBase* ListViewBase = Cast<UListViewBase>(*FoundList))
87     Объявляет — TSubclassOf<UUserWidget> EntryWidgetClass = ListViewBase->GetEntryWidgetClass();
88     Если (EntryWidgetClass.Get())
90       Объявляет — UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::FObjectFieldPathArgs AddObjFieldPathArgs(Class, WidgetName.ToString(), UListViewBase::StaticClass());
91       Объявляет — TValueOrError<UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = Compiler->AddObjectFieldPath(AddObjFieldPathArgs);
92       Если (FieldPathResult.HasError() || !FieldPathResult.GetValue().IsValid())
94         Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("CouldNotCreateSourceFieldPath", "Couldn't create the source field path '{0}'. {1}"), FText::FromName(WidgetName), FieldPathResult.GetError()), UE::MVVM::Compiler::EMessageType::Error)
95         Вызывает Compiler->MarkPrecompileStepInvalid()
96         Завершает вызов без значения
99       Записывает в WidgetPathHandle значение FieldPathResult.StealValue()
101       Если (const UWidgetBlueprint* EntryBlueprint = Cast<UWidgetBlueprint>(EntryWidgetClass->ClassGeneratedBy))
103         Если (const UMVVMBlueprintView* EntryBPView = GetEntryWidgetBlueprintView(EntryBlueprint))
105           Если (const FMVVMBlueprintViewModelContext* ViewModelContext = EntryBPView->FindViewModel(EntryViewModelId))
107             Объявляет — const FName EntryViewModelName = ViewModelContext->GetViewModelName();
110             Объявляет — FMVVMBlueprintPropertyPath SelectedViewModel;
111             Вызывает SelectedViewModel.SetViewModelId(EntryViewModelId)
112             Объявляет — FProperty* ViewModelProperty = FindFProperty<FProperty>(*EntryWidgetClass, EntryViewModelName);
113             Вызывает SelectedViewModel.AppendPropertyPath(EntryBlueprint, UE::MVVM::FMVVMConstFieldVariant(ViewModelProperty))
115             Вызывает VerifyViewmodelTypeMatch(EntryWidgetClass, SelectedViewModel, ListViewBase->GetFName())
117           Иначе
121             Записывает в EntryViewModelId значение FGuid()
122             Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionEntryVMDeleted", "No viewmodel selected for entry widget {0}. Please select a viewmodel for it via the details panel or remove the Viewmodel extension on the containing widget {1}."), EntryWidgetClass->GetDisplayNameText(), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
126         Иначе
130           Записывает в EntryViewModelId значение FGuid()
131           Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionEntryHasNoView", "Entry widget {0} doesn't have a View. Consider adding a binding to it or remove the MVVM extension on the containing widget {1}."), EntryWidgetClass->GetDisplayNameText(), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
134       Иначе
136         Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionEntryWidgetBlueprintNotFound", "No widget blueprint was found for entry widget {0}. The MVVM extension on the containing widget {1} won't work."), EntryWidgetClass->GetDisplayNameText(), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
140   Иначе
142     Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionWidgetNotListViewBase", "Widget {0} is not a UListViewBase but has a MVVMViewBlueprintListViewBaseExtension."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
145 Иначе
147   Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionInvalidWidgetName", "Widget with name {0} doesn't exist in the widget blueprint but a viewmodel widget extension exists that is attached to it."), FText::FromName(WidgetName)),UE::MVVM::Compiler::EMessageType::Error)
```

<a id="sym-694683"></a>

## UMVVMBlueprintViewExtension_ListViewBase::Precompile::__anon2b160b0b0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintListViewBaseExtension.cpp, строка 25 · function

```
UMVVMBlueprintViewExtension_ListViewBase::Precompile::__anon2b160b0b0102(const TSubclassOf<UUserWidget> EntryWidgetClass, const FMVVMBlueprintPropertyPath& EntryViewModelPath, const FName& ContainerWidgetName)
```

Лямбда AST · строки 25–81

```
24 Захват лямбды — [this, Compiler]
26 Объявляет — bool bFoundSetterBinding = false;
30 Перебор — for (const UE::MVVM::Compiler::FCompilerBindingHandle& Binding : Compiler->GetAllBindings())
32   Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> WriteFields = Compiler->GetBindingWriteFields(Binding);
33   Цикл — for (int32 FieldIndex = 1; FieldIndex < WriteFields.Num(); FieldIndex++)
35     Объявляет — UE::MVVM::FMVVMConstFieldVariant& PathField = WriteFields[FieldIndex];
36     Объявляет — UE::MVVM::FMVVMConstFieldVariant& ParentPathField = WriteFields[FieldIndex - 1];
37     Если (PathField.IsFunction() && ParentPathField.IsProperty() && ContainerWidgetName == ParentPathField.GetName())
39       Объявляет — const FString MetaData = PathField.GetFunction()->GetMetaData("ViewmodelBlueprintWidgetExtension");
40       Если (MetaData.Equals("EntryViewmodel", ESearchCase::IgnoreCase))
42         Если (const FProperty* SourceProperty = Compiler->GetBindingSourceProperty(Binding))
44           Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SourceProperty))
47             Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> SelectedVMFields = EntryViewModelPath.GetFields(EntryWidgetClass);
48             Если (SelectedVMFields.Num() > 0)
50               Объявляет — UE::MVVM::FMVVMConstFieldVariant SelectedVMPropertyField = SelectedVMFields.Last();
52               Если (SelectedVMPropertyField.IsProperty())
54                 Записывает в bFoundSetterBinding значение true
55                 Объявляет — const FProperty* SelectedVMProperty = SelectedVMPropertyField.GetProperty();
56                 Если (!ArrayProperty->Inner->SameType(SelectedVMProperty))
58                   Объявляет — const FText UserSelectedViewmodelType = FText::FromString(SelectedVMProperty->GetCPPType());
59                   Объявляет — const FText ArraySetterFunctionViewmodelType = FText::FromString(ArrayProperty->Inner->GetCPPType());
60                   Вызывает Compiler->AddMessageForBinding(Binding, FText::Format(LOCTEXT("EntryViewModelTypeMismatch", "The entry viewmodel type {0} does not match the array of viewmodels of type {1}."), UserSelectedViewmodelType, ArraySetterFunctionViewmodelType), UE::MVVM::Compiler::EMessageType::Error)
61                   Вызывает Compiler->MarkPrecompileStepInvalid()
62                   Выходит из ближайшего цикла или switch — break;
71         Выходит из ближайшего цикла или switch — break;
77 Если (!bFoundSetterBinding && EntryViewModelId.IsValid())
79   Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionNoSetterBindingFound", "No binding found from an array of viewmodels to {0} -> SetListItems. Please add this binding or remove the Viewmodel extension on widget {0} from its details panel."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Warning)
```

<a id="sym-694684"></a>

## UMVVMBlueprintViewExtension_ListViewBase::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintListViewBaseExtension.cpp, строка 151 · function

```
void UMVVMBlueprintViewExtension_ListViewBase::Compile(UE::MVVM::Compiler::IMVVMBlueprintViewCompile * Compiler,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 151–194

```
153 Вызывает check(Compiler)
155 Если (UWidget* const* FoundList = Compiler->GetWidgetNameToWidgetPointerMap().Find(WidgetName))
157   Если (UListViewBase* ListViewBase = Cast<UListViewBase>(*FoundList))
159     Объявляет — TSubclassOf<UUserWidget> EntryWidgetClass = ListViewBase->GetEntryWidgetClass();
160     Если (EntryWidgetClass.Get())
162       Вызывает check(WidgetPathHandle.IsValid())
165       Объявляет — const TValueOrError<FMVVMVCompiledFieldPath, void> CompiledFieldPath = Compiler->GetFieldPath(WidgetPathHandle);
166       Если (CompiledFieldPath.HasError())
168         Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("CompiledFieldPathForWidgetNotGenerated", "The field path for widget {0} was not generated."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
169         Вызывает Compiler->MarkCompileStepInvalid()
170         Завершает вызов без значения
175       Если (const UWidgetBlueprint* EntryBlueprint = Cast<UWidgetBlueprint>(EntryWidgetClass->ClassGeneratedBy))
177         Если (const UMVVMBlueprintView* EntryBPView = GetEntryWidgetBlueprintView(EntryBlueprint))
179           Если (const FMVVMBlueprintViewModelContext* ViewModelContext = EntryBPView->FindViewModel(EntryViewModelId))
182             Объявляет — UMVVMViewClassExtension* NewExtensionObj = Compiler->CreateViewClassExtension(UMVVMViewListViewBaseClassExtension::StaticClass());
183             Объявляет — UMVVMViewListViewBaseClassExtension* NewExtension = CastChecked<UMVVMViewListViewBaseClassExtension>(NewExtensionObj);
185             Объявляет — const FName EntryViewModelName = ViewModelContext->GetViewModelName();
186             Вызывает NewExtension->Initialize(UMVVMViewListViewBaseClassExtension::FInitListViewBaseExtensionArgs(WidgetName, EntryViewModelName, CompiledFieldPath.GetValue()))
```

<a id="sym-694685"></a>

## UMVVMBlueprintViewExtension_ListViewBase::GetEntryWidgetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintListViewBaseExtension.cpp, строка 196 · function

```
const UMVVMBlueprintView * UMVVMBlueprintViewExtension_ListViewBase::GetEntryWidgetBlueprintView(const UWidgetBlueprint * EntryWidgetBlueprint) const
```

AST · строки 196–209

```
198 Если (EntryWidgetBlueprint)
200   Если (const UMVVMWidgetBlueprintExtension_View* EntryWidgetExtension = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(EntryWidgetBlueprint))
202     Если (const UMVVMBlueprintView* EntryWidgetView = EntryWidgetExtension->GetBlueprintView())
204       Возвращает EntryWidgetView
208 Возвращает nullptr
```

<a id="sym-694686"></a>

## UMVVMBlueprintViewExtension_ListViewBase::WidgetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintListViewBaseExtension.cpp, строка 211 · function

```
bool UMVVMBlueprintViewExtension_ListViewBase::WidgetRenamed(FName OldName,FName NewName)
```

AST · строки 211–220

```
213 Если (WidgetName == OldName)
215   Вызывает Modify()
216   Записывает в WidgetName значение NewName
217   Возвращает true
219 Возвращает false
```

<a id="sym-694687"></a>

## UMVVMBlueprintViewExtension_PanelWidget::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 23 · function

```
TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetProperty> UMVVMBlueprintViewExtension_PanelWidget::AddProperties()
```

AST · строки 23–41

```
25 Объявляет — TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetProperty> PropertiesToAdd;
27 Если (!WidgetName.IsNone())
30   Записывает в PanelPropertyName значение FName(FString::Printf(TEXT("%s_%s"), *WidgetName.ToString(), *FString(TEXT("Viewmodel_Extension"))))
31   Объявляет — UE::MVVM::Compiler::FBlueprintViewUserWidgetProperty Property;
32   Записывает в Property.AuthoritativeClass значение UMVVMPanelWidgetViewExtension::StaticClass()
33   Записывает в Property.DisplayName значение FText::FromName(PanelPropertyName)
34   Записывает в Property.Name значение PanelPropertyName
35   Записывает в Property.CategoryName значение TEXT("PanelWidgetExtension")
36   Записывает в Property.bReadOnly значение true
37   Вызывает PropertiesToAdd.Add(Property)
40 Возвращает PropertiesToAdd
```

<a id="sym-694688"></a>

## UMVVMBlueprintViewExtension_PanelWidget::AddWidgetProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 43 · function

```
TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetWidgetProperty> UMVVMBlueprintViewExtension_PanelWidget::AddWidgetProperties()
```

AST · строки 43–56

```
45 Объявляет — TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetWidgetProperty> WidgetPropertiesToAdd;
47 Если (!WidgetName.IsNone())
50   Объявляет — UE::MVVM::Compiler::FBlueprintViewUserWidgetWidgetProperty WidgetProperty;
51   Записывает в WidgetProperty.WidgetName значение WidgetName
52   Вызывает WidgetPropertiesToAdd.Add(WidgetProperty)
55 Возвращает WidgetPropertiesToAdd
```

<a id="sym-694689"></a>

## UMVVMBlueprintViewExtension_PanelWidget::Precompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 58 · function

```
void UMVVMBlueprintViewExtension_PanelWidget::Precompile(UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile * Compiler,UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 58–188

```
60 Вызывает check (Compiler)
61 Объявляет — auto VerifyViewmodelTypeMatch = [this, Compiler](const TSubclassOf<UUserWidget> InEntryWidgetClass, const FMVVMBlueprintPropertyPath& EntryViewModelPath, const FName& PropertyName) { bool bFoundSetterBinding = false; // Find bindings that have write fields with metadata "ViewmodelBlueprintWidgetExtension", these are setter functions for assigning a viewmodel array. // Use their corresponding read field to get the expected type of entry viewmodel, and compare it against the one that user selected in the details panel. for (const UE::MVVM::Compiler::FCompilerBindingHandle& Binding : Compiler->GetAllBindings()) { TArray<UE::MVVM::FMVVMConstFieldVariant> WriteFields = Compiler->GetBindingWriteFields(Binding); for (int32 FieldIndex = 1; FieldIndex < WriteFields.Num(); FieldIndex++) { UE::MVVM::FMVVMConstFieldVariant& PathField = WriteFields[FieldIndex]; UE::MVVM::FMVVMConstFieldVariant& ParentPathField = WriteFields[FieldIndex - 1]; if (PathField.IsFunction() && ParentPathField.IsProperty() && PropertyName == ParentPathField.GetName()) { const FString MetaData = PathField.GetFunction()->GetMetaData("ViewmodelBlueprintWidgetExtension"); if (MetaData.Equals("EntryViewmodel", ESearchCase::IgnoreCase)) { if (const FProperty* SourceProperty = Compiler->GetBindingSourceProperty(Binding)) { if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SourceProperty)) { // This is the viewmodel that the user selected from the details panel TArray<UE::MVVM::FMVVMConstFieldVariant> SelectedVMFields = EntryViewModelPath.GetFields(InEntryWidgetClass); if (SelectedVMFields.Num() > 0) { UE::MVVM::FMVVMConstFieldVariant SelectedVMPropertyField = SelectedVMFields.Last(); if (SelectedVMPropertyField.IsProperty()) { bFoundSetterBinding = true; const FProperty* SelectedVMProperty = SelectedVMPropertyField.GetProperty(); if (!ArrayProperty->Inner->SameType(SelectedVMProperty)) { const FText UserSelectedViewmodelType = FText::FromString(SelectedVMProperty->GetCPPType()); const FText ArraySetterFunctionViewmodelType = FText::FromString(ArrayProperty->Inner->GetCPPType()); Compiler->AddMessageForBinding(Binding, FText::Format(LOCTEXT("EntryViewModelTypeMismatch", "The entry viewmodel type {0} does not match the array of viewmodels of type {1}."), UserSelectedViewmodelType, ArraySetterFunctionViewmodelType), UE::MVVM::Compiler::EMessageType::Error); Compiler->MarkPrecompileStepInvalid(); break; } } } } } // No need to look into the next fields of this write path, we have found the field with ViewmodelBlueprintWidgetExtension metadata. // We will go to the next binding break; } } } } if (!bFoundSetterBinding && EntryViewModelId.IsValid()) { Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionNoSetterBindingFound", "No binding found from an array of viewmodels to {0} -> SetItems. Please find {0} on the root widget and add this binding or remove the Viewmodel extension on widget {1} from its details panel."), FText::FromName(PanelPropertyName), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Warning); } };
120 Если (UWidget* const* FoundPanel = Compiler->GetWidgetNameToWidgetPointerMap().Find(WidgetName))
122   Если (UPanelWidget* PanelWidget = Cast<UPanelWidget>(*FoundPanel))
124     Если (EntryWidgetClass.Get())
126       Объявляет — UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::FObjectFieldPathArgs AddObjFieldPathArgs(Class, WidgetName.ToString(), UPanelWidget::StaticClass());
127       Объявляет — TValueOrError<UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = Compiler->AddObjectFieldPath(AddObjFieldPathArgs);
128       Если (FieldPathResult.HasError() || !FieldPathResult.GetValue().IsValid())
130         Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("CouldNotCreateSourceFieldPath", "Couldn't create the source field path '{0}'. {1}. Make sure '{0}' is marked as 'Is Variable'."), FText::FromName(WidgetName), FieldPathResult.GetError()), UE::MVVM::Compiler::EMessageType::Error)
131         Вызывает Compiler->MarkPrecompileStepInvalid()
132         Завершает вызов без значения
134       Записывает в WidgetPathHandle значение FieldPathResult.StealValue()
136       Если (const UWidgetBlueprint* EntryBlueprint = Cast<UWidgetBlueprint>(EntryWidgetClass->ClassGeneratedBy))
138         Если (const UMVVMBlueprintView* EntryBPView = GetEntryWidgetBlueprintView(EntryBlueprint))
140           Если (const FMVVMBlueprintViewModelContext* ViewModelContext = EntryBPView->FindViewModel(EntryViewModelId))
142             Объявляет — const FName EntryViewModelName = ViewModelContext->GetViewModelName();
145             Объявляет — FMVVMBlueprintPropertyPath SelectedViewModel;
146             Вызывает SelectedViewModel.SetViewModelId(EntryViewModelId)
147             Объявляет — FProperty* ViewModelProperty = FindFProperty<FProperty>(*EntryWidgetClass, EntryViewModelName);
148             Вызывает SelectedViewModel.AppendPropertyPath(EntryBlueprint, UE::MVVM::FMVVMConstFieldVariant(ViewModelProperty))
150             Вызывает VerifyViewmodelTypeMatch(EntryWidgetClass, SelectedViewModel, PanelPropertyName)
152           Иначе
156             Записывает в EntryViewModelId значение FGuid()
157             Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionEntryVMDeleted", "No viewmodel selected for entry widget {0}. Please select a viewmodel for it via the details panel or remove the Viewmodel extension on the containing widget {1}."), EntryWidgetClass->GetDisplayNameText(), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
161         Иначе
165           Записывает в EntryViewModelId значение FGuid()
166           Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionEntryHasNoView", "Entry widget {0} doesn't have a View. Consider adding a binding to it or remove the MVVM extension on the containing widget {1}."), EntryWidgetClass->GetDisplayNameText(), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
169       Иначе
171         Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionEntryWidgetBlueprintNotFound", "No widget blueprint was found for entry widget {0}. The MVVM extension on the containing widget {1} won't work."), EntryWidgetClass->GetDisplayNameText(), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
174     Иначе
176       Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionWidgetNoEntryClass", "Widget {0} doesn't have an entry widget class. Consider assigning it in the details panel or remove the Viewmodel extension on the widget."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
179   Иначе
181     Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionWidgetNotPanelWidget", "Widget {0} is not a UPanelWidget but has a MVVMViewBlueprintPanelWidgetExtension."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
184 Иначе
186   Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionInvalidWidgetName", "Widget with name {0} doesn't exist in the widget blueprint but a viewmodel widget extension exists that is attached to it."), FText::FromName(WidgetName)),UE::MVVM::Compiler::EMessageType::Error)
```

<a id="sym-694690"></a>

## UMVVMBlueprintViewExtension_PanelWidget::Precompile::__anon0a2cdaad0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 62 · function

```
UMVVMBlueprintViewExtension_PanelWidget::Precompile::__anon0a2cdaad0102(const TSubclassOf<UUserWidget> InEntryWidgetClass, const FMVVMBlueprintPropertyPath& EntryViewModelPath, const FName& PropertyName)
```

Лямбда AST · строки 62–118

```
61 Захват лямбды — [this, Compiler]
63 Объявляет — bool bFoundSetterBinding = false;
67 Перебор — for (const UE::MVVM::Compiler::FCompilerBindingHandle& Binding : Compiler->GetAllBindings())
69   Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> WriteFields = Compiler->GetBindingWriteFields(Binding);
70   Цикл — for (int32 FieldIndex = 1; FieldIndex < WriteFields.Num(); FieldIndex++)
72     Объявляет — UE::MVVM::FMVVMConstFieldVariant& PathField = WriteFields[FieldIndex];
73     Объявляет — UE::MVVM::FMVVMConstFieldVariant& ParentPathField = WriteFields[FieldIndex - 1];
74     Если (PathField.IsFunction() && ParentPathField.IsProperty() && PropertyName == ParentPathField.GetName())
76       Объявляет — const FString MetaData = PathField.GetFunction()->GetMetaData("ViewmodelBlueprintWidgetExtension");
77       Если (MetaData.Equals("EntryViewmodel", ESearchCase::IgnoreCase))
79         Если (const FProperty* SourceProperty = Compiler->GetBindingSourceProperty(Binding))
81           Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SourceProperty))
84             Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> SelectedVMFields = EntryViewModelPath.GetFields(InEntryWidgetClass);
85             Если (SelectedVMFields.Num() > 0)
87               Объявляет — UE::MVVM::FMVVMConstFieldVariant SelectedVMPropertyField = SelectedVMFields.Last();
89               Если (SelectedVMPropertyField.IsProperty())
91                 Записывает в bFoundSetterBinding значение true
92                 Объявляет — const FProperty* SelectedVMProperty = SelectedVMPropertyField.GetProperty();
93                 Если (!ArrayProperty->Inner->SameType(SelectedVMProperty))
95                   Объявляет — const FText UserSelectedViewmodelType = FText::FromString(SelectedVMProperty->GetCPPType());
96                   Объявляет — const FText ArraySetterFunctionViewmodelType = FText::FromString(ArrayProperty->Inner->GetCPPType());
97                   Вызывает Compiler->AddMessageForBinding(Binding, FText::Format(LOCTEXT("EntryViewModelTypeMismatch", "The entry viewmodel type {0} does not match the array of viewmodels of type {1}."), UserSelectedViewmodelType, ArraySetterFunctionViewmodelType), UE::MVVM::Compiler::EMessageType::Error)
98                   Вызывает Compiler->MarkPrecompileStepInvalid()
99                   Выходит из ближайшего цикла или switch — break;
108         Выходит из ближайшего цикла или switch — break;
114 Если (!bFoundSetterBinding && EntryViewModelId.IsValid())
116   Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("PreCompileMVVMWidgetExtensionNoSetterBindingFound", "No binding found from an array of viewmodels to {0} -> SetItems. Please find {0} on the root widget and add this binding or remove the Viewmodel extension on widget {1} from its details panel."), FText::FromName(PanelPropertyName), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Warning)
```

<a id="sym-694691"></a>

## UMVVMBlueprintViewExtension_PanelWidget::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 190 · function

```
void UMVVMBlueprintViewExtension_PanelWidget::Compile(UE::MVVM::Compiler::IMVVMBlueprintViewCompile * Compiler,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 190–231

```
192 Вызывает check(Compiler)
194 Если (UWidget* const* FoundPanel = Compiler->GetWidgetNameToWidgetPointerMap().Find(WidgetName))
196   Если (UPanelWidget* PanelWidget = Cast<UPanelWidget>(*FoundPanel))
198     Если (EntryWidgetClass.Get())
200       Вызывает check(WidgetPathHandle.IsValid())
203       Объявляет — const TValueOrError<FMVVMVCompiledFieldPath, void> CompiledFieldPath = Compiler->GetFieldPath(WidgetPathHandle);
204       Если (CompiledFieldPath.HasError())
206         Вызывает Compiler->AddMessage(FText::Format(LOCTEXT("CompiledFieldPathForWidgetNotGenerated", "The field path for widget {0} was not generated."), FText::FromName(WidgetName)), UE::MVVM::Compiler::EMessageType::Error)
207         Вызывает Compiler->MarkCompileStepInvalid()
208         Завершает вызов без значения
213       Если (const UWidgetBlueprint* EntryBlueprint = Cast<UWidgetBlueprint>(EntryWidgetClass->ClassGeneratedBy))
215         Если (const UMVVMBlueprintView* EntryBPView = GetEntryWidgetBlueprintView(EntryBlueprint))
217           Если (const FMVVMBlueprintViewModelContext* ViewModelContext = EntryBPView->FindViewModel(EntryViewModelId))
220             Объявляет — UMVVMViewClassExtension* NewExtensionObj = Compiler->CreateViewClassExtension(UMVVMViewPanelWidgetClassExtension::StaticClass());
221             Объявляет — UMVVMViewPanelWidgetClassExtension* NewExtension = CastChecked<UMVVMViewPanelWidgetClassExtension>(NewExtensionObj);
223             Объявляет — const FName EntryViewModelName = ViewModelContext->GetViewModelName();
224             Вызывает NewExtension->Initialize(UMVVMViewPanelWidgetClassExtension::FInitPanelWidgetExtensionArgs(WidgetName, EntryViewModelName, CompiledFieldPath.GetValue(), EntryWidgetClass, SlotObj, PanelPropertyName, ViewModelContext->NotifyFieldValueClass))
```

<a id="sym-694692"></a>

## UMVVMBlueprintViewExtension_PanelWidget::GetEntryWidgetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 233 · function

```
const UMVVMBlueprintView * UMVVMBlueprintViewExtension_PanelWidget::GetEntryWidgetBlueprintView(const UWidgetBlueprint * EntryWidgetBlueprint) const
```

AST · строки 233–246

```
235 Если (EntryWidgetBlueprint)
237   Если (const UMVVMWidgetBlueprintExtension_View* EntryWidgetExtension = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(EntryWidgetBlueprint))
239     Если (const UMVVMBlueprintView* EntryWidgetView = EntryWidgetExtension->GetBlueprintView())
241       Возвращает EntryWidgetView
245 Возвращает nullptr
```

<a id="sym-694693"></a>

## UMVVMBlueprintViewExtension_PanelWidget::RefreshDesignerPreviewEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 248 · function

```
void UMVVMBlueprintViewExtension_PanelWidget::RefreshDesignerPreviewEntries(UPanelWidget * PanelWidget,TSubclassOf<UUserWidget> EntryWidgetClass,UPanelSlot * SlotTemplate,int32 NumDesignerPreviewEntries,bool bFullRebuild)
```

AST · строки 248–282

```
250 Если (ensure(PanelWidget))
252   Если (bFullRebuild || !EntryWidgetClass)
254     Вызывает PanelWidget->ClearChildren()
256     Если (EntryWidgetClass)
258       Цикл — for (int32 EntryIndex = 0; EntryIndex < NumDesignerPreviewEntries; ++EntryIndex)
260         Если (UUserWidget* EntryWidget = UUserWidget::CreateWidgetInstance(*PanelWidget, EntryWidgetClass, NAME_None))
262           Вызывает PanelWidget->AddChild(EntryWidget, SlotTemplate)
267   Иначе
267     Если (NumDesignerPreviewEntries > PanelWidget->GetChildrenCount())
269       Цикл — for (int32 NumToAdd = NumDesignerPreviewEntries - PanelWidget->GetChildrenCount(); NumToAdd > 0; --NumToAdd)
271         Вызывает PanelWidget->AddChild(UUserWidget::CreateWidgetInstance(*PanelWidget, EntryWidgetClass, NAME_None), SlotTemplate)
274     Иначе
274       Если (ensure(NumDesignerPreviewEntries >= 0) && NumDesignerPreviewEntries < PanelWidget->GetChildrenCount())
276         Цикл — for (int32 NumToRemove = PanelWidget->GetChildrenCount() - NumDesignerPreviewEntries; NumToRemove > 0; --NumToRemove)
278           Вызывает PanelWidget->RemoveChildAt(PanelWidget->GetChildrenCount() - 1)
```

<a id="sym-694694"></a>

## UMVVMBlueprintViewExtension_PanelWidget::WidgetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 284 · function

```
bool UMVVMBlueprintViewExtension_PanelWidget::WidgetRenamed(FName OldName,FName NewName)
```

AST · строки 284–293

```
286 Если (WidgetName == OldName)
288   Вызывает Modify()
289   Записывает в WidgetName значение NewName
290   Возвращает true
292 Возвращает false
```

<a id="sym-694695"></a>

## UMVVMBlueprintViewExtension_PanelWidget::OnPreviewContentChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Extensions/MVVMViewBlueprintPanelWidgetExtension.cpp, строка 295 · function

```
void UMVVMBlueprintViewExtension_PanelWidget::OnPreviewContentChanged(TSharedRef<SWidget> NewContent)
```

AST · строки 295–308

```
297 Если (NewContent != SNullWidget::NullWidget)
299   Объявляет — const SObjectWidget* ObjectWidget = StaticCastSharedPtr<SObjectWidget>(NewContent.ToSharedPtr()).Get();
300   Объявляет — const UUserWidget* PreviewRoot = ObjectWidget ? ObjectWidget->GetWidgetObject() : nullptr;
302   Если (UPanelWidget* PreviewWidget = PreviewRoot ? Cast<UPanelWidget>(PreviewRoot->GetWidgetFromName(WidgetName)) : nullptr)
304     Объявляет — constexpr bool bFullRebuild = false;
305     Вызывает RefreshDesignerPreviewEntries(PreviewWidget, EntryWidgetClass, SlotObj, NumDesignerPreviewEntries, bFullRebuild)
```

<a id="sym-694696"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 12 · function

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference(const UBlueprint * InContext,const UFunction * InFunction)
```

AST · строки 12–44

```
13 Инициализирует — : Type(EMVVMBlueprintFunctionReferenceType::None)
15 Объявляет — UClass* OwnerClass = InFunction ? InFunction->GetOwnerClass() : nullptr;
16 Вызывает ensure(OwnerClass)
17 Если (!OwnerClass)
19   Завершает вызов без значения
22 Записывает в Type значение EMVVMBlueprintFunctionReferenceType::Function
23 Объявляет — FName FieldName = InFunction->GetFName();
24 Объявляет — FGuid MemberGuid;
25 Вызывает UBlueprint::GetGuidFromClassByFieldName<UFunction>(OwnerClass, FieldName, MemberGuid)
28 Объявляет — bool bIsSelf = (InContext->GeneratedClass && InContext->GeneratedClass->IsChildOf(OwnerClass)) || (InContext->SkeletonGeneratedClass && InContext->SkeletonGeneratedClass->IsChildOf(OwnerClass));
30 Если (bIsSelf)
32   Вызывает FunctionReference.SetSelfMember(FieldName, MemberGuid)
34 Иначе
36   Объявляет — FGuid Guid;
37   Если (UBlueprint* VariableOwnerBP = Cast<UBlueprint>(OwnerClass->ClassGeneratedBy))
39     Записывает в OwnerClass значение VariableOwnerBP->SkeletonGeneratedClass ? VariableOwnerBP->SkeletonGeneratedClass : VariableOwnerBP->GeneratedClass
42   Вызывает FunctionReference.SetExternalMember(FieldName, OwnerClass, MemberGuid)
```

<a id="sym-694697"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 46 · function

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference(FMemberReference InReference)
```

AST · строки 46–49

```
47 Инициализирует — : FunctionReference(MoveTemp(InReference)) , Type(EMVVMBlueprintFunctionReferenceType::Function)
49 Пустое тело функции.
```

<a id="sym-694698"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 51 · function

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference(TSubclassOf<UK2Node> InNode)
```

AST · строки 51–55

```
52 Инициализирует — : Node(InNode) , Type(InNode.Get() != nullptr ? EMVVMBlueprintFunctionReferenceType::Node : EMVVMBlueprintFunctionReferenceType::None)
54 Пустое тело функции.
```

<a id="sym-694699"></a>

## FMVVMBlueprintFunctionReference::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 57 · function

```
const UFunction * FMVVMBlueprintFunctionReference::GetFunction(const UBlueprint * SelfContext) const
```

AST · строки 57–61

```
59 Объявляет — UClass* ContextClass = SelfContext->SkeletonGeneratedClass ? SelfContext->SkeletonGeneratedClass : SelfContext->GeneratedClass;
60 Возвращает GetFunction(ContextClass)
```

<a id="sym-694700"></a>

## FMVVMBlueprintFunctionReference::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 63 · function

```
const UFunction * FMVVMBlueprintFunctionReference::GetFunction(const UClass * SelfContext) const
```

AST · строки 63–80

```
65 Если (Type != EMVVMBlueprintFunctionReferenceType::Function)
67   Возвращает nullptr
70 Если (FunctionReference.GetMemberName().IsNone())
72   Возвращает nullptr
75 Если (!FBlueprintCompilationManager::IsGeneratedClassLayoutReady())
77   Записывает в SelfContext значение FBlueprintEditorUtils::GetSkeletonClass(FunctionReference.GetMemberParentClass(const_cast<UClass*>(SelfContext)))
79 Возвращает FunctionReference.ResolveMember<UFunction>(const_cast<UClass*>(SelfContext), false)
```

<a id="sym-694701"></a>

## FMVVMBlueprintFunctionReference::GetNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 82 · function

```
TSubclassOf<UK2Node> FMVVMBlueprintFunctionReference::GetNode() const
```

AST · строки 82–85

```
84 Возвращает Type == EMVVMBlueprintFunctionReferenceType::Node ? Node : TSubclassOf<UK2Node>()
```

<a id="sym-694702"></a>

## FMVVMBlueprintFunctionReference::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 87 · function

```
bool FMVVMBlueprintFunctionReference::IsValid(const UBlueprint * SelfContext) const
```

AST · строки 87–90

```
89 Возвращает GetFunction(SelfContext) != nullptr || GetNode().Get() != nullptr
```

<a id="sym-694703"></a>

## FMVVMBlueprintFunctionReference::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 92 · function

```
bool FMVVMBlueprintFunctionReference::IsValid(const UClass * SelfContext) const
```

AST · строки 92–95

```
94 Возвращает GetFunction(SelfContext) != nullptr || GetNode().Get() != nullptr
```

<a id="sym-694704"></a>

## FMVVMBlueprintFunctionReference::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 97 · function

```
bool FMVVMBlueprintFunctionReference::operator ==(const FMVVMBlueprintFunctionReference & Other) const
```

AST · строки 97–118

```
99 Если (Type != Other.Type)
101   Возвращает false
103 Выбор ветви — switch (Type)
105   Ветка EMVVMBlueprintFunctionReferenceType::Function
106     Возвращает FunctionReference.IsSameReference(Other.FunctionReference)
108   Ветка EMVVMBlueprintFunctionReferenceType::Node
109     Возвращает Node == Other.Node
111   Ветка EMVVMBlueprintFunctionReferenceType::None
112     Возвращает true
114   Ветка default
115     Вызывает check(false)
116     Возвращает false
```

<a id="sym-694705"></a>

## FMVVMBlueprintFunctionReference::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 120 · function

```
FString FMVVMBlueprintFunctionReference::ToString() const
```

AST · строки 120–130

```
122 Выбор ветви — switch (Type)
124   Ветка EMVVMBlueprintFunctionReferenceType::Function
125     Возвращает FunctionReference.GetMemberName().ToString()
126   Ветка EMVVMBlueprintFunctionReferenceType::Node
127     Возвращает Node.Get() ? Node.Get()->GetName() : FString()
129 Возвращает FString()
```

<a id="sym-694706"></a>

## FMVVMBlueprintFunctionReference::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintFunctionReference.cpp, строка 133 · function

```
FName FMVVMBlueprintFunctionReference::GetName() const
```

AST · строки 133–143

```
135 Выбор ветви — switch (Type)
137   Ветка EMVVMBlueprintFunctionReferenceType::Function
138     Возвращает FunctionReference.GetMemberName()
139   Ветка EMVVMBlueprintFunctionReferenceType::Node
140     Возвращает Node.Get() ? Node.Get()->GetFName() : FName()
142 Возвращает FName()
```

<a id="sym-694707"></a>

## UMVVMBlueprintInstancedViewModelBase::UMVVMBlueprintInstancedViewModelBase

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 21 · function

```
UMVVMBlueprintInstancedViewModelBase::UMVVMBlueprintInstancedViewModelBase()
```

AST · строки 21–24

```
23 Записывает в ParentClass значение UMVVMViewModelBase::StaticClass()
```

<a id="sym-694708"></a>

## UMVVMBlueprintInstancedViewModelBase::GenerateClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 26 · function

```
void UMVVMBlueprintInstancedViewModelBase::GenerateClass(bool bForceGeneration)
```

AST · строки 26–109

```
28 Если (ParentClass.Get() == nullptr)
30   Записывает в ParentClass значение UMVVMViewModelBase::StaticClass()
32 Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass))
34   Записывает в ParentClass значение UMVVMViewModelBase::StaticClass()
36 Если (GeneratedClassType.Get() == nullptr)
38   Записывает в GeneratedClassType значение UMVVMInstancedViewModelGeneratedClass::StaticClass()
41 Вызывает PreloadObjectsForCompilation()
43 Объявляет — UObject* PreviousClass = nullptr;
44 Если (GeneratedClass == nullptr)
46   Объявляет — UPackage* Outermost = GetOutermost();
47   Объявляет — FName NewClassName = *FString::Printf(TEXT("InstanceViewmodel%d_IC"), GetFName().GetNumber());
48   Записывает в PreviousClass значение StaticFindObjectFastInternal(nullptr, Outermost, NewClassName, EFindObjectFlags::ExactClass)
49   Если (PreviousClass)
51     Вызывает SafeRename(PreviousClass)
53   Записывает в GeneratedClass значение NewObject<UMVVMInstancedViewModelGeneratedClass>(Outermost, GeneratedClassType.Get(), NewClassName)
56 Если (bForceGeneration == false && !IsClassDirty())
58   Завершает вызов без значения
61 Объявляет — UObject* PreviousDefaultObject = GeneratedClass->GetDefaultObject(false);
62 Вызывает CleanClass()
63 Вызывает AddProperties()
64 Вызывает ConstructClass()
67 Если (PreviousClass)
69   Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(PreviousClass, GeneratedClass)
71 Если (PreviousDefaultObject)
73   Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(PreviousDefaultObject, GeneratedClass->GetDefaultObject(true))
77 Вызывает SetDefaultValues()
81 Объявляет — TMap<UObject*, UObject*> OldToNew;
82 Если (PreviousDefaultObject)
84   Вызывает OldToNew.Emplace(PreviousDefaultObject, GeneratedClass->GetDefaultObject(true))
86 Если (PreviousClass)
88   Вызывает OldToNew.Emplace(PreviousClass, GeneratedClass)
90 Вызывает OldToNew.Emplace(GeneratedClass, GeneratedClass)
91 Если (GEngine && OldToNew.Num() > 0)
93   Вызывает GEngine->NotifyToolsOfObjectReplacement(OldToNew)
98 Если (FBlueprintActionDatabase* ActionDB = FBlueprintActionDatabase::TryGet())
101   Вызывает ActionDB->RefreshClassActions(GeneratedClass)
104 Вызывает ClassGenerated()
107 Вызывает GeneratedClass->DestroyPropertiesPendingDestruction()
108 Вызывает GeneratedClass->Modify()
```

<a id="sym-694709"></a>

## UMVVMBlueprintInstancedViewModelBase::PreloadObjectsForCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 111 · function

```
void UMVVMBlueprintInstancedViewModelBase::PreloadObjectsForCompilation()
```

AST · строки 111–114

```
112 Пустое тело функции.
```

<a id="sym-694710"></a>

## UMVVMBlueprintInstancedViewModelBase::IsClassDirty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 116 · function

```
bool UMVVMBlueprintInstancedViewModelBase::IsClassDirty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-694711"></a>

## UMVVMBlueprintInstancedViewModelBase::CleanClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 121 · function

```
void UMVVMBlueprintInstancedViewModelBase::CleanClass()
```

AST · строки 121–149

```
123 Объявляет — UObject* PreviousDefaultObject = GeneratedClass->GetDefaultObject(false);
124 Если (PreviousDefaultObject)
126   Вызывает SafeRename(PreviousDefaultObject)
128 Цикл — for (TFieldIterator<UFunction> FunctionIter(GeneratedClass, EFieldIteratorFlags::ExcludeSuper); FunctionIter; ++FunctionIter)
130   Обновляет FunctionIter->FunctionFlags операцией &= с ~FUNC_Native
131   Вызывает SafeRename(*FunctionIter)
134 Цикл — for (TFieldIterator<FField> FieldIter(GeneratedClass, EFieldIteratorFlags::ExcludeSuper); FieldIter; ++FieldIter)
136   Объявляет — FName NewName = *FString::Printf(TEXT("TRASH_%s"), *FieldIter->GetName());
137   Вызывает FieldIter->Rename(NewName)
141 Вызывает GeneratedClass->PurgeClass(false)
142 Записывает в GeneratedClass->PropertyLink значение ParentClass->PropertyLink
143 Вызывает GeneratedClass->SetSuperStruct(ParentClass)
144 Записывает в GeneratedClass->ClassWithin значение UObject::StaticClass()
145 Записывает в GeneratedClass->ClassConfigName значение ParentClass->ClassConfigName
146 Обновляет GeneratedClass->ClassFlags операцией |= с CLASS_NotPlaceable
147 Записывает в GeneratedClass->NumReplicatedProperties значение 0
148 Вызывает GeneratedClass->FieldNotifies.Empty()
```

<a id="sym-694712"></a>

## UMVVMBlueprintInstancedViewModelBase::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 151 · function

```
void UMVVMBlueprintInstancedViewModelBase::AddProperties()
```

AST · строки 151–153

```
152 Пустое тело функции.
```

<a id="sym-694713"></a>

## UMVVMBlueprintInstancedViewModelBase::ConstructClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 155 · function

```
void UMVVMBlueprintInstancedViewModelBase::ConstructClass()
```

AST · строки 155–172

```
157 Вызывает check(GeneratedClass)
158 Вызывает GeneratedClass->Bind()
159 Вызывает GeneratedClass->StaticLink(true)
160 Вызывает GeneratedClass->AssembleReferenceTokenStream()
161 Вызывает ensure(GeneratedClass->ClassGeneratedBy == nullptr)
162 Вызывает ensure(GeneratedClass->GetDefaultObject(false) == nullptr)
163 Вызывает GeneratedClass->GetDefaultObject(true)
164 Вызывает GeneratedClass->UpdateCustomPropertyListForPostConstruction()
165 Вызывает GeneratedClass->SetUpRuntimeReplicationData()
167 Вызывает GeneratedClass->InitializeFieldNotifies()
170 Вызывает GeneratedClass->ClearFlags(RF_Public | RF_Transactional)
171 Вызывает GeneratedClass->GetDefaultObject(true)->ClearFlags(RF_Public)
```

<a id="sym-694714"></a>

## UMVVMBlueprintInstancedViewModelBase::SetDefaultValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 174 · function

```
void UMVVMBlueprintInstancedViewModelBase::SetDefaultValues()
```

AST · строки 174–177

```
175 Пустое тело функции.
```

<a id="sym-694715"></a>

## UMVVMBlueprintInstancedViewModelBase::ClassGenerated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 179 · function

```
void UMVVMBlueprintInstancedViewModelBase::ClassGenerated()
```

AST · строки 179–182

```
181 Вызывает GetOutermost()->Modify(true)
```

<a id="sym-694716"></a>

## UMVVMBlueprintInstancedViewModelBase::IsValidFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 184 · function

```
bool UMVVMBlueprintInstancedViewModelBase::IsValidFieldName(const FName NewPropertyName) const
```

Возвращает результат IsValidFieldName с аргументами NewPropertyName, GeneratedClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает IsValidFieldName(NewPropertyName, GeneratedClass)
```

<a id="sym-694717"></a>

## UMVVMBlueprintInstancedViewModelBase::IsValidFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 190 · function

```
bool UMVVMBlueprintInstancedViewModelBase::IsValidFieldName(const FName NewPropertyName,UStruct * NewOwner) const
```

AST · строки 190–214

```
192 Если (!FName::IsValidXName(NewPropertyName, INVALID_NAME_CHARACTERS))
194   Возвращает false
198 Цикл — for (TFieldIterator<FField> PropertyIter(NewOwner, EFieldIteratorFlags::IncludeSuper); PropertyIter; ++PropertyIter)
200   Если (PropertyIter->GetFName() == NewPropertyName)
202     Возвращает false
205 Цикл — for (TFieldIterator<UField> FunctionIter(NewOwner, EFieldIteratorFlags::IncludeSuper); FunctionIter; ++FunctionIter)
207   Если (FunctionIter->GetFName() == NewPropertyName)
209     Возвращает false
213 Возвращает true
```

<a id="sym-694718"></a>

## UMVVMBlueprintInstancedViewModelBase::CreateProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 216 · function

```
FProperty * UMVVMBlueprintInstancedViewModelBase::CreateProperty(const FProperty * FromProperty,UStruct * NewOwner)
```

AST · строки 216–219

```
218 Возвращает CreateProperty(FromProperty, NewOwner, FromProperty->GetFName())
```

<a id="sym-694719"></a>

## UMVVMBlueprintInstancedViewModelBase::CreateProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 221 · function

```
FProperty * UMVVMBlueprintInstancedViewModelBase::CreateProperty(const FProperty * FromProperty,UStruct * NewOwner,FName NewPropertyName)
```

AST · строки 221–232

```
223 Если (!IsValidFieldName(NewPropertyName))
225   Возвращает nullptr
228 Объявляет — FProperty* NewProperty = CastFieldChecked<FProperty>(FField::Duplicate(FromProperty, NewOwner, NewPropertyName));
229 Вызывает FField::CopyMetaData(FromProperty, NewProperty)
231 Возвращает NewProperty
```

<a id="sym-694720"></a>

## UMVVMBlueprintInstancedViewModelBase::InitializeProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 234 · function

```
void UMVVMBlueprintInstancedViewModelBase::InitializeProperty(FProperty * NewProperty,FInitializePropertyArgs & Args)
```

AST · строки 234–256

```
236 Если (Args.bNetwork)
238   Вызывает AddOnRepFunction(NewProperty)
241 Объявляет — EPropertyFlags NewFlags = NewProperty->GetPropertyFlags() | EPropertyFlags::CPF_Edit;
242 Если (Args.bNetwork)
244   Обновляет NewFlags операцией |= с EPropertyFlags::CPF_Net
245   Обновляет NewFlags операцией |= с !NewProperty->RepNotifyFunc.IsNone() ? EPropertyFlags::CPF_RepNotify : EPropertyFlags::CPF_None
246   Операция — ++GeneratedClass->NumReplicatedProperties
248 Обновляет NewFlags операцией |= с !Args.bPrivate ? EPropertyFlags::CPF_BlueprintVisible : EPropertyFlags::CPF_None
249 Обновляет NewFlags операцией |= с Args.bReadOnly ? EPropertyFlags::CPF_BlueprintReadOnly : EPropertyFlags::CPF_None
250 Вызывает NewProperty->SetPropertyFlags(NewFlags)
251 Если (Args.bFieldNotify)
253   Вызывает NewProperty->SetMetaData(FBlueprintMetadata::MD_FieldNotify, TEXT(""))
254   Вызывает GeneratedClass->FieldNotifies.Add(FFieldNotificationId(NewProperty->GetFName()))
```

<a id="sym-694721"></a>

## UMVVMBlueprintInstancedViewModelBase::LinkProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 258 · function

```
void UMVVMBlueprintInstancedViewModelBase::LinkProperty(FProperty * NewProperty) const
```

Передаёт управление LinkProperty с аргументами NewProperty, GeneratedClass. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает LinkProperty(NewProperty, GeneratedClass)
```

<a id="sym-694722"></a>

## UMVVMBlueprintInstancedViewModelBase::LinkProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 263 · function

```
void UMVVMBlueprintInstancedViewModelBase::LinkProperty(FProperty * NewProperty,UStruct * NewOwner) const
```

Передаёт управление NewOwner->AddCppProperty с аргументами NewProperty. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает NewOwner->AddCppProperty(NewProperty)
```

<a id="sym-694723"></a>

## UMVVMBlueprintInstancedViewModelBase::AddOnRepFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 268 · function

```
void UMVVMBlueprintInstancedViewModelBase::AddOnRepFunction(FProperty * NewProperty)
```

AST · строки 268–293

```
270 Объявляет — FString OnRepCallFunctionName = FString::Printf(TEXT("__OnRep_%s"), *NewProperty->GetName());
271 Объявляет — FName Name_OnRepCallFunctionName = *OnRepCallFunctionName;
272 Объявляет — UObject* PreviousObj = StaticFindObjectFastInternal(nullptr, GeneratedClass, Name_OnRepCallFunctionName, EFindObjectFlags::ExactClass);
273 Вызывает ensure(PreviousObj == nullptr)
274 Если (PreviousObj)
277   Завершает вызов без значения
280 Объявляет — UFunction* Func = NewObject<UFunction>(GeneratedClass, Name_OnRepCallFunctionName);
281 Обновляет Func->FunctionFlags операцией |= с FUNC_Final | FUNC_Native | FUNC_Event
282 Вызывает GeneratedClass->AddNativeFunction(*OnRepCallFunctionName, &UMVVMInstancedViewModelGeneratedClass::K2_CallNativeOnRep)
283 Вызывает GeneratedClass->AddFunctionToFunctionMap(Func, Func->GetFName())
284 Вызывает Func->Bind()
285 Вызывает Func->StaticLink(true)
287 Записывает в Func->Next значение GeneratedClass->Children
288 Записывает в GeneratedClass->Children значение Func
290 Записывает в NewProperty->RepNotifyFunc значение Func->GetFName()
292 Вызывает GeneratedClass->AddNativeRepNotifyFunction(Func, NewProperty)
```

<a id="sym-694724"></a>

## UMVVMBlueprintInstancedViewModelBase::SafeRename

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 295 · function

```
void UMVVMBlueprintInstancedViewModelBase::SafeRename(UObject * Object)
```

AST · строки 295–300

```
297 Объявляет — ERenameFlags RenameFlags = REN_NonTransactional | REN_DoNotDirty | REN_DontCreateRedirectors;
298 Объявляет — FName TrashName = MakeUniqueObjectName(GetTransientPackage(), Object->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *Object->GetName()));
299 Вызывает Object->Rename(*TrashName.ToString(), GetTransientPackage(), RenameFlags)
```

<a id="sym-694725"></a>

## UMVVMBlueprintInstancedViewModelBase::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 302 · function

```
void UMVVMBlueprintInstancedViewModelBase::SetDefaultValue(const FProperty * SourceProperty,void const * SourceValuePtr,const FProperty * DestinationProperty)
```

AST · строки 302–311

```
304 Вызывает check(DestinationProperty)
305 Вызывает check(SourceProperty)
306 Вызывает check(SourceValuePtr)
308 Объявляет — void* DestinationPtr = DestinationProperty->ContainerPtrToValuePtr<void>(GeneratedClass->GetDefaultObject());
309 Вызывает DestinationProperty->CopyCompleteValue(DestinationPtr, SourceValuePtr)
```

<a id="sym-694726"></a>

## UE::MVVM::Private::GetObjectHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 318 · function

```
uint64 UE::MVVM::Private::GetObjectHash(const UObject * Object)
```

AST · строки 318–322

```
320 Объявляет — const FString PathName = GetPathNameSafe(Object);
321 Возвращает CityHash64((const char*)GetData(PathName), PathName.Len() * sizeof(TCHAR))
```

<a id="sym-694727"></a>

## UE::MVVM::Private::CalcPropertyDescHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 324 · function

```
uint64 UE::MVVM::Private::CalcPropertyDescHash(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 324–334

```
326 Объявляет — const UStruct* ValueTypeObject = Cast<const UStruct>(Desc.ValueTypeObject);
327 Объявляет — FTopLevelAssetPath ValueTypeObjectPath = ValueTypeObject ? ValueTypeObject->GetStructPathName() : FTopLevelAssetPath();
328 Ветка препроцессора — #if WITH_EDITORONLY_DATA
329   Объявляет — const uint32 Hashes[] = { GetTypeHash(ValueTypeObjectPath), GetTypeHash(Desc.ID), GetTypeHash(Desc.Name), GetTypeHash(Desc.ValueType), GetTypeHash(Desc.ContainerTypes), GetTypeHash(Desc.MetaData) };
330   Ветка препроцессора — #else
331     Объявляет — const uint32 Hashes[] = { GetTypeHash(ValueTypeObjectPath), GetTypeHash(Desc.ID), GetTypeHash(Desc.Name), GetTypeHash(Desc.ValueType), GetTypeHash(Desc.ContainerTypes) };
333 Возвращает CityHash64((const char*)Hashes, sizeof(Hashes))
```

<a id="sym-694728"></a>

## UE::MVVM::Private::CalcPropertyDescArrayHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 336 · function

```
uint64 UE::MVVM::Private::CalcPropertyDescArrayHash(const TConstArrayView<FPropertyBagPropertyDesc> Descs)
```

AST · строки 336–345

```
338 Объявляет — uint64 Hash = 0;
339 Перебор — for (const FPropertyBagPropertyDesc& Desc : Descs)
341   Записывает в Hash значение CityHash128to64(Uint128_64(Hash, CalcPropertyDescHash(Desc)))
344 Возвращает Hash
```

<a id="sym-694729"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::IsClassDirty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 348 · function

```
bool UMVVMBlueprintInstancedViewModel_PropertyBag::IsClassDirty() const
```

AST · строки 348–356

```
350 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
351 Если (PropertyBag)
353   Возвращает UE::MVVM::Private::CalcPropertyDescArrayHash(PropertyBag->GetPropertyDescs()) != PropertiesHash
355 Возвращает PropertiesHash != 0
```

<a id="sym-694730"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::CleanClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 358 · function

```
void UMVVMBlueprintInstancedViewModel_PropertyBag::CleanClass()
```

AST · строки 358–363

```
360 Вызывает Super::CleanClass()
362 Вызывает FromPropertyToCreatedProperty.Empty()
```

<a id="sym-694731"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 365 · function

```
void UMVVMBlueprintInstancedViewModel_PropertyBag::AddProperties()
```

AST · строки 365–385

```
367 Вызывает Super::AddProperties()
369 Цикл — for (TPropertyValueIterator<FProperty> It(GetSourceStruct(), GetSourceDefaults(), EPropertyValueIteratorFlags::NoRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
371   Объявляет — const FProperty* Property = It.Key();
372   Объявляет — void const* ValuePtr = It.Value();
374   Объявляет — FProperty* NewProperty = CreateProperty(Property, GeneratedClass);
375   Если (NewProperty)
377     Объявляет — FInitializePropertyArgs Args;
378     Записывает в Args.bFieldNotify значение true
379     Вызывает InitializeProperty(NewProperty, Args)
381     Вызывает LinkProperty(NewProperty)
382     Вызывает FromPropertyToCreatedProperty.Add(Property, NewProperty)
```

<a id="sym-694732"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::SetDefaultValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 387 · function

```
void UMVVMBlueprintInstancedViewModel_PropertyBag::SetDefaultValues()
```

AST · строки 387–411

```
389 Вызывает Super::SetDefaultValues()
391 Цикл — for (TPropertyValueIterator<FProperty> It(GetSourceStruct(), GetSourceDefaults(), EPropertyValueIteratorFlags::NoRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
393   Объявляет — const FProperty* Property = It.Key();
394   Объявляет — void const* ValuePtr = It.Value();
396   Объявляет — FProperty* NewProperty = nullptr;
397   Если (FProperty** NewPropertyPtr = FromPropertyToCreatedProperty.Find(Property))
399     Записывает в NewProperty значение *NewPropertyPtr
401   Иначе
403     Записывает в NewProperty значение GeneratedClass->FindPropertyByName(Property->GetFName())
406   Если (NewProperty)
408     Вызывает SetDefaultValue(Property, ValuePtr, NewProperty)
```

<a id="sym-694733"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::ClassGenerated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 413 · function

```
void UMVVMBlueprintInstancedViewModel_PropertyBag::ClassGenerated()
```

AST · строки 413–420

```
415 Вызывает Super::ClassGenerated()
417 Вызывает FromPropertyToCreatedProperty.Empty()
418 Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
419 Записывает в PropertiesHash значение PropertyBag ? UE::MVVM::Private::CalcPropertyDescArrayHash(PropertyBag->GetPropertyDescs()) : 0
```

<a id="sym-694734"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintInstancedViewModel.cpp, строка 423 · function

```
void UMVVMBlueprintInstancedViewModel_PropertyBag::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 423–440

```
425 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
427 Объявляет — FProperty* VariableProperty = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMBlueprintInstancedViewModel_PropertyBag, Variables));
428 Объявляет — FProperty* ParentClassProperty = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMBlueprintInstancedViewModel_PropertyBag, ParentClass));
429 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* CurrentPropertyNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
430 Цикл с условием — while (CurrentPropertyNode)
432   Если (CurrentPropertyNode->GetValue() == VariableProperty || CurrentPropertyNode->GetValue() == ParentClassProperty)
434     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMBlueprintView()->GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
435     Записывает в PropertiesHash значение 0
436     Выходит из ближайшего цикла или switch — break;
438   Записывает в CurrentPropertyNode значение CurrentPropertyNode->GetNextNode()
```

<a id="sym-694735"></a>

## FMVVMBlueprintPinId::FMVVMBlueprintPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 16 · function

```
FMVVMBlueprintPinId::FMVVMBlueprintPinId(const TArrayView<const FName> Names)
```

AST · строки 16–19

```
17 Инициализирует — : PinNames(Names)
18 Пустое тело функции.
```

<a id="sym-694736"></a>

## FMVVMBlueprintPinId::FMVVMBlueprintPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 21 · function

```
FMVVMBlueprintPinId::FMVVMBlueprintPinId(TArray<FName> && Names)
```

AST · строки 21–24

```
22 Инициализирует — : PinNames(Names)
23 Пустое тело функции.
```

<a id="sym-694737"></a>

## FMVVMBlueprintPinId::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 26 · function

```
bool FMVVMBlueprintPinId::IsValid() const
```

AST · строки 26–29

```
28 Возвращает PinNames.Num() > 0 && !PinNames.Contains(FName())
```

<a id="sym-694738"></a>

## FMVVMBlueprintPinId::IsChildOf

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 31 · function

```
bool FMVVMBlueprintPinId::IsChildOf(const FMVVMBlueprintPinId & Other) const
```

AST · строки 31–46

```
33 Если (Other.PinNames.Num() >= PinNames.Num())
35   Возвращает false
38 Цикл — for (int32 Index = 0; Index < Other.PinNames.Num(); ++Index)
40   Если (Other.PinNames[Index] != PinNames[Index])
42     Возвращает false
45 Возвращает true
```

<a id="sym-694739"></a>

## FMVVMBlueprintPinId::IsDirectChildOf

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 48 · function

```
bool FMVVMBlueprintPinId::IsDirectChildOf(const FMVVMBlueprintPinId & Other) const
```

AST · строки 48–63

```
50 Если (Other.PinNames.Num() != PinNames.Num() - 1)
52   Возвращает false
55 Цикл — for (int32 Index = 0; Index < Other.PinNames.Num(); ++Index)
57   Если (Other.PinNames[Index] != PinNames[Index])
59     Возвращает false
62 Возвращает true
```

<a id="sym-694740"></a>

## FMVVMBlueprintPinId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 65 · function

```
bool FMVVMBlueprintPinId::operator ==(const FMVVMBlueprintPinId & Other) const
```

Результат определяет оператор == для левого операнда PinNames и правого операнда Other.PinNames.

AST · строки 65–68

```
67 Возвращает PinNames == Other.PinNames
```

<a id="sym-694741"></a>

## FMVVMBlueprintPinId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 70 · function

```
bool FMVVMBlueprintPinId::operator ==(const TArrayView<const FName> Other) const
```

AST · строки 70–73

```
72 Возвращает PinNames.Num() == Other.Num() && CompareItems(GetData(Other), GetData(PinNames), PinNames.Num())
```

<a id="sym-694742"></a>

## FMVVMBlueprintPinId::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 75 · function

```
FString FMVVMBlueprintPinId::ToString() const
```

AST · строки 75–87

```
77 Объявляет — TStringBuilder<256> Builder;
78 Перебор — for (FName Name : PinNames)
80   Если (Builder.Len() > 0)
82     Операция — Builder << TEXT('.')
84   Операция — Builder << Name
86 Возвращает Builder.ToString()
```

<a id="sym-694743"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 92 · function

```
FMVVMBlueprintPin::FMVVMBlueprintPin(FName InPinName)
```

AST · строки 92–95

```
93 Инициализирует — : Id(MakeArrayView(&InPinName, 1))
94 Пустое тело функции.
```

<a id="sym-694744"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 97 · function

```
FMVVMBlueprintPin::FMVVMBlueprintPin(FMVVMBlueprintPinId InPinId)
```

AST · строки 97–100

```
98 Инициализирует — : Id(MoveTemp(InPinId))
99 Пустое тело функции.
```

<a id="sym-694745"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 102 · function

```
FMVVMBlueprintPin::FMVVMBlueprintPin(const TArrayView<const FName> InPinNames)
```

AST · строки 102–105

```
103 Инициализирует — : Id(InPinNames)
104 Пустое тело функции.
```

<a id="sym-694746"></a>

## FMVVMBlueprintPin::CreateFromPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 107 · function

```
FMVVMBlueprintPin FMVVMBlueprintPin::CreateFromPin(const UBlueprint * Blueprint,const UEdGraphPin * Pin)
```

AST · строки 107–118

```
109 Объявляет — FMVVMBlueprintPin Result;
110 Записывает в Result.Id значение FMVVMBlueprintPinId(UE::MVVM::ConversionFunctionHelper::FindPinId(Pin))
111 Записывает в Result.Path значение UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin(Blueprint, Pin, true)
112 Записывает в Result.DefaultObject значение Pin->DefaultObject
113 Записывает в Result.DefaultString значение Pin->DefaultValue
114 Записывает в Result.DefaultText значение Pin->DefaultTextValue
115 Записывает в Result.bSplit значение Pin->SubPins.Num() > 0
116 Записывает в Result.Status значение Pin->bOrphanedPin ? EMVVMBlueprintPinStatus::Orphaned : EMVVMBlueprintPinStatus::Valid
117 Возвращает Result
```

<a id="sym-694747"></a>

## FMVVMBlueprintPin::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 120 · function

```
void FMVVMBlueprintPin::SetDefaultValue(UObject * Value)
```

AST · строки 120–124

```
122 Вызывает Reset()
123 Записывает в DefaultObject значение Value
```

<a id="sym-694748"></a>

## FMVVMBlueprintPin::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 126 · function

```
void FMVVMBlueprintPin::SetDefaultValue(const FText & Value)
```

AST · строки 126–130

```
128 Вызывает Reset()
129 Записывает в DefaultText значение Value
```

<a id="sym-694749"></a>

## FMVVMBlueprintPin::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 132 · function

```
void FMVVMBlueprintPin::SetDefaultValue(const FString & Value)
```

AST · строки 132–136

```
134 Вызывает Reset()
135 Записывает в DefaultString значение Value
```

<a id="sym-694750"></a>

## FMVVMBlueprintPin::SetPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 138 · function

```
void FMVVMBlueprintPin::SetPath(const FMVVMBlueprintPropertyPath & Value)
```

AST · строки 138–142

```
140 Вызывает Reset()
141 Записывает в Path значение Value
```

<a id="sym-694751"></a>

## FMVVMBlueprintPin::GetValueAsString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 144 · function

```
FString FMVVMBlueprintPin::GetValueAsString(const UClass * SelfContext) const
```

AST · строки 144–164

```
146 Если (Path.IsValid())
148   Возвращает Path.GetPropertyPath(SelfContext)
150 Иначе
150   Если (DefaultObject)
152     Возвращает DefaultObject.GetPathName()
154   Иначе
154     Если (!DefaultText.IsEmpty())
156       Объявляет — FString TextAsString;
157       Вызывает FTextStringHelper::WriteToBuffer(TextAsString, DefaultText)
158       Возвращает TextAsString
160     Иначе
162       Возвращает DefaultString
```

<a id="sym-694752"></a>

## FMVVMBlueprintPin::IsInputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 166 · function

```
bool FMVVMBlueprintPin::IsInputPin(const UEdGraphPin * Pin)
```

Возвращает результат UE::MVVM::ConversionFunctionHelper::IsInputPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает UE::MVVM::ConversionFunctionHelper::IsInputPin(Pin)
```

<a id="sym-694753"></a>

## FMVVMBlueprintPin::CopyAndReturnMissingPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 171 · function

```
TArray<FMVVMBlueprintPin> FMVVMBlueprintPin::CopyAndReturnMissingPins(UBlueprint * Blueprint,UEdGraphNode * GraphNode,const TArray<FMVVMBlueprintPin> & Pins)
```

AST · строки 171–197

```
173 Вызывает check(GraphNode)
174 Вызывает check(Blueprint)
176 Объявляет — TSet<const UEdGraphPin*> AllGraphPins;
177 Вызывает AllGraphPins.Reserve(GraphNode->Pins.Num())
178 Перебор — for (const FMVVMBlueprintPin& Pin : Pins)
180   Вызывает Pin.CopyTo(Blueprint, GraphNode)
181   Если (UEdGraphPin* GraphPin = Pin.FindGraphPin(GraphNode->GetGraph()))
183     Вызывает AllGraphPins.Add(GraphPin)
188 Объявляет — TArray<FMVVMBlueprintPin> MissingPins;
189 Перебор — for (const UEdGraphPin* GraphPin : GraphNode->Pins)
191   Если (IsInputPin(GraphPin) && !AllGraphPins.Contains(GraphPin))
193     Вызывает MissingPins.Add(FMVVMBlueprintPin::CreateFromPin(Blueprint, GraphPin))
196 Возвращает MissingPins
```

<a id="sym-694754"></a>

## FMVVMBlueprintPin::CopyTo

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 199 · function

```
void FMVVMBlueprintPin::CopyTo(const UBlueprint * Blueprint,UEdGraphNode * Node) const
```

AST · строки 199–230

```
201 Записывает в Status значение EMVVMBlueprintPinStatus::Orphaned
202 Если (UEdGraphPin* GraphPin = FindGraphPin(Node->GetGraph()))
204   Если (IsInputPin(GraphPin))
206     Записывает в Status значение EMVVMBlueprintPinStatus::Valid
207     Если (bSplit && GraphPin->SubPins.Num() == 0 && GetDefault<UEdGraphSchema_K2>()->CanSplitStructPin(*GraphPin))
209       Вызывает GetDefault<UEdGraphSchema_K2>()->SplitPin(GraphPin, false)
212     Если (Path.IsValid())
214       Вызывает UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(Blueprint, Path, GraphPin)
216     Иначе
216       Если (DefaultObject)
218         Вызывает GetDefault<UMVVMConversionFunctionGraphSchema>()->TrySetDefaultObject(*GraphPin, DefaultObject, false)
220       Иначе
220         Если (!DefaultText.IsEmpty())
222           Вызывает GetDefault<UMVVMConversionFunctionGraphSchema>()->TrySetDefaultText(*GraphPin, DefaultText, false)
224         Иначе
224           Если (!DefaultString.IsEmpty())
226             Вызывает GetDefault<UMVVMConversionFunctionGraphSchema>()->TrySetDefaultValue(*GraphPin, DefaultString, false)
```

<a id="sym-694755"></a>

## FMVVMBlueprintPin::CreateFromNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 232 · function

```
TArray<FMVVMBlueprintPin> FMVVMBlueprintPin::CreateFromNode(UBlueprint * Blueprint,UEdGraphNode * GraphNode)
```

AST · строки 232–244

```
234 Объявляет — TArray<FMVVMBlueprintPin> Result;
235 Вызывает Result.Reserve(GraphNode->Pins.Num())
236 Перебор — for (const UEdGraphPin* GraphPin : GraphNode->Pins)
238   Если (IsInputPin(GraphPin) && !GraphPin->bOrphanedPin)
240     Вызывает Result.Add(FMVVMBlueprintPin::CreateFromPin(Blueprint, GraphPin))
243 Возвращает Result
```

<a id="sym-694756"></a>

## FMVVMBlueprintPin::FindGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 246 · function

```
UEdGraphPin * FMVVMBlueprintPin::FindGraphPin(const UEdGraph * Graph) const
```

AST · строки 246–249

```
248 Возвращает UE::MVVM::ConversionFunctionHelper::FindPin(Graph, Id.GetNames())
```

<a id="sym-694757"></a>

## FMVVMBlueprintPin::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 251 · function

```
void FMVVMBlueprintPin::Reset()
```

AST · строки 251–259

```
253 Записывает в Path значение FMVVMBlueprintPropertyPath()
254 Вызывает DefaultString.Empty()
255 Записывает в DefaultText значение FText()
256 Записывает в DefaultObject значение nullptr
257 Записывает в bSplit значение false
258 Записывает в Status значение EMVVMBlueprintPinStatus::Valid
```

<a id="sym-694758"></a>

## FMVVMBlueprintPin::PostSerialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintPin.cpp, строка 261 · function

```
void FMVVMBlueprintPin::PostSerialize(const FArchive & Ar)
```

AST · строки 261–271

```
263 Если (Ar.IsLoading())
265   Если (!PinName_DEPRECATED.IsNone())
267     Записывает в Id значение FMVVMBlueprintPinId(MakeArrayView(&PinName_DEPRECATED, 1))
268     Записывает в PinName_DEPRECATED значение FName()
```

<a id="sym-694759"></a>

## UMVVMBlueprintView::UMVVMBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 20 · function

```
UMVVMBlueprintView::UMVVMBlueprintView()
```

AST · строки 20–24

```
22 Записывает в Settings значение CreateDefaultSubobject<UMVVMBlueprintViewSettings>("Settings")
23 Записывает в CompiledBindingLibraryId значение FGuid::NewGuid()
```

<a id="sym-694760"></a>

## UMVVMBlueprintView::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 26 · function

```
FMVVMBlueprintViewModelContext * UMVVMBlueprintView::FindViewModel(FGuid ViewModelId)
```

AST · строки 26–32

```
28 Возвращает AvailableViewModels.FindByPredicate([ViewModelId](const FMVVMBlueprintViewModelContext& Other) { return Other.GetViewModelId() == ViewModelId; })
```

<a id="sym-694761"></a>

## UMVVMBlueprintView::FindViewModel::__anon01daf29d0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 29 · function

```
UMVVMBlueprintView::FindViewModel::__anon01daf29d0102(const FMVVMBlueprintViewModelContext& Other)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [ViewModelId]
30 Возвращает Other.GetViewModelId() == ViewModelId
```

<a id="sym-694762"></a>

## UMVVMBlueprintView::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 34 · function

```
const FMVVMBlueprintViewModelContext * UMVVMBlueprintView::FindViewModel(FGuid ViewModelId) const
```

AST · строки 34–37

```
36 Возвращает const_cast<UMVVMBlueprintView*>(this)->FindViewModel(ViewModelId)
```

<a id="sym-694763"></a>

## UMVVMBlueprintView::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 39 · function

```
const FMVVMBlueprintViewModelContext * UMVVMBlueprintView::FindViewModel(FName ViewModel) const
```

AST · строки 39–45

```
41 Возвращает AvailableViewModels.FindByPredicate([ViewModel](const FMVVMBlueprintViewModelContext& Other) { return Other.GetViewModelName() == ViewModel; })
```

<a id="sym-694764"></a>

## UMVVMBlueprintView::FindViewModel::__anon01daf29d0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 42 · function

```
UMVVMBlueprintView::FindViewModel::__anon01daf29d0202(const FMVVMBlueprintViewModelContext& Other)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [ViewModel]
43 Возвращает Other.GetViewModelName() == ViewModel
```

<a id="sym-694765"></a>

## UMVVMBlueprintView::AddViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 47 · function

```
void UMVVMBlueprintView::AddViewModel(const FMVVMBlueprintViewModelContext & NewContext)
```

AST · строки 47–52

```
49 Вызывает AvailableViewModels.Add(NewContext)
50 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
51 Вызывает OnViewModelsUpdated.Broadcast()
```

<a id="sym-694766"></a>

## UE::MVVM::Private::RemoveViewModelInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 56 · function

```
bool UE::MVVM::Private::RemoveViewModelInternal(FGuid ViewModelId,TArray<FMVVMBlueprintViewModelContext> & ViewModelContexts)
```

AST · строки 56–83

```
58 Объявляет — bool bResult = false;
59 Цикл — for (int32 Index = ViewModelContexts.Num() - 1; Index >= 0; --Index)
61   Если (ViewModelContexts[Index].GetViewModelId() == ViewModelId)
63     Объявляет — UMVVMBlueprintInstancedViewModelBase* InstancedViewModel = ViewModelContexts[Index].InstancedViewModel;
64     Если (InstancedViewModel)
66       Объявляет — auto RenameToTransient = [](UObject* ObjectToRename) { FName TrashName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *ObjectToRename->GetName())); ObjectToRename->Rename(*TrashName.ToString(), GetTransientPackage()); };
71       Если (InstancedViewModel->GetGeneratedClass())
73         Вызывает RenameToTransient(InstancedViewModel->GetGeneratedClass())
75       Вызывает RenameToTransient(InstancedViewModel)
78     Вызывает ViewModelContexts.RemoveAt(Index)
79     Записывает в bResult значение true
82 Возвращает bResult
```

<a id="sym-694767"></a>

## UE::MVVM::Private::RemoveViewModelInternal::__anon01daf29d0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 67 · function

```
UE::MVVM::Private::RemoveViewModelInternal::__anon01daf29d0302(UObject* ObjectToRename)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — []
68 Объявляет — FName TrashName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *ObjectToRename->GetName()));
69 Вызывает ObjectToRename->Rename(*TrashName.ToString(), GetTransientPackage())
```

<a id="sym-694768"></a>

## UMVVMBlueprintView::RemoveViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 86 · function

```
bool UMVVMBlueprintView::RemoveViewModel(FGuid ViewModelId)
```

AST · строки 86–95

```
88 Объявляет — bool bRemoved = UE::MVVM::Private::RemoveViewModelInternal(ViewModelId, AvailableViewModels);
89 Если (bRemoved)
91   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
92   Вызывает OnViewModelsUpdated.Broadcast()
94 Возвращает bRemoved
```

<a id="sym-694769"></a>

## UMVVMBlueprintView::RemoveViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 97 · function

```
int32 UMVVMBlueprintView::RemoveViewModels(const TArrayView<FGuid> ViewModelIds)
```

AST · строки 97–114

```
99 Объявляет — int32 Count = 0;
100 Перебор — for (const FGuid& ViewModelId : ViewModelIds)
102   Если (UE::MVVM::Private::RemoveViewModelInternal(ViewModelId, AvailableViewModels))
104     Операция — ++Count
108 Если (Count > 0)
110   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
111   Вызывает OnViewModelsUpdated.Broadcast()
113 Возвращает Count
```

<a id="sym-694770"></a>

## UMVVMBlueprintView::RenameViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 116 · function

```
bool UMVVMBlueprintView::RenameViewModel(FName OldViewModelName,FName NewViewModelName)
```

AST · строки 116–133

```
118 Объявляет — FMVVMBlueprintViewModelContext* ViewModelContext = AvailableViewModels.FindByPredicate([OldViewModelName](const FMVVMBlueprintViewModelContext& Other) { return Other.GetViewModelName() == OldViewModelName; });
122 Если (ViewModelContext)
124   Записывает в ViewModelContext->ViewModelName значение NewViewModelName
126   Вызывает FBlueprintEditorUtils::ReplaceVariableReferences(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint(), OldViewModelName, NewViewModelName)
127   Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint(), NewViewModelName)
128   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
130   Вызывает OnViewModelsUpdated.Broadcast()
132 Возвращает ViewModelContext != nullptr
```

<a id="sym-694771"></a>

## UMVVMBlueprintView::RenameViewModel::__anon01daf29d0402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 119 · function

```
UMVVMBlueprintView::RenameViewModel::__anon01daf29d0402(const FMVVMBlueprintViewModelContext& Other)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [OldViewModelName]
120 Возвращает Other.GetViewModelName() == OldViewModelName
```

<a id="sym-694772"></a>

## UMVVMBlueprintView::ReparentViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 135 · function

```
bool UMVVMBlueprintView::ReparentViewModel(FGuid ViewModelId,const UClass * ViewModelClass)
```

AST · строки 135–162

```
137 Если (ViewModelClass && ViewModelClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
139   Объявляет — FMVVMBlueprintViewModelContext* ViewModelContext = AvailableViewModels.FindByPredicate([ViewModelId](const FMVVMBlueprintViewModelContext& Other) { return Other.GetViewModelId() == ViewModelId; });
143   Если (ViewModelContext)
145     Записывает в ViewModelContext->NotifyFieldValueClass значение const_cast<UClass*>(ViewModelClass)
146     Объявляет — TArray<EMVVMBlueprintViewModelContextCreationType> ValidCreationTypes = UE::MVVM::GetAllowedContextCreationType(ViewModelClass);
147     Если (!ValidCreationTypes.Contains(ViewModelContext->CreationType))
149       Если (ensureMsgf(ValidCreationTypes.Num() > 0, TEXT("There is no valid creation type for this class.")))
151         Записывает в ViewModelContext->CreationType значение ValidCreationTypes[0]
155     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
157     Вызывает OnViewModelsUpdated.Broadcast()
158     Возвращает true
161 Возвращает false
```

<a id="sym-694773"></a>

## UMVVMBlueprintView::ReparentViewModel::__anon01daf29d0502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 140 · function

```
UMVVMBlueprintView::ReparentViewModel::__anon01daf29d0502(const FMVVMBlueprintViewModelContext& Other)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [ViewModelId]
141 Возвращает Other.GetViewModelId() == ViewModelId
```

<a id="sym-694774"></a>

## UMVVMBlueprintView::FindBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 164 · function

```
const FMVVMBlueprintViewBinding * UMVVMBlueprintView::FindBinding(const UWidget * Widget,const FProperty * Property) const
```

AST · строки 164–167

```
166 Возвращает const_cast<UMVVMBlueprintView*>(this)->FindBinding(Widget, Property)
```

<a id="sym-694775"></a>

## UMVVMBlueprintView::FindBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 169 · function

```
FMVVMBlueprintViewBinding * UMVVMBlueprintView::FindBinding(const UWidget * Widget,const FProperty * Property)
```

AST · строки 169–177

```
171 Объявляет — FName WidgetName = Widget->GetFName();
172 Возвращает Bindings.FindByPredicate([WidgetBlueprint = GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint(), WidgetName, Property](const FMVVMBlueprintViewBinding& Binding) { return Binding.DestinationPath.GetWidgetName() == WidgetName && Binding.DestinationPath.PropertyPathContains(WidgetBlueprint->GeneratedClass, UE::MVVM::FMVVMConstFieldVariant(Property)); })
```

<a id="sym-694776"></a>

## UMVVMBlueprintView::FindBinding::__anon01daf29d0602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 173 · function

```
UMVVMBlueprintView::FindBinding::__anon01daf29d0602(const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [WidgetBlueprint = GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint(), WidgetName, Property]
174 Возвращает Binding.DestinationPath.GetWidgetName() == WidgetName && Binding.DestinationPath.PropertyPathContains(WidgetBlueprint->GeneratedClass, UE::MVVM::FMVVMConstFieldVariant(Property))
```

<a id="sym-694777"></a>

## UMVVMBlueprintView::RemoveBindingAt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 179 · function

```
void UMVVMBlueprintView::RemoveBindingAt(int32 Index)
```

AST · строки 179–197

```
181 Если (Bindings.IsValidIndex(Index))
183   Если (Bindings[Index].Conversion.SourceToDestinationConversion)
185     Вызывает Bindings[Index].Conversion.SourceToDestinationConversion->RemoveWrapperGraph(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
187   Если (Bindings[Index].Conversion.DestinationToSourceConversion)
189     Вызывает Bindings[Index].Conversion.DestinationToSourceConversion->RemoveWrapperGraph(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
192   Вызывает Bindings.RemoveAt(Index)
193   Вызывает OnBindingsUpdated.Broadcast()
195   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694778"></a>

## UMVVMBlueprintView::RemoveBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 199 · function

```
void UMVVMBlueprintView::RemoveBinding(const FMVVMBlueprintViewBinding * Binding)
```

AST · строки 199–211

```
201 Объявляет — int32 Index = 0;
202 Цикл — for (; Index < Bindings.Num(); ++Index)
204   Если (&Bindings[Index] == Binding)
206     Выходит из ближайшего цикла или switch — break;
210 Вызывает RemoveBindingAt(Index)
```

<a id="sym-694779"></a>

## UMVVMBlueprintView::DuplicateBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 213 · function

```
const FMVVMBlueprintViewBinding * UMVVMBlueprintView::DuplicateBinding(const FMVVMBlueprintViewBinding * Binding)
```

AST · строки 213–241

```
215 Объявляет — FMVVMBlueprintViewBinding& NewBinding = Bindings.AddDefaulted_GetRef();
218 Записывает в NewBinding значение *Binding
219 Записывает в NewBinding.BindingId значение FGuid::NewGuid()
221 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint();
223 Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding->Conversion.SourceToDestinationConversion)
225   Записывает в NewBinding.Conversion.SourceToDestinationConversion значение DuplicateObject<UMVVMBlueprintViewConversionFunction>(ConversionFunction, WidgetBlueprint)
226   Вызывает NewBinding.Conversion.SourceToDestinationConversion->RecreateWrapperGraph(WidgetBlueprint)
229 Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding->Conversion.DestinationToSourceConversion)
231   Записывает в NewBinding.Conversion.DestinationToSourceConversion значение DuplicateObject<UMVVMBlueprintViewConversionFunction>(ConversionFunction, WidgetBlueprint)
232   Вызывает NewBinding.Conversion.DestinationToSourceConversion->RecreateWrapperGraph(WidgetBlueprint)
235 Вызывает OnBindingsAdded.Broadcast()
236 Вызывает OnBindingsUpdated.Broadcast()
238 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
240 Возвращает &NewBinding
```

<a id="sym-694780"></a>

## UMVVMBlueprintView::AddDefaultBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 243 · function

```
FMVVMBlueprintViewBinding & UMVVMBlueprintView::AddDefaultBinding()
```

Границы Ctags · строки 243–254

```
245 Объявляет — FMVVMBlueprintViewBinding& NewBinding = Bindings.AddDefaulted_GetRef();
246 Записывает в NewBinding.BindingId значение FGuid::NewGuid()
248 Вызывает OnBindingsAdded.Broadcast()
249 Вызывает OnBindingsUpdated.Broadcast()
251 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
253 Возвращает NewBinding
```

<a id="sym-694781"></a>

## UMVVMBlueprintView::GetBindingAt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 256 · function

```
FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBindingAt(int32 Index)
```

AST · строки 256–263

```
258 Если (Bindings.IsValidIndex(Index))
260   Возвращает &Bindings[Index]
262 Возвращает nullptr
```

<a id="sym-694782"></a>

## UMVVMBlueprintView::GetBindingAt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 265 · function

```
const FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBindingAt(int32 Index) const
```

AST · строки 265–272

```
267 Если (Bindings.IsValidIndex(Index))
269   Возвращает &Bindings[Index]
271 Возвращает nullptr
```

<a id="sym-694783"></a>

## UMVVMBlueprintView::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 274 · function

```
FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBinding(FGuid Id)
```

AST · строки 274–277

```
276 Возвращает Bindings.FindByPredicate([Id](const FMVVMBlueprintViewBinding& Binding){ return Id == Binding.BindingId; })
```

<a id="sym-694784"></a>

## UMVVMBlueprintView::GetBinding::__anon01daf29d0702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 276 · function

```
UMVVMBlueprintView::GetBinding::__anon01daf29d0702(const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [Id]
276 Возвращает Id == Binding.BindingId
```

<a id="sym-694785"></a>

## UMVVMBlueprintView::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 279 · function

```
const FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBinding(FGuid Id) const
```

AST · строки 279–282

```
281 Возвращает Bindings.FindByPredicate([Id](const FMVVMBlueprintViewBinding& Binding) { return Id == Binding.BindingId; })
```

<a id="sym-694786"></a>

## UMVVMBlueprintView::GetBinding::__anon01daf29d0802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 281 · function

```
UMVVMBlueprintView::GetBinding::__anon01daf29d0802(const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [Id]
281 Возвращает Id == Binding.BindingId
```

<a id="sym-694787"></a>

## UMVVMBlueprintView::AddDefaultEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 284 · function

```
UMVVMBlueprintViewEvent * UMVVMBlueprintView::AddDefaultEvent()
```

AST · строки 284–290

```
286 Объявляет — UMVVMBlueprintViewEvent* Event = NewObject<UMVVMBlueprintViewEvent>(this);
287 Вызывает AddEvent(Event)
289 Возвращает Event
```

<a id="sym-694788"></a>

## UMVVMBlueprintView::AddEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 292 · function

```
void UMVVMBlueprintView::AddEvent(UMVVMBlueprintViewEvent * Event)
```

AST · строки 292–300

```
294 Вызывает Events.Add(Event)
296 Вызывает OnBindingsAdded.Broadcast()
297 Вызывает OnBindingsUpdated.Broadcast()
299 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694789"></a>

## UMVVMBlueprintView::RemoveEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 302 · function

```
void UMVVMBlueprintView::RemoveEvent(UMVVMBlueprintViewEvent * Event)
```

AST · строки 302–311

```
304 Если (Events.RemoveAll([Event](TObjectPtr<UMVVMBlueprintViewEvent>& Other){ return Other == Event; }) > 0)
306   Вызывает Event->RemoveWrapperGraph()
307   Вызывает OnBindingsUpdated.Broadcast()
309   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694790"></a>

## UMVVMBlueprintView::RemoveEvent::__anon01daf29d0902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 304 · function

```
UMVVMBlueprintView::RemoveEvent::__anon01daf29d0902(TObjectPtr<UMVVMBlueprintViewEvent>& Other)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [Event]
304 Возвращает Other == Event
```

<a id="sym-694791"></a>

## UMVVMBlueprintView::ReplaceEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 313 · function

```
void UMVVMBlueprintView::ReplaceEvent(UMVVMBlueprintViewEvent * OldEvent,UMVVMBlueprintViewEvent * NewEvent)
```

AST · строки 313–326

```
315 Перебор — for (TObjectPtr<UMVVMBlueprintViewEvent>& Event : Events)
317   Если (Event == OldEvent)
319     Записывает в Event значение NewEvent
320     Вызывает OldEvent->RemoveWrapperGraph()
321     Вызывает OnBindingsUpdated.Broadcast()
323     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694792"></a>

## UMVVMBlueprintView::DuplicateEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 328 · function

```
UMVVMBlueprintViewEvent * UMVVMBlueprintView::DuplicateEvent(UMVVMBlueprintViewEvent * Event)
```

AST · строки 328–341

```
330 Если (Event != nullptr)
332   Вызывает Event->SavePinValues()
335 Объявляет — UMVVMBlueprintViewEvent* NewEvent = DuplicateObject<UMVVMBlueprintViewEvent>(Event, this);
336 Вызывает NewEvent->RecreateWrapperGraph()
338 Вызывает AddEvent(NewEvent)
340 Возвращает NewEvent
```

<a id="sym-694793"></a>

## UMVVMBlueprintView::AddDefaultCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 343 · function

```
UMVVMBlueprintViewCondition * UMVVMBlueprintView::AddDefaultCondition()
```

AST · строки 343–349

```
345 Объявляет — UMVVMBlueprintViewCondition* Condition = NewObject<UMVVMBlueprintViewCondition>(this);
346 Вызывает AddCondition(Condition)
348 Возвращает Condition
```

<a id="sym-694794"></a>

## UMVVMBlueprintView::AddCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 351 · function

```
void UMVVMBlueprintView::AddCondition(UMVVMBlueprintViewCondition * Condition)
```

AST · строки 351–359

```
353 Вызывает Conditions.Add(Condition)
355 Вызывает OnBindingsAdded.Broadcast()
356 Вызывает OnBindingsUpdated.Broadcast()
358 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694795"></a>

## UMVVMBlueprintView::RemoveCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 361 · function

```
void UMVVMBlueprintView::RemoveCondition(UMVVMBlueprintViewCondition * Condition)
```

AST · строки 361–370

```
363 Если (Conditions.RemoveAll([Condition](TObjectPtr<UMVVMBlueprintViewCondition>& Other) { return Other == Condition; }) > 0)
365   Вызывает Condition->RemoveWrapperGraph()
366   Вызывает OnBindingsUpdated.Broadcast()
368   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694796"></a>

## UMVVMBlueprintView::RemoveCondition::__anon01daf29d0a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 363 · function

```
UMVVMBlueprintView::RemoveCondition::__anon01daf29d0a02(TObjectPtr<UMVVMBlueprintViewCondition>& Other)
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [Condition]
363 Возвращает Other == Condition
```

<a id="sym-694797"></a>

## UMVVMBlueprintView::ReplaceCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 372 · function

```
void UMVVMBlueprintView::ReplaceCondition(UMVVMBlueprintViewCondition * OldCondition,UMVVMBlueprintViewCondition * NewCondition)
```

AST · строки 372–385

```
374 Перебор — for (TObjectPtr<UMVVMBlueprintViewCondition>& Condition : Conditions)
376   Если (Condition == OldCondition)
378     Записывает в Condition значение NewCondition
379     Вызывает OldCondition->RemoveWrapperGraph()
380     Вызывает OnBindingsUpdated.Broadcast()
382     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint())
```

<a id="sym-694798"></a>

## UMVVMBlueprintView::DuplicateCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 387 · function

```
UMVVMBlueprintViewCondition * UMVVMBlueprintView::DuplicateCondition(UMVVMBlueprintViewCondition * Condition)
```

AST · строки 387–400

```
389 Если (Condition != nullptr)
391   Вызывает Condition->SavePinValues()
394 Объявляет — UMVVMBlueprintViewCondition* NewCondition = DuplicateObject<UMVVMBlueprintViewCondition>(Condition, this);
395 Вызывает NewCondition->RecreateWrapperGraph()
397 Вызывает AddCondition(NewCondition)
399 Возвращает NewCondition
```

<a id="sym-694799"></a>

## UMVVMBlueprintView::GetBindingMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 402 · function

```
TArray<FText> UMVVMBlueprintView::GetBindingMessages(FGuid Id,UE::MVVM::EBindingMessageType InMessageType) const
```

AST · строки 402–418

```
404 Объявляет — TArray<FText> Results;
406 Если (BindingMessages.Contains(Id))
408   Объявляет — const TArray<UE::MVVM::FBindingMessage>& AllBindingMessages = BindingMessages[Id];
409   Перебор — for (const UE::MVVM::FBindingMessage& Message : AllBindingMessages)
411     Если (Message.MessageType == InMessageType)
413       Вызывает Results.Add(Message.MessageText)
417 Возвращает Results
```

<a id="sym-694800"></a>

## UMVVMBlueprintView::HasBindingMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 420 · function

```
bool UMVVMBlueprintView::HasBindingMessage(FGuid Id) const
```

AST · строки 420–423

```
422 Возвращает BindingMessages.Find(Id) != nullptr
```

<a id="sym-694801"></a>

## UMVVMBlueprintView::HasBindingMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 425 · function

```
bool UMVVMBlueprintView::HasBindingMessage(FGuid Id,UE::MVVM::EBindingMessageType InMessageType) const
```

AST · строки 425–439

```
427 Если (const TArray<UE::MVVM::FBindingMessage>* FoundBindingMessages = BindingMessages.Find(Id))
429   Перебор — for (const UE::MVVM::FBindingMessage& Message : *FoundBindingMessages)
431     Если (Message.MessageType == InMessageType)
433       Возвращает true
438 Возвращает false
```

<a id="sym-694802"></a>

## UMVVMBlueprintView::AddMessageToBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 441 · function

```
void UMVVMBlueprintView::AddMessageToBinding(FGuid Id,UE::MVVM::FBindingMessage MessageToAdd)
```

AST · строки 441–445

```
443 Объявляет — TArray<UE::MVVM::FBindingMessage>& FoundBindingMessages = BindingMessages.FindOrAdd(Id);
444 Вызывает FoundBindingMessages.Add(MessageToAdd)
```

<a id="sym-694803"></a>

## UMVVMBlueprintView::ResetBindingMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 447 · function

```
void UMVVMBlueprintView::ResetBindingMessages()
```

Передаёт управление BindingMessages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает BindingMessages.Reset()
```

<a id="sym-694804"></a>

## UMVVMBlueprintView::Serialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 452 · function

```
void UMVVMBlueprintView::Serialize(FArchive & Ar)
```

AST · строки 452–456

```
454 Вызывает Super::Serialize(Ar)
455 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-694805"></a>

## UE::MVVM::Private::ForEachPropertyPath_Update

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 468 · function

```
void UE::MVVM::Private::ForEachPropertyPath_Update(UMVVMBlueprintView * BlueprintView,Predicate Pred,bool bGenerateGraph)
```

AST · строки 468–631

```
470 Объявляет — UWidgetBlueprint* WidgetBlueprint = BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint();
471 Объявляет — auto PredPin = [&Pred](const FMVVMBlueprintPin& Pin) -> TOptional<FMVVMBlueprintPropertyPath> { if (Pin.UsedPathAsValue()) { FMVVMBlueprintPropertyPath NewPinPath = Pin.GetPath(); if (Pred(NewPinPath)) { return NewPinPath; } } return TOptional<FMVVMBlueprintPropertyPath>(); };
484 Перебор — for (FMVVMBlueprintViewBinding& Binding : BlueprintView->GetBindings())
486   Вызывает Pred(Binding.SourcePath)
487   Вызывает Pred(Binding.DestinationPath)
488   Если (Binding.Conversion.DestinationToSourceConversion)
490     Вызывает Binding.Conversion.DestinationToSourceConversion->ConditionalPostLoad()
491     Перебор — for (const FMVVMBlueprintPin& Pin : Binding.Conversion.DestinationToSourceConversion->GetPins())
493       Объявляет — TOptional<FMVVMBlueprintPropertyPath> NewPath = PredPin(Pin);
494       Если (NewPath.IsSet())
496         Если (bGenerateGraph)
498           Вызывает Binding.Conversion.DestinationToSourceConversion->SetGraphPin(WidgetBlueprint, Pin.GetId(), NewPath.GetValue())
500         Иначе
502           Вызывает const_cast<FMVVMBlueprintPin&>(Pin).SetPath(NewPath.GetValue())
507   Если (Binding.Conversion.SourceToDestinationConversion)
509     Вызывает Binding.Conversion.SourceToDestinationConversion->ConditionalPostLoad()
510     Перебор — for (const FMVVMBlueprintPin& Pin : Binding.Conversion.SourceToDestinationConversion->GetPins())
512       Объявляет — TOptional<FMVVMBlueprintPropertyPath> NewPath = PredPin(Pin);
513       Если (NewPath.IsSet())
515         Если (bGenerateGraph)
517           Вызывает Binding.Conversion.SourceToDestinationConversion->SetGraphPin(WidgetBlueprint, Pin.GetId(), NewPath.GetValue())
519         Иначе
521           Вызывает const_cast<FMVVMBlueprintPin&>(Pin).SetPath(NewPath.GetValue())
528 Перебор — for (UMVVMBlueprintViewEvent* Event : BlueprintView->GetEvents())
530   Если (Event)
532     Объявляет — auto PredEventPath = [Event, &Pred, bGenerateGraph](const FMVVMBlueprintPropertyPath& PropertyPath, bool bEventPath) { FMVVMBlueprintPropertyPath NewPropertyPath = PropertyPath; if (Pred(NewPropertyPath)) { if (bGenerateGraph) { if (bEventPath) { Event->SetEventPath(NewPropertyPath); } else { Event->SetDestinationPath(NewPropertyPath); } } else { const_cast<FMVVMBlueprintPropertyPath&>(PropertyPath) = NewPropertyPath; } } };
555     Объявляет — TArray<TTuple<FMVVMBlueprintPinId, FMVVMBlueprintPropertyPath>> NewPins;
556     Перебор — for (const FMVVMBlueprintPin& Pin : Event->GetPins())
558       Объявляет — TOptional<FMVVMBlueprintPropertyPath> NewPath = PredPin(Pin);
559       Если (NewPath.IsSet())
561         Вызывает NewPins.Emplace(Pin.GetId(), MoveTemp(NewPath.GetValue()))
564     Вызывает PredEventPath(Event->GetEventPath(), true)
565     Вызывает PredEventPath(Event->GetDestinationPath(), false)
566     Перебор — for (TTuple<FMVVMBlueprintPinId, FMVVMBlueprintPropertyPath>& Pin : NewPins)
568       Если (bGenerateGraph)
570         Вызывает Event->SetPinPath(Pin.Get<0>(), Pin.Get<1>())
572       Иначе
574         Вызывает Event->SetPinPathNoGraphGeneration(Pin.Get<0>(), Pin.Get<1>())
580 Перебор — for (UMVVMBlueprintViewCondition* Condition : BlueprintView->GetConditions())
582   Если (Condition)
584     Объявляет — auto PredConditionPath = [Condition, &Pred, bGenerateGraph](const FMVVMBlueprintPropertyPath& PropertyPath, EConditionPath TypePath) { FMVVMBlueprintPropertyPath NewPropertyPath = PropertyPath; if (Pred(NewPropertyPath)) { if (bGenerateGraph) { if (TypePath == EConditionPath::ConditionPath) { Condition->SetConditionPath(NewPropertyPath); } else if (TypePath == EConditionPath::DestinationPath) { Condition->SetDestinationPath(NewPropertyPath); } } else { const_cast<FMVVMBlueprintPropertyPath&>(PropertyPath) = NewPropertyPath; } } };
607     Объявляет — TArray<TTuple<FMVVMBlueprintPinId, FMVVMBlueprintPropertyPath>> NewPins;
608     Перебор — for (const FMVVMBlueprintPin& Pin : Condition->GetPins())
610       Объявляет — TOptional<FMVVMBlueprintPropertyPath> NewPath = PredPin(Pin);
611       Если (NewPath.IsSet())
613         Вызывает NewPins.Emplace(Pin.GetId(), MoveTemp(NewPath.GetValue()))
616     Вызывает PredConditionPath(Condition->GetConditionPath(), EConditionPath::ConditionPath)
617     Вызывает PredConditionPath(Condition->GetDestinationPath(), EConditionPath::DestinationPath)
618     Перебор — for (TTuple<FMVVMBlueprintPinId, FMVVMBlueprintPropertyPath>& Pin : NewPins)
620       Если (bGenerateGraph)
622         Вызывает Condition->SetPinPath(Pin.Get<0>(), Pin.Get<1>())
624       Иначе
626         Вызывает Condition->SetPinPathNoGraphGeneration(Pin.Get<0>(), Pin.Get<1>())
```

<a id="sym-694806"></a>

## UE::MVVM::Private::ForEachPropertyPath_Update::__anon01daf29d0b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 472 · function

```
TOptional<FMVVMBlueprintPropertyPath> UE::MVVM::Private::ForEachPropertyPath_Update::__anon01daf29d0b02(const FMVVMBlueprintPin& Pin)
```

Лямбда AST · строки 472–482

```
471 Захват лямбды — [&Pred]
473 Если (Pin.UsedPathAsValue())
475   Объявляет — FMVVMBlueprintPropertyPath NewPinPath = Pin.GetPath();
476   Если (Pred(NewPinPath))
478     Возвращает NewPinPath
481 Возвращает TOptional<FMVVMBlueprintPropertyPath>()
```

<a id="sym-694807"></a>

## UE::MVVM::Private::ForEachPropertyPath_Update::__anon01daf29d0c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 533 · function

```
UE::MVVM::Private::ForEachPropertyPath_Update::__anon01daf29d0c02(const FMVVMBlueprintPropertyPath& PropertyPath, bool bEventPath)
```

Лямбда AST · строки 533–553

```
532 Захват лямбды — [Event, &Pred, bGenerateGraph]
534 Объявляет — FMVVMBlueprintPropertyPath NewPropertyPath = PropertyPath;
535 Если (Pred(NewPropertyPath))
537   Если (bGenerateGraph)
539     Если (bEventPath)
541       Вызывает Event->SetEventPath(NewPropertyPath)
543     Иначе
545       Вызывает Event->SetDestinationPath(NewPropertyPath)
548   Иначе
550     Записывает в const_cast<FMVVMBlueprintPropertyPath&>(PropertyPath) значение NewPropertyPath
```

<a id="sym-694808"></a>

## UE::MVVM::Private::ForEachPropertyPath_Update::__anon01daf29d0d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 585 · function

```
UE::MVVM::Private::ForEachPropertyPath_Update::__anon01daf29d0d02(const FMVVMBlueprintPropertyPath& PropertyPath, EConditionPath TypePath)
```

Лямбда AST · строки 585–605

```
584 Захват лямбды — [Condition, &Pred, bGenerateGraph]
586 Объявляет — FMVVMBlueprintPropertyPath NewPropertyPath = PropertyPath;
587 Если (Pred(NewPropertyPath))
589   Если (bGenerateGraph)
591     Если (TypePath == EConditionPath::ConditionPath)
593       Вызывает Condition->SetConditionPath(NewPropertyPath)
595     Иначе
595       Если (TypePath == EConditionPath::DestinationPath)
597         Вызывает Condition->SetDestinationPath(NewPropertyPath)
600   Иначе
602     Записывает в const_cast<FMVVMBlueprintPropertyPath&>(PropertyPath) значение NewPropertyPath
```

<a id="sym-694809"></a>

## UMVVMBlueprintView::PostLoad

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 634 · function

```
void UMVVMBlueprintView::PostLoad()
```

AST · строки 634–715

```
636 Вызывает Super::PostLoad()
638 Перебор — for (FMVVMBlueprintViewBinding& Binding : Bindings)
640   Если (!Binding.BindingId.IsValid())
642     Записывает в Binding.BindingId значение FGuid::NewGuid()
646 Вызывает GetOuterUMVVMWidgetBlueprintExtension_View()->ConditionalPostLoad()
647 Вызывает GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint()->ConditionalPostLoad()
648 Объявляет — UWidgetBlueprint* ThisWidgetBlueprint = GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint();
651 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MVVMConvertPropertyPathToSkeletalClass)
653   Перебор — for (FMVVMBlueprintViewBinding& Binding : Bindings)
655     Перебор — for (const FMVVMBlueprintFieldPath& FieldPath : Binding.SourcePath.GetFieldPaths())
657       Вызывает const_cast<FMVVMBlueprintFieldPath&>(FieldPath).SetDeprecatedSelfReference(ThisWidgetBlueprint)
659     Перебор — for (const FMVVMBlueprintFieldPath& FieldPath : Binding.DestinationPath.GetFieldPaths())
661       Вызывает const_cast<FMVVMBlueprintFieldPath&>(FieldPath).SetDeprecatedSelfReference(ThisWidgetBlueprint)
666 Перебор — for (FMVVMBlueprintViewBinding& Binding : Bindings)
668   Вызывает Binding.Conversion.DeprecateViewConversionFunction(GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint(), Binding)
671 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MVVMPropertyPathSelf)
673   Объявляет — auto DeprecateSelfPath = [ThisWidgetBlueprint](FMVVMBlueprintPropertyPath& Path) -> bool { Path.GetSource(ThisWidgetBlueprint); return true; };
678   Вызывает UE::MVVM::Private::ForEachPropertyPath_Update(this, DeprecateSelfPath, false)
681 Перебор — for (FMVVMBlueprintViewModelContext& ViewModelContext : AvailableViewModels)
683   Если (UMVVMViewModelContextResolver* ResolverObject = ViewModelContext.Resolver)
685     Если (!ResolverObject->HasAnyFlags(RF_Public))
687       Вызывает ResolverObject->SetFlags(RF_Public)
689     Если (ResolverObject->GetOuter() == ThisWidgetBlueprint->GetPackage())
691       Вызывает ResolverObject->Rename(nullptr, ThisWidgetBlueprint, REN_DontCreateRedirectors | REN_NonTransactional)
693     Иначе
698       Объявляет — UObjectRedirector* FoundResolverRedirector = nullptr;
699       Вызывает ForEachObjectWithPackage(ThisWidgetBlueprint->GetPackage(), [ResolverObject, &FoundResolverRedirector](UObject* Object) { if (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object)) { if (Redirector->DestinationObject == ResolverObject) { Redirector->ClearFlags(RF_Public | RF_Standalone); Redirector->DestinationObject = nullptr; return false; } } return true; }, EGetObjectsFlags::None)
```

<a id="sym-694810"></a>

## UMVVMBlueprintView::PostLoad::__anon01daf29d0e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 674 · function

```
bool UMVVMBlueprintView::PostLoad::__anon01daf29d0e02(FMVVMBlueprintPropertyPath& Path)
```

Лямбда AST · строки 674–677

```
673 Захват лямбды — [ThisWidgetBlueprint]
675 Вызывает Path.GetSource(ThisWidgetBlueprint)
676 Возвращает true
```

<a id="sym-694811"></a>

## UMVVMBlueprintView::PostLoad::__anon01daf29d0f02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 700 · function

```
UMVVMBlueprintView::PostLoad::__anon01daf29d0f02(UObject* Object)
```

Лямбда AST · строки 700–711

```
699 Захват лямбды — [ResolverObject, &FoundResolverRedirector]
701 Если (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object))
703   Если (Redirector->DestinationObject == ResolverObject)
705     Вызывает Redirector->ClearFlags(RF_Public | RF_Standalone)
706     Записывает в Redirector->DestinationObject значение nullptr
707     Возвращает false
710 Возвращает true
```

<a id="sym-694812"></a>

## UMVVMBlueprintView::PreSave

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 717 · function

```
void UMVVMBlueprintView::PreSave(FObjectPreSaveContext Context)
```

AST · строки 717–749

```
720 Цикл — for (int32 EventIndex = Conditions.Num() - 1; EventIndex >= 0; --EventIndex)
722   Объявляет — UMVVMBlueprintViewCondition* Condition = Conditions[EventIndex];
723   Если (Condition == nullptr)
725     Вызывает Conditions.RemoveAt(EventIndex)
729 Цикл — for (int32 ConditionIndex = Events.Num() - 1; ConditionIndex >= 0; --ConditionIndex)
731   Объявляет — UMVVMBlueprintViewEvent* Event = Events[ConditionIndex];
732   Если (Event == nullptr)
734     Вызывает Events.RemoveAt(ConditionIndex)
738 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint();
739 Перебор — for (FMVVMBlueprintViewBinding& Binding : Bindings)
741   Вызывает Binding.Conversion.SavePinValues(WidgetBlueprint)
743 Перебор — for (UMVVMBlueprintViewEvent* Event : Events)
745   Вызывает Event->SavePinValues()
748 Вызывает Super::PreSave(Context)
```

<a id="sym-694813"></a>

## UMVVMBlueprintView::PostEditChangeProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 751 · function

```
void UMVVMBlueprintView::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 751–766

```
753 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
754 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMVVMBlueprintView, Bindings))
756   Вызывает OnBindingsUpdated.Broadcast()
758 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMVVMBlueprintView, AvailableViewModels))
760   Вызывает OnViewModelsUpdated.Broadcast()
762 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMVVMBlueprintView, Events))
764   Вызывает OnEventsUpdated.Broadcast()
```

<a id="sym-694814"></a>

## UMVVMBlueprintView::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 768 · function

```
void UMVVMBlueprintView::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

AST · строки 768–783

```
770 Вызывает Super::PostEditChangeChainProperty(PropertyChainEvent)
771 Если (PropertyChainEvent.PropertyChain.Contains(UMVVMBlueprintView::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMBlueprintView, Bindings))))
773   Вызывает OnBindingsUpdated.Broadcast()
775 Если (PropertyChainEvent.PropertyChain.Contains(UMVVMBlueprintView::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMBlueprintView, AvailableViewModels))))
777   Вызывает OnViewModelsUpdated.Broadcast()
779 Если (PropertyChainEvent.PropertyChain.Contains(UMVVMBlueprintView::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMBlueprintView, Events))))
781   Вызывает OnEventsUpdated.Broadcast()
```

<a id="sym-694815"></a>

## UMVVMBlueprintView::PostEditUndo

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 785 · function

```
void UMVVMBlueprintView::PostEditUndo()
```

AST · строки 785–793

```
787 Вызывает Super::PostEditUndo()
789 Вызывает OnBindingsUpdated.Broadcast()
790 Вызывает OnViewModelsUpdated.Broadcast()
791 Вызывает OnEventsUpdated.Broadcast()
792 Вызывает OnConditionsUpdated.Broadcast()
```

<a id="sym-694816"></a>

## UMVVMBlueprintView::AddAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 795 · function

```
void UMVVMBlueprintView::AddAssetTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 795–797

```
796 Пустое тело функции.
```

<a id="sym-694817"></a>

## UMVVMBlueprintView::AddAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 799 · function

```
void UMVVMBlueprintView::AddAssetTags(FAssetRegistryTagsContext Context) const
```

AST · строки 799–802

```
800 Пустое тело функции.
```

<a id="sym-694818"></a>

## UMVVMBlueprintView::OnFieldRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 804 · function

```
void UMVVMBlueprintView::OnFieldRenamed(UClass * FieldOwnerClass,FName OldObjectName,FName NewObjectName)
```

AST · строки 804–825

```
806 Объявляет — bool bRenamed = false;
808 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint();
810 Объявляет — auto UpdatePaths = [WidgetBlueprint, FieldOwnerClass, &bRenamed, OldObjectName, NewObjectName](FMVVMBlueprintPropertyPath& PropertyPath) -> bool { const bool bDidPathContainField = PropertyPath.OnFieldRenamed(WidgetBlueprint, FieldOwnerClass, OldObjectName, NewObjectName); bRenamed |= bDidPathContainField; return bDidPathContainField; };
817 Вызывает UE::MVVM::Private::ForEachPropertyPath_Update(this, UpdatePaths, true)
819 Если (bRenamed)
821   Вызывает Modify()
822   Вызывает OnBindingsUpdated.Broadcast()
823   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
```

<a id="sym-694819"></a>

## UMVVMBlueprintView::OnFieldRenamed::__anon01daf29d1002

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintView.cpp, строка 811 · function

```
bool UMVVMBlueprintView::OnFieldRenamed::__anon01daf29d1002(FMVVMBlueprintPropertyPath& PropertyPath)
```

Лямбда AST · строки 811–815

```
810 Захват лямбды — [WidgetBlueprint, FieldOwnerClass, &bRenamed, OldObjectName, NewObjectName]
812 Объявляет — const bool bDidPathContainField = PropertyPath.OnFieldRenamed(WidgetBlueprint, FieldOwnerClass, OldObjectName, NewObjectName);
813 Обновляет bRenamed операцией |= с bDidPathContainField
814 Возвращает bDidPathContainField
```

<a id="sym-694820"></a>

## FMVVMBlueprintViewConversionPath::GenerateWrapper

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 18 · function

```
void FMVVMBlueprintViewConversionPath::GenerateWrapper(UBlueprint * Blueprint)
```

AST · строки 18–28

```
20 Если (DestinationToSourceConversion)
22   Вызывает DestinationToSourceConversion->GetOrCreateWrapperGraph(Blueprint)
24 Если (SourceToDestinationConversion)
26   Вызывает SourceToDestinationConversion->GetOrCreateWrapperGraph(Blueprint)
```

<a id="sym-694821"></a>

## FMVVMBlueprintViewConversionPath::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 30 · function

```
void FMVVMBlueprintViewConversionPath::SavePinValues(UBlueprint * Blueprint)
```

AST · строки 30–40

```
32 Если (DestinationToSourceConversion)
34   Вызывает DestinationToSourceConversion->SavePinValues(Blueprint)
36 Если (SourceToDestinationConversion)
38   Вызывает SourceToDestinationConversion->SavePinValues(Blueprint)
```

<a id="sym-694822"></a>

## FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 42 · function

```
void FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction(UBlueprint * Blueprint,FMVVMBlueprintViewBinding & Owner)
```

AST с фрагментами · строки 42–84

```
44 Объявляет — auto Deprecate = [&Owner, Blueprint](bool bSourceToDestination, FName& Wrapper, FMemberReference& Reference, TObjectPtr<UMVVMBlueprintViewConversionFunction>& ConversionFunction, FMVVMBlueprintPropertyPath& Path) { if (ConversionFunction) { ConversionFunction->ConditionalPostLoad(); if (ConversionFunction->GetWrapperGraphName().IsNone()) { // The function was a simple conversion function but now we want to always have a wrapper FName GraphName = UE::MVVM::ConversionFunctionHelper::CreateWrapperName(Owner, bSourceToDestination); ConversionFunction->Deprecation_SetWrapperGraphName(Blueprint, GraphName, Path); Path = FMVVMBlueprintPropertyPath(); } } else { if (!Wrapper.IsNone()) { TObjectPtr<UEdGraph>* GraphPtr = Blueprint->FunctionGraphs.FindByPredicate([Wrapper](const UEdGraph* Other) { return Other->GetFName() == Wrapper; }); if (GraphPtr) { ConversionFunction = NewObject<UMVVMBlueprintViewConversionFunction>(Blueprint); ConversionFunction->Deprecation_InitializeFromWrapperGraph(Blueprint, *GraphPtr); } } else if (!Reference.GetMemberName().IsNone()) { ConversionFunction = NewObject<UMVVMBlueprintViewConversionFunction>(Blueprint); FName GraphName = UE::MVVM::ConversionFunctionHelper::CreateWrapperName(Owner, bSourceToDestination); ConversionFunction->Deprecation_InitializeFromMemberReference(Blueprint, GraphName, Reference, Path); Path = FMVVMBlueprintPropertyPath(); } Wrapper = FName(); Reference = FMemberReference(); } };
80 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Deprecate(false, DestinationToSourceWrapper_DEPRECATED, DestinationToSourceFunction_DEPRECATED, DestinationToSourceConversion, Owner.DestinationPath);
82 Вызывает Deprecate(true, SourceToDestinationWrapper_DEPRECATED, SourceToDestinationFunction_DEPRECATED, SourceToDestinationConversion, Owner.SourcePath)
83 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-694823"></a>

## FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction::__anon6a421cf80102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 45 · function

```
FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction::__anon6a421cf80102(bool bSourceToDestination, FName& Wrapper, FMemberReference& Reference, TObjectPtr<UMVVMBlueprintViewConversionFunction>& ConversionFunction, FMVVMBlueprintPropertyPath& Path)
```

Лямбда AST · строки 45–78

```
44 Захват лямбды — [&Owner, Blueprint]
46 Если (ConversionFunction)
48   Вызывает ConversionFunction->ConditionalPostLoad()
49   Если (ConversionFunction->GetWrapperGraphName().IsNone())
52     Объявляет — FName GraphName = UE::MVVM::ConversionFunctionHelper::CreateWrapperName(Owner, bSourceToDestination);
53     Вызывает ConversionFunction->Deprecation_SetWrapperGraphName(Blueprint, GraphName, Path)
54     Записывает в Path значение FMVVMBlueprintPropertyPath()
57 Иначе
59   Если (!Wrapper.IsNone())
61     Объявляет — TObjectPtr<UEdGraph>* GraphPtr = Blueprint->FunctionGraphs.FindByPredicate([Wrapper](const UEdGraph* Other) { return Other->GetFName() == Wrapper; });
62     Если (GraphPtr)
64       Записывает в ConversionFunction значение NewObject<UMVVMBlueprintViewConversionFunction>(Blueprint)
65       Вызывает ConversionFunction->Deprecation_InitializeFromWrapperGraph(Blueprint, *GraphPtr)
68   Иначе
68     Если (!Reference.GetMemberName().IsNone())
70       Записывает в ConversionFunction значение NewObject<UMVVMBlueprintViewConversionFunction>(Blueprint)
71       Объявляет — FName GraphName = UE::MVVM::ConversionFunctionHelper::CreateWrapperName(Owner, bSourceToDestination);
72       Вызывает ConversionFunction->Deprecation_InitializeFromMemberReference(Blueprint, GraphName, Reference, Path)
73       Записывает в Path значение FMVVMBlueprintPropertyPath()
75   Записывает в Wrapper значение FName()
76   Записывает в Reference значение FMemberReference()
```

<a id="sym-694824"></a>

## FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction::__anon6a421cf80102::__anon6a421cf80202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 61 · function

```
FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction::__anon6a421cf80102::__anon6a421cf80202(const UEdGraph* Other)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [Wrapper]
61 Возвращает Other->GetFName() == Wrapper
```

<a id="sym-694825"></a>

## FMVVMBlueprintViewBinding::GetFName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 86 · function

```
FName FMVVMBlueprintViewBinding::GetFName() const
```

AST · строки 86–89

```
88 Возвращает *BindingId.ToString(EGuidFormats::DigitsWithHyphensLower)
```

<a id="sym-694826"></a>

## UE::MVVM::Private::GetBindingPathName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 93 · function

```
FString UE::MVVM::Private::GetBindingPathName(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,bool bIsSource,bool bUseDisplayName,bool bAppendFunctionKeywords)
```

AST · строки 93–200

```
95 Объявляет — UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
96 Объявляет — UMVVMBlueprintView* BlueprintView = ExtensionView->GetBlueprintView();
98 Объявляет — TStringBuilder<256> NameBuilder;
100 Объявляет — auto AddPath = [&](const FMVVMBlueprintPropertyPath& ArgumentPath) { NameBuilder << ArgumentPath.ToString(WidgetBlueprint, bUseDisplayName, bAppendFunctionKeywords); };
105 Если (UMVVMBlueprintViewConversionFunction* ViewConversionFunction = Binding.Conversion.GetConversionFunction(bIsSource))
107   Объявляет — FMVVMBlueprintFunctionReference ConversionFunction = ViewConversionFunction->GetConversionFunction();
108   Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
110     Если (const UFunction* ConversionFunctionPtr = ConversionFunction.GetFunction(WidgetBlueprint))
112       Если (bUseDisplayName)
114         Операция — NameBuilder << ConversionFunctionPtr->GetDisplayNameText().ToString()
116       Иначе
118         Операция — NameBuilder << ConversionFunctionPtr->GetFName()
121       Если (bAppendFunctionKeywords)
123         Объявляет — FString FunctionKeywords = ConversionFunctionPtr->GetMetaData(FBlueprintMetadata::MD_FunctionKeywords);
124         Если (!FunctionKeywords.IsEmpty())
126           Операция — NameBuilder << TEXT(".")
127           Операция — NameBuilder << FunctionKeywords
131     Иначе
133       Операция — NameBuilder << TEXT("<ERROR>")
136   Иначе
136     Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
138       Объявляет — TSubclassOf<UK2Node> ConversionFunctionNode = ConversionFunction.GetNode();
139       Если (ConversionFunctionNode.Get())
141         Если (bUseDisplayName)
143           Операция — NameBuilder << ConversionFunctionNode->GetDisplayNameText().ToString()
145         Иначе
147           Операция — NameBuilder << ConversionFunctionNode->GetFName()
150       Иначе
152         Операция — NameBuilder << TEXT("<ERROR>")
155     Иначе
157       Операция — NameBuilder << TEXT("<ERROR>")
162   Операция — NameBuilder << TEXT("(")
164   Объявляет — bool bFirst = true;
165   Перебор — for (const FMVVMBlueprintPin& Pin : ViewConversionFunction->GetPins())
167     Если (!bFirst)
169       Операция — NameBuilder << TEXT(", ")
172     Если (Pin.UsedPathAsValue())
174       Вызывает AddPath(Pin.GetPath())
176     Иначе
178       Операция — NameBuilder << Pin.GetValueAsString(WidgetBlueprint->SkeletonGeneratedClass)
181     Записывает в bFirst значение false
184   Операция — NameBuilder << TEXT(")")
187 Иначе
189   Объявляет — const FMVVMBlueprintPropertyPath& PropertyPath = bIsSource ? Binding.SourcePath : Binding.DestinationPath;
190   Вызывает AddPath(PropertyPath)
193 Объявляет — FString Name = NameBuilder.ToString();
194 Если (Name.IsEmpty())
196   Записывает в Name значение TEXT("<none>")
199 Возвращает Name
```

<a id="sym-694827"></a>

## UE::MVVM::Private::GetBindingPathName::__anon6a421cf80302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 101 · function

```
UE::MVVM::Private::GetBindingPathName::__anon6a421cf80302(const FMVVMBlueprintPropertyPath& ArgumentPath)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&]
102 Операция — NameBuilder << ArgumentPath.ToString(WidgetBlueprint, bUseDisplayName, bAppendFunctionKeywords)
```

<a id="sym-694828"></a>

## FMVVMBlueprintViewBinding::GetDisplayNameString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 203 · function

```
FString FMVVMBlueprintViewBinding::GetDisplayNameString(const UWidgetBlueprint * WidgetBlueprint,bool bUseDisplayName) const
```

AST · строки 203–231

```
205 Вызывает check(WidgetBlueprint)
207 Объявляет — TStringBuilder<256> NameBuilder;
208 Объявляет — bool bAppendFunctionKeywords = false;
209 Операция — NameBuilder << UE::MVVM::Private::GetBindingPathName(WidgetBlueprint, *this, false, bUseDisplayName, bAppendFunctionKeywords)
211 Если (BindingType == EMVVMBindingMode::TwoWay)
213   Операция — NameBuilder << TEXT(" <-> ")
215 Иначе
215   Если (UE::MVVM::IsForwardBinding(BindingType))
217     Операция — NameBuilder << TEXT(" <- ")
219   Иначе
219     Если (UE::MVVM::IsBackwardBinding(BindingType))
221       Операция — NameBuilder << TEXT(" -> ")
223     Иначе
225       Операция — NameBuilder << TEXT(" ??? ")
228 Операция — NameBuilder << UE::MVVM::Private::GetBindingPathName(WidgetBlueprint, *this, true, bUseDisplayName, bAppendFunctionKeywords)
230 Возвращает NameBuilder.ToString()
```

<a id="sym-694829"></a>

## FMVVMBlueprintViewBinding::GetSearchableString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewBinding.cpp, строка 233 · function

```
FString FMVVMBlueprintViewBinding::GetSearchableString(const UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 233–252

```
235 Вызывает check(WidgetBlueprint)
238 Объявляет — TStringBuilder<258> Builder;
239 Объявляет — bool bDisplayName = true;
240 Объявляет — bool bAppendFunctionKeywords = true;
241 Операция — Builder << UE::MVVM::Private::GetBindingPathName(WidgetBlueprint, *this, false, bDisplayName, bAppendFunctionKeywords)
242 Операция — Builder << UE::MVVM::Private::GetBindingPathName(WidgetBlueprint, *this, true, bDisplayName, bAppendFunctionKeywords)
244 Объявляет — FString Result = Builder.ToString();
247 Вызывает Result.ReplaceInline(TEXT(")"), TEXT(" "))
248 Вызывает Result.ReplaceInline(TEXT("("), TEXT(" "))
249 Вызывает Result.ReplaceInline(TEXT(","), TEXT(" "))
251 Возвращает Result
```

<a id="sym-694830"></a>

## UMVVMBlueprintViewCondition::SetConditionPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 30 · function

```
void UMVVMBlueprintViewCondition::SetConditionPath(FMVVMBlueprintPropertyPath InConditionPath)
```

AST · строки 30–54

```
32 Если (InConditionPath == ConditionPath)
34   Завершает вызов без значения
37 Вызывает UpdatePinValues()
38 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
40 Записывает в ConditionPath значение MoveTemp(InConditionPath)
41 Записывает в GraphName значение FName()
43 Если (ConditionPath.IsValid() || DestinationPath.IsValid())
45   Объявляет — TStringBuilder<256> StringBuilder;
46   Операция — StringBuilder << TEXT("__")
47   Операция — StringBuilder << FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
48   Записывает в GraphName значение StringBuilder.ToString()
51 Записывает в bNeedsToRegenerateChildren значение true
53 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694831"></a>

## UMVVMBlueprintViewCondition::SetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 56 · function

```
void UMVVMBlueprintViewCondition::SetDestinationPath(FMVVMBlueprintPropertyPath InDestinationPath)
```

AST · строки 56–81

```
58 Если (InDestinationPath == DestinationPath)
60   Завершает вызов без значения
64 Вызывает RemoveWrapperGraph(RemoveConversionFunctionCurrentValues)
66 Записывает в DestinationPath значение MoveTemp(InDestinationPath)
67 Записывает в GraphName значение FName()
69 Если (ConditionPath.IsValid() || DestinationPath.IsValid())
71   Объявляет — TStringBuilder<256> StringBuilder;
72   Операция — StringBuilder << TEXT("__")
73   Операция — StringBuilder << FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
74   Записывает в GraphName значение StringBuilder.ToString()
77 Записывает в bNeedsToRegenerateChildren значение true
79 Вызывает CreateWrapperGraphInternal()
80 Вызывает SavePinValues()
```

<a id="sym-694832"></a>

## UMVVMBlueprintViewCondition::SetOperation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 83 · function

```
void UMVVMBlueprintViewCondition::SetOperation(EMVVMConditionOperation InOperation)
```

AST · строки 83–97

```
85 Если (InOperation == ConditionOperation)
87   Завершает вызов без значения
90 Вызывает UpdatePinValues()
91 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
92 Записывает в ConditionOperation значение InOperation
94 Записывает в bNeedsToRegenerateChildren значение true
96 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694833"></a>

## UMVVMBlueprintViewCondition::SetOperationValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 99 · function

```
void UMVVMBlueprintViewCondition::SetOperationValue(float NewValue)
```

AST · строки 99–114

```
102 Если (NewValue == Value)
104   Завершает вызов без значения
107 Вызывает UpdatePinValues()
108 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
109 Записывает в Value значение NewValue
111 Записывает в bNeedsToRegenerateChildren значение true
113 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694834"></a>

## UMVVMBlueprintViewCondition::SetOperationMaxValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 116 · function

```
void UMVVMBlueprintViewCondition::SetOperationMaxValue(float NewMaxValue)
```

AST · строки 116–131

```
119 Если (NewMaxValue == MaxValue)
121   Завершает вызов без значения
124 Вызывает UpdatePinValues()
125 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
126 Записывает в MaxValue значение NewMaxValue
128 Записывает в bNeedsToRegenerateChildren значение true
130 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694835"></a>

## UMVVMBlueprintViewCondition::SetCachedWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 133 · function

```
void UMVVMBlueprintViewCondition::SetCachedWrapperGraphInternal(UEdGraph * Graph,UK2Node * Node,UMVVMK2Node_IsConditionValid * SourceNode)
```

AST · строки 133–159

```
135 Если (CachedWrapperDestinationNode && OnUserDefinedPinRenamedHandle.IsValid())
137   Вызывает CachedWrapperDestinationNode->OnUserDefinedPinRenamed().Remove(OnUserDefinedPinRenamedHandle)
139 Если (CachedWrapperGraph && OnGraphChangedHandle.IsValid())
141   Вызывает CachedWrapperGraph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
144 Записывает в CachedWrapperGraph значение Graph
145 Записывает в CachedWrapperDestinationNode значение Node
146 Записывает в CachedConditionValidNode значение SourceNode
147 Вызывает OnGraphChangedHandle.Reset()
148 Вызывает OnUserDefinedPinRenamedHandle.Reset()
150 Если (CachedWrapperGraph)
152   Записывает в OnGraphChangedHandle значение CachedWrapperGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UMVVMBlueprintViewCondition::HandleGraphChanged))
154 Если (CachedWrapperDestinationNode)
156   Записывает в OnUserDefinedPinRenamedHandle значение CachedWrapperDestinationNode->OnUserDefinedPinRenamed().AddUObject(this, &UMVVMBlueprintViewCondition::HandleUserDefinedPinRenamed)
158 Вызывает UpdateConditionKeyInternal()
```

<a id="sym-694836"></a>

## UMVVMBlueprintViewCondition::GetOrCreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 161 · function

```
UEdGraph * UMVVMBlueprintViewCondition::GetOrCreateWrapperGraph()
```

AST · строки 161–170

```
163 Если (CachedWrapperGraph)
165   Возвращает CachedWrapperGraph
168 Вызывает CreateWrapperGraphInternal()
169 Возвращает CachedWrapperGraph
```

<a id="sym-694837"></a>

## UMVVMBlueprintViewCondition::RecreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 172 · function

```
void UMVVMBlueprintViewCondition::RecreateWrapperGraph()
```

AST · строки 172–186

```
174 Записывает в GraphName значение FName()
176 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
178 Объявляет — TStringBuilder<256> StringBuilder;
179 Операция — StringBuilder << TEXT("__")
180 Операция — StringBuilder << FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
181 Записывает в GraphName значение StringBuilder.ToString()
183 Записывает в bNeedsToRegenerateChildren значение true
185 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694838"></a>

## UMVVMBlueprintViewCondition::RemoveWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 188 · function

```
void UMVVMBlueprintViewCondition::RemoveWrapperGraph(ERemoveWrapperGraphParam ActionForCurrentValues)
```

AST · строки 188–201

```
190 Если (CachedWrapperGraph)
192   Вызывает FBlueprintEditorUtils::RemoveGraph(GetWidgetBlueprintInternal(), CachedWrapperGraph)
193   Вызывает SetCachedWrapperGraphInternal(nullptr, nullptr, nullptr)
196 Вызывает Messages.Empty()
197 Если (ActionForCurrentValues == RemoveConversionFunctionCurrentValues)
199   Вызывает SavedPins.Empty()
```

<a id="sym-694839"></a>

## UMVVMBlueprintViewCondition::GetOrCreateGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 203 · function

```
UEdGraphPin * UMVVMBlueprintViewCondition::GetOrCreateGraphPin(const FMVVMBlueprintPinId & PinId)
```

AST · строки 203–212

```
205 Вызывает GetOrCreateWrapperGraph()
206 Объявляет — UEdGraphPin* FoundPin = nullptr;
207 Если (CachedWrapperDestinationNode != nullptr)
209   Записывает в FoundPin значение UE::MVVM::ConversionFunctionHelper::FindPin(CachedWrapperDestinationNode, PinId.GetNames())
211 Возвращает FoundPin
```

<a id="sym-694840"></a>

## UMVVMBlueprintViewCondition::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 214 · function

```
void UMVVMBlueprintViewCondition::SavePinValues()
```

AST · строки 214–225

```
216 Если (!bLoadingPins)
218   Вызывает SavedPins.Empty()
219   Если (CachedWrapperDestinationNode)
221     Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintInternal();
222     Записывает в SavedPins значение FMVVMBlueprintPin::CreateFromNode(Blueprint, CachedWrapperDestinationNode)
```

<a id="sym-694841"></a>

## UMVVMBlueprintViewCondition::UpdatePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 227 · function

```
void UMVVMBlueprintViewCondition::UpdatePinValues()
```

AST · строки 227–241

```
229 Если (CachedWrapperDestinationNode == nullptr)
231   Завершает вызов без значения
233 Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintInternal();
234 Вызывает SavedPins.RemoveAll([](const FMVVMBlueprintPin& Pin) { return Pin.GetStatus() != EMVVMBlueprintPinStatus::Orphaned; })
236 Если (CachedWrapperDestinationNode)
238   Объявляет — TArray<FMVVMBlueprintPin> TmpSavedPins = FMVVMBlueprintPin::CreateFromNode(Blueprint, CachedWrapperDestinationNode);
239   Вызывает SavedPins.Append(TmpSavedPins)
```

<a id="sym-694842"></a>

## UMVVMBlueprintViewCondition::UpdatePinValues::__anon3411f0840102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 234 · function

```
UMVVMBlueprintViewCondition::UpdatePinValues::__anon3411f0840102(const FMVVMBlueprintPin& Pin)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — []
234 Возвращает Pin.GetStatus() != EMVVMBlueprintPinStatus::Orphaned
```

<a id="sym-694843"></a>

## UMVVMBlueprintViewCondition::HasOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 243 · function

```
bool UMVVMBlueprintViewCondition::HasOrphanedPin() const
```

AST · строки 243–253

```
245 Перебор — for (const FMVVMBlueprintPin& Pin : SavedPins)
247   Если (Pin.GetStatus() == EMVVMBlueprintPinStatus::Orphaned)
249     Возвращает true
252 Возвращает false
```

<a id="sym-694844"></a>

## UMVVMBlueprintViewCondition::UpdateConditionKeyInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 255 · function

```
void UMVVMBlueprintViewCondition::UpdateConditionKeyInternal()
```

AST · строки 255–261

```
257 Если (CachedConditionValidNode)
259   Записывает в CachedConditionValidNode->ConditionKey значение ConditionKey
```

<a id="sym-694845"></a>

## UMVVMBlueprintViewCondition::UpdateConditionKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 263 · function

```
void UMVVMBlueprintViewCondition::UpdateConditionKey(FMVVMViewClass_ConditionKey InConditionKey)
```

AST · строки 263–270

```
265 Если (ConditionKey != InConditionKey)
267   Записывает в ConditionKey значение InConditionKey
268   Вызывает UpdateConditionKeyInternal()
```

<a id="sym-694846"></a>

## UMVVMBlueprintViewCondition::GetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 273 · function

```
FMVVMBlueprintPropertyPath UMVVMBlueprintViewCondition::GetPinPath(const FMVVMBlueprintPinId & PinId) const
```

AST · строки 273–277

```
275 Объявляет — const FMVVMBlueprintPin* ViewPin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
276 Возвращает ViewPin ? ViewPin->GetPath() : FMVVMBlueprintPropertyPath()
```

<a id="sym-694847"></a>

## UMVVMBlueprintViewCondition::GetPinPath::__anon3411f0840202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 275 · function

```
UMVVMBlueprintViewCondition::GetPinPath::__anon3411f0840202(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [&PinId]
275 Возвращает PinId == Other.GetId()
```

<a id="sym-694848"></a>

## UMVVMBlueprintViewCondition::SetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 279 · function

```
void UMVVMBlueprintViewCondition::SetPinPath(const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 279–301

```
281 Объявляет — UEdGraphPin* GraphPin = GetOrCreateGraphPin(PinId);
283 Если (GraphPin)
285   Объявляет — UBlueprint* Blueprint = GetWidgetBlueprintInternal();
287   Объявляет — FMVVMBlueprintPin* ViewPin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
288   Если (!ViewPin)
290     Записывает в ViewPin значение &SavedPins.Add_GetRef(FMVVMBlueprintPin::CreateFromPin(Blueprint, GraphPin))
294   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
296   Вызывает UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(Blueprint, Path, GraphPin)
299   Вызывает ViewPin->SetPath(UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin(Blueprint, GraphPin, false))
```

<a id="sym-694849"></a>

## UMVVMBlueprintViewCondition::SetPinPath::__anon3411f0840302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 287 · function

```
UMVVMBlueprintViewCondition::SetPinPath::__anon3411f0840302(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — [&PinId]
287 Возвращает PinId == Other.GetId()
```

<a id="sym-694850"></a>

## UMVVMBlueprintViewCondition::SetPinPathNoGraphGeneration

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 303 · function

```
void UMVVMBlueprintViewCondition::SetPinPathNoGraphGeneration(const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 303–314

```
305 Объявляет — FMVVMBlueprintPin* ViewPin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
306 Если (!ViewPin)
308   Записывает в ViewPin значение &SavedPins.Emplace_GetRef(PinId)
309   Вызывает ViewPin->SetPath(Path)
313 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetWidgetBlueprintInternal())
```

<a id="sym-694851"></a>

## UMVVMBlueprintViewCondition::SetPinPathNoGraphGeneration::__anon3411f0840402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 305 · function

```
UMVVMBlueprintViewCondition::SetPinPathNoGraphGeneration::__anon3411f0840402(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [&PinId]
305 Возвращает PinId == Other.GetId()
```

<a id="sym-694852"></a>

## UMVVMBlueprintViewCondition::GetWidgetBlueprintInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 316 · function

```
UWidgetBlueprint * UMVVMBlueprintViewCondition::GetWidgetBlueprintInternal() const
```

AST · строки 316–319

```
318 Возвращает GetOuterUMVVMBlueprintView()->GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint()
```

<a id="sym-694853"></a>

## UMVVMBlueprintViewCondition::GetDestinationSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 321 · function

```
const UFunction * UMVVMBlueprintViewCondition::GetDestinationSignature() const
```

AST · строки 321–337

```
323 Если (DestinationPath.IsValid() && DestinationPath.GetFieldPaths().Num() > 0)
325   Объявляет — const UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprintInternal();
326   Объявляет — const FMVVMBlueprintFieldPath& LastPath = DestinationPath.GetFieldPaths().Last();
327   Объявляет — UE::MVVM::FMVVMConstFieldVariant LastField = LastPath.GetField(WidgetBlueprint->SkeletonGeneratedClass);
328   Если (LastField.IsProperty())
330     Если (const FMulticastDelegateProperty* Property = CastField<FMulticastDelegateProperty>(LastField.GetProperty()))
332       Возвращает Property->SignatureFunction.Get()
336 Возвращает nullptr
```

<a id="sym-694854"></a>

## UMVVMBlueprintViewCondition::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 339 · function

```
UEdGraph * UMVVMBlueprintViewCondition::CreateWrapperGraphInternal()
```

AST · строки 339–377

```
341 Если (GraphName.IsNone() || !DestinationPath.IsValid())
343   Возвращает nullptr
346 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprintInternal();
347 Объявляет — UE::MVVM::ConversionFunctionHelper::FCreateGraphParams Params;
348 Записывает в Params.bIsConst значение false
349 Записывает в Params.bTransient значение true
350 Записывает в Params.bIsForEvent значение true
351 Объявляет — TValueOrError<UE::MVVM::ConversionFunctionHelper::FCreateGraphResult, FText> CreateSetterGraphResult = UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(WidgetBlueprint, GraphName, nullptr, DestinationPath, Params);
352 Если (CreateSetterGraphResult.HasError())
354   Вызывает SetCachedWrapperGraphInternal(nullptr, nullptr, nullptr)
355   Возвращает nullptr
358 Объявляет — static FName NAME_Hidden("Hidden");
359 Вызывает UE::MVVM::ConversionFunctionHelper::SetMetaData(CreateSetterGraphResult.GetValue().NewGraph, NAME_Hidden, FStringView())
361 Объявляет — UMVVMK2Node_IsConditionValid* BranchNode = Cast<UMVVMK2Node_IsConditionValid>(UE::MVVM::ConversionFunctionHelper::InsertEarlyExitBranchNode(CreateSetterGraphResult.GetValue().NewGraph, UMVVMK2Node_IsConditionValid::StaticClass()));
363 Объявляет — const UEdGraphSchema* GraphSchema = GetDefault<UMVVMConversionFunctionGraphSchema>();
365 Вызывает GraphSchema->TrySetDefaultValue(*BranchNode->GetOperationPin(), UEnum::GetValueAsString(ConditionOperation))
366 Вызывает GraphSchema->TrySetDefaultValue(*BranchNode->GetCompareValuePin(), LexToString(Value))
367 Вызывает GraphSchema->TrySetDefaultValue(*BranchNode->GetCompareMaxValuePin(), LexToString(MaxValue))
369 Вызывает UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(WidgetBlueprint, ConditionPath, BranchNode->GetValuePin())
373 Вызывает SetCachedWrapperGraphInternal(CreateSetterGraphResult.GetValue().NewGraph, CreateSetterGraphResult.GetValue().WrappedNode, BranchNode)
374 Вызывает LoadPinValuesInternal()
376 Возвращает CachedWrapperGraph
```

<a id="sym-694855"></a>

## UMVVMBlueprintViewCondition::LoadPinValuesInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 379 · function

```
void UMVVMBlueprintViewCondition::LoadPinValuesInternal()
```

AST · строки 379–387

```
381 Объявляет — TGuardValue<bool> Tmp(bLoadingPins, true);
382 Если (CachedWrapperDestinationNode)
384   Объявляет — TArray<FMVVMBlueprintPin> MissingPins = FMVVMBlueprintPin::CopyAndReturnMissingPins(GetWidgetBlueprintInternal(), CachedWrapperDestinationNode, SavedPins);
385   Вызывает SavedPins.Append(MissingPins)
```

<a id="sym-694856"></a>

## UMVVMBlueprintViewCondition::GetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 389 · function

```
TArray<FText> UMVVMBlueprintViewCondition::GetCompilationMessages(EMessageType InMessageType) const
```

AST · строки 389–401

```
391 Объявляет — TArray<FText> Result;
392 Вызывает Result.Reset(Messages.Num())
393 Перебор — for (const FMessage& Msg : Messages)
395   Если (Msg.MessageType == InMessageType)
397     Вызывает Result.Add(Msg.MessageText)
400 Возвращает Result
```

<a id="sym-694857"></a>

## UMVVMBlueprintViewCondition::HasCompilationMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 403 · function

```
bool UMVVMBlueprintViewCondition::HasCompilationMessage(EMessageType InMessageType) const
```

AST · строки 403–409

```
405 Возвращает Messages.ContainsByPredicate([InMessageType](const FMessage& Other) { return Other.MessageType == InMessageType; })
```

<a id="sym-694858"></a>

## UMVVMBlueprintViewCondition::HasCompilationMessage::__anon3411f0840502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 406 · function

```
UMVVMBlueprintViewCondition::HasCompilationMessage::__anon3411f0840502(const FMessage& Other)
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [InMessageType]
407 Возвращает Other.MessageType == InMessageType
```

<a id="sym-694859"></a>

## UMVVMBlueprintViewCondition::AddCompilationToBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 411 · function

```
void UMVVMBlueprintViewCondition::AddCompilationToBinding(FMessage MessageToAdd) const
```

AST · строки 411–414

```
413 Вызывает Messages.Add(MoveTemp(MessageToAdd))
```

<a id="sym-694860"></a>

## UMVVMBlueprintViewCondition::ResetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 416 · function

```
void UMVVMBlueprintViewCondition::ResetCompilationMessages()
```

Передаёт управление Messages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает Messages.Reset()
```

<a id="sym-694861"></a>

## UMVVMBlueprintViewCondition::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 421 · function

```
FText UMVVMBlueprintViewCondition::GetDisplayName(bool bUseDisplayName) const
```

AST · строки 421–437

```
423 Объявляет — TArray<FText> JoinArgs;
424 Перебор — for (const FMVVMBlueprintPin& Pin : GetPins())
426   Если (Pin.UsedPathAsValue())
428     Вызывает JoinArgs.Add(Pin.GetPath().ToText(GetWidgetBlueprintInternal(), bUseDisplayName))
432 Возвращает FText::Format(LOCTEXT("BlueprintViewEventDisplayNameFormat", "{0} => {1}({2})") , ConditionPath.ToText(GetWidgetBlueprintInternal(), bUseDisplayName) , DestinationPath.ToText(GetWidgetBlueprintInternal(), bUseDisplayName) , FText::Join(LOCTEXT("PathDelimiter", ", "), JoinArgs) )
```

<a id="sym-694862"></a>

## UMVVMBlueprintViewCondition::GetSearchableString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 439 · function

```
FString UMVVMBlueprintViewCondition::GetSearchableString() const
```

AST · строки 439–461

```
441 Объявляет — TStringBuilder<256> Builder;
442 Операция — Builder << ConditionPath.ToString(GetWidgetBlueprintInternal(), true, true)
443 Операция — Builder << TEXT(' ')
444 Операция — Builder << DestinationPath.ToString(GetWidgetBlueprintInternal(), true, true)
445 Операция — Builder << TEXT('(')
446 Объявляет — bool bFirst = true;
447 Перебор — for (const FMVVMBlueprintPin& Pin : GetPins())
449   Если (!bFirst)
451     Операция — Builder << TEXT(", ")
453   Если (Pin.UsedPathAsValue())
455     Операция — Builder << Pin.GetPath().ToString(GetWidgetBlueprintInternal(), true, true)
457   Записывает в bFirst значение false
459 Операция — Builder << TEXT(')')
460 Возвращает Builder.ToString()
```

<a id="sym-694863"></a>

## UMVVMBlueprintViewCondition::HandleGraphChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 463 · function

```
void UMVVMBlueprintViewCondition::HandleGraphChanged(const FEdGraphEditAction & EditAction)
```

AST · строки 463–489

```
466 Если (EditAction.Graph == CachedWrapperGraph && CachedWrapperGraph)
468   Если (CachedWrapperDestinationNode && EditAction.Nodes.Contains(CachedWrapperDestinationNode))
470     Если (EditAction.Action == EEdGraphActionType::GRAPHACTION_RemoveNode)
472       Записывает в CachedWrapperDestinationNode значение UE::MVVM::ConversionFunctionHelper::GetWrapperNode(CachedWrapperGraph)
473       Вызывает SavePinValues()
474       Вызывает OnWrapperGraphModified.Broadcast()
476     Иначе
476       Если (EditAction.Action == EEdGraphActionType::GRAPHACTION_EditNode)
478         Вызывает SavePinValues()
479         Вызывает OnWrapperGraphModified.Broadcast()
482   Иначе
482     Если (CachedWrapperDestinationNode == nullptr && EditAction.Action == EEdGraphActionType::GRAPHACTION_AddNode)
484       Записывает в CachedWrapperDestinationNode значение UE::MVVM::ConversionFunctionHelper::GetWrapperNode(CachedWrapperGraph)
485       Вызывает SavePinValues()
486       Вызывает OnWrapperGraphModified.Broadcast()
```

<a id="sym-694864"></a>

## UMVVMBlueprintViewCondition::HandleUserDefinedPinRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 491 · function

```
void UMVVMBlueprintViewCondition::HandleUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName)
```

AST · строки 491–498

```
493 Если (InNode == CachedWrapperDestinationNode)
495   Вызывает SavePinValues()
496   Вызывает OnWrapperGraphModified.Broadcast()
```

<a id="sym-694865"></a>

## UMVVMBlueprintViewCondition::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewCondition.cpp, строка 500 · function

```
void UMVVMBlueprintViewCondition::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

AST · строки 500–509

```
502 Вызывает Super::PostEditChangeChainProperty(PropertyChainEvent)
503 Если (bNeedsToRegenerateChildren)
505   Вызывает GetOuterUMVVMBlueprintView()->OnConditionParametersRegenerate.Broadcast(this)
506   Записывает в bNeedsToRegenerateChildren значение false
508 Вызывает GetOuterUMVVMBlueprintView()->OnConditionsUpdated.Broadcast()
```

<a id="sym-694866"></a>

## UMVVMBlueprintViewConversionFunction::IsValidConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 31 · function

```
bool UMVVMBlueprintViewConversionFunction::IsValidConversionFunction(const UBlueprint * WidgetBlueprint,const UFunction * Function)
```

AST · строки 31–66

```
33 Вызывает check(WidgetBlueprint)
34 Вызывает check(Function)
37 Объявляет — const UClass* FunctionClass = Function->GetOuterUClass();
39 Объявляет — bool bIsFromWidgetBlueprint = WidgetBlueprint->GeneratedClass && WidgetBlueprint->GeneratedClass->IsChildOf(FunctionClass) && Function->HasAllFunctionFlags(FUNC_BlueprintPure | FUNC_Const);
40 Объявляет — bool bIsFromSkeletonWidgetBlueprint = WidgetBlueprint->SkeletonGeneratedClass && WidgetBlueprint->SkeletonGeneratedClass->IsChildOf(FunctionClass) && Function->HasAllFunctionFlags(FUNC_BlueprintPure | FUNC_Const);
41 Объявляет — bool bFromBlueprintFunctionLibrary = FunctionClass->IsChildOf<UBlueprintFunctionLibrary>() && Function->HasAllFunctionFlags(FUNC_Static | FUNC_BlueprintPure);
42 Если (!bIsFromWidgetBlueprint && !bIsFromSkeletonWidgetBlueprint && !bFromBlueprintFunctionLibrary)
44   Возвращает false
47 Объявляет — TValueOrError<const FProperty*, FText> ReturnResult = UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(Function);
48 Если (ReturnResult.HasError())
50   Возвращает false
53 Объявляет — const FProperty* ReturnProperty = ReturnResult.GetValue();
54 Если (ReturnProperty == nullptr)
56   Возвращает false
59 Объявляет — TValueOrError<TArray<const FProperty*>, FText> ArgumentsResult = UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(Function);
60 Если (ArgumentsResult.HasError())
62   Возвращает false
65 Возвращает GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(WidgetBlueprint, Function)
```

<a id="sym-694867"></a>

## UMVVMBlueprintViewConversionFunction::IsValidConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 68 · function

```
bool UMVVMBlueprintViewConversionFunction::IsValidConversionNode(const UBlueprint * WidgetBlueprint,const TSubclassOf<UK2Node> Function)
```

AST · строки 68–86

```
70 Вызывает check(WidgetBlueprint)
71 Вызывает check(Function.Get())
73 Объявляет — UEdGraphPin* ReturnPin = UE::MVVM::ConversionFunctionHelper::FindOutputPin(Function.GetDefaultObject());
74 Если (ReturnPin == nullptr)
76   Возвращает false
79 Объявляет — TArray<UEdGraphPin*> ArgumentsResult = UE::MVVM::ConversionFunctionHelper::FindInputPins(Function.GetDefaultObject());
80 Если (ArgumentsResult.Num() == 0)
82   Возвращает false
85 Возвращает GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(WidgetBlueprint, Function)
```

<a id="sym-694868"></a>

## UMVVMBlueprintViewConversionFunction::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 88 · function

```
bool UMVVMBlueprintViewConversionFunction::IsValid(const UBlueprint * SelfContext) const
```

AST · строки 88–105

```
90 Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
92   Объявляет — UClass* SelfClass = SelfContext->SkeletonGeneratedClass ? SelfContext->SkeletonGeneratedClass : SelfContext->GeneratedClass;
93   Объявляет — const UFunction* Function = ConversionFunction.GetFunction(SelfContext);
94   Если (Function)
96     Возвращает IsValidConversionFunction(SelfContext, Function)
99 Иначе
99   Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
101     Объявляет — TSubclassOf<UK2Node> Node = ConversionFunction.GetNode();
102     Возвращает Node.Get() && GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(SelfContext, Node)
104 Возвращает false
```

<a id="sym-694869"></a>

## UMVVMBlueprintViewConversionFunction::NeedsWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 107 · function

```
bool UMVVMBlueprintViewConversionFunction::NeedsWrapperGraph(const UBlueprint * SelfContext) const
```

AST · строки 107–111

```
109 Объявляет — UClass* SelfClass = SelfContext->SkeletonGeneratedClass ? SelfContext->SkeletonGeneratedClass : SelfContext->GeneratedClass;
110 Возвращает NeedsWrapperGraphInternal(SelfClass)
```

<a id="sym-694870"></a>

## UMVVMBlueprintViewConversionFunction::NeedsWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 113 · function

```
bool UMVVMBlueprintViewConversionFunction::NeedsWrapperGraphInternal(const UClass * SkeletalSelfContext) const
```

AST · строки 113–145

```
115 Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
117   Объявляет — const UFunction* Function = ConversionFunction.GetFunction(SkeletalSelfContext);
118   Если (ensure(Function))
120     Объявляет — bool bNeedsWrapper = SavedPins.Num() > 1 || !UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion(Function);
121     Если (!bNeedsWrapper)
124       Если (ensure(CachedWrapperGraph))
126         Перебор — for (UEdGraphNode* Node : CachedWrapperGraph->Nodes)
128           Если (UE::MVVM::ConversionFunctionHelper::IsAutoPromoteNode(Node))
130             Записывает в bNeedsWrapper значение true
131             Выходит из ближайшего цикла или switch — break;
137     Возвращает bNeedsWrapper
140 Иначе
140   Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
142     Возвращает true
144 Возвращает false
```

<a id="sym-694871"></a>

## UMVVMBlueprintViewConversionFunction::IsWrapperGraphTransient

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 147 · function

```
bool UMVVMBlueprintViewConversionFunction::IsWrapperGraphTransient() const
```

AST · строки 147–150

```
149 Возвращает bWrapperGraphTransient
```

<a id="sym-694872"></a>

## UMVVMBlueprintViewConversionFunction::IsUbergraphPage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 152 · function

```
bool UMVVMBlueprintViewConversionFunction::IsUbergraphPage() const
```

AST · строки 152–155

```
154 Возвращает bIsUbergraphPage
```

<a id="sym-694873"></a>

## UMVVMBlueprintViewConversionFunction::SetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 157 · function

```
void UMVVMBlueprintViewConversionFunction::SetDestinationPath(FMVVMBlueprintPropertyPath InDestinationPath)
```

AST · строки 157–165

```
159 Если (InDestinationPath == DestinationPath)
161   Завершает вызов без значения
164 Записывает в DestinationPath значение MoveTemp(InDestinationPath)
```

<a id="sym-694874"></a>

## UMVVMBlueprintViewConversionFunction::GetCompiledFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 167 · function

```
const UFunction * UMVVMBlueprintViewConversionFunction::GetCompiledFunction(const UClass * SelfContext) const
```

AST · строки 167–192

```
169 Если (NeedsWrapperGraphInternal(SelfContext))
171   Объявляет — FMemberReference CompiledFunction;
172   Если (bIsUbergraphPage)
174     Вызывает CompiledFunction.SetSelfMember(UE::MVVM::BindingHelper::GetDelegateSignatureName(GraphName))
176   Иначе
178     Вызывает CompiledFunction.SetSelfMember(GraphName)
180   Возвращает CompiledFunction.ResolveMember<UFunction>(const_cast<UClass*>(SelfContext))
184 Вызывает check(ConversionFunction.GetType() != EMVVMBlueprintFunctionReferenceType::Node)
187 Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
189   Возвращает ConversionFunction.GetFunction(SelfContext)
191 Возвращает nullptr
```

<a id="sym-694875"></a>

## UMVVMBlueprintViewConversionFunction::GetCompiledFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 194 · function

```
FName UMVVMBlueprintViewConversionFunction::GetCompiledFunctionName(const UClass * SelfContext) const
```

AST · строки 194–202

```
196 Если (NeedsWrapperGraphInternal(SelfContext))
198   Вызывает ensure(!GraphName.IsNone())
199   Возвращает GraphName
201 Возвращает ConversionFunction.GetName()
```

<a id="sym-694876"></a>

## UMVVMBlueprintViewConversionFunction::GetConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 204 · function

```
FMVVMBlueprintFunctionReference UMVVMBlueprintViewConversionFunction::GetConversionFunction() const
```

AST · строки 204–207

```
206 Возвращает ConversionFunction
```

<a id="sym-694877"></a>

## UMVVMBlueprintViewConversionFunction::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 209 · function

```
void UMVVMBlueprintViewConversionFunction::Reset()
```

AST · строки 209–218

```
211 Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference()
212 Записывает в GraphName значение FName()
213 Записывает в bWrapperGraphTransient значение true
214 Записывает в bIsUbergraphPage значение false
215 Записывает в LatentEventNodeUUID значение nullptr
216 Вызывает SavedPins.Reset()
217 Вызывает SetCachedWrapperGraph(nullptr, nullptr, nullptr)
```

<a id="sym-694878"></a>

## UMVVMBlueprintViewConversionFunction::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 220 · function

```
void UMVVMBlueprintViewConversionFunction::Initialize(UBlueprint * InContext,FName InGraphName,FMVVMBlueprintFunctionReference InFunction)
```

AST · строки 220–248

```
222 Вызывает Reset()
224 Если (ensure(InFunction.IsValid(InContext) && !InGraphName.IsNone()))
226   Записывает в ConversionFunction значение InFunction
227   Вызывает check(GraphName.IsNone())
229   Записывает в bIsUbergraphPage значение IsConversionFunctionAsyncNode()
231   Если (bIsUbergraphPage)
233     Объявляет — TStringBuilder<256> StringBuilder;
234     Операция — StringBuilder << InGraphName
235     Операция — StringBuilder << TEXT("_Async")
237     Записывает в GraphName значение StringBuilder.ToString()
239   Иначе
241     Записывает в GraphName значение InGraphName
243   Записывает в bWrapperGraphTransient значение true
244   Записывает в LatentEventNodeUUID значение nullptr
245   Вызывает CreateWrapperGraphInternal(InContext)
246   Вызывает SavePinValues(InContext)
```

<a id="sym-694879"></a>

## UMVVMBlueprintViewConversionFunction::InitializeFromFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 250 · function

```
void UMVVMBlueprintViewConversionFunction::InitializeFromFunction(UBlueprint * InContext,FName InGraphName,const UFunction * InFunction)
```

AST · строки 250–265

```
252 Вызывает Reset()
254 Если (ensure(InFunction && !InGraphName.IsNone()))
256   Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference(InContext, InFunction)
257   Вызывает check(GraphName.IsNone())
258   Записывает в GraphName значение InGraphName
259   Записывает в bWrapperGraphTransient значение true
260   Записывает в bIsUbergraphPage значение false
261   Записывает в LatentEventNodeUUID значение nullptr
262   Вызывает CreateWrapperGraphInternal(InContext)
263   Вызывает SavePinValues(InContext)
```

<a id="sym-694880"></a>

## UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 267 · function

```
void UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromWrapperGraph(UBlueprint * SelfContext,UEdGraph * Graph)
```

AST · строки 267–296

```
269 Вызывает Reset()
271 Если (UK2Node* WrapperNode = UE::MVVM::ConversionFunctionHelper::GetWrapperNode(Graph))
273   Если (UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(WrapperNode))
275     Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference(CallFunction->FunctionReference)
277   Иначе
279     Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference(WrapperNode->GetClass())
281   Вызывает check(WrapperNode->GetGraph())
282   Вызывает SetCachedWrapperGraph(SelfContext, WrapperNode->GetGraph(), WrapperNode)
284   Вызывает check(GraphName.IsNone())
285   Записывает в GraphName значение CachedWrapperGraph->GetFName()
286   Записывает в bWrapperGraphTransient значение true
288   Вызывает SavePinValues(SelfContext)
290   Если (bWrapperGraphTransient && CachedWrapperNode)
292     Вызывает SelfContext->FunctionGraphs.RemoveSingle(CachedWrapperGraph)
293     Вызывает CachedWrapperGraph->SetFlags(RF_Transient)
```

<a id="sym-694881"></a>

## UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromMemberReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 298 · function

```
void UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromMemberReference(UBlueprint * SelfContext,FName InGraphName,FMemberReference MemberReference,const FMVVMBlueprintPropertyPath & Source)
```

AST · строки 298–323

```
300 Вызывает Reset()
302 Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference(MemberReference)
304 Вызывает check(GraphName.IsNone())
305 Записывает в GraphName значение InGraphName
306 Записывает в bWrapperGraphTransient значение true
309 Объявляет — UClass* GeneratedClass = SelfContext->SkeletonGeneratedClass ? SelfContext->SkeletonGeneratedClass : SelfContext->GeneratedClass;
310 Объявляет — const UFunction* Function = ConversionFunction.GetFunction(GeneratedClass);
311 Объявляет — const FProperty* PinProperty = Function ? UE::MVVM::BindingHelper::GetFirstArgumentProperty(Function) : nullptr;
312 Если (PinProperty)
314   Объявляет — FName PinPropertyName = PinProperty->GetFName();
315   Объявляет — FMVVMBlueprintPin NewPin = FMVVMBlueprintPin(FMVVMBlueprintPinId(MakeArrayView(&PinPropertyName, 1)));
316   Вызывает NewPin.SetPath(Source)
317   Вызывает SavedPins.Add(MoveTemp(NewPin))
319 Иначе
321   Вызывает SavedPins.Reset()
```

<a id="sym-694882"></a>

## UMVVMBlueprintViewConversionFunction::Deprecation_SetWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 325 · function

```
void UMVVMBlueprintViewConversionFunction::Deprecation_SetWrapperGraphName(UBlueprint * SelfContext,FName InGraphName,const FMVVMBlueprintPropertyPath & Source)
```

AST · строки 325–348

```
327 Если (ensure(SavedPins.Num() == 0) && ensure(GraphName.IsNone()))
329   Записывает в GraphName значение InGraphName
330   Записывает в bWrapperGraphTransient значение true
333   Объявляет — UClass* GeneratedClass = SelfContext->SkeletonGeneratedClass ? SelfContext->SkeletonGeneratedClass : SelfContext->GeneratedClass;
334   Объявляет — const UFunction* Function = ConversionFunction.GetFunction(GeneratedClass);
335   Объявляет — const FProperty* PinProperty = Function ? UE::MVVM::BindingHelper::GetFirstArgumentProperty(Function) : nullptr;
336   Если (PinProperty)
338     Объявляет — FName PinPropertyName = PinProperty->GetFName();
339     Объявляет — FMVVMBlueprintPin NewPin = FMVVMBlueprintPin(FMVVMBlueprintPinId(MakeArrayView(&PinPropertyName, 1)));
340     Вызывает NewPin.SetPath(Source)
341     Вызывает SavedPins.Add(MoveTemp(NewPin))
343   Иначе
345     Вызывает SavedPins.Reset()
```

<a id="sym-694883"></a>

## UMVVMBlueprintViewConversionFunction::SetCachedWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 350 · function

```
void UMVVMBlueprintViewConversionFunction::SetCachedWrapperGraph(UBlueprint * Context,UEdGraph * Graph,UK2Node * Node)
```

AST · строки 350–376

```
352 Если (CachedWrapperNode && OnUserDefinedPinRenamedHandle.IsValid())
354   Вызывает CachedWrapperNode->OnUserDefinedPinRenamed().Remove(OnUserDefinedPinRenamedHandle)
356 Если (CachedWrapperGraph && OnGraphChangedHandle.IsValid())
358   Вызывает CachedWrapperGraph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
361 Записывает в CachedWrapperGraph значение Graph
362 Записывает в CachedWrapperNode значение Node
363 Вызывает OnGraphChangedHandle.Reset()
364 Вызывает OnUserDefinedPinRenamedHandle.Reset()
366 Если (CachedWrapperGraph && Context)
368   Объявляет — TWeakObjectPtr<UBlueprint> WeakContext = Context;
369   Записывает в OnGraphChangedHandle значение CachedWrapperGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UMVVMBlueprintViewConversionFunction::HandleGraphChanged, WeakContext))
371 Если (CachedWrapperNode && Context)
373   Объявляет — TWeakObjectPtr<UBlueprint> WeakContext = Context;
374   Записывает в OnUserDefinedPinRenamedHandle значение CachedWrapperNode->OnUserDefinedPinRenamed().AddUObject(this, &UMVVMBlueprintViewConversionFunction::HandleUserDefinedPinRenamed, WeakContext)
```

<a id="sym-694884"></a>

## UMVVMBlueprintViewConversionFunction::GenerateUniqueGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 378 · function

```
FName UMVVMBlueprintViewConversionFunction::GenerateUniqueGraphName() const
```

AST · строки 378–384

```
380 Объявляет — TStringBuilder<256> StringBuilder;
381 Операция — StringBuilder << UE::MVVM::Private::DefaultConversionFunctionName.Resolve()
382 Операция — StringBuilder << FGuid::NewDeterministicGuid(GetFullName()).ToString(EGuidFormats::DigitsWithHyphensLower)
383 Возвращает StringBuilder.ToString()
```

<a id="sym-694885"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 386 · function

```
void UMVVMBlueprintViewConversionFunction::CreateWrapperGraphName()
```

AST · строки 386–393

```
388 Вызывает ensure(!GraphName.IsNone())
389 Если (GraphName.IsNone())
391   Записывает в GraphName значение GenerateUniqueGraphName()
```

<a id="sym-694886"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateIntermediateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 395 · function

```
UEdGraph * UMVVMBlueprintViewConversionFunction::GetOrCreateIntermediateWrapperGraph(FKismetCompilerContext & Context)
```

AST · строки 395–429

```
397 Вызывает check(Context.NewClass)
399 Если (CachedWrapperGraph)
401   Возвращает CachedWrapperGraph
404 Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::None)
406   Возвращает nullptr
409 Объявляет — TObjectPtr<UEdGraph>* FoundGraph = !GraphName.IsNone() ? Context.Blueprint->FunctionGraphs.FindByPredicate([GraphName = GetWrapperGraphName()](const UEdGraph* Other) { return Other->GetFName() == GraphName; }) : nullptr;
410 Если (FoundGraph)
412   Объявляет — UBlueprint* NullContext = nullptr;
413   Вызывает SetCachedWrapperGraph(NullContext, *FoundGraph, UE::MVVM::ConversionFunctionHelper::GetWrapperNode(*FoundGraph))
414   Вызывает LoadPinValuesInternal(Context.Blueprint)
417   Вызывает check(CachedWrapperGraph == *FoundGraph)
418   Вызывает Context.Blueprint->FunctionGraphs.RemoveSingle(CachedWrapperGraph)
419   Вызывает CachedWrapperGraph->SetFlags(RF_Transient)
421   Возвращает CachedWrapperGraph
423 Иначе
423   Если (IsValid(Context.Blueprint))
425     Вызывает CreateWrapperGraphName()
426     Возвращает CreateWrapperGraphInternal(Context)
428 Возвращает nullptr
```

<a id="sym-694887"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateIntermediateWrapperGraph::__anon5df926690102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 409 · function

```
UMVVMBlueprintViewConversionFunction::GetOrCreateIntermediateWrapperGraph::__anon5df926690102(const UEdGraph* Other)
```

Лямбда AST · строки 409–409

```
409 Захват лямбды — [GraphName = GetWrapperGraphName()]
409 Возвращает Other->GetFName() == GraphName
```

<a id="sym-694888"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 431 · function

```
UEdGraph * UMVVMBlueprintViewConversionFunction::GetOrCreateWrapperGraph(UBlueprint * Blueprint)
```

AST · строки 431–462

```
433 Вызывает check(Blueprint)
435 Если (CachedWrapperGraph)
437   Возвращает CachedWrapperGraph
440 Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::None)
442   Возвращает nullptr
445 Объявляет — TObjectPtr<UEdGraph>* FoundGraph = Blueprint->FunctionGraphs.FindByPredicate([GraphName = GetWrapperGraphName()](const UEdGraph* Other) { return Other->GetFName() == GraphName; });
446 Если (FoundGraph)
448   Вызывает const_cast<UMVVMBlueprintViewConversionFunction*>(this)->SetCachedWrapperGraph(Blueprint, *FoundGraph, UE::MVVM::ConversionFunctionHelper::GetWrapperNode(*FoundGraph))
449   Вызывает LoadPinValuesInternal(Blueprint)
452   Вызывает check(CachedWrapperGraph == *FoundGraph)
453   Вызывает Blueprint->FunctionGraphs.RemoveSingle(CachedWrapperGraph)
454   Вызывает CachedWrapperGraph->SetFlags(RF_Transient)
456 Иначе
456   Если (IsValid(Blueprint))
458     Вызывает CreateWrapperGraphName()
459     Возвращает CreateWrapperGraphInternal(Blueprint)
461 Возвращает nullptr
```

<a id="sym-694889"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateWrapperGraph::__anon5df926690202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 445 · function

```
UMVVMBlueprintViewConversionFunction::GetOrCreateWrapperGraph::__anon5df926690202(const UEdGraph* Other)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [GraphName = GetWrapperGraphName()]
445 Возвращает Other->GetFName() == GraphName
```

<a id="sym-694890"></a>

## UMVVMBlueprintViewConversionFunction::RecreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 464 · function

```
void UMVVMBlueprintViewConversionFunction::RecreateWrapperGraph(UBlueprint * Blueprint)
```

AST · строки 464–471

```
466 Если (IsValid(Blueprint))
468   Записывает в GraphName значение GenerateUniqueGraphName()
469   Вызывает CreateWrapperGraphInternal(Blueprint)
```

<a id="sym-694891"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 473 · function

```
UEdGraphPin * UMVVMBlueprintViewConversionFunction::GetOrCreateGraphPin(UBlueprint * Blueprint,const FMVVMBlueprintPinId & PinId)
```

AST · строки 473–477

```
475 Вызывает GetOrCreateWrapperGraph(Blueprint)
476 Возвращает CachedWrapperGraph ? UE::MVVM::ConversionFunctionHelper::FindPin(CachedWrapperGraph, PinId.GetNames()) : nullptr
```

<a id="sym-694892"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 479 · function

```
UEdGraph * UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal(FKismetCompilerContext & Context)
```

Возвращает результат CreateWrapperGraphInternal с аргументами Context.Blueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает CreateWrapperGraphInternal(Context.Blueprint)
```

<a id="sym-694893"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 484 · function

```
UEdGraph * UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal(UBlueprint * Blueprint)
```

AST · строки 484–544

```
486 Вызывает check(Blueprint)
488 Объявляет — bool bConst = true;
489 Объявляет — UE::MVVM::ConversionFunctionHelper::FCreateGraphParams Params;
490 Записывает в Params.bIsConst значение bConst
491 Записывает в Params.bTransient значение bWrapperGraphTransient
492 Записывает в Params.bCreateUbergraphPage значение false
494 Объявляет — UE::MVVM::ConversionFunctionHelper::FCreateGraphResult Result;
495 Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
497   Объявляет — const UFunction* Function = ConversionFunction.GetFunction(Blueprint);
498   Вызывает check(Function)
499   Записывает в Result значение UE::MVVM::ConversionFunctionHelper::CreateGraph(Blueprint, GraphName, nullptr, Function, Params)
501 Иначе
501   Если (ConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
503     Объявляет — TSubclassOf<UK2Node> Node = ConversionFunction.GetNode();
504     Вызывает check(Node.Get())
506     Если (IsConversionFunctionAsyncNode())
508       Записывает в Params.bCreateUbergraphPage значение true
509       Объявляет — TValueOrError<UE::MVVM::ConversionFunctionHelper::FCreateGraphResult, FText> SetterGraphResult = UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(Blueprint , GraphName , Node , DestinationPath , Params);
516       Если (!SetterGraphResult.HasError())
518         Записывает в Result значение SetterGraphResult.GetValue()
521     Иначе
523       Записывает в Result значение UE::MVVM::ConversionFunctionHelper::CreateGraph(Blueprint, GraphName, nullptr, Node, Params, [](UK2Node*) {})
527 Объявляет — static FName NAME_Hidden("Hidden");
528 Вызывает UE::MVVM::ConversionFunctionHelper::SetMetaData(Result.NewGraph, NAME_Hidden, FStringView())
530 Записывает в bIsUbergraphPage значение Result.bIsUbergraphPage
533 Если (bIsUbergraphPage)
535   Записывает в LatentEventNodeUUID значение NewObject<UEdGraphNode>(this)
538   Записывает в LatentEventNodeUUID->NodeGuid значение FGuid::NewDeterministicGuid(this->GetPathName(), 1)
541 Вызывает SetCachedWrapperGraph(Blueprint, Result.NewGraph, Result.WrappedNode)
542 Вызывает LoadPinValuesInternal(Blueprint)
543 Возвращает CachedWrapperGraph
```

<a id="sym-694894"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal::__anon5df926690302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 523 · function

```
UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal::__anon5df926690302(UK2Node*)
```

Лямбда AST · строки 523–523

```
523 Захват лямбды — []
523 Пустое тело функции.
```

<a id="sym-694895"></a>

## UMVVMBlueprintViewConversionFunction::RemoveWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 546 · function

```
void UMVVMBlueprintViewConversionFunction::RemoveWrapperGraph(UBlueprint * Blueprint)
```

AST · строки 546–562

```
548 Объявляет — TObjectPtr<UEdGraph>* Result = Blueprint->FunctionGraphs.FindByPredicate([WrapperName = GraphName](const UEdGraph* GraphPtr) { return GraphPtr->GetFName() == WrapperName; });
549 Если (Result)
551   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, Result->Get())
553 Иначе
555   Если (UObject* ExistingObject = StaticFindObject(nullptr, Blueprint, *GraphName.ToString(), EFindObjectFlags::ExactClass))
557     Вызывает UE::MVVM::FunctionGraphHelper::RenameObjectToTransientPackage(ExistingObject)
560 Записывает в bIsUbergraphPage значение false
561 Вызывает SetCachedWrapperGraph(Blueprint, nullptr, nullptr)
```

<a id="sym-694896"></a>

## UMVVMBlueprintViewConversionFunction::RemoveWrapperGraph::__anon5df926690402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 548 · function

```
UMVVMBlueprintViewConversionFunction::RemoveWrapperGraph::__anon5df926690402(const UEdGraph* GraphPtr)
```

Лямбда AST · строки 548–548

```
548 Захват лямбды — [WrapperName = GraphName]
548 Возвращает GraphPtr->GetFName() == WrapperName
```

<a id="sym-694897"></a>

## UMVVMBlueprintViewConversionFunction::SetGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 564 · function

```
void UMVVMBlueprintViewConversionFunction::SetGraphPin(UBlueprint * Blueprint,const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 564–581

```
566 Объявляет — UEdGraphPin* GraphPin = GetOrCreateGraphPin(Blueprint, PinId);
567 Вызывает check(GraphPin)
571 Объявляет — FMVVMBlueprintPin* Pin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
572 Если (!Pin)
574   Записывает в Pin значение &SavedPins.Add_GetRef(FMVVMBlueprintPin::CreateFromPin(Blueprint, GraphPin))
576 Вызывает Pin->SetPath(Path)
578 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
580 Вызывает UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(Blueprint, Path, GraphPin)
```

<a id="sym-694898"></a>

## UMVVMBlueprintViewConversionFunction::SetGraphPin::__anon5df926690502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 571 · function

```
UMVVMBlueprintViewConversionFunction::SetGraphPin::__anon5df926690502(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 571–571

```
571 Захват лямбды — [&PinId]
571 Возвращает PinId == Other.GetId()
```

<a id="sym-694899"></a>

## UMVVMBlueprintViewConversionFunction::IsConversionFunctionAsyncNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 583 · function

```
bool UMVVMBlueprintViewConversionFunction::IsConversionFunctionAsyncNode()
```

AST · строки 583–594

```
585 Если (ConversionFunction.GetType() != EMVVMBlueprintFunctionReferenceType::Node)
587   Возвращает false
590 Объявляет — TSubclassOf<UK2Node> Node = ConversionFunction.GetNode();
591 Вызывает check(Node.Get())
593 Возвращает (UE::MVVM::ConversionFunctionHelper::IsAsyncNode(Node))
```

<a id="sym-694900"></a>

## UMVVMBlueprintViewConversionFunction::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 596 · function

```
void UMVVMBlueprintViewConversionFunction::SavePinValues(UBlueprint * Blueprint)
```

AST · строки 596–606

```
598 Если (!bLoadingPins)
600   Вызывает SavedPins.Empty()
601   Если (CachedWrapperNode)
603     Записывает в SavedPins значение FMVVMBlueprintPin::CreateFromNode(Blueprint, CachedWrapperNode)
```

<a id="sym-694901"></a>

## UMVVMBlueprintViewConversionFunction::UpdatePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 608 · function

```
void UMVVMBlueprintViewConversionFunction::UpdatePinValues(UBlueprint * Blueprint)
```

AST · строки 608–616

```
610 Если (CachedWrapperNode)
612   Объявляет — TArray<FMVVMBlueprintPin> TmpSavedPins = FMVVMBlueprintPin::CreateFromNode(Blueprint, CachedWrapperNode);
613   Вызывает SavedPins.RemoveAll([](const FMVVMBlueprintPin& Pin) { return Pin.GetStatus() != EMVVMBlueprintPinStatus::Orphaned; })
614   Вызывает SavedPins.Append(TmpSavedPins)
```

<a id="sym-694902"></a>

## UMVVMBlueprintViewConversionFunction::UpdatePinValues::__anon5df926690602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 613 · function

```
UMVVMBlueprintViewConversionFunction::UpdatePinValues::__anon5df926690602(const FMVVMBlueprintPin& Pin)
```

Лямбда AST · строки 613–613

```
613 Захват лямбды — []
613 Возвращает Pin.GetStatus() != EMVVMBlueprintPinStatus::Orphaned
```

<a id="sym-694903"></a>

## UMVVMBlueprintViewConversionFunction::HasOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 618 · function

```
bool UMVVMBlueprintViewConversionFunction::HasOrphanedPin() const
```

AST · строки 618–628

```
620 Перебор — for (const FMVVMBlueprintPin& Pin : SavedPins)
622   Если (Pin.GetStatus() == EMVVMBlueprintPinStatus::Orphaned)
624     Возвращает true
627 Возвращает false
```

<a id="sym-694904"></a>

## UMVVMBlueprintViewConversionFunction::LoadPinValuesInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 630 · function

```
void UMVVMBlueprintViewConversionFunction::LoadPinValuesInternal(UBlueprint * Blueprint)
```

AST · строки 630–638

```
632 Объявляет — TGuardValue<bool> Tmp (bLoadingPins, true);
633 Если (CachedWrapperNode)
635   Объявляет — TArray<FMVVMBlueprintPin> MissingPins = FMVVMBlueprintPin::CopyAndReturnMissingPins(Blueprint, CachedWrapperNode, SavedPins);
636   Вызывает SavedPins.Append(MissingPins)
```

<a id="sym-694905"></a>

## UMVVMBlueprintViewConversionFunction::HandleGraphChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 640 · function

```
void UMVVMBlueprintViewConversionFunction::HandleGraphChanged(const FEdGraphEditAction & EditAction,TWeakObjectPtr<UBlueprint> WeakBlueprint)
```

AST · строки 640–666

```
642 Объявляет — UBlueprint* Blueprint = WeakBlueprint.Get();
643 Если (Blueprint && EditAction.Graph == CachedWrapperGraph && CachedWrapperGraph)
645   Если (CachedWrapperNode && EditAction.Nodes.Contains(CachedWrapperNode))
647     Если (EditAction.Action == EEdGraphActionType::GRAPHACTION_RemoveNode)
649       Записывает в CachedWrapperNode значение UE::MVVM::ConversionFunctionHelper::GetWrapperNode(CachedWrapperGraph)
650       Вызывает SavePinValues(Blueprint)
651       Вызывает OnWrapperGraphModified.Broadcast()
653     Иначе
653       Если (EditAction.Action == EEdGraphActionType::GRAPHACTION_EditNode)
655         Вызывает SavePinValues(Blueprint)
656         Вызывает OnWrapperGraphModified.Broadcast()
659   Иначе
659     Если (CachedWrapperNode == nullptr && EditAction.Action == EEdGraphActionType::GRAPHACTION_AddNode)
661       Записывает в CachedWrapperNode значение UE::MVVM::ConversionFunctionHelper::GetWrapperNode(CachedWrapperGraph)
662       Вызывает SavePinValues(Blueprint)
663       Вызывает OnWrapperGraphModified.Broadcast()
```

<a id="sym-694906"></a>

## UMVVMBlueprintViewConversionFunction::HandleUserDefinedPinRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 668 · function

```
void UMVVMBlueprintViewConversionFunction::HandleUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName,TWeakObjectPtr<UBlueprint> WeakBlueprint)
```

AST · строки 668–676

```
670 Объявляет — UBlueprint* Blueprint = WeakBlueprint.Get();
671 Если (Blueprint && InNode == CachedWrapperNode)
673   Вызывает SavePinValues(Blueprint)
674   Вызывает OnWrapperGraphModified.Broadcast()
```

<a id="sym-694907"></a>

## UMVVMBlueprintViewConversionFunction::PostLoad

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewConversionFunction.cpp, строка 678 · function

```
void UMVVMBlueprintViewConversionFunction::PostLoad()
```

AST · строки 678–692

```
680 Вызывает Super::PostLoad()
682 Если (FunctionNode_DEPRECATED.Get())
684   Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference(FunctionNode_DEPRECATED.Get())
685   Записывает в FunctionNode_DEPRECATED значение TSubclassOf<UK2Node>()
687 Иначе
687   Если (!FunctionReference_DEPRECATED.GetMemberName().IsNone())
689     Записывает в ConversionFunction значение FMVVMBlueprintFunctionReference(FunctionReference_DEPRECATED)
690     Записывает в FunctionReference_DEPRECATED значение FMemberReference()
```

<a id="sym-694908"></a>

## UMVVMBlueprintViewEvent::SetEventPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 30 · function

```
void UMVVMBlueprintViewEvent::SetEventPath(FMVVMBlueprintPropertyPath InEventPath)
```

AST · строки 30–54

```
32 Если (InEventPath == EventPath)
34   Завершает вызов без значения
37 Вызывает UpdatePinValues()
38 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
40 Записывает в EventPath значение MoveTemp(InEventPath)
41 Записывает в GraphName значение FName()
43 Если (EventPath.IsValid())
45   Объявляет — TStringBuilder<256> StringBuilder;
46   Операция — StringBuilder << TEXT("__")
47   Операция — StringBuilder << FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
48   Записывает в GraphName значение StringBuilder.ToString()
51 Записывает в bNeedsToRegenerateChildren значение true
53 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694909"></a>

## UMVVMBlueprintViewEvent::SetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 56 · function

```
void UMVVMBlueprintViewEvent::SetDestinationPath(FMVVMBlueprintPropertyPath InDestinationPath)
```

AST · строки 56–71

```
58 Если (InDestinationPath == DestinationPath)
60   Завершает вызов без значения
63 Вызывает RemoveWrapperGraph(RemoveConversionFunctionCurrentValues)
65 Записывает в DestinationPath значение MoveTemp(InDestinationPath)
67 Записывает в bNeedsToRegenerateChildren значение true
69 Вызывает CreateWrapperGraphInternal()
70 Вызывает SavePinValues()
```

<a id="sym-694910"></a>

## UMVVMBlueprintViewEvent::SetCachedWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 73 · function

```
void UMVVMBlueprintViewEvent::SetCachedWrapperGraphInternal(UEdGraph * Graph,UK2Node * Node,UMVVMK2Node_AreSourcesValidForEvent * SourceNode)
```

AST · строки 73–99

```
75 Если (CachedWrapperNode && OnUserDefinedPinRenamedHandle.IsValid())
77   Вызывает CachedWrapperNode->OnUserDefinedPinRenamed().Remove(OnUserDefinedPinRenamedHandle)
79 Если (CachedWrapperGraph && OnGraphChangedHandle.IsValid())
81   Вызывает CachedWrapperGraph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
84 Записывает в CachedWrapperGraph значение Graph
85 Записывает в CachedWrapperNode значение Node
86 Записывает в CachedSourceValidNode значение SourceNode
87 Вызывает OnGraphChangedHandle.Reset()
88 Вызывает OnUserDefinedPinRenamedHandle.Reset()
90 Если (CachedWrapperGraph)
92   Записывает в OnGraphChangedHandle значение CachedWrapperGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UMVVMBlueprintViewEvent::HandleGraphChanged))
94 Если (CachedWrapperNode)
96   Записывает в OnUserDefinedPinRenamedHandle значение CachedWrapperNode->OnUserDefinedPinRenamed().AddUObject(this, &UMVVMBlueprintViewEvent::HandleUserDefinedPinRenamed)
98 Вызывает UpdateEventKeyInternal()
```

<a id="sym-694911"></a>

## UMVVMBlueprintViewEvent::GetOrCreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 101 · function

```
UEdGraph * UMVVMBlueprintViewEvent::GetOrCreateWrapperGraph()
```

AST · строки 101–110

```
103 Если (CachedWrapperGraph)
105   Возвращает CachedWrapperGraph
108 Вызывает CreateWrapperGraphInternal()
109 Возвращает CachedWrapperGraph
```

<a id="sym-694912"></a>

## UMVVMBlueprintViewEvent::RecreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 112 · function

```
void UMVVMBlueprintViewEvent::RecreateWrapperGraph()
```

AST · строки 112–126

```
114 Записывает в GraphName значение FName()
116 Вызывает RemoveWrapperGraph(LeaveConversionFunctionCurrentValues)
118 Объявляет — TStringBuilder<256> StringBuilder;
119 Операция — StringBuilder << TEXT("__")
120 Операция — StringBuilder << FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
121 Записывает в GraphName значение StringBuilder.ToString()
123 Записывает в bNeedsToRegenerateChildren значение true
125 Вызывает CreateWrapperGraphInternal()
```

<a id="sym-694913"></a>

## UMVVMBlueprintViewEvent::RemoveWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 128 · function

```
void UMVVMBlueprintViewEvent::RemoveWrapperGraph(ERemoveWrapperGraphParam ActionForCurrentValues)
```

AST · строки 128–141

```
130 Если (CachedWrapperGraph)
132   Вызывает FBlueprintEditorUtils::RemoveGraph(GetWidgetBlueprintInternal(), CachedWrapperGraph)
133   Вызывает SetCachedWrapperGraphInternal(nullptr, nullptr, nullptr)
136 Вызывает Messages.Empty()
137 Если (ActionForCurrentValues == RemoveConversionFunctionCurrentValues)
139   Вызывает SavedPins.Empty()
```

<a id="sym-694914"></a>

## UMVVMBlueprintViewEvent::GetOrCreateGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 143 · function

```
UEdGraphPin * UMVVMBlueprintViewEvent::GetOrCreateGraphPin(const FMVVMBlueprintPinId & PinId)
```

AST · строки 143–147

```
145 Вызывает GetOrCreateWrapperGraph()
146 Возвращает CachedWrapperGraph ? UE::MVVM::ConversionFunctionHelper::FindPin(CachedWrapperGraph, PinId.GetNames()) : nullptr
```

<a id="sym-694915"></a>

## UMVVMBlueprintViewEvent::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 149 · function

```
void UMVVMBlueprintViewEvent::SavePinValues()
```

AST · строки 149–160

```
151 Если (!bLoadingPins)
153   Вызывает SavedPins.Empty()
154   Если (CachedWrapperNode)
156     Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintInternal();
157     Записывает в SavedPins значение FMVVMBlueprintPin::CreateFromNode(Blueprint, CachedWrapperNode)
```

<a id="sym-694916"></a>

## UMVVMBlueprintViewEvent::UpdatePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 162 · function

```
void UMVVMBlueprintViewEvent::UpdatePinValues()
```

AST · строки 162–171

```
164 Если (CachedWrapperNode)
166   Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintInternal();
167   Объявляет — TArray<FMVVMBlueprintPin> TmpSavedPins = FMVVMBlueprintPin::CreateFromNode(Blueprint, CachedWrapperNode);
168   Вызывает SavedPins.RemoveAll([](const FMVVMBlueprintPin& Pin){ return Pin.GetStatus() != EMVVMBlueprintPinStatus::Orphaned; })
169   Вызывает SavedPins.Append(TmpSavedPins)
```

<a id="sym-694917"></a>

## UMVVMBlueprintViewEvent::UpdatePinValues::__anonddb02adf0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 168 · function

```
UMVVMBlueprintViewEvent::UpdatePinValues::__anonddb02adf0102(const FMVVMBlueprintPin& Pin)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — []
168 Возвращает Pin.GetStatus() != EMVVMBlueprintPinStatus::Orphaned
```

<a id="sym-694918"></a>

## UMVVMBlueprintViewEvent::HasOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 173 · function

```
bool UMVVMBlueprintViewEvent::HasOrphanedPin() const
```

AST · строки 173–183

```
175 Перебор — for (const FMVVMBlueprintPin& Pin : SavedPins)
177   Если (Pin.GetStatus() == EMVVMBlueprintPinStatus::Orphaned)
179     Возвращает true
182 Возвращает false
```

<a id="sym-694919"></a>

## UMVVMBlueprintViewEvent::UpdateEventKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 185 · function

```
void UMVVMBlueprintViewEvent::UpdateEventKey(FMVVMViewClass_EventKey InEventKey)
```

AST · строки 185–192

```
187 Если (EventKey != InEventKey)
189   Записывает в EventKey значение InEventKey
190   Вызывает UpdateEventKeyInternal()
```

<a id="sym-694920"></a>

## UMVVMBlueprintViewEvent::UpdateEventKeyInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 194 · function

```
void UMVVMBlueprintViewEvent::UpdateEventKeyInternal()
```

AST · строки 194–200

```
196 Если (CachedSourceValidNode)
198   Записывает в CachedSourceValidNode->EventKey значение EventKey
```

<a id="sym-694921"></a>

## UMVVMBlueprintViewEvent::GetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 202 · function

```
FMVVMBlueprintPropertyPath UMVVMBlueprintViewEvent::GetPinPath(const FMVVMBlueprintPinId & PinId) const
```

AST · строки 202–206

```
204 Объявляет — const FMVVMBlueprintPin* ViewPin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
205 Возвращает ViewPin ? ViewPin->GetPath() : FMVVMBlueprintPropertyPath()
```

<a id="sym-694922"></a>

## UMVVMBlueprintViewEvent::GetPinPath::__anonddb02adf0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 204 · function

```
UMVVMBlueprintViewEvent::GetPinPath::__anonddb02adf0202(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — [&PinId]
204 Возвращает PinId == Other.GetId()
```

<a id="sym-694923"></a>

## UMVVMBlueprintViewEvent::SetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 208 · function

```
void UMVVMBlueprintViewEvent::SetPinPath(const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 208–230

```
210 Объявляет — UEdGraphPin* GraphPin = GetOrCreateGraphPin(PinId);
212 Если (GraphPin)
214   Объявляет — UBlueprint* Blueprint = GetWidgetBlueprintInternal();
216   Объявляет — FMVVMBlueprintPin* ViewPin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
217   Если (!ViewPin)
219     Записывает в ViewPin значение &SavedPins.Add_GetRef(FMVVMBlueprintPin::CreateFromPin(Blueprint, GraphPin))
223   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
225   Вызывает UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(Blueprint, Path, GraphPin)
228   Вызывает ViewPin->SetPath(UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin(Blueprint, GraphPin, false))
```

<a id="sym-694924"></a>

## UMVVMBlueprintViewEvent::SetPinPath::__anonddb02adf0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 216 · function

```
UMVVMBlueprintViewEvent::SetPinPath::__anonddb02adf0302(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [&PinId]
216 Возвращает PinId == Other.GetId()
```

<a id="sym-694925"></a>

## UMVVMBlueprintViewEvent::SetPinPathNoGraphGeneration

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 232 · function

```
void UMVVMBlueprintViewEvent::SetPinPathNoGraphGeneration(const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 232–243

```
234 Объявляет — FMVVMBlueprintPin* ViewPin = SavedPins.FindByPredicate([&PinId](const FMVVMBlueprintPin& Other) { return PinId == Other.GetId(); });
235 Если (!ViewPin)
237   Записывает в ViewPin значение &SavedPins.Emplace_GetRef(PinId)
238   Вызывает ViewPin->SetPath(Path)
242 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetWidgetBlueprintInternal())
```

<a id="sym-694926"></a>

## UMVVMBlueprintViewEvent::SetPinPathNoGraphGeneration::__anonddb02adf0402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 234 · function

```
UMVVMBlueprintViewEvent::SetPinPathNoGraphGeneration::__anonddb02adf0402(const FMVVMBlueprintPin& Other)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [&PinId]
234 Возвращает PinId == Other.GetId()
```

<a id="sym-694927"></a>

## UMVVMBlueprintViewEvent::GetWidgetBlueprintInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 245 · function

```
UWidgetBlueprint * UMVVMBlueprintViewEvent::GetWidgetBlueprintInternal() const
```

AST · строки 245–248

```
247 Возвращает GetOuterUMVVMBlueprintView()->GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint()
```

<a id="sym-694928"></a>

## UMVVMBlueprintViewEvent::Supports

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 250 · function

```
bool UMVVMBlueprintViewEvent::Supports(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath)
```

AST · строки 250–253

```
252 Возвращает GetDefault<UMVVMDeveloperProjectSettings>()->bAllowBindingEvent && GetEventSignature(WidgetBlueprint, PropertyPath) != nullptr
```

<a id="sym-694929"></a>

## UMVVMBlueprintViewEvent::GetEventSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 255 · function

```
const UFunction * UMVVMBlueprintViewEvent::GetEventSignature() const
```

AST · строки 255–258

```
257 Возвращает GetEventSignature(GetWidgetBlueprintInternal(), EventPath)
```

<a id="sym-694930"></a>

## UMVVMBlueprintViewEvent::GetEventSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 260 · function

```
const UFunction * UMVVMBlueprintViewEvent::GetEventSignature(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath)
```

AST · строки 260–275

```
262 Если (PropertyPath.IsValid() && PropertyPath.GetFieldPaths().Num() > 0)
264   Объявляет — const FMVVMBlueprintFieldPath& LastPath = PropertyPath.GetFieldPaths().Last();
265   Объявляет — UE::MVVM::FMVVMConstFieldVariant LastField = LastPath.GetField(WidgetBlueprint->SkeletonGeneratedClass);
266   Если (LastField.IsProperty())
268     Если (const FMulticastDelegateProperty* Property = CastField<FMulticastDelegateProperty>(LastField.GetProperty()))
270       Возвращает Property->SignatureFunction.Get()
274 Возвращает nullptr
```

<a id="sym-694931"></a>

## UMVVMBlueprintViewEvent::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 277 · function

```
UEdGraph * UMVVMBlueprintViewEvent::CreateWrapperGraphInternal()
```

AST · строки 277–313

```
279 Если (GraphName.IsNone() || !DestinationPath.IsValid() || !EventPath.IsValid())
281   Возвращает nullptr
284 Объявляет — const UFunction* DelegateSignature = GetEventSignature();
285 Если (DelegateSignature == nullptr)
287   Возвращает nullptr
290 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprintInternal();
291 Объявляет — UE::MVVM::ConversionFunctionHelper::FCreateGraphParams Params;
292 Записывает в Params.bIsConst значение false
293 Записывает в Params.bTransient значение true
294 Записывает в Params.bIsForEvent значение true
296 Объявляет — TValueOrError<UE::MVVM::ConversionFunctionHelper::FCreateGraphResult, FText> CreateSetterGraphResult = UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(WidgetBlueprint, GraphName, DelegateSignature, DestinationPath, Params);
297 Если (CreateSetterGraphResult.HasError())
299   Вызывает SetCachedWrapperGraphInternal(nullptr, nullptr, nullptr)
300   Возвращает nullptr
302 Иначе
304   Объявляет — static FName NAME_Hidden("Hidden");
305   Вызывает UE::MVVM::ConversionFunctionHelper::SetMetaData(CreateSetterGraphResult.GetValue().NewGraph, NAME_Hidden, FStringView())
307   Объявляет — UMVVMK2Node_AreSourcesValidForEvent* BranchNode = Cast<UMVVMK2Node_AreSourcesValidForEvent>(UE::MVVM::ConversionFunctionHelper::InsertEarlyExitBranchNode(CreateSetterGraphResult.GetValue().NewGraph, UMVVMK2Node_AreSourcesValidForEvent::StaticClass()));
308   Вызывает SetCachedWrapperGraphInternal(CreateSetterGraphResult.GetValue().NewGraph, CreateSetterGraphResult.GetValue().WrappedNode, BranchNode)
309   Вызывает LoadPinValuesInternal()
312 Возвращает CachedWrapperGraph
```

<a id="sym-694932"></a>

## UMVVMBlueprintViewEvent::LoadPinValuesInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 315 · function

```
void UMVVMBlueprintViewEvent::LoadPinValuesInternal()
```

AST · строки 315–323

```
317 Объявляет — TGuardValue<bool> Tmp(bLoadingPins, true);
318 Если (CachedWrapperNode)
320   Объявляет — TArray<FMVVMBlueprintPin> MissingPins = FMVVMBlueprintPin::CopyAndReturnMissingPins(GetWidgetBlueprintInternal(), CachedWrapperNode, SavedPins);
321   Вызывает SavedPins.Append(MissingPins)
```

<a id="sym-694933"></a>

## UMVVMBlueprintViewEvent::GetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 325 · function

```
TArray<FText> UMVVMBlueprintViewEvent::GetCompilationMessages(EMessageType InMessageType) const
```

AST · строки 325–337

```
327 Объявляет — TArray<FText> Result;
328 Вызывает Result.Reset(Messages.Num())
329 Перебор — for (const FMessage& Msg : Messages)
331   Если (Msg.MessageType == InMessageType)
333     Вызывает Result.Add(Msg.MessageText)
336 Возвращает Result
```

<a id="sym-694934"></a>

## UMVVMBlueprintViewEvent::HasCompilationMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 339 · function

```
bool UMVVMBlueprintViewEvent::HasCompilationMessage(EMessageType InMessageType) const
```

AST · строки 339–345

```
341 Возвращает Messages.ContainsByPredicate([InMessageType](const FMessage& Other) { return Other.MessageType == InMessageType; })
```

<a id="sym-694935"></a>

## UMVVMBlueprintViewEvent::HasCompilationMessage::__anonddb02adf0502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 342 · function

```
UMVVMBlueprintViewEvent::HasCompilationMessage::__anonddb02adf0502(const FMessage& Other)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [InMessageType]
343 Возвращает Other.MessageType == InMessageType
```

<a id="sym-694936"></a>

## UMVVMBlueprintViewEvent::AddCompilationToBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 347 · function

```
void UMVVMBlueprintViewEvent::AddCompilationToBinding(FMessage MessageToAdd) const
```

AST · строки 347–350

```
349 Вызывает Messages.Add(MoveTemp(MessageToAdd))
```

<a id="sym-694937"></a>

## UMVVMBlueprintViewEvent::ResetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 352 · function

```
void UMVVMBlueprintViewEvent::ResetCompilationMessages()
```

Передаёт управление Messages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает Messages.Reset()
```

<a id="sym-694938"></a>

## UMVVMBlueprintViewEvent::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 357 · function

```
FText UMVVMBlueprintViewEvent::GetDisplayName(bool bUseDisplayName) const
```

AST · строки 357–373

```
359 Объявляет — TArray<FText> JoinArgs;
360 Перебор — for (const FMVVMBlueprintPin& Pin : GetPins())
362   Если (Pin.UsedPathAsValue())
364     Вызывает JoinArgs.Add(Pin.GetPath().ToText(GetWidgetBlueprintInternal(), bUseDisplayName))
368 Возвращает FText::Format(LOCTEXT("BlueprintViewEventDisplayNameFormat", "{0} => {1}({2})") , EventPath.ToText(GetWidgetBlueprintInternal(), bUseDisplayName) , DestinationPath.ToText(GetWidgetBlueprintInternal(), bUseDisplayName) , FText::Join(LOCTEXT("PathDelimiter", ", "), JoinArgs) )
```

<a id="sym-694939"></a>

## UMVVMBlueprintViewEvent::GetSearchableString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 375 · function

```
FString UMVVMBlueprintViewEvent::GetSearchableString() const
```

AST · строки 375–397

```
377 Объявляет — TStringBuilder<256> Builder;
378 Операция — Builder << EventPath.ToString(GetWidgetBlueprintInternal(), true, true)
379 Операция — Builder << TEXT(' ')
380 Операция — Builder << DestinationPath.ToString(GetWidgetBlueprintInternal(), true, true)
381 Операция — Builder << TEXT('(')
382 Объявляет — bool bFirst = true;
383 Перебор — for (const FMVVMBlueprintPin& Pin : GetPins())
385   Если (!bFirst)
387     Операция — Builder << TEXT(", ")
389   Если (Pin.UsedPathAsValue())
391     Операция — Builder << Pin.GetPath().ToString(GetWidgetBlueprintInternal(), true, true)
393   Записывает в bFirst значение false
395 Операция — Builder << TEXT(')')
396 Возвращает Builder.ToString()
```

<a id="sym-694940"></a>

## UMVVMBlueprintViewEvent::HandleGraphChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 399 · function

```
void UMVVMBlueprintViewEvent::HandleGraphChanged(const FEdGraphEditAction & EditAction)
```

AST · строки 399–424

```
401 Если (EditAction.Graph == CachedWrapperGraph && CachedWrapperGraph)
403   Если (CachedWrapperNode && EditAction.Nodes.Contains(CachedWrapperNode))
405     Если (EditAction.Action == EEdGraphActionType::GRAPHACTION_RemoveNode)
407       Записывает в CachedWrapperNode значение UE::MVVM::ConversionFunctionHelper::GetWrapperNode(CachedWrapperGraph)
408       Вызывает SavePinValues()
409       Вызывает OnWrapperGraphModified.Broadcast()
411     Иначе
411       Если (EditAction.Action == EEdGraphActionType::GRAPHACTION_EditNode)
413         Вызывает SavePinValues()
414         Вызывает OnWrapperGraphModified.Broadcast()
417   Иначе
417     Если (CachedWrapperNode == nullptr && EditAction.Action == EEdGraphActionType::GRAPHACTION_AddNode)
419       Записывает в CachedWrapperNode значение UE::MVVM::ConversionFunctionHelper::GetWrapperNode(CachedWrapperGraph)
420       Вызывает SavePinValues()
421       Вызывает OnWrapperGraphModified.Broadcast()
```

<a id="sym-694941"></a>

## UMVVMBlueprintViewEvent::HandleUserDefinedPinRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 426 · function

```
void UMVVMBlueprintViewEvent::HandleUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName)
```

AST · строки 426–433

```
428 Если (InNode == CachedWrapperNode)
430   Вызывает SavePinValues()
431   Вызывает OnWrapperGraphModified.Broadcast()
```

<a id="sym-694942"></a>

## UMVVMBlueprintViewEvent::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewEvent.cpp, строка 435 · function

```
void UMVVMBlueprintViewEvent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

AST · строки 435–444

```
437 Вызывает Super::PostEditChangeChainProperty(PropertyChainEvent)
438 Если (bNeedsToRegenerateChildren)
440   Вызывает GetOuterUMVVMBlueprintView()->OnEventParametersRegenerate.Broadcast(this)
441   Записывает в bNeedsToRegenerateChildren значение false
443 Вызывает GetOuterUMVVMBlueprintView()->OnEventsUpdated.Broadcast()
```

<a id="sym-694943"></a>

## FMVVMBlueprintViewModelContext::FMVVMBlueprintViewModelContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 10 · function

```
FMVVMBlueprintViewModelContext::FMVVMBlueprintViewModelContext(const UClass * InClass,FName InViewModelName)
```

AST с фрагментами · строки 10–26

```
12 Если (InClass && InClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
14   Ветка препроцессора — #if WITH_EDITOR
15     Объявляет — TArray<EMVVMBlueprintViewModelContextCreationType> CreationTypes = UE::MVVM::GetAllowedContextCreationType(InClass);
16     Если (CreationTypes.Num() > 0)
16       Операция — 
19   Записывает в CreationType значение CreationTypes[0]
20   Записывает в ViewModelContextId значение FGuid::NewGuid()
21   Записывает в NotifyFieldValueClass значение const_cast<UClass*>(InClass)
22   Записывает в ViewModelName значение InViewModelName
23   Записывает в bExposeInstanceInEditor значение GetDefault<UMVVMDeveloperProjectSettings>()->bExposeViewModelInstanceInEditor
```

<a id="sym-694944"></a>

## FMVVMBlueprintViewModelContext::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 29 · function

```
FText FMVVMBlueprintViewModelContext::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами ViewModelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FText::FromName(ViewModelName)
```

<a id="sym-694945"></a>

## FMVVMBlueprintViewModelContext::CreateDefaultResolver

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 35 · function

```
TObjectPtr<UMVVMViewModelContextResolver> FMVVMBlueprintViewModelContext::CreateDefaultResolver(UObject * Outer) const
```

AST · строки 35–54

```
37 Объявляет — TObjectPtr<UMVVMViewModelContextResolver> DefaultResolver;
39 Если (CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver)
41   Если (const UClass* DefaultClass = GetDefault<UMVVMDeveloperProjectSettings>()->DefaultResolverValue.LoadSynchronous())
43     Если (UMVVMViewModelContextResolver* DefaultResolverClass = Cast<UMVVMViewModelContextResolver>(DefaultClass->GetDefaultObject()))
45       Если (DefaultResolverClass->DoesSupportViewModelClass(GetViewModelClass()))
47         Записывает в DefaultResolver значение NewObject<UMVVMViewModelContextResolver>(Outer, DefaultClass, NAME_None, RF_Public)
53 Возвращает DefaultResolver
```

<a id="sym-694946"></a>

## UE::MVVM::Private::GenerateAllowedList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 72 · function

```
void UE::MVVM::Private::GenerateAllowedList(const UClass * Class,TArray<FString> & AllowedStrings,TArray<FString> & DisallowedStrings)
```

AST · строки 72–88

```
74 Если (AllowedStrings.Num() == 0 && Class->HasMetaData(NAME_MVVMAllowedContextCreationType))
76   Вызывает Class->GetMetaData(NAME_MVVMAllowedContextCreationType).ParseIntoArray(AllowedStrings, TEXT("|"))
78 Если (DisallowedStrings.Num() == 0 && Class->HasMetaData(NAME_MVVMDisallowedContextCreationType))
80   Вызывает Class->GetMetaData(NAME_MVVMDisallowedContextCreationType).ParseIntoArray(DisallowedStrings, TEXT("|"))
83 Объявляет — UClass* ParentClass = Class->GetSuperClass();
84 Если (ParentClass && AllowedStrings.Num() == 0 && DisallowedStrings.Num() == 0)
86   Вызывает GenerateAllowedList(ParentClass, AllowedStrings, DisallowedStrings)
```

<a id="sym-694947"></a>

## UE::MVVM::Private::GenerateAllowedList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 90 · function

```
TArray<EMVVMBlueprintViewModelContextCreationType> UE::MVVM::Private::GenerateAllowedList(const UClass * Class)
```

AST · строки 90–184

```
92 Объявляет — const UEnum* EnumCreationType = StaticEnum<EMVVMBlueprintViewModelContextCreationType>();
93 Объявляет — TArray<FString> AllowedStrings;
94 Объявляет — TArray<FString> DisallowedStrings;
95 Вызывает GenerateAllowedList(Class, AllowedStrings, DisallowedStrings)
97 Если (AllowedStrings.Num() != 0)
99   Перебор — for (FString& Trim : AllowedStrings)
101     Вызывает Trim.TrimStartAndEndInline()
103   Вызывает AllowedStrings.RemoveSwap(FString())
105 Если (DisallowedStrings.Num() != 0)
107   Перебор — for (FString& Trim : DisallowedStrings)
109     Вызывает Trim.TrimStartAndEndInline()
111   Вызывает DisallowedStrings.RemoveSwap(FString())
114 Объявляет — TArray<EMVVMBlueprintViewModelContextCreationType, TInlineAllocator<8>> FullList;
115 Вызывает ensure(EnumCreationType->NumEnums() < 8)
116 Цикл — for (int32 Index = 0; Index < EnumCreationType->NumEnums() - 1; ++Index)
118   Объявляет — EMVVMBlueprintViewModelContextCreationType CreationType = static_cast<EMVVMBlueprintViewModelContextCreationType>(EnumCreationType->GetValueByIndex(Index));
120   Объявляет — const bool bIsHidden = EnumCreationType->HasMetaData(TEXT("Hidden"), Index);
121   Объявляет — const bool bAllowed = GetDefault<UMVVMDeveloperProjectSettings>()->IsContextCreationTypeAllowed(CreationType);
123   Если (!bIsHidden && bAllowed)
125     Вызывает FullList.Add(CreationType)
129 Объявляет — TArray<EMVVMBlueprintViewModelContextCreationType> Result;
130 Вызывает Result.Reserve(EnumCreationType->NumEnums())
131 Если (AllowedStrings.Num() != 0 || DisallowedStrings.Num() != 0)
133   Объявляет — auto RunAllowed = [&Result, &AllowedStrings, &FullList, EnumCreationType]() { for (const FString& Allowed : AllowedStrings) { if (Allowed == TEXT("all")) { Result = FullList; break; } int32 FoundIndex = EnumCreationType->GetIndexByName(*Allowed); if (ensure(FoundIndex != INDEX_NONE)) { Result.AddUnique(static_cast<EMVVMBlueprintViewModelContextCreationType>(EnumCreationType->GetValueByIndex(FoundIndex))); } } };
150   Объявляет — auto RunDisallowed = [&Result, &DisallowedStrings, EnumCreationType]() { for (const FString& Disallowed : DisallowedStrings) { int32 FoundIndex = EnumCreationType->GetIndexByName(*Disallowed); if (ensure(FoundIndex != INDEX_NONE)) { Result.RemoveSingleSwap(static_cast<EMVVMBlueprintViewModelContextCreationType>(EnumCreationType->GetValueByIndex(FoundIndex))); } } };
162   Если (AllowedStrings.Num() != 0 && DisallowedStrings.Num() == 0)
164     Вызывает RunAllowed()
166   Иначе
166     Если (AllowedStrings.Num() == 0 && DisallowedStrings.Num() != 0)
168       Записывает в Result значение FullList
169       Вызывает RunDisallowed()
171     Иначе
173       Вызывает ensureMsgf(false, TEXT("Disallowed and Allowed list found for class '%s'. Only provide one of the options."), *Class->GetFullName())
174       Вызывает RunAllowed()
175       Вызывает RunDisallowed()
178 Иначе
180   Записывает в Result значение FullList
183 Возвращает Result
```

<a id="sym-694948"></a>

## UE::MVVM::Private::GenerateAllowedList::__anonf79337730102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 134 · function

```
UE::MVVM::Private::GenerateAllowedList::__anonf79337730102()
```

Лямбда AST · строки 134–149

```
133 Захват лямбды — [&Result, &AllowedStrings, &FullList, EnumCreationType]
135 Перебор — for (const FString& Allowed : AllowedStrings)
137   Если (Allowed == TEXT("all"))
139     Записывает в Result значение FullList
140     Выходит из ближайшего цикла или switch — break;
143   Объявляет — int32 FoundIndex = EnumCreationType->GetIndexByName(*Allowed);
144   Если (ensure(FoundIndex != INDEX_NONE))
146     Вызывает Result.AddUnique(static_cast<EMVVMBlueprintViewModelContextCreationType>(EnumCreationType->GetValueByIndex(FoundIndex)))
```

<a id="sym-694949"></a>

## UE::MVVM::Private::GenerateAllowedList::__anonf79337730202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 151 · function

```
UE::MVVM::Private::GenerateAllowedList::__anonf79337730202()
```

Лямбда AST · строки 151–160

```
150 Захват лямбды — [&Result, &DisallowedStrings, EnumCreationType]
152 Перебор — for (const FString& Disallowed : DisallowedStrings)
154   Объявляет — int32 FoundIndex = EnumCreationType->GetIndexByName(*Disallowed);
155   Если (ensure(FoundIndex != INDEX_NONE))
157     Вызывает Result.RemoveSingleSwap(static_cast<EMVVMBlueprintViewModelContextCreationType>(EnumCreationType->GetValueByIndex(FoundIndex)))
```

<a id="sym-694950"></a>

## UE::MVVM::GetAllowedContextCreationType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMBlueprintViewModelContext.cpp, строка 187 · function

```
TArray<EMVVMBlueprintViewModelContextCreationType> UE::MVVM::GetAllowedContextCreationType(const UClass * Class)
```

Возвращает результат Private::GenerateAllowedList с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Private::GenerateAllowedList(Class)
```

<a id="sym-694951"></a>

## UMVVMConversionFunctionGraphSchema::TryCreateConnection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 15 · function

```
bool UMVVMConversionFunctionGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

AST · строки 15–38

```
17 Объявляет — bool bResult = Super::TryCreateConnection(A, B);
19 Если (bResult && !A->LinkedTo.Contains(B))
22   Если (A->LinkedTo.Num() == 1)
24     Если (UEdGraphNode* AutogeneratedNode = A->LinkedTo[0]->GetOwningNode())
26       Перебор — for (UEdGraphPin* AutogeneratedPin : AutogeneratedNode->Pins)
28         Если (AutogeneratedPin->LinkedTo.Contains(B))
30           Вызывает UE::MVVM::ConversionFunctionHelper::MarkNodeAsAutoPromote(AutogeneratedNode)
31           Выходит из ближайшего цикла или switch — break;
37 Возвращает bResult
```

<a id="sym-694952"></a>

## UMVVMConversionFunctionGraphSchema::CanCreateConnection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 40 · function

```
const FPinConnectionResponse UMVVMConversionFunctionGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 40–52

```
42 Вызывает check(PinA)
43 Вызывает check(PinB)
44 Если (PinA->PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject && PinB->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
46   Объявляет — FPinConnectionResponse Response(CONNECT_RESPONSE_DISALLOW, FString::Printf(TEXT("Conversion disallowed from %s to %s"), *UEdGraphSchema_K2::PC_SoftObject.ToString(), *UEdGraphSchema_K2::PC_Object.ToString()));
47   Вызывает Response.SetFatal()
48   Возвращает Response
51 Возвращает Super::CanCreateConnection(PinA, PinB)
```

<a id="sym-694953"></a>

## UMVVMAsyncConversionFunctionGraphSchema::CreateAutomaticConversionNodeAndConnections

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 54 · function

```
bool UMVVMAsyncConversionFunctionGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 54–114

```
57 Объявляет — UEdGraphPin* InputPin = nullptr;
58 Объявляет — UEdGraphPin* OutputPin = nullptr;
59 Если (!CategorizePinsByDirection(PinA, PinB, /*out*/ InputPin, /*out*/ OutputPin))
61   Возвращает false
64 Вызывает check(InputPin)
65 Вызывает check(OutputPin)
67 Объявляет — UK2Node* TemplateConversionNode = nullptr;
69 Если (TOptional<FFindSpecializedConversionNodeResults> ConversionResult = FindSpecializedConversionNode(OutputPin->PinType, *InputPin, true))
71   Записывает в TemplateConversionNode значение ConversionResult->TargetNode
75 Если (TemplateConversionNode != nullptr && TemplateConversionNode->IsA(UK2Node_DynamicCast::StaticClass()))
77   Если (UK2Node_DynamicCast* DynamicCastNode = Cast<UK2Node_DynamicCast>(TemplateConversionNode))
79     Если (UK2Node* InputPinNode = Cast<UK2Node>(InputPin->GetOwningNode()))
81       Объявляет — UEdGraphPin* InputExecPin = InputPinNode->GetExecPin();
83       Если (InputExecPin && InputExecPin->LinkedTo.Num() == 1)
86         Вызывает DynamicCastNode->SetPurity(false)
89         Объявляет — FVector2D AverageLocation = CalculateAveragePositionBetweenNodes(InputPin, OutputPin);
92         Объявляет — UK2Node* ConversionNode = FEdGraphSchemaAction_K2NewNode::SpawnNodeFromTemplate<UK2Node>(InputPin->GetOwningNode()->GetGraph(), TemplateConversionNode, AverageLocation);
93         Вызывает AutowireConversionNode(InputPin, OutputPin, ConversionNode)
96         Объявляет — UEdGraphPin* ToInputExecPin = InputExecPin->LinkedTo[0];
97         Объявляет — UEdGraphPin* CastExecPin = ConversionNode->GetExecPin();
98         Объявляет — UEdGraphPin* CastThenPin = ConversionNode->GetThenPin();
100         Вызывает ToInputExecPin->BreakLinkTo(InputExecPin)
101         Вызывает TryCreateConnection(ToInputExecPin, CastExecPin)
102         Вызывает TryCreateConnection(CastThenPin, InputExecPin)
104         Возвращает true
110   Возвращает false
113 Возвращает Super::CreateAutomaticConversionNodeAndConnections(PinA, PinB)
```

<a id="sym-694954"></a>

## UMVVMAsyncConversionFunctionGraphSchema::FindSpecializedConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 116 · function

```
TOptional<UEdGraphSchema_K2::FFindSpecializedConversionNodeResults> UMVVMAsyncConversionFunctionGraphSchema::FindSpecializedConversionNode(const FEdGraphPinType & OutputPinType,const UEdGraphPin & InputPin,bool bCreateNode) const
```

AST · строки 116–173

```
118 Объявляет — TOptional<FFindSpecializedConversionNodeResults> Result = Super::FindSpecializedConversionNode(OutputPinType, InputPin, bCreateNode);
120 Если (!Result.IsSet())
123   Если (!OutputPinType.IsContainer())
125     Объявляет — FEdGraphPinType InputPinType = InputPin.PinType;
128     Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(InputPin.GetOwningNode());
129     Объявляет — UClass* BlueprintClass = (Blueprint->GeneratedClass != nullptr) ? Blueprint->GeneratedClass : Blueprint->ParentClass;
131     Объявляет — UClass* InputClass = Cast<UClass>(InputPin.PinType.PinSubCategoryObject.Get());
133     Если ((InputClass == nullptr) && (InputPin.PinType.PinSubCategory == UEdGraphSchema_K2::PSC_Self))
135       Записывает в InputClass значение BlueprintClass
138     Объявляет — const UClass* OutputClass = Cast<UClass>(OutputPinType.PinSubCategoryObject.Get());
140     Если ((OutputClass == nullptr) && (OutputPinType.PinSubCategory == UEdGraphSchema_K2::PSC_Self))
142       Записывает в OutputClass значение BlueprintClass
145     Объявляет — bool bNeedsDynamicCast = false;
146     Если ((OutputPinType.PinCategory == PC_Interface) && (InputPinType.PinCategory == PC_Object))
148       Записывает в bNeedsDynamicCast значение (InputClass && OutputClass) && (InputClass->ImplementsInterface(OutputClass) || OutputClass->IsChildOf(InputClass))
150     Иначе
150       Если (OutputPinType.PinCategory == PC_Object)
152         Если ((InputPinType.PinCategory == PC_Object))
154           Записывает в bNeedsDynamicCast значение (InputClass && OutputClass) && InputClass->IsChildOf(OutputClass)
158     Если (bNeedsDynamicCast)
160       Записывает в Result значение { nullptr }
161       Если (bCreateNode)
163         Объявляет — UK2Node_DynamicCast* DynCastNode = NewObject<UK2Node_DynamicCast>();
164         Записывает в DynCastNode->TargetType значение InputClass
165         Вызывает DynCastNode->SetPurity(true)
166         Записывает в Result->TargetNode значение DynCastNode
172 Возвращает Result
```

<a id="sym-694955"></a>

## UMVVMFakeTestUbergraphSchema::GetGraphType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 177 · function

```
EGraphType UMVVMFakeTestUbergraphSchema::GetGraphType(const UEdGraph * TestEdGraph) const
```

AST · строки 177–180

```
179 Возвращает EGraphType::GT_Ubergraph
```

<a id="sym-694956"></a>

## UMVVMFakeTestUbergraph::UMVVMFakeTestUbergraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 182 · function

```
UMVVMFakeTestUbergraph::UMVVMFakeTestUbergraph()
```

AST · строки 182–185

```
184 Записывает в Schema значение UMVVMFakeTestUbergraphSchema::StaticClass()
```

<a id="sym-694957"></a>

## UMVVMFakeTestFunctiongraph::UMVVMFakeTestFunctiongraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.cpp, строка 187 · function

```
UMVVMFakeTestFunctiongraph::UMVVMFakeTestFunctiongraph()
```

AST · строки 187–190

```
189 Записывает в Schema значение UMVVMConversionFunctionGraphSchema::StaticClass()
```

<a id="sym-694958"></a>

## UMVVMConversionFunctionGraphSchema::TryCreateConnection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 19 · prototype

```
bool UMVVMConversionFunctionGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694951)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-694959"></a>

## UMVVMConversionFunctionGraphSchema::CanCreateConnection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 20 · prototype

```
const FPinConnectionResponse UMVVMConversionFunctionGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694952)

<a id="sym-694960"></a>

## UMVVMAsyncConversionFunctionGraphSchema::CreateAutomaticConversionNodeAndConnections

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 34 · prototype

```
bool UMVVMAsyncConversionFunctionGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694953)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-694961"></a>

## UMVVMAsyncConversionFunctionGraphSchema::FindSpecializedConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 35 · prototype

```
TOptional<FFindSpecializedConversionNodeResults> UMVVMAsyncConversionFunctionGraphSchema::FindSpecializedConversionNode(const FEdGraphPinType & OutputPinType,const UEdGraphPin & InputPin,bool bCreateNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-694962"></a>

## UMVVMFakeTestUbergraphSchema::GetGraphType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 50 · prototype

```
EGraphType UMVVMFakeTestUbergraphSchema::GetGraphType(const UEdGraph * TestEdGraph) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694955)

<a id="sym-694963"></a>

## UMVVMFakeTestUbergraph::UMVVMFakeTestUbergraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 64 · prototype

```
UMVVMFakeTestUbergraph::UMVVMFakeTestUbergraph()
```

[Разбор связанной реализации](symbols-0695.md#sym-694956)

<a id="sym-694964"></a>

## UMVVMFakeTestFunctiongraph::UMVVMFakeTestFunctiongraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMConversionFunctionGraphSchema.h, строка 78 · prototype

```
UMVVMFakeTestFunctiongraph::UMVVMFakeTestFunctiongraph()
```

[Разбор связанной реализации](symbols-0695.md#sym-694957)

<a id="sym-694965"></a>

## UMVVMDeveloperProjectSettings::UMVVMDeveloperProjectSettings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 27 · function

```
UMVVMDeveloperProjectSettings::UMVVMDeveloperProjectSettings()
```

AST · строки 27–57

```
29 Вызывает AllowedExecutionMode.Add(EMVVMExecutionMode::Immediate)
30 Вызывает AllowedExecutionMode.Add(EMVVMExecutionMode::Delayed)
31 Вызывает AllowedExecutionMode.Add(EMVVMExecutionMode::Tick)
32 Вызывает AllowedExecutionMode.Add(EMVVMExecutionMode::DelayedWhenSharedElseImmediate)
34 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::Manual)
35 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::CreateInstance)
36 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection)
37 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::PropertyPath)
38 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::PropertyPath)
39 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::Resolver)
40 Вызывает AllowedContextCreationType.Add(EMVVMBlueprintViewModelContextCreationType::Context)
42 Объявляет — FTopLevelAssetPath BlueprintFunctionLibrary = FTopLevelAssetPath("/Script/Engine", "BlueprintFunctionLibrary");
43 Объявляет — FTopLevelAssetPath FormatText = FTopLevelAssetPath("/Script/BlueprintGraph", "K2Node_FormatText");
44 Объявляет — FTopLevelAssetPath GenericToText = FTopLevelAssetPath("/Script/BlueprintGraph", "K2Node_GenericToText");
45 Объявляет — FTopLevelAssetPath LoadAsset = FTopLevelAssetPath("/Script/BlueprintGraph", "K2Node_LoadAsset");
46 Вызывает AllowedClassForConversionFunctions.Add(FSoftClassPath(BlueprintFunctionLibrary.ToString()))
47 Вызывает AllowedClassForConversionFunctions.Add(FSoftClassPath(FormatText.ToString()))
48 Вызывает AllowedClassForConversionFunctions.Add(FSoftClassPath(GenericToText.ToString()))
49 Вызывает AllowedClassForConversionFunctions.Add(FSoftClassPath(LoadAsset.ToString()))
51 Вызывает SupportedListViewBaseClassesForExtension.Add(UListView::StaticClass())
52 Вызывает SupportedPanelClassesForExtension.Add(UHorizontalBox::StaticClass())
53 Вызывает SupportedPanelClassesForExtension.Add(UVerticalBox::StaticClass())
54 Вызывает SupportedPanelClassesForExtension.Add(UScrollBox::StaticClass())
55 Вызывает SupportedPanelClassesForExtension.Add(UStackBox::StaticClass())
56 Вызывает SupportedPanelClassesForExtension.Add(UWrapBox::StaticClass())
```

<a id="sym-694966"></a>

## UMVVMDeveloperProjectSettings::GetCategoryName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 59 · function

```
FName UMVVMDeveloperProjectSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("Plugins")
```

<a id="sym-694967"></a>

## UMVVMDeveloperProjectSettings::GetSectionText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 64 · function

```
FText UMVVMDeveloperProjectSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "MVVMProjectSettings", "UMG Model View Viewmodel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("MVVMProjectSettings", "UMG Model View Viewmodel")
```

<a id="sym-694968"></a>

## UMVVMDeveloperProjectSettings::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 70 · function

```
void UMVVMDeveloperProjectSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 70–82

```
72 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
74 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
75 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMVVMDeveloperProjectSettings, ConversionFunctionFilter) || PropertyName == GET_MEMBER_NAME_CHECKED(UMVVMDeveloperProjectSettings, AllowedClassForConversionFunctions) || PropertyName == GET_MEMBER_NAME_CHECKED(UMVVMDeveloperProjectSettings, DeniedClassForConversionFunctions) || PropertyName == GET_MEMBER_NAME_CHECKED(UMVVMDeveloperProjectSettings, DeniedModuleForConversionFunctions))
80   Вызывает OnLibrarySettingChanged.Broadcast()
```

<a id="sym-694969"></a>

## UMVVMDeveloperProjectSettings::PropertyHasFiltering

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 85 · function

```
bool UMVVMDeveloperProjectSettings::PropertyHasFiltering(const UStruct * ObjectStruct,const FProperty * Property) const
```

AST · строки 85–120

```
87 Вызывает check(ObjectStruct)
88 Вызывает check(Property)
90 Объявляет — const UClass* AuthoritativeClass = Cast<const UClass>(ObjectStruct);
91 Записывает в ObjectStruct значение AuthoritativeClass ? AuthoritativeClass->GetAuthoritativeClass() : ObjectStruct
92 Если (!FPropertyEditorPermissionList::Get().HasFiltering(ObjectStruct))
94   Возвращает false
97 Объявляет — TStringBuilder<512> StringBuilder;
98 Вызывает Property->GetOwnerClass()->GetPathName(nullptr, StringBuilder)
99 Объявляет — FSoftClassPath StructPath;
100 Вызывает StructPath.SetPath(StringBuilder)
102 Если (ObjectStruct)
104   Перебор — for (const TPair<FSoftClassPath, FMVVMDeveloperProjectWidgetSettings>& PermissionItem : FieldSelectorPermissions)
106     Если (UClass* ConcreteClass = PermissionItem.Key.ResolveClass())
108       Если (ObjectStruct->IsChildOf(ConcreteClass))
110         Объявляет — const FMVVMDeveloperProjectWidgetSettings& Settings = PermissionItem.Value;
111         Если (Settings.DisallowedFieldNames.Contains(Property->GetFName()))
113           Возвращает false
119 Возвращает true
```

<a id="sym-694970"></a>

## UE::MVVM::Private::ShouldDoFieldEditorPermission

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 131 · function

```
bool UE::MVVM::Private::ShouldDoFieldEditorPermission(const UBlueprint * GeneratingFor,const UClass * AccessorOwner,const UClass * FieldClassOwner)
```

AST · строки 131–139

```
133 Если (GeneratingFor && FieldClassOwner)
135   Объявляет — const UClass* UpToDateClass = FBlueprintEditorUtils::GetMostUpToDateClass(FieldClassOwner);
136   Возвращает GeneratingFor->SkeletonGeneratedClass != UpToDateClass
138 Возвращает true
```

<a id="sym-694971"></a>

## UMVVMDeveloperProjectSettings::IsPropertyAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 142 · function

```
bool UMVVMDeveloperProjectSettings::IsPropertyAllowed(const UBlueprint * GeneratingFor,const UStruct * ObjectStruct,const FProperty * Property) const
```

AST · строки 142–183

```
144 Вызывает check(GeneratingFor)
145 Вызывает check(ObjectStruct)
146 Вызывает check(Property)
148 Объявляет — const UClass* AuthoritativeClass = Cast<const UClass>(ObjectStruct);
149 Записывает в AuthoritativeClass значение AuthoritativeClass ? AuthoritativeClass->GetAuthoritativeClass() : nullptr
151 Объявляет — const bool bDoPropertyEditorPermission = UE::MVVM::Private::ShouldDoFieldEditorPermission(GeneratingFor, AuthoritativeClass, Property->GetOwnerClass());
152 Если (bDoPropertyEditorPermission)
154   Если (FPropertyEditorPermissionList::Get().IsEnabledForPackage(GeneratingFor->GetPackage()) && !FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(AuthoritativeClass, Property->GetFName()))
156     Возвращает false
160 Если (AuthoritativeClass)
162   Объявляет — TStringBuilder<512> StringBuilder;
163   Вызывает AuthoritativeClass->GetPathName(nullptr, StringBuilder)
164   Объявляет — FSoftClassPath StructPath;
165   Вызывает StructPath.SetPath(StringBuilder.ToView())
167   Перебор — for (const TPair<FSoftClassPath, FMVVMDeveloperProjectWidgetSettings>& PermissionItem : FieldSelectorPermissions)
169     Если (UClass* ConcreteClass = PermissionItem.Key.ResolveClass())
171       Если (AuthoritativeClass->IsChildOf(ConcreteClass))
173         Объявляет — const FMVVMDeveloperProjectWidgetSettings& Settings = PermissionItem.Value;
174         Если (Settings.DisallowedFieldNames.Contains(Property->GetFName()))
176           Возвращает false
182 Возвращает true
```

<a id="sym-694972"></a>

## UMVVMDeveloperProjectSettings::IsFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 185 · function

```
bool UMVVMDeveloperProjectSettings::IsFunctionAllowed(const UBlueprint * GeneratingFor,const UClass * ObjectClass,const UFunction * Function) const
```

AST · строки 185–241

```
187 Вызывает check(GeneratingFor)
188 Вызывает check(ObjectClass)
189 Вызывает check(Function)
191 Объявляет — const UClass* AuthoritativeClass = ObjectClass->GetAuthoritativeClass();
192 Если (AuthoritativeClass == nullptr)
194   Возвращает false
197 Объявляет — const FPathPermissionList& FunctionPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetFunctionPermissions();
198 Если (FunctionPermissions.HasFiltering())
200   Объявляет — const bool bDoPropertyEditorPermission = UE::MVVM::Private::ShouldDoFieldEditorPermission(GeneratingFor, AuthoritativeClass, Function->GetOwnerClass());
201   Если (bDoPropertyEditorPermission)
203     Объявляет — const UFunction* FunctionToTest = AuthoritativeClass->FindFunctionByName(Function->GetFName());
204     Если (FunctionToTest == nullptr)
206       Возвращает false
209     Объявляет — TStringBuilder<512> StringBuilder;
210     Вызывает FunctionToTest->GetPathName(nullptr, StringBuilder)
211     Если (!FunctionPermissions.PassesFilter(StringBuilder.ToView()))
213       Возвращает false
219 Объявляет — TStringBuilder<512> StringBuilder;
220 Вызывает AuthoritativeClass->GetPathName(nullptr, StringBuilder)
221 Объявляет — FSoftClassPath StructPath;
222 Вызывает StructPath.SetPath(StringBuilder)
224 Перебор — for (const TPair<FSoftClassPath, FMVVMDeveloperProjectWidgetSettings>& PermissionItem : FieldSelectorPermissions)
226   Если (UClass* ConcreteClass = PermissionItem.Key.ResolveClass())
228     Если (AuthoritativeClass->IsChildOf(ConcreteClass))
230       Объявляет — const FMVVMDeveloperProjectWidgetSettings& Settings = PermissionItem.Value;
231       Если (Settings.DisallowedFieldNames.Contains(Function->GetFName()))
233         Возвращает false
240 Возвращает true
```

<a id="sym-694973"></a>

## UE::MVVM::Private::IsConversionFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 245 · function

```
bool UE::MVVM::Private::IsConversionFunctionAllowed(const TSet<FSoftClassPath> & AllowedClasses,const TSet<FSoftClassPath> & DeniedClasses,const TSet<FName> & DeniedModules,UClass * CurrentClass)
```

AST · строки 245–283

```
247 Объявляет — bool bIsModuleDenied = DeniedModules.Contains(CurrentClass->GetClassPathName().GetPackageName());
248 Если (bIsModuleDenied)
250   Возвращает false
252 Цикл с условием — while (CurrentClass)
254   Объявляет — TStringBuilder<512> FunctionClassPath;
255   Вызывает CurrentClass->GetPathName(nullptr, FunctionClassPath)
256   Объявляет — TStringBuilder<512> ToTestClassPath;
259   Перебор — for (const FSoftClassPath& SoftClass : DeniedClasses)
261     Вызывает SoftClass.ToString(ToTestClassPath)
262     Если (ToTestClassPath.ToView() == FunctionClassPath.ToView())
264       Возвращает false
266     Вызывает ToTestClassPath.Reset()
269   Перебор — for (const FSoftClassPath& SoftClass : AllowedClasses)
271     Вызывает SoftClass.ToString(ToTestClassPath)
272     Если (ToTestClassPath.ToView() == FunctionClassPath.ToView())
274       Возвращает true
276     Вызывает ToTestClassPath.Reset()
280   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
282 Возвращает false
```

<a id="sym-694974"></a>

## UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 286 · function

```
bool UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed(const UBlueprint * GeneratingFor,const UFunction * Function) const
```

AST · строки 286–308

```
288 Если (ConversionFunctionFilter == EMVVMDeveloperConversionFunctionFilterType::BlueprintActionRegistry)
290   Возвращает IsFunctionAllowed(GeneratingFor, Function->GetOwnerClass(), Function)
292 Иначе
294   Вызывает check(ConversionFunctionFilter == EMVVMDeveloperConversionFunctionFilterType::AllowedList)
297   Если (Function->HasAllFunctionFlags(FUNC_Static))
299     Объявляет — UClass* CurrentClass = Function->GetOwnerClass();
300     Возвращает UE::MVVM::Private::IsConversionFunctionAllowed(AllowedClassForConversionFunctions, DeniedClassForConversionFunctions, DeniedModuleForConversionFunctions, CurrentClass)
302   Иначе
305     Возвращает IsFunctionAllowed(GeneratingFor, Function->GetOwnerClass(), Function)
```

<a id="sym-694975"></a>

## UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 310 · function

```
bool UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed(const UBlueprint * Context,const TSubclassOf<UK2Node> Function) const
```

AST · строки 310–322

```
312 Если (ConversionFunctionFilter == EMVVMDeveloperConversionFunctionFilterType::BlueprintActionRegistry)
314   Возвращает !Function.Get()->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists)
316 Иначе
318   Вызывает check(ConversionFunctionFilter == EMVVMDeveloperConversionFunctionFilterType::AllowedList)
320   Возвращает UE::MVVM::Private::IsConversionFunctionAllowed(AllowedClassForConversionFunctions, DeniedClassForConversionFunctions, DeniedModuleForConversionFunctions, Function.Get())
```

<a id="sym-694976"></a>

## UMVVMDeveloperProjectSettings::GetAllowedConversionFunctionClasses

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 324 · function

```
TArray<const UClass * > UMVVMDeveloperProjectSettings::GetAllowedConversionFunctionClasses() const
```

AST · строки 324–336

```
326 Объявляет — TArray<const UClass*> Result;
327 Перебор — for (const FSoftClassPath& SoftClass : AllowedClassForConversionFunctions)
329   Если (UClass* Class = SoftClass.ResolveClass())
331     Вызывает Result.Add(Class)
335 Возвращает Result
```

<a id="sym-694977"></a>

## UMVVMDeveloperProjectSettings::GetDeniedConversionFunctionClasses

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 338 · function

```
TArray<const UClass * > UMVVMDeveloperProjectSettings::GetDeniedConversionFunctionClasses() const
```

AST · строки 338–350

```
340 Объявляет — TArray<const UClass*> Result;
341 Перебор — for (const FSoftClassPath& SoftClass : DeniedClassForConversionFunctions)
343   Если (UClass* Class = SoftClass.ResolveClass())
345     Вызывает Result.Add(Class)
349 Возвращает Result
```

<a id="sym-694978"></a>

## UMVVMDeveloperProjectSettings::IsExtensionSupportedForPanelClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 352 · function

```
bool UMVVMDeveloperProjectSettings::IsExtensionSupportedForPanelClass(TSubclassOf<UPanelWidget> ClassToSupport) const
```

AST · строки 352–369

```
354 Если (ClassToSupport.Get())
356   Перебор — for (const TSoftClassPtr<UPanelWidget>& SoftClass : SupportedPanelClassesForExtension)
358     Если (UClass* Class = SoftClass.Get())
360       Если (ClassToSupport->IsChildOf(Class))
362         Возвращает true
368 Возвращает false
```

<a id="sym-694979"></a>

## UMVVMDeveloperProjectSettings::IsExtensionSupportedForListViewBaseClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMDeveloperProjectSettings.cpp, строка 371 · function

```
bool UMVVMDeveloperProjectSettings::IsExtensionSupportedForListViewBaseClass(TSubclassOf<UListViewBase> ClassToSupport) const
```

AST · строки 371–388

```
373 Если (ClassToSupport.Get())
375   Перебор — for (const TSoftClassPtr<UListViewBase>& SoftClass : SupportedListViewBaseClassesForExtension)
377     Если (UClass* Class = SoftClass.Get())
379       Если (ClassToSupport->IsChildOf(Class))
381         Возвращает true
387 Возвращает false
```

<a id="sym-694980"></a>

## UE::MVVM::FunctionGraphHelper::Private::FindFunctionEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 27 · function

```
UK2Node_FunctionEntry * UE::MVVM::FunctionGraphHelper::Private::FindFunctionEntry(const UEdGraph * Graph)
```

AST · строки 27–38

```
29 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
31   Объявляет — UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Node);
32   Если (FunctionEntry)
34     Возвращает FunctionEntry
37 Возвращает nullptr
```

<a id="sym-694981"></a>

## UE::MVVM::FunctionGraphHelper::CreateFunctionGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 42 · function

```
UEdGraph * UE::MVVM::FunctionGraphHelper::CreateFunctionGraph(UBlueprint * InBlueprint,FStringView InFunctionName,EFunctionFlags ExtraFunctionFlag,const FStringView Category,bool bIsEditable)
```

AST · строки 42–64

```
44 Объявляет — FName UniqueFunctionName = FBlueprintEditorUtils::FindUniqueKismetName(InBlueprint, InFunctionName.GetData());
45 Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::CreateNewGraph(InBlueprint, UniqueFunctionName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
50 Объявляет — const UEdGraphSchema_K2* Schema = CastChecked<UEdGraphSchema_K2>(FunctionGraph->GetSchema());
51 Вызывает Schema->MarkFunctionEntryAsEditable(FunctionGraph, bIsEditable)
52 Вызывает Schema->CreateDefaultNodesForGraph(*FunctionGraph)
55 Объявляет — FGraphNodeCreator<UK2Node_FunctionEntry> FunctionEntryCreator(*FunctionGraph);
56 Объявляет — UK2Node_FunctionEntry* FunctionEntry = FunctionEntryCreator.CreateNode();
57 Вызывает FunctionEntry->FunctionReference.SetSelfMember(FunctionGraph->GetFName())
58 Вызывает FunctionEntry->AddExtraFlags(ExtraFunctionFlag)
59 Записывает в FunctionEntry->bIsEditable значение bIsEditable
60 Записывает в FunctionEntry->MetaData.Category значение FText::FromStringView(Category)
61 Вызывает FunctionEntryCreator.Finalize()
63 Возвращает FunctionGraph
```

<a id="sym-694982"></a>

## UE::MVVM::FunctionGraphHelper::CreateIntermediateFunctionGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 67 · function

```
UEdGraph * UE::MVVM::FunctionGraphHelper::CreateIntermediateFunctionGraph(FKismetCompilerContext & InContext,FStringView InFunctionName,EFunctionFlags ExtraFunctionFlag,const FStringView Category,bool bIsEditable)
```

AST · строки 67–85

```
69 Объявляет — UEdGraph* FunctionGraph = InContext.SpawnIntermediateFunctionGraph(InFunctionName.GetData());
70 Объявляет — const UEdGraphSchema* Schema = FunctionGraph->GetSchema();
71 Вызывает Schema->CreateDefaultNodesForGraph(*FunctionGraph)
74 Объявляет — UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(FunctionGraph);
75 Вызывает check(FunctionEntry)
77 Вызывает FunctionEntry->AddExtraFlags(ExtraFunctionFlag)
78 Записывает в FunctionEntry->bIsEditable значение bIsEditable
79 Записывает в FunctionEntry->MetaData.Category значение FText::FromStringView(Category)
82 Вызывает FunctionEntry->AllocateDefaultPins()
84 Возвращает FunctionGraph
```

<a id="sym-694983"></a>

## UE::MVVM::FunctionGraphHelper::SetVariableNodeMember

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 88 · function

```
void UE::MVVM::FunctionGraphHelper::SetVariableNodeMember(UK2Node_Variable * InVariableNode,const FProperty * InProperty,UBlueprint * InTargetBlueprint)
```

AST · строки 88–99

```
90 Если (InProperty->GetOwnerStruct() && InTargetBlueprint->GeneratedClass && InTargetBlueprint->GeneratedClass->IsChildOf(InProperty->GetOwnerStruct()))
92   Объявляет — FGuid Guid = FBlueprintEditorUtils::FindMemberVariableGuidByName(InTargetBlueprint, InProperty->GetFName());
93   Вызывает InVariableNode->VariableReference.SetSelfMember(InProperty->GetFName(), Guid)
95 Иначе
97   Вызывает UEdGraphSchema_K2::ConfigureVarNode(InVariableNode, InProperty->GetFName(), InProperty->GetOwnerStruct(), InTargetBlueprint)
```

<a id="sym-694984"></a>

## UE::MVVM::FunctionGraphHelper::AddFunctionArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 101 · function

```
bool UE::MVVM::FunctionGraphHelper::AddFunctionArgument(UEdGraph * InFunctionGraph,TSubclassOf<UObject> InArgument,FName InArgumentName)
```

AST · строки 101–119

```
103 Перебор — for (UEdGraphNode* Node : InFunctionGraph->Nodes)
105   Если (UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Node))
107     Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>();
108     Записывает в PinInfo->PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
109     Записывает в PinInfo->PinType.PinSubCategoryObject значение InArgument.Get()
110     Записывает в PinInfo->PinName значение InArgumentName
111     Записывает в PinInfo->DesiredPinDirection значение EGPD_Output
112     Вызывает FunctionEntry->UserDefinedPins.Add(PinInfo)
114     Вызывает FunctionEntry->ReconstructNode()
115     Возвращает true
118 Возвращает false
```

<a id="sym-694985"></a>

## UE::MVVM::FunctionGraphHelper::AddFunctionArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 122 · function

```
bool UE::MVVM::FunctionGraphHelper::AddFunctionArgument(UEdGraph * InFunctionGraph,const FProperty * InArgument,FName InArgumentName)
```

AST · строки 122–141

```
124 Перебор — for (UEdGraphNode* Node : InFunctionGraph->Nodes)
126   Если (UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Node))
128     Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
130     Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>();
131     Вызывает K2Schema->ConvertPropertyToPinType(InArgument, PinInfo->PinType)
132     Записывает в PinInfo->PinName значение InArgumentName
133     Записывает в PinInfo->DesiredPinDirection значение EGPD_Output
134     Вызывает FunctionEntry->UserDefinedPins.Add(PinInfo)
136     Вызывает FunctionEntry->ReconstructNode()
137     Возвращает true
140 Возвращает false
```

<a id="sym-694986"></a>

## UE::MVVM::FunctionGraphHelper::GenerateViewModelSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 144 · function

```
bool UE::MVVM::FunctionGraphHelper::GenerateViewModelSetter(FKismetCompilerContext & InContext,UEdGraph * InFunctionGraph,FName InViewModelName)
```

AST · строки 144–215

```
146 Вызывает check(InFunctionGraph)
148 Объявляет — UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(InFunctionGraph);
149 Если (FunctionEntry == nullptr)
151   Возвращает false
154 Объявляет — const UEdGraphSchema* Schema = InFunctionGraph->GetSchema();
155 Если (Schema == nullptr)
157   Возвращает false
160 Объявляет — bool bResult = true;
161 Объявляет — UK2Node_CallFunction* CallSetViewModelNode = InContext.SpawnIntermediateNode<UK2Node_CallFunction>(FunctionEntry, InFunctionGraph);
163 Вызывает CallSetViewModelNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UMVVMView, SetViewModel), UMVVMView::StaticClass())
164 Вызывает CallSetViewModelNode->AllocateDefaultPins()
166 Объявляет — UEdGraphPin* NamePin = CallSetViewModelNode->FindPin(TEXT("ViewModelName"), EGPD_Input);
167 Записывает в bResult значение bResult && NamePin != nullptr
168 Если (ensure(NamePin))
170   Объявляет — bool bMarkAsModified = false;
171   Вызывает Schema->TrySetDefaultValue(*NamePin, InViewModelName.ToString(), bMarkAsModified)
174 Объявляет — UK2Node_CallFunction* CallGetExtensionlNode = InContext.SpawnIntermediateNode<UK2Node_CallFunction>(FunctionEntry, InFunctionGraph);
176 Вызывает CallGetExtensionlNode->FunctionReference.SetSelfMember(TEXT("GetExtension"))
177 Вызывает CallGetExtensionlNode->AllocateDefaultPins()
179 Объявляет — UEdGraphPin* ExtensionTypePin = CallGetExtensionlNode->FindPin(TEXT("ExtensionType"), EGPD_Input);
180 Записывает в bResult значение bResult && ExtensionTypePin != nullptr
181 Если (ensure(ExtensionTypePin))
183   Объявляет — bool bMarkAsModified = false;
184   Вызывает Schema->TrySetDefaultObject(*ExtensionTypePin, UMVVMView::StaticClass(), bMarkAsModified)
189 Объявляет — UEdGraphPin* ThenPin = FunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
190 Объявляет — UEdGraphPin* EntryViewModelPin = FunctionEntry->FindPin(TEXT("ViewModel"), EGPD_Output);
191 Объявляет — UEdGraphPin* ExecPin = CallSetViewModelNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
192 Объявляет — UEdGraphPin* SetViewModelPin = CallSetViewModelNode->FindPin(TEXT("ViewModel"), EGPD_Input);
193 Если (ensure(ThenPin && ExecPin))
195   Вызывает ensure(Schema->TryCreateConnection(ThenPin, ExecPin))
197 Если (ensure(EntryViewModelPin && SetViewModelPin))
199   Вызывает ensure(Schema->TryCreateConnection(EntryViewModelPin, SetViewModelPin))
201 Записывает в bResult значение bResult && ThenPin && ExecPin && EntryViewModelPin && SetViewModelPin
205 Объявляет — UEdGraphPin* ResultPin = CallGetExtensionlNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Output);
206 Объявляет — UEdGraphPin* ObjectPin = CallSetViewModelNode->FindPin(UEdGraphSchema_K2::PN_Self, EGPD_Input);
207 Если (ensure(ResultPin && ObjectPin))
209   Вызывает ensure(Schema->TryCreateConnection(ResultPin, ObjectPin))
211 Записывает в bResult значение bResult && ResultPin && ObjectPin
214 Возвращает bResult
```

<a id="sym-694987"></a>

## UE::MVVM::FunctionGraphHelper::GenerateViewModelFieldNotifySetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 218 · function

```
bool UE::MVVM::FunctionGraphHelper::GenerateViewModelFieldNotifySetter(FKismetCompilerContext & InContext,UEdGraph * InFunctionGraph,FProperty * InProperty,FName InInputPinName)
```

AST · строки 218–280

```
220 Вызывает check(InFunctionGraph)
222 Объявляет — UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(InFunctionGraph);
223 Если (FunctionEntry == nullptr)
225   Возвращает false
228 Объявляет — const UEdGraphSchema* Schema = InFunctionGraph->GetSchema();
229 Если (Schema == nullptr)
231   Возвращает false
234 Объявляет — UK2Node_VariableGet* OldValueGetNode = InContext.SpawnIntermediateNode<UK2Node_VariableGet>(FunctionEntry, InFunctionGraph);
236 Объявляет — bool bSelfContext = true;
237 Вызывает OldValueGetNode->VariableReference.SetFromField<FProperty>(InProperty, bSelfContext)
238 Вызывает OldValueGetNode->AllocateDefaultPins()
241 Объявляет — UK2Node_CallFunction* CallSetPropertyValue = InContext.SpawnIntermediateNode<UK2Node_CallFunction>(FunctionEntry, InFunctionGraph);
243 Вызывает CallSetPropertyValue->FunctionReference.SetExternalMember("K2_SetPropertyValue", UMVVMViewModelBase::StaticClass())
244 Вызывает CallSetPropertyValue->AllocateDefaultPins()
247 Объявляет — bool bResult = true;
250 Объявляет — UEdGraphPin* ThenPin = FunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
251 Объявляет — UEdGraphPin* ExecPin = CallSetPropertyValue->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
252 Если (ensure(ThenPin && ExecPin))
254   Вызывает ensure(Schema->TryCreateConnection(ThenPin, ExecPin))
256 Записывает в bResult значение bResult && ThenPin && ExecPin
260 Объявляет — UEdGraphPin* ViewModelValuePin = OldValueGetNode->FindPin(InProperty->GetFName(), EGPD_Output);
261 Объявляет — UEdGraphPin* OldValuePin = CallSetPropertyValue->FindPin(TEXT("OldValue"), EGPD_Input);
262 Если (ensure(ViewModelValuePin && OldValuePin))
264   Вызывает ensure(Schema->TryCreateConnection(ViewModelValuePin, OldValuePin))
266 Записывает в bResult значение bResult && ViewModelValuePin && OldValuePin
270 Объявляет — UEdGraphPin* EntryValuePin = FunctionEntry->FindPin(InInputPinName, EGPD_Output);
271 Объявляет — UEdGraphPin* NewValuePin = CallSetPropertyValue->FindPin(TEXT("NewValue"), EGPD_Input);
272 Если (ensure(EntryValuePin && NewValuePin))
274   Вызывает ensure(Schema->TryCreateConnection(EntryValuePin, NewValuePin))
276 Записывает в bResult значение bResult && EntryValuePin && NewValuePin
279 Возвращает bResult
```

<a id="sym-694988"></a>

## UE::MVVM::FunctionGraphHelper::GenerateViewModelFielNotifyBroadcast

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 283 · function

```
bool UE::MVVM::FunctionGraphHelper::GenerateViewModelFielNotifyBroadcast(FKismetCompilerContext & InContext,UEdGraph * InFunctionGraph,FProperty * InProperty)
```

AST · строки 283–335

```
285 Вызывает check(InFunctionGraph)
287 Объявляет — UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(InFunctionGraph);
288 Если (FunctionEntry == nullptr)
290   Возвращает false
293 Объявляет — const UEdGraphSchema* Schema = InFunctionGraph->GetSchema();
294 Если (Schema == nullptr)
296   Возвращает false
299 Объявляет — UK2Node_CallFunction* CallBroadcast = InContext.SpawnIntermediateNode<UK2Node_CallFunction>(FunctionEntry, InFunctionGraph);
301 Вызывает CallBroadcast->FunctionReference.SetExternalMember("K2_BroadcastFieldValueChanged", UMVVMViewModelBase::StaticClass())
302 Вызывает CallBroadcast->AllocateDefaultPins()
304 Объявляет — UEdGraphPin* NamePin = CallBroadcast->FindPin(TEXT("FieldId"), EGPD_Input);
305 Вызывает ensure(NamePin)
306 Если (!NamePin)
308   Возвращает false
311 Объявляет — FFieldNotificationId NewPropertyNotifyId;
312 Записывает в NewPropertyNotifyId.FieldName значение InProperty->GetFName()
314 Объявляет — FString ValueString;
315 Вызывает FFieldNotificationId::StaticStruct()->ExportText(ValueString, &NewPropertyNotifyId, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
317 Объявляет — bool bMarkAsModified = false;
318 Вызывает Schema->TrySetDefaultValue(*NamePin, ValueString, bMarkAsModified)
321 Объявляет — bool bResult = true;
325 Объявляет — UEdGraphPin* ThenPin = FunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
326 Объявляет — UEdGraphPin* ExecPin = CallBroadcast->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
327 Если (ensure(ThenPin && ExecPin))
329   Вызывает ensure(Schema->TryCreateConnection(ThenPin, ExecPin))
331 Записывает в bResult значение bResult && ThenPin && ExecPin
334 Возвращает bResult
```

<a id="sym-694989"></a>

## UE::MVVM::FunctionGraphHelper::Private::CreateFunctionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 340 · function

```
UK2Node_CallFunction * UE::MVVM::FunctionGraphHelper::Private::CreateFunctionNode(UEdGraph * InFunctionGraph,const UFunction * InFunction,UBlueprint * InBlueprint,FKismetCompilerContext * InContext,UK2Node_FunctionEntry * InFunctionEntry)
```

AST · строки 340–360

```
342 Если (InContext)
344   Вызывает check(InFunctionEntry)
345   Объявляет — UK2Node_CallFunction* FunctionNode = InContext->SpawnIntermediateNode<UK2Node_CallFunction>(InFunctionEntry, InFunctionGraph);
346   Вызывает FunctionNode->SetFromFunction(InFunction)
347   Вызывает FunctionNode->AllocateDefaultPins()
348   Возвращает FunctionNode
350 Иначе
352   Объявляет — FGraphNodeCreator<UK2Node_CallFunction> RootCreator(*InFunctionGraph);
353   Объявляет — UK2Node_CallFunction* FunctionNode = RootCreator.CreateNode();
354   Записывает в FunctionNode->NodePosX значение 0
355   Записывает в FunctionNode->NodePosY значение 0
356   Вызывает FunctionNode->SetFromFunction(InFunction)
357   Вызывает RootCreator.Finalize()
358   Возвращает FunctionNode
```

<a id="sym-694990"></a>

## UE::MVVM::FunctionGraphHelper::Private::CreateVariableNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 363 · function

```
NodeType * UE::MVVM::FunctionGraphHelper::Private::CreateVariableNode(UEdGraph * InFunctionGraph,const FProperty * InProperty,UBlueprint * InBlueprint,FKismetCompilerContext * InContext,UK2Node_FunctionEntry * InFunctionEntry)
```

AST · строки 363–383

```
365 Если (InContext)
367   Вызывает check(InFunctionEntry)
368   Объявляет — NodeType* VariableNode = InContext->SpawnIntermediateNode<NodeType>(InFunctionEntry, InFunctionGraph);
369   Вызывает SetVariableNodeMember(VariableNode, InProperty, InBlueprint)
370   Вызывает VariableNode->AllocateDefaultPins()
371   Возвращает VariableNode
373 Иначе
375   Объявляет — FGraphNodeCreator<NodeType> RootCreator(*InFunctionGraph);
376   Объявляет — NodeType* VariableNode = RootCreator.CreateNode();
377   Записывает в VariableNode->NodePosX значение 0
378   Записывает в VariableNode->NodePosY значение 0
379   Вызывает SetVariableNodeMember(VariableNode, InProperty, InBlueprint)
380   Вызывает RootCreator.Finalize()
381   Возвращает VariableNode
```

<a id="sym-694991"></a>

## UE::MVVM::FunctionGraphHelper::Private::GenerateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 385 · function

```
bool UE::MVVM::FunctionGraphHelper::Private::GenerateSetter(UEdGraph * InFunctionGraph,TArrayView<UE::MVVM::FMVVMConstFieldVariant> InSetterPath,UBlueprint * InBlueprint,FKismetCompilerContext * InContext)
```

AST · строки 385–513

```
387 Вызывает check(InFunctionGraph)
389 Объявляет — UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(InFunctionGraph);
390 Если (FunctionEntry == nullptr)
392   Возвращает false
395 Объявляет — UEdGraphPin* FunctionInputPin = FunctionEntry->FindPinByPredicate([](UEdGraphPin* OtherPin) { return OtherPin->Direction == EGPD_Output && OtherPin->PinName != UEdGraphSchema_K2::PN_Then; });
401 Объявляет — const UEdGraphSchema* Schema = InFunctionGraph->GetSchema();
402 Если (Schema == nullptr)
404   Возвращает false
407 Объявляет — UEdGraphPin* ThenPin = FunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
408 Объявляет — UEdGraphPin* OutContextPin = nullptr;
410 Объявляет — bool bResult = true;
411 Цикл — for (int32 Index = 0; Index < InSetterPath.Num(); ++Index)
413   Объявляет — UE::MVVM::FMVVMConstFieldVariant& Field = InSetterPath[Index];
414   Объявляет — const bool bLastPath = Index == InSetterPath.Num() - 1;
416   Объявляет — UEdGraphPin* NextThenPin = nullptr;
417   Объявляет — UEdGraphPin* NextOutContextPin = nullptr;
419   Объявляет — UEdGraphPin* SetterPin = nullptr;
420   Объявляет — UEdGraphPin* CurrentExecPin = nullptr;
421   Объявляет — UEdGraphPin* CurrentInContextPin = nullptr;
422   Если (Field.IsProperty())
424     Вызывает check(Field.GetProperty())
426     Если (Field.GetProperty()->GetOwnerClass() == nullptr)
428       Вызывает ensureMsgf(false, TEXT("Property point to a structure member and that is not supported right now."))
429       Возвращает false
432     Если (bLastPath)
434       Объявляет — UK2Node_VariableSet* VariableSetNode = CreateVariableNode<UK2Node_VariableSet>(InFunctionGraph, Field.GetProperty(), InBlueprint, InContext, FunctionEntry);
436       Записывает в NextThenPin значение VariableSetNode->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output)
437       Записывает в CurrentExecPin значение VariableSetNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input)
438       Записывает в CurrentInContextPin значение VariableSetNode->FindPin(UEdGraphSchema_K2::PN_Self, EGPD_Input)
439       Записывает в SetterPin значение VariableSetNode->FindPin(Field.GetProperty()->GetFName(), EGPD_Input)
441     Иначе
443       Объявляет — UK2Node_VariableGet* VariableGetNode = CreateVariableNode<UK2Node_VariableGet>(InFunctionGraph, Field.GetProperty(), InBlueprint, InContext, FunctionEntry);
445       Записывает в CurrentInContextPin значение VariableGetNode->FindPin(UEdGraphSchema_K2::PN_Self, EGPD_Input)
446       Записывает в NextOutContextPin значение VariableGetNode->FindPin(Field.GetProperty()->GetFName(), EGPD_Output)
449   Иначе
451     Вызывает ensure(Field.IsFunction())
452     Вызывает check(Field.GetFunction())
454     Объявляет — UK2Node_CallFunction* CallFunctionNode = CreateFunctionNode(InFunctionGraph, Field.GetFunction(), InBlueprint, InContext, FunctionEntry);
456     Записывает в NextThenPin значение CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output)
457     Записывает в CurrentExecPin значение CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input)
458     Записывает в CurrentInContextPin значение CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_Self, EGPD_Input)
460     Если (bLastPath)
463       Записывает в SetterPin значение CallFunctionNode->FindPinByPredicate([](UEdGraphPin* OtherPin) { return OtherPin->Direction == EGPD_Input && OtherPin->PinName != UEdGraphSchema_K2::PN_Execute && OtherPin->PinName != UEdGraphSchema_K2::PN_Self; })
470     Иначе
473       Записывает в NextOutContextPin значение CallFunctionNode->FindPinByPredicate([](UEdGraphPin* OtherPin) { return OtherPin->Direction == EGPD_Output && OtherPin->PinName != UEdGraphSchema_K2::PN_Then; })
481   Если (ThenPin && CurrentExecPin)
483     Вызывает ensure(Schema->TryCreateConnection(ThenPin, CurrentExecPin))
486   Если (OutContextPin)
488     Если (ensure(CurrentInContextPin))
490       Вызывает ensure(Schema->TryCreateConnection(OutContextPin, CurrentInContextPin))
494   Если (bLastPath)
496     Если (ensure(SetterPin && FunctionInputPin))
498       Вызывает ensure(Schema->TryCreateConnection(FunctionInputPin, SetterPin))
502   Если (NextThenPin)
504     Записывает в ThenPin значение NextThenPin
506   Если (NextOutContextPin)
508     Записывает в OutContextPin значение NextOutContextPin
512 Возвращает true
```

<a id="sym-694992"></a>

## UE::MVVM::FunctionGraphHelper::Private::GenerateSetter::__anon9a868fe50102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 396 · function

```
UE::MVVM::FunctionGraphHelper::Private::GenerateSetter::__anon9a868fe50102(UEdGraphPin* OtherPin)
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — []
397 Возвращает OtherPin->Direction == EGPD_Output && OtherPin->PinName != UEdGraphSchema_K2::PN_Then
```

<a id="sym-694993"></a>

## UE::MVVM::FunctionGraphHelper::Private::GenerateSetter::__anon9a868fe50202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 464 · function

```
UE::MVVM::FunctionGraphHelper::Private::GenerateSetter::__anon9a868fe50202(UEdGraphPin* OtherPin)
```

Лямбда AST · строки 464–468

```
463 Захват лямбды — []
465 Возвращает OtherPin->Direction == EGPD_Input && OtherPin->PinName != UEdGraphSchema_K2::PN_Execute && OtherPin->PinName != UEdGraphSchema_K2::PN_Self
```

<a id="sym-694994"></a>

## UE::MVVM::FunctionGraphHelper::Private::GenerateSetter::__anon9a868fe50302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 474 · function

```
UE::MVVM::FunctionGraphHelper::Private::GenerateSetter::__anon9a868fe50302(UEdGraphPin* OtherPin)
```

Лямбда AST · строки 474–477

```
473 Захват лямбды — []
475 Возвращает OtherPin->Direction == EGPD_Output && OtherPin->PinName != UEdGraphSchema_K2::PN_Then
```

<a id="sym-694995"></a>

## UE::MVVM::FunctionGraphHelper::GenerateIntermediateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 516 · function

```
bool UE::MVVM::FunctionGraphHelper::GenerateIntermediateSetter(FKismetCompilerContext & InContext,UEdGraph * InFunctionGraph,TArrayView<UE::MVVM::FMVVMConstFieldVariant> InSetterPath)
```

Возвращает результат Private::GenerateSetter с аргументами InFunctionGraph, InSetterPath, InContext.Blueprint, &InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает Private::GenerateSetter(InFunctionGraph, InSetterPath, InContext.Blueprint, &InContext)
```

<a id="sym-694996"></a>

## UE::MVVM::FunctionGraphHelper::GenerateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 521 · function

```
bool UE::MVVM::FunctionGraphHelper::GenerateSetter(UBlueprint * InBlueprint,UEdGraph * InFunctionGraph,TArrayView<UE::MVVM::FMVVMConstFieldVariant> InSetterPath)
```

Возвращает результат Private::GenerateSetter с аргументами InFunctionGraph, InSetterPath, InBlueprint, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает Private::GenerateSetter(InFunctionGraph, InSetterPath, InBlueprint, nullptr)
```

<a id="sym-694997"></a>

## UE::MVVM::FunctionGraphHelper::IsFunctionEntryMatchSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 526 · function

```
bool UE::MVVM::FunctionGraphHelper::IsFunctionEntryMatchSignature(const UEdGraph * FunctionGraph,const UFunction * FunctionSignature)
```

AST · строки 526–592

```
528 Если (FunctionGraph == nullptr || FunctionSignature == nullptr)
530   Возвращает false
533 Объявляет — const UK2Node_FunctionEntry* FunctionEntry = Private::FindFunctionEntry(FunctionGraph);
534 Если (FunctionEntry == nullptr)
536   Возвращает false
540 Объявляет — TArray<UEdGraphPin*> EntryPins = FunctionEntry->Pins;
541 Цикл — for (int32 Index = EntryPins.Num()-1; Index >= 0; --Index)
543   Объявляет — const UEdGraphPin* CurPin = EntryPins[Index];
544   Если (CurPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec || CurPin->PinType.PinSubCategory == UEdGraphSchema_K2::PSC_Self || CurPin->Direction == EGPD_Input || CurPin->ParentPin != nullptr)
549     Вызывает EntryPins.RemoveAt(Index, 1)
553 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
556 Объявляет — TArray<FUserPinInfo> SignaturePins;
558 Цикл — for (TFieldIterator<FProperty> It(FunctionSignature); It; ++It)
560   Объявляет — FUserPinInfo& PinInfo = SignaturePins.AddDefaulted_GetRef();
561   Вызывает K2Schema->ConvertPropertyToPinType(*It, PinInfo.PinType)
562   Записывает в PinInfo.PinName значение It->GetFName()
563   Записывает в PinInfo.DesiredPinDirection значение EGPD_Output
568 Если (SignaturePins.Num() != EntryPins.Num())
570   Возвращает false
574 Цикл — for (int32 Index = 0; Index < SignaturePins.Num(); ++Index)
576   Объявляет — const UEdGraphPin* CurrentEventPin = EntryPins[Index];
577   Объявляет — const FUserPinInfo& CurrentPinInfo = SignaturePins[Index];
579   Объявляет — bool bMatchFound = false;
580   Если (CurrentEventPin->PinName != CurrentPinInfo.PinName)
582     Возвращает false
586   Если (!K2Schema->ArePinTypesCompatible(CurrentEventPin->PinType, CurrentPinInfo.PinType))
588     Возвращает false
591 Возвращает true
```

<a id="sym-694998"></a>

## UE::MVVM::FunctionGraphHelper::RenameObjectToTransientPackage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.cpp, строка 594 · function

```
void UE::MVVM::FunctionGraphHelper::RenameObjectToTransientPackage(UObject * ObjectToRename)
```

AST · строки 594–604

```
596 Объявляет — const ERenameFlags RenFlags = REN_DoNotDirty | REN_DontCreateRedirectors;
598 Вызывает ObjectToRename->SetFlags(RF_Transient)
599 Вызывает ObjectToRename->ClearFlags(RF_Public | RF_Standalone | RF_ArchetypeObject)
602 Вызывает FLinkerLoad::InvalidateExport(ObjectToRename)
603 Вызывает ObjectToRename->Rename(nullptr, GetTransientPackage(), RenFlags)
```

<a id="sym-694999"></a>

## UE::MVVM::FunctionGraphHelper::CreateFunctionGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 23 · prototype

```
UEdGraph * UE::MVVM::FunctionGraphHelper::CreateFunctionGraph(UBlueprint * Blueprint,const FStringView FunctionName,EFunctionFlags ExtraFunctionFlag,const FStringView Category,bool bIsEditable)
```

[Разбор связанной реализации](symbols-0695.md#sym-694981)

Комментарий исходника

```
Generate a function graph that can be viewed in the BP editor.
```

<a id="sym-695000"></a>

## UE::MVVM::FunctionGraphHelper::CreateIntermediateFunctionGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 26 · prototype

```
UEdGraph * UE::MVVM::FunctionGraphHelper::CreateIntermediateFunctionGraph(FKismetCompilerContext & Context,const FStringView FunctionName,EFunctionFlags ExtraFunctionFlag,const FStringView Category,bool bIsEditable)
```

[Разбор связанной реализации](symbols-0695.md#sym-694982)

Комментарий исходника

```
Generate a function graph that cannot be viewed in the BP editor.
```

