# MetasoundEngine

[Все модули](README.md)

## `` MetaSoundAssetSubsystem:FindAssetClassInfo ``

Возвращает информацию о классе указанного ресурса MetaSound. Пытается получить
информацию без загрузки ресурса, если его данные тегов актуальны; в противном случае ресурс загружается при включённой принудительной
загрузке (синхронно и с возможной задержкой).  Возвращает true, если ресурс найден, является MetaSound, и все данные
успешно извлечены; в противном случае — false.

Результат — `` bool ``.

Категория — Audio|MetaSound|Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPath `` | `` FTopLevelAssetPath `` | out, reference, const | — |
| `` OutDocInfo `` | `` FMetaSoundDocumentInfo `` | out | — |
| `` OutInterfaceInfo `` | `` FMetaSoundClassInterfaceInfo `` | out | — |
| `` bForceLoad `` | `` bool `` | — | `` true `` |

`` /Script/MetasoundEngine.MetaSoundAssetSubsystem:FindAssetClassInfo ``

## `` MetaSoundAssetSubsystem:FindReferencingAssetClassInfo ``

Возвращает информацию для всех ресурсов MetaSounds, ссылающихся на заданный MetaSound как на зависимость.  Возвращает только ресурсы на диске
(т. е. не внутри памяти, переходные MetaSound создаются API конструктора).  (необязательно) возвращает только ссылки, являющиеся
заготовки заданного MetaSound, если bOnlyPresets имеет значение true.

Результат — `` bool ``.

Категория — Audio|MetaSound|Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MetaSound `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | — | — |
| `` OutPaths `` | `` TArray<FTopLevelAssetPath> `` | out | — |
| `` OutDocInfo `` | `` TArray<FMetaSoundDocumentInfo> `` | out | — |
| `` OutInterfaceInfo `` | `` TArray<FMetaSoundClassInterfaceInfo> `` | out | — |
| `` bOnlyPresets `` | `` bool `` | — | `` false `` |
| `` bForceLoad `` | `` bool `` | — | `` true `` |

`` /Script/MetasoundEngine.MetaSoundAssetSubsystem:FindReferencingAssetClassInfo ``

## `` MetaSoundAssetSubsystem:ReassignClassName ``

Переназначает новое название класса для данного объекта MetaSound, делая недействительными все ссылки на данный ресурс MetaSound.

Результат — `` bool ``.

Категория — Audio|MetaSound|Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DocInterface `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | — | — |

`` /Script/MetasoundEngine.MetaSoundAssetSubsystem:ReassignClassName ``

## `` MetaSoundAssetSubsystem:RegisterAssetClassesInDirectories ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|MetaSound|Registration.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Directories `` | `` TArray<FMetaSoundAssetDirectory> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundAssetSubsystem:RegisterAssetClassesInDirectories ``

## `` MetaSoundAssetSubsystem:ReplaceReferencesInDirectory ``

Заменяет зависимости в MetaSound с заданными именем и версией класса другим MetaSound с заданными
именем и версией класса.  Может быть ресурсом или определяться кодом.  Вызывающий отвечает за проверку совместимости интерфейсов
двух классов (замена с классами несовместимых интерфейсов может привести к невозможности выполнения MetaSound).

Результат — `` bool ``.

Категория — Audio|MetaSound|Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDirectories `` | `` TArray<FMetaSoundAssetDirectory> `` | out, reference, const | — |
| `` OldClassName `` | `` FMetasoundFrontendClassName `` | out, reference, const | — |
| `` NewClassName `` | `` FMetasoundFrontendClassName `` | out, reference, const | — |
| `` OldVersion `` | `` FMetasoundFrontendVersionNumber `` | const | `` () `` |
| `` NewVersion `` | `` FMetasoundFrontendVersionNumber `` | const | `` () `` |

`` /Script/MetasoundEngine.MetaSoundAssetSubsystem:ReplaceReferencesInDirectory ``

## `` MetaSoundAssetSubsystem:UnregisterAssetClassesInDirectories ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|MetaSound|Registration.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Directories `` | `` TArray<FMetaSoundAssetDirectory> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundAssetSubsystem:UnregisterAssetClassesInDirectories ``

## `` MetaSoundBuilderBase:AddGraphInputNode ``

Добавляет входной узел графа с заданным названием DataType и устанавливает для входа графа значение по умолчанию.
Возвращает выходной обработчик нового выходного узла при его успешном создании или недопустимый обработчик в случае сбоя.

Результат — `` FMetaSoundBuilderNodeOutputHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` DataType `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FMetasoundFrontendLiteral `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` bIsConstructorInput `` | `` bool `` | — | `` false `` |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddGraphInputNode ``

## `` MetaSoundBuilderBase:AddGraphOutputNode ``

Добавляет входной узел графа с заданным названием DataType и устанавливает для входа выходного узла значение по умолчанию.
Возвращает выходной обработчик нового выходного узла при его успешном создании или недопустимый обработчик в случае сбоя.

Результат — `` FMetaSoundBuilderNodeInputHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` DataType `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FMetasoundFrontendLiteral `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` bIsConstructorOutput `` | `` bool `` | — | `` false `` |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddGraphOutputNode ``

## `` MetaSoundBuilderBase:AddGraphVariable ``

Добавляет узел переменных графа с заданным названием DataType и устанавливает для него значение по умолчанию.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` DataType `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FMetasoundFrontendLiteral `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddGraphVariable ``

## `` MetaSoundBuilderBase:AddGraphVariableGetDelayedNode ``

Добавляет узел переменных графа с заданным названием DataType и устанавливает для него значение по умолчанию.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddGraphVariableGetDelayedNode ``

## `` MetaSoundBuilderBase:AddGraphVariableGetNode ``

Добавляет узел переменных графа с заданным названием DataType и устанавливает для него значение по умолчанию.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddGraphVariableGetNode ``

## `` MetaSoundBuilderBase:AddGraphVariableSetNode ``

Добавляет узел переменных графа с заданным названием DataType и устанавливает для него значение по умолчанию.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddGraphVariableSetNode ``

## `` MetaSoundBuilderBase:AddInterface ``

Добавляет интерфейс, зарегистрированный с заданным названием, в граф, добавляя связанные входные и выходные узлы.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterfaceName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddInterface ``

## `` MetaSoundBuilderBase:AddNode ``

Добавляет узел к графу с помощью имеющегося ресурса MetaSound как его определяющего NodeClass.
При успешном выполнении возвращает созданному узлу дескриптор узла, при неудачном выполнении — недопустимый дескриптор.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeClass `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddNode ``

