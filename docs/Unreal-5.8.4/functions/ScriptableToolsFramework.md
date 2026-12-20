# ScriptableToolsFramework

[Все модули](README.md)

## `` ScriptableClickDragTool:GetActiveModifiers ``

@return Возвращает структуру, содержащую текущие состояния ключа-модификатора

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:GetActiveModifiers ``

## `` ScriptableClickDragTool:IsAltDown ``

@return Возвращает значение true, если нажата клавиша Alt

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:IsAltDown ``

## `` ScriptableClickDragTool:IsCtrlDown ``

@return Возвращает значение true, если клавиша Ctrl нажата

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:IsCtrlDown ``

## `` ScriptableClickDragTool:IsShiftDown ``

@return Возвращает значение true, если нажата клавиша Shift

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:IsShiftDown ``

## `` ScriptableClickDragTool:OnHoverBegin ``

Начать последовательность событий ввода при наведении указателя мыши
@param HoverPos Текущее положение курсора (устройства), включая трёхмерный луч от глаза и (опционально) двухмерное положение мыши
@param Modifiers Текущее состояние клавиши (кнопки) модификатора

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:OnHoverBegin ``

## `` ScriptableClickDragTool:OnHoverEnd ``

Указывать, что активная захваченная последовательность наведения указателя мыши завершена. Устройство может больше не находиться в окне просмотра, поэтому положение не может быть предоставлено.
@param Modifiers Текущее состояние состояния клавиши (кнопки) модификатора

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:OnHoverEnd ``

## `` ScriptableClickDragTool:OnHoverHitTest ``

OnHoverHitTest вызывается, чтобы позволить инструменту указать, следует ли использовать ввод "наведения" в HoverPos.
Инструмент может возвращать да/нет и "глубину попадания", которая будет использоваться для определения необходимости получения инструментом активного потока ввода наведения.
Реализация OnHoverHitTest по умолчанию всегда захватывает наведение.

Когда наведение будет принято, событие OnHoverBegin запустится, а затем запустится поток событий OnHoverUpdate. Если в какой-то момент
наведение больше не актуально, OnHoverUpdate должен вернуть значение false. OnHoverEnd будет вызван в этот момент, или если
наведение будет отменено по какой-либо причине (например, мышь выйдет за пределы окна, будет нажата кнопка и т. д.)

@param HoverPos Текущее положение курсора/устройства, включая как 3D-луч от глаза, так и (по желанию) 2D-положение мыши
@param Modifiers текущее состояние клавиши/кнопки модификатора
@return Возвращает FInputRayHit с указанием попадания (true/false) и глубины попадания вдоль луча попадания (0 — "всегда обрабатывать")

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:OnHoverHitTest ``

## `` ScriptableClickDragTool:OnHoverUpdate ``

Обновить активную последовательность наведения указателя мыши. OnHoverUpdate вызывается только между OnHoverBegin и OnHoverEnd
@param HoverPos Текущее положение курсора (устройства), включая трёхмерный луч от глаза и (опционально) двухмерное положение мыши
@param Modifiers Текущее состояние клавиши (кнопки) модификатора
@return Принимает значение true для продолжения наведения указателя, false — для прекращения получения дополнительных событий наведения указателя

`` /Script/ScriptableToolsFramework.ScriptableClickDragTool:OnHoverUpdate ``

## `` ScriptableInteractiveTool:AddLineSet ``

Создает и возвращает новый, независимый набор линий, используемый для рисования сохраняемых объектов-линий в сцене.
Пользователи должны сохранить ссылку на созданный объект для последующего доступа.
@return Ссылка на новый объект набора линий

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:AddLineSet ``

## `` ScriptableInteractiveTool:AddLogMessage ``

Добавить сообщение в журнал редактора UE.
@param bHighlighted Если true, то сообщение создаётся как предупреждение, в противном случае — как запись журнала (стандартно)

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:AddLogMessage ``

## `` ScriptableInteractiveTool:AddPointSet ``

Создает и возвращает новый, независимый набор точек, используемый для рисования сохраняемых объектов-точек в сцене.
Пользователи должны сохранить ссылку на созданный объект для последующего доступа.
@return Ссылка на новый объект набора точек

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:AddPointSet ``

## `` ScriptableInteractiveTool:AddPropertySetOfType ``

Создаёт новый набор свойств инструмента (т. е. подкласс схемы BP для UScriptableInteractiveToolPropertySet) с заданным строчным идентификатором
и прикрепляет его к инструменту. Открытые переменные этого набора свойств появляются (например) на панели сведений режима.
К инструменту можно прикреплять несколько наборов свойств одного типа, но каждый из них будет иметь уникальный идентификатор.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:AddPropertySetOfType ``

## `` ScriptableInteractiveTool:AddTriangleSet ``

Создает и возвращает новый, независимый набор треугольников, используемый для рисования сохраняемых объектов-треугольников и прямоугольников в сцене.
Пользователи должны сохранить ссылку на созданный объект для последующего доступа.
@return Ссылка на новый объект набора треугольников

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:AddTriangleSet ``

## `` ScriptableInteractiveTool:ClearUserMessages ``

Очистить любые активные сообщения, отображаемые с помощью DisplayUserHelpMessage и/или DisplayUserWarningMessage

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:ClearUserMessages ``

## `` ScriptableInteractiveTool:CreateTRSGizmo ``

Создать устройство для переноса, вращения или масштабирования с заданными параметрами в указанном InitialTransform.
Графическому ориентиру должен быть присвоен уникальный идентификатор, который будет использоваться для обращения к нему через другие функции.
Графический ориентир может быть явно уничтожен с помощью DestroyTRSGizmo(), либо он будет
автоматически уничтожен при выходе из инструмента

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:CreateTRSGizmo ``

