# BlueprintEditorLibrary

[Все модули](README.md)

## `` BlueprintEditorLibrary:AddEventDispatcher ``

Создаёт новый диспетчер событий в Blueprint с указанным именем.
Возвращает значение false, если имя уже используется или Blueprint недопустим.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` Name `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddEventDispatcher ``

## `` BlueprintEditorLibrary:AddEventDispatcherParameter ``

Добавляет параметр в подпись диспетчера событий.
Возвращает значение false, если диспетчер не существует или имя параметра уже используется.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` DispatcherName `` | `` FName `` | — | — |
| `` ParamName `` | `` FName `` | — | — |
| `` ParamType `` | `` FEdGraphPinType `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddEventDispatcherParameter ``

## `` BlueprintEditorLibrary:AddEventOverride ``

Создаёт узел переопределения события в графе событий Blueprint для наследуемой функции
формы события.

Если узел события для этой функции уже существует в Blueprint, он возвращается без
изменений. Завершается с ошибкой (возвращает nullptr), когда функция не является переопределяемой в форме события
в этом Blueprint, когда граф событий не существует или когда Blueprint
недопустим.

@param Blueprint             Blueprint, в которую нужно добавить переопределение события
@param EventName             Название наследуемой функции формы события, которую можно переопределить
@param Position Положение нового узла в графе событий.
@return Возвращает узел переопределения события или nullptr, если его не удалось создать.

Результат — `` UK2Node_Event* ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` EventName `` | `` FName `` | — | — |
| `` Position `` | `` FIntPoint `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddEventOverride ``

## `` BlueprintEditorLibrary:AddFunctionGraph ``

Добавляет функцию в выбранную схему Blueprint

@param Blueprint      Схема Blueprint, в которую добавляется функция
@param FuncName       Наименование функции для добавления

@return Возвращает UEdGraph*

Результат — `` UEdGraph* ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` FuncName `` | `` FString `` | — | `` NewFunction `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddFunctionGraph ``

## `` BlueprintEditorLibrary:AddFunctionOverride ``

Создаёт переопределение графа функций наследуемой функции. Конечные узлы графа
наследуют сигнатуру родительского элемента, и генерируется узел CallParentFunction.

Если граф функции с таким названием уже существует, он возвращается без изменений. Не выполняется,
если функция уже переопределена как узел события (сначала удалите этот узел).

@param             Blueprint Схема Blueprint, к котороой добавляется переопределение
@param FunctionName  Название наследуемой функции, которую можно переопределить.
@return                              Граф функции переопределения или nullptr, если функцию
                                             невозможно переопределить в этой схеме.

Результат — `` UEdGraph* ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddFunctionOverride ``

## `` BlueprintEditorLibrary:AddMemberVariable ``

Добавляет переменную составляющей в указанную схему с указанным типом.

@return     Принимает значение true при успешном выполнении, в противном случае — false.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` MemberName `` | `` FName `` | — | — |
| `` VariableType `` | `` FEdGraphPinType `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddMemberVariable ``

## `` BlueprintEditorLibrary:AddMemberVariableWithValue ``

Добавляет переменную составляющей в указанную схему с выведением типа из предоставленного значения.

@return     Принимает значение true при успешном выполнении, в противном случае — false.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` MemberName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` int32 `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:AddMemberVariableWithValue ``

## `` BlueprintEditorLibrary:ChangeMemberVariableType ``

Изменяет тип указанной переменной-члена — тип унаследованных переменных необходимо изменять в месте их объявления

Результат — `` void ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |
| `` NewType `` | `` FEdGraphPinType `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ChangeMemberVariableType ``

## `` BlueprintEditorLibrary:CompareAssetSaveVersionTo ``

Сравнивает указанную версию сохранения ресурсов с VersionToCheck.

@param Asset                         Ресурс, для которого требуется проверить SavedByEngineVersion.

@param VersionToCheck        Строковое представление версии движка для сравнения. Например, "5.6.0-37518009+++UE5+Main"
                                                     @see См. GetSavedByEngineVersion и GetCurrentEngineVersion

@param Result                        Результат сравнения версий

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | const | — |
| `` VersionToCheck `` | `` FString `` | — | — |
| `` Result `` | `` EAssetSaveVersionComparisonResults `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:CompareAssetSaveVersionTo ``

## `` BlueprintEditorLibrary:CompareSoftObjectSaveVersionTo ``

Сравнивает указанную версию сохранения мягкого объекта с VersionToCheck. При этом считывается заголовок файла пакета.

@param ObjectToCheck         Указатель на мягкий объект, версию сохранения которого требуется сравнить.

@param VersionToCheck        Строковое представление версии движка для сравнения.  Например, "5.6.0-37518009+++UE5+Main"
                                                     @see См. GetSavedByEngineVersion и GetCurrentEngineVersion

@param Result                        Результат сравнения версий

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectToCheck `` | `` TSoftObjectPtr<UObject> `` | const | — |
| `` VersionToCheck `` | `` FString `` | — | — |
| `` Result `` | `` EAssetSaveVersionComparisonResults `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:CompareSoftObjectSaveVersionTo ``

## `` BlueprintEditorLibrary:CompileBlueprint ``

Компилирует заданную схему Blueprint.

@param Blueprint      Компилируемая схема Blueprint

@return True, если компиляция успешно завершилась без ошибок

Результат — `` bool ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:CompileBlueprint ``

## `` BlueprintEditorLibrary:CreateBlueprintAssetWithParent ``

Создаёт схему на основе конкретного родительского элемента, учитывая зарегистрированные типы пользовательских схем

@param AssetPath                             Полный путь, по которому необходимо отслеживать ресурс
@param ParentClass                   Родительский класс, на котором должна основываться схема

Результат — `` UBlueprint* ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |
| `` ParentClass `` | `` UClass* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:CreateBlueprintAssetWithParent ``

## `` BlueprintEditorLibrary:FindConditionPin ``

Находит контакт Condition на этом узле

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node_IfThenElse* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindConditionPin ``

## `` BlueprintEditorLibrary:FindDataInputPin ``

