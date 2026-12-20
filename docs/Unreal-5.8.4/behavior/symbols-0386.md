# Записи 385001–386000

[По модулям](README.md) · [Предыдущий том](symbols-0385.md) · [Следующий том](symbols-0387.md)

<a id="sym-385001"></a>

## UNiagaraNode::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 33 · function

```
void UNiagaraNode::PostLoad()
```

AST · строки 33–123

```
35 Вызывает Super::PostLoad()
37 Если (ChangeId.IsValid() == false)
39   Записывает в ChangeId значение FGuid::NewGuid()
42 Если (GIsEditor && HasAllFlags(RF_Transactional) == false)
44   Вызывает SetFlags(RF_Transactional)
47 Перебор — for (UEdGraphPin* Pin : Pins)
49   Если (Pin == nullptr)
51     Объявляет — UNiagaraGraph* OwningGraph = GetNiagaraGraph();
52     Объявляет — FString AssetPath = OwningGraph ? OwningGraph->GetPathName() : "Undetermined";
53     Объявляет — FString NodeName = GetNodeTitle(ENodeTitleType::FullTitle).ToString();
54     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Pin of node %ls in asset %ls is nullptr!", *NodeName, *AssetPath)
55     Переходит к следующей итерации — continue;
57   Если (Pin->LinkedTo.Num() > 0)
59     Перебор — for(UEdGraphPin* LinkedPin : Pin->LinkedTo)
61       Если (LinkedPin == nullptr)
63         Объявляет — UNiagaraGraph* OwningGraph = GetNiagaraGraph();
65         Объявляет — FString ScriptUsageName = TEXT("Unknown Usage");
66         Объявляет — FString AssetPath = "Undetermined";
67         Объявляет — FString PinName = Pin->PinName.ToString();
68         Объявляет — FString NodeName = "Undetermined";
70         Если (UNiagaraScriptSource* ScriptSource = GetSource())
72           Если (UNiagaraScript* Script = ScriptSource->GetTypedOuter<UNiagaraScript>())
74             Объявляет — const UEnum* UsageEnum = StaticEnum<ENiagaraScriptUsage>();
75             Записывает в ScriptUsageName значение UsageEnum->GetDisplayNameTextByValue(int64(Script->GetUsage())).ToString()
79         Если ( OwningGraph )
81           Записывает в AssetPath значение OwningGraph->GetPathName()
84         Объявляет — FString OwningNodeDetailed;
85         Если (UEdGraphNode* OwningNode = Pin->GetOwningNode())
87           Записывает в NodeName значение FString::Printf(TEXT("%s:%s"), *GetNameSafe(OwningNode->GetClass()), *OwningNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString())
89           Вызывает OwningNodeDetailed.Appendf(TEXT("\nOwningNodePath - %s"), *GetFullNameSafe(OwningNode))
90           Цикл — for (int32 i=0; i < OwningNode->Pins.Num(); ++i)
92             Если (UEdGraphPin* OwningNodePin = OwningNode->Pins[i])
94               Вызывает OwningNodeDetailed.Appendf(TEXT("\nPin[%d] - %s | %s"), i, *OwningNodePin->GetDisplayName().ToString(), *OwningNodePin->GetFName().ToString())
96             Иначе
98               Вызывает OwningNodeDetailed.Appendf(TEXT("\nPin[%d] - nullptr"), i)
103         Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Connected pin of Pin '%ls' in '%ls' of node '%ls' in asset '%ls' is nullptr!%ls", *PinName, *ScriptUsageName, *NodeName, *AssetPath, *OwningNodeDetailed)
108   Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
109   Вызывает check(Schema)
111   Вызывает UEdGraphSchema_Niagara::ConvertIllegalPinsInPlace(Pin)
113   Объявляет — const FNiagaraTypeDefinition PinType = Schema->PinToTypeDefinition(Pin);
114   Если (PinType.GetEnum() == FNiagaraTypeDefinition::GetCoordinateSpaceEnum())
116     Объявляет — int32 EnumIndex = PinType.GetEnum()->GetIndexByNameString(Pin->DefaultValue, EGetByNameFlags::None);
117     Если (EnumIndex != INDEX_NONE )
119       Записывает в Pin->DefaultValue значение PinType.GetEnum()->GetNameStringByIndex(EnumIndex)
```

<a id="sym-385002"></a>

## UNiagaraNode::NestedPropertiesAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 125 · function

```
bool UNiagaraNode::NestedPropertiesAppendCompileHash(const void * Container,const UStruct * Struct,EFieldIteratorFlags::SuperClassFlags IteratorFlags,const FString & BaseName,FNiagaraCompileHashVisitor * InVisitor) const
```

Возвращает результат FNiagaraEditorUtilities::NestedPropertiesAppendCompileHash с аргументами Container, Struct, IteratorFlags, BaseName, InVisitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FNiagaraEditorUtilities::NestedPropertiesAppendCompileHash(Container, Struct, IteratorFlags, BaseName, InVisitor)
```

<a id="sym-385003"></a>

## UNiagaraNode::PODPropertyAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 130 · function

```
bool UNiagaraNode::PODPropertyAppendCompileHash(const void * Container,FProperty * Property,const FString & PropertyName,FNiagaraCompileHashVisitor * InVisitor) const
```

Возвращает результат FNiagaraEditorUtilities::PODPropertyAppendCompileHash с аргументами Container, Property, PropertyName, InVisitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FNiagaraEditorUtilities::PODPropertyAppendCompileHash(Container, Property, PropertyName, InVisitor)
```

<a id="sym-385004"></a>

## UNiagaraNode::GenerateCompileHashForClassMembers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 136 · function

```
bool UNiagaraNode::GenerateCompileHashForClassMembers(const UClass * InClass,FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 136–143

```
138 Если (!NestedPropertiesAppendCompileHash(static_cast<const void*>(this), InClass, EFieldIteratorFlags::ExcludeSuper, InClass->GetName(), InVisitor))
140   Возвращает false
142 Возвращает true
```

<a id="sym-385005"></a>

## UNiagaraNode::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 145 · function

```
bool UNiagaraNode::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 145–164

```
147 Если (NiagaraNodeAppendCompileHash(InVisitor))
149   Объявляет — UClass* Class = GetClass();
150   Объявляет — UClass* NiagaraNodeClass = UNiagaraNode::StaticClass();
152   Цикл с условием — while (Class != NiagaraNodeClass && Class != nullptr)
154     Если (!GenerateCompileHashForClassMembers(Class, InVisitor))
156       Возвращает false
159     Записывает в Class значение Class->GetSuperClass()
161   Возвращает true
163 Возвращает false
```

<a id="sym-385006"></a>

## UNiagaraNode::PinAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 166 · function

```
bool UNiagaraNode::PinAppendCompileHash(const UEdGraphPin * InPin,FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 166–212

```
168 Ветка препроцессора — #if WITH_EDITORONLY_DATA
169   Вызывает InVisitor->UpdateReference(TEXT("\tPinId"), InPin)
170   Вызывает InVisitor->UpdateString(TEXT("\tName"), InPin->GetName())
171   Вызывает InVisitor->UpdatePOD(TEXT("\tDirection"), InPin->Direction)
173   Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
174   Вызывает check(Schema)
176   Объявляет — FNiagaraTypeDefinition PinType = Schema->PinToTypeDefinition(InPin);
177   Вызывает PinType.AppendCompileHash(InVisitor)
180   Если (InPin->LinkedTo.Num() > 0)
182     Цикл — for (int32 i = 0; i < InPin->LinkedTo.Num(); i++)
184       Вызывает InVisitor->UpdateReference(TEXT("\tLinkedTo"), InPin->LinkedTo[i])
187   Иначе
189     Вызывает InVisitor->UpdateString(TEXT("\tDefaultValue"), InPin->DefaultValue)
190     Вызывает InVisitor->UpdateString(TEXT("\tAutogeneratedDefaultValue"), InPin->AutogeneratedDefaultValue)
191     Объявляет — bool bDefaultObj = InPin->DefaultObject != nullptr;
192     Вызывает InVisitor->UpdatePOD(TEXT("\tDefaultObject"), bDefaultObj)
193     Если (InPin->DefaultObject)
195       Вызывает UE_LOGF(LogNiagaraEditor, Warning, "AppendCompileHash can't handle default objects properly, please investigate!")
199   Цикл — for (int32 i = 0; i < InPin->SubPins.Num(); i++)
201     Вызывает PinAppendCompileHash(InPin->SubPins[i], InVisitor)
204   Если (InPin->ParentPin != nullptr)
206     Вызывает InVisitor->UpdateReference(TEXT("\tParentPin"), InPin->ParentPin)
208   Возвращает true
209   Ветка препроцессора — #else
210     Возвращает false
```

<a id="sym-385007"></a>

## UNiagaraNode::NiagaraNodeAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 214 · function

```
bool UNiagaraNode::NiagaraNodeAppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 214–238

```
216 Ветка препроцессора — #if WITH_EDITORONLY_DATA
217   Объявляет — UClass* Class = GetClass();
218   Вызывает InVisitor->UpdateString(TEXT("Classname"), Class->GetName())
219   Вызывает InVisitor->UpdateReference(TEXT("Node"), this)
223   Объявляет — ENodeEnabledState NodeEnabledState = GetDesiredEnabledState();
224   Вызывает InVisitor->UpdatePOD(TEXT("EnabledState"), NodeEnabledState)
226   Перебор — for (const UEdGraphPin* Pin : Pins)
228     Если (!PinAppendCompileHash(Pin, InVisitor))
230       Возвращает false
234   Возвращает true
235   Ветка препроцессора — #else
236     Возвращает false
```

<a id="sym-385008"></a>

## UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 240 · function

```
bool UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(UEdGraphPin * InPin)
```

AST · строки 240–261

```
244 Если (InPin->DefaultValue.Len() != 0)
245   Возвращает true
247 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
248 Объявляет — FNiagaraTypeDefinition NiagaraType = Schema->PinToTypeDefinition(InPin);
249 Объявляет — bool bNeedsValue = NiagaraType.IsDataInterface() == false;
250 Объявляет — FNiagaraVariable Var = Schema->PinToNiagaraVariable(InPin, bNeedsValue);
252 Объявляет — FString PinDefaultValue;
253 Если (Schema->TryGetPinDefaultValueFromNiagaraVariable(Var, PinDefaultValue))
255   Записывает в InPin->DefaultValue значение PinDefaultValue
256   Записывает в InPin->AutogeneratedDefaultValue значение PinDefaultValue
257   Возвращает true
260 Возвращает bNeedsValue
```

<a id="sym-385009"></a>

## UNiagaraNode::ReallocatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 264 · function

```
bool UNiagaraNode::ReallocatePins(bool bMarkNeedsResynchronizeOnChange)
```

AST · строки 264–419

```
266 Вызывает Modify()
269 Объявляет — TArray<UEdGraphPin*> OldPins(Pins);
270 Вызывает Pins.Reset()
273 Вызывает AllocateDefaultPins()
276 Объявляет — bool bAllSame = OldPins.Num() == Pins.Num();
278 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
281 Цикл — for (int32 OldPinIndex = 0; OldPinIndex < OldPins.Num(); ++OldPinIndex)
283   Объявляет — UEdGraphPin* OldPin = OldPins[OldPinIndex];
287   Объявляет — auto PinMatchPredicateGuid = [&](UEdGraphPin* Pin) { // early out conditions for when matching up is not wanted if (Pin->Direction != OldPin->Direction) { return false; } bool bPinsHaveIds = Pin->PersistentGuid.IsValid() || OldPin->PersistentGuid.IsValid(); bool bAllowPin = OldPin->bOrphanedPin == false || OldPin->PinType == Pin->PinType; return bAllowPin && ((bPinsHaveIds && Pin->PersistentGuid == OldPin->PersistentGuid) || (bPinsHaveIds == false && Pin->PinName == OldPin->PinName)); };
300   Объявляет — auto PinMatchPredicateName = [&](UEdGraphPin* Pin) { // early out conditions for when matching up is not wanted if (Pin->Direction != OldPin->Direction || Pin->PinName != OldPin->PinName) { return false; } if (OldPin->PinType == Pin->PinType) { return true; } // Allow numeric pins and wildcard pins to match any type. FNiagaraTypeDefinition NewType = Schema->PinTypeToTypeDefinition(Pin->PinType); return NewType == FNiagaraTypeDefinition::GetGenericNumericDef() || NewType == FNiagaraTypeDefinition::GetWildcardDef(); };
318   Вызывает OldPin->Modify()
319   Объявляет — UEdGraphPin** MatchingNewPin = Pins.FindByPredicate(PinMatchPredicateGuid);
320   Если (MatchingNewPin == nullptr)
322     Записывает в MatchingNewPin значение Pins.FindByPredicate(PinMatchPredicateName)
325   Если (MatchingNewPin)
329     Объявляет — FString DefaultValue;
330     Объявляет — FString AutogeneratedDefaultValue;
331     Объявляет — class UObject* DefaultObject = nullptr;
332     Объявляет — FText DefaultTextValue;
333     Объявляет — bool bTypeMismatch = (*MatchingNewPin)->PinType != OldPin->PinType;
335     Объявляет — FNiagaraTypeDefinition OldPinNiagaraType = Schema->PinToTypeDefinition(OldPin);
336     Объявляет — FNiagaraTypeDefinition NewPinNiagaraType = Schema->PinToTypeDefinition(*MatchingNewPin);
338     Объявляет — bool bRetainOldTypeDueToNumerics = OldPinNiagaraType != FNiagaraTypeDefinition::GetGenericNumericDef() && NewPinNiagaraType == FNiagaraTypeDefinition::GetGenericNumericDef();
340     Если (bTypeMismatch && !bRetainOldTypeDueToNumerics)
342       Записывает в DefaultValue значение (*MatchingNewPin)->DefaultValue
343       Записывает в DefaultObject значение (*MatchingNewPin)->DefaultObject
344       Записывает в DefaultTextValue значение (*MatchingNewPin)->DefaultTextValue
348     Вызывает (*MatchingNewPin)->MovePersistentDataFromOldPin(*OldPin)
351     Если (OldPin->bOrphanedPin)
353       Записывает в OldPin->bOrphanedPin значение false
354       Вызывает UE_LOGF(LogNiagaraEditor, Log, "Pin \"%ls\" in node \"%ls\" was orphaned, but is now matched. De-orphaning.", *OldPin->GetName(), *GetFullName())
361     Если (bTypeMismatch && !bRetainOldTypeDueToNumerics)
363       Записывает в (*MatchingNewPin)->DefaultValue значение DefaultValue
364       Записывает в (*MatchingNewPin)->DefaultObject значение DefaultObject
365       Записывает в (*MatchingNewPin)->DefaultTextValue значение DefaultTextValue
366       Записывает в bAllSame значение false
368     Иначе
368       Если (bTypeMismatch && bRetainOldTypeDueToNumerics)
370         Записывает в (*MatchingNewPin)->PinType значение OldPin->PinType
374   Иначе
376     Записывает в bAllSame значение false
379     Если (OldPin->bOrphanedPin == false)
381       Если ((OldPin->bDefaultValueIsIgnored == false && OldPin->DefaultValue != OldPin->AutogeneratedDefaultValue) || OldPin->LinkedTo.Num() > 0)
384         Записывает в OldPin->bOrphanedPin значение true
390 Перебор — for (UEdGraphPin* OldPin : OldPins)
393   Если (OldPin->bOrphanedPin && !OldPin->IsPendingKill())
396     Вызывает Pins.Add(OldPin)
398   Иначе
400     Вызывает OldPin->MarkAsGarbage()
404 Вызывает OnPostSynchronizationInReallocatePins()
407 Если (bMarkNeedsResynchronizeOnChange && !bAllSame)
409   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
411 Иначе
415   Вызывает GetNiagaraGraph()->NotifyGraphNeedsRecompile()
416   Вызывает VisualsChangedDelegate.Broadcast(this)
418 Возвращает bAllSame
```

<a id="sym-385010"></a>

## UNiagaraNode::ReallocatePins::__anon24050a820102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 288 · function

```
UNiagaraNode::ReallocatePins::__anon24050a820102(UEdGraphPin* Pin)
```

Лямбда AST · строки 288–298

```
287 Захват лямбды — [&]
290 Если (Pin->Direction != OldPin->Direction)
292   Возвращает false
295 Объявляет — bool bPinsHaveIds = Pin->PersistentGuid.IsValid() || OldPin->PersistentGuid.IsValid();
296 Объявляет — bool bAllowPin = OldPin->bOrphanedPin == false || OldPin->PinType == Pin->PinType;
297 Возвращает bAllowPin && ((bPinsHaveIds && Pin->PersistentGuid == OldPin->PersistentGuid) || (bPinsHaveIds == false && Pin->PinName == OldPin->PinName))
```

<a id="sym-385011"></a>

## UNiagaraNode::ReallocatePins::__anon24050a820202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 301 · function

```
UNiagaraNode::ReallocatePins::__anon24050a820202(UEdGraphPin* Pin)
```

Лямбда AST · строки 301–316

```
300 Захват лямбды — [&]
303 Если (Pin->Direction != OldPin->Direction || Pin->PinName != OldPin->PinName)
305   Возвращает false
308 Если (OldPin->PinType == Pin->PinType)
310   Возвращает true
314 Объявляет — FNiagaraTypeDefinition NewType = Schema->PinTypeToTypeDefinition(Pin->PinType);
315 Возвращает NewType == FNiagaraTypeDefinition::GetGenericNumericDef() || NewType == FNiagaraTypeDefinition::GetWildcardDef()
```

<a id="sym-385012"></a>

## UNiagaraNode::CompileInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 421 · function

```
int32 UNiagaraNode::CompileInputPin(FTranslator * Translator,UEdGraphPin * Pin) const
```

Возвращает результат Translator->CompileInputPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает Translator->CompileInputPin(Pin)
```

<a id="sym-385013"></a>

## UNiagaraNode::IsValidPinToCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 426 · function

```
bool UNiagaraNode::IsValidPinToCompile(UEdGraphPin * Pin) const
```

Результат определяет оператор == для левого операнда Pin->bOrphanedPin и правого операнда false.

AST · строки 426–429

```
428 Возвращает Pin->bOrphanedPin == false
```

<a id="sym-385014"></a>

## UNiagaraNode::CompileInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 431 · function

```
bool UNiagaraNode::CompileInputPins(FTranslator * Translator,TArray<int32> & OutCompiledInputs) const
```

AST · строки 431–458

```
433 Объявляет — bool bError = false;
435 Объявляет — FPinCollectorArray InputPins;
436 Вызывает GetInputPins(InputPins)
438 Цикл — for (int32 i = 0; i < InputPins.Num(); ++i)
440   Объявляет — UEdGraphPin* Pin = InputPins[i];
441   Если (!IsValidPinToCompile(Pin))
443     Вызывает OutCompiledInputs.Add(INDEX_NONE)
444     Переходит к следующей итерации — continue;
447   Вызывает check(Pin->Direction == EGPD_Input)
448   Объявляет — int32 Result = CompileInputPin(Translator, Pin);
449   Если (Result == INDEX_NONE)
451     Записывает в bError значение true
452     Вызывает Translator->Error(FText::Format(LOCTEXT("CompileInputPinErrorFormat", "Error compiling Pin"), Pin->PinFriendlyName), this, Pin)
455   Вызывает OutCompiledInputs.Add(Result)
457 Возвращает bError
```

<a id="sym-385015"></a>

## UNiagaraNode::RequestNewPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 460 · function

```
void UNiagaraNode::RequestNewPinType(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

AST · строки 460–474

```
462 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangePin", "Changed Pin Type"));
463 Вызывает Modify()
464 Вызывает PinToChange->Modify()
466 Если (OnNewPinTypeRequested(PinToChange, NewType))
468   Вызывает PinTypeChanged(PinToChange)
470 Иначе
472   Вызывает Transaction.Cancel()
```

<a id="sym-385016"></a>

## UNiagaraNode::PostPlacedNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 476 · function

```
void UNiagaraNode::PostPlacedNewNode()
```

AST · строки 476–482

```
478 Если (ChangeId.IsValid() == false)
480   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, false)
```

<a id="sym-385017"></a>

## UNiagaraNode::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 484 · function

```
void UNiagaraNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 484–520

```
486 Вызывает Super::AutowireNewNode(FromPin)
488 Если (FromPin != nullptr)
490   Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
491   Вызывает check(Schema)
496   Объявляет — UEdGraphPin* FirstPinOfSameType = NULL;
497   Объявляет — EEdGraphPinDirection DesiredDirection = FromPin->Direction == EGPD_Output ? EGPD_Input : EGPD_Output;
498   Перебор — for (UEdGraphPin* Pin : Pins)
501     Если (Pin->Direction == DesiredDirection)
503       Объявляет — const FPinConnectionResponse Response = Schema->CanCreateConnection(FromPin, Pin);
504       Если (Response.Response != ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW)
506         Записывает в FirstPinOfSameType значение Pin
507         Выходит из ближайшего цикла или switch — break;
512   Если (FirstPinOfSameType && GetSchema()->TryCreateConnection(FromPin, FirstPinOfSameType))
514     Если (UEdGraphNode* FromPinNode = FromPin->GetOwningNodeUnchecked())
516       Вызывает FromPinNode->NodeConnectionListChanged()
```

<a id="sym-385018"></a>

## UNiagaraNode::ConvertNumericPinToType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 522 · function

```
bool UNiagaraNode::ConvertNumericPinToType(UEdGraphPin * InGraphPin,FNiagaraTypeDefinition TypeDef)
```

AST · строки 522–545

```
524 Объявляет — int32 PinIndex = GetPinIndex(InGraphPin);
525 Если (PinIndex == -1)
527   Возвращает false
530 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
531 Вызывает check(Schema)
532 Объявляет — FEdGraphPinType PinType = Schema->TypeDefinitionToPinType(TypeDef);
533 Если (!Schema->PinTypesValidForNumericConversion(PinType, InGraphPin->PinType))
535   Возвращает false
538 Вызывает InGraphPin->Modify()
539 Записывает в InGraphPin->PinType значение PinType
540 Вызывает InGraphPin->ResetDefaultValue()
541 Вызывает PinTypeChanged(InGraphPin)
542 Вызывает ReallocatePins()
544 Возвращает true
```

<a id="sym-385019"></a>

## UNiagaraNode::GetIsPinRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 547 · function

```
bool UNiagaraNode::GetIsPinRenamePending(const UEdGraphPin * Pin)
```

Возвращает результат PinsGuidsWithRenamePending.Contains с аргументами Pin->PersistentGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает PinsGuidsWithRenamePending.Contains(Pin->PersistentGuid)
```

<a id="sym-385020"></a>

## UNiagaraNode::SetIsPinRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 552 · function

```
void UNiagaraNode::SetIsPinRenamePending(const UEdGraphPin * Pin,bool bInIsRenamePending)
```

AST · строки 552–562

```
554 Если (bInIsRenamePending)
556   Вызывает PinsGuidsWithRenamePending.AddUnique(Pin->PersistentGuid)
558 Иначе
560   Вызывает PinsGuidsWithRenamePending.Remove(Pin->PersistentGuid)
```

<a id="sym-385021"></a>

## UNiagaraNode::IsParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 564 · function

```
bool UNiagaraNode::IsParameterMapPin(const UEdGraphPin * Pin) const
```

AST · строки 564–567

```
566 Возвращает UEdGraphSchema_Niagara::PinToTypeDefinition(Pin) == FNiagaraTypeDefinition::GetParameterMapDef()
```

<a id="sym-385022"></a>

## UNiagaraNode::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 569 · function

```
TSharedPtr<SGraphNode> UNiagaraNode::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает SNew(SNiagaraGraphNode, this)
```

<a id="sym-385023"></a>

## UNiagaraNode::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 575 · function

```
void UNiagaraNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 575–606

```
577 Объявляет — FText Text;
578 Если (GetTooltipTextForKnownPin(Pin, Text))
580   Записывает в HoverTextOut значение Text.ToString()
581   Завершает вызов без значения
584 Объявляет — const UNiagaraGraph* NiagaraGraph = Cast<UNiagaraGraph>(GetGraph());
585 Если (NiagaraGraph)
587   Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(NiagaraGraph->GetSchema());
588   Если (Schema)
590     Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(&Pin);
591     Если (Pin.PinToolTip.IsEmpty())
593       Записывает в Text значение FText::Format(LOCTEXT("PinHoverTooltip", "Name: \"{0}\"\nType: {1}"), FText::FromName(Pin.PinName), TypeDef.GetNameText())
597     Иначе
599       Записывает в Text значение FText::Format(LOCTEXT("PinHoverTooltipFromPin", "{0}\n\nType: {1}"), FText::FromString(Pin.PinToolTip), TypeDef.GetNameText())
603     Записывает в HoverTextOut значение Text.ToString()
```

<a id="sym-385024"></a>

## UNiagaraNode::AddWidgetsToInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 608 · function

```
void UNiagaraNode::AddWidgetsToInputBox(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 608–611

```
609 Пустое тело функции.
```

<a id="sym-385025"></a>

## UNiagaraNode::AddWidgetsToOutputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 613 · function

```
void UNiagaraNode::AddWidgetsToOutputBox(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 613–616

```
614 Пустое тело функции.
```

<a id="sym-385026"></a>

## UNiagaraNode::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 618 · function

```
void UNiagaraNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 618–646

```
621 Объявляет — FToolMenuSection& Section = Menu->AddSection("Alignment");
622 Вызывает Section.AddSubMenu( "Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { { FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
```

<a id="sym-385027"></a>

## UNiagaraNode::GetNodeContextMenuActions::__anon24050a820302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 627 · function

```
UNiagaraNode::GetNodeContextMenuActions::__anon24050a820302(UToolMenu* InMenu)
```

Лямбда AST · строки 627–644

```
626 Захват лямбды — []
629 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
630 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
631 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
632 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
633 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
634 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
635 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
636 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
640 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
641 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
642 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-385028"></a>

## UNiagaraNode::CanCreateUnderSpecifiedSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 648 · function

```
bool UNiagaraNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 648–651

```
650 Возвращает Schema->IsA<UEdGraphSchema_Niagara>()
```

<a id="sym-385029"></a>

## UNiagaraNode::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 653 · function

```
TSharedRef<SWidget> UNiagaraNode::CreateTitleRightWidget()
```

AST · строки 653–656

```
655 Возвращает SNullWidget::NullWidget
```

<a id="sym-385030"></a>

## UNiagaraNode::MarkNodeRequiresSynchronization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 658 · function

```
void UNiagaraNode::MarkNodeRequiresSynchronization(FString Reason,bool bRaiseGraphNeedsRecompile)
```

AST · строки 658–673

```
660 Вызывает Modify()
661 Записывает в ChangeId значение FGuid::NewGuid()
664 Если (bRaiseGraphNeedsRecompile)
666   Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(GetGraph()))
668     Вызывает Graph->NotifyGraphNeedsRecompile()
672 Вызывает VisualsChangedDelegate.Broadcast(this)
```

<a id="sym-385031"></a>

## UNiagaraNode::ForceChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 675 · function

```
void UNiagaraNode::ForceChangeId(const FGuid & InId,bool bRaiseGraphNeedsRecompile)
```

AST · строки 675–685

```
677 Вызывает Modify()
678 Записывает в ChangeId значение InId
680 Если (bRaiseGraphNeedsRecompile)
682   Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
683   Вызывает Graph->NotifyGraphNeedsRecompile()
```

<a id="sym-385032"></a>

## UNiagaraNode::PinDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 687 · function

```
void UNiagaraNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 687–695

```
689 Если (Pin->bOrphanedPin && Pin->DefaultValue == Pin->AutogeneratedDefaultValue)
691   Вызывает RemovePin(Pin)
693 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
694 Вызывает Super::PinDefaultValueChanged(Pin)
```

<a id="sym-385033"></a>

## UNiagaraNode::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 697 · function

```
void UNiagaraNode::OnRenameNode(const FString & NewName)
```

AST · строки 697–701

```
699 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
700 Вызывает Super::OnRenameNode(NewName)
```

<a id="sym-385034"></a>

## UNiagaraNode::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 703 · function

```
void UNiagaraNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

AST · строки 703–707

```
705 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
706 Вызывает Super::OnPinRemoved(InRemovedPin)
```

<a id="sym-385035"></a>

## UNiagaraNode::NodeConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 709 · function

```
void UNiagaraNode::NodeConnectionListChanged()
```

AST · строки 709–722

```
712 Объявляет — TArray<UEdGraphPin*> CurrentPins = Pins;
713 Перебор — for (UEdGraphPin* Pin : CurrentPins)
715   Если (Pin->bOrphanedPin && Pin->LinkedTo.Num() == 0 && Pin->DefaultValue == Pin->AutogeneratedDefaultValue)
717     Вызывает RemovePin(Pin)
720 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
721 Вызывает Super::NodeConnectionListChanged()
```

<a id="sym-385036"></a>

## UNiagaraNode::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 725 · function

```
void UNiagaraNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 725–733

```
727 Если (Pin->bOrphanedPin && Pin->LinkedTo.Num() == 0)
729   Вызывает RemovePin(Pin)
731 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
732 Вызывает Super::PinConnectionListChanged(Pin)
```

<a id="sym-385037"></a>

## UNiagaraNode::PinTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 735 · function

```
void UNiagaraNode::PinTypeChanged(UEdGraphPin * Pin)
```

Передаёт управление MarkNodeRequiresSynchronization с аргументами __FUNCTION__, true. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385038"></a>

## UNiagaraNode::GetNiagaraGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 740 · function

```
const UNiagaraGraph * UNiagaraNode::GetNiagaraGraph() const
```

AST · строки 740–743

```
742 Возвращает CastChecked<UNiagaraGraph>(GetGraph())
```

<a id="sym-385039"></a>

## UNiagaraNode::GetNiagaraGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 745 · function

```
UNiagaraGraph * UNiagaraNode::GetNiagaraGraph()
```

AST · строки 745–748

```
747 Возвращает CastChecked<UNiagaraGraph>(GetGraph())
```

<a id="sym-385040"></a>

## UNiagaraNode::GetSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 750 · function

```
UNiagaraScriptSource * UNiagaraNode::GetSource() const
```

AST · строки 750–753

```
752 Возвращает GetNiagaraGraph()->GetSource()
```

<a id="sym-385041"></a>

## UNiagaraNode::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 755 · function

```
void UNiagaraNode::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 755–758

```
757 Вызывает Translator->Error(FText::FromString("Unimplemented Node!"), this, nullptr)
```

<a id="sym-385042"></a>

## UNiagaraNode::GetInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 760 · function

```
UEdGraphPin * UNiagaraNode::GetInputPin(int32 InputIndex) const
```

AST · строки 760–778

```
762 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
764   Если (Pins[PinIndex]->Direction == EGPD_Input)
766     Если (InputIndex == FoundInputs)
768       Возвращает Pins[PinIndex]
770     Иначе
772       Операция — FoundInputs++
777 Возвращает NULL
```

<a id="sym-385043"></a>

## UNiagaraNode::CanAddToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 780 · function

```
bool UNiagaraNode::CanAddToGraph(UNiagaraGraph * TargetGraph,FString & OutErrorMsg) const
```

AST · строки 780–789

```
782 Если (TargetGraph == nullptr)
784   Записывает в OutErrorMsg значение LOCTEXT("NiagaraNodeInvalidGraph", "Target Graph is invalid.").ToString()
785   Возвращает false
788 Возвращает true
```

<a id="sym-385044"></a>

## UNiagaraNode::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 791 · function

```
void UNiagaraNode::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 791–797

```
793 Если (bRecursive)
795   Вызывает OutHistory.VisitInputPins(this, bFilterForCompilation)
```

<a id="sym-385045"></a>

## UNiagaraNode::GetOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 799 · function

```
UEdGraphPin * UNiagaraNode::GetOutputPin(int32 OutputIndex) const
```

AST · строки 799–817

```
801 Цикл — for (int32 PinIndex = 0, FoundOutputs = 0; PinIndex < Pins.Num(); PinIndex++)
803   Если (Pins[PinIndex]->Direction == EGPD_Output)
805     Если (OutputIndex == FoundOutputs)
807       Возвращает Pins[PinIndex]
809     Иначе
811       Операция — FoundOutputs++
816 Возвращает NULL
```

<a id="sym-385046"></a>

## UNiagaraNode::GetPinByPersistentGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 819 · function

```
UEdGraphPin * UNiagaraNode::GetPinByPersistentGuid(const FGuid & InPersistentGuid) const
```

AST · строки 819–830

```
821 Перебор — for (UEdGraphPin* Pin : Pins)
823   Если (InPersistentGuid == Pin->PersistentGuid)
825     Возвращает Pin
829 Возвращает nullptr
```

<a id="sym-385047"></a>

## UNiagaraNode::NumericResolutionByPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 832 · function

```
void UNiagaraNode::NumericResolutionByPins(const UEdGraphSchema_Niagara * Schema,TArrayView<UEdGraphPin * const> InputPins,TArrayView<UEdGraphPin * const> OutputPins,bool bFixInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

AST · строки 832–925

```
835 Объявляет — TArray<FNiagaraTypeDefinition> InputTypes;
836 Объявляет — TArray<FNiagaraTypeDefinition> OutputTypes;
838 Объявляет — TArray<FNiagaraTypeDefinition> NonNumericInputs;
839 Перебор — for (UEdGraphPin* InputPin : InputPins)
841   Объявляет — FNiagaraTypeDefinition InputPinType = Schema->PinToTypeDefinition(InputPin);
842   Если (InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticType)
847     Если (InputPinType == FNiagaraTypeDefinition::GetGenericNumericDef() && InputPin->LinkedTo.Num() == 1)
849       Объявляет — UEdGraphPin* InputPinLinkedPin = InputPin->LinkedTo[0];
850       Объявляет — FNiagaraTypeDefinition InputPinLinkedPinType = Schema->PinToTypeDefinition(InputPinLinkedPin);
851       Если (InputPinLinkedPinType.IsValid())
853         Если (InputPinLinkedPinType == FNiagaraTypeDefinition::GetGenericNumericDef() && PinCache)
855           Объявляет — FNiagaraTypeDefinition* FoundDef = PinCache->Find(TPair<FGuid, UEdGraphNode*>(InputPinLinkedPin->PinId, InputPinLinkedPin->GetOwningNode()));
856           Если (FoundDef && FoundDef->IsValid())
858             Записывает в InputPinLinkedPinType значение *FoundDef
863         Объявляет — FEdGraphPinType PinType = Schema->TypeDefinitionToPinType(InputPinLinkedPinType);
864         Если (bFixInline)
866           Записывает в InputPin->PinType значение PinType
868         Записывает в InputPinType значение InputPinLinkedPinType
872     Если (InputPinType != FNiagaraTypeDefinition::GetGenericNumericDef())
874       Вызывает NonNumericInputs.Add(InputPinType)
877   Вызывает InputTypes.Add(InputPinType)
881 Перебор — for (UEdGraphPin* OutputPin : OutputPins)
883   Объявляет — FNiagaraTypeDefinition OutputPinType = Schema->PinToTypeDefinition(OutputPin);
884   Объявляет — ENiagaraNumericOutputTypeSelectionMode NumericMode = GetNumericOutputTypeSelectionMode();
885   Если (NonNumericInputs.Num() > 0 && NumericMode != ENiagaraNumericOutputTypeSelectionMode::None)
887     Объявляет — FNiagaraTypeDefinition OutputNumericType;
888     Если (NumericMode == ENiagaraNumericOutputTypeSelectionMode::Custom)
890       Записывает в OutputNumericType значение ResolveCustomNumericType(NonNumericInputs)
892     Иначе
894       Записывает в OutputNumericType значение FNiagaraTypeDefinition::GetNumericOutputType(NonNumericInputs, NumericMode)
896     Если (OutputNumericType != FNiagaraTypeDefinition::GetGenericNumericDef())
898       Если (OutputPinType == FNiagaraTypeDefinition::GetGenericNumericDef())
900         Объявляет — FEdGraphPinType PinType = Schema->TypeDefinitionToPinType(OutputNumericType);
901         Если (bFixInline)
903           Записывает в OutputPin->PinType значение PinType
905         Записывает в OutputPinType значение OutputNumericType
909   Вызывает OutputTypes.Add(OutputPinType)
913 Если (PinCache)
915   Объявляет — int32 j;
916   Цикл — for (j = 0; j < InputPins.Num(); j++)
918     Вызывает PinCache->Add(TPair<FGuid, UEdGraphNode*>(InputPins[j]->PinId, InputPins[j]->GetOwningNode()), InputTypes[j])
920   Цикл — for (j = 0; j < OutputPins.Num(); j++)
922     Вызывает PinCache->Add(TPair<FGuid, UEdGraphNode*>(OutputPins[j]->PinId, OutputPins[j]->GetOwningNode()), OutputTypes[j])
```

<a id="sym-385048"></a>

## UNiagaraNode::ResolveCustomNumericType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 927 · function

```
FNiagaraTypeDefinition UNiagaraNode::ResolveCustomNumericType(const TArray<FNiagaraTypeDefinition> &) const
```

AST · строки 927–931

```
929 Вызывает checkf(false, TEXT("Not implemented for node type"))
930 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-385049"></a>

## UNiagaraNode::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 934 · function

```
void UNiagaraNode::ResolveNumerics(const UEdGraphSchema_Niagara * Schema,bool bSetInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

AST · строки 934–942

```
937 Объявляет — FPinCollectorArray InputPins;
938 Вызывает GetInputPins(InputPins)
939 Объявляет — FPinCollectorArray OutputPins;
940 Вызывает GetOutputPins(OutputPins)
941 Вызывает NumericResolutionByPins(Schema, InputPins, OutputPins, bSetInline, PinCache)
```

<a id="sym-385050"></a>

## UNiagaraNode::GetWildcardPinHoverConnectionTextAddition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 944 · function

```
void UNiagaraNode::GetWildcardPinHoverConnectionTextAddition(const UEdGraphPin * WildcardPin,const UEdGraphPin * OtherPin,ECanCreateConnectionResponse ConnectionResponse,FString & OutString) const
```

AST · строки 944–947

```
945 Пустое тело функции.
```

<a id="sym-385051"></a>

## UNiagaraNode::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 949 · function

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNode::GetNumericOutputTypeSelectionMode() const
```

AST · строки 949–952

```
951 Возвращает ENiagaraNumericOutputTypeSelectionMode::None
```

<a id="sym-385052"></a>

## UNiagaraNode::TraceOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 954 · function

```
UEdGraphPin * UNiagaraNode::TraceOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace)
```

AST · строки 954–963

```
956 Если (LocallyOwnedOutputPin == nullptr)
958   Возвращает nullptr
961 Объявляет — UNiagaraNode* LinkedNode = CastChecked<UNiagaraNode>(LocallyOwnedOutputPin->GetOwningNode());
962 Возвращает LinkedNode->GetTracedOutputPin(LocallyOwnedOutputPin, bFilterForCompilation, OutNodesVisitedDuringTrace)
```

<a id="sym-385053"></a>

## UNiagaraNode::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 965 · function

```
UEdGraphPin * UNiagaraNode::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace) const
```

AST · строки 965–972

```
967 Если (OutNodesVisitedDuringTrace != nullptr)
969   Вызывает OutNodesVisitedDuringTrace->Add(this)
971 Возвращает LocallyOwnedOutputPin
```

<a id="sym-385054"></a>

## UNiagaraNode::SubstituteCompiledPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 975 · function

```
bool UNiagaraNode::SubstituteCompiledPin(FTranslator * Translator,UEdGraphPin ** LocallyOwnedPin)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 975–978

```
977 Возвращает false
```

<a id="sym-385055"></a>

## UNiagaraNode::RouteParameterMapAroundMe

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 980 · function

```
void UNiagaraNode::RouteParameterMapAroundMe(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive) const
```

AST · строки 980–1015

```
982 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
984 Объявляет — FPinCollectorArray InputPins;
985 Вызывает GetInputPins(InputPins)
986 Объявляет — FPinCollectorArray OutputPins;
987 Вызывает GetOutputPins(OutputPins)
989 Объявляет — const UEdGraphPin* InputPin = nullptr;
990 Объявляет — const UEdGraphPin* OutputPin = nullptr;
992 Перебор — for (const UEdGraphPin* Pin : InputPins)
994   Если (Schema->PinToTypeDefinition(Pin) == FNiagaraTypeDefinition::GetParameterMapDef())
996     Записывает в InputPin значение Pin
997     Выходит из ближайшего цикла или switch — break;
1001 Перебор — for (const UEdGraphPin* Pin : OutputPins)
1003   Если (Schema->PinToTypeDefinition(Pin) == FNiagaraTypeDefinition::GetParameterMapDef())
1005     Записывает в OutputPin значение Pin
1006     Выходит из ближайшего цикла или switch — break;
1010 Если (InputPin != nullptr && OutputPin != nullptr && InputPin->LinkedTo.Num() != 0)
1012   Объявляет — int32 PMIdx = OutHistory.TraceParameterMapOutputPin(InputPin->LinkedTo[0]);
1013   Вызывает OutHistory.RegisterParameterMapPin(PMIdx, OutputPin)
```

<a id="sym-385056"></a>

## UNiagaraNode::RegisterPassthroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1017 · function

```
void UNiagaraNode::RegisterPassthroughPin(FNiagaraParameterMapHistoryBuilder & OutHistory,UEdGraphPin * InputPin,UEdGraphPin * OutputPin,bool bFilterForCompilation,bool bVisitInputPin) const
```

AST · строки 1017–1050

```
1019 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
1020 Если (bVisitInputPin)
1021   Вызывает OutHistory.VisitInputPin(InputPin, bFilterForCompilation)
1023 Объявляет — FNiagaraTypeDefinition InDef = Schema->PinToTypeDefinition(InputPin);
1024 Объявляет — FNiagaraTypeDefinition OutDef = Schema->PinToTypeDefinition(OutputPin);
1026 Если (InputPin && InDef == FNiagaraTypeDefinition::GetParameterMapDef() && OutDef == FNiagaraTypeDefinition::GetParameterMapDef() && InputPin->LinkedTo.Num() > 0)
1028   Объявляет — int32 PMIdx = OutHistory.TraceParameterMapOutputPin(InputPin->LinkedTo[0]);
1029   Вызывает OutHistory.RegisterParameterMapPin(PMIdx, OutputPin)
1031 Иначе
1031   Если (InputPin && InDef.IsStatic() && InputPin->LinkedTo.Num() > 0)
1033     Объявляет — int32 ConstantIdx = OutHistory.GetConstantFromOutputPin(InputPin->LinkedTo[0]);
1034     Вызывает OutHistory.RegisterConstantPin(ConstantIdx, InputPin)
1036     Если (OutputPin && OutDef == InDef)
1038       Вызывает OutHistory.RegisterConstantPin(ConstantIdx, OutputPin)
1041   Иначе
1041     Если (InputPin && InDef.IsStatic() && InputPin->LinkedTo.Num() == 0)
1043       Объявляет — int32 ConstantIdx = OutHistory.AddOrGetConstantFromValue(InputPin->DefaultValue);
1044       Вызывает OutHistory.RegisterConstantPin(ConstantIdx, InputPin)
1045       Если (OutputPin && OutDef == InDef)
1047         Вызывает OutHistory.RegisterConstantPin(ConstantIdx, OutputPin)
```

<a id="sym-385057"></a>

## UNiagaraNode::GetTooltipTextForKnownPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1052 · function

```
bool UNiagaraNode::GetTooltipTextForKnownPin(const UEdGraphPin & Pin,FText & OutTooltip) const
```

AST · строки 1052–1073

```
1054 Объявляет — const UNiagaraGraph* NiagaraGraph = Cast<UNiagaraGraph>(GetGraph());
1055 Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(NiagaraGraph->GetSchema());
1056 Если (Schema)
1058   Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(&Pin);
1059   Объявляет — FNiagaraVariable Var(TypeDef, Pin.PinName);
1062   Если (const FNiagaraVariableMetaData* VariableMetaData = FNiagaraConstants::GetConstantMetaData(Var))
1064     Объявляет — FText Text = VariableMetaData->Description;
1065     Если (Text.IsEmptyOrWhitespace() == false)
1067       Записывает в OutTooltip значение FText::Format(LOCTEXT("KnownPinHoverTooltip", "{0}\nType: {1}"), Text, TypeDef.GetNameText())
1068       Возвращает true
1072 Возвращает false
```

<a id="sym-385058"></a>

## UNiagaraNode::OnVisualsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1075 · function

```
UNiagaraNode::FOnNodeVisualsChanged & UNiagaraNode::OnVisualsChanged()
```

Границы Ctags · строки 1075–1078

```
1077 Возвращает VisualsChangedDelegate
```

<a id="sym-385059"></a>

## UNiagaraNode::UpdateCompileHashForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1080 · function

```
void UNiagaraNode::UpdateCompileHashForNode(FSHA1 & HashState) const
```

AST · строки 1080–1083

```
1082 Вызывает HashState.Update((const uint8*)&ChangeId, sizeof(FGuid))
```

<a id="sym-385060"></a>

## UNiagaraNode::GatherForLocalization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1086 · function

```
void UNiagaraNode::GatherForLocalization(FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags) const
```

Передаёт управление Super::GatherForLocalization с аргументами PropertyLocalizationDataGatherer, GatherTextFlags | EPropertyLocalizationGathererTextFlags::ForceEditorOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1086–1090

```
1089 Вызывает Super::GatherForLocalization(PropertyLocalizationDataGatherer, GatherTextFlags | EPropertyLocalizationGathererTextFlags::ForceEditorOnly)
```

<a id="sym-385061"></a>

## UNiagaraNode::GetCompilationInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1093 · function

```
void UNiagaraNode::GetCompilationInputPins(FPinCollectorArray & InputPins) const
```

AST · строки 1093–1102

```
1095 Перебор — for (UEdGraphPin* Pin : Pins)
1097   Если (Pin->Direction == EGPD_Input && !Pin->bOrphanedPin)
1099     Вызывает InputPins.Add(Pin)
```

<a id="sym-385062"></a>

## UNiagaraNode::GetCompilationOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNode.cpp, строка 1104 · function

```
void UNiagaraNode::GetCompilationOutputPins(FPinCollectorArray & OutputPins) const
```

AST · строки 1104–1113

```
1106 Перебор — for (UEdGraphPin* Pin : Pins)
1108   Если (Pin->Direction == EGPD_Output && !Pin->bOrphanedPin)
1110     Вызывает OutputPins.Add(Pin)
```

<a id="sym-385063"></a>

## UNiagaraNodeAssignment::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 27 · function

```
void UNiagaraNodeAssignment::AllocateDefaultPins()
```

AST · строки 27–31

```
29 Вызывает GenerateScript()
30 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-385064"></a>

## UNiagaraNodeAssignment::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 33 · function

```
FText UNiagaraNodeAssignment::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 33–36

```
35 Возвращает Title
```

<a id="sym-385065"></a>

## UNiagaraNodeAssignment::RefreshTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 38 · function

```
void UNiagaraNodeAssignment::RefreshTitle()
```

AST · строки 38–52

```
40 Если (AssignmentTargets.Num() == 1)
42   Записывает в Title значение FText::Format(LOCTEXT("NodeTitleSingle", "Set {0}"), FNiagaraParameterUtilities::FormatParameterNameForTextDisplay(AssignmentTargets[0].GetName()))
44 Иначе
44   Если (AssignmentTargets.Num() > 1)
46     Записывает в Title значение FText::Format(LOCTEXT("NodeTitleMultiple", "Set {0} (+{1})"), FNiagaraParameterUtilities::FormatParameterNameForTextDisplay(AssignmentTargets[0].GetName()), AssignmentTargets.Num() - 1)
48   Иначе
50     Записывает в Title значение LOCTEXT("NodeTitle", "Set Parameters")
```

<a id="sym-385066"></a>

## UNiagaraNodeAssignment::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 54 · function

```
FText UNiagaraNodeAssignment::GetTooltipText() const
```

AST · строки 54–66

```
56 Объявляет — FText BaseText = LOCTEXT("NodeTooltipFormat", "Sets these parameters in the stack:");
58 Объявляет — TArray<FText> TargetNames;
59 Вызывает TargetNames.Add(BaseText)
60 Перебор — for (const FNiagaraVariable& Var : AssignmentTargets)
62   Вызывает TargetNames.Add(FText::Format(LOCTEXT("Indent", "\t{0}"), FNiagaraParameterUtilities::FormatParameterNameForTextDisplay(Var.GetName())))
65 Возвращает FText::Join(FText::FromString("\n"), TargetNames)
```

<a id="sym-385067"></a>

## UNiagaraNodeAssignment::CreateAddParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 68 · function

```
TSharedRef<SWidget> UNiagaraNodeAssignment::CreateAddParameterMenu(const TSharedPtr<SComboButton> & AddButton)
```

AST · строки 68–76

```
70 Объявляет — TSharedPtr<FNiagaraSystemToolkitParameterPanelViewModel> ParameterPanelViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemToolkitParameterPanelViewModel>::GetExistingViewModelForObject(GetTypedOuter<UNiagaraSystem>());
71 Если (ParameterPanelViewModel.IsValid())
73   Возвращает ParameterPanelViewModel->CreateAddParameterMenuForAssignmentNode(this, AddButton)
75 Возвращает SNullWidget::NullWidget
```

<a id="sym-385068"></a>

## UNiagaraNodeAssignment::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 78 · function

```
bool UNiagaraNodeAssignment::RefreshFromExternalChanges()
```

AST · строки 78–91

```
80 Вызывает Modify(false)
81 Если (FunctionScript != nullptr)
83   Вызывает FunctionScript->Modify(false)
85 Записывает в FunctionScript значение nullptr
86 Вызывает GenerateScript()
87 Вызывает ReallocatePins()
88 Вызывает RefreshTitle()
89 Вызывает OnInputsChangedDelegate.Broadcast()
90 Возвращает true
```

<a id="sym-385069"></a>

## UNiagaraNodeAssignment::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 93 · function

```
void UNiagaraNodeAssignment::PostLoad()
```

AST · строки 93–261

```
95 Вызывает Super::PostLoad()
97 Объявляет — bool NeedsScriptRefresh = false;
100 Если (AssignmentTarget_DEPRECATED.IsValid() && AssignmentTargets.Num() == 0)
102   Вызывает AssignmentTargets.Add(AssignmentTarget_DEPRECATED)
103   Вызывает AssignmentDefaultValues.Add(AssignmentDefaultValue_DEPRECATED)
104   Записывает в OldFunctionCallName значение FunctionDisplayName
105   Вызывает FunctionDisplayName.Empty()
106   Вызывает RefreshFromExternalChanges()
108   Вызывает UE_LOGF(LogNiagaraEditor, Log, "Found old Assignment Node, converting variable \"%ls\" in \"%ls\"", *AssignmentTarget_DEPRECATED.GetName().ToString(), *GetFullName())
110   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
114   Объявляет — TMap<FNiagaraVariable, FNiagaraVariable> Converted;
115   Объявляет — FNiagaraParameterHandle TargetHandle(AssignmentTarget_DEPRECATED.GetName());
116   Объявляет — FString VarNamespace = TargetHandle.GetNamespace().ToString();
118   Объявляет — FNiagaraVariable RemapVar = FNiagaraVariable(AssignmentTarget_DEPRECATED.GetType(), *(OldFunctionCallName + TEXT(".") + TargetHandle.GetName().ToString()));
119   Объявляет — FNiagaraVariable NewVar = FNiagaraUtilities::ResolveAliases(RemapVar, FNiagaraAliasContext().ChangeModuleName(OldFunctionCallName, FunctionDisplayName + TEXT(".") + VarNamespace));
120   Вызывает Converted.Add(RemapVar, NewVar)
122   Объявляет — bool bConvertedAnything = false;
125   Объявляет — UEdGraphPin* Pin = GetInputPin(0);
126   Если (Pin != nullptr && Pin->LinkedTo.Num() == 1)
129     Если (UNiagaraNodeParameterMapSet* SetNode = Cast<UNiagaraNodeParameterMapSet>(Pin->LinkedTo[0]->GetOwningNode()))
131       Вызывает SetNode->ConditionalPostLoad()
133       Объявляет — FPinCollectorArray InputPins;
134       Вызывает SetNode->GetInputPins(InputPins)
136       Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
137       Перебор — for (UEdGraphPin* InputPin : InputPins)
139         Объявляет — FNiagaraVariable Var = NiagaraSchema->PinToNiagaraVariable(InputPin, false);
140         Если (Var.GetName() == RemapVar.GetName())
142           Если (NewVar != Var)
144             Вызывает SetNode->SetPinName(InputPin, NewVar.GetName())
145             Вызывает UE_LOGF(LogNiagaraEditor, Log, "Converted Set pin variable \"%ls\" to \"%ls\" in \"%ls\"", *Var.GetName().ToString(), *NewVar.GetName().ToString(), *GetFullName())
146             Записывает в bConvertedAnything значение true
151     Иначе
151       Если (Pin->LinkedTo[0]->GetOwningNode())
154         Вызывает UE_LOGF(LogNiagaraEditor, Log, "Found node \"%ls\" attached to assignment \"%ls\" variable %ls", *Pin->LinkedTo[0]->GetOwningNode()->GetFullName(), *GetFullName(), *NewVar.GetName().ToString())
159   Если (Converted.Num() != 0)
161     Объявляет — UNiagaraEmitter* Emitter = nullptr;
162     Объявляет — UNiagaraSystem* System = nullptr;
163     Объявляет — UObject* OuterObj = GetOuter();
164     Цикл с условием — while (OuterObj != nullptr)
166       Если (Emitter == nullptr)
168         Записывает в Emitter значение Cast<UNiagaraEmitter>(OuterObj)
170       Если (System == nullptr)
172         Записывает в System значение Cast<UNiagaraSystem>(OuterObj)
175       Записывает в OuterObj значение OuterObj->GetOuter()
179     Объявляет — TArray<UNiagaraScript*> Scripts;
180     Если (Emitter)
182       Если (UNiagaraScript* OuterScript = GetTypedOuter<UNiagaraScript>())
184         Вызывает OuterScript->GetOuterEmitter().GetEmitterData()->GetScripts(Scripts, false)
186       Иначе
186         Если (UNiagaraScriptSource* OuterSource = GetTypedOuter<UNiagaraScriptSource>())
188           Вызывает OuterSource->GetOuterEmitter().GetEmitterData()->GetScripts(Scripts, false)
190         Иначе
192           Вызывает ensureMsgf(false, TEXT("Unable to find path from emitter %s to %s"), *Emitter->GetPathName(), *this->GetPathName())
195     Если (System)
197       Вызывает Scripts.Add(System->GetSystemSpawnScript())
198       Вызывает Scripts.Add(System->GetSystemUpdateScript())
201     Перебор — for (UNiagaraScript* Script : Scripts)
203       Вызывает check(Script)
204       Если (Script->HasAnyFlags(RF_NeedPostLoad))
206         Вызывает Script->RapidIterationParameters.PostLoad(Script)
208       Если (Script->HandleVariableRenames(Converted, Emitter ? Emitter->GetUniqueEmitterName() : FString()))
210         Записывает в bConvertedAnything значение true
215   Если (!bConvertedAnything)
217     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Found old Assignment Node, nothing was attached???? variable \"%ls\" in \"%ls\"", *AssignmentTarget_DEPRECATED.GetName().ToString(), *GetFullName())
220 Иначе
222   Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
223   Если (NiagaraVer < FNiagaraCustomVersion::AssignmentNodeUsesBeginDefaults)
225     Записывает в NeedsScriptRefresh значение true
227   Если (NiagaraVer < FNiagaraCustomVersion::AssignmentNodeHasCorrectUsageBitmask)
229     Если (FunctionScript != nullptr)
231       Вызывает UpdateUsageBitmaskFromOwningScript()
236 Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
237 Если (NiagaraVer < FNiagaraCustomVersion::StandardizeParameterNames)
239   Перебор — for (FNiagaraVariable& AssignmentTarget : AssignmentTargets)
241     Объявляет — FName CurrentName = AssignmentTarget.GetName();
242     Объявляет — FName NewName = UNiagaraGraph::StandardizeName(CurrentName, ENiagaraScriptUsage::Module, false, true);
243     Вызывает AssignmentTarget.SetName(NewName)
245   Записывает в NeedsScriptRefresh значение true
249 Если (PostLoad_LWCFixup(NiagaraVer))
251   Записывает в NeedsScriptRefresh значение true
254 Если (NeedsScriptRefresh)
256   Записывает в FunctionScript значение nullptr
257   Вызывает GenerateScript()
260 Вызывает RefreshTitle()
```

<a id="sym-385070"></a>

## UNiagaraNodeAssignment::PostLoad_LWCFixup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 263 · function

```
bool UNiagaraNodeAssignment::PostLoad_LWCFixup(int32 NiagaraVersion)
```

AST · строки 263–314

```
265 Объявляет — bool NeedsScriptRefresh = false;
267 Объявляет — const TArray<FNiagaraVariable>& OldTypes = FNiagaraConstants::GetOldPositionTypeVariables();
268 Объявляет — const FEdGraphPinType PositionPinType = UEdGraphSchema_Niagara::TypeDefinitionToPinType(FNiagaraTypeDefinition::GetPositionDef());
270 Перебор — for (FNiagaraVariable& AssignmentTarget : AssignmentTargets)
272   Если (OldTypes.Contains(AssignmentTarget))
274     Вызывает AssignmentTarget.SetType(FNiagaraTypeDefinition::GetPositionDef())
276     Объявляет — FNameBuilder ExternalVariableNameBuilder;
277     Вызывает ExternalVariableNameBuilder.Append(FunctionDisplayName)
278     Вызывает ExternalVariableNameBuilder.Append(TEXT("."))
279     Вызывает AssignmentTarget.GetName().AppendString(ExternalVariableNameBuilder)
281     Объявляет — FName ExternalVariableName(ExternalVariableNameBuilder);
286     Если (UEdGraphPin* InputPin = GetInputPin(0))
288       Если (UEdGraphPin* ConnectedPin = InputPin->LinkedTo.IsEmpty() ? nullptr : InputPin->LinkedTo[0])
290         Если (UNiagaraNodeParameterMapSet* SetNode = Cast<UNiagaraNodeParameterMapSet>(ConnectedPin->GetOwningNode()))
292           Вызывает SetNode->ConditionalPostLoad()
295           Объявляет — FPinCollectorArray SetNodeInputPins;
296           Вызывает SetNode->GetInputPins(SetNodeInputPins)
297           Перебор — for (UEdGraphPin* SetNodeInputPin : SetNodeInputPins)
299             Объявляет — FNiagaraVariable SetNodeInputVariable = UEdGraphSchema_Niagara::PinToNiagaraVariable(SetNodeInputPin);
300             Если (SetNodeInputVariable.IsValid() && SetNodeInputVariable.GetName() == ExternalVariableName)
302               Записывает в SetNodeInputPin->PinType значение PositionPinType
309     Записывает в NeedsScriptRefresh значение true
313 Возвращает NeedsScriptRefresh
```

<a id="sym-385071"></a>

## UNiagaraNodeAssignment::DeclareConstructClasses

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 317 · function

```
void UNiagaraNodeAssignment::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 317–328

```
319 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
320 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraGraph::StaticClass()))
321 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraNodeInput::StaticClass()))
322 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraNodeOutput::StaticClass()))
323 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraNodeParameterMapGet::StaticClass()))
324 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraNodeParameterMapSet::StaticClass()))
325 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraScript::StaticClass()))
326 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraScriptSource::StaticClass()))
327 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNiagaraScriptVariable::StaticClass()))
```

<a id="sym-385072"></a>

## UNiagaraNodeAssignment::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 331 · function

```
void UNiagaraNodeAssignment::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

Передаёт управление Super::BuildParameterMapHistory с аргументами OutHistory, bRecursive, bFilterForCompilation. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает Super::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
```

<a id="sym-385073"></a>

## UNiagaraNodeAssignment::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 336 · function

```
void UNiagaraNodeAssignment::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

AST · строки 336–340

```
337 Пустое тело функции.
```

<a id="sym-385074"></a>

## UNiagaraNodeAssignment::GenerateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 342 · function

```
void UNiagaraNodeAssignment::GenerateScript()
```

AST · строки 342–354

```
344 Если (FunctionScript == nullptr)
346   Записывает в FunctionScript значение NewObject<UNiagaraScript>(this, FName(*(TRANSLATOR_SET_VARIABLES_UNDERSCORE_STR + NodeGuid.ToString())), RF_Transactional)
347   Вызывает FunctionScript->CheckVersionDataAvailable()
348   Вызывает FunctionScript->SetUsage(ENiagaraScriptUsage::Module)
349   Записывает в GetScriptData()->Description значение LOCTEXT("AssignmentNodeDesc", "Sets one or more variables in the stack.")
350   Вызывает InitializeScript(FunctionScript)
351   Вызывает UpdateUsageBitmaskFromOwningScript()
352   Вызывает ComputeNodeName()
```

<a id="sym-385075"></a>

## UNiagaraNodeAssignment::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 356 · function

```
void UNiagaraNodeAssignment::AddParameter(FNiagaraVariable InVar,FString InDefaultValue)
```

AST · строки 356–379

```
358 Объявляет — const FText TransactionDesc = FText::Format(LOCTEXT("SetFunctionTransactionDesc", "Add the parameter {0}."), FText::FromName(InVar.GetName()));
359 Объявляет — FScopedTransaction ScopedTransaction(TransactionDesc);
362 Вызывает Modify()
363 Вызывает FunctionScript->Modify()
364 Объявляет — UNiagaraScriptSource* Source = GetFunctionScriptSource();
365 Вызывает Source->Modify()
366 Вызывает Source->NodeGraph->Modify()
367 Перебор — for (UEdGraphNode* Node : Source->NodeGraph->Nodes)
369   Вызывает Node->Modify()
372 Вызывает AddAssignmentTarget(InVar, &InDefaultValue)
374 Вызывает RefreshFromExternalChanges()
375 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
377 Вызывает RefreshTitle()
378 Вызывает AssignmentTargetsChangedDelegate.Broadcast()
```

<a id="sym-385076"></a>

## UNiagaraNodeAssignment::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 381 · function

```
void UNiagaraNodeAssignment::RemoveParameter(const FNiagaraVariable & InVar)
```

AST · строки 381–409

```
383 Объявляет — const FText TransactionDesc = FText::Format(LOCTEXT("RemoveFunctionTransactionDesc", "Remove the parameter {0}."), FText::FromName(InVar.GetName()));
384 Объявляет — FScopedTransaction ScopedTransaction(TransactionDesc);
387 Вызывает Modify()
388 Вызывает FunctionScript->Modify()
389 Объявляет — UNiagaraScriptSource* Source = GetFunctionScriptSource();
390 Вызывает Source->Modify()
391 Вызывает Source->NodeGraph->Modify()
392 Перебор — for (UEdGraphNode* Node : Source->NodeGraph->Nodes)
394   Вызывает Node->Modify()
397 Объявляет — int32 Index = INDEX_NONE;
398 Если (AssignmentTargets.Find(InVar, Index))
400   Вызывает AssignmentTargets.RemoveAt(Index)
401   Вызывает AssignmentDefaultValues.RemoveAt(Index)
404 Вызывает RefreshFromExternalChanges()
405 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
407 Вызывает RefreshTitle()
408 Вызывает AssignmentTargetsChangedDelegate.Broadcast()
```

<a id="sym-385077"></a>

## UNiagaraNodeAssignment::UpdateUsageBitmaskFromOwningScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 411 · function

```
void UNiagaraNodeAssignment::UpdateUsageBitmaskFromOwningScript()
```

AST · строки 411–414

```
413 Записывает в FunctionScript->GetScriptData(SelectedScriptVersion)->ModuleUsageBitmask значение CalculateScriptUsageBitmask()
```

<a id="sym-385078"></a>

## UNiagaraNodeAssignment::InitializeScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 416 · function

```
void UNiagaraNodeAssignment::InitializeScript(UNiagaraScript * NewScript)
```

AST · строки 416–605

```
418 Если (NewScript != NULL)
420   Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(NewScript->GetLatestSource());
422   Если (nullptr == Source)
424     Записывает в Source значение NewObject<UNiagaraScriptSource>(NewScript, NAME_None, RF_Transactional)
425     Вызывает NewScript->SetSource(Source, SelectedScriptVersion)
428   Объявляет — UNiagaraGraph* CreatedGraph = Source->NodeGraph;
429   Если (nullptr == CreatedGraph)
431     Записывает в CreatedGraph значение NewObject<UNiagaraGraph>(Source, NAME_None, RF_Transactional)
432     Записывает в Source->NodeGraph значение CreatedGraph
434   Вызывает CreatedGraph->Modify()
436   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
437   Вызывает CreatedGraph->FindInputNodes(InputNodes)
439   Объявляет — UNiagaraNodeInput* InputMapInputNode;
440   Объявляет — UNiagaraNodeInput** InputMapInputNodePtr = InputNodes.FindByPredicate([](UNiagaraNodeInput* InputNode) { return InputNode->Usage == ENiagaraInputNodeUsage::Parameter && InputNode->Input.GetType() == FNiagaraTypeDefinition::GetParameterMapDef() && InputNode->Input.GetName() == "InputMap"; });
444   Если (InputMapInputNodePtr == nullptr)
446     Объявляет — FGraphNodeCreator<UNiagaraNodeInput> InputNodeCreator(*CreatedGraph);
447     Записывает в InputMapInputNode значение InputNodeCreator.CreateNode()
448     Записывает в InputMapInputNode->Input значение FNiagaraVariable(FNiagaraTypeDefinition::GetParameterMapDef(), TEXT("InputMap"))
449     Записывает в InputMapInputNode->Usage значение ENiagaraInputNodeUsage::Parameter
450     Вызывает InputNodeCreator.Finalize()
452   Иначе
454     Записывает в InputMapInputNode значение *InputMapInputNodePtr
457   Объявляет — UNiagaraNodeInput* BeginDefaultsInputNode;
458   Объявляет — UNiagaraNodeInput** BeginDefaultsInputNodePtr = InputNodes.FindByPredicate([](UNiagaraNodeInput* InputNode) { return InputNode->Usage == ENiagaraInputNodeUsage::TranslatorConstant && InputNode->Input == TRANSLATOR_PARAM_BEGIN_DEFAULTS; });
462   Если (BeginDefaultsInputNodePtr == nullptr)
464     Объявляет — FGraphNodeCreator<UNiagaraNodeInput> InputNodeCreator(*CreatedGraph);
465     Записывает в BeginDefaultsInputNode значение InputNodeCreator.CreateNode()
466     Записывает в BeginDefaultsInputNode->Input значение TRANSLATOR_PARAM_BEGIN_DEFAULTS
467     Записывает в BeginDefaultsInputNode->Usage значение ENiagaraInputNodeUsage::TranslatorConstant
468     Записывает в BeginDefaultsInputNode->ExposureOptions.bCanAutoBind значение true
469     Записывает в BeginDefaultsInputNode->ExposureOptions.bHidden значение true
470     Записывает в BeginDefaultsInputNode->ExposureOptions.bRequired значение false
471     Записывает в BeginDefaultsInputNode->ExposureOptions.bExposed значение false
472     Вызывает InputNodeCreator.Finalize()
474   Иначе
476     Записывает в BeginDefaultsInputNode значение *BeginDefaultsInputNodePtr
479   Объявляет — UNiagaraNodeOutput* OutputNode = CreatedGraph->FindOutputNode(ENiagaraScriptUsage::Module);
480   Если (OutputNode == nullptr)
482     Объявляет — FGraphNodeCreator<UNiagaraNodeOutput> OutputNodeCreator(*CreatedGraph);
483     Записывает в OutputNode значение OutputNodeCreator.CreateNode()
484     Объявляет — FNiagaraVariable ParamMapAttrib(FNiagaraTypeDefinition::GetParameterMapDef(), TEXT("OutputMap"));
485     Вызывает OutputNode->SetUsage(ENiagaraScriptUsage::Module)
486     Вызывает OutputNode->Outputs.Add(ParamMapAttrib)
487     Вызывает OutputNodeCreator.Finalize()
490   Объявляет — TArray<UNiagaraNodeParameterMapGet*> GetNodes;
491   Вызывает CreatedGraph->GetNodesOfClass(GetNodes)
493   Объявляет — TArray<UNiagaraNodeParameterMapSet*> SetNodes;
494   Вызывает CreatedGraph->GetNodesOfClass(SetNodes)
496   Если (SetNodes.Num() == 0)
498     Объявляет — FGraphNodeCreator<UNiagaraNodeParameterMapSet> InputNodeCreator(*CreatedGraph);
499     Объявляет — UNiagaraNodeParameterMapSet* InputNode = InputNodeCreator.CreateNode();
500     Вызывает InputNodeCreator.Finalize()
501     Вызывает SetNodes.Add(InputNode)
503     Вызывает InputMapInputNode->GetOutputPin(0)->MakeLinkTo(SetNodes[0]->GetInputPin(0))
504     Вызывает SetNodes[0]->GetOutputPin(0)->MakeLinkTo(OutputNode->GetInputPin(0))
509   Если (GetNodes.Num() == 0)
511     Объявляет — FGraphNodeCreator<UNiagaraNodeParameterMapGet> InputNodeCreator(*CreatedGraph);
512     Объявляет — UNiagaraNodeParameterMapGet* InputNode = InputNodeCreator.CreateNode();
513     Вызывает InputNodeCreator.Finalize()
514     Вызывает GetNodes.Add(InputNode)
516     Вызывает InputMapInputNode->GetOutputPin(0)->MakeLinkTo(GetNodes[0]->GetInputPin(0))
518   Если (GetNodes.Num() == 1)
520     Объявляет — FGraphNodeCreator<UNiagaraNodeParameterMapGet> InputNodeCreator(*CreatedGraph);
521     Объявляет — UNiagaraNodeParameterMapGet* InputNode = InputNodeCreator.CreateNode();
522     Вызывает InputNodeCreator.Finalize()
523     Вызывает GetNodes.Add(InputNode)
525     Вызывает BeginDefaultsInputNode->GetOutputPin(0)->MakeLinkTo(GetNodes[1]->GetInputPin(0))
529   Цикл с условием — while (!SetNodes[0]->IsAddPin(SetNodes[0]->GetInputPin(1)))
531     Вызывает SetNodes[0]->RemovePin(SetNodes[0]->GetInputPin(1))
534   Цикл с условием — while (!GetNodes[0]->IsAddPin(GetNodes[0]->GetOutputPin(0)))
536     Вызывает GetNodes[0]->RemovePin(GetNodes[0]->GetInputPin(0))
539   Цикл с условием — while (!GetNodes[1]->IsAddPin(GetNodes[1]->GetOutputPin(0)))
541     Вызывает GetNodes[1]->RemovePin(GetNodes[1]->GetInputPin(0))
544   Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
546   Цикл — for (int32 i = 0; i < AssignmentTargets.Num(); i++)
549     Объявляет — FName Name = AssignmentTargets[i].GetName();
550     Объявляет — FNiagaraTypeDefinition Type = AssignmentTargets[i].GetType();
551     Объявляет — FString DefaultValue = AssignmentDefaultValues[i];
553     Если (Name != NAME_None)
555       Объявляет — FNiagaraParameterHandle TargetHandle(Name);
556       Объявляет — UEdGraphPin* SetPin = SetNodes[0]->RequestNewTypedPin(EGPD_Input, Type, Name);
557       Объявляет — FString ModuleVarName = FString::Printf(TEXT("Module.%s"), *TargetHandle.GetParameterHandleString().ToString());
558       Объявляет — UEdGraphPin* GetPin = GetNodes[0]->RequestNewTypedPin(EGPD_Output, Type, *ModuleVarName);
559       Объявляет — FNiagaraVariable TargetVar = NiagaraSchema->PinToNiagaraVariable(GetPin, false);
560       Вызывает GetPin->MakeLinkTo(SetPin)
562       Если (!DefaultValue.IsEmpty())
564         Объявляет — UEdGraphPin* DefaultInputPin = GetNodes[0]->GetDefaultPin(GetPin);
566         Объявляет — FNiagaraVariable SeekVar = FNiagaraVariable(Type, FName(*DefaultValue));
567         Объявляет — const FNiagaraVariable* FoundVar = FNiagaraConstants::FindEngineConstant(SeekVar);
568         Если (FoundVar != nullptr)
570           Объявляет — UEdGraphPin* DefaultGetPin = GetNodes[1]->RequestNewTypedPin(EGPD_Output, Type, FoundVar->GetName());
571           Вызывает DefaultGetPin->MakeLinkTo(DefaultInputPin)
573         Иначе
575           Записывает в DefaultInputPin->bDefaultValueIsIgnored значение false
576           Записывает в DefaultInputPin->DefaultValue значение DefaultValue
580       Если (FNiagaraConstants::IsNiagaraConstant(AssignmentTargets[i]))
582         Если (const FNiagaraVariableMetaData* FoundMetaData = FNiagaraConstants::GetConstantMetaData(AssignmentTargets[i]))
584           Объявляет — FNiagaraVariableMetaData NewMetaData;
585           Объявляет — TOptional<FNiagaraVariableMetaData> ExistingMetaData = CreatedGraph->GetMetaData(TargetVar);
586           Если (ExistingMetaData.IsSet())
588             Записывает в NewMetaData значение ExistingMetaData.GetValue()
590           Записывает в NewMetaData.Description значение FoundMetaData->Description
591           Вызывает CreatedGraph->SetMetaData(TargetVar, NewMetaData)
595       Если (UNiagaraScriptVariable* ScriptVar = CreatedGraph->GetScriptVariable(TargetVar))
597         Записывает в ScriptVar->DefaultMode значение ENiagaraDefaultMode::Custom
598         Вызывает CreatedGraph->ScriptVariableChanged(TargetVar)
604 Вызывает RefreshTitle()
```

<a id="sym-385079"></a>

## UNiagaraNodeAssignment::InitializeScript::__anonfcd3a31b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 441 · function

```
UNiagaraNodeAssignment::InitializeScript::__anonfcd3a31b0102(UNiagaraNodeInput* InputNode)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — []
442 Возвращает InputNode->Usage == ENiagaraInputNodeUsage::Parameter && InputNode->Input.GetType() == FNiagaraTypeDefinition::GetParameterMapDef() && InputNode->Input.GetName() == "InputMap"
```

<a id="sym-385080"></a>

## UNiagaraNodeAssignment::InitializeScript::__anonfcd3a31b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 459 · function

```
UNiagaraNodeAssignment::InitializeScript::__anonfcd3a31b0202(UNiagaraNodeInput* InputNode)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — []
460 Возвращает InputNode->Usage == ENiagaraInputNodeUsage::TranslatorConstant && InputNode->Input == TRANSLATOR_PARAM_BEGIN_DEFAULTS
```

<a id="sym-385081"></a>

## UsageToBitmask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 607 · function

```
int32 UsageToBitmask(ENiagaraScriptUsage Usage)
```

AST · строки 607–610

```
609 Возвращает 1 << (int32)Usage
```

<a id="sym-385082"></a>

## UNiagaraNodeAssignment::CalculateScriptUsageBitmask

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 612 · function

```
int32 UNiagaraNodeAssignment::CalculateScriptUsageBitmask()
```

AST · строки 612–645

```
614 Объявляет — int32 UsageBitmask = 0;
615 Объявляет — UNiagaraNodeOutput* OutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(*this);
616 Если (OutputNode != nullptr)
618   Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::SystemSpawnScript) || UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::SystemUpdateScript))
621     Записывает в UsageBitmask значение UsageToBitmask(ENiagaraScriptUsage::SystemSpawnScript) | UsageToBitmask(ENiagaraScriptUsage::SystemUpdateScript)
625   Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::EmitterSpawnScript) || UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::EmitterUpdateScript))
628     Записывает в UsageBitmask значение UsageToBitmask(ENiagaraScriptUsage::EmitterSpawnScript) | UsageToBitmask(ENiagaraScriptUsage::EmitterUpdateScript)
632   Если (UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleSpawnScript) || UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleUpdateScript) || UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleEventScript) || UNiagaraScript::IsEquivalentUsage(OutputNode->GetUsage(), ENiagaraScriptUsage::ParticleSimulationStageScript))
637     Записывает в UsageBitmask значение UsageToBitmask(ENiagaraScriptUsage::ParticleSpawnScript) | UsageToBitmask(ENiagaraScriptUsage::ParticleUpdateScript) | UsageToBitmask(ENiagaraScriptUsage::ParticleEventScript) | UsageToBitmask(ENiagaraScriptUsage::ParticleSimulationStageScript)
644 Возвращает UsageBitmask
```

<a id="sym-385083"></a>

## UNiagaraNodeAssignment::FindAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 647 · function

```
int32 UNiagaraNodeAssignment::FindAssignmentTarget(const FName & InName,const FNiagaraTypeDefinition & InType)
```

AST · строки 647–661

```
649 Цикл — for (int32 i = 0; i < AssignmentTargets.Num(); i++)
651   Объявляет — FName Name = AssignmentTargets[i].GetName();
652   Объявляет — FNiagaraTypeDefinition Type = AssignmentTargets[i].GetType();
654   Если (InName == Name && InType == Type)
656     Возвращает i
660 Возвращает INDEX_NONE
```

<a id="sym-385084"></a>

## UNiagaraNodeAssignment::FindAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 663 · function

```
int32 UNiagaraNodeAssignment::FindAssignmentTarget(const FName & InName)
```

AST · строки 663–674

```
665 Цикл — for (int32 i = 0; i < AssignmentTargets.Num(); i++)
667   Если (InName == AssignmentTargets[i].GetName())
669     Возвращает i
673 Возвращает INDEX_NONE
```

<a id="sym-385085"></a>

## UNiagaraNodeAssignment::AddAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 676 · function

```
int32 UNiagaraNodeAssignment::AddAssignmentTarget(const FNiagaraVariable & InVar,const FString * InDefaultValue)
```

AST · строки 676–684

```
678 Объявляет — int32 IdxA = AssignmentTargets.AddDefaulted();
679 Объявляет — int32 IdxB = AssignmentDefaultValues.AddDefaulted();
680 Вызывает check(IdxA == IdxB)
681 Вызывает SetAssignmentTarget(IdxA, InVar, InDefaultValue)
682 Вызывает AssignmentTargetsChangedDelegate.Broadcast()
683 Возвращает IdxA
```

<a id="sym-385086"></a>

## UNiagaraNodeAssignment::SetAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 686 · function

```
bool UNiagaraNodeAssignment::SetAssignmentTarget(int32 Idx,const FNiagaraVariable & InVar,const FString * InDefaultValue)
```

AST · строки 686–707

```
688 Вызывает check(Idx < AssignmentTargets.Num())
690 Объявляет — bool bRetValue = false;
691 Если (InVar != AssignmentTargets[Idx])
693   Записывает в AssignmentTargets[Idx] значение InVar
694   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
695   Записывает в bRetValue значение true
698 Если (InDefaultValue != nullptr && AssignmentDefaultValues[Idx] != *InDefaultValue)
700   Записывает в AssignmentDefaultValues[Idx] значение *InDefaultValue
701   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
702   Записывает в bRetValue значение true
705 Вызывает AssignmentTargetsChangedDelegate.Broadcast()
706 Возвращает bRetValue
```

<a id="sym-385087"></a>

## UNiagaraNodeAssignment::RenameAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeAssignment.cpp, строка 709 · function

```
bool UNiagaraNodeAssignment::RenameAssignmentTarget(FName OldName,FName NewName)
```

AST · строки 709–731

```
711 Перебор — for (FNiagaraVariable& AssignmentTarget : AssignmentTargets)
714   Если (AssignmentTarget.GetName() == OldName)
716     Вызывает Modify()
717     Если (FunctionScript != nullptr)
719       Вызывает FunctionScript->Modify()
720       Вызывает GetFunctionScriptSource()->Modify()
723     Вызывает AssignmentTarget.SetName(NewName)
724     Вызывает RefreshTitle()
725     Вызывает AssignmentTargetsChangedDelegate.Broadcast()
726     Возвращает true
730 Возвращает false
```

<a id="sym-385088"></a>

## FNiagaraConvertEntry::FNiagaraConvertEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 27 · function

```
FNiagaraConvertEntry::FNiagaraConvertEntry(const FGuid & InPinId,const FName & InName,const FNiagaraTypeDefinition & InType,UEdGraphPin * InPin)
```

AST · строки 27–27

```
27 Инициализирует — : PinId(InPinId), Name(InName), Pin(InPin)
27 Пустое тело функции.
```

<a id="sym-385089"></a>

## FNiagaraConvertEntry::ResolveConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 29 · function

```
void FNiagaraConvertEntry::ResolveConnections(const TArray<FNiagaraConvertConnection> & InConnections,TArray<FString> & OutMissingConnections,int32 ConnectionDepth=0)
```

AST · строки 29–98

```
31 Объявляет — TArray<FNiagaraConvertConnection> CandidateConnections;
32 Перебор — for (const FNiagaraConvertConnection& Connection : InConnections)
34   Если (Connection.DestinationPinId == PinId)
37     Если (ConnectionDepth == 0 && Connection.DestinationPath.Num() == 0)
39       Записывает в bConnected значение true
40       Выходит из ближайшего цикла или switch — break;
42     Иначе
42       Если ((Connection.DestinationPath.Num() == (ConnectionDepth+1) && Connection.DestinationPath[ConnectionDepth] == Name))
44         Записывает в bConnected значение true
45         Выходит из ближайшего цикла или switch — break;
48     Если (ConnectionDepth == 0 || (ConnectionDepth > 0 && Connection.DestinationPath.Num() > ConnectionDepth && Connection.DestinationPath[ConnectionDepth] == Name))
50       Вызывает CandidateConnections.Add(Connection)
55 Если (bConnected == true)
57   Завершает вызов без значения
61 Если (Children.Num() > 0)
63   Если (CandidateConnections.Num() > 0)
65     Объявляет — TArray <FString> MissingConnectionsChildren;
66     Объявляет — int32 NumConnected = 0;
67     Перебор — for (FNiagaraConvertEntry& Entry : Children)
69       Вызывает Entry.ResolveConnections(CandidateConnections, MissingConnectionsChildren, 1 + ConnectionDepth)
71       Если (Entry.bConnected)
73         Операция — NumConnected++
77     Если (NumConnected == Children.Num())
79       Записывает в bConnected значение true
81     Иначе
83       Перебор — for (const FString& MissingConnectionStr : MissingConnectionsChildren)
85         Вызывает OutMissingConnections.Emplace(Name.ToString() + TEXT(".") + MissingConnectionStr)
89   Иначе
91     Вызывает OutMissingConnections.Emplace(Name.ToString())
94 Иначе
96   Вызывает OutMissingConnections.Emplace(Name.ToString())
```

<a id="sym-385090"></a>

## FNiagaraConvertEntry::CreateEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 100 · function

```
void FNiagaraConvertEntry::CreateEntries(const UEdGraphSchema_Niagara * Schema,const FGuid & InPinId,UEdGraphPin * InPin,const UScriptStruct * InStruct,TArray<FNiagaraConvertEntry> & OutEntries)
```

AST · строки 100–121

```
102 Вызывает check(Schema)
104 Цикл — for (TFieldIterator<FProperty> PropertyIt(InStruct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
106   Объявляет — const FProperty* Property = *PropertyIt;
107   Если (Schema->IsValidNiagaraPropertyType(Property))
109     Объявляет — FNiagaraTypeDefinition PropType = Schema->GetTypeDefForProperty(Property);
111     Объявляет — int32 Index = OutEntries.Emplace(InPinId, Property->GetFName(), PropType, InPin);
113     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
115     Если (StructProperty != nullptr)
117       Вызывает CreateEntries(Schema, InPinId, InPin, FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(StructProperty->Struct, ENiagaraStructConversion::UserFacing), OutEntries[Index].Children)
```

<a id="sym-385091"></a>

## UNiagaraNodeConvert::UNiagaraNodeConvert

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 125 · function

```
UNiagaraNodeConvert::UNiagaraNodeConvert()
```

AST · строки 125–128

```
125 Инициализирует — : UNiagaraNodeWithDynamicPins(), bIsWiringShown(true)
126 Пустое тело функции.
```

<a id="sym-385092"></a>

## UNiagaraNodeConvert::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 130 · function

```
void UNiagaraNodeConvert::PostLoad()
```

AST · строки 130–139

```
132 Вызывает Super::PostLoad()
134 Если (IsLocalConstantValue())
137   Вызывает SetWiringShown(false)
```

<a id="sym-385093"></a>

## UNiagaraNodeConvert::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 141 · function

```
void UNiagaraNodeConvert::AllocateDefaultPins()
```

AST · строки 141–145

```
143 Вызывает CreateAddPin(EGPD_Input)
144 Вызывает CreateAddPin(EGPD_Output)
```

<a id="sym-385094"></a>

## UNiagaraNodeConvert::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 147 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeConvert::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphNodeConvert, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает SNew(SNiagaraGraphNodeConvert, this)
```

<a id="sym-385095"></a>

## UNiagaraNodeConvert::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 152 · function

```
void UNiagaraNodeConvert::Compile(FTranslator * Translator,TArray<int32> & CompileOutputs) const
```

AST · строки 152–217

```
154 Объявляет — FPinCollectorArray InputPins;
155 Вызывает GetCompilationInputPins(InputPins)
157 Объявляет — TArray<int32, TInlineAllocator<16>> CompileInputs;
158 Вызывает CompileInputs.Reserve(InputPins.Num())
159 Перебор — for(UEdGraphPin* InputPin : InputPins)
161   Если (InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryEnum || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticEnum)
166     Объявляет — int32 CompiledInput = Translator->CompileInputPin(InputPin);
167     Если (CompiledInput == INDEX_NONE)
169       Вызывает Translator->Error(LOCTEXT("InputError", "Error compiling input for convert node."), this, InputPin)
171     Вызывает CompileInputs.Add(CompiledInput)
175 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
176 Вызывает check(Schema)
178 Объявляет — FPinCollectorArray OutputPins;
179 Вызывает GetCompilationOutputPins(OutputPins)
183 Объявляет — TArray< FNiagaraConvertEntry> Entries;
184 Перебор — for (UEdGraphPin* OutputPin : OutputPins)
187   Объявляет — FNiagaraTypeDefinition TypeDef;
188   Если (OutputPin && OutputPin->HasAnyConnections())
190     Записывает в TypeDef значение Schema->PinToTypeDefinition(OutputPin)
191     Объявляет — const UScriptStruct* Struct = TypeDef.GetScriptStruct();
192     Если (Struct)
194       Вызывает FNiagaraConvertEntry::CreateEntries(Schema, OutputPin->PinId, OutputPin, Struct, Entries)
199 Перебор — for (FNiagaraConvertEntry& Entry : Entries)
201   Объявляет — TArray<FString> MissingConnections;
202   Вызывает Entry.ResolveConnections(Connections, MissingConnections)
204   Если (Entry.bConnected == false)
206     Перебор — for (const FString& MissedConnection : MissingConnections)
208       Вызывает Translator->Error(FText::Format(LOCTEXT("MissingOutputPinConnection", "Missing internal connection for output pin slot: {0}"), FText::FromString(MissedConnection)), this, Entry.Pin)
216 Вызывает Translator->Convert(this, CompileInputs, CompileOutputs)
```

<a id="sym-385096"></a>

## FNiagaraConvertConnection::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 219 · function

```
FString FNiagaraConvertConnection::ToString() const
```

AST · строки 219–234

```
221 Объявляет — FString SrcName;
222 Объявляет — FString DestName;
223 Перебор — for (const FName& Src : SourcePath)
225   Обновляет SrcName операцией += с TEXT("/") + Src.ToString()
228 Перебор — for (const FName& Dest : DestinationPath)
230   Обновляет DestName операцией += с TEXT("/") + Dest.ToString()
233 Возвращает SrcName + TEXT(" to ") + DestName
```

<a id="sym-385097"></a>

## FNiagaraConvertRefreshHelpers::FindPinByID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 239 · function

```
UEdGraphPin * FNiagaraConvertRefreshHelpers::FindPinByID(FGuid SearchPinId,TArray<UEdGraphPin * > PinsToSearch)
```

AST · строки 239–248

```
241 Объявляет — UEdGraphPin** FoundPin = PinsToSearch.FindByPredicate([&SearchPinId](UEdGraphPin* Pin) {return Pin->PinId == SearchPinId; });
242 Если (FoundPin)
244   Возвращает *FoundPin
247 Возвращает nullptr
```

<a id="sym-385098"></a>

## FNiagaraConvertRefreshHelpers::FindPinByID::__anon8ac3c3230102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 241 · function

```
FNiagaraConvertRefreshHelpers::FindPinByID::__anon8ac3c3230102(UEdGraphPin* Pin)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [&SearchPinId]
241 Возвращает Pin->PinId == SearchPinId
```

<a id="sym-385099"></a>

## FNiagaraConvertRefreshHelpers::RenamePinIfInStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 251 · function

```
void FNiagaraConvertRefreshHelpers::RenamePinIfInStruct(UEdGraphPin * Pin,const UScriptStruct * Struct,FGuid & ConnectionGuid)
```

AST · строки 251–281

```
254 Объявляет — const UUserDefinedStruct* UserDefinedStruct = Cast<const UUserDefinedStruct>(Struct);
256 Перебор — for (FProperty* Property : TFieldRange<FProperty>(Struct, EFieldIteratorFlags::IncludeSuper))
259   Объявляет — FString PropertyName;
260   Объявляет — FGuid PropertyGuid = FStructureEditorUtils::GetGuidForProperty(Property);
263   Если (UserDefinedStruct)
265     Записывает в PropertyName значение FStructureEditorUtils::GetVariableFriendlyName(UserDefinedStruct, PropertyGuid)
267   Иначе
269     Записывает в PropertyName значение Property->GetName()
273   Если (Pin->GetName() == PropertyName || (ConnectionGuid == PropertyGuid && ConnectionGuid != FGuid()))
275     Записывает в ConnectionGuid значение PropertyGuid
276     Записывает в Pin->PinName значение FName(*PropertyName)
278     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-385100"></a>

## FNiagaraConvertRefreshHelpers::RecursePaths

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 285 · function

```
bool FNiagaraConvertRefreshHelpers::RecursePaths(const UScriptStruct * ParentStruct,TArray<FName> & Paths,int32 PathIndex,FProperty * & OutProperty)
```

AST · строки 285–351

```
287 Объявляет — bool bResult = false;
288 Если (Paths.IsValidIndex(PathIndex))
290   Объявляет — FName CurrentPath = Paths[PathIndex];
292   Если (CurrentPath.ToString().Equals("Value"))
294     Возвращает true
297   Объявляет — FGuid CurrentGUID = FStructureEditorUtils::GetGuidFromPropertyName(CurrentPath);
298   Объявляет — FProperty* FoundProperty = nullptr;
301   Перебор — for (FProperty* Property : TFieldRange<FProperty>(ParentStruct))
303     Объявляет — FGuid PropertyGuid = FStructureEditorUtils::GetGuidFromPropertyName(Property->GetFName());
305     Если (CurrentPath == Property->GetFName() || (PropertyGuid != FGuid() && PropertyGuid == CurrentGUID))
307       Записывает в FoundProperty значение Property
308       Выходит из ближайшего цикла или switch — break;
313   Если (FoundProperty)
316     Записывает в bResult значение true
317     Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(FoundProperty);
320     Если (StructProperty)
322       Записывает в ParentStruct значение StructProperty->Struct
326     Если (Paths.IsValidIndex(PathIndex + 1))
328       Записывает в bResult значение RecursePaths(ParentStruct, Paths, PathIndex + 1, OutProperty)
330     Если (bResult)
333       Если (!OutProperty)
335         Записывает в OutProperty значение FoundProperty
339       Записывает в Paths[PathIndex] значение FoundProperty->GetFName()
344 Иначе
344   Если (Paths.Num() == 0)
347     Возвращает true
350 Возвращает bResult
```

<a id="sym-385101"></a>

## UNiagaraNodeConvert::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 356 · function

```
bool UNiagaraNodeConvert::RefreshFromExternalChanges()
```

AST · строки 356–517

```
358 Объявляет — bool bHasChanged = false;
361 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
362 Вызывает check(Schema)
364 Объявляет — const UScriptStruct* SourceScriptStruct;
365 Объявляет — const UScriptStruct* DestinationScriptStruct;
368 Объявляет — const TArray<FNiagaraConvertConnection> OldConnections = Connections;
371 Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ConnectionIndex++)
373   Объявляет — FNiagaraConvertConnection Connection = Connections[ConnectionIndex];
375   Объявляет — UEdGraphPin* SourcePin = FNiagaraConvertRefreshHelpers::FindPinByID(Connection.SourcePinId, Pins);
376   Объявляет — UEdGraphPin* DestinationPin = FNiagaraConvertRefreshHelpers::FindPinByID(Connection.DestinationPinId, Pins);
380   Объявляет — FNiagaraTypeDefinition SourcePinTypeDef = Schema->PinToTypeDefinition(SourcePin);
381   Объявляет — FNiagaraTypeDefinition DestinationPinTypeDef = Schema->PinToTypeDefinition(DestinationPin);
383   Записывает в SourceScriptStruct значение SourcePinTypeDef.GetScriptStruct()
384   Записывает в DestinationScriptStruct значение DestinationPinTypeDef.GetScriptStruct()
386   Объявляет — bool bIsSourceScalar = FNiagaraTypeDefinition::IsScalarDefinition(SourcePinTypeDef);
387   Объявляет — bool bIsDestinationScalar = FNiagaraTypeDefinition::IsScalarDefinition(DestinationPinTypeDef);
391   Если (!bIsSourceScalar && !bIsDestinationScalar)
393     Объявляет — FGuid InOutSourceGuidToSearch = Connection.SourcePropertyId;
394     Объявляет — FGuid InOutDestGuidToSearch = Connection.DestinationPropertyId;
396     Вызывает FNiagaraConvertRefreshHelpers::RenamePinIfInStruct(SourcePin, DestinationScriptStruct, InOutSourceGuidToSearch)
397     Вызывает FNiagaraConvertRefreshHelpers::RenamePinIfInStruct(DestinationPin, SourceScriptStruct, InOutDestGuidToSearch)
399     Если (InOutSourceGuidToSearch != FGuid())
401       Записывает в Connection.SourcePropertyId значение InOutSourceGuidToSearch
404     Если (InOutDestGuidToSearch != FGuid())
406       Записывает в Connection.DestinationPropertyId значение InOutDestGuidToSearch
409   Иначе
409     Если (bIsSourceScalar && !bIsDestinationScalar)
411       Объявляет — FGuid InOutGuidToSearch = Connection.SourcePropertyId;
413       Вызывает FNiagaraConvertRefreshHelpers::RenamePinIfInStruct(SourcePin, DestinationScriptStruct, InOutGuidToSearch)
415       Если (InOutGuidToSearch != FGuid())
417         Записывает в Connection.SourcePropertyId значение InOutGuidToSearch
420     Иначе
420       Если (!bIsSourceScalar && bIsDestinationScalar)
422         Объявляет — FGuid InOutGuidToSearch = Connection.DestinationPropertyId;
424         Вызывает FNiagaraConvertRefreshHelpers::RenamePinIfInStruct(DestinationPin, SourceScriptStruct, InOutGuidToSearch)
426         Если (InOutGuidToSearch != FGuid())
428           Записывает в Connection.DestinationPropertyId значение InOutGuidToSearch
433   Объявляет — FProperty* SourceProperty = nullptr;
434   Объявляет — FProperty* DestinationProperty = nullptr;
436   Объявляет — bool bSourceFound = FNiagaraConvertRefreshHelpers::RecursePaths(SourceScriptStruct, Connection.SourcePath, 0, SourceProperty);
437   Объявляет — bool bDestinationFound = FNiagaraConvertRefreshHelpers::RecursePaths(DestinationScriptStruct, Connection.DestinationPath, 0, DestinationProperty);
439   Объявляет — bool bTypesAreAssignable = false;
442   Если (bSourceFound && bDestinationFound)
446     Объявляет — FNiagaraTypeDefinition SourcePropTypeDef = SourceProperty ? Schema->GetTypeDefForProperty(SourceProperty) : SourcePinTypeDef;
447     Объявляет — FNiagaraTypeDefinition DestinationPropTypeDef = DestinationProperty ? Schema->GetTypeDefForProperty(DestinationProperty) : DestinationPinTypeDef;
449     Записывает в bTypesAreAssignable значение FNiagaraTypeDefinition::TypesAreAssignable(SourcePropTypeDef, DestinationPropTypeDef) || FNiagaraTypeDefinition::IsLossyConversion(SourcePropTypeDef, DestinationPropTypeDef)
454   Если (bIsSourceScalar && (!bDestinationFound || !bTypesAreAssignable))
456     Записывает в SourcePin->bOrphanedPin значение true
459   Иначе
459     Если (SourcePin->bOrphanedPin && bDestinationFound && bTypesAreAssignable)
461       Записывает в SourcePin->bOrphanedPin значение false
465   Если (bIsDestinationScalar && (!bSourceFound || !bTypesAreAssignable))
467     Записывает в DestinationPin->bOrphanedPin значение true
469   Иначе
469     Если (DestinationPin->bOrphanedPin && bSourceFound && bTypesAreAssignable)
471       Записывает в DestinationPin->bOrphanedPin значение false
475   Если (!bDestinationFound || !bSourceFound || !bTypesAreAssignable)
477     Вызывает Connections.RemoveAt(ConnectionIndex)
478     Операция — ConnectionIndex--
480   Иначе
483     Записывает в Connections[ConnectionIndex] значение Connection
488 Если (OldConnections.Num() == Connections.Num())
490   Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ConnectionIndex++)
492     Объявляет — FNiagaraConvertConnection OldConneciton = OldConnections[ConnectionIndex];
493     Объявляет — FNiagaraConvertConnection NewConnection = Connections[ConnectionIndex];
495     Если (!(NewConnection == OldConneciton))
497       Записывает в bHasChanged значение true
498       Выходит из ближайшего цикла или switch — break;
502 Иначе
504   Записывает в bHasChanged значение true
511 Если (!bHasChanged)
513   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, false)
516 Возвращает bHasChanged
```

<a id="sym-385102"></a>

## UNiagaraNodeConvert::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 519 · function

```
void UNiagaraNodeConvert::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 519–700

```
521 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
522 Вызывает check(Schema)
524 Объявляет — FNiagaraTypeDefinition TypeDef;
525 Объявляет — EEdGraphPinDirection Dir = FromPin ? (EEdGraphPinDirection)FromPin->Direction : EGPD_Output;
526 Объявляет — EEdGraphPinDirection OppositeDir = FromPin && (EEdGraphPinDirection)FromPin->Direction == EGPD_Input ? EGPD_Output : EGPD_Input;
528 Если (AutowireSwizzle.IsEmpty())
531   Если (AutowireBreakType.GetStruct() != nullptr)
533     Записывает в TypeDef значение AutowireBreakType
534     Записывает в Dir значение EGPD_Output
535     Записывает в OppositeDir значение EGPD_Input
538   Иначе
538     Если (AutowireMakeType.GetStruct() != nullptr)
540       Записывает в TypeDef значение AutowireMakeType
541       Записывает в Dir значение EGPD_Input
542       Записывает в OppositeDir значение EGPD_Output
545   Если (TypeDef.IsValid() == false)
547     Завершает вызов без значения
551   Объявляет — const UScriptStruct* Struct = TypeDef.GetScriptStruct();
552   Если (Struct)
554     Объявляет — bool bConnectionMade = false;
555     Объявляет — UEdGraphPin* ConnectPin = RequestNewTypedPin(OppositeDir, TypeDef);
556     Вызывает check(ConnectPin)
558     Если (FromPin)
562       Объявляет — bool bCanConnect = GetSchema()->CanCreateConnection(FromPin, ConnectPin).Response != ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW;
565       Если (bCanConnect && FromPin->Direction == EGPD_Input && ConnectPin->Direction == EGPD_Output)
567         Вызывает FromPin->BreakAllPinLinks()
570       Если (bCanConnect)
572         Вызывает ConnectPin->MakeLinkTo(FromPin)
573         Записывает в bConnectionMade значение true
577     Объявляет — TArray<FName> SrcPath;
578     Объявляет — TArray<FName> DestPath;
580     Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
582       Вызывает SrcPath.Empty(SrcPath.Num())
583       Вызывает DestPath.Empty(DestPath.Num())
584       Объявляет — const FProperty* Property = *PropertyIt;
585       Если (!Schema->IsValidNiagaraPropertyType(Property))
587         Переходит к следующей итерации — continue;
589       Объявляет — FNiagaraTypeDefinition PropType = Schema->GetTypeDefForProperty(Property);
590       Объявляет — UEdGraphPin* NewPin = RequestNewTypedPin(Dir, PropType, *Property->GetDisplayNameText().ToString());
592       Если (Dir == EGPD_Input)
594         Если (FromPin && FromPin->Direction == EGPD_Output && bConnectionMade == false)
596           Объявляет — FNiagaraTypeDefinition FromPinType = UEdGraphSchema_Niagara::PinToTypeDefinition(FromPin);
597           Объявляет — FNiagaraTypeDefinition InputPinType = UEdGraphSchema_Niagara::PinToTypeDefinition(NewPin);
599           Если (FNiagaraTypeDefinition::TypesAreAssignable(InputPinType, FromPinType) && GetSchema()->CanCreateConnection(FromPin, NewPin).Response != ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW)
601             Вызывает FromPin->MakeLinkTo(NewPin)
602             Записывает в bConnectionMade значение true
606         Если (FNiagaraTypeDefinition::IsScalarDefinition(PropType))
608           Вызывает SrcPath.Add(TEXT("Value"))
610         Вызывает DestPath.Add(*Property->GetName())
611         Объявляет — FGuid PropertyGuid = FStructureEditorUtils::GetGuidForProperty(Property);
612         Вызывает Connections.Add(FNiagaraConvertConnection(NewPin->PinId, SrcPath, ConnectPin->PinId, DestPath, PropertyGuid, FGuid()))
613         Если (SrcPath.Num())
615           Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(NewPin->PinId, SrcPath).GetParent())
617         Если (DestPath.Num())
619           Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(ConnectPin->PinId, DestPath).GetParent())
622       Иначе
624         Вызывает SrcPath.Add(*Property->GetName())
625         Если (FNiagaraTypeDefinition::IsScalarDefinition(PropType))
627           Вызывает DestPath.Add(TEXT("Value"))
629         Объявляет — FGuid PropertyGuid = FStructureEditorUtils::GetGuidForProperty(Property);
630         Вызывает Connections.Add(FNiagaraConvertConnection(ConnectPin->PinId, SrcPath, NewPin->PinId, DestPath, FGuid(), PropertyGuid))
631         Если (DestPath.Num())
633           Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(NewPin->PinId, DestPath).GetParent())
635         Если (SrcPath.Num())
637           Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(ConnectPin->PinId, SrcPath).GetParent())
642   Вызывает SetWiringShown(false)
644 Иначе
646   Вызывает check(FromPin)
647   Вызывает check(OppositeDir == EGPD_Input)
648   Объявляет — static FNiagaraTypeDefinition SwizTypes[4] = { FNiagaraTypeDefinition::GetFloatDef(), FNiagaraTypeDefinition::GetVec2Def(), FNiagaraTypeDefinition::GetVec3Def(), FNiagaraTypeDefinition::GetVec4Def() };
655   Объявляет — static FName SwizComponents[4] = { TEXT("X"), TEXT("Y"), TEXT("Z"), TEXT("W") };
664   Записывает в TypeDef значение Schema->PinToTypeDefinition(FromPin)
666   Объявляет — UEdGraphPin* ConnectPin = RequestNewTypedPin(OppositeDir, TypeDef);
667   Вызывает check(ConnectPin)
668   Вызывает ConnectPin->MakeLinkTo(FromPin)
670   Вызывает check(AutowireSwizzle.Len() <= 4 && AutowireSwizzle.Len() > 0)
671   Объявляет — FNiagaraTypeDefinition SwizType = SwizTypes[AutowireSwizzle.Len() - 1];
672   Объявляет — UEdGraphPin* NewPin = RequestNewTypedPin(EGPD_Output, SwizType, *SwizType.GetNameText().ToString());
674   Объявляет — TArray<FName> SrcPath;
675   Объявляет — TArray<FName> DestPath;
676   Цикл — for (int32 i = 0; i < AutowireSwizzle.Len(); ++i)
678     Объявляет — TCHAR Char = AutowireSwizzle[i];
679     Объявляет — FString CharStr = FString::ConstructFromPtrSize(&Char, 1);
680     Вызывает SrcPath.Empty(SrcPath.Num())
681     Вызывает DestPath.Empty(DestPath.Num())
683     Вызывает SrcPath.Add(*CharStr)
684     Вызывает DestPath.Add(FNiagaraTypeDefinition::IsScalarDefinition(SwizType) ? TEXT("Value") : SwizComponents[i])
685     Вызывает Connections.Add(FNiagaraConvertConnection(ConnectPin->PinId, SrcPath, NewPin->PinId, DestPath))
686     Если (DestPath.Num())
688       Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(NewPin->PinId, DestPath).GetParent())
691     Если (SrcPath.Num())
693       Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(ConnectPin->PinId, SrcPath).GetParent())
698 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385103"></a>

## UNiagaraNodeConvert::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 702 · function

```
FText UNiagaraNodeConvert::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 702–737

```
704 Если (!AutowireSwizzle.IsEmpty())
706   Возвращает FText::FromString(AutowireSwizzle)
708 Иначе
708   Если (AutowireMakeType.IsValid())
710     Возвращает FText::Format(LOCTEXT("MakeTitle", "Make {0}"), AutowireMakeType.GetNameText())
712   Иначе
712     Если (AutowireBreakType.IsValid())
714       Возвращает FText::Format(LOCTEXT("BreakTitle", "Break {0}"), AutowireBreakType.GetNameText())
716     Иначе
718       Объявляет — FPinCollectorArray InPins;
719       Объявляет — FPinCollectorArray OutPins;
720       Вызывает GetInputPins(InPins)
721       Вызывает GetOutputPins(OutPins)
722       Если (InPins.Num() == 2 && OutPins.Num() == 2)
725         Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
726         Вызывает check(Schema)
727         Объявляет — FNiagaraTypeDefinition AType = Schema->PinToTypeDefinition(InPins[0]);
728         Объявляет — FNiagaraTypeDefinition BType = Schema->PinToTypeDefinition(OutPins[0]);
729         Возвращает FText::Format(LOCTEXT("SpecificConvertTitle", "{0} -> {1}"), AType.GetNameText(), BType.GetNameText())
731       Иначе
733         Возвращает LOCTEXT("DefaultTitle", "Convert")
```

<a id="sym-385104"></a>

## UNiagaraNodeConvert::GetConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 739 · function

```
TArray<FNiagaraConvertConnection> & UNiagaraNodeConvert::GetConnections()
```

Границы Ctags · строки 739–742

```
741 Возвращает Connections
```

<a id="sym-385105"></a>

## UNiagaraNodeConvert::GetConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 744 · function

```
const TArray<FNiagaraConvertConnection> & UNiagaraNodeConvert::GetConnections() const
```

Границы Ctags · строки 744–747

```
746 Возвращает Connections
```

<a id="sym-385106"></a>

## UNiagaraNodeConvert::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 749 · function

```
void UNiagaraNodeConvert::OnPinRemoved(UEdGraphPin * PinToRemove)
```

AST · строки 749–763

```
751 Объявляет — TSet<FGuid> TypePinIds;
752 Перебор — for (UEdGraphPin* Pin : GetAllPins())
754   Вызывает TypePinIds.Add(Pin->PinId)
757 Объявляет — auto RemovePredicate = [&](const FNiagaraConvertConnection& Connection) { return TypePinIds.Contains(Connection.SourcePinId) == false || TypePinIds.Contains(Connection.DestinationPinId) == false; };
762 Вызывает Connections.RemoveAll(RemovePredicate)
```

<a id="sym-385107"></a>

## UNiagaraNodeConvert::OnPinRemoved::__anon8ac3c3230202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 758 · function

```
UNiagaraNodeConvert::OnPinRemoved::__anon8ac3c3230202(const FNiagaraConvertConnection& Connection)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [&]
759 Возвращает TypePinIds.Contains(Connection.SourcePinId) == false || TypePinIds.Contains(Connection.DestinationPinId) == false
```

<a id="sym-385108"></a>

## UNiagaraNodeConvert::InitAsSwizzle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 765 · function

```
void UNiagaraNodeConvert::InitAsSwizzle(FString Swiz)
```

Выполняет присваивание AutowireSwizzle из Swiz. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–768

```
767 Записывает в AutowireSwizzle значение Swiz
```

<a id="sym-385109"></a>

## UNiagaraNodeConvert::InitAsMake

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 770 · function

```
void UNiagaraNodeConvert::InitAsMake(FNiagaraTypeDefinition Type)
```

Выполняет присваивание AutowireMakeType из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 770–773

```
772 Записывает в AutowireMakeType значение Type
```

<a id="sym-385110"></a>

## UNiagaraNodeConvert::InitAsBreak

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 775 · function

```
void UNiagaraNodeConvert::InitAsBreak(FNiagaraTypeDefinition Type)
```

Выполняет присваивание AutowireBreakType из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 775–778

```
777 Записывает в AutowireBreakType значение Type
```

<a id="sym-385111"></a>

## UNiagaraNodeConvert::InitConversion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 780 · function

```
bool UNiagaraNodeConvert::InitConversion(UEdGraphPin * FromPin,UEdGraphPin * ToPin)
```

AST · строки 780–851

```
782 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
783 Вызывает check(Schema)
784 Объявляет — FNiagaraTypeDefinition FromType = Schema->PinToTypeDefinition(FromPin);
785 Объявляет — FNiagaraTypeDefinition ToType = Schema->PinToTypeDefinition(ToPin);
788 Если (!FromType.IsValid() || !ToType.IsValid() || FromType.GetClass() || ToType.GetClass())
790   Возвращает false
793 Объявляет — UEdGraphPin* ConnectFromPin = RequestNewTypedPin(EGPD_Input, FromType);
794 Вызывает FromPin->MakeLinkTo(ConnectFromPin)
795 Объявляет — UEdGraphPin* ConnectToPin = RequestNewTypedPin(EGPD_Output, ToType);
797 Вызывает ToPin->BreakAllPinLinks()
798 Вызывает ToPin->MakeLinkTo(ConnectToPin)
799 Вызывает check(ConnectFromPin)
800 Вызывает check(ConnectToPin)
802 Объявляет — TArray<FName> SrcPath;
803 Объявляет — TArray<FName> DestPath;
804 Объявляет — TFieldIterator<FProperty> FromPropertyIt(FromType.GetScriptStruct(), EFieldIteratorFlags::IncludeSuper);
805 Объявляет — TFieldIterator<FProperty> ToPropertyIt(ToType.GetScriptStruct(), EFieldIteratorFlags::IncludeSuper);
807 Объявляет — TFieldIterator<FProperty> NextFromPropertyIt(FromType.GetScriptStruct(), EFieldIteratorFlags::IncludeSuper);
808 Цикл с условием — while (FromPropertyIt && ToPropertyIt)
810   Объявляет — FProperty* FromProp = *FromPropertyIt;
811   Объявляет — FProperty* ToProp = *ToPropertyIt;
812   Если (NextFromPropertyIt)
814     Операция — ++NextFromPropertyIt
817   Если (Schema->IsValidNiagaraPropertyType(FromProp) && Schema->IsValidNiagaraPropertyType(ToProp))
819     Объявляет — FNiagaraTypeDefinition FromPropType = Schema->GetTypeDefForProperty(FromProp);
820     Объявляет — FNiagaraTypeDefinition ToPropType = Schema->GetTypeDefForProperty(ToProp);
821     Вызывает SrcPath.Empty()
822     Вызывает DestPath.Empty()
823     Если (FNiagaraTypeDefinition::TypesAreAssignable(FromPropType, ToPropType) || FNiagaraTypeDefinition::IsLossyConversion(FromPropType, ToPropType))
825       Вызывает SrcPath.Add(*FromProp->GetName())
826       Вызывает DestPath.Add(*ToProp->GetName())
827       Вызывает Connections.Add(FNiagaraConvertConnection(ConnectFromPin->PinId, SrcPath, ConnectToPin->PinId, DestPath))
829       Если (SrcPath.Num())
831         Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(ConnectFromPin->PinId, SrcPath).GetParent())
834       Если (DestPath.Num())
836         Вызывает AddExpandedRecord(FNiagaraConvertPinRecord(ConnectToPin->PinId, DestPath).GetParent())
842   Если (NextFromPropertyIt)
844     Операция — ++FromPropertyIt
847   Операция — ++ToPropertyIt
850 Возвращает Connections.Num() > 0
```

<a id="sym-385112"></a>

## UNiagaraNodeConvert::IsWiringShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 854 · function

```
bool UNiagaraNodeConvert::IsWiringShown() const
```

AST · строки 854–857

```
856 Возвращает bIsWiringShown
```

<a id="sym-385113"></a>

## UNiagaraNodeConvert::SetWiringShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 859 · function

```
void UNiagaraNodeConvert::SetWiringShown(bool bInShown)
```

AST · строки 859–863

```
861 Записывает в bIsWiringShown значение bInShown
862 Вызывает VisualsChangedDelegate.Broadcast(this)
```

<a id="sym-385114"></a>

## UNiagaraNodeConvert::IsLocalConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 865 · function

```
bool UNiagaraNodeConvert::IsLocalConstantValue() const
```

AST · строки 865–883

```
867 Объявляет — FPinCollectorArray Outputs;
868 Объявляет — FPinCollectorArray Inputs;
869 Вызывает GetOutputPins(Outputs)
870 Вызывает GetInputPins(Inputs)
871 Если (Outputs.Num() == 2 && IsAddPin(Outputs.Last()) && Inputs.Num() >= 2 && IsAddPin(Inputs.Last()))
873   Перебор — for (UEdGraphPin* InPin : Inputs)
875     Если (InPin->LinkedTo.Num() != 0)
877       Возвращает false
880   Возвращает true
882 Возвращает false
```

<a id="sym-385115"></a>

## UNiagaraNodeConvert::RemoveExpandedRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 885 · function

```
void UNiagaraNodeConvert::RemoveExpandedRecord(const FNiagaraConvertPinRecord & InRecord)
```

AST · строки 885–893

```
887 Если (HasExpandedRecord(InRecord) == true)
889   Объявляет — FScopedTransaction ConnectTransaction(NSLOCTEXT("NiagaraConvert", "ConvertNodeCollpaseTransaction", "Collapse node."));
890   Вызывает Modify()
891   Вызывает ExpandedItems.Remove(InRecord)
```

<a id="sym-385116"></a>

## UNiagaraNodeConvert::HasExpandedRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 896 · function

```
bool UNiagaraNodeConvert::HasExpandedRecord(const FNiagaraConvertPinRecord & InRecord)
```

AST · строки 896–906

```
898 Перебор — for (const FNiagaraConvertPinRecord& ExpandedRecord : ExpandedItems)
900   Если (ExpandedRecord.PinId == InRecord.PinId && ExpandedRecord.Path == InRecord.Path)
902     Возвращает true
905 Возвращает false
```

<a id="sym-385117"></a>

## UNiagaraNodeConvert::AddExpandedRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 908 · function

```
void UNiagaraNodeConvert::AddExpandedRecord(const FNiagaraConvertPinRecord & InRecord)
```

AST · строки 908–916

```
910 Если (HasExpandedRecord(InRecord) == false)
912   Вызывает Modify()
913   Объявляет — FScopedTransaction ConnectTransaction(NSLOCTEXT("NiagaraConvert", "ConvertNodeExpandedTransaction", "Expand node."));
914   Вызывает ExpandedItems.AddUnique(InRecord)
```

<a id="sym-385118"></a>

## FNiagaraConvertPinRecord::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.cpp, строка 918 · function

```
bool FNiagaraConvertPinRecord::operator ==(const FNiagaraConvertPinRecord & B) const
```

AST · строки 918–921

```
920 Возвращает (PinId == B.PinId && Path == B.Path)
```

<a id="sym-385119"></a>

## FNiagaraConvertPinRecord::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 17 · prototype

```
FNiagaraConvertPinRecord::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-385120"></a>

## FNiagaraConvertPinRecord::FNiagaraConvertPinRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 25 · function

```
FNiagaraConvertPinRecord::FNiagaraConvertPinRecord()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-385121"></a>

## FNiagaraConvertPinRecord::FNiagaraConvertPinRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 27 · function

```
FNiagaraConvertPinRecord::FNiagaraConvertPinRecord(FGuid InGuid,const TArray<FName> & InPath)
```

AST · строки 27–29

```
27 Инициализирует — : PinId(InGuid), Path(InPath)
28 Пустое тело функции.
```

<a id="sym-385122"></a>

## FNiagaraConvertPinRecord::GetParent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 31 · function

```
FNiagaraConvertPinRecord FNiagaraConvertPinRecord::GetParent() const
```

AST · строки 31–42

```
33 Объявляет — FNiagaraConvertPinRecord Record = *this;
34 Если (Record.Path.Num() > 0)
36   Если (Record.Path[Record.Path.Num() - 1] == FName())
37     Вызывает Record.Path.RemoveAt(Record.Path.Num() - 1)
38   Если (Record.Path.Num() > 0)
39     Вызывает Record.Path.RemoveAt(Record.Path.Num() - 1)
41 Возвращает Record
```

<a id="sym-385123"></a>

## FNiagaraConvertPinRecord::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 44 · prototype

```
bool FNiagaraConvertPinRecord::operator ==(const FNiagaraConvertPinRecord &) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385118)

<a id="sym-385124"></a>

## FNiagaraConvertConnection::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 51 · prototype

```
FNiagaraConvertConnection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-385125"></a>

## FNiagaraConvertConnection::FNiagaraConvertConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 72 · function

```
FNiagaraConvertConnection::FNiagaraConvertConnection()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-385126"></a>

## FNiagaraConvertConnection::FNiagaraConvertConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 76 · function

```
FNiagaraConvertConnection::FNiagaraConvertConnection(FGuid InSourcePinId,const TArray<FName> & InSourcePath,FGuid InDestinationPinId,const TArray<FName> & InDestinationPath,FGuid InSourcePropertyId=FGuid (),FGuid InDestinationPropertyId=FGuid ())
```

AST · строки 76–84

```
77 Инициализирует — : SourcePinId(InSourcePinId) , SourcePath(InSourcePath) , DestinationPinId(InDestinationPinId) , DestinationPath(InDestinationPath) , SourcePropertyId(InSourcePropertyId) , DestinationPropertyId(InDestinationPropertyId)
83 Пустое тело функции.
```

<a id="sym-385127"></a>

## FNiagaraConvertConnection::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 86 · function

```
bool FNiagaraConvertConnection::operator ==(const FNiagaraConvertConnection & B) const
```

AST · строки 86–86

```
86 Возвращает SourcePinId == B.SourcePinId && DestinationPinId == B.DestinationPinId && DestinationPath == B.DestinationPath && SourcePath == B.SourcePath
```

<a id="sym-385128"></a>

## FNiagaraConvertConnection::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 88 · prototype

```
FString FNiagaraConvertConnection::ToString() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385096)

<a id="sym-385129"></a>

## UNiagaraNodeConvert::UNiagaraNodeConvert

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 98 · prototype

```
UNiagaraNodeConvert::UNiagaraNodeConvert()
```

[Разбор связанной реализации](symbols-0386.md#sym-385091)

<a id="sym-385130"></a>

## UNiagaraNodeConvert::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 101 · prototype

```
void UNiagaraNodeConvert::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385092)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-385131"></a>

## UNiagaraNodeConvert::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 105 · prototype

```
void UNiagaraNodeConvert::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385093)

Комментарий исходника

```
~ UEdGraphNode interface
```

<a id="sym-385132"></a>

## UNiagaraNodeConvert::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 106 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeConvert::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385094)

<a id="sym-385133"></a>

## UNiagaraNodeConvert::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 107 · prototype

```
void UNiagaraNodeConvert::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385102)

<a id="sym-385134"></a>

## UNiagaraNodeConvert::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 108 · prototype

```
FText UNiagaraNodeConvert::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385103)

<a id="sym-385135"></a>

## UNiagaraNodeConvert::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 111 · prototype

```
void UNiagaraNodeConvert::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385095)

Комментарий исходника

```
~ UNiagaraNode interface
```

<a id="sym-385136"></a>

## UNiagaraNodeConvert::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 113 · prototype

```
bool UNiagaraNodeConvert::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385101)

<a id="sym-385137"></a>

## UNiagaraNodeConvert::GetConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 116 · prototype

```
TArray<FNiagaraConvertConnection> & UNiagaraNodeConvert::GetConnections()
```

[Разбор связанной реализации](symbols-0386.md#sym-385104)

Комментарий исходника

```
Gets the nodes inner connection.
```

<a id="sym-385138"></a>

## UNiagaraNodeConvert::GetConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 117 · prototype

```
const TArray<FNiagaraConvertConnection> & UNiagaraNodeConvert::GetConnections() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385105)

<a id="sym-385139"></a>

## UNiagaraNodeConvert::InitAsSwizzle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 120 · prototype

```
void UNiagaraNodeConvert::InitAsSwizzle(FString Swiz)
```

[Разбор связанной реализации](symbols-0386.md#sym-385108)

Комментарий исходника

```
Initializes this node as a swizzle by component string.
```

<a id="sym-385140"></a>

## UNiagaraNodeConvert::InitAsMake

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 123 · prototype

```
void UNiagaraNodeConvert::InitAsMake(FNiagaraTypeDefinition Type)
```

[Разбор связанной реализации](symbols-0386.md#sym-385109)

Комментарий исходника

```
Initializes this node as a make node based on an output type.
```

<a id="sym-385141"></a>

## UNiagaraNodeConvert::InitAsBreak

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 126 · prototype

```
void UNiagaraNodeConvert::InitAsBreak(FNiagaraTypeDefinition Type)
```

[Разбор связанной реализации](symbols-0386.md#sym-385110)

Комментарий исходника

```
Initializes this node as a break node based on an input tye.
```

<a id="sym-385142"></a>

## UNiagaraNodeConvert::InitConversion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 129 · prototype

```
bool UNiagaraNodeConvert::InitConversion(UEdGraphPin * FromPin,UEdGraphPin * ToPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385111)

Комментарий исходника

```
Init as an automatic conversion between two types.
```

<a id="sym-385143"></a>

## UNiagaraNodeConvert::IsWiringShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 132 · prototype

```
bool UNiagaraNodeConvert::IsWiringShown() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385112)

Комментарий исходника

```
Do we show the internal switchboard UI?
```

<a id="sym-385144"></a>

## UNiagaraNodeConvert::SetWiringShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 135 · prototype

```
void UNiagaraNodeConvert::SetWiringShown(bool bInShown)
```

[Разбор связанной реализации](symbols-0386.md#sym-385113)

Комментарий исходника

```
Show internal switchboard UI.
```

<a id="sym-385145"></a>

## UNiagaraNodeConvert::RemoveExpandedRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 138 · prototype

```
void UNiagaraNodeConvert::RemoveExpandedRecord(const FNiagaraConvertPinRecord & InRecord)
```

[Разбор связанной реализации](symbols-0386.md#sym-385115)

Комментарий исходника

```
Remove that a socket is collapsed.
```

<a id="sym-385146"></a>

## UNiagaraNodeConvert::AddExpandedRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 140 · prototype

```
void UNiagaraNodeConvert::AddExpandedRecord(const FNiagaraConvertPinRecord & InRecord)
```

[Разбор связанной реализации](symbols-0386.md#sym-385117)

Комментарий исходника

```
Store that a socket is expanded.
```

<a id="sym-385147"></a>

## UNiagaraNodeConvert::HasExpandedRecord

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 142 · prototype

```
bool UNiagaraNodeConvert::HasExpandedRecord(const FNiagaraConvertPinRecord & InRecord)
```

[Разбор связанной реализации](symbols-0386.md#sym-385116)

Комментарий исходника

```
Is this socket expanded?
```

<a id="sym-385148"></a>

## UNiagaraNodeConvert::IsLocalConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 145 · prototype

```
bool UNiagaraNodeConvert::IsLocalConstantValue() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385114)

Комментарий исходника

```
Returns true if the node has a constant value input and a single output
```

<a id="sym-385149"></a>

## UNiagaraNodeConvert::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeConvert.h, строка 149 · prototype

```
void UNiagaraNodeConvert::OnPinRemoved(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385106)

Комментарий исходника

```
~ EdGraphNode interface
```

<a id="sym-385150"></a>

## UNiagaraNodeCustomHlsl::UNiagaraNodeCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 17 · function

```
UNiagaraNodeCustomHlsl::UNiagaraNodeCustomHlsl(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–28

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в PinPendingRename значение nullptr
21 Записывает в bCanRenameNode значение true
22 Записывает в ScriptUsage значение ENiagaraScriptUsage::Function
24 Записывает в Signature.Name значение TEXT("Custom Hlsl")
25 Записывает в FunctionDisplayName значение Signature.Name.ToString()
27 Записывает в bIsShaderCodeShown значение true
```

<a id="sym-385151"></a>

## UNiagaraNodeCustomHlsl::GetCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 30 · function

```
const FString & UNiagaraNodeCustomHlsl::GetCustomHlsl() const
```

Границы Ctags · строки 30–33

```
32 Возвращает CustomHlsl
```

<a id="sym-385152"></a>

## UNiagaraNodeCustomHlsl::SetCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 35 · function

```
void UNiagaraNodeCustomHlsl::SetCustomHlsl(const FString & InCustomHlsl)
```

AST · строки 35–46

```
37 Вызывает Modify()
38 Записывает в CustomHlsl значение InCustomHlsl
39 Вызывает RefreshFromExternalChanges()
40 Если (GetOuter()->IsA<UNiagaraGraph>())
44   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385153"></a>

## UNiagaraNodeCustomHlsl::IsShaderCodeShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 48 · function

```
bool UNiagaraNodeCustomHlsl::IsShaderCodeShown() const
```

AST · строки 48–51

```
50 Возвращает bIsShaderCodeShown
```

<a id="sym-385154"></a>

## UNiagaraNodeCustomHlsl::SetShaderCodeShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 53 · function

```
void UNiagaraNodeCustomHlsl::SetShaderCodeShown(bool bInShown)
```

AST · строки 53–61

```
55 Если (bIsShaderCodeShown != bInShown)
57   Вызывает Modify()
58   Записывает в bIsShaderCodeShown значение bInShown
59   Вызывает PostEditChange()
```

<a id="sym-385155"></a>

## UNiagaraNodeCustomHlsl::GetIncludeFilePaths

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 63 · function

```
void UNiagaraNodeCustomHlsl::GetIncludeFilePaths(TArray<FNiagaraCustomHlslInclude> & OutCustomHlslIncludeFilePaths) const
```

AST · строки 63–79

```
65 Перебор — for (const FString& FilePath : VirtualIncludeFilePaths)
67   Если (!FilePath.IsEmpty())
69     Вызывает OutCustomHlslIncludeFilePaths.Add({true, FilePath})
72 Перебор — for (const auto& [FilePath] : AbsoluteIncludeFilePaths)
74   Если (!FilePath.IsEmpty())
76     Вызывает OutCustomHlslIncludeFilePaths.Add({false, FilePath})
```

<a id="sym-385156"></a>

## UNiagaraNodeCustomHlsl::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 81 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeCustomHlsl::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphNodeCustomHlsl, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает SNew(SNiagaraGraphNodeCustomHlsl, this)
```

<a id="sym-385157"></a>

## UNiagaraNodeCustomHlsl::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 86 · function

```
void UNiagaraNodeCustomHlsl::OnRenameNode(const FString & NewName)
```

AST · строки 86–90

```
88 Записывает в Signature.Name значение *NewName
89 Записывает в FunctionDisplayName значение NewName
```

<a id="sym-385158"></a>

## UNiagaraNodeCustomHlsl::GetHlslText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 92 · function

```
FText UNiagaraNodeCustomHlsl::GetHlslText() const
```

Возвращает результат FText::FromString с аргументами CustomHlsl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FText::FromString(CustomHlsl)
```

<a id="sym-385159"></a>

## UNiagaraNodeCustomHlsl::OnCustomHlslTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 97 · function

```
void UNiagaraNodeCustomHlsl::OnCustomHlslTextCommitted(const FText & InText,ETextCommit::Type InType)
```

AST · строки 97–105

```
99 Объявляет — FString NewValue = InText.ToString();
100 Если (!NewValue.Equals(CustomHlsl, ESearchCase::CaseSensitive))
102   Объявляет — FScopedTransaction Transaction(LOCTEXT("CustomHlslCommit", "Edited Custom Hlsl"));
103   Вызывает SetCustomHlsl(NewValue)
```

<a id="sym-385160"></a>

## UNiagaraNodeCustomHlsl::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 107 · function

```
FLinearColor UNiagaraNodeCustomHlsl::GetNodeTitleColor() const
```

AST · строки 107–110

```
109 Возвращает UEdGraphSchema_Niagara::NodeTitleColor_CustomHlsl
```

<a id="sym-385161"></a>

## UNiagaraNodeCustomHlsl::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 112 · function

```
FText UNiagaraNodeCustomHlsl::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "CustomHlslTooltip", "Inserts the entered hlsl code into the translated script.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает LOCTEXT("CustomHlslTooltip", "Inserts the entered hlsl code into the translated script.")
```

<a id="sym-385162"></a>

## UNiagaraNodeCustomHlsl::GetTokensFromString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 117 · function

```
bool UNiagaraNodeCustomHlsl::GetTokensFromString(const FString & InHlsl,TArray<FStringView> & OutTokens,bool IncludeComments,bool IncludeWhitespace)
```

AST · строки 117–235

```
119 Если (InHlsl.Len() == 0)
121   Возвращает false
124 Объявляет — FString Separators = TEXT("!;/*+-=)(?:, []<>\"\t\r\n{}");
125 Объявляет — const int32 TargetLength = InHlsl.Len();
127 Объявляет — int32 TokenStart = 0;
128 Объявляет — bool TokenIsWhitespace = true;
130 Объявляет — auto AddToken = [&](bool DoAdd, FStringView TokenString) { if (DoAdd && (!TokenIsWhitespace || IncludeWhitespace)) { OutTokens.Add(TokenString); } // reset the meta data about the token TokenIsWhitespace = true; };
141 Цикл — for (int32 i = 0; i < TargetLength; )
143   Объявляет — int32 Index = INDEX_NONE;
145   Объявляет — const bool bWhitespace = FChar::IsWhitespace(InHlsl[i]);
148   Если (Separators.FindChar(InHlsl[i], Index) && Index != INDEX_NONE)
151     Если (i > TokenStart)
153       Вызывает AddToken(true, FStringView(InHlsl).Mid(TokenStart, i - TokenStart))
156     Если (!bWhitespace)
158       Записывает в TokenIsWhitespace значение false
161     Если (InHlsl[i] == '/' && (i + 1 != TargetLength) && InHlsl[i + 1] == '/')
164       Объявляет — int32 FoundEndIdx = InHlsl.Find("\n", ESearchCase::CaseSensitive, ESearchDir::FromStart, i + 2);
165       Если (FoundEndIdx == INDEX_NONE)
167         Записывает в FoundEndIdx значение TargetLength - 1
170       Вызывает AddToken(IncludeComments, FStringView(InHlsl).Mid(i, FoundEndIdx - i + 1))
171       Записывает в i значение FoundEndIdx + 1
173     Иначе
173       Если (InHlsl[i] == '/' && (i + 1 != TargetLength) && InHlsl[i + 1] == '*')
176         Объявляет — int32 FoundEndIdx = InHlsl.Find("*/", ESearchCase::CaseSensitive, ESearchDir::FromStart, i + 2);
177         Если (FoundEndIdx != INDEX_NONE)
180           Обновляет FoundEndIdx операцией += с 1
182         Иначе
185           Записывает в FoundEndIdx значение TargetLength - 1
188         Вызывает AddToken(IncludeComments, FStringView(InHlsl).Mid(i, FoundEndIdx - i + 1))
189         Записывает в i значение FoundEndIdx + 1
191       Иначе
191         Если (InHlsl[i] == '"')
197           Объявляет — int32 FoundEndIdx = InHlsl.Find("\"", ESearchCase::CaseSensitive, ESearchDir::FromStart, i + 1);
198           Если (FoundEndIdx == INDEX_NONE)
201             Записывает в FoundEndIdx значение TargetLength - 1
204           Вызывает AddToken(true, FStringView(InHlsl).Mid(i, FoundEndIdx - i + 1))
205           Записывает в i значение FoundEndIdx + 1
208         Иначе
210           Вызывает AddToken(true, FStringView(InHlsl).Mid(i, 1))
211           Операция — i++
215     Записывает в TokenStart значение i
217   Иначе
219     Если (!bWhitespace)
221       Записывает в TokenIsWhitespace значение false
225     Операция — i++
230 Если (TokenStart < TargetLength)
232   Вызывает AddToken(true, FStringView(InHlsl).Mid(TokenStart))
234 Возвращает true
```

<a id="sym-385163"></a>

## UNiagaraNodeCustomHlsl::GetTokensFromString::__anon7952f7100102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 131 · function

```
UNiagaraNodeCustomHlsl::GetTokensFromString::__anon7952f7100102(bool DoAdd, FStringView TokenString)
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — [&]
132 Если (DoAdd && (!TokenIsWhitespace || IncludeWhitespace))
134   Вызывает OutTokens.Add(TokenString)
138 Записывает в TokenIsWhitespace значение true
```

<a id="sym-385164"></a>

## UNiagaraNodeCustomHlsl::GetTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 237 · function

```
bool UNiagaraNodeCustomHlsl::GetTokens(TArray<FStringView> & OutTokens,bool IncludeComments,bool IncludeWhitespace) const
```

Возвращает результат GetTokensFromString с аргументами CustomHlsl, OutTokens, IncludeComments, IncludeWhitespace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает GetTokensFromString(CustomHlsl, OutTokens, IncludeComments, IncludeWhitespace)
```

<a id="sym-385165"></a>

## UNiagaraNodeCustomHlsl::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 242 · function

```
void UNiagaraNodeCustomHlsl::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 242–270

```
244 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
246 Объявляет — bool bRequiresRecompilation = false;
248 Если (PropertyChangedEvent.Property)
250   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
251   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNodeCustomHlsl, CustomHlsl))
253     Записывает в bRequiresRecompilation значение true
255   Иначе
255     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNodeCustomHlsl, AbsoluteIncludeFilePaths))
257       Записывает в bRequiresRecompilation значение true
259     Иначе
259       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNodeCustomHlsl, VirtualIncludeFilePaths))
261         Записывает в bRequiresRecompilation значение true
265 Если (bRequiresRecompilation)
267   Вызывает RefreshFromExternalChanges()
268   Вызывает GetNiagaraGraph()->NotifyGraphNeedsRecompile()
```

<a id="sym-385166"></a>

## UNiagaraNodeCustomHlsl::InitAsCustomHlslDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 272 · function

```
void UNiagaraNodeCustomHlsl::InitAsCustomHlslDynamicInput(const FNiagaraTypeDefinition & OutputType)
```

AST · строки 272–279

```
274 Вызывает Modify()
275 Вызывает ReallocatePins()
276 Вызывает RequestNewTypedPin(EGPD_Input, FNiagaraTypeDefinition::GetParameterMapDef(), FName("Map"))
277 Вызывает RequestNewTypedPin(EGPD_Output, OutputType, FName("CustomHLSLOutput"))
278 Записывает в ScriptUsage значение ENiagaraScriptUsage::DynamicInput
```

<a id="sym-385167"></a>

## UNiagaraNodeCustomHlsl::CallsImpureDataInterfaceFunctions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 281 · function

```
bool UNiagaraNodeCustomHlsl::CallsImpureDataInterfaceFunctions() const
```

AST · строки 281–330

```
283 Объявляет — TArray<FString> ImpureFunctionNames;
285 Объявляет — FPinCollectorArray InputPins;
286 Вызывает GetInputPins(InputPins)
288 Перебор — for (const UEdGraphPin* InputPin : InputPins)
290   Объявляет — FNiagaraTypeDefinition NiagaraType = UEdGraphSchema_Niagara::PinToTypeDefinition(InputPin, ENiagaraStructConversion::Simulation);
291   Если (NiagaraType.IsDataInterface())
293     Если (UNiagaraDataInterface* DataInterfaceClass = CastChecked<UNiagaraDataInterface>(NiagaraType.GetClass()->GetDefaultObject(false)))
295       Объявляет — TArray<FNiagaraFunctionSignature> FunctionSignatures;
296       Вызывает DataInterfaceClass->GetFunctionSignatures(FunctionSignatures)
298       Перебор — for (const FNiagaraFunctionSignature& FunctionSignature : FunctionSignatures)
300         Если (FunctionSignature.bRequiresExecPin)
302           Объявляет — TStringBuilder<256> Builder;
303           Вызывает InputPin->PinName.AppendString(Builder)
304           Вызывает Builder.AppendChar(TCHAR('.'))
305           Вызывает FunctionSignature.Name.AppendString(Builder)
307           Вызывает ImpureFunctionNames.AddUnique(Builder.ToString())
314 Если (!ImpureFunctionNames.IsEmpty())
316   Объявляет — TArray<FStringView> CustomHlslTokens;
317   Вызывает GetTokensFromString(CustomHlsl, CustomHlslTokens, false, false)
319   Перебор — for (const FString& ImpureFunctionName : ImpureFunctionNames)
321     Если (CustomHlslTokens.Contains(ImpureFunctionName))
323       Возвращает true
328 Возвращает false
```

<a id="sym-385168"></a>

## UNiagaraNodeCustomHlsl::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 332 · function

```
bool UNiagaraNodeCustomHlsl::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

AST · строки 332–342

```
334 Если (GraphPinObj == PinPendingRename && ScriptUsage != ENiagaraScriptUsage::DynamicInput)
336   Возвращает true
338 Иначе
340   Возвращает false
```

<a id="sym-385169"></a>

## UNiagaraNodeCustomHlsl::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 344 · function

```
bool UNiagaraNodeCustomHlsl::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

AST · строки 344–357

```
347 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
348 Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(GraphPinObj);
349 Если (TypeDef.IsValid() && GraphPinObj && CanRenamePin(GraphPinObj) && ScriptUsage != ENiagaraScriptUsage::DynamicInput)
351   Возвращает true
353 Иначе
355   Возвращает false
```

<a id="sym-385170"></a>

## UNiagaraNodeCustomHlsl::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 359 · function

```
bool UNiagaraNodeCustomHlsl::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

AST · строки 359–384

```
363 Объявляет — FString NewName = InName.ToString();
364 Объявляет — FString SanitizedNewName = FNiagaraHlslTranslator::GetSanitizedSymbolName(NewName);
366 Если (NewName != SanitizedNewName || NewName.Len() == 0)
368   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InvalidPinName_Restricted", "Pin \"{0}\" cannot be renamed to \"{1}\". Certain words are restricted, as are spaces and special characters. Suggestion: \"{2}\""), InGraphPinObj->GetDisplayName(), InName, FText::FromString(SanitizedNewName))
369   Возвращает false
371 Объявляет — TSet<FName> Names;
372 Цикл — for (int32 i = 0; i < Pins.Num(); i++)
374   Если (Pins[i] != InGraphPinObj)
375     Вызывает Names.Add(Pins[i]->GetFName())
377 Если (Names.Contains(*NewName))
379   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InvalidPinName_Conflicts", "Pin \"{0}\" cannot be renamed to \"{1}\" as it conflicts with another name in use. Suggestion: \"{2}\""), InGraphPinObj->GetDisplayName(), InName, FText::FromName(FNiagaraUtilities::GetUniqueName(*SanitizedNewName, Names)))
380   Возвращает false
382 Записывает в OutErrorMessage значение FText::GetEmpty()
383 Возвращает true
```

<a id="sym-385171"></a>

## UNiagaraNodeCustomHlsl::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 386 · function

```
bool UNiagaraNodeCustomHlsl::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents)
```

AST · строки 386–403

```
388 Если (Pins.Contains(InGraphPinObj))
390   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("Rename Pin", "Renamed pin"));
391   Вызывает Modify()
392   Вызывает InGraphPinObj->Modify()
394   Объявляет — FString OldPinName = InGraphPinObj->PinName.ToString();
395   Записывает в InGraphPinObj->PinName значение *InName.ToString()
396   Записывает в InGraphPinObj->PinFriendlyName значение InName
397   Если (bSuppressEvents == false)
398     Вызывает OnPinRenamed(InGraphPinObj, OldPinName)
400   Возвращает true
402 Возвращает false
```

<a id="sym-385172"></a>

## UNiagaraNodeCustomHlsl::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 405 · function

```
bool UNiagaraNodeCustomHlsl::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

AST · строки 405–412

```
407 Если (InGraphPinObj == PinPendingRename)
409   Записывает в PinPendingRename значение nullptr
411 Возвращает true
```

<a id="sym-385173"></a>

## UNiagaraNodeCustomHlsl::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 416 · function

```
void UNiagaraNodeCustomHlsl::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 416–431

```
418 Объявляет — TSet<FName> Names;
419 Цикл — for (int32 i = 0; i < Pins.Num(); i++)
421   Если (Pins[i] != NewPin)
422     Вызывает Names.Add(Pins[i]->GetFName())
424 Объявляет — FNameBuilder OriginalPinName(NewPin->GetFName());
425 Объявляет — const FName SanitizedName = *FNiagaraHlslTranslator::GetSanitizedSymbolName(OriginalPinName.ToView());
426 Объявляет — FName Name = FNiagaraUtilities::GetUniqueName(SanitizedName, Names);
427 Записывает в NewPin->PinName значение Name
428 Вызывает UNiagaraNodeWithDynamicPins::OnNewTypedPinAdded(NewPin)
429 Вызывает RebuildSignatureFromPins()
430 Записывает в PinPendingRename значение NewPin
```

<a id="sym-385174"></a>

## UNiagaraNodeCustomHlsl::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 434 · function

```
void UNiagaraNodeCustomHlsl::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldPinName)
```

AST · строки 434–438

```
436 Вызывает UNiagaraNodeWithDynamicPins::OnPinRenamed(RenamedPin, OldPinName)
437 Вызывает RebuildSignatureFromPins()
```

<a id="sym-385175"></a>

## UNiagaraNodeCustomHlsl::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 441 · function

```
void UNiagaraNodeCustomHlsl::RemoveDynamicPin(UEdGraphPin * Pin)
```

AST · строки 441–445

```
443 Вызывает UNiagaraNodeWithDynamicPins::RemoveDynamicPin(Pin)
444 Вызывает RebuildSignatureFromPins()
```

<a id="sym-385176"></a>

## UNiagaraNodeCustomHlsl::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 447 · function

```
void UNiagaraNodeCustomHlsl::MoveDynamicPin(UEdGraphPin * Pin,int32 DirectionToMove)
```

AST · строки 447–451

```
449 Вызывает UNiagaraNodeWithDynamicPins::MoveDynamicPin(Pin, DirectionToMove)
450 Вызывает RebuildSignatureFromPins()
```

<a id="sym-385177"></a>

## UNiagaraNodeCustomHlsl::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 453 · function

```
void UNiagaraNodeCustomHlsl::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 453–548

```
455 Вызывает Super::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
456 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
458   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
459   Завершает вызов без значения
462 Объявляет — TArray<FStringView> TokenViews;
463 Вызывает GetTokens(TokenViews, false, false)
464 Объявляет — TArray<FString> Tokens;
465 Вызывает Tokens.Reset(TokenViews.Num())
466 Перебор — for (const FStringView View : TokenViews)
468   Вызывает Tokens.Push(FString(View))
471 Объявляет — FPinCollectorArray InputPins;
472 Вызывает GetInputPins(InputPins)
474 Объявляет — FPinCollectorArray OutputPins;
475 Вызывает GetOutputPins(OutputPins)
477 Объявляет — int32 ParamMapIdx = INDEX_NONE;
479 Если (InputPins.Num() == Signature.Inputs.Num() + 1 && OutputPins.Num() == Signature.Outputs.Num() + 1)
481   Объявляет — TArray<FNiagaraVariable> LocalVars;
482   Объявляет — bool bHasParamMapInput = false;
483   Объявляет — bool bHasParamMapOutput = false;
484   Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
486     Если (IsAddPin(InputPins[i]))
487       Переходит к следующей итерации — continue;
489     Объявляет — FNiagaraVariable Input = Signature.Inputs[i];
490     Если (Input.GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
492       Записывает в bHasParamMapInput значение true
493       Если (InputPins[i]->LinkedTo.Num() != 0)
495         Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin(InputPins[i]->LinkedTo[0])
498     Иначе
500       Вызывает LocalVars.Add(Input)
504   Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
506     Если (IsAddPin(OutputPins[i]))
507       Переходит к следующей итерации — continue;
509     Объявляет — FNiagaraVariable Output = Signature.Outputs[i];
510     Если (Output.GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
512       Записывает в bHasParamMapOutput значение true
513       Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, OutputPins[i])
515     Иначе
517       Вызывает LocalVars.Add(Output)
521   Объявляет — TArray<FString> PossibleNamespaces;
522   Вызывает FNiagaraParameterUtilities::GetValidNamespacesForReading(OutHistory.GetBaseUsageContext(), 0, PossibleNamespaces)
524   Если ((bHasParamMapOutput || bHasParamMapInput) && ParamMapIdx != INDEX_NONE)
526     Цикл — for (int32 i = 0; i < Tokens.Num(); i++)
528       Объявляет — bool bFoundLocal = false;
529       Если (INDEX_NONE != FNiagaraVariable::SearchArrayForPartialNameMatch(LocalVars, *Tokens[i]))
531         Записывает в bFoundLocal значение true
534       Если (!bFoundLocal && Tokens[i].Contains(TEXT(".")))
536         Перебор — for (const FString& ValidNamespace : PossibleNamespaces)
539           Если (Tokens[i].StartsWith(ValidNamespace, ESearchCase::CaseSensitive))
541             Вызывает OutHistory.HandleExternalVariableRead(ParamMapIdx, *Tokens[i])
```

<a id="sym-385178"></a>

## GetFileContentHash

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 550 · function

```
FNiagaraCompileHash GetFileContentHash(const FString & FileContents)
```

AST · строки 550–561

```
552 Объявляет — FSHA1 CompileHash;
553 Вызывает CompileHash.UpdateWithString(*FileContents, FileContents.Len())
554 Вызывает CompileHash.Final()
556 Объявляет — TArray<uint8> DataHash;
557 Вызывает DataHash.AddUninitialized(FSHA1::DigestSize)
558 Вызывает CompileHash.GetHash(DataHash.GetData())
560 Возвращает FNiagaraCompileHash(DataHash)
```

<a id="sym-385179"></a>

## UNiagaraNodeCustomHlsl::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 563 · function

```
void UNiagaraNodeCustomHlsl::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

AST · строки 563–591

```
565 Перебор — for (const auto& [IncludePath] : AbsoluteIncludeFilePaths)
567   Если (IncludePath.IsEmpty())
569     Переходит к следующей итерации — continue;
572   Если (FString FileContents; FFileHelper::LoadFileToString(FileContents, *IncludePath))
574     Вызывает HashCollector.AddHash(GetFileContentHash(FileContents), IncludePath)
578 Перебор — for (const FString& IncludePath : VirtualIncludeFilePaths)
580   Если (IncludePath.IsEmpty())
582     Переходит к следующей итерации — continue;
585   Объявляет — FString FileContents;
586   Если (LoadShaderSourceFile(*IncludePath, SP_PCD3D_SM5, &FileContents, nullptr))
588     Вызывает HashCollector.AddHash(GetFileContentHash(FileContents), IncludePath)
```

<a id="sym-385180"></a>

## UNiagaraNodeCustomHlsl::ReplaceExactMatchTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 594 · function

```
uint32 UNiagaraNodeCustomHlsl::ReplaceExactMatchTokens(TArray<FString> & Tokens,FStringView SrcString,FStringView ReplaceString,bool bAllowNamespaceSeparation)
```

AST · строки 594–621

```
596 Объявляет — const int32 SrcLength = SrcString.Len();
598 Объявляет — uint32 Count = 0;
599 Цикл — for (int32 i = 0; i < Tokens.Num(); i++)
601   Если (FStringView(Tokens[i]).StartsWith(SrcString, ESearchCase::CaseSensitive))
603     Объявляет — const int32 TokenLength = Tokens[i].Len();
605     Если (TokenLength > SrcLength)
607       Если (bAllowNamespaceSeparation && Tokens[i][SrcLength] == TCHAR('.'))
609         Записывает в Tokens[i] значение ReplaceString + Tokens[i].Mid(SrcLength)
610         Операция — ++Count
613     Иначе
615       Записывает в Tokens[i] значение ReplaceString
616       Операция — ++Count
620 Возвращает Count
```

<a id="sym-385181"></a>

## UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 624 · function

```
bool UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 624–627

```
626 Возвращает Super::AllowNiagaraTypeForAddPin(InType) || InType.IsDataInterface()
```

<a id="sym-385182"></a>

## UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 629 · function

```
bool UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType,EEdGraphPinDirection InDirection) const
```

AST · строки 629–639

```
631 Если (AllowNiagaraTypeForAddPin(InType))
633   Если (InType.IsStatic() && InDirection == EGPD_Output)
634     Возвращает false
635   Иначе
636     Возвращает true
638 Возвращает false
```

<a id="sym-385183"></a>

## UNiagaraNodeCustomHlsl::ReferencesVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 641 · function

```
bool UNiagaraNodeCustomHlsl::ReferencesVariable(const FNiagaraVariableBase & InVar) const
```

AST · строки 641–661

```
646 Объявляет — TArray<FStringView> Tokens;
648 Вызывает GetTokens(Tokens, false, false)
650 Объявляет — const FString VariableName = InVar.GetName().ToString();
652 Перебор — for (const FStringView& Token : Tokens)
654   Если (Token.Contains(VariableName))
656     Возвращает true
660 Возвращает false
```

<a id="sym-385184"></a>

## UNiagaraNodeCustomHlsl::RebuildSignatureFromPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeCustomHlsl.cpp, строка 663 · function

```
void UNiagaraNodeCustomHlsl::RebuildSignatureFromPins()
```

AST · строки 663–696

```
665 Вызывает Modify()
666 Объявляет — FNiagaraFunctionSignature Sig = Signature;
667 Вызывает Sig.Inputs.Empty()
668 Вызывает Sig.Outputs.Empty()
670 Объявляет — FPinCollectorArray InputPins;
671 Объявляет — FPinCollectorArray OutputPins;
672 Вызывает GetInputPins(InputPins)
673 Вызывает GetOutputPins(OutputPins)
675 Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(GetSchema());
677 Перебор — for (UEdGraphPin* Pin : InputPins)
679   Если (IsAddPin(Pin))
681     Переходит к следующей итерации — continue;
683   Вызывает Sig.Inputs.Add(Schema->PinToNiagaraVariable(Pin, true))
686 Перебор — for (UEdGraphPin* Pin : OutputPins)
688   Если (IsAddPin(Pin))
690     Переходит к следующей итерации — continue;
692   Вызывает Sig.Outputs.Add(Schema->PinToNiagaraVariable(Pin, false))
695 Записывает в Signature значение Sig
```

<a id="sym-385185"></a>

## UNiagaraNodeDataSetBase::UNiagaraNodeDataSetBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 18 · function

```
UNiagaraNodeDataSetBase::UNiagaraNodeDataSetBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer), ExternalStructAsset(nullptr)
20 Пустое тело функции.
```

<a id="sym-385186"></a>

## UNiagaraNodeDataSetBase::InitializeFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 23 · function

```
bool UNiagaraNodeDataSetBase::InitializeFromStruct(const UStruct * PayloadStruct)
```

AST · строки 23–31

```
25 Если (InitializeFromStructInternal(PayloadStruct))
28   Возвращает true
30 Возвращает false
```

<a id="sym-385187"></a>

## UNiagaraNodeDataSetBase::InitializeFromStructInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 33 · function

```
bool UNiagaraNodeDataSetBase::InitializeFromStructInternal(const UStruct * PayloadStruct)
```

AST · строки 33–43

```
35 Если (!PayloadStruct)
37   Возвращает false
40 Записывает в ExternalStructAsset значение PayloadStruct
42 Возвращает SynchronizeWithStruct()
```

<a id="sym-385188"></a>

## UNiagaraNodeDataSetBase::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 46 · function

```
void UNiagaraNodeDataSetBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–53

```
48 Если (PropertyChangedEvent.Property != nullptr)
50   Вызывает ReallocatePins()
52 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-385189"></a>

## UNiagaraNodeDataSetBase::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 56 · function

```
FLinearColor UNiagaraNodeDataSetBase::GetNodeTitleColor() const
```

AST · строки 56–60

```
58 Вызывает check(DataSet.Type == ENiagaraDataSetType::Event)
59 Возвращает CastChecked<UEdGraphSchema_Niagara>(GetSchema())->NodeTitleColor_Event
```

<a id="sym-385190"></a>

## UNiagaraNodeDataSetBase::AddParameterMapPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 62 · function

```
void UNiagaraNodeDataSetBase::AddParameterMapPins()
```

AST · строки 62–71

```
64 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
65 Объявляет — UEdGraphPin* ParamMapInPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), ParamMapInVarName, 0);
66 Записывает в ParamMapInPin->bDefaultValueIsIgnored значение true
67 Записывает в ParamMapInPin->PinFriendlyName значение LOCTEXT("UNiagaraNodeWriteDataSetParamMapInPin", "ParamMap")
68 Объявляет — UEdGraphPin* ParamMapOutPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), ParamMapOutVarName, 1);
69 Записывает в ParamMapOutPin->bDefaultValueIsIgnored значение true
70 Записывает в ParamMapOutPin->PinFriendlyName значение LOCTEXT("UNiagaraNodeWriteDataSetParamMapOutPin", "ParamMap")
```

<a id="sym-385191"></a>

## UNiagaraNodeDataSetBase::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 73 · function

```
void UNiagaraNodeDataSetBase::PostLoad()
```

AST · строки 73–104

```
75 Вызывает Super::PostLoad()
76 Если (ExternalStructAsset == nullptr)
78   Объявляет — const TArray<FNiagaraTypeDefinition>& PayloadTypes = FNiagaraTypeRegistry::GetRegisteredPayloadTypes();
79   Объявляет — const FNiagaraTypeDefinition* PayloadType = PayloadTypes.FindByPredicate([&](const FNiagaraTypeDefinition& Type) { return Type.GetName() == DataSet.Name.ToString(); });
80   Если (PayloadType != nullptr && PayloadType->GetStruct() != nullptr)
82     Записывает в ExternalStructAsset значение PayloadType->GetStruct()
92 Если (ExternalStructAsset != nullptr && !IsSynchronizedWithStruct(true, nullptr, true))
94   Вызывает SynchronizeWithStruct()
95   Вызывает ReallocatePins()
98 Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
100 Если (NiagaraVer < FNiagaraCustomVersion::AddingParamMapToDataSetBaseNode)
102   Вызывает ReallocatePins()
```

<a id="sym-385192"></a>

## UNiagaraNodeDataSetBase::PostLoad::__anon89e3d8430102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 79 · function

```
UNiagaraNodeDataSetBase::PostLoad::__anon89e3d8430102(const FNiagaraTypeDefinition& Type)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [&]
79 Возвращает Type.GetName() == DataSet.Name.ToString()
```

<a id="sym-385193"></a>

## UNiagaraNodeDataSetBase::IsSynchronizedWithStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 106 · function

```
bool UNiagaraNodeDataSetBase::IsSynchronizedWithStruct(bool bIgnoreConditionVariable,FString * Issues,bool bLogIssues) const
```

AST · строки 106–214

```
108 Если (ExternalStructAsset != nullptr)
110   Объявляет — bool bFoundIssues = false;
113   Цикл — for (TFieldIterator<FProperty> PropertyIt(ExternalStructAsset, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
115     Объявляет — const FProperty* Property = *PropertyIt;
117     Если (bIgnoreConditionVariable && Property->IsA<FBoolProperty>() && Property->GetFName() == ConditionVarName)
119       Переходит к следующей итерации — continue;
122     Объявляет — const FNiagaraVariable* VarFound = Variables.FindByPredicate([&](const FNiagaraVariable& Var) { return Var.GetName() == Property->GetFName(); });
123     Если (VarFound == nullptr)
125       Записывает в bFoundIssues значение true
126       Если (bLogIssues)
128         Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls Unable to find matching variable for struct property: '%ls' ... possible add?", *GetPathNameSafe(this), *GetPathNameSafe(Property))
130       Если (Issues != nullptr)
132         Вызывает Issues->Append(FString::Printf(TEXT("Unable to find matching variable for struct property: '%s' ... possible add?\n"), *Property->GetName()))
135     Иначе
137       Объявляет — FNiagaraTypeDefinition TypeDefFound;
138       Если (GetSupportedNiagaraTypeDef(Property, TypeDefFound))
140         Если (VarFound->GetType() != TypeDefFound)
142           Записывает в bFoundIssues значение true
143           Если (bLogIssues)
145             Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls Matching variable for struct property '%ls', but different type:  Existing Type:'%ls' vs New Type:'%ls' ... possible type change in user-defined struct?", *GetPathNameSafe(this), *GetPathNameSafe(Property), *VarFound->GetType().GetName(), *TypeDefFound.GetName())
147           Если (Issues != nullptr)
149             Вызывает Issues->Append(FString::Printf(TEXT("Matching variable for struct property '%s', but different type: Existing Type:'%s' vs New Type:'%s' ... possible type change in user-defined struct?\n"), *Property->GetName(), *VarFound->GetType().GetName(), *TypeDefFound.GetName()))
153       Иначе
155         Записывает в bFoundIssues значение true
156         Если (bLogIssues)
158           Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls Matching variable for struct property '%ls', but different type:  Existing Type:'%ls' vs New Type:'Unsupported' ... possible type change in user-defined struct?", *GetPathNameSafe(this), *GetPathNameSafe(Property), *VarFound->GetType().GetName())
160         Если (Issues != nullptr)
162           Вызывает Issues->Append(FString::Printf(TEXT("Matching variable for struct property '%s', but different type: Existing Type:'%s' vs New Type:'Unsupported' ... possible type change in user-defined struct?\n"), *Property->GetName(), *VarFound->GetType().GetName()))
171   Перебор — for (const FNiagaraVariable& Var : Variables)
173     Объявляет — bool bFound = false;
174     Цикл — for (TFieldIterator<FProperty> PropertyIt(ExternalStructAsset, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
176       Объявляет — const FProperty* Property = *PropertyIt;
177       Если (Property->GetName() == Var.GetName().ToString())
179         Записывает в bFound значение true
180         Выходит из ближайшего цикла или switch — break;
184     Если (!bFound)
186       Записывает в bFoundIssues значение true
187       Если (bLogIssues)
189         Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls Unable to find matching struct property for variable: '%ls' ... possible removal?", *GetPathNameSafe(this), *Var.GetName().ToString())
192       Если (Issues != nullptr)
194         Вызывает Issues->Append(FString::Printf(TEXT("Unable to find matching struct property for variable: '%s' ... possible removal?\n"), *Var.GetName().ToString()))
199   Возвращает !bFoundIssues
201 Иначе
203   Если (bLogIssues)
205     Вызывает UE_LOGF(LogNiagaraEditor, Warning, "%ls Unable to find matching Niagara Type: %ls", *GetPathNameSafe(this), *DataSet.Name.ToString())
208   Если (Issues != nullptr)
210     Вызывает Issues->Append(FString::Printf(TEXT("Unable to find matching Niagara Type: %s\n"), *DataSet.Name.ToString()))
212   Возвращает false
```

<a id="sym-385194"></a>

## UNiagaraNodeDataSetBase::IsSynchronizedWithStruct::__anon89e3d8430202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 122 · function

```
UNiagaraNodeDataSetBase::IsSynchronizedWithStruct::__anon89e3d8430202(const FNiagaraVariable& Var)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [&]
122 Возвращает Var.GetName() == Property->GetFName()
```

<a id="sym-385195"></a>

## UNiagaraNodeDataSetBase::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 216 · function

```
bool UNiagaraNodeDataSetBase::RefreshFromExternalChanges()
```

AST · строки 216–225

```
218 Если (!IsSynchronizedWithStruct(true, nullptr, false))
220   Вызывает SynchronizeWithStruct()
221   Вызывает ReallocatePins()
222   Возвращает true
224 Возвращает false
```

<a id="sym-385196"></a>

## UNiagaraNodeDataSetBase::GetSupportedNiagaraTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 227 · function

```
bool UNiagaraNodeDataSetBase::GetSupportedNiagaraTypeDef(const FProperty * Property,FNiagaraTypeDefinition & TypeDef) const
```

AST · строки 227–286

```
229 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(Property);
230 Если (Property->IsA(FFloatProperty::StaticClass()))
232   Записывает в TypeDef значение FNiagaraTypeDefinition::GetFloatDef()
233   Возвращает true
235 Иначе
235   Если (Property->IsA(FDoubleProperty::StaticClass()))
237     Записывает в TypeDef значение FNiagaraTypeDefinition::GetFloatDef()
238     Возвращает true
240   Иначе
240     Если (Property->IsA(FBoolProperty::StaticClass()))
242       Записывает в TypeDef значение FNiagaraTypeDefinition::GetBoolDef()
243       Возвращает true
245     Иначе
245       Если (Property->IsA(FIntProperty::StaticClass()))
247         Записывает в TypeDef значение FNiagaraTypeDefinition::GetIntDef()
248         Возвращает true
250       Иначе
250         Если (StructProp && StructProp->Struct == FNiagaraTypeDefinition::GetVec2Struct())
252           Записывает в TypeDef значение FNiagaraTypeDefinition::GetVec2Def()
253           Возвращает true
255         Иначе
255           Если (StructProp && StructProp->Struct == FNiagaraTypeDefinition::GetVec3Struct())
257             Записывает в TypeDef значение FNiagaraTypeDefinition::GetVec3Def()
258             Возвращает true
260           Иначе
260             Если (StructProp && StructProp->Struct == FNiagaraTypeDefinition::GetVec4Struct())
262               Записывает в TypeDef значение FNiagaraTypeDefinition::GetVec4Def()
263               Возвращает true
265             Иначе
265               Если (StructProp && StructProp->Struct == FNiagaraTypeDefinition::GetColorStruct())
267                 Записывает в TypeDef значение FNiagaraTypeDefinition::GetColorDef()
268                 Возвращает true
270               Иначе
270                 Если (StructProp && StructProp->Struct == FNiagaraTypeDefinition::GetPositionStruct())
272                   Записывает в TypeDef значение FNiagaraTypeDefinition::GetPositionDef()
273                   Возвращает true
275                 Иначе
275                   Если (StructProp && StructProp->Struct == FNiagaraTypeDefinition::GetQuatStruct())
277                     Записывает в TypeDef значение FNiagaraTypeDefinition::GetQuatDef()
278                     Возвращает true
280                   Иначе
280                     Если (StructProp && StructProp->Struct)
282                       Записывает в TypeDef значение FNiagaraTypeDefinition(FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(StructProp->Struct, ENiagaraStructConversion::UserFacing))
283                       Возвращает FNiagaraTypeRegistry::GetRegisteredParameterTypes().Contains(TypeDef)
285 Возвращает false
```

<a id="sym-385197"></a>

## UNiagaraNodeDataSetBase::SynchronizeWithStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeDataSetBase.cpp, строка 288 · function

```
bool UNiagaraNodeDataSetBase::SynchronizeWithStruct()
```

AST · строки 288–322

```
291 Вызывает Variables.Empty()
292 Вызывает VariableFriendlyNames.Empty()
293 Записывает в DataSet значение FNiagaraDataSetID()
302 Цикл — for (TFieldIterator<FProperty> PropertyIt(ExternalStructAsset, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
304   Объявляет — const FProperty* Property = *PropertyIt;
305   Объявляет — FText DisplayNameText = Property->GetDisplayNameText();
306   Объявляет — FString DisplayName = DisplayNameText.ToString();
307   Объявляет — FNiagaraTypeDefinition TypeDef;
309   Если (GetSupportedNiagaraTypeDef(Property, TypeDef))
311     Вызывает Variables.Add(FNiagaraVariable(TypeDef, *Property->GetName()))
312     Вызывает VariableFriendlyNames.Add(DisplayName)
314   Иначе
316     Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Could not add property %ls in struct %ls to NiagaraNodeDataSetBase, class %ls", *Property->GetName(), *ExternalStructAsset->GetName(), ExternalStructAsset->GetClass() ? *ExternalStructAsset->GetClass()->GetName() : *FString("nullptr"))
320 Записывает в DataSet.Name значение *ExternalStructAsset->GetName()
321 Возвращает true
```

<a id="sym-385198"></a>

## UNiagaraNodeEmitter::PostInitProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 25 · function

```
void UNiagaraNodeEmitter::PostInitProperties()
```

AST · строки 25–31

```
27 Вызывает Super::PostInitProperties()
28 Записывает в PinPendingRename значение nullptr
29 Записывает в CachedGraphWeakPtr значение nullptr
30 Записывает в CachedScriptSourceWeakPtr значение nullptr
```

<a id="sym-385199"></a>

## UNiagaraNodeEmitter::GetOwnerSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 33 · function

```
UNiagaraSystem * UNiagaraNodeEmitter::GetOwnerSystem() const
```

AST · строки 33–36

```
35 Возвращает OwnerSystem
```

<a id="sym-385200"></a>

## UNiagaraNodeEmitter::SetOwnerSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 38 · function

```
void UNiagaraNodeEmitter::SetOwnerSystem(UNiagaraSystem * InOwnerSystem)
```

AST · строки 38–42

```
40 Записывает в OwnerSystem значение InOwnerSystem
41 Вызывает RefreshFromExternalChanges()
```

<a id="sym-385201"></a>

## UNiagaraNodeEmitter::GetEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 44 · function

```
FGuid UNiagaraNodeEmitter::GetEmitterHandleId() const
```

AST · строки 44–47

```
46 Возвращает EmitterHandleId
```

<a id="sym-385202"></a>

## UNiagaraNodeEmitter::SetEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 49 · function

```
void UNiagaraNodeEmitter::SetEmitterHandleId(FGuid InEmitterHandleId)
```

AST · строки 49–53

```
51 Записывает в EmitterHandleId значение InEmitterHandleId
52 Записывает в DisplayName значение GetNameFromEmitter()
```

<a id="sym-385203"></a>

## UNiagaraNodeEmitter::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 55 · function

```
void UNiagaraNodeEmitter::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Super::PostLoad()
```

<a id="sym-385204"></a>

## UNiagaraNodeEmitter::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 60 · function

```
bool UNiagaraNodeEmitter::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-385205"></a>

## UNiagaraNodeEmitter::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 65 · function

```
bool UNiagaraNodeEmitter::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-385206"></a>

## UNiagaraNodeEmitter::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 71 · function

```
bool UNiagaraNodeEmitter::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

AST · строки 71–79

```
73 Если (InName.IsEmptyOrWhitespace())
75   Записывает в OutErrorMessage значение LOCTEXT("InvalidName", "Invalid pin name")
76   Возвращает false
78 Возвращает true
```

<a id="sym-385207"></a>

## UNiagaraNodeEmitter::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 81 · function

```
bool UNiagaraNodeEmitter::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-385208"></a>

## UNiagaraNodeEmitter::GenerateCompileHashForClassMembers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 86 · function

```
bool UNiagaraNodeEmitter::GenerateCompileHashForClassMembers(const UClass * InClass,FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 86–115

```
88 Если (InClass == UNiagaraNodeEmitter::StaticClass())
91   Объявляет — FName EmitterName;
92   Если (OwnerSystem != nullptr && EmitterHandleId.IsValid())
94     Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem->GetEmitterHandles())
96       Если (EmitterHandle.GetId() == EmitterHandleId)
98         Записывает в EmitterName значение (EmitterHandle.GetName())
99         Выходит из ближайшего цикла или switch — break;
103   Иначе
103     Если (CachedUniqueName.IsValid())
105       Записывает в EmitterName значение (CachedUniqueName)
108   Вызывает InVisitor->UpdateString(TEXT("EmitterName"), EmitterName.ToString())
109   Возвращает true
111 Иначе
113   Возвращает Super::GenerateCompileHashForClassMembers(InClass, InVisitor)
```

<a id="sym-385209"></a>

## UNiagaraNodeEmitter::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 117 · function

```
void UNiagaraNodeEmitter::AllocateDefaultPins()
```

AST · строки 117–122

```
119 Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = Cast<UEdGraphSchema_Niagara>(GetSchema());
120 Вызывает CreatePin(EGPD_Input, NiagaraSchema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), TEXT("InputMap"))
121 Вызывает CreatePin(EGPD_Output, NiagaraSchema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), TEXT("OutputMap"))
```

<a id="sym-385210"></a>

## UNiagaraNodeEmitter::CanUserDeleteNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 124 · function

```
bool UNiagaraNodeEmitter::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–127

```
126 Возвращает false
```

<a id="sym-385211"></a>

## UNiagaraNodeEmitter::CanDuplicateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 129 · function

```
bool UNiagaraNodeEmitter::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-385212"></a>

## UNiagaraNodeEmitter::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 134 · function

```
FText UNiagaraNodeEmitter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 134–150

```
136 Объявляет — FText UsageText;
137 Если (ScriptType == ENiagaraScriptUsage::EmitterSpawnScript)
139   Записывает в UsageText значение LOCTEXT("SpawnTitle", "Spawn")
141 Иначе
141   Если (ScriptType == ENiagaraScriptUsage::EmitterUpdateScript)
143     Записывает в UsageText значение LOCTEXT("UpdateTitle", "Update")
145   Иначе
147     Записывает в UsageText значение LOCTEXT("Unknown Title", "Unknown")
149 Возвращает FText::Format(LOCTEXT("EmitterNameTitle","Emitter {0} {1}"), DisplayName, UsageText)
```

<a id="sym-385213"></a>

## UNiagaraNodeEmitter::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 152 · function

```
FLinearColor UNiagaraNodeEmitter::GetNodeTitleColor() const
```

AST · строки 152–155

```
154 Возвращает CastChecked<UEdGraphSchema_Niagara>(GetSchema())->NodeTitleColor_Attribute
```

<a id="sym-385214"></a>

## UNiagaraNodeEmitter::NodeConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 157 · function

```
void UNiagaraNodeEmitter::NodeConnectionListChanged()
```

Передаёт управление MarkNodeRequiresSynchronization с аргументами __FUNCTION__, true. Сам вызов записан как отдельная инструкция.

AST · строки 157–161

```
159 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385215"></a>

## UNiagaraNodeEmitter::GetEmitterID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 163 · function

```
FNiagaraEmitterID UNiagaraNodeEmitter::GetEmitterID() const
```

AST · строки 163–179

```
165 Если (OwnerSystem != nullptr && EmitterHandleId.IsValid())
167   Объявляет — const auto& Emitters = OwnerSystem->GetEmitterHandles();
168   Цикл — for (int32 i = 0; i < Emitters.Num(); ++i)
170     Объявляет — const FNiagaraEmitterHandle& EmitterHandle = Emitters[i];
171     Если (EmitterHandle.GetId() == EmitterHandleId)
173       Возвращает FNiagaraEmitterID(i)
178 Возвращает CachedEmitterID
```

<a id="sym-385216"></a>

## UNiagaraNodeEmitter::GetEmitterUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 181 · function

```
FString UNiagaraNodeEmitter::GetEmitterUniqueName() const
```

AST · строки 181–195

```
183 Если (OwnerSystem != nullptr && EmitterHandleId.IsValid())
185   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem->GetEmitterHandles())
187     Если (EmitterHandle.GetId() == EmitterHandleId)
189       Возвращает EmitterHandle.GetUniqueInstanceName()
194 Возвращает CachedUniqueName.ToString()
```

<a id="sym-385217"></a>

## UNiagaraNodeEmitter::GetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 197 · function

```
UNiagaraScriptSource * UNiagaraNodeEmitter::GetScriptSource() const
```

AST · строки 197–221

```
200 Объявляет — FVersionedNiagaraEmitter VersionedEmitter;
201 Если (OwnerSystem)
203   Цикл — for (int32 i = 0; i < OwnerSystem->GetNumEmitters(); ++i)
205     Если (OwnerSystem->GetEmitterHandle(i).GetId() == EmitterHandleId)
207       Записывает в VersionedEmitter значение OwnerSystem->GetEmitterHandle(i).GetInstance()
213 Объявляет — FVersionedNiagaraEmitterData* EmitterData = VersionedEmitter.GetEmitterData();
214 Если (EmitterData && EmitterData->GraphSource)
216   Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(EmitterData->GraphSource);
217   Возвращает Source
220 Возвращает Cast<UNiagaraScriptSource>(CachedScriptSourceWeakPtr.Get())
```

<a id="sym-385218"></a>

## UNiagaraNodeEmitter::GetCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 223 · function

```
UNiagaraGraph * UNiagaraNodeEmitter::GetCalledGraph() const
```

AST · строки 223–254

```
226 Объявляет — FVersionedNiagaraEmitter VersionedEmitter;
227 Если (OwnerSystem)
229   Цикл — for (int32 i = 0; i < OwnerSystem->GetNumEmitters(); ++i)
231     Если (OwnerSystem->GetEmitterHandle(i).GetId() == EmitterHandleId)
233       Записывает в VersionedEmitter значение OwnerSystem->GetEmitterHandle(i).GetInstance()
239 Объявляет — FVersionedNiagaraEmitterData* EmitterData = VersionedEmitter.GetEmitterData();
240 Если (EmitterData && EmitterData->GraphSource)
242   Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(EmitterData->GraphSource);
243   Если (Source)
245     Возвращает Source->NodeGraph
249 Если (UNiagaraGraph* CachedGraph = CachedGraphWeakPtr.Get())
251   Возвращает CachedGraph
253 Возвращает nullptr
```

<a id="sym-385219"></a>

## UNiagaraNodeEmitter::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 256 · function

```
bool UNiagaraNodeEmitter::RefreshFromExternalChanges()
```

AST · строки 256–266

```
258 Записывает в DisplayName значение GetNameFromEmitter()
259 Объявляет — ENodeEnabledState OldEnabledState = GetDesiredEnabledState();
260 Вызывает SyncEnabledState()
261 Если (OldEnabledState != GetDesiredEnabledState())
263   Вызывает MarkNodeRequiresSynchronization(TEXT("Emitter Node Enabled Changed"), true)
265 Возвращает true
```

<a id="sym-385220"></a>

## UNiagaraNodeEmitter::SyncEnabledState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 268 · function

```
void UNiagaraNodeEmitter::SyncEnabledState()
```

AST · строки 268–287

```
270 Если (OwnerSystem != nullptr && EmitterHandleId.IsValid())
272   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem->GetEmitterHandles())
274     Если (EmitterHandle.GetId() == EmitterHandleId)
276       Если (EmitterHandle.GetIsEnabled() == false)
278         Вызывает SetEnabledState(ENodeEnabledState::Disabled, false)
280       Иначе
282         Вызывает SetEnabledState(ENodeEnabledState::Enabled, false)
```

<a id="sym-385221"></a>

## UNiagaraNodeEmitter::SetCachedVariablesForCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 289 · function

```
void UNiagaraNodeEmitter::SetCachedVariablesForCompilation(const FName & InUniqueName,FNiagaraEmitterID InEmitterID,UNiagaraGraph * InGraph,UNiagaraScriptSourceBase * InSource)
```

AST · строки 289–295

```
291 Записывает в CachedUniqueName значение InUniqueName
292 Записывает в CachedEmitterID значение InEmitterID
293 Записывает в CachedGraphWeakPtr значение InGraph
294 Записывает в CachedScriptSourceWeakPtr значение InSource
```

<a id="sym-385222"></a>

## UNiagaraNodeEmitter::GetNameFromEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 298 · function

```
FText UNiagaraNodeEmitter::GetNameFromEmitter()
```

AST · строки 298–315

```
300 Если (OwnerSystem != nullptr && EmitterHandleId.IsValid())
302   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem->GetEmitterHandles())
304     Если (EmitterHandle.GetId() == EmitterHandleId)
306       Возвращает FText::AsCultureInvariant(EmitterHandle.GetName().ToString())
310 Иначе
310   Если (CachedUniqueName.IsValid())
312     Возвращает FText::AsCultureInvariant(CachedUniqueName.ToString())
314 Возвращает FText()
```

<a id="sym-385223"></a>

## UNiagaraNodeEmitter::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 317 · function

```
void UNiagaraNodeEmitter::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 317–473

```
319 Вызывает Super::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
321 Если ((!IsNodeEnabled() && OutHistory.GetIgnoreDisabled()) || (OutHistory.ExclusiveEmitterHandle.IsSet() && (OutHistory.ExclusiveEmitterHandle != GetEmitterHandleId())))
323   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
324   Завершает вызов без значения
327 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
328 Объявляет — FPinCollectorArray InputPins;
329 Вызывает GetInputPins(InputPins)
330 Объявляет — FPinCollectorArray OutputPins;
331 Вызывает GetOutputPins(OutputPins)
333 Объявляет — int32 ParamMapIdx = INDEX_NONE;
334 Если (GetInputPin(0)->LinkedTo.Num() != 0)
336   Если (bRecursive)
338     Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin(UNiagaraNode::TraceOutputPin(GetInputPin(0)->LinkedTo[0]))
340   Иначе
342     Записывает в ParamMapIdx значение OutHistory.CreateParameterMap()
346 Объявляет — const FNiagaraEmitterHandle* EmitterHandle = nullptr;
347 Если (const UNiagaraSystem* System = OutHistory.ConstantResolver->GetSystem())
349   Записывает в EmitterHandle значение System->GetEmitterHandles().FindByPredicate([this](const FNiagaraEmitterHandle& Handle) -> bool { return Handle.GetId() == EmitterHandleId; })
355 Объявляет — const FCompileConstantResolver ChildConstantResolver = EmitterHandle ? OutHistory.ConstantResolver->AsEmitter(EmitterHandle->GetInstance()) : *OutHistory.ConstantResolver;
359 Объявляет — FString EmitterUniqueName = GetEmitterUniqueName();
360 Объявляет — UNiagaraGraph* Graph = GetCalledGraph();
361 Если (Graph && ParamMapIdx != INDEX_NONE && OutHistory.bShouldBuildSubHistories)
363   Вызывает OutHistory.EnterEmitter(EmitterUniqueName, Graph, this)
365   Объявляет — TArray<ENiagaraScriptUsage> Usages;
366   Вызывает Usages.Add(ENiagaraScriptUsage::EmitterSpawnScript)
367   Вызывает Usages.Add(ENiagaraScriptUsage::EmitterUpdateScript)
368   Вызывает Usages.Add(ENiagaraScriptUsage::ParticleSpawnScript)
369   Вызывает Usages.Add(ENiagaraScriptUsage::ParticleSpawnScriptInterpolated)
370   Вызывает Usages.Add(ENiagaraScriptUsage::ParticleUpdateScript)
371   Вызывает Usages.Add(ENiagaraScriptUsage::ParticleEventScript)
372   Вызывает Usages.Add(ENiagaraScriptUsage::ParticleSimulationStageScript)
374   Объявляет — uint32 NodeIdx = OutHistory.BeginNodeVisitation(ParamMapIdx, this);
375   Перебор — for (ENiagaraScriptUsage OutputNodeUsage : Usages)
377     Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
379     Вызывает Graph->FindOutputNodes(OutputNodeUsage, OutputNodes)
382     Объявляет — FNiagaraParameterMapHistoryBuilder ChildBuilder;
383     Записывает в *ChildBuilder.ConstantResolver значение ChildConstantResolver.WithUsage(OutputNodeUsage)
384     Вызывает ChildBuilder.RegisterEncounterableVariables(OutHistory.GetEncounterableVariables())
385     Вызывает ChildBuilder.EnableScriptAllowList(true, GetUsage())
387     Объявляет — TArray<FNiagaraVariable> LocalStaticVars;
388     Вызывает FNiagaraParameterUtilities::FilterToRelevantStaticVariables(OutHistory.StaticVariables, LocalStaticVars, *EmitterUniqueName, TEXT("Emitter"), true)
389     Вызывает ChildBuilder.RegisterExternalStaticVariables(LocalStaticVars)
391     Объявляет — FString LocalEmitterName = TEXT("Emitter");
392     Вызывает ChildBuilder.EnterEmitter(LocalEmitterName, Graph, this)
393     Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
395       Вызывает ChildBuilder.BuildParameterMaps(OutputNode, true)
397     Вызывает ChildBuilder.ExitEmitter(LocalEmitterName, this)
399     Объявляет — FNiagaraAliasContext ResolveAliasesContext(OutputNodeUsage);
400     Вызывает ResolveAliasesContext.ChangeEmitterToEmitterName(EmitterUniqueName)
401     Перебор — for (FNiagaraParameterMapHistory& History : ChildBuilder.Histories)
403       Вызывает OutHistory.Histories[ParamMapIdx].MapPinHistory.Append(History.MapPinHistory)
404       Цикл — for (int32 SrcVarIdx = 0; SrcVarIdx < History.Variables.Num(); SrcVarIdx++)
406         Объявляет — FNiagaraVariable& Var = History.Variables[SrcVarIdx];
407         Записывает в Var значение FNiagaraUtilities::ResolveAliases(Var, ResolveAliasesContext)
409         Объявляет — int32 ExistingIdx = OutHistory.Histories[ParamMapIdx].FindVariable(Var.GetName(), Var.GetType());
410         Если (ExistingIdx == INDEX_NONE)
412           Записывает в ExistingIdx значение OutHistory.AddVariableToHistory(OutHistory.Histories[ParamMapIdx], Var, History.VariablesWithOriginalAliasesIntact[SrcVarIdx], nullptr)
414         Вызывает ensure(ExistingIdx < OutHistory.Histories[ParamMapIdx].PerVariableWarnings.Num())
415         Вызывает ensure(ExistingIdx < OutHistory.Histories[ParamMapIdx].PerVariableReadHistory.Num())
416         Вызывает ensure(ExistingIdx < OutHistory.Histories[ParamMapIdx].PerVariableWriteHistory.Num())
417         Вызывает OutHistory.Histories[ParamMapIdx].PerVariableReadHistory[ExistingIdx].Append(History.PerVariableReadHistory[SrcVarIdx])
418         Вызывает OutHistory.Histories[ParamMapIdx].PerVariableWriteHistory[ExistingIdx].Append(History.PerVariableWriteHistory[SrcVarIdx])
419         Вызывает OutHistory.Histories[ParamMapIdx].PerVariableWarnings[ExistingIdx].Append(History.PerVariableWarnings[SrcVarIdx])
420         Цикл — for (int32 PerConstantIdx = 0; PerConstantIdx < History.PerVariableConstantValue[SrcVarIdx].Num(); PerConstantIdx++)
422           Объявляет — const FString& ConstantStr = History.PerVariableConstantValue[SrcVarIdx][PerConstantIdx];
423           Вызывает OutHistory.Histories[ParamMapIdx].PerVariableConstantValue[ExistingIdx].AddUnique(ConstantStr)
426       Вызывает OutHistory.Histories[ParamMapIdx].EncounteredParameterCollections.Append(History.EncounteredParameterCollections)
427       Вызывает OutHistory.Histories[ParamMapIdx].PinToConstantValues.Append(History.PinToConstantValues)
430     Вызывает ResolveAliasesContext.ChangeRapidIterationParameterMode(FNiagaraAliasContext::ERapidIterationParameterMode::StaticVariables)
433     Цикл — for (int32 StaticVarIdx = 0; StaticVarIdx < ChildBuilder.StaticVariables.Num(); StaticVarIdx++)
435       Объявляет — const FNiagaraVariable& ChildStaticVar = ChildBuilder.StaticVariables[StaticVarIdx];
436       Если (ChildBuilder.StaticVariableExportable[StaticVarIdx])
439         Объявляет — FNiagaraVariable ResolvedStaticVar = FNiagaraUtilities::ResolveAliases(ChildStaticVar, ResolveAliasesContext);
443         Объявляет — int32 FoundStaticVarIdx = OutHistory.StaticVariables.Find(ResolvedStaticVar);
445         Если (FoundStaticVarIdx == INDEX_NONE)
447           Вызывает OutHistory.StaticVariables.Add(ResolvedStaticVar)
448           Вызывает OutHistory.StaticVariableExportable.Emplace(true)
450         Иначе
450           Если (false == OutHistory.StaticVariables[FoundStaticVarIdx].HoldsSameData(ResolvedStaticVar))
452             Вызывает OutHistory.StaticVariables.Add(ResolvedStaticVar)
453             Вызывает OutHistory.StaticVariableExportable.Emplace(true)
456         Вызывает ensure(OutHistory.StaticVariables.Num() == OutHistory.StaticVariableExportable.Num())
461   Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
462   Вызывает OutHistory.ExitEmitter(EmitterUniqueName, this)
465 Перебор — for (UEdGraphPin* Pin : OutputPins)
467   Объявляет — FNiagaraTypeDefinition Type = Schema->PinToTypeDefinition(Pin);
468   Если (Type == FNiagaraTypeDefinition::GetParameterMapDef())
470     Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, Pin)
```

<a id="sym-385224"></a>

## UNiagaraNodeEmitter::BuildParameterMapHistory::__anond2a87abc0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 350 · function

```
bool UNiagaraNodeEmitter::BuildParameterMapHistory::__anond2a87abc0102(const FNiagaraEmitterHandle& Handle)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [this]
351 Возвращает Handle.GetId() == EmitterHandleId
```

<a id="sym-385225"></a>

## UNiagaraNodeEmitter::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 475 · function

```
void UNiagaraNodeEmitter::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 475–544

```
477 Вызывает NIAGARA_SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_Module_NiagaraNodeEmitter_Compile)
478 Объявляет — FPinCollectorArray InputPins;
479 Вызывает GetInputPins(InputPins)
480 Вызывает InputPins.RemoveAll([](UEdGraphPin* InputPin) { return (InputPin->PinType.PinCategory != UEdGraphSchema_Niagara::PinCategoryType) && (InputPin->PinType.PinCategory != UEdGraphSchema_Niagara::PinCategoryEnum); })
482 Объявляет — FPinCollectorArray OutputPins;
483 Вызывает GetCompilationOutputPins(OutputPins)
485 Вызывает check(Outputs.Num() == 0)
488 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
489 Объявляет — TArray<UNiagaraNodeInput*> InputsNodes;
490 Объявляет — UNiagaraGraph::FFindInputNodeOptions Options;
491 Записывает в Options.bSort значение true
492 Записывает в Options.bFilterDuplicates значение true
493 Записывает в Options.bFilterByScriptUsage значение true
494 Записывает в Options.TargetScriptUsage значение Translator->GetTargetUsage() == ENiagaraScriptUsage::SystemSpawnScript ? ENiagaraScriptUsage::EmitterSpawnScript : ENiagaraScriptUsage::EmitterUpdateScript
496 Если (CalledGraph && IsNodeEnabled())
498   Вызывает CalledGraph->FindInputNodes(InputsNodes, Options)
501 Объявляет — TArray<int32> CompileInputs;
503 Если (InputPins.Num() > 1)
505   Вызывает Translator->Error(LOCTEXT("TooManyOutputPinsError", "Too many input pins on node."), this, nullptr)
506   Завершает вызов без значения
509 Объявляет — int32 InputPinCompiled = Translator->CompileInputPin(InputPins[0]);
510 Если (!IsNodeEnabled())
513   Вызывает CompileInputs.Reserve(1)
514   Вызывает CompileInputs.Add(InputPinCompiled)
515   Вызывает Translator->Emitter(this, CompileInputs, Outputs)
516   Завершает вызов без значения
519 Если (InputsNodes.Num() <= 0)
521   Вызывает Translator->Error(LOCTEXT("InputNodesNotFound", "Input nodes on called graph not found"), this, nullptr)
522   Завершает вызов без значения
525 Вызывает CompileInputs.Reserve(InputsNodes.Num())
527 Объявляет — bool bError = false;
528 Перебор — for (UNiagaraNodeInput* EmitterInputNode : InputsNodes)
530   Если (EmitterInputNode->Input.IsEquivalent(FNiagaraVariable(FNiagaraTypeDefinition::GetParameterMapDef(), TEXT("InputMap"))))
532     Вызывает CompileInputs.Add(InputPinCompiled)
534   Иначе
536     Вызывает CompileInputs.Add(INDEX_NONE)
540 Если (!bError)
542   Вызывает Translator->Emitter(this, CompileInputs, Outputs)
```

<a id="sym-385226"></a>

## UNiagaraNodeEmitter::Compile::__anond2a87abc0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 480 · function

```
UNiagaraNodeEmitter::Compile::__anond2a87abc0202(UEdGraphPin* InputPin)
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — []
480 Возвращает (InputPin->PinType.PinCategory != UEdGraphSchema_Niagara::PinCategoryType) && (InputPin->PinType.PinCategory != UEdGraphSchema_Niagara::PinCategoryEnum)
```

<a id="sym-385227"></a>

## UNiagaraNodeEmitter::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.cpp, строка 546 · function

```
void UNiagaraNodeEmitter::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

AST · строки 546–558

```
548 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
550 Если (CalledGraph && IsNodeEnabled())
552   Вызывает CalledGraph->RebuildCachedCompileIds()
553   Объявляет — ENiagaraScriptUsage TargetUsage = InUsage == ENiagaraScriptUsage::SystemSpawnScript ? ENiagaraScriptUsage::EmitterSpawnScript : ENiagaraScriptUsage::EmitterUpdateScript;
554   Объявляет — FNiagaraCompileHash Hash = CalledGraph->GetCompileDataHash(TargetUsage, FGuid(0,0,0,0));
555   Вызывает HashCollector.AddHash(Hash, CalledGraph->GetPathName())
556   Вызывает CalledGraph->GatherExternalDependencyData(TargetUsage, FGuid(0, 0, 0, 0), HashCollector)
```

<a id="sym-385228"></a>

## UNiagaraNodeEmitter::GetOwnerSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 18 · prototype

```
UNiagaraSystem * UNiagaraNodeEmitter::GetOwnerSystem() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385199)

Комментарий исходника

```
Gets the System that owns this emitter node.
```

<a id="sym-385229"></a>

## UNiagaraNodeEmitter::SetOwnerSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 21 · prototype

```
void UNiagaraNodeEmitter::SetOwnerSystem(UNiagaraSystem * InOwnerSystem)
```

[Разбор связанной реализации](symbols-0386.md#sym-385200)

Комментарий исходника

```
Sets the System that owns this emitter node.
```

<a id="sym-385230"></a>

## UNiagaraNodeEmitter::GetEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 24 · prototype

```
FGuid UNiagaraNodeEmitter::GetEmitterHandleId() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385201)

Комментарий исходника

```
Gets the id of the emitter handle which this node represents.
```

<a id="sym-385231"></a>

## UNiagaraNodeEmitter::SetEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 27 · prototype

```
void UNiagaraNodeEmitter::SetEmitterHandleId(FGuid InEmitterHandleId)
```

[Разбор связанной реализации](symbols-0386.md#sym-385202)

Комментарий исходника

```
Sets the id of the emitter handle which this node represents.
```

<a id="sym-385232"></a>

## UNiagaraNodeEmitter::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 30 · prototype

```
void UNiagaraNodeEmitter::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385209)

Комментарий исходника

```
~ EdGraphNode Interface
```

<a id="sym-385233"></a>

## UNiagaraNodeEmitter::CanUserDeleteNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 31 · prototype

```
bool UNiagaraNodeEmitter::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385210)

<a id="sym-385234"></a>

## UNiagaraNodeEmitter::CanDuplicateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 32 · prototype

```
bool UNiagaraNodeEmitter::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385211)

<a id="sym-385235"></a>

## UNiagaraNodeEmitter::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 33 · prototype

```
FLinearColor UNiagaraNodeEmitter::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385213)

<a id="sym-385236"></a>

## UNiagaraNodeEmitter::NodeConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 34 · prototype

```
void UNiagaraNodeEmitter::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385214)

<a id="sym-385237"></a>

## UNiagaraNodeEmitter::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 37 · prototype

```
bool UNiagaraNodeEmitter::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385219)

Комментарий исходника

```
~ UNiagaraNode Interface
```

<a id="sym-385238"></a>

## UNiagaraNodeEmitter::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 40 · prototype

```
void UNiagaraNodeEmitter::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385203)

Комментарий исходника

```
~ UObject Interface
```

<a id="sym-385239"></a>

## UNiagaraNodeEmitter::PostInitProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 41 · prototype

```
void UNiagaraNodeEmitter::PostInitProperties()
```

[Разбор связанной реализации](symbols-0386.md#sym-385198)

<a id="sym-385240"></a>

## UNiagaraNodeEmitter::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 43 · prototype

```
bool UNiagaraNodeEmitter::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385204)

<a id="sym-385241"></a>

## UNiagaraNodeEmitter::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 44 · prototype

```
bool UNiagaraNodeEmitter::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385205)

<a id="sym-385242"></a>

## UNiagaraNodeEmitter::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 45 · prototype

```
bool UNiagaraNodeEmitter::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385206)

<a id="sym-385243"></a>

## UNiagaraNodeEmitter::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 46 · prototype

```
bool UNiagaraNodeEmitter::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385207)

<a id="sym-385244"></a>

## UNiagaraNodeEmitter::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 48 · prototype

```
void UNiagaraNodeEmitter::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385223)

<a id="sym-385245"></a>

## UNiagaraNodeEmitter::SyncEnabledState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 51 · prototype

```
void UNiagaraNodeEmitter::SyncEnabledState()
```

[Разбор связанной реализации](symbols-0386.md#sym-385220)

Комментарий исходника

```
Synchronize with the handle associated with this emitter for enabled/disabled state.
```

<a id="sym-385246"></a>

## UNiagaraNodeEmitter::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 53 · prototype

```
FText UNiagaraNodeEmitter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385212)

<a id="sym-385247"></a>

## UNiagaraNodeEmitter::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 55 · function

```
ENiagaraScriptUsage UNiagaraNodeEmitter::GetUsage() const
```

AST · строки 55–55

```
55 Возвращает ScriptType
```

<a id="sym-385248"></a>

## UNiagaraNodeEmitter::SetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 56 · function

```
void UNiagaraNodeEmitter::SetUsage(ENiagaraScriptUsage InUsage)
```

Выполняет присваивание ScriptType из InUsage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в ScriptType значение InUsage
```

<a id="sym-385249"></a>

## UNiagaraNodeEmitter::GetEmitterID

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 58 · prototype

```
FNiagaraEmitterID UNiagaraNodeEmitter::GetEmitterID() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385215)

<a id="sym-385250"></a>

## UNiagaraNodeEmitter::GetEmitterUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 59 · prototype

```
FString UNiagaraNodeEmitter::GetEmitterUniqueName() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385216)

<a id="sym-385251"></a>

## UNiagaraNodeEmitter::GetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 60 · prototype

```
UNiagaraScriptSource * UNiagaraNodeEmitter::GetScriptSource() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385217)

<a id="sym-385252"></a>

## UNiagaraNodeEmitter::GetCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 61 · prototype

```
UNiagaraGraph * UNiagaraNodeEmitter::GetCalledGraph() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385218)

<a id="sym-385253"></a>

## UNiagaraNodeEmitter::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 63 · prototype

```
void UNiagaraNodeEmitter::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385225)

<a id="sym-385254"></a>

## UNiagaraNodeEmitter::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 64 · prototype

```
void UNiagaraNodeEmitter::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385227)

<a id="sym-385255"></a>

## UNiagaraNodeEmitter::SetCachedVariablesForCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 66 · prototype

```
void UNiagaraNodeEmitter::SetCachedVariablesForCompilation(const FName & InUniqueName,FNiagaraEmitterID InEmitterID,UNiagaraGraph * InGraph,UNiagaraScriptSourceBase * InSource)
```

[Разбор связанной реализации](symbols-0386.md#sym-385221)

<a id="sym-385256"></a>

## UNiagaraNodeEmitter::GenerateCompileHashForClassMembers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 71 · prototype

```
bool UNiagaraNodeEmitter::GenerateCompileHashForClassMembers(const UClass * InClass,FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385208)

<a id="sym-385257"></a>

## UNiagaraNodeEmitter::GetNameFromEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeEmitter.h, строка 75 · prototype

```
FText UNiagaraNodeEmitter::GetNameFromEmitter()
```

[Разбор связанной реализации](symbols-0386.md#sym-385222)

Комментарий исходника

```
Looks up the name of the emitter and converts it to text.
```

<a id="sym-385258"></a>

## SNiagaraGraphNodeKnot::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.cpp, строка 9 · function

```
SNiagaraGraphNodeKnot::SLATE_BEGIN_ARGS(SNiagaraGraphNodeKnot)
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-385259"></a>

## SNiagaraGraphNodeKnot::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.cpp, строка 10 · prototype

```
SNiagaraGraphNodeKnot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-385260"></a>

## SNiagaraGraphNodeKnot::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.cpp, строка 12 · function

```
void SNiagaraGraphNodeKnot::Construct(const FArguments & InArgs,UNiagaraNodeReroute * InKnot)
```

AST · строки 12–16

```
14 Вызывает SGraphNodeKnot::Construct(SGraphNodeKnot::FArguments(), InKnot)
15 Вызывает InKnot->OnVisualsChanged().AddSP(this, &SNiagaraGraphNodeKnot::HandleNiagaraNodeChanged)
```

<a id="sym-385261"></a>

## SNiagaraGraphNodeKnot::HandleNiagaraNodeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.cpp, строка 19 · function

```
void SNiagaraGraphNodeKnot::HandleNiagaraNodeChanged(UNiagaraNode * InNode)
```

Передаёт управление UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает UpdateGraphNode()
```

<a id="sym-385262"></a>

## FNiagaraNodeFactory::~FNiagaraNodeFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.cpp, строка 26 · function

```
FNiagaraNodeFactory::~FNiagaraNodeFactory()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-385263"></a>

## FNiagaraNodeFactory::CreateNodeWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.cpp, строка 30 · function

```
TSharedPtr<SGraphNode> FNiagaraNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

AST · строки 30–38

```
32 Если (UNiagaraNodeReroute* RerouteNode = Cast<UNiagaraNodeReroute>(InNode))
34   Возвращает SNew(SNiagaraGraphNodeKnot, RerouteNode)
37 Возвращает FGraphNodeFactory::CreateNodeWidget(InNode)
```

<a id="sym-385264"></a>

## FNiagaraNodeFactory::~FNiagaraNodeFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.h, строка 9 · prototype

```
FNiagaraNodeFactory::~FNiagaraNodeFactory()
```

[Разбор связанной реализации](symbols-0386.md#sym-385262)

<a id="sym-385265"></a>

## FNiagaraNodeFactory::CreateNodeWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFactory.h, строка 11 · prototype

```
TSharedPtr<class SGraphNode> FNiagaraNodeFactory::CreateNodeWidget(class UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0386.md#sym-385263)

Комментарий исходника

```
Create a widget for the supplied node
```

<a id="sym-385266"></a>

## UNiagaraNodeFunctionCall::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 45 · function

```
void UNiagaraNodeFunctionCall::PostLoad()
```

AST · строки 45–186

```
47 Вызывает Super::PostLoad()
49 Если (FunctionScript)
51   Объявляет — const int32 NiagaraCustomVersion = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
52   Вызывает FunctionScript->ConditionalPostLoad()
53   Если (NiagaraCustomVersion < FNiagaraCustomVersion::ModuleVersioning)
55     Записывает в SelectedScriptVersion значение FGuid()
56     Записывает в InvalidScriptVersionReference значение FGuid()
57     Записывает в PreviousScriptVersion значение FGuid()
59   Вызывает FixupFunctionScriptVersion()
63   Объявляет — UNiagaraScriptSource* Source = GetFunctionScriptSource();
64   Если (Source)
66     Вызывает Source->ConditionalPostLoad()
67     Если (UNiagaraGraph* Graph = Source->NodeGraph)
69       Вызывает Graph->ConditionalPostLoad()
72       Если (NiagaraCustomVersion < FNiagaraCustomVersion::EnabledAutogeneratedDefaultValuesForFunctionCallNodes)
74         Объявляет — FPinCollectorArray InputPins;
75         Вызывает GetInputPins(InputPins)
77         Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
78         Объявляет — UNiagaraGraph::FFindInputNodeOptions Options;
79         Записывает в Options.bSort значение true
80         Записывает в Options.bFilterDuplicates значение true
81         Вызывает Graph->FindInputNodes(InputNodes, Options)
83         Перебор — for (UEdGraphPin* InputPin : InputPins)
85           Объявляет — auto FindInputNodeByName = [&](UNiagaraNodeInput* InputNode) { return InputNode->Input.GetName().ToString() == InputPin->PinName.ToString(); };
86           Объявляет — UNiagaraNodeInput** MatchingInputNodePtr = InputNodes.FindByPredicate(FindInputNodeByName);
87           Если (MatchingInputNodePtr != nullptr)
89             Объявляет — UNiagaraNodeInput* MatchingInputNode = *MatchingInputNodePtr;
90             Вызывает SetPinAutoGeneratedDefaultValue(*InputPin, *MatchingInputNode)
93             Если (InputPin->DefaultValue.IsEmpty())
95               Записывает в InputPin->DefaultValue значение InputPin->AutogeneratedDefaultValue
103   Если (NiagaraCustomVersion < FNiagaraCustomVersion::StaticSwitchFunctionPinsUsePersistentGuids)
105     Вызывает UpdateStaticSwitchPinsWithPersistentGuids()
108   Если (NiagaraCustomVersion < FNiagaraCustomVersion::RepopulateFunctionCallNodePinNameBindings)
110     Вызывает FNiagaraStackGraphUtilities::PopulateFunctionCallNameBindings(*this)
113 Иначе
117   Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
118   Если (NiagaraVer < FNiagaraCustomVersion::DynamicPinNodeFixup && AllowDynamicPins())
120     Объявляет — bool bFoundInputAdd = false;
121     Объявляет — bool bFoundOutputAdd = false;
122     Перебор — for (const UEdGraphPin* Pin : Pins)
124       Если (IsAddPin(Pin))
126         Если (Pin->Direction == EGPD_Input)
128           Записывает в bFoundInputAdd значение true
130         Иначе
132           Записывает в bFoundOutputAdd значение true
137     Если (!bFoundInputAdd)
139       Вызывает CreateAddPin(EGPD_Input)
142     Если (!bFoundOutputAdd)
144       Вызывает CreateAddPin(EGPD_Output)
151 Если (Signature.IsValid() && Signature.bMemberFunction)
153   Если ((Signature.Inputs.Num() > 0) && Signature.Inputs[0].GetType().IsDataInterface())
155     Объявляет — UNiagaraDataInterface* CDO = CastChecked<UNiagaraDataInterface>(Signature.Inputs[0].GetType().GetClass()->GetDefaultObject());
156     Объявляет — FNiagaraFunctionSignature CopyForComparison = Signature;
157     Если (CDO->UpgradeFunctionCall(Signature))
159       Вызывает FunctionDisplayName.Empty()
160       Если (Signature != CopyForComparison)
162         Вызывает ReallocatePins()
168 Вызывает UpdatePinTooltips()
171 Вызывает CleanupPropagatedSwitchValues()
173 Если (FunctionDisplayName.IsEmpty())
175   Вызывает ComputeNodeName()
178 Если (MessageKeyToMessageMap_DEPRECATED.IsEmpty() == false)
180   Перебор — for (auto KeyMessagePair : MessageKeyToMessageMap_DEPRECATED)
182     Вызывает MessageStore.AddMessage(KeyMessagePair.Key, KeyMessagePair.Value)
184   Вызывает MessageKeyToMessageMap_DEPRECATED.Empty()
```

<a id="sym-385267"></a>

## UNiagaraNodeFunctionCall::PostLoad::__anon2ce47a840102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 85 · function

```
UNiagaraNodeFunctionCall::PostLoad::__anon2ce47a840102(UNiagaraNodeInput* InputNode)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&]
85 Возвращает InputNode->Input.GetName().ToString() == InputPin->PinName.ToString()
```

<a id="sym-385268"></a>

## UNiagaraNodeFunctionCall::UpgradeDIFunctionCalls

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 188 · function

```
void UNiagaraNodeFunctionCall::UpgradeDIFunctionCalls()
```

AST · строки 188–219

```
191 Ветка препроцессора — #if 0
192   Объявляет — UClass* InterfaceClass = nullptr;
193   Объявляет — UNiagaraDataInterface* InterfaceCDO = nullptr;
194   Если (Signature.IsValid() && FunctionScript == nullptr)
196     Если (Signature.Inputs.Num() > 0)
198       Если (Signature.Inputs[0].GetType().IsDataInterface())
200         Записывает в InterfaceClass значение Signature.Inputs[0].GetType().GetClass()
201         Записывает в InterfaceCDO значение Cast<UNiagaraDataInterface>(InterfaceClass->GetDefaultObject())
206   Объявляет — FString UpgradeNote;
207   Если (!UpgradeNote.IsEmpty())
209     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Upgradeing Niagara Data Interface fuction call node. This may cause unnessessary recompiles. Please resave these assets if this occurs. Or use fx.UpgradeAllNiagaraAssets.")
210     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Node: %ls", *GetFullName())
211     Если (InterfaceCDO)
213       Вызывает UE_LOGF(LogNiagaraEditor, Log, "Interface: %ls", *InterfaceCDO->GetFullName())
215     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Function: %ls", *Signature.GetName())
216     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Upgrade Note: %ls",* UpgradeNote)
```

<a id="sym-385269"></a>

## UNiagaraNodeFunctionCall::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 221 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeFunctionCall::CreateVisualWidget()
```

AST · строки 221–235

```
223 Если (!FunctionScript && FunctionSpecifiers.Num() == 0)
225   Записывает в FunctionSpecifiers значение Signature.FunctionSpecifiers
227 Если (FunctionSpecifiers.Num() == 0)
229   Возвращает Super::CreateVisualWidget()
231 Иначе
233   Возвращает SNew(SNiagaraGraphNodeFunctionCallWithSpecifiers, this)
```

<a id="sym-385270"></a>

## UNiagaraNodeFunctionCall::AddOrphanedStaticSwitchPinForDataRetention

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 237 · function

```
void UNiagaraNodeFunctionCall::AddOrphanedStaticSwitchPinForDataRetention(FNiagaraVariableBase StaticSwitchVariable,const FString & StaticSwitchPinDefault)
```

AST · строки 237–242

```
239 Объявляет — UEdGraphPin* NewPin = AddStaticSwitchInputPin(StaticSwitchVariable);
240 Записывает в NewPin->DefaultValue значение StaticSwitchPinDefault
241 Записывает в NewPin->bOrphanedPin значение true
```

<a id="sym-385271"></a>

## UNiagaraNodeFunctionCall::RemoveAllDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 244 · function

```
void UNiagaraNodeFunctionCall::RemoveAllDynamicPins()
```

AST · строки 244–270

```
246 Объявляет — FScopedTransaction RemovePinTransaction(LOCTEXT("RemoveAllDynamicPinsTransaction", "Remove all dynamic pins"));
247 Если (AllowDynamicPins())
249   Объявляет — FPinCollectorArray PinArray;
250   Вызывает GetInputPins(PinArray)
252   Перебор — for(UEdGraphPin* Pin : PinArray)
254     Если (CanModifyPin(Pin) && IsBaseSignatureOfDataInterfaceFunction(Pin) == false)
256       Вызывает RemoveDynamicPin(Pin)
260   Вызывает GetOutputPins(PinArray)
262   Перебор — for(UEdGraphPin* Pin : PinArray)
264     Если (CanModifyPin(Pin) && IsBaseSignatureOfDataInterfaceFunction(Pin) == false)
266       Вызывает RemoveDynamicPin(Pin)
```

<a id="sym-385272"></a>

## UNiagaraNodeFunctionCall::GetDIClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 272 · function

```
UClass * UNiagaraNodeFunctionCall::GetDIClass() const
```

AST · строки 272–285

```
274 Если (Signature.IsValid())
276   Если (Signature.Inputs.Num() > 0)
278     Если (Signature.Inputs[0].GetType().IsDataInterface() && GetValidateDataInterfaces())
280       Возвращает Signature.Inputs[0].GetType().GetClass()
284 Возвращает nullptr
```

<a id="sym-385273"></a>

## UNiagaraNodeFunctionCall::SetFunctionSpecifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 287 · function

```
void UNiagaraNodeFunctionCall::SetFunctionSpecifier(FName Key,FName Value)
```

AST · строки 287–292

```
289 Вызывает Modify()
290 Записывает в FunctionSpecifiers.FindOrAdd(Key) значение Value
291 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385274"></a>

## UNiagaraNodeFunctionCall::AddStaticSwitchInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 294 · function

```
UEdGraphPin * UNiagaraNodeFunctionCall::AddStaticSwitchInputPin(FNiagaraVariable Input)
```

AST · строки 294–334

```
296 Объявляет — UNiagaraGraph* Graph = GetCalledGraph();
297 Объявляет — const UEdGraphSchema_Niagara* Schema = Graph->GetNiagaraSchema();
299 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Input.GetType()), Input.GetName());
300 Записывает в NewPin->bNotConnectable значение true
301 Записывает в NewPin->bDefaultValueIsIgnored значение FindPropagatedVariable(Input) != nullptr
302 Вызывает NewPin->SetSavePinIfOrphaned(true)
304 Объявляет — FGuid PinPersistentGuid;
305 Объявляет — TOptional<int32> SwitchDefaultValue = Graph->GetStaticSwitchDefaultValue(Input);
306 Объявляет — TOptional<FGuid> ScriptVariableGuid = Graph->GetScriptVariableGuid(Input);
307 Если (SwitchDefaultValue.IsSet() && ScriptVariableGuid.IsSet())
309   Вызывает checkf(Input.GetType().GetSize() == sizeof(FNiagaraInt32), TEXT("Incorrectly sized Input variable for UNiagaraNodeFunctionCall::AddStaticSwitchInputPin().  Size: %d (should be %zu). Type: %s. Name: %s. Node: %s. ScriptVariableGuid: %s"), Input.GetType().GetSize(), sizeof(FNiagaraInt32), *Input.GetType().GetName(), *Input.GetName().ToString(), *GetFullName(), *ScriptVariableGuid->ToString())
315   Вызывает Input.AllocateData()
316   Вызывает Input.SetValue<FNiagaraInt32>( {*SwitchDefaultValue} )
317   Записывает в PinPersistentGuid значение *ScriptVariableGuid
319 Иначе
321   Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(Input)
322   Записывает в PinPersistentGuid значение FGuid()
324 Записывает в NewPin->PersistentGuid значение PinPersistentGuid
326 Объявляет — FString PinDefaultValue;
327 Если (Schema->TryGetPinDefaultValueFromNiagaraVariable(Input, PinDefaultValue))
329   Записывает в NewPin->AutogeneratedDefaultValue значение PinDefaultValue
330   Записывает в NewPin->DefaultValue значение PinDefaultValue
333 Возвращает NewPin
```

<a id="sym-385275"></a>

## UNiagaraNodeFunctionCall::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 336 · function

```
bool UNiagaraNodeFunctionCall::CanModifyPin(const UEdGraphPin * Pin) const
```

AST · строки 336–352

```
338 Если (IsAddPin(Pin))
340   Возвращает false
343 Если (Signature.IsValid() && (Signature.VariadicInput() || Signature.VariadicOutput()))
345   Если (IsBaseSignatureOfDataInterfaceFunction(Pin) == false)
347     Возвращает true
351 Возвращает false
```

<a id="sym-385276"></a>

## UNiagaraNodeFunctionCall::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 354 · function

```
void UNiagaraNodeFunctionCall::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 354–364

```
356 Если (PropertyChangedEvent.Property != nullptr)
358   Вызывает ReallocatePins()
360 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
362 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385277"></a>

## UNiagaraNodeFunctionCall::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 366 · function

```
void UNiagaraNodeFunctionCall::AllocateDefaultPins()
```

AST · строки 366–521

```
368 Если (FunctionScriptAssetObjectPath != NAME_None && FunctionScript == nullptr)
370   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
371   Объявляет — FAssetData ScriptAssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(FunctionScriptAssetObjectPath.ToString()));
372   Если (ScriptAssetData.IsValid())
374     Записывает в FunctionScript значение Cast<UNiagaraScript>(ScriptAssetData.GetAsset())
375     Если (FunctionScript && FunctionScript->IsVersioningEnabled())
377       Записывает в SelectedScriptVersion значение FunctionScript->GetExposedVersion().VersionGuid
382 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
383 Если (HasValidScriptAndGraph())
385   Объявляет — UNiagaraGraph* Graph = GetCalledGraph();
388   Объявляет — TArray<FNiagaraVariable> Inputs;
389   Объявляет — TArray<FNiagaraVariable> Outputs;
390   Вызывает Graph->GetParameters(Inputs, Outputs)
392   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
393   Объявляет — UNiagaraGraph::FFindInputNodeOptions Options;
394   Записывает в Options.bSort значение true
395   Записывает в Options.bFilterDuplicates значение true
396   Вызывает Graph->FindInputNodes(InputNodes, Options)
398   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::NoPins
399   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
401     Если (InputNode->IsExposed())
403       Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(InputNode->Input.GetType()), InputNode->Input.GetName());
408       Записывает в NewPin->bDefaultValueIsIgnored значение !(InputNode->IsRequired() && InputNode->Input.GetType().GetClass() == nullptr)
410       Вызывает SetPinAutoGeneratedDefaultValue(*NewPin, *InputNode)
411       Записывает в NewPin->DefaultValue значение NewPin->AutogeneratedDefaultValue
423       Если (InputNode->IsHidden())
425         Записывает в NewPin->bAdvancedView значение true
426         Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
428       Иначе
430         Записывает в NewPin->bAdvancedView значение false
435   Объявляет — TArray<FNiagaraVariable> SwitchNodeInputs = Graph->FindStaticSwitchInputs();
436   Перебор — for (FNiagaraVariable& Input : SwitchNodeInputs)
438     Если (Input.IsValid())
440       Вызывает AddStaticSwitchInputPin(Input)
442     Иначе
444       Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Static switch input %ls on function call node %ls is invalid", *Input.GetName().ToString(), *GetPathName())
448   Перебор — for (FNiagaraVariable& Output : Outputs)
450     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Output.GetType()), Output.GetName());
451     Записывает в NewPin->bDefaultValueIsIgnored значение true
455   Записывает в CachedChangeId значение Graph->GetChangeID()
457 Иначе
459   Если (Signature.bRequiresExecPin)
461     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), TEXT(""));
462     Записывает в NewPin->bDefaultValueIsIgnored значение true
465   Перебор — for (FNiagaraVariable& Input : Signature.Inputs)
467     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Input.GetType()), Input.GetName());
468     Записывает в NewPin->bDefaultValueIsIgnored значение false
469     Записывает в NewPin->PinToolTip значение Signature.InputDescriptions.Contains(Input) ? Signature.InputDescriptions[Input].ToString() : FString()
470     Объявляет — FString PinDefaultValue;
471     Если (Schema->TryGetPinDefaultValueFromNiagaraVariable(Input, PinDefaultValue))
473       Записывает в NewPin->AutogeneratedDefaultValue значение PinDefaultValue
474       Записывает в NewPin->DefaultValue значение PinDefaultValue
478   Если (Signature.bRequiresExecPin)
480     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), TEXT(""));
481     Записывает в NewPin->bDefaultValueIsIgnored значение true
484   Перебор — for (FNiagaraVariableBase& Output : Signature.Outputs)
486     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Output.GetType()), Output.GetName());
487     Записывает в NewPin->bDefaultValueIsIgnored значение true
488     Записывает в NewPin->PinToolTip значение Signature.OutputDescriptions.Contains(Output) ? Signature.OutputDescriptions[Output].ToString() : FString()
491   Если (AllowDynamicPins())
493     Если (Signature.IsValid() && (Signature.VariadicInput() || Signature.VariadicOutput()))
495       Если (Signature.VariadicInput())
497         Вызывает CreateAddPin(EGPD_Input)
499       Если (Signature.VariadicOutput())
501         Вызывает CreateAddPin(EGPD_Output)
504     Иначе
506       Вызывает CreateAddPin(EGPD_Input)
507       Вызывает CreateAddPin(EGPD_Output)
512   Записывает в CachedChangeId значение FGuid()
515 Если (FunctionDisplayName.IsEmpty())
517   Вызывает ComputeNodeName()
520 Вызывает UpdateNodeErrorMessage()
```

<a id="sym-385278"></a>

## UNiagaraNodeFunctionCall::IsDeprecated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 524 · function

```
bool UNiagaraNodeFunctionCall::IsDeprecated() const
```

AST · строки 524–532

```
526 Объявляет — FVersionedNiagaraScriptData* ScriptData = GetScriptData();
527 Если (ScriptData)
529   Возвращает ScriptData->bDeprecated
531 Возвращает false
```

<a id="sym-385279"></a>

## UNiagaraNodeFunctionCall::UpdateInputNameBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 534 · function

```
void UNiagaraNodeFunctionCall::UpdateInputNameBinding(const FGuid & BoundVariableGuid,const FName & BoundName)
```

AST · строки 534–541

```
536 Если (!BoundVariableGuid.IsValid() || BoundName.IsNone())
538   Завершает вызов без значения
540 Вызывает BoundPinNames.Add(BoundVariableGuid, BoundName)
```

<a id="sym-385280"></a>

## UNiagaraNodeFunctionCall::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 543 · function

```
FText UNiagaraNodeFunctionCall::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 543–554

```
545 Объявляет — FString DetectedName = FunctionScript ? FunctionScript->GetName() : Signature.GetNameString();
546 Если (DetectedName.IsEmpty())
548   Возвращает FText::FromString(TEXT("Missing ( Was\"") + FunctionDisplayName + TEXT("\")"))
550 Иначе
552   Возвращает FText::FromString(FName::NameToDisplayString(FunctionDisplayName, false))
```

<a id="sym-385281"></a>

## UNiagaraNodeFunctionCall::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 556 · function

```
FText UNiagaraNodeFunctionCall::GetTooltipText() const
```

AST · строки 556–570

```
558 Если (FunctionScript != nullptr)
560   Возвращает FunctionScript->GetDescription(SelectedScriptVersion)
562 Иначе
562   Если (Signature.IsValid())
564     Возвращает Signature.Description
566   Иначе
568     Возвращает LOCTEXT("NiagaraFuncCallUnknownSignatureTooltip", "Unknown function call")
```

<a id="sym-385282"></a>

## UNiagaraNodeFunctionCall::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 572 · function

```
FLinearColor UNiagaraNodeFunctionCall::GetNodeTitleColor() const
```

AST · строки 572–575

```
574 Возвращает UEdGraphSchema_Niagara::NodeTitleColor_FunctionCall
```

<a id="sym-385283"></a>

## UNiagaraNodeFunctionCall::CanAddToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 577 · function

```
bool UNiagaraNodeFunctionCall::CanAddToGraph(UNiagaraGraph * TargetGraph,FString & OutErrorMsg) const
```

AST · строки 577–626

```
579 Если (Super::CanAddToGraph(TargetGraph, OutErrorMsg) == false)
581   Возвращает false
583 Объявляет — UPackage* TargetPackage = TargetGraph->GetOutermost();
585 Объявляет — TArray<const UNiagaraGraph*> FunctionGraphs;
586 Объявляет — UNiagaraScript* SpawningFunctionScript = FunctionScript;
589 Если (FunctionScriptAssetObjectPath != NAME_None && FunctionScript == nullptr)
591   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
592   Объявляет — FAssetData ScriptAssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(FunctionScriptAssetObjectPath.ToString()));
593   Если (ScriptAssetData.IsValid())
595     Записывает в SpawningFunctionScript значение Cast<UNiagaraScript>(ScriptAssetData.GetAsset())
600 Если (SpawningFunctionScript && SpawningFunctionScript->GetSource(SelectedScriptVersion))
602   Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(SpawningFunctionScript->GetSource(SelectedScriptVersion));
603   Если (Source)
605     Объявляет — UNiagaraGraph* FunctionGraph = Source->NodeGraph;
606     Если (FunctionGraph)
608       Вызывает FunctionGraph->GetAllReferencedGraphs(FunctionGraphs)
615 Перебор — for (const UNiagaraGraph* Graph : FunctionGraphs)
617   Объявляет — UPackage* FunctionPackage = Graph->GetOutermost();
618   Если (FunctionPackage != nullptr && TargetPackage != nullptr && FunctionPackage == TargetPackage)
620     Записывает в OutErrorMsg значение LOCTEXT("NiagaraFuncCallCannotAddToGraph", "Cannot add to graph because the Function Call used by this node would lead to a cycle.").ToString()
621     Возвращает false
625 Возвращает true
```

<a id="sym-385284"></a>

## UNiagaraNodeFunctionCall::GetCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 628 · function

```
UNiagaraGraph * UNiagaraNodeFunctionCall::GetCalledGraph() const
```

AST · строки 628–640

```
630 Если (FunctionScript)
632   Если (UNiagaraScriptSource* Source = GetFunctionScriptSource())
634     Объявляет — UNiagaraGraph* FunctionGraph = Source->NodeGraph;
635     Возвращает FunctionGraph
639 Возвращает nullptr
```

<a id="sym-385285"></a>

## UNiagaraNodeFunctionCall::GetCalledUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 643 · function

```
ENiagaraScriptUsage UNiagaraNodeFunctionCall::GetCalledUsage() const
```

AST · строки 643–650

```
645 Если (FunctionScript)
647   Возвращает FunctionScript->GetUsage()
649 Возвращает ENiagaraScriptUsage::Function
```

<a id="sym-385286"></a>

## UNiagaraNodeFunctionCall::GetFunctionScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 652 · function

```
UNiagaraScriptSource * UNiagaraNodeFunctionCall::GetFunctionScriptSource() const
```

AST · строки 652–660

```
654 Если (FunctionScript == nullptr)
656   Возвращает nullptr
658 Объявляет — UNiagaraScriptSourceBase* SourceBase = FunctionScript->GetSource(SelectedScriptVersion);
659 Возвращает SourceBase ? CastChecked<UNiagaraScriptSource>(SourceBase) : nullptr
```

<a id="sym-385287"></a>

## UNiagaraNodeFunctionCall::GetScriptData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 662 · function

```
FVersionedNiagaraScriptData * UNiagaraNodeFunctionCall::GetScriptData() const
```

AST · строки 662–665

```
664 Возвращает FunctionScript ? FunctionScript->GetScriptData(SelectedScriptVersion) : nullptr
```

<a id="sym-385288"></a>

## GetFormattedDeprecationMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 667 · function

```
FText GetFormattedDeprecationMessage(const FVersionedNiagaraScriptData * ScriptData,const FString & FunctionDisplayName)
```

AST · строки 667–698

```
669 Объявляет — FFormatNamedArguments Args;
670 Вызывает Args.Add(TEXT("NodeName"), FText::FromString(FunctionDisplayName))
672 Если (ScriptData->DeprecationRecommendation != nullptr)
674   Вызывает Args.Add(TEXT("Recommendation"), FText::FromString(ScriptData->DeprecationRecommendation.GetPathName()))
677 Если (ScriptData->DeprecationMessage.IsEmptyOrWhitespace() == false)
679   Вызывает Args.Add(TEXT("Message"), ScriptData->DeprecationMessage)
682 Объявляет — FText FormatString = LOCTEXT("DeprecationErrorFmtUnknown", "Function call \"{NodeName}\" is deprecated. No recommendation was provided.");
684 Если (ScriptData->DeprecationRecommendation != nullptr && ScriptData->DeprecationMessage.IsEmptyOrWhitespace() == false)
686   Записывает в FormatString значение LOCTEXT("DeprecationErrorFmtMessageAndRecommendation", "Function call \"{NodeName}\" is deprecated. Reason:\n{Message}.\nPlease use {Recommendation} instead.")
688 Иначе
688   Если (ScriptData->DeprecationRecommendation != nullptr)
690     Записывает в FormatString значение LOCTEXT("DeprecationErrorFmtRecommendation", "Function call \"{NodeName}\" is deprecated. Please use {Recommendation} instead.")
692   Иначе
692     Если (ScriptData->DeprecationMessage.IsEmptyOrWhitespace() == false)
694       Записывает в FormatString значение LOCTEXT("DeprecationErrorFmtMessage", "Function call \"{NodeName}\" is deprecated. Reason:\n{Message} ")
697 Возвращает FText::Format(FormatString, Args)
```

<a id="sym-385289"></a>

## UNiagaraNodeFunctionCall::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 700 · function

```
void UNiagaraNodeFunctionCall::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 700–871

```
703 Объявляет — UNiagaraNodeFunctionCall* MutableThis = const_cast<UNiagaraNodeFunctionCall*>(this);
705 Объявляет — TArray<int32> Inputs;
707 Объявляет — bool bError = false;
709 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
710 Объявляет — FVersionedNiagaraScriptData* ScriptData = GetScriptData();
711 Если (ScriptData && HasValidScriptAndGraph())
713   Если (InvalidScriptVersionReference.IsValid())
715     Объявляет — FText WarningMessage = FText::Format(LOCTEXT("InvalidScriptVersionReferenceMessage", "Function call \"{0}\" references an invalid script version ({1}). Compiling with the exposed version as fallback, but please check the node and set a valid version."), FText::FromString(FunctionDisplayName), FText::FromString(InvalidScriptVersionReference.ToString()));
716     Вызывает Translator->Warning(WarningMessage, this, nullptr)
718   Если (ScriptData->bDeprecated && IsNodeEnabled())
720     Объявляет — FText DeprecationMessage = GetFormattedDeprecationMessage(ScriptData, FunctionDisplayName);
722     Вызывает Translator->Warning(DeprecationMessage, this, nullptr)
725   Объявляет — FPinCollectorArray CallerInputPins;
726   Вызывает GetInputPins(CallerInputPins)
728   Объявляет — UNiagaraScriptSource* Source = GetFunctionScriptSource();
729   Объявляет — UNiagaraGraph* FunctionGraph = Source->NodeGraph;
731   Объявляет — TArray<UNiagaraNodeInput*> FunctionInputNodes;
732   Объявляет — UNiagaraGraph::FFindInputNodeOptions Options;
733   Записывает в Options.bSort значение true
734   Записывает в Options.bFilterDuplicates значение true
735   Вызывает FunctionGraph->FindInputNodes(FunctionInputNodes, Options)
740   Объявляет — TSet<FName> HiddenPinNames;
741   Перебор — for (UEdGraphPin* Pin : FNiagaraStackGraphUtilities::GetUnusedFunctionInputPins(*this, FCompileConstantResolver(Translator, DebugState)))
743     Вызывает HiddenPinNames.Add(Pin->PinName)
745   Вызывает Translator->EnterFunctionCallNode(HiddenPinNames)
747   Перебор — for (UNiagaraNodeInput* FunctionInputNode : FunctionInputNodes)
750     Объявляет — UEdGraphPin** PinPtr = CallerInputPins.FindByPredicate([&](UEdGraphPin* InPin) { return Schema->PinToNiagaraVariable(InPin).IsEquivalent(FunctionInputNode->Input); });
751     Если (!PinPtr)
753       Если (FunctionInputNode->IsExposed())
756         Вызывает Translator->Error(LOCTEXT("StaleFunctionCallError", "Function call is stale and needs to be refreshed."), this, nullptr)
757         Записывает в bError значение true
759       Иначе
759         Если (FunctionInputNode->ExposureOptions.bRequired == true)
762           Вызывает Inputs.Add(Translator->GetConstant(FunctionInputNode->Input))
763           Переходит к следующей итерации — continue;
767       Вызывает Inputs.Add(INDEX_NONE)
768       Переходит к следующей итерации — continue;
771     Объявляет — UEdGraphPin* CallerPin = *PinPtr;
772     Объявляет — UEdGraphPin* CallerLinkedTo = CallerPin->LinkedTo.Num() > 0 ? UNiagaraNode::TraceOutputPin(CallerPin->LinkedTo[0]) : nullptr;
773     Объявляет — FNiagaraVariable PinVar = Schema->PinToNiagaraVariable(CallerPin);
774     Если (!CallerLinkedTo)
779       Объявляет — FNiagaraVariable AutoBoundVar;
780       Объявляет — ENiagaraInputNodeUsage AutBoundUsage = ENiagaraInputNodeUsage::Undefined;
781       Если (FindAutoBoundInput(FunctionInputNode, CallerPin, AutoBoundVar, AutBoundUsage))
783         Объявляет — UNiagaraGraph* CallerGraph = MutableThis->GetNiagaraGraph();
785         Объявляет — UNiagaraNodeInput* NewNode = NewObject<UNiagaraNodeInput>(CallerGraph);
786         Записывает в NewNode->Input значение PinVar
787         Записывает в NewNode->Usage значение AutBoundUsage
788         Вызывает NewNode->AllocateDefaultPins()
789         Записывает в CallerLinkedTo значение NewNode->GetOutputPin(0)
790         Вызывает CallerPin->BreakAllPinLinks()
791         Вызывает CallerPin->MakeLinkTo(CallerLinkedTo)
796     Если (CallerLinkedTo)
799       Вызывает Inputs.Add(Translator->CompileInputPin(CallerPin))
800       Переходит к следующей итерации — continue;
802     Иначе
804       Если (FunctionInputNode->IsRequired())
806         Если (CallerPin->bDefaultValueIsIgnored)
809           Вызывает Translator->Error(FText::Format(LOCTEXT("RequiredInputUnboundErrorFmt", "Required input {0} was not bound and could not be automatically bound."), CallerPin->GetDisplayName()), this, CallerPin)
811           Записывает в bError значение true
813           Вызывает Inputs.Add(INDEX_NONE)
815         Иначе
818           Вызывает Inputs.Add(Translator->CompileInputPin(CallerPin))
821       Иначе
824         Вызывает Inputs.Add(INDEX_NONE)
829   Объявляет — FCompileConstantResolver ConstantResolver(Translator, DebugState);
830   Вызывает FNiagaraEditorUtilities::SetStaticSwitchConstants(GetCalledGraph(), CallerInputPins, ConstantResolver)
831   Вызывает Translator->ExitFunctionCallNode()
833 Иначе
833   Если (MutableThis->Signature.IsValid())
835     Объявляет — UClass* DIClass = GetDIClass();
836     Если (DIClass)
838       Если (UNiagaraDataInterface* DataInterfaceCDO = Cast<UNiagaraDataInterface>(DIClass->GetDefaultObject()))
840         Объявляет — TArray<FText> ValidationErrors;
841         Вызывает DataInterfaceCDO->ValidateFunction(Signature, ValidationErrors)
843         Записывает в bError значение ValidationErrors.Num() > 0
845         Перебор — for (FText& ValidationError : ValidationErrors)
847           Вызывает Translator->Error(ValidationError, this, nullptr)
850         Если (bError)
852           Завершает вызов без значения
856     Вызывает Translator->EnterFunctionCallNode(TSet<FName>())
857     Записывает в MutableThis->Signature.FunctionSpecifiers значение FunctionSpecifiers
858     Записывает в bError значение CompileInputPins(Translator, Inputs)
859     Вызывает Translator->ExitFunctionCallNode()
861   Иначе
863     Вызывает Translator->Error(FText::Format(LOCTEXT("UnknownFunction", "Unknown Function Call! Missing Script or Data Interface Signature. Stack Name: {0}"), FText::FromString(GetFunctionName())), this, nullptr)
864     Записывает в bError значение true
867 Если (!bError)
869   Вызывает Translator->FunctionCall(this, Inputs, Outputs)
```

<a id="sym-385290"></a>

## UNiagaraNodeFunctionCall::Compile::__anon2ce47a840202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 750 · function

```
UNiagaraNodeFunctionCall::Compile::__anon2ce47a840202(UEdGraphPin* InPin)
```

Лямбда AST · строки 750–750

```
750 Захват лямбды — [&]
750 Возвращает Schema->PinToNiagaraVariable(InPin).IsEquivalent(FunctionInputNode->Input)
```

<a id="sym-385291"></a>

## UNiagaraNodeFunctionCall::GetReferencedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 873 · function

```
UObject * UNiagaraNodeFunctionCall::GetReferencedAsset() const
```

AST · строки 873–883

```
875 Если (FunctionScript && FunctionScript->GetOutermost() != GetOutermost())
877   Возвращает FunctionScript
879 Иначе
881   Возвращает nullptr
```

<a id="sym-385292"></a>

## UNiagaraNodeFunctionCall::OpenReferencedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 885 · function

```
void UNiagaraNodeFunctionCall::OpenReferencedAsset() const
```

AST · строки 885–922

```
887 Если (FunctionScript && FunctionScript->GetOutermost() != GetOutermost())
889   Если (FunctionScript->IsVersioningEnabled())
891     Записывает в FunctionScript->VersionToOpenInEditor значение SelectedScriptVersion
893   Ветка препроцессора — #if WITH_EDITOR
894     Если ( GEditor )
896       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(FunctionScript)
900 Иначе
900   Если (GUnrealEd && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed())
902     Если (!Signature.SourceFile.IsEmpty() && FPaths::FileExists(Signature.SourceFile))
904       Вызывает FSourceCodeNavigation::OpenSourceFile(Signature.SourceFile, Signature.SourceLine)
906     Иначе
906       Если (Signature.Inputs.Num() > 0)
910         Объявляет — UClass* Class = Signature.Inputs[0].GetType().GetClass();
911         Если (Class && Class->IsChildOf(UNiagaraDataInterface::StaticClass()))
913           Объявляет — FString ClassSourcePath;
914           Если (FSourceCodeNavigation::FindClassSourcePath(Class, ClassSourcePath))
916             Объявляет — const FString AbsoluteSourcePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ClassSourcePath);
917             Вызывает FSourceCodeNavigation::OpenSourceFile(AbsoluteSourcePath)
```

<a id="sym-385293"></a>

## UNiagaraNodeFunctionCall::UpdateNodeErrorMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 924 · function

```
void UNiagaraNodeFunctionCall::UpdateNodeErrorMessage()
```

AST · строки 924–984

```
926 Объявляет — FVersionedNiagaraScriptData* ScriptData = GetScriptData();
927 Если (ScriptData)
929   Если (ScriptData->bDeprecated)
931     Записывает в UEdGraphNode::bHasCompilerMessage значение true
932     Записывает в ErrorType значение EMessageSeverity::Warning
934     Записывает в UEdGraphNode::ErrorMsg значение GetFormattedDeprecationMessage(ScriptData, FunctionDisplayName).ToString()
936   Иначе
936     Если (ScriptData->bExperimental)
938       Записывает в UEdGraphNode::bHasCompilerMessage значение true
939       Записывает в UEdGraphNode::ErrorType значение EMessageSeverity::Info
941       Если (ScriptData->ExperimentalMessage.IsEmptyOrWhitespace())
943         Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("FunctionExperimental", "This function is marked as experimental, use with care!")
945       Иначе
947         Объявляет — FFormatNamedArguments Args;
948         Вызывает Args.Add(TEXT("Message"), ScriptData->ExperimentalMessage)
949         Записывает в UEdGraphNode::NodeUpgradeMessage значение FText::Format(LOCTEXT("FunctionExperimentalReason", "This function is marked as experimental, reason:\n{Message}."), Args)
952     Иначе
954       Записывает в UEdGraphNode::bHasCompilerMessage значение false
955       Записывает в UEdGraphNode::ErrorMsg значение FString()
958 Иначе
958   Если (Signature.IsValid())
960     Если (Signature.bSoftDeprecatedFunction)
962       Записывает в UEdGraphNode::bHasCompilerMessage значение true
963       Записывает в UEdGraphNode::ErrorType значение EMessageSeverity::Info
965       Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("FunctionDeprecatedSoftly", "There is a newer version of this function, consider switching over to it.")
967     Иначе
967       Если (Signature.bExperimental)
969         Записывает в UEdGraphNode::bHasCompilerMessage значение true
970         Записывает в UEdGraphNode::ErrorType значение EMessageSeverity::Info
972         Если (Signature.ExperimentalMessage.IsEmptyOrWhitespace())
974           Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("FunctionExperimental", "This function is marked as experimental, use with care!")
976         Иначе
978           Объявляет — FFormatNamedArguments Args;
979           Вызывает Args.Add(TEXT("Message"), Signature.ExperimentalMessage)
980           Записывает в UEdGraphNode::NodeUpgradeMessage значение FText::Format(LOCTEXT("FunctionExperimentalReason", "This function is marked as experimental, reason:\n{Message}."), Args)
```

<a id="sym-385294"></a>

## UNiagaraNodeFunctionCall::GetBoundPinGuidsByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 986 · function

```
TArray<FGuid> UNiagaraNodeFunctionCall::GetBoundPinGuidsByName(FName InputName) const
```

AST · строки 986–997

```
988 Объявляет — TArray<FGuid> Result;
989 Перебор — for (auto Entry : BoundPinNames)
991   Если (Entry.Value == InputName)
993     Вызывает Result.Add(Entry.Key)
996 Возвращает Result
```

<a id="sym-385295"></a>

## UNiagaraNodeFunctionCall::FixupFunctionScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 999 · function

```
void UNiagaraNodeFunctionCall::FixupFunctionScriptVersion()
```

AST · строки 999–1027

```
1001 Если (!FunctionScript)
1003   Завершает вызов без значения
1005 Вызывает FunctionScript->CheckVersionDataAvailable()
1006 Если (FunctionScript->IsVersioningEnabled())
1008   Если (!SelectedScriptVersion.IsValid())
1011     Записывает в SelectedScriptVersion значение FunctionScript->GetAllAvailableVersions()[0].VersionGuid
1013   Иначе
1013     Если (!FunctionScript->GetAllAvailableVersions().ContainsByPredicate([this](const FNiagaraAssetVersion& Version) { return SelectedScriptVersion == Version.VersionGuid; }))
1017       Записывает в InvalidScriptVersionReference значение SelectedScriptVersion
1018       Записывает в SelectedScriptVersion значение FunctionScript->GetExposedVersion().VersionGuid
1021 Иначе
1023   Записывает в SelectedScriptVersion значение FGuid()
1024   Записывает в InvalidScriptVersionReference значение FGuid()
1025   Записывает в PreviousScriptVersion значение FGuid()
```

<a id="sym-385296"></a>

## UNiagaraNodeFunctionCall::FixupFunctionScriptVersion::__anon2ce47a840302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1013 · function

```
UNiagaraNodeFunctionCall::FixupFunctionScriptVersion::__anon2ce47a840302(const FNiagaraAssetVersion& Version)
```

Лямбда AST · строки 1013–1013

```
1013 Захват лямбды — [this]
1013 Возвращает SelectedScriptVersion == Version.VersionGuid
```

<a id="sym-385297"></a>

## UNiagaraNodeFunctionCall::UpdatePinTooltips

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1029 · function

```
void UNiagaraNodeFunctionCall::UpdatePinTooltips()
```

AST · строки 1029–1077

```
1031 Если (!Signature.IsValid())
1033   Завершает вызов без значения
1037 Если ((Signature.Inputs.Num() > 0) && Signature.Inputs[0].GetType().IsDataInterface())
1039   Объявляет — UNiagaraDataInterface* CDO = CastChecked<UNiagaraDataInterface>(Signature.Inputs[0].GetType().GetClass()->GetDefaultObject());
1040   Объявляет — TArray<FNiagaraFunctionSignature> AllSignatures;
1041   Вызывает CDO->GetFunctionSignatures(AllSignatures)
1042   Перебор — for (const FNiagaraFunctionSignature& DISignature : AllSignatures)
1044     Если (Signature.Name != DISignature.Name)
1046       Переходит к следующей итерации — continue;
1048     Записывает в Signature.Description значение DISignature.Description
1049     Записывает в Signature.InputDescriptions значение DISignature.InputDescriptions
1050     Записывает в Signature.OutputDescriptions значение DISignature.OutputDescriptions
1055 Объявляет — TArray<UEdGraphPin*> InputPins;
1056 Вызывает GetInputPins(InputPins)
1057 Если (Signature.Inputs.Num() == InputPins.Num())
1059   Цикл — for (int i = 0; i < InputPins.Num(); i++)
1061     Объявляет — FNiagaraVariable& Input = Signature.Inputs[i];
1062     Записывает в InputPins[i]->PinToolTip значение Signature.InputDescriptions.Contains(Input) ? Signature.InputDescriptions[Input].ToString() : FString()
1067 Объявляет — TArray<UEdGraphPin*> OutputPins;
1068 Вызывает GetOutputPins(OutputPins)
1069 Если (Signature.Outputs.Num() == OutputPins.Num())
1071   Цикл — for (int i = 0; i < OutputPins.Num(); i++)
1073     Объявляет — FNiagaraVariableBase& Output = Signature.Outputs[i];
1074     Записывает в OutputPins[i]->PinToolTip значение Signature.OutputDescriptions.Contains(Output) ? Signature.OutputDescriptions[Output].ToString() : FString()
```

<a id="sym-385298"></a>

## UNiagaraNodeFunctionCall::UpdateStaticSwitchPinsWithPersistentGuids

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1079 · function

```
void UNiagaraNodeFunctionCall::UpdateStaticSwitchPinsWithPersistentGuids()
```

AST · строки 1079–1100

```
1081 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
1082 Если (CalledGraph != nullptr)
1084   Объявляет — TArray<UEdGraphPin*> InputPins;
1085   Вызывает GetInputPins(InputPins)
1086   Объявляет — TArray<FNiagaraVariable> StaticSwitchVariables = CalledGraph->FindStaticSwitchInputs();
1087   Перебор — for (UEdGraphPin* InputPin : InputPins)
1089     Объявляет — FNiagaraVariable InputVariable = GetDefault<UEdGraphSchema_Niagara>()->PinToNiagaraVariable(InputPin);
1090     Если (StaticSwitchVariables.Contains(InputVariable))
1092       Объявляет — TOptional<FGuid> VariableGuid = CalledGraph->GetScriptVariableGuid(InputVariable);
1093       Если (VariableGuid.IsSet())
1095         Записывает в InputPin->PersistentGuid значение *VariableGuid
```

<a id="sym-385299"></a>

## UNiagaraNodeFunctionCall::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1102 · function

```
bool UNiagaraNodeFunctionCall::RefreshFromExternalChanges()
```

AST · строки 1102–1157

```
1104 Объявляет — bool bReload = false;
1105 Если (FunctionScript)
1107   Вызывает FixupFunctionScriptVersion()
1108   Объявляет — UNiagaraScriptSource* Source = GetFunctionScriptSource();
1110   Если (!GetOutermost()->bIsCookedForEditor)
1112     Если (ensureMsgf(Source != nullptr, TEXT("No source found for FunctionScript %s in RefreshFromExternalChanges for %s"), *GetPathNameSafe(FunctionScript), *GetPathNameSafe(this)))
1114       Записывает в bReload значение CachedChangeId != Source->NodeGraph->GetChangeID()
1118 Иначе
1118   Если (Signature.IsValid())
1120     Записывает в bReload значение true
1123 Вызывает UpdateNodeErrorMessage()
1126 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
1127 Если (CalledGraph)
1129   Вызывает CleanupPropagatedSwitchValues()
1130   Объявляет — FPinCollectorArray InputPins;
1131   Вызывает GetInputPins(InputPins)
1132   Перебор — for (FNiagaraVariable InputVar : CalledGraph->FindStaticSwitchInputs())
1134     Перебор — for (UEdGraphPin* Pin : InputPins)
1136       Если (InputVar.GetName().IsEqual(Pin->GetFName()))
1138         Записывает в Pin->bDefaultValueIsIgnored значение FindPropagatedVariable(InputVar) != nullptr
1139         Выходит из ближайшего цикла или switch — break;
1145 Если (bReload)
1148   Вызывает ReallocatePins(false)
1149   Вызывает FNiagaraStackGraphUtilities::SynchronizeReferencingMapPinsWithFunctionCall(*this)
1150   Вызывает FNiagaraStackGraphUtilities::FixDynamicInputNodeOutputPinsFromExternalChanges(*this)
1151   Возвращает true
1153 Иначе
1155   Возвращает false
```

<a id="sym-385300"></a>

## UNiagaraNodeFunctionCall::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1159 · function

```
void UNiagaraNodeFunctionCall::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

AST · строки 1159–1177

```
1161 Если (HasValidScriptAndGraph())
1164   Объявляет — UNiagaraGraph* FunctionGraph = GetCalledGraph();
1165   Вызывает FunctionGraph->RebuildCachedCompileIds()
1166   Цикл — for (int32 i = (int32)ENiagaraScriptUsage::Function; i <= (int32)ENiagaraScriptUsage::DynamicInput; i++)
1168     Объявляет — FGuid FoundGuid = FunctionGraph->GetBaseId((ENiagaraScriptUsage)i, FGuid(0, 0, 0, 0));
1169     Объявляет — FNiagaraCompileHash FoundCompileHash = FunctionGraph->GetCompileDataHash((ENiagaraScriptUsage)i, FGuid(0, 0, 0, 0));
1170     Если (FoundGuid.IsValid() && FoundCompileHash.IsValid())
1172       Вызывает HashCollector.AddHash(FoundCompileHash, FunctionGraph->GetPathName())
1173       Вызывает FunctionGraph->GatherExternalDependencyData((ENiagaraScriptUsage)i, FGuid(0, 0, 0, 0), HashCollector)
```

<a id="sym-385301"></a>

## UNiagaraNodeFunctionCall::UpdateCompileHashForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1179 · function

```
void UNiagaraNodeFunctionCall::UpdateCompileHashForNode(FSHA1 & HashState) const
```

AST · строки 1179–1183

```
1181 Вызывает Super::UpdateCompileHashForNode(HashState)
1182 Вызывает HashState.UpdateWithString(*GetFunctionName(), GetFunctionName().Len())
```

<a id="sym-385302"></a>

## UNiagaraNodeFunctionCall::UpdateReferencedStaticsHashForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1185 · function

```
void UNiagaraNodeFunctionCall::UpdateReferencedStaticsHashForNode(FSHA1 & HashState) const
```

AST · строки 1185–1205

```
1189 Объявляет — FPinCollectorArray InputPins;
1190 Вызывает GetInputPins(InputPins)
1191 Цикл — for (int32 PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex)
1193   Если (!InputPins[PinIndex])
1195     Переходит к следующей итерации — continue;
1198   Если (InputPins[PinIndex]->PersistentGuid.IsValid() && InputPins[PinIndex]->LinkedTo.Num() == 0 && InputPins[PinIndex]->bNotConnectable == true)
1200     Вызывает HashState.Update((const uint8*)&InputPins[PinIndex]->PersistentGuid, sizeof(InputPins[PinIndex]->PersistentGuid))
1201     Вызывает HashState.UpdateWithString(*InputPins[PinIndex]->DefaultValue, InputPins[PinIndex]->DefaultValue.Len())
```

<a id="sym-385303"></a>

## UNiagaraNodeFunctionCall::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1207 · function

```
void UNiagaraNodeFunctionCall::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 1207–1224

```
1209 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
1210 Если ( FunctionScript != nullptr || Signature.Inputs.Num() == 0 )
1212   Завершает вызов без значения
1215 Если ( Signature.Inputs[0].GetType().IsDataInterface() == false )
1217   Завершает вызов без значения
1220 Если ( UClass* DIClass = Cast<UClass>(Signature.Inputs[0].GetType().GetClass()) )
1222   Вызывает INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions(DIClass, Menu, Context, Signature)
```

<a id="sym-385304"></a>

## UNiagaraNodeFunctionCall::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1226 · function

```
TSharedRef<SWidget> UNiagaraNodeFunctionCall::CreateTitleRightWidget()
```

AST · строки 1226–1299

```
1228 Если ( FunctionScript != nullptr || Signature.Inputs.Num() == 0 )
1230   Возвращает SNullWidget::NullWidget
1233 Если ( Signature.Inputs[0].GetType().IsDataInterface() == false )
1235   Возвращает SNullWidget::NullWidget
1238 Если ( UClass* DIClass = Cast<UClass>(Signature.Inputs[0].GetType().GetClass()) )
1240   Объявляет — FString MenuBaseName = "GraphEditor.Niagara.InlinePrimaryActions.";
1241   Объявляет — FString MenuName = MenuBaseName.Append(DIClass->GetName());
1243   Если (UToolMenus::Get()->IsMenuRegistered(FName(*MenuName)) == false)
1245     Объявляет — UToolMenu* InlinePrimaryMenu = UToolMenus::Get()->RegisterMenu(FName(*MenuName));
1246     Вызывает InlinePrimaryMenu->AddDynamicSection("GetInlineNodeContextActions", FNewToolMenuDelegate::CreateLambda([DIClass, this](UToolMenu* InMenu) { // it's important to pass in the menu from the lambda parameter instead of using the original menu INiagaraDataInterfaceNodeActionProvider::GetInlineNodeContextMenuActions(DIClass, InMenu); }))
1253   Объявляет — TSharedPtr<SWidget> ButtonContentWidget = nullptr;
1255   Объявляет — INiagaraDataInterfaceNodeActionProvider::FInlineMenuDisplayOptions DisplayOptions = INiagaraDataInterfaceNodeActionProvider::GetInlineMenuDisplayOptions(DIClass, this);
1257   Если (DisplayOptions.bDisplayInline == false)
1259     Возвращает SNullWidget::NullWidget
1262   Если (DisplayOptions.DisplayBrush != nullptr)
1264     Записывает в ButtonContentWidget значение SNew(SImage) .Image(DisplayOptions.DisplayBrush)
1267   Иначе
1269     Записывает в ButtonContentWidget значение SNew(STextBlock) .Text(DisplayOptions.DisplayName.IsEmpty() ? LOCTEXT("NodeInlineOptionsMenuLabel", "Options") : DisplayOptions.DisplayName)
1273   Объявляет — TSharedRef<SWidget> Result = SNew(SComboButton) .ComboButtonStyle(&FAppStyle::GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(FOnGetContent::CreateLambda([this, MenuName, DIClass]() { UGraphNodeContextMenuContext* ContextObject = NewObject<UGraphNodeContextMenuContext>(); ContextObject->Init(this->GetGraph(), this, nullptr, false); FToolMenuContext Context(ContextObject); // we generate the menu instead of using FindMenu as this will cause the 'instance' of this menu to be created, with dynamic sections being generated. UToolMenu* GeneratedMenu = UToolMenus::Get()->GenerateMenu(FName(*MenuName), Context); return UToolMenus::Get()->GenerateWidget(GeneratedMenu); })) .ButtonContent() [ ButtonContentWidget.ToSharedRef() ];
1290   Если (DisplayOptions.TooltipText.IsEmpty() == false)
1292     Вызывает Result->SetToolTipText(DisplayOptions.TooltipText)
1295   Возвращает Result
1298 Возвращает SNullWidget::NullWidget
```

<a id="sym-385305"></a>

## UNiagaraNodeFunctionCall::CreateTitleRightWidget::__anon2ce47a840402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1247 · function

```
UNiagaraNodeFunctionCall::CreateTitleRightWidget::__anon2ce47a840402(UToolMenu* InMenu)
```

Лямбда AST · строки 1247–1250

```
1246 Захват лямбды — [DIClass, this]
1249 Вызывает INiagaraDataInterfaceNodeActionProvider::GetInlineNodeContextMenuActions(DIClass, InMenu)
```

<a id="sym-385306"></a>

## UNiagaraNodeFunctionCall::CreateTitleRightWidget::__anon2ce47a840502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1276 · function

```
UNiagaraNodeFunctionCall::CreateTitleRightWidget::__anon2ce47a840502()
```

Лямбда AST · строки 1276–1284

```
1275 Захват лямбды — [this, MenuName, DIClass]
1277 Объявляет — UGraphNodeContextMenuContext* ContextObject = NewObject<UGraphNodeContextMenuContext>();
1278 Вызывает ContextObject->Init(this->GetGraph(), this, nullptr, false)
1279 Объявляет — FToolMenuContext Context(ContextObject);
1282 Объявляет — UToolMenu* GeneratedMenu = UToolMenus::Get()->GenerateMenu(FName(*MenuName), Context);
1283 Возвращает UToolMenus::Get()->GenerateWidget(GeneratedMenu)
```

<a id="sym-385307"></a>

## UNiagaraNodeFunctionCall::CollectAddPinActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1301 · function

```
void UNiagaraNodeFunctionCall::CollectAddPinActions(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin) const
```

AST · строки 1301–1312

```
1303 Вызывает Super::CollectAddPinActions(Collector, AddPin)
1304 Если (FunctionScript == nullptr && Signature.Inputs.Num() > 0)
1306   Объявляет — UClass* DIClass = Cast<UClass>(Signature.Inputs[0].GetType().GetClass());
1307   Если (DIClass)
1309     Вызывает INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions(DIClass, Collector, AddPin)
```

<a id="sym-385308"></a>

## UNiagaraNodeFunctionCall::HasValidScriptAndGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1314 · function

```
bool UNiagaraNodeFunctionCall::HasValidScriptAndGraph() const
```

AST · строки 1314–1317

```
1316 Возвращает FunctionScript != nullptr && GetCalledGraph() != nullptr
```

<a id="sym-385309"></a>

## UNiagaraNodeFunctionCall::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1319 · function

```
void UNiagaraNodeFunctionCall::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 1319–1520

```
1321 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
1323 Объявляет — auto FindParameterMapPinIndex = [&]() { FPinCollectorArray InputPins; GetInputPins(InputPins); for (int32 PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex) { if (Schema->PinToTypeDefinition(InputPins[PinIndex]) == FNiagaraTypeDefinition::GetParameterMapDef()) { return PinIndex; } } return int32(INDEX_NONE); };
1339 Объявляет — const int32 ParamMapPinIndex = FindParameterMapPinIndex();
1340 Объявляет — const bool bHasParamMapPin = ParamMapPinIndex != INDEX_NONE;
1341 Объявляет — const UEdGraphPin* ParamMapPin = bHasParamMapPin ? GetInputPin(ParamMapPinIndex) : nullptr;
1342 Если (bHasParamMapPin && ParamMapPin->LinkedTo.Num() == 0)
1345   Завершает вызов без значения
1348 Вызывает Super::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
1349 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
1351   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
1352   Завершает вызов без значения
1355 Объявляет — const bool ValidScriptAndGraph = HasValidScriptAndGraph();
1357 Если (ValidScriptAndGraph == false && Signature.IsValid() == false)
1359   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
1360   Завершает вызов без значения
1363 Если (ValidScriptAndGraph)
1365   Объявляет — UNiagaraGraph* FunctionGraph = GetCalledGraph();
1367   Объявляет — UNiagaraNodeOutput* OutputNode = FunctionGraph->FindOutputNode(ENiagaraScriptUsage::Function);
1368   Если (OutputNode == nullptr)
1370     Записывает в OutputNode значение FunctionGraph->FindOutputNode(ENiagaraScriptUsage::Module)
1372   Если (OutputNode == nullptr)
1374     Записывает в OutputNode значение FunctionGraph->FindOutputNode(ENiagaraScriptUsage::DynamicInput)
1377   Объявляет — FPinCollectorArray InputPins;
1378   Вызывает GetInputPins(InputPins)
1384   Перебор — for (UEdGraphPin* Pin : InputPins)
1387     Если (Pin->LinkedTo.Num() == 0 && Schema->IsPinStatic(Pin) && Pin->DefaultValue.Len() != 0)
1389       Вызывает OutHistory.RegisterConstantFromInputPin(Pin, Pin->DefaultValue)
1393   Объявляет — FCompileConstantResolver FunctionResolver = OutHistory.ConstantResolver->WithDebugState(DebugState);
1394   Если (OutHistory.HasCurrentUsageContext())
1397     Записывает в FunctionResolver значение FunctionResolver.WithUsage(OutHistory.GetCurrentUsageContext())
1399   Вызывает FNiagaraEditorUtilities::SetStaticSwitchConstants(FunctionGraph, InputPins, FunctionResolver)
1401   Объявляет — int32 ParamMapIdx = INDEX_NONE;
1402   Объявляет — uint32 NodeIdx = INDEX_NONE;
1404   Если (bHasParamMapPin && bRecursive)
1406     Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin((ParamMapPin->LinkedTo[0]))
1409   Вызывает OutHistory.EnterFunction(GetFunctionName(), FunctionGraph, this)
1410   Если (ParamMapIdx != INDEX_NONE)
1412     Записывает в NodeIdx значение OutHistory.BeginNodeVisitation(ParamMapIdx, this)
1415   Объявляет — const bool DoDepthTraversal = OutHistory.ShouldProcessDepthTraversal(FunctionGraph);
1418   Если (DoDepthTraversal)
1420     Операция — ++OutHistory.CurrentGraphDepth
1422     Вызывает OutputNode->BuildParameterMapHistory(OutHistory, true, bFilterForCompilation)
1424     Операция — --OutHistory.CurrentGraphDepth
1429   Объявляет — FPinCollectorArray OutputPins;
1430   Вызывает GetOutputPins(OutputPins)
1432   Объявляет — TArray<TPair<UEdGraphPin*, int32>, TInlineAllocator<16> > MatchedPairs;
1433   Объявляет — TArray<TPair<UEdGraphPin*, int32>, TInlineAllocator<16> > MatchedConstants;
1434   Объявляет — TArray<bool, TInlineAllocator<16> > OutputMatched;
1435   Объявляет — TArray<FNiagaraVariableBase, TInlineAllocator<16>> OutputVariables;
1437   Объявляет — const int32 OutputPinCount = OutputPins.Num();
1439   Вызывает OutputMatched.AddDefaulted(OutputPinCount)
1440   Вызывает OutputVariables.Reserve(OutputPinCount)
1442   Цикл — for (int32 OutputIt = 0; OutputIt < OutputPinCount; ++OutputIt)
1444     Вызывает OutputVariables.Emplace(Schema->PinToNiagaraVariable(OutputPins[OutputIt]))
1448   Перебор — for (UEdGraphPin* ChildOutputNodePin : OutputNode->GetAllPins())
1450     Если (!ChildOutputNodePin)
1452       Переходит к следующей итерации — continue;
1455     Объявляет — const FNiagaraVariableBase VarChild = Schema->PinToNiagaraVariable(ChildOutputNodePin);
1457     Если (ChildOutputNodePin->LinkedTo.Num() > 0 && VarChild.GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
1459       Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
1461         Если (OutputVariables[i].IsEquivalent(VarChild))
1463           Объявляет — TPair<UEdGraphPin*, int32>& Pair = MatchedPairs.AddZeroed_GetRef();
1464           Записывает в Pair.Key значение OutputPins[i]
1465           Записывает в Pair.Value значение OutHistory.TraceParameterMapOutputPin(ChildOutputNodePin->LinkedTo[0])
1466           Записывает в OutputMatched[i] значение true
1470     Иначе
1470       Если (VarChild.GetType().IsStatic())
1472         Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
1474           Если (!OutputMatched[i] && OutputVariables[i].IsEquivalent(VarChild))
1476             Объявляет — TPair<UEdGraphPin*, int32>& Pair = MatchedConstants.AddZeroed_GetRef();
1477             Записывает в Pair.Key значение OutputPins[i]
1478             Записывает в Pair.Value значение OutHistory.GetConstantFromInputPin(ChildOutputNodePin)
1479             Записывает в OutputMatched[i] значение true
1485   Если (ParamMapIdx != INDEX_NONE)
1487     Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
1490   Вызывает OutHistory.ExitFunction(this)
1492   Если (DoDepthTraversal)
1494     Цикл — for (int32 i = 0; i < MatchedPairs.Num(); i++)
1496       Вызывает OutHistory.RegisterParameterMapPin(MatchedPairs[i].Value, MatchedPairs[i].Key)
1499     Цикл — for (int32 i = 0; i < MatchedConstants.Num(); i++)
1501       Вызывает OutHistory.RegisterConstantPin(MatchedConstants[i].Value, MatchedConstants[i].Key)
1504   Иначе
1506     Цикл — for (int32 OutputPinIt = 0; OutputPinIt < OutputPinCount; ++OutputPinIt)
1508       Если (OutputVariables[OutputPinIt].GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
1510         Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, OutputPins[OutputPinIt])
1511         Выходит из ближайшего цикла или switch — break;
1516 Иначе
1516   Если (Signature.bRequiresExecPin)
1518     Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
```

<a id="sym-385310"></a>

## UNiagaraNodeFunctionCall::BuildParameterMapHistory::__anon2ce47a840602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1324 · function

```
UNiagaraNodeFunctionCall::BuildParameterMapHistory::__anon2ce47a840602()
```

Лямбда AST · строки 1324–1335

```
1323 Захват лямбды — [&]
1325 Объявляет — FPinCollectorArray InputPins;
1326 Вызывает GetInputPins(InputPins)
1327 Цикл — for (int32 PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex)
1329   Если (Schema->PinToTypeDefinition(InputPins[PinIndex]) == FNiagaraTypeDefinition::GetParameterMapDef())
1331     Возвращает PinIndex
1334 Возвращает int32(INDEX_NONE)
```

<a id="sym-385311"></a>

## UNiagaraNodeFunctionCall::ChangeScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1522 · function

```
void UNiagaraNodeFunctionCall::ChangeScriptVersion(FGuid NewScriptVersion,const FNiagaraScriptVersionUpgradeContext & UpgradeContext,bool bShowNotesInStack,bool bDeferOverridePinUpdate)
```

AST · строки 1522–1558

```
1524 Объявляет — bool bPreviousVersionValid = !InvalidScriptVersionReference.IsValid();
1525 Если (NewScriptVersion == SelectedScriptVersion && bPreviousVersionValid)
1527   Завершает вызов без значения
1529 Вызывает Modify()
1531 Вызывает PythonUpgradeScriptWarnings.Empty()
1532 Если (bPreviousVersionValid && FunctionScript && !UpgradeContext.bSkipPythonScript)
1535   Объявляет — TArray<FVersionedNiagaraScriptData*> UpgradeVersionData;
1536   Объявляет — FVersionedNiagaraScriptData* PreviousData = FunctionScript->GetScriptData(SelectedScriptVersion);
1537   Объявляет — FVersionedNiagaraScriptData* NewData = FunctionScript->GetScriptData(NewScriptVersion);
1538   Перебор — for (const FNiagaraAssetVersion& Version : FunctionScript->GetAllAvailableVersions())
1540     Если (PreviousData->Version <= Version && Version <= NewData->Version)
1542       Вызывает UpgradeVersionData.Add(FunctionScript->GetScriptData(Version.VersionGuid))
1545   Вызывает FNiagaraEditorUtilities::RunPythonUpgradeScripts(this, UpgradeVersionData, UpgradeContext, PythonUpgradeScriptWarnings)
1548 Записывает в InvalidScriptVersionReference значение FGuid()
1549 Записывает в PreviousScriptVersion значение bShowNotesInStack ? SelectedScriptVersion : NewScriptVersion
1550 Записывает в SelectedScriptVersion значение NewScriptVersion
1552 Если (!bDeferOverridePinUpdate)
1554   Вызывает UpdateOverridePins(UpgradeContext)
1557 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385312"></a>

## UNiagaraNodeFunctionCall::UpdateOverridePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1560 · function

```
void UNiagaraNodeFunctionCall::UpdateOverridePins(const FNiagaraScriptVersionUpgradeContext & UpgradeContext)
```

AST · строки 1560–1617

```
1562 Если (FunctionScript)
1565   Объявляет — FPinCollectorArray InputPins;
1566   Вызывает GetInputPins(InputPins)
1567   Перебор — for (UEdGraphPin* Pin : InputPins)
1569     Если (Pin->bOrphanedPin)
1571       Вызывает RemovePin(Pin)
1574   Объявляет — UNiagaraNodeParameterMapSet* OverrideNode = FNiagaraStackGraphUtilities::GetStackFunctionOverrideNode(*this);
1575   Если (OverrideNode != nullptr)
1577     Объявляет — FPinCollectorArray OverridePins;
1578     Вызывает OverrideNode->Modify()
1579     Вызывает OverrideNode->GetInputPins(OverridePins)
1581     Если (!OverridePins.IsEmpty())
1583       Объявляет — TMap<FName, FNiagaraTypeDefinition> FunctionInputNames;
1584       Объявляет — TArray<FNiagaraVariable> ModuleInputVariables;
1585       Вызывает FNiagaraStackGraphUtilities::GetStackFunctionInputs(*this, ModuleInputVariables, UpgradeContext.ConstantResolver, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly)
1586       Перебор — for (const FNiagaraVariable& InputVariable : ModuleInputVariables)
1588         Вызывает FunctionInputNames.Add(FNiagaraParameterHandle(InputVariable.GetName()).GetName(), InputVariable.GetType())
1591       Перебор — for (UEdGraphPin* OverridePin : OverridePins)
1593         Если (!FNiagaraStackGraphUtilities::IsOverridePinForFunction(*OverridePin, *this))
1595           Переходит к следующей итерации — continue;
1597         Объявляет — FName InputName = FNiagaraParameterHandle(OverridePin->PinName).GetName();
1598         Объявляет — FNiagaraTypeDefinition* InputType = FunctionInputNames.Find(InputName);
1599         Объявляет — FNiagaraTypeDefinition OverridePinType = UEdGraphSchema_Niagara::PinTypeToTypeDefinition(OverridePin->PinType);
1600         Если (InputType != nullptr && *InputType != OverridePinType)
1603           Вызывает OverridePin->Modify()
1604           Записывает в OverridePin->PinType значение UEdGraphSchema_Niagara::TypeDefinitionToPinType(*InputType)
1606         Иначе
1606           Если (InputType == nullptr)
1609             Объявляет — TArray<TWeakObjectPtr<UNiagaraDataInterface>> RemovedDataObjects;
1610             Вызывает FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin(*OverridePin, RemovedDataObjects)
1611             Вызывает OverrideNode->RemovePin(OverridePin)
```

<a id="sym-385313"></a>

## UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1619 · function

```
UEdGraphPin * UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePin(const FName VariableName,ENiagaraScriptUsage InParentUsage,FCompileConstantResolver ConstantResolver) const
```

AST · строки 1619–1636

```
1621 Если (FunctionScript)
1623   Объявляет — UNiagaraScriptSource* ScriptSource = GetFunctionScriptSource();
1624   Если (ScriptSource != nullptr && ScriptSource->NodeGraph != nullptr)
1627     Объявляет — TArray<UEdGraphPin*> InputPins;
1628     Вызывает GetInputPins(InputPins)
1630     Вызывает FNiagaraEditorUtilities::SetStaticSwitchConstants(ScriptSource->NodeGraph, InputPins, ConstantResolver.WithDebugState(DebugState))
1632     Возвращает ScriptSource->NodeGraph->FindParameterMapDefaultValuePin(VariableName, FunctionScript->GetUsage(), InParentUsage)
1635 Возвращает nullptr
```

<a id="sym-385314"></a>

## UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1638 · function

```
void UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePins(TConstArrayView<FName> VariableNames,ENiagaraScriptUsage InParentUsage,const FCompileConstantResolver & ConstantResolver,TArrayView<UEdGraphPin * > DefaultPins)
```

AST · строки 1638–1654

```
1640 Если (FunctionScript)
1642   Объявляет — UNiagaraScriptSource* ScriptSource = GetFunctionScriptSource();
1643   Если (ScriptSource != nullptr && ScriptSource->NodeGraph != nullptr)
1646     Объявляет — TArray<UEdGraphPin*> InputPins;
1647     Вызывает GetInputPins(InputPins)
1649     Вызывает FNiagaraEditorUtilities::SetStaticSwitchConstants(ScriptSource->NodeGraph, InputPins, ConstantResolver.WithDebugState(DebugState))
1651     Вызывает ScriptSource->NodeGraph->MultiFindParameterMapDefaultValuePins(VariableNames, FunctionScript->GetUsage(), InParentUsage, DefaultPins)
```

<a id="sym-385315"></a>

## UNiagaraNodeFunctionCall::FindStaticSwitchInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1656 · function

```
UEdGraphPin * UNiagaraNodeFunctionCall::FindStaticSwitchInputPin(const FName & VariableName) const
```

AST · строки 1656–1679

```
1658 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
1659 Если (CalledGraph == nullptr)
1661   Возвращает nullptr
1663 Объявляет — FPinCollectorArray InputPins;
1664 Вызывает GetInputPins(InputPins)
1665 Перебор — for (FNiagaraVariable InputVar : CalledGraph->FindStaticSwitchInputs())
1667   Если (InputVar.GetName().IsEqual(VariableName))
1669     Перебор — for (UEdGraphPin* Pin : InputPins)
1671       Если (VariableName.IsEqual(Pin->GetFName()))
1673         Возвращает Pin
1678 Возвращает nullptr
```

<a id="sym-385316"></a>

## UNiagaraNodeFunctionCall::ContainsDebugSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1681 · function

```
bool UNiagaraNodeFunctionCall::ContainsDebugSwitch() const
```

AST · строки 1681–1707

```
1683 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
1684 Если (CalledGraph)
1686   Объявляет — TArray<UNiagaraNodeStaticSwitch*> Switches;
1687   Вызывает CalledGraph->GetNodesOfClass<UNiagaraNodeStaticSwitch>(Switches)
1688   Перебор — for (const auto& Switch : Switches)
1690     Если (Switch->IsDebugSwitch())
1692       Возвращает true
1696   Объявляет — TArray<UNiagaraNodeFunctionCall*> FunctionCalls;
1697   Вызывает CalledGraph->GetNodesOfClass<UNiagaraNodeFunctionCall>(FunctionCalls)
1698   Перебор — for (const auto& Function : FunctionCalls)
1700     Если (Function->ContainsDebugSwitch())
1702       Возвращает true
1706 Возвращает false
```

<a id="sym-385317"></a>

## UNiagaraNodeFunctionCall::SuggestName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1709 · function

```
void UNiagaraNodeFunctionCall::SuggestName(FString SuggestedName,bool bForceSuggestion)
```

Передаёт управление ComputeNodeName с аргументами SuggestedName, bForceSuggestion. Сам вызов записан как отдельная инструкция.

AST · строки 1709–1712

```
1711 Вызывает ComputeNodeName(SuggestedName, bForceSuggestion)
```

<a id="sym-385318"></a>

## UNiagaraNodeFunctionCall::OnInputsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1714 · function

```
UNiagaraNodeFunctionCall::FOnInputsChanged & UNiagaraNodeFunctionCall::OnInputsChanged()
```

Границы Ctags · строки 1714–1717

```
1716 Возвращает OnInputsChangedDelegate
```

<a id="sym-385319"></a>

## UNiagaraNodeFunctionCall::FindPropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1719 · function

```
FNiagaraPropagatedVariable * UNiagaraNodeFunctionCall::FindPropagatedVariable(const FNiagaraVariable & Variable)
```

AST · строки 1719–1729

```
1721 Перебор — for (FNiagaraPropagatedVariable& Propagated : PropagatedStaticSwitchParameters)
1723   Если (Propagated.SwitchParameter == Variable)
1725     Возвращает &Propagated
1728 Возвращает nullptr
```

<a id="sym-385320"></a>

## UNiagaraNodeFunctionCall::RemovePropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1731 · function

```
void UNiagaraNodeFunctionCall::RemovePropagatedVariable(const FNiagaraVariable & Variable)
```

AST · строки 1731–1741

```
1733 Цикл — for (int i = 0; i < PropagatedStaticSwitchParameters.Num(); i++)
1735   Если (PropagatedStaticSwitchParameters[i].SwitchParameter == Variable)
1737     Вызывает PropagatedStaticSwitchParameters.RemoveAt(i)
1738     Завершает вызов без значения
```

<a id="sym-385321"></a>

## UNiagaraNodeFunctionCall::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1743 · function

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeFunctionCall::GetNumericOutputTypeSelectionMode() const
```

AST · строки 1743–1750

```
1745 Если (GetScriptData())
1747   Возвращает GetScriptData()->NumericOutputTypeSelectionMode
1749 Возвращает ENiagaraNumericOutputTypeSelectionMode::None
```

<a id="sym-385322"></a>

## UNiagaraNodeFunctionCall::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1752 · function

```
void UNiagaraNodeFunctionCall::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 1752–1756

```
1754 Вызывает UNiagaraNode::AutowireNewNode(FromPin)
1755 Вызывает ComputeNodeName()
```

<a id="sym-385323"></a>

## UNiagaraNodeFunctionCall::RefreshSignature

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1758 · function

```
void UNiagaraNodeFunctionCall::RefreshSignature()
```

AST · строки 1758–1804

```
1760 Если (Signature.IsValid() && Signature.bMemberFunction)
1762   Если ((Signature.Inputs.Num() > 0) && Signature.Inputs[0].GetType().IsDataInterface())
1764     Объявляет — UNiagaraDataInterface* CDO = CastChecked<UNiagaraDataInterface>(Signature.Inputs[0].GetType().GetClass()->GetDefaultObject());
1765     Объявляет — TArray<FNiagaraFunctionSignature> BaseDIFuncs;
1766     Вызывает CDO->GetFunctionSignatures(BaseDIFuncs)
1767     Если (FNiagaraFunctionSignature* BaseSig = BaseDIFuncs.FindByPredicate([&](const FNiagaraFunctionSignature& CheckSig) { return Signature.Name == CheckSig.Name; }))
1770       Записывает в Signature значение *BaseSig
1772       Объявляет — FPinCollectorArray FoundPins;
1773       Вызывает GetInputPins(FoundPins)
1775       Цикл — for (int32 i = 0; i < FoundPins.Num(); ++i)
1777         Объявляет — UEdGraphPin* InputPin = FoundPins[i];
1778         Объявляет — FNiagaraVariable InputVariable = UEdGraphSchema_Niagara::PinToNiagaraVariable(InputPin);
1780         Если (!BaseSig->Inputs.Contains(InputVariable) && IsAddPin(InputPin) == false && IsExecPin(InputPin) == false)
1782           Вызывает Signature.AddInput(InputVariable, FText::FromString(InputPin->PinToolTip))
1786       Вызывает GetOutputPins(FoundPins)
1788       Цикл — for (int32 i = 0; i < FoundPins.Num(); ++i)
1790         Объявляет — UEdGraphPin* OutputPin = FoundPins[i];
1791         Объявляет — FNiagaraVariableBase InputVariable = UEdGraphSchema_Niagara::PinToNiagaraVariable(OutputPin);
1793         Если (!BaseSig->Outputs.Contains(InputVariable) && IsAddPin(OutputPin) == false && IsExecPin(OutputPin) == false)
1795           Вызывает Signature.AddOutput(UEdGraphSchema_Niagara::PinToNiagaraVariable(OutputPin), FText::FromString(OutputPin->PinToolTip))
1799       Завершает вызов без значения
1803 Записывает в Signature значение FNiagaraFunctionSignature()
```

<a id="sym-385324"></a>

## UNiagaraNodeFunctionCall::RefreshSignature::__anon2ce47a840702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1767 · function

```
UNiagaraNodeFunctionCall::RefreshSignature::__anon2ce47a840702(const FNiagaraFunctionSignature& CheckSig)
```

Лямбда AST · строки 1767–1767

```
1767 Захват лямбды — [&]
1767 Возвращает Signature.Name == CheckSig.Name
```

<a id="sym-385325"></a>

## UNiagaraNodeFunctionCall::IsBaseSignatureOfDataInterfaceFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1806 · function

```
bool UNiagaraNodeFunctionCall::IsBaseSignatureOfDataInterfaceFunction(const UEdGraphPin * Pin) const
```

AST · строки 1806–1844

```
1808 Если ((Signature.Inputs.Num() > 0) && Signature.Inputs[0].GetType().IsDataInterface())
1810   Объявляет — UNiagaraDataInterface* CDO = CastChecked<UNiagaraDataInterface>(Signature.Inputs[0].GetType().GetClass()->GetDefaultObject());
1811   Объявляет — TArray<FNiagaraFunctionSignature> BaseDIFuncs;
1812   Вызывает CDO->GetFunctionSignatures(BaseDIFuncs)
1813   Если (FNiagaraFunctionSignature* BaseSig = BaseDIFuncs.FindByPredicate([&](const FNiagaraFunctionSignature& CheckSig) { return Signature.Name == CheckSig.Name; }))
1815     Объявляет — FPinCollectorArray FoundPins;
1816     Объявляет — TArray<FNiagaraVariableBase> InputOrOutputVariables;
1818     Если (BaseSig->bRequiresExecPin && IsExecPin(Pin))
1820       Возвращает true
1823     Если (Pin->Direction == EGPD_Input)
1825       Вызывает GetInputPins(FoundPins)
1826       Записывает в InputOrOutputVariables значение BaseSig->GetInputs()
1828     Иначе
1830       Вызывает GetOutputPins(FoundPins)
1831       Записывает в InputOrOutputVariables значение BaseSig->Outputs
1834     Объявляет — FNiagaraVariableBase Variable = UEdGraphSchema_Niagara::PinToNiagaraVariable(Pin);
1836     Если (InputOrOutputVariables.Contains(Variable))
1838       Возвращает true
1843 Возвращает false
```

<a id="sym-385326"></a>

## UNiagaraNodeFunctionCall::IsBaseSignatureOfDataInterfaceFunction::__anon2ce47a840802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1813 · function

```
UNiagaraNodeFunctionCall::IsBaseSignatureOfDataInterfaceFunction::__anon2ce47a840802(const FNiagaraFunctionSignature& CheckSig)
```

Лямбда AST · строки 1813–1813

```
1813 Захват лямбды — [&]
1813 Возвращает Signature.Name == CheckSig.Name
```

<a id="sym-385327"></a>

## UNiagaraNodeFunctionCall::ComputeNodeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1846 · function

```
void UNiagaraNodeFunctionCall::ComputeNodeName(FString SuggestedName,bool bForceSuggestion)
```

AST · строки 1846–1892

```
1848 Объявляет — FString FunctionName = FunctionScript ? FunctionScript->GetName() : Signature.GetNameString();
1849 Объявляет — FName ProposedName;
1850 Если (SuggestedName.IsEmpty() == false)
1854   Если (bForceSuggestion || FunctionName.IsEmpty() || SuggestedName == FunctionName || (SuggestedName.StartsWith(FunctionName) && SuggestedName.RightChop(FunctionName.Len()).IsNumeric()))
1856     Записывает в ProposedName значение *SuggestedName
1860 Если (ProposedName == NAME_None)
1862   Объявляет — const FString CurrentName = FunctionDisplayName;
1863   Если (FunctionName.IsEmpty() == false)
1865     Записывает в ProposedName значение *FunctionName
1867   Иначе
1869     Записывает в ProposedName значение *CurrentName
1873 Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
1874 Объявляет — TArray<UNiagaraNodeFunctionCall*> Nodes;
1875 Вызывает Graph->GetNodesOfClass(Nodes)
1877 Объявляет — TSet<FName> Names;
1878 Перебор — for (UNiagaraNodeFunctionCall* Node : Nodes)
1880   Вызывает CA_ASSUME(Node != nullptr)
1881   Если (Node != this)
1883     Вызывает Names.Add(*Node->GetFunctionName())
1887 Объявляет — FString NewName = FNiagaraUtilities::GetUniqueName(ProposedName, Names).ToString();
1888 Если (!FunctionDisplayName.Equals(NewName))
1890   Записывает в FunctionDisplayName значение NewName
```

<a id="sym-385328"></a>

## UNiagaraNodeFunctionCall::SetPinAutoGeneratedDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1894 · function

```
void UNiagaraNodeFunctionCall::SetPinAutoGeneratedDefaultValue(UEdGraphPin & FunctionInputPin,UNiagaraNodeInput & FunctionScriptInputNode)
```

AST · строки 1894–1915

```
1896 Если (FunctionInputPin.bDefaultValueIsIgnored == false)
1898   Объявляет — FPinCollectorArray InputPins;
1899   Вызывает FunctionScriptInputNode.GetInputPins(InputPins)
1900   Если (InputPins.Num() == 1 && InputPins[0]->bDefaultValueIsIgnored == false)
1903     Записывает в FunctionInputPin.AutogeneratedDefaultValue значение InputPins[0]->DefaultValue
1905   Иначе
1907     Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
1908     Объявляет — FString PinDefaultValue;
1909     Если (Schema->TryGetPinDefaultValueFromNiagaraVariable(FunctionScriptInputNode.Input, PinDefaultValue))
1911       Записывает в FunctionInputPin.AutogeneratedDefaultValue значение PinDefaultValue
```

<a id="sym-385329"></a>

## UNiagaraNodeFunctionCall::CleanupPropagatedSwitchValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1917 · function

```
void UNiagaraNodeFunctionCall::CleanupPropagatedSwitchValues()
```

AST · строки 1917–1927

```
1919 Цикл — for (int i = PropagatedStaticSwitchParameters.Num() - 1; i >= 0; i--)
1921   Объявляет — FNiagaraPropagatedVariable& Propagated = PropagatedStaticSwitchParameters[i];
1922   Если (Propagated.SwitchParameter.GetName().IsNone() || !IsValidPropagatedVariable(Propagated.SwitchParameter))
1924     Вызывает PropagatedStaticSwitchParameters.RemoveAt(i)
```

<a id="sym-385330"></a>

## UNiagaraNodeFunctionCall::IsValidPropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1929 · function

```
bool UNiagaraNodeFunctionCall::IsValidPropagatedVariable(const FNiagaraVariable & Variable) const
```

AST · строки 1929–1944

```
1931 Объявляет — UNiagaraGraph* Graph = GetCalledGraph();
1932 Если (!Graph)
1934   Возвращает false
1936 Перебор — for (const FNiagaraVariable& Var : Graph->FindStaticSwitchInputs(false))
1938   Если (Var == Variable)
1940     Возвращает true
1943 Возвращает false
```

<a id="sym-385331"></a>

## UNiagaraNodeFunctionCall::FindAutoBoundInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1946 · function

```
bool UNiagaraNodeFunctionCall::FindAutoBoundInput(const UNiagaraNodeInput * InputNode,const UEdGraphPin * PinToAutoBind,FNiagaraVariable & OutFoundVar,ENiagaraInputNodeUsage & OutNodeUsage) const
```

AST · строки 1946–1992

```
1948 Вызывает check(InputNode)
1949 Если (PinToAutoBind->LinkedTo.Num() > 0 || !InputNode->CanAutoBind())
1951   Возвращает false
1953 Вызывает ensureMsgf(InputNode->IsExposed() == true, TEXT("AutoBind inputs should be exposed for Function(%s) Pin(%s)"), *FunctionDisplayName, *PinToAutoBind->GetName())
1955 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
1956 Объявляет — FNiagaraVariable PinVar = Schema->PinToNiagaraVariable(PinToAutoBind);
1959 Объявляет — const UNiagaraGraph* CallerGraph = GetNiagaraGraph();
1960 Вызывает check(CallerGraph)
1961 Объявляет — UNiagaraNodeOutput* CallerOutputNodeSpawn = CallerGraph->FindOutputNode(ENiagaraScriptUsage::ParticleSpawnScript);
1962 Объявляет — UNiagaraNodeOutput* CallerOutputNodeUpdate = CallerGraph->FindOutputNode(ENiagaraScriptUsage::ParticleUpdateScript);
1965 Если (CallerOutputNodeSpawn || CallerOutputNodeUpdate)
1967   Объявляет — UNiagaraNodeOutput* CallerOutputNode = CallerOutputNodeSpawn != nullptr ? CallerOutputNodeSpawn : CallerOutputNodeUpdate;
1968   Вызывает check(CallerOutputNode)
1970   Объявляет — FNiagaraVariable* AttrVarPtr = CallerOutputNode->Outputs.FindByPredicate([&](const FNiagaraVariable& Attr) { return PinVar.IsEquivalent(Attr); });
1971   Если (AttrVarPtr)
1973     Записывает в OutFoundVar значение *AttrVarPtr
1974     Записывает в OutNodeUsage значение ENiagaraInputNodeUsage::Attribute
1975     Возвращает true
1982 Объявляет — const TArray<FNiagaraVariable>& SysConstants = FNiagaraConstants::GetEngineConstants();
1983 Если (SysConstants.Contains(PinVar))
1985   Записывает в OutFoundVar значение PinVar
1986   Записывает в OutNodeUsage значение ENiagaraInputNodeUsage::SystemConstant
1987   Возвращает true
1991 Возвращает false
```

<a id="sym-385332"></a>

## UNiagaraNodeFunctionCall::FindAutoBoundInput::__anon2ce47a840902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeFunctionCall.cpp, строка 1970 · function

```
UNiagaraNodeFunctionCall::FindAutoBoundInput::__anon2ce47a840902(const FNiagaraVariable& Attr)
```

Лямбда AST · строки 1970–1970

```
1970 Захват лямбды — [&]
1970 Возвращает PinVar.IsEquivalent(Attr)
```

<a id="sym-385333"></a>

## UNiagaraNodeIf::UNiagaraNodeIf

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 15 · function

```
UNiagaraNodeIf::UNiagaraNodeIf(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-385334"></a>

## UNiagaraNodeIf::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 20 · function

```
void UNiagaraNodeIf::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–29

```
25 Если (PropertyChangedEvent.Property != nullptr)
27   Вызывает ReallocatePins()
```

<a id="sym-385335"></a>

## UNiagaraNodeIf::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 31 · function

```
void UNiagaraNodeIf::PostLoad()
```

AST · строки 31–80

```
33 Вызывает Super::PostLoad()
35 Если (PathAssociatedPinGuids.Num() != OutputVars.Num())
37   Вызывает PathAssociatedPinGuids.SetNum(OutputVars.Num())
40 Объявляет — auto LoadGuid = [&](FGuid& Guid, const FString& Name, const EEdGraphPinDirection Direction, const FString* LegacyName = nullptr) { UEdGraphPin* Pin = FindPin(Name, Direction); if ( Pin == nullptr && LegacyName != nullptr ) { Pin = FindPin(*LegacyName, Direction); if (Pin) { Pin->PinName = FName(*Name); } } if (Pin) { if (!Pin->PersistentGuid.IsValid()) { Pin->PersistentGuid = FGuid::NewGuid(); } Guid = Pin->PersistentGuid; } else { UE_LOGF(LogNiagaraEditor, Error, "Unable to find output pin named %ls", *Name); } };
66 Вызывает LoadGuid(ConditionPinGuid, ConditionPinName.ToString(), EGPD_Input)
67 Цикл — for (int32 i = 0; i < OutputVars.Num(); i++)
69   Объявляет — const FString VarName = OutputVars[i].GetName().ToString();
70   Вызывает LoadGuid(PathAssociatedPinGuids[i].OutputPinGuid, VarName, EGPD_Output)
72   Объявляет — const FString InputTrueName = VarName + InputTruePinSuffix;
73   Объявляет — const FString LegacyInputTrueName = VarName + TEXT(" A");
74   Вызывает LoadGuid(PathAssociatedPinGuids[i].InputTruePinGuid, InputTrueName, EGPD_Input, &LegacyInputTrueName)
76   Объявляет — const FString InputFalseName = VarName + InputFalsePinSuffix;
77   Объявляет — const FString LegacyInputFalseName = VarName + TEXT(" B");
78   Вызывает LoadGuid(PathAssociatedPinGuids[i].InputFalsePinGuid, InputFalseName, EGPD_Input, &LegacyInputFalseName)
```

<a id="sym-385336"></a>

## UNiagaraNodeIf::PostLoad::__anon787eec110102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 41 · function

```
UNiagaraNodeIf::PostLoad::__anon787eec110102(FGuid& Guid, const FString& Name, const EEdGraphPinDirection Direction, const FString* LegacyName = nullptr)
```

Лямбда AST · строки 41–64

```
40 Захват лямбды — [&]
42 Объявляет — UEdGraphPin* Pin = FindPin(Name, Direction);
43 Если ( Pin == nullptr && LegacyName != nullptr )
45   Записывает в Pin значение FindPin(*LegacyName, Direction)
46   Если (Pin)
48     Записывает в Pin->PinName значение FName(*Name)
52 Если (Pin)
54   Если (!Pin->PersistentGuid.IsValid())
56     Записывает в Pin->PersistentGuid значение FGuid::NewGuid()
58   Записывает в Guid значение Pin->PersistentGuid
60 Иначе
62   Вызывает UE_LOGF(LogNiagaraEditor, Error, "Unable to find output pin named %ls", *Name)
```

<a id="sym-385337"></a>

## UNiagaraNodeIf::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 82 · function

```
bool UNiagaraNodeIf::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 82–86

```
85 Возвращает (Super::AllowNiagaraTypeForAddPin(InType) || InType == FNiagaraTypeDefinition::GetGenericNumericDef()) && InType != FNiagaraTypeDefinition::GetParameterMapDef()
```

<a id="sym-385338"></a>

## UNiagaraNodeIf::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 88 · function

```
void UNiagaraNodeIf::AllocateDefaultPins()
```

AST · строки 88–122

```
90 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
93 Объявляет — UEdGraphPin* ConditionPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetBoolDef()), ConditionPinName);
94 Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(ConditionPin)
95 Записывает в ConditionPin->PersistentGuid значение ConditionPinGuid
98 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
100   Объявляет — const FNiagaraVariable& Var = OutputVars[Index];
101   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Var.GetType()), *(Var.GetName().ToString() + InputTruePinSuffix));
102   Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(NewPin)
103   Записывает в NewPin->PersistentGuid значение PathAssociatedPinGuids[Index].InputTruePinGuid
106 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
108   Объявляет — const FNiagaraVariable& Var = OutputVars[Index];
109   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Var.GetType()), *(Var.GetName().ToString() + InputFalsePinSuffix));
110   Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(NewPin)
111   Записывает в NewPin->PersistentGuid значение PathAssociatedPinGuids[Index].InputFalsePinGuid
114 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
116   Объявляет — const FNiagaraVariable& Var = OutputVars[Index];
117   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Var.GetType()), Var.GetName());
118   Записывает в NewPin->PersistentGuid значение PathAssociatedPinGuids[Index].OutputPinGuid
121 Вызывает CreateAddPin(EGPD_Output)
```

<a id="sym-385339"></a>

## UNiagaraNodeIf::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 124 · function

```
void UNiagaraNodeIf::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 124–155

```
126 Вызывает checkSlow(PathAssociatedPinGuids.Num() == OutputVars.Num())
127 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
129 Объявляет — int32 Condition = Translator->CompileInputPin(GetPinByGuid(ConditionPinGuid));
131 Объявляет — TArray<int32> PathTrue;
132 Вызывает PathTrue.Reserve(PathAssociatedPinGuids.Num())
133 Перебор — for (const FPinGuidsForPath& PerPathAssociatedPinGuids : PathAssociatedPinGuids)
135   Объявляет — const UEdGraphPin* InputTruePin = GetPinByGuid(PerPathAssociatedPinGuids.InputTruePinGuid);
136   Если (Schema->PinToTypeDefinition(InputTruePin) == FNiagaraTypeDefinition::GetParameterMapDef())
138     Вызывает Translator->Error(LOCTEXT("UnsupportedParamMapInIf", "Parameter maps are not supported in if nodes."), this, InputTruePin)
140   Вызывает PathTrue.Add(Translator->CompileInputPin(InputTruePin))
142 Объявляет — TArray<int32> PathFalse;
143 Вызывает PathFalse.Reserve(PathAssociatedPinGuids.Num())
144 Перебор — for (const FPinGuidsForPath& PerPathAssociatedPinGuids : PathAssociatedPinGuids)
146   Объявляет — const UEdGraphPin* InputFalsePin = GetPinByGuid(PerPathAssociatedPinGuids.InputFalsePinGuid);
147   Если (Schema->PinToTypeDefinition(InputFalsePin) == FNiagaraTypeDefinition::GetParameterMapDef())
149     Вызывает Translator->Error(LOCTEXT("UnsupportedParamMapInIf", "Parameter maps are not supported in if nodes."), this, InputFalsePin)
151   Вызывает PathFalse.Add(Translator->CompileInputPin(InputFalsePin))
154 Вызывает Translator->If(this, OutputVars, Condition, PathTrue, PathFalse, Outputs)
```

<a id="sym-385340"></a>

## UNiagaraNodeIf::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 157 · function

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeIf::GetNumericOutputTypeSelectionMode() const
```

AST · строки 157–160

```
159 Возвращает ENiagaraNumericOutputTypeSelectionMode::Largest
```

<a id="sym-385341"></a>

## UNiagaraNodeIf::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 163 · function

```
void UNiagaraNodeIf::ResolveNumerics(const UEdGraphSchema_Niagara * Schema,bool bSetInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

AST · строки 163–177

```
165 Объявляет — int32 VarStartIdx = 1;
166 Цикл — for (int32 i = 0; i < OutputVars.Num(); ++i)
169   Объявляет — TArray<UEdGraphPin*> InputPins;
170   Объявляет — TArray<UEdGraphPin*> OutputPins;
172   Вызывает InputPins.Add(Pins[i + VarStartIdx])
173   Вызывает InputPins.Add(Pins[i + VarStartIdx + OutputVars.Num()])
174   Вызывает OutputPins.Add(Pins[i + VarStartIdx + 2 * OutputVars.Num()])
175   Вызывает NumericResolutionByPins(Schema, InputPins, OutputPins, bSetInline, PinCache)
```

<a id="sym-385342"></a>

## UNiagaraNodeIf::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 179 · function

```
bool UNiagaraNodeIf::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

AST · строки 179–188

```
182 Если (InGraphPin->Direction == EGPD_Output)
184   Возвращает true
187 Возвращает false
```

<a id="sym-385343"></a>

## UNiagaraNodeIf::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 190 · function

```
bool UNiagaraNodeIf::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

AST · строки 190–195

```
192 Возвращает InType.GetScriptStruct() != nullptr && InType != FNiagaraTypeDefinition::GetGenericNumericDef() && !InType.IsInternalType()
```

<a id="sym-385344"></a>

## UNiagaraNodeIf::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 197 · function

```
bool UNiagaraNodeIf::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

AST · строки 197–206

```
199 Если (PinToChange->Direction == EGPD_Output)
201   Вызывает ChangeOutputType(PinToChange, NewType)
202   Возвращает true
205 Возвращает false
```

<a id="sym-385345"></a>

## UNiagaraNodeIf::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 208 · function

```
bool UNiagaraNodeIf::RefreshFromExternalChanges()
```

AST · строки 208–213

```
211 Вызывает ReallocatePins()
212 Возвращает true
```

<a id="sym-385346"></a>

## UNiagaraNodeIf::AddOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 215 · function

```
FGuid UNiagaraNodeIf::AddOutput(FNiagaraTypeDefinition Type,const FName & Name)
```

AST · строки 215–238

```
217 Объявляет — FPinGuidsForPath& NewPinGuidsForPath = PathAssociatedPinGuids.Add_GetRef(FPinGuidsForPath());
219 Объявляет — FNiagaraVariable NewOutput(Type, Name);
220 Вызывает OutputVars.Add(NewOutput)
221 Объявляет — FGuid Guid = FGuid::NewGuid();
222 Записывает в NewPinGuidsForPath.OutputPinGuid значение Guid
224 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
225 Объявляет — FGuid PinTrueGuid = FGuid::NewGuid();
226 Объявляет — UEdGraphPin* PinTrue = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Type), *(Name.ToString() + InputTruePinSuffix), PathAssociatedPinGuids.Num());
227 Записывает в PinTrue->PersistentGuid значение PinTrueGuid
228 Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(PinTrue)
229 Записывает в NewPinGuidsForPath.InputTruePinGuid значение PinTrueGuid
231 Объявляет — FGuid PinFalseGuid = FGuid::NewGuid();
232 Объявляет — UEdGraphPin* PinFalse = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Type), *(Name.ToString() + InputFalsePinSuffix), PathAssociatedPinGuids.Num() * 2);
233 Записывает в PinFalse->PersistentGuid значение PinFalseGuid
234 Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(PinFalse)
235 Записывает в NewPinGuidsForPath.InputFalsePinGuid значение PinFalseGuid
237 Возвращает Guid
```

<a id="sym-385347"></a>

## UNiagaraNodeIf::ChangeOutputType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 240 · function

```
void UNiagaraNodeIf::ChangeOutputType(UEdGraphPin * OutputPin,FNiagaraTypeDefinition TypeDefinition)
```

AST · строки 240–264

```
242 Цикл — for (int32 i = 0; i < PathAssociatedPinGuids.Num(); i++)
244   Объявляет — const FPinGuidsForPath& PinGuids = PathAssociatedPinGuids[i];
245   Если (PinGuids.OutputPinGuid == OutputPin->PersistentGuid)
247     Объявляет — TSet<FName> OutputNames;
248     Перебор — for (const FNiagaraVariable& Output : OutputVars)
250       Вызывает OutputNames.Add(Output.GetName())
252     Объявляет — FName OutputName = FNiagaraUtilities::GetUniqueName(*TypeDefinition.GetNameText().ToString(), OutputNames);
255     Записывает в OutputVars[i] значение FNiagaraVariable(TypeDefinition, OutputName)
256     Записывает в GetPinByPersistentGuid(PinGuids.InputTruePinGuid)->bOrphanedPin значение true
257     Записывает в GetPinByPersistentGuid(PinGuids.InputFalsePinGuid)->bOrphanedPin значение true
258     Записывает в OutputPin->bOrphanedPin значение true
260     Вызывает ReallocatePins(true)
261     Завершает вызов без значения
```

<a id="sym-385348"></a>

## UNiagaraNodeIf::GetPinByGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 266 · function

```
const UEdGraphPin * UNiagaraNodeIf::GetPinByGuid(const FGuid & InGuid) const
```

AST · строки 266–271

```
268 Объявляет — UEdGraphPin* FoundPin = *Pins.FindByPredicate([&InGuid](const UEdGraphPin* Pin) { return Pin->PersistentGuid == InGuid; });
269 Вызывает checkf(FoundPin != nullptr, TEXT("Failed to get pin by cached Guid!"))
270 Возвращает FoundPin
```

<a id="sym-385349"></a>

## UNiagaraNodeIf::GetPinByGuid::__anon787eec110202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 268 · function

```
UNiagaraNodeIf::GetPinByGuid::__anon787eec110202(const UEdGraphPin* Pin)
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [&InGuid]
268 Возвращает Pin->PersistentGuid == InGuid
```

<a id="sym-385350"></a>

## UNiagaraNodeIf::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 273 · function

```
void UNiagaraNodeIf::OnPinRemoved(UEdGraphPin * PinToRemove)
```

AST · строки 273–283

```
275 Объявляет — auto FindByOutputPinGuidPredicate = [=](const FPinGuidsForPath& PerPinGuidsForPath) { return PerPinGuidsForPath.OutputPinGuid == PinToRemove->PersistentGuid && PinToRemove->bOrphanedPin == false; };
276 Объявляет — int32 FoundIndex = PathAssociatedPinGuids.IndexOfByPredicate(FindByOutputPinGuidPredicate);
277 Если (FoundIndex != INDEX_NONE)
279   Вызывает OutputVars.RemoveAt(FoundIndex)
280   Вызывает PathAssociatedPinGuids.RemoveAt(FoundIndex)
282 Вызывает ReallocatePins()
```

<a id="sym-385351"></a>

## UNiagaraNodeIf::OnPinRemoved::__anon787eec110302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 275 · function

```
UNiagaraNodeIf::OnPinRemoved::__anon787eec110302(const FPinGuidsForPath& PerPinGuidsForPath)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [=]
275 Возвращает PerPinGuidsForPath.OutputPinGuid == PinToRemove->PersistentGuid && PinToRemove->bOrphanedPin == false
```

<a id="sym-385352"></a>

## UNiagaraNodeIf::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 285 · function

```
void UNiagaraNodeIf::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 285–304

```
287 Вызывает Super::OnNewTypedPinAdded(NewPin)
289 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
290 Объявляет — FNiagaraTypeDefinition OutputType = Schema->PinToTypeDefinition(NewPin);
292 Объявляет — TSet<FName> OutputNames;
293 Перебор — for (const FNiagaraVariable& Output : OutputVars)
295   Вызывает OutputNames.Add(Output.GetName())
297 Объявляет — FName OutputName = FNiagaraUtilities::GetUniqueName(*OutputType.GetNameText().ToString(), OutputNames);
299 Объявляет — FGuid Guid = AddOutput(OutputType, OutputName);
302 Записывает в NewPin->PinName значение OutputName
303 Записывает в NewPin->PersistentGuid значение Guid
```

<a id="sym-385353"></a>

## UNiagaraNodeIf::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 306 · function

```
void UNiagaraNodeIf::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

AST · строки 306–324

```
308 Объявляет — auto FindByOutputPinGuidPredicate = [=](const FPinGuidsForPath& PerPinGuidsForPath) { return PerPinGuidsForPath.OutputPinGuid == RenamedPin->PersistentGuid; };
309 Объявляет — int32 FoundIndex = PathAssociatedPinGuids.IndexOfByPredicate(FindByOutputPinGuidPredicate);
310 Если (FoundIndex != INDEX_NONE)
312   Объявляет — TSet<FName> OutputNames;
313   Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
315     Если (FoundIndex != Index)
317       Вызывает OutputNames.Add(OutputVars[Index].GetName())
320   Объявляет — const FName OutputName = FNiagaraUtilities::GetUniqueName(RenamedPin->PinName, OutputNames);
321   Вызывает OutputVars[FoundIndex].SetName(OutputName)
323 Вызывает ReallocatePins()
```

<a id="sym-385354"></a>

## UNiagaraNodeIf::OnPinRenamed::__anon787eec110402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 308 · function

```
UNiagaraNodeIf::OnPinRenamed::__anon787eec110402(const FPinGuidsForPath& PerPinGuidsForPath)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [=]
308 Возвращает PerPinGuidsForPath.OutputPinGuid == RenamedPin->PersistentGuid
```

<a id="sym-385355"></a>

## UNiagaraNodeIf::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 326 · function

```
bool UNiagaraNodeIf::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 326–329

```
328 Возвращает Super::CanRenamePin(Pin) && Pin->Direction == EGPD_Output
```

<a id="sym-385356"></a>

## UNiagaraNodeIf::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 331 · function

```
bool UNiagaraNodeIf::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 331–334

```
333 Возвращает Super::CanRemovePin(Pin) && Pin->Direction == EGPD_Output
```

<a id="sym-385357"></a>

## UNiagaraNodeIf::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 337 · function

```
FText UNiagaraNodeIf::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "IfDesc", "If Condition is true, the output value will be the True pin, otherwise output will be the False pin.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает LOCTEXT("IfDesc", "If Condition is true, the output value will be the True pin, otherwise output will be the False pin.")
```

<a id="sym-385358"></a>

## UNiagaraNodeIf::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.cpp, строка 342 · function

```
FText UNiagaraNodeIf::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "IfTitle", "If". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает LOCTEXT("IfTitle", "If")
```

<a id="sym-385359"></a>

## FPinGuidsForPath::FPinGuidsForPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 13 · function

```
GENERATED_USTRUCT_BODY () FPinGuidsForPath::FPinGuidsForPath()
```

AST · строки 13–18

```
14 Инициализирует — : OutputPinGuid(FGuid()) , InputTruePinGuid(FGuid()) , InputFalsePinGuid(FGuid())
17 Пустое тело функции.
```

<a id="sym-385360"></a>

## FPinGuidsForPath::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 20 · function

```
bool FPinGuidsForPath::IsValid() const
```

AST · строки 20–23

```
22 Возвращает OutputPinGuid.IsValid() && InputTruePinGuid.IsValid() && InputFalsePinGuid.IsValid()
```

<a id="sym-385361"></a>

## UNiagaraNodeIf::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 53 · prototype

```
void UNiagaraNodeIf::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385334)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-385362"></a>

## UNiagaraNodeIf::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 54 · prototype

```
void UNiagaraNodeIf::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385335)

<a id="sym-385363"></a>

## UNiagaraNodeIf::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 58 · prototype

```
void UNiagaraNodeIf::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385338)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385364"></a>

## UNiagaraNodeIf::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 59 · prototype

```
FText UNiagaraNodeIf::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385357)

<a id="sym-385365"></a>

## UNiagaraNodeIf::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 60 · prototype

```
FText UNiagaraNodeIf::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385358)

<a id="sym-385366"></a>

## UNiagaraNodeIf::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 64 · prototype

```
void UNiagaraNodeIf::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385339)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-385367"></a>

## UNiagaraNodeIf::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 65 · prototype

```
bool UNiagaraNodeIf::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385345)

<a id="sym-385368"></a>

## UNiagaraNodeIf::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 66 · prototype

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeIf::GetNumericOutputTypeSelectionMode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385340)

<a id="sym-385369"></a>

## UNiagaraNodeIf::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 67 · prototype

```
void UNiagaraNodeIf::ResolveNumerics(const UEdGraphSchema_Niagara * Schema,bool bSetInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

[Разбор связанной реализации](symbols-0386.md#sym-385341)

<a id="sym-385370"></a>

## UNiagaraNodeIf::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 68 · prototype

```
bool UNiagaraNodeIf::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385342)

<a id="sym-385371"></a>

## UNiagaraNodeIf::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 69 · prototype

```
bool UNiagaraNodeIf::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385343)

<a id="sym-385372"></a>

## UNiagaraNodeIf::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 70 · prototype

```
bool UNiagaraNodeIf::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385344)

<a id="sym-385373"></a>

## UNiagaraNodeIf::AddOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 76 · prototype

```
FGuid UNiagaraNodeIf::AddOutput(FNiagaraTypeDefinition Type,const FName & Name)
```

[Разбор связанной реализации](symbols-0386.md#sym-385346)

Комментарий исходника

```
Helper function to create a variable to add to the OutputVars and FGuid to add to PathAssociatedPinGuids.
```

<a id="sym-385374"></a>

## UNiagaraNodeIf::ChangeOutputType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 77 · prototype

```
void UNiagaraNodeIf::ChangeOutputType(UEdGraphPin * OutputPin,FNiagaraTypeDefinition TypeDefinition)
```

[Разбор связанной реализации](symbols-0386.md#sym-385347)

<a id="sym-385375"></a>

## UNiagaraNodeIf::GetPinByGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 80 · prototype

```
const UEdGraphPin * UNiagaraNodeIf::GetPinByGuid(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385348)

Комментарий исходника

```
Helper to get a pin in the pins list by GUID
```

<a id="sym-385376"></a>

## UNiagaraNodeIf::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 83 · prototype

```
void UNiagaraNodeIf::OnPinRemoved(UEdGraphPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0386.md#sym-385350)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385377"></a>

## UNiagaraNodeIf::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 87 · prototype

```
void UNiagaraNodeIf::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385352)

Комментарий исходника

```
~ Begin UNiagaraNodeWithDynamicPins Interface
```

<a id="sym-385378"></a>

## UNiagaraNodeIf::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 88 · prototype

```
void UNiagaraNodeIf::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385353)

<a id="sym-385379"></a>

## UNiagaraNodeIf::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 89 · prototype

```
bool UNiagaraNodeIf::CanRenamePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385355)

<a id="sym-385380"></a>

## UNiagaraNodeIf::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 90 · prototype

```
bool UNiagaraNodeIf::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385356)

<a id="sym-385381"></a>

## UNiagaraNodeIf::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 91 · function

```
bool UNiagaraNodeIf::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-385382"></a>

## UNiagaraNodeIf::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeIf.h, строка 92 · prototype

```
bool UNiagaraNodeIf::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385337)

<a id="sym-385383"></a>

## UNiagaraNodeInput::UNiagaraNodeInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 24 · function

```
UNiagaraNodeInput::UNiagaraNodeInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–32

```
25 Инициализирует — : Super(ObjectInitializer) , Usage(ENiagaraInputNodeUsage::Parameter) , CallSortPriority(0) , DataInterface(nullptr) , ObjectAsset(nullptr)
31 Записывает в bCanRenameNode значение true
```

<a id="sym-385384"></a>

## UNiagaraNodeInput::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 34 · function

```
void UNiagaraNodeInput::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 34–70

```
36 Если (PropertyChangedEvent.Property != nullptr)
38   Объявляет — UClass* Class = Input.GetType().GetClass();
40   Если (DataInterface)
42     Если (!IsDataInterface() || DataInterface->GetClass() != Class)
46       Записывает в DataInterface значение nullptr
48     Иначе
51       Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(UNiagaraNodeInput, Input))
53         Вызывает DataInterface->Rename(*Input.GetName().ToString())
58   Если (ObjectAsset)
60     Если (!IsObjectAsset() || ObjectAsset->GetClass() != Class)
62       Записывает в ObjectAsset значение nullptr
66   Вызывает ReallocatePins()
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-385385"></a>

## UNiagaraNodeInput::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 72 · function

```
void UNiagaraNodeInput::PostLoad()
```

AST · строки 72–87

```
74 Вызывает Super::PostLoad()
76 Если (DataInterface != nullptr)
78   Вызывает DataInterface->ConditionalPostLoad()
79   Вызывает DataInterface->OnChanged().AddUObject(this, &UNiagaraNodeInput::DataInterfaceChanged)
81 Если (ObjectAsset != nullptr)
83   Вызывает ObjectAsset->ConditionalPostLoad()
86 Вызывает ValidateDataInterface()
```

<a id="sym-385386"></a>

## UNiagaraNodeInput::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 89 · function

```
void UNiagaraNodeInput::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 89–127

```
91 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
93   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
94   Завершает вызов без значения
97 Если (Input.GetType() == FNiagaraTypeDefinition::GetParameterMapDef())
99   Объявляет — int32 ParamMapIdx = OutHistory.FindMatchingParameterMapFromContextInputs(Input);
101   Если (ParamMapIdx == INDEX_NONE && Usage != ENiagaraInputNodeUsage::TranslatorConstant)
103     Записывает в ParamMapIdx значение OutHistory.CreateParameterMap()
105   Иначе
105     Если (ParamMapIdx == INDEX_NONE && OutHistory.Histories.Num() != 0)
107       Записывает в ParamMapIdx значение 0
110   Если (ParamMapIdx != INDEX_NONE)
112     Объявляет — uint32 NodeIdx = OutHistory.BeginNodeVisitation(ParamMapIdx, this);
113     Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
115     Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, GetOutputPin(0))
118 Иначе
118   Если (Input.GetType().IsStatic())
120     Объявляет — int32 ConstantIdx = OutHistory.FindMatchingStaticFromContextInputs(Input);
122     Если (ConstantIdx != INDEX_NONE)
124       Вызывает OutHistory.RegisterConstantPin(ConstantIdx, GetOutputPin(0))
```

<a id="sym-385387"></a>

## UNiagaraNodeInput::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 129 · function

```
void UNiagaraNodeInput::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

AST · строки 129–139

```
131 Если (Usage == ENiagaraInputNodeUsage::TranslatorConstant && Input == TRANSLATOR_PARAM_CALL_ID)
133   Объявляет — static const FName NAME_ScriptUsage = TEXT("ScriptUsage");
137   Вызывает InOutFunctionAliasContext.AddPermutationIdentifier(NAME_ScriptUsage, FString::FormatAsNumber(static_cast<uint8>(InOutFunctionAliasContext.ScriptUsage)))
```

<a id="sym-385388"></a>

## UNiagaraNodeInput::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 142 · function

```
void UNiagaraNodeInput::AllocateDefaultPins()
```

AST · строки 142–169

```
144 Объявляет — const FNiagaraTypeDefinition& InputType = Input.GetType();
146 Если (InputType.IsDataInterface())
148   Если (DataInterface == nullptr)
150     Объявляет — const EObjectFlags DataInterfaceObjectFlags = UNiagaraDataInterface::BuildObjectFlagsForOwner(this, RF_Transactional);
151     Записывает в DataInterface значение NewObject<UNiagaraDataInterface>(this, InputType.GetClass(), NAME_None, DataInterfaceObjectFlags)
155 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
158 Объявляет — UNiagaraScript* OwnerScript = GetTypedOuter<UNiagaraScript>();
159 Если (OwnerScript)
161   Если ((!IsRequired() && IsExposed()) && !IsDataInterface() && !IsObjectAsset() && Usage == ENiagaraInputNodeUsage::Parameter && (OwnerScript->IsStandaloneScript()))
163     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Input.GetType()), TEXT("Default"));
164     Записывает в NewPin->bDefaultValueIsIgnored значение true
168 Вызывает CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Input.GetType()), TEXT("Input"))
```

<a id="sym-385389"></a>

## UNiagaraNodeInput::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 171 · function

```
FText UNiagaraNodeInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 171–174

```
173 Возвращает FText::FromName(Input.GetName())
```

<a id="sym-385390"></a>

## UNiagaraNodeInput::GenerateNewSortPriority

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 176 · function

```
int32 UNiagaraNodeInput::GenerateNewSortPriority(const UNiagaraGraph * Graph,FName & ProposedName,ENiagaraInputNodeUsage Usage)
```

AST · строки 176–193

```
178 Объявляет — int32 HighestSortOrder = -1;
180 Если (Usage == ENiagaraInputNodeUsage::Parameter && Graph != nullptr)
182   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
183   Вызывает Graph->GetNodesOfClass(InputNodes)
184   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
186     Если (InputNode->Usage == Usage && InputNode->CallSortPriority > HighestSortOrder)
188       Записывает в HighestSortOrder значение InputNode->CallSortPriority
192 Возвращает HighestSortOrder + 1
```

<a id="sym-385391"></a>

## UNiagaraNodeInput::GenerateUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 195 · function

```
FName UNiagaraNodeInput::GenerateUniqueName(const UNiagaraGraph * Graph,FName & ProposedName,ENiagaraInputNodeUsage Usage)
```

AST · строки 195–225

```
197 Вызывает check(Usage != ENiagaraInputNodeUsage::SystemConstant && Usage != ENiagaraInputNodeUsage::Undefined)
198 Объявляет — TSet<FName> InputNames;
199 Если (Usage == ENiagaraInputNodeUsage::Parameter && Graph != nullptr)
201   Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
202   Вызывает Graph->GetNodesOfClass(InputNodes)
203   Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
205     Если (InputNode->Usage == Usage)
207       Вызывает InputNames.Add(InputNode->Input.GetName())
211 Иначе
211   Если (Usage == ENiagaraInputNodeUsage::Attribute && Graph != nullptr)
213     Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
214     Вызывает Graph->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
215     Перебор — for (UNiagaraNodeOutput* Node : OutputNodes)
217       Перебор — for (const FNiagaraVariable& Output : Node->Outputs)
219         Вызывает InputNames.Add(Output.GetName())
224 Возвращает FNiagaraUtilities::GetUniqueName(ProposedName, FNiagaraEditorUtilities::GetSystemConstantNames().Union(InputNames))
```

<a id="sym-385392"></a>

## UNiagaraNodeInput::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 227 · function

```
void UNiagaraNodeInput::OnRenameNode(const FString & NewName)
```

AST · строки 227–260

```
229 Объявляет — UNiagaraGraph* Graph = CastChecked<UNiagaraGraph>(GetGraph());
230 Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
231 Вызывает Graph->GetNodesOfClass<UNiagaraNodeInput>(InputNodes)
233 Объявляет — TArray<UNiagaraNodeInput*> AffectedNodes;
234 Вызывает AffectedNodes.Add(this)
235 Перебор — for (UNiagaraNodeInput* Node : InputNodes)
237   Если (Node == this || Node == nullptr)
239     Переходит к следующей итерации — continue;
242   Объявляет — bool bNeedsSync = Node->ReferencesSameInput(this);
243   Если (bNeedsSync)
245     Вызывает AffectedNodes.Add(Node)
249 Перебор — for (UNiagaraNodeInput* Node : AffectedNodes)
251   Вызывает Node->Modify()
252   Вызывает Node->Input.SetName(FName(*NewName))
253   Если ( DataInterface )
255     Вызывает DataInterface->Rename(*NewName)
257   Вызывает Node->ReallocatePins(false)
258   Вызывает Node->MarkNodeRequiresSynchronization("Input renamed", true)
```

<a id="sym-385393"></a>

## UNiagaraNodeInput::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 262 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeInput::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphNodeInput, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает SNew(SNiagaraGraphNodeInput, this)
```

<a id="sym-385394"></a>

## UNiagaraNodeInput::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 267 · function

```
FLinearColor UNiagaraNodeInput::GetNodeTitleColor() const
```

AST · строки 267–286

```
269 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
270 Выбор ветви — switch (Usage)
272   Ветка ENiagaraInputNodeUsage::Parameter
273     Возвращает Schema->NodeTitleColor_Constant
274   Ветка ENiagaraInputNodeUsage::SystemConstant
275     Возвращает Schema->NodeTitleColor_SystemConstant
276   Ветка ENiagaraInputNodeUsage::Attribute
277     Возвращает Schema->NodeTitleColor_Attribute
278   Ветка ENiagaraInputNodeUsage::TranslatorConstant
279     Возвращает Schema->NodeTitleColor_TranslatorConstant
280   Ветка ENiagaraInputNodeUsage::RapidIterationParameter
281     Возвращает Schema->NodeTitleColor_RapidIteration
282   Ветка default
284     Возвращает FLinearColor::Black
```

<a id="sym-385395"></a>

## UNiagaraNodeInput::ReferencesSameInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 288 · function

```
bool UNiagaraNodeInput::ReferencesSameInput(UNiagaraNodeInput * Other) const
```

AST · строки 288–308

```
290 Если (this == Other)
292   Возвращает true
295 Если (Other == nullptr)
297   Возвращает false
300 Если (Usage == Other->Usage)
302   Если (Input.GetName() == Other->Input.GetName())
304     Возвращает true
307 Возвращает false
```

<a id="sym-385396"></a>

## UNiagaraNodeInput::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 311 · function

```
void UNiagaraNodeInput::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 311–375

```
313 Объявляет — UEdGraphPin* OutputPin = GetOutputPin(0);
314 Если (FromPin != nullptr && OutputPin && OutputPin->PinType == FromPin->PinType)
316   Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
317   Вызывает check(Schema)
319   Если (Usage == ENiagaraInputNodeUsage::Parameter)
321     Объявляет — TArray<UNiagaraNodeInput*> InputNodes;
322     Вызывает GetGraph()->GetNodesOfClass(InputNodes)
323     Объявляет — int32 NumMatches = 0;
324     Объявляет — int32 HighestSortPriority = -1;
325     Перебор — for (UNiagaraNodeInput* InputNode : InputNodes)
327       Если (InputNode == nullptr)
329         Переходит к следующей итерации — continue;
332       Если (InputNode != this && InputNode->Usage == ENiagaraInputNodeUsage::Parameter)
334         Если (ReferencesSameInput(InputNode))
336           Операция — NumMatches++
338           Вызывает check(InputNode->Input.GetName() == this->Input.GetName())
339           Вызывает check(InputNode->ExposureOptions.bCanAutoBind == this->ExposureOptions.bCanAutoBind)
340           Вызывает check(InputNode->ExposureOptions.bExposed == this->ExposureOptions.bExposed)
341           Вызывает check(InputNode->ExposureOptions.bHidden == this->ExposureOptions.bHidden)
342           Вызывает check(InputNode->ExposureOptions.bRequired == this->ExposureOptions.bRequired)
343           Вызывает check(InputNode->DataInterface == this->DataInterface)
344           Вызывает check(InputNode->ObjectAsset == this->ObjectAsset)
347         Если (InputNode->CallSortPriority > HighestSortPriority)
349           Записывает в HighestSortPriority значение InputNode->CallSortPriority
354     Объявляет — FName CandidateName = Input.GetName();
355     Объявляет — FNiagaraTypeDefinition Type = Input.GetType();
356     Если (Type == FNiagaraTypeDefinition::GetGenericNumericDef())
359       Записывает в Type значение Schema->PinToTypeDefinition(FromPin)
362     Записывает в CallSortPriority значение HighestSortPriority + 1
363     Вызывает ReallocatePins()
366   Объявляет — FPinCollectorArray OutPins;
367   Вызывает GetOutputPins(OutPins)
368   Вызывает check(OutPins.Num() == 1 && OutPins[0] != NULL)
370   Если (GetSchema()->TryCreateConnection(FromPin, OutPins[0]))
372     Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
```

<a id="sym-385397"></a>

## UNiagaraNodeInput::NotifyInputTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 377 · function

```
void UNiagaraNodeInput::NotifyInputTypeChanged()
```

Передаёт управление ReallocatePins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает ReallocatePins()
```

<a id="sym-385398"></a>

## UNiagaraNodeInput::NotifyExposureOptionsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 383 · function

```
void UNiagaraNodeInput::NotifyExposureOptionsChanged()
```

Передаёт управление ReallocatePins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает ReallocatePins()
```

<a id="sym-385399"></a>

## UNiagaraNodeInput::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 388 · function

```
void UNiagaraNodeInput::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 388–467

```
390 Если (!IsNodeEnabled())
392   Вызывает Outputs.Add(INDEX_NONE)
393   Завершает вызов без значения
396 Если (Input.GetType() == FNiagaraTypeDefinition::GetGenericNumericDef())
398   Вызывает Outputs.Add(INDEX_NONE)
399   Вызывает Translator->Error(LOCTEXT("InvalidPinType", "Numeric types should be able to be inferred from use by this phase of compilation."), this, nullptr)
400   Завершает вызов без значения
403 Объявляет — int32 FunctionParam = INDEX_NONE;
404 Если (IsExposed() && Translator->GetFunctionParameter(Input, FunctionParam))
407   Если (FunctionParam == INDEX_NONE)
409     Объявляет — FPinCollectorArray InputPins;
410     Вызывает GetInputPins(InputPins)
411     Объявляет — int32 Default = InputPins.Num() > 0 ? Translator->CompileInputPin(InputPins[0]) : INDEX_NONE;
412     Если (Default == INDEX_NONE)
415       Если (Usage == ENiagaraInputNodeUsage::Parameter)
417         Если ( IsDataInterface() )
419           Если (ensure(DataInterface != nullptr))
421             Вызывает Outputs.Add(Translator->RegisterDataInterface(Input, DataInterface, false, false))
422             Завершает вызов без значения
425         Иначе
425           Если ( IsObjectAsset() )
427             Вызывает Outputs.Add(Translator->RegisterUObject(Input, ObjectAsset, false))
428             Завершает вызов без значения
431       Записывает в Default значение Translator->GetConstant(Input)
433     Вызывает Outputs.Add(Default)
434     Завершает вызов без значения
438 Выбор ветви — switch (Usage)
440   Ветка ENiagaraInputNodeUsage::Parameter
441     Если (IsDataInterface())
443       Вызывает Outputs.Add(Translator->RegisterDataInterface(Input, DataInterface, false, false))
444       Выходит из ближайшего цикла или switch — break;
446     Иначе
446       Если ( IsObjectAsset() )
448         Вызывает Outputs.Add(Translator->RegisterUObject(Input, ObjectAsset, false))
449         Выходит из ближайшего цикла или switch — break;
451       Иначе
453         Вызывает Outputs.Add(Translator->GetParameter(Input))
454         Выходит из ближайшего цикла или switch — break;
456   Ветка ENiagaraInputNodeUsage::SystemConstant
457     Вызывает Outputs.Add(Translator->GetParameter(Input))
457     Выходит из ближайшего цикла или switch — break;
458   Ветка ENiagaraInputNodeUsage::Attribute
459     Вызывает Outputs.Add(Translator->GetAttribute(Input))
459     Выходит из ближайшего цикла или switch — break;
460   Ветка ENiagaraInputNodeUsage::TranslatorConstant
461     Вызывает Outputs.Add(Translator->GetParameter(Input))
461     Выходит из ближайшего цикла или switch — break;
462   Ветка ENiagaraInputNodeUsage::RapidIterationParameter
463     Вызывает Outputs.Add(Translator->GetRapidIterationParameter(Input))
463     Выходит из ближайшего цикла или switch — break;
464   Ветка default
465     Вызывает check(false)
```

<a id="sym-385400"></a>

## UNiagaraNodeInput::SortNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 469 · function

```
void UNiagaraNodeInput::SortNodes(TArray<UNiagaraNodeInput * > & InOutNodes)
```

AST · строки 469–488

```
471 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraEditor_UNiagaraNodeInput_SortNodes)
473 Объявляет — auto SortVars = [](UNiagaraNodeInput& A, UNiagaraNodeInput& B) { if (A.CallSortPriority < B.CallSortPriority) { return true; } else if (A.CallSortPriority > B.CallSortPriority) { return false; } //If equal priority, sort lexicographically. return A.Input.GetName().ToString() < B.Input.GetName().ToString(); };
487 Вызывает InOutNodes.Sort(SortVars)
```

<a id="sym-385401"></a>

## UNiagaraNodeInput::SortNodes::__anon75e5cf920102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 474 · function

```
UNiagaraNodeInput::SortNodes::__anon75e5cf920102(UNiagaraNodeInput& A, UNiagaraNodeInput& B)
```

Лямбда AST · строки 474–486

```
473 Захват лямбды — []
475 Если (A.CallSortPriority < B.CallSortPriority)
477   Возвращает true
479 Иначе
479   Если (A.CallSortPriority > B.CallSortPriority)
481     Возвращает false
485 Возвращает A.Input.GetName().ToString() < B.Input.GetName().ToString()
```

<a id="sym-385402"></a>

## UNiagaraNodeInput::IsDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 490 · function

```
bool UNiagaraNodeInput::IsDataInterface() const
```

Возвращает результат Input.IsDataInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает Input.IsDataInterface()
```

<a id="sym-385403"></a>

## UNiagaraNodeInput::IsObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 495 · function

```
bool UNiagaraNodeInput::IsObjectAsset() const
```

Возвращает результат Input.IsUObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает Input.IsUObject()
```

<a id="sym-385404"></a>

## UNiagaraNodeInput::GetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 500 · function

```
UNiagaraDataInterface * UNiagaraNodeInput::GetDataInterface() const
```

AST · строки 500–503

```
502 Возвращает Cast<UNiagaraDataInterface>(DataInterface)
```

<a id="sym-385405"></a>

## UNiagaraNodeInput::SetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 505 · function

```
void UNiagaraNodeInput::SetDataInterface(UNiagaraDataInterface * InDataInterface)
```

AST · строки 505–520

```
507 Объявляет — UNiagaraDataInterface* OldDataInterface = GetDataInterface();
508 Если (OldDataInterface != nullptr)
510   Вызывает OldDataInterface->OnChanged().RemoveAll(this)
512 Записывает в DataInterface значение InDataInterface
513 Если (InDataInterface != nullptr)
515   Вызывает InDataInterface->OnChanged().AddUObject(this, &UNiagaraNodeInput::DataInterfaceChanged)
518 Вызывает ValidateDataInterface()
519 Вызывает DataInterfaceChanged()
```

<a id="sym-385406"></a>

## UNiagaraNodeInput::GetObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 522 · function

```
TObjectPtr<UObject> UNiagaraNodeInput::GetObjectAsset() const
```

AST · строки 522–525

```
524 Возвращает ObjectAsset
```

<a id="sym-385407"></a>

## UNiagaraNodeInput::SetObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 527 · function

```
void UNiagaraNodeInput::SetObjectAsset(TObjectPtr<UObject> InObject)
```

Выполняет присваивание ObjectAsset из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 527–530

```
529 Записывает в ObjectAsset значение InObject
```

<a id="sym-385408"></a>

## UNiagaraNodeInput::DataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 532 · function

```
void UNiagaraNodeInput::DataInterfaceChanged()
```

AST · строки 532–541

```
536 Объявляет — UNiagaraGraph* NiagaraGraph = Cast<UNiagaraGraph>(GetGraph());
537 Если (NiagaraGraph != nullptr)
539   Вызывает NiagaraGraph->NotifyGraphDataInterfaceChanged()
```

<a id="sym-385409"></a>

## UNiagaraNodeInput::ValidateDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeInput.cpp, строка 543 · function

```
void UNiagaraNodeInput::ValidateDataInterface()
```

AST · строки 543–552

```
545 Если (DataInterface != nullptr && DataInterface->GetClass()->GetMetaData("DevelopmentStatus") == TEXT("Experimental"))
548   Записывает в UEdGraphNode::bHasCompilerMessage значение true
549   Записывает в UEdGraphNode::ErrorType значение EMessageSeverity::Info
550   Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("DataInterfaceExperimental", "This data interface is marked as experimental, use with care!")
```

<a id="sym-385410"></a>

## UNiagaraNodeOp::UNiagaraNodeOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 15 · function

```
UNiagaraNodeOp::UNiagaraNodeOp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer), bAllStatic(false)
17 Пустое тело функции.
```

<a id="sym-385411"></a>

## UNiagaraNodeOp::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 20 · function

```
void UNiagaraNodeOp::AllocateDefaultPins()
```

AST · строки 20–75

```
22 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
24 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
25 Если (!OpInfo)
27   Завершает вызов без значения
31 Цикл — for (int32 SrcIndex = 0; SrcIndex < OpInfo->Inputs.Num(); ++SrcIndex)
33   Объявляет — const FNiagaraOpInOutInfo& InOutInfo = OpInfo->Inputs[SrcIndex];
34   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(InOutInfo.DataType), *InOutInfo.Name.ToString());
35   Вызывает check(Pin)
37   Если (InOutInfo.FriendlyName.IsEmpty() == false)
39     Записывает в Pin->PinFriendlyName значение InOutInfo.FriendlyName
42   Записывает в Pin->bDefaultValueIsIgnored значение false
43   Записывает в Pin->bDefaultValueIsReadOnly значение false
44   Записывает в Pin->bNotConnectable значение false
45   Записывает в Pin->DefaultValue значение InOutInfo.Default
46   Записывает в Pin->AutogeneratedDefaultValue значение InOutInfo.Default
47   Записывает в Pin->PinToolTip значение InOutInfo.Description.ToString()
51 Цикл — for (int32 SrcIndex = 0; SrcIndex < AddedPins.Num(); ++SrcIndex)
53   Объявляет — FAddedPinData& OldPinData = AddedPins[SrcIndex];
54   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, OldPinData.PinType, OldPinData.PinName);
55   Вызывает check(Pin)
56   Записывает в Pin->bDefaultValueIsIgnored значение false
57   Записывает в Pin->bDefaultValueIsReadOnly значение false
58   Записывает в Pin->bNotConnectable значение false
62 Цикл — for (int32 OutIdx = 0; OutIdx < OpInfo->Outputs.Num(); ++OutIdx)
64   Объявляет — const FNiagaraOpInOutInfo& InOutInfo = OpInfo->Outputs[OutIdx];
65   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(InOutInfo.DataType), *InOutInfo.Name.ToString());
66   Вызывает check(Pin)
67   Записывает в Pin->PinToolTip значение InOutInfo.Description.ToString()
70 Если (OpInfo->bSupportsAddedInputs)
72   Вызывает CreateAddPin(EGPD_Input)
```

<a id="sym-385412"></a>

## UNiagaraNodeOp::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 77 · function

```
FText UNiagaraNodeOp::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 77–94

```
79 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
80 Если (!OpInfo)
82   Объявляет — FString Strn = "Unknown";
83   Возвращает FText::FromString(Strn)
86 Если (OpInfo && OpInfo->StaticVariableResolveFunction.IsBound() && OpInfo->bSupportsStaticResolution && bAllStatic)
88   Объявляет — FFormatNamedArguments Args;
89   Вызывает Args.Add(TEXT("OpName"), OpInfo->FriendlyName)
90   Объявляет — FText Format = LOCTEXT("OpNodeNameStatic", "{OpName} (Static)");
91   Возвращает FText::Format(Format, Args)
93 Возвращает OpInfo->FriendlyName
```

<a id="sym-385413"></a>

## UNiagaraNodeOp::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 96 · function

```
FText UNiagaraNodeOp::GetTooltipText() const
```

AST · строки 96–113

```
98 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
99 Если (!OpInfo)
101   Объявляет — FString Strn = "Unknown";
102   Возвращает FText::FromString(Strn)
105 Если (OpInfo && OpInfo->StaticVariableResolveFunction.IsBound() && OpInfo->bSupportsStaticResolution && bAllStatic)
107   Объявляет — FFormatNamedArguments Args;
108   Вызывает Args.Add(TEXT("OpDesc"), OpInfo->Description)
109   Объявляет — FText Format = LOCTEXT("OpNodeDescStatic", "{OpDesc}\r\n(To convert into a static version, connect all input pins to other static pins.)");
110   Возвращает FText::Format(Format, Args)
112 Возвращает OpInfo->Description
```

<a id="sym-385414"></a>

## UNiagaraNodeOp::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 115 · function

```
FLinearColor UNiagaraNodeOp::GetNodeTitleColor() const
```

AST · строки 115–118

```
117 Возвращает GetDefault<UGraphEditorSettings>()->FunctionCallNodeTitleColor
```

<a id="sym-385415"></a>

## UNiagaraNodeOp::PinTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 120 · function

```
void UNiagaraNodeOp::PinTypeChanged(UEdGraphPin * Pin)
```

AST · строки 120–134

```
122 Объявляет — FName PinName = Pin->PinName;
124 Перебор — for(FAddedPinData& AddedPinData : AddedPins)
126   Если (AddedPinData.PinName == PinName)
128     Записывает в AddedPinData.PinType значение Pin->PinType
129     Выходит из ближайшего цикла или switch — break;
133 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-385416"></a>

## UNiagaraNodeOp::OnPostSynchronizationInReallocatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 136 · function

```
void UNiagaraNodeOp::OnPostSynchronizationInReallocatePins()
```

AST · строки 136–157

```
138 Объявляет — FPinCollectorArray InputPins;
139 Вызывает GetInputPins(InputPins)
141 Объявляет — bool bOutputPinsNeedUpdate = false;
142 Цикл — for (int32 i = 0; i < InputPins.Num(); ++i)
144   Объявляет — UEdGraphPin* Pin = InputPins[i];
146   Объявляет — FEdGraphPinType StartType = Pin->PinType;
147   Вызывает HandleStaticInputPinUpgrade(Pin)
150   Если (StartType != Pin->PinType)
152     Записывает в bOutputPinsNeedUpdate значение true
156 Вызывает HandleStaticOutputPinUpgrade()
```

<a id="sym-385417"></a>

## UNiagaraNodeOp::ResolveCustomNumericType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 159 · function

```
FNiagaraTypeDefinition UNiagaraNodeOp::ResolveCustomNumericType(const TArray<FNiagaraTypeDefinition> & NonNumericInputs) const
```

AST · строки 159–168

```
161 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
162 Если (OpInfo && OpInfo->CustomNumericResolveFunction.IsBound())
164   Возвращает OpInfo->CustomNumericResolveFunction.Execute(NonNumericInputs)
167 Возвращает FNiagaraTypeDefinition::GetGenericNumericDef()
```

<a id="sym-385418"></a>

## UNiagaraNodeOp::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 171 · function

```
void UNiagaraNodeOp::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 171–233

```
173 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
174 Если (!OpInfo)
176   Объявляет — FFormatNamedArguments Args;
177   Вызывает Args.Add(TEXT("OpName"), FText::FromName(OpName))
178   Объявляет — FText Format = LOCTEXT("Unknown opcode", "Unknown opcode on {OpName} node.");
179   Вызывает Translator->Error(FText::Format(Format, Args), this, nullptr)
180   Завершает вызов без значения
183 Объявляет — int32 NumInputs = OpInfo->bSupportsAddedInputs ? Pins.Num() : OpInfo->Inputs.Num();
184 Объявляет — int32 NumOutputs = OpInfo->Outputs.Num();
186 Объявляет — TArray<int32> Inputs;
187 Объявляет — bool bError = false;
188 Цикл — for (int32 i = 0; i < NumInputs; ++i)
190   Объявляет — UEdGraphPin *Pin = Pins[i];
191   Если (Pin->Direction != EGPD_Input || IsAddPin(Pin))
193     Переходит к следующей итерации — continue;
195   Объявляет — int32 CompiledInput = Translator->CompileInputPin(Pin);
196   Если (CompiledInput == INDEX_NONE)
198     Записывает в bError значение true
199     Объявляет — FFormatNamedArguments Args;
200     Вызывает Args.Add(TEXT("OpName"), GetNodeTitle(ENodeTitleType::FullTitle))
201     Объявляет — FText Format = LOCTEXT("InputErrorFormat", "Error compiling input on {OpName} node.");
202     Вызывает Translator->Error(FText::Format(Format, Args), this, Pin)
204   Иначе
204     Если (i < OpInfo->Inputs.Num() && OpInfo->Inputs[i].DataType == FNiagaraTypeDefinition::GetGenericNumericDef())
210       Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
211       Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(Pin);
212       Если (TypeDef.IsFloatPrimitive() && !OpInfo->bNumericsCanBeFloats)
214         Записывает в bError значение true
215         Объявляет — FFormatNamedArguments Args;
216         Вызывает Args.Add(TEXT("OpName"), GetNodeTitle(ENodeTitleType::FullTitle))
217         Объявляет — FText Format = LOCTEXT("InputTypeErrorFormatFloat", "The {OpName} node cannot have float based numeric input pins.");
218         Вызывает Translator->Error(FText::Format(Format, Args), this, Pin)
220       Иначе
220         Если (!TypeDef.IsFloatPrimitive() && !OpInfo->bNumericsCanBeIntegers)
222           Записывает в bError значение true
223           Объявляет — FFormatNamedArguments Args;
224           Вызывает Args.Add(TEXT("OpName"), GetNodeTitle(ENodeTitleType::FullTitle))
225           Объявляет — FText Format = LOCTEXT("InputTypeErrorFormatInt", "The {OpName} node cannot have integer based numeric input pins.");
226           Вызывает Translator->Error(FText::Format(Format, Args), this, Pin)
229   Вызывает Inputs.Add(CompiledInput)
232 Вызывает Translator->Operation(this, Inputs, Outputs)
```

<a id="sym-385419"></a>

## UNiagaraNodeOp::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 235 · function

```
void UNiagaraNodeOp::PostLoad()
```

AST · строки 235–286

```
237 Вызывает Super::PostLoad()
239 Объявляет — FName OriginalOpName = OpName;
241 Если (OpName == TEXT("Numeric::Cos"))
243   Записывает в OpName значение TEXT("Numeric::Cosine(Radians)")
245 Иначе
245   Если (OpName == TEXT("Numeric::Sin"))
247     Записывает в OpName значение TEXT("Numeric::Sine(Radians)")
249   Иначе
249     Если (OpName == TEXT("Numeric::Tan"))
251       Записывает в OpName значение TEXT("Numeric::Tangent(Radians)")
253     Иначе
253       Если (OpName == TEXT("Numeric::ASin"))
255         Записывает в OpName значение TEXT("Numeric::ArcSine(Radians)")
257       Иначе
257         Если (OpName == TEXT("Numeric::ACos"))
259           Записывает в OpName значение TEXT("Numeric::ArcCosine(Radians)")
261         Иначе
261           Если (OpName == TEXT("Numeric::ATan"))
263             Записывает в OpName значение TEXT("Numeric::ArcTangent(Radians)")
265           Иначе
265             Если (OpName == TEXT("Numeric::ATan2"))
267               Записывает в OpName значение TEXT("Numeric::ArcTangent2(Radians)")
270 Если (OpName != OriginalOpName)
272   Вызывает UE_LOGF(LogNiagaraEditor, Log, "OpNode: Converted %ls to %ls, Package: %ls", *OriginalOpName.ToString(), *OpName.ToString(), *GetOutermost()->GetName())
275 Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
276 Если (NiagaraVer < FNiagaraCustomVersion::ImproveLoadTimeFixupOfOpAddPins && AllowDynamicPins() && Pins.FindByPredicate([this](UEdGraphPin* Pin) { return IsAddPin(Pin); }) == nullptr)
283   Вызывает Modify()
284   Вызывает CreateAddPin(EGPD_Input)
```

<a id="sym-385420"></a>

## UNiagaraNodeOp::PostLoad::__anon8732d4e10102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 278 · function

```
UNiagaraNodeOp::PostLoad::__anon8732d4e10102(UEdGraphPin* Pin)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this]
278 Возвращает IsAddPin(Pin)
```

<a id="sym-385421"></a>

## UNiagaraNodeOp::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 289 · function

```
bool UNiagaraNodeOp::RefreshFromExternalChanges()
```

AST · строки 289–294

```
292 Вызывает ReallocatePins()
293 Возвращает true
```

<a id="sym-385422"></a>

## UNiagaraNodeOp::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 296 · function

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeOp::GetNumericOutputTypeSelectionMode() const
```

AST · строки 296–307

```
298 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
299 Если (OpInfo)
301   Возвращает OpInfo->NumericOuputTypeSelectionMode
303 Иначе
305   Возвращает ENiagaraNumericOutputTypeSelectionMode::Largest
```

<a id="sym-385423"></a>

## UNiagaraNodeOp::GenerateCompileHashForClassMembers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 309 · function

```
bool UNiagaraNodeOp::GenerateCompileHashForClassMembers(const UClass * InClass,FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 309–326

```
311 Если (InClass == UNiagaraNodeOp::StaticClass())
313   Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
315   Если (OpInfo)
317     Вызывает InVisitor->UpdateReference(TEXT("OpInfo"), OpInfo)
320   Возвращает true
322 Иначе
324   Возвращает Super::GenerateCompileHashForClassMembers(InClass, InVisitor)
```

<a id="sym-385424"></a>

## UNiagaraNodeOp::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 328 · function

```
bool UNiagaraNodeOp::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 328–348

```
330 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
331 Если (!OpInfo)
333   Возвращает false
335 Если (OpInfo->AddedInputTypeRestrictions.Num() == 0)
337   Возвращает true
340 Объявляет — auto FindPredicate = [this, InType](const FNiagaraTypeDefinition& PinType) { if (bAllStatic) return PinType.ToStaticDef() == InType; else return PinType == InType; };
347 Возвращает OpInfo->AddedInputTypeRestrictions.IndexOfByPredicate(FindPredicate) != INDEX_NONE
```

<a id="sym-385425"></a>

## UNiagaraNodeOp::AllowNiagaraTypeForAddPin::__anon8732d4e10202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 341 · function

```
UNiagaraNodeOp::AllowNiagaraTypeForAddPin::__anon8732d4e10202(const FNiagaraTypeDefinition& PinType)
```

Лямбда AST · строки 341–346

```
340 Захват лямбды — [this, InType]
342 Если (bAllStatic)
343   Возвращает PinType.ToStaticDef() == InType
344 Иначе
345   Возвращает PinType == InType
```

<a id="sym-385426"></a>

## UNiagaraNodeOp::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 350 · function

```
void UNiagaraNodeOp::OnPinRemoved(UEdGraphPin * PinToRemove)
```

AST · строки 350–358

```
352 Объявляет — auto FindPredicate = [=](const FAddedPinData& PinData) { return PinData.PinName == PinToRemove->PinName && PinData.PinType == PinToRemove->PinType; };
356 Вызывает AddedPins.RemoveAll(FindPredicate)
357 Вызывает ReallocatePins()
```

<a id="sym-385427"></a>

## UNiagaraNodeOp::OnPinRemoved::__anon8732d4e10302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 353 · function

```
UNiagaraNodeOp::OnPinRemoved::__anon8732d4e10302(const FAddedPinData& PinData)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [=]
354 Возвращает PinData.PinName == PinToRemove->PinName && PinData.PinType == PinToRemove->PinType
```

<a id="sym-385428"></a>

## UNiagaraNodeOp::AllowDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 360 · function

```
bool UNiagaraNodeOp::AllowDynamicPins() const
```

AST · строки 360–364

```
362 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
363 Возвращает OpInfo && OpInfo->bSupportsAddedInputs
```

<a id="sym-385429"></a>

## UNiagaraNodeOp::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 366 · function

```
void UNiagaraNodeOp::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 366–383

```
368 Объявляет — FName UniqueName = GetUniqueAdditionalPinName();
370 Объявляет — FAddedPinData PinData;
371 Записывает в PinData.PinType значение NewPin->PinType
372 Записывает в PinData.PinName значение UniqueName
373 Записывает в NewPin->PinName значение UniqueName
374 Вызывает AddedPins.Add(PinData)
376 Если (bAllStatic)
378   Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
379   Объявляет — FNiagaraTypeDefinition PinType = Schema->PinToTypeDefinition(NewPin);
380   Если (PinType.IsStatic() == false)
381     Записывает в NewPin->PinType значение Schema->TypeDefinitionToPinType(PinType.ToStaticDef())
```

<a id="sym-385430"></a>

## UNiagaraNodeOp::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 385 · function

```
void UNiagaraNodeOp::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

AST · строки 385–404

```
387 Объявляет — TSet<FName> ExistingNames;
388 Перебор — for (const FAddedPinData& PinData : AddedPins)
390   Вызывает ExistingNames.Add(PinData.PinName)
392 Объявляет — FName UniqueName = FNiagaraUtilities::GetUniqueName(*RenamedPin->PinName.ToString(), ExistingNames);
393 Объявляет — FName OldPinName(*OldName);
395 Перебор — for (FAddedPinData& PinData : AddedPins)
397   Если (PinData.PinName == OldPinName && PinData.PinType == RenamedPin->PinType)
399     Записывает в PinData.PinName значение UniqueName
400     Записывает в RenamedPin->PinName значение UniqueName
401     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-385431"></a>

## UNiagaraNodeOp::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 406 · function

```
bool UNiagaraNodeOp::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 406–423

```
408 Если (!Pin || Pin->Direction != EGPD_Input || !Super::CanRemovePin(Pin))
410   Возвращает false
414 Цикл — for (int32 SrcIndex = 0; SrcIndex < AddedPins.Num(); ++SrcIndex)
416   Объявляет — const FAddedPinData& PinData = AddedPins[SrcIndex];
417   Если (Pin->PinType == PinData.PinType && Pin->PinName == PinData.PinName)
419     Возвращает true
422 Возвращает false
```

<a id="sym-385432"></a>

## UNiagaraNodeOp::GetUniqueAdditionalPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 425 · function

```
FName UNiagaraNodeOp::GetUniqueAdditionalPinName() const
```

AST · строки 425–447

```
428 Объявляет — FString Name;
429 Объявляет — TSet<FName> ExistingNames;
430 Перебор — for (UEdGraphPin* Pin : Pins)
432   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input && !IsAddPin(Pin))
434     Вызывает ExistingNames.Add(Pin->PinName)
439 Объявляет — static FString Alphabet = TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
440 Цикл — for (int32 Remaining = ExistingNames.Num(); Remaining > 0; Remaining = Remaining / 26)
442   Объявляет — int32 CharIndex = Remaining < 26 ? Remaining - 1 : Remaining % 26;
443   Записывает в Name значение FString() + (*Alphabet)[CharIndex] + Name
446 Возвращает FNiagaraUtilities::GetUniqueName(*Name, ExistingNames)
```

<a id="sym-385433"></a>

## UNiagaraNodeOp::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 449 · function

```
void UNiagaraNodeOp::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 449–527

```
451 Если (bRecursive)
453   Вызывает OutHistory.VisitInputPins(this, bFilterForCompilation)
456 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
458   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
459   Завершает вызов без значения
461 Иначе
463   Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
464   Если (OpInfo && OpInfo->StaticVariableResolveFunction.IsBound())
466     Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
467     Объявляет — TArray<UEdGraphPin*> InputPins;
468     Вызывает GetInputPins(InputPins)
470     Объявляет — bool bAllPinsStatic = true;
471     Объявляет — UEdGraphPin* OutputPin = nullptr;
473     Цикл — for (int32 PinIdx = 0; PinIdx < Pins.Num(); PinIdx++)
475       Если (IsAddPin(Pins[PinIdx]))
476         Переходит к следующей итерации — continue;
477       Объявляет — FNiagaraTypeDefinition InputType = Schema->PinToTypeDefinition(Pins[PinIdx]);
478       Если (!InputType.IsStatic())
479         Записывает в bAllPinsStatic значение false
481       Если (OutputPin == nullptr && Pins[PinIdx]->Direction == EEdGraphPinDirection::EGPD_Output)
483         Записывает в OutputPin значение Pins[PinIdx]
488     Если (bAllPinsStatic)
490       Объявляет — TArray<int32> Vars;
492       Цикл — for (int32 InputIdx = 0; InputIdx < InputPins.Num(); InputIdx++)
494         Если (IsAddPin(InputPins[InputIdx]))
495           Переходит к следующей итерации — continue;
497         Объявляет — FNiagaraTypeDefinition InputType = Schema->PinToTypeDefinition(InputPins[InputIdx]);
498         Если (!InputType.IsStatic())
500           Завершает вызов без значения
502         Объявляет — int32 Value = 0;
503         Вызывает OutHistory.SetConstantByStaticVariable(Value, InputPins[InputIdx])
504         Вызывает Vars.Add(Value)
507       Если (Vars.Num() > 0)
509         Объявляет — int32 Result = OpInfo->StaticVariableResolveFunction.Execute(Vars);
510         Объявляет — int32 ConstantIdx = OutHistory.AddOrGetConstantFromValue(FString::FromInt(Result));
512         Если (UNiagaraScript::LogCompileStaticVars > 0)
514           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Inputs Static Node Op: %ls", *GetNodeTitle(ENodeTitleType::FullTitle).ToString())
515           Цикл — for (int32 i = 0; i < Vars.Num(); i++)
517             Вызывает UE_LOGF(LogNiagaraEditor, Log, "[%d] %d", i, Vars[i])
519           Вызывает UE_LOGF(LogNiagaraEditor, Log, "Result: %d", Result)
522         Вызывает OutHistory.RegisterConstantPin(ConstantIdx, OutputPin)
```

<a id="sym-385434"></a>

## UNiagaraNodeOp::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 529 · function

```
void UNiagaraNodeOp::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 529–541

```
531 Вызывает Super::PinConnectionListChanged(Pin)
533 Объявляет — FEdGraphPinType StartType = Pin->PinType;
534 Вызывает HandleStaticInputPinUpgrade(Pin)
537 Если (StartType != Pin->PinType)
539   Вызывает HandleStaticOutputPinUpgrade()
```

<a id="sym-385435"></a>

## UNiagaraNodeOp::GetCompactTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 543 · function

```
FText UNiagaraNodeOp::GetCompactTitle() const
```

AST · строки 543–553

```
545 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
546 Если (OpInfo == nullptr)
549   Возвращает FText::GetEmpty()
552 Возвращает OpInfo->CompactName
```

<a id="sym-385436"></a>

## UNiagaraNodeOp::ShouldShowPinNamesInCompactMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 555 · function

```
bool UNiagaraNodeOp::ShouldShowPinNamesInCompactMode()
```

AST · строки 555–564

```
557 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
558 Если (OpInfo == nullptr)
560   Возвращает false
563 Возвращает OpInfo->bShowPinNamesInCompactMode
```

<a id="sym-385437"></a>

## UNiagaraNodeOp::GetCompactModeFontSizeOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 566 · function

```
TOptional<float> UNiagaraNodeOp::GetCompactModeFontSizeOverride() const
```

AST · строки 566–575

```
568 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
569 Если (OpInfo == nullptr)
571   Возвращает {}
574 Возвращает OpInfo->CompactNameFontSizeOverride
```

<a id="sym-385438"></a>

## UNiagaraNodeOp::HandleStaticInputPinUpgrade

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 577 · function

```
void UNiagaraNodeOp::HandleStaticInputPinUpgrade(UEdGraphPin * Pin)
```

AST · строки 577–627

```
579 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
580 Если (Pin && OpInfo && OpInfo->StaticVariableResolveFunction.IsBound() && OpInfo->bSupportsStaticResolution)
582   Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
583   Объявляет — FNiagaraVariable PinVar = Schema->PinToNiagaraVariable(Pin);
585   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input && !IsAddPin(Pin))
588     Объявляет — bool bHandled = false;
591     Если (Pin->LinkedTo.Num() > 0 && !IsAddPin(Pin->LinkedTo[0]))
593       Объявляет — FNiagaraTypeDefinition LinkedPinType = Schema->PinToTypeDefinition(Pin->LinkedTo[0]);
594       Если (LinkedPinType.IsStatic())
596         Записывает в Pin->PinType значение Schema->TypeDefinitionToPinType(LinkedPinType)
599     Иначе
602       Если (OpInfo->bSupportsAddedInputs && OpInfo->Inputs.Num() > 0)
604         Если (PinVar.GetType() != OpInfo->Inputs[0].DataType && OpInfo->Inputs[0].DataType != FNiagaraTypeDefinition::GetGenericNumericDef())
606           Записывает в Pin->PinType значение Schema->TypeDefinitionToPinType(OpInfo->Inputs[0].DataType)
609       Иначе
611         Цикл — for (int32 i = 0; i < OpInfo->Inputs.Num(); i++)
613           Если (OpInfo->Inputs[i].Name == PinVar.GetName())
615             Если (PinVar.GetType() != OpInfo->Inputs[i].DataType && OpInfo->Inputs[0].DataType != FNiagaraTypeDefinition::GetGenericNumericDef())
617               Записывает в Pin->PinType значение Schema->TypeDefinitionToPinType(OpInfo->Inputs[i].DataType)
618               Выходит из ближайшего цикла или switch — break;
620             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-385439"></a>

## UNiagaraNodeOp::HandleStaticOutputPinUpgrade

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOp.cpp, строка 629 · function

```
void UNiagaraNodeOp::HandleStaticOutputPinUpgrade()
```

AST · строки 629–729

```
631 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
632 Объявляет — const FNiagaraOpInfo* OpInfo = FNiagaraOpInfo::GetOpInfo(OpName);
633 Если (OpInfo)
635   Записывает в bAllStatic значение false
637   Объявляет — bool bAllInputStatic = true;
638   Объявляет — bool bAnyInputStatic = false;
639   Цикл — for (int32 i = 0; i < Pins.Num(); i++)
641     Если (IsAddPin(Pins[i]) || Pins[i]->Direction != EEdGraphPinDirection::EGPD_Input)
642       Переходит к следующей итерации — continue;
644     Объявляет — FNiagaraTypeDefinition PinType = Schema->PinToTypeDefinition(Pins[i]);
645     Если (PinType.IsStatic())
647       Записывает в bAnyInputStatic значение true
649     Иначе
651       Записывает в bAllInputStatic значение false
652       Переходит к следующей итерации — continue;
656   Если (OpInfo->StaticVariableResolveFunction.IsBound() && OpInfo->bSupportsStaticResolution)
659     Объявляет — bool bAllOutputStatic = true;
660     Объявляет — bool bAnyOutputStatic = false;
661     Цикл — for (int32 PinIdx = 0; PinIdx < Pins.Num(); PinIdx++)
663       Если (Pins[PinIdx]->Direction == EEdGraphPinDirection::EGPD_Output)
665         Объявляет — FNiagaraVariable PinVar = Schema->PinToNiagaraVariable(Pins[PinIdx]);
667         Если (IsAddPin(Pins[PinIdx]))
668           Переходит к следующей итерации — continue;
670         Если (!PinVar.GetType().IsStatic())
672           Записывает в bAllOutputStatic значение false
674         Иначе
676           Записывает в bAnyOutputStatic значение true
681     Объявляет — bool bCanAutoConvertOutputs = bAllInputStatic;
682     Цикл — for (int32 OutputIdx = 0; OutputIdx < OpInfo->Outputs.Num(); OutputIdx++)
684       Если (!FNiagaraTypeRegistry::IsStaticPossible(OpInfo->Outputs[OutputIdx].DataType))
686         Записывает в bCanAutoConvertOutputs значение false
690     Если (bCanAutoConvertOutputs)
692       Цикл — for (int32 PinIdx = 0; PinIdx < Pins.Num(); PinIdx++)
694         Если (IsAddPin(Pins[PinIdx]))
695           Переходит к следующей итерации — continue;
697         Если (Pins[PinIdx]->Direction == EEdGraphPinDirection::EGPD_Output)
699           Объявляет — FNiagaraTypeDefinition PinStaticType = Schema->PinToTypeDefinition(Pins[PinIdx]).ToStaticDef();
700           Записывает в Pins[PinIdx]->PinType значение Schema->TypeDefinitionToPinType(PinStaticType)
703       Записывает в bAllOutputStatic значение true
706     Если (bAllOutputStatic && bAllInputStatic)
708       Записывает в bAllStatic значение true
709       Записывает в NodeUpgradeMessage значение FText()
711     Иначе
711       Если (bAnyOutputStatic && !bAllInputStatic)
713         Записывает в NodeUpgradeMessage значение LOCTEXT("AllStaticInvalidInput", "All inputs must be static to have static outputs. Static will not be preserved.")
714         Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
716       Иначе
716         Если (bAnyInputStatic && !bAllOutputStatic)
718           Записывает в NodeUpgradeMessage значение LOCTEXT("AllStaticInvalidOutput", "All outputs must be static to have static inputs. Static will not be preserved.")
719           Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
723   Иначе
723     Если (bAllStatic)
725       Записывает в NodeUpgradeMessage значение LOCTEXT("AllStaticNotSupported", "This op doesn't fully support static outputs. Static will not be preserved.")
726       Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385440"></a>

## UNiagaraNodeOutput::UNiagaraNodeOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 23 · function

```
UNiagaraNodeOutput::UNiagaraNodeOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer), ScriptTypeIndex_DEPRECATED(0)
25 Пустое тело функции.
```

<a id="sym-385441"></a>

## UNiagaraNodeOutput::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 28 · function

```
void UNiagaraNodeOutput::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 28–44

```
39 Если (PropertyChangedEvent.Property != nullptr)
41   Вызывает ReallocatePins()
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-385442"></a>

## UNiagaraNodeOutput::RemoveOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 46 · function

```
void UNiagaraNodeOutput::RemoveOutputPin(UEdGraphPin * Pin)
```

AST · строки 46–58

```
48 Объявляет — FScopedTransaction RemovePinTransaction(LOCTEXT("RemovePinTransaction", "Remove pin"));
49 Объявляет — int32 Index = Outputs.IndexOfByPredicate([&](const FNiagaraVariable& InVar) { return Pin->PinName == InVar.GetName(); });
50 Если (Index >= 0)
52   Вызывает Modify()
53   Вызывает Outputs.RemoveAt(Index)
55   Вызывает RemovePin(Pin)
56   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385443"></a>

## UNiagaraNodeOutput::RemoveOutputPin::__anonb194f8530102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 49 · function

```
UNiagaraNodeOutput::RemoveOutputPin::__anonb194f8530102(const FNiagaraVariable& InVar)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [&]
49 Возвращает Pin->PinName == InVar.GetName()
```

<a id="sym-385444"></a>

## UNiagaraNodeOutput::GetPinNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 60 · function

```
FText UNiagaraNodeOutput::GetPinNameText(UEdGraphPin * Pin) const
```

Возвращает результат FText::FromName с аргументами Pin->PinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-385445"></a>

## UNiagaraNodeOutput::GetAllStackContextOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 65 · function

```
TArray<FName> UNiagaraNodeOutput::GetAllStackContextOverrides() const
```

AST · строки 65–89

```
67 Объявляет — FVersionedNiagaraEmitter Outer = GetNiagaraGraph()->GetOwningEmitter();
68 Объявляет — TArray<FName> Overrides;
69 Если (Outer.Emitter)
71   Объявляет — TArray<UNiagaraScript*> Scripts;
72   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Outer.GetEmitterData();
73   Вызывает EmitterData->GetScripts(Scripts, false)
74   Перебор — for (UNiagaraScript* Script : Scripts)
76     Если (Script && Script->GetUsage() == ENiagaraScriptUsage::ParticleSimulationStageScript)
78       Объявляет — UNiagaraSimulationStageBase* Base = EmitterData->GetSimulationStageById(Script->GetUsageId());
79       Если (Base)
81         Объявляет — FName StackContextAlias = Base->GetStackContextReplacementName();
82         Если (StackContextAlias != NAME_None)
83           Вызывает Overrides.AddUnique(StackContextAlias)
88 Возвращает Overrides
```

<a id="sym-385446"></a>

## UNiagaraNodeOutput::GetStackContextOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 91 · function

```
TOptional<FName> UNiagaraNodeOutput::GetStackContextOverride() const
```

AST · строки 91–109

```
95 Объявляет — FVersionedNiagaraEmitter Outer = GetNiagaraGraph()->GetOwningEmitter();
96 Если (Outer.Emitter && GetUsage() == ENiagaraScriptUsage::ParticleSimulationStageScript)
98   Объявляет — UNiagaraSimulationStageBase* Base = Outer.GetEmitterData()->GetSimulationStageById(GetUsageId());
99   Если (Base)
101     Объявляет — FName StackContextAlias = Base->GetStackContextReplacementName();
102     Если (StackContextAlias != NAME_None)
103       Возвращает StackContextAlias
108 Возвращает TOptional<FName>()
```

<a id="sym-385447"></a>

## UNiagaraNodeOutput::VerifyPinNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 112 · function

```
bool UNiagaraNodeOutput::VerifyPinNameTextChanged(const FText & InText,FText & OutErrorMessage,UEdGraphPin * Pin) const
```

AST · строки 112–115

```
114 Возвращает FNiagaraEditorUtilities::VerifyNameChangeForInputOrOutputNode(*this, Pin->PinName, InText.ToString(), OutErrorMessage)
```

<a id="sym-385448"></a>

## UNiagaraNodeOutput::PinNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 117 · function

```
void UNiagaraNodeOutput::PinNameTextCommitted(const FText & Text,ETextCommit::Type CommitType,UEdGraphPin * Pin)
```

AST · строки 117–130

```
119 Если (CommitType == ETextCommit::OnEnter)
121   Объявляет — FScopedTransaction RenamePinTransaction(LOCTEXT("RenamePinTransaction", "Rename pin"));
123   Вызывает Modify()
124   Объявляет — FNiagaraVariable* Var = Outputs.FindByPredicate([&](const FNiagaraVariable& InVar) {return Pin->PinName == InVar.GetName(); });
125   Вызывает check(Var != nullptr)
126   Записывает в Pin->PinName значение *Text.ToString()
127   Вызывает Var->SetName(Pin->PinName)
128   Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385449"></a>

## UNiagaraNodeOutput::PinNameTextCommitted::__anonb194f8530202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 124 · function

```
UNiagaraNodeOutput::PinNameTextCommitted::__anonb194f8530202(const FNiagaraVariable& InVar)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [&]
124 Возвращает Pin->PinName == InVar.GetName()
```

<a id="sym-385450"></a>

## UNiagaraNodeOutput::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 132 · function

```
void UNiagaraNodeOutput::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 132–164

```
134 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
136 Если (Context->Pin != nullptr)
138   Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchema_NiagaraPinActions", LOCTEXT("EditPinMenuHeader", "Edit Pin"));
141   Объявляет — UEdGraphPin* Pin = const_cast<UEdGraphPin*>(Context->Pin);
142   Объявляет — TSharedRef<SWidget> RenameWidget = SNew(SBox) .WidthOverride(100) .Padding(FMargin(5, 0, 0, 0)) [ SNew(SEditableTextBox) .Text_UObject(this, &UNiagaraNodeOutput::GetPinNameText, Pin) .OnVerifyTextChanged_UObject(this, &UNiagaraNodeOutput::VerifyPinNameTextChanged, Pin) .OnTextCommitted_UObject(const_cast<UNiagaraNodeOutput*>(this), &UNiagaraNodeOutput::PinNameTextCommitted, Pin) ];
152   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("RenameWidget", RenameWidget, LOCTEXT("NameMenuItem", "Name")))
156   Вызывает Section.AddMenuEntry( "RemoveDynamicPin", LOCTEXT("RemoveDynamicPin", "Remove pin"), LOCTEXT("RemoveDynamicPinToolTip", "Remove this pin and any connections."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateUObject(const_cast<UNiagaraNodeOutput*>(this), &UNiagaraNodeOutput::RemoveOutputPin, const_cast<UEdGraphPin*>(Context->Pin))))
```

<a id="sym-385451"></a>

## UNiagaraNodeOutput::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 166 · function

```
void UNiagaraNodeOutput::AllocateDefaultPins()
```

AST · строки 166–184

```
168 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
176 Перебор — for (const FNiagaraVariable& Output : Outputs)
178   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Output.GetType()), Output.GetName());
179   Если (ScriptType == ENiagaraScriptUsage::ParticleUpdateScript)
181     Записывает в Pin->bDefaultValueIsIgnored значение true
```

<a id="sym-385452"></a>

## UNiagaraNodeOutput::CanUserDeleteNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 186 · function

```
bool UNiagaraNodeOutput::CanUserDeleteNode() const
```

AST · строки 186–193

```
188 Если (ScriptType == ENiagaraScriptUsage::ParticleEventScript)
190   Возвращает true
192 Возвращает false
```

<a id="sym-385453"></a>

## UNiagaraNodeOutput::CanDuplicateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 195 · function

```
bool UNiagaraNodeOutput::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–198

```
197 Возвращает false
```

<a id="sym-385454"></a>

## UNiagaraNodeOutput::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 200 · function

```
FText UNiagaraNodeOutput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 200–258

```
202 Если (ScriptType == ENiagaraScriptUsage::ParticleSpawnScript)
204   Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputSpawn", "Output Particle Spawn")
206 Иначе
206   Если (ScriptType == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated)
208     Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputSpawn", "Output Particle Spawn")
210   Иначе
210     Если (ScriptType == ENiagaraScriptUsage::ParticleUpdateScript)
212       Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputUpdate", "Output Particle Update")
214     Иначе
214       Если (ScriptType == ENiagaraScriptUsage::ParticleEventScript)
216         Объявляет — FText EventName;
217         Если (FNiagaraEditorUtilities::TryGetEventDisplayName(GetTypedOuter<UNiagaraEmitter>(), ScriptTypeId, EventName) == false)
219           Записывает в EventName значение NSLOCTEXT("NiagaraNodeOutput", "UnknownEventName", "Unknown")
221         Возвращает FText::Format(NSLOCTEXT("NiagaraNodeOutput", "OutputEvent", "Output Event {0}"), EventName)
223       Иначе
223         Если (ScriptType == ENiagaraScriptUsage::ParticleSimulationStageScript)
225           Объявляет — FText EventName = FText::FromString(ScriptTypeId.ToString());
226           Возвращает FText::Format(NSLOCTEXT("NiagaraNodeOutput", "OutputStage", "Output Stage {0}"), EventName)
228         Иначе
228           Если (ScriptType == ENiagaraScriptUsage::Function)
230             Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputFunction", "Output Function")
232           Иначе
232             Если (ScriptType == ENiagaraScriptUsage::DynamicInput)
234               Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputDynamicInput", "Output Dynamic Input")
236             Иначе
236               Если (ScriptType == ENiagaraScriptUsage::Module)
238                 Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputModule", "Output Module")
240               Иначе
240                 Если (ScriptType == ENiagaraScriptUsage::EmitterSpawnScript)
242                   Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputEmitterSpawn", "Output Emitter Spawn")
244                 Иначе
244                   Если (ScriptType == ENiagaraScriptUsage::EmitterUpdateScript)
246                     Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputEmitterUpdate", "Output Emitter Update")
248                   Иначе
248                     Если (ScriptType == ENiagaraScriptUsage::SystemSpawnScript)
250                       Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputSystemSpawn", "Output System Spawn")
252                     Иначе
252                       Если (ScriptType == ENiagaraScriptUsage::SystemUpdateScript)
254                         Возвращает NSLOCTEXT("NiagaraNodeOutput", "OutputSystemUpdate", "Output System Update")
257 Возвращает NSLOCTEXT("NiagaraNode", "Output", "Output")
```

<a id="sym-385455"></a>

## UNiagaraNodeOutput::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 260 · function

```
FLinearColor UNiagaraNodeOutput::GetNodeTitleColor() const
```

AST · строки 260–263

```
262 Возвращает CastChecked<UEdGraphSchema_Niagara>(GetSchema())->NodeTitleColor_Attribute
```

<a id="sym-385456"></a>

## UNiagaraNodeOutput::NotifyOutputVariablesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 265 · function

```
void UNiagaraNodeOutput::NotifyOutputVariablesChanged()
```

Передаёт управление ReallocatePins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает ReallocatePins()
```

<a id="sym-385457"></a>

## UNiagaraNodeOutput::CompileInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 270 · function

```
int32 UNiagaraNodeOutput::CompileInputPin(FTranslator * Translator,UEdGraphPin * Pin) const
```

AST · строки 270–287

```
273 Если (GetUsage() == ENiagaraScriptUsage::ParticleUpdateScript && Pin->LinkedTo.Num() == 0)
275   Объявляет — FNiagaraVariable OutputVariable;
276   Перебор — for (const FNiagaraVariable& Output : Outputs)
278     Если (Output.GetName().ToString() == Pin->GetName() && Output.GetType() != FNiagaraTypeDefinition::GetParameterMapDef())
280       Записывает в OutputVariable значение Output
281       Возвращает Translator->GetAttribute(OutputVariable)
286 Возвращает Translator->CompileInputPin(Pin)
```

<a id="sym-385458"></a>

## UNiagaraNodeOutput::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 289 · function

```
void UNiagaraNodeOutput::Compile(FTranslator * Translator,TArray<int32> & OutputExpressions) const
```

AST · строки 289–297

```
291 Объявляет — TArray<int32> Results;
292 Объявляет — bool bError = CompileInputPins(Translator, Results);
293 Если (!bError)
295   Вызывает Translator->Output(this, Results)
```

<a id="sym-385459"></a>

## UNiagaraNodeOutput::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 299 · function

```
void UNiagaraNodeOutput::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 299–326

```
301 Вызывает Super::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
302 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
303 Перебор — for (const UEdGraphPin* Pin : Pins)
305   Если (Pin && Pin->Direction == EGPD_Input)
307     Объявляет — FNiagaraTypeDefinition InputType = Schema->PinToTypeDefinition(Pin);
308     Если (InputType.IsStatic())
310       Вызывает OutHistory.RegisterConstantFromInputPin(Pin, Pin->DefaultValue)
312     Иначе
312       Если (InputType == FNiagaraTypeDefinition::GetParameterMapDef())
314         Если (Pin->LinkedTo.Num() != 0)
316           Объявляет — int32 ParamMapIdx = OutHistory.TraceParameterMapOutputPin(Pin->LinkedTo[0]);
317           Если (UNiagaraScript::LogCompileStaticVars > 0)
319             Вызывает UE_LOGF(LogNiagaraEditor, Log, "Build Parameter Map History: %ls %ls PMapIdx: %d", *GetClass()->GetName(), *GetNodeTitle(ENodeTitleType::FullTitle).ToString(), ParamMapIdx)
321           Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, Pin)
```

<a id="sym-385460"></a>

## UNiagaraNodeOutput::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutput.cpp, строка 329 · function

```
void UNiagaraNodeOutput::PostLoad()
```

AST · строки 329–352

```
331 Вызывает Super::PostLoad()
335 Объявляет — const int32 NiagaraVer = GetLinkerCustomVersion(FNiagaraCustomVersion::GUID);
336 Если (NiagaraVer < FNiagaraCustomVersion::UpdateSpawnEventGraphCombination && NiagaraVer > 0)
338   Объявляет — UEdGraph* Graph = GetGraph();
339   Если (Graph != nullptr)
341     Объявляет — UNiagaraScriptSource* Src = Cast<UNiagaraScriptSource>(Graph->GetOuter());
342     Если (Src != nullptr)
344       Объявляет — UNiagaraScript* Script = Cast<UNiagaraScript>(Src->GetOuter());
345       Если (Script != nullptr)
347         Вызывает SetUsage(Script->GetUsage())
```

<a id="sym-385461"></a>

## UNiagaraNodeOutputTag::UNiagaraNodeOutputTag

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 16 · function

```
UNiagaraNodeOutputTag::UNiagaraNodeOutputTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-385462"></a>

## UNiagaraNodeOutputTag::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 21 · function

```
bool UNiagaraNodeOutputTag::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 21–25

```
24 Возвращает (Super::AllowNiagaraTypeForAddPin(InType) )
```

<a id="sym-385463"></a>

## UNiagaraNodeOutputTag::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 27 · function

```
void UNiagaraNodeOutputTag::AllocateDefaultPins()
```

AST · строки 27–34

```
29 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
31 Объявляет — UEdGraphPin* InExecPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), TEXT(""));
32 Объявляет — UEdGraphPin* OutExecPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), TEXT(""));
33 Вызывает CreateAddPin(EGPD_Input)
```

<a id="sym-385464"></a>

## UNiagaraNodeOutputTag::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 36 · function

```
void UNiagaraNodeOutputTag::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 36–69

```
38 Объявляет — FPinCollectorArray InputPins;
39 Вызывает GetInputPins(InputPins)
41 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
43 Перебор — for (UEdGraphPin* InputPin : InputPins)
45   Если (IsAddPin(InputPin))
47     Переходит к следующей итерации — continue;
49   Если (IsNodeEnabled() == false && Schema->PinToTypeDefinition(InputPin) != FNiagaraTypeDefinition::GetParameterMapDef())
51     Переходит к следующей итерации — continue;
53   Объявляет — int32 CompiledInput = Translator->CompileInputPin(InputPin);
55   Если (Schema->PinToTypeDefinition(InputPin) == FNiagaraTypeDefinition::GetParameterMapDef())
57     Вызывает Outputs.Add(CompiledInput)
59   Иначе
61     Вызывает Translator->WriteCompilerTag(CompiledInput, InputPin, bEditorOnly, bEmitMessageOnFailure, FailureSeverity)
67 Вызывает ensure(Outputs.Num() == 1)
```

<a id="sym-385465"></a>

## UNiagaraNodeOutputTag::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 71 · function

```
void UNiagaraNodeOutputTag::OnPinRemoved(UEdGraphPin * PinToRemove)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-385466"></a>

## UNiagaraNodeOutputTag::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 76 · function

```
void UNiagaraNodeOutputTag::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 76–80

```
78 Вызывает Super::OnNewTypedPinAdded(NewPin)
79 Записывает в PinPendingRename значение NewPin
```

<a id="sym-385467"></a>

## UNiagaraNodeOutputTag::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 82 · function

```
void UNiagaraNodeOutputTag::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

Передаёт управление MarkNodeRequiresSynchronization с аргументами __FUNCTION__, true. Сам вызов записан как отдельная инструкция.

AST · строки 82–86

```
85 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385468"></a>

## UNiagaraNodeOutputTag::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 88 · function

```
bool UNiagaraNodeOutputTag::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 88–91

```
90 Возвращает Super::CanRenamePin(Pin) && Pin->Direction == EGPD_Input
```

<a id="sym-385469"></a>

## UNiagaraNodeOutputTag::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 93 · function

```
bool UNiagaraNodeOutputTag::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 93–96

```
95 Возвращает Super::CanRemovePin(Pin) && Pin->Direction == EGPD_Input
```

<a id="sym-385470"></a>

## UNiagaraNodeOutputTag::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 99 · function

```
bool UNiagaraNodeOutputTag::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

AST · строки 99–106

```
101 Если (InGraphPinObj == PinPendingRename)
103   Записывает в PinPendingRename значение nullptr
105 Возвращает true
```

<a id="sym-385471"></a>

## UNiagaraNodeOutputTag::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 108 · function

```
bool UNiagaraNodeOutputTag::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents)
```

AST · строки 108–139

```
110 Если (InGraphPinObj == PinPendingRename)
112   Записывает в PinPendingRename значение nullptr
115 Если (Pins.Contains(InGraphPinObj))
118   Объявляет — FString OldPinName = InGraphPinObj->PinName.ToString();
119   Объявляет — FString NewPinName = InName.ToString();
122   Если (OldPinName == NewPinName)
124     Возвращает true
127   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("Rename Pin", "Renamed pin"));
128   Вызывает Modify()
129   Вызывает InGraphPinObj->Modify()
131   Записывает в InGraphPinObj->PinName значение *NewPinName
132   Записывает в InGraphPinObj->PinFriendlyName значение InName
133   Если (bSuppressEvents == false)
134     Вызывает OnPinRenamed(InGraphPinObj, OldPinName)
136   Возвращает true
138 Возвращает false
```

<a id="sym-385472"></a>

## UNiagaraNodeOutputTag::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 141 · function

```
bool UNiagaraNodeOutputTag::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

AST · строки 141–153

```
143 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
144 Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(GraphPinObj);
145 Если (TypeDef.IsValid() && GraphPinObj && GraphPinObj->Direction == EGPD_Input && CanRenamePin(GraphPinObj))
147   Возвращает true
149 Иначе
151   Возвращает false
```

<a id="sym-385473"></a>

## UNiagaraNodeOutputTag::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 155 · function

```
bool UNiagaraNodeOutputTag::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

AST · строки 155–166

```
157 Если (GraphPinObj == PinPendingRename)
160   Возвращает true
162 Иначе
164   Возвращает false
```

<a id="sym-385474"></a>

## UNiagaraNodeOutputTag::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 169 · function

```
bool UNiagaraNodeOutputTag::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

AST · строки 169–177

```
171 Если (InName.IsEmptyOrWhitespace())
173   Записывает в OutErrorMessage значение LOCTEXT("InvalidName", "Invalid pin name")
174   Возвращает false
176 Возвращает true
```

<a id="sym-385475"></a>

## UNiagaraNodeOutputTag::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 179 · function

```
void UNiagaraNodeOutputTag::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 179–238

```
181 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
182 Объявляет — FPinCollectorArray InputPins;
183 Вызывает GetInputPins(InputPins)
185 Объявляет — int32 ParamMapIdx = INDEX_NONE;
186 Объявляет — uint32 NodeIdx = INDEX_NONE;
188 Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
190   Объявляет — UEdGraphPin* InputPin = InputPins[i];
191   Если (IsAddPin(InputPin))
193     Переходит к следующей итерации — continue;
196   Вызывает OutHistory.VisitInputPin(InputPin, bFilterForCompilation)
199   Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
201     Переходит к следующей итерации — continue;
204   Объявляет — FNiagaraTypeDefinition VarTypeDef = Schema->PinToTypeDefinition(InputPin);
205   Если (i == 0 && InputPin != nullptr && VarTypeDef == FNiagaraTypeDefinition::GetParameterMapDef())
207     Объявляет — UEdGraphPin* PriorParamPin = nullptr;
208     Если (InputPin->LinkedTo.Num() > 0)
210       Записывает в PriorParamPin значение InputPin->LinkedTo[0]
214     Если (PriorParamPin)
216       Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin(PriorParamPin)
217       Записывает в NodeIdx значение OutHistory.BeginNodeVisitation(ParamMapIdx, this)
220   Иначе
220     Если (i > 0 && InputPin != nullptr && ParamMapIdx != INDEX_NONE)
222       Вызывает OutHistory.HandleVariableWrite(ParamMapIdx, InputPin)
226 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
228   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
229   Завершает вызов без значения
232 Если (ParamMapIdx != INDEX_NONE)
234   Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
237 Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, GetOutputPin(0))
```

<a id="sym-385476"></a>

## UNiagaraNodeOutputTag::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 240 · function

```
FText UNiagaraNodeOutputTag::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "OutputTagDesc", "Each Pin name will be written to the compiler output with an entry about the input value. The linked pin should ultimately route to a constant value or rapid iteration value. Anything else will result in a compile error.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает LOCTEXT("OutputTagDesc", "Each Pin name will be written to the compiler output with an entry about the input value. The linked pin should ultimately route to a constant value or rapid iteration value. Anything else will result in a compile error.")
```

<a id="sym-385477"></a>

## UNiagaraNodeOutputTag::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.cpp, строка 245 · function

```
FText UNiagaraNodeOutputTag::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "OutputTagTitle", "Output Compiler Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает LOCTEXT("OutputTagTitle", "Output Compiler Tag")
```

<a id="sym-385478"></a>

## UNiagaraNodeOutputTag::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 20 · prototype

```
void UNiagaraNodeOutputTag::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385463)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385479"></a>

## UNiagaraNodeOutputTag::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 21 · prototype

```
FText UNiagaraNodeOutputTag::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385476)

<a id="sym-385480"></a>

## UNiagaraNodeOutputTag::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 22 · prototype

```
FText UNiagaraNodeOutputTag::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385477)

<a id="sym-385481"></a>

## UNiagaraNodeOutputTag::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 24 · prototype

```
void UNiagaraNodeOutputTag::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385464)

Комментарий исходника

```
~ End EdGraphNode Interface
```

<a id="sym-385482"></a>

## UNiagaraNodeOutputTag::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 26 · prototype

```
bool UNiagaraNodeOutputTag::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385472)

<a id="sym-385483"></a>

## UNiagaraNodeOutputTag::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 27 · prototype

```
bool UNiagaraNodeOutputTag::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385473)

<a id="sym-385484"></a>

## UNiagaraNodeOutputTag::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 28 · prototype

```
bool UNiagaraNodeOutputTag::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385474)

<a id="sym-385485"></a>

## UNiagaraNodeOutputTag::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 29 · prototype

```
bool UNiagaraNodeOutputTag::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385471)

<a id="sym-385486"></a>

## UNiagaraNodeOutputTag::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 30 · prototype

```
bool UNiagaraNodeOutputTag::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0386.md#sym-385470)

<a id="sym-385487"></a>

## UNiagaraNodeOutputTag::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 31 · prototype

```
void UNiagaraNodeOutputTag::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385475)

<a id="sym-385488"></a>

## UNiagaraNodeOutputTag::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 45 · prototype

```
void UNiagaraNodeOutputTag::OnPinRemoved(UEdGraphPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0386.md#sym-385465)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385489"></a>

## UNiagaraNodeOutputTag::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 49 · prototype

```
void UNiagaraNodeOutputTag::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385466)

Комментарий исходника

```
~ Begin UNiagaraNodeWithDynamicPins Interface
```

<a id="sym-385490"></a>

## UNiagaraNodeOutputTag::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 50 · prototype

```
void UNiagaraNodeOutputTag::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385467)

<a id="sym-385491"></a>

## UNiagaraNodeOutputTag::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 51 · prototype

```
bool UNiagaraNodeOutputTag::CanRenamePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385468)

<a id="sym-385492"></a>

## UNiagaraNodeOutputTag::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 52 · prototype

```
bool UNiagaraNodeOutputTag::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385469)

<a id="sym-385493"></a>

## UNiagaraNodeOutputTag::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 53 · function

```
bool UNiagaraNodeOutputTag::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-385494"></a>

## UNiagaraNodeOutputTag::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeOutputTag.h, строка 54 · prototype

```
bool UNiagaraNodeOutputTag::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385462)

<a id="sym-385495"></a>

## UNiagaraNodeParameterMapBase::UNiagaraNodeParameterMapBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 25 · function

```
UNiagaraNodeParameterMapBase::UNiagaraNodeParameterMapBase()
```

AST · строки 25–30

```
26 Инициализирует — : UNiagaraNodeWithDynamicPins() , PinPendingRename(nullptr)
28 Пустое тело функции.
```

<a id="sym-385496"></a>

## UNiagaraNodeParameterMapBase::GetParameterMaps

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 32 · function

```
TArray<FNiagaraParameterMapHistory> UNiagaraNodeParameterMapBase::GetParameterMaps(const UNiagaraGraph * InGraph)
```

AST · строки 32–47

```
34 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
35 Вызывает InGraph->FindOutputNodes(OutputNodes)
36 Объявляет — TArray<FNiagaraParameterMapHistory> OutputParameterMapHistories;
38 Перебор — for (UNiagaraNodeOutput* FoundOutputNode : OutputNodes)
40   Объявляет — FNiagaraParameterMapHistoryBuilder Builder;
41   Вызывает Builder.BuildParameterMaps(FoundOutputNode)
43   Вызывает OutputParameterMapHistories.Append(Builder.Histories)
46 Возвращает OutputParameterMapHistories
```

<a id="sym-385497"></a>

## UNiagaraNodeParameterMapBase::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 49 · function

```
bool UNiagaraNodeParameterMapBase::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 49–54

```
51 Возвращает InType != FNiagaraTypeDefinition::GetGenericNumericDef() && InType != FNiagaraTypeDefinition::GetParameterMapDef() && !InType.IsInternalType()
```

<a id="sym-385498"></a>

## UNiagaraNodeParameterMapBase::GetPinDescriptionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 56 · function

```
FText UNiagaraNodeParameterMapBase::GetPinDescriptionText(UEdGraphPin * Pin) const
```

AST · строки 56–67

```
58 Объявляет — FNiagaraVariable Var = CastChecked<UEdGraphSchema_Niagara>(GetSchema())->PinToNiagaraVariable(Pin);
60 Объявляет — const UNiagaraGraph* Graph = GetNiagaraGraph();
61 Объявляет — TOptional<FNiagaraVariableMetaData> MetaData = Graph->GetMetaData(Var);
62 Если (MetaData.IsSet())
64   Возвращает MetaData->Description
66 Возвращает FText::GetEmpty()
```

<a id="sym-385499"></a>

## UNiagaraNodeParameterMapBase::PinDescriptionTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 70 · function

```
void UNiagaraNodeParameterMapBase::PinDescriptionTextCommitted(const FText & Text,ETextCommit::Type CommitType,UEdGraphPin * Pin)
```

AST · строки 70–91

```
72 Объявляет — FNiagaraVariable Var = CastChecked<UEdGraphSchema_Niagara>(GetSchema())->PinToNiagaraVariable(Pin);
73 Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
74 Если (FNiagaraConstants::IsNiagaraConstant(Var))
76   Вызывает UE_LOGF(LogNiagaraEditor, Error, "You cannot set the description for a Niagara internal constant \"%ls\"",*Var.GetName().ToString())
77   Завершает вызов без значения
80 Объявляет — TOptional<FNiagaraVariableMetaData> OldMetaData = Graph->GetMetaData(Var);
81 Объявляет — FNiagaraVariableMetaData NewMetaData;
82 Если (OldMetaData.IsSet())
84   Записывает в NewMetaData значение OldMetaData.GetValue()
87 Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("Rename Pin Desc", "Changed variable description"));
88 Записывает в NewMetaData.Description значение Text
89 Вызывает Graph->Modify()
90 Вызывает Graph->SetMetaData(Var, NewMetaData)
```

<a id="sym-385500"></a>

## UNiagaraNodeParameterMapBase::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 93 · function

```
void UNiagaraNodeParameterMapBase::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 93–150

```
95 Объявляет — FText Text;
96 Если (GetTooltipTextForKnownPin(Pin, Text))
98   Записывает в HoverTextOut значение Text.ToString()
99   Завершает вызов без значения
103 Объявляет — const UNiagaraGraph* NiagaraGraph = GetNiagaraGraph();
104 Если (NiagaraGraph)
106   Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(NiagaraGraph->GetSchema());
107   Если (Schema)
109     Если (IsAddPin(&Pin))
111       Записывает в HoverTextOut значение LOCTEXT("ParameterMapAddString", "Request a new variable from the parameter map.").ToString()
112       Завершает вызов без значения
115     Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(&Pin);
117     Если (Pin.Direction == EEdGraphPinDirection::EGPD_Input)
119       Если (&Pin == GetInputPin(0) && TypeDef == FNiagaraTypeDefinition::GetParameterMapDef())
121         Записывает в HoverTextOut значение LOCTEXT("ParameterMapInString", "The source parameter map where we pull the values from.").ToString()
122         Завершает вызов без значения
126     Если (Pin.Direction == EEdGraphPinDirection::EGPD_Output)
128       Если (&Pin == GetOutputPin(0) && TypeDef == FNiagaraTypeDefinition::GetParameterMapDef())
130         Записывает в HoverTextOut значение LOCTEXT("ParameterMapOutString", "The destination parameter map where we write the values to.").ToString()
131         Завершает вызов без значения
135     Объявляет — FNiagaraVariable Var = FNiagaraVariable(TypeDef, Pin.PinName);
136     Объявляет — const FText Name = FText::FromName(Var.GetName());
138     Объявляет — FText Description;
139     Объявляет — TOptional<FNiagaraVariableMetaData> Metadata = NiagaraGraph->GetMetaData(Var);
140     Если (Metadata.IsSet())
142       Записывает в Description значение Metadata->Description
145     Объявляет — const FText TooltipFormat = LOCTEXT("Parameters", "Name: {0} \nType: {1}\nDescription: {2}");
146     Объявляет — const FText ToolTipText = FText::Format(TooltipFormat, FText::FromName(Var.GetName()), Var.GetType().GetNameText(), Description);
147     Записывает в HoverTextOut значение ToolTipText.ToString()
```

<a id="sym-385501"></a>

## UNiagaraNodeParameterMapBase::SetPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 152 · function

```
void UNiagaraNodeParameterMapBase::SetPinName(UEdGraphPin * InPin,const FName & InName)
```

AST · строки 152–157

```
154 Объявляет — FName OldName = InPin->PinName;
155 Записывает в InPin->PinName значение InName
156 Вызывает OnPinRenamed(InPin, OldName.ToString())
```

<a id="sym-385502"></a>

## UNiagaraNodeParameterMapBase::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 159 · function

```
bool UNiagaraNodeParameterMapBase::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 159–168

```
161 Если (Super::CanRenamePin(Pin) == false)
163   Возвращает false
166 Объявляет — FText Unused;
167 Возвращает FNiagaraParameterUtilities::TestCanRenameWithMessage(Pin->PinName, Unused)
```

<a id="sym-385503"></a>

## UNiagaraNodeParameterMapBase::GetIsPinEditNamespaceModifierPending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 170 · function

```
bool UNiagaraNodeParameterMapBase::GetIsPinEditNamespaceModifierPending(const UEdGraphPin * Pin)
```

Возвращает результат PinsGuidsWithEditNamespaceModifierPending.Contains с аргументами Pin->PersistentGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает PinsGuidsWithEditNamespaceModifierPending.Contains(Pin->PersistentGuid)
```

<a id="sym-385504"></a>

## UNiagaraNodeParameterMapBase::SetIsPinEditNamespaceModifierPending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 175 · function

```
void UNiagaraNodeParameterMapBase::SetIsPinEditNamespaceModifierPending(const UEdGraphPin * Pin,bool bInIsEditNamespaceModifierPending)
```

AST · строки 175–185

```
177 Если (bInIsEditNamespaceModifierPending)
179   Вызывает PinsGuidsWithEditNamespaceModifierPending.AddUnique(Pin->PersistentGuid)
181 Иначе
183   Вызывает PinsGuidsWithEditNamespaceModifierPending.Remove(Pin->PersistentGuid)
```

<a id="sym-385505"></a>

## UNiagaraNodeParameterMapBase::CanHandleDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 187 · function

```
bool UNiagaraNodeParameterMapBase::CanHandleDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 187–225

```
189 Если (DragDropOperation->IsOfType<FNiagaraParameterGraphDragOperation>())
191   Если (StaticCastSharedPtr<FNiagaraParameterGraphDragOperation>(DragDropOperation)->IsCurrentlyHoveringNode(this))
193     Объявляет — TSharedPtr<FNiagaraParameterGraphDragOperation> ParameterDragDropOperation = StaticCastSharedPtr<FNiagaraParameterGraphDragOperation>(DragDropOperation);
195     Если (ParameterDragDropOperation->GetSourceAction().IsValid())
197       Если (TSharedPtr<FNiagaraParameterAction> ParameterAction = StaticCastSharedPtr<FNiagaraParameterAction>(ParameterDragDropOperation->GetSourceAction()))
199         Объявляет — FNiagaraVariable Parameter = ParameterAction->GetParameter();
201         Если (DoesParameterExistOnNode(Parameter))
203           Возвращает false
208     Возвращает true
211 Иначе
211   Если (DragDropOperation->IsOfType<FNiagaraParameterDragOperation>())
213     Объявляет — TSharedPtr<FNiagaraParameterDragOperation> ParameterDragDropOperation = StaticCastSharedPtr<FNiagaraParameterDragOperation>(DragDropOperation);
214     Объявляет — TSharedPtr<const FNiagaraParameterAction> ParameterAction = StaticCastSharedPtr<const FNiagaraParameterAction>(ParameterDragDropOperation->GetSourceAction());
215     Объявляет — EEdGraphPinDirection NewPinDirection = GetPinDirectionForNewParameters();
216     Если (ParameterAction.IsValid() && NewPinDirection != EGPD_MAX)
218       Объявляет — FNiagaraVariable Parameter = ParameterAction->GetParameter();
219       Объявляет — FNiagaraParameterHandle ParameterHandle(Parameter.GetName());
220       Объявляет — FNiagaraNamespaceMetadata ParameterNamespaceMetadata = GetDefault<UNiagaraEditorSettings>()->GetMetaDataForNamespaces(ParameterHandle.GetHandleParts());
221       Возвращает ParameterNamespaceMetadata.IsValid() && ParameterNamespaceMetadata.Options.Contains(ENiagaraNamespaceMetadataOptions::HideInScript) == false
224 Возвращает false
```

<a id="sym-385506"></a>

## UNiagaraNodeParameterMapBase::HandleDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 227 · function

```
bool UNiagaraNodeParameterMapBase::HandleDropOperation(TSharedPtr<FDragDropOperation> DropOperation)
```

AST · строки 227–245

```
229 Если (CanHandleDropOperation(DropOperation) && DropOperation->IsOfType<FNiagaraParameterDragOperation>())
231   Объявляет — TSharedPtr<FNiagaraParameterDragOperation> ParameterDropOperation = StaticCastSharedPtr<FNiagaraParameterDragOperation>(DropOperation);
232   Объявляет — TSharedPtr<const FNiagaraParameterAction> ParameterAction = StaticCastSharedPtr<const FNiagaraParameterAction>(ParameterDropOperation->GetSourceAction());
233   Объявляет — FNiagaraVariable Parameter = ParameterAction->GetParameter();
234   Объявляет — EEdGraphPinDirection NewPinDirection = GetPinDirectionForNewParameters();
236   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("DropParameterOntoParameterMapNode", "Drop parameter onto parameter map node."));
237   Объявляет — UEdGraphPin* AddedPin = RequestNewTypedPin(NewPinDirection, Parameter.GetType(), Parameter.GetName());
238   Если (AddedPin != nullptr)
240     Вызывает CancelEditablePinName(FText::GetEmpty(), AddedPin)
242   Возвращает true
244 Возвращает false
```

<a id="sym-385507"></a>

## UNiagaraNodeParameterMapBase::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 247 · function

```
void UNiagaraNodeParameterMapBase::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

AST · строки 247–282

```
249 Записывает в RenamedPin->PinFriendlyName значение FText::AsCultureInvariant(RenamedPin->PinName.ToString())
251 Объявляет — FPinCollectorArray InOrOutPins;
252 Если (RenamedPin->Direction == EEdGraphPinDirection::EGPD_Input)
254   Вызывает GetInputPins(InOrOutPins)
256 Иначе
258   Вызывает GetOutputPins(InOrOutPins)
261 Объявляет — TSet<FName> Names;
262 Перебор — for (const UEdGraphPin* Pin : InOrOutPins)
264   Если (Pin != RenamedPin)
266     Вызывает Names.Add(Pin->GetFName())
269 Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(*RenamedPin->GetName(), Names);
271 Объявляет — FNiagaraTypeDefinition VarType = CastChecked<UEdGraphSchema_Niagara>(GetSchema())->PinToTypeDefinition(RenamedPin);
272 Объявляет — FNiagaraVariable Var(VarType, *OldName);
274 Объявляет — UNiagaraGraph* Graph = GetNiagaraGraph();
275 Вызывает Graph->RenameParameterFromPin(Var, NewUniqueName, RenamedPin)
277 Если (RenamedPin == PinPendingRename)
279   Записывает в PinPendingRename значение nullptr
```

<a id="sym-385508"></a>

## UNiagaraNodeParameterMapBase::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 284 · function

```
void UNiagaraNodeParameterMapBase::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 284–323

```
286 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
288 Объявляет — UEdGraphPin* Pin = const_cast<UEdGraphPin*>(Context->Pin);
289 Если (Pin && !IsAddPin(Pin))
292   Объявляет — FNiagaraVariable Var = CastChecked<UEdGraphSchema_Niagara>(GetSchema())->PinToNiagaraVariable(Pin);
293   Объявляет — const UNiagaraGraph* Graph = GetNiagaraGraph();
295   Объявляет — UNiagaraNodeParameterMapBase* NonConstThis = const_cast<UNiagaraNodeParameterMapBase*>(this);
296   Объявляет — UEdGraphPin* NonConstPin = const_cast<UEdGraphPin*>(Context->Pin);
298   Объявляет — FToolMenuSection& EditSection = Menu->FindOrAddSection("EditPin");
300   Вызывает EditSection.AddSubMenu( "ChangeNamespace", LOCTEXT("ChangeNamespace", "Change Namespace"), LOCTEXT("ChangeNamespaceToolTip", "Change the namespace for this parameter pin."), FNewToolMenuDelegate::CreateUObject(NonConstThis, &UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin, NonConstPin))
306   Вызывает EditSection.AddSubMenu( "ChangeNamespaceModifier", LOCTEXT("ChangeNamespaceModifier", "Change Namespace Modifier"), LOCTEXT("ChangeNamespaceModifierToolTip", "Change the namespace modifier for this parameter pin."), FNewToolMenuDelegate::CreateUObject(NonConstThis, &UNiagaraNodeParameterMapBase::GetChangeNamespaceModifierSubMenuForPin, NonConstPin))
314   Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchema_NiagaraParamAction", LOCTEXT("EditPinMenuHeader", "Parameters"));
315   Вызывает Section.AddMenuEntry( "SelectParameter", LOCTEXT("SelectParameterPin", "Select parameter"), LOCTEXT("SelectParameterPinToolTip", "Select this parameter in the paramter panel"), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(NonConstThis, &UNiagaraNodeParameterMapBase::SelectParameterFromPin, Context->Pin)))
```

<a id="sym-385509"></a>

## UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 325 · function

```
void UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin(UToolMenu * Menu,UEdGraphPin * InPin)
```

AST · строки 325–341

```
327 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
329 Объявляет — TArray<FNiagaraParameterUtilities::FChangeNamespaceMenuData> MenuData;
330 Вызывает FNiagaraParameterUtilities::GetChangeNamespaceMenuData(InPin->PinName, FNiagaraParameterUtilities::EParameterContext::Script, MenuData)
331 Перебор — for(const FNiagaraParameterUtilities::FChangeNamespaceMenuData& MenuDataItem : MenuData)
333   Объявляет — bool bCanChange = MenuDataItem.bCanChange;
334   Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::ChangeNamespaceForPin, InPin, MenuDataItem.Metadata), FCanExecuteAction::CreateLambda([bCanChange]() { return bCanChange; }));
338   Объявляет — TSharedRef<SWidget> MenuItemWidget = FNiagaraParameterUtilities::CreateNamespaceMenuItemWidget(MenuDataItem.NamespaceParameterName, MenuDataItem.CanChangeToolTip);
339   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(NAME_None, Action, MenuItemWidget))
```

<a id="sym-385510"></a>

## UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin::__anonf6cbc35c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 336 · function

```
UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin::__anonf6cbc35c0102()
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [bCanChange]
336 Возвращает bCanChange
```

<a id="sym-385511"></a>

## UNiagaraNodeParameterMapBase::ChangeNamespaceForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 343 · function

```
void UNiagaraNodeParameterMapBase::ChangeNamespaceForPin(UEdGraphPin * InPin,FNiagaraNamespaceMetadata NewNamespaceMetadata)
```

AST · строки 343–351

```
345 Объявляет — FName NewName = FNiagaraParameterUtilities::ChangeNamespace(InPin->PinName, NewNamespaceMetadata);
346 Если (NewName != NAME_None)
348   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeNamespaceTransaction", "Change parameter namespace"));
349   Вызывает CommitEditablePinName(FText::FromName(NewName), InPin)
```

<a id="sym-385512"></a>

## UNiagaraNodeParameterMapBase::SelectParameterFromPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 353 · function

```
void UNiagaraNodeParameterMapBase::SelectParameterFromPin(const UEdGraphPin * InPin)
```

AST · строки 353–375

```
355 Объявляет — UNiagaraGraph* NiagaraGraph = GetNiagaraGraph();
356 Если (NiagaraGraph && InPin)
358   Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(NiagaraGraph->GetSchema());
359   Если (Schema)
361     Если (IsAddPin(InPin))
363       Завершает вызов без значения
366     Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(InPin);
367     Объявляет — FNiagaraVariable PinVariable = FNiagaraVariable(TypeDef, InPin->PinName);
368     Объявляет — TObjectPtr<UNiagaraScriptVariable>* PinAssociatedScriptVariable = NiagaraGraph->GetAllMetaData().Find(PinVariable);
369     Если (PinAssociatedScriptVariable != nullptr)
371       Вызывает NiagaraGraph->OnSubObjectSelectionChanged().Broadcast(*PinAssociatedScriptVariable)
```

<a id="sym-385513"></a>

## UNiagaraNodeParameterMapBase::DoesParameterExistOnNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 377 · function

```
bool UNiagaraNodeParameterMapBase::DoesParameterExistOnNode(FNiagaraVariable Parameter)
```

AST · строки 377–393

```
379 Перебор — for(UEdGraphPin* Pin : Pins)
381   Если (Pin->PinType.PinSubCategory == ParameterPinSubCategory)
383     Объявляет — FNiagaraVariable CandidateVariable = UEdGraphSchema_Niagara::PinToNiagaraVariable(Pin);
385     Если (CandidateVariable == Parameter)
387       Возвращает true
392 Возвращает false
```

<a id="sym-385514"></a>

## UNiagaraNodeParameterMapBase::GetChangeNamespaceModifierSubMenuForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 395 · function

```
void UNiagaraNodeParameterMapBase::GetChangeNamespaceModifierSubMenuForPin(UToolMenu * Menu,UEdGraphPin * InPin)
```

AST · строки 395–436

```
397 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
399 Объявляет — TArray<FName> OptionalNamespaceModifiers;
400 Вызывает FNiagaraParameterUtilities::GetOptionalNamespaceModifiers(InPin->PinName, FNiagaraParameterUtilities::EParameterContext::Script, OptionalNamespaceModifiers)
401 Перебор — for (FName OptionalNamespaceModifier : OptionalNamespaceModifiers)
403   Объявляет — TAttribute<FText> SetToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject( this, &UNiagaraNodeParameterMapBase::GetSetNamespaceModifierForPinToolTip, (const UEdGraphPin*)InPin, OptionalNamespaceModifier));
405   Вызывает Section.AddMenuEntry( OptionalNamespaceModifier, FText::FromName(OptionalNamespaceModifier), SetToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::SetNamespaceModifierForPin, InPin, OptionalNamespaceModifier), FCanExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::CanSetNamespaceModifierForPin, (const UEdGraphPin*)InPin, OptionalNamespaceModifier)))
415 Объявляет — TAttribute<FText> SetCustomToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject( this, &UNiagaraNodeParameterMapBase::GetSetCustomNamespaceModifierForPinToolTip, (const UEdGraphPin*)InPin));
417 Вызывает Section.AddMenuEntry( "AddCustomNamespaceModifier", LOCTEXT("SetCustomNamespaceModifierForPin", "Custom..."), SetCustomToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::SetCustomNamespaceModifierForPin, InPin), FCanExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::CanSetCustomNamespaceModifierForPin, (const UEdGraphPin*)InPin)))
426 Объявляет — TAttribute<FText> SetNoneToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject( this, &UNiagaraNodeParameterMapBase::GetSetNamespaceModifierForPinToolTip, (const UEdGraphPin*)InPin, FName(NAME_None)));
428 Вызывает Section.AddMenuEntry( "AddNoneNamespaceModifier", LOCTEXT("SetNoneNamespaceModifierForPin", "Clear"), SetNoneToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::SetNamespaceModifierForPin, InPin, FName(NAME_None)), FCanExecuteAction::CreateUObject(this, &UNiagaraNodeParameterMapBase::CanSetNamespaceModifierForPin, (const UEdGraphPin*)InPin, FName(NAME_None))))
```

<a id="sym-385515"></a>

## UNiagaraNodeParameterMapBase::GetSetNamespaceModifierForPinToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 438 · function

```
FText UNiagaraNodeParameterMapBase::GetSetNamespaceModifierForPinToolTip(const UEdGraphPin * InPin,FName InNamespaceModifier) const
```

AST · строки 438–443

```
440 Объявляет — FText SetMessage;
441 Вызывает FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(InPin->PinName, InNamespaceModifier, SetMessage)
442 Возвращает SetMessage
```

<a id="sym-385516"></a>

## UNiagaraNodeParameterMapBase::CanSetNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 445 · function

```
bool UNiagaraNodeParameterMapBase::CanSetNamespaceModifierForPin(const UEdGraphPin * InPin,FName InNamespaceModifier) const
```

AST · строки 445–449

```
447 Объявляет — FText Unused;
448 Возвращает FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(InPin->PinName, InNamespaceModifier, Unused)
```

<a id="sym-385517"></a>

## UNiagaraNodeParameterMapBase::SetNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 451 · function

```
void UNiagaraNodeParameterMapBase::SetNamespaceModifierForPin(UEdGraphPin * InPin,FName InNamespaceModifier)
```

AST · строки 451–459

```
453 Объявляет — FName NewName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(InPin->PinName, InNamespaceModifier);
454 Если (NewName != NAME_None)
456   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNamespaceModifierTransaction", "Add namespace modifier"));
457   Вызывает CommitEditablePinName(FText::FromName(NewName), InPin)
```

<a id="sym-385518"></a>

## UNiagaraNodeParameterMapBase::GetSetCustomNamespaceModifierForPinToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 461 · function

```
FText UNiagaraNodeParameterMapBase::GetSetCustomNamespaceModifierForPinToolTip(const UEdGraphPin * InPin) const
```

AST · строки 461–466

```
463 Объявляет — FText SetMessage;
464 Вызывает FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(InPin->PinName, SetMessage)
465 Возвращает SetMessage
```

<a id="sym-385519"></a>

## UNiagaraNodeParameterMapBase::CanSetCustomNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 468 · function

```
bool UNiagaraNodeParameterMapBase::CanSetCustomNamespaceModifierForPin(const UEdGraphPin * InPin) const
```

AST · строки 468–472

```
470 Объявляет — FText Unused;
471 Возвращает FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(InPin->PinName, Unused)
```

<a id="sym-385520"></a>

## UNiagaraNodeParameterMapBase::SetCustomNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.cpp, строка 474 · function

```
void UNiagaraNodeParameterMapBase::SetCustomNamespaceModifierForPin(UEdGraphPin * InPin)
```

AST · строки 474–486

```
476 Объявляет — FName NewName = FNiagaraParameterUtilities::SetCustomNamespaceModifier(InPin->PinName);
477 Если (NewName != NAME_None)
479   Если (NewName != InPin->PinName)
481     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddCustomNamespaceModifierTransaction", "Add custom namespace modifier"));
482     Вызывает CommitEditablePinName(FText::FromName(NewName), InPin)
484   Вызывает SetIsPinEditNamespaceModifierPending(InPin, true)
```

<a id="sym-385521"></a>

## UNiagaraNodeParameterMapBase::UNiagaraNodeParameterMapBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 19 · prototype

```
UNiagaraNodeParameterMapBase::UNiagaraNodeParameterMapBase()
```

[Разбор связанной реализации](symbols-0386.md#sym-385495)

<a id="sym-385522"></a>

## UNiagaraNodeParameterMapBase::GetParameterMaps

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 24 · prototype

```
TArray<FNiagaraParameterMapHistory> UNiagaraNodeParameterMapBase::GetParameterMaps(const UNiagaraGraph * InGraph)
```

[Разбор связанной реализации](symbols-0386.md#sym-385496)

Комментарий исходника

```
Traverse the graph looking for the history of the parameter map specified by the input pin. This will return the list of variables discovered, any per-variable warnings (type mismatches, etc)
encountered per variable, and an array of pins encountered in order of traversal outward from the input pin.
```

<a id="sym-385523"></a>

## UNiagaraNodeParameterMapBase::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 26 · prototype

```
bool UNiagaraNodeParameterMapBase::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385497)

<a id="sym-385524"></a>

## UNiagaraNodeParameterMapBase::GetPinDescriptionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 29 · prototype

```
FText UNiagaraNodeParameterMapBase::GetPinDescriptionText(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385498)

Комментарий исходника

```
Gets the description text for a pin.
```

<a id="sym-385525"></a>

## UNiagaraNodeParameterMapBase::PinDescriptionTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 32 · prototype

```
void UNiagaraNodeParameterMapBase::PinDescriptionTextCommitted(const FText & Text,ETextCommit::Type CommitType,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385499)

Комментарий исходника

```
Called when a pin's description text is committed.
```

<a id="sym-385526"></a>

## UNiagaraNodeParameterMapBase::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 34 · prototype

```
void UNiagaraNodeParameterMapBase::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385508)

<a id="sym-385527"></a>

## UNiagaraNodeParameterMapBase::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 35 · prototype

```
void UNiagaraNodeParameterMapBase::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385500)

<a id="sym-385528"></a>

## UNiagaraNodeParameterMapBase::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 36 · function

```
bool UNiagaraNodeParameterMapBase::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-385529"></a>

## UNiagaraNodeParameterMapBase::SetPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 38 · prototype

```
void UNiagaraNodeParameterMapBase::SetPinName(UEdGraphPin * InPin,const FName & InName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385501)

<a id="sym-385530"></a>

## UNiagaraNodeParameterMapBase::CanRenamePinFromContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 40 · function

```
bool UNiagaraNodeParameterMapBase::CanRenamePinFromContextMenu(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-385531"></a>

## UNiagaraNodeParameterMapBase::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 42 · prototype

```
bool UNiagaraNodeParameterMapBase::CanRenamePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385502)

<a id="sym-385532"></a>

## UNiagaraNodeParameterMapBase::GetNewPinDefaultNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 44 · function

```
FName UNiagaraNodeParameterMapBase::GetNewPinDefaultNamespace() const
```

AST · строки 44–44

```
44 Возвращает PARAM_MAP_LOCAL_MODULE_STR
```

<a id="sym-385533"></a>

## UNiagaraNodeParameterMapBase::GetIsPinEditNamespaceModifierPending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 46 · prototype

```
bool UNiagaraNodeParameterMapBase::GetIsPinEditNamespaceModifierPending(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385503)

<a id="sym-385534"></a>

## UNiagaraNodeParameterMapBase::SetIsPinEditNamespaceModifierPending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 48 · prototype

```
void UNiagaraNodeParameterMapBase::SetIsPinEditNamespaceModifierPending(const UEdGraphPin * Pin,bool bInIsEditNamespaceModifierPending)
```

[Разбор связанной реализации](symbols-0386.md#sym-385504)

<a id="sym-385535"></a>

## UNiagaraNodeParameterMapBase::CanHandleDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 50 · prototype

```
bool UNiagaraNodeParameterMapBase::CanHandleDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0386.md#sym-385505)

<a id="sym-385536"></a>

## UNiagaraNodeParameterMapBase::HandleDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 52 · prototype

```
bool UNiagaraNodeParameterMapBase::HandleDropOperation(TSharedPtr<FDragDropOperation> DropOperation)
```

[Разбор связанной реализации](symbols-0386.md#sym-385506)

<a id="sym-385537"></a>

## UNiagaraNodeParameterMapBase::DoesParameterExistOnNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 54 · prototype

```
bool UNiagaraNodeParameterMapBase::DoesParameterExistOnNode(FNiagaraVariable Parameter)
```

[Разбор связанной реализации](symbols-0386.md#sym-385513)

<a id="sym-385538"></a>

## UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 56 · prototype

```
void UNiagaraNodeParameterMapBase::GetChangeNamespaceSubMenuForPin(UToolMenu * Menu,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385509)

<a id="sym-385539"></a>

## UNiagaraNodeParameterMapBase::ChangeNamespaceForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 57 · prototype

```
void UNiagaraNodeParameterMapBase::ChangeNamespaceForPin(UEdGraphPin * InPin,FNiagaraNamespaceMetadata NewNamespaceMetadata)
```

[Разбор связанной реализации](symbols-0386.md#sym-385511)

<a id="sym-385540"></a>

## UNiagaraNodeParameterMapBase::SelectParameterFromPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 59 · prototype

```
void UNiagaraNodeParameterMapBase::SelectParameterFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385512)

<a id="sym-385541"></a>

## UNiagaraNodeParameterMapBase::GetChangeNamespaceModifierSubMenuForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 61 · prototype

```
void UNiagaraNodeParameterMapBase::GetChangeNamespaceModifierSubMenuForPin(UToolMenu * Menu,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385514)

<a id="sym-385542"></a>

## UNiagaraNodeParameterMapBase::GetSetNamespaceModifierForPinToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 63 · prototype

```
FText UNiagaraNodeParameterMapBase::GetSetNamespaceModifierForPinToolTip(const UEdGraphPin * InPin,FName InNamespaceModifier) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385515)

<a id="sym-385543"></a>

## UNiagaraNodeParameterMapBase::CanSetNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 64 · prototype

```
bool UNiagaraNodeParameterMapBase::CanSetNamespaceModifierForPin(const UEdGraphPin * InPin,FName InNamespaceModifier) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385516)

<a id="sym-385544"></a>

## UNiagaraNodeParameterMapBase::SetNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 65 · prototype

```
void UNiagaraNodeParameterMapBase::SetNamespaceModifierForPin(UEdGraphPin * InPin,FName InNamespaceModifier)
```

[Разбор связанной реализации](symbols-0386.md#sym-385517)

<a id="sym-385545"></a>

## UNiagaraNodeParameterMapBase::GetSetCustomNamespaceModifierForPinToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 67 · prototype

```
FText UNiagaraNodeParameterMapBase::GetSetCustomNamespaceModifierForPinToolTip(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385518)

<a id="sym-385546"></a>

## UNiagaraNodeParameterMapBase::CanSetCustomNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 68 · prototype

```
bool UNiagaraNodeParameterMapBase::CanSetCustomNamespaceModifierForPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385519)

<a id="sym-385547"></a>

## UNiagaraNodeParameterMapBase::SetCustomNamespaceModifierForPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 69 · prototype

```
void UNiagaraNodeParameterMapBase::SetCustomNamespaceModifierForPin(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385520)

<a id="sym-385548"></a>

## UNiagaraNodeParameterMapBase::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapBase.h, строка 71 · prototype

```
void UNiagaraNodeParameterMapBase::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385507)

<a id="sym-385549"></a>

## UNiagaraNodeParameterMapFor::UNiagaraNodeParameterMapFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 13 · function

```
UNiagaraNodeParameterMapFor::UNiagaraNodeParameterMapFor()
```

AST · строки 13–16

```
13 Инициализирует — : UNiagaraNodeParameterMapSet()
15 Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("NodeExperimental", "This node is marked as experimental, use with care!")
```

<a id="sym-385550"></a>

## UNiagaraNodeParameterMapFor::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 18 · function

```
void UNiagaraNodeParameterMapFor::AllocateDefaultPins()
```

AST · строки 18–27

```
20 Записывает в PinPendingRename значение nullptr
21 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
22 Вызывает CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::SourcePinName.ToString())
23 Объявляет — UEdGraphPin* IterationPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetIntDef()), TEXT("Iteration Count"));
24 Записывает в IterationPin->PinToolTip значение TEXT("How often the for loop should be executed - will only be evaluated once before executing the loop!")
25 Вызывает CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::DestPinName.ToString())
26 Вызывает CreateAddPin(EGPD_Input)
```

<a id="sym-385551"></a>

## UNiagaraNodeParameterMapFor::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 29 · function

```
void UNiagaraNodeParameterMapFor::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 29–39

```
31 Объявляет — FPinCollectorArray InputPins;
32 Вызывает GetInputPins(InputPins)
33 Если (&Pin == InputPins[1])
35   Записывает в HoverTextOut значение LOCTEXT("IterationCountPinTooltip", "How often the loop should be executed - will only be evaluated once before executing the loop!").ToString()
36   Завершает вызов без значения
38 Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
```

<a id="sym-385552"></a>

## UNiagaraNodeParameterMapFor::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 41 · function

```
bool UNiagaraNodeParameterMapFor::CanModifyPin(const UEdGraphPin * Pin) const
```

AST · строки 41–58

```
43 Если (Super::CanModifyPin(Pin) == false)
45   Возвращает false
48 Объявляет — FPinCollectorArray InputPins;
49 Вызывает GetInputPins(InputPins)
52 Если (Pin == InputPins[1])
54   Возвращает false
57 Возвращает true
```

<a id="sym-385553"></a>

## UNiagaraNodeParameterMapFor::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 60 · function

```
void UNiagaraNodeParameterMapFor::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 60–80

```
62 Объявляет — FPinCollectorArray InputPins;
63 Вызывает GetInputPins(InputPins)
64 Если (Translator)
66   Если (Translator->GetSimulationTarget() == ENiagaraSimTarget::GPUComputeSim)
68     Объявляет — const int32 IterationCount = Translator->CompileInputPin(InputPins[1]);
69     Вызывает Translator->ParameterMapForBegin(this, IterationCount)
71     Вызывает UNiagaraNodeParameterMapSet::Compile(Translator, Outputs)
73     Вызывает Translator->ParameterMapForEnd(this)
75   Иначе
77     Вызывает UNiagaraNodeParameterMapSet::Compile(Translator, Outputs)
```

<a id="sym-385554"></a>

## UNiagaraNodeParameterMapFor::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 82 · function

```
FText UNiagaraNodeParameterMapFor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UNiagaraNodeParameterMapForName", "Map For". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает LOCTEXT("UNiagaraNodeParameterMapForName", "Map For")
```

<a id="sym-385555"></a>

## UNiagaraNodeParameterMapFor::SkipPinCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 87 · function

```
bool UNiagaraNodeParameterMapFor::SkipPinCompilation(UEdGraphPin * Pin) const
```

AST · строки 87–92

```
89 Объявляет — FPinCollectorArray InputPins;
90 Вызывает GetInputPins(InputPins)
91 Возвращает Pin == InputPins[1]
```

<a id="sym-385556"></a>

## UNiagaraNodeParameterMapForWithContinue::UNiagaraNodeParameterMapForWithContinue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 94 · function

```
UNiagaraNodeParameterMapForWithContinue::UNiagaraNodeParameterMapForWithContinue()
```

AST · строки 94–97

```
94 Инициализирует — : UNiagaraNodeParameterMapFor()
96 Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("NodeExperimental", "This node is marked as experimental, use with care!")
```

<a id="sym-385557"></a>

## UNiagaraNodeParameterMapForWithContinue::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 99 · function

```
void UNiagaraNodeParameterMapForWithContinue::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 99–123

```
101 Объявляет — FPinCollectorArray InputPins;
102 Вызывает GetInputPins(InputPins)
103 Если (Translator)
105   Если (Translator->GetSimulationTarget() == ENiagaraSimTarget::GPUComputeSim)
107     Объявляет — const int32 IterationCount = Translator->CompileInputPin(InputPins[1]);
109     Вызывает Translator->ParameterMapForBegin(this, IterationCount)
111     Объявляет — const int32 IterationEnabledChunk = Translator->CompileInputPin(InputPins[2]);
112     Вызывает Translator->ParameterMapForContinue(this, IterationEnabledChunk)
114     Вызывает UNiagaraNodeParameterMapSet::Compile(Translator, Outputs)
116     Вызывает Translator->ParameterMapForEnd(this)
118   Иначе
120     Вызывает UNiagaraNodeParameterMapSet::Compile(Translator, Outputs)
```

<a id="sym-385558"></a>

## UNiagaraNodeParameterMapForWithContinue::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 125 · function

```
void UNiagaraNodeParameterMapForWithContinue::AllocateDefaultPins()
```

AST · строки 125–134

```
127 Записывает в PinPendingRename значение nullptr
128 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
129 Вызывает CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::SourcePinName.ToString())
130 Вызывает CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetIntDef()), TEXT("Iteration Count"))
131 Вызывает CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetBoolDef()), TEXT("Iteration Enabled"))
132 Вызывает CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::DestPinName.ToString())
133 Вызывает CreateAddPin(EGPD_Input)
```

<a id="sym-385559"></a>

## UNiagaraNodeParameterMapForWithContinue::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 136 · function

```
FText UNiagaraNodeParameterMapForWithContinue::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UNiagaraNodeParameterMapForWithContinueName", "Map For With Continue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает LOCTEXT("UNiagaraNodeParameterMapForWithContinueName", "Map For With Continue")
```

<a id="sym-385560"></a>

## UNiagaraNodeParameterMapForWithContinue::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 141 · function

```
void UNiagaraNodeParameterMapForWithContinue::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 141–151

```
143 Объявляет — FPinCollectorArray InputPins;
144 Вызывает GetInputPins(InputPins)
145 Если (&Pin == InputPins[2])
147   Записывает в HoverTextOut значение LOCTEXT("IterationEnabledPinTooltip", "If set to false the loop will continue with the next iteration and execute no code - will be evaluated at the *start* of every iteration.").ToString()
148   Завершает вызов без значения
150 Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
```

<a id="sym-385561"></a>

## UNiagaraNodeParameterMapForWithContinue::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 153 · function

```
bool UNiagaraNodeParameterMapForWithContinue::CanModifyPin(const UEdGraphPin * Pin) const
```

AST · строки 153–170

```
155 Если (Super::CanModifyPin(Pin) == false)
157   Возвращает false
160 Объявляет — FPinCollectorArray InputPins;
161 Вызывает GetInputPins(InputPins)
164 Если (Pin == InputPins[1] || Pin == InputPins[2])
166   Возвращает false
169 Возвращает true
```

<a id="sym-385562"></a>

## UNiagaraNodeParameterMapForWithContinue::SkipPinCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 172 · function

```
bool UNiagaraNodeParameterMapForWithContinue::SkipPinCompilation(UEdGraphPin * Pin) const
```

AST · строки 172–177

```
174 Объявляет — FPinCollectorArray InputPins;
175 Вызывает GetInputPins(InputPins)
176 Возвращает Pin == InputPins[1] || Pin == InputPins[2]
```

<a id="sym-385563"></a>

## UNiagaraNodeParameterMapForIndex::UNiagaraNodeParameterMapForIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 179 · function

```
UNiagaraNodeParameterMapForIndex::UNiagaraNodeParameterMapForIndex()
```

AST · строки 179–182

```
179 Инициализирует — : UNiagaraNode()
181 Записывает в UEdGraphNode::NodeUpgradeMessage значение LOCTEXT("NodeExperimental", "This node is marked as experimental, use with care!")
```

<a id="sym-385564"></a>

## UNiagaraNodeParameterMapForIndex::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 184 · function

```
void UNiagaraNodeParameterMapForIndex::AllocateDefaultPins()
```

AST · строки 184–188

```
186 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
187 Вызывает CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetIntDef()), TEXT("Module.Current Iteration"))
```

<a id="sym-385565"></a>

## UNiagaraNodeParameterMapForIndex::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 190 · function

```
FText UNiagaraNodeParameterMapForIndex::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UNiagaraNodeParameterMapForIndex", "Map For Index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает LOCTEXT("UNiagaraNodeParameterMapForIndex", "Map For Index")
```

<a id="sym-385566"></a>

## UNiagaraNodeParameterMapForIndex::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.cpp, строка 195 · function

```
void UNiagaraNodeParameterMapForIndex::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 195–210

```
197 Если (Translator)
199   Если (Translator->GetSimulationTarget() == ENiagaraSimTarget::GPUComputeSim)
201     Вызывает Outputs.Add(Translator->ParameterMapForInnerIndex())
203   Иначе
205     Объявляет — FNiagaraVariable Constant(FNiagaraTypeDefinition::GetIntDef(), TEXT("Constant"));
206     Вызывает Constant.SetValue(0)
207     Вызывает Outputs.Add(Translator->GetConstant(Constant))
```

<a id="sym-385567"></a>

## UNiagaraNodeParameterMapFor::UNiagaraNodeParameterMapFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 16 · prototype

```
UNiagaraNodeParameterMapFor::UNiagaraNodeParameterMapFor()
```

[Разбор связанной реализации](symbols-0386.md#sym-385549)

<a id="sym-385568"></a>

## UNiagaraNodeParameterMapFor::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 18 · prototype

```
void UNiagaraNodeParameterMapFor::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385550)

<a id="sym-385569"></a>

## UNiagaraNodeParameterMapFor::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 20 · prototype

```
void UNiagaraNodeParameterMapFor::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385553)

<a id="sym-385570"></a>

## UNiagaraNodeParameterMapFor::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 22 · prototype

```
FText UNiagaraNodeParameterMapFor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385554)

<a id="sym-385571"></a>

## UNiagaraNodeParameterMapFor::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 23 · function

```
bool UNiagaraNodeParameterMapFor::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-385572"></a>

## UNiagaraNodeParameterMapFor::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 24 · prototype

```
void UNiagaraNodeParameterMapFor::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385551)

<a id="sym-385573"></a>

## UNiagaraNodeParameterMapFor::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 27 · prototype

```
bool UNiagaraNodeParameterMapFor::CanModifyPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385552)

<a id="sym-385574"></a>

## UNiagaraNodeParameterMapFor::SkipPinCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 29 · prototype

```
bool UNiagaraNodeParameterMapFor::SkipPinCompilation(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385555)

<a id="sym-385575"></a>

## UNiagaraNodeParameterMapForWithContinue::UNiagaraNodeParameterMapForWithContinue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 38 · prototype

```
UNiagaraNodeParameterMapForWithContinue::UNiagaraNodeParameterMapForWithContinue()
```

[Разбор связанной реализации](symbols-0386.md#sym-385556)

<a id="sym-385576"></a>

## UNiagaraNodeParameterMapForWithContinue::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 40 · prototype

```
void UNiagaraNodeParameterMapForWithContinue::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385558)

<a id="sym-385577"></a>

## UNiagaraNodeParameterMapForWithContinue::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 41 · prototype

```
void UNiagaraNodeParameterMapForWithContinue::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385557)

<a id="sym-385578"></a>

## UNiagaraNodeParameterMapForWithContinue::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 42 · prototype

```
FText UNiagaraNodeParameterMapForWithContinue::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385559)

<a id="sym-385579"></a>

## UNiagaraNodeParameterMapForWithContinue::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 43 · function

```
bool UNiagaraNodeParameterMapForWithContinue::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-385580"></a>

## UNiagaraNodeParameterMapForWithContinue::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 44 · prototype

```
void UNiagaraNodeParameterMapForWithContinue::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385560)

<a id="sym-385581"></a>

## UNiagaraNodeParameterMapForWithContinue::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 47 · prototype

```
bool UNiagaraNodeParameterMapForWithContinue::CanModifyPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385561)

<a id="sym-385582"></a>

## UNiagaraNodeParameterMapForWithContinue::SkipPinCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 48 · prototype

```
bool UNiagaraNodeParameterMapForWithContinue::SkipPinCompilation(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385562)

<a id="sym-385583"></a>

## UNiagaraNodeParameterMapForIndex::UNiagaraNodeParameterMapForIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 57 · prototype

```
UNiagaraNodeParameterMapForIndex::UNiagaraNodeParameterMapForIndex()
```

[Разбор связанной реализации](symbols-0386.md#sym-385563)

<a id="sym-385584"></a>

## UNiagaraNodeParameterMapForIndex::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 59 · prototype

```
void UNiagaraNodeParameterMapForIndex::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385564)

<a id="sym-385585"></a>

## UNiagaraNodeParameterMapForIndex::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 60 · prototype

```
FText UNiagaraNodeParameterMapForIndex::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385565)

<a id="sym-385586"></a>

## UNiagaraNodeParameterMapForIndex::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapFor.h, строка 61 · prototype

```
void UNiagaraNodeParameterMapForIndex::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385566)

<a id="sym-385587"></a>

## UNiagaraNodeParameterMapGet::UNiagaraNodeParameterMapGet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 23 · function

```
UNiagaraNodeParameterMapGet::UNiagaraNodeParameterMapGet()
```

AST · строки 23–26

```
23 Инициализирует — : UNiagaraNodeParameterMapBase()
24 Пустое тело функции.
```

<a id="sym-385588"></a>

## UNiagaraNodeParameterMapGet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 29 · function

```
void UNiagaraNodeParameterMapGet::AllocateDefaultPins()
```

AST · строки 29–35

```
31 Записывает в PinPendingRename значение nullptr
32 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
33 Вызывает CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::SourcePinName.ToString())
34 Вызывает CreateAddPin(EGPD_Output)
```

<a id="sym-385589"></a>

## UNiagaraNodeParameterMapGet::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 38 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeParameterMapGet::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphParameterMapGetNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает SNew(SNiagaraGraphParameterMapGetNode, this)
```

<a id="sym-385590"></a>

## UNiagaraNodeParameterMapGet::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 43 · function

```
bool UNiagaraNodeParameterMapGet::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

AST · строки 43–48

```
45 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
46 Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(GraphPinObj);
47 Возвращает TypeDef.IsValid() && GraphPinObj && GraphPinObj->Direction == EGPD_Output && CanRenamePin(GraphPinObj)
```

<a id="sym-385591"></a>

## UNiagaraNodeParameterMapGet::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 50 · function

```
bool UNiagaraNodeParameterMapGet::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

AST · строки 50–65

```
52 Если (GraphPinObj == PinPendingRename && GraphPinObj->Direction == EEdGraphPinDirection::EGPD_Output)
54   Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
55   Объявляет — FNiagaraVariable Var = Schema->PinToNiagaraVariable(GraphPinObj);
56   Если (!FNiagaraConstants::IsNiagaraConstant(Var))
57     Возвращает true
58   Иначе
59     Возвращает false
61 Иначе
63   Возвращает false
```

<a id="sym-385592"></a>

## UNiagaraNodeParameterMapGet::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 68 · function

```
bool UNiagaraNodeParameterMapGet::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

AST · строки 68–92

```
70 Если (InName.IsEmptyOrWhitespace() && InGraphPinObj->Direction == EEdGraphPinDirection::EGPD_Output)
72   Записывает в OutErrorMessage значение LOCTEXT("InvalidName", "Invalid pin name")
73   Возвращает false
76 Объявляет — UNiagaraScriptVariable* ExistingScriptVariable = GetNiagaraGraph()->GetScriptVariable(FName(InName.ToString()));
77 Если (ExistingScriptVariable != nullptr)
80   Если (ExistingScriptVariable->Variable.GetType() == UEdGraphSchema_Niagara::PinToTypeDefinition(InGraphPinObj))
82     Возвращает true
84   Иначе
86     Записывает в OutErrorMessage значение LOCTEXT("InvalidName_VariableExistsDifferentType", "This variable already exists with a different type.\nChoose another name.")
87     Возвращает false
91 Возвращает true
```

<a id="sym-385593"></a>

## UNiagaraNodeParameterMapGet::CreateDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 94 · function

```
UEdGraphPin * UNiagaraNodeParameterMapGet::CreateDefaultPin(UEdGraphPin * OutputPin)
```

AST · строки 94–159

```
96 Если (OutputPin == nullptr)
98   Возвращает nullptr
101 Объявляет — UEdGraphPin* DefaultPin = CreatePin(EEdGraphPinDirection::EGPD_Input, OutputPin->PinType, TEXT(""));
104 Объявляет — FName OutName;
105 Если (FNiagaraEditorUtilities::DecomposeVariableNamespace(OutputPin->GetFName(), OutName).Num() == 0)
107   Записывает в OutputPin->PinName значение FName(FNiagaraConstants::LocalNamespace.ToString() + "." + OutputPin->GetName())
111 Записывает в DefaultPin->bNotConnectable значение true
112 Записывает в DefaultPin->bDefaultValueIsReadOnly значение true
114 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
115 Объявляет — const FNiagaraTypeDefinition NiagaraType = Schema->PinToTypeDefinition(OutputPin);
116 Объявляет — const bool bNeedsValue = NiagaraType.IsDataInterface() == false && NiagaraType.IsUObject() == false;
117 Объявляет — const FNiagaraVariable Var = Schema->PinToNiagaraVariable(OutputPin, bNeedsValue);
119 Объявляет — FString PinDefaultValue;
120 Если (Schema->TryGetPinDefaultValueFromNiagaraVariable(Var, PinDefaultValue))
122   Записывает в DefaultPin->DefaultValue значение PinDefaultValue
124   Записывает в DefaultPin->AutogeneratedDefaultValue значение PinDefaultValue
128 Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(GetGraph()))
130   Объявляет — TOptional<ENiagaraDefaultMode> DefaultMode = Graph->GetDefaultMode(Var);
131   Объявляет — TOptional<FNiagaraVariable> ScriptVariable = Graph->GetVariable(Var);
133   Если (DefaultMode && ScriptVariable)
135     Если (*DefaultMode == ENiagaraDefaultMode::Value && ScriptVariable->IsValid() && ScriptVariable->IsDataAllocated())
137       Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
138       Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(ScriptVariable->GetType());
139       Если (bNeedsValue && TypeEditorUtilities.IsValid() && TypeEditorUtilities->CanHandlePinDefaults())
141         Записывает в DefaultPin->DefaultValue значение TypeEditorUtilities->GetPinDefaultStringFromValue(*ScriptVariable)
147 Если (!OutputPin->PersistentGuid.IsValid())
149   Записывает в OutputPin->PersistentGuid значение FGuid::NewGuid()
151 Если (!DefaultPin->PersistentGuid.IsValid())
153   Записывает в DefaultPin->PersistentGuid значение FGuid::NewGuid()
155 Вызывает PinOutputToPinDefaultPersistentId.Add(OutputPin->PersistentGuid, DefaultPin->PersistentGuid)
157 Вызывает SynchronizeDefaultInputPin(DefaultPin)
158 Возвращает DefaultPin
```

<a id="sym-385594"></a>

## UNiagaraNodeParameterMapGet::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 161 · function

```
void UNiagaraNodeParameterMapGet::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

AST · строки 161–173

```
163 Вызывает UNiagaraNodeParameterMapBase::OnPinRenamed(RenamedPin, OldName)
165 Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin(RenamedPin);
166 Если (DefaultPin)
168   Вызывает DefaultPin->Modify()
169   Вызывает SynchronizeDefaultInputPin(DefaultPin)
172 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385595"></a>

## UNiagaraNodeParameterMapGet::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 175 · function

```
void UNiagaraNodeParameterMapGet::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

AST · строки 175–199

```
177 Объявляет — FGuid PersistentGuidKey;
178 Если (UEdGraphPin* DefaultPin = GetDefaultPin(InRemovedPin))
180   Записывает в PersistentGuidKey значение InRemovedPin->PersistentGuid
182   Если (!InRemovedPin->bOrphanedPin)
184     Вызывает RemovePin(DefaultPin)
188 Если (UEdGraphPin* OutputPin = GetOutputPinForDefault(InRemovedPin))
190   Записывает в PersistentGuidKey значение OutputPin->PersistentGuid
193 Если (PersistentGuidKey.IsValid() && PinOutputToPinDefaultPersistentId.Contains(PersistentGuidKey))
195   Вызывает PinOutputToPinDefaultPersistentId.Remove(PersistentGuidKey)
198 Вызывает Super::OnPinRemoved(InRemovedPin)
```

<a id="sym-385596"></a>

## UNiagaraNodeParameterMapGet::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 201 · function

```
bool UNiagaraNodeParameterMapGet::CanModifyPin(const UEdGraphPin * Pin) const
```

AST · строки 201–209

```
203 Если (Super::CanModifyPin(Pin) == false || Pin->Direction == EGPD_Input)
205   Возвращает false
208 Возвращает true
```

<a id="sym-385597"></a>

## UNiagaraNodeParameterMapGet::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 211 · function

```
void UNiagaraNodeParameterMapGet::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 211–267

```
213 Если (NewPin->Direction == EEdGraphPinDirection::EGPD_Output)
215   Объявляет — FPinCollectorArray OutputPins;
216   Вызывает GetOutputPins(OutputPins)
219   Объявляет — FName NewPinName = NewPin->PinFriendlyName.IsEmpty() == false ? *NewPin->PinFriendlyName.ToString() : NewPin->GetFName();
223   Объявляет — FName PinNameWithoutNamespace;
224   Если (FNiagaraEditorUtilities::DecomposeVariableNamespace(NewPinName, PinNameWithoutNamespace).Num() == 0)
226     Записывает в NewPinName значение *(FNiagaraConstants::ModuleNamespace.ToString() + TEXT(".") + NewPinName.ToString())
229   Объявляет — TSet<FName> Names;
230   Перебор — for (const UEdGraphPin* Pin : OutputPins)
232     Если (Pin != NewPin)
234       Вызывает Names.Add(Pin->GetFName())
237   Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(NewPinName, Names);
239   Записывает в NewPin->PinName значение NewUniqueName
240   Записывает в NewPin->PinFriendlyName значение FText::AsCultureInvariant(NewPin->PinName.ToString())
241   Записывает в NewPin->PinType.PinSubCategory значение UNiagaraNodeParameterMapBase::ParameterPinSubCategory
243   Объявляет — UEdGraphPin* MatchingDefault = GetDefaultPin(NewPin);
244   Если (MatchingDefault == nullptr)
246     Объявляет — UEdGraphPin* DefaultPin = CreateDefaultPin(NewPin);
250 Если (HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedInitialization))
252   Завершает вызов без значения
255 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
256 Объявляет — constexpr bool bNeedsValue = false;
257 Объявляет — FNiagaraVariable PinVariable = Schema->PinToNiagaraVariable(NewPin, bNeedsValue);
258 Объявляет — constexpr bool bIsStaticSwitch = false;
259 Вызывает GetNiagaraGraph()->AddParameter(PinVariable, bIsStaticSwitch)
260 Записывает в NewPin->PinName значение PinVariable.GetName()
262 Если (NewPin->Direction == EEdGraphPinDirection::EGPD_Output)
264   Записывает в PinPendingRename значение NewPin
```

<a id="sym-385598"></a>

## UNiagaraNodeParameterMapGet::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 269 · function

```
void UNiagaraNodeParameterMapGet::RemoveDynamicPin(UEdGraphPin * Pin)
```

AST · строки 269–281

```
271 Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
273   Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin(Pin);
274   Если (DefaultPin != nullptr)
276     Вызывает RemovePin(DefaultPin)
280 Вызывает Super::RemoveDynamicPin(Pin)
```

<a id="sym-385599"></a>

## UNiagaraNodeParameterMapGet::GetDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 283 · function

```
UEdGraphPin * UNiagaraNodeParameterMapGet::GetDefaultPin(const UEdGraphPin * OutputPin) const
```

AST · строки 283–302

```
285 Объявляет — FPinCollectorArray InputPins;
286 Вызывает GetInputPins(InputPins)
288 Объявляет — const FGuid* InputGuid = PinOutputToPinDefaultPersistentId.Find(OutputPin->PersistentGuid);
290 Если (InputGuid != nullptr)
292   Перебор — for (UEdGraphPin* InputPin : InputPins)
294     Если ((*InputGuid) == InputPin->PersistentGuid)
296       Возвращает InputPin
301 Возвращает nullptr
```

<a id="sym-385600"></a>

## UNiagaraNodeParameterMapGet::SynchronizeDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 304 · function

```
void UNiagaraNodeParameterMapGet::SynchronizeDefaultPins()
```

AST · строки 304–322

```
306 Объявляет — TArray<UEdGraphPin*> OutputPins;
307 Вызывает GetOutputPins(OutputPins)
309 Перебор — for(UEdGraphPin* OutputPin : OutputPins)
311   Если (IsAddPin(OutputPin) || OutputPin->bOrphanedPin)
313     Переходит к следующей итерации — continue;
316   Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin(OutputPin);
317   Если (ensureAlwaysMsgf(DefaultPin != nullptr, TEXT("There should always be an input pin for every output pin, even if hidden.")))
319     Вызывает SynchronizeDefaultInputPin(DefaultPin)
```

<a id="sym-385601"></a>

## UNiagaraNodeParameterMapGet::GetOutputPinForDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 325 · function

```
UEdGraphPin * UNiagaraNodeParameterMapGet::GetOutputPinForDefault(const UEdGraphPin * DefaultPin) const
```

AST · строки 325–352

```
327 Объявляет — FPinCollectorArray OutputPins;
328 Вызывает GetOutputPins(OutputPins)
330 Объявляет — FGuid OutputGuid;
331 Перебор — for (auto It : PinOutputToPinDefaultPersistentId)
333   Если (It.Value == DefaultPin->PersistentGuid)
335     Записывает в OutputGuid значение It.Key
336     Выходит из ближайшего цикла или switch — break;
340 Если (OutputGuid.IsValid())
342   Перебор — for (UEdGraphPin* OutputPin : OutputPins)
344     Если (OutputGuid == OutputPin->PersistentGuid)
346       Возвращает OutputPin
351 Возвращает nullptr
```

<a id="sym-385602"></a>

## UNiagaraNodeParameterMapGet::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 354 · function

```
void UNiagaraNodeParameterMapGet::PostLoad()
```

AST · строки 354–400

```
356 Вызывает Super::PostLoad()
357 Объявляет — FPinCollectorArray OutputPins;
358 Вызывает GetOutputPins(OutputPins)
360 Объявляет — FPinCollectorArray InputPins;
361 Вызывает GetInputPins(InputPins)
363 Объявляет — TSet<UEdGraphPin*> CorrectParameterDefaultPins;
364 Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
366   Объявляет — UEdGraphPin* OutputPin = OutputPins[i];
367   Если (IsAddPin(OutputPin) || OutputPin->bOrphanedPin)
369     Переходит к следующей итерации — continue;
372   Объявляет — UEdGraphPin* DefaultPin = GetDefaultPin(OutputPin);
373   Если (DefaultPin == nullptr)
375     Записывает в DefaultPin значение CreateDefaultPin(OutputPin)
377   Иначе
379     Вызывает SynchronizeDefaultInputPin(DefaultPin)
382   Записывает в OutputPin->PinType.PinSubCategory значение UNiagaraNodeParameterMapBase::ParameterPinSubCategory
384   Вызывает CorrectParameterDefaultPins.Add(DefaultPin)
388 Перебор — for(UEdGraphPin* InputPin : InputPins)
390   Если (IsParameterMapPin(InputPin) || InputPin->bOrphanedPin)
392     Переходит к следующей итерации — continue;
395   Если (!CorrectParameterDefaultPins.Contains(InputPin))
397     Вызывает RemovePin(InputPin)
```

<a id="sym-385603"></a>

## UNiagaraNodeParameterMapGet::SynchronizeDefaultInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 403 · function

```
void UNiagaraNodeParameterMapGet::SynchronizeDefaultInputPin(UEdGraphPin * DefaultPin)
```

AST · строки 403–459

```
405 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
406 Если (!DefaultPin || DefaultPin->bOrphanedPin)
408   Завершает вызов без значения
411 Объявляет — UEdGraphPin* OutputPin = GetOutputPinForDefault(DefaultPin);
412 Если (!ensureAlwaysMsgf(OutputPin != nullptr, TEXT("There should always be an output pin found for every default pin we attempt to synchronize")))
414   Завершает вызов без значения
417 Объявляет — FNiagaraVariable Var = Schema->PinToNiagaraVariable(OutputPin);
418 Если (FNiagaraParameterUtilities::IsEngineParameter(Var))
420   Записывает в DefaultPin->bDefaultValueIsIgnored значение true
421   Записывает в DefaultPin->bNotConnectable значение true
422   Записывает в DefaultPin->bHidden значение true
423   Записывает в DefaultPin->PinToolTip значение FText::Format(LOCTEXT("DefaultValueTooltip_DisabledForEngineParameters", "Default value for {0}. Disabled for Engine Parameters."), FText::FromName(OutputPin->PinName)).ToString()
425 Иначе
427   Записывает в DefaultPin->bHidden значение false
428   Записывает в DefaultPin->PinToolTip значение FText::Format(LOCTEXT("DefaultValueTooltip_UnlessOverridden", "Default value for {0} if no other module has set it previously in the stack."), FText::FromName(OutputPin->PinName)).ToString()
432 Если (UNiagaraGraph* Graph = Cast<UNiagaraGraph>(GetGraph()))
434   Если (TOptional<ENiagaraDefaultMode> DefaultMode = Graph->GetDefaultMode(Var))
436     Выбор ветви — switch (*DefaultMode)
438       Ветка ENiagaraDefaultMode::Value
440         Записывает в DefaultPin->bNotConnectable значение true
441         Записывает в DefaultPin->bDefaultValueIsReadOnly значение true
442         Выходит из ближайшего цикла или switch — break;
444       Ветка ENiagaraDefaultMode::Custom
446         Записывает в DefaultPin->bNotConnectable значение false
447         Записывает в DefaultPin->bDefaultValueIsReadOnly значение false
448         Выходит из ближайшего цикла или switch — break;
450       Ветка ENiagaraDefaultMode::Binding
451       Ветка ENiagaraDefaultMode::FailIfPreviouslyNotSet
453         Записывает в DefaultPin->bHidden значение true
454         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-385604"></a>

## UNiagaraNodeParameterMapGet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 461 · function

```
FText UNiagaraNodeParameterMapGet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UNiagaraNodeParameterMapGetName", "Map Get". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает LOCTEXT("UNiagaraNodeParameterMapGetName", "Map Get")
```

<a id="sym-385605"></a>

## UNiagaraNodeParameterMapGet::AddOrphanedPinPairGuids

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 466 · function

```
void UNiagaraNodeParameterMapGet::AddOrphanedPinPairGuids(UEdGraphPin * OutputPin,UEdGraphPin * DefaultPin)
```

AST · строки 466–473

```
468 Если (OutputPin && DefaultPin)
470   Вызывает ensure(OutputPin->bOrphanedPin && DefaultPin->bOrphanedPin && OutputPin->PersistentGuid.IsValid() && DefaultPin->PersistentGuid.IsValid())
471   Вызывает PinOutputToPinDefaultPersistentId.Add(OutputPin->PersistentGuid, DefaultPin->PersistentGuid)
```

<a id="sym-385606"></a>

## UNiagaraNodeParameterMapGet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 475 · function

```
void UNiagaraNodeParameterMapGet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 475–518

```
477 Если (bRecursive)
479   Вызывает OutHistory.VisitInputPin(GetInputPin(0), bFilterForCompilation)
482 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
484   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
485   Завершает вызов без значения
488 Объявляет — int32 ParamMapIdx = INDEX_NONE;
489 Если (GetInputPin(0)->LinkedTo.Num() != 0)
491   Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin((GetInputPin(0)->LinkedTo[0]))
494 Если (ParamMapIdx != INDEX_NONE)
496   Объявляет — uint32 NodeIdx = OutHistory.BeginNodeVisitation(ParamMapIdx, this);
497   Объявляет — FPinCollectorArray OutputPins;
498   Вызывает GetOutputPins(OutputPins)
499   Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
501     Если (IsAddPin(OutputPins[i]))
503       Переходит к следующей итерации — continue;
506     Объявляет — bool bUsedDefaults = false;
507     Если (bRecursive)
509       Вызывает OutHistory.HandleVariableRead(ParamMapIdx, OutputPins[i], true, GetDefaultPin(OutputPins[i]), bFilterForCompilation, bUsedDefaults)
511     Иначе
513       Вызывает OutHistory.HandleVariableRead(ParamMapIdx, OutputPins[i], true, nullptr, bFilterForCompilation, bUsedDefaults)
516   Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
```

<a id="sym-385607"></a>

## UNiagaraNodeParameterMapGet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 520 · function

```
void UNiagaraNodeParameterMapGet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 520–565

```
522 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
524 Объявляет — FPinCollectorArray InputPins;
525 Вызывает GetCompilationInputPins(InputPins)
526 Объявляет — FPinCollectorArray OutputPins;
527 Вызывает GetCompilationOutputPins(OutputPins)
530 Вызывает check(Outputs.Num() == 0)
531 Вызывает Outputs.Init(INDEX_NONE, OutputPins.Num())
534 Объявляет — TArray<int32, TInlineAllocator<16>> CompileInputs;
535 Вызывает CompileInputs.Reserve(InputPins.Num())
537 Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
539   Объявляет — UEdGraphPin* InputPin = InputPins[i];
541   Если (InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryEnum || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticEnum )
546     Объявляет — int32 CompiledInput = INDEX_NONE;
547     Если (i == 0)
549       Записывает в CompiledInput значение Translator->CompileInputPin(InputPin)
550       Если (CompiledInput == INDEX_NONE)
552         Вызывает Translator->Error(LOCTEXT("InputError", "Error compiling input for param map get node."), this, InputPin)
555     Вызывает CompileInputs.Add(CompiledInput)
559 Объявляет — UNiagaraGraph* Graph = Cast<UNiagaraGraph>(GetGraph());
561 Если (GetInputPin(0) != nullptr && GetInputPin(0)->LinkedTo.Num() > 0)
563   Вызывает Translator->ParameterMapGet(this, CompileInputs, Outputs)
```

<a id="sym-385608"></a>

## UNiagaraNodeParameterMapGet::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 567 · function

```
bool UNiagaraNodeParameterMapGet::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

AST · строки 567–574

```
569 Если (InGraphPinObj == PinPendingRename)
571   Записывает в PinPendingRename значение nullptr
573 Возвращает true
```

<a id="sym-385609"></a>

## UNiagaraNodeParameterMapGet::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 576 · function

```
bool UNiagaraNodeParameterMapGet::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents)
```

AST · строки 576–615

```
578 Если (InGraphPinObj == PinPendingRename)
580   Записывает в PinPendingRename значение nullptr
583 Если (Pins.Contains(InGraphPinObj) && InGraphPinObj->Direction == EEdGraphPinDirection::EGPD_Output)
585   Объявляет — FString OldPinName = InGraphPinObj->PinName.ToString();
586   Объявляет — FString NewPinName = InName.ToString();
589   Если (OldPinName == NewPinName)
591     Возвращает true
594   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("Rename Pin", "Renamed pin"));
595   Вызывает Modify()
596   Вызывает InGraphPinObj->Modify()
598   Если (bSuppressEvents == false)
601     Вызывает GetNiagaraGraph()->ConditionalRefreshParameterReferences()
604   Записывает в InGraphPinObj->PinName значение *InName.ToString()
605   Записывает в InGraphPinObj->PinFriendlyName значение InName
607   Если (!bSuppressEvents)
609     Вызывает OnPinRenamed(InGraphPinObj, OldPinName)
612   Возвращает true
614 Возвращает false
```

<a id="sym-385610"></a>

## UNiagaraNodeParameterMapGet::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 617 · function

```
void UNiagaraNodeParameterMapGet::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

AST · строки 617–649

```
621 Перебор — for (const UEdGraphPin* Pin : Pins)
623   Если (Pin->Direction == EGPD_Input)
625     Переходит к следующей итерации — continue;
628   Если (IsAddPin(Pin))
630     Переходит к следующей итерации — continue;
633   Объявляет — FNameBuilder PinName(Pin->PinName);
634   Если (!PinName.ToView().StartsWith(FNiagaraConstants::ParameterCollectionNamespaceString))
636     Переходит к следующей итерации — continue;
639   Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
641   Объявляет — FNiagaraVariable Var = Schema->PinToNiagaraVariable(Pin);
642   Объявляет — UNiagaraParameterCollection* Collection = Schema->VariableIsFromParameterCollection(Var);
643   Если (Collection)
645     Объявляет — FNiagaraCompileHash Hash = Collection->GetCompileHash();
646     Вызывает HashCollector.AddHash(Hash, Collection->GetPathName())
```

<a id="sym-385611"></a>

## UNiagaraNodeParameterMapGet::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.cpp, строка 651 · function

```
void UNiagaraNodeParameterMapGet::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 651–712

```
653 Объявляет — FText Text;
654 Если (GetTooltipTextForKnownPin(Pin, Text))
656   Записывает в HoverTextOut значение Text.ToString()
657   Завершает вызов без значения
661 Объявляет — const UNiagaraGraph* NiagaraGraph = GetNiagaraGraph();
662 Если (NiagaraGraph)
664   Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(NiagaraGraph->GetSchema());
666   Если (Schema)
668     Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(&Pin);
669     Если (IsAddPin(&Pin))
671       Записывает в HoverTextOut значение LOCTEXT("ParameterMapAddString", "Request a new variable from the parameter map.").ToString()
672       Завершает вызов без значения
675     Если (Pin.Direction == EEdGraphPinDirection::EGPD_Input)
677       Если (&Pin == GetInputPin(0) && TypeDef == FNiagaraTypeDefinition::GetParameterMapDef())
679         Записывает в HoverTextOut значение LOCTEXT("ParameterMapInString", "The source parameter map where we pull the values from.").ToString()
680         Завершает вызов без значения
682       Объявляет — const UEdGraphPin* OutputPin = GetOutputPinForDefault(&Pin);
683       Если (OutputPin)
685         Объявляет — FText Desc = FText::Format(LOCTEXT("DefaultValueTooltip", "Default value for \"{0}\" if no other module has set it previously in the stack.\nPlease edit this value by selecting in the parameters panel and editing in the details panel."), FText::FromName(OutputPin->PinName));
686         Записывает в HoverTextOut значение Desc.ToString()
687         Завершает вызов без значения
690     Иначе
692       Объявляет — FNiagaraVariable Var = FNiagaraVariable(TypeDef, Pin.PinName);
693       Объявляет — TOptional<FNiagaraVariableMetaData> Metadata = NiagaraGraph->GetMetaData(Var);
695       Если (Metadata.IsSet())
697         Объявляет — FText Description = Metadata->Description;
698         Объявляет — const FText TooltipFormat = LOCTEXT("Parameters", "Name: {0} \nType: {1}\nDescription: {2}");
699         Объявляет — const FText Name = FText::FromName(Var.GetName());
700         Объявляет — FName CachedParamName;
702         Объявляет — const FText ToolTipText = FText::Format(TooltipFormat, FText::FromName(Var.GetName()), Var.GetType().GetNameText(), Description);
703         Записывает в HoverTextOut значение ToolTipText.ToString()
705       Иначе
707         Записывает в HoverTextOut значение TEXT("")
```

<a id="sym-385612"></a>

## UNiagaraNodeParameterMapGet::UNiagaraNodeParameterMapGet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 19 · prototype

```
UNiagaraNodeParameterMapGet::UNiagaraNodeParameterMapGet()
```

[Разбор связанной реализации](symbols-0386.md#sym-385587)

<a id="sym-385613"></a>

## UNiagaraNodeParameterMapGet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 21 · prototype

```
void UNiagaraNodeParameterMapGet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385588)

<a id="sym-385614"></a>

## UNiagaraNodeParameterMapGet::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 22 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeParameterMapGet::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385589)

<a id="sym-385615"></a>

## UNiagaraNodeParameterMapGet::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 24 · function

```
bool UNiagaraNodeParameterMapGet::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-385616"></a>

## UNiagaraNodeParameterMapGet::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 25 · prototype

```
bool UNiagaraNodeParameterMapGet::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385590)

<a id="sym-385617"></a>

## UNiagaraNodeParameterMapGet::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 26 · prototype

```
bool UNiagaraNodeParameterMapGet::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385591)

<a id="sym-385618"></a>

## UNiagaraNodeParameterMapGet::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 27 · prototype

```
bool UNiagaraNodeParameterMapGet::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385592)

<a id="sym-385619"></a>

## UNiagaraNodeParameterMapGet::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 28 · prototype

```
bool UNiagaraNodeParameterMapGet::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents)
```

[Разбор связанной реализации](symbols-0386.md#sym-385609)

<a id="sym-385620"></a>

## UNiagaraNodeParameterMapGet::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 29 · prototype

```
bool UNiagaraNodeParameterMapGet::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0386.md#sym-385608)

<a id="sym-385621"></a>

## UNiagaraNodeParameterMapGet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 31 · prototype

```
void UNiagaraNodeParameterMapGet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385607)

<a id="sym-385622"></a>

## UNiagaraNodeParameterMapGet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 33 · prototype

```
void UNiagaraNodeParameterMapGet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385606)

<a id="sym-385623"></a>

## UNiagaraNodeParameterMapGet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 35 · prototype

```
FText UNiagaraNodeParameterMapGet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385604)

<a id="sym-385624"></a>

## UNiagaraNodeParameterMapGet::AddOrphanedPinPairGuids

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 37 · prototype

```
void UNiagaraNodeParameterMapGet::AddOrphanedPinPairGuids(UEdGraphPin * OutputPin,UEdGraphPin * DefaultPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385605)

<a id="sym-385625"></a>

## UNiagaraNodeParameterMapGet::GetDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 40 · prototype

```
UEdGraphPin * UNiagaraNodeParameterMapGet::GetDefaultPin(const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385599)

Комментарий исходника

```
Get the default value input pin for one of the output pins specified.
```

<a id="sym-385626"></a>

## UNiagaraNodeParameterMapGet::SynchronizeDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 42 · prototype

```
void UNiagaraNodeParameterMapGet::SynchronizeDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385600)

<a id="sym-385627"></a>

## UNiagaraNodeParameterMapGet::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 44 · prototype

```
void UNiagaraNodeParameterMapGet::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385602)

<a id="sym-385628"></a>

## UNiagaraNodeParameterMapGet::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 46 · prototype

```
void UNiagaraNodeParameterMapGet::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385610)

<a id="sym-385629"></a>

## UNiagaraNodeParameterMapGet::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 47 · prototype

```
void UNiagaraNodeParameterMapGet::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385611)

<a id="sym-385630"></a>

## UNiagaraNodeParameterMapGet::GetNewPinDefaultNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 49 · function

```
FName UNiagaraNodeParameterMapGet::GetNewPinDefaultNamespace() const
```

AST · строки 49–49

```
49 Возвращает PARAM_MAP_MODULE_STR
```

<a id="sym-385631"></a>

## UNiagaraNodeParameterMapGet::GetPinDirectionForNewParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 52 · function

```
EEdGraphPinDirection UNiagaraNodeParameterMapGet::GetPinDirectionForNewParameters()
```

AST · строки 52–52

```
52 Возвращает EEdGraphPinDirection::EGPD_Output
```

<a id="sym-385632"></a>

## UNiagaraNodeParameterMapGet::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 55 · prototype

```
bool UNiagaraNodeParameterMapGet::CanModifyPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385596)

<a id="sym-385633"></a>

## UNiagaraNodeParameterMapGet::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 57 · prototype

```
void UNiagaraNodeParameterMapGet::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385597)

<a id="sym-385634"></a>

## UNiagaraNodeParameterMapGet::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 58 · prototype

```
void UNiagaraNodeParameterMapGet::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385594)

<a id="sym-385635"></a>

## UNiagaraNodeParameterMapGet::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 59 · prototype

```
void UNiagaraNodeParameterMapGet::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385595)

<a id="sym-385636"></a>

## UNiagaraNodeParameterMapGet::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 62 · prototype

```
void UNiagaraNodeParameterMapGet::RemoveDynamicPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385598)

Комментарий исходника

```
Synchronize the removal of the output pin with its default.
```

<a id="sym-385637"></a>

## UNiagaraNodeParameterMapGet::SynchronizeDefaultInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 65 · prototype

```
void UNiagaraNodeParameterMapGet::SynchronizeDefaultInputPin(UEdGraphPin * DefaultPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385603)

Комментарий исходника

```
Make sure that descriptions match up as well as any other value that can be changed.
```

<a id="sym-385638"></a>

## UNiagaraNodeParameterMapGet::GetOutputPinForDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 68 · prototype

```
UEdGraphPin * UNiagaraNodeParameterMapGet::GetOutputPinForDefault(const UEdGraphPin * DefaultPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385601)

Комментарий исходника

```
Reverse the lookup from GetDefaultPin.
```

<a id="sym-385639"></a>

## UNiagaraNodeParameterMapGet::CreateDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapGet.h, строка 71 · prototype

```
UEdGraphPin * UNiagaraNodeParameterMapGet::CreateDefaultPin(UEdGraphPin * OutputPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385593)

Комментарий исходника

```
Properly set up the default input pin for an output pin.
```

<a id="sym-385640"></a>

## UNiagaraNodeParameterMapSet::UNiagaraNodeParameterMapSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 21 · function

```
UNiagaraNodeParameterMapSet::UNiagaraNodeParameterMapSet()
```

AST · строки 21–24

```
21 Инициализирует — : UNiagaraNodeParameterMapBase()
22 Пустое тело функции.
```

<a id="sym-385641"></a>

## UNiagaraNodeParameterMapSet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 26 · function

```
void UNiagaraNodeParameterMapSet::AllocateDefaultPins()
```

AST · строки 26–33

```
28 Записывает в PinPendingRename значение nullptr
29 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
30 Вызывает CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::SourcePinName.ToString())
31 Вызывает CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetParameterMapDef()), *UNiagaraNodeParameterMapBase::DestPinName.ToString())
32 Вызывает CreateAddPin(EGPD_Input)
```

<a id="sym-385642"></a>

## UNiagaraNodeParameterMapSet::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 35 · function

```
TSharedPtr<SGraphNode> UNiagaraNodeParameterMapSet::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SNiagaraGraphParameterMapSetNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает SNew(SNiagaraGraphParameterMapSetNode, this)
```

<a id="sym-385643"></a>

## UNiagaraNodeParameterMapSet::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 40 · function

```
bool UNiagaraNodeParameterMapSet::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

AST · строки 40–45

```
42 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
43 Объявляет — FNiagaraTypeDefinition TypeDef = Schema->PinToTypeDefinition(GraphPinObj);
44 Возвращает TypeDef.IsValid() && GraphPinObj && GraphPinObj->Direction == EGPD_Input && CanRenamePin(GraphPinObj)
```

<a id="sym-385644"></a>

## UNiagaraNodeParameterMapSet::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 47 · function

```
bool UNiagaraNodeParameterMapSet::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

Результат определяет оператор == для левого операнда GraphPinObj и правого операнда PinPendingRename.

AST · строки 47–50

```
49 Возвращает GraphPinObj == PinPendingRename
```

<a id="sym-385645"></a>

## UNiagaraNodeParameterMapSet::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 52 · function

```
bool UNiagaraNodeParameterMapSet::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

AST · строки 52–76

```
54 Если (InName.IsEmptyOrWhitespace())
56   Записывает в OutErrorMessage значение LOCTEXT("InvalidName", "Invalid pin name")
57   Возвращает false
60 Объявляет — UNiagaraScriptVariable* ExistingScriptVariable = GetNiagaraGraph()->GetScriptVariable(FName(InName.ToString()));
61 Если (ExistingScriptVariable != nullptr)
64   Если (ExistingScriptVariable->Variable.GetType() == UEdGraphSchema_Niagara::PinToTypeDefinition(InGraphPinObj))
66     Возвращает true
68   Иначе
70     Записывает в OutErrorMessage значение LOCTEXT("InvalidName_VariableExistsDifferentType", "This variable already exists with a different type.\nChoose another name.")
71     Возвращает false
75 Возвращает true
```

<a id="sym-385646"></a>

## UNiagaraNodeParameterMapSet::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 78 · function

```
void UNiagaraNodeParameterMapSet::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 78–145

```
80 Если (HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedInitialization))
82   Завершает вызов без значения
85 Если (NewPin->Direction == EEdGraphPinDirection::EGPD_Input)
87   Объявляет — FPinCollectorArray InputPins;
88   Вызывает GetInputPins(InputPins)
92   Объявляет — FName NewPinName = NewPin->PinFriendlyName.IsEmpty() == false ? *NewPin->PinFriendlyName.ToString() : NewPin->GetFName();
96   Объявляет — bool bCreatedNamespace = false;
97   Объявляет — FName PinNameWithoutNamespace;
98   Если (FNiagaraEditorUtilities::DecomposeVariableNamespace(NewPinName, PinNameWithoutNamespace).Num() == 0)
100     Записывает в NewPinName значение *(PARAM_MAP_LOCAL_MODULE_STR + NewPinName.ToString())
101     Записывает в bCreatedNamespace значение true
104   Объявляет — TSet<FName> Names;
105   Вызывает Names.Reserve(InputPins.Num())
106   Перебор — for (const UEdGraphPin* Pin : InputPins)
108     Если (Pin != NewPin)
110       Вызывает Names.Add(Pin->GetFName())
113   Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(NewPinName, Names);
116   Записывает в NewPin->PinName значение NewUniqueName
117   Записывает в NewPin->PinFriendlyName значение FText::AsCultureInvariant(NewPin->PinName.ToString())
118   Записывает в NewPin->PinType.PinSubCategory значение UNiagaraNodeParameterMapBase::ParameterPinSubCategory
122   Если (bCreatedNamespace && GetNiagaraGraph())
124     Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
125     Объявляет — constexpr bool bNeedsValue = false;
126     Объявляет — FNiagaraVariable PinVariable = Schema->PinToNiagaraVariable(NewPin, bNeedsValue);
127     Объявляет — constexpr bool bIsStaticSwitch = false;
128     Вызывает GetNiagaraGraph()->AddParameter(PinVariable, bIsStaticSwitch)
129     Записывает в NewPin->PinName значение PinVariable.GetName()
133 Если (!NewPin->PersistentGuid.IsValid())
135   Записывает в NewPin->PersistentGuid значение FGuid::NewGuid()
138 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
139 Объявляет — FNiagaraVariable Var = Schema->PinToNiagaraVariable(NewPin);
140 Если (!FNiagaraConstants::IsNiagaraConstant(Var))
141   Записывает в PinPendingRename значение NewPin
142 Иначе
143   Записывает в PinPendingRename значение nullptr
```

<a id="sym-385647"></a>

## UNiagaraNodeParameterMapSet::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 147 · function

```
void UNiagaraNodeParameterMapSet::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

AST · строки 147–151

```
149 Вызывает UNiagaraNodeParameterMapBase::OnPinRenamed(RenamedPin, OldName)
150 Вызывает MarkNodeRequiresSynchronization(__FUNCTION__, true)
```

<a id="sym-385648"></a>

## UNiagaraNodeParameterMapSet::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 153 · function

```
bool UNiagaraNodeParameterMapSet::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

AST · строки 153–160

```
155 Если (InGraphPinObj == PinPendingRename)
157   Записывает в PinPendingRename значение nullptr
159 Возвращает true
```

<a id="sym-385649"></a>

## UNiagaraNodeParameterMapSet::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 162 · function

```
bool UNiagaraNodeParameterMapSet::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents)
```

AST · строки 162–201

```
164 Если (InGraphPinObj == PinPendingRename)
166   Записывает в PinPendingRename значение nullptr
169 Если (Pins.Contains(InGraphPinObj))
172   Объявляет — FString OldPinName = InGraphPinObj->PinName.ToString();
173   Объявляет — FString NewPinName = InName.ToString();
176   Если (OldPinName == NewPinName)
178     Возвращает true
181   Объявляет — FScopedTransaction AddNewPinTransaction(LOCTEXT("Rename Pin", "Renamed pin"));
182   Вызывает Modify()
183   Вызывает InGraphPinObj->Modify()
185   Если (bSuppressEvents == false)
188     Вызывает GetNiagaraGraph()->ConditionalRefreshParameterReferences()
191   Записывает в InGraphPinObj->PinName значение *NewPinName
192   Записывает в InGraphPinObj->PinFriendlyName значение InName
193   Если (bSuppressEvents == false)
195     Вызывает OnPinRenamed(InGraphPinObj, OldPinName)
198   Возвращает true
200 Возвращает false
```

<a id="sym-385650"></a>

## UNiagaraNodeParameterMapSet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 203 · function

```
void UNiagaraNodeParameterMapSet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 203–253

```
205 Объявляет — FPinCollectorArray InputPins;
206 Вызывает GetCompilationInputPins(InputPins)
208 Объявляет — FPinCollectorArray OutputPins;
209 Вызывает GetCompilationOutputPins(OutputPins)
212 Вызывает check(Outputs.Num() == 0)
213 Вызывает Outputs.Init(INDEX_NONE, OutputPins.Num())
216 Перебор — for (UEdGraphPin* InputPin : InputPins)
218   Если (Translator->IsFunctionVariableCulledFromCompilation(InputPin->PinName))
220     Вызывает Translator->CullMapSetInputPin(InputPin)
224 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
227 Объявляет — TArray<FTranslator::FCompiledPin, TInlineAllocator<16>> CompileInputs;
228 Вызывает CompileInputs.Reserve(InputPins.Num())
229 Перебор — for (UEdGraphPin* InputPin : InputPins)
231   Если (SkipPinCompilation(InputPin) || Translator->IsFunctionVariableCulledFromCompilation(InputPin->PinName))
233     Переходит к следующей итерации — continue;
236   Если (IsNodeEnabled() == false && Schema->PinToTypeDefinition(InputPin) != FNiagaraTypeDefinition::GetParameterMapDef())
238     Переходит к следующей итерации — continue;
241   Объявляет — int32 CompiledInput = Translator->CompileInputPin(InputPin);
242   Если (CompiledInput == INDEX_NONE)
244     Вызывает Translator->Error(LOCTEXT("InputError", "Error compiling input for set node."), this, InputPin)
246   Вызывает CompileInputs.Emplace(CompiledInput, InputPin)
249 Если (GetInputPin(0) != nullptr && GetInputPin(0)->LinkedTo.Num() > 0)
251   Вызывает Translator->ParameterMapSet(this, CompileInputs, Outputs)
```

<a id="sym-385651"></a>

## UNiagaraNodeParameterMapSet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 255 · function

```
FText UNiagaraNodeParameterMapSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UNiagaraNodeParameterMapSetName", "Map Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает LOCTEXT("UNiagaraNodeParameterMapSetName", "Map Set")
```

<a id="sym-385652"></a>

## UNiagaraNodeParameterMapSet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 261 · function

```
void UNiagaraNodeParameterMapSet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 261–321

```
263 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
264 Объявляет — FPinCollectorArray InputPins;
265 Вызывает GetInputPins(InputPins)
267 Объявляет — int32 ParamMapIdx = INDEX_NONE;
268 Объявляет — uint32 NodeIdx = INDEX_NONE;
271 Вызывает InputPins.SetNum(Algo::StableRemoveIf(InputPins, [&](UEdGraphPin* InPin) { return IsAddPin(InPin); }))
276 Перебор — for (UEdGraphPin* InputPin : InputPins)
278   Вызывает OutHistory.VisitInputPin(InputPin, bFilterForCompilation)
281 Если (IsNodeEnabled() || !OutHistory.GetIgnoreDisabled())
283   Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
285     Объявляет — UEdGraphPin* InputPin = InputPins[i];
287     Объявляет — FNiagaraTypeDefinition VarTypeDef = Schema->PinToTypeDefinition(InputPin);
288     Если (i == 0 && InputPin != nullptr && VarTypeDef == FNiagaraTypeDefinition::GetParameterMapDef())
290       Объявляет — UEdGraphPin* PriorParamPin = nullptr;
291       Если (InputPin->LinkedTo.Num() > 0)
293         Записывает в PriorParamPin значение InputPin->LinkedTo[0]
297       Если (PriorParamPin)
299         Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin(PriorParamPin)
300         Записывает в NodeIdx значение OutHistory.BeginNodeVisitation(ParamMapIdx, this)
303     Иначе
303       Если (i > 0 && InputPin != nullptr && ParamMapIdx != INDEX_NONE)
305         Вызывает OutHistory.HandleVariableWrite(ParamMapIdx, InputPin)
309 Иначе
311   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
312   Завершает вызов без значения
315 Если (ParamMapIdx != INDEX_NONE)
317   Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
320 Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, GetOutputPin(0))
```

<a id="sym-385653"></a>

## UNiagaraNodeParameterMapSet::BuildParameterMapHistory::__anone790938d0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 272 · function

```
UNiagaraNodeParameterMapSet::BuildParameterMapHistory::__anone790938d0102(UEdGraphPin* InPin)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [&]
273 Возвращает IsAddPin(InPin)
```

<a id="sym-385654"></a>

## UNiagaraNodeParameterMapSet::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.cpp, строка 323 · function

```
void UNiagaraNodeParameterMapSet::PostLoad()
```

AST · строки 323–338

```
325 Перебор — for (UEdGraphPin* Pin : Pins)
327   Если (!Pin->PersistentGuid.IsValid())
329     Записывает в Pin->PersistentGuid значение FGuid::NewGuid()
332   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input && Pin->GetFName() != UNiagaraNodeParameterMapBase::SourcePinName && !IsAddPin(Pin) && !Pin->bOrphanedPin)
334     Записывает в Pin->PinType.PinSubCategory значение UNiagaraNodeParameterMapBase::ParameterPinSubCategory
337 Вызывает Super::PostLoad()
```

<a id="sym-385655"></a>

## UNiagaraNodeParameterMapSet::UNiagaraNodeParameterMapSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 19 · prototype

```
UNiagaraNodeParameterMapSet::UNiagaraNodeParameterMapSet()
```

[Разбор связанной реализации](symbols-0386.md#sym-385640)

<a id="sym-385656"></a>

## UNiagaraNodeParameterMapSet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 21 · prototype

```
void UNiagaraNodeParameterMapSet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385641)

<a id="sym-385657"></a>

## UNiagaraNodeParameterMapSet::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 23 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeParameterMapSet::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385642)

<a id="sym-385658"></a>

## UNiagaraNodeParameterMapSet::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 24 · prototype

```
bool UNiagaraNodeParameterMapSet::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385643)

<a id="sym-385659"></a>

## UNiagaraNodeParameterMapSet::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 25 · prototype

```
bool UNiagaraNodeParameterMapSet::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385644)

<a id="sym-385660"></a>

## UNiagaraNodeParameterMapSet::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 26 · prototype

```
bool UNiagaraNodeParameterMapSet::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385645)

<a id="sym-385661"></a>

## UNiagaraNodeParameterMapSet::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 27 · prototype

```
bool UNiagaraNodeParameterMapSet::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385649)

<a id="sym-385662"></a>

## UNiagaraNodeParameterMapSet::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 28 · prototype

```
bool UNiagaraNodeParameterMapSet::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0386.md#sym-385648)

<a id="sym-385663"></a>

## UNiagaraNodeParameterMapSet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 30 · prototype

```
void UNiagaraNodeParameterMapSet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385652)

<a id="sym-385664"></a>

## UNiagaraNodeParameterMapSet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 32 · prototype

```
void UNiagaraNodeParameterMapSet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385650)

<a id="sym-385665"></a>

## UNiagaraNodeParameterMapSet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 34 · prototype

```
FText UNiagaraNodeParameterMapSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385651)

<a id="sym-385666"></a>

## UNiagaraNodeParameterMapSet::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 36 · function

```
bool UNiagaraNodeParameterMapSet::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-385667"></a>

## UNiagaraNodeParameterMapSet::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 37 · prototype

```
void UNiagaraNodeParameterMapSet::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385654)

<a id="sym-385668"></a>

## UNiagaraNodeParameterMapSet::GetNewPinDefaultNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 38 · function

```
FName UNiagaraNodeParameterMapSet::GetNewPinDefaultNamespace() const
```

AST · строки 38–38

```
38 Возвращает PARAM_MAP_LOCAL_MODULE_STR
```

<a id="sym-385669"></a>

## UNiagaraNodeParameterMapSet::GetPinDirectionForNewParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 41 · function

```
EEdGraphPinDirection UNiagaraNodeParameterMapSet::GetPinDirectionForNewParameters()
```

AST · строки 41–41

```
41 Возвращает EEdGraphPinDirection::EGPD_Input
```

<a id="sym-385670"></a>

## UNiagaraNodeParameterMapSet::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 44 · prototype

```
void UNiagaraNodeParameterMapSet::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385646)

<a id="sym-385671"></a>

## UNiagaraNodeParameterMapSet::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 45 · prototype

```
void UNiagaraNodeParameterMapSet::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385647)

<a id="sym-385672"></a>

## UNiagaraNodeParameterMapSet::SkipPinCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeParameterMapSet.h, строка 46 · function

```
bool UNiagaraNodeParameterMapSet::SkipPinCompilation(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-385673"></a>

## UNiagaraNodeReadDataSet::UNiagaraNodeReadDataSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReadDataSet.cpp, строка 14 · function

```
UNiagaraNodeReadDataSet::UNiagaraNodeReadDataSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-385674"></a>

## UNiagaraNodeReadDataSet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReadDataSet.cpp, строка 19 · function

```
void UNiagaraNodeReadDataSet::AllocateDefaultPins()
```

AST · строки 19–42

```
21 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
23 Если (DataSet.Type == ENiagaraDataSetType::Event)
30 Вызывает AddParameterMapPins()
32 Объявляет — bool useFriendlyNames = (VariableFriendlyNames.Num() == Variables.Num());
33 Цикл — for (int32 i = 0; i < Variables.Num(); i++)
35   Объявляет — FNiagaraVariable& Var = Variables[i];
36   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Var.GetType()), Var.GetName());
37   Если (useFriendlyNames && VariableFriendlyNames[i].IsEmpty() == false)
39     Записывает в NewPin->PinFriendlyName значение FText::AsCultureInvariant(VariableFriendlyNames[i])
```

<a id="sym-385675"></a>

## UNiagaraNodeReadDataSet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReadDataSet.cpp, строка 44 · function

```
FText UNiagaraNodeReadDataSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 44–47

```
46 Возвращает FText::Format(LOCTEXT("NiagaraDataSetReadFormat", "{0} Read"), FText::FromName(DataSet.Name))
```

<a id="sym-385676"></a>

## UNiagaraNodeReadDataSet::CanAddToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReadDataSet.cpp, строка 49 · function

```
bool UNiagaraNodeReadDataSet::CanAddToGraph(UNiagaraGraph * TargetGraph,FString & OutErrorMsg) const
```

AST · строки 49–99

```
51 Если (Super::CanAddToGraph(TargetGraph, OutErrorMsg) == false)
53   Возвращает false
56 Объявляет — TArray<const UNiagaraGraph*> Graphs;
57 Вызывает TargetGraph->GetAllReferencedGraphs(Graphs)
61 Перебор — for (const UNiagaraGraph* Graph : Graphs)
63   Объявляет — TArray<UNiagaraNodeReadDataSet*> ReadNodes;
64   Вызывает Graph->GetNodesOfClass(ReadNodes)
65   Перебор — for (UNiagaraNodeReadDataSet* ReadNode : ReadNodes)
67     Вызывает check(ReadNode)
68     Если (ReadNode == this)
70       Переходит к следующей итерации — continue;
73     Объявляет — bool bMatches = true;
74     Если (ReadNode->Variables.Num() != Variables.Num())
76       Записывает в bMatches значение false
78     Иначе
80       Цикл — for (int32 i = 0; i < Variables.Num(); i++)
82         Если (false == ReadNode->Variables[i].IsEquivalent(Variables[i]))
84           Записывает в bMatches значение false
85           Выходит из ближайшего цикла или switch — break;
90     Если (!bMatches)
92       Записывает в OutErrorMsg значение FText::Format(LOCTEXT("NiagaraDataSetReadCannotAddToGraph", "Cannot add to graph because Graph '{0}' already has an Event Read node of different type '{1}'."), Graph->GetOutermost() ? FText::FromString(Graph->GetOutermost()->GetPathName()) : FText::FromString(FString("nullptr")), FText::FromName(ReadNode->DataSet.Name)).ToString()
94       Возвращает false
98 Возвращает true
```

<a id="sym-385677"></a>

## UNiagaraNodeReadDataSet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReadDataSet.cpp, строка 101 · function

```
void UNiagaraNodeReadDataSet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 101–119

```
103 Объявляет — TArray<int32> Inputs;
104 Вызывает CompileInputPins(Translator, Inputs)
106 Объявляет — bool bGPUSim = Translator->IsCompileOptionDefined(TEXT("GPUComputeSim"));
108 Если (bGPUSim)
110   Вызывает Translator->Error(LOCTEXT("CannotRunReadDataSetGPU", "Cannot use an event read node on GPU sims!"), this, nullptr)
113 Объявляет — FString IssuesWithStruct;
114 Если (!IsSynchronizedWithStruct(false, &IssuesWithStruct, false))
116   Вызывает Translator->Error(FText::FromString(IssuesWithStruct), this, nullptr)
118 Вызывает Translator->ReadDataSet(DataSet, Variables, ENiagaraDataSetAccessMode::AppendConsume, Inputs[0], Outputs)
```

<a id="sym-385678"></a>

## UNiagaraNodeReadDataSet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReadDataSet.cpp, строка 121 · function

```
void UNiagaraNodeReadDataSet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 121–147

```
123 Если (bRecursive)
125   Вызывает OutHistory.VisitInputPins(this, bFilterForCompilation)
128 Если (!IsNodeEnabled() && OutHistory.GetIgnoreDisabled())
130   Вызывает RouteParameterMapAroundMe(OutHistory, bRecursive)
131   Завершает вызов без значения
134 Объявляет — int32 ParamMapIdx = INDEX_NONE;
135 Если (GetInputPin(0)->LinkedTo.Num() != 0)
137   Записывает в ParamMapIdx значение OutHistory.TraceParameterMapOutputPin(UNiagaraNode::TraceOutputPin(GetInputPin(0)->LinkedTo[0]))
140 Если (ParamMapIdx != INDEX_NONE)
142   Объявляет — uint32 NodeIdx = OutHistory.BeginNodeVisitation(ParamMapIdx, this);
143   Вызывает OutHistory.EndNodeVisitation(ParamMapIdx, NodeIdx)
146 Вызывает OutHistory.RegisterParameterMapPin(ParamMapIdx, GetOutputPin(0))
```

<a id="sym-385679"></a>

## UNiagaraNodeReroute::UNiagaraNodeReroute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 12 · function

```
UNiagaraNodeReroute::UNiagaraNodeReroute(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-385680"></a>

## UNiagaraNodeReroute::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 17 · function

```
void UNiagaraNodeReroute::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–26

```
22 Если (PropertyChangedEvent.Property != nullptr)
24   Вызывает ReallocatePins()
```

<a id="sym-385681"></a>

## UNiagaraNodeReroute::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 29 · function

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeReroute::GetNumericOutputTypeSelectionMode() const
```

AST · строки 29–32

```
31 Возвращает ENiagaraNumericOutputTypeSelectionMode::Largest
```

<a id="sym-385682"></a>

## UNiagaraNodeReroute::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 34 · function

```
bool UNiagaraNodeReroute::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-385683"></a>

## UNiagaraNodeReroute::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 39 · function

```
void UNiagaraNodeReroute::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Super::PostLoad()
```

<a id="sym-385684"></a>

## UNiagaraNodeReroute::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 44 · function

```
void UNiagaraNodeReroute::AllocateDefaultPins()
```

AST · строки 44–53

```
46 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
48 Объявляет — FEdGraphPinType Type = Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetWildcardDef());
49 Объявляет — UEdGraphPin* MyInputPin = CreatePin(EGPD_Input, Type, FNiagaraConstants::InputPinName);
50 Записывает в MyInputPin->bDefaultValueIsIgnored значение true
52 Вызывает CreatePin(EGPD_Output, Type, FNiagaraConstants::OutputPinName)
```

<a id="sym-385685"></a>

## UNiagaraNodeReroute::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 55 · function

```
FText UNiagaraNodeReroute::GetTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FText::GetEmpty()
```

<a id="sym-385686"></a>

## UNiagaraNodeReroute::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 60 · function

```
FText UNiagaraNodeReroute::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 60–68

```
62 Если (TitleType == ENodeTitleType::EditableTitle)
64   Возвращает FText::FromString(NodeComment)
67 Возвращает LOCTEXT("RerouteNodeTitle", "Reroute Node")
```

<a id="sym-385687"></a>

## UNiagaraNodeReroute::ShouldOverridePinNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 70 · function

```
bool UNiagaraNodeReroute::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-385688"></a>

## UNiagaraNodeReroute::GetPinNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 75 · function

```
FText UNiagaraNodeReroute::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
78 Возвращает FText::GetEmpty()
```

<a id="sym-385689"></a>

## UNiagaraNodeReroute::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 81 · function

```
void UNiagaraNodeReroute::OnRenameNode(const FString & NewName)
```

Выполняет присваивание NodeComment из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в NodeComment значение NewName
```

<a id="sym-385690"></a>

## UNiagaraNodeReroute::CanSplitPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 87 · function

```
bool UNiagaraNodeReroute::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-385691"></a>

## UNiagaraNodeReroute::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 92 · function

```
UEdGraphPin * UNiagaraNodeReroute::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

AST · строки 92–100

```
94 Если (FromPin && Pins.Contains(FromPin))
96   Возвращает FromPin == Pins[0] ? Pins[1] : Pins[0]
99 Возвращает nullptr
```

<a id="sym-385692"></a>

## UNiagaraNodeReroute::ShouldDrawNodeAsControlPointOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 102 · function

```
bool UNiagaraNodeReroute::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 102–107

```
104 Записывает в OutInputPinIndex значение 0
105 Записывает в OutOutputPinIndex значение 1
106 Возвращает true
```

<a id="sym-385693"></a>

## UNiagaraNodeReroute::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 109 · function

```
void UNiagaraNodeReroute::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 109–137

```
111 Объявляет — FPinCollectorArray InputPins;
112 Вызывает GetCompilationInputPins(InputPins)
114 Объявляет — FPinCollectorArray OutputPins;
115 Вызывает GetCompilationOutputPins(OutputPins)
118 Вызывает check(Outputs.Num() == 0)
119 Вызывает Outputs.Reserve(OutputPins.Num())
120 Цикл — for (int32 i = 0; i < OutputPins.Num(); i++)
122   Если (InputPins.IsValidIndex(i))
124     Объявляет — int32 CompiledInput = Translator->CompileInputPin(InputPins[i]);
125     Вызывает Outputs.Add(CompiledInput)
127   Иначе
129     Вызывает Outputs.Add(INDEX_NONE)
133 Если (InputPins.Num() != OutputPins.Num())
135   Вызывает Translator->Error(LOCTEXT("IncorrectNumOutputsError", "Input and Output pin counts must match."), this, nullptr)
```

<a id="sym-385694"></a>

## UNiagaraNodeReroute::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 139 · function

```
bool UNiagaraNodeReroute::RefreshFromExternalChanges()
```

AST · строки 139–144

```
141 Вызывает ReallocatePins()
142 Вызывает PropagatePinType()
143 Возвращает true
```

<a id="sym-385695"></a>

## UNiagaraNodeReroute::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 146 · function

```
void UNiagaraNodeReroute::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 146–150

```
148 Вызывает PropagatePinType()
149 Вызывает Super::PinConnectionListChanged(Pin)
```

<a id="sym-385696"></a>

## UNiagaraNodeReroute::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 152 · function

```
void UNiagaraNodeReroute::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 152–155

```
154 Вызывает RegisterPassthroughPin(OutHistory, GetInputPin(0), GetOutputPin(0), bFilterForCompilation, true)
```

<a id="sym-385697"></a>

## UNiagaraNodeReroute::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 158 · function

```
UEdGraphPin * UNiagaraNodeReroute::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace) const
```

AST · строки 158–169

```
160 Вызывает check(Pins.Contains(LocallyOwnedOutputPin) && LocallyOwnedOutputPin->Direction == EGPD_Output)
161 Объявляет — UEdGraphPin* InputPin = GetInputPin(0);
162 Если (InputPin && InputPin->LinkedTo.Num() == 1 && InputPin->LinkedTo[0] != nullptr)
164   Объявляет — UEdGraphPin* LinkedPin = InputPin->LinkedTo[0];
165   Объявляет — UNiagaraNode* LinkedNode = CastChecked<UNiagaraNode>(LinkedPin->GetOwningNode());
166   Возвращает LinkedNode->GetTracedOutputPin(LinkedPin, bFilterForCompilation, OutNodesVisitedDuringTrace)
168 Возвращает nullptr
```

<a id="sym-385698"></a>

## UNiagaraNodeReroute::PropagatePinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 171 · function

```
void UNiagaraNodeReroute::PropagatePinType()
```

AST · строки 171–219

```
173 Объявляет — UEdGraphPin* MyInputPin = GetInputPin(0);
174 Объявляет — UEdGraphPin* MyOutputPin = GetOutputPin(0);
176 Перебор — for (UEdGraphPin* Inputs : MyInputPin->LinkedTo)
178   Если (!UEdGraphSchema_Niagara::IsPinWildcard(Inputs))
180     Вызывает PropagatePinTypeFromDirection(true)
181     Завершает вызов без значения
185 Перебор — for (UEdGraphPin* Outputs : MyOutputPin->LinkedTo)
187   Если (!UEdGraphSchema_Niagara::IsPinWildcard(Outputs))
189     Вызывает PropagatePinTypeFromDirection(false)
190     Завершает вызов без значения
195 Если (MyInputPin->LinkedTo.Num() > 0)
198   Вызывает PropagatePinTypeFromDirection(true)
200 Иначе
200   Если (MyOutputPin->LinkedTo.Num() > 0)
203     Вызывает PropagatePinTypeFromDirection(false)
205   Иначе
207     Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
209     Объявляет — FEdGraphPinType WildcardPinType = Schema->TypeDefinitionToPinType(FNiagaraTypeDefinition::GetWildcardDef());
211     Вызывает MyInputPin->BreakAllPinLinks()
212     Вызывает MyInputPin->PinType.ResetToDefaults()
213     Записывает в MyInputPin->PinType значение WildcardPinType
215     Вызывает MyOutputPin->BreakAllPinLinks()
216     Вызывает MyOutputPin->PinType.ResetToDefaults()
217     Записывает в MyOutputPin->PinType значение WildcardPinType
```

<a id="sym-385699"></a>

## UNiagaraNodeReroute::PropagatePinTypeFromDirection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.cpp, строка 221 · function

```
void UNiagaraNodeReroute::PropagatePinTypeFromDirection(bool bFromInput)
```

AST · строки 221–266

```
223 Если (bRecursionGuard)
225   Завершает вызов без значения
229 Объявляет — UEdGraphPin* MySourcePin = bFromInput ? GetInputPin(0) : GetOutputPin(0);
230 Объявляет — UEdGraphPin* MyDestinationPin = bFromInput ? GetOutputPin(0) : GetInputPin(0);
232 Объявляет — TGuardValue<bool> RecursionGuard(bRecursionGuard, true);
236 Перебор — for (UEdGraphPin* InPin : MySourcePin->LinkedTo)
238   Если (UNiagaraNodeReroute* KnotNode = Cast<UNiagaraNodeReroute>(InPin->GetOwningNode()))
240     Вызывает KnotNode->PropagatePinTypeFromDirection(bFromInput)
244 Объявляет — UEdGraphPin* TypeSource = MySourcePin->LinkedTo.Num() ? MySourcePin->LinkedTo[0] : nullptr;
245 Если (TypeSource)
247   Записывает в MySourcePin->PinType значение TypeSource->PinType
248   Записывает в MyDestinationPin->PinType значение TypeSource->PinType
250   Перебор — for (UEdGraphPin* LinkPin : MyDestinationPin->LinkedTo)
252     Если (UNiagaraNodeReroute* OwningNode = Cast<UNiagaraNodeReroute>(LinkPin->GetOwningNode()))
255       Если (UNiagaraNodeReroute* RerouteNode = Cast<UNiagaraNodeReroute>(OwningNode))
257         Вызывает RerouteNode->PropagatePinTypeFromDirection(bFromInput)
259       Иначе
261         Вызывает OwningNode->PinConnectionListChanged(LinkPin)
```

<a id="sym-385700"></a>

## UNiagaraNodeReroute::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 15 · prototype

```
void UNiagaraNodeReroute::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385680)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-385701"></a>

## UNiagaraNodeReroute::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 16 · prototype

```
void UNiagaraNodeReroute::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385683)

<a id="sym-385702"></a>

## UNiagaraNodeReroute::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 20 · prototype

```
void UNiagaraNodeReroute::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385684)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385703"></a>

## UNiagaraNodeReroute::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 21 · prototype

```
FText UNiagaraNodeReroute::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385685)

<a id="sym-385704"></a>

## UNiagaraNodeReroute::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 22 · prototype

```
FText UNiagaraNodeReroute::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385686)

<a id="sym-385705"></a>

## UNiagaraNodeReroute::ShouldOverridePinNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 23 · prototype

```
bool UNiagaraNodeReroute::ShouldOverridePinNames() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385687)

<a id="sym-385706"></a>

## UNiagaraNodeReroute::GetPinNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 24 · prototype

```
FText UNiagaraNodeReroute::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385688)

<a id="sym-385707"></a>

## UNiagaraNodeReroute::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 25 · prototype

```
void UNiagaraNodeReroute::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385689)

<a id="sym-385708"></a>

## UNiagaraNodeReroute::CanSplitPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 26 · prototype

```
bool UNiagaraNodeReroute::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385690)

<a id="sym-385709"></a>

## UNiagaraNodeReroute::IsCompilerRelevant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 27 · function

```
bool UNiagaraNodeReroute::IsCompilerRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-385710"></a>

## UNiagaraNodeReroute::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 28 · prototype

```
UEdGraphPin * UNiagaraNodeReroute::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385691)

<a id="sym-385711"></a>

## UNiagaraNodeReroute::ShouldDrawNodeAsControlPointOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 29 · prototype

```
bool UNiagaraNodeReroute::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385692)

<a id="sym-385712"></a>

## UNiagaraNodeReroute::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 33 · prototype

```
void UNiagaraNodeReroute::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385693)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-385713"></a>

## UNiagaraNodeReroute::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 34 · prototype

```
bool UNiagaraNodeReroute::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385694)

<a id="sym-385714"></a>

## UNiagaraNodeReroute::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 35 · prototype

```
void UNiagaraNodeReroute::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385695)

<a id="sym-385715"></a>

## UNiagaraNodeReroute::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 36 · prototype

```
void UNiagaraNodeReroute::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385696)

<a id="sym-385716"></a>

## UNiagaraNodeReroute::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 37 · prototype

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeReroute::GetNumericOutputTypeSelectionMode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385681)

<a id="sym-385717"></a>

## UNiagaraNodeReroute::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 38 · prototype

```
bool UNiagaraNodeReroute::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385682)

<a id="sym-385718"></a>

## UNiagaraNodeReroute::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 41 · prototype

```
UEdGraphPin * UNiagaraNodeReroute::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace=nullptr) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385697)

Комментарий исходника

```
Trace to an output pin that is not a reroute node output pin. If the reroute nodes resulted in a dead end and no output pin was found return nullptr.
```

<a id="sym-385719"></a>

## UNiagaraNodeReroute::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 42 · function

```
UEdGraphPin * UNiagaraNodeReroute::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

Возвращает результат GetPassThroughPin с аргументами LocallyOwnedOutputPin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает GetPassThroughPin(LocallyOwnedOutputPin)
```

<a id="sym-385720"></a>

## UNiagaraNodeReroute::PropagatePinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 45 · prototype

```
void UNiagaraNodeReroute::PropagatePinType()
```

[Разбор связанной реализации](symbols-0386.md#sym-385698)

<a id="sym-385721"></a>

## UNiagaraNodeReroute::PropagatePinTypeFromDirection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeReroute.h, строка 48 · prototype

```
void UNiagaraNodeReroute::PropagatePinTypeFromDirection(bool bFromInput)
```

[Разбор связанной реализации](symbols-0386.md#sym-385699)

<a id="sym-385722"></a>

## UNiagaraNodeSelect::UNiagaraNodeSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 28 · function

```
UNiagaraNodeSelect::UNiagaraNodeSelect()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-385723"></a>

## UNiagaraNodeSelect::ChangeValuePinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 32 · function

```
void UNiagaraNodeSelect::ChangeValuePinType(int32 Index,FNiagaraTypeDefinition Type)
```

AST · строки 32–68

```
34 Если (Index < 0 || Index >= OutputVars.Num())
36   Вызывает UE_LOGF(LogNiagaraEditor, Error, "Tried assigning type %ls to index %i. Out of bounds.", *Type.GetName(), Index)
37   Завершает вызов без значения
41 Объявляет — TSet<FName> OutputNames;
42 Перебор — for (const FNiagaraVariable& Output : OutputVars)
44   Вызывает OutputNames.Add(Output.GetName())
46 Объявляет — FName OutputName = FNiagaraUtilities::GetUniqueName(Type.GetFName(), OutputNames);
48 Вызывает OutputVars.RemoveAt(Index)
49 Вызывает OutputVars.EmplaceAt(Index, FNiagaraVariable(Type, OutputName))
51 Перебор — for(UEdGraphPin* ValuePin : GetOptionPins(Index))
53   Если (ValuePin->LinkedTo.Num() > 0 && !UEdGraphSchema_Niagara::IsPinWildcard(ValuePin))
55     Записывает в ValuePin->bOrphanedPin значение true
59 Если (UEdGraphPin* OutputPin = GetPinByPersistentGuid(OutputVarGuids[Index]))
61   Если (OutputPin->LinkedTo.Num() > 0 && !UEdGraphSchema_Niagara::IsPinWildcard(OutputPin))
63     Записывает в OutputPin->bOrphanedPin значение true
67 Вызывает ReallocatePins(true)
```

<a id="sym-385724"></a>

## UNiagaraNodeSelect::ChangeSelectorPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 70 · function

```
void UNiagaraNodeSelect::ChangeSelectorPinType(FNiagaraTypeDefinition Type)
```

AST · строки 70–96

```
72 Записывает в SelectorPinType значение Type
74 Объявляет — UEdGraphPin* SelectorPin = GetSelectorPin();
76 Если (OutputVars.Num() == 0)
78   Вызывает AddOutput(FNiagaraTypeDefinition::GetWildcardDef(), FNiagaraTypeDefinition::GetWildcardDef().GetFName())
79   Вызывает ReallocatePins()
80   Завершает вызов без значения
83 Объявляет — const int32 MinimumEntries = 2;
84 Если (SelectorPinType.IsSameBaseDefinition(FNiagaraTypeDefinition::GetIntDef()) && NumOptionsPerVariable < MinimumEntries)
86   Записывает в NumOptionsPerVariable значение MinimumEntries
90 Если (SelectorPin->LinkedTo.Num() > 0 && !UEdGraphSchema_Niagara::IsPinWildcard(SelectorPin))
92   Записывает в SelectorPin->bOrphanedPin значение true
95 Вызывает ReallocatePins(true)
```

<a id="sym-385725"></a>

## UNiagaraNodeSelect::GetSelectorPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 98 · function

```
UEdGraphPin * UNiagaraNodeSelect::GetSelectorPin() const
```

Возвращает результат GetPinByPersistentGuid с аргументами SelectorPinGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает GetPinByPersistentGuid(SelectorPinGuid)
```

<a id="sym-385726"></a>

## UNiagaraNodeSelect::GetOptionPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 103 · function

```
TArray<UEdGraphPin * > UNiagaraNodeSelect::GetOptionPins(int32 Index) const
```

AST · строки 103–133

```
105 Объявляет — TArray<UEdGraphPin*> OptionPins;
106 Объявляет — TArray<UEdGraphPin*> InputPins;
108 Вызывает GetInputPins(InputPins)
110 Если (Index < 0 || Index >= OutputVars.Num())
112   Вызывает UE_LOGF(LogNiagaraEditor, Error, "Tried retrieving option pins for index index %i. Out of bounds.", Index)
113   Возвращает OptionPins
117 Цикл — for(int32 PinIndex = Index; PinIndex < NumOptionsPerVariable * OutputVars.Num(); PinIndex += OutputVars.Num())
119   Объявляет — UEdGraphPin* Pin = InputPins[PinIndex];
120   Если (Pin->PersistentGuid != SelectorPinGuid && Pin->bOrphanedPin == false)
122     Вызывает OptionPins.Add(Pin)
126 Если (NumOptionsPerVariable != OptionPins.Num())
128   Вызывает UE_LOGF(LogNiagaraEditor, Error, "Could not retrieve %i option pins for output pin %i. Retrieved %i pins instead.", NumOptionsPerVariable, Index, OptionPins.Num())
129   Возвращает {}
132 Возвращает OptionPins
```

<a id="sym-385727"></a>

## UNiagaraNodeSelect::GetValuePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 135 · function

```
TArray<UEdGraphPin * > UNiagaraNodeSelect::GetValuePins(int32 Index) const
```

AST · строки 135–141

```
137 Объявляет — TArray<UEdGraphPin*> ValuePins = GetOptionPins(Index);
138 Вызывает ValuePins.Add(GetPinByPersistentGuid(OutputVarGuids[Index]))
140 Возвращает ValuePins
```

<a id="sym-385728"></a>

## UNiagaraNodeSelect::GetOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 143 · function

```
UEdGraphPin * UNiagaraNodeSelect::GetOutputPin(const FNiagaraVariable & Variable) const
```

AST · строки 143–153

```
145 Объявляет — int32 Index = OutputVars.Find(Variable);
147 Если (Index != INDEX_NONE)
149   Возвращает GetPinByPersistentGuid(OutputVarGuids[Index])
152 Возвращает nullptr
```

<a id="sym-385729"></a>

## UNiagaraNodeSelect::AddIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 155 · function

```
void UNiagaraNodeSelect::AddIntegerInputPin()
```

AST · строки 155–163

```
157 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddIntegerPinTransaction", "Added integer input pin to select node"));
159 Вызывает this->Modify()
161 Операция — NumOptionsPerVariable++
162 Вызывает ReallocatePins()
```

<a id="sym-385730"></a>

## UNiagaraNodeSelect::RemoveIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 165 · function

```
void UNiagaraNodeSelect::RemoveIntegerInputPin()
```

AST · строки 165–173

```
167 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveIntegerPinTransaction", "Removed integer input pin from select node"));
169 Вызывает this->Modify()
171 Записывает в NumOptionsPerVariable значение FMath::Max(2, --NumOptionsPerVariable)
172 Вызывает ReallocatePins()
```

<a id="sym-385731"></a>

## UNiagaraNodeSelect::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 175 · function

```
FText UNiagaraNodeSelect::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "SelectTooltipText", "Select takes multiple inputs and passes through the one chosen by the selector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LOCTEXT("SelectTooltipText", "Select takes multiple inputs and passes through the one chosen by the selector")
```

<a id="sym-385732"></a>

## UNiagaraNodeSelect::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 180 · function

```
FText UNiagaraNodeSelect::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "SelectNodeTitle", "Select". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает LOCTEXT("SelectNodeTitle", "Select")
```

<a id="sym-385733"></a>

## UNiagaraNodeSelect::AddPinSearchMetaDataInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 185 · function

```
void UNiagaraNodeSelect::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 185–196

```
187 Вызывает Super::AddPinSearchMetaDataInfo(Pin, OutTaggedMetaData)
189 Объявляет — UEnum* Enum = SelectorPinType.GetEnum();
191 Если (Enum != nullptr && Enum->IsNative())
194   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FFindInBlueprintSearchTags::FiB_NativeName, FText::FromString(Enum->GetName())))
```

<a id="sym-385734"></a>

## UNiagaraNodeSelect::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 198 · function

```
void UNiagaraNodeSelect::AllocateDefaultPins()
```

AST · строки 198–234

```
200 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
204 Если (!SelectorPinType.IsValid())
206   Записывает в SelectorPinType значение FNiagaraTypeDefinition::GetWildcardDef()
209 Объявляет — TArray<int32> OptionValues = GetOptionValues();
210 Записывает в NumOptionsPerVariable значение OptionValues.Num()
212 Цикл — for(int32 OptionIndex = 0; OptionIndex < OptionValues.Num(); OptionIndex++)
214   Перебор — for(const FNiagaraVariable& Variable : OutputVars)
216     Вызывает AddOptionPin(Variable, OptionValues[OptionIndex])
221 Объявляет — UEdGraphPin* SelectorPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(SelectorPinType), GetSelectorPinName());
222 Записывает в SelectorPin->PersistentGuid значение SelectorPinGuid
223 Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(SelectorPin)
226 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
228   Объявляет — UEdGraphPin* OutputPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(OutputVars[Index].GetType()), OutputVars[Index].GetName());
229   Записывает в OutputPin->PersistentGuid значение OutputVarGuids[Index]
233 Вызывает CreateAddPin(EGPD_Output)
```

<a id="sym-385735"></a>

## UNiagaraNodeSelect::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 236 · function

```
FLinearColor UNiagaraNodeSelect::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.3f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FLinearColor(0.3f, 0.3f, 0.7f)
```

<a id="sym-385736"></a>

## UNiagaraNodeSelect::GetIconAndTint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 241 · function

```
FSlateIcon UNiagaraNodeSelect::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 241–245

```
243 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Switch_16x");
244 Возвращает Icon
```

<a id="sym-385737"></a>

## UNiagaraNodeSelect::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 247 · function

```
void UNiagaraNodeSelect::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 247–259

```
249 Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
251 Если (OutputVarGuids.Contains(Pin.PersistentGuid))
253   Записывает в HoverTextOut значение TEXT("The value of this pin is chosen by the selector pin.\n") + HoverTextOut
255 Иначе
255   Если (Pin.PersistentGuid == SelectorPinGuid)
257     Записывает в HoverTextOut значение TEXT("Based on the value of this pin one of the input pins gets selected for the output.\n") + HoverTextOut
```

<a id="sym-385738"></a>

## UNiagaraNodeSelect::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 261 · function

```
void UNiagaraNodeSelect::PostLoad()
```

AST · строки 261–267

```
263 Вызывает Super::PostLoad()
266 Вызывает AttemptUpdatePins()
```

<a id="sym-385739"></a>

## UNiagaraNodeSelect::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 269 · function

```
void UNiagaraNodeSelect::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 269–304

```
271 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
273 Если (SelectorPinType.IsEnum() && SelectorPinType.GetEnum())
275   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Node");
277   Вызывает Section.AddMenuEntry( "BrowseToEnum", FText::Format(LOCTEXT("BrowseToEnumLabel", "Browse to {0}"), FText::FromString(SelectorPinType.GetEnum()->GetName())), LOCTEXT("BrowseToEnumTooltip", "Browses to the enum in the content browser."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction(FExecuteAction::CreateLambda([this]() { FContentBrowserModule& Module = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); Module.Get().SyncBrowserToAssets({ FAssetData(SelectorPinType.GetEnum()) }); }), FCanExecuteAction::CreateLambda([this]() { return Cast<UUserDefinedEnum>(SelectorPinType.GetEnum()) != nullptr; })))
291   Вызывает Section.AddMenuEntry( "OpenEnum", FText::Format(LOCTEXT("OpenEnumLabel", "Open {0}"), FText::FromString(SelectorPinType.GetEnum()->GetName())), LOCTEXT("OpenEnumTooltip", "Opens up the enum asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SelectorPinType.GetEnum()); }), FCanExecuteAction::CreateLambda([this]() { return Cast<UUserDefinedEnum>(SelectorPinType.GetEnum()) != nullptr; })))
```

<a id="sym-385740"></a>

## UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 283 · function

```
UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220102()
```

Лямбда AST · строки 283–286

```
282 Захват лямбды — [this]
284 Объявляет — FContentBrowserModule& Module = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
285 Вызывает Module.Get().SyncBrowserToAssets({ FAssetData(SelectorPinType.GetEnum()) })
```

<a id="sym-385741"></a>

## UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 287 · function

```
UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220202()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Возвращает Cast<UUserDefinedEnum>(SelectorPinType.GetEnum()) != nullptr
```

<a id="sym-385742"></a>

## UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 297 · function

```
UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220302()
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this]
298 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SelectorPinType.GetEnum())
```

<a id="sym-385743"></a>

## UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 300 · function

```
UNiagaraNodeSelect::GetNodeContextMenuActions::__anon9f2c0e220402()
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this]
301 Возвращает Cast<UUserDefinedEnum>(SelectorPinType.GetEnum()) != nullptr
```

<a id="sym-385744"></a>

## UNiagaraNodeSelect::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 306 · function

```
void UNiagaraNodeSelect::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 306–398

```
308 Объявляет — const UEdGraphPin* SelectorPin = GetSelectorPin();
310 Если (!SelectorPinType.IsValid())
312   Вызывает Translator->Warning(LOCTEXT("SelectNodePinSelectorTypeInvalid", "Select node selector pin should have a valid type."), this, nullptr)
315 Объявляет — const int32 OutputVarCount = OutputVars.Num();
316 Объявляет — TArray<int32> ConnectedOutputVarIndices;
317 Объявляет — TArray<FNiagaraVariable> ConnectedOutputVars;
318 Вызывает ConnectedOutputVarIndices.Reserve(OutputVarCount)
319 Вызывает ConnectedOutputVars.Reserve(OutputVarCount)
320 Цикл — for (int32 OutputVarIndex = 0; OutputVarIndex < OutputVarCount; ++OutputVarIndex)
322   Объявляет — const FNiagaraVariable& OutputVar = OutputVars[OutputVarIndex];
323   Объявляет — const UEdGraphPin* OutputPin = GetOutputPin(OutputVar);
324   Если (OutputPin && !OutputPin->LinkedTo.IsEmpty())
326     Вызывает ConnectedOutputVarIndices.Add(OutputVarIndex)
327     Вызывает ConnectedOutputVars.Add(OutputVar)
331 Перебор — for (const FNiagaraVariable& Variable : ConnectedOutputVars)
333   Если (!Variable.GetType().IsValid())
335     Вызывает Translator->Warning(FText::Format(LOCTEXT("SelectNodePinOutputTypeInvalid", "Select node output pin should have a valid type. {0} is invalid."), FText::FromName(Variable.GetName())), this, nullptr)
339 Объявляет — int32 Selection = Translator->CompileInputPin(SelectorPin);
342 Объявляет — TMap<int32, TArray<int32>> OptionValues;
343 Вызывает OptionValues.Reserve(NumOptionsPerVariable)
345 Объявляет — TArray<int32> SelectorValues = GetOptionValues();
347 Если (SelectorValues.Num() != NumOptionsPerVariable)
349   Вызывает Translator->Error(FText::Format(LOCTEXT("SelectNodePinCountMismatch", "Select node should have {0} cases. {1} found."), FText::FromString(FString::FromInt(NumOptionsPerVariable)), FText::FromString(FString::FromInt(SelectorValues.Num()))), this, nullptr)
351   Завершает вызов без значения
355 Цикл — for (int32 Index = 0; Index < SelectorValues.Num(); Index++)
357   Вызывает OptionValues.Add(SelectorValues[Index])
360 Перебор — for (const FNiagaraVariable& OutputVar : ConnectedOutputVars)
362   Объявляет — const UEdGraphPin* OutputPin = GetOutputPin(OutputVar);
363   Объявляет — const FNiagaraTypeDefinition OutputPinType = UEdGraphSchema_Niagara::PinToTypeDefinition(OutputPin);
365   Если (OutputVar.GetType() != OutputPinType)
367     Вызывает Translator->Error(FText::Format(LOCTEXT("PinTypeOutputVarTypeMismatch", "Internal output variable type {0} does not match pin type {1}. Please refresh node."), FText::FromString(OutputVar.GetType().GetName()), FText::FromString(OutputPinType.GetName())), this, OutputPin)
371   Иначе
371     Если (UEdGraphSchema_Niagara::IsPinWildcard(OutputPin))
373       Вызывает Translator->Error(FText::Format(LOCTEXT("PinTypeOutputWildcard", "Wildcard types are intended to be placeholders and replaced by real types.  Please resolve type for {0}."), FText::FromString(OutputVar.GetName().ToString())), this, OutputPin)
379 Цикл — for (int32 SelectorValueIndex = 0; SelectorValueIndex < NumOptionsPerVariable; SelectorValueIndex++)
381   Перебор — for (int32 OutputVarIndex : ConnectedOutputVarIndices)
383     Объявляет — TArray<UEdGraphPin*> OptionPins = GetOptionPins(OutputVarIndex);
384     Объявляет — int32 CodeChunkIndex = Translator->CompileInputPin(OptionPins[SelectorValueIndex]);
385     Вызывает OptionValues[SelectorValues[SelectorValueIndex]].Add(CodeChunkIndex)
389 Объявляет — TArray<int32> SelectOutputs;
390 Вызывает Translator->Select(this, Selection, ConnectedOutputVars, OptionValues, SelectOutputs)
393 Вызывает Outputs.Init(INDEX_NONE, OutputVarCount)
394 Цикл — for (int32 ConnectedVarIndex = 0; ConnectedVarIndex < ConnectedOutputVars.Num(); ++ConnectedVarIndex)
396   Записывает в Outputs[ConnectedOutputVarIndices[ConnectedVarIndex]] значение SelectOutputs[ConnectedVarIndex]
```

<a id="sym-385745"></a>

## UNiagaraNodeSelect::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 400 · function

```
bool UNiagaraNodeSelect::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

AST · строки 400–409

```
403 Если (InGraphPin == GetSelectorPin() || Super::AllowExternalPinTypeChanges(InGraphPin))
405   Возвращает true
408 Возвращает false
```

<a id="sym-385746"></a>

## UNiagaraNodeSelect::PinTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 411 · function

```
void UNiagaraNodeSelect::PinTypeChanged(UEdGraphPin * InGraphPin)
```

AST · строки 411–423

```
413 Объявляет — int32 PinIndex = GetPinIndex(InGraphPin);
414 Если (PinIndex == -1)
416   Завершает вызов без значения
419 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
420 Вызывает check(Schema)
422 Вызывает Super::PinTypeChanged(InGraphPin)
```

<a id="sym-385747"></a>

## UNiagaraNodeSelect::AddWidgetsToOutputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 425 · function

```
void UNiagaraNodeSelect::AddWidgetsToOutputBox(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 425–470

```
427 Операция — OutputBox->AddSlot() [ SNew(SSpacer) ]
432 Объявляет — TAttribute<EVisibility> AddVisibilityAttribute;
433 Объявляет — TAttribute<EVisibility> RemoveVisibilityAttribute;
434 Вызывает AddVisibilityAttribute.BindUObject(this, &UNiagaraNodeSelect::ShowAddIntegerButton)
435 Вызывает RemoveVisibilityAttribute.BindUObject(this, &UNiagaraNodeSelect::ShowRemoveIntegerButton)
437 Операция — OutputBox->AddSlot() .Padding(4.f, 5.f) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .Visibility(RemoveVisibilityAttribute) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(GetIntegerRemoveButtonTooltipText()) .OnPressed(FSimpleDelegate::CreateUObject(this, &UNiagaraNodeSelect::RemoveIntegerInputPin)) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f, 0.9f)) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.RemovePin")) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .Visibility(AddVisibilityAttribute) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(GetIntegerAddButtonTooltipText()) .OnPressed(FSimpleDelegate::CreateUObject(this, &UNiagaraNodeSelect::AddIntegerInputPin)) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f, 0.9f)) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.AddPin")) ] ] ]
```

<a id="sym-385748"></a>

## UNiagaraNodeSelect::AddWidgetsToInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 472 · function

```
void UNiagaraNodeSelect::AddWidgetsToInputBox(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 472–488

```
475 Вызывает Super::AddWidgetsToInputBox(InputBox)
478 Если (OutputVars.Num() < 1 || NumOptionsPerVariable < 1)
480   Завершает вызов без значения
483 Операция — InputBox->InsertSlot(OutputVars.Num() * NumOptionsPerVariable + 2 * NumOptionsPerVariable) .VAlign(VAlign_Center) [ SNew(SSeparator) ]
```

<a id="sym-385749"></a>

## UNiagaraNodeSelect::GetWildcardPinHoverConnectionTextAddition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 490 · function

```
void UNiagaraNodeSelect::GetWildcardPinHoverConnectionTextAddition(const UEdGraphPin * WildcardPin,const UEdGraphPin * OtherPin,ECanCreateConnectionResponse ConnectionResponse,FString & OutString) const
```

AST · строки 490–503

```
492 Если (ConnectionResponse == ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW)
494   Если (WildcardPin && WildcardPin->PersistentGuid.IsValid() && WildcardPin->PersistentGuid == SelectorPinGuid)
496     Обновляет OutString операцией += с TEXT("\nThis wildcard pin only supports bool, integer or enum types.")
498   Иначе
500     Обновляет OutString операцией += с TEXT("\nThis wildcard pin only supports simple types (no numerics or data interfaces).")
```

<a id="sym-385750"></a>

## UNiagaraNodeSelect::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 505 · function

```
bool UNiagaraNodeSelect::CanRemovePin(const UEdGraphPin * Pin) const
```

Возвращает результат Super::CanRemovePin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает Super::CanRemovePin(Pin)
```

<a id="sym-385751"></a>

## UNiagaraNodeSelect::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 510 · function

```
bool UNiagaraNodeSelect::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

AST · строки 510–520

```
512 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == Pin->PersistentGuid; };
513 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
514 Если (FoundIndex != INDEX_NONE && OutputVars.IsValidIndex(FoundIndex + DirectionToMove))
516   Возвращает Pin->Direction == EGPD_Output && Pin->bOrphanedPin == false
519 Возвращает false
```

<a id="sym-385752"></a>

## UNiagaraNodeSelect::CanMovePin::__anon9f2c0e220502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 512 · function

```
UNiagaraNodeSelect::CanMovePin::__anon9f2c0e220502(const FGuid& Guid)
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [=]
512 Возвращает Guid == Pin->PersistentGuid
```

<a id="sym-385753"></a>

## UNiagaraNodeSelect::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 522 · function

```
void UNiagaraNodeSelect::MoveDynamicPin(UEdGraphPin * Pin,int32 DirectionToMove)
```

AST · строки 522–540

```
524 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == Pin->PersistentGuid; };
525 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
526 Если (FoundIndex != INDEX_NONE && OutputVars.IsValidIndex(FoundIndex + DirectionToMove))
528   Вызывает this->Modify()
530   Объявляет — FNiagaraVariable TmpVar = OutputVars[FoundIndex];
531   Записывает в OutputVars[FoundIndex] значение OutputVars[FoundIndex + DirectionToMove]
532   Записывает в OutputVars[FoundIndex + DirectionToMove] значение TmpVar
534   Объявляет — FGuid TmpGuid = OutputVarGuids[FoundIndex];
535   Записывает в OutputVarGuids[FoundIndex] значение OutputVarGuids[FoundIndex + DirectionToMove]
536   Записывает в OutputVarGuids[FoundIndex + DirectionToMove] значение TmpGuid
538   Вызывает ReallocatePins()
```

<a id="sym-385754"></a>

## UNiagaraNodeSelect::MoveDynamicPin::__anon9f2c0e220602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 524 · function

```
UNiagaraNodeSelect::MoveDynamicPin::__anon9f2c0e220602(const FGuid& Guid)
```

Лямбда AST · строки 524–524

```
524 Захват лямбды — [=]
524 Возвращает Guid == Pin->PersistentGuid
```

<a id="sym-385755"></a>

## UNiagaraNodeSelect::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 542 · function

```
bool UNiagaraNodeSelect::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 542–545

```
544 Возвращает Super::CanRenamePin(Pin) && Pin->Direction == EGPD_Output && Pin->bOrphanedPin == false && !UEdGraphSchema_Niagara::IsPinWildcard(Pin)
```

<a id="sym-385756"></a>

## UNiagaraNodeSelect::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 547 · function

```
FString UNiagaraNodeSelect::GetInputCaseName(int32 Case) const
```

AST · строки 547–575

```
549 Если ( FNiagaraTypeDefinition::GetBoolDef().IsSameBaseDefinition(SelectorPinType))
551   Если (Case == 0)
553     Возвращает TEXT("False")
555   Если (Case == 1)
557     Возвращает TEXT("True")
560 Иначе
560   Если ( FNiagaraTypeDefinition::GetIntDef().IsSameBaseDefinition(SelectorPinType))
562     Возвращает FString::FromInt(Case)
564   Иначе
564     Если (SelectorPinType.IsEnum() && SelectorPinType.GetEnum())
566       Объявляет — UEnum* Enum = SelectorPinType.GetEnum();
570       Объявляет — FText EnumDisplayText = Enum->GetDisplayNameTextByValue(Case);
571       Возвращает *FTextInspector::GetSourceString(EnumDisplayText)
574 Возвращает TEXT("")
```

<a id="sym-385757"></a>

## UNiagaraNodeSelect::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 577 · function

```
void UNiagaraNodeSelect::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

Передаёт управление UNiagaraNode::BuildParameterMapHistory с аргументами OutHistory, bRecursive, bFilterForCompilation. Сам вызов записан как отдельная инструкция.

AST · строки 577–580

```
579 Вызывает UNiagaraNode::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
```

<a id="sym-385758"></a>

## UNiagaraNodeSelect::PreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 582 · function

```
void UNiagaraNodeSelect::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 582–585

```
583 Пустое тело функции.
```

<a id="sym-385759"></a>

## UNiagaraNodeSelect::PostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 587 · function

```
void UNiagaraNodeSelect::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 587–593

```
589 Если (SelectorPinType.GetEnum() == Changed)
591   Вызывает RefreshFromExternalChanges()
```

<a id="sym-385760"></a>

## UNiagaraNodeSelect::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 595 · function

```
bool UNiagaraNodeSelect::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

AST · строки 595–607

```
598 Если (Pin == GetSelectorPin())
600   Возвращает InType.IsIndexType()
603 Иначе
605   Возвращает Super::AllowNiagaraTypeForPinTypeChange(InType, Pin)
```

<a id="sym-385761"></a>

## UNiagaraNodeSelect::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 609 · function

```
bool UNiagaraNodeSelect::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

AST · строки 609–680

```
611 Вызывает PinToChange->Modify()
612 Вызывает PinToChange->ResetDefaultValue()
614 Если (PinToChange == GetSelectorPin())
616   Записывает в SelectorPinType значение NewType
617   Вызывает this->ChangeSelectorPinType(NewType)
618   Возвращает true
620 Иначе
622   Если (OutputVarGuids.Contains(PinToChange->PersistentGuid))
624     Возвращает Super::OnNewPinTypeRequested(PinToChange, NewType)
626   Иначе
626     Если (UEdGraphSchema_Niagara::IsPinWildcard(PinToChange))
629       Объявляет — int32 OutputIndex = INDEX_NONE;
631       Объявляет — TArray<UEdGraphPin*> InputPins;
632       Вызывает GetInputPins(InputPins)
634       Вызывает InputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin; })
639       Цикл — for(int32 Idx = 0; Idx < OutputVars.Num(); Idx++)
641         Объявляет — TArray<UEdGraphPin*> OptionPins = GetOptionPins(Idx);
642         Если (OptionPins.Contains(PinToChange))
644           Записывает в OutputIndex значение Idx
648       Объявляет — TSet<FName> OutputNames;
649       Перебор — for (const FNiagaraVariable& Output : OutputVars)
651         Вызывает OutputNames.Add(Output.GetName())
654       Объявляет — FName VariableAfterTypeChangeName = FNiagaraUtilities::GetUniqueName(NewType.GetFName(), OutputNames);
655       Объявляет — FNiagaraVariable OldVariable(OutputVars[OutputIndex].GetType(), OutputVars[OutputIndex].GetType().GetFName());
656       Объявляет — FNiagaraVariable TmpVar(NewType, VariableAfterTypeChangeName);
658       Объявляет — int32 Value = INDEX_NONE;
659       Объявляет — TArray<int32> OptionValues = GetOptionValues();
660       Цикл — for(int32 OptionIndex = 0; OptionIndex < OptionValues.Num(); OptionIndex++)
662         Объявляет — FString CandidateNameForValue = GetOptionPinName(OldVariable, OptionValues[OptionIndex]).ToString();
663         Если (CandidateNameForValue.Equals(PinToChange->GetName()))
665           Записывает в Value значение OptionValues[OptionIndex]
669       Если (OutputIndex != INDEX_NONE && Value != INDEX_NONE)
671         Записывает в PinToChange->PinName значение GetOptionPinName(TmpVar, Value)
672         Объявляет — UEdGraphPin* OutputPin = GetPinByPersistentGuid(OutputVarGuids[OutputIndex]);
674         Возвращает Super::OnNewPinTypeRequested(OutputPin, NewType)
679 Возвращает false
```

<a id="sym-385762"></a>

## UNiagaraNodeSelect::OnNewPinTypeRequested::__anon9f2c0e220702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 635 · function

```
UNiagaraNodeSelect::OnNewPinTypeRequested::__anon9f2c0e220702(UEdGraphPin* Pin)
```

Лямбда AST · строки 635–637

```
634 Захват лямбды — []
636 Возвращает Pin->bOrphanedPin
```

<a id="sym-385763"></a>

## UNiagaraNodeSelect::PostInitProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 682 · function

```
void UNiagaraNodeSelect::PostInitProperties()
```

AST · строки 682–713

```
684 Вызывает Super::PostInitProperties()
686 Если (!SelectorPinGuid.IsValid())
688   Записывает в SelectorPinGuid значение FGuid::NewGuid()
691 Вызывает OutputVarGuids.Reserve(OutputVars.Num())
693 Цикл — for (int32 OutputIndex = 0; OutputIndex < OutputVars.Num(); OutputIndex++)
695   Если (!OutputVarGuids[OutputIndex].IsValid())
697     Записывает в OutputVarGuids[OutputIndex] значение FGuid::NewGuid()
701 Цикл — for (int32 OutputIndex = 0; OutputIndex < OutputVars.Num(); OutputIndex++)
703   Если (!OutputVars[OutputIndex].GetType().IsValid())
705     Записывает в OutputVars[OutputIndex] значение FNiagaraVariable(FNiagaraTypeDefinition::GetWildcardDef(), FName(TEXT("Wildcard Output") + FString::FromInt(OutputIndex)))
709 Если (!SelectorPinType.IsValid())
711   Записывает в SelectorPinType значение FNiagaraTypeDefinition::GetWildcardDef()
```

<a id="sym-385764"></a>

## UNiagaraNodeSelect::IsPinStatic

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 715 · function

```
bool UNiagaraNodeSelect::IsPinStatic(const UEdGraphPin * Pin) const
```

AST · строки 715–718

```
717 Возвращает Pin->PersistentGuid.IsValid() && (Pin->PersistentGuid == SelectorPinGuid || OutputVarGuids.Contains(Pin->PersistentGuid))
```

<a id="sym-385765"></a>

## UNiagaraNodeSelect::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 720 · function

```
TArray<int32> UNiagaraNodeSelect::GetOptionValues() const
```

AST · строки 720–757

```
722 Объявляет — TArray<int32> SelectorValues;
724 Если (FNiagaraTypeDefinition::GetBoolDef().IsSameBaseDefinition(SelectorPinType))
726   Записывает в SelectorValues значение { 1, 0 }
728 Иначе
728   Если (FNiagaraTypeDefinition::GetIntDef().IsSameBaseDefinition(SelectorPinType))
730     Объявляет — int32 NewOptionsCount = FMath::Max(2, NumOptionsPerVariable);
731     Вызывает SelectorValues.Reserve(NewOptionsCount)
732     Цикл — for(int32 Index = 0; Index < NewOptionsCount; Index++)
734       Вызывает SelectorValues.Add(Index)
737   Иначе
737     Если (SelectorPinType.IsEnum() && SelectorPinType.IsValid() && SelectorPinType.GetEnum())
739       Объявляет — UEnum* Enum = SelectorPinType.GetEnum();
740       Объявляет — const int32 TotalEnumEntryCount = Enum->NumEnums() - 1;
741       Если (TotalEnumEntryCount > 0)
743         Вызывает SelectorValues.Reserve(TotalEnumEntryCount)
744         Объявляет — int32 ValidEnumEntryCount = 0;
745         Цикл — for (int32 EnumIndex = 0; EnumIndex < TotalEnumEntryCount; EnumIndex++)
747           Если (FNiagaraEditorUtilities::IsEnumIndexVisible(Enum, EnumIndex))
749             Операция — ValidEnumEntryCount++
750             Вызывает SelectorValues.Add(static_cast<int32>(Enum->GetValueByIndex(EnumIndex)))
756 Возвращает SelectorValues
```

<a id="sym-385766"></a>

## UNiagaraNodeSelect::GetSelectorPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 759 · function

```
FName UNiagaraNodeSelect::GetSelectorPinName() const
```

AST · строки 759–762

```
761 Возвращает FName(TEXT("Selector"))
```

<a id="sym-385767"></a>

## UNiagaraNodeSelect::GetIntegerAddButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 764 · function

```
FText UNiagaraNodeSelect::GetIntegerAddButtonTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "IntegerAddButtonTooltip", "Add a new input pin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает LOCTEXT("IntegerAddButtonTooltip", "Add a new input pin")
```

<a id="sym-385768"></a>

## UNiagaraNodeSelect::GetIntegerRemoveButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 769 · function

```
FText UNiagaraNodeSelect::GetIntegerRemoveButtonTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "IntegerRemoveButtonTooltip", "Remove the input pin with the highest index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает LOCTEXT("IntegerRemoveButtonTooltip", "Remove the input pin with the highest index")
```

<a id="sym-385769"></a>

## UNiagaraNodeSelect::ShowAddIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 774 · function

```
EVisibility UNiagaraNodeSelect::ShowAddIntegerButton() const
```

AST · строки 774–777

```
776 Возвращает SelectorPinType.IsSameBaseDefinition(FNiagaraTypeDefinition::GetIntDef()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-385770"></a>

## UNiagaraNodeSelect::ShowRemoveIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.cpp, строка 779 · function

```
EVisibility UNiagaraNodeSelect::ShowRemoveIntegerButton() const
```

AST · строки 779–782

```
781 Возвращает SelectorPinType.IsSameBaseDefinition(FNiagaraTypeDefinition::GetIntDef()) && NumOptionsPerVariable > 2 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-385771"></a>

## UNiagaraNodeSelect::UNiagaraNodeSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 20 · prototype

```
UNiagaraNodeSelect::UNiagaraNodeSelect()
```

[Разбор связанной реализации](symbols-0386.md#sym-385722)

<a id="sym-385772"></a>

## UNiagaraNodeSelect::ChangeValuePinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 28 · prototype

```
void UNiagaraNodeSelect::ChangeValuePinType(int32 Index,FNiagaraTypeDefinition Type)
```

[Разбор связанной реализации](symbols-0386.md#sym-385723)

<a id="sym-385773"></a>

## UNiagaraNodeSelect::ChangeSelectorPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 29 · prototype

```
void UNiagaraNodeSelect::ChangeSelectorPinType(FNiagaraTypeDefinition Type)
```

[Разбор связанной реализации](symbols-0386.md#sym-385724)

<a id="sym-385774"></a>

## UNiagaraNodeSelect::GetSelectorPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 31 · prototype

```
class:UEdGraphPin * UNiagaraNodeSelect::GetSelectorPin() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385725)

<a id="sym-385775"></a>

## UNiagaraNodeSelect::GetOptionPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 32 · prototype

```
TArray<class UEdGraphPin * > UNiagaraNodeSelect::GetOptionPins(int32 Index) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385726)

<a id="sym-385776"></a>

## UNiagaraNodeSelect::GetValuePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 33 · prototype

```
TArray<class UEdGraphPin * > UNiagaraNodeSelect::GetValuePins(int32 Index) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385727)

<a id="sym-385777"></a>

## UNiagaraNodeSelect::GetOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 34 · prototype

```
class:UEdGraphPin * UNiagaraNodeSelect::GetOutputPin(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385728)

<a id="sym-385778"></a>

## UNiagaraNodeSelect::AddIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 36 · prototype

```
void UNiagaraNodeSelect::AddIntegerInputPin()
```

[Разбор связанной реализации](symbols-0386.md#sym-385729)

<a id="sym-385779"></a>

## UNiagaraNodeSelect::RemoveIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 37 · prototype

```
void UNiagaraNodeSelect::RemoveIntegerInputPin()
```

[Разбор связанной реализации](symbols-0386.md#sym-385730)

<a id="sym-385780"></a>

## UNiagaraNodeSelect::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 39 · prototype

```
TArray<int32> UNiagaraNodeSelect::GetOptionValues() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385765)

<a id="sym-385781"></a>

## UNiagaraNodeSelect::PostInitProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 43 · prototype

```
void UNiagaraNodeSelect::PostInitProperties()
```

[Разбор связанной реализации](symbols-0386.md#sym-385763)

Комментарий исходника

```
UObject interface
```

<a id="sym-385782"></a>

## UNiagaraNodeSelect::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 46 · prototype

```
void UNiagaraNodeSelect::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385734)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-385783"></a>

## UNiagaraNodeSelect::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 47 · prototype

```
FText UNiagaraNodeSelect::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385731)

<a id="sym-385784"></a>

## UNiagaraNodeSelect::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 48 · prototype

```
FText UNiagaraNodeSelect::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385732)

<a id="sym-385785"></a>

## UNiagaraNodeSelect::AddPinSearchMetaDataInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 49 · prototype

```
void UNiagaraNodeSelect::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385733)

<a id="sym-385786"></a>

## UNiagaraNodeSelect::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 50 · prototype

```
FLinearColor UNiagaraNodeSelect::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385735)

<a id="sym-385787"></a>

## UNiagaraNodeSelect::GetIconAndTint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 51 · prototype

```
FSlateIcon UNiagaraNodeSelect::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385736)

<a id="sym-385788"></a>

## UNiagaraNodeSelect::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 52 · prototype

```
void UNiagaraNodeSelect::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385737)

<a id="sym-385789"></a>

## UNiagaraNodeSelect::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 53 · prototype

```
void UNiagaraNodeSelect::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385738)

<a id="sym-385790"></a>

## UNiagaraNodeSelect::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 54 · prototype

```
void UNiagaraNodeSelect::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385739)

<a id="sym-385791"></a>

## UNiagaraNodeSelect::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 57 · prototype

```
void UNiagaraNodeSelect::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385744)

Комментарий исходника

```
UNiagaraNode interface
```

<a id="sym-385792"></a>

## UNiagaraNodeSelect::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 58 · prototype

```
bool UNiagaraNodeSelect::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385745)

<a id="sym-385793"></a>

## UNiagaraNodeSelect::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 59 · prototype

```
bool UNiagaraNodeSelect::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385760)

<a id="sym-385794"></a>

## UNiagaraNodeSelect::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 60 · prototype

```
bool UNiagaraNodeSelect::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385761)

<a id="sym-385795"></a>

## UNiagaraNodeSelect::PinTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 61 · prototype

```
void UNiagaraNodeSelect::PinTypeChanged(UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385746)

<a id="sym-385796"></a>

## UNiagaraNodeSelect::AddWidgetsToOutputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 62 · prototype

```
void UNiagaraNodeSelect::AddWidgetsToOutputBox(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0386.md#sym-385747)

<a id="sym-385797"></a>

## UNiagaraNodeSelect::AddWidgetsToInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 63 · prototype

```
void UNiagaraNodeSelect::AddWidgetsToInputBox(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0386.md#sym-385748)

<a id="sym-385798"></a>

## UNiagaraNodeSelect::GetWildcardPinHoverConnectionTextAddition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 64 · prototype

```
void UNiagaraNodeSelect::GetWildcardPinHoverConnectionTextAddition(const UEdGraphPin * WildcardPin,const UEdGraphPin * OtherPin,ECanCreateConnectionResponse ConnectionResponse,FString & OutString) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385749)

<a id="sym-385799"></a>

## UNiagaraNodeSelect::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 65 · prototype

```
void UNiagaraNodeSelect::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385757)

<a id="sym-385800"></a>

## UNiagaraNodeSelect::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 68 · prototype

```
bool UNiagaraNodeSelect::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385750)

Комментарий исходника

```
UNiagaraNodeWithDynamicPins interface
```

<a id="sym-385801"></a>

## UNiagaraNodeSelect::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 69 · prototype

```
bool UNiagaraNodeSelect::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385751)

<a id="sym-385802"></a>

## UNiagaraNodeSelect::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 70 · prototype

```
void UNiagaraNodeSelect::MoveDynamicPin(UEdGraphPin * Pin,int32 DirectionToMove)
```

[Разбор связанной реализации](symbols-0386.md#sym-385753)

<a id="sym-385803"></a>

## UNiagaraNodeSelect::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 71 · prototype

```
bool UNiagaraNodeSelect::CanRenamePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385755)

<a id="sym-385804"></a>

## UNiagaraNodeSelect::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 74 · prototype

```
FString UNiagaraNodeSelect::GetInputCaseName(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385756)

Комментарий исходника

```
UNiagaraNodeUsageSelector interface
```

<a id="sym-385805"></a>

## UNiagaraNodeSelect::PreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 77 · prototype

```
void UNiagaraNodeSelect::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385758)

Комментарий исходника

```
INotifyOnEnumChanged interface
```

<a id="sym-385806"></a>

## UNiagaraNodeSelect::PostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 78 · prototype

```
void UNiagaraNodeSelect::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385759)

<a id="sym-385807"></a>

## UNiagaraNodeSelect::IsPinStatic

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 81 · prototype

```
bool UNiagaraNodeSelect::IsPinStatic(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385764)

Комментарий исходника

```
Checks if the pin is one of the 'static' pins (selector or output)
```

<a id="sym-385808"></a>

## UNiagaraNodeSelect::GetSelectorPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 82 · prototype

```
FName UNiagaraNodeSelect::GetSelectorPinName() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385766)

<a id="sym-385809"></a>

## UNiagaraNodeSelect::GetIntegerAddButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 84 · prototype

```
FText UNiagaraNodeSelect::GetIntegerAddButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385767)

<a id="sym-385810"></a>

## UNiagaraNodeSelect::GetIntegerRemoveButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 85 · prototype

```
FText UNiagaraNodeSelect::GetIntegerRemoveButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385768)

<a id="sym-385811"></a>

## UNiagaraNodeSelect::ShowAddIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 86 · prototype

```
EVisibility UNiagaraNodeSelect::ShowAddIntegerButton() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385769)

<a id="sym-385812"></a>

## UNiagaraNodeSelect::ShowRemoveIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSelect.h, строка 87 · prototype

```
EVisibility UNiagaraNodeSelect::ShowRemoveIntegerButton() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385770)

<a id="sym-385813"></a>

## UNiagaraNodeSimTargetSelector::UNiagaraNodeSimTargetSelector

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 11 · function

```
UNiagaraNodeSimTargetSelector::UNiagaraNodeSimTargetSelector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-385814"></a>

## UNiagaraNodeSimTargetSelector::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 16 · function

```
void UNiagaraNodeSimTargetSelector::AllocateDefaultPins()
```

AST · строки 16–43

```
18 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
20 Записывает в NumOptionsPerVariable значение 2
23 Перебор — for (FNiagaraVariable& Var : OutputVars)
25   Вызывает AddOptionPin(Var, 0)
29 Перебор — for (FNiagaraVariable& Var : OutputVars)
31   Вызывает AddOptionPin(Var, 1)
35 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
37   Объявляет — const FNiagaraVariable& Var = OutputVars[Index];
38   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Var.GetType()), Var.GetName());
39   Записывает в NewPin->PersistentGuid значение OutputVarGuids[Index]
42 Вызывает CreateAddPin(EGPD_Output)
```

<a id="sym-385815"></a>

## UNiagaraNodeSimTargetSelector::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 45 · function

```
FString UNiagaraNodeSimTargetSelector::GetInputCaseName(int32 Case) const
```

AST · строки 45–48

```
47 Возвращает Case == 0 ? TEXT("CPU VM") : TEXT("GPU Shader")
```

<a id="sym-385816"></a>

## UNiagaraNodeSimTargetSelector::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 50 · function

```
TArray<int32> UNiagaraNodeSimTargetSelector::GetOptionValues() const
```

AST · строки 50–59

```
52 Объявляет — TArray<int32> OptionValues;
53 Цикл — for(int32 Value = 0; Value < StaticEnum<ENiagaraSimTarget>()->NumEnums(); Value++)
55   Вызывает OptionValues.Add(Value)
58 Возвращает OptionValues
```

<a id="sym-385817"></a>

## UNiagaraNodeSimTargetSelector::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 61 · function

```
void UNiagaraNodeSimTargetSelector::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 61–99

```
63 Объявляет — FPinCollectorArray InputPins;
64 Вызывает GetCompilationInputPins(InputPins)
65 Объявляет — FPinCollectorArray OutputPins;
66 Вызывает GetCompilationOutputPins(OutputPins)
69 Объявляет — bool bCPUSim = Translator->IsCompileOptionDefined(*FNiagaraCompileOptions::CpuScriptDefine);
70 Объявляет — bool bGPUSim = Translator->IsCompileOptionDefined(*FNiagaraCompileOptions::GpuScriptDefine);
72 Если (Translator->GetTargetUsage() >= ENiagaraScriptUsage::Function && Translator->GetTargetUsage() <= ENiagaraScriptUsage::DynamicInput)
75   Записывает в bCPUSim значение true
78 Объявляет — int32 VarIdx;
79 Если (bCPUSim/*SimulationTarget == ENiagaraSimTarget::CPUSim*/)
81   Записывает в VarIdx значение 0
83 Иначе
83   Если (bGPUSim/*SimulationTarget == ENiagaraSimTarget::GPUComputeSim*/)
85     Записывает в VarIdx значение InputPins.Num() / 2
87   Иначе
89     Вызывает Translator->Error(LOCTEXT("InvalidSimTarget", "Unknown simulation target"), this, nullptr)
90     Завершает вызов без значения
93 Вызывает Outputs.SetNumUninitialized(OutputPins.Num())
94 Цикл — for (int32 i = 0; i < OutputVars.Num(); i++)
96   Объявляет — int32 InputIdx = Translator->CompileInputPin(InputPins[VarIdx + i]);
97   Записывает в Outputs[i] значение InputIdx
```

<a id="sym-385818"></a>

## UNiagaraNodeSimTargetSelector::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 101 · function

```
UEdGraphPin * UNiagaraNodeSimTargetSelector::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–104

```
103 Возвращает nullptr
```

<a id="sym-385819"></a>

## UNiagaraNodeSimTargetSelector::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 106 · function

```
void UNiagaraNodeSimTargetSelector::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

Передаёт управление UNiagaraNode::BuildParameterMapHistory с аргументами OutHistory, bRecursive, bFilterForCompilation. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает UNiagaraNode::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
```

<a id="sym-385820"></a>

## UNiagaraNodeSimTargetSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 111 · function

```
FText UNiagaraNodeSimTargetSelector::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "SimTargetSelectorDesc", "If the simulation target matches, then the traversal will follow that path.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает LOCTEXT("SimTargetSelectorDesc", "If the simulation target matches, then the traversal will follow that path.")
```

<a id="sym-385821"></a>

## UNiagaraNodeSimTargetSelector::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.cpp, строка 116 · function

```
FText UNiagaraNodeSimTargetSelector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "SimTargetSelectorTitle", "Select by Simulation Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает LOCTEXT("SimTargetSelectorTitle", "Select by Simulation Target")
```

<a id="sym-385822"></a>

## UNiagaraNodeSimTargetSelector::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 15 · prototype

```
void UNiagaraNodeSimTargetSelector::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385814)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385823"></a>

## UNiagaraNodeSimTargetSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 16 · prototype

```
FText UNiagaraNodeSimTargetSelector::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385820)

<a id="sym-385824"></a>

## UNiagaraNodeSimTargetSelector::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 17 · prototype

```
FText UNiagaraNodeSimTargetSelector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385821)

<a id="sym-385825"></a>

## UNiagaraNodeSimTargetSelector::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 21 · prototype

```
void UNiagaraNodeSimTargetSelector::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385817)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-385826"></a>

## UNiagaraNodeSimTargetSelector::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 22 · prototype

```
void UNiagaraNodeSimTargetSelector::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385819)

<a id="sym-385827"></a>

## UNiagaraNodeSimTargetSelector::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 23 · prototype

```
UEdGraphPin * UNiagaraNodeSimTargetSelector::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385818)

<a id="sym-385828"></a>

## UNiagaraNodeSimTargetSelector::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 28 · prototype

```
FString UNiagaraNodeSimTargetSelector::GetInputCaseName(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385815)

Комментарий исходника

```
~ Begin UNiagaraNodeUsageSelector Interface
```

<a id="sym-385829"></a>

## UNiagaraNodeSimTargetSelector::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeSimTargetSelector.h, строка 29 · prototype

```
TArray<int32> UNiagaraNodeSimTargetSelector::GetOptionValues() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385816)

<a id="sym-385830"></a>

## UNiagaraNodeStaticSwitch::UNiagaraNodeStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 39 · function

```
UNiagaraNodeStaticSwitch::UNiagaraNodeStaticSwitch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–42

```
40 Инициализирует — : Super(ObjectInitializer), InputParameterName(FName(TEXT("Undefined parameter name"))), IsValueSet(false), SwitchValue(0)
41 Пустое тело функции.
```

<a id="sym-385831"></a>

## UNiagaraNodeStaticSwitch::GetInputType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 44 · function

```
FNiagaraTypeDefinition UNiagaraNodeStaticSwitch::GetInputType() const
```

AST · строки 44–59

```
46 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
48   Возвращает FNiagaraTypeDefinition::GetBoolDef()
50 Иначе
50   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
52     Возвращает FNiagaraTypeDefinition::GetIntDef()
54   Иначе
54     Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.Enum)
56       Возвращает FNiagaraTypeDefinition(SwitchTypeData.Enum)
58 Возвращает FNiagaraTypeDefinition()
```

<a id="sym-385832"></a>

## UNiagaraNodeStaticSwitch::OnInputCaseLabelSubmitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 61 · function

```
void UNiagaraNodeStaticSwitch::OnInputCaseLabelSubmitted(const FText & Text,ETextCommit::Type Arg,int32 InputCase) const
```

AST · строки 61–77

```
63 Если (UNiagaraScriptVariable* StaticSwitchVariable = GetStaticSwitchScriptVariable())
65   Вызывает StaticSwitchVariable->PreEditChange(nullptr)
67   Записывает в StaticSwitchVariable->Metadata.WidgetCustomization.WidgetType значение ENiagaraInputWidgetType::EnumStyle
69   Если (ensure(StaticSwitchVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.IsValidIndex(InputCase)))
71     Записывает в StaticSwitchVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues[InputCase].DisplayName значение Text
74   Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
75   Вызывает StaticSwitchVariable->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-385833"></a>

## UNiagaraNodeStaticSwitch::VerifyCaseLabelCandidate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 79 · function

```
bool UNiagaraNodeStaticSwitch::VerifyCaseLabelCandidate(const FText & InCandidate,FText & OutErrorMessage) const
```

AST · строки 79–100

```
81 Объявляет — bool bResult = Super::VerifyCaseLabelCandidate(InCandidate, OutErrorMessage);
82 Если (bResult == false)
84   Возвращает bResult
87 Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
89   Перебор — for(const FNiagaraWidgetNamedIntegerInputValue& Value : ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues)
91     Если (Value.DisplayName.CompareToCaseIgnored(InCandidate) == 0)
93       Записывает в OutErrorMessage значение LOCTEXT("CaseAlreadyExists", "This case already exists. Choose a different label!")
94       Возвращает false
99 Возвращает true
```

<a id="sym-385834"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 102 · function

```
FText UNiagaraNodeStaticSwitch::GetInputCaseTooltip(int32 InputCase) const
```

AST · строки 102–113

```
104 Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
106   Если (ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.IsValidIndex(InputCase))
108     Возвращает ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues[InputCase].Tooltip
112 Возвращает FText::GetEmpty()
```

<a id="sym-385835"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 115 · function

```
FText UNiagaraNodeStaticSwitch::GetInputCaseButtonTooltip(int32 Case) const
```

AST · строки 115–118

```
117 Возвращает FText::FormatOrdered(LOCTEXT("SummonCaseLabelButtonTooltip", "If input is {0}.\nEdit the case label & tooltip. Editing these will set the widget type to 'Enum Style'."), FText::FromString(FString::FromInt(Case)))
```

<a id="sym-385836"></a>

## UNiagaraNodeStaticSwitch::OnInputCaseTooltipSubmitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 120 · function

```
void UNiagaraNodeStaticSwitch::OnInputCaseTooltipSubmitted(const FText & Text,ETextCommit::Type Arg,int32 InputCase) const
```

AST · строки 120–132

```
122 Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
124   Вызывает ScriptVariable->PreEditChange(nullptr)
125   Если (ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.IsValidIndex(InputCase))
127     Записывает в ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues[InputCase].Tooltip значение Text
128     Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
129     Вызывает ScriptVariable->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-385837"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseContextOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 134 · function

```
TSharedRef<SWidget> UNiagaraNodeStaticSwitch::GetInputCaseContextOptions(int32 Case)
```

AST · строки 134–167

```
136 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
138   Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
141     Если (Case >= ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num())
143       Объявляет — int32 PreviousElementCount = ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num();
144       Вызывает ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Reserve(Case + 1)
146       Цикл — for(int32 MissingElementIndex = PreviousElementCount; MissingElementIndex <= Case; MissingElementIndex++)
148         Объявляет — FNiagaraWidgetNamedIntegerInputValue& NamedIntegerInputValue = ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.AddDefaulted_GetRef();
149         Записывает в NamedIntegerInputValue.DisplayName значение FText::FromString(FString::FromInt(Case))
153     Объявляет — TSharedRef<FStructOnScope> MenuStruct = MakeShared<FStructOnScope>(StaticStruct<FNiagaraWidgetNamedIntegerInputValue>(), (uint8*) &GetStaticSwitchScriptVariable()->Metadata.WidgetCustomization.EnumStyleDropdownValues[Case]);
153     Операция — ;
154     Вызывает MenuStruct->SetPackage(GetPackage())
155     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
157     Объявляет — FDetailsViewArgs DetailsViewArgs;
158     Записывает в DetailsViewArgs.bAllowSearch значение false
159     Записывает в DetailsViewArgs.NotifyHook значение this
160     Объявляет — TSharedRef<IStructureDetailsView> StructureView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, FStructureDetailsViewArgs(), MenuStruct);
162     Возвращает StructureView->GetWidget().ToSharedRef()
166 Возвращает SNullWidget::NullWidget
```

<a id="sym-385838"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 169 · function

```
FString UNiagaraNodeStaticSwitch::GetInputCaseName(int32 Case) const
```

AST · строки 169–202

```
171 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
173   Если (Case == 0)
175     Возвращает TEXT("False")
177   Если (Case == 1)
179     Возвращает TEXT("True")
182 Иначе
182   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
184     Объявляет — UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable();
185     Если (ScriptVariable && ScriptVariable->Metadata.WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle)
187       Если (ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.IsValidIndex(Case))
189         Возвращает ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues[Case].DisplayName.ToString()
193     Возвращает FString::FromInt(Case)
195   Иначе
195     Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.Enum)
197       Объявляет — FText EnumDisplayText = SwitchTypeData.Enum->GetDisplayNameTextByValue(Case);
198       Возвращает *FTextInspector::GetSourceString(EnumDisplayText)
201 Возвращает TEXT("")
```

<a id="sym-385839"></a>

## UNiagaraNodeStaticSwitch::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 205 · function

```
void UNiagaraNodeStaticSwitch::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 205–215

```
207 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
209 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
211 Если (MemberPropertyName != NAME_None)
213   Вызывает ReallocatePins()
```

<a id="sym-385840"></a>

## UNiagaraNodeStaticSwitch::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 219 · function

```
TArray<int32> UNiagaraNodeStaticSwitch::GetOptionValues() const
```

AST · строки 219–259

```
221 Объявляет — TArray<int32> OptionValues;
222 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
224   Записывает в OptionValues значение { 1, 0 }
226 Иначе
226   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
228     Объявляет — int32 EnumEntries = INDEX_NONE;
229     Объявляет — bool bUseEnumDisplay = false;
230     Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
232       Если (ScriptVariable->Metadata.WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle)
234         Записывает в EnumEntries значение ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num()
235         Записывает в bUseEnumDisplay значение true
239     Объявляет — int32 NewOptionsCount = bUseEnumDisplay ? EnumEntries : NumOptionsPerVariable;
240     Цикл — for(int32 Counter = 0; Counter < NewOptionsCount; Counter++)
242       Вызывает OptionValues.Add(Counter)
245   Иначе
245     Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.Enum)
247       Объявляет — UEnum* Enum = SwitchTypeData.Enum;
249       Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
251         Если (FNiagaraEditorUtilities::IsEnumIndexVisible(Enum, EnumIndex))
253           Вызывает OptionValues.Add(static_cast<int32>(Enum->GetValueByIndex(EnumIndex)))
258 Возвращает OptionValues
```

<a id="sym-385841"></a>

## UNiagaraNodeStaticSwitch::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 261 · function

```
bool UNiagaraNodeStaticSwitch::CanModifyPin(const UEdGraphPin * Pin) const
```

AST · строки 261–269

```
263 Если (IsAddPin(Pin))
265   Возвращает false
268 Возвращает true
```

<a id="sym-385842"></a>

## UNiagaraNodeStaticSwitch::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 271 · function

```
bool UNiagaraNodeStaticSwitch::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

AST · строки 271–281

```
273 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == Pin->PersistentGuid; };
274 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
275 Если (FoundIndex != INDEX_NONE && OutputVars.IsValidIndex(FoundIndex + DirectionToMove))
277   Возвращает Pin->Direction == EGPD_Output && Pin->bOrphanedPin == false
280 Возвращает false
```

<a id="sym-385843"></a>

## UNiagaraNodeStaticSwitch::CanMovePin::__anon8b04d05c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 273 · function

```
UNiagaraNodeStaticSwitch::CanMovePin::__anon8b04d05c0102(const FGuid& Guid)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [=]
273 Возвращает Guid == Pin->PersistentGuid
```

<a id="sym-385844"></a>

## UNiagaraNodeStaticSwitch::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 283 · function

```
void UNiagaraNodeStaticSwitch::MoveDynamicPin(UEdGraphPin * Pin,int32 MoveAmount)
```

AST · строки 283–301

```
285 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == Pin->PersistentGuid; };
286 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
287 Если (FoundIndex != INDEX_NONE && OutputVars.IsValidIndex(FoundIndex + MoveAmount))
289   Вызывает this->Modify()
291   Объявляет — FNiagaraVariable TmpVar = OutputVars[FoundIndex];
292   Записывает в OutputVars[FoundIndex] значение OutputVars[FoundIndex + MoveAmount]
293   Записывает в OutputVars[FoundIndex + MoveAmount] значение TmpVar
295   Объявляет — FGuid TmpGuid = OutputVarGuids[FoundIndex];
296   Записывает в OutputVarGuids[FoundIndex] значение OutputVarGuids[FoundIndex + MoveAmount]
297   Записывает в OutputVarGuids[FoundIndex + MoveAmount] значение TmpGuid
299   Вызывает ReallocatePins()
```

<a id="sym-385845"></a>

## UNiagaraNodeStaticSwitch::MoveDynamicPin::__anon8b04d05c0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 285 · function

```
UNiagaraNodeStaticSwitch::MoveDynamicPin::__anon8b04d05c0202(const FGuid& Guid)
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [=]
285 Возвращает Guid == Pin->PersistentGuid
```

<a id="sym-385846"></a>

## UNiagaraNodeStaticSwitch::PreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 303 · function

```
void UNiagaraNodeStaticSwitch::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 303–306

```
304 Пустое тело функции.
```

<a id="sym-385847"></a>

## UNiagaraNodeStaticSwitch::PostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 308 · function

```
void UNiagaraNodeStaticSwitch::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 308–318

```
310 Объявляет — const bool bHasUnderlyingEnumChanged = SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && Changed == SwitchTypeData.Enum;
311 Объявляет — const bool bShouldAutoRefresh = SwitchTypeData.bAutoRefreshEnabled == true || NiagaraStaticSwitchCVars::bEnabledAutoRefreshOldStaticSwitches;
314 Если (bHasUnderlyingEnumChanged && bShouldAutoRefresh && !GetNiagaraGraph()->IsCompilationCopy())
316   Вызывает RefreshFromExternalChanges()
```

<a id="sym-385848"></a>

## UNiagaraNodeStaticSwitch::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 320 · function

```
void UNiagaraNodeStaticSwitch::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 320–329

```
322 Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraWidgetNamedIntegerInputValue, DisplayName) || PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraWidgetNamedIntegerInputValue, Tooltip))
324   Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
326     Вызывает ScriptVariable->PreEditChange(PropertyAboutToChange)
```

<a id="sym-385849"></a>

## UNiagaraNodeStaticSwitch::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 331 · function

```
void UNiagaraNodeStaticSwitch::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 331–351

```
333 Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraWidgetNamedIntegerInputValue, DisplayName) || PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraWidgetNamedIntegerInputValue, Tooltip))
335   Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
338     Если (ScriptVariable->Metadata.WidgetCustomization.WidgetType != ENiagaraInputWidgetType::EnumStyle)
340       Записывает в ScriptVariable->Metadata.WidgetCustomization.WidgetType значение ENiagaraInputWidgetType::EnumStyle
342       Объявляет — FText NotificationText = FText::FormatOrdered(LOCTEXT("WidgetTypeOfStaticSwitchSetToEnumStyle", "Variable {0}'s widget style has been set to 'Enum Style' to support display of custom names and tooltips."), FText::FromName(ScriptVariable->Variable.GetName()));
343       Объявляет — FNotificationInfo NotificationInfo(NotificationText);
344       Записывает в NotificationInfo.ExpireDuration значение 5.f
345       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
347     Объявляет — FPropertyChangedEvent PropertyChangedEventNonConst = PropertyChangedEvent;
348     Вызывает ScriptVariable->PostEditChangeProperty(PropertyChangedEventNonConst)
```

<a id="sym-385850"></a>

## UNiagaraNodeStaticSwitch::GetOptionPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 353 · function

```
FName UNiagaraNodeStaticSwitch::GetOptionPinName(const FNiagaraVariable & Variable,int32 Value) const
```

AST · строки 353–380

```
355 Объявляет — FString Suffix = TEXT("");
356 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
358   Если (Value == 0)
360     Записывает в Suffix значение TEXT("false")
362   Если (Value == 1)
364     Записывает в Suffix значение TEXT("true")
367 Иначе
367   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
369     Записывает в Suffix значение FString::FromInt(Value)
371   Иначе
371     Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.Enum)
375       Объявляет — FText EnumDisplayText = SwitchTypeData.Enum->GetDisplayNameTextByValue(Value);
376       Записывает в Suffix значение *FTextInspector::GetSourceString(EnumDisplayText)
379 Возвращает FName(Variable.GetName().ToString() + FString::Printf(TEXT(" if %s"), *Suffix))
```

<a id="sym-385851"></a>

## UNiagaraNodeStaticSwitch::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 382 · function

```
void UNiagaraNodeStaticSwitch::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

AST · строки 382–391

```
384 Если (IsSetByCompiler())
386   Если (const FNiagaraVariable* Found = FNiagaraConstants::FindStaticSwitchConstant(SwitchTypeData.SwitchConstant))
388     Вызывает InOutFunctionAliasContext.AddPendingStaticSwitchVariable(*Found, static_cast<uint8>(SwitchTypeData.SwitchType))
```

<a id="sym-385852"></a>

## UNiagaraNodeStaticSwitch::ChangeSwitchParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 393 · function

```
void UNiagaraNodeStaticSwitch::ChangeSwitchParameterName(const FName & NewName)
```

AST · строки 393–399

```
395 Вызывает GetNiagaraGraph()->RenameStaticSwitch(this, NewName)
397 Вызывает ReallocatePins()
398 Вызывает VisualsChangedDelegate.Broadcast(this)
```

<a id="sym-385853"></a>

## UNiagaraNodeStaticSwitch::OnSwitchParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 401 · function

```
void UNiagaraNodeStaticSwitch::OnSwitchParameterTypeChanged(const FNiagaraTypeDefinition & OldType)
```

AST · строки 401–428

```
403 Объявляет — TOptional<FNiagaraVariableMetaData> AlreadyExistingMetaData = GetNiagaraGraph()->GetMetaData(FNiagaraVariable(GetInputType(), InputParameterName));
404 Объявляет — TOptional<FNiagaraVariableMetaData> OldMetaData = GetNiagaraGraph()->GetMetaData(FNiagaraVariable(OldType, InputParameterName));
407 Вызывает GetNiagaraGraph()->AddParameter(FNiagaraVariable(GetInputType(), InputParameterName), true)
410 Если (AlreadyExistingMetaData.IsSet() == false && OldMetaData.IsSet())
412   Вызывает GetNiagaraGraph()->SetMetaData(FNiagaraVariable(GetInputType(), InputParameterName), OldMetaData.GetValue())
416 Если (AlreadyExistingMetaData.IsSet() == false && GetInputType() == FNiagaraTypeDefinition::GetIntDef())
418   Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
420     Записывает в ScriptVariable->Metadata.WidgetCustomization.WidgetType значение ENiagaraInputWidgetType::EnumStyle
424 Вызывает RefreshFromExternalChanges()
426 Вызывает VisualsChangedDelegate.Broadcast(this)
427 Вызывает RemoveUnusedGraphParameter(FNiagaraVariable(OldType, InputParameterName))
```

<a id="sym-385854"></a>

## UNiagaraNodeStaticSwitch::SetSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 430 · function

```
void UNiagaraNodeStaticSwitch::SetSwitchValue(int Value)
```

AST · строки 430–434

```
432 Записывает в IsValueSet значение true
433 Записывает в SwitchValue значение Value
```

<a id="sym-385855"></a>

## UNiagaraNodeStaticSwitch::SetSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 436 · function

```
void UNiagaraNodeStaticSwitch::SetSwitchValue(const FCompileConstantResolver & ConstantResolver)
```

AST · строки 436–460

```
438 Если (!IsSetByCompiler() && !IsSetByPin())
440   Завершает вызов без значения
442 Вызывает ClearSwitchValue()
444 Объявляет — const FNiagaraVariable* Found = FNiagaraConstants::FindStaticSwitchConstant(SwitchTypeData.SwitchConstant);
445 Объявляет — FNiagaraVariable Constant = Found ? *Found : FNiagaraVariable();
446 Если (Found && ConstantResolver.ResolveConstant(Constant))
448   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
450     Записывает в SwitchValue значение Constant.GetValue<bool>()
451     Записывает в IsValueSet значение true
453   Иначе
453     Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer || SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum)
456       Записывает в SwitchValue значение Constant.GetValue<int32>()
457       Записывает в IsValueSet значение true
```

<a id="sym-385856"></a>

## UNiagaraNodeStaticSwitch::ClearSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 462 · function

```
void UNiagaraNodeStaticSwitch::ClearSwitchValue()
```

AST · строки 462–466

```
464 Записывает в IsValueSet значение false
465 Записывает в SwitchValue значение 0
```

<a id="sym-385857"></a>

## UNiagaraNodeStaticSwitch::IsSetByCompiler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 468 · function

```
bool UNiagaraNodeStaticSwitch::IsSetByCompiler() const
```

AST · строки 468–471

```
470 Возвращает !SwitchTypeData.SwitchConstant.IsNone()
```

<a id="sym-385858"></a>

## UNiagaraNodeStaticSwitch::IsSetByPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 473 · function

```
bool UNiagaraNodeStaticSwitch::IsSetByPin() const
```

AST · строки 473–476

```
475 Возвращает SwitchTypeData.bExposeAsPin && !IsSetByCompiler() && !IsDebugSwitch()
```

<a id="sym-385859"></a>

## UNiagaraNodeStaticSwitch::IsDebugSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 479 · function

```
bool UNiagaraNodeStaticSwitch::IsDebugSwitch() const
```

AST · строки 479–482

```
481 Возвращает SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.SwitchConstant == TEXT("Function.DebugState") && SwitchTypeData.Enum == FNiagaraTypeDefinition::GetFunctionDebugStateEnum()
```

<a id="sym-385860"></a>

## UNiagaraNodeStaticSwitch::RemoveUnusedGraphParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 484 · function

```
void UNiagaraNodeStaticSwitch::RemoveUnusedGraphParameter(const FNiagaraVariable & OldParameter)
```

AST · строки 484–500

```
486 Объявляет — TArray<FNiagaraVariable> GraphVariables = GetNiagaraGraph()->FindStaticSwitchInputs();
487 Объявляет — int Index = GraphVariables.Find(OldParameter);
488 Если (Index == INDEX_NONE)
491   Вызывает GetNiagaraGraph()->RemoveParameter(OldParameter, true)
493 Иначе
495   Вызывает GetNiagaraGraph()->NotifyGraphChanged()
499 Вызывает GetNiagaraGraph()->GetParameterReferenceMap()
```

<a id="sym-385861"></a>

## UNiagaraNodeStaticSwitch::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 502 · function

```
void UNiagaraNodeStaticSwitch::AllocateDefaultPins()
```

AST · строки 502–553

```
504 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
507 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
509   Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
511     Объявляет — int32 PreviousEntryCount = ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num();
512     Цикл — for(int32 MissingValueIndex = PreviousEntryCount; MissingValueIndex < 2; MissingValueIndex++)
514       Объявляет — FNiagaraWidgetNamedIntegerInputValue& NamedIntegerInputValue = ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.AddDefaulted_GetRef();
515       Записывает в NamedIntegerInputValue.DisplayName значение FText::FromString(FString::FromInt(MissingValueIndex))
520 Объявляет — TArray<int32> OptionValues = GetOptionValues();
521 Записывает в NumOptionsPerVariable значение OptionValues.Num()
523 Цикл — for (int32 i = 0; i < OptionValues.Num(); i++)
525   Перебор — for (const FNiagaraVariable& Variable : OutputVars)
527     Вызывает AddOptionPin(Variable, OptionValues[i])
531 Вызывает GetNiagaraGraph()->AddParameter(FNiagaraVariable(GetInputType(), InputParameterName), true)
533 Если (IsSetByPin())
535   Объявляет — FNiagaraTypeDefinition Type = GetInputType().ToStaticDef();
536   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Schema->TypeDefinitionToPinType(Type), TEXT("Selector"));
537   Если (SelectorGuid.IsValid() == false)
538     Записывает в SelectorGuid значение FGuid::NewGuid()
539   Записывает в NewPin->PersistentGuid значение SelectorGuid
542 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
544   Объявляет — const FNiagaraVariable& Var = OutputVars[Index];
545   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Var.GetType()), Var.GetName());
546   Записывает в NewPin->PersistentGuid значение OutputVarGuids[Index]
549 Вызывает CreateAddPin(EGPD_Output)
552 Вызывает GetNiagaraGraph()->GetParameterReferenceMap()
```

<a id="sym-385862"></a>

## UNiagaraNodeStaticSwitch::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 555 · function

```
bool UNiagaraNodeStaticSwitch::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 555–559

```
558 Возвращает InType.GetScriptStruct() != nullptr && !InType.IsInternalType()
```

<a id="sym-385863"></a>

## UNiagaraNodeStaticSwitch::GetVarIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 561 · function

```
bool UNiagaraNodeStaticSwitch::GetVarIndex(FTranslator * Translator,int32 InputPinCount,int32 & VarIndexOut) const
```

Возвращает результат GetVarIndex с аргументами Translator, InputPinCount, SwitchValue, VarIndexOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает GetVarIndex(Translator, InputPinCount, SwitchValue, VarIndexOut)
```

<a id="sym-385864"></a>

## UNiagaraNodeStaticSwitch::GetSelectorPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 566 · function

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetSelectorPin() const
```

AST · строки 566–580

```
568 Если (IsSetByPin() == false)
569   Возвращает nullptr
571 Цикл — for (int32 i = 0; i < Pins.Num(); i++)
573   Если (Pins[i]->PersistentGuid == SelectorGuid)
575     Возвращает Pins[i]
579 Возвращает nullptr
```

<a id="sym-385865"></a>

## UNiagaraNodeStaticSwitch::UpdateCompilerConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 583 · function

```
void UNiagaraNodeStaticSwitch::UpdateCompilerConstantValue(FTranslator * Translator)
```

AST · строки 583–652

```
585 Если (IsSetByPin() && Translator)
587   Вызывает ClearSwitchValue()
589   Объявляет — const UEdGraphPin* SelectorPin = nullptr;
590   Цикл — for (int32 i = 0; i < Pins.Num(); i++)
592     Если (Pins[i]->PersistentGuid == SelectorGuid)
594       Записывает в SelectorPin значение Pins[i]
595       Выходит из ближайшего цикла или switch — break;
599   Если (SelectorPin)
602     Если (SelectorPin->LinkedTo.Num() == 0)
604       Вызывает Translator->FillVariableWithDefaultValue(SwitchValue, SelectorPin)
605       Записывает в IsValueSet значение true
607     Иначе
609       Вызывает Translator->SetConstantByStaticVariable(SwitchValue, SelectorPin)
610       Записывает в IsValueSet значение true
613     Если (UNiagaraScript::LogCompileStaticVars != 0)
615       Вызывает UE_LOGF(LogNiagaraEditor, Log, "Static Switch Value: %d  Name: \"%ls\"", SwitchValue, *GetPathName())
617     Завершает вызов без значения
623 Если (!IsSetByCompiler() || IsDebugSwitch() || !Translator)
625   Завершает вызов без значения
627 Вызывает ClearSwitchValue()
629 Объявляет — const FNiagaraVariable* Found = FNiagaraConstants::FindStaticSwitchConstant(SwitchTypeData.SwitchConstant);
630 Объявляет — FNiagaraVariable Constant = Found ? *Found : FNiagaraVariable();
631 Если (Found && Translator->GetLiteralConstantVariable(Constant))
633   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
635     Записывает в SwitchValue значение Constant.GetValue<bool>()
636     Записывает в IsValueSet значение true
638   Иначе
638     Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer || SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum)
640       Записывает в SwitchValue значение Constant.GetValue<int32>()
641       Записывает в IsValueSet значение true
643     Иначе
645       Вызывает Translator->Error(LOCTEXT("InvalidSwitchType", "Invalid static switch type."), this, nullptr)
648 Иначе
650   Вызывает Translator->Error(FText::Format(LOCTEXT("InvalidConstantValue", "Unable to determine constant value '{0}' for static switch."), FText::FromName(SwitchTypeData.SwitchConstant)), this, nullptr)
```

<a id="sym-385866"></a>

## UNiagaraNodeStaticSwitch::GetVarIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 654 · function

```
bool UNiagaraNodeStaticSwitch::GetVarIndex(FTranslator * Translator,int32 InputPinCount,int32 Value,int32 & VarIndexOut) const
```

AST · строки 654–729

```
656 Объявляет — bool Success = false;
657 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Bool)
659   Записывает в VarIndexOut значение Value ? 0 : InputPinCount / 2
660   Записывает в Success значение true
662 Иначе
662   Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer)
664     Объявляет — int32 MaxValue = NumOptionsPerVariable - 1;
665     Если (MaxValue >= 0)
667       Если (Translator && (Value > MaxValue || Value < 0))
669         Вызывает Translator->Warning(FText::Format(LOCTEXT("InvalidStaticSwitchIntValue", "The supplied int value {0} is outside the bounds for the static switch."), FText::FromString(FString::FromInt(Value))), this, nullptr)
671       Записывает в VarIndexOut значение FMath::Clamp(Value, 0, MaxValue) * (InputPinCount / (MaxValue + 1))
672       Записывает в Success значение true
674     Иначе
674       Если (Translator)
676         Вызывает Translator->Error(FText::Format(LOCTEXT("InvalidSwitchMaxIntValue", "Invalid max int value {0} for static switch."), FText::FromString(FString::FromInt(Value))), this, nullptr)
679   Иначе
679     Если ((SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.Enum))
681       Объявляет — TArray<int32> OptionValues = GetOptionValues();
683       Объявляет — int32 MaxValue = OptionValues.Num();
684       Если (MaxValue > 0)
687         Объявляет — FPinCollectorArray LocalOutputPins;
688         Вызывает GetOutputPins(LocalOutputPins)
690         Вызывает LocalOutputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin == true; })
696         Объявляет — int32 OutputPinCount = LocalOutputPins.Num() - 1;
698         Если (OptionValues.Num() != NumOptionsPerVariable)
700           Если (Translator)
702             Вызывает Translator->Error(FText::Format(LOCTEXT("NumEnumEntriesDifferent", "Number of valid enum entries: {0}. Expected. {1}. Please refresh the node."), FText::FromString(FString::FromInt(OptionValues.Num())), FText::FromString(FString::FromInt(NumOptionsPerVariable))), this, nullptr)
706         Если (OutputPinCount > 0 && OutputPinCount * OptionValues.Num() != InputPinCount)
708           Если (Translator)
710             Вызывает Translator->Error(FText::Format(LOCTEXT("NumPinsNumEnumEntriesDifferent", "The number of pins on the static switch does not match the number of values defined in the enum."), FText::FromString(FString::FromInt(SwitchValue))), this, nullptr)
713         Если (Value <= MaxValue && Value >= 0)
715           Записывает в VarIndexOut значение Value * (InputPinCount / MaxValue)
716           Записывает в Success значение true
718         Иначе
718           Если (Translator)
720             Вызывает Translator->Error(FText::Format(LOCTEXT("InvalidSwitchEnumIndex", "Invalid static switch value \"{0}\" for enum value index."), FText::FromString(FString::FromInt(SwitchValue))), this, nullptr)
724     Иначе
724       Если (Translator)
726         Вызывает Translator->Error(LOCTEXT("InvalidSwitchType", "Invalid static switch type."), this, nullptr)
728 Возвращает Success
```

<a id="sym-385867"></a>

## UNiagaraNodeStaticSwitch::GetVarIndex::__anon8b04d05c0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 691 · function

```
UNiagaraNodeStaticSwitch::GetVarIndex::__anon8b04d05c0302(UEdGraphPin* Pin)
```

Лямбда AST · строки 691–693

```
690 Захват лямбды — []
692 Возвращает Pin->bOrphanedPin == true
```

<a id="sym-385868"></a>

## UNiagaraNodeStaticSwitch::GetStaticSwitchScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 731 · function

```
UNiagaraScriptVariable * UNiagaraNodeStaticSwitch::GetStaticSwitchScriptVariable() const
```

AST · строки 731–740

```
733 Если (GetNiagaraGraph()->IsCompilationCopy() || IsSetByPin())
735   Возвращает nullptr
738 Объявляет — FNiagaraVariable Variable(GetInputType(), InputParameterName);
739 Возвращает GetNiagaraGraph()->GetScriptVariable(Variable)
```

<a id="sym-385869"></a>

## UNiagaraNodeStaticSwitch::CheckForOutdatedEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 742 · function

```
void UNiagaraNodeStaticSwitch::CheckForOutdatedEnum(FTranslator * Translator) const
```

AST · строки 742–806

```
745 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum)
747   Объявляет — TArray<UEdGraphPin*> InputPins;
748   Вызывает GetInputPins(InputPins)
750   Вызывает InputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin == true; })
756   Объявляет — TArray<int32> OptionValues = GetOptionValues();
759   Объявляет — TArray<FName> NewPinNames;
760   Цикл — for(int32 OptionIndex = 0; OptionIndex < OptionValues.Num(); OptionIndex++)
762     Перебор — for(const FNiagaraVariable& Variable : OutputVars)
764       Объявляет — FName UpdatedPinName = GetOptionPinName(Variable, OptionValues[OptionIndex]);
765       Вызывает NewPinNames.Add(UpdatedPinName)
770   Объявляет — int NumChoices = IsSetByPin() ? InputPins.Num() - 1 : InputPins.Num();
771   Если (NumChoices != NumOptionsPerVariable * OutputVars.Num())
773     Вызывает Translator->Message(FNiagaraCompileEventSeverity::Error, LOCTEXT("InternalCalculationPinCountError", "An internal calculation error has occured. Please refresh the node."), this, nullptr)
777   Если (NewPinNames.Num() != NumChoices)
779     Если (NewPinNames.Num() == 0)
781       Вызывает Translator->Message(FNiagaraCompileEventSeverity::Display, LOCTEXT("EmptyEnumEntries", "A static switch either has no enum assigned or the enum has no entries. A node refresh is advised."), this, nullptr, FString())
783     Иначе
785       Вызывает Translator->Message(FNiagaraCompileEventSeverity::Log, LOCTEXT("PinCountMismatch", "Static switch pins reflect outdated enum entries. While the static switch is fully functional, a node refresh is advised."), this, nullptr, FString())
788   Иначе
790     Объявляет — bool bAnyPinNameChangeDetected = false;
791     Цикл — for(int32 Index = 0; Index < NewPinNames.Num(); Index++)
793       Если (!NewPinNames[Index].ToString().Equals(InputPins[Index]->PinName.ToString()))
795         Записывает в bAnyPinNameChangeDetected значение true
796         Выходит из ближайшего цикла или switch — break;
800     Если (bAnyPinNameChangeDetected)
802       Вызывает Translator->Message(FNiagaraCompileEventSeverity::Log, LOCTEXT("EnumPinNameChangeDetected", "Static switch pins reflect outdated enum entries. While the static switch is fully functional, a node refresh is advised."), this, nullptr, FString())
```

<a id="sym-385870"></a>

## UNiagaraNodeStaticSwitch::CheckForOutdatedEnum::__anon8b04d05c0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 751 · function

```
UNiagaraNodeStaticSwitch::CheckForOutdatedEnum::__anon8b04d05c0402(UEdGraphPin* Pin)
```

Лямбда AST · строки 751–753

```
750 Захват лямбды — []
752 Возвращает Pin->bOrphanedPin == true
```

<a id="sym-385871"></a>

## UNiagaraNodeStaticSwitch::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 808 · function

```
void UNiagaraNodeStaticSwitch::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 808–844

```
810 Объявляет — FPinCollectorArray InputPins;
811 Вызывает GetInputPins(InputPins)
812 Объявляет — int32 SelectorValue = SwitchValue;
814 Если (IsSetByPin())
816   Объявляет — UEdGraphPin* SelectorPin = GetSelectorPin();
817   Если (SelectorPin)
819     Вызывает Translator->CompileInputPin(SelectorPin)
822 Объявляет — FPinCollectorArray OutputPins;
823 Вызывает GetCompilationOutputPins(OutputPins)
826 Вызывает check(Outputs.Num() == 0)
827 Вызывает Outputs.Init(INDEX_NONE, OutputPins.Num())
829 Цикл — for (int i = 0; i < OutputPins.Num(); i++)
831   Объявляет — UEdGraphPin* OutPin = OutputPins[i];
832   Объявляет — int32 VarIdx;
833   Объявляет — int NumChoices = IsSetByPin() ? InputPins.Num() - 1 : InputPins.Num();
834   Если (GetVarIndex(nullptr, NumChoices, SelectorValue, VarIdx))
836     Объявляет — UEdGraphPin* InputPin = InputPins[VarIdx + i];
837     Если (InputPin)
839       Объявляет — int32 CompiledInput = Translator->CompileInputPin(InputPin);
840       Записывает в Outputs[i] значение CompiledInput
```

<a id="sym-385872"></a>

## UNiagaraNodeStaticSwitch::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 846 · function

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeStaticSwitch::GetNumericOutputTypeSelectionMode() const
```

AST · строки 846–849

```
848 Возвращает ENiagaraNumericOutputTypeSelectionMode::Largest
```

<a id="sym-385873"></a>

## UNiagaraNodeStaticSwitch::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 851 · function

```
void UNiagaraNodeStaticSwitch::ResolveNumerics(const UEdGraphSchema_Niagara * Schema,bool bSetInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

AST с фрагментами · строки 851–891

```
853 Объявляет — FPinCollectorArray MainInputPins;
854 Вызывает GetInputPins(MainInputPins)
855 Объявляет — FPinCollectorArray MainOutputPins;
856 Вызывает GetOutputPins(MainOutputPins)
858 Объявляет — TArray<int32> OptionValues = GetOptionValues();
859 Объявляет — int32 VarIdx = 0;
860 Цикл — for (int i = 0; i < MainOutputPins.Num(); i++)
862   Объявляет — UEdGraphPin* OutPin = MainOutputPins[i];
863   Если (IsAddPin(OutPin))
865     Переходит к следующей итерации — continue;
869   Объявляет — TArray<UEdGraphPin*> InputPins;
870   Объявляет — TArray<UEdGraphPin*> OutputPins;
872   Цикл — for (int32 j = 0; j < OptionValues.Num(); j++)
874     Объявляет — const int TargetIdx = OutputVars.Num() * j + VarIdx;
875     Если (MainInputPins.IsValidIndex(TargetIdx))
877       Объявляет — UEdGraphPin* InputPin = MainInputPins[TargetIdx];
878       Вызывает InputPins.Add(InputPin)
880     Иначе
882       Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Invalid index on UNiagaraNodeStaticSwitch::ResolveNumerics %ls, OptionIdx: %d VarIdx: %d MaxIndex: %d", *GetPathName(), j, VarIdx, MainInputPins.Num())
886   Вызывает OutputPins.Add(OutPin)
888   Вызывает NumericResolutionByPins(Schema, InputPins, OutputPins, bSetInline, PinCache)
889   Операция — VarIdx++
```

<a id="sym-385874"></a>

## UNiagaraNodeStaticSwitch::SubstituteCompiledPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 892 · function

```
bool UNiagaraNodeStaticSwitch::SubstituteCompiledPin(FTranslator * Translator,UEdGraphPin ** LocallyOwnedPin)
```

AST · строки 892–938

```
895 Объявляет — ENiagaraScriptUsage TargetUsage = Translator->GetTargetUsage();
896 Объявляет — bool IsDryRun = TargetUsage == ENiagaraScriptUsage::Module || TargetUsage == ENiagaraScriptUsage::Function;
897 Если (IsDryRun)
899   Записывает в SwitchValue значение 0
901 Иначе
903   Вызывает UpdateCompilerConstantValue(Translator)
905 Если (!IsValueSet && !IsDryRun)
907   Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("MissingSwitchValue", "The input parameter \"{0}\" is not set to a constant value for the static switch node."), FText::FromString(InputParameterName.ToString()));
908   Вызывает Translator->Error(ErrorMessage, this, nullptr)
909   Возвращает false
912 Объявляет — FPinCollectorArray InputPins;
913 Вызывает GetInputPins(InputPins)
914 Объявляет — FPinCollectorArray OutputPins;
915 Вызывает GetOutputPins(OutputPins)
917 Цикл — for (int i = 0; i < OutputPins.Num(); i++)
919   Объявляет — UEdGraphPin* OutPin = OutputPins[i];
920   Объявляет — int32 VarIdx;
921   Объявляет — int NumChoices = IsSetByPin() ? InputPins.Num() - 1 : InputPins.Num();
922   Если (OutPin == *LocallyOwnedPin && GetVarIndex(Translator, NumChoices, IsDryRun ? 0 : SwitchValue, VarIdx))
924     Объявляет — UEdGraphPin* InputPin = InputPins[VarIdx + i];
925     Если (InputPin->LinkedTo.Num() == 1)
927       Записывает в *LocallyOwnedPin значение GetTracedOutputPin(InputPin->LinkedTo[0], true)
928       Возвращает true
930     Иначе
932       Записывает в *LocallyOwnedPin значение InputPin
934     Возвращает true
937 Возвращает false
```

<a id="sym-385875"></a>

## UNiagaraNodeStaticSwitch::AddIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 940 · function

```
void UNiagaraNodeStaticSwitch::AddIntegerInputPin()
```

AST · строки 940–962

```
942 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddIntegerPinTransaction", "Added integer input pin to static switch"));
944 Вызывает this->Modify()
946 Операция — NumOptionsPerVariable++
948 Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
951   Если (ScriptVariable->Metadata.WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle)
953     Вызывает ScriptVariable->PreEditChange(nullptr)
954     Объявляет — FNiagaraWidgetNamedIntegerInputValue& NewEntry = ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.AddDefaulted_GetRef();
955     Записывает в NewEntry.DisplayName значение FText::FromString(FString::FromInt(ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num() - 1))
956     Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
957     Вызывает ScriptVariable->PostEditChangeProperty(PropertyChangedEvent)
961 Вызывает ReallocatePins()
```

<a id="sym-385876"></a>

## UNiagaraNodeStaticSwitch::RemoveIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 964 · function

```
void UNiagaraNodeStaticSwitch::RemoveIntegerInputPin()
```

AST · строки 964–985

```
966 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveIntegerPinTransaction", "Removed integer input pin from static switch"));
968 Вызывает this->Modify()
970 Записывает в NumOptionsPerVariable значение FMath::Max(2, --NumOptionsPerVariable)
972 Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
975   Если (ScriptVariable->Metadata.WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle)
977     Вызывает ScriptVariable->PreEditChange(nullptr)
978     Вызывает ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.RemoveAt(ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num() - 1)
979     Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
980     Вызывает ScriptVariable->PostEditChangeProperty(PropertyChangedEvent)
984 Вызывает ReallocatePins()
```

<a id="sym-385877"></a>

## UNiagaraNodeStaticSwitch::GetIntegerAddButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 987 · function

```
FText UNiagaraNodeStaticSwitch::GetIntegerAddButtonTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "IntegerAddButtonTooltip", "Add a new input pin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–990

```
989 Возвращает LOCTEXT("IntegerAddButtonTooltip", "Add a new input pin")
```

<a id="sym-385878"></a>

## UNiagaraNodeStaticSwitch::GetIntegerRemoveButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 992 · function

```
FText UNiagaraNodeStaticSwitch::GetIntegerRemoveButtonTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "IntegerRemoveButtonTooltip", "Remove the input pin with the highest index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает LOCTEXT("IntegerRemoveButtonTooltip", "Remove the input pin with the highest index")
```

<a id="sym-385879"></a>

## UNiagaraNodeStaticSwitch::ShowAddIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 997 · function

```
EVisibility UNiagaraNodeStaticSwitch::ShowAddIntegerButton() const
```

AST · строки 997–1000

```
999 Возвращает SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Integer ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-385880"></a>

## UNiagaraNodeStaticSwitch::ShowRemoveIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1002 · function

```
EVisibility UNiagaraNodeStaticSwitch::ShowRemoveIntegerButton() const
```

AST · строки 1002–1021

```
1004 Если (SwitchTypeData.SwitchType != ENiagaraStaticSwitchType::Integer)
1006   Возвращает EVisibility::Collapsed
1009 Если (UNiagaraScriptVariable* ScriptVariable = GetStaticSwitchScriptVariable())
1011   Если (ScriptVariable->Metadata.WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle)
1013     Если (ScriptVariable->Metadata.WidgetCustomization.EnumStyleDropdownValues.Num() > 2)
1015       Возвращает EVisibility::Visible
1020 Возвращает NumOptionsPerVariable > 2 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-385881"></a>

## UNiagaraNodeStaticSwitch::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1023 · function

```
void UNiagaraNodeStaticSwitch::PostLoad()
```

AST с фрагментами · строки 1023–1049

```
1025 Вызывает Super::PostLoad()
1028 Если (GetInputType().IsValid() && InputParameterName.IsValid())
1030   Если (UNiagaraGraph* NiagaraGraph = GetNiagaraGraph())
1032     Объявляет — const FNiagaraVariable Variable(GetInputType(), InputParameterName);
1033     Объявляет — TOptional<bool> IsStaticSwitch = NiagaraGraph->IsStaticSwitch(Variable);
1035     Если (IsStaticSwitch.IsSet() && *IsStaticSwitch == false)
1037       Вызывает UE_LOGF(LogNiagaraEditor, Log, "Static switch constant \"%ls\" in \"%ls\" didn't have static switch meta-data conversion set properly. Fixing now.", *InputParameterName.ToString(), *GetPathName())
1038       Вызывает NiagaraGraph->SetIsStaticSwitch(Variable, true)
1039       Вызывает MarkNodeRequiresSynchronization(TEXT("Static switch metadata updated"), true)
1044 Если (SwitchTypeData.bAutoRefreshEnabled == true || NiagaraStaticSwitchCVars::bEnabledAutoRefreshOldStaticSwitches)
1047   Вызывает AttemptUpdatePins()
```

<a id="sym-385882"></a>

## UNiagaraNodeStaticSwitch::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1051 · function

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace) const
```

Возвращает результат GetTracedOutputPin с аргументами LocallyOwnedOutputPin, true, bFilterForCompilation, OutNodesVisitedDuringTrace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1051–1054

```
1053 Возвращает GetTracedOutputPin(LocallyOwnedOutputPin, true, bFilterForCompilation, OutNodesVisitedDuringTrace)
```

<a id="sym-385883"></a>

## UNiagaraNodeStaticSwitch::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1056 · function

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bRecursive,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace) const
```

AST · строки 1056–1094

```
1058 Если (!bFilterForCompilation)
1060   Возвращает LocallyOwnedOutputPin
1063 Объявляет — FPinCollectorArray InputPins;
1064 Вызывает GetInputPins(InputPins)
1066 Объявляет — FPinCollectorArray OutputPins;
1067 Вызывает GetOutputPins(OutputPins)
1069 Если (OutNodesVisitedDuringTrace != nullptr && IsSetByPin())
1071   Вызывает OutNodesVisitedDuringTrace->Add(this)
1074 Цикл — for (int i = 0; i < OutputPins.Num(); i++)
1076   Объявляет — UEdGraphPin* OutPin = OutputPins[i];
1077   Если (IsAddPin(OutPin))
1079     Переходит к следующей итерации — continue;
1081   Объявляет — int32 VarIdx;
1082   Объявляет — int NumChoices = IsSetByPin() ? InputPins.Num() - 1 : InputPins.Num();
1083   Если (OutPin == LocallyOwnedOutputPin && GetVarIndex(nullptr, NumChoices, SwitchValue, VarIdx))
1085     Объявляет — UEdGraphPin* InputPin = InputPins[VarIdx + i];
1086     Если (InputPin->LinkedTo.Num() == 1)
1088       Возвращает bRecursive ? UNiagaraNode::TraceOutputPin(InputPin->LinkedTo[0], bFilterForCompilation, OutNodesVisitedDuringTrace) : InputPin->LinkedTo[0]
1093 Возвращает LocallyOwnedOutputPin
```

<a id="sym-385884"></a>

## UNiagaraNodeStaticSwitch::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1096 · function

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

AST · строки 1096–1103

```
1098 Если (IsValueSet)
1100   Возвращает GetTracedOutputPin(const_cast<UEdGraphPin*>(LocallyOwnedOutputPin), true)
1102 Возвращает Super::GetPassThroughPin(LocallyOwnedOutputPin, InUsage)
```

<a id="sym-385885"></a>

## UNiagaraNodeStaticSwitch::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1105 · function

```
void UNiagaraNodeStaticSwitch::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 1105–1171

```
1107 Объявляет — FPinCollectorArray InputPins;
1108 Вызывает GetInputPins(InputPins)
1109 Объявляет — int32 SelectorValue = SwitchValue;
1111 Если (!bFilterForCompilation)
1113   Вызывает UNiagaraNode::BuildParameterMapHistory(OutHistory, bRecursive, bFilterForCompilation)
1115 Иначе
1117   Если (IsSetByPin())
1119     Объявляет — UEdGraphPin* SelectorPin = GetSelectorPin();
1120     Вызывает OutHistory.VisitInputPin(SelectorPin, bFilterForCompilation)
1122     Вызывает OutHistory.SetConstantByStaticVariable(SelectorValue, SelectorPin)
1124     Если (UNiagaraScript::LogCompileStaticVars != 0)
1126       Вызывает UE_LOGF(LogNiagaraEditor, Log, "Static Switch Value: %d  Name: \"%ls\"  SwitchInputParameterName:\"%ls\"", SelectorValue, *GetPathName(), *InputParameterName.ToString())
1131 Объявляет — FPinCollectorArray OutputPins;
1132 Вызывает GetOutputPins(OutputPins)
1134 Цикл — for (int i = 0; i < OutputPins.Num(); i++)
1136   Объявляет — UEdGraphPin* OutPin = OutputPins[i];
1137   Если (IsAddPin(OutPin))
1139     Переходит к следующей итерации — continue;
1141   Объявляет — int32 VarIdx;
1142   Объявляет — int NumChoices = IsSetByPin() ? InputPins.Num() - 1 : InputPins.Num();
1143   Если (bFilterForCompilation && GetVarIndex(nullptr, NumChoices, SelectorValue, VarIdx))
1145     Объявляет — UEdGraphPin* InputPin = InputPins[VarIdx + i];
1146     Вызывает RegisterPassthroughPin(OutHistory, InputPin, OutPin, bFilterForCompilation, true)
1152   Иначе
1152     Если (!bFilterForCompilation && InputPins.Num() > 0)
1154       Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
1156       Объявляет — FNiagaraTypeDefinition OutDef = Schema->PinToTypeDefinition(OutPin);
1157       Если (OutDef != FNiagaraTypeDefinition::GetParameterMapDef())
1158         Переходит к следующей итерации — continue;
1160       Перебор — for (UEdGraphPin* InputPin : InputPins)
1162         Объявляет — FNiagaraTypeDefinition InDef = Schema->PinToTypeDefinition(InputPin);
1163         Если (InDef == FNiagaraTypeDefinition::GetParameterMapDef())
1165           Вызывает RegisterPassthroughPin(OutHistory, InputPin, OutPin, bFilterForCompilation, false)
1166           Завершает вызов без значения
```

<a id="sym-385886"></a>

## UNiagaraNodeStaticSwitch::AddWidgetsToOutputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1173 · function

```
void UNiagaraNodeStaticSwitch::AddWidgetsToOutputBox(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 1173–1218

```
1175 Операция — OutputBox->AddSlot() [ SNew(SSpacer) ]
1180 Объявляет — TAttribute<EVisibility> AddVisibilityAttribute;
1181 Объявляет — TAttribute<EVisibility> RemoveVisibilityAttribute;
1182 Вызывает AddVisibilityAttribute.BindUObject(this, &UNiagaraNodeStaticSwitch::ShowAddIntegerButton)
1183 Вызывает RemoveVisibilityAttribute.BindUObject(this, &UNiagaraNodeStaticSwitch::ShowRemoveIntegerButton)
1185 Операция — OutputBox->AddSlot() .Padding(4.f, 5.f) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .Visibility(RemoveVisibilityAttribute) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(GetIntegerRemoveButtonTooltipText()) .OnPressed(FSimpleDelegate::CreateUObject(this, &UNiagaraNodeStaticSwitch::RemoveIntegerInputPin)) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f, 0.9f)) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.RemovePin")) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .Visibility(AddVisibilityAttribute) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(GetIntegerAddButtonTooltipText()) .OnPressed(FSimpleDelegate::CreateUObject(this, &UNiagaraNodeStaticSwitch::AddIntegerInputPin)) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f, 0.9f)) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.AddPin")) ] ] ]
```

<a id="sym-385887"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1220 · function

```
void UNiagaraNodeStaticSwitch::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 1220–1269

```
1222 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
1224 Если (SwitchTypeData.SwitchType == ENiagaraStaticSwitchType::Enum && SwitchTypeData.Enum)
1226   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Node");
1228   Вызывает Section.AddMenuEntry( "BrowseToEnum", FText::Format(LOCTEXT("BrowseToEnumLabel", "Browse to {0}"), FText::FromString(SwitchTypeData.Enum->GetName())), LOCTEXT("BrowseToEnumTooltip", "Browses to the enum in the content browser."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction(FExecuteAction::CreateLambda([this]() { FContentBrowserModule& Module = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); Module.Get().SyncBrowserToAssets({ FAssetData(SwitchTypeData.Enum) }); }) , FCanExecuteAction::CreateLambda([this]() { return Cast<UUserDefinedEnum>(SwitchTypeData.Enum) != nullptr; })))
1243   Вызывает Section.AddMenuEntry( "OpenEnum", FText::Format(LOCTEXT("OpenEnumLabel", "Open {0}"), FText::FromString(SwitchTypeData.Enum->GetName())), LOCTEXT("OpenEnumTooltip", "Opens up the enum asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SwitchTypeData.Enum); }), FCanExecuteAction::CreateLambda([this]() { return Cast<UUserDefinedEnum>(SwitchTypeData.Enum) != nullptr; })))
1256   Вызывает Section.AddMenuEntry( "AddEnumAsNiagaraType", FText::Format(LOCTEXT("AddEnumToTypesLabel", "Add enum {0} to user added enums"), FText::FromString(SwitchTypeData.Enum->GetName())), LOCTEXT("AddEnumToTypesTooltip", "Adds the enum to the list of user added enums so it can be used as a parameter."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateLambda([this]() { GetMutableDefault<UNiagaraSettings>()->AddEnumParameterType(SwitchTypeData.Enum); }), FCanExecuteAction::CreateLambda([this]() { return !GetDefault<UNiagaraSettings>()->AdditionalParameterEnums.Contains(SwitchTypeData.Enum); })))
```

<a id="sym-385888"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1234 · function

```
UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0502()
```

Лямбда AST · строки 1234–1237

```
1233 Захват лямбды — [this]
1235 Объявляет — FContentBrowserModule& Module = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1236 Вызывает Module.Get().SyncBrowserToAssets({ FAssetData(SwitchTypeData.Enum) })
```

<a id="sym-385889"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1238 · function

```
UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0602()
```

Лямбда AST · строки 1238–1240

```
1237 Захват лямбды — [this]
1239 Возвращает Cast<UUserDefinedEnum>(SwitchTypeData.Enum) != nullptr
```

<a id="sym-385890"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1249 · function

```
UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0702()
```

Лямбда AST · строки 1249–1251

```
1248 Захват лямбды — [this]
1250 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SwitchTypeData.Enum)
```

<a id="sym-385891"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1252 · function

```
UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0802()
```

Лямбда AST · строки 1252–1254

```
1251 Захват лямбды — [this]
1253 Возвращает Cast<UUserDefinedEnum>(SwitchTypeData.Enum) != nullptr
```

<a id="sym-385892"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1262 · function

```
UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0902()
```

Лямбда AST · строки 1262–1264

```
1261 Захват лямбды — [this]
1263 Вызывает GetMutableDefault<UNiagaraSettings>()->AddEnumParameterType(SwitchTypeData.Enum)
```

<a id="sym-385893"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1265 · function

```
UNiagaraNodeStaticSwitch::GetNodeContextMenuActions::__anon8b04d05c0a02()
```

Лямбда AST · строки 1265–1267

```
1264 Захват лямбды — [this]
1266 Возвращает !GetDefault<UNiagaraSettings>()->AdditionalParameterEnums.Contains(SwitchTypeData.Enum)
```

<a id="sym-385894"></a>

## UNiagaraNodeStaticSwitch::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1271 · function

```
FText UNiagaraNodeStaticSwitch::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NiagaraStaticSwitchNodeTooltip", "This is a compile-time switch that selects one branch to compile based on an input parameter.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1274

```
1273 Возвращает LOCTEXT("NiagaraStaticSwitchNodeTooltip", "This is a compile-time switch that selects one branch to compile based on an input parameter.")
```

<a id="sym-385895"></a>

## UNiagaraNodeStaticSwitch::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1276 · function

```
FText UNiagaraNodeStaticSwitch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 1276–1281

```
1278 Если (IsSetByPin())
1279   Возвращает LOCTEXT("NiagaraStaticSwitchNodePinName", "Static Switch")
1280 Возвращает FText::FormatOrdered(LOCTEXT("StaticSwitchTitle", "Static Switch ({0})"), FText::FromName(IsSetByCompiler() ? SwitchTypeData.SwitchConstant : InputParameterName))
```

<a id="sym-385896"></a>

## UNiagaraNodeStaticSwitch::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.cpp, строка 1283 · function

```
FLinearColor UNiagaraNodeStaticSwitch::GetNodeTitleColor() const
```

AST · строки 1283–1287

```
1285 Объявляет — const UEdGraphSchema_Niagara* Schema = CastChecked<UEdGraphSchema_Niagara>(GetSchema());
1286 Возвращает Schema->NodeTitleColor_Constant
```

<a id="sym-385897"></a>

## FStaticSwitchTypeData::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 22 · prototype

```
FStaticSwitchTypeData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-385898"></a>

## FStaticSwitchTypeData::FStaticSwitchTypeData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 43 · function

```
FStaticSwitchTypeData::FStaticSwitchTypeData()
```

AST · строки 43–44

```
43 Инициализирует — : SwitchType(ENiagaraStaticSwitchType::Bool), Enum(nullptr)
44 Пустое тело функции.
```

<a id="sym-385899"></a>

## UNiagaraNodeStaticSwitch::GetInputType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 60 · prototype

```
FNiagaraTypeDefinition UNiagaraNodeStaticSwitch::GetInputType() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385831)

<a id="sym-385900"></a>

## UNiagaraNodeStaticSwitch::ChangeSwitchParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 62 · prototype

```
void UNiagaraNodeStaticSwitch::ChangeSwitchParameterName(const FName & NewName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385852)

<a id="sym-385901"></a>

## UNiagaraNodeStaticSwitch::OnSwitchParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 63 · prototype

```
void UNiagaraNodeStaticSwitch::OnSwitchParameterTypeChanged(const FNiagaraTypeDefinition & OldType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385853)

<a id="sym-385902"></a>

## UNiagaraNodeStaticSwitch::SetSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 65 · prototype

```
void UNiagaraNodeStaticSwitch::SetSwitchValue(int Value)
```

[Разбор связанной реализации](symbols-0386.md#sym-385854)

<a id="sym-385903"></a>

## UNiagaraNodeStaticSwitch::SetSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 66 · prototype

```
void UNiagaraNodeStaticSwitch::SetSwitchValue(const FCompileConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0386.md#sym-385855)

<a id="sym-385904"></a>

## UNiagaraNodeStaticSwitch::GetSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 67 · function

```
TOptional<int> UNiagaraNodeStaticSwitch::GetSwitchValue() const
```

AST · строки 67–67

```
67 Возвращает IsValueSet ? TOptional<int>(SwitchValue) : TOptional<int>()
```

<a id="sym-385905"></a>

## UNiagaraNodeStaticSwitch::ClearSwitchValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 68 · prototype

```
void UNiagaraNodeStaticSwitch::ClearSwitchValue()
```

[Разбор связанной реализации](symbols-0386.md#sym-385856)

<a id="sym-385906"></a>

## UNiagaraNodeStaticSwitch::IsSetByCompiler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 70 · prototype

```
bool UNiagaraNodeStaticSwitch::IsSetByCompiler() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385857)

Комментарий исходника

```
If true then the value of this static switch is not set by the user but directly by the compiler via one of the engine constants (e.g. Emitter.Determinism).
```

<a id="sym-385907"></a>

## UNiagaraNodeStaticSwitch::IsDebugSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 72 · prototype

```
bool UNiagaraNodeStaticSwitch::IsDebugSwitch() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385859)

<a id="sym-385908"></a>

## UNiagaraNodeStaticSwitch::IsSetByPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 74 · prototype

```
bool UNiagaraNodeStaticSwitch::IsSetByPin() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385858)

<a id="sym-385909"></a>

## UNiagaraNodeStaticSwitch::GetSelectorPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 75 · prototype

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetSelectorPin() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385864)

<a id="sym-385910"></a>

## UNiagaraNodeStaticSwitch::CheckForOutdatedEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 78 · prototype

```
void UNiagaraNodeStaticSwitch::CheckForOutdatedEnum(FTranslator * Translator) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385869)

Комментарий исходника

```
This is a hack used in the translator to check for inconsistencies with old static switches before auto refresh was a thing
```

<a id="sym-385911"></a>

## UNiagaraNodeStaticSwitch::UpdateCompilerConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 80 · prototype

```
void UNiagaraNodeStaticSwitch::UpdateCompilerConstantValue(FTranslator * Translator)
```

[Разбор связанной реализации](symbols-0386.md#sym-385865)

<a id="sym-385912"></a>

## UNiagaraNodeStaticSwitch::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 83 · prototype

```
void UNiagaraNodeStaticSwitch::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385861)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-385913"></a>

## UNiagaraNodeStaticSwitch::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 84 · prototype

```
FText UNiagaraNodeStaticSwitch::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385894)

<a id="sym-385914"></a>

## UNiagaraNodeStaticSwitch::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 85 · prototype

```
FText UNiagaraNodeStaticSwitch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385895)

<a id="sym-385915"></a>

## UNiagaraNodeStaticSwitch::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 86 · prototype

```
FLinearColor UNiagaraNodeStaticSwitch::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385896)

<a id="sym-385916"></a>

## UNiagaraNodeStaticSwitch::IsCompilerRelevant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 87 · function

```
bool UNiagaraNodeStaticSwitch::IsCompilerRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-385917"></a>

## UNiagaraNodeStaticSwitch::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 88 · prototype

```
void UNiagaraNodeStaticSwitch::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385881)

<a id="sym-385918"></a>

## UNiagaraNodeStaticSwitch::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 92 · prototype

```
void UNiagaraNodeStaticSwitch::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385871)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-385919"></a>

## UNiagaraNodeStaticSwitch::SubstituteCompiledPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 93 · prototype

```
bool UNiagaraNodeStaticSwitch::SubstituteCompiledPin(FTranslator * Translator,UEdGraphPin ** LocallyOwnedPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385874)

<a id="sym-385920"></a>

## UNiagaraNodeStaticSwitch::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 94 · prototype

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace=nullptr) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385882)

<a id="sym-385921"></a>

## UNiagaraNodeStaticSwitch::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 95 · prototype

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bRecursive,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace=nullptr) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385883)

<a id="sym-385922"></a>

## UNiagaraNodeStaticSwitch::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 96 · prototype

```
UEdGraphPin * UNiagaraNodeStaticSwitch::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385884)

<a id="sym-385923"></a>

## UNiagaraNodeStaticSwitch::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 97 · prototype

```
bool UNiagaraNodeStaticSwitch::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385862)

<a id="sym-385924"></a>

## UNiagaraNodeStaticSwitch::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 98 · prototype

```
void UNiagaraNodeStaticSwitch::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385885)

<a id="sym-385925"></a>

## UNiagaraNodeStaticSwitch::AddWidgetsToOutputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 99 · prototype

```
void UNiagaraNodeStaticSwitch::AddWidgetsToOutputBox(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0386.md#sym-385886)

<a id="sym-385926"></a>

## UNiagaraNodeStaticSwitch::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 100 · prototype

```
void UNiagaraNodeStaticSwitch::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385887)

<a id="sym-385927"></a>

## UNiagaraNodeStaticSwitch::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 101 · prototype

```
void UNiagaraNodeStaticSwitch::ResolveNumerics(const UEdGraphSchema_Niagara * Schema,bool bSetInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

[Разбор связанной реализации](symbols-0386.md#sym-385873)

<a id="sym-385928"></a>

## UNiagaraNodeStaticSwitch::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 102 · prototype

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeStaticSwitch::GetNumericOutputTypeSelectionMode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385872)

<a id="sym-385929"></a>

## UNiagaraNodeStaticSwitch::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 105 · prototype

```
TArray<int32> UNiagaraNodeStaticSwitch::GetOptionValues() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385840)

<a id="sym-385930"></a>

## UNiagaraNodeStaticSwitch::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 108 · prototype

```
void UNiagaraNodeStaticSwitch::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385839)

<a id="sym-385931"></a>

## UNiagaraNodeStaticSwitch::AreInputCaseLabelsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 113 · function

```
bool UNiagaraNodeStaticSwitch::AreInputCaseLabelsReadOnly() const
```

AST · строки 113–113

```
113 Возвращает SwitchTypeData.SwitchType != ENiagaraStaticSwitchType::Integer || IsSetByPin()
```

<a id="sym-385932"></a>

## UNiagaraNodeStaticSwitch::OnInputCaseLabelSubmitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 114 · prototype

```
void UNiagaraNodeStaticSwitch::OnInputCaseLabelSubmitted(const FText & Text,ETextCommit::Type Arg,int32 InputCase) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385832)

<a id="sym-385933"></a>

## UNiagaraNodeStaticSwitch::VerifyCaseLabelCandidate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 115 · prototype

```
bool UNiagaraNodeStaticSwitch::VerifyCaseLabelCandidate(const FText & InCandidate,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385833)

<a id="sym-385934"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 117 · prototype

```
FText UNiagaraNodeStaticSwitch::GetInputCaseTooltip(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385834)

<a id="sym-385935"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 118 · prototype

```
FText UNiagaraNodeStaticSwitch::GetInputCaseButtonTooltip(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385835)

<a id="sym-385936"></a>

## UNiagaraNodeStaticSwitch::OnInputCaseTooltipSubmitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 119 · prototype

```
void UNiagaraNodeStaticSwitch::OnInputCaseTooltipSubmitted(const FText & Text,ETextCommit::Type Arg,int32 InputCase) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385836)

<a id="sym-385937"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseContextOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 121 · prototype

```
TSharedRef<SWidget> UNiagaraNodeStaticSwitch::GetInputCaseContextOptions(int32 Case)
```

[Разбор связанной реализации](symbols-0386.md#sym-385837)

<a id="sym-385938"></a>

## UNiagaraNodeStaticSwitch::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 123 · prototype

```
FString UNiagaraNodeStaticSwitch::GetInputCaseName(int32 Case) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385838)

<a id="sym-385939"></a>

## UNiagaraNodeStaticSwitch::GetOptionPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 124 · prototype

```
FName UNiagaraNodeStaticSwitch::GetOptionPinName(const FNiagaraVariable & Variable,int32 Value) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385850)

<a id="sym-385940"></a>

## UNiagaraNodeStaticSwitch::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 126 · prototype

```
void UNiagaraNodeStaticSwitch::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385851)

<a id="sym-385941"></a>

## UNiagaraNodeStaticSwitch::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 129 · prototype

```
bool UNiagaraNodeStaticSwitch::CanModifyPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385841)

<a id="sym-385942"></a>

## UNiagaraNodeStaticSwitch::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 130 · prototype

```
bool UNiagaraNodeStaticSwitch::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385842)

<a id="sym-385943"></a>

## UNiagaraNodeStaticSwitch::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 131 · prototype

```
void UNiagaraNodeStaticSwitch::MoveDynamicPin(UEdGraphPin * Pin,int32 MoveAmount)
```

[Разбор связанной реализации](symbols-0386.md#sym-385844)

<a id="sym-385944"></a>

## UNiagaraNodeStaticSwitch::PreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 134 · prototype

```
void UNiagaraNodeStaticSwitch::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385846)

Комментарий исходника

```
INotifyOnEnumChanged interface
```

<a id="sym-385945"></a>

## UNiagaraNodeStaticSwitch::PostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 135 · prototype

```
void UNiagaraNodeStaticSwitch::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385847)

<a id="sym-385946"></a>

## UNiagaraNodeStaticSwitch::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 138 · prototype

```
void UNiagaraNodeStaticSwitch::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0386.md#sym-385848)

Комментарий исходника

```
FNotifyHook interface. Used to propagate changes in structure details views.
```

<a id="sym-385947"></a>

## UNiagaraNodeStaticSwitch::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 139 · prototype

```
void UNiagaraNodeStaticSwitch::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0386.md#sym-385849)

<a id="sym-385948"></a>

## UNiagaraNodeStaticSwitch::GetVarIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 142 · prototype

```
bool UNiagaraNodeStaticSwitch::GetVarIndex(FTranslator * Translator,int32 InputPinCount,int32 & VarIndexOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385863)

Комментарий исходника

```
This finds the first valid input pin index for the current switch value, returns false if no value can be found
```

<a id="sym-385949"></a>

## UNiagaraNodeStaticSwitch::GetVarIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 144 · prototype

```
bool UNiagaraNodeStaticSwitch::GetVarIndex(FTranslator * Translator,int32 InputPinCount,int32 Value,int32 & VarIndexOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385866)

<a id="sym-385950"></a>

## UNiagaraNodeStaticSwitch::GetStaticSwitchScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 147 · prototype

```
UNiagaraScriptVariable * UNiagaraNodeStaticSwitch::GetStaticSwitchScriptVariable() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385868)

Комментарий исходника

```
Retrieve the script variable this switch currently represents. Can be nullptr in certain cases, such as if 'Expose as Pin' is active.
```

<a id="sym-385951"></a>

## UNiagaraNodeStaticSwitch::RemoveUnusedGraphParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 149 · prototype

```
void UNiagaraNodeStaticSwitch::RemoveUnusedGraphParameter(const FNiagaraVariable & OldParameter)
```

[Разбор связанной реализации](symbols-0386.md#sym-385860)

<a id="sym-385952"></a>

## UNiagaraNodeStaticSwitch::AddIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 151 · prototype

```
void UNiagaraNodeStaticSwitch::AddIntegerInputPin()
```

[Разбор связанной реализации](symbols-0386.md#sym-385875)

<a id="sym-385953"></a>

## UNiagaraNodeStaticSwitch::RemoveIntegerInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 152 · prototype

```
void UNiagaraNodeStaticSwitch::RemoveIntegerInputPin()
```

[Разбор связанной реализации](symbols-0386.md#sym-385876)

<a id="sym-385954"></a>

## UNiagaraNodeStaticSwitch::GetIntegerAddButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 153 · prototype

```
FText UNiagaraNodeStaticSwitch::GetIntegerAddButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385877)

<a id="sym-385955"></a>

## UNiagaraNodeStaticSwitch::GetIntegerRemoveButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 154 · prototype

```
FText UNiagaraNodeStaticSwitch::GetIntegerRemoveButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385878)

<a id="sym-385956"></a>

## UNiagaraNodeStaticSwitch::ShowAddIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 155 · prototype

```
EVisibility UNiagaraNodeStaticSwitch::ShowAddIntegerButton() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385879)

<a id="sym-385957"></a>

## UNiagaraNodeStaticSwitch::ShowRemoveIntegerButton

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeStaticSwitch.h, строка 156 · prototype

```
EVisibility UNiagaraNodeStaticSwitch::ShowRemoveIntegerButton() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385880)

<a id="sym-385958"></a>

## UNiagaraNodeUsageSelector::UNiagaraNodeUsageSelector

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 19 · function

```
UNiagaraNodeUsageSelector::UNiagaraNodeUsageSelector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-385959"></a>

## UNiagaraNodeUsageSelector::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 24 · function

```
void UNiagaraNodeUsageSelector::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 24–33

```
29 Если (PropertyChangedEvent.Property != nullptr)
31   Вызывает ReallocatePins()
```

<a id="sym-385960"></a>

## UNiagaraNodeUsageSelector::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 35 · function

```
void UNiagaraNodeUsageSelector::PostLoad()
```

AST · строки 35–61

```
37 Вызывает Super::PostLoad()
40 Если (NumOptionsPerVariable == 0 && OutputVars.Num() > 0)
42   Объявляет — TArray<UEdGraphPin*> InputPins;
43   Вызывает GetInputPins(InputPins)
46   Вызывает InputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin == true || Pin->PersistentGuid.IsValid(); })
51   Объявляет — TArray<int32> OptionValues = GetOptionValues();
52   Объявляет — int32 TargetNumOptionsPerVariable = InputPins.Num() / OutputVars.Num();
54   Если (OptionValues.Num() != TargetNumOptionsPerVariable)
56     Вызывает UE_LOGF(LogNiagaraEditor, Log, "Mismatch in option values and pin count detected. Please refresh script %ls. Setting to current values in the meantime.", *this->GetNiagaraGraph()->GetSource()->GetName())
59   Записывает в NumOptionsPerVariable значение TargetNumOptionsPerVariable
```

<a id="sym-385961"></a>

## UNiagaraNodeUsageSelector::PostLoad::__anon998b8c780102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 47 · function

```
UNiagaraNodeUsageSelector::PostLoad::__anon998b8c780102(UEdGraphPin* Pin)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает Pin->bOrphanedPin == true || Pin->PersistentGuid.IsValid()
```

<a id="sym-385962"></a>

## UNiagaraNodeUsageSelector::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 63 · function

```
bool UNiagaraNodeUsageSelector::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

AST · строки 63–66

```
65 Возвращает Super::AllowNiagaraTypeForAddPin(InType) && InType != FNiagaraTypeDefinition::GetParameterMapDef()
```

<a id="sym-385963"></a>

## UNiagaraNodeUsageSelector::AddOptionPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 68 · function

```
void UNiagaraNodeUsageSelector::AddOptionPin(const FNiagaraVariable & OutputVariable,int32 Value,int32 InsertionSlot)
```

AST · строки 68–73

```
70 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, UEdGraphSchema_Niagara::TypeDefinitionToPinType(OutputVariable.GetType()), GetOptionPinName(OutputVariable, Value), InsertionSlot);
71 Вызывает UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(NewPin)
72 Записывает в NewPin->PinFriendlyName значение GetOptionPinFriendlyName(OutputVariable)
```

<a id="sym-385964"></a>

## UNiagaraNodeUsageSelector::AttemptUpdatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 75 · function

```
void UNiagaraNodeUsageSelector::AttemptUpdatePins()
```

AST · строки 75–81

```
77 Если (AreInputPinsOutdated() && GetNiagaraGraph()->IsCompilationCopy() == false)
79   Вызывает ReallocatePins()
```

<a id="sym-385965"></a>

## UNiagaraNodeUsageSelector::GetOptionValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 83 · function

```
TArray<int32> UNiagaraNodeUsageSelector::GetOptionValues() const
```

AST · строки 83–92

```
85 Объявляет — TArray<int32> OptionValues;
86 Цикл — for(int32 Value = 0; Value < (int32) ENiagaraScriptGroup::Max; Value++)
88   Вызывает OptionValues.Add(Value)
91 Возвращает OptionValues
```

<a id="sym-385966"></a>

## UNiagaraNodeUsageSelector::GetOptionPinFriendlyName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 125 · function

```
FText UNiagaraNodeUsageSelector::GetOptionPinFriendlyName(const FNiagaraVariable & Variable) const
```

AST · строки 125–128

```
127 Возвращает FText::AsCultureInvariant(Variable.GetName().ToString())
```

<a id="sym-385967"></a>

## UNiagaraNodeUsageSelector::VerifyCaseLabelCandidate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 130 · function

```
bool UNiagaraNodeUsageSelector::VerifyCaseLabelCandidate(const FText & InCandidate,FText & OutErrorMessage) const
```

AST · строки 130–139

```
132 Если (InCandidate.IsEmptyOrWhitespace())
134   Записывает в OutErrorMessage значение LOCTEXT("CaseLabelCantBeEmpty", "Case can not be empty")
135   Возвращает false
138 Возвращает true
```

<a id="sym-385968"></a>

## UNiagaraNodeUsageSelector::GetInputCaseButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 141 · function

```
FText UNiagaraNodeUsageSelector::GetInputCaseButtonTooltip(int32 Case) const
```

AST · строки 141–144

```
143 Возвращает FText::FormatOrdered(LOCTEXT("SummonCaseLabelButtonTooltip", "If input is {0}.\nEdit the case label & tooltip."), FText::FromString(FString::FromInt(Case)))
```

<a id="sym-385969"></a>

## UNiagaraNodeUsageSelector::GetInputCaseName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 146 · function

```
FString UNiagaraNodeUsageSelector::GetInputCaseName(int32 Case) const
```

AST · строки 146–155

```
148 Объявляет — UEnum* ENiagaraScriptGroupEnum = StaticEnum<ENiagaraScriptGroup>();
149 Если (!ENiagaraScriptGroupEnum->GetNameStringByIndex(Case).IsEmpty())
151   Возвращает ENiagaraScriptGroupEnum->GetNameStringByValue((int64)Case)
154 Возвращает TEXT("")
```

<a id="sym-385970"></a>

## UNiagaraNodeUsageSelector::GetInputCaseNameAsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 157 · function

```
FText UNiagaraNodeUsageSelector::GetInputCaseNameAsText(int32 Case) const
```

AST · строки 157–160

```
159 Возвращает FText::FromString(GetInputCaseName(Case))
```

<a id="sym-385971"></a>

## UNiagaraNodeUsageSelector::GetOptionPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 162 · function

```
FName UNiagaraNodeUsageSelector::GetOptionPinName(const FNiagaraVariable & Variable,int32 Value) const
```

AST · строки 162–165

```
164 Возвращает FName(Variable.GetName().ToString() + FString::Printf(TEXT(" if %s"), *GetInputCaseName(Value)))
```

<a id="sym-385972"></a>

## UNiagaraNodeUsageSelector::AreInputPinsOutdated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 167 · function

```
bool UNiagaraNodeUsageSelector::AreInputPinsOutdated() const
```

AST · строки 167–221

```
169 Объявляет — TArray<UEdGraphPin*> InputPins;
170 Вызывает GetInputPins(InputPins)
172 Вызывает InputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin == true || Pin->PersistentGuid.IsValid(); })
178 Объявляет — TArray<int32> OptionValues = GetOptionValues();
181 Объявляет — TArray<FName> NewPinNames;
182 Цикл — for(int32 OptionIndex = 0; OptionIndex < OptionValues.Num(); OptionIndex++)
184   Перебор — for(const FNiagaraVariable& Variable : OutputVars)
186     Объявляет — FName UpdatedPinName = GetOptionPinName(Variable, OptionValues[OptionIndex]);
187     Вызывает NewPinNames.Add(UpdatedPinName)
192 Если (InputPins.Num() != NumOptionsPerVariable * OutputVars.Num())
194   Возвращает true
198 Если (NewPinNames.Num() != InputPins.Num())
200   Возвращает true
202 Иначе
204   Объявляет — bool bAnyPinNameChangeDetected = false;
205   Цикл — for(int32 Index = 0; Index < NewPinNames.Num(); Index++)
207     Если (!NewPinNames[Index].ToString().Equals(InputPins[Index]->PinName.ToString()))
209       Записывает в bAnyPinNameChangeDetected значение true
210       Выходит из ближайшего цикла или switch — break;
214   Если (bAnyPinNameChangeDetected)
216     Возвращает true
220 Возвращает false
```

<a id="sym-385973"></a>

## UNiagaraNodeUsageSelector::AreInputPinsOutdated::__anon998b8c780202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 173 · function

```
UNiagaraNodeUsageSelector::AreInputPinsOutdated::__anon998b8c780202(UEdGraphPin* Pin)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — []
174 Возвращает Pin->bOrphanedPin == true || Pin->PersistentGuid.IsValid()
```

<a id="sym-385974"></a>

## UNiagaraNodeUsageSelector::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 223 · function

```
void UNiagaraNodeUsageSelector::AllocateDefaultPins()
```

AST · строки 223–247

```
225 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
226 Объявляет — UEnum* ENiagaraScriptGroupEnum = StaticEnum<ENiagaraScriptGroup>();
229 Записывает в NumOptionsPerVariable значение (int32) ENiagaraScriptGroup::Max
230 Цикл — for (int64 i = 0; i < NumOptionsPerVariable; i++)
232   Объявляет — const FString PathSuffix = ENiagaraScriptGroupEnum ? ( FString::Printf(TEXT(" if %s"), *ENiagaraScriptGroupEnum->GetNameStringByValue(i))) : TEXT("Error Unknown!");
233   Перебор — for (FNiagaraVariable& Var : OutputVars)
235     Вызывает AddOptionPin(Var, static_cast<int32>(i))
239 Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
241   Объявляет — const FNiagaraVariable& Var = OutputVars[Index];
242   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, Schema->TypeDefinitionToPinType(Var.GetType()), Var.GetName());
243   Записывает в NewPin->PersistentGuid значение OutputVarGuids[Index]
246 Вызывает CreateAddPin(EGPD_Output)
```

<a id="sym-385975"></a>

## UNiagaraNodeUsageSelector::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 249 · function

```
bool UNiagaraNodeUsageSelector::RefreshFromExternalChanges()
```

AST · строки 249–253

```
251 Вызывает ReallocatePins()
252 Возвращает true
```

<a id="sym-385976"></a>

## UNiagaraNodeUsageSelector::AddWidgetsToInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 255 · function

```
void UNiagaraNodeUsageSelector::AddWidgetsToInputBox(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 255–331

```
258 Если (OutputVars.Num() < 1)
260   Завершает вызов без значения
263 Объявляет — TArray<UEdGraphPin*> InputPins;
264 Вызывает GetInputPins(InputPins)
266 Вызывает InputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin == true; })
271 Объявляет — int32 WidgetIndexOffset = 0;
273 Объявляет — TArray<int32> OptionValues = GetOptionValues();
274 Цикл — for (int32 Idx = 0; Idx < OutputVars.Num() * OptionValues.Num(); Idx += OutputVars.Num())
276   Объявляет — const int32 OptionValueIndex = Idx / OutputVars.Num();
277   Объявляет — const int32 OptionValue = OptionValues[OptionValueIndex];
279   Операция — InputBox->InsertSlot(Idx + WidgetIndexOffset) .Padding(5.f, 5.f, 0.f, 2.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(TEXT("If "))) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SWidgetSwitcher) .WidgetIndex(AreInputCaseLabelsReadOnly() ? 0 : 1) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text_UObject(this, &UNiagaraNodeUsageSelector::GetInputCaseNameAsText, OptionValue) ] + SWidgetSwitcher::Slot() [ SNew(SComboButton) .OnGetMenuContent_UObject(this, &UNiagaraNodeUsageSelector::GetInputCaseContextOptions, OptionValue) .ToolTipText_UObject(this, &UNiagaraNodeUsageSelector::GetInputCaseButtonTooltip, OptionValue) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_UObject(this, &UNiagaraNodeUsageSelector::GetInputCaseNameAsText, OptionValue) ] ] ] ] ]
322   Операция — WidgetIndexOffset++
324   Операция — InputBox->InsertSlot(Idx + WidgetIndexOffset) .VAlign(VAlign_Center) [ SNew(SSeparator) ]
329   Операция — WidgetIndexOffset++
```

<a id="sym-385977"></a>

## UNiagaraNodeUsageSelector::AddWidgetsToInputBox::__anon998b8c780302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 267 · function

```
UNiagaraNodeUsageSelector::AddWidgetsToInputBox::__anon998b8c780302(UEdGraphPin* Pin)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — []
268 Возвращает Pin->bOrphanedPin == true
```

<a id="sym-385978"></a>

## UNiagaraNodeUsageSelector::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 334 · function

```
void UNiagaraNodeUsageSelector::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

AST · строки 334–367

```
336 Объявляет — FPinCollectorArray InputPins;
337 Вызывает GetCompilationInputPins(InputPins)
338 Объявляет — FPinCollectorArray OutputPins;
339 Вызывает GetCompilationOutputPins(OutputPins)
341 Объявляет — ENiagaraScriptUsage CurrentUsage = Translator->GetCurrentUsage();
342 Объявляет — ENiagaraScriptGroup UsageGroup = ENiagaraScriptGroup::Max;
343 Если (UNiagaraScript::ConvertUsageToGroup(CurrentUsage, UsageGroup))
345   Объявляет — int32 VarIdx = 0;
346   Цикл — for (int64 i = 0; i < (int64)ENiagaraScriptGroup::Max; i++)
348     Если ((int64)UsageGroup == i)
350       Выходит из ближайшего цикла или switch — break;
353     Обновляет VarIdx операцией += с OutputVars.Num()
356   Вызывает Outputs.SetNumUninitialized(OutputPins.Num())
357   Цикл — for (int32 i = 0; i < OutputVars.Num(); i++)
359     Объявляет — int32 InputIdx = Translator->CompileInputPin(InputPins[VarIdx + i]);
360     Записывает в Outputs[i] значение InputIdx
363 Иначе
365   Вызывает Translator->Error(LOCTEXT("InvalidUsage", "Invalid script usage"), this, nullptr)
```

<a id="sym-385979"></a>

## UNiagaraNodeUsageSelector::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 369 · function

```
UEdGraphPin * UNiagaraNodeUsageSelector::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

AST · строки 369–402

```
371 Вызывает check(Pins.Contains(LocallyOwnedOutputPin) && LocallyOwnedOutputPin->Direction == EGPD_Output)
373 Объявляет — ENiagaraScriptGroup UsageGroup = ENiagaraScriptGroup::Max;
374 Если (UNiagaraScript::ConvertUsageToGroup(InUsage, UsageGroup))
376   Объявляет — int32 VarIdx = 0;
377   Цикл — for (int64 i = 0; i < (int64)ENiagaraScriptGroup::Max; i++)
379     Если ((int64)UsageGroup == i)
381       Цикл — for (int32 j = 0; j < OutputVars.Num(); j++)
383         Объявляет — UEdGraphPin* OutputPin = GetOutputPin(j);
384         Если (OutputPin == LocallyOwnedOutputPin)
386           Обновляет VarIdx операцией += с j
387           Выходит из ближайшего цикла или switch — break;
390       Выходит из ближайшего цикла или switch — break;
393     Обновляет VarIdx операцией += с OutputVars.Num()
395   Объявляет — UEdGraphPin* InputPin = GetInputPin(VarIdx);
396   Если (InputPin)
398     Возвращает InputPin
401 Возвращает nullptr
```

<a id="sym-385980"></a>

## UNiagaraNodeUsageSelector::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 404 · function

```
void UNiagaraNodeUsageSelector::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

AST · строки 404–426

```
406 Объявляет — static const FName NAME_Usage = TEXT("Usage");
408 Выбор ветви — switch (InOutFunctionAliasContext.CompileUsage)
410   Ветка ENiagaraScriptUsage::SystemSpawnScript
411   Ветка ENiagaraScriptUsage::SystemUpdateScript
412     Вызывает InOutFunctionAliasContext.AddPermutationIdentifier(NAME_Usage, TEXT("System"))
413     Выходит из ближайшего цикла или switch — break;
414   Ветка ENiagaraScriptUsage::EmitterSpawnScript
415   Ветка ENiagaraScriptUsage::EmitterUpdateScript
416     Вызывает InOutFunctionAliasContext.AddPermutationIdentifier(NAME_Usage, TEXT("Emitter"))
417     Выходит из ближайшего цикла или switch — break;
418   Ветка ENiagaraScriptUsage::ParticleSpawnScript
419   Ветка ENiagaraScriptUsage::ParticleUpdateScript
420   Ветка ENiagaraScriptUsage::ParticleEventScript
421   Ветка ENiagaraScriptUsage::ParticleSimulationStageScript
422   Ветка ENiagaraScriptUsage::ParticleGPUComputeScript
423     Вызывает InOutFunctionAliasContext.AddPermutationIdentifier(NAME_Usage, TEXT("Particle"))
424     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-385981"></a>

## UNiagaraNodeUsageSelector::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 428 · function

```
void UNiagaraNodeUsageSelector::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive,bool bFilterForCompilation) const
```

AST · строки 428–463

```
430 Объявляет — FPinCollectorArray InputPins;
431 Вызывает GetInputPins(InputPins)
432 Объявляет — FPinCollectorArray OutputPins;
433 Вызывает GetOutputPins(OutputPins)
435 Объявляет — ENiagaraScriptUsage BaseUsage = OutHistory.GetBaseUsageContext();
436 Объявляет — ENiagaraScriptUsage CurrentUsage = OutHistory.GetCurrentUsageContext();
438 Вызывает check(OutputPins.Num() - 1 == OutputVars.Num())
440 Объявляет — ENiagaraScriptGroup UsageGroup = ENiagaraScriptGroup::Max;
441 Если (UNiagaraScript::ConvertUsageToGroup(CurrentUsage, UsageGroup))
443   Если (bRecursive)
445     Объявляет — int32 VarIdx = 0;
446     Цикл — for (int64 i = 0; i < (int64)ENiagaraScriptGroup::Max; i++)
448       Если ((int64)UsageGroup == i)
450         Выходит из ближайшего цикла или switch — break;
453       Обновляет VarIdx операцией += с OutputVars.Num()
456     Цикл — for (int32 i = 0; i < OutputVars.Num(); i++)
459       Вызывает RegisterPassthroughPin(OutHistory, InputPins[VarIdx + i], GetOutputPin(i), bFilterForCompilation, true)
```

<a id="sym-385982"></a>

## UNiagaraNodeUsageSelector::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 465 · function

```
bool UNiagaraNodeUsageSelector::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

AST · строки 465–474

```
468 Если (InGraphPin->Direction == EGPD_Output)
470   Возвращает true
473 Возвращает false
```

<a id="sym-385983"></a>

## UNiagaraNodeUsageSelector::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 476 · function

```
bool UNiagaraNodeUsageSelector::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

Возвращает результат AllowNiagaraTypeForAddPin с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает AllowNiagaraTypeForAddPin(InType)
```

<a id="sym-385984"></a>

## UNiagaraNodeUsageSelector::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 481 · function

```
bool UNiagaraNodeUsageSelector::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

AST · строки 481–501

```
483 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == PinToChange->PersistentGuid; };
484 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
485 Если (FoundIndex != INDEX_NONE)
487   Объявляет — TSet<FName> OutputNames;
488   Перебор — for (const FNiagaraVariable& Output : OutputVars)
490     Вызывает OutputNames.Add(Output.GetName())
492   Объявляет — FName OutputName = FNiagaraUtilities::GetUniqueName(NewType.GetFName(), OutputNames);
494   Вызывает OutputVars.RemoveAt(FoundIndex)
495   Вызывает OutputVars.EmplaceAt(FoundIndex, FNiagaraVariable(NewType, OutputName))
496   Вызывает ReallocatePins()
497   Возвращает true
500 Возвращает false
```

<a id="sym-385985"></a>

## UNiagaraNodeUsageSelector::OnNewPinTypeRequested::__anon998b8c780402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 483 · function

```
UNiagaraNodeUsageSelector::OnNewPinTypeRequested::__anon998b8c780402(const FGuid& Guid)
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [=]
483 Возвращает Guid == PinToChange->PersistentGuid
```

<a id="sym-385986"></a>

## UNiagaraNodeUsageSelector::AddOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 503 · function

```
FGuid UNiagaraNodeUsageSelector::AddOutput(FNiagaraTypeDefinition Type,const FName & Name)
```

AST · строки 503–510

```
505 Объявляет — FNiagaraVariable NewOutput(Type, Name);
506 Объявляет — FGuid Guid = FGuid::NewGuid();
507 Вызывает OutputVars.Add(NewOutput)
508 Вызывает OutputVarGuids.Add(Guid)
509 Возвращает Guid
```

<a id="sym-385987"></a>

## UNiagaraNodeUsageSelector::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 512 · function

```
void UNiagaraNodeUsageSelector::OnPinRemoved(UEdGraphPin * PinToRemove)
```

AST · строки 512–522

```
514 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == PinToRemove->PersistentGuid; };
515 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
516 Если (FoundIndex != INDEX_NONE && PinToRemove->bOrphanedPin == false)
518   Вызывает OutputVarGuids.RemoveAt(FoundIndex)
519   Вызывает OutputVars.RemoveAt(FoundIndex)
521 Вызывает ReallocatePins()
```

<a id="sym-385988"></a>

## UNiagaraNodeUsageSelector::OnPinRemoved::__anon998b8c780502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 514 · function

```
UNiagaraNodeUsageSelector::OnPinRemoved::__anon998b8c780502(const FGuid& Guid)
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — [=]
514 Возвращает Guid == PinToRemove->PersistentGuid
```

<a id="sym-385989"></a>

## UNiagaraNodeUsageSelector::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 524 · function

```
void UNiagaraNodeUsageSelector::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 524–548

```
526 Вызывает Super::OnNewTypedPinAdded(NewPin)
528 Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
529 Объявляет — FNiagaraTypeDefinition OutputType = Schema->PinToTypeDefinition(NewPin);
531 Объявляет — TSet<FName> OutputNames;
532 Перебор — for (const FNiagaraVariable& Output : OutputVars)
534   Вызывает OutputNames.Add(Output.GetName())
536 Объявляет — FName OutputName = FNiagaraUtilities::GetUniqueName(OutputType.GetFName(), OutputNames);
537 Записывает в NewPin->PinName значение OutputName
538 Объявляет — FGuid Guid = AddOutput(OutputType, OutputName);
541 Записывает в NewPin->PersistentGuid значение Guid
544 Вызывает ReallocatePins()
547 Записывает в NewPin значение GetPinByPersistentGuid(Guid)
```

<a id="sym-385990"></a>

## UNiagaraNodeUsageSelector::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 550 · function

```
void UNiagaraNodeUsageSelector::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

AST · строки 550–589

```
552 Объявляет — auto FindPredicate = [=](const FGuid& Guid) { return Guid == RenamedPin->PersistentGuid; };
553 Объявляет — int32 FoundIndex = OutputVarGuids.IndexOfByPredicate(FindPredicate);
554 Если (FoundIndex != INDEX_NONE)
556   Объявляет — TSet<FName> OutputNames;
557   Цикл — for (int32 Index = 0; Index < OutputVars.Num(); Index++)
559     Если (FoundIndex != Index)
561       Вызывает OutputNames.Add(OutputVars[Index].GetName())
564   Объявляет — const FName OutputName = FNiagaraUtilities::GetUniqueName(RenamedPin->PinName, OutputNames);
565   Вызывает OutputVars[FoundIndex].SetName(OutputName)
567   Объявляет — TArray<int32> OptionValues = GetOptionValues();
568   Объявляет — int32 OptionsCount = OptionValues.Num();
570   Объявляет — TArray<UEdGraphPin*> InputPins;
571   Вызывает GetInputPins(InputPins)
573   Вызывает InputPins.RemoveAll([](UEdGraphPin* Pin) { return Pin->bOrphanedPin == true; })
578   Если (OptionValues.Num() > 0)
580     Объявляет — int32 OptionIndex = 0;
581     Цикл — for(int32 InputPinIndex = FoundIndex; InputPinIndex < OutputVars.Num() * OptionsCount; InputPinIndex += OutputVars.Num())
583       Записывает в InputPins[InputPinIndex]->PinName значение GetOptionPinName(OutputVars[FoundIndex], OptionValues[OptionIndex])
584       Записывает в InputPins[InputPinIndex]->PinFriendlyName значение GetOptionPinFriendlyName(OutputVars[FoundIndex])
585       Операция — OptionIndex++
```

<a id="sym-385991"></a>

## UNiagaraNodeUsageSelector::OnPinRenamed::__anon998b8c780602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 552 · function

```
UNiagaraNodeUsageSelector::OnPinRenamed::__anon998b8c780602(const FGuid& Guid)
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [=]
552 Возвращает Guid == RenamedPin->PersistentGuid
```

<a id="sym-385992"></a>

## UNiagaraNodeUsageSelector::OnPinRenamed::__anon998b8c780702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 574 · function

```
UNiagaraNodeUsageSelector::OnPinRenamed::__anon998b8c780702(UEdGraphPin* Pin)
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — []
575 Возвращает Pin->bOrphanedPin == true
```

<a id="sym-385993"></a>

## UNiagaraNodeUsageSelector::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 591 · function

```
bool UNiagaraNodeUsageSelector::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 591–594

```
593 Возвращает Super::CanRenamePin(Pin) && Pin->Direction == EGPD_Output
```

<a id="sym-385994"></a>

## UNiagaraNodeUsageSelector::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 596 · function

```
bool UNiagaraNodeUsageSelector::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 596–599

```
598 Возвращает Super::CanRemovePin(Pin) && Pin->Direction == EGPD_Output
```

<a id="sym-385995"></a>

## UNiagaraNodeUsageSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 602 · function

```
FText UNiagaraNodeUsageSelector::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "UsageSelectorDesc", "If the usage matches, then the traversal will follow that path.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает LOCTEXT("UsageSelectorDesc", "If the usage matches, then the traversal will follow that path.")
```

<a id="sym-385996"></a>

## UNiagaraNodeUsageSelector::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.cpp, строка 607 · function

```
FText UNiagaraNodeUsageSelector::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UsageSelectorTitle", "Select by Use". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает LOCTEXT("UsageSelectorTitle", "Select by Use")
```

<a id="sym-385997"></a>

## UNiagaraNodeUsageSelector::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 24 · prototype

```
void UNiagaraNodeUsageSelector::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385959)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-385998"></a>

## UNiagaraNodeUsageSelector::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 25 · prototype

```
void UNiagaraNodeUsageSelector::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385960)

<a id="sym-385999"></a>

## UNiagaraNodeUsageSelector::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 29 · prototype

```
void UNiagaraNodeUsageSelector::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385974)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-386000"></a>

## UNiagaraNodeUsageSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/NiagaraNodeUsageSelector.h, строка 30 · prototype

```
FText UNiagaraNodeUsageSelector::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385995)

