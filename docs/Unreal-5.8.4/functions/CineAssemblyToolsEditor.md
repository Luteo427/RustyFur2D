# CineAssemblyToolsEditor

[Все модули](README.md)

## `` CineAssemblyEditorFunctionLibrary:AddAssociatedAsset ``

Добавляет новый дескриптор связанного ресурса в последовательность шаблона схемы.
При создании сборки из этой схемы фабрика CineAssembly создаст ресурс указанного класса по выбранному относительному пути и включит его в дерево ресурсов сборки.

ЭКСПЕРИМЕНТАЛЬНАЯ ФУНКЦИЯ: плагин CinematicAssemblyTools официально поддерживает UWorld для связанных ресурсов через пользовательский интерфейс CineAssemblySchema. Связывание ресурсов других типов классов может работать, но некоторые из них не протестированы.

Примечание: поддерживаются только классы ресурсов. Классы, не являющиеся ресурсами, такие как AActor или UActorComponent, будут отклонены в среде выполнения.
Примечание: если AssetClass имеет тип UCineAssembly, вызов будет перенаправлен в AddSubAssemblyTemplate, а возвращаемый идентификатор ресурса будет недопустимым. Вместо этого можно вызвать AddSubAssemblyTemplate.

@param Schema          Схема, последовательность шаблона которой будет изменена
@param AssetClass      Класс ресурса, создаваемого вместе с каждой сборкой. Поддерживаются только классы ресурсов. Классы, не являющиеся ресурсами, такие как AActor или UActorComponent, будут отклонены в среде выполнения.
@param AssetName       Необязательное название шаблона для ресурса. Если пусто, используется стандартное название ресурса фабрики.
@param Label           Необязательная семантическая метка. Если пусто, уникальная метка назначается автоматически из отображаемого названия ресурса.
@param RelativePath    Необязательный путь относительно корневого элемента сборки,
в котором должен быть создан ресурс. @param TemplateAsset Необязательный ресурс шаблона для дублирования при создании фабрикой ресурса для этого дескриптора. Должен соответствовать AssetClass. Если пусто, вместо этого создаётся новый ресурс AssetClass.

@return Возвращает стабильный идентификатор ресурса для нового дескриптора. Идентификатор ресурса будет недействительным, если операция завершилась с ошибкой или вызов был перенаправлен в AddSubAssemblyTemplate (см. примечание выше).

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:AddAssociatedAsset ``

## `` CineAssemblyEditorFunctionLibrary:AddSubAssemblyReference ``

Добавляет новую дорожку ссылки на подсборку и секцию в последовательность шаблона схемы.
При создании чернового монтажа по этой схеме секция будет ссылаться непосредственно на предоставленную последовательность.

@param Schema             Схема, последовательность шаблона которой будет изменена
@param TrackType          Определяет, представляет ли этот SubAssembly дорожку кадра или дорожку подпоследовательности
@param Sequence           Существующая последовательность (UCineAssembly или ULevelSequence) для ссылки

@return Новая SubAssemblySection или null, если создание не удалось

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:AddSubAssemblyReference ``

## `` CineAssemblyEditorFunctionLibrary:AddSubAssemblyTemplate ``

Добавляет новую дорожку и секцию шаблона подсборки в последовательность шаблона схемы.
При создании сборки из этой схемы новая последовательность будет инициализирована из предоставленного объекта шаблона.

@param Schema             Схема, последовательность шаблонов которой будет изменена
@param TrackType          Определяет, представляет ли эта подсборка дорожку кадра или дорожку подпоследовательности
@param SubAssemblyName    Название для новой последовательности подсборки
@param Label              Семантическая метка для новой секции. Если выбрано значение «Нет» (по умолчанию), автоматически назначается уникальная стандартная метка.
@param RelativePath       Путь (относительно корня сборки), где должна быть создана новая подсборка
@param TemplateObject     Объект шаблона (UCineAssemblySchema, UCineAssembly или ULevelSequence), используемый при инициализации подсборки

@return Новая секция подсборки или значение null, если создание не удалось

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:AddSubAssemblyTemplate ``

## `` CineAssemblyEditorFunctionLibrary:BuildTokenContext ``

Создаёт объект контекста токена именования CineAssembly для входной сборки.

