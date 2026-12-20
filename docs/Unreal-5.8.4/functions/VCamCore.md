# VCamCore

[Все модули](README.md)

## `` GameplayViewTargetPolicy:DeterminePlayerControllers ``

Вызывается, если необходимо применить политику: когда активация поставщика на выходе меняется в мире игры.
@return Контроллеры игрока, для которых следует установить цель просмотра на камере поставщика на выходе. Обычно содержит 1 элемент, но при необходимости вы можете вернуть больше.

`` /Script/VCamCore.GameplayViewTargetPolicy:DeterminePlayerControllers ``

## `` GameplayViewTargetPolicy:UpdateViewTarget ``

Вызывается сразу после обновления цели просмотра для контроллера игрока, которая ранее была возвращена DeterminePlayerController.

Реализация по умолчанию задаёт цель просмотра без смешивания. Можно переопределить, чтобы выполнить смешивание или дополнительные действия.
Также вызывается, когда ответственный поставщик выходных данных деактивирован (поэтому, возможно, следует сбросить цель просмотра, чтобы она стала предыдущей пешкой контроллера игрока).

`` /Script/VCamCore.GameplayViewTargetPolicy:UpdateViewTarget ``

## `` PromptClientForStringAsyncAction:PromptClientForString ``

Запросить значение строки у клиента VCam.

@param VCamComponent Компонент VCam, транслирующий видео на клиент.
@param PromptTitle Заголовок диалоговой строки, показываемой пользователю. Если пустой, то будет использоваться заголовок по умолчанию.
@param DefaultValue Строка по умолчанию, записываемая в текстовое поле клиента.

`` /Script/VCamCore.PromptClientForStringAsyncAction:PromptClientForString ``

## `` VCamBlueprintModifier:GetInputMappingContextAndPriority ``

Эта функция не работает преднамеренно, чтобы можно было очистить контексты ввода
Переместите все предыдущие значения в новые свойства в "Значения класса по умолчанию"

`` /Script/VCamCore.VCamBlueprintModifier:GetInputMappingContextAndPriority ``

## `` VCamBlueprintModifier:OnApply ``

Вызывается в каждый такт для обновления модификатора.

`` /Script/VCamCore.VCamBlueprintModifier:OnApply ``

## `` VCamComponent:AddInputProfileWithCurrentlyActiveMappings ``

Пытается добавить новый профиль ввода в настройки ввода VCam и заполняет его доступными для назначения ключами активного игрока
Примечание: набор доступных назначаемых ключей активного игрока может быть больше набора назначаемых элементов в профиле ввода компонента

Эта функция может обновлять существующий профиль, она добавляет новые ключи, которые в настоящий момент отсутствуют в профиле, но не удаляет существующие назначения
Возвращает информацию о том, было ли успешно выполнено добавление в профиль или обновление данных в нём

`` /Script/VCamCore.VCamComponent:AddInputProfileWithCurrentlyActiveMappings ``

## `` VCamComponent:AddModifier ``

Добавляет модификатор в стек с указанным именем.
Если это имя уже используется, то модификатор не будет добавлен.
Возвращает созданный модификатор, если операция добавления прошла успешно

`` /Script/VCamCore.VCamComponent:AddModifier ``

## `` VCamComponent:AddOutputProvider ``

***************** Доступ к поставщику вывода *******************

`` /Script/VCamCore.VCamComponent:AddOutputProvider ``

## `` VCamComponent:GetAllModifierNames ``

Возвращает все названия модификаторов, используемые для идентификации точек подключения.

`` /Script/VCamCore.VCamComponent:GetAllModifierNames ``

## `` VCamComponent:GetAllModifiers ``

Возвращает все модификаторы в стеке компонента
Примечание: возможно, не все модификаторы будут действительными (например, если пользователь не установил класс для модификатора на панели «Сведения»)

`` /Script/VCamCore.VCamComponent:GetAllModifiers ``

## `` VCamComponent:GetAllPlayerMappableActionKeyMappings ``

Выполняет поиск в текущей активной системе ввода всех зарегистрированных назначений клавиш, помеченных как назначаемые игроком.

`` /Script/VCamCore.VCamComponent:GetAllPlayerMappableActionKeyMappings ``

## `` VCamComponent:GetInputDeviceSettings ``

Получает текущие настройки устройства ввода, которые используются (если этот компонент включён) или будут использоваться (если он не включён).

`` /Script/VCamCore.VCamComponent:GetInputDeviceSettings ``

## `` VCamComponent:GetInputVCamSubsystem ``

Получает подсистему, отвечающую за обработку ввода.

`` /Script/VCamCore.VCamComponent:GetInputVCamSubsystem ``

## `` VCamComponent:GetLiveLinkDataForCurrentFrame ``

@return Возвращает сведения о наличии или отсутствии в LiveLinkData действительного результата.

