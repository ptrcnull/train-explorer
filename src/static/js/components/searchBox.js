import { selectable } from '/js/select.js'

import api from '/js/api.js'
import paths from '/js/paths.js'


export default class SearchBox {
	constructor(el) {
		this.element = el
		this.cache = {}

		selectable(this.element, search => this.getStops(search))
		this.element.addEventListener('select', ev => this.onSelect(ev))
	}

	async getStops(search) {
		if (search.trim().length < 2) {
			return []
		}

		if (this.cache[search]) {
			return this.cache[search]
		}

		const stops = await api.stops(search)

		const res = stops.map(stop => ({
			label: stop.name,
			value: stop.id,
		}))

		this.cache[search] = res

		return res
	}

	onSelect(ev) {
		if (!ev.label || !ev.value) return

		app.navigate(paths.stop(ev.label))
		console.log('selected!', ev.label, ev.value)
	}
}
