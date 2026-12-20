# ToolsetRegistry

[Все модули](README.md)

## `` AgentSkill:GeneratePrompt ``

Генерирует окончательный текст команды для навыка агента.

`` /Script/ToolsetRegistry.AgentSkill:GeneratePrompt ``

## `` AgentSkillToolset:CreateSkill ``

Создаёт новый AgentSkill.
Этот метод следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param FolderPath Папка, в которой будет создаваться навык. например, /Game/Skills/.
@param AssetName Название создаваемого навыка, например MySkill.
@param Description Краткое описание навыка.
@param Details Подробная информация об использовании навыка.
@return Путь к созданному классу навыка. Пусто в случае ошибки.

`` /Script/ToolsetRegistry.AgentSkillToolset:CreateSkill ``

## `` AgentSkillToolset:GetSkills ``

Возвращает подробную информацию о конкретном наборе AgentSkills.
@param SkillPaths Список путей к AgentSkills для получения.
@return Словарь, где ключ — это путь навыка, а значение — подробная информация.

`` /Script/ToolsetRegistry.AgentSkillToolset:GetSkills ``

## `` AgentSkillToolset:ListSkills ``

Получает сводку всех AgentSkills в проекте.
@return Словарь, где ключ — это путь навыка, а значение — описание.

`` /Script/ToolsetRegistry.AgentSkillToolset:ListSkills ``

## `` AgentSkillToolset:UpdateSkill ``

Обновляет существующий навык агента.
Следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param SkillPath Полный путь к изменяемому навыку, т. е. /Game/Skills/MySkill.MySkill_C.
@param Description Краткое описание навыка.
@param Details Подробная информация об использовании навыка.
@return True, если навык был обновлён.

`` /Script/ToolsetRegistry.AgentSkillToolset:UpdateSkill ``

## `` FakeErrorProneToolset:BuggyTool ``

Метод, который вызывает ошибки.

`` /Script/ToolsetRegistry.FakeErrorProneToolset:BuggyTool ``

## `` FakeToolset:SimpleInternalMethod ``

UFunction, помеченная как AIIgnore; не следует помечать как инструмент.

`` /Script/ToolsetRegistry.FakeToolset:SimpleInternalMethod ``

## `` FakeToolset:SimpleNoReturnTool ``

Простой инструмент, который ничего не делает и ничего не возвращает.

`` /Script/ToolsetRegistry.FakeToolset:SimpleNoReturnTool ``

## `` FakeToolset:SimpleTool ``

Простой инструмент, который ничего не делает.

`` /Script/ToolsetRegistry.FakeToolset:SimpleTool ``

## `` FakeToolsetWithArrayParams:ToolWithArrays ``

Метод с некоторыми параметрами со значениями TArray.

`` /Script/ToolsetRegistry.FakeToolsetWithArrayParams:ToolWithArrays ``

## `` FakeToolsetWithDefaultParams:ToolWithDefaults ``

Метод с некоторыми параметрами, имеющими значения по умолчанию.

`` /Script/ToolsetRegistry.FakeToolsetWithDefaultParams:ToolWithDefaults ``

## `` FakeToolsetWithInvalidUFunctions:NonStaticFunction ``

Нестатичная функция

`` /Script/ToolsetRegistry.FakeToolsetWithInvalidUFunctions:NonStaticFunction ``

## `` FakeToolsetWithInvalidUFunctions:SimplePrivateTool ``

Закрытый метод AICallable UFunction; следует пометить как инструмент.

`` /Script/ToolsetRegistry.FakeToolsetWithInvalidUFunctions:SimplePrivateTool ``

## `` FakeToolsetWithInvalidUFunctions:UntaggedFunction ``

Ufunction без тега

`` /Script/ToolsetRegistry.FakeToolsetWithInvalidUFunctions:UntaggedFunction ``

## `` FakeToolsetWithMapParams:ToolWithMaps ``

Метод с некоторыми параметрами со значениями TMap.

`` /Script/ToolsetRegistry.FakeToolsetWithMapParams:ToolWithMaps ``

## `` FakeToolsetWithSetParams:ToolWithSets ``

Метод с некоторыми параметрами, имеющими значения TSet.

`` /Script/ToolsetRegistry.FakeToolsetWithSetParams:ToolWithSets ``

## `` FakeToolsetWithVersionOverride:SimpleTool ``

Метод AICallable; следует пометить как инструмент.

