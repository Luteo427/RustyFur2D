# NiagaraToolsets

[Все модули](README.md)

## `` NiagaraToolset_Assets:FindNiagaraScripts ``

Выполняет поиск ресурсов UNiagaraScript, соответствующих заданным фильтрам.

Считывает фильтруемые метаданные исключительно из тегов реестра ресурсов — вызов LoadObject не требуется.

Теги отражают открытую (опубликованную) версию версионированных сценариев; этой
функции не требуется фильтр версий, и нет способа обнаружить
неопубликованные версии через реестр ресурсов.

@param FolderPath Папка, в которой будет производиться поиск. Передайте пустую строку, чтобы выполнить поиск по всему проекту.
@param Name Если строка не пуста, возвращаются только те ресурсы, имя которых содержит эту подстроку (без учёта регистра).
@param Usages Если не пусто, возвращаются только те ресурсы, у которых Usage совпадает с одним из перечисленных значений. Пустой массив = разрешены все типы использования.
@param Visibilities Если не пусто, возвращаются только те ресурсы, у которых LibraryVisibility совпадает с одним из перечисленных значений. Пустой массив по умолчанию соответствует {Library} опции "Открыто" в интерфейсе редактора. Для отображения сценариев со статусом Unexposed или Hidden требуется явное переопределение.
@param ModuleUsageBitmask Если не равно нулю, ограничивает результаты сценариями модулей, у которых ModuleUsageBitmask имеет хотя бы один общий бит с этим аргументом (любое совпадение). Сценарии, не являющиеся модулями, исключаются, если это значение не равно нулю. Передайте 0, чтобы отключить фильтрацию по битовой маске.
@param bRecursive Выполнять поиск в подпапках. Игнорируется, если FolderPath пуст (сканирование всего проекта всегда выполняется в полном объёме).
@param bIncludeDeprecated Если false (по умолчанию), ресурсы, у которых для открытой версии bDeprecated=true, исключаются. Передавайте true только в том случае, если вызывающей стороне явно требуется отобразить устаревшие ресурсы (например, при поиске канонической замены для известного устаревшего модуля).
@return Массив записей AssetData для соответствующих сценариев. Используйте GetNiagaraScriptDigest для декодирования метаданных тегов в любой строке.

`` /Script/NiagaraToolsets.NiagaraToolset_Assets:FindNiagaraScripts ``

## `` NiagaraToolset_Assets:GetAssetDiscoveryInfo ``

Возвращает группы обнаружения ресурсов, настроенные для проекта.
Каждая группа описывает назначение каталога контента и пути к нему.

@return Настроенные группы обнаружения ресурсов или пустой массив, если они не заданы в NiagaraToolsetsSettings.

`` /Script/NiagaraToolsets.NiagaraToolset_Assets:GetAssetDiscoveryInfo ``

## `` NiagaraToolset_Assets:GetNiagaraScriptDigest ``

Возвращает декодированные метаданные тегов реестра ресурсов для ресурса сценария Niagara.

Ищет ресурс по пути к объекту в реестре ресурсов и считывает его теги;
вызов LoadObject не выполняется. Возвращаемые поля отражают открытую (опубликованную)
версию, если сценарий использует версионирование FVersionedNiagaraScriptData; реестр
никогда не содержит метаданных неопубликованных версий.

@param ObjectPath Полный путь к объекту сценария (например, "/Niagara/Modules/Spawn/Initialize Particle.Initialize Particle").
@return Декодированный дайджест. Если путь недопустим или не указывает на UNiagaraScript, возникает ошибка и возвращается дайджест с инициализацией по умолчанию.

`` /Script/NiagaraToolsets.NiagaraToolset_Assets:GetNiagaraScriptDigest ``

## `` NiagaraToolset_Blueprint:ConstructNiagaraBPWrapperFromComponent ``

Создаёт оболочку актора схемы из компонента Niagara.
При этом создаётся новый актор схемы и сохраняются все значения свойств компонента и переопределения пользовательских переменных.

Соглашение об именовании: NS_MyEffect -> B_MyEffect

