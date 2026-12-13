import init, { App } from './client/client.js'
await init()

const el = document.querySelector('main')

el.addEventListener('click', (ev) => {
	if (el.classList.contains('disabled')) {
		ev.preventDefault()
		ev.stopPropagation()
	}
})

window.app = new App(el, location.href)

// const datePicker = {
//     input: document.querySelector('#datePicker'),
//     buttonInc: document.querySelector('#datePickerIncrement'),
//     buttonDec: document.querySelector('#datePickerDecrement'),

//     isValid() {
//         return !!this.input.valueAsDate
//     },

//     getDate() {
//         return this.input.valueAsDate.toISOString().split('T')[0]
//     },

//     increment() {
//         const date = this.input.valueAsDate || new Date()
//         date.setDate(date.getDate() + 1)
//         this.input.valueAsDate = date
//         app.refresh()
//     },

//     decrement() {
//         const date = this.input.valueAsDate || new Date()
//         date.setDate(date.getDate() - 1)
//         this.input.valueAsDate = date
//         app.refresh()
//     },
// }
// datePicker.buttonInc.addEventListener('click', () => datePicker.increment())
// datePicker.buttonDec.addEventListener('click', () => datePicker.decrement())

// class App {
// 	constructor() {
// 		this.el = document.querySelector('article')

// 		this.searchBox = new SearchBox(document.querySelector('nav > input'))

// 		this.navigate(null, false)
// 	}

// 	async navigate(path, refresh = true) {
// 		if (path) {
// 			history.pushState({}, "", path)
// 		} else {
// 			path = decodeURIComponent(location.pathname)
// 		}

// 		const parts = path.split('/').slice(1)

// 		this.view = parts[0]
// 		this.data = parts.slice(1)

// 		return this.render(refresh)
// 	}

// 	async render(refresh = true) {
// 		switch (this.view) {
// 			case '':
// 				break

// 			case 'departures':
// 				const stop = this.data[0]
// 				if (!stop) {
// 					return this.navigate('/')
// 				}

// 				this.subapp = new DeparturesView(this.el, stop)
// 				break

// 			case 'train':
// 				const id = this.data[0]
// 				if (!id) {
// 					return this.navigate('/')
// 				}

// 				this.subapp = new TrainView(this.el, id)
// 				break

// 			default:
// 				this.subapp = new NotFoundView(this.el)
// 		}

// 		if (!this.subapp) {
// 			this.el.innerHTML = 'meow! front page'
// 			return
// 		}

// 		if (refresh) {
// 			return this.subapp.render()
// 		} else {
// 			return this.subapp.hydrate()
// 		}
// 	}

// 	async hydrate() {
// 		for (let link of this.el.querySelectorAll('a[href]')) {
// 			console.log(link)
// 		}
// 	}

// 	// async refresh() {
// 	//     if (!datePicker.isValid()) {
// 	//         listing.innerHTML = 'Nieprawidłowa data'
// 	//         return
// 	//     }

// 	//     const date = datePicker.getDate()
// 	//     listing.innerHTML = 'Loading...'
// 	//     try {
// 	//         this.currentData = await api.getTrainList(date)
// 	//     } catch (err) {
// 	//         console.error('Error fetching data:', err)
// 	//         listing.innerHTML = `Could not fetch data:<b>${err}</b>`
// 	//         return
// 	//     }
// 	//     listing.innerHTML = ''

// 	//     for (let train of Object.values(this.currentData)) {
// 	//         const tmpl = template('row')
// 	//             .text('train-category', train.category)
// 	//             .text('train-name', `${train.comm || train.number} ${train.name || ''}`)
// 	//             .text('train-origin', train.origin.name)
// 	//             .text('train-origin-time', train.origin.time)
// 	//             .text('train-destination', train.destination.name)
// 	//             .text('train-destination-time', train.destination.time)
// 	//         listing.appendChild(tmpl.bake())
// 	//     }
// 	// }
// }

addEventListener('popstate', (ev) => {
	console.log('event', ev)
	app.navigate(location.href, true)
})