`` /Script/VCamCore.VCamComponent:GetLiveLinkDataForCurrentFrame ``

## `` VCamComponent:GetModifierByIndex ``

Возвращает модификатор в стеке с заданным индексом, если он существует.

`` /Script/VCamCore.VCamComponent:GetModifierByIndex ``

## `` VCamComponent:GetModifierByName ``

Пытается найти модификатор в стеке с заданным именем. Возвращаемый модификатор должен быть проверен перед использованием.

`` /Script/VCamCore.VCamComponent:GetModifierByName ``

## `` VCamComponent:GetModifierContext ``

Получить текущий контекст модификатора
@return Возвращает текущий контекст

`` /Script/VCamCore.VCamComponent:GetModifierContext ``

## `` VCamComponent:GetModifiersByClass ``

Учитывая определённый класс модификатора, возвращает список соответствующих модификаторов

`` /Script/VCamCore.VCamComponent:GetModifiersByClass ``

## `` VCamComponent:GetModifiersByInterface ``

Учитывая определённый класс интерфейса, возвращает список соответствующих модификаторов

`` /Script/VCamCore.VCamComponent:GetModifiersByInterface ``

## `` VCamComponent:GetPlayerMappedKey ``

Ищет в текущей активной системе ввода текущую клавишу, сопоставленную данному сопоставлению ввода
Если нет клавиши, сопоставленной игроком, то возвращается EKeys::Invalid.

`` /Script/VCamCore.VCamComponent:GetPlayerMappedKey ``

## `` VCamComponent:GetRole ``

***************** Блоки получения и задания значений схем *******************

`` /Script/VCamCore.VCamComponent:GetRole ``

## `` VCamComponent:GetSubsystemArray ``

Получает все подсистемы, реализующие этот интерфейс

`` /Script/VCamCore.VCamComponent:GetSubsystemArray ``

## `` VCamComponent:GetVCamWorld ``

Получает объект UWorld из компонента виртуальной камеры

`` /Script/VCamCore.VCamComponent:GetVCamWorld ``

## `` VCamComponent:InjectInputForAction ``

Внедряет действие ввода.

`` /Script/VCamCore.VCamComponent:InjectInputForAction ``

## `` VCamComponent:InjectInputVectorForAction ``

Внедряет вектор ввода для действия.

`` /Script/VCamCore.VCamComponent:InjectInputVectorForAction ``

## `` VCamComponent:InsertModifier ``

Вставляет модификатор в стек с указанным именем и индексом.
Если это имя уже используется, то модификатор не будет добавлен.
Индекс должен находиться в диапазоне от нуля до количества существующих модификаторов включительно.
Возвращает созданный модификатор, если операция добавления прошла успешно.

`` /Script/VCamCore.VCamComponent:InsertModifier ``

## `` VCamComponent:IsEnabled ``

@return VCamComponent будет обновляться в каждом кадре

`` /Script/VCamCore.VCamComponent:IsEnabled ``

## `` VCamComponent:RegisterObjectForInput ``

Регистрирует заданный объект с помощью компонента ввода VCamComponent
Это обеспечивает корректную работу динамических привязок ввода, таких как события ввода в схемах Blueprint
Примечание: обязательно вызовите UnregisterObjectForInput, когда закончите работу с объектом,
в противном случае события ввода будут генерироваться до тех пор, пока функция очистки памяти фактически не уничтожит объект

@param Object Регистрируемый объект

`` /Script/VCamCore.VCamComponent:RegisterObjectForInput ``

## `` VCamComponent:RemoveAllModifiers ``

Удалить все модификаторы из стека.

`` /Script/VCamCore.VCamComponent:RemoveAllModifiers ``

## `` VCamComponent:RemoveModifier ``

@return Возвращает сведения об успешном удалении модификатора

`` /Script/VCamCore.VCamComponent:RemoveModifier ``

## `` VCamComponent:RemoveModifierByIndex ``

@return Возвращает сведения об успешном удалении модификатора

`` /Script/VCamCore.VCamComponent:RemoveModifierByIndex ``

## `` VCamComponent:RemoveModifierByName ``

@return Возвращает сведения об успешном удалении модификатора.

`` /Script/VCamCore.VCamComponent:RemoveModifierByName ``

## `` VCamComponent:SaveCurrentInputProfileToSettings ``

Сохраняет текущие настройки профиля ввода в настройках ввода виртуальной камеры, используя указанное название профиля

`` /Script/VCamCore.VCamComponent:SaveCurrentInputProfileToSettings ``

## `` VCamComponent:SetEnabled ``

Определяет необходимость для VCamComponent обновляться в каждом кадре

`` /Script/VCamCore.VCamComponent:SetEnabled ``

## `` VCamComponent:SetInputDeviceSettings ``

Передаёт настройки устройств вводу пользователя. При этом ввод фильтруется/используется иным образом.