`` /Script/ToolsetRegistry.FakeToolsetWithVersionOverride:SimpleTool ``

## `` PythonTestRunner:Create ``

Создать средство запуска тестов.

@param BaseName Базовое название тестового случая (например, My.Tests), которое будет использоваться в качестве префикса
  для всех названий тестовых случаев Python в представлении автоматизации тестирования.
@param SearchOptions Опции, используемые для обнаружения тестовых случаев Python.
@param TimeoutInSeconds Время ожидания выполнения каждого тестового случая.

@returns Экземпляр этого объекта, который содержит ссылку на FPythonAutomationTest.

Предназначено для использования из Python для регистрации набора тестов unittest Python в 
средстве запуска тестов Unreal.

Например, следующий код при вызове из файла `init_unreal.py` плагина будет регистрировать
тесты из пакета foo.bar.tests как тесты в `MyPackage.Magic`:

@code{.py}
import unreal
from foo.bar import tests

# Важно хранить ссылку на средство запуска тестов в глобальной области, чтобы предотвратить его сборку мусора
# при создании экземпляра из сценария init_unreal.py.
tests._test_runner = unreal.PythonTestRunner.create(
  \'MyPackage.Magic\',
  unreal.PythonTestRunnerSearchOptions(root_module=tests.__package__))
@endcode

`` /Script/ToolsetRegistry.PythonTestRunner:Create ``

## `` PythonTestRunner:GetLastTestResult ``

Получить результат теста.

@param TestId Идентификатор теста Python для запроса.

@return Последний результат теста.

`` /Script/ToolsetRegistry.PythonTestRunner:GetLastTestResult ``

## `` PythonTestRunner:GetTests ``

Обнаружить тесты.

@returns Идентификаторы тестов, обнаруженные этим средством запуска.

`` /Script/ToolsetRegistry.PythonTestRunner:GetTests ``

## `` PythonTestRunner:RunTest ``

Запустить тест.

@param TestId Идентификатор теста Python для запуска. Это должен быть идентификатор теста, возвращаемый
   функцией GetTests().

`` /Script/ToolsetRegistry.PythonTestRunner:RunTest ``

## `` ToolCallAsyncResult:BroadcastOnCompletedIfComplete ``

Передать в трансляцию подписчикам делегата OnCompleted, если результат уже завершён.

*Должен* вызываться после подписки на OnCompleted, чтобы гарантировать получение
уведомления событием, когда результат уже завершён.

@returns true, если результат завершён, в противном случае — false.

@примечание Это потокобезопасно, OnCompleted всегда будет сигнализировать в основном потоке.

@remark В идеале мы бы переопределили методы подписки для делегата OnCompleted
и уведомляли подписчиков там, но, к сожалению, это невозможно.

`` /Script/ToolsetRegistry.ToolCallAsyncResult:BroadcastOnCompletedIfComplete ``

## `` ToolCallAsyncResult:GetValueAsJsonString ``

Получить представление значения в формате JSON. Если связанный вызов инструмента не завершён или произошла
ошибка, возвращается пустая строка.

`` /Script/ToolsetRegistry.ToolCallAsyncResult:GetValueAsJsonString ``

## `` ToolCallAsyncResult:SetError ``

Завершить этот результат с ошибкой и уведомить слушателей о событии завершения.

@returns True, если результат завершён с ошибкой, в противном случае — false.

@note Это безопасно для потоков, свойство Error всегда будет обновляться, а событие завершения
будет сигнализироваться в основном потоке.

`` /Script/ToolsetRegistry.ToolCallAsyncResult:SetError ``

## `` ToolCallAsyncResultFutureHandler:OnCompleted ``

Обрабатывает завершение результата.

`` /Script/ToolsetRegistry.ToolCallAsyncResultFutureHandler:OnCompleted ``

## `` ToolCallAsyncResultImage:SetValue ``

Задать результат.

`` /Script/ToolsetRegistry.ToolCallAsyncResultImage:SetValue ``

## `` ToolCallAsyncResultReturnPropertyTest:Broken ``

Неисправная асинхронная функция, которая не возвращает экземпляр результата.

`` /Script/ToolsetRegistry.ToolCallAsyncResultReturnPropertyTest:Broken ``

## `` ToolCallAsyncResultReturnPropertyTest:SlowError ``

Асинхронная функция, которая возвращает результат, приводящий к ошибке.

`` /Script/ToolsetRegistry.ToolCallAsyncResultReturnPropertyTest:SlowError ``

