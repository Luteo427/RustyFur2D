# DataflowAgent

[Все модули](README.md)

## `` DataflowAgentToolset:AddCommentBox ``

Добавляет поле для комментария вокруг указанных узлов.

@param Graph — ресурс Dataflow, к которому добавляется комментарий
@param Nodes — список EdNodes, которые нужно окружить полем для комментария
@param Comment — текст для отображения в поле для комментария
@param Color — цвет фона поля для комментария (по умолчанию белый)
@return Строка идентификатора созданного узла комментария или пустая строка в случае неудачи

`` /Script/DataflowAgent.DataflowAgentToolset:AddCommentBox ``

## `` DataflowAgentToolset:AddNode ``

Добавляет узел заданного типа в граф Dataflow.

@param Graph      - Ресурс Dataflow, в который добавляется узел
@param TypeName   - Название типа узла (например, "FAddFloatsDataflowNode")
@param NodeName   - Уникальное название узла в этом графе
@param JsonParams - Необязательный объект JSON переопределений свойств (например, {"Value": 3.14})
@param X          - Положение по оси X в редакторе графов (по умолчанию 0, обычная ширина узла ~200)
@param Y          - Положение по оси Y в редакторе графов (по умолчанию 0, обычная высота узла ~100)
@return Возвращает только что созданный UDataflowEdNode или nullptr в случае неудачи

`` /Script/DataflowAgent.DataflowAgentToolset:AddNode ``

## `` DataflowAgentToolset:AddVariable ``

Добавляет новую переменную в этот граф Dataflow.

Поддерживаемые строки типа:
  Примитивы: "Bool", "Int32", "Int64", "Float", "Double", "Name", "String"
  Структуры: название UScriptStruct с префиксом "F" или без него
               например, "Vector", "FVector", "Transform", "FTransform", "Rotator", "LinearColor"
  Объекты    : "Object:<ClassName>", где ClassName имеет или не имеет префикс "U"/"A"
               например, "Object:StaticMesh", "Object:USkeletalMesh"

@param Graph - Ресурс Dataflow для изменения
@param Name  - Уникальное название новой переменной
@param Type  - Строка типа, как описано выше
@return true в случае успеха, false, если переменная уже существует или тип не может быть разрешён

`` /Script/DataflowAgent.DataflowAgentToolset:AddVariable ``

## `` DataflowAgentToolset:AssignDataflowTemplate ``

Назначает шаблон Dataflow существующему Dataflow-совместимому ресурсу, дублируя
граф шаблона и встраивая его. Заменяет любой существующий встроенный граф.

@param Asset - Целевой ресурс (должен реализовывать IDataflowInstanceInterface)
@param TemplateId - Идентификатор шаблона, возвращаемый ListDataflowTemplatesForAssetClass.
                    Передайте пустую строку, чтобы назначить новый пустой граф.
@return true в случае успеха, false в случае ошибки

`` /Script/DataflowAgent.DataflowAgentToolset:AssignDataflowTemplate ``

## `` DataflowAgentToolset:ConnectNodePins ``

Подключает выходной контакт одного узла к входному контакту другого.

@param FromNode — исходный EdNode
@param FromPin — название выходного контакта на исходном узле
@param ToNode — целевой EdNode
@param ToPin — название входного контакта на целевом узле
@return true в случае успеха, false в случае неудачи

`` /Script/DataflowAgent.DataflowAgentToolset:ConnectNodePins ``

## `` DataflowAgentToolset:CreateDataflowCompatibleAsset ``

Создаёт новый Dataflow-совместимый ресурс, например ChaosClothAsset, GeometryCollection,
FleshAsset, GroomAsset, с пустым встроенным графом Dataflow.

@param ClassName - Название класса ресурса с префиксом "U"/"A" или без него
 (например, "ChaosClothAsset" или "UChaosClothAsset")
@param Name - Название нового ресурса
@param Path - Путь к папке Content, в которой должен быть создан ресурс. По умолчанию используется "/Game/Dataflow"
@return Полный путь к созданному ресурсу или пустая строка в случае ошибки

`` /Script/DataflowAgent.DataflowAgentToolset:CreateDataflowCompatibleAsset ``

## `` DataflowAgentToolset:CreateDataflowCompatibleAssetFromTemplate ``

Создаёт новый Dataflow-совместимый ресурс и за один шаг инициализирует его встроенный граф Dataflow
из зарегистрированного шаблона.

@param ClassName - Название класса ресурса с префиксом "U"/"A" или без него
@param Name - Название нового ресурса
@param Path - Путь к папке Content
@param TemplateId - Идентификатор шаблона, возвращаемый ListDataflowTemplatesForAssetClass.
                    Передайте пустую строку, чтобы создать ресурс с пустым встроенным графом
 (эквивалентно CreateDataflowCompatibleAsset).
@return Полный путь к созданному ресурсу или пустая строка в случае ошибки

`` /Script/DataflowAgent.DataflowAgentToolset:CreateDataflowCompatibleAssetFromTemplate ``

## `` DataflowAgentToolset:CreateGraph ``

Создаёт новый сохранённый ресурс графа потока данных.

@param Name - имя нового ресурса Dataflow (например, "DF_Simulation")
@param Path —- путь к папке контента, где должен быть создан ресурс. По умолчанию используется "/Game/Dataflow"
@return Полный путь к ресурсу созданного графа или пустая строка в случае неудачи

`` /Script/DataflowAgent.DataflowAgentToolset:CreateGraph ``

## `` DataflowAgentToolset:DisconnectNodePins ``

Удаляет соединение между двумя контактами узла.

@param FromNode — исходный EdNode
@param FromPin — название выходного контакта на исходном узле
@param ToNode — целевой EdNode
@param ToPin — название входного контакта на целевом узле