`` /Script/VCamCore.VCamComponent:SetInputDeviceSettings ``

## `` VCamComponent:SetInputProfileFromName ``

Пытается применить настройки назначения клавиш из профиля ввода, определённого в настройках ввода VCam
Возвращает информацию о нахождении и возможности применения профиля

`` /Script/VCamCore.VCamComponent:SetInputProfileFromName ``

## `` VCamComponent:SetModifierContextClass ``

Задаёт контекст модификатора для нового экземпляра предоставленного класса
@param ContextClass Класс, на основе которого создаётся контекст
@param CreatedContext Созданный контекст, может быть недействительным, если класс контекста имел значение "Нет"

`` /Script/VCamCore.VCamComponent:SetModifierContextClass ``

## `` VCamComponent:SetModifierIndex ``

Перемещает существующий модификатор в стек из текущего индекса к новому индексу

`` /Script/VCamCore.VCamComponent:SetModifierIndex ``

## `` VCamComponent:SetOutputProviderIndex ``

Перемещает существующий поставщик вывода в стек из текущего индекса к новому индексу

`` /Script/VCamCore.VCamComponent:SetOutputProviderIndex ``

## `` VCamComponent:UnregisterObjectForInput ``

Отменяет регистрацию заданного объекта с компонентом ввода VCamComponent.

@param Object Объект, регистрация которого отменяется

`` /Script/VCamCore.VCamComponent:UnregisterObjectForInput ``

## `` VCamCoreScriptingFunctionLibrary:AddCanActivateOutputProviderDelegate ``

Добавить делегат, с помощью которого вы можете решить, нужно активировать поставщик вывода или нет.

`` /Script/VCamCore.VCamCoreScriptingFunctionLibrary:AddCanActivateOutputProviderDelegate ``

## `` VCamCoreScriptingFunctionLibrary:RemoveCanActivateOutputProviderDelegate ``

Удаляет все делегаты решения об активации, которые ранее были привязаны к объекту поставщика.

`` /Script/VCamCore.VCamCoreScriptingFunctionLibrary:RemoveCanActivateOutputProviderDelegate ``

## `` VCamInputSettings:GetInputProfileNames ``

@return Все настроенные профили

`` /Script/VCamCore.VCamInputSettings:GetInputProfileNames ``

## `` VCamInputSettings:GetVCamInputSettings ``

Получает объект настроек.

`` /Script/VCamCore.VCamInputSettings:GetVCamInputSettings ``

## `` VCamInputSettings:SetDefaultInputProfile ``

Задаёт DefaultInputProfile и сохраняет его в конфигурацию.

`` /Script/VCamCore.VCamInputSettings:SetDefaultInputProfile ``

## `` VCamInputSettings:SetInputProfiles ``

Обновляет InputProfiles и сохраняет их в конфигурации.

`` /Script/VCamCore.VCamInputSettings:SetInputProfiles ``

## `` VCamModifier:GetStackEntryName ``

Получает название модификатора в связанном стеке модификаторов

`` /Script/VCamCore.VCamModifier:GetStackEntryName ``

## `` VCamModifier:SetStackEntryName ``

Устанавливает название модификатора в связанном стеке модификаторов.
Возвращает двоичное значение для

`` /Script/VCamCore.VCamModifier:SetStackEntryName ``

## `` VCamOutputProviderBase:CanToggleActivation ``

@return Разрешено или нет переключать состояние активации (true -> false, false -> true) источника этого выхода.

`` /Script/VCamCore.VCamOutputProviderBase:CanToggleActivation ``

## `` VCamOutputProviderBase:GetFinalOutputRenderTarget ``

Получить текущую цель TexturRenderTarget2D для поставщика вывода. Это значение может быть пустым (null).

`` /Script/VCamCore.VCamOutputProviderBase:GetFinalOutputRenderTarget ``

## `` VCamOutputProviderBase:IsActive ``

Возвращает сведения, активен ли этот поставщик вывода в данный момент

`` /Script/VCamCore.VCamOutputProviderBase:IsActive ``

## `` VCamOutputProviderBase:IsInitialized ``

Возвращает информацию, был ли этот поставщик вывода инициализирован

`` /Script/VCamCore.VCamOutputProviderBase:IsInitialized ``

## `` VCamOutputProviderBase:SetActive ``

Вызывается для включения/выключения этого поставщика вывода

`` /Script/VCamCore.VCamOutputProviderBase:SetActive ``

## `` VCamOutputProviderBase:SetFinalOutputRenderTarget ``

Задать текущую цель TexturRenderTarget2D для поставщика вывода. Допустимы пустые значения.

`` /Script/VCamCore.VCamOutputProviderBase:SetFinalOutputRenderTarget ``

## `` VCamOutputProviderCreatedWidget:ReceiveOutputProvider ``