## `` ScriptableInteractiveTool:DestroyTRSGizmo ``

Уничтожить созданный графический ориентир по идентификатору имени

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:DestroyTRSGizmo ``

## `` ScriptableInteractiveTool:DisplayUserHelpMessage ``

Отобразить короткое справочное сообщение для пользователя, например, чтобы направлять его при использовании инструмента.
В редакторе UE5 это сообщение появляется в нижней панели окна.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:DisplayUserHelpMessage ``

## `` ScriptableInteractiveTool:DisplayUserWarningMessage ``

Отображает предупреждающее сообщение для пользователя, например, для указания на возникшую проблему или неполадку.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:DisplayUserWarningMessage ``

## `` ScriptableInteractiveTool:ForcePropertySetUpdateByName ``

Обновить набор свойств, связанный с заданным идентификатором.
Может понадобиться, если значения набора свойств изменяются непосредственно в схемах Blueprint и нужно
, чтобы эти изменения отразились (например) на панели "Сведения", отображающей значения свойств инструмента.
В настоящее время эти изменения не могут быть обнаружены автоматически, поэтому требуется использование этой функции.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:ForcePropertySetUpdateByName ``

## `` ScriptableInteractiveTool:GetDefaultLineSet ``

Получить объект набора линий по умолчанию для данного инструмента, используемый для отрисовки постоянных линейных объектов в сцене.
@return Ссылка на объект набора линий инструмента по умолчанию

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:GetDefaultLineSet ``

## `` ScriptableInteractiveTool:GetDefaultPointSet ``

Получить объект набора точек по умолчанию для данного инструмента, используемый для отрисовки постоянных точечных объектов в сцене.
@return Ссылка на объект набора точек инструмента по умолчанию

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:GetDefaultPointSet ``

## `` ScriptableInteractiveTool:GetDefaultTriangleSet ``

Получить объект набора треугольников по умолчанию для данного инструмента, используемый для отрисовки постоянных треугольных и четырёхугольных объектов в сцене.
@return Ссылка на объект набора треугольников инструмента по умолчанию

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:GetDefaultTriangleSet ``

## `` ScriptableInteractiveTool:GetDrawableGeometryActor ``

Возвраащет актор, которому принадлежат любые наборы линий, точек и треугольников, добавленные в этот инструмент.
@return Возвращает ссылку на объект актора, которому принадлежат доступные для рисования наборы геометрии.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:GetDrawableGeometryActor ``

## `` ScriptableInteractiveTool:GetGizmoTransform ``

Получить текущее преобразование графического ориентира, указанное в идентификаторе названия

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:GetGizmoTransform ``

## `` ScriptableInteractiveTool:GetToolWorld ``

Доступ к миру, в котором в данный момент работает этот инструмент.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:GetToolWorld ``

## `` ScriptableInteractiveTool:OnGizmoTransformChanged ``

Событие OnGizmoTransformChanged срабатывает каждый раз, когда изменяется трансформация на любом графическом ориентире, созданном CreateTRSGizmo().
GizmoIdentifier можно использовать для различения нескольких активных графических ориентиров.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnGizmoTransformChanged ``

## `` ScriptableInteractiveTool:OnGizmoTransformStateChange ``

Событие OnGizmoTransformStateChange срабатывает всякий раз, когда пользователь запускает и завершает преобразование графического ориентира или когда происходит событие отмены и повтора действия.
Обратите внимание, что при отмене или повторе действия также срабатывает OnGizmoTransformChanged.
GizmoIdentifier можно использовать для различения нескольких активных графических ориентиров.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnGizmoTransformStateChange ``

## `` ScriptableInteractiveTool:OnScriptCanAccept ``

Функция CanAccept Реализовать эту функцию для инструментов AcceptCancel и вернуть
значение true, когда допустима активация кнопки принятия инструмента. Значение по умолчанию — всегда true.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnScriptCanAccept ``

## `` ScriptableInteractiveTool:OnScriptDrawHUD ``

OnScriptDrawHUD вызывается с каждым кадром. Использовать DrawHUDAPI для рисования
простых элементов HUD-интерфейса, таких как текст. Такой способ рисования не очень эффективен, но
полезен для базовой визуализации или обратной связи инструмента.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnScriptDrawHUD ``

## `` ScriptableInteractiveTool:OnScriptRender ``

OnScriptRender вызывается с каждым кадром. Использовать объект RenderAPI для рисования
различных простых геометрических элементов, таких как линии и точки. Такой способ рисования
не очень эффективен, но полезен для базовой визуализации или обратной связи инструмента.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnScriptRender ``

## `` ScriptableInteractiveTool:OnScriptSetup ``

Реализуйте метод OnScriptSetup для выполнения начальной настройки/конфигурации инструмента, например при добавлении
наборов свойств, создании графических ориентиров и т. д.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnScriptSetup ``

## `` ScriptableInteractiveTool:OnScriptShutdown ``

Метод OnScriptShutdown вызывается при завершении работы инструмента. ShutdownType определяет,
что инструмент должен сделать. Для инструментов типа Complete разницы нет, но для инструментов типа
Accept/Cancel при Accept инструмент должен зафиксировать предпросмотр и т. п.,
а при Cancel он должен откатить изменения / ничего не делать. Выполняемое действие зависит от
свойства ToolShutdownType.

Выключение инструмента нельзя прерывать/отменять

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnScriptShutdown ``

