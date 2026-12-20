# CommonUI

[Все модули](README.md)

## `` CommonActionWidget:GetIcon ``

Концевой UWidget

`` /Script/CommonUI.CommonActionWidget:GetIcon ``

## `` CommonActivatableWidget:BP_GetDesiredFocusTarget ``

Реализовать для того, чтобы сосредоточиться на определённом виджете, если/когда эта активация станет основным активным виджетом.
Примечание: это резервное значение используется только в том случае, если наследование от родительского собственного класса не предоставляет цели.

`` /Script/CommonUI.CommonActivatableWidget:BP_GetDesiredFocusTarget ``

## `` CommonActivatableWidget:BP_GetDesiredInputConfig ``

Реализовать, чтобы предоставить конфигурацию ввода для использования при активации этого виджета. Обратите внимание: когда все виджеты
деактивированы, CommonUI не будет пытаться автоматически восстанавливать конфигурацию ввода до того, как был активирован какой-либо виджет.
Примечание: это резервное значение используется только в том случае, если наследование от родительского нативного класса не предоставляет конфигурации ввода.

`` /Script/CommonUI.CommonActivatableWidget:BP_GetDesiredInputConfig ``

## `` CommonActivatableWidget:BP_OnHandleBackAction ``

Переопределите в реализациях BP, чтобы предоставить пользовательское поведение при получении обратного действия
Примечание: вызывается только в том случае, если нативный код в базовом классе не обработал его в NativeOnHandleBackAction

`` /Script/CommonUI.CommonActivatableWidget:BP_OnHandleBackAction ``

## `` CommonActivatableWidget:BindVisibilityToActivation ``

Привязать видимость к активации другого виджета, используется для того, чтобы коллизии с использованием мыши имели ту же модель поведения, что и навигация посредством командной строки в контексте активации
Немедленно обновляет видимость с учётом активации привязанного виджета и значений видимости, заданных параметром SetBindVisibilities.

@param       ActivatableWidget               Виджет, активация которого меняет значение видимости

`` /Script/CommonUI.CommonActivatableWidget:BindVisibilityToActivation ``

## `` CommonActivatableWidget:ClearFocusRestorationTarget ``

Очищает кэшированную цель фокусировки, устанавливаемой, когда bAutoRestoreFocus имеет значение true

`` /Script/CommonUI.CommonActivatableWidget:ClearFocusRestorationTarget ``

## `` CommonActivatableWidget:GetDesiredFocusTarget ``

Возвращает требуемый виджет для фокусировки при активации этого виджета.

`` /Script/CommonUI.CommonActivatableWidget:GetDesiredFocusTarget ``

## `` CommonActivatableWidget:RequestRefreshFocus ``

Попросить переустановить фокус на текущую цель DesiredFocusTarget,
но только если узел в данный момент является самым крайним активным узлом (без смещения).
Это пригодится в таких сложных случаях, когда: кнопки анимируются за пределами экрана,
или кнопки глубоко вложены в иерархию с множеством переключателей, и было бы ресурсозатратно
обернуть каждый элемент в CommonActivatableWidget.

`` /Script/CommonUI.CommonActivatableWidget:RequestRefreshFocus ``

## `` CommonActivatableWidget:SetBindVisibilities ``

Настройки видимости, применяемые при активации связанных виджетов в BindVisibilityToActivation.

@param       OnActivatedVisibility   — Видимость активных связанных виджетов
@param       OnDeactivatedVisibility — Видимость неактивных связанных виджетов; не используется, если видимость этого виджета изменяется при активации/деактивации
@param       bInAllActive                    — True, если переключение на видимость при активации происходит только когда все связанные виджеты активны

`` /Script/CommonUI.CommonActivatableWidget:SetBindVisibilities ``

## `` CommonActivatableWidgetContainerBase:BP_AddWidget ``

Добавляет в контейнер виджет заданного класса.
Все добавленные в контейнер виджеты заносятся в пул, чтобы вызывающая сторона не пыталась кэшировать и повторно использовать созданный виджет.

В контейнер можно одновременно добавлять несколько экземпляров одного класса, поэтому возврат всех экземпляров, созданных в прошлом,
в этот раз не гарантируется.

На практике не следует считать, что все предыдущие состояния создавались для возвращённого виджета, поэтому нужно каждый раз задавать соответствующие свойства.

`` /Script/CommonUI.CommonActivatableWidgetContainerBase:BP_AddWidget ``

## `` CommonAnimatedSwitcher:IsTransitionPlaying ``