@param Assembly Контекст сборки, используемый для оценки токенов

@return Новый объект контекста, который можно передать в функцию EvaluateTokenString подсистемы NamingTokensEngineSubsystem.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:BuildTokenContext ``

## `` CineAssemblyEditorFunctionLibrary:CreateAssembly ``

Создать новый ресурс CineAssembly, используя входную схему, уровень и метаданные.
Важно, чтобы эта функция получала любые метаданные, необходимые для преобразования токенов присвоения имён ресурсам, чтобы корректно присваивались имена сборке и блокам SubAssemblies.

@param Schema Схема для инициализации новой сборки
@param Level Необязательный уровень для связи с новой сборкой
@param ParentAssembly Необязательная ссылка на родительскую сборку
@param Metadata Необязательные переопределения метаданных для применения к сборке (пары строк ключ/значение)
@param Path Путь в Каталоге ресурсов, где должна быть создана сборка
@param NameOverride Необязательное имя для сборки. Если пусто, используется имя по умолчанию, определённое схемой.

@return Возвращает недавно созданную сборку, или nullptr, если во время создания произошёл сбой

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:CreateAssembly ``

## `` CineAssemblyEditorFunctionLibrary:CreateAssemblyToConfigure ``

Создаёт объект CineAssembly в памяти (временный) с настройками по умолчанию, заданными на основе входной схемы, который готов к дальнейшей настройке.
Объекты SubAssembly (как указано в схеме) также создаются в памяти и могут быть получены путём вызова GetSubAssemblies().
После завершения настройки вызвать FinalizeConfiguredAssembly() для сохранения сборки (и SubAssemblies) в качестве полноценного ресурса.
Другие API сохранения (дублирование/переименование/сохранение) для временной CineAssembly не поддерживаются.

@param Schema Схема для инициализации новой сборки
@param Level Необязательный уровень для связи с новой сборкой
@param ParentAssembly Необязательная ссылка на родительскую сборку
@param Metadata Необязательные переопределения метаданных для применения к сборке (пары строк ключ/значение)

@return Возвращает переходную сборку или nullptr, если во время создания произошёл сбой

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:CreateAssemblyToConfigure ``

## `` CineAssemblyEditorFunctionLibrary:CreateSchema ``

Создаёт новый ресурс CineAssemblySchema по указанному пути.

@param SchemaName              Название схемы, используемое в качестве «типа сборки» для созданных из неё сборок
@param AssetPath               Путь в Каталоге ресурсов, где должна быть создана схема
@param DefaultAssemblyName     Шаблон имени по умолчанию для сборок, созданных из этой схемы
@param RelativeAssemblyPath    Путь по умолчанию (относительно корневого каталога контента), куда должны быть помещены сборки, созданные из этой схемы
@param Description             Текстовое описание схемы для пользователя
@param ParentSchema            Ограничивает сборки, созданные из этой схемы: в качестве родительской можно указать только сборку с этой родительской схемой
@param ThumbnailImage          Изображение миниатюры, используемое для этой схемы и сборок, созданных из неё
@param bIsDataOnly             Отметить эту схему как только для данных
@param bIsHidden               Скрыть эту схему из интерфейса при создании новых сборок

@return Новая схема или nullptr, если создание не удалось

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:CreateSchema ``

## `` CineAssemblyEditorFunctionLibrary:DuplicateAssembly ``

Дублирует ресурс CineAssembly по указанному пути.

@param SourceAssembly                   Сборка для дублирования
@param DuplicatePath                    Путь в Каталоге ресурсов, по которому должен быть создан дубликат
@param Metadata                         Дополнительные переопределения метаданных, применяемые к сборке (пары строк «ключ/значение»)
@param bDuplicateSubsequences           Если true, рекурсивно дублируются все дочерние подпоследовательности. Если false, подпоследовательности будут ссылаться на те же последовательности, что и исходная сборка.
@param bDuplicateAssociatedAssets       Если true, связанные ресурсы, определённые схемой, будут дублированы из исходной сборки и её управляемых SubAssemblies.
@param NameOverride                     Необязательное имя для дубликата. Если пусто, используется название исходной сборки.
@param ExternalAssetPreference          Предпочтение для обработки ресурсов (подпоследовательностей, подуровней и т. д.), находящихся вне дерева контента исходной сборки