## `` ToolCallAsyncResultReturnPropertyTest:SlowGreeting ``

Асинхронная функция, которая возвращает результат, преобразуемый в приветствие.

`` /Script/ToolsetRegistry.ToolCallAsyncResultReturnPropertyTest:SlowGreeting ``

## `` ToolCallAsyncResultString:SetValue ``

Задать результат.

`` /Script/ToolsetRegistry.ToolCallAsyncResultString:SetValue ``

## `` ToolCallAsyncResultVoid:SetCompleted ``

Завершить этот результат без значения и уведомить слушателей со событии завершения.

`` /Script/ToolsetRegistry.ToolCallAsyncResultVoid:SetCompleted ``

## `` ToolCallExceptionHandlerTestScope:CallFunctionInternal ``

Вызывает FunctionToCall, если задано.

`` /Script/ToolsetRegistry.ToolCallExceptionHandlerTestScope:CallFunctionInternal ``

## `` ToolsetLibrary:GetActiveUndoCount ``

Возвращает количество записей, которые можно отменить в глобальном стеке отмены
(длина очереди минус количество отмен, т. е. записи выше точки разделения повтора).

Создание снимка состояния вокруг пары BeginTransaction/EndTransaction позволяет
методу вызова определить, действительно
ли пара зафиксировала запись: переходная транзакция (без изменений UObject)
автоматически отбрасывается UTransBuffer::End, не изменяя счётчик.

@return Количество активных операций отмены или 0, если буфер
        транзакций редактора недоступен (например, нет GEditor).

`` /Script/ToolsetRegistry.ToolsetLibrary:GetActiveUndoCount ``

## `` ToolsetLibrary:GetDerivedClasses ``

Возвращает список подклассов, производных от класса.
Использует реестр ресурсов для поиска нативных подклассов и подклассов Blueprint.
@param BaseClass Класс, из которого нужно получить подклассы.
@return Список нативных классов и классов Blueprint, производных от базового класса.

`` /Script/ToolsetRegistry.ToolsetLibrary:GetDerivedClasses ``

## `` ToolsetLibrary:GetDerivedStructs ``

Возвращает список подструктур, производных от структуры.
Перебирает все загруженные объекты UScriptStruct для поиска соответствующих подструктур.
@param BaseStruct Структура, из которой нужно получить подструктуры.
@return Список загруженных структур, производных от базовой структуры.

`` /Script/ToolsetRegistry.ToolsetLibrary:GetDerivedStructs ``

## `` ToolsetLibrary:GetObjectProperties ``

Возвращает значения запрошенных свойств.
@param Object Объект, из которого извлекаются свойства.
@param PropertyNames Имена извлекаемых свойств.
@return Строка в формате JSON, которая содержит значения запрошенных свойств.

`` /Script/ToolsetRegistry.ToolsetLibrary:GetObjectProperties ``

## `` ToolsetLibrary:ListStructProperties ``

Возвращает свойства структуры в виде JSON Schema.
По умолчанию возвращает только видимые пользователю свойства (доступные из Blueprint).

ПРЕДУПРЕЖДЕНИЕ: bUserVisiblePropertiesOnly=false обходит всю фильтрацию видимости и возвращает
все неустаревшие свойства структуры. Используйте это только тогда, когда уверены, что должны быть
раскрыты все свойства структуры. Например, структуры строк DataTable, где каждое поле является
столбцом данных независимо от флагов видимости в Blueprint.

@param Struct Структура, из которой нужно извлечь свойства.
@param bUserVisiblePropertiesOnly Если true (по умолчанию), включаются только свойства, доступные из
Blueprint. Если false, возвращаются все неустаревшие свойства.
@return Строка в формате JSON Schema, описывающая свойства.

`` /Script/ToolsetRegistry.ToolsetLibrary:ListStructProperties ``

## `` ToolsetLibrary:SetObjectProperties ``

Устанавливает значения определённых свойств в объекте.

Семантика частичной записи: записи НЕ являются транзакционными. Свойства одного уровня,
JSON которых перерассчитывается без ошибок, фиксируются, даже если другие свойства (или другие ключи JSON в пределах вложенной структуры)
выдают ошибку. Если возвращается значение false, это означает, что не удалось установить
как минимум одно свойство; это не означает, что объект не изменился. Методы вызова, для которых требуются либо все, либо ничего
Семантика должна заключать вызов в транзакцию и откатываться в случае отсутствия результата.