Воспроизводит ли переключатель анимацию перехода?

`` /Script/CommonUI.CommonAnimatedSwitcher:IsTransitionPlaying ``

## `` CommonButtonBase:DisableButtonWithReason ``

Отключает эту кнопку с указанием причины (используйте вместо SetIsEnabled)

`` /Script/CommonUI.CommonButtonBase:DisableButtonWithReason ``

## `` CommonButtonBase:GetConvertInputActionToHold ``

По умолчанию, если для bRequiresHold задано значение true, для связанного действия ввода также будет необходимо удержание.
Связанное действие ввода будет использовать значения удержания строки независимо от состояния строки bRequiresHold.

`` /Script/CommonUI.CommonButtonBase:GetConvertInputActionToHold ``

## `` CommonButtonBase:GetCurrentButtonPadding ``

@return Возвращает текущее заполнение кнопки, соответствующее текущему размеру и состоянию выбора

`` /Script/CommonUI.CommonButtonBase:GetCurrentButtonPadding ``

## `` CommonButtonBase:GetCurrentCustomPadding ``

@return Возвращает настраиваемое заполнение, соответствующее текущему размеру и состоянию выбора

`` /Script/CommonUI.CommonButtonBase:GetCurrentCustomPadding ``

## `` CommonButtonBase:GetCurrentTextStyle ``

@return Возвращает стиль текста, соответствующий текущему размеру и состоянию выбора

`` /Script/CommonUI.CommonButtonBase:GetCurrentTextStyle ``

## `` CommonButtonBase:GetCurrentTextStyleClass ``

@return Возвращает класс стиля текста, соответствующий текущему размеру и состоянию выбора

`` /Script/CommonUI.CommonButtonBase:GetCurrentTextStyleClass ``

## `` CommonButtonBase:GetEnhancedInputAction ``

Получает соответствующее установленное действие расширенного ввода

`` /Script/CommonUI.CommonButtonBase:GetEnhancedInputAction ``

## `` CommonButtonBase:GetInputAction ``

Получает соответствующее установленное действие ввода

`` /Script/CommonUI.CommonButtonBase:GetInputAction ``

## `` CommonButtonBase:GetIsFocusable ``

Получает флаг bIsFocusable

`` /Script/CommonUI.CommonButtonBase:GetIsFocusable ``

## `` CommonButtonBase:GetLocked ``

@returns Возвращает значение True, если кнопка в данный момент заблокирована, в противном случае False

`` /Script/CommonUI.CommonButtonBase:GetLocked ``

## `` CommonButtonBase:GetRequiredHoldTime ``

Возвращает требуемое время удержания для выполнения действий активации.

`` /Script/CommonUI.CommonButtonBase:GetRequiredHoldTime ``

## `` CommonButtonBase:GetRequiresHold ``

Возвращает значение true, если у этой кнопки есть поведение удержания, даже если отсутствует возможность удержания для действия активации.

`` /Script/CommonUI.CommonButtonBase:GetRequiresHold ``

## `` CommonButtonBase:GetSelected ``

@returns Возвращает True, если кнопка выбрана, в противном случае False

`` /Script/CommonUI.CommonButtonBase:GetSelected ``

## `` CommonButtonBase:GetShouldSelectUponReceivingFocus ``

Получить информацию, должна ли кнопка становиться выбранной при фокусировке

`` /Script/CommonUI.CommonButtonBase:GetShouldSelectUponReceivingFocus ``

## `` CommonButtonBase:GetSingleMaterialStyleMID ``

Возвращает динамический экземпляр материала, используемого для этой кнопки, если используется один стиль материала.

`` /Script/CommonUI.CommonButtonBase:GetSingleMaterialStyleMID ``

## `` CommonButtonBase:GetStyle ``

@Returns Возвращает текущий стиль кнопки

`` /Script/CommonUI.CommonButtonBase:GetStyle ``

## `` CommonButtonBase:HandleButtonClicked ``

Функция обработчика, присвоенная нажатию базовой кнопки.

`` /Script/CommonUI.CommonButtonBase:HandleButtonClicked ``

## `` CommonButtonBase:HandleButtonPressed ``

Вспомогательная функция, присвоенная базовой кнопке при нажатии

`` /Script/CommonUI.CommonButtonBase:HandleButtonPressed ``

## `` CommonButtonBase:HandleButtonReleased ``

Вспомогательная функция, присвоенная базовой кнопке при отпускании

`` /Script/CommonUI.CommonButtonBase:HandleButtonReleased ``

## `` CommonButtonBase:HandleFocusLost ``