## `` ScriptableInteractiveTool:OnScriptTick ``

OnScriptTick вызывается с каждым тактом редактора, т. е. по сути с каждым кадром.
Реализовать покадровую обработку здесь.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:OnScriptTick ``

## `` ScriptableInteractiveTool:RemovePropertySetByName ``

Удалить набор свойств, найденный по его уникальному идентификатору, из текущего инструмента.
Если набор свойств точно не нужно удалять, лучше использовать SetPropertySetVisibleByName(), чтобы просто его скрыть.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:RemovePropertySetByName ``

## `` ScriptableInteractiveTool:RequestToolShutdown ``

Запрос на отключение активного инструмента. Инструмент может разместить его для собственного отключения (например, если порядок его работы
предусматривает возможность "выполнить нажатие для какого-либо действия, затем выход").
@param bAccept Если это инструмент "Принять/Отмена", его следует принять либо отменить. Игнорируется для инструментов типа "Complete".

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:RequestToolShutdown ``

## `` ScriptableInteractiveTool:RestorePropertySetSettings ``

Восстановить значение указанного набора свойств, опционально — с определённой строкой SaveKey.
Ничего не произойдёт, если функция SavePropertySetSettings() не была вызвана для совместимого набора свойств
во время того же сеанса движка (т. е. во время предыдущего вызова инструмента или другого инструмента, использующего тот же набор свойств)

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:RestorePropertySetSettings ``

## `` ScriptableInteractiveTool:SavePropertySetSettings ``

Сохранить значение указанного набора свойств, опционально - с определённой строкой SaveKey.
Эти сохранённые значения могут быть восстановлены в будущих вызовах инструмента с учётом SaveKey.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SavePropertySetSettings ``

## `` ScriptableInteractiveTool:SetFocusInViewport ``

API фокусировки окна просмотра

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SetFocusInViewport ``

## `` ScriptableInteractiveTool:SetGizmoTransform ``

Обновить преобразование в устройстве, заданном в идентификаторе имени
@param bUndoable если true, это изменение преобразования будет перенесено в историю отмены/повтора (как действие, которое можно отменить)

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SetGizmoTransform ``

## `` ScriptableInteractiveTool:SetGizmoVisible ``

Сделать существующее устройство видимым/невидимым с учётом его идентификатора имени

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SetGizmoVisible ``

## `` ScriptableInteractiveTool:SetOverlayWidget ``

API наложения виджета

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SetOverlayWidget ``

## `` ScriptableInteractiveTool:SetPropertySetVisibleByName ``

Задать видимость набора свойств, связанного с заданным уникальным идентификатором.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SetPropertySetVisibleByName ``

## `` ScriptableInteractiveTool:SetToolPanelToolHeaderWidget ``

Настроить UUserWidget так, чтобы он отображался в верхней части окна просмотра панели "Инструмент для сценария".
Активируется только при настройке во время OnScriptSetup.
@param Widget Устанавливаемый UUserWidget.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:SetToolPanelToolHeaderWidget ``

## `` ScriptableInteractiveTool:WatchBoolProperty ``

Отслеживать изменения свойства с логическим значением
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified — этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchBoolProperty ``

## `` ScriptableInteractiveTool:WatchEnumProperty ``

Отслеживание изменений свойства с типом Enum. В данном случае делегат
OnModified будет вызван с целым числом типа uint8, которое можно преобразовать обратно в исходный тип Enum.
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified — этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchEnumProperty ``

## `` ScriptableInteractiveTool:WatchFloatProperty ``

Следить за изменением свойства со значением с плавающей запятой (двойная точность)
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchFloatProperty ``

## `` ScriptableInteractiveTool:WatchIntProperty ``

Отслеживать изменения свойства с целочисленным значением
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified — этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchIntProperty ``

## `` ScriptableInteractiveTool:WatchNameProperty ``

Отслеживать изменения свойства со значением (F)Name
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified — этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchNameProperty ``

## `` ScriptableInteractiveTool:WatchObjectProperty ``

Отслеживать изменения свойства со значением объекта (т. е. UObject, UClass и т. д.)
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified — этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchObjectProperty ``

## `` ScriptableInteractiveTool:WatchProperty ``

Отслеживать изменения свойств в наборе PropertySet. Эта функция обрабатывает большинство базовых
свойств, а также свойства структур и массивов, что потребует определённого количества ресурсов. Делегату OnModified
нельзя передать новое значение свойства, его необходимо получить из PropertySet.

Также обратите внимание, что в случае структур и массивов изменения выявляются через хеши,
при этом всегда существует небольшая вероятность коллизии хешей.

@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Название строки свойства в заданном наборе свойств
@param OnModified Этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchProperty ``

## `` ScriptableInteractiveTool:WatchStringProperty ``

Отслеживать изменения свойства со значением строки
@param PropertySet Набор свойств, который содержит желаемое свойство для отслеживания.
@param PropertyName Имя строки свойства в заданном наборе свойств
@param OnModified — этот делегат будет вызываться, если значение свойства изменится.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveTool:WatchStringProperty ``

## `` ScriptableInteractiveToolPropertySet:GetOwningTool ``

Доступ к инструменту, которому принадлежит PropertySet

`` /Script/ScriptableToolsFramework.ScriptableInteractiveToolPropertySet:GetOwningTool ``

## `` ScriptableInteractiveToolPropertySet:SetPropertyAsHidden ``

Выбрать, следует ли вообще отображать именованное свойство в виде поля в окне сведений инструмента.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveToolPropertySet:SetPropertyAsHidden ``

