# OmniM Engineering Guidance Corpus

> Project-authored, non-normative example guidance for AMIR retrieval and tests.
> This file does not reproduce or quote any external standard or code text.
> Verify project requirements against the applicable licensed standards and
> local regulations before construction or fabrication.

## [STD-WALL-01] Wall thickness and fire separation
For early-stage building models, exterior and fire-separated walls commonly start
at 200 mm thickness so that later detailing has room for structure, finishes and
penetrations. Give rated walls a distinct name or description and confirm the
project-specific fire rating before issuing documentation.
Keywords: wall, walls, thickness, fire, rated, separation, rating, 200, mm, 墙, 墙体, 厚度, 防火, 耐火, 分隔

## [STD-OPENING-01] Openings and host walls
Doors, windows and standalone openings belong to a host wall and must stay within
the host wall's extent. Create the host wall first, then add the opening so the
host-child relationship and schedules remain traceable.
Keywords: opening, openings, door, window, host, wall, extent, schedule, 洞口, 门, 窗, 门窗, 宿主墙, 范围, 门窗表

## [STD-PIPE-01] Pipe routing and connectors
Route process pipes with explicit start and end points, then verify nominal bore
and connector type compatibility before joining runs. Use branch tees for
branches instead of placing overlapping independent pipes.
Keywords: pipe, piping, route, routing, connector, connectors, bore, branch, tee, run, 管道, 路由, 连接件, 管径, 分支, 三通, 管道连接

## [STD-STEEL-01] Steel section catalog use
Instantiate steel beams and columns from catalog series profiles (for example
EN 10365 or GB/T 706 entries) rather than generic boxes so material references,
section properties and schedules stay consistent.
Keywords: steel, section, profile, catalog, series, material, beam, column, EN, GB/T, 钢, 型材, 截面, 目录, 系列, 材料, 梁, 柱

## [STD-SLAB-01] Slab storey datum and thickness
Place slabs under the intended storey and check the storey elevation before
adjusting slab thickness. Keep slab names aligned with their floor so section
and storey views read consistently.
Keywords: slab, storey, floor, elevation, datum, thickness, section, 楼板, 楼层, 标高, 厚度, 剖面, 视图

## [STD-TOPO-01] Terrain and earthwork notes
For terrain studies, fit a TIN to surveyed points before querying elevations or
estimating grid earthwork. Record whether volumes are cut, fill or net and keep
the source survey points unchanged.
Keywords: terrain, tin, earthwork, cut, fill, elevation, survey, contour, 地形, 土方, 标高, 测量, 等高线, 挖方, 填方