Вспомогательная функция, присвоенная базовой кнопке при потере фокуса

`` /Script/CommonUI.CommonButtonBase:HandleFocusLost ``

## `` CommonButtonBase:HandleFocusReceived ``

Вспомогательная функция, присвоенная базовой кнопке при фокусировке

`` /Script/CommonUI.CommonButtonBase:HandleFocusReceived ``

## `` CommonButtonBase:IsInteractionEnabled ``

Доступна ли для нажатия эта кнопка в данный момент? (используйте вместо GetIsEnabled)

`` /Script/CommonUI.CommonButtonBase:IsInteractionEnabled ``

## `` CommonButtonBase:IsPressed ``

Нажата ли эта кнопка в данный момент?

`` /Script/CommonUI.CommonButtonBase:IsPressed ``

## `` CommonButtonBase:NativeOnActionProgress ``

Привязано к ходу выполнения удержания назначенной клавиши при действии ввода

`` /Script/CommonUI.CommonButtonBase:NativeOnActionProgress ``

## `` CommonButtonBase:NativeOnHoldProgress ``

Привязано к ходу выполнения удержания, не связанному с назначенной клавишей

`` /Script/CommonUI.CommonButtonBase:NativeOnHoldProgress ``

## `` CommonButtonBase:NativeOnHoldProgressRollback ``

Привязано к откату хода выполнения удержания, не связанному с назначенной клавишей

`` /Script/CommonUI.CommonButtonBase:NativeOnHoldProgressRollback ``

## `` CommonButtonBase:OnActionComplete ``

Обратный вызов, запускаемый после завершения событий удержания

`` /Script/CommonUI.CommonButtonBase:OnActionComplete ``

## `` CommonButtonBase:OnActionProgress ``

Обратный вызов инициируется непрерывно при взаимодействиях удержания

`` /Script/CommonUI.CommonButtonBase:OnActionProgress ``

## `` CommonButtonBase:OnCurrentTextStyleChanged ``

Позволяет производным классам предпринимать действия, когда изменяется текущий стиль текста

`` /Script/CommonUI.CommonButtonBase:OnCurrentTextStyleChanged ``

## `` CommonButtonBase:OnInputMethodChanged ``

Вызывается через делегат, когда изменяется метод ввода

`` /Script/CommonUI.CommonButtonBase:OnInputMethodChanged ``

## `` CommonButtonBase:OnTriggeredInputActionChanged ``

При изменении строки данных таблицы действия ввода запускается обратный вызов

`` /Script/CommonUI.CommonButtonBase:OnTriggeredInputActionChanged ``

## `` CommonButtonBase:OnTriggeringEnhancedInputActionChanged ``

Обратный вызов, срабатывающий при изменении действия улучшенного ввода

`` /Script/CommonUI.CommonButtonBase:OnTriggeringEnhancedInputActionChanged ``

## `` CommonButtonBase:OnTriggeringInputActionChanged ``

При изменении активированной строки данных таблицы действия ввода запускается обратный вызов

`` /Script/CommonUI.CommonButtonBase:OnTriggeringInputActionChanged ``

## `` CommonButtonBase:SetActionDisplayName ``

Обновляет отображаемое название с помощью привязанного UIAction *

`` /Script/CommonUI.CommonButtonBase:SetActionDisplayName ``

## `` CommonButtonBase:SetAllowDragDrop ``

Обновляет флаг bAllowDragDrop на RootButton

`` /Script/CommonUI.CommonButtonBase:SetAllowDragDrop ``

## `` CommonButtonBase:SetClickMethod ``

Задать метод нажатия для взаимодействия с мышью

`` /Script/CommonUI.CommonButtonBase:SetClickMethod ``

## `` CommonButtonBase:SetIsFocusable ``

Обновляет флаг bIsFocusable

`` /Script/CommonUI.CommonButtonBase:SetIsFocusable ``

## `` CommonButtonBase:SetIsInteractableWhenSelected ``

Изменить в зависимости от того, можно ли вообще выбрать этот виджет. Если false, и в данный момент этот виджет выбран, то выбор будет отменен.

`` /Script/CommonUI.CommonButtonBase:SetIsInteractableWhenSelected ``

## `` CommonButtonBase:SetIsInteractionEnabled ``

Изменить в зависимости от того, можно ли вообще выбрать этот виджет. Если false, и в данный момент этот виджет выбран, то выбор будет отменен.

`` /Script/CommonUI.CommonButtonBase:SetIsInteractionEnabled ``