## `` MetaSoundBuilderBase:AddNodeByClassName ``

Добавляет узел, отсылающий самую последнюю версию исходного класса для заданного названия класса к документу.
При успешном выполнении возвращает созданному узлу дескриптор узла, при неудачном выполнении — недопустимый дескриптор.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClassName `` | `` FMetasoundFrontendClassName `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` MajorVersion `` | `` int32 `` | — | `` 1 `` |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:AddNodeByClassName ``

## `` MetaSoundBuilderBase:Build ``

В метаданных движка назначение этой функции не описано.

Результат — `` TScriptInterface<IMetaSoundDocumentInterface> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Parent `` | `` UObject* `` | — | — |
| `` Options `` | `` FMetaSoundBuilderOptions `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:Build ``

## `` MetaSoundBuilderBase:BuildAndOverwriteMetaSound ``

Копирует временную систему MetaSound с предоставленными параметрами конструктора, копирую базовую систему MetaSound,
которой управляет данный конструктор, и регистрируя её в реестре узлов MetaSound в качестве уникального имени.
Если для параметра "Применить уникальное название класса" установлено значение true, регистрирует MetaSound в реестре как новый класс, что приводит
к аннулированию существующих ссылок в других системах MetaSound. Не разрешается перезаписывать ресурс MetaSound,
можно только временную систему MetaSound (см. EditorSubsystem, где описан порядок перезаписи ресурсов в момент редактирования).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExistingMetaSound `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | — | — |
| `` bForceUniqueClassName `` | `` bool `` | — | `` false `` |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:BuildAndOverwriteMetaSound ``

## `` MetaSoundBuilderBase:BuildNewMetaSound ``

Создаёт временную систему MetaSound с предоставленными параметрами конструктора, копирую базовую систему MetaSound,
которой управляет данный конструктор, и регистрируя её в реестре узлов MetaSound в качестве уникального класса. Если
существующая система MetaSound присутствует с предоставленной NameBase, создаст объект с уникальным названием с заданной
NameBase в качестве префикса.

Результат — `` TScriptInterface<IMetaSoundDocumentInterface> ``.

Категория — Audio|MetaSound|Builder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NameBase `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:BuildNewMetaSound ``

## `` MetaSoundBuilderBase:ConnectNamedNodeOutputToGraphOutput ``

Соединяет именованный вывод данного узла с выводом блок-схемы по заданному дескриптору.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceNode `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` NodeOutputName `` | `` FName `` | out, reference, const | — |
| `` GraphOutput `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNamedNodeOutputToGraphOutput ``

## `` MetaSoundBuilderBase:ConnectNamedNodeOutputToNamedGraphOutput ``

Соединяет именованный вывод данного узла с выводом блок-схемы по заданному названию.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceNode `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` NodeOutputName `` | `` FName `` | out, reference, const | — |
| `` GraphOutputName `` | `` FName `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNamedNodeOutputToNamedGraphOutput ``

## `` MetaSoundBuilderBase:ConnectNodeInputToGraphInput ``

Соединяет вход данного узла с входом графа по заданному названию.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInputName `` | `` FName `` | — | — |
| `` NodeInputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNodeInputToGraphInput ``

## `` MetaSoundBuilderBase:ConnectNodeInputsToMatchingGraphInterfaceInputs ``

Соединяет входы заданного узла со всеми входами графа для общих интерфейсов, реализованных как в классе, на который ссылается узел, так и в графе MetaSound конструктора. Возвращает выходные данные подключённых узлов ввода.

Результат — `` TArray<FMetaSoundBuilderNodeOutputHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNodeInputsToMatchingGraphInterfaceInputs ``

## `` MetaSoundBuilderBase:ConnectNodeOutputToGraphOutput ``

Соединяет выход данного узла с выходом графа по заданному названию.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphOutputName `` | `` FName `` | — | — |
| `` NodeOutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNodeOutputToGraphOutput ``

## `` MetaSoundBuilderBase:ConnectNodeOutputsToMatchingGraphInterfaceOutputs ``

Соединяет выходы заданного узла со всеми выходами графа для общих интерфейсов, реализованных как в классе, на который ссылается узел, так и в графе MetaSound конструктора. Возвращает входные данные подключённых узлов вывода.

Результат — `` TArray<FMetaSoundBuilderNodeInputHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNodeOutputsToMatchingGraphInterfaceOutputs ``

## `` MetaSoundBuilderBase:ConnectNodes ``

Соединяет выход узла с входом узла. *НЕ* обеспечивает выявление петель из соображений производительности.  Обнаружение петель выполняется при регистрации класса при сборке или во время воспроизведения.
Возвращает "succeeded", если установлено соединение, "failed", если соединение уже существует со входом, типы данных не соответствуют или соединение не поддерживается из-за несовместимости типов доступа
(например, ввод конструктора с вводом, не относящимся к конструктору).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` NodeInputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNodes ``

## `` MetaSoundBuilderBase:ConnectNodesByInterfaceBindings ``

Соединяет два узла, используя заданные привязки интерфейса MetaSound, зарегистрированные в реестре интерфейса MetaSound.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromNodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` ToNodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConnectNodesByInterfaceBindings ``

## `` MetaSoundBuilderBase:ContainsNode ``

Возвращает информацию о том, существует узел или нет.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ContainsNode ``

## `` MetaSoundBuilderBase:ContainsNodeInput ``

Возвращает информацию о том, существует ввод узла или нет.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Input `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ContainsNodeInput ``

## `` MetaSoundBuilderBase:ContainsNodeOutput ``

Возвращает информацию о том, существует вывод узла или нет.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ContainsNodeOutput ``

## `` MetaSoundBuilderBase:ConvertFromPreset ``

Преобразует эти готовые настройки в полностью доступный элемент MetaSound; устанавливает результат как успешный в случае успешного преобразования и как неудачный, если преобразование не выполнено.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConvertFromPreset ``

## `` MetaSoundBuilderBase:ConvertToPreset ``

Преобразовать этот конструктор в готовую настройку с помощью указанного MetaSoundDocumentInterface как родительского элемента.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReferencedNodeClass `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ConvertToPreset ``

## `` MetaSoundBuilderBase:DisconnectNodeInput ``

Удаляет соединение с входом заданного узла. Возвращает успешный результат, если соединение было удалено, в противном случае возвращает сбой.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeInputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:DisconnectNodeInput ``

## `` MetaSoundBuilderBase:DisconnectNodeOutput ``

Удаляет все соединения с выходом заданного узла. Возвращает успешный результат, если все соединения были удалены, в противном случае возвращает сбой.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:DisconnectNodeOutput ``

## `` MetaSoundBuilderBase:DisconnectNodes ``

Отключает выход одного узла от входа другого. Возвращает успешный результат, если соединение было удалено, в противном случае возвращает сбой.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` NodeInputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:DisconnectNodes ``