## `` ScriptableInteractiveToolPropertySet:SetPropertyAsReadOnly ``

Выбрать, следует ли вообще отображать именованное свойство в виде поля, доступного только для чтения, в окне сведений инструмента.

`` /Script/ScriptableToolsFramework.ScriptableInteractiveToolPropertySet:SetPropertyAsReadOnly ``

## `` ScriptableModularBehaviorTool:AddClickDragBehavior ``

Реализует стандартный стиль ввода "перетаскивание с удержанием".

Конечный автомат работает следующим образом:
   1) при нажатии кнопки устройства ввода вызывается CanBeginClickDragSequence, чтобы определить, должна или нет начинаться запись;
   2) при перемещении устройства ввода OnClickDrag;
   3) при отпускании кнопки устройства ввода вызывается OnClickRelease.

При срабатывании ForceEndCapture вызывается OnTerminateDragSequence

@param CanBeginClickDragSequence Проверяет, может или нет цель начать взаимодействие при перетаскивании с нажатой кнопкой мыши в этот момент
    @param OnClickPress Уведомить цель о нажатии
    @param OnClickDrag Уведомить цель об изменении положения ввода
    @param OnClickRelease Уведомить цель о том, что кнопка мыши отпущена
    @param OnTerminateDragSequence Уведомить цель о том, что последовательность перетаскивания была явно прервана (например, нажатием клавиши Escape)
    @param CaptureCheck Включает запись только в том случае, если возвращается true
    @param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись. Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.
    @param MouseButton Определяет, какую кнопку мыши захватывает поведение

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddClickDragBehavior ``

## `` ScriptableModularBehaviorTool:AddDoubleClickBehavior ``

Реализует стандартное поведение ввода нажатием кнопки
Конечный автомат работает следующим образом:
 1) при нажатии кнопки устройства ввода проверить попадание в цель. При попадании начать запись;
 2) при отпускании кнопки устройства ввода проверить попадание в цель. При попадании вызвать функцию OnHitByClick(). При отсутствии попадания игнорировать нажатие.

Вторая проверка попадания позволяет "отменить" нажатие при отведении
курсора от цели. Это стандартное поведение графического интерфейса. Вторую проверку попадания можно отключить
с помощью свойства HitTestOnRelease. Категорически не рекомендуется делать это.

    @param IfHitByClick Проверить попадание при нажатии
    @param OnHitByClick Уведомить о двойном нажатии
    @param CaptureCheck Включить запись только в том случае, если возвращается true
    @param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись. Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.
    @param MouseButton Определяет, какую кнопку мыши захватывает поведение

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddDoubleClickBehavior ``

## `` ScriptableModularBehaviorTool:AddMouseHoverBehavior ``

AddMouseHoverBehavior реализует общее поведение при наведении курсора мыши.
Например, это можно использовать для изменения "режима" текущего инструмента в зависимости от того, над каким актором (если таковой имеется) находится указатель мыши.

    @param BeginHoverSequenceHitTest Выполнить тест попадания при наведении. Если возвращается значение False, дальнейшие события ниже не выполняются.
    @param OnBeginHover Инициализация последовательности наведения в заданной позиции
@param OnUpdateHover Обновление активной последовательности наведения с новой позицией ввода
@param OnEndHover Прервать активную последовательность наведения
@param HoverCaptureCheck  Включить запись наведения, только если имеет значение true
@param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись. Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddMouseHoverBehavior ``

## `` ScriptableModularBehaviorTool:AddMouseWheelBehavior ``

AddMouseWheelBehavior будет запускать события "OnMouseWheelScrollUp" и "OnMouseWheelScrollDown" каждый раз при повороте колеса мыши.
    Пользователь должен записывать их в переменные или иным образом реагировать на эти события.

    @param TestShouldRespondToMouseWheel Свойство bHit результата определяет, будет или нет записано действие колёсика мыши. (Возможно, колесико мыши делает что-то только при наведении курсора на какую-то часть сетки)
    @param OnMouseWheelScrollUp CurrentPos положения устройства/луча в точке, в которой задействуется колёсико мыши
    @param OnMouseWheelScrollDown CurrentPos положения устройства/луча в точке, в которой задействуется колёсико мыши
    @param CaptureCheck Включить запись только в том случае, если возвращается true
    @param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись. Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddMouseWheelBehavior ``

## `` ScriptableModularBehaviorTool:AddMultiClickSequenceBehavior ``

MultiClickSequenceBehavior реализует типовую последовательность ввода несколькими нажатиями.
К примеру, эту модель поведения можно использовать для реализации взаимодействия прорисовки многоугольников в несколько нажатий.

Внутренний конечный автомат работает следующим образом:
  1) при нажатии кнопки устройства ввода проверить, готова ли цель начать последовательность. Если да, то начинается запись.
  2) при *отпускании* кнопки проверить, готова ли цель продолжить или завершить последовательность
      a) если готова завершить, то прекратить запись
      b) если продолжить, то не делать ничего (запись продолжается от нажатия до нажатия)