Возвращает единственный входной контакт данных, связанный с этим узлом; возвращает контакт по умолчанию, если входов несколько или они отсутствуют.

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindDataInputPin ``

## `` BlueprintEditorLibrary:FindElsePin ``

Находит контакт Else на этом узле

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node_IfThenElse* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindElsePin ``

## `` BlueprintEditorLibrary:FindEventGraph ``

Находит граф событий данной схемы. Null, если его нет. Возвращает только
основной граф событий схемы (граф под названием EventGraph).

@param Blueprint              Схема, на которой следует искать граф событий

@return UEdGraph*             Граф событий схемы, если она у неё есть; null, если его нет.

Результат — `` UEdGraph* ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindEventGraph ``

## `` BlueprintEditorLibrary:FindExecutePin ``

Возвращает контакт execute или do, связанный с этим узлом, если он есть

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindExecutePin ``

## `` BlueprintEditorLibrary:FindGraph ``

Находит на схеме граф с данным названием. Пусто, если её нет.

@param Blueprint              Схема, на которой выполняется поиск
@param GraphName              Название искомого графа

@return UEdGraph*             Указатель на граф с данным названием; null, если не найдено.

Результат — `` UEdGraph* ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` GraphName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindGraph ``

## `` BlueprintEditorLibrary:FindInputPin ``

Возвращает входной контакт, указанный по названию и (необязательно) по типу

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |
| `` PinName `` | `` FName `` | — | — |
| `` Type `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindInputPin ``

## `` BlueprintEditorLibrary:FindInputPinByIndex ``

Возвращает входной контакт, указанный по индексу и (необязательно) по типу

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |
| `` Index `` | `` int32 `` | — | — |
| `` Type `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindInputPinByIndex ``

## `` BlueprintEditorLibrary:FindOutputPin ``

Возвращает выходной контакт, указанный по названию и (необязательно) по типу

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |
| `` PinName `` | `` FName `` | — | — |
| `` Type `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindOutputPin ``

## `` BlueprintEditorLibrary:FindOutputPinByIndex ``

Возвращает выходной контакт, указанный по индексу и (необязательно) по типу

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |
| `` Index `` | `` int32 `` | — | — |
| `` Type `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindOutputPinByIndex ``

## `` BlueprintEditorLibrary:FindResultPin ``

Возвращает единственный выходной контакт данных, связанный с этим узлом; возвращает контакт по умолчанию, если выходов несколько или они отсутствуют.

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindResultPin ``

## `` BlueprintEditorLibrary:FindSelfPin ``

Возвращает контакт self, связанный с этим узлом, если он есть

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindSelfPin ``

## `` BlueprintEditorLibrary:FindThenPin ``

Возвращает контакт then, связанный с этим узлом, если он есть

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Graph Editing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:FindThenPin ``

## `` BlueprintEditorLibrary:GeneratedClass ``

Получает класс, сгенерированный при компиляции схемы

@param BlueprintObj          Объект схемы
@return UClass*                      Созданный класс

Результат — `` UClass* ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlueprintObj `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GeneratedClass ``

## `` BlueprintEditorLibrary:GetArrayType ``

@return Возвращает массив типа ContainedType - возвращает тип \'int\', если указан недопустимый тип

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContainedType `` | `` FEdGraphPinType `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetArrayType ``

## `` BlueprintEditorLibrary:GetBasicTypeByName ``

@return Возвращает pintype для \'int\', \'byte\', \'bool\', \'real\', \'name\', \'string\' или \'text\' - возвращает тип \'int\', если указан недопустимый тип

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TypeName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetBasicTypeByName ``

## `` BlueprintEditorLibrary:GetBlueprintAsset ``

Находит UBlueprint, связанный с объектом, выполняя локальный поиск в графе объектов для
UBlueprint, связанного с объектом ресурса. Если Object является UBlueprint, эта функция выполнит
простое приведение типа. Учтите, что
сам по себе ресурс схемы используется только в редакторе и отсутствует в готовых ресурсах.

@param Object                 Объект, из которого необходимо получить UBlueprint

@return UBlueprint*   UBlueprint, связанный с данным объектом, или nullptr, если у объекта
нет связанного Blueprint или Blueprint находится в другом пакете

Результат — `` UBlueprint* ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetBlueprintAsset ``

## `` BlueprintEditorLibrary:GetBlueprintForClass ``

Ищет UBlueprint, сгенерировавшую предоставленный класс, если она существует. Предоставляет исполнительный контакт \'true\'
для выполнения при наличии допустимой схемы, связанной с классом.

@param Class                                         Класс, для которого нужно найти схему
@param bDoesClassHaveBlueprint       Была у предоставленного класса схема или нет

@return                                                      Возвращает схему, сгенерировавшая класс, nullptr — если UClass
                                                                               является исходным или конвертированным в формат платформы

Результат — `` UBlueprint* ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` bDoesClassHaveBlueprint `` | `` bool `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetBlueprintForClass ``

## `` BlueprintEditorLibrary:GetBlueprintParentClass ``

Возвращает родительский класс указанной схемы Blueprint.

@param Blueprint                      Запрашиваемая схема Blueprint
@return                                       Родительский класс схемы Blueprint или null, если схема Blueprint недопустима

Результат — `` UClass* ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetBlueprintParentClass ``

## `` BlueprintEditorLibrary:GetBlueprintVariableCategory ``

Получает определённую пользователем категорию переменной-члена схемы. Категории
используются для группировки переменных на панели «Моя схема».

@param Blueprint             Объект схемы
@param VariableName  Название переменной
@return                              Возвращает текст категории. Пусто, если переменная не найдена или
                                             не для неё не задано явное переопределение категории (в интерфейсе по умолчанию
                                             задано название схемы).

Результат — `` FText ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetBlueprintVariableCategory ``

## `` BlueprintEditorLibrary:GetBlueprintVariableReplication ``

Получает режим репликации переменной Blueprint.

@param Blueprint             Объект Blueprint
@param VariableName  Имя переменной
@return                              Режим репликации: None, Replicated или RepNotify

Результат — `` EBlueprintVariableReplication ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetBlueprintVariableReplication ``

## `` BlueprintEditorLibrary:GetClassReferenceType ``

@return Возвращает pintype ссылки для указанного класса - возвращает тип \'int\', если указан недопустимый класс

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClassType `` | `` UClass* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetClassReferenceType ``

## `` BlueprintEditorLibrary:GetCommentColor ``

Получает цвет фона узла комментария.

Результат — `` FLinearColor ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentNode `` | `` UEdGraphNode_Comment* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetCommentColor ``

## `` BlueprintEditorLibrary:GetCommentText ``

Возвращает текст комментария узла комментария.

Результат — `` FString ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentNode `` | `` UEdGraphNode_Comment* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetCommentText ``

## `` BlueprintEditorLibrary:GetCreateDelegateFunction ``

Возвращает выбранное имя функции на узле Create Event (значение в раскрывающемся списке).
Возвращает NAME_None, если функция не выбрана.

Результат — `` FName ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node_CreateDelegate* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetCreateDelegateFunction ``

## `` BlueprintEditorLibrary:GetCurrentEngineVersion ``

Возвращает строку, представляющую текущую версию движка (FEngineVersion::Current())

Например: "5.6.0-37518009+++UE5+Main"

Результат — `` FString ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetCurrentEngineVersion ``

## `` BlueprintEditorLibrary:GetMapType ``

@return Возвращает ассоциативный массив типа KeyType для типа ValueType - возвращает тип \'int\', если указан недопустимый тип

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyType `` | `` FEdGraphPinType `` | out, reference, const | — |
| `` ValueType `` | `` FEdGraphPinType `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetMapType ``