@param NewAssetPath Полный путь к новому ресурсу схемы (предпочтительно тот же каталог, что и у системы)
@param Component Компонент Niagara с настроенными свойствами и переопределениями, которые необходимо сохранить
@param ParentClass Родительский класс актора для схемы (например, AActor)
@return Возвращает вновь созданный ресурс актора схемы

`` /Script/NiagaraToolsets.NiagaraToolset_Blueprint:ConstructNiagaraBPWrapperFromComponent ``

## `` NiagaraToolset_Blueprint:ConstructNiagaraBPWrapperFromSystem ``

Создаёт оболочку актора схемы на основе системы Niagara.
При этом создаётся новый актор схемы с компонентом Niagara, настроенным на использование указанной системы.

Соглашение об именовании: NS_MyEffect -> B_MyEffect

@param NewAssetPath Полный путь к новому ресурсу схемы (предпочтительно тот же каталог, что и у системы)
@param System Система Niagara для обёртывания в схеме
@param ParentClass Родительский класс актора для схемы (например, AActor)
@return Новый ресурс актора схемы

`` /Script/NiagaraToolsets.NiagaraToolset_Blueprint:ConstructNiagaraBPWrapperFromSystem ``

## `` NiagaraToolset_Component:GetUserVariables ``

Возвращает все значения пользовательских переменных, установленные в данный момент для компонента.
Извлекает текущие значения всех доступных пользователю параметров, которые можно переопределить на уровне компонента.

@param Component Компонент Niagara, из которого извлекаются пользовательские переменные
@return Массив экземпляров пользовательских переменных с их текущими значениями

`` /Script/NiagaraToolsets.NiagaraToolset_Component:GetUserVariables ``

## `` NiagaraToolset_Component:GetVariable ``

Получает текущее значение конкретной пользовательской переменной в компоненте.
Это извлекает текущее значение параметра, доступного пользователю, включая любые переопределения на уровне компонента.

@param Component Компонент Niagara, из которого извлекается переменная
@param Var Определение переменной (название и тип) для поиска
@return Возвращает экземпляр переменной, содержащий текущее значение

`` /Script/NiagaraToolsets.NiagaraToolset_Component:GetVariable ``

## `` NiagaraToolset_Component:SetSystem ``

Задаёт систему Niagara для компонента.
Используйте эту функцию вместо прямого изменения свойства ресурса для обеспечения правильной инициализации.

@param NiagaraComponent Компонент Niagara, для которого устанавливается система
@param System Ресурс системы Niagara, назначаемый компоненту
@param bResetExistingOverrideParameters Если true, сбрасывает все пользовательские переменные до системных значений по умолчанию; если false, сохраняет соответствующие переопределения

`` /Script/NiagaraToolsets.NiagaraToolset_Component:SetSystem ``

## `` NiagaraToolset_Component:SetVariable ``

Задаёт значение пользовательской переменной для компонента.
Это переопределяет значение по умолчанию для доступного пользователю параметра в конкретном экземпляре компонента.

@param Component Компонент Niagara, для которого устанавливается переменная
@param Variable Экземпляр переменной, содержащий имя и новое устанавливаемое значение

`` /Script/NiagaraToolsets.NiagaraToolset_Component:SetVariable ``

## `` NiagaraToolset_Info:UEnum_Info ``

Возвращает информацию о UEnum и всех его значениях.
Для отображения допустимых значений ВСЕГДА следует вызывать при работе с типом UEnum.

`` /Script/NiagaraToolsets.NiagaraToolset_Info:UEnum_Info ``

## `` NiagaraToolset_System:AddEmitter ``

Добавляет генератор в систему Niagara.
Новый генератор будет основан на шаблоне генератора, наследуя его конфигурацию и модули.
Возвращает полную топологию генератора (без входных значений — для их получения вызовите GetEmitterInputValues).

@param System Система Niagara, в которую добавляется генератор
@param TemplateEmitter Ресурс генератора, используемый в качестве шаблона для нового генератора
@param EmitterName Имя для нового экземпляра генератора
@return Топология только что добавленного генератора с обходом всех сценариев и модулей

`` /Script/NiagaraToolsets.NiagaraToolset_System:AddEmitter ``

## `` NiagaraToolset_System:AddModule ``

Добавляет модуль в стек сценария.
Модуль будет вставлен в стек выполнения указанного сценария.
Возвращает топологию модуля с обходом всех входов (входные значения отсутствуют — для их получения вызовите GetModuleInputValues).

