# Записи 1111001–1112000

[По модулям](README.md) · [Предыдущий том](symbols-1111.md) · [Следующий том](symbols-1113.md)

<a id="sym-1111001"></a>

## FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree::__anon091ab6890c02

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 943 · function

```
FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree::__anon091ab6890c02(UObject* ObjectToRename, const FName BaseName, bool bClearFlags)
```

Лямбда AST · строки 943–965

```
942 Захват лямбды — [bRecompilingOnLoad]
944 Вызывает ObjectToRename->SetFlags(RF_Transient)
946 Если (bClearFlags)
948   Вызывает ObjectToRename->ClearFlags(RF_Public | RF_Standalone | RF_ArchetypeObject)
952 Вызывает FLinkerLoad::InvalidateExport(ObjectToRename)
954 Объявляет — const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty;
956 Если (BaseName.IsNone())
958   Вызывает ObjectToRename->Rename(nullptr, GetTransientPackage(), RenFlags)
960 Иначе
962   Объявляет — FName TransientArchetypeName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), BaseName);
963   Вызывает ObjectToRename->Rename(*TransientArchetypeName.ToString(), GetTransientPackage(), RenFlags)
```

<a id="sym-1111002"></a>

## FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree::__anon091ab6890d02

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 975 · function

```
FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree::__anon091ab6890d02(UObject* Child)
```

Лямбда AST · строки 975–977

```
975 Захват лямбды — [&Children]
976 Вызывает Children.Add(Child)
```

<a id="sym-1111003"></a>

## FWidgetBlueprintCompilerContext::FinishCompilingClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 989 · function

```
void FWidgetBlueprintCompilerContext::FinishCompilingClass(UClass * Class)
```

AST · строки 989–1362

```
991 Если (Class == nullptr)
992   Завершает вызов без значения
994 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
996 Если (WidgetBP == nullptr)
997   Завершает вызов без значения
999 Объявляет — UClass* ParentClass = WidgetBP->ParentClass;
1001 Если (ParentClass == nullptr)
1002   Завершает вызов без значения
1004 Объявляет — const bool bIsSkeletonOnly = CompileOptions.CompileType == EKismetCompileType::SkeletonOnly;
1006 Объявляет — UWidgetBlueprintGeneratedClass* BPGClass = CastChecked<UWidgetBlueprintGeneratedClass>(Class);
1008 Если (BPGClass == nullptr)
1009   Завершает вызов без значения
1012 Если ( !bIsSkeletonOnly )
1014   Если ( !WidgetBP->bHasBeenRegenerated )
1016     Вызывает UBlueprint::ForceLoadMembers(WidgetBP->WidgetTree, WidgetBP)
1019   Вызывает UpdateGeneratedClassWidgetTree(WidgetBP, BPGClass, OldWidgetTree, &MessageLog)
1022   Объявляет — int32 AnimIndex = 0;
1023   Перебор — for ( const UWidgetAnimation* Animation : WidgetBP->Animations )
1025     Объявляет — UWidgetAnimation* ClonedAnimation = DuplicateObject<UWidgetAnimation>(Animation, BPGClass, *( Animation->GetName() + TEXT("_INST") ));
1028     Если (OldWidgetAnimations.IsValidIndex(AnimIndex) && OldWidgetAnimations[AnimIndex])
1030       Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(OldWidgetAnimations[AnimIndex], ClonedAnimation)
1033     Вызывает BPGClass->Animations.Add(ClonedAnimation)
1034     Операция — AnimIndex++
1036   Вызывает OldWidgetAnimations.Empty()
1041   Объявляет — const bool bIsLoading = WidgetBP->bIsRegeneratingOnLoad;
1042   Если ( bIsFullCompile )
1044     Вызывает SanitizeBindings(BPGClass)
1048     Перебор — for ( const FDelegateEditorBinding& EditorBinding : WidgetBP->Bindings )
1050       Если ( bIsLoading || EditorBinding.IsBindingValid(Class, WidgetBP, MessageLog) )
1052         Вызывает BPGClass->Bindings.Add(EditorBinding.ToRuntimeBinding(WidgetBP))
1056     Объявляет — const EPropertyBindingPermissionLevel PropertyBindingRule = WidgetBP->GetRelevantSettings()->CompilerOption_PropertyBindingRule(WidgetBP);
1057     Если (PropertyBindingRule != EPropertyBindingPermissionLevel::Allow)
1059       Если (WidgetBP->Bindings.Num() > 0)
1061         Перебор — for (const FDelegateEditorBinding& EditorBinding : WidgetBP->Bindings)
1063           Если (EditorBinding.IsAttributePropertyBinding(WidgetBP))
1065             Объявляет — FText NoPropertyBindingsAllowedError = FText::Format(LOCTEXT("NoPropertyBindingsAllowed", "Property Bindings have been disabled for this widget.  You should remove the binding from {0}.{1}"), FText::FromString(EditorBinding.ObjectName), FText::FromName(EditorBinding.PropertyName));
1070             Выбор ветви — switch (PropertyBindingRule)
1072               Ветка EPropertyBindingPermissionLevel::PreventAndWarn
1073                 Вызывает MessageLog.Warning(*NoPropertyBindingsAllowedError.ToString())
1074                 Выходит из ближайшего цикла или switch — break;
1075               Ветка EPropertyBindingPermissionLevel::PreventAndError
1076                 Вызывает MessageLog.Error(*NoPropertyBindingsAllowedError.ToString())
1077                 Выходит из ближайшего цикла или switch — break;
1084     Если (!WidgetBP->GetRelevantSettings()->CompilerOption_AllowBlueprintTick(WidgetBP))
1086       Объявляет — const UFunction* ReceiveTickEvent = FKismetCompilerUtilities::FindOverriddenImplementableEvent(GET_FUNCTION_NAME_CHECKED(UUserWidget, Tick), NewWidgetBlueprintClass);
1087       Если (ReceiveTickEvent)
1089         Вызывает MessageLog.Error(*LOCTEXT("TickNotAllowedForWidget", "Blueprint implementable ticking has been disabled for this widget in the Widget Designer (Team) - Project Settings").ToString())
1093     Если (!WidgetBP->GetRelevantSettings()->CompilerOption_AllowBlueprintPaint(WidgetBP))
1095       Если (const UFunction* ReceivePaintEvent = FKismetCompilerUtilities::FindOverriddenImplementableEvent(GET_FUNCTION_NAME_CHECKED(UUserWidget, OnPaint), NewWidgetBlueprintClass))
1097         Вызывает MessageLog.Error(*LOCTEXT("PaintNotAllowedForWidget", "Blueprint implementable painting has been disabled for this widget in the Widget Designer (Team) - Project Settings.").ToString())
1103     Объявляет — TArray<UWidgetCompilerRule*> CustomRules = WidgetBP->GetRelevantSettings()->CompilerOption_Rules(WidgetBP);
1104     Перебор — for (UWidgetCompilerRule* CustomRule : CustomRules)
1106       Вызывает CustomRule->ExecuteRule(WidgetBP, MessageLog)
1112   Ветка препроцессора — #if WITH_EDITOR
1113     Вызывает BPGClass->NamedSlotsWithID.Reset()
1114     Вызывает BPGClass->NamedSlotsWithContentInSameTree.Reset()
1116   Вызывает BPGClass->NamedSlots.Reset()
1117   Вызывает BPGClass->InstanceNamedSlots.Reset()
1119   Объявляет — TArray<FName> NamedSlotsPerWidgetBlueprint;
1121   Объявляет — UWidgetBlueprint* WidgetBPIt = WidgetBP;
1122   Цикл с условием — while (WidgetBPIt)
1124     Вызывает NamedSlotsPerWidgetBlueprint.Reset()
1125     Вызывает WidgetBPIt->ForEachSourceWidget([&] (const UWidget* Widget) { if (const UNamedSlot* NamedSlot = Cast<UNamedSlot>(Widget)) { NamedSlotsPerWidgetBlueprint.Add(Widget->GetFName()); #if WITH_EDITOR BPGClass->NamedSlotsWithID.Add(TPair<FName, FGuid>(Widget->GetFName(), NamedSlot->GetSlotGUID())); // A namedslot whose content is in the same blueprint class is treated as a regular panel widget. // We need to keep track of these to later remove them from the hierarchy. if (NamedSlot->GetChildrenCount() > 0) { BPGClass->NamedSlotsWithContentInSameTree.Add(NamedSlot->GetFName()); } #endif if (NamedSlot->bExposeOnInstanceOnly) { BPGClass->InstanceNamedSlots.Add(Widget->GetFName()); } } })
1149     Вызывает Algo::Reverse(NamedSlotsPerWidgetBlueprint)
1150     Вызывает BPGClass->NamedSlots.Append(NamedSlotsPerWidgetBlueprint)
1152     Записывает в WidgetBPIt значение Cast<UWidgetBlueprint>(WidgetBPIt->ParentClass->ClassGeneratedBy)
1156   Вызывает Algo::Reverse(BPGClass->NamedSlots)
1158   Записывает в BPGClass->AvailableNamedSlots значение BPGClass->NamedSlots
1161   Вызывает BPGClass->GetNamedSlotArchetypeContent([BPGClass](FName SlotName, UWidget* Content) { // If we find content for this slot, remove it from the available set. BPGClass->AvailableNamedSlots.Remove(SlotName); })
1168   Перебор — for (const FName& InstanceNamedSlot : BPGClass->InstanceNamedSlots)
1170     Вызывает BPGClass->AvailableNamedSlots.Remove(InstanceNamedSlot)
1174   Перебор — for (const FName& AvailableNamedSlot : BPGClass->AvailableNamedSlots)
1176     Вызывает BPGClass->InstanceNamedSlots.AddUnique(AvailableNamedSlot)
1181   Если (UWidgetBlueprintGeneratedClass* SuperBPGClass = Cast<UWidgetBlueprintGeneratedClass>(BPGClass->GetSuperClass()))
1183     Если (SuperBPGClass->ClassGeneratedBy)
1185       Объявляет — UWidgetBlueprint* SuperBlueprint = Cast<UWidgetBlueprint>(SuperBPGClass->ClassGeneratedBy);
1186       Если (ensure(SuperBlueprint) && SuperBlueprint->WidgetTree != nullptr)
1188         Если ((SuperBlueprint->WidgetTree->RootWidget != nullptr) && (WidgetBlueprint()->WidgetTree->RootWidget != nullptr))
1192           Вызывает MessageLog.Note(*LOCTEXT("ParentAndChildBothHaveWidgetTrees", "This widget @@ and parent class widget @@ both have a widget hierarchy, which is not supported.  Only one of them should have a widget tree.").ToString(), WidgetBP, SuperBPGClass->ClassGeneratedBy)
1204   Объявляет — TMap<FName, UWidget*> NamedSlotContentMap;
1206   Объявляет — UWidgetBlueprintGeneratedClass* NamedSlotClass = BPGClass;
1207   Цикл с условием — while (NamedSlotClass)
1209     Объявляет — UWidgetTree* Tree = NamedSlotClass->GetWidgetTreeArchetype();
1211     Объявляет — TArray<FName> SlotNames;
1212     Вызывает Tree->GetSlotNames(SlotNames)
1214     Перебор — for (FName SlotName : SlotNames)
1216       Если (UWidget* ContentInSlot = Tree->GetContentForSlot(SlotName))
1218         Если (NamedSlotClass->NamedSlotsWithContentInSameTree.Contains(SlotName))
1220           Объявляет — UClass* SubClassWithSlotFilled = ContentInSlot->GetTypedOuter<UClass>();
1221           Вызывает MessageLog.Error( *FText::Format( LOCTEXT("NamedSlotAlreadyFilledInOriginalTree", "The Named Slot '{0}' already has content in the widget blueprint it was created in but the subclass @@ tried to slot @@ into it. Please remove at least one of the contents."), FText::FromName(SlotName) ).ToString(), SubClassWithSlotFilled, ContentInSlot)
1228         Если (!NamedSlotContentMap.Contains(SlotName))
1230           Вызывает NamedSlotContentMap.Add(SlotName, ContentInSlot)
1232         Иначе
1234           Объявляет — UClass* SubClassWithSlotFilled = ContentInSlot->GetTypedOuter<UClass>();
1235           Объявляет — UClass* ParentClassWithSlotFilled = NamedSlotClass;
1236           Вызывает MessageLog.Error( *FText::Format( LOCTEXT("NamedSlotAlreadyFilled", "The Named Slot '{0}' already contains @@ from the class @@ but the subclass @@ tried to slot @@ into it. Please remove the content @@ from the class @@ to fix this error."), FText::FromName(SlotName) ).ToString(), ContentInSlot, ParentClassWithSlotFilled, SubClassWithSlotFilled, NamedSlotContentMap.FindRef(SlotName), ContentInSlot, ParentClassWithSlotFilled)
1248     Записывает в NamedSlotClass значение Cast<UWidgetBlueprintGeneratedClass>(NamedSlotClass->GetSuperClass())
1253 Если (bIsSkeletonOnly || WidgetBP->SkeletonGeneratedClass != Class)
1255   Объявляет — bool bCanCallPreConstruct = true;
1258   Перебор — for (TFObjectPropertyBase<UWidget*>* WidgetProperty : TFieldRange<TFObjectPropertyBase<UWidget*>>(ParentClass))
1260     Объявляет — bool bIsOptional = false;
1262     Если (FWidgetBlueprintEditorUtils::IsBindWidgetProperty(WidgetProperty, bIsOptional))
1264       Объявляет — const FText OptionalBindingAvailableNote = LOCTEXT("OptionalWidgetNotBound", "An optional widget binding \"{0}\" of type @@ is available.");
1265       Объявляет — const FText RequiredWidgetNotBoundError = LOCTEXT("RequiredWidgetNotBound", "A required widget binding \"{0}\" of type @@ was not found.");
1266       Объявляет — const FText IncorrectWidgetTypeError = LOCTEXT("IncorrectWidgetTypes", "The widget @@ is of type @@, but the bind widget property is of type @@.");
1268       Объявляет — UWidget* const* Widget = WidgetToMemberVariableMap.FindKey(WidgetProperty);
1271       Если (!Widget)
1273         Записывает в Widget значение ParentWidgetToBindWidgetMap.FindKey(WidgetProperty)
1276       Если (!Widget)
1278         Если (bIsOptional)
1280           Вызывает MessageLog.Note(*FText::Format(OptionalBindingAvailableNote, FText::FromName(WidgetProperty->GetFName())).ToString(), WidgetProperty->PropertyClass)
1282         Иначе
1282           Если (Blueprint->bIsNewlyCreated)
1284             Вызывает MessageLog.Warning(*FText::Format(RequiredWidgetNotBoundError, FText::FromName(WidgetProperty->GetFName())).ToString(), WidgetProperty->PropertyClass)
1285             Записывает в bCanCallPreConstruct значение false
1287           Иначе
1289             Вызывает MessageLog.Error(*FText::Format(RequiredWidgetNotBoundError, FText::FromName(WidgetProperty->GetFName())).ToString(), WidgetProperty->PropertyClass)
1290             Записывает в bCanCallPreConstruct значение false
1293       Иначе
1293         Если (!(*Widget)->IsA(WidgetProperty->PropertyClass))
1295           Если (Blueprint->bIsNewlyCreated)
1297             Вызывает MessageLog.Warning(*IncorrectWidgetTypeError.ToString(), *Widget, (*Widget)->GetClass(), WidgetProperty->PropertyClass)
1298             Записывает в bCanCallPreConstruct значение false
1300           Иначе
1302             Вызывает MessageLog.Error(*IncorrectWidgetTypeError.ToString(), *Widget, (*Widget)->GetClass(), WidgetProperty->PropertyClass)
1303             Записывает в bCanCallPreConstruct значение false
1309   Если (UWidgetBlueprintGeneratedClass* BPGC = Cast<UWidgetBlueprintGeneratedClass>(WidgetBP->GeneratedClass))
1311     Записывает в BPGC->bCanCallPreConstruct значение bCanCallPreConstruct
1315   Перебор — for (TFObjectPropertyBase<UWidgetAnimation*>* WidgetAnimProperty : TFieldRange<TFObjectPropertyBase<UWidgetAnimation*>>(ParentClass))
1317     Объявляет — bool bIsOptional = false;
1319     Если (FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(WidgetAnimProperty, bIsOptional))
1321       Объявляет — const FText OptionalBindingAvailableNote = LOCTEXT("OptionalWidgetAnimNotBound", "An optional widget animation binding @@ is available.");
1322       Объявляет — const FText RequiredWidgetAnimNotBoundError = LOCTEXT("RequiredWidgetAnimNotBound", "A required widget animation binding @@ was not found.");
1324       Объявляет — UWidgetAnimation* const* WidgetAnim = WidgetAnimToMemberVariableMap.FindKey(WidgetAnimProperty);
1325       Если (!WidgetAnim)
1327         Если (bIsOptional)
1329           Вызывает MessageLog.Note(*OptionalBindingAvailableNote.ToString(), WidgetAnimProperty)
1331         Иначе
1331           Если (Blueprint->bIsNewlyCreated)
1333             Вызывает MessageLog.Warning(*RequiredWidgetAnimNotBoundError.ToString(), WidgetAnimProperty)
1335           Иначе
1337             Вызывает MessageLog.Error(*RequiredWidgetAnimNotBoundError.ToString(), WidgetAnimProperty)
1341       Если (!WidgetAnimProperty->HasAnyPropertyFlags(CPF_Transient))
1343         Объявляет — const FText BindWidgetAnimTransientError = LOCTEXT("BindWidgetAnimTransient", "The property @@ uses BindWidgetAnim, but isn't Transient!");
1344         Вызывает MessageLog.Error(*BindWidgetAnimTransientError.ToString(), WidgetAnimProperty)
1350 Если (BPGClass)
1352   Записывает в BPGClass->bCanCallInitializedWithoutPlayerContext значение WidgetBP->bCanCallInitializedWithoutPlayerContext
1355 Вызывает Super::FinishCompilingClass(Class)
1357 Вызывает CA_ASSUME(BPGClass)
1358 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [BPGClass](UWidgetBlueprintExtension* InExtension) { InExtension->FinishCompilingClass(BPGClass); })
```

<a id="sym-1111004"></a>

## FWidgetBlueprintCompilerContext::FinishCompilingClass::__anon091ab6890e02

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1125 · function

```
FWidgetBlueprintCompilerContext::FinishCompilingClass::__anon091ab6890e02(const UWidget* Widget)
```

Лямбда AST · строки 1125–1146

```
1125 Захват лямбды — [&]
1126 Если (const UNamedSlot* NamedSlot = Cast<UNamedSlot>(Widget))
1128   Вызывает NamedSlotsPerWidgetBlueprint.Add(Widget->GetFName())
1130   Ветка препроцессора — #if WITH_EDITOR
1131     Вызывает BPGClass->NamedSlotsWithID.Add(TPair<FName, FGuid>(Widget->GetFName(), NamedSlot->GetSlotGUID()))
1135     Если (NamedSlot->GetChildrenCount() > 0)
1137       Вызывает BPGClass->NamedSlotsWithContentInSameTree.Add(NamedSlot->GetFName())
1141   Если (NamedSlot->bExposeOnInstanceOnly)
1143     Вызывает BPGClass->InstanceNamedSlots.Add(Widget->GetFName())
```

<a id="sym-1111005"></a>

## FWidgetBlueprintCompilerContext::FinishCompilingClass::__anon091ab6890f02

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1162 · function

```
FWidgetBlueprintCompilerContext::FinishCompilingClass::__anon091ab6890f02(FName SlotName, UWidget* Content)
```

Лямбда AST · строки 1162–1165

```
1161 Захват лямбды — [BPGClass]
1164 Вызывает BPGClass->AvailableNamedSlots.Remove(SlotName)
```

<a id="sym-1111006"></a>

## FWidgetBlueprintCompilerContext::FinishCompilingClass::__anon091ab6891002

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1359 · function

```
FWidgetBlueprintCompilerContext::FinishCompilingClass::__anon091ab6891002(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 1359–1361

```
1358 Захват лямбды — [BPGClass]
1360 Вызывает InExtension->FinishCompilingClass(BPGClass)
```

<a id="sym-1111007"></a>

## FBlueprintCompilerLog::FBlueprintCompilerLog

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1367 · function

```
FBlueprintCompilerLog::FBlueprintCompilerLog(FCompilerResultsLog & InMessageLog,TSubclassOf<UUserWidget> InClassContext)
```

AST · строки 1367–1371

```
1368 Инициализирует — : MessageLog(InMessageLog) , ClassContext(InClassContext)
1370 Пустое тело функции.
```

<a id="sym-1111008"></a>

## FBlueprintCompilerLog::GetContextClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1373 · function

```
TSubclassOf<UUserWidget> FBlueprintCompilerLog::GetContextClass() const
```

AST · строки 1373–1376

```
1375 Возвращает ClassContext
```

<a id="sym-1111009"></a>

## FBlueprintCompilerLog::InternalLogMessage

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1378 · function

```
void FBlueprintCompilerLog::InternalLogMessage(TSharedRef<FTokenizedMessage> & InMessage)
```

Передаёт управление MessageLog.AddTokenizedMessage с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 1378–1381

```
1380 Вызывает MessageLog.AddTokenizedMessage(InMessage)
```

<a id="sym-1111010"></a>

## FWidgetBlueprintCompilerContext::ValidateWidgetAnimations

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1389 · function

```
void FWidgetBlueprintCompilerContext::ValidateWidgetAnimations()
```

AST · строки 1389–1418

```
1391 Объявляет — UWidgetBlueprintGeneratedClass* WidgetClass = NewWidgetBlueprintClass;
1392 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
1393 Объявляет — UUserWidget* UserWidget = WidgetClass->GetDefaultObject<UUserWidget>();
1394 Объявляет — FBlueprintCompilerLog BlueprintLog(MessageLog, WidgetClass);
1396 Объявляет — UWidgetTree* LatestWidgetTree = FWidgetBlueprintEditorUtils::FindLatestWidgetTree(WidgetBP, UserWidget);
1398 Перебор — for (const UWidgetAnimation* InAnimation : WidgetBP->Animations)
1400   Перебор — for (const FWidgetAnimationBinding& Binding : InAnimation->AnimationBindings)
1403     Объявляет — UObject* FoundObject = Binding.FindRuntimeObject(*LatestWidgetTree, *UserWidget, InAnimation, nullptr);
1406     Если (FoundObject == nullptr)
1408       Записывает в FoundObject значение Binding.FindRuntimeObject(*WidgetBP->WidgetTree, *UserWidget, InAnimation, nullptr)
1409       Если (FoundObject == nullptr)
1412         Объявляет — const FText AnimationNullTrackMessage = LOCTEXT("AnimationNullTrack", "UMG Animation '{0}' from '{1}' is trying to animate a non-existent widget through binding '{2}'. Please re-bind or delete this object from the animation.");
1413         Вызывает BlueprintLog.Warning(FText::Format(AnimationNullTrackMessage, InAnimation->GetDisplayName(), FText::FromString(UserWidget->GetClass()->GetName()), FText::FromName(Binding.WidgetName)))
```

<a id="sym-1111011"></a>

## FWidgetBlueprintCompilerContext::OnPostCDOCompiled

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1420 · function

```
void FWidgetBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & Context)
```

AST · строки 1420–1444

```
1422 Вызывает Super::OnPostCDOCompiled(Context)
1424 Если (Context.bIsSkeletonOnly)
1426   Завершает вызов без значения
1429 Вызывает WidgetToMemberVariableMap.Empty()
1430 Вызывает WidgetAnimToMemberVariableMap.Empty()
1431 Вызывает ParentWidgetToBindWidgetMap.Empty()
1433 Объявляет — UWidgetBlueprintGeneratedClass* WidgetClass = NewWidgetBlueprintClass;
1434 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
1436 Если (!Blueprint->bIsRegeneratingOnLoad && bIsFullCompile)
1438   Объявляет — FBlueprintCompilerLog BlueprintLog(MessageLog, WidgetClass);
1439   Вызывает WidgetClass->GetDefaultObject<UUserWidget>()->ValidateBlueprint(*WidgetBP->WidgetTree, BlueprintLog)
1440   Вызывает ValidateWidgetAnimations()
1443 Вызывает ValidateDesiredFocusWidgetName()
```

<a id="sym-1111012"></a>

## FWidgetBlueprintCompilerContext::ValidateDesiredFocusWidgetName

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1447 · function

```
void FWidgetBlueprintCompilerContext::ValidateDesiredFocusWidgetName()
```

AST · строки 1447–1482

```
1449 Если (UWidgetBlueprintGeneratedClass* WidgetClass = NewWidgetBlueprintClass)
1451   Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
1452   Объявляет — UUserWidget* UserWidgetCDO = WidgetClass->GetDefaultObject<UUserWidget>();
1453   Если (WidgetBP && UserWidgetCDO)
1455     Объявляет — FName DesiredFocusWidgetName = UserWidgetCDO->GetDesiredFocusWidgetName();
1457     Если (!DesiredFocusWidgetName.IsNone())
1460       Если (WidgetBP->WidgetTree->FindWidget(DesiredFocusWidgetName))
1462         Завершает вызов без значения
1466       Если (WidgetBP->WidgetTree->RootWidget)
1468         Объявляет — const UWidgetTree* LatestWidgetTree = FWidgetBlueprintEditorUtils::FindLatestWidgetTree(WidgetBP, UserWidgetCDO);
1469         Если (LatestWidgetTree->FindWidget(DesiredFocusWidgetName))
1471           Завершает вызов без значения
1475       Объявляет — FBlueprintCompilerLog BlueprintLog(MessageLog, WidgetClass);
1477       Объявляет — const FText InvalidDesiredFocusWidgetNameMessage = LOCTEXT("InvalidDesiredFocusWidgetName", "User Widget '{0}' Desired Focus is set to a non-existent widget '{1}'. Select a valid desired focus for this User Widget.");
1478       Вызывает BlueprintLog.Warning(FText::Format(InvalidDesiredFocusWidgetNameMessage, FText::FromString(UserWidgetCDO->GetClass()->GetName()), FText::FromName(DesiredFocusWidgetName)))
```

<a id="sym-1111013"></a>

## FWidgetBlueprintCompilerContext::EnsureProperGeneratedClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1484 · function

```
void FWidgetBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & TargetUClass)
```

AST · строки 1484–1491

```
1486 Если ( TargetUClass && !( (UObject*)TargetUClass )->IsA(UWidgetBlueprintGeneratedClass::StaticClass()) )
1488   Вызывает FKismetCompilerUtilities::ConsignToOblivion(TargetUClass, Blueprint->bIsRegeneratingOnLoad)
1489   Записывает в TargetUClass значение nullptr
```

<a id="sym-1111014"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1493 · function

```
void FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables()
```

AST · строки 1493–1595

```
1495 Вызывает Super::PopulateBlueprintGeneratedVariables()
1497 Вызывает ValidateAndFixUpVariableGuids()
1499 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
1503 Объявляет — TArray<UWidget*> SortedWidgets = WidgetBP->GetAllSourceWidgets();
1504 Вызывает SortedWidgets.Sort( []( const UWidget& Lhs, const UWidget& Rhs ) { return Rhs.GetFName().LexicalLess(Lhs.GetFName()); } )
1506 Перебор — for (UWidget* Widget : SortedWidgets)
1512   Объявляет — const bool bShouldGenerateVariable = Widget->bIsVariable || Widget->IsA<UNamedSlot>() || WidgetBP->Bindings.ContainsByPredicate([&Widget] (const FDelegateEditorBinding& Binding) { return Binding.ObjectName == Widget->GetName(); });
1518   Если (!bShouldGenerateVariable)
1520     Переходит к следующей итерации — continue;
1524   Объявляет — FObjectPropertyBase* ExistingProperty = WidgetBP->ParentClass ? CastField<FObjectPropertyBase>(WidgetBP->ParentClass->FindPropertyByName(Widget->GetFName())) : nullptr;
1525   Если (ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetProperty(ExistingProperty) && Widget->IsA(ExistingProperty->PropertyClass))
1529     Переходит к следующей итерации — continue;
1534   Объявляет — UClass* WidgetClass = Widget->GetClass();
1535   Если ( UBlueprintGeneratedClass* BPWidgetClass = Cast<UBlueprintGeneratedClass>(WidgetClass) )
1537     Записывает в WidgetClass значение BPWidgetClass->GetAuthoritativeClass()
1540   Вызывает ensure(WidgetBP->WidgetVariableNameToGuidMap.Contains(Widget->GetFName()))
1542   Объявляет — FBPVariableDescription WidgetVariableDesc;
1543   Записывает в WidgetVariableDesc.VarName значение Widget->GetFName()
1544   Записывает в WidgetVariableDesc.VarGuid значение WidgetBP->WidgetVariableNameToGuidMap.FindRef(Widget->GetFName())
1545   Записывает в WidgetVariableDesc.VarType значение FEdGraphPinType(UEdGraphSchema_K2::PC_Object, NAME_None, WidgetClass, EPinContainerType::None, false, FEdGraphTerminalType())
1546   Записывает в WidgetVariableDesc.FriendlyName значение Widget->IsGeneratedName() ? Widget->GetName() : Widget->GetLabelText().ToString()
1547   Записывает в WidgetVariableDesc.PropertyFlags значение (CPF_PersistentInstance | CPF_ExportObject | CPF_InstancedReference | CPF_RepSkip)
1550   Если (Widget->bIsVariable)
1552     Обновляет WidgetVariableDesc.PropertyFlags операцией |= с (CPF_BlueprintVisible | CPF_BlueprintReadOnly | CPF_DisableEditOnInstance)
1555     Объявляет — const FString& CategoryName = Widget->GetCategoryName();
1556     Вызывает WidgetVariableDesc.SetMetaData(TEXT("Category"), *(CategoryName.IsEmpty() ? WidgetBP->GetName() : CategoryName))
1559   Вызывает AddGeneratedVariable(MoveTemp(WidgetVariableDesc))
1565 Перебор — for (UWidgetAnimation* Animation : WidgetBP->Animations)
1568   Объявляет — FObjectPropertyBase* ExistingProperty = WidgetBP->ParentClass ? CastField<FObjectPropertyBase>(WidgetBP->ParentClass->FindPropertyByName(Animation->GetFName())) : nullptr;
1569   Если (ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(ExistingProperty) && ExistingProperty->PropertyClass->IsChildOf(UWidgetAnimation::StaticClass()))
1573     Переходит к следующей итерации — continue;
1576   Вызывает ensure(WidgetBP->WidgetVariableNameToGuidMap.Contains(Animation->GetFName()))
1577   Объявляет — FBPVariableDescription AnimVariableDesc;
1578   Записывает в AnimVariableDesc.VarName значение Animation->GetFName()
1579   Записывает в AnimVariableDesc.VarGuid значение WidgetBP->WidgetVariableNameToGuidMap.FindRef(Animation->GetFName())
1580   Записывает в AnimVariableDesc.VarType значение FEdGraphPinType(UEdGraphSchema_K2::PC_Object, NAME_None, Animation->GetClass(), EPinContainerType::None, true, FEdGraphTerminalType())
1581   Записывает в AnimVariableDesc.FriendlyName значение Animation->GetDisplayName().ToString()
1582   Записывает в AnimVariableDesc.PropertyFlags значение (CPF_Transient | CPF_BlueprintVisible | CPF_BlueprintReadOnly | CPF_RepSkip)
1583   Вызывает AnimVariableDesc.SetMetaData(TEXT("Category"), TEXT("Animations"))
1584   Вызывает ensure(!WidgetBP->GeneratedVariables.ContainsByPredicate([&AnimVariableDesc](const FBPVariableDescription& VariableDescription) { return VariableDescription.VarName == AnimVariableDesc.VarName; }))
1585   Вызывает ensure(!AnimVariableDesc.VarGuid.IsValid() || !WidgetBP->GeneratedVariables.ContainsByPredicate([&AnimVariableDesc](const FBPVariableDescription& VariableDescription) { return VariableDescription.VarGuid.IsValid() && VariableDescription.VarGuid == AnimVariableDesc.VarGuid; }))
1586   Вызывает AddGeneratedVariable(MoveTemp(AnimVariableDesc))
1590 Объявляет — FWidgetBlueprintCompilerContext* Self = this;
1591 Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [Self](UWidgetBlueprintExtension* InExtension) { InExtension->PopulateGeneratedVariables(FPopulateGeneratedVariablesContext(*Self)); })
```

<a id="sym-1111015"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891102

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1504 · function

```
FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891102( const UWidget& Lhs, const UWidget& Rhs )
```

Лямбда AST · строки 1504–1504

```
1504 Захват лямбды — []
1504 Возвращает Rhs.GetFName().LexicalLess(Lhs.GetFName())
```

<a id="sym-1111016"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891202

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1514 · function

```
FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891202(const FDelegateEditorBinding& Binding)
```

Лямбда AST · строки 1514–1516

```
1514 Захват лямбды — [&Widget]
1515 Возвращает Binding.ObjectName == Widget->GetName()
```

<a id="sym-1111017"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891302

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1584 · function

```
FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891302(const FBPVariableDescription& VariableDescription)
```

Лямбда AST · строки 1584–1584

```
1584 Захват лямбды — [&AnimVariableDesc]
1584 Возвращает VariableDescription.VarName == AnimVariableDesc.VarName
```

<a id="sym-1111018"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891402

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1585 · function

```
FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891402(const FBPVariableDescription& VariableDescription)
```

Лямбда AST · строки 1585–1585

```
1585 Захват лямбды — [&AnimVariableDesc]
1585 Возвращает VariableDescription.VarGuid.IsValid() && VariableDescription.VarGuid == AnimVariableDesc.VarGuid
```

<a id="sym-1111019"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891502

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1592 · function

```
FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables::__anon091ab6891502(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 1592–1594

```
1591 Захват лямбды — [Self]
1593 Вызывает InExtension->PopulateGeneratedVariables(FPopulateGeneratedVariablesContext(*Self))
```

<a id="sym-1111020"></a>

## FWidgetBlueprintCompilerContext::SpawnNewClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1597 · function

```
void FWidgetBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

AST · строки 1597–1611

```
1599 Записывает в NewWidgetBlueprintClass значение FindObject<UWidgetBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName)
1601 Если ( NewWidgetBlueprintClass == nullptr )
1603   Записывает в NewWidgetBlueprintClass значение NewObject<UWidgetBlueprintGeneratedClass>(Blueprint->GetOutermost(), FName(*NewClassName), RF_Public | RF_Transactional)
1605 Иначе
1608   Вызывает FBlueprintCompileReinstancer::Create(NewWidgetBlueprintClass)
1610 Записывает в NewClass значение NewWidgetBlueprintClass
```

<a id="sym-1111021"></a>

## FWidgetBlueprintCompilerContext::OnNewClassSet

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1613 · function

```
void FWidgetBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

AST · строки 1613–1616

```
1615 Записывает в NewWidgetBlueprintClass значение CastChecked<UWidgetBlueprintGeneratedClass>(ClassToUse)
```

<a id="sym-1111022"></a>

## FWidgetBlueprintCompilerContext::PrecompileFunction

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1618 · function

```
void FWidgetBlueprintCompilerContext::PrecompileFunction(FKismetFunctionContext & Context,EInternalCompilerFlags InternalFlags)
```

AST · строки 1618–1623

```
1620 Вызывает Super::PrecompileFunction(Context, InternalFlags)
1622 Вызывает VerifyEventReplysAreNotEmpty(Context)
```

<a id="sym-1111023"></a>

## FWidgetBlueprintCompilerContext::VerifyEventReplysAreNotEmpty

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1625 · function

```
void FWidgetBlueprintCompilerContext::VerifyEventReplysAreNotEmpty(FKismetFunctionContext & Context)
```

AST · строки 1625–1647

```
1627 Объявляет — TArray<UK2Node_FunctionResult*> FunctionResults;
1628 Вызывает Context.SourceGraph->GetNodesOfClass<UK2Node_FunctionResult>(FunctionResults)
1630 Объявляет — UScriptStruct* EventReplyStruct = FEventReply::StaticStruct();
1631 Объявляет — FEdGraphPinType EventReplyPinType(UEdGraphSchema_K2::PC_Struct, NAME_None, EventReplyStruct, EPinContainerType::None, /*bIsReference =*/false, /*InValueTerminalType =*/FEdGraphTerminalType());
1633 Перебор — for ( UK2Node_FunctionResult* FunctionResult : FunctionResults )
1635   Перебор — for ( UEdGraphPin* ReturnPin : FunctionResult->Pins )
1637     Если ( ReturnPin->PinType == EventReplyPinType )
1639       Объявляет — const bool IsUnconnectedEventReply = ReturnPin->Direction == EEdGraphPinDirection::EGPD_Input && ReturnPin->LinkedTo.Num() == 0;
1640       Если ( IsUnconnectedEventReply )
1642         Вызывает MessageLog.Warning(*LOCTEXT("MissingEventReply_Warning", "Event Reply @@ should not be empty.  Return a reply such as Handled or Unhandled.").ToString(), ReturnPin)
```

<a id="sym-1111024"></a>

## FWidgetBlueprintCompilerContext::ValidateGeneratedClass

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1649 · function

```
bool FWidgetBlueprintCompilerContext::ValidateGeneratedClass(UBlueprintGeneratedClass * Class)
```

AST · строки 1649–1665

```
1651 Объявляет — const bool bSuperResult = Super::ValidateGeneratedClass(Class);
1652 Объявляет — const bool bResult = UWidgetBlueprint::ValidateGeneratedClass(Class);
1654 Объявляет — UWidgetBlueprintGeneratedClass* WidgetClass = Cast<UWidgetBlueprintGeneratedClass>(Class);
1655 Объявляет — bool bExtension = WidgetClass != nullptr;
1656 Если (bExtension)
1658   Вызывает UWidgetBlueprintExtension::ForEachExtension(WidgetBlueprint(), [&bExtension, WidgetClass](UWidgetBlueprintExtension* InExtension) { bExtension = InExtension->ValidateGeneratedClass(WidgetClass) && bExtension; })
1664 Возвращает bSuperResult && bResult && bExtension
```

<a id="sym-1111025"></a>

## FWidgetBlueprintCompilerContext::ValidateGeneratedClass::__anon091ab6891602

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1659 · function

```
FWidgetBlueprintCompilerContext::ValidateGeneratedClass::__anon091ab6891602(UWidgetBlueprintExtension* InExtension)
```

Лямбда AST · строки 1659–1661

```
1658 Захват лямбды — [&bExtension, WidgetClass]
1660 Записывает в bExtension значение InExtension->ValidateGeneratedClass(WidgetClass) && bExtension
```

<a id="sym-1111026"></a>

## FWidgetBlueprintCompilerContext::AddExtension

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1667 · function

```
void FWidgetBlueprintCompilerContext::AddExtension(UWidgetBlueprintGeneratedClass * Class,UWidgetBlueprintGeneratedClassExtension * Extension)
```

AST · строки 1667–1672

```
1669 Вызывает check(Class)
1670 Вызывает check(Extension)
1671 Вызывает Class->Extensions.Add(Extension)
```

<a id="sym-1111027"></a>

## FWidgetBlueprintCompilerContext::AddGeneratedVariable

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1674 · function

```
void FWidgetBlueprintCompilerContext::AddGeneratedVariable(FBPVariableDescription && VariableDescription) const
```

AST · строки 1674–1683

```
1676 Объявляет — UWidgetBlueprint* WidgetBP = WidgetBlueprint();
1677 Вызывает ensureAlwaysMsgf(!WidgetBP->GeneratedVariables.ContainsByPredicate([&VariableDescription](const FBPVariableDescription& TestVar) { return TestVar.VarName == VariableDescription.VarName; }), TEXT("Widget Blueprint [%s] already contains generated variable with name [%s]"), *GetNameSafe(WidgetBP), *VariableDescription.VarName.ToString())
1679 Вызывает ensureAlwaysMsgf(!VariableDescription.VarGuid.IsValid() || !WidgetBP->GeneratedVariables.ContainsByPredicate([&VariableDescription](const FBPVariableDescription& TestVar) { return TestVar.VarGuid.IsValid() && TestVar.VarGuid == VariableDescription.VarGuid; }), TEXT("Attempting to add generated variable [%s] to Widget Blueprint [%s] that has the same GUID as another variable"), *VariableDescription.VarName.ToString(), *GetNameSafe(WidgetBP))
1682 Вызывает WidgetBP->GeneratedVariables.Emplace(MoveTemp(VariableDescription))
```

<a id="sym-1111028"></a>

## FWidgetBlueprintCompilerContext::AddGeneratedVariable::__anon091ab6891702

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1677 · function

```
FWidgetBlueprintCompilerContext::AddGeneratedVariable::__anon091ab6891702(const FBPVariableDescription& TestVar)
```

Лямбда AST · строки 1677–1677

```
1677 Захват лямбды — [&VariableDescription]
1677 Возвращает TestVar.VarName == VariableDescription.VarName
```

<a id="sym-1111029"></a>

## FWidgetBlueprintCompilerContext::AddGeneratedVariable::__anon091ab6891802

Source/Editor/UMGEditor/Private/WidgetBlueprintCompiler.cpp, строка 1679 · function

```
FWidgetBlueprintCompilerContext::AddGeneratedVariable::__anon091ab6891802(const FBPVariableDescription& TestVar)
```

Лямбда AST · строки 1679–1679

```
1679 Захват лямбды — [&VariableDescription]
1679 Возвращает TestVar.VarGuid.IsValid() && TestVar.VarGuid == VariableDescription.VarGuid
```

<a id="sym-1111030"></a>

## FWidgetBlueprintEditor::FWidgetBlueprintEditor

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 110 · function

```
FWidgetBlueprintEditor::FWidgetBlueprintEditor()
```

AST · строки 110–130

```
111 Инициализирует — : PreviewScene(FPreviewScene::ConstructionValues().AllowAudioPlayback(true).ShouldSimulatePhysics(true)) , PreviewBlueprint(nullptr) , bIsSimulateEnabled(false) , bIsRealTime(true) , bIsSequencerDrawerOpen(false) , bRefreshGeneratedClassAnimations(false) , bUpdatingSequencerSelection(false) , bUpdatingExternalSelection(false) , bIsPreviewWidgetSelected(false)
121 Вызывает PreviewScene.GetWorld()->SetBegunPlay(false)
124 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>( "Sequencer" );
126 Объявляет — int32 NewIndex = SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates().Add( FAssetEditorExtender::CreateRaw(this, &FWidgetBlueprintEditor::GetAddTrackSequencerExtender));
128 Записывает в SequencerAddTrackExtenderHandle значение SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates()[NewIndex].GetHandle()
```

<a id="sym-1111031"></a>

## FWidgetBlueprintEditor::~FWidgetBlueprintEditor

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 132 · function

```
FWidgetBlueprintEditor::~FWidgetBlueprintEditor()
```

AST · строки 132–168

```
134 Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintObj();
135 Если ( Blueprint )
137   Вызывает Blueprint->OnChanged().RemoveAll(this)
138   Вызывает Blueprint->OnCompiled().RemoveAll(this)
141 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
143 Перебор — for (TWeakPtr<ISequencer> SequencerPtr : Sequencers)
145   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
147     Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
148     Вызывает Sequencer->OnMovieSceneBindingsPasted().RemoveAll(this)
149     Вызывает Sequencer->Close()
150     Вызывает Sequencer.Reset()
155 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
156 Вызывает SequencerModule.GetAddTrackMenuExtensibilityManager()->GetExtenderDelegates().RemoveAll([this](const FAssetEditorExtender& Extender) { return SequencerAddTrackExtenderHandle == Extender.GetHandle(); })
161 Если (Blueprint)
163   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
165     Вызывает AssetEditorSubsystem->GetDebugObjectDelegateForClass(Blueprint->GeneratedClass)->RemoveAll(this)
```

<a id="sym-1111032"></a>

## FWidgetBlueprintEditor::~FWidgetBlueprintEditor::__anon83b5b6d50102

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 157 · function

```
FWidgetBlueprintEditor::~FWidgetBlueprintEditor::__anon83b5b6d50102(const FAssetEditorExtender& Extender)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [this]
158 Возвращает SequencerAddTrackExtenderHandle == Extender.GetHandle()
```

<a id="sym-1111033"></a>

## FWidgetBlueprintEditor::InitWidgetBlueprintEditor

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 170 · function

```
void FWidgetBlueprintEditor::InitWidgetBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode)
```

AST · строки 170–260

```
172 Записывает в bShowDashedOutlines значение GetDefault<UWidgetDesignerSettings>()->bShowOutlines
173 Записывает в bRespectLocks значение GetDefault<UWidgetDesignerSettings>()->bRespectLocks
175 Объявляет — TSharedPtr<FWidgetBlueprintEditor> ThisPtr(SharedThis(this));
177 Записывает в PaletteViewModel значение MakeShared<FPaletteViewModel>(ThisPtr)
178 Вызывает PaletteViewModel->RegisterToEvents()
180 Записывает в LibraryViewModel значение MakeShared<FLibraryViewModel>(ThisPtr)
181 Вызывает LibraryViewModel->RegisterToEvents()
183 Записывает в WidgetToolbar значение MakeShared<FWidgetBlueprintEditorToolbar>(ThisPtr)
185 Вызывает BindToolkitCommands()
187 Вызывает InitBlueprintEditor(Mode, InitToolkitHost, InBlueprints, bShouldOpenInDefaultsMode)
190 Объявляет — TSharedPtr<SDockTab> CompileResultsTab = GetToolkitHost()->GetTabManager()->FindExistingLiveTab(FBlueprintEditorTabs::CompilerResultsID);
191 Если (CompileResultsTab)
193   Вызывает CompileResultsTab->RequestCloseTab()
197 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &FWidgetBlueprintEditor::OnObjectsReplaced)
200 Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintObj();
202 Вызывает UpdatePreview(GetWidgetBlueprintObj(), true)
204 Записывает в DesignerCommandList значение MakeShared<FUICommandList>()
206 Вызывает DesignerCommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::DeleteSelectedWidgets), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanDeleteSelectedWidgets) )
211 Вызывает DesignerCommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CopySelectedWidgets), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanCopySelectedWidgets) )
216 Вызывает DesignerCommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CutSelectedWidgets), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanCutSelectedWidgets) )
221 Вызывает DesignerCommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::PasteWidgets), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanPasteWidgets) )
226 Вызывает DesignerCommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::DuplicateSelectedWidgets), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanDuplicateSelectedWidgets) )
231 Вызывает DesignerCommandList->MapAction(FGraphEditorCommands::Get().FindReferences, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::OnFindWidgetReferences, false, EGetFindReferenceSearchStringFlags::Legacy), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanFindWidgetReferences))
235 Вызывает DesignerCommandList->MapAction(FGraphEditorCommands::Get().FindReferencesByNameLocal, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::OnFindWidgetReferences, false, EGetFindReferenceSearchStringFlags::None), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanFindWidgetReferences))
239 Вызывает DesignerCommandList->MapAction(FGraphEditorCommands::Get().FindReferencesByNameGlobal, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::OnFindWidgetReferences, true, EGetFindReferenceSearchStringFlags::None), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanFindWidgetReferences))
243 Вызывает DesignerCommandList->MapAction(FGraphEditorCommands::Get().FindReferencesByClassMemberLocal, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::OnFindWidgetReferences, false, EGetFindReferenceSearchStringFlags::UseSearchSyntax), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanFindWidgetReferences))
247 Вызывает DesignerCommandList->MapAction(FGraphEditorCommands::Get().FindReferencesByClassMemberGlobal, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::OnFindWidgetReferences, true, EGetFindReferenceSearchStringFlags::UseSearchSyntax), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanFindWidgetReferences))
251 Объявляет — TSharedPtr<class IToolkitHost> PinnedToolkitHost = ToolkitHost.Pin();
252 Вызывает check(PinnedToolkitHost.IsValid())
253 Записывает в ModeUILayer значение MakeShared<FWidgetEditorModeUILayer>(PinnedToolkitHost.Get())
255 Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
257   Вызывает AssetEditorSubsystem->GetDebugObjectDelegateForClass(Blueprint->GeneratedClass) ->AddSP(this, &FWidgetBlueprintEditor::OnDebugObjectAccess)
```

<a id="sym-1111034"></a>

## FWidgetBlueprintEditor::InitalizeExtenders

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 262 · function

```
void FWidgetBlueprintEditor::InitalizeExtenders()
```

AST · строки 262–279

```
264 Вызывает Super::InitalizeExtenders()
266 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
267 Вызывает AddMenuExtender(UMGEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
269 Вызывает AddMenuExtender(CreateMenuExtender())
271 Объявляет — TArrayView<IUMGEditorModule::FWidgetEditorToolbarExtender> ToolbarExtenderDelegates = UMGEditorModule.GetAllWidgetEditorToolbarExtenders();
272 Перебор — for (auto& ToolbarExtenderDelegate : ToolbarExtenderDelegates)
274   Если (ToolbarExtenderDelegate.IsBound())
276     Вызывает AddToolbarExtender(ToolbarExtenderDelegate.Execute(GetToolkitCommands(), SharedThis(this)))
```

<a id="sym-1111035"></a>

## FWidgetBlueprintEditor::CreateMenuExtender

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 281 · function

```
TSharedPtr<FExtender> FWidgetBlueprintEditor::CreateMenuExtender()
```

AST · строки 281–305

```
283 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShareable(new FExtender);
286 Вызывает MenuExtender->AddMenuExtension( "FileLoadAndSave", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FWidgetBlueprintEditor::FillFileMenu))
292 Вызывает MenuExtender->AddMenuExtension( "AssetEditorActions", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FWidgetBlueprintEditor::FillAssetMenu))
298 Вызывает MenuExtender->AddMenuExtension( "FileLoadAndSave", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FWidgetBlueprintEditor::CustomizeWidgetCompileOptions))
304 Возвращает MenuExtender
```

<a id="sym-1111036"></a>

## FWidgetBlueprintEditor::FillFileMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 307 · function

```
void FWidgetBlueprintEditor::FillFileMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 307–316

```
309 Вызывает MenuBuilder.BeginSection(TEXT("Import/Export"), LOCTEXT("Import/Export", "Import/Export"))
310 Вызывает MenuBuilder.AddMenuEntry(FUMGEditorCommands::Get().ExportAsPNG)
311 Вызывает MenuBuilder.EndSection()
313 Вызывает MenuBuilder.BeginSection(TEXT("WidgetBlueprint"), LOCTEXT("WidgetBlueprint", "Widget Blueprint"))
314 Вызывает MenuBuilder.AddMenuEntry(FUMGEditorCommands::Get().CreateNativeBaseClass)
315 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1111037"></a>

## FWidgetBlueprintEditor::FillAssetMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 318 · function

```
void FWidgetBlueprintEditor::FillAssetMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 318–324

```
320 Вызывает MenuBuilder.BeginSection(TEXT("Thumbnail"), LOCTEXT("Thumbnail", "Thumbnail"))
321 Вызывает MenuBuilder.AddMenuEntry(FUMGEditorCommands::Get().SetImageAsThumbnail)
322 Вызывает MenuBuilder.AddMenuEntry(FUMGEditorCommands::Get().ClearCustomThumbnail)
323 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1111038"></a>

## FWidgetBlueprintEditor::CustomizeWidgetCompileOptions

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 326 · function

```
void FWidgetBlueprintEditor::CustomizeWidgetCompileOptions(FMenuBuilder & InMenuBuilder)
```

AST · строки 326–337

```
328 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("CreateCompileTab", "Create Compile Tab"), LOCTEXT("CreateCompileTab_ToolTip", "Displays Compile tab when hidden based on compilation results."), FNewMenuDelegate::CreateStatic(&FWidgetBlueprintEditor::AddCreateCompileTabSubMenu))
333 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("DismissCompileTab", "Dismiss Compile Tab"), LOCTEXT("DismissCompileTab_ToolTip", "Dismisses compile tab based on compilation results."), FNewMenuDelegate::CreateStatic(&FWidgetBlueprintEditor::AddDismissCompileTabSubMenu))
```

<a id="sym-1111039"></a>

## FWidgetBlueprintEditor::AddCreateCompileTabSubMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 339 · function

```
void FWidgetBlueprintEditor::AddCreateCompileTabSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 339–346

```
341 Объявляет — const FUMGEditorCommands& Commands = FUMGEditorCommands::Get();
342 Вызывает InMenuBuilder.AddMenuEntry(Commands.CreateOnCompile_ErrorsAndWarnings)
343 Вызывает InMenuBuilder.AddMenuEntry(Commands.CreateOnCompile_Errors)
344 Вызывает InMenuBuilder.AddMenuEntry(Commands.CreateOnCompile_Warnings)
345 Вызывает InMenuBuilder.AddMenuEntry(Commands.CreateOnCompile_Never)
```

<a id="sym-1111040"></a>

## FWidgetBlueprintEditor::AddDismissCompileTabSubMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 348 · function

```
void FWidgetBlueprintEditor::AddDismissCompileTabSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 348–355

```
350 Объявляет — const FUMGEditorCommands& Commands = FUMGEditorCommands::Get();
351 Вызывает InMenuBuilder.AddMenuEntry(Commands.DismissOnCompile_ErrorsAndWarnings)
352 Вызывает InMenuBuilder.AddMenuEntry(Commands.DismissOnCompile_Errors)
353 Вызывает InMenuBuilder.AddMenuEntry(Commands.DismissOnCompile_Warnings)
354 Вызывает InMenuBuilder.AddMenuEntry(Commands.DismissOnCompile_Never)
```

<a id="sym-1111041"></a>

## FWidgetBlueprintEditor::BindToolkitCommands

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 357 · function

```
void FWidgetBlueprintEditor::BindToolkitCommands()
```

AST · строки 357–421

```
359 Вызывает FUMGEditorCommands::Register()
361 Вызывает GetToolkitCommands()->MapAction(FUMGEditorCommands::Get().CreateNativeBaseClass, FUIAction( FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::OpenCreateNativeBaseClassDialog), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CanCreateNativeBaseClass), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &FWidgetBlueprintEditor::IsCreateNativeBaseClassVisible) ) )
370 Вызывает GetToolkitCommands()->MapAction(FUMGEditorCommands::Get().ExportAsPNG, FUIAction( FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::TakeSnapshot), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::IsPreviewWidgetInitialized) ) )
377 Вызывает GetToolkitCommands()->MapAction(FUMGEditorCommands::Get().SetImageAsThumbnail, FUIAction( FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::CaptureThumbnail) ) )
383 Вызывает GetToolkitCommands()->MapAction(FUMGEditorCommands::Get().ClearCustomThumbnail, FUIAction( FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::ClearThumbnail), FCanExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::IsImageUsedAsThumbnail) ) )
390 Вызывает GetToolkitCommands()->MapAction(FUMGEditorCommands::Get().OpenAnimDrawer, FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::ToggleAnimDrawer) )
394 Объявляет — auto MapCreateOnCompileAction = [&](const TSharedPtr<FUICommandInfo>& InUICommand, EDisplayOnCompile InCreateOnCompile) { ToolkitCommands->MapAction( InUICommand, FExecuteAction::CreateStatic(&FWidgetBlueprintEditor::SetCreateOnCompileSetting, InCreateOnCompile), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FWidgetBlueprintEditor::IsCreateOnCompileSet, InCreateOnCompile) ); };
403 Вызывает MapCreateOnCompileAction(FUMGEditorCommands::Get().CreateOnCompile_ErrorsAndWarnings, EDisplayOnCompile::DoC_ErrorsOrWarnings)
404 Вызывает MapCreateOnCompileAction(FUMGEditorCommands::Get().CreateOnCompile_Errors, EDisplayOnCompile::DoC_ErrorsOnly)
405 Вызывает MapCreateOnCompileAction(FUMGEditorCommands::Get().CreateOnCompile_Warnings, EDisplayOnCompile::DoC_WarningsOnly)
406 Вызывает MapCreateOnCompileAction(FUMGEditorCommands::Get().CreateOnCompile_Never, EDisplayOnCompile::DoC_Never)
408 Объявляет — auto MapDismissOnCompileAction = [&](const TSharedPtr<FUICommandInfo>& InUICommand, EDisplayOnCompile InDismissOnCompile) { ToolkitCommands->MapAction( InUICommand, FExecuteAction::CreateStatic(&FWidgetBlueprintEditor::SetDismissOnCompileSetting, InDismissOnCompile), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FWidgetBlueprintEditor::IsDismissOnCompileSet, InDismissOnCompile) ); };
417 Вызывает MapDismissOnCompileAction(FUMGEditorCommands::Get().DismissOnCompile_ErrorsAndWarnings, EDisplayOnCompile::DoC_ErrorsOrWarnings)
418 Вызывает MapDismissOnCompileAction(FUMGEditorCommands::Get().DismissOnCompile_Errors, EDisplayOnCompile::DoC_ErrorsOnly)
419 Вызывает MapDismissOnCompileAction(FUMGEditorCommands::Get().DismissOnCompile_Warnings, EDisplayOnCompile::DoC_WarningsOnly)
420 Вызывает MapDismissOnCompileAction(FUMGEditorCommands::Get().DismissOnCompile_Never, EDisplayOnCompile::DoC_Never)
```

<a id="sym-1111042"></a>

## FWidgetBlueprintEditor::BindToolkitCommands::__anon83b5b6d50202

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 395 · function

```
FWidgetBlueprintEditor::BindToolkitCommands::__anon83b5b6d50202(const TSharedPtr<FUICommandInfo>& InUICommand, EDisplayOnCompile InCreateOnCompile)
```

Лямбда AST · строки 395–402

```
394 Захват лямбды — [&]
396 Вызывает ToolkitCommands->MapAction( InUICommand, FExecuteAction::CreateStatic(&FWidgetBlueprintEditor::SetCreateOnCompileSetting, InCreateOnCompile), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FWidgetBlueprintEditor::IsCreateOnCompileSet, InCreateOnCompile) )
```

<a id="sym-1111043"></a>

## FWidgetBlueprintEditor::BindToolkitCommands::__anon83b5b6d50302

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 409 · function

```
FWidgetBlueprintEditor::BindToolkitCommands::__anon83b5b6d50302(const TSharedPtr<FUICommandInfo>& InUICommand, EDisplayOnCompile InDismissOnCompile)
```

Лямбда AST · строки 409–416

```
408 Захват лямбды — [&]
410 Вызывает ToolkitCommands->MapAction( InUICommand, FExecuteAction::CreateStatic(&FWidgetBlueprintEditor::SetDismissOnCompileSetting, InDismissOnCompile), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FWidgetBlueprintEditor::IsDismissOnCompileSet, InDismissOnCompile) )
```

<a id="sym-1111044"></a>

## FWidgetBlueprintEditor::TakeSnapshot

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 423 · function

```
void FWidgetBlueprintEditor::TakeSnapshot()
```

AST · строки 423–466

```
425 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
426 Если (DesktopPlatform)
428   Объявляет — TSharedPtr<SWindow> ParentWindow = FGlobalTabmanager::Get()->GetRootWindow();
429   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(ParentWindow);
430   Объявляет — TArray<FString> SaveFilenames;
431   Объявляет — const bool bOpened = DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("ExportWidgetBlueprintDialogTitle", "Save Widget Blueprint Screenshot").ToString(), FPaths::GameAgnosticSavedDir(), TEXT(""), TEXT("PNG (*.png)|*.png"), EFileDialogFlags::None, SaveFilenames );
440   Если (SaveFilenames.Num() > 0)
442     Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*SaveFilenames[0]));
443     Если (Ar)
445       Объявляет — TSharedPtr<SWidget> WindowContent;
446       Объявляет — UUserWidget* PreviewWidget = GetPreview();
448       Объявляет — UTextureRenderTarget2D* RenderTarget2D = NewObject<UTextureRenderTarget2D>();
449       Объявляет — TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> ScaleAndOffset = FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTarget(PreviewWidget, RenderTarget2D);
451       Если (!ScaleAndOffset.IsSet())
453         Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("ExportWidgetBlueprint_ImageSourceFailedToCreate", "ExportWidgetBlueprint: Failed to create image source."))
454         Завершает вызов без значения
457       Объявляет — FBufferArchive Buffer;
458       Объявляет — bool bSuccess = FImageUtils::ExportRenderTarget2DAsPNG(RenderTarget2D, Buffer);
459       Если (bSuccess)
461         Вызывает Ar->Serialize(const_cast<uint8*>(Buffer.GetData()), Buffer.Num())
```

<a id="sym-1111045"></a>

## FWidgetBlueprintEditor::CaptureThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 468 · function

```
void FWidgetBlueprintEditor::CaptureThumbnail()
```

AST · строки 468–494

```
470 Объявляет — TSharedPtr<SWidget> WindowContent;
471 Объявляет — UUserWidget* PreviewWidget = GetPreview();
473 Если (!PreviewWidget)
475   Завершает вызов без значения
478 Объявляет — UTextureRenderTarget2D* RenderTarget2D = NewObject<UTextureRenderTarget2D>();
479 Объявляет — TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> ScaleAndOffset = FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(PreviewWidget, RenderTarget2D, FVector2D(256.f, 256.f), TOptional<FVector2D>(), EThumbnailPreviewSizeMode::MatchDesignerMode);
481 Если (!ScaleAndOffset.IsSet())
483   Завершает вызов без значения
486 Объявляет — FImage Image;
487 Если ( !FImageUtils::GetRenderTargetImage(RenderTarget2D,Image) )
489   Завершает вызов без значения
492 Объявляет — UTexture2D* ThumbnailTexture = FImageUtils::CreateTexture2DFromImage(Image);
493 Вызывает FWidgetBlueprintEditorUtils::SetTextureAsAssetThumbnail(GetWidgetBlueprintObj(), ThumbnailTexture)
```

<a id="sym-1111046"></a>

## FWidgetBlueprintEditor::ClearThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 496 · function

```
void FWidgetBlueprintEditor::ClearThumbnail()
```

AST · строки 496–499

```
498 Записывает в GetWidgetBlueprintObj()->ThumbnailImage значение nullptr
```

<a id="sym-1111047"></a>

## FWidgetBlueprintEditor::IsImageUsedAsThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 501 · function

```
bool FWidgetBlueprintEditor::IsImageUsedAsThumbnail()
```

AST · строки 501–504

```
503 Возвращает GetWidgetBlueprintObj()->ThumbnailImage != nullptr
```

<a id="sym-1111048"></a>

## FWidgetBlueprintEditor::IsPreviewWidgetInitialized

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 506 · function

```
bool FWidgetBlueprintEditor::IsPreviewWidgetInitialized()
```

AST · строки 506–509

```
508 Возвращает GetPreview() != nullptr
```

<a id="sym-1111049"></a>

## FWidgetBlueprintEditor::GetToolkitContextFName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 511 · function

```
FName FWidgetBlueprintEditor::GetToolkitContextFName() const
```

Возвращает результат GetToolkitFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает GetToolkitFName()
```

<a id="sym-1111050"></a>

## FWidgetBlueprintEditor::GetToolkitFName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 516 · function

```
FName FWidgetBlueprintEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "WidgetBlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает FName("WidgetBlueprintEditor")
```

<a id="sym-1111051"></a>

## FWidgetBlueprintEditor::GetBaseToolkitName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 521 · function

```
FText FWidgetBlueprintEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Widget Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает LOCTEXT("AppLabel", "Widget Editor")
```

<a id="sym-1111052"></a>

## FWidgetBlueprintEditor::GetWorldCentricTabPrefix

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 526 · function

```
FString FWidgetBlueprintEditor::GetWorldCentricTabPrefix() const
```

AST · строки 526–529

```
528 Возвращает LOCTEXT("WorldCentricTabPrefix", "Widget Editor ").ToString()
```

<a id="sym-1111053"></a>

## FWidgetBlueprintEditor::GetWorldCentricTabColorScale

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 531 · function

```
FLinearColor FWidgetBlueprintEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.25f, 0.35f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает FLinearColor(0.3f, 0.25f, 0.35f, 0.5f)
```

<a id="sym-1111054"></a>

## FWidgetBlueprintEditor::InitToolMenuContext

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 536 · function

```
void FWidgetBlueprintEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 536–543

```
538 Вызывает Super::InitToolMenuContext(MenuContext)
540 Объявляет — UWidgetBlueprintToolMenuContext* Context = NewObject<UWidgetBlueprintToolMenuContext>();
541 Записывает в Context->WidgetBlueprintEditor значение SharedThis(this)
542 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-1111055"></a>

## FWidgetBlueprintEditor::SetCreateOnCompileSetting

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 545 · function

```
void FWidgetBlueprintEditor::SetCreateOnCompileSetting(EDisplayOnCompile InCreateOnCompile)
```

AST · строки 545–550

```
547 Объявляет — UWidgetDesignerSettings* Settings = GetMutableDefault<UWidgetDesignerSettings>();
548 Записывает в Settings->CreateOnCompile значение InCreateOnCompile
549 Вызывает Settings->SaveConfig()
```

<a id="sym-1111056"></a>

## FWidgetBlueprintEditor::SetDismissOnCompileSetting

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 552 · function

```
void FWidgetBlueprintEditor::SetDismissOnCompileSetting(EDisplayOnCompile InDismissOnCompile)
```

AST · строки 552–557

```
554 Объявляет — UWidgetDesignerSettings* Settings = GetMutableDefault<UWidgetDesignerSettings>();
555 Записывает в Settings->DismissOnCompile значение InDismissOnCompile
556 Вызывает Settings->SaveConfig()
```

<a id="sym-1111057"></a>

## FWidgetBlueprintEditor::IsCreateOnCompileSet

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 559 · function

```
bool FWidgetBlueprintEditor::IsCreateOnCompileSet(EDisplayOnCompile InCreateOnCompile)
```

AST · строки 559–563

```
561 Объявляет — const UWidgetDesignerSettings* Settings = GetDefault<UWidgetDesignerSettings>();
562 Возвращает Settings->CreateOnCompile == InCreateOnCompile
```

<a id="sym-1111058"></a>

## FWidgetBlueprintEditor::IsDismissOnCompileSet

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 565 · function

```
bool FWidgetBlueprintEditor::IsDismissOnCompileSet(EDisplayOnCompile InDismissOnCompile)
```

AST · строки 565–569

```
567 Объявляет — const UWidgetDesignerSettings* Settings = GetDefault<UWidgetDesignerSettings>();
568 Возвращает Settings->DismissOnCompile == InDismissOnCompile
```

<a id="sym-1111059"></a>

## FWidgetBlueprintEditor::OpenCreateNativeBaseClassDialog

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 571 · function

```
void FWidgetBlueprintEditor::OpenCreateNativeBaseClassDialog()
```

AST · строки 571–581

```
573 Вызывает FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .DefaultClassPrefix(TEXT("")) .DefaultClassName(GetWidgetBlueprintObj()->GetName() + TEXT("Base")) .ParentClass(GetWidgetBlueprintObj()->ParentClass) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow()) .OnAddedToProject(FOnAddedToProject::CreateSP(this, &FWidgetBlueprintEditor::OnCreateNativeBaseClassSuccessfully)) )
```

<a id="sym-1111060"></a>

## FWidgetBlueprintEditor::OnCreateNativeBaseClassSuccessfully

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 583 · function

```
void FWidgetBlueprintEditor::OnCreateNativeBaseClassSuccessfully(const FString & InClassName,const FString & InClassPath,const FString & InModuleName)
```

AST · строки 583–590

```
585 Объявляет — UClass* NewNativeClass = FindObject<UClass>(FTopLevelAssetPath(*InClassPath, *InClassName));
586 Если (NewNativeClass)
588   Вызывает ReparentBlueprint_NewParentChosen(NewNativeClass)
```

<a id="sym-1111061"></a>

## FWidgetBlueprintEditor::RegisterApplicationModes

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 592 · function

```
void FWidgetBlueprintEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,bool bNewlyCreated)
```

AST · строки 592–626

```
596 Если (InBlueprints.Num() == 1)
598   Объявляет — TSharedPtr<FWidgetBlueprintEditor> ThisPtr(SharedThis(this));
601   Объявляет — TArray< TSharedRef<FApplicationMode> > TempModeList;
602   Вызывает TempModeList.Add(MakeShared<FWidgetDesignerApplicationMode>(ThisPtr))
603   Вызывает TempModeList.Add(MakeShared<FWidgetGraphApplicationMode>(ThisPtr))
605   Если (FWidgetBlueprintApplicationModes::IsPreviewModeEnabled())
607     Вызывает TempModeList.Add(MakeShared<UE::UMG::Editor::FWidgetPreviewApplicationMode>(ThisPtr))
608     Записывает в PreviewMode значение MakeShared<UE::UMG::Editor::FPreviewMode>()
611   Перебор — for (TSharedRef<FApplicationMode>& AppMode : TempModeList)
613     Вызывает AddApplicationMode(AppMode->GetModeName(), AppMode)
616   Вызывает SetCurrentMode(FWidgetBlueprintApplicationModes::DesignerMode)
618 Иначе
```

<a id="sym-1111062"></a>

## FWidgetBlueprintEditor::SelectWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 628 · function

```
void FWidgetBlueprintEditor::SelectWidgets(const TSet<FWidgetReference> & Widgets,bool bAppendOrToggle)
```

AST · строки 628–670

```
630 Если (!bAppendOrToggle && SelectedWidgets.Array() == Widgets.Array())
632   Завершает вызов без значения
635 Объявляет — TSet<FWidgetReference> TempSelection;
636 Перебор — for ( const FWidgetReference& Widget : Widgets )
638   Если ( Widget.IsValid() )
640     Вызывает TempSelection.Add(Widget)
644 Вызывает OnSelectedWidgetsChanging.Broadcast()
649 Если ( !bAppendOrToggle )
651   Вызывает SelectedWidgets.Empty()
653 Вызывает SelectedObjects.Empty()
654 Вызывает SelectedNamedSlot.Reset()
655 Записывает в bIsPreviewWidgetSelected значение false
657 Перебор — for ( const FWidgetReference& Widget : TempSelection )
659   Если ( bAppendOrToggle && SelectedWidgets.Contains(Widget) )
661     Вызывает SelectedWidgets.Remove(Widget)
663   Иначе
665     Вызывает SelectedWidgets.Add(Widget)
669 Вызывает OnSelectedWidgetsChanged.Broadcast()
```

<a id="sym-1111063"></a>

## FWidgetBlueprintEditor::SelectObjects

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 672 · function

```
void FWidgetBlueprintEditor::SelectObjects(const TSet<UObject * > & Objects)
```

AST · строки 672–691

```
674 Вызывает OnSelectedWidgetsChanging.Broadcast()
676 Вызывает SelectedWidgets.Empty()
677 Вызывает SelectedObjects.Empty()
678 Вызывает SelectedNamedSlot.Reset()
679 Записывает в bIsPreviewWidgetSelected значение false
681 Перебор — for ( UObject* Obj : Objects )
683   Вызывает SelectedObjects.Add(Obj)
684   Если (Obj == GetPreview())
686     Записывает в bIsPreviewWidgetSelected значение true
690 Вызывает OnSelectedWidgetsChanged.Broadcast()
```

<a id="sym-1111064"></a>

## FWidgetBlueprintEditor::IsBindingSelected

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 693 · function

```
bool FWidgetBlueprintEditor::IsBindingSelected(const FMovieSceneBinding & InBinding)
```

AST · строки 693–719

```
695 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
696 Если (Widgets.Num() == 0)
698   Возвращает true
701 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
702 Объявляет — UMovieSceneSequence* AnimationSequence = ActiveSequencer->GetFocusedMovieSceneSequence();
703 Объявляет — UObject* BindingContext = GetAnimationPlaybackContext();
704 Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
705 Вызывает AnimationSequence->LocateBoundObjects(InBinding.GetObjectGuid(), UE::UniversalObjectLocator::FResolveParams(BindingContext), ActiveSequencer->GetSharedPlaybackState(), BoundObjects)
707 Если (BoundObjects.Num() == 0)
709   Возвращает false
711 Иначе
711   Если (Cast<UPanelSlot>(BoundObjects[0]))
713     Возвращает Widgets.Contains(GetReferenceFromPreview(Cast<UPanelSlot>(BoundObjects[0])->Content))
715   Иначе
717     Возвращает Widgets.Contains(GetReferenceFromPreview(Cast<UWidget>(BoundObjects[0])))
```

<a id="sym-1111065"></a>

## FWidgetBlueprintEditor::SetSelectedNamedSlot

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 721 · function

```
void FWidgetBlueprintEditor::SetSelectedNamedSlot(TOptional<FNamedSlotSelection> InSelectedNamedSlot)
```

AST · строки 721–740

```
723 Вызывает OnSelectedWidgetsChanging.Broadcast()
725 Вызывает SelectedWidgets.Empty()
726 Вызывает SelectedObjects.Empty()
727 Вызывает SelectedNamedSlot.Reset()
728 Записывает в bIsPreviewWidgetSelected значение false
730 Записывает в SelectedNamedSlot значение InSelectedNamedSlot
731 Если (InSelectedNamedSlot.IsSet())
733   Если (InSelectedNamedSlot->NamedSlotHostWidget.IsValid())
735     Вызывает SelectedWidgets.Add(InSelectedNamedSlot->NamedSlotHostWidget)
739 Вызывает OnSelectedWidgetsChanged.Broadcast()
```

<a id="sym-1111066"></a>

## FWidgetBlueprintEditor::CleanSelection

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 742 · function

```
void FWidgetBlueprintEditor::CleanSelection()
```

AST · строки 742–778

```
744 Объявляет — TSet<FWidgetReference> TempSelection;
746 Объявляет — TArray<UWidget*> WidgetsInTree;
747 Вызывает GetWidgetBlueprintObj()->WidgetTree->GetAllWidgets(WidgetsInTree)
748 Объявляет — TSet<UWidget*> TreeWidgetSet(WidgetsInTree);
750 Перебор — for ( FWidgetReference& WidgetRef : SelectedWidgets )
752   Если ( WidgetRef.IsValid() )
754     Если ( TreeWidgetSet.Contains(WidgetRef.GetTemplate()) )
756       Вызывает TempSelection.Add(WidgetRef)
761 Если ( TempSelection.Num() != SelectedWidgets.Num() )
763   Вызывает SelectWidgets(TempSelection, false)
765 Иначе
765   Если ( bIsPreviewWidgetSelected )
767     Объявляет — TSet<UObject*> ValidObjects = { GetPreview() };
768     Перебор — for ( const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects )
770       Если ( SelectedObject.IsValid() )
772         Вызывает ValidObjects.Add(SelectedObject.Get())
776     Вызывает SelectObjects(ValidObjects)
```

<a id="sym-1111067"></a>

## FWidgetBlueprintEditor::GetSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 780 · function

```
const TSet<FWidgetReference> & FWidgetBlueprintEditor::GetSelectedWidgets() const
```

Границы Ctags · строки 780–783

```
782 Возвращает SelectedWidgets
```

<a id="sym-1111068"></a>

## FWidgetBlueprintEditor::GetSelectedObjects

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 785 · function

```
const TSet<TWeakObjectPtr<UObject>> & FWidgetBlueprintEditor::GetSelectedObjects() const
```

Границы Ctags · строки 785–788

```
787 Возвращает SelectedObjects
```

<a id="sym-1111069"></a>

## FWidgetBlueprintEditor::GetSelectedNamedSlot

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 790 · function

```
TOptional<FNamedSlotSelection> FWidgetBlueprintEditor::GetSelectedNamedSlot() const
```

AST · строки 790–793

```
792 Возвращает SelectedNamedSlot
```

<a id="sym-1111070"></a>

## FWidgetBlueprintEditor::InvalidatePreview

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 795 · function

```
void FWidgetBlueprintEditor::InvalidatePreview(bool bViewOnly)
```

AST · строки 795–805

```
797 Если ( bViewOnly )
799   Вызывает OnWidgetPreviewUpdated.Broadcast()
801 Иначе
803   Записывает в bPreviewInvalidated значение true
```

<a id="sym-1111071"></a>

## FWidgetBlueprintEditor::OnBlueprintChangedImpl

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 807 · function

```
void FWidgetBlueprintEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled)
```

AST · строки 807–817

```
809 Вызывает DestroyPreview()
811 Вызывает Super::OnBlueprintChangedImpl(InBlueprint, bIsJustBeingCompiled)
813 Если ( InBlueprint )
815   Вызывает RefreshPreview()
```

<a id="sym-1111072"></a>

## FWidgetBlueprintEditor::OnObjectsReplaced

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 819 · function

```
void FWidgetBlueprintEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 819–839

```
822 Цикл — for ( int32 HandleIndex = WidgetHandlePool.Num() - 1; HandleIndex >= 0; HandleIndex-- )
824   Объявляет — TSharedPtr<FWidgetHandle> Ref = WidgetHandlePool[HandleIndex].Pin();
826   Если ( Ref.IsValid() )
828     Объявляет — UObject* const* NewObject = ReplacementMap.Find(Ref->Widget.Get());
829     Если ( NewObject )
831       Записывает в Ref->Widget значение Cast<UWidget>(*NewObject)
834   Иначе
836     Вызывает WidgetHandlePool.RemoveAtSwap(HandleIndex)
```

<a id="sym-1111073"></a>

## FWidgetBlueprintEditor::CanDeleteSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 841 · function

```
bool FWidgetBlueprintEditor::CanDeleteSelectedWidgets()
```

AST · строки 841–845

```
843 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
844 Возвращает Widgets.Num() > 0 && !FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked(Widgets)
```

<a id="sym-1111074"></a>

## FWidgetBlueprintEditor::DeleteSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 847 · function

```
void FWidgetBlueprintEditor::DeleteSelectedWidgets()
```

AST · строки 847–855

```
849 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
850 Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(GetWidgetBlueprintObj(), FWidgetBlueprintEditorUtils::ResolveWidgetTemplates(Widgets), FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::WarnAndAskUser)
853 Объявляет — TSet<FWidgetReference> Empty;
854 Вызывает SelectWidgets(Empty, false)
```

<a id="sym-1111075"></a>

## FWidgetBlueprintEditor::CanCopySelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 857 · function

```
bool FWidgetBlueprintEditor::CanCopySelectedWidgets()
```

AST · строки 857–861

```
859 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
860 Возвращает Widgets.Num() > 0
```

<a id="sym-1111076"></a>

## FWidgetBlueprintEditor::CopySelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 863 · function

```
void FWidgetBlueprintEditor::CopySelectedWidgets()
```

AST · строки 863–867

```
865 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
866 Вызывает FWidgetBlueprintEditorUtils::CopyWidgets(GetWidgetBlueprintObj(), Widgets)
```

<a id="sym-1111077"></a>

## FWidgetBlueprintEditor::CanCutSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 869 · function

```
bool FWidgetBlueprintEditor::CanCutSelectedWidgets()
```

AST · строки 869–873

```
871 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
872 Возвращает Widgets.Num() > 0 && !FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked(Widgets)
```

<a id="sym-1111078"></a>

## FWidgetBlueprintEditor::CutSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 875 · function

```
void FWidgetBlueprintEditor::CutSelectedWidgets()
```

AST · строки 875–879

```
877 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
878 Вызывает FWidgetBlueprintEditorUtils::CutWidgets(SharedThis(this), GetWidgetBlueprintObj(), Widgets)
```

<a id="sym-1111079"></a>

## FWidgetBlueprintEditor::RefreshCurrentAnimation

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 881 · function

```
const UWidgetAnimation * FWidgetBlueprintEditor::RefreshCurrentAnimation()
```

Возвращает результат CurrentAnimation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает CurrentAnimation.Get()
```

<a id="sym-1111080"></a>

## FWidgetBlueprintEditor::CanPasteWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 886 · function

```
bool FWidgetBlueprintEditor::CanPasteWidgets()
```

AST · строки 886–934

```
888 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
890 Если (FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked(Widgets))
892   Возвращает false
895 Если (!FWidgetBlueprintEditorUtils::DoesClipboardTextContainWidget(GetWidgetBlueprintObj()))
897   Возвращает false
900 Если (!FWidgetBlueprintEditorUtils::CanPasteWidgetsExtension(Widgets))
902   Возвращает false
905 Если ( Widgets.Num() == 1 )
908   Возвращает true
910 Иначе
910   Если ( GetWidgetBlueprintObj()->WidgetTree->RootWidget == nullptr )
912     Возвращает true
914   Иначе
916     Объявляет — TOptional<FNamedSlotSelection> NamedSlotSelection = GetSelectedNamedSlot();
917     Если ( NamedSlotSelection.IsSet() )
919       Объявляет — INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(NamedSlotSelection->NamedSlotHostWidget.GetTemplate());
920       Если ( NamedSlotHost == nullptr )
922         Возвращает false
924       Иначе
924         Если ( NamedSlotHost->GetContentForSlot(NamedSlotSelection->SlotName) != nullptr )
926           Возвращает false
929       Возвращает true
933 Возвращает false
```

<a id="sym-1111081"></a>

## FWidgetBlueprintEditor::PasteWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 936 · function

```
void FWidgetBlueprintEditor::PasteWidgets()
```

AST · строки 936–959

```
938 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
939 Объявляет — FWidgetReference Target = Widgets.Num() > 0 ? *Widgets.CreateIterator() : FWidgetReference();
940 Объявляет — FName SlotName = NAME_None;
942 Объявляет — TOptional<FNamedSlotSelection> NamedSlotSelection = GetSelectedNamedSlot();
943 Если ( NamedSlotSelection.IsSet() )
945   Записывает в Target значение NamedSlotSelection->NamedSlotHostWidget
946   Записывает в SlotName значение NamedSlotSelection->SlotName
949 Объявляет — TArray<UWidget*> PastedWidgets = FWidgetBlueprintEditorUtils::PasteWidgets(SharedThis(this), GetWidgetBlueprintObj(), Target, SlotName, PasteDropLocation);
951 Записывает в PasteDropLocation значение PasteDropLocation + FVector2D(25, 25)
953 Объявляет — TSet<FWidgetReference> PastedWidgetRefs;
954 Перебор — for (UWidget* Widget : PastedWidgets)
956   Вызывает PastedWidgetRefs.Add(GetReferenceFromPreview(Widget))
958 Вызывает SelectWidgets(PastedWidgetRefs, false)
```

<a id="sym-1111082"></a>

## FWidgetBlueprintEditor::CanDuplicateSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 961 · function

```
bool FWidgetBlueprintEditor::CanDuplicateSelectedWidgets()
```

AST · строки 961–971

```
963 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
964 Если (Widgets.Num() == 1)
966   Объявляет — FWidgetReference Target = *Widgets.CreateIterator();
967   Объявляет — UPanelWidget* ParentWidget = Target.GetTemplate()->GetParent();
968   Возвращает ParentWidget && ParentWidget->CanAddMoreChildren()
970 Возвращает false
```

<a id="sym-1111083"></a>

## FWidgetBlueprintEditor::DuplicateSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 973 · function

```
void FWidgetBlueprintEditor::DuplicateSelectedWidgets()
```

AST · строки 973–984

```
975 Объявляет — TSet<FWidgetReference> Widgets = GetSelectedWidgets();
976 Объявляет — TArray<UWidget*> DuplicatedWidgets = FWidgetBlueprintEditorUtils::DuplicateWidgets(SharedThis(this), GetWidgetBlueprintObj(), Widgets);
978 Объявляет — TSet<FWidgetReference> DuplicatedWidgetRefs;
979 Перебор — for (UWidget* Widget : DuplicatedWidgets)
981   Вызывает DuplicatedWidgetRefs.Add(GetReferenceFromPreview(Widget))
983 Вызывает SelectWidgets(DuplicatedWidgetRefs, false)
```

<a id="sym-1111084"></a>

## FWidgetBlueprintEditor::OnFindWidgetReferences

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 986 · function

```
void FWidgetBlueprintEditor::OnFindWidgetReferences(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

AST · строки 986–999

```
988 Объявляет — FWidgetReference WidgetReference = *GetSelectedWidgets().CreateConstIterator();
989 Объявляет — const FString VariableName = WidgetReference.GetTemplate()->GetName();
991 Объявляет — FMemberReference MemberReference;
992 Вызывает MemberReference.SetSelfMember(*VariableName)
993 Объявляет — const FString SearchTerm = EnumHasAnyFlags(Flags, EGetFindReferenceSearchStringFlags::UseSearchSyntax) ? MemberReference.GetReferenceSearchString(GetBlueprintObj()->SkeletonGeneratedClass) : FString::Printf(TEXT("\"%s\""), *VariableName);
995 Вызывает SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode)
997 Объявляет — const bool bSetFindWithinBlueprint = !bSearchAllBlueprints;
998 Вызывает SummonSearchUI(bSetFindWithinBlueprint, SearchTerm)
```

<a id="sym-1111085"></a>

## FWidgetBlueprintEditor::CanFindWidgetReferences

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1001 · function

```
bool FWidgetBlueprintEditor::CanFindWidgetReferences() const
```

AST · строки 1001–1004

```
1003 Возвращает GetSelectedWidgets().Num() == 1 && GetSelectedWidgets().CreateConstIterator()->GetTemplate()->bIsVariable
```

<a id="sym-1111086"></a>

## FWidgetBlueprintEditor::CanCreateNativeBaseClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1006 · function

```
bool FWidgetBlueprintEditor::CanCreateNativeBaseClass() const
```

AST · строки 1006–1009

```
1008 Возвращает ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed() && IsParentClassNative()
```

<a id="sym-1111087"></a>

## FWidgetBlueprintEditor::IsCreateNativeBaseClassVisible

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1012 · function

```
bool FWidgetBlueprintEditor::IsCreateNativeBaseClassVisible() const
```

AST · строки 1012–1015

```
1014 Возвращает ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed()
```

<a id="sym-1111088"></a>

## FWidgetBlueprintEditor::Tick

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1017 · function

```
void FWidgetBlueprintEditor::Tick(float DeltaTime)
```

AST · строки 1017–1063

```
1019 Вызывает Super::Tick(DeltaTime)
1023 Если (bIsSimulateEnabled && GEditor->PlayWorld == nullptr && !GEditor->bIsSimulatingInEditor)
1025   Вызывает PreviewScene.GetWorld()->Tick(bIsRealTime ? LEVELTICK_All : LEVELTICK_TimeOnly, DeltaTime)
1027 Иначе
1029   Вызывает PreviewScene.GetWorld()->Tick(bIsRealTime ? LEVELTICK_ViewportsOnly : LEVELTICK_TimeOnly, DeltaTime)
1034 Если ( bRefreshGeneratedClassAnimations )
1036   Объявляет — TArray<TObjectPtr<UWidgetAnimation>>& PreviewAnimations = Cast<UWidgetBlueprintGeneratedClass>( PreviewBlueprint->GeneratedClass )->Animations;
1037   Вызывает PreviewAnimations.Empty()
1038   Перебор — for ( UWidgetAnimation* WidgetAnimation : PreviewBlueprint->Animations )
1040     Вызывает PreviewAnimations.Add( DuplicateObject<UWidgetAnimation>( WidgetAnimation, PreviewBlueprint->GeneratedClass ) )
1042   Записывает в bRefreshGeneratedClassAnimations значение false
1047 Если ( PreviewWidgetPtr.IsStale(true) || bPreviewInvalidated )
1049   Записывает в bPreviewInvalidated значение false
1050   Вызывает RefreshPreview()
1054 Если (PaletteViewModel->NeedUpdate())
1056   Вызывает PaletteViewModel->Update()
1059 Если (LibraryViewModel->NeedUpdate())
1061   Вызывает LibraryViewModel->Update()
```

<a id="sym-1111089"></a>

## MigratePropertyValue

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1065 · function

```
bool MigratePropertyValue(UObject * SourceObject,UObject * DestinationObject,FEditPropertyChain::TDoubleLinkedListNode * PropertyChainNode,FProperty * MemberProperty,bool bIsModify)
```

AST · строки 1065–1129

```
1067 Объявляет — FProperty* CurrentProperty = PropertyChainNode->GetValue();
1068 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* NextNode = PropertyChainNode->GetNextNode();
1070 Если ( !ensure(SourceObject && DestinationObject) )
1072   Возвращает false
1075 Вызывает ensure(SourceObject->GetClass() == DestinationObject->GetClass())
1078 Если ( CastField<FArrayProperty>(CurrentProperty) || CastField<FMapProperty>(CurrentProperty) || CastField<FSetProperty>(CurrentProperty) || CastField<FStructProperty>(CurrentProperty))
1080   Записывает в NextNode значение nullptr
1083 Если ( FObjectProperty* CurrentObjectProperty = CastField<FObjectProperty>(CurrentProperty) )
1085   Объявляет — UObject* NewSourceObject = CurrentObjectProperty->GetObjectPropertyValue_InContainer(SourceObject);
1086   Объявляет — UObject* NewDestionationObject = CurrentObjectProperty->GetObjectPropertyValue_InContainer(DestinationObject);
1088   Если ( NewSourceObject == nullptr || NewDestionationObject == nullptr )
1090     Записывает в NextNode значение nullptr
1094 Если ( NextNode == nullptr )
1096   Если (bIsModify)
1098     Если (DestinationObject)
1100       Вызывает DestinationObject->SetFlags(RF_Transactional)
1101       Вызывает DestinationObject->Modify()
1103     Возвращает true
1105   Иначе
1108     Объявляет — bool bDummyNegate = false;
1109     Объявляет — FBoolProperty* EditConditionProperty = PropertyCustomizationHelpers::GetEditConditionProperty(MemberProperty, bDummyNegate);
1110     Если ( EditConditionProperty != nullptr )
1112       Вызывает FObjectEditorUtils::MigratePropertyValue(SourceObject, EditConditionProperty, DestinationObject, EditConditionProperty)
1115     Возвращает FObjectEditorUtils::MigratePropertyValue(SourceObject, MemberProperty, DestinationObject, MemberProperty)
1119 Если ( FObjectProperty* CurrentObjectProperty = CastField<FObjectProperty>(CurrentProperty) )
1121   Объявляет — UObject* NewSourceObject = CurrentObjectProperty->GetObjectPropertyValue_InContainer(SourceObject);
1122   Объявляет — UObject* NewDestionationObject = CurrentObjectProperty->GetObjectPropertyValue_InContainer(DestinationObject);
1124   Возвращает MigratePropertyValue(NewSourceObject, NewDestionationObject, NextNode, NextNode->GetValue(), bIsModify)
1128 Возвращает MigratePropertyValue(SourceObject, DestinationObject, NextNode, MemberProperty, bIsModify)
```

<a id="sym-1111090"></a>

## FWidgetBlueprintEditor::AddReferencedObjects

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1131 · function

```
void FWidgetBlueprintEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1131–1135

```
1133 Вызывает Super::AddReferencedObjects( Collector )
1134 Вызывает Collector.AddReferencedObject(PreviewWidgetPtr)
```

<a id="sym-1111091"></a>

## PropagateDefaultPropertyChange

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1137 · function

```
void PropagateDefaultPropertyChange(const FPropertyChangedEvent & PropertyChangedEvent,const FEditPropertyChain & PropertyThatChanged,UObject * UnmodifiedCDOObject,UObject * ModifedProxyObject)
```

AST · строки 1137–1222

```
1139 Если (!UnmodifiedCDOObject || !ModifedProxyObject || !UnmodifiedCDOObject->HasAnyFlags(RF_ClassDefaultObject))
1141   Завершает вызов без значения
1146 Объявляет — FCachedPropertyPath ChangedPropertyPath(PropertyChangedEvent, PropertyThatChanged);
1148 Объявляет — FCachedPropertyPath ResolvedCDOPath = FCachedPropertyPath::MakeUnresolvedCopy(ChangedPropertyPath);
1149 Вызывает ResolvedCDOPath.Resolve(UnmodifiedCDOObject)
1151 Если (ResolvedCDOPath.IsFullyResolved())
1153   Объявляет — FProperty* Prop = ResolvedCDOPath.GetFProperty();
1154   Объявляет — FProperty* ParentProp = nullptr;
1155   Если (ResolvedCDOPath.GetNumSegments() > 1)
1157     Записывает в ParentProp значение CastField<FProperty>(ResolvedCDOPath.GetSegment(ResolvedCDOPath.GetNumSegments() - 2).GetField().ToField())
1160   Объявляет — FArrayProperty* ParentArrayProp = CastField<FArrayProperty>(ParentProp);
1161   Объявляет — FMapProperty* ParentMapProp = CastField<FMapProperty>(ParentProp);
1162   Объявляет — FSetProperty* ParentSetProp = CastField<FSetProperty>(ParentProp);
1164   Если (ParentArrayProp && ParentArrayProp->Inner != Prop)
1166     Записывает в ParentArrayProp значение nullptr
1169   Если (ParentMapProp && ParentMapProp->KeyProp != Prop && ParentMapProp->ValueProp != Prop)
1171     Записывает в ParentMapProp значение nullptr
1174   Если (ParentSetProp && ParentSetProp->ElementProp != Prop)
1176     Записывает в ParentSetProp значение nullptr
1179   Объявляет — FCachedPropertyPath ResolvedComparisonPath = ResolvedCDOPath;
1180   Если (ParentArrayProp || ParentMapProp || ParentSetProp)
1182     Записывает в ResolvedComparisonPath значение ResolvedComparisonPath.MakeParentPath()
1185   Объявляет — TArray<UObject*> ArchetypeInstances;
1186   Вызывает UnmodifiedCDOObject->GetArchetypeInstances(ArchetypeInstances)
1188   Объявляет — void* CDOPristineValueAddr = ResolvedComparisonPath.GetCachedAddress();
1190   Объявляет — FString OldValue;
1191   Объявляет — FString NewValue;
1193   Объявляет — bool bHasCopyableValue = true;
1194   Обновляет bHasCopyableValue операцией &= с PropertyPathHelpers::GetPropertyValueAsString(UnmodifiedCDOObject, ChangedPropertyPath, OldValue)
1195   Обновляет bHasCopyableValue операцией &= с PropertyPathHelpers::GetPropertyValueAsString(ModifedProxyObject, ChangedPropertyPath, NewValue)
1197   Если (bHasCopyableValue)
1199     Объявляет — FCachedPropertyPath Instance_ComparisonPath = FCachedPropertyPath::MakeUnresolvedCopy(ResolvedComparisonPath);
1200     Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1202       Если (ArchetypeInstance != ModifedProxyObject)
1204         Вызывает Instance_ComparisonPath.Resolve(ArchetypeInstance)
1206         Если (Instance_ComparisonPath.IsFullyResolved())
1208           Объявляет — void* Instance_DestValueAddr = Instance_ComparisonPath.GetCachedAddress();
1209           Объявляет — const bool bShouldImport = ResolvedComparisonPath.GetFProperty()->Identical(CDOPristineValueAddr, Instance_DestValueAddr, PPF_DeepComparison);
1211           Если (bShouldImport)
1215             Вызывает PropertyPathHelpers::SetPropertyValueFromString(ArchetypeInstance, ChangedPropertyPath, NewValue, PPF_InstanceSubobjects)
```

<a id="sym-1111092"></a>

## FWidgetBlueprintEditor::MigrateFromChain

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1224 · function

```
void FWidgetBlueprintEditor::MigrateFromChain(const FPropertyChangedEvent * PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged,bool bIsModify)
```

AST · строки 1224–1352

```
1226 Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintObj();
1228 Если (const UUserWidget* PreviewUserWidget = GetPreview())
1230   Объявляет — FEditPropertyChain::TDoubleLinkedListNode* PropertyChainNode = PropertyThatChanged->GetHead();
1231   Вызывает check(PropertyChainNode)
1233   Объявляет — const UClass* OwnerClass = PropertyChainNode->GetValue()->GetOwnerClass();
1234   Если (!OwnerClass)
1236     Завершает вызов без значения
1243   Перебор — for (TWeakObjectPtr<UObject> SelectedObjectRef : SelectedObjects)
1245     Объявляет — UObject* SelectedObjectPtr = SelectedObjectRef.Get();
1246     Вызывает ensure(SelectedObjectPtr)
1247     Если (!SelectedObjectPtr)
1249       Переходит к следующей итерации — continue;
1253     Если (!PreviewUserWidget->IsA(SelectedObjectPtr->GetClass()))
1255       Переходит к следующей итерации — continue;
1259     Если (UObject* WidgetCDO = SelectedObjectPtr->GetClass()->GetDefaultObject(true))
1264       Если (SelectedObjectPtr->IsA(OwnerClass) && WidgetCDO->IsA(OwnerClass) && PropertyThatChanged)
1266         Если (PropertyChangedEvent == nullptr)
1268           Вызывает WidgetCDO->SetEditChangePropagationFlags(EEditChangePropagationFlags::OnlyMarkRealignedInstancesAsDirty)
1269           Вызывает WidgetCDO->PreEditChange(*PropertyThatChanged)
1271         Иначе
1278           Вызывает PropagateDefaultPropertyChange(*PropertyChangedEvent, *PropertyThatChanged, WidgetCDO, SelectedObjectRef.Get())
1281         Вызывает MigratePropertyValue(SelectedObjectRef.Get(), WidgetCDO, PropertyChainNode, PropertyChainNode->GetValue(), bIsModify)
1283         Если (PropertyChangedEvent)
1285           Объявляет — TArray<UObject*> CDOArray = { WidgetCDO };
1286           Объявляет — FPropertyChangedEvent ChangeEvent(PropertyChangedEvent->Property, PropertyChangedEvent->ChangeType, CDOArray);
1287           Вызывает ChangeEvent.SetActiveMemberProperty(PropertyChangedEvent->MemberProperty)
1289           Объявляет — TArray<TMap<FString, int32>> ArrayIndexForProperty;
1290           Цикл — for (TDoubleLinkedList<FProperty*>::TIterator It(PropertyThatChanged->GetHead()); It; ++It)
1292             Объявляет — FProperty* Property = *It;
1294             Объявляет — const FString PropertyName = Property->GetName();
1295             Объявляет — const int32 ArrayIndex = PropertyChangedEvent->GetArrayIndex(PropertyName);
1296             Если (ArrayIndex != INDEX_NONE)
1298               Вызывает ArrayIndexForProperty.AddDefaulted()
1299               Вызывает ArrayIndexForProperty.Last().Add(PropertyName, ArrayIndex)
1302           Записывает в ChangeEvent.ObjectIteratorIndex значение 0
1303           Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndexForProperty)
1305           Объявляет — FPropertyChangedChainEvent ChainEvent(*PropertyThatChanged, ChangeEvent);
1306           Вызывает WidgetCDO->PostEditChangeChainProperty(ChainEvent)
1307           Вызывает WidgetCDO->SetEditChangePropagationFlags(EEditChangePropagationFlags::None)
1315   Перебор — for ( FWidgetReference& WidgetRef : SelectedWidgets )
1317     Если ( UWidget* PreviewWidget = WidgetRef.GetPreview())
1319       Объявляет — FName PreviewWidgetName = PreviewWidget->GetFName();
1320       Если (UWidget* TemplateWidget = Blueprint->WidgetTree->FindWidget(PreviewWidgetName))
1322         Вызывает ensure(TemplateWidget == WidgetRef.GetTemplate())
1327         Если (PreviewWidget->IsA(OwnerClass) && TemplateWidget->IsA(OwnerClass))
1329           Вызывает MigratePropertyValue(PreviewWidget, TemplateWidget, PropertyChainNode, PropertyChainNode->GetValue(), bIsModify)
1332         Иначе
1332           Если (OwnerClass->IsChildOf<UUIComponent>())
1335             Объявляет — UUIComponentUserWidgetExtension* ComponentExtension = PreviewUserWidget->GetExtension<UUIComponentUserWidgetExtension>();
1336             Объявляет — UUIComponentWidgetBlueprintExtension* ComponentWidgetBlueprintExtension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(Blueprint);
1337             Если (ComponentExtension && ComponentWidgetBlueprintExtension)
1339               Объявляет — UUIComponent* Component = ComponentExtension->GetComponent(OwnerClass, TemplateWidget->GetFName());
1340               Объявляет — UUIComponent* WPComponent = ComponentWidgetBlueprintExtension->GetComponent(OwnerClass, TemplateWidget->GetFName());
1342               Если (WPComponent && Component)
1344                 Вызывает MigratePropertyValue(Component, WPComponent, PropertyChainNode, PropertyChainNode->GetValue(), bIsModify)
```

<a id="sym-1111093"></a>

## FWidgetBlueprintEditor::PostUndo

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1354 · function

```
void FWidgetBlueprintEditor::PostUndo(bool bSuccessful)
```

AST · строки 1354–1360

```
1356 Вызывает Super::PostUndo(bSuccessful)
1357 Вызывает InvalidatePreview()
1359 Вызывает OnWidgetBlueprintTransaction.Broadcast()
```

<a id="sym-1111094"></a>

## FWidgetBlueprintEditor::PostRedo

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1362 · function

```
void FWidgetBlueprintEditor::PostRedo(bool bSuccessful)
```

AST · строки 1362–1368

```
1364 Вызывает Super::PostRedo(bSuccessful)
1365 Вызывает InvalidatePreview()
1367 Вызывает OnWidgetBlueprintTransaction.Broadcast()
```

<a id="sym-1111095"></a>

## FWidgetBlueprintEditor::CreateSequencerTabWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1370 · function

```
TSharedRef<SWidget> FWidgetBlueprintEditor::CreateSequencerTabWidget()
```

AST · строки 1370–1400

```
1372 Объявляет — TSharedRef<SOverlay> SequencerOverlayRef = SNew(SOverlay) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Sequencer")));
1375 Записывает в TabSequencerOverlay значение SequencerOverlayRef
1377 Объявляет — TSharedPtr<STextBlock> NoAnimationTextBlockPtr;
1378 Если (!NoAnimationTextBlockTab.IsValid())
1380   Записывает в NoAnimationTextBlockPtr значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "UMGEditor.NoAnimationFont") .Text(LOCTEXT("NoAnimationSelected", "No Animation Selected"))
1384   Записывает в NoAnimationTextBlockTab значение NoAnimationTextBlockPtr
1387 Операция — SequencerOverlayRef->AddSlot(0) [ GetTabSequencer()->GetSequencerWidget() ]
1392 Операция — SequencerOverlayRef->AddSlot(1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ NoAnimationTextBlockTab.Pin().ToSharedRef() ]
1399 Возвращает SequencerOverlayRef
```

<a id="sym-1111096"></a>

## FWidgetBlueprintEditor::CreateSequencerDrawerWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1402 · function

```
TSharedRef<SWidget> FWidgetBlueprintEditor::CreateSequencerDrawerWidget()
```

AST · строки 1402–1432

```
1404 Объявляет — TSharedRef<SOverlay> SequencerOverlayRef = SNew(SOverlay) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Sequencer")));
1407 Записывает в DrawerSequencerOverlay значение SequencerOverlayRef
1409 Объявляет — TSharedPtr<STextBlock> NoAnimationTextBlockPtr;
1410 Если (!NoAnimationTextBlockDrawer.IsValid())
1412   Записывает в NoAnimationTextBlockPtr значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "UMGEditor.NoAnimationFont") .Text(LOCTEXT("NoAnimationSelected", "No Animation Selected"))
1416   Записывает в NoAnimationTextBlockDrawer значение NoAnimationTextBlockPtr
1419 Операция — SequencerOverlayRef->AddSlot(0) [ GetDrawerSequencer()->GetSequencerWidget() ]
1424 Операция — SequencerOverlayRef->AddSlot(1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ NoAnimationTextBlockDrawer.Pin().ToSharedRef() ]
1431 Возвращает SequencerOverlayRef
```

<a id="sym-1111097"></a>

## FWidgetBlueprintEditor::OnGetWidgetAnimSequencer

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1434 · function

```
TSharedRef<SWidget> FWidgetBlueprintEditor::OnGetWidgetAnimSequencer()
```

AST · строки 1434–1444

```
1436 Если (!AnimDrawerWidget.IsValid())
1438   Объявляет — FAnimationTabSummoner AnimDrawerSummoner(SharedThis(this), true);
1439   Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
1440   Записывает в AnimDrawerWidget значение AnimDrawerSummoner.CreateTabBody(SpawnInfo)
1443 Возвращает AnimDrawerWidget.ToSharedRef()
```

<a id="sym-1111098"></a>

## FWidgetBlueprintEditor::AddExternalEditorWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1446 · function

```
void FWidgetBlueprintEditor::AddExternalEditorWidget(FName ID,TSharedRef<SWidget> InExternalWidget)
```

AST · строки 1446–1452

```
1448 Если (!ExternalEditorWidgets.Contains(ID))
1450   Вызывает ExternalEditorWidgets.Add(ID, InExternalWidget)
```

<a id="sym-1111099"></a>

## FWidgetBlueprintEditor::RemoveExternalEditorWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1454 · function

```
int32 FWidgetBlueprintEditor::RemoveExternalEditorWidget(FName ID)
```

Возвращает результат ExternalEditorWidgets.Remove с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1457

```
1456 Возвращает ExternalEditorWidgets.Remove(ID)
```

<a id="sym-1111100"></a>

## FWidgetBlueprintEditor::GetExternalEditorWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1459 · function

```
TSharedPtr<SWidget> FWidgetBlueprintEditor::GetExternalEditorWidget(FName ID)
```

AST · строки 1459–1469

```
1461 Объявляет — TSharedPtr<SWidget>* ExternalWidget = ExternalEditorWidgets.Find(ID);
1463 Если (ExternalWidget)
1465   Возвращает *ExternalWidget
1468 Возвращает nullptr
```

<a id="sym-1111101"></a>

## FWidgetBlueprintEditor::ToggleAnimDrawer

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1471 · function

```
void FWidgetBlueprintEditor::ToggleAnimDrawer()
```

AST · строки 1471–1474

```
1473 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->TryToggleDrawer(FAnimationTabSummoner::WidgetAnimSequencerDrawerID)
```

<a id="sym-1111102"></a>

## FWidgetBlueprintEditor::NotifyWidgetAnimListChanged

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1476 · function

```
void FWidgetBlueprintEditor::NotifyWidgetAnimListChanged()
```

AST · строки 1476–1495

```
1478 Вызывает OnWidgetAnimationsUpdated.Broadcast()
1482 Перебор — for (TWeakPtr<ISequencer>& SequencerPtr : Sequencers)
1484   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
1486     Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(Sequencer->GetFocusedMovieSceneSequence());
1487     Если (!GetWidgetBlueprintObj()->Animations.Contains(WidgetAnimation))
1489       Вызывает Sequencer->ResetToNewRootSequence(*UWidgetAnimation::GetNullAnimation())
1490       Вызывает Sequencer->GetSequencerWidget()->SetEnabled(false)
1491       Вызывает Sequencer->SetAutoChangeMode(EAutoChangeMode::None)
```

<a id="sym-1111103"></a>

## FWidgetBlueprintEditor::OnWidgetAnimSequencerOpened

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1498 · function

```
void FWidgetBlueprintEditor::OnWidgetAnimSequencerOpened(FName StatusBarWithDrawerName)
```

Передаёт управление OnWidgetAnimDrawerSequencerOpened с аргументами StatusBarWithDrawerName. Сам вызов записан как отдельная инструкция.

AST · строки 1498–1501

```
1500 Вызывает OnWidgetAnimDrawerSequencerOpened(StatusBarWithDrawerName)
```

<a id="sym-1111104"></a>

## FWidgetBlueprintEditor::OnWidgetAnimSequencerDismissed

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1503 · function

```
void FWidgetBlueprintEditor::OnWidgetAnimSequencerDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

Передаёт управление OnWidgetAnimDrawerSequencerDismissed с аргументами NewlyFocusedWidget. Сам вызов записан как отдельная инструкция.

AST · строки 1503–1506

```
1505 Вызывает OnWidgetAnimDrawerSequencerDismissed(NewlyFocusedWidget)
```

<a id="sym-1111105"></a>

## FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerOpened

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1508 · function

```
void FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerOpened(FName StatusBarWithDrawerName)
```

AST · строки 1508–1533

```
1510 Записывает в bIsSequencerDrawerOpen значение true
1512 Если (TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer())
1514   Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
1515   Если (WidgetAnimation)
1517     Вызывает ChangeViewedAnimation(*WidgetAnimation)
1521 Перебор — for (TWeakPtr<ISequencer> SequencerPtr : Sequencers)
1523   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
1525     Вызывает Sequencer->RefreshTree()
1529 Если (DrawerSequencer)
1531   Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), DrawerSequencer->GetSequencerWidget())
```

<a id="sym-1111106"></a>

## FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerDismissed

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1535 · function

```
void FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

AST · строки 1535–1558

```
1537 Если (TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer())
1539   Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
1540   Если (WidgetAnimation)
1542     Вызывает ChangeViewedAnimation(*WidgetAnimation)
1544   Вызывает ActiveSequencer->GetSequencerWidget()->SetEnabled(false)
1545   Вызывает ActiveSequencer->SetAutoChangeMode(EAutoChangeMode::None)
1547 Записывает в bIsSequencerDrawerOpen значение false
1549 Перебор — for (TWeakPtr<ISequencer> SequencerPtr : Sequencers)
1551   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
1553     Вызывает Sequencer->RefreshTree()
1557 Вызывает SetKeyboardFocus()
```

<a id="sym-1111107"></a>

## FWidgetBlueprintEditor::OnWidgetAnimTabSequencerClosed

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1560 · function

```
void FWidgetBlueprintEditor::OnWidgetAnimTabSequencerClosed(TSharedRef<SDockTab> ClosedTab)
```

AST · строки 1560–1569

```
1563 Вызывает ChangeViewedAnimation(*UWidgetAnimation::GetNullAnimation())
1564 Если (TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer())
1566   Вызывает ActiveSequencer->GetSequencerWidget()->SetEnabled(false)
1567   Вызывает ActiveSequencer->SetAutoChangeMode(EAutoChangeMode::None)
```

<a id="sym-1111108"></a>

## FWidgetBlueprintEditor::OnWidgetAnimTabSequencerOpened

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1571 · function

```
void FWidgetBlueprintEditor::OnWidgetAnimTabSequencerOpened()
```

AST · строки 1571–1580

```
1573 Если (TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer())
1575   Если (UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence()))
1577     Вызывает ChangeViewedAnimation(*WidgetAnimation)
```

<a id="sym-1111109"></a>

## FWidgetBlueprintEditor::GetWidgetBlueprintObj

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1582 · function

```
UWidgetBlueprint * FWidgetBlueprintEditor::GetWidgetBlueprintObj() const
```

AST · строки 1582–1585

```
1584 Возвращает Cast<UWidgetBlueprint>(GetBlueprintObj())
```

<a id="sym-1111110"></a>

## FWidgetBlueprintEditor::GetPreview

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1587 · function

```
UUserWidget * FWidgetBlueprintEditor::GetPreview() const
```

AST · строки 1587–1595

```
1589 Если ( PreviewWidgetPtr.IsStale(true) )
1591   Возвращает nullptr
1594 Возвращает PreviewWidgetPtr.Get()
```

<a id="sym-1111111"></a>

## FWidgetBlueprintEditor::GetPreviewScene

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1597 · function

```
FPreviewScene * FWidgetBlueprintEditor::GetPreviewScene()
```

Применяет унарный оператор & к PreviewScene и возвращает результат.

AST · строки 1597–1600

```
1599 Возвращает &PreviewScene
```

<a id="sym-1111112"></a>

## FWidgetBlueprintEditor::IsSimulating

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1602 · function

```
bool FWidgetBlueprintEditor::IsSimulating() const
```

AST · строки 1602–1605

```
1604 Возвращает bIsSimulateEnabled
```

<a id="sym-1111113"></a>

## FWidgetBlueprintEditor::SetIsSimulating

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1607 · function

```
void FWidgetBlueprintEditor::SetIsSimulating(bool bSimulating)
```

Выполняет присваивание bIsSimulateEnabled из bSimulating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1607–1610

```
1609 Записывает в bIsSimulateEnabled значение bSimulating
```

<a id="sym-1111114"></a>

## FWidgetBlueprintEditor::GetReferenceFromTemplate

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1612 · function

```
FWidgetReference FWidgetBlueprintEditor::GetReferenceFromTemplate(UWidget * TemplateWidget)
```

AST · строки 1612–1618

```
1614 Объявляет — TSharedRef<FWidgetHandle> Reference = MakeShareable(new FWidgetHandle(TemplateWidget));
1615 Вызывает WidgetHandlePool.Add(Reference)
1617 Возвращает FWidgetReference(SharedThis(this), Reference)
```

<a id="sym-1111115"></a>

## FWidgetBlueprintEditor::GetReferenceFromPreview

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1620 · function

```
FWidgetReference FWidgetBlueprintEditor::GetReferenceFromPreview(UWidget * PreviewWidget)
```

AST · строки 1620–1635

```
1622 Объявляет — UUserWidget* PreviewRoot = GetPreview();
1623 Если ( PreviewRoot )
1625   Объявляет — UWidgetBlueprint* Blueprint = GetWidgetBlueprintObj();
1627   Если ( PreviewWidget )
1629     Объявляет — FName Name = PreviewWidget->GetFName();
1630     Возвращает GetReferenceFromTemplate(Blueprint->WidgetTree->FindWidget(Name))
1634 Возвращает FWidgetReference(SharedThis(this), TSharedPtr<FWidgetHandle>())
```

<a id="sym-1111116"></a>

## FWidgetBlueprintEditor::GetSequencer

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1637 · function

```
TSharedPtr<ISequencer> & FWidgetBlueprintEditor::GetSequencer()
```

Границы Ctags · строки 1637–1640

```
1639 Возвращает bIsSequencerDrawerOpen ? GetDrawerSequencer() : GetTabSequencer()
```

<a id="sym-1111117"></a>

## FWidgetBlueprintEditor::CreateSequencerWidgetInternal

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1642 · function

```
TSharedPtr<ISequencer> FWidgetBlueprintEditor::CreateSequencerWidgetInternal()
```

AST · строки 1642–1691

```
1644 Объявляет — const float InTime = 0.f;
1645 Объявляет — const float OutTime = 5.0f;
1647 Объявляет — FSequencerViewParams ViewParams(TEXT("UMGSequencerSettings"));
1649 Записывает в ViewParams.OnGetAddMenuContent значение FOnGetAddMenuContent::CreateSP(this, &FWidgetBlueprintEditor::OnGetAnimationAddMenuContent)
1650 Записывает в ViewParams.OnBuildCustomContextMenuForGuid значение FOnBuildCustomContextMenuForGuid::CreateSP(this, &FWidgetBlueprintEditor::OnBuildCustomContextMenuForGuid)
1653 Объявляет — FSequencerInitParams SequencerInitParams;
1655 Объявляет — UWidgetAnimation* NullAnimation = UWidgetAnimation::GetNullAnimation();
1656 Объявляет — FFrameRate TickResolution = NullAnimation->MovieScene->GetTickResolution();
1657 Объявляет — FFrameNumber StartFrame = (InTime * TickResolution).FloorToFrame();
1658 Объявляет — FFrameNumber EndFrame = (OutTime * TickResolution).CeilToFrame();
1659 Вызывает NullAnimation->MovieScene->SetPlaybackRange(StartFrame, (EndFrame - StartFrame).Value)
1660 Объявляет — FMovieSceneEditorData& EditorData = NullAnimation->MovieScene->GetEditorData();
1661 Записывает в EditorData.WorkStart значение InTime
1662 Записывает в EditorData.WorkEnd значение OutTime
1664 Записывает в SequencerInitParams.ViewParams значение ViewParams
1665 Записывает в SequencerInitParams.RootSequence значение NullAnimation
1666 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
1667 Записывает в SequencerInitParams.ToolkitHost значение GetToolkitHost()
1668 Записывает в SequencerInitParams.PlaybackContext значение TAttribute<UObject*>(this, &FWidgetBlueprintEditor::GetAnimationPlaybackContext)
1669 Записывает в SequencerInitParams.EventContexts значение TAttribute<TArray<UObject*>>(this, &FWidgetBlueprintEditor::GetAnimationEventContexts)
1671 Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение true
1672 Записывает в SequencerInitParams.HostCapabilities.bSupportsAddFromContentBrowser значение true
1673 Записывает в SequencerInitParams.HostCapabilities.bSupportsSidebar значение true
1674 Записывает в SequencerInitParams.HostCapabilities.bSupportsViewportSelectability значение true
1675 Операция — ;
1677 Объявляет — TSharedPtr<ISequencer> Sequencer = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(SequencerInitParams);
1679 Вызывает Sequencer->GetSequencerSettings()->SetCompileDirectorOnEvaluate(false)
1680 Вызывает Sequencer->OnMovieSceneDataChanged().AddSP(this, &FWidgetBlueprintEditor::OnMovieSceneDataChanged)
1681 Вызывает Sequencer->OnMovieSceneBindingsPasted().AddSP(this, &FWidgetBlueprintEditor::OnMovieSceneBindingsPasted)
1683 Вызывает Sequencer->GetSelectionChangedObjectGuids().AddSP(this, &FWidgetBlueprintEditor::SyncSelectedWidgetsWithSequencerSelection)
1684 Вызывает OnSelectedWidgetsChanged.AddSP(this, &FWidgetBlueprintEditor::SyncSequencerSelectionToSelectedWidgets)
1687 Вызывает Sequencer->OnGetIsBindingVisible().BindRaw(this, &FWidgetBlueprintEditor::IsBindingSelected)
1688 Вызывает Sequencers.AddUnique(Sequencer)
1690 Возвращает Sequencer
```

<a id="sym-1111118"></a>

## FWidgetBlueprintEditor::GetTabSequencer

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1693 · function

```
TSharedPtr<ISequencer> & FWidgetBlueprintEditor::GetTabSequencer()
```

Границы Ctags · строки 1693–1704

```
1695 Если (!TabSequencer.IsValid())
1697   Записывает в TabSequencer значение CreateSequencerWidgetInternal()
1699   Записывает в bIsSequencerDrawerOpen значение false
1700   Вызывает ChangeViewedAnimation(*UWidgetAnimation::GetNullAnimation())
1703 Возвращает TabSequencer
```

<a id="sym-1111119"></a>

## FWidgetBlueprintEditor::GetDrawerSequencer

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1706 · function

```
TSharedPtr<ISequencer> & FWidgetBlueprintEditor::GetDrawerSequencer()
```

Границы Ctags · строки 1706–1717

```
1708 Если (!DrawerSequencer.IsValid())
1710   Записывает в DrawerSequencer значение CreateSequencerWidgetInternal()
1712   Записывает в bIsSequencerDrawerOpen значение true
1713   Вызывает ChangeViewedAnimation(*UWidgetAnimation::GetNullAnimation())
1716 Возвращает DrawerSequencer
```

<a id="sym-1111120"></a>

## FWidgetBlueprintEditor::DockInLayoutClicked

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1719 · function

```
void FWidgetBlueprintEditor::DockInLayoutClicked()
```

AST · строки 1719–1728

```
1721 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ForceDismissDrawer()
1723 Объявляет — const FName AnimationsTabName = FName(TEXT("Animations"));
1724 Если (TSharedPtr<SDockTab> ExistingTab = GetToolkitHost()->GetTabManager()->TryInvokeTab(AnimationsTabName))
1726   Вызывает ExistingTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-1111121"></a>

## FWidgetBlueprintEditor::ChangeViewedAnimation

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1730 · function

```
void FWidgetBlueprintEditor::ChangeViewedAnimation(UWidgetAnimation & InAnimationToView)
```

AST · строки 1730–1784

```
1732 Записывает в CurrentAnimation значение &InAnimationToView
1733 Перебор — for (TWeakPtr<ISequencer> SequencerPtr : Sequencers)
1735   Если (SequencerPtr.IsValid())
1737     Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
1738     Вызывает Sequencer->ResetToNewRootSequence(InAnimationToView)
1739     Если (&InAnimationToView == UWidgetAnimation::GetNullAnimation())
1741       Вызывает Sequencer->GetSequencerWidget()->SetEnabled(false)
1742       Вызывает Sequencer->SetAutoChangeMode(EAutoChangeMode::None)
1744     Иначе
1746       Вызывает Sequencer->GetSequencerWidget()->SetEnabled(true)
1751 Объявляет — auto ToggleSequencerInteraction = [this](TWeakPtr<SOverlay> SequencerOverlay, TWeakPtr<STextBlock> NoAnimationTextBlock, UWidgetAnimation& InAnimationToView) { if (SequencerOverlay.IsValid() && NoAnimationTextBlock.IsValid()) { TSharedPtr<SOverlay> SequencerOverlayPin = SequencerOverlay.Pin(); TSharedPtr<STextBlock> NoAnimationTextBlockPin = NoAnimationTextBlock.Pin(); if (&InAnimationToView == UWidgetAnimation::GetNullAnimation()) { const FName CurveEditorTabName = FName(TEXT("SequencerGraphEditor")); TSharedPtr<SDockTab> ExistingTab = GetToolkitHost()->GetTabManager()->FindExistingLiveTab(CurveEditorTabName); if (ExistingTab) { ExistingTab->RequestCloseTab(); } // Disable sequencer from interaction NoAnimationTextBlockPin->SetVisibility(EVisibility::Visible); SequencerOverlayPin->SetVisibility(EVisibility::HitTestInvisible); } else { // Allow sequencer to be interacted with NoAnimationTextBlockPin->SetVisibility(EVisibility::Collapsed); SequencerOverlayPin->SetVisibility(EVisibility::SelfHitTestInvisible); } } };
1779 Вызывает ToggleSequencerInteraction(TabSequencerOverlay, NoAnimationTextBlockTab, InAnimationToView)
1780 Вызывает ToggleSequencerInteraction(DrawerSequencerOverlay, NoAnimationTextBlockDrawer, InAnimationToView)
1782 Вызывает InvalidatePreview()
1783 Вызывает OnSelectedAnimationChanged.Broadcast()
```

<a id="sym-1111122"></a>

## FWidgetBlueprintEditor::ChangeViewedAnimation::__anon83b5b6d50402

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1752 · function

```
FWidgetBlueprintEditor::ChangeViewedAnimation::__anon83b5b6d50402(TWeakPtr<SOverlay> SequencerOverlay, TWeakPtr<STextBlock> NoAnimationTextBlock, UWidgetAnimation& InAnimationToView)
```

Лямбда AST · строки 1752–1778

```
1751 Захват лямбды — [this]
1753 Если (SequencerOverlay.IsValid() && NoAnimationTextBlock.IsValid())
1755   Объявляет — TSharedPtr<SOverlay> SequencerOverlayPin = SequencerOverlay.Pin();
1756   Объявляет — TSharedPtr<STextBlock> NoAnimationTextBlockPin = NoAnimationTextBlock.Pin();
1758   Если (&InAnimationToView == UWidgetAnimation::GetNullAnimation())
1760     Объявляет — const FName CurveEditorTabName = FName(TEXT("SequencerGraphEditor"));
1761     Объявляет — TSharedPtr<SDockTab> ExistingTab = GetToolkitHost()->GetTabManager()->FindExistingLiveTab(CurveEditorTabName);
1762     Если (ExistingTab)
1764       Вызывает ExistingTab->RequestCloseTab()
1768     Вызывает NoAnimationTextBlockPin->SetVisibility(EVisibility::Visible)
1769     Вызывает SequencerOverlayPin->SetVisibility(EVisibility::HitTestInvisible)
1771   Иначе
1774     Вызывает NoAnimationTextBlockPin->SetVisibility(EVisibility::Collapsed)
1775     Вызывает SequencerOverlayPin->SetVisibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-1111123"></a>

## FWidgetBlueprintEditor::RefreshPreview

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1786 · function

```
void FWidgetBlueprintEditor::RefreshPreview()
```

AST · строки 1786–1797

```
1789 Вызывает OnSelectedWidgetsChanging.Broadcast()
1791 Вызывает UpdatePreview(GetWidgetBlueprintObj(), true)
1793 Вызывает CleanSelection()
1796 Вызывает OnSelectedWidgetsChanged.Broadcast()
```

<a id="sym-1111124"></a>

## FWidgetBlueprintEditor::Compile

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1799 · function

```
void FWidgetBlueprintEditor::Compile()
```

AST · строки 1799–1857

```
1801 Вызывает DestroyPreview()
1803 Вызывает FBlueprintEditor::Compile()
1805 Если (const UWidgetDesignerSettings* Settings = GetDefault<UWidgetDesignerSettings>())
1808   Объявляет — bool bShouldCreateCompileTab = false;
1809   Выбор ветви — switch (Settings->CreateOnCompile)
1811     Ветка EDisplayOnCompile::DoC_ErrorsOrWarnings
1812       Записывает в bShouldCreateCompileTab значение CachedNumErrors > 0 || CachedNumWarnings > 0
1813       Выходит из ближайшего цикла или switch — break;
1814     Ветка EDisplayOnCompile::DoC_ErrorsOnly
1815       Записывает в bShouldCreateCompileTab значение CachedNumErrors > 0
1816       Выходит из ближайшего цикла или switch — break;
1817     Ветка EDisplayOnCompile::DoC_WarningsOnly
1818       Записывает в bShouldCreateCompileTab значение CachedNumWarnings > 0
1819       Выходит из ближайшего цикла или switch — break;
1820     Ветка EDisplayOnCompile::DoC_Never
1821     Ветка default
1822       Выходит из ближайшего цикла или switch — break;
1825   Если (bShouldCreateCompileTab)
1827     Вызывает GetToolkitHost()->GetTabManager()->TryInvokeTab(FBlueprintEditorTabs::CompilerResultsID)
1831   Объявляет — bool bShouldDismissCompileTab = false;
1832   Выбор ветви — switch (Settings->DismissOnCompile)
1834     Ветка EDisplayOnCompile::DoC_ErrorsOrWarnings
1835       Записывает в bShouldDismissCompileTab значение CachedNumErrors == 0 && CachedNumWarnings == 0
1836       Выходит из ближайшего цикла или switch — break;
1837     Ветка EDisplayOnCompile::DoC_ErrorsOnly
1838       Записывает в bShouldDismissCompileTab значение CachedNumErrors == 0
1839       Выходит из ближайшего цикла или switch — break;
1840     Ветка EDisplayOnCompile::DoC_WarningsOnly
1841       Записывает в bShouldDismissCompileTab значение CachedNumWarnings == 0
1842       Выходит из ближайшего цикла или switch — break;
1843     Ветка EDisplayOnCompile::DoC_Never
1844     Ветка default
1845       Выходит из ближайшего цикла или switch — break;
1848   Если (bShouldDismissCompileTab)
1850     Объявляет — TSharedPtr<SDockTab> CompileResultsTab = GetToolkitHost()->GetTabManager()->FindExistingLiveTab(FBlueprintEditorTabs::CompilerResultsID);
1851     Если (CompileResultsTab)
1853       Вызывает CompileResultsTab->RequestCloseTab()
```

<a id="sym-1111125"></a>

## FWidgetBlueprintEditor::OnRequestClose

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1859 · function

```
bool FWidgetBlueprintEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 1859–1872

```
1861 Объявляет — bool bAllowClose = Super::OnRequestClose(InCloseReason);
1866 Если (bAllowClose)
1868   Вызывает GetEditorModeManager().ActivateDefaultMode()
1871 Возвращает bAllowClose
```

<a id="sym-1111126"></a>

## FWidgetBlueprintEditor::OnToolkitHostingStarted

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1874 · function

```
void FWidgetBlueprintEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingStarted с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 1874–1877

```
1876 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
```

<a id="sym-1111127"></a>

## FWidgetBlueprintEditor::OnToolkitHostingFinished

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1879 · function

```
void FWidgetBlueprintEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingFinished с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 1879–1882

```
1881 Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1111128"></a>

## FWidgetBlueprintEditor::DestroyPreview

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1884 · function

```
void FWidgetBlueprintEditor::DestroyPreview()
```

AST · строки 1884–1903

```
1886 Объявляет — UUserWidget* PreviewUserWidget = GetPreview();
1887 Если ( PreviewUserWidget != nullptr )
1889   Вызывает check(PreviewScene.GetWorld())
1892   Вызывает PreviewUserWidget->SetDesignerFlags(GetCurrentDesignerFlags())
1895   Вызывает PreviewWidgetPtr.Reset()
1899   Вызывает OnWidgetPreviewUpdated.Broadcast()
1901   Вызывает FWidgetBlueprintEditorUtils::DestroyUserWidget(PreviewUserWidget)
```

<a id="sym-1111129"></a>

## FWidgetBlueprintEditor::UpdatePreview

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1905 · function

```
void FWidgetBlueprintEditor::UpdatePreview(UBlueprint * InBlueprint,bool bInForceFullUpdate)
```

AST · строки 1905–1947

```
1907 Объявляет — UUserWidget* PreviewUserWidget = GetPreview();
1910 Если ( InBlueprint != nullptr && InBlueprint->SimpleConstructionScript != nullptr )
1912   Вызывает InBlueprint->SimpleConstructionScript->BeginEditorComponentConstruction()
1916 Если ( InBlueprint != PreviewBlueprint || bInForceFullUpdate )
1919   Вызывает DestroyPreview()
1922   Записывает в PreviewBlueprint значение Cast<UWidgetBlueprint>(InBlueprint)
1924   Записывает в PreviewUserWidget значение FWidgetBlueprintEditorUtils::CreateUserWidgetFromBlueprint( PreviewScene.GetWorld(), PreviewBlueprint, FWidgetBlueprintEditorUtils::FCreateWidgetFromBlueprintParams{ GetCurrentDesignerFlags(), PreviewScene.GetWorld()->GetFirstLocalPlayerFromController() })
1933   Записывает в PreviewWidgetPtr значение PreviewUserWidget
1936 Вызывает OnWidgetPreviewUpdated.Broadcast()
1939 Перебор — for (TWeakPtr<ISequencer>& SequencerPtr : Sequencers)
1941   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
1943     Вызывает Sequencer->GetEvaluationState()->ClearObjectCaches(*Sequencer)
1944     Вызывает Sequencer->ForceEvaluate()
```

<a id="sym-1111130"></a>

## FWidgetBlueprintEditor::GetGraphAppearance

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1949 · function

```
FGraphAppearanceInfo FWidgetBlueprintEditor::GetGraphAppearance(UEdGraph * InGraph) const
```

AST · строки 1949–1963

```
1951 Объявляет — FGraphAppearanceInfo AppearanceInfo = Super::GetGraphAppearance(InGraph);
1953 Если (FBlueprintEditorUtils::IsEditorUtilityBlueprint(GetBlueprintObj()))
1955   Записывает в AppearanceInfo.CornerText значение LOCTEXT("EditorUtilityWidgetAppearanceCornerText", "EDITOR UTILITY WIDGET")
1957 Иначе
1957   Если ( GetBlueprintObj()->IsA(UWidgetBlueprint::StaticClass()) )
1959     Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText", "WIDGET BLUEPRINT")
1962 Возвращает AppearanceInfo
```

<a id="sym-1111131"></a>

## FWidgetBlueprintEditor::GetDefaultSchemaClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1965 · function

```
TSubclassOf<UEdGraphSchema> FWidgetBlueprintEditor::GetDefaultSchemaClass() const
```

Возвращает результат UWidgetGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1965–1968

```
1967 Возвращает UWidgetGraphSchema::StaticClass()
```

<a id="sym-1111132"></a>

## FWidgetBlueprintEditor::ClearHoveredWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1970 · function

```
void FWidgetBlueprintEditor::ClearHoveredWidget()
```

AST · строки 1970–1974

```
1972 Записывает в HoveredWidget значение FWidgetReference()
1973 Вызывает OnHoveredWidgetCleared.Broadcast()
```

<a id="sym-1111133"></a>

## FWidgetBlueprintEditor::SetHoveredWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1976 · function

```
void FWidgetBlueprintEditor::SetHoveredWidget(FWidgetReference & InHoveredWidget)
```

AST · строки 1976–1983

```
1978 Если (InHoveredWidget != HoveredWidget)
1980   Записывает в HoveredWidget значение InHoveredWidget
1981   Вызывает OnHoveredWidgetSet.Broadcast(InHoveredWidget)
```

<a id="sym-1111134"></a>

## FWidgetBlueprintEditor::GetHoveredWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1985 · function

```
const FWidgetReference & FWidgetBlueprintEditor::GetHoveredWidget() const
```

Границы Ctags · строки 1985–1988

```
1987 Возвращает HoveredWidget
```

<a id="sym-1111135"></a>

## FWidgetBlueprintEditor::AddPostDesignerLayoutAction

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1990 · function

```
void FWidgetBlueprintEditor::AddPostDesignerLayoutAction(TFunction<void ()> Action)
```

AST · строки 1990–1993

```
1992 Вызывает QueuedDesignerActions.Add(MoveTemp(Action))
```

<a id="sym-1111136"></a>

## FWidgetBlueprintEditor::OnEnteringDesigner

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 1995 · function

```
void FWidgetBlueprintEditor::OnEnteringDesigner()
```

Передаёт управление OnEnterWidgetDesigner.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1995–1998

```
1997 Вызывает OnEnterWidgetDesigner.Broadcast()
```

<a id="sym-1111137"></a>

## FWidgetBlueprintEditor::GetQueuedDesignerActions

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2000 · function

```
TArray<TFunction<void ()>> & FWidgetBlueprintEditor::GetQueuedDesignerActions()
```

Границы Ctags · строки 2000–2003

```
2002 Возвращает QueuedDesignerActions
```

<a id="sym-1111138"></a>

## FWidgetBlueprintEditor::GetCurrentDesignerFlags

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2005 · function

```
EWidgetDesignFlags FWidgetBlueprintEditor::GetCurrentDesignerFlags() const
```

AST · строки 2005–2023

```
2007 Объявляет — EWidgetDesignFlags Flags = EWidgetDesignFlags::Designing;
2009 Если ( bShowDashedOutlines )
2011   Обновляет Flags операцией |= с EWidgetDesignFlags::ShowOutline
2014 Если ( const UWidgetDesignerSettings* Designer = GetDefault<UWidgetDesignerSettings>() )
2016   Если ( Designer->bExecutePreConstructEvent )
2018     Обновляет Flags операцией |= с EWidgetDesignFlags::ExecutePreConstruct
2022 Возвращает Flags
```

<a id="sym-1111139"></a>

## FWidgetBlueprintEditor::GetShowDashedOutlines

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2025 · function

```
bool FWidgetBlueprintEditor::GetShowDashedOutlines() const
```

AST · строки 2025–2028

```
2027 Возвращает bShowDashedOutlines
```

<a id="sym-1111140"></a>

## FWidgetBlueprintEditor::SetShowDashedOutlines

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2030 · function

```
void FWidgetBlueprintEditor::SetShowDashedOutlines(bool Value)
```

Выполняет присваивание bShowDashedOutlines из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2030–2033

```
2032 Записывает в bShowDashedOutlines значение Value
```

<a id="sym-1111141"></a>

## FWidgetBlueprintEditor::GetIsRespectingLocks

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2035 · function

```
bool FWidgetBlueprintEditor::GetIsRespectingLocks() const
```

AST · строки 2035–2038

```
2037 Возвращает bRespectLocks
```

<a id="sym-1111142"></a>

## FWidgetBlueprintEditor::SetIsRespectingLocks

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2040 · function

```
void FWidgetBlueprintEditor::SetIsRespectingLocks(bool Value)
```

Выполняет присваивание bRespectLocks из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2040–2043

```
2042 Записывает в bRespectLocks значение Value
```

<a id="sym-1111143"></a>

## FWidgetBlueprintEditor::CreateEditorModeManager

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2045 · function

```
void FWidgetBlueprintEditor::CreateEditorModeManager()
```

AST · строки 2045–2051

```
2047 Объявляет — TSharedPtr<FWidgetModeManager> WidgetModeManager = MakeShared<FWidgetModeManager>();
2048 Записывает в WidgetModeManager->OwningToolkit значение SharedThis(this)
2049 Записывает в EditorModeManager значение WidgetModeManager
```

<a id="sym-1111144"></a>

## FObjectAndDisplayName::FObjectAndDisplayName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2056 · function

```
FObjectAndDisplayName::FObjectAndDisplayName(FText InDisplayName,UObject * InObject)
```

AST · строки 2056–2060

```
2058 Записывает в DisplayName значение InDisplayName
2059 Записывает в Object значение InObject
```

<a id="sym-1111145"></a>

## FObjectAndDisplayName::operator <

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2062 · function

```
bool FObjectAndDisplayName::operator <(FObjectAndDisplayName const & Other) const
```

AST · строки 2062–2065

```
2064 Возвращает DisplayName.CompareTo(Other.DisplayName) < 0
```

<a id="sym-1111146"></a>

## GetBindableObjects

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2072 · function

```
void GetBindableObjects(UWidgetTree * WidgetTree,TArray<FObjectAndDisplayName> & BindableObjects)
```

AST · строки 2072–2093

```
2075 Вызывает BindableObjects.Add(FObjectAndDisplayName(LOCTEXT("RootWidgetThis", "[[This]]"), WidgetTree->GetOuter()))
2077 Вызывает WidgetTree->ForEachWidget([&BindableObjects] (UWidget* Widget) { // if the widget has a generated name this is just some unimportant widget, don't show it in the list? if (Widget->IsGeneratedName() && !Widget->bIsVariable) { return; } BindableObjects.Add(FObjectAndDisplayName(Widget->GetLabelText(), Widget)); if (Widget->Slot && Widget->Slot->Parent) { FText SlotDisplayName = FText::Format(LOCTEXT("AddMenuSlotFormat", "{0} ({1})"), Widget->GetLabelText(), Widget->Slot->GetClass()->GetDisplayNameText()); BindableObjects.Add(FObjectAndDisplayName(SlotDisplayName, Widget->Slot)); } })
```

<a id="sym-1111147"></a>

## GetBindableObjects::__anon83b5b6d50502

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2077 · function

```
GetBindableObjects::__anon83b5b6d50502(UWidget* Widget)
```

Лямбда AST · строки 2077–2092

```
2077 Захват лямбды — [&BindableObjects]
2080 Если (Widget->IsGeneratedName() && !Widget->bIsVariable)
2082   Завершает вызов без значения
2085 Вызывает BindableObjects.Add(FObjectAndDisplayName(Widget->GetLabelText(), Widget))
2087 Если (Widget->Slot && Widget->Slot->Parent)
2089   Объявляет — FText SlotDisplayName = FText::Format(LOCTEXT("AddMenuSlotFormat", "{0} ({1})"), Widget->GetLabelText(), Widget->Slot->GetClass()->GetDisplayNameText());
2090   Вызывает BindableObjects.Add(FObjectAndDisplayName(SlotDisplayName, Widget->Slot))
```

<a id="sym-1111148"></a>

## FWidgetBlueprintEditor::OnGetAnimationAddMenuContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2095 · function

```
void FWidgetBlueprintEditor::OnGetAnimationAddMenuContent(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> InSequencer)
```

AST · строки 2095–2124

```
2097 Если (CurrentAnimation.IsValid())
2099   Объявляет — const TSet<FWidgetReference>& Selection = GetSelectedWidgets();
2100   Перебор — for (const FWidgetReference& SelectedWidget : Selection)
2102     Если (UWidget* Widget = SelectedWidget.GetPreview())
2104       Объявляет — FUIAction AddWidgetTrackAction(FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::AddObjectToAnimation, (UObject*)Widget));
2105       Вызывает MenuBuilder.AddMenuEntry(Widget->GetLabelText(), FText(), FSlateIcon(), AddWidgetTrackAction)
2107       Если (Widget->Slot && Widget->Slot->Parent)
2109         Объявляет — FText SlotDisplayName = FText::Format(LOCTEXT("AddMenuSlotFormat", "{0} ({1})"), Widget->GetLabelText(), Widget->Slot->GetClass()->GetDisplayNameText());
2110         Объявляет — FUIAction AddSlotTrackAction(FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::AddObjectToAnimation, (UObject*)Widget->Slot));
2111         Вызывает MenuBuilder.AddMenuEntry(SlotDisplayName, FText(), FSlateIcon(), AddSlotTrackAction)
2116   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllNamedWidgets", "All Named Widgets"), LOCTEXT("AllNamedWidgetsTooltip", "Select a widget or slot to create an animation track for"), FNewMenuDelegate::CreateRaw(this, &FWidgetBlueprintEditor::OnGetAnimationAddMenuContentAllWidgets), false, FSlateIcon() )
```

<a id="sym-1111149"></a>

## FWidgetBlueprintEditor::OnGetAnimationAddMenuContentAllWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2126 · function

```
void FWidgetBlueprintEditor::OnGetAnimationAddMenuContentAllWidgets(FMenuBuilder & MenuBuilder)
```

AST · строки 2126–2144

```
2128 Объявляет — TArray<FObjectAndDisplayName> BindableObjects;
2130 Вызывает GetBindableObjects(GetPreview()->WidgetTree, BindableObjects)
2131 Вызывает BindableObjects.Sort()
2134 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2135 Перебор — for (FObjectAndDisplayName& BindableObject : BindableObjects)
2137   Объявляет — FGuid BoundObjectGuid = ActiveSequencer->FindObjectId(*BindableObject.Object, ActiveSequencer->GetFocusedTemplateID());
2138   Если (BoundObjectGuid.IsValid() == false)
2140     Объявляет — FUIAction AddMenuAction(FExecuteAction::CreateSP(this, &FWidgetBlueprintEditor::AddObjectToAnimation, BindableObject.Object));
2141     Вызывает MenuBuilder.AddMenuEntry(BindableObject.DisplayName, FText(), FSlateIcon(), AddMenuAction)
```

<a id="sym-1111150"></a>

## FWidgetBlueprintEditor::AddObjectToAnimation

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2146 · function

```
void FWidgetBlueprintEditor::AddObjectToAnimation(UObject * ObjectToAnimate)
```

AST · строки 2146–2168

```
2148 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2149 Объявляет — UMovieScene* MovieScene = ActiveSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
2150 Если (MovieScene->IsReadOnly())
2152   Завершает вызов без значения
2155 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "AddWidgetToAnimation", "Add widget to animation" ) );
2156 Вызывает ActiveSequencer->GetFocusedMovieSceneSequence()->Modify()
2159 Объявляет — FGuid NewGuid = ActiveSequencer->GetHandleToObject(ObjectToAnimate);
2161 Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
2162 Вызывает ActiveSequencer->GetSelectedFolders(SelectedParentFolders)
2164 Если (SelectedParentFolders.Num() > 0)
2166   Вызывает SelectedParentFolders[0]->AddChildObjectBinding(NewGuid)
```

<a id="sym-1111151"></a>

## FWidgetBlueprintEditor::GetAddTrackSequencerExtender

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2170 · function

```
TSharedRef<FExtender> FWidgetBlueprintEditor::GetAddTrackSequencerExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

AST · строки 2170–2179

```
2172 Объявляет — TSharedRef<FExtender> AddTrackMenuExtender( new FExtender() );
2173 Вызывает AddTrackMenuExtender->AddMenuExtension( SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw( this, &FWidgetBlueprintEditor::ExtendSequencerAddTrackMenu, ContextSensitiveObjects ) )
2178 Возвращает AddTrackMenuExtender
```

<a id="sym-1111152"></a>

## FWidgetBlueprintEditor::OnBuildCustomContextMenuForGuid

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2181 · function

```
void FWidgetBlueprintEditor::OnBuildCustomContextMenuForGuid(FMenuBuilder & MenuBuilder,FGuid ObjectBinding)
```

AST · строки 2181–2268

```
2183 Если (CurrentAnimation.IsValid())
2185   Объявляет — TArray<FWidgetReference> ValidSelectedWidgets;
2186   Перебор — for (FWidgetReference SelectedWidget : SelectedWidgets)
2188     Если (SelectedWidget.IsValid())
2191       Объявляет — UWidget* BoundWidget = nullptr;
2192       Объявляет — bool bNotBound = true;
2193       Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2194       Если (auto ObjectsView = ActiveSequencer->FindObjectsInCurrentSequence(ObjectBinding); ObjectsView.Num() > 0)
2196         Объявляет — TWeakObjectPtr<> WeakObjectPtr = ObjectsView[0];
2197         Записывает в BoundWidget значение Cast<UWidget>(WeakObjectPtr.Get())
2198         Записывает в bNotBound значение false
2201       Если (bNotBound || (BoundWidget && SelectedWidget.GetPreview()->GetTypedOuter<UWidgetTree>() == BoundWidget->GetTypedOuter<UWidgetTree>()))
2203         Вызывает ValidSelectedWidgets.Add(SelectedWidget)
2208   Если (ValidSelectedWidgets.Num() > 0)
2210     Вызывает MenuBuilder.AddMenuSeparator()
2212     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddSelectedToBinding", "Add Selected"), LOCTEXT("AddSelectedToBindingToolTip", "Add selected objects to this track"), FSlateIcon(), FExecuteAction::CreateRaw(this, &FWidgetBlueprintEditor::AddWidgetsToTrack, ValidSelectedWidgets, ObjectBinding) )
2219     Если (ValidSelectedWidgets.Num() > 1)
2221       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReplaceBindingWithSelected", "Replace with Selected"), LOCTEXT("ReplaceBindingWithSelectedToolTip", "Replace the object binding with selected objects"), FSlateIcon(), FExecuteAction::CreateRaw(this, &FWidgetBlueprintEditor::ReplaceTrackWithWidgets, ValidSelectedWidgets, ObjectBinding) )
2228     Иначе
2230       Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ReplaceObject", "Replace with {0}"), FText::FromString(ValidSelectedWidgets[0].GetPreview()->GetName())), FText::Format(LOCTEXT("ReplaceObjectToolTip", "Replace the bound widget in this animation with {0}"), FText::FromString(ValidSelectedWidgets[0].GetPreview()->GetName())), FSlateIcon(), FExecuteAction::CreateRaw(this, &FWidgetBlueprintEditor::ReplaceTrackWithWidgets, ValidSelectedWidgets, ObjectBinding) )
2238     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveSelectedFromBinding", "Remove Selected"), LOCTEXT("RemoveSelectedFromBindingToolTip", "Remove selected objects from this track"), FSlateIcon(), FExecuteAction::CreateRaw(this, &FWidgetBlueprintEditor::RemoveWidgetsFromTrack, ValidSelectedWidgets, ObjectBinding) )
2245     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAllBindings", "Remove All"), LOCTEXT("RemoveAllBindingsToolTip", "Remove all bound objects from this track"), FSlateIcon(), FExecuteAction::CreateRaw(this, &FWidgetBlueprintEditor::RemoveAllWidgetsFromTrack, ObjectBinding) )
2252     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveMissing", "Remove Missing"), LOCTEXT("RemoveMissingToolTip", "Remove missing objects bound to this track"), FSlateIcon(), FExecuteAction::CreateRaw(this, &FWidgetBlueprintEditor::RemoveMissingWidgetsFromTrack, ObjectBinding) )
2259     Если (CanAddDynamicPossessionMenu())
2261       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DynamicPossession", "Dynamic Possession"), LOCTEXT("DynamicPossessionToolTip", "Specify a Blueprint method that will find a compatible widget for this binding"), FNewMenuDelegate::CreateRaw(this, &FWidgetBlueprintEditor::AddDynamicPossessionMenu, ObjectBinding))
```

<a id="sym-1111153"></a>

## FWidgetBlueprintEditor::ExtendSequencerAddTrackMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2270 · function

```
void FWidgetBlueprintEditor::ExtendSequencerAddTrackMenu(FMenuBuilder & AddTrackMenuBuilder,const TArray<UObject * > ContextObjects)
```

AST · строки 2270–2318

```
2272 Если ( ContextObjects.Num() == 1 )
2274   Объявляет — UWidget* Widget = Cast<UWidget>( ContextObjects[0] );
2276   Если ( Widget != nullptr && Widget->GetTypedOuter<UUserWidget>() == GetPreview() )
2278     Если ( Widget->GetParent() != nullptr && Widget->Slot != nullptr )
2280       Вызывает AddTrackMenuBuilder.BeginSection( "Slot", LOCTEXT( "SlotSection", "Slot" ) )
2282       Объявляет — FUIAction AddSlotAction( FExecuteAction::CreateRaw( this, &FWidgetBlueprintEditor::AddSlotTrack, Widget->Slot ) );
2283       Объявляет — FText AddSlotLabel = FText::Format(LOCTEXT("SlotLabelFormat", "{0} Slot"), FText::FromString(Widget->GetParent()->GetName()));
2284       Объявляет — FText AddSlotToolTip = FText::Format(LOCTEXT("SlotToolTipFormat", "Add {0} slot"), FText::FromString( Widget->GetParent()->GetName()));
2285       Вызывает AddTrackMenuBuilder.AddMenuEntry(AddSlotLabel, AddSlotToolTip, FSlateIcon(), AddSlotAction)
2287       Вызывает AddTrackMenuBuilder.EndSection()
2290     Объявляет — TArray<FWidgetMaterialPropertyPath> MaterialBrushPropertyPaths;
2291     Вызывает WidgetMaterialTrackUtilities::GetMaterialBrushPropertyPaths( Widget, MaterialBrushPropertyPaths )
2292     Если ( MaterialBrushPropertyPaths.Num() > 0 )
2294       Вызывает AddTrackMenuBuilder.BeginSection( "Materials", LOCTEXT( "MaterialsSection", "Materials" ) )
2296       Перебор — for (FWidgetMaterialPropertyPath& MaterialBrushPropertyPath : MaterialBrushPropertyPaths )
2298         Объявляет — FString DisplayName = MaterialBrushPropertyPath.PropertyPath[0]->GetDisplayNameText().ToString();
2299         Цикл — for ( int32 i = 1; i < MaterialBrushPropertyPath.PropertyPath.Num(); i++)
2301           Вызывает DisplayName.AppendChar( '.' )
2302           Вызывает DisplayName.Append( MaterialBrushPropertyPath.PropertyPath[i]->GetDisplayNameText().ToString() )
2304         Вызывает DisplayName.AppendChar('.')
2305         Вызывает DisplayName.Append(MaterialBrushPropertyPath.DisplayName)
2307         Объявляет — FText DisplayNameText = FText::FromString( DisplayName );
2308         Объявляет — FUIAction AddMaterialAction( FExecuteAction::CreateRaw( this, &FWidgetBlueprintEditor::AddMaterialTrack, Widget, MaterialBrushPropertyPath.PropertyPath, DisplayNameText ) );
2309         Объявляет — FText AddMaterialLabel = DisplayNameText;
2310         Объявляет — FText AddMaterialToolTip = FText::Format( LOCTEXT( "MaterialToolTipFormat", "Add a material track for the {0} property." ), DisplayNameText );
2311         Вызывает AddTrackMenuBuilder.AddMenuEntry( AddMaterialLabel, AddMaterialToolTip, FSlateIcon(), AddMaterialAction )
2314       Вызывает AddTrackMenuBuilder.EndSection()
```

<a id="sym-1111154"></a>

## FWidgetBlueprintEditor::AddWidgetsToTrack

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2320 · function

```
void FWidgetBlueprintEditor::AddWidgetsToTrack(const TArray<FWidgetReference> Widgets,FGuid ObjectId)
```

AST · строки 2320–2371

```
2322 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectedWidgetsToTrack", "Add Widgets to Track"));
2324 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2325 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2326 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2328 Объявляет — FText ExistingBindingName;
2329 Объявляет — TArray<FWidgetReference> WidgetsToAdd;
2330 Перебор — for (const FWidgetReference& Widget : Widgets)
2332   Объявляет — UWidget* PreviewWidget = Widget.GetPreview();
2335   Объявляет — FGuid SelectedWidgetId = ActiveSequencer->FindObjectId(*PreviewWidget, MovieSceneSequenceID::Root);
2336   Если (!SelectedWidgetId.IsValid())
2338     Вызывает WidgetsToAdd.Add(Widget)
2340   Иначе
2340     Если (ExistingBindingName.IsEmpty())
2342       Записывает в ExistingBindingName значение MovieScene->GetObjectDisplayName(SelectedWidgetId)
2346 Если (WidgetsToAdd.Num() == 0)
2348   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("WidgetAlreadyBound", "Widget already bound to {0}"), ExistingBindingName));
2349   Записывает в Info.FadeInDuration значение 0.1f
2350   Записывает в Info.FadeOutDuration значение 0.5f
2351   Записывает в Info.ExpireDuration значение 2.5f
2352   Объявляет — auto NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
2354   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
2355   Вызывает NotificationItem->ExpireAndFadeout()
2357 Иначе
2359   Вызывает MovieScene->Modify()
2360   Вызывает WidgetAnimation->Modify()
2362   Перебор — for (const FWidgetReference& Widget : WidgetsToAdd)
2364     Объявляет — UWidget* PreviewWidget = Widget.GetPreview();
2365     Вызывает WidgetAnimation->BindPossessableObject(ObjectId, *PreviewWidget, GetAnimationPlaybackContext())
2368   Вызывает UpdateTrackName(ObjectId)
2369   Вызывает SyncSequencersMovieSceneData()
```

<a id="sym-1111155"></a>

## FWidgetBlueprintEditor::RemoveWidgetsFromTrack

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2373 · function

```
void FWidgetBlueprintEditor::RemoveWidgetsFromTrack(const TArray<FWidgetReference> Widgets,FGuid ObjectId)
```

AST · строки 2373–2420

```
2375 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveWidgetsFromTrack", "Remove Widgets from Track"));
2377 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2378 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2379 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2381 Объявляет — TArray<FWidgetReference> WidgetsToRemove;
2383 Перебор — for (const FWidgetReference& Widget : Widgets)
2385   Объявляет — UWidget* PreviewWidget = Widget.GetPreview();
2386   Объявляет — FGuid WidgetId = ActiveSequencer->FindObjectId(*PreviewWidget, MovieSceneSequenceID::Root);
2387   Если (WidgetId.IsValid() && WidgetId == ObjectId)
2389     Вызывает WidgetsToRemove.Add(Widget)
2393 Если (WidgetsToRemove.Num() == 0)
2395   Объявляет — FNotificationInfo Info(LOCTEXT("SelectedWidgetNotBound", "Selected Widget not Bound to Track"));
2396   Записывает в Info.FadeInDuration значение 0.1f
2397   Записывает в Info.FadeOutDuration значение 0.5f
2398   Записывает в Info.ExpireDuration значение 2.5f
2399   Объявляет — auto NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
2401   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
2402   Вызывает NotificationItem->ExpireAndFadeout()
2404 Иначе
2406   Вызывает MovieScene->Modify()
2407   Вызывает WidgetAnimation->Modify()
2409   Перебор — for (const FWidgetReference& Widget : WidgetsToRemove)
2411     Объявляет — UWidget* PreviewWidget = Widget.GetPreview();
2412     Вызывает WidgetAnimation->RemoveBinding(*PreviewWidget)
2414     Вызывает ActiveSequencer->PreAnimatedState.RestorePreAnimatedState(*PreviewWidget)
2417   Вызывает UpdateTrackName(ObjectId)
2418   Вызывает SyncSequencersMovieSceneData()
```

<a id="sym-1111156"></a>

## FWidgetBlueprintEditor::RemoveAllWidgetsFromTrack

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2422 · function

```
void FWidgetBlueprintEditor::RemoveAllWidgetsFromTrack(FGuid ObjectId)
```

AST · строки 2422–2455

```
2424 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveAllWidgetsFromTrack", "Remove All Widgets from Track"));
2426 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2427 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2428 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2430 Объявляет — UUserWidget* PreviewRoot = GetPreview();
2431 Вызывает check(PreviewRoot)
2433 Вызывает WidgetAnimation->Modify()
2434 Вызывает MovieScene->Modify()
2437 Перебор — for (TWeakObjectPtr<> WeakObject : ActiveSequencer->FindBoundObjects(ObjectId, MovieSceneSequenceID::Root))
2439   Если (UObject* Obj = WeakObject.Get())
2441     Вызывает ActiveSequencer->PreAnimatedState.RestorePreAnimatedState(*Obj)
2446 Цикл — for (int32 Index = WidgetAnimation->AnimationBindings.Num() - 1; Index >= 0; --Index)
2448   Если (WidgetAnimation->AnimationBindings[Index].AnimationGuid == ObjectId)
2450     Вызывает WidgetAnimation->AnimationBindings.RemoveAt(Index, EAllowShrinking::No)
2454 Вызывает SyncSequencersMovieSceneData()
```

<a id="sym-1111157"></a>

## FWidgetBlueprintEditor::RemoveMissingWidgetsFromTrack

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2457 · function

```
void FWidgetBlueprintEditor::RemoveMissingWidgetsFromTrack(FGuid ObjectId)
```

AST · строки 2457–2481

```
2459 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveMissingWidgetsFromTrack", "Remove Missing Widgets from Track"));
2461 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2462 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2463 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2465 Объявляет — UUserWidget* PreviewRoot = GetPreview();
2466 Вызывает check(PreviewRoot)
2468 Вызывает WidgetAnimation->Modify()
2469 Вызывает MovieScene->Modify()
2471 Цикл — for (int32 Index = WidgetAnimation->AnimationBindings.Num() - 1; Index >= 0; --Index)
2473   Объявляет — const FWidgetAnimationBinding& Binding = WidgetAnimation->AnimationBindings[Index];
2474   Если (Binding.AnimationGuid == ObjectId && Binding.FindRuntimeObject(*PreviewRoot->WidgetTree, *PreviewRoot, WidgetAnimation, ActiveSequencer->GetSharedPlaybackState()) == nullptr)
2476     Вызывает WidgetAnimation->AnimationBindings.RemoveAt(Index, EAllowShrinking::No)
2480 Вызывает UpdateTrackName(ObjectId)
```

<a id="sym-1111158"></a>

## FWidgetBlueprintEditor::ReplaceTrackWithWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2483 · function

```
void FWidgetBlueprintEditor::ReplaceTrackWithWidgets(TArray<FWidgetReference> Widgets,FGuid ObjectId)
```

AST · строки 2483–2540

```
2485 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2486 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2487 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2490 Объявляет — FText ExistingBindingName;
2491 Цикл — for (int32 Index = Widgets.Num()-1; Index >= 0; --Index)
2493   Объявляет — UWidget* PreviewWidget = Widgets[Index].GetPreview();
2494   Объявляет — FGuid WidgetId = ActiveSequencer->FindObjectId(*PreviewWidget, MovieSceneSequenceID::Root);
2495   Если (WidgetId.IsValid() && WidgetId != ObjectId)
2497     Вызывает Widgets.RemoveAt(Index, EAllowShrinking::No)
2499     Если (ExistingBindingName.IsEmpty())
2501       Записывает в ExistingBindingName значение MovieScene->GetObjectDisplayName(WidgetId)
2506 Если (Widgets.Num() == 0)
2508   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("WidgetAlreadyBound", "Widget already bound to {0}"), ExistingBindingName));
2509   Записывает в Info.FadeInDuration значение 0.1f
2510   Записывает в Info.FadeOutDuration значение 0.5f
2511   Записывает в Info.ExpireDuration значение 2.5f
2512   Объявляет — auto NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
2514   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
2515   Вызывает NotificationItem->ExpireAndFadeout()
2516   Завершает вызов без значения
2519 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ReplaceTrackWithSelectedWidgets", "Replace Track with Selected Widgets" ) );
2522 Вызывает WidgetAnimation->Modify()
2523 Вызывает MovieScene->Modify()
2526 Вызывает RemoveAllWidgetsFromTrack(ObjectId)
2529 Объявляет — FGuid NewGuid = ActiveSequencer->GetHandleToObject(Widgets[0].GetPreview());
2532 Вызывает MovieScene->MoveBindingContents(ObjectId, NewGuid)
2533 Вызывает MovieScene->RemovePossessable(ObjectId)
2536 Вызывает AddWidgetsToTrack(Widgets, NewGuid)
2538 Вызывает UpdateTrackName(NewGuid)
2539 Вызывает SyncSequencersMovieSceneData()
```

<a id="sym-1111159"></a>

## FWidgetBlueprintEditor::CanAddDynamicPossessionMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2542 · function

```
bool FWidgetBlueprintEditor::CanAddDynamicPossessionMenu()
```

AST · строки 2542–2555

```
2544 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2546 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2547 Если (!WidgetAnimation)
2549   Возвращает false
2552 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
2553 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = SequencerModule.FindSequenceEditor(WidgetAnimation->GetClass());
2554 Возвращает SequenceEditor && SequenceEditor->SupportsDirectorBlueprint(WidgetAnimation)
```

<a id="sym-1111160"></a>

## FWidgetBlueprintEditor::AddDynamicPossessionMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2557 · function

```
void FWidgetBlueprintEditor::AddDynamicPossessionMenu(FMenuBuilder & MenuBuilder,FGuid ObjectId)
```

AST · строки 2557–2634

```
2559 Объявляет — using namespace UE::Sequencer;
2561 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2563 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2564 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2566 Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectId);
2567 Если (!Possessable)
2569   Завершает вызов без значения
2572 Объявляет — FWidgetAnimationBinding* WidgetBinding = nullptr;
2574 Цикл — for (int32 Index = 0; Index < WidgetAnimation->AnimationBindings.Num(); ++Index)
2576   Объявляет — FWidgetAnimationBinding& Binding = WidgetAnimation->AnimationBindings[Index];
2577   Если (Binding.AnimationGuid == ObjectId)
2579     Записывает в WidgetBinding значение &Binding
2580     Выходит из ближайшего цикла или switch — break;
2584 Если (WidgetBinding)
2586   Объявляет — FDetailsViewArgs DetailsViewArgs;
2588   Записывает в DetailsViewArgs.bAllowSearch значение false
2589   Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
2590   Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
2591   Записывает в DetailsViewArgs.bHideSelectionTip значение true
2592   Записывает в DetailsViewArgs.bLockable значение false
2593   Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
2594   Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
2595   Записывает в DetailsViewArgs.bShowOptions значение false
2596   Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
2597   Записывает в DetailsViewArgs.bShowScrollBar значение false
2600   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
2602   Записывает в StructureViewArgs.bShowObjects значение false
2603   Записывает в StructureViewArgs.bShowAssets значение true
2604   Записывает в StructureViewArgs.bShowClasses значение true
2605   Записывает в StructureViewArgs.bShowInterfaces значение false
2608   Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor") .CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr);
2612   Вызывает StructureDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout( FMovieSceneDynamicBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieSceneDynamicBindingCustomization::MakeInstance, MovieScene, ObjectId, 0))
2620   Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FMovieSceneDynamicBindingContainer::StaticStruct());
2621   Объявляет — FMovieSceneDynamicBindingContainer* BufferContainer = (FMovieSceneDynamicBindingContainer*)StructOnScope->GetStructMemory();
2622   Записывает в BufferContainer->DynamicBinding значение WidgetBinding->DynamicBinding
2623   Вызывает StructureDetailsView->SetStructureData(StructOnScope)
2625   Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &FWidgetBlueprintEditor::OnFinishedChangingDynamicBindingProperties, StructOnScope, ObjectId)
2627   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DynamicBindingHeader", "Dynamic Binding"))
2629   Объявляет — TSharedRef<SWidget> Widget = StructureDetailsView->GetWidget().ToSharedRef();
2630   Вызывает MenuBuilder.AddWidget(Widget, FText())
2632   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1111161"></a>

## FWidgetBlueprintEditor::OnFinishedChangingDynamicBindingProperties

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2636 · function

```
void FWidgetBlueprintEditor::OnFinishedChangingDynamicBindingProperties(const FPropertyChangedEvent & ChangeEvent,TSharedPtr<FStructOnScope> ValueStruct,FGuid ObjectId)
```

AST · строки 2636–2675

```
2638 Объявляет — auto* Container = (FMovieSceneDynamicBindingContainer*)ValueStruct->GetStructMemory();
2640 Объявляет — using namespace UE::Sequencer;
2642 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2644 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2645 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2647 Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectId);
2648 Если (!Possessable)
2650   Завершает вызов без значения
2653 Объявляет — FWidgetAnimationBinding* WidgetBinding = nullptr;
2655 Цикл — for (int32 Index = 0; Index < WidgetAnimation->AnimationBindings.Num(); ++Index)
2657   Объявляет — FWidgetAnimationBinding& Binding = WidgetAnimation->AnimationBindings[Index];
2658   Если (Binding.AnimationGuid == ObjectId)
2660     Записывает в WidgetBinding значение &Binding
2661     Выходит из ближайшего цикла или switch — break;
2665 Если (WidgetBinding)
2667   Записывает в WidgetBinding->DynamicBinding значение Container->DynamicBinding
2671 Если (FMovieSceneEvaluationState* EvaluationState = ActiveSequencer->GetSharedPlaybackState()->FindCapability<FMovieSceneEvaluationState>())
2673   Вызывает EvaluationState->Invalidate(ObjectId, ActiveSequencer->GetFocusedTemplateID())
```

<a id="sym-1111162"></a>

## FWidgetBlueprintEditor::OnDebugObjectAccess

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2677 · function

```
void FWidgetBlueprintEditor::OnDebugObjectAccess(UObject * DebugObject)
```

AST · строки 2677–2690

```
2679 Если (DebugObject)
2681   Если (UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprintObj())
2683     Если (WidgetBlueprint->GetObjectBeingDebugged() != DebugObject)
2685       Вызывает WidgetBlueprint->SetObjectBeingDebugged(DebugObject)
2686       Вызывает RefreshMyBlueprint()
```

<a id="sym-1111163"></a>

## FWidgetBlueprintEditor::AddSlotTrack

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2692 · function

```
void FWidgetBlueprintEditor::AddSlotTrack(UPanelSlot * Slot)
```

AST · строки 2692–2696

```
2694 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2695 Вызывает ActiveSequencer->GetHandleToObject( Slot )
```

<a id="sym-1111164"></a>

## FWidgetBlueprintEditor::AddMaterialTrack

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2698 · function

```
void FWidgetBlueprintEditor::AddMaterialTrack(UWidget * Widget,TArray<FProperty * > MaterialPropertyPath,FText MaterialPropertyDisplayName)
```

AST · строки 2698–2730

```
2700 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2701 Объявляет — FGuid WidgetHandle = ActiveSequencer->GetHandleToObject( Widget );
2702 Если ( WidgetHandle.IsValid() )
2704   Объявляет — UMovieScene* MovieScene = ActiveSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
2706   Если (MovieScene->IsReadOnly())
2708     Завершает вызов без значения
2711   Объявляет — TArray<FName> MaterialPropertyNamePath;
2712   Перебор — for ( FProperty* Property : MaterialPropertyPath )
2714     Вызывает MaterialPropertyNamePath.Add( Property->GetFName() )
2716   Если ( MovieScene->FindTrack( UMovieSceneWidgetMaterialTrack::StaticClass(), WidgetHandle, WidgetMaterialTrackUtilities::GetTrackNameFromPropertyNamePath( MaterialPropertyNamePath ) ) == nullptr)
2718     Объявляет — const FScopedTransaction Transaction( LOCTEXT( "AddWidgetMaterialTrack", "Add widget material track" ) );
2720     Вызывает MovieScene->Modify()
2722     Объявляет — UMovieSceneWidgetMaterialTrack* NewTrack = Cast<UMovieSceneWidgetMaterialTrack>( MovieScene->AddTrack( UMovieSceneWidgetMaterialTrack::StaticClass(), WidgetHandle ) );
2723     Вызывает NewTrack->Modify()
2724     Вызывает NewTrack->SetBrushPropertyNamePath( MaterialPropertyNamePath )
2725     Вызывает NewTrack->SetDisplayName( FText::Format( LOCTEXT( "TrackDisplayNameFormat", "{0}"), MaterialPropertyDisplayName ) )
2727     Вызывает SyncSequencersMovieSceneData()
```

<a id="sym-1111165"></a>

## FWidgetBlueprintEditor::OnMovieSceneDataChanged

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2732 · function

```
void FWidgetBlueprintEditor::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

Выполняет присваивание bRefreshGeneratedClassAnimations из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2732–2735

```
2734 Записывает в bRefreshGeneratedClassAnimations значение true
```

<a id="sym-1111166"></a>

## FWidgetBlueprintEditor::OnMovieSceneBindingsPasted

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2737 · function

```
void FWidgetBlueprintEditor::OnMovieSceneBindingsPasted(const TArray<FMovieSceneBinding> & BindingsPasted)
```

AST · строки 2737–2799

```
2739 Объявляет — TArray<FObjectAndDisplayName> BindableObjects;
2741 Вызывает GetBindableObjects(GetPreview()->WidgetTree, BindableObjects)
2744 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2745 Объявляет — UMovieSceneSequence* AnimationSequence = ActiveSequencer->GetFocusedMovieSceneSequence();
2746 Объявляет — UObject* BindingContext = GetAnimationPlaybackContext();
2749 Перебор — for (const FMovieSceneBinding& BindingPasted : BindingsPasted)
2751   Объявляет — FMovieScenePossessable* Possessable = AnimationSequence->GetMovieScene()->FindPossessable(BindingPasted.GetObjectGuid());
2752   Объявляет — FText BindingPastedName = AnimationSequence->GetMovieScene()->GetObjectDisplayName(BindingPasted.GetObjectGuid());
2753   Если (Possessable && !Possessable->GetParent().IsValid())
2755     Перебор — for (FObjectAndDisplayName& BindableObject : BindableObjects)
2757       Если (BindableObject.DisplayName.EqualTo(BindingPastedName))
2759         Вызывает AnimationSequence->BindPossessableObject(BindingPasted.GetObjectGuid(), *BindableObject.Object, BindingContext)
2760         Выходит из ближайшего цикла или switch — break;
2767 Перебор — for (const FMovieSceneBinding& BindingPasted : BindingsPasted)
2769   Объявляет — FMovieScenePossessable* Possessable = AnimationSequence->GetMovieScene()->FindPossessable(BindingPasted.GetObjectGuid());
2770   Объявляет — FText BindingPastedName = AnimationSequence->GetMovieScene()->GetObjectDisplayName(BindingPasted.GetObjectGuid());
2771   Если (Possessable && Possessable->GetParent().IsValid())
2773     Перебор — for (FObjectAndDisplayName& BindableObject : BindableObjects)
2775       Объявляет — UPanelSlot* PanelSlot = Cast<UPanelSlot>(BindableObject.Object);
2776       Если (PanelSlot && PanelSlot->Content)
2778         Объявляет — FGuid ParentGuid = AnimationSequence->FindPossessableObjectId(*PanelSlot->Content, BindingContext);
2780         Если (ParentGuid == Possessable->GetParent())
2782           Вызывает AnimationSequence->BindPossessableObject(BindingPasted.GetObjectGuid(), *BindableObject.Object, BindingContext)
2783           Выходит из ближайшего цикла или switch — break;
2787         Если (BindableObject.Object->GetFName() == BindingPastedName.ToString())
2790           Вызывает ActiveSequencer->GetHandleToObject(BindableObject.Object)
2792           Вызывает AnimationSequence->GetMovieScene()->RemovePossessable(BindingPasted.GetObjectGuid())
2793           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1111167"></a>

## FWidgetBlueprintEditor::SyncSelectedWidgetsWithSequencerSelection

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2801 · function

```
void FWidgetBlueprintEditor::SyncSelectedWidgetsWithSequencerSelection(TArray<FGuid> ObjectGuids)
```

AST · строки 2801–2836

```
2803 Если (bUpdatingSequencerSelection)
2805   Завершает вызов без значения
2808 Объявляет — TGuardValue<bool> Guard(bUpdatingExternalSelection, true);
2810 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2811 Объявляет — UMovieSceneSequence* AnimationSequence = ActiveSequencer->GetFocusedMovieSceneSequence();
2812 Объявляет — UObject* BindingContext = GetAnimationPlaybackContext();
2813 Объявляет — TSet<FWidgetReference> SequencerSelectedWidgets;
2814 Перебор — for (FGuid Guid : ObjectGuids)
2816   Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
2817   Вызывает AnimationSequence->LocateBoundObjects(Guid, UE::UniversalObjectLocator::FResolveParams(BindingContext), ActiveSequencer->GetSharedPlaybackState(), BoundObjects)
2818   Если (BoundObjects.Num() == 0)
2820     Переходит к следующей итерации — continue;
2822   Иначе
2822     Если (Cast<UPanelSlot>(BoundObjects[0]))
2824       Вызывает SequencerSelectedWidgets.Add(GetReferenceFromPreview(Cast<UPanelSlot>(BoundObjects[0])->Content))
2826     Иначе
2828       Объявляет — UWidget* BoundWidget = Cast<UWidget>(BoundObjects[0]);
2829       Вызывает SequencerSelectedWidgets.Add(GetReferenceFromPreview(BoundWidget))
2832 Если (SequencerSelectedWidgets.Num() != 0)
2834   Вызывает SelectWidgets(SequencerSelectedWidgets, false)
```

<a id="sym-1111168"></a>

## FWidgetBlueprintEditor::SyncSequencerSelectionToSelectedWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2838 · function

```
void FWidgetBlueprintEditor::SyncSequencerSelectionToSelectedWidgets()
```

AST · строки 2838–2859

```
2840 Если (bUpdatingExternalSelection)
2842   Завершает вызов без значения
2845 Объявляет — TGuardValue<bool> Guard(bUpdatingSequencerSelection, true);
2847 Перебор — for (TWeakPtr<ISequencer> SequencerPtr : Sequencers)
2849   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
2851     Если (Sequencer->GetSequencerSettings()->GetShowSelectedNodesOnly())
2853       Вызывает Sequencer->RefreshTree()
2856     Вызывает Sequencer->ExternalSelectionHasChanged()
```

<a id="sym-1111169"></a>

## FWidgetBlueprintEditor::SyncSequencersMovieSceneData

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2861 · function

```
void FWidgetBlueprintEditor::SyncSequencersMovieSceneData()
```

AST · строки 2861–2870

```
2863 Перебор — for (TWeakPtr<ISequencer> SequencerPtr : Sequencers)
2865   Если (TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
2867     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1111170"></a>

## FWidgetBlueprintEditor::UpdateTrackName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditor.cpp, строка 2872 · function

```
void FWidgetBlueprintEditor::UpdateTrackName(FGuid ObjectId)
```

AST · строки 2872–2905

```
2874 Объявляет — UUserWidget* PreviewRoot = GetPreview();
2875 Объявляет — UObject* BindingContext = GetAnimationPlaybackContext();
2877 Объявляет — TSharedPtr<ISequencer>& ActiveSequencer = GetSequencer();
2878 Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(ActiveSequencer->GetFocusedMovieSceneSequence());
2879 Объявляет — UMovieScene* MovieScene = WidgetAnimation->GetMovieScene();
2881 Объявляет — const TArray<FWidgetAnimationBinding>& WidgetBindings = WidgetAnimation->GetBindings();
2883 Перебор — for (FWidgetAnimationBinding& Binding : WidgetAnimation->AnimationBindings)
2885   Если (Binding.AnimationGuid != ObjectId)
2887     Переходит к следующей итерации — continue;
2890   Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
2891   Вызывает WidgetAnimation->LocateBoundObjects(ObjectId, UE::UniversalObjectLocator::FResolveParams(BindingContext), ActiveSequencer->GetSharedPlaybackState(), BoundObjects)
2893   Если (BoundObjects.Num() > 0)
2895     Объявляет — FString NewLabel = Binding.WidgetName.ToString();
2896     Если (BoundObjects.Num() > 1)
2898       Вызывает NewLabel.Append(FString::Printf(TEXT(" (%d)"), BoundObjects.Num()))
2901     Вызывает MovieScene->SetObjectDisplayName(ObjectId, FText::FromString(NewLabel))
2902     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1111171"></a>

## SBlueprintModeSeparator::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 33 · function

```
SBlueprintModeSeparator::SLATE_BEGIN_ARGS(SBlueprintModeSeparator)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1111172"></a>

## SBlueprintModeSeparator::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 34 · function

```
SBlueprintModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 34–43

```
38 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-1111173"></a>

## SBlueprintModeSeparator::ComputeDesiredSize

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 46 · function

```
FVector2D SBlueprintModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 46–51

```
48 Объявляет — const float Height = 20.0f;
49 Объявляет — const float Thickness = 16.0f;
50 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-1111174"></a>

## FWidgetBlueprintEditorToolbar::FWidgetBlueprintEditorToolbar

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 58 · function

```
FWidgetBlueprintEditorToolbar::FWidgetBlueprintEditorToolbar(TSharedPtr<FWidgetBlueprintEditor> & InWidgetEditor)
```

AST · строки 58–61

```
59 Инициализирует — : WidgetEditor(InWidgetEditor)
60 Пустое тело функции.
```

<a id="sym-1111175"></a>

## FWidgetBlueprintEditorToolbar::AddWidgetBlueprintEditorModesToolbar

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 63 · function

```
void FWidgetBlueprintEditorToolbar::AddWidgetBlueprintEditorModesToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 63–72

```
65 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = WidgetEditor.Pin();
67 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, BlueprintEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FWidgetBlueprintEditorToolbar::FillWidgetBlueprintEditorModesToolbar))
```

<a id="sym-1111176"></a>

## FWidgetBlueprintEditorToolbar::FillWidgetBlueprintEditorModesToolbar

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 74 · function

```
void FWidgetBlueprintEditorToolbar::FillWidgetBlueprintEditorModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 74–143

```
76 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = WidgetEditor.Pin();
77 Объявляет — UBlueprint* BlueprintObj = BlueprintEditorPtr->GetBlueprintObj();
79 Если ( !BlueprintObj || (!FBlueprintEditorUtils::IsLevelScriptBlueprint(BlueprintObj) && !FBlueprintEditorUtils::IsInterfaceBlueprint(BlueprintObj) && !BlueprintObj->bIsNewlyCreated) )
85   Объявляет — TAttribute<FName> GetActiveMode(BlueprintEditorPtr.ToSharedRef(), &FBlueprintEditor::GetCurrentMode);
86   Объявляет — FOnModeChangeRequested SetActiveMode = FOnModeChangeRequested::CreateSP(BlueprintEditorPtr.ToSharedRef(), &FBlueprintEditor::SetCurrentMode);
89   Вызывает BlueprintEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(4.0f, 1.0f)))
91   Вызывает BlueprintEditorPtr->AddToolbarWidget( SNew(SModeWidget, FWidgetBlueprintApplicationModes::GetLocalizedMode(FWidgetBlueprintApplicationModes::DesignerMode), FWidgetBlueprintApplicationModes::DesignerMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("DesignerModeButtonTooltip", "Switch to Blueprint Designer Mode"), nullptr, TEXT("Shared/Editors/BlueprintEditor"), TEXT("DesignerMode"))) .IconImage(FAppStyle::GetBrush("UMGEditor.SwitchToDesigner")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("DesignerMode"))) )
104   Вызывает BlueprintEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
106   Вызывает BlueprintEditorPtr->AddToolbarWidget( SNew(SModeWidget, FWidgetBlueprintApplicationModes::GetLocalizedMode(FWidgetBlueprintApplicationModes::GraphMode), FWidgetBlueprintApplicationModes::GraphMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .CanBeSelected(BlueprintEditorPtr.Get(), &FBlueprintEditor::IsEditingSingleBlueprint) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("GraphModeButtonTooltip", "Switch to Graph Editing Mode"), nullptr, TEXT("Shared/Editors/BlueprintEditor"), TEXT("GraphMode"))) .IconImage(FAppStyle::GetBrush("FullBlueprintEditor.SwitchToScriptingMode")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("GraphMode"))) )
121   Вызывает BlueprintEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
123   Если (FWidgetBlueprintApplicationModes::IsPreviewModeEnabled())
125     Вызывает BlueprintEditorPtr->AddToolbarWidget( SNew(SModeWidget, FWidgetBlueprintApplicationModes::GetLocalizedMode(FWidgetBlueprintApplicationModes::PreviewMode), FWidgetBlueprintApplicationModes::PreviewMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .CanBeSelected(BlueprintEditorPtr.Get(), &FBlueprintEditor::IsEditingSingleBlueprint) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("PreviewModeButtonTooltip", "Switch to Preview Mode"), nullptr, TEXT("Shared/Editors/BlueprintEditor"), TEXT("DebugMode"))) .IconImage(FAppStyle::GetBrush("BlueprintDebugger.TabIcon")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("PreviewMode"))) )
140     Вызывает BlueprintEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
```

<a id="sym-1111177"></a>

## FWidgetBlueprintEditorToolbar::AddWidgetReflector

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 146 · function

```
void FWidgetBlueprintEditorToolbar::AddWidgetReflector(UToolMenu * InMenu)
```

AST · строки 146–161

```
148 Объявляет — FToolMenuSection& Section = InMenu->AddSection("WidgetTools");
149 Записывает в Section.InsertPosition значение FToolMenuInsert("SourceControl", EToolMenuInsertType::After)
151 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "OpenWidgetReflector", FUIAction( FExecuteAction::CreateLambda([=] { FGlobalTabmanager::Get()->TryInvokeTab(FTabId("WidgetReflector")); }), FCanExecuteAction() ) , LOCTEXT("OpenWidgetReflector", "Widget Reflector") , LOCTEXT("OpenWidgetReflectorToolTip", "Opens the Widget Reflector, a handy tool for diagnosing problems with live widgets.") , FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "WidgetReflector.Icon") ))
```

<a id="sym-1111178"></a>

## FWidgetBlueprintEditorToolbar::AddWidgetReflector::__anon3f2a83a80102

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 154 · function

```
FWidgetBlueprintEditorToolbar::AddWidgetReflector::__anon3f2a83a80102
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [=]
154 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("WidgetReflector"))
```

<a id="sym-1111179"></a>

## FWidgetBlueprintEditorToolbar::AddToolPalettes

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 163 · function

```
void FWidgetBlueprintEditorToolbar::AddToolPalettes(UToolMenu * InMenu)
```

AST · строки 163–174

```
166 Перебор — for (TSharedPtr<FUICommandInfo>& Command : WidgetEditor.Pin()->ToolPaletteCommands)
168   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("UMGToolPalette");
169   Вызывает Section.AddDynamicEntry(Command->GetCommandName(), FNewToolMenuSectionDelegate::CreateLambda([this, Command](FToolMenuSection& InSection) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Command)); }))
```

<a id="sym-1111180"></a>

## FWidgetBlueprintEditorToolbar::AddToolPalettes::__anon3f2a83a80202

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.cpp, строка 170 · function

```
FWidgetBlueprintEditorToolbar::AddToolPalettes::__anon3f2a83a80202(FToolMenuSection& InSection)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this, Command]
171 Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Command))
```

<a id="sym-1111181"></a>

## FWidgetBlueprintEditorToolbar::FWidgetBlueprintEditorToolbar

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.h, строка 20 · prototype

```
FWidgetBlueprintEditorToolbar::FWidgetBlueprintEditorToolbar(TSharedPtr<FWidgetBlueprintEditor> & InWidgetEditor)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111174)

Комментарий исходника

```
Constructor
```

<a id="sym-1111182"></a>

## FWidgetBlueprintEditorToolbar::AddWidgetBlueprintEditorModesToolbar

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.h, строка 25 · prototype

```
void FWidgetBlueprintEditorToolbar::AddWidgetBlueprintEditorModesToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111175)

Комментарий исходника

```
Builds the modes toolbar for the widget blueprint editor.
```

<a id="sym-1111183"></a>

## FWidgetBlueprintEditorToolbar::AddWidgetReflector

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.h, строка 27 · prototype

```
void FWidgetBlueprintEditorToolbar::AddWidgetReflector(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111177)

<a id="sym-1111184"></a>

## FWidgetBlueprintEditorToolbar::AddToolPalettes

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.h, строка 29 · prototype

```
void FWidgetBlueprintEditorToolbar::AddToolPalettes(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111179)

<a id="sym-1111185"></a>

## FWidgetBlueprintEditorToolbar::FillWidgetBlueprintEditorModesToolbar

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorToolbar.h, строка 33 · prototype

```
void FWidgetBlueprintEditorToolbar::FillWidgetBlueprintEditorModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111176)

<a id="sym-1111186"></a>

## FWidgetObjectTextFactory::FWidgetObjectTextFactory

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 72 · function

```
FWidgetObjectTextFactory::FWidgetObjectTextFactory()
```

AST · строки 72–75

```
73 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
74 Пустое тело функции.
```

<a id="sym-1111187"></a>

## FWidgetObjectTextFactory::CanCreateClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 79 · function

```
bool FWidgetObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 79–86

```
81 Объявляет — const bool bIsWidget = ObjectClass->IsChildOf(UWidget::StaticClass());
82 Объявляет — const bool bIsSlot = ObjectClass->IsChildOf(UPanelSlot::StaticClass());
83 Объявляет — const bool bIsSlotMetaData = ObjectClass->IsChildOf(UWidgetSlotPair::StaticClass());
85 Возвращает bIsWidget || bIsSlot || bIsSlotMetaData
```

<a id="sym-1111188"></a>

## FWidgetObjectTextFactory::ProcessConstructedObject

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 88 · function

```
void FWidgetObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 88–100

```
90 Вызывает check(NewObject)
92 Если ( UWidget* Widget = Cast<UWidget>(NewObject) )
94   Вызывает NewWidgetMap.Add(Widget->GetFName(), Widget)
96 Иначе
96   Если ( UWidgetSlotPair* SlotMetaData = Cast<UWidgetSlotPair>(NewObject) )
98     Вызывает MissingSlotData.Add(SlotMetaData->GetWidgetName(), SlotMetaData)
```

<a id="sym-1111189"></a>

## FWidgetBlueprintEditorUtils::VerifyWidgetRename

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 113 · function

```
bool FWidgetBlueprintEditorUtils::VerifyWidgetRename(TSharedRef<class FWidgetBlueprintEditor> BlueprintEditor,FWidgetReference Widget,const FText & NewName,FText & OutErrorMessage)
```

AST · строки 113–117

```
115 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor->GetWidgetBlueprintObj();
116 Возвращает FWidgetBlueprintOperationUtils::VerifyWidgetRename(Blueprint, Widget.GetTemplate(), NewName, OutErrorMessage)
```

<a id="sym-1111190"></a>

## FWidgetBlueprintEditorUtils::SetDesiredFocus

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 119 · function

```
void FWidgetBlueprintEditorUtils::SetDesiredFocus(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,const FName DesiredFocusWidgetName)
```

AST · строки 119–122

```
121 Вызывает SetDesiredFocus(BlueprintEditor->GetWidgetBlueprintObj(), DesiredFocusWidgetName)
```

<a id="sym-1111191"></a>

## FWidgetBlueprintEditorUtils::SetDesiredFocus

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 124 · function

```
void FWidgetBlueprintEditorUtils::SetDesiredFocus(UWidgetBlueprint * Blueprint,const FName & DesiredFocusWidgetName)
```

AST · строки 124–151

```
126 Если (Blueprint)
128   Если (Blueprint->GeneratedClass)
130     Если (UUserWidget* WidgetCDO = Blueprint->GeneratedClass->GetDefaultObject<UUserWidget>())
132       Вызывает WidgetCDO->SetFlags(RF_Transactional)
133       Вызывает WidgetCDO->Modify()
134       Вызывает WidgetCDO->SetDesiredFocusWidget(DesiredFocusWidgetName)
138   Объявляет — constexpr bool bFocusIfOpen = false;
139   Объявляет — FWidgetBlueprintEditor* BlueprintEditor = static_cast<FWidgetBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, bFocusIfOpen));
140   Если (BlueprintEditor)
142     Если (UUserWidget* PreviewWidget = BlueprintEditor->GetPreview())
145       Вызывает PreviewWidget->SetFlags(RF_Transactional)
146       Вызывает PreviewWidget->Modify()
147       Вызывает PreviewWidget->SetDesiredFocusWidget(DesiredFocusWidgetName)
```

<a id="sym-1111192"></a>

## FWidgetBlueprintEditorUtils::ReplaceDesiredFocus

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 154 · function

```
void FWidgetBlueprintEditorUtils::ReplaceDesiredFocus(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,const FName & OldName,const FName & NewName)
```

AST · строки 154–157

```
156 Вызывает ReplaceDesiredFocus(BlueprintEditor->GetWidgetBlueprintObj(), OldName, NewName)
```

<a id="sym-1111193"></a>

## FWidgetBlueprintEditorUtils::ReplaceDesiredFocus

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 159 · function

```
void FWidgetBlueprintEditorUtils::ReplaceDesiredFocus(UWidgetBlueprint * Blueprint,const FName & OldName,const FName & NewName)
```

AST · строки 159–189

```
161 Если (Blueprint && Blueprint->GeneratedClass)
163   Если (UUserWidget* WidgetCDO = Blueprint->GeneratedClass->GetDefaultObject<UUserWidget>())
166     Если (WidgetCDO->GetDesiredFocusWidgetName() == OldName)
168       Вызывает WidgetCDO->SetFlags(RF_Transactional)
169       Вызывает WidgetCDO->Modify()
170       Вызывает WidgetCDO->SetDesiredFocusWidget(NewName)
172       Объявляет — constexpr bool bFocusIfOpen = false;
173       Объявляет — FWidgetBlueprintEditor* BlueprintEditor = static_cast<FWidgetBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, bFocusIfOpen));
174       Если (BlueprintEditor)
176         Если (UUserWidget* PreviewWidget = BlueprintEditor->GetPreview())
178           Вызывает ensure(PreviewWidget->GetDesiredFocusWidgetName() == OldName)
181           Вызывает PreviewWidget->SetFlags(RF_Transactional)
182           Вызывает PreviewWidget->Modify()
183           Вызывает PreviewWidget->SetDesiredFocusWidget(NewName)
```

<a id="sym-1111194"></a>

## FWidgetBlueprintEditorUtils::RenameWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 191 · function

```
bool FWidgetBlueprintEditorUtils::RenameWidget(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,const FName & OldObjectName,const FString & NewDisplayName)
```

AST · строки 191–199

```
193 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor->GetWidgetBlueprintObj();
194 Вызывает check(Blueprint)
196 Объявляет — UWidget* Widget = Blueprint->WidgetTree->FindWidget(OldObjectName);
197 Вызывает check(Widget)
198 Возвращает FWidgetBlueprintOperationUtils::RenameWidget(Blueprint, Widget, NewDisplayName)
```

<a id="sym-1111195"></a>

## FWidgetBlueprintEditorUtils::CreateWidgetContextMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 201 · function

```
void FWidgetBlueprintEditorUtils::CreateWidgetContextMenu(FMenuBuilder & MenuBuilder,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,FVector2D TargetLocation)
```

AST · строки 201–273

```
203 Записывает в BlueprintEditor->PasteDropLocation значение TargetLocation
205 Объявляет — TSet<FWidgetReference> Widgets = BlueprintEditor->GetSelectedWidgets();
206 Объявляет — UWidgetBlueprint* BP = BlueprintEditor->GetWidgetBlueprintObj();
208 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("Edit", "Edit"))
210 Вызывает MenuBuilder.PushCommandList(BlueprintEditor->DesignerCommandList.ToSharedRef())
212 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
213 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
214 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
215 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
216 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
219 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FindReferences_Label", "Find References"), LOCTEXT("FindReferences_Tooltip", "Options for finding references to class members"), FNewMenuDelegate::CreateStatic(&FGraphEditorCommands::BuildFindReferencesMenu), false, FSlateIcon() )
227 Вызывает MenuBuilder.PopCommandList()
229 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
231 Вызывает MenuBuilder.EndSection()
233 Вызывает MenuBuilder.BeginSection("Actions")
235 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "EditBlueprint_Label", "Edit Widget Blueprint..." ), LOCTEXT( "EditBlueprint_Tooltip", "Open the selected Widget Blueprint(s) for edit." ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic( &FWidgetBlueprintEditorUtils::ExecuteOpenSelectedWidgetsForEdit, Widgets ), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic( &FWidgetBlueprintEditorUtils::CanOpenSelectedWidgetsForEdit, Widgets ) ) )
247 Если (!FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked(Widgets))
249   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("WidgetTree_WrapWith", "Wrap With..."), LOCTEXT("WidgetTree_WrapWithToolTip", "Wraps the currently selected widgets inside of another container widget"), FNewMenuDelegate::CreateStatic(&FWidgetBlueprintEditorUtils::BuildWrapWithMenu, BlueprintEditor, BP, Widgets) )
255   Если (Widgets.Num() == 1)
257     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("WidgetTree_ReplaceWith", "Replace With..."), LOCTEXT("WidgetTree_ReplaceWithToolTip", "Replaces the currently selected widget, with another widget"), FNewMenuDelegate::CreateStatic(&FWidgetBlueprintEditorUtils::BuildReplaceWithMenu, BlueprintEditor, BP, Widgets) )
265 Вызывает MenuBuilder.EndSection()
267 Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
268 Объявляет — const TArrayView<const TSharedPtr<IWidgetContextMenuExtension>> ContextMenuExtensions = EditorModule.GetWidgetContextMenuExtensibilityManager()->GetExtensions();
269 Перебор — for (const TSharedPtr<IWidgetContextMenuExtension>& ContextMenuExtension : ContextMenuExtensions)
271   Вызывает ContextMenuExtension->ExtendContextMenu(MenuBuilder, BlueprintEditor, TargetLocation)
```

<a id="sym-1111196"></a>

## FWidgetBlueprintEditorUtils::ExecuteOpenSelectedWidgetsForEdit

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 275 · function

```
void FWidgetBlueprintEditorUtils::ExecuteOpenSelectedWidgetsForEdit(TSet<FWidgetReference> SelectedWidgets)
```

AST · строки 275–281

```
277 Перебор — for ( auto& Widget : SelectedWidgets )
279   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset( Widget.GetTemplate()->GetClass()->ClassGeneratedBy )
```

<a id="sym-1111197"></a>

## FWidgetBlueprintEditorUtils::CanOpenSelectedWidgetsForEdit

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 283 · function

```
bool FWidgetBlueprintEditorUtils::CanOpenSelectedWidgetsForEdit(TSet<FWidgetReference> SelectedWidgets)
```

AST · строки 283–297

```
285 Объявляет — bool bCanOpenAllForEdit = SelectedWidgets.Num() > 0;
286 Перебор — for ( auto& Widget : SelectedWidgets )
288   Объявляет — auto Blueprint = Widget.GetTemplate()->GetClass()->ClassGeneratedBy;
289   Если ( !Blueprint || !Blueprint->IsA( UWidgetBlueprint::StaticClass() ) )
291     Записывает в bCanOpenAllForEdit значение false
292     Выходит из ближайшего цикла или switch — break;
296 Возвращает bCanOpenAllForEdit
```

<a id="sym-1111198"></a>

## FWidgetBlueprintEditorUtils::DeleteWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 299 · function

```
void FWidgetBlueprintEditorUtils::DeleteWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * Blueprint,TSet<FWidgetReference> Widgets,bool bSilentDelete)
```

AST · строки 299–302

```
301 Вызывает DeleteWidgets(Blueprint, ResolveWidgetTemplates(Widgets), bSilentDelete ? EDeleteWidgetWarningType::DeleteSilently : EDeleteWidgetWarningType::WarnAndAskUser)
```

<a id="sym-1111199"></a>

## FWidgetBlueprintEditorUtils::DeleteWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 304 · function

```
void FWidgetBlueprintEditorUtils::DeleteWidgets(UWidgetBlueprint * Blueprint,TSet<UWidget * > Widgets,EDeleteWidgetWarningType WarningType)
```

AST · строки 304–415

```
306 Если ( Widgets.Num() > 0 )
309   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveWidget", "Remove Widget"));
310   Объявляет — TArray<UWidget*> UsedVariables;
311   Объявляет — TArray<FText> WidgetNames;
312   Объявляет — const bool bIncludeChildrenVariables = true;
313   Вызывает FindUsedVariablesForWidgets(Widgets, Blueprint, UsedVariables, WidgetNames, bIncludeChildrenVariables)
315   Если (WarningType == EDeleteWidgetWarningType::WarnAndAskUser && UsedVariables.Num()!= 0 && !ShouldContinueDeleteOperation(Blueprint, WidgetNames))
317     Вызывает Transaction.Cancel()
318     Завершает вызов без значения
321   Вызывает Blueprint->WidgetTree->SetFlags(RF_Transactional)
322   Вызывает Blueprint->WidgetTree->Modify()
323   Вызывает Blueprint->Modify()
325   Объявляет — bool bRemoved = false;
326   Перебор — for (UWidget* Item : Widgets)
328     Объявляет — UWidget* WidgetTemplate = Item;
329     Вызывает WidgetTemplate->SetFlags(RF_Transactional)
330     Объявляет — const FName WidgetName = WidgetTemplate->GetFName();
332     Цикл — for (int32 BindingIndex = Blueprint->Bindings.Num() - 1; BindingIndex >= 0; BindingIndex--)
334       Объявляет — FDelegateEditorBinding& Binding = Blueprint->Bindings[BindingIndex];
335       Если (Binding.ObjectName == WidgetTemplate->GetName())
337         Вызывает Blueprint->Bindings.RemoveAt(BindingIndex)
342     Объявляет — UPanelWidget* Parent = WidgetTemplate->GetParent();
343     Если ( Parent )
345       Вызывает Parent->SetFlags(RF_Transactional)
346       Вызывает Parent->Modify()
350     Вызывает WidgetTemplate->Modify()
352     Обновляет bRemoved операцией |= с Blueprint->WidgetTree->RemoveWidget(WidgetTemplate)
356     Если ( WidgetTemplate->GetParent() == nullptr )
358       Обновляет bRemoved операцией |= с FindAndRemoveNamedSlotContent(WidgetTemplate, Blueprint->WidgetTree)
361     Если (UsedVariables.Contains(WidgetTemplate))
363       Вызывает FBlueprintEditorUtils::RemoveVariableNodes(Blueprint, WidgetTemplate->GetFName())
367     Вызывает ReplaceDesiredFocus(Blueprint, WidgetTemplate->GetFName(), FName())
370     Вызывает WidgetTemplate->Rename(nullptr, GetTransientPackage())
373     Объявляет — const bool bHasWidgetWithSameName = Blueprint->GetAllSourceWidgets().ContainsByPredicate([WidgetName](const UWidget* Widget) { return WidgetName == Widget->GetFName(); });
377     Если (!bHasWidgetWithSameName)
379       Вызывает Blueprint->OnVariableRemoved(WidgetName)
383     Объявляет — TArray<UWidget*> ChildWidgets;
384     Вызывает UWidgetTree::GetChildWidgets(WidgetTemplate, ChildWidgets)
385     Перебор — for ( UWidget* Widget : ChildWidgets )
387       Объявляет — const FName ChildWidgetName = Widget->GetFName();
388       Вызывает Widget->SetFlags(RF_Transactional)
389       Вызывает Widget->Modify()
390       Если (UsedVariables.Contains(Widget))
392         Вызывает FBlueprintEditorUtils::RemoveVariableNodes(Blueprint, Widget->GetFName())
394       Вызывает Widget->Rename(nullptr, GetTransientPackage())
397       Объявляет — const bool bHasChildWidgetWithSameName = Blueprint->GetAllSourceWidgets().ContainsByPredicate([ChildWidgetName](const UWidget* Widget) { return ChildWidgetName == Widget->GetFName(); });
401       Если (!bHasChildWidgetWithSameName)
403         Вызывает Blueprint->OnVariableRemoved(ChildWidgetName)
410   Если ( bRemoved )
412     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-1111200"></a>

## FWidgetBlueprintEditorUtils::DeleteWidgets::__anonebf641a60102

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 374 · function

```
FWidgetBlueprintEditorUtils::DeleteWidgets::__anonebf641a60102(const UWidget* Widget)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [WidgetName]
375 Возвращает WidgetName == Widget->GetFName()
```

<a id="sym-1111201"></a>

## FWidgetBlueprintEditorUtils::DeleteWidgets::__anonebf641a60202

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 398 · function

```
FWidgetBlueprintEditorUtils::DeleteWidgets::__anonebf641a60202(const UWidget* Widget)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [ChildWidgetName]
399 Возвращает ChildWidgetName == Widget->GetFName()
```

<a id="sym-1111202"></a>

## FWidgetBlueprintEditorUtils::FindUsedVariablesForWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 417 · function

```
void FWidgetBlueprintEditorUtils::FindUsedVariablesForWidgets(const TSet<UWidget * > & Widgets,const UWidgetBlueprint * BP,TArray<UWidget * > & UsedVariables,TArray<FText> & WidgetNames,bool bIncludeVariablesOnChildren)
```

AST · строки 417–440

```
419 Объявляет — TSet<UWidget*> AllWidgets;
420 Вызывает AllWidgets.Reserve(Widgets.Num())
421 Перебор — for (UWidget* Item : Widgets)
423   Вызывает AllWidgets.Add(Item)
424   Если (bIncludeVariablesOnChildren)
426     Объявляет — TArray<UWidget*> ChildWidgets;
427     Вызывает UWidgetTree::GetChildWidgets(Item, ChildWidgets)
428     Вызывает AllWidgets.Append(ChildWidgets)
432 Перебор — for (UWidget* Widget : AllWidgets)
434   Если (FBlueprintEditorUtils::IsVariableUsed(BP, Widget->GetFName()))
436     Вызывает WidgetNames.Add(FText::FromName(Widget->GetFName()))
437     Вызывает UsedVariables.Add(Widget)
```

<a id="sym-1111203"></a>

## FWidgetBlueprintEditorUtils::ShouldContinueDeleteOperation

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 442 · function

```
bool FWidgetBlueprintEditorUtils::ShouldContinueDeleteOperation(UWidgetBlueprint * BP,const TArray<FText> & WidgetNames)
```

AST · строки 442–463

```
445 Если (WidgetNames.Num())
447   Объявляет — FText ConfirmDelete = FText::Format(LOCTEXT("ConfirmDeleteVariableInUse", "One or more widgets are in use in the graph! Do you really want to delete them? \n\n {0}"), FText::Join(LOCTEXT("ConfirmDeleteVariableInUsedDelimiter", " \n "), WidgetNames));
451   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("DeleteVar", "Delete widgets"), "DeleteWidgetsInUse_Warning");
452   Записывает в Info.ConfirmText значение LOCTEXT("DeleteVariable_Yes", "Yes")
453   Записывает в Info.CancelText значение LOCTEXT("DeleteVariable_No", "No")
455   Объявляет — FSuppressableWarningDialog DeleteVariableInUse(Info);
456   Если (DeleteVariableInUse.ShowModal() == FSuppressableWarningDialog::Cancel)
458     Возвращает false
462 Возвращает true
```

<a id="sym-1111204"></a>

## FWidgetBlueprintEditorUtils::ShouldContinueReplaceOperation

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 466 · function

```
bool FWidgetBlueprintEditorUtils::ShouldContinueReplaceOperation(UWidgetBlueprint * BP,const TArray<FText> & WidgetNames)
```

AST · строки 466–487

```
469 Если (WidgetNames.Num())
471   Объявляет — FText ConfirmDelete = FText::Format(LOCTEXT("ConfirmReplaceWidgetWithVariableInUse", "One or more widgets you want to replace are in use in the graph! Do you really want to replace them? \n\n {0}"), FText::Join(LOCTEXT("ConfirmDeleteVariableInUsedDelimiter", " \n "), WidgetNames));
475   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("ReplaceWidgetVar", "Replace widgets"), "ReaplaceWidgetsInUse_Warning");
476   Записывает в Info.ConfirmText значение LOCTEXT("ReplaceWidget_Yes", "Yes")
477   Записывает в Info.CancelText значение LOCTEXT("ReplaceWidget_No", "No")
479   Объявляет — FSuppressableWarningDialog DeleteVariableInUse(Info);
480   Если (DeleteVariableInUse.ShowModal() == FSuppressableWarningDialog::Cancel)
482     Возвращает false
486 Возвращает true
```

<a id="sym-1111205"></a>

## FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 489 · function

```
TScriptInterface<INamedSlotInterface> FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(UWidget * WidgetTemplate,UWidgetTree * WidgetTree)
```

AST · строки 489–507

```
492 Объявляет — TArray<FName> SlotNames;
493 Вызывает WidgetTree->GetSlotNames(SlotNames)
495 Перебор — for (FName SlotName : SlotNames)
497   Если (UWidget* SlotContent = WidgetTree->GetContentForSlot(SlotName))
499     Если (SlotContent == WidgetTemplate)
501       Возвращает WidgetTree
506 Возвращает TScriptInterface<INamedSlotInterface>(FindNamedSlotHostWidgetForContent(WidgetTemplate, WidgetTree))
```

<a id="sym-1111206"></a>

## FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 509 · function

```
UWidget * FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent(UWidget * WidgetTemplate,UWidgetTree * WidgetTree)
```

AST · строки 509–539

```
511 Объявляет — UWidget* HostWidget = nullptr;
513 Вызывает WidgetTree->ForEachWidget([&](UWidget* Widget) { if (HostWidget != nullptr) { return; } if (INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(Widget)) { TArray<FName> SlotNames; NamedSlotHost->GetSlotNames(SlotNames); for (FName SlotName : SlotNames) { if (UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName)) { if (SlotContent == WidgetTemplate) { HostWidget = Widget; } } } } })
538 Возвращает HostWidget
```

<a id="sym-1111207"></a>

## FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent::__anonebf641a60302

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 513 · function

```
FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent::__anonebf641a60302(UWidget* Widget)
```

Лямбда AST · строки 513–536

```
513 Захват лямбды — [&]
515 Если (HostWidget != nullptr)
517   Завершает вызов без значения
520 Если (INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(Widget))
522   Объявляет — TArray<FName> SlotNames;
523   Вызывает NamedSlotHost->GetSlotNames(SlotNames)
525   Перебор — for (FName SlotName : SlotNames)
527     Если (UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName))
529       Если (SlotContent == WidgetTemplate)
531         Записывает в HostWidget значение Widget
```

<a id="sym-1111208"></a>

## FWidgetBlueprintEditorUtils::FindAllAncestorNamedSlotHostWidgetsForContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 541 · function

```
void FWidgetBlueprintEditorUtils::FindAllAncestorNamedSlotHostWidgetsForContent(TArray<FWidgetReference> & OutSlotHostWidgets,UWidget * WidgetTemplate,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor)
```

AST · строки 541–587

```
543 Вызывает OutSlotHostWidgets.Empty()
544 Объявляет — UUserWidget* Preview = BlueprintEditor->GetPreview();
545 Объявляет — UWidgetBlueprint* WidgetBP = BlueprintEditor->GetWidgetBlueprintObj();
546 Объявляет — UWidgetTree* WidgetTree = (WidgetBP != nullptr) ? ToRawPtr(WidgetBP->WidgetTree) : nullptr;
548 Если (Preview != nullptr && WidgetTree != nullptr)
551   Цикл с условием — while (WidgetTemplate && WidgetTemplate->GetParent())
553     Записывает в WidgetTemplate значение WidgetTemplate->GetParent()
556   Объявляет — UWidget* SlotHostWidget = FindNamedSlotHostWidgetForContent(WidgetTemplate, WidgetTree);
557   Цикл с условием — while (SlotHostWidget != nullptr)
559     Объявляет — UWidget* SlotWidget = Preview->GetWidgetFromName(SlotHostWidget->GetFName());
560     Объявляет — FWidgetReference WidgetRef;
562     Если (SlotWidget != nullptr)
564       Записывает в WidgetRef значение BlueprintEditor->GetReferenceFromPreview(SlotWidget)
566       Если (WidgetRef.IsValid())
568         Вызывает OutSlotHostWidgets.Add(WidgetRef)
572     Записывает в WidgetTemplate значение WidgetRef.GetTemplate()
574     Записывает в SlotHostWidget значение nullptr
575     Если (WidgetTemplate != nullptr)
578       Цикл с условием — while (WidgetTemplate->GetParent())
580         Записывает в WidgetTemplate значение WidgetTemplate->GetParent()
583       Записывает в SlotHostWidget значение FindNamedSlotHostWidgetForContent(WidgetRef.GetTemplate(), WidgetTree)
```

<a id="sym-1111209"></a>

## FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 589 · function

```
bool FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent(UWidget * WidgetTemplate,TScriptInterface<INamedSlotInterface> NamedSlotHost)
```

Возвращает результат ReplaceNamedSlotHostContent с аргументами WidgetTemplate, NamedSlotHost, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает ReplaceNamedSlotHostContent(WidgetTemplate, NamedSlotHost, nullptr)
```

<a id="sym-1111210"></a>

## FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 594 · function

```
bool FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent(UWidget * WidgetTemplate,TScriptInterface<INamedSlotInterface> NamedSlotHost,UWidget * NewContentWidget)
```

AST · строки 594–628

```
596 Объявляет — TArray<FName> SlotNames;
597 Вызывает NamedSlotHost->GetSlotNames(SlotNames)
599 Перебор — for (FName SlotName : SlotNames)
601   Если (UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName))
603     Если (SlotContent == WidgetTemplate)
605       Вызывает NamedSlotHost.GetObject()->Modify()
606       Если (UPanelWidget* NamedSlot = WidgetTemplate->GetParent())
609         Вызывает NamedSlot->Modify()
612       Если (NewContentWidget)
614         Вызывает NewContentWidget->Modify()
615         Если (UPanelWidget* Parent = NewContentWidget->GetParent())
617           Вызывает Parent->Modify()
618           Вызывает NewContentWidget->RemoveFromParent()
621       Вызывает NamedSlotHost->SetContentForSlot(SlotName, NewContentWidget)
622       Возвращает true
627 Возвращает false
```

<a id="sym-1111211"></a>

## FWidgetBlueprintEditorUtils::FindAndRemoveNamedSlotContent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 630 · function

```
bool FWidgetBlueprintEditorUtils::FindAndRemoveNamedSlotContent(UWidget * WidgetTemplate,UWidgetTree * WidgetTree)
```

AST · строки 630–640

```
632 Объявляет — UWidget* NamedSlotHostWidget = FindNamedSlotHostWidgetForContent(WidgetTemplate, WidgetTree);
633 Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = TScriptInterface<INamedSlotInterface>(NamedSlotHostWidget) )
635   Вызывает NamedSlotHostWidget->Modify()
636   Возвращает RemoveNamedSlotHostContent(WidgetTemplate, NamedSlotHost)
639 Возвращает false
```

<a id="sym-1111212"></a>

## FWidgetBlueprintEditorUtils::BuildWrapWithMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 642 · function

```
void FWidgetBlueprintEditorUtils::BuildWrapWithMenu(FMenuBuilder & Menu,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

AST · строки 642–689

```
644 Объявляет — TArray<UClass*> WrapperClasses;
645 Цикл — for ( TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt )
647   Объявляет — UClass* WidgetClass = *ClassIt;
648   Если ( FWidgetBlueprintEditorUtils::IsUsableWidgetClass(WidgetClass, BlueprintEditor) )
650     Если ( WidgetClass->IsChildOf(UPanelWidget::StaticClass()) && !WidgetClass->HasAnyClassFlags(CLASS_HideDropDown) )
652       Вызывает WrapperClasses.Add(WidgetClass)
657 Вызывает WrapperClasses.Sort([] (UClass& Lhs, UClass& Rhs) { return Lhs.GetDisplayNameText().CompareTo(Rhs.GetDisplayNameText()) < 0; })
659 Вызывает Menu.BeginSection("WrapWith", LOCTEXT("WidgetTree_WrapWith", "Wrap With..."))
661 Перебор — for ( UClass* WrapperClass : WrapperClasses )
663   Вызывает Menu.AddMenuEntry( WrapperClass->GetDisplayNameText(), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakBlueprintEditor = TWeakPtr<FWidgetBlueprintEditor>(BlueprintEditor), BP, Widgets, WrapperClass]() { if (TSharedPtr<FWidgetBlueprintEditor> PinnedEditor = WeakBlueprintEditor.Pin()) { TArray<UWidget*> TemplateWidgets; TemplateWidgets.Reserve(Widgets.Num()); for (const FWidgetReference& Ref : Widgets) { if (UWidget* Template = Ref.GetTemplate()) { TemplateWidgets.Add(Template); } } FWidgetBlueprintOperationUtils::WrapWidgets(BP, TemplateWidgets, WrapperClass); } }), FCanExecuteAction() ))
688 Вызывает Menu.EndSection()
```

<a id="sym-1111213"></a>

## FWidgetBlueprintEditorUtils::BuildWrapWithMenu::__anonebf641a60402

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 657 · function

```
FWidgetBlueprintEditorUtils::BuildWrapWithMenu::__anonebf641a60402(UClass& Lhs, UClass& Rhs)
```

Лямбда AST · строки 657–657

```
657 Захват лямбды — []
657 Возвращает Lhs.GetDisplayNameText().CompareTo(Rhs.GetDisplayNameText()) < 0
```

<a id="sym-1111214"></a>

## FWidgetBlueprintEditorUtils::BuildWrapWithMenu::__anonebf641a60502

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 669 · function

```
FWidgetBlueprintEditorUtils::BuildWrapWithMenu::__anonebf641a60502()
```

Лямбда AST · строки 669–683

```
668 Захват лямбды — [WeakBlueprintEditor = TWeakPtr<FWidgetBlueprintEditor>(BlueprintEditor), BP, Widgets, WrapperClass]
670 Если (TSharedPtr<FWidgetBlueprintEditor> PinnedEditor = WeakBlueprintEditor.Pin())
672   Объявляет — TArray<UWidget*> TemplateWidgets;
673   Вызывает TemplateWidgets.Reserve(Widgets.Num())
674   Перебор — for (const FWidgetReference& Ref : Widgets)
676     Если (UWidget* Template = Ref.GetTemplate())
678       Вызывает TemplateWidgets.Add(Template)
681   Вызывает FWidgetBlueprintOperationUtils::WrapWidgets(BP, TemplateWidgets, WrapperClass)
```

<a id="sym-1111215"></a>

## FWidgetBlueprintEditorUtils::BuildReplaceWithMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 691 · function

```
void FWidgetBlueprintEditorUtils::BuildReplaceWithMenu(FMenuBuilder & Menu,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

AST · строки 691–806

```
693 Вызывает Menu.BeginSection("ReplaceWith", LOCTEXT("WidgetTree_ReplaceWith", "Replace With..."))
695 Если ( Widgets.Num() == 1 )
697   Объявляет — FWidgetReference Widget = *Widgets.CreateIterator();
698   Объявляет — UClass* WidgetClass = Widget.GetTemplate()->GetClass();
699   Объявляет — TWeakObjectPtr<UClass> TemplateWidget = BlueprintEditor->GetSelectedTemplate();
700   Объявляет — FAssetData SelectedUserWidget = BlueprintEditor->GetSelectedUserWidget();
701   Если (TemplateWidget.IsValid() || SelectedUserWidget.GetSoftObjectPath().IsValid() )
703     Вызывает Menu.AddMenuEntry( FText::Format(LOCTEXT("WidgetTree_ReplaceWithSelection", "Replace With {0}"), FText::FromString(TemplateWidget.IsValid() ? TemplateWidget->GetName() : SelectedUserWidget.AssetName.ToString())), FText::Format(LOCTEXT("WidgetTree_ReplaceWithSelectionToolTip", "Replace this widget with a {0}"), FText::FromString(TemplateWidget.IsValid() ? TemplateWidget->GetName() : SelectedUserWidget.AssetName.ToString())), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FWidgetBlueprintEditorUtils::ReplaceWidgetWithSelectedTemplate, BlueprintEditor, BP, Widget), FCanExecuteAction::CreateStatic(&FWidgetBlueprintEditorUtils::CanBeReplacedWithTemplate, BlueprintEditor, BP, Widget) ))
711     Вызывает Menu.AddMenuSeparator()
714   Если ( WidgetClass->IsChildOf(UPanelWidget::StaticClass()) && Cast<UPanelWidget>(Widget.GetTemplate())->GetChildrenCount() == 1 )
716     Вызывает Menu.AddMenuEntry( LOCTEXT("ReplaceWithChild", "Replace With Child"), LOCTEXT("ReplaceWithChildTooltip", "Remove this widget and insert the children of this widget into the parent."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([BP, Widget]() { UWidget* WidgetToReplace = Widget.GetTemplate(); if (!BP || !WidgetToReplace) { return; } TSet<UWidget*> WidgetsToDelete{ WidgetToReplace }; TArray<UWidget*> UsedVariables; TArray<FText> WidgetNames; const bool bIncludeChildrenVariables = false; FWidgetBlueprintEditorUtils::FindUsedVariablesForWidgets(WidgetsToDelete, BP, UsedVariables, WidgetNames, bIncludeChildrenVariables); if (UsedVariables.Num() != 0 && !FWidgetBlueprintEditorUtils::ShouldContinueReplaceOperation(BP, WidgetNames)) { return; } FText IgnoredError; FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild(BP, WidgetToReplace, IgnoredError); }), FCanExecuteAction() ))
746     Вызывает Menu.AddMenuSeparator()
748   Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = TScriptInterface<INamedSlotInterface>(Widget.GetTemplate()))
750     Объявляет — TArray<FName> SlotNames;
751     Вызывает NamedSlotHost->GetSlotNames(SlotNames)
752     Перебор — for (const FName& SlotName : SlotNames)
754       Объявляет — const FText SlotNameTxt = FText::FromString(SlotName.ToString());
755       Если (UWidget* Content = NamedSlotHost->GetContentForSlot(SlotName))
757         Вызывает Menu.AddMenuEntry( FText::Format(LOCTEXT("ReplaceWithNamedSlot", "Replace With '{0}'"), SlotNameTxt), FText::Format(LOCTEXT("ReplaceWithNamedSlotTooltip", "Remove this widget and insert '{0}' content into the parent."), SlotNameTxt), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([BP, Widget, SlotName]() { FText IgnoredError; FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot(BP, Widget.GetTemplate(), SlotName, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::WarnAndAskUser, IgnoredError); }), FCanExecuteAction() ))
771     Вызывает Menu.AddMenuSeparator()
775 Объявляет — TArray<UClass*> ReplacementClasses;
776 Цикл — for ( TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt )
778   Объявляет — UClass* WidgetClass = *ClassIt;
779   Если ( FWidgetBlueprintEditorUtils::IsUsableWidgetClass(WidgetClass, BlueprintEditor) )
781     Если ( WidgetClass->IsChildOf(UPanelWidget::StaticClass()) && !WidgetClass->HasAnyClassFlags(CLASS_HideDropDown) )
784       Если ( WidgetClass->GetDefaultObject<UPanelWidget>()->CanHaveMultipleChildren() )
786         Вызывает ReplacementClasses.Add(WidgetClass)
792 Вызывает ReplacementClasses.Sort([] (UClass& Lhs, UClass& Rhs) { return Lhs.GetDisplayNameText().CompareTo(Rhs.GetDisplayNameText()) < 0; })
794 Перебор — for ( UClass* ReplacementClass : ReplacementClasses )
796   Вызывает Menu.AddMenuEntry( ReplacementClass->GetDisplayNameText(), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FWidgetBlueprintEditorUtils::ReplaceWidgets, BP, ResolveWidgetTemplates(Widgets), ReplacementClass, EReplaceWidgetNamingMethod::MaintainNameAndReferences) ))
805 Вызывает Menu.EndSection()
```

<a id="sym-1111216"></a>

## FWidgetBlueprintEditorUtils::BuildReplaceWithMenu::__anonebf641a60602

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 722 · function

```
FWidgetBlueprintEditorUtils::BuildReplaceWithMenu::__anonebf641a60602()
```

Лямбда AST · строки 722–742

```
721 Захват лямбды — [BP, Widget]
723 Объявляет — UWidget* WidgetToReplace = Widget.GetTemplate();
724 Если (!BP || !WidgetToReplace)
726   Завершает вызов без значения
729 Объявляет — TSet<UWidget*> WidgetsToDelete{ WidgetToReplace };
730 Объявляет — TArray<UWidget*> UsedVariables;
731 Объявляет — TArray<FText> WidgetNames;
732 Объявляет — const bool bIncludeChildrenVariables = false;
733 Вызывает FWidgetBlueprintEditorUtils::FindUsedVariablesForWidgets(WidgetsToDelete, BP, UsedVariables, WidgetNames, bIncludeChildrenVariables)
735 Если (UsedVariables.Num() != 0 && !FWidgetBlueprintEditorUtils::ShouldContinueReplaceOperation(BP, WidgetNames))
737   Завершает вызов без значения
740 Объявляет — FText IgnoredError;
741 Вызывает FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild(BP, WidgetToReplace, IgnoredError)
```

<a id="sym-1111217"></a>

## FWidgetBlueprintEditorUtils::BuildReplaceWithMenu::__anonebf641a60702

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 763 · function

```
FWidgetBlueprintEditorUtils::BuildReplaceWithMenu::__anonebf641a60702()
```

Лямбда AST · строки 763–766

```
762 Захват лямбды — [BP, Widget, SlotName]
764 Объявляет — FText IgnoredError;
765 Вызывает FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot(BP, Widget.GetTemplate(), SlotName, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::WarnAndAskUser, IgnoredError)
```

<a id="sym-1111218"></a>

## FWidgetBlueprintEditorUtils::BuildReplaceWithMenu::__anonebf641a60802

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 792 · function

```
FWidgetBlueprintEditorUtils::BuildReplaceWithMenu::__anonebf641a60802(UClass& Lhs, UClass& Rhs)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — []
792 Возвращает Lhs.GetDisplayNameText().CompareTo(Rhs.GetDisplayNameText()) < 0
```

<a id="sym-1111219"></a>

## FWidgetBlueprintEditorUtils::IsDesiredFocusWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 809 · function

```
bool FWidgetBlueprintEditorUtils::IsDesiredFocusWidget(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidget * Widget)
```

AST · строки 809–812

```
811 Возвращает IsDesiredFocusWidget(BlueprintEditor->GetWidgetBlueprintObj(), Widget)
```

<a id="sym-1111220"></a>

## FWidgetBlueprintEditorUtils::IsDesiredFocusWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 814 · function

```
bool FWidgetBlueprintEditorUtils::IsDesiredFocusWidget(UWidgetBlueprint * Blueprint,UWidget * Widget)
```

AST · строки 814–825

```
816 Если (Blueprint && Blueprint->GeneratedClass && Widget)
818   Если (UUserWidget* WidgetCDO = Blueprint->GeneratedClass->GetDefaultObject<UUserWidget>())
820     Возвращает (WidgetCDO && WidgetCDO->GetDesiredFocusWidgetName() == Widget->GetFName())
824 Возвращает false
```

<a id="sym-1111221"></a>

## FWidgetBlueprintEditorUtils::ReplaceWidgetWithSelectedTemplate

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 827 · function

```
void FWidgetBlueprintEditorUtils::ReplaceWidgetWithSelectedTemplate(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,FWidgetReference Widget)
```

AST · строки 827–870

```
831 Объявляет — UWidget* WidgetToReplace = Widget.GetTemplate();
832 Если (!WidgetToReplace)
834   Завершает вызов без значения
837 Объявляет — TSharedPtr<FWidgetTemplateClass> TemplateClass;
838 Если (UClass* ReplacementWidgetClass = BlueprintEditor->GetSelectedTemplate().Get())
840   Записывает в TemplateClass значение MakeShareable(new FWidgetTemplateClass(ReplacementWidgetClass))
842 Иначе
844   Объявляет — const FAssetData SelectedUserWidget = BlueprintEditor->GetSelectedUserWidget();
845   Если (SelectedUserWidget.GetSoftObjectPath().IsValid())
847     Записывает в TemplateClass значение MakeShareable(new FWidgetTemplateBlueprintClass(SelectedUserWidget))
851 Если (!TemplateClass.IsValid())
853   Завершает вызов без значения
856 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReplaceWidgets", "Replace Widgets"));
858 Объявляет — TArray<UWidget*> UsedVariables;
859 Объявляет — TArray<FText> WidgetNames;
860 Объявляет — const bool bIncludeChildrenVariables = false;
861 Вызывает FindUsedVariablesForWidgets({WidgetToReplace}, BP, UsedVariables, WidgetNames, bIncludeChildrenVariables)
863 Если (UsedVariables.Num() != 0 && !ShouldContinueReplaceOperation(BP, WidgetNames))
865   Вызывает Transaction.Cancel()
866   Завершает вызов без значения
869 Вызывает FWidgetBlueprintOperationUtils::ReplaceWidgetsWithTemplateClass(BP, {WidgetToReplace}, TemplateClass, EReplaceWidgetNamingMethod::MaintainNameAndReferences)
```

<a id="sym-1111222"></a>

## FWidgetBlueprintEditorUtils::CanBeReplacedWithTemplate

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 872 · function

```
bool FWidgetBlueprintEditorUtils::CanBeReplacedWithTemplate(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,FWidgetReference Widget)
```

AST · строки 872–927

```
874 Объявляет — FAssetData SelectedUserWidget = BlueprintEditor->GetSelectedUserWidget();
875 Объявляет — UWidget* ThisWidget = Widget.GetTemplate();
876 Объявляет — UPanelWidget* ExistingPanel = Cast<UPanelWidget>(ThisWidget);
878 Объявляет — UClass* WidgetClass = nullptr;
880 Если (SelectedUserWidget.GetSoftObjectPath().IsValid())
882   Если (ExistingPanel && ExistingPanel->GetChildrenCount() != 0)
884     Возвращает false
886   Если (UWidget* NewWidget = FWidgetTemplateBlueprintClass(SelectedUserWidget).Create(BP->WidgetTree))
889     Если (UUserWidget* NewUserWidget = Cast<UUserWidget>(NewWidget))
891       Объявляет — const bool bFreeFromCircularRefs = BP->IsWidgetFreeFromCircularReferences(NewUserWidget);
892       Вызывает NewWidget->Rename(nullptr, GetTransientPackage())
893       Возвращает bFreeFromCircularRefs
895     Записывает в WidgetClass значение NewWidget->GetClass()
896     Вызывает NewWidget->Rename(nullptr, GetTransientPackage())
901 Если (!WidgetClass)
903   Записывает в WidgetClass значение BlueprintEditor->GetSelectedTemplate().Get()
907 Если (!ExistingPanel)
909   Возвращает true
912 Объявляет — const bool bNewWidgetClassIsAPanel = WidgetClass->IsChildOf(UPanelWidget::StaticClass());
914 Если (!bNewWidgetClassIsAPanel)
916   Возвращает ExistingPanel->GetChildrenCount() == 0
920 Если (ExistingPanel->GetClass()->GetDefaultObject<UPanelWidget>()->CanHaveMultipleChildren() && bNewWidgetClassIsAPanel)
922   Объявляет — const bool bChildAllowed = WidgetClass->GetDefaultObject<UPanelWidget>()->CanHaveMultipleChildren() || ExistingPanel->GetChildrenCount() == 0;
923   Возвращает bChildAllowed
926 Возвращает true
```

<a id="sym-1111223"></a>

## FWidgetBlueprintEditorUtils::ReplaceWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 929 · function

```
void FWidgetBlueprintEditorUtils::ReplaceWidgets(UWidgetBlueprint * BP,TSet<UWidget * > Widgets,UClass * WidgetClass,EReplaceWidgetNamingMethod NewWidgetNamingMethod)
```

AST · строки 929–947

```
931 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReplaceWidgets", "Replace Widgets"));
933 Объявляет — TArray<UWidget*> UsedVariables;
934 Объявляет — TArray<FText> WidgetNames;
935 Объявляет — const bool bIncludeChildrenVariables = false;
936 Вызывает FindUsedVariablesForWidgets(Widgets, BP, UsedVariables, WidgetNames, bIncludeChildrenVariables)
938 Если (UsedVariables.Num() != 0 && !ShouldContinueReplaceOperation(BP, WidgetNames))
940   Вызывает Transaction.Cancel()
941   Завершает вызов без значения
944 Объявляет — TSharedPtr<FWidgetTemplateClass> TemplateClass = MakeShareable(new FWidgetTemplateClass(WidgetClass));
946 Вызывает FWidgetBlueprintOperationUtils::ReplaceWidgetsWithTemplateClass(BP, Widgets, TemplateClass, NewWidgetNamingMethod)
```

<a id="sym-1111224"></a>

## FWidgetBlueprintEditorUtils::CutWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 950 · function

```
void FWidgetBlueprintEditorUtils::CutWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

AST · строки 950–954

```
952 Вызывает CopyWidgets(BP, Widgets)
953 Вызывает DeleteWidgets(BP, ResolveWidgetTemplates(Widgets), EDeleteWidgetWarningType::WarnAndAskUser)
```

<a id="sym-1111225"></a>

## FWidgetBlueprintEditorUtils::CopyWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 956 · function

```
void FWidgetBlueprintEditorUtils::CopyWidgets(UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

AST · строки 956–960

```
958 Объявляет — FString ExportedText = CopyWidgetsInternal(BP, Widgets);
959 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1111226"></a>

## FWidgetBlueprintEditorUtils::CopyWidgetsInternal

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 962 · function

```
FString FWidgetBlueprintEditorUtils::CopyWidgetsInternal(UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

AST · строки 962–1005

```
964 Объявляет — TSet<UWidget*> TemplateWidgets;
967 Перебор — for ( const FWidgetReference& Widget : Widgets )
969   Объявляет — UWidget* TemplateWidget = Widget.GetTemplate();
970   Вызывает TemplateWidgets.Add(TemplateWidget)
973 Объявляет — TArray<UWidget*> FinalWidgets;
978 Перебор — for ( UWidget* TemplateWidget : TemplateWidgets )
980   Объявляет — bool bFoundParent = false;
983   Перебор — for ( UWidget* PossibleParent : TemplateWidgets )
985     Если ( PossibleParent != TemplateWidget )
987       Если ( TemplateWidget->IsChildOf(PossibleParent) )
989         Записывает в bFoundParent значение true
990         Выходит из ближайшего цикла или switch — break;
995   Если ( !bFoundParent )
997     Вызывает FinalWidgets.Add(TemplateWidget)
998     Вызывает UWidgetTree::GetChildWidgets(TemplateWidget, FinalWidgets)
1002 Объявляет — FString ExportedText;
1003 Вызывает FWidgetBlueprintEditorUtils::ExportWidgetsToText(FinalWidgets, /*out*/ ExportedText)
1004 Возвращает ExportedText
```

<a id="sym-1111227"></a>

## FWidgetBlueprintEditorUtils::DuplicateWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1007 · function

```
TArray<UWidget * > FWidgetBlueprintEditorUtils::DuplicateWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,TSet<FWidgetReference> Widgets)
```

AST · строки 1007–1036

```
1009 Объявляет — TArray<UWidget*> DuplicatedWidgets;
1011 Объявляет — FWidgetReference ParentWidgetRef = Widgets.Num() > 0 ? *Widgets.CreateIterator() : FWidgetReference();
1012 Объявляет — FName SlotName = NAME_None;
1014 Объявляет — TOptional<FNamedSlotSelection> NamedSlotSelection = BlueprintEditor->GetSelectedNamedSlot();
1015 Если (NamedSlotSelection.IsSet())
1017   Записывает в ParentWidgetRef значение NamedSlotSelection->NamedSlotHostWidget
1018   Записывает в SlotName значение NamedSlotSelection->SlotName
1021 Если (ParentWidgetRef.IsValid())
1023   Объявляет — FString ExportedText = CopyWidgetsInternal(BP, Widgets);
1025   Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Duplicate->GetDescription());
1026   Объявляет — bool TransactionSuccesful = true;
1027   Записывает в DuplicatedWidgets значение PasteWidgetsInternal(BlueprintEditor, BP, ExportedText, ParentWidgetRef, SlotName, FVector2D::ZeroVector, true, TransactionSuccesful)
1028   Если (!TransactionSuccesful)
1030     Вызывает BlueprintEditor->LogSimpleMessage(LOCTEXT("PasteWidgetsCancel", "Paste operation on widget cancelled."))
1031     Вызывает Transaction.Cancel()
1035 Возвращает DuplicatedWidgets
```

<a id="sym-1111228"></a>

## FWidgetBlueprintEditorUtils::CreateUserWidgetFromBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1038 · function

```
UUserWidget * FWidgetBlueprintEditorUtils::CreateUserWidgetFromBlueprint(UObject * Outer,UWidgetBlueprint * BP,const FCreateWidgetFromBlueprintParams & Params)
```

AST · строки 1038–1108

```
1040 Вызывает check(Outer)
1041 Вызывает check(BP)
1043 Объявляет — UUserWidget* CreatedUserWidget = nullptr;
1049 Объявляет — FMakeClassSpawnableOnScope TemporarilySpawnable(BP->GeneratedClass);
1050 Записывает в CreatedUserWidget значение NewObject<UUserWidget>(Outer, BP->GeneratedClass)
1054 Вызывает CreatedUserWidget->ClearFlags(RF_Transactional)
1059 Вызывает CreatedUserWidget->SetDesignerFlags(Params.FlagsToApply)
1061 Если (ULocalPlayer* Player = Params.LocalPlayer)
1063   Вызывает CreatedUserWidget->SetPlayerContext(FLocalPlayerContext(Player))
1066 Объявляет — UWidgetTree* LatestWidgetTree = FWidgetBlueprintEditorUtils::FindLatestWidgetTree(BP, CreatedUserWidget);
1068 Объявляет — TMap<FName, UWidget*> SortedNamedSlotContentToMerge;
1069 Объявляет — UWidgetBlueprint* WidgetBlueprintIterator = BP;
1070 Объявляет — TArray<TTuple<FName, UWidget*>> NamedSlotContentToMergeArray;
1072 Цикл с условием — while (WidgetBlueprintIterator)
1074   Объявляет — TArray<FName> SlotNames;
1075   Вызывает WidgetBlueprintIterator->WidgetTree->GetSlotNames(SlotNames)
1079   Цикл — for (int32 Index = SlotNames.Num() - 1; Index >= 0; Index--)
1081     Объявляет — FName SlotName = SlotNames[Index];
1082     Если (UWidget* Content = WidgetBlueprintIterator->WidgetTree->GetContentForSlot(SlotName))
1084       Вызывает NamedSlotContentToMergeArray.Add(TTuple<FName, UWidget*>(SlotName, Content))
1088   Записывает в WidgetBlueprintIterator значение Cast<UWidgetBlueprint>(WidgetBlueprintIterator->GeneratedClass->GetSuperClass()->ClassGeneratedBy)
1092 Цикл — for (int32 Index = NamedSlotContentToMergeArray.Num() - 1; Index >= 0; Index--)
1094   Объявляет — TTuple<FName, UWidget*>& Element = NamedSlotContentToMergeArray[Index];
1095   Вызывает SortedNamedSlotContentToMerge.Add(Element.Key, Element.Value)
1100 Вызывает CreatedUserWidget->DuplicateAndInitializeFromWidgetTree(LatestWidgetTree, SortedNamedSlotContentToMerge)
1104 Вызывает CreatedUserWidget->SetDesignerFlags(Params.FlagsToApply)
1107 Возвращает CreatedUserWidget
```

<a id="sym-1111229"></a>

## FWidgetBlueprintEditorUtils::DestroyUserWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1110 · function

```
void FWidgetBlueprintEditorUtils::DestroyUserWidget(UUserWidget * UserWidget)
```

AST · строки 1110–1120

```
1112 Вызывает check(UserWidget)
1114 Объявляет — TWeakPtr<SWidget> SlateWidgetWeak = UserWidget->GetCachedWidget();
1116 Вызывает UserWidget->MarkAsGarbage()
1117 Вызывает UserWidget->ReleaseSlateResources(true)
1119 Вызывает ensure(!SlateWidgetWeak.IsValid())
```

<a id="sym-1111230"></a>

## FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1122 · function

```
bool FWidgetBlueprintEditorUtils::IsAnySelectedWidgetLocked(TSet<FWidgetReference> SelectedWidgets)
```

AST · строки 1122–1132

```
1124 Перебор — for (const FWidgetReference& Widget : SelectedWidgets)
1126   Если (Widget.GetPreview()->IsLockedInDesigner())
1128     Возвращает true
1131 Возвращает false
```

<a id="sym-1111231"></a>

## FWidgetBlueprintEditorUtils::CanPasteWidgetsExtension

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1134 · function

```
bool FWidgetBlueprintEditorUtils::CanPasteWidgetsExtension(TSet<FWidgetReference> SelectedWidgets)
```

AST · строки 1134–1160

```
1136 Если (!SelectedWidgets.IsEmpty())
1138   Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
1139   Объявляет — const TArrayView<const TSharedPtr<IClipboardExtension>> ClipboardExtensions = EditorModule.GetClipboardExtensibilityManager()->GetExtensions();
1141   Перебор — for (const TSharedPtr<IClipboardExtension>& ClipboardExtension : ClipboardExtensions)
1143     Если (ensure(ClipboardExtension.IsValid()))
1145       Перебор — for (const FWidgetReference& SelectedWidget : SelectedWidgets)
1147         Если (UWidget* TemplateWidget = SelectedWidget.GetTemplate())
1149           Если (!ClipboardExtension->CanWidgetAcceptPaste(TemplateWidget))
1151             Возвращает false
1159 Возвращает true
```

<a id="sym-1111232"></a>

## FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1162 · function

```
UWidget * FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(UWidgetBlueprint * Blueprint,UWidgetTree * RootWidgetTree,TSharedPtr<FDragDropOperation> & DragDropOp)
```

AST · строки 1162–1195

```
1164 Объявляет — UWidget* Widget = nullptr;
1166 Если (!DragDropOp.IsValid())
1168   Возвращает nullptr
1171 Если (DragDropOp->IsOfType<FWidgetTemplateDragDropOp>())
1173   Объявляет — TSharedPtr<FWidgetTemplateDragDropOp> TemplateDragDropOp = StaticCastSharedPtr<FWidgetTemplateDragDropOp>(DragDropOp);
1174   Записывает в Widget значение TemplateDragDropOp->Template->Create(RootWidgetTree)
1177   Если (Cast<UUserWidget>(Widget) && !Blueprint->IsWidgetFreeFromCircularReferences(Cast<UUserWidget>(Widget)))
1179     Записывает в Widget значение nullptr
1182 Иначе
1182   Если (DragDropOp->IsOfType<FAssetDragDropOp>())
1184     Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(DragDropOp);
1185     Если (AssetDragDropOp->GetAssets().Num() > 0)
1188       Объявляет — const FAssetData& AssetData = AssetDragDropOp->GetAssets()[0];
1189       Объявляет — FText OutErrorMessage;
1190       Возвращает FWidgetBlueprintOperationUtils::CreateWidgetFromAsset(Blueprint, AssetData, RootWidgetTree, OutErrorMessage)
1194 Возвращает Widget
```

<a id="sym-1111233"></a>

## FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1197 · function

```
bool FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp,FText & OutFailureText)
```

AST · строки 1197–1215

```
1199 Если (Target)
1201   Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
1202   Объявляет — const TArrayView<const TSharedPtr<IWidgetDragDropExtension>> DragDropExtensions = EditorModule.GetWidgetDragDropExtensibilityManager()->GetExtensions();
1204   Перебор — for (const TSharedPtr<IWidgetDragDropExtension>& DragDropExtension : DragDropExtensions)
1206     Если (ensure(DragDropExtension.IsValid()) && DragDropExtension->ShouldPreventDropOnTarget(Target, DragDropOp))
1208       Записывает в OutFailureText значение DragDropExtension->GetDropFailureText(Target, DragDropOp)
1209       Возвращает true
1214 Возвращает false
```

<a id="sym-1111234"></a>

## FWidgetBlueprintEditorUtils::ExportWidgetsToText

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1217 · function

```
void FWidgetBlueprintEditorUtils::ExportWidgetsToText(TArray<UWidget * > WidgetsToExport,FString & ExportedText)
```

AST · строки 1217–1308

```
1220 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1222 Объявляет — FStringOutputDevice Archive;
1225 Объявляет — TArray<UObject*> WidgetsToIgnore;
1226 Объявляет — UObject* LastOuter = nullptr;
1227 Перебор — for ( UWidget* Widget : WidgetsToExport )
1230   Объявляет — UObject* ThisOuter = Widget->GetOuter();
1231   Вызывает check((LastOuter == ThisOuter) || (LastOuter == nullptr))
1232   Записывает в LastOuter значение ThisOuter
1234   Если ( UUserWidget* UserWidget = Cast<UUserWidget>(Widget) )
1236     Если ( UserWidget->WidgetTree )
1238       Вызывает WidgetsToIgnore.Add(UserWidget->WidgetTree)
1240       Вызывает GetObjectsWithOuter(UserWidget->WidgetTree, WidgetsToIgnore)
1245 Объявляет — const FExportObjectInnerContext Context(WidgetsToIgnore);
1247 Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
1248 Объявляет — const TArrayView<const TSharedPtr<IClipboardExtension>> ClipboardExtensions = EditorModule.GetClipboardExtensibilityManager()->GetExtensions();
1251 Объявляет — UWidgetBlueprint* WidgetBlueprint = nullptr;
1252 Если (WidgetsToExport.Num() > 0)
1254   Записывает в WidgetBlueprint значение FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(WidgetsToExport[0])
1258 Перебор — for ( UWidget* Widget : WidgetsToExport )
1261   Вызывает UExporter::ExportToOutputDevice(&Context, Widget, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, LastOuter)
1264   Если ( Widget->GetParent() == nullptr )
1266     Перебор — for ( UWidget* ExportableWidget : WidgetsToExport )
1268       Если ( INamedSlotInterface* NamedSlotContainer = Cast<INamedSlotInterface>(ExportableWidget) )
1270         Если ( NamedSlotContainer->ContainsContent(Widget) )
1272           Переходит к следующей итерации — continue;
1278   Если ( Widget->GetParent() == nullptr || !WidgetsToExport.Contains(Widget->GetParent()) )
1280     Объявляет — auto SlotMetaData = NewObject<UWidgetSlotPair>();
1281     Вызывает SlotMetaData->SetWidget(Widget)
1283     Вызывает UExporter::ExportToOutputDevice(&Context, SlotMetaData, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, nullptr)
1286   Если (WidgetBlueprint)
1288     Перебор — for (const TSharedPtr<IClipboardExtension>& ClipboardExtension : ClipboardExtensions)
1290       Если (ClipboardExtension->CanAppendToClipboard(Widget))
1292         Объявляет — IClipboardExtension::FExportArgs ExportArgs;
1293         Записывает в ExportArgs.Context значение &Context
1294         Записывает в ExportArgs.Exporter значение nullptr
1295         Записывает в ExportArgs.FileType значение TEXT("copy")
1296         Записывает в ExportArgs.Indent значение 0
1297         Записывает в ExportArgs.PortFlags значение PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited
1298         Записывает в ExportArgs.bSelectedOnly значение false
1299         Записывает в ExportArgs.ExportRootScope значение nullptr
1300         Записывает в ExportArgs.Out значение &Archive
1301         Вызывает ClipboardExtension->AppendToClipboard(Widget, ExportArgs)
1307 Записывает в ExportedText значение Archive
```

<a id="sym-1111235"></a>

## FWidgetBlueprintEditorUtils::PasteWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1310 · function

```
TArray<UWidget * > FWidgetBlueprintEditorUtils::PasteWidgets(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,FWidgetReference ParentWidgetRef,FName SlotName,FVector2D PasteLocation)
```

AST · строки 1310–1326

```
1312 Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
1315 Объявляет — FString TextToImport;
1316 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1318 Объявляет — bool bTransactionSuccessful = true;
1319 Объявляет — TArray<UWidget*> PastedWidgets = PasteWidgetsInternal(BlueprintEditor, BP, TextToImport, ParentWidgetRef, SlotName, PasteLocation, false, bTransactionSuccessful);
1320 Если (!bTransactionSuccessful)
1322   Вызывает BlueprintEditor->LogSimpleMessage(LOCTEXT("PasteWidgetsCancel", "Paste operation on widget cancelled."))
1323   Вызывает Transaction.Cancel()
1325 Возвращает PastedWidgets
```

<a id="sym-1111236"></a>

## FWidgetBlueprintEditorUtils::DisplayPasteWarningAndEarlyExit

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1328 · function

```
bool FWidgetBlueprintEditorUtils::DisplayPasteWarningAndEarlyExit()
```

AST · строки 1328–1340

```
1330 Объявляет — const FText DeleteConfirmationPrompt = LOCTEXT("DeleteConfirmationPrompt", "Pasting in a single-slot widget will erase its content. Do you wish to proceed?");
1331 Объявляет — const FText DeleteConfirmationTitle = LOCTEXT("DeleteConfirmationTitle", "Delete widget");
1334 Объявляет — FSuppressableWarningDialog::FSetupInfo Info(DeleteConfirmationPrompt, DeleteConfirmationTitle, TEXT("Paste_Warning"));
1335 Записывает в Info.ConfirmText значение LOCTEXT("DeleteConfirmation_Yes", "Yes")
1336 Записывает в Info.CancelText значение LOCTEXT("DeleteConfirmation_No", "No")
1338 Объявляет — FSuppressableWarningDialog DeleteChildWidgetWarningDialog(Info);
1339 Возвращает DeleteChildWidgetWarningDialog.ShowModal() == FSuppressableWarningDialog::Cancel
```

<a id="sym-1111237"></a>

## FWidgetBlueprintEditorUtils::PasteWidgetsInternal

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1342 · function

```
TArray<UWidget * > FWidgetBlueprintEditorUtils::PasteWidgetsInternal(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,UWidgetBlueprint * BP,const FString & TextToImport,FWidgetReference ParentWidgetRef,FName SlotName,FVector2D PasteLocation,bool bForceSibling,bool & bTransactionSuccessful)
```

AST с фрагментами · строки 1342–1622

```
1345 Объявляет — UPackage* TempPackage = nullptr;
1346 Объявляет — FWidgetObjectTextFactory Factory = ProcessImportedText(BP, TextToImport, TempPackage);
1347 Объявляет — TGCObjectScopeGuard<UPackage> TempPackageGCGuard(TempPackage);
1348 Объявляет — const bool bHasPastedWidget = Factory.NewWidgetMap.Num() > 0;
1351 Если (!bHasPastedWidget)
1353   Записывает в bTransactionSuccessful значение false
1354   Возвращает TArray<UWidget*>()
1357 Объявляет — TArray<UWidget*> RootPasteWidgets;
1358 Объявляет — TMap<FName, UWidgetSlotPair*> PastedExtraSlotData;
1359 Объявляет — TSet<UWidget*> PastedWidgets;
1361 Объявляет — auto ImportWidgets = [&]() { FWidgetBlueprintEditorUtils::ImportWidgetsFromText(BP, TextToImport, /*out*/ PastedWidgets, /*out*/ PastedExtraSlotData); for (UWidget* NewWidget : PastedWidgets) { BP->OnVariableAdded(NewWidget->GetFName()); // Widgets with a null parent mean that they were the root most widget of their selection set when // they were copied and thus we need to paste only the root most widgets. All their children will be added // automatically. if (NewWidget->GetParent() == nullptr) { // Check to see if this widget is content of another widget holding it in a named slot. bool bIsNamedSlot = false; for (UWidget* ContainerWidget : PastedWidgets) { if (INamedSlotInterface* NamedSlotContainer = Cast<INamedSlotInterface>(ContainerWidget)) { if (NamedSlotContainer->ContainsContent(NewWidget)) { bIsNamedSlot = true; break; } } } // It's a Root widget only if it's not not in a named slot. if (!bIsNamedSlot) { RootPasteWidgets.Add(NewWidget); } } } };
1397 Объявляет — UWidget* FirstPastedWidget = Factory.NewWidgetMap.CreateIterator()->Value;
1398 Если (FirstPastedWidget->IsA(UContentWidget::StaticClass()) && ParentWidgetRef.IsValid() && FirstPastedWidget->GetClass() == ParentWidgetRef.GetTemplate()->GetClass())
1402   Объявляет — UPanelWidget* TargetParentWidget = ParentWidgetRef.GetTemplate()->GetParent();
1403   Если (TargetParentWidget && TargetParentWidget->CanAddMoreChildren())
1405     Записывает в bForceSibling значение true
1409 Если ( SlotName == NAME_None )
1411   Объявляет — UPanelWidget* ParentWidget = nullptr;
1412   Объявляет — int32 IndexToInsert = INDEX_NONE;
1414   Если ( ParentWidgetRef.IsValid() )
1416     Записывает в ParentWidget значение Cast<UPanelWidget>(ParentWidgetRef.GetTemplate())
1419     Если ( bForceSibling || !ParentWidget )
1421       Если (UWidget* WidgetTemplate = ParentWidgetRef.GetTemplate())
1423         Записывает в ParentWidget значение WidgetTemplate->GetParent()
1424         Если (ParentWidget && ParentWidget->CanHaveMultipleChildren())
1426           Записывает в IndexToInsert значение ParentWidget->GetChildIndex(WidgetTemplate) + 1
1432   Если ( !ParentWidget )
1435     Если ( BP->WidgetTree->RootWidget )
1437       Записывает в bTransactionSuccessful значение false
1438       Возвращает TArray<UWidget*>()
1442   Если ( ParentWidget )
1445     Объявляет — UWidget* ChildWidgetToDelete = nullptr;
1446     Если (!ParentWidget->CanHaveMultipleChildren() && ParentWidget->GetChildrenCount() > 0)
1449       Если ( bHasPastedWidget )
1451         Если (FWidgetBlueprintEditorUtils::DisplayPasteWarningAndEarlyExit())
1453           Записывает в bTransactionSuccessful значение false
1454           Возвращает TArray<UWidget*>()
1458         Записывает в ChildWidgetToDelete значение ParentWidget->GetAllChildren()[0]
1459         Вызывает ChildWidgetToDelete->SetFlags(RF_Transactional)
1460         Вызывает ChildWidgetToDelete->Modify()
1462         Вызывает ParentWidget->SetFlags(RF_Transactional)
1463         Вызывает ParentWidget->Modify()
1464         Вызывает ParentWidget->RemoveChild(ChildWidgetToDelete)
1468     Если (ChildWidgetToDelete)
1470       Вызывает DeleteWidgets(BP, { ChildWidgetToDelete }, EDeleteWidgetWarningType::DeleteSilently)
1474   Вызывает ImportWidgets()
1478   Если (!ParentWidget && RootPasteWidgets.Num() > 1)
1480     Записывает в ParentWidget значение BP->WidgetTree->ConstructWidget<UCanvasPanel>(UCanvasPanel::StaticClass())
1481     Вызывает BP->WidgetTree->Modify()
1482     Записывает в BP->WidgetTree->RootWidget значение ParentWidget
1483     Вызывает BP->OnVariableAdded(ParentWidget->GetFName())
1486   Если (ParentWidget)
1490     Объявляет — bool bShouldReproduceOffsets = true;
1491     Объявляет — static const FName LayoutDataLabel = FName(TEXT("LayoutData"));
1492     Перебор — for (TPair<FName, UWidgetSlotPair*> SlotData : PastedExtraSlotData)
1494       Объявляет — UWidgetSlotPair* SlotDataPair = SlotData.Value;
1495       Объявляет — TMap<FName, FString> SlotProperties;
1496       Вызывает SlotDataPair->GetSlotProperties(SlotProperties)
1497       Если (!SlotProperties.Contains(LayoutDataLabel))
1499         Записывает в bShouldReproduceOffsets значение false
1500         Выходит из ближайшего цикла или switch — break;
1504     Объявляет — FVector2D FirstWidgetPosition;
1505     Вызывает ParentWidget->Modify()
1506     Перебор — for ( UWidget* NewWidget : RootPasteWidgets )
1508       Объявляет — UPanelSlot* Slot;
1509       Если ( IndexToInsert == INDEX_NONE )
1511         Записывает в Slot значение ParentWidget->AddChild(NewWidget)
1513       Иначе
1515         Записывает в Slot значение ParentWidget->InsertChildAt(IndexToInsert, NewWidget)
1518       Если ( Slot )
1520         Если ( UWidgetSlotPair* OldSlotData = PastedExtraSlotData.FindRef(NewWidget->GetFName()) )
1522           Объявляет — TMap<FName, FString> OldSlotProperties;
1523           Вызывает OldSlotData->GetSlotProperties(OldSlotProperties)
1524           Вызывает FWidgetBlueprintEditorUtils::ImportPropertiesFromText(Slot, OldSlotProperties)
1527           Если (NewWidget == RootPasteWidgets[0])
1529             Если (UCanvasPanelSlot* FirstCanvasSlot = Cast<UCanvasPanelSlot>(Slot))
1531               Записывает в FirstWidgetPosition значение FirstCanvasSlot->GetPosition()
1536         Вызывает BlueprintEditor->RefreshPreview()
1538         Объявляет — FWidgetReference WidgetRef = BlueprintEditor->GetReferenceFromTemplate(NewWidget);
1540         Объявляет — UPanelSlot* PreviewSlot = WidgetRef.GetPreview()->Slot;
1541         Объявляет — UPanelSlot* TemplateSlot = WidgetRef.GetTemplate()->Slot;
1543         Если ( UCanvasPanelSlot* CanvasSlot = Cast<UCanvasPanelSlot>(PreviewSlot) )
1545           Объявляет — FVector2D PasteOffset = FVector2D(0, 0);
1546           Если (bShouldReproduceOffsets)
1548             Записывает в PasteOffset значение CanvasSlot->GetPosition()- FirstWidgetPosition
1551           Если (UCanvasPanel* Canvas = Cast<UCanvasPanel>(CanvasSlot->Parent))
1553             Вызывает Canvas->TakeWidget()
1556           Вызывает CanvasSlot->SaveBaseLayout()
1557           Вызывает CanvasSlot->SetDesiredPosition(PasteLocation + PasteOffset)
1558           Вызывает CanvasSlot->RebaseLayout()
1561         Объявляет — TMap<FName, FString> SlotProperties;
1562         Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(PreviewSlot, SlotProperties)
1563         Вызывает FWidgetBlueprintEditorUtils::ImportPropertiesFromText(TemplateSlot, SlotProperties)
1567     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
1569   Иначе
1571     Вызывает check(RootPasteWidgets.Num() == 1) // If we've arrived here, we must be creating the root widget from paste data, and there can only be // one item in the paste data by now. BP->WidgetTree->Modify()
1576     Если (RootPasteWidgets.Num() > 0)
1578       Записывает в BP->WidgetTree->RootWidget значение RootPasteWidgets[0]
1581     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
1584 Иначе
1586   Вызывает ImportWidgets()
1588   Если ( RootPasteWidgets.Num() > 1 )
1590     Объявляет — FNotificationInfo Info(LOCTEXT("NamedSlotsOnlyHoldOneWidget", "Can't paste content, a slot can only hold one widget at the root."));
1591     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1593     Записывает в bTransactionSuccessful значение false
1594     Возвращает TArray<UWidget*>()
1597   Вызывает BP->WidgetTree->Modify()
1600   Если (UWidget* NamedSlotHostWidget = ParentWidgetRef.GetTemplate())
1602     Вызывает NamedSlotHostWidget->SetFlags(RF_Transactional)
1603     Вызывает NamedSlotHostWidget->Modify()
1605     Объявляет — INamedSlotInterface* NamedSlotInterface = Cast<INamedSlotInterface>(NamedSlotHostWidget);
1606     Вызывает NamedSlotInterface->SetContentForSlot(SlotName, RootPasteWidgets[0])
1608   Иначе
1614     Вызывает BP->WidgetTree->Modify()
1615     Вызывает BP->WidgetTree->SetContentForSlot(SlotName, RootPasteWidgets[0])
1618   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
1621 Возвращает RootPasteWidgets
```

<a id="sym-1111238"></a>

## FWidgetBlueprintEditorUtils::PasteWidgetsInternal::__anonebf641a60902

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1362 · function

```
FWidgetBlueprintEditorUtils::PasteWidgetsInternal::__anonebf641a60902()
```

Лямбда AST · строки 1362–1394

```
1361 Захват лямбды — [&]
1363 Вызывает FWidgetBlueprintEditorUtils::ImportWidgetsFromText(BP, TextToImport, /*out*/ PastedWidgets, /*out*/ PastedExtraSlotData)
1365 Перебор — for (UWidget* NewWidget : PastedWidgets)
1367   Вызывает BP->OnVariableAdded(NewWidget->GetFName())
1371   Если (NewWidget->GetParent() == nullptr)
1374     Объявляет — bool bIsNamedSlot = false;
1375     Перебор — for (UWidget* ContainerWidget : PastedWidgets)
1377       Если (INamedSlotInterface* NamedSlotContainer = Cast<INamedSlotInterface>(ContainerWidget))
1379         Если (NamedSlotContainer->ContainsContent(NewWidget))
1381           Записывает в bIsNamedSlot значение true
1382           Выходит из ближайшего цикла или switch — break;
1388     Если (!bIsNamedSlot)
1390       Вызывает RootPasteWidgets.Add(NewWidget)
```

<a id="sym-1111239"></a>

## FWidgetBlueprintEditorUtils::ProcessImportedText

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1624 · function

```
FWidgetObjectTextFactory FWidgetBlueprintEditorUtils::ProcessImportedText(UWidgetBlueprint * BP,const FString & TextToImport,UPackage * & TempPackage)
```

AST · строки 1624–1646

```
1628 Записывает в TempPackage значение NewObject<UPackage>(nullptr, TEXT("/Engine/UMG/Editor/Transient"), RF_Transient)
1632 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
1634   Объявляет — const FString PackageNamespace = TextNamespaceUtil::EnsurePackageNamespace(BP);
1635   Если (!PackageNamespace.IsEmpty())
1637     Вызывает TextNamespaceUtil::ForcePackageNamespace(TempPackage, PackageNamespace)
1643 Объявляет — FWidgetObjectTextFactory Factory;
1644 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
1645 Возвращает Factory
```

<a id="sym-1111240"></a>

## FWidgetBlueprintEditorUtils::ImportWidgetsFromText

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1648 · function

```
void FWidgetBlueprintEditorUtils::ImportWidgetsFromText(UWidgetBlueprint * BP,const FString & TextToImport,TSet<UWidget * > & ImportedWidgetSet,TMap<FName,UWidgetSlotPair * > & PastedExtraSlotData)
```

AST · строки 1648–1722

```
1650 Объявляет — UPackage* TempPackage = nullptr;
1651 Объявляет — FWidgetObjectTextFactory Factory = ProcessImportedText(BP, TextToImport, TempPackage);
1652 Объявляет — TGCObjectScopeGuard<UPackage> TempPackageGCGuard(TempPackage);
1654 Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
1655 Объявляет — const TArrayView<const TSharedPtr<IClipboardExtension>> ClipboardExtensions = EditorModule.GetClipboardExtensibilityManager()->GetExtensions();
1656 Перебор — for (const TSharedPtr<IClipboardExtension>& ClipboardExtension : ClipboardExtensions)
1658   Вызывает ClipboardExtension->ProcessImportedText(BP, TextToImport, TempPackage)
1661 Записывает в PastedExtraSlotData значение Factory.MissingSlotData
1663 Перебор — for ( auto& Entry : Factory.NewWidgetMap )
1665   Объявляет — UWidget* Widget = Entry.Value;
1667   Вызывает ImportedWidgetSet.Add(Widget)
1669   Вызывает Widget->SetFlags(RF_Transactional)
1672   Объявляет — UPanelWidget* PanelWidget = Cast<UPanelWidget>(Widget);
1673   Если (PanelWidget)
1675     Объявляет — TArray<UPanelSlot*> PanelSlots = PanelWidget->GetSlots();
1676     Цикл — for (int32 i = 0; i < PanelWidget->GetChildrenCount(); i++)
1678       Объявляет — UWidget* PanelChild = PanelWidget->GetChildAt(i);
1679       Если (ensure(PanelChild))
1681         Записывает в PanelChild->Slot значение PanelSlots[i]
1687   Объявляет — FString WidgetOldName = Widget->GetName();
1688   Объявляет — FString NewName = FindNextValidName(BP->WidgetTree, WidgetOldName);
1689   Если (NewName != WidgetOldName)
1691     Объявляет — UWidgetSlotPair* SlotData = PastedExtraSlotData.FindRef(Widget->GetFName());
1692     Если ( SlotData )
1694       Вызывает PastedExtraSlotData.Remove(Widget->GetFName())
1696     Вызывает Widget->Rename(*NewName, BP->WidgetTree)
1698     Если (Widget->GetDisplayLabel().Equals(WidgetOldName))
1700       Вызывает Widget->SetDisplayLabel(Widget->GetName())
1703     Если ( SlotData )
1705       Вызывает SlotData->SetWidgetName(Widget->GetFName())
1706       Вызывает PastedExtraSlotData.Add(Widget->GetFName(), SlotData)
1709   Иначе
1711     Вызывает Widget->Rename(*WidgetOldName, BP->WidgetTree)
1714   Перебор — for (const TSharedPtr<IClipboardExtension>& Extension : ClipboardExtensions)
1716     Если (Extension->CanImportFromClipboard(Widget))
1718       Вызывает Extension->ImportDataToWidget(Widget, FName(WidgetOldName))
```

<a id="sym-1111241"></a>

## FWidgetBlueprintEditorUtils::ExportPropertiesToText

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1724 · function

```
void FWidgetBlueprintEditorUtils::ExportPropertiesToText(UObject * Object,TMap<FName,FString> & ExportedProperties)
```

AST · строки 1724–1747

```
1726 Если ( Object )
1728   Объявляет — static const TSet<FName> SpecialCaseProperties = { TEXT("bIsVariable") };
1729   Цикл — for ( TFieldIterator<FProperty> PropertyIt(Object->GetClass()); PropertyIt && PropertyIt.GetStruct() != UVisual::StaticClass(); ++PropertyIt )
1731     Объявляет — FProperty* Property = *PropertyIt;
1734     Если (!Property->HasAnyPropertyFlags(CPF_TextExportTransient | CPF_Transient | CPF_DuplicateTransient | CPF_DisableEditOnInstance) && ( Property->HasAllPropertyFlags(CPF_Edit) || Property->IsA<FMulticastDelegateProperty>() || SpecialCaseProperties.Contains(Property->GetFName())))
1739       Объявляет — FString ValueText;
1740       Если (Property->ExportText_InContainer(0, ValueText, Object, Object, Object, PPF_Copy))
1742         Вызывает ExportedProperties.Add(Property->GetFName(), ValueText)
```

<a id="sym-1111242"></a>

## FWidgetBlueprintEditorUtils::ImportPropertiesFromText

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1749 · function

```
void FWidgetBlueprintEditorUtils::ImportPropertiesFromText(UObject * Object,const TMap<FName,FString> & ExportedProperties)
```

AST · строки 1749–1768

```
1751 Если ( Object )
1753   Перебор — for ( const auto& Entry : ExportedProperties )
1755     Если ( FProperty* Property = FindFProperty<FProperty>(Object->GetClass(), Entry.Key) )
1757       Объявляет — FEditPropertyChain PropertyChain;
1758       Вызывает PropertyChain.AddHead(Property)
1759       Вызывает Object->PreEditChange(PropertyChain)
1761       Вызывает Property->ImportText_InContainer(*Entry.Value, Object, Object, PPF_Copy)
1763       Объявляет — FPropertyChangedEvent ChangedEvent(Property);
1764       Вызывает Object->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-1111243"></a>

## FWidgetBlueprintEditorUtils::DoesClipboardTextContainWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1770 · function

```
bool FWidgetBlueprintEditorUtils::DoesClipboardTextContainWidget(UWidgetBlueprint * BP)
```

AST · строки 1770–1777

```
1772 Объявляет — FString TextToImport;
1773 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1774 Объявляет — UPackage* TempPackage = nullptr;
1775 Объявляет — FWidgetObjectTextFactory Factory = ProcessImportedText(BP, TextToImport, TempPackage);
1776 Возвращает Factory.NewWidgetMap.Num() > 0
```

<a id="sym-1111244"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetProperty

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1779 · function

```
bool FWidgetBlueprintEditorUtils::IsBindWidgetProperty(const FProperty * InProperty)
```

AST · строки 1779–1783

```
1781 Объявляет — bool bIsOptional;
1782 Возвращает IsBindWidgetProperty(InProperty, bIsOptional)
```

<a id="sym-1111245"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetProperty

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1785 · function

```
bool FWidgetBlueprintEditorUtils::IsBindWidgetProperty(const FProperty * InProperty,bool & bIsOptional)
```

AST · строки 1785–1796

```
1787 Если ( InProperty )
1789   Объявляет — bool bIsBindWidget = InProperty->HasMetaData("BindWidget") || InProperty->HasMetaData("BindWidgetOptional");
1790   Записывает в bIsOptional значение InProperty->HasMetaData("BindWidgetOptional") || ( InProperty->HasMetaData("OptionalWidget") || InProperty->GetBoolMetaData("OptionalWidget") )
1792   Возвращает bIsBindWidget
1795 Возвращает false
```

<a id="sym-1111246"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1798 · function

```
bool FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(const FProperty * InProperty)
```

AST · строки 1798–1802

```
1800 Объявляет — bool bIsOptional;
1801 Возвращает IsBindWidgetAnimProperty(InProperty, bIsOptional)
```

<a id="sym-1111247"></a>

## FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1804 · function

```
bool FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(const FProperty * InProperty,bool & bIsOptional)
```

AST · строки 1804–1815

```
1806 Если (InProperty)
1808   Объявляет — bool bIsBindWidgetAnim = InProperty->HasMetaData("BindWidgetAnim") || InProperty->HasMetaData("BindWidgetAnimOptional");
1809   Записывает в bIsOptional значение InProperty->HasMetaData("BindWidgetAnimOptional")
1811   Возвращает bIsBindWidgetAnim
1814 Возвращает false
```

<a id="sym-1111248"></a>

## UE::UMG::Private::FUnloadedBlueprintData::FUnloadedBlueprintData

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1823 · function

```
UE::UMG::Private::FUnloadedBlueprintData::FUnloadedBlueprintData(const FAssetData & InAssetData)
```

AST · строки 1823–1842

```
1824 Инициализирует — :ClassPath() , ClassFlags(CLASS_None) , bIsNormalBlueprintType(false)
1828 Записывает в ClassName значение MakeShared<FString>(InAssetData.AssetName.ToString())
1830 Объявляет — FString GeneratedClassPath;
1831 Объявляет — const UClass* AssetClass = InAssetData.GetClass();
1832 Если (AssetClass && AssetClass->IsChildOf(UBlueprintGeneratedClass::StaticClass()))
1834   Записывает в ClassPath значение InAssetData.ToSoftObjectPath().GetAssetPathString()
1836 Иначе
1836   Если (InAssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, GeneratedClassPath))
1838     Записывает в ClassPath значение FTopLevelAssetPath(*FPackageName::ExportTextPathToObjectPath(GeneratedClassPath))
1841 Вызывает FEditorClassUtils::GetImplementedInterfaceClassPathsFromAsset(InAssetData, ImplementedInterfaces)
```

<a id="sym-1111249"></a>

## UE::UMG::Private::FUnloadedBlueprintData::~FUnloadedBlueprintData

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1844 · function

```
UE::UMG::Private::FUnloadedBlueprintData::~FUnloadedBlueprintData()
```

AST · строки 1844–1846

```
1845 Пустое тело функции.
```

<a id="sym-1111250"></a>

## UE::UMG::Private::FUnloadedBlueprintData::HasAnyClassFlags

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1849 · function

```
bool UE::UMG::Private::FUnloadedBlueprintData::HasAnyClassFlags(uint32 InFlagsToCheck) const
```

AST · строки 1849–1852

```
1851 Возвращает (ClassFlags & InFlagsToCheck) != 0
```

<a id="sym-1111251"></a>

## UE::UMG::Private::FUnloadedBlueprintData::HasAllClassFlags

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1854 · function

```
bool UE::UMG::Private::FUnloadedBlueprintData::HasAllClassFlags(uint32 InFlagsToCheck) const
```

AST · строки 1854–1857

```
1856 Возвращает ((ClassFlags & InFlagsToCheck) == InFlagsToCheck)
```

<a id="sym-1111252"></a>

## UE::UMG::Private::FUnloadedBlueprintData::SetClassFlags

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1859 · function

```
void UE::UMG::Private::FUnloadedBlueprintData::SetClassFlags(uint32 InFlags)
```

Выполняет присваивание ClassFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1859–1862

```
1861 Записывает в ClassFlags значение InFlags
```

<a id="sym-1111253"></a>

## UE::UMG::Private::FUnloadedBlueprintData::ImplementsInterface

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1864 · function

```
bool UE::UMG::Private::FUnloadedBlueprintData::ImplementsInterface(const UClass * InInterface) const
```

AST · строки 1864–1876

```
1866 Объявляет — FString InterfacePath = InInterface->GetPathName();
1867 Перебор — for (const FString& ImplementedInterface : ImplementedInterfaces)
1869   Если (ImplementedInterface == InterfacePath)
1871     Возвращает true
1875 Возвращает false
```

<a id="sym-1111254"></a>

## UE::UMG::Private::FUnloadedBlueprintData::IsChildOf

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1878 · function

```
bool UE::UMG::Private::FUnloadedBlueprintData::IsChildOf(const UClass * InClass) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1878–1881

```
1880 Возвращает false
```

<a id="sym-1111255"></a>

## UE::UMG::Private::FUnloadedBlueprintData::IsA

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1883 · function

```
bool UE::UMG::Private::FUnloadedBlueprintData::IsA(const UClass * InClass) const
```

AST · строки 1883–1887

```
1886 Возвращает UBlueprintGeneratedClass::StaticClass()->UObject::IsA(InClass)
```

<a id="sym-1111256"></a>

## UE::UMG::Private::FUnloadedBlueprintData::GetClassWithin

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1889 · function

```
const UClass * UE::UMG::Private::FUnloadedBlueprintData::GetClassWithin() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1889–1892

```
1891 Возвращает nullptr
```

<a id="sym-1111257"></a>

## UE::UMG::Private::FUnloadedBlueprintData::GetNativeParent

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1894 · function

```
const UClass * UE::UMG::Private::FUnloadedBlueprintData::GetNativeParent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1894–1897

```
1896 Возвращает nullptr
```

<a id="sym-1111258"></a>

## UE::UMG::Private::FUnloadedBlueprintData::SetNormalBlueprintType

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1899 · function

```
void UE::UMG::Private::FUnloadedBlueprintData::SetNormalBlueprintType(bool bInNormalBPType)
```

Выполняет присваивание bIsNormalBlueprintType из bInNormalBPType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1899–1902

```
1901 Записывает в bIsNormalBlueprintType значение bInNormalBPType
```

<a id="sym-1111259"></a>

## UE::UMG::Private::FUnloadedBlueprintData::IsNormalBlueprintType

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1904 · function

```
bool UE::UMG::Private::FUnloadedBlueprintData::IsNormalBlueprintType() const
```

AST · строки 1904–1907

```
1906 Возвращает bIsNormalBlueprintType
```

<a id="sym-1111260"></a>

## UE::UMG::Private::FUnloadedBlueprintData::GetClassName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1909 · function

```
TSharedPtr<FString> UE::UMG::Private::FUnloadedBlueprintData::GetClassName() const
```

AST · строки 1909–1912

```
1911 Возвращает ClassName
```

<a id="sym-1111261"></a>

## UE::UMG::Private::FUnloadedBlueprintData::GetClassPathName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1914 · function

```
FTopLevelAssetPath UE::UMG::Private::FUnloadedBlueprintData::GetClassPathName() const
```

AST · строки 1914–1917

```
1916 Возвращает ClassPath
```

<a id="sym-1111262"></a>

## UE::UMG::Private::IsUsableWidgetClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1928 · function

```
bool UE::UMG::Private::IsUsableWidgetClass(const FString & WidgetPathName,const FAssetData & WidgetAssetData,FName Category,const UClass * WidgetClass,TSharedRef<FWidgetBlueprintEditor> InCurrentActiveBlueprintEditor)
```

AST · строки 1928–2029

```
1930 Объявляет — const UWidgetEditingProjectSettings* UMGEditorProjectSettings = FWidgetBlueprintEditorUtils::GetRelevantSettings(InCurrentActiveBlueprintEditor);
1933 Если (!UMGEditorProjectSettings->bShowWidgetsFromEngineContent)
1935   Если (WidgetPathName.StartsWith(TEXT("/Engine")))
1937     Возвращает false
1942 Если (!UMGEditorProjectSettings->bShowWidgetsFromDeveloperContent)
1944   Если (WidgetPathName.StartsWith(TEXT("/Game/Developers")))
1946     Возвращает false
1950 Объявляет — UWidgetBlueprint* WidgetBP = InCurrentActiveBlueprintEditor->GetWidgetBlueprintObj();
1951 Объявляет — const bool bAllowEditorWidget = WidgetBP ? WidgetBP->AllowEditorWidget() : false;
1952 Если (!bAllowEditorWidget)
1954   Если (WidgetClass && IsEditorOnlyObject(WidgetClass))
1956     Возвращает false
1958   Иначе
1958     Если (WidgetAssetData.IsValid())
1961       Объявляет — const UClass* AssetClass = WidgetAssetData.GetClass();
1962       Если (AssetClass && IsEditorOnlyObject(AssetClass))
1964         Возвращает false
1970 Если (UMGEditorProjectSettings->bUseEditorConfigPaletteFiltering)
1972   Объявляет — FClassViewerModule* ClassViewerModule = FModuleManager::GetModulePtr<FClassViewerModule>("ClassViewer");
1973   Объявляет — const TSharedPtr<IClassViewerFilter> GlobalClassFilter = ClassViewerModule ? ClassViewerModule->GetGlobalClassViewerFilter() : TSharedPtr<IClassViewerFilter>();
1974   Если (UMGEditorProjectSettings->GetAllowedPaletteCategories().PassesFilter(Category) && GlobalClassFilter.IsValid())
1976     Если (WidgetClass)
1978       Возвращает GlobalClassFilter->IsClassAllowed(FClassViewerInitializationOptions(), WidgetClass, ClassViewerModule->CreateFilterFuncs())
1980     Иначе
1980       Если (WidgetAssetData.IsValid())
1982         Объявляет — TSharedRef<FUnloadedBlueprintData> UnloadedBlueprint = MakeShared<FUnloadedBlueprintData>(WidgetAssetData);
1983         Возвращает GlobalClassFilter->IsUnloadedClassAllowed(FClassViewerInitializationOptions(), UnloadedBlueprint, ClassViewerModule->CreateFilterFuncs())
1987   Объявляет — auto IsPathUnderMountPoints = [](FStringView Path) { static const FString EnginePath = TEXT("Engine"); static const FString GamePath = TEXT("Game"); const TSet<FString>& MountPoints = IPluginManager::Get().GetBuiltInPluginNames(); if (MountPoints.Num() > 0) { const FStringView MountPoint = FPathViews::GetMountPointNameFromPath(Path); return MountPoints.ContainsByHash(GetTypeHash(MountPoint), MountPoint) || MountPoint.Equals(EnginePath, ESearchCase::IgnoreCase) || MountPoint.Equals(GamePath, ESearchCase::IgnoreCase); } return false; };
2003   Объявляет — const bool bPassesAllowedPalletteFilter = UMGEditorProjectSettings->GetAllowedPaletteWidgets().PassesFilter(WidgetPathName);
2004   Если (FPackageName::IsScriptPackage(WidgetPathName))
2006     Возвращает bPassesAllowedPalletteFilter
2009   Объявляет — const bool bPathUnderMountPoints = IsPathUnderMountPoints(WidgetPathName);
2010   Если (bPathUnderMountPoints && !bPassesAllowedPalletteFilter)
2012     Возвращает false
2015   Возвращает true
2017 Иначе
2020   Перебор — for (const FSoftClassPath& WidgetClassToHide : UMGEditorProjectSettings->WidgetClassesToHide)
2022     Если (WidgetPathName.Find(WidgetClassToHide.ToString()) == 0)
2024       Возвращает false
2028 Возвращает true
```

<a id="sym-1111263"></a>

## UE::UMG::Private::IsUsableWidgetClass::__anonebf641a60a02

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 1988 · function

```
UE::UMG::Private::IsUsableWidgetClass::__anonebf641a60a02(FStringView Path)
```

Лямбда AST · строки 1988–2001

```
1987 Захват лямбды — []
1989 Объявляет — static const FString EnginePath = TEXT("Engine");
1990 Объявляет — static const FString GamePath = TEXT("Game");
1992 Объявляет — const TSet<FString>& MountPoints = IPluginManager::Get().GetBuiltInPluginNames();
1993 Если (MountPoints.Num() > 0)
1995   Объявляет — const FStringView MountPoint = FPathViews::GetMountPointNameFromPath(Path);
1996   Возвращает MountPoints.ContainsByHash(GetTypeHash(MountPoint), MountPoint) || MountPoint.Equals(EnginePath, ESearchCase::IgnoreCase) || MountPoint.Equals(GamePath, ESearchCase::IgnoreCase)
2000 Возвращает false
```

<a id="sym-1111264"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2032 · function

```
bool FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const UClass * WidgetClass)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2032–2035

```
2034 Возвращает false
```

<a id="sym-1111265"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2037 · function

```
TValueOrError<FWidgetBlueprintEditorUtils::FUsableWidgetClassResult,void> FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const FAssetData & WidgetAsset)
```

Возвращает результат MakeError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2037–2040

```
2039 Возвращает MakeError()
```

<a id="sym-1111266"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2042 · function

```
bool FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const UClass * WidgetClass,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor)
```

AST · строки 2042–2069

```
2044 Если (WidgetClass->IsChildOf(UWidget::StaticClass()))
2047   Объявляет — bool bIsExperimental, bIsEarlyAccess;
2048   Объявляет — FString MostDerivedDevelopmentClassName;
2049   Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(const_cast<UClass*>(WidgetClass), bIsExperimental, bIsEarlyAccess, MostDerivedDevelopmentClassName)
2050   Объявляет — const bool bIsInvalid = WidgetClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists);
2051   Если (bIsExperimental || bIsEarlyAccess || bIsInvalid)
2053     Возвращает false
2057   Объявляет — const bool bIsSkeletonClass = WidgetClass->HasAnyFlags(RF_Transient) && WidgetClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint);
2060   Если (bIsSkeletonClass)
2062     Возвращает false
2065   Возвращает UE::UMG::Private::IsUsableWidgetClass(WidgetClass->GetPathName(), FAssetData(), *WidgetClass->GetDefaultObject<UWidget>()->GetPaletteCategory().ToString(), WidgetClass, BlueprintEditor)
2068 Возвращает false
```

<a id="sym-1111267"></a>

## FWidgetBlueprintEditorUtils::IsUsableWidgetClass

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2071 · function

```
TValueOrError<FWidgetBlueprintEditorUtils::FUsableWidgetClassResult,void> FWidgetBlueprintEditorUtils::IsUsableWidgetClass(const FAssetData & WidgetAsset,TSharedRef<FWidgetBlueprintEditor> InCurrentActiveBlueprintEditor)
```

AST · строки 2071–2127

```
2073 Если (const UClass* WidgetAssetClass = WidgetAsset.GetClass(EResolveClass::No))
2075   Если (IsUsableWidgetClass(WidgetAssetClass, InCurrentActiveBlueprintEditor))
2077     Объявляет — FWidgetBlueprintEditorUtils::FUsableWidgetClassResult Result;
2078     Записывает в Result.NativeParentClass значение WidgetAssetClass
2079     Записывает в Result.AssetClassFlags значение WidgetAssetClass->GetClassFlags()
2080     Возвращает MakeValue(Result)
2085 Объявляет — UClass* NativeParentClass = nullptr;
2086 Объявляет — FString NativeParentClassName;
2087 Вызывает WidgetAsset.GetTagValue(FBlueprintTags::NativeParentClassPath, NativeParentClassName)
2088 Если (NativeParentClassName.IsEmpty())
2090   Возвращает MakeError()
2092 Иначе
2094   Объявляет — const FString NativeParentClassPath = FPackageName::ExportTextPathToObjectPath(NativeParentClassName);
2095   Если (NativeParentClassPath.StartsWith(TEXT("/")))
2098     Объявляет — const FString RedirectedClassPath = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(NativeParentClassPath)).ToString();
2099     Записывает в NativeParentClass значение UClass::TryFindTypeSlow<UClass>(RedirectedClassPath)
2101   Если (NativeParentClass == nullptr)
2103     Возвращает MakeError()
2105   Если (!NativeParentClass->IsChildOf(UWidget::StaticClass()))
2107     Возвращает MakeError()
2111 Объявляет — EClassFlags BPFlags = static_cast<EClassFlags>(WidgetAsset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags));
2112 Объявляет — const bool bIsInvalid = (BPFlags & (CLASS_Deprecated | CLASS_Abstract | CLASS_NewerVersionExists)) != 0;
2113 Если (bIsInvalid)
2115   Возвращает MakeError()
2118 Объявляет — const FName CategoryName = *GetPaletteCategory(WidgetAsset, TSubclassOf<UWidget>(NativeParentClass)).ToString();
2119 Если (UE::UMG::Private::IsUsableWidgetClass(WidgetAsset.GetObjectPathString(), WidgetAsset, CategoryName, nullptr, InCurrentActiveBlueprintEditor))
2121   Объявляет — FWidgetBlueprintEditorUtils::FUsableWidgetClassResult Result;
2122   Записывает в Result.NativeParentClass значение NativeParentClass
2123   Записывает в Result.AssetClassFlags значение BPFlags
2124   Возвращает MakeValue(Result)
2126 Возвращает MakeError()
```

<a id="sym-1111268"></a>

## RemoveSuffixFromName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2129 · function

```
FString RemoveSuffixFromName(const FString OldName)
```

AST · строки 2129–2147

```
2131 Объявляет — int NameLen = OldName.Len();
2132 Объявляет — int SuffixIndex = 0;
2133 Если (OldName.FindLastChar('_', SuffixIndex))
2135   Записывает в NameLen значение SuffixIndex
2136   Цикл — for (int32 i = SuffixIndex + 1; i < OldName.Len(); ++i)
2138     Объявляет — const TCHAR& C = OldName[i];
2139     Объявляет — const bool bGoodChar = ((C >= '0') && (C <= '9'));
2140     Если (!bGoodChar)
2142       Возвращает OldName
2146 Возвращает FString::ConstructFromPtrSize(*OldName, NameLen)
```

<a id="sym-1111269"></a>

## FWidgetBlueprintEditorUtils::FindNextValidName

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2149 · function

```
FString FWidgetBlueprintEditorUtils::FindNextValidName(UWidgetTree * WidgetTree,const FString & Name)
```

AST · строки 2149–2168

```
2152 Если (FindObject<UObject>(WidgetTree, *Name))
2155   Объявляет — FString NameWithoutSuffix = RemoveSuffixFromName(Name);
2156   Объявляет — FString NewName = NameWithoutSuffix;
2158   Объявляет — int32 Postfix = 0;
2159   Цикл с условием — while (FindObject<UObject>(WidgetTree, *NewName))
2161     Операция — ++Postfix
2162     Записывает в NewName значение FString::Printf(TEXT("%s_%d"), *NameWithoutSuffix, Postfix)
2165   Возвращает NewName
2167 Возвращает Name
```

<a id="sym-1111270"></a>

## FWidgetBlueprintEditorUtils::FindLatestWidgetTree

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2170 · function

```
UWidgetTree * FWidgetBlueprintEditorUtils::FindLatestWidgetTree(UWidgetBlueprint * Blueprint,UUserWidget * UserWidget)
```

AST · строки 2170–2186

```
2172 Объявляет — UWidgetTree* LatestWidgetTree = Blueprint->WidgetTree;
2175 Если (LatestWidgetTree->RootWidget == nullptr)
2177   Объявляет — UWidgetBlueprintGeneratedClass* BGClass = UserWidget->GetWidgetTreeOwningClass();
2180   Если (BGClass && BGClass != Blueprint->GeneratedClass)
2182     Записывает в LatestWidgetTree значение BGClass->GetWidgetTreeArchetype()
2185 Возвращает LatestWidgetTree
```

<a id="sym-1111271"></a>

## FWidgetBlueprintEditorUtils::UpdateHittestGrid

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2188 · function

```
int32 FWidgetBlueprintEditorUtils::UpdateHittestGrid(FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,float Scale,FVector2D DrawSize,float DeltaTime)
```

AST · строки 2188–2225

```
2190 Вызывает FSlateApplication::Get().InvalidateAllWidgets(false)
2192 Объявляет — const FGeometry WindowGeometry = FGeometry::MakeRoot(DrawSize * (1.f / Scale), FSlateLayoutTransform(Scale));
2193 Объявляет — const FSlateRect WindowClipRect = WindowGeometry.GetLayoutBoundingRect();
2194 Объявляет — FPaintArgs PaintArgs(nullptr, HitTestGrid, FVector2D::ZeroVector, FApp::GetCurrentTime(), DeltaTime);
2196 Объявляет — FSlateRenderer* MainSlateRenderer = FSlateApplication::Get().GetRenderer();
2197 Объявляет — FScopeLock ScopeLock(MainSlateRenderer->GetResourceCriticalSection());
2199 Вызывает Window->SlatePrepass(WindowGeometry.Scale)
2200 Вызывает PaintArgs.GetHittestGrid().SetHittestArea(WindowClipRect.GetTopLeft(), WindowClipRect.GetSize())
2201 Вызывает PaintArgs.GetHittestGrid().Clear()
2204 Объявляет — bool bUseGammaSpace = false;
2205 Объявляет — TSharedPtr<ISlate3DRenderer, ESPMode::ThreadSafe> Renderer = FModuleManager::Get().LoadModuleChecked<ISlateRHIRendererModule>("SlateRHIRenderer") .CreateSlate3DRenderer(bUseGammaSpace);
2208 Объявляет — int32 MaxLayerId = 0;
2210 Объявляет — ISlate3DRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *Renderer };
2211 Объявляет — FSlateWindowElementList& WindowElementList = ScopedDrawBuffer.GetDrawBuffer().AddWindowElementList(Window);
2213 Записывает в MaxLayerId значение Window->Paint( PaintArgs, WindowGeometry, WindowClipRect, WindowElementList, 0, FWidgetStyle(), Window->IsEnabled())
2222 Вызывает FSlateApplication::Get().InvalidateAllWidgets(false)
2224 Возвращает MaxLayerId
```

<a id="sym-1111272"></a>

## FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2227 · function

```
TTuple<FVector2D,FVector2D> FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize(UUserWidget * UserWidget,FVector2D DesiredSize,FVector2D PreviewSize,EDesignPreviewSizeMode SizeMode,TOptional<FVector2D> ThumbnailCustomSize)
```

AST · строки 2227–2274

```
2229 Объявляет — FVector2D Size(PreviewSize.X, PreviewSize.Y);
2230 Объявляет — FVector2D Area(PreviewSize.X, PreviewSize.Y);
2232 Если (UserWidget)
2235   Выбор ветви — switch (SizeMode)
2237     Ветка EDesignPreviewSizeMode::Custom
2238       Записывает в Area значение ThumbnailCustomSize.IsSet()? ThumbnailCustomSize.GetValue() : UserWidget->DesignTimeSize
2240       Если (Area.X == 0)
2242         Записывает в Area.X значение DesiredSize.X
2244       Если (Area.Y == 0)
2246         Записывает в Area.Y значение DesiredSize.Y
2248       Записывает в Size значение Area
2249       Выходит из ближайшего цикла или switch — break;
2250     Ветка EDesignPreviewSizeMode::CustomOnScreen
2251       Записывает в Size значение ThumbnailCustomSize.IsSet() ? ThumbnailCustomSize.GetValue() : UserWidget->DesignTimeSize
2254       Если (Size.X == 0)
2256         Записывает в Size.X значение DesiredSize.X
2258       Если (Size.Y == 0)
2260         Записывает в Size.Y значение DesiredSize.Y
2262       Возвращает TTuple<FVector2D, FVector2D>(Area, Size)
2263     Ветка EDesignPreviewSizeMode::Desired
2264       Записывает в Area значение DesiredSize
2266     Ветка EDesignPreviewSizeMode::DesiredOnScreen
2267       Записывает в Size значение DesiredSize
2268       Возвращает TTuple<FVector2D, FVector2D>(Area, Size)
2269     Ветка EDesignPreviewSizeMode::FillScreen
2270       Выходит из ближайшего цикла или switch — break;
2273 Возвращает TTuple<FVector2D, FVector2D>(Area, Size)
```

<a id="sym-1111273"></a>

## FWidgetBlueprintEditorUtils::GetWidgetPreviewDPIScale

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2276 · function

```
float FWidgetBlueprintEditorUtils::GetWidgetPreviewDPIScale(UUserWidget * UserWidget,FVector2D PreviewSize)
```

AST · строки 2276–2289

```
2279 Если (UserWidget)
2281   Если (UserWidget->DesignSizeMode == EDesignPreviewSizeMode::Custom || UserWidget->DesignSizeMode == EDesignPreviewSizeMode::Desired)
2284     Возвращает 1.0f
2288 Возвращает GetDefault<UUserInterfaceSettings>()->GetDPIScaleBasedOnSize(FIntPoint(FMath::TruncToInt32(PreviewSize.X), FMath::TruncToInt32(PreviewSize.Y)))
```

<a id="sym-1111274"></a>

## FWidgetBlueprintEditorUtils::GetWidgetPreviewUnScaledCustomSize

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2292 · function

```
FVector2D FWidgetBlueprintEditorUtils::GetWidgetPreviewUnScaledCustomSize(FVector2D DesiredSize,UUserWidget * UserWidget,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode)
```

AST · строки 2292–2326

```
2295 Вызывает checkf(DesiredSize.X > 0.f && DesiredSize.Y > 0.f, TEXT("The size should have been previously checked to be > 0."))
2297 Объявляет — FVector2D FinalSize(0.f,0.f);
2298 Объявляет — int32 PreviewWidth;
2299 Объявляет — const TCHAR* ConfigSectionName = TEXT("UMGEditor.Designer");
2300 Вызывает GConfig->GetInt(ConfigSectionName, TEXT("PreviewWidth"), PreviewWidth, GEditorPerProjectIni)
2301 Объявляет — int32 PreviewHeight;
2302 Вызывает GConfig->GetInt(ConfigSectionName, TEXT("PreviewHeight"), PreviewHeight, GEditorPerProjectIni)
2304 Объявляет — FVector2D PreviewSize(PreviewWidth, PreviewHeight);
2306 Объявляет — TTuple<FVector2D, FVector2D> AreaAndSize = GetWidgetPreviewAreaAndSize(UserWidget, DesiredSize, PreviewSize, ConvertThumbnailSizeModeToDesignerSizeMode(ThumbnailSizeMode, UserWidget), ThumbnailCustomSize.IsSet() ? ThumbnailCustomSize.GetValue() : TOptional<FVector2D>());
2308 Объявляет — float DPIScale;
2309 Если (ThumbnailCustomSize.IsSet())
2311   Записывает в DPIScale значение 1.0f
2313 Иначе
2315   Записывает в DPIScale значение GetWidgetPreviewDPIScale(UserWidget, PreviewSize)
2319 Если (ensure(DPIScale > 0.f))
2321   Записывает в FinalSize значение AreaAndSize.Get<1>() / DPIScale
2324 Возвращает FinalSize
```

<a id="sym-1111275"></a>

## FWidgetBlueprintEditorUtils::ConvertThumbnailSizeModeToDesignerSizeMode

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2328 · function

```
EDesignPreviewSizeMode FWidgetBlueprintEditorUtils::ConvertThumbnailSizeModeToDesignerSizeMode(EThumbnailPreviewSizeMode ThumbnailSizeMode,UUserWidget * WidgetInstance)
```

AST · строки 2328–2343

```
2330 Выбор ветви — switch (ThumbnailSizeMode)
2332   Ветка EThumbnailPreviewSizeMode::MatchDesignerMode
2333     Возвращает WidgetInstance->DesignSizeMode
2334   Ветка EThumbnailPreviewSizeMode::FillScreen
2335     Возвращает EDesignPreviewSizeMode::FillScreen
2336   Ветка EThumbnailPreviewSizeMode::Custom
2337     Возвращает EDesignPreviewSizeMode::Custom
2338   Ветка EThumbnailPreviewSizeMode::Desired
2339     Возвращает EDesignPreviewSizeMode::Desired
2340   Ветка default
2341     Возвращает EDesignPreviewSizeMode::Desired
```

<a id="sym-1111276"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTarget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2345 · function

```
TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTarget(UUserWidget * WidgetInstance,UTextureRenderTarget2D * RenderTarget2D)
```

AST · строки 2345–2348

```
2347 Возвращает DrawSWidgetInRenderTargetInternal(WidgetInstance, nullptr, RenderTarget2D, FVector2D(256.f,256.f), false, TOptional<FVector2D>(), EThumbnailPreviewSizeMode::MatchDesignerMode)
```

<a id="sym-1111277"></a>

## FWidgetBlueprintEditorUtils::GetRelevantMutableSettings

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2350 · function

```
UWidgetEditingProjectSettings * FWidgetBlueprintEditorUtils::GetRelevantMutableSettings(TWeakPtr<FWidgetBlueprintEditor> CurrentEditor)
```

AST · строки 2350–2361

```
2352 Если (TSharedPtr<FWidgetBlueprintEditor> PinnedEditor = CurrentEditor.Pin())
2354   Если (UWidgetBlueprint* WidgetBP = PinnedEditor->GetWidgetBlueprintObj())
2356     Возвращает WidgetBP->GetRelevantSettings()
2360 Возвращает GetMutableDefault<UUMGEditorProjectSettings>()
```

<a id="sym-1111278"></a>

## FWidgetBlueprintEditorUtils::GetRelevantSettings

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2363 · function

```
const UWidgetEditingProjectSettings * FWidgetBlueprintEditorUtils::GetRelevantSettings(TWeakPtr<FWidgetBlueprintEditor> CurrentEditor)
```

AST · строки 2363–2374

```
2365 Если (TSharedPtr<FWidgetBlueprintEditor> PinnedEditor = CurrentEditor.Pin())
2367   Если (UWidgetBlueprint* WidgetBP = PinnedEditor->GetWidgetBlueprintObj())
2369     Возвращает WidgetBP->GetRelevantSettings()
2373 Возвращает GetDefault<UUMGEditorProjectSettings>()
```

<a id="sym-1111279"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2376 · function

```
TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(UUserWidget * WidgetInstance,FRenderTarget * RenderTarget2D,FVector2D ThumbnailSize,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode)
```

Возвращает результат DrawSWidgetInRenderTargetInternal с аргументами WidgetInstance, RenderTarget2D, nullptr,ThumbnailSize, true, ThumbnailCustomSize, ThumbnailSizeMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2376–2379

```
2378 Возвращает DrawSWidgetInRenderTargetInternal(WidgetInstance, RenderTarget2D, nullptr,ThumbnailSize, true, ThumbnailCustomSize, ThumbnailSizeMode)
```

<a id="sym-1111280"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2381 · function

```
TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(UUserWidget * WidgetInstance,UTextureRenderTarget2D * RenderTarget2D,FVector2D ThumbnailSize,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode)
```

Возвращает результат DrawSWidgetInRenderTargetInternal с аргументами WidgetInstance, nullptr, RenderTarget2D,ThumbnailSize, true, ThumbnailCustomSize, ThumbnailSizeMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2381–2384

```
2383 Возвращает DrawSWidgetInRenderTargetInternal(WidgetInstance, nullptr, RenderTarget2D,ThumbnailSize, true, ThumbnailCustomSize, ThumbnailSizeMode)
```

<a id="sym-1111281"></a>

## FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetInternal

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2386 · function

```
TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetInternal(UUserWidget * WidgetInstance,FRenderTarget * RenderTarget2D,UTextureRenderTarget2D * TextureRenderTarget,FVector2D ThumbnailSize,bool bIsForThumbnail,TOptional<FVector2D> ThumbnailCustomSize,EThumbnailPreviewSizeMode ThumbnailSizeMode)
```

AST · строки 2386–2477

```
2388 Если (TextureRenderTarget == nullptr && RenderTarget2D == nullptr)
2390   Возвращает TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties>()
2393 Объявляет — FVector2D Offset(0.f, 0.f);
2394 Объявляет — FVector2D ScaledSize(0.f, 0.f);
2395 Объявляет — TSharedPtr<SWidget> WindowContent = WidgetInstance->TakeWidget();
2397 Если (!WindowContent)
2399   Возвращает TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties>()
2402 Объявляет — TSharedRef<SVirtualWindow> Window = SNew(SVirtualWindow);
2403 Объявляет — TUniquePtr<FHittestGrid> HitTestGrid = MakeUnique<FHittestGrid>();
2404 Вызывает Window->SetContent(WindowContent.ToSharedRef())
2405 Вызывает Window->Resize(ThumbnailSize)
2408 Объявляет — FGeometry WindowGeometry = FGeometry::MakeRoot(ThumbnailSize, FSlateLayoutTransform(1.0f));
2409 Вызывает Window->SlatePrepass(1.0f)
2410 Объявляет — FVector2D DesiredSizeWindow = Window->GetDesiredSize();
2412 Если (DesiredSizeWindow.X < SMALL_NUMBER || DesiredSizeWindow.Y < SMALL_NUMBER)
2414   Возвращает TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties>()
2417 Объявляет — FVector2D UnscaledSize = FWidgetBlueprintEditorUtils::GetWidgetPreviewUnScaledCustomSize(DesiredSizeWindow, WidgetInstance, ThumbnailCustomSize, ThumbnailSizeMode);
2418 Если (UnscaledSize.X < SMALL_NUMBER || UnscaledSize.Y < SMALL_NUMBER)
2420   Возвращает TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties>()
2423 Объявляет — float Scale = 1.f;
2425 Если (bIsForThumbnail)
2427   Объявляет — TTuple<float, FVector2D> ScaleAndOffset = FWidgetBlueprintEditorUtils::GetThumbnailImageScaleAndOffset(UnscaledSize, ThumbnailSize);
2428   Записывает в Scale значение ScaleAndOffset.Get<0>()
2429   Записывает в Offset значение ScaleAndOffset.Get<1>()
2432 Записывает в ScaledSize значение UnscaledSize * Scale
2433 Если (ScaledSize.X < 1.f || ScaledSize.Y < 1.f)
2435   Возвращает TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties>()
2439 Объявляет — bool bApplyGammaCorrection = RenderTarget2D? true : false;
2440 Объявляет — FWidgetRenderer* WidgetRenderer = new FWidgetRenderer(bApplyGammaCorrection);
2442 Если (!bIsForThumbnail)
2444   Вызывает WidgetRenderer->SetIsPrepassNeeded(false)
2447 Если (TextureRenderTarget)
2449   Записывает в TextureRenderTarget->Filter значение TF_Bilinear
2450   Записывает в TextureRenderTarget->ClearColor значение FLinearColor::Transparent
2451   Записывает в TextureRenderTarget->SRGB значение true
2452   Записывает в TextureRenderTarget->RenderTargetFormat значение RTF_RGBA8
2454   Объявляет — uint32 ScaledSizeX = static_cast<uint32>(ScaledSize.X);
2455   Объявляет — uint32 ScaledSizeY = static_cast<uint32>(ScaledSize.Y);
2457   Объявляет — const bool bForceLinearGamma = false;
2458   Объявляет — const EPixelFormat RequestedFormat = FSlateApplication::Get().GetRenderer()->GetSlateRecommendedColorFormat();
2459   Вызывает TextureRenderTarget->InitCustomFormat(ScaledSizeX, ScaledSizeY, RequestedFormat, bForceLinearGamma)
2460   Вызывает WidgetRenderer->DrawWindow(TextureRenderTarget, *HitTestGrid, Window, Scale, ScaledSize, 0.1f)
2462 Иначе
2464   Вызывает ensure(RenderTarget2D != nullptr)
2465   Вызывает WidgetRenderer->SetShouldClearTarget(false)
2466   Записывает в WidgetRenderer->ViewOffset значение Offset
2467   Вызывает WidgetRenderer->DrawWindow(RenderTarget2D, *HitTestGrid, Window, Scale, ScaledSize, 0.1f)
2470 Если (WidgetRenderer)
2472   Вызывает BeginCleanup(WidgetRenderer)
2473   Записывает в WidgetRenderer значение nullptr
2476 Возвращает TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties>(FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties{ ScaledSize,Offset })
```

<a id="sym-1111282"></a>

## FWidgetBlueprintEditorUtils::GetThumbnailImageScaleAndOffset

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2479 · function

```
TTuple<float,FVector2D> FWidgetBlueprintEditorUtils::GetThumbnailImageScaleAndOffset(FVector2D WidgetSize,FVector2D ThumbnailSize)
```

AST · строки 2479–2502

```
2483 Вызывает checkf(WidgetSize.X > 0.f && WidgetSize.Y > 0.f, TEXT("The size should have been previously checked to be > 0."))
2485 Объявляет — float Scale;
2486 Объявляет — double XOffset = 0;
2487 Объявляет — double YOffset = 0;
2488 Если (WidgetSize.X > WidgetSize.Y)
2490   Записывает в Scale значение static_cast<float>(ThumbnailSize.X / WidgetSize.X)
2491   Обновляет WidgetSize операцией *= с Scale
2492   Записывает в YOffset значение (ThumbnailSize.Y - WidgetSize.Y) / 2.f
2494 Иначе
2496   Записывает в Scale значение static_cast<float>(ThumbnailSize.Y / WidgetSize.Y)
2497   Обновляет WidgetSize операцией *= с Scale
2498   Записывает в XOffset значение (ThumbnailSize.X - WidgetSize.X) / 2.f
2501 Возвращает TTuple<float, FVector2D>(Scale, FVector2D(XOffset, YOffset))
```

<a id="sym-1111283"></a>

## FWidgetBlueprintEditorUtils::SetTextureAsAssetThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2504 · function

```
void FWidgetBlueprintEditorUtils::SetTextureAsAssetThumbnail(UWidgetBlueprint * WidgetBlueprint,UTexture2D * ThumbnailTexture)
```

AST · строки 2504–2527

```
2506 Объявляет — const TCHAR* ThumbnailName = TEXT("Thumbnail");
2507 Объявляет — UTexture2D* ExistingThumbnail = FindObject<UTexture2D>(WidgetBlueprint, ThumbnailName, EFindObjectFlags::None);
2508 Если (ExistingThumbnail)
2510   Вызывает ExistingThumbnail->Rename(nullptr, GetTransientPackage())
2512 Если (!ThumbnailTexture)
2514   Записывает в WidgetBlueprint->ThumbnailImage значение nullptr
2515   Завершает вызов без значения
2517 Объявляет — FVector2D TextureSize(ThumbnailTexture->GetSizeX(), ThumbnailTexture->GetSizeY());
2518 Если (TextureSize.X < SMALL_NUMBER || TextureSize.Y < SMALL_NUMBER)
2520   Записывает в WidgetBlueprint->ThumbnailImage значение nullptr
2522 Иначе
2524   Вызывает ThumbnailTexture->Rename(ThumbnailName, WidgetBlueprint, REN_NonTransactional | REN_DontCreateRedirectors)
2525   Записывает в WidgetBlueprint->ThumbnailImage значение ThumbnailTexture
```

<a id="sym-1111284"></a>

## FWidgetBlueprintEditorUtils::GetPaletteCategory

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2529 · function

```
FText FWidgetBlueprintEditorUtils::GetPaletteCategory(const TSubclassOf<UWidget> WidgetClass)
```

AST · строки 2529–2536

```
2531 Если (WidgetClass.Get())
2533   Возвращает WidgetClass.GetDefaultObject()->GetPaletteCategory()
2535 Возвращает GetMutableDefault<UWidget>()->GetPaletteCategory()
```

<a id="sym-1111285"></a>

## FWidgetBlueprintEditorUtils::GetPaletteCategory

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2538 · function

```
FText FWidgetBlueprintEditorUtils::GetPaletteCategory(const FAssetData & WidgetAsset,const TSubclassOf<UWidget> NativeClass)
```

AST · строки 2538–2571

```
2542 Если (UClass* WidgetAssetClass = WidgetAsset.GetClass(EResolveClass::No))
2544   Если (WidgetAssetClass->IsChildOf(UWidget::StaticClass()))
2546     Возвращает GetPaletteCategory(TSubclassOf<UWidget>(WidgetAssetClass))
2551 Объявляет — FText FoundPaletteCategoryText = WidgetAsset.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UWidgetBlueprint, PaletteCategory));
2552 Если (!FoundPaletteCategoryText.IsEmpty())
2554   Возвращает FoundPaletteCategoryText
2556 Иначе
2556   Если (NativeClass.Get() != nullptr && NativeClass->IsChildOf(UWidget::StaticClass()) && !NativeClass->IsChildOf(UUserWidget::StaticClass()))
2558     Возвращает NativeClass.GetDefaultObject()->GetPaletteCategory()
2561 Объявляет — static const FTopLevelAssetPath BlueprintGeneratedClassAssetPath = UWidgetBlueprintGeneratedClass::StaticClass()->GetClassPathName();
2562 Объявляет — static const FTopLevelAssetPath WidgetBlueprintAssetPath = UWidgetBlueprint::StaticClass()->GetClassPathName();
2563 Если (WidgetAsset.AssetClassPath == BlueprintGeneratedClassAssetPath || WidgetAsset.AssetClassPath == WidgetBlueprintAssetPath)
2565   Возвращает GetMutableDefault<UUserWidget>()->GetPaletteCategory()
2567 Иначе
2569   Возвращает GetMutableDefault<UWidget>()->GetPaletteCategory()
```

<a id="sym-1111286"></a>

## FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2573 · function

```
UWidgetBlueprint * FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(const UWidget * Widget)
```

AST · строки 2573–2595

```
2575 Если (Widget)
2577   Если (UObject* WidgetTree = Widget->GetOuter())
2579     Объявляет — UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(WidgetTree->GetOuter());
2580     Если (WidgetBlueprint)
2582       Возвращает WidgetBlueprint
2584     Иначе
2584       Если (WidgetTree->GetOuter())
2586         Записывает в WidgetBlueprint значение Cast<UWidgetBlueprint>(WidgetTree->GetOuter()->GetClass()->ClassGeneratedBy)
2587         Если (WidgetBlueprint)
2589           Возвращает WidgetBlueprint
2594 Возвращает nullptr
```

<a id="sym-1111287"></a>

## FWidgetBlueprintEditorUtils::ResolveWidgetTemplates

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2597 · function

```
TSet<UWidget * > FWidgetBlueprintEditorUtils::ResolveWidgetTemplates(const TSet<FWidgetReference> & Widgets)
```

AST · строки 2597–2611

```
2599 Объявляет — TSet<UWidget*> Templates;
2600 Вызывает Algo::TransformIf(Widgets, Templates, [&](const FWidgetReference& Widget) { return Widget.GetTemplate() != nullptr; }, [&](const FWidgetReference& Widget) { return Widget.GetTemplate(); })
2610 Возвращает Templates
```

<a id="sym-1111288"></a>

## FWidgetBlueprintEditorUtils::ResolveWidgetTemplates::__anonebf641a60b02

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2602 · function

```
FWidgetBlueprintEditorUtils::ResolveWidgetTemplates::__anonebf641a60b02(const FWidgetReference& Widget)
```

Лямбда AST · строки 2602–2604

```
2601 Захват лямбды — [&]
2603 Возвращает Widget.GetTemplate() != nullptr
```

<a id="sym-1111289"></a>

## FWidgetBlueprintEditorUtils::ResolveWidgetTemplates::__anonebf641a60c02

Source/Editor/UMGEditor/Private/WidgetBlueprintEditorUtils.cpp, строка 2606 · function

```
FWidgetBlueprintEditorUtils::ResolveWidgetTemplates::__anonebf641a60c02(const FWidgetReference& Widget)
```

Лямбда AST · строки 2606–2608

```
2605 Захват лямбды — [&]
2607 Возвращает Widget.GetTemplate()
```

<a id="sym-1111290"></a>

## UWidgetBlueprintExtension::RequestExtension

Source/Editor/UMGEditor/Private/WidgetBlueprintExtension.cpp, строка 10 · function

```
UWidgetBlueprintExtension * UWidgetBlueprintExtension::RequestExtension(UWidgetBlueprint * InBlueprint,TSubclassOf<UWidgetBlueprintExtension> InExtensionType)
```

AST · строки 10–24

```
12 Вызывает checkf(!InBlueprint->bBeingCompiled, TEXT("Do not use RequestExtension when a blueprint is being compiled."))
15 Если (UWidgetBlueprintExtension* ExistingExtension = GetExtension(InBlueprint, InExtensionType))
17   Возвращает ExistingExtension
21 Объявляет — UWidgetBlueprintExtension* NewExtension = NewObject<UWidgetBlueprintExtension>(InBlueprint, InExtensionType.Get());
22 Вызывает InBlueprint->AddExtension(NewExtension)
23 Возвращает NewExtension
```

<a id="sym-1111291"></a>

## UWidgetBlueprintExtension::GetExtension

Source/Editor/UMGEditor/Private/WidgetBlueprintExtension.cpp, строка 27 · function

```
UWidgetBlueprintExtension * UWidgetBlueprintExtension::GetExtension(const UWidgetBlueprint * InBlueprint,TSubclassOf<UWidgetBlueprintExtension> InExtensionType)
```

AST · строки 27–39

```
30 Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : InBlueprint->GetExtensions())
32   Если (Extension && Extension->GetClass() == InExtensionType)
34     Возвращает CastChecked<UWidgetBlueprintExtension>(Extension)
38 Возвращает nullptr
```

<a id="sym-1111292"></a>

## UWidgetBlueprintExtension::GetExtensions

Source/Editor/UMGEditor/Private/WidgetBlueprintExtension.cpp, строка 42 · function

```
TArray<UWidgetBlueprintExtension * > UWidgetBlueprintExtension::GetExtensions(const UWidgetBlueprint * InBlueprint)
```

AST · строки 42–55

```
44 Объявляет — TArray<UWidgetBlueprintExtension*> Extensions;
46 Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : InBlueprint->GetExtensions())
48   Если (Extension && Extension->GetClass()->IsChildOf(UWidgetBlueprintExtension::StaticClass()))
50     Вызывает Extensions.Add(CastChecked<UWidgetBlueprintExtension>(Extension))
54 Возвращает Extensions
```

<a id="sym-1111293"></a>

## UWidgetBlueprintExtension::GetWidgetBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprintExtension.cpp, строка 57 · function

```
UWidgetBlueprint * UWidgetBlueprintExtension::GetWidgetBlueprint() const
```

Возвращает результат GetOuterUWidgetBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GetOuterUWidgetBlueprint()
```

<a id="sym-1111294"></a>

## FWidgetClassFilter::IsClassAllowed

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 35 · function

```
bool FWidgetClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 35–39

```
37 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-1111295"></a>

## FWidgetClassFilter::IsUnloadedClassAllowed

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 41 · function

```
bool FWidgetClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 41–45

```
43 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1111296"></a>

## UWidgetBlueprintFactory::UWidgetBlueprintFactory

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 49 · function

```
UWidgetBlueprintFactory::UWidgetBlueprintFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–56

```
50 Инициализирует — : Super(ObjectInitializer)
52 Записывает в bCreateNew значение true
53 Записывает в bEditAfterNew значение true
54 Записывает в SupportedClass значение UWidgetBlueprint::StaticClass()
55 Записывает в ParentClass значение nullptr
```

<a id="sym-1111297"></a>

## UWidgetBlueprintFactory::ConfigureProperties

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 58 · function

```
bool UWidgetBlueprintFactory::ConfigureProperties()
```

AST · строки 58–149

```
60 Если (GetDefault<UUMGEditorProjectSettings>()->bUseUserWidgetParentClassViewerSelector || GetDefault<UUMGEditorProjectSettings>()->bUseUserWidgetParentDefaultClassViewerSelector)
62   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
65   Объявляет — FClassViewerInitializationOptions Options;
66   Записывает в Options.DisplayMode значение EClassViewerDisplayMode::Type::TreeView
67   Записывает в Options.Mode значение EClassViewerMode::ClassPicker
68   Записывает в Options.bShowNoneOption значение false
69   Записывает в Options.bExpandAllNodes значение true
70   Записывает в Options.bIsBlueprintBaseOnly значение true
71   Записывает в Options.bShowDefaultClasses значение GetDefault<UUMGEditorProjectSettings>()->bUseUserWidgetParentDefaultClassViewerSelector
72   Записывает в Options.bShowClassesViewer значение GetDefault<UUMGEditorProjectSettings>()->bUseUserWidgetParentClassViewerSelector
74   Объявляет — TSharedPtr<FWidgetClassFilter> Filter = MakeShareable(new FWidgetClassFilter);
75   Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
77   Объявляет — const TArray<TSoftClassPtr<UUserWidget>>& FavoriteWidgetParentClasses = GetDefault<UUMGEditorProjectSettings>()->FavoriteWidgetParentClasses;
78   Цикл — for (int32 Index = 0; Index < FavoriteWidgetParentClasses.Num(); ++Index)
80     Объявляет — UClass* FavoriteWidgetParentClass = FavoriteWidgetParentClasses[Index].LoadSynchronous();
81     Если (FavoriteWidgetParentClass && FavoriteWidgetParentClass->IsChildOf(UUserWidget::StaticClass()))
83       Если (!Options.ExtraPickerCommonClasses.Contains(FavoriteWidgetParentClass))
85         Вызывает Options.ExtraPickerCommonClasses.Add(FavoriteWidgetParentClass)
90   Если (Options.ExtraPickerCommonClasses.Num() == 0)
92     Вызывает Options.ExtraPickerCommonClasses.Add(UUserWidget::StaticClass())
95   Записывает в Filter->DisallowedClassFlags значение CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden | CLASS_HideDropDown
96   Вызывает Filter->AllowedChildrenOfClasses.Add(UUserWidget::StaticClass())
98   Объявляет — const FText TitleText = LOCTEXT("CreateWidgetBlueprint", "Pick Parent Class for New Widget Blueprint");
100   Объявляет — UClass* ChosenParentClass = nullptr;
101   Объявляет — bool isSuccessful = SClassPickerDialog::PickClass(TitleText, Options, ChosenParentClass, UUserWidget::StaticClass());
102   Записывает в ParentClass значение ChosenParentClass ? ChosenParentClass : UUserWidget::StaticClass()
104   Если (!isSuccessful)
106     Возвращает false
110 Если (GetDefault<UUMGEditorProjectSettings>()->bUseWidgetTemplateSelector)
113   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
116   Объявляет — FClassViewerInitializationOptions Options;
117   Записывает в Options.Mode значение EClassViewerMode::ClassPicker
118   Записывает в Options.bShowNoneOption значение true
120   Объявляет — TArray<TSoftClassPtr<UPanelWidget>> CommonRootWidgetClasses = GetDefault <UUMGEditorProjectSettings>()->CommonRootWidgetClasses;
121   Цикл — for (int32 Index = 0; Index < CommonRootWidgetClasses.Num(); ++Index)
123     Объявляет — UClass* PanelWidgetClass = CommonRootWidgetClasses[Index].LoadSynchronous();
124     Если (PanelWidgetClass && PanelWidgetClass->IsChildOf(UPanelWidget::StaticClass()))
126       Если (!Options.ExtraPickerCommonClasses.Contains(PanelWidgetClass))
128         Вызывает Options.ExtraPickerCommonClasses.Add(PanelWidgetClass)
133   Если (Options.ExtraPickerCommonClasses.Num() == 0)
135     Вызывает Options.ExtraPickerCommonClasses.Add(UCanvasPanel::StaticClass())
138   Объявляет — TSharedPtr<FWidgetClassFilter> Filter = MakeShareable(new FWidgetClassFilter);
139   Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
141   Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
142   Вызывает Filter->AllowedChildrenOfClasses.Add(UPanelWidget::StaticClass())
144   Объявляет — const FText TitleText = LOCTEXT("CreateRootWidgetBlueprint", "Pick Root Widget for New Widget Blueprint");
145   Возвращает SClassPickerDialog::PickClass(TitleText, Options, static_cast<UClass*&>(RootWidgetClass), UPanelWidget::StaticClass())
148 Возвращает true
```

<a id="sym-1111298"></a>

## UWidgetBlueprintFactory::ShouldShowInNewMenu

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 151 · function

```
bool UWidgetBlueprintFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–154

```
153 Возвращает true
```

<a id="sym-1111299"></a>

## UWidgetBlueprintFactory::FactoryCreateNew

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 156 · function

```
UObject * UWidgetBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 156–187

```
159 Вызывает check(Class->IsChildOf(UWidgetBlueprint::StaticClass()))
161 Объявляет — UClass* CurrentParentClass = ParentClass;
162 Если (CurrentParentClass == nullptr)
164   Записывает в CurrentParentClass значение UUserWidget::StaticClass()
168 Если (BlueprintType == BPTYPE_Interface)
170   Записывает в CurrentParentClass значение UInterface::StaticClass()
173 Если ( (CurrentParentClass == nullptr) || !FKismetEditorUtilities::CanCreateBlueprintOfClass(CurrentParentClass) || !CurrentParentClass->IsChildOf(UUserWidget::StaticClass()) )
175   Объявляет — FFormatNamedArguments Args;
176   Вызывает Args.Add( TEXT("ClassName"), CurrentParentClass ? FText::FromString( CurrentParentClass->GetName() ) : LOCTEXT("Null", "(null)") )
177   Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("CannotCreateWidgetBlueprint", "Cannot create a Widget Blueprint based on the class '{ClassName}'."), Args ) )
178   Возвращает nullptr
181 Если (!GetDefault<UUMGEditorProjectSettings>()->bUseWidgetTemplateSelector)
183   Записывает в RootWidgetClass значение GetDefault<UUMGEditorProjectSettings>()->DefaultRootWidget
186 Возвращает FWidgetBlueprintOperationUtils::CreateWidgetBlueprint(InParent, Name, BlueprintType, CurrentParentClass, RootWidgetClass, CallingContext, /*bRegisterAndCompile=*/false)
```

<a id="sym-1111300"></a>

## UWidgetBlueprintFactory::FactoryCreateNew

Source/Editor/UMGEditor/Private/WidgetBlueprintFactory.cpp, строка 189 · function

```
UObject * UWidgetBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-1111301"></a>

## Private::SanitizeWidgetName

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 57 · function

```
FName Private::SanitizeWidgetName(const FString & NewName,const FName CurrentName)
```

AST · строки 57–72

```
59 Объявляет — FString GeneratedName = SlugStringForValidName(NewName);
63 Если (GeneratedName.IsEmpty())
65   Возвращает CurrentName
68 Объявляет — const FName GeneratedFName(*GeneratedName);
69 Вызывает check(GeneratedFName.IsValidXName(INVALID_OBJECTNAME_CHARACTERS))
71 Возвращает GeneratedFName
```

<a id="sym-1111302"></a>

## Private::GetWidgetBlueprintEditorIfOpen

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 74 · function

```
FWidgetBlueprintEditor * Private::GetWidgetBlueprintEditorIfOpen(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 74–78

```
76 Объявляет — constexpr bool bFocusIfOpen = false;
77 Возвращает static_cast<FWidgetBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(WidgetBlueprint, bFocusIfOpen))
```

<a id="sym-1111303"></a>

## Private::GetPreviewWidgetFromTemplate

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 80 · function

```
UWidget * Private::GetPreviewWidgetFromTemplate(FWidgetBlueprintEditor * BlueprintEditor,UWidget * TemplateWidget)
```

AST · строки 80–91

```
82 Если (TemplateWidget && BlueprintEditor)
84   Если (UUserWidget* PreviewRoot = BlueprintEditor->GetPreview())
86     Объявляет — UWidget* PreviewWidget = PreviewRoot->GetWidgetFromName(TemplateWidget->GetFName());
87     Возвращает PreviewWidget
90 Возвращает nullptr
```

<a id="sym-1111304"></a>

## Private::WalkImpl

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 93 · function

```
void Private::WalkImpl(const UWidget * Widget,const int32 Depth,const FName SlotName,const int32 MaxDepth,const TFunctionRef<void (const UWidget *,int32,FName)> & Visitor,TSet<const UWidget * > & Visited)
```

AST · строки 93–129

```
98 Если (!Widget || Visited.Contains(Widget))
99   Завершает вызов без значения
101 Вызывает Visited.Add(Widget)
103 Вызывает Visitor(Widget, Depth, SlotName)
105 Если (MaxDepth >= 0 && Depth >= MaxDepth)
106   Завершает вызов без значения
108 Если (const UPanelWidget* Panel = Cast<const UPanelWidget>(Widget))
110   Цикл — for (int32 i = 0; i < Panel->GetChildrenCount(); ++i)
112     Вызывает WalkImpl(Panel->GetChildAt(i), Depth + 1, NAME_None, MaxDepth, Visitor, Visited)
116 Если (const INamedSlotInterface* NamedSlot = Cast<const INamedSlotInterface>(Widget))
118   Объявляет — TArray<FName> SlotNames;
119   Вызывает NamedSlot->GetSlotNames(SlotNames)
121   Перебор — for (const FName& ChildSlotName : SlotNames)
123     Если (const UWidget* Content = NamedSlot->GetContentForSlot(ChildSlotName))
125       Вызывает WalkImpl(Content, Depth + 1, ChildSlotName, MaxDepth, Visitor, Visited)
```

<a id="sym-1111305"></a>

## Private::ComputeDepthImpl

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 131 · function

```
int32 Private::ComputeDepthImpl(const UWidget * Widget,TSet<const UWidget * > & Visited)
```

AST · строки 131–162

```
133 Если (!Widget || Visited.Contains(Widget))
134   Возвращает 0
136 Вызывает Visited.Add(Widget)
138 Объявляет — int32 MaxChild = -1;
139 Если (const UPanelWidget* Panel = Cast<const UPanelWidget>(Widget))
141   Цикл — for (int32 i = 0; i < Panel->GetChildrenCount(); ++i)
143     Записывает в MaxChild значение FMath::Max(MaxChild, ComputeDepthImpl(Panel->GetChildAt(i), Visited))
147 Если (const INamedSlotInterface* NamedSlot = Cast<const INamedSlotInterface>(Widget))
149   Объявляет — TArray<FName> SlotNames;
150   Вызывает NamedSlot->GetSlotNames(SlotNames)
152   Перебор — for (const FName& ChildSlotName : SlotNames)
154     Если (const UWidget* Content = NamedSlot->GetContentForSlot(ChildSlotName))
156       Записывает в MaxChild значение FMath::Max(MaxChild, ComputeDepthImpl(Content, Visited))
161 Возвращает MaxChild + 1
```

<a id="sym-1111306"></a>

## FWidgetBlueprintOperationUtils::DoesPropertyExistInClass

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 165 · function

```
bool FWidgetBlueprintOperationUtils::DoesPropertyExistInClass(UClass * Class,FProperty * Property,FText & OutError)
```

AST · строки 165–192

```
167 Если (!Class || !Property)
169   Записывает в OutError значение NSLOCTEXT("UMG", "PropertyExistCheck_InvalidArgs", "Cannot check property existence: missing class or property.")
170   Возвращает false
172 Объявляет — FProperty* FoundProperty = Class->FindPropertyByName(Property->GetFName());
173 Если (!FoundProperty)
175   Записывает в OutError значение FText::Format( NSLOCTEXT("UMG", "PropertyExistCheck_NameMissing", "Property '{0}' does not exist on class '{1}'."), FText::FromName(Property->GetFName()), FText::FromString(Class->GetName()))
179   Возвращает false
181 Если (!FoundProperty->SameType(Property))
183   Записывает в OutError значение FText::Format( NSLOCTEXT("UMG", "PropertyExistCheck_TypeMismatch", "Property '{0}' on class '{1}' has type '{2}' which is not compatible with the original type '{3}'."), FText::FromName(Property->GetFName()), FText::FromString(Class->GetName()), FText::FromString(FoundProperty->GetClass()->GetName()), FText::FromString(Property->GetClass()->GetName()))
189   Возвращает false
191 Возвращает true
```

<a id="sym-1111307"></a>

## FWidgetBlueprintOperationUtils::DoesFunctionExistInClass

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 194 · function

```
bool FWidgetBlueprintOperationUtils::DoesFunctionExistInClass(UClass * Class,UFunction * Function,FText & OutError)
```

AST · строки 194–220

```
196 Если (!Class || !Function)
198   Записывает в OutError значение NSLOCTEXT("UMG", "FunctionExistCheck_InvalidArgs", "Cannot check function existence: missing class or function.")
199   Возвращает false
201 Объявляет — UFunction* FoundFunction = Class->FindFunctionByName(Function->GetFName());
202 Если (!FoundFunction)
204   Записывает в OutError значение FText::Format( NSLOCTEXT("UMG", "FunctionExistCheck_NameMissing", "Function '{0}' does not exist on class '{1}'."), FText::FromName(Function->GetFName()), FText::FromString(Class->GetName()))
208   Возвращает false
210 Если (!FoundFunction->IsSignatureCompatibleWith(Function))
212   Записывает в OutError значение FText::Format( NSLOCTEXT("UMG", "FunctionExistCheck_SignatureMismatch", "Function '{0}' on class '{1}' has a signature incompatible with the original on class '{2}'."), FText::FromName(Function->GetFName()), FText::FromString(Class->GetName()), FText::FromString(Function->GetOuterUClass() ? Function->GetOuterUClass()->GetName() : FString(TEXT("?"))))
217   Возвращает false
219 Возвращает true
```

<a id="sym-1111308"></a>

## FWidgetBlueprintOperationUtils::CreateWidgetBlueprint

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 222 · function

```
UWidgetBlueprint * FWidgetBlueprintOperationUtils::CreateWidgetBlueprint(UObject * InParent,FName Name,EBlueprintType BlueprintType,TSubclassOf<UUserWidget> ParentClass,TSubclassOf<UWidget> RootWidgetClass,FName CallingContext,bool bRegisterAndCompile)
```

AST · строки 222–274

```
224 Если (!InParent || Name.IsNone() || !ParentClass)
226   Возвращает nullptr
229 Объявляет — UWidgetBlueprint* BP = Cast<UWidgetBlueprint>( FKismetEditorUtilities::CreateBlueprint( ParentClass, InParent, Name, BlueprintType, UWidgetBlueprint::StaticClass(), UWidgetBlueprintGeneratedClass::StaticClass(), CallingContext));
239 Если (!BP)
241   Возвращает nullptr
245 Если (BP->WidgetTree->RootWidget == nullptr)
247   Если (TSubclassOf<UPanelWidget> RootWidgetPanel = static_cast<UClass*>(RootWidgetClass))
249     Объявляет — UWidget* Root = BP->WidgetTree->ConstructWidget<UWidget>(RootWidgetPanel);
250     Записывает в BP->WidgetTree->RootWidget значение Root
251     Вызывает BP->OnVariableAdded(Root->GetFName())
255 Записывает в BP->bCanCallInitializedWithoutPlayerContext значение GetDefault<UUMGEditorProjectSettings>()->bCanCallInitializedWithoutPlayerContext
258 Объявляет — IUMGEditorModule::FWidgetBlueprintCreatedArgs Args;
259 Записывает в Args.ParentClass значение ParentClass
260 Записывает в Args.Blueprint значение BP
262 Объявляет — IUMGEditorModule& UMGEditor = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
263 Вызывает UMGEditor.OnWidgetBlueprintCreated().Broadcast(Args)
266 Если (bRegisterAndCompile)
268   Вызывает BP->MarkPackageDirty()
269   Вызывает FKismetEditorUtilities::CompileBlueprint(BP)
270   Вызывает FAssetRegistryModule::AssetCreated(BP)
273 Возвращает BP
```

<a id="sym-1111309"></a>

## FWidgetBlueprintOperationUtils::CanAddToParent

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 276 · function

```
bool FWidgetBlueprintOperationUtils::CanAddToParent(UWidgetBlueprint * WidgetBlueprint,UWidget * ParentWidget,FText & OutErrorMessage)
```

AST · строки 276–309

```
278 Объявляет — FWidgetBlueprintEditor* BlueprintEditor = Private::GetWidgetBlueprintEditorIfOpen(WidgetBlueprint);
279 Объявляет — UWidget* ParentPreviewWidget = Private::GetPreviewWidgetFromTemplate(BlueprintEditor, ParentWidget);
281 Если (ParentPreviewWidget && ParentPreviewWidget->IsLockedInDesigner())
283   Записывает в OutErrorMessage значение LOCTEXT("LockedWidget", "Widget is locked.")
284   Возвращает false
287 Если (ParentWidget)
289   Объявляет — UPanelWidget* NewParent = Cast<UPanelWidget>(ParentWidget);
290   Если (!NewParent)
292     Записывает в OutErrorMessage значение LOCTEXT("CantHaveChildren", "Widget can't have children.")
293     Возвращает false
296   Если (!NewParent->CanAddMoreChildren())
298     Записывает в OutErrorMessage значение LOCTEXT("NoAdditionalChildren", "Widget can't accept additional children.")
299     Возвращает false
302 Иначе
302   Если (WidgetBlueprint->WidgetTree->RootWidget != nullptr)
304     Записывает в OutErrorMessage значение LOCTEXT("CantHaveChildren", "Widget can't have children.")
305     Возвращает false
308 Возвращает true
```

<a id="sym-1111310"></a>

## FWidgetBlueprintOperationUtils::CreateWidgetFromAsset

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 311 · function

```
UWidget * FWidgetBlueprintOperationUtils::CreateWidgetFromAsset(UWidgetBlueprint * WidgetBlueprint,const FAssetData & AssetData,UWidgetTree * RootWidgetTree,FText & OutErrorMessage)
```

AST · строки 311–371

```
313 Если (!WidgetBlueprint)
315   Записывает в OutErrorMessage значение LOCTEXT("InvalidWidgetBlueprint", "Widget blueprint is invalid. Can't construct a widget without a widget blueprint")
316   Возвращает nullptr
319 Записывает в RootWidgetTree значение RootWidgetTree ? RootWidgetTree : WidgetBlueprint->WidgetTree.Get()
321 Если (!ensure(RootWidgetTree))
323   Записывает в OutErrorMessage значение LOCTEXT("InvalidWidgetTree", "Widget tree is invalid. Can't construct a widget without a widget tree")
324   Возвращает nullptr
327 Объявляет — UWidget* Widget = nullptr;
329 Объявляет — bool CodeClass = AssetData.AssetClassPath == FTopLevelAssetPath(TEXT("/Script/CoreUObject"), TEXT("Class"));
330 Объявляет — FString ClassName = CodeClass ? AssetData.GetObjectPathString() : AssetData.AssetClassPath.ToString();
331 Объявляет — UClass* AssetClass = FindObject<UClass>(nullptr, *ClassName);
333 Если (!AssetClass)
335   Вызывает ensure(false)
336   Записывает в OutErrorMessage значение LOCTEXT("InvalidWidgetClass", "Can't export a valid class from the asset. Widget won't be constructed")
337   Возвращает nullptr
340 Если (FWidgetTemplateBlueprintClass::Supports(AssetClass))
344   Объявляет — FString BlueprintPath = WidgetBlueprint->GetPathName();
345   Если (BlueprintPath != AssetData.GetSoftObjectPath().ToString())
347     Записывает в Widget значение FWidgetTemplateBlueprintClass(AssetData).Create(RootWidgetTree)
350 Иначе
350   Если (CodeClass && AssetClass && AssetClass->IsChildOf(UWidget::StaticClass()))
352     Записывает в Widget значение FWidgetTemplateClass(AssetClass).Create(RootWidgetTree)
354   Иначе
354     Если (FWidgetTemplateImageClass::Supports(AssetClass))
356       Записывает в Widget значение FWidgetTemplateImageClass(AssetData).Create(RootWidgetTree)
358     Иначе
360       Записывает в OutErrorMessage значение LOCTEXT("UnsupportedAssetClass", "Can't construct a widget using the passed class because it is unsupported.")
364 Если (Cast<UUserWidget>(Widget) && !WidgetBlueprint->IsWidgetFreeFromCircularReferences(Cast<UUserWidget>(Widget)))
366   Записывает в OutErrorMessage значение LOCTEXT("CircularDependencyWidget", "Circular dependency detected. Can't construct a widget in the widget blueprint")
367   Возвращает nullptr
370 Возвращает Widget
```

<a id="sym-1111311"></a>

## FWidgetBlueprintOperationUtils::AddWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 373 · function

```
bool FWidgetBlueprintOperationUtils::AddWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * NewWidget,UWidget * ParentWidget,int32 ChildIndex,FText & OutErrorMessage)
```

AST · строки 373–435

```
375 Если (!WidgetBlueprint)
377   Записывает в OutErrorMessage значение LOCTEXT("NoWidgetBlueprint", "Can't add widget without a valid WidgetBlueprint to add to.")
378   Возвращает false
381 Если (!NewWidget)
383   Записывает в OutErrorMessage значение LOCTEXT("NoWidget", "The widget instance to add is not valid.")
384   Возвращает false
387 Если (!CanAddToParent(WidgetBlueprint, ParentWidget, OutErrorMessage))
389   Вызывает RemoveTransientWidgetFromTree(WidgetBlueprint, NewWidget)
390   Возвращает false
394 Если (!ParentWidget && WidgetBlueprint->WidgetTree->RootWidget == nullptr)
397   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddWidgetFromTemplate", "Add Widget"));
399   Вызывает WidgetBlueprint->WidgetTree->SetFlags(RF_Transactional)
400   Вызывает WidgetBlueprint->WidgetTree->Modify()
401   Записывает в WidgetBlueprint->WidgetTree->RootWidget значение NewWidget
402   Вызывает WidgetBlueprint->OnVariableAdded(NewWidget->GetFName())
403   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
405   Возвращает true
408 Иначе
408   Если (UPanelWidget* Parent = Cast<UPanelWidget>(ParentWidget))
410     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddWidgetFromTemplate", "Add Widget"));
412     Вызывает WidgetBlueprint->WidgetTree->SetFlags(RF_Transactional)
413     Вызывает WidgetBlueprint->WidgetTree->Modify()
415     Вызывает Parent->SetFlags(RF_Transactional)
416     Вызывает Parent->Modify()
417     Объявляет — UPanelSlot* NewSlot = nullptr;
418     Если (ChildIndex > -1)
420       Записывает в NewSlot значение Parent->InsertChildAt(ChildIndex, NewWidget)
422     Иначе
424       Записывает в NewSlot значение Parent->AddChild(NewWidget)
426     Вызывает check(NewSlot)
428     Вызывает WidgetBlueprint->OnVariableAdded(NewWidget->GetFName())
430     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
431     Возвращает true
434 Возвращает false
```

<a id="sym-1111312"></a>

## FWidgetBlueprintOperationUtils::IsParentChildCycleFree

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 437 · function

```
bool FWidgetBlueprintOperationUtils::IsParentChildCycleFree(UWidgetBlueprint * WidgetBlueprint,UWidget * ChildWidget,UWidget * ParentWidget)
```

AST · строки 437–453

```
439 Если (!WidgetBlueprint || !ChildWidget || !ParentWidget)
441   Возвращает true
444 Объявляет — bool bFoundParentInChildSet = false;
445 Вызывает WidgetBlueprint->WidgetTree->ForWidgetAndChildren(ChildWidget, [&](UWidget* Widget) { if (ParentWidget == Widget) { bFoundParentInChildSet = true; } })
452 Возвращает !bFoundParentInChildSet
```

<a id="sym-1111313"></a>

## FWidgetBlueprintOperationUtils::IsParentChildCycleFree::__anonc15b8dd00102

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 445 · function

```
FWidgetBlueprintOperationUtils::IsParentChildCycleFree::__anonc15b8dd00102(UWidget* Widget)
```

Лямбда AST · строки 445–450

```
445 Захват лямбды — [&]
446 Если (ParentWidget == Widget)
448   Записывает в bFoundParentInChildSet значение true
```

<a id="sym-1111314"></a>

## FWidgetBlueprintOperationUtils::MoveWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 455 · function

```
bool FWidgetBlueprintOperationUtils::MoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,UPanelWidget * NewParent,int32 ChildIndex,FText & OutErrorMessage)
```

AST · строки 455–581

```
457 Если (!WidgetBlueprint || !Widget || !NewParent)
459   Записывает в OutErrorMessage значение LOCTEXT("CantMoveWidgetWithoutValidParameters", "A valid widget instance, parent instance, and widget blueprint is required to move a widget.")
460   Возвращает false
463 Если (!CanAddToParent(WidgetBlueprint, NewParent, OutErrorMessage))
465   Возвращает false
468 Если (!IsParentChildCycleFree(WidgetBlueprint, Widget, NewParent))
470   Записывает в OutErrorMessage значение LOCTEXT("CantMakeWidgetChildOfItsChildren", "Can't make widget a child of its children.")
471   Возвращает false
474 Вызывает NewParent->SetFlags(RF_Transactional)
475 Вызывает NewParent->Modify()
477 Вызывает Widget->SetFlags(RF_Transactional)
478 Вызывает Widget->Modify()
479 Если (ChildIndex > -1)
484   Объявляет — const bool bInsertInSameParent = Widget->GetParent() == NewParent;
485   Объявляет — const bool bNeedToDropIndex = NewParent->GetChildIndex(Widget) < ChildIndex;
487   Если (bInsertInSameParent && bNeedToDropIndex)
489     Записывает в ChildIndex значение ChildIndex - 1
494 Объявляет — UWidget* NamedSlotHostWidget = FWidgetBlueprintEditorUtils::FindNamedSlotHostWidgetForContent(Widget, WidgetBlueprint->WidgetTree);
495 Если (NamedSlotHostWidget != nullptr)
497   Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = TScriptInterface<INamedSlotInterface>(NamedSlotHostWidget))
499     Вызывает NamedSlotHostWidget->SetFlags(RF_Transactional)
500     Вызывает NamedSlotHostWidget->Modify()
501     Вызывает FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent(Widget, NamedSlotHost)
507 Иначе
507   Если (WidgetBlueprint->ParentClass && WidgetBlueprint->ParentClass != UUserWidget::StaticClass())
509     Объявляет — TArray<FName> SlotNames;
510     Вызывает WidgetBlueprint->WidgetTree->GetSlotNames(SlotNames)
511     Перебор — for (FName SlotName : SlotNames)
513       Если (UWidget* SlotContent = WidgetBlueprint->WidgetTree->GetContentForSlot(SlotName))
515         Если (SlotContent == Widget)
517           Вызывает WidgetBlueprint->WidgetTree->SetContentForSlot(SlotName, nullptr)
523 Объявляет — const FName OriginalWidgetName = Widget->GetFName();
524 Объявляет — UPanelWidget* OriginalParent = Widget->GetParent();
525 Объявляет — UWidgetBlueprint* OriginalBP = nullptr;
528 Если (OriginalParent != NewParent)
530   Вызывает NewParent->SetFlags(RF_Transactional)
531   Вызывает NewParent->Modify()
533   Вызывает WidgetBlueprint->WidgetTree->SetFlags(RF_Transactional)
534   Вызывает WidgetBlueprint->WidgetTree->Modify()
536   Объявляет — UWidgetTree* OriginalWidgetTree = Cast<UWidgetTree>(Widget->GetOuter());
538   Если (OriginalWidgetTree != nullptr && UWidgetTree::TryMoveWidgetToNewTree(Widget, WidgetBlueprint->WidgetTree))
540     Вызывает OriginalWidgetTree->SetFlags(RF_Transactional)
541     Вызывает OriginalWidgetTree->Modify()
543     Записывает в OriginalBP значение OriginalWidgetTree->GetTypedOuter<UWidgetBlueprint>()
547 Объявляет — TMap<FName, FString> ExportedSlotProperties;
548 Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(Widget->Slot, ExportedSlotProperties)
550 Вызывает Widget->RemoveFromParent()
552 Если (OriginalBP != nullptr && OriginalBP != WidgetBlueprint)
554   Вызывает OriginalBP->OnVariableRemoved(OriginalWidgetName)
555   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(OriginalBP)
558 Объявляет — UPanelSlot* NewSlot = nullptr;
559 Если (ChildIndex > -1)
561   Записывает в NewSlot значение NewParent->InsertChildAt(ChildIndex, Widget)
562   Записывает в ChildIndex значение ChildIndex + 1
564 Иначе
566   Записывает в NewSlot значение NewParent->AddChild(Widget)
568 Вызывает check(NewSlot)
570 Если (OriginalBP != nullptr && OriginalBP != WidgetBlueprint)
572   Вызывает WidgetBlueprint->OnVariableAdded(Widget->GetFName())
576 Вызывает FWidgetBlueprintEditorUtils::ImportPropertiesFromText(NewSlot, ExportedSlotProperties)
578 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
580 Возвращает true
```

<a id="sym-1111315"></a>

## FWidgetBlueprintOperationUtils::RemoveWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 583 · function

```
bool FWidgetBlueprintOperationUtils::RemoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,FText & OutErrorMessage)
```

AST · строки 583–606

```
585 Если (!WidgetBlueprint || !Widget)
587   Записывает в OutErrorMessage значение LOCTEXT("CantRemoveWidgetWithoutValidParameters", "A valid widget instance and widget blueprint is required to remove a widget.")
588   Возвращает false
591 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
592 Если (!ensure(WidgetTree))
594   Записывает в OutErrorMessage значение LOCTEXT("CantRemoveWidgetWithInvalidWidgetTree", "Widget tree is invalid. Can't remove a widget without a widget tree")
595   Возвращает false
598 Если (!WidgetTree->FindWidget(Widget->GetFName()) && Widget->GetOuter() != WidgetTree)
600   Записывает в OutErrorMessage значение LOCTEXT("CantRemoveWidgetNotInBlueprint", "Widget not found in blueprint")
601   Возвращает false
604 Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(WidgetBlueprint, { Widget }, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::DeleteSilently)
605 Возвращает true
```

<a id="sym-1111316"></a>

## FWidgetBlueprintOperationUtils::RenameWidget

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 608 · function

```
bool FWidgetBlueprintOperationUtils::RenameWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,const FString & NewDisplayName)
```

AST · строки 608–785

```
610 Если (!WidgetBlueprint || !Widget)
612   Возвращает false
615 Объявляет — const FName OldObjectName = Widget->GetFName();
617 Объявляет — bool bRenamed = false;
619 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = MakeShareable(new FKismetNameValidator(WidgetBlueprint, OldObjectName));
621 Объявляет — const FName NewFName = Private::SanitizeWidgetName(NewDisplayName, Widget->GetFName());
623 Объявляет — bool bBindWidget = false;
624 Если (UClass* ParentClass = WidgetBlueprint->ParentClass)
626   Объявляет — FObjectPropertyBase* ExistingProperty = CastField<FObjectPropertyBase>(ParentClass->FindPropertyByName(NewFName));
627   Записывает в bBindWidget значение ExistingProperty && FWidgetBlueprintEditorUtils::IsBindWidgetProperty(ExistingProperty) && Widget->IsA(ExistingProperty->PropertyClass)
631 Объявляет — const bool bUniqueNameForTemplate = (EValidatorResult::Ok == NameValidator->IsValid(NewFName) || bBindWidget);
632 Если (bUniqueNameForTemplate)
635   Объявляет — const FString NewNameStr = NewFName.ToString();
636   Объявляет — const FString OldNameStr = OldObjectName.ToString();
638   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameWidget", "Rename Widget"));
641   Вызывает WidgetBlueprint->Modify()
642   Вызывает Widget->Modify()
644   Вызывает WidgetBlueprint->OnVariableRenamed(OldObjectName, NewFName)
646   Объявляет — FWidgetBlueprintEditor* BlueprintEditor = Private::GetWidgetBlueprintEditorIfOpen(WidgetBlueprint);
648   Если (BlueprintEditor)
651     Объявляет — UWidget* WidgetPreview = BlueprintEditor->GetReferenceFromTemplate(Widget).GetPreview();
652     Если (WidgetPreview)
654       Вызывает WidgetPreview->SetDisplayLabel(NewDisplayName)
655       Вызывает WidgetPreview->Rename(*NewNameStr)
658     Если (!WidgetPreview || WidgetPreview != Widget)
661       Вызывает Widget->SetDisplayLabel(NewDisplayName)
662       Вызывает Widget->Rename(*NewNameStr)
665   Иначе
667     Вызывает Widget->SetDisplayLabel(NewDisplayName)
668     Вызывает Widget->Rename(*NewNameStr)
670   Ветка препроцессора — #if UE_HAS_WIDGET_GENERATED_BY_CLASS
673     Если (Widget->bIsVariable)
675       Объявляет — TArray<UEdGraph*> AllGraphs;
676       Вызывает WidgetBlueprint->GetAllGraphs(AllGraphs)
678       Перебор — for (const UEdGraph* CurrentGraph : AllGraphs)
680         Объявляет — TArray<UK2Node_Variable*> GraphNodes;
681         Вызывает CurrentGraph->GetNodesOfClass(GraphNodes)
683         Перебор — for (UK2Node_Variable* CurrentNode : GraphNodes)
685           Объявляет — UClass* SelfClass = WidgetBlueprint->GeneratedClass;
686           Объявляет — UClass* VariableParent = CurrentNode->VariableReference.GetMemberParentClass(SelfClass);
688           Если (SelfClass == VariableParent)
692             Если (NewFName == CurrentNode->GetVarName())
694               Объявляет — UEdGraphPin* ValuePin = CurrentNode->GetValuePin();
695               Вызывает ValuePin->Modify()
696               Вызывает CurrentNode->Modify()
699               Объявляет — UEdGraphPin* NewPin = CurrentNode->CreatePin( ValuePin->Direction, ValuePin->PinType.PinCategory, ValuePin->PinType.PinSubCategory, Widget->WidgetGeneratedByClass.Get(), // This generated object is what needs to patched up NewFName );
707               Записывает в ValuePin->bOrphanedPin значение true
716   Вызывает FWidgetBlueprintEditorUtils::ReplaceDesiredFocus(WidgetBlueprint, OldObjectName, NewFName)
719   Перебор — for (FDelegateEditorBinding& Binding : WidgetBlueprint->Bindings)
721     Если (Binding.ObjectName == OldNameStr)
723       Записывает в Binding.ObjectName значение NewNameStr
728   Перебор — for (UWidgetAnimation* WidgetAnimation : WidgetBlueprint->Animations)
730     Перебор — for (FWidgetAnimationBinding& AnimBinding : WidgetAnimation->AnimationBindings)
732       Если (AnimBinding.WidgetName == OldObjectName)
734         Записывает в AnimBinding.WidgetName значение NewFName
736         Вызывает WidgetAnimation->MovieScene->Modify()
738         Если (AnimBinding.SlotWidgetName == NAME_None)
740           Объявляет — FMovieScenePossessable* Possessable = WidgetAnimation->MovieScene->FindPossessable(AnimBinding.AnimationGuid);
741           Если (Possessable)
743             Вызывает Possessable->SetName(NewFName.ToString())
746         Иначе
748           Выходит из ближайшего цикла или switch — break;
755   Вызывает WidgetBlueprint->WidgetTree->ForEachWidget([OldObjectName, NewFName](UWidget* Widget) { if (Widget->Navigation) { Widget->Navigation->SetFlags(RF_Transactional); Widget->Navigation->Modify(); Widget->Navigation->TryToRenameBinding(OldObjectName, NewFName); } })
765   Вызывает FUIComponentUtils::OnWidgetRenamed(BlueprintEditor, WidgetBlueprint, OldObjectName, NewFName)
768   Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(WidgetBlueprint, NewFName)
771   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
775   Вызывает FBlueprintEditorUtils::ReplaceVariableReferences(WidgetBlueprint, OldObjectName, NewFName)
779   Вызывает FUIComponentUtils::ReplaceComponentVariableReferences(WidgetBlueprint, OldObjectName, NewFName)
781   Записывает в bRenamed значение true
784 Возвращает bRenamed
```

<a id="sym-1111317"></a>

## FWidgetBlueprintOperationUtils::RenameWidget::__anonc15b8dd00202

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 755 · function

```
FWidgetBlueprintOperationUtils::RenameWidget::__anonc15b8dd00202(UWidget* Widget)
```

Лямбда AST · строки 755–762

```
755 Захват лямбды — [OldObjectName, NewFName]
756 Если (Widget->Navigation)
758   Вызывает Widget->Navigation->SetFlags(RF_Transactional)
759   Вызывает Widget->Navigation->Modify()
760   Вызывает Widget->Navigation->TryToRenameBinding(OldObjectName, NewFName)
```

<a id="sym-1111318"></a>

## FWidgetBlueprintOperationUtils::ToggleWidgetAsVariable

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 787 · function

```
void FWidgetBlueprintOperationUtils::ToggleWidgetAsVariable(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,bool bIsVariable,bool bMarkBlueprintModified)
```

AST · строки 787–806

```
789 Если (!WidgetBlueprint || !Widget)
791   Завершает вызов без значения
794 Если (Widget->bIsVariable == bIsVariable)
796   Завершает вызов без значения
799 Вызывает WidgetBlueprint->Modify()
800 Записывает в Widget->bIsVariable значение bIsVariable
802 Если (bMarkBlueprintModified)
804   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
```

<a id="sym-1111319"></a>

## FWidgetBlueprintOperationUtils::BindToEventProperty

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 808 · function

```
bool FWidgetBlueprintOperationUtils::BindToEventProperty(UWidgetBlueprint * WidgetBlueprint,FName EventName,FName PropertyName,UClass * PropertyClass,bool bShouldJumpToNode,FText & OutErrorMessage)
```

AST · строки 808–862

```
810 Если (!WidgetBlueprint)
812   Записывает в OutErrorMessage значение LOCTEXT("BindToEventProperty_NullBlueprint", "BindToEventProperty: WidgetBlueprint is required.")
813   Возвращает false
816 Если (EventName.IsNone() || PropertyName.IsNone())
818   Записывает в OutErrorMessage значение LOCTEXT("BindToEventProperty_MissingNames", "BindToEventProperty: EventName and PropertyName are required.")
819   Возвращает false
822 Если (!PropertyClass)
824   Записывает в OutErrorMessage значение LOCTEXT("BindToEventProperty_NullPropertyClass", "BindToEventProperty: a valid PropertyClass for the widget is required.")
825   Возвращает false
828 Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>(WidgetBlueprint->SkeletonGeneratedClass, PropertyName);
829 Если (!VariableProperty)
831   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("BindToEventProperty_VariableNotFound", "BindToEventProperty: Failed to find widget variable named '{0}' in widget blueprint '{1}'."), FText::FromName(PropertyName), FText::FromString(WidgetBlueprint->GetName()))
834   Возвращает false
837 Если (const UK2Node_ComponentBoundEvent* ExistingNode = FKismetEditorUtilities::FindBoundEventForComponent(WidgetBlueprint, EventName, VariableProperty->GetFName()))
839   Если (bShouldJumpToNode)
841     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingNode)
842     Возвращает false
845   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("BindToEventProperty_AlreadyBound", "BindToEventProperty: The event '{0}' is already bound on widget '{1}' in widget blueprint '{2}'."), FText::FromName(EventName), FText::FromName(PropertyName), FText::FromString(WidgetBlueprint->GetName()))
848   Возвращает false
851 Объявляет — FMulticastDelegateProperty* DelegateProperty = FindFProperty<FMulticastDelegateProperty>(PropertyClass, EventName);
852 Если (!DelegateProperty)
854   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("BindToEventProperty_DelegateNotFound", "BindToEventProperty: An event named '{0}' must exist on widget '{1}' in widget blueprint '{2}'."), FText::FromName(EventName), FText::FromName(PropertyName), FText::FromString(WidgetBlueprint->GetName()))
857   Возвращает false
860 Вызывает FKismetEditorUtilities::CreateNewBoundEventForClass(PropertyClass, EventName, WidgetBlueprint, VariableProperty, bShouldJumpToNode)
861 Возвращает true
```

<a id="sym-1111320"></a>

## FWidgetBlueprintOperationUtils::FixupWidgetBlueprintReferences

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 864 · function

```
void FWidgetBlueprintOperationUtils::FixupWidgetBlueprintReferences(UWidgetBlueprint * WidgetBlueprint,UClass * OldClass,UClass * NewWidgetClass,FName VariableName)
```

AST · строки 864–1070

```
866 Если (OldClass != NewWidgetClass)
868   Объявляет — TArray<UEdGraph*> AllGraphs;
869   Вызывает WidgetBlueprint->GetAllGraphs(AllGraphs)
874   Объявляет — TArray<UEdGraphPin*> Worklist;
876   Перебор — for (UEdGraph* Graph : AllGraphs)
878     Перебор — for (UEdGraphNode* Node : Graph->Nodes)
880       Если (UK2Node_VariableGet* VarGet = Cast<UK2Node_VariableGet>(Node))
882         Если (VarGet->VariableReference.IsSelfContext() && VarGet->GetVarName() == VariableName)
884           Если (UEdGraphPin* ValuePin = VarGet->GetValuePin())
886             Вызывает Worklist.Append(ValuePin->LinkedTo)
893   Объявляет — FText MissingReason;
894   Объявляет — TSet<UEdGraphNode*> VisitedNodes;
896   Цикл — for (int32 WorkIdx = 0; WorkIdx < Worklist.Num(); ++WorkIdx)
898     Объявляет — UEdGraphNode* Node = Worklist[WorkIdx]->GetOwningNode();
900     Объявляет — bool bAlreadyVisited = false;
901     Вызывает VisitedNodes.Add(Node, &bAlreadyVisited)
902     Если (bAlreadyVisited)
904       Переходит к следующей итерации — continue;
907     Если (UK2Node_Knot* Knot = Cast<UK2Node_Knot>(Node))
910       Если (Knot->GetOutputPin())
912         Вызывает Worklist.Append(Knot->GetOutputPin()->LinkedTo)
915     Иначе
915       Если (UK2Node_DynamicCast* CastNode = Cast<UK2Node_DynamicCast>(Node))
917         Если (CastNode->TargetType == OldClass)
919           Записывает в CastNode->TargetType значение NewWidgetClass
922         Если (UEdGraphPin* CastResult = CastNode->GetCastResultPin())
924           Вызывает Worklist.Append(CastResult->LinkedTo)
927       Иначе
927         Если (UK2Node_GetArrayItem* GetItem = Cast<UK2Node_GetArrayItem>(Node))
930           Если (UEdGraphPin* ResultPin = GetItem->GetResultPin())
932             Вызывает Worklist.Append(ResultPin->LinkedTo)
935         Иначе
935           Если (UK2Node_Select* SelectNode = Cast<UK2Node_Select>(Node))
938             Если (UEdGraphPin* ReturnPin = SelectNode->GetReturnValuePin())
940               Вызывает Worklist.Append(ReturnPin->LinkedTo)
943           Иначе
943             Если (Cast<UK2Node_StructMemberGet>(Node) != nullptr)
945               Перебор — for (UEdGraphPin* Pin : Node->Pins)
947                 Если (Pin->Direction == EGPD_Output && Pin->PinType.PinSubCategoryObject.Get() == OldClass)
949                   Вызывает Worklist.Append(Pin->LinkedTo)
953             Иначе
953               Если (UK2Node_CallFunction* CallNode = Cast<UK2Node_CallFunction>(Node))
955                 Если (CallNode->FunctionReference.GetMemberParentClass() == OldClass)
957                   Если (DoesFunctionExistInClass(NewWidgetClass, CallNode->GetTargetFunction(), MissingReason))
959                     Вызывает CallNode->FunctionReference.SetExternalMember(CallNode->FunctionReference.GetMemberName(), NewWidgetClass)
961                   Иначе
963                     Вызывает UE_LOG(LogUMGEditor, Warning, TEXT("Invalid Widget Blueprint Reference: Function '%s' on node '%s' has no compatible counterpart on class '%s': %s"), *CallNode->FunctionReference.GetMemberName().ToString(), *CallNode->GetNodeTitle(ENodeTitleType::ListView).ToString(), *NewWidgetClass->GetName(), *MissingReason.ToString())
969                   Записывает в MissingReason значение FText::GetEmpty()
972               Иначе
972                 Если (UK2Node_BaseMCDelegate* DelegateNode = Cast<UK2Node_BaseMCDelegate>(Node))
975                   Если (DelegateNode->DelegateReference.GetMemberParentClass() == OldClass)
979                     Если (DoesPropertyExistInClass(NewWidgetClass, DelegateNode->GetProperty(), MissingReason))
981                       Вызывает DelegateNode->DelegateReference.SetExternalMember(DelegateNode->DelegateReference.GetMemberName(), NewWidgetClass)
983                     Иначе
985                       Вызывает UE_LOG(LogUMGEditor, Warning, TEXT("Invalid Widget Blueprint Reference: Delegate '%s' on node '%s' has no compatible counterpart on class '%s': %s"), *DelegateNode->DelegateReference.GetMemberName().ToString(), *DelegateNode->GetNodeTitle(ENodeTitleType::ListView).ToString(), *NewWidgetClass->GetName(), *MissingReason.ToString())
991                     Записывает в MissingReason значение FText::GetEmpty()
994                 Иначе
994                   Если (UK2Node_Variable* VarNode = Cast<UK2Node_Variable>(Node))
996                     Если (!VarNode->VariableReference.IsSelfContext() && !VarNode->VariableReference.IsLocalScope() && VarNode->VariableReference.GetMemberParentClass() == OldClass)
1000                       Если (DoesPropertyExistInClass(NewWidgetClass, VarNode->GetPropertyForVariable(), MissingReason))
1002                         Вызывает VarNode->VariableReference.SetExternalMember(VarNode->VariableReference.GetMemberName(), NewWidgetClass)
1004                       Иначе
1006                         Вызывает UE_LOG(LogUMGEditor, Warning, TEXT("Invalid Widget Blueprint Reference: Property '%s' on node '%s' has no compatible counterpart on class '%s': %s"), *VarNode->VariableReference.GetMemberName().ToString(), *VarNode->GetNodeTitle(ENodeTitleType::ListView).ToString(), *NewWidgetClass->GetName(), *MissingReason.ToString())
1012                       Записывает в MissingReason значение FText::GetEmpty()
1019   Перебор — for (UEdGraph* Graph : AllGraphs)
1021     Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1023       Если (UK2Node_ComponentBoundEvent* EventNode = Cast<UK2Node_ComponentBoundEvent>(Node))
1025         Если (EventNode->ComponentPropertyName == VariableName && OldClass->IsChildOf(EventNode->DelegateOwnerClass))
1027           Если (DoesPropertyExistInClass(NewWidgetClass, EventNode->GetTargetDelegateProperty(), MissingReason))
1029             Записывает в EventNode->DelegateOwnerClass значение NewWidgetClass
1031           Иначе
1033             Вызывает UE_LOG(LogUMGEditor, Warning, TEXT("Invalid Widget Blueprint Reference: Bound-event delegate '%s' on node '%s' has no compatible counterpart on class '%s': %s"), *EventNode->DelegatePropertyName.ToString(), *EventNode->GetNodeTitle(ENodeTitleType::ListView).ToString(), *NewWidgetClass->GetName(), *MissingReason.ToString())
1040             Записывает в EventNode->ComponentPropertyName значение FName()
1042           Записывает в MissingReason значение FText::GetEmpty()
1045       Иначе
1045         Если (UK2Node_CallFunctionOnMember* MemberCallNode = Cast<UK2Node_CallFunctionOnMember>(Node))
1047           Если (MemberCallNode->MemberVariableToCallOn.GetMemberName() == VariableName && MemberCallNode->FunctionReference.GetMemberParentClass() == OldClass)
1050             Если (DoesFunctionExistInClass(NewWidgetClass, MemberCallNode->GetTargetFunction(), MissingReason))
1052               Вызывает MemberCallNode->FunctionReference.SetExternalMember(MemberCallNode->FunctionReference.GetMemberName(), NewWidgetClass)
1054             Иначе
1056               Вызывает UE_LOG(LogUMGEditor, Warning, TEXT("Invalid Widget Blueprint Reference: Function '%s' on node '%s' has no compatible counterpart on class '%s': %s"), *MemberCallNode->FunctionReference.GetMemberName().ToString(), *MemberCallNode->GetNodeTitle(ENodeTitleType::ListView).ToString(), *NewWidgetClass->GetName(), *MissingReason.ToString())
1062             Записывает в MissingReason значение FText::GetEmpty()
1069 Вызывает FBlueprintEditorUtils::RefreshAllNodes(WidgetBlueprint)
```

<a id="sym-1111321"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetsWithTemplateClass

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1072 · function

```
bool FWidgetBlueprintOperationUtils::ReplaceWidgetsWithTemplateClass(UWidgetBlueprint * BP,TSet<UWidget * > Widgets,TSharedPtr<FWidgetTemplateClass> TemplateClass,FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod NewWidgetNamingMethod)
```

AST · строки 1072–1222

```
1074 Объявляет — TMap<FName, FName> ReplacedWidgetMap;
1076 Объявляет — bool bReplacedAll = true;
1077 Перебор — for (UWidget* Item : Widgets)
1079   Вызывает BP->WidgetTree->SetFlags(RF_Transactional)
1080   Вызывает BP->WidgetTree->Modify()
1082   Объявляет — UWidget* WidgetToReplace = Item;
1085   Если (UPanelWidget* ExistingPanel = Cast<UPanelWidget>(WidgetToReplace))
1087     Если (ExistingPanel->GetChildrenCount() > 0 && !TemplateClass->GetWidgetClass()->IsChildOf(UPanelWidget::StaticClass()))
1089       Записывает в bReplacedAll значение false
1090       Переходит к следующей итерации — continue;
1094   Объявляет — UWidget* NewReplacementWidget = TemplateClass->Create(BP->WidgetTree);
1096   Объявляет — TMap<FName, FString> ExportedProperties;
1097   Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(WidgetToReplace, ExportedProperties)
1098   Вызывает FWidgetBlueprintEditorUtils::ImportPropertiesFromText(NewReplacementWidget, ExportedProperties)
1100   Вызывает WidgetToReplace->SetFlags(RF_Transactional)
1101   Вызывает WidgetToReplace->Modify()
1103   Объявляет — const FName OriginalWidgetName = WidgetToReplace->GetFName();
1106   Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(WidgetToReplace, BP->WidgetTree))
1108     Объявляет — const bool bDidReplace = FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent(WidgetToReplace, NamedSlotHost, NewReplacementWidget);
1109     Если (!bDidReplace)
1111       Записывает в bReplacedAll значение false
1112       Переходит к следующей итерации — continue;
1115   Иначе
1115     Если (UPanelWidget* CurrentParent = WidgetToReplace->GetParent())
1117       Вызывает CurrentParent->SetFlags(RF_Transactional)
1118       Вызывает CurrentParent->Modify()
1119       Объявляет — const bool bDidReplace = CurrentParent->ReplaceChild(WidgetToReplace, NewReplacementWidget);
1120       Если (!bDidReplace)
1122         Записывает в bReplacedAll значение false
1123         Переходит к следующей итерации — continue;
1126     Иначе
1126       Если (WidgetToReplace == BP->WidgetTree->RootWidget)
1128         Записывает в BP->WidgetTree->RootWidget значение NewReplacementWidget
1130       Иначе
1132         Записывает в bReplacedAll значение false
1133         Переходит к следующей итерации — continue;
1136   Вызывает NewReplacementWidget->SetFlags(RF_Transactional)
1137   Вызывает NewReplacementWidget->Modify()
1139   Если (UPanelWidget* ExistingPanel = Cast<UPanelWidget>(WidgetToReplace))
1141     Если (UPanelWidget* NewReplacementPanelWidget = Cast<UPanelWidget>(NewReplacementWidget))
1143       Цикл с условием — while (ExistingPanel->GetChildrenCount() > 0)
1145         Объявляет — UWidget* Widget = ExistingPanel->GetChildAt(0);
1146         Вызывает Widget->SetFlags(RF_Transactional)
1147         Вызывает Widget->Modify()
1152         Объявляет — TMap<FName, FString> ExportedSlotProperties;
1153         Если (Widget->Slot)
1155           Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(Widget->Slot, ExportedSlotProperties)
1158         Объявляет — UPanelSlot* NewSlot = NewReplacementPanelWidget->AddChild(Widget);
1159         Если (NewSlot && ExportedSlotProperties.Num() > 0)
1161           Вызывает FWidgetBlueprintEditorUtils::ImportPropertiesFromText(NewSlot, ExportedSlotProperties)
1168   Объявляет — const bool bReplacingDesiredFocus = FWidgetBlueprintEditorUtils::IsDesiredFocusWidget(BP, WidgetToReplace);
1170   Объявляет — FString ReplaceName = WidgetToReplace->GetName();
1171   Объявляет — const bool bCanKeepName = (NewWidgetNamingMethod == FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod::MaintainNameAndReferencesForUnmatchingClass) || (!WidgetToReplace->IsGeneratedName() && NewWidgetNamingMethod == FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod::MaintainNameAndReferences && ((WidgetToReplace->IsA<UPanelWidget>() && NewReplacementWidget->IsA<UPanelWidget>()) || WidgetToReplace->IsA(NewReplacementWidget->GetClass()) || NewReplacementWidget->IsA(WidgetToReplace->GetClass())));
1178   Объявляет — FName TrashName = MakeUniqueObjectName(GetTransientPackage(), WidgetToReplace->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *WidgetToReplace->GetName()));
1179   Вызывает WidgetToReplace->Rename(*TrashName.ToString(), GetTransientPackage())
1182   Если (NewWidgetNamingMethod == FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod::MaintainNameAndReferences || NewWidgetNamingMethod == FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod::MaintainNameAndReferencesForUnmatchingClass)
1184     Если (bCanKeepName)
1186       Записывает в ReplaceName значение FWidgetBlueprintEditorUtils::FindNextValidName(BP->WidgetTree, ReplaceName)
1187       Вызывает NewReplacementWidget->Rename(*ReplaceName, BP->WidgetTree)
1191     Если (OriginalWidgetName != NewReplacementWidget->GetFName())
1193       Вызывает BP->OnVariableRenamed(OriginalWidgetName, NewReplacementWidget->GetFName())
1197     Вызывает ReplacedWidgetMap.Add(OriginalWidgetName, NewReplacementWidget->GetFName())
1199   Иначе
1199     Если (NewReplacementWidget->GetFName() != OriginalWidgetName)
1201       Вызывает BP->OnVariableRemoved(OriginalWidgetName)
1202       Вызывает BP->OnVariableAdded(NewReplacementWidget->GetFName())
1206   Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(BP, { Item }, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::DeleteSilently)
1208   Если (bReplacingDesiredFocus)
1210     Вызывает FWidgetBlueprintEditorUtils::SetDesiredFocus(BP, NewReplacementWidget->GetFName())
1214 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
1216 Перебор — for (const TPair<FName, FName>& RenamedWidgets : ReplacedWidgetMap)
1218   Вызывает FBlueprintEditorUtils::ReplaceVariableReferences(BP, RenamedWidgets.Key, RenamedWidgets.Value)
1221 Возвращает bReplacedAll
```

<a id="sym-1111322"></a>

## FWidgetBlueprintOperationUtils::VerifyWidgetRename

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1224 · function

```
bool FWidgetBlueprintOperationUtils::VerifyWidgetRename(UWidgetBlueprint * WidgetBlueprint,UWidget * TemplateWidget,const FText & NewName,FText & OutErrorMessage)
```

AST · строки 1224–1323

```
1226 Если (NewName.IsEmptyOrWhitespace())
1228   Записывает в OutErrorMessage значение LOCTEXT("EmptyWidgetName", "Empty Widget Name")
1229   Возвращает false
1232 Объявляет — const FString& NewNameString = NewName.ToString();
1234 Если (NewNameString.Len() >= NAME_SIZE)
1236   Записывает в OutErrorMessage значение LOCTEXT("WidgetNameTooLong", "Widget Name is Too Long")
1237   Возвращает false
1240 Если (!TemplateWidget)
1244   Возвращает false
1248 Объявляет — const FName NewNameSlug = Private::SanitizeWidgetName(NewNameString, TemplateWidget->GetFName());
1250 Объявляет — UWidget* ExistingTemplate = WidgetBlueprint->WidgetTree->FindWidget(NewNameSlug);
1252 Объявляет — bool bIsSameWidget = false;
1253 Если (ExistingTemplate != nullptr)
1255   Если (TemplateWidget != ExistingTemplate)
1257     Записывает в OutErrorMessage значение LOCTEXT("ExistingWidgetName", "Existing Widget Name")
1258     Возвращает false
1260   Иначе
1262     Записывает в bIsSameWidget значение true
1265 Иначе
1267   Объявляет — FWidgetBlueprintEditor* BlueprintEditor = Private::GetWidgetBlueprintEditorIfOpen(WidgetBlueprint);
1268   Объявляет — UWidget* PreviewWidget = Private::GetPreviewWidgetFromTemplate(BlueprintEditor, TemplateWidget);
1271   Если (PreviewWidget)
1274     Если (!PreviewWidget->Rename(*NewNameSlug.ToString(), nullptr, REN_Test))
1276       Записывает в OutErrorMessage значение LOCTEXT("ExistingObjectName", "Existing Object Name")
1277       Возвращает false
1280   Объявляет — UWidget* RenamedTemplateWidget = TemplateWidget;
1282   Если (!RenamedTemplateWidget->Rename(*NewNameSlug.ToString(), nullptr, REN_Test))
1284     Записывает в OutErrorMessage значение LOCTEXT("ExistingObjectName", "Existing Object Name")
1285     Возвращает false
1289 Объявляет — UClass* ParentClass = WidgetBlueprint->ParentClass;
1290 Если (ParentClass)
1292   Объявляет — FObjectPropertyBase* Property = CastField<FObjectPropertyBase>(ParentClass->FindPropertyByName(NewNameSlug));
1293   Если (Property && FWidgetBlueprintEditorUtils::IsBindWidgetProperty(Property))
1295     Если (!TemplateWidget->IsA(Property->PropertyClass))
1297       Записывает в OutErrorMessage значение FText::Format(LOCTEXT("WidgetBindingOfWrongType", "Widget Binding is not type {0}"), Property->PropertyClass->GetDisplayNameText())
1298       Возвращает false
1300     Возвращает true
1304 Объявляет — FKismetNameValidator Validator(WidgetBlueprint);
1307 Объявляет — EValidatorResult ValidatorResult = Validator.IsValid(NewNameSlug);
1309 Если (ValidatorResult != EValidatorResult::Ok)
1311   Если (bIsSameWidget && (ValidatorResult == EValidatorResult::AlreadyInUse || ValidatorResult == EValidatorResult::ExistingName))
1315   Иначе
1317     Записывает в OutErrorMessage значение INameValidatorInterface::GetErrorText(NewNameString, ValidatorResult)
1318     Возвращает false
1322 Возвращает true
```

<a id="sym-1111323"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetWithTemplate

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1325 · function

```
bool FWidgetBlueprintOperationUtils::ReplaceWidgetWithTemplate(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,TSubclassOf<UWidget> TemplateClass,FText & OutErrorMessage)
```

AST · строки 1325–1389

```
1327 Если (!WidgetBlueprint || !WidgetToReplace || !TemplateClass)
1329   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithTemplate_InvalidParams", "WidgetBlueprint, WidgetToReplace, and TemplateClass must all be valid.")
1330   Возвращает false
1333 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
1334 Если (!WidgetTree || WidgetTree->FindWidget(WidgetToReplace->GetFName()) != WidgetToReplace)
1336   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithTemplate_NotInTree", "Widget to replace is not in the blueprint's widget tree.")
1337   Возвращает false
1341 Объявляет — UUserWidget* TemplateCDO = Cast<UUserWidget>(TemplateClass->GetDefaultObject());
1342 Если (TemplateCDO && !WidgetBlueprint->IsWidgetFreeFromCircularReferences(TemplateCDO))
1344   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithTemplate_CircularRef", "Template blueprint would create a circular reference.")
1345   Возвращает false
1348 Объявляет — UClass* OldClass = WidgetToReplace->GetClass();
1349 Объявляет — const FName OriginalName = WidgetToReplace->GetFName();
1356 Если (UClass* ParentClass = WidgetBlueprint->ParentClass)
1358   Если (FObjectPropertyBase* BindProperty = CastField<FObjectPropertyBase>(ParentClass->FindPropertyByName(OriginalName)))
1360     Если (FWidgetBlueprintEditorUtils::IsBindWidgetProperty(BindProperty) && BindProperty->PropertyClass && !TemplateClass->IsChildOf(BindProperty->PropertyClass))
1364       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("ReplaceWidgetWithTemplate_BindWidgetMismatch", "Cannot replace widget '{0}': it is bound to a BindWidget property declared as '{1}', and the new class '{2}' is not a subclass of that type."), FText::FromName(OriginalName), FText::FromString(BindProperty->PropertyClass->GetName()), FText::FromString(TemplateClass->GetName()))
1370       Возвращает false
1375 Объявляет — const bool bCanWidgetHaveBlueprintReferences = WidgetToReplace->bIsVariable;
1376 Объявляет — TSharedPtr<FWidgetTemplateClass> Template = MakeShared<FWidgetTemplateClass>(TemplateClass);
1378 Если (!ReplaceWidgetsWithTemplateClass(WidgetBlueprint, { WidgetToReplace }, Template, FWidgetBlueprintEditorUtils::EReplaceWidgetNamingMethod::MaintainNameAndReferencesForUnmatchingClass))
1380   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithTemplate_InnerFailed", "Replacement could not be performed (the widget could not be re-parented in the tree).")
1381   Возвращает false
1384 Если (bCanWidgetHaveBlueprintReferences)
1386   Вызывает FixupWidgetBlueprintReferences(WidgetBlueprint, OldClass, TemplateClass, OriginalName)
1388 Возвращает true
```

<a id="sym-1111324"></a>

## FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1391 · function

```
void FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget)
```

AST · строки 1391–1401

```
1393 Вызывает WidgetBlueprint->WidgetTree->SetFlags(RF_Transactional)
1394 Вызывает WidgetBlueprint->WidgetTree->Modify()
1395 Вызывает WidgetBlueprint->WidgetTree->RemoveWidget(Widget)
1396 Если (Widget->GetOutermost() != GetTransientPackage())
1398   Вызывает Widget->SetFlags(RF_NoFlags)
1399   Вызывает Widget->Rename(nullptr, GetTransientPackage())
```

<a id="sym-1111325"></a>

## FWidgetBlueprintOperationUtils::AddUIComponent

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1403 · function

```
UWidget * FWidgetBlueprintOperationUtils::AddUIComponent(UWidgetBlueprint * WidgetBlueprint,UClass * ComponentClass,FName WidgetName,FText & OutErrorMessage)
```

AST · строки 1403–1413

```
1405 Если (!WidgetBlueprint || !ComponentClass || WidgetName.IsNone())
1407   Записывает в OutErrorMessage значение LOCTEXT("UIComponentRequiresValidParams", "A valid widget blueprint, component class, and widget name are required.")
1408   Возвращает nullptr
1411 Объявляет — FWidgetBlueprintEditor* EditorRaw = Private::GetWidgetBlueprintEditorIfOpen(WidgetBlueprint);
1412 Возвращает FUIComponentUtils::AddComponent(EditorRaw, WidgetBlueprint, ComponentClass, WidgetName, OutErrorMessage)
```

<a id="sym-1111326"></a>

## FWidgetBlueprintOperationUtils::RemoveUIComponent

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1415 · function

```
bool FWidgetBlueprintOperationUtils::RemoveUIComponent(UWidgetBlueprint * WidgetBlueprint,UClass * ComponentClass,FName WidgetName,FText & OutErrorMessage)
```

AST · строки 1415–1425

```
1417 Если (!WidgetBlueprint || !ComponentClass || WidgetName.IsNone())
1419   Записывает в OutErrorMessage значение LOCTEXT("UIComponentRequiresValidParams", "A valid widget blueprint, component class, and widget name are required.")
1420   Возвращает false
1423 Объявляет — FWidgetBlueprintEditor* EditorRaw = Private::GetWidgetBlueprintEditorIfOpen(WidgetBlueprint);
1424 Возвращает FUIComponentUtils::RemoveComponent(EditorRaw, WidgetBlueprint, ComponentClass, WidgetName, OutErrorMessage)
```

<a id="sym-1111327"></a>

## FWidgetBlueprintOperationUtils::MoveUIComponent

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1427 · function

```
bool FWidgetBlueprintOperationUtils::MoveUIComponent(UWidgetBlueprint * WidgetBlueprint,UClass * ComponentClassToMove,UClass * RelativeToComponentClass,FName WidgetName,bool bMoveAfter,FText & OutErrorMessage)
```

AST · строки 1427–1437

```
1429 Если (!WidgetBlueprint || !ComponentClassToMove || !RelativeToComponentClass || WidgetName.IsNone())
1431   Записывает в OutErrorMessage значение LOCTEXT("MoveUIComponentRequiresBothClasses", "A valid widget blueprint, both component classes, and a widget name are required.")
1432   Возвращает false
1435 Объявляет — FWidgetBlueprintEditor* EditorRaw = Private::GetWidgetBlueprintEditorIfOpen(WidgetBlueprint);
1436 Возвращает FUIComponentUtils::MoveComponent(EditorRaw, WidgetBlueprint, ComponentClassToMove, RelativeToComponentClass, WidgetName, bMoveAfter, OutErrorMessage)
```

<a id="sym-1111328"></a>

## FWidgetBlueprintOperationUtils::WrapWidgets

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1439 · function

```
TArray<UWidget * > FWidgetBlueprintOperationUtils::WrapWidgets(UWidgetBlueprint * BP,TArray<UWidget * > Widgets,UClass * WidgetClass)
```

AST · строки 1439–1547

```
1441 Объявляет — TArray<UWidget*> NewWrappers;
1442 Если (!BP || !WidgetClass || Widgets.IsEmpty())
1444   Возвращает NewWrappers
1447 Объявляет — const FScopedTransaction Transaction(LOCTEXT("WrapWidgets", "Wrap Widgets"));
1449 Объявляет — TSharedPtr<FWidgetTemplateClass> Template = MakeShareable(new FWidgetTemplateClass(WidgetClass));
1451 Объявляет — FWidgetBlueprintEditor* BlueprintEditor = Private::GetWidgetBlueprintEditorIfOpen(BP);
1452 Объявляет — const EWidgetDesignFlags DesignerFlags = BlueprintEditor ? BlueprintEditor->GetCurrentDesignerFlags() : EWidgetDesignFlags::None;
1454 Объявляет — TSet<UWidget*> WidgetSet(Widgets);
1457 Объявляет — TSet<UWidget*> WidgetsToRemove;
1458 Перебор — for (UWidget* Widget : WidgetSet)
1460   Объявляет — int32 OutIndex;
1461   Объявляет — UPanelWidget* CurrentParent = BP->WidgetTree->FindWidgetParent(Widget, OutIndex);
1462   Если (WidgetSet.Contains(CurrentParent))
1464     Вызывает WidgetsToRemove.Add(Widget)
1467 Перебор — for (UWidget* Widget : WidgetsToRemove)
1469   Вызывает WidgetSet.Remove(Widget)
1473 Объявляет — TMap<UPanelWidget*, UPanelWidget*> OldParentToNewParent;
1475 Перебор — for (UWidget* Widget : WidgetSet)
1477   Объявляет — int32 OutIndex;
1478   Объявляет — UPanelWidget* CurrentParent = BP->WidgetTree->FindWidgetParent(Widget, OutIndex);
1479   Объявляет — TScriptInterface<INamedSlotInterface> NamedSlotHost = FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(Widget, BP->WidgetTree);
1482   Если (NamedSlotHost == nullptr && CurrentParent == nullptr && Widget != BP->WidgetTree->RootWidget)
1484     Переходит к следующей итерации — continue;
1487   Вызывает Widget->Modify()
1488   Вызывает BP->WidgetTree->SetFlags(RF_Transactional)
1489   Вызывает BP->WidgetTree->Modify()
1491   Если (NamedSlotHost)
1494     Если (UObject* NamedSlotObject = NamedSlotHost.GetObject())
1496       Вызывает NamedSlotObject->SetFlags(RF_Transactional)
1497       Вызывает NamedSlotObject->Modify()
1499       Объявляет — UPanelWidget* NewSlotContents = CastChecked<UPanelWidget>(Template->Create(BP->WidgetTree));
1500       Вызывает NewSlotContents->SetDesignerFlags(DesignerFlags)
1502       Вызывает BP->OnVariableAdded(NewSlotContents->GetFName())
1504       Вызывает FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent(Widget, NamedSlotHost, NewSlotContents)
1506       Вызывает NewSlotContents->AddChild(Widget)
1507       Вызывает NewWrappers.AddUnique(NewSlotContents)
1510   Иначе
1510     Если (CurrentParent)
1512       Объявляет — UPanelWidget*& NewWrapperWidget = OldParentToNewParent.FindOrAdd(CurrentParent);
1513       Если (NewWrapperWidget == nullptr || !NewWrapperWidget->CanAddMoreChildren())
1515         Записывает в NewWrapperWidget значение CastChecked<UPanelWidget>(Template->Create(BP->WidgetTree))
1516         Вызывает NewWrapperWidget->SetDesignerFlags(DesignerFlags)
1518         Вызывает BP->OnVariableAdded(NewWrapperWidget->GetFName())
1520         Вызывает CurrentParent->SetFlags(RF_Transactional)
1521         Вызывает CurrentParent->Modify()
1522         Вызывает CurrentParent->ReplaceChildAt(OutIndex, NewWrapperWidget)
1523         Вызывает NewWrappers.AddUnique(NewWrapperWidget)
1526       Если (NewWrapperWidget != nullptr && NewWrapperWidget->CanAddMoreChildren())
1528         Вызывает NewWrapperWidget->Modify()
1529         Вызывает NewWrapperWidget->AddChild(Widget)
1532     Иначе
1534       Объявляет — UPanelWidget* NewRootContents = CastChecked<UPanelWidget>(Template->Create(BP->WidgetTree));
1535       Вызывает NewRootContents->SetDesignerFlags(DesignerFlags)
1537       Вызывает BP->OnVariableAdded(NewRootContents->GetFName())
1539       Записывает в BP->WidgetTree->RootWidget значение NewRootContents
1540       Вызывает NewRootContents->AddChild(Widget)
1541       Вызывает NewWrappers.AddUnique(NewRootContents)
1545 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
1546 Возвращает NewWrappers
```

<a id="sym-1111329"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1549 · function

```
bool FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,FText & OutErrorMessage)
```

AST · строки 1549–1621

```
1551 Если (!WidgetBlueprint || !WidgetToReplace)
1553   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithChild_InvalidParams", "WidgetBlueprint and WidgetToReplace must both be valid.")
1554   Возвращает false
1557 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
1558 Если (!WidgetTree || WidgetTree->FindWidget(WidgetToReplace->GetFName()) != WidgetToReplace)
1560   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithChild_NotInTree", "Widget to replace is not in the blueprint's widget tree.")
1561   Возвращает false
1564 Объявляет — UPanelWidget* ExistingPanelTemplate = Cast<UPanelWidget>(WidgetToReplace);
1565 Если (!ExistingPanelTemplate)
1567   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithChild_NotPanel", "Widget to replace must be a UPanelWidget.")
1568   Возвращает false
1571 Если (ExistingPanelTemplate->GetChildrenCount() != 1)
1573   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithChild_NotExactlyOneChild", "Panel widget must have exactly one child.")
1574   Возвращает false
1577 Объявляет — UWidget* FirstChildTemplate = ExistingPanelTemplate->GetChildAt(0);
1578 Если (!FirstChildTemplate)
1580   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithChild_NullChild", "Panel widget's first child is null.")
1581   Возвращает false
1584 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReplaceWidgets", "Replace Widgets"));
1586 Вызывает ExistingPanelTemplate->SetFlags(RF_Transactional)
1587 Вызывает ExistingPanelTemplate->Modify()
1589 Вызывает FirstChildTemplate->SetFlags(RF_Transactional)
1590 Вызывает FirstChildTemplate->Modify()
1592 Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(ExistingPanelTemplate, WidgetBlueprint->WidgetTree))
1594   Вызывает FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent(ExistingPanelTemplate, NamedSlotHost, FirstChildTemplate)
1596 Иначе
1596   Если (UPanelWidget* PanelParentTemplate = ExistingPanelTemplate->GetParent())
1598     Вызывает PanelParentTemplate->Modify()
1600     Вызывает FirstChildTemplate->RemoveFromParent()
1601     Вызывает PanelParentTemplate->ReplaceChild(ExistingPanelTemplate, FirstChildTemplate)
1603   Иначе
1603     Если (ExistingPanelTemplate == WidgetBlueprint->WidgetTree->RootWidget)
1605       Вызывает FirstChildTemplate->RemoveFromParent()
1607       Вызывает WidgetBlueprint->WidgetTree->Modify()
1608       Записывает в WidgetBlueprint->WidgetTree->RootWidget значение FirstChildTemplate
1610     Иначе
1612       Вызывает Transaction.Cancel()
1613       Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithChild_NoParent", "Widget to replace has no parent and is not the root widget.")
1614       Возвращает false
1617 Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(WidgetBlueprint, {WidgetToReplace}, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::DeleteSilently)
1619 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
1620 Возвращает true
```

<a id="sym-1111330"></a>

## FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1623 · function

```
bool FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,FName NamedSlot,FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType DeleteWarningType,FText & OutErrorMessage)
```

AST · строки 1623–1705

```
1625 Если (!WidgetBlueprint || !WidgetToReplace)
1627   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithNamedSlot_InvalidParams", "WidgetBlueprint and WidgetToReplace must both be valid.")
1628   Возвращает false
1631 Если (NamedSlot.IsNone())
1633   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithNamedSlot_NoneSlot", "NamedSlot must not be None.")
1634   Возвращает false
1637 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
1638 Если (!WidgetTree || WidgetTree->FindWidget(WidgetToReplace->GetFName()) != WidgetToReplace)
1640   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithNamedSlot_NotInTree", "Widget to replace is not in the blueprint's widget tree.")
1641   Возвращает false
1644 Объявляет — INamedSlotInterface* ExistingNamedSlotContainerTemplate = Cast<INamedSlotInterface>(WidgetToReplace);
1645 Если (!ExistingNamedSlotContainerTemplate)
1647   Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithNamedSlot_NotNamedSlotHost", "Widget to replace does not implement INamedSlotInterface.")
1648   Возвращает false
1651 Объявляет — UWidget* NamedSlotContentTemplate = ExistingNamedSlotContainerTemplate->GetContentForSlot(NamedSlot);
1652 Если (!NamedSlotContentTemplate)
1654   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("ReplaceWidgetWithNamedSlot_EmptySlot", "Named slot '{0}' has no content."), FText::FromName(NamedSlot))
1657   Возвращает false
1660 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReplaceWidgets", "Replace Widgets"));
1662 Вызывает WidgetToReplace->SetFlags(RF_Transactional)
1663 Вызывает WidgetToReplace->Modify()
1665 Вызывает NamedSlotContentTemplate->SetFlags(RF_Transactional)
1666 Вызывает NamedSlotContentTemplate->Modify()
1668 Если (TScriptInterface<INamedSlotInterface> NamedSlotHost = FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(WidgetToReplace, WidgetBlueprint->WidgetTree))
1670   Вызывает FWidgetBlueprintEditorUtils::ReplaceNamedSlotHostContent(WidgetToReplace, NamedSlotHost, NamedSlotContentTemplate)
1672 Иначе
1672   Если (UPanelWidget* PanelParentTemplate = WidgetToReplace->GetParent())
1674     Вызывает PanelParentTemplate->Modify()
1676     Если (TScriptInterface<INamedSlotInterface> ContentNamedSlotHost = FWidgetBlueprintEditorUtils::FindNamedSlotHostForContent(NamedSlotContentTemplate, WidgetBlueprint->WidgetTree))
1678       Вызывает FWidgetBlueprintEditorUtils::RemoveNamedSlotHostContent(NamedSlotContentTemplate, ContentNamedSlotHost)
1681     Вызывает PanelParentTemplate->ReplaceChild(WidgetToReplace, NamedSlotContentTemplate)
1683   Иначе
1683     Если (WidgetToReplace == WidgetBlueprint->WidgetTree->RootWidget)
1685       Если (UPanelWidget* Parent = NamedSlotContentTemplate->GetParent())
1687         Вызывает Parent->Modify()
1688         Вызывает NamedSlotContentTemplate->RemoveFromParent()
1691       Вызывает WidgetBlueprint->WidgetTree->Modify()
1692       Записывает в WidgetBlueprint->WidgetTree->RootWidget значение NamedSlotContentTemplate
1694     Иначе
1696       Вызывает Transaction.Cancel()
1697       Записывает в OutErrorMessage значение LOCTEXT("ReplaceWidgetWithNamedSlot_NoParent", "Widget to replace has no parent and is not the root widget.")
1698       Возвращает false
1701 Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(WidgetBlueprint, {WidgetToReplace}, DeleteWarningType)
1703 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
1704 Возвращает true
```

<a id="sym-1111331"></a>

## FWidgetBlueprintOperationUtils::WalkWidgetTree

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1707 · function

```
void FWidgetBlueprintOperationUtils::WalkWidgetTree(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget,int32 MaxDepth,TFunctionRef<void (const UWidget * Widget,int32 Depth,FName SlotName)> Visitor)
```

AST · строки 1707–1720

```
1713 Если (!WidgetBlueprint || !WidgetBlueprint->WidgetTree)
1713   Завершает вызов без значения
1715 Объявляет — const UWidget* Root = StartWidget ? StartWidget : WidgetBlueprint->WidgetTree->RootWidget;
1716 Если (!Root)
1716   Завершает вызов без значения
1718 Объявляет — TSet<const UWidget*> Visited;
1719 Вызывает Private::WalkImpl(Root, 0, NAME_None, MaxDepth, Visitor, Visited)
```

<a id="sym-1111332"></a>

## FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth

Source/Editor/UMGEditor/Private/WidgetBlueprintOperationUtils.cpp, строка 1722 · function

```
int32 FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget)
```

AST · строки 1722–1733

```
1726 Если (!WidgetBlueprint || !WidgetBlueprint->WidgetTree)
1726   Возвращает -1
1728 Объявляет — const UWidget* Root = StartWidget ? StartWidget : WidgetBlueprint->WidgetTree->RootWidget;
1729 Если (!Root)
1729   Возвращает 0
1731 Объявляет — TSet<const UWidget*> Visited;
1732 Возвращает Private::ComputeDepthImpl(Root, Visited)
```

<a id="sym-1111333"></a>

## FWidgetBlueprintThumbnailPool::FWidgetBlueprintThumbnailPool

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 35 · function

```
FWidgetBlueprintThumbnailPool::FWidgetBlueprintThumbnailPool()
```

Передаёт управление InstancedThumbnails.Reserve с аргументами MaxNumInstance. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает InstancedThumbnails.Reserve(MaxNumInstance)
```

<a id="sym-1111334"></a>

## FWidgetBlueprintThumbnailPool::~FWidgetBlueprintThumbnailPool

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 40 · function

```
FWidgetBlueprintThumbnailPool::~FWidgetBlueprintThumbnailPool()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Clear()
```

<a id="sym-1111335"></a>

## FWidgetBlueprintThumbnailPool::FindThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 45 · function

```
FInstance * FWidgetBlueprintThumbnailPool::FindThumbnail(const UClass * InClass) const
```

AST · строки 45–51

```
47 Вызывает check(InClass)
48 Объявляет — const FName ClassName = InClass->GetFName();
50 Возвращает InstancedThumbnails.FindRef(ClassName)
```

<a id="sym-1111336"></a>

## FWidgetBlueprintThumbnailPool::EnsureThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 53 · function

```
FInstance & FWidgetBlueprintThumbnailPool::EnsureThumbnail(const UClass * InClass)
```

Границы Ctags · строки 53–72

```
55 Вызывает check(InClass)
56 Объявляет — const FName ClassName = InClass->GetFName();
58 Объявляет — FInstance* ExistingThumbnail = InstancedThumbnails.FindRef(ClassName);
59 Если (!ExistingThumbnail)
61   Если (InstancedThumbnails.Num() >= MaxNumInstance)
63     Вызывает Clear()
64     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
67   Записывает в ExistingThumbnail значение new FInstance
68   Вызывает InstancedThumbnails.Add(ClassName, ExistingThumbnail)
71 Возвращает *ExistingThumbnail
```

<a id="sym-1111337"></a>

## FWidgetBlueprintThumbnailPool::RemoveThumbnail

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 74 · function

```
void FWidgetBlueprintThumbnailPool::RemoveThumbnail(const UClass * InClass)
```

AST · строки 74–78

```
76 Вызывает check(InClass)
77 Вызывает InstancedThumbnails.Remove(InClass->GetFName())
```

<a id="sym-1111338"></a>

## FWidgetBlueprintThumbnailPool::Clear

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 80 · function

```
void FWidgetBlueprintThumbnailPool::Clear()
```

AST · строки 80–87

```
82 Перебор — for(auto& Instance : InstancedThumbnails)
84   Операция — delete Instance.Value
86 Вызывает InstancedThumbnails.Reset()
```

<a id="sym-1111339"></a>

## UWidgetBlueprintThumbnailRenderer::FWidgetBlueprintThumbnailPoolDeleter::operator ()

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 94 · function

```
void UWidgetBlueprintThumbnailRenderer::FWidgetBlueprintThumbnailPoolDeleter::operator ()(FWidgetBlueprintThumbnailPool * Pointer)
```

Границы Ctags · строки 94–97

```
96 Операция — delete Pointer
```

<a id="sym-1111340"></a>

## UWidgetBlueprintThumbnailRenderer::UWidgetBlueprintThumbnailRenderer

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 100 · function

```
UWidgetBlueprintThumbnailRenderer::UWidgetBlueprintThumbnailRenderer()
```

AST · строки 100–104

```
101 Инициализирует — : ThumbnailPool(new FWidgetBlueprintThumbnailPool)
103 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.AddUObject(this, &UWidgetBlueprintThumbnailRenderer::OnBlueprintUnloaded)
```

<a id="sym-1111341"></a>

## UWidgetBlueprintThumbnailRenderer::~UWidgetBlueprintThumbnailRenderer

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 107 · function

```
UWidgetBlueprintThumbnailRenderer::~UWidgetBlueprintThumbnailRenderer()
```

Передаёт управление FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll(this)
```

<a id="sym-1111342"></a>

## UWidgetBlueprintThumbnailRenderer::CanVisualizeAsset

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 113 · function

```
bool UWidgetBlueprintThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 113–117

```
115 Объявляет — UWidgetBlueprint* Blueprint = Cast<UWidgetBlueprint>(Object);
116 Возвращает (Blueprint && Blueprint->GeneratedClass && Blueprint->GeneratedClass->IsChildOf(UWidget::StaticClass()))
```

<a id="sym-1111343"></a>

## UWidgetBlueprintThumbnailRenderer::Draw

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 120 · function

```
void UWidgetBlueprintThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 120–214

```
122 Ветка препроцессора — #if !UE_SERVER
124   Если (Width < 1 || Height < 1)
126     Завершает вызов без значения
129   Если (!FApp::CanEverRender())
131     Завершает вызов без значения
134   Если (!RenderTarget)
136     Завершает вызов без значения
139   Объявляет — UWidgetBlueprint* WidgetBlueprintToRender = Cast<UWidgetBlueprint>(Object);
140   Объявляет — const bool bIsBlueprintValid = IsValid(WidgetBlueprintToRender) && IsValid(WidgetBlueprintToRender->GeneratedClass) && WidgetBlueprintToRender->bHasBeenRegenerated && !WidgetBlueprintToRender->bBeingCompiled && !WidgetBlueprintToRender->HasAnyFlags(RF_Transient) && !WidgetBlueprintToRender->GeneratedClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract) && WidgetBlueprintToRender->GeneratedClass->IsChildOf(UWidget::StaticClass());
147   Если (!bIsBlueprintValid)
149     Завершает вызов без значения
153   Объявляет — const int32 SizeOfUV = 1;
154   Объявляет — FLinearColor GrayBackgroundColor(FVector4(.03f, .03f, .03f, 1.0f));
155   Объявляет — FCanvasTileItem TileItem(FVector2D(X, Y), GWhiteTexture, FVector2D(Width, Height), FVector2D(0, 0), FVector2D(SizeOfUV, SizeOfUV), GrayBackgroundColor);
156   Записывает в TileItem.BlendMode значение SE_BLEND_AlphaBlend
157   Вызывает TileItem.Draw(Canvas)
160   Если (WidgetBlueprintToRender->ThumbnailImage)
162     Объявляет — FVector2D TextureSize(WidgetBlueprintToRender->ThumbnailImage->GetSizeX(), WidgetBlueprintToRender->ThumbnailImage->GetSizeY());
163     Если (TextureSize.X > SMALL_NUMBER && TextureSize.Y > SMALL_NUMBER)
165       Объявляет — TTuple<float, FVector2D> ScaleAndOffset = FWidgetBlueprintEditorUtils::GetThumbnailImageScaleAndOffset(TextureSize, FVector2D(Width, Height));
166       Объявляет — float Scale = ScaleAndOffset.Get<0>();
167       Объявляет — FVector2D Offset = ScaleAndOffset.Get<1>();
168       Объявляет — FVector2D ThumbnailImageOffset = Offset;
169       Объявляет — FVector2D ThumbnailImageScaledSize = Scale * TextureSize;
171       Объявляет — FCanvasTileItem CanvasTile(ThumbnailImageOffset, WidgetBlueprintToRender->ThumbnailImage->GetResource(), ThumbnailImageScaledSize, FLinearColor::White);
172       Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
173       Вызывает CanvasTile.Draw(Canvas)
176   Иначе
178     Вызывает Canvas->Flush_GameThread()
179     Объявляет — UUserWidget* WidgetInstance = nullptr;
182     Объявляет — UClass* ClassToGenerate = WidgetBlueprintToRender->GeneratedClass;
183     Объявляет — FWidgetBlueprintThumbnailPool::FInstance& ThumbnailInstance = ThumbnailPool->EnsureThumbnail(ClassToGenerate);
185     Записывает в WidgetInstance значение ThumbnailInstance.Widget.Get()
186     Если (!WidgetInstance)
188       Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
189       Записывает в ThumbnailInstance.Widget значение NewObject<UUserWidget>(World, ClassToGenerate, NAME_None, RF_Transient)
190       Вызывает ThumbnailInstance.Widget->SetDesignerFlags(EWidgetDesignFlags::Designing | EWidgetDesignFlags::ExecutePreConstruct)
191       Вызывает ThumbnailInstance.Widget->Initialize()
193       Записывает в WidgetInstance значение ThumbnailInstance.Widget.Get()
197     Объявляет — FVector2D ThumbnailSize(Width, Height);
198     Объявляет — TOptional<FWidgetBlueprintEditorUtils::FWidgetThumbnailProperties> ScaleAndOffset;
199     Если (WidgetBlueprintToRender->ThumbnailSizeMode == EThumbnailPreviewSizeMode::Custom)
201       Записывает в ScaleAndOffset значение FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(WidgetInstance, Canvas->GetRenderTarget(), ThumbnailSize, WidgetBlueprintToRender->ThumbnailCustomSize, WidgetBlueprintToRender->ThumbnailSizeMode)
203     Иначе
205       Записывает в ScaleAndOffset значение FWidgetBlueprintEditorUtils::DrawSWidgetInRenderTargetForThumbnail(WidgetInstance, Canvas->GetRenderTarget(), ThumbnailSize, TOptional<FVector2D>(), WidgetBlueprintToRender->ThumbnailSizeMode)
208     Если (!ScaleAndOffset.IsSet())
210       Завершает вызов без значения
```

<a id="sym-1111344"></a>

## UWidgetBlueprintThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 216 · function

```
EThumbnailRenderFrequency UWidgetBlueprintThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 216–219

```
218 Возвращает EThumbnailRenderFrequency::OnAssetSave
```

<a id="sym-1111345"></a>

## UWidgetBlueprintThumbnailRenderer::OnBlueprintUnloaded

Source/Editor/UMGEditor/Private/WidgetBlueprintThumbnailRenderer.cpp, строка 221 · function

```
void UWidgetBlueprintThumbnailRenderer::OnBlueprintUnloaded(UBlueprint * Blueprint)
```

AST · строки 221–227

```
223 Если (Blueprint && Blueprint->GeneratedClass)
225   Вызывает ThumbnailPool->RemoveThumbnail(Blueprint->GeneratedClass)
```

<a id="sym-1111346"></a>

## UWidgetCompilerRule::UWidgetCompilerRule

Source/Editor/UMGEditor/Private/WidgetCompilerRule.cpp, строка 7 · function

```
UWidgetCompilerRule::UWidgetCompilerRule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1111347"></a>

## UWidgetCompilerRule::ExecuteRule

Source/Editor/UMGEditor/Private/WidgetCompilerRule.cpp, строка 11 · function

```
void UWidgetCompilerRule::ExecuteRule(UWidgetBlueprint * WidgetBlueprint,FCompilerResultsLog & MessageLog)
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1111348"></a>

## UWidgetGraphSchema::UWidgetGraphSchema

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 17 · function

```
UWidgetGraphSchema::UWidgetGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1111349"></a>

## GetAnimationEventFromDelegateName

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 22 · function

```
EWidgetAnimationEvent GetAnimationEventFromDelegateName(FName DelegateName)
```

AST · строки 22–35

```
24 Если (DelegateName == TEXT("OnAnimationStarted"))
26   Возвращает EWidgetAnimationEvent::Started
28 Иначе
28   Если (DelegateName == TEXT("OnAnimationFinished"))
30     Возвращает EWidgetAnimationEvent::Finished
33 Вызывает ensure(false)
34 Возвращает EWidgetAnimationEvent::Started
```

<a id="sym-1111350"></a>

## UWidgetGraphSchema::BackwardCompatibilityNodeConversion

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 37 · function

```
void UWidgetGraphSchema::BackwardCompatibilityNodeConversion(UEdGraph * Graph,bool bOnlySafeChanges) const
```

AST · строки 37–61

```
39 Если (Graph)
41   Если (UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(Graph->GetOuter()))
43     Объявляет — const int32 WidgetBPVersion = WidgetBlueprint->GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
45     Если (WidgetBPVersion < FFortniteMainBranchObjectVersion::WidgetStopDuplicatingAnimations)
47       Вызывает ConvertAnimationEventNodes(Graph)
49       Вызывает ConvertAddAnimationDelegate(Graph)
50       Вызывает ConvertRemoveAnimationDelegate(Graph)
51       Вызывает ConvertClearAnimationDelegate(Graph)
53     Иначе
53       Если (WidgetBPVersion < FFortniteMainBranchObjectVersion::WidgetAnimationDefaultToSelfFail)
55         Вызывает FixDefaultToSelfForAnimation(Graph)
60 Вызывает Super::BackwardCompatibilityNodeConversion(Graph, bOnlySafeChanges)
```

<a id="sym-1111351"></a>

## UWidgetGraphSchema::ConvertAnimationEventNodes

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 63 · function

```
void UWidgetGraphSchema::ConvertAnimationEventNodes(UEdGraph * Graph) const
```

AST · строки 63–87

```
65 Объявляет — TArray<UK2Node_ComponentBoundEvent*> ComponentBoundEventNodes;
66 Вызывает Graph->GetNodesOfClass<UK2Node_ComponentBoundEvent>(ComponentBoundEventNodes)
68 Перебор — for (UK2Node_ComponentBoundEvent* Node : ComponentBoundEventNodes)
70   Если (Node->DelegateOwnerClass == UWidgetAnimation::StaticClass())
72     Объявляет — UBlueprintNodeSpawner* GetItemNodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_WidgetAnimationEvent::StaticClass(), /*Outer =*/nullptr);
74     Объявляет — FVector2D NodePos(Node->NodePosX, Node->NodePosY);
75     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
76     Объявляет — UK2Node_WidgetAnimationEvent* GetItemNode = Cast<UK2Node_WidgetAnimationEvent>(GetItemNodeSpawner->Invoke(Graph, Bindings, NodePos));
77     Записывает в GetItemNode->SourceWidgetBlueprint значение CastChecked<UWidgetBlueprint>(Graph->GetOuter())
78     Записывает в GetItemNode->Action значение GetAnimationEventFromDelegateName(Node->DelegatePropertyName)
79     Записывает в GetItemNode->AnimationPropertyName значение Node->ComponentPropertyName
81     Объявляет — TMap<FName, FName> OldToNewPinMap;
82     Вызывает ReplaceOldNodeWithNew(Node, GetItemNode, OldToNewPinMap)
84     Вызывает GetItemNode->MarkDirty()
```

<a id="sym-1111352"></a>

## UWidgetGraphSchema::ConvertAddAnimationDelegate

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 89 · function

```
void UWidgetGraphSchema::ConvertAddAnimationDelegate(UEdGraph * Graph) const
```

AST · строки 89–119

```
91 Объявляет — UBlueprintNodeSpawner* CallFunctionSpawner = UBlueprintNodeSpawner::Create(UK2Node_CallFunction::StaticClass(), /*Outer =*/nullptr);
93 Объявляет — TArray<UK2Node_AddDelegate*> AddDelegateNodes;
94 Вызывает Graph->GetNodesOfClass<UK2Node_AddDelegate>(AddDelegateNodes)
96 Перебор — for (UK2Node_AddDelegate* Node : AddDelegateNodes)
98   Если (Node->DelegateReference.GetMemberParentClass() == UWidgetAnimation::StaticClass())
100     Объявляет — FVector2D NodePos(Node->NodePosX, Node->NodePosY);
101     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
102     Объявляет — UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(CallFunctionSpawner->Invoke(Graph, Bindings, NodePos));
104     Объявляет — TSubclassOf<UObject> FunctionClass = Node->FindPinChecked(UEdGraphSchema_K2::PN_Self)->LinkedTo.Num() > 1 ? UWidgetAnimation::StaticClass() : UUserWidget::StaticClass();
106     Выбор ветви — switch (GetAnimationEventFromDelegateName(Node->DelegateReference.GetMemberName()))
108       Ветка EWidgetAnimationEvent::Started
109         Вызывает CallFunction->FunctionReference.SetExternalMember(TEXT("BindToAnimationStarted"), FunctionClass)
110         Выходит из ближайшего цикла или switch — break;
111       Ветка EWidgetAnimationEvent::Finished
112         Вызывает CallFunction->FunctionReference.SetExternalMember(TEXT("BindToAnimationFinished"), FunctionClass)
113         Выходит из ближайшего цикла или switch — break;
116     Вызывает ReplaceAnimationFunctionAndAllocateDefaultPins(Graph, Node, CallFunction)
```

<a id="sym-1111353"></a>

## UWidgetGraphSchema::ConvertRemoveAnimationDelegate

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 121 · function

```
void UWidgetGraphSchema::ConvertRemoveAnimationDelegate(UEdGraph * Graph) const
```

AST · строки 121–151

```
123 Объявляет — UBlueprintNodeSpawner* CallFunctionSpawner = UBlueprintNodeSpawner::Create(UK2Node_CallFunction::StaticClass(), /*Outer =*/nullptr);
125 Объявляет — TArray<UK2Node_RemoveDelegate*> RemoveDelegateNodes;
126 Вызывает Graph->GetNodesOfClass<UK2Node_RemoveDelegate>(RemoveDelegateNodes)
128 Перебор — for (UK2Node_RemoveDelegate* Node : RemoveDelegateNodes)
130   Если (Node->DelegateReference.GetMemberParentClass() == UWidgetAnimation::StaticClass())
132     Объявляет — FVector2D NodePos(Node->NodePosX, Node->NodePosY);
133     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
134     Объявляет — UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(CallFunctionSpawner->Invoke(Graph, Bindings, NodePos));
136     Объявляет — TSubclassOf<UObject> FunctionClass = Node->FindPinChecked(UEdGraphSchema_K2::PN_Self)->LinkedTo.Num() > 1 ? UWidgetAnimation::StaticClass() : UUserWidget::StaticClass();
138     Выбор ветви — switch (GetAnimationEventFromDelegateName(Node->DelegateReference.GetMemberName()))
140       Ветка EWidgetAnimationEvent::Started
141         Вызывает CallFunction->FunctionReference.SetExternalMember(TEXT("UnbindFromAnimationStarted"), FunctionClass)
142         Выходит из ближайшего цикла или switch — break;
143       Ветка EWidgetAnimationEvent::Finished
144         Вызывает CallFunction->FunctionReference.SetExternalMember(TEXT("UnbindFromAnimationFinished"), FunctionClass)
145         Выходит из ближайшего цикла или switch — break;
148     Вызывает ReplaceAnimationFunctionAndAllocateDefaultPins(Graph, Node, CallFunction)
```

<a id="sym-1111354"></a>

## UWidgetGraphSchema::ConvertClearAnimationDelegate

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 153 · function

```
void UWidgetGraphSchema::ConvertClearAnimationDelegate(UEdGraph * Graph) const
```

AST · строки 153–183

```
155 Объявляет — UBlueprintNodeSpawner* CallFunctionSpawner = UBlueprintNodeSpawner::Create(UK2Node_CallFunction::StaticClass(), /*Outer =*/nullptr);
157 Объявляет — TArray<UK2Node_ClearDelegate*> ClearDelegateNodes;
158 Вызывает Graph->GetNodesOfClass<UK2Node_ClearDelegate>(ClearDelegateNodes)
160 Перебор — for (UK2Node_ClearDelegate* Node : ClearDelegateNodes)
162   Если (Node->DelegateReference.GetMemberParentClass() == UWidgetAnimation::StaticClass())
164     Объявляет — FVector2D NodePos(Node->NodePosX, Node->NodePosY);
165     Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
166     Объявляет — UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(CallFunctionSpawner->Invoke(Graph, Bindings, NodePos));
168     Объявляет — TSubclassOf<UObject> FunctionClass = Node->FindPinChecked(UEdGraphSchema_K2::PN_Self)->LinkedTo.Num() > 1 ? UWidgetAnimation::StaticClass() : UUserWidget::StaticClass();
170     Выбор ветви — switch (GetAnimationEventFromDelegateName(Node->DelegateReference.GetMemberName()))
172       Ветка EWidgetAnimationEvent::Started
173         Вызывает CallFunction->FunctionReference.SetExternalMember(TEXT("UnbindAllFromAnimationStarted"), FunctionClass)
174         Выходит из ближайшего цикла или switch — break;
175       Ветка EWidgetAnimationEvent::Finished
176         Вызывает CallFunction->FunctionReference.SetExternalMember(TEXT("UnbindAllFromAnimationFinished"), FunctionClass)
177         Выходит из ближайшего цикла или switch — break;
180     Вызывает ReplaceAnimationFunctionAndAllocateDefaultPins(Graph, Node, CallFunction)
```

<a id="sym-1111355"></a>

## UWidgetGraphSchema::ReplaceAnimationFunctionAndAllocateDefaultPins

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 185 · function

```
void UWidgetGraphSchema::ReplaceAnimationFunctionAndAllocateDefaultPins(UEdGraph * Graph,UK2Node * OldNode,UK2Node_CallFunction * NewFunctionNode) const
```

AST · строки 185–209

```
187 Вызывает NewFunctionNode->AllocateDefaultPins()
189 Объявляет — TMap<FName, FName> OldToNewPinMap;
190 Если (NewFunctionNode->FindPin(TEXT("Animation")))
192   Вызывает OldToNewPinMap.Add(UEdGraphSchema_K2::PN_Self, TEXT("Animation"))
194 Вызывает OldToNewPinMap.Add(TEXT("Delegate"), TEXT("Delegate"))
195 Вызывает ReplaceOldNodeWithNew(OldNode, NewFunctionNode, OldToNewPinMap)
197 Объявляет — UEdGraphPin* WidgetPin = NewFunctionNode->FindPin(TEXT("Widget"), EGPD_Input);
198 Если (WidgetPin && WidgetPin->LinkedTo.Num() == 0)
200   Объявляет — FVector2D PinPos(NewFunctionNode->NodePosX - 200, NewFunctionNode->NodePosY + 128);
201   Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
202   Объявляет — UK2Node_Self* SelfNode = Cast<UK2Node_Self>(UBlueprintNodeSpawner::Create<UK2Node_Self>()->Invoke(Graph, Bindings, PinPos));
204   Если (!TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), WidgetPin))
206     Вызывает SelfNode->DestroyNode()
```

<a id="sym-1111356"></a>

## UWidgetGraphSchema::FixDefaultToSelfForAnimation

Source/Editor/UMGEditor/Private/WidgetGraphSchema.cpp, строка 211 · function

```
void UWidgetGraphSchema::FixDefaultToSelfForAnimation(UEdGraph * Graph) const
```

AST · строки 211–243

```
213 Объявляет — TArray<UK2Node_CallFunction*> CallFunctionNodes;
214 Вызывает Graph->GetNodesOfClass<UK2Node_CallFunction>(CallFunctionNodes)
216 Объявляет — TArray<UFunction*> AnimationFunctionsToFix;
217 Вызывает AnimationFunctionsToFix.Add(UWidgetAnimation::StaticClass()->FindFunctionByName(TEXT("BindToAnimationStarted")))
218 Вызывает AnimationFunctionsToFix.Add(UWidgetAnimation::StaticClass()->FindFunctionByName(TEXT("UnbindFromAnimationStarted")))
219 Вызывает AnimationFunctionsToFix.Add(UWidgetAnimation::StaticClass()->FindFunctionByName(TEXT("UnbindAllFromAnimationStarted")))
220 Вызывает AnimationFunctionsToFix.Add(UWidgetAnimation::StaticClass()->FindFunctionByName(TEXT("BindToAnimationFinished")))
221 Вызывает AnimationFunctionsToFix.Add(UWidgetAnimation::StaticClass()->FindFunctionByName(TEXT("UnbindFromAnimationFinished")))
222 Вызывает AnimationFunctionsToFix.Add(UWidgetAnimation::StaticClass()->FindFunctionByName(TEXT("UnbindAllFromAnimationFinished")))
224 Перебор — for (UK2Node_CallFunction* FunctionNode : CallFunctionNodes)
226   Объявляет — UFunction* Function = FunctionNode->GetTargetFunction();
227   Если (AnimationFunctionsToFix.Contains(Function))
229     Объявляет — UEdGraphPin* WidgetPin = FunctionNode->FindPin(TEXT("Widget"), EGPD_Input);
230     Если (WidgetPin && WidgetPin->LinkedTo.Num() == 0)
232       Объявляет — FVector2D PinPos(FunctionNode->NodePosX - 200, FunctionNode->NodePosY + 128);
233       Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
234       Объявляет — UK2Node_Self* SelfNode = Cast<UK2Node_Self>(UBlueprintNodeSpawner::Create<UK2Node_Self>()->Invoke(Graph, Bindings, PinPos));
236       Если (!TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), WidgetPin))
238         Вызывает SelfNode->DestroyNode()
```

<a id="sym-1111357"></a>

## FWidgetHandle::FWidgetHandle

Source/Editor/UMGEditor/Private/WidgetReference.cpp, строка 8 · function

```
FWidgetHandle::FWidgetHandle(UWidget * InWidget)
```

AST · строки 8–12

```
9 Инициализирует — : Widget(InWidget)
10 Пустое тело функции.
```

<a id="sym-1111358"></a>

## FWidgetReference::FWidgetReference

Source/Editor/UMGEditor/Private/WidgetReference.cpp, строка 16 · function

```
FWidgetReference::FWidgetReference()
```

AST · строки 16–21

```
17 Инициализирует — : WidgetEditor() , TemplateHandle()
19 Пустое тело функции.
```

<a id="sym-1111359"></a>

## FWidgetReference::FWidgetReference

Source/Editor/UMGEditor/Private/WidgetReference.cpp, строка 23 · function

```
FWidgetReference::FWidgetReference(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor,TSharedPtr<FWidgetHandle> InTemplateHandle)
```

AST · строки 23–28

```
24 Инициализирует — : WidgetEditor(InWidgetEditor) , TemplateHandle(InTemplateHandle)
26 Пустое тело функции.
```

<a id="sym-1111360"></a>

## FWidgetReference::IsValid

Source/Editor/UMGEditor/Private/WidgetReference.cpp, строка 30 · function

```
bool FWidgetReference::IsValid() const
```

AST · строки 30–38

```
32 Если ( TemplateHandle.IsValid() )
34   Возвращает TemplateHandle->Widget.Get() != nullptr && GetPreview()
37 Возвращает false
```

<a id="sym-1111361"></a>

## FWidgetReference::GetTemplate

Source/Editor/UMGEditor/Private/WidgetReference.cpp, строка 40 · function

```
UWidget * FWidgetReference::GetTemplate() const
```

AST · строки 40–48

```
42 Если ( TemplateHandle.IsValid() )
44   Возвращает TemplateHandle->Widget.Get()
47 Возвращает nullptr
```

<a id="sym-1111362"></a>

## FWidgetReference::GetPreview

Source/Editor/UMGEditor/Private/WidgetReference.cpp, строка 50 · function

```
UWidget * FWidgetReference::GetPreview() const
```

AST · строки 50–65

```
52 Если ( WidgetEditor.IsValid() && TemplateHandle.IsValid() )
54   Если ( UUserWidget* PreviewRoot = WidgetEditor.Pin()->GetPreview() )
56     Если ( UWidget* TemplateWidget = TemplateHandle->Widget.Get() )
58       Объявляет — UWidget* PreviewWidget = PreviewRoot->GetWidgetFromName(TemplateWidget->GetFName());
59       Возвращает PreviewWidget
64 Возвращает nullptr
```

<a id="sym-1111363"></a>

## FBindWidgetCommands::RegisterCommands

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 26 · function

```
void FBindWidgetCommands::RegisterCommands()
```

AST · строки 26–29

```
28 Вызывает UI_COMMAND( GotoNativeVarDefinition, "Goto Code Definition", "Goto the native code definition of this variable", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-1111364"></a>

## UE::UMG::SBindWidgetListRow::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 75 · function

```
UE::UMG::SBindWidgetListRow::SLATE_BEGIN_ARGS(SBindWidgetListRow)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1111365"></a>

## UE::UMG::SBindWidgetListRow::SLATE_ARGUMENT

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 76 · function

```
UE::UMG::SBindWidgetListRow::SLATE_ARGUMENT(FBindWidgetListEntryPtr,Entry)
```

Границы Ctags · строки 76–90

```
81 Записывает в EntryPtr значение Args._Entry
83 Вызывает SMultiColumnTableRow<FBindWidgetListEntryPtr>::Construct( FSuperRowType::FArguments() .Padding(1.0f) .ShowSelection(EntryPtr->EntryType == FBindWidgetListEntry::EEntryType::Binding) , OwnerTableView )
```

<a id="sym-1111366"></a>

## UE::UMG::SBindWidgetListRow::GenerateWidgetForColumn

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 92 · function

```
TSharedRef<SWidget> UE::UMG::SBindWidgetListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 92–161

```
94 Если (EntryPtr->EntryType == FBindWidgetListEntry::EEntryType::Binding)
96   Если (ColumnName == Column_PropertyName)
98     Возвращает SNew(STextBlock) .Text(FText::FromName(EntryPtr->Property->GetFName())) .ToolTipText(this, &SBindWidgetListRow::HandleGetTooltip)
103   Если (ColumnName == Column_WidgetType)
105     Объявляет — const FSlateBrush* Icon = FSlateIconFinder::FindIconBrushForClass(EntryPtr->Property->PropertyClass);
106     Возвращает SNew(SHorizontalBox) .ToolTipText(this, &SBindWidgetListRow::HandleGetTooltip) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 2.f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Icon) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(EntryPtr->Property->PropertyClass->GetDisplayNameText()) ]
124   Если (ColumnName == Column_Optional)
126     Объявляет — const FSlateBrush* Image = nullptr;
127     Объявляет — FText Tooltip = FText::GetEmpty();
128     Если (EntryPtr->bIsBound && EntryPtr->bIsCorrectClass)
130       Записывает в Image значение FAppStyle::GetBrush("Icons.SuccessWithColor")
131       Записывает в Tooltip значение LOCTEXT("BoundCorrectlyTooltip", "The widget is bound")
133     Иначе
133       Если (EntryPtr->bIsBound)
135         Записывает в Image значение FAppStyle::GetBrush("Icons.ErrorWithColor")
136         Записывает в Tooltip значение LOCTEXT("BoundWidgetWrongClassTooltip", "The bound widget is not of the correct type.")
138       Иначе
138         Если (EntryPtr->bIsOptional)
140           Записывает в Image значение FAppStyle::GetBrush("Icons.FilledCircle")
141           Записывает в Tooltip значение LOCTEXT("BoundOptionalTooltip", "The widget is not bound but it is optional.")
143         Иначе
145           Записывает в Image значение FAppStyle::GetBrush("Icons.ErrorWithColor")
146           Записывает в Tooltip значение LOCTEXT("BoundNoWidgetTooltip", "The widget is not bound.")
149     Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Image) ] .ToolTipText(Tooltip)
160 Возвращает SNullWidget::NullWidget
```

<a id="sym-1111367"></a>

## UE::UMG::SBindWidgetListRow::OnMouseButtonDoubleClick

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 163 · function

```
FReply UE::UMG::SBindWidgetListRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 163–174

```
165 Если (EntryPtr->EntryType == FBindWidgetListEntry::EEntryType::Binding && EntryPtr->Property && FSourceCodeNavigation::CanNavigateToProperty(EntryPtr->Property))
169   Вызывает FSourceCodeNavigation::NavigateToProperty(EntryPtr->Property)
170   Возвращает FReply::Handled()
173 Возвращает FReply::Unhandled()
```

<a id="sym-1111368"></a>

## UE::UMG::SBindWidgetListRow::HandleGetTooltip

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 177 · function

```
FText UE::UMG::SBindWidgetListRow::HandleGetTooltip() const
```

Возвращает результат EntryPtr->Property->GetToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает EntryPtr->Property->GetToolTipText()
```

<a id="sym-1111369"></a>

## UE::UMG::SBindWidgetView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 196 · function

```
UE::UMG::SBindWidgetView::SLATE_BEGIN_ARGS(SBindWidgetView)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1111370"></a>

## UE::UMG::SBindWidgetView::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 197 · function

```
UE::UMG::SBindWidgetView::SLATE_END_ARGS()
```

Границы Ctags · строки 197–251

```
201 Записывает в AllSourceData значение MoveTemp(InSourceData)
203 Объявляет — TSharedRef<FBindWidgetListEntry> Ref = MakeShared<FBindWidgetListEntry>();
204 Записывает в Ref->CategoryName значение LOCTEXT("Widget", "Widget")
205 Записывает в Ref->EntryType значение FBindWidgetListEntry::EEntryType::Category
206 Записывает в Ref->BindingType значение FBindWidgetListEntry::EBindingType::Widget
208 Вызывает CategorySourceData.Add(Ref)
211 Объявляет — TSharedRef<FBindWidgetListEntry> Ref = MakeShared<FBindWidgetListEntry>();
212 Записывает в Ref->CategoryName значение LOCTEXT("Animation", "Animation")
213 Записывает в Ref->EntryType значение FBindWidgetListEntry::EEntryType::Category
214 Записывает в Ref->BindingType значение FBindWidgetListEntry::EBindingType::Animation
216 Вызывает CategorySourceData.Add(Ref)
219 Вызывает Super::Construct(Super::FArguments() .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SBindWidgetView::HandleGenerateRow) .OnGetChildren(this, &SBindWidgetView::HandleGetChildren) .OnContextMenuOpening(this, &SBindWidgetView::OnContextMenuOpening) .OnIsSelectableOrNavigable(this, &SBindWidgetView::OnIsSelectableOrNavigable) .TreeItemsSource(&CategorySourceData) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(Column_WidgetType) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("TypeHeaderName", "Type")) + SHeaderRow::Column(Column_PropertyName) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("PropertyNameHeaderName", "Property")) + SHeaderRow::Column(Column_Optional) .FixedWidth(16.f) .DefaultLabel(FText()) ))
240 Записывает в CommandList значение MakeShareable(new FUICommandList)
241 Вызывает CommandList->MapAction(FBindWidgetCommands::Get().GotoNativeVarDefinition, FExecuteAction::CreateSP(this, &SBindWidgetView::GotoNativeCodeVarDefinition), FCanExecuteAction(), FIsActionChecked())
247 Перебор — for (const auto& Cat : CategorySourceData)
249   Вызывает this->SetItemExpansion(Cat, true)
```

<a id="sym-1111371"></a>

## UE::UMG::SBindWidgetView::SetSourceData

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 253 · function

```
void UE::UMG::SBindWidgetView::SetSourceData(TArray<FBindWidgetListEntryPtr> InSourceData)
```

AST · строки 253–257

```
255 Записывает в AllSourceData значение MoveTemp(InSourceData)
256 Вызывает RebuildList()
```

<a id="sym-1111372"></a>

## UE::UMG::SBindWidgetView::HandleGenerateRow

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 260 · function

```
TSharedRef<ITableRow> UE::UMG::SBindWidgetView::HandleGenerateRow(FBindWidgetListEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 260–280

```
262 Если (Entry->EntryType == FBindWidgetListEntry::EEntryType::Category)
264   Возвращает SNew(STableRow<FBindWidgetListEntryPtr>, OwnerTable) .Style(FAppStyle::Get(), "UMGEditor.PaletteHeader") .Padding(5.0f) .ShowSelection(false) [ SNew(STextBlock) .TransformPolicy(ETextTransformPolicy::ToUpper) .Text(Entry->CategoryName) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) ]
275 Иначе
277   Возвращает SNew(SBindWidgetListRow, OwnerTable) .Entry(Entry)
```

<a id="sym-1111373"></a>

## UE::UMG::SBindWidgetView::HandleGetChildren

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 282 · function

```
void UE::UMG::SBindWidgetView::HandleGetChildren(FBindWidgetListEntryPtr Parent,TArray<FBindWidgetListEntryPtr> & FilteredChildren)
```

AST · строки 282–294

```
284 Если (Parent->EntryType == FBindWidgetListEntry::EEntryType::Category)
286   Перебор — for(const FBindWidgetListEntryPtr& Data : AllSourceData)
288     Если (Data->EntryType == FBindWidgetListEntry::EEntryType::Binding && Data->BindingType == Parent->BindingType)
290       Вызывает FilteredChildren.Add(Data)
```

<a id="sym-1111374"></a>

## UE::UMG::SBindWidgetView::OnContextMenuOpening

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 296 · function

```
TSharedPtr<SWidget> UE::UMG::SBindWidgetView::OnContextMenuOpening()
```

AST · строки 296–310

```
298 Объявляет — const TArray<FBindWidgetListEntryPtr> CurSelectedItems = GetSelectedItems();
299 Если (CurSelectedItems.Num() != 1)
301   Возвращает TSharedPtr<SWidget>()
304 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
305 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
307 Вызывает MenuBuilder.AddMenuEntry(FBindWidgetCommands::Get().GotoNativeVarDefinition)
309 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1111375"></a>

## UE::UMG::SBindWidgetView::OnIsSelectableOrNavigable

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 312 · function

```
bool UE::UMG::SBindWidgetView::OnIsSelectableOrNavigable(FBindWidgetListEntryPtr InItem) const
```

Результат определяет оператор == для левого операнда InItem->EntryType и правого операнда FBindWidgetListEntry::EEntryType::Binding.

AST · строки 312–315

```
314 Возвращает InItem->EntryType == FBindWidgetListEntry::EEntryType::Binding
```

<a id="sym-1111376"></a>

## UE::UMG::SBindWidgetView::GotoNativeCodeVarDefinition

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 317 · function

```
void UE::UMG::SBindWidgetView::GotoNativeCodeVarDefinition()
```

AST · строки 317–328

```
319 Объявляет — const TArray<FBindWidgetListEntryPtr> CurSelectedItems = GetSelectedItems();
320 Если (CurSelectedItems.Num() == 1)
322   Если (CurSelectedItems[0]->Property && FSourceCodeNavigation::CanNavigateToProperty(CurSelectedItems[0]->Property))
325     Вызывает FSourceCodeNavigation::NavigateToProperty(CurSelectedItems[0]->Property)
```

<a id="sym-1111377"></a>

## UE::UMG::GetAllSourceWidgets

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 337 · function

```
TArray<UWidget * > UE::UMG::GetAllSourceWidgets(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 337–352

```
339 Объявляет — TArray<UWidget*> Widgets;
340 Объявляет — UWidgetBlueprint* WidgetBPToScan = WidgetBlueprint;
341 Цикл с условием — while (WidgetBPToScan != nullptr)
343   Записывает в Widgets значение WidgetBPToScan->GetAllSourceWidgets()
344   Если (Widgets.Num() != 0)
346     Выходит из ближайшего цикла или switch — break;
349   Записывает в WidgetBPToScan значение WidgetBPToScan->ParentClass && WidgetBPToScan->ParentClass->ClassGeneratedBy ? Cast<UWidgetBlueprint>(WidgetBPToScan->ParentClass->ClassGeneratedBy) : nullptr
351 Возвращает Widgets
```

<a id="sym-1111378"></a>

## UE::UMG::GetAllSourceWidgetAnimations

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 355 · function

```
TArray<UWidgetAnimation * > UE::UMG::GetAllSourceWidgetAnimations(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 355–365

```
357 Объявляет — TArray<UWidgetAnimation*> WidgetAnimations;
358 Объявляет — UWidgetBlueprint* WidgetBPToScan = WidgetBlueprint;
359 Цикл с условием — while (WidgetBPToScan != nullptr)
361   Вызывает WidgetAnimations.Append(WidgetBPToScan->Animations)
362   Записывает в WidgetBPToScan значение WidgetBPToScan->ParentClass && WidgetBPToScan->ParentClass->ClassGeneratedBy ? Cast<UWidgetBlueprint>(WidgetBPToScan->ParentClass->ClassGeneratedBy) : nullptr
364 Возвращает WidgetAnimations
```

<a id="sym-1111379"></a>

## UE::UMG::BuildSourceDataList

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 368 · function

```
TArray<FBindWidgetListEntryPtr> UE::UMG::BuildSourceDataList(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 368–423

```
370 Объявляет — TArray<FBindWidgetListEntryPtr> Result;
372 Объявляет — UWidgetBlueprint* WidgetBlueprint = CastChecked<UWidgetBlueprint>(InBlueprintEditor->GetBlueprintObj());
373 Объявляет — TArray<UWidget*> AllWidgets = GetAllSourceWidgets(WidgetBlueprint);
374 Объявляет — TArray<UWidgetAnimation*> AllWidgetAnimations = GetAllSourceWidgetAnimations(WidgetBlueprint);
376 Перебор — for (FObjectProperty* WidgetProperty : TFieldRange<FObjectProperty>(WidgetBlueprint->ParentClass, EFieldIterationFlags::IncludeSuper))
378   Если (WidgetProperty->PropertyClass->IsChildOf(UWidget::StaticClass()))
380     Объявляет — bool bIsOptional = false;
381     Если (FWidgetBlueprintEditorUtils::IsBindWidgetProperty(WidgetProperty, bIsOptional))
383       Объявляет — TSharedRef<FBindWidgetListEntry> Ref = MakeShared<FBindWidgetListEntry>();
384       Записывает в Ref->Property значение WidgetProperty
385       Записывает в Ref->bIsOptional значение bIsOptional
386       Записывает в Ref->EntryType значение FBindWidgetListEntry::EEntryType::Binding
387       Записывает в Ref->BindingType значение FBindWidgetListEntry::EBindingType::Widget
389       Объявляет — int32 FoundIndex = AllWidgets.IndexOfByPredicate([WidgetProperty](UWidget* Widget){ return Widget->GetFName() == WidgetProperty->GetFName();});
390       Записывает в Ref->bIsBound значение FoundIndex != INDEX_NONE
391       Если (Ref->bIsBound)
393         Записывает в Ref->bIsCorrectClass значение AllWidgets[FoundIndex]->IsA(WidgetProperty->PropertyClass)
396       Вызывает Result.Add(Ref)
399   Иначе
399     Если (WidgetProperty->PropertyClass->IsChildOf(UWidgetAnimation::StaticClass()))
401       Объявляет — bool bIsOptional = false;
402       Если (FWidgetBlueprintEditorUtils::IsBindWidgetAnimProperty(WidgetProperty, bIsOptional))
404         Объявляет — TSharedRef<FBindWidgetListEntry> Ref = MakeShared<FBindWidgetListEntry>();
405         Записывает в Ref->Property значение WidgetProperty
406         Записывает в Ref->bIsOptional значение bIsOptional
407         Записывает в Ref->EntryType значение FBindWidgetListEntry::EEntryType::Binding
408         Записывает в Ref->BindingType значение FBindWidgetListEntry::EBindingType::Animation
410         Объявляет — int32 FoundIndex = AllWidgetAnimations.IndexOfByPredicate([WidgetProperty](UWidgetAnimation* Widget) { return Widget->GetFName() == WidgetProperty->GetFName(); });
411         Записывает в Ref->bIsBound значение FoundIndex != INDEX_NONE
412         Если (Ref->bIsBound)
414           Записывает в Ref->bIsCorrectClass значение AllWidgetAnimations[FoundIndex]->IsA(WidgetProperty->PropertyClass)
417         Вызывает Result.Add(Ref)
422 Возвращает Result
```

<a id="sym-1111380"></a>

## UE::UMG::BuildSourceDataList::__anon22ce6eaa0102

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 389 · function

```
UE::UMG::BuildSourceDataList::__anon22ce6eaa0102(UWidget* Widget)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [WidgetProperty]
389 Возвращает Widget->GetFName() == WidgetProperty->GetFName()
```

<a id="sym-1111381"></a>

## UE::UMG::BuildSourceDataList::__anon22ce6eaa0202

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 410 · function

```
UE::UMG::BuildSourceDataList::__anon22ce6eaa0202(UWidgetAnimation* Widget)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — [WidgetProperty]
410 Возвращает Widget->GetFName() == WidgetProperty->GetFName()
```

<a id="sym-1111382"></a>

## UE::UMG::GetWidgetBlueprint

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 426 · function

```
UWidgetBlueprint * UE::UMG::GetWidgetBlueprint(TWeakPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 426–433

```
428 Если (TSharedPtr<FWidgetBlueprintEditor> Pin = InBlueprintEditor.Pin())
430   Возвращает CastChecked<UWidgetBlueprint>(Pin->GetBlueprintObj())
432 Возвращает nullptr
```

<a id="sym-1111383"></a>

## SBindWidgetView::Construct

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 439 · function

```
void SBindWidgetView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 439–464

```
441 Записывает в BlueprintEditor значение InBlueprintEditor
442 Записывает в bRefreshRequested значение false
445 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &SBindWidgetView::HandleObjectsReplaced)
447 Объявляет — UWidgetBlueprint* Blueprint = CastChecked<UWidgetBlueprint>(InBlueprintEditor->GetBlueprintObj());
448 Вызывает Blueprint->OnChanged().AddRaw(this, &SBindWidgetView::HandleBlueprintChanged)
449 Вызывает Blueprint->OnCompiled().AddRaw(this, &SBindWidgetView::HandleBlueprintChanged)
451 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBrush")) [ SAssignNew(ListView, UE::UMG::SBindWidgetView, UE::UMG::BuildSourceDataList(InBlueprintEditor)) ] ] ]
```

<a id="sym-1111384"></a>

## SBindWidgetView::~SBindWidgetView

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 467 · function

```
SBindWidgetView::~SBindWidgetView()
```

AST · строки 467–476

```
469 Если (UWidgetBlueprint* Blueprint = UE::UMG::GetWidgetBlueprint(BlueprintEditor))
471   Вызывает Blueprint->OnChanged().RemoveAll(this)
472   Вызывает Blueprint->OnCompiled().RemoveAll(this)
475 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1111385"></a>

## SBindWidgetView::Tick

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 479 · function

```
void SBindWidgetView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 479–491

```
481 Если (bRefreshRequested)
483   Объявляет — TSharedPtr<UE::UMG::SBindWidgetView> ListViewPin = ListView.Pin();
484   Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPin = BlueprintEditor.Pin();
485   Если (ListViewPin && BlueprintEditorPin)
487     Вызывает ListViewPin->SetSourceData(UE::UMG::BuildSourceDataList(BlueprintEditorPin))
489   Записывает в bRefreshRequested значение false
```

<a id="sym-1111386"></a>

## SBindWidgetView::HandleObjectsReplaced

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 494 · function

```
void SBindWidgetView::HandleObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 494–506

```
496 Если (!bRefreshRequested)
498   Перебор — for (const auto& Entry : ReplacementMap)
500     Если (Entry.Key->IsA<UVisual>())
502       Записывает в bRefreshRequested значение true
```

<a id="sym-1111387"></a>

## SBindWidgetView::HandleBlueprintChanged

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.cpp, строка 509 · function

```
void SBindWidgetView::HandleBlueprintChanged(UBlueprint * InBlueprint)
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–512

```
511 Записывает в bRefreshRequested значение true
```

<a id="sym-1111388"></a>

## FBindWidgetCommands::FBindWidgetCommands

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 27 · function

```
FBindWidgetCommands::FBindWidgetCommands()
```

AST · строки 27–30

```
28 Инициализирует — : TCommands<FBindWidgetCommands>(TEXT("BindWidget"), NSLOCTEXT("Contexts", "Bind Widget", "Bind Widget"), NAME_None, FAppStyle::GetAppStyleSetName())
29 Пустое тело функции.
```

<a id="sym-1111389"></a>

## FBindWidgetCommands::RegisterCommands

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 33 · prototype

```
void FBindWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111363)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1111390"></a>

## SBindWidgetView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 44 · function

```
SBindWidgetView::SLATE_BEGIN_ARGS(SBindWidgetView)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1111391"></a>

## SBindWidgetView::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 45 · prototype

```
SBindWidgetView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1111392"></a>

## SBindWidgetView::~SBindWidgetView

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 48 · prototype

```
SBindWidgetView::~SBindWidgetView()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111384)

<a id="sym-1111393"></a>

## SBindWidgetView::Tick

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 50 · prototype

```
void SBindWidgetView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111385)

<a id="sym-1111394"></a>

## SBindWidgetView::HandleBlueprintChanged

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 53 · prototype

```
void SBindWidgetView::HandleBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111387)

<a id="sym-1111395"></a>

## SBindWidgetView::HandleObjectsReplaced

Source/Editor/UMGEditor/Private/Widgets/SBindWidgetView.h, строка 54 · prototype

```
void SBindWidgetView::HandleObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111386)

<a id="sym-1111396"></a>

## UE::FieldNotification::Private::GetPinClass

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.cpp, строка 35 · function

```
UClass * UE::FieldNotification::Private::GetPinClass(UEdGraphPin * Pin)
```

AST · строки 35–94

```
37 Если (Pin == nullptr)
39   Возвращает nullptr
41 Вызывает check(Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
43 Объявляет — UClass* PinClass = nullptr;
44 Если (UClass* DefaultClass = Cast<UClass>(Pin->DefaultObject))
46   Записывает в PinClass значение DefaultClass
48 Иначе
50   Записывает в PinClass значение FBlueprintEditorUtils::FindBlueprintForNodeChecked(Pin->GetOwningNode())->GeneratedClass
53 Объявляет — UClass* BaseClass = Cast<UClass>(Pin->PinType.PinSubCategoryObject.Get());
54 Если (!PinClass || !PinClass->IsChildOf(BaseClass))
56   Записывает в PinClass значение BaseClass
59 Если (Pin->LinkedTo.Num() > 0)
61   Объявляет — UClass* CommonInputClass = nullptr;
62   Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
64     Объявляет — const FEdGraphPinType& LinkedPinType = LinkedPin->PinType;
66     Объявляет — UClass* LinkClass = Cast<UClass>(LinkedPinType.PinSubCategoryObject.Get());
67     Если (LinkClass == nullptr && LinkedPinType.PinSubCategory == UEdGraphSchema_K2::PSC_Self)
69       Если (UK2Node* K2Node = Cast<UK2Node>(LinkedPin->GetOwningNode()))
71         Записывает в LinkClass значение K2Node->GetBlueprint()->GeneratedClass
75     Если (LinkClass != nullptr)
77       Если (CommonInputClass != nullptr)
79         Цикл с условием — while (!LinkClass->IsChildOf(CommonInputClass))
81           Записывает в CommonInputClass значение CommonInputClass->GetSuperClass()
84       Иначе
86         Записывает в CommonInputClass значение LinkClass
91   Записывает в PinClass значение CommonInputClass
93 Возвращает PinClass
```

<a id="sym-1111397"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::Construct

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.cpp, строка 101 · function

```
void UE::FieldNotification::SFieldNotificationGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 101–105

```
103 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
104 Записывает в OnSetValue значение InArgs._OnSetValue
```

<a id="sym-1111398"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::GetDefaultValueWidget

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.cpp, строка 108 · function

```
TSharedRef<SWidget> UE::FieldNotification::SFieldNotificationGraphPin::GetDefaultValueWidget()
```

AST · строки 108–128

```
110 Объявляет — UEdGraphPin* SelfPin = GraphPinObj->GetOwningNode()->FindPin(UEdGraphSchema_K2::PSC_Self);
111 Если (UK2Node_CallFunction* CallFunction = Cast<UK2Node_CallFunction>(GraphPinObj->GetOwningNode()))
113   Если (UFunction* Function = CallFunction->GetTargetFunction())
115     Объявляет — const FString& PinName = Function->GetMetaData("FieldNotifyInterfaceParam");
116     Если (PinName.Len() != 0)
118       Записывает в SelfPin значение GraphPinObj->GetOwningNode()->FindPin(*PinName)
123 Возвращает SNew(SFieldNotificationPicker) .Value(this, &SFieldNotificationGraphPin::GetValue) .OnValueChanged(this, &SFieldNotificationGraphPin::SetValue) .FromClass_Static(Private::GetPinClass, SelfPin) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-1111399"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::GetValue

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.cpp, строка 131 · function

```
FFieldNotificationId UE::FieldNotification::SFieldNotificationGraphPin::GetValue() const
```

AST · строки 131–139

```
133 Объявляет — FFieldNotificationId Result;
134 Если (!GraphPinObj->GetDefaultAsString().IsEmpty())
136   Вызывает FFieldNotificationId::StaticStruct()->ImportText(*GraphPinObj->GetDefaultAsString(), &Result, nullptr, EPropertyPortFlags::PPF_None, GLog, FFieldNotificationId::StaticStruct()->GetName())
138 Возвращает Result
```

<a id="sym-1111400"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::SetValue

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.cpp, строка 142 · function

```
void UE::FieldNotification::SFieldNotificationGraphPin::SetValue(FFieldNotificationId NewValue)
```

AST · строки 142–147

```
144 Объявляет — FString ValueString;
145 Вызывает FFieldNotificationId::StaticStruct()->ExportText(ValueString, &NewValue, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
146 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString)
```

<a id="sym-1111401"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::DECLARE_DELEGATE_OneParam

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.h, строка 20 · prototype

```
UE::FieldNotification::SFieldNotificationGraphPin::DECLARE_DELEGATE_OneParam(FFieldNotificationGraphPinSetValue,FFieldNotificationId)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FFieldNotificationGraphPinSetValue,FFieldNotificationId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1111402"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.h, строка 22 · function

```
UE::FieldNotification::SFieldNotificationGraphPin::SLATE_BEGIN_ARGS(SFieldNotificationGraphPin)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1111403"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::SLATE_EVENT

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.h, строка 23 · prototype

```
UE::FieldNotification::SFieldNotificationGraphPin::SLATE_EVENT(FFieldNotificationGraphPinSetValue,OnSetValue)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1111404"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::GetDefaultValueWidget

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::FieldNotification::SFieldNotificationGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111398)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1111405"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::GetValue

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.h, строка 33 · prototype

```
FFieldNotificationId UE::FieldNotification::SFieldNotificationGraphPin::GetValue() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111399)

<a id="sym-1111406"></a>

## UE::FieldNotification::SFieldNotificationGraphPin::SetValue

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationGraphPin.h, строка 34 · prototype

```
void UE::FieldNotification::SFieldNotificationGraphPin::SetValue(FFieldNotificationId NewValue)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111400)

<a id="sym-1111407"></a>

## UE::FieldNotification::SFieldNotificationPicker::Construct

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 19 · function

```
void UE::FieldNotification::SFieldNotificationPicker::Construct(const FArguments & InArgs)
```

AST · строки 19–39

```
21 Записывает в FromClassAttribute значение InArgs._FromClass
22 Записывает в ValueAttribute значение InArgs._Value
23 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
25 Вызывает FieldNotificationIdsSource.Reset()
26 Операция — ChildSlot [ SAssignNew(PickerBox, SComboBox<TSharedPtr<FFieldNotificationId>>) .OptionsSource(&FieldNotificationIdsSource) .OnSelectionChanged(this, &SFieldNotificationPicker::HandleComboBoxChanged) .OnGenerateWidget(this, &SFieldNotificationPicker::HandleGenerateWidget) .OnComboBoxOpening(this, &SFieldNotificationPicker::HandleComboOpening) .Content() [ SNew(STextBlock) .Text(this, &SFieldNotificationPicker::HandleComboBoxValueAsText) ] ]
```

<a id="sym-1111408"></a>

## UE::FieldNotification::SFieldNotificationPicker::GetCurrentValue

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 42 · function

```
FFieldNotificationId UE::FieldNotification::SFieldNotificationPicker::GetCurrentValue() const
```

AST · строки 42–45

```
44 Возвращает ValueAttribute.Get(FFieldNotificationId())
```

<a id="sym-1111409"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxChanged

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 48 · function

```
void UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxChanged(TSharedPtr<FFieldNotificationId> InItem,ESelectInfo::Type InSeletionInfo)
```

AST · строки 48–59

```
50 Объявляет — FFieldNotificationId NewItem = InItem ? *InItem.Get() : FFieldNotificationId();
51 Если (NewItem != GetCurrentValue())
53   Если (!ValueAttribute.IsBound())
55     Вызывает ValueAttribute.Set(NewItem)
57   Вызывает OnValueChangedDelegate.ExecuteIfBound(NewItem)
```

<a id="sym-1111410"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleGenerateWidget

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 62 · function

```
TSharedRef<SWidget> UE::FieldNotification::SFieldNotificationPicker::HandleGenerateWidget(TSharedPtr<FFieldNotificationId> InItem)
```

AST · строки 62–66

```
64 Возвращает SNew(STextBlock) .Text(InItem ? FText::FromName(InItem->GetFieldName()) : FText::GetEmpty())
```

<a id="sym-1111411"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 69 · function

```
void UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening()
```

AST · строки 69–103

```
71 Вызывает FieldNotificationIdsSource.Reset()
72 Если (UClass* Class = FromClassAttribute.Get(nullptr))
74   Объявляет — TScriptInterface<INotifyFieldValueChanged> ScriptObject = Class->GetDefaultObject();
75   Если (ScriptObject.GetInterface() && ScriptObject.GetObject())
77     Объявляет — SFieldNotificationPicker* Self = this;
78     Объявляет — const UE::FieldNotification::IClassDescriptor& Descriptor = ScriptObject->GetFieldNotificationDescriptor();
79     Вызывает Descriptor.ForEachField(Class, [Self](const FFieldId& Id) ->bool { Self->FieldNotificationIdsSource.Add(MakeShared<FFieldNotificationId>(Id.GetName())); return true; })
86   Если (FieldNotificationIdsSource.Num())
88     Вызывает FieldNotificationIdsSource.Sort([](const TSharedPtr<FFieldNotificationId>& A, const TSharedPtr<FFieldNotificationId>& B) { return A->GetFieldName().LexicalLess(B->GetFieldName()); })
92     Объявляет — FFieldNotificationId CurrentValue = GetCurrentValue();
93     Объявляет — const TSharedPtr<FFieldNotificationId>* FoundValue = FieldNotificationIdsSource.FindByPredicate([CurrentValue](const TSharedPtr<FFieldNotificationId>& Other) { return Other->GetFieldName() == CurrentValue.GetFieldName(); });
97     Если (FoundValue)
99       Вызывает PickerBox->SetSelectedItem(*FoundValue)
```

<a id="sym-1111412"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening::__anon73bd32770102

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 80 · function

```
bool UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening::__anon73bd32770102(const FFieldId& Id)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [Self]
81 Вызывает Self->FieldNotificationIdsSource.Add(MakeShared<FFieldNotificationId>(Id.GetName()))
82 Возвращает true
```

<a id="sym-1111413"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening::__anon73bd32770202

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 89 · function

```
UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening::__anon73bd32770202(const TSharedPtr<FFieldNotificationId>& A, const TSharedPtr<FFieldNotificationId>& B)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает A->GetFieldName().LexicalLess(B->GetFieldName())
```

<a id="sym-1111414"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening::__anon73bd32770302

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 94 · function

```
UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening::__anon73bd32770302(const TSharedPtr<FFieldNotificationId>& Other)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [CurrentValue]
95 Возвращает Other->GetFieldName() == CurrentValue.GetFieldName()
```

<a id="sym-1111415"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxValueAsText

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.cpp, строка 106 · function

```
FText UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxValueAsText() const
```

AST · строки 106–109

```
108 Возвращает FText::FromName(GetCurrentValue().GetFieldName())
```

<a id="sym-1111416"></a>

## UE::FieldNotification::SFieldNotificationPicker::DECLARE_DELEGATE_OneParam

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 36 · prototype

```
UE::FieldNotification::SFieldNotificationPicker::DECLARE_DELEGATE_OneParam(FOnValueChanged,FFieldNotificationId)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FFieldNotificationId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1111417"></a>

## UE::FieldNotification::SFieldNotificationPicker::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 38 · function

```
UE::FieldNotification::SFieldNotificationPicker::SLATE_BEGIN_ARGS(SFieldNotificationPicker)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-1111418"></a>

## UE::FieldNotification::SFieldNotificationPicker::SLATE_ATTRIBUTE

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 40 · prototype

```
UE::FieldNotification::SFieldNotificationPicker::SLATE_ATTRIBUTE(FFieldNotificationId,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1111419"></a>

## UE::FieldNotification::SFieldNotificationPicker::GetCurrentValue

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 48 · prototype

```
FFieldNotificationId UE::FieldNotification::SFieldNotificationPicker::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111408)

<a id="sym-1111420"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxChanged

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 51 · prototype

```
void UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxChanged(TSharedPtr<FFieldNotificationId> InItem,ESelectInfo::Type InSeletionInfo)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111409)

<a id="sym-1111421"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleGenerateWidget

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 52 · prototype

```
TSharedRef<SWidget> UE::FieldNotification::SFieldNotificationPicker::HandleGenerateWidget(TSharedPtr<FFieldNotificationId> InItem)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111410)

<a id="sym-1111422"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 53 · prototype

```
void UE::FieldNotification::SFieldNotificationPicker::HandleComboOpening()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111411)

<a id="sym-1111423"></a>

## UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxValueAsText

Source/Editor/UMGEditor/Private/Widgets/SFieldNotificationPicker.h, строка 54 · prototype

```
FText UE::FieldNotification::SFieldNotificationPicker::HandleComboBoxValueAsText() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111415)

<a id="sym-1111424"></a>

## SGraphNodeCreateWidget::CreatePinWidget

Source/Editor/UMGEditor/Private/Widgets/SGraphNodeCreateWidget.cpp, строка 15 · function

```
TSharedPtr<SGraphPin> SGraphNodeCreateWidget::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 15–27

```
17 Объявляет — UK2Node_CreateWidget* CreateWidgetNode = CastChecked<UK2Node_CreateWidget>(GraphNode);
18 Объявляет — UEdGraphPin* ClassPin = CreateWidgetNode->GetClassPin();
19 Если ((ClassPin == Pin) && (!ClassPin->bHidden || (ClassPin->LinkedTo.Num() > 0)))
21   Объявляет — TSharedPtr<SGraphPinClass> NewPin = SNew(SGraphPinClass, ClassPin);
22   Вызывает check(NewPin.IsValid())
23   Вызывает NewPin->SetAllowAbstractClasses(false)
24   Возвращает NewPin
26 Возвращает SGraphNodeK2Default::CreatePinWidget(Pin)
```

<a id="sym-1111425"></a>

## SGraphNodeCreateWidget::CreatePinWidget

Source/Editor/UMGEditor/Private/Widgets/SGraphNodeCreateWidget.h, строка 15 · prototype

```
TSharedPtr<SGraphPin> SGraphNodeCreateWidget::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111424)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1111426"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationMode.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWidgetBlueprintModeTransition,class FWidgetBlueprintApplicationMode &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWidgetBlueprintModeTransition,class FWidgetBlueprintApplicationMode &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1111427"></a>

## FWidgetBlueprintApplicationMode::FWidgetBlueprintApplicationMode

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationMode.h, строка 22 · prototype

```
UE_API FWidgetBlueprintApplicationMode::FWidgetBlueprintApplicationMode(TSharedPtr<class FWidgetBlueprintEditor> InWidgetEditor,FName InModeName)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109011)

<a id="sym-1111428"></a>

## FWidgetBlueprintApplicationMode::PreDeactivateMode

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationMode.h, строка 25 · prototype

```
UE_API void FWidgetBlueprintApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109012)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1111429"></a>

## FWidgetBlueprintApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationMode.h, строка 26 · prototype

```
UE_API void FWidgetBlueprintApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109013)

<a id="sym-1111430"></a>

## FWidgetBlueprintApplicationMode::GetBlueprintEditor

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationMode.h, строка 36 · prototype

```
UE_API TSharedPtr<class FWidgetBlueprintEditor> FWidgetBlueprintApplicationMode::GetBlueprintEditor() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109015)

<a id="sym-1111431"></a>

## FWidgetBlueprintApplicationMode::GetBlueprint

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationMode.h, строка 37 · prototype

```
UE_API UWidgetBlueprint * FWidgetBlueprintApplicationMode::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109014)

<a id="sym-1111432"></a>

## FWidgetBlueprintApplicationModes::GetLocalizedMode

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationModes.h, строка 24 · prototype

```
UE_API FText FWidgetBlueprintApplicationModes::GetLocalizedMode(const FName InMode)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109016)

<a id="sym-1111433"></a>

## FWidgetBlueprintApplicationModes::IsDebugModeEnabled

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationModes.h, строка 27 · prototype

```
UE_API bool FWidgetBlueprintApplicationModes::IsDebugModeEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1111434"></a>

## FWidgetBlueprintApplicationModes::IsPreviewModeEnabled

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationModes.h, строка 28 · prototype

```
UE_API bool FWidgetBlueprintApplicationModes::IsPreviewModeEnabled()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109017)

<a id="sym-1111435"></a>

## FWidgetBlueprintApplicationModes::FWidgetBlueprintApplicationModes

Source/Editor/UMGEditor/Public/BlueprintModes/WidgetBlueprintApplicationModes.h, строка 31 · prototype

```
FWidgetBlueprintApplicationModes::FWidgetBlueprintApplicationModes()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1111436"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 33 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal(FText,FGetHighlightTextDelegate)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetHighlightTextDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1111437"></a>

## FAssetThumbnailWidgetSettings::ToThumbnailConfig

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 79 · prototype

```
UE_API FAssetThumbnailConfig FAssetThumbnailWidgetSettings::ToThumbnailConfig() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109039)

<a id="sym-1111438"></a>

## FAssetThumbnailWidgetSettings::FAssetThumbnailWidgetSettings

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 82 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAssetThumbnailWidgetSettings::FAssetThumbnailWidgetSettings()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111439"></a>

## FAssetThumbnailWidgetSettings::FAssetThumbnailWidgetSettings

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 83 · prototype

```
FAssetThumbnailWidgetSettings::FAssetThumbnailWidgetSettings(const FAssetThumbnailWidgetSettings &)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111440"></a>

## FAssetThumbnailWidgetSettings::operator =

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 84 · prototype

```
FAssetThumbnailWidgetSettings & FAssetThumbnailWidgetSettings::operator =(const FAssetThumbnailWidgetSettings &)
```

Явное объявление · строки 84–84

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1111441"></a>

## FAssetThumbnailWidgetSettings::FAssetThumbnailWidgetSettings

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 85 · prototype

```
FAssetThumbnailWidgetSettings::FAssetThumbnailWidgetSettings(FAssetThumbnailWidgetSettings &&)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111442"></a>

## FAssetThumbnailWidgetSettings::operator =

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 86 · prototype

```
FAssetThumbnailWidgetSettings & FAssetThumbnailWidgetSettings::operator =(FAssetThumbnailWidgetSettings &&)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1111443"></a>

## UAssetThumbnailWidget::SetThumbnailSettings

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 98 · prototype

```
UE_API void UAssetThumbnailWidget::SetThumbnailSettings(const FAssetThumbnailWidgetSettings & InThumbnailSettings)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109041)

<a id="sym-1111444"></a>

## UAssetThumbnailWidget::GetThumbnailSettings

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 99 · function

```
FAssetThumbnailWidgetSettings UAssetThumbnailWidget::GetThumbnailSettings() const
```

AST · строки 99–99

```
99 Возвращает ThumbnailSettings
```

<a id="sym-1111445"></a>

## UAssetThumbnailWidget::SetAsset

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 102 · prototype

```
UE_API void UAssetThumbnailWidget::SetAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109042)

<a id="sym-1111446"></a>

## UAssetThumbnailWidget::SetAssetByObject

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 104 · prototype

```
UE_API void UAssetThumbnailWidget::SetAssetByObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109043)

<a id="sym-1111447"></a>

## UAssetThumbnailWidget::SetResolution

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 108 · prototype

```
UE_API void UAssetThumbnailWidget::SetResolution(const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109044)

Комментарий исходника

```
Sets the resolution for the rendered thumbnail.
```

<a id="sym-1111448"></a>

## UAssetThumbnailWidget::GetResolution

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 112 · function

```
FIntPoint UAssetThumbnailWidget::GetResolution() const
```

AST · строки 112–112

```
112 Возвращает Resolution
```

<a id="sym-1111449"></a>

## UAssetThumbnailWidget::SynchronizeProperties

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 115 · prototype

```
UE_API void UAssetThumbnailWidget::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109045)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1111450"></a>

## UAssetThumbnailWidget::ReleaseSlateResources

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 116 · prototype

```
UE_API void UAssetThumbnailWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109046)

<a id="sym-1111451"></a>

## UAssetThumbnailWidget::RebuildWidget

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 117 · prototype

```
UE_API TSharedRef<SWidget> UAssetThumbnailWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109047)

<a id="sym-1111452"></a>

## UAssetThumbnailWidget::GetPaletteCategory

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 118 · prototype

```
UE_API const FText UAssetThumbnailWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109048)

<a id="sym-1111453"></a>

## UAssetThumbnailWidget::UpdateNativeAssetThumbnailWidget

Source/Editor/UMGEditor/Public/Components/AssetThumbnailWidget.h, строка 142 · prototype

```
UE_API void UAssetThumbnailWidget::UpdateNativeAssetThumbnailWidget()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109049)

Комментарий исходника

```
Updates or creates ThumbnailRenderer and sets the contents of DisplayedWidget.
```

<a id="sym-1111454"></a>

## IBlueprintWidgetCustomizationExtender::~IBlueprintWidgetCustomizationExtender

Source/Editor/UMGEditor/Public/Customizations/IBlueprintWidgetCustomizationExtender.h, строка 17 · prototype

```
IBlueprintWidgetCustomizationExtender::~IBlueprintWidgetCustomizationExtender()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111455"></a>

## IBlueprintWidgetCustomizationExtender::CustomizeDetails

Source/Editor/UMGEditor/Public/Customizations/IBlueprintWidgetCustomizationExtender.h, строка 25 · prototype

```
void IBlueprintWidgetCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111456"></a>

## SDesignSurface::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 38 · function

```
SDesignSurface::SLATE_BEGIN_ARGS(SDesignSurface)
```

AST · строки 38–40

```
39 Инициализирует — : _AllowContinousZoomInterpolation(false)
40 Пустое тело функции.
```

<a id="sym-1111457"></a>

## SDesignSurface::SLATE_DEFAULT_SLOT

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 43 · prototype

```
SDesignSurface::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this designers content (optional)
```

<a id="sym-1111458"></a>

## SDesignSurface::Tick

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 51 · prototype

```
UE_API void SDesignSurface::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109334)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1111459"></a>

## SDesignSurface::OnCursorQuery

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 52 · prototype

```
UE_API FCursorReply SDesignSurface::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109335)

<a id="sym-1111460"></a>

## SDesignSurface::OnMouseButtonDown

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 53 · prototype

```
UE_API FReply SDesignSurface::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109338)

<a id="sym-1111461"></a>

## SDesignSurface::OnMouseButtonUp

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 54 · prototype

```
UE_API FReply SDesignSurface::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109339)

<a id="sym-1111462"></a>

## SDesignSurface::OnMouseMove

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 55 · prototype

```
UE_API FReply SDesignSurface::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109340)

<a id="sym-1111463"></a>

## SDesignSurface::OnMouseWheel

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 56 · prototype

```
UE_API FReply SDesignSurface::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109341)

<a id="sym-1111464"></a>

## SDesignSurface::OnTouchGesture

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 57 · prototype

```
UE_API FReply SDesignSurface::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109342)

<a id="sym-1111465"></a>

## SDesignSurface::OnTouchEnded

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 58 · prototype

```
UE_API FReply SDesignSurface::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109343)

<a id="sym-1111466"></a>

## SDesignSurface::OnPaint

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 59 · prototype

```
UE_API int32 SDesignSurface::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109336)

<a id="sym-1111467"></a>

## SDesignSurface::SupportsKeyboardFocus

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 60 · function

```
bool SDesignSurface::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1111468"></a>

## SDesignSurface::GetZoomAmount

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 64 · prototype

```
UE_API float SDesignSurface::GetZoomAmount() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109345)

Комментарий исходника

```
Gets the current zoom factor.
```

<a id="sym-1111469"></a>

## SDesignSurface::GraphCoordToPanelCoord

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 66 · prototype

```
UE_API FVector2D SDesignSurface::GraphCoordToPanelCoord(const FVector2D & GraphSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109356)

<a id="sym-1111470"></a>

## SDesignSurface::PanelCoordToGraphCoord

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 67 · prototype

```
UE_API FVector2D SDesignSurface::PanelCoordToGraphCoord(const FVector2D & PanelSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109357)

<a id="sym-1111471"></a>

## SDesignSurface::OnPaintBackground

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 70 · prototype

```
UE_API void SDesignSurface::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109337)

<a id="sym-1111472"></a>

## SDesignSurface::PaintBackgroundAsLines

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 72 · prototype

```
UE_API void SDesignSurface::PaintBackgroundAsLines(const FSlateBrush * BackgroundImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109360)

<a id="sym-1111473"></a>

## SDesignSurface::ChangeZoomLevel

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 74 · prototype

```
UE_API void SDesignSurface::ChangeZoomLevel(int32 ZoomLevelDelta,const FVector2D & WidgetSpaceZoomOrigin,bool bOverrideZoomLimiting)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109346)

<a id="sym-1111474"></a>

## SDesignSurface::PostChangedZoom

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 76 · prototype

```
UE_API void SDesignSurface::PostChangedZoom()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109348)

<a id="sym-1111475"></a>

## SDesignSurface::ScrollToLocation

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 78 · prototype

```
UE_API bool SDesignSurface::ScrollToLocation(const FGeometry & MyGeometry,FVector2D DesiredCenterPosition,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109349)

<a id="sym-1111476"></a>

## SDesignSurface::ZoomToLocation

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 80 · prototype

```
UE_API bool SDesignSurface::ZoomToLocation(const FVector2D & CurrentSizeWithoutZoom,const FVector2D & DesiredSize,bool bDoneScrolling)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109350)

<a id="sym-1111477"></a>

## SDesignSurface::ZoomToFit

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 82 · prototype

```
UE_API void SDesignSurface::ZoomToFit(bool bInstantZoom)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109351)

<a id="sym-1111478"></a>

## SDesignSurface::GetZoomText

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 84 · prototype

```
UE_API FText SDesignSurface::GetZoomText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109352)

<a id="sym-1111479"></a>

## SDesignSurface::GetZoomTextColorAndOpacity

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 85 · prototype

```
UE_API FSlateColor SDesignSurface::GetZoomTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109353)

<a id="sym-1111480"></a>

## SDesignSurface::GetViewOffset

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 87 · prototype

```
UE_API FVector2D SDesignSurface::GetViewOffset() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109355)

<a id="sym-1111481"></a>

## SDesignSurface::ComputeSensibleBounds

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 89 · prototype

```
UE_API FSlateRect SDesignSurface::ComputeSensibleBounds() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109347)

<a id="sym-1111482"></a>

## SDesignSurface::ComputeAreaBounds

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 92 · prototype

```
UE_API FSlateRect SDesignSurface::ComputeAreaBounds() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109354)

<a id="sym-1111483"></a>

## SDesignSurface::GetGridScaleAmount

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 93 · prototype

```
UE_API float SDesignSurface::GetGridScaleAmount() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109359)

<a id="sym-1111484"></a>

## SDesignSurface::GetGraphRulePeriod

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 94 · prototype

```
UE_API int32 SDesignSurface::GetGraphRulePeriod() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109358)

<a id="sym-1111485"></a>

## SDesignSurface::GetSnapGridSize

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 95 · prototype

```
int32 SDesignSurface::GetSnapGridSize() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111486"></a>

## SDesignSurface::HandleZoomToFit

Source/Editor/UMGEditor/Public/Designer/SDesignSurface.h, строка 159 · prototype

```
UE_API EActiveTimerReturnType SDesignSurface::HandleZoomToFit(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109333)

Комментарий исходника

```
Active timer that handles deferred zooming until the target zoom is reached
```

<a id="sym-1111487"></a>

## SDesignerView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 52 · function

```
SDesignerView::SLATE_BEGIN_ARGS(SDesignerView)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1111488"></a>

## SDesignerView::SLATE_END_ARGS

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 53 · prototype

```
SDesignerView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1111489"></a>

## SDesignerView::~SDesignerView

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 56 · prototype

```
UE_API SDesignerView::~SDesignerView()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109406)

<a id="sym-1111490"></a>

## SDesignerView::EnsureTick

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 58 · prototype

```
UE_API EActiveTimerReturnType SDesignerView::EnsureTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109404)

<a id="sym-1111491"></a>

## SDesignerView::CreateOverlayUI

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 60 · prototype

```
UE_API TSharedRef<SWidget> SDesignerView::CreateOverlayUI()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109405)

<a id="sym-1111492"></a>

## SDesignerView::OnMouseButtonDown

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 63 · prototype

```
UE_API FReply SDesignerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109466)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1111493"></a>

## SDesignerView::OnMouseButtonUp

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 64 · prototype

```
UE_API FReply SDesignerView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109467)

<a id="sym-1111494"></a>

## SDesignerView::OnMouseMove

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 65 · prototype

```
UE_API FReply SDesignerView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109468)

<a id="sym-1111495"></a>

## SDesignerView::OnMouseEnter

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 66 · prototype

```
UE_API void SDesignerView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109469)

<a id="sym-1111496"></a>

## SDesignerView::OnMouseLeave

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 67 · prototype

```
UE_API void SDesignerView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109470)

<a id="sym-1111497"></a>

## SDesignerView::OnKeyDown

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 69 · prototype

```
UE_API FReply SDesignerView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109471)

<a id="sym-1111498"></a>

## SDesignerView::OnKeyUp

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 70 · prototype

```
UE_API FReply SDesignerView::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109472)

<a id="sym-1111499"></a>

## SDesignerView::Tick

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 72 · prototype

```
UE_API void SDesignerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109482)

<a id="sym-1111500"></a>

## SDesignerView::OnDragDetected

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 74 · prototype

```
UE_API FReply SDesignerView::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109486)

<a id="sym-1111501"></a>

## SDesignerView::OnDragEnter

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 75 · prototype

```
UE_API void SDesignerView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109489)

<a id="sym-1111502"></a>

## SDesignerView::OnDragLeave

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 76 · prototype

```
UE_API void SDesignerView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109490)

<a id="sym-1111503"></a>

## SDesignerView::OnDragOver

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 77 · prototype

```
UE_API FReply SDesignerView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109491)

<a id="sym-1111504"></a>

## SDesignerView::OnDrop

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 78 · prototype

```
UE_API FReply SDesignerView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109496)

<a id="sym-1111505"></a>

## SDesignerView::Register

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 81 · prototype

```
UE_API void SDesignerView::Register(TSharedRef<FDesignerExtension> Extension)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109457)

<a id="sym-1111506"></a>

## SDesignerView::Unregister

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 82 · prototype

```
UE_API void SDesignerView::Unregister(TSharedRef<FDesignerExtension> Extension)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109458)

<a id="sym-1111507"></a>

## SDesignerView::GetPreviewScale

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 85 · prototype

```
UE_API float SDesignerView::GetPreviewScale() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109417)

Комментарий исходника

```
IUMGDesigner interface
```

<a id="sym-1111508"></a>

## SDesignerView::GetSelectedWidgets

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 86 · prototype

```
UE_API const TSet<FWidgetReference> & SDesignerView::GetSelectedWidgets() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109418)

<a id="sym-1111509"></a>

## SDesignerView::GetSelectedWidget

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 87 · prototype

```
UE_API FWidgetReference SDesignerView::GetSelectedWidget() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109419)

<a id="sym-1111510"></a>

## SDesignerView::GetTransformMode

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 88 · prototype

```
UE_API ETransformMode::Type SDesignerView::GetTransformMode() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109420)

<a id="sym-1111511"></a>

## SDesignerView::GetDesignerGeometry

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 89 · prototype

```
UE_API FGeometry SDesignerView::GetDesignerGeometry() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109444)

<a id="sym-1111512"></a>

## SDesignerView::GetWidgetOriginAbsolute

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 90 · prototype

```
UE_API FVector2D SDesignerView::GetWidgetOriginAbsolute() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109445)

<a id="sym-1111513"></a>

## SDesignerView::GetWidgetGeometry

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 91 · prototype

```
UE_API bool SDesignerView::GetWidgetGeometry(const FWidgetReference & Widget,FGeometry & Geometry) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109448)

<a id="sym-1111514"></a>

## SDesignerView::GetWidgetGeometry

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 92 · prototype

```
UE_API bool SDesignerView::GetWidgetGeometry(const UWidget * PreviewWidget,FGeometry & Geometry) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109449)

<a id="sym-1111515"></a>

## SDesignerView::GetWidgetParentGeometry

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 93 · prototype

```
UE_API bool SDesignerView::GetWidgetParentGeometry(const FWidgetReference & Widget,FGeometry & Geometry) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109447)

<a id="sym-1111516"></a>

## SDesignerView::MakeGeometryWindowLocal

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 94 · prototype

```
UE_API FGeometry SDesignerView::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109450)

<a id="sym-1111517"></a>

## SDesignerView::MarkDesignModifed

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 95 · prototype

```
UE_API void SDesignerView::MarkDesignModifed(bool bRequiresRecompile)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109446)

<a id="sym-1111518"></a>

## SDesignerView::PushDesignerMessage

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 96 · prototype

```
UE_API void SDesignerView::PushDesignerMessage(const FText & Message)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109439)

<a id="sym-1111519"></a>

## SDesignerView::PopDesignerMessage

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 97 · prototype

```
UE_API void SDesignerView::PopDesignerMessage()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109440)

<a id="sym-1111520"></a>

## SDesignerView::AddReferencedObjects

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 101 · prototype

```
UE_API void SDesignerView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109408)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1111521"></a>

## SDesignerView::GetReferencerName

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 102 · function

```
FString SDesignerView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDesignerView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("SDesignerView")
```

<a id="sym-1111522"></a>

## SDesignerView::GetPreviewAreaWidth

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 111 · prototype

```
UE_API FOptionalSize SDesignerView::GetPreviewAreaWidth() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109421)

Комментарий исходника

```
The width of the preview screen for the UI
```

<a id="sym-1111523"></a>

## SDesignerView::GetPreviewAreaHeight

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 114 · prototype

```
UE_API FOptionalSize SDesignerView::GetPreviewAreaHeight() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109422)

Комментарий исходника

```
The height of the preview screen for the UI
```

<a id="sym-1111524"></a>

## SDesignerView::GetPreviewSizeWidth

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 117 · prototype

```
UE_API FOptionalSize SDesignerView::GetPreviewSizeWidth() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109423)

Комментарий исходника

```
The width of the preview widget for the UI
```

<a id="sym-1111525"></a>

## SDesignerView::GetPreviewSizeHeight

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 120 · prototype

```
UE_API FOptionalSize SDesignerView::GetPreviewSizeHeight() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109424)

Комментарий исходника

```
The height of the preview widget for the UI
```

<a id="sym-1111526"></a>

## SDesignerView::GetPreviewDPIScale

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 123 · prototype

```
UE_API float SDesignerView::GetPreviewDPIScale() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109432)

Комментарий исходника

```
Gets the DPI scale that would be applied given the current preview width and height
```

<a id="sym-1111527"></a>

## SDesignerView::SetPreviewAreaSize

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 126 · prototype

```
UE_API void SDesignerView::SetPreviewAreaSize(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109428)

Комментарий исходника

```
Set the size of the preview screen for the UI
```

<a id="sym-1111528"></a>

## SDesignerView::BeginResizingArea

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 128 · prototype

```
UE_API void SDesignerView::BeginResizingArea()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109425)

<a id="sym-1111529"></a>

## SDesignerView::EndResizingArea

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 129 · prototype

```
UE_API void SDesignerView::EndResizingArea()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109426)

<a id="sym-1111530"></a>

## SDesignerView::GetRelevantSettings

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 131 · prototype

```
UE_API const UWidgetEditingProjectSettings * SDesignerView::GetRelevantSettings() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109427)

<a id="sym-1111531"></a>

## SDesignerView::OnPaint

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 134 · prototype

```
UE_API int32 SDesignerView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109483)

<a id="sym-1111532"></a>

## SDesignerView::OnPaintBackground

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 135 · prototype

```
UE_API void SDesignerView::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109484)

<a id="sym-1111533"></a>

## SDesignerView::DrawResolution

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 136 · prototype

```
UE_API void SDesignerView::DrawResolution(const FDebugResolution & Resolution,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109485)

<a id="sym-1111534"></a>

## SDesignerView::ComputeAreaBounds

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 138 · prototype

```
UE_API FSlateRect SDesignerView::ComputeAreaBounds() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109433)

<a id="sym-1111535"></a>

## SDesignerView::GetGraphRulePeriod

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 139 · prototype

```
UE_API int32 SDesignerView::GetGraphRulePeriod() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109435)

<a id="sym-1111536"></a>

## SDesignerView::GetGridScaleAmount

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 140 · prototype

```
UE_API float SDesignerView::GetGridScaleAmount() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109436)

<a id="sym-1111537"></a>

## SDesignerView::GetSnapGridSize

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 141 · prototype

```
UE_API int32 SDesignerView::GetSnapGridSize() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109434)

<a id="sym-1111538"></a>

## SDesignerView::RegisterExtensions

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 144 · prototype

```
UE_API void SDesignerView::RegisterExtensions()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109460)

<a id="sym-1111539"></a>

## SDesignerView::SetStartupResolution

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 147 · prototype

```
UE_API void SDesignerView::SetStartupResolution()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109416)

Комментарий исходника

```
Establishes the resolution and aspect ratio to use on construction from config settings
```

<a id="sym-1111540"></a>

## SDesignerView::GetAreaResizeHandlePosition

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 149 · prototype

```
UE_API FVector2D SDesignerView::GetAreaResizeHandlePosition() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109429)

<a id="sym-1111541"></a>

## SDesignerView::GetAreaResizeHandleVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 150 · prototype

```
UE_API EVisibility SDesignerView::GetAreaResizeHandleVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109430)

<a id="sym-1111542"></a>

## SDesignerView::GetPreviewBackground

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 152 · prototype

```
UE_API const FSlateBrush * SDesignerView::GetPreviewBackground() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109431)

<a id="sym-1111543"></a>

## SDesignerView::ResolvePendingSelectedWidgets

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 155 · prototype

```
UE_API void SDesignerView::ResolvePendingSelectedWidgets()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109465)

Комментарий исходника

```
Adds any pending selected widgets to the selection set
```

<a id="sym-1111544"></a>

## SDesignerView::UpdatePreviewWidget

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 158 · prototype

```
UE_API void SDesignerView::UpdatePreviewWidget(bool bForceUpdate)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109480)

Комментарий исходника

```
Updates the designer to display the latest preview widget
```

<a id="sym-1111545"></a>

## SDesignerView::BroadcastDesignerChanged

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 160 · prototype

```
UE_API void SDesignerView::BroadcastDesignerChanged()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109481)

<a id="sym-1111546"></a>

## SDesignerView::ClearExtensionWidgets

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 162 · prototype

```
UE_API void SDesignerView::ClearExtensionWidgets()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109451)

<a id="sym-1111547"></a>

## SDesignerView::CreateExtensionWidgetsForSelection

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 163 · prototype

```
UE_API void SDesignerView::CreateExtensionWidgetsForSelection()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109452)

<a id="sym-1111548"></a>

## SDesignerView::GetInfoBarVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 165 · prototype

```
UE_API EVisibility SDesignerView::GetInfoBarVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109437)

<a id="sym-1111549"></a>

## SDesignerView::GetInfoBarText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 166 · prototype

```
UE_API FText SDesignerView::GetInfoBarText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109438)

<a id="sym-1111550"></a>

## SDesignerView::ShowContextMenu

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 169 · prototype

```
UE_API void SDesignerView::ShowContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109474)

Комментарий исходника

```
Displays the context menu when you right click
```

<a id="sym-1111551"></a>

## SDesignerView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 171 · prototype

```
UE_API void SDesignerView::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109441)

<a id="sym-1111552"></a>

## SDesignerView::OnHoveredWidgetSet

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 174 · prototype

```
UE_API void SDesignerView::OnHoveredWidgetSet(const FWidgetReference & InHoveredWidget)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109442)

Комментарий исходника

```
Called when a new widget is being hovered
```

<a id="sym-1111553"></a>

## SDesignerView::OnHoveredWidgetCleared

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 177 · prototype

```
UE_API void SDesignerView::OnHoveredWidgetCleared()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109443)

Комментарий исходника

```
Called when a widget is no longer being hovered
```

<a id="sym-1111554"></a>

## SDesignerView::GetBlueprint

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 180 · prototype

```
UE_API UWidgetBlueprint * SDesignerView::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109456)

Комментарий исходника

```
Gets the blueprint being edited by the designer
```

<a id="sym-1111555"></a>

## SDesignerView::OnPreviewNeedsRecreation

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 183 · prototype

```
UE_API void SDesignerView::OnPreviewNeedsRecreation()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109461)

Комментарий исходника

```
Called whenever the blueprint is recompiled or the preview is updated
```

<a id="sym-1111556"></a>

## SDesignerView::PopulateWidgetGeometryCache

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 185 · prototype

```
UE_API void SDesignerView::PopulateWidgetGeometryCache(FArrangedWidget & Root)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109475)

<a id="sym-1111557"></a>

## SDesignerView::PopulateWidgetGeometryCache_Loop

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 186 · prototype

```
UE_API void SDesignerView::PopulateWidgetGeometryCache_Loop(FArrangedWidget & Parent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109476)

<a id="sym-1111558"></a>

## SDesignerView::GetResolutionText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 189 · prototype

```
UE_API FText SDesignerView::GetResolutionText(int32 Width,int32 Height,const FString & AspectRatio) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109497)

Комментарий исходника

```
@return Formatted text for the given resolution params
```

<a id="sym-1111559"></a>

## SDesignerView::NudgeSelectedWidget

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 192 · prototype

```
UE_API FReply SDesignerView::NudgeSelectedWidget(FVector2D Nudge)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109473)

Комментарий исходника

```
Move the selected widget by the nudge amount.
```

<a id="sym-1111560"></a>

## SDesignerView::GetCurrentResolutionText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 194 · prototype

```
UE_API FText SDesignerView::GetCurrentResolutionText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109498)

<a id="sym-1111561"></a>

## SDesignerView::GetCurrentDPIScaleText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 195 · prototype

```
UE_API FText SDesignerView::GetCurrentDPIScaleText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109499)

<a id="sym-1111562"></a>

## SDesignerView::GetCurrentDPIScaleColor

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 196 · prototype

```
UE_API FSlateColor SDesignerView::GetCurrentDPIScaleColor() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109500)

<a id="sym-1111563"></a>

## SDesignerView::GetCurrentScaleFactorText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 197 · prototype

```
UE_API FText SDesignerView::GetCurrentScaleFactorText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109501)

<a id="sym-1111564"></a>

## SDesignerView::GetCurrentSafeZoneText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 198 · prototype

```
UE_API FText SDesignerView::GetCurrentSafeZoneText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109502)

<a id="sym-1111565"></a>

## SDesignerView::GetResolutionTextColorAndOpacity

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 199 · prototype

```
UE_API FSlateColor SDesignerView::GetResolutionTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109503)

<a id="sym-1111566"></a>

## SDesignerView::GetResolutionTextVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 200 · prototype

```
UE_API EVisibility SDesignerView::GetResolutionTextVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109504)

<a id="sym-1111567"></a>

## SDesignerView::GetCustomResolutionWidth

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 202 · prototype

```
UE_API TOptional<int32> SDesignerView::GetCustomResolutionWidth() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109516)

<a id="sym-1111568"></a>

## SDesignerView::GetCustomResolutionHeight

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 203 · prototype

```
UE_API TOptional<int32> SDesignerView::GetCustomResolutionHeight() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109517)

<a id="sym-1111569"></a>

## SDesignerView::OnCustomResolutionWidthChanged

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 204 · prototype

```
UE_API void SDesignerView::OnCustomResolutionWidthChanged(int32 InValue)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109518)

<a id="sym-1111570"></a>

## SDesignerView::OnCustomResolutionHeightChanged

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 205 · prototype

```
UE_API void SDesignerView::OnCustomResolutionHeightChanged(int32 InValue)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109519)

<a id="sym-1111571"></a>

## SDesignerView::GetCustomResolutionEntryVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 206 · prototype

```
UE_API EVisibility SDesignerView::GetCustomResolutionEntryVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109520)

<a id="sym-1111572"></a>

## SDesignerView::HandleOnCommonResolutionSelected

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 209 · prototype

```
UE_API void SDesignerView::HandleOnCommonResolutionSelected(const FPlayScreenResolution InResolution)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109513)

Комментарий исходника

```
Handles selecting a common screen resolution.
```

<a id="sym-1111573"></a>

## SDesignerView::HandleIsCommonResolutionSelected

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 210 · prototype

```
UE_API bool SDesignerView::HandleIsCommonResolutionSelected(const FPlayScreenResolution InResolution) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109514)

<a id="sym-1111574"></a>

## SDesignerView::GetResolutionMenuAction

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 211 · prototype

```
UE_API FUIAction SDesignerView::GetResolutionMenuAction(const FPlayScreenResolution & ScreenResolution)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109515)

<a id="sym-1111575"></a>

## SDesignerView::GetResolutionsMenu

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 212 · prototype

```
UE_API TSharedRef<SWidget> SDesignerView::GetResolutionsMenu()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109522)

<a id="sym-1111576"></a>

## SDesignerView::GetScreenSizingFillMenu

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 214 · prototype

```
UE_API TSharedRef<SWidget> SDesignerView::GetScreenSizingFillMenu()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109523)

<a id="sym-1111577"></a>

## SDesignerView::CreateScreenFillEntry

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 215 · prototype

```
UE_API void SDesignerView::CreateScreenFillEntry(FMenuBuilder & MenuBuilder,EDesignPreviewSizeMode SizeMode)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109524)

<a id="sym-1111578"></a>

## SDesignerView::GetScreenSizingFillText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 216 · prototype

```
UE_API FText SDesignerView::GetScreenSizingFillText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109525)

<a id="sym-1111579"></a>

## SDesignerView::GetIsScreenFillRuleSelected

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 217 · prototype

```
UE_API bool SDesignerView::GetIsScreenFillRuleSelected(EDesignPreviewSizeMode SizeMode) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109526)

<a id="sym-1111580"></a>

## SDesignerView::OnScreenFillRuleSelected

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 218 · prototype

```
UE_API void SDesignerView::OnScreenFillRuleSelected(EDesignPreviewSizeMode SizeMode)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109527)

<a id="sym-1111581"></a>

## SDesignerView::GetAspectRatioSwitchImage

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 220 · prototype

```
UE_API const FSlateBrush * SDesignerView::GetAspectRatioSwitchImage() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109528)

<a id="sym-1111582"></a>

## SDesignerView::GetAspectRatioSwitchEnabled

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 221 · prototype

```
UE_API bool SDesignerView::GetAspectRatioSwitchEnabled() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109529)

<a id="sym-1111583"></a>

## SDesignerView::GetFlipDeviceEnabled

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 222 · prototype

```
UE_API bool SDesignerView::GetFlipDeviceEnabled() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109530)

<a id="sym-1111584"></a>

## SDesignerView::GetDesignerOutlineVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 223 · prototype

```
UE_API EVisibility SDesignerView::GetDesignerOutlineVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109505)

<a id="sym-1111585"></a>

## SDesignerView::GetDesignerOutlineColor

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 224 · prototype

```
UE_API FSlateColor SDesignerView::GetDesignerOutlineColor() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109506)

<a id="sym-1111586"></a>

## SDesignerView::GetDesignerOutlineText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 225 · prototype

```
UE_API FText SDesignerView::GetDesignerOutlineText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109507)

<a id="sym-1111587"></a>

## SDesignerView::GetCursorPositionText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 227 · prototype

```
UE_API FText SDesignerView::GetCursorPositionText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109508)

<a id="sym-1111588"></a>

## SDesignerView::GetCursorPositionTextVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 228 · prototype

```
UE_API EVisibility SDesignerView::GetCursorPositionTextVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109509)

<a id="sym-1111589"></a>

## SDesignerView::GetSelectedWidgetDimensionsText

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 230 · prototype

```
UE_API FText SDesignerView::GetSelectedWidgetDimensionsText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109510)

<a id="sym-1111590"></a>

## SDesignerView::GetSelectedWidgetDimensionsVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 231 · prototype

```
UE_API EVisibility SDesignerView::GetSelectedWidgetDimensionsVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109511)

<a id="sym-1111591"></a>

## SDesignerView::HandleEffectsPainting

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 234 · prototype

```
UE_API int32 SDesignerView::HandleEffectsPainting(const FOnPaintHandlerParams & PaintArgs)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109477)

Комментарий исходника

```
Handles drawing selection and other effects a SPaintSurface widget injected into the hierarchy.
```

<a id="sym-1111592"></a>

## SDesignerView::DrawSelectionAndHoverOutline

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 235 · prototype

```
UE_API void SDesignerView::DrawSelectionAndHoverOutline(const FOnPaintHandlerParams & PaintArgs)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109478)

<a id="sym-1111593"></a>

## SDesignerView::DrawSafeZone

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 236 · prototype

```
UE_API void SDesignerView::DrawSafeZone(const FOnPaintHandlerParams & PaintArgs)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109479)

<a id="sym-1111594"></a>

## SDesignerView::HandleDPISettingsClicked

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 238 · prototype

```
UE_API FReply SDesignerView::HandleDPISettingsClicked()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109512)

<a id="sym-1111595"></a>

## SDesignerView::GetDefaultWidget

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 240 · prototype

```
UE_API UUserWidget * SDesignerView::GetDefaultWidget() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109521)

<a id="sym-1111596"></a>

## SDesignerView::BeginTransaction

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 242 · prototype

```
UE_API void SDesignerView::BeginTransaction(const FText & SessionName)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109531)

<a id="sym-1111597"></a>

## SDesignerView::InTransaction

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 243 · prototype

```
UE_API bool SDesignerView::InTransaction() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109532)

<a id="sym-1111598"></a>

## SDesignerView::EndTransaction

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 244 · prototype

```
UE_API void SDesignerView::EndTransaction(bool bCancel)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109533)

<a id="sym-1111599"></a>

## SDesignerView::GetWidgetInDesignScopeFromSlateWidget

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 246 · prototype

```
UE_API UWidget * SDesignerView::GetWidgetInDesignScopeFromSlateWidget(TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109401)

<a id="sym-1111600"></a>

## SDesignerView::GetExtensionCanvasVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 248 · prototype

```
UE_API EVisibility SDesignerView::GetExtensionCanvasVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109403)

<a id="sym-1111601"></a>

## SDesignerView::FWidgetHitResult::FWidgetHitResult

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 260 · prototype

```
SDesignerView::FWidgetHitResult::FWidgetHitResult()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109462)

<a id="sym-1111602"></a>

## SDesignerView::FindWidgetUnderCursor

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 264 · prototype

```
UE_API bool SDesignerView::FindWidgetUnderCursor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSubclassOf<UWidget> FindType,FWidgetHitResult & HitResult)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109463)

Комментарий исходника

```
@returns Gets the widget under the cursor based on a mouse pointer event.
```

<a id="sym-1111603"></a>

## SDesignerView::HandleZoomToFitClicked

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 267 · prototype

```
UE_API FReply SDesignerView::HandleZoomToFitClicked()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109534)

<a id="sym-1111604"></a>

## SDesignerView::HandleSwapAspectRatioClicked

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 268 · prototype

```
UE_API FReply SDesignerView::HandleSwapAspectRatioClicked()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109535)

<a id="sym-1111605"></a>

## SDesignerView::HandleFlipSafeZonesClicked

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 269 · prototype

```
UE_API FReply SDesignerView::HandleFlipSafeZonesClicked()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109536)

<a id="sym-1111606"></a>

## SDesignerView::GetRulerVisibility

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 270 · prototype

```
UE_API EVisibility SDesignerView::GetRulerVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109537)

<a id="sym-1111607"></a>

## SDesignerView::BindCommands

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 280 · prototype

```
UE_API void SDesignerView::BindCommands()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109407)

<a id="sym-1111608"></a>

## SDesignerView::SetTransformMode

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 282 · prototype

```
UE_API void SDesignerView::SetTransformMode(ETransformMode::Type InTransformMode)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109409)

<a id="sym-1111609"></a>

## SDesignerView::CanSetTransformMode

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 283 · prototype

```
UE_API bool SDesignerView::CanSetTransformMode(ETransformMode::Type InTransformMode) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109410)

<a id="sym-1111610"></a>

## SDesignerView::IsTransformModeActive

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 284 · prototype

```
UE_API bool SDesignerView::IsTransformModeActive(ETransformMode::Type InTransformMode) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109411)

<a id="sym-1111611"></a>

## SDesignerView::ToggleShowingOutlines

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 286 · prototype

```
UE_API void SDesignerView::ToggleShowingOutlines()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109412)

<a id="sym-1111612"></a>

## SDesignerView::IsShowingOutlines

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 287 · prototype

```
UE_API bool SDesignerView::IsShowingOutlines() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109413)

<a id="sym-1111613"></a>

## SDesignerView::ToggleRespectingLocks

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 289 · prototype

```
UE_API void SDesignerView::ToggleRespectingLocks()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109414)

<a id="sym-1111614"></a>

## SDesignerView::IsRespectingLocks

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 290 · prototype

```
UE_API bool SDesignerView::IsRespectingLocks() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109415)

<a id="sym-1111615"></a>

## SDesignerView::ProcessDropAndAddWidget

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 292 · prototype

```
UE_API void SDesignerView::ProcessDropAndAddWidget(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,const bool bIsPreview)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109494)

<a id="sym-1111616"></a>

## SDesignerView::MoveWidgets

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 293 · prototype

```
UE_API void SDesignerView::MoveWidgets(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,const bool bIsPreview,UWidget * Target,const bool bAnyWidgetChangingParent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109495)

<a id="sym-1111617"></a>

## SDesignerView::GetExtensionPosition

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 295 · prototype

```
UE_API FVector2D SDesignerView::GetExtensionPosition(TSharedRef<FDesignerSurfaceElement> ExtensionElement) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109453)

<a id="sym-1111618"></a>

## SDesignerView::GetExtensionSize

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 297 · prototype

```
UE_API FVector2D SDesignerView::GetExtensionSize(TSharedRef<FDesignerSurfaceElement> ExtensionElement) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109454)

<a id="sym-1111619"></a>

## SDesignerView::ClearDropPreviews

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 299 · prototype

```
UE_API void SDesignerView::ClearDropPreviews()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109455)

<a id="sym-1111620"></a>

## SDesignerView::DetermineDragDropPreviewWidgets

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 301 · prototype

```
UE_API void SDesignerView::DetermineDragDropPreviewWidgets(TArray<UWidget * > & OutWidgets,const FDragDropEvent & DragDropEvent,UWidgetTree * RootWidgetTree)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109492)

<a id="sym-1111621"></a>

## SDesignerView::SwapSafeZoneTypes

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 303 · prototype

```
UE_API void SDesignerView::SwapSafeZoneTypes()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109493)

<a id="sym-1111622"></a>

## SDesignerView::IsSelectableInSequencer

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 305 · prototype

```
UE_API bool SDesignerView::IsSelectableInSequencer(UWidget * const InWidget) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109538)

<a id="sym-1111623"></a>

## SDesignerView::OnSelectedAnimationChanged

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 307 · prototype

```
UE_API void SDesignerView::OnSelectedAnimationChanged()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109539)

<a id="sym-1111624"></a>

## SDesignerView::OnSelectionLimitedChanged

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 309 · prototype

```
UE_API void SDesignerView::OnSelectionLimitedChanged(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109540)

<a id="sym-1111625"></a>

## SDesignerView::DeselectNonSequencerWidgets

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 311 · prototype

```
UE_API void SDesignerView::DeselectNonSequencerWidgets()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109541)

<a id="sym-1111626"></a>

## SDesignerView::ToggleViewportSelectionLimited

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 313 · prototype

```
UE_API void SDesignerView::ToggleViewportSelectionLimited()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109542)

<a id="sym-1111627"></a>

## SDesignerView::CanToggleViewportSelectionLimited

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 315 · prototype

```
UE_API bool SDesignerView::CanToggleViewportSelectionLimited() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109543)

<a id="sym-1111628"></a>

## SDesignerView::IsViewportSelectionLimited

Source/Editor/UMGEditor/Public/Designer/SDesignerView.h, строка 317 · prototype

```
UE_API bool SDesignerView::IsViewportSelectionLimited() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109544)

<a id="sym-1111629"></a>

## SZoomPan::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Public/Designer/SZoomPan.h, строка 19 · function

```
SZoomPan::SLATE_BEGIN_ARGS(SZoomPan)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1111630"></a>

## SZoomPan::SLATE_DEFAULT_SLOT

Source/Editor/UMGEditor/Public/Designer/SZoomPan.h, строка 21 · prototype

```
SZoomPan::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this designers content (optional)
```

<a id="sym-1111631"></a>

## SZoomPan::SetContent

Source/Editor/UMGEditor/Public/Designer/SZoomPan.h, строка 35 · prototype

```
void SZoomPan::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109611)

Комментарий исходника

```
Sets the content for this border

@param	InContent	The widget to use as content for the border
```

<a id="sym-1111632"></a>

## SZoomPan::OnArrangeChildren

Source/Editor/UMGEditor/Public/Designer/SZoomPan.h, строка 38 · prototype

```
void SZoomPan::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109612)

<a id="sym-1111633"></a>

## SZoomPan::GetRelativeLayoutScale

Source/Editor/UMGEditor/Public/Designer/SZoomPan.h, строка 40 · prototype

```
float SZoomPan::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109613)

<a id="sym-1111634"></a>

## FDesignerSurfaceElement::FDesignerSurfaceElement

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 58 · function

```
FDesignerSurfaceElement::FDesignerSurfaceElement(TSharedRef<SWidget> InWidget,EExtensionLayoutLocation InLocation,TAttribute<FVector2D> InOffset=FVector2D (0,0),TAttribute<FVector2D> InAlignment=FVector2D (0,0))
```

AST · строки 58–64

```
59 Инициализирует — : Widget(InWidget) , Location(InLocation) , Offset(InOffset) , Alignment(InAlignment)
63 Пустое тело функции.
```

<a id="sym-1111635"></a>

## FDesignerSurfaceElement::GetWidget

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 67 · function

```
TSharedRef<SWidget> FDesignerSurfaceElement::GetWidget() const
```

AST · строки 67–70

```
69 Возвращает Widget
```

<a id="sym-1111636"></a>

## FDesignerSurfaceElement::GetLocation

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 73 · function

```
EExtensionLayoutLocation FDesignerSurfaceElement::GetLocation() const
```

AST · строки 73–76

```
75 Возвращает Location
```

<a id="sym-1111637"></a>

## FDesignerSurfaceElement::SetOffset

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 79 · function

```
void FDesignerSurfaceElement::SetOffset(TAttribute<FVector2D> InOffset)
```

Выполняет присваивание Offset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в Offset значение InOffset
```

<a id="sym-1111638"></a>

## FDesignerSurfaceElement::GetOffset

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 85 · function

```
FVector2D FDesignerSurfaceElement::GetOffset() const
```

Возвращает результат Offset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Offset.Get()
```

<a id="sym-1111639"></a>

## FDesignerSurfaceElement::SetAlignment

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 91 · function

```
void FDesignerSurfaceElement::SetAlignment(TAttribute<FVector2D> InAlignment)
```

Выполняет присваивание Alignment из InAlignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в Alignment значение InAlignment
```

<a id="sym-1111640"></a>

## FDesignerSurfaceElement::GetAlignment

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 97 · function

```
FVector2D FDesignerSurfaceElement::GetAlignment() const
```

Возвращает результат Alignment.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Alignment.Get()
```

<a id="sym-1111641"></a>

## FDesignerExtension::FDesignerExtension

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 120 · prototype

```
UE_API FDesignerExtension::FDesignerExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109819)

Комментарий исходника

```
Constructor
```

<a id="sym-1111642"></a>

## FDesignerExtension::~FDesignerExtension

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 121 · prototype

```
UE_API FDesignerExtension::~FDesignerExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109820)

<a id="sym-1111643"></a>

## FDesignerExtension::Initialize

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 124 · prototype

```
UE_API void FDesignerExtension::Initialize(IUMGDesigner * InDesigner,UWidgetBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109821)

Комментарий исходника

```
Initializes the designer extension, this is called the first time a designer extension is registered
```

<a id="sym-1111644"></a>

## FDesignerExtension::Uninitialize

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 127 · prototype

```
UE_API void FDesignerExtension::Uninitialize()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109822)

Комментарий исходника

```
Uninitializes the designer extension, this is called when the designer is removed.
```

<a id="sym-1111645"></a>

## FDesignerExtension::CanExtendSelection

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 130 · function

```
bool FDesignerExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-1111646"></a>

## FDesignerExtension::ExtendSelection

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 136 · function

```
void FDesignerExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-1111647"></a>

## FDesignerExtension::PreviewContentCreated

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 141 · function

```
void FDesignerExtension::PreviewContentCreated(UUserWidget * PreviewWidget)
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1111648"></a>

## FDesignerExtension::PreviewContentChanged

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 146 · function

```
void FDesignerExtension::PreviewContentChanged(TSharedRef<SWidget> NewContent)
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1111649"></a>

## FDesignerExtension::Tick

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 151 · function

```
void FDesignerExtension::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 151–153

```
152 Пустое тело функции.
```

<a id="sym-1111650"></a>

## FDesignerExtension::Paint

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 156 · function

```
void FDesignerExtension::Paint(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-1111651"></a>

## FDesignerExtension::GetExtensionId

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 161 · prototype

```
UE_API FName FDesignerExtension::GetExtensionId() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109823)

Комментарий исходника

```
Gets the ID identifying this extension.
```

<a id="sym-1111652"></a>

## FDesignerExtension::operator ==

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 163 · function

```
bool FDesignerExtension::operator ==(const FDesignerExtension & Other) const
```

AST · строки 163–166

```
165 Возвращает ExtensionId.IsEqual(Other.GetExtensionId())
```

<a id="sym-1111653"></a>

## FDesignerExtension::BeginTransaction

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 169 · prototype

```
UE_API void FDesignerExtension::BeginTransaction(const FText & SessionName)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109824)

<a id="sym-1111654"></a>

## FDesignerExtension::EndTransaction

Source/Editor/UMGEditor/Public/DesignerExtension.h, строка 171 · prototype

```
UE_API void FDesignerExtension::EndTransaction()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109825)

<a id="sym-1111655"></a>

## FWidgetPropertyDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Public/Details/WidgetPropertyDragDropOp.h, строка 19 · prototype

```
FWidgetPropertyDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWidgetPropertyDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1111656"></a>

## FWidgetPropertyDragDropOp::FWidgetPropertyDragDropOp

Source/Editor/UMGEditor/Public/Details/WidgetPropertyDragDropOp.h, строка 21 · prototype

```
FWidgetPropertyDragDropOp::FWidgetPropertyDragDropOp()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109758)

<a id="sym-1111657"></a>

## FWidgetPropertyDragDropOp::OnDrop

Source/Editor/UMGEditor/Public/Details/WidgetPropertyDragDropOp.h, строка 22 · prototype

```
void FWidgetPropertyDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109759)

<a id="sym-1111658"></a>

## FWidgetPropertyDragDropOp::New

Source/Editor/UMGEditor/Public/Details/WidgetPropertyDragDropOp.h, строка 23 · prototype

```
TSharedRef<FWidgetPropertyDragDropOp> FWidgetPropertyDragDropOp::New(UWidget * InOwnerWidget,FName InPropertyName,TArray<FFieldVariant> InPropertyPath,UWidgetBlueprint * InWidgetBP)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109760)

<a id="sym-1111659"></a>

## FWidgetTemplateDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Public/DragDrop/WidgetTemplateDragDropOp.h, строка 22 · prototype

```
FWidgetTemplateDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWidgetTemplateDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1111660"></a>

## FWidgetTemplateDragDropOp::New

Source/Editor/UMGEditor/Public/DragDrop/WidgetTemplateDragDropOp.h, строка 28 · prototype

```
UE_API TSharedRef<FWidgetTemplateDragDropOp> FWidgetTemplateDragDropOp::New(const TSharedPtr<FWidgetTemplate> & InTemplate)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109769)

Комментарий исходника

```
Constructs the drag drop operation
```

<a id="sym-1111661"></a>

## UE::FieldNotification::FCustomizationHelper::FCustomizationHelper

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 26 · function

```
UE::FieldNotification::FCustomizationHelper::FCustomizationHelper(UWidgetBlueprint * InBlueprint)
```

AST · строки 26–28

```
27 Инициализирует — : Blueprint(InBlueprint)
28 Пустое тело функции.
```

<a id="sym-1111662"></a>

## UE::FieldNotification::FCustomizationHelper::CustomizeVariableDetails

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 30 · prototype

```
UE_API void UE::FieldNotification::FCustomizationHelper::CustomizeVariableDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109920)

<a id="sym-1111663"></a>

## UE::FieldNotification::FCustomizationHelper::CustomizeFunctionDetails

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 31 · prototype

```
UE_API void UE::FieldNotification::FCustomizationHelper::CustomizeFunctionDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109921)

<a id="sym-1111664"></a>

## UE::FieldNotification::FCustomizationHelper::IsPropertyFieldNotifyChecked

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 34 · prototype

```
UE_API ECheckBoxState UE::FieldNotification::FCustomizationHelper::IsPropertyFieldNotifyChecked() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109922)

<a id="sym-1111665"></a>

## UE::FieldNotification::FCustomizationHelper::HandlePropertyFieldNotifyCheckStateChanged

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 35 · prototype

```
UE_API void UE::FieldNotification::FCustomizationHelper::HandlePropertyFieldNotifyCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109923)

<a id="sym-1111666"></a>

## UE::FieldNotification::FCustomizationHelper::IsFunctionFieldNotifyChecked

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 36 · prototype

```
UE_API ECheckBoxState UE::FieldNotification::FCustomizationHelper::IsFunctionFieldNotifyChecked() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109924)

<a id="sym-1111667"></a>

## UE::FieldNotification::FCustomizationHelper::HandleFunctionFieldNotifyCheckStateChanged

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 37 · prototype

```
UE_API void UE::FieldNotification::FCustomizationHelper::HandleFunctionFieldNotifyCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109925)

<a id="sym-1111668"></a>

## UE::FieldNotification::FCustomizationHelper::FindFunctionEntry

Source/Editor/UMGEditor/Public/FieldNotification/CustomizationHelper.h, строка 39 · prototype

```
UE_API UK2Node_FunctionEntry * UE::FieldNotification::FCustomizationHelper::FindFunctionEntry(UObject * Obj) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109926)

<a id="sym-1111669"></a>

## FHierarchyWidgetDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Public/Hierarchy/HierarchyWidgetDragDropOp.h, строка 18 · prototype

```
FHierarchyWidgetDragDropOp::DRAG_DROP_OPERATOR_TYPE(FHierarchyWidgetDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1111670"></a>

## FHierarchyWidgetDragDropOp::GetWidgetReferences

Source/Editor/UMGEditor/Public/Hierarchy/HierarchyWidgetDragDropOp.h, строка 22 · prototype

```
const TArrayView<const FWidgetReference> FHierarchyWidgetDragDropOp::GetWidgetReferences() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109941)

<a id="sym-1111671"></a>

## FHierarchyWidgetDragDropOp::New

Source/Editor/UMGEditor/Public/Hierarchy/HierarchyWidgetDragDropOp.h, строка 25 · prototype

```
TSharedRef<FHierarchyWidgetDragDropOp> FHierarchyWidgetDragDropOp::New(UWidgetBlueprint * Blueprint,const TArray<FWidgetReference> & InWidgets)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109940)

Комментарий исходника

```
Constructs a new drag/drop operation
```

<a id="sym-1111672"></a>

## IHierarchyModel::~IHierarchyModel

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 10 · prototype

```
IHierarchyModel::~IHierarchyModel()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111673"></a>

## IHierarchyModel::IsHovered

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 11 · prototype

```
bool IHierarchyModel::IsHovered() const
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111674"></a>

## IHierarchyModel::IsVisible

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 12 · prototype

```
bool IHierarchyModel::IsVisible() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111675"></a>

## IHierarchyModel::CanControlVisibility

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 13 · prototype

```
bool IHierarchyModel::CanControlVisibility() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111676"></a>

## IHierarchyModel::CanControlLockedInDesigner

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 14 · prototype

```
bool IHierarchyModel::CanControlLockedInDesigner() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111677"></a>

## IHierarchyModel::IsLockedInDesigner

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 15 · prototype

```
bool IHierarchyModel::IsLockedInDesigner() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111678"></a>

## IHierarchyViewItem::~IHierarchyViewItem

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 22 · prototype

```
IHierarchyViewItem::~IHierarchyViewItem()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111679"></a>

## IHierarchyViewItem::HandleDragDetected

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 23 · prototype

```
FReply IHierarchyViewItem::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111680"></a>

## IHierarchyViewItem::ToggleLockedInDesigner

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 24 · prototype

```
void IHierarchyViewItem::ToggleLockedInDesigner(const bool bRecursive)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111681"></a>

## IHierarchyViewItem::ShouldAppearHovered

Source/Editor/UMGEditor/Public/Hierarchy/IHierarchyViewItem.h, строка 25 · prototype

```
bool IHierarchyViewItem::ShouldAppearHovered() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111682"></a>

## SReadOnlyHierarchyView::FItem::FItem

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 54 · function

```
SReadOnlyHierarchyView::FItem::FItem(const UWidget * InWidget)
```

AST · строки 54–54

```
54 Инициализирует — : Widget(InWidget)
54 Пустое тело функции.
```

<a id="sym-1111683"></a>

## SReadOnlyHierarchyView::FItem::FItem

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 55 · function

```
SReadOnlyHierarchyView::FItem::FItem(const UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 55–55

```
55 Инициализирует — : WidgetBlueprint(InWidgetBlueprint)
55 Пустое тело функции.
```

<a id="sym-1111684"></a>

## SReadOnlyHierarchyView::FItem::FItem

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 56 · function

```
SReadOnlyHierarchyView::FItem::FItem(const FName InInheritedNamedSlotName)
```

AST · строки 56–56

```
56 Инициализирует — : InheritedNamedSlotName(InInheritedNamedSlotName)
56 Пустое тело функции.
```

<a id="sym-1111685"></a>

## SReadOnlyHierarchyView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 69 · function

```
SReadOnlyHierarchyView::SLATE_BEGIN_ARGS(SReadOnlyHierarchyView)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1111686"></a>

## SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 70 · prototype

```
SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT(bool,ShowSearch)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-1111687"></a>

## SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 71 · prototype

```
SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT(ERootSelectionMode,RootSelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-1111688"></a>

## SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 72 · prototype

```
SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT(EInheritedNamedSlotSelectionMode,InheritedNamedSlotSelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-1111689"></a>

## SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 73 · prototype

```
SReadOnlyHierarchyView::SLATE_ARGUMENT_DEFAULT(ESelectionMode::Type,SelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-1111690"></a>

## SReadOnlyHierarchyView::SLATE_EVENT

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 74 · prototype

```
SReadOnlyHierarchyView::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1111691"></a>

## SReadOnlyHierarchyView::SLATE_END_ARGS

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 77 · prototype

```
SReadOnlyHierarchyView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1111692"></a>

## SReadOnlyHierarchyView::Construct

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 81 · prototype

```
UE_API void SReadOnlyHierarchyView::Construct(const FArguments & InArgs,const UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110268)

<a id="sym-1111693"></a>

## SReadOnlyHierarchyView::Refresh

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 82 · prototype

```
UE_API void SReadOnlyHierarchyView::Refresh()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110272)

<a id="sym-1111694"></a>

## SReadOnlyHierarchyView::SetSelectedWidget

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 84 · prototype

```
UE_API void SReadOnlyHierarchyView::SetSelectedWidget(FName WidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110282)

<a id="sym-1111695"></a>

## SReadOnlyHierarchyView::SetRawFilterText

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 85 · prototype

```
UE_API void SReadOnlyHierarchyView::SetRawFilterText(const FText & Text)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110274)

<a id="sym-1111696"></a>

## SReadOnlyHierarchyView::GetSelectedWidgets

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 87 · prototype

```
UE_API TArray<FName> SReadOnlyHierarchyView::GetSelectedWidgets() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110283)

<a id="sym-1111697"></a>

## SReadOnlyHierarchyView::ClearSelection

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 88 · prototype

```
UE_API void SReadOnlyHierarchyView::ClearSelection()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110286)

<a id="sym-1111698"></a>

## SReadOnlyHierarchyView::GenerateRow

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 92 · prototype

```
UE_API TSharedRef<ITableRow> SReadOnlyHierarchyView::GenerateRow(TSharedPtr<FItem> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110279)

<a id="sym-1111699"></a>

## SReadOnlyHierarchyView::GetItemChildren

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 94 · prototype

```
UE_API void SReadOnlyHierarchyView::GetItemChildren(TSharedPtr<FItem> Item,TArray<TSharedPtr<FItem>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110287)

<a id="sym-1111700"></a>

## SReadOnlyHierarchyView::GetItemText

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 95 · prototype

```
UE_API FText SReadOnlyHierarchyView::GetItemText(TSharedPtr<FItem> Item) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110275)

<a id="sym-1111701"></a>

## SReadOnlyHierarchyView::GetIconBrush

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 96 · prototype

```
UE_API const FSlateBrush * SReadOnlyHierarchyView::GetIconBrush(TSharedPtr<FItem> Item) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110276)

<a id="sym-1111702"></a>

## SReadOnlyHierarchyView::GetIconToolTipText

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 97 · prototype

```
UE_API FText SReadOnlyHierarchyView::GetIconToolTipText(TSharedPtr<FItem> Item) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110277)

<a id="sym-1111703"></a>

## SReadOnlyHierarchyView::GetWidgetToolTipText

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 98 · prototype

```
UE_API FText SReadOnlyHierarchyView::GetWidgetToolTipText(TSharedPtr<FItem> Item) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110278)

<a id="sym-1111704"></a>

## SReadOnlyHierarchyView::GetFilterStringsForItem

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 99 · prototype

```
UE_API void SReadOnlyHierarchyView::GetFilterStringsForItem(TSharedPtr<FItem> Item,TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110281)

<a id="sym-1111705"></a>

## SReadOnlyHierarchyView::FindItem

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 100 · prototype

```
UE_API TSharedPtr<FItem> SReadOnlyHierarchyView::FindItem(const TArray<TSharedPtr<FItem>> & RootItems,FName Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1111706"></a>

## SReadOnlyHierarchyView::OnSelectionChanged

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 101 · prototype

```
UE_API void SReadOnlyHierarchyView::OnSelectionChanged(TSharedPtr<FItem> Selected,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110271)

<a id="sym-1111707"></a>

## SReadOnlyHierarchyView::RebuildTree

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 103 · prototype

```
UE_API void SReadOnlyHierarchyView::RebuildTree()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110289)

<a id="sym-1111708"></a>

## SReadOnlyHierarchyView::BuildWidgetChildren

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 104 · prototype

```
UE_API void SReadOnlyHierarchyView::BuildWidgetChildren(const UWidget * Widget,TSharedPtr<FItem> Parent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110288)

<a id="sym-1111709"></a>

## SReadOnlyHierarchyView::SetItemExpansionRecursive

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 106 · prototype

```
UE_API void SReadOnlyHierarchyView::SetItemExpansionRecursive(TSharedPtr<FItem> Item,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110273)

<a id="sym-1111710"></a>

## SReadOnlyHierarchyView::ExpandAll

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 107 · prototype

```
UE_API void SReadOnlyHierarchyView::ExpandAll()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110290)

<a id="sym-1111711"></a>

## SReadOnlyHierarchyView::GetItemName

Source/Editor/UMGEditor/Public/Hierarchy/SReadOnlyHierarchyView.h, строка 109 · prototype

```
UE_API FName SReadOnlyHierarchyView::GetItemName(const TSharedPtr<FItem> & Item) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110270)

<a id="sym-1111712"></a>

## IClipboardExtension::AppendToClipboard

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 30 · prototype

```
void IClipboardExtension::AppendToClipboard(const UWidget * Widget,const FExportArgs & ExportArgs)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111713"></a>

## IClipboardExtension::CanAppendToClipboard

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 31 · prototype

```
bool IClipboardExtension::CanAppendToClipboard(const UWidget * Widget) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111714"></a>

## IClipboardExtension::ProcessImportedText

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 32 · prototype

```
void IClipboardExtension::ProcessImportedText(const UWidgetBlueprint * WidgetBlueprint,const FString & TextToImport,UPackage * & TempPackage)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111715"></a>

## IClipboardExtension::CanImportFromClipboard

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 33 · prototype

```
bool IClipboardExtension::CanImportFromClipboard(const UWidget * Widget) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111716"></a>

## IClipboardExtension::ImportDataToWidget

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 34 · prototype

```
void IClipboardExtension::ImportDataToWidget(const UWidget * Widget,FName OldWidgetName)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111717"></a>

## IClipboardExtension::CanWidgetAcceptPaste

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 35 · prototype

```
bool IClipboardExtension::CanWidgetAcceptPaste(const UWidget * Widget) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111718"></a>

## IClipboardExtension::~IClipboardExtension

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 37 · prototype

```
IClipboardExtension::~IClipboardExtension()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111719"></a>

## FClipboardExtensibilityManager::AddExtension

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 46 · function

```
void FClipboardExtensibilityManager::AddExtension(const TSharedRef<IClipboardExtension> & Extension)
```

AST · строки 46–52

```
48 Если (ensure(!Extensions.Contains(Extension)))
50   Вызывает Extensions.Add(Extension)
```

<a id="sym-1111720"></a>

## FClipboardExtensibilityManager::RemoveExtension

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 54 · function

```
void FClipboardExtensibilityManager::RemoveExtension(const TSharedRef<IClipboardExtension> & Extension)
```

AST · строки 54–58

```
56 Объявляет — int32 NumRemoved = Extensions.RemoveSingleSwap(Extension);
57 Вызывает ensure(NumRemoved == 1)
```

<a id="sym-1111721"></a>

## FClipboardExtensibilityManager::GetExtensions

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 60 · function

```
const TArrayView<const TSharedPtr<IClipboardExtension>> FClipboardExtensibilityManager::GetExtensions() const
```

AST · строки 60–63

```
62 Возвращает Extensions
```

<a id="sym-1111722"></a>

## IHasClipboardExtensibility::GetClipboardExtensibilityManager

Source/Editor/UMGEditor/Public/IHasClipboardExtensibility.h, строка 73 · prototype

```
TSharedPtr<FClipboardExtensibilityManager> IHasClipboardExtensibility::GetClipboardExtensibilityManager()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111723"></a>

## IDesignerExtensionFactory::~IDesignerExtensionFactory

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 14 · prototype

```
IDesignerExtensionFactory::~IDesignerExtensionFactory()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111724"></a>

## IDesignerExtensionFactory::CreateDesignerExtension

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 15 · prototype

```
TSharedRef<FDesignerExtension> IDesignerExtensionFactory::CreateDesignerExtension() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111725"></a>

## IHasDesignerExtensibility::~IHasDesignerExtensibility

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 24 · prototype

```
IHasDesignerExtensibility::~IHasDesignerExtensibility()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111726"></a>

## IHasDesignerExtensibility::GetDesignerExtensibilityManager

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 25 · prototype

```
TSharedPtr<FDesignerExtensibilityManager> IHasDesignerExtensibility::GetDesignerExtensibilityManager()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111727"></a>

## FDesignerExtensibilityManager::AddDesignerExtension

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 35 · function

```
void FDesignerExtensibilityManager::AddDesignerExtension(const TSharedRef<FDesignerExtension> & Extension)
```

Передаёт управление ExternalExtensions.AddUnique с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ExternalExtensions.AddUnique(Extension)
```

<a id="sym-1111728"></a>

## FDesignerExtensibilityManager::RemoveDesignerExtension

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 41 · function

```
void FDesignerExtensibilityManager::RemoveDesignerExtension(const TSharedRef<FDesignerExtension> & Extension)
```

Передаёт управление ExternalExtensions.RemoveSingle с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает ExternalExtensions.RemoveSingle(Extension)
```

<a id="sym-1111729"></a>

## FDesignerExtensibilityManager::GetExternalDesignerExtensions

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 47 · function

```
const TArray<TSharedRef<FDesignerExtension>> & FDesignerExtensibilityManager::GetExternalDesignerExtensions() const
```

Границы Ctags · строки 47–50

```
49 Возвращает ExternalExtensions
```

<a id="sym-1111730"></a>

## FDesignerExtensibilityManager::AddDesignerExtensionFactory

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 52 · function

```
void FDesignerExtensibilityManager::AddDesignerExtensionFactory(const TSharedRef<IDesignerExtensionFactory> & Extension)
```

Передаёт управление ExternalExtensionFactories.AddUnique с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ExternalExtensionFactories.AddUnique(Extension)
```

<a id="sym-1111731"></a>

## FDesignerExtensibilityManager::RemoveDesignerExtensionFactory

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 57 · function

```
void FDesignerExtensibilityManager::RemoveDesignerExtensionFactory(const TSharedRef<IDesignerExtensionFactory> & Extension)
```

Передаёт управление ExternalExtensionFactories.RemoveSingle с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает ExternalExtensionFactories.RemoveSingle(Extension)
```

<a id="sym-1111732"></a>

## FDesignerExtensibilityManager::GetExternalDesignerExtensionFactories

Source/Editor/UMGEditor/Public/IHasDesignerExtensibility.h, строка 62 · function

```
const TArray<TSharedRef<IDesignerExtensionFactory>> & FDesignerExtensibilityManager::GetExternalDesignerExtensionFactories() const
```

Границы Ctags · строки 62–65

```
64 Возвращает ExternalExtensionFactories
```

<a id="sym-1111733"></a>

## IPropertyBindingExtension::CanExtend

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 29 · prototype

```
bool IPropertyBindingExtension::CanExtend(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<const IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111734"></a>

## IPropertyBindingExtension::CreateMenuExtender

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 30 · prototype

```
TSharedPtr<FExtender> IPropertyBindingExtension::CreateMenuExtender(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111735"></a>

## IPropertyBindingExtension::ClearCurrentValue

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 31 · prototype

```
void IPropertyBindingExtension::ClearCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111736"></a>

## IPropertyBindingExtension::GetCurrentValue

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 32 · prototype

```
TOptional<FName> IPropertyBindingExtension::GetCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111737"></a>

## IPropertyBindingExtension::GetCurrentIcon

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 33 · prototype

```
const FSlateBrush * IPropertyBindingExtension::GetCurrentIcon(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111738"></a>

## IPropertyBindingExtension::GetCurrentIconColor

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 34 · prototype

```
TOptional<FLinearColor> IPropertyBindingExtension::GetCurrentIconColor(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111739"></a>

## IPropertyBindingExtension::OnDrop

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 35 · prototype

```
EDropResult IPropertyBindingExtension::OnDrop(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111740"></a>

## IPropertyBindingExtension::OnGenerateMenu

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 36 · function

```
TSharedRef<SWidget> IPropertyBindingExtension::OnGenerateMenu(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle,TWeakPtr<IDetailsView> DetailsView)
```

AST · строки 36–36

```
36 Возвращает SNullWidget::NullWidget
```

<a id="sym-1111741"></a>

## IPropertyBindingExtension::ShouldAllowEditingValue

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 37 · function

```
bool IPropertyBindingExtension::ShouldAllowEditingValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1111742"></a>

## IPropertyBindingExtension::CreateMenuExtender

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 40 · function

```
TSharedPtr<FExtender> IPropertyBindingExtension::CreateMenuExtender(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,const FProperty * Property)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-1111743"></a>

## IPropertyBindingExtension::CanExtend

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 42 · function

```
bool IPropertyBindingExtension::CanExtend(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1111744"></a>

## IPropertyBindingExtension::ClearCurrentValue

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 44 · function

```
void IPropertyBindingExtension::ClearCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,const FProperty * Property)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1111745"></a>

## IPropertyBindingExtension::GetCurrentValue

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 46 · function

```
TOptional<FName> IPropertyBindingExtension::GetCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,const FProperty * Property) const
```

AST · строки 46–46

```
46 Возвращает TOptional<FName>()
```

<a id="sym-1111746"></a>

## IPropertyBindingExtension::GetCurrentIcon

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 48 · function

```
const FSlateBrush * IPropertyBindingExtension::GetCurrentIcon(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–48

```
48 Возвращает nullptr
```

<a id="sym-1111747"></a>

## IPropertyBindingExtension::GetCurrentIconColor

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 50 · function

```
TOptional<FLinearColor> IPropertyBindingExtension::GetCurrentIconColor(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,const FProperty * Property) const
```

AST · строки 50–50

```
50 Возвращает TOptional<FLinearColor>()
```

<a id="sym-1111748"></a>

## FPropertyBindingExtensibilityManager::AddExtension

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 59 · function

```
void FPropertyBindingExtensibilityManager::AddExtension(const TSharedRef<IPropertyBindingExtension> & Extension)
```

Передаёт управление Extensions.AddUnique с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Extensions.AddUnique(Extension)
```

<a id="sym-1111749"></a>

## FPropertyBindingExtensibilityManager::RemoveExtension

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 64 · function

```
void FPropertyBindingExtensibilityManager::RemoveExtension(const TSharedRef<IPropertyBindingExtension> & Extension)
```

Передаёт управление Extensions.RemoveSingle с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Extensions.RemoveSingle(Extension)
```

<a id="sym-1111750"></a>

## FPropertyBindingExtensibilityManager::GetExtensions

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 69 · function

```
const TArray<TSharedPtr<IPropertyBindingExtension>> & FPropertyBindingExtensibilityManager::GetExtensions() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Extensions
```

<a id="sym-1111751"></a>

## IHasPropertyBindingExtensibility::GetPropertyBindingExtensibilityManager

Source/Editor/UMGEditor/Public/IHasPropertyBindingExtensibility.h, строка 82 · prototype

```
TSharedPtr<FPropertyBindingExtensibilityManager> IHasPropertyBindingExtensibility::GetPropertyBindingExtensibilityManager()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111752"></a>

## IWidgetContextMenuExtension::~IWidgetContextMenuExtension

Source/Editor/UMGEditor/Public/IHasWidgetContextMenuExtensibility.h, строка 13 · prototype

```
IWidgetContextMenuExtension::~IWidgetContextMenuExtension()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111753"></a>

## IWidgetContextMenuExtension::ExtendContextMenu

Source/Editor/UMGEditor/Public/IHasWidgetContextMenuExtensibility.h, строка 15 · prototype

```
void IWidgetContextMenuExtension::ExtendContextMenu(FMenuBuilder & MenuBuilder,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,FVector2D TargetLocation) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111754"></a>

## FWidgetContextMenuExtensibilityManager::AddExtension

Source/Editor/UMGEditor/Public/IHasWidgetContextMenuExtensibility.h, строка 24 · function

```
void FWidgetContextMenuExtensibilityManager::AddExtension(const TSharedRef<IWidgetContextMenuExtension> & Extension)
```

AST · строки 24–30

```
26 Если (ensure(!Extensions.Contains(Extension)))
28   Вызывает Extensions.Add(Extension)
```

<a id="sym-1111755"></a>

## FWidgetContextMenuExtensibilityManager::RemoveExtension

Source/Editor/UMGEditor/Public/IHasWidgetContextMenuExtensibility.h, строка 32 · function

```
void FWidgetContextMenuExtensibilityManager::RemoveExtension(const TSharedRef<IWidgetContextMenuExtension> & Extension)
```

AST · строки 32–36

```
34 Объявляет — int32 NumRemoved = Extensions.RemoveSingleSwap(Extension);
35 Вызывает ensure(NumRemoved == 1)
```

<a id="sym-1111756"></a>

## FWidgetContextMenuExtensibilityManager::GetExtensions

Source/Editor/UMGEditor/Public/IHasWidgetContextMenuExtensibility.h, строка 38 · function

```
TArrayView<const TSharedPtr<IWidgetContextMenuExtension>> FWidgetContextMenuExtensibilityManager::GetExtensions() const
```

AST · строки 38–41

```
40 Возвращает Extensions
```

<a id="sym-1111757"></a>

## IHasWidgetContextMenuExtensibility::GetWidgetContextMenuExtensibilityManager

Source/Editor/UMGEditor/Public/IHasWidgetContextMenuExtensibility.h, строка 51 · prototype

```
TSharedPtr<FWidgetContextMenuExtensibilityManager> IHasWidgetContextMenuExtensibility::GetWidgetContextMenuExtensibilityManager()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111758"></a>

## IWidgetDragDropExtension::~IWidgetDragDropExtension

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 13 · prototype

```
IWidgetDragDropExtension::~IWidgetDragDropExtension()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1111759"></a>

## IWidgetDragDropExtension::ShouldPreventDropOnTarget

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 15 · prototype

```
bool IWidgetDragDropExtension::ShouldPreventDropOnTarget(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111760"></a>

## IWidgetDragDropExtension::GetDropFailureText

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 16 · prototype

```
FText IWidgetDragDropExtension::GetDropFailureText(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111761"></a>

## FWidgetDragDropExtensibilityManager::AddExtension

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 25 · function

```
void FWidgetDragDropExtensibilityManager::AddExtension(const TSharedRef<IWidgetDragDropExtension> & Extension)
```

AST · строки 25–31

```
27 Если (ensure(!Extensions.Contains(Extension)))
29   Вызывает Extensions.Add(Extension)
```

<a id="sym-1111762"></a>

## FWidgetDragDropExtensibilityManager::RemoveExtension

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 33 · function

```
void FWidgetDragDropExtensibilityManager::RemoveExtension(const TSharedRef<IWidgetDragDropExtension> & Extension)
```

AST · строки 33–37

```
35 Объявляет — int32 NumRemoved = Extensions.RemoveSingleSwap(Extension);
36 Вызывает ensure(NumRemoved == 1)
```

<a id="sym-1111763"></a>

## FWidgetDragDropExtensibilityManager::GetExtensions

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 39 · function

```
TArrayView<const TSharedPtr<IWidgetDragDropExtension>> FWidgetDragDropExtensibilityManager::GetExtensions() const
```

AST · строки 39–42

```
41 Возвращает Extensions
```

<a id="sym-1111764"></a>

## IHasWidgetDragDropExtensibility::GetWidgetDragDropExtensibilityManager

Source/Editor/UMGEditor/Public/IHasWidgetDragDropExtensibility.h, строка 52 · prototype

```
TSharedPtr<FWidgetDragDropExtensibilityManager> IHasWidgetDragDropExtensibility::GetWidgetDragDropExtensibilityManager()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111765"></a>

## IUMGDesigner::GetPreviewScale

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 31 · prototype

```
float IUMGDesigner::GetPreviewScale() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111766"></a>

## IUMGDesigner::GetSelectedWidgets

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 34 · prototype

```
const TSet<FWidgetReference> & IUMGDesigner::GetSelectedWidgets() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111767"></a>

## IUMGDesigner::GetSelectedWidget

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 37 · prototype

```
FWidgetReference IUMGDesigner::GetSelectedWidget() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111768"></a>

## IUMGDesigner::GetTransformMode

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 40 · prototype

```
ETransformMode::Type IUMGDesigner::GetTransformMode() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111769"></a>

## IUMGDesigner::GetDesignerGeometry

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 43 · prototype

```
FGeometry IUMGDesigner::GetDesignerGeometry() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111770"></a>

## IUMGDesigner::GetWidgetGeometry

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 48 · prototype

```
bool IUMGDesigner::GetWidgetGeometry(const FWidgetReference & Widget,FGeometry & Geometry) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111771"></a>

## IUMGDesigner::GetWidgetGeometry

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 53 · prototype

```
bool IUMGDesigner::GetWidgetGeometry(const UWidget * PreviewWidget,FGeometry & Geometry) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111772"></a>

## IUMGDesigner::MakeGeometryWindowLocal

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 58 · prototype

```
FGeometry IUMGDesigner::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111773"></a>

## IUMGDesigner::GetWidgetParentGeometry

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 63 · prototype

```
bool IUMGDesigner::GetWidgetParentGeometry(const FWidgetReference & Widget,FGeometry & Geometry) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111774"></a>

## IUMGDesigner::MarkDesignModifed

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 68 · prototype

```
void IUMGDesigner::MarkDesignModifed(bool bRequiresRecompile)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111775"></a>

## IUMGDesigner::PushDesignerMessage

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 73 · prototype

```
void IUMGDesigner::PushDesignerMessage(const FText & Message)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111776"></a>

## IUMGDesigner::PopDesignerMessage

Source/Editor/UMGEditor/Public/IUMGDesigner.h, строка 78 · prototype

```
void IUMGDesigner::PopDesignerMessage()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111777"></a>

## UE::UMG::Editor::FPreviewMode::SetSelectedObject

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 19 · prototype

```
UE_API void UE::UMG::Editor::FPreviewMode::SetSelectedObject(TArray<TWeakObjectPtr<UObject>> Objects)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110608)

<a id="sym-1111778"></a>

## UE::UMG::Editor::FPreviewMode::SetSelectedObject

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 20 · prototype

```
UE_API void UE::UMG::Editor::FPreviewMode::SetSelectedObject(TArrayView<UObject * > Objects)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110609)

<a id="sym-1111779"></a>

## UE::UMG::Editor::FPreviewMode::GetSelectedObjectList

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 21 · prototype

```
UE_API TArray<UObject * > UE::UMG::Editor::FPreviewMode::GetSelectedObjectList() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110610)

<a id="sym-1111780"></a>

## UE::UMG::Editor::FPreviewMode::OnSelectedObjectChanged

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 23 · function

```
FSimpleMulticastDelegate & UE::UMG::Editor::FPreviewMode::OnSelectedObjectChanged()
```

Границы Ctags · строки 23–26

```
25 Возвращает SelectedObjectChangedDelegate
```

<a id="sym-1111781"></a>

## UE::UMG::Editor::FPreviewMode::SetPreviewWidget

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 28 · prototype

```
UE_API void UE::UMG::Editor::FPreviewMode::SetPreviewWidget(UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110611)

<a id="sym-1111782"></a>

## UE::UMG::Editor::FPreviewMode::GetPreviewWidget

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 30 · function

```
UUserWidget * UE::UMG::Editor::FPreviewMode::GetPreviewWidget() const
```

Возвращает результат PreviewWidget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает PreviewWidget.Get()
```

<a id="sym-1111783"></a>

## UE::UMG::Editor::FPreviewMode::OnPreviewWidgetChanged

Source/Editor/UMGEditor/Public/Preview/PreviewMode.h, строка 35 · function

```
FSimpleMulticastDelegate & UE::UMG::Editor::FPreviewMode::OnPreviewWidgetChanged()
```

Границы Ctags · строки 35–38

```
37 Возвращает PreviewWidgetChangedDelegate
```

<a id="sym-1111784"></a>

## UWidgetDesignerSettings::UWidgetDesignerSettings

Source/Editor/UMGEditor/Public/Settings/WidgetDesignerSettings.h, строка 41 · prototype

```
UE_API UWidgetDesignerSettings::UWidgetDesignerSettings()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110630)

<a id="sym-1111785"></a>

## UWidgetDesignerSettings::GetSectionText

Source/Editor/UMGEditor/Public/Settings/WidgetDesignerSettings.h, строка 44 · prototype

```
UE_API FText UWidgetDesignerSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110631)

<a id="sym-1111786"></a>

## UWidgetDesignerSettings::GetSectionDescription

Source/Editor/UMGEditor/Public/Settings/WidgetDesignerSettings.h, строка 45 · prototype

```
UE_API FText UWidgetDesignerSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110632)

<a id="sym-1111787"></a>

## USlateVectorArtDataFactory::FactoryCreateNew

Source/Editor/UMGEditor/Public/SlateVectorArtDataFactory.h, строка 23 · prototype

```
UObject * USlateVectorArtDataFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110648)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-1111788"></a>

## FWidgetTemplateBlueprintClass::FWidgetTemplateBlueprintClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 30 · prototype

```
UE_API FWidgetTemplateBlueprintClass::FWidgetTemplateBlueprintClass(const FAssetData & InWidgetAssetData,TSubclassOf<UUserWidget> InUserWidgetClass={})
```

[Разбор связанной реализации](symbols-1111.md#sym-1110734)

Комментарий исходника

```
Constructor
@param InWidgetAssetData The FAssetData for the widget blueprint asset
@param InUserWidgetClass The user-created widget class that will be created by this template
@param bCacheParentClass True means we will search for parent class and cache, this is a slow operation, but useful for BPGCs.
```

<a id="sym-1111789"></a>

## FWidgetTemplateBlueprintClass::~FWidgetTemplateBlueprintClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 36 · prototype

```
UE_API FWidgetTemplateBlueprintClass::~FWidgetTemplateBlueprintClass()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110735)

Комментарий исходника

```
Destructor
```

<a id="sym-1111790"></a>

## FWidgetTemplateBlueprintClass::GetCategory

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 39 · prototype

```
UE_API FText FWidgetTemplateBlueprintClass::GetCategory() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110736)

Комментарий исходника

```
Gets the category for the widget
```

<a id="sym-1111791"></a>

## FWidgetTemplateBlueprintClass::Create

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 42 · prototype

```
UE_API UWidget * FWidgetTemplateBlueprintClass::Create(UWidgetTree * Tree)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110737)

Комментарий исходника

```
Creates an instance of the widget for the tree.
```

<a id="sym-1111792"></a>

## FWidgetTemplateBlueprintClass::GetIcon

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 45 · prototype

```
UE_API const FSlateBrush * FWidgetTemplateBlueprintClass::GetIcon() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110738)

Комментарий исходника

```
The icon coming from the default object of the class
```

<a id="sym-1111793"></a>

## FWidgetTemplateBlueprintClass::GetToolTip

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 48 · prototype

```
UE_API TSharedRef<IToolTip> FWidgetTemplateBlueprintClass::GetToolTip() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110739)

Комментарий исходника

```
Gets the tooltip widget for this palette item.
```

<a id="sym-1111794"></a>

## FWidgetTemplateBlueprintClass::OnDoubleClicked

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 51 · prototype

```
UE_API FReply FWidgetTemplateBlueprintClass::OnDoubleClicked()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110740)

Комментарий исходника

```
Opens the widget blueprint for edit
```

<a id="sym-1111795"></a>

## FWidgetTemplateBlueprintClass::Supports

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateBlueprintClass.h, строка 54 · prototype

```
UE_API bool FWidgetTemplateBlueprintClass::Supports(UClass * InClass)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110741)

Комментарий исходника

```
Returns true if the supplied class is supported by this template
```

<a id="sym-1111796"></a>

## FWidgetTemplateClass::FWidgetTemplateClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 23 · prototype

```
UE_API FWidgetTemplateClass::FWidgetTemplateClass(TSubclassOf<UWidget> InWidgetClass)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110743)

Комментарий исходника

```
Constructor
```

<a id="sym-1111797"></a>

## FWidgetTemplateClass::FWidgetTemplateClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 25 · prototype

```
UE_API FWidgetTemplateClass::FWidgetTemplateClass(const FAssetData & InWidgetAssetData,TSubclassOf<UWidget> InWidgetClass)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110744)

<a id="sym-1111798"></a>

## FWidgetTemplateClass::~FWidgetTemplateClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 28 · prototype

```
UE_API FWidgetTemplateClass::~FWidgetTemplateClass()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110745)

Комментарий исходника

```
Destructor
```

<a id="sym-1111799"></a>

## FWidgetTemplateClass::GetCategory

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 31 · prototype

```
UE_API FText FWidgetTemplateClass::GetCategory() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110746)

Комментарий исходника

```
Gets the category for the widget
```

<a id="sym-1111800"></a>

## FWidgetTemplateClass::Create

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 34 · prototype

```
UE_API UWidget * FWidgetTemplateClass::Create(UWidgetTree * Tree)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110747)

Комментарий исходника

```
Creates an instance of the widget for the tree.
```

<a id="sym-1111801"></a>

## FWidgetTemplateClass::GetIcon

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 37 · prototype

```
UE_API const FSlateBrush * FWidgetTemplateClass::GetIcon() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110748)

Комментарий исходника

```
The icon coming from the default object of the class
```

<a id="sym-1111802"></a>

## FWidgetTemplateClass::GetToolTip

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 40 · prototype

```
UE_API TSharedRef<IToolTip> FWidgetTemplateClass::GetToolTip() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110749)

Комментарий исходника

```
Gets the tooltip widget for this palette item.
```

<a id="sym-1111803"></a>

## FWidgetTemplateClass::GetToolTipText

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 43 · prototype

```
UE_API FText FWidgetTemplateClass::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110750)

Комментарий исходника

```
Gets the tooltip text for this palette item (the text that GetToolTip wraps into an IToolTip widget).
```

<a id="sym-1111804"></a>

## FWidgetTemplateClass::GetFilterStrings

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 46 · prototype

```
UE_API void FWidgetTemplateClass::GetFilterStrings(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110751)

Комментарий исходника

```
@param OutStrings - Returns an array of strings used for filtering/searching this widget template.
```

<a id="sym-1111805"></a>

## FWidgetTemplateClass::GetWidgetClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 49 · function

```
TWeakObjectPtr<UClass> FWidgetTemplateClass::GetWidgetClass() const
```

AST · строки 49–49

```
49 Возвращает WidgetClass
```

<a id="sym-1111806"></a>

## FWidgetTemplateClass::GetWidgetAssetData

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 52 · function

```
const FAssetData & FWidgetTemplateClass::GetWidgetAssetData()
```

Границы Ctags · строки 52–52

```
52 Возвращает WidgetAssetData
```

<a id="sym-1111807"></a>

## FWidgetTemplateClass::FWidgetTemplateClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 56 · prototype

```
UE_API FWidgetTemplateClass::FWidgetTemplateClass()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110742)

Комментарий исходника

```
Creates a widget template class without any class reference
```

<a id="sym-1111808"></a>

## FWidgetTemplateClass::OnObjectsReplaced

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 59 · prototype

```
UE_API void FWidgetTemplateClass::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110752)

Комментарий исходника

```
Called when objects need to be swapped out for new versions, like after a blueprint recompile.
```

<a id="sym-1111809"></a>

## FWidgetTemplateClass::CreateNamed

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateClass.h, строка 62 · prototype

```
UE_API UWidget * FWidgetTemplateClass::CreateNamed(class UWidgetTree * Tree,FName NameOverride)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110753)

Комментарий исходника

```
Constructs the widget template with an overridden object name.
```

<a id="sym-1111810"></a>

## FWidgetTemplateImageClass::FWidgetTemplateImageClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateImageClass.h, строка 25 · prototype

```
UE_API FWidgetTemplateImageClass::FWidgetTemplateImageClass(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110754)

Комментарий исходника

```
Constructor.
@param	InAssetData		The asset data used to create the widget
```

<a id="sym-1111811"></a>

## FWidgetTemplateImageClass::~FWidgetTemplateImageClass

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateImageClass.h, строка 27 · prototype

```
UE_API FWidgetTemplateImageClass::~FWidgetTemplateImageClass()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110755)

<a id="sym-1111812"></a>

## FWidgetTemplateImageClass::Create

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateImageClass.h, строка 30 · prototype

```
UE_API UWidget * FWidgetTemplateImageClass::Create(UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110756)

Комментарий исходника

```
Creates an instance of the widget for the tree
```

<a id="sym-1111813"></a>

## FWidgetTemplateImageClass::Supports

Source/Editor/UMGEditor/Public/Templates/WidgetTemplateImageClass.h, строка 33 · prototype

```
UE_API bool FWidgetTemplateImageClass::Supports(UClass * InClass)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110757)

Комментарий исходника

```
Returns true if the supplied class is supported by this template
```

<a id="sym-1111814"></a>

## FUIComponentUtils::FUIComponentClassFilter::IsClassAllowed

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 31 · prototype

```
bool FUIComponentUtils::FUIComponentClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110801)

<a id="sym-1111815"></a>

## FUIComponentUtils::FUIComponentClassFilter::IsUnloadedClassAllowed

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 33 · prototype

```
bool FUIComponentUtils::FUIComponentClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110802)

<a id="sym-1111816"></a>

## FUIComponentUtils::CreateClassViewerInitializationOptions

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 36 · prototype

```
UE_API FClassViewerInitializationOptions FUIComponentUtils::CreateClassViewerInitializationOptions(const TSet<const UClass * > & ExistingComponentClasses=TSet<const UClass * > ())
```

[Разбор связанной реализации](symbols-1111.md#sym-1110795)

<a id="sym-1111817"></a>

## FUIComponentUtils::OnWidgetRenamed

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 38 · prototype

```
UE_API void FUIComponentUtils::OnWidgetRenamed(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const FName & OldVarName,const FName & NewVarName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110796)

<a id="sym-1111818"></a>

## FUIComponentUtils::OnWidgetRenamed

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 41 · function

```
void FUIComponentUtils::OnWidgetRenamed(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const FName & OldVarName,const FName & NewVarName)
```

AST · строки 41–44

```
43 Вызывает OnWidgetRenamed(&BlueprintEditor.Get(), WidgetBlueprint, OldVarName, NewVarName)
```

<a id="sym-1111819"></a>

## FUIComponentUtils::ReplaceComponentVariableReferences

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 46 · prototype

```
UE_API void FUIComponentUtils::ReplaceComponentVariableReferences(UWidgetBlueprint * WidgetBlueprint,const FName & OldWidgetName,const FName & NewWidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110797)

<a id="sym-1111820"></a>

## FUIComponentUtils::AddComponent

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 48 · prototype

```
UE_API UWidget * FUIComponentUtils::AddComponent(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const UClass * ComponentClass,const FName WidgetName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110798)

<a id="sym-1111821"></a>

## FUIComponentUtils::AddComponent

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 51 · prototype

```
UE_API void FUIComponentUtils::AddComponent(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,const UClass * ComponentClass,const FName WidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110803)

<a id="sym-1111822"></a>

## FUIComponentUtils::RemoveComponent

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 53 · prototype

```
UE_API bool FUIComponentUtils::RemoveComponent(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const UClass * ComponentClass,const FName WidgetName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110799)

<a id="sym-1111823"></a>

## FUIComponentUtils::RemoveComponent

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 56 · prototype

```
UE_API void FUIComponentUtils::RemoveComponent(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,const UClass * ComponentClass,const FName WidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110804)

<a id="sym-1111824"></a>

## FUIComponentUtils::MoveComponent

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 58 · prototype

```
UE_API bool FUIComponentUtils::MoveComponent(FWidgetBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,const UClass * ComponentClassToMove,const UClass * RelativeToComponentClass,const FName WidgetName,bool bMoveAfter,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110800)

<a id="sym-1111825"></a>

## FUIComponentUtils::MoveComponent

Source/Editor/UMGEditor/Public/UIComponentUtils.h, строка 61 · prototype

```
UE_API void FUIComponentUtils::MoveComponent(const TSharedRef<FWidgetBlueprintEditor> & BlueprintEditor,const UClass * ComponentClassToMove,const UClass * RelativeToComponentClass,const FName WidgetName,bool bMoveAfter)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110805)

<a id="sym-1111826"></a>

## UUIComponentWidgetBlueprintExtension::UUIComponentWidgetBlueprintExtension

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 27 · prototype

```
UE_API UUIComponentWidgetBlueprintExtension::UUIComponentWidgetBlueprintExtension(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1111.md#sym-1110806)

<a id="sym-1111827"></a>

## UUIComponentWidgetBlueprintExtension::AddComponent

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 32 · prototype

```
UE_API UUIComponent * UUIComponentWidgetBlueprintExtension::AddComponent(const UClass * ComponentClass,FName OwnerName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110821)

<a id="sym-1111828"></a>

## UUIComponentWidgetBlueprintExtension::AddOrReplaceComponent

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 33 · prototype

```
UE_API UUIComponent * UUIComponentWidgetBlueprintExtension::AddOrReplaceComponent(UUIComponent * Component,FName OwnerName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110823)

<a id="sym-1111829"></a>

## UUIComponentWidgetBlueprintExtension::RemoveComponent

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 34 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::RemoveComponent(const UClass * ComponentClass,FName OwnerName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110808)

<a id="sym-1111830"></a>

## UUIComponentWidgetBlueprintExtension::MoveComponent

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 35 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::MoveComponent(FName OwnerName,const UClass * ComponentClass,const UClass * RelativeToComponentClass,bool bMoveAfter)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110809)

<a id="sym-1111831"></a>

## UUIComponentWidgetBlueprintExtension::GetComponentsFor

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 36 · prototype

```
UE_API TArray<UUIComponent * > UUIComponentWidgetBlueprintExtension::GetComponentsFor(const UWidget * Target) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110810)

<a id="sym-1111832"></a>

## UUIComponentWidgetBlueprintExtension::GetComponent

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 37 · prototype

```
UE_API UUIComponent * UUIComponentWidgetBlueprintExtension::GetComponent(const UClass * ComponentClass,FName OwnerName) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110812)

<a id="sym-1111833"></a>

## UUIComponentWidgetBlueprintExtension::ValidateComponents

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 38 · prototype

```
UE_API EDataValidationResult UUIComponentWidgetBlueprintExtension::ValidateComponents(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110813)

<a id="sym-1111834"></a>

## UUIComponentWidgetBlueprintExtension::GetOrCreateExtension

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 40 · prototype

```
UE_API UUIComponentUserWidgetExtension * UUIComponentWidgetBlueprintExtension::GetOrCreateExtension(UUserWidget * PreviewWidget)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110820)

<a id="sym-1111835"></a>

## UUIComponentWidgetBlueprintExtension::RenameWidget

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 41 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::RenameWidget(const FName & OldVarName,const FName & NewVarName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110815)

<a id="sym-1111836"></a>

## UUIComponentWidgetBlueprintExtension::ReplaceComponentVariableReferences

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 42 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::ReplaceComponentVariableReferences(const FName & OldWidgetName,const FName & NewWidgetName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110816)

<a id="sym-1111837"></a>

## UUIComponentWidgetBlueprintExtension::VerifyContainer

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 44 · prototype

```
UE_API bool UUIComponentWidgetBlueprintExtension::VerifyContainer(UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110818)

<a id="sym-1111838"></a>

## UUIComponentWidgetBlueprintExtension::HandleBeginCompilation

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 47 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::HandleBeginCompilation(FWidgetBlueprintCompilerContext & InCreationContext)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110824)

<a id="sym-1111839"></a>

## UUIComponentWidgetBlueprintExtension::HandleCleanAndSanitizeClass

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 48 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::HandleCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110825)

<a id="sym-1111840"></a>

## UUIComponentWidgetBlueprintExtension::HandlePopulateGeneratedVariables

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 49 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::HandlePopulateGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110826)

<a id="sym-1111841"></a>

## UUIComponentWidgetBlueprintExtension::HandleFinishCompilingClass

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 50 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::HandleFinishCompilingClass(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110828)

<a id="sym-1111842"></a>

## UUIComponentWidgetBlueprintExtension::HandleValidateGeneratedClass

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 51 · prototype

```
UE_API bool UUIComponentWidgetBlueprintExtension::HandleValidateGeneratedClass(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110829)

<a id="sym-1111843"></a>

## UUIComponentWidgetBlueprintExtension::HandleEndCompilation

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 53 · prototype

```
UE_API void UUIComponentWidgetBlueprintExtension::HandleEndCompilation()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110830)

<a id="sym-1111844"></a>

## UUIComponentWidgetBlueprintExtension::DuplicateContainer

Source/Editor/UMGEditor/Public/UIComponentWidgetBlueprintExtension.h, строка 56 · prototype

```
UE_API UUIComponentContainer * UUIComponentWidgetBlueprintExtension::DuplicateContainer(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110807)

<a id="sym-1111845"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUMGEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1111846"></a>

## IUMGEditorModule::GetRegisteredCompiler

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 36 · prototype

```
class:FWidgetBlueprintCompiler * IUMGEditorModule::GetRegisteredCompiler()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111847"></a>

## IUMGEditorModule::DECLARE_EVENT_TwoParams

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 38 · prototype

```
IUMGEditorModule::DECLARE_EVENT_TwoParams(IUMGEditorModule,FOnRegisterTabs,const FWidgetBlueprintApplicationMode &,FWorkflowAllowedTabSet &)
```

Явное объявление · строки 38–38

```
Объявляет событие. Аргументы объявления — (IUMGEditorModule,FOnRegisterTabs,const FWidgetBlueprintApplicationMode &,FWorkflowAllowedTabSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1111848"></a>

## IUMGEditorModule::OnRegisterTabsForEditor

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 39 · prototype

```
FOnRegisterTabs & IUMGEditorModule::OnRegisterTabsForEditor()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111849"></a>

## IUMGEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 41 · prototype

```
IUMGEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FWidgetEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<FWidgetBlueprintEditor>)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FWidgetEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<FWidgetBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1111850"></a>

## IUMGEditorModule::AddWidgetEditorToolbarExtender

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 44 · prototype

```
void IUMGEditorModule::AddWidgetEditorToolbarExtender(FWidgetEditorToolbarExtender && InToolbarExtender)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111851"></a>

## IUMGEditorModule::GetAllWidgetEditorToolbarExtenders

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 47 · prototype

```
TArrayView<FWidgetEditorToolbarExtender> IUMGEditorModule::GetAllWidgetEditorToolbarExtenders()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111852"></a>

## IUMGEditorModule::AddWidgetCustomizationExtender

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 50 · prototype

```
void IUMGEditorModule::AddWidgetCustomizationExtender(const TSharedRef<IBlueprintWidgetCustomizationExtender> & WidgetCustomizationExtender)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111853"></a>

## IUMGEditorModule::RemoveWidgetCustomizationExtender

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 53 · prototype

```
void IUMGEditorModule::RemoveWidgetCustomizationExtender(const TSharedRef<IBlueprintWidgetCustomizationExtender> & WidgetCustomizationExtender)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111854"></a>

## IUMGEditorModule::GetAllWidgetCustomizationExtenders

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 56 · prototype

```
TArrayView<TSharedRef<IBlueprintWidgetCustomizationExtender>> IUMGEditorModule::GetAllWidgetCustomizationExtenders()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111855"></a>

## IUMGEditorModule::DECLARE_EVENT_OneParam

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 59 · prototype

```
IUMGEditorModule::DECLARE_EVENT_OneParam(IUMGEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (IUMGEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1111856"></a>

## IUMGEditorModule::OnRegisterLayoutExtensions

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 60 · prototype

```
FOnRegisterLayoutExtensions & IUMGEditorModule::OnRegisterLayoutExtensions()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111857"></a>

## IUMGEditorModule::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 62 · prototype

```
IUMGEditorModule::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<IPropertyTypeCustomization>,FOnGetInstancePropertyTypeCustomizationInstance,TWeakPtr<FWidgetBlueprintEditor> Editor)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IPropertyTypeCustomization>,FOnGetInstancePropertyTypeCustomizationInstance,TWeakPtr<FWidgetBlueprintEditor> Editor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1111858"></a>

## IUMGEditorModule::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 64 · prototype

```
void IUMGEditorModule::RegisterInstancedCustomPropertyTypeLayout(FTopLevelAssetPath Type,FOnGetInstancePropertyTypeCustomizationInstance)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111859"></a>

## IUMGEditorModule::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 67 · prototype

```
void IUMGEditorModule::UnregisterInstancedCustomPropertyTypeLayout(FTopLevelAssetPath Type)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111860"></a>

## IUMGEditorModule::GetAllInstancedCustomPropertyTypeLayout

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 76 · prototype

```
TArrayView<const FCustomPropertyTypeLayout> IUMGEditorModule::GetAllInstancedCustomPropertyTypeLayout() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111861"></a>

## IUMGEditorModule::DECLARE_EVENT_OneParam

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 84 · prototype

```
IUMGEditorModule::DECLARE_EVENT_OneParam(IUMGEditorModule,FOnWidgetBlueprintCreated,FWidgetBlueprintCreatedArgs)
```

Явное объявление · строки 84–84

```
Объявляет событие. Аргументы объявления — (IUMGEditorModule,FOnWidgetBlueprintCreated,FWidgetBlueprintCreatedArgs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1111862"></a>

## IUMGEditorModule::OnWidgetBlueprintCreated

Source/Editor/UMGEditor/Public/UMGEditorModule.h, строка 87 · prototype

```
FOnWidgetBlueprintCreated & IUMGEditorModule::OnWidgetBlueprintCreated()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1111863"></a>

## UUMGEditorProjectSettings::UUMGEditorProjectSettings

Source/Editor/UMGEditor/Public/UMGEditorProjectSettings.h, строка 32 · prototype

```
UE_API UUMGEditorProjectSettings::UUMGEditorProjectSettings()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110625)

<a id="sym-1111864"></a>

## UUMGEditorProjectSettings::GetSectionText

Source/Editor/UMGEditor/Public/UMGEditorProjectSettings.h, строка 35 · prototype

```
UE_API FText UUMGEditorProjectSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110626)

<a id="sym-1111865"></a>

## UUMGEditorProjectSettings::GetSectionDescription

Source/Editor/UMGEditor/Public/UMGEditorProjectSettings.h, строка 36 · prototype

```
UE_API FText UUMGEditorProjectSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110627)

<a id="sym-1111866"></a>

## UUMGEditorProjectSettings::PostEditChangeChainProperty

Source/Editor/UMGEditor/Public/UMGEditorProjectSettings.h, строка 41 · prototype

```
UE_API void UUMGEditorProjectSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110628)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1111867"></a>

## FWidgetBlueprintDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 38 · prototype

```
FWidgetBlueprintDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FGetAssetTagsWithContext,const UWidgetBlueprint *,FAssetRegistryTagsContext)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
delegate for generating widget asset registry tags.
```

<a id="sym-1111868"></a>

## FWidgetBlueprintDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 39 · prototype

```
FWidgetBlueprintDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FGetAssetTags,const UWidgetBlueprint *,TArray<UObject::FAssetRegistryTag> &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1111869"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 53 · prototype

```
UE_API FEditorPropertyPathSegment::FEditorPropertyPathSegment()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110883)

<a id="sym-1111870"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 54 · prototype

```
UE_API FEditorPropertyPathSegment::FEditorPropertyPathSegment(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110884)

<a id="sym-1111871"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 55 · prototype

```
UE_API FEditorPropertyPathSegment::FEditorPropertyPathSegment(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110885)

<a id="sym-1111872"></a>

## FEditorPropertyPathSegment::FEditorPropertyPathSegment

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 56 · prototype

```
UE_API FEditorPropertyPathSegment::FEditorPropertyPathSegment(const UEdGraph * InFunctionGraph)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110886)

<a id="sym-1111873"></a>

## FEditorPropertyPathSegment::GetStruct

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 58 · function

```
UStruct * FEditorPropertyPathSegment::GetStruct() const
```

AST · строки 58–58

```
58 Возвращает Struct
```

<a id="sym-1111874"></a>

## FEditorPropertyPathSegment::GetMember

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 59 · prototype

```
UE_API FFieldVariant FEditorPropertyPathSegment::GetMember() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110889)

<a id="sym-1111875"></a>

## FEditorPropertyPathSegment::Rebase

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 61 · prototype

```
UE_API void FEditorPropertyPathSegment::Rebase(UBlueprint * SegmentBase)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110887)

<a id="sym-1111876"></a>

## FEditorPropertyPathSegment::ValidateMember

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 62 · prototype

```
UE_API bool FEditorPropertyPathSegment::ValidateMember(FDelegateProperty * DelegateProperty,FText & OutError) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110888)

<a id="sym-1111877"></a>

## FEditorPropertyPathSegment::GetMemberName

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 64 · prototype

```
UE_API FName FEditorPropertyPathSegment::GetMemberName() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110890)

<a id="sym-1111878"></a>

## FEditorPropertyPathSegment::GetMemberDisplayText

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 65 · prototype

```
UE_API FText FEditorPropertyPathSegment::GetMemberDisplayText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110891)

<a id="sym-1111879"></a>

## FEditorPropertyPathSegment::GetMemberGuid

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 66 · prototype

```
UE_API FGuid FEditorPropertyPathSegment::GetMemberGuid() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110892)

<a id="sym-1111880"></a>

## FEditorPropertyPath::FEditorPropertyPath

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 100 · prototype

```
UE_API FEditorPropertyPath::FEditorPropertyPath()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110893)

<a id="sym-1111881"></a>

## FEditorPropertyPath::FEditorPropertyPath

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 103 · prototype

```
UE_API FEditorPropertyPath::FEditorPropertyPath(const TArray<FFieldVariant> & BindingChain)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110894)

<a id="sym-1111882"></a>

## FEditorPropertyPath::Rebase

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 106 · prototype

```
UE_API bool FEditorPropertyPath::Rebase(UBlueprint * SegmentBase)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110895)

<a id="sym-1111883"></a>

## FEditorPropertyPath::IsEmpty

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 109 · function

```
bool FEditorPropertyPath::IsEmpty() const
```

AST · строки 109–109

```
109 Возвращает Segments.Num() == 0
```

<a id="sym-1111884"></a>

## FEditorPropertyPath::Validate

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 112 · prototype

```
UE_API bool FEditorPropertyPath::Validate(FDelegateProperty * Destination,FText & OutError) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110896)

<a id="sym-1111885"></a>

## FEditorPropertyPath::GetDisplayText

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 115 · prototype

```
UE_API FText FEditorPropertyPath::GetDisplayText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110897)

<a id="sym-1111886"></a>

## FEditorPropertyPath::ToPropertyPath

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 118 · prototype

```
UE_API FDynamicPropertyPath FEditorPropertyPath::ToPropertyPath() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110898)

<a id="sym-1111887"></a>

## FDelegateEditorBinding::GENERATED_USTRUCT_BODY

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 131 · prototype

```
FDelegateEditorBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1111888"></a>

## FDelegateEditorBinding::operator ==

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 160 · function

```
bool FDelegateEditorBinding::operator ==(const FDelegateEditorBinding & Other) const
```

AST · строки 160–165

```
164 Возвращает ObjectName == Other.ObjectName && PropertyName == Other.PropertyName
```

<a id="sym-1111889"></a>

## FDelegateEditorBinding::IsAttributePropertyBinding

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 167 · prototype

```
UE_API bool FDelegateEditorBinding::IsAttributePropertyBinding(class UWidgetBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110899)

<a id="sym-1111890"></a>

## FDelegateEditorBinding::DoesBindingTargetExist

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 169 · prototype

```
UE_API bool FDelegateEditorBinding::DoesBindingTargetExist(UWidgetBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110900)

<a id="sym-1111891"></a>

## FDelegateEditorBinding::IsBindingValid

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 171 · prototype

```
UE_API bool FDelegateEditorBinding::IsBindingValid(UClass * Class,class UWidgetBlueprint * Blueprint,FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110901)

<a id="sym-1111892"></a>

## FDelegateEditorBinding::ToRuntimeBinding

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 173 · prototype

```
UE_API FDelegateRuntimeBinding FDelegateEditorBinding::ToRuntimeBinding(class UWidgetBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110902)

<a id="sym-1111893"></a>

## UWidgetBlueprint::OnVariableAdded

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 257 · prototype

```
UE_API void UWidgetBlueprint::OnVariableAdded(const FName & VariableName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110918)

<a id="sym-1111894"></a>

## UWidgetBlueprint::OnVariableRenamed

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 258 · prototype

```
UE_API void UWidgetBlueprint::OnVariableRenamed(const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110919)

<a id="sym-1111895"></a>

## UWidgetBlueprint::OnVariableRemoved

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 259 · prototype

```
UE_API void UWidgetBlueprint::OnVariableRemoved(const FName & VariableName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110920)

<a id="sym-1111896"></a>

## UWidgetBlueprint::PostLoad

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 265 · prototype

```
UE_API void UWidgetBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110922)

Комментарий исходника

```
UObject interface
```

<a id="sym-1111897"></a>

## UWidgetBlueprint::PostDuplicate

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 266 · prototype

```
UE_API void UWidgetBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110925)

<a id="sym-1111898"></a>

## UWidgetBlueprint::PreSave

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 269 · prototype

```
UE_API void UWidgetBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110907)

<a id="sym-1111899"></a>

## UWidgetBlueprint::GetAssetRegistryTags

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 273 · prototype

```
UE_API void UWidgetBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110908)

<a id="sym-1111900"></a>

## UWidgetBlueprint::NotifyGraphRenamed

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 274 · prototype

```
UE_API void UWidgetBlueprint::NotifyGraphRenamed(class UEdGraph * Graph,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110909)

<a id="sym-1111901"></a>

## UWidgetBlueprint::IsDataValid

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 275 · prototype

```
UE_API EDataValidationResult UWidgetBlueprint::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110912)

<a id="sym-1111902"></a>

## UWidgetBlueprint::DetectSlateWidgetLeaks

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 276 · prototype

```
UE_API bool UWidgetBlueprint::DetectSlateWidgetLeaks(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110913)

<a id="sym-1111903"></a>

## UWidgetBlueprint::FindDiffs

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 277 · prototype

```
UE_API bool UWidgetBlueprint::FindDiffs(const UBlueprint * OtherBlueprint,FDiffResults & Results) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110915)

<a id="sym-1111904"></a>

## UWidgetBlueprint::Serialize

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 280 · prototype

```
UE_API void UWidgetBlueprint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110921)

<a id="sym-1111905"></a>

## UWidgetBlueprint::GetWidgetTemplatePackage

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 282 · prototype

```
UE_API UPackage * UWidgetBlueprint::GetWidgetTemplatePackage() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110942)

<a id="sym-1111906"></a>

## UWidgetBlueprint::ReplaceDeprecatedNodes

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 284 · prototype

```
UE_API void UWidgetBlueprint::ReplaceDeprecatedNodes()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110904)

<a id="sym-1111907"></a>

## UWidgetBlueprint::GetBlueprintClass

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 287 · prototype

```
UE_API UClass * UWidgetBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110926)

Комментарий исходника

```
~ Begin UBlueprint Interface
```

<a id="sym-1111908"></a>

## UWidgetBlueprint::AllowsDynamicBinding

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 289 · prototype

```
UE_API bool UWidgetBlueprint::AllowsDynamicBinding() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110927)

<a id="sym-1111909"></a>

## UWidgetBlueprint::SupportsInputEvents

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 291 · prototype

```
UE_API bool UWidgetBlueprint::SupportsInputEvents() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110928)

<a id="sym-1111910"></a>

## UWidgetBlueprint::SupportedByDefaultBlueprintFactory

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 293 · function

```
bool UWidgetBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–296

```
295 Возвращает false
```

<a id="sym-1111911"></a>

## UWidgetBlueprint::GetReparentingRules

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 298 · prototype

```
UE_API void UWidgetBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110933)

<a id="sym-1111912"></a>

## UWidgetBlueprint::AlwaysCompileOnLoad

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 301 · function

```
bool UWidgetBlueprint::AlwaysCompileOnLoad() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–301

```
301 Возвращает true
```

<a id="sym-1111913"></a>

## UWidgetBlueprint::GatherDependencies

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 304 · prototype

```
UE_API void UWidgetBlueprint::GatherDependencies(TSet<TWeakObjectPtr<UBlueprint>> & InDependencies) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110929)

<a id="sym-1111914"></a>

## UWidgetBlueprint::IsWidgetFreeFromCircularReferences

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 307 · prototype

```
UE_API bool UWidgetBlueprint::IsWidgetFreeFromCircularReferences(UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110934)

Комментарий исходника

```
Returns true if the supplied user widget will not create a circular reference when added to this blueprint
```

<a id="sym-1111915"></a>

## UWidgetBlueprint::HasCircularReferences

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 310 · prototype

```
UE_API TValueOrError<void,UWidget * > UWidgetBlueprint::HasCircularReferences() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110940)

<a id="sym-1111916"></a>

## UWidgetBlueprint::HasConflictingWidgetNamesFromInheritance

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 312 · prototype

```
UE_API TValueOrError<void,TSet<UWidget * >> UWidgetBlueprint::HasConflictingWidgetNamesFromInheritance() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110941)

<a id="sym-1111917"></a>

## UWidgetBlueprint::ValidateGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 315 · prototype

```
UE_API bool UWidgetBlueprint::ValidateGeneratedClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110931)

<a id="sym-1111918"></a>

## UWidgetBlueprint::GetCompilerForWidgetBP

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 317 · prototype

```
UE_API TSharedPtr<FKismetCompilerContext> UWidgetBlueprint::GetCompilerForWidgetBP(UBlueprint * BP,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110932)

<a id="sym-1111919"></a>

## UWidgetBlueprint::UpdateTickabilityStats

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 320 · prototype

```
UE_API void UWidgetBlueprint::UpdateTickabilityStats(bool & OutHasLatentActions,bool & OutHasAnimations,bool & OutClassRequiresNativeTick)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110944)

<a id="sym-1111920"></a>

## UWidgetBlueprint::UpdateTickabilityStatsAndInputRegistration

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 323 · prototype

```
UE_API void UWidgetBlueprint::UpdateTickabilityStatsAndInputRegistration(bool & OutHasLatentActions,bool & OutHasAnimations,bool & OutClassRequiresNativeTick,bool & OutClassRequiresInputReg)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110945)

Комментарий исходника

```
Queries the parent widget chain to determine which features we can enable/disable based on what is needed.
```

<a id="sym-1111921"></a>

## UWidgetBlueprint::ArePropertyBindingsAllowed

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 325 · prototype

```
UE_API bool UWidgetBlueprint::ArePropertyBindingsAllowed() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110946)

<a id="sym-1111922"></a>

## UWidgetBlueprint::GetInheritedAvailableNamedSlots

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 328 · prototype

```
UE_API TArray<FName> UWidgetBlueprint::GetInheritedAvailableNamedSlots() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110947)

Комментарий исходника

```
Gets any named slots exposed by the parent generated class that can be slotted into by the subclass.
```

<a id="sym-1111923"></a>

## UWidgetBlueprint::GetInheritedNamedSlotsWithContentInSameTree

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 331 · prototype

```
UE_API TSet<FName> UWidgetBlueprint::GetInheritedNamedSlotsWithContentInSameTree() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110948)

Комментарий исходника

```
Gets named slots exposed by the parent generated class that already have content in the parent widget tree.
```

<a id="sym-1111924"></a>

## UWidgetBlueprint::GetRelevantSettings

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 333 · prototype

```
UE_API UWidgetEditingProjectSettings * UWidgetBlueprint::GetRelevantSettings()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110949)

<a id="sym-1111925"></a>

## UWidgetBlueprint::GetRelevantSettings

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 334 · prototype

```
UE_API const UWidgetEditingProjectSettings * UWidgetBlueprint::GetRelevantSettings() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110950)

<a id="sym-1111926"></a>

## UWidgetBlueprint::LoadModulesRequiredForCompilation

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 338 · prototype

```
UE_API void UWidgetBlueprint::LoadModulesRequiredForCompilation()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110951)

<a id="sym-1111927"></a>

## UWidgetBlueprint::FixupLegacySequencePlayerCalls

Source/Editor/UMGEditor/Public/WidgetBlueprint.h, строка 342 · prototype

```
UE_API void UWidgetBlueprint::FixupLegacySequencePlayerCalls()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110924)

<a id="sym-1111928"></a>

## FWidgetBlueprintCompiler::FWidgetBlueprintCompiler

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 29 · prototype

```
UE_API FWidgetBlueprintCompiler::FWidgetBlueprintCompiler()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110969)

<a id="sym-1111929"></a>

## FWidgetBlueprintCompiler::CanCompile

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 31 · prototype

```
UE_API bool FWidgetBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110970)

<a id="sym-1111930"></a>

## FWidgetBlueprintCompiler::PreCompile

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 32 · prototype

```
UE_API void FWidgetBlueprintCompiler::PreCompile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110971)

<a id="sym-1111931"></a>

## FWidgetBlueprintCompiler::Compile

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 33 · prototype

```
UE_API void FWidgetBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110972)

<a id="sym-1111932"></a>

## FWidgetBlueprintCompiler::PostCompile

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 34 · prototype

```
UE_API void FWidgetBlueprintCompiler::PostCompile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110973)

<a id="sym-1111933"></a>

## FWidgetBlueprintCompiler::GetBlueprintTypesForClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 35 · prototype

```
UE_API bool FWidgetBlueprintCompiler::GetBlueprintTypesForClass(UClass * ParentClass,UClass * & OutBlueprintClass,UClass * & OutBlueprintGeneratedClass) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110974)

<a id="sym-1111934"></a>

## FWidgetBlueprintCompilerContext::FWidgetBlueprintCompilerContext

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 60 · prototype

```
UE_API FWidgetBlueprintCompilerContext::FWidgetBlueprintCompilerContext(UWidgetBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110975)

<a id="sym-1111935"></a>

## FWidgetBlueprintCompilerContext::~FWidgetBlueprintCompilerContext

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 61 · prototype

```
UE_API FWidgetBlueprintCompilerContext::~FWidgetBlueprintCompilerContext()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110977)

<a id="sym-1111936"></a>

## FWidgetBlueprintCompilerContext::ValidateWidgetAnimations

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 68 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::ValidateWidgetAnimations()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111010)

Комментарий исходника

```
Checks if the animations' bindings are valid. Shows a compiler warning if any of the animations have a null track, urging the user
to delete said track to avoid performance hitches when playing said null tracks in large user widgets.
```

<a id="sym-1111937"></a>

## FWidgetBlueprintCompilerContext::ValidateDesiredFocusWidgetName

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 71 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::ValidateDesiredFocusWidgetName()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111012)

Комментарий исходника

```
Validates the Desired Focus name to make sure it's part of the Widget Tree.
```

<a id="sym-1111938"></a>

## FWidgetBlueprintCompilerContext::CreateSchema

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 74 · prototype

```
UE_API UEdGraphSchema_K2 * FWidgetBlueprintCompilerContext::CreateSchema()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110979)

Комментарий исходника

```
~ Begin FKismetCompilerContext
```

<a id="sym-1111939"></a>

## FWidgetBlueprintCompilerContext::CreateFunctionList

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 75 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::CreateFunctionList()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110980)

<a id="sym-1111940"></a>

## FWidgetBlueprintCompilerContext::SpawnNewClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 76 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111020)

<a id="sym-1111941"></a>

## FWidgetBlueprintCompilerContext::OnNewClassSet

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 77 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111021)

<a id="sym-1111942"></a>

## FWidgetBlueprintCompilerContext::PrecompileFunction

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 78 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::PrecompileFunction(FKismetFunctionContext & Context,EInternalCompilerFlags InternalFlags)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111022)

<a id="sym-1111943"></a>

## FWidgetBlueprintCompilerContext::CleanAndSanitizeClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 79 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * ClassToClean,UObject * & InOutOldCDO)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110984)

<a id="sym-1111944"></a>

## FWidgetBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 80 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & SubObjectsToSave,UBlueprintGeneratedClass * ClassToClean)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110987)

<a id="sym-1111945"></a>

## FWidgetBlueprintCompilerContext::EnsureProperGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 81 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & TargetClass)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111013)

<a id="sym-1111946"></a>

## FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 82 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::PopulateBlueprintGeneratedVariables()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111014)

<a id="sym-1111947"></a>

## FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 83 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::CreateClassVariablesFromBlueprint()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110989)

<a id="sym-1111948"></a>

## FWidgetBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 84 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110992)

<a id="sym-1111949"></a>

## FWidgetBlueprintCompilerContext::FinishCompilingClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 85 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::FinishCompilingClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111003)

<a id="sym-1111950"></a>

## FWidgetBlueprintCompilerContext::ValidateGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 86 · prototype

```
UE_API bool FWidgetBlueprintCompilerContext::ValidateGeneratedClass(UBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111024)

<a id="sym-1111951"></a>

## FWidgetBlueprintCompilerContext::OnPostCDOCompiled

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 87 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111011)

<a id="sym-1111952"></a>

## FWidgetBlueprintCompilerContext::SanitizeBindings

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 90 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::SanitizeBindings(UBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110994)

<a id="sym-1111953"></a>

## FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 91 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::ValidateAndFixUpVariableGuids()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110995)

<a id="sym-1111954"></a>

## FWidgetBlueprintCompilerContext::VerifyEventReplysAreNotEmpty

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 93 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::VerifyEventReplysAreNotEmpty(FKismetFunctionContext & Context)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111023)

<a id="sym-1111955"></a>

## FWidgetBlueprintCompilerContext::VerifyFieldNotifyFunction

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 94 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::VerifyFieldNotifyFunction(FKismetFunctionContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1111956"></a>

## FWidgetBlueprintCompilerContext::WidgetBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 97 · function

```
UWidgetBlueprint * FWidgetBlueprintCompilerContext::WidgetBlueprint() const
```

AST · строки 97–97

```
97 Возвращает Cast<UWidgetBlueprint>(Blueprint)
```

<a id="sym-1111957"></a>

## FWidgetBlueprintCompilerContext::AddExtension

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 99 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::AddExtension(UWidgetBlueprintGeneratedClass * Class,UWidgetBlueprintGeneratedClassExtension * Extension)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111026)

<a id="sym-1111958"></a>

## FWidgetBlueprintCompilerContext::AddGeneratedVariable

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 100 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::AddGeneratedVariable(FBPVariableDescription && VariableDescription) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111027)

<a id="sym-1111959"></a>

## FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::AddGeneratedVariable

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 105 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::AddGeneratedVariable(FBPVariableDescription && VariableDescription) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110954)

<a id="sym-1111960"></a>

## FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::GetWidgetBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 106 · prototype

```
UE_API UWidgetBlueprint * FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::GetWidgetBlueprint() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110955)

<a id="sym-1111961"></a>

## FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::FPopulateGeneratedVariablesContext

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 110 · prototype

```
UE_API FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext::FPopulateGeneratedVariablesContext(FWidgetBlueprintCompilerContext & InContext)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110953)

<a id="sym-1111962"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateVariable

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 117 · prototype

```
UE_API FProperty * FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateVariable(const FName Name,const FEdGraphPinType & Type) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110957)

<a id="sym-1111963"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 118 · prototype

```
UE_API FMulticastDelegateProperty * FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable(const FName Name,const FEdGraphPinType & Type) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110958)

<a id="sym-1111964"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 119 · prototype

```
UE_API FMulticastDelegateProperty * FWidgetBlueprintCompilerContext::FCreateVariableContext::CreateMulticastDelegateVariable(const FName Name) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110959)

<a id="sym-1111965"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::AddGeneratedFunctionGraph

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 120 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::FCreateVariableContext::AddGeneratedFunctionGraph(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110960)

<a id="sym-1111966"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetWidgetBlueprint

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 121 · prototype

```
UE_API UWidgetBlueprint * FWidgetBlueprintCompilerContext::FCreateVariableContext::GetWidgetBlueprint() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110961)

<a id="sym-1111967"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetSkeletonGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 123 · prototype

```
UE_API UWidgetBlueprintGeneratedClass * FWidgetBlueprintCompilerContext::FCreateVariableContext::GetSkeletonGeneratedClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110962)

<a id="sym-1111968"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 124 · prototype

```
UE_API UWidgetBlueprintGeneratedClass * FWidgetBlueprintCompilerContext::FCreateVariableContext::GetGeneratedClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110963)

<a id="sym-1111969"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::GetCompileType

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 125 · prototype

```
UE_API EKismetCompileType::Type FWidgetBlueprintCompilerContext::FCreateVariableContext::GetCompileType() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110964)

<a id="sym-1111970"></a>

## FWidgetBlueprintCompilerContext::FCreateVariableContext::FCreateVariableContext

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 129 · prototype

```
UE_API FWidgetBlueprintCompilerContext::FCreateVariableContext::FCreateVariableContext(FWidgetBlueprintCompilerContext & InContext)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110956)

<a id="sym-1111971"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedFunctionGraph

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 136 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedFunctionGraph(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110966)

<a id="sym-1111972"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedUbergraphPage

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 137 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::FCreateFunctionContext::AddGeneratedUbergraphPage(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110967)

<a id="sym-1111973"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::GetGeneratedClass

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 138 · prototype

```
UE_API UWidgetBlueprintGeneratedClass * FWidgetBlueprintCompilerContext::FCreateFunctionContext::GetGeneratedClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110968)

<a id="sym-1111974"></a>

## FWidgetBlueprintCompilerContext::FCreateFunctionContext::FCreateFunctionContext

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 142 · prototype

```
UE_API FWidgetBlueprintCompilerContext::FCreateFunctionContext::FCreateFunctionContext(FWidgetBlueprintCompilerContext & InContext)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110965)

<a id="sym-1111975"></a>

## FWidgetBlueprintCompilerContext::UpdateGeneratedClassWidgetTree

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 147 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::UpdateGeneratedClassWidgetTree(UWidgetBlueprint * WidgetBP,UWidgetBlueprintGeneratedClass * BPGClass,UWidgetTree * OldWidgetTree,FCompilerResultsLog * MessageLog)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110999)

Комментарий исходника

```
Duplicate the widget tree of the passed widget blueprint and assign it as the widget tree of the passed generated class.
```

<a id="sym-1111976"></a>

## FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 148 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::ClearGeneratedClassWidgetTree(UWidgetBlueprintGeneratedClass * WBC_ToClean,bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-1111.md#sym-1111000)

<a id="sym-1111977"></a>

## FWidgetBlueprintCompilerContext::FixAbandonedWidgetTree

Source/Editor/UMGEditor/Public/WidgetBlueprintCompiler.h, строка 151 · prototype

```
UE_API void FWidgetBlueprintCompilerContext::FixAbandonedWidgetTree(UWidgetBlueprint * WidgetBP)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110998)

<a id="sym-1111978"></a>

## FWidgetBlueprintEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 48 · prototype

```
FWidgetBlueprintEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHoveredWidgetSet,const FWidgetReference &)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoveredWidgetSet,const FWidgetReference &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1111979"></a>

## FWidgetBlueprintEditor::FWidgetBlueprintEditor

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 69 · prototype

```
UE_API FWidgetBlueprintEditor::FWidgetBlueprintEditor()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111030)

<a id="sym-1111980"></a>

## FWidgetBlueprintEditor::~FWidgetBlueprintEditor

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 71 · prototype

```
UE_API FWidgetBlueprintEditor::~FWidgetBlueprintEditor()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111031)

<a id="sym-1111981"></a>

## FWidgetBlueprintEditor::InitWidgetBlueprintEditor

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 73 · prototype

```
UE_API void FWidgetBlueprintEditor::InitWidgetBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111033)

<a id="sym-1111982"></a>

## FWidgetBlueprintEditor::Tick

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 76 · prototype

```
UE_API void FWidgetBlueprintEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111088)

Комментарий исходника

```
~ Begin FBlueprintEditor interface
```

<a id="sym-1111983"></a>

## FWidgetBlueprintEditor::PostUndo

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 77 · prototype

```
UE_API void FWidgetBlueprintEditor::PostUndo(bool bSuccessful)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111093)

<a id="sym-1111984"></a>

## FWidgetBlueprintEditor::PostRedo

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 78 · prototype

```
UE_API void FWidgetBlueprintEditor::PostRedo(bool bSuccessful)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111094)

<a id="sym-1111985"></a>

## FWidgetBlueprintEditor::Compile

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 79 · prototype

```
UE_API void FWidgetBlueprintEditor::Compile()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111124)

<a id="sym-1111986"></a>

## FWidgetBlueprintEditor::OnRequestClose

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 83 · prototype

```
UE_API bool FWidgetBlueprintEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111125)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-1111987"></a>

## FWidgetBlueprintEditor::AddReferencedObjects

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 87 · prototype

```
UE_API void FWidgetBlueprintEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111090)

Комментарий исходника

```
~ Begin FGCObjectInterface interface
```

<a id="sym-1111988"></a>

## FWidgetBlueprintEditor::GetToolkitContextFName

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 91 · prototype

```
UE_API FName FWidgetBlueprintEditor::GetToolkitContextFName() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111049)

Комментарий исходника

```
~ Begin IToolkit interface
```

<a id="sym-1111989"></a>

## FWidgetBlueprintEditor::GetToolkitFName

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 92 · prototype

```
UE_API FName FWidgetBlueprintEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111050)

<a id="sym-1111990"></a>

## FWidgetBlueprintEditor::GetBaseToolkitName

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 93 · prototype

```
UE_API FText FWidgetBlueprintEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111051)

<a id="sym-1111991"></a>

## FWidgetBlueprintEditor::GetWorldCentricTabPrefix

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 94 · prototype

```
UE_API FString FWidgetBlueprintEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111052)

<a id="sym-1111992"></a>

## FWidgetBlueprintEditor::GetWorldCentricTabColorScale

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 95 · prototype

```
UE_API FLinearColor FWidgetBlueprintEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111053)

<a id="sym-1111993"></a>

## FWidgetBlueprintEditor::InitToolMenuContext

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 96 · prototype

```
UE_API void FWidgetBlueprintEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111054)

<a id="sym-1111994"></a>

## FWidgetBlueprintEditor::OnToolkitHostingStarted

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 97 · prototype

```
UE_API void FWidgetBlueprintEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111126)

<a id="sym-1111995"></a>

## FWidgetBlueprintEditor::OnToolkitHostingFinished

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 98 · prototype

```
UE_API void FWidgetBlueprintEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111127)

<a id="sym-1111996"></a>

## FWidgetBlueprintEditor::GetWidgetBlueprintObj

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 102 · prototype

```
UE_API class UWidgetBlueprint * FWidgetBlueprintEditor::GetWidgetBlueprintObj() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111109)

Комментарий исходника

```
@return The widget blueprint currently being edited in this editor
```

<a id="sym-1111997"></a>

## FWidgetBlueprintEditor::GetPreview

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 105 · prototype

```
UE_API UUserWidget * FWidgetBlueprintEditor::GetPreview() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111110)

Комментарий исходника

```
@return The preview widget.
```

<a id="sym-1111998"></a>

## FWidgetBlueprintEditor::GetPreviewScene

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 108 · prototype

```
UE_API FPreviewScene * FWidgetBlueprintEditor::GetPreviewScene()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111111)

Комментарий исходника

```
@return The preview scene that owns the preview widget.
```

<a id="sym-1111999"></a>

## FWidgetBlueprintEditor::IsSimulating

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 111 · prototype

```
UE_API bool FWidgetBlueprintEditor::IsSimulating() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111112)

<a id="sym-1112000"></a>

## FWidgetBlueprintEditor::SetIsSimulating

Source/Editor/UMGEditor/Public/WidgetBlueprintEditor.h, строка 114 · prototype

```
UE_API void FWidgetBlueprintEditor::SetIsSimulating(bool bSimulating)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111113)