Цель получает уведомление о предпросмотре (обычно при наведении курсора) при обновлении, если
процесс не прекращён. Это можно использовать, например, для обновления конечной точки выбора резиновой нити

    @param OnBeginSequencePreview Notify Уведомить цель о том, что положение устройства изменилось, но последовательность нажатий ещё не началась (например, для интерактивных предпросмотров)
    @param CanBeginClickSequence Проверить, начнёт цель последовательность после этого нажатия или нет. Проверяется при движении мыши как вверх, так и вниз.
    @param OnBeginClickSequence Уведомить цель о первом нажатии в последовательности.
    @param OnNextSequencePreview Уведомить цель о том, что положение устройства изменилось, но нажатие ещё не произошло (например, для интерактивных предпросмотров).
    @param OnNextSequenceClick  Уведомить цель о следующем нажатии в последовательности, возвращает false для завершения последовательности
    @param OnTerminateClickSequence Уведомляет цель о том, что последовательность нажатий была явно прервана (например, нажатием клавиши Escape, с помощью инструмента отмены и т. д.).
    @param RequestAbortClickSequence Цель переопределяет этот параметр и возвращает true, если хочет прервать последовательность нажатий. Проверяется при каждом обновлении
    @param CaptureCheck Включить запись только в том случае, если возвращается true
@param HoverCaptureCheck  Включить запись наведения, только если возвращается true
    @param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись.
    @param MouseButton Определяет, действия с какой кнопкой мыши записывает поведение

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddMultiClickSequenceBehavior ``

## `` ScriptableModularBehaviorTool:AddMultiKeyInputBehavior ``

AddMultiKeyInputBehavior реализует общее поведение слушателя нескольких клавиш клавиатуры

@param OnKeyPressed  Обратный вызов при нажатии целевых клавиш. Если bRequireAllKeys имеет значение true, срабатывает только один раз.
@param OnKeyReleased  Обратный вызов при отпускании целевых клавиш. Если bRequireAllKeys имеет значение true, срабатывает только один раз.
@param OnForceEndCaptureFuncIn Обратный вызов при досрочном завершении захвата, обычно из-за потери фокуса окна
просмотра; в этом случае обратный вызов отпускания не вызывается.
@param Keys Целевые клавиши, которые нужно отслеживать
@param bRequireAllKeys Если true, то все целевые клавиши должны быть нажаты одновременно, чтобы создать события нажатия/отпускания. В противном случае события может вызвать любая из клавиш.
@param CaptureCheck Включить запись только в том случае, если возвращается true
@param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись. Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddMultiKeyInputBehavior ``

## `` ScriptableModularBehaviorTool:AddSingleClickBehavior ``

Реализует стандартное поведение ввода нажатием кнопки
Конечный автомат работает следующим образом:
 1) при нажатии кнопки устройства ввода проверить попадание в цель. При попадании начать запись;
 2) при отпускании кнопки устройства ввода проверить попадание в цель. При попадании вызвать функцию OnHitByClick(). При отсутствии попадания игнорировать нажатие.

Вторая проверка попадания позволяет "отменить" нажатие при отведении
курсора от цели. Это стандартное поведение графического интерфейса. Вторую проверку попадания можно отключить
с помощью свойства HitTestOnRelease. Категорически не рекомендуется делать это.

    @param IfHitByClick Проверить попадание при нажатии
    @param OnHitByClick Уведомить о нажатии
    @param CaptureCheck Включить запись только в том случае, если возвращается true
    @param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись. Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.
    @param MouseButton Определяет, какую кнопку мыши захватывает поведение

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddSingleClickBehavior ``

## `` ScriptableModularBehaviorTool:AddSingleClickOrDragBehavior ``

SingleClickOrDragBehavior представляет собой комбинацию SingleClickBehavior и ClickDragBehavior
и обеспечивает общее взаимодействие в интерфейса, при котором нажатие и отпускание выполняет одно действие, но при перемещении мыши
запускается взаимодействие посредством перетаскивания. Например, нажатие для выбора часто сочетается таким образом с
перетаскиванием рамки выделения. Можно реализовать напрямую с помощью ClickDragBehavior, но
требуется, чтобы клиент, к примеру, обнаруживал пороговые значения перемещения и т. д. Этот класс содержит все состояния/логику.

Параметр ClickDistanceThreshold определяет, насколько далеко должна двигаться мышь (в любых используемых единицах измерения устройства),
чтобы переключиться с взаимодействия нажатия на перетаскивание.

Параметр bBeginDragIfClickTargetNotHit определяет, будет ли сразу же инициироваться взаимодействие посредством перетаскивания,
если первоначальное нажатие мышью не попадает по действительной цели нажатия. По умолчанию — true.

    @param IfHitByClick Проверка попадания при нажатии
    @param OnHitByClick Уведомить о нажатии
@param CanBeginClickDragSequence Проверяет, может или нет цель начать взаимодействие при перетаскивании с нажатой кнопкой мыши в этот момент
    @param OnClickPress Уведомить цпль о нажатии
    @param OnClickDrag Уведомить цель об изменении позиции ввода
    @param OnClickRelease Уведомить цель о том, что кнопка мыши отпущена
    @param OnTerminateDragSequence Уведомить цель о том, что последовательность перетаскивания была явно прервана (например, нажатием клавиши Escape)
    @param CaptureCheck ключить запись только в том случае, если возвращается true
    @param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись.
    @param MouseButton Определяет, действия с какой кнопкой мыши записывает поведение

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddSingleClickOrDragBehavior ``

## `` ScriptableModularBehaviorTool:AddSingleKeyInputBehavior ``

AddSingleKeyInputBehavior реализует общее поведение слушателя клавиш клавиатуры.
Часто используется для добавления "горячих клавиш" или "быстрого доступа" к инструменту.

CapturePriority можно использовать для назначения приоритета встроенным горячим клавишам окна просмотра (по умолчанию)
или для назначения приоритета клавише этого поведения, используя числа CapturePriority меньше 50, например.