@param ModuleLocationRef Ссылка, указывающая место добавления модуля
@param ModuleAsset Ресурс сценария модуля для добавления в стек
@return Топология только что добавленного модуля со всеми заполненными входами

`` /Script/NiagaraToolsets.NiagaraToolset_System:AddModule ``

## `` NiagaraToolset_System:AddRenderer ``

Добавляет модуль отрисовки к генератору.
Создаёт новый модуль отрисовки указанного типа и добавляет его в список модулей отрисовки генератора.
Возвращает структуру FNiagaraExt_RendererRef с индексом и классом нового модуля отрисовки,
которую можно использовать напрямую с SetRendererData / GetRendererData без последующего вызова топологии.

@param NewRendererLocation Ссылка, указывающая, к какому генератору добавить модуль отрисовки
@param RendererClass Класс создаваемого модуля отрисовки (например, UNiagaraSpriteRendererProperties)
@return Ссылка на модуль отрисовки (Index + RendererClass) для только что добавленного модуля отрисовки.

`` /Script/NiagaraToolsets.NiagaraToolset_System:AddRenderer ``

## `` NiagaraToolset_System:AddSetParameterEntry ``

Добавляет один параметр в существующий модуль SetParameters.
Модуль, на который ссылается ModuleRef, должен быть модулем SetParameters (UNiagaraNodeAssignment).
Для проверки перед вызовом используйте свойство bIsSetParametersModule в топологии модуля.

@param ModuleRef Ссылка на существующий модуль SetParameters
@param Entry Добавляемый параметр (название переменной, тип и необязательная строка значения по умолчанию)
@return Возвращает обновлённую топологию модуля после добавления параметра

`` /Script/NiagaraToolsets.NiagaraToolset_System:AddSetParameterEntry ``

## `` NiagaraToolset_System:AddSetParametersModule ``

Добавляет модуль SetParameters в стек сценария.
В отличие от AddModule, требующего ресурс сценария, модуль SetParameters динамически присваивает
значения именованным параметрам и генерирует собственный внутренний сценарий. Используйте, когда нужно
задать один или несколько параметров частиц, генератора или системы непосредственно в стеке.

@param ModuleLocationRef Ссылка, указывающая место добавления модуля
@param Parameters Массив записей параметров, каждая из которых содержит переменную (имя + тип) и необязательную строку со значением по умолчанию
@return Топология только что добавленного модуля, включая все его входы

`` /Script/NiagaraToolsets.NiagaraToolset_System:AddSetParametersModule ``

## `` NiagaraToolset_System:AddUserVariables ``

Добавляет или обновляет пользовательские переменные в системе.
Если переменная с таким же именем уже существует, она будет заменена новым определением.

@param System Система Niagara, в которую нужно добавить переменные
@param VariablesToAdd Массив пользовательских переменных для добавления или обновления

`` /Script/NiagaraToolsets.NiagaraToolset_System:AddUserVariables ``

## `` NiagaraToolset_System:ApplyStackIssueFix ``

Применяет исправление проблемы стека типа Fix, идентифицируемое по IssueId и FixId. Исправления типа Link
отклоняются. Исправление можно отменить через стек отмены редактора. Применение исправления может вызвать
перекомпиляцию; результат ожидает завершения этой компиляции, чтобы состояние после исправления было корректным.
@param System Система Niagara для применения исправления.
@param IssueId из полученного ранее FNiagaraExt_StackIssue.
@param FixId из полученного ранее FNiagaraExt_StackIssueFix.
@return Асинхронный результат, содержащий результат исправления и снимок проблем стека после его применения.

`` /Script/NiagaraToolsets.NiagaraToolset_System:ApplyStackIssueFix ``

## `` NiagaraToolset_System:CreateNiagaraSystem ``

Создаёт новый ресурс системы Niagara.
Новая система будет основана на системе шаблонов, наследуя её конфигурацию и генераторы.

@param AssetName Имя нового ресурса (без пути или расширения)
@param AssetPath Путь к каталогу, где будет создан новый ресурс
@param TemplateSystem Система шаблонов, на которой будет основана новая система (обязательно)
@return В случае успеха возвращает созданный ресурс системы Niagara, в противном случае — nullptr