## `` MetaSoundBuilderBase:DisconnectNodesByInterfaceBindings ``

Отключает два узла, используя заданные привязки интерфейса MetaSound, зарегистрированные в реестре интерфейса MetaSound. Возвращает успешный результат,
если все соединения были найдены и удалены, и сбой, если каких-либо соединений не было.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromNodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` ToNodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:DisconnectNodesByInterfaceBindings ``

## `` MetaSoundBuilderBase:FindGraphInputNode ``

Возвращает узел ввода графа по заданному имени, если он существует, или, если нет, то возвращает недействительный дескриптор.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` OutDataType `` | `` FName `` | out | — |
| `` NodeOutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindGraphInputNode ``

## `` MetaSoundBuilderBase:FindGraphOutputNode ``

Возвращает узел вывода графа по заданному имени, если он существует, или, если нет, то возвращает недействительный дескриптор.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` OutDataType `` | `` FName `` | out | — |
| `` NodeInputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindGraphOutputNode ``

## `` MetaSoundBuilderBase:FindInterfaceInputNodes ``

Возвращает входные узлы, связанные с заданным интерфейсом.

Результат — `` TArray<FMetaSoundNodeHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterfaceName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindInterfaceInputNodes ``

## `` MetaSoundBuilderBase:FindInterfaceOutputNodes ``

Возвращает выходные узлы, связанные с заданным интерфейсом.

Результат — `` TArray<FMetaSoundNodeHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterfaceName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindInterfaceOutputNodes ``

## `` MetaSoundBuilderBase:FindNodeClassVersion ``

Возвращает родительский узел выхода, если вход допустим, в противном случае возвращает недопустимый обработчик узла.

Результат — `` FMetasoundFrontendVersion ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeClassVersion ``

## `` MetaSoundBuilderBase:FindNodeInputByName ``

Возвращает узел ввода по заданному имени, если он существует, или, если нет, то возвращает недействительный дескриптор.

Результат — `` FMetaSoundBuilderNodeInputHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` InputName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeInputByName ``

## `` MetaSoundBuilderBase:FindNodeInputParent ``

Возвращает родительский узел входа, если вход допустим, в противном случае возвращает недопустимый обработчик узла.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeInputParent ``

## `` MetaSoundBuilderBase:FindNodeInputs ``

Возвращает все входы узлов.

Результат — `` TArray<FMetaSoundBuilderNodeInputHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeInputs ``

## `` MetaSoundBuilderBase:FindNodeInputsByDataType ``

Возвращает ввод узла по данному DataType (например, "Audio", "Trigger", "String", "Bool", "Float", "Int32" и т. д.).

Результат — `` TArray<FMetaSoundBuilderNodeInputHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` DataType `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeInputsByDataType ``

## `` MetaSoundBuilderBase:FindNodeOutputByName ``

Возвращает вывод узла по данному имени.

Результат — `` FMetaSoundBuilderNodeOutputHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutputName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeOutputByName ``

## `` MetaSoundBuilderBase:FindNodeOutputParent ``

Возвращает родительский узел выхода, если вход допустим, в противном случае возвращает недопустимый обработчик узла.

Результат — `` FMetaSoundNodeHandle ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeOutputParent ``

## `` MetaSoundBuilderBase:FindNodeOutputs ``

Возвращает все выходы узлов.

Результат — `` TArray<FMetaSoundBuilderNodeOutputHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeOutputs ``

## `` MetaSoundBuilderBase:FindNodeOutputsByDataType ``

Возвращает выводы узла по данному DataType (например, "Audio", "Trigger", "String", "Bool", "Float", "Int32" и т. д.).

Результат — `` TArray<FMetaSoundBuilderNodeOutputHandle> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` DataType `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:FindNodeOutputsByDataType ``

## `` MetaSoundBuilderBase:GetConfiguration ``

В метаданных движка назначение этой функции не описано.

Результат — `` FInstancedStruct ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetConfiguration ``

## `` MetaSoundBuilderBase:GetDocumentTemplate ``

Возвращает копию шаблона конструктора. Возвращает успешный результат, если для конструктора задан шаблон, и ошибку — если нет.

Результат — `` FInstancedStruct ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetDocumentTemplate ``

## `` MetaSoundBuilderBase:GetGraphInputDefault ``

Получает литеральное значение по умолчанию для входа графа.
 @param PageName      Если название страницы не указано или не найдено, будет использоваться текущая страница сборки конструктора (которую можно задать в редакторе MetaSound).

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` PageName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetGraphInputDefault ``

## `` MetaSoundBuilderBase:GetGraphInputNames ``

Получает имена всех входов графа.

Результат — `` TArray<FName> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetGraphInputNames ``

## `` MetaSoundBuilderBase:GetGraphOutputNames ``

Получает имена всех выходов графа.

Результат — `` TArray<FName> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetGraphOutputNames ``

## `` MetaSoundBuilderBase:GetGraphVariableDefault ``

Получает литеральное значение по умолчанию для переменной графа.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariableName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetGraphVariableDefault ``

## `` MetaSoundBuilderBase:GetMetaSound ``

Возвращает интерфейс в систему MetaSound, в которой действует конструктор.

Результат — `` TScriptInterface<IMetaSoundDocumentInterface> ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetMetaSound ``

## `` MetaSoundBuilderBase:GetNodeInputClassDefault ``

Возвращает значение литерала класса вводных данных узла, если таковое задано; в противном случае возникает ошибка, и возвращается значение литерала по умолчанию.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetNodeInputClassDefault ``

## `` MetaSoundBuilderBase:GetNodeInputData ``

Возвращает данные ввода узла, если они действительны (в том числе имя и тип данных).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` Name `` | `` FName `` | out | — |
| `` DataType `` | `` FName `` | out | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetNodeInputData ``

## `` MetaSoundBuilderBase:GetNodeInputDefault ``

Возвращает значение литерала вводных данных узла, если таковое задано на графе; в противном случае возникает ошибка, и возвращается значение литерала по умолчанию.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetNodeInputDefault ``

## `` MetaSoundBuilderBase:GetNodeInputIsConstructorPin ``

