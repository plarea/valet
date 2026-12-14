# Delta

## MODIFIED Requirements

### Requirement: Opaque data and preview

The `data` value and the `preview` object SHALL be kept exactly as given and SHALL NOT be interpreted by the item model. The preview pane (`preview-pane` spec) reads `preview` when it shows an item.

#### Scenario: Nested data survives

- **WHEN** an item has `"data": {"url": "u", "tags": [1, {"x": null}]}`
- **THEN** serializing the item produces a `data` value equal to the input