`` /Script/NiagaraToolsets.NiagaraToolset_System:CreateNiagaraSystem ``

## `` NiagaraToolset_System:GetAvailableDynamicInputs ``

Возвращает все доступные ресурсы динамического модуля ввода, совместимые с заданным типом.
Динамические входы обеспечивают процедурную генерацию значений для параметров модуля.

@param Type Определение типа Niagara для поиска совместимых динамических входов
@return Массив ресурсов сценариев динамического ввода, которые можно использовать с указанным типом

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetAvailableDynamicInputs ``

## `` NiagaraToolset_System:GetDataInterfaceSchema ``

Возвращает схему свойств для определённого класса интерфейса данных.
Описывает все доступные свойства и их типы для заданного типа интерфейса данных.

@param DataInterfaceClass Класс интерфейса данных, для которого нужно получить схему
@return Схема, описывающая все свойства для указанного класса интерфейса данных

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetDataInterfaceSchema ``

## `` NiagaraToolset_System:GetDynamicInputChain ``

Возвращает полную рекурсивную цепочку для динамического входа: метаданные топологии и разрешённые значения на каждом уровне.
Начальный вход должен быть в режиме значения Dynamic (Динамическое); в противном случае выводится ошибка.
Схема раскрывается на один полный уровень и выдаёт типизированную заглушку рекурсии на более глубоких уровнях;
формат передачи данных углубляется рекурсивно на произвольную глубину, соответствующую исходной цепочке.

@param StackInputRef Ссылка на динамический вход для обхода
@return Рекурсивная цепочка записей, каждая из которых содержит метаданные топологии и разрешённые полезные данные значения

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetDynamicInputChain ``

## `` NiagaraToolset_System:GetDynamicInputSchema ``

Возвращает схему для модуля динамического ввода в стеке.
Описывает входы и конфигурацию для генератора процедурных значений.

@param DynamicInputReference Ссылка на динамический ввод для получения схемы
@return Возвращает схему, описывающую параметры динамического ввода и их типы

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetDynamicInputSchema ``

## `` NiagaraToolset_System:GetDynamicInputSchemaFromAsset ``

Возвращает схему для динамического входного ресурса.
Автономная функция, не требующая системного контекста, — полезна для просмотра доступных динамических входов.

@param DynamicInputAsset Ресурс сценария динамического ввода, для которого нужно получить схему
@return Возвращает схему, описывающую параметры динамического ввода и их типы

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetDynamicInputSchemaFromAsset ``

## `` NiagaraToolset_System:GetEmitterData ``

Возвращает значения свойств генератора в виде единой строки JSON в поле PropertyValues.
Этот блок данных содержит полную структуру FVersionedNiagaraEmitterData (SimTarget, bLocalSpace, RandomSeed,
FixedBounds и т. д.). Её поля используют стиль PascalCase, принятый в C++, и для чтения отдельных значений строку необходимо проанализировать.

Для типизированного доступа к общим метаданным (SimTarget, EmitterName, bEnabled, RendererClasses) лучше использовать
GetEmitterSummary — этот метод возвращает их напрямую в виде именованных полей и позволяет избежать этапа синтаксического анализа JSON.
Используйте этот метод, когда нужен полный набор свойств или редко используемое поле.

@param EmitterRef Ссылка на генератор для получения данных
@return Структура данных, в которой поле PropertyValues содержит блок данных JSON со всеми свойствами генератора

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetEmitterData ``

## `` NiagaraToolset_System:GetEmitterInputValues ``

Возвращает все разрешённые входные значения для каждого модуля во всех четырёх стеках сценариев генератора.
По одной записи FNiagaraExt_ModuleInputValues на модуль, каждая из которых содержит все его разрешённые входные значения.
Вызывайте этот метод параллельно с GetEmitterTopology, чтобы получить и структуру, и значения за два прохода.

@param EmitterRef Ссылка на генератор для получения входных значений
@return Массив наборов входных значений для каждого модуля во всех четырёх стеках сценариев

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetEmitterInputValues ``

## `` NiagaraToolset_System:GetEmitterSchema ``

Возвращает схему свойств для генератора Niagara.
Описывает все доступные свойства и их типы, которые можно установить для генератора Niagara.