Вызывается, чтобы оповестить виджеты о поставщике вывода, который их создал.

`` /Script/VCamCore.VCamOutputProviderCreatedWidget:ReceiveOutputProvider ``

## `` VCamStateSwitcherWidget:SetCurrentState ``

Переключается в заданное состояние — если переход состояния допустим, будет вызван метод UpdateConnectionTargets.
Если CurrentState == NewState, данный вызов игнорируется (кроме случаев, когда bForceUpdate == true).

@param NewState Состояние, на которое нужно переключиться
@param bForceUpdate Вызвать UpdateConnectionTargets, даже если CurrentState == NewState
@param bReinitializeConnections Параметр для передачи в UpdateConnectionTargets. Если true, то вызывается ReinitializeConnections.

`` /Script/VCamCore.VCamStateSwitcherWidget:SetCurrentState ``

## `` VCamUIFunctionLibrary:GetConnectedInputAction_VCamConnection ``

Получает действие ввода подключения для заданного подключения VCam
Возвращённое действие ввода будет гарантированно действительным только в случае, если IsConnected() будет иметь значение true И ПРИ ЭТОМ в настройках подключения VCam будет задано требование действия ввода
Если для подключения VCam не требуется действие ввода, то в некоторых случаях может возвращаться допустимое действие, если точка подключения
имеет привязанное действие ввода (однако это нужно проверять вручную)

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectedInputAction_VCamConnection ``

## `` VCamUIFunctionLibrary:GetConnectedInputAction_VCamWidget ``

Получает действие ввода, сопоставленное с ConnectionId в виджете.

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectedInputAction_VCamWidget ``

## `` VCamUIFunctionLibrary:GetConnectedModifier_VCamConnection ``

Получает связанный модификатор для заданного подключения VCam
Возвращённый модификатор гарантировано будет действительным, если IsConnected() будет иметь значение true

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectedModifier_VCamConnection ``

## `` VCamUIFunctionLibrary:GetConnectedModifier_VCamWidget ``

Получает модификатор, связанный с ConnectionId в виджете.

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectedModifier_VCamWidget ``

## `` VCamUIFunctionLibrary:GetConnectionByName_VCamWidget ``

Получает подключение по его идентификатору.

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectionByName_VCamWidget ``

## `` VCamUIFunctionLibrary:GetConnectionPointName_VCamConnection ``

Получает название связанной точки подключения для заданного подключения VCam.
Если для IsConnected() установлено значение false, возвращается значение "Нет"

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectionPointName_VCamConnection ``

## `` VCamUIFunctionLibrary:GetConnectionPointName_VCamWidget ``

Получает точку подключения, к которой ConnectionId пытается подключиться в виджете.

`` /Script/VCamCore.VCamUIFunctionLibrary:GetConnectionPointName_VCamWidget ``

## `` VCamUIFunctionLibrary:IsConnected_VCamConnection ``

Проверяет, успешно ли установлено соединение с определённой VCam.
Если этот метод возвращает true, то можно считать, что связанный модификатор для соединения действителен для использования

`` /Script/VCamCore.VCamUIFunctionLibrary:IsConnected_VCamConnection ``

## `` VCamUIFunctionLibrary:IsConnected_VCamWidget ``

Проверяет, подключён ли элемент ConnectionId к виджету.

`` /Script/VCamCore.VCamUIFunctionLibrary:IsConnected_VCamWidget ``

## `` VCamWidget:OnConnectionUpdated ``

Событие, вызываемое, когда конкретное соединение было обновлено

Нельзя гарантировать, что соединение будет успешным, поэтому перед использованием
связанного модификатора или действия следует проверить успешность подключения

`` /Script/VCamCore.VCamWidget:OnConnectionUpdated ``

## `` VCamWidget:PostConnectionsInitialized ``

Событие, вызываемое после инициализации или повторной инициализации всех подключений

`` /Script/VCamCore.VCamWidget:PostConnectionsInitialized ``

## `` VCamWidget:ReinitializeConnections ``

Пытается использовать кэшированный компонент VCam для инициализации подключений.
Возвращает true, если для инициализации использовался действительный компонент VCam

`` /Script/VCamCore.VCamWidget:ReinitializeConnections ``

## `` VCamWidget:UpdateConnectionTargets ``

Просматривает набор соединений в этом виджете и при обнаружении подходящего названия соединения попытается обновить целевой объект соединения.
Если новая цель совпадает со старой, обновление не производится.
Эта функция может повторно инициализировать соединения виджета, если был обновлён 1 или более целевых объектов.

*Примечание: если название соединения в карте NewConnectionTargets не найдено среди соединений виджета, оно игнорируется
новые соединения не будут созданы, и никакие не будут удалены

`` /Script/VCamCore.VCamWidget:UpdateConnectionTargets ``