## `` CommonButtonBase:SetIsLocked ``

Изменить в зависимости от того, заблокирован ли этот виджет. Если заблокирован, его можно сфокусировать и он будет реагировать на ввод с помощью мыши, но не будет транслировать события OnClicked.

`` /Script/CommonUI.CommonButtonBase:SetIsLocked ``

## `` CommonButtonBase:SetIsSelectable ``

Изменить в зависимости от того, можно ли вообще выбрать этот виджет. Если false, и в данный момент этот виджет выбран, то выбор будет отменен.

`` /Script/CommonUI.CommonButtonBase:SetIsSelectable ``

## `` CommonButtonBase:SetIsSelected ``

Вручную изменить выбранное состояние.
@param bGiveClickFeedback    Если true, кнопка может имитировать нажатие, предоставляя пользователю соответствующую обратную связь. Например, воспроизвести звук или активировать анимации как при нажатии.

`` /Script/CommonUI.CommonButtonBase:SetIsSelected ``

## `` CommonButtonBase:SetIsToggleable ``

Изменить в зависимости от того, можно ли включать/отключать этот виджет. Если можно, нажатие отменит его выбор (если он выбран).

`` /Script/CommonUI.CommonButtonBase:SetIsToggleable ``

## `` CommonButtonBase:SetMaxDimensions ``

Задаёт минимальные размеры этой кнопки

`` /Script/CommonUI.CommonButtonBase:SetMaxDimensions ``

## `` CommonButtonBase:SetMinDimensions ``

Устанавливает минимальные размеры этой кнопки

`` /Script/CommonUI.CommonButtonBase:SetMinDimensions ``

## `` CommonButtonBase:SetPressMethod ``

Установить метод нажатия для взаимодействия с нажатием кнопки клавиатуры или геймпада

`` /Script/CommonUI.CommonButtonBase:SetPressMethod ``

## `` CommonButtonBase:SetRequiresHold ``

Выбор варианта, при котором у этой кнопки будет или не будет иметься поведение удержания, даже если отсутствует возможность удержания для действия активации.

`` /Script/CommonUI.CommonButtonBase:SetRequiresHold ``

## `` CommonButtonBase:SetSelectedInternal ``

Внутренний метод, позволяющий установить выбранное состояние вне зависимости от масштабируемости или возможности переключения

`` /Script/CommonUI.CommonButtonBase:SetSelectedInternal ``

## `` CommonButtonBase:SetShouldSelectUponReceivingFocus ``

Определить, должна ли кнопка быть выбрана при получении фокуса или нет; можно настроить только для кнопок, которые можно выбрать

`` /Script/CommonUI.CommonButtonBase:SetShouldSelectUponReceivingFocus ``

## `` CommonButtonBase:SetShouldUseFallbackDefaultInputAction ``

Изменить, должен ли этот виджет использовать резервное действие ввода по умолчанию.

`` /Script/CommonUI.CommonButtonBase:SetShouldUseFallbackDefaultInputAction ``

## `` CommonButtonBase:SetStyle ``

Устанавливает стиль этой кнопки, при этом пересобирает внутренний стиль

`` /Script/CommonUI.CommonButtonBase:SetStyle ``

## `` CommonButtonBase:SetTouchMethod ``

Установить метод нажатия для взаимодействия с касанием

`` /Script/CommonUI.CommonButtonBase:SetTouchMethod ``

## `` CommonButtonBase:SetTriggeredInputAction ``

Обновляет текущее сработавшее действие

`` /Script/CommonUI.CommonButtonBase:SetTriggeredInputAction ``

## `` CommonButtonBase:SetTriggeringEnhancedInputAction ``

Обновляет текущее действие запуска расширенного ввода; требует, чтобы в настройках CommonUI была включена система Enhanced Input

`` /Script/CommonUI.CommonButtonBase:SetTriggeringEnhancedInputAction ``

## `` CommonButtonBase:SetTriggeringInputAction ``

Обновляет текущее действие срабатывания

`` /Script/CommonUI.CommonButtonBase:SetTriggeringInputAction ``

## `` CommonButtonBase:StopDoubleClickPropagation ``

Если эта функция не вызвана, предполагается, что двойное нажатие будет преобразовано в обычное нажатие.

`` /Script/CommonUI.CommonButtonBase:StopDoubleClickPropagation ``

## `` CommonButtonBase:UpdateHoldData ``

Если HoldData действительно, присваивает эти значения для клавиатуры и мыши, геймпада и сенсорного ввода, в зависимости от текущего типа ввода.

