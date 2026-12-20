# GeoReferencingEditor

[Все модули](README.md)

## `` GeoReferencingEditorBPLibrary:GetViewportCursorInformation ``

Получить информацию об окне просмотра под курсором мыши.

@param       Focused                 Если редактор уровней не находится в фокусе, вернётся значение false.
@param       ScreenLocation  Положение курсора в пространстве окна просмотра.
@param       WorldLocation   Местоположение начала координат окна просмотра (камеры) в пространстве мира.
@param       WorldDirection  Направление окна просмотра (камеры) в пространстве мира.

`` /Script/GeoReferencingEditor.GeoReferencingEditorBPLibrary:GetViewportCursorInformation ``

## `` GeoReferencingEditorBPLibrary:GetViewportCursorLocation ``

Получить положение мыши в пространстве окна просмотра редактора уровней. Если редактор уровней не находится в фокусе, вернётся значение false.

@param       Focused                 Если редактор уровней не находится в фокусе, вернётся значение false.
@param       ScreenLocation  Результат местоположения экрана.

`` /Script/GeoReferencingEditor.GeoReferencingEditorBPLibrary:GetViewportCursorLocation ``

## `` GeoReferencingEditorBPLibrary:LineTrace ``

LineTrace в конкретном месте (направлении)

@param       WorldLocation   Местоположение начала координат окна просмотра (камеры) в пространстве мира
@param       WorldDirection  Направление окна просмотра (камеры) в пространстве мира
@param       TraceComplex    Необходимость трассировки для сложной коллизии
@param       ShowTrace               Необходимость отладочного рисования для трассировки
@param       Success                 Если редактор уровней не находится в фокусе, вернётся значение false, как и при отсутствии попаданий.
@param       HitResult               Результат коллизии при трассировке.

`` /Script/GeoReferencingEditor.GeoReferencingEditorBPLibrary:LineTrace ``

## `` GeoReferencingEditorBPLibrary:LineTraceViewport ``

LineTrace под курсором мыши и возврат различной информации

@param       ScreenLocation  Положение курсора в пространстве окна просмотра.
@param       ActorsToIgnore  Коллекция акторов, которые следует игнорировать при этой трассировке.
@param       TraceComplex    Осуществлять трассировку по сложному столкновению.
@param       ShowTrace               Выполнять отладочное рисование трассировки.
@param       Success                 Вернёт значение false в случае отсутствия попаданий или если редактор уровней не находится в фокусе.
@param       HitResult               Результат попаданий при трассировке.

`` /Script/GeoReferencingEditor.GeoReferencingEditorBPLibrary:LineTraceViewport ``

