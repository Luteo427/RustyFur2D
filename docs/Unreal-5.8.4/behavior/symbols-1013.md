# Записи 1012001–1013000

[По модулям](README.md) · [Предыдущий том](symbols-1012.md) · [Следующий том](symbols-1014.md)

<a id="sym-1012001"></a>

## UK2Node_PromotableOperator::ConvertComparisonOperatorNode

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 334 · function

```
void UK2Node_PromotableOperator::ConvertComparisonOperatorNode(UEdGraphNode * Node,const FName NewOpName)
```

AST · строки 334–377

```
336 Объявляет — UK2Node_PromotableOperator* OpNode = Cast<UK2Node_PromotableOperator>(Node);
339 Если (!OpNode || !FTypePromotion::IsComparisonOpName(NewOpName))
341   Завершает вызов без значения
344 Объявляет — TArray<UEdGraphPin*> PinsToConsider;
345 Вызывает OpNode->GetPinsToConsider(PinsToConsider)
349 Если (PinsToConsider.IsEmpty())
351   Объявляет — UEdGraphPin* OutPin = OpNode->GetOutputPin();
354   Вызывает ensure(OutPin && OutPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
355   Вызывает PinsToConsider.Add(OutPin)
359 Если (const UFunction* BestMatchingFunc = FTypePromotion::FindBestMatchingFunc(NewOpName, PinsToConsider))
361   Объявляет — FScopedTransaction Transaction(LOCTEXT("PromotableOperatorComparisonOpConversion", "Convert operator node"));
362   Вызывает OpNode->Modify()
364   Записывает в OpNode->OperationName значение NewOpName
367   Вызывает ensure(FTypePromotion::IsComparisonFunc(BestMatchingFunc))
368   Вызывает UE_LOGF(LogBlueprint, Verbose, "Converting node '%ls' from '%ls' to '%ls'...", *GetNameSafe(OpNode), *OpNode->OperationName.ToString(), *NewOpName.ToString())
370   Вызывает OpNode->SetFromFunction(BestMatchingFunc)
371   Вызывает OpNode->ReconstructNode()
373 Иначе
375   Вызывает UE_LOGF(LogBlueprint, Error, "Failed to convert Convert node from '%ls' to '%ls'", *OpNode->OperationName.ToString(), *NewOpName.ToString())
```

<a id="sym-1012002"></a>

## UK2Node_PromotableOperator::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 379 · function

```
FText UK2Node_PromotableOperator::GetTooltipText() const
```

AST · строки 379–385

```
381 Объявляет — FFormatNamedArguments Args;
382 Вызывает Args.Add(TEXT("FunctionTooltip"), !HasAnyConnectionsOrDefaults() ? FTypePromotion::GetUserFacingOperatorName(OperationName) : Super::GetTooltipText())
384 Возвращает FText::Format(LOCTEXT("PromotableOpTooltipText", "{FunctionTooltip}\n\nTo go back to old math nodes, uncheck 'Enable Type Promotion' in the Blueprint Editor Settings. Both node types are supported."), Args)
```

<a id="sym-1012003"></a>

## UK2Node_PromotableOperator::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 387 · function

```
void UK2Node_PromotableOperator::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 387–407

```
389 Вызывает Super::PinDefaultValueChanged(Pin)
391 Если (bDefaultValueReentranceGuard)
393   Завершает вызов без значения
399 Объявляет — TGuardValue<bool> ReentranceGuard(bDefaultValueReentranceGuard, true);
403 Если (!HasAnyConnectionsOrDefaults())
405   Вызывает ResetNodeToWildcard()
```

<a id="sym-1012004"></a>

## UK2Node_PromotableOperator::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 409 · function

```
void UK2Node_PromotableOperator::NodeConnectionListChanged()
```

AST · строки 409–423

```
411 Вызывает Super::NodeConnectionListChanged()
415 Если (HasAnyConnectionsOrDefaults())
417   Вызывает UpdateOpName()
418   Вызывает UpdateFromBestMatchingFunction()
421   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-1012005"></a>

## UK2Node_PromotableOperator::PostPasteNode

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 425 · function

```
void UK2Node_PromotableOperator::PostPasteNode()
```

AST · строки 425–435

```
427 Вызывает Super::PostPasteNode()
431 Если (!HasAnyConnectionsOrDefaults())
433   Вызывает ResetNodeToWildcard()
```

<a id="sym-1012006"></a>

## UK2Node_PromotableOperator::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 440 · function

```
void UK2Node_PromotableOperator::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 440–612

```
442 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
444 Объявляет — const bool bValidOpName = UpdateOpName();
445 Если (!bValidOpName)
447   Вызывает UE_LOGF(LogBlueprint, Error, "Could not find matching operation name for this function!")
448   Вызывает CompilerContext.MessageLog.Error(TEXT("Could not find matching operation on '@@'!"), this)
449   Завершает вызов без значения
452 Объявляет — UEdGraphPin* OriginalOutputPin = GetOutputPin();
453 Объявляет — TArray<UEdGraphPin*> OriginalInputPins = GetInputPins();
456 Объявляет — UFunction* OpFunction = GetTargetFunction();
458 Если (!OpFunction)
460   Вызывает UE_LOGF(LogBlueprint, Error, "Could not find matching op function during expansion!")
461   Вызывает CompilerContext.MessageLog.Error(TEXT("Could not find matching op function during expansion on '@@'!"), this)
462   Завершает вызов без значения
464 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
467 Операция — struct FIntermediateCastPinHelper { UEdGraphPin* InputA = nullptr; UEdGraphPin* InputB = nullptr; UEdGraphPin* OutputPin = nullptr; UEdGraphPin* SelfPin = nullptr; UEdGraphPin* TolerancePin = nullptr; explicit FIntermediateCastPinHelper(UK2Node_CallFunction* NewOperator) { check(NewOperator); SelfPin = NewOperator->FindPin(UEdGraphSchema_K2::PN_Self); TolerancePin = NewOperator->FindPin(TolerancePin_Name, EGPD_Input); // Find inputs and outputs for (UEdGraphPin* Pin : NewOperator->Pins) { if (Pin == SelfPin || Pin == TolerancePin) { continue; } if (Pin->Direction == EEdGraphPinDirection::EGPD_Input) { if (!InputA) { InputA = Pin; } else if (!InputB) { InputB = Pin; } } else if (Pin->Direction == EEdGraphPinDirection::EGPD_Output) { OutputPin = Pin; } } } ~FIntermediateCastPinHelper() = default; }
510 Объявляет — UK2Node_CallFunction* PrevIntermediateNode = nullptr;
511 Объявляет — UEdGraphPin* PrevOutputPin = nullptr;
512 Объявляет — UEdGraphPin* MyTolerancePin = FindTolerancePin();
516 Объявляет — UFunction* BestFunc = OpFunction;
518 Если (!BestFunc)
520   Объявляет — TArray<UEdGraphPin*> PinsToConsider = { OriginalInputPins[0], OriginalInputPins[1], OriginalOutputPin };
527   Если (UFunction* Func = FTypePromotion::FindBestMatchingFunc(OperationName, PinsToConsider))
529     Записывает в BestFunc значение Func
533 Записывает в PrevIntermediateNode значение CreateIntermediateNode(this, BestFunc, CompilerContext, SourceGraph)
534 Объявляет — FIntermediateCastPinHelper NewOpHelper(PrevIntermediateNode);
535 Записывает в PrevOutputPin значение PrevIntermediateNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Output)
537 Объявляет — const bool bPinASuccess = UK2Node_PromotableOperator::CreateIntermediateCast(this, CompilerContext, SourceGraph, OriginalInputPins[0], NewOpHelper.InputA);
538 Объявляет — const bool bPinBSuccess = UK2Node_PromotableOperator::CreateIntermediateCast(this, CompilerContext, SourceGraph, OriginalInputPins[1], NewOpHelper.InputB);
540 Объявляет — const bool bToleranceSuccess = MyTolerancePin && NewOpHelper.TolerancePin ? UK2Node_PromotableOperator::CreateIntermediateCast(this, CompilerContext, SourceGraph, MyTolerancePin, NewOpHelper.TolerancePin) : true;
542 Если (!bPinASuccess || !bPinBSuccess || !bToleranceSuccess)
544   Вызывает CompilerContext.MessageLog.Error(TEXT("'@@' could not successfuly expand pins!"), PrevIntermediateNode)
549 Цикл — for (int32 i = NumFunctionInputs; i < NumAdditionalInputs + NumFunctionInputs; ++i)
551   Вызывает check(i > 0 && i < OriginalInputPins.Num())
552   Объявляет — FIntermediateCastPinHelper PrevNodeHelper(PrevIntermediateNode);
556   Объявляет — UFunction* BestMatchingFunc = OpFunction;
558   Объявляет — TArray<UEdGraphPin*> PinsToConsider = { PrevNodeHelper.OutputPin, OriginalInputPins[i], OriginalOutputPin };
565   Если (UFunction* Func = FTypePromotion::FindBestMatchingFunc(OperationName, PinsToConsider))
567     Записывает в BestMatchingFunc значение Func
571   Объявляет — UK2Node_CallFunction* NewIntermediateNode = CreateIntermediateNode(PrevIntermediateNode, BestMatchingFunc, CompilerContext, SourceGraph);
572   Объявляет — FIntermediateCastPinHelper NewOpHelper(NewIntermediateNode);
575   Объявляет — const bool bPinASuccess = CreateIntermediateCast(PrevIntermediateNode, CompilerContext, SourceGraph, NewOpHelper.InputA, PrevOutputPin);
578   Объявляет — const bool bPinBSuccess = CreateIntermediateCast(this, CompilerContext, SourceGraph, OriginalInputPins[i], NewOpHelper.InputB);
581   Объявляет — const bool bToleranceSuccess = MyTolerancePin && NewOpHelper.TolerancePin ? UK2Node_PromotableOperator::CreateIntermediateCast(this, CompilerContext, SourceGraph, MyTolerancePin, NewOpHelper.TolerancePin) : true;
583   Если (!bPinASuccess || !bPinBSuccess || !bToleranceSuccess)
585     Вызывает CompilerContext.MessageLog.Error(TEXT("'@@' could not successfuly expand additional pins!"), PrevIntermediateNode)
589   Записывает в PrevOutputPin значение NewOpHelper.OutputPin
590   Записывает в PrevIntermediateNode значение NewIntermediateNode
594 Если (OriginalOutputPin && PrevOutputPin)
596   Вызывает CompilerContext.MovePinLinksToIntermediate(*OriginalOutputPin, *PrevOutputPin)
601   Если (PrevOutputPin->LinkedTo.Num() == 0)
603     Вызывает CompilerContext.MessageLog.Error( *FText::Format(LOCTEXT("FailedOutputConnection_ErrorFmt", "Output pin type '{1}' is not compatible with input type of '{0}' on '@@'"), Schema->TypeToText(PrevOutputPin->PinType), Schema->TypeToText(OriginalOutputPin->PinType)).ToString(), PrevIntermediateNode )
```

<a id="sym-1012007"></a>

## UK2Node_PromotableOperator::ExpandNode::FIntermediateCastPinHelper::FIntermediateCastPinHelper

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 475 · function

```
UK2Node_PromotableOperator::ExpandNode::FIntermediateCastPinHelper::FIntermediateCastPinHelper(UK2Node_CallFunction * NewOperator)
```

AST · строки 475–505

```
477 Вызывает check(NewOperator)
478 Записывает в SelfPin значение NewOperator->FindPin(UEdGraphSchema_K2::PN_Self)
479 Записывает в TolerancePin значение NewOperator->FindPin(TolerancePin_Name, EGPD_Input)
482 Перебор — for (UEdGraphPin* Pin : NewOperator->Pins)
484   Если (Pin == SelfPin || Pin == TolerancePin)
486     Переходит к следующей итерации — continue;
489   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
491     Если (!InputA)
493       Записывает в InputA значение Pin
495     Иначе
495       Если (!InputB)
497         Записывает в InputB значение Pin
500   Иначе
500     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
502       Записывает в OutputPin значение Pin
```

<a id="sym-1012008"></a>

## UK2Node_PromotableOperator::ExpandNode::FIntermediateCastPinHelper::~FIntermediateCastPinHelper

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 507 · prototype

```
UK2Node_PromotableOperator::ExpandNode::FIntermediateCastPinHelper::~FIntermediateCastPinHelper()
```

Явное объявление · строки 507–507

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1012009"></a>

## UK2Node_PromotableOperator::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 614 · function

```
void UK2Node_PromotableOperator::NotifyPinConnectionListChanged(UEdGraphPin * ChangedPin)
```

AST · строки 614–619

```
616 Вызывает Super::NotifyPinConnectionListChanged(ChangedPin)
618 Вызывает EvaluatePinsFromChange(ChangedPin)
```

<a id="sym-1012010"></a>

## UK2Node_PromotableOperator::PostReconstructNode

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 621 · function

```
void UK2Node_PromotableOperator::PostReconstructNode()
```

AST · строки 621–651

```
623 Вызывает Super::PostReconstructNode()
626 Если (HasAnyConnectionsOrDefaults())
628   Если (UEdGraphPin* TolerancePin = FindTolerancePin())
630     Объявляет — FEdGraphPinType ToleranceType;
631     Записывает в TolerancePin->bHidden значение !PromotableOpUtils::FindTolerancePinType(GetTargetFunction(), ToleranceType)
636   Вызывает UpdatePinsFromFunction(GetTargetFunction())
638   Перебор — for (UEdGraphPin* AddPin : Pins)
640     Если (ensure(AddPin) && IsAdditionalPin(*AddPin) && AddPin->LinkedTo.Num() > 0)
642       Объявляет — FEdGraphPinType TypeToSet = FTypePromotion::GetPromotedType(AddPin->LinkedTo);
643       Записывает в AddPin->PinType значение TypeToSet
647 Иначе
647   Если (UEdGraphPin* TolerancePin = FindTolerancePin())
649     Записывает в TolerancePin->bHidden значение true
```

<a id="sym-1012011"></a>

## UK2Node_PromotableOperator::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 653 · function

```
bool UK2Node_PromotableOperator::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 653–741

```
655 Вызывает check(MyPin && OtherPin)
657 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
660 Если (OtherPin->PinType.IsContainer())
662   Записывает в OutReason значение LOCTEXT("NoExecPinsAllowed", "Promotable Operator nodes cannot have containers or references.").ToString()
663   Возвращает true
667 Иначе
667   Если (MyPin == GetOutputPin() && FTypePromotion::IsComparisonFunc(GetTargetFunction()) && OtherPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Boolean)
669     Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
672   Иначе
672     Если (MyPin->PinType == OtherPin->PinType)
674       Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
677     Иначе
677       Если (!FWildcardNodeUtils::IsWildcardPin(MyPin) && MyPin->Direction == EGPD_Input && OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Byte && OtherPin->PinType.PinSubCategoryObject != nullptr)
679         Объявляет — FFormatNamedArguments Args;
680         Вызывает Args.Add(TEXT("OtherPinType"), K2Schema->TypeToText(OtherPin->PinType))
682         Записывает в OutReason значение FText::Format(LOCTEXT("NoCompatibleEnumConv", "'{OtherPinType}' must be converted to a numeric type before being connected"), Args).ToString()
683         Возвращает true
685       Иначе
685         Если (FWildcardNodeUtils::IsWildcardPin(MyPin) && !FWildcardNodeUtils::IsWildcardPin(OtherPin))
687           Объявляет — TArray<UEdGraphPin*> PinsToConsider;
688           Вызывает PinsToConsider.Add(const_cast<UEdGraphPin*>(OtherPin))
690           Если (!FTypePromotion::FindBestMatchingFunc(OperationName, PinsToConsider))
692             Объявляет — FFormatNamedArguments Args;
693             Вызывает Args.Add(TEXT("OtherPinType"), K2Schema->TypeToText(OtherPin->PinType))
694             Вызывает Args.Add(TEXT("OpName"), FText::FromName(OperationName))
696             Объявляет — const TSet<FName>& DenyList = GetDefault<UBlueprintEditorSettings>()->TypePromotionPinDenyList;
697             Если (DenyList.Contains(OtherPin->PinType.PinCategory))
699               Записывает в OutReason значение FText::Format(LOCTEXT("NoCompatibleStructConv_Denied", "No matching '{OpName}' function for '{OtherPinType}'. This type is listed as denied by TypePromotionPinDenyList in the blueprint editor settings."), Args).ToString()
701             Иначе
703               Записывает в OutReason значение FText::Format(LOCTEXT("NoCompatibleStructConv", "No matching '{OpName}' function for '{OtherPinType}'"), Args).ToString()
706             Возвращает true
710 Объявляет — const bool bHasStructPin = MyPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct || OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct;
713 Если (FTypePromotion::IsValidPromotion(OtherPin->PinType, MyPin->PinType))
715   Если (bHasStructPin)
718     Объявляет — const UEdGraphPin* InputPin = nullptr;
719     Объявляет — const UEdGraphPin* OutputPin = nullptr;
721     Если (!K2Schema->CategorizePinsByDirection(MyPin, OtherPin, /*out*/ InputPin, /*out*/ OutputPin))
723       Записывает в OutReason значение LOCTEXT("DirectionsIncompatible", "Pin directions are not compatible!").ToString()
724       Возвращает true
727     Если (!FTypePromotion::HasStructConversion(InputPin, OutputPin))
729       Объявляет — FFormatNamedArguments Args;
730       Вызывает Args.Add(TEXT("MyPinType"), K2Schema->TypeToText(MyPin->PinType))
731       Вызывает Args.Add(TEXT("OtherPinType"), K2Schema->TypeToText(OtherPin->PinType))
733       Записывает в OutReason значение FText::Format(LOCTEXT("NoCompatibleOperatorConv", "No compatible operator functions between '{MyPinType}' and '{OtherPinType}'"), Args).ToString()
734       Возвращает true
737   Возвращает false
740 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-1012012"></a>

## UK2Node_PromotableOperator::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 743 · function

```
void UK2Node_PromotableOperator::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 743–775

```
745 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
748 Объявляет — int32 AdditionalPinsFixed = 0;
751 Перебор — for (UEdGraphPin* OldPin : OldPins)
753   Если (ensure(OldPin))
755     Если (IsAdditionalPin(*OldPin))
757       Если (UEdGraphPin* AddPin = GetAdditionalPin(AdditionalPinsFixed + NumFunctionInputs))
759         Записывает в AddPin->PinType значение OldPin->PinType
760         Записывает в AddPin->DefaultValue значение OldPin->DefaultValue
761         Операция — ++AdditionalPinsFixed
766     Объявляет — UEdGraphPin* CurrentPin = FindPin(OldPin->GetFName(), OldPin->Direction);
768     Если (CurrentPin && OldPin->LinkedTo.Num() == 0 && !OldPin->DoesDefaultValueMatchAutogenerated())
770       Записывает в CurrentPin->PinType значение OldPin->PinType
771       Записывает в CurrentPin->DefaultValue значение OldPin->DefaultValue
```

<a id="sym-1012013"></a>

## UK2Node_PromotableOperator::AutowireNewNode

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 777 · function

```
void UK2Node_PromotableOperator::AutowireNewNode(UEdGraphPin * ChangedPin)
```

AST · строки 777–782

```
779 Вызывает Super::AutowireNewNode(ChangedPin)
781 Вызывает EvaluatePinsFromChange(ChangedPin)
```

<a id="sym-1012014"></a>

## UK2Node_PromotableOperator::GetPinHoverText

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 784 · function

```
void UK2Node_PromotableOperator::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 784–790

```
786 Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
788 Объявляет — static const FText RightClickToConv = LOCTEXT("RightClickToConvTooltip", "\n\nRight click this pin to convert its type.");
789 Обновляет HoverTextOut операцией += с RightClickToConv.ToString()
```

<a id="sym-1012015"></a>

## UK2Node_PromotableOperator::AddInputPin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 795 · function

```
void UK2Node_PromotableOperator::AddInputPin()
```

AST · строки 795–807

```
797 Если (CanAddPin())
799   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPinPromotableOperator", "AddPin"));
800   Вызывает Modify()
802   Вызывает AddInputPinImpl(NumFunctionInputs + NumAdditionalInputs)
803   Операция — ++NumAdditionalInputs
805   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-1012016"></a>

## UK2Node_PromotableOperator::CanAddPin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 809 · function

```
bool UK2Node_PromotableOperator::CanAddPin() const
```

AST · строки 809–813

```
811 Возвращает ((NumAdditionalInputs + NumFunctionInputs) < GetMaxInputPinsNum()) && !FTypePromotion::IsComparisonFunc(GetTargetFunction())
```

<a id="sym-1012017"></a>

## UK2Node_PromotableOperator::CanRemovePin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 815 · function

```
bool UK2Node_PromotableOperator::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 815–823

```
817 Возвращает ( Pin && Pin->ParentPin == nullptr && NumAdditionalInputs > 0 && INDEX_NONE != Pins.IndexOfByKey(Pin) && Pin->Direction == EEdGraphPinDirection::EGPD_Input )
```

<a id="sym-1012018"></a>

## UK2Node_PromotableOperator::RemoveInputPin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 825 · function

```
void UK2Node_PromotableOperator::RemoveInputPin(UEdGraphPin * Pin)
```

AST · строки 825–864

```
827 Если (CanRemovePin(Pin))
829   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePinPromotableOperator", "RemovePin"));
830   Вызывает Modify()
832   Если (RemovePin(Pin))
834     Операция — --NumAdditionalInputs
836     Объявляет — int32 NameIndex = 0;
837     Объявляет — const UEdGraphPin* SelfPin = FindPin(UEdGraphSchema_K2::PN_Self);
839     Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
841       Объявляет — UEdGraphPin* LocalPin = Pins[PinIndex];
843       Если (LocalPin && (LocalPin->Direction != EGPD_Output) && (LocalPin != SelfPin) && LocalPin->ParentPin == nullptr)
845         Объявляет — const FName PinName = GetNameForAdditionalPin(NameIndex);
846         Если (PinName != LocalPin->PinName)
848           Вызывает LocalPin->Modify()
849           Записывает в LocalPin->PinName значение PinName
851         Операция — NameIndex++
854     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
860 Если (!HasAnyConnectionsOrDefaults())
862   Вызывает ResetNodeToWildcard()
```

<a id="sym-1012019"></a>

## UK2Node_PromotableOperator::GetAdditionalPin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 866 · function

```
UEdGraphPin * UK2Node_PromotableOperator::GetAdditionalPin(int32 PinIndex) const
```

AST · строки 866–879

```
868 Объявляет — const FName PinToFind = GetNameForAdditionalPin(PinIndex);
870 Перебор — for (UEdGraphPin* Pin : Pins)
872   Если (Pin && Pin->PinName == PinToFind)
874     Возвращает Pin
878 Возвращает nullptr
```

<a id="sym-1012020"></a>

## UK2Node_PromotableOperator::FindTolerancePin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 881 · function

```
UEdGraphPin * UK2Node_PromotableOperator::FindTolerancePin() const
```

Возвращает результат FindPin с аргументами TolerancePin_Name, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает FindPin(TolerancePin_Name, EGPD_Input)
```

<a id="sym-1012021"></a>

## UK2Node_PromotableOperator::SetFromFunction

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 888 · function

```
void UK2Node_PromotableOperator::SetFromFunction(const UFunction * Function)
```

AST · строки 888–902

```
890 Если (Function)
892   Записывает в OperationName значение FTypePromotion::GetOpNameFromFunction(Function)
898 Если (GetBlueprintClassFromNode())
900   Вызывает Super::SetFromFunction(Function)
```

<a id="sym-1012022"></a>

## UK2Node_PromotableOperator::IsTolerancePin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 907 · function

```
bool UK2Node_PromotableOperator::IsTolerancePin(const UEdGraphPin & Pin) const
```

AST · строки 907–910

```
909 Возвращает Pin.PinName == TolerancePin_Name && Pin.Direction == EGPD_Input
```

<a id="sym-1012023"></a>

## UK2Node_PromotableOperator::AddInputPinImpl

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 912 · function

```
UEdGraphPin * UK2Node_PromotableOperator::AddInputPinImpl(int32 PinIndex)
```

AST · строки 912–927

```
914 Объявляет — const FName NewPinName = GetNameForAdditionalPin(PinIndex);
916 Объявляет — UEdGraphPin* NewPin = FWildcardNodeUtils::CreateWildcardPin(this, NewPinName, EGPD_Input);
917 Вызывает check(NewPin)
920 Объявляет — const TArray<UEdGraphPin*> InputPins = GetInputPins(/* bIncludeLinks = */ true);
921 Вызывает check(InputPins.Num())
922 Объявляет — FEdGraphPinType PromotedType = FTypePromotion::GetPromotedType(InputPins);
924 Записывает в NewPin->PinType значение PromotedType
926 Возвращает NewPin
```

<a id="sym-1012024"></a>

## UK2Node_PromotableOperator::IsAdditionalPin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 929 · function

```
bool UK2Node_PromotableOperator::IsAdditionalPin(const UEdGraphPin & Pin) const
```

AST · строки 929–941

```
932 Объявляет — bool bIsDefaultPinA = (Pin.PinName == InputPinA_Name) || (Pin.ParentPin && (Pin.ParentPin->PinName == InputPinA_Name));
936 Объявляет — bool bIsDefaultPinB = (Pin.PinName == InputPinB_Name) || (Pin.ParentPin && (Pin.ParentPin->PinName == InputPinB_Name));
940 Возвращает (Pin.Direction == EGPD_Input) && !bIsDefaultPinA && !bIsDefaultPinB && !IsTolerancePin(Pin)
```

<a id="sym-1012025"></a>

## UK2Node_PromotableOperator::HasAnyConnectionsOrDefaults

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 943 · function

```
bool UK2Node_PromotableOperator::HasAnyConnectionsOrDefaults() const
```

AST · строки 943–958

```
945 Если (FTypePromotion::IsComparisonOpName(OperationName))
947   Возвращает HasDeterminingComparisonTypes()
950 Перебор — for (UEdGraphPin* Pin : Pins)
952   Если (Pin->LinkedTo.Num() > 0 || !Pin->DoesDefaultValueMatchAutogenerated())
954     Возвращает true
957 Возвращает false
```

<a id="sym-1012026"></a>

## UK2Node_PromotableOperator::HasDeterminingComparisonTypes

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 960 · function

```
bool UK2Node_PromotableOperator::HasDeterminingComparisonTypes() const
```

AST · строки 960–977

```
962 Если (!FTypePromotion::IsComparisonOpName(OperationName))
964   Возвращает false
969 Перебор — for (const UEdGraphPin* Pin : Pins)
971   Если (Pin && Pin->Direction == EGPD_Input && (Pin->LinkedTo.Num() > 0 || !Pin->DoesDefaultValueMatchAutogenerated()))
973     Возвращает true
976 Возвращает false
```

<a id="sym-1012027"></a>

## UK2Node_PromotableOperator::EvaluatePinsFromChange

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 979 · function

```
void UK2Node_PromotableOperator::EvaluatePinsFromChange(UEdGraphPin * ChangedPin,const bool bFromConversion)
```

AST · строки 979–1061

```
981 Вызывает UpdateOpName()
983 Если (!ensureMsgf(ChangedPin, TEXT("UK2Node_PromotableOperator::EvaluatePinsFromChange failed to evaluate on a null pin!")))
985   Завершает вызов без значения
989 Объявляет — const bool bWasAFullDisconnect = (ChangedPin->LinkedTo.Num() == 0) && !HasAnyConnectionsOrDefaults();
990 Объявляет — const bool bIsComparisonOp = FTypePromotion::IsComparisonOpName(OperationName);
994 Если (!bFromConversion && (bWasAFullDisconnect || (bIsComparisonOp && !HasDeterminingComparisonTypes())))
996   Вызывает ResetNodeToWildcard()
997   Завершает вызов без значения
1001 Иначе
1001   Если (ChangedPin->GetOwningNodeUnchecked() == this && FWildcardNodeUtils::IsLinkedToWildcard(ChangedPin))
1003     Завершает вызов без значения
1006   Иначе
1006     Если (IsTolerancePin(*ChangedPin))
1008       Завершает вызов без значения
1012     Иначе
1012       Если (bIsComparisonOp && ChangedPin == GetOutputPin())
1014         Завершает вызов без значения
1019 Если (ChangedPin->LinkedTo.Num() > 1)
1021   Объявляет — const FEdGraphPinType& MostRecentConnection = ChangedPin->LinkedTo.Last()->PinType;
1022   Цикл — for(int32 i = ChangedPin->LinkedTo.Num() - 1; i >= 0; --i)
1024     Объявляет — UEdGraphPin* Link = ChangedPin->LinkedTo[i];
1026     Объявляет — const bool bIsRealNumberConnection = (Link->PinType.PinCategory == UEdGraphSchema_K2::PC_Real) && (MostRecentConnection.PinCategory == UEdGraphSchema_K2::PC_Real);
1033     Если (bIsRealNumberConnection)
1035       Переходит к следующей итерации — continue;
1038     Если ( Link->PinType.PinCategory != MostRecentConnection.PinCategory || Link->PinType.PinSubCategory != MostRecentConnection.PinSubCategory || Link->PinType.PinSubCategoryObject != MostRecentConnection.PinSubCategoryObject )
1043       Вызывает ChangedPin->BreakLinkTo(Link)
1049 Объявляет — TArray<UEdGraphPin*> PinsToConsider;
1050 Вызывает GetPinsToConsider(PinsToConsider)
1052 Если (bFromConversion)
1054   Вызывает PinsToConsider.AddUnique(ChangedPin)
1057 Объявляет — const UFunction* BestMatchingFunc = FTypePromotion::FindBestMatchingFunc(OperationName, PinsToConsider);
1060 Вызывает UpdatePinsFromFunction(BestMatchingFunc, ChangedPin, bFromConversion)
```

<a id="sym-1012028"></a>

## UK2Node_PromotableOperator::UpdateOpName

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1063 · function

```
bool UK2Node_PromotableOperator::UpdateOpName()
```

AST · строки 1063–1075

```
1069 Если (const UFunction* Func = GetTargetFunction())
1071   Записывает в OperationName значение FTypePromotion::GetOpNameFromFunction(Func)
1072   Возвращает true
1074 Возвращает false
```

<a id="sym-1012029"></a>

## UK2Node_PromotableOperator::CreateIntermediateNode

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1077 · function

```
UK2Node_CallFunction * UK2Node_PromotableOperator::CreateIntermediateNode(UK2Node_CallFunction * PreviousNode,const UFunction * const OpFunction,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 1077–1091

```
1080 Объявляет — UK2Node_CallFunction* NewOperator = SourceGraph->CreateIntermediateNode<UK2Node_CallFunction>();
1081 Вызывает NewOperator->SetFromFunction(OpFunction)
1082 Вызывает NewOperator->AllocateDefaultPins()
1085 Записывает в NewOperator->NodePosY значение PreviousNode->NodePosY + 50
1086 Записывает в NewOperator->NodePosX значение PreviousNode->NodePosX + 8
1088 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(NewOperator, this)
1090 Возвращает NewOperator
```

<a id="sym-1012030"></a>

## UK2Node_PromotableOperator::CreateIntermediateCast

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1093 · function

```
bool UK2Node_PromotableOperator::CreateIntermediateCast(UK2Node_CallFunction * SourceNode,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * InputPin,UEdGraphPin * OutputPin)
```

AST · строки 1093–1190

```
1095 Вызывает check(InputPin && OutputPin)
1096 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
1100 Объявляет — const bool bPinTypesMatch = (InputPin->PinType == OutputPin->PinType) || ((InputPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real) && (OutputPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real));
1104 Если (bPinTypesMatch)
1109   Если (SourceNode == this)
1111     Возвращает !CompilerContext.MovePinLinksToIntermediate(*InputPin, *OutputPin).IsFatal()
1113   Иначе
1115     Возвращает Schema->TryCreateConnection(InputPin, OutputPin)
1119 Объявляет — UK2Node* TemplateConversionNode = nullptr;
1120 Объявляет — TSubclassOf<UK2Node> ConversionNodeClass;
1122 Если (TOptional<UEdGraphSchema_K2::FSearchForAutocastFunctionResults> AutoCastResults = Schema->SearchForAutocastFunction(InputPin->PinType, OutputPin->PinType))
1125   Объявляет — UK2Node_CallFunction* TemplateNode = SourceGraph->CreateIntermediateNode<UK2Node_CallFunction>();
1126   Вызывает TemplateNode->FunctionReference.SetExternalMember(AutoCastResults->TargetFunction, AutoCastResults->FunctionOwner)
1127   Записывает в TemplateConversionNode значение TemplateNode
1128   Вызывает TemplateNode->AllocateDefaultPins()
1129   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(TemplateNode, this)
1131 Иначе
1131   Если (TOptional<UEdGraphSchema_K2::FFindSpecializedConversionNodeResults> ConversionNodeResults = Schema->FindSpecializedConversionNode(InputPin->PinType, *OutputPin, true))
1133     Объявляет — FVector2D AverageLocation = UEdGraphSchema_K2::CalculateAveragePositionBetweenNodes(InputPin, OutputPin);
1134     Записывает в TemplateConversionNode значение FEdGraphSchemaAction_K2NewNode::SpawnNodeFromTemplate<UK2Node>(SourceGraph, ConversionNodeResults->TargetNode, AverageLocation)
1135     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(TemplateConversionNode, this)
1138 Объявляет — bool bInputSuccessful = false;
1139 Объявляет — bool bOutputSuccessful = false;
1141 Если (TemplateConversionNode)
1143   Объявляет — UEdGraphPin* ConversionInput = nullptr;
1144   Объявляет — UEdGraphPin* ConversionOutput = TemplateConversionNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Output);
1146   Перебор — for (UEdGraphPin* ConvPin : TemplateConversionNode->Pins)
1148     Если (ConvPin)
1150       Если (!ConversionInput && ConvPin->Direction == EGPD_Input && ConvPin->PinName != UEdGraphSchema_K2::PSC_Self)
1152         Записывает в ConversionInput значение ConvPin
1154       Иначе
1154         Если (!ConversionOutput && ConvPin->Direction == EGPD_Output)
1156           Записывает в ConversionOutput значение ConvPin
1161   Вызывает ensure(ConversionInput && ConversionOutput)
1164   Если (InputPin->LinkedTo.Num() > 0)
1166     Записывает в bInputSuccessful значение Schema->TryCreateConnection(InputPin->LinkedTo[0], ConversionInput)
1168   Иначе
1168     Если (InputPin && ConversionInput)
1170       Записывает в bInputSuccessful значение !CompilerContext.MovePinLinksToIntermediate(*InputPin, *ConversionInput).IsFatal()
1174   Записывает в bOutputSuccessful значение Schema->TryCreateConnection(ConversionOutput, OutputPin)
1177   Записывает в TemplateConversionNode->NodePosY значение SourceNode->NodePosY
1178   Записывает в TemplateConversionNode->NodePosX значение SourceNode->NodePosX + 4
1180 Иначе
1182   Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("NoValidPromotion", "Cannot find appropriate promotion from '{0}' to '{1}' on '@@'"), Schema->TypeToText(InputPin->PinType), Schema->TypeToText(OutputPin->PinType)).ToString(), SourceNode )
1189 Возвращает bInputSuccessful && bOutputSuccessful
```

<a id="sym-1012031"></a>

## UK2Node_PromotableOperator::ResetNodeToWildcard

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1192 · function

```
void UK2Node_PromotableOperator::ResetNodeToWildcard()
```

AST · строки 1192–1228

```
1194 Вызывает RecombineAllSplitPins()
1197 Объявляет — const FEdGraphPinType& WildType = FWildcardNodeUtils::GetDefaultWildcardPinType();
1198 Объявляет — const UEdGraphSchema* Schema = GetSchema();
1200 Перебор — for (UEdGraphPin* Pin : Pins)
1203   Если (Pin && Pin->ParentPin == nullptr)
1205     Записывает в Pin->PinType значение WildType
1206     Вызывает Schema->ResetPinToAutogeneratedDefaultValue(Pin)
1210 Объявляет — const UFunction* Func = GetTargetFunction();
1212 Если (Func && FTypePromotion::IsComparisonFunc(Func))
1215   Если (UEdGraphPin* OutPin = GetOutputPin())
1217     Записывает в OutPin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
1221   Если (UEdGraphPin* TolerancePin = FindTolerancePin())
1223     Записывает в TolerancePin->bHidden значение true
1227 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-1012032"></a>

## UK2Node_PromotableOperator::RecombineAllSplitPins

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1230 · function

```
void UK2Node_PromotableOperator::RecombineAllSplitPins()
```

AST · строки 1230–1242

```
1232 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1235 Цикл — for (int32 Index = 0; Index < Pins.Num(); ++Index)
1237   Если (Pins[Index] && Pins[Index]->SubPins.Num() > 0)
1239     Вызывает K2Schema->RecombinePin(Pins[Index])
```

<a id="sym-1012033"></a>

## UK2Node_PromotableOperator::UpdateFromBestMatchingFunction

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1244 · function

```
void UK2Node_PromotableOperator::UpdateFromBestMatchingFunction()
```

AST · строки 1244–1255

```
1247 Объявляет — TArray<UEdGraphPin*> PinsToConsider;
1248 Вызывает GetPinsToConsider(PinsToConsider)
1251 Если (const UFunction* BestMatchingFunc = FTypePromotion::FindBestMatchingFunc(OperationName, PinsToConsider))
1253   Вызывает UpdatePinsFromFunction(BestMatchingFunc)
```

<a id="sym-1012034"></a>

## UK2Node_PromotableOperator::GetInputPins

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1257 · function

```
TArray<UEdGraphPin * > UK2Node_PromotableOperator::GetInputPins(bool bIncludeLinks) const
```

AST · строки 1257–1276

```
1259 Объявляет — TArray<UEdGraphPin*> InputPins;
1260 Перебор — for (UEdGraphPin* Pin : Pins)
1263   Если (Pin && Pin->Direction == EEdGraphPinDirection::EGPD_Input && Pin->ParentPin == nullptr)
1265     Вызывает InputPins.Add(Pin)
1266     Если (bIncludeLinks)
1268       Перебор — for (UEdGraphPin* Link : Pin->LinkedTo)
1270         Вызывает InputPins.Emplace(Link)
1275 Возвращает InputPins
```

<a id="sym-1012035"></a>

## UK2Node_PromotableOperator::GetPinsToConsider

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1278 · function

```
void UK2Node_PromotableOperator::GetPinsToConsider(TArray<UEdGraphPin * > & OutArray) const
```

AST · строки 1278–1330

```
1280 Объявляет — const bool bIsComparisonOp = FTypePromotion::IsComparisonOpName(OperationName);
1282 Перебор — for (UEdGraphPin* Pin : Pins)
1284   Если (ensure(Pin))
1288     Если (IsTolerancePin(*Pin))
1290       Переходит к следующей итерации — continue;
1295     Если (bIsComparisonOp && Pin->Direction == EGPD_Output)
1297       Переходит к следующей итерации — continue;
1302     Если (Pin->LinkedTo.Num() > 0)
1305       Если (Pin->ParentPin != nullptr)
1307         Вызывает OutArray.Add(Pin->ParentPin)
1311       Перебор — for (UEdGraphPin* Link : Pin->LinkedTo)
1313         Вызывает OutArray.Emplace(Link)
1316     Иначе
1316       Если (!FWildcardNodeUtils::IsWildcardPin(Pin))
1319         Если (Pin->ParentPin != nullptr)
1321           Вызывает OutArray.Add(Pin->ParentPin)
1323         Иначе
1325           Вызывает OutArray.Add(Pin)
```

<a id="sym-1012036"></a>

## UK2Node_PromotableOperator::UpdatePinsFromFunction

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1332 · function

```
void UK2Node_PromotableOperator::UpdatePinsFromFunction(const UFunction * Function,UEdGraphPin * ChangedPin,bool bIsFromConversion)
```

AST · строки 1332–1487

```
1334 Если (!Function)
1336   Завершает вызов без значения
1339 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1342 Объявляет — FEdGraphPinType FunctionReturnType;
1343 Объявляет — FEdGraphPinType HighestFuncInputType;
1344 Объявляет — FEdGraphPinType ToleranceType;
1345 Объявляет — TArray<FEdGraphPinType> FunctionInputTypes;
1347 Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
1349   Объявляет — FProperty* Param = *PropIt;
1350   Объявляет — FEdGraphPinType ParamType;
1352   Если (Schema->ConvertPropertyToPinType(Param, /* out */ ParamType))
1354     Если (Param->HasAnyPropertyFlags(CPF_ReturnParm))
1356       Записывает в FunctionReturnType значение ParamType
1358     Иначе
1361       Если (FTypePromotion::GetHigherType(HighestFuncInputType, ParamType) == FTypePromotion::ETypeComparisonResult::TypeBHigher)
1363         Записывает в HighestFuncInputType значение ParamType
1365       Вызывает FunctionInputTypes.Add(ParamType)
1371 Объявляет — auto ConformPinLambda = [&ChangedPin, bIsFromConversion](const FEdGraphPinType& FunctionPinType, UEdGraphPin* NodePin) { using namespace UE::Kismet::BlueprintTypeConversions; // If the pin types are already equal, then we don't have to do any work
		// If this is linked to wildcard pins, then we can just ignore it and handle it on expansion
		if (!NodePin || FWildcardNodeUtils::IsLinkedToWildcard(NodePin))
		{
			return;
		}

		// Pins that are underdoing a conversion will have already had their types changed
		if (NodePin == ChangedPin && bIsFromConversion)
		{
			return;
		}

		// By default, conform to the type of the function param
		FEdGraphPinType ConformingType = FunctionPinType;
		const FEdGraphPinType HighestLinkedType = NodePin->LinkedTo.Num() > 0 ? FTypePromotion::GetPromotedType(NodePin->LinkedTo) : NodePin->PinType;
		const UScriptStruct* NodePinStruct = Cast<UScriptStruct>(HighestLinkedType.PinSubCategoryObject);
		const UScriptStruct* FunctionPinStruct = Cast<UScriptStruct>(FunctionPinType.PinSubCategoryObject);
		const bool bHasImplicitConversionFunction = FStructConversionTable::Get().GetConversionFunction(NodePinStruct, FunctionPinStruct).IsSet();
		const bool bDifferingStructs =
			HighestLinkedType.PinCategory == UEdGraphSchema_K2::PC_Struct &&
			FunctionPinType.PinCategory == UEdGraphSchema_K2::PC_Struct &&
			HighestLinkedType.PinSubCategoryObject != FunctionPinType.PinSubCategoryObject &&
			!bHasImplicitConversionFunction;

		const bool bHasDeterminingType = NodePin->LinkedTo.Num() > 0 || !NodePin->DoesDefaultValueMatchAutogenerated();

		// If the highest type is the same as the function type, just continue on with life
		if (bHasDeterminingType && (HighestLinkedType.PinCategory != FunctionPinType.PinCategory || bDifferingStructs))
		{
			NodePin->PinType = FunctionPinType;
			const bool bValidPromo = 
				FTypePromotion::IsValidPromotion(HighestLinkedType, FunctionPinType) || 
				(NodePin->LinkedTo.Num() > 0 && FTypePromotion::HasStructConversion(NodePin, NodePin->LinkedTo[0]));

			// If the links cannot be promoted to the function type, then we need to break them
			// We don't want to break the pin if it is the one that the user has dragged on to though, // because that would result in the node breaking connection as soon as the user lets go if ((NodePin != ChangedPin) && !FWildcardNodeUtils::IsWildcardPin(NodePin) && !bValidPromo) { NodePin->BreakAllPinLinks(); } else { ConformingType = HighestLinkedType; } } // Conform the pin type appropriately NodePin->PinType = ConformingType; };
1428 Если (FTypePromotion::IsComparisonFunc(Function))
1430   Объявляет — UEdGraphPin* ExistingTolPin = FindTolerancePin();
1431   Объявляет — const bool bHasTolerancePin = PromotableOpUtils::FindTolerancePinType(Function, ToleranceType);
1433   Если (!ExistingTolPin)
1435     Записывает в ExistingTolPin значение CreatePin(EGPD_Input, ToleranceType, TolerancePin_Name)
1439   Записывает в ExistingTolPin->bHidden значение !bHasTolerancePin
1442 Объявляет — int32 CurPinIndex = 0;
1443 Перебор — for (UEdGraphPin* CurPin : Pins)
1445   Если (ensure(CurPin))
1448     Если (CurPin->ParentPin != nullptr)
1450       Переходит к следующей итерации — continue;
1453     Если (IsAdditionalPin(*CurPin))
1456       Вызывает ConformPinLambda(HighestFuncInputType, CurPin)
1458     Иначе
1458       Если (CurPin->Direction == EGPD_Output)
1461         Вызывает ConformPinLambda(FunctionReturnType, CurPin)
1465       Иначе
1465         Если (IsTolerancePin(*CurPin))
1467           Вызывает ConformPinLambda(ToleranceType, CurPin)
1469         Иначе
1472           Вызывает ConformPinLambda(FunctionInputTypes[CurPinIndex], CurPin)
1473           Операция — ++CurPinIndex
1479 Вызывает SetFromFunction(Function)
1482 Вызывает CachedTooltip.MarkDirty()
1486 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-1012037"></a>

## UK2Node_PromotableOperator::UpdatePinsFromFunction::__anonc1a9b3af0102

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1372 · function

```
UK2Node_PromotableOperator::UpdatePinsFromFunction::__anonc1a9b3af0102(const FEdGraphPinType& FunctionPinType, UEdGraphPin* NodePin)
```

Лямбда AST · строки 1372–1425

```
1371 Захват лямбды — [&ChangedPin, bIsFromConversion]
1373 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions;
1377 Если (!NodePin || FWildcardNodeUtils::IsLinkedToWildcard(NodePin))
1379   Завершает вызов без значения
1383 Если (NodePin == ChangedPin && bIsFromConversion)
1385   Завершает вызов без значения
1389 Объявляет — FEdGraphPinType ConformingType = FunctionPinType;
1390 Объявляет — const FEdGraphPinType HighestLinkedType = NodePin->LinkedTo.Num() > 0 ? FTypePromotion::GetPromotedType(NodePin->LinkedTo) : NodePin->PinType;
1391 Объявляет — const UScriptStruct* NodePinStruct = Cast<UScriptStruct>(HighestLinkedType.PinSubCategoryObject);
1392 Объявляет — const UScriptStruct* FunctionPinStruct = Cast<UScriptStruct>(FunctionPinType.PinSubCategoryObject);
1393 Объявляет — const bool bHasImplicitConversionFunction = FStructConversionTable::Get().GetConversionFunction(NodePinStruct, FunctionPinStruct).IsSet();
1394 Объявляет — const bool bDifferingStructs = HighestLinkedType.PinCategory == UEdGraphSchema_K2::PC_Struct && FunctionPinType.PinCategory == UEdGraphSchema_K2::PC_Struct && HighestLinkedType.PinSubCategoryObject != FunctionPinType.PinSubCategoryObject && !bHasImplicitConversionFunction;
1400 Объявляет — const bool bHasDeterminingType = NodePin->LinkedTo.Num() > 0 || !NodePin->DoesDefaultValueMatchAutogenerated();
1403 Если (bHasDeterminingType && (HighestLinkedType.PinCategory != FunctionPinType.PinCategory || bDifferingStructs))
1405   Записывает в NodePin->PinType значение FunctionPinType
1406   Объявляет — const bool bValidPromo = FTypePromotion::IsValidPromotion(HighestLinkedType, FunctionPinType) || (NodePin->LinkedTo.Num() > 0 && FTypePromotion::HasStructConversion(NodePin, NodePin->LinkedTo[0]));
1413   Если ((NodePin != ChangedPin) && !FWildcardNodeUtils::IsWildcardPin(NodePin) && !bValidPromo)
1415     Вызывает NodePin->BreakAllPinLinks()
1417   Иначе
1419     Записывает в ConformingType значение HighestLinkedType
1424 Записывает в NodePin->PinType значение ConformingType
```

<a id="sym-1012038"></a>

## UK2Node_PromotableOperator::GetOutputPin

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1489 · function

```
UEdGraphPin * UK2Node_PromotableOperator::GetOutputPin() const
```

AST · строки 1489–1500

```
1491 Перебор — for (UEdGraphPin* Pin : Pins)
1493   Если (Pin && Pin->Direction == EGPD_Output)
1495     Возвращает Pin
1499 Возвращает nullptr
```

<a id="sym-1012039"></a>

## UK2Node_PromotableOperator::ConvertPinType

Source/Editor/BlueprintGraph/Private/K2Node_PromotableOperator.cpp, строка 1502 · function

```
void UK2Node_PromotableOperator::ConvertPinType(UEdGraphPin * PinToChange,const FEdGraphPinType NewPinType)
```

AST · строки 1502–1548

```
1505 Если (!PinToChange || PinToChange->PinType == NewPinType)
1507   Завершает вызов без значения
1510 Объявляет — FScopedTransaction Transaction(LOCTEXT("PromotableOperatorPinConvert", "Convert pin type"));
1511 Вызывает Modify()
1513 Если (NewPinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
1515   Объявляет — const bool bIsComparison = FTypePromotion::IsComparisonFunc(GetTargetFunction());
1518   Перебор — for(UEdGraphPin* Pin : Pins)
1520     Если (Pin->Direction == EGPD_Input || !bIsComparison)
1522       Вызывает Pin->BreakAllPinLinks()
1526   Вызывает ResetNodeToWildcard()
1527   Завершает вызов без значения
1531 Вызывает PinToChange->BreakAllPinLinks()
1534 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1535 Если (PinToChange->SubPins.Num() > 0)
1537   Вызывает Schema->RecombinePin(PinToChange)
1540 Записывает в PinToChange->PinType значение NewPinType
1542 Вызывает EvaluatePinsFromChange(PinToChange, true)
1544 Вызывает InvalidatePinTooltips()
1547 Вызывает Schema->ResetPinToAutogeneratedDefaultValue(PinToChange, false)
```

<a id="sym-1012040"></a>

## FKCHandler_PureAssignmentStatement::FKCHandler_PureAssignmentStatement

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 33 · function

```
FKCHandler_PureAssignmentStatement::FKCHandler_PureAssignmentStatement(FKismetCompilerContext & InCompilerContext)
```

AST · строки 33–36

```
34 Инициализирует — : FKCHandler_VariableSet(InCompilerContext)
35 Пустое тело функции.
```

<a id="sym-1012041"></a>

## FKCHandler_PureAssignmentStatement::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 38 · function

```
void FKCHandler_PureAssignmentStatement::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 38–69

```
40 Объявляет — auto PureAssignmentNode = CastChecked<UK2Node_PureAssignmentStatement>(Node);
42 Объявляет — auto VariablePin = PureAssignmentNode->GetVariablePin();
43 Если (VariablePin->LinkedTo.Num() == 0)
45   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoVariableConnected_Error", "A variable needs to be connected to @@").ToString(), VariablePin)
46   Завершает вызов без значения
49 Объявляет — auto OutputPin = PureAssignmentNode->GetOutputPin();
50 Если (OutputPin->LinkedTo.Num() == 0)
52   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoOutputConnected_Error", "A output pin needs to be connected to @@").ToString(), OutputPin)
53   Завершает вызов без значения
57 Объявляет — auto VariableTermPtr = Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(VariablePin));
58 Если (!VariableTermPtr || !*VariableTermPtr)
60   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoVarriableTerm_Error", "ICE: no variable term found in @@").ToString(), Node)
61   Завершает вызов без значения
63 Объявляет — FBPTerminal* VariableTerm = *VariableTermPtr;
64 Вызывает Context.NetMap.Add(OutputPin, VariableTerm)
67 Объявляет — auto ValuePin = PureAssignmentNode->GetValuePin();
68 Вызывает ValidateAndRegisterNetIfLiteral(Context, ValuePin)
```

<a id="sym-1012042"></a>

## FKCHandler_PureAssignmentStatement::Compile

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 71 · function

```
void FKCHandler_PureAssignmentStatement::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 71–78

```
73 Объявляет — auto PureAssignmentNode = CastChecked<UK2Node_PureAssignmentStatement>(Node);
74 Объявляет — auto VariablePin = PureAssignmentNode->GetVariablePin();
75 Объявляет — auto ValuePin = PureAssignmentNode->GetValuePin();
77 Вызывает InnerAssignment(Context, Node, VariablePin, ValuePin)
```

<a id="sym-1012043"></a>

## UK2Node_PureAssignmentStatement::UK2Node_PureAssignmentStatement

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 88 · function

```
UK2Node_PureAssignmentStatement::UK2Node_PureAssignmentStatement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–91

```
89 Инициализирует — : Super(ObjectInitializer)
90 Пустое тело функции.
```

<a id="sym-1012044"></a>

## UK2Node_PureAssignmentStatement::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 93 · function

```
void UK2Node_PureAssignmentStatement::AllocateDefaultPins()
```

AST · строки 93–100

```
95 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, VariablePinName)
96 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, ValuePinName)
97 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, OutputPinName)
99 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012045"></a>

## UK2Node_PureAssignmentStatement::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 102 · function

```
void UK2Node_PureAssignmentStatement::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 102–123

```
104 Вызывает Super::NotifyPinConnectionListChanged(Pin)
106 Если (Pin->LinkedTo.Num() > 0)
108   Объявляет — const FEdGraphPinType PinType = Pin->LinkedTo[0]->PinType;
110   Объявляет — UEdGraphPin* VariablePin = GetVariablePin();
111   Записывает в VariablePin->PinType значение PinType
112   Вызывает UEdGraphSchema_K2::ValidateExistingConnections(VariablePin)
114   Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
115   Записывает в OutputPin->PinType значение PinType
116   Вызывает UEdGraphSchema_K2::ValidateExistingConnections(OutputPin)
118   Объявляет — UEdGraphPin* ValuePin = GetValuePin();
119   Записывает в ValuePin->PinType значение PinType
120   Записывает в ValuePin->PinType.bIsReference значение false
121   Вызывает UEdGraphSchema_K2::ValidateExistingConnections(ValuePin)
```

<a id="sym-1012046"></a>

## UK2Node_PureAssignmentStatement::GetOutputPin

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 125 · function

```
UEdGraphPin * UK2Node_PureAssignmentStatement::GetOutputPin() const
```

Возвращает результат FindPinChecked с аргументами OutputPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FindPinChecked(OutputPinName)
```

<a id="sym-1012047"></a>

## UK2Node_PureAssignmentStatement::GetVariablePin

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 130 · function

```
UEdGraphPin * UK2Node_PureAssignmentStatement::GetVariablePin() const
```

Возвращает результат FindPinChecked с аргументами VariablePinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FindPinChecked(VariablePinName)
```

<a id="sym-1012048"></a>

## UK2Node_PureAssignmentStatement::GetValuePin

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 135 · function

```
UEdGraphPin * UK2Node_PureAssignmentStatement::GetValuePin() const
```

Возвращает результат FindPinChecked с аргументами ValuePinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FindPinChecked(ValuePinName)
```

<a id="sym-1012049"></a>

## UK2Node_PureAssignmentStatement::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_PureAssignmentStatement.cpp, строка 140 · function

```
FNodeHandlingFunctor * UK2Node_PureAssignmentStatement::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 140–143

```
142 Возвращает new FKCHandler_PureAssignmentStatement(CompilerContext)
```

<a id="sym-1012050"></a>

## FKCHandler_Select::FKCHandler_Select

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 64 · function

```
FKCHandler_Select::FKCHandler_Select(FKismetCompilerContext & InCompilerContext)
```

AST · строки 64–67

```
65 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
66 Пустое тело функции.
```

<a id="sym-1012051"></a>

## FKCHandler_Select::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 69 · function

```
void FKCHandler_Select::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 69–109

```
71 Объявляет — UK2Node_Select* SelectNode = Cast<UK2Node_Select>(Node);
72 Объявляет — UEdGraphPin* ReturnPin = SelectNode ? SelectNode->GetReturnValuePin() : nullptr;
73 Если (!ReturnPin)
75   Вызывает Context.MessageLog.Error(*LOCTEXT("Error_NoReturnPin", "No return pin in @@").ToString(), Node)
76   Завершает вызов без значения
80 Если (Context.NetMap.Find(ReturnPin))
82   Вызывает Context.MessageLog.Error(*LOCTEXT("Error_ReturnTermAlreadyRegistered", "ICE: Return term is already registered @@").ToString(), Node)
83   Завершает вызов без значения
87 Объявляет — FBPTerminal* Term = new FBPTerminal();
88 Вызывает Context.InlineGeneratedValues.Add(Term)
89 Вызывает Term->CopyFromPin(ReturnPin, Context.NetNameMap->MakeValidName(ReturnPin))
90 Вызывает Context.NetMap.Add(ReturnPin, Term)
95 Объявляет — TArray<UEdGraphPin*> OptionPins;
96 Вызывает SelectNode->GetOptionPins(OptionPins)
97 Если (!OptionPins.Num())
99   Вызывает Context.MessageLog.Error(*LOCTEXT("Error_NoOptionPin", "No option pin in @@").ToString(), Node)
100   Завершает вызов без значения
103 Объявляет — FString DefaultTermName = Context.NetNameMap->MakeValidName(Node, TEXT("Default"));
104 Объявляет — FBPTerminal* DefaultTerm = Context.CreateLocalTerminalFromPinAutoChooseScope(OptionPins[0], DefaultTermName);
105 Вызывает DefaultTermMap.Add(Node, DefaultTerm)
108 Вызывает FNodeHandlingFunctor::RegisterNets(Context, Node)
```

<a id="sym-1012052"></a>

## FKCHandler_Select::Compile

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 111 · function

```
void FKCHandler_Select::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 111–192

```
113 Объявляет — UK2Node_Select* SelectNode = CastChecked<UK2Node_Select>(Node);
114 Объявляет — FBPTerminal* DefaultTerm = nullptr;
115 Объявляет — FBPTerminal* ReturnTerm = nullptr;
116 Объявляет — FBPTerminal* IndexTerm = nullptr;
119 Объявляет — UEdGraphPin* IndexPin = SelectNode->GetIndexPin();
120 Объявляет — UEdGraphPin* IndexPinNet = IndexPin ? FEdGraphUtilities::GetNetFromPin(IndexPin) : nullptr;
121 Объявляет — FBPTerminal** IndexTermPtr = IndexPinNet ? Context.NetMap.Find(IndexPinNet) : nullptr;
122 Записывает в IndexTerm значение IndexTermPtr ? *IndexTermPtr : nullptr
124 Объявляет — UEdGraphPin* ReturnPin = SelectNode->GetReturnValuePin();
125 Объявляет — UEdGraphPin* ReturnPinNet = ReturnPin ? FEdGraphUtilities::GetNetFromPin(ReturnPin) : nullptr;
126 Объявляет — FBPTerminal** ReturnTermPtr = ReturnPinNet ? Context.NetMap.Find(ReturnPinNet) : nullptr;
127 Записывает в ReturnTerm значение ReturnTermPtr ? *ReturnTermPtr : nullptr
129 Объявляет — FBPTerminal** DefaultTermPtr = DefaultTermMap.Find(SelectNode);
130 Записывает в DefaultTerm значение DefaultTermPtr ? *DefaultTermPtr : nullptr
132 Если (!ReturnTerm || !IndexTerm || !DefaultTerm)
134   Вызывает Context.MessageLog.Error(*LOCTEXT("Error_InvalidSelect", "ICE: invalid select node @@").ToString(), Node)
135   Завершает вызов без значения
139 Объявляет — FBlueprintCompiledStatement* SelectStatement = new FBlueprintCompiledStatement();
140 Записывает в SelectStatement->Type значение EKismetCompiledStatementType::KCST_SwitchValue
141 Вызывает Context.AllGeneratedStatements.Add(SelectStatement)
142 Записывает в ReturnTerm->InlineGeneratedParameter значение SelectStatement
143 Вызывает SelectStatement->RHS.Add(IndexTerm)
145 Объявляет — TArray<UEdGraphPin*> OptionPins;
146 Вызывает SelectNode->GetOptionPins(OptionPins)
148 Цикл — for (int32 OptionIdx = 0; OptionIdx < OptionPins.Num(); ++OptionIdx)
151   Объявляет — FBPTerminal* LiteralTerm = Context.CreateLocalTerminal(ETerminalSpecification::TS_Literal);
152   Записывает в LiteralTerm->Type значение IndexTerm->Type
153   Записывает в LiteralTerm->bIsLiteral значение true
154   Объявляет — const UEnum* NodeEnum = SelectNode->GetEnum();
155   Записывает в LiteralTerm->Name значение NodeEnum ? OptionPins[OptionIdx]->PinName.ToString() : FString::Printf(TEXT("%d"), OptionIdx)
157   Если (!CompilerContext.GetSchema()->DefaultValueSimpleValidation(LiteralTerm->Type, *LiteralTerm->Name, LiteralTerm->Name, nullptr, FText()))
159     Вызывает Context.MessageLog.Error(*FText::Format(LOCTEXT("Error_InvalidOptionValueFmt", "Invalid option value '{0}' in @@"), FText::FromString(LiteralTerm->Name)).ToString(), Node)
160     Завершает вызов без значения
162   Вызывает SelectStatement->RHS.Add(LiteralTerm)
166   Объявляет — UEdGraphPin* NetPin = OptionPins[OptionIdx] ? FEdGraphUtilities::GetNetFromPin(OptionPins[OptionIdx]) : nullptr;
167   Объявляет — FBPTerminal** ValueTermPtr = NetPin ? Context.NetMap.Find(NetPin) : nullptr;
168   Объявляет — FBPTerminal* ValueTerm = ValueTermPtr ? *ValueTermPtr : nullptr;
169   Если (!ensure(ValueTerm))
171     Вызывает Context.MessageLog.Error(*LOCTEXT("Error_NoTermFound", "No term registered for pin @@").ToString(), NetPin)
172     Завершает вызов без значения
176   Объявляет — using namespace UE::KismetCompiler;
178   Объявляет — FBPTerminal* ImplicitCastEntry = CastingUtils::InsertImplicitCastStatement(Context, OptionPins[OptionIdx], ValueTerm);
181   Если (ImplicitCastEntry)
183     Записывает в ValueTerm значение ImplicitCastEntry
187   Вызывает SelectStatement->RHS.Add(ValueTerm)
191 Вызывает SelectStatement->RHS.Add(DefaultTerm)
```

<a id="sym-1012053"></a>

## UK2Node_Select::UK2Node_Select

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 195 · function

```
UK2Node_Select::UK2Node_Select(const FObjectInitializer & ObjectInitializer)
```

AST · строки 195–206

```
196 Инициализирует — : Super(ObjectInitializer)
199 Записывает в NumOptionPins значение 2
201 Записывает в IndexPinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
202 Записывает в IndexPinType.PinSubCategory значение UEdGraphSchema_K2::PSC_Index
203 Записывает в IndexPinType.PinSubCategoryObject значение nullptr
205 Записывает в OrphanedPinSaveMode значение ESaveOrphanPinMode::SaveNone
```

<a id="sym-1012054"></a>

## UK2Node_Select::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 208 · function

```
void UK2Node_Select::AllocateDefaultPins()
```

AST · строки 208–264

```
211 Вызывает SetEnum(Enum, true)
214 Записывает в bReconstructNode значение false
216 Если (Enum)
218   Записывает в NumOptionPins значение EnumEntries.Num()
222 Цикл — for (int32 Idx = 0; Idx < NumOptionPins; Idx++)
224   Объявляет — UEdGraphPin* NewPin = nullptr;
226   Если (Enum)
228     Объявляет — const FName PinName = EnumEntries[Idx];
229     Объявляет — UEdGraphPin* TempPin = FindPin(PinName);
230     Если (!TempPin)
232       Записывает в NewPin значение CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, PinName)
235   Иначе
237     Объявляет — const FName PinName = *FString::Printf(TEXT("Option %d"), Idx);
238     Записывает в NewPin значение CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, PinName)
241   Если (NewPin)
243     Записывает в NewPin->bDisplayAsMutableRef значение true
244     Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
246       Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
247       Записывает в NewPin->PinFriendlyName значение (Idx == 0 ? CoreTexts.False : CoreTexts.True)
249     Иначе
249       Если (Idx < EnumEntryFriendlyNames.Num())
251         Записывает в NewPin->PinFriendlyName значение EnumEntryFriendlyNames[Idx]
257 Вызывает CreatePin(EGPD_Input, IndexPinType.PinCategory, IndexPinType.PinSubCategory, IndexPinType.PinSubCategoryObject.Get(), TEXT("Index"))
260 Объявляет — UEdGraphPin* ReturnPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, UEdGraphSchema_K2::PN_ReturnValue);
261 Записывает в ReturnPin->bDisplayAsMutableRef значение true
263 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012055"></a>

## UK2Node_Select::AutowireNewNode

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 266 · function

```
void UK2Node_Select::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 266–288

```
268 Если (FromPin)
272   Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
273   Объявляет — UEdGraphPin* IndexPin = GetIndexPin();
274   Объявляет — ECanCreateConnectionResponse ConnectResponse = K2Schema->CanCreateConnection(FromPin, IndexPin).Response;
275   Если (ConnectResponse == ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE)
277     Если (K2Schema->TryCreateConnection(FromPin, IndexPin))
279       Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
280       Вызывает this->NodeConnectionListChanged()
281       Завершает вызов без значения
287 Вызывает Super::AutowireNewNode(FromPin)
```

<a id="sym-1012056"></a>

## UK2Node_Select::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 290 · function

```
FText UK2Node_Select::GetTooltipText() const
```

AST · строки 290–293

```
292 Возвращает LOCTEXT("SelectNodeTooltip", "Return the option at Index, (first option is indexed at 0)")
```

<a id="sym-1012057"></a>

## UK2Node_Select::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 295 · function

```
FText UK2Node_Select::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Select", "Select". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает LOCTEXT("Select", "Select")
```

<a id="sym-1012058"></a>

## UK2Node_Select::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 300 · function

```
UK2Node::ERedirectType UK2Node_Select::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 300–335

```
302 Если (bReconstructForPinTypeChange)
306   Если (NewPin != GetIndexPin() && NewPin != GetReturnValuePin())
308     Если (NewPinIndex == OldPinIndex)
310       Возвращает UK2Node::ERedirectType_Name
316 Если (Enum && (NewPinIndex < NumOptionPins) && (NewPin->PinName != OldPin->PinName))
319   Объявляет — const int32 EnumIndex = Enum->GetIndexByName(OldPin->PinName);
320   Если (EnumIndex != INDEX_NONE)
324     Объявляет — const FString NewPinName = Enum->GetNameStringByIndex(EnumIndex);
325     Если (NewPinName == NewPin->PinName.ToString())
328       Возвращает UK2Node::ERedirectType_Name
334 Возвращает Super::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex)
```

<a id="sym-1012059"></a>

## UK2Node_Select::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 337 · function

```
void UK2Node_Select::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 337–434

```
339 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
341 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
344 Объявляет — UEdGraphPin* OldConditionPin = nullptr;
345 Объявляет — UEdGraphPin* OldIndexPin = nullptr;
346 Объявляет — UEdGraphPin* OldReturnPin = nullptr;
347 Перебор — for (UEdGraphPin* OldPin : OldPins)
349   Если (OldPin->PinName == NAME_bPickOption0)
351     Записывает в OldConditionPin значение OldPin
353   Иначе
353     Если (OldPin->PinName == NAME_Index)
355       Записывает в OldIndexPin значение OldPin
357     Иначе
357       Если (OldPin->PinName == UEdGraphSchema_K2::PN_ReturnValue)
359         Записывает в OldReturnPin значение OldPin
363 Объявляет — UEdGraphPin* ReturnPin = GetReturnValuePin();
364 Вызывает check(ReturnPin)
366 Если (OldReturnPin && (ReturnPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard))
369   Записывает в ReturnPin->PinType значение OldReturnPin->PinType
372 Объявляет — UEdGraphPin* IndexPin = GetIndexPin();
373 Вызывает check(IndexPin)
376 Если (OldConditionPin)
379   Записывает в IndexPinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
380   Записывает в IndexPinType.PinSubCategory значение NAME_None
381   Записывает в IndexPinType.PinSubCategoryObject значение nullptr
384   Записывает в IndexPin->PinType значение IndexPinType
385   Вызывает Schema->CopyPinLinks(*OldConditionPin, *IndexPin)
387   Если (IndexPin->LinkedTo.Num() > 0)
389     Вызывает PinConnectionListChanged(IndexPin)
392   Объявляет — UEdGraphPin* OptionPin0 = FindPin(NAME_Option_0);
393   Объявляет — UEdGraphPin* OptionPin1 = FindPin(NAME_Option_1);
395   Перебор — for (UEdGraphPin* OldPin : OldPins)
397     Если (OldPin->PinName == OptionPin0->PinName)
399       Вызывает Schema->MovePinLinks(*OldPin, *OptionPin1)
401     Иначе
401       Если (OldPin->PinName == OptionPin1->PinName)
403         Вызывает Schema->MovePinLinks(*OldPin, *OptionPin0)
409 Если (OldIndexPin && IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard && (OldIndexPin->LinkedTo.Num() > 0 || !OldIndexPin->DefaultValue.IsEmpty()))
413   Записывает в IndexPinType.PinCategory значение UEdGraphSchema_K2::PC_Int
414   Записывает в IndexPinType.PinSubCategory значение NAME_None
415   Записывает в IndexPinType.PinSubCategoryObject значение nullptr
416   Записывает в IndexPin->PinType значение IndexPinType
420 Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(IndexPin)
422 Объявляет — const bool bFillTypeFromReturn = ReturnPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Wildcard;
423 Объявляет — TArray<UEdGraphPin*> OptionPins;
424 Вызывает GetOptionPins(OptionPins)
425 Перебор — for (UEdGraphPin* Pin : OptionPins)
427   Объявляет — const bool bTypeShouldBeFilled = Pin && (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard);
428   Если (bTypeShouldBeFilled && bFillTypeFromReturn)
430     Записывает в Pin->PinType значение ReturnPin->PinType
432   Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-1012060"></a>

## UK2Node_Select::PostReconstructNode

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 436 · function

```
void UK2Node_Select::PostReconstructNode()
```

AST · строки 436–472

```
439 Записывает в bReconstructNode значение false
440 Записывает в bReconstructForPinTypeChange значение false
442 Объявляет — UEdGraphPin* ReturnPin = GetReturnValuePin();
443 Объявляет — const bool bFillTypeFromConnected = ReturnPin && (ReturnPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard);
445 Если (bFillTypeFromConnected)
447   Объявляет — FEdGraphPinType PinType = ReturnPin->PinType;
449   Если (ReturnPin->LinkedTo.Num() > 0)
451     Записывает в PinType значение ReturnPin->LinkedTo[0]->PinType
453   Иначе
455     Объявляет — TArray<UEdGraphPin*> OptionPins;
456     Вызывает GetOptionPins(OptionPins)
457     Перебор — for (UEdGraphPin* Pin : OptionPins)
459       Если (Pin && Pin->LinkedTo.Num() > 0)
461         Записывает в PinType значение Pin->LinkedTo[0]->PinType
462         Выходит из ближайшего цикла или switch — break;
467   Записывает в ReturnPin->PinType значение PinType
468   Вызывает OnPinTypeChanged(ReturnPin)
471 Вызывает Super::PostReconstructNode()
```

<a id="sym-1012061"></a>

## UK2Node_Select::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 475 · function

```
void UK2Node_Select::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 475–569

```
477 Вызывает Super::NotifyPinConnectionListChanged(Pin)
480 Если (Pin == GetIndexPin())
483   Если (Pin->LinkedTo.Num() > 0 && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
485     Объявляет — UEdGraphPin* LinkPin = Pin->LinkedTo[0];
487     Если (Pin->PinType != LinkPin->PinType)
489       Записывает в Pin->PinType значение LinkPin->PinType
491       Вызывает OnPinTypeChanged(Pin)
495 Иначе
498   Объявляет — TArray<UEdGraphPin*> OptionPins;
499   Вызывает GetOptionPins(OptionPins)
500   Объявляет — UEdGraphPin* ReturnPin = FindPin(UEdGraphSchema_K2::PN_ReturnValue);
503   Объявляет — const bool bIsWildcardPin = ((Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard) && ((Pin == ReturnPin) || (OptionPins.Find(Pin) != INDEX_NONE)));
505   Объявляет — TFunction<bool(UEdGraphPin*)> PinInUse = [&PinInUse](UEdGraphPin* PinToConsider) { bool bPinInUse = ((PinToConsider->LinkedTo.Num() > 0) || (PinToConsider->ParentPin != nullptr) || !PinToConsider->DoesDefaultValueMatchAutogenerated()); if (!bPinInUse) { for (UEdGraphPin* SubPin : PinToConsider->SubPins) { bPinInUse = PinInUse(SubPin); if (bPinInUse) { break; } } } return bPinInUse; };
522   Объявляет — bool bPinsInUse = PinInUse(ReturnPin);
524   Если (!bPinsInUse)
526     Перебор — for (UEdGraphPin* OptionPin : OptionPins)
528       Записывает в bPinsInUse значение PinInUse(OptionPin)
529       Если (bPinsInUse)
531         Выходит из ближайшего цикла или switch — break;
536   Объявляет — bool bPinTypeChanged = false;
538   Если (bPinsInUse)
541     Если (bIsWildcardPin)
544       Если (Pin->LinkedTo.Num() > 0)
546         Объявляет — UEdGraphPin* LinkPin = Pin->LinkedTo[0];
548         Если (Pin->PinType != LinkPin->PinType)
550           Записывает в Pin->PinType значение LinkPin->PinType
551           Записывает в bPinTypeChanged значение true
556   Иначе
558     Записывает в bPinTypeChanged значение true
559     Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
560     Записывает в Pin->PinType.PinSubCategory значение NAME_None
561     Записывает в Pin->PinType.PinSubCategoryObject значение nullptr
564   Если (bPinTypeChanged)
566     Вызывает OnPinTypeChanged(Pin)
```

<a id="sym-1012062"></a>

## UK2Node_Select::NotifyPinConnectionListChanged::__anonbc50590e0202

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 506 · function

```
UK2Node_Select::NotifyPinConnectionListChanged::__anonbc50590e0202(UEdGraphPin* PinToConsider)
```

Лямбда AST · строки 506–520

```
505 Захват лямбды — [&PinInUse]
507 Объявляет — bool bPinInUse = ((PinToConsider->LinkedTo.Num() > 0) || (PinToConsider->ParentPin != nullptr) || !PinToConsider->DoesDefaultValueMatchAutogenerated());
508 Если (!bPinInUse)
510   Перебор — for (UEdGraphPin* SubPin : PinToConsider->SubPins)
512     Записывает в bPinInUse значение PinInUse(SubPin)
513     Если (bPinInUse)
515       Выходит из ближайшего цикла или switch — break;
519 Возвращает bPinInUse
```

<a id="sym-1012063"></a>

## UK2Node_Select::GetReturnValuePin

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 571 · function

```
UEdGraphPin * UK2Node_Select::GetReturnValuePin() const
```

AST · строки 571–576

```
573 Объявляет — UEdGraphPin* Pin = FindPin(UEdGraphSchema_K2::PN_ReturnValue);
574 Вызывает check(Pin)
575 Возвращает Pin
```

<a id="sym-1012064"></a>

## UK2Node_Select::GetIndexPin

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 578 · function

```
UEdGraphPin * UK2Node_Select::GetIndexPin() const
```

AST · строки 578–583

```
580 Объявляет — UEdGraphPin* Pin = GetIndexPinUnchecked();
581 Вызывает check(Pin != NULL)
582 Возвращает Pin
```

<a id="sym-1012065"></a>

## UK2Node_Select::GetIndexPinUnchecked

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 585 · function

```
UEdGraphPin * UK2Node_Select::GetIndexPinUnchecked() const
```

AST · строки 585–588

```
587 Возвращает FindPin(TEXT("Index"))
```

<a id="sym-1012066"></a>

## UK2Node_Select::GetOptionPins

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 590 · function

```
void UK2Node_Select::GetOptionPins(TArray<UEdGraphPin * > & OptionPins) const
```

AST · строки 590–619

```
592 Вызывает OptionPins.Reset()
595 Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Byte && IndexPinType.PinSubCategory.IsNone() && IndexPinType.PinSubCategoryObject != nullptr && IndexPinType.PinSubCategoryObject->IsA(UEnum::StaticClass()))
600   Перебор — for (UEdGraphPin* Pin : Pins)
602     Если (EnumEntries.Contains(Pin->PinName))
604       Вызывает OptionPins.Add(Pin)
608 Иначе
610   Объявляет — const TCHAR* OptionStr = TEXT("Option");
611   Перебор — for (UEdGraphPin* Pin : Pins)
613     Если (Pin->PinName.ToString().StartsWith(OptionStr))
615       Вызывает OptionPins.Add(Pin)
```

<a id="sym-1012067"></a>

## UK2Node_Select::GetConditionalFunction

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 621 · function

```
void UK2Node_Select::GetConditionalFunction(FName & FunctionName,UClass ** FunctionClass)
```

AST · строки 621–639

```
623 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
625 Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
627   Записывает в FunctionName значение GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, EqualEqual_BoolBool)
629 Иначе
629   Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
631     Записывает в FunctionName значение GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, EqualEqual_ByteByte)
633   Иначе
633     Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Int)
635       Записывает в FunctionName значение GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, EqualEqual_IntInt)
638 Записывает в *FunctionClass значение UKismetMathLibrary::StaticClass()
```

<a id="sym-1012068"></a>

## UK2Node_Select::GetPrintStringFunction

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 641 · function

```
void UK2Node_Select::GetPrintStringFunction(FName & FunctionName,UClass ** FunctionClass)
```

AST · строки 641–645

```
643 Записывает в FunctionName значение GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, PrintWarning)
644 Записывает в *FunctionClass значение UKismetSystemLibrary::StaticClass()
```

<a id="sym-1012069"></a>

## UK2Node_Select::AddInputPin

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 647 · function

```
void UK2Node_Select::AddInputPin()
```

AST · строки 647–665

```
649 Вызывает Modify()
651 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
654 Операция — NumOptionPins++
658 Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
660   Записывает в IndexPinType.PinCategory значение UEdGraphSchema_K2::PC_Int
661   Вызывает GetIndexPin()->BreakAllPinLinks()
664 Вызывает ReconstructNode()
```

<a id="sym-1012070"></a>

## UK2Node_Select::RemoveOptionPinToNode

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 667 · function

```
void UK2Node_Select::RemoveOptionPinToNode()
```

AST · строки 667–673

```
670 Операция — NumOptionPins--
672 Вызывает ReconstructNode()
```

<a id="sym-1012071"></a>

## UK2Node_Select::SetEnum

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 675 · function

```
void UK2Node_Select::SetEnum(UEnum * InEnum,bool bForceRegenerate)
```

AST · строки 675–705

```
677 Объявляет — UEnum* PrevEnum = Enum;
678 Записывает в Enum значение InEnum
680 Записывает в OrphanedPinSaveMode значение (Enum ? ESaveOrphanPinMode::SaveAll : ESaveOrphanPinMode::SaveNone)
682 Если (bForceRegenerate || (PrevEnum != Enum))
685   Вызывает EnumEntries.Reset()
686   Вызывает EnumEntryFriendlyNames.Reset()
688   Если (Enum)
690     Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
692       Объявляет — bool const bShouldBeHidden = Enum->HasMetaData(TEXT("Hidden"), EnumIndex ) || Enum->HasMetaData(TEXT("Spacer"), EnumIndex );
693       Если (!bShouldBeHidden)
695         Объявляет — FString EnumValueName = Enum->GetNameStringByIndex(EnumIndex);
696         Объявляет — FText EnumFriendlyName = Enum->GetDisplayNameTextByIndex(EnumIndex);
697         Вызывает EnumEntries.Add(FName(*EnumValueName))
698         Вызывает EnumEntryFriendlyNames.Add(EnumFriendlyName)
703   Записывает в bReconstructNode значение true
```

<a id="sym-1012072"></a>

## UK2Node_Select::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 707 · function

```
void UK2Node_Select::NodeConnectionListChanged()
```

AST · строки 707–721

```
709 Вызывает Super::NodeConnectionListChanged()
711 Если (bReconstructNode)
713   Вызывает ReconstructNode()
715   Объявляет — UBlueprint* Blueprint = GetBlueprint();
716   Если (!Blueprint->bBeingCompiled)
718     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1012073"></a>

## UK2Node_Select::CanAddPin

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 723 · function

```
bool UK2Node_Select::CanAddPin() const
```

AST · строки 723–737

```
725 Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Byte && IndexPinType.PinSubCategoryObject.IsValid() && IndexPinType.PinSubCategoryObject.Get()->IsA(UEnum::StaticClass()))
729   Возвращает false
731 Иначе
731   Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
733     Возвращает false
736 Возвращает true
```

<a id="sym-1012074"></a>

## UK2Node_Select::CanRemoveOptionPinToNode

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 739 · function

```
bool UK2Node_Select::CanRemoveOptionPinToNode() const
```

AST · строки 739–752

```
741 Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Byte && (NULL != Cast<UEnum>(IndexPinType.PinSubCategoryObject.Get())))
744   Возвращает false
746 Иначе
746   Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
748     Возвращает false
751 Возвращает true
```

<a id="sym-1012075"></a>

## UK2Node_Select::ChangePinType

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 754 · function

```
void UK2Node_Select::ChangePinType(UEdGraphPin * Pin)
```

AST · строки 754–769

```
756 Вызывает OnPinTypeChanged(Pin)
758 Если (bReconstructNode)
760   Записывает в bReconstructForPinTypeChange значение true
761   Вызывает ReconstructNode()
764 Объявляет — UBlueprint* Blueprint = GetBlueprint();
765 Если (!Blueprint->bBeingCompiled)
767   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1012076"></a>

## UK2Node_Select::CanChangePinType

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 771 · function

```
bool UK2Node_Select::CanChangePinType(UEdGraphPin * Pin) const
```

AST · строки 771–802

```
774 Если (Pin == GetIndexPin())
776   Если (Pin->LinkedTo.Num() > 0)
778     Возвращает false
782 Иначе
784   Если (GetReturnValuePin()->LinkedTo.Num() > 0)
786     Возвращает false
788   Иначе
790     Объявляет — TArray<UEdGraphPin*> OptionPins;
791     Вызывает GetOptionPins(OptionPins)
792     Перебор — for (UEdGraphPin* OptionPin : OptionPins)
794       Если (OptionPin && OptionPin->LinkedTo.Num() > 0)
796         Возвращает false
801 Возвращает true
```

<a id="sym-1012077"></a>

## UK2Node_Select::PinTypeChanged

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 804 · function

```
void UK2Node_Select::PinTypeChanged(UEdGraphPin * Pin)
```

AST · строки 804–808

```
806 Записывает в bReconstructForPinTypeChange значение true
807 Вызывает OnPinTypeChanged(Pin)
```

<a id="sym-1012078"></a>

## UK2Node_Select::OnPinTypeChanged

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 810 · function

```
void UK2Node_Select::OnPinTypeChanged(UEdGraphPin * Pin)
```

AST · строки 810–891

```
812 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
814 Если (Pin == GetIndexPin())
816   Если (IndexPinType != Pin->PinType)
818     Записывает в IndexPinType значение Pin->PinType
821     Перебор — for (UEdGraphPin* PinToDiscard : Pins)
823       Вызывает PinToDiscard->SetSavePinIfOrphaned(false)
826     Если (IndexPinType.PinSubCategoryObject.IsValid())
828       Вызывает SetEnum(Cast<UEnum>(IndexPinType.PinSubCategoryObject.Get()))
830     Иначе
830       Если (Enum)
832         Вызывает SetEnum(nullptr)
836     Если (IndexPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
838       Записывает в NumOptionPins значение 2
841     Если (!Schema->IsPinDefaultValid(Pin, Pin->DefaultValue, Pin->DefaultObject, Pin->DefaultTextValue).IsEmpty())
843       Вызывает Schema->ResetPinToAutogeneratedDefaultValue(Pin)
846     Записывает в bReconstructNode значение true
849 Иначе
852   Объявляет — UEdGraphPin* ReturnPin = GetReturnValuePin();
855   Если (ReturnPin->SubPins.Num() > 0)
857     Вызывает Schema->RecombinePin(ReturnPin->SubPins[0])
859   Записывает в ReturnPin->PinType значение Pin->PinType
862   Объявляет — TArray<UEdGraphPin*> OptionPins;
863   Вызывает GetOptionPins(OptionPins)
864   Перебор — for (UEdGraphPin* OptionPin : OptionPins)
867     Если (OptionPin->ParentPin == nullptr && OptionPin->SubPins.Num() > 0)
869       Вызывает Schema->RecombinePin(OptionPin->SubPins[0])
874   Вызывает GetOptionPins(OptionPins)
875   Перебор — for (UEdGraphPin* OptionPin : OptionPins)
877     Если (OptionPin->PinType != Pin->PinType || OptionPin == Pin)
880       Записывает в OptionPin->PinType значение Pin->PinType
883     Если (!Schema->IsPinDefaultValid(OptionPin, OptionPin->DefaultValue, OptionPin->DefaultObject, OptionPin->DefaultTextValue).IsEmpty())
885       Вызывает Schema->ResetPinToAutogeneratedDefaultValue(OptionPin)
889   Записывает в bReconstructNode значение true
```

<a id="sym-1012079"></a>

## UK2Node_Select::PostPasteNode

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 893 · function

```
void UK2Node_Select::PostPasteNode()
```

AST · строки 893–908

```
895 Вызывает Super::PostPasteNode()
897 Если (UEdGraphPin* IndexPin = GetIndexPinUnchecked())
900   Объявляет — FString OldDefaultValue = IndexPin->DefaultValue;
903   Вызывает OnPinTypeChanged(IndexPin)
906   Записывает в IndexPin->DefaultValue значение MoveTemp(OldDefaultValue)
```

<a id="sym-1012080"></a>

## UK2Node_Select::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 910 · function

```
FSlateIcon UK2Node_Select::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 910–914

```
912 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Select_16x");
913 Возвращает Icon
```

<a id="sym-1012081"></a>

## UK2Node_Select::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 916 · function

```
bool UK2Node_Select::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 916–925

```
918 Если (OtherPin && (OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec))
920   Записывает в OutReason значение LOCTEXT("ExecConnectionDisallowed", "Cannot connect with Exec pin.").ToString()
921   Возвращает true
924 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-1012082"></a>

## UK2Node_Select::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 927 · function

```
FNodeHandlingFunctor * UK2Node_Select::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 927–930

```
929 Возвращает static_cast<FNodeHandlingFunctor*>(new FKCHandler_Select(CompilerContext))
```

<a id="sym-1012083"></a>

## UK2Node_Select::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 932 · function

```
void UK2Node_Select::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 932–950

```
938 Объявляет — UClass* ActionKey = GetClass();
943 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
945   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
946   Вызывает check(NodeSpawner != nullptr)
948   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012084"></a>

## UK2Node_Select::GetMenuCategory

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 952 · function

```
FText UK2Node_Select::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Utilities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Utilities)
```

<a id="sym-1012085"></a>

## UK2Node_Select::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 957 · function

```
void UK2Node_Select::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 957–992

```
959 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
961 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
962 Перебор — for (UEdGraphPin* Pin : Pins)
964   Объявляет — const bool bValidAutoRefPin = Pin && !Schema->IsMetaPin(*Pin) && (Pin->Direction == EGPD_Input) && (!Pin->LinkedTo.Num() || (GetIndexPin() == Pin));
965   Если (!bValidAutoRefPin)
967     Переходит к следующей итерации — continue;
971   Объявляет — const FString DefaultValue = Pin->DefaultValue;
972   Объявляет — TObjectPtr<UObject> DefaultObject = Pin->DefaultObject;
973   Объявляет — const FText DefaultTextValue = Pin->DefaultTextValue;
974   Объявляет — bool bMatchesDefaults = Pin->DoesDefaultValueMatchAutogenerated();
976   Объявляет — UEdGraphPin* ValuePin = UK2Node_CallFunction::InnerHandleAutoCreateRef(this, Pin, CompilerContext, SourceGraph, true);
977   Если (ValuePin)
979     Если (bMatchesDefaults)
982       Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(ValuePin)
984     Иначе
986       Записывает в ValuePin->DefaultValue значение DefaultValue
987       Записывает в ValuePin->DefaultObject значение DefaultObject
988       Записывает в ValuePin->DefaultTextValue значение DefaultTextValue
```

<a id="sym-1012086"></a>

## UK2Node_Select::ReloadEnum

Source/Editor/BlueprintGraph/Private/K2Node_Select.cpp, строка 994 · function

```
void UK2Node_Select::ReloadEnum(class UEnum * InEnum)
```

Передаёт управление SetEnum с аргументами InEnum, true. Сам вызов записан как отдельная инструкция.

AST · строки 994–997

```
996 Вызывает SetEnum(InEnum, true)
```

<a id="sym-1012087"></a>

## FKCHandler_Self::FKCHandler_Self

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 32 · function

```
FKCHandler_Self::FKCHandler_Self(FKismetCompilerContext & InCompilerContext)
```

AST · строки 32–35

```
33 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
34 Пустое тело функции.
```

<a id="sym-1012088"></a>

## FKCHandler_Self::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 37 · function

```
void FKCHandler_Self::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 37–49

```
39 Объявляет — UK2Node_Self* SelfNode = CastChecked<UK2Node_Self>(Node);
41 Объявляет — UEdGraphPin* VarPin = SelfNode->FindPin(UEdGraphSchema_K2::PN_Self);
42 Вызывает check( VarPin )
44 Объявляет — FBPTerminal* Term = new FBPTerminal();
45 Вызывает Context.Literals.Add(Term)
46 Вызывает Term->CopyFromPin(VarPin, VarPin->PinName)
47 Записывает в Term->bIsLiteral значение true
48 Вызывает Context.NetMap.Add(VarPin, Term)
```

<a id="sym-1012089"></a>

## UK2Node_Self::UK2Node_Self

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 52 · function

```
UK2Node_Self::UK2Node_Self(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–55

```
53 Инициализирует — : Super(ObjectInitializer)
54 Пустое тело функции.
```

<a id="sym-1012090"></a>

## UK2Node_Self::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 57 · function

```
void UK2Node_Self::AllocateDefaultPins()
```

AST · строки 57–62

```
59 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, UEdGraphSchema_K2::PSC_Self, nullptr, UEdGraphSchema_K2::PN_Self)
61 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012091"></a>

## UK2Node_Self::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 64 · function

```
FText UK2Node_Self::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "GetSelfReference", "Gets a reference to this instance of the blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает NSLOCTEXT("K2Node", "GetSelfReference", "Gets a reference to this instance of the blueprint")
```

<a id="sym-1012092"></a>

## UK2Node_Self::GetKeywords

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 69 · function

```
FText UK2Node_Self::GetKeywords() const
```

Возвращает результат LOCTEXT с аргументами "SelfKeywords", "This". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("SelfKeywords", "This")
```

<a id="sym-1012093"></a>

## UK2Node_Self::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 74 · function

```
FText UK2Node_Self::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 74–82

```
76 Объявляет — FText NodeTitle = NSLOCTEXT("K2Node", "SelfReferenceName", "Self-Reference");
77 Если (TitleType == ENodeTitleType::MenuTitle)
79   Записывает в NodeTitle значение LOCTEXT("ListTitle", "Get a reference to self")
81 Возвращает NodeTitle
```

<a id="sym-1012094"></a>

## UK2Node_Self::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 84 · function

```
FNodeHandlingFunctor * UK2Node_Self::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 84–87

```
86 Возвращает new FKCHandler_Self(CompilerContext)
```

<a id="sym-1012095"></a>

## UK2Node_Self::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 89 · function

```
void UK2Node_Self::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 89–98

```
91 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
93 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
94 Если (Schema->IsStaticFunctionGraph(GetGraph()))
96   Вызывает MessageLog.Warning(*NSLOCTEXT("K2Node", "InvalidSelfNode", "Self node @@ cannot be used in a static function.").ToString(), this)
```

<a id="sym-1012096"></a>

## UK2Node_Self::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 100 · function

```
void UK2Node_Self::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 100–118

```
106 Объявляет — UClass* ActionKey = GetClass();
111 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
113   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
114   Вызывает check(NodeSpawner != nullptr)
116   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012097"></a>

## UK2Node_Self::GetMenuCategory

Source/Editor/BlueprintGraph/Private/K2Node_Self.cpp, строка 120 · function

```
FText UK2Node_Self::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Variables. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Variables)
```

<a id="sym-1012098"></a>

## SetFieldsInStructHelper::StructRefPinName

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 47 · function

```
const TCHAR * SetFieldsInStructHelper::StructRefPinName()
```

Возвращает результат TEXT с аргументами "StructRef". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("StructRef")
```

<a id="sym-1012099"></a>

## SetFieldsInStructHelper::StructOutPinName

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 52 · function

```
const TCHAR * SetFieldsInStructHelper::StructOutPinName()
```

Возвращает результат TEXT с аргументами "StructOut". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("StructOut")
```

<a id="sym-1012100"></a>

## FKCHandler_SetFieldsInStruct::FKCHandler_SetFieldsInStruct

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 61 · function

```
FKCHandler_SetFieldsInStruct::FKCHandler_SetFieldsInStruct(FKismetCompilerContext & InCompilerContext)
```

AST · строки 61–66

```
62 Инициализирует — : FKCHandler_MakeStruct(InCompilerContext)
64 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
65 Записывает в bAutoGenerateGotoForPure значение false
```

<a id="sym-1012101"></a>

## FKCHandler_SetFieldsInStruct::FindStructPinChecked

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 68 · function

```
UEdGraphPin * FKCHandler_SetFieldsInStruct::FindStructPinChecked(UEdGraphNode * InNode) const
```

AST · строки 68–74

```
70 Вызывает check(InNode != nullptr && InNode->IsA<UK2Node_SetFieldsInStruct>())
71 Объявляет — UEdGraphPin* FoundPin = InNode->FindPinChecked(SetFieldsInStructHelper::StructRefPinName());
72 Вызывает check(EGPD_Input == FoundPin->Direction)
73 Возвращает FoundPin
```

<a id="sym-1012102"></a>

## FKCHandler_SetFieldsInStruct::RegisterNet

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 76 · function

```
void FKCHandler_SetFieldsInStruct::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 76–93

```
78 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
80 Если (Net->Direction == EGPD_Output)
82   Если (Net->ReferencePassThroughConnection)
84     Объявляет — UEdGraphPin* InputPinNet = FEdGraphUtilities::GetNetFromPin(Net->ReferencePassThroughConnection);
85     Объявляет — FBPTerminal** InputPinTerm = Context.NetMap.Find(InputPinNet);
86     Если (InputPinTerm && !(*InputPinTerm)->bPassedByReference)
89       Вызывает FKCHandler_MakeStruct::RegisterNet(Context, Net)
```

<a id="sym-1012103"></a>

## FKCHandler_SetFieldsInStruct::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 95 · function

```
void FKCHandler_SetFieldsInStruct::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

AST · строки 95–138

```
97 Объявляет — UK2Node_SetFieldsInStruct* Node = CastChecked<UK2Node_SetFieldsInStruct>(InNode);
98 Если (nullptr == Node->StructType)
100   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_UnknownStructure_Error", "Unknown structure to break for @@").ToString(), Node)
101   Завершает вызов без значения
104 Если (!UEdGraphSchema_K2::IsAllowableBlueprintVariableType(Node->StructType, Node->IsIntermediateNode()))
106   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_Error", "The structure @@ is not declared as BlueprintType - consider USTRUCT(BlueprintType) in C++ or resaving the asset").ToString(), Node)
107   Завершает вызов без значения
110 Вызывает FKCHandler_MakeStruct::RegisterNetsImpl(Context, Node)
112 Если (UEdGraphPin* ReturnPin = Node->FindPin(SetFieldsInStructHelper::StructOutPinName()))
114   Объявляет — UEdGraphPin* ReturnStructNet = FEdGraphUtilities::GetNetFromPin(ReturnPin);
116   Объявляет — UEdGraphPin* InputPin = Node->FindPinChecked(SetFieldsInStructHelper::StructRefPinName());
117   Объявляет — UEdGraphPin* InputPinNet = FEdGraphUtilities::GetNetFromPin(InputPin);
118   Объявляет — FBPTerminal** InputTermRef = Context.NetMap.Find(InputPinNet);
120   Если (InputTermRef == nullptr)
122     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_NoTerm_Error", "Failed to generate a term for the @@ pin; was it a struct reference that was left unset?").ToString(), InputPin)
124   Иначе
126     Объявляет — FBPTerminal* InputTerm = *InputTermRef;
127     Если (InputTerm->bPassedByReference)
130       Вызывает Context.NetMap.Add(ReturnStructNet, InputTerm)
134 Иначе
136   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SetFieldsInStruct_NoReturnPin_Error", "Failed to find a return pin for node @@. This is likely due to an unresolved dependency.").ToString(), Node)
```

<a id="sym-1012104"></a>

## FKCHandler_SetFieldsInStruct::Compile

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 140 · function

```
void FKCHandler_SetFieldsInStruct::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 140–167

```
142 Вызывает FKCHandler_MakeStruct::Compile(Context, Node)
144 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
146 Объявляет — UEdGraphPin* InputPin = Node->FindPinChecked(SetFieldsInStructHelper::StructRefPinName());
147 Объявляет — UEdGraphPin* InputPinNet = FEdGraphUtilities::GetNetFromPin(InputPin);
148 Объявляет — FBPTerminal** InputTerm = Context.NetMap.Find(InputPinNet);
151 Если (InputTerm && !(*InputTerm)->bPassedByReference)
153   Объявляет — UEdGraphPin* ReturnPin = Node->FindPin(SetFieldsInStructHelper::StructOutPinName());
154   Объявляет — UEdGraphPin* ReturnStructNet = FEdGraphUtilities::GetNetFromPin(ReturnPin);
155   Объявляет — FBPTerminal** ReturnTerm = Context.NetMap.Find(ReturnStructNet);
157   Объявляет — FBlueprintCompiledStatement& AssignStatement = Context.AppendStatementForNode(Node);
158   Записывает в AssignStatement.Type значение KCST_Assignment
160   Записывает в (*ReturnTerm)->bPassedByReference значение true
161   Записывает в AssignStatement.LHS значение *ReturnTerm
162   Вызывает AssignStatement.RHS.Add(*InputTerm)
166 Вызывает GenerateSimpleThenGoto(Context, *Node)
```

<a id="sym-1012105"></a>

## UK2Node_SetFieldsInStruct::UK2Node_SetFieldsInStruct

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 170 · function

```
UK2Node_SetFieldsInStruct::UK2Node_SetFieldsInStruct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 170–174

```
171 Инициализирует — : Super(ObjectInitializer) , bRecursionGuard(false)
173 Пустое тело функции.
```

<a id="sym-1012106"></a>

## UK2Node_SetFieldsInStruct::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 176 · function

```
void UK2Node_SetFieldsInStruct::AllocateDefaultPins()
```

AST · строки 176–200

```
178 Если (StructType)
180   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
181   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
183   Объявляет — UEdGraphNode::FCreatePinParams PinParams;
184   Записывает в PinParams.bIsReference значение true
186   Объявляет — UEdGraphPin* InPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, StructType, SetFieldsInStructHelper::StructRefPinName(), PinParams);
187   Объявляет — UEdGraphPin* OutPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, StructType, SetFieldsInStructHelper::StructOutPinName(), PinParams);
190   Вызывает InPin->AssignByRefPassThroughConnection(OutPin)
192   Записывает в OutPin->PinToolTip значение LOCTEXT("SetFieldsInStruct_OutPinTooltip", "Reference to the input struct").ToString()
194   Объявляет — FStructOnScope StructOnScope(StructType);
195   Объявляет — FSetFieldsInStructPinManager OptionalPinManager(StructOnScope.GetStructMemory(), GetBlueprint());
196   Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, StructType)
197   Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, StructType, EGPD_Input, this)
```

<a id="sym-1012107"></a>

## UK2Node_SetFieldsInStruct::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 202 · function

```
FText UK2Node_SetFieldsInStruct::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 202–216

```
204 Если (StructType == nullptr)
206   Возвращает LOCTEXT("SetFieldsInNullStructNodeTitle", "Set members in <unknown struct>")
208 Иначе
208   Если (CachedNodeTitle.IsOutOfDate(this))
210     Объявляет — FFormatNamedArguments Args;
211     Вызывает Args.Add(TEXT("StructName"), StructType->GetDisplayNameText())
213     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("SetFieldsInStructNodeTitle", "Set members in {StructName}"), Args), this)
215 Возвращает CachedNodeTitle
```

<a id="sym-1012108"></a>

## UK2Node_SetFieldsInStruct::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 218 · function

```
FText UK2Node_SetFieldsInStruct::GetTooltipText() const
```

AST · строки 218–233

```
220 Если (StructType == nullptr)
222   Возвращает LOCTEXT("SetFieldsInStruct_NullTooltip", "Adds a node that modifies an '<unknown struct>'")
224 Иначе
224   Если (CachedTooltip.IsOutOfDate(this))
227     Вызывает CachedTooltip.SetCachedText(FText::Format( LOCTEXT("SetFieldsInStruct_Tooltip", "Adds a node that modifies a '{0}'"), StructType->GetDisplayNameText() ), this)
232 Возвращает CachedTooltip
```

<a id="sym-1012109"></a>

## UK2Node_SetFieldsInStruct::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 235 · function

```
FSlateIcon UK2Node_SetFieldsInStruct::GetIconAndTint(FLinearColor & OutColor) const
```

Возвращает результат UK2Node_Variable::GetIconAndTint с аргументами OutColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает UK2Node_Variable::GetIconAndTint(OutColor)
```

<a id="sym-1012110"></a>

## UK2Node_SetFieldsInStruct::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 240 · function

```
void UK2Node_SetFieldsInStruct::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 240–282

```
242 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
244 Объявляет — UEdGraphPin* FoundPin = FindPin(SetFieldsInStructHelper::StructRefPinName());
245 Если (!FoundPin || (FoundPin->LinkedTo.Num() <= 0))
247   Объявляет — FText ErrorMessage = LOCTEXT("SetStructFields_NoStructRefError", "The @@ pin must be connected to the struct that you wish to set.");
248   Вызывает MessageLog.Error(*ErrorMessage.ToString(), FoundPin)
249   Завершает вызов без значения
254 Перебор — for (UEdGraphPin* SourceStructOutputPin : FoundPin->LinkedTo)
256   Вызывает BackTracePinPath(SourceStructOutputPin, [&MessageLog](UEdGraphPin* LinkedStructSourcePin) { if (UK2Node_VariableGet* GetterNode = Cast<UK2Node_VariableGet>(LinkedStructSourcePin->GetOwningNode())) { if (FProperty* BoundProperty = GetterNode->GetPropertyForVariable()) { const bool bIsFunctionInput = !BoundProperty->HasAnyPropertyFlags(CPF_ReturnParm) && (!BoundProperty->HasAnyPropertyFlags(CPF_OutParm) || BoundProperty->HasAnyPropertyFlags(CPF_ReferenceParm)) ; const bool bIsReadOnly = BoundProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly) ; // Function input parameters generally get tagged as readonly by the compiler. // If they're actually input/ouput reference parameters, then we can make an exception here. if (bIsReadOnly && !bIsFunctionInput) { // TODO, This should REALLY be an error, but too much code may have been written not following this standard. FText ErrorMessage = LOCTEXT("SetStructFields_StructIsConst", "The @@ is a Read Only property and can not be modified directly."); MessageLog.Warning(*ErrorMessage.ToString(), LinkedStructSourcePin); } } } })
```

<a id="sym-1012111"></a>

## UK2Node_SetFieldsInStruct::ValidateNodeDuringCompilation::__anon17611bed0102

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 256 · function

```
UK2Node_SetFieldsInStruct::ValidateNodeDuringCompilation::__anon17611bed0102(UEdGraphPin* LinkedStructSourcePin)
```

Лямбда AST · строки 256–280

```
256 Захват лямбды — [&MessageLog]
257 Если (UK2Node_VariableGet* GetterNode = Cast<UK2Node_VariableGet>(LinkedStructSourcePin->GetOwningNode()))
259   Если (FProperty* BoundProperty = GetterNode->GetPropertyForVariable())
261     Объявляет — const bool bIsFunctionInput = !BoundProperty->HasAnyPropertyFlags(CPF_ReturnParm) && (!BoundProperty->HasAnyPropertyFlags(CPF_OutParm) || BoundProperty->HasAnyPropertyFlags(CPF_ReferenceParm)) ;
266     Объявляет — const bool bIsReadOnly = BoundProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly) ;
272     Если (bIsReadOnly && !bIsFunctionInput)
275       Объявляет — FText ErrorMessage = LOCTEXT("SetStructFields_StructIsConst", "The @@ is a Read Only property and can not be modified directly.");
276       Вызывает MessageLog.Warning(*ErrorMessage.ToString(), LinkedStructSourcePin)
```

<a id="sym-1012112"></a>

## UK2Node_SetFieldsInStruct::BackTracePinPath

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 284 · function

```
void UK2Node_SetFieldsInStruct::BackTracePinPath(UEdGraphPin * OutputPin,TFunctionRef<void (UEdGraphPin *)> Predicate) const
```

AST · строки 284–306

```
286 Если (bRecursionGuard)
288   Завершает вызов без значения
291 Объявляет — TGuardValue<bool> RecursionGuard(bRecursionGuard, true);
293 Объявляет — UEdGraphNode* OwningNode = OutputPin->GetOwningNode();
294 Если (UK2Node_Knot* KnotNode = Cast<UK2Node_Knot>(OwningNode))
296   Объявляет — UEdGraphPin* KnotInputPin = KnotNode->GetInputPin();
297   Перебор — for (UEdGraphPin* KnotInput : KnotInputPin->LinkedTo)
299     Вызывает BackTracePinPath(KnotInput, Predicate)
302 Иначе
302   Если (OwningNode)
304     Вызывает Predicate(OutputPin)
```

<a id="sym-1012113"></a>

## UK2Node_SetFieldsInStruct::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 308 · function

```
FNodeHandlingFunctor * UK2Node_SetFieldsInStruct::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

AST · строки 308–311

```
310 Возвращает new FKCHandler_SetFieldsInStruct(CompilerContext)
```

<a id="sym-1012114"></a>

## UK2Node_SetFieldsInStruct::ShowCustomPinActions

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 313 · function

```
bool UK2Node_SetFieldsInStruct::ShowCustomPinActions(const UEdGraphPin * Pin,bool bIgnorePinsNum)
```

AST · строки 313–323

```
315 Объявляет — const int32 MinimalPinsNum = 5;
316 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
317 Объявляет — const auto Node = Pin ? Cast<const UK2Node_SetFieldsInStruct>(Pin->GetOwningNodeUnchecked()) : NULL;
318 Возвращает Node && ((Node->Pins.Num() > MinimalPinsNum) || bIgnorePinsNum) && (EGPD_Input == Pin->Direction) && (Pin->PinName != SetFieldsInStructHelper::StructRefPinName()) && !Schema->IsMetaPin(*Pin)
```

<a id="sym-1012115"></a>

## UK2Node_SetFieldsInStruct::RemoveFieldPins

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 325 · function

```
void UK2Node_SetFieldsInStruct::RemoveFieldPins(UEdGraphPin * Pin,EPinsToRemove Selection)
```

AST · строки 325–355

```
327 Если (ShowCustomPinActions(Pin, false) && (Pin->GetOwningNodeUnchecked() == this))
330   Цикл с условием — while (Pin->ParentPin != nullptr)
332     Записывает в Pin значение Pin->ParentPin
335   Объявляет — const bool bHideSelected = (Selection == EPinsToRemove::GivenPin);
336   Объявляет — const bool bHideNotSelected = (Selection == EPinsToRemove::AllOtherPins);
337   Объявляет — bool bWasChanged = false;
338   Перебор — for (FOptionalPinFromProperty& OptionalProperty : ShowPinForProperties)
340     Объявляет — const bool bSelected = (Pin->PinName == OptionalProperty.PropertyName);
341     Объявляет — const bool bHide = (bSelected && bHideSelected) || (!bSelected && bHideNotSelected);
342     Если (OptionalProperty.bShowPin && bHide)
344       Записывает в bWasChanged значение true
345       Записывает в OptionalProperty.bShowPin значение false
346       Вызывает Pin->SetSavePinIfOrphaned(false)
350   Если (bWasChanged)
352     Вызывает ReconstructNode()
```

<a id="sym-1012116"></a>

## UK2Node_SetFieldsInStruct::AllPinsAreShown

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 357 · function

```
bool UK2Node_SetFieldsInStruct::AllPinsAreShown() const
```

AST · строки 357–376

```
359 Объявляет — UEdGraphPin* InputPin = FindPinChecked(SetFieldsInStructHelper::StructRefPinName(), EGPD_Input);
362 Если (InputPin != nullptr && InputPin->SubPins.Num() > 0)
364   Возвращает true
367 Перебор — for (const FOptionalPinFromProperty& OptionalProperty : ShowPinForProperties)
369   Если (!OptionalProperty.bShowPin)
371     Возвращает false
375 Возвращает true
```

<a id="sym-1012117"></a>

## UK2Node_SetFieldsInStruct::RestoreAllPins

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 378 · function

```
void UK2Node_SetFieldsInStruct::RestoreAllPins()
```

AST · строки 378–394

```
380 Объявляет — bool bWasChanged = false;
381 Перебор — for (FOptionalPinFromProperty& OptionalProperty : ShowPinForProperties)
383   Если (!OptionalProperty.bShowPin)
385     Записывает в bWasChanged значение true
386     Записывает в OptionalProperty.bShowPin значение true
390 Если (bWasChanged)
392   Вызывает ReconstructNode()
```

<a id="sym-1012118"></a>

## UK2Node_SetFieldsInStruct::FSetFieldsInStructPinManager::GetRecordDefaults

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 396 · function

```
void UK2Node_SetFieldsInStruct::FSetFieldsInStructPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

Границы Ctags · строки 396–401

```
398 Вызывает FMakeStructPinManager::GetRecordDefaults(TestProperty, Record)
400 Записывает в Record.bShowPin значение false
```

<a id="sym-1012119"></a>

## UK2Node_SetFieldsInStruct::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 403 · function

```
bool UK2Node_SetFieldsInStruct::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 403–413

```
405 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
406 Если (MyPin->bNotConnectable)
408   Записывает в OutReason значение LOCTEXT("SetFieldsInStructConnectionDisallowed", "This pin must enable the override to set a value!").ToString()
409   Возвращает true
412 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-1012120"></a>

## UK2Node_SetFieldsInStruct::CanSplitPin

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 415 · function

```
bool UK2Node_SetFieldsInStruct::CanSplitPin(const UEdGraphPin * Pin) const
```

AST · строки 415–431

```
417 Если (Super::CanSplitPin(Pin))
419   Объявляет — UEdGraphPin* InputPin = FindPinChecked(SetFieldsInStructHelper::StructRefPinName(), EGPD_Input);
420   Если (Pin == InputPin)
422     Возвращает false
425   Возвращает true
427 Иначе
429   Возвращает false
```

<a id="sym-1012121"></a>

## UK2Node_SetFieldsInStruct::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_SetFieldsInStruct.cpp, строка 434 · function

```
void UK2Node_SetFieldsInStruct::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 434–438

```
437 Вызывает Super::SetupMenuActions(ActionRegistrar, FMakeStructSpawnerAllowedDelegate::CreateStatic(&UK2Node_MakeStruct::CanBeMade), EGPD_Output)
```

<a id="sym-1012122"></a>

## UK2Node_SetForEach::UK2Node_SetForEach

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 27 · function

```
UK2Node_SetForEach::UK2Node_SetForEach()
```

AST · строки 27–30

```
29 Записывает в ValueName значение LOCTEXT("ValuePin_FriendlyName", "Set Value").ToString()
```

<a id="sym-1012123"></a>

## UK2Node_SetForEach::GetSetPin

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 32 · function

```
UEdGraphPin * UK2Node_SetForEach::GetSetPin() const
```

Возвращает результат FindPinChecked с аргументами SetPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FindPinChecked(SetPinName)
```

<a id="sym-1012124"></a>

## UK2Node_SetForEach::GetBreakPin

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 37 · function

```
UEdGraphPin * UK2Node_SetForEach::GetBreakPin() const
```

Возвращает результат FindPinChecked с аргументами BreakPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FindPinChecked(BreakPinName)
```

<a id="sym-1012125"></a>

## UK2Node_SetForEach::GetForEachPin

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 42 · function

```
UEdGraphPin * UK2Node_SetForEach::GetForEachPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Then. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Then)
```

<a id="sym-1012126"></a>

## UK2Node_SetForEach::GetValuePin

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 47 · function

```
UEdGraphPin * UK2Node_SetForEach::GetValuePin() const
```

Возвращает результат FindPinChecked с аргументами ValuePinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FindPinChecked(ValuePinName)
```

<a id="sym-1012127"></a>

## UK2Node_SetForEach::GetCompletedPin

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 52 · function

```
UEdGraphPin * UK2Node_SetForEach::GetCompletedPin() const
```

Возвращает результат FindPinChecked с аргументами CompletedPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FindPinChecked(CompletedPinName)
```

<a id="sym-1012128"></a>

## UK2Node_SetForEach::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 57 · function

```
void UK2Node_SetForEach::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 57–72

```
65 Объявляет — UClass* ActionKey = GetClass();
66 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
68   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(ActionKey);
69   Вызывает check(NodeSpawner != nullptr)
70   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012129"></a>

## UK2Node_SetForEach::GetMenuCategory

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 74 · function

```
FText UK2Node_SetForEach::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeMenu", "Utilities|Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LOCTEXT("NodeMenu", "Utilities|Set")
```

<a id="sym-1012130"></a>

## UK2Node_SetForEach::PostReconstructNode

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 79 · function

```
void UK2Node_SetForEach::PostReconstructNode()
```

AST · строки 79–84

```
81 Вызывает Super::PostReconstructNode()
83 Вызывает RefreshWildcardPins()
```

<a id="sym-1012131"></a>

## UK2Node_SetForEach::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 86 · function

```
void UK2Node_SetForEach::AllocateDefaultPins()
```

AST · строки 86–119

```
88 Вызывает Super::AllocateDefaultPins()
90 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
92 Объявляет — UEdGraphNode::FCreatePinParams PinParams;
93 Записывает в PinParams.ContainerType значение EPinContainerType::Set
94 Записывает в PinParams.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_Wildcard
96 Объявляет — UEdGraphPin* SetPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, SetPinName, PinParams);
97 Записывает в SetPin->PinType.bIsConst значение true
98 Записывает в SetPin->PinType.bIsReference значение true
99 Записывает в SetPin->PinFriendlyName значение LOCTEXT("SetPin_FriendlyName", "Set")
101 Объявляет — UEdGraphPin* BreakPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, BreakPinName);
102 Записывает в BreakPin->PinFriendlyName значение LOCTEXT("BreakPin_FriendlyName", "Break")
103 Записывает в BreakPin->bAdvancedView значение true
105 Объявляет — UEdGraphPin* ForEachPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
106 Записывает в ForEachPin->PinFriendlyName значение LOCTEXT("ForEachPin_FriendlyName", "Loop Body")
108 Объявляет — UEdGraphPin* ValuePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, ValuePinName);
109 Записывает в ValuePin->PinFriendlyName значение FText::FromString(ValueName)
111 Объявляет — UEdGraphPin* CompletedPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, CompletedPinName);
112 Записывает в CompletedPin->PinFriendlyName значение LOCTEXT("CompletedPin_FriendlyName", "Completed")
113 Записывает в CompletedPin->PinToolTip значение LOCTEXT("CompletedPin_Tooltip", "Execution once all set elements have been visited").ToString()
115 Если (AdvancedPinDisplay == ENodeAdvancedPins::NoPins)
117   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
```

<a id="sym-1012132"></a>

## UK2Node_SetForEach::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 121 · function

```
void UK2Node_SetForEach::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 121–290

```
123 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
125 Если (CheckForErrors(CompilerContext))
128   Вызывает BreakAllNodeLinks()
129   Завершает вызов без значения
132 Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
137 Объявляет — UEdGraphPin* ForEach_Exec = GetExecPin();
138 Объявляет — UEdGraphPin* ForEach_Set = GetSetPin();
139 Объявляет — UEdGraphPin* ForEach_Break = GetBreakPin();
140 Объявляет — UEdGraphPin* ForEach_ForEach = GetForEachPin();
141 Объявляет — UEdGraphPin* ForEach_Value = GetValuePin();
142 Объявляет — UEdGraphPin* ForEach_Completed = GetCompletedPin();
147 Объявляет — UK2Node_TemporaryVariable* CreateTemporaryVariable = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
148 Записывает в CreateTemporaryVariable->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Int
149 Вызывает CreateTemporaryVariable->AllocateDefaultPins()
151 Объявляет — UEdGraphPin* Temp_Variable = CreateTemporaryVariable->GetVariablePin();
156 Объявляет — UK2Node_AssignmentStatement* InitTemporaryVariable = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
157 Вызывает InitTemporaryVariable->AllocateDefaultPins()
159 Объявляет — UEdGraphPin* Init_Exec = InitTemporaryVariable->GetExecPin();
160 Объявляет — UEdGraphPin* Init_Variable = InitTemporaryVariable->GetVariablePin();
161 Объявляет — UEdGraphPin* Init_Value = InitTemporaryVariable->GetValuePin();
162 Объявляет — UEdGraphPin* Init_Then = InitTemporaryVariable->GetThenPin();
164 Вызывает CompilerContext.MovePinLinksToIntermediate(*ForEach_Exec, *Init_Exec)
165 Вызывает K2Schema->TryCreateConnection(Init_Variable, Temp_Variable)
166 Записывает в Init_Value->DefaultValue значение TEXT("0")
171 Объявляет — UK2Node_IfThenElse* BranchOnIndex = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
172 Вызывает BranchOnIndex->AllocateDefaultPins()
174 Объявляет — UEdGraphPin* Branch_Exec = BranchOnIndex->GetExecPin();
175 Объявляет — UEdGraphPin* Branch_Input = BranchOnIndex->GetConditionPin();
176 Объявляет — UEdGraphPin* Branch_Then = BranchOnIndex->GetThenPin();
177 Объявляет — UEdGraphPin* Branch_Else = BranchOnIndex->GetElsePin();
179 Вызывает Init_Then->MakeLinkTo(Branch_Exec)
180 Вызывает CompilerContext.MovePinLinksToIntermediate(*ForEach_Completed, *Branch_Else)
182 Объявляет — UK2Node_CallFunction* CompareLessThan = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
183 Вызывает CompareLessThan->FunctionReference.SetExternalMember( GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, Less_IntInt), UKismetMathLibrary::StaticClass())
184 Вызывает CompareLessThan->AllocateDefaultPins()
186 Объявляет — UEdGraphPin* Compare_A = CompareLessThan->FindPinChecked(TEXT("A"));
187 Объявляет — UEdGraphPin* Compare_B = CompareLessThan->FindPinChecked(TEXT("B"));
188 Объявляет — UEdGraphPin* Compare_Return = CompareLessThan->GetReturnValuePin();
190 Вызывает Branch_Input->MakeLinkTo(Compare_Return)
191 Вызывает Temp_Variable->MakeLinkTo(Compare_A)
193 Объявляет — UK2Node_CallFunction* GetSetLength = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
194 Вызывает GetSetLength->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UBlueprintSetLibrary, Set_Length), UBlueprintSetLibrary::StaticClass())
195 Вызывает GetSetLength->AllocateDefaultPins()
197 Объявляет — UEdGraphPin* SetLength_Set = GetSetLength->FindPinChecked(TEXT("TargetSet"));
198 Объявляет — UEdGraphPin* SetLength_Return = GetSetLength->GetReturnValuePin();
201 Записывает в SetLength_Set->PinType значение ForEach_Set->PinType
203 Вызывает Compare_B->MakeLinkTo(SetLength_Return)
204 Вызывает CompilerContext.CopyPinLinksToIntermediate(*ForEach_Set, *SetLength_Set)
209 Объявляет — UK2Node_ExecutionSequence* LoopSequence = CompilerContext.SpawnIntermediateNode<UK2Node_ExecutionSequence>(this, SourceGraph);
210 Вызывает LoopSequence->AllocateDefaultPins()
212 Объявляет — UEdGraphPin* Sequence_Exec = LoopSequence->GetExecPin();
213 Объявляет — UEdGraphPin* Sequence_One = LoopSequence->GetThenPinGivenIndex(0);
214 Объявляет — UEdGraphPin* Sequence_Two = LoopSequence->GetThenPinGivenIndex(1);
216 Вызывает Branch_Then->MakeLinkTo(Sequence_Exec)
217 Вызывает CompilerContext.MovePinLinksToIntermediate(*ForEach_ForEach, *Sequence_One)
219 Объявляет — UK2Node_CallFunction* GetSetElement = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
220 Вызывает GetSetElement->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UBlueprintSetLibrary, Set_GetItemByIndex), UBlueprintSetLibrary::StaticClass())
221 Вызывает GetSetElement->AllocateDefaultPins()
223 Объявляет — UEdGraphPin* GetElement_Set = GetSetElement->FindPinChecked(TEXT("TargetSet"));
224 Объявляет — UEdGraphPin* GetElement_Index = GetSetElement->FindPinChecked(TEXT("Index"));
225 Объявляет — UEdGraphPin* GetElement_Value = GetSetElement->FindPinChecked(TEXT("Item"));
228 Записывает в GetElement_Set->PinType значение ForEach_Set->PinType
229 Записывает в GetElement_Value->PinType значение ForEach_Value->PinType
231 Вызывает CompilerContext.CopyPinLinksToIntermediate(*ForEach_Set, *GetElement_Set)
232 Вызывает GetElement_Index->MakeLinkTo(Temp_Variable)
233 Вызывает CompilerContext.MovePinLinksToIntermediate(*ForEach_Value, *GetElement_Value)
238 Объявляет — const auto IncrementVariable = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
239 Вызывает IncrementVariable->AllocateDefaultPins()
241 Объявляет — UEdGraphPin* Inc_Exec = IncrementVariable->GetExecPin();
242 Объявляет — UEdGraphPin* Inc_Variable = IncrementVariable->GetVariablePin();
243 Объявляет — UEdGraphPin* Inc_Value = IncrementVariable->GetValuePin();
244 Объявляет — UEdGraphPin* Inc_Then = IncrementVariable->GetThenPin();
246 Вызывает Sequence_Two->MakeLinkTo(Inc_Exec)
247 Вызывает Branch_Exec->MakeLinkTo(Inc_Then)
248 Вызывает K2Schema->TryCreateConnection(Temp_Variable, Inc_Variable)
250 Объявляет — UK2Node_CallFunction* AddOne = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
251 Вызывает AddOne->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, Add_IntInt), UKismetMathLibrary::StaticClass())
252 Вызывает AddOne->AllocateDefaultPins()
254 Объявляет — UEdGraphPin* Add_A = AddOne->FindPinChecked(TEXT("A"));
255 Объявляет — UEdGraphPin* Add_B = AddOne->FindPinChecked(TEXT("B"));
256 Объявляет — UEdGraphPin* Add_Return = AddOne->GetReturnValuePin();
258 Вызывает Temp_Variable->MakeLinkTo(Add_A)
259 Записывает в Add_B->DefaultValue значение TEXT("1")
260 Вызывает Add_Return->MakeLinkTo(Inc_Value)
266 Объявляет — UK2Node_AssignmentStatement* SetVariable = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
267 Вызывает SetVariable->AllocateDefaultPins()
269 Объявляет — UEdGraphPin* Set_Exec = SetVariable->GetExecPin();
270 Объявляет — UEdGraphPin* Set_Variable = SetVariable->GetVariablePin();
271 Объявляет — UEdGraphPin* Set_Value = SetVariable->GetValuePin();
273 Вызывает CompilerContext.MovePinLinksToIntermediate(*ForEach_Break, *Set_Exec)
274 Вызывает K2Schema->TryCreateConnection(Temp_Variable, Set_Variable)
276 Объявляет — UK2Node_CallFunction* GetSetLastIndex = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
277 Вызывает GetSetLastIndex->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UBlueprintSetLibrary, Set_GetLastIndex), UBlueprintSetLibrary::StaticClass())
278 Вызывает GetSetLastIndex->AllocateDefaultPins()
280 Объявляет — UEdGraphPin* GetIndex_Set = GetSetLastIndex->FindPinChecked(TEXT("TargetSet"));
281 Объявляет — UEdGraphPin* GetIndex_Return = GetSetLastIndex->GetReturnValuePin();
284 Записывает в GetIndex_Set->PinType значение ForEach_Set->PinType
285 Вызывает CompilerContext.CopyPinLinksToIntermediate(*ForEach_Set, *GetIndex_Set)
287 Вызывает GetIndex_Return->MakeLinkTo(Set_Value)
289 Вызывает BreakAllNodeLinks()
```

<a id="sym-1012133"></a>

## UK2Node_SetForEach::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 292 · function

```
FText UK2Node_SetForEach::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 292–295

```
294 Возвращает LOCTEXT("NodeTitle", "For Each Loop (Set)")
```

<a id="sym-1012134"></a>

## UK2Node_SetForEach::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 297 · function

```
FText UK2Node_SetForEach::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Loop over each element of a Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает LOCTEXT("NodeToolTip", "Loop over each element of a Set")
```

<a id="sym-1012135"></a>

## UK2Node_SetForEach::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 302 · function

```
FSlateIcon UK2Node_SetForEach::GetIconAndTint(FLinearColor & OutColor) const
```

Возвращает результат FSlateIcon с аргументами "EditorStyle", "GraphEditor.Macro.ForEach_16x". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает FSlateIcon("EditorStyle", "GraphEditor.Macro.ForEach_16x")
```

<a id="sym-1012136"></a>

## UK2Node_SetForEach::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 307 · function

```
void UK2Node_SetForEach::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 307–317

```
309 Вызывает Super::NotifyPinConnectionListChanged(Pin)
311 Вызывает check(Pin)
313 Если (Pin->PinName == SetPinName)
315   Вызывает RefreshWildcardPins()
```

<a id="sym-1012137"></a>

## UK2Node_SetForEach::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 319 · function

```
void UK2Node_SetForEach::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 319–337

```
321 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
323 Объявляет — bool bRefresh = false;
325 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UK2Node_SetForEach, ValueName))
327   Записывает в GetValuePin()->PinFriendlyName значение FText::FromString(ValueName)
328   Записывает в bRefresh значение true
331 Если (bRefresh)
334   Вызывает GetGraph()->NotifyGraphChanged()
335   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprint())
```

<a id="sym-1012138"></a>

## UK2Node_SetForEach::CheckForErrors

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 339 · function

```
bool UK2Node_SetForEach::CheckForErrors(const FKismetCompilerContext & CompilerContext)
```

AST · строки 339–350

```
341 Объявляет — bool bError = false;
343 Если (GetSetPin()->LinkedTo.Num() == 0)
345   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSet_Error", "For Each (Set) node @@ must have a Set to iterate." ).ToString(), this)
346   Записывает в bError значение true
349 Возвращает bError
```

<a id="sym-1012139"></a>

## UK2Node_SetForEach::RefreshWildcardPins

Source/Editor/BlueprintGraph/Private/K2Node_SetForEach.cpp, строка 352 · function

```
void UK2Node_SetForEach::RefreshWildcardPins()
```

AST · строки 352–383

```
354 Объявляет — UEdGraphPin* SetPin = GetSetPin();
355 Вызывает check(SetPin)
357 Объявляет — UEdGraphPin* ValuePin = GetValuePin();
358 Вызывает check(ValuePin)
360 Объявляет — const bool bIsWildcardPin = FWildcardNodeUtils::IsWildcardPin(SetPin);
361 Если (bIsWildcardPin && SetPin->LinkedTo.Num() > 0)
363   Если (const UEdGraphPin* InferrablePin = FWildcardNodeUtils::FindInferrableLinkedPin(SetPin))
365     Вызывает FWildcardNodeUtils::InferType(SetPin, InferrablePin->PinType)
370     Если (FWildcardNodeUtils::IsWildcardPin(ValuePin))
372       Вызывает FWildcardNodeUtils::InferType(ValuePin, InferrablePin->PinType)
378 Если (SetPin->LinkedTo.Num() == 0)
380   Вызывает FWildcardNodeUtils::ResetToWildcard(SetPin)
381   Вызывает FWildcardNodeUtils::ResetToWildcard(ValuePin)
```

<a id="sym-1012140"></a>

## FKCHandler_SetVariableOnPersistentFrame::FKCHandler_SetVariableOnPersistentFrame

Source/Editor/BlueprintGraph/Private/K2Node_SetVariableOnPersistentFrame.cpp, строка 37 · function

```
FKCHandler_SetVariableOnPersistentFrame::FKCHandler_SetVariableOnPersistentFrame(FKismetCompilerContext & InCompilerContext)
```

AST · строки 37–39

```
38 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
39 Пустое тело функции.
```

<a id="sym-1012141"></a>

## FKCHandler_SetVariableOnPersistentFrame::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_SetVariableOnPersistentFrame.cpp, строка 41 · function

```
void FKCHandler_SetVariableOnPersistentFrame::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 41–74

```
43 Вызывает check(Node && CompilerContext.GetSchema())
44 Перебор — for (auto Pin : Node->Pins)
46   Если (!Pin || CompilerContext.GetSchema()->IsMetaPin(*Pin))
48     Переходит к следующей итерации — continue;
51   Если ((Pin->Direction != EGPD_Input) || (1 != Pin->LinkedTo.Num()) || Context.bIsUbergraph || !Context.NewClass || !Context.NewClass->UberGraphFunction)
53     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SetVariableOnPersistentFrame_IceError", "ICE SetVariableOnPersistentFrame @@").ToString(), Pin)
54     Завершает вызов без значения
57   Объявляет — bool bIsSparseProperty;
58   Объявляет — FProperty* BoundProperty = FKismetCompilerUtilities::FindPropertyInScope(Context.NewClass->UberGraphFunction, Pin, CompilerContext.MessageLog, CompilerContext.GetSchema(), Context.NewClass, bIsSparseProperty);
60   Вызывает check(!bIsSparseProperty)
61   Если (!BoundProperty || (BoundProperty->GetOwner<UObject>() != Context.NewClass->UberGraphFunction))
63     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SetVariableOnPersistentFrame_IceErrorNoProperty", "ICE SetVariableOnPersistentFrame - No property found. @@").ToString(), Pin)
64     Завершает вызов без значения
68   Объявляет — FBPTerminal* Term = new FBPTerminal();
69   Вызывает Context.PersistentFrameVariableReferences.Add(Term)
70   Вызывает Term->CopyFromPin(Pin, Pin->PinName)
71   Записывает в Term->AssociatedVarProperty значение BoundProperty
72   Вызывает Context.NetMap.Add(Pin, Term)
```

<a id="sym-1012142"></a>

## FKCHandler_SetVariableOnPersistentFrame::Compile

Source/Editor/BlueprintGraph/Private/K2Node_SetVariableOnPersistentFrame.cpp, строка 76 · function

```
void FKCHandler_SetVariableOnPersistentFrame::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 76–104

```
78 Вызывает check(Node && CompilerContext.GetSchema())
79 Перебор — for (auto Pin : Node->Pins)
81   Если (!Pin || CompilerContext.GetSchema()->IsMetaPin(*Pin))
83     Переходит к следующей итерации — continue;
86   Объявляет — FBPTerminal** DestTerm = Context.NetMap.Find(Pin);
87   Объявляет — FBPTerminal** SourceTerm = Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(Pin));
88   Если (DestTerm && *DestTerm && SourceTerm && *SourceTerm)
90     Объявляет — FBlueprintCompiledStatement& Statement = Context.AppendStatementForNode(Node);
91     Записывает в Statement.Type значение KCST_AssignmentOnPersistentFrame
92     Записывает в Statement.LHS значение *DestTerm
93     Вызывает Statement.RHS.Add(*SourceTerm)
95   Иначе
97     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SetVariableOnPersistentFrame_NoTerm", "ICE SetVariableOnPersistentFrame - No terminal found. @@").ToString(), Pin)
98     Завершает вызов без значения
103 Вызывает GenerateSimpleThenGoto(Context, *Node)
```

<a id="sym-1012143"></a>

## UK2Node_SetVariableOnPersistentFrame::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_SetVariableOnPersistentFrame.cpp, строка 107 · function

```
void UK2Node_SetVariableOnPersistentFrame::AllocateDefaultPins()
```

AST · строки 107–113

```
109 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
110 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
112 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012144"></a>

## UK2Node_SetVariableOnPersistentFrame::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_SetVariableOnPersistentFrame.cpp, строка 115 · function

```
FNodeHandlingFunctor * UK2Node_SetVariableOnPersistentFrame::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 115–118

```
117 Возвращает new FKCHandler_SetVariableOnPersistentFrame(CompilerContext)
```

<a id="sym-1012145"></a>

## UK2Node_SpawnActor::UK2Node_SpawnActor

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 54 · function

```
UK2Node_SpawnActor::UK2Node_SpawnActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–58

```
55 Инициализирует — : Super(ObjectInitializer)
57 Записывает в NodeTooltip значение LOCTEXT("NodeTooltip", "Attempts to spawn a new Actor with the specified transform")
```

<a id="sym-1012146"></a>

## UK2Node_SpawnActor::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 60 · function

```
void UK2Node_SpawnActor::AllocateDefaultPins()
```

AST · строки 60–92

```
62 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
65 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
66 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
69 Если (FBlueprintEditorUtils::ShouldShowWorldContextPin(GetBlueprint()))
71   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UObject::StaticClass(), FK2Node_SpawnActorHelper::WorldContextPinName)
75 Объявляет — UEdGraphPin* BlueprintPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UBlueprint::StaticClass(), FK2Node_SpawnActorHelper::BlueprintPinName);
76 Вызывает K2Schema->ConstructBasicPinTooltip(*BlueprintPin, LOCTEXT("BlueprintPinDescription", "The blueprint Actor you want to spawn"), BlueprintPin->PinToolTip)
79 Объявляет — UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
80 Объявляет — UEdGraphPin* TransformPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, TransformStruct, FK2Node_SpawnActorHelper::SpawnTransformPinName);
81 Вызывает K2Schema->ConstructBasicPinTooltip(*TransformPin, LOCTEXT("TransformPinDescription", "The transform to spawn the Actor with"), TransformPin->PinToolTip)
84 Объявляет — UEdGraphPin* NoCollisionFailPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Boolean, FK2Node_SpawnActorHelper::NoCollisionFailPinName);
85 Вызывает K2Schema->ConstructBasicPinTooltip(*NoCollisionFailPin, LOCTEXT("NoCollisionFailPinDescription", "Determines if the Actor should be spawned when the location is blocked by a collision"), NoCollisionFailPin->PinToolTip)
88 Объявляет — UEdGraphPin* ResultPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, AActor::StaticClass(), UEdGraphSchema_K2::PN_ReturnValue);
89 Вызывает K2Schema->ConstructBasicPinTooltip(*ResultPin, LOCTEXT("ResultPinDescription", "The spawned Actor"), ResultPin->PinToolTip)
91 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012147"></a>

## UK2Node_SpawnActor::CreatePinsForClass

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 94 · function

```
void UK2Node_SpawnActor::CreatePinsForClass(UClass * InClass)
```

AST · строки 94–128

```
96 Вызывает check(InClass != NULL)
98 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
100 Цикл — for (TFieldIterator<FProperty> PropertyIt(InClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
102   Объявляет — FProperty* Property = *PropertyIt;
103   Объявляет — UClass* PropertyClass = CastChecked<UClass>(Property->GetOwner<UObject>());
104   Объявляет — const bool bIsDelegate = Property->IsA(FMulticastDelegateProperty::StaticClass());
105   Объявляет — const bool bIsExposedToSpawn = UEdGraphSchema_K2::IsPropertyExposedOnSpawn(Property);
106   Объявляет — const bool bIsSettableExternally = !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance);
108   Если ( bIsExposedToSpawn && !Property->HasAnyPropertyFlags(CPF_Parm) && bIsSettableExternally && Property->HasAllPropertyFlags(CPF_BlueprintVisible) && !bIsDelegate )
114     Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, NAME_None, Property->GetFName());
115     Объявляет — const bool bPinGood = (Pin != nullptr) && K2Schema->ConvertPropertyToPinType(Property, /*out*/ Pin->PinType);
118     Если (Pin != nullptr)
120       Вызывает K2Schema->ConstructBasicPinTooltip(*Pin, Property->GetToolTipText(), Pin->PinToolTip)
126 Объявляет — UEdGraphPin* ResultPin = GetResultPin();
127 Записывает в ResultPin->PinType.PinSubCategoryObject значение InClass
```

<a id="sym-1012148"></a>

## UK2Node_SpawnActor::GetClassToSpawn

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 130 · function

```
UClass * UK2Node_SpawnActor::GetClassToSpawn(const TArray<UEdGraphPin * > * InPinsToSearch) const
```

AST · строки 130–143

```
132 Объявляет — UClass* UseSpawnClass = NULL;
133 Объявляет — const TArray<UEdGraphPin*>* PinsToSearch = InPinsToSearch ? InPinsToSearch : &Pins;
135 Объявляет — UEdGraphPin* BlueprintPin = GetBlueprintPin(PinsToSearch);
136 Если (BlueprintPin && BlueprintPin->DefaultObject != NULL && BlueprintPin->LinkedTo.Num() == 0)
138   Объявляет — UBlueprint* BP = CastChecked<UBlueprint>(BlueprintPin->DefaultObject);
139   Записывает в UseSpawnClass значение BP->GeneratedClass
142 Возвращает UseSpawnClass
```

<a id="sym-1012149"></a>

## UK2Node_SpawnActor::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 145 · function

```
void UK2Node_SpawnActor::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 145–155

```
147 Вызывает AllocateDefaultPins()
148 Объявляет — UClass* UseSpawnClass = GetClassToSpawn(&OldPins);
149 Если ( UseSpawnClass != NULL )
151   Вызывает CreatePinsForClass(UseSpawnClass)
154 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-1012150"></a>

## UK2Node_SpawnActor::IsSpawnVarPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 157 · function

```
bool UK2Node_SpawnActor::IsSpawnVarPin(UEdGraphPin * Pin) const
```

AST · строки 157–171

```
159 Если (Pin->ParentPin)
161   Возвращает IsSpawnVarPin(Pin->ParentPin)
164 Возвращает ( Pin->PinName != UEdGraphSchema_K2::PN_Execute && Pin->PinName != UEdGraphSchema_K2::PN_Then && Pin->PinName != UEdGraphSchema_K2::PN_ReturnValue && Pin->PinName != FK2Node_SpawnActorHelper::BlueprintPinName && Pin->PinName != FK2Node_SpawnActorHelper::WorldContextPinName && Pin->PinName != FK2Node_SpawnActorHelper::NoCollisionFailPinName && Pin->PinName != FK2Node_SpawnActorHelper::SpawnTransformPinName )
```

<a id="sym-1012151"></a>

## UK2Node_SpawnActor::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 174 · function

```
void UK2Node_SpawnActor::PinDefaultValueChanged(UEdGraphPin * ChangedPin)
```

AST · строки 174–211

```
176 Если (ChangedPin->PinName == FK2Node_SpawnActorHelper::BlueprintPinName)
178   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
181   Объявляет — UEdGraphPin* ResultPin = GetResultPin();
182   Вызывает ResultPin->BreakAllPinLinks()
185   Объявляет — TArray<UEdGraphPin*> OldPins = Pins;
186   Цикл — for (int32 i = 0; i < OldPins.Num(); i++)
188     Объявляет — UEdGraphPin* OldPin = OldPins[i];
189     Если (IsSpawnVarPin(OldPin))
191       Вызывает OldPin->MarkAsGarbage()
192       Вызывает Pins.Remove(OldPin)
196   Вызывает CachedNodeTitle.MarkDirty()
198   Объявляет — UClass* UseSpawnClass = GetClassToSpawn();
199   Если (UseSpawnClass != NULL)
201     Вызывает CreatePinsForClass(UseSpawnClass)
205   Объявляет — UEdGraph* Graph = GetGraph();
206   Вызывает Graph->NotifyNodeChanged(this)
209   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprint())
```

<a id="sym-1012152"></a>

## UK2Node_SpawnActor::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 213 · function

```
FText UK2Node_SpawnActor::GetTooltipText() const
```

AST · строки 213–216

```
215 Возвращает NodeTooltip
```

<a id="sym-1012153"></a>

## UK2Node_SpawnActor::GetBlueprintPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 218 · function

```
UEdGraphPin * UK2Node_SpawnActor::GetBlueprintPin(const TArray<UEdGraphPin * > * InPinsToSearch) const
```

AST · строки 218–233

```
220 Объявляет — const TArray<UEdGraphPin*>* PinsToSearch = InPinsToSearch ? InPinsToSearch : &Pins;
222 Объявляет — UEdGraphPin* Pin = nullptr;
223 Перебор — for (UEdGraphPin* TestPin : *PinsToSearch)
225   Если ( TestPin && TestPin->PinName == FK2Node_SpawnActorHelper::BlueprintPinName )
227     Записывает в Pin значение TestPin
228     Выходит из ближайшего цикла или switch — break;
231 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
232 Возвращает Pin
```

<a id="sym-1012154"></a>

## UK2Node_SpawnActor::GetSpawnTransformPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 235 · function

```
UEdGraphPin * UK2Node_SpawnActor::GetSpawnTransformPin() const
```

AST · строки 235–240

```
237 Объявляет — UEdGraphPin* Pin = FindPinChecked(FK2Node_SpawnActorHelper::SpawnTransformPinName);
238 Вызывает check(Pin->Direction == EGPD_Input)
239 Возвращает Pin
```

<a id="sym-1012155"></a>

## UK2Node_SpawnActor::GetNoCollisionFailPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 242 · function

```
UEdGraphPin * UK2Node_SpawnActor::GetNoCollisionFailPin() const
```

AST · строки 242–247

```
244 Объявляет — UEdGraphPin* Pin = FindPinChecked(FK2Node_SpawnActorHelper::NoCollisionFailPinName);
245 Вызывает check(Pin->Direction == EGPD_Input)
246 Возвращает Pin
```

<a id="sym-1012156"></a>

## UK2Node_SpawnActor::GetWorldContextPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 249 · function

```
UEdGraphPin * UK2Node_SpawnActor::GetWorldContextPin() const
```

AST · строки 249–254

```
251 Объявляет — UEdGraphPin* Pin = FindPin(FK2Node_SpawnActorHelper::WorldContextPinName);
252 Вызывает check(Pin == NULL || Pin->Direction == EGPD_Input)
253 Возвращает Pin
```

<a id="sym-1012157"></a>

## UK2Node_SpawnActor::GetResultPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 256 · function

```
UEdGraphPin * UK2Node_SpawnActor::GetResultPin() const
```

AST · строки 256–261

```
258 Объявляет — UEdGraphPin* Pin = FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
259 Вызывает check(Pin->Direction == EGPD_Output)
260 Возвращает Pin
```

<a id="sym-1012158"></a>

## UK2Node_SpawnActor::GetNodeTitleColor

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 263 · function

```
FLinearColor UK2Node_SpawnActor::GetNodeTitleColor() const
```

Возвращает результат Super::GetNodeTitleColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает Super::GetNodeTitleColor()
```

<a id="sym-1012159"></a>

## UK2Node_SpawnActor::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 269 · function

```
FText UK2Node_SpawnActor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 269–289

```
271 Объявляет — UEdGraphPin* BlueprintPin = GetBlueprintPin();
272 Если (BlueprintPin == NULL)
274   Возвращает NSLOCTEXT("K2Node", "SpawnActorNone_Title", "SpawnActor NONE")
276 Иначе
276   Если (BlueprintPin->LinkedTo.Num() > 0)
279     Возвращает NSLOCTEXT("K2Node", "SpawnActorUnknown_Title", "SpawnActor")
281   Иначе
281     Если (CachedNodeTitle.IsOutOfDate(this))
283       Объявляет — FFormatNamedArguments Args;
284       Вызывает Args.Add(TEXT("ActorName"), FText::FromString(BlueprintPin->DefaultObject->GetName()))
286       Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SpawnActor", "SpawnActor {ActorName}"), Args), this)
288 Возвращает CachedNodeTitle
```

<a id="sym-1012160"></a>

## UK2Node_SpawnActor::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 291 · function

```
bool UK2Node_SpawnActor::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 291–295

```
293 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
294 Возвращает Super::IsCompatibleWithGraph(TargetGraph) && (!Blueprint || FBlueprintEditorUtils::FindUserConstructionScript(Blueprint) != TargetGraph)
```

<a id="sym-1012161"></a>

## UK2Node_SpawnActor::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 297 · function

```
FNodeHandlingFunctor * UK2Node_SpawnActor::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 297–300

```
299 Возвращает new FNodeHandlingFunctor(CompilerContext)
```

<a id="sym-1012162"></a>

## UK2Node_SpawnActor::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 302 · function

```
void UK2Node_SpawnActor::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 302–494

```
304 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
306 Объявляет — static FName BeginSpawningBlueprintFuncName = GET_FUNCTION_NAME_CHECKED(UGameplayStatics, BeginSpawningActorFromBlueprint);
307 Объявляет — static FName BlueprintParamName(TEXT("Blueprint"));
308 Объявляет — static FName WorldContextParamName(TEXT("WorldContextObject"));
310 Объявляет — static FName FinishSpawningFuncName = GET_FUNCTION_NAME_CHECKED(UGameplayStatics, FinishSpawningActor);
311 Объявляет — static FName ActorParamName(TEXT("Actor"));
312 Объявляет — static FName TransformParamName(TEXT("SpawnTransform"));
313 Объявляет — static FName NoCollisionFailParamName(TEXT("bNoCollisionFail"));
315 Объявляет — static FName ObjectParamName(TEXT("Object"));
316 Объявляет — static FName ValueParamName(TEXT("Value"));
317 Объявляет — static FName PropertyNameParamName(TEXT("PropertyName"));
319 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
321 Объявляет — UEdGraphPin* SpawnNodeExec = GetExecPin();
322 Объявляет — UEdGraphPin* SpawnNodeTransform = GetSpawnTransformPin();
323 Объявляет — UEdGraphPin* SpawnNodeNoCollisionFail = GetNoCollisionFailPin();
324 Объявляет — UEdGraphPin* SpawnWorldContextPin = GetWorldContextPin();
325 Объявляет — UEdGraphPin* SpawnBlueprintPin = GetBlueprintPin();
326 Объявляет — UEdGraphPin* SpawnNodeThen = GetThenPin();
327 Объявляет — UEdGraphPin* SpawnNodeResult = GetResultPin();
329 Объявляет — UBlueprint* SpawnBlueprint = NULL;
330 Если (SpawnBlueprintPin != NULL)
332   Записывает в SpawnBlueprint значение Cast<UBlueprint>(SpawnBlueprintPin->DefaultObject)
335 Если (NULL == SpawnBlueprint)
337   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SpawnActorNodeMissingBlueprint_Error", "Spawn node @@ must have a blueprint specified.").ToString(), this)
339   Вызывает BreakAllNodeLinks()
340   Завершает вызов без значения
343 Если (0 == SpawnBlueprintPin->LinkedTo.Num())
345   Если (NULL == SpawnBlueprint)
347     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SpawnActorNodeMissingBlueprint_Error", "Spawn node @@ must have a blueprint specified.").ToString(), this)
349     Вызывает BreakAllNodeLinks()
350     Завершает вызов без значения
354   Объявляет — const UClass* GeneratedClass = SpawnBlueprint->GeneratedClass;
355   Объявляет — bool bInvalidBase = GeneratedClass && !GeneratedClass->IsChildOf(AActor::StaticClass());
357   Объявляет — const UClass* SkeletonGeneratedClass = SpawnBlueprint->SkeletonGeneratedClass;
358   Обновляет bInvalidBase операцией |= с SkeletonGeneratedClass && !SkeletonGeneratedClass->IsChildOf(AActor::StaticClass())
360   Если (bInvalidBase)
362     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SpawnActorNodeInvalidBlueprint_Error", "Spawn node @@ must have a blueprint based on Actor specified.").ToString(), this)
364     Вызывает BreakAllNodeLinks()
365     Завершает вызов без значения
371 Объявляет — UK2Node_CallFunction* CallBeginSpawnNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
372 Вызывает CallBeginSpawnNode->FunctionReference.SetExternalMember(BeginSpawningBlueprintFuncName, UGameplayStatics::StaticClass())
373 Вызывает CallBeginSpawnNode->AllocateDefaultPins()
375 Объявляет — UEdGraphPin* CallBeginExec = CallBeginSpawnNode->GetExecPin();
376 Объявляет — UEdGraphPin* CallBeginWorldContextPin = CallBeginSpawnNode->FindPinChecked(WorldContextParamName);
377 Объявляет — UEdGraphPin* CallBeginBlueprintPin = CallBeginSpawnNode->FindPinChecked(BlueprintParamName);
378 Объявляет — UEdGraphPin* CallBeginTransform = CallBeginSpawnNode->FindPinChecked(TransformParamName);
379 Объявляет — UEdGraphPin* CallBeginNoCollisionFail = CallBeginSpawnNode->FindPinChecked(NoCollisionFailParamName);
380 Объявляет — UEdGraphPin* CallBeginResult = CallBeginSpawnNode->GetReturnValuePin();
383 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeExec, *CallBeginExec)
385 Если (SpawnBlueprintPin->LinkedTo.Num() > 0)
388   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnBlueprintPin, *CallBeginBlueprintPin)
390 Иначе
393   Записывает в CallBeginBlueprintPin->DefaultObject значение SpawnBlueprint
397 Если (SpawnWorldContextPin)
399   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnWorldContextPin, *CallBeginWorldContextPin)
403 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeTransform, *CallBeginTransform)
406 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeNoCollisionFail, *CallBeginNoCollisionFail)
410 Объявляет — UK2Node_CallFunction* CallFinishSpawnNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
411 Вызывает CallFinishSpawnNode->FunctionReference.SetExternalMember(FinishSpawningFuncName, UGameplayStatics::StaticClass())
412 Вызывает CallFinishSpawnNode->AllocateDefaultPins()
414 Объявляет — UEdGraphPin* CallFinishExec = CallFinishSpawnNode->GetExecPin();
415 Объявляет — UEdGraphPin* CallFinishThen = CallFinishSpawnNode->GetThenPin();
416 Объявляет — UEdGraphPin* CallFinishActor = CallFinishSpawnNode->FindPinChecked(ActorParamName);
417 Объявляет — UEdGraphPin* CallFinishTransform = CallFinishSpawnNode->FindPinChecked(TransformParamName);
418 Объявляет — UEdGraphPin* CallFinishResult = CallFinishSpawnNode->GetReturnValuePin();
421 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeThen, *CallFinishThen)
424 Вызывает CompilerContext.CopyPinLinksToIntermediate(*CallBeginTransform, *CallFinishTransform)
427 Вызывает CallBeginResult->MakeLinkTo(CallFinishActor)
430 Записывает в CallFinishResult->PinType значение SpawnNodeResult->PinType
431 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeResult, *CallFinishResult)
437 Объявляет — UK2Node_CallFunction* LastNode = CallBeginSpawnNode;
440 Цикл — for(int32 PinIdx=0; PinIdx < Pins.Num(); PinIdx++)
443   Объявляет — UEdGraphPin* SpawnVarPin = Pins[PinIdx];
444   Если (SpawnVarPin->LinkedTo.Num() > 0)
446     Объявляет — UFunction* SetByNameFunction = Schema->FindSetVariableByNameFunction(SpawnVarPin->PinType);
447     Если (SetByNameFunction)
449       Объявляет — UK2Node_CallFunction* SetVarNode = NULL;
450       Если (SpawnVarPin->PinType.IsArray())
452         Записывает в SetVarNode значение CompilerContext.SpawnIntermediateNode<UK2Node_CallArrayFunction>(this, SourceGraph)
454       Иначе
456         Записывает в SetVarNode значение CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph)
458       Вызывает SetVarNode->SetFromFunction(SetByNameFunction)
459       Вызывает SetVarNode->AllocateDefaultPins()
462       Объявляет — UEdGraphPin* LastThen = LastNode->GetThenPin();
463       Объявляет — UEdGraphPin* SetVarExec = SetVarNode->GetExecPin();
464       Вызывает LastThen->MakeLinkTo(SetVarExec)
467       Объявляет — UEdGraphPin* ObjectPin = SetVarNode->FindPinChecked(ObjectParamName);
468       Вызывает CallBeginResult->MakeLinkTo(ObjectPin)
471       Объявляет — UEdGraphPin* PropertyNamePin = SetVarNode->FindPinChecked(PropertyNameParamName);
472       Записывает в PropertyNamePin->DefaultValue значение SpawnVarPin->PinName.ToString()
475       Объявляет — UEdGraphPin* ValuePin = SetVarNode->FindPinChecked(ValueParamName);
476       Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnVarPin, *ValuePin)
477       Если (SpawnVarPin->PinType.IsArray())
479         Вызывает SetVarNode->PinConnectionListChanged(ValuePin)
483       Записывает в LastNode значение SetVarNode
489 Объявляет — UEdGraphPin* LastThen = LastNode->GetThenPin();
490 Вызывает LastThen->MakeLinkTo(CallFinishExec)
493 Вызывает BreakAllNodeLinks()
```

<a id="sym-1012163"></a>

## UK2Node_SpawnActor::HasExternalDependencies

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 496 · function

```
bool UK2Node_SpawnActor::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

AST · строки 496–507

```
498 Объявляет — UClass* SourceClass = GetClassToSpawn();
499 Объявляет — const UBlueprint* SourceBlueprint = GetBlueprint();
500 Объявляет — const bool bResult = (SourceClass != NULL) && (SourceClass->ClassGeneratedBy.Get() != SourceBlueprint);
501 Если (bResult && OptionalOutput)
503   Вызывает OptionalOutput->AddUnique(SourceClass)
505 Объявляет — const bool bSuperResult = Super::HasExternalDependencies(OptionalOutput);
506 Возвращает bSuperResult || bResult
```

<a id="sym-1012164"></a>

## UK2Node_SpawnActor::GetNodeAttributes

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 509 · function

```
void UK2Node_SpawnActor::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

AST · строки 509–517

```
511 Объявляет — UClass* ClassToSpawn = GetClassToSpawn();
512 Объявляет — const FString ClassToSpawnStr = ClassToSpawn ? ClassToSpawn->GetName() : TEXT( "InvalidClass" );
513 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Type" ), TEXT( "SpawnActor" ) ))
514 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Class" ), GetClass()->GetName() ))
515 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Name" ), GetName() ))
516 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "ActorClass" ), ClassToSpawnStr ))
```

<a id="sym-1012165"></a>

## UK2Node_SpawnActor::IsDeprecated

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 519 · function

```
bool UK2Node_SpawnActor::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 519–522

```
521 Возвращает false
```

<a id="sym-1012166"></a>

## UK2Node_SpawnActor::GetDeprecationResponse

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 524 · function

```
FEdGraphNodeDeprecationResponse UK2Node_SpawnActor::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

AST · строки 524–534

```
526 Объявляет — FEdGraphNodeDeprecationResponse Response = Super::GetDeprecationResponse(DeprecationType);
527 Если (DeprecationType == EEdGraphNodeDeprecationType::NodeTypeIsDeprecated)
529   Записывает в Response.MessageType значение EEdGraphNodeDeprecationMessageType::None
530   Записывает в Response.MessageText значение LOCTEXT("SpawnActorNodeOnlyDefaultBlueprint_Deprecatio", "Spawn Actor @@ is DEPRECATED and should be replaced by SpawnActorFromClass")
533 Возвращает Response
```

<a id="sym-1012167"></a>

## UK2Node_SpawnActor::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActor.cpp, строка 536 · function

```
FSlateIcon UK2Node_SpawnActor::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 536–540

```
538 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.SpawnActor_16x");
539 Возвращает Icon
```

<a id="sym-1012168"></a>

## UK2Node_SpawnActorFromClass::UK2Node_SpawnActorFromClass

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 62 · function

```
UK2Node_SpawnActorFromClass::UK2Node_SpawnActorFromClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–66

```
63 Инициализирует — : Super(ObjectInitializer)
65 Записывает в NodeTooltip значение LOCTEXT("NodeTooltip", "Attempts to spawn a new Actor with the specified transform")
```

<a id="sym-1012169"></a>

## UK2Node_SpawnActorFromClass::GetClassPinBaseClass

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 68 · function

```
UClass * UK2Node_SpawnActorFromClass::GetClassPinBaseClass() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает AActor::StaticClass()
```

<a id="sym-1012170"></a>

## UK2Node_SpawnActorFromClass::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 73 · function

```
void UK2Node_SpawnActorFromClass::AllocateDefaultPins()
```

AST · строки 73–98

```
75 Вызывает Super::AllocateDefaultPins()
78 Объявляет — UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
79 Объявляет — UEdGraphPin* TransformPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, TransformStruct, FK2Node_SpawnActorFromClassHelper::SpawnTransformPinName);
82 Объявляет — UEnum* const CollisionMethodEnum = StaticEnum<ESpawnActorCollisionHandlingMethod>();
83 Объявляет — UEdGraphPin* const CollisionHandlingOverridePin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Byte, CollisionMethodEnum, FK2Node_SpawnActorFromClassHelper::CollisionHandlingOverridePinName);
84 Записывает в CollisionHandlingOverridePin->DefaultValue значение CollisionMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorCollisionHandlingMethod::Undefined))
87 Объявляет — UEnum* const ScaleMethodEnum = StaticEnum<ESpawnActorScaleMethod>();
88 Объявляет — UEdGraphPin* const ScaleMethodPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Byte, ScaleMethodEnum, FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName);
89 Записывает в ScaleMethodPin->DefaultValue значение ScaleMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorScaleMethod::SelectDefaultAtRuntime))
90 Записывает в ScaleMethodPin->bAdvancedView значение true
92 Объявляет — UEdGraphPin* OwnerPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, AActor::StaticClass(), FK2Node_SpawnActorFromClassHelper::OwnerPinName);
93 Записывает в OwnerPin->bAdvancedView значение true
94 Если (ENodeAdvancedPins::NoPins == AdvancedPinDisplay)
96   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
```

<a id="sym-1012171"></a>

## UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 100 · function

```
void UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 100–218

```
103 Перебор — for (UEdGraphPin* Pin : OldPins)
105   Если (Pin->PinName == FK2Node_SpawnActorFromClassHelper::NoCollisionFailPinName || Pin->PinName == FK2Node_SpawnActorFromClassHelper::SpawnEvenIfCollidingPinName)
107     Объявляет — bool bHadOldCollisionPin = true;
108     Если (Pin->LinkedTo.Num() == 0)
111       Объявляет — bool const bOldCollisionPinValue = (Pin->DefaultValue == FString(TEXT("true")));
113       Объявляет — UEdGraphPin* const CollisionHandlingOverridePin = GetCollisionHandlingOverridePin();
114       Если (CollisionHandlingOverridePin)
116         Объявляет — UEnum const* const MethodEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Engine.ESpawnActorCollisionHandlingMethod"), EFindObjectFlags::ExactClass);
117         Записывает в CollisionHandlingOverridePin->DefaultValue значение bOldCollisionPinValue ? MethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorCollisionHandlingMethod::AlwaysSpawn)) : MethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding))
123     Иначе
128       Объявляет — UEdGraphPin* const CollisionHandlingOverridePin = GetCollisionHandlingOverridePin();
129       Вызывает check(CollisionHandlingOverridePin)
131       Объявляет — UEnum* const MethodEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Engine.ESpawnActorCollisionHandlingMethod"), EFindObjectFlags::ExactClass);
133       Объявляет — FGraphNodeCreator<UK2Node_EnumLiteral> AlwaysSpawnLiteralCreator(*GetGraph());
134       Объявляет — UK2Node_EnumLiteral* const AlwaysSpawnLiteralNode = AlwaysSpawnLiteralCreator.CreateNode();
135       Записывает в AlwaysSpawnLiteralNode->Enum значение MethodEnum
136       Записывает в AlwaysSpawnLiteralNode->NodePosX значение NodePosX
137       Записывает в AlwaysSpawnLiteralNode->NodePosY значение NodePosY
138       Вызывает AlwaysSpawnLiteralCreator.Finalize()
140       Объявляет — FGraphNodeCreator<UK2Node_EnumLiteral> AdjustIfNecessaryLiteralCreator(*GetGraph());
141       Объявляет — UK2Node_EnumLiteral* const AdjustIfNecessaryLiteralNode = AdjustIfNecessaryLiteralCreator.CreateNode();
142       Записывает в AdjustIfNecessaryLiteralNode->Enum значение MethodEnum
143       Записывает в AdjustIfNecessaryLiteralNode->NodePosX значение NodePosX
144       Записывает в AdjustIfNecessaryLiteralNode->NodePosY значение NodePosY
145       Вызывает AdjustIfNecessaryLiteralCreator.Finalize()
147       Объявляет — FGraphNodeCreator<UK2Node_Select> SelectCreator(*GetGraph());
148       Объявляет — UK2Node_Select* const SelectNode = SelectCreator.CreateNode();
149       Записывает в SelectNode->NodePosX значение NodePosX
150       Записывает в SelectNode->NodePosY значение NodePosY
151       Вызывает SelectCreator.Finalize()
154       Объявляет — auto FindEnumInputPin = [](UK2Node_EnumLiteral const* Node) { for (UEdGraphPin* NodePin : Node->Pins) { if (NodePin->PinName == Node->GetEnumInputPinName()) { return NodePin; } } return (UEdGraphPin*)nullptr; };
166       Объявляет — UEdGraphPin* const AlwaysSpawnLiteralNodeInputPin = FindEnumInputPin(AlwaysSpawnLiteralNode);
167       Объявляет — UEdGraphPin* const AdjustIfNecessaryLiteralInputPin = FindEnumInputPin(AdjustIfNecessaryLiteralNode);
169       Объявляет — TArray<UEdGraphPin*> SelectOptionPins;
170       Вызывает SelectNode->GetOptionPins(SelectOptionPins)
171       Объявляет — UEdGraphPin* const SelectIndexPin = SelectNode->GetIndexPin();
173       Объявляет — auto FindResultPin = [](UK2Node const* Node) { for (UEdGraphPin* NodePin : Node->Pins) { if (EEdGraphPinDirection::EGPD_Output == NodePin->Direction) { return NodePin; } } return (UEdGraphPin*)nullptr; };
184       Объявляет — UEdGraphPin* const AlwaysSpawnLiteralNodeResultPin = FindResultPin(AlwaysSpawnLiteralNode);
185       Вызывает check(AlwaysSpawnLiteralNodeResultPin)
186       Объявляет — UEdGraphPin* const AdjustIfNecessaryLiteralResultPin = FindResultPin(AdjustIfNecessaryLiteralNode);
187       Вызывает check(AdjustIfNecessaryLiteralResultPin)
189       Объявляет — UEdGraphPin* const OldBoolPin = Pin->LinkedTo[0];
190       Вызывает check(OldBoolPin)
196       Записывает в AlwaysSpawnLiteralNodeInputPin->DefaultValue значение MethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorCollisionHandlingMethod::AlwaysSpawn))
197       Записывает в AdjustIfNecessaryLiteralInputPin->DefaultValue значение MethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding))
199       Вызывает OldBoolPin->BreakLinkTo(Pin)
200       Вызывает OldBoolPin->MakeLinkTo(SelectIndexPin)
202       Вызывает AlwaysSpawnLiteralNodeResultPin->MakeLinkTo(SelectOptionPins[0])
203       Вызывает AdjustIfNecessaryLiteralResultPin->MakeLinkTo(SelectOptionPins[1])
205       Объявляет — UEdGraphPin* const SelectOutputPin = SelectNode->GetReturnValuePin();
206       Вызывает check(SelectOutputPin)
207       Вызывает SelectOutputPin->MakeLinkTo(CollisionHandlingOverridePin)
210       Вызывает SelectNode->NotifyPinConnectionListChanged(SelectIndexPin)
211       Вызывает SelectNode->NotifyPinConnectionListChanged(SelectOptionPins[0])
212       Вызывает SelectNode->NotifyPinConnectionListChanged(SelectOptionPins[1])
213       Вызывает SelectNode->NotifyPinConnectionListChanged(SelectOutputPin)
```

<a id="sym-1012172"></a>

## UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin::__anon44ffe79a0102

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 155 · function

```
UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin::__anon44ffe79a0102(UK2Node_EnumLiteral const* Node)
```

Лямбда AST · строки 155–164

```
154 Захват лямбды — []
156 Перебор — for (UEdGraphPin* NodePin : Node->Pins)
158   Если (NodePin->PinName == Node->GetEnumInputPinName())
160     Возвращает NodePin
163 Возвращает (UEdGraphPin*)nullptr
```

<a id="sym-1012173"></a>

## UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin::__anon44ffe79a0202

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 174 · function

```
UK2Node_SpawnActorFromClass::MaybeUpdateCollisionPin::__anon44ffe79a0202(UK2Node const* Node)
```

Лямбда AST · строки 174–183

```
173 Захват лямбды — []
175 Перебор — for (UEdGraphPin* NodePin : Node->Pins)
177   Если (EEdGraphPinDirection::EGPD_Output == NodePin->Direction)
179     Возвращает NodePin
182 Возвращает (UEdGraphPin*)nullptr
```

<a id="sym-1012174"></a>

## UK2Node_SpawnActorFromClass::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 221 · function

```
void UK2Node_SpawnActorFromClass::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 221–226

```
223 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
225 Вызывает MaybeUpdateCollisionPin(OldPins)
```

<a id="sym-1012175"></a>

## UK2Node_SpawnActorFromClass::IsSpawnVarPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 228 · function

```
bool UK2Node_SpawnActorFromClass::IsSpawnVarPin(UEdGraphPin * Pin) const
```

AST · строки 228–245

```
230 Объявляет — UEdGraphPin* ParentPin = Pin->ParentPin;
231 Цикл с условием — while (ParentPin)
233   Если (ParentPin->PinName == FK2Node_SpawnActorFromClassHelper::SpawnTransformPinName)
235     Возвращает false
237   Записывает в ParentPin значение ParentPin->ParentPin
240 Возвращает ( Super::IsSpawnVarPin(Pin) && Pin->PinName != FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName && Pin->PinName != FK2Node_SpawnActorFromClassHelper::CollisionHandlingOverridePinName && Pin->PinName != FK2Node_SpawnActorFromClassHelper::SpawnTransformPinName && Pin->PinName != FK2Node_SpawnActorFromClassHelper::OwnerPinName )
```

<a id="sym-1012176"></a>

## UK2Node_SpawnActorFromClass::GetPinHoverText

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 247 · function

```
void UK2Node_SpawnActorFromClass::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 247–265

```
249 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
251 Если (UEdGraphPin* TransformPin = GetSpawnTransformPin())
253   Вызывает K2Schema->ConstructBasicPinTooltip(*TransformPin, LOCTEXT("TransformPinDescription", "The transform to spawn the Actor with"), TransformPin->PinToolTip)
255 Если (UEdGraphPin* CollisionHandlingOverridePin = GetCollisionHandlingOverridePin())
257   Вызывает K2Schema->ConstructBasicPinTooltip(*CollisionHandlingOverridePin, LOCTEXT("CollisionHandlingOverridePinDescription", "Specifies how to handle collisions at the spawn point. If undefined, uses actor class settings."), CollisionHandlingOverridePin->PinToolTip)
259 Если (UEdGraphPin* OwnerPin = GetOwnerPin())
261   Вызывает K2Schema->ConstructBasicPinTooltip(*OwnerPin, LOCTEXT("OwnerPinDescription", "Can be left empty; primarily used for replication (bNetUseOwnerRelevancy and bOnlyRelevantToOwner), or visibility (PrimitiveComponent's bOwnerNoSee/bOnlyOwnerSee)"), OwnerPin->PinToolTip)
264 Возвращает Super::GetPinHoverText(Pin, HoverTextOut)
```

<a id="sym-1012177"></a>

## UK2Node_SpawnActorFromClass::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 267 · function

```
FSlateIcon UK2Node_SpawnActorFromClass::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 267–271

```
269 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.SpawnActor_16x");
270 Возвращает Icon
```

<a id="sym-1012178"></a>

## UK2Node_SpawnActorFromClass::GetSpawnTransformPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 273 · function

```
UEdGraphPin * UK2Node_SpawnActorFromClass::GetSpawnTransformPin() const
```

AST · строки 273–278

```
275 Объявляет — UEdGraphPin* Pin = FindPinChecked(FK2Node_SpawnActorFromClassHelper::SpawnTransformPinName);
276 Вызывает check(Pin->Direction == EGPD_Input)
277 Возвращает Pin
```

<a id="sym-1012179"></a>

## UK2Node_SpawnActorFromClass::GetCollisionHandlingOverridePin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 280 · function

```
UEdGraphPin * UK2Node_SpawnActorFromClass::GetCollisionHandlingOverridePin() const
```

AST · строки 280–285

```
282 Объявляет — UEdGraphPin* const Pin = FindPinChecked(FK2Node_SpawnActorFromClassHelper::CollisionHandlingOverridePinName);
283 Вызывает check(Pin->Direction == EGPD_Input)
284 Возвращает Pin
```

<a id="sym-1012180"></a>

## UK2Node_SpawnActorFromClass::GetScaleMethodPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 287 · function

```
UEdGraphPin * UK2Node_SpawnActorFromClass::GetScaleMethodPin() const
```

AST · строки 287–292

```
289 Объявляет — UEdGraphPin* const Pin = FindPinChecked(FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName);
290 Вызывает check(Pin->Direction == EGPD_Input)
291 Возвращает Pin
```

<a id="sym-1012181"></a>

## UK2Node_SpawnActorFromClass::TryGetScaleMethodPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 294 · function

```
UEdGraphPin * UK2Node_SpawnActorFromClass::TryGetScaleMethodPin() const
```

Возвращает результат FindPin с аргументами FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает FindPin(FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName, EGPD_Input)
```

<a id="sym-1012182"></a>

## UK2Node_SpawnActorFromClass::GetOwnerPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 299 · function

```
UEdGraphPin * UK2Node_SpawnActorFromClass::GetOwnerPin() const
```

AST · строки 299–304

```
301 Объявляет — UEdGraphPin* Pin = FindPin(FK2Node_SpawnActorFromClassHelper::OwnerPinName);
302 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
303 Возвращает Pin
```

<a id="sym-1012183"></a>

## UK2Node_SpawnActorFromClass::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 306 · function

```
FText UK2Node_SpawnActorFromClass::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 306–347

```
308 Объявляет — FText NodeTitle = NSLOCTEXT("K2Node", "SpawnActor_BaseTitle", "Spawn Actor from Class");
309 Если (TitleType != ENodeTitleType::MenuTitle)
311   Если (UEdGraphPin* ClassPin = GetClassPin())
313     Если (ClassPin->LinkedTo.Num() > 0)
316       Записывает в NodeTitle значение NSLOCTEXT("K2Node", "SpawnActor_Title_Unknown", "SpawnActor")
318     Иначе
318       Если (ClassPin->DefaultObject == nullptr)
320         Записывает в NodeTitle значение NSLOCTEXT("K2Node", "SpawnActor_Title_NONE", "SpawnActor NONE")
322       Иначе
324         Если (CachedNodeTitle.IsOutOfDate(this))
326           Объявляет — FText ClassName;
327           Если (UClass* PickedClass = Cast<UClass>(ClassPin->DefaultObject))
329             Записывает в ClassName значение PickedClass->GetDisplayNameText()
332           Объявляет — FFormatNamedArguments Args;
333           Вызывает Args.Add(TEXT("ClassName"), ClassName)
336           Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SpawnActor_Title_Class", "SpawnActor {ClassName}"), Args), this)
338         Записывает в NodeTitle значение CachedNodeTitle
341   Иначе
343     Записывает в NodeTitle значение NSLOCTEXT("K2Node", "SpawnActor_Title_NONE", "SpawnActor NONE")
346 Возвращает NodeTitle
```

<a id="sym-1012184"></a>

## UK2Node_SpawnActorFromClass::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 349 · function

```
bool UK2Node_SpawnActorFromClass::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 349–356

```
351 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
352 Объявляет — const UClass* Class = Blueprint ? Blueprint->GeneratedClass.Get() : nullptr;
353 Возвращает Super::IsCompatibleWithGraph(TargetGraph) && ( !Blueprint || (FBlueprintEditorUtils::FindUserConstructionScript(Blueprint) != TargetGraph && Class && Class->GetDefaultObject()->ImplementsGetWorld()))
```

<a id="sym-1012185"></a>

## UK2Node_SpawnActorFromClass::PostPlacedNewNode

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 358 · function

```
void UK2Node_SpawnActorFromClass::PostPlacedNewNode()
```

AST · строки 358–363

```
360 Объявляет — UEdGraphPin* const ScaleMethodPin = GetScaleMethodPin();
361 Объявляет — const UEnum* const ScaleMethodEnum = StaticEnum<ESpawnActorScaleMethod>();
362 Записывает в ScaleMethodPin->DefaultValue значение ScaleMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorScaleMethod::MultiplyWithRoot))
```

<a id="sym-1012186"></a>

## UK2Node_SpawnActorFromClass::Serialize

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 365 · function

```
void UK2Node_SpawnActorFromClass::Serialize(FArchive & Ar)
```

AST · строки 365–369

```
367 Вызывает Super::Serialize(Ar)
368 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
```

<a id="sym-1012187"></a>

## UK2Node_SpawnActorFromClass::PostLoad

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 371 · function

```
void UK2Node_SpawnActorFromClass::PostLoad()
```

AST · строки 371–375

```
373 Вызывает FixupScaleMethodPin()
374 Вызывает Super::PostLoad()
```

<a id="sym-1012188"></a>

## UK2Node_SpawnActorFromClass::FixupScaleMethodPin

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 377 · function

```
void UK2Node_SpawnActorFromClass::FixupScaleMethodPin()
```

AST с фрагментами · строки 377–427

```
380 Объявляет — const UPackage* Package = GetPackage();
381 Если (Package && Package->HasAnyPackageFlags(PKG_ForDiffing))
383   Завершает вызов без значения
388 Если (IsRunningCookCommandlet())
390   Завершает вызов без значения
393 Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::SpawnActorFromClassTransformScaleMethod)
395   Если (UEdGraphPin* const ScaleMethodPin = TryGetScaleMethodPin())
397     Объявляет — const UEdGraphPin* const ClassPin = FindPin(TEXT( "Class" ));
398     Объявляет — const UEnum* const ScaleMethodEnum = StaticEnum<ESpawnActorScaleMethod>();
399     Если (const UClass* Class = Cast<UClass>(ClassPin->DefaultObject))
401       Если (const AActor* ActorCDO = Cast<AActor>(Class->GetDefaultObject(false)))
403         Если (const USceneComponent* Root = ActorCDO->GetRootComponent())
405           Записывает в ScaleMethodPin->DefaultValue значение ScaleMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorScaleMethod::MultiplyWithRoot))
407         Иначе
409           Записывает в ScaleMethodPin->DefaultValue значение ScaleMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorScaleMethod::OverrideRootScale))
413     Иначе
416       Записывает в ScaleMethodPin->DefaultValue значение ScaleMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorScaleMethod::SelectDefaultAtRuntime))
419   Иначе
421     Вызывает UE_LOGF(LogBlueprint, Warning, "Blueprint Node '%ls' is missing '%ls' pin. Proceeding as if it's default is SelectDefaultAtRuntime", *GetNodeTitle(ENodeTitleType::FullTitle).ToString(), *FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName.ToString() )
```

<a id="sym-1012189"></a>

## UK2Node_SpawnActorFromClass::GetNodeAttributes

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 429 · function

```
void UK2Node_SpawnActorFromClass::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

AST · строки 429–437

```
431 Объявляет — UClass* ClassToSpawn = GetClassToSpawn();
432 Объявляет — const FString ClassToSpawnStr = ClassToSpawn ? ClassToSpawn->GetName() : TEXT( "InvalidClass" );
433 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Type" ), TEXT( "SpawnActorFromClass" ) ))
434 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Class" ), GetClass()->GetName() ))
435 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Name" ), GetName() ))
436 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "ActorClass" ), ClassToSpawnStr ))
```

<a id="sym-1012190"></a>

## UK2Node_SpawnActorFromClass::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 439 · function

```
FNodeHandlingFunctor * UK2Node_SpawnActorFromClass::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 439–442

```
441 Возвращает new FNodeHandlingFunctor(CompilerContext)
```

<a id="sym-1012191"></a>

## UK2Node_SpawnActorFromClass::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_SpawnActorFromClass.cpp, строка 444 · function

```
void UK2Node_SpawnActorFromClass::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 444–587

```
446 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
449 Вызывает FixupScaleMethodPin()
451 Объявляет — static const FName BeginSpawningBlueprintFuncName = GET_FUNCTION_NAME_CHECKED(UGameplayStatics, BeginDeferredActorSpawnFromClass);
452 Объявляет — static const FName ActorClassParamName(TEXT("ActorClass"));
453 Объявляет — static const FName WorldContextParamName(TEXT("WorldContextObject"));
455 Объявляет — static const FName FinishSpawningFuncName = GET_FUNCTION_NAME_CHECKED(UGameplayStatics, FinishSpawningActor);
456 Объявляет — static const FName ActorParamName(TEXT("Actor"));
457 Объявляет — static const FName TransformParamName(TEXT("SpawnTransform"));
458 Объявляет — static const FName CollisionHandlingOverrideParamName(TEXT("CollisionHandlingOverride"));
459 Объявляет — static const FName OwnerParamName(TEXT("Owner"));
461 Объявляет — static const FName ObjectParamName(TEXT("Object"));
462 Объявляет — static const FName ValueParamName(TEXT("Value"));
463 Объявляет — static const FName PropertyNameParamName(TEXT("PropertyName"));
465 Объявляет — UK2Node_SpawnActorFromClass* SpawnNode = this;
466 Объявляет — UEdGraphPin* SpawnNodeExec = SpawnNode->GetExecPin();
467 Объявляет — UEdGraphPin* SpawnNodeTransform = SpawnNode->GetSpawnTransformPin();
468 Объявляет — UEdGraphPin* SpawnNodeCollisionHandlingOverride = GetCollisionHandlingOverridePin();
469 Объявляет — UEdGraphPin* SpawnNodeScaleMethod = TryGetScaleMethodPin();
470 Объявляет — UEdGraphPin* SpawnWorldContextPin = SpawnNode->GetWorldContextPin();
471 Объявляет — UEdGraphPin* SpawnClassPin = SpawnNode->GetClassPin();
472 Объявляет — UEdGraphPin* SpawnNodeOwnerPin = SpawnNode->GetOwnerPin();
473 Объявляет — UEdGraphPin* SpawnNodeThen = SpawnNode->GetThenPin();
474 Объявляет — UEdGraphPin* SpawnNodeResult = SpawnNode->GetResultPin();
477 Объявляет — UClass* ClassToSpawn = GetClassToSpawn();
479 Объявляет — UClass* SpawnClass = (SpawnClassPin != NULL) ? Cast<UClass>(SpawnClassPin->DefaultObject) : NULL;
480 Если ( !SpawnClassPin || ((0 == SpawnClassPin->LinkedTo.Num()) && (NULL == SpawnClass)))
482   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SpawnActorNodeMissingClass_Error", "Spawn node @@ must have a @@ specified.").ToString(), SpawnNode, SpawnClassPin)
484   Вызывает SpawnNode->BreakAllNodeLinks()
485   Завершает вызов без значения
490 Объявляет — UK2Node_CallFunction* CallBeginSpawnNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(SpawnNode, SourceGraph);
491 Вызывает CallBeginSpawnNode->FunctionReference.SetExternalMember(BeginSpawningBlueprintFuncName, UGameplayStatics::StaticClass())
492 Вызывает CallBeginSpawnNode->AllocateDefaultPins()
494 Объявляет — UEdGraphPin* CallBeginExec = CallBeginSpawnNode->GetExecPin();
495 Объявляет — UEdGraphPin* CallBeginWorldContextPin = CallBeginSpawnNode->FindPinChecked(WorldContextParamName);
496 Объявляет — UEdGraphPin* CallBeginActorClassPin = CallBeginSpawnNode->FindPinChecked(ActorClassParamName);
497 Объявляет — UEdGraphPin* CallBeginTransform = CallBeginSpawnNode->FindPinChecked(TransformParamName);
498 Объявляет — UEdGraphPin* CallBeginScaleMethod = CallBeginSpawnNode->FindPinChecked(FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName);
499 Объявляет — UEdGraphPin* CallBeginCollisionHandlingOverride = CallBeginSpawnNode->FindPinChecked(CollisionHandlingOverrideParamName);
501 Объявляет — UEdGraphPin* CallBeginOwnerPin = CallBeginSpawnNode->FindPinChecked(FK2Node_SpawnActorFromClassHelper::OwnerPinName);
502 Объявляет — UEdGraphPin* CallBeginResult = CallBeginSpawnNode->GetReturnValuePin();
505 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeExec, *CallBeginExec)
507 Если (SpawnClassPin->LinkedTo.Num() > 0)
510   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnClassPin, *CallBeginActorClassPin)
512 Иначе
515   Записывает в CallBeginActorClassPin->DefaultObject значение SpawnClass
519 Если (SpawnWorldContextPin)
521   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnWorldContextPin, *CallBeginWorldContextPin)
524 Если (SpawnNodeOwnerPin != nullptr)
526   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeOwnerPin, *CallBeginOwnerPin)
530 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeTransform, *CallBeginTransform)
533 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeCollisionHandlingOverride, *CallBeginCollisionHandlingOverride)
536 Если (SpawnNodeScaleMethod)
538   Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeScaleMethod, *CallBeginScaleMethod)
540 Иначе
543   Объявляет — const UEnum* const ScaleMethodEnum = StaticEnum<ESpawnActorScaleMethod>();
544   Записывает в CallBeginScaleMethod->DefaultValue значение ScaleMethodEnum->GetNameStringByValue(static_cast<int>(ESpawnActorScaleMethod::SelectDefaultAtRuntime))
549 Объявляет — UK2Node_CallFunction* CallFinishSpawnNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(SpawnNode, SourceGraph);
550 Вызывает CallFinishSpawnNode->FunctionReference.SetExternalMember(FinishSpawningFuncName, UGameplayStatics::StaticClass())
551 Вызывает CallFinishSpawnNode->AllocateDefaultPins()
553 Объявляет — UEdGraphPin* CallFinishExec = CallFinishSpawnNode->GetExecPin();
554 Объявляет — UEdGraphPin* CallFinishThen = CallFinishSpawnNode->GetThenPin();
555 Объявляет — UEdGraphPin* CallFinishActor = CallFinishSpawnNode->FindPinChecked(ActorParamName);
556 Объявляет — UEdGraphPin* CallFinishTransform = CallFinishSpawnNode->FindPinChecked(TransformParamName);
557 Объявляет — UEdGraphPin* CallFinishScaleMethod = CallFinishSpawnNode->FindPinChecked(FK2Node_SpawnActorFromClassHelper::TransformScaleMethodPinName);
558 Объявляет — UEdGraphPin* CallFinishResult = CallFinishSpawnNode->GetReturnValuePin();
561 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeThen, *CallFinishThen)
564 Вызывает CompilerContext.CopyPinLinksToIntermediate(*CallBeginTransform, *CallFinishTransform)
567 Вызывает CompilerContext.CopyPinLinksToIntermediate(*CallBeginScaleMethod, *CallFinishScaleMethod)
570 Вызывает CallBeginResult->MakeLinkTo(CallFinishActor)
573 Записывает в CallFinishResult->PinType значение SpawnNodeResult->PinType
574 Вызывает CompilerContext.MovePinLinksToIntermediate(*SpawnNodeResult, *CallFinishResult)
580 Объявляет — UEdGraphPin* LastThen = FKismetCompilerUtilities::GenerateAssignmentNodes(CompilerContext, SourceGraph, CallBeginSpawnNode, SpawnNode, CallBeginResult, ClassToSpawn, CallBeginActorClassPin);
583 Вызывает LastThen->MakeLinkTo(CallFinishExec)
586 Вызывает SpawnNode->BreakAllNodeLinks()
```

<a id="sym-1012192"></a>

## UK2Node_StructMemberGet::UK2Node_StructMemberGet

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 25 · function

```
UK2Node_StructMemberGet::UK2Node_StructMemberGet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1012193"></a>

## UK2Node_StructMemberGet::PreEditChange

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 30 · function

```
void UK2Node_StructMemberGet::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 30–38

```
32 Вызывает Super::PreEditChange(PropertyThatWillChange)
34 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))
36   Вызывает FOptionalPinManager::CacheShownPins(ShowPinForProperties, OldShownPins)
```

<a id="sym-1012194"></a>

## UK2Node_StructMemberGet::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 40 · function

```
void UK2Node_StructMemberGet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 40–51

```
42 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
44 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))
46   Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
47   Вызывает GetSchema()->ReconstructNode(*this)
50 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1012195"></a>

## UK2Node_StructMemberGet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 53 · function

```
void UK2Node_StructMemberGet::AllocateDefaultPins()
```

AST · строки 53–63

```
59 Объявляет — FStructOperationOptionalPinManager OptionalPinManager;
60 Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, StructType)
61 Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, StructType, EGPD_Output, this)
```

<a id="sym-1012196"></a>

## UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 65 · function

```
void UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet(FName MemberName)
```

AST · строки 65–95

```
70 Операция — struct FSingleVariablePinManager : public FOptionalPinManager { FName MatchName; FSingleVariablePinManager(FName InMatchName) : MatchName(InMatchName) { } // FOptionalPinsUpdater interface virtual void GetRecordDefaults(FProperty* TestProperty, FOptionalPinFromProperty& Record) const override { Record.bCanToggleVisibility = false; Record.bShowPin = TestProperty->GetFName() == MatchName; } // End of FOptionalPinsUpdater interface }
91 Объявляет — FSingleVariablePinManager PinManager(MemberName);
92 Вызывает PinManager.RebuildPropertyList(ShowPinForProperties, StructType)
93 Вызывает PinManager.CreateVisiblePins(ShowPinForProperties, StructType, EGPD_Output, this)
```

<a id="sym-1012197"></a>

## UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet::FSingleVariablePinManager::FSingleVariablePinManager

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 74 · function

```
UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet::FSingleVariablePinManager::FSingleVariablePinManager(FName InMatchName)
```

AST · строки 74–77

```
75 Инициализирует — : MatchName(InMatchName)
76 Пустое тело функции.
```

<a id="sym-1012198"></a>

## UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet::FSingleVariablePinManager::GetRecordDefaults

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 80 · function

```
void UK2Node_StructMemberGet::AllocatePinsForSingleMemberGet::FSingleVariablePinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 80–84

```
82 Записывает в Record.bCanToggleVisibility значение false
83 Записывает в Record.bShowPin значение TestProperty->GetFName() == MatchName
```

<a id="sym-1012199"></a>

## UK2Node_StructMemberGet::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 97 · function

```
FText UK2Node_StructMemberGet::GetTooltipText() const
```

AST · строки 97–107

```
99 Если (CachedTooltip.IsOutOfDate(this))
101   Объявляет — FFormatNamedArguments Args;
102   Вызывает Args.Add(TEXT("VariableName"), FText::FromString(GetVarNameString()))
104   Вызывает CachedTooltip.SetCachedText(FText::Format(LOCTEXT("K2Node_StructMemberGet_Tooltip", "Get member variables of {VariableName}"), Args), this)
106 Возвращает CachedTooltip
```

<a id="sym-1012200"></a>

## UK2Node_StructMemberGet::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 109 · function

```
FText UK2Node_StructMemberGet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 109–119

```
111 Если (CachedNodeTitle.IsOutOfDate(this))
113   Объявляет — FFormatNamedArguments Args;
114   Вызывает Args.Add(TEXT("VariableName"), FText::FromString(GetVarNameString()))
116   Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("GetMembersInVariable", "Get members in {VariableName}"), Args), this)
118 Возвращает CachedNodeTitle
```

<a id="sym-1012201"></a>

## UK2Node_StructMemberGet::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberGet.cpp, строка 121 · function

```
FNodeHandlingFunctor * UK2Node_StructMemberGet::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 121–124

```
123 Возвращает new FKCHandler_StructMemberVariableGet(CompilerContext)
```

<a id="sym-1012202"></a>

## UK2Node_StructMemberSet::UK2Node_StructMemberSet

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 28 · function

```
UK2Node_StructMemberSet::UK2Node_StructMemberSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-1012203"></a>

## UK2Node_StructMemberSet::PreEditChange

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 33 · function

```
void UK2Node_StructMemberSet::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 33–41

```
35 Вызывает Super::PreEditChange(PropertyThatWillChange)
37 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))
39   Вызывает FOptionalPinManager::CacheShownPins(ShowPinForProperties, OldShownPins)
```

<a id="sym-1012204"></a>

## UK2Node_StructMemberSet::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 43 · function

```
void UK2Node_StructMemberSet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 43–54

```
45 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
47 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))
49   Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
50   Вызывает GetSchema()->ReconstructNode(*this)
53 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1012205"></a>

## UK2Node_StructMemberSet::AllocateExecPins

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 56 · function

```
void UK2Node_StructMemberSet::AllocateExecPins()
```

AST · строки 56–60

```
58 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
59 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
```

<a id="sym-1012206"></a>

## UK2Node_StructMemberSet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 62 · function

```
void UK2Node_StructMemberSet::AllocateDefaultPins()
```

AST · строки 62–73

```
65 Вызывает AllocateExecPins()
69 Объявляет — FStructOperationOptionalPinManager OptionalPinManager;
70 Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, StructType)
71 Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, StructType, EGPD_Input, this)
```

<a id="sym-1012207"></a>

## UK2Node_StructMemberSet::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 75 · function

```
FText UK2Node_StructMemberSet::GetTooltipText() const
```

AST · строки 75–85

```
77 Если (CachedTooltip.IsOutOfDate(this))
79   Объявляет — FFormatNamedArguments Args;
80   Вызывает Args.Add(TEXT("VariableName"), FText::FromName(VariableReference.GetMemberName()))
82   Вызывает CachedTooltip.SetCachedText(FText::Format(LOCTEXT("K2Node_StructMemberSet_Tooltip", "Set member variables of {VariableName}"), Args), this)
84 Возвращает CachedTooltip
```

<a id="sym-1012208"></a>

## UK2Node_StructMemberSet::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 87 · function

```
FText UK2Node_StructMemberSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 87–97

```
89 Если (CachedNodeTitle.IsOutOfDate(this))
91   Объявляет — FFormatNamedArguments Args;
92   Вызывает Args.Add(TEXT("VariableName"), FText::FromName(VariableReference.GetMemberName()))
94   Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("SetMembersInVariable", "Set members in {VariableName}"), Args), this)
96 Возвращает CachedNodeTitle
```

<a id="sym-1012209"></a>

## UK2Node_StructMemberSet::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 99 · function

```
UK2Node::ERedirectType UK2Node_StructMemberSet::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

Возвращает результат UK2Node::DoPinsMatchForReconstruction с аргументами NewPin, NewPinIndex, OldPin, OldPinIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает UK2Node::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex)
```

<a id="sym-1012210"></a>

## UK2Node_StructMemberSet::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 104 · function

```
FNodeHandlingFunctor * UK2Node_StructMemberSet::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 104–107

```
106 Возвращает new FKCHandler_StructMemberVariableSet(CompilerContext)
```

<a id="sym-1012211"></a>

## UK2Node_StructMemberSet::GetOverrideConditionForProperty

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 109 · function

```
FBoolProperty * UK2Node_StructMemberSet::GetOverrideConditionForProperty(const FProperty * InProperty) const
```

AST · строки 109–127

```
111 Объявляет — bool bNegate = false;
112 Если (FBoolProperty* OverrideProperty = PropertyCustomizationHelpers::GetEditConditionProperty(InProperty, bNegate))
115   Объявляет — const bool bIsOverrideExposedForInput = ShowPinForProperties.ContainsByPredicate([OverrideProperty](const FOptionalPinFromProperty& PropertyEntry) { return PropertyEntry.PropertyName == OverrideProperty->GetFName(); });
120   Если (!bIsOverrideExposedForInput)
122     Возвращает OverrideProperty
126 Возвращает nullptr
```

<a id="sym-1012212"></a>

## UK2Node_StructMemberSet::GetOverrideConditionForProperty::__anonec4308370102

Source/Editor/BlueprintGraph/Private/K2Node_StructMemberSet.cpp, строка 116 · function

```
UK2Node_StructMemberSet::GetOverrideConditionForProperty::__anonec4308370102(const FOptionalPinFromProperty& PropertyEntry)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [OverrideProperty]
117 Возвращает PropertyEntry.PropertyName == OverrideProperty->GetFName()
```

<a id="sym-1012213"></a>

## UK2Node_StructOperation::UK2Node_StructOperation

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 32 · function

```
UK2Node_StructOperation::UK2Node_StructOperation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–35

```
33 Инициализирует — : Super(ObjectInitializer)
34 Пустое тело функции.
```

<a id="sym-1012214"></a>

## UK2Node_StructOperation::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 37 · function

```
void UK2Node_StructOperation::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

Передаёт управление UK2Node::ValidateNodeDuringCompilation с аргументами MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 37–41

```
40 Вызывает UK2Node::ValidateNodeDuringCompilation(MessageLog)
```

<a id="sym-1012215"></a>

## UK2Node_StructOperation::HasExternalDependencies

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 43 · function

```
bool UK2Node_StructOperation::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

AST · строки 43–53

```
45 Объявляет — const bool bResult = nullptr != StructType;
46 Если (bResult && OptionalOutput)
48   Вызывает OptionalOutput->AddUnique(StructType)
51 Объявляет — const bool bSuperResult = Super::HasExternalDependencies(OptionalOutput);
52 Возвращает bSuperResult || bResult
```

<a id="sym-1012216"></a>

## UK2Node_StructOperation::FStructOperationOptionalPinManager::CustomizePinData

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 55 · function

```
void UK2Node_StructOperation::FStructOperationOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

Границы Ctags · строки 55–72

```
57 Вызывает FOptionalPinManager::CustomizePinData(Pin, SourcePropertyName, ArrayIndex, Property)
59 Если (Pin && Property)
61   Объявляет — const UUserDefinedStruct* UDStructure = Cast<const UUserDefinedStruct>(Property->GetOwnerStruct());
62   Если (UDStructure && UDStructure->EditorData)
64     Объявляет — const FStructVariableDescription* VarDesc = FStructureEditorUtils::GetVarDesc(UDStructure).FindByPredicate( FStructureEditorUtils::FFindByNameHelper<FStructVariableDescription>(Property->GetFName()));
66     Если (VarDesc)
68       Записывает в Pin->PersistentGuid значение VarDesc->VarGuid
```

<a id="sym-1012217"></a>

## UK2Node_StructOperation::DoRenamedPinsMatch

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 74 · function

```
bool UK2Node_StructOperation::DoRenamedPinsMatch(const UEdGraphPin * NewPin,const UEdGraphPin * OldPin,bool bStructInVariablesOut) const
```

AST · строки 74–107

```
76 Если (NewPin && OldPin && (OldPin->Direction == NewPin->Direction))
78   Объявляет — const EEdGraphPinDirection StructDirection = bStructInVariablesOut ? EGPD_Input : EGPD_Output;
79   Объявляет — const EEdGraphPinDirection VariablesDirection = bStructInVariablesOut ? EGPD_Output : EGPD_Input;
80   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
81   Объявляет — const bool bCompatible = K2Schema && K2Schema->ArePinTypesCompatible(NewPin->PinType, OldPin->PinType);
83   Если (!bCompatible)
85     Возвращает false
87   Иначе
87     Если (StructDirection == OldPin->Direction)
90       Возвращает true
92     Иначе
92       Если (VariablesDirection == OldPin->Direction)
95         Если ((NewPin->PersistentGuid == OldPin->PersistentGuid) && OldPin->PersistentGuid.IsValid())
97           Возвращает true
100         Если (DoesRenamedVariableMatch(OldPin->PinName, NewPin->PinName, StructType))
102           Возвращает true
106 Возвращает false
```

<a id="sym-1012218"></a>

## UK2Node_StructOperation::SetupMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 109 · function

```
void UK2Node_StructOperation::SetupMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FMakeStructSpawnerAllowedDelegate & AllowedDelegate,EEdGraphPinDirection PinDirectionToPromote) const
```

AST · строки 109–149

```
111 Операция — struct GetMenuActions_Utils { static void SetNodeStruct(UEdGraphNode* NewNode, FFieldVariant /*StructField*/, TWeakObjectPtr<UScriptStruct> NonConstStructPtr) { UK2Node_StructOperation* StructNode = CastChecked<UK2Node_StructOperation>(NewNode); StructNode->StructType = NonConstStructPtr.Get(); } static void OverrideCategory(FBlueprintActionContext const& Context, IBlueprintNodeBinder::FBindingSet const& /*Bindings*/, FBlueprintActionUiSpec* UiSpecOut, TWeakObjectPtr<UScriptStruct> StructPtr, EEdGraphPinDirection PinDirectionToPromote) { for (UEdGraphPin* Pin : Context.Pins) { UScriptStruct* PinStruct = Cast<UScriptStruct>(Pin->PinType.PinSubCategoryObject.Get()); if ((PinStruct != nullptr) && (StructPtr.Get() == PinStruct) && (Pin->Direction == PinDirectionToPromote)) { UiSpecOut->Category = NSLOCTEXT("BlueprintFunctionNodeSpawner", "EmptyFunctionCategory", "|"); break; } } } }
133 Объявляет — UClass* NodeClass = GetClass();
134 Вызывает ActionRegistrar.RegisterStructActions(FBlueprintActionDatabaseRegistrar::FMakeStructSpawnerDelegate::CreateLambda([NodeClass, AllowedDelegate, PinDirectionToPromote](const UScriptStruct* Struct)->UBlueprintNodeSpawner* { UBlueprintFieldNodeSpawner* NodeSpawner = nullptr; if (AllowedDelegate.Execute(Struct, false)) { NodeSpawner = UBlueprintFieldNodeSpawner::Create(NodeClass, const_cast<UScriptStruct*>(Struct)); check(NodeSpawner != nullptr); TWeakObjectPtr<UScriptStruct> NonConstStructPtr = MakeWeakObjectPtr(const_cast<UScriptStruct*>(Struct)); NodeSpawner->SetNodeFieldDelegate = UBlueprintFieldNodeSpawner::FSetNodeFieldDelegate::CreateStatic(GetMenuActions_Utils::SetNodeStruct, NonConstStructPtr); NodeSpawner->DynamicUiSignatureGetter = UBlueprintFieldNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(GetMenuActions_Utils::OverrideCategory, NonConstStructPtr, PinDirectionToPromote); } return NodeSpawner; }))
```

<a id="sym-1012219"></a>

## UK2Node_StructOperation::SetupMenuActions::GetMenuActions_Utils::SetNodeStruct

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 113 · function

```
void UK2Node_StructOperation::SetupMenuActions::GetMenuActions_Utils::SetNodeStruct(UEdGraphNode * NewNode,FFieldVariant,TWeakObjectPtr<UScriptStruct> NonConstStructPtr)
```

AST · строки 113–117

```
115 Объявляет — UK2Node_StructOperation* StructNode = CastChecked<UK2Node_StructOperation>(NewNode);
116 Записывает в StructNode->StructType значение NonConstStructPtr.Get()
```

<a id="sym-1012220"></a>

## UK2Node_StructOperation::SetupMenuActions::GetMenuActions_Utils::OverrideCategory

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 119 · function

```
void UK2Node_StructOperation::SetupMenuActions::GetMenuActions_Utils::OverrideCategory(FBlueprintActionContext const & Context,IBlueprintNodeBinder::FBindingSet const &,FBlueprintActionUiSpec * UiSpecOut,TWeakObjectPtr<UScriptStruct> StructPtr,EEdGraphPinDirection PinDirectionToPromote)
```

AST · строки 119–130

```
121 Перебор — for (UEdGraphPin* Pin : Context.Pins)
123   Объявляет — UScriptStruct* PinStruct = Cast<UScriptStruct>(Pin->PinType.PinSubCategoryObject.Get());
124   Если ((PinStruct != nullptr) && (StructPtr.Get() == PinStruct) && (Pin->Direction == PinDirectionToPromote))
126     Записывает в UiSpecOut->Category значение NSLOCTEXT("BlueprintFunctionNodeSpawner", "EmptyFunctionCategory", "|")
127     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1012221"></a>

## UK2Node_StructOperation::SetupMenuActions::__anon7633a8040102

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 135 · function

```
UBlueprintNodeSpawner * UK2Node_StructOperation::SetupMenuActions::__anon7633a8040102(const UScriptStruct* Struct)
```

Лямбда AST · строки 135–148

```
134 Захват лямбды — [NodeClass, AllowedDelegate, PinDirectionToPromote]
136 Объявляет — UBlueprintFieldNodeSpawner* NodeSpawner = nullptr;
138 Если (AllowedDelegate.Execute(Struct, false))
140   Записывает в NodeSpawner значение UBlueprintFieldNodeSpawner::Create(NodeClass, const_cast<UScriptStruct*>(Struct))
141   Вызывает check(NodeSpawner != nullptr)
142   Объявляет — TWeakObjectPtr<UScriptStruct> NonConstStructPtr = MakeWeakObjectPtr(const_cast<UScriptStruct*>(Struct));
143   Записывает в NodeSpawner->SetNodeFieldDelegate значение UBlueprintFieldNodeSpawner::FSetNodeFieldDelegate::CreateStatic(GetMenuActions_Utils::SetNodeStruct, NonConstStructPtr)
144   Записывает в NodeSpawner->DynamicUiSignatureGetter значение UBlueprintFieldNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(GetMenuActions_Utils::OverrideCategory, NonConstStructPtr, PinDirectionToPromote)
147 Возвращает NodeSpawner
```

<a id="sym-1012222"></a>

## UK2Node_StructOperation::GetPinMetaData

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 151 · function

```
FString UK2Node_StructOperation::GetPinMetaData(FName InPinName,FName InKey)
```

AST · строки 151–162

```
153 Цикл — for (TFieldIterator<FProperty> It(StructType); It; ++It)
155   Объявляет — const FProperty* Property = *It;
156   Если (Property && Property->GetFName() == InPinName)
158     Возвращает Property->GetMetaData(InKey)
161 Возвращает Super::GetPinMetaData(InPinName, InKey)
```

<a id="sym-1012223"></a>

## UK2Node_StructOperation::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 164 · function

```
FString UK2Node_StructOperation::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

Возвращает результат UEdGraphNode::GetFindReferenceSearchString_Impl с аргументами InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает UEdGraphNode::GetFindReferenceSearchString_Impl(InFlags)
```

<a id="sym-1012224"></a>

## UK2Node_StructOperation::IsActionFilteredOut

Source/Editor/BlueprintGraph/Private/K2Node_StructOperation.cpp, строка 169 · function

```
bool UK2Node_StructOperation::IsActionFilteredOut(const FBlueprintActionFilter & Filter)
```

AST · строки 169–196

```
171 Объявляет — bool bIsFiltered = false;
172 Если (StructType)
174   Если (StructType->GetBoolMetaData(FBlueprintMetadata::MD_BlueprintInternalUseOnly))
176     Записывает в bIsFiltered значение true
178   Иначе
178     Если (StructType->GetBoolMetaDataHierarchical(FBlueprintMetadata::MD_BlueprintInternalUseOnlyHierarchical))
180       Записывает в bIsFiltered значение true
182     Иначе
182       Если (!StructType->GetBoolMetaData(FBlueprintMetadata::MD_AllowableBlueprintVariableType))
184         Записывает в bIsFiltered значение true
185         Перебор — for (UEdGraphPin* ContextPin : Filter.Context.Pins)
187           Если (ContextPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && ContextPin->PinType.PinSubCategoryObject == StructType)
189             Записывает в bIsFiltered значение false
190             Выходит из ближайшего цикла или switch — break;
195 Возвращает bIsFiltered
```

<a id="sym-1012225"></a>

## FKCHandler_Switch::FKCHandler_Switch

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 52 · function

```
FKCHandler_Switch::FKCHandler_Switch(FKismetCompilerContext & InCompilerContext)
```

AST · строки 52–55

```
53 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
54 Пустое тело функции.
```

<a id="sym-1012226"></a>

## FKCHandler_Switch::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 57 · function

```
void FKCHandler_Switch::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 57–70

```
59 Объявляет — UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(Node);
61 Вызывает FNodeHandlingFunctor::RegisterNets(Context, Node)
65 Объявляет — FBPTerminal* BoolTerm = Context.CreateLocalTerminal();
66 Записывает в BoolTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Boolean
67 Записывает в BoolTerm->Source значение Node
68 Записывает в BoolTerm->Name значение Context.NetNameMap->MakeValidName(Node, TEXT("CmpSuccess"))
69 Вызывает BoolTermMap.Add(Node, BoolTerm)
```

<a id="sym-1012227"></a>

## FKCHandler_Switch::Compile

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 72 · function

```
void FKCHandler_Switch::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 72–159

```
74 Объявляет — UK2Node_Switch* SwitchNode = CastChecked<UK2Node_Switch>(Node);
76 Объявляет — FEdGraphPinType ExpectedExecPinType;
77 Записывает в ExpectedExecPinType.PinCategory значение UEdGraphSchema_K2::PC_Exec
80 Объявляет — UEdGraphPin* ExecTriggeringPin = Context.FindRequiredPinByName(SwitchNode, UEdGraphSchema_K2::PN_Execute, EGPD_Input);
81 Если ((ExecTriggeringPin == NULL) || !Context.ValidatePinType(ExecTriggeringPin, ExpectedExecPinType))
83   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidExecutionPinForSwitch_Error", "@@ must have a valid execution pin @@").ToString(), SwitchNode, ExecTriggeringPin)
84   Завершает вызов без значения
88 Объявляет — UEdGraphPin* SelectionPin = SwitchNode->GetSelectionPin();
89 Если ((SelectionPin == NULL) || !Context.ValidatePinType(SelectionPin, SwitchNode->GetPinType()))
91   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidSelectionPinForSwitch_Error", "@@ must have a valid execution pin @@").ToString(), SwitchNode, SelectionPin)
92   Завершает вызов без значения
96 Объявляет — FBPTerminal* BoolTerm = BoolTermMap.FindRef(SwitchNode);
99 Объявляет — UEdGraphPin* SwitchSelectionNet = FEdGraphUtilities::GetNetFromPin(SelectionPin);
100 Объявляет — FBPTerminal* SwitchSelectionTerm = Context.NetMap.FindRef(SwitchSelectionNet);
102 Если ((BoolTerm != NULL) && (SwitchSelectionTerm != NULL))
104   Объявляет — UEdGraphPin* FuncPin = SwitchNode->GetFunctionPin();
105   Объявляет — FBPTerminal* FuncContext = Context.NetMap.FindRef(FuncPin);
106   Объявляет — UEdGraphPin* DefaultPin = SwitchNode->GetDefaultPin();
110   Объявляет — const bool bCanSkipUnlinkedCase = (DefaultPin == nullptr || DefaultPin->LinkedTo.Num() == 0);
113   Объявляет — UClass* FuncClass = Cast<UClass>(FuncPin->PinType.PinSubCategoryObject.Get());
114   Объявляет — UFunction* FunctionPtr = FindUField<UFunction>(FuncClass, FuncPin->PinName);
115   Вызывает check(FunctionPtr)
118   Цикл — for (auto PinIt = SwitchNode->Pins.CreateIterator(); PinIt; ++PinIt)
120     Объявляет — UEdGraphPin* Pin = *PinIt;
122     Если ((Pin->Direction == EGPD_Output) && (Pin != DefaultPin) && (!bCanSkipUnlinkedCase || Pin->LinkedTo.Num() > 0))
125       Объявляет — FBPTerminal* CaseValueTerm = new FBPTerminal();
126       Вызывает Context.Literals.Add(CaseValueTerm)
127       Записывает в CaseValueTerm->Name значение SwitchNode->GetExportTextForPin(Pin)
128       Записывает в CaseValueTerm->Type значение SwitchNode->GetInnerCaseType()
129       Записывает в CaseValueTerm->SourcePin значение Pin
130       Записывает в CaseValueTerm->bIsLiteral значение true
133       Объявляет — FBlueprintCompiledStatement& Statement = Context.AppendStatementForNode(SwitchNode);
134       Записывает в Statement.Type значение KCST_CallFunction
135       Записывает в Statement.FunctionToCall значение FunctionPtr
136       Записывает в Statement.FunctionContext значение FuncContext
137       Записывает в Statement.bIsParentContext значение false
139       Записывает в Statement.LHS значение BoolTerm
140       Вызывает Statement.RHS.Add(SwitchSelectionTerm)
141       Вызывает Statement.RHS.Add(CaseValueTerm)
144       Объявляет — FBlueprintCompiledStatement& IfFailTest_SucceedAtBeingEqualGoto = Context.AppendStatementForNode(SwitchNode);
145       Записывает в IfFailTest_SucceedAtBeingEqualGoto.Type значение KCST_GotoIfNot
146       Записывает в IfFailTest_SucceedAtBeingEqualGoto.LHS значение BoolTerm
148       Вызывает Context.GotoFixupRequestMap.Add(&IfFailTest_SucceedAtBeingEqualGoto, Pin)
153   Вызывает GenerateSimpleThenGoto(Context, *SwitchNode, DefaultPin)
155 Иначе
157   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveTermPassed_Error", "Failed to resolve term passed into @@").ToString(), SelectionPin)
```

<a id="sym-1012228"></a>

## UK2Node_Switch::UK2Node_Switch

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 165 · function

```
UK2Node_Switch::UK2Node_Switch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 165–171

```
166 Инициализирует — : Super(ObjectInitializer)
169 Записывает в bHasDefaultPin значение true
170 Записывает в bHasDefaultPinValueChanged значение false
```

<a id="sym-1012229"></a>

## UK2Node_Switch::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 173 · function

```
void UK2Node_Switch::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 173–198

```
175 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
176 Если (PropertyName == TEXT("bHasDefaultPin"))
179   Записывает в bHasDefaultPinValueChanged значение true
181   Если (!bHasDefaultPin)
183     Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin();
184     Если (DefaultPin)
186       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
187       Вызывает K2Schema->BreakPinLinks(*DefaultPin, true)
191   Вызывает ReconstructNode()
194   Записывает в bHasDefaultPinValueChanged значение false
197 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1012230"></a>

## UK2Node_Switch::GetSelectionPinName

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 200 · function

```
FName UK2Node_Switch::GetSelectionPinName()
```

AST · строки 200–203

```
202 Возвращает SelectionPinName
```

<a id="sym-1012231"></a>

## UK2Node_Switch::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 205 · function

```
void UK2Node_Switch::AllocateDefaultPins()
```

AST · строки 205–224

```
208 Если (bHasDefaultPin)
210   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, DefaultPinName)
214 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
217 Вызывает CreateSelectionPin()
220 Вызывает CreateFunctionPin()
223 Вызывает CreateCasePins()
```

<a id="sym-1012232"></a>

## UK2Node_Switch::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 226 · function

```
UK2Node::ERedirectType UK2Node_Switch::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 226–243

```
229 Если (bHasDefaultPinValueChanged && ((OldPinIndex == 0) || (NewPinIndex == 0)))
231   Если ((bHasDefaultPin && OldPinIndex == 0 && NewPinIndex == 1) || (!bHasDefaultPin && OldPinIndex == 1 && NewPinIndex == 0))
234     Возвращает ERedirectType_Name
237 Иначе
237   Если (NewPin->PinName == OldPin->PinName)
240     Возвращает ERedirectType_Name
242 Возвращает ERedirectType_None
```

<a id="sym-1012233"></a>

## UK2Node_Switch::GetNodeTitleColor

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 245 · function

```
FLinearColor UK2Node_Switch::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 255.0f, 255.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
248 Возвращает FLinearColor(255.0f, 255.0f, 0.0f)
```

<a id="sym-1012234"></a>

## UK2Node_Switch::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 251 · function

```
FSlateIcon UK2Node_Switch::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 251–255

```
253 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Switch_16x");
254 Возвращает Icon
```

<a id="sym-1012235"></a>

## UK2Node_Switch::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 257 · function

```
void UK2Node_Switch::AddPinToSwitchNode()
```

AST · строки 257–264

```
259 Объявляет — const FName NewPinName = GetUniquePinName();
260 Если (!NewPinName.IsNone())
262   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, NewPinName)
```

<a id="sym-1012236"></a>

## UK2Node_Switch::RemovePinFromSwitchNode

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 266 · function

```
void UK2Node_Switch::RemovePinFromSwitchNode(UEdGraphPin * TargetPin)
```

AST · строки 266–289

```
269 Если (bHasDefaultPin && TargetPin == GetDefaultPin())
271   Объявляет — FProperty* HasDefaultPinProperty = FindFProperty<FProperty>(GetClass(), "bHasDefaultPin");
272   Если (HasDefaultPinProperty)
274     Вызывает PreEditChange(HasDefaultPinProperty)
276     Записывает в bHasDefaultPin значение false
278     Объявляет — FPropertyChangedEvent HasDefaultPinPropertyChangedEvent(HasDefaultPinProperty);
279     Вызывает PostEditChangeProperty(HasDefaultPinPropertyChangedEvent)
282 Иначе
284   Вызывает RemovePin(TargetPin)
286   Вызывает TargetPin->MarkAsGarbage()
287   Вызывает Pins.Remove(TargetPin)
```

<a id="sym-1012237"></a>

## UK2Node_Switch::CanRemoveExecutionPin

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 291 · function

```
bool UK2Node_Switch::CanRemoveExecutionPin(UEdGraphPin * TargetPin) const
```

AST · строки 291–306

```
293 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
295 Объявляет — int32 NumExecPins = 0;
296 Цикл — for (int32 i = 0; i < Pins.Num(); ++i)
298   Объявляет — UEdGraphPin* PotentialPin = Pins[i];
299   Если (K2Schema->IsExecPin(*PotentialPin) && (PotentialPin->Direction == EGPD_Output))
301     Операция — NumExecPins++
305 Возвращает NumExecPins > 1
```

<a id="sym-1012238"></a>

## UK2Node_Switch::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 309 · function

```
FName UK2Node_Switch::GetPinNameGivenIndex(int32 Index) const
```

AST · строки 309–312

```
311 Возвращает *FString::Printf(TEXT("%d"), Index)
```

<a id="sym-1012239"></a>

## UK2Node_Switch::CreateFunctionPin

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 314 · function

```
void UK2Node_Switch::CreateFunctionPin()
```

AST · строки 314–336

```
317 Объявляет — UEdGraphPin* FunctionPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, FunctionClass, FunctionName);
318 Записывает в FunctionPin->bDefaultValueIsReadOnly значение true
319 Записывает в FunctionPin->bNotConnectable значение true
320 Записывает в FunctionPin->bHidden значение true
322 Объявляет — UFunction* Function = FindUField<UFunction>(FunctionClass, FunctionName);
323 Объявляет — const bool bIsStaticFunc = Function ? Function->HasAllFunctionFlags(FUNC_Static) : false;
324 Если (bIsStaticFunc)
327   Если (UBlueprint* BP = GetBlueprint())
329     Объявляет — UClass* FunctionOwnerClass = Function->GetOuterUClass();
330     Если (!BP->SkeletonGeneratedClass || !BP->SkeletonGeneratedClass->IsChildOf(FunctionOwnerClass))
332       Записывает в FunctionPin->DefaultObject значение FunctionOwnerClass->GetDefaultObject()
```

<a id="sym-1012240"></a>

## UK2Node_Switch::GetFunctionPin

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 338 · function

```
UEdGraphPin * UK2Node_Switch::GetFunctionPin() const
```

Возвращает результат FindPin с аргументами FunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–342

```
341 Возвращает FindPin(FunctionName)
```

<a id="sym-1012241"></a>

## UK2Node_Switch::GetSelectionPin

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 344 · function

```
UEdGraphPin * UK2Node_Switch::GetSelectionPin() const
```

Возвращает результат FindPin с аргументами SelectionPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–348

```
347 Возвращает FindPin(SelectionPinName)
```

<a id="sym-1012242"></a>

## UK2Node_Switch::GetDefaultPin

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 350 · function

```
UEdGraphPin * UK2Node_Switch::GetDefaultPin() const
```

AST · строки 350–355

```
352 Возвращает (bHasDefaultPin) ? Pins[0] : NULL
```

<a id="sym-1012243"></a>

## UK2Node_Switch::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 357 · function

```
FNodeHandlingFunctor * UK2Node_Switch::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 357–360

```
359 Возвращает new FKCHandler_Switch(CompilerContext)
```

<a id="sym-1012244"></a>

## UK2Node_Switch::GetMenuCategory

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 362 · function

```
FText UK2Node_Switch::GetMenuCategory() const
```

AST · строки 362–371

```
364 Объявляет — static FNodeTextCache CachedCategory;
365 Если (CachedCategory.IsOutOfDate(this))
368   Вызывает CachedCategory.SetCachedText(FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::FlowControl, LOCTEXT("ActionMenuCategory", "Switch")), this)
370 Возвращает CachedCategory
```

<a id="sym-1012245"></a>

## UK2Node_Switch::GetExportTextForPin

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 373 · function

```
FString UK2Node_Switch::GetExportTextForPin(const UEdGraphPin * Pin) const
```

Возвращает результат Pin->PinName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает Pin->PinName.ToString()
```

<a id="sym-1012246"></a>

## UK2Node_Switch::GetInnerCaseType

Source/Editor/BlueprintGraph/Private/K2Node_Switch.cpp, строка 378 · function

```
FEdGraphPinType UK2Node_Switch::GetInnerCaseType() const
```

AST · строки 378–386

```
380 Объявляет — UEdGraphPin* SelectionPin = GetSelectionPin();
381 Если (ensure(SelectionPin))
383   Возвращает SelectionPin->PinType
385 Возвращает FEdGraphPinType()
```

<a id="sym-1012247"></a>

## UK2Node_SwitchEnum::UK2Node_SwitchEnum

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 31 · function

```
UK2Node_SwitchEnum::UK2Node_SwitchEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–40

```
32 Инициализирует — : Super(ObjectInitializer)
35 Записывает в bHasDefaultPin значение false
36 Записывает в OrphanedPinSaveMode значение ESaveOrphanPinMode::SaveAll
38 Записывает в FunctionName значение TEXT("NotEqual_ByteByte")
39 Записывает в FunctionClass значение UKismetMathLibrary::StaticClass()
```

<a id="sym-1012248"></a>

## UK2Node_SwitchEnum::SetEnum

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 42 · function

```
void UK2Node_SwitchEnum::SetEnum(UEnum * InEnum)
```

AST · строки 42–74

```
44 Записывает в Enum значение InEnum
47 Вызывает EnumEntries.Empty()
48 Вызывает EnumFriendlyNames.Empty()
50 Если (Enum)
52   Вызывает PreloadObject(Enum)
56   Если (IsInGameThread() || Enum->IsPostLoadThreadSafe())
58     Вызывает Enum->ConditionalPostLoad()
61   Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
63     Объявляет — bool const bShouldBeHidden = Enum->HasMetaData(TEXT("Hidden"), EnumIndex ) || Enum->HasMetaData(TEXT("Spacer"), EnumIndex );
64     Если (!bShouldBeHidden)
66       Объявляет — FString const EnumValueName = Enum->GetNameStringByIndex(EnumIndex);
67       Вызывает EnumEntries.Add( FName(*EnumValueName) )
69       Объявляет — FText EnumFriendlyName = Enum->GetDisplayNameTextByIndex(EnumIndex);
70       Вызывает EnumFriendlyNames.Add( EnumFriendlyName )
```

<a id="sym-1012249"></a>

## UK2Node_SwitchEnum::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 76 · function

```
void UK2Node_SwitchEnum::PreloadRequiredAssets()
```

AST · строки 76–80

```
78 Вызывает PreloadObject(Enum)
79 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-1012250"></a>

## UK2Node_SwitchEnum::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 82 · function

```
FText UK2Node_SwitchEnum::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 82–96

```
84 Если (Enum == nullptr)
86   Возвращает LOCTEXT("SwitchEnum_BadEnumTitle", "Switch on (bad enum)")
88 Иначе
88   Если (CachedNodeTitle.IsOutOfDate(this))
90     Объявляет — FFormatNamedArguments Args;
91     Вызывает Args.Add(TEXT("EnumName"), FText::FromString(Enum->GetName()))
93     Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "Switch_Enum", "Switch on {EnumName}"), Args), this)
95 Возвращает CachedNodeTitle
```

<a id="sym-1012251"></a>

## UK2Node_SwitchEnum::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 98 · function

```
FText UK2Node_SwitchEnum::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SwitchEnum_ToolTip", "Selects an output that matches the input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает NSLOCTEXT("K2Node", "SwitchEnum_ToolTip", "Selects an output that matches the input value")
```

<a id="sym-1012252"></a>

## UK2Node_SwitchEnum::AddPinSearchMetaDataInfo

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 103 · function

```
void UK2Node_SwitchEnum::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 103–113

```
105 Вызывает Super::AddPinSearchMetaDataInfo(Pin, OutTaggedMetaData)
107 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
108 Если (Enum != nullptr && K2Schema->IsExecPin(*Pin) && Pin->Direction == EGPD_Output && Enum->IsNative() && EnumEntries.Contains(Pin->GetFName()))
111   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_NativeName, FText::FromString(Pin->GetName())))
```

<a id="sym-1012253"></a>

## UK2Node_SwitchEnum::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 115 · function

```
void UK2Node_SwitchEnum::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 115–122

```
117 Если (!Enum)
119   Вызывает MessageLog.Error(*LOCTEXT("MissingSwitchEnum", "@@ must have a valid enum - check log for 'Failed import' add a redirector or recreate the enum").ToString(), this)
121 Возвращает Super::ValidateNodeDuringCompilation(MessageLog)
```

<a id="sym-1012254"></a>

## UK2Node_SwitchEnum::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 124 · function

```
bool UK2Node_SwitchEnum::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 124–135

```
126 Объявляет — const UEnum* SubCategoryObject = Cast<UEnum>( OtherPin->PinType.PinSubCategoryObject.Get() );
127 Если ( SubCategoryObject )
129   Если ( SubCategoryObject != Enum )
131     Возвращает true
134 Возвращает false
```

<a id="sym-1012255"></a>

## UK2Node_SwitchEnum::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 137 · function

```
void UK2Node_SwitchEnum::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 137–158

```
139 Операция — struct GetMenuActions_Utils { static void SetNodeEnum(UEdGraphNode* NewNode, FFieldVariant /*EnumField*/, TWeakObjectPtr<UEnum> NonConstEnumPtr) { UK2Node_SwitchEnum* EnumNode = CastChecked<UK2Node_SwitchEnum>(NewNode); EnumNode->Enum = NonConstEnumPtr.Get(); } }
148 Объявляет — UClass* NodeClass = GetClass();
149 Вызывает ActionRegistrar.RegisterEnumActions( FBlueprintActionDatabaseRegistrar::FMakeEnumSpawnerDelegate::CreateLambda([NodeClass](const UEnum* InEnum)->UBlueprintNodeSpawner* { UBlueprintFieldNodeSpawner* NodeSpawner = UBlueprintFieldNodeSpawner::Create(NodeClass, const_cast<UEnum*>(InEnum)); check(NodeSpawner != nullptr); TWeakObjectPtr<UEnum> NonConstEnumPtr = MakeWeakObjectPtr(const_cast<UEnum*>(InEnum)); NodeSpawner->SetNodeFieldDelegate = UBlueprintFieldNodeSpawner::FSetNodeFieldDelegate::CreateStatic(GetMenuActions_Utils::SetNodeEnum, NonConstEnumPtr); return NodeSpawner; }) )
```

<a id="sym-1012256"></a>

## UK2Node_SwitchEnum::GetMenuActions::GetMenuActions_Utils::SetNodeEnum

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 141 · function

```
void UK2Node_SwitchEnum::GetMenuActions::GetMenuActions_Utils::SetNodeEnum(UEdGraphNode * NewNode,FFieldVariant,TWeakObjectPtr<UEnum> NonConstEnumPtr)
```

AST · строки 141–145

```
143 Объявляет — UK2Node_SwitchEnum* EnumNode = CastChecked<UK2Node_SwitchEnum>(NewNode);
144 Записывает в EnumNode->Enum значение NonConstEnumPtr.Get()
```

<a id="sym-1012257"></a>

## UK2Node_SwitchEnum::GetMenuActions::__anona07941550102

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 150 · function

```
UBlueprintNodeSpawner * UK2Node_SwitchEnum::GetMenuActions::__anona07941550102(const UEnum* InEnum)
```

Лямбда AST · строки 150–157

```
149 Захват лямбды — [NodeClass]
151 Объявляет — UBlueprintFieldNodeSpawner* NodeSpawner = UBlueprintFieldNodeSpawner::Create(NodeClass, const_cast<UEnum*>(InEnum));
152 Вызывает check(NodeSpawner != nullptr)
153 Объявляет — TWeakObjectPtr<UEnum> NonConstEnumPtr = MakeWeakObjectPtr(const_cast<UEnum*>(InEnum));
154 Записывает в NodeSpawner->SetNodeFieldDelegate значение UBlueprintFieldNodeSpawner::FSetNodeFieldDelegate::CreateStatic(GetMenuActions_Utils::SetNodeEnum, NonConstEnumPtr)
156 Возвращает NodeSpawner
```

<a id="sym-1012258"></a>

## UK2Node_SwitchEnum::CreateSelectionPin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 160 · function

```
void UK2Node_SwitchEnum::CreateSelectionPin()
```

AST · строки 160–164

```
162 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Byte, Enum, TEXT("Selection"));
163 Вызывает GetDefault<UEdGraphSchema_K2>()->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-1012259"></a>

## UK2Node_SwitchEnum::GetPinType

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 166 · function

```
FEdGraphPinType UK2Node_SwitchEnum::GetPinType() const
```

AST · строки 166–172

```
168 Объявляет — FEdGraphPinType EnumPinType;
169 Записывает в EnumPinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
170 Записывает в EnumPinType.PinSubCategoryObject значение Enum
171 Возвращает EnumPinType
```

<a id="sym-1012260"></a>

## UK2Node_SwitchEnum::CreateCasePins

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 174 · function

```
void UK2Node_SwitchEnum::CreateCasePins()
```

AST · строки 174–200

```
176 Если (Enum)
178   Вызывает SetEnum(Enum)
181 Объявляет — const bool bShouldUseAdvancedView = (EnumEntries.Num() > 5);
182 Если (bShouldUseAdvancedView && (ENodeAdvancedPins::NoPins == AdvancedPinDisplay))
184   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
187 Цикл — for (int32 Index = 0; Index < EnumEntries.Num(); ++Index)
189   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, EnumEntries[Index]);
190   Если (EnumFriendlyNames.IsValidIndex(Index))
192     Записывает в NewPin->PinFriendlyName значение EnumFriendlyNames[Index]
195   Если (bShouldUseAdvancedView && (Index > 2))
197     Записывает в NewPin->bAdvancedView значение true
```

<a id="sym-1012261"></a>

## UK2Node_SwitchEnum::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 202 · function

```
UK2Node::ERedirectType UK2Node_SwitchEnum::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 202–216

```
204 Объявляет — UK2Node::ERedirectType ReturnValue = Super::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex);
205 Если (ReturnValue == UK2Node::ERedirectType_None && Enum && OldPinIndex > 2 && NewPinIndex > 2)
207   Объявляет — const int64 OldValue = Enum->GetValueByName(OldPin->PinName);
208   Объявляет — const int64 NewValue = Enum->GetValueByName(NewPin->PinName);
210   Если (OldValue == NewValue && OldValue != INDEX_NONE)
212     Записывает в ReturnValue значение UK2Node::ERedirectType_Name
215 Возвращает ReturnValue
```

<a id="sym-1012262"></a>

## UK2Node_SwitchEnum::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 218 · function

```
void UK2Node_SwitchEnum::AddPinToSwitchNode()
```

AST · строки 218–242

```
221 Цикл — for(auto PinIt = Pins.CreateIterator(); PinIt; ++PinIt)
223   Объявляет — UEdGraphPin* Pin = *PinIt;
224   Если (Pin && (0 == Pin->LinkedTo.Num()) && Pin->bAdvancedView)
226     Вызывает Pin->Modify()
227     Записывает в Pin->bAdvancedView значение false
228     Завершает вызов без значения
232 Цикл — for(auto PinIt = Pins.CreateIterator(); PinIt; ++PinIt)
234   Объявляет — UEdGraphPin* Pin = *PinIt;
235   Если (Pin && Pin->bAdvancedView)
237     Вызывает Pin->Modify()
238     Записывает в Pin->bAdvancedView значение false
239     Завершает вызов без значения
```

<a id="sym-1012263"></a>

## UK2Node_SwitchEnum::RemovePinFromSwitchNode

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 244 · function

```
void UK2Node_SwitchEnum::RemovePinFromSwitchNode(UEdGraphPin * Pin)
```

AST · строки 244–255

```
246 Если (Pin)
248   Если (!Pin->bAdvancedView)
250     Вызывает Pin->Modify()
251     Записывает в Pin->bAdvancedView значение true
253   Вызывает Pin->BreakAllPinLinks()
```

<a id="sym-1012264"></a>

## UK2Node_SwitchEnum::ReloadEnum

Source/Editor/BlueprintGraph/Private/K2Node_SwitchEnum.cpp, строка 257 · function

```
void UK2Node_SwitchEnum::ReloadEnum(class UEnum * InEnum)
```

Передаёт управление SetEnum с аргументами InEnum. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает SetEnum(InEnum)
```

<a id="sym-1012265"></a>

## UK2Node_SwitchInteger::UK2Node_SwitchInteger

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 21 · function

```
UK2Node_SwitchInteger::UK2Node_SwitchInteger(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–28

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в StartIndex значение 0
26 Записывает в FunctionName значение TEXT("NotEqual_IntInt")
27 Записывает в FunctionClass значение UKismetMathLibrary::StaticClass()
```

<a id="sym-1012266"></a>

## UK2Node_SwitchInteger::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 30 · function

```
FText UK2Node_SwitchInteger::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "Switch_Interger", "Switch on Int". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает NSLOCTEXT("K2Node", "Switch_Interger", "Switch on Int")
```

<a id="sym-1012267"></a>

## UK2Node_SwitchInteger::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 35 · function

```
FText UK2Node_SwitchInteger::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SwitchInt_ToolTip", "Selects an output that matches the input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает NSLOCTEXT("K2Node", "SwitchInt_ToolTip", "Selects an output that matches the input value")
```

<a id="sym-1012268"></a>

## UK2Node_SwitchInteger::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 40 · function

```
void UK2Node_SwitchInteger::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 40–58

```
46 Объявляет — UClass* ActionKey = GetClass();
51 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
53   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
54   Вызывает check(NodeSpawner != nullptr)
56   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012269"></a>

## UK2Node_SwitchInteger::CreateSelectionPin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 60 · function

```
void UK2Node_SwitchInteger::CreateSelectionPin()
```

AST · строки 60–64

```
62 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Int, TEXT("Selection"));
63 Вызывает GetDefault<UEdGraphSchema_K2>()->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-1012270"></a>

## UK2Node_SwitchInteger::GetPinType

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 66 · function

```
FEdGraphPinType UK2Node_SwitchInteger::GetPinType() const
```

AST · строки 66–71

```
68 Объявляет — FEdGraphPinType PinType;
69 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
70 Возвращает PinType
```

<a id="sym-1012271"></a>

## UK2Node_SwitchInteger::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 73 · function

```
FName UK2Node_SwitchInteger::GetPinNameGivenIndex(int32 Index) const
```

AST · строки 73–76

```
75 Возвращает *FString::Printf(TEXT("%d"), Index)
```

<a id="sym-1012272"></a>

## UK2Node_SwitchInteger::GetUniquePinName

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 78 · function

```
FName UK2Node_SwitchInteger::GetUniquePinName()
```

AST · строки 78–91

```
80 Объявляет — FName NewPinName;
81 Объявляет — int32 i = StartIndex;
82 Цикл с условием — while (true)
84   Записывает в NewPinName значение GetPinNameGivenIndex(i++)
85   Если (!FindPin(NewPinName))
87     Выходит из ближайшего цикла или switch — break;
90 Возвращает NewPinName
```

<a id="sym-1012273"></a>

## UK2Node_SwitchInteger::CreateCasePins

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 93 · function

```
void UK2Node_SwitchInteger::CreateCasePins()
```

AST · строки 93–97

```
94 Пустое тело функции.
```

<a id="sym-1012274"></a>

## UK2Node_SwitchInteger::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 99 · function

```
void UK2Node_SwitchInteger::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 99–126

```
101 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
103 Объявляет — int32 ExecOutPinCount = StartIndex;
105 Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin();
107 Цикл — for (int32 i = bHasDefaultPin ? 1 : 0; i < OldPins.Num(); ++i)
109   Объявляет — UEdGraphPin* TestPin = OldPins[i];
110   Если (UEdGraphSchema_K2::IsExecPin(*TestPin) && (TestPin->Direction == EGPD_Output))
113     Если (TestPin->PinName != TEXT("Default"))
115       Объявляет — const FName NewPinName = GetPinNameGivenIndex(ExecOutPinCount);
116       Операция — ExecOutPinCount++
119       Записывает в TestPin->PinName значение NewPinName
122       Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, NewPinName)
```

<a id="sym-1012275"></a>

## UK2Node_SwitchInteger::CanRemoveExecutionPin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 128 · function

```
bool UK2Node_SwitchInteger::CanRemoveExecutionPin(UEdGraphPin * TargetPin) const
```

AST · строки 128–166

```
130 Если (!Super::CanRemoveExecutionPin(TargetPin))
132   Возвращает false
135 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
136 Объявляет — int32 PinIndex = (StartIndex >= 0) ? StartIndex : 0;
137 Объявляет — int32 FoundIndex = INDEX_NONE;
139 Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin();
141 Если (TargetPin == DefaultPin)
143   Возвращает true
146 Цикл — for (int32 i = 0; i < Pins.Num(); ++i)
148   Объявляет — UEdGraphPin* PotentialPin = Pins[i];
149   Если (K2Schema->IsExecPin(*PotentialPin) && (PotentialPin->Direction == EGPD_Output) && (PotentialPin != DefaultPin))
151     Если (PotentialPin == TargetPin)
153       Записывает в FoundIndex значение PinIndex
156     Операция — ++PinIndex
161 Если (FoundIndex != PinIndex - 1)
163   Возвращает false
165 Возвращает true
```

<a id="sym-1012276"></a>

## UK2Node_SwitchInteger::RemovePin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 168 · function

```
void UK2Node_SwitchInteger::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 168–184

```
170 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
171 Объявляет — int32 PinIndex = (StartIndex >= 0) ? StartIndex : 0;
173 Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin();
175 Цикл — for (int32 i = 0; i < Pins.Num(); ++i)
177   Объявляет — UEdGraphPin* PotentialPin = Pins[i];
178   Если (K2Schema->IsExecPin(*PotentialPin) && (PotentialPin->Direction == EGPD_Output) && (PotentialPin != DefaultPin) && (PotentialPin != TargetPin))
180     Записывает в PotentialPin->PinName значение GetPinNameGivenIndex(PinIndex)
181     Операция — ++PinIndex
```

<a id="sym-1012277"></a>

## UK2Node_SwitchInteger::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_SwitchInteger.cpp, строка 186 · function

```
void UK2Node_SwitchInteger::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 186–195

```
188 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
189 Если (PropertyName == TEXT("StartIndex"))
191   Вызывает ReconstructNode()
194 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1012278"></a>

## UK2Node_SwitchName::UK2Node_SwitchName

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 21 · function

```
UK2Node_SwitchName::UK2Node_SwitchName(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–26

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в FunctionName значение TEXT("NotEqual_NameName")
25 Записывает в FunctionClass значение UKismetMathLibrary::StaticClass()
```

<a id="sym-1012279"></a>

## UK2Node_SwitchName::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 28 · function

```
void UK2Node_SwitchName::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 28–43

```
30 Объявляет — bool bIsDirty = false;
31 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
32 Если (PropertyName == TEXT("PinNames"))
34   Записывает в bIsDirty значение true
37 Если (bIsDirty)
39   Вызывает ReconstructNode()
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
42 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-1012280"></a>

## UK2Node_SwitchName::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 45 · function

```
FText UK2Node_SwitchName::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "Switch_Name", "Switch on Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает NSLOCTEXT("K2Node", "Switch_Name", "Switch on Name")
```

<a id="sym-1012281"></a>

## UK2Node_SwitchName::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 50 · function

```
FText UK2Node_SwitchName::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SwitchName_ToolTip", "Selects an output that matches the input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает NSLOCTEXT("K2Node", "SwitchName_ToolTip", "Selects an output that matches the input value")
```

<a id="sym-1012282"></a>

## UK2Node_SwitchName::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 55 · function

```
void UK2Node_SwitchName::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 55–73

```
61 Объявляет — UClass* ActionKey = GetClass();
66 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
68   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
69   Вызывает check(NodeSpawner != nullptr)
71   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012283"></a>

## UK2Node_SwitchName::CreateSelectionPin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 75 · function

```
void UK2Node_SwitchName::CreateSelectionPin()
```

AST · строки 75–79

```
77 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Name, TEXT("Selection"));
78 Вызывает GetDefault<UEdGraphSchema_K2>()->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-1012284"></a>

## UK2Node_SwitchName::GetPinType

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 81 · function

```
FEdGraphPinType UK2Node_SwitchName::GetPinType() const
```

AST · строки 81–86

```
83 Объявляет — FEdGraphPinType PinType;
84 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
85 Возвращает PinType
```

<a id="sym-1012285"></a>

## UK2Node_SwitchName::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 88 · function

```
FName UK2Node_SwitchName::GetPinNameGivenIndex(int32 Index) const
```

AST · строки 88–92

```
90 Вызывает check(Index)
91 Возвращает PinNames[Index]
```

<a id="sym-1012286"></a>

## UK2Node_SwitchName::CreateCasePins

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 94 · function

```
void UK2Node_SwitchName::CreateCasePins()
```

AST · строки 94–100

```
96 Перебор — for (const FName& PinName : PinNames)
98   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName)
```

<a id="sym-1012287"></a>

## UK2Node_SwitchName::GetUniquePinName

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 102 · function

```
FName UK2Node_SwitchName::GetUniquePinName()
```

AST · строки 102–115

```
104 Объявляет — FName NewPinName;
105 Объявляет — int32 Index = 0;
106 Цикл с условием — while (true)
108   Записывает в NewPinName значение *FString::Printf(TEXT("Case_%d"), Index++)
109   Если (!FindPin(NewPinName))
111     Выходит из ближайшего цикла или switch — break;
114 Возвращает NewPinName
```

<a id="sym-1012288"></a>

## UK2Node_SwitchName::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 117 · function

```
void UK2Node_SwitchName::AddPinToSwitchNode()
```

AST · строки 117–123

```
119 Объявляет — const FName PinName = GetUniquePinName();
120 Вызывает PinNames.Add(PinName)
122 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName)
```

<a id="sym-1012289"></a>

## UK2Node_SwitchName::RemovePin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchName.cpp, строка 125 · function

```
void UK2Node_SwitchName::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 125–131

```
127 Вызывает checkSlow(TargetPin)
130 Вызывает PinNames.Remove(TargetPin->PinName)
```

<a id="sym-1012290"></a>

## UK2Node_SwitchString::UK2Node_SwitchString

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 24 · function

```
UK2Node_SwitchString::UK2Node_SwitchString(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–31

```
25 Инициализирует — : Super(ObjectInitializer)
28 Записывает в bIsCaseSensitive значение false
29 Вызывает SetupCaseSensitivityFunction()
30 Записывает в FunctionClass значение UKismetStringLibrary::StaticClass()
```

<a id="sym-1012291"></a>

## UK2Node_SwitchString::PostEditChangeProperty

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 33 · function

```
void UK2Node_SwitchString::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–55

```
35 Объявляет — bool bIsDirty = false;
36 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
37 Если (PropertyName == TEXT("PinNames"))
39   Записывает в bIsDirty значение true
41 Иначе
41   Если (PropertyName == TEXT("bIsCaseSensitive"))
43     Вызывает SetupCaseSensitivityFunction()
45     Записывает в FunctionClass значение UKismetStringLibrary::StaticClass()
46     Записывает в bIsDirty значение true
49 Если (bIsDirty)
51   Вызывает ReconstructNode()
53 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
54 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-1012292"></a>

## UK2Node_SwitchString::SetupCaseSensitivityFunction

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 57 · function

```
void UK2Node_SwitchString::SetupCaseSensitivityFunction()
```

AST · строки 57–62

```
59 Записывает в FunctionName значение (bIsCaseSensitive == true) ? TEXT("NotEqual_StrStr") : TEXT("NotEqual_StriStri")
```

<a id="sym-1012293"></a>

## UK2Node_SwitchString::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 64 · function

```
FText UK2Node_SwitchString::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "Switch_String", "Switch on String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает NSLOCTEXT("K2Node", "Switch_String", "Switch on String")
```

<a id="sym-1012294"></a>

## UK2Node_SwitchString::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 69 · function

```
FText UK2Node_SwitchString::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SwitchString_ToolTip", "Selects an output that matches the input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает NSLOCTEXT("K2Node", "SwitchString_ToolTip", "Selects an output that matches the input value")
```

<a id="sym-1012295"></a>

## UK2Node_SwitchString::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 74 · function

```
void UK2Node_SwitchString::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 74–92

```
80 Объявляет — UClass* ActionKey = GetClass();
85 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
87   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
88   Вызывает check(NodeSpawner != nullptr)
90   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012296"></a>

## UK2Node_SwitchString::CreateSelectionPin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 94 · function

```
void UK2Node_SwitchString::CreateSelectionPin()
```

AST · строки 94–98

```
96 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, TEXT("Selection"));
97 Вызывает GetDefault<UEdGraphSchema_K2>()->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-1012297"></a>

## UK2Node_SwitchString::GetPinType

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 100 · function

```
FEdGraphPinType UK2Node_SwitchString::GetPinType() const
```

AST · строки 100–105

```
102 Объявляет — FEdGraphPinType PinType;
103 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
104 Возвращает PinType
```

<a id="sym-1012298"></a>

## UK2Node_SwitchString::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 107 · function

```
FName UK2Node_SwitchString::GetPinNameGivenIndex(int32 Index) const
```

AST · строки 107–111

```
109 Вызывает check(Index)
110 Возвращает PinNames[Index]
```

<a id="sym-1012299"></a>

## UK2Node_SwitchString::CreateCasePins

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 113 · function

```
void UK2Node_SwitchString::CreateCasePins()
```

AST · строки 113–120

```
115 Перебор — for( const FName& PinName : PinNames)
117   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName);
118   Записывает в Pin->bAllowFriendlyName значение false
```

<a id="sym-1012300"></a>

## UK2Node_SwitchString::GetUniquePinName

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 122 · function

```
FName UK2Node_SwitchString::GetUniquePinName()
```

AST · строки 122–135

```
124 Объявляет — FName NewPinName;
125 Объявляет — int32 Index = 0;
126 Цикл с условием — while (true)
128   Записывает в NewPinName значение *FString::Printf(TEXT("Case_%d"), Index++)
129   Если (!FindPin(NewPinName))
131     Выходит из ближайшего цикла или switch — break;
134 Возвращает NewPinName
```

<a id="sym-1012301"></a>

## UK2Node_SwitchString::AddPinToSwitchNode

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 137 · function

```
void UK2Node_SwitchString::AddPinToSwitchNode()
```

AST · строки 137–144

```
139 Объявляет — const FName PinName = GetUniquePinName();
140 Вызывает PinNames.Add(PinName)
142 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName);
143 Записывает в Pin->bAllowFriendlyName значение false
```

<a id="sym-1012302"></a>

## UK2Node_SwitchString::RemovePin

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 146 · function

```
void UK2Node_SwitchString::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 146–152

```
148 Вызывает checkSlow(TargetPin)
151 Вызывает PinNames.Remove(TargetPin->PinName)
```

<a id="sym-1012303"></a>

## UK2Node_SwitchString::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_SwitchString.cpp, строка 154 · function

```
void UK2Node_SwitchString::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 154–176

```
156 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
158 Объявляет — TArray<FString> UniquePinNames;
159 Вызывает UniquePinNames.Reserve(PinNames.Num())
160 Объявляет — ESearchCase::Type CaseSensitivity = bIsCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase;
162 Перебор — for (FName Pin : PinNames)
164   Объявляет — FString PinStr = Pin.ToString();
166   Перебор — for (const FString& UniquePin : UniquePinNames)
168     Если (PinStr.Equals(UniquePin, CaseSensitivity))
170       Вызывает MessageLog.Error(*NSLOCTEXT("K2Node", "SwitchString_DuplicateCases", "@@ contains duplicate cases.").ToString(), this)
171       Завершает вызов без значения
174   Вызывает UniquePinNames.Emplace(MoveTemp(PinStr))
```

<a id="sym-1012304"></a>

## FKCHandler_TemporaryVariable::FKCHandler_TemporaryVariable

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 36 · function

```
FKCHandler_TemporaryVariable::FKCHandler_TemporaryVariable(FKismetCompilerContext & InCompilerContext)
```

AST · строки 36–39

```
37 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
38 Пустое тело функции.
```

<a id="sym-1012305"></a>

## FKCHandler_TemporaryVariable::RegisterNet

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 41 · function

```
void FKCHandler_TemporaryVariable::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 41–54

```
44 Объявляет — FBPTerminal* Term = Context.CreateLocalTerminal(Context.IsEventGraph() ? ETerminalSpecification::TS_ForcedShared : ETerminalSpecification::TS_Unspecified);
46 Объявляет — FString NetName = Context.NetNameMap->MakeValidName(Net);
48 Вызывает Term->CopyFromPin(Net, NetName)
50 Объявляет — UK2Node_TemporaryVariable* TempVarNode = CastChecked<UK2Node_TemporaryVariable>(Net->GetOwningNode());
51 Записывает в Term->bIsSavePersistent значение TempVarNode->bIsPersistent
53 Вызывает Context.NetMap.Add(Net, Term)
```

<a id="sym-1012306"></a>

## UK2Node_TemporaryVariable::UK2Node_TemporaryVariable

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 57 · function

```
UK2Node_TemporaryVariable::UK2Node_TemporaryVariable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 57–61

```
58 Инициализирует — : Super(ObjectInitializer) , bIsPersistent(false)
60 Пустое тело функции.
```

<a id="sym-1012307"></a>

## UK2Node_TemporaryVariable::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 63 · function

```
void UK2Node_TemporaryVariable::AllocateDefaultPins()
```

AST · строки 63–69

```
65 Объявляет — UEdGraphPin* VariablePin = CreatePin(EGPD_Output, NAME_None, TEXT("Variable"));
66 Записывает в VariablePin->PinType значение VariableType
68 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012308"></a>

## UK2Node_TemporaryVariable::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 71 · function

```
FText UK2Node_TemporaryVariable::GetTooltipText() const
```

AST · строки 71–92

```
73 Если (CachedTooltip.IsOutOfDate(this))
75   Объявляет — FFormatNamedArguments Args;
76   Вызывает Args.Add(TEXT("VariableType"), UEdGraphSchema_K2::TypeToText(VariableType))
78   Объявляет — FText TitleFormat;
79   Если (bIsPersistent)
81     Записывает в TitleFormat значение NSLOCTEXT("K2Node", "PersistentLocalVariable_Tooltip", "Local temporary {VariableType} variable, which is serialized in save games")
83   Иначе
85     Записывает в TitleFormat значение NSLOCTEXT("K2Node", "LocalTemporaryVariable_Tooltip", "Local temporary {VariableType} variable")
89   Вызывает CachedTooltip.SetCachedText(FText::Format(TitleFormat, Args), this)
91 Возвращает CachedTooltip
```

<a id="sym-1012309"></a>

## UK2Node_TemporaryVariable::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 94 · function

```
FText UK2Node_TemporaryVariable::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 94–107

```
96 Если (CachedNodeTitle.IsOutOfDate(this))
98   Объявляет — FFormatNamedArguments Args;
99   Вызывает Args.Add(TEXT("VariableType"), UEdGraphSchema_K2::TypeToText(VariableType))
101   Объявляет — FText TitleFormat = !bIsPersistent ? NSLOCTEXT("K2Node", "LocalTemporaryVariable_Title", "Local {VariableType}") : NSLOCTEXT("K2Node", "PersistentLocalVariable", "Persistent Local {VariableType}");
103   Вызывает CachedNodeTitle.SetCachedText(FText::Format(TitleFormat, Args), this)
106 Возвращает CachedNodeTitle
```

<a id="sym-1012310"></a>

## UK2Node_TemporaryVariable::IsNodePure

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 109 · function

```
bool UK2Node_TemporaryVariable::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-1012311"></a>

## UK2Node_TemporaryVariable::PostReconstructNode

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 114 · function

```
void UK2Node_TemporaryVariable::PostReconstructNode()
```

AST · строки 114–120

```
116 Объявляет — UEdGraphPin* VariablePin = GetVariablePin();
117 Вызывает PinConnectionListChanged(VariablePin)
119 Возвращает Super::PostReconstructNode()
```

<a id="sym-1012312"></a>

## UK2Node_TemporaryVariable::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 122 · function

```
void UK2Node_TemporaryVariable::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 122–134

```
124 Объявляет — UEdGraphPin* VariablePin = GetVariablePin();
125 Если (VariableType.PinCategory == UEdGraphSchema_K2::PC_Wildcard && Pin && Pin == VariablePin && Pin->LinkedTo.Num() > 0)
127   Записывает в VariablePin->PinType значение Pin->LinkedTo[0]->PinType
129 Иначе
131   Записывает в VariablePin->PinType значение VariableType
133 Возвращает Super::NotifyPinConnectionListChanged(Pin)
```

<a id="sym-1012313"></a>

## UK2Node_TemporaryVariable::GetDescriptiveCompiledName

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 136 · function

```
FString UK2Node_TemporaryVariable::GetDescriptiveCompiledName() const
```

AST · строки 136–154

```
138 Объявляет — FString Result = FString(TEXT("Temp_")) + VariableType.PinCategory.ToString();
140 Если (!NodeComment.IsEmpty())
142   Обновляет Result операцией += с TEXT("_")
143   Обновляет Result операцией += с NodeComment
147 Если (bIsPersistent)
149   Обновляет Result операцией += с TEXT("_")
150   Обновляет Result операцией += с NodeGuid.ToString()
153 Возвращает Result
```

<a id="sym-1012314"></a>

## UK2Node_TemporaryVariable::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 156 · function

```
bool UK2Node_TemporaryVariable::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

AST · строки 156–171

```
158 Объявляет — bool bIsCompatible = Super::IsCompatibleWithGraph(TargetGraph);
159 Если (bIsCompatible)
161   Записывает в bIsCompatible значение false
163   Объявляет — EGraphType const GraphType = TargetGraph->GetSchema()->GetGraphType(TargetGraph);
164   Если (GraphType == GT_Macro)
166     Записывает в bIsCompatible значение !bIsPersistent
170 Возвращает bIsCompatible
```

<a id="sym-1012315"></a>

## UK2Node_TemporaryVariable::CanPasteHere

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 173 · function

```
bool UK2Node_TemporaryVariable::CanPasteHere(const UEdGraph * TargetGraph) const
```

Возвращает результат Super::IsCompatibleWithGraph с аргументами TargetGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–179

```
178 Возвращает Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-1012316"></a>

## UK2Node_TemporaryVariable::GetVariablePin

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 182 · function

```
UEdGraphPin * UK2Node_TemporaryVariable::GetVariablePin()
```

AST · строки 182–185

```
184 Возвращает FindPin(TEXT("Variable"))
```

<a id="sym-1012317"></a>

## UK2Node_TemporaryVariable::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 187 · function

```
FNodeHandlingFunctor * UK2Node_TemporaryVariable::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 187–190

```
189 Возвращает new FKCHandler_TemporaryVariable(CompilerContext)
```

<a id="sym-1012318"></a>

## UK2Node_TemporaryVariable::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 192 · function

```
void UK2Node_TemporaryVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 192–259

```
198 Объявляет — UClass* ActionKey = GetClass();
203 Если (!ActionRegistrar.IsOpenForRegistration(ActionKey))
205   Завершает вызов без значения
208 Объявляет — auto MakeTempVarNodeSpawner = [](FEdGraphPinType const& VarType, bool bVarIsPersistent) { UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_TemporaryVariable::StaticClass()); check(NodeSpawner != nullptr); auto PostSpawnLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FEdGraphPinType InVarType, bool bInIsPersistent) { UK2Node_TemporaryVariable* TempVarNode = CastChecked<UK2Node_TemporaryVariable>(NewNode); TempVarNode->VariableType = InVarType; TempVarNode->bIsPersistent = bInIsPersistent; }; NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnLambda, VarType, bVarIsPersistent); return NodeSpawner; };
224 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Int, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
225 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Int, NAME_None, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
226 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Int64, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
227 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Int64, NAME_None, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
228 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
229 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
230 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Boolean, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
231 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Boolean, NAME_None, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
232 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_String, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
233 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_String, NAME_None, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
234 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Text, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
235 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Text, NAME_None, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
237 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Wildcard, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
238 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Wildcard, NAME_None, nullptr, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
240 Объявляет — UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
241 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("Vector"), VectorStruct, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
242 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("Vector"), VectorStruct, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
244 Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
245 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("Rotator"), RotatorStruct, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
246 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("Rotator"), RotatorStruct, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
248 Объявляет — UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
249 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("Transform"), TransformStruct, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
250 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("Transform"), TransformStruct, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
252 Объявляет — UScriptStruct* BlendSampleStruct = FindObjectChecked<UScriptStruct>(nullptr, TEXT("/Script/Engine.BlendSampleData"));
253 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("BlendSampleData"), BlendSampleStruct, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
254 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Struct, TEXT("BlendSampleData"), BlendSampleStruct, EPinContainerType::Array, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/false))
257 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Int, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/true))
258 Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, MakeTempVarNodeSpawner(FEdGraphPinType(UEdGraphSchema_K2::PC_Boolean, NAME_None, nullptr, EPinContainerType::None, /*bIsReference =*/ false, /*InValueTerminalType=*/FEdGraphTerminalType()), /*bIsPersistent =*/true))
```

<a id="sym-1012319"></a>

## UK2Node_TemporaryVariable::GetMenuActions::__anona7235f770102

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 209 · function

```
UK2Node_TemporaryVariable::GetMenuActions::__anona7235f770102(FEdGraphPinType const& VarType, bool bVarIsPersistent)
```

Лямбда AST · строки 209–222

```
208 Захват лямбды — []
210 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_TemporaryVariable::StaticClass());
211 Вызывает check(NodeSpawner != nullptr)
213 Объявляет — auto PostSpawnLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FEdGraphPinType InVarType, bool bInIsPersistent) { UK2Node_TemporaryVariable* TempVarNode = CastChecked<UK2Node_TemporaryVariable>(NewNode); TempVarNode->VariableType = InVarType; TempVarNode->bIsPersistent = bInIsPersistent; };
220 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnLambda, VarType, bVarIsPersistent)
221 Возвращает NodeSpawner
```

<a id="sym-1012320"></a>

## UK2Node_TemporaryVariable::GetMenuActions::__anona7235f770102::__anona7235f770202

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 214 · function

```
UK2Node_TemporaryVariable::GetMenuActions::__anona7235f770102::__anona7235f770202(UEdGraphNode* NewNode, bool bIsTemplateNode, FEdGraphPinType InVarType, bool bInIsPersistent)
```

Лямбда AST · строки 214–218

```
213 Захват лямбды — []
215 Объявляет — UK2Node_TemporaryVariable* TempVarNode = CastChecked<UK2Node_TemporaryVariable>(NewNode);
216 Записывает в TempVarNode->VariableType значение InVarType
217 Записывает в TempVarNode->bIsPersistent значение bInIsPersistent
```

<a id="sym-1012321"></a>

## UK2Node_TemporaryVariable::GetMenuCategory

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 261 · function

```
FText UK2Node_TemporaryVariable::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Macro. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Macro)
```

<a id="sym-1012322"></a>

## UK2Node_TemporaryVariable::GetSignature

Source/Editor/BlueprintGraph/Private/K2Node_TemporaryVariable.cpp, строка 266 · function

```
FBlueprintNodeSignature UK2Node_TemporaryVariable::GetSignature() const
```

AST · строки 266–281

```
268 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
270 Объявляет — FString TypeString;
271 Если (bIsPersistent)
273   Записывает в TypeString значение TEXT("Persistent ")
275 Обновляет TypeString операцией += с UEdGraphSchema_K2::TypeToText(VariableType).ToString()
277 Объявляет — static const FName VarTypeSignatureKey(TEXT("VarType"));
278 Вызывает NodeSignature.AddNamedValue(VarTypeSignatureKey, TypeString)
280 Возвращает NodeSignature
```

<a id="sym-1012323"></a>

## FKCHandler_Timeline::FKCHandler_Timeline

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 56 · function

```
FKCHandler_Timeline::FKCHandler_Timeline(FKismetCompilerContext & InCompilerContext)
```

AST · строки 56–59

```
57 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
58 Пустое тело функции.
```

<a id="sym-1012324"></a>

## FKCHandler_Timeline::Compile

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 61 · function

```
void FKCHandler_Timeline::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 61–84

```
63 Объявляет — UK2Node_Timeline* TimelineNode = CastChecked<UK2Node_Timeline>(Node);
64 Объявляет — UEdGraphPin* NewTimePin = TimelineNode->GetNewTimePin();
65 Объявляет — UEdGraphPin* SetNewTimePin = TimelineNode->GetSetNewTimePin();
67 Если (NewTimePin && SetNewTimePin)
73   Объявляет — const bool bSetNewTimePinConnected = (SetNewTimePin->LinkedTo.Num() > 0);
74   Если (!bSetNewTimePinConnected)
76     Объявляет — using namespace UE::KismetCompiler;
77     Вызывает CastingUtils::RemoveRegisteredImplicitCast(Context, NewTimePin)
80 Иначе
82   Вызывает Context.MessageLog.Error(*LOCTEXT("Error_InvalidNewTimePin", "ICE: missing one or more 'New Time'-related pins on node @@").ToString(), Node)
```

<a id="sym-1012325"></a>

## UK2Node_Timeline::UK2Node_Timeline

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 90 · function

```
UK2Node_Timeline::UK2Node_Timeline(const FObjectInitializer & ObjectInitializer)
```

AST · строки 90–97

```
91 Инициализирует — : Super(ObjectInitializer)
93 Записывает в bAutoPlay значение false
94 Записывает в bLoop значение false
95 Записывает в bReplicated значение false
96 Записывает в bIgnoreTimeDilation значение false
```

<a id="sym-1012326"></a>

## __anonf11577850111::GetPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 112 · function

```
UEdGraphPin * __anonf11577850111::GetPin(const UK2Node_Timeline * Timeline,const FName PinName,EEdGraphPinDirection DesiredDirection)
```

AST · строки 112–118

```
114 Объявляет — UEdGraphPin* Pin = Timeline->FindPin(PinName);
115 Вызывает check(Pin)
116 Вызывает check(Pin->Direction == DesiredDirection)
117 Возвращает Pin
```

<a id="sym-1012327"></a>

## UK2Node_Timeline::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 121 · function

```
void UK2Node_Timeline::AllocateDefaultPins()
```

AST · строки 121–186

```
123 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
124 Записывает в bCanRenameNode значение 1
126 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, PlayPinName)
127 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, PlayFromStartPinName)
128 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, StopPinName)
129 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, ReversePinName)
130 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, ReverseFromEndPinName)
132 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UpdatePinName)
133 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, FinishedPinName)
135 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, SetNewTimePinName)
137 Объявляет — UEdGraphPin* NewPositionPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Float, NewTimePinName);
138 Вызывает K2Schema->SetPinAutogeneratedDefaultValue(NewPositionPin, TEXT("0.0"))
140 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Byte, FTimeline::GetTimelineDirectionEnum(), DirectionPinName)
142 Объявляет — UBlueprint* Blueprint = GetBlueprint();
143 Вызывает check(Blueprint)
145 Объявляет — UTimelineTemplate* Timeline = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
146 Если (Timeline)
149   Вызывает PreloadObject(Timeline)
151   Цикл — for (int32 OutputDisplayIndex = 0; OutputDisplayIndex < Timeline->GetNumDisplayTracks(); ++OutputDisplayIndex)
153     Объявляет — FTTTrackId TrackId = Timeline->GetDisplayTrackId(OutputDisplayIndex);
154     Если (TrackId.TrackType == FTTTrackBase::TT_Event)
156       Объявляет — const FTTEventTrack& EventTrack = Timeline->EventTracks[TrackId.TrackIndex];
157       Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, EventTrack.GetTrackName())
159     Иначе
159       Если (TrackId.TrackType == FTTTrackBase::TT_FloatInterp)
161         Объявляет — const FTTFloatTrack& FloatTrack = Timeline->FloatTracks[TrackId.TrackIndex];
162         Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Float, FloatTrack.GetTrackName())
164       Иначе
164         Если (TrackId.TrackType == FTTTrackBase::TT_VectorInterp)
166           Объявляет — UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
167           Объявляет — const FTTVectorTrack& VectorTrack = Timeline->VectorTracks[TrackId.TrackIndex];
168           Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, VectorStruct, VectorTrack.GetTrackName())
170         Иначе
170           Если (TrackId.TrackType == FTTTrackBase::TT_LinearColorInterp)
172             Объявляет — UScriptStruct* LinearColorStruct = TBaseStructure<FLinearColor>::Get();
173             Объявляет — const FTTLinearColorTrack& LinearColorTrack = Timeline->LinearColorTracks[TrackId.TrackIndex];
174             Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, LinearColorStruct, LinearColorTrack.GetTrackName())
179   Записывает в bAutoPlay значение Timeline->bAutoPlay
180   Записывает в bLoop значение Timeline->bLoop
181   Записывает в bReplicated значение Timeline->bReplicated
182   Записывает в bIgnoreTimeDilation значение Timeline->bIgnoreTimeDilation
185 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012328"></a>

## UK2Node_Timeline::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 188 · function

```
void UK2Node_Timeline::PreloadRequiredAssets()
```

AST · строки 188–202

```
190 Объявляет — UBlueprint* Blueprint = GetBlueprint();
191 Если (ensure(Blueprint))
193   Объявляет — UTimelineTemplate* Timeline = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
194   Если (Timeline)
197     Вызывает PreloadObject(Timeline)
201 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-1012329"></a>

## UK2Node_Timeline::DestroyNode

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 204 · function

```
void UK2Node_Timeline::DestroyNode()
```

AST · строки 204–218

```
206 Объявляет — UBlueprint* Blueprint = GetBlueprint();
207 Вызывает check(Blueprint)
208 Объявляет — UTimelineTemplate* Timeline = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
209 Если (Timeline)
211   Вызывает FBlueprintEditorUtils::RemoveTimeline(Blueprint, Timeline, true)
214   Вызывает Timeline->Rename(NULL, GetTransientPackage(), REN_None)
217 Вызывает Super::DestroyNode()
```

<a id="sym-1012330"></a>

## UK2Node_Timeline::PostPasteNode

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 220 · function

```
void UK2Node_Timeline::PostPasteNode()
```

AST · строки 220–308

```
222 Вызывает Super::PostPasteNode()
224 Объявляет — UBlueprint* Blueprint = GetBlueprint();
225 Вызывает check(Blueprint)
227 Объявляет — UTimelineTemplate* OldTimeline = NULL;
230 Цикл — for(TObjectIterator<UTimelineTemplate> It;It;++It)
232   Объявляет — UTimelineTemplate* Template = *It;
233   Если (Template->TimelineGuid == TimelineGuid)
235     Записывает в OldTimeline значение Template
236     Выходит из ближайшего цикла или switch — break;
241 Записывает в TimelineName значение FBlueprintEditorUtils::FindUniqueTimelineName(Blueprint)
243 Если (!OldTimeline)
245   Если (UTimelineTemplate* Template = FBlueprintEditorUtils::AddNewTimeline(Blueprint, TimelineName))
247     Записывает в bAutoPlay значение Template->bAutoPlay
248     Записывает в bLoop значение Template->bLoop
249     Записывает в bReplicated значение Template->bReplicated
250     Записывает в bIgnoreTimeDilation значение Template->bIgnoreTimeDilation
253 Иначе
255   Вызывает check(NULL != Blueprint->GeneratedClass)
256   Вызывает Blueprint->Modify()
257   Объявляет — const FName TimelineTemplateName = *UTimelineTemplate::TimelineVariableNameToTemplateName(TimelineName);
258   Объявляет — UTimelineTemplate* Template = DuplicateObject<UTimelineTemplate>(OldTimeline, Blueprint->GeneratedClass, TimelineTemplateName);
259   Записывает в bAutoPlay значение Template->bAutoPlay
260   Записывает в bLoop значение Template->bLoop
261   Записывает в bReplicated значение Template->bReplicated
262   Записывает в bIgnoreTimeDilation значение Template->bIgnoreTimeDilation
263   Вызывает Template->SetFlags(RF_Transactional)
264   Вызывает Blueprint->Timelines.Add(Template)
268   Цикл — for( auto TrackIt = Template->FloatTracks.CreateIterator(); TrackIt; ++TrackIt )
270     Объявляет — FTTFloatTrack& Track = *TrackIt;
271     Если (!Track.bIsExternalCurve && Track.CurveFloat && Track.CurveFloat->GetOuter()->IsA(UBlueprint::StaticClass()))
273       Вызывает Track.CurveFloat->Rename(*Template->MakeUniqueCurveName(Track.CurveFloat, Track.CurveFloat->GetOuter()), Blueprint, REN_DontCreateRedirectors)
277   Цикл — for( auto TrackIt = Template->EventTracks.CreateIterator(); TrackIt; ++TrackIt )
279     Объявляет — FTTEventTrack& Track = *TrackIt;
280     Если (!Track.bIsExternalCurve && Track.CurveKeys && Track.CurveKeys->GetOuter()->IsA(UBlueprint::StaticClass()))
282       Вызывает Track.CurveKeys->Rename(*Template->MakeUniqueCurveName(Track.CurveKeys, Track.CurveKeys->GetOuter()), Blueprint, REN_DontCreateRedirectors)
286   Цикл — for( auto TrackIt = Template->VectorTracks.CreateIterator(); TrackIt; ++TrackIt )
288     Объявляет — FTTVectorTrack& Track = *TrackIt;
289     Если (!Track.bIsExternalCurve && Track.CurveVector && Track.CurveVector->GetOuter()->IsA(UBlueprint::StaticClass()))
291       Вызывает Track.CurveVector->Rename(*Template->MakeUniqueCurveName(Track.CurveVector, Track.CurveVector->GetOuter()), Blueprint, REN_DontCreateRedirectors)
295   Цикл — for( auto TrackIt = Template->LinearColorTracks.CreateIterator(); TrackIt; ++TrackIt )
297     Объявляет — FTTLinearColorTrack& Track = *TrackIt;
298     Если (!Track.bIsExternalCurve && Track.CurveLinearColor && Track.CurveLinearColor->GetOuter()->IsA(UBlueprint::StaticClass()))
300       Вызывает Track.CurveLinearColor->Rename(*Template->MakeUniqueCurveName(Track.CurveLinearColor, Track.CurveLinearColor->GetOuter()), Blueprint, REN_DontCreateRedirectors)
305   Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(Blueprint, TimelineName)
306   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-1012331"></a>

## UK2Node_Timeline::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 310 · function

```
bool UK2Node_Timeline::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 310–358

```
312 Если (Super::IsCompatibleWithGraph(TargetGraph))
314   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
315   Если (Blueprint)
317     Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(TargetGraph->GetSchema());
318     Вызывает check(K2Schema)
320     Объявляет — const bool bSupportsEventGraphs = FBlueprintEditorUtils::DoesSupportEventGraphs(Blueprint);
321     Объявляет — const bool bAllowEvents = (K2Schema->GetGraphType(TargetGraph) == GT_Ubergraph) && bSupportsEventGraphs && (Blueprint->BlueprintType != BPTYPE_MacroLibrary);
324     Если (bAllowEvents)
326       Возвращает FBlueprintEditorUtils::DoesSupportTimelines(Blueprint)
328     Иначе
330       Объявляет — bool bCompositeOfUbberGraph = false;
333       Если (bSupportsEventGraphs && K2Schema->IsCompositeGraph(TargetGraph))
335         Цикл с условием — while (TargetGraph)
337           Если (UK2Node_Composite* Composite = Cast<UK2Node_Composite>(TargetGraph->GetOuter()))
339             Записывает в TargetGraph значение Cast<UEdGraph>(Composite->GetOuter())
341           Иначе
341             Если (K2Schema->GetGraphType(TargetGraph) == GT_Ubergraph)
343               Записывает в bCompositeOfUbberGraph значение true
344               Выходит из ближайшего цикла или switch — break;
346             Иначе
348               Записывает в TargetGraph значение Cast<UEdGraph>(TargetGraph->GetOuter())
352       Возвращает bCompositeOfUbberGraph ? FBlueprintEditorUtils::DoesSupportTimelines(Blueprint) : false
357 Возвращает false
```

<a id="sym-1012332"></a>

## UK2Node_Timeline::GetNodeTitleColor

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 360 · function

```
FLinearColor UK2Node_Timeline::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.51f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает FLinearColor(1.0f, 0.51f, 0.0f)
```

<a id="sym-1012333"></a>

## UK2Node_Timeline::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 365 · function

```
FText UK2Node_Timeline::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 365–381

```
367 Объявляет — FText Title = FText::FromName(TimelineName);
369 Объявляет — UBlueprint* Blueprint = GetBlueprint();
370 Вызывает check(Blueprint != nullptr)
372 Объявляет — UTimelineTemplate* Timeline = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
375 Если (Timeline == nullptr)
378   Записывает в Title значение LOCTEXT("NoTimelineTitle", "Add Timeline...")
380 Возвращает Title
```

<a id="sym-1012334"></a>

## UK2Node_Timeline::GetDirectionPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 383 · function

```
UEdGraphPin * UK2Node_Timeline::GetDirectionPin() const
```

AST · строки 383–397

```
385 Объявляет — UEdGraphPin* Pin = FindPin(DirectionPinName);
386 Если (Pin)
388   Объявляет — const bool bIsOutput = (EGPD_Output == Pin->Direction);
389   Объявляет — const bool bProperType = (UEdGraphSchema_K2::PC_Byte == Pin->PinType.PinCategory);
390   Объявляет — const bool bProperSubCategoryObj = (Pin->PinType.PinSubCategoryObject == FTimeline::GetTimelineDirectionEnum());
391   Если (bIsOutput && bProperType && bProperSubCategoryObj)
393     Возвращает Pin
396 Возвращает NULL
```

<a id="sym-1012335"></a>

## UK2Node_Timeline::GetPlayPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 399 · function

```
UEdGraphPin * UK2Node_Timeline::GetPlayPin() const
```

Возвращает результат GetPin с аргументами this, PlayPinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает GetPin(this, PlayPinName, EGPD_Input)
```

<a id="sym-1012336"></a>

## UK2Node_Timeline::GetPlayFromStartPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 404 · function

```
UEdGraphPin * UK2Node_Timeline::GetPlayFromStartPin() const
```

Возвращает результат GetPin с аргументами this, PlayFromStartPinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает GetPin(this, PlayFromStartPinName, EGPD_Input)
```

<a id="sym-1012337"></a>

## UK2Node_Timeline::GetStopPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 409 · function

```
UEdGraphPin * UK2Node_Timeline::GetStopPin() const
```

Возвращает результат GetPin с аргументами this, StopPinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает GetPin(this, StopPinName, EGPD_Input)
```

<a id="sym-1012338"></a>

## UK2Node_Timeline::GetReversePin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 414 · function

```
UEdGraphPin * UK2Node_Timeline::GetReversePin() const
```

Возвращает результат GetPin с аргументами this, ReversePinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает GetPin(this, ReversePinName, EGPD_Input)
```

<a id="sym-1012339"></a>

## UK2Node_Timeline::GetReverseFromEndPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 419 · function

```
UEdGraphPin * UK2Node_Timeline::GetReverseFromEndPin() const
```

Возвращает результат GetPin с аргументами this, ReverseFromEndPinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает GetPin(this, ReverseFromEndPinName, EGPD_Input)
```

<a id="sym-1012340"></a>

## UK2Node_Timeline::GetUpdatePin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 424 · function

```
UEdGraphPin * UK2Node_Timeline::GetUpdatePin() const
```

Возвращает результат GetPin с аргументами this, UpdatePinName, EGPD_Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает GetPin(this, UpdatePinName, EGPD_Output)
```

<a id="sym-1012341"></a>

## UK2Node_Timeline::GetFinishedPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 429 · function

```
UEdGraphPin * UK2Node_Timeline::GetFinishedPin() const
```

Возвращает результат GetPin с аргументами this, FinishedPinName, EGPD_Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает GetPin(this, FinishedPinName, EGPD_Output)
```

<a id="sym-1012342"></a>

## UK2Node_Timeline::GetNewTimePin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 434 · function

```
UEdGraphPin * UK2Node_Timeline::GetNewTimePin() const
```

Возвращает результат GetPin с аргументами this, NewTimePinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает GetPin(this, NewTimePinName, EGPD_Input)
```

<a id="sym-1012343"></a>

## UK2Node_Timeline::GetSetNewTimePin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 439 · function

```
UEdGraphPin * UK2Node_Timeline::GetSetNewTimePin() const
```

Возвращает результат GetPin с аргументами this, SetNewTimePinName, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает GetPin(this, SetNewTimePinName, EGPD_Input)
```

<a id="sym-1012344"></a>

## UK2Node_Timeline::RenameTimeline

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 444 · function

```
bool UK2Node_Timeline::RenameTimeline(const FString & NewName)
```

AST · строки 444–459

```
446 Объявляет — UBlueprint* Blueprint = GetBlueprint();
447 Вызывает check(Blueprint)
449 Объявляет — FName NewTimelineName(*NewName);
450 Если (FBlueprintEditorUtils::RenameTimeline(Blueprint, TimelineName, NewTimelineName))
453   Вызывает this->ErrorMsg.Empty()
454   Записывает в this->bHasCompilerMessage значение false
456   Возвращает true
458 Возвращает false
```

<a id="sym-1012345"></a>

## UK2Node_Timeline::PrepareForCopying

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 461 · function

```
void UK2Node_Timeline::PrepareForCopying()
```

AST · строки 461–469

```
463 Объявляет — UBlueprint* Blueprint = GetBlueprint();
464 Вызывает check(Blueprint)
466 Объявляет — UTimelineTemplate* Template = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
467 Вызывает check(Template)
468 Записывает в TimelineGuid значение Template->TimelineGuid
```

<a id="sym-1012346"></a>

## FindExactTimelineDifference

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 473 · function

```
void FindExactTimelineDifference(struct FDiffResults & Results,FDiffSingleResult Result,const TArray<T> & Tracks1,const TArray<T> & Tracks2,FString TrackTypeStr)
```

AST · строки 473–510

```
475 Если (Tracks1.Num() != Tracks2.Num())
477   Объявляет — FText NodeName = Result.Node1->GetNodeTitle(ENodeTitleType::ListView);
479   Объявляет — FFormatNamedArguments Args;
480   Вызывает Args.Add(TEXT("TrackType"), FText::FromString(TrackTypeStr))
481   Вызывает Args.Add(TEXT("NodeName"), NodeName)
483   Записывает в Result.Diff значение EDiffType::TIMELINE_NUM_TRACKS
484   Записывает в Result.ToolTip значение FText::Format(LOCTEXT("DIF_TimelineNumTracksToolTip", "The number of {TrackType} tracks in Timeline '{NodeName}' has changed"), Args)
485   Записывает в Result.Category значение EDiffType::MODIFICATION
486   Записывает в Result.DisplayString значение FText::Format(LOCTEXT("DIF_TimelineNumTracks", "{TrackType} Track Count '{NodeName}'"), Args)
487   Вызывает Results.Add(Result)
488   Завершает вызов без значения
491 Цикл — for(int32 i = 0;i<Tracks1.Num();++i)
493   Если (!(Tracks1[i] == Tracks2[i]))
495     Объявляет — FName TrackName = Tracks2[i].GetTrackName();
496     Объявляет — FText NodeName = Result.Node1->GetNodeTitle(ENodeTitleType::ListView);
498     Объявляет — FFormatNamedArguments Args;
499     Вызывает Args.Add(TEXT("TrackName"), FText::FromName(TrackName))
500     Вызывает Args.Add(TEXT("NodeName"), NodeName)
502     Записывает в Result.Diff значение EDiffType::TIMELINE_TRACK_MODIFIED
503     Записывает в Result.ToolTip значение FText::Format(LOCTEXT("DIF_TimelineTrackModifiedToolTip", "Track '{TrackName}' of Timeline '{NodeName}' was Modified"), Args)
504     Записывает в Result.Category значение EDiffType::MODIFICATION
505     Записывает в Result.DisplayString значение FText::Format(LOCTEXT("DIF_TimelineTrackModified", "Track Modified '{TrackName}'"), Args)
506     Вызывает Results.Add(Result)
507     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1012347"></a>

## UK2Node_Timeline::FindDiffs

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 512 · function

```
void UK2Node_Timeline::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

AST · строки 512–595

```
514 Объявляет — UK2Node_Timeline* Timeline1 = this;
515 Объявляет — UK2Node_Timeline* Timeline2 = Cast<UK2Node_Timeline>(OtherNode);
517 Объявляет — UBlueprint* Blueprint1 = Timeline1->GetBlueprint();
518 Объявляет — int32 Index1 = FBlueprintEditorUtils::FindTimelineIndex(Blueprint1,Timeline1->TimelineName);
520 Объявляет — UBlueprint* Blueprint2 = Timeline2->GetBlueprint();
521 Объявляет — int32 Index2 = FBlueprintEditorUtils::FindTimelineIndex(Blueprint2,Timeline2->TimelineName);
522 Если (Index1 != INDEX_NONE && Index2 != INDEX_NONE)
524   Объявляет — UTimelineTemplate* Template1 = Blueprint1->Timelines[Index1];
525   Объявляет — UTimelineTemplate* Template2 = Blueprint2->Timelines[Index2];
527   Объявляет — FDiffSingleResult Diff;
528   Записывает в Diff.Node1 значение Timeline2
529   Записывает в Diff.Node2 значение Timeline1
531   Если (Template1->bAutoPlay != Template2->bAutoPlay)
533     Записывает в Diff.Diff значение EDiffType::TIMELINE_AUTOPLAY
534     Объявляет — FText NodeName = GetNodeTitle(ENodeTitleType::ListView);
536     Объявляет — FFormatNamedArguments Args;
537     Вызывает Args.Add(TEXT("NodeName"), NodeName)
539     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_TimelineAutoPlayToolTip", "Timeline '{NodeName}' had its AutoPlay state changed"), Args)
540     Записывает в Diff.Category значение EDiffType::MODIFICATION
541     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_TimelineAutoPlay", "Timeline AutoPlay Changed '{NodeName}'"), Args)
542     Вызывает Results.Add(Diff)
544   Если (Template1->bLoop != Template2->bLoop)
546     Записывает в Diff.Diff значение EDiffType::TIMELINE_LOOP
547     Объявляет — FText NodeName = GetNodeTitle(ENodeTitleType::ListView);
549     Объявляет — FFormatNamedArguments Args;
550     Вызывает Args.Add(TEXT("NodeName"), NodeName)
552     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_TimelineLoopingToolTip", "Timeline '{NodeName}' had its looping state changed"), Args)
553     Записывает в Diff.Category значение EDiffType::MODIFICATION
554     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_TimelineLooping", "Timeline Loop Changed '{NodeName}'"), Args)
555     Вызывает Results.Add(Diff)
557   Если (Template1->TimelineLength != Template2->TimelineLength)
559     Объявляет — FText NodeName = GetNodeTitle(ENodeTitleType::ListView);
561     Объявляет — FFormatNamedArguments Args;
562     Вызывает Args.Add(TEXT("NodeName"), NodeName)
563     Вызывает Args.Add(TEXT("TimelineLength1"), Template1->TimelineLength)
564     Вызывает Args.Add(TEXT("TimelineLength2"), Template2->TimelineLength)
566     Записывает в Diff.Diff значение EDiffType::TIMELINE_LENGTH
567     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_TimelineLengthToolTip", "Length of Timeline '{NodeName}' has changed. Was {TimelineLength1}, but is now {TimelineLength2}"), Args)
568     Записывает в Diff.Category значение EDiffType::MODIFICATION
569     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_TimelineLength", "Timeline Length '{NodeName}' [{TimelineLength1} -> {TimelineLength2}]"), Args)
570     Вызывает Results.Add(Diff)
572   Если (Template1->bIgnoreTimeDilation != Template2->bIgnoreTimeDilation)
574     Записывает в Diff.Diff значение EDiffType::TIMELINE_IGNOREDILATION
575     Объявляет — FText NodeName = GetNodeTitle(ENodeTitleType::ListView);
577     Объявляет — FFormatNamedArguments Args;
578     Вызывает Args.Add(TEXT("NodeName"), NodeName)
580     Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_TimelineIgnoreDilationToolTip", "Timeline '{NodeName}' had its ignore time dilation state changed"), Args)
581     Записывает в Diff.Category значение EDiffType::MODIFICATION
582     Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_TimelineIgnoreDilation", "Timeline IgnoreTimeDilation Changed '{NodeName}'"), Args)
583     Вызывает Results.Add(Diff)
587   Если (Diff.Diff == EDiffType::NO_DIFFERENCE)
589     Вызывает FindExactTimelineDifference(Results, Diff, Template1->EventTracks, Template2->EventTracks, LOCTEXT("Event", "Event").ToString())
590     Вызывает FindExactTimelineDifference(Results, Diff, Template1->FloatTracks, Template2->FloatTracks, LOCTEXT("Float", "Float").ToString())
591     Вызывает FindExactTimelineDifference(Results, Diff, Template1->VectorTracks, Template2->VectorTracks, LOCTEXT("Vector", "Vector").ToString() )
```

<a id="sym-1012348"></a>

## UK2Node_Timeline::OnRenameNode

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 597 · function

```
void UK2Node_Timeline::OnRenameNode(const FString & NewName)
```

Передаёт управление RenameTimeline с аргументами NewName. Сам вызов записан как отдельная инструкция.

AST · строки 597–600

```
599 Вызывает RenameTimeline(NewName)
```

<a id="sym-1012349"></a>

## UK2Node_Timeline::MakeNameValidator

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 602 · function

```
TSharedPtr<class INameValidatorInterface> UK2Node_Timeline::MakeNameValidator() const
```

AST · строки 602–605

```
604 Возвращает MakeShareable(new FKismetNameValidator(GetBlueprint(), TimelineName))
```

<a id="sym-1012350"></a>

## UK2Node_Timeline::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 607 · function

```
FNodeHandlingFunctor * UK2Node_Timeline::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 607–610

```
609 Возвращает new FKCHandler_Timeline(CompilerContext)
```

<a id="sym-1012351"></a>

## UK2Node_Timeline::ExpandForPin

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 612 · function

```
void UK2Node_Timeline::ExpandForPin(UEdGraphPin * TimelinePin,const FName PropertyName,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 612–629

```
614 Если (TimelinePin && TimelinePin->LinkedTo.Num() > 0)
616   Объявляет — UK2Node_VariableGet* GetVarNode = CompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(this, SourceGraph);
617   Вызывает GetVarNode->VariableReference.SetSelfMember(PropertyName)
618   Вызывает GetVarNode->AllocateDefaultPins()
619   Объявляет — UEdGraphPin* ValuePin = GetVarNode->GetValuePin();
620   Если (NULL != ValuePin)
622     Вызывает CompilerContext.MovePinLinksToIntermediate(*TimelinePin, *ValuePin)
624   Иначе
626     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ExpandForPin_Error", "ExpandForPin error, no property found for @@").ToString(), TimelinePin)
```

<a id="sym-1012352"></a>

## UK2Node_Timeline::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 631 · function

```
void UK2Node_Timeline::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 631–659

```
633 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
635 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
636 Объявляет — UBlueprint* Blueprint = GetBlueprint();
637 Вызывает check(Blueprint)
639 Объявляет — UTimelineTemplate* Timeline = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
640 Если (Timeline)
642   Вызывает ExpandForPin(GetDirectionPin(), Timeline->GetDirectionPropertyName(), CompilerContext, SourceGraph)
644   Перебор — for (const FTTFloatTrack& FloatTrack : Timeline->FloatTracks)
646     Вызывает ExpandForPin(FindPin(FloatTrack.GetTrackName()), FloatTrack.GetPropertyName(), CompilerContext, SourceGraph)
649   Перебор — for (const FTTVectorTrack& VectorTrack : Timeline->VectorTracks)
651     Вызывает ExpandForPin(FindPin(VectorTrack.GetTrackName()), VectorTrack.GetPropertyName(), CompilerContext, SourceGraph)
654   Перебор — for (const FTTLinearColorTrack& LinearColorTrack : Timeline->LinearColorTracks)
656     Вызывает ExpandForPin(FindPin(LinearColorTrack.GetTrackName()), LinearColorTrack.GetPropertyName(), CompilerContext, SourceGraph)
```

<a id="sym-1012353"></a>

## UK2Node_Timeline::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 661 · function

```
FText UK2Node_Timeline::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TimelineTooltip", "Timeline node allows values to be keyframed over time.\nDouble click to open timeline editor.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает LOCTEXT("TimelineTooltip", "Timeline node allows values to be keyframed over time.\nDouble click to open timeline editor.")
```

<a id="sym-1012354"></a>

## UK2Node_Timeline::GetToolTipHeading

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 666 · function

```
FText UK2Node_Timeline::GetToolTipHeading() const
```

AST · строки 666–687

```
668 Объявляет — const FText ExistingHeading = Super::GetToolTipHeading();
670 Если (bReplicated)
672   Объявляет — const FText ReplicatedLabel = LOCTEXT("ReplicatedTimelineComponent", "Replicated");
675   Если (ExistingHeading.IsEmpty())
677     Возвращает ReplicatedLabel
680   Иначе
682     Возвращает FText::Format(LOCTEXT("UK2Node_Timeline_GetToolTipHeading", "{0}\n{1}"), {ReplicatedLabel, ExistingHeading })
686 Возвращает ExistingHeading
```

<a id="sym-1012355"></a>

## UK2Node_Timeline::GetCornerIcon

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 689 · function

```
FName UK2Node_Timeline::GetCornerIcon() const
```

AST · строки 689–696

```
691 Если (bReplicated)
693   Возвращает TEXT("Graph.Replication.Replicated")
695 Возвращает Super::GetCornerIcon()
```

<a id="sym-1012356"></a>

## UK2Node_Timeline::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 698 · function

```
FSlateIcon UK2Node_Timeline::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 698–702

```
700 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Timeline_16x");
701 Возвращает Icon
```

<a id="sym-1012357"></a>

## UK2Node_Timeline::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 704 · function

```
UObject * UK2Node_Timeline::GetJumpTargetForDoubleClick() const
```

AST · строки 704–710

```
706 Объявляет — UBlueprint* Blueprint = GetBlueprint();
707 Вызывает check(Blueprint)
708 Объявляет — UTimelineTemplate* Timeline = Blueprint->FindTimelineTemplateByVariableName(TimelineName);
709 Возвращает Timeline
```

<a id="sym-1012358"></a>

## UK2Node_Timeline::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 712 · function

```
FString UK2Node_Timeline::GetDocumentationExcerptName() const
```

Возвращает результат TEXT с аргументами "UK2Node_Timeline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает TEXT("UK2Node_Timeline")
```

<a id="sym-1012359"></a>

## UK2Node_Timeline::GetNodeAttributes

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 717 · function

```
void UK2Node_Timeline::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

AST · строки 717–722

```
719 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Type" ), TEXT( "TimeLine" ) ))
720 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Class" ), GetClass()->GetName() ))
721 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Name" ), GetName() ))
```

<a id="sym-1012360"></a>

## UK2Node_Timeline::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 724 · function

```
void UK2Node_Timeline::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 724–760

```
730 Объявляет — UClass* ActionKey = GetClass();
735 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
737   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
738   Вызывает check(NodeSpawner != nullptr)
740   Объявляет — auto CustomizeTimelineNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode) { UK2Node_Timeline* TimelineNode = CastChecked<UK2Node_Timeline>(NewNode); UBlueprint* Blueprint = TimelineNode->GetBlueprint(); if (Blueprint != nullptr) { TimelineNode->TimelineName = FBlueprintEditorUtils::FindUniqueTimelineName(Blueprint); if (!bIsTemplateNode && FBlueprintEditorUtils::AddNewTimeline(Blueprint, TimelineNode->TimelineName)) { // clear off any existing error message now that the timeline has been added TimelineNode->ErrorMsg.Empty(); TimelineNode->bHasCompilerMessage = false; } } };
757   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeTimelineNodeLambda)
758   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012361"></a>

## UK2Node_Timeline::GetMenuActions::__anonf11577850202

Source/Editor/BlueprintGraph/Private/K2Node_Timeline.cpp, строка 741 · function

```
UK2Node_Timeline::GetMenuActions::__anonf11577850202(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 741–755

```
740 Захват лямбды — []
742 Объявляет — UK2Node_Timeline* TimelineNode = CastChecked<UK2Node_Timeline>(NewNode);
744 Объявляет — UBlueprint* Blueprint = TimelineNode->GetBlueprint();
745 Если (Blueprint != nullptr)
747   Записывает в TimelineNode->TimelineName значение FBlueprintEditorUtils::FindUniqueTimelineName(Blueprint)
748   Если (!bIsTemplateNode && FBlueprintEditorUtils::AddNewTimeline(Blueprint, TimelineNode->TimelineName))
751     Вызывает TimelineNode->ErrorMsg.Empty()
752     Записывает в TimelineNode->bHasCompilerMessage значение false
```

<a id="sym-1012362"></a>

## UK2Node_Tunnel::UK2Node_Tunnel

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 45 · function

```
UK2Node_Tunnel::UK2Node_Tunnel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–49

```
46 Инициализирует — : Super(ObjectInitializer)
48 Записывает в bIsEditable значение true
```

<a id="sym-1012363"></a>

## UK2Node_Tunnel::DestroyNode

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 51 · function

```
void UK2Node_Tunnel::DestroyNode()
```

AST · строки 51–65

```
53 Если (InputSinkNode != nullptr)
55   Записывает в InputSinkNode->OutputSourceNode значение nullptr
58 Если (OutputSourceNode != nullptr)
60   Записывает в OutputSourceNode->InputSinkNode значение nullptr
64 Вызывает Super::DestroyNode()
```

<a id="sym-1012364"></a>

## UK2Node_Tunnel::PostPasteNode

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 67 · function

```
void UK2Node_Tunnel::PostPasteNode()
```

Передаёт управление Super::PostPasteNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–71

```
69 Вызывает Super::PostPasteNode()
```

<a id="sym-1012365"></a>

## UK2Node_Tunnel::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 73 · function

```
FText UK2Node_Tunnel::GetTooltipText() const
```

AST · строки 73–87

```
75 Если (bCanHaveInputs && !bCanHaveOutputs)
77   Возвращает NSLOCTEXT("K2Node", "OutputTunnelTooltip", "Outputs from this graph")
79 Иначе
79   Если (!bCanHaveInputs && bCanHaveOutputs)
81     Возвращает NSLOCTEXT("K2Node", "InputTunnelTooltip", "Inputs into this graph")
83   Иначе
85     Возвращает NSLOCTEXT("K2Node", "TunnelConnectionTooltip", "Tunnel Connection")
```

<a id="sym-1012366"></a>

## UK2Node_Tunnel::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 89 · function

```
FText UK2Node_Tunnel::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 89–103

```
91 Если (bCanHaveInputs && !bCanHaveOutputs)
93   Возвращает NSLOCTEXT("K2Node", "OutputTunnelTitle", "Outputs")
95 Иначе
95   Если (!bCanHaveInputs && bCanHaveOutputs)
97     Возвращает NSLOCTEXT("K2Node", "InputTunnelTitle", "Inputs")
99   Иначе
101     Возвращает NSLOCTEXT("K2Node", "TunnelConnectionTitle", "Tunnel Connection")
```

<a id="sym-1012367"></a>

## UK2Node_Tunnel::CreateUniquePinName

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 105 · function

```
FName UK2Node_Tunnel::CreateUniquePinName(FName InSourcePinName) const
```

AST · строки 105–130

```
107 Если (GetClass() == UK2Node_Tunnel::StaticClass())
110   Объявляет — TWeakObjectPtr<UK2Node_EditablePinBase> TunnelEntry;
111   Объявляет — TWeakObjectPtr<UK2Node_EditablePinBase> TunnelResult;
112   Вызывает FBlueprintEditorUtils::GetEntryAndResultNodes(GetGraph(), TunnelEntry, TunnelResult)
114   Если (TunnelEntry.IsValid() && TunnelResult.IsValid())
116     Объявляет — FName PinName(InSourcePinName);
118     Объявляет — int32 Index = 1;
119     Цикл с условием — while (TunnelEntry.Get()->FindPin(PinName) != nullptr || TunnelResult.Get()->FindPin(PinName) != nullptr)
121       Операция — ++Index
122       Записывает в PinName значение *FString::Printf(TEXT("%s%d"),*InSourcePinName.ToString(), Index)
125     Возвращает PinName
129 Возвращает Super::CreateUniquePinName(InSourcePinName)
```

<a id="sym-1012368"></a>

## UK2Node_Tunnel::CanUserDeleteNode

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 132 · function

```
bool UK2Node_Tunnel::CanUserDeleteNode() const
```

AST · строки 132–149

```
136 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(this))
138   Объявляет — const bool bIsExactlyTunnel = (GetClass() == UK2Node_Tunnel::StaticClass());
139   Объявляет — const bool bIsTopLevelGraph = (GetGraph()->GetOuter() == Blueprint);
140   Объявляет — const bool bIsLibraryProject = (Blueprint->BlueprintType == BPTYPE_MacroLibrary);
141   Объявляет — const bool bIsLocalMacro = Blueprint->MacroGraphs.Contains(GetGraph());
142   Если (bIsExactlyTunnel && bIsTopLevelGraph && !bIsLibraryProject && !bIsLocalMacro)
144     Возвращает true
148 Возвращает false
```

<a id="sym-1012369"></a>

## UK2Node_Tunnel::CanDuplicateNode

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 151 · function

```
bool UK2Node_Tunnel::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–154

```
153 Возвращает true
```

<a id="sym-1012370"></a>

## UK2Node_Tunnel::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 156 · function

```
bool UK2Node_Tunnel::IsNodeSafeToIgnore() const
```

AST · строки 156–167

```
159 Объявляет — int32 NumConnections = 0;
160 Цикл — for (int32 BoundaryPinIndex = 0; BoundaryPinIndex < Pins.Num(); ++BoundaryPinIndex)
162   Объявляет — UEdGraphPin* BoundaryPin = Pins[BoundaryPinIndex];
163   Обновляет NumConnections операцией += с BoundaryPin->LinkedTo.Num()
166 Возвращает NumConnections == 0
```

<a id="sym-1012371"></a>

## UK2Node_Tunnel::DrawNodeAsExit

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 169 · function

```
bool UK2Node_Tunnel::DrawNodeAsExit() const
```

AST · строки 169–172

```
171 Возвращает (bCanHaveInputs && !bCanHaveOutputs)
```

<a id="sym-1012372"></a>

## UK2Node_Tunnel::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 174 · function

```
bool UK2Node_Tunnel::DrawNodeAsEntry() const
```

AST · строки 174–177

```
176 Возвращает (!bCanHaveInputs && bCanHaveOutputs)
```

<a id="sym-1012373"></a>

## UK2Node_Tunnel::GetInputSink

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 179 · function

```
UK2Node_Tunnel * UK2Node_Tunnel::GetInputSink() const
```

AST · строки 179–182

```
181 Возвращает InputSinkNode
```

<a id="sym-1012374"></a>

## UK2Node_Tunnel::GetOutputSource

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 184 · function

```
UK2Node_Tunnel * UK2Node_Tunnel::GetOutputSource() const
```

AST · строки 184–187

```
186 Возвращает OutputSourceNode
```

<a id="sym-1012375"></a>

## UK2Node_Tunnel::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 189 · function

```
bool UK2Node_Tunnel::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

AST · строки 189–209

```
191 Объявляет — bool bResult = true;
193 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Exec && !CanModifyExecutionWires())
195   Записывает в OutErrorMessage значение LOCTEXT("MultipleExecPinError", "Cannot support more exec pins!")
196   Записывает в bResult значение false
198 Иначе
198   Если (InDesiredDirection == EGPD_Input && !bCanHaveInputs)
200     Записывает в OutErrorMessage значение LOCTEXT("AddTunnelInputPinError", "Cannot add input pins to entry node!")
201     Записывает в bResult значение false
203   Иначе
203     Если (InDesiredDirection == EGPD_Output && !bCanHaveOutputs)
205       Записывает в OutErrorMessage значение LOCTEXT("AddTunnelOutputPinError", "Cannot add output pins to entry node!")
206       Записывает в bResult значение false
208 Возвращает bResult
```

<a id="sym-1012376"></a>

## UK2Node_Tunnel::ClearCachedBlueprintData

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 211 · function

```
void UK2Node_Tunnel::ClearCachedBlueprintData(UBlueprint * Blueprint)
```

Выполняет присваивание MetaData.HasLatentFunctions из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–215

```
214 Записывает в MetaData.HasLatentFunctions значение INDEX_NONE
```

<a id="sym-1012377"></a>

## UK2Node_Tunnel::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 217 · function

```
void UK2Node_Tunnel::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 217–225

```
219 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
221 Если (PinValidityCheck::bDisplayInvalidPinWarning)
223   Вызывает FBlueprintEditorUtils::ValidatePinConnections(this, MessageLog)
```

<a id="sym-1012378"></a>

## UK2Node_Tunnel::FixupPinStringDataReferences

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 227 · function

```
void UK2Node_Tunnel::FixupPinStringDataReferences(FArchive * SavingArchive)
```

AST · строки 227–234

```
229 Вызывает Super::FixupPinStringDataReferences(SavingArchive)
230 Если (SavingArchive)
232   Вызывает UpdateUserDefinedPinDefaultValues()
```

<a id="sym-1012379"></a>

## UK2Node_Tunnel::CreatePinFromUserDefinition

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 236 · function

```
UEdGraphPin * UK2Node_Tunnel::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

AST · строки 236–269

```
239 Объявляет — EEdGraphPinDirection Direction = bCanHaveInputs ? EGPD_Input : EGPD_Output;
242 Если ( (bCanHaveInputs && NewPinInfo->DesiredPinDirection == EGPD_Input) || (bCanHaveOutputs && NewPinInfo->DesiredPinDirection == EGPD_Output) )
244   Записывает в Direction значение NewPinInfo->DesiredPinDirection
247 Объявляет — const UEdGraphSchema_K2* const Schema = GetDefault<UEdGraphSchema_K2>();
248 Объявляет — UEdGraphPin* Result = CreatePin(Direction, NewPinInfo->PinType, NewPinInfo->PinName);
249 Вызывает Schema->SetPinAutogeneratedDefaultValue(Result, NewPinInfo->PinDefaultValue)
252 Объявляет — UEdGraphNode* TargetNode = (InputSinkNode ? InputSinkNode : OutputSourceNode);
253 Если (Cast<UK2Node_Composite>(TargetNode) || Cast<UK2Node_MacroInstance>(TargetNode))
255   Объявляет — UEdGraphPin* HasPinAlready = TargetNode->FindPin(Result->PinName);
256   Если (HasPinAlready == nullptr)
258     Вызывает TargetNode->CreatePin(UEdGraphPin::GetComplementaryDirection(Direction), NewPinInfo->PinType, NewPinInfo->PinName)
261 Иначе
261   Если (UK2Node_Tunnel* TunnelNode = Cast<UK2Node_Tunnel>((Direction == EGPD_Input) ? InputSinkNode : OutputSourceNode))
263     Вызывает TunnelNode->CreateUserDefinedPin(NewPinInfo->PinName, NewPinInfo->PinType, UEdGraphPin::GetComplementaryDirection(Direction))
268 Возвращает Result
```

<a id="sym-1012380"></a>

## UK2Node_Tunnel::ModifyUserDefinedPinDefaultValue

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 271 · function

```
bool UK2Node_Tunnel::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

AST · строки 271–281

```
273 Если (Super::ModifyUserDefinedPinDefaultValue(PinInfo, NewDefaultValue))
275   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
276   Вызывает K2Schema->HandleParameterDefaultValueChanged(this)
278   Возвращает true
280 Возвращает false
```

<a id="sym-1012381"></a>

## UK2Node_Tunnel::ShouldDoSmartWildcardInference

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 283 · function

```
bool UK2Node_Tunnel::ShouldDoSmartWildcardInference()
```

AST · строки 283–287

```
285 Объявляет — static const FBoolConfigValueHelper bUseSimpleWildcardInference(TEXT("Blueprints"), TEXT("bUseSimpleWildcardInference"), GEngineIni);
286 Возвращает !bUseSimpleWildcardInference
```

<a id="sym-1012382"></a>

## UK2Node_Tunnel::CanModifyExecutionWires

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 289 · function

```
bool UK2Node_Tunnel::CanModifyExecutionWires()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–292

```
291 Возвращает true
```

<a id="sym-1012383"></a>

## UK2Node_Tunnel::RenameUserDefinedPinImpl

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 294 · function

```
ERenamePinResult UK2Node_Tunnel::RenameUserDefinedPinImpl(const FName OldName,const FName NewName,bool bTest)
```

AST · строки 294–315

```
296 Объявляет — const ERenamePinResult ThisNodeResult = Super::RenameUserDefinedPinImpl(OldName, NewName, bTest);
297 Если (ERenamePinResult::ERenamePinResult_NameCollision == ThisNodeResult)
299   Возвращает ERenamePinResult::ERenamePinResult_NameCollision
303 Объявляет — ERenamePinResult TargetNodeResult = ERenamePinResult::ERenamePinResult_Success;
304 Объявляет — UEdGraphNode* TargetNode = ((InputSinkNode != nullptr) ? InputSinkNode : OutputSourceNode);
305 Если (UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(TargetNode))
307   Записывает в TargetNodeResult значение CompositeNode->RenameUserDefinedPin(OldName, NewName, bTest)
309 Если (ERenamePinResult::ERenamePinResult_NameCollision == TargetNodeResult)
311   Возвращает ERenamePinResult::ERenamePinResult_NameCollision
314 Возвращает FMath::Min<ERenamePinResult>(ThisNodeResult, TargetNodeResult)
```

<a id="sym-1012384"></a>

## UK2Node_Tunnel::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 317 · function

```
UObject * UK2Node_Tunnel::GetJumpTargetForDoubleClick() const
```

AST · строки 317–327

```
320 Объявляет — UEdGraphNode* TargetNode = GetOutputSource();
321 Если (TargetNode == nullptr)
323   Записывает в TargetNode значение GetInputSink()
326 Возвращает TargetNode
```

<a id="sym-1012385"></a>

## UK2Node_Tunnel::CacheWildcardPins

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 329 · function

```
void UK2Node_Tunnel::CacheWildcardPins()
```

AST · строки 329–355

```
331 Вызывает WildcardPins.Reset()
333 Объявляет — const bool bSupportMapWildcards = ShouldDoSmartWildcardInference();
334 Если (bSupportMapWildcards)
336   Перебор — for (UEdGraphPin* Pin : Pins)
338     Если (FWildcardNodeUtils::HasAnyWildcards(Pin))
340       Вызывает WildcardPins.Add(Pin)
344 Иначе
346   Перебор — for (UEdGraphPin* Pin : Pins)
349     Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
351       Вызывает WildcardPins.Add(Pin)
```

<a id="sym-1012386"></a>

## UK2Node_Tunnel::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 357 · function

```
void UK2Node_Tunnel::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 357–423

```
359 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
363 Объявляет — bool bAllWildcardsAreUnlinked = true;
364 Перебор — for (UEdGraphPin* Pin : WildcardPins)
368   Перебор — for (UEdGraphPin* OldPin : OldPins)
370     Если (OldPin->PinName == Pin->PinName)
372       Объявляет — TFunction<bool(UEdGraphPin*)> IsPinLinked = [&IsPinLinked](UEdGraphPin* InPin) { if (InPin->LinkedTo.Num() > 0) { return true; } for (UEdGraphPin* SubPin : InPin->SubPins) { if (IsPinLinked(SubPin)) { return true; } } return false; };
387       Если (IsPinLinked(OldPin))
389         Записывает в bAllWildcardsAreUnlinked значение false
390         Выходит из ближайшего цикла или switch — break;
394   Если (bAllWildcardsAreUnlinked == false)
396     Выходит из ближайшего цикла или switch — break;
400 Если (bAllWildcardsAreUnlinked == false)
402   Объявляет — const bool bSupportMapWildcards = ShouldDoSmartWildcardInference();
404   Перебор — for (UEdGraphPin* const Pin : WildcardPins)
407     Если ((bSupportMapWildcards && FWildcardNodeUtils::HasAnyWildcards(Pin)) || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
411       Перебор — for (UEdGraphPin const* const OldPin : OldPins)
413         Если (OldPin->PinName == Pin->PinName)
415           Записывает в Pin->PinType значение OldPin->PinType
416           Выходит из ближайшего цикла или switch — break;
422 Вызывает PostFixupAllWildcardPins(bAllWildcardsAreUnlinked)
```

<a id="sym-1012387"></a>

## UK2Node_Tunnel::ReallocatePinsDuringReconstruction::__anon998b54040102

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 373 · function

```
UK2Node_Tunnel::ReallocatePinsDuringReconstruction::__anon998b54040102(UEdGraphPin* InPin)
```

Лямбда AST · строки 373–386

```
372 Захват лямбды — [&IsPinLinked]
374 Если (InPin->LinkedTo.Num() > 0)
376   Возвращает true
378 Перебор — for (UEdGraphPin* SubPin : InPin->SubPins)
380   Если (IsPinLinked(SubPin))
382     Возвращает true
385 Возвращает false
```

<a id="sym-1012388"></a>

## UK2Node_Tunnel::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Private/K2Node_Tunnel.cpp, строка 425 · function

```
bool UK2Node_Tunnel::IsCompatibleWithGraph(const UEdGraph * InGraph) const
```

AST · строки 425–445

```
427 Объявляет — const bool bIsEntryOrExit = bCanHaveInputs != bCanHaveOutputs;
430 Если (bIsEntryOrExit)
432   Объявляет — TArray<UK2Node_Tunnel*> Tunnels;
433   Вызывает InGraph->GetNodesOfClass<UK2Node_Tunnel>(Tunnels)
435   Перебор — for (UK2Node_Tunnel* Node : Tunnels)
437     Если (Node->bCanHaveInputs == bCanHaveInputs && Node->bCanHaveOutputs == bCanHaveOutputs)
439       Возвращает false
444 Возвращает Super::IsCompatibleWithGraph(InGraph)
```

<a id="sym-1012389"></a>

## FKCHandler_TunnelBoundary::FKCHandler_TunnelBoundary

Source/Editor/BlueprintGraph/Private/K2Node_TunnelBoundary.cpp, строка 24 · function

```
FKCHandler_TunnelBoundary::FKCHandler_TunnelBoundary(FKismetCompilerContext & InCompilerContext)
```

AST · строки 24–27

```
25 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
26 Пустое тело функции.
```

<a id="sym-1012390"></a>

## FKCHandler_TunnelBoundary::Compile

Source/Editor/BlueprintGraph/Private/K2Node_TunnelBoundary.cpp, строка 29 · function

```
void FKCHandler_TunnelBoundary::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

Передаёт управление GenerateSimpleThenGoto с аргументами Context, *Node. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
32 Вызывает GenerateSimpleThenGoto(Context, *Node)
```

<a id="sym-1012391"></a>

## UK2Node_TunnelBoundary::UK2Node_TunnelBoundary

Source/Editor/BlueprintGraph/Private/K2Node_TunnelBoundary.cpp, строка 37 · function

```
UK2Node_TunnelBoundary::UK2Node_TunnelBoundary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–41

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-1012392"></a>

## UK2Node_TunnelBoundary::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_TunnelBoundary.cpp, строка 43 · function

```
FText UK2Node_TunnelBoundary::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 43–63

```
45 Объявляет — FFormatNamedArguments Args;
46 Вызывает Args.Add(TEXT("BaseName"), FText::FromName(BaseName))
47 Выбор ветви — switch (TunnelBoundaryType)
49   Ветка ETunnelBoundaryType::EntrySite
50     Вызывает Args.Add(TEXT("TunnelBoundaryType"), FText::FromString(TEXT("Tunnel Entry Site")))
51     Выходит из ближайшего цикла или switch — break;
53   Ветка ETunnelBoundaryType::InputSite
54     Вызывает Args.Add(TEXT("TunnelBoundaryType"), FText::FromString(TEXT("Tunnel Input Site")))
55     Выходит из ближайшего цикла или switch — break;
57   Ветка ETunnelBoundaryType::OutputSite
58     Вызывает Args.Add(TEXT("TunnelBoundaryType"), FText::FromString(TEXT("Tunnel Output Site")))
59     Выходит из ближайшего цикла или switch — break;
62 Возвращает FText::Format(LOCTEXT("UK2Node_TunnelBoundary_FullTitle", "{BaseName} - {TunnelBoundaryType}"), Args)
```

<a id="sym-1012393"></a>

## UK2Node_TunnelBoundary::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_TunnelBoundary.cpp, строка 65 · function

```
FNodeHandlingFunctor * UK2Node_TunnelBoundary::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 65–68

```
67 Возвращает new FKCHandler_TunnelBoundary(CompilerContext)
```

<a id="sym-1012394"></a>

## UK2Node_TunnelBoundary::SetNodeAttributes

Source/Editor/BlueprintGraph/Private/K2Node_TunnelBoundary.cpp, строка 70 · function

```
void UK2Node_TunnelBoundary::SetNodeAttributes(const UK2Node_Tunnel * SourceNode)
```

AST · строки 70–97

```
72 Если (const UK2Node_MacroInstance* MacroInstance = Cast<UK2Node_MacroInstance>(SourceNode))
75   Объявляет — const UEdGraph* TunnelGraph = MacroInstance->GetMacroGraph();
76   Записывает в BaseName значение TunnelGraph ? TunnelGraph->GetFName() : NAME_None
77   Записывает в TunnelBoundaryType значение ETunnelBoundaryType::EntrySite
79 Иначе
79   Если (const UK2Node_Composite* CompositeInstance = Cast<UK2Node_Composite>(SourceNode))
82     Объявляет — const UEdGraph* TunnelGraph = CompositeInstance->BoundGraph;
83     Записывает в BaseName значение TunnelGraph ? TunnelGraph->GetFName() : NAME_None
84     Записывает в TunnelBoundaryType значение ETunnelBoundaryType::EntrySite
86   Иначе
86     Если (SourceNode)
89       Вызывает SetNodeAttributes(SourceNode->bCanHaveOutputs ? SourceNode->GetOutputSource() : SourceNode->GetInputSink())
90       Записывает в TunnelBoundaryType значение SourceNode->bCanHaveInputs ? ETunnelBoundaryType::OutputSite : ETunnelBoundaryType::InputSite
92     Иначе
94       Записывает в BaseName значение NAME_None
95       Записывает в TunnelBoundaryType значение ETunnelBoundaryType::Unknown
```

<a id="sym-1012395"></a>

## UK2Node_Variable::UK2Node_Variable

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 53 · function

```
UK2Node_Variable::UK2Node_Variable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 53–56

```
54 Инициализирует — : Super(ObjectInitializer)
55 Пустое тело функции.
```

<a id="sym-1012396"></a>

## UK2Node_Variable::Serialize

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 58 · function

```
void UK2Node_Variable::Serialize(FArchive & Ar)
```

AST · строки 58–87

```
60 Вызывает Super::Serialize(Ar)
63 Если (Ar.IsLoading())
65   Если (Ar.UEVer() < VER_UE4_VARK2NODE_USE_MEMBERREFSTRUCT)
68     Вызывает VariableReference.SetDirect(VariableName_DEPRECATED, FGuid(), VariableSourceClass_DEPRECATED, bSelfContext_DEPRECATED)
71   Если (Ar.UEVer() < VER_UE4_K2NODE_VAR_REFERENCEGUIDS)
73     Объявляет — FGuid VarGuid;
76     Если (!VariableReference.IsLocalScope())
78       Объявляет — const bool bSelf = VariableReference.IsSelfContext();
79       Объявляет — UClass* MemberParentClass = VariableReference.GetMemberParentClass(nullptr);
80       Если (UBlueprint::GetGuidFromClassByFieldName<FProperty>(bSelf? *GetBlueprint()->GeneratedClass : MemberParentClass, VariableReference.GetMemberName(), VarGuid))
82         Вызывает VariableReference.SetDirect(VariableReference.GetMemberName(), VarGuid, bSelf ? nullptr : MemberParentClass, bSelf)
```

<a id="sym-1012397"></a>

## UK2Node_Variable::SetFromProperty

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 89 · function

```
void UK2Node_Variable::SetFromProperty(const FProperty * Property,bool bSelfContext,UClass * OwnerClass)
```

AST · строки 89–93

```
91 Записывает в SelfContextInfo значение bSelfContext ? ESelfContextInfo::Unspecified : ESelfContextInfo::NotSelfContext
92 Вызывает VariableReference.SetFromField<FProperty>(Property, bSelfContext, OwnerClass)
```

<a id="sym-1012398"></a>

## UK2Node_Variable::CreatePinForVariable

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 95 · function

```
bool UK2Node_Variable::CreatePinForVariable(EEdGraphPinDirection Direction,FName InPinName)
```

AST · строки 95–142

```
97 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
99 Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
102 Если (!VariableReference.IsSelfContext())
104   Объявляет — UClass* VariableClass = VariableReference.GetMemberParentClass(GetBlueprint()->GeneratedClass);
105   Если (UBlueprintGeneratedClass* BpClassOwner = Cast<UBlueprintGeneratedClass>(VariableClass))
111     Объявляет — UBlueprint* VariableBlueprint = CastChecked<UBlueprint>(BpClassOwner->ClassGeneratedBy.Get(), ECastCheckedType::NullAllowed);
112     Если (VariableBlueprint)
114       Если (FProperty* SkelProperty = GetPropertyForVariableFromSkeleton())
116         Записывает в VariableProperty значение SkelProperty
122 Если (VariableProperty != nullptr)
124   Объявляет — const FName PinName = InPinName.IsNone() ? GetVarName() : InPinName;
126   Объявляет — UEdGraphPin* VariablePin = CreatePin(Direction, NAME_None, PinName);
127   Если (VariableProperty->IsNative())
129     Записывает в VariablePin->PinFriendlyName значение VariableProperty->GetDisplayNameText()
132   Вызывает K2Schema->ConvertPropertyToPinType(VariableProperty, /*out*/ VariablePin->PinType)
133   Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(VariablePin)
135 Иначе
138   Возвращает false
141 Возвращает true
```

<a id="sym-1012399"></a>

## UK2Node_Variable::CreatePinForSelf

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 144 · function

```
void UK2Node_Variable::CreatePinForSelf()
```

AST · строки 144–215

```
146 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
148 Если (!K2Schema->FindSelfPin(*this, EGPD_Input))
151   Если (!VariableReference.IsLocalScope())
153     Объявляет — bool bSelfTarget = VariableReference.IsSelfContext() && (ESelfContextInfo::NotSelfContext != SelfContextInfo);
154     Объявляет — UClass* MemberParentClass = VariableReference.GetMemberParentClass(GetBlueprintClassFromNode());
155     Объявляет — UClass* TargetClass = MemberParentClass;
157     Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
159     Если (VariableProperty)
161       Объявляет — UClass* PropertyClass = Cast<UClass>(VariableProperty->GetOwner<UObject>());
164       Если (PropertyClass && PropertyClass != TargetClass)
166         Записывает в TargetClass значение PropertyClass
172     Если (bSelfTarget)
174       Если (FProperty* Property = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()))
176         Объявляет — UClass* OwnerClass = Property->GetOwnerClass();
177         Если (OwnerClass)
179           Записывает в TargetClass значение OwnerClass->GetAuthoritativeClass()
181         Иначе
181           Если (TargetClass)
185             Объявляет — UClass* AuthClass = TargetClass->GetAuthoritativeClass();
186             Если (AuthClass->GetSparseClassDataStruct()->IsChildOf(Property->GetOwnerStruct()) )
188               Записывает в TargetClass значение AuthClass
192       Иначе
192         Если (GetBlueprint()->SkeletonGeneratedClass)
194           Записывает в TargetClass значение GetBlueprint()->SkeletonGeneratedClass->GetAuthoritativeClass()
197     Иначе
197       Если (TargetClass && TargetClass->ClassGeneratedBy)
199         Записывает в TargetClass значение TargetClass->GetAuthoritativeClass()
202     Объявляет — UEdGraphPin* TargetPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, TargetClass, UEdGraphSchema_K2::PN_Self);
203     Записывает в TargetPin->PinFriendlyName значение LOCTEXT("Target", "Target")
205     Если (bSelfTarget)
207       Записывает в TargetPin->bHidden значение true
211 Иначе
```

<a id="sym-1012400"></a>

## UK2Node_Variable::RecreatePinForVariable

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 217 · function

```
bool UK2Node_Variable::RecreatePinForVariable(EEdGraphPinDirection Direction,TArray<UEdGraphPin * > & OldPins,FName InPinName)
```

AST · строки 217–251

```
223 Объявляет — const UEdGraphPin* OldVariablePin = nullptr;
224 Объявляет — const FName PinName = InPinName.IsNone() ? GetVarName() : InPinName;
225 Перебор — for (const UEdGraphPin* Pin : OldPins)
227   Если (Pin && PinName == Pin->PinName)
229     Записывает в OldVariablePin значение Pin
230     Выходит из ближайшего цикла или switch — break;
234 Если (nullptr != OldVariablePin)
237   Объявляет — UEdGraphPin* VariablePin = CreatePin(Direction, NAME_None, PinName);
238   Записывает в VariablePin->PinType значение OldVariablePin->PinType
240   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
241   Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(VariablePin)
243   Вызывает Message_Note(*FString::Printf(TEXT("Pin for variable '%s' recreated, but the variable is missing."), *PinName.ToString()))
244   Возвращает true
246 Иначе
248   Вызывает Message_Warn(*FString::Printf(TEXT("RecreatePinForVariable: '%s' pin not found"), *PinName.ToString()))
249   Возвращает false
```

<a id="sym-1012401"></a>

## UK2Node_Variable::GetNodeTitleColor

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 253 · function

```
FLinearColor UK2Node_Variable::GetNodeTitleColor() const
```

AST · строки 253–267

```
255 Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
256 Если (VariableProperty)
258   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
260   Объявляет — FEdGraphPinType VariablePinType;
261   Вызывает K2Schema->ConvertPropertyToPinType(VariableProperty, VariablePinType)
263   Возвращает K2Schema->GetPinTypeColor(VariablePinType)
266 Возвращает FLinearColor::White
```

<a id="sym-1012402"></a>

## UK2Node_Variable::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 269 · function

```
FString UK2Node_Variable::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

AST · строки 269–288

```
272 Если (EnumHasAnyFlags(InFlags, EGetFindReferenceSearchStringFlags::UseSearchSyntax) || EnumHasAnyFlags(InFlags, EGetFindReferenceSearchStringFlags::Legacy))
274   Если (VariableReference.IsLocalScope())
277     Возвращает VariableReference.GetReferenceSearchString(nullptr)
279   Иначе
279     Если (FProperty* VariableProperty = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()))
282       Возвращает VariableReference.GetReferenceSearchString(VariableProperty->GetOwnerClass())
287 Возвращает FString::Printf(TEXT("\"%s\""), *VariableReference.GetMemberName().ToString())
```

<a id="sym-1012403"></a>

## UK2Node_Variable::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 290 · function

```
UK2Node::ERedirectType UK2Node_Variable::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 290–441

```
292 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
293 Если ( OldPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec )
295   Возвращает Super::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex)
298 Объявляет — const bool bPinNamesMatch = (OldPin->PinName == NewPin->PinName);
299 Объявляет — const bool bCanMatchSelfs = bPinNamesMatch || ((OldPin->PinName == UEdGraphSchema_K2::PN_Self) && (NewPin->PinName == UEdGraphSchema_K2::PN_Self));
300 Объявляет — const bool bTheSameDirection = (NewPin->Direction == OldPin->Direction);
302 Объявляет — const bool bNewPinIsObject = (NewPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object);
303 Объявляет — const bool bNewPinIsInterface = (NewPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface);
304 Объявляет — const bool bNewIsClass = (NewPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Class);
305 Объявляет — const bool bNewPinIsObjectType = bNewPinIsObject || bNewPinIsInterface || bNewIsClass ;
311 Объявляет — const FEdGraphPinType& InputType = (OldPin->Direction == EGPD_Output) ? OldPin->PinType : NewPin->PinType;
312 Объявляет — const FEdGraphPinType& OutputType = (OldPin->Direction == EGPD_Output) ? NewPin->PinType : OldPin->PinType;
314 Объявляет — const bool bHasIncompatibleObjectType = bNewPinIsObjectType && !K2Schema->ArePinTypesCompatible(OutputType, InputType) ;
319 Если (bCanMatchSelfs && bTheSameDirection)
333   Если (NewPin->ParentPin)
336     Если (OldPin->ParentPin == nullptr)
338       Возвращает ERedirectType_None
343     Объявляет — const UEdGraphPin* ParentmostNewPin = NewPin;
344     Объявляет — const UEdGraphPin* ParentmostOldPin = OldPin;
346     Цикл с условием — while (ParentmostNewPin->ParentPin)
348       Если (ParentmostOldPin->ParentPin == nullptr)
350         Возвращает ERedirectType_None
352       Записывает в ParentmostNewPin значение ParentmostNewPin->ParentPin
353       Записывает в ParentmostOldPin значение ParentmostOldPin->ParentPin
356     Если (ParentmostOldPin->ParentPin)
358       Возвращает ERedirectType_None
362     Объявляет — FName NewPinPropertyName = FName(*NewPin->PinName.ToString().RightChop(ParentmostNewPin->PinName.ToString().Len() + 1));
363     Объявляет — FName OldPinPropertyName = FName(*OldPin->PinName.ToString().RightChop(ParentmostOldPin->PinName.ToString().Len() + 1));
365     Если (!DoesRenamedVariableMatch(OldPinPropertyName, NewPinPropertyName, Cast<UStruct>(NewPin->ParentPin->PinType.PinSubCategoryObject.Get())))
367       Возвращает ERedirectType_None
370     Возвращает ERedirectType_Name
372   Иначе
372     Если (bHasIncompatibleObjectType)
377       Если ( bPinNamesMatch && (bNewPinIsObject || bNewPinIsInterface) && (NewPin->PinType.PinSubCategoryObject == nullptr) )
382         Объявляет — UBlueprintGeneratedClass* TypeClass = Cast<UBlueprintGeneratedClass>(OldPin->PinType.PinSubCategoryObject.Get());
383         Если (TypeClass && TypeClass->ClassGeneratedBy && TypeClass->ClassGeneratedBy->HasAnyFlags(RF_BeingRegenerated))
385           Объявляет — UEdGraphPin* NonConstNewPin = (UEdGraphPin*)NewPin;
386           Записывает в NonConstNewPin->PinType.PinSubCategoryObject значение OldPin->PinType.PinSubCategoryObject.Get()
387           Возвращает ERedirectType_Name
396       Иначе
396         Если (bNewPinIsObject && K2Schema->ArePinTypesCompatible(InputType, OutputType))
398           Объявляет — bool bLinksCompatible = (OldPin->LinkedTo.Num() > 0) && (OldPin->DefaultObject == nullptr);
399           Перебор — for (UEdGraphPin* OldLink : OldPin->LinkedTo)
401             Объявляет — const FEdGraphPinType& LinkInputType = (OldPin->Direction == EGPD_Input) ? NewPin->PinType : OldLink->PinType;
402             Объявляет — const FEdGraphPinType& LinkOutputType = (OldPin->Direction == EGPD_Input) ? OldLink->PinType : NewPin->PinType;
404             Если (!K2Schema->ArePinTypesCompatible(LinkOutputType, LinkInputType))
406               Записывает в bLinksCompatible значение false
407               Выходит из ближайшего цикла или switch — break;
411           Если (bLinksCompatible)
413             Возвращает ERedirectType_Name
416         Иначе
418           Объявляет — const UClass* PSCOClass = Cast<UClass>(OldPin->PinType.PinSubCategoryObject.Get());
419           Объявляет — const bool bOldIsBlueprint = PSCOClass && PSCOClass->IsChildOf(UBlueprint::StaticClass());
422           Если (bNewIsClass && bOldIsBlueprint)
424             Объявляет — UEdGraphPin* OldPinNonConst = (UEdGraphPin*)OldPin;
425             Записывает в OldPinNonConst->PinName значение NewPin->PinName
426             Возвращает ERedirectType_Name
430     Иначе
436       Возвращает ERedirectType_Name
440 Возвращает ERedirectType_None
```

<a id="sym-1012404"></a>

## UK2Node_Variable::GetVariableSourceClass

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 443 · function

```
UClass * UK2Node_Variable::GetVariableSourceClass() const
```

AST · строки 443–447

```
445 Объявляет — UClass* Result = VariableReference.GetMemberParentClass(GetBlueprintClassFromNode());
446 Возвращает Result
```

<a id="sym-1012405"></a>

## UK2Node_Variable::GetPropertyForVariable_Internal

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 449 · function

```
FProperty * UK2Node_Variable::GetPropertyForVariable_Internal(UClass * OwningClass) const
```

AST · строки 449–468

```
451 Объявляет — const FName VarName = GetVarName();
453 Объявляет — FProperty* VariableProperty = VariableReference.ResolveMember<FProperty>(OwningClass);
456 Если (VariableProperty != nullptr)
458   Объявляет — UEdGraphPin* VariablePin = FindPin(VarName);
461   Если (VariablePin && VarName != GetVarName())
463     Записывает в VariablePin->PinName значение GetVarName()
467 Возвращает VariableProperty
```

<a id="sym-1012406"></a>

## UK2Node_Variable::GetPropertyForVariable

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 470 · function

```
FProperty * UK2Node_Variable::GetPropertyForVariable() const
```

AST · строки 470–482

```
472 Если (!FBlueprintCompilationManager::IsGeneratedClassLayoutReady())
475   Если (FProperty* SkeletonProperty = GetPropertyForVariableFromSkeleton())
477     Возвращает SkeletonProperty
481 Возвращает GetPropertyForVariable_Internal(GetBlueprintClassFromNode())
```

<a id="sym-1012407"></a>

## UK2Node_Variable::GetPinMetaData

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 484 · function

```
FString UK2Node_Variable::GetPinMetaData(FName InPinName,FName InKey)
```

AST · строки 484–505

```
486 Объявляет — FString MetaData;
488 Если (GetVarName() == InPinName)
490   Если (FProperty* VariableProperty = GetPropertyForVariable())
492     Если (const FString* FoundMetaData = VariableProperty->FindMetaData(FBlueprintMetadata::MD_AllowAbstractClasses))
494       Записывает в MetaData значение *FoundMetaData
499 Если (MetaData.IsEmpty())
501   Записывает в MetaData значение Super::GetPinMetaData(InPinName, InKey)
504 Возвращает MetaData
```

<a id="sym-1012408"></a>

## UK2Node_Variable::DoesRenamedVariableMatch

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 507 · function

```
bool UK2Node_Variable::DoesRenamedVariableMatch(FName OldVariableName,FName NewVariableName,UStruct * StructType)
```

AST · строки 507–535

```
509 Если (NewVariableName == OldVariableName)
511   Возвращает true
514 Объявляет — FGuid OldPropertyGuid = FStructureEditorUtils::GetGuidFromPropertyName(OldVariableName);
515 Объявляет — FGuid NewPropertyGuid = FStructureEditorUtils::GetGuidFromPropertyName(NewVariableName);
518 Если (OldPropertyGuid.IsValid() && (OldPropertyGuid == NewPropertyGuid))
520   Возвращает true
524 Если (StructType)
526   Объявляет — FName RedirectedPinName = FProperty::FindRedirectedPropertyName(StructType, OldVariableName);
528   Если (NewVariableName == RedirectedPinName)
530     Возвращает true
534 Возвращает false
```

<a id="sym-1012409"></a>

## UK2Node_Variable::GetPropertyForVariableFromSkeleton

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 537 · function

```
FProperty * UK2Node_Variable::GetPropertyForVariableFromSkeleton() const
```

AST · строки 537–545

```
539 Если (UClass* SkeletonClass = FBlueprintEditorUtils::GetSkeletonClass(VariableReference.GetMemberParentClass(GetBlueprintClassFromNode())))
541   Возвращает GetPropertyForVariable_Internal(SkeletonClass)
544 Возвращает nullptr
```

<a id="sym-1012410"></a>

## UK2Node_Variable::GetValuePin

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 547 · function

```
UEdGraphPin * UK2Node_Variable::GetValuePin() const
```

AST · строки 547–552

```
549 Объявляет — UEdGraphPin* Pin = FindPin(GetVarName());
550 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Output)
551 Возвращает Pin
```

<a id="sym-1012411"></a>

## UK2Node_Variable::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 554 · function

```
void UK2Node_Variable::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 554–595

```
556 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
558 Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
561 Если (VariableProperty == NULL && !VariableReference.IsLocalScope())
563   Если (!VariableReference.IsDeprecated())
565     Объявляет — FString OwnerName;
567     Объявляет — UBlueprint* Blueprint = GetBlueprint();
568     Если (Blueprint != nullptr)
570       Записывает в OwnerName значение Blueprint->GetPathName()
571       Если (UClass* VarOwnerClass = VariableReference.GetMemberParentClass(Blueprint->GeneratedClass))
573         Записывает в OwnerName значение VarOwnerClass->GetPathName()
577     Если (!FKismetCompilerUtilities::IsMissingMemberPotentiallyLoading(Blueprint, VariableReference.GetMemberParentClass()))
579       Объявляет — FString const VarName = VariableReference.GetMemberName().ToString();
581       Объявляет — FText const WarningFormat = LOCTEXT("VariableNotFoundFmt", "Could not find a variable named \"{0}\" in '{1}'.\nMake sure '{2}' has been compiled for @@");
582       Вызывает MessageLog.Warning(*FText::Format(WarningFormat, FText::FromString(VarName), FText::FromString(OwnerName), FText::FromString(OwnerName)).ToString(), this)
585   Иначе
587     Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("VariableDeprecatedFmt", "Variable '{0}' for @@ was deprecated.  Please update it."), FText::FromString(VariableReference.GetMemberName().ToString())).ToString(), this)
591 Если (VariableProperty && (VariableProperty->ArrayDim > 1))
593   Вызывает MessageLog.Warning(*LOCTEXT("StaticArray_Warning", "@@ - the native property is a static array, which is not supported by blueprints").ToString(), this)
```

<a id="sym-1012412"></a>

## UK2Node_Variable::GetIconAndTint

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 597 · function

```
FSlateIcon UK2Node_Variable::GetIconAndTint(FLinearColor & ColorOut) const
```

AST · строки 597–604

```
599 Объявляет — const UStruct* VarScope = VariableReference.IsLocalScope() ? VariableReference.GetMemberScope(GetBlueprintClassFromNode()) : GetVariableSourceClass();
603 Возвращает GetVariableIconAndColor(VarScope, GetVarName(), ColorOut)
```

<a id="sym-1012413"></a>

## UK2Node_Variable::GetVarIconFromPinType

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 606 · function

```
FSlateIcon UK2Node_Variable::GetVarIconFromPinType(const FEdGraphPinType & InPinType,FLinearColor & IconColorOut)
```

AST · строки 606–633

```
608 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
609 Записывает в IconColorOut значение K2Schema->GetPinTypeColor(InPinType)
611 Если (InPinType.IsArray())
613   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.ArrayVariableIcon")
615 Иначе
615   Если (InPinType.IsSet())
617     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.SetVariableIcon")
619   Иначе
619     Если (InPinType.IsMap())
622       Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.MapVariableKeyIcon")
624     Иначе
624       Если (InPinType.PinSubCategoryObject.IsValid())
626         Если (UClass* Class = Cast<UClass>(InPinType.PinSubCategoryObject.Get()))
628           Возвращает FSlateIconFinder::FindIconForClass( Class )
632 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.VariableIcon")
```

<a id="sym-1012414"></a>

## UK2Node_Variable::GetToolTipHeading

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 635 · function

```
FText UK2Node_Variable::GetToolTipHeading() const
```

AST · строки 635–680

```
637 Объявляет — FText Heading = Super::GetToolTipHeading();
640 Объявляет — FText IconTag;
641 Если ( FProperty const* VariableProperty = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()) )
643   Объявляет — const UActorComponent* Component = GetActorComponent(VariableProperty);
644   Объявляет — const bool IsEditorOnly = VariableProperty->HasAnyPropertyFlags(CPF_EditorOnly) || (Component && Component->bIsEditorOnly);
645   Объявляет — const bool IsReplicated = VariableProperty->HasAnyPropertyFlags(CPF_Net) || (Component && Component->GetIsReplicated());
646   Объявляет — const bool IsFunctionParameter = VariableProperty->HasAnyPropertyFlags(CPF_Parm);
647   Объявляет — const bool IsLocalFunctionVariable = !VariableProperty->HasAnyPropertyFlags(CPF_Parm) && VariableReference.IsLocalScope();
648   Объявляет — const UBlueprintEditorSettings* EditorSettings = GetDefault<UBlueprintEditorSettings>();
649   Если (IsEditorOnly && IsReplicated)
651     Записывает в IconTag значение LOCTEXT("ReplicatedEditorOnlyVar", "Editor-Only | Replicated")
653   Иначе
653     Если (IsReplicated)
655       Записывает в IconTag значение LOCTEXT("ReplicatedVar", "Replicated")
657     Иначе
657       Если (IsEditorOnly)
659         Записывает в IconTag значение LOCTEXT("EditorOnlyVar", "Editor-Only")
661       Иначе
661         Если (IsFunctionParameter && EditorSettings->bShowFunctionParameterIcon)
663           Записывает в IconTag значение LOCTEXT("FunctionParameterVar", "Function parameter")
665         Иначе
665           Если (IsLocalFunctionVariable && EditorSettings->bShowFunctionLocalVariableIcon)
667             Записывает в IconTag значение LOCTEXT("LocalFunctionVar", "Function local variable")
671 Если (Heading.IsEmpty())
673   Возвращает IconTag
675 Иначе
675   Если (!IconTag.IsEmpty())
677     Записывает в Heading значение FText::Format(FText::FromString("{0}\n{1}"), IconTag, Heading)
679 Возвращает Heading
```

<a id="sym-1012415"></a>

## UK2Node_Variable::GetNodeAttributes

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 682 · function

```
void UK2Node_Variable::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

AST · строки 682–689

```
684 Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
685 Объявляет — const FString VariableName = VariableProperty ? VariableProperty->GetName() : TEXT( "InvalidVariable" );
686 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Type" ), TEXT( "Variable" ) ))
687 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Class" ), GetClass()->GetName() ))
688 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Name" ), VariableName ))
```

<a id="sym-1012416"></a>

## UK2Node_Variable::HandleVariableRenamed

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 691 · function

```
void UK2Node_Variable::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 691–713

```
693 Объявляет — UClass* const NodeRefClass = VariableReference.GetMemberParentClass(InBlueprint->GeneratedClass);
694 Если (NodeRefClass && NodeRefClass->IsChildOf(InVariableClass) && InOldVarName == GetVarName())
696   Вызывает Modify()
698   Если (VariableReference.IsLocalScope())
700     Вызывает VariableReference.SetLocalMember(InNewVarName, VariableReference.GetMemberScopeName(), VariableReference.GetMemberGuid())
702   Иначе
702     Если (VariableReference.IsSelfContext())
704       Вызывает VariableReference.SetSelfMember(InNewVarName)
706     Иначе
708       Вызывает VariableReference.SetExternalMember(InNewVarName, NodeRefClass)
711   Вызывает RenameUserDefinedPin(InOldVarName, InNewVarName)
```

<a id="sym-1012417"></a>

## UK2Node_Variable::ReplaceReferences

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 715 · function

```
void UK2Node_Variable::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

AST · строки 715–728

```
717 Если (VariableReference.IsLocalScope() || VariableReference.IsSelfContext())
719   Записывает в VariableReference значение InReplacement
721 Иначе
724   Объявляет — FMemberReference Replacement = InReplacement;
725   Объявляет — const FProperty* ResolvedProperty = Replacement.ResolveMember<FProperty>(InBlueprint);
726   Вызывает VariableReference.SetFromField<FProperty>(ResolvedProperty, InReplacementBlueprint->GeneratedClass)
```

<a id="sym-1012418"></a>

## UK2Node_Variable::ReferencesVariable

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 730 · function

```
bool UK2Node_Variable::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

AST · строки 730–744

```
732 Если (InVarName == GetVarName())
734   Если (InScope && VariableReference.GetMemberScopeName() != InScope->GetName())
737     Возвращает false
740   Возвращает true
743 Возвращает false
```

<a id="sym-1012419"></a>

## UK2Node_Variable::GetVariableIconAndColor

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 746 · function

```
FSlateIcon UK2Node_Variable::GetVariableIconAndColor(const UStruct * VarScope,FName VarName,FLinearColor & IconColorOut)
```

AST · строки 746–764

```
748 Если (VarScope != NULL)
750   Объявляет — FProperty* Property = FindFProperty<FProperty>(VarScope, VarName);
751   Если (Property != NULL)
753     Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
755     Объявляет — FEdGraphPinType PinType;
756     Если (K2Schema->ConvertPropertyToPinType(Property, PinType))
758       Возвращает GetVarIconFromPinType(PinType, IconColorOut)
763 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.VariableIcon")
```

<a id="sym-1012420"></a>

## UK2Node_Variable::CheckForErrors

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 767 · function

```
void UK2Node_Variable::CheckForErrors(const UEdGraphSchema_K2 * Schema,FCompilerResultsLog & MessageLog)
```

AST · строки 767–778

```
769 Если (!VariableReference.IsSelfContext() && VariableReference.GetMemberParentClass(GetBlueprintClassFromNode()) != NULL)
772   Объявляет — UEdGraphPin* ContextPin = Schema->FindSelfPin(*this, EGPD_Input);
773   Если ((ContextPin != NULL) && (ContextPin->LinkedTo.Num() == 0) && (ContextPin->DefaultObject == NULL))
775     Вызывает MessageLog.Error(*LOCTEXT("VarNodeError_InvalidVarTarget", "Variable node @@ uses an invalid target.  It may depend on a node that is not connected to the execution chain, and got purged.").ToString(), this)
```

<a id="sym-1012421"></a>

## UK2Node_Variable::ReconstructNode

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 780 · function

```
void UK2Node_Variable::ReconstructNode()
```

AST · строки 780–837

```
783 Объявляет — UClass* const VarClass = GetVariableSourceClass();
784 Если (VarClass)
786   Объявляет — bool bRemappedProperty = false;
787   Объявляет — UClass* SearchClass = VarClass;
788   Цикл с условием — while (SearchClass != nullptr)
790     Объявляет — FName NewPropertyName = FProperty::FindRedirectedPropertyName(SearchClass, VariableReference.GetMemberName());
792     Если (NewPropertyName != NAME_None)
794       Если (VariableReference.IsSelfContext())
796         Вызывает VariableReference.SetSelfMember(NewPropertyName)
798       Иначе
800         Вызывает VariableReference.SetExternalMember(NewPropertyName, VarClass)
804       Записывает в bRemappedProperty значение true
805       Выходит из ближайшего цикла или switch — break;
808     Записывает в SearchClass значение SearchClass->GetSuperClass()
811   Если (!bRemappedProperty)
813     Объявляет — static FName OldVariableName(TEXT("UpdatedComponent"));
814     Объявляет — static FName NewVariableName(TEXT("UpdatedPrimitive"));
815     Записывает в bRemappedProperty значение RemapRestrictedLinkReference(OldVariableName, NewVariableName, UMovementComponent::StaticClass(), UPrimitiveComponent::StaticClass(), true)
819 Объявляет — const FGuid VarGuid = VariableReference.GetMemberGuid();
820 Если (VarGuid.IsValid())
822   Объявляет — const FName VarName = UBlueprint::GetFieldNameFromClassByGuid<FProperty>(VarClass, VarGuid);
823   Если (VarName != NAME_None && VarName != VariableReference.GetMemberName())
825     Если (VariableReference.IsSelfContext())
827       Вызывает VariableReference.SetSelfMember( VarName )
829     Иначе
831       Вызывает VariableReference.SetExternalMember( VarName, VarClass )
836 Вызывает Super::ReconstructNode()
```

<a id="sym-1012422"></a>

## UK2Node_Variable::RemapRestrictedLinkReference

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 840 · function

```
bool UK2Node_Variable::RemapRestrictedLinkReference(FName OldVariableName,FName NewVariableName,const UClass * MatchInVariableClass,const UClass * RemapIfLinkedToClass,bool bLogWarning)
```

AST · строки 840–888

```
842 Объявляет — bool bRemapped = false;
843 Если (VariableReference.GetMemberName() == OldVariableName)
845   Объявляет — UClass* const VarClass = GetVariableSourceClass();
846   Если (VarClass->IsChildOf(MatchInVariableClass))
848     Объявляет — UEdGraphPin* VariablePin = GetValuePin();
849     Если (VariablePin)
851       Перебор — for (UEdGraphPin* OtherPin : VariablePin->LinkedTo)
853         Если (OtherPin != nullptr && VariablePin->PinType.PinCategory == OtherPin->PinType.PinCategory)
856           Объявляет — const UClass* OtherPinClass = Cast<UClass>(OtherPin->PinType.PinSubCategoryObject.Get());
857           Если (OtherPinClass && OtherPinClass->IsChildOf(RemapIfLinkedToClass))
859             Если (VariableReference.IsSelfContext())
861               Вызывает VariableReference.SetSelfMember(NewVariableName)
863             Иначе
865               Вызывает VariableReference.SetExternalMember(NewVariableName, VarClass)
867             Записывает в bRemapped значение true
868             Выходит из ближайшего цикла или switch — break;
876 Если (bRemapped && bLogWarning && GetBlueprint())
878   Вызывает FMessageLog("BlueprintLog").Warning( FText::Format( LOCTEXT("RemapRestrictedLinkReference", "{0}: Variable '{1}' was automatically changed to '{2}'. Verify that logic works as intended. (This warning will disappear once the blueprint has been resaved)"), FText::FromString(GetBlueprint()->GetPathName()), FText::FromString(MatchInVariableClass->GetName() + TEXT(".") + OldVariableName.ToString()), FText::FromString(MatchInVariableClass->GetName() + TEXT(".") + NewVariableName.ToString()) ))
887 Возвращает bRemapped
```

<a id="sym-1012423"></a>

## UK2Node_Variable::GetCornerIcon

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 890 · function

```
FName UK2Node_Variable::GetCornerIcon() const
```

AST · строки 890–919

```
892 Если (const FProperty* VariableProperty = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()))
894   Объявляет — const UActorComponent* Component = GetActorComponent(VariableProperty);
895   Объявляет — const bool IsEditorOnly = VariableProperty->HasAnyPropertyFlags(CPF_EditorOnly) || (Component && Component->bIsEditorOnly);
896   Объявляет — const bool IsReplicated = VariableProperty->HasAnyPropertyFlags(CPF_Net) || (Component && Component->GetIsReplicated());
897   Объявляет — const bool IsFunctionParameter = VariableProperty->HasAnyPropertyFlags(CPF_Parm);
898   Объявляет — const bool IsLocalFunctionVariable = !VariableProperty->HasAnyPropertyFlags(CPF_Parm) && VariableReference.IsLocalScope();
899   Объявляет — const UBlueprintEditorSettings* EditorSettings = GetDefault<UBlueprintEditorSettings>();
900   Если (IsReplicated)
902     Возвращает TEXT("Graph.Replication.Replicated")
904   Иначе
904     Если (IsEditorOnly)
906       Возвращает TEXT("Graph.Editor.EditorOnlyIcon")
908     Иначе
908       Если (IsFunctionParameter && EditorSettings->bShowFunctionParameterIcon)
910         Возвращает TEXT("Graph.Function.FunctionParameterIcon")
912       Иначе
912         Если (IsLocalFunctionVariable && EditorSettings->bShowFunctionLocalVariableIcon)
914           Возвращает TEXT("Graph.Function.FunctionLocalVariableIcon")
918 Возвращает Super::GetCornerIcon()
```

<a id="sym-1012424"></a>

## UK2Node_Variable::HasExternalDependencies

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 921 · function

```
bool UK2Node_Variable::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

AST · строки 921–952

```
923 Объявляет — UBlueprint* SourceBlueprint = GetBlueprint();
924 Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
925 Объявляет — UClass* PropertySourceClass = VariableProperty ? VariableProperty->GetOwnerClass() : nullptr;
926 Объявляет — bool bResult = (PropertySourceClass && (PropertySourceClass->ClassGeneratedBy != SourceBlueprint));
927 Если (bResult && OptionalOutput)
929   Вызывает OptionalOutput->AddUnique(PropertySourceClass)
934 Если (const UEdGraphPin* VarPin = FindPin(GetVarName()))
936   Если (UStruct* PinTypeStruct = Cast<UStruct>(VarPin->PinType.PinSubCategoryObject.Get()))
938     Объявляет — UClass* PinTypeClass = Cast<UClass>(PinTypeStruct);
939     Если (!PinTypeStruct->IsNative() && (!PinTypeClass || PinTypeClass->ClassGeneratedBy != SourceBlueprint))
941       Записывает в bResult значение true
942       Если (OptionalOutput)
944         Вызывает OptionalOutput->AddUnique(PinTypeStruct)
950 Объявляет — const bool bSuperResult = Super::HasExternalDependencies(OptionalOutput);
951 Возвращает bSuperResult || bResult
```

<a id="sym-1012425"></a>

## UK2Node_Variable::GetDocumentationLink

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 954 · function

```
FString UK2Node_Variable::GetDocumentationLink() const
```

AST · строки 954–971

```
956 Если ( FProperty* Property = GetPropertyForVariable() )
959   Объявляет — UClass* SourceClass = Property->GetOwnerClass();
960   Если ( SourceClass && SourceClass->ClassGeneratedBy == NULL )
962     Объявляет — UStruct* OwnerStruct = Property->GetOwnerStruct();
964     Если ( OwnerStruct )
966       Возвращает FString::Printf( TEXT("Shared/Types/%s%s"), OwnerStruct->GetPrefixCPP(), *OwnerStruct->GetName() )
970 Возвращает TEXT( "" )
```

<a id="sym-1012426"></a>

## UK2Node_Variable::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 973 · function

```
FString UK2Node_Variable::GetDocumentationExcerptName() const
```

Возвращает результат GetVarNameString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–976

```
975 Возвращает GetVarNameString()
```

<a id="sym-1012427"></a>

## UK2Node_Variable::AutowireNewNode

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 978 · function

```
void UK2Node_Variable::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 978–1029

```
980 Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
983 Если (FromPin != NULL)
985   Объявляет — bool bConnected = false;
986   Если (FromPin->Direction == EGPD_Output)
989     Если (FromPin->PinType.PinSubCategoryObject.IsValid() && FromPin->PinType.PinSubCategoryObject->IsA(UClass::StaticClass()))
991       Объявляет — FProperty* VariableProperty = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode());
992       Если (VariableProperty)
994         Объявляет — UClass* PropertyOwner = VariableProperty->GetOwnerClass();
995         Если (PropertyOwner != nullptr)
997           Записывает в PropertyOwner значение PropertyOwner->GetAuthoritativeClass()
1001         Если (FromPin->PinType.PinSubCategoryObject == PropertyOwner || dynamic_cast<UClass*>(FromPin->PinType.PinSubCategoryObject.Get())->IsChildOf(PropertyOwner))
1003           Объявляет — UEdGraphPin* TargetPin = FindPin(UEdGraphSchema_K2::PN_Self);
1004           Если (TargetPin)
1006             Записывает в TargetPin->PinType.PinSubCategoryObject значение PropertyOwner
1008             Если (K2Schema->TryCreateConnection(FromPin, TargetPin))
1010               Записывает в bConnected значение true
1013               Вызывает VariableReference.SetFromField<FProperty>(GetPropertyForVariable(), false)
1014               Записывает в TargetPin->bHidden значение false
1015               Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
1016               Вызывает this->NodeConnectionListChanged()
1024   Если (!bConnected)
1026     Вызывает Super::AutowireNewNode(FromPin)
```

<a id="sym-1012428"></a>

## UK2Node_Variable::GetBlueprintVarDescription

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1031 · function

```
FBPVariableDescription const * UK2Node_Variable::GetBlueprintVarDescription() const
```

AST · строки 1031–1053

```
1033 Объявляет — FName const& VarName = VariableReference.GetMemberName();
1034 Объявляет — UStruct const* VariableScope = VariableReference.GetMemberScope(GetBlueprintClassFromNode());
1036 Объявляет — bool const bIsLocalVariable = (VariableScope != nullptr);
1037 Если (bIsLocalVariable)
1039   Возвращает FBlueprintEditorUtils::FindLocalVariable(GetBlueprint(), VariableScope, VarName)
1041 Иначе
1041   Если (FProperty const* VarProperty = GetPropertyForVariable())
1043     Объявляет — UClass const* SourceClass = VarProperty->GetOwnerClass();
1044     Объявляет — UBlueprint const* SourceBlueprint = (SourceClass != nullptr) ? Cast<UBlueprint>(SourceClass->ClassGeneratedBy) : nullptr;
1046     Если (SourceBlueprint != nullptr)
1048       Объявляет — int32 const VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(SourceBlueprint, VarName);
1049       Возвращает &SourceBlueprint->NewVariables[VarIndex]
1052 Возвращает nullptr
```

<a id="sym-1012429"></a>

## UK2Node_Variable::CanPasteHere

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1055 · function

```
bool UK2Node_Variable::CanPasteHere(const UEdGraph * TargetGraph) const
```

AST · строки 1055–1071

```
1058 Если ( FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph)->BlueprintType == BPTYPE_MacroLibrary && VariableReference.IsSelfContext() )
1061   Если (FProperty* Property = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()))
1063     Объявляет — const UClass* CurrentClass = GetBlueprint()->SkeletonGeneratedClass->GetAuthoritativeClass();
1064     Объявляет — const UClass* PropertyClass = Property->GetOwnerClass()->GetAuthoritativeClass();
1065     Объявляет — const bool bIsChildOf = CurrentClass && CurrentClass->IsChildOf(PropertyClass);
1066     Возвращает bIsChildOf
1068   Возвращает false
1070 Возвращает true
```

<a id="sym-1012430"></a>

## UK2Node_Variable::PostPasteNode

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1073 · function

```
void UK2Node_Variable::PostPasteNode()
```

AST · строки 1073–1115

```
1075 Вызывает Super::PostPasteNode()
1077 Объявляет — UBlueprint* Blueprint = GetBlueprint();
1078 Объявляет — bool bInvalidateVariable = false;
1080 Если (VariableReference.ResolveMember<FProperty>(Blueprint) == nullptr)
1082   Записывает в bInvalidateVariable значение true
1084 Иначе
1084   Если (VariableReference.IsLocalScope())
1088     Объявляет — const UStruct* MemberScope = VariableReference.GetMemberScope(GetBlueprintClassFromNode());
1089     Объявляет — UEdGraph* ScopeGraph = FBlueprintEditorUtils::FindScopeGraph(Blueprint, MemberScope);
1090     Объявляет — const bool bMemberScopeInvalid = (ScopeGraph && MemberScope && ScopeGraph->GetFName() != MemberScope->GetFName());
1091     Если (ScopeGraph != GetGraph() || bMemberScopeInvalid)
1093       Записывает в bInvalidateVariable значение true
1097 Если (bInvalidateVariable)
1100   Вызывает VariableReference.InvalidateScope()
1103   Если (GetGraph()->GetSchema()->GetGraphType(GetGraph()) == GT_Function)
1105     Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::GetTopLevelGraph(GetGraph());
1106     Объявляет — FBPVariableDescription* VariableDescription = FBlueprintEditorUtils::FindLocalVariable(Blueprint, FunctionGraph, VariableReference.GetMemberName());
1107     Объявляет — bool bFoundParam = FunctionParameterExists(FunctionGraph, VariableReference.GetMemberName());
1108     Если (VariableDescription || bFoundParam)
1110       Вызывает VariableReference.SetLocalMember(VariableReference.GetMemberName(), FunctionGraph->GetName(), VariableReference.GetMemberGuid())
```

<a id="sym-1012431"></a>

## UK2Node_Variable::HasDeprecatedReference

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1117 · function

```
bool UK2Node_Variable::HasDeprecatedReference() const
```

AST · строки 1117–1161

```
1119 Объявляет — bool bDeprecated = false;
1120 Объявляет — FProperty* VariableProperty = nullptr;
1123 Если (VariableReference.IsDeprecated())
1125   Записывает в bDeprecated значение true
1127 Иначе
1129   Записывает в VariableProperty значение VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode())
1130   Если (VariableProperty)
1133     Объявляет — const bool bHasDeprecationMessage = VariableProperty->HasMetaData(FBlueprintMetadata::MD_DeprecationMessage);
1134     Если (bHasDeprecationMessage && VariableProperty->GetOwnerUObject()->IsNative())
1136       Записывает в bDeprecated значение true
1141 Если (bDeprecated)
1143   Объявляет — const UBlueprintEditorProjectSettings* BlueprintEditorProjectSettings = GetDefault<UBlueprintEditorProjectSettings>();
1144   Если (!VariableProperty)
1146     Записывает в VariableProperty значение VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode())
1150   Если (VariableProperty)
1152     Объявляет — const FString PathName = VariableProperty->GetPathName();
1153     Если (BlueprintEditorProjectSettings->SuppressedDeprecationMessages.Contains(PathName))
1155       Записывает в bDeprecated значение false
1160 Возвращает bDeprecated
```

<a id="sym-1012432"></a>

## UK2Node_Variable::GetDeprecationResponse

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1163 · function

```
FEdGraphNodeDeprecationResponse UK2Node_Variable::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

AST · строки 1163–1181

```
1165 Объявляет — FEdGraphNodeDeprecationResponse Response = Super::GetDeprecationResponse(DeprecationType);
1166 Если (DeprecationType == EEdGraphNodeDeprecationType::NodeHasDeprecatedReference)
1168   Если (FProperty* VariableProperty = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()))
1171     Объявляет — FString MessageType = VariableProperty->GetMetaData(FBlueprintMetadata::MD_DeprecatedProperty);
1172     Записывает в Response.MessageType значение FBlueprintEditorUtils::GetDeprecatedMessageType(MessageType)
1174     Объявляет — FText MemberName = FText::FromName(VariableReference.GetMemberName());
1175     Объявляет — FText DetailedMessage = FText::FromString(VariableProperty->GetMetaData(FBlueprintMetadata::MD_DeprecationMessage));
1176     Записывает в Response.MessageText значение FBlueprintEditorUtils::GetDeprecatedMemberUsageNodeWarning(MemberName, DetailedMessage)
1180 Возвращает Response
```

<a id="sym-1012433"></a>

## UK2Node_Variable::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1183 · function

```
UObject * UK2Node_Variable::GetJumpTargetForDoubleClick() const
```

AST · строки 1183–1201

```
1186 Объявляет — UBlueprint* OwnerBlueprint = GetBlueprint();
1188 Объявляет — FName RepNotifyFunc = FBlueprintEditorUtils::GetBlueprintVariableRepNotifyFunc(OwnerBlueprint, GetVarName());
1189 Если (RepNotifyFunc != NAME_None)
1191   Перебор — for (UEdGraph* Graph : OwnerBlueprint->FunctionGraphs)
1193     Если (Graph->GetFName() == RepNotifyFunc)
1195       Возвращает Graph
1200 Возвращает nullptr
```

<a id="sym-1012434"></a>

## UK2Node_Variable::CanJumpToDefinition

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1203 · function

```
bool UK2Node_Variable::CanJumpToDefinition() const
```

AST · строки 1203–1209

```
1205 Объявляет — const FProperty* VariableProperty = GetPropertyForVariable();
1206 Объявляет — const bool bNativeVariable = (VariableProperty != nullptr) && (VariableProperty->IsNative());
1207 Объявляет — const bool bCanJumpToNativeVariable = bNativeVariable && ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed();
1208 Возвращает bCanJumpToNativeVariable || (GetJumpTargetForDoubleClick() != nullptr)
```

<a id="sym-1012435"></a>

## UK2Node_Variable::JumpToDefinition

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1211 · function

```
void UK2Node_Variable::JumpToDefinition() const
```

AST · строки 1211–1228

```
1213 Если (ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed())
1216   Если (FProperty* VariableProperty = GetPropertyForVariable())
1218     Если (VariableProperty->IsNative())
1220       Вызывает FSourceCodeNavigation::NavigateToProperty(VariableProperty)
1221       Завершает вызов без значения
1227 Вызывает Super::JumpToDefinition()
```

<a id="sym-1012436"></a>

## UK2Node_Variable::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1230 · function

```
void UK2Node_Variable::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 1230–1252

```
1232 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
1234 Если (HasDeprecatedReference())
1236   Объявляет — FText MenuEntryTitle = LOCTEXT("SuppressVariableDeprecationWarningTitle", "Suppress Deprecation Warning");
1237   Объявляет — FText MenuEntryTooltip = LOCTEXT("SuppressVariableDeprecationWarningTooltip", "Adds this variable to the suppressed deprecation warnings list in the Bluperint Editor Project Settings for this project.");
1239   Объявляет — FToolMenuSection& Section = Menu->AddSection("K2NodeVariable", LOCTEXT("VariableHeader", "Variable"));
1240   Вызывает Section.AddMenuEntry( "SuppressDeprecationWarning", MenuEntryTitle, MenuEntryTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UK2Node_Variable::SuppressDeprecationWarning), FCanExecuteAction::CreateUObject(this, &UK2Node_Variable::HasDeprecatedReference), FIsActionChecked() ) )
```

<a id="sym-1012437"></a>

## UK2Node_Variable::FunctionParameterExists

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1254 · function

```
bool UK2Node_Variable::FunctionParameterExists(const UEdGraph * InFunctionGraph,const FName InParameterName)
```

AST · строки 1254–1267

```
1256 Объявляет — TArray<UK2Node_FunctionEntry*> Entry;
1257 Вызывает InFunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(Entry)
1259 Если (ensureMsgf(Entry.Num() == 1, TEXT("Couldn't find a Function Entry node in graph %s"), *InFunctionGraph->GetName()))
1261   Вызывает check(Entry[0])
1263   Возвращает Entry[0]->UserDefinedPinExists(InParameterName)
1266 Возвращает false
```

<a id="sym-1012438"></a>

## UK2Node_Variable::GetActorComponent

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1269 · function

```
const UActorComponent * UK2Node_Variable::GetActorComponent(const FProperty * VariableProperty) const
```

AST · строки 1269–1293

```
1271 Если (!VariableProperty)
1273   Возвращает nullptr
1276 Объявляет — UBlueprint* OwnerBlueprint = GetBlueprint();
1277 Если (OwnerBlueprint && OwnerBlueprint->SimpleConstructionScript)
1279   Если (const AActor* EditorActorInstance = OwnerBlueprint->SimpleConstructionScript->GetComponentEditorActorInstance())
1281     Перебор — for (const UActorComponent* Component : EditorActorInstance->GetComponents())
1283       Если (!Component || Component->GetFName() != VariableProperty->GetFName())
1285         Переходит к следующей итерации — continue;
1287       Возвращает Component
1292 Возвращает nullptr
```

<a id="sym-1012439"></a>

## UK2Node_Variable::SuppressDeprecationWarning

Source/Editor/BlueprintGraph/Private/K2Node_Variable.cpp, строка 1295 · function

```
void UK2Node_Variable::SuppressDeprecationWarning() const
```

AST · строки 1295–1305

```
1297 Если (const FProperty* Property = VariableReference.ResolveMember<FProperty>(GetBlueprintClassFromNode()))
1299   Объявляет — FString PathName = Property->GetPathName();
1300   Объявляет — UBlueprintEditorProjectSettings* BlueprintEditorProjectSettings = GetMutableDefault<UBlueprintEditorProjectSettings>();
1301   Вызывает BlueprintEditorProjectSettings->SuppressedDeprecationMessages.Add(MoveTemp(PathName))
1302   Вызывает BlueprintEditorProjectSettings->SaveConfig()
1303   Вызывает BlueprintEditorProjectSettings->TryUpdateDefaultConfigFile("", false)
```

<a id="sym-1012440"></a>

## FKCHandler_VariableGet::FKCHandler_VariableGet

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 49 · function

```
FKCHandler_VariableGet::FKCHandler_VariableGet(FKismetCompilerContext & InCompilerContext)
```

AST · строки 49–52

```
50 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
51 Пустое тело функции.
```

<a id="sym-1012441"></a>

## FKCHandler_VariableGet::RegisterNet

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 54 · function

```
void FKCHandler_VariableGet::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

Передаёт управление ResolveAndRegisterScopedTerm с аргументами Context, Net, Context.VariableReferences. Сам вызов записан как отдельная инструкция.

AST · строки 54–58

```
57 Вызывает ResolveAndRegisterScopedTerm(Context, Net, Context.VariableReferences)
```

<a id="sym-1012442"></a>

## FKCHandler_VariableGet::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 60 · function

```
void FKCHandler_VariableGet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 60–86

```
62 Объявляет — UK2Node_Variable* VarNode = Cast<UK2Node_Variable>(Node);
63 Если (VarNode)
65   Вызывает VarNode->CheckForErrors(CompilerContext.GetSchema(), Context.MessageLog)
68   Если (VarNode->VariableReference.IsLocalScope() && VarNode->GetPropertyForVariable() == NULL)
70     Объявляет — FFormatNamedArguments Args;
71     Вызывает Args.Add(TEXT("VariableName"), FText::FromName(VarNode->VariableReference.GetMemberName()))
73     Если (VarNode->VariableReference.GetMemberScopeName() != Context.Function->GetName())
75       Вызывает Args.Add(TEXT("ScopeName"), FText::FromString(VarNode->VariableReference.GetMemberScopeName()))
76       Вызывает CompilerContext.MessageLog.Warning(*FText::Format(LOCTEXT("LocalVariableNotFoundInScope_Error", "Unable to find local variable with name '{VariableName}' for @@, scope expected: @@, scope found: {ScopeName}"), Args).ToString(), Node, Node->GetGraph())
78     Иначе
80       Вызывает CompilerContext.MessageLog.Warning(*FText::Format(LOCTEXT("LocalVariableNotFound_Error", "Unable to find local variable with name '{VariableName}' for @@"), Args).ToString(), Node)
85 Вызывает FNodeHandlingFunctor::RegisterNets(Context, Node)
```

<a id="sym-1012443"></a>

## K2Node_VariableGetImpl::GetBaseTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 97 · function

```
FText K2Node_VariableGetImpl::GetBaseTooltip(FName VarName)
```

AST · строки 97–103

```
99 Объявляет — FFormatNamedArguments Args;
100 Вызывает Args.Add(TEXT("VarName"), FText::FromName(VarName))
102 Возвращает FText::Format(LOCTEXT("GetVariableTooltip", "Read the value of variable {VarName}"), Args)
```

<a id="sym-1012444"></a>

## K2Node_VariableGetImpl::GetNodeVariation

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 105 · function

```
EGetNodeVariation K2Node_VariableGetImpl::GetNodeVariation(const FEdGraphPinType & InPinType)
```

AST · строки 105–122

```
107 Объявляет — EGetNodeVariation Result = EGetNodeVariation::Pure;
109 Если (!InPinType.IsContainer())
111   Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
113     Записывает в Result значение EGetNodeVariation::Branch
115   Иначе
115     Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Object || InPinType.PinCategory == UEdGraphSchema_K2::PC_Class || InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject || InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass)
117       Записывает в Result значение EGetNodeVariation::ValidatedObject
121 Возвращает Result
```

<a id="sym-1012445"></a>

## UK2Node_VariableGet::UK2Node_VariableGet

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 125 · function

```
UK2Node_VariableGet::UK2Node_VariableGet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 125–129

```
126 Инициализирует — : Super(ObjectInitializer) , CurrentVariation(EGetNodeVariation::Pure)
128 Пустое тело функции.
```

<a id="sym-1012446"></a>

## UK2Node_VariableGet::SetPurity

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 131 · function

```
void UK2Node_VariableGet::SetPurity(bool bNewPurity)
```

AST · строки 131–142

```
133 Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
134 Объявляет — const UEdGraphPin* ValuePin = GetValuePin();
135 Объявляет — const EGetNodeVariation SupportedVariation = K2Node_VariableGetImpl::GetNodeVariation(ValuePin->PinType);
136 Объявляет — const EGetNodeVariation DesiredVariation = bNewPurity ? EGetNodeVariation::Pure : SupportedVariation;
138 Если (CurrentVariation != DesiredVariation)
140   Вызывает TogglePurity(DesiredVariation)
```

<a id="sym-1012447"></a>

## UK2Node_VariableGet::CreateImpurePins

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 144 · function

```
void UK2Node_VariableGet::CreateImpurePins(TArray<UEdGraphPin * > * InOldPinsPtr)
```

AST · строки 144–211

```
146 Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
147 Если (!K2Schema->DoesGraphSupportImpureFunctions(GetGraph()))
149   Записывает в CurrentVariation значение EGetNodeVariation::Pure
152 Если (CurrentVariation != EGetNodeVariation::Pure)
154   Объявляет — FEdGraphPinType PinType;
155   Объявляет — const FProperty* VariableProperty = GetPropertyForVariable();
158   Если (VariableProperty)
160     Вызывает K2Schema->ConvertPropertyToPinType(VariableProperty, PinType)
164   Иначе
164     Если (InOldPinsPtr)
167       Объявляет — const FName PinName = GetVarName();
168       Перебор — for (const UEdGraphPin* Pin : *InOldPinsPtr)
170         Если (Pin && PinName == Pin->PinName)
172           Записывает в PinType значение Pin->PinType
173           Выходит из ближайшего цикла или switch — break;
178   Объявляет — const EGetNodeVariation SupportedVariation = K2Node_VariableGetImpl::GetNodeVariation(PinType);
179   Если (SupportedVariation == EGetNodeVariation::Branch)
182     Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
185     Объявляет — UEdGraphPin* ValidPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
186     Вызывает check(ValidPin)
187     Записывает в ValidPin->PinFriendlyName значение LOCTEXT("True", "True")
189     Объявляет — UEdGraphPin* InvalidPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Else);
190     Вызывает check(InvalidPin)
191     Записывает в InvalidPin->PinFriendlyName значение LOCTEXT("False", "False")
193   Иначе
193     Если (SupportedVariation == EGetNodeVariation::ValidatedObject)
196       Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
199       Объявляет — UEdGraphPin* ValidPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
200       Вызывает check(ValidPin)
201       Записывает в ValidPin->PinFriendlyName значение LOCTEXT("Valid", "Is Valid")
203       Объявляет — UEdGraphPin* InvalidPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Else);
204       Вызывает check(InvalidPin)
205       Записывает в InvalidPin->PinFriendlyName значение LOCTEXT("Invalid", "Is Not Valid")
209   Записывает в CurrentVariation значение SupportedVariation
```

<a id="sym-1012448"></a>

## UK2Node_VariableGet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 213 · function

```
void UK2Node_VariableGet::AllocateDefaultPins()
```

AST · строки 213–226

```
215 Если (GetVarName() != NAME_None)
217   Вызывает CreateImpurePins(nullptr)
219   Если (CreatePinForVariable(EGPD_Output))
221     Вызывает CreatePinForSelf()
225 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012449"></a>

## UK2Node_VariableGet::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 228 · function

```
void UK2Node_VariableGet::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 228–245

```
230 Если (GetVarName() != NAME_None)
232   Вызывает CreateImpurePins(&OldPins)
234   Если (!CreatePinForVariable(EGPD_Output))
236     Если (!RecreatePinForVariable(EGPD_Output, OldPins))
238       Завершает вызов без значения
241   Вызывает CreatePinForSelf()
243   Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-1012450"></a>

## UK2Node_VariableGet::GetPropertyTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 247 · function

```
FText UK2Node_VariableGet::GetPropertyTooltip(FProperty const * VariableProperty)
```

AST · строки 247–292

```
249 Объявляет — FName VarName = NAME_None;
250 Если (VariableProperty != nullptr)
252   Записывает в VarName значение VariableProperty->GetFName()
254   Объявляет — UClass* SourceClass = VariableProperty->GetOwnerClass();
256   Объявляет — bool const bIsNativeVariable = (SourceClass != nullptr) && (SourceClass->ClassGeneratedBy == nullptr);
258   Объявляет — FText SubTooltip;
259   Если (bIsNativeVariable)
261     Объявляет — FText const PropertyTooltip = VariableProperty->GetToolTipText();
262     Если (!PropertyTooltip.IsEmpty())
265       Записывает в SubTooltip значение PropertyTooltip
266       Объявляет — FString TooltipName = FString::Printf(TEXT("%s.%s"), *VarName.ToString(), *FBlueprintMetadata::MD_Tooltip.ToString());
267       Вызывает FText::FindTextInLiveTable_Advanced(*VariableProperty->GetFullGroupName(true), *TooltipName, SubTooltip)
270   Иначе
270     Если (SourceClass)
272       Если (UBlueprint* VarBlueprint = Cast<UBlueprint>(SourceClass->ClassGeneratedBy))
274         Объявляет — FString UserTooltipData;
275         Если (FBlueprintEditorUtils::GetBlueprintVariableMetaData(VarBlueprint, VarName, VariableProperty->GetOwnerStruct(), FBlueprintMetadata::MD_Tooltip, UserTooltipData))
277           Записывает в SubTooltip значение FText::FromString(UserTooltipData)
282   Если (!SubTooltip.IsEmpty())
284     Объявляет — FFormatNamedArguments Args;
285     Вызывает Args.Add(TEXT("VarName"), FText::FromName(VarName))
286     Вызывает Args.Add(TEXT("PropertyTooltip"), SubTooltip)
288     Возвращает FText::Format(LOCTEXT("GetVariableProperty_Tooltip", "Read the value of variable {VarName}\n{PropertyTooltip}"), Args)
291 Возвращает K2Node_VariableGetImpl::GetBaseTooltip(VarName)
```

<a id="sym-1012451"></a>

## UK2Node_VariableGet::GetBlueprintVarTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 294 · function

```
FText UK2Node_VariableGet::GetBlueprintVarTooltip(FBPVariableDescription const & VarDesc)
```

AST · строки 294–310

```
296 Объявляет — int32 const MetaIndex = VarDesc.FindMetaDataEntryIndexForKey(FBlueprintMetadata::MD_Tooltip);
297 Объявляет — bool const bHasTooltipData = (MetaIndex != INDEX_NONE);
299 Если (bHasTooltipData)
301   Объявляет — FString UserTooltipData = VarDesc.GetMetaData(FBlueprintMetadata::MD_Tooltip);
303   Объявляет — FFormatNamedArguments Args;
304   Вызывает Args.Add(TEXT("VarName"), FText::FromName(VarDesc.VarName))
305   Вызывает Args.Add(TEXT("UserTooltip"), FText::FromString(UserTooltipData))
307   Возвращает FText::Format(LOCTEXT("GetBlueprintVariable_Tooltip", "Read the value of variable {VarName}\n{UserTooltip}"), Args)
309 Возвращает K2Node_VariableGetImpl::GetBaseTooltip(VarDesc.VarName)
```

<a id="sym-1012452"></a>

## UK2Node_VariableGet::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 312 · function

```
FText UK2Node_VariableGet::GetTooltipText() const
```

AST · строки 312–330

```
314 Если (CachedTooltip.IsOutOfDate(this))
316   Если (FProperty* Property = GetPropertyForVariable())
318     Вызывает CachedTooltip.SetCachedText(GetPropertyTooltip(Property), this)
320   Иначе
320     Если (FBPVariableDescription const* VarDesc = GetBlueprintVarDescription())
322       Вызывает CachedTooltip.SetCachedText(GetBlueprintVarTooltip(*VarDesc), this)
324     Иначе
326       Вызывает CachedTooltip.SetCachedText(K2Node_VariableGetImpl::GetBaseTooltip(GetVarName()), this)
329 Возвращает CachedTooltip
```

<a id="sym-1012453"></a>

## UK2Node_VariableGet::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 332 · function

```
FText UK2Node_VariableGet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 332–361

```
335 Объявляет — FName OutputPinName;
336 Объявляет — int32 NumOutputsFound = 0;
338 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
340   Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
342   Если (ensure(Pin) && Pin->Direction == EGPD_Output)
344     Операция — ++NumOutputsFound
345     Записывает в OutputPinName значение Pin->PinName
349 Если (NumOutputsFound != 1)
351   Возвращает LOCTEXT("Get", "Get")
353 Иначе
353   Если (CachedNodeTitle.IsOutOfDate(this))
355     Объявляет — FFormatNamedArguments Args;
356     Вызывает Args.Add(TEXT("PinName"), FText::FromName(OutputPinName))
358     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("GetPinName", "Get {PinName}"), Args), this)
360 Возвращает CachedNodeTitle
```

<a id="sym-1012454"></a>

## UK2Node_VariableGet::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 363 · function

```
FNodeHandlingFunctor * UK2Node_VariableGet::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 363–366

```
365 Возвращает new FKCHandler_VariableGet(CompilerContext)
```

<a id="sym-1012455"></a>

## UK2Node_VariableGet::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 368 · function

```
void UK2Node_VariableGet::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 368–425

```
370 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
372 Вызывает check(Menu)
373 Вызывает check(Context)
375 Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
376 Объявляет — const UEdGraphPin* ValuePin = GetValuePin();
378 Если (ValuePin)
380   Объявляет — const EGetNodeVariation SupportedVariation = K2Node_VariableGetImpl::GetNodeVariation(ValuePin->PinType);
381   Объявляет — const bool bCanShowToggleVariationMenu = K2Schema->DoesGraphSupportImpureFunctions(GetGraph()) && (SupportedVariation != EGetNodeVariation::Pure) && !Context->bIsDebugging ;
387   Если (bCanShowToggleVariationMenu)
389     Объявляет — FText MenuEntryTitle;
390     Объявляет — FText MenuEntryTooltip;
392     Если (CurrentVariation == EGetNodeVariation::Pure)
394       Если (SupportedVariation == EGetNodeVariation::ValidatedObject)
396         Записывает в MenuEntryTitle значение LOCTEXT("ConvertToImpureGetObjectTitle", "Convert to Validated Get")
397         Записывает в MenuEntryTooltip значение LOCTEXT("ConvertToImpureGetObjectTooltip", "Adds in branching execution pins so that you can separately handle when the returned value is valid/invalid.")
399       Иначе
399         Если (SupportedVariation == EGetNodeVariation::Branch)
401           Записывает в MenuEntryTitle значение LOCTEXT("ConvertToImpureGetBooleanTitle", "Convert to Branch")
402           Записывает в MenuEntryTooltip значение LOCTEXT("ConvertToImpureGetBooleanTooltip", "Adds in branching execution pins so that you can separately handle when the returned value is true/false.")
405     Иначе
407       Записывает в MenuEntryTitle значение LOCTEXT("ConvertToPureGetTitle", "Convert to pure Get")
408       Записывает в MenuEntryTooltip значение LOCTEXT("ConvertToPureGetTooltip", "Removes the execution pins to make the node more versatile.")
411     Объявляет — FToolMenuSection& Section = Menu->AddSection("K2NodeVariableGet", LOCTEXT("VariableGetHeader", "Variable Get"));
412     Вызывает Section.AddMenuEntry( "TogglePurity", MenuEntryTitle, MenuEntryTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(const_cast<UK2Node_VariableGet*>(this), &UK2Node_VariableGet::TogglePurity, SupportedVariation), FCanExecuteAction(), FIsActionChecked() ) )
```

<a id="sym-1012456"></a>

## UK2Node_VariableGet::TogglePurity

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 427 · function

```
void UK2Node_VariableGet::TogglePurity(EGetNodeVariation BoundVariation)
```

AST · строки 427–459

```
429 Объявляет — FText TransactionTitle;
431 Объявляет — EGetNodeVariation PendingVariation = EGetNodeVariation::Pure;
432 Если (CurrentVariation == EGetNodeVariation::Pure)
434   Если (BoundVariation == EGetNodeVariation::ValidatedObject)
436     Записывает в TransactionTitle значение LOCTEXT("ToggleImpureGetObject", "Convert to Validated Get")
438   Иначе
438     Если (BoundVariation == EGetNodeVariation::Branch)
440       Записывает в TransactionTitle значение LOCTEXT("ToggleImpureGetBoolean", "Convert to Branch")
442     Иначе
444       Вызывает check(false)
447   Записывает в PendingVariation значение BoundVariation
449 Иначе
451   Записывает в TransactionTitle значение LOCTEXT("TogglePureGet", "Convert to Pure Get")
452   Записывает в PendingVariation значение EGetNodeVariation::Pure
455 Объявляет — const FScopedTransaction Transaction(TransactionTitle);
456 Вызывает Modify()
457 Записывает в CurrentVariation значение PendingVariation
458 Вызывает ReconstructNode()
```

<a id="sym-1012457"></a>

## UK2Node_VariableGet::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 461 · function

```
void UK2Node_VariableGet::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 461–507

```
463 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
466 Если (IsIntermediateNode())
468   Завершает вызов без значения
472 Если (VariableReference.IsLocalScope())
474   Завершает вызов без значения
477 Если (FProperty* Property = GetPropertyForVariable())
479   Объявляет — const FBlueprintEditorUtils::EPropertyReadableState PropertyReadableState = FBlueprintEditorUtils::IsPropertyReadableInBlueprint(GetBlueprint(), Property);
481   Если (PropertyReadableState != FBlueprintEditorUtils::EPropertyReadableState::Readable)
483     Объявляет — FFormatNamedArguments Args;
484     Если (UObject* Class = Property->GetOwner<UObject>())
486       Вызывает Args.Add(TEXT("VariableName"), FText::AsCultureInvariant(FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Property->GetName())))
488     Иначе
490       Вызывает Args.Add(TEXT("VariableName"), FText::AsCultureInvariant(Property->GetName()))
493     Если (PropertyReadableState == FBlueprintEditorUtils::EPropertyReadableState::NotBlueprintVisible)
495       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("UnableToGet_NotVisible", "{VariableName} is not blueprint visible (BlueprintReadOnly or BlueprintReadWrite). Please fix mark up or cease accessing as this will be made an error in a future release. @@"), Args).ToString(), this)
497     Иначе
497       Если (PropertyReadableState == FBlueprintEditorUtils::EPropertyReadableState::Private)
499         Вызывает MessageLog.Error(*FText::Format(LOCTEXT("UnableToGet_ReadOnly", "{VariableName} is private and not accessible in this context. Please fix mark up or cease accessing as this will be an error in a future release. @@"), Args).ToString(), this)
501       Иначе
503         Вызывает check(false)
```

<a id="sym-1012458"></a>

## UK2Node_VariableGet::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 509 · function

```
void UK2Node_VariableGet::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 509–627

```
511 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
513 Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
516 Если ((CurrentVariation != EGetNodeVariation::Pure) && VariableProperty)
518   Объявляет — UEdGraphPin* ValuePin = GetValuePin();
519   Вызывает check(ValuePin)
533   Объявляет — UK2Node_VariableGet* VariableGetNode = CompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(this, SourceGraph);
534   Записывает в VariableGetNode->VariableReference значение VariableReference
535   Вызывает VariableGetNode->AllocateDefaultPins()
536   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(VariableGetNode, this)
539   Вызывает CompilerContext.MovePinLinksToIntermediate(*ValuePin, *VariableGetNode->GetValuePin())
540   Если (!VariableReference.IsLocalScope())
542     Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(UEdGraphSchema_K2::PN_Self), *VariableGetNode->FindPin(UEdGraphSchema_K2::PN_Self))
547   Объявляет — UEdGraphPin* SourceBoolPin = VariableGetNode->GetValuePin();
549   Если (CurrentVariation == EGetNodeVariation::ValidatedObject)
552     Объявляет — UK2Node_CallFunction* IsValidFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
555     Если (ValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
557       Вызывает IsValidFunction->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UKismetSystemLibrary, IsValid)))
559     Иначе
559       Если (ValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Class)
561         Вызывает IsValidFunction->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UKismetSystemLibrary, IsValidClass)))
563       Иначе
563         Если (ValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject)
565           Вызывает IsValidFunction->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UKismetSystemLibrary, IsValidSoftObjectReference)))
567         Иначе
567           Если (ValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass)
569             Вызывает IsValidFunction->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UKismetSystemLibrary, IsValidSoftClassReference)))
571     Вызывает IsValidFunction->AllocateDefaultPins()
572     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(IsValidFunction, this)
575     Объявляет — UEdGraphPin* ObjectPin = IsValidFunction->Pins[1];
576     Вызывает check(ObjectPin->Direction == EGPD_Input)
577     Вызывает ObjectPin->MakeLinkTo(VariableGetNode->GetValuePin())
578     Записывает в SourceBoolPin значение IsValidFunction->Pins[2]
582   Объявляет — UK2Node_IfThenElse* BranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
583   Вызывает BranchNode->AllocateDefaultPins()
584   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(BranchNode, this)
587   Вызывает check(SourceBoolPin->Direction == EGPD_Output)
588   Вызывает SourceBoolPin->MakeLinkTo(BranchNode->GetConditionPin())
591   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *BranchNode->GetExecPin())
594   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(UEdGraphSchema_K2::PN_Then), *BranchNode->FindPin(UEdGraphSchema_K2::PN_Then))
595   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(UEdGraphSchema_K2::PN_Else), *BranchNode->FindPin(UEdGraphSchema_K2::PN_Else))
597   Вызывает BreakAllNodeLinks()
601 Если (VariableProperty)
603   Объявляет — const FString& GetFunctionName = VariableProperty->GetMetaData(FBlueprintMetadata::MD_PropertyGetFunction);
604   Если (!GetFunctionName.IsEmpty())
606     Объявляет — UClass* OwnerClass = VariableProperty->GetOwnerClass();
607     Объявляет — UFunction* GetFunction = OwnerClass->FindFunctionByName(*GetFunctionName);
608     Если (!GetFunction)
610       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingGetter", "Getter function not found for @@").ToString(), this)
611       Завершает вызов без значения
614     Объявляет — UK2Node_CallFunction* CallFuncNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
615     Вызывает CallFuncNode->SetFromFunction(GetFunction)
616     Вызывает CallFuncNode->AllocateDefaultPins()
618     Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
621     Вызывает CompilerContext.MovePinLinksToIntermediate(*K2Schema->FindSelfPin(*this, EGPD_Input), *K2Schema->FindSelfPin(*CallFuncNode, EGPD_Input))
624     Вызывает CompilerContext.MovePinLinksToIntermediate(*GetValuePin(), *CallFuncNode->GetReturnValuePin())
```

<a id="sym-1012459"></a>

## UK2Node_VariableGet::Serialize

Source/Editor/BlueprintGraph/Private/K2Node_VariableGet.cpp, строка 629 · function

```
void UK2Node_VariableGet::Serialize(FArchive & Ar)
```

AST · строки 629–640

```
631 Вызывает Super::Serialize(Ar)
635 Если (!bIsPureGet_DEPRECATED && Ar.IsLoading())
637   Записывает в CurrentVariation значение EGetNodeVariation::ValidatedObject
638   Записывает в bIsPureGet_DEPRECATED значение true
```

<a id="sym-1012460"></a>

## K2Node_VariableSetImpl::GetBaseTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 41 · prototype

```
FText K2Node_VariableSetImpl::GetBaseTooltip(FName VarName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012462)

Комментарий исходника

```
Shared utility method for retrieving a UK2Node_VariableSet's bare tooltip.

@param  VarName	The name of the variable that the node represents.
@return A formatted text string, describing what the VariableSet node does.
```

<a id="sym-1012461"></a>

## K2Node_VariableSetImpl::PropertyHasLocalRepNotify

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 54 · prototype

```
bool K2Node_VariableSetImpl::PropertyHasLocalRepNotify(FProperty const * VariableProperty)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012463)

Комментарий исходника

```
Returns true if the specified variable RepNotify AND is defined in a 
blueprint. Most (all?) native rep notifies are intended to be client 
only. We are moving away from this paradigm in blueprints. So for now 
this is somewhat of a hold over to avoid nasty bugs where a K2 set node 
is calling a native function that the designer has no idea what it is 
doing.

@param  VariableProperty	The variable property you wish to check.
@return True if the specified variable RepNotify AND is defined in a blueprint.
```

<a id="sym-1012462"></a>

## K2Node_VariableSetImpl::GetBaseTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 57 · function

```
FText K2Node_VariableSetImpl::GetBaseTooltip(FName VarName)
```

AST · строки 57–64

```
59 Объявляет — FFormatNamedArguments Args;
60 Вызывает Args.Add(TEXT("VarName"), FText::FromName(VarName))
62 Возвращает FText::Format(LOCTEXT("SetVariableTooltip", "Set the value of variable {VarName}"), Args)
```

<a id="sym-1012463"></a>

## K2Node_VariableSetImpl::PropertyHasLocalRepNotify

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 66 · function

```
bool K2Node_VariableSetImpl::PropertyHasLocalRepNotify(FProperty const * VariableProperty)
```

AST · строки 66–92

```
68 Если (VariableProperty != nullptr)
76   Объявляет — UBlueprintGeneratedClass* VariableSourceClass = Cast<UBlueprintGeneratedClass>(VariableProperty->GetOwnerClass());
77   Объявляет — bool const bIsBlueprintProperty = (VariableSourceClass != nullptr);
79   Если (bIsBlueprintProperty && (VariableProperty->RepNotifyFunc != NAME_None))
82     Объявляет — UFunction* Function = VariableSourceClass->FindFunctionByName(VariableProperty->RepNotifyFunc);
85     Если ((Function != nullptr) && (Function->NumParms == 0) && (Function->GetReturnProperty() == nullptr))
87       Возвращает true
91 Возвращает false
```

<a id="sym-1012464"></a>

## UK2Node_VariableSet::UK2Node_VariableSet

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 94 · function

```
UK2Node_VariableSet::UK2Node_VariableSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 94–97

```
95 Инициализирует — : Super(ObjectInitializer)
96 Пустое тело функции.
```

<a id="sym-1012465"></a>

## UK2Node_VariableSet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 99 · function

```
void UK2Node_VariableSet::AllocateDefaultPins()
```

AST · строки 99–118

```
101 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
102 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
104 Если (GetVarName() != NAME_None)
106   Если (CreatePinForVariable(EGPD_Input))
108     Вызывает CreatePinForSelf()
111   Если (CreatePinForVariable(EGPD_Output, GetVariableOutputPinName()))
113     Вызывает CreateOutputPinTooltip()
117 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1012466"></a>

## UK2Node_VariableSet::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 120 · function

```
void UK2Node_VariableSet::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 120–147

```
122 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
123 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
125 Если (GetVarName() != NAME_None)
127   Если (!CreatePinForVariable(EGPD_Input))
129     Если (!RecreatePinForVariable(EGPD_Input, OldPins))
131       Завершает вызов без значения
135   Если (!CreatePinForVariable(EGPD_Output, GetVariableOutputPinName()))
137     Если (!RecreatePinForVariable(EGPD_Output, OldPins, GetVariableOutputPinName()))
139       Завершает вызов без значения
142   Вызывает CreateOutputPinTooltip()
143   Вызывает CreatePinForSelf()
146 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-1012467"></a>

## UK2Node_VariableSet::GetPropertyTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 151 · function

```
FText UK2Node_VariableSet::GetPropertyTooltip(FProperty const * VariableProperty)
```

AST · строки 151–238

```
153 Объявляет — FText TextFormat;
154 Объявляет — FFormatNamedArguments Args;
156 Объявляет — FName VarName = NAME_None;
157 Если (VariableProperty != nullptr)
159   Записывает в VarName значение VariableProperty->GetFName()
161   Объявляет — UClass* SourceClass = VariableProperty->GetOwnerClass();
163   Объявляет — bool const bIsNativeVariable = (SourceClass != nullptr) && (SourceClass->ClassGeneratedBy == nullptr);
165   Объявляет — FText SubTooltip;
166   Если (bIsNativeVariable)
168     Объявляет — FText const PropertyTooltip = VariableProperty->GetToolTipText();
169     Если (!PropertyTooltip.IsEmpty())
172       Записывает в SubTooltip значение PropertyTooltip
173       Объявляет — FString TooltipName = FString::Printf(TEXT("%s.%s"), *VarName.ToString(), *FBlueprintMetadata::MD_Tooltip.ToString());
174       Вызывает FText::FindTextInLiveTable_Advanced(*VariableProperty->GetFullGroupName(true), *TooltipName, SubTooltip)
177   Иначе
177     Если (SourceClass)
179       Если (UBlueprint* VarBlueprint = Cast<UBlueprint>(SourceClass->ClassGeneratedBy))
181         Объявляет — FString UserTooltipData;
182         Если (FBlueprintEditorUtils::GetBlueprintVariableMetaData(VarBlueprint, VarName, VariableProperty->GetOwnerStruct(), FBlueprintMetadata::MD_Tooltip, UserTooltipData))
184           Записывает в SubTooltip значение FText::FromString(UserTooltipData)
189   Объявляет — bool const bHasLocalRepNotify = K2Node_VariableSetImpl::PropertyHasLocalRepNotify(VariableProperty);
190   Объявляет — bool const bFieldNotify = VariableProperty->HasMetaData(FBlueprintMetadata::MD_FieldNotify);
191   Если (bHasLocalRepNotify)
193     Вызывает Args.Add(TEXT("ReplicationNotifyName"), FText::FromName(VariableProperty->RepNotifyFunc))
195   Если (!SubTooltip.IsEmpty())
197     Вызывает Args.Add(TEXT("PropertyTooltip"), SubTooltip)
198     Если (bHasLocalRepNotify && bFieldNotify)
200       Записывает в TextFormat значение LOCTEXT("SetVariablePropertyWithRepNotifyWithBroadcast_Tooltip", "Set the value of variable {VarName} and call {ReplicationNotifyName} with broadcast.\n{PropertyTooltip}")
202     Иначе
202       Если (bHasLocalRepNotify)
204         Записывает в TextFormat значение LOCTEXT("SetVariablePropertyWithRepNotify_Tooltip", "Set the value of variable {VarName} and call {ReplicationNotifyName}\n{PropertyTooltip}")
206       Иначе
206         Если (bFieldNotify)
208           Записывает в TextFormat значение LOCTEXT("SetVariablePropertyWithBroadcast_Tooltip", "Set the value of variable {VarName} and broadcast.\n{PropertyTooltip}")
210         Иначе
212           Записывает в TextFormat значение LOCTEXT("SetVariableProperty_Tooltip", "Set the value of variable {VarName}\n{PropertyTooltip}")
215   Иначе
215     Если (bHasLocalRepNotify && bFieldNotify)
217       Записывает в TextFormat значение LOCTEXT("SetVariableWithRepNotifyWithBroadcast_Tooltip", "Set the value of variable {VarName} and call {ReplicationNotifyName} with broadcast.")
219     Иначе
219       Если (bHasLocalRepNotify)
221         Записывает в TextFormat значение LOCTEXT("SetVariableWithRepNotify_Tooltip", "Set the value of variable {VarName} and call {ReplicationNotifyName}")
223       Иначе
223         Если (bFieldNotify)
225           Записывает в TextFormat значение LOCTEXT("SetVariableWithBroadcast_Tooltip", "Set the value of variable {VarName} and broadcast")
229 Если (TextFormat.IsEmpty())
231   Возвращает K2Node_VariableSetImpl::GetBaseTooltip(VarName)
233 Иначе
235   Вызывает Args.Add(TEXT("VarName"), FText::FromName(VarName))
236   Возвращает FText::Format(TextFormat, Args)
```

<a id="sym-1012468"></a>

## UK2Node_VariableSet::GetBlueprintVarTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 240 · function

```
FText UK2Node_VariableSet::GetBlueprintVarTooltip(FBPVariableDescription const & VarDesc)
```

AST · строки 240–256

```
242 Объявляет — int32 const MetaIndex = VarDesc.FindMetaDataEntryIndexForKey(FBlueprintMetadata::MD_Tooltip);
243 Объявляет — bool const bHasTooltipData = (MetaIndex != INDEX_NONE);
245 Если (bHasTooltipData)
247   Объявляет — FString UserTooltipData = VarDesc.GetMetaData(FBlueprintMetadata::MD_Tooltip);
249   Объявляет — FFormatNamedArguments Args;
250   Вызывает Args.Add(TEXT("VarName"), FText::FromName(VarDesc.VarName))
251   Вызывает Args.Add(TEXT("UserTooltip"), FText::FromString(UserTooltipData))
253   Возвращает FText::Format(LOCTEXT("SetBlueprintVariable_Tooltip", "Set the value of variable {VarName}\n{UserTooltip}"), Args)
255 Возвращает K2Node_VariableSetImpl::GetBaseTooltip(VarDesc.VarName)
```

<a id="sym-1012469"></a>

## UK2Node_VariableSet::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 258 · function

```
FText UK2Node_VariableSet::GetTooltipText() const
```

AST · строки 258–276

```
260 Если (CachedTooltip.IsOutOfDate(this))
262   Если (FProperty* Property = GetPropertyForVariable())
264     Вызывает CachedTooltip.SetCachedText(GetPropertyTooltip(Property), this)
266   Иначе
266     Если (FBPVariableDescription const* VarDesc = GetBlueprintVarDescription())
268       Вызывает CachedTooltip.SetCachedText(GetBlueprintVarTooltip(*VarDesc), this)
270     Иначе
272       Вызывает CachedTooltip.SetCachedText(K2Node_VariableSetImpl::GetBaseTooltip(GetVarName()), this)
275 Возвращает CachedTooltip
```

<a id="sym-1012470"></a>

## UK2Node_VariableSet::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 278 · function

```
FText UK2Node_VariableSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 278–342

```
280 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
283 Объявляет — FName InputPinName;
284 Объявляет — int32 NumInputsFound = 0;
286 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
288   Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
289   Если ((Pin->Direction == EGPD_Input) && (!K2Schema->IsMetaPin(*Pin)))
291     Операция — ++NumInputsFound
292     Записывает в InputPinName значение Pin->PinName
296 Объявляет — const bool bHasLocalRepNotify = HasLocalRepNotify();
297 Объявляет — const bool bIsFieldNotify = IsFieldNotifyProperty();
298 Если (NumInputsFound != 1)
300   Если (bHasLocalRepNotify && bIsFieldNotify)
302     Возвращает NSLOCTEXT("K2Node", "SetWithNotifyWithBroadcast", "Set with Notify and Broadcast")
304   Иначе
304     Если (bHasLocalRepNotify)
306       Возвращает NSLOCTEXT("K2Node", "SetWithNotify", "Set with Notify")
308     Иначе
308       Если (bIsFieldNotify)
310         Возвращает NSLOCTEXT("K2Node", "SetWithBroadcast", "Set with Broadcast")
312   Возвращает NSLOCTEXT("K2Node", "Set", "Set")
318 Иначе
318   Если (CachedNodeTitle.IsOutOfDate(this))
320     Объявляет — FFormatNamedArguments Args;
321     Вызывает Args.Add(TEXT("PinName"), FText::FromName(InputPinName))
324     Если (bHasLocalRepNotify && bIsFieldNotify)
326       Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SetWithNotifyWithBroadcastPinName", "Set with Notify and Broadcast {PinName}"), Args), this)
328     Иначе
328       Если (bHasLocalRepNotify)
330         Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SetWithNotifyPinName", "Set with Notify {PinName}"), Args), this)
332       Иначе
332         Если (bIsFieldNotify)
334           Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SetWithBroadcastPinName", "Set with Broadcast {PinName}"), Args), this)
336         Иначе
338           Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SetPinName", "Set {PinName}"), Args), this)
341 Возвращает CachedNodeTitle
```

<a id="sym-1012471"></a>

## UK2Node_VariableSet::HasLocalRepNotify

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 350 · function

```
bool UK2Node_VariableSet::HasLocalRepNotify() const
```

AST · строки 350–353

```
352 Возвращает K2Node_VariableSetImpl::PropertyHasLocalRepNotify(GetPropertyForVariable())
```

<a id="sym-1012472"></a>

## UK2Node_VariableSet::ShouldFlushDormancyOnSet

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 355 · function

```
bool UK2Node_VariableSet::ShouldFlushDormancyOnSet() const
```

AST · строки 355–366

```
357 Объявляет — const UClass* VariableSourceClass = GetVariableSourceClass();
358 Если (VariableSourceClass == nullptr || !VariableSourceClass->IsChildOf(AActor::StaticClass()))
360   Возвращает false
364 Объявляет — FProperty* Property = FindFProperty<FProperty>(VariableSourceClass, GetVarName());
365 Возвращает (Property && (Property->PropertyFlags & CPF_Net))
```

<a id="sym-1012473"></a>

## UK2Node_VariableSet::IsNetProperty

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 368 · function

```
bool UK2Node_VariableSet::IsNetProperty() const
```

AST · строки 368–372

```
370 Объявляет — FProperty* Property = GetPropertyForVariable();
371 Возвращает Property && (Property->PropertyFlags & CPF_Net)
```

<a id="sym-1012474"></a>

## UK2Node_VariableSet::GetRepNotifyName

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 374 · function

```
FName UK2Node_VariableSet::GetRepNotifyName() const
```

AST · строки 374–381

```
376 Если (FProperty* Property = GetPropertyForVariable())
378   Возвращает Property->RepNotifyFunc
380 Возвращает NAME_None
```

<a id="sym-1012475"></a>

## UK2Node_VariableSet::IsFieldNotifyProperty

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 383 · function

```
bool UK2Node_VariableSet::IsFieldNotifyProperty() const
```

AST · строки 383–387

```
385 Объявляет — FProperty* Property = GetPropertyForVariable();
386 Возвращает Property ? Property->HasMetaData(FBlueprintMetadata::MD_FieldNotify) : false
```

<a id="sym-1012476"></a>

## UK2Node_VariableSet::HasFieldNotificationBroadcast

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 389 · function

```
bool UK2Node_VariableSet::HasFieldNotificationBroadcast() const
```

AST · строки 389–393

```
391 Объявляет — FProperty* Property = GetPropertyForVariable();
392 Возвращает Property ? FKismetCompilerUtilities::IsPropertyUsesFieldNotificationSetValueAndBroadcast(Property) : false
```

<a id="sym-1012477"></a>

## UK2Node_VariableSet::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 395 · function

```
FNodeHandlingFunctor * UK2Node_VariableSet::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 395–398

```
397 Возвращает new FKCHandler_VariableSet(CompilerContext)
```

<a id="sym-1012478"></a>

## UK2Node_VariableSet::GetVariableOutputPinName

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 400 · function

```
FName UK2Node_VariableSet::GetVariableOutputPinName() const
```

Возвращает результат TEXT с аргументами "Output_Get". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает TEXT("Output_Get")
```

<a id="sym-1012479"></a>

## UK2Node_VariableSet::CreateOutputPinTooltip

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 405 · function

```
void UK2Node_VariableSet::CreateOutputPinTooltip()
```

AST · строки 405–410

```
407 Объявляет — UEdGraphPin* Pin = FindPin(GetVariableOutputPinName());
408 Вызывает check(Pin)
409 Записывает в Pin->PinToolTip значение NSLOCTEXT("K2Node", "SetPinOutputTooltip", "Retrieves the value of the variable, can use instead of a separate Get node").ToString()
```

<a id="sym-1012480"></a>

## UK2Node_VariableSet::GetPinNameOverride

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 412 · function

```
FText UK2Node_VariableSet::GetPinNameOverride(const UEdGraphPin & Pin) const
```

AST · строки 412–423

```
415 Если ( !Pin.bOrphanedPin && Pin.ParentPin == nullptr && (Pin.Direction == EGPD_Output || Pin.PinType.PinCategory == UEdGraphSchema_K2::PC_Exec))
419   Возвращает FText::GetEmpty()
422 Возвращает !Pin.PinFriendlyName.IsEmpty() ? Pin.PinFriendlyName : FText::FromName(Pin.PinName)
```

<a id="sym-1012481"></a>

## UK2Node_VariableSet::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 425 · function

```
void UK2Node_VariableSet::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 425–463

```
427 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
430 Если (!IsIntermediateNode())
432   Если (FProperty* Property = GetPropertyForVariable())
434     Объявляет — const FBlueprintEditorUtils::EPropertyWritableState PropertyWritableState = FBlueprintEditorUtils::IsPropertyWritableInBlueprint(GetBlueprint(), Property);
436     Если (PropertyWritableState != FBlueprintEditorUtils::EPropertyWritableState::Writable)
438       Объявляет — FFormatNamedArguments Args;
439       Если (UObject* Class = Property->GetOwner<UObject>())
441         Вызывает Args.Add(TEXT("VariableName"), FText::AsCultureInvariant(FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Property->GetName())))
443       Иначе
445         Вызывает Args.Add(TEXT("VariableName"), FText::AsCultureInvariant(Property->GetName()))
448       Если (PropertyWritableState == FBlueprintEditorUtils::EPropertyWritableState::BlueprintReadOnly || PropertyWritableState == FBlueprintEditorUtils::EPropertyWritableState::NotBlueprintVisible)
450         Вызывает MessageLog.Error(*FText::Format(LOCTEXT("UnableToSet_NotWritable", "{VariableName} is not blueprint writable. @@"), Args).ToString(), this)
452       Иначе
452         Если (PropertyWritableState == FBlueprintEditorUtils::EPropertyWritableState::Private)
454           Вызывает MessageLog.Error(*LOCTEXT("UnableToSet_ReadOnly", "{VariableName} is private and not accessible in this context. @@").ToString(), this)
456         Иначе
458           Вызывает check(false)
```

<a id="sym-1012482"></a>

## UK2Node_VariableSet::ExpandNode

Source/Editor/BlueprintGraph/Private/K2Node_VariableSet.cpp, строка 465 · function

```
void UK2Node_VariableSet::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 465–560

```
467 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
469 Если (CompilerContext.bIsFullCompile)
471   Объявляет — FProperty* VariableProperty = GetPropertyForVariable();
473   Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
475   Если (UEdGraphPin* VariableGetPin = FindPin(GetVariableOutputPinName()))
478     Если (VariableGetPin->LinkedTo.Num())
480       Если (VariableProperty)
482         Объявляет — UK2Node_VariableGet* VariableGetNode = CompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(this, SourceGraph);
483         Записывает в VariableGetNode->VariableReference значение VariableReference
484         Вызывает VariableGetNode->AllocateDefaultPins()
485         Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(VariableGetNode, this)
486         Вызывает CompilerContext.MovePinLinksToIntermediate(*VariableGetPin, *VariableGetNode->FindPin(GetVarName()))
489         Объявляет — UEdGraphPin* SetSelfPin = K2Schema->FindSelfPin(*this, EGPD_Input);
490         Объявляет — UEdGraphPin* GetSelfPin = K2Schema->FindSelfPin(*VariableGetNode, EGPD_Input);
491         Если (SetSelfPin && GetSelfPin)
493           Вызывает CompilerContext.CopyPinLinksToIntermediate(*SetSelfPin, *GetSelfPin)
497     Вызывает Pins.Remove(VariableGetPin)
498     Вызывает VariableGetPin->MarkAsGarbage()
502   Если (VariableProperty)
505     Объявляет — const FString& SetFunctionName = VariableProperty->GetMetaData(FBlueprintMetadata::MD_PropertySetFunction);
506     Если (!SetFunctionName.IsEmpty())
508       Объявляет — UClass* OwnerClass = VariableProperty->GetOwnerClass();
509       Объявляет — UFunction* SetFunction = OwnerClass->FindFunctionByName(*SetFunctionName);
510       Если (!SetFunction)
512         Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSetter", "Setter function not found for @@").ToString(), this)
513         Завершает вызов без значения
516       Объявляет — UK2Node_CallFunction* CallFuncNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
517       Вызывает CallFuncNode->SetFromFunction(SetFunction)
518       Вызывает CallFuncNode->AllocateDefaultPins()
521       Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CallFuncNode->GetExecPin())
524       Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UEdGraphSchema_K2::PN_Then, EGPD_Output), *CallFuncNode->GetThenPin())
527       Если (UEdGraphPin* SetSelfPin = K2Schema->FindSelfPin(*this, EGPD_Input))
529         Вызывает CompilerContext.MovePinLinksToIntermediate(*SetSelfPin, *K2Schema->FindSelfPin(*CallFuncNode, EGPD_Input))
533       Объявляет — UEdGraphPin* SetFunctionValuePin = nullptr;
534       Перебор — for (UEdGraphPin* CallFuncPin : CallFuncNode->Pins)
536         Если (!K2Schema->IsMetaPin(*CallFuncPin))
538           Вызывает check(CallFuncPin->Direction == EGPD_Input)
539           Записывает в SetFunctionValuePin значение CallFuncPin
540           Выходит из ближайшего цикла или switch — break;
543       Вызывает check(SetFunctionValuePin)
545       Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(GetVarName(), EGPD_Input), *SetFunctionValuePin)
547     Иначе
547       Если (HasFieldNotificationBroadcast())
549         Объявляет — TTuple<UEdGraphPin*, UEdGraphPin*> ExecThenPins = FKismetCompilerUtilities::GenerateFieldNotificationSetNode(CompilerContext, SourceGraph, this, FindPinChecked(UEdGraphSchema_K2::PN_Self), VariableProperty, VariableReference, HasLocalRepNotify(), ShouldFlushDormancyOnSet(), IsNetProperty());
552         Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *ExecThenPins.Get<0>())
555         Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UEdGraphSchema_K2::PN_Then, EGPD_Output), *ExecThenPins.Get<1>())
```

<a id="sym-1012483"></a>

## FKCHandler_VariableSetRef::FKCHandler_VariableSetRef

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 42 · function

```
FKCHandler_VariableSetRef::FKCHandler_VariableSetRef(FKismetCompilerContext & InCompilerContext)
```

AST · строки 42–45

```
43 Инициализирует — : FKCHandler_VariableSet(InCompilerContext)
44 Пустое тело функции.
```

<a id="sym-1012484"></a>

## FKCHandler_VariableSetRef::RegisterNets

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 47 · function

```
void FKCHandler_VariableSetRef::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 47–80

```
49 Объявляет — UK2Node_VariableSetRef* VarRefNode = CastChecked<UK2Node_VariableSetRef>(Node);
50 Объявляет — UEdGraphPin* ValuePin = VarRefNode->GetValuePin();
51 Вызывает ValidateAndRegisterNetIfLiteral(Context, ValuePin)
59 Объявляет — using namespace UE::KismetCompiler;
61 Объявляет — UEdGraphPin* VariablePin = VarRefNode->GetTargetPin();
62 Объявляет — UEdGraphPin* VariablePinNet = FEdGraphUtilities::GetNetFromPin(VariablePin);
63 Объявляет — UEdGraphPin* ValuePinNet = FEdGraphUtilities::GetNetFromPin(ValuePin);
65 Если ((VariablePinNet != nullptr) && (ValuePinNet != nullptr))
67   Объявляет — CastingUtils::FConversion Conversion = CastingUtils::GetFloatingPointConversion(*ValuePinNet, *VariablePinNet);
70   Если (Conversion.Type != CastingUtils::FloatingPointCastType::None)
72     Вызывает check(!ImplicitCastMap.Contains(VarRefNode))
74     Объявляет — FBPTerminal* NewTerminal = CastingUtils::MakeImplicitCastTerminal(Context, VariablePinNet);
76     Вызывает ImplicitCastMap.Add(VarRefNode, CastingUtils::FImplicitCastParams{Conversion, NewTerminal, Node})
```

<a id="sym-1012485"></a>

## FKCHandler_VariableSetRef::Compile

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 82 · function

```
void FKCHandler_VariableSetRef::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 82–92

```
84 Объявляет — UK2Node_VariableSetRef* VarRefNode = CastChecked<UK2Node_VariableSetRef>(Node);
85 Объявляет — UEdGraphPin* VarTargetPin = VarRefNode->GetTargetPin();
86 Объявляет — UEdGraphPin* ValuePin = VarRefNode->GetValuePin();
88 Вызывает InnerAssignment(Context, Node, VarTargetPin, ValuePin)
91 Вызывает GenerateSimpleThenGoto(Context, *Node)
```

<a id="sym-1012486"></a>

## FKCHandler_VariableSetRef::InnerAssignment

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 96 · function

```
void FKCHandler_VariableSetRef::InnerAssignment(FKismetFunctionContext & Context,UEdGraphNode * Node,UEdGraphPin * VariablePin,UEdGraphPin * ValuePin)
```

AST · строки 96–157

```
98 Объявляет — UEdGraphPin* VariablePinNet = FEdGraphUtilities::GetNetFromPin(VariablePin);
99 Объявляет — UEdGraphPin* ValuePinNet = FEdGraphUtilities::GetNetFromPin(ValuePin);
101 Объявляет — FBPTerminal** VariableTerm = Context.NetMap.Find(VariablePin);
102 Если (VariableTerm == nullptr)
104   Записывает в VariableTerm значение Context.NetMap.Find(VariablePinNet)
107 Объявляет — FBPTerminal** ValueTerm = Context.LiteralHackMap.Find(ValuePin);
108 Если (ValueTerm == nullptr)
110   Записывает в ValueTerm значение Context.NetMap.Find(ValuePinNet)
113 Если ((VariableTerm != nullptr) && (ValueTerm != nullptr))
115   Объявляет — FBPTerminal* LHSTerm = *VariableTerm;
116   Объявляет — FBPTerminal* RHSTerm = *ValueTerm;
119   Объявляет — using namespace UE::KismetCompiler;
121   Объявляет — UK2Node_VariableSetRef* VarRefNode = CastChecked<UK2Node_VariableSetRef>(Node);
122   Если (CastingUtils::FImplicitCastParams* CastParams = ImplicitCastMap.Find(VarRefNode))
124     Вызывает CastingUtils::InsertImplicitCastStatement(Context, *CastParams, RHSTerm)
126     Записывает в RHSTerm значение CastParams->TargetTerminal
128     Вызывает ImplicitCastMap.Remove(VarRefNode)
131     Вызывает CastingUtils::RemoveRegisteredImplicitCast(Context, VariablePin)
132     Вызывает CastingUtils::RemoveRegisteredImplicitCast(Context, ValuePin)
136   Объявляет — FBlueprintCompiledStatement& Statement = Context.AppendStatementForNode(Node);
137   Записывает в Statement.Type значение KCST_Assignment
138   Записывает в Statement.LHS значение LHSTerm
139   Вызывает Statement.RHS.Add(RHSTerm)
141   Если (!(*VariableTerm)->IsTermWritable())
143     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("WriteConst_Error", "Cannot write to const @@").ToString(), VariablePin)
146 Иначе
148   Если (VariablePin != ValuePin)
150     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveValueIntoVariablePin_Error", "Failed to resolve term @@ passed into @@").ToString(), ValuePin, VariablePin)
152   Иначе
154     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveTermPassed_Error", "Failed to resolve term passed into @@").ToString(), VariablePin)
```

<a id="sym-1012487"></a>

## UK2Node_VariableSetRef::UK2Node_VariableSetRef

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 162 · function

```
UK2Node_VariableSetRef::UK2Node_VariableSetRef(const FObjectInitializer & ObjectInitializer)
```

AST · строки 162–165

```
163 Инициализирует — : Super(ObjectInitializer)
164 Пустое тело функции.
```

<a id="sym-1012488"></a>

## UK2Node_VariableSetRef::AllocateDefaultPins

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 167 · function

```
void UK2Node_VariableSetRef::AllocateDefaultPins()
```

AST · строки 167–177

```
169 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
170 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
172 Объявляет — UEdGraphNode::FCreatePinParams PinParams;
173 Записывает в PinParams.bIsReference значение true
174 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, TargetVarPinName, PinParams)
176 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, VarValuePinName)
```

<a id="sym-1012489"></a>

## UK2Node_VariableSetRef::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 179 · function

```
void UK2Node_VariableSetRef::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 179–202

```
181 Вызывает AllocateDefaultPins()
184 Объявляет — UEdGraphPin* OldTargetPin = nullptr;
185 Перебор — for (UEdGraphPin* CurrPin : OldPins)
187   Если (CurrPin->PinName == TargetVarPinName)
189     Записывает в OldTargetPin значение CurrPin
190     Выходит из ближайшего цикла или switch — break;
194 Если ( OldTargetPin )
196   Объявляет — UEdGraphPin* NewTargetPin = GetTargetPin();
197   Вызывает CoerceTypeFromPin(OldTargetPin)
199 Вызывает CachedNodeTitle.MarkDirty()
201 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-1012490"></a>

## UK2Node_VariableSetRef::GetTooltipText

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 204 · function

```
FText UK2Node_VariableSetRef::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SetValueOfRefVariable", "Set the value of the connected pass-by-ref variable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает NSLOCTEXT("K2Node", "SetValueOfRefVariable", "Set the value of the connected pass-by-ref variable")
```

<a id="sym-1012491"></a>

## UK2Node_VariableSetRef::GetNodeTitle

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 209 · function

```
FText UK2Node_VariableSetRef::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 209–226

```
211 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
213 Объявляет — UEdGraphPin* TargetPin = GetTargetPin();
214 Если ((TargetPin == nullptr) || (TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard))
216   Возвращает NSLOCTEXT("K2Node", "SetRefVarNodeTitle", "Set By-Ref Var")
218 Иначе
218   Если (CachedNodeTitle.IsOutOfDate(this))
220     Объявляет — FFormatNamedArguments Args;
221     Вызывает Args.Add(TEXT("PinType"), Schema->TypeToText(TargetPin->PinType))
223     Вызывает CachedNodeTitle.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "SetRefVarNodeTitle_Typed", "Set {PinType}"), Args), this)
225 Возвращает CachedNodeTitle
```

<a id="sym-1012492"></a>

## UK2Node_VariableSetRef::IsActionFilteredOut

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 228 · function

```
bool UK2Node_VariableSetRef::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 228–243

```
231 Объявляет — bool bIsFilteredOut = false;
232 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
234 Перебор — for (UEdGraphPin* Pin : FilterContext.Pins)
236   Если (Pin->Direction == EGPD_Output && Pin->PinType.bIsReference == true)
238     Записывает в bIsFilteredOut значение false
239     Выходит из ближайшего цикла или switch — break;
242 Возвращает bIsFilteredOut
```

<a id="sym-1012493"></a>

## UK2Node_VariableSetRef::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 245 · function

```
void UK2Node_VariableSetRef::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 245–289

```
247 Вызывает Super::NotifyPinConnectionListChanged(Pin)
249 Объявляет — UEdGraphPin* TargetPin = GetTargetPin();
250 Объявляет — UEdGraphPin* ValuePin = GetValuePin();
252 Если ( (Pin == TargetPin) || (Pin == ValuePin) )
254   Объявляет — UEdGraphPin* ConnectedToPin = (Pin->LinkedTo.Num() > 0) ? Pin->LinkedTo[0] : nullptr;
255   Вызывает CoerceTypeFromPin(ConnectedToPin)
258   Если (TargetPin->LinkedTo.Num() == 0 && ValuePin->LinkedTo.Num() == 0)
261     Объявляет — auto TryRecombineSubPins = [](UEdGraphPin* ParentPin) { if (!ParentPin->SubPins.IsEmpty()) { const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>(); K2Schema->RecombinePin(ParentPin->SubPins[0]); } };
271     Записывает в TargetPin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
272     Записывает в TargetPin->PinType.PinSubCategory значение NAME_None
273     Записывает в TargetPin->PinType.PinSubCategoryObject значение nullptr
274     Вызывает TargetPin->BreakAllPinLinks()
275     Вызывает TryRecombineSubPins(TargetPin)
277     Записывает в ValuePin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
278     Записывает в ValuePin->PinType.PinSubCategory значение NAME_None
279     Записывает в ValuePin->PinType.PinSubCategoryObject значение nullptr
280     Вызывает ValuePin->BreakAllPinLinks()
281     Вызывает TryRecombineSubPins(ValuePin)
284   Вызывает CachedNodeTitle.MarkDirty()
287   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-1012494"></a>

## UK2Node_VariableSetRef::NotifyPinConnectionListChanged::__anon107441bd0102

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 262 · function

```
UK2Node_VariableSetRef::NotifyPinConnectionListChanged::__anon107441bd0102(UEdGraphPin* ParentPin)
```

Лямбда AST · строки 262–268

```
261 Захват лямбды — []
263 Если (!ParentPin->SubPins.IsEmpty())
265   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
266   Вызывает K2Schema->RecombinePin(ParentPin->SubPins[0])
```

<a id="sym-1012495"></a>

## UK2Node_VariableSetRef::CoerceTypeFromPin

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 291 · function

```
void UK2Node_VariableSetRef::CoerceTypeFromPin(const UEdGraphPin * Pin)
```

AST · строки 291–312

```
293 Объявляет — UEdGraphPin* TargetPin = GetTargetPin();
294 Объявляет — UEdGraphPin* ValuePin = GetValuePin();
296 Вызывает check(TargetPin && ValuePin)
298 Если ( Pin && (Pin->PinType.PinCategory != UEdGraphSchema_K2::PC_Wildcard || ( Pin->PinType.PinCategory == TargetPin->PinType.PinCategory && Pin->PinType.PinCategory == ValuePin->PinType.PinCategory ) ) )
304   Вызывает check((Pin != TargetPin) || (Pin->PinType.bIsReference && !Pin->PinType.IsContainer()))
306   Записывает в TargetPin->PinType значение Pin->PinType
307   Записывает в TargetPin->PinType.bIsReference значение true
309   Записывает в ValuePin->PinType значение Pin->PinType
310   Записывает в ValuePin->PinType.bIsReference значение false
```

<a id="sym-1012496"></a>

## UK2Node_VariableSetRef::GetTargetPin

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 314 · function

```
UEdGraphPin * UK2Node_VariableSetRef::GetTargetPin() const
```

Возвращает результат FindPin с аргументами TargetVarPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает FindPin(TargetVarPinName)
```

<a id="sym-1012497"></a>

## UK2Node_VariableSetRef::GetValuePin

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 319 · function

```
UEdGraphPin * UK2Node_VariableSetRef::GetValuePin() const
```

Возвращает результат FindPin с аргументами VarValuePinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает FindPin(VarValuePinName)
```

<a id="sym-1012498"></a>

## UK2Node_VariableSetRef::CreateNodeHandler

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 324 · function

```
FNodeHandlingFunctor * UK2Node_VariableSetRef::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 324–327

```
326 Возвращает new FKCHandler_VariableSetRef(CompilerContext)
```

<a id="sym-1012499"></a>

## UK2Node_VariableSetRef::GetMenuActions

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 329 · function

```
void UK2Node_VariableSetRef::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 329–347

```
335 Объявляет — UClass* ActionKey = GetClass();
340 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
342   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
343   Вызывает check(NodeSpawner != nullptr)
345   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1012500"></a>

## UK2Node_VariableSetRef::GetMenuCategory

Source/Editor/BlueprintGraph/Private/K2Node_VariableSetRef.cpp, строка 349 · function

```
FText UK2Node_VariableSetRef::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Variables. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Variables)
```

<a id="sym-1012501"></a>

## FKCHandler_MakeStruct::FindStructPinChecked

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 41 · function

```
UEdGraphPin * FKCHandler_MakeStruct::FindStructPinChecked(UEdGraphNode * Node) const
```

AST · строки 41–55

```
43 Вызывает check(Node)
44 Объявляет — UEdGraphPin* OutputPin = nullptr;
45 Перебор — for (UEdGraphPin* Pin : Node->Pins)
47   Если (Pin && (EGPD_Output == Pin->Direction) && !CompilerContext.GetSchema()->IsMetaPin(*Pin))
49     Записывает в OutputPin значение Pin
50     Выходит из ближайшего цикла или switch — break;
53 Вызывает check(OutputPin)
54 Возвращает OutputPin
```

<a id="sym-1012502"></a>

## FKCHandler_MakeStruct::FKCHandler_MakeStruct

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 57 · function

```
FKCHandler_MakeStruct::FKCHandler_MakeStruct(FKismetCompilerContext & InCompilerContext)
```

AST · строки 57–61

```
58 Инициализирует — : FNodeHandlingFunctor(InCompilerContext) , bAutoGenerateGotoForPure(true)
60 Пустое тело функции.
```

<a id="sym-1012503"></a>

## FKCHandler_MakeStruct::RegisterNets

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 63 · function

```
void FKCHandler_MakeStruct::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

AST · строки 63–78

```
65 Объявляет — UK2Node_MakeStruct* Node = CastChecked<UK2Node_MakeStruct>(InNode);
66 Если (nullptr == Node->StructType)
68   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_UnknownStructure_Error", "Unknown structure to break for @@").ToString(), Node)
69   Завершает вызов без значения
72 Если (!UK2Node_MakeStruct::CanBeMade(Node->StructType, Node->IsIntermediateNode()))
74   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_Error", "The structure @@ is not a BlueprintType. ").ToString(), Node)
75   Завершает вызов без значения
77 Возвращает RegisterNetsImpl(Context, Node)
```

<a id="sym-1012504"></a>

## FKCHandler_MakeStruct::RegisterNetsImpl

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 80 · function

```
void FKCHandler_MakeStruct::RegisterNetsImpl(FKismetFunctionContext & Context,UK2Node_MakeStruct * Node)
```

AST · строки 80–102

```
82 Вызывает FNodeHandlingFunctor::RegisterNets(Context, Node)
84 Объявляет — UEdGraphPin* OutputPin = FindStructPinChecked(Node);
85 Объявляет — UEdGraphPin* Net = FEdGraphUtilities::GetNetFromPin(OutputPin);
86 Вызывает check(Net)
87 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(Net);
88 Объявляет — FBPTerminal* Term = FoundTerm ? *FoundTerm : nullptr;
90 Если (Term == nullptr)
92   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_NoTerm_Error", "Failed to generate a term for the @@ pin; was it a struct reference that was left unset?").ToString(), OutputPin)
94 Иначе
96   Объявляет — UStruct* StructInTerm = Cast<UStruct>(Term->Type.PinSubCategoryObject.Get());
97   Если (nullptr == StructInTerm || !StructInTerm->IsChildOf(Node->StructType))
99     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_NoMatch_Error", "Structures don't match for @@").ToString(), Node)
```

<a id="sym-1012505"></a>

## FKCHandler_MakeStruct::RegisterNet

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 105 · function

```
void FKCHandler_MakeStruct::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 105–112

```
107 Если (!Net->bDefaultValueIsIgnored)
109   Объявляет — FBPTerminal* Term = Context.CreateLocalTerminalFromPinAutoChooseScope(Net, Context.NetNameMap->MakeValidName(Net));
110   Вызывает Context.NetMap.Add(Net, Term)
```

<a id="sym-1012506"></a>

## FKCHandler_MakeStruct::RegisterLiteral

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 114 · function

```
FBPTerminal * FKCHandler_MakeStruct::RegisterLiteral(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 114–122

```
116 Объявляет — FBPTerminal* ReturnTerm = nullptr;
117 Если (!Net->bDefaultValueIsIgnored)
119   Записывает в ReturnTerm значение FNodeHandlingFunctor::RegisterLiteral(Context, Net)
121 Возвращает ReturnTerm
```

<a id="sym-1012507"></a>

## FKCHandler_MakeStruct::Compile

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 124 · function

```
void FKCHandler_MakeStruct::Compile(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

AST · строки 124–250

```
126 Объявляет — UK2Node_MakeStruct* Node = CastChecked<UK2Node_MakeStruct>(InNode);
127 Если (NULL == Node->StructType)
129   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MakeStruct_UnknownStructure_Error", "Unknown structure to break for @@").ToString(), Node)
130   Завершает вызов без значения
133 Объявляет — UEdGraphPin* StructPin = FindStructPinChecked(Node);
134 Объявляет — UEdGraphPin* OutputStructNet = FEdGraphUtilities::GetNetFromPin(StructPin);
135 Объявляет — FBPTerminal** FoundTerm = Context.NetMap.Find(OutputStructNet);
136 Объявляет — FBPTerminal* OutputStructTerm = FoundTerm ? *FoundTerm : NULL;
137 Вызывает check(OutputStructTerm)
141 Объявляет — TMap<FProperty*, bool> OverrideProperties;
143 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
145 Перебор — for (UEdGraphPin* Pin : Node->Pins)
147   Если (Pin && !Pin->bOrphanedPin && (Pin != StructPin) && (Pin->Direction == EGPD_Input) && !Schema->IsMetaPin(*Pin))
149     Объявляет — FProperty* BoundProperty = FindFProperty<FProperty>(Node->StructType, Pin->PinName);
150     Вызывает check(BoundProperty)
153     Если (!Pin->bNotConnectable)
155       Если (FBPTerminal** FoundSrcTerm = Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(Pin)))
157         Объявляет — FBPTerminal* SrcTerm = FoundSrcTerm ? *FoundSrcTerm : nullptr;
158         Вызывает check(SrcTerm)
160         Объявляет — FBPTerminal* DstTerm = Context.CreateLocalTerminal();
161         Вызывает DstTerm->CopyFromPin(Pin, Context.NetNameMap->MakeValidName(Pin))
162         Записывает в DstTerm->AssociatedVarProperty значение BoundProperty
163         Записывает в DstTerm->Context значение OutputStructTerm
165         Вызывает FKismetCompilerUtilities::CreateObjectAssignmentStatement(Context, Node, SrcTerm, DstTerm)
179     Объявляет — FBoolProperty* OverrideProperty = Node->GetOverrideConditionForProperty(BoundProperty);
180     Если (OverrideProperty && OverrideProperty->HasAllPropertyFlags(CPF_BlueprintVisible) && !OverrideProperty->HasAllPropertyFlags(CPF_BlueprintReadOnly))
183       Объявляет — const FOptionalPinFromProperty* BoundPropertyEntryPtr = Node->ShowPinForProperties.FindByPredicate([BoundProperty](const FOptionalPinFromProperty& PropertyEntry) { // If we are showing the pin, then we are overriding the property return PropertyEntry.bHasOverridePin && PropertyEntry.bShowPin && PropertyEntry.PropertyName == BoundProperty->GetFName(); });
189       Если (BoundPropertyEntryPtr)
191         Объявляет — const FOptionalPinFromProperty& PropertyEntry = *BoundPropertyEntryPtr;
193         Если (!PropertyEntry.bIsOverridePinVisible || (PropertyEntry.bIsOverridePinVisible && !PropertyEntry.bIsOverrideEnabled && PropertyEntry.bIsSetValuePinVisible))
195           Вызывает CompilerContext.MessageLog.Warning(*LOCTEXT("MakeStruct_InvalidOverrideSetting", "Selected override setting on @@ in @@ is no longer a supported workflow and it is advised that you refactor your Blueprint to not use it!").ToString(), Pin, Node->GetBlueprint())
201         Если (PropertyEntry.bIsOverridePinVisible)
205           Вызывает OverrideProperties.Add(OverrideProperty, PropertyEntry.bIsOverrideEnabled)
213 Объявляет — TArray<FBlueprintCompiledStatement*>& StatementList = Context.StatementsPerNode.FindOrAdd(Node);
214 Цикл — for (auto OverridePropIt = OverrideProperties.CreateConstIterator(); OverridePropIt; ++OverridePropIt)
216   Объявляет — FProperty* OverrideProperty = OverridePropIt.Key();
217   Объявляет — const bool bIsOverrideEnabled = OverridePropIt.Value();
219   Объявляет — FEdGraphPinType PinType;
220   Вызывает Schema->ConvertPropertyToPinType(OverrideProperty, /*out*/ PinType)
223   Объявляет — FBPTerminal* OverrideTerm = new FBPTerminal();
224   Вызывает Context.VariableReferences.Add(OverrideTerm)
225   Записывает в OverrideTerm->Type значение PinType
226   Записывает в OverrideTerm->AssociatedVarProperty значение OverrideProperty
227   Записывает в OverrideTerm->Context значение OutputStructTerm
229   Объявляет — FBlueprintCompiledStatement* AssignBoolStatement = new FBlueprintCompiledStatement();
230   Записывает в AssignBoolStatement->Type значение KCST_Assignment
233   Объявляет — FBPTerminal* BoolTerm = Context.CreateLocalTerminal(ETerminalSpecification::TS_Literal);
234   Записывает в BoolTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Boolean
235   Записывает в BoolTerm->bIsLiteral значение true
236   Записывает в BoolTerm->Name значение bIsOverrideEnabled ? TEXT("true") : TEXT("false")
239   Записывает в AssignBoolStatement->LHS значение OverrideTerm
240   Вызывает AssignBoolStatement->RHS.Add(BoolTerm)
242   Вызывает Context.AllGeneratedStatements.Add(AssignBoolStatement)
243   Вызывает StatementList.Add(AssignBoolStatement)
246 Если (bAutoGenerateGotoForPure && !Node->IsNodePure())
248   Вызывает GenerateSimpleThenGoto(Context, *Node)
```

<a id="sym-1012508"></a>

## FKCHandler_MakeStruct::Compile::__anonf819dced0102

Source/Editor/BlueprintGraph/Private/MakeStructHandler.cpp, строка 184 · function

```
FKCHandler_MakeStruct::Compile::__anonf819dced0102(const FOptionalPinFromProperty& PropertyEntry)
```

Лямбда AST · строки 184–187

```
183 Захват лямбды — [BoundProperty]
186 Возвращает PropertyEntry.bHasOverridePin && PropertyEntry.bShowPin && PropertyEntry.PropertyName == BoundProperty->GetFName()
```

<a id="sym-1012509"></a>

## FKCHandler_MakeStruct::FKCHandler_MakeStruct

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 20 · prototype

```
FKCHandler_MakeStruct::FKCHandler_MakeStruct(FKismetCompilerContext & InCompilerContext)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012502)

<a id="sym-1012510"></a>

## FKCHandler_MakeStruct::FindStructPinChecked

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 22 · prototype

```
UEdGraphPin * FKCHandler_MakeStruct::FindStructPinChecked(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012501)

<a id="sym-1012511"></a>

## FKCHandler_MakeStruct::RegisterNets

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 24 · prototype

```
void FKCHandler_MakeStruct::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012503)

<a id="sym-1012512"></a>

## FKCHandler_MakeStruct::RegisterNet

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 25 · prototype

```
void FKCHandler_MakeStruct::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012505)

<a id="sym-1012513"></a>

## FKCHandler_MakeStruct::RegisterNetsImpl

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 26 · prototype

```
void FKCHandler_MakeStruct::RegisterNetsImpl(FKismetFunctionContext & Context,UK2Node_MakeStruct * Node)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012504)

<a id="sym-1012514"></a>

## FKCHandler_MakeStruct::RegisterLiteral

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 28 · prototype

```
FBPTerminal * FKCHandler_MakeStruct::RegisterLiteral(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012506)

<a id="sym-1012515"></a>

## FKCHandler_MakeStruct::Compile

Source/Editor/BlueprintGraph/Private/MakeStructHandler.h, строка 30 · prototype

```
void FKCHandler_MakeStruct::Compile(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012507)

<a id="sym-1012516"></a>

## KCHandler_MathExpressionHelper::CreateMap

Source/Editor/BlueprintGraph/Private/MathExpressionHandler.cpp, строка 45 · function

```
bool KCHandler_MathExpressionHelper::CreateMap(UEdGraphNode & KeyNode,UEdGraphNode & ValueNode,EEdGraphPinDirection KeyPinDirection,const UEdGraphSchema_K2 * Schema,TMap<UEdGraphPin *,UEdGraphPin * > & OutMap)
```

AST · строки 45–64

```
47 Вызывает check(Schema)
48 Перебор — for (UEdGraphPin* InnerInputPin : KeyNode.Pins)
50   Если (!InnerInputPin || InnerInputPin->Direction != KeyPinDirection)
52     Возвращает false
55   Объявляет — UEdGraphPin* OuterInputPin = ValueNode.FindPin(InnerInputPin->PinName);
56   Если (!OuterInputPin || !Schema->ArePinsCompatible(InnerInputPin, OuterInputPin, nullptr, false))
59     Возвращает false
61   Вызывает OutMap.Add(InnerInputPin, OuterInputPin)
63 Возвращает true
```

<a id="sym-1012517"></a>

## FKCHandler_MathExpression::CanBeCalledByMathExpression

Source/Editor/BlueprintGraph/Private/MathExpressionHandler.cpp, строка 67 · function

```
bool FKCHandler_MathExpression::CanBeCalledByMathExpression(const UFunction * Function)
```

AST · строки 67–88

```
69 Объявляет — bool bGoodFunction = (nullptr != Function) && Function->HasAllFunctionFlags(FUNC_Static | FUNC_BlueprintPure | FUNC_Final | FUNC_Native) && !Function->HasAnyFunctionFlags(FUNC_BlueprintAuthorityOnly | FUNC_BlueprintCosmetic) && !Function->GetOuterUClass()->IsChildOf(UInterface::StaticClass());
73 Если (!bGoodFunction)
75   Возвращает false
78 Цикл — for (TFieldIterator<const FProperty> It(Function); It && (It->PropertyFlags & CPF_Parm); ++It)
80   Объявляет — const FProperty* Property = *It;
81   Объявляет — const bool bGoodProperty = Property && (!Property->HasAnyPropertyFlags(CPF_OutParm) || Property->HasAllPropertyFlags(CPF_ReturnParm));
82   Если (!bGoodProperty)
84     Возвращает false
87 Возвращает true
```

<a id="sym-1012518"></a>

## FKCHandler_MathExpression::GenerateFunctionRPN

Source/Editor/BlueprintGraph/Private/MathExpressionHandler.cpp, строка 90 · function

```
FBlueprintCompiledStatement * FKCHandler_MathExpression::GenerateFunctionRPN(UEdGraphNode * CurrentNode,FKismetFunctionContext & Context,UK2Node_MathExpression & MENode,FBPTerminal * ResultTerm,TMap<UEdGraphPin *,UEdGraphPin * > & InnerToOuterInput)
```

AST · строки 90–211

```
92 Объявляет — UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(CurrentNode);
93 Объявляет — UFunction* Function = CallFunctionNode ? CallFunctionNode->GetTargetFunction() : nullptr;
94 Если (!CanBeCalledByMathExpression(Function))
96   Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("WrongFunction_ErrorFmt", "Function '{0}' cannot be called inside Math Expression @@ - @@"), FText::FromString(GetNameSafe(Function))).ToString(), CallFunctionNode, &MENode)
97   Возвращает nullptr
100 Объявляет — FBlueprintCompiledStatement* Statement = new FBlueprintCompiledStatement();
101 Записывает в Statement->FunctionToCall значение Function
102 Записывает в Statement->FunctionContext значение nullptr
103 Записывает в Statement->Type значение KCST_CallFunction
104 Записывает в Statement->LHS значение ResultTerm
106 Вызывает check(CallFunctionNode)
108 Объявляет — TArray<FBPTerminal*> RHSTerms;
109 Цикл — for (TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags & CPF_Parm); ++It)
111   Объявляет — FProperty* Property = *It;
112   Если (Property && !Property->HasAnyPropertyFlags(CPF_ReturnParm | CPF_OutParm))
114     Объявляет — UEdGraphPin* PinMatch = CallFunctionNode->FindPin(Property->GetFName());
115     Объявляет — UEdGraphPin* PinToTry = nullptr;
117     Объявляет — const bool bGoodPin = PinMatch && FKismetCompilerUtilities::IsTypeCompatibleWithProperty(PinMatch, Property, CompilerContext.MessageLog, CompilerContext.GetSchema(), Context.NewClass);
118     Записывает в PinToTry значение bGoodPin ? FEdGraphUtilities::GetNetFromPin(PinMatch) : nullptr
121     Объявляет — FBPTerminal* RHSTerm = nullptr;
123     Объявляет — UEdGraphPin** OuterInputPtr = PinToTry ? InnerToOuterInput.Find(PinToTry) : nullptr;
124     Объявляет — UEdGraphPin* OuterInputNet = (OuterInputPtr && *OuterInputPtr) ? FEdGraphUtilities::GetNetFromPin(*OuterInputPtr) : nullptr;
125     Объявляет — FBPTerminal** OuterTerm = OuterInputNet ? Context.NetMap.Find(OuterInputNet) : nullptr;
127     Если (OuterTerm && *OuterTerm)
129       Записывает в RHSTerm значение *OuterTerm
133     Если (!RHSTerm)
135       Объявляет — FBPTerminal** Term = PinToTry ? Context.NetMap.Find(PinToTry) : nullptr;
136       Объявляет — const bool bValidTerm = Term && *Term;
139       Если (bValidTerm && ((*Term)->bIsLiteral || (*Term)->AssociatedVarProperty))
141         Записывает в RHSTerm значение *Term
144       Иначе
144         Если (bValidTerm)
146           Вызывает ensure(!(*Term)->InlineGeneratedParameter)
147           Объявляет — UEdGraphNode* SourceNode = PinToTry ? PinToTry->GetOwningNodeUnchecked() : nullptr;
148           Объявляет — FBlueprintCompiledStatement* InlineGeneratedParameterStatement = GenerateFunctionRPN(SourceNode, Context, MENode, nullptr, InnerToOuterInput);
149           Если (InlineGeneratedParameterStatement)
151             Вызывает Context.AllGeneratedStatements.Add(InlineGeneratedParameterStatement)
152             Записывает в RHSTerm значение *Term
153             Записывает в RHSTerm->InlineGeneratedParameter значение InlineGeneratedParameterStatement
158     Если (RHSTerm)
160       Объявляет — using namespace UE::KismetCompiler;
162       Объявляет — const CastingUtils::FImplicitCastParams* CastParams = Context.ImplicitCastMap.Find(PinMatch);
165       Если (CastParams)
167         Вызывает check(CastParams->TargetTerminal)
169         Объявляет — UFunction* CastFunction = nullptr;
171         Выбор ветви — switch (CastParams->Conversion.Type)
173           Ветка CastingUtils::FloatingPointCastType::DoubleToFloat
174             Записывает в CastFunction значение UKismetMathLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, Conv_DoubleToFloat))
176             Выходит из ближайшего цикла или switch — break;
178           Ветка CastingUtils::FloatingPointCastType::FloatToDouble
179             Записывает в CastFunction значение UKismetMathLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, Conv_FloatToDouble))
181             Выходит из ближайшего цикла или switch — break;
183           Ветка default
184             Вызывает checkf(false, TEXT("Unsupported cast type used in math expression node: %d"), EnumToUnderlyingType(CastParams->Conversion.Type))
187         Вызывает check(CastFunction)
189         Объявляет — FBlueprintCompiledStatement* CastStatement = new FBlueprintCompiledStatement();
190         Записывает в CastStatement->FunctionToCall значение CastFunction
191         Записывает в CastStatement->Type значение KCST_CallFunction
192         Вызывает CastStatement->RHS.Add(RHSTerm)
194         Записывает в RHSTerm значение CastParams->TargetTerminal
195         Записывает в CastParams->TargetTerminal->InlineGeneratedParameter значение CastStatement
196         Вызывает Context.AllGeneratedStatements.Add(CastStatement)
198         Вызывает CastingUtils::RemoveRegisteredImplicitCast(Context, PinMatch)
201       Вызывает RHSTerms.Add(RHSTerm)
203     Иначе
205       Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FindPinParameter_ErrorFmt", "Could not find a pin for the parameter {0} of {1} on @@"), FText::FromString(GetNameSafe(Property)), FText::FromString(GetNameSafe(Function))).ToString(), CallFunctionNode)
209 Записывает в Statement->RHS значение RHSTerms
210 Возвращает Statement
```

<a id="sym-1012519"></a>

## FKCHandler_MathExpression::RegisterNets

Source/Editor/BlueprintGraph/Private/MathExpressionHandler.cpp, строка 213 · function

```
void FKCHandler_MathExpression::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

AST · строки 213–309

```
215 Объявляет — using namespace UE::KismetCompiler;
217 Вызывает FNodeHandlingFunctor::RegisterNets(Context, InNode)
219 Объявляет — UK2Node_MathExpression* Node_MathExpression = CastChecked<UK2Node_MathExpression>(InNode);
220 Объявляет — UK2Node_Tunnel* InnerEntryNode = Node_MathExpression->GetEntryNode();
221 Объявляет — UK2Node_Tunnel* InnerExitNode = Node_MathExpression->GetExitNode();
222 Вызывает check(Node_MathExpression->BoundGraph && InnerEntryNode && InnerExitNode)
224 Перебор — for (UEdGraphNode* InnerGraphNode : Node_MathExpression->BoundGraph->Nodes)
226   Если (!InnerGraphNode || (InnerGraphNode == InnerEntryNode) || (InnerGraphNode == InnerExitNode))
228     Переходит к следующей итерации — continue;
231   Если (UK2Node_VariableGet* GetVarNode = Cast<UK2Node_VariableGet>(InnerGraphNode))
233     Объявляет — FNodeHandlingFunctor* VarHandler = GetVarNode->CreateNodeHandler(CompilerContext);
234     Если (ensure(VarHandler))
236       Вызывает VarHandler->RegisterNets(Context, GetVarNode)
238     Переходит к следующей итерации — continue;
241   Перебор — for (UEdGraphPin* Pin : InnerGraphNode->Pins)
244     Если (Pin && (Pin->Direction == EEdGraphPinDirection::EGPD_Output) && Pin->LinkedTo.Num())
246       Объявляет — UEdGraphPin* Linked = Pin->LinkedTo[0];
247       Объявляет — UEdGraphNode* LinkedOwnerNode = Linked ? Linked->GetOwningNodeUnchecked() : nullptr;
248       Если (LinkedOwnerNode && (InnerExitNode != LinkedOwnerNode))
250         Объявляет — FBPTerminal* Term = new FBPTerminal();
251         Вызывает Context.InlineGeneratedValues.Add(Term)
252         Вызывает Term->CopyFromPin(Pin, Context.NetNameMap->MakeValidName(Pin))
253         Вызывает Context.NetMap.Add(Pin, Term)
258     Если (Pin && (Pin->Direction == EEdGraphPinDirection::EGPD_Input) && !Pin->LinkedTo.Num())
260       Вызывает RegisterLiteral(Context, Pin)
272 Объявляет — int EntryNodeCursor = 0;
273 Перебор — for (UEdGraphPin* Pin : Node_MathExpression->Pins)
275   Если (Pin && (Pin->Direction == EEdGraphPinDirection::EGPD_Input))
277     Объявляет — UEdGraphPin* PinNet = FEdGraphUtilities::GetNetFromPin(Pin);
278     Если (PinNet)
280       Объявляет — UEdGraphPin* InnerEntryNodePin = InnerEntryNode->Pins[EntryNodeCursor];
281       Если (InnerEntryNodePin && (InnerEntryNodePin->GetName() == Pin->GetName()))
283         Перебор — for (UEdGraphPin* DestinationPin : InnerEntryNodePin->LinkedTo)
285           Если (DestinationPin)
287             Объявляет — CastingUtils::FConversion Conversion = CastingUtils::GetFloatingPointConversion(*PinNet, *DestinationPin);
290             Если (Conversion.Type != CastingUtils::FloatingPointCastType::None)
292               Объявляет — FBPTerminal* NewTerm = CastingUtils::MakeImplicitCastTerminal(Context, DestinationPin);
293               Объявляет — UEdGraphNode* OwningNode = DestinationPin->GetOwningNode();
295               Вызывает Context.ImplicitCastMap.Add(DestinationPin, CastingUtils::FImplicitCastParams{Conversion, NewTerm, OwningNode})
300       Иначе
302         Вызывает Context.MessageLog.Error(*LOCTEXT("Compile_PinMismatchError", "ICE - mismatched pins found on @@ and @@!").ToString(), Node_MathExpression, InnerEntryNode)
306     Операция — ++EntryNodeCursor
```

<a id="sym-1012520"></a>

## FKCHandler_MathExpression::RegisterNet

Source/Editor/BlueprintGraph/Private/MathExpressionHandler.cpp, строка 311 · function

```
void FKCHandler_MathExpression::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

AST · строки 311–315

```
313 Объявляет — FBPTerminal* Term = Context.CreateLocalTerminalFromPinAutoChooseScope(Net, *Context.NetNameMap->MakeValidName(Net));
314 Вызывает Context.NetMap.Add(Net, Term)
```

<a id="sym-1012521"></a>

## FKCHandler_MathExpression::Compile

Source/Editor/BlueprintGraph/Private/MathExpressionHandler.cpp, строка 317 · function

```
void FKCHandler_MathExpression::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 317–382

```
319 Объявляет — UK2Node_MathExpression* Node_MathExpression = CastChecked<UK2Node_MathExpression>(Node);
320 Вызывает check(Context.Schema)
322 Объявляет — UK2Node_Tunnel* InnerExitNode = Node_MathExpression->GetExitNode();
323 Объявляет — UK2Node_Tunnel* InnerEntryNode = Node_MathExpression->GetEntryNode();
325 Если (!InnerExitNode || !InnerEntryNode || (InnerExitNode->Pins.Num() != 1) || ((InnerExitNode->Pins.Num() + InnerEntryNode->Pins.Num()) != Node->Pins.Num()))
327   Вызывает Context.MessageLog.Error(*LOCTEXT("Compile_WrongInnerPinError", "ICE - wrong inner pins - @@").ToString(), Node)
328   Завершает вызов без значения
331 Объявляет — TMap<UEdGraphPin*, UEdGraphPin*> InnerToOuterInput;
332 Объявляет — bool bProperMap = KCHandler_MathExpressionHelper::CreateMap(*InnerEntryNode, *Node_MathExpression, EEdGraphPinDirection::EGPD_Output, Context.Schema, InnerToOuterInput);
334 Объявляет — TMap<UEdGraphPin*, UEdGraphPin*> InnerToOuterOutput;
335 Обновляет bProperMap операцией &= с KCHandler_MathExpressionHelper::CreateMap(*InnerExitNode, *Node_MathExpression, EEdGraphPinDirection::EGPD_Input, Context.Schema, InnerToOuterOutput)
337 Если (!bProperMap)
339   Вызывает Context.MessageLog.Error(*LOCTEXT("Compile_WrongMap", "ICE - cannot map pins - @@").ToString(), Node)
340   Завершает вызов без значения
343 Объявляет — UEdGraphPin* InnerOutputPin = InnerExitNode->Pins[0];
344 Объявляет — UEdGraphPin** OuterOutputPinPtr = InnerToOuterOutput.Find(InnerOutputPin);
345 Если (!InnerOutputPin || (InnerOutputPin->LinkedTo.Num() != 1) || !InnerOutputPin->LinkedTo[0] || !OuterOutputPinPtr || !*OuterOutputPinPtr)
347   Вызывает Context.MessageLog.Error(*LOCTEXT("Compile_WrongOutputLink", "ICE - wrong output link - @@").ToString(), Node)
348   Завершает вызов без значения
351 Объявляет — FBPTerminal** OutputTermPtr = Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(*OuterOutputPinPtr));
352 Объявляет — FBPTerminal* OutputTerm = OutputTermPtr ? *OutputTermPtr : nullptr;
353 Объявляет — UEdGraphNode* LastInnerNode = InnerOutputPin->LinkedTo[0]->GetOwningNodeUnchecked();
355 Объявляет — FBlueprintCompiledStatement* DetachedStatement = GenerateFunctionRPN(LastInnerNode, Context, *Node_MathExpression, OutputTerm, InnerToOuterInput);
356 Если (DetachedStatement)
358   Объявляет — using namespace UE::KismetCompiler;
360   Вызывает Context.AllGeneratedStatements.Add(DetachedStatement)
361   Объявляет — TArray<FBlueprintCompiledStatement*>& StatementList = Context.StatementsPerNode.FindOrAdd(Node);
362   Вызывает StatementList.Add(DetachedStatement)
368   Перебор — for (UEdGraphPin* Pin : Node_MathExpression->Pins)
370     Вызывает check(Pin)
371     Если (!Context.Schema->IsMetaPin(*Pin) && (Pin->Direction == EGPD_Input))
373       Вызывает CastingUtils::RemoveRegisteredImplicitCast(Context, Pin)
377 Иначе
379   Вызывает Context.MessageLog.Error(*LOCTEXT("Compile_CannotGenerateFunction", "ICE - cannot generate function - @@").ToString(), Node)
380   Завершает вызов без значения
```

<a id="sym-1012522"></a>

## UNodeDependingOnEnumInterface::UNodeDependingOnEnumInterface

Source/Editor/BlueprintGraph/Private/NodeDependingOnEnumInterface.cpp, строка 8 · function

```
UNodeDependingOnEnumInterface::UNodeDependingOnEnumInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1012523"></a>

## FKCPushModelHelpers::ConstructMarkDirtyNodeForProperty

Source/Editor/BlueprintGraph/Private/PushModelHelpers.cpp, строка 26 · function

```
UEdGraphNode * FKCPushModelHelpers::ConstructMarkDirtyNodeForProperty(FKismetFunctionContext & Context,FProperty * RepProperty,UEdGraphPin * PropertyObjectPin)
```

AST · строки 26–125

```
46 Объявляет — static const FName MarkPropertyDirtyFuncName(TEXT("MarkPropertyDirtyFromRepIndex"));
47 Объявляет — static const FName ObjectPinName(TEXT("Object"));
48 Объявляет — static const FName RepIndexPinName(TEXT("RepIndex"));
49 Объявляет — static const FName PropertyNamePinName(TEXT("PropertyName"));
51 Если (!ensure(RepProperty) || !ensure(PropertyObjectPin))
53   Возвращает nullptr
56 Объявляет — UClass* OwningClass = RepProperty->GetTypedOwner<UClass>();
57 Если (!ensure(OwningClass))
59   Возвращает nullptr
65 Если (RepProperty->GetOffset_ForGC() == 0)
68   Если (OwningClass->ClassGeneratedBy == Context.Blueprint && Context.NewClass && Context.NewClass != OwningClass)
70     Записывает в OwningClass значение Context.NewClass
71     Записывает в RepProperty значение FindFieldChecked<FProperty>(OwningClass, RepProperty->GetFName())
74   Если (RepProperty->GetOffset_ForGC() == 0)
76     Если (UBlueprint* Blueprint = Cast<UBlueprint>(OwningClass->ClassGeneratedBy))
78       Если (UClass* UseClass = Blueprint->GeneratedClass)
80         Записывает в OwningClass значение UseClass
81         Записывает в RepProperty значение FindFieldChecked<FProperty>(OwningClass, RepProperty->GetFName())
87 Вызывает ensureAlwaysMsgf(RepProperty->GetOffset_ForGC() != 0, TEXT("Class does not have Property Offsets setup. This will cause issues with Push Model. Blueprint=%s, Class=%s, Property=%s"), *Context.Blueprint->GetPathName(), *OwningClass->GetPathName(), *RepProperty->GetName())
91 Если (!OwningClass->HasAnyClassFlags(CLASS_ReplicationDataIsSetUp))
93   Вызывает OwningClass->SetUpRuntimeReplicationData()
97 Объявляет — UK2Node_CallFunction* MarkPropertyDirtyNode = Context.SourceGraph->CreateIntermediateNode<UK2Node_CallFunction>();
98 Вызывает MarkPropertyDirtyNode->FunctionReference.SetExternalMember(MarkPropertyDirtyFuncName, UNetPushModelHelpers::StaticClass())
99 Вызывает MarkPropertyDirtyNode->AllocateDefaultPins()
102 Объявляет — UEdGraphPin* RepIndexPin = MarkPropertyDirtyNode->FindPinChecked(RepIndexPinName);
103 Записывает в RepIndexPin->DefaultValue значение FString::FromInt(RepProperty->RepIndex)
105 Объявляет — UEdGraphPin* PropertyNamePin = MarkPropertyDirtyNode->FindPinChecked(PropertyNamePinName);
106 Записывает в PropertyNamePin->DefaultValue значение RepProperty->GetFName().ToString()
110 Если (PropertyObjectPin->LinkedTo.Num() > 0)
112   Записывает в PropertyObjectPin значение PropertyObjectPin->LinkedTo[0]
114 Иначе
116   Объявляет — UK2Node_Self* SelfNode = Context.SourceGraph->CreateIntermediateNode<UK2Node_Self>();
117   Вызывает SelfNode->AllocateDefaultPins()
118   Записывает в PropertyObjectPin значение SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)
121 Объявляет — UEdGraphPin* ObjectPin = MarkPropertyDirtyNode->FindPinChecked(ObjectPinName);
122 Вызывает ObjectPin->MakeLinkTo(PropertyObjectPin)
124 Возвращает MarkPropertyDirtyNode
```

<a id="sym-1012524"></a>

## FKCPushModelHelpers::ConstructMarkDirtyNodeForProperty

Source/Editor/BlueprintGraph/Private/PushModelHelpers.h, строка 19 · prototype

```
class:UEdGraphNode * FKCPushModelHelpers::ConstructMarkDirtyNodeForProperty(struct FKismetFunctionContext & Context,class FProperty * RepProperty,class UEdGraphPin * PropertyObjectPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012523)

Комментарий исходника

```
Generates nodes that will call the necessary functions for marking Push Model Properties dirty.
These nodes should be generated and linked whenever we know there's a replicated property that
is likely to have its value changed.

@param Context				Current compilcation context.
@param RepProperty			The Replicated Property that's being reference.
@param PropertyObjectPin		The pin we'll use to grab a reference to the Object that owns the property.
```

<a id="sym-1012525"></a>

## RegisterStructVar

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.cpp, строка 32 · function

```
FBPTerminal * RegisterStructVar(FCompilerResultsLog & MessageLog,FKismetFunctionContext & Context,UK2Node_StructOperation * MemberSetNode)
```

AST · строки 32–78

```
36 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
37 Объявляет — UEdGraphPin* SelfPin = Schema->FindSelfPin(*MemberSetNode, EGPD_Input);
40 Объявляет — UStruct* SearchScope = (SelfPin != NULL) ? Context.GetScopeFromPinType(SelfPin->PinType, Context.NewClass) : Context.Function;
43 Объявляет — bool bIsSparseProperty;
44 Если (FProperty* BoundProperty = FKismetCompilerUtilities::FindNamedPropertyInScope(SearchScope, MemberSetNode->GetVarName(), bIsSparseProperty))
47   Объявляет — FBPTerminal* Term = new FBPTerminal();
48   Вызывает Context.VariableReferences.Add(Term)
50   Вызывает Schema->ConvertPropertyToPinType(BoundProperty, /*out*/ Term->Type)
51   Записывает в Term->Source значение MemberSetNode
52   Записывает в Term->Name значение MemberSetNode->GetVarNameString()
53   Вызывает Term->SetContextTypeStruct()
55   Записывает в Term->AssociatedVarProperty значение BoundProperty
59   Если (BoundProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly) || (Context.IsConstFunction() && Context.NewClass->IsChildOf(SearchScope)))
61     Записывает в Term->bIsConst значение true
65   Если (SelfPin != NULL)
67     Объявляет — FBPTerminal** pContextTerm = Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(SelfPin));
68     Записывает в Term->Context значение (pContextTerm != NULL) ? *pContextTerm : NULL
71   Возвращает Term
73 Иначе
75   Вызывает MessageLog.Error(TEXT("Failed to find struct variable used in @@"), MemberSetNode)
76   Возвращает NULL
```

<a id="sym-1012526"></a>

## ResolveAndRegisterScopedStructTerm

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.cpp, строка 80 · function

```
void ResolveAndRegisterScopedStructTerm(FCompilerResultsLog & MessageLog,FKismetFunctionContext & Context,UScriptStruct * StructType,UEdGraphPin * Net,FBPTerminal * ContextTerm)
```

AST · строки 80–104

```
83 Если (FProperty* BoundProperty = FindFProperty<FProperty>(StructType, Net->PinName))
86   Объявляет — FBPTerminal* Term = new FBPTerminal();
87   Вызывает Context.VariableReferences.Add(Term)
88   Вызывает Term->CopyFromPin(Net, Net->PinName.ToString())
89   Записывает в Term->AssociatedVarProperty значение BoundProperty
90   Вызывает Context.NetMap.Add(Net, Term)
91   Записывает в Term->Context значение ContextTerm
94   Если (BoundProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly) || (Context.IsConstFunction() && Context.NewClass && Context.NewClass->IsChildOf(StructType)))
97     Записывает в Term->bIsConst значение true
100 Иначе
102   Вызывает MessageLog.Error(TEXT("Failed to find a struct member for @@"), Net)
```

<a id="sym-1012527"></a>

## FKCHandler_StructMemberVariableGet::RegisterNet

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.cpp, строка 106 · function

```
void FKCHandler_StructMemberVariableGet::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

Передаёт управление ResolveAndRegisterScopedTerm с аргументами Context, Net, Context.VariableReferences. Сам вызов записан как отдельная инструкция.

AST · строки 106–110

```
109 Вызывает ResolveAndRegisterScopedTerm(Context, Net, Context.VariableReferences)
```

<a id="sym-1012528"></a>

## FKCHandler_StructMemberVariableGet::RegisterNets

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.cpp, строка 112 · function

```
void FKCHandler_StructMemberVariableGet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

AST · строки 112–127

```
114 Объявляет — UK2Node_StructMemberGet* MemberGetNode = CastChecked<UK2Node_StructMemberGet>(InNode);
115 Вызывает MemberGetNode->CheckForErrors(CompilerContext.GetSchema(), Context.MessageLog)
117 Если (FBPTerminal* ContextTerm = RegisterStructVar(CompilerContext.MessageLog, Context, MemberGetNode))
120   Цикл — for (int32 PinIndex = 0; PinIndex < MemberGetNode->Pins.Num(); ++PinIndex)
122     Объявляет — UEdGraphPin* Net = MemberGetNode->Pins[PinIndex];
124     Вызывает ResolveAndRegisterScopedStructTerm(CompilerContext.MessageLog, Context, MemberGetNode->StructType, Net, ContextTerm)
```

<a id="sym-1012529"></a>

## FKCHandler_StructMemberVariableSet::RegisterNets

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.cpp, строка 129 · function

```
void FKCHandler_StructMemberVariableSet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

AST · строки 129–149

```
131 Объявляет — UK2Node_StructMemberSet* MemberSetNode = CastChecked<UK2Node_StructMemberSet>(InNode);
132 Вызывает MemberSetNode->CheckForErrors(CompilerContext.GetSchema(), Context.MessageLog)
134 Если (FBPTerminal* ContextTerm = RegisterStructVar(CompilerContext.MessageLog, Context, MemberSetNode))
137   Цикл — for (int32 PinIndex = 0; PinIndex < MemberSetNode->Pins.Num(); ++PinIndex)
139     Объявляет — UEdGraphPin* Net = MemberSetNode->Pins[PinIndex];
140     Если (!CompilerContext.GetSchema()->IsMetaPin(*Net) && (Net->Direction == EGPD_Input))
142       Если (ValidateAndRegisterNetIfLiteral(Context, Net))
144         Вызывает ResolveAndRegisterScopedStructTerm(CompilerContext.MessageLog, Context, MemberSetNode->StructType, Net, ContextTerm)
```

<a id="sym-1012530"></a>

## FKCHandler_StructMemberVariableGet::FKCHandler_StructMemberVariableGet

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.h, строка 16 · function

```
FKCHandler_StructMemberVariableGet::FKCHandler_StructMemberVariableGet(FKismetCompilerContext & InCompilerContext)
```

AST · строки 16–19

```
17 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
18 Пустое тело функции.
```

<a id="sym-1012531"></a>

## FKCHandler_StructMemberVariableGet::RegisterNet

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.h, строка 21 · prototype

```
void FKCHandler_StructMemberVariableGet::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012527)

<a id="sym-1012532"></a>

## FKCHandler_StructMemberVariableGet::RegisterNets

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.h, строка 22 · prototype

```
void FKCHandler_StructMemberVariableGet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012528)

<a id="sym-1012533"></a>

## FKCHandler_StructMemberVariableSet::FKCHandler_StructMemberVariableSet

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.h, строка 28 · function

```
FKCHandler_StructMemberVariableSet::FKCHandler_StructMemberVariableSet(FKismetCompilerContext & InCompilerContext)
```

AST · строки 28–31

```
29 Инициализирует — : FKCHandler_VariableSet(InCompilerContext)
30 Пустое тело функции.
```

<a id="sym-1012534"></a>

## FKCHandler_StructMemberVariableSet::RegisterNets

Source/Editor/BlueprintGraph/Private/StructMemberNodeHandlers.h, строка 33 · prototype

```
void FKCHandler_StructMemberVariableSet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012529)

<a id="sym-1012535"></a>

## TypePromoTestUtils::SpawnPromotableNode

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 32 · function

```
UK2Node_PromotableOperator * TypePromoTestUtils::SpawnPromotableNode(UEdGraph * Graph,const FName OpName)
```

AST · строки 32–51

```
34 Если (!Graph)
36   Возвращает nullptr
40 Если (UBlueprintFunctionNodeSpawner* Spawner = FTypePromotion::GetOperatorSpawner(OpName))
43   Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
44   Объявляет — FVector2D SpawnLoc{};
45   Объявляет — UK2Node_PromotableOperator* NewOpNode = Cast<UK2Node_PromotableOperator>(Spawner->Invoke(Graph, Bindings, SpawnLoc));
47   Возвращает NewOpNode
50 Возвращает nullptr
```

<a id="sym-1012536"></a>

## TypePromoTestUtils::CleanupTestPins

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 59 · function

```
void TypePromoTestUtils::CleanupTestPins(TArray<UEdGraphPin * > & InPins)
```

AST · строки 59–70

```
62 Перебор — for (UEdGraphPin* TestPin : InPins)
64   Если (TestPin)
66     Вызывает TestPin->MarkAsGarbage()
69 Вызывает InPins.Empty()
```

<a id="sym-1012537"></a>

## TypePromoTestUtils::TestPromotedConnection

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 79 · function

```
bool TypePromoTestUtils::TestPromotedConnection(UEdGraphPin * OpNodePin,UEdGraphPin * OtherPin)
```

AST · строки 79–91

```
81 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
82 Объявляет — const bool bConnected = K2Schema->TryCreateConnection(OpNodePin, OtherPin);
83 Объявляет — UK2Node_PromotableOperator* OwningNode = Cast<UK2Node_PromotableOperator>(OpNodePin->GetOwningNode());
85 Если (bConnected && OwningNode)
87   Вызывает OwningNode->NotifyPinConnectionListChanged(OpNodePin)
90 Возвращает bConnected
```

<a id="sym-1012538"></a>

## TypePromoTestUtils::GetPinListDisplayName

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 93 · function

```
FString TypePromoTestUtils::GetPinListDisplayName(const TArray<UEdGraphPin * > & TestPins)
```

AST · строки 93–107

```
95 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
96 Объявляет — FString PinTypesString = "";
97 Цикл — for (int32 i = 0; i < TestPins.Num(); ++i)
99   Объявляет — UEdGraphPin* Pin = TestPins[i];
100   Обновляет PinTypesString операцией += с K2Schema->TypeToText(Pin->PinType).ToString()
101   Если (i != TestPins.Num() - 1)
103     Обновляет PinTypesString операцией += с ", "
106 Возвращает PinTypesString
```

<a id="sym-1012539"></a>

## FTypePromotionTest::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 171 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTypePromotionTest,"Blueprints.Compiler.TypePromotion",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FTypePromotionTest::RunTest(const FString & Parameters)
```

AST · строки 171–201

```
173 Объявляет — FEdGraphPinType RealPin = {};
173 Записывает в RealPin.PinCategory значение UEdGraphSchema_K2::PC_Real
173 Записывает в RealPin.PinSubCategory значение UEdGraphSchema_K2::PC_Double
174 Объявляет — FEdGraphPinType IntPin = {};
174 Записывает в IntPin.PinCategory значение UEdGraphSchema_K2::PC_Int
175 Объявляет — FEdGraphPinType Int64Pin = {};
175 Записывает в Int64Pin.PinCategory значение UEdGraphSchema_K2::PC_Int64
176 Объявляет — FEdGraphPinType BytePin = {};
176 Записывает в BytePin.PinCategory значение UEdGraphSchema_K2::PC_Byte
177 Объявляет — FEdGraphPinType VecPin = {};
177 Записывает в VecPin.PinCategory значение UEdGraphSchema_K2::PC_Struct
177 Записывает в VecPin.PinSubCategoryObject значение TBaseStructure<FVector>::Get()
180 Вызывает TestEqual(TEXT("Testing real to vector"), FTypePromotion::GetHigherType(RealPin, VecPin), FTypePromotion::ETypeComparisonResult::TypeBHigher)
182 Вызывает TestEqual(TEXT("Testing int to real"), FTypePromotion::GetHigherType(IntPin, RealPin), FTypePromotion::ETypeComparisonResult::TypeBHigher)
183 Вызывает TestEqual(TEXT("Testing int to int64"), FTypePromotion::GetHigherType(IntPin, Int64Pin), FTypePromotion::ETypeComparisonResult::TypeBHigher)
185 Вызывает TestEqual(TEXT("Testing byte to int"), FTypePromotion::GetHigherType(BytePin, IntPin), FTypePromotion::ETypeComparisonResult::TypeBHigher)
186 Вызывает TestEqual(TEXT("Testing byte to int64"), FTypePromotion::GetHigherType(BytePin, Int64Pin), FTypePromotion::ETypeComparisonResult::TypeBHigher)
188 Вызывает TestEqual(TEXT("Testing real to int64"), FTypePromotion::GetHigherType(RealPin, Int64Pin), FTypePromotion::ETypeComparisonResult::TypeBHigher)
191 Вызывает TestEqual(TEXT("Testing byte == byte"), FTypePromotion::GetHigherType(BytePin, BytePin), FTypePromotion::ETypeComparisonResult::TypesEqual)
192 Вызывает TestEqual(TEXT("Testing real == real"), FTypePromotion::GetHigherType(RealPin, RealPin), FTypePromotion::ETypeComparisonResult::TypesEqual)
193 Вызывает TestEqual(TEXT("Testing int == int"), FTypePromotion::GetHigherType(IntPin, IntPin), FTypePromotion::ETypeComparisonResult::TypesEqual)
194 Вызывает TestEqual(TEXT("Testing int64 == int64"), FTypePromotion::GetHigherType(Int64Pin, Int64Pin), FTypePromotion::ETypeComparisonResult::TypesEqual)
197 Вызывает TestEqual(TEXT("Testing int64 cannot go to byte"), FTypePromotion::GetHigherType(Int64Pin, BytePin), FTypePromotion::ETypeComparisonResult::TypeAHigher)
198 Вызывает TestEqual(TEXT("Testing int64 cannot go to int"), FTypePromotion::GetHigherType(Int64Pin, IntPin), FTypePromotion::ETypeComparisonResult::TypeAHigher)
200 Возвращает true
```

<a id="sym-1012540"></a>

## FFindBestMatchingFunc::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 206 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFindBestMatchingFunc,"Blueprints.Compiler.FindBestMatchingFunc",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FFindBestMatchingFunc::RunTest(const FString & Parameters)
```

AST · строки 206–331

```
208 Если (!TypePromoDebug::IsTypePromoEnabled())
210   Возвращает true
213 Объявляет — UEdGraphNode* TestNode = NewObject<UEdGraphNode>();
217 Объявляет — TArray<UEdGraphPin*> PinTypes = {};
218 Вызывает MakeTestPins(TestNode, PinTypes)
220 Операция — #define TestMatchingFunc(OpName, TestPins, ExpectedFuncName) \ { \ const UFunction* FoundFunc = FTypePromotion::FindBestMatchingFunc(OpName, TestPins); \ const FName ExpectedName = FName(ExpectedFuncName); \ const FString TestNullMessage = FString::Printf(TEXT(" Find Function '%s' null check"), *ExpectedName.ToString()); \ if (TestNotNull(TestNullMessage, FoundFunc)) \ { \ const FString PinTypesString = TypePromoTestUtils::GetPinListDisplayName(TestPins); \ const FString TestMessage = FString::Printf(TEXT("Given pins %s Expecting Function '%s' and got '%s'"), \ *PinTypesString, \ *ExpectedName.ToString(), \ *FoundFunc->GetFName().ToString()); \ TestEqual(TestMessage, FoundFunc->GetFName(), ExpectedName); \ } \ }
237 Объявляет — TArray<UEdGraphPin*> TestPins = { Vec2DOutputPinA, };
241 Вызывает TestMatchingFunc(TEXT("Add"), TestPins, TEXT("Add_Vector2DVector2D"))
246 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, VecInputPinB, VecOutputPinA, };
250 Вызывает TestMatchingFunc(TEXT("Multiply"), TestPins, TEXT("Multiply_VectorVector"))
256 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, VecOutputPinA, VecInputPinA, };
260 Вызывает TestMatchingFunc(TEXT("Multiply"), TestPins, TEXT("Multiply_VectorVector"))
265 Объявляет — TArray<UEdGraphPin*> TestPins = { VecInputPinA, VecInputPinB, VecOutputPinA, };
269 Вызывает TestMatchingFunc(TEXT("Multiply"), TestPins, TEXT("Multiply_VectorVector"))
274 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, RealPinB, RealOutputPin };
278 Вызывает TestMatchingFunc(TEXT("Add"), TestPins, TEXT("Add_DoubleDouble"))
283 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, RealPinB, RealOutputPin };
287 Вызывает TestMatchingFunc(TEXT("Subtract"), TestPins, TEXT("Subtract_DoubleDouble"))
293 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, };
297 Вызывает TestMatchingFunc(TEXT("Add"), TestPins, TEXT("Add_DoubleDouble"))
302 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, BoolOutputPin };
306 Вызывает TestMatchingFunc(TEXT("Less"), TestPins, TEXT("Less_DoubleDouble"))
311 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, };
315 Вызывает TestMatchingFunc(TEXT("Less"), TestPins, TEXT("Less_DoubleDouble"))
320 Объявляет — TArray<UEdGraphPin*> TestPins = { RealPinA, RealPinA };
324 Вызывает TestMatchingFunc(TEXT("Greater"), TestPins, TEXT("Greater_DoubleDouble"))
327 Вызывает TypePromoTestUtils::CleanupTestPins(PinTypes)
328 Вызывает TestNode->MarkAsGarbage()
330 Возвращает true
```

<a id="sym-1012541"></a>

## FPromotableTypeToOperator::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 335 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPromotableTypeToOperator,"Blueprints.Compiler.TypeToOperator",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPromotableTypeToOperator::RunTest(const FString & Parameters)
```

AST · строки 335–387

```
337 Если (!TypePromoDebug::IsTypePromoEnabled())
339   Возвращает true
343 Вызывает FTypePromotion::ClearNodeSpawners()
344 Вызывает FBlueprintActionDatabase::Get().RefreshAll()
346 Объявляет — UEdGraphNode* TestNode = NewObject<UEdGraphNode>();
348 Объявляет — const TSet<FName> AllOpNames = FTypePromotion::GetAllOpNames();
351 Объявляет — TArray<UEdGraphPin*> PinTypes = {};
352 Вызывает MakeTestPins(TestNode, PinTypes)
354 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
356 Объявляет — const TMap<FName, TArray<FName>>* const PromoTable = FTypePromotion::GetPrimitivePromotionTable();
357 Вызывает TestNotNull(TEXT("Primitive Promotion table exists"), PromoTable)
359 Перебор — for (const FName OpName : AllOpNames)
362   Перебор — for (const TPair<FName, TArray<FName>>& Pair : *PromoTable)
364     Объявляет — const FName TypeName = Pair.Key;
365     Если (TypeName == UEdGraphSchema_K2::PC_Wildcard)
367       Переходит к следующей итерации — continue;
370     Объявляет — UEdGraphPin* TypePin = *PinTypes.FindByPredicate([&TypeName](const UEdGraphPin* Pin) -> bool { return Pin && Pin->PinType.PinCategory == TypeName && Pin->Direction == EGPD_Output; });
371     Вызывает TestNotNull(TEXT("Testable Pin Type Found"), TypePin)
373     Объявляет — const UFunction* BestMatchFunc = FTypePromotion::FindBestMatchingFunc(OpName, { TypePin });
374     Объявляет — FString BottomStatusMessage = FString::Printf(TEXT("'%s' Operator has a match with '%s' pin type."), *TypeName.ToString(), *K2Schema->TypeToText(TypePin->PinType).ToString());
376     Вызывает TestNotNull(BottomStatusMessage, BestMatchFunc)
382 Вызывает TypePromoTestUtils::CleanupTestPins(PinTypes)
383 Вызывает TestNode->MarkAsGarbage()
386 Возвращает true
```

<a id="sym-1012542"></a>

## FPromotableTypeToOperator::RunTest::__anona2e5446a0102

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 370 · function

```
bool FPromotableTypeToOperator::RunTest::__anona2e5446a0102(const UEdGraphPin* Pin)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — [&TypeName]
370 Возвращает Pin && Pin->PinType.PinCategory == TypeName && Pin->Direction == EGPD_Output
```

<a id="sym-1012543"></a>

## FPromotableOpDefaultState::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 395 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPromotableOpDefaultState,"Blueprints.Nodes.PromotableOp.DefaultState",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPromotableOpDefaultState::RunTest(const FString & Parameters)
```

AST · строки 395–458

```
397 Если (!TypePromoDebug::IsTypePromoEnabled())
399   Возвращает true
403 Вызывает FTypePromotion::ClearNodeSpawners()
404 Вызывает FBlueprintActionDatabase::Get().RefreshAll()
406 Вызывает MakeTestableBP(WildcardStartTestBP, TestWildcardGraph)
408 Объявляет — const TSet<FName> AllOpNames = FTypePromotion::GetAllOpNames();
410 Перебор — for (const FName& OpName : AllOpNames)
412   Объявляет — const bool bIsComparisonOp = FTypePromotion::GetComparisonOpNames().Contains(OpName);
413   Объявляет — const FString OpNameString = OpName.ToString();
415   Объявляет — UK2Node_PromotableOperator* OpNode = TypePromoTestUtils::SpawnPromotableNode(TestWildcardGraph, OpName);
416   Вызывает TestNotNull(FString::Printf(TEXT("Spawning a '%s' operator node"), *OpNameString), OpNode)
419   Вызывает TestTrue(FString::Printf(TEXT("Operation Name '%s' matches after spawning node"), *OpNameString), OpNode->GetOperationName() == OpName)
422   Объявляет — const UFunction* TargetFunc = OpNode->GetTargetFunction();
423   Вызывает TestNotNull(FString::Printf(TEXT("'%s' Operation function is not null"), *OpNameString), TargetFunc)
426   Объявляет — const FName TargetFunctionOpName = FTypePromotion::GetOpNameFromFunction(TargetFunc);
427   Вызывает TestTrue(FString::Printf(TEXT("'%s' Operation function matches requested operation"), *OpNameString), TargetFunctionOpName == OpName)
430   Объявляет — const UEdGraphPin* TopInputPin = OpNode->FindPin(TEXT("A"), EGPD_Input);
431   Объявляет — const UEdGraphPin* BottomInputPin = OpNode->FindPin(TEXT("B"), EGPD_Input);
432   Объявляет — const UEdGraphPin* OutputPin = OpNode->GetOutputPin();
435   Если (bIsComparisonOp)
437     Вызывает TestTrue(TEXT("Top is pin wildcard"), FWildcardNodeUtils::IsWildcardPin(TopInputPin))
438     Вызывает TestTrue(TEXT("Bottom Pin is wildcard"), FWildcardNodeUtils::IsWildcardPin(BottomInputPin))
439     Вызывает TestTrue(TEXT("Bottom Pin is a bool"), OutputPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
442   Иначе
444     Вызывает TestTrue(TEXT("Top is pin wildcard"), FWildcardNodeUtils::IsWildcardPin(TopInputPin))
445     Вызывает TestTrue(TEXT("Bottom Pin is wildcard"), FWildcardNodeUtils::IsWildcardPin(BottomInputPin))
446     Вызывает TestTrue(TEXT("Bottom Pin is a wildcard"), FWildcardNodeUtils::IsWildcardPin(OutputPin))
452 Вызывает WildcardStartTestBP->MarkAsGarbage()
453 Вызывает WildcardStartTestBP->Rename(nullptr, nullptr, REN_DontCreateRedirectors)
454 Вызывает TestWildcardGraph->MarkAsGarbage()
457 Возвращает true
```

<a id="sym-1012544"></a>

## FPromotableOpTolerancePin::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 461 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPromotableOpTolerancePin,"Blueprints.Nodes.PromotableOp.TolerancePin",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPromotableOpTolerancePin::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 461–553

```
463 Если (!TypePromoDebug::IsTypePromoEnabled())
465   Возвращает true
469 Вызывает FTypePromotion::ClearNodeSpawners()
470 Вызывает FBlueprintActionDatabase::Get().RefreshAll()
472 Вызывает MakeTestableBP(ToleranceTestBP, ToleranceGraph)
473 Вызывает MakeTestableNode(TestNode, ToleranceGraph)
475 Объявляет — TArray<UEdGraphPin*> PinTypes = {};
476 Вызывает MakeTestPins(TestNode, PinTypes)
489 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
491 Объявляет — TArray<TPair<FName, UEdGraphPin*>> ToleranceFunctions;
492 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("EqualEqual"), VecOutputPinA))
493 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("NotEqual"), VecOutputPinA))
494 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("EqualEqual"), Vec2DOutputPinA))
495 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("NotEqual"), Vec2DOutputPinA))
496 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("EqualEqual"), Vec4OutPin))
497 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("NotEqual"), Vec4OutPin))
498 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("EqualEqual"), RotOutPin))
499 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("NotEqual"), RotOutPin))
500 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("EqualEqual"), QuatOutPin))
501 Вызывает ToleranceFunctions.Add(TPair<FName, UEdGraphPin*>(TEXT("NotEqual"), QuatOutPin))
511 Объявляет — TArray<UEdGraphPin*> PinsToConsider;
512 Перебор — for(const TPair<FName, UEdGraphPin*>& Pair : ToleranceFunctions)
514   Объявляет — const FName OpName = Pair.Key;
515   Объявляет — UEdGraphPin* TestingPin = Pair.Value;
517   Объявляет — UK2Node_PromotableOperator* OpNode = TypePromoTestUtils::SpawnPromotableNode(ToleranceGraph, OpName);
518   Вызывает TestNotNull(FString::Printf(TEXT("Spawning a '%s' operator node"), *OpName.ToString()), OpNode)
520   Вызывает check(OpNode)
523   Объявляет — UEdGraphPin* TopInputPin = OpNode->FindPin(TEXT("A"), EGPD_Input);
524   Объявляет — UEdGraphPin* BottomInputPin = OpNode->FindPin(TEXT("B"), EGPD_Input);
525   Объявляет — UEdGraphPin* OutputPin = OpNode->GetOutputPin();
526   Вызывает check(TopInputPin && BottomInputPin && OutputPin)
527   Объявляет — UEdGraphPin* TolerancePin = OpNode->FindTolerancePin();
528   Вызывает TestNull(TEXT("No tolerance by default"), TolerancePin)
530   Объявляет — const int32 StartingPinCount = OpNode->Pins.Num();
532   Объявляет — const bool bConnected = TypePromoTestUtils::TestPromotedConnection(TopInputPin, TestingPin);
533   Вызывает TestTrue(TEXT("Connection to additional pin success"), bConnected)
534   Объявляет — const int32 EndingPinCount = OpNode->Pins.Num();
535   Записывает в TolerancePin значение OpNode->FindTolerancePin()
536   Объявляет — const FString Message = FString::Printf(TEXT("'%s' operator node connecting to '%s' pin has a tolerance pin"), *OpName.ToString(), *K2Schema->TypeToText(TestingPin->PinType).ToString());
537   Вызывает TestNotNull(Message, TolerancePin)
539   Вызывает TestTrue(TEXT("Added a new pin"), EndingPinCount == StartingPinCount + 1)
544 Вызывает TypePromoTestUtils::CleanupTestPins(PinTypes)
546 Вызывает ToleranceTestBP->MarkAsGarbage()
547 Вызывает ToleranceTestBP->Rename(nullptr, nullptr, REN_DontCreateRedirectors)
548 Вызывает TestNode->MarkAsGarbage()
549 Вызывает ToleranceGraph->MarkAsGarbage()
552 Возвращает true
```

<a id="sym-1012545"></a>

## FPromotableOpNodeAddPinInterface::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 558 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPromotableOpNodeAddPinInterface,"Blueprints.Nodes.PromotableOp.AddPinInterface",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPromotableOpNodeAddPinInterface::RunTest(const FString & Parameters)
```

AST · строки 558–662

```
560 Если (!TypePromoDebug::IsTypePromoEnabled())
562   Возвращает true
566 Вызывает FTypePromotion::ClearNodeSpawners()
567 Вызывает FBlueprintActionDatabase::Get().RefreshAll()
569 Вызывает MakeTestableBP(TestBP, TestGraph)
570 Вызывает MakeTestableNode(TestNode, TestGraph)
573 Объявляет — TArray<UEdGraphPin*> PinTypes = {};
574 Вызывает MakeTestPins(TestNode, PinTypes)
576 Объявляет — const TSet<FName> ComparisonOpNames = FTypePromotion::GetComparisonOpNames();
577 Перебор — for (const FName& OpName : ComparisonOpNames)
579   Объявляет — const FString OpNameString = OpName.ToString();
581   Объявляет — UK2Node_PromotableOperator* OpNode = TypePromoTestUtils::SpawnPromotableNode(TestGraph, OpName);
582   Вызывает TestNotNull(FString::Printf(TEXT("'%s' Comparison op spawned"), *OpNameString), OpNode)
584   Вызывает TestFalse(FString::Printf(TEXT("'%s' Comparison op cannot add pin"), *OpNameString), OpNode->CanAddPin())
589 Объявляет — UK2Node_PromotableOperator* MultiplyNode = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Multiply"));
590 Вызывает TestNotNull(TEXT("Multiply Node spawn"), MultiplyNode)
591 Вызывает TestTrue(TEXT("Multiply can add pin"), MultiplyNode->CanAddPin())
595 Объявляет — UK2Node_PromotableOperator* MultiplyNode = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Multiply"));
596 Вызывает TestNotNull(TEXT("Multiply Node spawn"), MultiplyNode)
597 Вызывает TestTrue(TEXT("Multiply can add pin"), MultiplyNode->CanAddPin())
599 Объявляет — const int32 StartingPinCount = MultiplyNode->Pins.Num();
600 Вызывает MultiplyNode->AddInputPin()
601 Объявляет — const int32 EndingPinCount = MultiplyNode->Pins.Num();
603 Вызывает TestTrue(TEXT("Multiply node had a pin added to it"), EndingPinCount == StartingPinCount + 1)
604 Объявляет — const UEdGraphPin* AdditonalPin = MultiplyNode->GetAdditionalPin(EndingPinCount - StartingPinCount);
605 Вызывает TestNotNull(TEXT("Additional Pin is not null"), AdditonalPin)
606 Вызывает TestTrue(TEXT("New Pin is wildcard"), FWildcardNodeUtils::IsWildcardPin(AdditonalPin))
607 Вызывает TestTrue(TEXT("New Pin can be removed"), MultiplyNode->CanRemovePin(AdditonalPin))
609 Объявляет — const UEdGraphPin* InputPinA = MultiplyNode->FindPin(FName("A"), EGPD_Input);
610 Вызывает TestNotNull(TEXT("First input pin is not null"), InputPinA)
611 Вызывает TestTrue(TEXT("First Pin can be removed"), MultiplyNode->CanRemovePin(InputPinA))
613 Объявляет — const UEdGraphPin* InputPinB = MultiplyNode->FindPin(FName("B"), EGPD_Input);
614 Вызывает TestNotNull(TEXT("Second input pin is not null"), InputPinB)
615 Вызывает TestTrue(TEXT("Second Pin can be removed"), MultiplyNode->CanRemovePin(InputPinB))
620 Объявляет — UK2Node_PromotableOperator* AddNode = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Add"));
621 Вызывает TestNotNull(TEXT("Add Node spawn"), AddNode)
622 Вызывает TestTrue(TEXT("Add can add pin"), AddNode->CanAddPin())
624 Объявляет — const UEdGraphPin* TopInputPin = AddNode->FindPin(TEXT("A"), EGPD_Input);
625 Объявляет — const UEdGraphPin* BottomInputPin = AddNode->FindPin(TEXT("B"), EGPD_Input);
626 Объявляет — const UEdGraphPin* OutputPin = AddNode->GetOutputPin();
627 Объявляет — const int32 StartingPinCount = AddNode->Pins.Num();
628 Вызывает AddNode->AddInputPin()
630 Объявляет — UEdGraphPin* AdditonalPin = AddNode->GetAdditionalPin(2);
631 Вызывает TestNotNull(TEXT("Additional Pin is not null"), AdditonalPin)
634 Объявляет — const bool bConnected = TypePromoTestUtils::TestPromotedConnection(AdditonalPin, RealOutputPin);
635 Вызывает TestTrue(TEXT("Connection to additional pin success"), bConnected)
638 Вызывает TestTrue(TEXT("Top Pin type propegates to new connection"), TopInputPin->PinType.PinCategory == RealOutputPin->PinType.PinCategory)
639 Вызывает TestTrue(TEXT("Bottom Pin type propegates to new connection"), BottomInputPin->PinType.PinCategory == RealOutputPin->PinType.PinCategory)
640 Вызывает TestTrue(TEXT("Out Pin type propegates to new connection"), OutputPin->PinType.PinCategory == RealOutputPin->PinType.PinCategory)
643 Вызывает AddNode->RemoveInputPin(AdditonalPin)
644 Вызывает TestTrue(TEXT("Top Pin type propegates to wildcard on connection break"), FWildcardNodeUtils::IsWildcardPin(TopInputPin))
645 Вызывает TestTrue(TEXT("Bottom Pin type propegates to wildcard on connection break"), FWildcardNodeUtils::IsWildcardPin(BottomInputPin))
646 Вызывает TestTrue(TEXT("Out Pin type propegates to wildcard on connection break"), FWildcardNodeUtils::IsWildcardPin(OutputPin))
648 Вызывает TestTrue(TEXT("Additional pin was successfully removed"), StartingPinCount == AddNode->Pins.Num())
653 Вызывает TypePromoTestUtils::CleanupTestPins(PinTypes)
655 Вызывает TestBP->MarkAsGarbage()
656 Вызывает TestBP->Rename(nullptr, nullptr, REN_DontCreateRedirectors)
657 Вызывает TestGraph->MarkAsGarbage()
658 Вызывает TestNode->MarkAsGarbage()
661 Возвращает true
```

<a id="sym-1012546"></a>

## FPromotableOperatorConnectionChanged::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 669 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPromotableOperatorConnectionChanged,"Blueprints.Nodes.PromotableOp.ConnectionChanged",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPromotableOperatorConnectionChanged::RunTest(const FString & Parameters)
```

AST · строки 669–754

```
671 Если (!TypePromoDebug::IsTypePromoEnabled())
673   Возвращает true
677 Вызывает FTypePromotion::ClearNodeSpawners()
678 Вызывает FBlueprintActionDatabase::Get().RefreshAll()
680 Вызывает MakeTestableBP(BP_ConnectionChanged, TestGraph)
681 Вызывает MakeTestableNode(TestNode, TestGraph)
684 Объявляет — TArray<UEdGraphPin*> PinTypes = {};
685 Вызывает MakeTestPins(TestNode, PinTypes)
687 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
691 Объявляет — UK2Node_PromotableOperator* AddNode = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Add"));
692 Вызывает TestNotNull(TEXT("AddNode Node spawn"), AddNode)
694 Объявляет — UEdGraphPin* TopInputPin = AddNode->FindPin(TEXT("A"), EGPD_Input);
695 Объявляет — UEdGraphPin* BottomInputPin = AddNode->FindPin(TEXT("B"), EGPD_Input);
696 Объявляет — UEdGraphPin* OutputPin = AddNode->GetOutputPin();
698 Вызывает check(TopInputPin && BottomInputPin && OutputPin)
700 Объявляет — const bool bConnected = K2Schema->TryCreateConnection(TopInputPin, RealOutputPin);
701 Вызывает AddNode->NotifyPinConnectionListChanged(TopInputPin)
703 Вызывает TestTrue(TEXT("Bottom Pin type propagates to real"), bConnected && BottomInputPin->PinType.PinCategory == RealPinB->PinType.PinCategory)
708 Объявляет — UK2Node_PromotableOperator* Node = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Multiply"));
709 Вызывает TestNotNull(TEXT("Multiply Node spawn"), Node)
711 Объявляет — UEdGraphPin* TopInputPin = Node->FindPin(TEXT("A"), EGPD_Input);
712 Объявляет — UEdGraphPin* OutputPin = Node->GetOutputPin();
714 Вызывает check(TopInputPin)
716 Объявляет — const bool bConnected = K2Schema->TryCreateConnection(OutputPin, VecInputPinA);
717 Вызывает Node->NotifyPinConnectionListChanged(OutputPin)
719 Вызывает TestTrue(TEXT("Bottom Pin type propegates to float"), bConnected && TopInputPin->PinType.PinCategory == VecOutputPinA->PinType.PinCategory)
724 Объявляет — UK2Node_PromotableOperator* Node = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Multiply"));
725 Вызывает TestNotNull(TEXT("Multiply Node spawn"), Node)
727 Объявляет — UEdGraphPin* TopInputPin = Node->FindPin(TEXT("A"), EGPD_Input);
728 Объявляет — UEdGraphPin* BottomInputPin = Node->FindPin(TEXT("B"), EGPD_Input);
729 Объявляет — UEdGraphPin* OutputPin = Node->GetOutputPin();
732 Объявляет — const bool bConnected = K2Schema->TryCreateConnection(OutputPin, VecInputPinA);
733 Вызывает Node->NotifyPinConnectionListChanged(OutputPin)
734 Вызывает TestTrue(TEXT("Bottom Pin type propegates to float"), bConnected && TopInputPin->PinType.PinCategory == VecOutputPinA->PinType.PinCategory)
745 Вызывает TypePromoTestUtils::CleanupTestPins(PinTypes)
747 Вызывает BP_ConnectionChanged->MarkAsGarbage()
748 Вызывает BP_ConnectionChanged->Rename(nullptr, nullptr, REN_DontCreateRedirectors)
749 Вызывает TestGraph->MarkAsGarbage()
750 Вызывает TestNode->MarkAsGarbage()
753 Возвращает true
```

<a id="sym-1012547"></a>

## FPromotableOperatorPrimitivePromotions::RunTest

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 759 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPromotableOperatorPrimitivePromotions,"Blueprints.Nodes.PromotableOp.PrimitivePromotions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPromotableOperatorPrimitivePromotions::RunTest(const FString & Parameters)
```

AST · строки 759–843

```
761 Если (!TypePromoDebug::IsTypePromoEnabled())
763   Возвращает true
767 Вызывает FTypePromotion::ClearNodeSpawners()
768 Вызывает FBlueprintActionDatabase::Get().RefreshAll()
770 Вызывает MakeTestableBP(BP_Primitive_Connections, TestGraph)
771 Вызывает MakeTestableNode(TestNode, TestGraph)
774 Объявляет — TArray<UEdGraphPin*> PinTypes = {};
775 Вызывает MakeTestPins(TestNode, PinTypes)
777 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
779 Объявляет — const TMap<FName, TArray<FName>>* const PromoTable = FTypePromotion::GetPrimitivePromotionTable();
780 Вызывает TestNotNull(TEXT("Primitive Promotion table exists"), PromoTable)
782 Если (!PromoTable)
784   Возвращает false
788 Перебор — for(TPair<FName, TArray<FName>> Pair : *PromoTable)
790   Объявляет — FName TypeName = Pair.Key;
791   Если (TypeName == UEdGraphSchema_K2::PC_Wildcard)
793     Переходит к следующей итерации — continue;
796   Объявляет — UEdGraphPin* TypePin = *PinTypes.FindByPredicate([&TypeName](const UEdGraphPin* Pin) -> bool { return Pin && Pin->PinType.PinCategory == TypeName && Pin->Direction == EGPD_Output; });
798   Перебор — for (const FName AvailablePromoType : Pair.Value)
800     Объявляет — UK2Node_PromotableOperator* Node = TypePromoTestUtils::SpawnPromotableNode(TestGraph, TEXT("Add"));
801     Вызывает TestNotNull(TEXT("Multiply Node spawn"), Node)
803     Объявляет — UEdGraphPin* TopInputPin = Node->FindPin(TEXT("A"), EGPD_Input);
804     Объявляет — UEdGraphPin* BottomInputPin = Node->FindPin(TEXT("B"), EGPD_Input);
805     Объявляет — UEdGraphPin* OutputPin = Node->GetOutputPin();
806     Объявляет — UEdGraphPin* PinToConnectTo = *PinTypes.FindByPredicate([&AvailablePromoType](const UEdGraphPin* Pin) -> bool { return Pin && Pin->PinType.PinCategory == AvailablePromoType && Pin->Direction == EGPD_Output; });
809     Объявляет — const bool bConnectedTop = TypePromoTestUtils::TestPromotedConnection(TopInputPin, TypePin);
810     Объявляет — FString StatusMessage = FString::Printf(TEXT("Connecting '%s' to '%s'"), *K2Schema->TypeToText(TopInputPin->PinType).ToString(), *K2Schema->TypeToText(TypePin->PinType).ToString());
812     Вызывает TestTrue(StatusMessage, bConnectedTop)
815     Вызывает TestTrue(TEXT("Bottom Pin type propegates to new connection"), BottomInputPin->PinType.PinCategory == TypePin->PinType.PinCategory)
816     Вызывает TestTrue(TEXT("Output Pin type propegates to new connection"), OutputPin->PinType.PinCategory == TypePin->PinType.PinCategory)
819     Объявляет — const bool bConnectedBottom = TypePromoTestUtils::TestPromotedConnection(BottomInputPin, PinToConnectTo);
820     Объявляет — FString BottomStatusMessage = FString::Printf(TEXT("Bottom Pin '%s' Connecting to '%s' "), *K2Schema->TypeToText(BottomInputPin->PinType).ToString(), *K2Schema->TypeToText(PinToConnectTo->PinType).ToString());
822     Вызывает TestTrue(BottomStatusMessage, bConnectedBottom)
825     Вызывает TestTrue(TEXT("Top Pin type propegates to new connection"), TopInputPin->PinType.PinCategory == TypePin->PinType.PinCategory)
826     Объявляет — const FString FinalStatusMessage = FString::Printf(TEXT("Output pin propegates to new con: Output: '%s' New Pin: '%s'"), *K2Schema->TypeToText(OutputPin->PinType).ToString(), *K2Schema->TypeToText(PinToConnectTo->PinType).ToString());
828     Вызывает TestTrue(FinalStatusMessage, OutputPin->PinType.PinCategory == PinToConnectTo->PinType.PinCategory)
834 Вызывает TypePromoTestUtils::CleanupTestPins(PinTypes)
836 Вызывает BP_Primitive_Connections->MarkAsGarbage()
837 Вызывает BP_Primitive_Connections->Rename(nullptr, nullptr, REN_DontCreateRedirectors)
838 Вызывает TestGraph->MarkAsGarbage()
839 Вызывает TestNode->MarkAsGarbage()
842 Возвращает true
```

<a id="sym-1012548"></a>

## FPromotableOperatorPrimitivePromotions::RunTest::__anona2e5446a0202

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 796 · function

```
bool FPromotableOperatorPrimitivePromotions::RunTest::__anona2e5446a0202(const UEdGraphPin* Pin)
```

Лямбда AST · строки 796–796

```
796 Захват лямбды — [&TypeName]
796 Возвращает Pin && Pin->PinType.PinCategory == TypeName && Pin->Direction == EGPD_Output
```

<a id="sym-1012549"></a>

## FPromotableOperatorPrimitivePromotions::RunTest::__anona2e5446a0302

Source/Editor/BlueprintGraph/Private/Tests/TypePromotionTests.cpp, строка 806 · function

```
bool FPromotableOperatorPrimitivePromotions::RunTest::__anona2e5446a0302(const UEdGraphPin* Pin)
```

Лямбда AST · строки 806–806

```
806 Захват лямбды — [&AvailablePromoType]
806 Возвращает Pin && Pin->PinType.PinCategory == AvailablePromoType && Pin->Direction == EGPD_Output
```

<a id="sym-1012550"></a>

## FKCHandler_VariableSet::RegisterNet

Source/Editor/BlueprintGraph/Private/VariableSetHandler.cpp, строка 39 · function

```
void FKCHandler_VariableSet::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

Передаёт управление ResolveAndRegisterScopedTerm с аргументами Context, Net, Context.VariableReferences. Сам вызов записан как отдельная инструкция.

AST · строки 39–43

```
42 Вызывает ResolveAndRegisterScopedTerm(Context, Net, Context.VariableReferences)
```

<a id="sym-1012551"></a>

## FKCHandler_VariableSet::RegisterNets

Source/Editor/BlueprintGraph/Private/VariableSetHandler.cpp, строка 45 · function

```
void FKCHandler_VariableSet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 45–79

```
47 Если (UK2Node_Variable* SetterNode = Cast<UK2Node_Variable>(Node))
49   Вызывает SetterNode->CheckForErrors(CompilerContext.GetSchema(), Context.MessageLog)
52   Если (SetterNode->VariableReference.IsLocalScope() && SetterNode->GetPropertyForVariable() == nullptr)
54     Объявляет — FFormatNamedArguments Args;
55     Вызывает Args.Add(TEXT("VariableName"), FText::FromName(SetterNode->VariableReference.GetMemberName()))
57     Если (SetterNode->VariableReference.GetMemberScopeName() != Context.Function->GetName())
59       Вызывает Args.Add(TEXT("ScopeName"), FText::FromString(SetterNode->VariableReference.GetMemberScopeName()))
60       Вызывает CompilerContext.MessageLog.Warning(*FText::Format(LOCTEXT("LocalVariableNotFoundInScope_Error", "Unable to find local variable with name '{VariableName}' for @@, scope expected: @@, scope found: {ScopeName}"), Args).ToString(), Node, Node->GetGraph())
62     Иначе
64       Вызывает CompilerContext.MessageLog.Warning(*FText::Format(LOCTEXT("LocalVariableNotFound_Error", "Unable to find local variable with name '{VariableName}' for @@"), Args).ToString(), Node)
69 Перебор — for (UEdGraphPin* Net : Node->Pins)
71   Если (!Net->bOrphanedPin && (Net->Direction == EGPD_Input) && !CompilerContext.GetSchema()->IsMetaPin(*Net))
73     Если (ValidateAndRegisterNetIfLiteral(Context, Net))
75       Вызывает RegisterNet(Context, Net)
```

<a id="sym-1012552"></a>

## FKCHandler_VariableSet::InnerAssignment

Source/Editor/BlueprintGraph/Private/VariableSetHandler.cpp, строка 81 · function

```
void FKCHandler_VariableSet::InnerAssignment(FKismetFunctionContext & Context,UEdGraphNode * Node,UEdGraphPin * VariablePin,UEdGraphPin * ValuePin)
```

AST · строки 81–135

```
83 Объявляет — FBPTerminal** VariableTerm = Context.NetMap.Find(VariablePin);
84 Если (VariableTerm == nullptr)
86   Записывает в VariableTerm значение Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(VariablePin))
89 Объявляет — FBPTerminal** ValueTerm = Context.LiteralHackMap.Find(ValuePin);
90 Если (ValueTerm == nullptr)
92   Записывает в ValueTerm значение Context.NetMap.Find(FEdGraphUtilities::GetNetFromPin(ValuePin))
95 Если (VariableTerm && ValueTerm)
97   Вызывает FKismetCompilerUtilities::CreateObjectAssignmentStatement(Context, Node, *ValueTerm, *VariableTerm, (UsesVariablePinAsKey() ? VariablePin : nullptr))
103   Если (!(*VariableTerm)->IsTermWritable())
106     Если (!(*VariableTerm)->AssociatedVarProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
108       Если (Context.EnforceConstCorrectness())
110         Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("WriteToReadOnlyContext_Error", "Variable @@ is read-only within this context and cannot be set to a new value").ToString(), VariablePin)
112       Иначе
115         Вызывает CompilerContext.MessageLog.Warning(*LOCTEXT("WriteToReadOnlyContext_Warning", "Variable @@ is considered to be read-only within this context and should not be set to a new value").ToString(), VariablePin)
118     Иначе
120       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("WriteConst_Error", "Cannot write to const @@").ToString(), VariablePin)
124 Иначе
126   Если (VariablePin != ValuePin)
128     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveValueIntoVariablePin_Error", "Failed to resolve term @@ passed into @@").ToString(), ValuePin, VariablePin)
130   Иначе
132     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ResolveTermPassed_Error", "Failed to resolve term passed into @@").ToString(), VariablePin)
```

<a id="sym-1012553"></a>

## FKCHandler_VariableSet::GenerateAssigments

Source/Editor/BlueprintGraph/Private/VariableSetHandler.cpp, строка 137 · function

```
void FKCHandler_VariableSet::GenerateAssigments(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 137–159

```
143 Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
145   Объявляет — UEdGraphPin* Pin = Node->Pins[PinIndex];
147   Если (CompilerContext.GetSchema()->IsMetaPin(*Pin))
150   Иначе
150     Если (Pin->Direction == EGPD_Input)
152       Вызывает InnerAssignment(Context, Node, Pin, Pin)
154     Иначе
156       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ExpectedOnlyInputPins_Error", "Expected only input pins on @@ but found @@").ToString(), Node, Pin)
```

<a id="sym-1012554"></a>

## FKCHandler_VariableSet::Compile

Source/Editor/BlueprintGraph/Private/VariableSetHandler.cpp, строка 161 · function

```
void FKCHandler_VariableSet::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 161–167

```
163 Вызывает GenerateAssigments(Context, Node)
166 Вызывает GenerateSimpleThenGoto(Context, *Node)
```

<a id="sym-1012555"></a>

## FKCHandler_VariableSet::Transform

Source/Editor/BlueprintGraph/Private/VariableSetHandler.cpp, строка 169 · function

```
void FKCHandler_VariableSet::Transform(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 169–258

```
171 Объявляет — UK2Node_VariableSet* SetNode = Cast<UK2Node_VariableSet>(Node);
172 Если (!SetNode)
174   Завершает вызов без значения
179 Объявляет — const bool bIsLocalScope = SetNode->VariableReference.IsLocalScope();
183 Если (!bIsLocalScope && !SetNode->HasFieldNotificationBroadcast())
185   Если (SetNode->ShouldFlushDormancyOnSet())
188     Объявляет — UK2Node_CallFunction* CallFuncNode = Node->GetGraph()->CreateIntermediateNode<UK2Node_CallFunction>();
189     Вызывает CallFuncNode->FunctionReference.SetExternalMember(NAME_FlushNetDormancy, AActor::StaticClass())
190     Вызывает CallFuncNode->AllocateDefaultPins()
193     Объявляет — UEdGraphPin* NewSelfPin = CallFuncNode->FindPinChecked(UEdGraphSchema_K2::PN_Self);
194     Объявляет — UEdGraphPin* OldSelfPin = Node->FindPinChecked(UEdGraphSchema_K2::PN_Self);
195     Вызывает NewSelfPin->CopyPersistentDataFromOldPin(*OldSelfPin)
198     Объявляет — UEdGraphPin* OldExecPin = Node->FindPin(UEdGraphSchema_K2::PN_Execute);
199     Вызывает check(OldExecPin)
201     Объявляет — UEdGraphPin* NewExecPin = CallFuncNode->GetExecPin();
202     Если (ensure(NewExecPin))
204       Вызывает NewExecPin->CopyPersistentDataFromOldPin(*OldExecPin)
205       Вызывает OldExecPin->BreakAllPinLinks()
206       Вызывает CallFuncNode->GetThenPin()->MakeLinkTo(OldExecPin)
210   Если (SetNode->HasLocalRepNotify())
212     Объявляет — UK2Node_CallFunction* CallFuncNode = Node->GetGraph()->CreateIntermediateNode<UK2Node_CallFunction>();
213     Вызывает CallFuncNode->FunctionReference.SetExternalMember(SetNode->GetRepNotifyName(), SetNode->GetVariableSourceClass())
214     Вызывает CallFuncNode->AllocateDefaultPins()
217     Объявляет — UEdGraphPin* NewSelfPin = CallFuncNode->FindPinChecked(UEdGraphSchema_K2::PN_Self);
218     Объявляет — UEdGraphPin* OldSelfPin = Node->FindPinChecked(UEdGraphSchema_K2::PN_Self);
219     Вызывает NewSelfPin->CopyPersistentDataFromOldPin(*OldSelfPin)
222     Объявляет — UEdGraphPin* OldThenPin = Node->FindPin(UEdGraphSchema_K2::PN_Then);
223     Вызывает check(OldThenPin)
225     Объявляет — UEdGraphPin* NewThenPin = CallFuncNode->GetThenPin();
226     Если (ensure(NewThenPin))
229       Вызывает NewThenPin->CopyPersistentDataFromOldPin(*OldThenPin)
230       Вызывает OldThenPin->BreakAllPinLinks()
231       Вызывает OldThenPin->MakeLinkTo(CallFuncNode->GetExecPin())
235   Если (SetNode->IsNetProperty())
242     Если (FProperty* Property = SetNode->GetPropertyForVariable())
244       Если (UEdGraphNode* MarkPropertyDirtyNode = FKCPushModelHelpers::ConstructMarkDirtyNodeForProperty(Context, Property, Node->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
247         Объявляет — UEdGraphPin* OldThenPin = Node->FindPinChecked(UEdGraphSchema_K2::PN_Then);
248         Объявляет — UEdGraphPin* NewThenPin = MarkPropertyDirtyNode->FindPinChecked(UEdGraphSchema_K2::PN_Then);
249         Объявляет — UEdGraphPin* NewInPin = MarkPropertyDirtyNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute);
251         Вызывает NewThenPin->CopyPersistentDataFromOldPin(*OldThenPin)
252         Вызывает OldThenPin->BreakAllPinLinks()
253         Вызывает OldThenPin->MakeLinkTo(NewInPin)
```

<a id="sym-1012556"></a>

## UAnimNotifyEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Public/AnimNotifyEventNodeSpawner.h, строка 23 · prototype

```
UE_API UAnimNotifyEventNodeSpawner * UAnimNotifyEventNodeSpawner::Create(const FSoftObjectPath & InSkeletonObjectPath,FName InNotifyName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009316)

Комментарий исходника

```
Creates a new UAnimNotifyEventNodeSpawner 

@param  NotifyName	The name you want assigned to the event.
@return A newly allocated instance of this class.
```

<a id="sym-1012557"></a>

## UAnimNotifyEventNodeSpawner::GetSkeletonObjectPath

Source/Editor/BlueprintGraph/Public/AnimNotifyEventNodeSpawner.h, строка 26 · function

```
const FSoftObjectPath & UAnimNotifyEventNodeSpawner::GetSkeletonObjectPath() const
```

Границы Ctags · строки 26–26

```
26 Возвращает SkeletonObjectPath
```

<a id="sym-1012558"></a>

## FBlueprintActionDatabase::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 49 · prototype

```
FBlueprintActionDatabase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDatabaseEntryUpdated,UObject *)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDatabaseEntryUpdated,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1012559"></a>

## FBlueprintActionDatabase::~FBlueprintActionDatabase

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 58 · prototype

```
UE_API FBlueprintActionDatabase::~FBlueprintActionDatabase()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009485)

Комментарий исходника

```
Destructor
```

<a id="sym-1012560"></a>

## FBlueprintActionDatabase::Get

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 66 · prototype

```
UE_API FBlueprintActionDatabase & FBlueprintActionDatabase::Get()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009481)

Комментарий исходника

```
Getter to access the database singleton. Will populate the database first 
if this is the first time accessing it.

@return The singleton instance of FBlueprintActionDatabase.
```

<a id="sym-1012561"></a>

## FBlueprintActionDatabase::TryGet

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 69 · prototype

```
UE_API FBlueprintActionDatabase * FBlueprintActionDatabase::TryGet()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009482)

Комментарий исходника

```
Getter to access the datbase singleton, will return null if the database has not been initialized
```

<a id="sym-1012562"></a>

## FBlueprintActionDatabase::Tick

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 72 · prototype

```
UE_API void FBlueprintActionDatabase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009488)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-1012563"></a>

## FBlueprintActionDatabase::GetTickableTickType

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 73 · function

```
ETickableTickType FBlueprintActionDatabase::GetTickableTickType() const
```

AST · строки 73–73

```
73 Возвращает ETickableTickType::Always
```

<a id="sym-1012564"></a>

## FBlueprintActionDatabase::GetStatId

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 74 · prototype

```
UE_API TStatId FBlueprintActionDatabase::GetStatId() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009489)

<a id="sym-1012565"></a>

## FBlueprintActionDatabase::AddReferencedObjects

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 78 · prototype

```
UE_API void FBlueprintActionDatabase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009486)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1012566"></a>

## FBlueprintActionDatabase::GetReferencerName

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 79 · prototype

```
UE_API FString FBlueprintActionDatabase::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009487)

<a id="sym-1012567"></a>

## FBlueprintActionDatabase::GetAllActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 94 · prototype

```
UE_API FActionRegistry const & FBlueprintActionDatabase::GetAllActions()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009504)

Комментарий исходника

```
Will populate the database first if it hasn't been created yet, and then 
returns it in its entirety. 

Each node spawner is categorized by a class orasset. A spawner that 
corresponds to a specific class field (like a function, property, enum, 
etc.) will be listed under that field's class owner. Remaining spawners 
that can't be categorized this way will be registered by asset or node 
type.

@return The entire action database, which maps specific objects to arrays of associated node-spawners.
```

<a id="sym-1012568"></a>

## FBlueprintActionDatabase::RefreshAll

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 100 · prototype

```
UE_API void FBlueprintActionDatabase::RefreshAll()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009491)

Комментарий исходника

```
Populates the action database from scratch. Loops over every known class
and records a set of node-spawners associated with each.
```

<a id="sym-1012569"></a>

## FBlueprintActionDatabase::RefreshWorlds

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 105 · prototype

```
UE_API void FBlueprintActionDatabase::RefreshWorlds()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009492)

Комментарий исходника

```
Populates the action database with all level script actions from all active editor worlds.
```

<a id="sym-1012570"></a>

## FBlueprintActionDatabase::DeferredRemoveEntry

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 110 · prototype

```
UE_API void FBlueprintActionDatabase::DeferredRemoveEntry(FObjectKey const & InKey)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009490)

Комментарий исходника

```
Removes the entry with the given key on the next tick.
```

<a id="sym-1012571"></a>

## FBlueprintActionDatabase::RefreshClassActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 118 · prototype

```
UE_API void FBlueprintActionDatabase::RefreshClassActions(UClass * const Class)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009493)

Комментарий исходника

```
Finds the database entry for the specified class and wipes it, 
repopulating it with a fresh set of associated node-spawners. 

@param  Class	The class entry you want rebuilt.
```

<a id="sym-1012572"></a>

## FBlueprintActionDatabase::RefreshAssetActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 126 · prototype

```
UE_API void FBlueprintActionDatabase::RefreshAssetActions(UObject * const AssetObject)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009496)

Комментарий исходника

```
Finds the database entry for the specified asset and wipes it,
repopulating it with a fresh set of associated node-spawners.

@param  AssetObject	The asset entry you want rebuilt.
```

<a id="sym-1012573"></a>

## FBlueprintActionDatabase::RefreshComponentActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 131 · prototype

```
UE_API void FBlueprintActionDatabase::RefreshComponentActions()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009498)

Комментарий исходника

```
Updates all component related actions
```

<a id="sym-1012574"></a>

## FBlueprintActionDatabase::ClearAssetActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 140 · prototype

```
UE_API bool FBlueprintActionDatabase::ClearAssetActions(UObject * const AssetObject)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009500)

Комментарий исходника

```
Finds the database entry for the specified object and wipes it. The entry 
won't be rebuilt, unless RefreshAssetActions() is explicitly called after.

@param  AssetObject	
@return True if an entry was found and removed.
```

<a id="sym-1012575"></a>

## FBlueprintActionDatabase::ClearAssetActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 149 · prototype

```
UE_API bool FBlueprintActionDatabase::ClearAssetActions(const FObjectKey & AssetObjectKey)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009501)

Комментарий исходника

```
Finds the database entry for the specified object and wipes it. The entry
won't be rebuilt, unless RefreshAssetActions() is explicitly called after.

@param  AssetObjectKey
@return True if an entry was found and removed.
```

<a id="sym-1012576"></a>

## FBlueprintActionDatabase::ClearUnloadedAssetActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 157 · prototype

```
UE_API void FBlueprintActionDatabase::ClearUnloadedAssetActions(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009502)

Комментарий исходника

```
Finds the database entry for the specified unloaded asset and wipes it.
The entry won't be rebuilt, unless RefreshAssetActions() is explicitly called after.

@param ObjectPath	Object's path to lookup into the database
```

<a id="sym-1012577"></a>

## FBlueprintActionDatabase::MoveUnloadedAssetActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 165 · prototype

```
UE_API void FBlueprintActionDatabase::MoveUnloadedAssetActions(const FSoftObjectPath & SourceObjectPath,const FSoftObjectPath & TargetObjectPath)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009503)

Комментарий исходника

```
Moves the unloaded asset actions from one location to another

@param SourceObjectPath	The object path that the data can currently be found under
@param TargetObjectPath	The object path that the data should be moved to
```

<a id="sym-1012578"></a>

## FBlueprintActionDatabase::OnEntryUpdated

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 168 · function

```
FOnDatabaseEntryUpdated & FBlueprintActionDatabase::OnEntryUpdated()
```

Границы Ctags · строки 168–168

```
168 Возвращает EntryRefreshDelegate
```

<a id="sym-1012579"></a>

## FBlueprintActionDatabase::OnEntryRemoved

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 170 · function

```
FOnDatabaseEntryUpdated & FBlueprintActionDatabase::OnEntryRemoved()
```

Границы Ctags · строки 170–170

```
170 Возвращает EntryRemovedDelegate
```

<a id="sym-1012580"></a>

## FBlueprintActionDatabase::IsClassAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 192 · prototype

```
UE_API bool FBlueprintActionDatabase::IsClassAllowed(UClass const * InClass,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009508)

Комментарий исходника

```
Check whether the global filter applies to this class
```

<a id="sym-1012581"></a>

## FBlueprintActionDatabase::IsClassAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 193 · prototype

```
UE_API bool FBlueprintActionDatabase::IsClassAllowed(const FTopLevelAssetPath & InClassPath,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009509)

<a id="sym-1012582"></a>

## FBlueprintActionDatabase::HasClassFiltering

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 196 · prototype

```
UE_API bool FBlueprintActionDatabase::HasClassFiltering()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009510)

Комментарий исходника

```
Check whether we have any class filtering applied
```

<a id="sym-1012583"></a>

## FBlueprintActionDatabase::IsFieldAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 199 · prototype

```
UE_API bool FBlueprintActionDatabase::IsFieldAllowed(UField const * InField,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009511)

Комментарий исходника

```
Check whether permissions allow this field
```

<a id="sym-1012584"></a>

## FBlueprintActionDatabase::IsFunctionAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 202 · prototype

```
UE_API bool FBlueprintActionDatabase::IsFunctionAllowed(UFunction const * InFunction,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009512)

Комментарий исходника

```
Check whether permissions allow this function
```

<a id="sym-1012585"></a>

## FBlueprintActionDatabase::IsEnumAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 205 · prototype

```
UE_API bool FBlueprintActionDatabase::IsEnumAllowed(UEnum const * InEnum,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009513)

Комментарий исходника

```
Check whether permissions allow this enum
```

<a id="sym-1012586"></a>

## FBlueprintActionDatabase::IsEnumAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 206 · prototype

```
UE_API bool FBlueprintActionDatabase::IsEnumAllowed(const FTopLevelAssetPath & InEnumPath,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009514)

<a id="sym-1012587"></a>

## FBlueprintActionDatabase::IsStructAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 209 · prototype

```
UE_API bool FBlueprintActionDatabase::IsStructAllowed(UScriptStruct const * InStruct,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009515)

Комментарий исходника

```
Check whether permissions allow this struct
```

<a id="sym-1012588"></a>

## FBlueprintActionDatabase::IsStructAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 210 · prototype

```
UE_API bool FBlueprintActionDatabase::IsStructAllowed(const FTopLevelAssetPath & InStructPath,EPermissionsContext InContext)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009516)

<a id="sym-1012589"></a>

## FBlueprintActionDatabase::IsPinTypeAllowed

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 213 · prototype

```
UE_API bool FBlueprintActionDatabase::IsPinTypeAllowed(const FEdGraphPinType & InPinType,const FTopLevelAssetPath & InUnloadedAssetPath=FTopLevelAssetPath ())
```

[Разбор связанной реализации](symbols-1010.md#sym-1009517)

Комментарий исходника

```
Check whether permissions allow this pin type. InUnloadedAssetPath will be used in the case where a InPinType.PinSubCategoryObject is unable to be resolved.
```

<a id="sym-1012590"></a>

## FBlueprintActionDatabase::FBlueprintActionDatabase

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 217 · prototype

```
UE_API FBlueprintActionDatabase::FBlueprintActionDatabase()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009483)

Комментарий исходника

```
Private constructor for singleton purposes.
```

<a id="sym-1012591"></a>

## FBlueprintActionDatabase::Init

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 218 · prototype

```
UE_API void FBlueprintActionDatabase::Init()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009484)

<a id="sym-1012592"></a>

## FBlueprintActionDatabase::RegisterAllNodeActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 225 · prototype

```
UE_API void FBlueprintActionDatabase::RegisterAllNodeActions(FBlueprintActionDatabaseRegistrar & Registrar)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009505)

Комментарий исходника

```
@param  Registrar
```

<a id="sym-1012593"></a>

## FBlueprintActionDatabase::OnBlueprintChanged

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 230 · prototype

```
UE_API void FBlueprintActionDatabase::OnBlueprintChanged(UBlueprint *)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009506)

Комментарий исходника

```
This exists only because we need a pointer to associate our delegates with
```

<a id="sym-1012594"></a>

## FBlueprintActionDatabase::PreRefresh

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabase.h, строка 233 · prototype

```
UE_API void FBlueprintActionDatabase::PreRefresh(bool bRefreshAll)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009507)

Комментарий исходника

```
Refresh other systems before a full or partial refresh
```

<a id="sym-1012595"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 43 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009523)

Комментарий исходника

```
Attempts to suss out the key that this action should be registered under;
if it doesn't find a better one then it associates the action with the
node filling this out.

@param  NodeSpawner	The new node spawner that you wish to register.
```

<a id="sym-1012596"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 53 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UClass const * ClassOwner,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009524)

Комментарий исходника

```
Each action should be recorded under a specific UField key; primarily to
refresh those actions when the corresponding asset is updated (Blueprint
regenerated, struct added/deleted, etc.).

@param  FieldOwner	A field object that the node is associated with (flags when this action should be updated).
@param  NodeSpawner	The new node spawner that you wish to register.
```

<a id="sym-1012597"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 54 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UEnum const * EnumOwner,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009525)

<a id="sym-1012598"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 55 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UScriptStruct const * StructOwner,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009526)

<a id="sym-1012599"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 56 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UField const * FieldOwner,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009527)

<a id="sym-1012600"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 57 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(FAssetData const & AssetDataOwner,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009529)

<a id="sym-1012601"></a>

## FBlueprintActionDatabaseRegistrar::AddBlueprintAction

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 66 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddBlueprintAction(UObject const * AssetOwner,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009528)

Комментарий исходника

```
Special case for asset bound actions (we want to clean-up/refresh these
when the corresponding asset is updated). AssetOwner must be an asset!

@param  AssetOwner	An asset object that the node is associated with (flags when this action should be updated).
@param  NodeSpawner	The new node spawner that you wish to register.
```

<a id="sym-1012602"></a>

## FBlueprintActionDatabaseRegistrar::IsOpenForRegistration

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 78 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::IsOpenForRegistration(UObject const * OwnerKey)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009530)

Комментарий исходника

```
Occasionally (when an asset is added/refreshed), this registrar will be
passed around to gather only specific keyed actions (see ActionKeyFilter).
In that case, it will block registration of all unwanted keys.
Functionality wise this doesn't matter to UK2Node, but UK2Node may be
able to save on some work/allocations if it knew this beforehand.

@param  OwnerKey		The key you wish to register your action(s) under.
@return True if the OwnerKey would is allowed to register actions, false if it would be blocked.
```

<a id="sym-1012603"></a>

## FBlueprintActionDatabaseRegistrar::IsOpenForRegistration

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 79 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::IsOpenForRegistration(FAssetData const & AssetDataOwner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009531)

<a id="sym-1012604"></a>

## FBlueprintActionDatabaseRegistrar::GetActionKeyFilter

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 82 · function

```
UObject const * FBlueprintActionDatabaseRegistrar::GetActionKeyFilter() const
```

AST · строки 82–85

```
84 Возвращает ActionKeyFilter
```

<a id="sym-1012605"></a>

## FBlueprintActionDatabaseRegistrar::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 88 · prototype

```
FBlueprintActionDatabaseRegistrar::DECLARE_DELEGATE_RetVal_OneParam(UBlueprintNodeSpawner *,FMakeStructSpawnerDelegate,const UScriptStruct *)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (UBlueprintNodeSpawner *,FMakeStructSpawnerDelegate,const UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1012606"></a>

## FBlueprintActionDatabaseRegistrar::RegisterStructActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 95 · prototype

```
UE_API int32 FBlueprintActionDatabaseRegistrar::RegisterStructActions(const FMakeStructSpawnerDelegate & MakeActionCallback)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009532)

Комментарий исходника

```
@param  MakeActionCallback
@return
```

<a id="sym-1012607"></a>

## FBlueprintActionDatabaseRegistrar::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 98 · prototype

```
FBlueprintActionDatabaseRegistrar::DECLARE_DELEGATE_RetVal_OneParam(UBlueprintNodeSpawner *,FMakeEnumSpawnerDelegate,const UEnum *)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (UBlueprintNodeSpawner *,FMakeEnumSpawnerDelegate,const UEnum *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1012608"></a>

## FBlueprintActionDatabaseRegistrar::RegisterEnumActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 105 · prototype

```
UE_API int32 FBlueprintActionDatabaseRegistrar::RegisterEnumActions(const FMakeEnumSpawnerDelegate & MakeActionCallback)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009534)

Комментарий исходника

```
@param  MakeActionCallback
@return
```

<a id="sym-1012609"></a>

## FBlueprintActionDatabaseRegistrar::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 108 · prototype

```
FBlueprintActionDatabaseRegistrar::DECLARE_DELEGATE_RetVal_OneParam(UBlueprintNodeSpawner *,FMakeFuncSpawnerDelegate,const UFunction *)
```

Явное объявление · строки 108–108

```
Объявляет одноадресный делегат. Аргументы объявления — (UBlueprintNodeSpawner *,FMakeFuncSpawnerDelegate,const UFunction *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1012610"></a>

## FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 116 · function

```
int32 FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions(const FMakeFuncSpawnerDelegate & MakeActionCallback)
```

AST · строки 116–119

```
118 Возвращает RegisterClassFactoryActions(T::StaticClass(), MakeActionCallback)
```

<a id="sym-1012611"></a>

## FBlueprintActionDatabaseRegistrar::FBlueprintActionDatabaseRegistrar

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 128 · prototype

```
UE_API FBlueprintActionDatabaseRegistrar::FBlueprintActionDatabaseRegistrar(FActionRegistry & Database,FUnloadedActionRegistry & UnloadedDatabase,FPrimingQueue & PrimingQueue,TSubclassOf<UEdGraphNode> DefaultKey={})
```

[Разбор связанной реализации](symbols-1010.md#sym-1009522)

<a id="sym-1012612"></a>

## FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 137 · prototype

```
UE_API int32 FBlueprintActionDatabaseRegistrar::RegisterClassFactoryActions(const UClass * TargetType,const FMakeFuncSpawnerDelegate & MakeActionCallback)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009536)

Комментарий исходника

```
@param  TargetType    
@param  MakeActionCallback    
@return
```

<a id="sym-1012613"></a>

## FBlueprintActionDatabaseRegistrar::AddActionToDatabase

Source/Editor/BlueprintGraph/Public/BlueprintActionDatabaseRegistrar.h, строка 145 · prototype

```
UE_API bool FBlueprintActionDatabaseRegistrar::AddActionToDatabase(UObject const * ActionKey,UBlueprintNodeSpawner * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009538)

Комментарий исходника

```
Internal method that actually adds the action to the database.

@param  ActionKey	The key you want the action listed under.
@param  NodeSpawner	The new node spawner that you wish to register.
```

<a id="sym-1012614"></a>

## FBlueprintActionInfo::FBlueprintActionInfo

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 99 · prototype

```
UE_API FBlueprintActionInfo::FBlueprintActionInfo(UObject const * ActionOwner,UBlueprintNodeSpawner const * Action)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009628)

<a id="sym-1012615"></a>

## FBlueprintActionInfo::FBlueprintActionInfo

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 102 · prototype

```
UE_API FBlueprintActionInfo::FBlueprintActionInfo(FBlueprintActionInfo const & Rhs,IBlueprintNodeBinder::FBindingSet const & Bindings)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009629)

<a id="sym-1012616"></a>

## FBlueprintActionInfo::GetActionOwner

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 110 · prototype

```
UE_API UObject const * FBlueprintActionInfo::GetActionOwner() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009630)

Комментарий исходника

```
Retrieves the key that the wrapped action is associated with in the 
FBlueprintActionDatabase (either a UClass, or asset object).

@return The class/asset that this action conceptually belongs to.
```

<a id="sym-1012617"></a>

## FBlueprintActionInfo::GetBindings

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 117 · prototype

```
UE_API IBlueprintNodeBinder::FBindingSet const & FBlueprintActionInfo::GetBindings() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009631)

Комментарий исходника

```
Retrieves any bindings that the action will apply to spawned nodes.

@return The set of bindings tied to this action.
```

<a id="sym-1012618"></a>

## FBlueprintActionInfo::GetOwnerClass

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 127 · prototype

```
UE_API UClass const * FBlueprintActionInfo::GetOwnerClass()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009632)

Комментарий исходника

```
Retrieves a class associated with the wrapped action. Intended to be the 
action's class "owner". Could be null if the action is keyed to an asset.
Will not be the spawner's NodeClass (even if it is keyed to it in the 
database).

@return The class that this action conceptually belongs to (null if the action is keyed to an asset that we cannot derive a class from).
```

<a id="sym-1012619"></a>

## FBlueprintActionInfo::GetNodeClass

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 135 · prototype

```
UE_API UClass const * FBlueprintActionInfo::GetNodeClass()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009633)

Комментарий исходника

```
Retrieves the node class that the wrapped action will spawn (assume to 
be not null).

@return The node type that the action will spawn.
```

<a id="sym-1012620"></a>

## FBlueprintActionInfo::GetAssociatedMemberField

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 144 · prototype

```
UE_API FFieldVariant FBlueprintActionInfo::GetAssociatedMemberField()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009634)

Комментарий исходника

```
Certain actions are associated with specific member fields (a member 
function call, a variable get/set, etc.) This retrieves that member field 
if there is one (not all actions have an associated field).

@return The member field associated with the wrapped action (null if there isn't one).
```

<a id="sym-1012621"></a>

## FBlueprintActionInfo::GetAssociatedProperty

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 154 · prototype

```
UE_API FProperty const * FBlueprintActionInfo::GetAssociatedProperty()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009635)

Комментарий исходника

```
Certain actions are associated with specific properties (like delegate  
node spawners, or variable get/set spawners) This retrieves that property
from the wrapped action if it can (not all actions have an associated 
property).

@return The property associated with the wrapped action (null if there isn't one).
```

<a id="sym-1012622"></a>

## FBlueprintActionInfo::GetAssociatedFunction

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 163 · prototype

```
UE_API UFunction const * FBlueprintActionInfo::GetAssociatedFunction()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009636)

Комментарий исходника

```
Certain actions are associated with specific functions (like function    
call spawners, or event spawners) This retrieves the function from the 
wrapped action if it can (not all actions have an associated function).

@return The function associated with the wrapped action (null if there isn't one).
```

<a id="sym-1012623"></a>

## ENUM_CLASS_FLAGS

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 205 · prototype

```
ENUM_CLASS_FLAGS(EActionFilterTestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1012624"></a>

## FActionFilterTest::FActionFilterTest

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 219 · prototype

```
UE_API FActionFilterTest::FActionFilterTest(const FRejectionDelegate Delegate,FString Name,EActionFilterTestFlags Flags=EActionFilterTestFlags::Default)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009637)

<a id="sym-1012625"></a>

## FActionFilterTest::WithFlags

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 221 · function

```
TSharedRef<FActionFilterTest> FActionFilterTest::WithFlags(EActionFilterTestFlags InFlags)
```

AST · строки 221–225

```
223 Вызывает EnumAddFlags(Flags, InFlags)
224 Возвращает AsShared()
```

<a id="sym-1012626"></a>

## FActionFilterTest::Call

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 227 · prototype

```
UE_API bool FActionFilterTest::Call(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & ActionInfo)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009638)

<a id="sym-1012627"></a>

## FActionFilterTest::operator ==

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 228 · prototype

```
UE_API bool FActionFilterTest::operator ==(const FActionFilterTest & other) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009639)

<a id="sym-1012628"></a>

## FBlueprintActionFilter::FBlueprintActionFilter

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 294 · prototype

```
UE_API FBlueprintActionFilter::FBlueprintActionFilter(const EFlags InFlags=BPFILTER_NoFlags)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009640)

Комментарий исходника

```
@param InFlags - Filter configuration flags.
```

<a id="sym-1012629"></a>

## FBlueprintActionFilter::FTargetClassFilterData::operator ==

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 327 · function

```
bool FBlueprintActionFilter::FTargetClassFilterData::operator ==(const FTargetClassFilterData & Other) const
```

AST · строки 327–330

```
329 Возвращает TargetClass == Other.TargetClass && HiddenCategories == Other.HiddenCategories
```

<a id="sym-1012630"></a>

## FBlueprintActionFilter::AddUnique

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 335 · prototype

```
UE_API void FBlueprintActionFilter::AddUnique(TArray<FTargetClassFilterData> & ToArray,UClass * TargetClass)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009641)

Комментарий исходника

```
Helper to add a class to the TargetClasses, TargetClass may already be in the array
```

<a id="sym-1012631"></a>

## FBlueprintActionFilter::Add

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 338 · prototype

```
UE_API void FBlueprintActionFilter::Add(TArray<FTargetClassFilterData> & ToArray,UClass * TargetClass)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009642)

Комментарий исходника

```
Helper to add a class to the TargetClasses, fills out FTargetClassFilterData
```

<a id="sym-1012632"></a>

## FBlueprintActionFilter::AddRejectionTest

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 353 · prototype

```
UE_API void FBlueprintActionFilter::AddRejectionTest(FRejectionTestDelegate RejectionTestDelegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009643)

Комментарий исходника

```
Users can extend the filter and add their own rejection tests with this
method. We use rejection "IsFiltered" tests rather than inclusive tests 
because it is more optimal to whittle down the list of actions early.

@param  RejectionTestDelegate	The rejection test you wish to add to this filter.
```

<a id="sym-1012633"></a>

## FBlueprintActionFilter::AddRejectionTest

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 359 · prototype

```
UE_API void FBlueprintActionFilter::AddRejectionTest(TSharedRef<FActionFilterTest> RejectionTest)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009644)

Комментарий исходника

```
@param  RejectionTest	a test this filter will run to cull blueprint actions
@param  Flags	List of flags that will be added in the provided rejection test
```

<a id="sym-1012634"></a>

## FBlueprintActionFilter::IsFiltered

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 369 · prototype

```
UE_API bool FBlueprintActionFilter::IsFiltered(FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009645)

Комментарий исходника

```
Query to check and see if the specified action gets filtered out by this 
(and any and'd/or'd filters). NOT marked const to keep 
FIsFilteredDelegates from recursively calling.

@param  BlueprintAction	The node-spawner you wish to test.
@return False if the action passes the filter, otherwise false (the action got filtered out).
```

<a id="sym-1012635"></a>

## FBlueprintActionFilter::operator |=

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 381 · prototype

```
UE_API FBlueprintActionFilter const & FBlueprintActionFilter::operator |=(FBlueprintActionFilter const & Rhs)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009646)

Комментарий исходника

```
Appends another filter to be utilized in IsFiltered() queries, extending  
the query to be: IsFilteredByThis() || Rhs.IsFiltered()

NOTE: Appending additional filters can hinder performance (as the
      additional filter has to loop over its tests foreach database entry)

@param  Rhs	The filter to append to this one.
@return This.
```

<a id="sym-1012636"></a>

## FBlueprintActionFilter::operator &=

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 393 · prototype

```
UE_API FBlueprintActionFilter const & FBlueprintActionFilter::operator &=(FBlueprintActionFilter const & Rhs)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009647)

Комментарий исходника

```
Appends another filter to be utilized in IsFiltered() queries, extending  
the query to be: IsFilteredByThis() && Rhs.IsFiltered()

NOTE: Appending additional filters can hinder performance (as the
      additional filter has to loop over its tests foreach database entry)

@param  Rhs	The filter to append to this one.
@return This.
```

<a id="sym-1012637"></a>

## FBlueprintActionFilter::HasAnyFlags

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 398 · function

```
bool FBlueprintActionFilter::HasAnyFlags(EFlags InFlags) const
```

AST · строки 398–401

```
400 Возвращает (FilterFlags & InFlags) != 0
```

<a id="sym-1012638"></a>

## FBlueprintActionFilter::HasAllFlags

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 406 · function

```
bool FBlueprintActionFilter::HasAllFlags(EFlags InFlags) const
```

AST · строки 406–409

```
408 Возвращает (FilterFlags & InFlags) == InFlags
```

<a id="sym-1012639"></a>

## FBlueprintActionFilter::IsFilterTestTraceLoggingEnabled

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 412 · prototype

```
UE_API bool FBlueprintActionFilter::IsFilterTestTraceLoggingEnabled()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009649)

<a id="sym-1012640"></a>

## FBlueprintActionFilter::IsFilterTestStatsLoggingEnabled

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 413 · prototype

```
UE_API bool FBlueprintActionFilter::IsFilterTestStatsLoggingEnabled()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009650)

<a id="sym-1012641"></a>

## FBlueprintActionFilter::GetFilterTestProfile

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 414 · prototype

```
UE_API TArray<FString> FBlueprintActionFilter::GetFilterTestProfile()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009651)

<a id="sym-1012642"></a>

## FBlueprintActionFilter::IsFilteredByThis

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 425 · prototype

```
UE_API bool FBlueprintActionFilter::IsFilteredByThis(FBlueprintActionInfo & BlueprintAction) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009648)

Комментарий исходника

```
Query to check and see if the specified action gets filtered out by this 
(does not take into consideration any and'd/or'd filters).

@param  BlueprintAction	The node-spawner you wish to test.
@return False if the action passes the filter, otherwise true (the action got filtered out).
```

<a id="sym-1012643"></a>

## FBlueprintActionFilter::BeginFilterTestProfileEvent

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 451 · prototype

```
UE_API FFilterTestProfileRecord * FBlueprintActionFilter::BeginFilterTestProfileEvent(int32 FilterTestIndex,uint64 FilterTestFuncPtr) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009653)

<a id="sym-1012644"></a>

## FBlueprintActionFilter::EndFilterTestProfileEvent

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 452 · prototype

```
UE_API void FBlueprintActionFilter::EndFilterTestProfileEvent(FFilterTestProfileRecord * InEvent,bool bWasFiltered,double StartTime) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009654)

<a id="sym-1012645"></a>

## ENUM_CLASS_FLAGS

Source/Editor/BlueprintGraph/Public/BlueprintActionFilter.h, строка 456 · prototype

```
ENUM_CLASS_FLAGS(FBlueprintActionFilter::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1012646"></a>

## FPerBlueprintSettings::operator ==

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 63 · function

```
bool FPerBlueprintSettings::operator ==(const FPerBlueprintSettings & Other) const
```

AST · строки 63–66

```
65 Возвращает Breakpoints == Other.Breakpoints && WatchedPins == Other.WatchedPins
```

<a id="sym-1012647"></a>

## UBlueprintEditorSettings::GetFunctionPermissions

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 354 · function

```
FPathPermissionList & UBlueprintEditorSettings::GetFunctionPermissions()
```

Границы Ctags · строки 354–354

```
354 Возвращает FunctionPermissions
```

<a id="sym-1012648"></a>

## UBlueprintEditorSettings::GetStructPermissions

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 357 · function

```
FPathPermissionList & UBlueprintEditorSettings::GetStructPermissions()
```

Границы Ctags · строки 357–357

```
357 Возвращает StructPermissions
```

<a id="sym-1012649"></a>

## UBlueprintEditorSettings::GetEnumPermissions

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 360 · function

```
FPathPermissionList & UBlueprintEditorSettings::GetEnumPermissions()
```

Границы Ctags · строки 360–360

```
360 Возвращает EnumPermissions
```

<a id="sym-1012650"></a>

## UBlueprintEditorSettings::GetPinCategoryPermissions

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 363 · function

```
FNamePermissionList & UBlueprintEditorSettings::GetPinCategoryPermissions()
```

Границы Ctags · строки 363–363

```
363 Возвращает PinCategoryPermissions
```

<a id="sym-1012651"></a>

## UBlueprintEditorSettings::RegisterIsClassAllowedDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 370 · prototype

```
UE_API void UBlueprintEditorSettings::RegisterIsClassAllowedDelegate(const FName OwnerName,FOnIsClassAllowed Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009745)

Комментарий исходника

```
Delegates called to determine whether a class type is allowed
```

<a id="sym-1012652"></a>

## UBlueprintEditorSettings::UnregisterIsClassAllowedDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 371 · prototype

```
UE_API void UBlueprintEditorSettings::UnregisterIsClassAllowedDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009746)

<a id="sym-1012653"></a>

## UBlueprintEditorSettings::IsClassAllowed

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 372 · prototype

```
UE_API bool UBlueprintEditorSettings::IsClassAllowed(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009747)

<a id="sym-1012654"></a>

## UBlueprintEditorSettings::HasClassFiltering

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 373 · function

```
bool UBlueprintEditorSettings::HasClassFiltering() const
```

AST · строки 373–373

```
373 Возвращает IsClassAllowedDelegates.Num() > 0
```

<a id="sym-1012655"></a>

## UBlueprintEditorSettings::RegisterIsClassPathAllowedDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 375 · prototype

```
UE_API void UBlueprintEditorSettings::RegisterIsClassPathAllowedDelegate(const FName OwnerName,FOnIsClassPathAllowed Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009748)

<a id="sym-1012656"></a>

## UBlueprintEditorSettings::UnregisterIsClassPathAllowedDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 376 · prototype

```
UE_API void UBlueprintEditorSettings::UnregisterIsClassPathAllowedDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009749)

<a id="sym-1012657"></a>

## UBlueprintEditorSettings::IsClassPathAllowed

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 377 · prototype

```
UE_API bool UBlueprintEditorSettings::IsClassPathAllowed(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009750)

<a id="sym-1012658"></a>

## UBlueprintEditorSettings::HasClassPathFiltering

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 378 · function

```
bool UBlueprintEditorSettings::HasClassPathFiltering() const
```

AST · строки 378–378

```
378 Возвращает IsClassPathAllowedDelegates.Num() > 0
```

<a id="sym-1012659"></a>

## UBlueprintEditorSettings::RegisterIsClassAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 380 · prototype

```
UE_API void UBlueprintEditorSettings::RegisterIsClassAllowedOnPinDelegate(const FName OwnerName,FOnIsClassAllowed Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009751)

<a id="sym-1012660"></a>

## UBlueprintEditorSettings::UnregisterIsClassAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 381 · prototype

```
UE_API void UBlueprintEditorSettings::UnregisterIsClassAllowedOnPinDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009752)

<a id="sym-1012661"></a>

## UBlueprintEditorSettings::IsClassAllowedOnPin

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 382 · prototype

```
UE_API bool UBlueprintEditorSettings::IsClassAllowedOnPin(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009753)

<a id="sym-1012662"></a>

## UBlueprintEditorSettings::HasClassOnPinFiltering

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 383 · function

```
bool UBlueprintEditorSettings::HasClassOnPinFiltering() const
```

AST · строки 383–383

```
383 Возвращает IsClassAllowedOnPinDelegates.Num() > 0
```

<a id="sym-1012663"></a>

## UBlueprintEditorSettings::RegisterIsClassPathAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 385 · prototype

```
UE_API void UBlueprintEditorSettings::RegisterIsClassPathAllowedOnPinDelegate(const FName OwnerName,FOnIsClassPathAllowed Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009754)

<a id="sym-1012664"></a>

## UBlueprintEditorSettings::UnregisterIsClassPathAllowedOnPinDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 386 · prototype

```
UE_API void UBlueprintEditorSettings::UnregisterIsClassPathAllowedOnPinDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009755)

<a id="sym-1012665"></a>

## UBlueprintEditorSettings::IsClassPathAllowedOnPin

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 387 · prototype

```
UE_API bool UBlueprintEditorSettings::IsClassPathAllowedOnPin(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009756)

<a id="sym-1012666"></a>

## UBlueprintEditorSettings::HasClassPathOnPinFiltering

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 388 · function

```
bool UBlueprintEditorSettings::HasClassPathOnPinFiltering() const
```

AST · строки 388–388

```
388 Возвращает IsClassPathAllowedOnPinDelegates.Num() > 0
```

<a id="sym-1012667"></a>

## UBlueprintEditorSettings::RegisterIsFunctionAllowedForAssetDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 391 · prototype

```
UE_API void UBlueprintEditorSettings::RegisterIsFunctionAllowedForAssetDelegate(const FName OwnerName,FOnIsFunctionAllowedForAsset Delegate)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009757)

Комментарий исходника

```
Delegates called to determine whether a function is allowed for a given Blueprint asset
```

<a id="sym-1012668"></a>

## UBlueprintEditorSettings::UnregisterIsFunctionAllowedForAssetDelegate

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 392 · prototype

```
UE_API void UBlueprintEditorSettings::UnregisterIsFunctionAllowedForAssetDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009758)

<a id="sym-1012669"></a>

## UBlueprintEditorSettings::IsFunctionAllowed

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 394 · prototype

```
UE_API bool UBlueprintEditorSettings::IsFunctionAllowed(const UBlueprint * InBlueprint,const FName InFunctionName) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009759)

<a id="sym-1012670"></a>

## UBlueprintEditorSettings::IsFunctionAllowedForAsset

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 396 · prototype

```
UE_API bool UBlueprintEditorSettings::IsFunctionAllowedForAsset(const UBlueprint * InBlueprint,const FName InFunctionName) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009760)

<a id="sym-1012671"></a>

## UBlueprintEditorSettings::IsFunctionAllowedForPermissions

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 398 · prototype

```
UE_API bool UBlueprintEditorSettings::IsFunctionAllowedForPermissions(const UBlueprint * InBlueprint,const FName FunctionName,const FPathPermissionList & InFunctionPermissions)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009761)

<a id="sym-1012672"></a>

## UBlueprintEditorSettings::PostInitProperties

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 426 · prototype

```
UE_API void UBlueprintEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009743)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1012673"></a>

## UBlueprintEditorSettings::PostEditChangeProperty

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 427 · prototype

```
UE_API void UBlueprintEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009744)

<a id="sym-1012674"></a>

## UBlueprintEditorSettings::OnAssetRenamed

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 430 · prototype

```
UE_API void UBlueprintEditorSettings::OnAssetRenamed(FAssetData const & AssetInfo,const FString & InOldName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009741)

<a id="sym-1012675"></a>

## UBlueprintEditorSettings::OnAssetRemoved

Source/Editor/BlueprintGraph/Public/BlueprintEditorSettings.h, строка 432 · prototype

```
UE_API void UBlueprintEditorSettings::OnAssetRemoved(UObject * Object)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009742)

<a id="sym-1012676"></a>

## FBlueprintGraphModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/BlueprintGraph/Public/BlueprintGraphModule.h, строка 17 · prototype

```
FBlueprintGraphModule::DECLARE_DELEGATE_RetVal_TwoParams(bool,FActionMenuRejectionTest,FBlueprintActionFilter const &,FBlueprintActionInfo &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FActionMenuRejectionTest,FBlueprintActionFilter const &,FBlueprintActionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1012677"></a>

## FBlueprintGraphModule::GetExtendedActionMenuFilters

Source/Editor/BlueprintGraph/Public/BlueprintGraphModule.h, строка 29 · function

```
TArray<FActionMenuRejectionTest> & FBlueprintGraphModule::GetExtendedActionMenuFilters()
```

Границы Ctags · строки 29–29

```
29 Возвращает ExtendedMenuFilters
```

<a id="sym-1012678"></a>

## FBlueprintGraphModule::ShutdownModule

Source/Editor/BlueprintGraph/Public/BlueprintGraphModule.h, строка 31 · prototype

```
void FBlueprintGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009802)

<a id="sym-1012679"></a>

## FBlueprintGraphModule::RegisterGraphAction

Source/Editor/BlueprintGraph/Public/BlueprintGraphModule.h, строка 32 · prototype

```
void FBlueprintGraphModule::RegisterGraphAction(const UClass * AssetType,TUniquePtr<FAssetBlueprintGraphActions> Action)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009803)

<a id="sym-1012680"></a>

## FBlueprintGraphModule::UnregisterGraphAction

Source/Editor/BlueprintGraph/Public/BlueprintGraphModule.h, строка 33 · prototype

```
void FBlueprintGraphModule::UnregisterGraphAction(const UClass * AssetType)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009804)

<a id="sym-1012681"></a>

## FBlueprintGraphModule::GetAssetBlueprintGraphActions

Source/Editor/BlueprintGraph/Public/BlueprintGraphModule.h, строка 34 · prototype

```
const FAssetBlueprintGraphActions * FBlueprintGraphModule::GetAssetBlueprintGraphActions(const UClass * AssetType) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009805)

<a id="sym-1012682"></a>

## FBlueprintGraphPanelPinFactory::CreatePin

Source/Editor/BlueprintGraph/Public/BlueprintGraphPanelPinFactory.h, строка 15 · prototype

```
UE_API TSharedPtr<class SGraphPin> FBlueprintGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009806)

<a id="sym-1012683"></a>

## FBlueprintNodeSignature::FBlueprintNodeSignature

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 22 · function

```
FBlueprintNodeSignature::FBlueprintNodeSignature()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1012684"></a>

## FBlueprintNodeSignature::FBlueprintNodeSignature

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 23 · prototype

```
UE_API FBlueprintNodeSignature::FBlueprintNodeSignature(FString const & UserString)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009810)

<a id="sym-1012685"></a>

## FBlueprintNodeSignature::FBlueprintNodeSignature

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 24 · prototype

```
UE_API FBlueprintNodeSignature::FBlueprintNodeSignature(TSubclassOf<UEdGraphNode> NodeClass)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009811)

<a id="sym-1012686"></a>

## FBlueprintNodeSignature::SetNodeClass

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 32 · prototype

```
UE_API void FBlueprintNodeSignature::SetNodeClass(TSubclassOf<UEdGraphNode> NodeClass)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009812)

Комментарий исходника

```
@param  NodeClass	
@return
```

<a id="sym-1012687"></a>

## FBlueprintNodeSignature::AddSubObject

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 40 · prototype

```
UE_API void FBlueprintNodeSignature::AddSubObject(FFieldVariant SignatureObj)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009813)

Комментарий исходника

```
@param  SignatureObj	
@return
```

<a id="sym-1012688"></a>

## FBlueprintNodeSignature::AddKeyValue

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 48 · prototype

```
UE_API void FBlueprintNodeSignature::AddKeyValue(FString const & KeyValue)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009814)

Комментарий исходника

```
@param  Value	
@return
```

<a id="sym-1012689"></a>

## FBlueprintNodeSignature::AddNamedValue

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 57 · prototype

```
UE_API void FBlueprintNodeSignature::AddNamedValue(FName SignatureKey,FString const & Value)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009815)

Комментарий исходника

```
@param  SignatureKey	
@param  Value	
@return
```

<a id="sym-1012690"></a>

## FBlueprintNodeSignature::IsValid

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 64 · prototype

```
UE_API bool FBlueprintNodeSignature::IsValid() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009816)

Комментарий исходника

```
@return
```

<a id="sym-1012691"></a>

## FBlueprintNodeSignature::ToString

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 71 · prototype

```
UE_API FString const & FBlueprintNodeSignature::ToString() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009817)

Комментарий исходника

```
@return
```

<a id="sym-1012692"></a>

## FBlueprintNodeSignature::AsGuid

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 78 · prototype

```
UE_API FGuid const & FBlueprintNodeSignature::AsGuid() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009818)

Комментарий исходника

```
@return
```

<a id="sym-1012693"></a>

## FBlueprintNodeSignature::MarkDirty

Source/Editor/BlueprintGraph/Public/BlueprintNodeSignature.h, строка 86 · prototype

```
UE_API void FBlueprintNodeSignature::MarkDirty()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009819)

Комментарий исходника

```
@return
```

<a id="sym-1012694"></a>

## FBlueprintActionUiSpec::FBlueprintActionUiSpec

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 36 · function

```
FBlueprintActionUiSpec::FBlueprintActionUiSpec()
```

AST · строки 36–38

```
37 Инициализирует — : IconTint(FLinearColor::White)
38 Пустое тело функции.
```

<a id="sym-1012695"></a>

## FBlueprintActionUiSpec::FBlueprintActionUiSpec

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 40 · function

```
FBlueprintActionUiSpec::FBlueprintActionUiSpec(FBlueprintActionUiSpec && Other)
```

Передаёт управление Move с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Move(Other)
```

<a id="sym-1012696"></a>

## FBlueprintActionUiSpec::operator =

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 45 · function

```
FBlueprintActionUiSpec & FBlueprintActionUiSpec::operator =(FBlueprintActionUiSpec && Other)
```

Границы Ctags · строки 45–52

```
47 Если (this != &Other)
49   Вызывает Move(Other)
51 Возвращает *this
```

<a id="sym-1012697"></a>

## FBlueprintActionUiSpec::FBlueprintActionUiSpec

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 54 · function

```
FBlueprintActionUiSpec::FBlueprintActionUiSpec(const FBlueprintActionUiSpec & Other)
```

Передаёт управление Copy с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Copy(Other)
```

<a id="sym-1012698"></a>

## FBlueprintActionUiSpec::operator =

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 59 · function

```
FBlueprintActionUiSpec & FBlueprintActionUiSpec::operator =(const FBlueprintActionUiSpec & Other)
```

Границы Ctags · строки 59–66

```
61 Если (this != &Other)
63   Вызывает Copy(Other)
65 Возвращает *this
```

<a id="sym-1012699"></a>

## FBlueprintActionUiSpec::~FBlueprintActionUiSpec

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 68 · prototype

```
FBlueprintActionUiSpec::~FBlueprintActionUiSpec()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1012700"></a>

## FBlueprintActionUiSpec::Move

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 80 · function

```
void FBlueprintActionUiSpec::Move(FBlueprintActionUiSpec & Other)
```

AST · строки 80–90

```
82 Записывает в MenuName значение MoveTemp(Other.MenuName)
83 Записывает в Category значение MoveTemp(Other.Category)
84 Записывает в Tooltip значение MoveTemp(Other.Tooltip)
85 Записывает в Keywords значение MoveTemp(Other.Keywords)
86 Записывает в Icon значение MoveTemp(Other.Icon)
87 Записывает в IconTint значение MoveTemp(Other.IconTint)
88 Записывает в DocLink значение MoveTemp(Other.DocLink)
89 Записывает в DocExcerptTag значение MoveTemp(Other.DocExcerptTag)
```

<a id="sym-1012701"></a>

## FBlueprintActionUiSpec::Copy

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 92 · function

```
void FBlueprintActionUiSpec::Copy(const FBlueprintActionUiSpec & Other)
```

AST · строки 92–102

```
94 Записывает в MenuName значение Other.MenuName
95 Записывает в Category значение Other.Category
96 Записывает в Tooltip значение Other.Tooltip
97 Записывает в Keywords значение Other.Keywords
98 Записывает в Icon значение Other.Icon
99 Записывает в IconTint значение Other.IconTint
100 Записывает в DocLink значение Other.DocLink
101 Записывает в DocExcerptTag значение Other.DocExcerptTag
```

<a id="sym-1012702"></a>

## UBlueprintNodeSpawner::DECLARE_DELEGATE_TwoParams

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 119 · prototype

```
UBlueprintNodeSpawner::DECLARE_DELEGATE_TwoParams(FCustomizeNodeDelegate,UEdGraphNode *,bool)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomizeNodeDelegate,UEdGraphNode *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1012703"></a>

## UBlueprintNodeSpawner::DECLARE_DELEGATE_ThreeParams

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 120 · prototype

```
UBlueprintNodeSpawner::DECLARE_DELEGATE_ThreeParams(FUiSpecOverrideDelegate,FBlueprintActionContext const &,FBindingSet const &,FBlueprintActionUiSpec *)
```

Явное объявление · строки 120–120

```
Объявляет одноадресный делегат. Аргументы объявления — (FUiSpecOverrideDelegate,FBlueprintActionContext const &,FBindingSet const &,FBlueprintActionUiSpec *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1012704"></a>

## UBlueprintNodeSpawner::Create

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 133 · prototype

```
UE_API UBlueprintNodeSpawner * UBlueprintNodeSpawner::Create(TSubclassOf<UEdGraphNode> const NodeClass,UObject * Outer=nullptr,FCustomizeNodeDelegate PostSpawnDelegate=FCustomizeNodeDelegate ())
```

[Разбор связанной реализации](symbols-1010.md#sym-1009822)

Комментарий исходника

```
Creates a new UBlueprintNodeSpawner for the specified node class. Sets
the allocated spawner's NodeClass and CustomizeNodeDelegate fields from
the supplied parameters.

@param  NodeClass			The node type that you want the spawner to spawn.
@param  Outer				Optional outer for the new spawner (if left null, the transient package will be used).
@param  PostSpawnDelegate    A delegate to perform specialized node setup post-spawn.
@return A newly allocated instance of this class.
```

<a id="sym-1012705"></a>

## UBlueprintNodeSpawner::Create

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 144 · prototype

```
UBlueprintNodeSpawner * UBlueprintNodeSpawner::Create(UObject * Outer=nullptr,FCustomizeNodeDelegate PostSpawnDelegate=FCustomizeNodeDelegate ())
```

[Разбор связанной реализации](symbols-1013.md#sym-1012722)

Комментарий исходника

```
Templatized version of the above Create() method (where we specify the 
spawner's node class through the template argument).

@param  Outer				Optional outer for the new spawner (if left null, the transient package will be used).
@param  PostSpawnDelegate    A delegate to perform specialized node setup post-spawn.
@return A newly allocated instance of this class.
```

<a id="sym-1012706"></a>

## UBlueprintNodeSpawner::BeginDestroy

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 161 · prototype

```
UE_API void UBlueprintNodeSpawner::BeginDestroy()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009824)

Комментарий исходника

```
UObject interface
```

<a id="sym-1012707"></a>

## UBlueprintNodeSpawner::Prime

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 169 · prototype

```
UE_API void UBlueprintNodeSpawner::Prime()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009825)

Комментарий исходника

```
Not required, but intended to passively help speed up menu building 
operations. Will cache a node-template (via GetTemplateNode), along with  
any expensive text strings, to avoid constructing them all on demand.
```

<a id="sym-1012708"></a>

## UBlueprintNodeSpawner::PrimeDefaultUiSpec

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 178 · prototype

```
UE_API FBlueprintActionUiSpec const & UBlueprintNodeSpawner::PrimeDefaultUiSpec(UEdGraph * TargetGraph=nullptr) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009826)

Комментарий исходника

```
Takes the FBlueprintActionUiSpec that this was spawned with and attempts 
to fill in any missing fields (by polling a template node).

@param  TargetGraph	Optional context for helping spawn the template node. 
@return This spawner's default ui spec.
```

<a id="sym-1012709"></a>

## UBlueprintNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 188 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009827)

Комментарий исходника

```
We want to be able to compare spawners, and have a signature that is 
rebuildable on subsequent runs. So, what makes each spawner unique is the 
type of node that it spawns, and any fields the node would be initialized 
with; that is what this returns.

@return A set of object-paths/names that distinguish this spawner from others.
```

<a id="sym-1012710"></a>

## UBlueprintNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 198 · prototype

```
UE_API FBlueprintActionUiSpec UBlueprintNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009828)

Комментарий исходника

```
Takes the default FBlueprintActionUiSpec and modifies it dynamically to 
accommodate the current context.

@param  Context		Context that this spawner will be presented under.
@param  Bindings		Bindings that will be applied to the node post-spawn.
@return A ui spec, detailing how to present this action in the menu.
```

<a id="sym-1012711"></a>

## UBlueprintNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 215 · prototype

```
UE_API UEdGraphNode * UBlueprintNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009829)

Комментарий исходника

```
Takes care of spawning a node for the specified graph. Looks to see if 
the supplied graph is transient, and if so, spawns a NOT fully formed
node (intended for template use).

This function is intended to be overridden; sub-classes may return
a pre-existing node, instead of a newly allocated one (for cases where
only one instance of the node type can exist). Callers should check for 
this case upon use.

@param  ParentGraph	The graph you want the node spawned into.
@param  Bindings		
@param  Location     Where you want the new node positioned in the graph.
@return Null if it failed to spawn a node, otherwise a newly spawned node or possibly one that already existed.
```

<a id="sym-1012712"></a>

## UBlueprintNodeSpawner::GetCachedTemplateNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 223 · prototype

```
UE_API UEdGraphNode * UBlueprintNodeSpawner::GetCachedTemplateNode() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009830)

Комментарий исходника

```
Retrieves a cached template for the node that this is set to spawn. Will
NOT spawn one if it is not already cached.

@return The cached template-node (if one already exists for this spawner).
```

<a id="sym-1012713"></a>

## UBlueprintNodeSpawner::GetTemplateNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 235 · prototype

```
UE_API UEdGraphNode * UBlueprintNodeSpawner::GetTemplateNode(UEdGraph * TargetGraph=nullptr,FBindingSet const & Bindings=FBindingSet ()) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009831)

Комментарий исходника

```
Retrieves a cached template for the node that this is set to spawn. Will
instantiate a new template if one didn't previously exist. If the 
template-node is not compatible with any of our cached UEdGraph outers, 
then we use TargetGraph as a model to create one that will work.

@param  TargetGraph    Optional param that defines a compatible graph outer (used as an achetype if we don't have a compatible outer on hand).
@param  Bindings    	  Objects to bind to the template node
@return Should return a new/cached template-node (but could be null, or some pre-existing node... depends on the sub-class's Invoke() method).
```

<a id="sym-1012714"></a>

## UBlueprintNodeSpawner::ClearCachedTemplateNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 242 · prototype

```
UE_API void UBlueprintNodeSpawner::ClearCachedTemplateNode() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009832)

Комментарий исходника

```
Removes the spawner's cached template node (if it has one), meaning that
the next GetTemplateNode() call will spawn a new one (and that calls to 
GetCachedTemplateNode() will return null).
```

<a id="sym-1012715"></a>

## UBlueprintNodeSpawner::IsTemplateNodeFilteredOut

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 247 · prototype

```
UE_API bool UBlueprintNodeSpawner::IsTemplateNodeFilteredOut(FBlueprintActionFilter const & Filter) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009833)

Комментарий исходника

```
Determine if the node of this spawner's template's type should be filtered in the actions menu
```

<a id="sym-1012716"></a>

## UBlueprintNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 250 · function

```
bool UBlueprintNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–250

```
250 Возвращает false
```

<a id="sym-1012717"></a>

## UBlueprintNodeSpawner::CanBindMultipleObjects

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 251 · function

```
bool UBlueprintNodeSpawner::CanBindMultipleObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–251

```
251 Возвращает false
```

<a id="sym-1012718"></a>

## UBlueprintNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 253 · function

```
bool UBlueprintNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 253–253

```
253 Возвращает false
```

<a id="sym-1012719"></a>

## UBlueprintNodeSpawner::SpawnNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 268 · prototype

```
NodeType * UBlueprintNodeSpawner::SpawnNode(TSubclassOf<UEdGraphNode> NodeClass,UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location,FCustomizeNodeDelegate PostSpawnDelegate) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012723)

Комментарий исходника

```
Protected SpawnNode() that let's sub-classes specify their own post-spawn
delegate and node class.

@param  NodeClass			The type of node you want spawned.
@param  ParentGraph			The graph you want the node spawned into.
@param  Bindings				The bindings to apply to the node (post spawn).
@param  Location				Where you want the new node positioned in the graph.
@param  PostSpawnDelegate	A delegate to run after spawning the node, but prior to allocating the node's pins.
@return Null if it failed to spawn a node (if NodeClass is null), otherwise a newly spawned node.
```

<a id="sym-1012720"></a>

## UBlueprintNodeSpawner::SpawnNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 282 · prototype

```
NodeType * UBlueprintNodeSpawner::SpawnNode(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location,FCustomizeNodeDelegate PostSpawnDelegate) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012724)

Комментарий исходника

```
Simplified version of the other SpawnNode(), that just let's sub-classes 
specify their own post-spawn delegate (the node class is comes directly 
from the template parameter).

@param  ParentGraph			The graph you want the node spawned into.
@param  Bindings				The bindings to apply to the node (post spawn).
@param  Location				Where you want the new node positioned in the graph.
@param  PostSpawnDelegate	A delegate to run after spawning the node, but prior to allocating the node's pins.
@return Null if it failed to spawn a node (if NodeClass is null), otherwise a newly spawned node.
```

<a id="sym-1012721"></a>

## UBlueprintNodeSpawner::SpawnEdGraphNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 297 · prototype

```
UE_API UEdGraphNode * UBlueprintNodeSpawner::SpawnEdGraphNode(TSubclassOf<UEdGraphNode> NodeClass,UEdGraph * ParentGraph,const FBindingSet & Bindings,FVector2D Location,FCustomizeNodeDelegate PostSpawnDelegate) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009834)

Комментарий исходника

```
Does the actual node spawning. Creates a new node (of the specified type),
sets the node's position, calls PostSpawnDelegate on the new node, and
finally applies any bindings that were passed to it.

@param  NodeClass			The type of node you want spawned.
@param  ParentGraph			The graph you want the node spawned into.
@param  Bindings				The bindings to apply to the node (post spawn).
@param  Location				Where you want the new node positioned in the graph.
@param  PostSpawnDelegate	A delegate to run after spawning the node, but prior to allocating the node's pins.
@return Null if it failed to spawn a node (if NodeClass is null), otherwise a newly spawned node.
```

<a id="sym-1012722"></a>

## UBlueprintNodeSpawner::Create

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 306 · function

```
UBlueprintNodeSpawner * UBlueprintNodeSpawner::Create(UObject * Outer,FCustomizeNodeDelegate PostSpawnDelegate)
```

AST · строки 306–309

```
308 Возвращает Create(NodeType::StaticClass(), Outer, PostSpawnDelegate)
```

<a id="sym-1012723"></a>

## UBlueprintNodeSpawner::SpawnNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 313 · function

```
NodeType * UBlueprintNodeSpawner::SpawnNode(TSubclassOf<UEdGraphNode> InNodeClass,UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location,FCustomizeNodeDelegate PostSpawnDelegate) const
```

AST · строки 313–316

```
315 Возвращает CastChecked<NodeType>(SpawnEdGraphNode(InNodeClass, ParentGraph, Bindings, Location, PostSpawnDelegate))
```

<a id="sym-1012724"></a>

## UBlueprintNodeSpawner::SpawnNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeSpawner.h, строка 320 · function

```
NodeType * UBlueprintNodeSpawner::SpawnNode(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location,FCustomizeNodeDelegate PostSpawnDelegate) const
```

AST · строки 320–323

```
322 Возвращает SpawnNode<NodeType>(NodeType::StaticClass(), ParentGraph, Bindings, Location, PostSpawnDelegate)
```

<a id="sym-1012725"></a>

## FBlueprintNodeStatics::CreateSelfPin

Source/Editor/BlueprintGraph/Public/BlueprintNodeStatics.h, строка 19 · prototype

```
UE_API UEdGraphPin * FBlueprintNodeStatics::CreateSelfPin(UK2Node * Node,const UFunction * Function)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009845)

<a id="sym-1012726"></a>

## FBlueprintNodeStatics::CreateParameterPinsForFunction

Source/Editor/BlueprintGraph/Public/BlueprintNodeStatics.h, строка 21 · prototype

```
UE_API bool FBlueprintNodeStatics::CreateParameterPinsForFunction(UK2Node * Node,const UFunction * Function,TFunctionRef<void (UEdGraphPin *)> PostParameterPinCreatedCallback)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009846)

<a id="sym-1012727"></a>

## FBlueprintNodeTemplateCache::FBlueprintNodeTemplateCache

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 32 · prototype

```
UE_API FBlueprintNodeTemplateCache::FBlueprintNodeTemplateCache()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009864)

<a id="sym-1012728"></a>

## FBlueprintNodeTemplateCache::GetNodeTemplate

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 44 · prototype

```
UE_API UEdGraphNode * FBlueprintNodeTemplateCache::GetNodeTemplate(UBlueprintNodeSpawner const * NodeSpawner,UEdGraph * TargetGraph=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009865)

Комментарий исходника

```
Retrieves a cached template associated with the supplied spawner. Will
instantiate a new template if one didn't already exist. If the
template-node is not compatible with any cached UEdGraph outer, then
we use TargetGraph as a model to create one that will work.

@param  NodeSpawner	Acts as the key for the template lookup; takes care of spawning the template-node if one didn't already exist.
@param  TargetGraph	Optional param that defines a compatible graph outer (used as an achetype if we don't have a compatible outer on hand).
@return Should return a new/cached template-node (but could be null, or some pre-existing node... depends on the sub-class's Invoke() method).
```

<a id="sym-1012729"></a>

## FBlueprintNodeTemplateCache::GetNodeTemplate

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 54 · prototype

```
UE_API UEdGraphNode * FBlueprintNodeTemplateCache::GetNodeTemplate(UBlueprintNodeSpawner const * NodeSpawner,ENoInit) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009868)

Комментарий исходника

```
Retrieves a cached template associated with the supplied spawner. Does 
NOT attempt to allocate one if it doesn't exist.

@param  NodeSpawner	The spawner you want a template node for.
@param  ENoInit Signifies to use this function over the other (mutating) GetNodeTemplate().
@return Should return the cached template-node (if one exists, otherwise false).
```

<a id="sym-1012730"></a>

## FBlueprintNodeTemplateCache::ClearCachedTemplate

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 63 · prototype

```
UE_API void FBlueprintNodeTemplateCache::ClearCachedTemplate(UBlueprintNodeSpawner const * NodeSpawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009869)

Комментарий исходника

```
Wipes any nodes that were cached on behalf of the specified spawner 
(should be called when NodeSpawner is destroyed, in case 
GetNodeTemplate() was called for it).

@param  NodeSpawner	The spawner we want cached node-templates cleared for.
```

<a id="sym-1012731"></a>

## FBlueprintNodeTemplateCache::IsTemplateOuter

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 72 · prototype

```
UE_API bool FBlueprintNodeTemplateCache::IsTemplateOuter(UEdGraph * ParentGraph)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009872)

Комментарий исходника

```
Utility method to help external systems identify if a graph they have 
belongs here, to the FBlueprintNodeTemplateCache system.

@param  ParentGraph	The graph you want to check.
@return True if the graph was allocated by a FBlueprintNodeTemplateCache (to house template nodes).
```

<a id="sym-1012732"></a>

## FBlueprintNodeTemplateCache::GetEstimateCacheSize

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 80 · prototype

```
UE_API int64 FBlueprintNodeTemplateCache::GetEstimateCacheSize() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009870)

Комментарий исходника

```
Approximates the current memory footprint of the entire cache 
(instantiated UObject sizes + allocated container space).

@return The approximated total (in bytes) that this cache has allocated.
```

<a id="sym-1012733"></a>

## FBlueprintNodeTemplateCache::RecalculateCacheSize

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 90 · prototype

```
UE_API int64 FBlueprintNodeTemplateCache::RecalculateCacheSize()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009871)

Комментарий исходника

```
External systems can make changes that alter the memory footprint of the
cache (like calling AllocateDefaultPins), and since we don't recalculate
the cache's size every frame sometimes we need to update the internal 
estimate.

@return The new approximated total (in bytes) that this cache has allocated.
```

<a id="sym-1012734"></a>

## FBlueprintNodeTemplateCache::AddReferencedObjects

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 93 · prototype

```
UE_API void FBlueprintNodeTemplateCache::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009873)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1012735"></a>

## FBlueprintNodeTemplateCache::GetReferencerName

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 94 · prototype

```
UE_API FString FBlueprintNodeTemplateCache::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009874)

<a id="sym-1012736"></a>

## FBlueprintNodeTemplateCache::CacheBlueprintOuter

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 107 · prototype

```
UE_API bool FBlueprintNodeTemplateCache::CacheBlueprintOuter(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009875)

Комментарий исходника

```
Caches the supplied blueprint, so that it may be reused as an outer for
template nodes (certain nodes types assume they'll have a graph outer, 
with a blueprint outer beyond that, so we cannot just spawn nodes into 
the transient package).

@param  Blueprint	The blueprint you wish to store for reuse.
@return True if the blueprint was successfully cached (the cache could be full, and therefore this could fail).
```

<a id="sym-1012737"></a>

## FBlueprintNodeTemplateCache::CacheTemplateNode

Source/Editor/BlueprintGraph/Public/BlueprintNodeTemplateCache.h, строка 117 · prototype

```
UE_API bool FBlueprintNodeTemplateCache::CacheTemplateNode(UBlueprintNodeSpawner const * NodeSpawner,UEdGraphNode * NewNode)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009876)

Комментарий исходника

```
Attempts to cache the supplied node, and associates it with the specified 
spawner (so that we can remove it later if it is no longer needed).

@param  NodeSpawner	Acts as the key for the given template node.
@param  NewNode		The template node you want stored.
@return True if the node was successfully cached (the cache could be full, and therefore this could fail).
```

<a id="sym-1012738"></a>

## FKCHandler_CallFunction::FKCHandler_CallFunction

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 27 · function

```
FKCHandler_CallFunction::FKCHandler_CallFunction(FKismetCompilerContext & InCompilerContext)
```

AST · строки 27–30

```
28 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
29 Пустое тело функции.
```

<a id="sym-1012739"></a>

## FKCHandler_CallFunction::CreateFunctionCallStatement

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 36 · prototype

```
void FKCHandler_CallFunction::CreateFunctionCallStatement(FKismetFunctionContext & Context,UEdGraphNode * Node,UEdGraphPin * SelfPin)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009937)

Комментарий исходника

```
Searches for the function referenced by a graph node in the CallingContext class's list of functions,
validates that the wiring matches up correctly, and creates an execution statement.
```

<a id="sym-1012740"></a>

## FKCHandler_CallFunction::GetFunctionNameFromNode

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 40 · prototype

```
FName FKCHandler_CallFunction::GetFunctionNameFromNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009949)

Комментарий исходника

```
Get the name of the function to call from the node
```

<a id="sym-1012741"></a>

## FKCHandler_CallFunction::GetCallingContext

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 41 · prototype

```
UClass * FKCHandler_CallFunction::GetCallingContext(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009941)

<a id="sym-1012742"></a>

## FKCHandler_CallFunction::GetTrueCallingClass

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 42 · prototype

```
UClass * FKCHandler_CallFunction::GetTrueCallingClass(FKismetFunctionContext & Context,UEdGraphPin * SelfPin)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009942)

<a id="sym-1012743"></a>

## FKCHandler_CallFunction::RegisterNets

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 46 · prototype

```
void FKCHandler_CallFunction::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009943)

<a id="sym-1012744"></a>

## FKCHandler_CallFunction::RegisterNet

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 47 · prototype

```
void FKCHandler_CallFunction::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009944)

<a id="sym-1012745"></a>

## FKCHandler_CallFunction::FindFunction

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 48 · prototype

```
UFunction * FKCHandler_CallFunction::FindFunction(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009945)

<a id="sym-1012746"></a>

## FKCHandler_CallFunction::Transform

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 49 · prototype

```
void FKCHandler_CallFunction::Transform(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009946)

<a id="sym-1012747"></a>

## FKCHandler_CallFunction::Compile

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 50 · prototype

```
void FKCHandler_CallFunction::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009947)

<a id="sym-1012748"></a>

## FKCHandler_CallFunction::CheckIfFunctionIsCallable

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 51 · prototype

```
void FKCHandler_CallFunction::CheckIfFunctionIsCallable(UFunction * Function,FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009948)

<a id="sym-1012749"></a>

## FKCHandler_CallFunction::AdditionalCompiledStatementHandling

Source/Editor/BlueprintGraph/Public/CallFunctionHandler.h, строка 52 · function

```
void FKCHandler_CallFunction::AdditionalCompiledStatementHandling(FKismetFunctionContext & Context,UEdGraphNode * Node,FBlueprintCompiledStatement & Statement)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1012750"></a>

## FKCHandler_EventEntry::FKCHandler_EventEntry

Source/Editor/BlueprintGraph/Public/EventEntryHandler.h, строка 19 · function

```
FKCHandler_EventEntry::FKCHandler_EventEntry(FKismetCompilerContext & InCompilerContext)
```

AST · строки 19–22

```
20 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
21 Пустое тело функции.
```

<a id="sym-1012751"></a>

## FKCHandler_EventEntry::RegisterNet

Source/Editor/BlueprintGraph/Public/EventEntryHandler.h, строка 24 · prototype

```
void FKCHandler_EventEntry::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010268)

<a id="sym-1012752"></a>

## FKCHandler_EventEntry::Compile

Source/Editor/BlueprintGraph/Public/EventEntryHandler.h, строка 25 · prototype

```
void FKCHandler_EventEntry::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010269)

<a id="sym-1012753"></a>

## FKCHandler_MathExpression::GenerateFunctionRPN

Source/Editor/BlueprintGraph/Public/MathExpressionHandler.h, строка 20 · prototype

```
FBlueprintCompiledStatement * FKCHandler_MathExpression::GenerateFunctionRPN(UEdGraphNode * CurrentNode,FKismetFunctionContext & Context,UK2Node_MathExpression & MENode,FBPTerminal * ResultTerm,TMap<UEdGraphPin *,UEdGraphPin * > & InnerToOuterInput)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012518)

<a id="sym-1012754"></a>

## FKCHandler_MathExpression::FKCHandler_MathExpression

Source/Editor/BlueprintGraph/Public/MathExpressionHandler.h, строка 27 · function

```
FKCHandler_MathExpression::FKCHandler_MathExpression(FKismetCompilerContext & InCompilerContext)
```

AST · строки 27–29

```
28 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
29 Пустое тело функции.
```

<a id="sym-1012755"></a>

## FKCHandler_MathExpression::RegisterNets

Source/Editor/BlueprintGraph/Public/MathExpressionHandler.h, строка 31 · prototype

```
void FKCHandler_MathExpression::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012519)

<a id="sym-1012756"></a>

## FKCHandler_MathExpression::RegisterNet

Source/Editor/BlueprintGraph/Public/MathExpressionHandler.h, строка 32 · prototype

```
void FKCHandler_MathExpression::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012520)

<a id="sym-1012757"></a>

## FKCHandler_MathExpression::Compile

Source/Editor/BlueprintGraph/Public/MathExpressionHandler.h, строка 33 · prototype

```
void FKCHandler_MathExpression::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012521)

<a id="sym-1012758"></a>

## FKCHandler_MathExpression::CanBeCalledByMathExpression

Source/Editor/BlueprintGraph/Public/MathExpressionHandler.h, строка 35 · prototype

```
bool FKCHandler_MathExpression::CanBeCalledByMathExpression(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012517)

<a id="sym-1012759"></a>

## FKCHandler_VariableSet::FKCHandler_VariableSet

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 19 · function

```
FKCHandler_VariableSet::FKCHandler_VariableSet(FKismetCompilerContext & InCompilerContext)
```

AST · строки 19–22

```
20 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
21 Пустое тело функции.
```

<a id="sym-1012760"></a>

## FKCHandler_VariableSet::RegisterNet

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 24 · prototype

```
void FKCHandler_VariableSet::RegisterNet(FKismetFunctionContext & Context,UEdGraphPin * Net)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012550)

<a id="sym-1012761"></a>

## FKCHandler_VariableSet::RegisterNets

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 25 · prototype

```
void FKCHandler_VariableSet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012551)

<a id="sym-1012762"></a>

## FKCHandler_VariableSet::InnerAssignment

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 26 · prototype

```
void FKCHandler_VariableSet::InnerAssignment(FKismetFunctionContext & Context,UEdGraphNode * Node,UEdGraphPin * VariablePin,UEdGraphPin * ValuePin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012552)

<a id="sym-1012763"></a>

## FKCHandler_VariableSet::GenerateAssigments

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 27 · prototype

```
void FKCHandler_VariableSet::GenerateAssigments(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012553)

<a id="sym-1012764"></a>

## FKCHandler_VariableSet::Compile

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 28 · prototype

```
void FKCHandler_VariableSet::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012554)

<a id="sym-1012765"></a>

## FKCHandler_VariableSet::Transform

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 29 · prototype

```
void FKCHandler_VariableSet::Transform(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012555)

<a id="sym-1012766"></a>

## FKCHandler_VariableSet::UsesVariablePinAsKey

Source/Editor/BlueprintGraph/Public/VariableSetHandler.h, строка 35 · function

```
bool FKCHandler_VariableSet::UsesVariablePinAsKey() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1012767"></a>

## UActorActionUtility::GetSupportedClass

Source/Editor/Blutility/Classes/ActorActionUtility.h, строка 26 · prototype

```
UE_API UClass * UActorActionUtility::GetSupportedClass() const
```

Явное объявление · строки 26–26

```
26 Объявляет событие UActorActionUtility::GetSupportedClass для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012768"></a>

## UActorActionUtility::GetSupportedClasses

Source/Editor/Blutility/Classes/ActorActionUtility.h, строка 33 · function

```
const TArray<TSoftClassPtr<UObject>> & UActorActionUtility::GetSupportedClasses() const
```

Границы Ctags · строки 33–33

```
33 Возвращает SupportedClasses
```

<a id="sym-1012769"></a>

## UActorActionUtility::GetAssetRegistryTags

Source/Editor/Blutility/Classes/ActorActionUtility.h, строка 37 · prototype

```
UE_API void UActorActionUtility::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012868)

Комментарий исходника

```
Begin UObject
```

<a id="sym-1012770"></a>

## UAssetActionUtility::GetSupportedClass

Source/Editor/Blutility/Classes/AssetActionUtility.h, строка 71 · prototype

```
UE_API UClass * UAssetActionUtility::GetSupportedClass() const
```

Явное объявление · строки 71–71

```
71 Объявляет событие UAssetActionUtility::GetSupportedClass для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012771"></a>

## UAssetActionUtility::IsActionForBlueprints

Source/Editor/Blutility/Classes/AssetActionUtility.h, строка 79 · prototype

```
UE_API bool UAssetActionUtility::IsActionForBlueprints() const
```

Явное объявление · строки 79–79

```
79 Событие UAssetActionUtility::IsActionForBlueprints допускает переопределение в Blueprint. Нативная точка реализации — IsActionForBlueprints_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1013.md#sym-1012869)

<a id="sym-1012772"></a>

## UAssetActionUtility::GetSupportedClasses

Source/Editor/Blutility/Classes/AssetActionUtility.h, строка 86 · function

```
const TArray<TSoftClassPtr<UObject>> & UAssetActionUtility::GetSupportedClasses() const
```

Границы Ctags · строки 86–86

```
86 Возвращает SupportedClasses
```

<a id="sym-1012773"></a>

## UAssetActionUtility::GetAssetRegistryTags

Source/Editor/Blutility/Classes/AssetActionUtility.h, строка 90 · prototype

```
UE_API void UAssetActionUtility::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012870)

Комментарий исходника

```
Begin UObject
```

<a id="sym-1012774"></a>

## AEditorUtilityActor::Run

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 34 · prototype

```
UE_API void AEditorUtilityActor::Run()
```

Явное объявление · строки 34–34

```
34 Объявляет событие AEditorUtilityActor::Run для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012775"></a>

## AEditorUtilityActor::OnConstruction

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 36 · prototype

```
UE_API void AEditorUtilityActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012992)

<a id="sym-1012776"></a>

## AEditorUtilityActor::PostEditChangeProperty

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 38 · prototype

```
UE_API void AEditorUtilityActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012995)

<a id="sym-1012777"></a>

## AEditorUtilityActor::GetInputComponent

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 43 · function

```
UInputComponent * AEditorUtilityActor::GetInputComponent() const
```

Возвращает результат EditorOnlyInputComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает EditorOnlyInputComponent.Get()
```

<a id="sym-1012778"></a>

## AEditorUtilityActor::SetReceivesEditorInput

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 49 · prototype

```
UE_API void AEditorUtilityActor::SetReceivesEditorInput(bool bInValue)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012996)

<a id="sym-1012779"></a>

## AEditorUtilityActor::GetReceivesEditorInput

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 52 · function

```
bool AEditorUtilityActor::GetReceivesEditorInput() const
```

AST · строки 52–55

```
54 Возвращает bReceivesEditorInput
```

<a id="sym-1012780"></a>

## AEditorUtilityActor::CreateEditorInput

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 60 · prototype

```
UE_API void AEditorUtilityActor::CreateEditorInput()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012993)

Комментарий исходника

```
Creates the EditorOnlyInputComponent if it does not already exist and registers all subobject callbacks to it
```

<a id="sym-1012781"></a>

## AEditorUtilityActor::RemoveEditorInput

Source/Editor/Blutility/Classes/EditorUtilityActor.h, строка 63 · prototype

```
UE_API void AEditorUtilityActor::RemoveEditorInput()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012994)

Комментарий исходника

```
Removes the EditorOnlyInputComponent from this utility actor
```

<a id="sym-1012782"></a>

## UEditorUtilityBlueprint::SupportedByDefaultBlueprintFactory

Source/Editor/Blutility/Classes/EditorUtilityBlueprint.h, строка 25 · prototype

```
UE_API bool UEditorUtilityBlueprint::SupportedByDefaultBlueprintFactory() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013012)

Комментарий исходника

```
UBlueprint interface
```

<a id="sym-1012783"></a>

## UEditorUtilityBlueprint::AlwaysCompileOnLoad

Source/Editor/Blutility/Classes/EditorUtilityBlueprint.h, строка 26 · prototype

```
UE_API bool UEditorUtilityBlueprint::AlwaysCompileOnLoad() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013013)

<a id="sym-1012784"></a>

## UEditorUtilityBlueprintFactory::ConfigureProperties

Source/Editor/Blutility/Classes/EditorUtilityBlueprintFactory.h, строка 36 · prototype

```
UE_API bool UEditorUtilityBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013017)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1012785"></a>

## UEditorUtilityBlueprintFactory::FactoryCreateNew

Source/Editor/Blutility/Classes/EditorUtilityBlueprintFactory.h, строка 37 · prototype

```
UE_API UObject * UEditorUtilityBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013018)

<a id="sym-1012786"></a>

## UEditorUtilityBlueprintFactory::CanCreateNew

Source/Editor/Blutility/Classes/EditorUtilityBlueprintFactory.h, строка 38 · prototype

```
UE_API bool UEditorUtilityBlueprintFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013019)

<a id="sym-1012787"></a>

## UEditorUtilityBlueprintFactory::OnClassPicked

Source/Editor/Blutility/Classes/EditorUtilityBlueprintFactory.h, строка 42 · prototype

```
UE_API void UEditorUtilityBlueprintFactory::OnClassPicked(UClass * InChosenClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013020)

Комментарий исходника

```
Handler for when a class is picked in the class picker
```

<a id="sym-1012788"></a>

## UEditorUtilityObject::Run

Source/Editor/Blutility/Classes/EditorUtilityObject.h, строка 26 · prototype

```
UE_API void UEditorUtilityObject::Run()
```

Явное объявление · строки 26–26

```
26 Объявляет событие UEditorUtilityObject::Run для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012789"></a>

## UEditorUtilityObject::PostLoad

Source/Editor/Blutility/Classes/EditorUtilityObject.h, строка 29 · prototype

```
UE_API void UEditorUtilityObject::PostLoad()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013070)

Комментарий исходника

```
we use this to call tool started delegate
```

<a id="sym-1012790"></a>

## UEditorUtilityObject::ShouldAddCDOTagsToBlueprintClass

Source/Editor/Blutility/Classes/EditorUtilityObject.h, строка 32 · function

```
bool UEditorUtilityObject::ShouldAddCDOTagsToBlueprintClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1012791"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 25 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnEditorUtilityTaskDynamicDelegate,UEditorUtilityTask *,Task)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorUtilityTaskDynamicDelegate,UEditorUtilityTask *,Task). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1012792"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorUtilityTaskDelegate,UEditorUtilityTask *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorUtilityTaskDelegate,UEditorUtilityTask *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1012793"></a>

## UEditorUtilityTask::UEditorUtilityTask

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 40 · prototype

```
UE_API UEditorUtilityTask::UEditorUtilityTask()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013120)

<a id="sym-1012794"></a>

## UEditorUtilityTask::Run

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 43 · prototype

```
UE_API void UEditorUtilityTask::Run()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013121)

<a id="sym-1012795"></a>

## UEditorUtilityTask::ShouldAddCDOTagsToBlueprintClass

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 46 · function

```
bool UEditorUtilityTask::ShouldAddCDOTagsToBlueprintClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-1012796"></a>

## UEditorUtilityTask::GetWorld

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 52 · prototype

```
UE_API UWorld * UEditorUtilityTask::GetWorld() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013122)

<a id="sym-1012797"></a>

## UEditorUtilityTask::FinishExecutingTask

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 56 · prototype

```
UE_API void UEditorUtilityTask::FinishExecutingTask(const bool bSuccess=true)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013124)

<a id="sym-1012798"></a>

## UEditorUtilityTask::SetTaskNotificationText

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 59 · prototype

```
UE_API void UEditorUtilityTask::SetTaskNotificationText(const FText & Text)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013129)

<a id="sym-1012799"></a>

## UEditorUtilityTask::RequestCancel

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 62 · prototype

```
UE_API void UEditorUtilityTask::RequestCancel()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013127)

Комментарий исходника

```
Calls CancelRequested() and ReceiveCancelRequested()
```

<a id="sym-1012800"></a>

## UEditorUtilityTask::WasCancelRequested

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 65 · prototype

```
UE_API bool UEditorUtilityTask::WasCancelRequested() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013128)

<a id="sym-1012801"></a>

## UEditorUtilityTask::BeginExecution

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 68 · function

```
void UEditorUtilityTask::BeginExecution()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1012802"></a>

## UEditorUtilityTask::CancelRequested

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 69 · function

```
void UEditorUtilityTask::CancelRequested()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1012803"></a>

## UEditorUtilityTask::GetTaskTitle

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 70 · prototype

```
UE_API FText UEditorUtilityTask::GetTaskTitle() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013125)

<a id="sym-1012804"></a>

## UEditorUtilityTask::ReceiveBeginExecution

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 73 · prototype

```
UE_API void UEditorUtilityTask::ReceiveBeginExecution()
```

Явное объявление · строки 73–73

```
73 Объявляет событие UEditorUtilityTask::ReceiveBeginExecution для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012805"></a>

## UEditorUtilityTask::ReceiveCancelRequested

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 76 · prototype

```
UE_API void UEditorUtilityTask::ReceiveCancelRequested()
```

Явное объявление · строки 76–76

```
76 Объявляет событие UEditorUtilityTask::ReceiveCancelRequested для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012806"></a>

## UEditorUtilityTask::GetTaskTitleOverride

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 79 · prototype

```
UE_API FText UEditorUtilityTask::GetTaskTitleOverride() const
```

Явное объявление · строки 79–79

```
79 Объявляет событие UEditorUtilityTask::GetTaskTitleOverride для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012807"></a>

## UEditorUtilityTask::CreateNotification

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 83 · prototype

```
UE_API void UEditorUtilityTask::CreateNotification()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013126)

Комментарий исходника

```
Calls GetTaskTitle() and GetTaskTitleOverride()
```

<a id="sym-1012808"></a>

## UEditorUtilityTask::StartExecutingTask

Source/Editor/Blutility/Classes/EditorUtilityTask.h, строка 86 · prototype

```
UE_API void UEditorUtilityTask::StartExecutingTask()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013123)

Комментарий исходника

```
Calls BeginExecution() and ReceiveBeginExecution()
```

<a id="sym-1012809"></a>

## UEditorUtilityToolMenuEntry::ShouldAddCDOTagsToBlueprintClass

Source/Editor/Blutility/Classes/EditorUtilityToolMenu.h, строка 19 · function

```
bool UEditorUtilityToolMenuEntry::ShouldAddCDOTagsToBlueprintClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1012810"></a>

## UEditorUtilityToolMenuSection::ShouldAddCDOTagsToBlueprintClass

Source/Editor/Blutility/Classes/EditorUtilityToolMenu.h, строка 37 · function

```
bool UEditorUtilityToolMenuSection::ShouldAddCDOTagsToBlueprintClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1012811"></a>

## UEditorUtilityWidget::Run

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 34 · prototype

```
UE_API void UEditorUtilityWidget::Run()
```

Явное объявление · строки 34–34

```
34 Объявляет событие UEditorUtilityWidget::Run для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012812"></a>

## UEditorUtilityWidget::ShouldAddCDOTagsToBlueprintClass

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 37 · function

```
bool UEditorUtilityWidget::ShouldAddCDOTagsToBlueprintClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1012813"></a>

## UEditorUtilityWidget::FindChildWidgetByName

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 44 · prototype

```
UE_API UWidget * UEditorUtilityWidget::FindChildWidgetByName(FName WidgetName) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013130)

<a id="sym-1012814"></a>

## UEditorUtilityWidget::ExecuteDefaultAction

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 47 · prototype

```
UE_API void UEditorUtilityWidget::ExecuteDefaultAction()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013131)

Комментарий исходника

```
Run the default action
```

<a id="sym-1012815"></a>

## UEditorUtilityWidget::ShouldAlwaysReregisterWithWindowsMenu

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 49 · function

```
bool UEditorUtilityWidget::ShouldAlwaysReregisterWithWindowsMenu() const
```

AST · строки 49–52

```
51 Возвращает bAlwaysReregisterWithWindowsMenu
```

<a id="sym-1012816"></a>

## UEditorUtilityWidget::ShouldAutoRunDefaultAction

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 54 · function

```
bool UEditorUtilityWidget::ShouldAutoRunDefaultAction() const
```

AST · строки 54–57

```
56 Возвращает bAutoRunDefaultAction
```

<a id="sym-1012817"></a>

## UEditorUtilityWidget::GetTabDisplayName

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 60 · function

```
FText UEditorUtilityWidget::GetTabDisplayName() const
```

AST · строки 60–63

```
62 Возвращает TabDisplayName
```

<a id="sym-1012818"></a>

## UEditorUtilityWidget::IsEditorUtility

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 65 · function

```
bool UEditorUtilityWidget::IsEditorUtility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-1012819"></a>

## UEditorUtilityWidget::NativeOnInitialized

Source/Editor/Blutility/Classes/EditorUtilityWidget.h, строка 70 · prototype

```
UE_API void UEditorUtilityWidget::NativeOnInitialized()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013132)

Комментарий исходника

```
Used to send event OnEditorToolStarted event on initialize
```

<a id="sym-1012820"></a>

## UEditorUtilityWidgetBlueprint::BeginDestroy

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 44 · prototype

```
UE_API void UEditorUtilityWidgetBlueprint::BeginDestroy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013133)

<a id="sym-1012821"></a>

## UEditorUtilityWidgetBlueprint::SpawnEditorUITab

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 46 · prototype

```
UE_API TSharedRef<SDockTab> UEditorUtilityWidgetBlueprint::SpawnEditorUITab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013134)

<a id="sym-1012822"></a>

## UEditorUtilityWidgetBlueprint::CreateUtilityWidget

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 49 · prototype

```
UE_API TSharedRef<SWidget> UEditorUtilityWidgetBlueprint::CreateUtilityWidget()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013135)

Комментарий исходника

```
Creates the slate widget from the UMG widget
```

<a id="sym-1012823"></a>

## UEditorUtilityWidgetBlueprint::RegenerateCreatedTab

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 52 · prototype

```
UE_API void UEditorUtilityWidgetBlueprint::RegenerateCreatedTab(UBlueprint * RecompiledBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013137)

Комментарий исходника

```
Recreate the tab's content on recompile
```

<a id="sym-1012824"></a>

## UEditorUtilityWidgetBlueprint::UpdateRespawnListIfNeeded

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 54 · prototype

```
UE_API void UEditorUtilityWidgetBlueprint::UpdateRespawnListIfNeeded(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013143)

<a id="sym-1012825"></a>

## UEditorUtilityWidgetBlueprint::GetReparentingRules

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 57 · prototype

```
UE_API void UEditorUtilityWidgetBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013144)

Комментарий исходника

```
UBlueprint interface
```

<a id="sym-1012826"></a>

## UEditorUtilityWidgetBlueprint::AllowEditorWidget

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 59 · function

```
bool UEditorUtilityWidgetBlueprint::AllowEditorWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1012827"></a>

## UEditorUtilityWidgetBlueprint::GetCreatedWidget

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 61 · function

```
UEditorUtilityWidget * UEditorUtilityWidgetBlueprint::GetCreatedWidget() const
```

AST · строки 61–64

```
63 Возвращает CreatedUMGWidget
```

<a id="sym-1012828"></a>

## UEditorUtilityWidgetBlueprint::SetRegistrationName

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 66 · function

```
void UEditorUtilityWidgetBlueprint::SetRegistrationName(FName InRegistrationName)
```

Выполняет присваивание RegistrationName из InRegistrationName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в RegistrationName значение InRegistrationName
```

<a id="sym-1012829"></a>

## UEditorUtilityWidgetBlueprint::GetRegistrationName

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 71 · function

```
FName UEditorUtilityWidgetBlueprint::GetRegistrationName() const
```

AST · строки 71–74

```
73 Возвращает RegistrationName
```

<a id="sym-1012830"></a>

## UEditorUtilityWidgetBlueprint::GetTabDisplayName

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 77 · prototype

```
UE_API FText UEditorUtilityWidgetBlueprint::GetTabDisplayName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013138)

Комментарий исходника

```
Returns the default desired tab display name that was specified for this widget
```

<a id="sym-1012831"></a>

## UEditorUtilityWidgetBlueprint::ShouldSpawnAsNomadTab

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 79 · function

```
bool UEditorUtilityWidgetBlueprint::ShouldSpawnAsNomadTab() const
```

AST · строки 79–82

```
81 Возвращает bSpawnAsNomadTab
```

<a id="sym-1012832"></a>

## UEditorUtilityWidgetBlueprint::GetRelevantSettings

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 84 · prototype

```
UE_API UWidgetEditingProjectSettings * UEditorUtilityWidgetBlueprint::GetRelevantSettings()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013139)

<a id="sym-1012833"></a>

## UEditorUtilityWidgetBlueprint::GetRelevantSettings

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 85 · prototype

```
UE_API const UWidgetEditingProjectSettings * UEditorUtilityWidgetBlueprint::GetRelevantSettings() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013140)

<a id="sym-1012834"></a>

## UEditorUtilityWidgetBlueprint::MarkTransientRecursive

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 88 · prototype

```
UE_API void UEditorUtilityWidgetBlueprint::MarkTransientRecursive(UEditorUtilityWidget * UtilityWidget)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013142)

<a id="sym-1012835"></a>

## UEditorUtilityWidgetBlueprint::IsWidgetEnabled

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 91 · prototype

```
UE_API bool UEditorUtilityWidgetBlueprint::IsWidgetEnabled() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013136)

<a id="sym-1012836"></a>

## UEditorUtilityWidgetBlueprint::ChangeTabWorld

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprint.h, строка 93 · prototype

```
UE_API void UEditorUtilityWidgetBlueprint::ChangeTabWorld(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013141)

<a id="sym-1012837"></a>

## UEditorUtilityWidgetBlueprintFactory::ConfigureProperties

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprintFactory.h, строка 39 · prototype

```
bool UEditorUtilityWidgetBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013148)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1012838"></a>

## UEditorUtilityWidgetBlueprintFactory::ShouldShowInNewMenu

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprintFactory.h, строка 40 · function

```
bool UEditorUtilityWidgetBlueprintFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1012839"></a>

## UEditorUtilityWidgetBlueprintFactory::FactoryCreateNew

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprintFactory.h, строка 41 · prototype

```
UObject * UEditorUtilityWidgetBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013149)

<a id="sym-1012840"></a>

## UEditorUtilityWidgetBlueprintFactory::CanCreateNew

Source/Editor/Blutility/Classes/EditorUtilityWidgetBlueprintFactory.h, строка 42 · prototype

```
bool UEditorUtilityWidgetBlueprintFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013150)

<a id="sym-1012841"></a>

## UEditorUtilityComboBoxKey::UEditorUtilityComboBoxKey

Source/Editor/Blutility/Classes/EditorUtilityWidgetComponents.h, строка 61 · prototype

```
UE_API UEditorUtilityComboBoxKey::UEditorUtilityComboBoxKey()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013154)

<a id="sym-1012842"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 28 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FForEachActorIteratorSignature,class AActor *,Actor,int32,Index)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FForEachActorIteratorSignature,class AActor *,Actor,int32,Index). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1012843"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 29 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FForEachAssetIteratorSignature,class UObject *,Asset,int32,Index)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FForEachAssetIteratorSignature,class UObject *,Asset,int32,Index). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1012844"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetWorld

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 44 · prototype

```
UE_API UWorld * UDEPRECATED_GlobalEditorUtilityBase::GetWorld() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013184)

Комментарий исходника

```
UObject interface
```

<a id="sym-1012845"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetSelectionSet

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 47 · prototype

```
UE_API TArray<AActor * > UDEPRECATED_GlobalEditorUtilityBase::GetSelectionSet()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013185)

<a id="sym-1012846"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetActorReference

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 55 · prototype

```
UE_API AActor * UDEPRECATED_GlobalEditorUtilityBase::GetActorReference(FString PathToActor)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013197)

Комментарий исходника

```
Attempts to find the actor specified by PathToActor in the current editor world
@param	PathToActor	The path to the actor (e.g. PersistentLevel.PlayerStart)
@return	A reference to the actor, or none if it wasn't found
```

<a id="sym-1012847"></a>

## UDEPRECATED_GlobalEditorUtilityBase::OnDefaultActionClicked

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 65 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::OnDefaultActionClicked()
```

Явное объявление · строки 65–65

```
65 Объявляет событие UDEPRECATED_GlobalEditorUtilityBase::OnDefaultActionClicked для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1012848"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedActor

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 71 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedActor()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013187)

Комментарий исходника

```
Calls OnEachSelectedActor for each selected actor
```

<a id="sym-1012849"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedAsset

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 81 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedAsset()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013188)

Комментарий исходника

```
Calls OnEachSelectedAsset for each selected asset
```

<a id="sym-1012850"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetSelectedAssets

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 89 · prototype

```
UE_API TArray<UObject * > UDEPRECATED_GlobalEditorUtilityBase::GetSelectedAssets()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013189)

Комментарий исходника

```
Gets the set of currently selected assets
```

<a id="sym-1012851"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetEditorUserSettings

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 94 · prototype

```
UE_API UEditorPerProjectUserSettings * UDEPRECATED_GlobalEditorUtilityBase::GetEditorUserSettings()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013190)

<a id="sym-1012852"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ClearActorSelectionSet

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 98 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::ClearActorSelectionSet()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013191)

Комментарий исходника

```
Remove all actors from the selection set
```

<a id="sym-1012853"></a>

## UDEPRECATED_GlobalEditorUtilityBase::SelectNothing

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 102 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::SelectNothing()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013192)

Комментарий исходника

```
Selects nothing in the editor (another way to clear the selection)
```

<a id="sym-1012854"></a>

## UDEPRECATED_GlobalEditorUtilityBase::SetActorSelectionState

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 106 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013193)

Комментарий исходника

```
Set the selection state for the selected actor
```

<a id="sym-1012855"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetSelectionBounds

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 109 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::GetSelectionBounds(FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013186)

<a id="sym-1012856"></a>

## UDEPRECATED_GlobalEditorUtilityBase::RenameAsset

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 113 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::RenameAsset(UObject * Asset,const FString & NewName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013196)

Комментарий исходника

```
Renames an asset (cannot move folders)
```

<a id="sym-1012857"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ExecuteDefaultAction

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 118 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::ExecuteDefaultAction()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013195)

Комментарий исходника

```
Run the default action
```

<a id="sym-1012858"></a>

## UDEPRECATED_GlobalEditorUtilityBase::PostExecutionCleanup

Source/Editor/Blutility/Classes/GlobalEditorUtilityBase.h, строка 121 · prototype

```
UE_API void UDEPRECATED_GlobalEditorUtilityBase::PostExecutionCleanup()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013194)

Комментарий исходника

```
Handles notifying the editor if the recent command mucked with the selection set
```

<a id="sym-1012859"></a>

## ADEPRECATED_PlacedEditorUtilityBase::TickActor

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 35 · prototype

```
UE_API void ADEPRECATED_PlacedEditorUtilityBase::TickActor(float DeltaSeconds,ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013199)

Комментарий исходника

```
AActor interface
```

<a id="sym-1012860"></a>

## ADEPRECATED_PlacedEditorUtilityBase::ShouldTickIfViewportsOnly

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 36 · function

```
bool ADEPRECATED_PlacedEditorUtilityBase::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1012861"></a>

## ADEPRECATED_PlacedEditorUtilityBase::GetSelectionSet

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 43 · prototype

```
UE_API TArray<AActor * > ADEPRECATED_PlacedEditorUtilityBase::GetSelectionSet()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013200)

Комментарий исходника

```
Returns the current selection set in the editor.  Note that for non-editor builds, this will return an empty array
```

<a id="sym-1012862"></a>

## ADEPRECATED_PlacedEditorUtilityBase::GetLevelViewportCameraInfo

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 53 · prototype

```
UE_API bool ADEPRECATED_PlacedEditorUtilityBase::GetLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013201)

Комментарий исходника

```
Gets information about the camera position for the primary level editor viewport.  In non-editor builds, these will be zeroed

@param	CameraLocation	(out) Current location of the level editing viewport camera, or zero if none found
@param	CameraRotation	(out) Current rotation of the level editing viewport camera, or zero if none found
@return	Whether or not we were able to get a camera for a level editing viewport
```

<a id="sym-1012863"></a>

## ADEPRECATED_PlacedEditorUtilityBase::SetLevelViewportCameraInfo

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 62 · prototype

```
UE_API void ADEPRECATED_PlacedEditorUtilityBase::SetLevelViewportCameraInfo(FVector CameraLocation,FRotator CameraRotation)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013202)

Комментарий исходника

```
Sets information about the camera position for the primary level editor viewport.

@param	CameraLocation	Location the camera will be moved to.
@param	CameraRotation	Rotation the camera will be set to.
```

<a id="sym-1012864"></a>

## ADEPRECATED_PlacedEditorUtilityBase::ClearActorSelectionSet

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 66 · prototype

```
UE_API void ADEPRECATED_PlacedEditorUtilityBase::ClearActorSelectionSet()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013203)

Комментарий исходника

```
Remove all actors from the selection set
```

<a id="sym-1012865"></a>

## ADEPRECATED_PlacedEditorUtilityBase::SelectNothing

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 70 · prototype

```
UE_API void ADEPRECATED_PlacedEditorUtilityBase::SelectNothing()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013204)

Комментарий исходника

```
Selects nothing in the editor (another way to clear the selection)
```

<a id="sym-1012866"></a>

## ADEPRECATED_PlacedEditorUtilityBase::SetActorSelectionState

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 74 · prototype

```
UE_API void ADEPRECATED_PlacedEditorUtilityBase::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013205)

Комментарий исходника

```
Set the selection state for the selected actor
```

<a id="sym-1012867"></a>

## ADEPRECATED_PlacedEditorUtilityBase::GetActorReference

Source/Editor/Blutility/Classes/PlacedEditorUtilityBase.h, строка 82 · prototype

```
UE_API AActor * ADEPRECATED_PlacedEditorUtilityBase::GetActorReference(FString PathToActor)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013206)

Комментарий исходника

```
Attempts to find the actor specified by PathToActor in the current editor world
@param	PathToActor	The path to the actor (e.g. PersistentLevel.PlayerStart)
@return	A reference to the actor, or none if it wasn't found
```

<a id="sym-1012868"></a>

## UActorActionUtility::GetAssetRegistryTags

Source/Editor/Blutility/Private/ActorActionUtility.cpp, строка 13 · function

```
void UActorActionUtility::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 13–27

```
15 Вызывает Super::GetAssetRegistryTags(Context)
17 Объявляет — const bool IsUpToDate = !GetClass()->IsFunctionImplementedInScript("GetSupportedClass");
20 Если (IsUpToDate)
22   Вызывает FAssetActionUtilityPrototype::AddTagsFor_Version(Context)
25 Вызывает FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses(SupportedClasses, Context)
26 Вызывает FAssetActionUtilityPrototype::AddTagsFor_CallableFunctions(this, Context)
```

<a id="sym-1012869"></a>

## UAssetActionUtility::IsActionForBlueprints_Implementation

Source/Editor/Blutility/Private/AssetActionUtility.cpp, строка 18 · function

```
bool UAssetActionUtility::IsActionForBlueprints_Implementation() const
```

AST · строки 18–21

```
20 Возвращает bIsActionForBlueprints
```

<a id="sym-1012870"></a>

## UAssetActionUtility::GetAssetRegistryTags

Source/Editor/Blutility/Private/AssetActionUtility.cpp, строка 23 · function

```
void UAssetActionUtility::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 23–42

```
25 Вызывает Super::GetAssetRegistryTags(Context)
27 Объявляет — const bool IsUpToDate = !GetClass()->IsFunctionImplementedInScript("GetSupportedClass");
30 Если (IsUpToDate)
32   Вызывает FAssetActionUtilityPrototype::AddTagsFor_Version(Context)
35 Вызывает FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses(SupportedClasses, Context)
36 Вызывает FAssetActionUtilityPrototype::AddTagsFor_SupportedConditions(SupportedConditions, Context)
37 Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
39   Вызывает FAssetActionUtilityPrototype::AddTagsFor_IsActionForBlueprints(IsActionForBlueprints(), Context)
41 Вызывает FAssetActionUtilityPrototype::AddTagsFor_CallableFunctions(this, Context)
```

<a id="sym-1012871"></a>

## UAsyncCaptureScene::UAsyncCaptureScene

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 34 · function

```
UAsyncCaptureScene::UAsyncCaptureScene()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1012872"></a>

## UAsyncCaptureScene::CaptureSceneAsync

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 38 · function

```
UAsyncCaptureScene * UAsyncCaptureScene::CaptureSceneAsync(UCameraComponent * ViewCamera,TSubclassOf<ASceneCapture2D> SceneCaptureClass,int ResX,int ResY)
```

AST · строки 38–44

```
40 Объявляет — UAsyncCaptureScene* AsyncTask = NewObject<UAsyncCaptureScene>();
41 Вызывает AsyncTask->Start(ViewCamera, SceneCaptureClass, ResX, ResY, 0)
43 Возвращает AsyncTask
```

<a id="sym-1012873"></a>

## UAsyncCaptureScene::CaptureSceneWithWarmupAsync

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 46 · function

```
UAsyncCaptureScene * UAsyncCaptureScene::CaptureSceneWithWarmupAsync(UCameraComponent * ViewCamera,TSubclassOf<ASceneCapture2D> SceneCaptureClass,int ResX,int ResY,int WarmUpFrames)
```

AST · строки 46–52

```
48 Объявляет — UAsyncCaptureScene* AsyncTask = NewObject<UAsyncCaptureScene>();
49 Вызывает AsyncTask->Start(ViewCamera, SceneCaptureClass, ResX, ResY, WarmUpFrames)
51 Возвращает AsyncTask
```

<a id="sym-1012874"></a>

## UAsyncCaptureScene::Start

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 54 · function

```
void UAsyncCaptureScene::Start(UCameraComponent * ViewCamera,TSubclassOf<ASceneCapture2D> SceneCaptureClass,int ResX,int ResY,int InWarmUpFrames)
```

AST · строки 54–85

```
56 Объявляет — const FVector CaptureLocation = ViewCamera->GetComponentLocation();
57 Объявляет — const FRotator CaptureRotation = ViewCamera->GetComponentRotation();
59 Объявляет — UWorld* World = ViewCamera->GetWorld();
60 Записывает в SceneCapture значение World->SpawnActor<ASceneCapture2D>(SceneCaptureClass, CaptureLocation, CaptureRotation)
61 Если (SceneCapture)
63   Объявляет — USceneCaptureComponent2D* CaptureComponent = SceneCapture->GetCaptureComponent2D();
65   Если (CaptureComponent->TextureTarget == nullptr)
67     Записывает в SceneCaptureRT значение NewObject<UTextureRenderTarget2D>(this, TEXT("AsyncCaptureScene_RT"), RF_Transient)
68     Записывает в SceneCaptureRT->RenderTargetFormat значение RTF_RGBA8_SRGB
69     Вызывает SceneCaptureRT->InitAutoFormat(ResX, ResY)
70     Вызывает SceneCaptureRT->UpdateResourceImmediate(true)
72     Записывает в CaptureComponent->TextureTarget значение SceneCaptureRT
74   Иначе
76     Записывает в SceneCaptureRT значение CaptureComponent->TextureTarget
79   Объявляет — FMinimalViewInfo CaptureView;
80   Вызывает ViewCamera->GetCameraView(0, CaptureView)
81   Вызывает CaptureComponent->SetCameraView(CaptureView)
84 Записывает в WarmUpFrames значение FMath::Max(InWarmUpFrames, 1)
```

<a id="sym-1012875"></a>

## UAsyncCaptureScene::Activate

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 87 · function

```
void UAsyncCaptureScene::Activate()
```

AST · строки 87–107

```
89 Если (!SceneCapture)
91   Вызывает NotifyComplete(nullptr)
94 Вызывает FinishLoadingBeforeScreenshot()
96 Объявляет — USceneCaptureComponent2D* CaptureComponent = SceneCapture->GetCaptureComponent2D();
97 Вызывает CaptureComponent->CaptureScene()
99 Вызывает FinishLoadingBeforeScreenshot()
101 Цикл — for (int32 FrameCount = 0; FrameCount < WarmUpFrames; ++FrameCount)
103   Вызывает CaptureComponent->CaptureScene()
106 Вызывает NotifyComplete(SceneCaptureRT)
```

<a id="sym-1012876"></a>

## UAsyncCaptureScene::NotifyComplete

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 109 · function

```
void UAsyncCaptureScene::NotifyComplete(UTextureRenderTarget2D * InTexture)
```

AST · строки 109–118

```
111 Вызывает Complete.Broadcast(InTexture)
112 Вызывает SetReadyToDestroy()
114 Если (SceneCapture)
116   Вызывает SceneCapture->Destroy()
```

<a id="sym-1012877"></a>

## UAsyncCaptureScene::FinishLoadingBeforeScreenshot

Source/Editor/Blutility/Private/AsyncCaptureScene.cpp, строка 120 · function

```
void UAsyncCaptureScene::FinishLoadingBeforeScreenshot()
```

AST · строки 120–148

```
122 Вызывает FlushAsyncLoading()
124 Объявляет — UWorld* CurrentWorld{ nullptr };
126 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
128   Если (UWorld* GameWorld = GameEngine->GetGameWorld())
130     Записывает в CurrentWorld значение GameWorld
131     Вызывает GameWorld->FlushLevelStreaming(EFlushLevelStreamingType::Full)
136 Если (!FPlatformProperties::RequiresCookedData())
138   Вызывает UMaterialInterface::SubmitRemainingJobsForWorld(CurrentWorld)
139   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
140   Объявляет — IAutomationControllerModule& AutomationController = IAutomationControllerModule::Get();
141   Вызывает AutomationController.GetAutomationController()->ResetAutomationTestTimeout(TEXT("shader compilation"))
145 Вызывает UTexture::ForceUpdateTextureStreaming()
147 Вызывает IStreamingManager::Get().StreamAllResources(0.0f)
```

<a id="sym-1012878"></a>

## UAsyncImageExport::UAsyncImageExport

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 39 · function

```
UAsyncImageExport::UAsyncImageExport()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1012879"></a>

## UAsyncImageExport::ExportImageAsync

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 43 · function

```
UAsyncImageExport * UAsyncImageExport::ExportImageAsync(UTexture * Texture,const FString & OutputFile,int32 Quality)
```

AST · строки 43–50

```
45 Объявляет — UAsyncImageExport* AsyncTask = NewObject<UAsyncImageExport>();
46 Записывает в AsyncTask->Quality значение Quality
47 Вызывает AsyncTask->Start(Texture, OutputFile)
49 Возвращает AsyncTask
```

<a id="sym-1012880"></a>

## UAsyncImageExport::Start

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 52 · function

```
void UAsyncImageExport::Start(UTexture * Texture,const FString & InOutputFile)
```

AST · строки 52–56

```
54 Записывает в TextureToExport значение Texture
55 Записывает в TargetFile значение InOutputFile
```

<a id="sym-1012881"></a>

## UAsyncImageExport::Activate

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 58 · function

```
void UAsyncImageExport::Activate()
```

AST · строки 58–151

```
60 Объявляет — TWeakObjectPtr<UAsyncImageExport> WeakThis(this);
62 Если (Cast<UTextureRenderTarget2D>(TextureToExport))
64   Вызывает ENQUEUE_RENDER_COMMAND(ReadTextureCommand)( [this, WeakThis](FRHICommandListImmediate& RHICmdList) { FTextureResource* Resource = TextureToExport->GetResource(); FRHITexture* ResourceRHI = Resource->GetTexture2DRHI(); TArray<FColor> OutPixels; if (ensure(ResourceRHI)) { OutPixels.SetNum(Resource->GetSizeX() * Resource->GetSizeY()); RHICmdList.ReadSurfaceData( ResourceRHI, FIntRect(0, 0, Resource->GetSizeX(), Resource->GetSizeY()), OutPixels, FReadSurfaceDataFlags() ); } FIntPoint ImageSize(Resource->GetSizeX(), Resource->GetSizeY()); AsyncTask(ENamedThreads::GameThread, [this, WeakThis, ImageSize, Pixels = MoveTemp(OutPixels)]() mutable { if (WeakThis.IsValid()) { ExportImage(MoveTemp(Pixels), ImageSize); } }); })
91 Иначе
93   Объявляет — FTextureSource& TextureSource = TextureToExport->Source;
95   Вызывает check( TextureSource.IsValid() )
98   Объявляет — TArray64<uint8> TextureRawData;
99   Вызывает verify( TextureSource.GetMipData(TextureRawData, 0) )
101   Объявляет — const int32 BytesPerPixel = static_cast<int32>(TextureSource.GetBytesPerPixel());
102   Объявляет — const ETextureSourceFormat SourceFormat = TextureSource.GetFormat();
104   Объявляет — const int32 Width = static_cast<int32>(TextureSource.GetSizeX());
105   Объявляет — const int32 Height = static_cast<int32>(TextureSource.GetSizeY());
107   Объявляет — TArray<FColor> OutPixels;
108   Вызывает OutPixels.SetNumZeroed(Width * Height)
110   Объявляет — FColor Color(0, 0, 0, 0);
111   Цикл — for (int32 Y = 0; Y < Height; ++Y)
113     Цикл — for (int32 X = 0; X < Width; ++X)
115       Объявляет — const int32 PixelByteOffset = (X + Y * Width) * BytesPerPixel;
116       Объявляет — const uint8* PixelPtr = TextureRawData.GetData() + PixelByteOffset;
118       Выбор ветви — switch (SourceFormat)
120         Ветка TSF_BGRA8
121         Ветка TSF_BGRE8
123           Записывает в Color значение *((FColor*)PixelPtr)
124           Выходит из ближайшего цикла или switch — break;
126         Ветка TSF_G8
128           Объявляет — const uint8 Intensity = *PixelPtr;
129           Записывает в Color значение FColor(Intensity, Intensity, Intensity, Intensity)
130           Выходит из ближайшего цикла или switch — break;
132         Ветка default
134           Вызывает ensureMsgf(false, TEXT("Unknown Format"))
135           Выходит из ближайшего цикла или switch — break;
139       Записывает в OutPixels[Y * Width + X] значение Color
143   Объявляет — FIntPoint ImageSize(Width, Height);
144   Вызывает AsyncTask(ENamedThreads::GameThread, [this, WeakThis, ImageSize, Pixels = MoveTemp(OutPixels)]() mutable { if (WeakThis.IsValid()) { ExportImage(MoveTemp(Pixels), ImageSize); } })
```

<a id="sym-1012882"></a>

## UAsyncImageExport::Activate::__anonabc54c2a0102

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 66 · function

```
UAsyncImageExport::Activate::__anonabc54c2a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 66–89

```
65 Захват лямбды — [this, WeakThis]
67 Объявляет — FTextureResource* Resource = TextureToExport->GetResource();
68 Объявляет — FRHITexture* ResourceRHI = Resource->GetTexture2DRHI();
70 Объявляет — TArray<FColor> OutPixels;
71 Если (ensure(ResourceRHI))
73   Вызывает OutPixels.SetNum(Resource->GetSizeX() * Resource->GetSizeY())
74   Вызывает RHICmdList.ReadSurfaceData( ResourceRHI, FIntRect(0, 0, Resource->GetSizeX(), Resource->GetSizeY()), OutPixels, FReadSurfaceDataFlags() )
82 Объявляет — FIntPoint ImageSize(Resource->GetSizeX(), Resource->GetSizeY());
83 Вызывает AsyncTask(ENamedThreads::GameThread, [this, WeakThis, ImageSize, Pixels = MoveTemp(OutPixels)]() mutable { if (WeakThis.IsValid()) { ExportImage(MoveTemp(Pixels), ImageSize); } })
```

<a id="sym-1012883"></a>

## UAsyncImageExport::Activate::__anonabc54c2a0102::__anonabc54c2a0202

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 83 · function

```
UAsyncImageExport::Activate::__anonabc54c2a0102::__anonabc54c2a0202()
```

Лямбда AST · строки 83–88

```
83 Захват лямбды — [this, WeakThis, ImageSize, Pixels = MoveTemp(OutPixels)]
84 Если (WeakThis.IsValid())
86   Вызывает ExportImage(MoveTemp(Pixels), ImageSize)
```

<a id="sym-1012884"></a>

## UAsyncImageExport::Activate::__anonabc54c2a0302

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 144 · function

```
UAsyncImageExport::Activate::__anonabc54c2a0302()
```

Лямбда AST · строки 144–149

```
144 Захват лямбды — [this, WeakThis, ImageSize, Pixels = MoveTemp(OutPixels)]
145 Если (WeakThis.IsValid())
147   Вызывает ExportImage(MoveTemp(Pixels), ImageSize)
```

<a id="sym-1012885"></a>

## UAsyncImageExport::ExportImage

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 153 · function

```
void UAsyncImageExport::ExportImage(TArray<FColor> && RawPixels,FIntPoint ImageSize)
```

AST · строки 153–178

```
155 Объявляет — const FString AbsoluteFilePath = FPaths::IsRelative(TargetFile) ? FPaths::ConvertRelativePathToFull(TargetFile) : TargetFile;
157 Объявляет — IImageWriteQueueModule* ImageWriteQueueModule = FModuleManager::Get().GetModulePtr<IImageWriteQueueModule>("ImageWriteQueue");
159 Объявляет — FString Ext = FPaths::GetExtension(TargetFile);
160 Объявляет — EImageFormat ImageFormat = ImageWrapperHelper::GetImageFormat(Ext);
162 Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
163 Записывает в ImageTask->Format значение ImageFormat
164 Записывает в ImageTask->PixelData значение MakeUnique<TImagePixelData<FColor>>(ImageSize, TArray64<FColor>(MoveTemp(RawPixels)))
165 Записывает в ImageTask->Filename значение AbsoluteFilePath
166 Записывает в ImageTask->bOverwriteFile значение true
167 Записывает в ImageTask->CompressionQuality значение Quality
169 Объявляет — TWeakObjectPtr<UAsyncImageExport> WeakThis(this);
170 Записывает в ImageTask->OnCompleted значение [this, WeakThis](bool bSuccess) { if (WeakThis.IsValid()) { NotifyComplete(bSuccess); } }
177 Вызывает ImageWriteQueueModule->GetWriteQueue().Enqueue(MoveTemp(ImageTask))
```

<a id="sym-1012886"></a>

## UAsyncImageExport::ExportImage::__anonabc54c2a0402

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 170 · function

```
UAsyncImageExport::ExportImage::__anonabc54c2a0402(bool bSuccess)
```

Лямбда AST · строки 170–175

```
170 Захват лямбды — [this, WeakThis]
171 Если (WeakThis.IsValid())
173   Вызывает NotifyComplete(bSuccess)
```

<a id="sym-1012887"></a>

## UAsyncImageExport::NotifyComplete

Source/Editor/Blutility/Private/AsyncImageExport.cpp, строка 180 · function

```
void UAsyncImageExport::NotifyComplete(bool bSuccess)
```

AST · строки 180–184

```
182 Вызывает Complete.Broadcast(bSuccess)
183 Вызывает SetReadyToDestroy()
```

<a id="sym-1012888"></a>

## UAsyncRegisterAndExecuteTask::UAsyncRegisterAndExecuteTask

Source/Editor/Blutility/Private/AsyncRegisterAndExecuteTask.cpp, строка 16 · function

```
UAsyncRegisterAndExecuteTask::UAsyncRegisterAndExecuteTask()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1012889"></a>

## UAsyncRegisterAndExecuteTask::RegisterAndExecuteTask

Source/Editor/Blutility/Private/AsyncRegisterAndExecuteTask.cpp, строка 20 · function

```
UAsyncRegisterAndExecuteTask * UAsyncRegisterAndExecuteTask::RegisterAndExecuteTask(UEditorUtilityTask * Task,UEditorUtilityTask * OptionalParentTask)
```

AST · строки 20–26

```
22 Объявляет — UAsyncRegisterAndExecuteTask* AsyncTask = NewObject<UAsyncRegisterAndExecuteTask>();
23 Вызывает AsyncTask->Start(Task, OptionalParentTask)
25 Возвращает AsyncTask
```

<a id="sym-1012890"></a>

## UAsyncRegisterAndExecuteTask::Start

Source/Editor/Blutility/Private/AsyncRegisterAndExecuteTask.cpp, строка 28 · function

```
void UAsyncRegisterAndExecuteTask::Start(UEditorUtilityTask * Task,UEditorUtilityTask * OptionalParentTask)
```

AST · строки 28–34

```
30 Вызывает Task->OnFinished.AddUObject(this, &UAsyncRegisterAndExecuteTask::HandleFinished)
32 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
33 Вызывает EditorUtilitySubsystem->RegisterAndExecuteTask(Task, OptionalParentTask)
```

<a id="sym-1012891"></a>

## UAsyncRegisterAndExecuteTask::HandleFinished

Source/Editor/Blutility/Private/AsyncRegisterAndExecuteTask.cpp, строка 36 · function

```
void UAsyncRegisterAndExecuteTask::HandleFinished(UEditorUtilityTask * Task)
```

Передаёт управление OnFinished.Broadcast с аргументами Task. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OnFinished.Broadcast(Task)
```

<a id="sym-1012892"></a>

## FBlutilityContentBrowserExtensions::InstallHooks

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 51 · function

```
void FBlutilityContentBrowserExtensions::InstallHooks()
```

AST · строки 51–55

```
53 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateStatic(&FBlutilityContentBrowserExtensions::RegisterMenus))
```

<a id="sym-1012893"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 57 · function

```
void FBlutilityContentBrowserExtensions::RegisterMenus()
```

AST · строки 57–215

```
60 Объявляет — FToolMenuOwnerScoped OwnerScoped("FBlutilityContentBrowserExtensions");
62 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu");
63 Если (!Menu)
65   Завершает вызов без значения
68 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("CommonAssetActions");
69 Вызывает Section.AddDynamicEntry("BlutilityContentBrowserExtensions", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UContentBrowserAssetContextMenuContext* const Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context) { return; } const TArray<FAssetData>& SelectedAssets = Context->SelectedAssets; // Run thru the assets to determine if any meet our criteria TMap<TSharedRef<FAssetActionUtilityPrototype>, TSet<int32>> UtilityAndSelectionIndices; TArray<FAssetData> SupportedAssets; TMap<FAssetData, int32> ProcessedAssetIndices; if (SelectedAssets.Num() > 0) { FMessageLog EditorErrors("EditorErrors"); // Resolve classes once to avoid doing it for each blutility TArray<UClass*> SelectedAssetClasses; Algo::Transform(SelectedAssets, SelectedAssetClasses, [](const FAssetData& Asset) { return Asset.GetClass(EResolveClass::Yes); }); auto ProcessAssetAction = [&EditorErrors, &SupportedAssets, &ProcessedAssetIndices, &UtilityAndSelectionIndices, &SelectedAssets, &SelectedAssetClasses](const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype) { if (ActionUtilityPrototype->IsLatestVersion()) { TArray<TSoftClassPtr<UObject>> SupportedClassPtrs = ActionUtilityPrototype->GetSupportedClasses(); if (SupportedClassPtrs.Num() == 0) { return; } const bool bIsActionForBlueprints = ActionUtilityPrototype->AreSupportedClassesForBlueprints(); for (int32 SelectedAssetIndex = 0; SelectedAssetIndex < SelectedAssets.Num(); ++SelectedAssetIndex) { const FAssetData& Asset = SelectedAssets[SelectedAssetIndex]; bool bPassesClassFilter = false; if (bIsActionForBlueprints) { UClass* AssetClass = SelectedAssetClasses[SelectedAssetIndex]; if (AssetClass && (AssetClass->IsChildOf<UBlueprint>() || AssetClass->IsChildOf<UBlueprintGeneratedClass>())) { if (UE::Editor::Utilities::bEnableExperimentalScriptedActionsClassSupport) { FString ClassPathAsString; if (AssetClass->IsChildOf<UBlueprintGeneratedClass>()) { ClassPathAsString = Asset.GetObjectPathString(); } else { Asset.GetTagValue(FBlueprintTags::GeneratedClassPath, ClassPathAsString); } FTopLevelAssetPath AssetClassPath(ClassPathAsString); const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); TArray<FTopLevelAssetPath> AssetClassPathHierarchy; AssetRegistry.GetAncestorClassNames(AssetClassPath, AssetClassPathHierarchy); AssetClassPathHierarchy.Insert(AssetClassPath, 0); for (const FTopLevelAssetPath& ClassPath : AssetClassPathHierarchy) { bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [ClassPath](const TSoftClassPtr<UObject>& ClassPtr) { return ClassPtr.ToSoftObjectPath() == FSoftObjectPath(ClassPath); }); if (bPassesClassFilter) { break; } } } else { if (const UClass* Blueprint_ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(Asset)) { bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [Blueprint_ParentClass](const TSoftClassPtr<UObject>& ClassPtr){ return Blueprint_ParentClass->IsChildOf(ClassPtr.Get()); }); } } } } else { UClass* AssetClass = SelectedAssetClasses[SelectedAssetIndex]; // Is the asset the right kind? bPassesClassFilter = AssetClass != nullptr && Algo::AnyOf(SupportedClassPtrs, [AssetClass](const TSoftClassPtr<UObject>& ClassPtr){ return AssetClass->IsChildOf(ClassPtr.Get()); }); } if (bPassesClassFilter) { int32 Index = ProcessedAssetIndices.FindRef(Asset, INDEX_NONE); if (Index == INDEX_NONE) { Index = SupportedAssets.Add(Asset); ProcessedAssetIndices.Add(Asset, Index); } UtilityAndSelectionIndices.FindOrAdd(ActionUtilityPrototype).Add(Index); } } } else { const FAssetData& BlutilityAssetData = ActionUtilityPrototype->GetUtilityBlueprintAsset(); if (IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(BlutilityAssetData.AssetClassPath.ToString())) { EditorErrors.NewPage(LOCTEXT("ScriptedActions", "Scripted Actions")); TSharedRef<FTokenizedMessage> ErrorMessage = EditorErrors.Error(); ErrorMessage->AddToken(FAssetNameToken::Create(BlutilityAssetData.GetObjectPathString(), FText::FromString(BlutilityAssetData.GetObjectPathString()))); ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("NeedsToBeUpdated", "needs to be re-saved and possibly upgraded."))); } } }; // Check blueprint utils (we need to load them to query their validity against these assets) TArray<FAssetData> UtilAssets; FBlutilityMenuExtensions::GetBlutilityClasses(UtilAssets, UAssetActionUtility::StaticClass()->GetClassPathName()); // Process asset based utilities for (const FAssetData& UtilAsset : UtilAssets) { if (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(UtilAsset)) { // We only care about UEditorUtilityBlueprint's that are compiling subclasses of UAssetActionUtility
					if (ParentClass->IsChildOf(UAssetActionUtility::StaticClass()))
					{
						ProcessAssetAction(MakeShared<FAssetActionUtilityPrototype>(UtilAsset));
					}
				}
			}

			// Don't warn errors if searching generated classes, since not all utilities may be updated to work with generated classes yet (Must be done piecemeal). const UEditorUtilityWidgetProjectSettings* EditorUtilitySettings = GetDefault<UEditorUtilityWidgetProjectSettings>(); if (!EditorUtilitySettings->bSearchGeneratedClassesForScriptedActions) { EditorErrors.Notify(LOCTEXT("SomeProblemsWithAssetActionUtility", "There were some problems with some AssetActionUtility Blueprints.")); } } FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu(InSection, MoveTemp(UtilityAndSelectionIndices), MoveTemp(SupportedAssets)); }))
```

<a id="sym-1012894"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 70 · function

```
FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102(FToolMenuSection& InSection)
```

Лямбда AST · строки 70–214

```
69 Захват лямбды — []
71 Объявляет — UContentBrowserAssetContextMenuContext* const Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
72 Если (!Context)
74   Завершает вызов без значения
77 Объявляет — const TArray<FAssetData>& SelectedAssets = Context->SelectedAssets;
80 Объявляет — TMap<TSharedRef<FAssetActionUtilityPrototype>, TSet<int32>> UtilityAndSelectionIndices;
81 Объявляет — TArray<FAssetData> SupportedAssets;
82 Объявляет — TMap<FAssetData, int32> ProcessedAssetIndices;
84 Если (SelectedAssets.Num() > 0)
86   Объявляет — FMessageLog EditorErrors("EditorErrors");
89   Объявляет — TArray<UClass*> SelectedAssetClasses;
90   Вызывает Algo::Transform(SelectedAssets, SelectedAssetClasses, [](const FAssetData& Asset) { return Asset.GetClass(EResolveClass::Yes); })
91   Объявляет — auto ProcessAssetAction = [&EditorErrors, &SupportedAssets, &ProcessedAssetIndices, &UtilityAndSelectionIndices, &SelectedAssets, &SelectedAssetClasses](const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype) { if (ActionUtilityPrototype->IsLatestVersion()) { TArray<TSoftClassPtr<UObject>> SupportedClassPtrs = ActionUtilityPrototype->GetSupportedClasses(); if (SupportedClassPtrs.Num() == 0) { return; } const bool bIsActionForBlueprints = ActionUtilityPrototype->AreSupportedClassesForBlueprints(); for (int32 SelectedAssetIndex = 0; SelectedAssetIndex < SelectedAssets.Num(); ++SelectedAssetIndex) { const FAssetData& Asset = SelectedAssets[SelectedAssetIndex]; bool bPassesClassFilter = false; if (bIsActionForBlueprints) { UClass* AssetClass = SelectedAssetClasses[SelectedAssetIndex]; if (AssetClass && (AssetClass->IsChildOf<UBlueprint>() || AssetClass->IsChildOf<UBlueprintGeneratedClass>())) { if (UE::Editor::Utilities::bEnableExperimentalScriptedActionsClassSupport) { FString ClassPathAsString; if (AssetClass->IsChildOf<UBlueprintGeneratedClass>()) { ClassPathAsString = Asset.GetObjectPathString(); } else { Asset.GetTagValue(FBlueprintTags::GeneratedClassPath, ClassPathAsString); } FTopLevelAssetPath AssetClassPath(ClassPathAsString); const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); TArray<FTopLevelAssetPath> AssetClassPathHierarchy; AssetRegistry.GetAncestorClassNames(AssetClassPath, AssetClassPathHierarchy); AssetClassPathHierarchy.Insert(AssetClassPath, 0); for (const FTopLevelAssetPath& ClassPath : AssetClassPathHierarchy) { bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [ClassPath](const TSoftClassPtr<UObject>& ClassPtr) { return ClassPtr.ToSoftObjectPath() == FSoftObjectPath(ClassPath); }); if (bPassesClassFilter) { break; } } } else { if (const UClass* Blueprint_ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(Asset)) { bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [Blueprint_ParentClass](const TSoftClassPtr<UObject>& ClassPtr){ return Blueprint_ParentClass->IsChildOf(ClassPtr.Get()); }); } } } } else { UClass* AssetClass = SelectedAssetClasses[SelectedAssetIndex]; // Is the asset the right kind? bPassesClassFilter = AssetClass != nullptr && Algo::AnyOf(SupportedClassPtrs, [AssetClass](const TSoftClassPtr<UObject>& ClassPtr){ return AssetClass->IsChildOf(ClassPtr.Get()); }); } if (bPassesClassFilter) { int32 Index = ProcessedAssetIndices.FindRef(Asset, INDEX_NONE); if (Index == INDEX_NONE) { Index = SupportedAssets.Add(Asset); ProcessedAssetIndices.Add(Asset, Index); } UtilityAndSelectionIndices.FindOrAdd(ActionUtilityPrototype).Add(Index); } } } else { const FAssetData& BlutilityAssetData = ActionUtilityPrototype->GetUtilityBlueprintAsset(); if (IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(BlutilityAssetData.AssetClassPath.ToString())) { EditorErrors.NewPage(LOCTEXT("ScriptedActions", "Scripted Actions")); TSharedRef<FTokenizedMessage> ErrorMessage = EditorErrors.Error(); ErrorMessage->AddToken(FAssetNameToken::Create(BlutilityAssetData.GetObjectPathString(), FText::FromString(BlutilityAssetData.GetObjectPathString()))); ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("NeedsToBeUpdated", "needs to be re-saved and possibly upgraded."))); } } };
189   Объявляет — TArray<FAssetData> UtilAssets;
190   Вызывает FBlutilityMenuExtensions::GetBlutilityClasses(UtilAssets, UAssetActionUtility::StaticClass()->GetClassPathName())
193   Перебор — for (const FAssetData& UtilAsset : UtilAssets)
195     Если (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(UtilAsset))
198       Если (ParentClass->IsChildOf(UAssetActionUtility::StaticClass()))
200         Вызывает ProcessAssetAction(MakeShared<FAssetActionUtilityPrototype>(UtilAsset))
206   Объявляет — const UEditorUtilityWidgetProjectSettings* EditorUtilitySettings = GetDefault<UEditorUtilityWidgetProjectSettings>();
207   Если (!EditorUtilitySettings->bSearchGeneratedClassesForScriptedActions)
209     Вызывает EditorErrors.Notify(LOCTEXT("SomeProblemsWithAssetActionUtility", "There were some problems with some AssetActionUtility Blueprints."))
213 Вызывает FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu(InSection, MoveTemp(UtilityAndSelectionIndices), MoveTemp(SupportedAssets))
```

<a id="sym-1012895"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80202

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 90 · function

```
FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80202(const FAssetData& Asset)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает Asset.GetClass(EResolveClass::Yes)
```

<a id="sym-1012896"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 92 · function

```
FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302(const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype)
```

Лямбда AST · строки 92–186

```
91 Захват лямбды — [&EditorErrors, &SupportedAssets, &ProcessedAssetIndices, &UtilityAndSelectionIndices, &SelectedAssets, &SelectedAssetClasses]
93 Если (ActionUtilityPrototype->IsLatestVersion())
95   Объявляет — TArray<TSoftClassPtr<UObject>> SupportedClassPtrs = ActionUtilityPrototype->GetSupportedClasses();
96   Если (SupportedClassPtrs.Num() == 0)
98     Завершает вызов без значения
101   Объявляет — const bool bIsActionForBlueprints = ActionUtilityPrototype->AreSupportedClassesForBlueprints();
103   Цикл — for (int32 SelectedAssetIndex = 0; SelectedAssetIndex < SelectedAssets.Num(); ++SelectedAssetIndex)
105     Объявляет — const FAssetData& Asset = SelectedAssets[SelectedAssetIndex];
106     Объявляет — bool bPassesClassFilter = false;
107     Если (bIsActionForBlueprints)
109       Объявляет — UClass* AssetClass = SelectedAssetClasses[SelectedAssetIndex];
110       Если (AssetClass && (AssetClass->IsChildOf<UBlueprint>() || AssetClass->IsChildOf<UBlueprintGeneratedClass>()))
112         Если (UE::Editor::Utilities::bEnableExperimentalScriptedActionsClassSupport)
114           Объявляет — FString ClassPathAsString;
115           Если (AssetClass->IsChildOf<UBlueprintGeneratedClass>())
117             Записывает в ClassPathAsString значение Asset.GetObjectPathString()
119           Иначе
121             Вызывает Asset.GetTagValue(FBlueprintTags::GeneratedClassPath, ClassPathAsString)
123           Объявляет — FTopLevelAssetPath AssetClassPath(ClassPathAsString);
125           Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
126           Объявляет — TArray<FTopLevelAssetPath> AssetClassPathHierarchy;
127           Вызывает AssetRegistry.GetAncestorClassNames(AssetClassPath, AssetClassPathHierarchy)
128           Вызывает AssetClassPathHierarchy.Insert(AssetClassPath, 0)
130           Перебор — for (const FTopLevelAssetPath& ClassPath : AssetClassPathHierarchy)
132             Записывает в bPassesClassFilter значение Algo::AnyOf(SupportedClassPtrs, [ClassPath](const TSoftClassPtr<UObject>& ClassPtr) { return ClassPtr.ToSoftObjectPath() == FSoftObjectPath(ClassPath); })
138             Если (bPassesClassFilter)
140               Выходит из ближайшего цикла или switch — break;
144         Иначе
146           Если (const UClass* Blueprint_ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(Asset))
148             Записывает в bPassesClassFilter значение Algo::AnyOf(SupportedClassPtrs, [Blueprint_ParentClass](const TSoftClassPtr<UObject>& ClassPtr){ return Blueprint_ParentClass->IsChildOf(ClassPtr.Get()); })
154     Иначе
156       Объявляет — UClass* AssetClass = SelectedAssetClasses[SelectedAssetIndex];
158       Записывает в bPassesClassFilter значение AssetClass != nullptr && Algo::AnyOf(SupportedClassPtrs, [AssetClass](const TSoftClassPtr<UObject>& ClassPtr){ return AssetClass->IsChildOf(ClassPtr.Get()); })
162     Если (bPassesClassFilter)
164       Объявляет — int32 Index = ProcessedAssetIndices.FindRef(Asset, INDEX_NONE);
165       Если (Index == INDEX_NONE)
167         Записывает в Index значение SupportedAssets.Add(Asset)
168         Вызывает ProcessedAssetIndices.Add(Asset, Index)
171       Вызывает UtilityAndSelectionIndices.FindOrAdd(ActionUtilityPrototype).Add(Index)
175 Иначе
177   Объявляет — const FAssetData& BlutilityAssetData = ActionUtilityPrototype->GetUtilityBlueprintAsset();
178   Если (IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(BlutilityAssetData.AssetClassPath.ToString()))
180     Вызывает EditorErrors.NewPage(LOCTEXT("ScriptedActions", "Scripted Actions"))
181     Объявляет — TSharedRef<FTokenizedMessage> ErrorMessage = EditorErrors.Error();
182     Вызывает ErrorMessage->AddToken(FAssetNameToken::Create(BlutilityAssetData.GetObjectPathString(), FText::FromString(BlutilityAssetData.GetObjectPathString())))
183     Вызывает ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("NeedsToBeUpdated", "needs to be re-saved and possibly upgraded.")))
```

<a id="sym-1012897"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302::__anonc8a848b80402

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 134 · function

```
FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302::__anonc8a848b80402(const TSoftClassPtr<UObject>& ClassPtr)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [ClassPath]
135 Возвращает ClassPtr.ToSoftObjectPath() == FSoftObjectPath(ClassPath)
```

<a id="sym-1012898"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302::__anonc8a848b80502

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 149 · function

```
FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302::__anonc8a848b80502(const TSoftClassPtr<UObject>& ClassPtr)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [Blueprint_ParentClass]
149 Возвращает Blueprint_ParentClass->IsChildOf(ClassPtr.Get())
```

<a id="sym-1012899"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302::__anonc8a848b80602

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 159 · function

```
FBlutilityContentBrowserExtensions::RegisterMenus::__anonc8a848b80102::__anonc8a848b80302::__anonc8a848b80602(const TSoftClassPtr<UObject>& ClassPtr)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [AssetClass]
159 Возвращает AssetClass->IsChildOf(ClassPtr.Get())
```

<a id="sym-1012900"></a>

## FBlutilityContentBrowserExtensions::RemoveHooks

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.cpp, строка 217 · function

```
void FBlutilityContentBrowserExtensions::RemoveHooks()
```

AST · строки 217–223

```
220 Вызывает UToolMenus::UnRegisterStartupCallback("FBlutilityContentBrowserExtensions")
222 Вызывает UToolMenus::UnregisterOwner("FBlutilityContentBrowserExtensions")
```

<a id="sym-1012901"></a>

## FBlutilityContentBrowserExtensions::InstallHooks

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.h, строка 9 · prototype

```
void FBlutilityContentBrowserExtensions::InstallHooks()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012892)

<a id="sym-1012902"></a>

## FBlutilityContentBrowserExtensions::RegisterMenus

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.h, строка 10 · prototype

```
void FBlutilityContentBrowserExtensions::RegisterMenus()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012893)

<a id="sym-1012903"></a>

## FBlutilityContentBrowserExtensions::RemoveHooks

Source/Editor/Blutility/Private/BlutilityContentBrowserExtensions.h, строка 11 · prototype

```
void FBlutilityContentBrowserExtensions::RemoveHooks()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012900)

<a id="sym-1012904"></a>

## FBlutilityLevelEditorExtensions::InstallHooks

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.cpp, строка 38 · function

```
void FBlutilityLevelEditorExtensions::InstallHooks()
```

AST · строки 38–42

```
40 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateStatic(&FBlutilityLevelEditorExtensions::RegisterMenus))
```

<a id="sym-1012905"></a>

## FBlutilityLevelEditorExtensions::RegisterMenus

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.cpp, строка 44 · function

```
void FBlutilityLevelEditorExtensions::RegisterMenus()
```

AST · строки 44–136

```
47 Объявляет — FToolMenuOwnerScoped OwnerScoped("FBlutilityLevelEditorExtensions");
49 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu");
50 Если (!Menu)
52   Завершает вызов без значения
55 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ActorOptions");
56 Вызывает Section.AddDynamicEntry("BlutilityLevelEditorExtensions", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { TArray<AActor*> SelectedActors; GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors); TMap<TSharedRef<FAssetActionUtilityPrototype>, TSet<int32>> UtilityAndSelectionIndices; // Run through the actors to determine if any meet our criteria. TArray<AActor*> SupportedActors; if (SelectedActors.Num() > 0) { FMessageLog EditorErrors("EditorErrors"); auto ProcessActorAction = [&UtilityAndSelectionIndices, &SelectedActors, &SupportedActors, &EditorErrors](const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype) { if (ActionUtilityPrototype->IsLatestVersion()) { TArray<TSoftClassPtr<UObject>> SupportedClassPtrs = ActionUtilityPrototype->GetSupportedClasses(); if (SupportedClassPtrs.Num() > 0) { for (AActor* Actor : SelectedActors) { if (Actor) { UClass* ActorClass = Actor->GetClass(); const bool bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [ActorClass](TSoftClassPtr<UObject> ClassPtr){ return ActorClass->IsChildOf(ClassPtr.Get()); }); if (bPassesClassFilter) { const int32 Index = SupportedActors.AddUnique(Actor); UtilityAndSelectionIndices.FindOrAdd(ActionUtilityPrototype).Add(Index); } } } } } else { const FAssetData& BlutilityAssetData = ActionUtilityPrototype->GetUtilityBlueprintAsset(); if (IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(BlutilityAssetData.AssetClassPath.ToString())) { EditorErrors.NewPage(LOCTEXT("ScriptedActions", "Scripted Actions")); TSharedRef<FTokenizedMessage> ErrorMessage = EditorErrors.Error(); ErrorMessage->AddToken(FAssetNameToken::Create(BlutilityAssetData.GetObjectPathString(), FText::FromString(BlutilityAssetData.GetObjectPathString()))); ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("NeedsToBeUpdated", "needs to be re-saved and possibly upgraded."))); } } }; // Check blueprint utils (we need to load them to query their validity against these assets) TArray<FAssetData> UtilAssets; FBlutilityMenuExtensions::GetBlutilityClasses(UtilAssets, UActorActionUtility::StaticClass()->GetClassPathName()); // Process asset based utilities for (const FAssetData& UtilAsset : UtilAssets) { if (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(UtilAsset)) { // We only care about UEditorUtilityBlueprint's that are compiling subclasses of UActorActionUtility
            		if (ParentClass->IsChildOf(UActorActionUtility::StaticClass()))
            		{
            			ProcessActorAction(MakeShared<FAssetActionUtilityPrototype>(UtilAsset));
					}
				}
			}

			// Don't warn errors if searching generated classes, since not all utilities may be updated to work with generated classes yet (Must be done piecemeal). const UEditorUtilityWidgetProjectSettings* EditorUtilitySettings = GetDefault<UEditorUtilityWidgetProjectSettings>(); if (!EditorUtilitySettings->bSearchGeneratedClassesForScriptedActions) { EditorErrors.Notify(LOCTEXT("SomeProblemsWithActorActionUtility", "There were some problems with some ActorActionUtility Blueprints.")); } } if (SupportedActors.Num() > 0) { FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu(InSection, UtilityAndSelectionIndices, SupportedActors); } }))
```

<a id="sym-1012906"></a>

## FBlutilityLevelEditorExtensions::RegisterMenus::__anoncdb706b80102

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.cpp, строка 57 · function

```
FBlutilityLevelEditorExtensions::RegisterMenus::__anoncdb706b80102(FToolMenuSection& InSection)
```

Лямбда AST · строки 57–135

```
56 Захват лямбды — []
58 Объявляет — TArray<AActor*> SelectedActors;
59 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
61 Объявляет — TMap<TSharedRef<FAssetActionUtilityPrototype>, TSet<int32>> UtilityAndSelectionIndices;
64 Объявляет — TArray<AActor*> SupportedActors;
65 Если (SelectedActors.Num() > 0)
67   Объявляет — FMessageLog EditorErrors("EditorErrors");
69   Объявляет — auto ProcessActorAction = [&UtilityAndSelectionIndices, &SelectedActors, &SupportedActors, &EditorErrors](const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype) { if (ActionUtilityPrototype->IsLatestVersion()) { TArray<TSoftClassPtr<UObject>> SupportedClassPtrs = ActionUtilityPrototype->GetSupportedClasses(); if (SupportedClassPtrs.Num() > 0) { for (AActor* Actor : SelectedActors) { if (Actor) { UClass* ActorClass = Actor->GetClass(); const bool bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [ActorClass](TSoftClassPtr<UObject> ClassPtr){ return ActorClass->IsChildOf(ClassPtr.Get()); }); if (bPassesClassFilter) { const int32 Index = SupportedActors.AddUnique(Actor); UtilityAndSelectionIndices.FindOrAdd(ActionUtilityPrototype).Add(Index); } } } } } else { const FAssetData& BlutilityAssetData = ActionUtilityPrototype->GetUtilityBlueprintAsset(); if (IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(BlutilityAssetData.AssetClassPath.ToString())) { EditorErrors.NewPage(LOCTEXT("ScriptedActions", "Scripted Actions")); TSharedRef<FTokenizedMessage> ErrorMessage = EditorErrors.Error(); ErrorMessage->AddToken(FAssetNameToken::Create(BlutilityAssetData.GetObjectPathString(), FText::FromString(BlutilityAssetData.GetObjectPathString()))); ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("NeedsToBeUpdated", "needs to be re-saved and possibly upgraded."))); } } };
107   Объявляет — TArray<FAssetData> UtilAssets;
108   Вызывает FBlutilityMenuExtensions::GetBlutilityClasses(UtilAssets, UActorActionUtility::StaticClass()->GetClassPathName())
111   Перебор — for (const FAssetData& UtilAsset : UtilAssets)
113     Если (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(UtilAsset))
116       Если (ParentClass->IsChildOf(UActorActionUtility::StaticClass()))
118         Вызывает ProcessActorAction(MakeShared<FAssetActionUtilityPrototype>(UtilAsset))
124   Объявляет — const UEditorUtilityWidgetProjectSettings* EditorUtilitySettings = GetDefault<UEditorUtilityWidgetProjectSettings>();
125   Если (!EditorUtilitySettings->bSearchGeneratedClassesForScriptedActions)
127     Вызывает EditorErrors.Notify(LOCTEXT("SomeProblemsWithActorActionUtility", "There were some problems with some ActorActionUtility Blueprints."))
131 Если (SupportedActors.Num() > 0)
133   Вызывает FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu(InSection, UtilityAndSelectionIndices, SupportedActors)
```

<a id="sym-1012907"></a>

## FBlutilityLevelEditorExtensions::RegisterMenus::__anoncdb706b80102::__anoncdb706b80202

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.cpp, строка 70 · function

```
FBlutilityLevelEditorExtensions::RegisterMenus::__anoncdb706b80102::__anoncdb706b80202(const TSharedRef<FAssetActionUtilityPrototype>& ActionUtilityPrototype)
```

Лямбда AST · строки 70–104

```
69 Захват лямбды — [&UtilityAndSelectionIndices, &SelectedActors, &SupportedActors, &EditorErrors]
71 Если (ActionUtilityPrototype->IsLatestVersion())
73   Объявляет — TArray<TSoftClassPtr<UObject>> SupportedClassPtrs = ActionUtilityPrototype->GetSupportedClasses();
74   Если (SupportedClassPtrs.Num() > 0)
76     Перебор — for (AActor* Actor : SelectedActors)
78       Если (Actor)
80         Объявляет — UClass* ActorClass = Actor->GetClass();
81         Объявляет — const bool bPassesClassFilter = Algo::AnyOf(SupportedClassPtrs, [ActorClass](TSoftClassPtr<UObject> ClassPtr){ return ActorClass->IsChildOf(ClassPtr.Get()); });
84         Если (bPassesClassFilter)
86           Объявляет — const int32 Index = SupportedActors.AddUnique(Actor);
87           Вызывает UtilityAndSelectionIndices.FindOrAdd(ActionUtilityPrototype).Add(Index)
93 Иначе
95   Объявляет — const FAssetData& BlutilityAssetData = ActionUtilityPrototype->GetUtilityBlueprintAsset();
96   Если (IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(BlutilityAssetData.AssetClassPath.ToString()))
98     Вызывает EditorErrors.NewPage(LOCTEXT("ScriptedActions", "Scripted Actions"))
99     Объявляет — TSharedRef<FTokenizedMessage> ErrorMessage = EditorErrors.Error();
100     Вызывает ErrorMessage->AddToken(FAssetNameToken::Create(BlutilityAssetData.GetObjectPathString(), FText::FromString(BlutilityAssetData.GetObjectPathString())))
101     Вызывает ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("NeedsToBeUpdated", "needs to be re-saved and possibly upgraded.")))
```

<a id="sym-1012908"></a>

## FBlutilityLevelEditorExtensions::RegisterMenus::__anoncdb706b80102::__anoncdb706b80202::__anoncdb706b80302

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.cpp, строка 82 · function

```
FBlutilityLevelEditorExtensions::RegisterMenus::__anoncdb706b80102::__anoncdb706b80202::__anoncdb706b80302(TSoftClassPtr<UObject> ClassPtr)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [ActorClass]
82 Возвращает ActorClass->IsChildOf(ClassPtr.Get())
```

<a id="sym-1012909"></a>

## FBlutilityLevelEditorExtensions::RemoveHooks

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.cpp, строка 138 · function

```
void FBlutilityLevelEditorExtensions::RemoveHooks()
```

AST · строки 138–144

```
141 Вызывает UToolMenus::UnRegisterStartupCallback("FBlutilityLevelEditorExtensions")
143 Вызывает UToolMenus::UnregisterOwner("FBlutilityLevelEditorExtensions")
```

<a id="sym-1012910"></a>

## FBlutilityLevelEditorExtensions::InstallHooks

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.h, строка 9 · prototype

```
void FBlutilityLevelEditorExtensions::InstallHooks()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012904)

<a id="sym-1012911"></a>

## FBlutilityLevelEditorExtensions::RegisterMenus

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.h, строка 10 · prototype

```
void FBlutilityLevelEditorExtensions::RegisterMenus()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012905)

<a id="sym-1012912"></a>

## FBlutilityLevelEditorExtensions::RemoveHooks

Source/Editor/Blutility/Private/BlutilityLevelEditorExtensions.h, строка 11 · prototype

```
void FBlutilityLevelEditorExtensions::RemoveHooks()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012909)

<a id="sym-1012913"></a>

## BlutilityUtil::FAssetPropertyTagAliases::Get

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 88 · function

```
FAssetPropertyTagAliases & BlutilityUtil::FAssetPropertyTagAliases::Get()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static FAssetPropertyTagAliases Singleton;
91 Возвращает Singleton
```

<a id="sym-1012914"></a>

## BlutilityUtil::FAssetPropertyTagAliases::GetSourceTagFromAlias

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 95 · function

```
FName BlutilityUtil::FAssetPropertyTagAliases::GetSourceTagFromAlias(const FAssetData & InAssetData,const FName InAlias)
```

AST · строки 95–135

```
97 Объявляет — TSharedPtr<TMap<FName, FName>>& AliasToSourceTagMapping = ClassToAliasTagsMapping.FindOrAdd(InAssetData.AssetClassPath);
99 Если (!AliasToSourceTagMapping.IsValid())
101   Объявляет — static const FName NAME_DisplayName(TEXT("DisplayName"));
103   Записывает в AliasToSourceTagMapping значение MakeShared<TMap<FName, FName>>()
105   Объявляет — UClass* AssetClass = InAssetData.GetClass();
106   Если (AssetClass)
108     Объявляет — TMap<FName, UObject::FAssetRegistryTagMetadata> AssetTagMetaData;
109     Вызывает AssetClass->GetDefaultObject()->GetAssetRegistryTagMetadata(AssetTagMetaData)
111     Перебор — for (const auto& AssetTagMetaDataPair : AssetTagMetaData)
113       Если (!AssetTagMetaDataPair.Value.DisplayName.IsEmpty())
115         Объявляет — const FName DisplayName = MakeObjectNameFromDisplayLabel(AssetTagMetaDataPair.Value.DisplayName.ToString(), NAME_None);
116         Вызывает AliasToSourceTagMapping->Add(DisplayName, AssetTagMetaDataPair.Key)
120     Перебор — for (const auto& KeyValuePair : InAssetData.TagsAndValues)
122       Если (FProperty* Field = FindFProperty<FProperty>(AssetClass, KeyValuePair.Key))
124         Если (Field->HasMetaData(NAME_DisplayName))
126           Объявляет — const FName DisplayName = MakeObjectNameFromDisplayLabel(Field->GetMetaData(NAME_DisplayName), NAME_None);
127           Вызывает AliasToSourceTagMapping->Add(DisplayName, KeyValuePair.Key)
134 Возвращает AliasToSourceTagMapping.IsValid() ? AliasToSourceTagMapping->FindRef(InAlias) : NAME_None
```

<a id="sym-1012915"></a>

## BlutilityUtil::FTextFilterExpressionContext::FTextFilterExpressionContext

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 148 · function

```
BlutilityUtil::FTextFilterExpressionContext::FTextFilterExpressionContext()
```

AST · строки 148–160

```
149 Инициализирует — : AssetPtr(nullptr) , bIncludeClassName(true) , bIncludeAssetPath(false) , bIncludeCollectionNames(true) , NameKeyName("Name") , PathKeyName("Path") , ClassKeyName("Class") , TypeKeyName("Type") , CollectionKeyName("Collection") , TagKeyName("Tag")
159 Пустое тело функции.
```

<a id="sym-1012916"></a>

## BlutilityUtil::FTextFilterExpressionContext::SetAsset

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 162 · function

```
void BlutilityUtil::FTextFilterExpressionContext::SetAsset(FAssetFilterTypePtr InAsset)
```

AST · строки 162–180

```
164 Записывает в AssetPtr значение InAsset
166 Если (bIncludeAssetPath)
169   Вызывает AssetPtr->PackageName.AppendString(AssetFullPath)
170   Вызывает AssetFullPath.ParseIntoArray(AssetSplitPath, TEXT("/"))
171   Вызывает AssetFullPath.ToUpperInline()
173   Если (bIncludeClassName)
176     Вызывает AssetPtr->GetExportTextName(AssetExportTextName)
177     Вызывает AssetExportTextName.ToUpperInline()
```

<a id="sym-1012917"></a>

## BlutilityUtil::FTextFilterExpressionContext::GetAsset

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 182 · function

```
const FAssetData * BlutilityUtil::FTextFilterExpressionContext::GetAsset() const
```

AST · строки 182–182

```
182 Возвращает AssetPtr
```

<a id="sym-1012918"></a>

## BlutilityUtil::FTextFilterExpressionContext::ClearAsset

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 184 · function

```
void BlutilityUtil::FTextFilterExpressionContext::ClearAsset()
```

AST · строки 184–191

```
186 Записывает в AssetPtr значение nullptr
187 Вызывает AssetFullPath.Reset()
188 Вызывает AssetExportTextName.Reset()
189 Вызывает AssetSplitPath.Reset()
190 Вызывает AssetCollectionNames.Reset()
```

<a id="sym-1012919"></a>

## BlutilityUtil::FTextFilterExpressionContext::SetIncludeClassName

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 193 · function

```
void BlutilityUtil::FTextFilterExpressionContext::SetIncludeClassName(const bool InIncludeClassName)
```

Выполняет присваивание bIncludeClassName из InIncludeClassName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в bIncludeClassName значение InIncludeClassName
```

<a id="sym-1012920"></a>

## BlutilityUtil::FTextFilterExpressionContext::GetIncludeClassName

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 198 · function

```
bool BlutilityUtil::FTextFilterExpressionContext::GetIncludeClassName() const
```

AST · строки 198–201

```
200 Возвращает bIncludeClassName
```

<a id="sym-1012921"></a>

## BlutilityUtil::FTextFilterExpressionContext::SetIncludeAssetPath

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 203 · function

```
void BlutilityUtil::FTextFilterExpressionContext::SetIncludeAssetPath(const bool InIncludeAssetPath)
```

Выполняет присваивание bIncludeAssetPath из InIncludeAssetPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в bIncludeAssetPath значение InIncludeAssetPath
```

<a id="sym-1012922"></a>

## BlutilityUtil::FTextFilterExpressionContext::GetIncludeAssetPath

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 208 · function

```
bool BlutilityUtil::FTextFilterExpressionContext::GetIncludeAssetPath() const
```

AST · строки 208–211

```
210 Возвращает bIncludeAssetPath
```

<a id="sym-1012923"></a>

## BlutilityUtil::FTextFilterExpressionContext::SetIncludeCollectionNames

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 213 · function

```
void BlutilityUtil::FTextFilterExpressionContext::SetIncludeCollectionNames(const bool InIncludeCollectionNames)
```

Выполняет присваивание bIncludeCollectionNames из InIncludeCollectionNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в bIncludeCollectionNames значение InIncludeCollectionNames
```

<a id="sym-1012924"></a>

## BlutilityUtil::FTextFilterExpressionContext::GetIncludeCollectionNames

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 218 · function

```
bool BlutilityUtil::FTextFilterExpressionContext::GetIncludeCollectionNames() const
```

AST · строки 218–221

```
220 Возвращает bIncludeCollectionNames
```

<a id="sym-1012925"></a>

## BlutilityUtil::FTextFilterExpressionContext::TestBasicStringExpression

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 223 · function

```
bool BlutilityUtil::FTextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 223–275

```
225 Если (InValue.CompareName(AssetPtr->AssetName, InTextComparisonMode))
227   Возвращает true
230 Если (bIncludeAssetPath)
232   Если (InValue.CompareFString(AssetFullPath, InTextComparisonMode))
234     Возвращает true
237   Перебор — for (const FString& AssetPathPart : AssetSplitPath)
239     Если (InValue.CompareFString(AssetPathPart, InTextComparisonMode))
241       Возвращает true
246 Если (bIncludeClassName)
248   Если (InValue.CompareFString(AssetPtr->AssetClassPath.ToString(), InTextComparisonMode))
250     Возвращает true
254 Если (bIncludeClassName && bIncludeAssetPath)
257   Если (InValue.CompareFString(AssetExportTextName, InTextComparisonMode))
259     Возвращает true
263 Если (bIncludeCollectionNames)
265   Перебор — for (const FName& AssetCollectionName : AssetCollectionNames)
267     Если (InValue.CompareName(AssetCollectionName, InTextComparisonMode))
269       Возвращает true
274 Возвращает false
```

<a id="sym-1012926"></a>

## BlutilityUtil::FTextFilterExpressionContext::TestComplexExpression

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 277 · function

```
bool BlutilityUtil::FTextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 277–379

```
280 Если (InKey == NameKeyName)
283   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
285     Возвращает false
288   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(AssetPtr->AssetName, InValue, InTextComparisonMode);
289   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
293 Если (InKey == PathKeyName)
296   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
298     Возвращает false
302   Объявляет — bool bIsMatch = false;
303   Если (InTextComparisonMode == ETextFilterTextComparisonMode::Partial)
305     Записывает в bIsMatch значение TextFilterUtils::TestBasicStringExpression(AssetPtr->GetObjectPathString(), InValue, InTextComparisonMode)
307   Иначе
309     Записывает в bIsMatch значение TextFilterUtils::TestBasicStringExpression(AssetPtr->GetObjectPathString(), InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(AssetPtr->PackageName, InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(AssetPtr->PackagePath, InValue, InTextComparisonMode)
313   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
317 Если (InKey == ClassKeyName || InKey == TypeKeyName)
320   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
322     Возвращает false
325   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(AssetPtr->AssetClassPath.ToString(), InValue, InTextComparisonMode);
326   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
330 Если (InKey == CollectionKeyName || InKey == TagKeyName)
333   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
335     Возвращает false
338   Объявляет — bool bFoundMatch = false;
339   Перебор — for (const FName& AssetCollectionName : AssetCollectionNames)
341     Если (TextFilterUtils::TestBasicStringExpression(AssetCollectionName, InValue, InTextComparisonMode))
343       Записывает в bFoundMatch значение true
344       Выходит из ближайшего цикла или switch — break;
348   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bFoundMatch : !bFoundMatch
353 Объявляет — auto GetMetaDataValue = [this, &InKey](FString& OutMetaDataValue) -> bool { // Check for a literal key if (AssetPtr->GetTagValue(InKey, OutMetaDataValue)) { return true; } // Check for an alias key const FName LiteralKey = FAssetPropertyTagAliases::Get().GetSourceTagFromAlias(*AssetPtr, InKey); if (!LiteralKey.IsNone() && AssetPtr->GetTagValue(LiteralKey, OutMetaDataValue)) { return true; } return false; };
371 Объявляет — FString MetaDataValue;
372 Если (GetMetaDataValue(MetaDataValue))
374   Возвращает TextFilterUtils::TestComplexExpression(MetaDataValue, InValue, InComparisonOperation, InTextComparisonMode)
378 Возвращает false
```

<a id="sym-1012927"></a>

## BlutilityUtil::FTextFilterExpressionContext::TestComplexExpression::__anon1528f1ee0102

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 354 · function

```
bool BlutilityUtil::FTextFilterExpressionContext::TestComplexExpression::__anon1528f1ee0102(FString& OutMetaDataValue)
```

Лямбда AST · строки 354–369

```
353 Захват лямбды — [this, &InKey]
356 Если (AssetPtr->GetTagValue(InKey, OutMetaDataValue))
358   Возвращает true
362 Объявляет — const FName LiteralKey = FAssetPropertyTagAliases::Get().GetSourceTagFromAlias(*AssetPtr, InKey);
363 Если (!LiteralKey.IsNone() && AssetPtr->GetTagValue(LiteralKey, OutMetaDataValue))
365   Возвращает true
368 Возвращает false
```

<a id="sym-1012928"></a>

## SFunctionParamDialog::SLATE_BEGIN_ARGS

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 419 · function

```
SFunctionParamDialog::SLATE_BEGIN_ARGS(SFunctionParamDialog)
```

AST · строки 419–419

```
419 Пустое тело функции.
```

<a id="sym-1012929"></a>

## SFunctionParamDialog::SLATE_ARGUMENT

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 422 · function

```
SFunctionParamDialog::SLATE_ARGUMENT(FText,OkButtonText)
```

Границы Ctags · строки 422–542

```
431 Записывает в bOKPressed значение false
434 Объявляет — FDetailsViewArgs DetailsViewArgs;
436 Записывает в DetailsViewArgs.bAllowSearch значение false
437 Записывает в DetailsViewArgs.bHideSelectionTip значение true
438 Записывает в DetailsViewArgs.bLockable значение false
439 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
440 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
441 Записывает в DetailsViewArgs.bShowOptions значение false
442 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
443 Записывает в DetailsViewArgs.bShowObjectLabel значение false
444 Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение true
445 Записывает в DetailsViewArgs.bShowScrollBar значение false
448 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
450 Записывает в StructureViewArgs.bShowObjects значение true
451 Записывает в StructureViewArgs.bShowAssets значение true
452 Записывает в StructureViewArgs.bShowClasses значение true
453 Записывает в StructureViewArgs.bShowInterfaces значение true
456 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
457 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, InStructOnScope);
460 Вызывает StructureDetailsView->GetDetailsView()->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([HiddenPropertyName](const FPropertyAndParent& InPropertyAndParent) { if (InPropertyAndParent.Property.GetFName() == HiddenPropertyName) { return false; } if (InPropertyAndParent.Property.HasAnyPropertyFlags(CPF_Parm)) { return true; } for (const FProperty* Parent : InPropertyAndParent.ParentProperties) { if (Parent->HasAnyPropertyFlags(CPF_Parm)) { return true; } } return false; }))
483 Вызывает StructureDetailsView->GetDetailsView()->ForceRefresh()
485 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) +SScrollBox::Slot() [ StructureDetailsView->GetWidget().ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(16.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text(InArgs._OkButtonText) .ToolTipText(InArgs._OkButtonTooltipText) .OnClicked_Lambda([this, InParentWindow, InArgs]() { if(InParentWindow.IsValid()) { InParentWindow.Pin()->RequestDestroyWindow(); } bOKPressed = true; return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(SButton) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([InParentWindow]() { if(InParentWindow.IsValid()) { InParentWindow.Pin()->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-1012930"></a>

## SFunctionParamDialog::SLATE_ARGUMENT::__anon1528f1ee0202

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 461 · function

```
SFunctionParamDialog::SLATE_ARGUMENT::__anon1528f1ee0202(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 461–481

```
460 Захват лямбды — [HiddenPropertyName]
462 Если (InPropertyAndParent.Property.GetFName() == HiddenPropertyName)
464   Возвращает false
467 Если (InPropertyAndParent.Property.HasAnyPropertyFlags(CPF_Parm))
469   Возвращает true
472 Перебор — for (const FProperty* Parent : InPropertyAndParent.ParentProperties)
474   Если (Parent->HasAnyPropertyFlags(CPF_Parm))
476     Возвращает true
480 Возвращает false
```

<a id="sym-1012931"></a>

## SFunctionParamDialog::SLATE_ARGUMENT::__anon1528f1ee0302

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 514 · function

```
SFunctionParamDialog::SLATE_ARGUMENT::__anon1528f1ee0302()
```

Лямбда AST · строки 514–521

```
513 Захват лямбды — [this, InParentWindow, InArgs]
515 Если (InParentWindow.IsValid())
517   Вызывает InParentWindow.Pin()->RequestDestroyWindow()
519 Записывает в bOKPressed значение true
520 Возвращает FReply::Handled()
```

<a id="sym-1012932"></a>

## SFunctionParamDialog::SLATE_ARGUMENT::__anon1528f1ee0402

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 531 · function

```
SFunctionParamDialog::SLATE_ARGUMENT::__anon1528f1ee0402()
```

Лямбда AST · строки 531–537

```
530 Захват лямбды — [InParentWindow]
532 Если (InParentWindow.IsValid())
534   Вызывает InParentWindow.Pin()->RequestDestroyWindow()
536 Возвращает FReply::Handled()
```

<a id="sym-1012933"></a>

## FBlutilityMenuExtensions::GetBlutilityClasses

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 547 · function

```
void FBlutilityMenuExtensions::GetBlutilityClasses(TArray<FAssetData> & OutAssets,FTopLevelAssetPath InClassName)
```

AST · строки 547–638

```
549 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
550 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
553 Объявляет — TArray<FTopLevelAssetPath> BaseNames;
554 Вызывает BaseNames.Add(InClassName)
555 Объявляет — TSet<FTopLevelAssetPath> DerivedClasses;
556 Вызывает AssetRegistry.GetDerivedClassNames(BaseNames, TSet<FTopLevelAssetPath>(), DerivedClasses)
559 Объявляет — FARFilter Filter;
560 Вызывает Filter.ClassPaths.Add(UEditorUtilityBlueprint::StaticClass()->GetClassPathName())
561 Записывает в Filter.bRecursiveClasses значение true
562 Записывает в Filter.bRecursivePaths значение true
564 Объявляет — TArray<FAssetData> AssetList;
565 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
568 Перебор — for (const FAssetData& Asset : AssetList)
571   Объявляет — const EClassFlags BPFlags = static_cast<EClassFlags>(Asset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags));
572   Если (EnumHasAnyFlags(BPFlags, CLASS_Abstract | CLASS_Deprecated))
574     Переходит к следующей итерации — continue;
577   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = Asset.TagsAndValues.FindTag(FBlueprintTags::GeneratedClassPath);
578   Если (Result.IsSet())
581     Объявляет — const FString& AssetPath = FPackageName::LongPackageNameToFilename(Asset.PackagePath.ToString());
582     Если (FPaths::IsUnderDirectory(AssetPath, FPaths::GameDevelopersDir()))
584       Если (!FPaths::IsUnderDirectory(AssetPath, FPaths::GameUserDeveloperDir()))
586         Переходит к следующей итерации — continue;
590     Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(Result.GetValue()));
592     Если (DerivedClasses.Contains(ClassObjectPath))
594       Вызывает OutAssets.Add(Asset)
599 Объявляет — const UEditorUtilityWidgetProjectSettings* EditorUtilitySettings = GetDefault<UEditorUtilityWidgetProjectSettings>();
601 Если (EditorUtilitySettings->bSearchGeneratedClassesForScriptedActions)
603   Объявляет — auto FilterAssets = [&AssetRegistry, &OutAssets](const FNamePermissionList& PermissionList) { FARFilter GeneratedFilter; GeneratedFilter.ClassPaths.Add(UBlueprintGeneratedClass::StaticClass()->GetClassPathName()); GeneratedFilter.bRecursiveClasses = true; GeneratedFilter.bRecursivePaths = true; TArray<FAssetData> GeneratedAssetList; AssetRegistry.GetAssets(GeneratedFilter, GeneratedAssetList); for (const FAssetData& Asset : GeneratedAssetList) { // Abstract or deprecated blutilities should not be included. const EClassFlags BPFlags = static_cast<EClassFlags>(Asset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags)); if (EnumHasAnyFlags(BPFlags, CLASS_Abstract | CLASS_Deprecated)) { continue; } if (PermissionList.PassesFilter(FName(Asset.GetObjectPathString()))) { OutAssets.Add(Asset); } } };
629   Если (InClassName == UAssetActionUtility::StaticClass()->GetClassPathName())
631     Вызывает FilterAssets(EditorUtilitySettings->GetAllowedEditorUtilityAssetActions())
633   Иначе
633     Если (InClassName == UActorActionUtility::StaticClass()->GetClassPathName())
635       Вызывает FilterAssets(EditorUtilitySettings->GetAllowedEditorUtilityActorActions())
```

<a id="sym-1012934"></a>

## FBlutilityMenuExtensions::GetBlutilityClasses::__anon1528f1ee0502

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 604 · function

```
FBlutilityMenuExtensions::GetBlutilityClasses::__anon1528f1ee0502(const FNamePermissionList& PermissionList)
```

Лямбда AST · строки 604–627

```
603 Захват лямбды — [&AssetRegistry, &OutAssets]
605 Объявляет — FARFilter GeneratedFilter;
606 Вызывает GeneratedFilter.ClassPaths.Add(UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
607 Записывает в GeneratedFilter.bRecursiveClasses значение true
608 Записывает в GeneratedFilter.bRecursivePaths значение true
610 Объявляет — TArray<FAssetData> GeneratedAssetList;
611 Вызывает AssetRegistry.GetAssets(GeneratedFilter, GeneratedAssetList)
613 Перебор — for (const FAssetData& Asset : GeneratedAssetList)
616   Объявляет — const EClassFlags BPFlags = static_cast<EClassFlags>(Asset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags));
617   Если (EnumHasAnyFlags(BPFlags, CLASS_Abstract | CLASS_Deprecated))
619     Переходит к следующей итерации — continue;
622   Если (PermissionList.PassesFilter(FName(Asset.GetObjectPathString())))
624     Вызывает OutAssets.Add(Asset)
```

<a id="sym-1012935"></a>

## FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 640 · function

```
void FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu(FToolMenuSection & InSection,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const TArray<AActor * > SelectedSupportedActors)
```

AST · строки 640–658

```
642 Вызывает CreateBlutilityActionsMenu<AActor*>(InSection, Utils, "ScriptedActorActions", LOCTEXT("ScriptedActorActions", "Scripted Actor Actions"), LOCTEXT("ScriptedActorActionsTooltip", "Scripted actions available for the selected actors"), [](const FProperty* Property) -> bool { if (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(Property)) { return ObjectProperty->PropertyClass == AActor::StaticClass(); } return false; }, SelectedSupportedActors, "Actors.ScripterActorActions" )
```

<a id="sym-1012936"></a>

## FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu::__anon1528f1ee0602

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 647 · function

```
bool FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu::__anon1528f1ee0602(const FProperty* Property)
```

Лямбда AST · строки 647–654

```
646 Захват лямбды — []
648 Если (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(Property))
650   Возвращает ObjectProperty->PropertyClass == AActor::StaticClass()
653 Возвращает false
```

<a id="sym-1012937"></a>

## FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 660 · function

```
void FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu(FToolMenuSection & InSection,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const TArray<FAssetData> SelectedSupportedAssets)
```

AST · строки 660–680

```
662 Вызывает CreateBlutilityActionsMenu<FAssetData>(InSection, Utils, "ScriptedAssetActions", LOCTEXT("ScriptedAssetActions", "Scripted Asset Actions"), LOCTEXT("ScriptedAssetActionsTooltip", "Scripted actions available for the selected assets"), [](const FProperty* Property) -> bool { const FFieldClass* ClassOfProperty = Property->GetClass(); if (ClassOfProperty == FStructProperty::StaticClass()) { const FStructProperty* StructProperty = CastField<const FStructProperty>(Property); return StructProperty->Struct->GetName() == TEXT("AssetData"); } return false; }, SelectedSupportedAssets, "Actors.ScripterActorActions" )
```

<a id="sym-1012938"></a>

## FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu::__anon1528f1ee0702

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 667 · function

```
bool FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu::__anon1528f1ee0702(const FProperty* Property)
```

Лямбда AST · строки 667–676

```
666 Захват лямбды — []
668 Объявляет — const FFieldClass* ClassOfProperty = Property->GetClass();
669 Если (ClassOfProperty == FStructProperty::StaticClass())
671   Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(Property);
672   Возвращает StructProperty->Struct->GetName() == TEXT("AssetData")
675 Возвращает false
```

<a id="sym-1012939"></a>

## FBlutilityMenuExtensions::CreateObjectBlutilityActionsMenu

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 682 · function

```
void FBlutilityMenuExtensions::CreateObjectBlutilityActionsMenu(FMenuBuilder & MenuBuilder,const FMenuParams & MenuParams,const FObjectActionParams & ObjectActionParams)
```

AST · строки 682–702

```
687 Если (MenuParams.bAsSubMenu)
689   Вызывает CreateBlutilityActionsMenu<UObject*>(MenuBuilder, ObjectActionParams.Utils, MenuParams.Label, MenuParams.ToolTip, ObjectActionParams.IsValidPropertyFunc, ObjectActionParams.Objects, MenuParams.IconName )
698 Иначе
700   Вызывает CreateBlulityActionsSection<UObject*>(MenuBuilder, ObjectActionParams)
```

<a id="sym-1012940"></a>

## FBlutilityMenuExtensions::OpenEditorForUtility

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 704 · function

```
void FBlutilityMenuExtensions::OpenEditorForUtility(const FFunctionAndUtil & FunctionAndUtil)
```

AST · строки 704–722

```
707 Если (UBlueprint* Blueprint = Cast<UBlueprint>(Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass()->ClassGeneratedBy))
709   Если (IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, true))
711     Вызывает check(AssetEditor->GetEditorName() == TEXT("BlueprintEditor"))
712     Объявляет — IBlueprintEditor* BlueprintEditor = static_cast<IBlueprintEditor*>(AssetEditor);
713     Вызывает BlueprintEditor->JumpToHyperlink(FunctionAndUtil.GetFunction(), false)
715   Иначе
717     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
718     Объявляет — TSharedRef<IBlueprintEditor> BlueprintEditor = BlueprintEditorModule.CreateBlueprintEditor(EToolkitMode::Standalone, TSharedPtr<IToolkitHost>(), Blueprint, false);
719     Вызывает BlueprintEditor->JumpToHyperlink(FunctionAndUtil.GetFunction(), false)
```

<a id="sym-1012941"></a>

## FBlutilityMenuExtensions::ExtractFunctions

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 724 · function

```
void FBlutilityMenuExtensions::ExtractFunctions(const TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> & Utils,TMap<FString,TArray<FFunctionAndUtil>> & OutCategoryFunctions)
```

AST · строки 724–744

```
727 Перебор — for (TPair<TSharedRef<FAssetActionUtilityPrototype>, TSet<int32>> UtilitySelectionPair : Utils)
729   Объявляет — const TSharedRef<FAssetActionUtilityPrototype>& Util = UtilitySelectionPair.Key;
731   Объявляет — TArray<FBlutilityFunctionData> FunctionDatas = Util->GetCallableFunctions();
732   Перебор — for (const FBlutilityFunctionData& FunctionData : FunctionDatas)
734     Объявляет — TArray<FFunctionAndUtil>& Functions = OutCategoryFunctions.FindOrAdd(FunctionData.Category);
735     Вызывает Functions.AddUnique(FFunctionAndUtil(FunctionData, Util, UtilitySelectionPair.Value))
739 Перебор — for (TPair<FString, TArray<FFunctionAndUtil>>& CategoryFunctionPair : OutCategoryFunctions)
742   Вызывает CategoryFunctionPair.Value.Sort([](const FFunctionAndUtil& A, const FFunctionAndUtil& B) { return A.FunctionData.Name.LexicalLess(B.FunctionData.Name); })
```

<a id="sym-1012942"></a>

## FBlutilityMenuExtensions::ExtractFunctions::__anon1528f1ee0802

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 742 · function

```
FBlutilityMenuExtensions::ExtractFunctions::__anon1528f1ee0802(const FFunctionAndUtil& A, const FFunctionAndUtil& B)
```

Лямбда AST · строки 742–742

```
742 Захват лямбды — []
742 Возвращает A.FunctionData.Name.LexicalLess(B.FunctionData.Name)
```

<a id="sym-1012943"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 747 · function

```
void FBlutilityMenuExtensions::CreateBlutilityActionsMenu(FMenuBuilder & MenuBuilder,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const FText & MenuLabel,const FText & MenuToolTip,TFunction<bool (const FProperty * Property)> IsValidPropertyType,const TArray<SelectionType> Selection,const FName & IconName)
```

AST · строки 747–969

```
749 Объявляет — TMap<FString, TArray<FFunctionAndUtil>> CategoryFunctions;
750 Вызывает ExtractFunctions(Utils, CategoryFunctions)
752 Объявляет — auto AddFunctionEntries = [Selection, IsValidPropertyType](const TArray<FFunctionAndUtil>& FunctionUtils) { BlutilityUtil::FTextFilterExpressionContext TextFilterContext; FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex); TArray<FMenuEntryParams> GeneratedMenuEntryParams; for (const FFunctionAndUtil& FunctionAndUtil : FunctionUtils) { bool PassesFilterCondition = true; bool bShowInMenu = true; FString FilterFailureMessage; if constexpr ( std::is_same_v<FAssetData, SelectionType> ) { TArray<FAssetActionSupportCondition> Conditions = FunctionAndUtil.Util->GetAssetActionSupportConditions(); for (const FAssetActionSupportCondition& Condition : Conditions) { TextFilterExpressionEvaluator.SetFilterText(FText::FromString(Condition.Filter)); for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; TextFilterContext.SetAsset(&SelectedAsset); if (!TextFilterExpressionEvaluator.TestTextFilter(TextFilterContext)) { PassesFilterCondition = false; FilterFailureMessage = Condition.FailureReason; break; } } if (!PassesFilterCondition) { bShowInMenu = Condition.bShowInMenuIfFilterFails; break; } } } if (!PassesFilterCondition && !bShowInMenu) { continue; } FText TooltipText; if (FunctionAndUtil.Util->GetUtilityBlueprintAsset().AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName()) { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltip", "{0}\n\n(Click to execute)"), FunctionAndUtil.FunctionData.TooltipText); } else if (FilterFailureMessage.IsEmpty()) { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltipFormat", "{0}\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText); } else { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltipWithErrorFormat", "{0}\n\n({1})\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText, FText::FromString(FilterFailureMessage)); } FMenuEntryParams MenuEntryParams; MenuEntryParams.LabelOverride = FunctionAndUtil.FunctionData.NameText; MenuEntryParams.ToolTipOverride = TooltipText; MenuEntryParams.IconOverride = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x"); MenuEntryParams.DirectActions = FUIAction(FExecuteAction::CreateLambda([FunctionAndUtil, Selection, IsValidPropertyType] { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { OpenEditorForUtility(FunctionAndUtil); } else { // We dont run this on the CDO, as bad things could occur! UObject* TempObject = NewObject<UObject>(GetTransientPackage(), Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass()); TempObject->AddToRoot(); // Some Blutility actions might run GC so the TempObject needs to be rooted to avoid getting destroyed UFunction* Function = FunctionAndUtil.GetFunction(); if (Function->NumParms > 0) { // Create a parameter struct and fill in defaults TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function); FProperty* FirstParamProperty = nullptr; int32 ParameterIndex = 0; for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It) { FString Defaults; if (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults)) { It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None); } // Check to see if the first parameter matches the selection object type, in that case we can directly forward the selection to it if (ParameterIndex == 0 && IsValidPropertyType(*It)) { FirstParamProperty = *It; } ++ParameterIndex; } bool bApply = true; if (!FirstParamProperty || ParameterIndex > 1) { // pop up a dialog to input params to the function TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false); TSharedPtr<SFunctionParamDialog> Dialog; Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText())); GEditor->EditorAddModalWindow(Window); bApply = Dialog->bOKPressed; } if (bApply) { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; const bool bForwardUserSelection = FirstParamProperty != nullptr; if (bForwardUserSelection) { // For each user-select asset forward the selection object into the function first's parameter (if it matches) const FString Path = FirstParamProperty->GetPathName(Function); // Ensure we only process selection objects that are valid for this function/utility for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; FirstParamProperty->CopySingleValue(FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset); TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } else { // User is expected to manage the asset selection on its own TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } } else { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; TempObject->ProcessEvent(Function, nullptr); } TempObject->RemoveFromRoot(); } }), FCanExecuteAction::CreateLambda([PassesFilterCondition]() { return PassesFilterCondition; }) ); GeneratedMenuEntryParams.Emplace(MenuEntryParams); } return GeneratedMenuEntryParams; };
925 Если (CategoryFunctions.Num() > 0)
927   Вызывает MenuBuilder.AddSubMenu( MenuLabel, MenuToolTip, FNewMenuDelegate::CreateLambda([CategoryFunctions, AddFunctionEntries](FMenuBuilder& InMenuBuilder) { TArray<FString> CategoryNames; CategoryFunctions.GenerateKeyArray(CategoryNames); CategoryNames.Remove(FString()); CategoryNames.Sort(); // Add functions belong to the same category to a sub-menu for (const FString& CategoryName : CategoryNames) { const TArray<FMenuEntryParams> GeneratedMenuEntries = AddFunctionEntries(CategoryFunctions.FindChecked(CategoryName)); if (GeneratedMenuEntries.Num() > 0) { InMenuBuilder.AddSubMenu(FText::FromString(CategoryName), FText::FromString(CategoryName), FNewMenuDelegate::CreateLambda([GeneratedMenuEntries](FMenuBuilder& InSubMenuBuilder) { for (const FMenuEntryParams& MenuParams : GeneratedMenuEntries) { InSubMenuBuilder.AddMenuEntry(MenuParams); } }) ); } } // Non-categorized functions const TArray<FFunctionAndUtil>* DefaultCategoryFunctionsPtr = CategoryFunctions.Find(FString()); if (DefaultCategoryFunctionsPtr) { for (const FMenuEntryParams& MenuParams : AddFunctionEntries(*DefaultCategoryFunctionsPtr)) { InMenuBuilder.AddMenuEntry(MenuParams); } } }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), IconName) )
```

<a id="sym-1012944"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0902

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 753 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0902(const TArray<FFunctionAndUtil>& FunctionUtils)
```

Лямбда AST · строки 753–922

```
752 Захват лямбды — [Selection, IsValidPropertyType]
754 Объявляет — BlutilityUtil::FTextFilterExpressionContext TextFilterContext;
756 Объявляет — FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex);
757 Объявляет — TArray<FMenuEntryParams> GeneratedMenuEntryParams;
758 Перебор — for (const FFunctionAndUtil& FunctionAndUtil : FunctionUtils)
760   Объявляет — bool PassesFilterCondition = true;
761   Объявляет — bool bShowInMenu = true;
762   Объявляет — FString FilterFailureMessage;
764   Если ( std::is_same_v<FAssetData, SelectionType> )
766     Объявляет — TArray<FAssetActionSupportCondition> Conditions = FunctionAndUtil.Util->GetAssetActionSupportConditions();
768     Перебор — for (const FAssetActionSupportCondition& Condition : Conditions)
770       Вызывает TextFilterExpressionEvaluator.SetFilterText(FText::FromString(Condition.Filter))
772       Перебор — for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices)
774         Объявляет — const auto SelectedAsset = Selection[SelectionIndex];
775         Вызывает TextFilterContext.SetAsset(&SelectedAsset)
776         Если (!TextFilterExpressionEvaluator.TestTextFilter(TextFilterContext))
778           Записывает в PassesFilterCondition значение false
779           Записывает в FilterFailureMessage значение Condition.FailureReason
780           Выходит из ближайшего цикла или switch — break;
784       Если (!PassesFilterCondition)
786         Записывает в bShowInMenu значение Condition.bShowInMenuIfFilterFails
787         Выходит из ближайшего цикла или switch — break;
792   Если (!PassesFilterCondition && !bShowInMenu)
794     Переходит к следующей итерации — continue;
797   Объявляет — FText TooltipText;
799   Если (FunctionAndUtil.Util->GetUtilityBlueprintAsset().AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
801     Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltip", "{0}\n\n(Click to execute)"), FunctionAndUtil.FunctionData.TooltipText)
803   Иначе
803     Если (FilterFailureMessage.IsEmpty())
805       Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltipFormat", "{0}\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText)
807     Иначе
809       Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltipWithErrorFormat", "{0}\n\n({1})\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText, FText::FromString(FilterFailureMessage))
812   Объявляет — FMenuEntryParams MenuEntryParams;
813   Записывает в MenuEntryParams.LabelOverride значение FunctionAndUtil.FunctionData.NameText
814   Записывает в MenuEntryParams.ToolTipOverride значение TooltipText
815   Записывает в MenuEntryParams.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
816   Записывает в MenuEntryParams.DirectActions значение FUIAction(FExecuteAction::CreateLambda([FunctionAndUtil, Selection, IsValidPropertyType] { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { OpenEditorForUtility(FunctionAndUtil); } else { // We dont run this on the CDO, as bad things could occur! UObject* TempObject = NewObject<UObject>(GetTransientPackage(), Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass()); TempObject->AddToRoot(); // Some Blutility actions might run GC so the TempObject needs to be rooted to avoid getting destroyed UFunction* Function = FunctionAndUtil.GetFunction(); if (Function->NumParms > 0) { // Create a parameter struct and fill in defaults TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function); FProperty* FirstParamProperty = nullptr; int32 ParameterIndex = 0; for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It) { FString Defaults; if (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults)) { It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None); } // Check to see if the first parameter matches the selection object type, in that case we can directly forward the selection to it if (ParameterIndex == 0 && IsValidPropertyType(*It)) { FirstParamProperty = *It; } ++ParameterIndex; } bool bApply = true; if (!FirstParamProperty || ParameterIndex > 1) { // pop up a dialog to input params to the function TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false); TSharedPtr<SFunctionParamDialog> Dialog; Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText())); GEditor->EditorAddModalWindow(Window); bApply = Dialog->bOKPressed; } if (bApply) { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; const bool bForwardUserSelection = FirstParamProperty != nullptr; if (bForwardUserSelection) { // For each user-select asset forward the selection object into the function first's parameter (if it matches) const FString Path = FirstParamProperty->GetPathName(Function); // Ensure we only process selection objects that are valid for this function/utility for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; FirstParamProperty->CopySingleValue(FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset); TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } else { // User is expected to manage the asset selection on its own TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } } else { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; TempObject->ProcessEvent(Function, nullptr); } TempObject->RemoveFromRoot(); } }), FCanExecuteAction::CreateLambda([PassesFilterCondition]() { return PassesFilterCondition; }) )
918   Вызывает GeneratedMenuEntryParams.Emplace(MenuEntryParams)
921 Возвращает GeneratedMenuEntryParams
```

<a id="sym-1012945"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0902::__anon1528f1ee0a02

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 817 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0902::__anon1528f1ee0a02
```

Лямбда AST · строки 817–911

```
816 Захват лямбды — [FunctionAndUtil, Selection, IsValidPropertyType]
818 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
820   Вызывает OpenEditorForUtility(FunctionAndUtil)
822 Иначе
825   Объявляет — UObject* TempObject = NewObject<UObject>(GetTransientPackage(), Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass());
826   Вызывает TempObject->AddToRoot()
828   Объявляет — UFunction* Function = FunctionAndUtil.GetFunction();
830   Если (Function->NumParms > 0)
833     Объявляет — TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function);
835     Объявляет — FProperty* FirstParamProperty = nullptr;
837     Объявляет — int32 ParameterIndex = 0;
838     Цикл — for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It)
840       Объявляет — FString Defaults;
841       Если (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults))
843         Вызывает It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None)
847       Если (ParameterIndex == 0 && IsValidPropertyType(*It))
849         Записывает в FirstParamProperty значение *It
852       Операция — ++ParameterIndex
855     Объявляет — bool bApply = true;
857     Если (!FirstParamProperty || ParameterIndex > 1)
860       Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false);
866       Объявляет — TSharedPtr<SFunctionParamDialog> Dialog;
867       Вызывает Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText()))
872       Вызывает GEditor->EditorAddModalWindow(Window)
873       Записывает в bApply значение Dialog->bOKPressed
877     Если (bApply)
879       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
880       Объявляет — FEditorScriptExecutionGuard ScriptGuard;
881       Объявляет — const bool bForwardUserSelection = FirstParamProperty != nullptr;
882       Если (bForwardUserSelection)
885         Объявляет — const FString Path = FirstParamProperty->GetPathName(Function);
888         Перебор — for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices)
890           Объявляет — const auto SelectedAsset = Selection[SelectionIndex];
891           Вызывает FirstParamProperty->CopySingleValue(FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset)
892           Вызывает TempObject->ProcessEvent(Function, FuncParams->GetStructMemory())
895       Иначе
898         Вызывает TempObject->ProcessEvent(Function, FuncParams->GetStructMemory())
902   Иначе
904     Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
905     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
906     Вызывает TempObject->ProcessEvent(Function, nullptr)
909   Вызывает TempObject->RemoveFromRoot()
```

<a id="sym-1012946"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0902::__anon1528f1ee0b02

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 913 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0902::__anon1528f1ee0b02()
```

Лямбда AST · строки 913–915

```
912 Захват лямбды — [PassesFilterCondition]
914 Возвращает PassesFilterCondition
```

<a id="sym-1012947"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0c02

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 931 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0c02(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 931–964

```
930 Захват лямбды — [CategoryFunctions, AddFunctionEntries]
932 Объявляет — TArray<FString> CategoryNames;
933 Вызывает CategoryFunctions.GenerateKeyArray(CategoryNames)
934 Вызывает CategoryNames.Remove(FString())
935 Вызывает CategoryNames.Sort()
938 Перебор — for (const FString& CategoryName : CategoryNames)
940   Объявляет — const TArray<FMenuEntryParams> GeneratedMenuEntries = AddFunctionEntries(CategoryFunctions.FindChecked(CategoryName));
941   Если (GeneratedMenuEntries.Num() > 0)
943     Вызывает InMenuBuilder.AddSubMenu(FText::FromString(CategoryName), FText::FromString(CategoryName), FNewMenuDelegate::CreateLambda([GeneratedMenuEntries](FMenuBuilder& InSubMenuBuilder) { for (const FMenuEntryParams& MenuParams : GeneratedMenuEntries) { InSubMenuBuilder.AddMenuEntry(MenuParams); } }) )
956 Объявляет — const TArray<FFunctionAndUtil>* DefaultCategoryFunctionsPtr = CategoryFunctions.Find(FString());
957 Если (DefaultCategoryFunctionsPtr)
959   Перебор — for (const FMenuEntryParams& MenuParams : AddFunctionEntries(*DefaultCategoryFunctionsPtr))
961     Вызывает InMenuBuilder.AddMenuEntry(MenuParams)
```

<a id="sym-1012948"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0c02::__anon1528f1ee0d02

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 945 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee0c02::__anon1528f1ee0d02(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 945–950

```
944 Захват лямбды — [GeneratedMenuEntries]
946 Перебор — for (const FMenuEntryParams& MenuParams : GeneratedMenuEntries)
948   Вызывает InSubMenuBuilder.AddMenuEntry(MenuParams)
```

<a id="sym-1012949"></a>

## FBlutilityMenuExtensions::CreateBlulityActionsSection

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 972 · function

```
void FBlutilityMenuExtensions::CreateBlulityActionsSection(FMenuBuilder & InMenuBuilder,const FObjectActionParams & InObjectActionParams)
```

AST · строки 972–1190

```
974 Объявляет — TMap<FString, TArray<FFunctionAndUtil>> CategoryFunctions;
975 Вызывает ExtractFunctions(InObjectActionParams.Utils, CategoryFunctions)
977 Объявляет — auto AddFunctionEntries = [Selection = InObjectActionParams.Objects, IsValidPropertyType = InObjectActionParams.IsValidPropertyFunc]( const TArray<FFunctionAndUtil>& FunctionUtils) { BlutilityUtil::FTextFilterExpressionContext TextFilterContext; FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex); TArray<FMenuEntryParams> GeneratedMenuEntryParams; for (const FFunctionAndUtil& FunctionAndUtil : FunctionUtils) { bool PassesFilterCondition = true; bool bShowInMenu = true; FString FilterFailureMessage; if constexpr ( std::is_same_v<FAssetData, SelectionType> ) { TArray<FAssetActionSupportCondition> Conditions = FunctionAndUtil.Util->GetAssetActionSupportConditions(); for (const FAssetActionSupportCondition& Condition : Conditions) { TextFilterExpressionEvaluator.SetFilterText(FText::FromString(Condition.Filter)); for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Cast<SelectionType>(Selection[SelectionIndex]); TextFilterContext.SetAsset(&SelectedAsset); if (!TextFilterExpressionEvaluator.TestTextFilter(TextFilterContext)) { PassesFilterCondition = false; FilterFailureMessage = Condition.FailureReason; break; } } if (!PassesFilterCondition) { bShowInMenu = Condition.bShowInMenuIfFilterFails; break; } } } if (!PassesFilterCondition && !bShowInMenu) { continue; } FText TooltipText; if (FunctionAndUtil.Util->GetUtilityBlueprintAsset().AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName()) { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltip", "{0}\n\n(Click to execute)"), FunctionAndUtil.FunctionData.TooltipText); } else if (FilterFailureMessage.IsEmpty()) { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltipFormat", "{0}\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText); } else { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltipWithErrorFormat", "{0}\n\n({1})\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText, FText::FromString(FilterFailureMessage)); } FMenuEntryParams MenuEntryParams; MenuEntryParams.LabelOverride = FunctionAndUtil.FunctionData.NameText; MenuEntryParams.ToolTipOverride = TooltipText; MenuEntryParams.IconOverride = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x"); MenuEntryParams.DirectActions = FUIAction(FExecuteAction::CreateLambda([FunctionAndUtil, Selection, IsValidPropertyType] { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { OpenEditorForUtility(FunctionAndUtil); } else { // We dont run this on the CDO, as bad things could occur! UObject* UtilityObject = Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset()); UFunction* Function = FunctionAndUtil.GetFunction(); if (UtilityObject && Function) { UObject* TempObject = NewObject<UObject>(GetTransientPackage(), UtilityObject->GetClass()); TempObject->AddToRoot(); // Some Blutility actions might run GC so the TempObject needs to be rooted to avoid getting destroyed if (Function->NumParms > 0) { // Create a parameter struct and fill in defaults TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function); FProperty* FirstParamProperty = nullptr; int32 ParameterIndex = 0; for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It) { FString Defaults; if (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults)) { It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None); } // Check to see if the first parameter matches the selection object type, in that case we can directly forward the selection to it if (ParameterIndex == 0 && IsValidPropertyType(*It)) { FirstParamProperty = *It; } ++ParameterIndex; } bool bApply = true; if (!FirstParamProperty || ParameterIndex > 1) { // pop up a dialog to input params to the function TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false); TSharedPtr<SFunctionParamDialog> Dialog; Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText())); GEditor->EditorAddModalWindow(Window); bApply = Dialog->bOKPressed; } if (bApply) { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; const bool bForwardUserSelection = FirstParamProperty != nullptr; if (bForwardUserSelection) { // For each user-select asset forward the selection object into the function first's parameter (if it matches) const FString Path = FirstParamProperty->GetPathName(Function); // Ensure we only process selection objects that are valid for this function/utility for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; FirstParamProperty->CopySingleValue( FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset); TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } else { // User is expected to manage the asset selection on its own TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } } else { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; TempObject->ProcessEvent(Function, nullptr); } TempObject->RemoveFromRoot(); } } }), FCanExecuteAction::CreateLambda([PassesFilterCondition]() { return PassesFilterCondition; }) ); GeneratedMenuEntryParams.Emplace(MenuEntryParams); } return GeneratedMenuEntryParams; };
1154 Если (CategoryFunctions.Num() > 0)
1156   Объявляет — TArray<FString> CategoryNames;
1157   Вызывает CategoryFunctions.GenerateKeyArray(CategoryNames)
1158   Вызывает CategoryNames.Remove(FString())
1159   Вызывает CategoryNames.Sort()
1161   Перебор — for (const FString& CategoryName : CategoryNames)
1163     Объявляет — const TArray<FMenuEntryParams> GeneratedMenuEntries = AddFunctionEntries(CategoryFunctions.FindChecked(CategoryName));
1164     Если (!GeneratedMenuEntries.IsEmpty())
1166       Вызывает InMenuBuilder.BeginSection(*CategoryName, FText::FromString(CategoryName))
1168       Перебор — for (const FMenuEntryParams& MenuParams : GeneratedMenuEntries)
1170         Вызывает InMenuBuilder.AddMenuEntry(MenuParams)
1173       Вызывает InMenuBuilder.EndSection()
1178   Если (const TArray<FFunctionAndUtil>* DefaultCategoryFunctionsPtr = CategoryFunctions.Find(FString()))
1180     Объявляет — const TArray<FMenuEntryParams> GeneratedMenuEntries = AddFunctionEntries(*DefaultCategoryFunctionsPtr);
1181     Если (!GeneratedMenuEntries.IsEmpty())
1183       Перебор — for (const FMenuEntryParams& MenuParams : GeneratedMenuEntries)
1185         Вызывает InMenuBuilder.AddMenuEntry(MenuParams)
```

<a id="sym-1012950"></a>

## FBlutilityMenuExtensions::CreateBlulityActionsSection::__anon1528f1ee0e02

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 979 · function

```
FBlutilityMenuExtensions::CreateBlulityActionsSection::__anon1528f1ee0e02( const TArray<FFunctionAndUtil>& FunctionUtils)
```

Лямбда AST · строки 979–1151

```
977 Захват лямбды — [Selection = InObjectActionParams.Objects, IsValidPropertyType = InObjectActionParams.IsValidPropertyFunc]
980 Объявляет — BlutilityUtil::FTextFilterExpressionContext TextFilterContext;
982 Объявляет — FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex);
983 Объявляет — TArray<FMenuEntryParams> GeneratedMenuEntryParams;
984 Перебор — for (const FFunctionAndUtil& FunctionAndUtil : FunctionUtils)
986   Объявляет — bool PassesFilterCondition = true;
987   Объявляет — bool bShowInMenu = true;
988   Объявляет — FString FilterFailureMessage;
990   Если ( std::is_same_v<FAssetData, SelectionType> )
992     Объявляет — TArray<FAssetActionSupportCondition> Conditions = FunctionAndUtil.Util->GetAssetActionSupportConditions();
994     Перебор — for (const FAssetActionSupportCondition& Condition : Conditions)
996       Вызывает TextFilterExpressionEvaluator.SetFilterText(FText::FromString(Condition.Filter))
998       Перебор — for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices)
1000         Объявляет — const auto SelectedAsset = Cast<SelectionType>(Selection[SelectionIndex]);
1001         Вызывает TextFilterContext.SetAsset(&SelectedAsset)
1002         Если (!TextFilterExpressionEvaluator.TestTextFilter(TextFilterContext))
1004           Записывает в PassesFilterCondition значение false
1005           Записывает в FilterFailureMessage значение Condition.FailureReason
1006           Выходит из ближайшего цикла или switch — break;
1010       Если (!PassesFilterCondition)
1012         Записывает в bShowInMenu значение Condition.bShowInMenuIfFilterFails
1013         Выходит из ближайшего цикла или switch — break;
1018   Если (!PassesFilterCondition && !bShowInMenu)
1020     Переходит к следующей итерации — continue;
1023   Объявляет — FText TooltipText;
1025   Если (FunctionAndUtil.Util->GetUtilityBlueprintAsset().AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
1027     Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltip", "{0}\n\n(Click to execute)"), FunctionAndUtil.FunctionData.TooltipText)
1029   Иначе
1029     Если (FilterFailureMessage.IsEmpty())
1031       Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltipFormat", "{0}\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText)
1033     Иначе
1035       Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltipWithErrorFormat", "{0}\n\n({1})\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText, FText::FromString(FilterFailureMessage))
1038   Объявляет — FMenuEntryParams MenuEntryParams;
1039   Записывает в MenuEntryParams.LabelOverride значение FunctionAndUtil.FunctionData.NameText
1040   Записывает в MenuEntryParams.ToolTipOverride значение TooltipText
1041   Записывает в MenuEntryParams.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
1042   Записывает в MenuEntryParams.DirectActions значение FUIAction(FExecuteAction::CreateLambda([FunctionAndUtil, Selection, IsValidPropertyType] { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { OpenEditorForUtility(FunctionAndUtil); } else { // We dont run this on the CDO, as bad things could occur! UObject* UtilityObject = Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset()); UFunction* Function = FunctionAndUtil.GetFunction(); if (UtilityObject && Function) { UObject* TempObject = NewObject<UObject>(GetTransientPackage(), UtilityObject->GetClass()); TempObject->AddToRoot(); // Some Blutility actions might run GC so the TempObject needs to be rooted to avoid getting destroyed if (Function->NumParms > 0) { // Create a parameter struct and fill in defaults TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function); FProperty* FirstParamProperty = nullptr; int32 ParameterIndex = 0; for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It) { FString Defaults; if (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults)) { It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None); } // Check to see if the first parameter matches the selection object type, in that case we can directly forward the selection to it if (ParameterIndex == 0 && IsValidPropertyType(*It)) { FirstParamProperty = *It; } ++ParameterIndex; } bool bApply = true; if (!FirstParamProperty || ParameterIndex > 1) { // pop up a dialog to input params to the function TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false); TSharedPtr<SFunctionParamDialog> Dialog; Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText())); GEditor->EditorAddModalWindow(Window); bApply = Dialog->bOKPressed; } if (bApply) { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; const bool bForwardUserSelection = FirstParamProperty != nullptr; if (bForwardUserSelection) { // For each user-select asset forward the selection object into the function first's parameter (if it matches) const FString Path = FirstParamProperty->GetPathName(Function); // Ensure we only process selection objects that are valid for this function/utility for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; FirstParamProperty->CopySingleValue( FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset); TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } else { // User is expected to manage the asset selection on its own TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } } else { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; TempObject->ProcessEvent(Function, nullptr); } TempObject->RemoveFromRoot(); } } }), FCanExecuteAction::CreateLambda([PassesFilterCondition]() { return PassesFilterCondition; }) )
1147   Вызывает GeneratedMenuEntryParams.Emplace(MenuEntryParams)
1150 Возвращает GeneratedMenuEntryParams
```

<a id="sym-1012951"></a>

## FBlutilityMenuExtensions::CreateBlulityActionsSection::__anon1528f1ee0e02::__anon1528f1ee0f02

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1043 · function

```
FBlutilityMenuExtensions::CreateBlulityActionsSection::__anon1528f1ee0e02::__anon1528f1ee0f02
```

Лямбда AST · строки 1043–1140

```
1042 Захват лямбды — [FunctionAndUtil, Selection, IsValidPropertyType]
1044 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1046   Вызывает OpenEditorForUtility(FunctionAndUtil)
1048 Иначе
1051   Объявляет — UObject* UtilityObject = Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset());
1052   Объявляет — UFunction* Function = FunctionAndUtil.GetFunction();
1053   Если (UtilityObject && Function)
1055     Объявляет — UObject* TempObject = NewObject<UObject>(GetTransientPackage(), UtilityObject->GetClass());
1056     Вызывает TempObject->AddToRoot()
1058     Если (Function->NumParms > 0)
1061       Объявляет — TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function);
1063       Объявляет — FProperty* FirstParamProperty = nullptr;
1065       Объявляет — int32 ParameterIndex = 0;
1066       Цикл — for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It)
1068         Объявляет — FString Defaults;
1069         Если (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults))
1071           Вызывает It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None)
1075         Если (ParameterIndex == 0 && IsValidPropertyType(*It))
1077           Записывает в FirstParamProperty значение *It
1080         Операция — ++ParameterIndex
1083       Объявляет — bool bApply = true;
1085       Если (!FirstParamProperty || ParameterIndex > 1)
1088         Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false);
1094         Объявляет — TSharedPtr<SFunctionParamDialog> Dialog;
1095         Вызывает Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText()))
1100         Вызывает GEditor->EditorAddModalWindow(Window)
1101         Записывает в bApply значение Dialog->bOKPressed
1104       Если (bApply)
1106         Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
1107         Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1108         Объявляет — const bool bForwardUserSelection = FirstParamProperty != nullptr;
1109         Если (bForwardUserSelection)
1112           Объявляет — const FString Path = FirstParamProperty->GetPathName(Function);
1115           Перебор — for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices)
1117             Объявляет — const auto SelectedAsset = Selection[SelectionIndex];
1118             Вызывает FirstParamProperty->CopySingleValue( FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset)
1120             Вызывает TempObject->ProcessEvent(Function, FuncParams->GetStructMemory())
1123         Иначе
1126           Вызывает TempObject->ProcessEvent(Function, FuncParams->GetStructMemory())
1130     Иначе
1132       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
1133       Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1134       Вызывает TempObject->ProcessEvent(Function, nullptr)
1137     Вызывает TempObject->RemoveFromRoot()
```

<a id="sym-1012952"></a>

## FBlutilityMenuExtensions::CreateBlulityActionsSection::__anon1528f1ee0e02::__anon1528f1ee1002

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1142 · function

```
FBlutilityMenuExtensions::CreateBlulityActionsSection::__anon1528f1ee0e02::__anon1528f1ee1002()
```

Лямбда AST · строки 1142–1144

```
1141 Захват лямбды — [PassesFilterCondition]
1143 Возвращает PassesFilterCondition
```

<a id="sym-1012953"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1193 · function

```
void FBlutilityMenuExtensions::CreateBlutilityActionsMenu(FToolMenuSection & InSection,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const FName & MenuName,const FText & MenuLabel,const FText & MenuToolTip,TFunction<bool (const FProperty * Property)> IsValidPropertyType,const TArray<SelectionType> Selection,const FName & IconName)
```

AST · строки 1193–1426

```
1195 Объявляет — TMap<FString, TArray<FFunctionAndUtil>> CategoryFunctions;
1196 Вызывает ExtractFunctions(Utils, CategoryFunctions)
1198 Объявляет — auto AddFunctionEntries = [Selection, IsValidPropertyType](const TArray<FFunctionAndUtil>& FunctionUtils) -> TArray<FToolMenuEntry> { BlutilityUtil::FTextFilterExpressionContext TextFilterContext; FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex); TArray<FToolMenuEntry> GeneratedMenuEntries; for (const FFunctionAndUtil& FunctionAndUtil : FunctionUtils) { bool PassesFilterCondition = true; bool bShowInMenu = true; FString FilterFailureMessage; if constexpr ( std::is_same_v<FAssetData, SelectionType> ) { TArray<FAssetActionSupportCondition> Conditions = FunctionAndUtil.Util->GetAssetActionSupportConditions(); for (const FAssetActionSupportCondition& Condition : Conditions) { TextFilterExpressionEvaluator.SetFilterText(FText::FromString(Condition.Filter)); for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; TextFilterContext.SetAsset(&SelectedAsset); if (!TextFilterExpressionEvaluator.TestTextFilter(TextFilterContext)) { PassesFilterCondition = false; FilterFailureMessage = Condition.FailureReason; break; } } if (!PassesFilterCondition) { bShowInMenu = Condition.bShowInMenuIfFilterFails; break; } } } if (!PassesFilterCondition && !bShowInMenu) { continue; } FText TooltipText; if (FunctionAndUtil.Util->GetUtilityBlueprintAsset().AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName()) { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltip", "{0}\n\n(Click to execute)"), FunctionAndUtil.FunctionData.TooltipText); } else if (FilterFailureMessage.IsEmpty()) { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltipFormat", "{0}\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText); } else { TooltipText = FText::Format(LOCTEXT("AssetUtilTooltipWithErrorFormat", "{0}\n\n({1})\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText, FText::FromString(FilterFailureMessage)); } FExecuteAction ExecuteAction = FExecuteAction::CreateLambda([FunctionAndUtil, Selection, IsValidPropertyType] { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { OpenEditorForUtility(FunctionAndUtil); } else { // We dont run this on the CDO, as bad things could occur! UObject* TempObject = NewObject<UObject>(GetTransientPackage(), Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass()); TempObject->AddToRoot(); // Some Blutility actions might run GC so the TempObject needs to be rooted to avoid getting destroyed UFunction* Function = FunctionAndUtil.GetFunction(); if (Function->NumParms > 0) { // Create a parameter struct and fill in defaults TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function); FProperty* FirstParamProperty = nullptr; int32 ParameterIndex = 0; for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It) { FString Defaults; if (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults)) { It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None); } // Check to see if the first parameter matches the selection object type, in that case we can directly forward the selection to it if (ParameterIndex == 0 && IsValidPropertyType(*It)) { FirstParamProperty = *It; } ++ParameterIndex; } bool bApply = true; if (!FirstParamProperty || ParameterIndex > 1) { // pop up a dialog to input params to the function TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false); TSharedPtr<SFunctionParamDialog> Dialog; Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText())); GEditor->EditorAddModalWindow(Window); bApply = Dialog->bOKPressed; } if (bApply) { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; const bool bForwardUserSelection = FirstParamProperty != nullptr; if (bForwardUserSelection) { // For each user-select asset forward the selection object into the function first's parameter (if it matches) const FString Path = FirstParamProperty->GetPathName(Function); // Ensure we only process selection objects that are valid for this function/utility for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; FirstParamProperty->CopySingleValue(FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset); TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } else { // User is expected to manage the asset selection on its own TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } } else { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; TempObject->ProcessEvent(Function, nullptr); } TempObject->RemoveFromRoot(); } }); FCanExecuteAction CanExecuteAction = FCanExecuteAction::CreateLambda([PassesFilterCondition]() { return PassesFilterCondition; }); FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( FunctionAndUtil.FunctionData.Name, FunctionAndUtil.FunctionData.NameText, TooltipText, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x"), FUIAction(ExecuteAction, CanExecuteAction) ); GeneratedMenuEntries.Emplace(MenuEntry); } return GeneratedMenuEntries; };
1376 Если (CategoryFunctions.Num() > 0)
1378   Вызывает InSection.AddSubMenu( MenuName, MenuLabel, MenuToolTip, FNewToolMenuDelegate::CreateLambda([CategoryFunctions, AddFunctionEntries](UToolMenu* InMenu) { TArray<FString> CategoryNames; CategoryFunctions.GenerateKeyArray(CategoryNames); CategoryNames.Remove(FString()); CategoryNames.Sort(); FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None); // Add functions belong to the same category to a sub-menu for (const FString& CategoryName : CategoryNames) { const TArray<FToolMenuEntry> GeneratedMenuEntries = AddFunctionEntries(CategoryFunctions.FindChecked(CategoryName)); if (GeneratedMenuEntries.Num() > 0) { UnnamedSection.AddSubMenu( NAME_None, FText::FromString(CategoryName), FText::FromString(CategoryName), FNewToolMenuDelegate::CreateLambda([GeneratedMenuEntries](UToolMenu* InCategorySubMenu) { for (const FToolMenuEntry& MenuEntry : GeneratedMenuEntries) { InCategorySubMenu->AddMenuEntry(NAME_None, MenuEntry); } } )); } } // Non-categorized functions const TArray<FFunctionAndUtil>* DefaultCategoryFunctionsPtr = CategoryFunctions.Find(FString()); if (DefaultCategoryFunctionsPtr) { for (const FToolMenuEntry& MenuEntry : AddFunctionEntries(*DefaultCategoryFunctionsPtr)) { InMenu->AddMenuEntry(NAME_None, MenuEntry); } } }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), IconName) )
```

<a id="sym-1012954"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1102

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1199 · function

```
TArray<FToolMenuEntry> FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1102(const TArray<FFunctionAndUtil>& FunctionUtils)
```

Лямбда AST · строки 1199–1373

```
1198 Захват лямбды — [Selection, IsValidPropertyType]
1200 Объявляет — BlutilityUtil::FTextFilterExpressionContext TextFilterContext;
1202 Объявляет — FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex);
1203 Объявляет — TArray<FToolMenuEntry> GeneratedMenuEntries;
1205 Перебор — for (const FFunctionAndUtil& FunctionAndUtil : FunctionUtils)
1207   Объявляет — bool PassesFilterCondition = true;
1208   Объявляет — bool bShowInMenu = true;
1209   Объявляет — FString FilterFailureMessage;
1211   Если ( std::is_same_v<FAssetData, SelectionType> )
1213     Объявляет — TArray<FAssetActionSupportCondition> Conditions = FunctionAndUtil.Util->GetAssetActionSupportConditions();
1215     Перебор — for (const FAssetActionSupportCondition& Condition : Conditions)
1217       Вызывает TextFilterExpressionEvaluator.SetFilterText(FText::FromString(Condition.Filter))
1219       Перебор — for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices)
1221         Объявляет — const auto SelectedAsset = Selection[SelectionIndex];
1222         Вызывает TextFilterContext.SetAsset(&SelectedAsset)
1223         Если (!TextFilterExpressionEvaluator.TestTextFilter(TextFilterContext))
1225           Записывает в PassesFilterCondition значение false
1226           Записывает в FilterFailureMessage значение Condition.FailureReason
1227           Выходит из ближайшего цикла или switch — break;
1231       Если (!PassesFilterCondition)
1233         Записывает в bShowInMenu значение Condition.bShowInMenuIfFilterFails
1234         Выходит из ближайшего цикла или switch — break;
1239   Если (!PassesFilterCondition && !bShowInMenu)
1241     Переходит к следующей итерации — continue;
1244   Объявляет — FText TooltipText;
1246   Если (FunctionAndUtil.Util->GetUtilityBlueprintAsset().AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
1248     Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltip", "{0}\n\n(Click to execute)"), FunctionAndUtil.FunctionData.TooltipText)
1250   Иначе
1250     Если (FilterFailureMessage.IsEmpty())
1252       Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltipFormat", "{0}\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText)
1254     Иначе
1256       Записывает в TooltipText значение FText::Format(LOCTEXT("AssetUtilTooltipWithErrorFormat", "{0}\n\n({1})\n\n(Shift-click to edit script)"), FunctionAndUtil.FunctionData.TooltipText, FText::FromString(FilterFailureMessage))
1259   Объявляет — FExecuteAction ExecuteAction = FExecuteAction::CreateLambda([FunctionAndUtil, Selection, IsValidPropertyType] { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { OpenEditorForUtility(FunctionAndUtil); } else { // We dont run this on the CDO, as bad things could occur! UObject* TempObject = NewObject<UObject>(GetTransientPackage(), Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass()); TempObject->AddToRoot(); // Some Blutility actions might run GC so the TempObject needs to be rooted to avoid getting destroyed UFunction* Function = FunctionAndUtil.GetFunction(); if (Function->NumParms > 0) { // Create a parameter struct and fill in defaults TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function); FProperty* FirstParamProperty = nullptr; int32 ParameterIndex = 0; for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It) { FString Defaults; if (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults)) { It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None); } // Check to see if the first parameter matches the selection object type, in that case we can directly forward the selection to it if (ParameterIndex == 0 && IsValidPropertyType(*It)) { FirstParamProperty = *It; } ++ParameterIndex; } bool bApply = true; if (!FirstParamProperty || ParameterIndex > 1) { // pop up a dialog to input params to the function TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false); TSharedPtr<SFunctionParamDialog> Dialog; Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText())); GEditor->EditorAddModalWindow(Window); bApply = Dialog->bOKPressed; } if (bApply) { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; const bool bForwardUserSelection = FirstParamProperty != nullptr; if (bForwardUserSelection) { // For each user-select asset forward the selection object into the function first's parameter (if it matches) const FString Path = FirstParamProperty->GetPathName(Function); // Ensure we only process selection objects that are valid for this function/utility for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices) { const auto SelectedAsset = Selection[SelectionIndex]; FirstParamProperty->CopySingleValue(FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset); TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } else { // User is expected to manage the asset selection on its own TempObject->ProcessEvent(Function, FuncParams->GetStructMemory()); } } } else { FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action")); FEditorScriptExecutionGuard ScriptGuard; TempObject->ProcessEvent(Function, nullptr); } TempObject->RemoveFromRoot(); } });
1356   Объявляет — FCanExecuteAction CanExecuteAction = FCanExecuteAction::CreateLambda([PassesFilterCondition]() { return PassesFilterCondition; });
1361   Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( FunctionAndUtil.FunctionData.Name, FunctionAndUtil.FunctionData.NameText, TooltipText, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x"), FUIAction(ExecuteAction, CanExecuteAction) );
1369   Вызывает GeneratedMenuEntries.Emplace(MenuEntry)
1372 Возвращает GeneratedMenuEntries
```

<a id="sym-1012955"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1102::__anon1528f1ee1202

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1260 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1102::__anon1528f1ee1202
```

Лямбда AST · строки 1260–1354

```
1259 Захват лямбды — [FunctionAndUtil, Selection, IsValidPropertyType]
1261 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1263   Вызывает OpenEditorForUtility(FunctionAndUtil)
1265 Иначе
1268   Объявляет — UObject* TempObject = NewObject<UObject>(GetTransientPackage(), Cast<UObject>(FunctionAndUtil.Util->LoadUtilityAsset())->GetClass());
1269   Вызывает TempObject->AddToRoot()
1271   Объявляет — UFunction* Function = FunctionAndUtil.GetFunction();
1273   Если (Function->NumParms > 0)
1276     Объявляет — TSharedRef<FStructOnScope> FuncParams = MakeShared<FStructOnScope>(Function);
1278     Объявляет — FProperty* FirstParamProperty = nullptr;
1280     Объявляет — int32 ParameterIndex = 0;
1281     Цикл — for (TFieldIterator<FProperty> It(Function); It&& It->HasAnyPropertyFlags(CPF_Parm); ++It)
1283       Объявляет — FString Defaults;
1284       Если (UEdGraphSchema_K2::FindFunctionParameterDefaultValue(Function, *It, Defaults))
1286         Вызывает It->ImportText_Direct(*Defaults, It->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), nullptr, PPF_None)
1290       Если (ParameterIndex == 0 && IsValidPropertyType(*It))
1292         Записывает в FirstParamProperty значение *It
1295       Операция — ++ParameterIndex
1298     Объявляет — bool bApply = true;
1300     Если (!FirstParamProperty || ParameterIndex > 1)
1303       Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(Function->GetDisplayNameText()) .ClientSize(FVector2D(400, 200)) .SupportsMinimize(false) .SupportsMaximize(false);
1309       Объявляет — TSharedPtr<SFunctionParamDialog> Dialog;
1310       Вызывает Window->SetContent( SAssignNew(Dialog, SFunctionParamDialog, Window, FuncParams, FirstParamProperty ? FirstParamProperty->GetFName() : NAME_None) .OkButtonText(LOCTEXT("OKButton", "OK")) .OkButtonTooltipText(Function->GetToolTipText()))
1315       Вызывает GEditor->EditorAddModalWindow(Window)
1316       Записывает в bApply значение Dialog->bOKPressed
1320     Если (bApply)
1322       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
1323       Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1324       Объявляет — const bool bForwardUserSelection = FirstParamProperty != nullptr;
1325       Если (bForwardUserSelection)
1328         Объявляет — const FString Path = FirstParamProperty->GetPathName(Function);
1331         Перебор — for (const int32& SelectionIndex : FunctionAndUtil.SelectionIndices)
1333           Объявляет — const auto SelectedAsset = Selection[SelectionIndex];
1334           Вызывает FirstParamProperty->CopySingleValue(FirstParamProperty->ContainerPtrToValuePtr<uint8>(FuncParams->GetStructMemory()), &SelectedAsset)
1335           Вызывает TempObject->ProcessEvent(Function, FuncParams->GetStructMemory())
1338       Иначе
1341         Вызывает TempObject->ProcessEvent(Function, FuncParams->GetStructMemory())
1345   Иначе
1347     Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
1348     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1349     Вызывает TempObject->ProcessEvent(Function, nullptr)
1352   Вызывает TempObject->RemoveFromRoot()
```

<a id="sym-1012956"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1102::__anon1528f1ee1302

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1357 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1102::__anon1528f1ee1302()
```

Лямбда AST · строки 1357–1359

```
1356 Захват лямбды — [PassesFilterCondition]
1358 Возвращает PassesFilterCondition
```

<a id="sym-1012957"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1402

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1383 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1402(UToolMenu* InMenu)
```

Лямбда AST · строки 1383–1421

```
1382 Захват лямбды — [CategoryFunctions, AddFunctionEntries]
1384 Объявляет — TArray<FString> CategoryNames;
1385 Вызывает CategoryFunctions.GenerateKeyArray(CategoryNames)
1386 Вызывает CategoryNames.Remove(FString())
1387 Вызывает CategoryNames.Sort()
1389 Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
1392 Перебор — for (const FString& CategoryName : CategoryNames)
1394   Объявляет — const TArray<FToolMenuEntry> GeneratedMenuEntries = AddFunctionEntries(CategoryFunctions.FindChecked(CategoryName));
1395   Если (GeneratedMenuEntries.Num() > 0)
1397     Вызывает UnnamedSection.AddSubMenu( NAME_None, FText::FromString(CategoryName), FText::FromString(CategoryName), FNewToolMenuDelegate::CreateLambda([GeneratedMenuEntries](UToolMenu* InCategorySubMenu) { for (const FToolMenuEntry& MenuEntry : GeneratedMenuEntries) { InCategorySubMenu->AddMenuEntry(NAME_None, MenuEntry); } } ))
1413 Объявляет — const TArray<FFunctionAndUtil>* DefaultCategoryFunctionsPtr = CategoryFunctions.Find(FString());
1414 Если (DefaultCategoryFunctionsPtr)
1416   Перебор — for (const FToolMenuEntry& MenuEntry : AddFunctionEntries(*DefaultCategoryFunctionsPtr))
1418     Вызывает InMenu->AddMenuEntry(NAME_None, MenuEntry)
```

<a id="sym-1012958"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1402::__anon1528f1ee1502

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1402 · function

```
FBlutilityMenuExtensions::CreateBlutilityActionsMenu::__anon1528f1ee1402::__anon1528f1ee1502(UToolMenu* InCategorySubMenu)
```

Лямбда AST · строки 1402–1407

```
1401 Захват лямбды — [GeneratedMenuEntries]
1403 Перебор — for (const FToolMenuEntry& MenuEntry : GeneratedMenuEntries)
1405   Вызывает InCategorySubMenu->AddMenuEntry(NAME_None, MenuEntry)
```

<a id="sym-1012959"></a>

## UEditorUtilityExtension::UEditorUtilityExtension

Source/Editor/Blutility/Private/BlutilityMenuExtensions.cpp, строка 1428 · function

```
UEditorUtilityExtension::UEditorUtilityExtension(const class FObjectInitializer & ObjectInitializer)
```

AST · строки 1428–1431

```
1429 Инициализирует — : Super(ObjectInitializer)
1430 Пустое тело функции.
```

<a id="sym-1012960"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 75 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorUtilityBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1012961"></a>

## FBlutilityModule::StartupModule

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 86 · function

```
void FBlutilityModule::StartupModule()
```

AST · строки 86–124

```
89 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
90 Записывает в EditorUtilityAssetCategory значение AssetTools.RegisterAdvancedAssetCategory(FName(TEXT("Editor Utilities")), LOCTEXT("EditorUtilitiesAssetCategory", "Editor Utilities"))
92 Вызывает FKismetCompilerContext::RegisterCompilerForBP(UEditorUtilityWidgetBlueprint::StaticClass(), &UWidgetBlueprint::GetCompilerForWidgetBP)
95 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
96 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
97 Вызывает KismetCompilerModule.GetCompilers().Add(UMGEditorModule.GetRegisteredCompiler())
98 Вызывает KismetCompilerModule.OverrideBPTypeForClass(AEditorUtilityActor::StaticClass(), UEditorUtilityBlueprint::StaticClass())
99 Вызывает KismetCompilerModule.OverrideBPTypeForClass(AEditorUtilityCamera::StaticClass(), UEditorUtilityBlueprint::StaticClass())
100 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UEditorUtilityObject::StaticClass(), UEditorUtilityBlueprint::StaticClass())
101 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UEditorFunctionLibrary::StaticClass(), UEditorUtilityBlueprint::StaticClass())
102 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UEditorUtilityWidget::StaticClass(), UEditorUtilityWidgetBlueprint::StaticClass())
104 Вызывает FBlutilityContentBrowserExtensions::InstallHooks()
105 Вызывает FBlutilityLevelEditorExtensions::InstallHooks()
106 Вызывает FBlutilityUMGEditorExtensions::InstallHooks()
108 Записывает в ScriptedEditorWidgetsGroup значение WorkspaceMenu::GetMenuStructure().GetToolsCategory()->AddGroup( LOCTEXT("WorkspaceMenu_EditorUtilityWidgetsGroup", "Editor Utility Widgets"), LOCTEXT("ScriptedEditorWidgetsGroupTooltipText", "Custom editor UI created with Blueprints or Python."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "WorkspaceMenu.AdditionalUI"), true)
114 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
115 Вызывает LevelEditorModule.OnTabManagerChanged().AddRaw(this, &FBlutilityModule::ReinitializeUIs)
116 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &FBlutilityModule::OnMapChanged)
117 Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.AddRaw(this, &FBlutilityModule::OnPrepareToCleanseEditorObject)
119 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
120 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FBlutilityModule::HandleAssetRemoved)
122 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
123 Вызывает PropertyModule.RegisterCustomClassLayout(UEditorUtilityWidgetProjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FEditorUtilityWidgetSettingsCustomization::MakeInstance))
```

<a id="sym-1012962"></a>

## FBlutilityModule::ReinitializeUIs

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 126 · function

```
void FBlutilityModule::ReinitializeUIs()
```

AST · строки 126–172

```
128 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
129 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
130 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
131 Объявляет — TArray<FSoftObjectPath> CorrectPaths;
132 Перебор — for (const FSoftObjectPath& BlueprintPath : EditorUtilitySubsystem->LoadedUIs)
134   Объявляет — UObject* BlueprintObject = BlueprintPath.TryLoad();
135   Если (BlueprintObject && IsValidChecked(BlueprintObject) && !BlueprintObject->IsUnreachable())
137     Объявляет — UEditorUtilityWidgetBlueprint* Blueprint = Cast<UEditorUtilityWidgetBlueprint>(BlueprintObject);
138     Если (Blueprint)
140       Если (Blueprint->GeneratedClass)
142         Объявляет — const UEditorUtilityWidget* CDO = Blueprint->GeneratedClass->GetDefaultObject<UEditorUtilityWidget>();
143         Объявляет — FName RegistrationName = FName(*(Blueprint->GetPathName() + LOCTEXT("ActiveTabSuffix", "_ActiveTab").ToString()));
144         Вызывает Blueprint->SetRegistrationName(RegistrationName)
145         Объявляет — FText DisplayName = Blueprint->GetTabDisplayName();
146         Если (LevelEditorTabManager && !LevelEditorTabManager->HasTabSpawner(RegistrationName))
148           Вызывает LevelEditorTabManager->RegisterTabSpawner(RegistrationName, FOnSpawnTab::CreateUObject(Blueprint, &UEditorUtilityWidgetBlueprint::SpawnEditorUITab)) .SetDisplayName(DisplayName) .SetGroup(GetMenuGroup().ToSharedRef())
151           Вызывает CorrectPaths.Add(BlueprintPath)
154       Иначе
156         Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "No generated class for: %ls", *BlueprintPath.ToString())
159     Иначе
161       Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Expected object of class EditorUtilityWidgetBlueprint: %ls", *BlueprintPath.ToString())
164   Иначе
166     Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Could not load: %ls", *BlueprintPath.ToString())
170 Записывает в EditorUtilitySubsystem->LoadedUIs значение CorrectPaths
171 Вызывает EditorUtilitySubsystem->SaveConfig()
```

<a id="sym-1012963"></a>

## FBlutilityModule::OnMapChanged

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 174 · function

```
void FBlutilityModule::OnMapChanged(UWorld * InWorld,EMapChangeType MapChangeType)
```

AST · строки 174–197

```
176 Перебор — for (const FSoftObjectPath& LoadedUI : GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->LoadedUIs)
178   Объявляет — UEditorUtilityWidgetBlueprint* LoadedEditorUtilityBlueprint = Cast<UEditorUtilityWidgetBlueprint>(LoadedUI.ResolveObject());
179   Если (LoadedEditorUtilityBlueprint)
181     Объявляет — UEditorUtilityWidget* CreatedWidget = LoadedEditorUtilityBlueprint->GetCreatedWidget();
182     Если (CreatedWidget)
184       Если (MapChangeType == EMapChangeType::TearDownWorld)
186         Вызывает CreatedWidget->Rename(*CreatedWidget->GetName(), GetTransientPackage())
188       Иначе
188         Если (MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap)
190           Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
191           Вызывает check(World)
192           Вызывает CreatedWidget->Rename(*CreatedWidget->GetName(), World)
```

<a id="sym-1012964"></a>

## FBlutilityModule::ShutdownModule

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 199 · function

```
void FBlutilityModule::ShutdownModule()
```

AST · строки 199–216

```
201 Если (!UObjectInitialized())
203   Завершает вызов без значения
207 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
208 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
209 Вызывает KismetCompilerModule.GetCompilers().Remove(UMGEditorModule.GetRegisteredCompiler())
211 Вызывает FBlutilityLevelEditorExtensions::RemoveHooks()
212 Вызывает FBlutilityContentBrowserExtensions::RemoveHooks()
213 Вызывает FBlutilityUMGEditorExtensions::RemoveHooks()
215 Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.RemoveAll(this)
```

<a id="sym-1012965"></a>

## FBlutilityModule::IsEditorUtilityBlueprint

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 218 · function

```
bool FBlutilityModule::IsEditorUtilityBlueprint(const UBlueprint * Blueprint) const
```

AST · строки 218–250

```
220 Объявляет — const UClass* BPClass = Blueprint ? Blueprint->GetClass() : nullptr;
221 Объявляет — const bool bIsExplicitEditorUtility = BPClass && ( BPClass->IsChildOf( UEditorUtilityBlueprint::StaticClass() ) || BPClass->IsChildOf( UEditorUtilityWidgetBlueprint::StaticClass() ) || IsEditorOnlyObject(BPClass) );
226 Если ( bIsExplicitEditorUtility )
228   Возвращает true
230 Иначе
236   Объявляет — const UClass* NativeParent = FBlueprintEditorUtils::GetNativeParent(Blueprint);
237   Если (NativeParent && IsEditorOnlyObject(NativeParent))
239     Если (NativeParent->IsChildOf(AActor::StaticClass()))
241       Если (const AActor* NativeCDO = Cast<AActor>(NativeParent->GetDefaultObject(false)))
243         Возвращает !NativeCDO->IsEditorOnlyLoadedInPIE()
246     Возвращает true
249 Возвращает false
```

<a id="sym-1012966"></a>

## FBlutilityModule::GetMenuGroup

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 252 · function

```
TSharedPtr<class FWorkspaceItem> FBlutilityModule::GetMenuGroup() const
```

AST · строки 252–255

```
254 Возвращает ScriptedEditorWidgetsGroup
```

<a id="sym-1012967"></a>

## FBlutilityModule::GetAssetCategories

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 257 · function

```
TConstArrayView<FAssetCategoryPath> FBlutilityModule::GetAssetCategories() const
```

AST · строки 257–263

```
259 Объявляет — static const TArray<FAssetCategoryPath, TFixedAllocator<1>> Categories = { FAssetCategoryPath(LOCTEXT("EditorUtilities", "Editor Utilities")) };
262 Возвращает Categories
```

<a id="sym-1012968"></a>

## FBlutilityModule::AddLoadedScriptUI

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 265 · function

```
void FBlutilityModule::AddLoadedScriptUI(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

AST · строки 265–270

```
267 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
268 Вызывает EditorUtilitySubsystem->LoadedUIs.AddUnique(InBlueprint)
269 Вызывает EditorUtilitySubsystem->SaveConfig()
```

<a id="sym-1012969"></a>

## FBlutilityModule::RemoveLoadedScriptUI

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 272 · function

```
void FBlutilityModule::RemoveLoadedScriptUI(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

AST · строки 272–277

```
274 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
275 Вызывает EditorUtilitySubsystem->LoadedUIs.Remove(InBlueprint)
276 Вызывает EditorUtilitySubsystem->SaveConfig()
```

<a id="sym-1012970"></a>

## FBlutilityModule::AddReferencedObjects

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 281 · function

```
void FBlutilityModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 281–283

```
282 Пустое тело функции.
```

<a id="sym-1012971"></a>

## FBlutilityModule::GetReferencerName

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 284 · function

```
FString FBlutilityModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBlutilityModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает TEXT("FBlutilityModule")
```

<a id="sym-1012972"></a>

## FBlutilityModule::OnPrepareToCleanseEditorObject

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 289 · function

```
void FBlutilityModule::OnPrepareToCleanseEditorObject(UObject * InObject)
```

AST · строки 289–322

```
292 Объявляет — TArray<UObject*> EditorUtilityInstances;
293 Вызывает ForEachObjectOfClass(UEditorUtilityWidget::StaticClass(), [&EditorUtilityInstances](UObject* InEditorUtilityInstance) { EditorUtilityInstances.Add(InEditorUtilityInstance); })
297 Вызывает ForEachObjectOfClass(UDEPRECATED_GlobalEditorUtilityBase::StaticClass(), [&EditorUtilityInstances](UObject* InEditorUtilityInstance) { EditorUtilityInstances.Add(InEditorUtilityInstance); })
302 Если (EditorUtilityInstances.Num() > 0)
305   Объявляет — FPurgingReferenceCollector PurgingReferenceCollector;
306   Вызывает PurgingReferenceCollector.AddObjectToPurge(InObject)
307   Вызывает ForEachObjectWithOuter(InObject, [&PurgingReferenceCollector](UObject* InInnerObject) { PurgingReferenceCollector.AddObjectToPurge(InInnerObject); }, EGetObjectsFlags::IncludeNestedObjects)
313   Объявляет — FReferenceCollectorArchive& PurgingReferenceCollectorArchive = PurgingReferenceCollector.GetVerySlowReferenceCollectorArchive();
314   Перебор — for (UObject* EditorUtilityInstance : EditorUtilityInstances)
316     Вызывает PurgingReferenceCollectorArchive.SetSerializingObject(EditorUtilityInstance)
317     Вызывает EditorUtilityInstance->Serialize(PurgingReferenceCollectorArchive)
318     Вызывает EditorUtilityInstance->CallAddReferencedObjects(PurgingReferenceCollector)
319     Вызывает PurgingReferenceCollectorArchive.SetSerializingObject(nullptr)
```

<a id="sym-1012973"></a>

## FBlutilityModule::OnPrepareToCleanseEditorObject::__anon07cccecf0102

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 294 · function

```
FBlutilityModule::OnPrepareToCleanseEditorObject::__anon07cccecf0102(UObject* InEditorUtilityInstance)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [&EditorUtilityInstances]
295 Вызывает EditorUtilityInstances.Add(InEditorUtilityInstance)
```

<a id="sym-1012974"></a>

## FBlutilityModule::OnPrepareToCleanseEditorObject::__anon07cccecf0202

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 298 · function

```
FBlutilityModule::OnPrepareToCleanseEditorObject::__anon07cccecf0202(UObject* InEditorUtilityInstance)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [&EditorUtilityInstances]
299 Вызывает EditorUtilityInstances.Add(InEditorUtilityInstance)
```

<a id="sym-1012975"></a>

## FBlutilityModule::OnPrepareToCleanseEditorObject::__anon07cccecf0302

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 308 · function

```
FBlutilityModule::OnPrepareToCleanseEditorObject::__anon07cccecf0302(UObject* InInnerObject)
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [&PurgingReferenceCollector]
309 Вызывает PurgingReferenceCollector.AddObjectToPurge(InInnerObject)
```

<a id="sym-1012976"></a>

## FBlutilityModule::HandleAssetRemoved

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 324 · function

```
void FBlutilityModule::HandleAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 324–351

```
326 Объявляет — bool bDeletingLoadedUI = false;
327 Если (!GEditor || !GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>())
329   Завершает вызов без значения
331 Перебор — for (const FSoftObjectPath& LoadedUIPath : GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->LoadedUIs)
333   Если (LoadedUIPath == InAssetData.GetSoftObjectPath())
335     Записывает в bDeletingLoadedUI значение true
336     Выходит из ближайшего цикла или switch — break;
340 Если (bDeletingLoadedUI)
342   Объявляет — FName UIToCleanup = FName(*(InAssetData.GetObjectPathString() + LOCTEXT("ActiveTabSuffix", "_ActiveTab").ToString()));
343   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
344   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
345   Объявляет — TSharedPtr<SDockTab> CurrentTab = LevelEditorTabManager->FindExistingLiveTab(UIToCleanup);
346   Если (CurrentTab.IsValid())
348     Вызывает CurrentTab->RequestCloseTab()
```

<a id="sym-1012977"></a>

## IMPLEMENT_MODULE

Source/Editor/Blutility/Private/BlutilityModule.cpp, строка 361 · prototype

```
IMPLEMENT_MODULE(FBlutilityModule,Blutility)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1012978"></a>

## FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 36 · function

```
void FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension(UToolMenu * InMenu)
```

AST · строки 36–128

```
38 Объявляет — FToolMenuSection& Section = InMenu->AddSection(UE::Blutility::Private::BlutilityExtensionName);
39 Записывает в Section.InsertPosition значение FToolMenuInsert("Compile", EToolMenuInsertType::After)
40 Вызывает Section.AddDynamicEntry("RunStopUtilityWidget", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context) { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = StaticCastSharedPtr<FWidgetBlueprintEditor>(Context->BlueprintEditor.Pin())) { if (WidgetBlueprintEditor->GetPreview() && WidgetBlueprintEditor->GetPreview()->IsEditorUtility()) { TWeakPtr<FWidgetBlueprintEditor> WeakWidgetBlueprintEditor = WidgetBlueprintEditor; FName UtilityWidgetName = WidgetBlueprintEditor->GetBlueprintObj()->GetFName(); // Add Run Button, will toggle if tab already ran. InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "RunUtilityWidget", FUIAction( FExecuteAction::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->SpawnAndRegisterTabWithId(EditorWidget, FName("_ActiveTab")); } } }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { // Editor Utility Prepends path on Tab Name FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab"))); return !GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->DoesTabExist(UtilityTabName); } } return false; }) ) , LOCTEXT("RunUtilityWidget", "Run Utility Widget") , LOCTEXT("RunUtilityWidgetToolTip", "Run Utility Widget, tab name will be based off of asset.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlayWorld.PlayInViewport") // @TODO: DarenC - Placeholder )); // Add Stop Button, will toggle if tab already ran. InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "StopUtilityWidget", FUIAction( FExecuteAction::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { // Editor Utility Prepends path on Tab Name FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab"))); GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->CloseTabByID(UtilityTabName); } } }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { // Editor Utility Prepends path on Tab Name FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab"))); return GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->DoesTabExist(UtilityTabName); } } return false; }) ) , LOCTEXT("StopUtilityWidget", "Stop Utility Widget") , LOCTEXT("StopUtilityWidgetToolTip", "Stop Utility Widget, will stop tab based off of asset name (Does not stop manually ran instances).") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlayWorld.StopPlaySession") // @TODO: DarenC - Placeholder )); } } } }))
```

<a id="sym-1012979"></a>

## FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 41 · function

```
FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102(FToolMenuSection& InSection)
```

Лямбда AST · строки 41–127

```
40 Захват лямбды — []
42 Объявляет — UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
43 Если (Context)
45   Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = StaticCastSharedPtr<FWidgetBlueprintEditor>(Context->BlueprintEditor.Pin()))
47     Если (WidgetBlueprintEditor->GetPreview() && WidgetBlueprintEditor->GetPreview()->IsEditorUtility())
49       Объявляет — TWeakPtr<FWidgetBlueprintEditor> WeakWidgetBlueprintEditor = WidgetBlueprintEditor;
51       Объявляет — FName UtilityWidgetName = WidgetBlueprintEditor->GetBlueprintObj()->GetFName();
54       Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "RunUtilityWidget", FUIAction( FExecuteAction::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->SpawnAndRegisterTabWithId(EditorWidget, FName("_ActiveTab")); } } }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { // Editor Utility Prepends path on Tab Name FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab"))); return !GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->DoesTabExist(UtilityTabName); } } return false; }) ) , LOCTEXT("RunUtilityWidget", "Run Utility Widget") , LOCTEXT("RunUtilityWidgetToolTip", "Run Utility Widget, tab name will be based off of asset.") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlayWorld.PlayInViewport") // @TODO: DarenC - Placeholder ))
89       Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "StopUtilityWidget", FUIAction( FExecuteAction::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { // Editor Utility Prepends path on Tab Name FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab"))); GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->CloseTabByID(UtilityTabName); } } }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([WeakWidgetBlueprintEditor]() { if (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin()) { if (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj())) { // Editor Utility Prepends path on Tab Name FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab"))); return GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->DoesTabExist(UtilityTabName); } } return false; }) ) , LOCTEXT("StopUtilityWidget", "Stop Utility Widget") , LOCTEXT("StopUtilityWidgetToolTip", "Stop Utility Widget, will stop tab based off of asset name (Does not stop manually ran instances).") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlayWorld.StopPlaySession") // @TODO: DarenC - Placeholder ))
```

<a id="sym-1012980"></a>

## FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090202

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 58 · function

```
FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090202()
```

Лямбда AST · строки 58–66

```
57 Захват лямбды — [WeakWidgetBlueprintEditor]
59 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin())
61   Если (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj()))
63     Вызывает GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->SpawnAndRegisterTabWithId(EditorWidget, FName("_ActiveTab"))
```

<a id="sym-1012981"></a>

## FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090302

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 70 · function

```
FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090302()
```

Лямбда AST · строки 70–81

```
69 Захват лямбды — [WeakWidgetBlueprintEditor]
71 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin())
73   Если (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj()))
76     Объявляет — FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab")));
77     Возвращает !GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->DoesTabExist(UtilityTabName)
80 Возвращает false
```

<a id="sym-1012982"></a>

## FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090402

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 93 · function

```
FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090402()
```

Лямбда AST · строки 93–103

```
92 Захват лямбды — [WeakWidgetBlueprintEditor]
94 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin())
96   Если (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj()))
99     Объявляет — FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab")));
100     Вызывает GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->CloseTabByID(UtilityTabName)
```

<a id="sym-1012983"></a>

## FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090502

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 107 · function

```
FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension::__anon1b1bab090102::__anon1b1bab090502()
```

Лямбда AST · строки 107–118

```
106 Захват лямбды — [WeakWidgetBlueprintEditor]
108 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = WeakWidgetBlueprintEditor.Pin())
110   Если (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprintEditor->GetBlueprintObj()))
113     Объявляет — FName UtilityTabName = FName(*(EditorWidget->GetPathName() + FString("_ActiveTab")));
114     Возвращает GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->DoesTabExist(UtilityTabName)
117 Возвращает false
```

<a id="sym-1012984"></a>

## FBlutilityUMGEditorExtensions_Impl::RemoveEditorUtilityExtension

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 130 · function

```
void FBlutilityUMGEditorExtensions_Impl::RemoveEditorUtilityExtension(UToolMenu * InMenu)
```

Передаёт управление InMenu->RemoveSection с аргументами UE::Blutility::Private::BlutilityExtensionName. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает InMenu->RemoveSection(UE::Blutility::Private::BlutilityExtensionName)
```

<a id="sym-1012985"></a>

## FBlutilityUMGEditorExtensions::InstallHooks

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 136 · function

```
void FBlutilityUMGEditorExtensions::InstallHooks()
```

AST · строки 136–158

```
139 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::Get().LoadModuleChecked<IUMGEditorModule>("UMGEditor");
141 Объявляет — auto AddExtensionsUMGEditorToolbar = [](const FName InModeName, FName ParentToolbarName) { const FName ModeSpecificToolbarName = *(ParentToolbarName.ToString() + TEXT(".") + InModeName.ToString()); if (!UToolMenus::Get()->IsMenuRegistered(ModeSpecificToolbarName)) { UToolMenus::Get()->RegisterMenu(ModeSpecificToolbarName, ParentToolbarName, EMultiBoxType::ToolBar); } if (UToolMenu* Toolbar = UToolMenus::Get()->FindMenu(ModeSpecificToolbarName)) { FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension(Toolbar); } };
156 Вызывает AddExtensionsUMGEditorToolbar(FWidgetBlueprintApplicationModes::DesignerMode, UE::Blutility::Private::WidgetBlueprintEditorToolbarName)
157 Вызывает AddExtensionsUMGEditorToolbar(FWidgetBlueprintApplicationModes::GraphMode, UE::Blutility::Private::WidgetBlueprintEditorToolbarName)
```

<a id="sym-1012986"></a>

## FBlutilityUMGEditorExtensions::InstallHooks::__anon1b1bab090602

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 142 · function

```
FBlutilityUMGEditorExtensions::InstallHooks::__anon1b1bab090602(const FName InModeName, FName ParentToolbarName)
```

Лямбда AST · строки 142–154

```
141 Захват лямбды — []
143 Объявляет — const FName ModeSpecificToolbarName = *(ParentToolbarName.ToString() + TEXT(".") + InModeName.ToString());
145 Если (!UToolMenus::Get()->IsMenuRegistered(ModeSpecificToolbarName))
147   Вызывает UToolMenus::Get()->RegisterMenu(ModeSpecificToolbarName, ParentToolbarName, EMultiBoxType::ToolBar)
150 Если (UToolMenu* Toolbar = UToolMenus::Get()->FindMenu(ModeSpecificToolbarName))
152   Вызывает FBlutilityUMGEditorExtensions_Impl::AddEditorUtilityExtension(Toolbar)
```

<a id="sym-1012987"></a>

## FBlutilityUMGEditorExtensions::RemoveHooks

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 160 · function

```
void FBlutilityUMGEditorExtensions::RemoveHooks()
```

AST · строки 160–182

```
163 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::Get().LoadModuleChecked<IUMGEditorModule>("UMGEditor");
165 Объявляет — auto RemoveExtensionsUMGEditorToolbar = [](const FName InModeName, FName ParentToolbarName) { const FName ModeSpecificToolbarName = *(ParentToolbarName.ToString() + TEXT(".") + InModeName.ToString()); if (!UToolMenus::Get()->IsMenuRegistered(ModeSpecificToolbarName)) { UToolMenus::Get()->RegisterMenu(ModeSpecificToolbarName, ParentToolbarName, EMultiBoxType::ToolBar); } if (UToolMenu* Toolbar = UToolMenus::Get()->FindMenu(ModeSpecificToolbarName)) { FBlutilityUMGEditorExtensions_Impl::RemoveEditorUtilityExtension(Toolbar); } };
180 Вызывает RemoveExtensionsUMGEditorToolbar(FWidgetBlueprintApplicationModes::DesignerMode, UE::Blutility::Private::WidgetBlueprintEditorToolbarName)
181 Вызывает RemoveExtensionsUMGEditorToolbar(FWidgetBlueprintApplicationModes::GraphMode, UE::Blutility::Private::WidgetBlueprintEditorToolbarName)
```

<a id="sym-1012988"></a>

## FBlutilityUMGEditorExtensions::RemoveHooks::__anon1b1bab090702

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.cpp, строка 166 · function

```
FBlutilityUMGEditorExtensions::RemoveHooks::__anon1b1bab090702(const FName InModeName, FName ParentToolbarName)
```

Лямбда AST · строки 166–178

```
165 Захват лямбды — []
167 Объявляет — const FName ModeSpecificToolbarName = *(ParentToolbarName.ToString() + TEXT(".") + InModeName.ToString());
169 Если (!UToolMenus::Get()->IsMenuRegistered(ModeSpecificToolbarName))
171   Вызывает UToolMenus::Get()->RegisterMenu(ModeSpecificToolbarName, ParentToolbarName, EMultiBoxType::ToolBar)
174 Если (UToolMenu* Toolbar = UToolMenus::Get()->FindMenu(ModeSpecificToolbarName))
176   Вызывает FBlutilityUMGEditorExtensions_Impl::RemoveEditorUtilityExtension(Toolbar)
```

<a id="sym-1012989"></a>

## FBlutilityUMGEditorExtensions::InstallHooks

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.h, строка 9 · prototype

```
void FBlutilityUMGEditorExtensions::InstallHooks()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012985)

<a id="sym-1012990"></a>

## FBlutilityUMGEditorExtensions::RemoveHooks

Source/Editor/Blutility/Private/BlutilityUMGEditorExtensions.h, строка 10 · prototype

```
void FBlutilityUMGEditorExtensions::RemoveHooks()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012987)

<a id="sym-1012991"></a>

## AEditorUtilityActor::AEditorUtilityActor

Source/Editor/Blutility/Private/EditorUtilityActor.cpp, строка 11 · function

```
AEditorUtilityActor::AEditorUtilityActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1012992"></a>

## AEditorUtilityActor::OnConstruction

Source/Editor/Blutility/Private/EditorUtilityActor.cpp, строка 16 · function

```
void AEditorUtilityActor::OnConstruction(const FTransform & Transform)
```

AST · строки 16–21

```
18 Вызывает Super::OnConstruction(Transform)
20 Вызывает CreateEditorInput()
```

<a id="sym-1012993"></a>

## AEditorUtilityActor::CreateEditorInput

Source/Editor/Blutility/Private/EditorUtilityActor.cpp, строка 23 · function

```
void AEditorUtilityActor::CreateEditorInput()
```

AST · строки 23–30

```
25 Если (bReceivesEditorInput && !HasAnyFlags(RF_ClassDefaultObject) && !EditorOnlyInputComponent)
27   Записывает в EditorOnlyInputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), TEXT("EdUtilActor_InputComponent0"), RF_Transient)
28   Вызывает UInputDelegateBinding::BindInputDelegatesWithSubojects(this, EditorOnlyInputComponent)
```

<a id="sym-1012994"></a>

## AEditorUtilityActor::RemoveEditorInput

Source/Editor/Blutility/Private/EditorUtilityActor.cpp, строка 32 · function

```
void AEditorUtilityActor::RemoveEditorInput()
```

AST · строки 32–41

```
34 Вызывает ensure(!bReceivesEditorInput)
36 Если (EditorOnlyInputComponent)
38   Вызывает EditorOnlyInputComponent->DestroyComponent()
40 Записывает в EditorOnlyInputComponent значение nullptr
```

<a id="sym-1012995"></a>

## AEditorUtilityActor::PostEditChangeProperty

Source/Editor/Blutility/Private/EditorUtilityActor.cpp, строка 44 · function

```
void AEditorUtilityActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–53

```
46 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
48 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
49 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AEditorUtilityActor, bReceivesEditorInput))
51   Вызывает SetReceivesEditorInput(bReceivesEditorInput)
```

<a id="sym-1012996"></a>

## AEditorUtilityActor::SetReceivesEditorInput

Source/Editor/Blutility/Private/EditorUtilityActor.cpp, строка 57 · function

```
void AEditorUtilityActor::SetReceivesEditorInput(bool bInValue)
```

AST · строки 57–68

```
59 Записывает в bReceivesEditorInput значение bInValue
60 Если (bReceivesEditorInput)
62   Вызывает CreateEditorInput()
64 Иначе
66   Вызывает RemoveEditorInput()
```

<a id="sym-1012997"></a>

## UEditorUtilityActorComponent::UEditorUtilityActorComponent

Source/Editor/Blutility/Private/EditorUtilityActorComponent.cpp, строка 10 · function

```
UEditorUtilityActorComponent::UEditorUtilityActorComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1012998"></a>

## FAssetActionUtilityPrototype::LoadUtilityAsset

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 36 · function

```
UObject * FAssetActionUtilityPrototype::LoadUtilityAsset() const
```

AST · строки 36–51

```
38 Если (const UEditorUtilityBlueprint* Blueprint = Cast<UEditorUtilityBlueprint>(UtilityBlueprintAsset.GetAsset()))
40   Если (const UClass* BPClass = Blueprint->GeneratedClass.Get())
42     Возвращает BPClass->GetDefaultObject()
45 Иначе
45   Если (const UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(UtilityBlueprintAsset.GetAsset()))
47     Возвращает BPClass->GetDefaultObject()
50 Возвращает nullptr
```

<a id="sym-1012999"></a>

## FAssetActionUtilityPrototype::IsLatestVersion

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 53 · function

```
bool FAssetActionUtilityPrototype::IsLatestVersion() const
```

AST · строки 53–62

```
55 Объявляет — int32 Version;
56 Если (UtilityBlueprintAsset.GetTagValue(AssetActionUtilityTags::BlutilityTagVersion, Version))
58   Возвращает Version == AssetActionUtilityTags::TagVersion
61 Возвращает false
```

<a id="sym-1013000"></a>

## FAssetActionUtilityPrototype::AreSupportedClassesForBlueprints

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 64 · function

```
bool FAssetActionUtilityPrototype::AreSupportedClassesForBlueprints() const
```

AST · строки 64–75

```
66 Объявляет — FString IsActionForBlueprintString;
67 Если (UtilityBlueprintAsset.GetTagValue(AssetActionUtilityTags::IsActionForBlueprint, IsActionForBlueprintString))
69   Объявляет — bool IsActionForBlueprint = false;
70   Вызывает LexFromString(IsActionForBlueprint, *IsActionForBlueprintString)
71   Возвращает IsActionForBlueprint
74 Возвращает false
```