`` /Script/CommonUI.CommonButtonBase:UpdateHoldData ``

## `` CommonButtonGroupBase:DeselectAll ``

Снимает выделение со всех кнопок в группе.

`` /Script/CommonUI.CommonButtonGroupBase:DeselectAll ``

## `` CommonButtonGroupBase:FindButtonIndex ``

Найти индекс указанной кнопки, если это возможно
@param ButtonToFind Кнопка для поиска индекса
@return Возвращает индекс кнопки в группе. INDEX_NONE, если индекс не найден

`` /Script/CommonUI.CommonButtonGroupBase:FindButtonIndex ``

## `` CommonButtonGroupBase:GetHoveredButtonIndex ``

Получить индекс кнопки, на которую наведён курсор в данный момент, если таковая имеется.
@param Индекс кнопки, на которую наведён курсор в данный момент, в составе группы, или –1, если такая кнопка отсутствует.

`` /Script/CommonUI.CommonButtonGroupBase:GetHoveredButtonIndex ``

## `` CommonButtonGroupBase:GetSelectedButtonIndex ``

Получить индекс кнопки, выбранной в данный момент, если таковая имеется.
@param Индекс кнопки, выбранной в данный момент, в составе группы, или значение –1, если такая кнопка отсутствует.

`` /Script/CommonUI.CommonButtonGroupBase:GetSelectedButtonIndex ``

## `` CommonButtonGroupBase:SelectButtonAtIndex ``

Выбирает кнопку по определённому индексу в группе. Очищает весь выбор, если указан неверный индекс.
@param ButtonIndex Индекс выбираемой кнопки в группе
@param bAllowSound Воспроизведение выбранной кнопкой звука нажатия

`` /Script/CommonUI.CommonButtonGroupBase:SelectButtonAtIndex ``

## `` CommonButtonGroupBase:SelectNextButton ``

Выбирает следующую кнопку в группе
@param bAllowWrap Необходимость переходить к первой кнопке, если выбрана последняя
@param bAllowSound Необходимость воспроизводить звук нажатия на кнопку

`` /Script/CommonUI.CommonButtonGroupBase:SelectNextButton ``

## `` CommonButtonGroupBase:SelectPreviousButton ``

Выбирает предыдущую кнопку в группе
@param bAllowWrap Необходимость переходить к первой кнопке, если выбрана последняя
@param bAllowSound Необходимость воспроизводить звук нажатия на кнопку

`` /Script/CommonUI.CommonButtonGroupBase:SelectPreviousButton ``

## `` CommonButtonGroupBase:SetSelectionRequired ``

Устанавливает необходимость всегда держать какую-либо кнопку в группе выбранной.
@param bRequireSelection Принимает значение true, если кнопка в группе всегда должна быть выбрана.
Если true и ничего не выбрано, будет выбрана первая запись. Если ничего не задать, будет выбрана первая добавленная кнопка.

`` /Script/CommonUI.CommonButtonGroupBase:SetSelectionRequired ``

## `` CommonLazyImage:SetBrushFromLazyDisplayAsset ``

Установить кисть только из ссылки ресурса строки. Предполагается, что ресурс, на который имеется ссылка, является текстурой или материалом.

`` /Script/CommonUI.CommonLazyImage:SetBrushFromLazyDisplayAsset ``

## `` CommonLazyImage:SetBrushFromLazyMaterial ``

Установить из указателя ресурса ленивого материала. Материал будет загружен по необходимости.

`` /Script/CommonUI.CommonLazyImage:SetBrushFromLazyMaterial ``

## `` CommonLazyImage:SetBrushFromLazyTexture ``

Установить из указателя ресурса ленивой текстуры. Текстура будет загружена по необходимости.

`` /Script/CommonUI.CommonLazyImage:SetBrushFromLazyTexture ``

## `` CommonLazyImage:SetMaterialTextureParamName ``

Определяет название параметра текстуры для текущего материала кисти, к которому необходимо применить текстуры.
Не выполняет никаких действий, если текущий объект ресурса кисти не является материалом.

Примечание: эта настройка автоматически сбрасывается при назначении нового материала на кисть.
После этого необходимо повторно вызвать функцию, если у нового материала есть параметр текстуры.

`` /Script/CommonUI.CommonLazyImage:SetMaterialTextureParamName ``

## `` CommonLazyWidget:GetContent ``

Получает прикреплённый контент, являющийся экземпляром асинхронно загруженного TSoftClassPtr.

`` /Script/CommonUI.CommonLazyWidget:GetContent ``