Указывает, является заданный ввод узла контактом конструктора или нет

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetNodeInputIsConstructorPin ``

## `` MetaSoundBuilderBase:GetNodeOutputData ``

Возвращает данные вывода узла, если они действительны (в том числе имя и тип данных).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` Name `` | `` FName `` | out | — |
| `` DataType `` | `` FName `` | out | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetNodeOutputData ``

## `` MetaSoundBuilderBase:GetNodeOutputIsConstructorPin ``

Возвращает значение, указывающее, что заданный вывод узла является контактом конструктора или нет

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetNodeOutputIsConstructorPin ``

## `` MetaSoundBuilderBase:GetReferencedPresetAsset ``

Вернуть родительский ресурс, на который ссылается этот конструктор готовых настроек. Возвращает nullptr, если конструктор не является готовыми настройками.

Результат — `` UObject* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetReferencedPresetAsset ``

## `` MetaSoundBuilderBase:GetRootGraphClassName ``

Возвращает имя класса графа ресурса MetaSound (используется реестром классов узла MetaSound)

Результат — `` FMetasoundFrontendClassName ``.

Категория — Audio|MetaSound|Builder|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEngine.MetaSoundBuilderBase:GetRootGraphClassName ``

## `` MetaSoundBuilderBase:InterfaceIsDeclared ``

Возвращает статус декларирования указанного интерфейса.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterfaceName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:InterfaceIsDeclared ``

## `` MetaSoundBuilderBase:IsPreset ``

Возвращает значение, указывающее, является ли это готовыми настройками.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEngine.MetaSoundBuilderBase:IsPreset ``

## `` MetaSoundBuilderBase:NodeInputIsConnected ``

Возвращает статус наличия соединений у указанного входа узла.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:NodeInputIsConnected ``

## `` MetaSoundBuilderBase:NodeOutputIsConnected ``

Возвращает статус соединения заданного выхода узла.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:NodeOutputIsConnected ``

## `` MetaSoundBuilderBase:NodesAreConnected ``

Возвращает статус соединения входа и выхода указанного узла.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputHandle `` | `` FMetaSoundBuilderNodeOutputHandle `` | out, reference, const | — |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:NodesAreConnected ``

## `` MetaSoundBuilderBase:RemoveGraphInput ``

Удаляет ввод из всех просмотренных графов, если он есть, и выдаёт результат "Успешно", если удаление завершено, или "Ошибка", если нет.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveGraphInput ``

## `` MetaSoundBuilderBase:RemoveGraphInputDefault ``

Удаляет буквальное значение по умолчанию ввода графика, если оно установлено, возвращая значение к значению класса по умолчанию
@param PageName Если название страницы не указано или не найдено, будет использован текущая страница сборки конструктора (которую можно задать в редакторе MetaSound).
Возвращает успешный результат, если значение было удалено, в противном случае — false (т. е. не было задано изначально).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` PageName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveGraphInputDefault ``

## `` MetaSoundBuilderBase:RemoveGraphOutput ``

Удаляет вывод из всех просмотренных графов, если он есть, и выдаёт результат "Успешно", если удаление завершено, или "Ошибка", если нет.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveGraphOutput ``

## `` MetaSoundBuilderBase:RemoveGraphVariable ``

Удаляет переменную графа из текущего графа сборки, если она есть, и выдаёт результат "Успешно", если удаление завершено, или "Ошибка", если нет.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveGraphVariable ``

## `` MetaSoundBuilderBase:RemoveInterface ``

Удаляет интерфейс с заданным названием из MetaSound сборщика. Удаляет все входы
и выходы графа, связанные с заданным интерфейсом и их соответствующими соединениями (если они есть).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterfaceName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveInterface ``

## `` MetaSoundBuilderBase:RemoveNode ``

Удаляет узел и все связанные с ним соединения из текущего графа сборки. (Расширенные) Если требуется, при успешном удалении узла можно удалить неиспользуемые зависимости
из внутреннего списка зависимостей.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeHandle `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` bRemoveUnusedDependencies `` | `` bool `` | — | `` true `` |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveNode ``

## `` MetaSoundBuilderBase:RemoveNodeInputDefault ``

Удаляет литеральное значение ввода узла по умолчанию, если таковое установлено, возвращая значение к значению класса узла по умолчанию.
Возвращает успешный результат, если значение было удалено, в противном случае — false (т. е. не было задано изначально).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveNodeInputDefault ``

## `` MetaSoundBuilderBase:RemoveUnusedDependencies ``

Удаляет из документа зависимости, на которые узлы больше не ссылаются

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MetasoundEngine.MetaSoundBuilderBase:RemoveUnusedDependencies ``

## `` MetaSoundBuilderBase:ResetGraphInputDefaults ``

Удаляет литеральные значения ввода по умолчанию для всех страниц, если они заданы, возвращая значение по умолчанию для класса
Возвращает успешный результат, если значения сброшены, в противном случае — false (т. е. не были заданы изначально).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:ResetGraphInputDefaults ``

## `` MetaSoundBuilderBase:SetConfiguration ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Configuration `` | `` FInstancedStruct `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetConfiguration ``

## `` MetaSoundBuilderBase:SetGraphInputAccessType ``

Отсоединяет соответствующие узлы шаблона ввода заданного графа и задаёт для ввода графа AccessType, если он не соответствует текущему AccessType.
Завершается успешно в случае успешного изменения AccessType, или если текущий AccessType ввода уже совпадает с заданным AccessType.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` AccessType `` | `` EMetasoundFrontendVertexAccessType `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphInputAccessType ``

## `` MetaSoundBuilderBase:SetGraphInputDataType ``

Отсоединяет соответствующие узлы шаблона ввода заданного графа и задаёт для ввода графа DataType, если он не соответствует текущему DataType.
Завершается успешно в случае успешного изменения DataType, или если текущий DataType ввода уже совпадает с заданным DataType.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` DataType `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphInputDataType ``

## `` MetaSoundBuilderBase:SetGraphInputDefault ``