## `` BlueprintEditorLibrary:GetMemberVariableType ``

Возвращает тип переменной-члена; не задано, если переменная не найдена. Возвращает тип переменной-члена; не задано, если переменная не найдена.

Результат — `` TOptional<FEdGraphPinType> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | const | — |
| `` MemberVariableName `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetMemberVariableType ``

## `` BlueprintEditorLibrary:GetNodeCategory ``

Возвращает категорию меню этого узла

Результат — `` FString ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetNodeCategory ``

## `` BlueprintEditorLibrary:GetNodePos ``

Возвращает визуальное положение этого узла в графе

Результат — `` FIntPoint ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetNodePos ``

## `` BlueprintEditorLibrary:GetNodeSize ``

Возвращает размер (ширину, высоту) узла, как он хранится в данных графа.
Примечание: размеры заполняются только после отрисовки графа в редакторе.

Результат — `` FVector2D ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UEdGraphNode* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetNodeSize ``

## `` BlueprintEditorLibrary:GetNodeTitle ``

Возвращает заголовок этого узла, используемый при отображении узла в списке

Результат — `` FString ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetNodeTitle ``

## `` BlueprintEditorLibrary:GetNodesInComment ``

Возвращает узлы K2, содержащиеся в данном узле комментария.
Возвращаются только узлы, производные от UK2Node; вложенные комментарии и другие типы узлов, не относящиеся к K2,
исключены.
При программном создании комментариев принадлежность явно поддерживается.
Примечание: если комментарий вручную перемещён или изменён по размеру в редакторе, принадлежность
перестраивается пространственно и может отличаться от программно заданной.

Результат — `` TArray<UK2Node*> ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentNode `` | `` UEdGraphNode_Comment* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetNodesInComment ``

## `` BlueprintEditorLibrary:GetObjectReferenceType ``

@return Возвращает pintype ссылки объекта для указанного класса — возвращает тип \'int\', если указан недопустимый тип объекта

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectType `` | `` UClass* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetObjectReferenceType ``

## `` BlueprintEditorLibrary:GetSavedByEngineVersion ``

Возвращает строковое представление версии движка, с которой был сохранён этот ресурс.

@see FLinker::Summary::SavedByEngineVersion
@see FPackageFileSummary

@param Asset Ресурс, для которого необходимо проверить версию, сохранённую на движке.

@return      Строковое представление версии движка, с которой был сохранён этот ресурс. "INVALID", если указано версия отсутствует.
                     Например: "5.6.0-37518009+++UE5+Main"

Результат — `` FString ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetSavedByEngineVersion ``

## `` BlueprintEditorLibrary:GetSetType ``

@return Возвращает набор типа ContainedType — возвращает тип \'int\', если указан недопустимый тип

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContainedType `` | `` FEdGraphPinType `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetSetType ``

## `` BlueprintEditorLibrary:GetStructType ``

@return Возвращает тип контакта для указанной структуры — возвращает тип \'int\', если указана недопустимая структура

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StructType `` | `` UScriptStruct* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:GetStructType ``

## `` BlueprintEditorLibrary:ListAllPins ``

Возвращает все видимые контакты этого узла, дополнительно разграничиваемые по направлению

Результат — `` TArray<FBlueprintGraphPin> ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |
| `` InDirection `` | `` TEnumAsByte<EEdGraphPinDirection> `` | — | `` EGPD_MAX `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListAllPins ``

## `` BlueprintEditorLibrary:ListCompatibleFunctionsForDelegate ``

Перечисляет функции, совместимые с сигнатурой делегата узла Create Event.
Возвращает пустой массив, если выходной контакт делегата узла ещё не подключён.

Результат — `` TArray<FName> ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node_CreateDelegate* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListCompatibleFunctionsForDelegate ``

## `` BlueprintEditorLibrary:ListEventDispatchers ``

Возвращает имена всех диспетчеров событий, определённых в Blueprint.

Результат — `` TArray<FName> ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListEventDispatchers ``

## `` BlueprintEditorLibrary:ListEvents ``

Перечисляет все события, видимые в этой схеме Blueprint: локально определённые
пользовательские события, переопределяемые события родительского класса и составляющие интерфейса формы события. Каждая запись содержит флаг
is_implemented, указывающий, был ли узел события размещён в схеме.

Результат — `` TArray<FBlueprintFunctionInfo> ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListEvents ``

## `` BlueprintEditorLibrary:ListFunctions ``

Перечисляет все функции, не связанные с событиями, видимые в этой схеме Blueprint:
локально определённые графы функций, функции родительского класса,
которые можно переопределить, и функции, объявленные в интерфейсах (как явно реализованные, так и унаследованные через интерфейс с нативной реализацией).
Каждая запись содержит флаг is_implemented, указывающий, существует ли граф функции для
этого названия в схеме.

Результат — `` TArray<FBlueprintFunctionInfo> ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListFunctions ``

## `` BlueprintEditorLibrary:ListGraphNames ``

Перечисляет названия редактируемых графов в схеме

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | const | — |
| `` OutGraphNames `` | `` TArray<FName> `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListGraphNames ``