@return Возвращает дублированную сборку или nullptr, если дублирование не удалось

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:DuplicateAssembly ``

## `` CineAssemblyEditorFunctionLibrary:DuplicateAssemblyToConfigure ``

Создаёт объект CineAssembly в памяти (временный), который готов к дальнейшей настройке.
Если для bDuplicateSubsequences задано значение true, объекты SubAssembly (как указано в схеме) также создаются в памяти и могут быть получены путём вызова GetSubAssemblies().
После завершения настройки вызвать FinalizeDuplicateAssembly() для сохранения сборки дубликата (и SubAssemblies) в качестве полноценного ресурса.
Другие API сохранения (дублирование/переименование/сохранение) для временной CineAssembly не поддерживаются.

@param SourceAssembly            Сборка для дублирования
@param Metadata                  Дополнительные переопределения метаданных, применяемые к сборке (пары строк «ключ/значение»)
@param bDuplicateSubsequences    Если true, каждая управляемая SubAssembly (как указано в схеме) также дублируется в памяти. Дополнительные подпоследовательности могут быть продублированы во время FinalizeDuplicateAssembly().
                                 Если false, дублированная сборка сохранит ссылки на изначальные SubAssemblies исходной сборки.

@return Возвращает веменный дубликат или nullptr, если во время дублирования произошёл сбой

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:DuplicateAssemblyToConfigure ``

## `` CineAssemblyEditorFunctionLibrary:EvaluateTokenString ``

Оценивает токенизированную строку, используя входную сборку в качестве контекста. Всегда учитывает токены в пространстве имён "cat".

@param TokenString    Строка шаблона, содержащая токены для разрешения
@param Assembly       Контекст сборки, используемый для оценки токенов

@return Полные результаты FNamingTokenResultData, включая оценённый текст и информацию по каждому токену

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:EvaluateTokenString ``

## `` CineAssemblyEditorFunctionLibrary:FinalizeConfiguredAssembly ``

Сохраняет предварительно настроенный объект CineAssembly, находящийся в памяти (обычно возвращаемый функцией CreateAssemblyToConfigure()), по указанному пути.

@param ConfiguredAssembly     Временный сохраняемый объект CineAssembly
@param Path                   Путь в Каталоге ресурсов, где должна быть создана сборка
@param NameOverride           Необязательное название сборки. Если значение отсутствует, используется заданное название (с разрешёнными токенами).

@return Возвращает сохранённый ресурс CineAssembly или nullptr, если во время операции произошёл сбой.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:FinalizeConfiguredAssembly ``

## `` CineAssemblyEditorFunctionLibrary:FinalizeDuplicateAssembly ``

Сохраняет в памяти предварительно настроенный дубликат CineAssembly (обычно возвращается функцией DuplicateAssemblyToConfigure()) по указанному пути,
а также при необходимости дублирует неуправляемые подпоследовательности исходной сборки и связанные с ними ресурсы.

@param ConfiguredDuplicateAssembly    Временная сохраняемая сборка
@param DuplicatePath                  Путь в Каталоге ресурсов, где должна быть создана копия
@param NameOverride                   Необязательное название сборки. Если значение отсутствует, используется заданное название (с разрешёнными токенами).
@param bDuplicateSubsequences         Если true, неуправляемые подпоследовательности дублируются с использованием ExternalAssetPreference.
@param bDuplicateAssociatedAssets       Если true, связанные ресурсы, определённые схемой, будут дублированы из исходной сборки и её управляемых SubAssemblies.
@param ExternalAssetPreference          Предпочтение для обработки ресурсов (подпоследовательностей, подуровней и т. д.), находящихся вне дерева контента исходной сборки

@return Возвращает сохранённую сборку или nullptr, если переданный объект не является временной сборкой либо указан недопустимый путь

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:FinalizeDuplicateAssembly ``

## `` CineAssemblyEditorFunctionLibrary:FindAssembliesBySchema ``

Возвращает данные ресурса для каждого ресурса CineAssembly, созданного из входной схемы.
Если входное значение равно null, эта функция возвращает все ресурсы CineAssembly, для которых не задана схема.