Устанавливает значение узла ввода по умолчанию, переопределяя значение по умолчанию, предоставленное связанным графом, если граф является заготовкой.
@param PageName      Если название страницы не указано или не найдено, будет использоваться текущая страница сборки конструктора (которую можно задать в редакторе MetaSound).

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` PageName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphInputDefault ``

## `` MetaSoundBuilderBase:SetGraphInputName ``

Устанавливает новое название заданного ввода графика.
Результат будет успешным, если название было успешно изменено или новое название совпадает со старым; если заданное название ввода не существует, это приведёт к ошибке.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputName `` | `` FName `` | — | — |
| `` NewName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphInputName ``

## `` MetaSoundBuilderBase:SetGraphOutputAccessType ``

Отсоединяет соответствующие узлы шаблона вывода заданного графа и задаёт для вывода графа AccessType, если он не соответствует текущему AccessType.
Завершается успешно в случае успешного изменения AccessType, или если текущий AccessType вывода уже совпадает с заданным AccessType.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` AccessType `` | `` EMetasoundFrontendVertexAccessType `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphOutputAccessType ``

## `` MetaSoundBuilderBase:SetGraphOutputDataType ``

Отсоединяет соответствующие узлы шаблона вывода заданного графа и задаёт для вывода графа DataType, если он не соответствует текущему DataType.
Завершается успешно в случае успешного изменения DataType, или если текущий DataType вывода уже совпадает с заданным DataType.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` DataType `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphOutputDataType ``

## `` MetaSoundBuilderBase:SetGraphOutputName ``

Устанавливает новое название заданного вывода графика.
Результат будет успешным, если название было успешно изменено или новое название совпадает со старым; если заданное название вывода не существует, это приведёт к ошибке.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` NewName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetGraphOutputName ``

## `` MetaSoundBuilderBase:SetNodeInputDefault ``

Устанавливает значение входа узла по умолчанию (используется, если у входа данного узла нет соединения)

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeInputHandle `` | `` FMetaSoundBuilderNodeInputHandle `` | out, reference, const | — |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetNodeInputDefault ``

## `` MetaSoundBuilderBase:SetTemplate ``

Задаёт шаблон указанного конструктора и сразу настраивает MetaSound.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Configuration `` | `` FInstancedStruct `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderBase:SetTemplate ``

## `` MetaSoundBuilderSubsystem:CreateBoolArrayMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<bool> `` | out, reference, const | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateBoolArrayMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateBoolMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` bool `` | — | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateBoolMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateFloatArrayMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<float> `` | out, reference, const | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateFloatArrayMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateFloatMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` float `` | — | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateFloatMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateIntArrayMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<int32> `` | out, reference, const | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateIntArrayMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateIntMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` int32 `` | — | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateIntMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateMetaSoundLiteralFromParam ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param `` | `` FAudioParameter `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateMetaSoundLiteralFromParam ``

## `` MetaSoundBuilderSubsystem:CreateObjectArrayMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateObjectArrayMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateObjectMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` UObject* `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateObjectMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreatePatchBuilder ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMetaSoundPatchBuilder* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreatePatchBuilder ``

## `` MetaSoundBuilderSubsystem:CreatePatchPresetBuilder ``

Создаёт сборщик, воздействующий на сгенерированный UObject временной готовой настройки системы MetaSound. Завершается ошибкой, если система MetaSound, на которую имеется ссылка, не является UMetaSoundPatch.

Результат — `` UMetaSoundPatchBuilder* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` ReferencedPatchClass `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreatePatchPresetBuilder ``

## `` MetaSoundBuilderSubsystem:CreateSourceBuilder ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMetaSoundSourceBuilder* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` OnPlayNodeOutput `` | `` FMetaSoundBuilderNodeOutputHandle `` | out | — |
| `` OnFinishedNodeInput `` | `` FMetaSoundBuilderNodeInputHandle `` | out | — |
| `` AudioOutNodeInputs `` | `` TArray<FMetaSoundBuilderNodeInputHandle> `` | out | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` OutputFormat `` | `` EMetaSoundOutputAudioFormat `` | — | `` Mono `` |
| `` bIsOneShot `` | `` bool `` | — | `` true `` |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateSourceBuilder ``

## `` MetaSoundBuilderSubsystem:CreateSourcePresetBuilder ``

Создаёт сборщик, воздействующий на сгенерированный UObject временной готовой настройки системы MetaSound. Завершается ошибкой, если система MetaSound, на которую имеется ссылка, не является UMetaSoundSource.

Результат — `` UMetaSoundSourceBuilder* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` ReferencedSourceClass `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateSourcePresetBuilder ``

## `` MetaSoundBuilderSubsystem:CreateStringArrayMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<FString> `` | out, reference, const | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateStringArrayMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:CreateStringMetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FString `` | — | — |
| `` DataType `` | `` FName `` | out | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:CreateStringMetaSoundLiteral ``

## `` MetaSoundBuilderSubsystem:FindBuilder ``

Возвращает конструктор, зарегистрированный вручную в подсистеме конструктора MetaSound с заданным пользовательским названием (если он был зарегистрирован ранее).

Результат — `` UMetaSoundBuilderBase* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:FindBuilder ``

## `` MetaSoundBuilderSubsystem:FindBuilderOfDocument ``

Возвращает конструктор, связанный с заданным MetaSound, если он существует (в виде временного объекта или ресурса).

Результат — `` UMetaSoundBuilderBase* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetaSound `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:FindBuilderOfDocument ``

## `` MetaSoundBuilderSubsystem:FindParentBuilderOfPreset ``

Возвращает конструктор, связанный с указанным родительским элементов заготовки MetaSound. Если для bFollowPresetChain установлено значение true, продолжает перемещаться по цепочке готовых настроек для возврата наивысшего родительского элемента без готовых настроек.
Возвращает nullptr, если указанная система MetaSound не представляет собой готовые настройки либо если родительский конструктор ещё не зарегистрирован.

Результат — `` UMetaSoundBuilderBase* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetaSoundPreset `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | — | — |
| `` bFollowPresetChain `` | `` bool `` | — | `` true `` |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:FindParentBuilderOfPreset ``

## `` MetaSoundBuilderSubsystem:FindPatchBuilder ``

Возвращает конструктор коммутаторов, зарегистрированный вручную в подсистеме конструктора MetaSound с предоставленным пользовательским названием (если регистрация уже была выполнена).

Результат — `` UMetaSoundPatchBuilder* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:FindPatchBuilder ``

## `` MetaSoundBuilderSubsystem:FindSourceBuilder ``

Возвращает исходный конструктор, зарегистрированный вручную в подсистеме конструктора MetaSound с заданным пользовательским названием (если он был зарегистрирован ранее).

Результат — `` UMetaSoundSourceBuilder* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:FindSourceBuilder ``

## `` MetaSoundBuilderSubsystem:IsInterfaceRegistered ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInterfaceName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:IsInterfaceRegistered ``

## `` MetaSoundBuilderSubsystem:RegisterBuilder ``

Добавляет конструктор в реестр подсистемы для присвоения ему постоянного статуса и обеспечения простого доступа к нему со стороны различных систем или схем Blueprint

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:RegisterBuilder ``

## `` MetaSoundBuilderSubsystem:RegisterPatchBuilder ``

Добавляет конструктор в реестр подсистемы для присвоения ему постоянного статуса и обеспечения простого доступа к нему со стороны различных систем или схем Blueprint

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` Builder `` | `` UMetaSoundPatchBuilder* `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:RegisterPatchBuilder ``

## `` MetaSoundBuilderSubsystem:RegisterSourceBuilder ``

Добавляет конструктор в реестр подсистемы для присвоения ему постоянного статуса и обеспечения простого доступа к нему со стороны различных систем или схем Blueprint

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |
| `` Builder `` | `` UMetaSoundSourceBuilder* `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:RegisterSourceBuilder ``