@param OnKeyReleased  Обратный вызов при отпускании целевых клавиш.
@param OnKeyReleased Обратный вызов при отпускании целевой клавиши
@param OnForceEndCaptureFuncIn Обратный вызов при досрочном завершении захвата, обычно из-за потери фокуса окна
 просмотра; в этом случае обратный вызов отпускания не вызывается.
@param Key Целевая клавиша, которую нужно отслеживать
@param CaptureCheck Включить запись только в том случае, если возвращается true
@param CapturePriority Приоритет, используемый для разрешения ситуаций, когда несколько видов поведения хотят задействовать одну и ту же запись Меньшие значения, в том числе отрицательные, имеют более высокий приоритет.

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:AddSingleKeyInputBehavior ``

## `` ScriptableModularBehaviorTool:GetActiveModifiers ``

@return Возвращает структуру, содержащую текущие состояния ключа-модификатора

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:GetActiveModifiers ``

## `` ScriptableModularBehaviorTool:IsAltDown ``

@return Возвращает значение true, если нажата клавиша Alt

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:IsAltDown ``

## `` ScriptableModularBehaviorTool:IsCtrlDown ``

@return Возвращает значение true, если клавиша Ctrl нажата

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:IsCtrlDown ``

## `` ScriptableModularBehaviorTool:IsShiftDown ``

@return Возвращает значение true, если нажата клавиша Shift

`` /Script/ScriptableToolsFramework.ScriptableModularBehaviorTool:IsShiftDown ``

## `` ScriptableSingleClickTool:GetActiveModifiers ``

@return Возвращает структуру, содержащую текущие состояния ключа-модификатора

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:GetActiveModifiers ``

## `` ScriptableSingleClickTool:IsAltDown ``

@return Возвращает значение true, если нажата клавиша Alt

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:IsAltDown ``

## `` ScriptableSingleClickTool:IsCtrlDown ``

@return Возвращает значение true, если клавиша Ctrl нажата

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:IsCtrlDown ``

## `` ScriptableSingleClickTool:IsShiftDown ``

@return Возвращает значение true, если нажата клавиша Shift

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:IsShiftDown ``

## `` ScriptableSingleClickTool:OnHitByClick ``

OnHitByClick вызывается, когда инструмент намерен использовать событие нажатия (через TestIfHitByClick), и нажатие не было отменено
или использовано ближайшим объектом.
@param ClickPos Положение нажатия, включая трёхмерный луч от глаза и (опционально) двухмерное положение мыши
@param Modifiers Текущее состояние клавиши (кнопки) модификатора

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:OnHitByClick ``

## `` ScriptableSingleClickTool:OnHoverBegin ``

Начать последовательность событий ввода при наведении указателя мыши
@param HoverPos Текущее положение курсора (устройства), включая трёхмерный луч от глаза и (опционально) двухмерное положение мыши
@param Modifiers Текущее состояние клавиши (кнопки) модификатора

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:OnHoverBegin ``

## `` ScriptableSingleClickTool:OnHoverEnd ``

Указывать, что активная захваченная последовательность наведения указателя мыши завершена. Устройство может больше не находиться в окне просмотра, поэтому положение не может быть предоставлено.
@param Modifiers Текущее состояние состояния клавиши (кнопки) модификатора

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:OnHoverEnd ``

## `` ScriptableSingleClickTool:OnHoverHitTest ``

OnHoverHitTest вызывается, чтобы позволить инструменту указать, следует ли использовать ввод "наведения" в HoverPos.
Инструмент может возвращать да/нет и "глубину попадания", которая будет использоваться для определения необходимости получения инструментом активного потока ввода наведения.
Реализация OnHoverHitTest по умолчанию всегда захватывает наведение.

Когда наведение будет принято, событие OnHoverBegin запустится, а затем запустится поток событий OnHoverUpdate. Если в какой-то момент
наведение больше не актуально, OnHoverUpdate должен вернуть значение false. OnHoverEnd будет вызван в этот момент, или если
наведение будет отменено по какой-либо причине (например, мышь выйдет за пределы окна, будет нажата кнопка и т. д.)

@param HoverPos Текущее положение курсора/устройства, включая как 3D-луч от глаза, так и (по желанию) 2D-положение мыши
@param Modifiers текущее состояние клавиши/кнопки модификатора
@return Возвращает FInputRayHit с указанием попадания (true/false) и глубины попадания вдоль луча попадания (0 — "всегда обрабатывать")

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:OnHoverHitTest ``

## `` ScriptableSingleClickTool:OnHoverUpdate ``

Обновить активную последовательность наведения указателя мыши. OnHoverUpdate вызывается только между OnHoverBegin и OnHoverEnd
@param HoverPos Текущее положение курсора (устройства), включая трёхмерный луч от глаза и (опционально) двухмерное положение мыши
@param Modifiers Текущее состояние клавиши (кнопки) модификатора
@return Принимает значение true для продолжения наведения указателя, false — для прекращения получения дополнительных событий наведения указателя

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:OnHoverUpdate ``

## `` ScriptableSingleClickTool:TestIfHitByClick ``

TestIfHitByClick вызывается, чтобы позволить инструменту указать, следует ли обрабатывать возможное нажатие в ClickPos.
Инструмент может возвращать ответ "да/нет" и "глубину попадания", которая будет использоваться для определения того, передано ли ему нажатие (т. е. имеет ли он ближайшую глубину),
после чего сработает событие OnHitByClick. Реализация TestIfHitByClick по умолчанию всегда обеспечивает захват нажатия (на глубине 0).

Обратите внимание, что эта функция будет вызываться дважды при каждом нажатии: один раз при нажатии кнопки мыши и один раз при её отпускании, и если при отпускании она вернёт результат "нет попадания",
нажатие будет "отменено", аналогично стандартным взаимодействиям с графическим интерфейсом.