@return Возвращает схему, описывающую все свойства уровня генератора

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetEmitterSchema ``

## `` NiagaraToolset_System:GetEmitterSummary ``

Возвращает облегчённые метаданные генератора: имя, статус активности, цель симуляции и классы модулей отрисовки.
Используйте этот метод, когда нужно лишь проверить метаданные без обхода всей структуры генератора.

@param EmitterRef Ссылка на генератор для получения сводки.
@return Сводка, содержащая имя генератора, его статус активности, цель симуляции и дедублицированные классы модулей отрисовки.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetEmitterSummary ``

## `` NiagaraToolset_System:GetEmitterTopology ``

Возвращает полную топологию генератора: четыре стека сценариев со всеми модулями и входами, а также ссылки на модули отрисовки.
Все поля всегда заполнены. Возвращённая топология не содержит входных значений; вызовите GetEmitterInputValues параллельно.
Примечание: конечные точки изменения (AddEmitter, AddModule) также возвращают структуры топологии — входные значения требуют отдельного вызова для получения данных.

@param EmitterRef Ссылка на описываемый генератор.
@return Топология генератора с полным обходом всех четырёх стеков сценариев и ссылок на модули отрисовки.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetEmitterTopology ``

## `` NiagaraToolset_System:GetModuleInputValues ``

Возвращает разрешённые входные значения для одного модуля.
Используйте, когда нужны значения для одного конкретного модуля без обхода всего генератора.

@param ModuleRef Ссылка на модуль
@return Пакет входных значений для модуля

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetModuleInputValues ``

## `` NiagaraToolset_System:GetModuleSchema ``

Возвращает схему для модуля и всех его входов.
Вызвать это после просмотра модуля в топологии, чтобы понять, какие входы он предоставляет.

@param ModuleReference Ссылка на модуль для получения схемы
@return Схема, описывающая входы модуля и их типы

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetModuleSchema ``

## `` NiagaraToolset_System:GetModuleSchemaFromAsset ``

Возвращает схему для ресурса модуля.
Автономная функция, не требующая системного контекста — полезна для просмотра доступных модулей.

@param ModuleAsset Ресурс сценария модуля, для которого нужно получить схему
@return Возвращает схему, описывающую входы модуля и их типы

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetModuleSchemaFromAsset ``

## `` NiagaraToolset_System:GetModuleTopology ``

Возвращает топологию модуля: метаданные и все входы (только имя, тип и видимость, без значений).
Все поля всегда заполнены.

@param ModuleRef Ссылка на описываемый модуль.
@return Топология модуля со всеми входами в порядке обхода.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetModuleTopology ``

## `` NiagaraToolset_System:GetRendererData ``

Возвращает значения свойств модуля отрисовки.
Извлекает текущие значения всех настраиваемых свойств модуля отрисовки.

@param RendererRef Ссылка на модуль отрисовки, из которого нужно извлечь данные
@return Возвращает структуру данных, содержащую все значения свойств модуля отрисовки

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetRendererData ``

## `` NiagaraToolset_System:GetRendererSchema ``

Возвращает схему свойств для определённого класса модуля отрисовки.
Описывает все доступные свойства и их типы для заданного типа модуля отрисовки.

@param RendererClass Класс модуля отрисовки, для которого нужно получить схему (например, UNiagaraSpriteRendererProperties)
@return Схема, описывающая все свойства для указанного класса модуля отрисовки

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetRendererSchema ``

## `` NiagaraToolset_System:GetScriptStackInputValues ``

Возвращает все разрешённые входные значения для каждого модуля в заданном стеке сценариев.
По одной записи FNiagaraExt_ModuleInputValues на модуль.

@param ScriptRef Ссылка на стек сценариев
@return Массив пакетов входных значений для каждого модуля в порядке выполнения

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetScriptStackInputValues ``

## `` NiagaraToolset_System:GetScriptStackTopology ``

Возвращает топологию стека сценариев: все модули и их входы в порядке выполнения.
Все поля всегда заполнены.

@param ScriptRef Ссылка на описываемый стек сценариев.
@return Топология стека сценариев с полным обходом всех модулей и входов.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetScriptStackTopology ``