## `` CommonLazyWidget:LoadLazyContent ``

Загружает и создаёт экземпляр свойства WidgetClass.

`` /Script/CommonUI.CommonLazyWidget:LoadLazyContent ``

## `` CommonLazyWidget:SetLazyContent ``

Загружает и создаёт экземпляр SoftWidget.

`` /Script/CommonUI.CommonLazyWidget:SetLazyContent ``

## `` CommonLazyWidget:SetLazyContentWithCallback ``

Загружает и создаёт экземпляр SoftWidget.

`` /Script/CommonUI.CommonLazyWidget:SetLazyContentWithCallback ``

## `` CommonNumericTextBlock:GetTargetValue ``

Возвращает значение, которое этот виджет в конечном итоге покажет, если оно интерполируется, или текущее значение в противном случае.

`` /Script/CommonUI.CommonNumericTextBlock:GetTargetValue ``

## `` CommonNumericTextBlock:InterpolateToValue ``

Запускает непрерывный процесс интерполяции текущего числового значения до указанного целевого значения.
Процесс интерполяции может занять указанное максимальное время или завершиться раньше, если минимальная скорость изменения приведёт к преждевременному достижению целевого значения.
При желании можно указать продолжительность концовки, чтобы сгенерировать событие концовки до завершения интерполяции.

TargetValue                                  Значение, до которого будет производиться интерполяция.
MaximumInterpolationDuration Максимальная продолжительность интерполяции в секундах. Должно быть больше 0.
MinimumChangeRate                    Минимальное изменение числового значения в секунду. Должно быть больше или равно 0.
OutroDuration                                Смещение времени в секундах *до* окончания InterpolationDuration, по истечении которого генерируется событие концовки. Должно быть меньше или равно MaximumInterpolationDuration

`` /Script/CommonUI.CommonNumericTextBlock:InterpolateToValue ``

## `` CommonNumericTextBlock:SetCurrentValue ``

Устанавливает текущее числовое значение. ПРИМЕЧАНИЕ: Любая текущая интерполяция отменяется!

`` /Script/CommonUI.CommonNumericTextBlock:SetCurrentValue ``

## `` CommonRotator:GetSelectedIndex ``

Получает текущий выбранный индекс

`` /Script/CommonUI.CommonRotator:GetSelectedIndex ``

## `` CommonRotator:GetSelectedText ``

Получает текущее текстовое значение ползунка.

`` /Script/CommonUI.CommonRotator:GetSelectedText ``

## `` CommonRotator:PopulateTextLabels ``

Задать массив доступных текстов

`` /Script/CommonUI.CommonRotator:PopulateTextLabels ``

## `` CommonRotator:SetSelectedItem ``

Устанавливает текущее значение ползунка.

`` /Script/CommonUI.CommonRotator:SetSelectedItem ``

## `` CommonRotator:ShiftTextLeft ``

Сместить текущий текст влево.

`` /Script/CommonUI.CommonRotator:ShiftTextLeft ``

## `` CommonRotator:ShiftTextRight ``

Сместить текущий текст вправо.

`` /Script/CommonUI.CommonRotator:ShiftTextRight ``

## `` CommonTabListWidgetBase:DisableTabWithReason ``

Отключает вкладку, связанную с указанным идентификатором, с указанием причины

`` /Script/CommonUI.CommonTabListWidgetBase:DisableTabWithReason ``

## `` CommonTabListWidgetBase:GetActiveTab ``

@return Возвращает текущую активную (выбранную) вкладку

`` /Script/CommonUI.CommonTabListWidgetBase:GetActiveTab ``

## `` CommonTabListWidgetBase:GetLinkedSwitcher ``

@return Возвращает манипулирующий переключатель, с которым связан этот список вкладок

`` /Script/CommonUI.CommonTabListWidgetBase:GetLinkedSwitcher ``

## `` CommonTabListWidgetBase:GetTabButtonBaseByID ``

Возвращает кнопку вкладки с соответствующим идентификатором, при обнаружении

`` /Script/CommonUI.CommonTabListWidgetBase:GetTabButtonBaseByID ``

## `` CommonTabListWidgetBase:HasTabContentWidget ``

Проверяет, есть ли на вкладке связанный с ней виджет содержимого.

`` /Script/CommonUI.CommonTabListWidgetBase:HasTabContentWidget ``

## `` CommonTabListWidgetBase:RegisterTab ``

INDEX_NONE

`` /Script/CommonUI.CommonTabListWidgetBase:RegisterTab ``

## `` CommonTabListWidgetBase:RegisterTabContentWidget ``