@param Schema Схема для поиска или null для поиска сборок без схемы

@return Данные ресурса для каждой сборки, схема которой соответствует входному значению

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:FindAssembliesBySchema ``

## `` CineAssemblyEditorFunctionLibrary:GetAssemblyAssociatedAssetDesc ``

Возвращает копию дескриптора связанного ресурса с указанным AssetID в сборке. Для изменения вызовите одну из подходящих функций установки с AssetID дескриптора.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:GetAssemblyAssociatedAssetDesc ``

## `` CineAssemblyEditorFunctionLibrary:GetAssemblyAssociatedAssetDescs ``

Возвращает копии всех дескрипторов связанных ресурсов в сборке Чтобы изменить один из них, вызовите одну из подходящих функций установки с AssetID дескриптора.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:GetAssemblyAssociatedAssetDescs ``

## `` CineAssemblyEditorFunctionLibrary:GetSchemaAssociatedAssetDesc ``

Возвращает копию дескриптора связанного ресурса с указанным AssetID в последовательности шаблона схемы. Для изменения вызовите одну из подходящих функций установки с AssetID дескриптора.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:GetSchemaAssociatedAssetDesc ``

## `` CineAssemblyEditorFunctionLibrary:GetSchemaAssociatedAssetDescs ``

Возвращает копии всех дескрипторов связанных ресурсов в последовательности шаблона схемы. Чтобы изменить один из них, вызовите одну из подходящих функций установки с AssetID дескриптора.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:GetSchemaAssociatedAssetDescs ``

## `` CineAssemblyEditorFunctionLibrary:OpenAssembly ``

Открывает черновой монтаж в Sequencer и при необходимости открывает связанный с ним уровень

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:OpenAssembly ``

## `` CineAssemblyEditorFunctionLibrary:OpenAssociatedLevel ``

Открывает уровень, связанный с входным черновым монтажом (если таковой имеется).
Возвращает значение false, только если входной монтаж оказался недопустимым или если связанный с ним уровень был допустимым, но его не удалось открыть.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:OpenAssociatedLevel ``

## `` CineAssemblyEditorFunctionLibrary:RemoveAssociatedAsset ``

Удаляет дескриптор связанного ресурса из последовательности шаблона схемы по идентификатору ресурса.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:RemoveAssociatedAsset ``

## `` CineAssemblyEditorFunctionLibrary:SetAssemblyAssociatedAssetLabel ``

Устанавливает метку дескриптора связанного ресурса, соответствующего идентификатору ресурса в сборке.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetAssemblyAssociatedAssetLabel ``

## `` CineAssemblyEditorFunctionLibrary:SetAssemblyAssociatedAssetName ``

Задаёт AssetName дескриптора связанного ресурса, соответствующего идентификатору ресурса в сборке.
Примечание: операция завершится сбоем, если ресурс дескриптора уже создан.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetAssemblyAssociatedAssetName ``

## `` CineAssemblyEditorFunctionLibrary:SetAssemblyAssociatedAssetShouldCreate ``

Устанавливает флажок bShouldCreate дескриптора связанного ресурса, соответствующего идентификатору ресурса в сборке.
Примечание: эта операция не будет выполнена, если ресурс дескриптора уже создан.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetAssemblyAssociatedAssetShouldCreate ``

## `` CineAssemblyEditorFunctionLibrary:SetAssociatedAssetClass ``

Устанавливает AssetClass дескриптора связанного ресурса, соответствующего идентификатору ресурса в последовательности шаблона схемы. Только схема, потому что AssetClass является структурным свойством, общим для всех сборок.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetAssociatedAssetClass ``

## `` CineAssemblyEditorFunctionLibrary:SetAssociatedAssetRelativePath ``

Устанавливает RelativePath дескриптора связанного ресурса, соответствующего идентификатору ресурса в последовательности шаблона схемы. Только схема, потому что RelativePath является структурным свойством, общим для всех сборок.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetAssociatedAssetRelativePath ``

## `` CineAssemblyEditorFunctionLibrary:SetAssociatedAssetTemplate ``