## `` BlueprintEditorLibrary:ListGraphs ``

Перечисляет все графы, содержащиеся в схеме Blueprint.

@param Blueprint Схема Blueprint для перечисления

@return TArray<FName> Список графов в схеме Blueprint.

Результат — `` TArray<UEdGraph*> ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListGraphs ``

## `` BlueprintEditorLibrary:ListInputPins ``

Возвращает все видимые входные контакты на этом узле

Результат — `` TArray<FBlueprintGraphPin> ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListInputPins ``

## `` BlueprintEditorLibrary:ListMemberVariableNames ``

Перечисляет имена переменных-членов в схеме Blueprint. Имена унаследованных членов будут иметь префикс в виде полного пути к классу, в котором они объявлены.

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | const | — |
| `` OutMemberVariableNames `` | `` TArray<FString> `` | out | — |
| `` bIncludeInheritedMembers `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListMemberVariableNames ``

## `` BlueprintEditorLibrary:ListOutputPins ``

Возвращает все видимые выходные контакты на этом узле

Результат — `` TArray<FBlueprintGraphPin> ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ListOutputPins ``

## `` BlueprintEditorLibrary:PinTypeToJsonSchema ``

@ Строка схемы JSON, описывающая тип

Результат — `` FString ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinType `` | `` FEdGraphPinType `` | out, reference, const | — |
| `` SelfContext `` | `` UClass* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:PinTypeToJsonSchema ``

## `` BlueprintEditorLibrary:RefreshAllOpenBlueprintEditors ``

Обновить все открытые редакторы Blueprint

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RefreshAllOpenBlueprintEditors ``

## `` BlueprintEditorLibrary:RefreshOpenEditorsForBlueprint ``

Попытка обновить все открытые редакторы Blueprint для указанного ресурса

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BP `` | `` UBlueprint* `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RefreshOpenEditorsForBlueprint ``

## `` BlueprintEditorLibrary:RemoveEventDispatcher ``

Удаляет диспетчер событий с указанным именем из схемы.
Возвращает значение false, если диспетчер с таким названием не существует или схема Blueprint недопустима.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` Name `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RemoveEventDispatcher ``

## `` BlueprintEditorLibrary:RemoveEventDispatcherParameter ``

Удаляет параметр из сигнатуры диспетчера событий.
Возвращает значение false, если диспетчер или параметр не существует.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` DispatcherName `` | `` FName `` | — | — |
| `` ParamName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RemoveEventDispatcherParameter ``

## `` BlueprintEditorLibrary:RemoveFunctionGraph ``

Удаляет функцию заданного имени на этой схеме Blueprint. НЕ заменяет места вызова функции.

@param Blueprint              Схема Blueprint, из которой удаляется функция
@param FuncName               Наименование удаляемой функции

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` FuncName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RemoveFunctionGraph ``

## `` BlueprintEditorLibrary:RemoveGraph ``

По возможности удаляет данный граф из схемы

@param Blueprint      Схема, из которой удаляется граф
@param Graph          Удаляемый граф

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` Graph `` | `` UEdGraph* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RemoveGraph ``

## `` BlueprintEditorLibrary:RemoveUnusedNodes ``

Удалить все узлы данной схемы, с которыми не было установлено соединений.

@param Blueprint              Схема для удаления узлов

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RemoveUnusedNodes ``

## `` BlueprintEditorLibrary:RemoveUnusedVariables ``

Удаляет все неиспользуемые переменные, созданные заданной схемой Blueprint.
Неиспользуемая переменная — это любая
переменная схемы Blueprint, на которую нет ссылок ни в одном из графов Blueprint.

@param Blueprint                      Схема Blueprint, из которой требуется удалить переменные

@return                                       Количество удалённых переменных

Результат — `` int32 ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RemoveUnusedVariables ``

## `` BlueprintEditorLibrary:RenameGraph ``

Предпринимает попытку переименовать этот граф

@param Graph                  Граф, выбранный для переименования
@param NewNameStr             Новое название графа

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Graph `` | `` UEdGraph* `` | — | — |
| `` NewNameStr `` | `` FString `` | — | `` NewGraph `` |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:RenameGraph ``

## `` BlueprintEditorLibrary:ReparentBlueprint ``

Пытается установить новый выбранный родительский класс для заданной схемы.

@param Blueprint                      Схема, для которой нужно изменить родительский класс
@param NewParentClass         Новый используемый родительский класс

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` NewParentClass `` | `` UClass* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ReparentBlueprint ``

## `` BlueprintEditorLibrary:ReplaceVariableReferences ``

По возможности заменить ссылки на переменные с OldVarName на таковые с NewVarName

@param Blueprint              Схема, на которой заменяются ссылки на переменные
@param OldVarName             Заменяемая переменная
@param NewVarName             Новая переменная, которая будет использоваться вместо старой

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` OldVarName `` | `` FName `` | const | — |
| `` NewVarName `` | `` FName `` | const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:ReplaceVariableReferences ``

## `` BlueprintEditorLibrary:SetBlueprintVariableCategory ``

Устанавливает пользовательскую категорию для переменной-члена схемы. Категории
используются для группировки переменных на панели «Моя схема».
Примечание: не изменит категорию для переменных, определённых с помощью собственных классов.

@param Blueprint             Объект схемы
@param VariableName  Название переменной
@param NewCategory   Новый текст категории. Передать пустое значение для сброса до значения по умолчанию
                                             (название схемы).

Результат — `` void ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |
| `` NewCategory `` | `` FText `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetBlueprintVariableCategory ``

## `` BlueprintEditorLibrary:SetBlueprintVariableExposeOnSpawn ``

Присваивает параметру "Раскрыть при создании" значение "true" или "false" в переменной схемы

@param Blueprint                     Объект схемы
@param VariableName          Название переменной
@param bExposeOnSpawn        Для раскрытия при создании необходимо задать значение "true"

Результат — `` void ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |
| `` bExposeOnSpawn `` | `` bool `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetBlueprintVariableExposeOnSpawn ``

## `` BlueprintEditorLibrary:SetBlueprintVariableExposeToCinematics ``

Устанавливает значение "true" или "false" для параметра "Expose To Cinematics" в переменной схемы Blueprint

@param Blueprint                              Объект схемы Blueprint
@param VariableName                  Имя переменной
@param bExposeToCinematics   Устанавливает значение "true", чтобы открыть для внутриигрового видео

Результат — `` void ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |
| `` bExposeToCinematics `` | `` bool `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetBlueprintVariableExposeToCinematics ``

## `` BlueprintEditorLibrary:SetBlueprintVariableInstanceEditable ``

Устанавливает значение "true" или "false" параметра "Instance Editable" в переменной схемы Blueprint

@param Blueprint                             Объект Blueprint
@param VariableName                  Название переменной
@param bInstanceEditable             Переключение InstanceEditable

Результат — `` void ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |
| `` bInstanceEditable `` | `` bool `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetBlueprintVariableInstanceEditable ``

## `` BlueprintEditorLibrary:SetBlueprintVariableReplication ``

Задаёт режим репликации для переменной Blueprint.
RepNotify автоматически создаст функцию OnRep_, если её ещё нет.

@param Blueprint             Объект схемы Blueprint
@param VariableName  Имя переменной
@param Replication   Режим репликации: Нет, Реплицирован или Уведомление о репликации

Результат — `` void ``.

Категория — Editor Scripting.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` VariableName `` | `` FName `` | out, reference, const | — |
| `` Replication `` | `` EBlueprintVariableReplication `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetBlueprintVariableReplication ``

## `` BlueprintEditorLibrary:SetCommentColor ``

Задаёт цвет фона узла комментариев.

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentNode `` | `` UEdGraphNode_Comment* `` | — | — |
| `` Color `` | `` FLinearColor `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetCommentColor ``

## `` BlueprintEditorLibrary:SetCommentText ``

Задаёт текст комментария узла комментариев.

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentNode `` | `` UEdGraphNode_Comment* `` | — | — |
| `` NewText `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetCommentText ``

## `` BlueprintEditorLibrary:SetCreateDelegateFunction ``

Задаёт выбранную функцию на узле создания события (значение в раскрывающемся списке).
Использовать перечисление совместимых функций для делегатов, чтобы найти допустимое название функции.

Результат — `` void ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node_CreateDelegate* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetCreateDelegateFunction ``

## `` BlueprintEditorLibrary:SetNodePos ``

Задаёт визуальное положение этого узла в графе

Результат — `` void ``.

Категория — Blueprint Graph Editing.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UK2Node* `` | — | — |
| `` pos `` | `` FIntPoint `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:SetNodePos ``

## `` BlueprintEditorLibrary:UpgradeOperatorNodes ``

Заменить старые узлы операторов (float + float, vector + float, int + vector и т. д.)
новой версией узла с повышаемыми операторами. Сохранить в новой версии узла те связи,
которые были у исходного узла.

@param Blueprint      Обновляемая схема

Результат — `` void ``.

Категория — Blueprint Upgrade Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintEditorLibrary:UpgradeOperatorNodes ``

## `` BlueprintGraphEditor:AddBranchNode ``

Создаёт UK2Node_IfThenElse в текущем графе

Результат — `` UK2Node_IfThenElse* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddBranchNode ``

## `` BlueprintGraphEditor:AddCallFunctionNode ``

Создаёт UK2Node_CallFunction в текущем графе, вызывая функцию, указанную с помощью пути к функции

Результат — `` UK2Node_CallFunction* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FunctionPath `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddCallFunctionNode ``

## `` BlueprintGraphEditor:AddCommentNode ``

Создаёт узел комментария в текущем графе в указанном месте с указанным текстом и размером.

Результат — `` UEdGraphNode_Comment* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentText `` | `` FString `` | — | — |
| `` Location `` | `` FVector2D `` | — | — |
| `` Size `` | `` FVector2D `` | — | `` (X=400.000,Y=200.000) `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddCommentNode ``

## `` BlueprintGraphEditor:AddCommentToNodes ``

Создаёт узел комментария, который оборачивает указанные узлы с указанным отступом.
Границы комментария вычисляются из положений узлов плюс отступ.

Результат — `` UEdGraphNode_Comment* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentText `` | `` FString `` | — | — |
| `` Nodes `` | `` TArray<UK2Node*> `` | out, reference, const | — |
| `` Padding `` | `` int32 `` | — | `` 50 `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddCommentToNodes ``

## `` BlueprintGraphEditor:AddComponentBoundEventNode ``

Создаёт UK2Node_ComponentBoundEvent в этом графе событий для данного компонента
и имени события делегата. Возвращает существующий узел, если он уже существует.
Граф должен быть графом события.

Результат — `` UK2Node_ComponentBoundEvent* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UActorComponent* `` | — | — |
| `` EventName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddComponentBoundEventNode ``

## `` BlueprintGraphEditor:AddCustomEventNode ``

Создает узел UK2Node_CustomEvent, если текущий график является графом событий, используя предоставленное EventName

Результат — `` UK2Node_CustomEvent* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EventName `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddCustomEventNode ``

## `` BlueprintGraphEditor:AddDispatcherEventNode ``