## `` MetaSoundBuilderSubsystem:SetTargetPage ``

Задаёт целевую страницу для всех графов и входов MetaSound по умолчанию для перерасчёта.
Если целевая страница не реализована (или не оптимизирована во время сборки в среде выполнения) для активной платформы,
используется порядок оптимизированных страниц (см. "Настройки страницы"), откатываясь к индексу более низкого уровня — упорядоченная страница,
реализованная в ресурсе MetaSound. Если индекс для отката не найден, используются графы/входы по умолчанию.

Результат — `` bool ``.

Категория — Audio|MetaSound|Pages.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PageName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:SetTargetPage ``

## `` MetaSoundBuilderSubsystem:UnregisterBuilder ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:UnregisterBuilder ``

## `` MetaSoundBuilderSubsystem:UnregisterPatchBuilder ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:UnregisterPatchBuilder ``

## `` MetaSoundBuilderSubsystem:UnregisterSourceBuilder ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BuilderName `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundBuilderSubsystem:UnregisterSourceBuilder ``

## `` MetaSoundCacheSubsystem:PrecacheMetaSound ``

Создаёт запрошенное количество операторов MetaSound (асинхронно) и помещает их в пул для воспроизведения.
      (Если эти операторы будут ещё недоступны при попытке воспроизвести MetaSound, то они будут созданы независимо от этого запроса).

Результат — `` void ``.

Категория — MetaSound.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetaSound `` | `` UMetaSoundSource* `` | — | — |
| `` InNumInstances `` | `` int32 `` | — | `` 1 `` |

`` /Script/MetasoundEngine.MetaSoundCacheSubsystem:PrecacheMetaSound ``

## `` MetaSoundCacheSubsystem:RemoveCachedOperatorsForMetaSound ``

Очистить пул операторов от всех операторов, связанных с заданным MetaSound.

Результат — `` void ``.

Категория — MetaSound.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetaSound `` | `` UMetaSoundSource* `` | — | — |

`` /Script/MetasoundEngine.MetaSoundCacheSubsystem:RemoveCachedOperatorsForMetaSound ``

## `` MetaSoundCacheSubsystem:TouchOrPrecacheMetaSound ``

аналогично PrecacheMetaSound, с тем отличием, что кэшированные операторы перемещаются наверх, а не создаются заново;
      те операторы, которые не удастся переместить наверх, будут созданы.
      (например, если в кэше уже есть 2 оператора и кол-во экземпляров равно 4, будут созданы ещё 2, а существующие 2 переместятся в кэше наверх)

Результат — `` void ``.

Категория — MetaSound.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetaSound `` | `` UMetaSoundSource* `` | — | — |
| `` InNumInstances `` | `` int32 `` | — | `` 1 `` |

`` /Script/MetasoundEngine.MetaSoundCacheSubsystem:TouchOrPrecacheMetaSound ``

## `` MetaSoundOutputSubsystem:UnwatchOutput ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioComponent `` | `` UAudioComponent* `` | — | — |
| `` OutputName `` | `` FName `` | — | — |
| `` OnOutputValueChanged `` | `` FOnMetasoundOutputValueChanged `` | out, reference, const | — |
| `` AnalyzerName `` | `` FName `` | — | `` None `` |
| `` AnalyzerOutputName `` | `` FName `` | — | `` None `` |

`` /Script/MetasoundEngine.MetaSoundOutputSubsystem:UnwatchOutput ``

## `` MetaSoundOutputSubsystem:WatchOutput ``

Наблюдать за выходом MetaSound, который воспроизводится на указанном звуковом компоненте.

@param AudioComponent - Звуковой компонент.
@param OutputName - Указанное пользователем название выхода в MetaSound.
@param OnOutputValueChanged - Событие, инициируемое при изменении выходного значения.
@param AnalyzerName - (опция) Название анализатора для использования с выходом, по умолчанию установлен сквозной проход.
@param AnalyzerOutputName - (опция) Название выхода анализатора, за которым необходимо наблюдать. По умолчанию установлен сквозной проход выхода.
@returns Возвращает true, если настройка наблюдения выполнена успешно, в противном случае false.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioComponent `` | `` UAudioComponent* `` | — | — |
| `` OutputName `` | `` FName `` | — | — |
| `` OnOutputValueChanged `` | `` FOnMetasoundOutputValueChanged `` | out, reference, const | — |
| `` AnalyzerName `` | `` FName `` | — | `` None `` |
| `` AnalyzerOutputName `` | `` FName `` | — | `` None `` |

`` /Script/MetasoundEngine.MetaSoundOutputSubsystem:WatchOutput ``

## `` MetaSoundQualityHelper:GetQualityNames ``

Возвращает список настроек качества для представления в поле со списком

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Static, Public.

`` /Script/MetasoundEngine.MetaSoundQualityHelper:GetQualityNames ``

## `` MetaSoundSettings:GetPageNames ``

Возвращает массив названий страниц. Может использоваться для представления в поле со списком. Пример:
UPROPERTY(… meta=(GetOptions="MetasoundEngine.MetaSoundSettings.GetPageNames"))
FName Страница;

Результат — `` TArray<FName> ``.

Флаги — Final, RequiredAPI, Native, Static, Public, EditorOnly.

`` /Script/MetasoundEngine.MetaSoundSettings:GetPageNames ``

## `` MetaSoundSettings:GetQualityNames ``

Возвращает массив названий настройки качества. Может использоваться для представления в поле со списком. Пример:
UPROPERTY(… meta=(GetOptions="MetasoundEngine.MetaSoundSettings.GetQualityNames"))
FName QualitySetting;