Пример: передача {"name": "ok", "doesNotExist": 0} в структуру возвращает значение false, вызывает
ошибку сценария с названием "doesNotExist" И оставляет для "name" значение "ok". То же относится к
неизвестным ключам внутри вложенных структур, которые выводятся через тот же путь ошибки.

@param Object Изменяемый объект.
@param PropertiesJson Названия и значения свойств в строке формата JSON.
@param BypassContainerCheck Если значение "Да", обнаружение изменения размера контейнера пропускается и
       каждое свойство генерирует обычный ValueSet. Используйте его только в том случае, если вы знаете, что объект
       может обрабатывать изменения ValueSet верхнего уровня, а не ожидает
       отдельных событий ArrayAdd/ArrayRemove/ArrayClear при изменении размера контейнеров.
@return True, если все свойства были успешно заданы. Значение false указывает
        на как минимум одну ошибку; объект может уже содержать частичные записи из свойств того же уровня.

`` /Script/ToolsetRegistry.ToolsetLibrary:SetObjectProperties ``

## `` ToolsetLibrary:UndoTransaction ``

Отменяет последнюю транзакцию в глобальном стеке отмены.

Дополнение к BeginTransaction / EndTransaction / 
CancelTransaction из UKismetSystemLibrary: эти функции начинают и завершают транзакции, но
не выполняют сам откат. CancelTransaction только удаляет
запись из стека отмены без применения обратной операции, поэтому
любые изменения, внесённые частичной транзакцией в UObject, сохраняются. Используется в
programmatic.execute_tool_script для отката сценариев, которые завершились с ошибкой
на полпути.

@param bCanRedo Если true, отменённая транзакция остаётся в стеке повтора.
       Если false (по умолчанию), она полностью удаляется,
 так что откатившийся сценарий не оставляет следов в истории отмены.
@return True, если транзакция была отменена; false, если отменять нечего
 или редактор находится в состоянии, не позволяющем выполнить отмену (например, при сохранении пакета,
 работе сборщика мусора или отсутствии GEditor).

`` /Script/ToolsetRegistry.ToolsetLibrary:UndoTransaction ``

## `` ToolsetRegistry:ExecuteTool ``

Выполняет зарегистрированный инструмент по заданному набору инструментов и названию инструмента, как если бы он выполнялся
ИИ-ассистентом. В случае успеха значением результата будет строка JSON, содержащая возвращаемое значение
инструмента. Если произойдёт сбой, результат будет содержать ошибку.

`` /Script/ToolsetRegistry.ToolsetRegistry:ExecuteTool ``

## `` ToolsetRegistry:GetAllToolsetJsonSchemas ``

Получить схемы JSON для всех зарегистрированных наборов инструментов.

`` /Script/ToolsetRegistry.ToolsetRegistry:GetAllToolsetJsonSchemas ``

## `` ToolsetRegistry:GetToolsetJsonSchema ``

Получить JSON-схему набора инструментов для класса набора инструментов.
Предназначено для использования во время тестирования.

`` /Script/ToolsetRegistry.ToolsetRegistry:GetToolsetJsonSchema ``

## `` ToolsetRegistry:IsAvailable ``

Доступен ли реестр набора инструментов.
Например, вернёт значение false, если редактор недоступен.

`` /Script/ToolsetRegistry.ToolsetRegistry:IsAvailable ``

## `` ToolsetRegistry:IsToolsetClassRegistered ``

Возвращает значение, указывающее, зарегистрирован ли уже класс набора инструментов.

`` /Script/ToolsetRegistry.ToolsetRegistry:IsToolsetClassRegistered ``

## `` ToolsetRegistry:IsToolsetRegistered ``

Возвращает значение, указывающее, зарегистрирован ли уже набор инструментов по имени.

`` /Script/ToolsetRegistry.ToolsetRegistry:IsToolsetRegistered ``

## `` ToolsetRegistry:RegisterToolsetClass ``

Зарегистрировать класс библиотеки функций Blueprint в качестве набора инструментов.

`` /Script/ToolsetRegistry.ToolsetRegistry:RegisterToolsetClass ``

## `` ToolsetRegistry:UnregisterToolsetClass ``

Отменить регистрацию класса библиотеки функций схемы как набора инструментов.

`` /Script/ToolsetRegistry.ToolsetRegistry:UnregisterToolsetClass ``