Устанавливает TemplateAsset дескриптора связанного ресурса, соответствующего идентификатору ресурса в последовательности шаблона схемы. Только схема, потому что TemplateAsset является структурным свойством, общим для всех сборок.
Примечание: операция завершится сбоем, если входной TemplateAsset не соответствует существующему фильтру AssetClass дескриптора связанного ресурса.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetAssociatedAssetTemplate ``

## `` CineAssemblyEditorFunctionLibrary:SetSchemaAssociatedAssetLabel ``

Устанавливает метку дескриптора связанного ресурса, соответствующего идентификатору ресурса в последовательности шаблона схемы.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetSchemaAssociatedAssetLabel ``

## `` CineAssemblyEditorFunctionLibrary:SetSchemaAssociatedAssetName ``

Устанавливает AssetName дескриптора связанного ресурса, соответствующего идентификатору ресурса в последовательности шаблона схемы.

`` /Script/CineAssemblyToolsEditor.CineAssemblyEditorFunctionLibrary:SetSchemaAssociatedAssetName ``

## `` CineAssemblyTakeRecorderSettings:CanEditAssemblySchema ``

Возвращает true, если для параметра TargetRecordClass готовых настроек дубля задано значение CineAssembly

`` /Script/CineAssemblyToolsEditor.CineAssemblyTakeRecorderSettings:CanEditAssemblySchema ``

## `` ProductionFunctionLibrary:AddProduction ``

Добавляет входное кинематографическое производство в список производств в настройках производства

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:AddProduction ``

## `` ProductionFunctionLibrary:ClearActiveProduction ``

Задаёт для кинематографического производства значение "Нет"

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:ClearActiveProduction ``

## `` ProductionFunctionLibrary:CreateAssembly ``

Примечание: предпочтительно использовать версию CreateAssembly из библиотеки функций редактора CineAssembly. Версия библиотеки производственных функций сохранена для обратной совместимости.

Создать новый ресурс CineAssembly, используя входную схему, уровень и метаданные.
Если для bUseDefaultNameFromSchema установлено значение true, название сборки по умолчанию из указанной схемы будет использоваться в качестве нового названия ресурса.
Важно, чтобы эта функция получала любые метаданные, необходимые для преобразования токенов присвоения имён ресурсам, чтобы корректно присваивались имена сборке и блокам SubAssemblies.

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:CreateAssembly ``

## `` ProductionFunctionLibrary:DeleteProduction ``

Удаляет Cinematic Production, соответствующий входному ProductionID, из списка Production Settings.

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:DeleteProduction ``

## `` ProductionFunctionLibrary:GetActiveProduction ``

Получить активное кинематографическое производство (если есть)

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:GetActiveProduction ``

## `` ProductionFunctionLibrary:GetAllProductions ``

Возвращает массив всех доступных кинематографических произведений

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:GetAllProductions ``

## `` ProductionFunctionLibrary:GetProduction ``

Получить кинематографическое производство, соответствующее входному ProductionID (если он существует)

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:GetProduction ``

## `` ProductionFunctionLibrary:GetProductionExtendedData ``

По заданному ProductionID и типу структуры расширенных данных возвращает объект расширенных данных для этого производства (если он будет найден).

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:GetProductionExtendedData ``

## `` ProductionFunctionLibrary:GetProductionSettings ``

Возвращает объект производственных настроек

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:GetProductionSettings ``

## `` ProductionFunctionLibrary:IsActiveProduction ``

Возвращает true, если входное значение ProductionID соответствует идентификатору текущего активного производства

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:IsActiveProduction ``

## `` ProductionFunctionLibrary:RenameProduction ``

Переименовывает производство видеоролика, соответствующее входному ProductionID

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:RenameProduction ``

## `` ProductionFunctionLibrary:SetActiveProduction ``

Задаёт входное производство как текущее активное производство
При отсутствии ввода для активного производства будет установлено "Нет"

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:SetActiveProduction ``

## `` ProductionFunctionLibrary:SetActiveProductionByID ``

Задаёт производство, соответствующее входному ProductionID как текущее активное производство

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:SetActiveProductionByID ``

## `` ProductionFunctionLibrary:SetProductionExtendedData ``

Для заданных ProductionID и расширенной структуры данных устанавливает данные структуры для этого производства.

`` /Script/CineAssemblyToolsEditor.ProductionFunctionLibrary:SetProductionExtendedData ``