Регистрирует виджет контента на ранее созданной вкладке с идентификатором TabNameId. Если был настроен связанный переключатель, он также будет добавлен

`` /Script/CommonUI.CommonTabListWidgetBase:RegisterTabContentWidget ``

## `` CommonTabListWidgetBase:SelectTabByID ``

Выбирает вкладку, зарегистрированную под указанным идентификатором названия
@param TabNameID Идентификатор названия вкладки, указанный при регистрации

`` /Script/CommonUI.CommonTabListWidgetBase:SelectTabByID ``

## `` CommonTabListWidgetBase:SetLinkedSwitcher ``

Устанавливает активируемый экземпляр переключателя виджетов, с которым должен взаимодействовать этот список вкладок
@param CommonSwitcher Переключатель, с которым должен быть связан этот список вкладок и которым он может управлять

`` /Script/CommonUI.CommonTabListWidgetBase:SetLinkedSwitcher ``

## `` CommonTabListWidgetBase:SetTabEnabled ``

Определяет, включить или отключить вкладку, связанную с указанным идентификатором

`` /Script/CommonUI.CommonTabListWidgetBase:SetTabEnabled ``

## `` CommonTabListWidgetBase:SetTabInteractionEnabled ``

Определяет, является ли вкладка, связанная с указанным идентификатором, интерактивной

`` /Script/CommonUI.CommonTabListWidgetBase:SetTabInteractionEnabled ``

## `` CommonTabListWidgetBase:SetTabVisibility ``

Устанавливает видимость вкладки, ассоциированной с указанным идентификатором

`` /Script/CommonUI.CommonTabListWidgetBase:SetTabVisibility ``

## `` CommonTextBlock:SetMobileFontSizeMultiplier ``

Устанавливает новое значение, затем применяет FontSizeMultiplier

`` /Script/CommonUI.CommonTextBlock:SetMobileFontSizeMultiplier ``

## `` CommonUILibrary:Conv_UIActionTagToGameplayTag ``

Интерпретировать UIActionTag как GameplayTag. Позволяет подключать FUIActionTag к узлам сравнения с подстановочными знаками, сопоставленными с явно указанными GameplayTag.

`` /Script/CommonUI.CommonUILibrary:Conv_UIActionTagToGameplayTag ``

## `` CommonUILibrary:Conv_UITagToGameplayTag ``

Интерпретировать UITag как GameplayTag. Позволяет подключать UITags к узлам сравнения с подстановочными знаками, сопоставленными с явно указанными GameplayTag.

`` /Script/CommonUI.CommonUILibrary:Conv_UITagToGameplayTag ``

## `` CommonUILibrary:FindParentWidgetImplementingInterface ``

Находит первый родительский виджет, реализующий указанный интерфейс и возвращает его значение или null, если родительский виджет не найден.

`` /Script/CommonUI.CommonUILibrary:FindParentWidgetImplementingInterface ``

## `` CommonUILibrary:FindParentWidgetOfType ``

Находит первый родительский виджет заданного типа и возвращает его значение или null, если родительский виджет не найден.

`` /Script/CommonUI.CommonUILibrary:FindParentWidgetOfType ``

## `` CommonUILibrary:RefreshFocusIfLeafmostDescendant ``

Запрос обновления фокусировки из любого виджета, который является дочерним по отношению к самому крайнему активированному виджету.
Это следует использовать для обработки асинхронных запросов для направления фокусировки за пределами самого крайнего активируемого виджета.
Наиболее распространённым случаем использования является визуализация асинхронного создания виджета из виджета, внедрённого плагином
либо виджета, который в противном случае недоступен или труднодоступен из самого крайнего активируемого виджета.

@return Был выполнен запрос на фокусировку или нет

`` /Script/CommonUI.CommonUILibrary:RefreshFocusIfLeafmostDescendant ``

## `` CommonUISubsystemBase:GetEnhancedInputActionButtonIcon ``

Получает значок кнопки действия для заданного действия и игрока. API расширенного ввода в настоящее время не позволяет указывать спецификацию типа ввода

`` /Script/CommonUI.CommonUISubsystemBase:GetEnhancedInputActionButtonIcon ``

## `` CommonUISubsystemBase:GetInputActionButtonIcon ``

Получает значок кнопки действия для текущего геймпада

`` /Script/CommonUI.CommonUISubsystemBase:GetInputActionButtonIcon ``

## `` CommonUserWidget:RegisterScrollRecipientExternal ``

Добавить виджет в список виджетов, чтобы получать события прокрутки для этого корневого узла ввода