Создаёт узел события в этом графе событий, чьи контакты соответствуют подписи именованного диспетчера.
Текущий граф должен быть графом событий, а Blueprint должен иметь допустимый SkeletonGeneratedClass
(т. е. она должна быть скомпилирована хотя бы один раз). Возвращает nullptr, если граф не является графом событий,
класс скелета отсутствует или в схеме не существует диспетчера с именем DispatcherName.
Если указан DeclaringClass, диспетчер будет принят только в том случае, если он объявлен именно в этом классе,
а не просто унаследован через него. Указание DeclaringClass позволяет устранить неоднозначность между одноуровневыми классами,
содержащими диспетчер с одним и тем же названием.

Результат — `` UK2Node_Event* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DispatcherName `` | `` FName `` | — | — |
| `` DeclaringClass `` | `` UClass* `` | — | `` None `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddDispatcherEventNode ``

## `` BlueprintGraphEditor:AddGetLocalVariableNode ``

Создает UK2Node_VariableGet для предоставленной локальной переменной, идентифицированной по LocalName

Результат — `` UK2Node_VariableGet* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddGetLocalVariableNode ``

## `` BlueprintGraphEditor:AddGetMemberVariableNode ``

Создаёт UK2Node_VariableGet для переменной составляющей, идентифицированной с помощью названия составляющей
по умолчанию будет использовать текущий класс, при условии, что путь к классу будет работать
с другим классом

Результат — `` UK2Node_VariableGet* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MemberName `` | `` FName `` | — | — |
| `` ClassPath `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddGetMemberVariableNode ``

## `` BlueprintGraphEditor:AddGraphInputParameter ``

Добавляет параметр входа графа с названием InputName и необязательными параметрами "Тип контакта" и "Значение". Возвращает добавленный контакт.
По умолчанию тип будет bool, как определено в UBlueprintEditorLibrary.

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` PinType `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |
| `` Value `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddGraphInputParameter ``

## `` BlueprintGraphEditor:AddGraphOutputParameter ``

Добавляет параметр выхода графа, возвращая результат UK2Node_FunctionResult, содержащий новый выход.
По умолчанию тип будет bool, как определено в UBlueprintEditorLibrary.

Результат — `` UK2Node_FunctionResult* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` PinType `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddGraphOutputParameter ``

## `` BlueprintGraphEditor:AddLocalVariable ``

Добавляет локальную переменную, используя BlueprintEditorLibrary для указания типа. Можно указать значение по умолчанию (не обязательно).
По умолчанию тип будет bool, как определено в UBlueprintEditorLibrary.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalName `` | `` FName `` | — | — |
| `` PinType `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |
| `` Value `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddLocalVariable ``

## `` BlueprintGraphEditor:AddMacroNode ``

Создаёт UK2Node_MacroInstance в текущем графе для предоставленного макропути

Результат — `` UK2Node_MacroInstance* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MacroPath `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddMacroNode ``

## `` BlueprintGraphEditor:AddMemberVariable ``

Добавляет переменную-составляющую, используя BlueprintEditorLibrary для указания типа. Можно указать значение по умолчанию (не обязательно).
По умолчанию тип будет bool, как определено в UBlueprintEditorLibrary.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MemberName `` | `` FName `` | — | — |
| `` PinType `` | `` FEdGraphPinType `` | out, reference, const | `` () `` |
| `` Value `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddMemberVariable ``

## `` BlueprintGraphEditor:AddNodePin ``

Добавляет контакт к узлу, поддерживающему динамическое добавление контактов, например к узлу Switch,
узлу Sequence, коммутативному бинарному оператору (Add, Multiply) или узлу Make Array.
Возвращает true в случае успеха, false, если тип узла не поддерживает добавление контактов.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UEdGraphNode* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddNodePin ``

## `` BlueprintGraphEditor:AddReturnNode ``

Создаёт UK2Node_FunctionResult в текущем графе

Результат — `` UK2Node_FunctionResult* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddReturnNode ``

## `` BlueprintGraphEditor:AddSetLocalVariableNode ``

Создает UK2Node_VariableSet для предоставленной локальной переменной, идентифицированной по LocalName

Результат — `` UK2Node_VariableSet* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddSetLocalVariableNode ``

## `` BlueprintGraphEditor:AddSetMemberVariableNode ``

Создаёт UK2Node_VariableSet для переменной составляющей, идентифицированной с помощью названия составляющей
по умолчанию будет использовать текущий класс, при условии, что путь к классу будет работать
с другим классом

Результат — `` UK2Node_VariableSet* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MemberName `` | `` FName `` | — | — |
| `` ClassPath `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:AddSetMemberVariableNode ``

## `` BlueprintGraphEditor:CreateAndEditFunctionGraph ``

Возвращает новый UBlueprintGraphEditor для графа в InBlueprint, создавая новый граф с названием FuncName — полезно для создания новых графов функций

Результат — `` UBlueprintGraphEditor* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` UBlueprint* `` | — | — |
| `` FuncName `` | `` FString `` | — | `` NewFunction `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:CreateAndEditFunctionGraph ``

## `` BlueprintGraphEditor:CreateNodeFromName ``

Создаёт узел по категории и имени. Пример:
                     \'Development|PrintString\'
                     - \'Utilities|Operators|Add\'
                     - \'Utilities|FlowControl|Branch\'
                     - \'Math|Vector|VectorLength\'
Если несколько действий используют одинаковую строку Category|Name, укажите DeclaringClass, чтобы
выбрать действие, принадлежащее конкретному классу.

Результат — `` UEdGraphNode* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeWithCategory `` | `` FString `` | — | — |
| `` Location `` | `` FVector2D `` | const | — |
| `` ContextPins `` | `` TArray<FBlueprintGraphPin> `` | out, reference, const | — |
| `` DeclaringClass `` | `` UClass* `` | — | `` None `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:CreateNodeFromName ``

## `` BlueprintGraphEditor:FindEventNode ``

Возвращает узел события, связанный с EventName, также известным как имя члена
события. Имена не будут разрешаться относительно отображаемого имени, поэтому, например, \'Begin Play\'
не является допустимым именем члена — вместо этого выполните поиск по ReceiveBeginPlay, базовому
событию BlueprintImplementableEvent

Результат — `` UK2Node_Event* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EventName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:FindEventNode ``

## `` BlueprintGraphEditor:FindGraphEntryPin ``

Возвращает входной контакт графа, например контакт then входного узла

Результат — `` FBlueprintGraphPin ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:FindGraphEntryPin ``

## `` BlueprintGraphEditor:GetGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEdGraph* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:GetGraph ``

## `` BlueprintGraphEditor:GetGraphEditor ``

возвращает новый UBlueprintGraphEditor для указанного графа — полезно для редактирования уже существующих графов

Результат — `` UBlueprintGraphEditor* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` UEdGraph* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:GetGraphEditor ``

