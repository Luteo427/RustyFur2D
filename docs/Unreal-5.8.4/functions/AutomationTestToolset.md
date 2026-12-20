# AutomationTestToolset

[Все модули](README.md)

## `` AutomationTestToolset:DiscoverTests ``

Инициализировать обнаружение рабочего процесса автоматизации и загрузить список тестов.
Должно быть вызвано один раз перед ListTests или RunTests. Занимает несколько секунд,
поскольку обнаруживает локальный рабочий процесс автоматизации и перечисляет все зарегистрированные
тесты. Возвращает асинхронный результат, который завершается объектом статуса JSON,
когда тесты доступны, или ошибкой, если обнаружение не удалось.
@param bForceRediscover Если true, кэшированное дерево отчётов будет пропущено, а рабочие процессы будут опрошены
 повторно. Используется после перезагрузки модулей тестов Python во время текущего сеанса.

`` /Script/AutomationTestToolset.AutomationTestToolset:DiscoverTests ``

## `` AutomationTestToolset:GetTestResults ``

Получить подробные результаты для текущего или последнего запуска теста.
Требуется завершение DiscoverTests().
Возвращает объект JSON с состоянием каждого теста, длительностью, ошибками и предупреждениями.

`` /Script/AutomationTestToolset.AutomationTestToolset:GetTestResults ``

## `` AutomationTestToolset:GetTestStatus ``

Получить облегчённый снимок состояния контроллера автоматизации.
Требуется завершение DiscoverTests().
Возвращает объект JSON с состоянием контроллера, количеством включённых тестов,
 а также количеством завершённых/успешных/неуспешных тестов.

`` /Script/AutomationTestToolset.AutomationTestToolset:GetTestStatus ``

## `` AutomationTestToolset:ListTests ``

Перечислить доступные тесты автоматизации. Требуется завершение DiscoverTests().
Возвращает объект JSON: {"tests": ["path1", ...], "total": N, "returned": N}.
@param NameFilter Необязательный фильтр по подстроке, применяемый к полному пути теста.
@param TagFilter Необязательный фильтр по подстроке, применяемый к тегам теста.
@param Limit Максимальное количество возвращаемых тестов (0 = без ограничений, по умолчанию 200).

`` /Script/AutomationTestToolset.AutomationTestToolset:ListTests ``

## `` AutomationTestToolset:RunTests ``

Запустить набор тестов автоматизации по имени. Требуется завершение DiscoverTests().
Начинает выполнение указанных тестов и возвращает асинхронный результат, который
завершается сводкой в формате JSON по окончании всех тестов.
@param TestNames  Массив полных путей к тестам, возвращаемый функцией ListTests.

`` /Script/AutomationTestToolset.AutomationTestToolset:RunTests ``

## `` AutomationTestToolset:RunTestsByFilter ``

Запустить автоматизированные тесты, выбранные выражением фильтра. Требуется завершение DiscoverTests()
 Гораздо быстрее, чем RunTests, при работе с большим пакетом,
поскольку движок сужает дерево отчёта за один проход, вместо того чтобы
проверять принадлежность каждого листа к запрошенному списку имён.

Синтаксис фильтра (несколько выражений, объединённых знаком \'+\'):
 "StartsWith:System.Engine" совпадение префикса с полным путём теста
 "^Foo" якорь префикса (эквивалентно StartsWith:)
 "Bar$" якорь суффикса
 "Substring" простой токен совпадает в любом месте пути
 "Group:Smoke" развернуть именованную группу из
                              Groups ini-файла AutomationControllerSettings

Возвращает асинхронный результат, который завершается той же JSON-сводкой, что и RunTests.
@param FilterExpression Выражение фильтра, описанное выше.

`` /Script/AutomationTestToolset.AutomationTestToolset:RunTestsByFilter ``

## `` AutomationTestToolset:StopTests ``

Остановить все выполняющиеся тесты. Требуется завершение DiscoverTests().
Если ожидается асинхронный результат выполнения тестов, он будет завершён с ошибкой.
@return True, если запрос на остановку был успешно отправлен.

`` /Script/AutomationTestToolset.AutomationTestToolset:StopTests ``