## `` NiagaraToolset_System:GetStackInputData ``

Возвращает значение ввода модуля стека.
Получает текущее значение и конфигурацию для определённого входного параметра модуля.

@param StackInputRef Ссылка на вход стека, из которого извлекаются данные
@return Возвращает текущее значение и конфигурацию входа

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetStackInputData ``

## `` NiagaraToolset_System:GetStackInputSchema ``

Возвращает схему для одного входа модуля в стеке.
Описывает тип, метаданные и параметры конфигурации для определённого входного параметра.

@param InputReference Ссылка на вход стека для получения схемы
@return Схема, описывающая тип входа и доступную конфигурацию

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetStackInputSchema ``

## `` NiagaraToolset_System:GetStackInputTopology ``

Возвращает топологию входа стека: имя, тип, видимость, возможность редактирования. Не содержит полезных данных значения.
Для получения разрешённого значения вызовите GetStackInputData. Для цепочки динамического входа вызовите GetDynamicInputChain.

@param StackInputRef Ссылка на описываемый вход стека.
@return Топология входа, содержащая только структурные метаданные.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetStackInputTopology ``

## `` NiagaraToolset_System:GetStackIssues ``

Возвращает все проблемы стека (ошибки, предупреждения, информационные сообщения) из стека модулей Niagara, включая
отклонённые. Перед сбором данных ожидает завершения любой выполняющейся компиляции.
@param System Система Niagara для выполнения запроса.
@return Асинхронный результат, значение которого содержит все проблемы стека во всей системе и её генераторах.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetStackIssues ``

## `` NiagaraToolset_System:GetSystemCompileState ``

Возвращает текущее состояние компиляции системы Niagara: общий статус, события компиляции по каждому сценарию
и сводные флаги. Перед сбором данных ожидает завершения любой выполняющейся компиляции.
@param System Система Niagara для выполнения запроса.
@return Асинхронный результат, значение которого содержит совокупное состояние компиляции и состояние компиляции для каждого сценария.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetSystemCompileState ``

## `` NiagaraToolset_System:GetSystemData ``

Возвращает значения свойств системы.
Получает текущие значения всех настраиваемых свойств уровня системы.

@param System Система Niagara, из которой нужно получить данные
@return Возвращает структуру данных, содержащую все значения свойств системы

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetSystemData ``

## `` NiagaraToolset_System:GetSystemDependencies ``

Возвращает четыре набора используемых элементов (модули отрисовки, интерфейсы данных, модули, динамические входы),
собранные из всех генераторов и системных сценариев.
Эти наборы не включаются в структуры топологии; при необходимости вызывайте эту конечную точку отдельно.

@param System Система Niagara для сканирования
@return Сводка зависимостей с четырьмя отдельными наборами ресурсов

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetSystemDependencies ``

## `` NiagaraToolset_System:GetSystemSchema ``

Возвращает схему свойств для системы Niagara.
Описывает все доступные свойства и их типы, которые можно задать для системы Niagara.

@return Возвращает схему, описывающую все свойства уровня системы

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetSystemSchema ``

## `` NiagaraToolset_System:GetSystemSummary ``

Возвращает облегчённые системные метаданные: имя, пользовательские переменные и по одной сводной записи для каждого генератора.
Используйте этот метод для первичного ознакомления с незнакомой системой. Для получения полных структурных сведений вызовите GetEmitterTopology для каждого генератора.

@param System Система Niagara для получения сводки.
@return Сводка, содержащая имя системы, пользовательские переменные и метаданные для каждого генератора.

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetSystemSummary ``

## `` NiagaraToolset_System:GetUserVariables ``

Возвращает все пользовательские переменные, определённые в системе.
Пользовательские переменные — это параметры, доступные для внешнего управления, которые можно переопределить для каждого экземпляра компонента.

@param System Система Niagara, из которой извлекаются пользовательские переменные
@return Коллекция всех пользовательских переменных с их именами, типами и значениями по умолчанию

`` /Script/NiagaraToolsets.NiagaraToolset_System:GetUserVariables ``

## `` NiagaraToolset_System:RemoveEmitter ``

Удаляет генератор из системы.
Удаляет указанный генератор частиц и все связанные с ним сценарии, модули и модули отрисовки.

