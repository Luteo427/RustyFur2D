# SceneStateEvent

[Все модули](README.md)

## `` SceneStateEventLibrary:BroadcastEvent ``

Отправляет событие во все зарегистрированные потоки событий в мире.
@param WorldContextObject объект контекста для получения мира
@param InEventSchemaHandle дескриптор схемы событий, используемой для создания события
@param InEventData полезные данные события. Должен соответствовать структуре схемы события
@return Возвращает true, если событие было успешно отправлено, в противном случае — false

`` /Script/SceneStateEvent.SceneStateEventLibrary:BroadcastEvent ``

## `` SceneStateEventLibrary:EventDataToStruct ``

Преобразует заданную структуру экземпляра данных события в подстановочный знак, если она соответствует типам структуры
@param InEventData преобразуемая структура экземпляра данных события
@param OutStructValue возвращаемое значение (подстановочный знак), если она соответствует структуре с данными события
@return Возвращает true, если преобразование прошло успешно

`` /Script/SceneStateEvent.SceneStateEventLibrary:EventDataToStruct ``

## `` SceneStateEventLibrary:FindEvent ``

Находит захваченное событие в потоке событий с возможностью поиска всех отправленных в него событий (не только захваченных)

`` /Script/SceneStateEvent.SceneStateEventLibrary:FindEvent ``

## `` SceneStateEventLibrary:HasEvent ``

Указывает, присутствует ли событие в потоке событий как захваченное (или, как вариант, просто отправленное).

`` /Script/SceneStateEvent.SceneStateEventLibrary:HasEvent ``

## `` SceneStateEventLibrary:PushEvent ``

Отправляет событие в указанный поток событий
@param InEventStream поток, принимающий событие
@param InEventSchemaHandle дескриптор схемы событий, используемой для создания события
@param InEventData полезные данные события. Должно соответствовать структуре схемы события
@return Возвращает true, если событие было успешно отправлено, в противном случае — false

`` /Script/SceneStateEvent.SceneStateEventLibrary:PushEvent ``