`` /Script/CommonUI.CommonUserWidget:RegisterScrollRecipientExternal ``

## `` CommonUserWidget:RegisterUIAction ``

Вспомогательная функция для регистрации действия расширенного ввода пользовательского интерфейса из схемы Blueprint, служащая глобальным действием пользовательского интерфейса для работы с расширенным вводом
См. набор UCommonMappingContextMetadata в секции настроек пользователя для действий ввода

`` /Script/CommonUI.CommonUserWidget:RegisterUIAction ``

## `` CommonUserWidget:RegisterUIActionsFromMappingContext ``

Это аналогично RegisterUIAction, но использует контекст распределения

`` /Script/CommonUI.CommonUserWidget:RegisterUIActionsFromMappingContext ``

## `` CommonUserWidget:RemoveAllUIActionBinding ``

Удалить все действия пользовательского интерфейса, зарегистрированные на этом виджете

`` /Script/CommonUI.CommonUserWidget:RemoveAllUIActionBinding ``

## `` CommonUserWidget:RemoveUIAction ``

Удалить зарегистрированное действие интерфейса. Завершится ошибкой без уведомления, поскольку маршрутизатор стандартных действий не обеспечивает обратной связи

`` /Script/CommonUI.CommonUserWidget:RemoveUIAction ``

## `` CommonUserWidget:SetConsumePointerInput ``

Указывает, будет ли этот виджет потреблять ВСЕ вводы указателя, которые его достигают

`` /Script/CommonUI.CommonUserWidget:SetConsumePointerInput ``

## `` CommonUserWidget:UnregisterScrollRecipientExternal ``

Удалить виджет из списка виджетов, чтобы получать события прокрутки для этого корневого узла ввода

`` /Script/CommonUI.CommonUserWidget:UnregisterScrollRecipientExternal ``

## `` CommonWidgetCarousel:GetActiveWidgetIndex ``

Получает индекс ячейки активного в данный момент виджета

`` /Script/CommonUI.CommonWidgetCarousel:GetActiveWidgetIndex ``

## `` CommonWidgetCarousel:GetCacheChildren ``

Получает текущее поведение кэширования.

`` /Script/CommonUI.CommonWidgetCarousel:GetCacheChildren ``

## `` CommonWidgetCarousel:GetMoveSpeed ``

Получает скорость движения.

`` /Script/CommonUI.CommonWidgetCarousel:GetMoveSpeed ``

## `` CommonWidgetCarousel:GetWidgetAtIndex ``

Получить виджет для указанного индекса

`` /Script/CommonUI.CommonWidgetCarousel:GetWidgetAtIndex ``

## `` CommonWidgetCarousel:SetActiveWidget ``

Активирует виджет и делает его индекс активным.

`` /Script/CommonUI.CommonWidgetCarousel:SetActiveWidget ``

## `` CommonWidgetCarousel:SetActiveWidgetIndex ``

Активирует виджет с указанным индексом.

`` /Script/CommonUI.CommonWidgetCarousel:SetActiveWidgetIndex ``

## `` CommonWidgetCarousel:SetCacheChildren ``

Задаёт текущие поведение кэширование.

`` /Script/CommonUI.CommonWidgetCarousel:SetCacheChildren ``

## `` CommonWidgetCarousel:SetMoveSpeed ``

Задаёт скорость движения.

`` /Script/CommonUI.CommonWidgetCarousel:SetMoveSpeed ``

## `` CommonWidgetCarouselNavBar:SetLinkedCarousel ``

Создаёт экземпляр карусели виджетов, с которым должна взаимодействовать эта панель навигации
@param CommonCarousel Карусель, с которой должна быть связана и которой должна управлять эта панель навигации

`` /Script/CommonUI.CommonWidgetCarouselNavBar:SetLinkedCarousel ``

## `` VirtualPointerVisualStateInterface:OnVirtualPointerHoldProgress ``

Вызывается на каждом такте при удержании кнопки подтверждения. Прогресс изменяется от 0,0 до 1,0 в течение MaxHoldDuration.

`` /Script/CommonUI.VirtualPointerVisualStateInterface:OnVirtualPointerHoldProgress ``

## `` VirtualPointerVisualStateInterface:OnVirtualPointerVisualStateChanged ``

Вызывается при изменении накопительных флагов состояния. PreviousStates и ActiveStates содержат комбинированные флаги.

`` /Script/CommonUI.VirtualPointerVisualStateInterface:OnVirtualPointerVisualStateChanged ``