`` /Script/DataflowAgent.DataflowAgentToolset:DisconnectNodePins ``

## `` DataflowAgentToolset:GetGraphStructure ``

Возвращает полную структуру графа потока данных, включая все узлы и соединения.

@param Graph — ресурс потока данных для проверки
@return Строка JSON со структурой графа (узлы + соединения) или сообщение об ошибке в случае неудачи

`` /Script/DataflowAgent.DataflowAgentToolset:GetGraphStructure ``

## `` DataflowAgentToolset:GetNodeInfo ``

Возвращает информацию об узле в виде объекта JSON (имя, тип, положение, контакты).

@param Node — запрашиваемый EdNode
@return Строка JSON с информацией об узле или сообщение об ошибке при сбое

`` /Script/DataflowAgent.DataflowAgentToolset:GetNodeInfo ``

## `` DataflowAgentToolset:GetNodeTypeSchema ``

Возвращает схему для типа узла Dataflow, включая его контакты ввода/вывода
и редактируемые параметры UPROPERTY.

@param TypeName - Название типа узла (например, "FAddFloatsDataflowNode")
@return Объект JSON с названием, категорией, подсказкой, inputPins, outputPins и свойствами

`` /Script/DataflowAgent.DataflowAgentToolset:GetNodeTypeSchema ``

## `` DataflowAgentToolset:ListDataflowCompatibleAssetTypes ``

Возвращает список JSON всех UClass, которые могут содержать встроенный граф Dataflow
(т. е. реализуют IDataflowInstanceInterface). Каждая запись содержит поля "className",
"displayName" и "modulePath".

Используйте значение "className" как входное значение для CreateDataflowCompatibleAsset или
ListDataflowTemplatesForAssetClass.

@return Массив JSON дескрипторов совместимых типов ресурсов

`` /Script/DataflowAgent.DataflowAgentToolset:ListDataflowCompatibleAssetTypes ``

## `` DataflowAgentToolset:ListDataflowTemplatesForAssetClass ``

Возвращает список JSON шаблонов Dataflow, зарегистрированных для указанного класса ресурса.
Шаблоны, зарегистрированные для родительских классов, тоже включаются (обход иерархии классов).

@param ClassName - Название класса ресурса с префиксом "U"/"A" или без него
@param bIncludeBlank - Если true, включить вариант "Blank" (пустой граф) в начало
@return Массив JSON объектов `{ "templateId", "displayName", "tooltip" }`.
        "templateId" является непрозрачным значением — передайте его обратно в AssignDataflowTemplate или
 CreateDataflowCompatibleAssetFromTemplate.

`` /Script/DataflowAgent.DataflowAgentToolset:ListDataflowTemplatesForAssetClass ``

## `` DataflowAgentToolset:ListNodeTypes ``

Возвращает список в формате JSON всех зарегистрированных типов узлов Dataflow.

@param bCommonOnly — Если true, возвращаются только неустаревшие неэкспериментальные узлы. По умолчанию имеет значение true.
@return Массив JSON с названиями типов узлов

`` /Script/DataflowAgent.DataflowAgentToolset:ListNodeTypes ``

## `` DataflowAgentToolset:ListVariables ``

Возвращает все переменные, определённые на графе Dataflow, в виде массива в формате JSON.
Каждая запись содержит поля "name", "type" и "value".

@param Graph — Ресурс Dataflow для проверки
@return Массив дескрипторов переменных в формате JSON или пустая строка в случае ошибки

`` /Script/DataflowAgent.DataflowAgentToolset:ListVariables ``

## `` DataflowAgentToolset:RemoveCommentBox ``

Удаляет узел блока комментариев из графа.

@param Graph     - Ресурс потока данных, содержащий комментарий
@param CommentId - Строка ГУИД узла, возвращаемая с помощью добавления поля комментария

`` /Script/DataflowAgent.DataflowAgentToolset:RemoveCommentBox ``

## `` DataflowAgentToolset:RemoveNode ``

Удаляет узел и все его соединения из графа потока данных.

@param Graph - Ресурс потока данных, содержащий узел
@param Node - Изменяемый узел для удаления

`` /Script/DataflowAgent.DataflowAgentToolset:RemoveNode ``

## `` DataflowAgentToolset:RemoveVariable ``

Удаляет переменную из графа потока данных.

@param Graph - Ресурс потока данных для изменения
@param Name - Имя удаляемой переменной

`` /Script/DataflowAgent.DataflowAgentToolset:RemoveVariable ``

## `` DataflowAgentToolset:RepositionNode ``

Перемещает узел в новую позицию в редакторе графов.

@param Node - Перемещаемый узел редактора
@param X    - Новая позиция по оси X
@param Y    - Новая позиция по оси Y

`` /Script/DataflowAgent.DataflowAgentToolset:RepositionNode ``

## `` DataflowAgentToolset:SetVariable ``

Задаёт значение существующей переменной, используя её сериализованное строковое представление.
Формат зависит от типа переменной (например, "3,14" для значения с плавающей запятой, "true" для логического значения,
"42" для целого числа, "MyName" для FName).

@param Graph - Ресурс потока данных для изменения
@param Name - Название устанавливаемой переменной
@param Value - Сериализованное строковое значение для назначения
@return True при успешном завершении, false, если переменная не найдена или значение не может быть проанализировано

`` /Script/DataflowAgent.DataflowAgentToolset:SetVariable ``

## `` DataflowAgentToolset:UpdateNode ``

Обновляет редактируемые свойства уже имеющегося узла через JSON.

@param Node       - Изменяемый узел
@param JsonParams - Объект JSON переопределений свойств (к примеру, {"Value": 3.14})

`` /Script/DataflowAgent.DataflowAgentToolset:UpdateNode ``

