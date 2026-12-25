//! Integration tests for place master data.

mod common;

use alpukatmentega_laravel::{AlpukatError, NewPlace, PlaceId, Places};
use laravel::Application;

fn places() -> Places {
    Places::new()
}

fn new_place(kind: &str, key: &str, name: &str) -> NewPlace {
    NewPlace {
        parent_id: None,
        kind: kind.to_owned(),
        key: key.to_owned(),
        name: name.to_owned(),
        number: None,
        sort: 0,
        active: true,
    }
}

#[laravel::test(app = common::create)]
async fn creates_a_root_place(_app: Application) -> laravel::Result<()> {
    let place = places().create(new_place("location", "main", "Main Location")).await?;

    assert!(place.id > 0);
    assert_eq!(place.parent_id, 0);
    assert_eq!(place.kind, "location");
    assert_eq!(place.key, "main");
    assert_eq!(place.name, "Main Location");
    assert!(place.active);
    assert_eq!(place.number, None);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn normalizes_kind_and_trims_fields(_app: Application) -> laravel::Result<()> {
    let place = places()
        .create(NewPlace {
            parent_id: None,
            kind: "  BuIlDiNg  ".into(),
            key: "  A  ".into(),
            name: "  Gedung A  ".into(),
            number: None,
            sort: 0,
            active: true,
        })
        .await?;

    assert_eq!(place.kind, "building");
    assert_eq!(place.key, "A");
    assert_eq!(place.name, "Gedung A");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_duplicate_key_in_same_parent(_app: Application) -> laravel::Result<()> {
    places().create(new_place("location", "main", "Main")).await?;
    let err = places()
        .create(new_place("building", "main", "Another"))
        .await
        .unwrap_err();

    assert!(matches!(err, AlpukatError::DuplicateKey { .. }));
    Ok(())
}

#[laravel::test(app = common::create)]
async fn allows_same_key_under_different_parents(_app: Application) -> laravel::Result<()> {
    let a = places().create(new_place("building", "A", "Gedung A")).await?;
    let b = places().create(new_place("building", "B", "Gedung B")).await?;

    let floor_a = places()
        .create(NewPlace {
            parent_id: Some(PlaceId::new(a.id)),
            kind: "floor".into(),
            key: "1".into(),
            name: "Lantai 1".into(),
            number: Some(1),
            sort: 1,
            active: true,
        })
        .await?;
    let floor_b = places()
        .create(NewPlace {
            parent_id: Some(PlaceId::new(b.id)),
            kind: "floor".into(),
            key: "1".into(),
            name: "Lantai 1".into(),
            number: Some(1),
            sort: 1,
            active: true,
        })
        .await?;

    assert_ne!(floor_a.id, floor_b.id);
    assert_eq!(floor_a.key, "1");
    assert_eq!(floor_b.key, "1");
    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_duplicate_number_in_same_parent_and_kind(_app: Application) -> laravel::Result<()> {
    let building = places().create(new_place("building", "A", "Gedung A")).await?;
    places()
        .create(NewPlace {
            parent_id: Some(PlaceId::new(building.id)),
            kind: "table".into(),
            key: "t-1".into(),
            name: "Meja 1".into(),
            number: Some(1),
            sort: 1,
            active: true,
        })
        .await?;

    let err = places()
        .create(NewPlace {
            parent_id: Some(PlaceId::new(building.id)),
            kind: "table".into(),
            key: "t-1b".into(),
            name: "Meja 1 B".into(),
            number: Some(1),
            sort: 2,
            active: true,
        })
        .await
        .unwrap_err();

    assert!(matches!(err, AlpukatError::DuplicateNumber { .. }));
    Ok(())
}

#[laravel::test(app = common::create)]
async fn allows_same_number_for_different_kind(_app: Application) -> laravel::Result<()> {
    let building = places().create(new_place("building", "A", "Gedung A")).await?;
    let parent = Some(PlaceId::new(building.id));

    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "room".into(),
            key: "r-1".into(),
            name: "Room 1".into(),
            number: Some(1),
            sort: 1,
            active: true,
        })
        .await?;
    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "bed".into(),
            key: "b-1".into(),
            name: "Bed 1".into(),
            number: Some(1),
            sort: 1,
            active: true,
        })
        .await?;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn allows_many_places_without_number(_app: Application) -> laravel::Result<()> {
    let building = places().create(new_place("building", "A", "Gedung A")).await?;
    let parent = Some(PlaceId::new(building.id));
    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "room".into(),
            key: "r-a".into(),
            name: "Room A".into(),
            number: None,
            sort: 1,
            active: true,
        })
        .await?;
    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "room".into(),
            key: "r-b".into(),
            name: "Room B".into(),
            number: None,
            sort: 2,
            active: true,
        })
        .await?;
    Ok(())
}