Результат — `` TArray<FName> ``.

Флаги — Final, RequiredAPI, Native, Static, Public, EditorOnly.

`` /Script/MetasoundEngine.MetaSoundSettings:GetQualityNames ``

## `` MetaSoundSourceBuilder:Audition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Parent `` | `` UObject* `` | — | — |
| `` AudioComponent `` | `` UAudioComponent* `` | — | — |
| `` OnCreateGenerator `` | `` FOnCreateAuditionGeneratorHandleDelegate `` | — | — |
| `` bLiveUpdatesEnabled `` | `` bool `` | — | `` false `` |

`` /Script/MetasoundEngine.MetaSoundSourceBuilder:Audition ``

## `` MetaSoundSourceBuilder:GetLiveUpdatesEnabled ``

Возвращает информацию о том, включены ли обновления в реальном времени как на глобальном уровне (через консольную переменную), так и на последнем созданном звуке этого конструктора, который всё ещё может воспроизводиться.

Результат — `` bool ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEngine.MetaSoundSourceBuilder:GetLiveUpdatesEnabled ``

## `` MetaSoundSourceBuilder:SetBlockRateOverride ``

Устанавливает переопределение частоты блока MetaSound

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlockRate `` | `` float `` | — | — |

`` /Script/MetasoundEngine.MetaSoundSourceBuilder:SetBlockRateOverride ``

## `` MetaSoundSourceBuilder:SetFormat ``

Задаёт формат выходного аудио для источника

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputFormat `` | `` EMetaSoundOutputAudioFormat `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetaSoundSourceBuilder:SetFormat ``

## `` MetaSoundSourceBuilder:SetQuality ``

Устанавливает уровень качества MetaSound

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Quality `` | `` FName `` | — | — |

`` /Script/MetasoundEngine.MetaSoundSourceBuilder:SetQuality ``

## `` MetaSoundSourceBuilder:SetSampleRateOverride ``

Устанавливает переопределение частоты дискретизации MetaSound

Результат — `` void ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SampleRate `` | `` int32 `` | — | — |

`` /Script/MetasoundEngine.MetaSoundSourceBuilder:SetSampleRateOverride ``

## `` MetasoundFrontendLiteralBlueprintAccess:Conv_MetaSoundLiteralToString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Utilities|String.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:Conv_MetaSoundLiteralToString ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateBoolArrayMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного массива логических значений.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<bool> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateBoolArrayMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateBoolMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного логического значения.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` bool `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateBoolMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateFloatArrayMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного массива значений с плавающей запятой.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateFloatArrayMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateFloatMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного значения с плавающей запятой.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` float `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateFloatMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateIntArrayMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного массива целочисленных значений.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateIntArrayMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateIntMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного целочисленного значения.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` int32 `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateIntMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromAudioParameter ``

Создаёт литеральное значение MetaSound на основе указанного параметра аудио.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAudioParameter `` | `` FAudioParameter `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromAudioParameter ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromBoolean ``

Создаёт литеральное значение MetaSound на основе указанного логического значения.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoolean `` | `` bool `` | const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromBoolean ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromBooleanArray ``

Создаёт литеральное значение MetaSound на основе указанного массива логических значений.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBooleanArray `` | `` TArray<bool> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromBooleanArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromFloat ``

Создаёт литеральное значение MetaSound на основе указанного значения с плавающей запятой.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFloat `` | `` float `` | const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromFloat ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromFloatArray ``

Создаёт литеральное значение MetaSound на основе указанного массива значений с плавающей запятой.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFloatArray `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromFloatArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromInteger ``

Создаёт литеральное значение MetaSound на основе указанного целочисленного значения.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInteger `` | `` int32 `` | const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromInteger ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromIntegerArray ``

Создаёт литеральное значение MetaSound на основе указанного массива целочисленных значений.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIntegerArray `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromIntegerArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromObject ``

Создаёт литеральное значение MetaSound на основе указанного объекта.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UObject* `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromObject ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromObjectArray ``

Создаёт литеральное значение MetaSound на основе указанного массива объектов.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObjectArray `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromObjectArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromParam ``

Создаёт литеральное значение MetaSound на основе указанного параметра аудио.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param `` | `` FAudioParameter `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromParam ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromString ``

Создаёт литеральное значение MetaSound на основе указанной строки.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InString `` | `` FString `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromString ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromStringArray ``

Создаёт литеральное значение MetaSound на основе указанного массива строк.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStringArray `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateMetaSoundLiteralFromStringArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateObjectArrayMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного массива объектов.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateObjectArrayMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateObjectMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного объекта.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` UObject* `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateObjectMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateStringArrayMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанного массива строк.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateStringArrayMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:CreateStringMetaSoundLiteral ``

Создаёт литеральное значение MetaSound на основе указанной строки.

Результат — `` FMetasoundFrontendLiteral ``.

Категория — Audio|MetaSound|Create Literal.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FString `` | — | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:CreateStringMetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:EqualEqual_MetaSoundLiteral ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Audio|MetaSound.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LiteralA `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` LiteralB `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:EqualEqual_MetaSoundLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetBoolArrayValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде массива логических значений. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` TArray<bool> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetBoolArrayValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetBoolValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде логического значения. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` bool ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetBoolValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetFloatArrayValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде массива значений с плавающей запятой. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` TArray<float> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetFloatArrayValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetFloatValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде значения с плавающей запятой. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` float ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetFloatValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetIntArrayValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде массива целочисленных значений. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` TArray<int32> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetIntArrayValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetIntValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде целочисленного значения. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` int32 ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetIntValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsBool ``

Возвращает значение указанного литерала MetaSound в виде логического значения. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` bool ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsBool ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsBoolArray ``

Возвращает значение указанного литерала MetaSound в виде массива логических значений. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` TArray<bool> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsBoolArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsFloat ``

Возвращает значение указанного литерала MetaSound в виде значения с плавающей запятой. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` float ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsFloat ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsFloatArray ``

Возвращает значение указанного литерала MetaSound в виде массива значений с плавающей запятой. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` TArray<float> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsFloatArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsInteger ``

Возвращает значение указанного литерала MetaSound в виде целочисленного значения. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` int32 ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsInteger ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsIntegerArray ``

Возвращает значение указанного литерала MetaSound в виде массива целочисленных значений. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` TArray<int32> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsIntegerArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsObject ``