@param EmitterToRemove Ссылка на генератор частиц для удаления из системы

`` /Script/NiagaraToolsets.NiagaraToolset_System:RemoveEmitter ``

## `` NiagaraToolset_System:RemoveModule ``

Удаляет модуль из стека сценариев.
Удаляет указанный модуль и все его входные данные из стека выполнения сценария.

@param ModuleToRemove Ссылка на модуль, удаляемый из стека

`` /Script/NiagaraToolsets.NiagaraToolset_System:RemoveModule ``

## `` NiagaraToolset_System:RemoveRenderer ``

Удаляет модуль отрисовки из генератора частиц.
Удаляет указанный модуль отрисовки из списка модулей отрисовки генератора частиц.

@param RendererToRemove Ссылка на удаляемый модуль отрисовки

`` /Script/NiagaraToolsets.NiagaraToolset_System:RemoveRenderer ``

## `` NiagaraToolset_System:RemoveSetParameterEntry ``

Удаляет параметр из существующего модуля SetParameters по имени.
Модуль, на который ссылается ModuleRef, должен быть модулем SetParameters (UNiagaraNodeAssignment).
Для проверки перед вызовом используйте свойство bIsSetParametersModule в топологии модуля.

@param ModuleRef Ссылка на существующий модуль SetParameters
@param ParameterName Имя удаляемого параметра

`` /Script/NiagaraToolsets.NiagaraToolset_System:RemoveSetParameterEntry ``

## `` NiagaraToolset_System:RemoveUserVariables ``

Удаляет пользовательские переменные из системы.
Удаляет указанные пользовательские переменные из коллекции пользовательских параметров системы.

@param System Система Niagara, из которой нужно удалить переменные
@param VariablesToRemove Массив определений переменных, указывающий, какие переменные нужно удалить

`` /Script/NiagaraToolsets.NiagaraToolset_System:RemoveUserVariables ``

## `` NiagaraToolset_System:SetEmitterData ``

Задаёт значения свойств для генератора частиц Niagara.
Применяет новые значения к свойствам уровня генератора частиц на основе предоставленной структуры данных.

@param Emitter Ссылка на модифицируемый генератор частиц
@param EmitterData Структура данных, содержащая устанавливаемые значения свойств

`` /Script/NiagaraToolsets.NiagaraToolset_System:SetEmitterData ``

## `` NiagaraToolset_System:SetModuleEnabled ``

Задаёт, включён ли модуль.
Отключённые модули остаются в стеке, но не выполняются. Текущее состояние отображается в топологии модуля.

@param ModuleRef Ссылка на модуль для включения или отключения
@param bEnabled true для включения, false — для отключения

`` /Script/NiagaraToolsets.NiagaraToolset_System:SetModuleEnabled ``

## `` NiagaraToolset_System:SetRendererData ``

Задаёт значения свойств модуля отрисовки Niagara.
Применяет новые значения к свойствам модуля отрисовки на основе предоставленной структуры данных.
Форма полезной нагрузки зависит от конкретного класса модуля отрисовки; вызовите GetRendererSchema для
класса модуля отрисовки, чтобы проверить допустимые свойства перед записью.

@param Renderer Ссылка на изменяемый модуль отрисовки
@param RendererData Структура данных, содержащая значения свойств для установки

`` /Script/NiagaraToolsets.NiagaraToolset_System:SetRendererData ``

## `` NiagaraToolset_System:SetStackInputData ``

Устанавливает значение входа модуля стека и возвращает итоговое сохранённое значение.
Обновляет значение и конфигурацию для определённого входного параметра модуля.

@param StackInputRef Ссылка на изменяемый вход стека
@param InputData Новое значение и конфигурация для применения ко входу
@return Значение, сохранённое на входе после завершения операции

`` /Script/NiagaraToolsets.NiagaraToolset_System:SetStackInputData ``

## `` NiagaraToolset_System:SetSystemData ``

Задаёт значения свойств системы Niagara.
Применяет новые значения к свойствам системного уровня на основе предоставленной структуры данных.

@param System Изменяемая система Niagara
@param SystemData Структура данных, содержащая устанавливаемые значения свойств

`` /Script/NiagaraToolsets.NiagaraToolset_System:SetSystemData ``