@param ClickPos Положение нажатия, включающее в себя трёхмерный луч от глаза и (опционально) двухмерное положение мыши
@param Modifiers Текущее состояние клавиши/кнопки модификатора
@return FInputRayHit с указанием попадания (true/false) и глубины попадания вдоль луча попадания (0 — "всегда обрабатывать")

`` /Script/ScriptableToolsFramework.ScriptableSingleClickTool:TestIfHitByClick ``

## `` ScriptableToolLine:SetLineColor ``

Задать цвет линии
@param Color Цвет отрисовки линии

`` /Script/ScriptableToolsFramework.ScriptableToolLine:SetLineColor ``

## `` ScriptableToolLine:SetLineDepthBias ``

Задать смещение глубины линии. Смещение глубины контролирует микрокоррекцию при фактическом
смещении в направлении к камере или от камеры для предотвращения излома линии
или её наложения по оси z, когда другие объекты сцены находятся прямо поверх неё.
@param DepthBias Коррекция смещения глубины линии

`` /Script/ScriptableToolsFramework.ScriptableToolLine:SetLineDepthBias ``

## `` ScriptableToolLine:SetLineEnd ``

Задать конечное положение линии
@param End Пространственное положение конца линии

`` /Script/ScriptableToolsFramework.ScriptableToolLine:SetLineEnd ``

## `` ScriptableToolLine:SetLineEndPoints ``

Задать начальное и конечное положения линии
@param Start Пространственное положение начала линии
@param End Пространственное положение конца линии

`` /Script/ScriptableToolsFramework.ScriptableToolLine:SetLineEndPoints ``

## `` ScriptableToolLine:SetLineStart ``

Задать начальное положение линии
@param Start Пространственное положение начала линии

`` /Script/ScriptableToolsFramework.ScriptableToolLine:SetLineStart ``

## `` ScriptableToolLine:SetLineThickness ``

Задать толщину линии
@param Thickness Визуальная толщина отрисовки линии в пикселях

`` /Script/ScriptableToolsFramework.ScriptableToolLine:SetLineThickness ``

## `` ScriptableToolLineSet:AddLine ``

Создать и вернуть новый объект-линию. Пользователи должны сохранить ссылку на этот объект для последующего обновления или удаления из набора.
@return Новый объект-линия добавлен в набор.

`` /Script/ScriptableToolsFramework.ScriptableToolLineSet:AddLine ``

## `` ScriptableToolLineSet:RemoveAllLines ``

Удалить все существующие линии в наборе.

`` /Script/ScriptableToolsFramework.ScriptableToolLineSet:RemoveAllLines ``

## `` ScriptableToolLineSet:RemoveLine ``

Удалить из набора конкретный объект линии, удаляя его из сцены.
@param Line Ссылка на удаляемую из набора линию.

`` /Script/ScriptableToolsFramework.ScriptableToolLineSet:RemoveLine ``

## `` ScriptableToolLineSet:SetAllLinesColor ``

Задать цвет всех линий в наборе одновременно.

`` /Script/ScriptableToolsFramework.ScriptableToolLineSet:SetAllLinesColor ``

## `` ScriptableToolLineSet:SetAllLinesThickness ``

Задать толщину всех линий в наборе одновременно.

`` /Script/ScriptableToolsFramework.ScriptableToolLineSet:SetAllLinesThickness ``

## `` ScriptableToolPoint:SetPointColor ``

Задать цвет точки
@param Color Цвет отрисовки точки

`` /Script/ScriptableToolsFramework.ScriptableToolPoint:SetPointColor ``

## `` ScriptableToolPoint:SetPointDepthBias ``

Задать смещение глубины точки. Смещение глубины контролирует микрокоррекцию при фактическом
смещении в направлении к камере или от камеры для предотвращения излома точки
или её наложения по оси z, когда другие объекты сцены находятся прямо поверх неё.
@param DepthBias Коррекция смещения глубины точки

`` /Script/ScriptableToolsFramework.ScriptableToolPoint:SetPointDepthBias ``

## `` ScriptableToolPoint:SetPointPosition ``

Задать положение точки
@param Position Положение точки в пространстве

`` /Script/ScriptableToolsFramework.ScriptableToolPoint:SetPointPosition ``

## `` ScriptableToolPoint:SetPointSize ``

Задать размер точки
@param Size Размер отрисовки точки в пикселях

`` /Script/ScriptableToolsFramework.ScriptableToolPoint:SetPointSize ``

## `` ScriptableToolPointSet:AddPoint ``

Создать и вернуть новый объект-точку. Пользователи должны сохранить ссылку на этот объект для последующего обновления или удаления из набора.
@return Новый объект-точка добавлен в набор.

`` /Script/ScriptableToolsFramework.ScriptableToolPointSet:AddPoint ``

## `` ScriptableToolPointSet:RemoveAllPoints ``

Удалить все существующие точки в наборе.

`` /Script/ScriptableToolsFramework.ScriptableToolPointSet:RemoveAllPoints ``

## `` ScriptableToolPointSet:RemovePoint ``

Удалить из набора конкретный объект точки, удаляя его из сцены.
@param Point Ссылка на удаляемую из набора точку.

`` /Script/ScriptableToolsFramework.ScriptableToolPointSet:RemovePoint ``

## `` ScriptableToolPointSet:SetAllPointsColor ``

Задать цвет всех точек в наборе одновременно.

`` /Script/ScriptableToolsFramework.ScriptableToolPointSet:SetAllPointsColor ``