Возвращает значение указанного литерала MetaSound в виде объекта. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` UObject* ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsObject ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsObjectArray ``

Возвращает значение указанного литерала MetaSound в виде массива объектов. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` TArray<UObject*> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsObjectArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsString ``

Возвращает значение указанного литерала MetaSound в виде строки. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` FString ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsString ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsStringArray ``

Возвращает значение указанного литерала MetaSound в виде массива строк. Регистрирует предупреждение, если значение не удаётся получить.

Результат — `` TArray<FString> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLiteral `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetMetaSoundLiteralAsStringArray ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetObjectArrayValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде массива объектов. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` TArray<UObject*> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetObjectArrayValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetObjectValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде объекта. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` UObject* ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetObjectValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetStringArrayValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде массива строк. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` TArray<FString> ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetStringArrayValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetStringValueFromLiteral ``

Возвращает значение указанного литерала MetaSound в виде строки. Отдельно отмечает успех и неудачу в выводе выполнения.

Результат — `` FString ``.

Категория — Audio|MetaSound|Get Literal As.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetStringValueFromLiteral ``

## `` MetasoundFrontendLiteralBlueprintAccess:GetType ``

В метаданных движка назначение этой функции не описано.

Результат — `` EMetasoundFrontendLiteralType ``.

Категория — Audio|MetaSound.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Literal `` | `` FMetasoundFrontendLiteral `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundFrontendLiteralBlueprintAccess:GetType ``

## `` MetasoundGeneratorHandle:ApplyParameterPack ``

Создаёт копию предоставленного пакета параметров и передаёт её в MetaSoundGenerator
для асинхронной обработки. ТАКЖЕ кэширует эту копию, так что, когда AudioComponent
виртуализируется, пакет параметров отправляется снова, если элемент AudioComponent
"не виртуализирован".

Результат — `` bool ``.

Категория — MetaSoundParameterPack.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pack `` | `` UMetasoundParameterPack* `` | — | — |

`` /Script/MetasoundEngine.MetasoundGeneratorHandle:ApplyParameterPack ``

## `` MetasoundGeneratorHandle:CreateMetaSoundGeneratorHandle ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMetasoundGeneratorHandle* ``.

Категория — MetaSound.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnComponent `` | `` UAudioComponent* `` | — | — |

`` /Script/MetasoundEngine.MetasoundGeneratorHandle:CreateMetaSoundGeneratorHandle ``

## `` MetasoundGeneratorHandle:EnableRuntimeRenderTiming ``

Включить профилирование отрисовки MetaSound для этого экземпляра воспроизведения. 
Необходимо вызвать этот параметр перед вызовом "GetRuntimeCPUCoreUtilization" (ниже), в противном случае просто
вернётся значение 0,0 для использования ядра.

Результат — `` void ``.

Категория — MetaSoundPerf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enable `` | `` bool `` | — | — |

`` /Script/MetasoundEngine.MetasoundGeneratorHandle:EnableRuntimeRenderTiming ``

## `` MetasoundGeneratorHandle:GetCPUCoreUtilization ``

Получить нагрузку на ЦП как "долю в режиме реального времени", используемую для отрисовки MetaSound.
ПРИМЕЧАНИЕ: в ресурсе MetasoundSource функция EnableRenderTiming ДОЛЖНА быть вызвана
до запуска MetaSound!

Результат — `` double ``.

Категория — MetaSoundPerf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEngine.MetasoundGeneratorHandle:GetCPUCoreUtilization ``

## `` MetasoundGeneratorHandle:UpdateWatchers ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MetaSoundOutput.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/MetasoundEngine.MetasoundGeneratorHandle:UpdateWatchers ``

## `` MetasoundGeneratorHandle:WatchOutput ``

Наблюдать за значением на выходе.

@param OutputName — Указанное пользователем название выхода в MetaSound.
@param OnOutputValueChanged — Событие, инициируемое при изменении выходного значения.
@param AnalyzerName — (опция) Название анализатора для использования с выходом, по умолчанию установлен сквозной проход.
@param AnalyzerOutputName — (опция) Название выхода анализатора, за которым необходимо наблюдать. По умолчанию установлен сквозной проход выхода.
@returns Возвращает true, если настройка наблюдения выполнена успешно, в противном случае false.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` OnOutputValueChanged `` | `` FOnMetasoundOutputValueChanged `` | out, reference, const | — |
| `` AnalyzerName `` | `` FName `` | — | `` None `` |
| `` AnalyzerOutputName `` | `` FName `` | — | `` None `` |

`` /Script/MetasoundEngine.MetasoundGeneratorHandle:WatchOutput ``

## `` MetasoundOutputBlueprintAccess:GetBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |
| `` Success `` | `` bool `` | out | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:GetBool ``

## `` MetasoundOutputBlueprintAccess:GetFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |
| `` Success `` | `` bool `` | out | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:GetFloat ``

## `` MetasoundOutputBlueprintAccess:GetInt32 ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |
| `` Success `` | `` bool `` | out | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:GetInt32 ``

## `` MetasoundOutputBlueprintAccess:GetString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |
| `` Success `` | `` bool `` | out | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:GetString ``

## `` MetasoundOutputBlueprintAccess:GetTimeSeconds ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |
| `` Success `` | `` bool `` | out | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:GetTimeSeconds ``

## `` MetasoundOutputBlueprintAccess:IsBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:IsBool ``

## `` MetasoundOutputBlueprintAccess:IsFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:IsFloat ``

## `` MetasoundOutputBlueprintAccess:IsInt32 ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:IsInt32 ``

## `` MetasoundOutputBlueprintAccess:IsString ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:IsString ``

## `` MetasoundOutputBlueprintAccess:IsTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — MetaSoundOutput.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.MetasoundOutputBlueprintAccess:IsTime ``

## `` OnCreateAuditionGeneratorHandleDelegate__DelegateSignature ``

namespace Metasound::Engine

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GeneratorHandle `` | `` UMetasoundGeneratorHandle* `` | — | — |

`` /Script/MetasoundEngine.OnCreateAuditionGeneratorHandleDelegate__DelegateSignature ``

## `` OnMetasoundOutputValueChangedMulticast__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.OnMetasoundOutputValueChangedMulticast__DelegateSignature ``

## `` OnMetasoundOutputValueChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputName `` | `` FName `` | — | — |
| `` Output `` | `` FMetaSoundOutput `` | out, reference, const | — |

`` /Script/MetasoundEngine.OnMetasoundOutputValueChanged__DelegateSignature ``

