# SlateScriptingCommands

[Все модули](README.md)

## `` UICommandsScriptingSubsystem:CanExecuteCommands ``

Проверяет, могут ли выполняться команды, зарегистрированные в подсистеме

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:CanExecuteCommands ``

## `` UICommandsScriptingSubsystem:CanSetExecuteCommands ``

Проверяет, могут ли выполняться команды в заданном наборе. Будет также проверять CanExecuteCommands в глобальной области применения

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:CanSetExecuteCommands ``

## `` UICommandsScriptingSubsystem:DefaultCanExecuteAction ``

Делегат по умолчанию для проверки возможности выполнения команды (если пользователь не указал конкретный делегат).
@return Возвращает true, если указанный набор и все команды подсистемы включены

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:DefaultCanExecuteAction ``

## `` UICommandsScriptingSubsystem:GetAvailableContexts ``

Получает список названий для всех контекстов, зарегистрированных на данный момент в подсистеме.
Не проверяет привязку контекстов к какому-либо списку команд интерфейса.

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:GetAvailableContexts ``

## `` UICommandsScriptingSubsystem:GetBindingCountForContext ``

Получает количество списков команд интерфейса, зарегистрированных в этом контексте через подсистему.
Списки команд интерфейса обычно используются для привязки списка команд, связанных с одним интерфейсом (например, с одним окном просмотра).

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:GetBindingCountForContext ``

## `` UICommandsScriptingSubsystem:GetRegisteredCommands ``

Получает список информации о командах для всех команд, зарегистрированных в данный момент в подсистеме

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:GetRegisteredCommands ``

## `` UICommandsScriptingSubsystem:HandleCanExecuteAction ``

Делегат, используемый для проверки возможности выполнения команды.
@return Возвращает true, если указанный делегат возвращает true и указанный набор и все команды подсистемы включены

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:HandleCanExecuteAction ``

## `` UICommandsScriptingSubsystem:HandleExecuteAction ``

Делегат, привязанный к зарегистрированным командам. Будет передавать данные обратно заданному динамическому делегату

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:HandleExecuteAction ``

## `` UICommandsScriptingSubsystem:IsCommandRegistered ``

Проверяет, зарегистрирована ли указанная команда в подсистеме. Используя имя, набор и контекст для сравнения

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:IsCommandRegistered ``

## `` UICommandsScriptingSubsystem:IsCommandSetRegistered ``

Проверяет, зарегистрирован ли указанный набор в настоящее время в подсистеме

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:IsCommandSetRegistered ``

## `` UICommandsScriptingSubsystem:IsContextRegistered ``

Проверяет, зарегистрирован ли контекст с данным названием в подсистеме
При этом не проверяется, привязан ли контекст к какому-либо списку команд интерфейса.

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:IsContextRegistered ``

## `` UICommandsScriptingSubsystem:IsInputChordMapped ``

Проверяет, привязано ли уже данное сочетание клавиш к команде в заданном контексте.
Включает команды, не зарегистрированные через подсистему.

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:IsInputChordMapped ``

## `` UICommandsScriptingSubsystem:RegisterCommand ``

Регистрирует команду в заданном контексте и наборе.
Набор должен быть предварительно зарегистрирован.
@param       CommandInfo                     Информация о команде, такая как название, метка, описание и сочетание клавиш.
@param       OnExecuteCommand        Делегат, который должен быть выполнен для обработки данной команды.
@param       bOverrideExisting       Необходимость переопределять существующую команду с соответствующими контекстом, набором и названием
@return Была или нет команда успешно зарегистрирована

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:RegisterCommand ``

## `` UICommandsScriptingSubsystem:RegisterCommandChecked ``

Регистрирует команду в заданном контексте и наборе.
Набор должен быть предварительно зарегистрирован.
@param       CommandInfo                             Информация о команде, такая как название, метка, описание и сочетание клавиш.
@param       OnExecuteCommand                Делегат, который должен быть выполнен для обработки данной команды.
@param       OnCanExecuteCommand     Делегат, который должен быть выполнен для проверки возможности выполнения данной команды.
@param       bOverrideExisting               Необходимость переопределять существующую команду с соответствующими контекстом, набором и названием
@return Была или нет команда успешно зарегистрирована

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:RegisterCommandChecked ``

## `` UICommandsScriptingSubsystem:RegisterCommandSet ``

Регистрирует новый набор команд
@return Возвращает информацию о том, был ли уже создан такой набор и был ли он успешно зарегистрирован

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:RegisterCommandSet ``

## `` UICommandsScriptingSubsystem:SetCanExecuteCommands ``

Устанавливает, могут ли выполняться команды, зарегистрированные в подсистеме

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:SetCanExecuteCommands ``

## `` UICommandsScriptingSubsystem:SetCanSetExecuteCommands ``

Включает или отключает выполнение команд, зарегистрированных в рамках данного набора

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:SetCanSetExecuteCommands ``

## `` UICommandsScriptingSubsystem:UnregisterAllSets ``

Отменяет регистрацию всех динамически зарегистрированных команд во всех контекстах и наборах.
@warning Это действие приведёт к отмене регистрации всех команд, зарегистрированных в этой подсистеме на данный момент

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:UnregisterAllSets ``

## `` UICommandsScriptingSubsystem:UnregisterCommand ``

Отменяет регистрацию ранее зарегистрированной команды. Для сравнения будут использоваться название, набор и контекст команды.
@return Статус отмены регистрации команды.

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:UnregisterCommand ``

## `` UICommandsScriptingSubsystem:UnregisterCommandSet ``

Отменяет регистрацию соответствующего набора команд вместе со всеми зарегистрированными в нём командами
@return Констатация существования или отсутствия набора команд и успешной отмены его регистрации

`` /Script/SlateScriptingCommands.UICommandsScriptingSubsystem:UnregisterCommandSet ``