## `` ScriptableToolPointSet:SetAllPointsSize ``

Задать размер всех точек в наборе одновременно.

`` /Script/ScriptableToolsFramework.ScriptableToolPointSet:SetAllPointsSize ``

## `` ScriptableToolQuad:SetQuadColors ``

Задать цвета вершин четырёхугольника
@param A Цвет вершины первого угла четырёхугольника
@param B Цвет вершины второго угла четырёхугольника
@param C Цвет вершины третьего угла четырёхугольника
@param D Цвет вершины четвёртого угла четырёхугольника

`` /Script/ScriptableToolsFramework.ScriptableToolQuad:SetQuadColors ``

## `` ScriptableToolQuad:SetQuadMaterial ``

Задать материал четырёхугольника
@param Material Новый материал, назначаемый для четырёхугольника

`` /Script/ScriptableToolsFramework.ScriptableToolQuad:SetQuadMaterial ``

## `` ScriptableToolQuad:SetQuadNormals ``

Задать значения нормалей четырёхугольника
@param A Нормаль первого угла четырёхугольника
@param B Нормаль второго угла четырёхугольника
@param C Нормаль третьего угла четырёхугольника
@param D Нормаль четвёртого угла четырёхугольника

`` /Script/ScriptableToolsFramework.ScriptableToolQuad:SetQuadNormals ``

## `` ScriptableToolQuad:SetQuadPoints ``

Задать точки четырёхугольника
@param A Положение первого угла четырёхугольника
@param B Положение второго угла четырёхугольника
@param C Положение третьего угла четырёхугольника
@param D Положение четвёртого угла четырёхугольника

`` /Script/ScriptableToolsFramework.ScriptableToolQuad:SetQuadPoints ``

## `` ScriptableToolQuad:SetQuadUVs ``

Задать координаты четырёхугольника в UV-развёртке
@param A Координата первого угла четырёхугольника в UV-развёртке
@param B Координата второго угла четырёхугольника в UV-развёртке
@param C Координата третьего угла четырёхугольника в UV-развёртке
@param D Координата четвёртого угла четырёхугольника в UV-развёртке

`` /Script/ScriptableToolsFramework.ScriptableToolQuad:SetQuadUVs ``

## `` ScriptableToolTriangle:SetTriangleColors ``

Задать цвета вершин треугольника

@param A Цвет вершины первого угла треугольника
@param B Цвет вершины второго угла треугольника
@param C Цвет вершины третьего угла треугольника

`` /Script/ScriptableToolsFramework.ScriptableToolTriangle:SetTriangleColors ``

## `` ScriptableToolTriangle:SetTriangleMaterial ``

Задать материал треугольника

@param Material Новый материал, назначаемый для треугольника

`` /Script/ScriptableToolsFramework.ScriptableToolTriangle:SetTriangleMaterial ``

## `` ScriptableToolTriangle:SetTriangleNormals ``

Задать значения нормалей треугольника

@param A Нормаль первого угла треугольника
@param B Нормаль второго угла треугольника
@param C Нормаль третьего угла треугольника

`` /Script/ScriptableToolsFramework.ScriptableToolTriangle:SetTriangleNormals ``

## `` ScriptableToolTriangle:SetTrianglePoints ``

Задать точки треугольника

@param A Положение первого угла треугольника
@param B Положение второго угла треугольника
@param C Положение третьего угла треугольника

`` /Script/ScriptableToolsFramework.ScriptableToolTriangle:SetTrianglePoints ``

## `` ScriptableToolTriangle:SetTriangleUVs ``

Задать координаты треугольника в UV-развёртке

@param A Координата первого угла треугольника в UV-развёртке
@param B Координата второго угла треугольника в UV-развёртке
@param C Координата третьего угла треугольника в UV-развёртке

`` /Script/ScriptableToolsFramework.ScriptableToolTriangle:SetTriangleUVs ``

## `` ScriptableToolTriangleSet:AddQuad ``

Создать и вернуть новый объект-прямогольник. Объекты-прямоугольники — это два спаренных треугольника. Пользователи должны сохранить ссылку на этот объект для последующего обновления или удаления из набора.
@return Новый объект-прямоугольник добавлен в набор.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:AddQuad ``

## `` ScriptableToolTriangleSet:AddTriangle ``

Создать и вернуть новый объект-треугольник. Пользователи должны сохранить ссылку на этот объект для последующего обновления или удаления из набора.
@return Новый объект-треугольник добавлен в набор.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:AddTriangle ``

## `` ScriptableToolTriangleSet:RemoveAllFaces ``

Удалить все существующие треугольники и четырёхугольники в наборе.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:RemoveAllFaces ``

## `` ScriptableToolTriangleSet:RemoveQuad ``

Удалить из набора конкретный объект четырёхугольника, удаляя его из сцены.
@param Quad Ссылка на удаляемый из набора четырёхугольник.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:RemoveQuad ``

## `` ScriptableToolTriangleSet:RemoveTriangle ``

Удалить из набора конкретный объект треугольника, удаляя его из сцены.
@param Triangle Ссылка на удаляемый из набора треугольник.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:RemoveTriangle ``

## `` ScriptableToolTriangleSet:SetAllTrianglesColor ``

Задать цвет всех треугольников и четырёхугольников в наборе одновременно.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:SetAllTrianglesColor ``

## `` ScriptableToolTriangleSet:SetAllTrianglesMaterial ``

Задать материал всех треугольников и четырёхугольников в наборе одновременно.

`` /Script/ScriptableToolsFramework.ScriptableToolTriangleSet:SetAllTrianglesMaterial ``