## `` BlueprintGraphEditor:GetGraphEditorByName ``

возвращает новый UBlueprintGraphEditor для графа в InBlueprint с названием GraphName — полезно для редактирования уже существующих графов

Результат — `` UBlueprintGraphEditor* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UBlueprint* `` | — | — |
| `` GraphName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:GetGraphEditorByName ``

## `` BlueprintGraphEditor:GetLocalVariableDefaultValue ``

Возвращает значение по умолчанию локальной переменной; не задано, если переменная не найдена.

Результат — `` TOptional<FString> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalVariableName `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:GetLocalVariableDefaultValue ``

## `` BlueprintGraphEditor:GetLocalVariableType ``

Возвращает тип локальной переменной; не задано, если переменная не найдена.

Результат — `` TOptional<FEdGraphPinType> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalVariableName `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:GetLocalVariableType ``

## `` BlueprintGraphEditor:ListAllNodes ``

Перечисляет все узлы в графе

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutNodes `` | `` TArray<UK2Node*> `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListAllNodes ``

## `` BlueprintGraphEditor:ListAvailableNodes ``

Перечислить по именам все узлы, которые можно добавить в этот граф

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` TArray<FString> `` | out | — |
| `` ContextPins `` | `` TArray<FBlueprintGraphPin> `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListAvailableNodes ``

## `` BlueprintGraphEditor:ListCommentNodes ``

Возвращает все узлы комментариев в текущем графе.

Результат — `` TArray<UEdGraphNode_Comment*> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListCommentNodes ``

## `` BlueprintGraphEditor:ListComponentEvents ``

Возвращает названия всех привязываемых событий делегатов в указанном компоненте.

Результат — `` TArray<FName> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UActorComponent* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListComponentEvents ``

## `` BlueprintGraphEditor:ListLocalVariableNames ``

Перечисляет имена локальных переменных в функции.

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutLocalVariableNames `` | `` TArray<FString> `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListLocalVariableNames ``

## `` BlueprintGraphEditor:ListNodesOfClass ``

Перечисляет узлы типа, предоставленного вводом класса

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutNodes `` | `` TArray<UK2Node*> `` | out | — |
| `` Class `` | `` TSubclassOf<UK2Node> `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListNodesOfClass ``

## `` BlueprintGraphEditor:ListNodesWithErrors ``

Перечисляет узлы с сообщениями компилятора уровней EMessageSeverity::Error

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutNodes `` | `` TArray<UK2Node*> `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListNodesWithErrors ``

## `` BlueprintGraphEditor:ListNodesWithNotes ``

Перечисляет узлы с сообщениями компилятора уровней EMessageSeverity::Info

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutNodes `` | `` TArray<UK2Node*> `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListNodesWithNotes ``

## `` BlueprintGraphEditor:ListNodesWithWarnings ``

Перечисляет узлы с сообщениями компилятора уровней EMessageSeverity::Warning

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutNodes `` | `` TArray<UK2Node*> `` | out | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:ListNodesWithWarnings ``

## `` BlueprintGraphEditor:RemoveCommentNode ``

Удаляет узел комментария из текущего графа.

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CommentNode `` | `` UEdGraphNode_Comment* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveCommentNode ``

## `` BlueprintGraphEditor:RemoveGraphInputParameter ``

Удаляет входной параметр графа, указанный в InputName

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveGraphInputParameter ``

## `` BlueprintGraphEditor:RemoveGraphOutputParameter ``

Удаляет выходной параметр, указанные с помощью названия выхода, возвращает true, если имеется переменная и она удалена

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveGraphOutputParameter ``

## `` BlueprintGraphEditor:RemoveLocalVariable ``

Удаляет локальную переменную с соответствующим названием, возвращает true, если имеется переменная и она удалена

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveLocalVariable ``

## `` BlueprintGraphEditor:RemoveMemberVariable ``

Удаляет переменную составляющей с соответствующим названием, возвращает true, если имеется переменная и она удалена

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MemberName `` | `` FName `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveMemberVariable ``

## `` BlueprintGraphEditor:RemoveNodePin ``

Удаляет определённый контакт из узла, поддерживающего динамическое удаление контактов, например из узла Sequence,
узла Switch, коммутативного бинарного оператора (Add, Multiply) или узла Make Array.
Возвращает true в случае успеха, false, если тип узла не поддерживает удаление контактов или
контакт нельзя удалить (например, достигнуто минимальное количество контактов).

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UEdGraphNode* `` | — | — |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveNodePin ``

## `` BlueprintGraphEditor:RemoveNodes ``

Убирает (или удаляет) предоставленные узлы из текущего графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Nodes `` | `` TArray<UK2Node*> `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RemoveNodes ``

## `` BlueprintGraphEditor:RetargetNodeClass ``

Заменяет прописанную ссылку на класс узла с OldClass на NewClass и реконструирует
узел, чтобы его контакты отражали новый тип. Обрабатывает следующие типы узлов:
  - UK2Node_DynamicCast (TargetType)
  - UK2Node_CallFunction (FunctionReference)
  - UK2Node_Event (EventReference)
  - UK2Node_BaseMCDelegate (DelegateReference - охватывает все узлы многоадресного делегата)
Возвращает значение true, если узел был переназначен или уже ссылается на NewClass.
Возвращает значение false, если тип узла не поддерживается или его текущая ссылка на класс не соответствует OldClass.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UEdGraphNode* `` | — | — |
| `` OldClass `` | `` UClass* `` | — | — |
| `` NewClass `` | `` UClass* `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:RetargetNodeClass ``