#[laravel::test(app = common::create)]
async fn finds_by_id_and_key(_app: Application) -> laravel::Result<()> {
    let building = places().create(new_place("building", "A", "Gedung A")).await?;

    let by_id = places().find(PlaceId::new(building.id)).await?.expect("by id");
    let by_key = places().find_by_key(None, "A").await?.expect("by key");

    assert_eq!(by_id.id, building.id);
    assert_eq!(by_key.id, building.id);
    assert!(places().find(PlaceId::new(9999)).await?.is_none());
    Ok(())
}

#[laravel::test(app = common::create)]
async fn lists_children_and_filters_by_kind(_app: Application) -> laravel::Result<()> {
    let location = places().create(new_place("location", "main", "Main")).await?;
    let parent = Some(PlaceId::new(location.id));
    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "building".into(),
            key: "B".into(),
            name: "B".into(),
            number: None,
            sort: 2,
            active: true,
        })
        .await?;
    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "building".into(),
            key: "A".into(),
            name: "A".into(),
            number: None,
            sort: 1,
            active: true,
        })
        .await?;
    places()
        .create(NewPlace {
            parent_id: parent,
            kind: "zone".into(),
            key: "Z".into(),
            name: "Z".into(),
            number: None,
            sort: 3,
            active: true,
        })
        .await?;

    let children = places().children(parent).await?;
    assert_eq!(
        children.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(),
        vec!["A", "B", "Z"]
    );

    let buildings = places().children_of_kind(parent, "BUILDING").await?;
    assert_eq!(buildings.len(), 2);
    assert!(buildings.iter().all(|p| p.kind == "building"));
    Ok(())
}

#[laravel::test(app = common::create)]
async fn set_active_updates_place(_app: Application) -> laravel::Result<()> {
    let place = places().create(new_place("building", "A", "Gedung A")).await?;
    let updated = places().set_active(PlaceId::new(place.id), false).await?;
    assert!(!updated.active);
    let found = places().find(PlaceId::new(place.id)).await?.expect("place");
    assert!(!found.active);
    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_missing_parent(_app: Application) -> laravel::Result<()> {
    let err = places()
        .create(NewPlace {
            parent_id: Some(PlaceId::new(9999)),
            kind: "floor".into(),
            key: "1".into(),
            name: "Lantai 1".into(),
            number: Some(1),
            sort: 0,
            active: true,
        })
        .await
        .unwrap_err();
    assert!(matches!(err, AlpukatError::ParentNotFound(9999)));
    Ok(())
}

#[laravel::test(app = common::create)]
async fn find_for_update_reads_a_place_and_misses_unknown_ids(_app: Application) -> laravel::Result<()> {
    let building = places().create(new_place("building", "A", "Gedung A")).await?;

    let found = places()
        .find_for_update(PlaceId::new(building.id))
        .await?
        .expect("place");
    assert_eq!(found.id, building.id);
    assert!(places().find_for_update(PlaceId::new(9999)).await?.is_none());
    Ok(())
}

#[laravel::test(app = common::create)]
async fn lock_by_ids_returns_places_in_ascending_id_order(_app: Application) -> laravel::Result<()> {
    let a = places().create(new_place("building", "A", "Gedung A")).await?;
    let b = places().create(new_place("building", "B", "Gedung B")).await?;
    let c = places().create(new_place("building", "C", "Gedung C")).await?;

    let locked = places()
        .lock_by_ids(&[
            PlaceId::new(c.id),
            PlaceId::new(b.id),
            PlaceId::new(a.id),
            PlaceId::new(b.id),
        ])
        .await?;

    assert_eq!(locked.iter().map(|p| p.id).collect::<Vec<_>>(), vec![a.id, b.id, c.id]);
    Ok(())
}

#[laravel::test(app = common::create)]
async fn lock_by_ids_with_no_ids_returns_empty(_app: Application) -> laravel::Result<()> {
    assert!(places().lock_by_ids(&[]).await?.is_empty());
    Ok(())
}

#[laravel::test(app = common::create)]
async fn lock_by_ids_rejects_a_missing_place(_app: Application) -> laravel::Result<()> {
    let building = places().create(new_place("building", "A", "Gedung A")).await?;

    let err = places()
        .lock_by_ids(&[PlaceId::new(building.id), PlaceId::new(9999)])
        .await
        .unwrap_err();
    assert!(matches!(err, AlpukatError::PlaceNotFound(9999)));
    Ok(())
}

#[laravel::test(app = common::create)]
async fn lock_by_ids_reports_the_first_missing_id_in_ascending_order(_app: Application) -> laravel::Result<()> {
    let err = places()
        .lock_by_ids(&[PlaceId::new(9999), PlaceId::new(0)])
        .await
        .unwrap_err();

    assert!(matches!(err, AlpukatError::PlaceNotFound(0)));
    Ok(())
}
