# PerformanceCaptureWorkflow

[Все модули](README.md)

## `` PCapBoneVisualiser:UpdateColor ``

Обновить цвет визуализатора кости.
@param NewColor Новый цвет, который будет назначен материалу.

`` /Script/PerformanceCaptureWorkflow.PCapBoneVisualiser:UpdateColor ``

## `` PCapDataTable:AddTableRow ``

Добавить новую заданную строку в таблицу данных.
@param NewRow — уникальное название новой строки.
@return bool Возвращает логическое значение с результатом выполнения операции.

`` /Script/PerformanceCaptureWorkflow.PCapDataTable:AddTableRow ``

## `` PCapDataTable:DuplicateTableRow ``

Дублировать новую заданную строку в таблицу данных.
@param SourceRow Строка для дублирования.
@param NewRow — уникальное название новой строки.
@return bool Возвращает логическое значение с результатом выполнения дублирования.

`` /Script/PerformanceCaptureWorkflow.PCapDataTable:DuplicateTableRow ``

## `` PCapDataTable:InsertTableRow ``

Вставить заданную новую строку в таблицу данных выше или ниже выбранной строки.
@param SelectedRow Целевая строка для вставки.
@param NewRow — уникальное название новой строки.
@param bAbove Вставить выше или ниже строки SelectedRow.
@return bool Возвращает логическое значение с результатом вставки новой строки.

`` /Script/PerformanceCaptureWorkflow.PCapDataTable:InsertTableRow ``

## `` PCapDataTable:RemoveTableRow ``

Удалить указанную строку из таблицы данных.
@param RowName Название строки, которую нужно удалить.
@return bool Возвращает логическое значение с результатом выполнения операции.

`` /Script/PerformanceCaptureWorkflow.PCapDataTable:RemoveTableRow ``

## `` PCapDataTable:UpdateTableRow ``

Обновляет существующую строку на месте (сохраняя порядок строк) или добавляет её, если она отсутствует.
В отличие от AddDataTableRow, эта функция не удаляет и не вставляет строку повторно, поэтому порядок сохраняется.
Совместимо только с исходно объявленными структурами PCapDataTable.
@param RowName Имя строки для обновления или добавления.
@param RowData Данные структуры для записи в строку.
@return true, если операция выполнена успешно (строка обновлена или создана); false, если произошла ошибка.

`` /Script/PerformanceCaptureWorkflow.PCapDataTable:UpdateTableRow ``

## `` PCapSessionTemplate:GetProductionName ``

Получите строку с названием производства.
@return Возвращает ProductionName

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:GetProductionName ``

## `` PCapSessionTemplate:GetRootFolder ``

Получить корневую папку.
@return Возвращает путь TemplateRootFolder.

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:GetRootFolder ``

## `` PCapSessionTemplate:GetSessionName ``

Получить название сеанса.
@return Возвращает строку с SessionName.

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:GetSessionName ``

## `` PCapSessionTemplate:SetProductionName ``

Задать строку новым с названием производства. Недопустимые символы файловой системы будут удалены
@param NewProductionName

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:SetProductionName ``

## `` PCapSessionTemplate:SetRootFolder ``

Задать корневую папку.

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:SetRootFolder ``

## `` PCapSessionTemplate:SetSessionName ``

Задать название сеанса
@param NewSessionName Строка с новым названием сеанса. Недопустимые символы файловой системы будут удалены.

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:SetSessionName ``

## `` PCapSessionTemplate:UpdateAllFields ``

Обновить все поля и удалить недопустимые символы.

`` /Script/PerformanceCaptureWorkflow.PCapSessionTemplate:UpdateAllFields ``

## `` PCapViewmodel:Initialize ``

Инициализировать модель просмотра. Реализовано в схеме.

`` /Script/PerformanceCaptureWorkflow.PCapViewmodel:Initialize ``

## `` PerformanceCaptureBPFunctionLibrary:GetAllActorsWithComponent ``

Найти все акторы в мире, содержащих хотя бы один экземпляр указанного класса компонента.
Эта операция выполняется очень медленно, потому что поиск выполняется среди всех акторов в мире.
@param        Component       Класс компонента, который нужно найти. Должен быть указан, иначе массив результатов будет пустым.
@param        OutActors       Выходной массив акторов указанного класса.

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureBPFunctionLibrary:GetAllActorsWithComponent ``

## `` PerformanceCaptureBPFunctionLibrary:SanitizeFileString ``

Возвращает строку, из которой удалены следующие символы: []<>{}1!"$£%^&*()+=;:,.?/\|\'@#~
@param       InString Строка, которую требуется очистить
@return      Возвращает очищенную строку

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureBPFunctionLibrary:SanitizeFileString ``

## `` PerformanceCaptureBPFunctionLibrary:SanitizePathString ``

Возвращает строку, из которой удалены следующие символы: []<>{}1!"$£%^&*()+=;:,.?\|\'@#~ Обратите внимание, что разделители пути к файлу сохранены
@param       InString Строка, которую требуется очистить
@return      Очищенная строка

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureBPFunctionLibrary:SanitizePathString ``

## `` PerformanceCaptureSettings:GetPerformanceCaptureSettings ``

Получить UObject настроек записи актёрской игры
@return Возвращает объект настроек.

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSettings:GetPerformanceCaptureSettings ``

## `` PerformanceCaptureSettings:SetDefaultSessionTemplate ``

Задать шаблон сеанса по умолчанию в настройках записи мимики.
@param NewSessionTemplate Ссылка на ресурс данных шаблона сеанса

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSettings:SetDefaultSessionTemplate ``

## `` PerformanceCaptureSettings:SetProductionTable ``

Установить таблицу производства в настройках записи актёрской игры.
@param NewDataTable Ссылка на таблицу данных. Должна быть структурного типа FPCapProduction.

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSettings:SetProductionTable ``

## `` PerformanceCaptureSettings:SetSessionTable ``

Задать таблицу сеансов в настройках записи актёрской игры.
@param NewDataTable Ссылка на таблицу данных. Должна быть структурного типа FPCapSession.

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSettings:SetSessionTable ``

## `` PerformanceCaptureSettings:ShowPerformanceCaptureProjectSettings ``

Открывает панель настроек проекта и отображает раздел записи актёрской игры.

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSettings:ShowPerformanceCaptureProjectSettings ``

## `` PerformanceCaptureSubsystem:GetDatabaseHelper ``

Получить помощник для работы с базой данных записи актёрской игры.
@return Возвращает объект Databasehelper

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSubsystem:GetDatabaseHelper ``

## `` PerformanceCaptureSubsystem:GetViewModelCollection ``

Получить коллекцию моделей просмотра для записи актёрской игры.
@return Возвращает коллекцию моделей просмотра для записи актёрской игры.

`` /Script/PerformanceCaptureWorkflow.PerformanceCaptureSubsystem:GetViewModelCollection ``