## `` BlueprintGraphEditor:SetDeprecationMessageOnFunction ``

Задаёт сообщение об устаревании графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FText `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetDeprecationMessageOnFunction ``

## `` BlueprintGraphEditor:SetFunctionIsPrivate ``

Устанавливает частную видимость для графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetFunctionIsPrivate ``

## `` BlueprintGraphEditor:SetFunctionIsProtected ``

Устанавливает защищённую видимость для графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetFunctionIsProtected ``

## `` BlueprintGraphEditor:SetFunctionIsPublic ``

Устанавливает публичную видимость для графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetFunctionIsPublic ``

## `` BlueprintGraphEditor:SetIsCallInEditorFunction ``

Задаёт возможность вызова графа в редакторе

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bCallInEditor `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsCallInEditorFunction ``

## `` BlueprintGraphEditor:SetIsConstFunction ``

Задаёт флаг графа FUNC_Const

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsConst `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsConstFunction ``

## `` BlueprintGraphEditor:SetIsDeprecatedFunction ``

Задаёт устаревший статус для графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsDeprecated `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsDeprecatedFunction ``

## `` BlueprintGraphEditor:SetIsExecFunction ``

Задаёт флаг графа FUNC_Exec

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsExec `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsExecFunction ``

## `` BlueprintGraphEditor:SetIsPureFunction ``

Задаёт флаг графа FUNC_BlueprintPure

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsPure `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsPureFunction ``

## `` BlueprintGraphEditor:SetIsThreadSafeFunction ``

Задаёт статус безопасности потока графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsThreadSafe `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsThreadSafeFunction ``

## `` BlueprintGraphEditor:SetIsUnsafeDuringActorConstructionFunction ``

Задаёт статус безопасности сценария конструирования графа

Результат — `` void ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsUnsafeDuringActorConstruction `` | `` bool `` | — | `` true `` |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetIsUnsafeDuringActorConstructionFunction ``

## `` BlueprintGraphEditor:SetLocalVariableDefaultValue ``

Задать значение локальной переменной по умолчанию. Возвращает false, если операция завершается неудачей
либо потому, что значение недопустимо, либо если нет переменной с указанным именем.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalVariableName `` | `` FString `` | — | — |
| `` NewDefaultValue `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphEditor:SetLocalVariableDefaultValue ``

## `` BlueprintGraphPinLibrary:BreakPinLinks ``

Разрывает все связи, относящиеся к этому контакту

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:BreakPinLinks ``

## `` BlueprintGraphPinLibrary:BreakSinglePinLink ``

Разрывает связь между этим контактом и другим

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |
| `` Other `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:BreakSinglePinLink ``

## `` BlueprintGraphPinLibrary:CanCreateConnection ``

Возвращает true, если этот контакт можно соединить с другим. Выполнение соединения может привести к неявному созданию узлов преобразования.

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |
| `` Other `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:CanCreateConnection ``

## `` BlueprintGraphPinLibrary:GetOwningNode ``

Возвращает узел контакта

Результат — `` UK2Node* ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetOwningNode ``

## `` BlueprintGraphPinLibrary:GetPinDirection ``

Возвращает направление контакта (EGPD_Output или EGPD_Input)

Результат — `` TEnumAsByte<EEdGraphPinDirection> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetPinDirection ``

## `` BlueprintGraphPinLibrary:GetPinName ``

Возвращает название контакта низкого уровня

Результат — `` FName ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetPinName ``

## `` BlueprintGraphPinLibrary:GetPinType ``

Возвращает тип контакта, FEdGraphPinType в основном непрозрачен для
сценария, но может быть использован, например, для создания переменных одного типа

Результат — `` FEdGraphPinType ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetPinType ``

## `` BlueprintGraphPinLibrary:GetPinTypeAsJsonSchema ``

Возвращает закодированное в json-схеме описание типа контакта:

Результат — `` FString ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetPinTypeAsJsonSchema ``

## `` BlueprintGraphPinLibrary:GetPinTypeDisplayString ``

Возвращает строку, используемую для описания типа контакта в интерфейсе Blueprint

Результат — `` FText ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetPinTypeDisplayString ``

## `` BlueprintGraphPinLibrary:GetPinValue ``

Возвращает значение литерала, связанного с контактом. Пустая строка для контактов,
для которых ничего не задано или которые подключены к другому контакту:

Результат — `` FString ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:GetPinValue ``

## `` BlueprintGraphPinLibrary:IsSameNativePin ``

Поскольку эти объекты контактов являются прокси для базового нативного контакта, эту функцию
следует использовать, чтобы определить, ссылаются ли значения FBlueprintGraphPin на
один и тот же контакт узла

@return true, если контакт Other и этот контакт являются одним и тем же контактом

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |
| `` Other `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:IsSameNativePin ``

## `` BlueprintGraphPinLibrary:IsValid ``

@return true, если контакт имеет допустимый базовый контакт

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:IsValid ``

## `` BlueprintGraphPinLibrary:ListConnectedPins ``

Возвращает список контактов, к которым подключён этот контакт, обратите внимание, что эти объекты контактов являются
прокси, поэтому сравнение с другими объектами контактов должно выполняться через IsSameNativePin

Результат — `` TArray<FBlueprintGraphPin> ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:ListConnectedPins ``

## `` BlueprintGraphPinLibrary:SetPinValue ``

Задаёт литеральное значение, связанное с этим контактом, возвращая false, если значение недействительно

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:SetPinValue ``

## `` BlueprintGraphPinLibrary:TryCreateConnection ``

Пытается создать соединение между этим контактом и другим, возвращая false, если создание соединения недопустимо

Результат — `` bool ``.

Категория — Blueprint Editor.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pin `` | `` FBlueprintGraphPin `` | out, reference, const | — |
| `` Other `` | `` FBlueprintGraphPin `` | out, reference, const | — |

`` /Script/BlueprintEditorLibrary.BlueprintGraphPinLibrary:TryCreateConnection ``

